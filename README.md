# RocksDB Checkpointer

Creates checkpoints of RocksDB database for safe backup and replication using rsync and lsyncd.

# How to use:

Run it every hour and sync `<checkpoints_dir>/checkpoint_prev` to your server. Note that `checkpoint_prev` dir is the most stable and corruption proof checkpoint but if you run it every hour it will be **AT LEAST 1 HOUR BEHIND**, so you're losing 1hr worth of data.

You can sync both `checkpoint_prev` and `checkpoint_current` dirs and just hope for the best that the `checkpoint_current` will be fully intact. But also this way you'll need twice the storage.

**NOTE:** syncing with rsync and etc needs them to convert the hardlinks into actual files. In rsync it can be done by using the `-a` and `--no-hard-links` args.

# Systemd Services:

**/etc/systemd/system/checkpointer.service**
```toml
[Unit]
Description=Conduwuit RocksDB Checkpointer
[Service]
Type=oneshot
ExecStart=/usr/local/bin/checkpointer /var/lib/conduwit/db /var/lib/conduwit/checkpoints
LimitNOFILE=1048576 # Increase if you have a very large database
# retry checkpointing if a file is still used by primary connection
Restart=on-failure
RestartSec=30
StartLimitBurst=10
```
**/etc/systemd/system/checkpointer.timer**
```toml
[Unit]
Description=Run checkpointer on timer
[Timer]
OnBootSec=10min
OnUnitActiveSec=60min # Increase
Persistent=true
[Install]
WantedBy=timers.target
```
# Licensing:

This is published under APACHE2 License.
