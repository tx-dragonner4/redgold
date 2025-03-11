#!/usr/bin/env python3
import os
import sqlite3
import binascii
from collections import defaultdict
import sys

def get_latest_replica_dir():
    """Find the latest replica directory by time code."""
    home_dir = os.path.expanduser("~")
    replica_base = os.path.join(home_dir, ".rg", "replica")
    
    if not os.path.exists(replica_base):
        print(f"Replica directory {replica_base} does not exist.")
        return None
    
    dirs = sorted(os.listdir(replica_base), reverse=True)
    if not dirs:
        print(f"No replica directories found in {replica_base}.")
        return None
    
    latest_dir = dirs[0]
    print(f"Latest replica directory: {latest_dir}")
    return os.path.join(replica_base, latest_dir)

def get_server_dirs(replica_dir):
    """Get all server directories in the replica directory."""
    server_dirs = []
    for item in os.listdir(replica_dir):
        if item.startswith("server_") and os.path.isdir(os.path.join(replica_dir, item)):
            server_dirs.append(item)
    
    server_dirs.sort(key=lambda x: int(x.split("_")[1]))
    print(f"Found {len(server_dirs)} server directories: {', '.join(server_dirs)}")
    return server_dirs

def get_db_path(replica_dir, server_dir):
    """Get the path to the SQLite database file."""
    db_path = os.path.join(replica_dir, server_dir, "dev", "data_store.sqlite")
    if not os.path.exists(db_path):
        print(f"Database file {db_path} does not exist.")
        return None
    return db_path

def query_transactions(db_path):
    """Query all transactions from the database."""
    conn = sqlite3.connect(db_path)
    cursor = conn.cursor()
    
    cursor.execute("SELECT hash FROM transactions")
    transactions = {binascii.hexlify(row[0]).decode('utf-8') for row in cursor.fetchall()}
    
    conn.close()
    return transactions

def query_utxos(db_path):
    """Query all UTXOs from the database."""
    conn = sqlite3.connect(db_path)
    cursor = conn.cursor()
    
    cursor.execute("SELECT transaction_hash, output_index FROM utxo")
    utxos = {(binascii.hexlify(row[0]).decode('utf-8'), row[1]) for row in cursor.fetchall()}
    
    conn.close()
    return utxos

def query_observation_edges(db_path):
    """Query all observation edges from the database."""
    conn = sqlite3.connect(db_path)
    cursor = conn.cursor()
    
    cursor.execute("SELECT observation_hash, observed_hash FROM observation_edge")
    edges = {(binascii.hexlify(row[0]).decode('utf-8'), binascii.hexlify(row[1]).decode('utf-8')) for row in cursor.fetchall()}
    
    conn.close()
    return edges

def find_differences(data_by_server):
    """Find items that are not common across all servers."""
    if not data_by_server:
        return {}
    
    all_items = set()
    for server, items in data_by_server.items():
        all_items.update(items)
    
    differences = {}
    for item in all_items:
        servers_with_item = [server for server, items in data_by_server.items() if item in items]
        if len(servers_with_item) != len(data_by_server):
            differences[item] = servers_with_item
    
    return differences

def main():
    replica_dir = get_latest_replica_dir()
    if not replica_dir:
        return
    
    server_dirs = get_server_dirs(replica_dir)
    if not server_dirs:
        return
    
    # Query transactions
    transactions_by_server = {}
    for server_dir in server_dirs:
        db_path = get_db_path(replica_dir, server_dir)
        if db_path:
            transactions = query_transactions(db_path)
            transactions_by_server[server_dir] = transactions
            print(f"{server_dir}: Found {len(transactions)} transactions")
    
    # Query UTXOs
    utxos_by_server = {}
    for server_dir in server_dirs:
        db_path = get_db_path(replica_dir, server_dir)
        if db_path:
            utxos = query_utxos(db_path)
            utxos_by_server[server_dir] = utxos
            print(f"{server_dir}: Found {len(utxos)} UTXOs")
    
    # Query observation edges
    edges_by_server = {}
    for server_dir in server_dirs:
        db_path = get_db_path(replica_dir, server_dir)
        if db_path:
            edges = query_observation_edges(db_path)
            edges_by_server[server_dir] = edges
            print(f"{server_dir}: Found {len(edges)} observation edges")
    
    # Find differences
    print("\n=== Transaction Differences ===")
    tx_differences = find_differences(transactions_by_server)
    if tx_differences:
        print(f"Found {len(tx_differences)} transactions that are not common across all servers:")
        for tx_hash, servers in tx_differences.items():
            print(f"Transaction {tx_hash} is present in: {', '.join(servers)}")
    else:
        print("All transactions are common across all servers.")
    
    print("\n=== UTXO Differences ===")
    utxo_differences = find_differences(utxos_by_server)
    if utxo_differences:
        print(f"Found {len(utxo_differences)} UTXOs that are not common across all servers:")
        for (tx_hash, output_index), servers in utxo_differences.items():
            print(f"UTXO {tx_hash}:{output_index} is present in: {', '.join(servers)}")
    else:
        print("All UTXOs are common across all servers.")
    
    print("\n=== Observation Edge Differences ===")
    edge_differences = find_differences(edges_by_server)
    if edge_differences:
        print(f"Found {len(edge_differences)} observation edges that are not common across all servers:")
        for (observation_hash, observed_hash), servers in edge_differences.items():
            print(f"Edge {observation_hash} -> {observed_hash} is present in: {', '.join(servers)}")
    else:
        print("All observation edges are common across all servers.")

if __name__ == "__main__":
    main()
