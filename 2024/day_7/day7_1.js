const fs = require('fs');
const readline = require('readline');

function evaluate(expected, numbers, depth, sum) {
    if(depth == numbers.length) {
        return sum == expected
    }

    if(evaluate(expected, numbers, depth+1, sum + numbers[depth])) return true
    if(evaluate(expected, numbers, depth+1, sum * numbers[depth])) return true
}


function getResult(line) {
    let expectedNumber = Number(line.slice(0, line.indexOf(":")))
    line = line.slice(line.indexOf(":")+2)
    let numbers = line.split(" ").map(function(i) { return Number(i) })

    if(evaluate(expectedNumber, numbers, 1, numbers[0])) {
        return expectedNumber
    }else {
        return 0
    }
}

async function readFile() {
    const fileStream = fs.createReadStream('input')
    const rl = readline.createInterface({ input: fileStream, crlfDelay: Infinity })

    let result = 0
    for await (const line of rl) {
        result += getResult(line)
    }

    console.log(result)
}

readFile()

