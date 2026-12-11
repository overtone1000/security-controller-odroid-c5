# ODROID-C5

## Getting the image

This device depends on a custom kernel, so the easiest way to load an OS is with their custom images.

https://wiki.odroid.com/odroid-c5/os_images/ubuntu/ubuntu

The server version is adequate.

Can decompress image file with `unxz IMAGE_FILE.img.xz`

## Flashing

`lsblk` is helpful to find the output device.

```
IMAGE=imagefile.img
DEVICE=/dev/target_device
```

```
sudo dd if=$IMAGE of=$DEVICE bs=1M oflag=dsync status="progress"
```

## Access

Attach device to board, connect to ethernet, and boot up

Default credentials are "odroid:odroid"

## Configuration

1. Add sudo user with ssh keys:

