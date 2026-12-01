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

--    if posAndDirSet[posAndDirToString(guardPosition, direction)] then
--        return 2
--    end
--    posAndDirSet[posAndDirToString(guardPosition, direction)] = true

function guardTick(mp, process)

    local nextPos = {guardPosition[1] + direction[1], guardPosition[2] + direction[2]}

    if process(guardPosition, direction) then
        return 2
    end

    if outOfBounds(nextPos) then
        return 1
    elseif mp[nextPos[1]][nextPos[2]] == '#' then
        while mp[nextPos[1]][nextPos[2]] == '#' do 
            direction = rotate(direction)
            nextPos = {guardPosition[1] + direction[1], guardPosition[2] + direction[2]}
        end
    end

    guardPosition = nextPos
    return 0
end

local positions = {}
local otherfields = 0
while guardTick(map, 
    function(pos,dir) 
        positions[pos] = true 
        return false
    end) ~= 1 do
    otherfields = otherfields + 1
end
positions[startPosition] = false

local result = 0
local fields = 0
local posAndDirSet = {}
for k,_ in pairs(positions) do
    fields = fields + 1
    print("pos: "..k[1]..";"..k[2])
    local ch = map[k[1]][k[2]]
    map[k[1]][k[2]] = '#'
    posAndDirSet = {}

    while guardTick(map, 
        function(pos,dir) 
            if posAndDirSet[posAndDirToString(pos,dir)] then
                result = result + 1
                return true
            else
                posAndDirSet[posAndDirToString(pos,dir)] = true
                return false
            end
        end) ~=2 do
        -- Nothing
    end

    map[k[1]][k[2]] = ch
end

print(result)
print(fields)
print(otherfields)

