// xNVSE capture plugin for the OpenFNV parity oracle.
//
// Builds as a 32-bit Windows DLL and stays outside the Rust workspace. The
// plugin only uses xNVSE's public plugin interface and the game's script
// language: it reads jobs, runs their steps, and writes JSON-line traces and
// diagnostic screenshots into the configured private capture directory.

#include <windows.h>

#include <algorithm>
#include <chrono>
#include <cctype>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <locale>
#include <map>
#include <sstream>
#include <string>
#include <vector>

namespace fs = std::filesystem;

namespace {

constexpr uint32_t packed_version(uint32_t major, uint32_t minor, uint32_t build, uint32_t sub) {
    return ((major & 0xffu) << 24) | ((minor & 0xffu) << 16) | ((build & 0xfffu) << 4) | (sub & 0xfu);
}

constexpr uint32_t kMinNvse = packed_version(6, 4, 9, 0);
constexpr uint32_t kRuntime = packed_version(4, 0, 525, 0);
constexpr uint32_t kRuntimeNogore = packed_version(4, 0, 525, 1);
constexpr uint32_t kInterfaceMessaging = 2;
constexpr uint32_t kInterfaceConsole = 1;
constexpr uint32_t kInterfaceScript = 6;
constexpr uint32_t kMessagePostLoadGame = 8;
constexpr uint32_t kMessageMainGameLoop = 20;
constexpr uint32_t kPluginVersion = 1;

constexpr uint8_t kElementInvalid = 0;
constexpr uint8_t kElementNumber = 1;
constexpr uint8_t kElementForm = 2;
constexpr uint8_t kElementString = 3;
constexpr uint8_t kElementArray = 4;

constexpr uint32_t kKeyEnd = 0x23;

struct PluginInfo {
    uint32_t info_version;
    const char* name;
    uint32_t version;
};

struct NvseInterface {
    uint32_t nvse_version;
    uint32_t runtime_version;
    uint32_t editor_version;
    uint32_t is_editor;
    void* register_command;
    void* set_opcode_base;
    void* (*query_interface)(uint32_t id);
    uint32_t (*get_plugin_handle)();
    void* register_typed_command;
    const char* (*get_runtime_directory)();
    uint32_t is_nogore;
    void* init_expression_evaluator_utils;
    void* register_typed_command_version;
};

struct Message {
    const char* sender;
    uint32_t type;
    uint32_t data_len;
    void* data;
};

struct MessagingInterface {
    uint32_t version;
    bool (*register_listener)(uint32_t handle, const char* sender, void (*callback)(Message*));
    bool (*dispatch)(uint32_t sender, uint32_t type, void* data, uint32_t data_len, const char* receiver);
};

struct ConsoleInterface {
    uint32_t version;
    bool (*run_script_line)(const char* line, void* ref);
    bool (*run_script_line2)(const char* line, void* ref, bool suppress);
};

struct alignas(8) Element {
    union {
        char* str;
        void* arr;
        void* form;
        double num;
    } data;
    uint8_t type;
    uint8_t padding[7];
};

struct ScriptInterface {
    bool (*call_function)(void* script, void* calling, void* container, Element* result, uint8_t num_args, ...);
    void* get_function_params;
    void* extract_args_ex;
    void* extract_format_string_args;
    void* call_function_alt;
    void* (*compile_script)(const char* text);
    void* (*compile_expression)(const char* expression);
    size_t(__stdcall* decompile_to_buffer)(void* script, FILE* stream, char* buffer);
};

struct Json {
    enum class Type { Null, Bool, Number, String, Array, Object };
    Type type = Type::Null;
    bool boolean = false;
    double number = 0.0;
    std::string string;
    std::vector<Json> array;
    std::map<std::string, Json> object;

    const Json* find(const std::string& key) const {
        if (type != Type::Object) {
            return nullptr;
        }
        auto it = object.find(key);
        return it == object.end() ? nullptr : &it->second;
    }

    std::string text(const std::string& fallback = {}) const {
        return type == Type::String ? string : fallback;
    }

    double value(double fallback = 0.0) const {
        return type == Type::Number ? number : fallback;
    }
};

class JsonParser {
public:
    explicit JsonParser(const std::string& input) : input_(input) {}

    bool parse(Json& out) {
        skip();
        if (!parse_value(out)) {
            return false;
        }
        skip();
        return pos_ == input_.size();
    }

private:
    const std::string& input_;
    size_t pos_ = 0;

    void skip() {
        while (pos_ < input_.size() && std::isspace(static_cast<unsigned char>(input_[pos_]))) {
            ++pos_;
        }
    }

    bool parse_value(Json& out) {
        skip();
        if (pos_ >= input_.size()) {
            return false;
        }
        const char c = input_[pos_];
        if (c == '{') {
            return parse_object(out);
        }
        if (c == '[') {
            return parse_array(out);
        }
        if (c == '"') {
            out.type = Json::Type::String;
            return parse_string(out.string);
        }
        if (c == 't' && input_.compare(pos_, 4, "true") == 0) {
            out.type = Json::Type::Bool;
            out.boolean = true;
            pos_ += 4;
            return true;
        }
        if (c == 'f' && input_.compare(pos_, 5, "false") == 0) {
            out.type = Json::Type::Bool;
            out.boolean = false;
            pos_ += 5;
            return true;
        }
        if (c == 'n' && input_.compare(pos_, 4, "null") == 0) {
            out.type = Json::Type::Null;
            pos_ += 4;
            return true;
        }
        return parse_number(out);
    }

    bool parse_object(Json& out) {
        out.type = Json::Type::Object;
        ++pos_;
        skip();
        if (pos_ < input_.size() && input_[pos_] == '}') {
            ++pos_;
            return true;
        }
        while (pos_ < input_.size()) {
            skip();
            std::string key;
            if (!parse_string(key)) {
                return false;
            }
            skip();
            if (pos_ >= input_.size() || input_[pos_] != ':') {
                return false;
            }
            ++pos_;
            Json value;
            if (!parse_value(value)) {
                return false;
            }
            out.object.emplace(std::move(key), std::move(value));
            skip();
            if (pos_ >= input_.size()) {
                return false;
            }
            if (input_[pos_] == '}') {
                ++pos_;
                return true;
            }
            if (input_[pos_] != ',') {
                return false;
            }
            ++pos_;
        }
        return false;
    }

    bool parse_array(Json& out) {
        out.type = Json::Type::Array;
        ++pos_;
        skip();
        if (pos_ < input_.size() && input_[pos_] == ']') {
            ++pos_;
            return true;
        }
        while (pos_ < input_.size()) {
            Json value;
            if (!parse_value(value)) {
                return false;
            }
            out.array.push_back(std::move(value));
            skip();
            if (pos_ >= input_.size()) {
                return false;
            }
            if (input_[pos_] == ']') {
                ++pos_;
                return true;
            }
            if (input_[pos_] != ',') {
                return false;
            }
            ++pos_;
        }
        return false;
    }

    static void append_utf8(std::string& out, uint32_t cp) {
        if (cp <= 0x7f) {
            out.push_back(static_cast<char>(cp));
        } else if (cp <= 0x7ff) {
            out.push_back(static_cast<char>(0xc0 | (cp >> 6)));
            out.push_back(static_cast<char>(0x80 | (cp & 0x3f)));
        } else if (cp <= 0xffff) {
            out.push_back(static_cast<char>(0xe0 | (cp >> 12)));
            out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3f)));
            out.push_back(static_cast<char>(0x80 | (cp & 0x3f)));
        } else {
            out.push_back(static_cast<char>(0xf0 | (cp >> 18)));
            out.push_back(static_cast<char>(0x80 | ((cp >> 12) & 0x3f)));
            out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3f)));
            out.push_back(static_cast<char>(0x80 | (cp & 0x3f)));
        }
    }

    bool parse_hex4(uint32_t& value) {
        if (pos_ + 4 > input_.size()) {
            return false;
        }
        value = 0;
        for (int i = 0; i < 4; ++i) {
            const char c = input_[pos_++];
            value <<= 4;
            if (c >= '0' && c <= '9') {
                value |= static_cast<uint32_t>(c - '0');
            } else if (c >= 'a' && c <= 'f') {
                value |= static_cast<uint32_t>(10 + c - 'a');
            } else if (c >= 'A' && c <= 'F') {
                value |= static_cast<uint32_t>(10 + c - 'A');
            } else {
                return false;
            }
        }
        return true;
    }

    bool parse_string(std::string& out) {
        if (pos_ >= input_.size() || input_[pos_] != '"') {
            return false;
        }
        ++pos_;
        out.clear();
        while (pos_ < input_.size()) {
            const char c = input_[pos_++];
            if (c == '"') {
                return true;
            }
            if (c != '\\') {
                out.push_back(c);
                continue;
            }
            if (pos_ >= input_.size()) {
                return false;
            }
            const char e = input_[pos_++];
            switch (e) {
                case '"': out.push_back('"'); break;
                case '\\': out.push_back('\\'); break;
                case '/': out.push_back('/'); break;
                case 'b': out.push_back('\b'); break;
                case 'f': out.push_back('\f'); break;
                case 'n': out.push_back('\n'); break;
                case 'r': out.push_back('\r'); break;
                case 't': out.push_back('\t'); break;
                case 'u': {
                    uint32_t cp = 0;
                    if (!parse_hex4(cp)) {
                        return false;
                    }
                    append_utf8(out, cp);
                    break;
                }
                default:
                    return false;
            }
        }
        return false;
    }

    bool parse_number(Json& out) {
        const size_t start = pos_;
        if (pos_ < input_.size() && (input_[pos_] == '-' || input_[pos_] == '+')) {
            ++pos_;
        }
        bool digits = false;
        while (pos_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[pos_]))) {
            ++pos_;
            digits = true;
        }
        if (pos_ < input_.size() && input_[pos_] == '.') {
            ++pos_;
            while (pos_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[pos_]))) {
                ++pos_;
                digits = true;
            }
        }
        if (!digits) {
            return false;
        }
        if (pos_ < input_.size() && (input_[pos_] == 'e' || input_[pos_] == 'E')) {
            ++pos_;
            if (pos_ < input_.size() && (input_[pos_] == '-' || input_[pos_] == '+')) {
                ++pos_;
            }
            bool exp_digits = false;
            while (pos_ < input_.size() && std::isdigit(static_cast<unsigned char>(input_[pos_]))) {
                ++pos_;
                exp_digits = true;
            }
            if (!exp_digits) {
                return false;
            }
        }
        std::istringstream stream(input_.substr(start, pos_ - start));
        stream.imbue(std::locale::classic());
        double value = 0.0;
        if (!(stream >> value)) {
            return false;
        }
        out.type = Json::Type::Number;
        out.number = value;
        return true;
    }
};

enum class StepKind { Frames, Console, Query, Screenshot, Manual };

struct Step {
    StepKind kind = StepKind::Frames;
    long long frames = 0;
    std::string text;
    std::string label;
    std::string field;
};

struct Job {
    std::string name;
    std::string title;
    std::string start;
    std::vector<Step> steps;
};

struct AutoRun {
    long long expires = 0;
    std::vector<std::string> menu_console;
    long long menu_frames = 300;
    long long start_frames = 120;
    std::vector<std::string> quit_console;
    long long quit_frames = 60;
};

std::string g_dir;
HMODULE g_module = nullptr;
std::string g_module_dir;
PluginInfo g_plugin_info = {1, "OpenFNV Oracle", kPluginVersion};
const NvseInterface* g_nvse = nullptr;
const MessagingInterface* g_messaging = nullptr;
const ConsoleInterface* g_console = nullptr;
const ScriptInterface* g_script = nullptr;
uint32_t g_plugin_handle = 0;

bool g_save_loaded = false;
bool g_busy = false;
bool g_job_active = false;
Job g_job;
size_t g_step = 0;
long long g_wait_frames = 0;
bool g_manual_wait = false;
FILE* g_trace = nullptr;
std::string g_trace_path;
fs::path g_job_path;
int g_last_manual_key = 0;

bool g_auto_enabled = false;
AutoRun g_auto;
long long g_loops_before_load = 0;
bool g_menu_ran = false;
long long g_loops_since_load = 0;
long long g_quit_wait = -1;
bool g_quit_ran = false;

uint64_t unix_seconds() {
    using namespace std::chrono;
    return static_cast<uint64_t>(duration_cast<seconds>(system_clock::now().time_since_epoch()).count());
}

std::string json_escape(const std::string& value) {
    std::string out;
    out.reserve(value.size() + 2);
    out.push_back('"');
    for (unsigned char c : value) {
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (c < 0x20) {
                    char buffer[8];
                    std::snprintf(buffer, sizeof(buffer), "\\u%04x", c);
                    out += buffer;
                } else {
                    out.push_back(static_cast<char>(c));
                }
        }
    }
    out.push_back('"');
    return out;
}

std::string json_number(double value) {
    if (!std::isfinite(value)) {
        return "null";
    }
    std::ostringstream stream;
    stream.imbue(std::locale::classic());
    stream << std::setprecision(17) << value;
    return stream.str();
}

void append_log(const std::string& message) {
    if (g_dir.empty()) {
        return;
    }
    fs::path path = fs::path(g_dir) / "plugin.log";
    std::ofstream out(path, std::ios::binary | std::ios::app);
    if (out) {
        out << unix_seconds() << " " << message << "\n";
    }
}

std::string trim(std::string value) {
    while (!value.empty() && std::isspace(static_cast<unsigned char>(value.front()))) {
        value.erase(value.begin());
    }
    while (!value.empty() && std::isspace(static_cast<unsigned char>(value.back()))) {
        value.pop_back();
    }
    return value;
}

std::string read_text_file(const fs::path& path) {
    std::ifstream input(path, std::ios::binary);
    if (!input) {
        return {};
    }
    std::ostringstream buffer;
    buffer << input.rdbuf();
    return buffer.str();
}

std::string read_capture_dir() {
    char module_path[MAX_PATH];
    DWORD length = GetModuleFileNameA(g_module, module_path, MAX_PATH);
    if (length == 0 || length >= MAX_PATH) {
        return "Z:\\tmp\\openfnv-oracle";
    }
    fs::path dll_path(std::string(module_path, length));
    g_module_dir = dll_path.parent_path().string();
    fs::path ini_path = dll_path.parent_path() / "openfnv_oracle.ini";
    std::string text = read_text_file(ini_path);
    std::istringstream lines(text);
    std::string line;
    while (std::getline(lines, line)) {
        line = trim(line);
        if (line.empty() || line[0] == '#' || line[0] == ';') {
            continue;
        }
        const size_t eq = line.find('=');
        if (eq == std::string::npos) {
            continue;
        }
        if (trim(line.substr(0, eq)) == "dir") {
            std::string value = trim(line.substr(eq + 1));
            if (value.size() >= 2 && value.front() == '"' && value.back() == '"') {
                value = value.substr(1, value.size() - 2);
            }
            if (!value.empty()) {
                return value;
            }
        }
    }
    return "Z:\\tmp\\openfnv-oracle";
}

bool parse_job_file(const fs::path& path, Job& job) {
    std::string text = read_text_file(path);
    if (text.empty()) {
        return false;
    }
    Json root;
    JsonParser parser(text);
    if (!parser.parse(root) || root.type != Json::Type::Object) {
        return false;
    }
    const Json* steps = root.find("steps");
    if (!steps || steps->type != Json::Type::Array) {
        return false;
    }
    job.name = root.find("name") ? root.find("name")->text(path.stem().string()) : path.stem().string();
    job.title = root.find("title") ? root.find("title")->text() : "";
    job.start = root.find("start") ? root.find("start")->text() : "";
    job.steps.clear();
    for (const Json& raw : steps->array) {
        if (raw.type != Json::Type::Object) {
            return false;
        }
        Step step;
        if (const Json* frames = raw.find("frames")) {
            step.kind = StepKind::Frames;
            step.frames = static_cast<long long>(frames->value());
        } else if (const Json* console = raw.find("console")) {
            step.kind = StepKind::Console;
            step.text = console->text();
        } else if (const Json* query = raw.find("query")) {
            step.kind = StepKind::Query;
            step.text = query->text();
            step.label = raw.find("label") ? raw.find("label")->text() : "";
            step.field = raw.find("field") ? raw.find("field")->text() : "value";
        } else if (const Json* screenshot = raw.find("screenshot")) {
            step.kind = StepKind::Screenshot;
            step.label = screenshot->text();
        } else if (const Json* manual = raw.find("manual")) {
            step.kind = StepKind::Manual;
            step.text = manual->text();
        } else {
            return false;
        }
        job.steps.push_back(std::move(step));
    }
    return true;
}

std::vector<fs::path> pending_jobs() {
    std::vector<fs::path> jobs;
    std::error_code error;
    fs::path directory = fs::path(g_dir) / "jobs";
    if (!fs::exists(directory, error)) {
        return jobs;
    }
    for (const auto& entry : fs::directory_iterator(directory, error)) {
        if (!entry.is_regular_file()) {
            continue;
        }
        std::string name = entry.path().filename().string();
        if (name.size() >= 11 && name.compare(name.size() - 11, 11, ".steps.json") == 0) {
            jobs.push_back(entry.path());
        }
    }
    std::sort(jobs.begin(), jobs.end());
    return jobs;
}

void load_auto_run() {
    fs::path path = fs::path(g_dir) / "auto.json";
    std::error_code error;
    if (!fs::exists(path, error)) {
        return;
    }
    std::string text = read_text_file(path);
    fs::rename(path, fs::path(g_dir) / "auto.used.json", error);
    Json root;
    JsonParser parser(text);
    if (!parser.parse(root) || root.type != Json::Type::Object) {
        append_log("auto.json is not valid JSON; ignoring it");
        return;
    }
    g_auto.expires = static_cast<long long>(root.find("expires") ? root.find("expires")->value() : 0.0);
    if (g_auto.expires > 0 && static_cast<long long>(unix_seconds()) > g_auto.expires) {
        append_log("auto.json expired; normal session");
        return;
    }
    auto read_lines = [&](const char* key, std::vector<std::string>& target) {
        if (const Json* values = root.find(key); values && values->type == Json::Type::Array) {
            for (const Json& value : values->array) {
                if (value.type == Json::Type::String) {
                    target.push_back(value.string);
                }
            }
        }
    };
    read_lines("menu_console", g_auto.menu_console);
    read_lines("quit_console", g_auto.quit_console);
    if (const Json* value = root.find("menu_frames")) g_auto.menu_frames = static_cast<long long>(value->value(300.0));
    if (const Json* value = root.find("start_frames")) g_auto.start_frames = static_cast<long long>(value->value(120.0));
    if (const Json* value = root.find("quit_frames")) g_auto.quit_frames = static_cast<long long>(value->value(60.0));
    g_auto_enabled = true;
    append_log("automatic run loaded");
}

void ensure_capture_dirs() {
    std::error_code error;
    fs::create_directories(fs::path(g_dir) / "jobs" / "done", error);
    fs::create_directories(fs::path(g_dir) / "out", error);
    fs::create_directories(fs::path(g_dir) / "shots", error);
    fs::create_directories(fs::path(g_dir) / "traces", error);
}

bool run_console_line(const std::string& line, bool suppress_output = false) {
    if (!g_console || line.empty()) {
        return false;
    }
    if (g_console->version >= 3 && g_console->run_script_line2) {
        return g_console->run_script_line2(line.c_str(), nullptr, suppress_output);
    }
    return g_console->run_script_line ? g_console->run_script_line(line.c_str(), nullptr) : false;
}

void write_trace_line(const std::string& line) {
    if (!g_trace) {
        return;
    }
    std::fwrite(line.data(), 1, line.size(), g_trace);
    std::fputc('\n', g_trace);
    std::fflush(g_trace);
}

std::string element_text(const Element& element) {
    if (element.type == kElementString && element.data.str) {
        return element.data.str;
    }
    return {};
}

struct WindowSearch {
    DWORD pid = 0;
    HWND best = nullptr;
    long long area = 0;
};

BOOL CALLBACK find_game_window(HWND window, LPARAM param) {
    auto* state = reinterpret_cast<WindowSearch*>(param);
    DWORD pid = 0;
    GetWindowThreadProcessId(window, &pid);
    if (pid != state->pid || !IsWindowVisible(window) || IsIconic(window)) {
        return TRUE;
    }
    RECT rect;
    if (!GetClientRect(window, &rect)) {
        return TRUE;
    }
    const long long width = rect.right - rect.left;
    const long long height = rect.bottom - rect.top;
    if (width > 0 && height > 0 && width * height > state->area) {
        state->area = width * height;
        state->best = window;
    }
    return TRUE;
}

bool capture_screenshot(const std::string& job_name, size_t step_index, const std::string& label, std::string& json_line) {
    WindowSearch search;
    search.pid = GetCurrentProcessId();
    EnumWindows(find_game_window, reinterpret_cast<LPARAM>(&search));
    if (!search.best) {
        json_line = "{\"kind\":\"screenshot\",\"step\":" + std::to_string(step_index) +
            ",\"label\":" + json_escape(label) + ",\"error\":\"no visible game window\"}";
        return false;
    }
    RECT rect;
    GetClientRect(search.best, &rect);
    const int width = rect.right - rect.left;
    const int height = rect.bottom - rect.top;
    if (width <= 0 || height <= 0) {
        json_line = "{\"kind\":\"screenshot\",\"step\":" + std::to_string(step_index) +
            ",\"label\":" + json_escape(label) + ",\"error\":\"empty game window\"}";
        return false;
    }

    BITMAPINFO info;
    std::memset(&info, 0, sizeof(info));
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    void* pixels = nullptr;
    HDC window_dc = GetDC(search.best);
    HDC memory_dc = CreateCompatibleDC(window_dc);
    HBITMAP bitmap = CreateDIBSection(window_dc, &info, DIB_RGB_COLORS, &pixels, nullptr, 0);
    if (!window_dc || !memory_dc || !bitmap || !pixels) {
        if (bitmap) DeleteObject(bitmap);
        if (memory_dc) DeleteDC(memory_dc);
        if (window_dc) ReleaseDC(search.best, window_dc);
        json_line = "{\"kind\":\"screenshot\",\"step\":" + std::to_string(step_index) +
            ",\"label\":" + json_escape(label) + ",\"error\":\"cannot create screenshot bitmap\"}";
        return false;
    }
    HGDIOBJ previous = SelectObject(memory_dc, bitmap);
    const BOOL copied = BitBlt(memory_dc, 0, 0, width, height, window_dc, 0, 0, SRCCOPY | CAPTUREBLT);
    SelectObject(memory_dc, previous);
    if (!copied) {
        DeleteObject(bitmap);
        DeleteDC(memory_dc);
        ReleaseDC(search.best, window_dc);
        json_line = "{\"kind\":\"screenshot\",\"step\":" + std::to_string(step_index) +
            ",\"label\":" + json_escape(label) + ",\"error\":\"bitblt failed\"}";
        return false;
    }

    const uint8_t* bytes = static_cast<const uint8_t*>(pixels);
    const size_t pixel_count = static_cast<size_t>(width) * static_cast<size_t>(height);
    double sum = 0.0;
    for (size_t i = 0; i < pixel_count; ++i) {
        const size_t offset = i * 4;
        sum += bytes[offset] + bytes[offset + 1] + bytes[offset + 2];
    }
    const double mean = pixel_count == 0 ? 0.0 : sum / (static_cast<double>(pixel_count) * 3.0 * 255.0);

    ensure_capture_dirs();
    std::string filename = "shots/" + job_name + "." + std::to_string(step_index) + "." + label + "." +
        std::to_string(unix_seconds()) + ".bmp";
    fs::path shot_path = fs::path(g_dir) / filename;
    std::ofstream shot(shot_path, std::ios::binary | std::ios::trunc);
    bool saved = static_cast<bool>(shot);
    if (saved) {
        BITMAPFILEHEADER file_header;
        std::memset(&file_header, 0, sizeof(file_header));
        const DWORD image_size = static_cast<DWORD>(pixel_count * 4);
        file_header.bfType = 0x4d42;
        file_header.bfOffBits = sizeof(BITMAPFILEHEADER) + sizeof(BITMAPINFOHEADER);
        file_header.bfSize = file_header.bfOffBits + image_size;
        shot.write(reinterpret_cast<const char*>(&file_header), sizeof(file_header));
        shot.write(reinterpret_cast<const char*>(&info.bmiHeader), sizeof(BITMAPINFOHEADER));
        shot.write(reinterpret_cast<const char*>(pixels), image_size);
        saved = static_cast<bool>(shot);
    }
    const bool foreground = GetForegroundWindow() == search.best;
    DeleteObject(bitmap);
    DeleteDC(memory_dc);
    ReleaseDC(search.best, window_dc);
    if (!saved) {
        json_line = "{\"kind\":\"screenshot\",\"step\":" + std::to_string(step_index) +
            ",\"label\":" + json_escape(label) + ",\"error\":\"cannot write screenshot file\"}";
        return false;
    }
    json_line = "{\"kind\":\"screenshot\",\"step\":" + std::to_string(step_index) +
        ",\"label\":" + json_escape(label) +
        ",\"file\":" + json_escape(filename) +
        ",\"width\":" + std::to_string(width) +
        ",\"height\":" + std::to_string(height) +
        ",\"mean\":" + json_number(mean) +
        ",\"foreground\":" + (foreground ? "true" : "false") + "}";
    return true;
}

bool evaluate_query(const std::string& expression, Element& element, std::string& error) {
    if (!g_script) {
        error = "script interface unavailable";
        return false;
    }
    void* script = nullptr;
    if (g_script->compile_expression) {
        script = g_script->compile_expression(expression.c_str());
    }
    if (!script && g_script->compile_script) {
        std::string wrapped = "Begin Function { }\nSetFunctionValue (" + expression + ")\nEnd\n";
        script = g_script->compile_script(wrapped.c_str());
    }
    if (!script) {
        error = "expression did not compile";
        return false;
    }
    element = Element{};
    element.type = kElementInvalid;
    if (!g_script->call_function(script, nullptr, nullptr, &element, 0)) {
        error = "expression call failed";
        return false;
    }
    return true;
}

void write_query_result(size_t step_index, const Step& step) {
    Element element{};
    element.type = kElementInvalid;
    std::string error;
    const bool ok = evaluate_query(step.text, element, error);
    std::string line = "{\"kind\":\"result\",\"step\":" + std::to_string(step_index) +
        ",\"label\":" + json_escape(step.label) +
        ",\"field\":" + json_escape(step.field);
    if (!ok) {
        line += ",\"error\":" + json_escape(error) + "}";
    } else if (element.type == kElementNumber) {
        line += ",\"value\":" + json_number(element.data.num) + "}";
    } else if (element.type == kElementString) {
        line += ",\"value\":" + json_escape(element_text(element)) + "}";
    } else if (element.type == kElementInvalid) {
        line += ",\"value\":null}";
    } else {
        line += ",\"error\":\"unsupported result type " + std::to_string(static_cast<unsigned>(element.type)) + "\"}";
    }
    write_trace_line(line);
}

void finish_job() {
    if (!g_job_active) {
        return;
    }
    write_trace_line("{\"kind\":\"end\",\"steps\":" + std::to_string(g_job.steps.size()) + "}");
    if (g_trace) {
        std::fclose(g_trace);
        g_trace = nullptr;
    }
    std::error_code error;
    fs::path done_dir = fs::path(g_dir) / "jobs" / "done";
    fs::create_directories(done_dir, error);
    fs::path done_path = done_dir / g_job_path.filename();
    if (fs::exists(done_path, error)) {
        fs::remove(done_path, error);
    }
    fs::rename(g_job_path, done_path, error);
    if (error) {
        append_log("cannot move finished job: " + error.message());
    }
    g_job_active = false;
    g_job_path.clear();
    g_job = Job{};
    g_step = 0;
    g_wait_frames = 0;
    g_manual_wait = false;
}

void start_next_job() {
    std::vector<fs::path> jobs = pending_jobs();
    for (const fs::path& path : jobs) {
        Job job;
        if (!parse_job_file(path, job)) {
            append_log("skipping unreadable job " + path.filename().string());
            std::error_code error;
            fs::path done_dir = fs::path(g_dir) / "jobs" / "done";
            fs::create_directories(done_dir, error);
            fs::rename(path, done_dir / path.filename(), error);
            continue;
        }
        ensure_capture_dirs();
        g_job = std::move(job);
        g_job_path = path;
        g_step = 0;
        g_wait_frames = 0;
        g_manual_wait = false;
        g_trace_path = (fs::path(g_dir) / "out" /
            (g_job.name + "." + std::to_string(unix_seconds()) + ".jsonl")).string();
        g_trace = std::fopen(g_trace_path.c_str(), "wb");
        if (!g_trace) {
            append_log("cannot write trace " + g_trace_path);
            g_job = Job{};
            continue;
        }
        g_job_active = true;
        const std::string start_line = "{\"kind\":\"start\",\"job\":" + json_escape(g_job.name) +
            ",\"plugin_version\":" + std::to_string(kPluginVersion) +
            ",\"nvse_version\":" + std::to_string(g_nvse ? g_nvse->nvse_version : 0) +
            ",\"runtime_version\":" + std::to_string(g_nvse ? g_nvse->runtime_version : 0) + "}";
        write_trace_line(start_line);
        append_log("started job " + g_job.name);
        return;
    }
}

bool end_pressed() {
    const SHORT state = GetAsyncKeyState(kKeyEnd);
    if ((state & 0x8000) == 0) {
        g_last_manual_key = 0;
        return false;
    }
    if (g_last_manual_key) {
        return false;
    }
    g_last_manual_key = 1;
    return true;
}

void process_step(size_t step_index) {
    const Step& step = g_job.steps[step_index];
    switch (step.kind) {
        case StepKind::Frames:
            g_wait_frames = step.frames > 0 ? step.frames : 0;
            ++g_step;
            break;
        case StepKind::Console:
            if (!run_console_line(step.text)) {
                append_log("console line failed: " + step.text);
            }
            ++g_step;
            break;
        case StepKind::Query:
            write_query_result(step_index, step);
            ++g_step;
            break;
        case StepKind::Screenshot: {
            std::string line;
            capture_screenshot(g_job.name, step_index, step.label, line);
            write_trace_line(line);
            ++g_step;
            break;
        }
        case StepKind::Manual: {
            std::string escaped;
            for (char c : step.text) {
                if (c == '"') {
                    escaped += "\"";
                } else {
                    escaped.push_back(c);
                }
            }
            const std::string command = "MessageEx \"OpenFNV oracle: " + escaped + " (press End)\"";
            run_console_line(command);
            g_manual_wait = true;
            ++g_step;
            break;
        }
    }
}

void tick() {
    if (g_auto_enabled && !g_save_loaded && !g_menu_ran) {
        ++g_loops_before_load;
        if (g_loops_before_load >= g_auto.menu_frames) {
            for (const std::string& line : g_auto.menu_console) {
                if (!run_console_line(line, false)) {
                    append_log("menu console line failed: " + line);
                }
            }
            g_menu_ran = true;
        }
    }

    if (!g_job_active && g_save_loaded) {
        ++g_loops_since_load;
        const long long required = g_auto_enabled ? g_auto.start_frames : 0;
        if (g_loops_since_load >= required) {
            start_next_job();
        }
    }

    if (g_job_active) {
        if (g_wait_frames > 0) {
            --g_wait_frames;
            return;
        }
        if (g_manual_wait) {
            if (end_pressed()) {
                g_manual_wait = false;
            }
            return;
        }
        if (g_step >= g_job.steps.size()) {
            finish_job();
            return;
        }
        process_step(g_step);
        if (g_step >= g_job.steps.size() && !g_manual_wait && g_wait_frames == 0) {
            finish_job();
        }
        return;
    }

    if (g_auto_enabled && g_save_loaded && !g_quit_ran && !pending_jobs().empty()) {
        g_quit_wait = -1;
        return;
    }
    if (g_auto_enabled && g_save_loaded && !g_quit_ran) {
        if (g_quit_wait < 0) {
            g_quit_wait = g_auto.quit_frames;
            return;
        }
        if (g_quit_wait > 0) {
            --g_quit_wait;
            return;
        }
        for (const std::string& line : g_auto.quit_console) {
            if (!run_console_line(line, false)) {
                append_log("quit console line failed: " + line);
            }
        }
        g_quit_ran = true;
    }
}

void on_message(Message* message) {
    if (!message) {
        return;
    }
    if (message->type == kMessagePostLoadGame) {
        const bool success = (reinterpret_cast<uintptr_t>(message->data) & 0xffu) != 0;
        if (success) {
            g_save_loaded = true;
            g_loops_since_load = 0;
            append_log("save loaded");
        } else {
            append_log("save load failed");
        }
        return;
    }
    if (message->type == kMessageMainGameLoop && !g_busy) {
        g_busy = true;
        tick();
        g_busy = false;
    }
}

}  // namespace

BOOL WINAPI DllMain(HMODULE module, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        g_module = module;
        DisableThreadLibraryCalls(module);
    }
    return TRUE;
}

extern "C" __declspec(dllexport) bool NVSEPlugin_Query(const NvseInterface* nvse, PluginInfo* info) {
    if (!nvse || !info) {
        return false;
    }
    info->info_version = 1;
    info->name = g_plugin_info.name;
    info->version = kPluginVersion;
    if (nvse->is_editor) {
        return false;
    }
    if (nvse->nvse_version < kMinNvse) {
        return false;
    }
    if (nvse->runtime_version != kRuntime && nvse->runtime_version != kRuntimeNogore) {
        return false;
    }
    return true;
}

extern "C" __declspec(dllexport) bool NVSEPlugin_Load(const NvseInterface* nvse) {
    if (!nvse) {
        return false;
    }
    g_nvse = nvse;
    g_plugin_handle = nvse->get_plugin_handle ? nvse->get_plugin_handle() : 0;
    g_dir = read_capture_dir();
    ensure_capture_dirs();
    load_auto_run();
    append_log("plugin loaded, capture dir " + g_dir);
    if (!nvse->query_interface) {
        return false;
    }
    g_messaging = static_cast<const MessagingInterface*>(nvse->query_interface(kInterfaceMessaging));
    g_console = static_cast<const ConsoleInterface*>(nvse->query_interface(kInterfaceConsole));
    g_script = static_cast<const ScriptInterface*>(nvse->query_interface(kInterfaceScript));
    if (!g_messaging || !g_messaging->register_listener ||
        !g_messaging->register_listener(g_plugin_handle, "NVSE", on_message)) {
        append_log("cannot register messaging listener");
        return false;
    }
    return true;
}

