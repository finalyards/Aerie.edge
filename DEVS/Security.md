# Security

```
      ( ca.crt )
      
{ Mini } <---{ wss }--- { Edge }
  |                        |
  `- server.{crt,key}.     `- devXXX.{crt,key} 
```

The `Edge` device(s) have their credentials within their flash NVS filesystem (not yet; eventually).

The `Mini` server has its credentials somehow similarly safe.

The `ca.crt` used for signing these is kept separately; needed for issueing new credentials.

The aim of the system is:

- for `Main` to authenticate incoming `wss` calls, that they arise from known devices. 

	>This counteracts:
	>
	>Someone with physical access to the network (and knowledge of the protocol) can not simply insert their own device that would feed bad (unexpected) data to Mini.

	<p />
	
	>Note: Also the Edge can detect the authenticity of Mini, but this is not important for our use case. If measurements were directed elsewhere, the genuine Mini (and thus the system) would notice that it's missing an edge, and raise a concern.


## Decisions

## TLS 1.3 only (not 1.2)

We can place ourselves in the "TLS 1.3" wave of encryption; there's no need to support the encryption algorithms TLS 1.2 does, because it's our internal system.

Affects: 

- `sdkconfig.defaults`: perhaps saving some binary size (or not)

