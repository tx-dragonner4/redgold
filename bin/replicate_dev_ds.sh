HOST="$1"
rm -rf ~/.rg/dev/data_store.*;
scp root@$HOST:~/.rg/dev/data_store.sqlite ~/.rg/dev
scp root@$HOST:~/.rg/dev/./data_store.sqlite-wal ~/.rg/dev
scp root@$HOST:~/.rg/dev/./data_store.sqlite-shm ~/.rg/dev