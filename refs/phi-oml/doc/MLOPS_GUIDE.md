# phiace-ml MLOps Guide

> "The first principle is that you must not fool yourself - and you are the easiest person to fool." - Richard Feynman

This guide documents how to train, deploy, and manage phi-ml models in production. It exposes every assumption honestly.

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                        TRAINING PLANE (offline)                       │
│                                                                       │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────────────┐   │
│  │ TensorFlow / │    │   PyTorch    │    │  phiace-ml Native       │   │
│  │ Keras        │    │              │    │  (PhiFlyTrainer)     │   │
│  └──────┬───────┘    └──────┬───────┘    └──────────┬───────────┘   │
│         │                   │                       │               │
│         ▼                   ▼                       ▼               │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                    ONNX Export Layer                           │   │
│  │  .pb/.h5 → onnx    .pt → onnx    PhiTon weights → .onnx     │   │
│  └──────────────────────────┬───────────────────────────────────┘   │
│                             │                                       │
└─────────────────────────────┼───────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     MODEL REGISTRY (S3 + Git LFS)                     │
│                                                                       │
│  s3://phiace-ml-models/{version}/{model}.onnx                           │
│  git lfs track "*.onnx" "*.phiml"                                    │
│                                                                       │
│  ⚠️  ASSUMPTION: Models < 2GB. Larger models need sharding.          │
│  ⚠️  ASSUMPTION: S3 versioning enabled. No rollback without it.      │
└─────────────────────────────┬───────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      INFERENCE PLANE (runtime)                        │
│                                                                       │
│  ┌────────────────────────────────────────────────────────────────┐ │
│  │                     phiace-ml Inference Pipeline                    │ │
│  │                                                                  │ │
│  │  MLModel::load(path)                                            │ │
│  │       │                                                          │ │
│  │       ▼                                                          │ │
│  │  MLFeatureValue → predict() → MLPrediction                      │ │
│  │       │                                                          │ │
│  │       ▼                                                          │ │
│  │  PhiFly Resonance Engine ← O(N) complex mult, NOT O(N²) matmul │ │
│  │       │                                                          │ │
│  │       ▼                                                          │ │
│  │  VeeNux Spatial Planner → entity discovery, path planning        │ │
│  └────────────────────────────────────────────────────────────────┘ │
│                                                                       │
│  ⚠️  ASSUMPTION: ONNX Runtime available on target platform.          │
│  ⚠️  ASSUMPTION: GPU present for wgpu resonance kernel.              │
│      FALLBACK: CpuResonanceEngine if no GPU.                         │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Exposed Assumptions (Feynman Warnings)

These are the things we could fool ourselves about:

| # | Assumption | What breaks if wrong | Mitigation |
|---|-----------|---------------------|------------|
| 1 | PhiFly O(N) is always faster than Transformer O(N²) | Below N≈64 tokens, the constant factor in PhiFly (12 flops/signal with trig) exceeds the transformer's vectorized matmul | Benchmark at your actual N. Use transformer for N<64 |
| 2 | Complex multiplication preserves information | Phase wrapping at ±π loses magnitude ordering. Two very different states can produce identical resonance | Add magnitude channel alongside phase for critical decisions |
| 3 | VeeNux heuristic planner finds good paths | Killer heuristic is greedy — it prunes corridors that might be globally optimal | Only suitable for real-time local planning, not global optimization |
| 4 | ONNX export preserves model semantics | Custom ops, dynamic shapes, and quantization can silently change behavior | Always run validation suite post-export comparing TF/PyTorch output vs ONNX output |
| 5 | Temporal decay (PhiGum) is the right forgetting curve | Exponential decay assumes stationary environments. Non-stationary scenes need adaptive decay | Monitor prediction staleness; retrain decay parameter periodically |
| 6 | GPU is available at inference time | wgpu requires Vulkan/Metal/DX12. Headless servers may lack GPU drivers | CpuResonanceEngine fallback exists but is 10-50x slower for large N |
| 7 | Training data is representative | PhiFlyTrainer learns from sensor samples. Sim-to-real gap is real | Validate on held-out real-world data. Track distribution shift metrics |

---

## 1. Training with phi-ml Native (PhiFlyTrainer)

PhiFlyTrainer adjusts PhiTon phase weights via complex gradient rotation. This is NOT backpropagation — it's phase-space optimization.

```rust
use phi_oml::training::{PhiFlyTrainer, TrainingSample};
use phi_oml::phifly::PhiFlyEngine;
use glam::Vec2;

let mut engine = PhiFlyEngine::new(/* config */);
let mut trainer = PhiFlyTrainer::new(0.01); // learning_rate

let samples = vec![
    TrainingSample {
        actual_twitch: Vec2::new(0.1, 0.05),
        measured_shift: Vec2::new(0.3, 0.2),
        target_direction: Vec2::new(1.0, 0.0),
    },
    // ... more samples from sensor data
];

let loss_curve = trainer.train_batch(&mut engine, &samples, 100);
// loss_curve: Vec<f32> — one value per epoch
```

**What this actually does:**
1. Computes resonance loss as squared phase error between predicted and target direction
2. Rotates each PhiTon's complex spin vector by `learning_rate * error_gradient`
3. Adjusts PhiGum temporal_decay: loss > 0.5 → decay -= 0.01 (retain more history); loss ≤ 0.5 → decay += 0.005 (forget faster)

**Honest limitation:** This only trains the resonance weights. It cannot learn new features or representations. For that, use ModelBuilder (below) or TensorFlow/PyTorch.

---

## 1b. Training with phi-ml Native (ModelBuilder + TrainingSession)

For custom model architectures (Dense, Conv2D, LSTM, Embedding), phi-ml provides a CreateML-equivalent pipeline that defines, trains, and exports models entirely in Rust.

### Defining a Model

```rust
use phi_oml::training::{
    ModelBuilder, LayerDef, LayerType, ActivationType,
    LossFunction, OptimizerConfig, TrainableModel,
};

let model: TrainableModel = ModelBuilder::new()
    .add_layer(LayerDef {
        layer_type: LayerType::Dense { input_dim: 784, output_dim: 128 },
        activation: Some(ActivationType::ReLU),
    })
    .add_layer(LayerDef {
        layer_type: LayerType::Dense { input_dim: 128, output_dim: 10 },
        activation: Some(ActivationType::Softmax),
    })
    .loss(LossFunction::CrossEntropy)
    .optimizer(OptimizerConfig::Adam {
        lr: 0.001,
        beta1: 0.9,
        beta2: 0.999,
        epsilon: 1e-8,
    })
    .build()
    .expect("Layer dimensions must be compatible");
```

### Loading Data

```rust
use phi_oml::training::{InMemoryDataLoader, DataLoader, Tensor};

let inputs = Tensor::new(training_data, vec![num_samples, 784]).unwrap();
let targets = Tensor::new(labels, vec![num_samples, 10]).unwrap();

let mut loader = InMemoryDataLoader::new(inputs, targets, 32).unwrap();
// batch_size = 32, shuffles on each epoch reset
```

### Running a Training Session

```rust
use phi_oml::training::{TrainingSession, TrainingConfig, LrSchedule, EpochReport};

let config = TrainingConfig {
    epochs: 50,
    validation_split: 0.2,
    early_stopping_patience: Some(5),
    learning_rate_schedule: LrSchedule::CosineAnnealing { min_lr: 1e-5 },
};

let mut session = TrainingSession::new(model, config);

// Train with progress reporting
session.train(
    &mut loader,
    Some(Box::new(|report: &EpochReport| {
        println!(
            "Epoch {}: train_loss={:.4}, val_loss={:?}, lr={:.6}",
            report.epoch, report.train_loss, report.val_loss, report.learning_rate
        );
    })),
);

// Export to ONNX for cross-platform deployment
session.export_onnx(std::path::Path::new("models/classifier_v1.onnx")).unwrap();
```

### Supported Layer Types

| Layer | Use Case | Parameters |
|-------|----------|------------|
| `Dense` | Fully-connected layers | `input_dim`, `output_dim` |
| `Conv2D` | Image feature extraction | `in_channels`, `out_channels`, `kernel_size`, `stride`, `padding` |
| `LSTM` | Sequence modeling | `input_size`, `hidden_size`, `num_layers` |
| `Embedding` | Token/word embeddings | `num_embeddings`, `embedding_dim` |

### Supported Activations

| Activation | Output Range | Typical Use |
|------------|-------------|-------------|
| `ReLU` | [0, ∞) | Hidden layers |
| `Sigmoid` | (0, 1) | Binary classification |
| `Tanh` | (-1, 1) | Normalized outputs |
| `Softmax` | (0, 1), sums to 1 | Multi-class classification |
| `GELU` | ≈(-0.17, ∞) | Transformer-style layers |

### Supported Optimizers

| Optimizer | When to Use |
|-----------|-------------|
| `SGD { lr, momentum }` | Simple problems, large batch sizes |
| `Adam { lr, beta1, beta2, epsilon }` | Default choice for most tasks |
| `AdamW { lr, beta1, beta2, epsilon, weight_decay }` | When regularization is needed |

**When to use ModelBuilder vs PhiFlyTrainer:**
- **ModelBuilder** — for perception models (classification, detection, embeddings) that produce features consumed by PhiFly
- **PhiFlyTrainer** — for tuning the resonance engine's phase weights from sensor data at runtime

Both can export to ONNX. ModelBuilder produces standard neural network weights; PhiFlyTrainer produces PhiTon phase parameters.

---

## 2. Training with TensorFlow → ONNX

For perception models (object detection, scene classification) that feed into PhiFly:

```bash
# Install conversion tools
pip install tf2onnx onnxruntime

# Train in TensorFlow
python train_perception_model.py --output saved_model/

# Convert to ONNX
python -m tf2onnx.convert \
    --saved-model saved_model/ \
    --output models/perception_v1.onnx \
    --opset 17
```

**Validation (do not skip this):**
```python
import onnxruntime as ort
import numpy as np

# Compare TF output vs ONNX output on same input
tf_output = tf_model.predict(test_input)
ort_session = ort.InferenceSession("models/perception_v1.onnx")
onnx_output = ort_session.run(None, {"input": test_input})

assert np.allclose(tf_output, onnx_output, atol=1e-5), \
    "ONNX export changed model behavior!"
```

---

## 3. Training with PyTorch → ONNX

```python
import torch

model = MyPerceptionModel()
model.load_state_dict(torch.load("checkpoint.pt"))
model.eval()

dummy_input = torch.randn(1, 3, 224, 224)
torch.onnx.export(
    model, dummy_input, "models/perception_v1.onnx",
    opset_version=17,
    input_names=["input"],
    output_names=["output"],
    dynamic_axes={"input": {0: "batch"}, "output": {0: "batch"}}
)
```

---

## 4. Infrastructure Options

### 4a. GitHub-Hosted Runners

For lightweight tasks (model validation, unit tests, ONNX checks) that don't need GPU:

| Runner | vCPUs | RAM | Use Case |
|--------|-------|-----|----------|
| `ubuntu-latest` | 4 | 16 GB | Rust compilation, property tests, ONNX validation |
| `ubuntu-latest` (large) | 8 | 32 GB | Larger model validation, benchmark comparisons |
| `macos-latest` | 3 | 14 GB | macOS-specific wgpu/Metal testing |
| `windows-latest` | 4 | 16 GB | Windows wgpu/DX12 testing |

**Limitations:** No GPU access. All resonance computation falls back to `CpuResonanceEngine`. Suitable for correctness testing but not performance benchmarking.

```yaml
# Example: Model validation on GitHub-hosted runner
jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          lfs: true
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --package phi-ml --features training,onnx
```

### 4b. Self-Hosted GPU Runners (NVIDIA)

For GPU-accelerated training and resonance kernel testing:

**Setup requirements:**
- NVIDIA GPU (T4, A10G, or A100 recommended)
- NVIDIA driver 535+ with Vulkan support
- Docker with NVIDIA Container Toolkit
- GitHub Actions runner agent installed

```bash
# Runner setup on a GPU machine
curl -o actions-runner-linux-x64.tar.gz -L \
  https://github.com/actions/runner/releases/download/v2.311.0/actions-runner-linux-x64-2.311.0.tar.gz
tar xzf actions-runner-linux-x64.tar.gz
./config.sh --url https://github.com/YOUR_ORG/phi-ml --token YOUR_TOKEN --labels gpu,nvidia
./run.sh
```

```yaml
# Example: GPU training on self-hosted runner
jobs:
  train-gpu:
    runs-on: [self-hosted, gpu, nvidia]
    steps:
      - uses: actions/checkout@v4
        with:
          lfs: true
      - name: Verify GPU
        run: nvidia-smi && vulkaninfo --summary
      - name: Run GPU resonance tests
        run: cargo test --package phi-ml --features gpu -- resonance_gpu --nocapture
      - name: Benchmark GPU throughput
        run: cargo bench --package phi-ml -- gpu_throughput
```

**⚠️ ASSUMPTION:** Self-hosted runners have Vulkan drivers for wgpu. Verify with `vulkaninfo` on first deploy.

### 4c. AWS SageMaker

For production-scale training jobs:

```
┌─────────────────────────────────────────────────────────────────┐
│                         AWS Account                               │
│                                                                   │
│  ┌─────────────┐     ┌──────────────┐     ┌─────────────────┐  │
│  │ GitHub      │────▶│ CodePipeline │────▶│ SageMaker       │  │
│  │ (source)    │     │              │     │ Training Job    │  │
│  └─────────────┘     └──────┬───────┘     └────────┬────────┘  │
│                              │                      │            │
│                              ▼                      ▼            │
│                       ┌──────────────┐     ┌─────────────────┐  │
│                       │ ECR          │     │ S3 Model Store  │  │
│                       │ (containers) │     │ (ONNX weights)  │  │
│                       └──────────────┘     └────────┬────────┘  │
│                                                     │            │
│                              ┌───────────────────────┘            │
│                              ▼                                    │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │                    ECS / Lambda Inference                    │  │
│  │                                                             │  │
│  │  phi-ml binary (compiled from Rust)                        │  │
│  │  ├── MLModel::load(s3://phi-ml-models/v3/model.onnx)      │  │
│  │  ├── PhiFly resonance engine (GPU via wgpu on g4dn)       │  │
│  │  └── VeeNux planner (CPU, no GPU needed)                    │  │
│  └───────────────────────────────────────────────────────────┘  │
│                              │                                    │
│                              ▼                                    │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │                    Observability Stack                       │  │
│  │                                                             │  │
│  │  CloudWatch Metrics ← inference latency, resonance drift   │  │
│  │  X-Ray Traces ← end-to-end request tracing                │  │
│  │  CloudWatch Logs ← structured JSON logs                    │  │
│  │  S3 ← prediction audit trail (for drift detection)         │  │
│  └───────────────────────────────────────────────────────────┘  │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

**Instance Selection:**

| Workload | Instance | Why | Cost/hr (us-east-1) |
|----------|----------|-----|---------------------|
| Training (GPU) | ml.g4dn.xlarge | T4 GPU, good for ONNX/TF training | ~$0.53 |
| Training (large) | ml.p3.2xlarge | V100, needed for >1B param models | ~$3.06 |
| Inference (GPU) | g4dn.xlarge | T4 for wgpu resonance kernel | ~$0.53 |
| Inference (CPU) | c6i.xlarge | When GPU unavailable, CpuResonanceEngine | ~$0.17 |
| Batch training | Spot g4dn | 60-70% savings, acceptable for training | ~$0.16 |

```yaml
# GitHub Actions → SageMaker training trigger
- name: Start SageMaker Training
  run: |
    aws sagemaker create-training-job \
      --training-job-name "phifly-$(date +%Y%m%d-%H%M%S)" \
      --algorithm-specification \
        TrainingImage=${{ secrets.ECR_REPO }}:latest \
        TrainingInputMode=File \
      --resource-config \
        InstanceType=ml.g4dn.xlarge \
        InstanceCount=1 \
        VolumeSizeInGB=50 \
      --stopping-condition MaxRuntimeInSeconds=3600 \
      --output-data-config \
        S3OutputPath=s3://phi-ml-models/training-output/
```

### 4d. GCP Vertex AI

For teams on Google Cloud:

```yaml
# GitHub Actions → Vertex AI training trigger
- name: Authenticate to GCP
  uses: google-github-actions/auth@v2
  with:
    credentials_json: ${{ secrets.GCP_SA_KEY }}

- name: Submit Vertex AI Training Job
  run: |
    gcloud ai custom-jobs create \
      --region=us-central1 \
      --display-name="phifly-training-$(date +%Y%m%d)" \
      --worker-pool-spec=machine-type=n1-standard-8,accelerator-type=NVIDIA_TESLA_T4,accelerator-count=1,replica-count=1,container-image-uri=gcr.io/${{ secrets.GCP_PROJECT }}/phi-ml-trainer:latest \
      --args="--model-output=gs://phi-ml-models/training-output/"
```

**Vertex AI instance mapping:**

| Workload | Machine Type | Accelerator | Notes |
|----------|-------------|-------------|-------|
| Training (GPU) | n1-standard-8 | NVIDIA_TESLA_T4 x1 | Equivalent to AWS g4dn |
| Training (large) | n1-standard-16 | NVIDIA_TESLA_V100 x1 | For >1B param models |
| Training (A100) | a2-highgpu-1g | NVIDIA_A100 x1 | Maximum throughput |
| Inference | n1-standard-4 | NVIDIA_TESLA_T4 x1 | Low-latency serving |

**Model storage:** Use Google Cloud Storage (GCS) buckets with the same versioning structure as S3:
```
gs://phi-ml-models/
├── production/model.onnx
├── v1/model.onnx
├── v2/model.onnx
└── baseline-stats.json
```

### 4e. Azure ML

For teams on Azure:

```yaml
# GitHub Actions → Azure ML training trigger
- name: Azure Login
  uses: azure/login@v2
  with:
    creds: ${{ secrets.AZURE_CREDENTIALS }}

- name: Submit Azure ML Training Job
  run: |
    az ml job create \
      --resource-group phi-ml-rg \
      --workspace-name phi-ml-workspace \
      --file training/azure-ml-job.yaml
```

**azure-ml-job.yaml:**
```yaml
$schema: https://azuremlschemas.azureedge.net/latest/commandJob.schema.json
type: command
experiment_name: phifly-training
compute: azureml:gpu-cluster
environment:
  image: phi-ml-trainer:latest
  conda_file: training/environment.yaml
command: >-
  python train.py
  --output ${{outputs.model_output}}
outputs:
  model_output:
    type: uri_folder
    path: azureml://datastores/models/paths/phifly/
resources:
  instance_type: Standard_NC6s_v3  # V100 GPU
  instance_count: 1
limits:
  timeout: 3600
```

**Azure ML compute mapping:**

| Workload | VM Size | GPU | Notes |
|----------|---------|-----|-------|
| Training (GPU) | Standard_NC4as_T4_v3 | T4 x1 | Cost-effective training |
| Training (large) | Standard_NC6s_v3 | V100 x1 | High-memory training |
| Training (A100) | Standard_NC24ads_A100_v4 | A100 x1 | Maximum throughput |
| Inference | Standard_NC4as_T4_v3 | T4 x1 | Low-latency serving |

### Infrastructure Decision Matrix

| Factor | GitHub Runners | Self-Hosted GPU | AWS SageMaker | GCP Vertex AI | Azure ML |
|--------|---------------|-----------------|---------------|---------------|----------|
| GPU access | No | Yes | Yes | Yes | Yes |
| Setup effort | None | High | Medium | Medium | Medium |
| Cost model | Free (public) / per-min | Hardware + maintenance | Per-second training | Per-second training | Per-second training |
| Best for | CI/CD validation | Dev/test with GPU | Production training | GCP-native teams | Azure-native teams |
| wgpu support | CPU fallback only | Full Vulkan | g4dn with Vulkan | T4 with Vulkan | NC-series with Vulkan |
| Scaling | Fixed | Manual | Auto (spot) | Auto | Auto |

---

## 5. GitHub Actions CI/CD

### Training on Push

```yaml
name: Train PhiFly Model
on:
  push:
    paths: ['training/**', 'models/**']

jobs:
  train:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          lfs: true

      - name: Configure AWS
        uses: aws-actions/configure-aws-credentials@v4
        with:
          role-to-assume: arn:aws:iam::${{ secrets.AWS_ACCOUNT }}:role/phi-ml-training
          aws-region: us-east-1

      - name: Start SageMaker Training
        run: |
          aws sagemaker create-training-job \
            --training-job-name "phifly-$(date +%Y%m%d-%H%M%S)" \
            --algorithm-specification \
              TrainingImage=${{ secrets.ECR_REPO }}:latest \
              TrainingInputMode=File \
            --resource-config \
              InstanceType=ml.g4dn.xlarge \
              InstanceCount=1 \
              VolumeSizeInGB=50 \
            --stopping-condition MaxRuntimeInSeconds=3600 \
            --output-data-config \
              S3OutputPath=s3://phi-ml-models/training-output/

      - name: Wait for completion
        run: |
          aws sagemaker wait training-job-completed-or-stopped \
            --training-job-name "$JOB_NAME"
```

### Scheduled Retraining

```yaml
name: Weekly Retrain
on:
  schedule:
    - cron: '0 2 * * 1'  # Monday 2am UTC

jobs:
  retrain:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          lfs: true

      - name: Check for data drift
        run: |
          python scripts/check_drift.py \
            --baseline s3://phi-ml-models/baseline-stats.json \
            --current s3://phi-ml-data/last-7-days/
          # Exits non-zero if drift detected → triggers retrain

      - name: Retrain if drifted
        if: success()
        run: |
          python scripts/trigger_sagemaker_training.py \
            --config training/retrain_config.yaml
```

### Model Validation Gate

```yaml
name: Validate Model
on:
  workflow_dispatch:
    inputs:
      model_version:
        description: 'Model version to validate'
        required: true

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable

      - name: Run property tests against new model
        run: |
          export PHI_ML_MODEL_PATH="s3://phi-ml-models/${{ inputs.model_version }}/model.onnx"
          cargo test --package phi-ml --features onnx -- --nocapture

      - name: Benchmark resonance throughput
        run: |
          cargo bench --package phi-ml -- resonance_scaling
          # Fail if >10% regression from baseline

      - name: Promote to production
        if: success()
        run: |
          aws s3 cp \
            "s3://phi-ml-models/${{ inputs.model_version }}/model.onnx" \
            "s3://phi-ml-models/production/model.onnx"
```

---

## 6. Model Versioning

### Git LFS for Model Binaries

```bash
# One-time setup
git lfs install
git lfs track "*.onnx"
git lfs track "*.phiml"
git lfs track "models/**"

# Commit model
git add models/perception_v2.onnx
git commit -m "model: perception v2 — improved scene classification"
git push
```

### S3 Artifact Registry

```
s3://phi-ml-models/
├── production/
│   └── model.onnx          ← current live model (symlink/copy)
├── v1/
│   ├── model.onnx
│   ├── metadata.json        ← training params, metrics, git SHA
│   └── validation_report.md
├── v2/
│   ├── model.onnx
│   ├── metadata.json
│   └── validation_report.md
└── baseline-stats.json      ← reference distribution for drift detection
```

**metadata.json:**
```json
{
  "version": "v2",
  "git_sha": "abc123f",
  "trained_at": "2026-05-15T10:30:00Z",
  "framework": "pytorch",
  "opset": 17,
  "metrics": {
    "val_loss": 0.023,
    "resonance_accuracy": 0.94,
    "inference_latency_p99_ms": 12.3
  },
  "assumptions": [
    "Trained on indoor scenes only",
    "Assumes static lighting",
    "N < 4096 tokens for PhiFly advantage"
  ]
}
```

---

## 7. ONNX and CoreML Conversion Pipelines

### ONNX → phi-ml (primary path)

```bash
# Validate ONNX model structure
python -m onnx.checker models/perception_v2.onnx

# Test with phi-ml inference pipeline
cargo test --package phi-ml --features onnx \
  -- inference_tests --nocapture
```

### CoreML → ONNX (for migrating from Apple)

```bash
pip install coremltools onnxmltools

python -c "
import coremltools as ct
import onnxmltools

# Load existing CoreML model
coreml_model = ct.models.MLModel('legacy_model.mlmodel')

# Convert to ONNX
onnx_model = onnxmltools.convert_coreml(coreml_model)
onnxmltools.utils.save_model(onnx_model, 'models/migrated.onnx')
"
```

**⚠️ WARNING:** CoreML → ONNX conversion loses custom layers. Audit the conversion log for unsupported ops.

---

## 8. Monitoring and Observability

### Key Metrics to Track

```
┌─────────────────────────────────────────────────────────────┐
│                    Observability Dashboard                     │
│                                                               │
│  TRAINING METRICS          │  INFERENCE METRICS               │
│  ─────────────────         │  ──────────────────              │
│  • epoch_loss              │  • latency_p50_ms                │
│  • learning_rate           │  • latency_p99_ms                │
│  • temporal_decay_value    │  • resonance_throughput_signals/s │
│  • gradient_norm           │  • prediction_count              │
│  • phiton_phase_variance   │  • error_rate                    │
│                            │  • gpu_utilization_%             │
│  DRIFT METRICS             │                                  │
│  ─────────────             │  VeeNux PLANNER METRICS           │
│  • input_distribution_kl   │  ──────────────────              │
│  • prediction_confidence   │  • entities_tracked              │
│  • resonance_magnitude_avg │  • path_planning_latency_us      │
│  • stale_prediction_ratio  │  • flow_discovery_rate           │
│                            │  • hazard_avoidance_success_%    │
└─────────────────────────────────────────────────────────────┘
```

### CloudWatch Custom Metrics (Rust)

```rust
use aws_sdk_cloudwatch::{Client, types::{MetricDatum, Dimension}};

async fn emit_inference_metric(client: &Client, latency_ms: f64) {
    client.put_metric_data()
        .namespace("PhiML/Inference")
        .metric_data(
            MetricDatum::builder()
                .metric_name("InferenceLatency")
                .value(latency_ms)
                .unit(StandardUnit::Milliseconds)
                .dimensions(
                    Dimension::builder()
                        .name("Engine")
                        .value("PhiFly")
                        .build()
                )
                .build()
        )
        .send()
        .await
        .expect("Failed to emit metric");
}
```

### Drift Detection

```python
# scripts/check_drift.py
import json
import numpy as np
from scipy.stats import ks_2samp

def detect_drift(baseline_path, current_data_path, threshold=0.05):
    baseline = json.load(open(baseline_path))
    current = load_current_predictions(current_data_path)

    # KS test on resonance magnitude distribution
    stat, p_value = ks_2samp(
        baseline["resonance_magnitudes"],
        current["resonance_magnitudes"]
    )

    if p_value < threshold:
        print(f"DRIFT DETECTED: KS stat={stat:.4f}, p={p_value:.6f}")
        print(f"Retrain recommended.")
        exit(1)
    else:
        print(f"No significant drift: p={p_value:.4f}")
        exit(0)
```

### Alerting Rules

| Metric | Threshold | Action |
|--------|-----------|--------|
| inference_latency_p99 > 50ms | Warning | Scale up instances |
| inference_latency_p99 > 200ms | Critical | Fallback to CPU, page on-call |
| resonance_drift_kl > 0.1 | Warning | Schedule retrain |
| error_rate > 1% | Critical | Rollback to previous model version |
| gpu_utilization < 10% | Info | Consider downgrading instance |
| prediction_confidence_avg < 0.6 | Warning | Model may be out-of-distribution |

---

## 9. The Honest Complexity Comparison

### PhiFly vs VeeNux — Not Competing, Comparing

They compute the same thing two different ways. The disagreement is the learning signal.

```
                    WHAT IT COMPUTES              COMPLEXITY    ROLE
                    ─────────────────             ──────────    ────
PhiFly (phi)        Phase interference            O(N)          The learner
                    via complex mult                            Willing to be wrong
                    atan2(phi·chi product)                      Adjusts via gradient

VeeNux (chi)         Heuristic spatial             O(1) query    The ground truth
                    planning via hash grid        O(K) plan     Stubborn, geometric
                    + killer heuristic                          Never adjusts

Architect Loop      Compares phi vs chi           O(1)          The teacher
                    Computes Δ                                  Feeds error back
                    Triggers adjustment                         to PhiFlyTrainer
```

### Where Each Fits in the Dual-Path Shape

```
┌────────────────────────────────────────────────────────────────────┐
│                                                                      │
│  phi path (learns, guesses, gets hurt a little):                    │
│  • PhiFly resonance — phase-encoded spatial reasoning               │
│  • ONNX model predictions — learned perception                      │
│  • PhiFlyTrainer — rotates PhiTon spin to reduce Δ                 │
│  • PhiGum temporal prediction — decayed history guess               │
│                                                                      │
│  chi path (grounded, stubborn, doesn't budge):                      │
│  • VeeNux spatial hash — geometric truth, O(1) lookup                │
│  • SpatialSystem3D — Euclidean distance, no approximation           │
│  • FlowField measured values — actual sensor readings               │
│  • HazardZone/GoalRegion — declared facts about the world           │
│                                                                      │
│  The gap (Δ) between them:                                          │
│  • Small Δ → high confidence → act                                  │
│  • Large Δ → learning opportunity → adjust phi weights              │
│  • Persistent Δ → model is wrong → retrain from scratch             │
│                                                                      │
│  This is how a child learns:                                        │
│  • Poke (phi guesses)                                               │
│  • Watch (chi observes what actually happened)                       │
│  • Δ = surprise                                                     │
│  • Adjust (rotate PhiTon, tune PhiGum decay)                        │
│  • Poke again                                                       │
│                                                                      │
└────────────────────────────────────────────────────────────────────┘
```

### Where TensorFlow/PyTorch Fits

TensorFlow doesn't replace either path. It trains the phi path offline:

```
  TensorFlow (offline)  →  produces ONNX weights
                              ↓
  ONNX model at runtime  =  another phi path (learned guess)
                              ↓
  Compare against chi path (VeeNux ground truth)
                              ↓
  Δ too large?  →  retrain trigger  →  back to TensorFlow
```

The dual-path shape holds at every scale. You always have two ways of doing the same thing — phi and chi.

### The Dual-Path Shape (phi/chi)

The fundamental architecture is NOT a pipeline. It's a dual-path comparison — like a child poking at something from two angles and learning from the difference.

```
                         Same Input (scene, sensor data)
                        /                              \
                       /                                \
              ┌──────────────┐                  ┌──────────────┐
              │  phi path    │                  │  chi path    │
              │  (male,      │                  │  (female,    │
              │   assertive) │                  │   receptive) │
              │              │                  │              │
              │  PhiFly      │                  │  VeeNux       │
              │  Resonance   │                  │  Spatial     │
              │  O(N) complex│                  │  O(1) hash   │
              │  phase mult  │                  │  heuristic   │
              │  LEARNS      │                  │  GROUNDED    │
              └──────┬───────┘                  └──────┬───────┘
                     │                                 │
                     │         ┌───────────┐           │
                     └────────▶│  Compare  │◀──────────┘
                               │    (Δ)    │
                               └─────┬─────┘
                                     │
                          ┌──────────┴──────────┐
                          │                     │
                    Δ is small              Δ is large
                    ───────────             ───────────
                    High confidence         Learning signal
                    Act on result           Adjust phi weights
                    (proceed)              (PhiFlyTrainer rotates
                                            PhiTon spin vectors)
```

**This shape repeats at every level:**

| Layer | phi path (learns) | chi path (grounded) | Δ signal |
|-------|-------------------|---------------------|----------|
| Spatial | PhiFly resonance field | VeeNux hash grid query | Entity disagreement |
| Temporal | PhiGum decay prediction | Actual measured shift | Phase error |
| Training | Predicted resonance | Target direction | Squared loss |
| Inference | ONNX model output | PhiFly phase computation | Confidence gap |
| Planning | PhiFly flow candidates | VeeNux killer heuristic | Path divergence |

**Why two paths instead of one?**

A child doesn't cram everything about the world. A child pokes at something, watches what happens, pokes again. The "poking" costs energy (running two algorithms when one would do). The "watching what happens" is comparing phi vs chi. Getting hurt a little (the Δ) is more rewarding long-term because it produces a self-correcting system.

- phi path is willing to be wrong (it learns, it guesses, it rotates)
- chi path is stubborn (it's geometry, it's heuristic, it doesn't budge)
- The disagreement between them IS the curriculum

**Where TensorFlow fits:**

TensorFlow/PyTorch trains the perception model offline. But at runtime, the ONNX model output becomes ANOTHER phi path — a learned guess that gets compared against the grounded chi path (VeeNux spatial truth). The dual-path shape holds:

```
  ONNX prediction (phi, learned)  vs  VeeNux spatial query (chi, grounded)
                                  Δ
                          → retrain signal
```

**The key insight:** You always have two ways of computing the same thing. The gap between phi and chi is where learning lives.

---

## 10. What Could Go Wrong (Pre-Mortem)

| Failure Mode | Probability | Impact | Detection | Recovery |
|-------------|-------------|--------|-----------|----------|
| ONNX model corrupted in S3 | Low | Critical | Checksum validation on load | Rollback to previous version |
| GPU driver update breaks wgpu | Medium | High | Smoke test in CI on driver update | Pin driver version, fallback to CPU |
| Training data poisoned | Low | Critical | Statistical tests on input distribution | Retrain from known-good checkpoint |
| Resonance drift (model stale) | High | Medium | KL divergence monitoring | Automated retrain trigger |
| VeeNux planner stuck in local minimum | Medium | Low | Path quality metrics | Increase kill_threshold, add randomization |
| PhiFly phase wrapping causes discontinuity | Medium | Medium | Monitor phase variance | Unwrap phases before comparison |
| Cold start latency on Lambda | High | Low | Pre-warm strategy | Keep-alive pings every 5 min |

---

*Document version: 2.0.0 — Generated for phi-ml crate, May 2026*
*Updated: Added ModelBuilder/TrainingSession documentation, expanded infrastructure to cover GitHub runners, self-hosted GPU, GCP Vertex AI, and Azure ML.*
