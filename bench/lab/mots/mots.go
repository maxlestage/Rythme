package main

import (
	"fmt"
	"os"
	"strconv"
)

func main() {
	n, _ := strconv.ParseInt(os.Args[1], 10, 64)
	counts := map[string]int64{}
	x := int64(42)
	for i := int64(0); i < n; i++ {
		x = (x*1103515245 + 12345) % 2147483648
		counts["mot"+strconv.FormatInt(x/65536%5000, 10)]++
	}
	best, most := "", int64(0)
	for word, c := range counts {
		if c > most || c == most && word < best {
			best, most = word, c
		}
	}
	fmt.Println(len(counts), best, most)
}
