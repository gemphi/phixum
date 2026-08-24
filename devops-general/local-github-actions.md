# Local GitHub Actions: Execution, Setup & Solutions

Running and debugging GitHub Actions workflows locally reduces commit noise and speeds up pipeline development. This document provides two complete solutions:
1. **Solution 1**: Running workflows locally using the open-source **`act`** CLI tool.
2. **Solution 2**: Deploying a local **Self-Hosted GitHub Runner** connected to your repository.

---

## Solution 1: Running Workflows via `act`
The `act` tool (developed by nektos) reads your `.github/workflows/` directory and runs the steps inside local Docker containers on your machine, mimicking the GitHub runner environment.

### 1. Prerequisites
* **Docker**: Docker must be installed and running on your local machine (Docker Desktop on Windows/macOS, or docker-ce on Linux).

### 2. Installation
* **macOS (Homebrew)**:
  ```bash
  brew install act
  ```
* **Linux (cURL script)**:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/nektos/act/master/install.sh | sudo sh
  ```
* **Windows (Chocolatey or Winget)**:
  ```powershell
  choco install act-cli
  # or
  winget install nektos.act
  ```

### 3. Usage Commands
To run workflows locally, navigate to the root of your repository and run:
* **List all available actions**:
  ```bash
  act -l
  ```
* **Run all workflows (triggers on the `push` event)**:
  ```bash
  act
  ```
* **Run a specific event type (e.g. `pull_request`)**:
  ```bash
  act pull_request
  ```
* **Run a specific job**:
  ```bash
  act -j test
  ```
* **Run in dry-run mode (prints steps without executing them)**:
  ```bash
  act -n
  ```
* **Pass local secrets (using a `.secrets` file)**:
  Create a file named `.secrets` in your repo:
  ```text
  MY_API_KEY=supersecretkey123
  DB_PASSWORD=adminpass
  ```
  Then run `act`:
  ```bash
  act --secret-file .secrets
  ```

### 4. Sample Local Workflow File
Save this as `.github/workflows/local-test.yml`. It is optimized to run seamlessly under both `act` and standard GitHub environments:

```yaml
name: Local Integration Test
on: [push, pull_request]

jobs:
  test:
    name: Run Unit Tests
    runs-on: ubuntu-latest
    steps:
      - name: Checkout Code
        uses: actions/checkout@v4

      - name: Setup Node Environment
        uses: actions/setup-node@v4
        with:
          node-version: '20'

      - name: Install Dependencies
        run: npm ci

      - name: Run Tests
        run: npm test
```

---

## Solution 2: Local Self-Hosted Runner Setup
If you want to run actual GitHub Actions jobs on your local machine triggered by commits pushed to github.com, you can configure a self-hosted runner.

### 1. Registering the Runner in GitHub
1. Navigate to your GitHub Repository -> **Settings** -> **Actions** -> **Runners**.
2. Click **New self-hosted runner**.
3. Select your operating system (macOS, Linux, or Windows).

### 2. Downloading & Installing the Agent (Example: Linux/macOS)
Follow the commands provided on the registration page to download and extract the runner agent. For example, on Linux:

```bash
# Create a folder
mkdir actions-runner && cd actions-runner

# Download the latest runner package
curl -o actions-runner-linux-x64-2.316.0.tar.gz -L https://github.com/actions/runner/releases/download/v2.316.0/actions-runner-linux-x64-2.316.0.tar.gz

# Extract the installer
tar xzf ./actions-runner-linux-x64-2.316.0.tar.gz
```

### 3. Configuring the Runner Agent
Run the configuration script and input the registration token provided by GitHub:

```bash
# Configure the runner agent (interactive CLI)
./config.sh --url https://github.com/YOUR_ORG/YOUR_REPO --token YOUR_REGISTRATION_TOKEN
```
During configuration, the CLI will ask:
* *Runner Group*: Press Enter (Default).
* *Runner Name*: Input a name (e.g. `local-developer-laptop`).
* *Labels*: Enter labels separated by commas (e.g. `self-hosted,local,macbook`).
* *Work Folder*: Press Enter (`_work`).

### 4. Starting the Agent
To start the runner process and listen for incoming jobs:

```bash
# Start the runner agent
./run.sh
```
*(To run the runner as a background system service, execute `sudo ./svc.sh install` then `sudo ./svc.sh start`).*

### 5. Running Workflows on the Local Runner
To direct a workflow job to execute on your local self-hosted runner, configure the `runs-on` property in your YAML file:

```yaml
jobs:
  build_job:
    name: Build on Local Hardware
    runs-on: self-hosted
    steps:
      - name: Checkout
        uses: actions/checkout@v4
      - name: Compile
        run: make build
```
