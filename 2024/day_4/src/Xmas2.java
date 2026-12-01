
import java.io.*;
import java.util.function.Function;
import java.util.ArrayList;

public class Xmas2 {

    final static char[] wordSearch = {'X', 'M', 'A', 'S'};
    static char[][] puzzleInput;
    static int result = 0;

    public static boolean isOutOfBounds(final int row, final int col) {
       return row < 0 || col < 0 || row >= puzzleInput.length || col >= puzzleInput[0].length;
    }

    public static void count(final int row, final int col) {
        if(puzzleInput[row][col] != 'A') return;
        else if( isOutOfBounds(row+1,col+1) 
              || isOutOfBounds(row+1,col-1) 
              || isOutOfBounds(row-1,col+1) 
              || isOutOfBounds(row-1,col-1)) return;

        Function<Character, Character> reverse = (c) -> 
        { if(c == 'M') return 'S'; else return 'M'; };

        Function<Character, Boolean> validChar = (c) -> 
        { if(c == 'M' || c == 'S') return true; else return false; };

        if( validChar.apply(puzzleInput[row+1][col+1]) && puzzleInput[row-1][col-1] == reverse.apply(puzzleInput[row+1][col+1]) ) 
        if( validChar.apply(puzzleInput[row+1][col-1]) && puzzleInput[row-1][col+1] == reverse.apply(puzzleInput[row+1][col-1]) )  {
            result++;
        }

    }

    public static void main(String[] args) throws FileNotFoundException,IOException {

        BufferedReader bf = new BufferedReader(new FileReader(args[0]));

        int line = 1;
        int colLength = bf.readLine().length();
        while(bf.readLine() != null) line++;

        puzzleInput = new char[line][colLength];
        bf.close();

        bf = new BufferedReader(new FileReader(args[0]));

        String input = bf.readLine();
        line = 0;
        while(input != null) {
            for(int i = 0; i < colLength; i++)
                puzzleInput[line][i] = input.charAt(i);

            line++;
            input = bf.readLine();
        }
        bf.close();

        for(int row = 0; row < puzzleInput.length; row++)
        for(int col = 0; col < puzzleInput[0].length; col++) {
            count(row,col);
        }


        System.out.println(result);

    }

}
