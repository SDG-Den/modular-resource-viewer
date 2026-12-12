# concept

a simple fully configurable system monitor in json, that simply represents command output in a graphical manner.

module types:

- speedometer - 3/4ths circle that fills clockwise from 0 to 100%
- meter - horizontal or vertical meter with a direction, with an optional min and max
- graph - a graph over time (line/bar variants)
- value - shows a prettified value
- raw - shows the raw value
- log - displays the command output as if it was being repeatedly run in a terminal, only keeping the lines that fit on screen (no scrolling)
- bool - shows a green/red circle
- switch - allows encoding any number of colors + text overlays for specific returns from the command


returntype:

returntype is a value that is used to tell the program what the command is giving it as output. the returntype can also be exit for exit code, in which case, the exit code is used as the returned value instead of the actual returned value. returntype allows the program to interpret the value


displaytype:
this is used to tell the program how to show the value to the user. 


grid: the interface is laid out in a grid, the user can define how many grid spaces there are and each module is laid out in its grid space. modules are automatically scaled to fit that grid space and all modules need to be designed to scale both horizontally and vertically where possible, if a module cannot scale further without clipping the edges of its box (for example, speedometer needs to be somewhat square, so if you put it in a 1x10 box) it will not go any bigger in scale and the rest of the box simply retains background color. 


# packaging

needs to be packaged as a userspace application that can be set up to open on a specific monitor if configured that way, must be packaged for both arch and nix. 

