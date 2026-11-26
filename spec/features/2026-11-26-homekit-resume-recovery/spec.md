# 0020 HomeKit connection lifecycle

**Status** Implemented

**Legacy record** 0020. Original status `Completed`.

On the Windows instance, a paired controller successfully verified and read all five devices after a reported interruption. Logs show the connection eventually recovered, but do not identify the cause of the iPhone tile status.

HomeFerry closes a verified HAP session after ten minutes without an inbound request, even when the controller still has event subscriptions. HAP-python's `hap_protocol.py` tracks activity in both directions and has a 90-hour idle fallback. The Apple ADK's `HAPIPAccessoryServer.c` enforces its idle limit only when shutting down or at session capacity.

Use TCP keepalive on verified sessions to detect unreachable peers. Adopt the longer inactivity fallback and count successful outgoing events as activity. Keep the pairing deadline, the connection limit and the write deadline. Handle transient TCP accept errors without ending the listener.

The Rust loopback test advances the timer by 11 minutes after subscribing and verifies delivery of a subsequent event. It reconnects with the saved pairing, checks that subscriptions are scoped to the connection, and confirms delivery after re-subscribing. The test reproduced the old idle disconnect and now passes. On Windows, an independent `aiohomekit` controller exercised mDNS discovery, Pair Setup, Pair Verify, characteristic updates and a reconnect with the same pairing after restart on a different port.
