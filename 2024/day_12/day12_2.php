<?php

$fp = fopen("testing.txt", "r") or die("FNF");

$input = array();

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

function is_out_of_bounds($point) {
    global $rows;
    global $cols;

    return $point->row < 0 || $point->col < 0
        || $point->row >= $rows || $point->col >= $cols;
}

$directions = array(new Point(1, 0), new Point(0, 1), new Point(-1, 0), new Point(0, -1));
function get_unvisited_edges($point, $region, $visited) {
    global $directions;
    global $input;
    $edges = array();

    foreach ($directions as $dir) {
        $new_point = new Point($point->row + $dir->row, $point->col + $dir->col);
        if(    is_out_of_bounds($new_point) 
            || array_key_exists($new_point->to_string(), $visited)
            || $input[$new_point->row][$new_point->col] != $region) {
            continue;
        }
        array_push($edges, $new_point);
    }

    return $edges;
}

function print_array($array) {
    foreach($array as $x) {
        echo "{$x->to_string()} ";
    }
    echo PHP_EOL;
}
function print_array2($array) {
    foreach($array as $x) {
        echo "{$x} ";
    }
    echo PHP_EOL;
}

$row_directions = array(new Point(1, 0), new Point(-1, 0));
$col_directoins = array(new Point(0, 1), new Point(0, -1));
function get_sides($row_points, $col_points, $region) {
    global $row_directions;
    global $col_directoins;
    global $input;

    //echo "GETTING SIDES FOR REGION: {$region}", PHP_EOL;

    $sides = 0;
    foreach ($row_points as $points) {
        $unchecked_directions = $row_directions;
        foreach($points as $point) {
            $length = count($unchecked_directions);
            for($i = 0; $i < $length; $i++) {
                $new_point = new Point($point->row + $unchecked_directions[$i]->row, $point->col);
                if(!is_out_of_bounds($new_point) 
                    && $input[$new_point->row][$new_point->col] == $region) {
                    continue;
                }

                //echo "empty row: near {$point->to_string()}, at {$new_point->to_string()}", PHP_EOL;
                array_splice($unchecked_directions, $i, 1);
                $length -= 1;
                $i -= 1;
                $sides += 1;
            }

        }
    }

    foreach ($col_points as $points) {
        $unchecked_directions = $col_directoins;
        foreach ($points as $point) {
            $length = count($unchecked_directions);
            for($i = 0; $i < $length; $i++) {
                $new_point = new Point($point->row, $point->col + $unchecked_directions[$i]->col);
                if(!is_out_of_bounds($new_point) 
                    && $input[$new_point->row][$new_point->col] == $region) {
                    continue;
                }
                if($region == 'J') {
                    $input[$new_point->row][$new_point->col] = 'X';
                }

                array_splice($unchecked_directions, $i, 1);
                $length -= 1;
                $i -= 1;
                $sides += 1;
            }
        }
    }

    return $sides;
}

$row_set = array();
$col_set = array();
function get_row($point, $region) {
    global $row_set;
    global $input;

    $row = array();
    if(array_key_exists($point->to_string(), $row_set)) {
        return $row;
    }

    array_push($row, $point);
    $row_set[$point->to_string()] = true;

    $next_point = new Point($point->row, $point->col + 1);
    while(!is_out_of_bounds($next_point) 
        && $input[$next_point->row][$next_point->col] == $region 
        && !array_key_exists($next_point->to_string(), $row_set)) {
        array_push($row, $next_point);
        $row_set[$next_point->to_string()] = true;
        $next_point = new Point($next_point->row, $next_point->col + 1);
    } 
    
    $next_point = new Point($point->row, $point->col - 1);
    while(!is_out_of_bounds($next_point) 
        && $input[$next_point->row][$next_point->col] == $region
        && !array_key_exists($next_point->to_string(), $row_set)) {
        array_push($row, $next_point);
        $row_set[$next_point->to_string()] = true;
        $next_point = new Point($next_point->row, $next_point->col - 1);
    } 
    return $row;
}
function get_col($point, $region) {
    global $col_set;
    global $input;

    $column = array();
    if(array_key_exists($point->to_string(), $col_set)) {
        return $column;
    }

    array_push($column, $point);
    $col_set[$point->to_string()] = true;

    $next_point = new Point($point->row + 1, $point->col);
    while(!is_out_of_bounds($next_point) && 
        $input[$next_point->row][$next_point->col] == $region
        && !array_key_exists($next_point->to_string(), $col_set)) {
        array_push($column, $next_point);
        $col_set[$next_point->to_string()] = true;
        $next_point = new Point($next_point->row + 1, $next_point->col);
    } 
    
    $next_point = new Point($point->row - 1, $point->col);
    while(!is_out_of_bounds($next_point) && 
        $input[$next_point->row][$next_point->col] == $region
        && !array_key_exists($next_point->to_string(), $col_set)) {
        array_push($column, $next_point);
        $col_set[$next_point->to_string()] = true;
        $next_point = new Point($next_point->row - 1, $next_point->col);
    } 
    return $column;
}


$visited = array();
function bfs(Point $point, $region) {
    global $visited;
    global $row_set;
    global $col_set;

    $visited[$point->to_string()] = true;
    $queue = new Queue();
    $queue->add($point);

    $points_at_row = array();
    $points_at_col = array();

    $area = 0;
    while($queue->len > 0) {
        $focus_point = $queue->pop();

        if($region == 'C') {
//           echo "POINT: ", $focus_point->to_string(), PHP_EOL; 
//            foreach( array_keys($points_at_row) as $key  ) {
//                echo "ROW: {$key}", PHP_EOL;
//                print_array($points_at_row[$key]);
//            }
        }

        $column = get_col($focus_point, $region);
        if(count($column) > 0) {
            array_push($points_at_col, $column);
        }

        $row = get_row($focus_point, $region);
        if(count($row) > 0) {
            array_push($points_at_row, $row);
        }

        $area += 1;

        foreach (get_unvisited_edges($focus_point, $region, $visited) as $edge) {
            $visited[$edge->to_string()] = true;
            $queue->add($edge);
        }
    }

    //echo "---------------------------", PHP_EOL;
    //    if($region == 'C') {
    //        foreach( array_keys($points_at_row) as $key  ) {
    //            echo "ROW: {$key}", PHP_EOL;
    //            print_array($points_at_row[$key]);
    //        }
    //        foreach( array_keys($points_at_col) as $key  ) {
    //            echo "COL: {$key}", PHP_EOL;
    //            print_array($points_at_col[$key]);
    //        }
    //    }

    $sides = get_sides($points_at_row, $points_at_col, $region);
    echo "Region: {$region}, Area: {$area}, Sides: {$sides}", PHP_EOL;

    return $sides * $area;
}

$price = 0;
for($r = 0; $r < $rows; $r++) {
    for($c = 0; $c < $cols; $c++ ) {
        $point = new Point($r, $c);
        if(!array_key_exists($point->to_string(), $visited)) {
            $price += bfs($point, $input[$r][$c]);
        }
    }
}

for($r = 0; $r < $rows; $r++) {
    for($c = 0; $c < $cols; $c++ ) {
        echo $input[$r][$c];
    }
    echo PHP_EOL;
}



echo "Price: {$price}", PHP_EOL;

?>
