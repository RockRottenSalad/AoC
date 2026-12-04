module Main where

import Data.Maybe (isNothing, isJust, fromJust)
import Data.List
import qualified Data.IntMap.Strict as M

data Color = Red | Orange | Yellow | Green | Blue | Violet deriving (Show, Eq, Ord)

colorMap = [('r', Red), ('o', Orange), ('y', Yellow), ('g', Green), ('b', Blue), ('v', Violet)]

parseColor :: Char -> Maybe Color
parseColor x = snd <$> find ((==x) . fst) colorMap
               
parseColorSequence :: String -> [Maybe Color]
parseColorSequence = map parseColor

solve :: [Maybe Color] -> Maybe Int
solve xs = (+1) <$> (findIndex id $ map aux [1..upperBound])
            where
            aux i = isCorrect M.empty $ stridedIndex i
            upperBound = length xs
            stridedIndex i = zip xs $ map (`mod` i) [0..]
            isCorrect :: M.IntMap Color -> [(Maybe Color, Int)] -> Bool
            isCorrect m [] = True
            isCorrect m ((Nothing, _) : cols) = isCorrect m cols
            isCorrect m ((Just c, index) : cols) = case M.lookup index m of
                                                        Nothing -> isCorrect (M.insert index c m) cols
                                                        Just c' -> if c' /= c
                                                                   then False
                                                                   else isCorrect m cols
part1 :: [[Maybe Color]] -> Int
part1 xs = sum $ map (fromJust . solve) xs

part2 :: [[Maybe Color]] -> Int
part2 = fromJust . solve . concat
                                    
readInput :: IO([[Maybe Color]])
readInput = getContents >>= \x -> return $ map parseColorSequence $ lines x

main :: IO()
main = do
    input <- readInput
    putStr "Part 1: "
    print $ part1 input

    putStr "Part 2: "
    print $ part2 input
