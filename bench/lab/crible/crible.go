package main

import (
	"fmt"
	"os"
	"strconv"
)

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	prime := make([]bool, n+1)
	for i := range prime {
		prime[i] = true
	}
	for i := 2; i <= n; i++ {
		if prime[i] && i*i <= n {
			for j := i * i; j <= n; j += i {
				prime[j] = false
			}
		}
	}
	found, greatest := 0, 0
	for i := 2; i <= n; i++ {
		if prime[i] {
			found++
			greatest = i
		}
	}
	fmt.Println(found, greatest)
}
