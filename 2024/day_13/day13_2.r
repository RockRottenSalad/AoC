options(scipen=999)

file <- "input"
A_prize <- 3L

is_int <- function(x, tolerance = 0.001) {
  abs(x - round(x)) <= tolerance
}

eval <- function(a, b, p) {
    p[1] <- p[1] + 10000000000000
    p[2] <- p[2] + 10000000000000

    # (a[1]*t1 + b[1]*t2 ) == p[1], (a[2]*t1 + b[2]*t2) == p[2]

    # t1 == -(b[2]*p[1] - b[1]*p[2]) / (a[2]*b[1] - a[1]*b[2]), 
    # t2 == (a[2]*p[1] - a[1]*p[2]) / (a[2]*b[1] - a[1]*b[2])
    a_press <- -(b[2] * p[1] - b[1] * p[2]) / (a[2] * b[1] - a[1] * b[2])
    b_press <-  (a[2] * p[1] - a[1] * p[2]) / (a[2] * b[1] - a[1] * b[2]) 

    if(is_int(a_press) && is_int(b_press)) {
        return(a_press*A_prize + b_press)
    }else {
        return(0)
    }
}

get_field_values <- function(str) {
    unlist(strsplit(unlist(strsplit(str, "[:]"))[2], "[,]"))
}

parse_values <- function(str, token) {
    c(strtoi(unlist(strsplit(str[1], token))[2] ), strtoi(unlist(strsplit(str[2], token))[2] ))
}

solve <- function(button_a_str, button_b_str, prize_location_str) {
    a_button <- parse_values(get_field_values(button_a_str), "[+]")
    b_button <- parse_values(get_field_values(button_b_str), "[+]")
    p_location <- parse_values(get_field_values(prize_location_str), "[=]")

    return(eval(a_button, b_button, p_location))
}

inputFile <- function(filepath)  {
    con <- file(filepath, "r")
    tokens <- 0L
    while(TRUE) {
        input <- readLines(con, n <- 4)
        if(length(input) == 0) {
            break
        }
        tokens <- tokens + solve(input[1], input[2], input[3])

    }
    close(con)

    return(tokens)
}

print(inputFile(file))

