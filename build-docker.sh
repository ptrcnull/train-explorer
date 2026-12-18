#!/bin/sh

docker build --build-arg COMMIT="$(git rev-parse HEAD)" -t git.ddd.rip/ptrcnull/pkpic-spotter:develop "$@" .
