package main

import (
	"fmt"
	"os"
	"strconv"
)

func made(n, a, b int) []float64 {
	m := make([]float64, n*n)
	for k := range m {
		m[k] = float64((k*a + b) % 10)
	}
	return m
}

func times(a, b []float64, n int) []float64 {
	var c []float64
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			s := 0.0
			for k := 0; k < n; k++ {
				s += a[i*n+k] * b[k*n+j]
			}
			c = append(c, s)
		}
	}
	return c
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	c := times(made(n, 7, 1), made(n, 3, 2), n)
	sum := 0.0
	for _, x := range c {
		sum += x
	}
	fmt.Println(int64(c[0]), int64(c[n*n-1]), int64(sum))
}
