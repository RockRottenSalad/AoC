
#include<stdio.h>
#include<string.h>
#include<stdlib.h>
#include<stdbool.h>

long concatNumbers(long a, long b) {
    long mult = 10;
    while(b / mult != 0) {
        mult *= 10;
    }

    return a * mult + b;
}

bool evaluate(const long expected, const long *numbers, const long length, const long depth, const long result) {
    if(depth == length) return result == expected;

    if(evaluate(expected, numbers, length, depth + 1, result + numbers[depth])) return true;
    if(evaluate(expected, numbers, length, depth + 1, result * numbers[depth])) return true;
    if(evaluate(expected, numbers, length, depth + 1, concatNumbers(result, numbers[depth]))) return true;

    return false;
}

int main(void) {
    FILE *fd = fopen("input", "rb");

    size_t bufferSize = 100;
    char buffer[bufferSize];
    char *bufferPtr = buffer;

    char *token, *endChar;

    long total;
    long numbers[100];
    long result = 0;
    while(getline(&bufferPtr, &bufferSize, fd) > 0 ) {
        token = strtok(buffer, " ");
        total = strtol(token, &endChar, 10);

        token = strtok(NULL, " ");
        long len = 0;
        while(token != NULL) {
            numbers[len] = strtol(token, &endChar, 10);
            token = strtok(NULL, " ");
            len++;
        }

        if(evaluate(total, numbers, len, 1, numbers[0])) {
            result += total;
        }
        memset(buffer, 0, bufferSize);
    }

    fclose(fd);

    printf("%ld\n", result);

    return 0;
}

