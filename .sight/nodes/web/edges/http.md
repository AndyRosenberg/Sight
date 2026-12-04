In a browser there is no process to call, so `sight serve` stands in for it. The bridge posts the same questions to loopback and reads back the same JSON, which is why the two hosts share one API module: the questions are defined once in `sight_core::api`, and the Tauri command and the HTTP route are two ways to reach them.

The server binds loopback only and still defends itself, because a local port is reachable by any page the browser has open.
