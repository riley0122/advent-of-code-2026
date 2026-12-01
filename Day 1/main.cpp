#include <string>
#include <fstream>

std::vector<uint16_t> ReadInput();

int main() {
    std::vector<uint16_t> ids = ReadInput();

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
