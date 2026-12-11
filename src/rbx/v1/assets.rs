use std::{fs, path::Path};

use crate::rbx::{
    error::Error,
    http::{self, HttpClient},
    util::QueryString,
};
use reqwest::multipart;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AssetUserCreator {
    pub user_id: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AssetGroupCreator {
    pub group_id: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(untagged)]
pub enum AssetCreator {
    User(AssetUserCreator),
    Group(AssetGroupCreator),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AssetCreationContext {
    pub creator: AssetCreator,
    /// Expected upload fee in Robux. Omitted from the request when `None`;
    /// Roblox rejects an explicit `null` (see issue #33).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_price: Option<u64>,
    /// Privacy for the new asset, for types that allow overriding it. An
    /// image must be `OpenUse` to be used as another asset's icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_privacy: Option<AssetPrivacy>,
}

/// Who may use an asset. See
/// <https://create.roblox.com/docs/projects/assets/privacy>.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum AssetPrivacy {
    /// The asset type's default privacy.
    Default,
    /// Anyone may use the asset.
    OpenUse,
    /// Only the owner and those granted permission may use the asset.
    Restricted,
    /// A value added by Roblox after this version of rbxcloud.
    #[serde(other)]
    #[value(skip)]
    Unknown,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub asset_type: String,
    pub asset_id: u64,
    pub creation_context: AssetCreationContext,
    pub description: String,
    pub display_name: String,
    pub path: String,
    pub revision_id: String,
    pub revision_create_time: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AssetCreation {
    pub asset_type: AssetType,
    pub display_name: String,
    pub description: String,
    pub creation_context: AssetCreationContext,
}

pub struct CreateAssetParams {
    pub asset: AssetCreation,
    pub filepath: String,
}

pub struct CreateAssetParamsWithContents<'a> {
    pub asset: AssetCreation,
    pub contents: &'a [u8],
}

/// Update an asset's content, its metadata, or both.
pub struct UpdateAssetParams {
    pub asset_id: u64,
    /// New content, creating a new version. Only Model, Animation and Place
    /// content can be updated.
    pub content: Option<AssetContent>,
    pub metadata: AssetMetadataUpdate,
}

/// A file to upload as an asset's content.
pub struct AssetContent {
    pub asset_type: AssetType,
    pub filepath: String,
}

/// Metadata fields to change on an existing asset. Fields left as `None`
/// are untouched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetMetadataUpdate {
    pub display_name: Option<String>,
    /// Up to 1000 characters.
    pub description: Option<String>,
    /// Icon image, as `assets/{id}`. Must be a square, Open Use image.
    pub icon: Option<String>,
    /// Replaces all previews. `Some(vec![])` removes them.
    pub previews: Option<Vec<AssetPreview>>,
    /// Social links to set (`Some`) or remove (`None`). Assets can have at
    /// most three.
    pub social_links: Vec<(AssetSocialLinkType, Option<AssetSocialLink>)>,
    /// Whether to publish the version created by a content update (used
    /// for Places).
    pub published: Option<bool>,
}

impl AssetMetadataUpdate {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A preview shown on an asset's store page.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AssetPreview {
    /// The preview asset, as `assets/{id}`. Must be an Image, except that
    /// Places may have one GamePreviewVideo and Models, MeshParts and Plugins
    /// one StorePreviewVideo.
    pub asset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_text: Option<String>,
}

/// A social media link on an asset.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct AssetSocialLink {
    /// Optional title; not shown on the Creator Hub.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Must match the link type's expected format, e.g.
    /// `https://twitch.tv/your-channel` for Twitch.
    pub uri: String,
}

/// The kinds of social link an asset can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, clap::ValueEnum)]
pub enum AssetSocialLinkType {
    Facebook,
    Twitter,
    Youtube,
    Twitch,
    Discord,
    Github,
    Roblox,
    Guilded,
    DevForum,
    TryAsset,
}

impl AssetSocialLinkType {
    /// The request field name, e.g. `githubSocialLink`.
    pub fn field_name(&self) -> &'static str {
        match self {
            Self::Facebook => "facebookSocialLink",
            Self::Twitter => "twitterSocialLink",
            Self::Youtube => "youtubeSocialLink",
            Self::Twitch => "twitchSocialLink",
            Self::Discord => "discordSocialLink",
            Self::Github => "githubSocialLink",
            Self::Roblox => "robloxSocialLink",
            Self::Guilded => "guildedSocialLink",
            Self::DevForum => "devForumSocialLink",
            Self::TryAsset => "tryAssetSocialLink",
        }
    }
}

pub struct GetAssetOperationParams {
    pub operation_id: String,
}

pub struct GetAssetParams {
    pub asset_id: u64,
    pub read_mask: Option<String>,
}

pub struct ArchiveAssetParams {
    pub asset_id: u64,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetOperation {
    pub path: Option<String>,
    pub metadata: Option<ProtobufAny>,
    pub done: Option<bool>,
    pub error: Option<AssetErrorStatus>,
    pub response: Option<ProtobufAny>,
    /// Any other fields, e.g. the updated asset when a metadata-only update
    /// completes immediately.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ProtobufAny {
    #[serde(rename = "@type")]
    pub message_type: String,
    /// The message's fields (e.g. the created asset's ID and metadata).
    #[serde(flatten)]
    pub fields: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetGetOperation {
    pub path: String,
    pub done: Option<bool>,
    pub response: Option<AssetGetOperationResponse>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetGetOperationResponse {
    pub path: String,
    pub revision_id: String,
    pub revision_create_time: String,
    pub asset_id: String,
    pub display_name: String,
    pub description: String,
    pub asset_type: String,
    pub creation_context: AssetCreationContext,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetInfo {
    pub asset_type: AssetTypeCategory,
    pub asset_id: String,
    pub creation_context: AssetCreationContext,
    pub description: String,
    pub display_name: String,
    pub path: String,
    pub revision_id: String,
    pub revision_create_time: String,
    pub moderation_result: ModerationResult,
    pub state: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModerationResult {
    /// Note: There's a discrepancy between the Open Cloud docs and the actual
    /// data from the API regarding what this value can be, hence it has been
    /// left as a string and not an enum.
    pub moderation_state: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AssetErrorStatus {
    pub code: u64,
    pub message: String,
    pub details: Vec<ProtobufAny>,
}

/// The kind of file to upload, which sets both the asset type and the
/// content type Roblox expects. See
/// <https://create.roblox.com/docs/cloud/guides/usage-assets#supported-asset-types-and-limits>.
///
/// Only Animation and Model assets can have their content updated; the
/// others can only be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Deserialize)]
pub enum AssetType {
    /// Animation exported from Studio as a binary model (`.rbxm`)
    AnimationRbxm,
    /// Animation exported from Studio as an XML model (`.rbxmx`)
    AnimationRbxmx,
    AudioMp3,
    AudioOgg,
    AudioFlac,
    AudioWav,
    DecalPng,
    DecalJpeg,
    DecalBmp,
    DecalTga,
    /// Image usable directly in texture properties (unlike a Decal)
    ImagePng,
    /// Image usable directly in texture properties (unlike a Decal)
    ImageJpeg,
    /// Image usable directly in texture properties (unlike a Decal)
    ImageBmp,
    /// Image usable directly in texture properties (unlike a Decal)
    ImageTga,
    ModelFbx,
    ModelGltf,
    ModelGlb,
    /// Model saved from Studio (`.rbxm`); uploaded as a package
    ModelRbxm,
    /// Model saved from Studio (`.rbxmx`); uploaded as a package
    ModelRbxmx,
    VideoMp4,
    VideoMov,
}

/// The asset type Roblox reports for an existing asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
pub enum AssetTypeCategory {
    Animation,
    Audio,
    Decal,
    Image,
    Mesh,
    Model,
    Video,
    /// Any asset type this version of rbxcloud doesn't know about.
    #[serde(other)]
    Unknown,
}

impl AssetType {
    fn content_type(&self) -> &'static str {
        match self {
            // Roblox documents `model/x-rbxm` for both binary and XML files.
            Self::AnimationRbxm | Self::AnimationRbxmx | Self::ModelRbxm | Self::ModelRbxmx => {
                "model/x-rbxm"
            }
            Self::AudioMp3 => "audio/mpeg",
            Self::AudioOgg => "audio/ogg",
            Self::AudioFlac => "audio/flac",
            Self::AudioWav => "audio/wav",
            Self::DecalPng | Self::ImagePng => "image/png",
            Self::DecalJpeg | Self::ImageJpeg => "image/jpeg",
            Self::DecalBmp | Self::ImageBmp => "image/bmp",
            Self::DecalTga | Self::ImageTga => "image/tga",
            Self::ModelFbx => "model/fbx",
            Self::ModelGltf => "model/gltf+json",
            Self::ModelGlb => "model/gltf-binary",
            Self::VideoMp4 => "video/mp4",
            Self::VideoMov => "video/mov",
        }
    }

    fn asset_type(&self) -> &'static str {
        match self {
            Self::AnimationRbxm | Self::AnimationRbxmx => "Animation",
            Self::AudioMp3 | Self::AudioOgg | Self::AudioFlac | Self::AudioWav => "Audio",
            Self::DecalPng | Self::DecalJpeg | Self::DecalBmp | Self::DecalTga => "Decal",
            Self::ImagePng | Self::ImageJpeg | Self::ImageBmp | Self::ImageTga => "Image",
            Self::ModelFbx
            | Self::ModelGltf
            | Self::ModelGlb
            | Self::ModelRbxm
            | Self::ModelRbxmx => "Model",
            Self::VideoMp4 | Self::VideoMov => "Video",
        }
    }

    /// Guess the upload type from a file extension.
    ///
    /// Images infer as Decal (pass an `Image*` type explicitly to get an
    /// asset ID usable in texture properties). `.rbxm`/`.rbxmx` can hold
    /// either an animation or a model, so they must be given explicitly.
    pub fn try_from_extension(extension: &str) -> Result<Self, crate::rbx::error::Error> {
        match extension.to_lowercase().as_str() {
            "mp3" => Ok(Self::AudioMp3),
            "ogg" => Ok(Self::AudioOgg),
            "flac" => Ok(Self::AudioFlac),
            "wav" => Ok(Self::AudioWav),
            "png" => Ok(Self::DecalPng),
            "jpg" => Ok(Self::DecalJpeg),
            "jpeg" => Ok(Self::DecalJpeg),
            "bmp" => Ok(Self::DecalBmp),
            "tga" => Ok(Self::DecalTga),
            "fbx" => Ok(Self::ModelFbx),
            "gltf" => Ok(Self::ModelGltf),
            "glb" => Ok(Self::ModelGlb),
            "mp4" => Ok(Self::VideoMp4),
            "mov" => Ok(Self::VideoMov),
            ext @ ("rbxm" | "rbxmx") => Err(crate::rbx::error::Error::InferAssetTypeError(
                format!(
                    ".{ext} files can be animations or models; specify the asset type                      (animation-{ext} or model-{ext})"
                ),
            )),
            _ => Err(crate::rbx::error::Error::InferAssetTypeError(
                "Unknown extension".to_string(),
            )),
        }
    }
}

impl Serialize for AssetType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.asset_type())
    }
}

fn build_url(asset_id: Option<u64>) -> String {
    if let Some(asset_id) = asset_id {
        format!("https://apis.roblox.com/assets/v1/assets/{asset_id}")
    } else {
        "https://apis.roblox.com/assets/v1/assets".to_string()
    }
}

pub async fn create_asset(
    http: &HttpClient,
    params: &CreateAssetParams,
) -> Result<AssetOperation, Error> {
    let file_name = Path::new(&params.filepath)
        .file_name()
        .ok_or_else(|| Error::FileLoadError("Failed to parse file name from file path".into()))?
        .to_os_string()
        .into_string()
        .map_err(|err| {
            Error::FileLoadError(format!("Failed to convert file name into string: {err:?}"))
        })?;

    let asset_info = serde_json::to_string(&params.asset)?;
    let file = multipart::Part::bytes(fs::read(&params.filepath)?)
        .file_name(file_name)
        .mime_str(params.asset.asset_type.content_type())?;

    let form = multipart::Form::new()
        .text("request", asset_info)
        .part("fileContent", file);

    let url = build_url(None);
    let res = http.post(url).multipart(form).send().await?;
    http::json::<AssetOperation>(res).await
}

pub async fn create_asset_with_contents<'a>(
    http: &HttpClient,
    params: &CreateAssetParamsWithContents<'a>,
) -> Result<AssetOperation, Error> {
    let file = multipart::Part::bytes(params.contents.to_vec())
        .file_name(params.asset.display_name.clone())
        .mime_str(params.asset.asset_type.content_type())?;
    let asset_info = serde_json::to_string(&params.asset)?;

    let form = multipart::Form::new()
        .text("request", asset_info)
        .part("fileContent", file);

    let url = build_url(None);
    let res = http.post(url).multipart(form).send().await?;
    http::json::<AssetOperation>(res).await
}

fn update_request(params: &UpdateAssetParams) -> (serde_json::Value, Vec<&'static str>) {
    let m = &params.metadata;
    let mut request = serde_json::Map::new();
    let mut mask = vec![];
    request.insert("assetId".into(), params.asset_id.into());
    if let Some(v) = &m.display_name {
        request.insert("displayName".into(), v.clone().into());
        mask.push("displayName");
    }
    if let Some(v) = &m.description {
        request.insert("description".into(), v.clone().into());
        mask.push("description");
    }
    if let Some(v) = &m.icon {
        request.insert("icon".into(), v.clone().into());
        mask.push("icon");
    }
    if let Some(v) = &m.previews {
        request.insert("previews".into(), json!(v));
        mask.push("previews");
    }
    for (kind, link) in &m.social_links {
        if let Some(link) = link {
            request.insert(kind.field_name().into(), json!(link));
        }
        mask.push(kind.field_name());
    }
    if let Some(v) = m.published {
        request.insert("published".into(), v.into());
    }
    (serde_json::Value::Object(request), mask)
}

/// Update an asset's content, metadata, or both. Content updates return a
/// long-running operation to poll with [`get_operation`].
pub async fn update_asset(
    http: &HttpClient,
    params: &UpdateAssetParams,
) -> Result<AssetOperation, Error> {
    if params.content.is_none() && params.metadata.is_empty() {
        return Err(Error::InvalidArgument(
            "nothing to update: provide a file and/or metadata".into(),
        ));
    }
    let (request, mask) = update_request(params);
    let mut form = multipart::Form::new().text("request", serde_json::to_string(&request)?);
    if let Some(content) = &params.content {
        let file_name = Path::new(&content.filepath)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| Error::FileLoadError("Failed to parse file name from file path".into()))?
            .to_string();
        let file = multipart::Part::bytes(fs::read(&content.filepath)?)
            .file_name(file_name)
            .mime_str(content.asset_type.content_type())?;
        form = form.part("fileContent", file);
    }

    let mut req = http.patch(build_url(Some(params.asset_id))).multipart(form);
    if !mask.is_empty() {
        req = req.query(&[("updateMask", mask.join(","))]);
    }
    let res = req.send().await?;
    http::json::<AssetOperation>(res).await
}

pub async fn get_operation(
    http: &HttpClient,
    params: &GetAssetOperationParams,
) -> Result<AssetGetOperation, Error> {
    let url = format!(
        "https://apis.roblox.com/assets/v1/operations/{operationId}",
        operationId = params.operation_id
    );
    let res = http.get(url).send().await?;
    http::json::<AssetGetOperation>(res).await
}

pub async fn get_asset(http: &HttpClient, params: &GetAssetParams) -> Result<AssetInfo, Error> {
    let url = format!(
        "https://apis.roblox.com/assets/v1/assets/{assetId}",
        assetId = params.asset_id
    );
    let mut query: QueryString = vec![];
    if let Some(read_mask) = &params.read_mask {
        query.push(("readMask", read_mask.clone()));
    }
    let res = http.get(url).query(&query).send().await?;
    http::json::<AssetInfo>(res).await
}

pub async fn archive_asset(
    http: &HttpClient,
    params: &ArchiveAssetParams,
) -> Result<AssetInfo, Error> {
    let url = format!(
        "https://apis.roblox.com/assets/v1/assets/{assetId}:archive",
        assetId = params.asset_id
    );
    let res = http
        .post(url)
        .header("Content-Type", "application/json")
        .send()
        .await?;
    http::json::<AssetInfo>(res).await
}

pub async fn restore_asset(
    http: &HttpClient,
    params: &ArchiveAssetParams,
) -> Result<AssetInfo, Error> {
    let url = format!(
        "https://apis.roblox.com/assets/v1/assets/{assetId}:restore",
        assetId = params.asset_id
    );
    let res = http
        .post(url)
        .header("Content-Type", "application/json")
        .send()
        .await?;
    http::json::<AssetInfo>(res).await
}

// ---------------------------------------------------------------- versions

/// A version of an asset.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AssetVersion {
    /// `assets/{asset_id}/versions/{version_number}`
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub create_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creation_context: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moderation_result: Option<serde_json::Value>,
    #[serde(default)]
    pub published: bool,
}

impl AssetVersion {
    /// The version number (last segment of `path`).
    pub fn version_number(&self) -> Option<u64> {
        self.path.rsplit('/').next()?.parse().ok()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ListAssetVersionsResponse {
    #[serde(default)]
    pub asset_versions: Vec<AssetVersion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
}

/// List an asset's versions, newest first.
pub async fn list_asset_versions(
    http: &HttpClient,
    asset_id: u64,
    max_page_size: Option<u32>,
    page_token: Option<String>,
) -> Result<ListAssetVersionsResponse, Error> {
    let mut query: QueryString = vec![];
    if let Some(n) = max_page_size {
        query.push(("maxPageSize", n.to_string()));
    }
    if let Some(token) = page_token {
        query.push(("pageToken", token));
    }
    let res = http
        .get(format!("{}/versions", build_url(Some(asset_id))))
        .query(&query)
        .send()
        .await?;
    http::json(res).await
}

/// Get a specific version of an asset.
pub async fn get_asset_version(
    http: &HttpClient,
    asset_id: u64,
    version_number: u64,
) -> Result<AssetVersion, Error> {
    let res = http
        .get(format!(
            "{}/versions/{version_number}",
            build_url(Some(asset_id))
        ))
        .send()
        .await?;
    http::json(res).await
}

/// Roll an asset back to a previous version. This creates a new version with
/// the old content.
pub async fn rollback_asset_version(
    http: &HttpClient,
    asset_id: u64,
    version_number: u64,
) -> Result<AssetVersion, Error> {
    let res = http
        .post(format!("{}/versions:rollback", build_url(Some(asset_id))))
        .json(&json!({
            "assetVersion": format!("assets/{asset_id}/versions/{version_number}")
        }))
        .send()
        .await?;
    http::json(res).await
}

/// The state to move an asset version to.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum AssetVersionState {
    #[serde(rename = "ASSET_VERSION_STATE_DRAFT")]
    Draft,
    #[serde(rename = "ASSET_VERSION_STATE_PUBLISHED")]
    Published,
    #[serde(rename = "ASSET_VERSION_STATE_REJECTED")]
    Rejected,
}

/// How a version state change applies to a composite asset's children.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ChildAssetsMode {
    /// Only change the parent asset.
    #[serde(rename = "CHILD_ASSETS_MODE_PARENT_ONLY")]
    ParentOnly,
    /// Also change child assets, without waiting for them.
    #[serde(rename = "CHILD_ASSETS_MODE_PROPAGATE")]
    Propagate,
    /// Also change child assets, and finish only once they have changed.
    #[serde(rename = "CHILD_ASSETS_MODE_PROPAGATE_AND_WAIT")]
    PropagateAndWait,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChangeVersionStateRequest {
    intended_version_state: AssetVersionState,
    #[serde(skip_serializing_if = "Option::is_none")]
    child_assets_mode: Option<ChildAssetsMode>,
}

/// Move an asset version to a new state, e.g. publish a draft. Returns a
/// long-running operation to poll with [`get_operation`].
pub async fn change_asset_version_state(
    http: &HttpClient,
    asset_id: u64,
    version_number: u64,
    state: AssetVersionState,
    child_assets_mode: Option<ChildAssetsMode>,
) -> Result<AssetOperation, Error> {
    let res = http
        .post(format!(
            "{}/versions/{version_number}:changeState",
            build_url(Some(asset_id))
        ))
        .json(&ChangeVersionStateRequest {
            intended_version_state: state,
            child_assets_mode,
        })
        .send()
        .await?;
    http::json(res).await
}

// ------------------------------------------------------------- permissions

/// Who is being granted access to assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionSubject {
    User(u64),
    Group(u64),
    Universe(u64),
}

/// What the subject may do with the assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum AssetPermissionAction {
    /// Use the asset in experiences (e.g. audio, animations, models).
    Use,
    /// Edit and manage the asset.
    Edit,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GrantRequest {
    asset_id: u64,
    grant_to_dependencies: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchGrantPermissionsRequest {
    subject_type: &'static str,
    subject_id: String,
    action: &'static str,
    requests: Vec<GrantRequest>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GrantPermissionError {
    pub asset_id: u64,
    pub code: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BatchGrantPermissionsResponse {
    #[serde(default)]
    pub success_asset_ids: Vec<u64>,
    #[serde(default)]
    pub errors: Vec<GrantPermissionError>,
}

fn grant_request(
    subject: PermissionSubject,
    action: AssetPermissionAction,
    asset_ids: &[u64],
    grant_to_dependencies: bool,
) -> BatchGrantPermissionsRequest {
    let (subject_type, subject_id) = match subject {
        PermissionSubject::User(id) => ("User", id),
        PermissionSubject::Group(id) => ("Group", id),
        PermissionSubject::Universe(id) => ("Universe", id),
    };
    BatchGrantPermissionsRequest {
        subject_type,
        subject_id: subject_id.to_string(),
        action: match action {
            AssetPermissionAction::Use => "Use",
            AssetPermissionAction::Edit => "Edit",
        },
        requests: asset_ids
            .iter()
            .map(|&asset_id| GrantRequest {
                asset_id,
                grant_to_dependencies,
            })
            .collect(),
    }
}

/// Grant a user, group, or universe permission to use or edit assets.
///
/// Assets that could not be granted are listed in the response's `errors`
/// rather than failing the whole request.
pub async fn grant_permissions(
    http: &HttpClient,
    subject: PermissionSubject,
    action: AssetPermissionAction,
    asset_ids: &[u64],
    grant_to_dependencies: bool,
) -> Result<BatchGrantPermissionsResponse, Error> {
    let body = grant_request(subject, action, asset_ids, grant_to_dependencies);
    let res = http
        .patch(http::url("/asset-permissions-api/v1/assets/permissions"))
        .json(&body)
        .send()
        .await?;
    http::json(res).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_upload_request() {
        let asset = AssetCreation {
            asset_type: AssetType::AnimationRbxm,
            display_name: "Wave".into(),
            description: "Wave emote".into(),
            creation_context: AssetCreationContext {
                creator: AssetCreator::User(AssetUserCreator {
                    user_id: "156".into(),
                }),
                expected_price: None,
                asset_privacy: None,
            },
        };
        let json = serde_json::to_value(&asset).unwrap();
        assert_eq!(json["assetType"], "Animation");
        assert_eq!(AssetType::AnimationRbxm.content_type(), "model/x-rbxm");
        assert_eq!(AssetType::ImagePng.asset_type(), "Image");
    }

    #[test]
    fn metadata_only_update_request() {
        let params = UpdateAssetParams {
            asset_id: 42,
            content: None,
            metadata: AssetMetadataUpdate {
                display_name: Some("Sword".into()),
                previews: Some(vec![AssetPreview {
                    asset: "assets/7".into(),
                    alt_text: Some("Front".into()),
                }]),
                social_links: vec![
                    (
                        AssetSocialLinkType::Github,
                        Some(AssetSocialLink {
                            title: None,
                            uri: "https://github.com/me/sword".into(),
                        }),
                    ),
                    (AssetSocialLinkType::Discord, None),
                ],
                ..Default::default()
            },
        };
        let (request, mask) = update_request(&params);
        assert_eq!(
            request,
            json!({
                "assetId": 42,
                "displayName": "Sword",
                "previews": [{"asset": "assets/7", "altText": "Front"}],
                "githubSocialLink": {"uri": "https://github.com/me/sword"}
            })
        );
        assert_eq!(
            mask,
            [
                "displayName",
                "previews",
                "githubSocialLink",
                "discordSocialLink"
            ]
        );
    }

    #[test]
    fn content_update_has_no_mask() {
        let params = UpdateAssetParams {
            asset_id: 42,
            content: Some(AssetContent {
                asset_type: AssetType::ModelFbx,
                filepath: "model.fbx".into(),
            }),
            metadata: AssetMetadataUpdate {
                published: Some(true),
                ..Default::default()
            },
        };
        let (request, mask) = update_request(&params);
        assert_eq!(request, json!({"assetId": 42, "published": true}));
        assert!(mask.is_empty());
    }

    #[test]
    fn version_state_request() {
        let body = serde_json::to_value(ChangeVersionStateRequest {
            intended_version_state: AssetVersionState::Published,
            child_assets_mode: Some(ChildAssetsMode::PropagateAndWait),
        })
        .unwrap();
        assert_eq!(
            body,
            json!({
                "intendedVersionState": "ASSET_VERSION_STATE_PUBLISHED",
                "childAssetsMode": "CHILD_ASSETS_MODE_PROPAGATE_AND_WAIT"
            })
        );
    }

    #[test]
    fn operation_keeps_response_fields() {
        let op: AssetOperation = serde_json::from_value(json!({
            "path": "operations/abc",
            "done": true,
            "response": {
                "@type": "type.googleapis.com/roblox.open_cloud.assets.v1.Asset",
                "assetId": "123",
                "displayName": "Wave"
            }
        }))
        .unwrap();
        let response = op.response.unwrap();
        assert_eq!(response.fields["assetId"], "123");
    }

    #[test]
    fn infer_from_extension() {
        assert_eq!(
            AssetType::try_from_extension("GLB").unwrap(),
            AssetType::ModelGlb
        );
        assert_eq!(
            AssetType::try_from_extension("mp4").unwrap(),
            AssetType::VideoMp4
        );
        let err = AssetType::try_from_extension("rbxm")
            .unwrap_err()
            .to_string();
        assert!(err.contains("animation-rbxm"), "{err}");
    }

    #[test]
    fn asset_type_category_parses_new_and_unknown_types() {
        let parse = |s: &str| serde_json::from_value::<AssetTypeCategory>(s.into()).unwrap();
        assert_eq!(parse("Animation"), AssetTypeCategory::Animation);
        assert_eq!(parse("Video"), AssetTypeCategory::Video);
        assert_eq!(parse("SomethingNew"), AssetTypeCategory::Unknown);
    }

    #[test]
    fn grant_body() {
        let body = grant_request(
            PermissionSubject::Universe(42),
            AssetPermissionAction::Use,
            &[1, 2],
            true,
        );
        assert_eq!(
            serde_json::to_value(body).unwrap(),
            json!({
                "subjectType": "Universe",
                "subjectId": "42",
                "action": "Use",
                "requests": [
                    {"assetId": 1, "grantToDependencies": true},
                    {"assetId": 2, "grantToDependencies": true}
                ]
            })
        );
    }

    #[test]
    fn decode_versions() {
        let res: ListAssetVersionsResponse = serde_json::from_value(json!({
            "assetVersions": [{
                "path": "assets/123/versions/7",
                "createTime": "2024-01-01T00:00:00Z",
                "moderationResult": {"moderationState": "Approved"},
                "published": true
            }]
        }))
        .unwrap();
        assert_eq!(res.asset_versions[0].version_number(), Some(7));
    }

    #[test]
    fn expected_price_omitted_when_none() {
        let ctx = AssetCreationContext {
            creator: AssetCreator::User(AssetUserCreator {
                user_id: "1".into(),
            }),
            expected_price: None,
            asset_privacy: None,
        };
        assert_eq!(
            serde_json::to_value(ctx).unwrap(),
            json!({"creator": {"userId": "1"}})
        );
    }
}
