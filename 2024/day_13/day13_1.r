
file = "./input"
A_prize = 3L
B_prize = 1L

add_v <- function(v1, v2, mult) {
    c(v1[1] + (v2[1]*mult), v1[2] + (v2[2]*mult))
}

equals_v <- function(v1, v2) {
    v1[1] == v2[1] && v1[2] == v2[2]
}

print_v <- function(v) {
    print( sprintf("%d;%d", v[1], v[2])  )
}

eval_iter <- function(button_a, button_b, prize_location) {
    start_location <- c(0L,0L)
    best_price <- Inf
    a_press <- 0

    while( a_press < 100 ) {
        a_offset <- add_v(start_location, button_a, a_press)
        b_press <- 0
        while( b_press < 100 ) {
            location <- add_v(a_offset, button_b, b_press);

            if(equals_v(location, prize_location)) {
                price <- (A_prize * a_press) + (B_prize * b_press)
                if(price < best_price) {
                    best_price = price
                }
            }

            b_press = b_press + 1
        }
        a_press = a_press + 1
    }

    return(best_price)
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

    return(eval_iter(a_button, b_button, p_location))
}

inputFile <- function(filepath)  {
    con = file(filepath, "r")
    tokens <- 0L
    while(TRUE) {
        input <- readLines(con, n = 4)
        if(length(input) == 0) {
            break
        }
        tmp <- solve(input[1], input[2], input[3])
        if(tmp < Inf) {
            tokens <- tokens + tmp
        }

    }
    close(con)

    return(tokens)
}

print(inputFile(file))

