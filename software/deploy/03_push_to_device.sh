#!/bin/bash

set -e

echo Importing secrets
source "./software/deploy/scripts/secrets.sh"

echo Setting variables
SSH_DEST=$DEV_USER@$SERVER_IP
SOFTWARE_DIRECTORY=/home/$DEV_USER/security_controller/
BACKEND_DIRECTORY=$SOFTWARE_DIRECTORY/backend
FRONTEND_DIRECTORY=$SOFTWARE_DIRECTORY/frontend

#Copy build device
echo Copying frontend
ssh -t $SSH_DEST "sudo mkdir -p $FRONTEND_DIRECTORY"
rsync  --rsync-path="sudo rsync" --verbose --recursive --progress --delete software/frontend/build/** $SSH_DEST:$FRONTEND_DIRECTORY

#Restart services
echo Restarting services
ssh -t $SSH_DEST "sudo systemctl restart security-controller-backend"