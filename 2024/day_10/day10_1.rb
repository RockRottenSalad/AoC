require 'set'

Coordinate = Struct.new(:row, :col)

filename = "input"
$input = Array.new()

File.foreach(filename).with_index do |line, line_num|
  $input.push(Array.new())
  line[0..-2].split("").each do |ch|
    $input.at(line_num).push(Integer(ch))
  end
end

def is_out_of_bounds(coordinate)
  if coordinate.row < 0 || coordinate.col < 0 || coordinate.row >= $input.length || coordinate.col >= $input.at(0).length
    return true
  end
  return false
end

$visited = Set.new()

def dfs(coordinate, previous_height)
  if is_out_of_bounds(coordinate)
    return 0
  elsif $input.at(coordinate.row).at(coordinate.col) != previous_height + 1
    return 0
  elsif $visited.include? coordinate
    return 0
  elsif $input.at(coordinate.row).at(coordinate.col) == 9
    $visited.add(coordinate)
    return 1
  end

  $visited.add(coordinate)

  sum = 0
  sum += dfs(Coordinate.new(coordinate.row+1, coordinate.col), $input.at(coordinate.row).at(coordinate.col))
  sum += dfs(Coordinate.new(coordinate.row, coordinate.col+1), $input.at(coordinate.row).at(coordinate.col))
  sum += dfs(Coordinate.new(coordinate.row-1, coordinate.col), $input.at(coordinate.row).at(coordinate.col))
  sum += dfs(Coordinate.new(coordinate.row, coordinate.col-1), $input.at(coordinate.row).at(coordinate.col))

  return sum
end

result = 0
for row in 0..$input.length-1 do
  for col in 0..$input.at(0).length-1 do
    if $input.at(row).at(col) == 0
      $visited.clear()
      result += dfs(Coordinate.new(row,col), -1)
    end
  end
end

puts result

