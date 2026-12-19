use approxim::assert_abs_diff_eq;
use stem_material::prelude::*;

#[test]
fn doubling_frequency_doubles_hysteresis_and_quadruples_eddy_current_loss() {
    let peak = MagneticFluxDensity::new::<tesla>(1.5);
    let frequency = Frequency::new::<hertz>(100.0);
    let power = SpecificPower::new::<watt_per_kilogram>;

    // At 50 Hz both terms have the same weight, hiding a coefficient swap.
    for (kh, kec, expected) in [(1.0, 0.0, 2.0), (0.0, 1.0, 4.0)] {
        let model = JordanModel {
            hysteresis_coefficient: power(kh),
            eddy_current_coefficient: power(kec),
        };
        assert_eq!(model.losses(peak, frequency), power(expected));
    }
}

#[test]
fn material_evaluates_m270_losses_away_from_the_reference_frequency() {
    let model = JordanModel::new(
        SpecificPower::new::<watt_per_kilogram>(2.109),
        SpecificPower::new::<watt_per_kilogram>(0.5977),
    );
    let mut steel = Material::default();
    steel.set_iron_losses(VarQuantity::new(model).unwrap());
    let peak = MagneticFluxDensity::new::<tesla>(1.5);
    let frequency = Frequency::new::<hertz>(100.0);
    let loss = steel.iron_losses().eval(&[peak.into(), frequency.into()]);
    // 4.218 W/kg of hysteresis loss plus 2.3908 W/kg of eddy current loss.
    assert_abs_diff_eq!(loss.get::<watt_per_kilogram>(), 6.6088, epsilon = 1e-14);
}

#[test]
fn fitted_model_predicts_losses_at_an_unseen_operating_point() {
    // Synthetic characteristics for kh = 2 W/kg and kec = 0.5 W/kg.
    let characteristic = |hz, loss| {
        IronLossCharacteristic::new(
            Frequency::new::<hertz>(hz),
            vec![FluxDensityLossPair::new(
                MagneticFluxDensity::new::<tesla>(1.5),
                SpecificPower::new::<watt_per_kilogram>(loss),
            )],
        )
    };
    let data = IronLossData(vec![
        characteristic(50.0, 2.5),
        characteristic(100.0, 6.0),
        characteristic(200.0, 16.0),
    ]);
    let model = JordanModel::try_from(data).unwrap();
    let loss = model.losses(
        MagneticFluxDensity::new::<tesla>(0.75),
        Frequency::new::<hertz>(150.0),
    );
    // At 150 Hz the loss at 1.5 T is 10.5 W/kg. Halving B quarters it.
    // Allow for the numerical fit (cost spread tolerance of 1e-4).
    assert_abs_diff_eq!(loss.get::<watt_per_kilogram>(), 2.625, epsilon = 0.01);
}
