use std::path::Path;

use clap::{Args, Subcommand};

use rbxcloud::rbx::{
    error::Error,
    v1::{
        assets::{
            AssetContent, AssetCreation, AssetCreationContext, AssetCreator, AssetGroupCreator,
            AssetMetadataUpdate, AssetPreview, AssetPrivacy, AssetSocialLink, AssetSocialLinkType,
            AssetType, AssetUserCreator, AssetVersionState, ChildAssetsMode,
        },
        ArchiveAsset, CreateAsset, GetAsset, GetAssetOperation, UpdateAsset,
    },
};
use rbxcloud::rbx::{
    types::RobloxUserId,
    v1::assets::{AssetPermissionAction, PermissionSubject},
};

use super::to_json;

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum CreatorType {
    User,
    Group,
}

#[derive(Debug, Args)]
pub struct AssetCommon {
    /// Pretty-print the JSON response
    #[clap(short, long, value_parser, default_value_t = false)]
    pretty: bool,

    /// Roblox Open Cloud API Key
    #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
    api_key: String,
}

/// Who to grant asset permissions to.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum PermissionSubjectType {
    User,
    Group,
    Universe,
}

#[derive(Debug, Subcommand)]
pub enum AssetsCommands {
    /// Create an asset
    Create {
        /// Asset type. Inferred from the file extension when omitted, except
        /// for .rbxm/.rbxmx (animation or model) which must be given
        #[clap(short = 't', long, value_enum)]
        asset_type: Option<AssetType>,

        /// Display name
        #[clap(short = 'n', long, value_parser)]
        display_name: String,

        /// Description
        #[clap(short, long, value_parser)]
        description: String,

        /// Expected Robux price
        #[clap(short, long, value_parser)]
        expected_price: Option<u64>,

        /// Creator ID
        #[clap(short = 'i', long, value_parser)]
        creator_id: u64,

        /// Creator type
        #[clap(short, long, value_enum)]
        creator_type: CreatorType,

        /// File (full or relative path)
        #[clap(short, long, value_parser)]
        filepath: String,

        /// Privacy for the new asset (for types that allow overriding it).
        /// Images used as another asset's icon must be open-use
        #[clap(long, value_enum)]
        privacy: Option<AssetPrivacy>,

        /// Pretty-print the JSON response
        #[clap(short, long, value_parser, default_value_t = false)]
        pretty: bool,

        /// Roblox Open Cloud API Key
        #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
        api_key: String,
    },

    /// Update an asset's content (Models, Animations, Places), its metadata,
    /// or both
    Update {
        /// Asset type of the new file. Inferred from the file extension when
        /// omitted, except for .rbxm/.rbxmx (animation or model)
        #[clap(short = 't', long, value_enum)]
        asset_type: Option<AssetType>,

        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// New content file (full or relative path), creating a new version
        #[clap(short, long, value_parser)]
        filepath: Option<String>,

        /// New display name
        #[clap(short = 'n', long, value_parser)]
        display_name: Option<String>,

        /// New description (up to 1000 characters)
        #[clap(short, long, value_parser)]
        description: Option<String>,

        /// Icon image asset ID (must be a square, open-use image)
        #[clap(long, value_parser)]
        icon: Option<u64>,

        /// Preview asset, as ID or ID=ALT_TEXT (repeat for several; replaces
        /// all existing previews)
        #[clap(long = "preview", value_parser = parse_preview, conflicts_with = "clear_previews")]
        previews: Vec<AssetPreview>,

        /// Remove all previews
        #[clap(long, value_parser, default_value_t = false)]
        clear_previews: bool,

        /// Set a social link, as TYPE=URI (repeatable). Types: facebook,
        /// twitter, youtube, twitch, discord, github, roblox, guilded,
        /// dev-forum, try-asset
        #[clap(long = "social-link", value_parser = parse_social_link)]
        social_links: Vec<(AssetSocialLinkType, AssetSocialLink)>,

        /// Remove a social link by type (repeatable)
        #[clap(long = "remove-social-link", value_enum)]
        remove_social_links: Vec<AssetSocialLinkType>,

        /// Publish the version created by a content update (Places)
        #[clap(long, value_parser, default_value_t = false, requires = "filepath")]
        publish: bool,

        /// Pretty-print the JSON response
        #[clap(short, long, value_parser, default_value_t = false)]
        pretty: bool,

        /// Roblox Open Cloud API Key
        #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
        api_key: String,
    },

    /// Get asset operation information
    GetOperation {
        /// Operation ID
        #[clap(short = 'i', long, value_parser)]
        operation_id: String,

        /// Pretty-print the JSON response
        #[clap(short, long, value_parser, default_value_t = false)]
        pretty: bool,

        /// Roblox Open Cloud API Key
        #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
        api_key: String,
    },

    /// Get asset information
    Get {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        #[clap(short = 'm', long, value_parser)]
        read_mask: Option<String>,

        /// Pretty-print the JSON response
        #[clap(short, long, value_parser, default_value_t = false)]
        pretty: bool,

        /// Roblox Open Cloud API Key
        #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
        api_key: String,
    },

    /// Archive an asset
    Archive {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// Pretty-print the JSON response
        #[clap(short, long, value_parser, default_value_t = false)]
        pretty: bool,

        /// Roblox Open Cloud API Key
        #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
        api_key: String,
    },

    /// Restore an archived asset
    Restore {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// Pretty-print the JSON response
        #[clap(short, long, value_parser, default_value_t = false)]
        pretty: bool,

        /// Roblox Open Cloud API Key
        #[clap(short, long, value_parser, env = "RBXCLOUD_API_KEY")]
        api_key: String,
    },
    /// List an asset's versions, newest first
    Versions {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// Max items returned per page
        #[clap(short, long, value_parser)]
        max_page_size: Option<u32>,

        /// Next page token
        #[clap(short, long, value_parser)]
        next_page_token: Option<String>,

        #[clap(flatten)]
        common: AssetCommon,
    },

    /// Get a specific version of an asset
    GetVersion {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// Version number
        #[clap(short = 'V', long, value_parser)]
        version: u64,

        #[clap(flatten)]
        common: AssetCommon,
    },

    /// Roll an asset back to a previous version
    Rollback {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// Version number to restore
        #[clap(short = 'V', long, value_parser)]
        version: u64,

        #[clap(flatten)]
        common: AssetCommon,
    },

    /// Change the state of an asset version, e.g. publish a draft
    SetVersionState {
        /// Asset ID
        #[clap(short = 'i', long, value_parser)]
        asset_id: u64,

        /// Version number
        #[clap(short = 'V', long, value_parser)]
        version: u64,

        /// State to move the version to
        #[clap(short, long, value_enum)]
        state: AssetVersionState,

        /// How to apply the change to a composite asset's child assets
        #[clap(short, long, value_enum)]
        children: Option<ChildAssetsMode>,

        #[clap(flatten)]
        common: AssetCommon,
    },

    /// Grant a user, group, or experience permission to use or edit assets
    GrantPermission {
        /// Asset IDs (repeat or comma-separate)
        #[clap(
            short = 'i',
            long,
            value_parser,
            value_delimiter = ',',
            required = true
        )]
        asset_ids: Vec<u64>,

        /// Type of subject receiving access
        #[clap(short = 't', long, value_enum)]
        subject_type: PermissionSubjectType,

        /// ID of the user, group, or universe receiving access
        #[clap(short = 's', long, value_parser)]
        subject_id: u64,

        /// Permission to grant
        #[clap(short = 'g', long, value_enum, default_value = "use")]
        action: AssetPermissionAction,

        /// Also grant access to the assets' dependencies
        #[clap(short = 'd', long, value_parser, default_value_t = false)]
        dependencies: bool,

        #[clap(flatten)]
        common: AssetCommon,
    },

    /// Show a user's asset upload quotas
    Quotas {
        /// User ID
        #[clap(short = 'U', long, value_parser)]
        user_id: u64,

        /// Filter, e.g. "quotaType == RATE_LIMIT_UPLOAD && assetType == Audio"
        #[clap(short, long, value_parser)]
        filter: Option<String>,

        #[clap(flatten)]
        common: AssetCommon,
    },
}

#[derive(Debug, Args)]
pub struct Assets {
    #[clap(subcommand)]
    command: AssetsCommands,
}

fn create_context_from_creator_type(
    creator_type: CreatorType,
    creator_id: u64,
    expected_price: Option<u64>,
) -> AssetCreationContext {
    let expected_price = expected_price.unwrap_or(0);
    match creator_type {
        CreatorType::User => AssetCreationContext {
            expected_price: Some(expected_price),
            asset_privacy: None,
            creator: AssetCreator::User(AssetUserCreator {
                user_id: creator_id.to_string(),
            }),
        },
        CreatorType::Group => AssetCreationContext {
            expected_price: Some(expected_price),
            asset_privacy: None,
            creator: AssetCreator::Group(AssetGroupCreator {
                group_id: creator_id.to_string(),
            }),
        },
    }
}

/// `123` or `assets/123` -> `assets/123`.
fn asset_path(id: &str) -> Result<String, String> {
    let id = id.trim();
    let id = id.strip_prefix("assets/").unwrap_or(id);
    id.parse::<u64>()
        .map(|id| format!("assets/{id}"))
        .map_err(|_| format!("'{id}' is not an asset ID"))
}

fn parse_preview(s: &str) -> Result<AssetPreview, String> {
    let (id, alt_text) = match s.split_once('=') {
        Some((id, alt)) => (id, Some(alt.to_string())),
        None => (s, None),
    };
    Ok(AssetPreview {
        asset: asset_path(id)?,
        alt_text,
    })
}

fn parse_social_link(s: &str) -> Result<(AssetSocialLinkType, AssetSocialLink), String> {
    use clap::ValueEnum;
    let (kind, uri) = s
        .split_once('=')
        .ok_or_else(|| format!("expected TYPE=URI, got '{s}'"))?;
    let kind = AssetSocialLinkType::from_str(kind.trim(), true)?;
    Ok((
        kind,
        AssetSocialLink {
            title: None,
            uri: uri.trim().to_string(),
        },
    ))
}

fn infer_asset_type_from_filepath(filepath: &String) -> Result<AssetType, Error> {
    let path = Path::new(filepath);
    match path.extension() {
        Some(ext) => {
            let ext = ext
                .to_str()
                .ok_or_else(|| Error::InferAssetTypeError(filepath.into()))?;
            AssetType::try_from_extension(ext)
        }
        None => Err(Error::InferAssetTypeError(filepath.into())),
    }
}

impl Assets {
    pub async fn run(self) -> anyhow::Result<Option<String>> {
        match self.command {
            AssetsCommands::Create {
                asset_type,
                display_name,
                description,
                expected_price,
                creator_id,
                creator_type,
                filepath,
                privacy,
                pretty,
                api_key,
            } => {
                let rbx_cloud = super::v1_client(&api_key)?;
                let assets = rbx_cloud.assets();
                let mut creation_context =
                    create_context_from_creator_type(creator_type, creator_id, expected_price);
                creation_context.asset_privacy = privacy;
                let asset_type = match asset_type {
                    Some(t) => Ok(t),
                    None => infer_asset_type_from_filepath(&filepath),
                }?;
                let res = assets
                    .create(&CreateAsset {
                        asset: AssetCreation {
                            asset_type,
                            display_name,
                            description,
                            creation_context,
                        },
                        filepath: filepath.clone(),
                    })
                    .await;
                match res {
                    Ok(data) => {
                        let r = if pretty {
                            serde_json::to_string_pretty(&data)?
                        } else {
                            serde_json::to_string(&data)?
                        };
                        Ok(Some(r))
                    }
                    Err(err) => Err(anyhow::anyhow!(err)),
                }
            }

            AssetsCommands::Update {
                asset_type,
                asset_id,
                filepath,
                display_name,
                description,
                icon,
                previews,
                clear_previews,
                social_links,
                remove_social_links,
                publish,
                pretty,
                api_key,
            } => {
                let content = match filepath {
                    Some(filepath) => Some(AssetContent {
                        asset_type: match asset_type {
                            Some(t) => t,
                            None => infer_asset_type_from_filepath(&filepath)?,
                        },
                        filepath,
                    }),
                    None => None,
                };
                let previews = if clear_previews {
                    Some(vec![])
                } else if previews.is_empty() {
                    None
                } else {
                    Some(previews)
                };
                let social_links = social_links
                    .into_iter()
                    .map(|(kind, link)| (kind, Some(link)))
                    .chain(remove_social_links.into_iter().map(|kind| (kind, None)))
                    .collect();
                let metadata = AssetMetadataUpdate {
                    display_name,
                    description,
                    icon: icon.map(|id| format!("assets/{id}")),
                    previews,
                    social_links,
                    published: publish.then_some(true),
                };
                let rbx_cloud = super::v1_client(&api_key)?;
                let res = rbx_cloud
                    .assets()
                    .update(&UpdateAsset {
                        asset_id,
                        content,
                        metadata,
                    })
                    .await?;
                to_json(&res, pretty)
            }

            AssetsCommands::GetOperation {
                operation_id,
                pretty,
                api_key,
            } => {
                let rbx_cloud = super::v1_client(&api_key)?;
                let assets = rbx_cloud.assets();
                let res = assets
                    .get_operation(&GetAssetOperation { operation_id })
                    .await;
                match res {
                    Ok(data) => {
                        let r = if pretty {
                            serde_json::to_string_pretty(&data)?
                        } else {
                            serde_json::to_string(&data)?
                        };
                        Ok(Some(r))
                    }
                    Err(err) => Err(anyhow::anyhow!(err)),
                }
            }

            AssetsCommands::Get {
                asset_id,
                read_mask,
                pretty,
                api_key,
            } => {
                let rbx_cloud = super::v1_client(&api_key)?;
                let assets = rbx_cloud.assets();
                let res = assets
                    .get(&GetAsset {
                        asset_id,
                        read_mask,
                    })
                    .await;
                match res {
                    Ok(data) => {
                        let r = if pretty {
                            serde_json::to_string_pretty(&data)?
                        } else {
                            serde_json::to_string(&data)?
                        };
                        Ok(Some(r))
                    }
                    Err(err) => Err(anyhow::anyhow!(err)),
                }
            }

            AssetsCommands::Archive {
                asset_id,
                pretty,
                api_key,
            } => {
                let rbx_cloud = super::v1_client(&api_key)?;
                let assets = rbx_cloud.assets();
                let res = assets.archive(&ArchiveAsset { asset_id }).await;
                match res {
                    Ok(data) => {
                        let r = if pretty {
                            serde_json::to_string_pretty(&data)?
                        } else {
                            serde_json::to_string(&data)?
                        };
                        Ok(Some(r))
                    }
                    Err(err) => Err(anyhow::anyhow!(err)),
                }
            }

            AssetsCommands::Restore {
                asset_id,
                pretty,
                api_key,
            } => {
                let rbx_cloud = super::v1_client(&api_key)?;
                let assets = rbx_cloud.assets();
                let res = assets.restore(&ArchiveAsset { asset_id }).await;
                match res {
                    Ok(data) => {
                        let r = if pretty {
                            serde_json::to_string_pretty(&data)?
                        } else {
                            serde_json::to_string(&data)?
                        };
                        Ok(Some(r))
                    }
                    Err(err) => Err(anyhow::anyhow!(err)),
                }
            }
            AssetsCommands::Versions {
                asset_id,
                max_page_size,
                next_page_token,
                common,
            } => {
                let rbx_cloud = super::v1_client(&common.api_key)?;
                let res = rbx_cloud
                    .assets()
                    .list_versions(asset_id, max_page_size, next_page_token)
                    .await?;
                to_json(&res, common.pretty)
            }

            AssetsCommands::GetVersion {
                asset_id,
                version,
                common,
            } => {
                let rbx_cloud = super::v1_client(&common.api_key)?;
                let res = rbx_cloud.assets().get_version(asset_id, version).await?;
                to_json(&res, common.pretty)
            }

            AssetsCommands::Rollback {
                asset_id,
                version,
                common,
            } => {
                let rbx_cloud = super::v1_client(&common.api_key)?;
                let res = rbx_cloud.assets().rollback(asset_id, version).await?;
                to_json(&res, common.pretty)
            }

            AssetsCommands::SetVersionState {
                asset_id,
                version,
                state,
                children,
                common,
            } => {
                let rbx_cloud = super::v1_client(&common.api_key)?;
                let res = rbx_cloud
                    .assets()
                    .change_version_state(asset_id, version, state, children)
                    .await?;
                to_json(&res, common.pretty)
            }

            AssetsCommands::GrantPermission {
                asset_ids,
                subject_type,
                subject_id,
                action,
                dependencies,
                common,
            } => {
                let subject = match subject_type {
                    PermissionSubjectType::User => PermissionSubject::User(subject_id),
                    PermissionSubjectType::Group => PermissionSubject::Group(subject_id),
                    PermissionSubjectType::Universe => PermissionSubject::Universe(subject_id),
                };
                let rbx_cloud = super::v1_client(&common.api_key)?;
                let res = rbx_cloud
                    .assets()
                    .grant_permissions(subject, action, &asset_ids, dependencies)
                    .await?;
                to_json(&res, common.pretty)
            }

            AssetsCommands::Quotas {
                user_id,
                filter,
                common,
            } => {
                let client = super::v2_client(&common.api_key)?;
                let res = client
                    .user()
                    .list_asset_quotas(RobloxUserId(user_id), filter, None, None)
                    .await?;
                to_json(&res, common.pretty)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_previews() {
        assert_eq!(
            parse_preview("123=Front view").unwrap(),
            AssetPreview {
                asset: "assets/123".into(),
                alt_text: Some("Front view".into()),
            }
        );
        assert_eq!(parse_preview("assets/9").unwrap().asset, "assets/9");
        assert!(parse_preview("abc").is_err());
    }

    #[test]
    fn parses_social_links() {
        let (kind, link) = parse_social_link("dev-forum=https://devforum.roblox.com/t/1").unwrap();
        assert_eq!(kind, AssetSocialLinkType::DevForum);
        assert_eq!(link.uri, "https://devforum.roblox.com/t/1");
        assert!(parse_social_link("github").is_err());
        assert!(parse_social_link("myspace=https://x").is_err());
    }
}
