--1663
local inputFile = io.open("input", "rb")
io.input(inputFile)

local map = {}
local guardPosition = {0,0}
local startPosition = {0,0}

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
            startPosition = guardPosition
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

local posAndDirSet = {}
function guardTick()
    if posAndDirSet[posAndDirToString(guardPosition, direction)] then
        return 2
    end
    posAndDirSet[posAndDirToString(guardPosition, direction)] = true

    local nextPos = {guardPosition[1] + direction[1], guardPosition[2] + direction[2]}
    --map[guardPosition[1]][guardPosition[2]] = 'X'

    if outOfBounds(nextPos) then
        return 0
    elseif map[nextPos[1]][nextPos[2]] == '#' then
        local iter = 0
        while map[nextPos[1]][nextPos[2]] == '#' do 
            if iter > 4 then
                return 2
            end
            direction = rotate(direction)
            nextPos = {guardPosition[1] + direction[1], guardPosition[2] + direction[2]}
            iter = iter + 1
        end
--        map[guardPosition[1]][guardPosition[2]] = 'X'
    end

    guardPosition = nextPos
    return 1
end

local result = 0
for row = 1, #map do
    for col = 1, #map[1] do
--        print("row: "..row.." col: "..col)
        if row == startPosition[1] and col == startPosition[2] then
            goto continue
        elseif map[row][col] == '#' then
            goto continue
        end
        guardPosition = startPosition
        direction = {-1,0}
        posAndDirSet = {}
        map[row][col] = '#'
        while true do
            local status = guardTick()
            if status == 2 then
                result = result + 1
                break
            elseif status == 0 then
                break
            end
        end

        map[row][col] = '.'
        ::continue::
    end
end

print(result)

