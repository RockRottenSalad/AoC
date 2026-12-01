const fs = require('fs');
const readline = require('readline');

// Same output as this
//  return Number( String(a) + String(b) )
function concatNumbers(a, b) {
    let mult = 10

    while((b / mult) >> 0 != 0) {
        mult *= 10;
    }

    return a * mult + b
}

function evaluate(expected, numbers, depth, sum) {
    if(depth == numbers.length) {
        return sum == expected
    }

    if(evaluate(expected, numbers, depth + 1, sum + numbers[depth])) return true
    if(evaluate(expected, numbers, depth + 1, sum * numbers[depth])) return true
    if(evaluate(expected, numbers, depth + 1, concatNumbers(sum, numbers[depth]))) return true
}


function getResult(line) {
    const indexOfColon = line.indexOf(":")

    let expectedNumber = Number(line.slice(0, indexOfColon))
    line = line.slice(indexOfColon + 2)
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

