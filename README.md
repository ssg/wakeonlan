# wakeonlan

[![.github/workflows/test.yml](https://github.com/ssg/wakeonlan/actions/workflows/test.yml/badge.svg)](https://github.com/ssg/wakeonlan/actions/workflows/test.yml)

## about

This is my Rust-based implementation for sending Wake on LAN (WoL) packets
to the devices on the network. This was both an exercise to write something 
without AI (because I can't learn when AI writes for me), and improve my 
Rust skills, especially for writing idiomatic Rust.

I needed this because wakeonlan tool in Linux APT repository didn't have 
a Windows port.

## installation

currently, cargo only:

```
cargo install wakeonlan
```

## usage 

The usage is quite similar to [@jpoliv's wakeonlan implementation](https://github.com/jpoliv/wakeonlan).

The simplest way to use it is:

```
wakeonlan 11:22:33:44:55:66
```

where `11:22:33:44:55:66` is the MAC address (aka hardware address)
of the device on the network. When used with the defaults like that, the command
can only wake up a device on the same network as the machine that's sending the magic packet. It does that by using the default broadcast address of 255.255.255.255.

If you need to wake up a device that's at least a hop away from the local network, 
such as another VLAN, you must pass the command a forwardable broadcast address like:

```
wakeonlan -i 10.0.2.255 11:22:33:44:55:66
```

10.0.2.255 in that case is a broadcast address for all devices in the network 10.0.2.0/24. 

The default port for WoL packets is 9, but if you want to specify a different
port for any reason, you can do that with `-p` parameter:

```
wakeonlan -i 10.0.2.255 -p 123 11:22:33:44:55:66
```

That way, WoL packets are sent to the port 123 instead of the default of 9.

### waking up multiple devices

The command supports waking up multiple devices at once. There are two ways for this.
First, you can pass more than one hardware address on the command-line like this:

```
wakeonlan 11:22:33:44:55:66 77:88:99:aa:bb:cc dd:ee:ff:10:20:30
```

The command above wakes up three devices with given hardware addresses on the
same network as the computer that's running the command.

If you want to avoid typing address over an over, you can use a text file
to specify which devices to wake. Then, you can run:

```
wakeonlan -f filename.wol
```

The wol extension is arbitrary. You can use any text file in a format like this:

```
# comments start with '#'
hardware_address ip_address(optional) port(optional)
hardware_address ip_address(optional) port(optional)
...
```

## license
Apache-2.0

Copyright 2026 Sedat Kapanoglu

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
