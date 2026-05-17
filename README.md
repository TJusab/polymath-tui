# Polymath TUI

Terminal User Interface (TUI) for tracking quarterly metrics. Built entirely in Rust using `ratatui`.

<img width="2880" height="1800" alt="Screen Recording 2026-05-16 at 9 56 37 PM(1)" src="https://github.com/user-attachments/assets/8d569e6b-56db-418a-954b-9fca053d5bf3" />

## Getting Started

### Prerequisites

You will need to install Rust. If you don't have it, you can get it via [rustup](https://rustup.rs):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Installation

#### 1. Clone the repository
```
git clone [https://github.com/TJusab/polymath-tui.git](https://github.com/TJusab/polymath-tui.git)
cd polymath-tui
```

#### 2. Setup configuration directory
The application looks for a tracking file inside a root-level `config` directory. Initialize it by copying the included template:

```
cp config/current-quarter.example.yaml config/current-quarter.yaml
```

### 3. Customize your metrics

Open config/current-quarter.yaml in your favorite text editor and update the pillars, progress percentages, and milestones to match your personal quarterly blueprint.

### 4. Run the dashboard

```
cargo run
```

## Configuration Schema

The configuration uses standard YAML syntax. The application dynamically adjusts to support any number of tracking pillars.

Available accent colors include: Red, LightRed, Green, Yellow, Blue, Magenta, Cyan, and White.

## License

This project is open-source and available under the MIT License.
