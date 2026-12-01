#!/usr/bin/perl
my $file = "input";

my $input = do {
    local $/ = undef;
    open my $fh, "<", $file
        or die "could not open $file: $!";
    <$fh>;
};

my @list = split(' ', $input);

sub count_digits {
    my $num = $_[0];
    my $div = 10;
    my $digits = 1;

    while(int($num / $div) > 0) {
        $div *= 10;
        $digits += 1;
    }

    return $digits;
}

sub number_split {
    my $num = $_[0];
    my $digits = $_[1];

    my $mult = 1;
    for(my $i = 0; $i < $digits / 2; $i++) {
        $mult *= 10;
    }

    my $left_num = int($num / $mult);
    my $right_num = 0;
    while($left_num * $mult + $right_num != $num) {
        $right_num += 1;
    }

    return $left_num, $right_num;
}

sub blink {
    my $length = scalar @list;

    for(my $i = 0; $i < $length; $i++) {
        if($list[$i] == 0) {
            $list[$i] = 1;
            next;
        }

        my $digits = count_digits($list[$i]);
        if($digits % 2 != 0) {
            $list[$i] = $list[$i] * 2024;
            next;
        }

        my ($left, $right) = number_split($list[$i], $digits);
        $list[$i] = $left;
        splice(@list, $i+1, 0, $right);

        $length += 1;
        $i += 1;
    }
}

for(my $i = 0; $i < 25; $i++) {
    blink();
}

print "Stones: ", scalar @list;


