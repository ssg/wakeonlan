# wakeonlan

[![.github/workflows/test.yml](https://github.com/ssg/wakeonlan/actions/workflows/test.yml/badge.svg)](https://github.com/ssg/wakeonlan/actions/workflows/test.yml)

## about

This is my Rust-based implementation for sending Wake on LAN (WOL) packets
to the devices on the network. This was both an exercise to write something 
without AI (because I can't learn when AI is writing for me), and improving my 
Rust skills, especially for writing idiomatic Rust.

I needed this because wakeonlan tool in Linux APT repository didn't have 
a Windows port.

## usage 

The usage is quite similar to [@jpoliv's wakeonlan implementation](https://github.com/jpoliv/wakeonlan).

