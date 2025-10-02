# Developing an adapter

You will find below guidelines and recommendations for developing an Hermes adapter.

## Error handling considerations

In this section, you will learn how to handle errors in your reader loop and your writer.
In this example, the BP reader loop calls the BGP writer.

The BGP writer must be coded to only log errors that are non-fatal without returning an Err.

The BP reader loop on the other hand, handles an Err from the BGP writer by returning, shutting down its thread, and Hermes.

So an adapter's write function must absolutely match to not return on certain errors, only return on fatal errors that will kill Hermes.
This is the current way that it is done: consider writer errors as fatal.

```rust
    /// Initializes the reader loop with FictitiousBPDaemon, reads route reachability information
    /// from it, then calls the BGP writer hook to send the route reachability information to the
    /// BGP implementation.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn start_reader<T>(&mut self, bgp_write_hook: &mut T) -> Result<(), DaemonError>
    where
        T: BgpWriter + std::marker::Send,
    {
        loop {
     info!("Reading route from FictitiousBPDaemon...");
            match self.read().await {
                Ok(route) => {
                    info!("Sending route to BGP daemon...");
                    bgp_write_hook.write(route).await.map_err(|e| {
                        DaemonError::BpError(BpError::BgpWriterFatalError(e.to_string()))
                    })?;
                }
                Err(DaemonError::FictitiousBPDaemonError(UknownRouteStatus)) => {
                    warn!("Route is neither Up nor Down, ignoring");  // FictitiousBPDaemon-specific error
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
        }
    }
```

```rust
    /// Sends routing information to ImaginaryBGPDaemon
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BgpError> {
        info!("Sending route to ImaginaryBGPDaemon...");
        match write(...)
        .await
        {
            // Route was written to BGP daemon without issues.
            Ok(()) => Ok::<(), BgpError>(()),

            // Non-fatal error is logged and ignored.
            Err(BirdError::BirdConfDupRouteError(e)) => {
                warn!("Error writing route to BIRD config: {e}");
                Ok(())
            }

            // Fatal error is logged, and bubbled up to the BP reader!
            // There, it will error out and the BP reader thread will die, killing Hermes.
            Err(e) => {
                error!("Error writing route: {e}");
                return Err(BgpError::BirdError(e));
            }
        }?;
        info!("Route sent");
        Ok(())
    }
```
