
#include<iostream>
#include<vector>
#include<algorithm>
#include<cmath>
#include<unordered_map>

std::unordered_map<int, int> memo;

int countOccurences(const std::vector<int>& list, const int num) {
    if(memo.count(num) == 0) {
        int occurences = 0;
        std::for_each(list.begin(), list.end(), [&occurences,num](int x){ if(x == num) occurences++;});
        memo[num] = occurences;
    }

    return memo[num];
}

int main(int argc, char **argv) {

    std::vector<int> listA;
    std::vector<int> listB;

    std::string str;
    while(std::getline(std::cin, str)) {
        const int i1 = str.find(" ");
        const int i2 = str.find_first_not_of(" ", i1);

        listA.push_back( std::stoi( str.substr(0, i1) ));
        listB.push_back( std::stoi( str.substr(i2) ));
    }

    std::sort(listA.begin(), listA.end());
    std::sort(listB.begin(), listB.end());

    int sum = 0;
    const int listLen = listA.size();
    for(int i = 0; i < listLen; i++) {
        const int numberToLookFor = listA[i];
        sum += numberToLookFor * countOccurences(listB, numberToLookFor);

    }

    std::cout << sum << "\n";

    return 0;
}


