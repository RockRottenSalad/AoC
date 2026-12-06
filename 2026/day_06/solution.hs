module Main where

import qualified Data.Sequence as Queue
import qualified Data.Map.Strict as M
import Data.Char (isSpace)
import Data.List

type Coord = (Int, Int)
type Vertex = Int
type Graph = M.Map Vertex [Vertex]

type CostMap = M.Map Vertex Int

adj :: Graph -> Vertex -> [Vertex]
adj g v = g M.! v

vertices :: Graph -> [Vertex]
vertices g = M.keys g

addEdge :: Graph -> (Vertex, Vertex) -> Graph
addEdge g (u, v) = M.insert v (u : vadj) $ M.insert u (v : uadj) g
                   where
                   uadj = M.findWithDefault [] u g
                   vadj = M.findWithDefault [] v g

bfs :: Graph -> Vertex -> CostMap
bfs g source = bfs' (Queue.singleton source) (M.singleton source 0)
               where
               bfs' q cost = case Queue.viewl q of
                             Queue.EmptyL -> cost
                             current Queue.:< rest -> 
                              let
                              next = filter (`M.notMember` cost) $ adj g current
                              nextCost = 1 + cost M.! current
                              q' = rest Queue.>< (Queue.fromList next)
                              cost' = foldl (\cost' x -> M.insert x nextCost cost') cost next
                              in bfs' q' cost'

part1 :: Graph -> Vertex
part1 g = center
          where
          [cornerA, cornerB, cornerC, cornerD] = map fst $ M.toList $ M.filter (\v -> length v == 2) g
          cost1 = bfs g cornerA

          otherCorners = [cornerB, cornerC, cornerD]
          furthestDist = maximum $ map (cost1 M.!) otherCorners
          centerDist = furthestDist `div` 2

          -- This isn't diagonally across from corner A
          otherCorner = minimumBy (\x y -> (cost1 M.! x) `compare` (cost1 M.! y)) otherCorners
          cost2 = bfs g otherCorner

          [(center, _)] = M.toList $ M.intersection (M.filter (==centerDist) cost1) (M.filter (==centerDist) cost2)



part2 :: Graph -> Vertex -> [(Vertex, Coord)] -> Coord
part2 g v us = answer
               where
               [cornerA, cornerB, cornerC, cornerD] = map fst $ M.toList $ M.filter (\v -> length v == 2) g
               cost = bfs g cornerA
               otherCorners = [cornerB, cornerC, cornerD]
               otherCorner = minimumBy (\x y -> (cost M.! x) `compare` (cost M.! y)) otherCorners

               possibleACoords = possibleCoords g cornerA us
               possibleOtherCoords = possibleCoords g otherCorner us

               furthestDist = maximum $ map (cost M.!) otherCorners
               width = furthestDist `div` 2
               [(aCoord, otherCoord)] = filter (\((y1, x1), (y2, x2)) -> (abs (y1-y2) == width) || (abs (x1-x2) == width)) $ zip possibleACoords possibleOtherCoords
               [answer] = possibleCoords g v ((cornerA, aCoord) : (otherCorner, otherCoord) : us)

possibleCoords :: Graph -> Vertex -> [(Vertex, Coord)] -> [Coord]
possibleCoords g v us = coord
               where
               coordAndDistToV = map generateCoords $ map (\uc@(u, c) -> (c, (bfs g u) M.! v)) us 
               coord = foldl1 intersect coordAndDistToV
               generateCoords ((y, x), dist) = [(y + y', x + x') | y' <- [-dist..dist], x' <- [-dist..dist], (abs y') + (abs x') == dist]

splitOn :: (Char -> Bool) -> String -> [String]
splitOn pred xs = aux xs
                  where
                  aux [] = []
                  aux xs = let (token, rest) = break pred xs 
                           in token : splitOn pred (dropWhile pred rest)

readInput :: IO(Graph)
readInput = getContents >>= \x -> return (foldl accum M.empty $ lines x)
            where
            accum g line = let
                           [v, us] = splitOn (=='-') line
                           edges = [(read v, u) | u <- map read $ splitOn (==',') us] 
                           in foldl addEdge g edges

main :: IO()
main = do
        input <- readInput
        putStr "Part 1: "
        print $ part1 input

        putStr "Part 2: "
        let (y, x) = part2 input 2026 [(1,(47,30)), (2,(29,59)), (3,(56,35))]
        putStrLn $ show y ++ "," ++ show x

