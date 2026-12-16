use semanticbench::{hybrid::extract_identifiers, bm25, search::{Corpus,Document}};
fn main() -> semanticbench::Result<()> {
 for q in ["SPEC-48 SPEC-482", "spec-482 / SPEC-483", "éSPEC-482", "SPEC-482é", "SPEC-4820", "SPEC-482--PART-99"] { println!("{:?} -> {:?}", q, extract_identifiers(q)); }
 let c=Corpus { dataset_id:"audit".into(), documents:vec![Document{id:"a".into(),title:"a".into(),text:"rare common common".into(),metadata:None},Document{id:"b".into(),title:"b".into(),text:"common".into(),metadata:None}]};
 let i=bm25::Index::build(&c,"audit".into(),bm25::Parameters::default())?;
 let hits=i.search("rare",10)?; let expected=(1.0_f64+(2.0-1.0+0.5)/(1.0+0.5)).ln() * (2.2)/(1.0+1.2*(1.0-0.75+0.75*3.0/2.0));
 println!("bm25 expected={expected:.12} actual={:.12}",hits[0].score); assert!((expected-hits[0].score).abs()<1e-12);
 assert!(i.search("absent",10)?.is_empty()); Ok(())
}
