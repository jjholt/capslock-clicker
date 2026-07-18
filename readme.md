# Caps clicker
Hold capslock and it spams left or right mouse click, depending on which one you run.

This program is essentially a keylogger, reading raw data from `/dev/input/event*`.
Beware!!

# Compiling from source
Go into `left-clicker` or `right-clicker` and call `cargo build --release`.
Take binary from `/target`

# Usage
call `--keyboard/-k` to define the name of your keyboard. Call `--interval/-i` to define the interval between clicks in ms.
e.g.
`capslock-clicker -k Kinesis -i 100`

Add yourself to the input group (read keyboard)
`sudo usermod -aG input $USER`

Allow writing to uinput without root — create a udev rule:
```bash
echo 'KERNEL=="uinput", GROUP="input", MODE="0660"' \
  | sudo tee /etc/udev/rules.d/99-uinput.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```
