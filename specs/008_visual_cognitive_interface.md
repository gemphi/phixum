# SPEC-008: Visual Cognitive Interface & 3D Diagnostics

## 1. Executive Summary & Theoretical Grounding

> **Deep Learning Concept Reference (Chollet DL Book §14.4 & §14.5)**:
> *"Making complex high-dimensional cognitive spaces transparent requires interactive visual representation. Combining continuous geometric intuition with discrete symbolic constraint inspection bridges the gap between deep learning perception and human operator understanding, making intelligent systems auditable, trustworthy, and actionable."*

This specification details the **3D Volatility Manifold Component**, **Kuramoto Phase Synchronization Sphere**, **Dual-Cognition Inspector**, and **Real-Time Telemetry Bridge** implemented in `puijs` and connected to the Phixum trading backend.

---

## 2. Architectural Hierarchy Tree

```
puijs / phixum-grpc / phiano
├── 3D Volatility Surface Manifold (Three.js / WebGL)
│   ├── Parametric Geometric Mesh Generator: (Strike, Expiry, ImpliedVol)
│   ├── Curvature Heatmap Shader: Color encodes butterfly density ∂²σ/∂K²
│   ├── Real-Time Order & Trade Projection Points (Live Hit Splatters)
│   ├── Slicing Plane Tool: Strike Skew & Term Structure Curve Overlays
│   └── Camera Controls: OrbitControls with constrained zoom and pitch
├── Kuramoto Phase Sphere 3D Visualizer (Bloch / Unit Sphere)
│   ├── Venue Phase Coordinates: θ_j(t) mapped to sphere equator
│   ├── Order Vector Arrow: R(t) * exp(i * ψ(t)) from origin to surface
│   ├── Cascade Shockwave Animation: Triggered when R(t) > 0.90
│   └── Multi-Venue Orbital Rings (Deribit, Binance, OKX, Hyperliquid)
├── Dual-Cognition Transparency Inspector
│   ├── Continuous Panel (Left): Neural Pricing, IV Skew Confidence, Regime Bars
│   ├── Discrete Panel (Right): Move Collateral Resource, Invariant Proof Badges
│   ├── Real-Time Difference Highlighter: Visualizes delta hedge deviations
│   └── Consensus Verdict Gauge: Action Allowed / Intercepted with Reason
└── Real-Time Streaming Data Bridge
    ├── Server-Sent Events (SSE) / gRPC Streaming Client
    ├── High-Performance State Buffer (usePhixumState React Hook)
    └── Sub-10ms UI Frame Dispatcher (requestAnimationFrame GPU Hook)
```

---

## 3. Component Interaction & Execution Flow

```mermaid
flowchart TD
    A[Phixum Engine / gRPC Streaming Service] -->|Real-Time Telemetry Packets| B[Puijs Streaming Telemetry Client]
    
    B --> C[State Store: usePhixumState Hook]
    
    subgraph "Visual Cognitive Dashboard"
        C --> D[VolSurfaceManifold3D Component]
        C --> E[KuramotoPhaseSphere Component]
        C --> F[DualCognitionInspector Component]
        C --> G[StrategyAstViewer Component]
        
        D --> D1[Render 3D Continuous Spline Mesh]
        D --> D2[Project Live Market Fills on Surface]
        
        E --> E1[Render Venue Phase Vectors on Sphere]
        E --> E2[Pulse Cascade Warning on R_t > 0.90]
        
        F --> F1[Display Neural Confidence Distribution]
        F --> F2[Display Move Linear Collateral Balance]
        
        G --> G1[Render Synthesized Execution Tree]
        G --> G2[Display Formal Invariant Proof Badges]
    end
    
    subgraph "Operator Interactions"
        D --> H[Interactive Manifold Point Selection]
        H --> I[Trigger Manual Quote Recalibration]
        
        F --> J[Audit Invariant Breach Trace]
    end
```

---

## 4. Technical Specification & Data Structures

### 4.1 React / TypeScript Component Interface Matrix

| Component Name | File Path | Props Interface | Rendering Technology | Update Frequency | Primary Cognitive Role |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`VolSurfaceManifold3D`** | `puijs/src/components/3d/VolSurfaceManifold3D.tsx` | `VolSurface3DProps` | Three.js / WebGL / Canvas | $60\text{ fps}$ (GPU Buffers) | Value-centric geometric intuition |
| **`KuramotoPhaseSphere`** | `puijs/src/components/3d/KuramotoPhaseSphere.tsx` | `KuramotoSphereProps` | Three.js / Canvas 2D | $60\text{ fps}$ (Phase Animation) | OOD extreme shift detection |
| **`DualCognitionInspector`** | `puijs/src/components/diagnostics/DualCognitionInspector.tsx` | `DualCognitionProps` | React CSS Grid + SVG Badges | $10\text{ Hz}$ (Tick Updates) | Continuous vs discrete transparency |
| **`StrategyAstViewer`** | `puijs/src/components/dsl/StrategyAstViewer.tsx` | `AstViewerProps` | D3.js / SVG Hierarchy Tree | Event-Driven (On Synthesis) | Program-centric logic inspection |

---

## 5. TypeScript Component Signatures

```typescript
export interface VolSurface3DProps {
  strikes: number[];
  expiries: number[];
  impliedVolMatrix: number[][];
  spotPrice: number;
  tradeHits?: Array<{
    strike: number;
    expiry: number;
    price: number;
    side: 'buy' | 'sell';
    timestamp: number;
  }>;
  width?: number | string;
  height?: number | string;
  onPointSelect?: (strike: number, expiry: number, iv: number) => void;
}

export interface KuramotoSphereProps {
  venuePhases: Array<{
    venue: string;
    phase: number;
    weight: number;
    color?: string;
  }>;
  orderParameter: number;
  meanPhase: number;
  cascadeThreshold?: number;
  onCascadeTrigger?: (orderParameter: number) => void;
}

export interface DualCognitionProps {
  neuralConfidence: number;
  impliedVolExpected: number;
  regimeProbabilities: {
    lowVol: number;
    medVol: number;
    highVol: number;
    dislocated: number;
  };
  allocatedCollateralUsd: number;
  availableCollateralUsd: number;
  invariantsPassed: boolean;
  activeViolations: string[];
  lastDecisionTimeNs: number;
}

export interface AstViewerProps {
  programAst: StrategyProgramAST;
  onNodeClick?: (nodeId: string) => void;
  showProofs?: boolean;
}
```

---

## 6. Verification & Test Criteria

1. **WebGL Frame-Rate Benchmark**: Rendering a $50 \times 50$ volatility manifold mesh with dynamic shader recoloring must maintain steady $\ge 60\text{ fps}$ on standard browser environments.
2. **Phase Cascade Animation Response**: Emitting $R(t) = 0.95$ through the SSE bridge must trigger the shockwave glow animation in `KuramotoPhaseSphere` in $<16\text{ms}$ (single frame).
3. **Dual-Cognition Invariant Highlight**: When an order is rejected due to a Move collateral invariant violation, `DualCognitionInspector` must render the failing rule in high-contrast red with the exact mathematical deficit.
4. **Interactive AST Tree Navigation**: The `StrategyAstViewer` component must render up to 200 AST nodes without SVG layout freezing or DOM re-render thrashing.
