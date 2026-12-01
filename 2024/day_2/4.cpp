
#include<iostream>
#include<vector>
#include<string>
#include<cmath>
#include<algorithm>

bool isSafe(const std::vector<int>& list) {
    int len = list.size();
    bool (*comparator)(int,int) = [](int a, int b){ return a > b; };

    bool determinedDirection = false;
    for(int i = 0; i < len-1; i++) {
        if( std::abs(list[i] - list[i+1]) > 3 ) return false;

        if(determinedDirection && !comparator(list[i], list[i+1])) return false;
        else if(list[i] > list[i+1]) determinedDirection = true;
        else if(list[i] < list[i+1]) {
            determinedDirection = true;
            comparator = [](int a, int b){ return a < b; };
        }
        else if(list[i] == list[i+1]) return false;

    }

    return true;
}

bool problemDampener(const std::vector<int>& list) {

    std::vector<int> removedElement;
    std::copy(list.begin(), list.end(), std::back_inserter(removedElement));

    const int listLen = removedElement.size();
    for(int i = 0; i < listLen; i++) {
        removedElement.erase(removedElement.begin() + i);
        if(isSafe(removedElement)) return true;

        removedElement.clear();
        std::copy(list.begin(), list.end(), std::back_inserter(removedElement));
    }

    return false;
}

int main(int argc, char **argv) {

    std::vector<int> list;

    int safe = 0;
    std::string str;
    while(std::getline(std::cin, str)) {
        list.clear();

        int len = str.length();

        int prev = 0;
        int index = str.find(" ", 0);
        while(index != std::string::npos) {
            list.push_back(std::stoi(str.substr(prev, index-prev)));
            prev = index;
            index = str.find(" ", prev+1);
        }
        list.push_back(std::stoi(str.substr(str.find_last_of(" "))));

        if(isSafe(list)) safe++;
        else if(problemDampener(list)) safe++;
    }

    std::cout << safe << std::endl;

    return 0;
}


