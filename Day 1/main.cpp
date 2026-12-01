#include <algorithm>
#include <vector>
#include <map>
#include <string>
#include <fstream>
#include <iostream>

typedef std::pair<uint16_t, uint8_t> occurance_t;

std::vector<uint16_t> ReadInput();
bool compareOccurances(occurance_t a, occurance_t b);
bool compareOccurancesReverse(occurance_t a, occurance_t b);
void analyzeList(std::vector<occurance_t>);

int main() {
    std::vector<uint16_t> ids = ReadInput();

    std::map<uint16_t, uint8_t> occuranceCounter;

    for (int i = 0; i < ids.size(); i++) {
        uint16_t id = ids[i];
        if (occuranceCounter.count(id) > 0) {
            occuranceCounter[id] = occuranceCounter.at(id) + 1;
        } else {
            occuranceCounter[id] = 1;
        }
    }

    std::vector<occurance_t> occurances;

    for (auto const& x : occuranceCounter) {
        uint16_t id = x.first;
        uint8_t count = x.second;
        occurance_t occurance(id, count);
        occurances.push_back(occurance);
    }

    // Part 1
    std::sort(occurances.begin(), occurances.end(), compareOccurances);
    analyzeList(occurances);

    // Part 2
    std::sort(occurances.begin(), occurances.end(), compareOccurancesReverse);
    analyzeList(occurances);

    return 0;
}

std::vector<uint16_t> ReadInput() {
    std::string currentLine;
    std::ifstream inputFile("input.txt");

    std::vector<uint16_t> inputItems;

    while (std::getline(inputFile, currentLine)) {
        inputItems.push_back(std::stoi(currentLine));
    }

    return inputItems;
}

bool compareOccurances(occurance_t a, occurance_t b) {
    return a.second > b.second;
}

bool compareOccurancesReverse(occurance_t a, occurance_t b) {
    return a.second < b.second;
}

void analyzeList(std::vector<occurance_t> occurances) {
    uint16_t first = occurances.at(0).first;
    uint16_t second = occurances.at(1).first;
    uint16_t third = occurances.at(2).first;

    uint32_t result = first * second * third;

    std::cout << "Top 3 in list multiplied give: " << result << std::endl;
}
