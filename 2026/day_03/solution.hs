module Main where

import qualified Data.Set as Set

type Coordinate = (Int, Int)
type Map = Set.Set Coordinate

add (y1, x1) (y2 ,x2) = (y1 + y2, x1 + x2)
sub (y1, x1) (y2 ,x2) = (y1 - y2, x1 - x2)
rotate (y, x) = (-x, y) -- clockwise 90 degrees

part1 :: Map -> Int
part1 map = Set.foldl (\acc c -> aux acc c (Set.lookupGT c map)) 0 map
            where
            aux acc _ Nothing = acc
            aux acc a@(ay, ax) (Just b@(by, _)) = aux acc' a b'
                                        where
                                        acc' = acc + if foundSquare then 1 else 0
                                        (_, dx) = sub b a 
                                        c = (ay + dx, ax)
                                        d = (ay + dx, ax + dx)

                                        foundSquare = ay == by && (Set.member c map) && (Set.member d map)
                                        b' = Set.lookupGT b map

part2 :: Map -> Int
part2 map = Set.foldl (\acc c -> aux acc c (Set.lookupGT c map)) 0 map
            where
            aux acc _ Nothing = acc
            aux acc a (Just b) = aux acc' a b'
                                 where
                                 acc' = acc + if foundSquare then 1 else 0

                                 dir@(dy, _) = rotate (sub b a)
                                 c = add dir a
                                 d = add dir b

                                 foundSquare = dy >= 0 && (Set.member c map) && (Set.member d map)
                                 b' = Set.lookupGT b map

readInput :: IO(Map)
readInput = getContents >>= return . parseInput
            where
            parseInput str = foldl accum Set.empty $ do
                               (y, line) <- zip [0..] $ lines str
                               (x, ch) <- zip [0..] line
                               [((y, x), ch)]
                               where
                               accum m (coord, '#') = Set.insert coord m
                               accum m _ = m

main :: IO()
main = do 
        input <- readInput

        putStr "part 1: "
        print $ part1 input

        putStr "part 2: "
        print $ part2 input

