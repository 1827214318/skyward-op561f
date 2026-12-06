//! Static OTA choices for OPPO Reno10 Pro (PHV110).
//! Only add full-package URLs supplied and verified for this model.

/// A version displayed in the browser and its exact ZIP download URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtaPackage {
    pub version: &'static str,
    pub url: &'static str,
}

/// Packages from one ColorOS generation for a single model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenerationGroup {
    pub generation: &'static str,
    pub packages: &'static [OtaPackage],
}

/// All represented ColorOS generations for one model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelGroup {
    pub model: &'static str,
    pub generations: &'static [GenerationGroup],
}

/// PHV110 full packages, grouped by ColorOS release and newest build first.
/// The exact official CDN URLs are resolved from the supplied FusionUpdater
/// shares. Source mapping and HTTP verification are in docs/PHV110-OTA.md.
pub static GROUPS: &[ModelGroup] = &[ModelGroup {
    model: "PHV110",
    generations: &[GenerationGroup {
        generation: "15.0.0",
        packages: &[
            OtaPackage {
                version: "15.0.0.2001(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-812e29b7f7b4ee49eb44e2c4a691219d/component-ota/26/09/20/5033064f2ecf4813af486427bb21fd9a.zip",
            },
            OtaPackage {
                version: "15.0.0.1800(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-4f8e839b1830bb00e4578bacb1d83323/component-ota/26/04/16/36ef3a2047bf45d69dddba3f735394b5.zip",
            },
            OtaPackage {
                version: "15.0.0.1600(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-f1372e366f16311b349587f776a8233c/component-ota/26/01/22/58727e6e7a754536966d79ff9097aaaf.zip",
            },
            OtaPackage {
                version: "15.0.0.1351(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-e5359d986dbf4ef7a4c2eb7d1f6b05d2/component-ota/25/10/30/a4683862a15c484fa57e5246b21a6914.zip",
            },
            OtaPackage {
                version: "15.0.0.1201(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-7f990824a75659b4c1714fbac127785e/component-ota/25/08/18/d5cddf7cceaf4eb49c28ffee7b6b92d7.zip",
            },
            OtaPackage {
                version: "15.0.0.910(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-cee87fee9b5f2fdf2f99bde9777d3486/component-ota/25/05/20/71b6ccddd704466e8e8cb120365a244a.zip",
            },
            OtaPackage {
                version: "15.0.0.700(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-fc91a2f8a75bd3bb2c97dd1a2cee4a5b/component-ota/25/04/03/7fa8abd5fad048878b07c8906ef7f243.zip",
            },
            OtaPackage {
                version: "15.0.0.601(CN01)",
                url: "https://gauss-componentotacostmanual-cn.allawnfs.com/remove-de695f4b4797b3d666bf0d15ab127660/component-ota/25/02/26/ebbdb442df9c4137be9d5d39ed2d5b3d.zip",
            },
        ],
    }],
}];

#[cfg(test)]
mod tests {
    use super::GROUPS;
    use std::collections::BTreeSet;

    #[test]
    fn catalogue_contains_only_phv110_coloros_15_full_packages() {
        assert_eq!(GROUPS.iter().map(|group| group.model).collect::<Vec<_>>(), ["PHV110"]);
        assert_eq!(GROUPS[0].generations.len(), 1);
        let group = &GROUPS[0].generations[0];
        assert_eq!(group.generation, "15.0.0");
        let builds: Vec<u32> = group.packages.iter().map(|package| {
            package.version.strip_prefix("15.0.0.").unwrap()
                .strip_suffix("(CN01)").unwrap().parse().unwrap()
        }).collect();
        assert!(builds.windows(2).all(|pair| pair[0] > pair[1]), "newest build must appear first");
    }

    #[test]
    fn any_supplied_packages_have_distinct_https_zip_urls() {
        let mut all_urls = BTreeSet::new();
        for model in GROUPS {
            let mut generations = BTreeSet::new();
            for group in model.generations {
                assert!(!group.generation.trim().is_empty() && generations.insert(group.generation));
                assert!(!group.packages.is_empty(), "{} {} has no packages", model.model, group.generation);
                for package in group.packages {
                    assert!(!package.version.trim().is_empty(), "missing version for {}", package.url);
                    let address = package.url.strip_prefix("https://").expect("OTA URLs must use HTTPS");
                    let (host, path) = address.split_once('/').expect("OTA URLs must have a host and path");
                    let file = path.split(['?', '#']).next().unwrap_or_default();
                    assert_eq!(host, "gauss-componentotacostmanual-cn.allawnfs.com", "use the official full-package CDN: {}", package.url);
                    assert!(path.starts_with("remove-") && path.contains("/component-ota/"));
                    assert!(file.ends_with(".zip"), "invalid ZIP URL: {}", package.url);
                    assert!(!package.url.chars().any(char::is_whitespace), "whitespace in URL: {}", package.url);
                    assert!(all_urls.insert(package.url), "duplicate OTA URL: {}", package.url);
                }
            }
        }
    }
}
