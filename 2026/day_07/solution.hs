module Main where

import Data.List
import qualified Data.Map.Strict as M

type LocationName = String
data Location = Exact (Int, Int)
              | Relative (Int, Int) LocationName
              | Between LocationName LocationName
              deriving Show

type Instructions = M.Map LocationName [Location]

simplify :: LocationName -> Instructions -> (Instructions, (Int, Int))
simplify start locs = aux locs start
                      where
                      aux :: Instructions -> LocationName -> (Instructions, (Int, Int))
                      aux locs current = 
                        case M.lookup current locs of
                        Nothing -> (locs, (0,0))

                        Just (Exact coord : _) -> (locs, coord)
                        Just (Relative (dy, dx) relativeTo : _) -> 
                            let 
                            (locs', (y, x)) = aux locs relativeTo
                            coord = (y + dy, x + dx)
                            locs'' = M.insert current [Exact coord] (locs')
                            in (locs'', coord)
                        Just (Between a b : _) -> 
                            let 
                            (locs', (y1, x1)) = aux locs a
                            (locs'', (y2, x2)) = aux locs' b
                            (dy, dx) = ((abs (y2-y1)) `div` 2, (abs (x2-x1)) `div` 2)
                            coord = ((min y1 y2) + dy, (min x1 x2) + dx)
                            locs''' = M.insert current [Exact coord] locs''
                            in (locs''', coord)


part1 :: Instructions -> (Int, Int)
part1 ins = snd $ simplify "SHOVEL" ins

--fullSimplify :: Instructions -> Instructions
--fullSimplify ins = foldl (\ins' loc -> fst $ simplify loc ins') ins $ M.keys ins

parseLine :: String -> (LocationName, Location)
parseLine str = (name, loc)
                where
                loc = parse rest
                (name : _ : rest) = words str
                parse ("at" : coords : _) = Exact $ parseCoord coords
                parse ("between" : a : _ : b : _) = Between a b
                parse (offset : "from" : point : _) = Relative (parseCoord offset) point

                parseCoord coords = let (a, ',' : b) = break (==',') coords
                                    in (parseNum a, parseNum b)

                parseNum ('+' : num) = read num
                parseNum num = read num

readInput :: IO(Instructions)
readInput = getContents >>= \x -> return $ foldl accum M.empty $ map parseLine (lines x)
            where
            accum m (n, l) = M.insert n (l : (M.findWithDefault [] n m)) m

main :: IO()
main = do
       input <- readInput

       putStr "Part 1: "
       print $ part1 input

       putStr "Part 2: "
       putStrLn "TO BE DONE"

--       putStr "RDJ: "
--       print $ snd $ simplify "RDJ" input
--
--       putStr "CM: "
--       print $ snd $ simplify "CM" input
--
--       putStr "HFMTW(between RDJ and CM & between X and CM): "
--       print $ snd $ simplify "HFMTW" input
--
