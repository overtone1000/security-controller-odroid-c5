#!/bin/bash

set -e

echo Importing secrets
source "./software/deploy/scripts/secrets.sh"

echo Setting variables
SSH_DEST=$DEV_USER@$SERVER_IP
XGD_RUNTIME_DIR=/run/user/2000
PULSE_SERVER=unix:/run/user/2000/pulse/native
LINK_DIRECTORY=/kiosk
LINK_NAME=security-controller-core
ENVIRONMENT_DIRECTORY=/kiosk/faux-show-environment
ENVIRONMENT_FILE=$ENVIRONMENT_DIRECTORY/.env
WEB_DIRECTORY=/var/www/internal
NIX_STORE_DIR=$(readlink -f ./software/deploy/nix/result)
DEVICE_NAME="Faux Show"
DEVICE_ID="faux_show"

#Copy build device
echo Copying frontend
ssh -t $SSH_DEST "sudo mkdir -p $WEB_DIRECTORY"
rsync  --rsync-path="sudo rsync" --verbose --recursive --progress --delete software/frontend/build/** $SSH_DEST:$WEB_DIRECTORY

#Restart services
echo Restarting services
ssh -t $SSH_DEST "sudo systemctl restart security-controller-core cage-tty1"