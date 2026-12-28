# TODO

* [ ] Distributing keys throughout the space rather than having them be neighbors (scrambled zipfian)
* [ ] Limit the CPU and memory of the containers with --cpus and --memory.
* [ ] Make the migration concurrent. It reads a batch, sends it and only then reads the next one, so the experiment barely benefits from the parallelism between shards.
* [ ] Keep autovacuum from running during the measurements. The shards have just received millions of rows when the resharding starts, so it is a likely source of noise.
* [ ] Compute which keys change shard before reading, so the database returns only the rows that move instead of sending every row to the API
* [ ] Delete by key, with a single `DELETE` per shard
* [ ] Read with `COPY ... TO STDOUT`
* [ ] Read and write in parallel, with one task per shard
