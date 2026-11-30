#!/usr/bin/env bash

set -euxo pipefail

if [ -z "$${1:-}" ]; then
	echo "Provide a version to deploy: ./deploy-version.sh <version>"
	exit 1
fi

version="$1"

# Pull the new version down
docker pull alexanderjackson/f2:$${version}

# Terminate all the existing containers
docker ps -q | xargs -r docker rm -f

# The GID of the `docker` group differs between Ubuntu releases but `f2` runs
# as a non-root user, so it needs the host's GID to use the socket
docker_gid="$(stat -c '%g' /var/run/docker.sock)"

# Start `f2` again
docker run -d --group-add "$${docker_gid}" -v /var/run/docker.sock:/var/run/docker.sock -v /tmp:/tmp -v /mnt:/mnt --network internal ${port_flags} alexanderjackson/f2:$${version} -- --config s3://${config_bucket}/${config_key}
