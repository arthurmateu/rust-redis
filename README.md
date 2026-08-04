# Rust DNS Server

DNS Server project based off [Codecraft's challenge](https://app.codecrafters.io/courses/redis/overview)

## To do

### Challenges

<details><summary>Basics</summary>

- [x] Bind to a port
- [x] Respond to a PING
- [x] Respond to multiple PINGs
- [x] Handle concurrent clients
- [x] Implement the ECHO command
- [x] Implement the SET & GET commands
- [x] Expiry
</details>
<details><summary>Lists</summary>

- [x] Create a list
- [x] Append an element
- [x] Append multiple elements
- [x] List elements (positive indexes)
- [x] List elements (negative indexes)
- [x] Prepend elements
- [x] Query list length
- [ ] Remove an element
- [ ] Blocking retrieval
- [ ] Blocking retrieval with timeout
</details>
<details><summary>Streams</summary>

- [ ] The TYPE command
- [ ] Create a stream
- [ ] Validating entry IDs
- [ ] Partially auto-generated IDs
- [ ] Fully auto-generated IDs
- [ ] Query entries from stream
- [ ] Query with -
- [ ] Query with +
- [ ] Query single stream using XREAD
- [ ] Query multiple streams using XREAD
- [ ] Blocking reads
- [ ] BLocking reads without timeout
- [ ] Blocking reads using $
</details>
<details><summary>Transactions</summary>

- [ ] The INCR command (1/3)
- [ ] The INCR command (2/3)
- [ ] The INCR command (3/3)
- [ ] The MULTI command
- [ ] The EXEC command
- [ ] Empty transaction
- [ ] Queueing commands
- [ ] Executing a transaction
- [ ] The DISCARD command
- [ ] Failures with transactions
- [ ] Multiple transactions
</details>
<details><summary>Optimistic Locking</summary>

- [ ] The WATCH command
- [ ] WATCH inside transaction
- [ ] Tracking key modifications
- [ ] Watching multiple keys
- [ ] Watching missing keys
- [ ] The UNWATCH command
- [ ] Unwatch on EXEC
- [ ] Unwatch on DISCARD
</details>
<details><summary>Replication</summary>

- [ ] Configure listening port
- [ ] The INFO command
- [ ] The INFO command on a replica
- [ ] Initial replication ID and offset
- [ ] Send handshake (1/3)
- [ ] Send handshake (2/3)
- [ ] Send handshake (3/3)
- [ ] Receive handshake (1/2)
- [ ] Receive handshake (2/2)
- [ ] Empty RDB transfer
- [ ] Single-replica propagation
- [ ] Multi-replica propagation
- [ ] Command processing
- [ ] ACKs with no commands
- [ ] ACKs with commands
- [ ] WAIT with no replicas
- [ ] WAIT with no commands
- [ ] WAIT with multiple commands
</details>
<details><summary>RDB Persistence</summary>

- [ ] RDB file config
- [ ] Read a key
- [ ] Read a string value
- [ ] Read multiple keys
- [ ] Read multiple string values
- [ ] Read value with expiry
</details>
<details><summary>AOF Persistence</summary>

- [ ] Default AOF options
- [ ] AOF options from flags
- [ ] Create append-only directory
- [ ] Create append-only file
- [ ] Create manifest file
- [ ] Write a single command
- [ ] Write multiple commands
- [ ] Filter write commands
- [ ] Replay a single command
- [ ] Replay multiple commands
</details>
<details><summary>Pub/Sub</summary>

- [ ] Subscribe to a channel
- [ ] Subscribe to multiple channels
- [ ] Enter subscribed mode
- [ ] PING in subscribed mode
- [ ] Publish a message
- [ ] Deliver messages
- [ ] Unsubscribe
</details>
<details><summary>Sorted Sets</summary>

- [ ] Create a sorted set
- [ ] Add members
- [ ] Retrieve member rank
- [ ] List sorted set members
- [ ] ZRANGE with negative indexes
- [ ] Count sorted set members
- [ ] Retrieve member score
- [ ] Remove a member
</details>
<details><summary>Geospatial Commands</summary>

- [ ] Respond to GEOADD
- [ ] Validate coordinates
- [ ] Store a location
- [ ] Calculate location score
- [ ] Respond to GEOPOS
- [ ] Decode coordinates
- [ ] Calculate distance
- [ ] Search within radius
</details>
<details><summary>Authentication</summary>

- [ ] Respond to ACL WHOAMI
- [ ] Respond to ACL GETUSER
- [ ] The nopass flag
- [ ] The passwords property
- [ ] Setting default user password
- [ ] The AUTH command
- [ ] Enforce authentication
- [ ] Authenticate using AUTH
</details>

## Notes

- `advance_by(n)` still is experimental, therefore I have to abuse `next()` `n` times.
