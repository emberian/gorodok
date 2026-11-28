import Gorodok.Mutations
import Gorodok.WeakeningFixture

open Gorodok

/-- info: 'Gorodok.Dist.expect_const' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.expect_const

/-- info: 'Gorodok.Dist.expect_bind' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.expect_bind

/-- info: 'Gorodok.Dist.expect_map' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.expect_map

/-- info: 'Gorodok.Dist.expect_mono' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.expect_mono

/-- info: 'Gorodok.Dist.expect_nonneg' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.expect_nonneg

/-- info: 'Gorodok.Dist.mass_nonneg' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.mass_nonneg

/-- info: 'Gorodok.Dist.mass_le_one' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.mass_le_one

/-- info: 'Gorodok.Dist.SameLaw.bind' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.SameLaw.bind

/-- info: 'Gorodok.Dist.lr_of_atoms' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.lr_of_atoms

/-- info: 'Gorodok.Dist.atom_bound' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.atom_bound

/-- info: 'Gorodok.Dist.postprocess_lr' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.postprocess_lr

/-- info: 'Gorodok.factor_observation' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms factor_observation

/-- info: 'Gorodok.history_noninterference' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms history_noninterference

/-- info: 'Gorodok.Dist.mem_support_mix' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.mem_support_mix

/-- info: 'Gorodok.Dist.bind_support' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.bind_support

/-- info: 'Gorodok.Dist.expect_mono_on' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.expect_mono_on

/-- info: 'Gorodok.entailedMass_nonneg' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms entailedMass_nonneg

/-- info: 'Gorodok.entailedMass_mono' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms entailedMass_mono

/-- info: 'Gorodok.mem_targets_of_positive' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms mem_targets_of_positive

/-- info: 'Gorodok.auditAllCitable_iff' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms auditAllCitable_iff

/-- info: 'Gorodok.honest_chain_non_escalation' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms honest_chain_non_escalation

/-- info: 'Gorodok.lieCites_log' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms lieCites_log

/-- info: 'Gorodok.escalation_traces_to_a_logged_lie' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms escalation_traces_to_a_logged_lie

/-- info: 'Gorodok.physical_positive_true' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms physical_positive_true

/-- info: 'Gorodok.send_clean' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms send_clean

/-- info: 'Gorodok.replay_clean' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms replay_clean

/-- info: 'Gorodok.honest_replay_warrant_bound' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms honest_replay_warrant_bound

/-- info: 'Gorodok.physical_channel_lr' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms physical_channel_lr

/-- info: 'Gorodok.listener_decision_dpi' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms listener_decision_dpi

/-- info: 'Gorodok.worldInjectedSealMark_leaks' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms worldInjectedSealMark_leaks

/-- info: 'Gorodok.top1_only_audit_escalates_unbacked_claim' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms top1_only_audit_escalates_unbacked_claim

/-- info: 'Gorodok.Pooling.individual_audit_escalates_pooled_weakening' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Pooling.individual_audit_escalates_pooled_weakening

/-- info: 'Gorodok.blurred_eye_bounds_every_decision' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms blurred_eye_bounds_every_decision

/-- info: 'Gorodok.Lexicon.Entails.sound' depends on axioms: [propext] -/
#guard_msgs in
#print axioms Lexicon.Entails.sound

/-- info: 'Gorodok.Lexicon.consequences_entails' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms Lexicon.consequences_entails

/-- info: 'Gorodok.Lexicon.entails_mem_consequences' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms Lexicon.entails_mem_consequences

/-- info: 'Gorodok.Lexicon.honest_chain_non_escalation' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Lexicon.honest_chain_non_escalation

/-- info: 'Gorodok.Lexicon.honest_grounded_chain_is_true' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Lexicon.honest_grounded_chain_is_true

/-- info: 'Gorodok.Dist.mass_pair_le_one' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.mass_pair_le_one

/-- info: 'Gorodok.Dist.majority_is_unique' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms Dist.majority_is_unique
