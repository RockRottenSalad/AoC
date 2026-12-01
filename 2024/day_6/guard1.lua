--4982
local inputFile = io.open("input", "rb")
io.input(inputFile)

local map = {}
local guardPosition = {0,0}

local direction = {-1,0}

local line = io.read("*line")
while line ~= nil do
    table.insert(map,{})
    for i = 1, #line do
        local ch = line:sub(i,i)
        map[#map][i] = ch
        if ch == '^' then
            guardPosition[1] = #map 
            guardPosition[2] = i 
        end
    end
    line = io.read("*line")
end

function rotate(dir)
    return {dir[2], -1*dir[1]}
end

function positionToString(pos)
    return ""..pos[1]..";"..pos[2]
end

function posAndDirToString(pos,dir)
    return ""..pos[1]..";"..pos[2]..";"..dir[1]..";"..dir[2]
end

function outOfBounds(pos)
    if pos[1] > #map or pos[1] < 1 then
        return true
    elseif pos[2] > #map[1] or pos[2] < 1 then
        return true
    end
    return false
end

function guardTick()
    local nextPos = {guardPosition[1] + direction[1], guardPosition[2] + direction[2]}
    map[guardPosition[1]][guardPosition[2]] = 'X'

    if outOfBounds(nextPos) then
        return false
    elseif map[nextPos[1]][nextPos[2]] == '#' then
        while map[nextPos[1]][nextPos[2]] == '#' do 
            direction = rotate(direction)
            nextPos = {guardPosition[1] + direction[1], guardPosition[2] + direction[2]}
        end
        map[guardPosition[1]][guardPosition[2]] = 'X'
    end

    guardPosition = nextPos
    return true
end

while guardTick() do
    --
end

local result = 0
for i,v in pairs(map) do
    for n,k in pairs(v) do
        io.write(k)
        if k == 'X' then
            result = result + 1
        end
    end
    print()
end

print(result)
