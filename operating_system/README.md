# ODROID-C5

## Getting the image

This device depends on a custom kernel, so the easiest way to load an OS is with their custom images.

https://wiki.odroid.com/odroid-c5/os_images/ubuntu/ubuntu

The server version is adequate.

Can decompress image file with `unxz IMAGE_FILE.img.xz`

## Flashing

`lsblk` is helpful to find the storage device.

```
IMAGE=imagefile.img
DEVICE=/dev/storage_device
```

```
sudo dd if=$IMAGE of=$DEVICE bs=1M oflag=dsync status="progress"
```

## Access

Attach storage device to board, connect to ethernet, and boot up

Couldn't access via ssh initially. Had to reboot more than once (forums say only once is required), but then ssh started working. Even still, ssh was not configured for the default user, and a monitor and keyboard were necessary.

Default credentials are "odroid:odroid"

## Configuration

### User Addition

First, temporarily enable password authenticatin for ssh
```
sudo grep -rn "PasswordAuthentication" /etc/ssh/
```

Uncomment the line and enable. `PasswordAuthentication yes`

```
USERNAME=your_username
sudo adduser $USERNAME
sudo usermod -aG sudo $USERNAME
sudo mkdir -p /home/$USERNAME/.ssh
sudo chown tyler:tyler .ssh
```

Now, use ssh to copy a public key
Add public ssh key
```
ODROID_IP=ip_address_of_odroid
ssh-copy-id -i ~/.ssh/id_ed25519.pub USERNAME@ODROID_IP
```

### Nix Package Manager
https://nixos.org/download/

```
curl --proto '=https' --tlsv1.2 -L https://nixos.org/nix/install | sh -s -- --daemon
```

Configure to trust build key. `sudo nano /etc/nix/nix.conf` and add `extra-trusted-public-keys=$CONTENTS_OF_PUBLIC_SIGNING_KEY`