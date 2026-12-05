module Main where

import Parser
import Control.Applicative
import Data.Maybe (fromJust)
import qualified Data.Set as Set

data Button = Push Int 
            | Map Int Int 
            | Mul Int
            | Div Int
            | Octal
            | Backspace
            deriving Show


parseButton :: Parser Button
parseButton = push <|> map <|> mul <|> div <|> bksp <|> oct
              where
              oct = Octal <$ (parseSeq "[oct]")
              bksp = Backspace <$ (parseSeq "[bksp]")
              div = Div <$> (parseSeq "[/" *> parseInt <* parseChar ']')
              mul = Mul <$> (parseSeq "[*" *> parseInt <* parseChar ']')
              map = Map <$> (parseChar '[' *> parseInt <* parseSeq "->") <*> (parseInt <* parseChar ']')
              push = Push <$> (parseChar '[' *> parseInt <* parseChar ']')

parseButtons :: Parser [Button]
parseButtons = parseByTrailingSeperator (parseChar ' ') parseButton

parseMapButton :: Parser Button
parseMapButton = Map <$> (parseChar '[' *> parseInt) <*> (parseSeq "->" *> parseInt <* parseChar ']')

toOctal :: Int -> Int
toOctal 0 = 0
toOctal x = (toOctal $ x `div` 8)*10 + (x `mod` 8)

numMap :: Int -> Int -> Int -> Int
numMap from to number = read $ map (\y -> if y == from' then to' else y) $ show number
                 where
                 from' = toDigitChar from
                 to' = toDigitChar to
                 toDigitChar x = head $ show x

pushButton :: Button -> Int -> Int
pushButton (Push x) number = number * 10 + x
pushButton (Map from to) number = numMap from to number
pushButton (Mul x) number = number * x
pushButton (Div x) number = number `div` x
pushButton (Octal) number = toOctal number
pushButton (Backspace) number = number `div` 10


part1 :: [Button] -> Int
part1 bs = sum $ aux 0 0 Set.empty
           where
           aux 3 y s = Set.insert y s
           aux d y s = let 
                       results = map (\b -> pushButton b y) bs
                       s' = foldl (\s' y' -> aux (d+1) y' s') s results
                       in s'

-- Push Button behavior for part 2
pushButton' :: Button -> Int -> Int
pushButton' button number = if number' > 9999 then number else number'
                            where number' = pushButton button number

part2 :: [Button] -> Int
part2 bs = sum $ aux 0 Set.empty
           where
           aux y s
            | y > 9999 = s
            | otherwise = let
                          results = filter (\y -> Set.notMember y s) $ map (\b -> pushButton' b y) bs
                          s' = Set.union s (Set.fromList results)
                          s'' = foldl (\s' y' -> aux y' s') s' results
                          in s''

readInput :: IO([Button])
readInput = getContents >>= \x -> return $ (fst $ fromJust $ parse parseButtons x)

main :: IO()
main = do
       input <- readInput
       putStr "Part 1: "
       print $ part1 input

       putStr "Part 2: "
       print $ part2 input
