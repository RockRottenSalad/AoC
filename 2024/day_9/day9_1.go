package main

import (
    "fmt"
    "os"
    "strconv"
)

const FREE_BLOCK = -1

func swap(list []int, a int, b int) {
    var tmp = list[a]
    list[a] = list[b]
    list[b] = tmp
}

func checksum(mem []int) int {
    var sum = 0
    for i, val := range mem {
        if val == FREE_BLOCK {
            break
        }
        sum += i*val
    }

    return sum
}

func solve(mem []int) int {
    var previousFree = 0
    var previousFile = len(mem) - 1
    var index = previousFree

    for true {
        index = previousFree
        for mem[index] != FREE_BLOCK && index < len(mem) {
            index++;
        }
        previousFree = index

        index = previousFile
        for mem[index] == FREE_BLOCK && index > 0 {
            index--;
        }
        previousFile = index

        if previousFree < previousFile {
            swap(mem, previousFree, previousFile)
        }else {
            break
        }
    }

    return checksum(mem)
}

func main() {
    var content, _ = os.ReadFile("input")
    var text = string(content);

    var freeBlock = false
    var fileId = -1
    var mem []int
    for i := 0; i < len(text); i++ {
        var num, _ = strconv.Atoi(string(text[i]))
        var toAdd = 0

        if freeBlock {
            freeBlock = false
            toAdd = FREE_BLOCK
        }else {
            freeBlock = true
            fileId += 1
            toAdd = fileId
        }

        for n := 0; n < num; n++ {
            mem = append(mem, toAdd)
        }
    }

    var result = solve(mem)
    fmt.Println(result)
}
