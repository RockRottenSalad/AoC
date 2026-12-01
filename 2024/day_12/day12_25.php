<?php

$fp = fopen("testing.txt", "r") or die("FNF");

$input = array();
$numeric_map = array();

$rows = 0;
while(($line = fgets($fp, 4096)) !== false) {
    $len = strlen($line) - 1;
    for($i = 0; $i < $len; $i++) {
        $input[$rows][$i] = $line[$i];
    }
    $rows += 1;
}
fclose($fp);

$cols = count($input[0]);

class Point {
    public int $row;
    public int $col;

    function __construct($row, $col) {
        $this->row = $row;
        $this->col = $col;
    }

    function to_string() {
        return "{$this->row};{$this->col}";
    }
}

class Node {
    public Point $point;
    public Node $next;

    function __construct($point) {
        $this->point = $point;
    }
}

class Queue {
    public Node $head;
    public Node $tail;
    public int $len;

    function __construct() {
        $this->len = 0;
    }

    function add($point) {
        $new_node = new Node($point);

        if($this->len == 0) {
            $this->head = $new_node;
            $this->tail = $new_node;
        }else {
            $this->tail->next = $new_node;
            $this->tail = $new_node;
        }

        $this->len += 1;
    }

    function pop() {
        $ret_value = NULL;

        if($this->len == 0) {
            return NULL;
        }else if($this->len == 1) {
            $ret_value = $this->head->point;
        }else {
            $ret_value = $this->head->point;
            $this->head = $this->head->next;
        }

        $this->len -= 1;
        return $ret_value;
    }
}


function is_out_of_bounds_input(&$point) {
    global $rows;
    global $cols;

    return $point->row < 0 || $point->col < 0
        || $point->row >= $rows || $point->col >= $cols;
}
function is_out_of_bounds_map($point) {
    global $rows;
    global $cols;

    return $point->row < 0 || $point->col < 0
        || $point->row >= $rows + 2 || $point->col >= $cols + 2;
}

$directions = array(new Point(1, 0), new Point(0, 1), new Point(-1, 0), new Point(0, -1));
$diag = array(new Point(1, 1), new Point(-1, -1), new Point(-1, 1), new Point(1, -1));
function mark_surrounding(Point $point, int $symbol, int $region, &$map) {
    global $directions;

    $double_sides_found = 0;

    foreach($directions as $dir) {
        $new_point = new Point($point->row + $dir->row, $point->col + $dir->col);
        if($map[$new_point->row][$new_point->col] != $region) {
            if($map[$new_point->row][$new_point->col] == $symbol) {
                $double_sides_found += 1;
            }

            $map[$new_point->row][$new_point->col] = $symbol;
        }
    }

    return $double_sides_found;
}

function dfs_recursive(Point $point, Point $dir, &$map, int $id) {
    global $directions;

    if(is_out_of_bounds_map($point)) {
        return;
    }else if( $map[$point->row][$point->col] == 0 ) {
        $map[$point->row][$point->col] = $id;
    }else {
        return;
    }

    dfs_recursive(new Point($point->row + $dir->row, $point->col + $dir->col), $dir, $map, $id);
}

function dfs_mark(Point $point, &$map, int $id) {
    global $directions;

    $dir = $directions[0];
    foreach($directions as $d) {
        $tmp = new Point($point->row + $d->row, $point->col + $d->col);
        if(!is_out_of_bounds_map($tmp) && $map[$tmp->row][$tmp->col] == 0) {
            $dir = $d;
            break;
        }
    }

    dfs_recursive($point, $dir, $map, $id);
}

function solve(Point $point, $region) {
    global $visited;
    global $numeric_map;
    global $rows;
    global $cols;

    $area = 0;
    $sides = 0;

    $region_symbol = -2;
    $blank_symbol = -1;

    $zeroes_row = array();
    for($i = 0; $i < $cols + 2; $i++) {
        array_push($zeroes_row, $blank_symbol);
    }

    $map = array();
    array_push($map, $zeroes_row);
    for($r = 0; $r < $rows; $r++) {
        array_push($map, array());
        array_push($map[$r+1], $blank_symbol);

        for($c = 0; $c < $cols; $c++) {
            $char = $blank_symbol;
            if($numeric_map[$r][$c] == $region) {
                $char = $region_symbol;
                $area += 1;
            }
            array_push($map[$r+1], $char);
        }
        array_push($map[$r+1], $blank_symbol);
    }
    array_push($map, $zeroes_row);

    for($r = 1; $r <= $rows+1; $r++) {
        for($c = 1; $c <= $cols+1; $c++) {
            if($map[$r][$c] == $region_symbol) {
                $sides += mark_surrounding(new Point($r, $c), 0, $region_symbol, $map);
            }
        }
    }

    $id = 0;
    for($r = 0; $r <= $rows+1; $r++) {
        for($c = 0; $c <= $cols+1; $c++) {
            if($map[$r][$c] == 0) {
                $id += 1;
                dfs_mark(new Point($r, $c), $map, $id);
            }
        }
    }

    $sides += $id;

    echo "Region: {$region}, Area: {$area}, Sides: {$sides}, ID: {$id}", PHP_EOL;
    return $sides * $area;
}

function numeric_dfs_marker(Point $point, int $id, &$map, $region) {
    global $input;
    global $directions;

    if(is_out_of_bounds_input($point) || $input[$point->row][$point->col] != $region || $map[$point->row][$point->col] == $id) {
        return;
    }

    $map[$point->row][$point->col] = $id;

    numeric_dfs_marker(new Point($point->row + $directions[0]->row, $point->col + $directions[0]->col), $id, $map, $region);
    numeric_dfs_marker(new Point($point->row + $directions[1]->row, $point->col + $directions[1]->col), $id, $map, $region);
    numeric_dfs_marker(new Point($point->row + $directions[2]->row, $point->col + $directions[2]->col), $id, $map, $region);
    numeric_dfs_marker(new Point($point->row + $directions[3]->row, $point->col + $directions[3]->col), $id, $map, $region);
}

function create_numeric_map() {
    global $input;
    global $rows;
    global $cols;
    global $numeric_map;

    for($r = 0; $r < $rows; $r++) {
        array_push($numeric_map, array());
        for($c = 0; $c < $cols; $c++) {
            array_push($numeric_map[$r], 0);
        }
    }

    $id = 0;
    for($r = 0; $r < $rows; $r++) {
        for($c = 0; $c < $cols; $c++) {
            if($numeric_map[$r][$c] == 0) {
                $id += 1;
                numeric_dfs_marker(new Point($r, $c), $id, $numeric_map, $input[$r][$c]);
            }
        }
    }


}

create_numeric_map();

$price = 0;
$visited_regions = array();
for($r = 0; $r < $rows; $r++) {
    for($c = 0; $c < $cols; $c++ ) {
        $point = new Point($r, $c);
        if(!array_key_exists($numeric_map[$r][$c], $visited_regions)) {
            $visited_regions[$numeric_map[$r][$c]] = true;
            $price += solve($point, $numeric_map[$r][$c]);
        }
    }
}

echo "Price: {$price}", PHP_EOL;

?>
