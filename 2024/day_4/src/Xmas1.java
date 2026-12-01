
import java.io.*;
import java.util.function.Function;
import java.util.ArrayList;

public class Xmas1 {

    final static char[] wordSearch = {'X', 'M', 'A', 'S'};
    static char[][] puzzleInput;
    static int result = 0;

    static class Coordinate {
        int row, col;
        Coordinate(int row, int col) {this.row=row;this.col=col;}; 
    }
    final static ArrayList<Function<Coordinate, Coordinate>> directions = new ArrayList<>() {{
        add(c -> { return new Coordinate(c.row+1, c.col); });
        add(c -> { return new Coordinate(c.row-1, c.col); });

        add(c -> { return new Coordinate(c.row, c.col+1); });
        add(c -> { return new Coordinate(c.row, c.col-1); });

        add(c -> { return new Coordinate(c.row+1, c.col+1); });
        add(c -> { return new Coordinate(c.row-1, c.col-1); });

        add(c -> { return new Coordinate(c.row+1, c.col-1); });
        add(c -> { return new Coordinate(c.row-1, c.col+1); });
    }};


    public static boolean isOutOfBounds(final Coordinate coord) {
       return coord.row < 0 || coord.col < 0 || coord.row >= puzzleInput.length || coord.col >= puzzleInput[0].length;
    }

    public static void count(final Coordinate start) {

        for(int direction = 0; direction < 8; direction++) {
            Coordinate c = start;
            for(int i = 0; i < 4; i++) {
                if( isOutOfBounds(c) ) break;
                else if( wordSearch[i] != puzzleInput[c.row][c.col] ) break;

                if(i == 3) result++;
                c = directions.get(direction).apply(c);
            }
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
            count(new Coordinate(row,col));
        }


        System.out.println(result);

    }

}
