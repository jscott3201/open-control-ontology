use super::*;
use extension::synthetic::{BOTH, SYNTHETIC, tree};
use extension::tests::brick;
use oxrdf::NamedNodeRef;

const OCO: &str = "https://w3id.org/open-control/brick#";

fn types_for<'a>(g: &'a Graph, iri: &str) -> BTreeSet<&'a str> {
    instance_types(g, NamedNodeRef::new(iri).unwrap().into())
}

fn instance_graph(case: &str, extra: &str) -> Loaded {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let verified = super::super::verify(&root).unwrap();
    let modules = extension::load(&root, &verified.brick, extension::MODULES).unwrap();
    let mut input = Inputs::default();
    input.add(&verified.sources[0]).unwrap();
    for module in &modules {
        input.add(module.bytes()).unwrap();
    }
    input
        .add(&std::fs::read(root.join(format!("tests/instances/{case}.ttl"))).unwrap())
        .unwrap();
    input.add(extra.as_bytes()).unwrap();
    load(&input.data()).unwrap()
}

#[test]
fn demand_override_matches_ancestors_but_not_the_reverse() {
    let data = instance_graph("demand-override", "");
    let demand = types_for(&data.graph, "urn:test:demand");
    let generic = types_for(&data.graph, "urn:test:generic");
    let child = "https://w3id.org/open-control/brick#Demand_Override_Status";
    assert!(demand.contains(child));
    assert!(!generic.contains(child));
    for ancestor in ["Overridden_Status", "Status", "Point"] {
        let iri = format!("https://brickschema.org/schema/Brick#{ancestor}");
        assert!(demand.contains(iri.as_str()), "{ancestor}");
        assert!(generic.contains(iri.as_str()), "{ancestor}");
    }
}

#[test]
fn equipment_roles_match_hvac_but_not_air_handlers_or_exchangers() {
    let data = instance_graph("equipment", "");
    for (id, class) in [
        ("erv", "Energy_Recovery_Ventilation_Unit"),
        ("drive", "Energy_Recovery_Device"),
        ("auxiliary", "Auxiliary_Heater"),
        ("heater", "Rooftop_Unit_Heater"),
    ] {
        let types = types_for(&data.graph, &format!("urn:test:{id}"));
        assert!(types.contains(format!("{OCO}{class}").as_str()), "{id}");
        for ancestor in ["HVAC_Equipment", "Equipment"] {
            let iri = format!("https://brickschema.org/schema/Brick#{ancestor}");
            assert!(types.contains(iri.as_str()), "{class} missing {ancestor}");
        }
        for excluded in ["Air_Handling_Unit", "Heat_Exchanger", "Point"] {
            let iri = format!("https://brickschema.org/schema/Brick#{excluded}");
            assert!(!types.contains(iri.as_str()), "{class} matches {excluded}");
        }
    }
}

#[test]
fn measured_points_match_their_brick_parents_but_not_the_reverse() {
    const BRICK: &str = "https://brickschema.org/schema/Brick#";
    let cases = [
        ("vfd_bypass_status", "Bypass_Status", "Status", "Status"),
        ("chiller_load", "Chiller_Load_Sensor", "Sensor", "Sensor"),
        (
            "comp_discharge_temp",
            "Compressor_Discharge_Refrigerant_Temperature_Sensor",
            "Temperature_Sensor",
            "Sensor",
        ),
        ("defrost_status", "Defrost_Status", "Status", "Status"),
        (
            "boiler_firing_rate",
            "Firing_Rate_Sensor",
            "Sensor",
            "Sensor",
        ),
        (
            "erv_frost_prot",
            "Frost_Protection_Status",
            "Status",
            "Status",
        ),
        (
            "liquid_temp",
            "Liquid_Line_Refrigerant_Temperature_Sensor",
            "Temperature_Sensor",
            "Sensor",
        ),
        (
            "suction_temp",
            "Suction_Line_Refrigerant_Temperature_Sensor",
            "Temperature_Sensor",
            "Sensor",
        ),
        (
            "rht_coil_entering_temp",
            "Reheat_Coil_Entering_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "rht_coil_leaving_temp",
            "Reheat_Coil_Leaving_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "erv_oa_leaving_temp",
            "Recovery_Leaving_Outside_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "cond_leaving_temp",
            "Condenser_Leaving_Air_Temperature_Sensor",
            "Air_Temperature_Sensor",
            "Sensor",
        ),
        (
            "primary_entering_temp",
            "Primary_Entering_Water_Temperature_Sensor",
            "Entering_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "primary_leaving_temp",
            "Primary_Leaving_Water_Temperature_Sensor",
            "Leaving_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "primary_flow",
            "Primary_Water_Flow_Sensor",
            "Water_Flow_Sensor",
            "Sensor",
        ),
        (
            "secondary_entering_temp",
            "Secondary_Entering_Water_Temperature_Sensor",
            "Entering_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "secondary_leaving_temp",
            "Secondary_Leaving_Water_Temperature_Sensor",
            "Leaving_Water_Temperature_Sensor",
            "Sensor",
        ),
        (
            "secondary_flow",
            "Secondary_Water_Flow_Sensor",
            "Water_Flow_Sensor",
            "Sensor",
        ),
    ];
    let mut generic = String::new();
    for parent in cases.iter().map(|case| case.2).collect::<BTreeSet<_>>() {
        generic.push_str(&format!("<urn:generic:{parent}> a <{BRICK}{parent}> .\n"));
    }
    let data = instance_graph("measured", &generic);
    for (point, child, parent, kind) in cases {
        let types = types_for(&data.graph, &format!("urn:test:{point}"));
        let generic = types_for(&data.graph, &format!("urn:generic:{parent}"));
        let class = format!("{OCO}{child}");
        assert!(types.contains(class.as_str()), "{point}");
        assert!(
            !generic.contains(class.as_str()),
            "{parent} matches {child}"
        );
        for ancestor in [parent, kind, "Point"] {
            let iri = format!("{BRICK}{ancestor}");
            assert!(types.contains(iri.as_str()), "{child} missing {ancestor}");
            assert!(
                generic.contains(iri.as_str()),
                "{parent} missing {ancestor}"
            );
        }
    }
}

#[test]
fn computed_points_match_their_software_hierarchy_without_sensor_ancestry() {
    let data = instance_graph("signals", "");
    for (id, class, aggregate) in [
        ("damper-max", "Max_Zone_Damper_Position", true),
        ("reheat", "Zone_Reheat_Fraction", true),
        ("open", "Zone_Damper_Open_Fraction", true),
        ("upper", "Zone_Damper_Command_Top_Half_Average", true),
        ("lower", "Zone_Damper_Command_Bottom_Half_Average", true),
        ("coil-max", "Max_Chilled_Water_Coil_Valve_Position", true),
        ("cooling-max", "Max_Cooling_Valve_Commanded_Position", true),
        ("heating-max", "Max_Heating_Valve_Commanded_Position", true),
        ("firing-count", "Active_Boiler_Stage_Count", true),
        ("satisfied", "Satisfied_Zone_Fraction", true),
        ("peers", "Median_Neighbor_Zone_Air_Temperature", true),
        (
            "evaporating",
            "Evaporating_Refrigerant_Saturation_Temperature",
            false,
        ),
        (
            "condensing",
            "Condensing_Refrigerant_Saturation_Temperature",
            false,
        ),
        (
            "valve-baseline",
            "Cooling_Coil_Valve_Command_Baseline",
            false,
        ),
        ("expected-mode", "Expected_Operating_Mode", false),
        ("fan-flow", "Expected_Fan_Air_Flow", false),
        ("reference", "Primary_Air_Flow_Reference", false),
        ("rise", "Expected_Reheat_Coil_Air_Temperature_Rise", false),
        ("fuel", "Fuel_Input_Power", false),
        ("load", "Hot_Water_Plant_Load_Fraction", false),
        ("actual-hx", "Heat_Exchanger_Effectiveness", false),
        (
            "expected-hx",
            "Expected_Heat_Exchanger_Effectiveness",
            false,
        ),
        ("expected-power", "Expected_Pump_Power", false),
        ("split", "Condenser_Air_Temperature_Split_Baseline", false),
    ] {
        let types = types_for(&data.graph, &format!("urn:test:{id}"));
        for local in [class, "DerivedSignal", "SoftwareSignal"] {
            assert!(
                types.contains(format!("{OCO}{local}").as_str()),
                "{id} missing {local}"
            );
        }
        assert_eq!(
            types.contains(format!("{OCO}DerivedAggregate").as_str()),
            aggregate,
            "{id}"
        );
        assert!(
            types.contains("https://brickschema.org/schema/Brick#Point"),
            "{id}"
        );
        assert!(
            !types.contains("https://brickschema.org/schema/Brick#Sensor"),
            "{id}"
        );
        assert!(
            !types.contains("https://brickschema.org/schema/Brick#Temperature_Sensor"),
            "{id}"
        );
    }
}

fn tag(name: &str) -> String {
    format!("<https://brickschema.org/schema/BrickTag#{name}>")
}

#[test]
fn shipped_classes_have_exact_direct_semantics() {
    const BRICK: &str = "https://brickschema.org/schema/Brick#";
    let class_iri = |name: &str| match name.strip_prefix("oco:") {
        Some(local) => format!("<{OCO}{local}>"),
        None => format!("<{BRICK}{name}>"),
    };
    const FLOW: &str = "<http://qudt.org/vocab/quantitykind/VolumeFlowRate>";
    const DELTA_T: &str = "<http://qudt.org/vocab/quantitykind/TemperatureDifference>";
    const AIR: &str = "<https://brickschema.org/schema/Brick#Air>";
    const RATIO: &str = "<http://qudt.org/vocab/quantitykind/DimensionlessRatio>";
    const TEMPERATURE: &str = "<http://qudt.org/vocab/quantitykind/Temperature>";
    const REFRIGERANT: &str = "<https://brickschema.org/schema/Brick#Refrigerant>";
    // Class, direct parent (Brick unless prefixed), tags, quantity and substance.
    #[rustfmt::skip]
    let cases = [
        ("Demand_Override_Status", "Overridden_Status", "Demand Overridden Point Status", "", ""),
        ("SoftwareSignal", "Point", "Point", "", ""),
        ("DerivedSignal", "oco:SoftwareSignal", "Point", "", ""),
        ("DerivedAggregate", "oco:DerivedSignal", "Point", "", ""),
        ("DerivationFunction", "Class", "", "", ""),
        ("Energy_Recovery_Ventilation_Unit", "HVAC_Equipment", "Energy Equipment HVAC Recovery Unit Ventilation", "", ""),
        ("Energy_Recovery_Device", "HVAC_Equipment", "Device Energy Equipment HVAC Recovery", "", ""),
        ("Auxiliary_Heater", "HVAC_Equipment", "Equipment HVAC Heater", "", ""),
        ("Rooftop_Unit_Heater", "HVAC_Equipment", "Equipment HVAC Heater RTU Rooftop", "", ""),
        ("Bypass_Status", "Status", "Bypass Motor Point Status VFD", "", ""),
        ("Chiller_Load_Sensor", "Sensor", "Capacity Chiller Load Point Sensor", RATIO, ""),
        ("Firing_Rate_Sensor", "Sensor", "Boiler Point Ratio Sensor", RATIO, ""),
        ("Defrost_Status", "Status", "Cycle Frost Point Status", "", ""),
        ("Frost_Protection_Status", "Status", "Frost Point Protect Status", "", ""),
        ("Compressor_Discharge_Refrigerant_Temperature_Sensor", "Temperature_Sensor",
            "Compressor Discharge Point Refrigerant Sensor Temperature", "", REFRIGERANT),
        ("Liquid_Line_Refrigerant_Temperature_Sensor", "Temperature_Sensor",
            "Liquid Point Refrigerant Sensor Temperature", "", REFRIGERANT),
        ("Suction_Line_Refrigerant_Temperature_Sensor", "Temperature_Sensor",
            "Point Refrigerant Sensor Suction Temperature", "", REFRIGERANT),
        ("Reheat_Coil_Entering_Air_Temperature_Sensor", "Air_Temperature_Sensor",
            "Air Coil Entering Point Reheat Sensor Temperature", "", ""),
        ("Reheat_Coil_Leaving_Air_Temperature_Sensor", "Air_Temperature_Sensor",
            "Air Coil Leaving Point Reheat Sensor Temperature", "", ""),
        ("Recovery_Leaving_Outside_Air_Temperature_Sensor", "Air_Temperature_Sensor",
            "Air Leaving Outside Point Recovery Sensor Temperature", "", ""),
        ("Condenser_Leaving_Air_Temperature_Sensor", "Air_Temperature_Sensor",
            "Air Condenser Leaving Point Sensor Temperature", "", ""),
        ("Primary_Entering_Water_Temperature_Sensor", "Entering_Water_Temperature_Sensor",
            "Entering Exchanger Heat Point Sensor Temperature Water", "", ""),
        ("Secondary_Entering_Water_Temperature_Sensor", "Entering_Water_Temperature_Sensor",
            "Entering Exchanger Heat Point Sensor Temperature Water", "", ""),
        ("Primary_Leaving_Water_Temperature_Sensor", "Leaving_Water_Temperature_Sensor",
            "Exchanger Heat Leaving Point Sensor Temperature Water", "", ""),
        ("Secondary_Leaving_Water_Temperature_Sensor", "Leaving_Water_Temperature_Sensor",
            "Exchanger Heat Leaving Point Sensor Temperature Water", "", ""),
        ("Primary_Water_Flow_Sensor", "Water_Flow_Sensor", "Exchanger Flow Heat Point Sensor Water", "", ""),
        ("Secondary_Water_Flow_Sensor", "Water_Flow_Sensor", "Exchanger Flow Heat Point Sensor Water", "", ""),
    ];
    // Inputs use the same namespace convention as parents; functions are OCO individuals.
    #[rustfmt::skip]
    let computed = [
        ("Max_Zone_Damper_Position", "oco:DerivedAggregate", "Damper Max Point Position Zone", RATIO, "",
            "Damper_Position_Sensor", "MaximumValue"),
        ("Zone_Reheat_Fraction", "oco:DerivedAggregate", "Point Ratio Reheat Zone", RATIO, "",
            "Valve_Position_Command", "FractionAboveThreshold"),
        ("Zone_Damper_Open_Fraction", "oco:DerivedAggregate", "Damper Open Point Ratio Zone", RATIO, "",
            "Damper_Position_Command", "FractionAboveThreshold"),
        ("Zone_Damper_Command_Top_Half_Average", "oco:DerivedAggregate", "Average Damper High Point Position Zone", RATIO, "",
            "Damper_Position_Command", "TopHalfAverage"),
        ("Zone_Damper_Command_Bottom_Half_Average", "oco:DerivedAggregate", "Average Damper Low Point Position Zone", RATIO, "",
            "Damper_Position_Command", "BottomHalfAverage"),
        ("Max_Chilled_Water_Coil_Valve_Position", "oco:DerivedAggregate", "Chilled Coil Max Point Position Valve Water", RATIO, "",
            "Valve_Position_Sensor Valve_Position_Command", "MaximumValue"),
        ("Max_Cooling_Valve_Commanded_Position", "oco:DerivedAggregate", "Cooling Max Point Position Valve", RATIO, "",
            "Valve_Position_Command", "MaximumValue"),
        ("Max_Heating_Valve_Commanded_Position", "oco:DerivedAggregate", "Heating Max Point Position Valve", RATIO, "",
            "Valve_Position_Command", "MaximumValue"),
        ("Active_Boiler_Stage_Count", "oco:DerivedAggregate", "Active Boiler Count Point Stage",
            "<http://qudt.org/vocab/quantitykind/Count>", "", "Run_Status", "ActiveMemberCount"),
        ("Satisfied_Zone_Fraction", "oco:DerivedAggregate", "Point Ratio Zone", RATIO, "",
            "Zone_Air_Temperature_Sensor Heating_Zone_Air_Temperature_Setpoint Cooling_Zone_Air_Temperature_Setpoint Target_Zone_Air_Temperature_Setpoint", "SatisfiedFraction"),
        ("Median_Neighbor_Zone_Air_Temperature", "oco:DerivedAggregate", "Air Point Temperature Zone", TEMPERATURE,
            "<https://brickschema.org/schema/Brick#Zone_Air>", "Zone_Air_Temperature_Sensor", "MedianExcludingSubject"),
        ("Evaporating_Refrigerant_Saturation_Temperature", "oco:DerivedSignal", "Point Refrigerant Suction Temperature",
            TEMPERATURE, REFRIGERANT, "Pressure_Sensor Temperature_Sensor", "EvaporatingSaturationTemperature"),
        ("Condensing_Refrigerant_Saturation_Temperature", "oco:DerivedSignal", "Condensing Point Refrigerant Temperature",
            TEMPERATURE, REFRIGERANT, "Pressure_Sensor", "SaturationTemperatureFromPressure"),
        ("Cooling_Coil_Valve_Command_Baseline", "oco:DerivedSignal", "Coil Cooling Point Position Valve", RATIO, "",
            "Outside_Air_Temperature_Sensor Supply_Air_Temperature_Setpoint", "SiteFittedBaseline"),
        ("Expected_Operating_Mode", "oco:DerivedSignal", "Mode Operating Point", "", "",
            "Outside_Air_Temperature_Sensor Occupancy_Command Zone_Air_Temperature_Sensor \
             Heating_Zone_Air_Temperature_Setpoint Cooling_Zone_Air_Temperature_Setpoint \
             Target_Zone_Air_Temperature_Setpoint oco:SoftwareSignal", "ExpectedOperatingMode"),
        ("Expected_Fan_Air_Flow", "oco:DerivedSignal", "Air Fan Flow Point", FLOW, AIR,
            "Start_Stop_Command Fan_Speed_Command Speed_Sensor Air_Differential_Pressure_Sensor \
             Air_Static_Pressure_Sensor Damper_Position_Command Damper_Position_Sensor Fan_On_Off_Status", "SiteFittedBaseline"),
        ("Primary_Air_Flow_Reference", "oco:DerivedSignal", "Air Flow Point Supply", FLOW,
            "<https://brickschema.org/schema/Brick#Supply_Air>",
            "Air_Flow_Sensor Damper_Position_Command Damper_Position_Sensor Air_Differential_Pressure_Sensor \
             Air_Static_Pressure_Sensor", "IndependentAirFlowReference"),
        ("Expected_Reheat_Coil_Air_Temperature_Rise", "oco:DerivedSignal", "Air Coil Differential Point Reheat Temperature",
            DELTA_T, AIR, "Fan_On_Off_Status Speed_Sensor Air_Flow_Sensor oco:Reheat_Coil_Entering_Air_Temperature_Sensor \
             Valve_Position_Command Valve_Position_Sensor Supply_Hot_Water_Temperature_Sensor \
             Entering_Hot_Water_Temperature_Sensor Leaving_Hot_Water_Temperature_Sensor \
             Hot_Water_Flow_Sensor Hot_Water_Differential_Pressure_Sensor", "SiteFittedBaseline"),
        ("Fuel_Input_Power", "oco:DerivedSignal", "Point Power", "<http://qudt.org/vocab/quantitykind/Power>", "",
            "Natural_Gas_Flow_Sensor", "FuelInputPower"),
        ("Hot_Water_Plant_Load_Fraction", "oco:DerivedSignal", "Hot Load Plant Point Ratio Water", RATIO, "",
            "Thermal_Power_Sensor", "PlantLoadFraction"),
        ("Heat_Exchanger_Effectiveness", "oco:DerivedSignal", "Exchanger Heat Point Ratio", RATIO, "",
            "oco:Primary_Entering_Water_Temperature_Sensor oco:Primary_Leaving_Water_Temperature_Sensor \
             oco:Secondary_Entering_Water_Temperature_Sensor oco:Secondary_Leaving_Water_Temperature_Sensor \
             oco:Primary_Water_Flow_Sensor oco:Secondary_Water_Flow_Sensor", "HeatExchangerEffectiveness"),
        ("Expected_Heat_Exchanger_Effectiveness", "oco:DerivedSignal", "Exchanger Heat Point Ratio", RATIO, "",
            "oco:Primary_Entering_Water_Temperature_Sensor oco:Secondary_Entering_Water_Temperature_Sensor \
             oco:Primary_Water_Flow_Sensor oco:Secondary_Water_Flow_Sensor Operating_Mode_Status Enable_Command \
             Valve_Position_Command Valve_Position_Sensor", "CleanHeatExchangerModel"),
        ("Expected_Pump_Power", "oco:DerivedSignal", "Electric Point Power Pump Real",
            "<http://qudt.org/vocab/quantitykind/ActivePower>", "",
            "Speed_Sensor Speed_Setpoint Water_Flow_Sensor Water_Differential_Pressure_Sensor \
             Stages_Status Pump_On_Off_Status", "SiteFittedBaseline"),
        ("Condenser_Air_Temperature_Split_Baseline", "oco:DerivedSignal", "Air Condenser Differential Point Temperature",
            DELTA_T, AIR, "Stages_Status On_Off_Status Outside_Air_Temperature_Sensor", "SiteFittedBaseline"),
    ];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declarations =
        graph(&std::fs::read(root.join("extensions/brick_extension_oco.ttl")).unwrap()).unwrap();
    let mut remaining = local_classes(&declarations, OCO);
    let plain = cases
        .into_iter()
        .map(|(name, parent, tags, quantity, substance)| {
            (name, parent, tags, quantity, substance, "", "")
        });
    for (name, parent, tags, quantity, substance, inputs, function) in plain.chain(computed) {
        let iri = format!("{OCO}{name}");
        let class = NamedNodeRef::new(&iri).unwrap();
        assert!(
            remaining.remove(&class.to_string()),
            "missing or repeated {name}"
        );
        let parent = class_iri(parent);
        for (predicate, expected) in [
            (RDFS_SUBCLASSOF.as_str().to_owned(), Names::from([parent])),
            (
                format!("{BRICK}hasAssociatedTag"),
                tags.split_whitespace().map(tag).collect(),
            ),
            (
                format!("{BRICK}hasQuantity"),
                quantity.split_whitespace().map(String::from).collect(),
            ),
            (
                format!("{BRICK}hasSubstance"),
                substance.split_whitespace().map(String::from).collect(),
            ),
            (
                format!("{OCO}inputClass"),
                inputs.split_whitespace().map(class_iri).collect(),
            ),
            (
                format!("{OCO}derivationFunction"),
                function
                    .split_whitespace()
                    .map(|f| format!("<{OCO}{f}>"))
                    .collect(),
            ),
        ] {
            let actual = declarations
                .objects_for_subject_predicate(class, NamedNodeRef::new(&predicate).unwrap())
                .map(|term| term.to_string())
                .collect::<Names>();
            assert_eq!(actual, expected, "{name} {predicate}");
        }
    }
    assert!(remaining.is_empty(), "unlisted classes: {remaining:?}");
}

/// `operations` names the shared case states and claim outcomes, and no claim
/// level: each host publishes its own.
#[test]
fn operations_classes_have_their_parents_and_only_the_shared_individuals() {
    const EVENT: &str = "<https://w3id.org/rec#Event>";
    const ENTITY: &str = "<https://brickschema.org/schema/Brick#Entity>";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declarations =
        graph(&std::fs::read(root.join("extensions/operations.ttl")).unwrap()).unwrap();
    let mut remaining = local_classes(&declarations, OCO);
    #[rustfmt::skip]
    let cases = [
        ("Content_Revision", ENTITY, ""),
        ("Fault_Case", EVENT, ""),
        ("Fault_Case_State", ENTITY,
            "FaultCaseOpen FaultCaseAcknowledged FaultCaseRetest FaultCaseClosed \
             FaultCaseDismissed FaultCaseSnoozed"),
        ("Command_Claim", EVENT, ""),
        ("Claim_Outcome", ENTITY, "ClaimApplied ClaimShadowed ClaimRefused ClaimFailed ClaimUnknown"),
        ("Claim_Level", ENTITY, ""),
    ];
    for (name, parent, individuals) in cases {
        let iri = format!("{OCO}{name}");
        let class = NamedNodeRef::new(&iri).unwrap();
        assert!(
            remaining.remove(&class.to_string()),
            "missing or repeated {name}"
        );
        let parents = declarations
            .objects_for_subject_predicate(class, RDFS_SUBCLASSOF)
            .map(|term| term.to_string())
            .collect::<Names>();
        assert_eq!(parents, Names::from([parent.to_owned()]), "{name}");
        let members = declarations
            .subjects_for_predicate_object(RDF_TYPE, class)
            .map(|subject| subject.to_string())
            .collect::<Names>();
        let expected = individuals
            .split_whitespace()
            .map(|local| format!("<{OCO}{local}>"))
            .collect::<Names>();
        assert_eq!(members, expected, "{name}");
    }
    assert!(remaining.is_empty(), "unlisted classes: {remaining:?}");
}

#[test]
fn downstream_tag_rule_infers_demand_only_for_the_specialization() {
    use shifty_engine::{CompiledShapes, SessionData, SessionOptions};

    // Isolate Brick's SPARQL rule from inherited triple rules. This session
    // and its inferred graph never feed either qualification pass.
    let mut shapes = instance_graph("demand-override", "");
    let data = shapes.graph.clone();
    let owner =
        NamedNodeRef::new("https://brickschema.org/schema/BrickShape#TagInferenceRule").unwrap();
    shapes.graph = shapes
        .graph
        .iter()
        .filter(|t| t.predicate != SH_RULE || t.subject == NamedOrBlankNodeRef::NamedNode(owner))
        .map(|t| t.into_owned())
        .collect();
    assert_eq!(shapes.graph.triples_for_predicate(SH_RULE).count(), 1);
    let has_tag = NamedNodeRef::new("https://brickschema.org/schema/Brick#hasTag").unwrap();
    let point = NamedNodeRef::new("urn:test:demand").unwrap();
    assert!(
        data.objects_for_subject_predicate(point, has_tag)
            .next()
            .is_none()
    );
    let compiled = CompiledShapes::compile(shapes).unwrap();
    let session = compiled
        .session(
            SessionData::Separate(data),
            SessionOptions {
                inference: true,
                graph_mode: Data,
                ..Default::default()
            },
        )
        .unwrap();
    let tags = |subject: &str| {
        session
            .inferred()
            .iter()
            .map(|t| t.as_ref())
            .filter(|t| {
                t.predicate == has_tag
                    && t.subject
                        == NamedOrBlankNodeRef::NamedNode(NamedNodeRef::new(subject).unwrap())
            })
            .map(|t| t.object.to_string())
            .collect::<Names>()
    };
    assert_eq!(
        tags("urn:test:demand"),
        Names::from(["Demand", "Overridden", "Point", "Status"].map(tag))
    );
    assert_eq!(
        tags("urn:test:generic"),
        Names::from(["Overridden", "Point", "Status"].map(tag))
    );
}

fn ttl(body: &str) -> Graph {
    graph(format!("@prefix sh: <{SH}> .\n{body}").as_bytes()).unwrap()
}

fn report(body: &str) -> Result<Report, Error> {
    let g = ttl(body);
    normalize(&g, &g, &g, Origin::Python)
}

const RESULT: &str = r#"[] a sh:ValidationReport ; sh:conforms false ; sh:result _:a .
_:a a sh:ValidationResult ; sh:focusNode <urn:f> ; sh:resultPath <urn:p> ;
    sh:resultSeverity sh:Violation ; sh:value "one"@en ;
    sh:sourceConstraintComponent sh:ClassConstraintComponent ; sh:sourceShape <urn:s> ."#;

#[test]
fn all_fields_and_multiplicity_matter_but_messages_and_ids_do_not() {
    let baseline = report(RESULT).unwrap();
    for part in [
        "urn:f",
        "urn:p",
        "Violation",
        "\"one\"",
        "@en",
        "ClassConstraintComponent",
        "urn:s",
    ] {
        assert_ne!(
            baseline,
            report(&RESULT.replace(
                part,
                match part {
                    "@en" => "@fr",
                    "\"one\"" => "\"two\"",
                    s if s.starts_with("urn:") => "urn:other",
                    _ => "Other",
                }
            ))
            .unwrap(),
            "{part}"
        );
    }
    let renamed = RESULT
        .replace("_:a", "_:b")
        .replace("sh:value", "sh:resultMessage \"msg\" ; sh:value");
    assert_eq!(baseline, report(&renamed).unwrap());
    let both = format!(
        "{}\n{}",
        RESULT.replace("sh:result _:a", "sh:result _:b, _:a"),
        renamed.lines().skip(1).collect::<Vec<_>>().join("\n")
    );
    let twice = report(&both).unwrap();
    assert_eq!(twice.results.len(), 2);
    assert_eq!(twice.results[0], twice.results[1]);
    assert_ne!(baseline, twice);
    let absent = report(
        &RESULT
            .replace("sh:resultPath <urn:p> ;", "")
            .replace("sh:value \"one\"@en ;", ""),
    )
    .unwrap();
    assert_eq!(absent.results[0].value, None);
    assert_eq!(absent.results[0].path, None);
}

#[test]
fn malformed_reports_fail_closed() {
    for body in [
        "",
        "[] a sh:ValidationReport .",
        "[] a sh:ValidationReport ; sh:conforms false .",
        "[] a sh:ValidationReport ; sh:conforms true, false .",
        "[] a sh:ValidationReport ; sh:conforms true . [] a sh:ValidationReport ; sh:conforms true .",
        &RESULT.replace("sh:resultSeverity sh:Violation ;", ""),
        &RESULT.replace("false", "true"),
        &RESULT.replace("sh:Violation", "sh:Violation, sh:Warning"),
        &RESULT.replace("<urn:p>", "[ sh:inversePath _:loop ]"),
    ] {
        assert!(matches!(report(body), Err(Error::Report(_))), "{body}");
    }
}

#[test]
fn complex_paths_preserve_sequence_and_canonicalize_alternatives() {
    let expr = "([ sh:inversePath <urn:a> ] [ sh:alternativePath ( <urn:c> <urn:b> ) ] [ sh:zeroOrMorePath <urn:d> ] [ sh:oneOrMorePath <urn:e> ] [ sh:zeroOrOnePath <urn:f> ])";
    let r = report(&RESULT.replace("<urn:p>", expr)).unwrap();
    assert_eq!(
        r.results[0].path.as_deref(),
        Some(
            "sequence(inverse(<urn:a>),alternative(<urn:b>,<urn:c>),zeroOrMore(<urn:d>),oneOrMore(<urn:e>),zeroOrOne(<urn:f>))"
        )
    );
}

#[test]
fn focus_counts_reject_missing_empty_short_and_unexplained_reasons() {
    let a = oxrdf::Term::from(oxrdf::Literal::new_simple_literal("a"));
    let b = oxrdf::Term::from(oxrdf::Literal::new_simple_literal("b"));
    let node = "http://www.w3.org/ns/shacl#NodeConstraintComponent";
    let other = "http://www.w3.org/ns/shacl#NodeKindConstraintComponent";
    let results = [(&a, node), (&b, other)];
    assert!(consistent_foci([(&b, 1), (&a, 2)], results));
    assert!(consistent_foci([(&b, 1), (&b, 1)], [(&b, other); 2]));
    assert!(!consistent_foci([(&a, 2)], results));
    assert!(!consistent_foci([(&a, 1), (&b, 1)], [(&a, node)]));
    assert!(!consistent_foci([(&a, 1), (&a, 0)], [(&a, node)]));
    assert!(!consistent_foci([(&a, 1)], [(&a, node); 2]));
    assert!(!consistent_foci([(&a, 1), (&b, 2)], results));
}

#[test]
fn long_in_lists_preserve_order_and_reject_cycles() {
    let items = (0..87).map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
    let source = format!("[ sh:path <urn:p> ; sh:in ({items}) ]");
    let shapes = ttl(&format!("<urn:s> sh:property {source} ."));
    let check = |copy: &str| {
        normalize(
            &ttl(&RESULT.replace("<urn:s>", copy)),
            &shapes,
            &Graph::new(),
            Origin::Python,
        )
    };
    assert!(check(&source).is_ok());
    assert!(check(&source.replace("85 86", "86 85")).is_err());
    let cyclic = format!(
        "{} _:list <{}> 1 ; <{}> _:list .",
        RESULT.replace("<urn:s>", "[ sh:path <urn:p> ; sh:in _:list ]"),
        RDF_FIRST.as_str(),
        RDF_REST.as_str()
    );
    assert!(
        matches!(report(&cyclic), Err(Error::Report(msg)) if msg.contains("recursive or large"))
    );
}

#[test]
fn only_exact_component_iris_count() {
    let mut coverage = Coverage::default();
    coverage.inventory(&ttl("<urn:s> sh:class <urn:c> ."));
    for iri in [
        format!("{SH}{SH}ClassConstraintComponent"),
        format!("{SH}ClassConstraintComponentConstraintComponent"),
        "urn:ClassConstraintComponent".into(),
        format!("{SH}Class"),
    ] {
        let mut bad = report(RESULT).unwrap();
        bad.results[0].component = iri;
        coverage.record(&bad, None);
        assert!(matches!(coverage.finish(), Err(Error::Components(_))));
    }
    coverage.record(&report(RESULT).unwrap(), None);
    coverage.finish().unwrap();
}

#[test]
fn nested_only_owner_cannot_compete_but_explicit_target_blocks_narrowing() {
    let python = ttl(&RESULT.replace("<urn:s>", "[ sh:path <urn:p> ]"));
    let data = ttl("<urn:f> a <urn:A> .");
    let check = |extra: &str| {
        let shapes = ttl(&format!(
            "<urn:A> a <http://www.w3.org/2002/07/owl#Class> ; sh:property [ sh:path <urn:p> ] .
             <urn:parent> sh:node <urn:B> .
             <urn:B> a sh:NodeShape ; sh:property [ sh:path <urn:p> ] . {extra}"
        ));
        normalize(&python, &shapes, &data, Origin::Python)
    };
    assert!(check("").unwrap().results[0].shape.starts_with("<urn:A> "));
    assert!(check("<urn:B> sh:targetNode <urn:f> .").is_err());
}

#[test]
fn named_property_owner_blocks_implicit_narrowing() {
    let python = ttl(&RESULT.replace("<urn:s>", "[ sh:path <urn:p> ]"));
    let data = ttl("<urn:f> a <urn:A> .");
    let shapes = ttl(
        "<urn:A> a <http://www.w3.org/2002/07/owl#Class> ; sh:property [ sh:path <urn:p> ] .
         <urn:parent> sh:property <urn:B> .
         <urn:B> a sh:PropertyShape ; sh:path <urn:q> ; sh:property [ sh:path <urn:p> ] .",
    );
    assert!(
        matches!(normalize(&python, &shapes, &data, Origin::Python), Err(Error::Report(msg)) if msg.contains("2 owners"))
    );
}

#[test]
fn identical_constraints_require_a_unique_implicit_class_target() {
    let owners = "<urn:A>, <urn:B>";
    let shapes = ttl(
        "<urn:A> a <http://www.w3.org/2002/07/owl#Class> ; sh:property [ sh:path <urn:p> ] .
         <urn:B> a <http://www.w3.org/2002/07/owl#Class> ; sh:property [ sh:path <urn:p> ] .",
    );
    let python = ttl(&RESULT.replace("<urn:s>", "[ sh:path <urn:p> ]"));
    let check = |types: &str| {
        let data = ttl(&format!("<urn:f> a {types} ."));
        normalize(&python, &shapes, &data, Origin::Python)
    };
    assert!(
        check("<urn:A>").unwrap().results[0]
            .shape
            .starts_with("<urn:A> ")
    );
    assert!(matches!(check(owners), Err(Error::Report(_))));
    assert!(matches!(check("<urn:C>"), Err(Error::Report(_))));
}

#[test]
fn anonymous_decks_match_across_graphs_without_collapsing() {
    let shapes = ttl("<urn:owner> sh:property _:hot, _:cold .
        _:hot sh:path <urn:p> ; sh:qualifiedValueShape [ sh:class <urn:Hot> ] .
        _:cold sh:path <urn:p> ; sh:qualifiedValueShape [ sh:class <urn:Cold> ] .");
    let candidate = |id| {
        normalize(
            &ttl(&RESULT.replace("<urn:s>", id)),
            &shapes,
            &shapes,
            Origin::Shifty,
        )
        .unwrap()
    };
    let python = ttl(&RESULT.replace(
        "<urn:s>",
        "[ sh:qualifiedValueShape [ sh:class <urn:Hot> ] ; sh:path <urn:p> ]",
    ));
    assert_eq!(
        candidate("_:hot"),
        normalize(&python, &shapes, &shapes, Origin::Python).unwrap()
    );
    assert_ne!(candidate("_:hot"), candidate("_:cold"));
}

#[test]
fn isolate_documents_and_strip_only_rule_links_from_shapes() {
    let mut inputs = Inputs::default();
    inputs
        .add(b"_:id <urn:p> <urn:a> . _:id <http://www.w3.org/ns/shacl#rule> <urn:r> .")
        .unwrap();
    inputs.add(b"_:id <urn:p> <urn:b> .").unwrap();
    let data = load(&inputs.data()).unwrap();
    let shapes = load(&inputs.shapes()).unwrap();
    assert_eq!(data.graph.len(), 3);
    assert_eq!(shapes.graph.len(), 2);
    assert_eq!(
        shapes
            .graph
            .iter()
            .map(|t| t.subject.to_string())
            .collect::<Names>()
            .len(),
        2
    );
    assert!(matches!(
        inputs.add(b"@base <urn:base> ."),
        Err(Error::Base)
    ));
    assert!(inputs.add(b"<relative> <urn:p> <urn:b> .").is_err());
}

#[test]
fn only_local_classes_are_targeted_and_positive_coverage_needs_conformance() {
    let g = ttl(&format!(
        "<{OCO}A> a <http://www.w3.org/2002/07/owl#Class> .
        <urn:foreign> a <http://www.w3.org/2002/07/owl#Class> .
        <{OCO}B> a sh:NodeShape ."
    ));
    let mut coverage = Coverage {
        classes: local_classes(&g, OCO),
        ..Coverage::default()
    };
    let shapes =
        graph(&targets(b"", "urn:oco:check:Class", &coverage.classes, false).unwrap()).unwrap();
    assert_eq!(shapes.triples_for_predicate(SH_TARGET_NODE).count(), 1);
    coverage.inventory(&ttl("<urn:s> sh:class <urn:c> ; sh:minCount 1 ."));
    let instance = ttl(&format!("<urn:x> a <{OCO}A> ."));
    coverage.record(&report(RESULT).unwrap(), Some(&instance));
    assert!(coverage.positive.is_empty());
    assert!(
        matches!(coverage.finish(), Err(Error::Coverage(missing)) if missing == coverage.classes)
    );
    assert_eq!(
        coverage
            .inventory
            .difference(&coverage.failures)
            .collect::<Vec<_>>(),
        ["MinCount"]
    );
    coverage.record(
        &report("[] a sh:ValidationReport ; sh:conforms true .").unwrap(),
        Some(&instance),
    );
    assert_eq!(coverage.positive, Names::from([format!("<{OCO}A>")]));
    assert!(matches!(coverage.finish(), Err(Error::Components(_))));
    coverage.record(
        &report(&RESULT.replace("ClassConstraintComponent", "MinCountConstraintComponent"))
            .unwrap(),
        None,
    );
    coverage.finish().unwrap();
}

/// The graphs of a module's passes, and what its own fixtures have to show.
#[test]
fn a_module_is_qualified_beside_core_on_its_own_classes_and_new_components() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let sources = super::super::verify(&root).unwrap().sources;
    let checks = std::fs::read(root.join("checks/classes.ttl")).unwrap();
    let repo = tree();
    let path = repo.root.join(SYNTHETIC.source);
    let source = std::fs::read_to_string(&path).unwrap();
    let subjects = |more: &str| {
        std::fs::write(&path, format!("{source}{more}")).unwrap();
        let built = extension::load(&repo.root, brick(), BOTH).unwrap();
        [0, 1].map(|i| subject(&sources, &checks, &built, &built[i]).unwrap())
    };
    let declares = |graph: &[u8], name: &str| {
        let line = format!("\n<{OCO}{name}> {RDF_TYPE} {OWL_CLASS} .\n");
        String::from_utf8_lossy(graph).contains(&line)
    };
    let names = |subject: &Subject| subject.coverage.inventory.clone();

    let [core, synthetic] = subjects("");
    for (subject, own) in [(&core, false), (&synthetic, true)] {
        for graph in [&subject.shapes, &subject.data.data()] {
            assert!(declares(graph, "SoftwareSignal"));
            assert_eq!(declares(graph, "Sample_Event"), own);
        }
    }
    let all = names(&core);
    assert!(all.contains("SPARQL") && !all.contains("Disjoint"));
    let classes = ["Sample_Event", "Sample_Event_Count", "Sample_Phase"];
    assert!(
        core.coverage
            .classes
            .contains(&format!("<{OCO}SoftwareSignal>"))
    );
    assert_eq!(
        synthetic.coverage.classes,
        classes.map(|name| format!("<{OCO}{name}>")).into()
    );
    assert_eq!(names(&synthetic), Names::new());

    // Nothing has compared the validators on a component that is new here.
    let [core, synthetic] = subjects("oco:samplePhaseShape sh:disjoint brick:hasPart .");
    assert_eq!(names(&core), all);
    assert_eq!(names(&synthetic), Names::from(["Disjoint".into()]));
}

#[test]
fn two_typed_reasons_can_share_one_node_result() {
    let data = load(b"<urn:x> <urn:p> <urn:y> .\n").unwrap();
    let mut shapes = Inputs::default();
    shapes
        .add(
            format!(
                "@prefix sh: <{SH}> .
         <urn:S> a sh:NodeShape ; sh:targetNode <urn:x> ;
             sh:property [ sh:path <urn:p> ; sh:node <urn:N> ] .
         <urn:N> a sh:NodeShape ;
             sh:property [ sh:path <urn:a> ; sh:minCount 1 ],
                         [ sh:path <urn:b> ; sh:minCount 1 ] ."
            )
            .as_bytes(),
        )
        .unwrap();
    let report = shifty(&data, &load(&shapes.shapes()).unwrap()).unwrap();
    assert_eq!(report.results.len(), 1);
    assert_eq!(
        report.results[0].component,
        format!("{SH}NodeConstraintComponent")
    );
}

#[test]
fn shifty_rejects_nan_and_boolean_at_max_inclusive() {
    let mut shapes = Inputs::default();
    shapes.add(format!("@prefix sh: <{SH}> .
        <urn:limit> a sh:PropertyShape ; sh:targetNode <urn:x> ; sh:path <urn:p> ; sh:maxInclusive 360 .").as_bytes()).unwrap();
    let shapes = load(&shapes.shapes()).unwrap();
    for (lexical, datatype) in [("NaN", "double"), ("true", "boolean")] {
        let value = format!("\"{lexical}\"^^<http://www.w3.org/2001/XMLSchema#{datatype}>");
        let data = load(format!("<urn:x> <urn:p> {value} .\n").as_bytes()).unwrap();
        let report = shifty(&data, &shapes).unwrap();
        assert!(!report.conforms);
        assert_eq!(report.results.len(), 1);
        assert_eq!(
            report.results[0].component,
            format!("{SH}MaxInclusiveConstraintComponent")
        );
        assert_eq!(report.results[0].value.as_ref(), Some(&value));
    }
}

#[test]
fn shifty_reports_anonymous_property_and_rejects_parse_diagnostics() {
    let data = load(b"").unwrap();
    let run = |body: &str| {
        let mut inputs = Inputs::default();
        inputs
            .add(
                format!(
                    "@prefix sh: <{SH}> . <urn:S> a sh:NodeShape ; sh:targetNode <urn:x> ; {body} ."
                )
                .as_bytes(),
            )
            .unwrap();
        shifty(&data, &load(&inputs.shapes()).unwrap())
    };
    let r = run("sh:property [ sh:path <urn:p> ; sh:minCount 1 ]").unwrap();
    assert!(!r.conforms);
    assert!(r.results[0].shape.starts_with("<urn:S> "));
    assert!(
        matches!(run("sh:sparql [ sh:select \"SELECT $this WHERE { $this missing:p ?value }\" ]"),Err(Error::Shifty(msg)) if msg.contains("invalid SPARQL query"))
    );
}
