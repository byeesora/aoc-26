#include <iostream>
#include <vector>
#include <string>
#include <unordered_map>

using std::vector;
using std::string;
using std::unordered_map;

vector<int> parse() {
    string line;
    vector<int> ids;

    while(std::getline(std::cin, line)) {
        ids.push_back(std::stoi(line));
    }

    return ids;
}

vector<int> kMostCommon(int k, vector<int> ids) {
   unordered_map<int, int> counters; 
   vector<int> commonVec;

   for (auto id: ids) {
        if (!counters.count(id)) counters[id] = 0;
        counters[id] += 1;
   }

   for (int i = 0; i < k; i++) {
        int mostCommon = counters.begin()->first;
        for (const std::pair<const int, const int>& pair : counters) {
            int id = pair.first;
            int counter = pair.second;

            if (counter > counters[mostCommon]) mostCommon = id;
        }
        commonVec.push_back(mostCommon);
        counters.erase(mostCommon);
   }

   return commonVec;
}


int main() {
    vector<int> ids = parse();
    vector<int> kMostCommons = kMostCommon(3, ids);

    int res = 1;

    for (int id : kMostCommons) {
        std::cout << id << "\n";
        res *= id;
    }
    std::cout << "RESULT: " << res << "\n";
}

