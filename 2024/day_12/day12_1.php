<?php

$fp = fopen("input", "r") or die("FNF");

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

    function set_next(Node $next) {
        $this->next = $next;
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
            if($this->len == 2) {
                $this->tail = $this->head;
            }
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

function get_perimeter($point, $region) {
    global $directions;
    global $input;

    $perimeter = 0;
    foreach ($directions as $dir) {
        $new_point = new Point($point->row + $dir->row, $point->col + $dir->col);
        if(    !is_out_of_bounds($new_point) 
            && $input[$new_point->row][$new_point->col] == $region) {
            continue;
        }
        $perimeter += 1;
    }

    return $perimeter;
}


$visited = array();
function bfs($point, $region) {
    global $visited;

    $visited[$point->to_string()] = true;
    $queue = new Queue();
    $queue->add($point);

    $perimeter = 0;
    $area = 0;
    while($queue->len > 0) {
        $focus_point = $queue->pop();

        $perimeter += get_perimeter($focus_point, $region);
        $area += 1;

        foreach (get_unvisited_edges($focus_point, $region, $visited) as $edge) {
            $visited[$edge->to_string()] = true;
            $queue->add($edge);
        }
    }

    echo "Region: {$region}, Area: {$area}, Perimeter: {$perimeter}", PHP_EOL;

    return $perimeter * $area;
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


echo "Price: {$price}", PHP_EOL;

?>
