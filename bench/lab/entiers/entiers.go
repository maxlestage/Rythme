package main

import (
	"fmt"
	"os"
	"strconv"
)

func main() {
	n, _ := strconv.ParseInt(os.Args[1], 10, 64)
	var best, start int64
	for i := int64(1); i < n; i++ {
		x, steps := i, int64(0)
		for x != 1 {
			if x%2 == 0 {
				x = x / 2
			} else {
				x = 3*x + 1
			}
			steps++
		}
		if steps > best {
			best, start = steps, i
		}
	}
	fmt.Println(start, best)
}
