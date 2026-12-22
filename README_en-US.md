[日本語](./README.md) | [English](./README_en-US.md)

# SansaCortexLab

**An AI foundation for collaborative intellectual work by AI specialists, inspired by human creative teams.**

SansaCortexLab is a related project of [Project Sansa](https://github.com/mayusaki3/ProjectSansa). It aims to enable AI specialists with independent roles and expertise to work on tasks through mutual consultation and evaluation.

Its initial intended application is 3D content creation support in [SansaVRM Studio AI](https://github.com/mayusaki3/SansaVRM-Studio-AI). For example, a history specialist could contribute knowledge about historical context and period-appropriate clothing, much like an advisor in a human creative team. The AI foundation is developed independently of the creation tool.

> **Development status: architecture design and verification infrastructure in progress.** The AI runtime, collaboration between AI specialists, and direct editing of LLMs have not yet been implemented or demonstrated.

## 1. Goals

- Build an AI foundation inspired by human intellectual activity, covering reasoning, knowledge, memory, expertise, collaboration, creativity, self-evaluation, value judgments, emotion, and autonomy.
- Enable AI specialists to consult and collaborate with one another as needed.
- Make use of specialized reasoning and expertise while reducing reliance on storing every piece of detailed knowledge within an LLM.
- Use existing open-weight LLMs and investigate analysis and direct editing of trained models for lightweight models and adjustments to response characteristics and value judgments. Additional training is not intended to be the primary approach.
- Verify individual capabilities independently and integrate them in stages.

Research is a means to realize these goals, rather than the project's primary purpose. The overall scope does not imply that every capability will be included in the initial implementation.

## 2. Architectural Direction

### AI runtime (planned)

| Component | Role |
| --- | --- |
| Coordinating AI | Goal understanding, planning, specialist selection, evaluation, and decisions |
| Control program | Execution control for startup and shutdown, communication, state, permissions, and computing resources |
| AI specialists | Specialized reasoning, task handling, consultation, and collaboration |
| Common runtime interface | Abstraction of inference APIs, model management, and capability information |
| Knowledge and memory | External specialized knowledge, individual AI memory, and shared memory |

The planned architecture is hierarchical and distributed, separating intellectual decisions from execution control that requires predictable behavior. Specialists may collaborate autonomously, while software manages communication permissions, circular calls, computing resources, and related constraints.

An AI specialist is not treated as equivalent to an LLM. Multiple specialists may share one LLM or use dedicated models, and the architecture aims to preserve specialist identity and memory when models are replaced. Separation of generative and evaluative functions within AI specialists remains to be specified.

### AI development and editing (planned)

Model analysis, direct editing, and evaluation are separated from the AI runtime. Existing and edited models are intended to share a common model management system, allowing runtime environments to be replaced.

Model size reduction, the separation of reasoning capability from detailed knowledge, and adjustments to responses and ethical judgments remain subjects of future verification. Their feasibility, specific methods, and evaluation criteria have not yet been established.

### Technical direction

| Area | Primary language or technology |
| --- | --- |
| AI runtime | Rust, with C++ where needed |
| AI development and editing | Python, with C++ where needed |
| Verification environment | Azure, GitHub Actions, Python |

The project aims to avoid dependence on a particular LLM or inference environment. Specific models, inference libraries, and collaboration protocols have not yet been selected.

## 3. Current Status (checked on 2026-12-23)

| Area | Status |
| --- | --- |
| AI foundation architecture and principles | Direction established; detailed design in progress |
| Azure CPU verification VM | Provisioned; basic connectivity verified |
| GitHub Actions OIDC authentication to Azure and VM reads | Verified (13 live checks passed; JSON result retrieval confirmed) |
| Automated VM startup, fixed verification, and deallocation | 371 local tests passed, 100% statement and branch coverage of controller and guest Python; initial live run passed, final deallocated state and JSON result retrieval confirmed |
| AI runtime and specialist collaboration | Not implemented |
| LLM selection, inference, and direct editing | Not yet performed |

A CPU VM in Azure is being used to establish a verification path from chat through GitHub Actions. No GPU VM has been provisioned and no LLM has yet been run. Initial live request AZ-05-001 demonstrated startup, the fixed environment probe, deallocation and result retrieval in one workflow. These results demonstrate the Azure verification path, not a working AI foundation.

## 4. Documentation and Development

The following development documents are currently in Japanese.

- [Azure OIDC verification specification and results](./verification/azure/oidc/README.md)
- [Azure VM execution verification requirements](./verification/azure/vm-execution/README.md)
- [State transition and recovery design](./verification/azure/vm-execution/design.md)
- [Internal interface and data contract](./verification/azure/vm-execution/contract.md)
- [Test specification and test preparation results](./verification/azure/vm-execution/test-spec.md)
- [Design decisions and worklog](./LLM_Workspace/Worklog/research.md)

Development proceeds in stages: requirements, design, test specifications and test code, implementation, and verification. Documentation practices draw on [HLDocS](https://github.com/mayusaki3/HLDocS).

- `main`: public development snapshots
- `develop`: ongoing development and verification

No working AI foundation or formal release is available to users at this stage. The repository license has not yet been decided; licenses for individual LLMs and external libraries will be reviewed separately.

## 5. Related Projects

- [Project Sansa](https://github.com/mayusaki3/ProjectSansa) — overall vision and related projects
- [SansaVRM Studio AI](https://github.com/mayusaki3/SansaVRM-Studio-AI) — 3D asset creation and verification environment with AI assistance

---

[Project Sansa](https://github.com/mayusaki3/ProjectSansa) > SansaCortexLab
