use super::*;

fn thermostat(modes: Value) -> ControlGroup {
    let property = |piid| json!({"did":"fixture","siid":2,"piid":piid});
    serde_json::from_value(json!({"AirConditioner":{
        "power":property(1), "mode":property(2), "temperature":property(3),
        "setpoint":property(4), "modes":modes,
        "limits":{"min":16.0,"max":30.0,"step":1.0,"integer":true}
    }}))
    .unwrap()
}

#[test]
fn thermostat_values_follow_available_modes_and_observed_power() {
    for (modes, expected) in [
        (json!({"heat":5}), json!([0, 1])),
        (json!({"cool":9}), json!([0, 2])),
        (json!({"auto":7}), json!([0, 3])),
        (json!({"heat":5,"cool":9,"auto":7}), json!([0, 1, 2, 3])),
    ] {
        let group = thermostat(modes);
        let off = json!(false);
        let chars = characteristics(&group, 0, |key| (key.piid == 1).then_some(&off));
        let mode = chars
            .iter()
            .find(|item| item.iid == HVAC_MODE_IID)
            .unwrap()
            .json();
        assert_eq!(mode["valid-values"], expected);
        assert_eq!(mode["minValue"], 0);
        assert_eq!(mode["maxValue"], 3);
        assert_eq!(mode["minStep"], 1);
        assert_eq!(mode["value"], 0);
        let current = chars.iter().find(|item| item.ty == "F").unwrap().json();
        assert_eq!(current["minValue"], 0);
        assert_eq!(current["maxValue"], 2);
        assert_eq!(current["minStep"], 1);
        let units = chars
            .iter()
            .find(|item| item.iid == HVAC_UNITS_IID)
            .unwrap()
            .json();
        assert_eq!(units["minValue"], 0);
        assert_eq!(units["maxValue"], 1);
        assert_eq!(units["minStep"], 1);
        let unavailable = characteristics(&group, 0, |_| None);
        assert!(
            unavailable
                .iter()
                .find(|item| item.iid == HVAC_MODE_IID)
                .unwrap()
                .value
                .is_none()
        );
    }
}

#[test]
fn thermostat_keeps_dry_mode_when_home_echoes_cool_and_changes_temperature() {
    let group = thermostat(json!({"heat":5,"cool":9,"dry":6,"fan":8}));
    let observed = [json!(true), json!(6), json!(24), json!(23)];
    let lookup = |key: &Property| observed.get(usize::from(key.piid) - 1);
    let mode = json!(2);
    let target = json!(25.6);
    let plan = climate_plan(
        &group,
        &[(HVAC_MODE_IID, &mode), (HVAC_TEMP_IID, &target)],
        lookup,
    )
    .unwrap();
    assert_eq!(plan.commands.len(), 1);
    assert_eq!(
        (plan.commands[0].0.piid, &plan.commands[0].1),
        (4, &json!(26))
    );
    assert_eq!(
        plan.responses,
        [(HVAC_MODE_IID, 0, json!(2)), (HVAC_TEMP_IID, 1, json!(26))]
    );
    assert!(climate_plan(&group, &[(HVAC_TEMP_IID, &json!(30.1))], lookup).is_none());
}

#[test]
fn homekit_range_endpoints_are_on_native_steps() {
    let limits: Setpoint =
        serde_json::from_value(json!({"min":5.0,"max":45.0,"step":2.0,"integer":true})).unwrap();
    let clipped = target_range(limits).unwrap();
    assert_eq!((clipped.min, clipped.max), (11.0, 37.0));
    assert_eq!(clipped.encode(&json!(36)), Some(json!(37)));
    assert_eq!(
        target_observation(limits, clipped, &json!(45)),
        Some(json!(37.0))
    );

    let native =
        serde_json::from_value(json!({"role":"ColorTemperature","min":2050,"max":6450,"step":200}))
            .unwrap();
    let clipped = HapLightLevel::new(native).unwrap();
    assert_eq!(clipped.range(), (155, 377));
    assert_eq!(clipped.observe(&json!(2250)), Some(json!(377)));
    assert_eq!(clipped.encode(&json!(377)), Some(json!(2650)));
}

#[test]
fn curtain_reports_movement_and_preserves_the_explicit_target() {
    let property = |piid| Property {
        did: "fixture".into(),
        siid: 2,
        piid,
    };
    let group = ControlGroup::Curtain {
        position: property(1),
        target: property(2),
        movement: property(3),
        movement_codes: [11, 13, 17],
    };
    for (observed, expected) in [(11, 0), (13, 1), (17, 2)] {
        let values = [json!(42), json!(75), json!(observed)];
        let chars = characteristics(&group, 0, |key| values.get(usize::from(key.piid) - 1));
        assert_eq!(chars[0].value, Some(json!(42)));
        assert_eq!(chars[1].value, Some(json!(75)));
        assert_eq!(chars[2].value, Some(json!(expected)));
        assert!(chars[0].control.is_none() && chars[2].control.is_none());
        let encoding = &chars[1].control.as_ref().unwrap().1;
        for position in [0, 25, 100] {
            assert_eq!(encoding.encode(&json!(position)), Some(json!(position)));
        }
        assert!(encoding.encode(&json!(101)).is_none());
    }
}
