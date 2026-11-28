//! A controller owns its percept prefix. Its only inputs after birth are elapsed local
//! time and new sensory observations. Public routes and work orders supply motor handles.
use crate::epistemic::*;
use crate::ledger::{ApertureState, ObligationSpec, PortalId, ResidentId, ThingId};
use crate::percept::*;
use crate::phoneme::IntonationContour::*;
use crate::repair::{episode, strongest_admissible_weakening, AdmissibleAlternative};
use crate::russian::*;
use crate::town::*;
use crate::world::{AlterOp, WorldVerb};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionGoal { pub kind: QuestionKind, pub focus: ClaimProposition }

/// Policies cannot submit a pre-authorized utterance or a hand-picked proof.
#[derive(Clone, Debug)]
pub enum CandidateIntent {
    Tell { claim: ClaimProposition, answering: bool },
    Ask(QuestionGoal),
    Recite,
    OfferDelivery, AcceptDelivery, FinishDelivery,
    Walk(PortalId), OpenDoor(PortalId), Take(ThingId), Deposit(ThingId),
    Inspect(ThingId, Option<ThingId>), Alter(ThingId, AlterOp),
}

pub trait CandidatePolicy {
    fn propose(&mut self, view: &ResidentView<'_>, local_step: u64) -> Option<CandidateIntent>;
}

pub struct ResidentView<'a> {
    pub name: &'static str,
    pub log: &'a [InhabitantPercept],
    pub memory: &'a PrivateMemory,
    pub room: &'static str,
    pub neighbors: &'a BTreeSet<&'static str>,
    pub topics: &'a [ClaimProposition],
    pub questions: &'a [QuestionGoal],
    pub heard: &'a [Heard],
    pub observed: &'a [(ClaimProposition, PerceptSeq)],
    pub delivery_offered: bool,
}

#[derive(Clone, Debug)]
pub struct Heard {
    pub act: ParsedSpeechAct,
    pub source: Option<&'static str>,
    pub in_room: bool,
}

pub struct ResidentMind<P = DutyPolicy> {
    name: &'static str,
    dialect: DialectProfile,
    policy: P,
    lexicon: RussianLexicon,
    log: Vec<InhabitantPercept>,
    memory: PrivateMemory,
    room: &'static str,
    neighbors: BTreeSet<&'static str>,
    topics: Vec<ClaimProposition>,
    questions: Vec<QuestionGoal>,
    observed: Vec<(ClaimProposition, PerceptSeq)>,
    delivery_offered: bool,
}

impl<P: CandidatePolicy> ResidentMind<P> {
    pub fn new(name: &'static str, dialect: DialectProfile, memory: PrivateMemory, policy: P) -> Self {
        Self { name,dialect,policy,lexicon:RussianLexicon::town_default(),log:vec![],memory,room:"",
            neighbors:BTreeSet::new(),topics:vec![],questions:vec![],observed:vec![],delivery_offered:false }
    }
    pub fn consumed(&self) -> usize { self.log.len() }

    fn topic(&mut self, claim: ClaimProposition) {
        if !self.topics.contains(&claim) { self.topics.push(claim); }
    }
    fn investigate(&mut self, focus: ClaimProposition, kind: QuestionKind) {
        let goal = QuestionGoal {focus,kind};
        if !self.questions.contains(&goal) { self.questions.push(goal); }
    }

    fn perceive(&mut self, p: &InhabitantPercept, heard: &mut Vec<Heard>) {
        if self.room != p.place_cue.archetype {
            self.room = p.place_cue.archetype;
            self.neighbors.clear();
        }
        if let PerceptObservation::Speech { co_visible_actor:Some(face), voice,.. } = &p.observation {
            if let Some(name) = face.recognized_name {
                if !self.memory.is_known_resident(name) {
                    self.memory.priors.push(AcquaintancePrior {name,typical_coat:face.coat,stature:face.stature,voice_register:voice.register});
                }
            }
        }
        self.memory.ingest(p);
        match &p.observation {
            PerceptObservation::Visual {actors,objects,transition,actor_cue_index} => {
                // A scene seen through a door can supply evidence, but only a scene
                // containing oneself (or one's first room glance) establishes company.
                if self.log.is_empty() || actors.iter().any(|a| a.recognized_name == Some(self.name)) {
                    self.neighbors = actors.iter().filter_map(|a| a.recognized_name).filter(|n| *n != self.name).collect();
                }
                if let VisualTransitionKind::CompletedAction {predicate,target_kind,..} | VisualTransitionKind::AttemptedOrOngoing {predicate,target_kind} = transition {
                    if interesting(*predicate,target_kind) {
                        let name = actor_cue_index.and_then(|i|actors.get(i as usize)).and_then(|a|a.recognized_name);
                        let target = episode(*predicate,target_kind,name);
                        self.observed.push((target.clone(),p.seq));
                        self.topic(target);
                    }
                }
                for o in objects {
                    let compromised = o.apparent_kind == "сума" && self.memory.mirative_discovery_for(o.apparent_kind).is_some_and(|(_,now)| now == p.seq);
                    let opened = o.mouth_open == Some(true) && self.log.iter().rev().find_map(|q| {
                        if let PerceptObservation::Visual{objects,..}=&q.observation {
                            objects.iter().find(|old|old.apparent_kind == o.apparent_kind).and_then(|old|old.mouth_open)
                        } else {None}
                    }) == Some(false);
                    if compromised || opened {
                        let claim = if compromised {episode(ActionPredicate::BreakSeal,"печать",None)} else {episode(ActionPredicate::Open,o.apparent_kind,None)};
                        self.topic(claim.clone());
                        if !self.observed.iter().any(|(c,_)| c.predicate==claim.predicate && c.object==claim.object && c.subject.is_some()) {
                            self.investigate(claim,QuestionKind::Who);
                        }
                    }
                }
            }
            PerceptObservation::Speech {lattice,co_visible_actor,voice} => {
                let source = co_visible_actor.as_ref().and_then(|a| a.recognized_name);
                if source == Some(self.name) { return; }
                let in_room = voice.direction == RelativeDirection::SameRoom;
                if let Some(n) = source.filter(|_| in_room) { self.neighbors.insert(n); }
                if let Some(h) = self.lexicon.parse_distribution(lattice,6).hypotheses.into_iter().next().filter(|h|h.posterior>=TAU_HEAR) {
                    match &h.act {
                        ParsedSpeechAct::Assert{proposition,..} => {
                            if let Some(LexicalEntity::ObjectKind(kind))=proposition.object {
                                if interesting(proposition.predicate,kind) {
                                    self.topic(proposition.clone());
                                    if proposition.subject.is_some() && in_room {
                                        self.investigate(proposition.clone(),QuestionKind::HowKnow);
                                    }
                                }
                            }
                        }
                        ParsedSpeechAct::Pledge{..} if in_room => self.delivery_offered = true,
                        _=>{}
                    }
                    heard.push(Heard{act:h.act,source,in_room});
                }
            }
            _=>{}
        }
    }

    pub fn step(&mut self, new_percepts: &[InhabitantPercept], local_step: u64) -> Option<WorldVerb> {
        let mut heard=vec![];
        for p in new_percepts {
            assert_eq!(p.seq.0 as usize,self.log.len(),"resident input must extend its own prefix");
            self.perceive(p,&mut heard);
            self.log.push(p.clone());
        }
        let view=ResidentView {name:self.name,log:&self.log,memory:&self.memory,room:self.room,neighbors:&self.neighbors,topics:&self.topics,
            questions:&self.questions,observed:&self.observed,heard:&heard,delivery_offered:self.delivery_offered};
        let intent=self.policy.propose(&view,local_step)?;
        self.realize(intent)
    }

    fn realize(&self, intent: CandidateIntent) -> Option<WorldVerb> {
        use CandidateIntent::*;
        let speech = |words:String,contour,mode| UtteranceProposal {stress_marked_russian:words,contour,mode};
        let proposal = match intent {
            Tell{claim,answering} => {
                let choices=strongest_admissible_weakening(&self.log,&self.memory,&self.lexicon,&claim);
                let cornered=answering && self.memory.protect_self.is_some() && claim.subject == Some(LexicalEntity::PersonName(self.name));
                let denials=choices.iter().filter(|a|cornered && matches!(a,AdmissibleAlternative::Deliberate{spec,..} if spec.edit==LieEdit::FlipPolarity));
                for a in denials.chain(choices.iter().filter(|a|!matches!(a,AdmissibleAlternative::Deliberate{..}))) {
                    let Some(proposal)=a.proposal(&self.lexicon) else {continue};
                    let Ok(auth)=EpistemicAuditor::verify_utterance(&self.log,&self.memory,&self.lexicon,self.dialect,&proposal) else {continue};
                    let matches_intent=match (a,auth.primary_act) {
                        (AdmissibleAlternative::Honest{claim,source,stance,..},Some(ParsedSpeechAct::Assert{proposition,source_kind,stance:s,..}))=> *claim==proposition && *source==source_kind && *stance==s,
                        (AdmissibleAlternative::Deliberate{claim,..},Some(ParsedSpeechAct::Assert{proposition,..}))=>*claim==proposition,
                        (AdmissibleAlternative::Evade,Some(ParsedSpeechAct::Evade))=>true,
                        _=>false,
                    };
                    if matches_intent {
                        return Some(if matches!(a,AdmissibleAlternative::Evade) {WorldVerb::Evade{proposal,responding_to:None}} else {WorldVerb::Assert{proposal}});
                    }
                }
                return None;
            }
            Ask(goal) => {
                let words=match goal.kind {
                    QuestionKind::Who => {
                        // Singular past agrees with interrogative кто.
                        let mut question=goal.focus.clone();
                        question.subject=Some(LexicalEntity::PersonName(self.name));
                        let words=self.lexicon.claim_words(&question)?;
                        let (_,body)=words.split_once(' ')?;
                        format!("кто {}",body.replace("слома́ла","слома́л").replace("откры́ла","откры́л"))
                    }
                    QuestionKind::HowKnow => "отку́да зна́ешь".into(),
                    QuestionKind::Where => {
                        let Some(LexicalEntity::PersonName(n))=goal.focus.subject else{return None};
                        format!("где {}",self.lexicon.name_word(n)?)
                    }
                    QuestionKind::PolarYesNo => self.lexicon.claim_words(&goal.focus)?,
                    _=>return None,
                };
                WorldVerb::Ask{proposal:speech(words,if goal.kind==QuestionKind::PolarYesNo{Ik3PolarQuestion}else{Ik2WhOrEmphasis},UtteranceMode::NonAssertoric)}
            }
            Recite => {
                let (seq,text)=self.log.iter().rev().find_map(|p| {
                    if let PerceptObservation::Visual{objects,..}=&p.observation {
                        objects.iter().find_map(|o|o.inscription_text.filter(|s|s.split_whitespace().count()>=4).map(|s|(p.seq,s)))
                    } else {None}
                })?;
                WorldVerb::Recite{proposal:speech(text.into(),Ik1Declarative,UtteranceMode::Recite{source_seq:seq})}
            }
            OfferDelivery => WorldVerb::Pledge{obligation_id:OBLIGATION_MARFA_SCROLL,addressee:RES_MARFA,
                spec:ObligationSpec::CustodyAt{item:THING_VERSE_SCROLL,target_place:PLACE_CHASOVNYA},deadline_bell:5,
                proposal:speech(format!("{} {} {}", "отнесу́","письмо́","в часо́вне"),Ik1Declarative,UtteranceMode::NonAssertoric)},
            AcceptDelivery => WorldVerb::Evade{responding_to:Some(OBLIGATION_MARFA_SCROLL),proposal:speech("сде́лаю".into(),Ik1Declarative,UtteranceMode::NonAssertoric)},
            FinishDelivery => return Some(WorldVerb::Fulfill{obligation_id:OBLIGATION_MARFA_SCROLL}),
            Walk(via)=>return Some(WorldVerb::Move{via,complete:true}),
            OpenDoor(portal)=>return Some(WorldVerb::Alter{target:None,op:AlterOp::SetPortal{portal,aperture:ApertureState::Open,lock_with_key:None}}),
            Inspect(target,instrument)=>return Some(WorldVerb::Inspect{target,instrument}),
            Take(item)=>return Some(WorldVerb::Take{item}),
            Deposit(item)=>return Some(WorldVerb::Put{item,into_container:None}),
            Alter(target,op)=>return Some(WorldVerb::Alter{target:Some(target),op}),
        };
        let p=match &proposal {
            WorldVerb::Ask{proposal}|WorldVerb::Recite{proposal}|WorldVerb::Pledge{proposal,..}|WorldVerb::Evade{proposal,..}=>proposal,_=>unreachable!()
        };
        EpistemicAuditor::verify_utterance(&self.log,&self.memory,&self.lexicon,self.dialect,p).ok()?;
        Some(proposal)
    }
}

fn interesting(predicate:ActionPredicate,kind:&str)->bool {
    matches!((predicate,kind),(ActionPredicate::Open,"сундук")|(ActionPredicate::BreakSeal,"печать")|(ActionPredicate::Take,"серебро"))
}

/// Each shift names a workplace. Everyone navigates the same street map. The
/// timetable never contains a conversation, a witness requirement, or an episode.
struct Routine {
    stations: [&'static str;5], // night, morning, afternoon, dusk, supper
    dusk_start:u64,
    interest:ActionPredicate,
    check_every:u64,
}
fn routine(id: ResidentId)->Routine {
    use ActionPredicate::*;
    let office="контора"; let hearth="горница"; let shop="лавка"; let chapel="часовня";
    let forge="кузница"; let ferry="переправа"; let yard="двор";
    let (stations,dusk_start,interest,check_every)=match id {
        RES_PYOTR=>([office,office,chapel,chapel,hearth],31,BreakSeal,5),
        RES_FYODOR=>([shop,forge,forge,office,hearth],32,Open,7),
        RES_MARFA=>([office,office,chapel,office,hearth],34,BreakSeal,3),
        RES_NIKITA=>([shop,office,ferry,ferry,shop],33,Open,7),
        RES_SAMSON=>([forge,forge,shop,forge,shop],30,Open,6),
        RES_KUZMA=>([shop,shop,ferry,shop,hearth],30,Open,4),
        RES_ARKHIP=>([yard,hearth,chapel,ferry,yard],30,BreakSeal,4),
        RES_SOFYA=>([hearth,office,chapel,chapel,hearth],31,BreakSeal,3),
        RES_EREMEI=>([shop,ferry,shop,shop,shop],32,BreakSeal,7),
        RES_DUNYA=>([hearth,chapel,hearth,hearth,hearth],33,Open,5),
        RES_TIKHON=>([chapel,chapel,chapel,chapel,hearth],34,BreakSeal,6),
        _=>([ferry,ferry,shop,ferry,hearth],30,Open,5),
    };
    Routine{stations,dusk_start,interest,check_every}
}
fn portal(room:&str)->Option<PortalId>{
    Some(match room {"контора"=>PORTAL_KONTORA_DOOR,"горница"=>PORTAL_HEARTH,"лавка"=>PORTAL_LAVKA_DOOR,
        "кузница"=>PORTAL_KUZNITSA_GATE,"часовня"=>PORTAL_CHASOVNYA_DOOR,"переправа"=>PORTAL_FERRY,_=>return None})
}

pub struct DutyPolicy {
    id:ResidentId,
    routine:Routine,
    random:u64,
    last_walk:Option<(PortalId,usize)>,
    job_stage:u8,
    delivery_stage:u8,
    spoken:BTreeSet<(u64, &'static str, QuestionKind, ClaimProposition)>,
    answers:BTreeSet<(u64, Option<&'static str>,QuestionKind,ClaimProposition)>,
    last_told:Option<ClaimProposition>,
    performed:Option<u64>,
}
impl ResidentMind<DutyPolicy> {
    pub fn berezovka(id:ResidentId,seed:u64)->Self {
        let prof=berezovka_residents().into_iter().find(|p|p.id==id).expect("Berezovka resident");
        let routine=routine(id);
        let mut mem=PrivateMemory::new(vec![]);
        mem.known_places=routine.stations.to_vec();
        if id==RES_FYODOR { mem.protect_self=Some(prof.name); }
        Self::new(prof.name,prof.dialect,mem,DutyPolicy{id,routine,random:seed ^ u64::from(id.0),last_walk:None,job_stage:0,
            delivery_stage:0,spoken:BTreeSet::new(),answers:BTreeSet::new(),last_told:None,performed:None})
    }
}

impl DutyPolicy {
    fn travel(&mut self, v:&ResidentView<'_>,dest:&str)->Option<CandidateIntent>{
        let via=portal(if v.room=="двор"{dest}else{v.room})?;
        if let Some((last,cut))=self.last_walk.take(){
            if last==via && v.log[cut..].iter().any(|p| matches!(p.observation,PerceptObservation::ActionFeedback{outcome:TactileOutcome::Resisted,..})){
                return Some(CandidateIntent::OpenDoor(via));
            }
        }
        self.last_walk=Some((via,v.log.len()));
        Some(CandidateIntent::Walk(via))
    }

    fn labor(&mut self,v:&ResidentView<'_>,slot:u64)->Option<CandidateIntent>{
        use CandidateIntent::*;
        if self.id==RES_FYODOR && v.room=="контора" && self.job_stage<3 {
            // A locksmith who needs cash tests the cashbox first. A resisted latch
            // leads him to the sealed mail instead, then to covering his tracks.
            let seen=|kind| v.log.iter().rev().filter(|p|p.place_cue.archetype==v.room).find_map(|p|match &p.observation{
                PerceptObservation::Visual{objects,..}=>Some(objects.iter().any(|o|o.apparent_kind==kind)),_=>None}).unwrap_or(false);
            let action=match self.job_stage {
                0 if seen("сундук")=>Alter(THING_SUNDUK,AlterOp::OpenContainer),
                1 if seen("сума") && v.log.iter().rev().any(|p|matches!(p.observation,PerceptObservation::ActionFeedback{target_kind:"сундук",outcome:TactileOutcome::Resisted}))=>
                    Alter(THING_SUMA,AlterOp::SeparateSeal{new_remnant_id:THING_BROKEN_SEAL_REMNANT}),
                2 if v.observed.iter().any(|(c,_)|c.predicate==ActionPredicate::BreakSeal && c.subject==Some(LexicalEntity::PersonName(v.name)))=>
                    Alter(THING_SUMA,AlterOp::ApplySeal{wax_stock:THING_FYODOR_WAX,die:THING_COUNTERFEIT_DIE,wax_units:2}),
                _=>return Some(Inspect(THING_SUNDUK,None)),
            };
            self.job_stage+=1;
            return Some(action);
        }
        if self.id==RES_PYOTR && v.room=="контора" && self.delivery_stage==0 && slot>=12 && v.neighbors.contains("Марфа"){
            self.delivery_stage=1;return Some(OfferDelivery);
        }
        if self.id==RES_MARFA && v.delivery_offered {
            let action=match (self.delivery_stage,v.room) {
                (0,"контора")=>AcceptDelivery,(1,"контора")=>Take(THING_VERSE_SCROLL),
                (2,"часовня")=>Deposit(THING_VERSE_SCROLL),(3,"часовня")=>FinishDelivery,_=>return None,
            };
            self.delivery_stage+=1;return Some(action);
        }
        None
    }

    fn conversation(&mut self,v:&ResidentView<'_>,step:u64)->Option<CandidateIntent>{
        use CandidateIntent::*;
        let day=step/48;
        for heard in v.heard.iter().rev().filter(|h|h.in_room) {
            if let ParsedSpeechAct::Ask{kind,focus}= &heard.act {
                let target=match kind {
                    QuestionKind::HowKnow=> self.last_told.clone(),
                    QuestionKind::Where=>None,
                    _=>focus.clone(),
                };
                if let Some(mut claim)=target {
                    if claim.subject.is_none() {
                        if let Some(named)=v.topics.iter().rev().find(|t|t.predicate==claim.predicate && t.object==claim.object && t.subject.is_some()) {
                            claim=named.clone();
                        }
                    }
                    // Only the named resident answers a polar address in company.
                    if *kind==QuestionKind::PolarYesNo && claim.subject != Some(LexicalEntity::PersonName(v.name)){continue;}
                    if self.answers.insert((day,heard.source,*kind,claim.clone())) {
                        self.last_told=Some(claim.clone());
                        return Some(Tell{claim,answering:true});
                    }
                }
            }
        }
        if v.neighbors.is_empty(){return None;}
        if self.id==RES_TIKHON && self.performed!=Some(day) && v.log.iter().any(|p|matches!(&p.observation,PerceptObservation::Visual{objects,..} if objects.iter().any(|o|o.inscription_text.is_some_and(|s|s.split_whitespace().count()>=4)))) {
            self.performed=Some(day);return Some(Recite);
        }
        if self.id==RES_FYODOR {return None;}
        // Prefer cross-examining a named participant when they are in earshot.
        for t in v.topics.iter().rev() {
            if let Some(LexicalEntity::PersonName(n))=t.subject {
                if v.neighbors.contains(n) && self.spoken.insert((day,v.room,QuestionKind::PolarYesNo,t.clone())) {
                    return Some(Ask(QuestionGoal {kind:QuestionKind::PolarYesNo,focus:t.clone()}));
                }
            }
        }
        for q in v.questions.iter().filter(|q|q.kind==QuestionKind::Who || self.id==RES_PYOTR || self.id==RES_SOFYA) {
            if self.spoken.insert((day,v.room,q.kind,q.focus.clone())) {return Some(Ask(q.clone()));}
        }
        let mut topics=v.topics.to_vec();
        topics.sort_by_key(|t|(t.subject.is_some(),t.predicate==self.routine.interest));
        for claim in topics.into_iter().rev(){
            if self.spoken.insert((day,v.room,QuestionKind::When,claim.clone())) {
                self.last_told=Some(claim.clone());
                return Some(Tell{claim,answering:false});
            }
        }
        if self.id==RES_PYOTR && step%48>=24 && !v.neighbors.contains("Никита") && v.log.iter().any(|p|matches!(&p.observation,PerceptObservation::Visual{actors,..} if actors.iter().any(|a|a.recognized_name==Some("Никита")))) {
            let goal=QuestionGoal{kind:QuestionKind::Where,focus:episode(ActionPredicate::Leave,"сума",Some("Никита"))};
            if self.spoken.insert((day,v.room,goal.kind,goal.focus.clone())) {return Some(Ask(goal));}
        }
        None
    }
}

impl CandidatePolicy for DutyPolicy {
    fn propose(&mut self,v:&ResidentView<'_>,step:u64)->Option<CandidateIntent>{
        let slot=step%48;
        let shift=if slot<12||slot>=44{0}else if slot<24{1}else if slot<self.routine.dusk_start{2}else if slot<38{3}else{4};
        let dest=self.routine.stations[shift];
        if v.room!=dest {return self.travel(v,dest);}
        if let Some(action)=self.labor(v,slot){return Some(action);}
        if (12..44).contains(&slot) {
            if let Some(action)=self.conversation(v,step){return Some(action);}
        }
        self.random=self.random.wrapping_mul(6364136223846793005).wrapping_add(1);
        if slot%self.routine.check_every==u64::from(self.id.0)%self.routine.check_every || self.last_walk.take().is_some() {
            let (item,tool)=match (self.id,v.room) {
                (RES_SOFYA,"контора")=>(THING_SUMA,Some(THING_SEAL_LOUPE)),
                (_,"контора")=>(if self.random>>63==0{THING_SUNDUK}else{THING_SUMA},None),
                (RES_ARKHIP,_)=>(THING_LANTERN,None),(RES_FYODOR,_)=>(THING_LOCKSMITH_FILE,None),
                (_,"часовня") if self.delivery_stage>=3 || self.id==RES_TIKHON=>(THING_VERSE_SCROLL,None),
                (_,"лавка")=>(THING_PROVERB_SLIP,None),
                _=>return None,
            };
            return Some(CandidateIntent::Inspect(item,tool));
        }
        None
    }
}
