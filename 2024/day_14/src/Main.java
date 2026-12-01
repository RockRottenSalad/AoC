
import java.util.*;
import java.util.function.*;
import java.util.stream.*;
import java.io.*;

public class Main {

    final static int rows = 103;
    final static int cols = 101;

    static class Point {
        int row, col;
        Point(int row, int col) {
            this.row = row;
            this.col = col;
        }
        void add(Point other) { 
            this.row = (this.row + other.row) % rows;
            this.col = (this.col + other.col) % cols;
            if(this.row < 0) {
                this.row = rows + this.row;
            }
            if(this.col < 0) {
                this.col = cols + this.col;
            }
        }
        public String toString() { return "(" + this.row + ", " + this.col + ")";  }
    }

    static class Robot {
        Point p, v;
        Robot(int pc, int pr, int vc, int vr ) { this.p = new Point(pr,pc); this.v = new Point(vr,vc); }
        public String toString() { return "ROBOT - p: " + this.p + ", v: " + this.v;  }
    };

    static void tick(List<Robot> robots) {
        for(Robot r : robots) {
            r.p.add(r.v);
        }
    }

    static int part1(List<Robot> robots) {
        for(int i = 0; i < 100; i++) {
            tick(robots);
        }

        // 0,0 = top left
        // 0,1 = top right
        //
        // 1,0 = bot left
        // 1,1 = bot right
        int[] quads = new int[4];

        for(Robot r : robots) {
            int rowIndex = 0;
            int colIndex = 0;

            if(r.p.row == rows / 2) {
                continue;
            } else if(r.p.row > rows / 2) {
                rowIndex = 1;
            }

            if(r.p.col == cols / 2) {
                continue;
            } else if(r.p.col > cols / 2) {
                colIndex = 1; 
            }

            quads[rowIndex * 2 + colIndex] += 1;

        }

        return quads[0] * quads[1] * quads[2] * quads[3];
    }

    static void part2(List<Robot> robots) {
        int[][] map = new int[rows][cols];

        Runnable clearMap = () -> {
            for(int r = 0; r < rows; r++)
                for(int c = 0; c < cols; c++) 
                    map[r][c] = 0;
        };

        Runnable printMap = () -> {
            for(int r = 0; r < rows; r++) {
                for(int c = 0; c < cols; c++) {
                    System.out.print( map[r][c] );
                }
                System.out.println();
            }
                System.out.println();
                System.out.println();
        };

        final int rect1 = 79;
        final int rect2 = 182;
        final int rect_freq = rect2 - rect1;
        int cur_rect = rect1;

        final int vert1 = 13;
        final int vert2 = 114;
        final int vert_freq = vert2 - vert1;
        int cur_vert = vert1;

        // CHRISMAS TREE FOUND AT SECONDS = 7083
        int seconds = 0;
        for(int i = 0; i < 10000; i++) {

            tick(robots);
            seconds++;

            if(cur_rect == seconds || cur_vert == seconds) {
                clearMap.run();

                for(Robot r : robots) {
                    map[r.p.row][r.p.col] += 1;
                }
                System.out.println("SECONDS: " + seconds);
                printMap.run();

                if(cur_vert == seconds) {
                    cur_vert += vert_freq;
                }else {
                    cur_rect += rect_freq;
                }
            }
        }

    }

    public static void main(String[] args) throws Exception {
        List<Robot> robots = new ArrayList<>();

        Scanner sc = new Scanner(new File("input"));
        while(sc.hasNextLine()) {
            String[] line = sc.nextLine().replaceAll("[pv=]", "").trim().split(" ");
            List<Integer> pTokens = Stream.of(line[0].split(",")).map(s -> Integer.parseInt(s)).collect(Collectors.toList());
            List<Integer> vTokens = Stream.of(line[1].split(",")).map(s -> Integer.parseInt(s)).collect(Collectors.toList());

            robots.add( new Robot(pTokens.get(0), pTokens.get(1), vTokens.get(0), vTokens.get(1) ));
        }
        sc.close();

        //System.out.println("Part 1: " + part1(List.copyOf(robots)));

        part2(robots);


    }
}

