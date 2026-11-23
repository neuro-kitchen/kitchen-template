# Deploying {{px}}

`Containerfile` builds the command line into an image for batch runs on a GPU server (targets
`nvidia`, the default, and `mesa`). `smoke-test.sh` builds it and runs a pipeline on the CPU runtime.

```bash
podman build -f deploy/Containerfile -t {{px}} .
podman run --rm --device nvidia.com/gpu=all {{px}} doctor
```

Network sessions (`{{px}} serve`: the app and the web page as clients of a server, pairing by a
short code) come with `kitchen-net`. dsp-kitchen's and lucem's `deploy/` show the image then: a
Podman Quadlet unit (`{{px}}-serve.container`), the web page built in, ports for QUIC and HTTPS.
