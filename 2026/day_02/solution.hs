module Main where

import Data.List
import Data.Maybe (fromJust, mapMaybe)
import Data.Char (isSpace)

type Color = Int

colorsIndexMap = ['r', 'o', 'y', 'g', 'b', 'v']
numberOfColors = length colorsIndexMap

parseColor :: Char -> Maybe Color
parseColor col = elemIndex col colorsIndexMap

nextColor :: Color -> Color -> (Color, Int)
nextColor from to = (destination, distance)
                    where
                    destination = (from + distance) `mod` numberOfColors
                    distance = if diff <= 0
                               then diff + numberOfColors
                               else diff
                    diff = to - from

part1 :: [Color] -> Int
part1 program = snd $ foldl
                         (\(pos, dist) to -> 
                            let (pos', dist_delta) = nextColor pos to
                            in (pos', dist + dist_delta))
                         (fromJust $ parseColor 'r', 0) program

-- Should've used a Vector or Map for this
colorFreqCount :: [Color] -> [Int]
colorFreqCount xs = map (\x -> (length x) - 1) $ (group . sort) $ [0..numberOfColors-1] ++ xs

colorPriority :: Color -> [Color]
colorPriority col = front ++ back
                    where
                    front = reverse [0..col]
                    back = reverse [(col+1)..(numberOfColors-1)]

part2 :: [Color] -> Int
part2 program = nextStep (fromJust $ parseColor 'r') (colorFreqCount program) 0
                   where
                   nextStep pos freq dist = case (find (\i -> (freq !! i) > 0) $ colorPriority pos) of
                                            Nothing -> dist
                                            Just i -> nextStep pos' freq' dist' 
                                                      where
                                                      (pos', dist_delta) = nextColor pos i
                                                      freq' = decrement i freq
                                                      dist' = dist + dist_delta
                   decrement i freq = front ++ ((x-1) : back)
                                      where
                                      (front, (x : back)) = splitAt i freq

readInput :: IO([Int])
readInput = getContents >>= \xs -> return $ mapMaybe parseColor xs

main :: IO()
main = do
    input <- readInput
    putStr "part 1: "
    print $ part1 input

    putStr "part 2: "
    print $ part2 input
