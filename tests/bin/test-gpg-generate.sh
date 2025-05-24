
#!/bin/bash
set -e

# Generate keys
export EXE=./target/debug/redgold
$EXE generate-random-words > ./target/random-words1
$EXE generate-random-words > ./target/random-words2
sleep 2
$EXE --iterations 1 --passfile ./target/random-words1 --phrasefile ./target/random-words2 --index 0 generate-gpg --user "John Doe" --email "john.doe@example.com"

# Verify that secret keys are included in the output
echo "Verifying secret keys in the generated GPG key..."
gpg --list-packets test-key.asc > ./target/gpg-packets.txt

# Check for secret key packets
if grep -q "secret key packet" ./target/gpg-packets.txt || grep -q "secret sub key packet" ./target/gpg-packets.txt; then
  echo "✅ Secret key packets found in the GPG output"
else
  echo "❌ ERROR: No secret key packets found in the GPG output"
  cat ./target/gpg-packets.txt
  exit 1
fi

# Check for user ID packet
if grep -q "user ID packet" ./target/gpg-packets.txt; then
  echo "✅ User ID packet found in the GPG output"
else
  echo "❌ ERROR: No user ID packet found in the GPG output"
  exit 1
fi

# Check for signature packets
if grep -q "signature packet" ./target/gpg-packets.txt; then
  echo "✅ Signature packets found in the GPG output"
else
  echo "❌ ERROR: No signature packets found in the GPG output"
  exit 1
fi

echo "All GPG key components verified successfully!"
