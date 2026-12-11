# Universe API

## Getting Universe Info
```
Usage: rbxcloud universe get [OPTIONS] --universe-id <UNIVERSE_ID> --api-key <API_KEY>

Options:
  -u, --universe-id <UNIVERSE_ID>  Universe ID
  -p, --pretty                     Pretty-print the JSON response
  -a, --api-key <API_KEY>          Roblox Open Cloud API Key [env: RBXCLOUD_API_KEY]
  -h, --help                       Print help
```

### Example
```
$ rbxcloud universe get -p -u 12345 -a MY_KEY
```

## Updating Name
```
Usage: rbxcloud universe update-name [OPTIONS] --universe-id <UNIVERSE_ID> --name <NAME> --api-key <API_KEY>

Options:
  -u, --universe-id <UNIVERSE_ID>  Universe ID
  -n, --name <NAME>                New Universe name
  -p, --pretty                     Pretty-print the JSON response
  -a, --api-key <API_KEY>          Roblox Open Cloud API Key [env: RBXCLOUD_API_KEY]
  -h, --help                       Print help
```

### Example
```
$ rbxcloud universe update-name -n "Experience Name" -p -u 12345 -a MY_KEY
```

## Updating Description
```
Usage: rbxcloud universe update-description [OPTIONS] --universe-id <UNIVERSE_ID> --description <DESCRIPTION> --api-key <API_KEY>

Options:
  -u, --universe-id <UNIVERSE_ID>  Universe ID
  -d, --description <DESCRIPTION>  New Universe description
  -p, --pretty                     Pretty-print the JSON response
  -a, --api-key <API_KEY>          Roblox Open Cloud API Key [env: RBXCLOUD_API_KEY]
  -h, --help                       Print help
```

### Example
```
$ rbxcloud universe update-description -d "Experience description here." -p -u 12345 -a MY_KEY
```

## Restarting Servers
By default, only servers running an outdated version are restarted, and they shut down immediately. Use `--bleed-off` to stop matchmaking to old servers and give players time to move to new ones before they shut down.
```
Usage: rbxcloud universe restart [OPTIONS] --universe-id <UNIVERSE_ID> --api-key <API_KEY>

Options:
  -u, --universe-id <UNIVERSE_ID>
          Universe ID
  -P, --place-ids <PLACE_IDS>
          Only restart these places (repeat or comma-separate). Defaults to every active place
      --all-versions
          Also restart servers already running the latest version
  -b, --bleed-off <BLEED_OFF>
          Stop matchmaking to old servers and shut them down after this many minutes (1-60) instead of immediately
  -a, --api-key <API_KEY>
          Roblox Open Cloud API Key [env: RBXCLOUD_API_KEY]
      --request-timeout <REQUEST_TIMEOUT>
          Maximum seconds to wait for each request to Roblox (0 = no limit) [env: RBXCLOUD_REQUEST_TIMEOUT] [default: 120]
      --proxy <PROXY>
          Proxy URL for all requests (e.g. http://host:port or socks5://host:port). Defaults to the HTTPS_PROXY / HTTP_PROXY / ALL_PROXY environment variables [env: RBXCLOUD_PROXY]
      --show-env-values
          Show environment variable values (e.g. API keys) in help output. Hidden by default to avoid leaking secrets [env: RBXCLOUD_SHOW_ENV_VALUES]
  -h, --help
          Print help
```

### Example
```
$ rbxcloud universe restart -u 12345 -a MY_KEY
```

Restart every server in two places, letting players drain for 10 minutes:
```
$ rbxcloud universe restart -u 12345 -P 111,222 --all-versions -b 10 -a MY_KEY
```
