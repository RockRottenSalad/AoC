package main

import (
    "fmt"
    "os"
    "strconv"
)

type File struct {
    index int
    size int
}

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
            continue
        }
        sum += i*val
    }

    return sum
}

func solve(mem []int, files []File) int {
    var index = 0

    for i := len(files)-1; i >= 0; i-- {
        var searchingSize = files[i].size
        var foundSize = 0
        var foundIndex = 0
        index = 0;
        for foundSize < searchingSize {
            for mem[index] != FREE_BLOCK && index < len(mem) {
                index++;
            }

            if index == len(mem) || index > files[i].index {
                break
            }

            foundIndex = index
            foundSize = 0
            for mem[index] == FREE_BLOCK {
                foundSize += 1
                index++;
            }

        }

        if foundSize >= searchingSize {
            var writeIndex = foundIndex
            for n := 0; n < files[i].size; n++ {
                swap(mem, files[i].index + n, writeIndex)
                writeIndex += 1
            }
        }

    }

//    for i := 0; i < len(mem); i++ {
//        fmt.Printf("%d ", mem[i])
//    }
//    fmt.Println()

    return checksum(mem)
}

func main() {
    var content, _ = os.ReadFile("input")
    var text = string(content);

    var freeBlock = false
    var fileId = -1
    var mem []int
    var files []File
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

            // len(mem) equals the start index of the new file
            files = append(files, File{len(mem), num})
        }

        for n := 0; n < num; n++ {
            mem = append(mem, toAdd)
        }
    }

    var result = solve(mem, files)
    fmt.Println(result)
}
