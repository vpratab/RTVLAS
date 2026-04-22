# DAF26BZ01-NV008 Proposal Checklist

Sources:

- [DAF_26.BZ_R1_PH I.pdf](../reference/DAF_26.BZ_R1_PH%20I.pdf), pages `2-3`
- [DAF_26.BZ_R1_PH I.pdf](../reference/DAF_26.BZ_R1_PH%20I.pdf), page `8`
- [DAF_26.BZ_R1_PH I.pdf](../reference/DAF_26.BZ_R1_PH%20I.pdf), pages `14-18`

## Mandatory Phase I Constraints

- Topic: `DAF26BZ01-NV008 Runtime Assured Autonomy`
- Award maximum: `$300,000`
- Award maximum duration: `6 months`
- Technical volume limit: `20 pages/slides`
- Technical volume formatting: minimum `10-point`, `8.5 x 11`, `1-inch margins`
- Graphics must remain legible in black and white

## Submission Volumes

### Volume 1: Cover Sheet

- public-safe technical abstract
- anticipated benefits and commercial applications
- no proprietary or classified material in the abstract

### Volume 2: Technical Volume

Required DAF additions:

- key personnel
- technical resume for the PI
- citizenship information
- foreign national disclosure details if applicable
- work plan outline in the DAF draft-SOW format

### Volume 3: Cost Volume

- DSIP cost data
- itemized cost listing
- subcontract support where required

### Volumes 4-7

- company commercialization report
- supporting documents
- fraud, waste, and abuse training
- foreign affiliation disclosures

## NV008-Specific Technical Content

The technical volume should clearly address the following topic asks.

### 1. RTAA Architecture

The proposal should define:

- the RTAA system architecture
- integrated functional design elements
- internal and external interfaces
- required communication pathways
- required sensor and information sources

RTVLAS evidence to cite:

- [native/include/rtvlas_native.h](../native/include/rtvlas_native.h)
- [REAL_UAV_INTEGRATION_ARCHITECTURE.md](./REAL_UAV_INTEGRATION_ARCHITECTURE.md)

### 2. Fault Determination Function

The proposal should explain how the system:

- acquires relevant information
- fuses and filters it
- determines whether autonomy is producing incorrect or non-optimal behavior
- avoids excessive false alarms

RTVLAS evidence to cite:

- [engine.rs](../native/src/engine.rs)
- [agent.rs](../native/src/agent.rs)
- [VOLUME_2_DRAFT.md](./VOLUME_2_DRAFT.md)

### 3. Use Cases And Experimental Scenarios

The proposal should include representative use cases involving:

- autonomy faults
- contingency response
- off-nominal environments
- controlled degraded conditions

RTVLAS evidence to cite:

- [gen_flight_data.py](../native/tools/gen_flight_data.py)
- [evaluate_all.sh](../native/scripts/evaluate_all.sh)
- [REVIEWER_GUIDE.md](./REVIEWER_GUIDE.md)

### 4. Mitigation Function

The proposal should outline:

- what happens after a fault is declared
- safe-state transitions
- loiter / restart / reversion / return procedures
- risks of incorrect mitigation

RTVLAS evidence to cite:

- [recovery_sim.rs](../native/src/recovery_sim.rs)
- [PHASE_I_SOW.md](./PHASE_I_SOW.md)
- [RESEARCH_CONOPS.md](../native/docs/RESEARCH_CONOPS.md)

### 5. Phase II Plan

The topic explicitly wants a Phase II technology plan. The proposal should show how Phase I produces:

- a hardened architecture
- representative simulation evidence
- a transition path to real-time lab integration
- a route to surrogate flight demonstration

RTVLAS evidence to cite:

- [SHADOW_MODE_FLIGHT_TEST_PLAN.md](./SHADOW_MODE_FLIGHT_TEST_PLAN.md)
- [REAL_UAV_INTEGRATION_ARCHITECTURE.md](./REAL_UAV_INTEGRATION_ARCHITECTURE.md)

## Writing Guidance For This Repo

- Lead with `runtime assured autonomy`, not `GPS spoofing detector`.
- Present spoofing as a representative autonomy fault trigger, not the whole product.
- Use `mission assurance`, `fault determination`, `reversionary behavior`, and `black-box monitoring` language throughout.
- Keep claim language honest: research prototype, real-time native implementation, government-evaluable, not certified.

## Suggested Volume 2 Structure

1. Problem and mission need
2. Technical approach
3. RTAA architecture
4. Fault determination logic
5. Mitigation and reversion concept
6. Use cases and evaluation plan
7. Phase I work plan and milestones
8. Phase II transition path
9. Team and qualifications
