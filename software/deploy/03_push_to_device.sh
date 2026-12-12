#!/bin/bash

set -e

echo Importing secrets
source "./software/deploy/secrets.sh"

echo Setting variables
SSH_DEST=$DEV_USER@$SERVER_IP
SOFTWARE_DIRECTORY=/home/$DEV_USER/security_controller/
LINK_NAME=backend
FRONTEND_DIRECTORY=$SOFTWARE_DIRECTORY/frontend
NIX_STORE_DIR=$(readlink -f ./software/deploy/nix/result)

echo ssh destination is $SSH_DEST

#Copy build to device
echo Copying backend
nix copy --extra-experimental-features nix-command --to ssh://$SERVER_IP $NIX_STORE_DIR
ssh -t $SERVER_IP " \
    sudo mkdir -p $SOFTWARE_DIRECTORY \
    && sudo rm -f $SOFTWARE_DIRECTORY/$LINK_NAME \
    && sudo ln -s $NIX_STORE_DIR $SOFTWARE_DIRECTORY/$LINK_NAME \
    "

echo Copying frontend
ssh -t $SSH_DEST "mkdir -p $FRONTEND_DIRECTORY"
rsync  --rsync-path="rsync" --verbose --recursive --progress --delete software/frontend/build/** $SSH_DEST:$FRONTEND_DIRECTORY

#Restart services
echo Restarting services
echo CURRENTLY DISABLED
#ssh -t $SSH_DEST "systemctl restart security-controller-backend"