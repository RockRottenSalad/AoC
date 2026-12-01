#!/usr/bin/perl

my $file = "input";
my $number_of_blinks = 75;

my $input = do {
    local $/ = undef;
    open(my $fh, "<", $file)
        or die("could not open $file: $!");
    <$fh>;
};

my @list = split(' ', $input);

sub log10 { 
    return log($_[0]) / log(10); 
} 

sub count_digits {
    my $num = $_[0];

    if($num == 0) {
        return 1;
    }else {
        return int(log10($num) + 1);
    }
}

sub number_split {
    my $num = $_[0];
    my $digits = $_[1];

    my $split = $digits / 2;

    return int($num / 10**$split), int($num % 10**$split);
}

my %memo;
sub count {
    my $num = $_[0];
    my $depth = $_[1];

    if($depth == $number_of_blinks) {
        return 0;
    }elsif(exists $memo{$num}{$depth}) {
        return $memo{$num}{$depth};
    }elsif($num == 0) {
        $memo{0}{$depth} = count(1, $depth + 1);
        return $memo{0}{$depth};
    }
        
    my $digits = count_digits($num);
    if($digits % 2 != 0) {
        $memo{$num}{$depth} = count($num * 2024, $depth + 1);
        return $memo{$num}{$depth};
    }else{
        my ($left, $right) = number_split($num, $digits);
        $memo{$left}{$depth + 1} = count($left, $depth + 1);
        $memo{$right}{$depth + 1} = count($right, $depth + 1);

        $memo{$num}{$depth} = 1 + $memo{$left}{$depth + 1} + $memo{$right}{$depth + 1};

        return $memo{$num}{$depth};
    }
}

sub blink {
    my $length = scalar @list;

    my $sum = $length;
    for(my $i = 0; $i < $length; $i++) {
        my $tmp = count($list[$i], 0);
        $memo{$list[$i]}{0} = $tmp;
        $sum += $tmp;
    }

    return $sum;
}

print "Result: ", blink(), "\n";


