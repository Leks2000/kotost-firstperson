include!("../sdk/src/lib.rs");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creative_flight_keeps_both_model_arms() {
        let mut b = FirstPersonBody::default();
        assert!(pose_body(&mut b, Pose::Standing, 0.0, 0.0, true));
        assert!(b.show && b.hidden.contains(HumanoidPart::Head));
        assert!(b.hidden.contains(HumanoidPart::Hat));
        assert!(b.layer_hidden(FirstPersonBodyLayer::Helmet));
        assert!(!b.hidden.contains(HumanoidPart::LeftArm));
        assert!(!b.hidden.contains(HumanoidPart::RightArm));
        assert!(!b.layer_hidden(FirstPersonBodyLayer::HeldItems));
        assert_eq!(b.offset, [0.0, 0.0, -0.25]);
    }

    #[test]
    fn takeoff_and_landing_switch_on_the_same_frame() {
        for pose in [Pose::Standing, Pose::FallFlying, Pose::FallFlying, Pose::Standing] {
            for pitch in [-90.0, 0.0, 90.0] {
                let mut b = FirstPersonBody::default();
                let replace = pose_body(&mut b, pose, 145.0, pitch, true);
                assert_eq!(b.show, pose == Pose::Standing);
                assert_eq!(replace, b.show);
                if !replace {
                    assert_eq!(b, FirstPersonBody::default());
                }
            }
        }
    }

    #[test]
    fn using_items_keeps_legs_and_avoids_duplicate_items() {
        let mut b = FirstPersonBody::default();
        assert!(!pose_body(&mut b, Pose::Crouching, 90.0, 90.0, false));
        assert!(b.show && b.layer_hidden(FirstPersonBodyLayer::HeldItems));
        assert!(b.hidden.contains(HumanoidPart::LeftSleeve));
        assert!(b.hidden.contains(HumanoidPart::RightArm));
        assert!(!b.hidden.contains(HumanoidPart::LeftLeg));
        assert!((b.offset[0] - 0.45).abs() < 1e-5);
        assert!(b.offset[2].abs() < 1e-5);
    }

    #[test]
    fn other_prone_poses_leave_the_game_in_control() {
        for pose in [Pose::Swimming, Pose::SpinAttack, Pose::Sleeping, Pose::Dying] {
            let mut b = FirstPersonBody::default();
            assert!(!pose_body(&mut b, pose, 0.0, 0.0, true));
            assert!(!b.show);
        }
    }
}
