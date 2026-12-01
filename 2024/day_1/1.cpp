
#include<iostream>
#include<vector>
#include<algorithm>
#include<cmath>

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
        sum += std::abs( listA[i] - listB[i] );
    }

    std::cout << sum << "\n";

    return 0;
}


