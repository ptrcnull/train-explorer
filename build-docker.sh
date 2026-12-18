#!/bin/sh

docker build --build-arg BUILD_COMMIT="$(git rev-parse HEAD)" -t git.ddd.rip/ptrcnull/pkpic-spotter:develop "$@" .
