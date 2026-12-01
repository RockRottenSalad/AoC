#!/bin/python
import sys

pageOrdering = {}

def getMiddle(pages):
    return pages[ len(pages) // 2 ]

def verifyOrder(a,b):
    if b in pageOrdering:
        for num in pageOrdering[b]:
            if num == a: return False
    return True

def validCorrector(pages):
    for i in range(0,len(pages)-1):
        for n in range(i+1,len(pages)):
            if not verifyOrder(pages[i], pages[n]):
                tmp = pages[i]
                pages[i] = pages[n]
                pages[n] = tmp
                return False
    return True

def valid(pages):
    for i in range(0,len(pages)-1):
        for n in range(i+1,len(pages)):
            if not verifyOrder(pages[i], pages[n]): return False
    return True

def main():
    inputStr = input().split("|", 1)
    while len(inputStr) == 2:
        a = int(inputStr[0])
        b = int(inputStr[1])
        if a not in pageOrdering:
            pageOrdering[a] = []
        pageOrdering[a].append(b)
        inputStr = input().split("|", 1)

    sum = 0
    for line in sys.stdin:
        pages = list(map(int, line.split(",")))
        if not valid(pages):
            while not validCorrector(pages):
                continue
            sum += getMiddle(pages)
    print(sum)

if __name__ == "__main__":
    main()

