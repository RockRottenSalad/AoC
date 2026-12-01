module Main where

import Data.List

type ContainerID = Int

solution :: [ContainerID] -> (Int, Int)
solution ids = (part1, part2)
                where
                part1 = topThreeProduct $ reverse containers
                part2 = topThreeProduct containers
                topThreeProduct xs = foldl1 (*) $ take 3 $ map snd xs
                containers = sortOn fst $ map (\x -> (length x, head x)) $ (group . sort) ids

readInput :: IO([ContainerID])
readInput = getContents >>= \x -> return $ map read $ lines x

main :: IO()
main = readInput >>= return . solution >>= print


