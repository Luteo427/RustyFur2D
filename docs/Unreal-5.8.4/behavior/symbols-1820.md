# Записи 1819001–1820000

[По модулям](README.md) · [Предыдущий том](symbols-1819.md) · [Следующий том](symbols-1821.md)

<a id="sym-1819001"></a>

## ArSession_getAllAnchors

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3419 · prototype

```
void ArSession_getAllAnchors(const ArSession * session,ArAnchorList * out_anchor_list)
```

Комментарий исходника

```
@ingroup ArSession
Returns all known anchors, including those not currently tracked. Anchors
forgotten by ARCore due to a call to @c ::ArAnchor_detach or entering the
@c #AR_TRACKING_STATE_STOPPED state will not be included.

@param[in]    session         The ARCore session
@param[inout] out_anchor_list The list to fill.  This list must have already
been allocated with @c ::ArAnchorList_create.  If previously used, the
list will first be cleared.
```

<a id="sym-1819002"></a>

## ArSession_getAllTrackables

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3435 · prototype

```
void ArSession_getAllTrackables(const ArSession * session,ArTrackableType filter_type,ArTrackableList * out_trackable_list)
```

Комментарий исходника

```
@ingroup ArSession
Returns the list of all known @c ::ArTrackable objects.  This includes
@c ::ArPlane objects if plane detection is enabled, as well as @c ::ArPoint
objects created as a side effect of calls to @c ::ArSession_acquireNewAnchor
or
@c ::ArFrame_hitTest.

@param[in]    session            The ARCore session
@param[in]    filter_type        The type(s) of trackables to return.  See
@c ::ArTrackableType for legal values.
@param[inout] out_trackable_list The list to fill.  This list must have
already been allocated with @c ::ArTrackableList_create.  If previously
used, the list will first be cleared.
```

<a id="sym-1819003"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3447 · function

```
AR_DEFINE_ENUM(ArFeatureMapQuality)
```

Текст тела в диапазоне Ctags · строки 3447–3464

```
3453 Строка реализации — AR_FEATURE_MAP_QUALITY_INSUFFICIENT = 0,
3459 Строка реализации — AR_FEATURE_MAP_QUALITY_SUFFICIENT = 1,
3463 Строка реализации — AR_FEATURE_MAP_QUALITY_GOOD = 2,
```

<a id="sym-1819004"></a>

## ArSession_estimateFeatureMapQualityForHosting

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3483 · prototype

```
ArStatus ArSession_estimateFeatureMapQualityForHosting(const ArSession * session,const ArPose * pose,ArFeatureMapQuality * out_feature_map_quality)
```

Комментарий исходника

```
@ingroup ArSession
Estimates the quality of the visual features seen by ARCore in the
preceding few seconds and visible from the provided camera pose.

Cloud Anchors hosted using higher quality features will generally result
in easier and more accurately resolved Cloud Anchor poses.

@param[in] session The ARCore session.
@param[in] pose The camera pose to use in estimating the quality.
@param[out] out_feature_map_quality The estimated quality of the visual
features seen by ARCore in the preceding few seconds and visible from
the provided camera pose.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT
- @c #AR_ERROR_NOT_TRACKING
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED
```

<a id="sym-1819005"></a>

## ArSession_hostAndAcquireNewCloudAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3510 · prototype

```
ArStatus ArSession_hostAndAcquireNewCloudAnchor(ArSession * session,const ArAnchor * anchor,ArAnchor ** out_cloud_anchor)
```

Комментарий исходника

```
@ingroup ArSession
This creates a new Cloud Anchor using the pose and other metadata from
@p anchor.

If the function returns @c #AR_SUCCESS, the cloud state of @p
out_cloud_anchor will be set to @c #AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS
and the initial pose will be set to the pose of @p anchor. However, the new
@p out_cloud_anchor is completely independent of @p anchor, and the poses
may diverge over time. If the return value of this function is not @c
#AR_SUCCESS, then @p out_cloud_anchor will be set to @c NULL.

@param[in]    session          The ARCore session
@param[in]    anchor           The anchor to be hosted
@param[inout] out_cloud_anchor The new Cloud Anchor
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_NOT_TRACKING
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED
- @c #AR_ERROR_RESOURCE_EXHAUSTED
- @c #AR_ERROR_ANCHOR_NOT_SUPPORTED_FOR_HOSTING
@deprecated Use @c ::ArSession_hostCloudAnchorAsync with @c ttl_days = 1
instead.
```

<a id="sym-1819006"></a>

## ArSession_resolveAndAcquireNewCloudAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3540 · prototype

```
ArStatus ArSession_resolveAndAcquireNewCloudAnchor(ArSession * session,const char * cloud_anchor_id,ArAnchor ** out_cloud_anchor)
```

Комментарий исходника

```
@ingroup ArSession
This creates a new Cloud Anchor and schedules a task to resolve the anchor's
pose using the given Cloud Anchor ID. You don't need to wait for a call to
resolve a Cloud Anchor to complete before initiating another call.
A session can be resolving up to 40 Cloud Anchors at a given time.

If this function returns @c #AR_SUCCESS, the cloud state of @p
out_cloud_anchor will be @c #AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS, and its
tracking state will be @c #AR_TRACKING_STATE_PAUSED. This anchor will never
start tracking until its pose has been successfully resolved. If the
resolving task ends in an error, the tracking state will be set to @c
#AR_TRACKING_STATE_STOPPED. If the return value is not @c #AR_SUCCESS, then
@p out_cloud_anchor will be set to
@c NULL.

@param[in]    session          The ARCore session
@param[in]    cloud_anchor_id  The cloud ID of the anchor to be resolved
@param[inout] out_cloud_anchor The new Cloud Anchor
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_NOT_TRACKING
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED
- @c #AR_ERROR_RESOURCE_EXHAUSTED
@deprecated Use @c ::ArSession_resolveCloudAnchorAsync instead.
```

<a id="sym-1819007"></a>

## ArSession_hostAndAcquireNewCloudAnchorWithTtl

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3577 · prototype

```
ArStatus ArSession_hostAndAcquireNewCloudAnchorWithTtl(ArSession * session,const ArAnchor * anchor,int32_t ttl_days,ArAnchor ** out_cloud_anchor)
```

Комментарий исходника

```
@ingroup ArSession
This creates a new Cloud Anchor with a given lifetime in days, using the
pose of the provided @p anchor.

The cloud state of the returned anchor will be set to
@c #AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS and the initial pose
will be set to the pose of the provided @p anchor. However, the returned
anchor is completely independent of the original @p anchor, and the two
poses might diverge over time.

Hosting requires an active session for which the @c ::ArTrackingState
is @c #AR_TRACKING_STATE_TRACKING, as well as a working internet connection.
ARCore will continue to retry silently in the background if it is unable to
establish a connection to the ARCore Cloud Anchor service.

@param[in] session  The ARCore session.
@param[in] anchor   The anchor with the desired pose to be used to create a
hosted Cloud Anchor.
@param[in] ttl_days The lifetime of the anchor in days. Must be positive.
The maximum allowed value is 1 if using an API Key to authenticate with
the ARCore Cloud Anchor service, otherwise the maximum allowed value is
365.
@param[inout] out_cloud_anchor The new Cloud Anchor.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT
- @c #AR_ERROR_NOT_TRACKING
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED
- @c #AR_ERROR_RESOURCE_EXHAUSTED
- @c #AR_ERROR_ANCHOR_NOT_SUPPORTED_FOR_HOSTING
@deprecated Use @c ::ArSession_hostCloudAnchorAsync with @c ttl_days = 1
instead.
```

<a id="sym-1819008"></a>

## ArHostCloudAnchorFuture_acquireResultCloudAnchorId

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3593 · prototype

```
void ArHostCloudAnchorFuture_acquireResultCloudAnchorId(const ArSession * session,const ArHostCloudAnchorFuture * future,char ** out_cloud_anchor_id)
```

Комментарий исходника

```
@ingroup ArHostCloudAnchorFuture
Gets the Cloud Anchor ID of the hosted anchor. If the operation isn't done
yet or the operation failed, this will be @c NULL. The caller must release
the string using @c ::ArString_release.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_cloud_anchor_id The Cloud Anchor ID.
```

<a id="sym-1819009"></a>

## ArHostCloudAnchorFuture_getResultCloudAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3604 · prototype

```
void ArHostCloudAnchorFuture_getResultCloudAnchorState(const ArSession * session,const ArHostCloudAnchorFuture * future,ArCloudAnchorState * out_cloud_anchor_state)
```

Комментарий исходника

```
@ingroup ArHostCloudAnchorFuture
Gets the result status of the hosting operation, if the operation is done.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_cloud_anchor_state The result status.
```

<a id="sym-1819010"></a>

## ArSession_hostCloudAnchorAsync

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3682 · prototype

```
ArStatus ArSession_hostCloudAnchorAsync(ArSession * session,const ArAnchor * anchor,int32_t ttl_days,void * context,ArHostCloudAnchorCallback callback,ArHostCloudAnchorFuture ** out_future)
```

Комментарий исходника

```
@ingroup ArSession
Uses the pose and other data from @p anchor to host a new Cloud Anchor.
A Cloud Anchor is assigned an identifier that can be used to create an
@c ::ArAnchor in the same position in subsequent sessions across devices
using @c ::ArSession_resolveCloudAnchorAsync. See the <a
href="https://developers.google.com/ar/develop/c/cloud-anchors/developer-guide">Cloud
Anchors developer guide</a> for more information.

The duration that a Cloud Anchor can be resolved for is specified by
@p ttl_days. When using <a
href="https://developers.google.com/ar/develop/c/cloud-anchors/developer-guide#keyless-authorization">Keyless
authorization</a>, the maximum allowed value is 365 days. When using an <a
href="https://developers.google.com/ar/develop/c/cloud-anchors/developer-guide#api-key-authorization">API
Key</a> to authenticate with the ARCore API, the maximum allowed value is 1
day.

This launches an asynchronous operation used to query the Google Cloud
ARCore API. See @c ::ArFuture for information on obtaining results and
cancelling the operation.

Cloud Anchors requires a @c ::ArConfig with @c
#AR_CLOUD_ANCHOR_MODE_ENABLED set on this session. Use @c
::ArConfig_setCloudAnchorMode to set the Cloud Anchor API mode and
@c ::ArSession_configure to configure the session.

Hosting a Cloud Anchor works best when ARCore is able to create a good
feature map around the @c ::ArAnchor. Use @c
::ArSession_estimateFeatureMapQualityForHosting to determine the quality of
visual features seen by ARCore in the preceding few seconds. Cloud Anchors
hosted using higher quality features will generally result in quicker and
more accurately resolved Cloud Anchor poses.

ARCore can have up to 40 simultaneous Cloud Anchor operations, including
resolved anchors and active hosting operations.

@param[in] session  The ARCore session.
@param[in] anchor   The anchor with the desired pose to be used to host a
Cloud Anchor.
@param[in] ttl_days The lifetime of the anchor in days. Must be positive.
@param[in] context An optional void pointer passed when using a @ref
future_callback "callback".
@param[in] callback A @ref future_callback "callback function".
@param[out] out_future An optional @c ::ArFuture which can be @ref
future_polling "polled".
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if any of the provided arguments are
invalid,
- @c #AR_ERROR_NOT_TRACKING if the camera is not currently tracking,
- @c #AR_ERROR_SESSION_PAUSED if the session is currently paused,
- @c #AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED if the Cloud Anchor API has not
been enabled in the session configuration,
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many Cloud Anchors operations are
ongoing.
- @c #AR_ERROR_ANCHOR_NOT_SUPPORTED_FOR_HOSTING if the anchor is not
supported for hosting.
```

<a id="sym-1819011"></a>

## ArResolveCloudAnchorFuture_acquireResultAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3697 · prototype

```
void ArResolveCloudAnchorFuture_acquireResultAnchor(const ArSession * session,const ArResolveCloudAnchorFuture * future,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArResolveCloudAnchorFuture
Gets the resolved Cloud Anchor. If the operation isn't done yet or the
operation failed, this will be @c NULL. The caller must release the anchor
using @c ::ArAnchor_release.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_anchor The anchor.
```

<a id="sym-1819012"></a>

## ArResolveCloudAnchorFuture_getResultCloudAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3708 · prototype

```
void ArResolveCloudAnchorFuture_getResultCloudAnchorState(const ArSession * session,const ArResolveCloudAnchorFuture * future,ArCloudAnchorState * out_cloud_anchor_state)
```

Комментарий исходника

```
@ingroup ArResolveCloudAnchorFuture
Gets the result status of the resolving operation, if the operation is done.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_cloud_anchor_state The result status.
```

<a id="sym-1819013"></a>

## ArSession_resolveCloudAnchorAsync

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3767 · prototype

```
ArStatus ArSession_resolveCloudAnchorAsync(ArSession * session,const char * cloud_anchor_id,void * context,ArResolveCloudAnchorCallback callback,ArResolveCloudAnchorFuture ** out_future)
```

Комментарий исходника

```
@ingroup ArSession
Attempts to resolve a Cloud Anchor using the provided @p cloud_anchor_id.
The Cloud Anchor must previously have been hosted by @c
::ArSession_hostCloudAnchorAsync or another Cloud Anchor hosting method
within the allotted @c ttl_days. See the <a
href="https://developers.google.com/ar/develop/c/cloud-anchors/developer-guide">Cloud
Anchors developer guide</a> for more information.

This launches an asynchronous operation used to query the Google Cloud
ARCore API. See @c ::ArFuture for information on obtaining results and
cancelling the operation.

When resolving a Cloud Anchor, the ARCore API periodically compares visual
features from the scene against the anchor's 3D feature map to pinpoint the
user's position and orientation relative to the anchor. When it finds a
match, the task completes.

Cloud Anchors requires a @c ::ArConfig with @c
#AR_CLOUD_ANCHOR_MODE_ENABLED set on this session. Use @c
::ArConfig_setCloudAnchorMode to set the Cloud Anchor API mode and
@c ::ArSession_configure to configure the session.

ARCore can have up to 40 simultaneous Cloud Anchor operations, including
resolved anchors and active hosting operations.

@param[in] session          The ARCore session
@param[in] cloud_anchor_id  The cloud ID of the anchor to be resolved.
@param[in] context An optional void pointer passed when using a @ref
future_callback "callback".
@param[in] callback A @ref future_callback "callback function".
@param[out] out_future An optional @c ::ArFuture which can be @ref
future_polling "polled".
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many Cloud Anchors operations are
ongoing.
```

<a id="sym-1819014"></a>

## ArSession_getSupportedCameraConfigs

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3812 · prototype

```
void ArSession_getSupportedCameraConfigs(const ArSession * session,ArCameraConfigList * list)
```

Комментарий исходника

```
@ingroup ArSession
Gets a list of camera configs supported by the camera being used by the
session.

Can be called at any time. The provided list populated with the camera
configs supported by the configured session and camera.

Each config will contain a different CPU resolution. The GPU texture
resolutions will be the same in all configs. Most devices provide a GPU
texture resolution of 1920x1080, but the actual resolution will vary with
device capabilities.

When the session camera is a back-facing camera:
- The list will always contain three camera configs.
- The CPU image resolutions returned will be VGA, a middle resolution, and a
large resolution matching the GPU texture resolution. The middle
resolution is typically 1280x720, but the actual resolution will vary
with device capabilities.

When the session camera is front-facing (selfie) camera, the list will
contain at least one supported camera config.

Notes:
- Prior to ARCore SDK 1.6.0, the middle CPU image resolution was guaranteed
to be 1280x720 on all devices.
- In ARCore SDK 1.7.0 and 1.8.0, when the session camera was a front-facing
(selfie) camera, the list contained three identical camera configs.

@param[in]    session          The ARCore session
@param[inout] list             The list to fill. This list must have already
been allocated with @c ::ArCameraConfigList_create.  The list is
cleared to remove any existing elements.  Once it is no longer needed,
the list must be destroyed using @c ::ArCameraConfigList_destroy to
release allocated memory.
@deprecated Deprecated in release 1.11.0. Use
@c ::ArSession_getSupportedCameraConfigsWithFilter instead.
TODO(b/146903940): Change ArSession_getSupportedCameraConfigs to return
ArStatus.
```

<a id="sym-1819015"></a>

## ArSession_setCameraConfig

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3851 · prototype

```
ArStatus ArSession_setCameraConfig(const ArSession * session,const ArCameraConfig * camera_config)
```

Комментарий исходника

```
@ingroup ArSession
Sets the @c ::ArCameraConfig that the @c ::ArSession should use. Can only be
called while the session is paused. The provided @c ::ArCameraConfig must
be one of the configs returned by
@c ::ArSession_getSupportedCameraConfigsWithFilter.

The camera config will be applied once the session is resumed.
All previously acquired frame images must be released with
@c ::ArImage_release before calling @c resume(). Failure to do so will cause
@c resume() to return
@c #AR_ERROR_ILLEGAL_STATE error.

Note: Starting in ARCore 1.12, changing the active camera config may cause
the tracking state on certain devices to become permanently
@c #AR_TRACKING_STATE_PAUSED. For consistent behavior across all supported
devices, release any previously created anchors and trackables when setting
a new camera config.

Changing the camera config for an existing session may affect which ARCore
features can be used. Unsupported session features are silently disabled
when the session is resumed. Call @c ::ArSession_configure after setting a
camera config to verify that all configured session features are supported
with the new camera config.

Changing the current session's camera config to one that uses a different
camera will cause all internal session states to be reset when the session
is next resumed by calling @c ::ArSession_resume.

@param[in]    session          The ARCore session
@param[in]    camera_config    The provided @c ::ArCameraConfig must be from
a list returned by @c ::ArSession_getSupportedCameraConfigsWithFilter.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT
- @c #AR_ERROR_SESSION_NOT_PAUSED
```

<a id="sym-1819016"></a>

## ArSession_getCameraConfig

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3866 · prototype

```
void ArSession_getCameraConfig(const ArSession * session,ArCameraConfig * out_camera_config)
```

Комментарий исходника

```
@ingroup ArSession
Gets the @c ::ArCameraConfig that the @c ::ArSession is currently using.  If
the camera config was not explicitly set then it returns the default camera
config.  Use @c ::ArCameraConfig_destroy to release memory associated with
the returned camera config once it is no longer needed.

@param[in]    session           The ARCore session
@param[inout] out_camera_config The camera config object to fill. This
object must have already been allocated with @c
::ArCameraConfig_create. Use @c ::ArCameraConfig_destroy to release
memory associated with @p out_camera_config once it is no longer
needed.
```

<a id="sym-1819017"></a>

## ArSession_getSupportedCameraConfigsWithFilter

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3915 · prototype

```
void ArSession_getSupportedCameraConfigsWithFilter(const ArSession * session,const ArCameraConfigFilter * filter,ArCameraConfigList * list)
```

Комментарий исходника

```
@ingroup ArSession
Gets the list of supported camera configs that satisfy the provided
filter settings.

The returned camera configs might vary at runtime depending on device
capabilities. Overly restrictive filtering can result in the returned list
being empty on one or more devices.

Can be called at any time.

Beginning with ARCore SDK 1.15.0, some devices support additional camera
configs with lower GPU texture resolutions than the device's default GPU
texture resolution. These additional resolutions are only returned when the
filter is not a @c nullptr. See the ARCore supported devices
(https://developers.google.com/ar/devices) page for
an up to date list of supported devices.

Beginning with ARCore SDK 1.21.0, some devices will return additional camera
configs for supported stereo cameras. See the ARCore supported devices
(https://developers.google.com/ar/devices) page for
available camera configs by device.

Beginning with ARCore SDK 1.23.0, the list of returned camera configs will
include front-facing (selfie) and back-facing (world) camera configs. In
previous SDKs, returned camera configs included only front-facing (selfie)
or only back-facing (world) camera configs, depending on whether the
deprecated @c ::AR_SESSION_FEATURE_FRONT_CAMERA feature was used.

Element 0 will contain the camera config that best matches the filter
settings, according to the following priority:

1. Stereo camera usage: prefer
@c #AR_CAMERA_CONFIG_STEREO_CAMERA_USAGE_REQUIRE_AND_USE over
@c #AR_CAMERA_CONFIG_STEREO_CAMERA_USAGE_DO_NOT_USE
2. Target FPS: prefer @c #AR_CAMERA_CONFIG_TARGET_FPS_60 over
@c #AR_CAMERA_CONFIG_TARGET_FPS_30
3. Depth sensor usage: prefer
@c #AR_CAMERA_CONFIG_DEPTH_SENSOR_USAGE_REQUIRE_AND_USE over
@c #AR_CAMERA_CONFIG_DEPTH_SENSOR_USAGE_DO_NOT_USE

No guarantees are made about the order in which the remaining elements are
returned.

@return list of supported camera configs.
TODO(b/146903940): Change ArSession_getSupportedCameraConfigsWithFilter to
return ArStatus.
```

<a id="sym-1819018"></a>

## ArSession_acquireEarth

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3936 · prototype

```
void ArSession_acquireEarth(const ArSession * session,ArEarth ** out_earth)
```

Комментарий исходника

```
@ingroup ArSession
Returns the @c ::ArEarth object for the session. This object is long-lived;
it should be used for the entire duration of the ARCore session or until an
@c ::ArConfig with @c #AR_GEOSPATIAL_MODE_DISABLED is applied on the @c
::ArSession.

@c ::ArEarth can only be acquired when an @c ::ArConfig with @c
#AR_GEOSPATIAL_MODE_ENABLED is active on the @c ::ArSession. See @c
::ArConfig_setGeospatialMode to enable the Geospatial API.

@c ::ArEarth must be released by calling @c ::ArTrackable_release.

@param[in]    session   The ARCore session.
@param[out]   out_earth Pointer to @c ::ArEarth to receive the earth object,
or @c NULL if the session's config @c ::ArGeospatialMode is set to @c
#AR_GEOSPATIAL_MODE_DISABLED.
```

<a id="sym-1819019"></a>

## ArSession_setPlaybackDataset

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3986 · prototype

```
ArStatus ArSession_setPlaybackDataset(ArSession * session,const char * mp4_dataset_file_path)
```

Комментарий исходника

```
@ingroup ArSession
Sets a MP4 dataset file to play back instead of using the live camera feed
and IMU sensor data.

Restrictions:
- Can only be called while the session is paused. Playback of the MP4
dataset file will start once the session is resumed.
- The MP4 dataset file must use the same camera facing direction as is
configured in the session.
- Due to the way session data is processed, ARCore APIs may sometimes
produce different results during playback than during recording and
produce different results during subsequent playback sessions.
For example, the number of detected planes and other trackables, the
precise timing of their detection and their pose over time may be
different in subsequent playback sessions.
- Once playback has started (due to the first call to @c
::ArSession_resume), pausing the session (by calling @c ::ArSession_pause)
will suspend processing of all camera image frames and any other recorded
sensor data in the dataset. Camera image frames and sensor frame data that
is discarded in this way will not be reprocessed when the session is again
resumed (by calling @c ::ArSession_resume). AR tracking for the session
will generally suffer due to the gap in processed data.

When an MP4 dataset file is set:
- All existing trackables (@c ::ArAnchor and @c ::ArTrackable) immediately
enter tracking state @c #AR_TRACKING_STATE_STOPPED.
- The desired focus mode (@c ::ArConfig_setFocusMode) is ignored, and will
not affect the previously recorded camera images.
- The current camera configuration (@c ::ArCameraConfig) is immediately set
to the default for the device the MP4 dataset file was recorded on.
- Calls to @c ::ArSession_getSupportedCameraConfigs will return camera
configs supported by the device the MP4 dataset file was recorded on.
- Setting a previously obtained camera config to
@c ::ArSession_setCameraConfig will have no effect.

@param[in] session               The ARCore session
@param[in] mp4_dataset_file_path A string file path to a MP4 dataset file
or @c NULL to use the live camera feed.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_SESSION_NOT_PAUSED if called when session is not paused.
- @c #AR_ERROR_SESSION_UNSUPPORTED if playback is incompatible with selected
features.
- @c #AR_ERROR_PLAYBACK_FAILED if an error occurred with the MP4 dataset
file such as not being able to open the file or the file is unable to be
decoded.
@deprecated Deprecated in release 1.26.0. Use
@c ::ArRecordingConfig_setMp4DatasetUri instead.
```

<a id="sym-1819020"></a>

## ArSession_setPlaybackDatasetUri

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4013 · prototype

```
ArStatus ArSession_setPlaybackDatasetUri(ArSession * session,const char * mp4_dataset_uri)
```

Комментарий исходника

```
@ingroup ArSession
Sets a MP4 dataset file to play back instead of using the live camera feed
and IMU sensor data.

This overrides the last path set by @c ::ArSession_setPlaybackDataset.

The URI must point to a resource that supports @c lseek.

See @c ::ArSession_setPlaybackDataset for more restrictions and details.

@param[in] session         The ARCore session
@param[in] mp4_dataset_uri The percent encoded, null terminated URI for the
dataset

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the file descriptor is not seekable.
- @c #AR_ERROR_SESSION_NOT_PAUSED if called when session is not paused.
- @c #AR_ERROR_SESSION_UNSUPPORTED if playback is incompatible with selected
features.
- @c #AR_ERROR_PLAYBACK_FAILED if an error occurred with the MP4 dataset
such as not being able to open the resource or the resource is unable to
be decoded.
```

<a id="sym-1819021"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4018 · function

```
AR_DEFINE_ENUM(ArPlaybackStatus)
```

Текст тела в диапазоне Ctags · строки 4018–4027

```
4020 Строка реализации — AR_PLAYBACK_NONE = 0,
4022 Строка реализации — AR_PLAYBACK_OK = 1,
4024 Строка реализации — AR_PLAYBACK_IO_ERROR = 2,
4026 Строка реализации — AR_PLAYBACK_FINISHED = 3,
```

<a id="sym-1819022"></a>

## ArSession_getPlaybackStatus

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4034 · prototype

```
void ArSession_getPlaybackStatus(ArSession * session,ArPlaybackStatus * out_playback_status)
```

Комментарий исходника

```
@ingroup ArSession
Gets the playback status.

@param[in]  session             The ARCore session.
@param[out] out_playback_status The current playback status.
```

<a id="sym-1819023"></a>

## ArSession_startRecording

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4059 · prototype

```
ArStatus ArSession_startRecording(ArSession * session,const ArRecordingConfig * recording_config)
```

Комментарий исходника

```
@ingroup ArSession
Starts a new MP4 dataset file recording that is written to the specific
filesystem path.

Existing files will be overwritten.


The MP4 video stream (VGA) bitrate is 5Mbps (40Mb per minute).

Recording introduces additional overhead and may affect app performance.

Session recordings may contain sensitive information. See <a
href="https://developers.google.com/ar/develop/recording-and-playback#what%E2%80%99s_in_a_recording">documentation
on Recording and Playback</a> to learn which data is saved in a recording.

@param[in] session           The ARCore session
@param[in] recording_config  The configuration defined for recording.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_ILLEGAL_STATE
- @c #AR_ERROR_INVALID_ARGUMENT
- @c #AR_ERROR_RECORDING_FAILED
```

<a id="sym-1819024"></a>

## ArSession_stopRecording

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4075 · prototype

```
ArStatus ArSession_stopRecording(ArSession * session)
```

Комментарий исходника

```
@ingroup ArSession
Stops recording and flushes unwritten data to disk. The MP4 dataset file
will be ready to read after this call.

Recording can be stopped automatically when @c ::ArSession_pause is called,
if auto stop is enabled via @c ::ArRecordingConfig_setAutoStopOnPause.
Recording errors that would be thrown in stopRecording() are silently
ignored in @c ::ArSession_pause.

@param[in] session  The ARCore session

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_RECORDING_FAILED
```

<a id="sym-1819025"></a>

## ArSession_getRecordingStatus

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4082 · prototype

```
void ArSession_getRecordingStatus(ArSession * session,ArRecordingStatus * out_recording_status)
```

Комментарий исходника

```
@ingroup ArSession
Returns the current recording status.

@param[in] session The ARCore session.
@param[out] out_recording_status The current recording status.
```

<a id="sym-1819026"></a>

## ArFrame_recordTrackData

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4118 · prototype

```
ArStatus ArFrame_recordTrackData(ArSession * session,const ArFrame * frame,const uint8_t * track_id_uuid_16,const void * payload,size_t payload_size)
```

Комментарий исходника

```

@param[in] session                     The ARCore session
@param[in] frame                       The current @c ::ArFrame
@param[in] track_id_uuid_16            The external track ID as UUID as a
byte array of 16 bytes in size
@param[in] payload                     The byte array payload to record
@param[in] payload_size                Size in bytes of the payload

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_ILLEGAL_STATE when either @c ::ArSession_getRecordingStatus
is not currently @c ::AR_RECORDING_OK or the system is currently under
excess load for images to be produced. The system should not be under such
excess load for more than a few frames and an app should try to record the
data again during the next frame.
- @c #AR_ERROR_INVALID_ARGUMENT when any argument is invalid, e.g. null.
- @c #AR_ERROR_DEADLINE_EXCEEDED when the frame is not the current frame.
```

<a id="sym-1819027"></a>

## ArSession_isDepthModeSupported

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4135 · prototype

```
void ArSession_isDepthModeSupported(const ArSession * session,ArDepthMode depth_mode,int32_t * out_is_supported)
```

Комментарий исходника

```
@ingroup ArSession
Checks whether the provided @c ::ArDepthMode is supported on this device
with the selected camera configuration. The current list of supported
devices is documented on the <a
href="https://developers.google.com/ar/devices">ARCore
supported devices</a> page.

@param[in] session The ARCore session.
@param[in] depth_mode The desired depth mode to check.
@param[out] out_is_supported Non zero if the depth mode is supported on this
device.
```

<a id="sym-1819028"></a>

## ArSession_isImageStabilizationModeSupported

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4150 · prototype

```
void ArSession_isImageStabilizationModeSupported(const ArSession * session,ArImageStabilizationMode image_stabilization_mode,int32_t * out_is_supported)
```

Комментарий исходника

```
@ingroup ArSession
Checks whether the provided @c ::ArImageStabilizationMode is supported on
this device with the selected camera configuration. See <a
href="https://developers.google.com/ar/develop/c/electronic-image-stabilization">Enabling
Electronic Image Stabilization</a> for more information.

@param[in] session The ARCore session.
@param[in] image_stabilization_mode The desired image stabilization mode to
check.
@param[out] out_is_supported Non zero if given @c ::ArImageStabilizationMode
is supported on this device.
```

<a id="sym-1819029"></a>

## ArSession_isSemanticModeSupported

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4166 · prototype

```
void ArSession_isSemanticModeSupported(const ArSession * session,ArSemanticMode semantic_mode,int32_t * out_is_supported)
```

Комментарий исходника

```
@ingroup ArSession
Checks whether the provided @c ::ArSemanticMode is supported on this device
with the selected camera configuration. The current list of supported
devices is documented on the <a
href="https://developers.google.com/ar/devices">ARCore
supported devices</a> page.

@param[in] session The ARCore session.
@param[in] semantic_mode The desired semantic mode to check.
@param[out] out_is_supported Non zero if the semantic mode is supported on
this device.
```

<a id="sym-1819030"></a>

## ArSession_isGeospatialModeSupported

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4181 · prototype

```
void ArSession_isGeospatialModeSupported(const ArSession * session,ArGeospatialMode geospatial_mode,int32_t * out_is_supported)
```

Комментарий исходника

```
@ingroup ArSession
Checks whether the provided @c ::ArGeospatialMode is supported on this
device. The current list of supported devices is documented on the <a
href="https://developers.google.com/ar/devices">ARCore supported devices</a>
page. A device may be incompatible with a given @c ::ArGeospatialMode due to
insufficient sensor capabilities.

@param[in] session           The ARCore session.
@param[in] geospatial_mode   The desired geospatial mode to check.
@param[out] out_is_supported Non-zero if the @c ::ArGeospatialMode is
supported on this device.
```

<a id="sym-1819031"></a>

## ArPose_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4198 · prototype

```
void ArPose_create(const ArSession * session,const float * pose_raw,ArPose ** out_pose)
```

Комментарий исходника

```
@ingroup ArPose
Allocates and initializes a new pose object. @p pose_raw points to an array
of 7 floats, describing the rotation (quaternion) and translation of the
pose in the same order as the first 7 elements of the Android
@c Sensor.TYPE_POSE_6DOF values documented on <a
href="https://developer.android.com/reference/android/hardware/SensorEvent.html#values"
>@c SensorEvent.values() </a>.

The order of the values is: qx, qy, qz, qw, tx, ty, tz.

If @p pose_raw is @c NULL, initializes with the identity pose.
```

<a id="sym-1819032"></a>

## ArPose_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4204 · prototype

```
void ArPose_destroy(ArPose * pose)
```

Комментарий исходника

```
@ingroup ArPose
Releases memory used by a pose object.
```

<a id="sym-1819033"></a>

## ArPose_getPoseRaw

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4213 · prototype

```
void ArPose_getPoseRaw(const ArSession * session,const ArPose * pose,float * out_pose_raw_7)
```

Комментарий исходника

```
@ingroup ArPose
Extracts the quaternion rotation and translation from a pose object.
@param[in]  session         The ARCore session
@param[in]  pose            The pose to extract
@param[out] out_pose_raw_7  Pointer to an array of 7 floats, to be filled
with the quaternion rotation and translation as described in
@c ::ArPose_create.
```

<a id="sym-1819034"></a>

## ArPose_getMatrix

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4224 · prototype

```
void ArPose_getMatrix(const ArSession * session,const ArPose * pose,float * out_matrix_col_major_4x4)
```

Комментарий исходника

```
@ingroup ArPose
Converts a pose into a 4x4 transformation matrix.
@param[in]  session                  The ARCore session
@param[in]  pose                     The pose to convert
@param[out] out_matrix_col_major_4x4 Pointer to an array of 16 floats, to be
filled with a column-major homogenous transformation matrix, as used by
OpenGL.
```

<a id="sym-1819035"></a>

## ArCamera_getPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4262 · prototype

```
void ArCamera_getPose(const ArSession * session,const ArCamera * camera,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArCamera
Sets @p out_pose to the pose of the physical camera in world space for the
latest frame. This is an OpenGL camera pose with +X pointing right, +Y
pointing right up, -Z pointing in the direction the camera is looking, with
"right" and "up" being relative to the image readout in the usual
left-to-right top-to-bottom order. Specifically, this is the camera pose at
the center of exposure of the center row of the image.

<b>For applications using the SDK for ARCore 1.5.0 and earlier</b>, the
returned pose is rotated around the Z axis by a multiple of 90 degrees so
that the axes correspond approximately to those of the <a
href="https://developer.android.com/guide/topics/sensors/sensors_overview#sensors-coords">Android
Sensor Coordinate System</a>.

See Also:

* @c ::ArCamera_getDisplayOrientedPose for the pose of the virtual camera.
It will differ by a local rotation about the Z axis by a multiple of 90
degrees.
* @c ::ArFrame_getAndroidSensorPose for the pose of the Android sensor
frame.
It will differ in both orientation and location.
* @c ::ArFrame_transformCoordinates2d to convert viewport coordinates to
texture coordinates.

Note: This pose is only useful when @c ::ArCamera_getTrackingState returns
@c #AR_TRACKING_STATE_TRACKING and otherwise should not be used.

@param[in]    session  The ARCore session
@param[in]    camera   The session's camera (retrieved from any frame).
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819036"></a>

## ArCamera_getDisplayOrientedPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4290 · prototype

```
void ArCamera_getDisplayOrientedPose(const ArSession * session,const ArCamera * camera,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArCamera
Sets @p out_pose to the virtual camera pose in world space for rendering AR
content onto the latest frame. This is an OpenGL camera pose with +X
pointing right, +Y pointing up, and -Z pointing in the direction the camera
is looking, with "right" and "up" being relative to current logical display
orientation.

See Also:

* @c ::ArCamera_getViewMatrix to conveniently compute the OpenGL view
matrix.
* @c ::ArCamera_getPose for the physical pose of the camera. It will differ
by a local rotation about the Z axis by a multiple of 90 degrees.
* @c ::ArFrame_getAndroidSensorPose for the pose of the android sensor
frame. It will differ in both orientation and location.
* @c ::ArSession_setDisplayGeometry to update the display rotation.

Note: This pose is only useful when @c ::ArCamera_getTrackingState returns
@c #AR_TRACKING_STATE_TRACKING and otherwise should not be used.

@param[in]    session  The ARCore session
@param[in]    camera   The session's camera (retrieved from any frame).
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819037"></a>

## ArCamera_getViewMatrix

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4304 · prototype

```
void ArCamera_getViewMatrix(const ArSession * session,const ArCamera * camera,float * out_col_major_4x4)
```

Комментарий исходника

```
@ingroup ArCamera
Returns the view matrix for the camera for this frame. This matrix performs
the inverse transform as the pose provided by
@c ::ArCamera_getDisplayOrientedPose.

@param[in]    session           The ARCore session
@param[in]    camera            The session's camera.
@param[inout] out_col_major_4x4 Pointer to an array of 16 floats, to be
filled with a column-major homogenous transformation matrix, as used by
OpenGL.
```

<a id="sym-1819038"></a>

## ArCamera_getTrackingState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4319 · prototype

```
void ArCamera_getTrackingState(const ArSession * session,const ArCamera * camera,ArTrackingState * out_tracking_state)
```

Комментарий исходника

```
@ingroup ArCamera
Gets the current motion tracking state of this camera. If this state is
anything other than @c #AR_TRACKING_STATE_TRACKING the pose should not be
considered useful. Use @c ::ArCamera_getTrackingFailureReason to determine
the best recommendation to provide to the user to restore motion tracking.

Note: Starting in ARCore 1.12, changing the active camera config using
@c ::ArSession_setCameraConfig may cause the tracking state on certain
devices to become permanently @c #AR_TRACKING_STATE_PAUSED. For consistent
behavior across all supported devices, release any previously created
anchors and trackables when setting a new camera config.
```

<a id="sym-1819039"></a>

## ArCamera_getTrackingFailureReason

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4336 · prototype

```
void ArCamera_getTrackingFailureReason(const ArSession * session,const ArCamera * camera,ArTrackingFailureReason * out_tracking_failure_reason)
```

Комментарий исходника

```
@ingroup ArCamera
Gets the reason that @c ::ArCamera_getTrackingState is
@c #AR_TRACKING_STATE_PAUSED.

Note: This function returns
@c #AR_TRACKING_FAILURE_REASON_NONE briefly after
@c ::ArSession_resume while the motion tracking is initializing.
This function always returns
@c #AR_TRACKING_FAILURE_REASON_NONE when
@c ::ArCamera_getTrackingState is @c #AR_TRACKING_STATE_TRACKING.

If multiple potential causes for motion tracking failure are detected,
this reports the most actionable failure reason.
```

<a id="sym-1819040"></a>

## ArCamera_getProjectionMatrix

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4356 · prototype

```
void ArCamera_getProjectionMatrix(const ArSession * session,const ArCamera * camera,float near,float far,float * dest_col_major_4x4)
```

Комментарий исходника

```
@ingroup ArCamera
Computes a projection matrix for rendering virtual content on top of the
camera image. Note that the projection matrix reflects the current display
geometry and display rotation.

Note: When using the front-facing (selfie) camera, the returned
projection matrix will incorporate a horizontal flip.

@param[in]    session            The ARCore session
@param[in]    camera             The session's camera.
@param[in]    near               Specifies the near clip plane, in meters
@param[in]    far                Specifies the far clip plane, in meters
@param[inout] dest_col_major_4x4 Pointer to an array of 16 floats, to
be filled with a column-major homogenous transformation matrix, as used
by OpenGL.
```

<a id="sym-1819041"></a>

## ArCamera_getImageIntrinsics

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4370 · prototype

```
void ArCamera_getImageIntrinsics(const ArSession * session,const ArCamera * camera,ArCameraIntrinsics * out_camera_intrinsics)
```

Комментарий исходника

```
@ingroup ArCamera
Retrieves the unrotated and uncropped intrinsics for the image (CPU) stream.
The intrinsics may change per frame, so this should be called
on each frame to get the intrinsics for the current frame.

@param[in]    session                The ARCore session
@param[in]    camera                 The session's camera.
@param[inout] out_camera_intrinsics  The @c ::ArCameraIntrinsics data.
```

<a id="sym-1819042"></a>

## ArCamera_getTextureIntrinsics

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4382 · prototype

```
void ArCamera_getTextureIntrinsics(const ArSession * session,const ArCamera * camera,ArCameraIntrinsics * out_camera_intrinsics)
```

Комментарий исходника

```
@ingroup ArCamera
Retrieves the unrotated and uncropped intrinsics for the GPU texture
stream. The intrinsics may change per frame, so this should be called
on each frame to get the intrinsics for the current frame.

@param[in]    session                The ARCore session
@param[in]    camera                 The session's camera.
@param[inout] out_camera_intrinsics  The @c ::ArCameraIntrinsics data.
```

<a id="sym-1819043"></a>

## ArCamera_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4391 · prototype

```
void ArCamera_release(ArCamera * camera)
```

Комментарий исходника

```
@ingroup ArCamera
Releases a reference to the camera.  This must match a call to
@c ::ArFrame_acquireCamera.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819044"></a>

## ArCameraIntrinsics_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4399 · prototype

```
void ArCameraIntrinsics_create(const ArSession * session,ArCameraIntrinsics ** out_camera_intrinsics)
```

Комментарий исходника

```
=== ArCameraIntrinsics functions ===
@ingroup ArCameraIntrinsics
Allocates a camera intrinstics object.

@param[in]    session                The ARCore session
@param[inout] out_camera_intrinsics  The @c ::ArCameraIntrinsics data.
```

<a id="sym-1819045"></a>

## ArCameraIntrinsics_getFocalLength

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4408 · prototype

```
void ArCameraIntrinsics_getFocalLength(const ArSession * session,const ArCameraIntrinsics * intrinsics,float * out_fx,float * out_fy)
```

Комментарий исходника

```
@ingroup ArCameraIntrinsics
Returns the camera's focal length in pixels.
The focal length is conventionally represented in pixels. For a detailed
explanation, please see https://ksimek.github.io/2013/08/13/intrinsic.
Pixels-to-meters conversion can use SENSOR_INFO_PHYSICAL_SIZE and
SENSOR_INFO_PIXEL_ARRAY_SIZE in the Android Camera Characteristics API.
```

<a id="sym-1819046"></a>

## ArCameraIntrinsics_getPrincipalPoint

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4415 · prototype

```
void ArCameraIntrinsics_getPrincipalPoint(const ArSession * session,const ArCameraIntrinsics * intrinsics,float * out_cx,float * out_cy)
```

Комментарий исходника

```
@ingroup ArCameraIntrinsics
Returns the principal point in pixels.
```

<a id="sym-1819047"></a>

## ArCameraIntrinsics_getImageDimensions

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4422 · prototype

```
void ArCameraIntrinsics_getImageDimensions(const ArSession * session,const ArCameraIntrinsics * intrinsics,int32_t * out_width,int32_t * out_height)
```

Комментарий исходника

```
@ingroup ArCameraIntrinsics
Returns the image's width and height in pixels.
```

<a id="sym-1819048"></a>

## ArCameraIntrinsics_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4429 · prototype

```
void ArCameraIntrinsics_destroy(ArCameraIntrinsics * camera_intrinsics)
```

Комментарий исходника

```
@ingroup ArCameraIntrinsics
Releases the provided camera intrinsics object.
```

<a id="sym-1819049"></a>

## ArFrame_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4438 · prototype

```
void ArFrame_create(const ArSession * session,ArFrame ** out_frame)
```

Комментарий исходника

```
@ingroup ArFrame
Allocates a new @c ::ArFrame object, storing the pointer into @p *out_frame.

Note: the same @c ::ArFrame can be used repeatedly when calling
@c ::ArSession_update.
```

<a id="sym-1819050"></a>

## ArFrame_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4442 · prototype

```
void ArFrame_destroy(ArFrame * frame)
```

Комментарий исходника

```
@ingroup ArFrame
Releases an @c ::ArFrame and any references it holds.
```

<a id="sym-1819051"></a>

## ArFrame_getDisplayGeometryChanged

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4449 · prototype

```
void ArFrame_getDisplayGeometryChanged(const ArSession * session,const ArFrame * frame,int32_t * out_geometry_changed)
```

Комментарий исходника

```
@ingroup ArFrame
Checks if the display rotation or viewport geometry changed since the
previous call to @c ::ArSession_update. The application should re-query
@c ::ArCamera_getProjectionMatrix and @c ::ArFrame_transformCoordinates2d
whenever this emits non-zero.
```

<a id="sym-1819052"></a>

## ArFrame_getTimestamp

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4458 · prototype

```
void ArFrame_getTimestamp(const ArSession * session,const ArFrame * frame,int64_t * out_timestamp_ns)
```

Комментарий исходника

```
@ingroup ArFrame
Returns the timestamp in nanoseconds when this image was captured. This can
be used to detect dropped frames or measure the camera frame rate. The time
base of this value is specifically <b>not</b> defined, but it is likely
similar to @c clock_gettime(CLOCK_BOOTTIME).
```

<a id="sym-1819053"></a>

## ArFrame_getAndroidSensorPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4484 · prototype

```
void ArFrame_getAndroidSensorPose(const ArSession * session,const ArFrame * frame,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArFrame
Sets @p out_pose to the pose of the <a
href="https://developer.android.com/guide/topics/sensors/sensors_overview#sensors-coords">Android
Sensor Coordinate System</a> in the world coordinate space for this frame.
The orientation follows the device's "native" orientation (it is not
affected by display rotation) with all axes corresponding to those of the
Android sensor coordinates.

See Also:

* @c ::ArCamera_getDisplayOrientedPose for the pose of the virtual camera.
* @c ::ArCamera_getPose for the pose of the physical camera.
* @c ::ArFrame_getTimestamp for the system time that this pose was estimated
for.

Note: This pose is only useful when @c ::ArCamera_getTrackingState returns
@c #AR_TRACKING_STATE_TRACKING and otherwise should not be used.

@param[in]    session  The ARCore session
@param[in]    frame    The current frame.
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819054"></a>

## ArFrame_transformDisplayUvCoords

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4503 · prototype

```
void ArFrame_transformDisplayUvCoords(const ArSession * session,const ArFrame * frame,int32_t num_elements,const float * uvs_in,float * uvs_out)
```

Комментарий исходника

```
@ingroup ArFrame
Transform the given texture coordinates to correctly show the background
image. This accounts for the display rotation, and any additional required
adjustment. For performance, this function should be called only if
@c ::ArFrame_getDisplayGeometryChanged indicates a change.

@param[in]    session      The ARCore session
@param[in]    frame        The current frame.
@param[in]    num_elements The number of floats to transform.  Must be
a multiple of 2.  @p uvs_in and @p uvs_out must point to arrays of at
least this many floats.
@param[in]    uvs_in       Input UV coordinates in normalized screen space.
@param[inout] uvs_out      Output UV coordinates in texture coordinates.
@deprecated Deprecated in release 1.7.0. Use
@c ::ArFrame_transformCoordinates2d instead.
```

<a id="sym-1819055"></a>

## ArFrame_transformCoordinates2d

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4553 · prototype

```
void ArFrame_transformCoordinates2d(const ArSession * session,const ArFrame * frame,ArCoordinates2dType input_coordinates,int32_t number_of_vertices,const float * vertices_2d,ArCoordinates2dType output_coordinates,float * out_vertices_2d)
```

Комментарий исходника

```
@ingroup ArFrame
Transforms a list of 2D coordinates from one 2D coordinate system to another
2D coordinate system.

For Android view coordinates (@c #AR_COORDINATES_2D_VIEW,
@c #AR_COORDINATES_2D_VIEW_NORMALIZED), the view information is taken from
the most recent call to @c ::ArSession_setDisplayGeometry.

Must be called on the most recently obtained @c ::ArFrame object. If this
function is called on an older frame, a log message will be printed and
@p out_vertices_2d will remain unchanged.

Some examples of useful conversions:
- To transform from [0,1] range to screen-quad coordinates for rendering:
@c #AR_COORDINATES_2D_VIEW_NORMALIZED ->
@c #AR_COORDINATES_2D_TEXTURE_NORMALIZED
- To transform from [-1,1] range to screen-quad coordinates for rendering:
@c #AR_COORDINATES_2D_OPENGL_NORMALIZED_DEVICE_COORDINATES ->
@c #AR_COORDINATES_2D_TEXTURE_NORMALIZED
- To transform a point found by a computer vision algorithm in a cpu image
into a point on the screen that can be used to place an Android View
(e.g. Button) at that location:
@c #AR_COORDINATES_2D_IMAGE_PIXELS -> @c #AR_COORDINATES_2D_VIEW
- To transform a point found by a computer vision algorithm in a CPU image
into a point to be rendered using GL in clip-space ([-1,1] range):
@c #AR_COORDINATES_2D_IMAGE_PIXELS ->
@c #AR_COORDINATES_2D_OPENGL_NORMALIZED_DEVICE_COORDINATES

If @p inputCoordinates is same as @p outputCoordinates, the input vertices
will be copied to the output vertices unmodified.

@param[in]  session         The ARCore session.
@param[in]  frame           The current frame.
@param[in]  input_coordinates The coordinate system used by @p vectors2d_in.
@param[in]  number_of_vertices The number of 2D vertices to transform.
@p vertices_2d and @p out_vertices_2d must
point to arrays of size at least
@p number_of_vertices * 2.
@param[in] vertices_2d      Input 2D vertices to transform.
@param[in] output_coordinates The coordinate system to convert to.
@param[inout] out_vertices_2d Transformed 2d vertices, can be the same array
as @p vertices_2d for in-place transform.
```

<a id="sym-1819056"></a>

## ArFrame_transformCoordinates3d

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4591 · prototype

```
void ArFrame_transformCoordinates3d(const ArSession * session,const ArFrame * frame,ArCoordinates2dType input_coordinates,int32_t number_of_vertices,const float * vertices_2d,ArCoordinates3dType output_coordinates,float * out_vertices_3d)
```

Комментарий исходника

```
@ingroup ArFrame
Transforms a list of 2D coordinates from one 2D coordinate space to 3D
coordinate space. See the <a
href="https://developers.google.com/ar/develop/c/electronic-image-stabilization">Electronic
Image Stabilization Developer Guide</a> for more information.

The view information is taken from the most recent call to @c
::ArSession_setDisplayGeometry.

If Electronic Image Stabilization is off, the device coordinates return (-1,
-1, 0) -> (1, 1, 0) and texture coordinates return the same coordinates as
@c ::ArFrame_transformCoordinates2d with the Z component set to 1.0f.

In order to use EIS, your app should use EIS compensated screen coordinates
and camera texture coordinates to pass on to shaders. Use the 2D NDC space
coordinates as input to obtain EIS compensated 3D screen coordinates and
matching camera texture coordinates.

@param[in]  session         The ARCore session.
@param[in]  frame           The current frame.
@param[in]  input_coordinates The coordinate system used by @p vectors2d_in.
@param[in]  number_of_vertices The number of 2D vertices to transform.
@p vertices_2d must
point to arrays of size at least
@p number_of_vertices * 2. And @p
out_vertices_2d must point to arrays of size at
least @p number_of_vertices * 3.
@param[in] vertices_2d      Input 2D vertices to transform.
@param[in] output_coordinates The 3D coordinate system to convert to.
@param[out] out_vertices_3d Transformed 3d vertices.
```

<a id="sym-1819057"></a>

## ArFrame_hitTest

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4638 · prototype

```
void ArFrame_hitTest(const ArSession * session,const ArFrame * frame,float pixel_x,float pixel_y,ArHitResultList * hit_result_list)
```

Комментарий исходника

```
@ingroup ArFrame
Performs a ray cast from the user's device in the direction of the given
location in the camera view. Intersections with detected scene geometry are
returned, sorted by distance from the device; the nearest intersection is
returned first.

Note: Significant geometric leeway is given when returning hit results. For
example, a plane hit may be generated if the ray came close, but did not
actually hit within the plane extents or plane bounds
(@c ::ArPlane_isPoseInExtents and @c ::ArPlane_isPoseInPolygon can be used
to determine these cases). A point (Point Cloud) hit is generated when a
point is roughly within one finger-width of the provided screen coordinates.

The resulting list is ordered by distance, with the nearest hit first

Note: If not tracking, the @p hit_result_list will be empty.

Note: If called on an old frame (not the latest produced by
@c ::ArSession_update the @p hit_result_list will be empty).

Note: When using the front-facing (selfie) camera, the returned hit
result list will always be empty, as the camera is not
@c #AR_TRACKING_STATE_TRACKING. Hit testing against tracked faces is not
currently supported.

Note: In ARCore 1.24.0 or later on supported devices, if the
@c ::ArDepthMode is enabled by calling @c ::ArConfig_setDepthMode the
@p hit_result_list includes @c ::ArDepthPoint values that are sampled from
the latest computed depth image.

@param[in]    session         The ARCore session.
@param[in]    frame           The current frame.
@param[in]    pixel_x         Logical X position within the view, as from an
Android UI event.
@param[in]    pixel_y         Logical Y position within the view, as from an
Android UI event.
@param[inout] hit_result_list The list to fill.  This list must have been
previously allocated using @c ::ArHitResultList_create.  If the list has
been previously used, it will first be cleared.
```

<a id="sym-1819058"></a>

## ArFrame_hitTestInstantPlacement

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4676 · prototype

```
void ArFrame_hitTestInstantPlacement(const ArSession * session,const ArFrame * frame,float pixel_x,float pixel_y,float approximate_distance_meters,ArHitResultList * hit_result_list)
```

Комментарий исходника

```
@ingroup ArFrame
Performs a ray cast that can return a result before ARCore establishes full
tracking.

The pose and apparent scale of attached objects depends on the
@c ::ArInstantPlacementPoint tracking method and the provided
@p approximate_distance_meters. A discussion of the different tracking
methods and the effects of apparent object scale are described in
@c ::ArInstantPlacementPoint.

This function will succeed only if @c ::ArInstantPlacementMode is
@c #AR_INSTANT_PLACEMENT_MODE_LOCAL_Y_UP in the ARCore session
configuration, the ARCore session tracking state is @c
#AR_TRACKING_STATE_TRACKING, and there are sufficient feature points to
track the point in screen space.

@param[in]    session         The ARCore session.
@param[in]    frame           The current frame.
@param[in]    pixel_x         Logical X position within the view, as from an
Android UI event.
@param[in]    pixel_y         Logical Y position within the view, as from an
Android UI event.
@param[in]    approximate_distance_meters The distance at which to create an
@c ::ArInstantPlacementPoint. This is only used while the tracking
method for the returned point is
@c
#AR_INSTANT_PLACEMENT_POINT_TRACKING_METHOD_SCREENSPACE_WITH_APPROXIMATE_DISTANCE.<!--NOLINT-->
@param[inout] hit_result_list The list to fill. If successful the list will
contain a single @c ::ArHitResult, otherwise it will be cleared. The
@c ::ArHitResult will have a trackable of type @c
::ArInstantPlacementPoint. The list must have been previously allocated
using @c ::ArHitResultList_create.
```

<a id="sym-1819059"></a>

## ArFrame_hitTestRay

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4696 · prototype

```
void ArFrame_hitTestRay(const ArSession * session,const ArFrame * frame,const float * ray_origin_3,const float * ray_direction_3,ArHitResultList * hit_result_list)
```

Комментарий исходника

```
@ingroup ArFrame
Similar to @c ::ArFrame_hitTest, but takes an arbitrary ray in world space
coordinates instead of a screen space point.

@param[in]    session         The ARCore session.
@param[in]    frame           The current frame.
@param[in]    ray_origin_3    A pointer to float[3] array containing ray
origin in world space coordinates.
@param[in]    ray_direction_3 A pointer to float[3] array containing ray
direction in world space coordinates. Does not have to be normalized.
@param[inout] hit_result_list The list to fill.  This list must have been
previously allocated using @c ::ArHitResultList_create.  If the list has
been previously used, it will first be cleared.
```

<a id="sym-1819060"></a>

## ArFrame_getLightEstimate

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4709 · prototype

```
void ArFrame_getLightEstimate(const ArSession * session,const ArFrame * frame,ArLightEstimate * out_light_estimate)
```

Комментарий исходника

```
@ingroup ArFrame
Gets the current @c ::ArLightEstimate, if Lighting Estimation is enabled.

@param[in]    session            The ARCore session.
@param[in]    frame              The current frame.
@param[inout] out_light_estimate The @c ::ArLightEstimate to fill. This
object must have been previously created with @c ::ArLightEstimate_create.
```

<a id="sym-1819061"></a>

## ArFrame_acquirePointCloud

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4731 · prototype

```
ArStatus ArFrame_acquirePointCloud(const ArSession * session,const ArFrame * frame,ArPointCloud ** out_point_cloud)
```

Комментарий исходника

```
@ingroup ArFrame
Acquires the current set of estimated 3d points attached to real-world
geometry. A matching call to @c ::ArPointCloud_release must be made when the
application is done accessing the Point Cloud.

Note: This information is for visualization and debugging purposes only. Its
characteristics and format are subject to change in subsequent versions of
the API.

@param[in]  session         The ARCore session.
@param[in]  frame           The current frame.
@param[out] out_point_cloud Pointer to an @c ::ArPointCloud* receive the
address of the Point Cloud.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_DEADLINE_EXCEEDED if @p frame is not the latest frame from
by @c ::ArSession_update.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many Point Clouds are currently
held.
```

<a id="sym-1819062"></a>

## ArFrame_acquireCamera

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4739 · prototype

```
void ArFrame_acquireCamera(const ArSession * session,const ArFrame * frame,ArCamera ** out_camera)
```

Комментарий исходника

```
@ingroup ArFrame
Returns the camera object for the session. Note that this Camera instance is
long-lived so the same instance is returned regardless of the frame object
this function was called on.
```

<a id="sym-1819063"></a>

## ArFrame_acquireImageMetadata

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4755 · prototype

```
ArStatus ArFrame_acquireImageMetadata(const ArSession * session,const ArFrame * frame,ArImageMetadata ** out_metadata)
```

Комментарий исходника

```
@ingroup ArFrame
Gets the camera metadata for the current camera image.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_DEADLINE_EXCEEDED if @p frame is not the latest frame from
by @c ::ArSession_update.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many metadata objects are currently
held.
- @c #AR_ERROR_NOT_YET_AVAILABLE if the camera failed to produce metadata
for
the given frame. Note: this commonly happens for few frames right
after @c ::ArSession_resume due to the camera stack bringup.
```

<a id="sym-1819064"></a>

## ArFrame_acquireCameraImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4772 · prototype

```
ArStatus ArFrame_acquireCameraImage(ArSession * session,ArFrame * frame,ArImage ** out_image)
```

Комментарий исходника

```
@ingroup ArFrame
Returns the CPU image for the current frame.
Caller is responsible for later releasing the image with
@c ::ArImage_release. Not supported on all devices (see
https://developers.google.com/ar/devices). Return values:
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT - one more input arguments are invalid.
- @c #AR_ERROR_DEADLINE_EXCEEDED - the input frame is not the current frame.
- @c #AR_ERROR_RESOURCE_EXHAUSTED - the caller app has exceeded maximum
number of images that it can hold without releasing.
- @c #AR_ERROR_NOT_YET_AVAILABLE - image with the timestamp of the input
frame was not found within a bounded amount of time, or the camera failed
to produce the image
```

<a id="sym-1819065"></a>

## ArFrame_getUpdatedAnchors

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4785 · prototype

```
void ArFrame_getUpdatedAnchors(const ArSession * session,const ArFrame * frame,ArAnchorList * out_anchor_list)
```

Комментарий исходника

```
@ingroup ArFrame
Gets the set of anchors that were changed by the @c ::ArSession_update that
produced this Frame.

@param[in]    session            The ARCore session
@param[in]    frame              The current frame.
@param[inout] out_anchor_list The list to fill.  This list must have already
been allocated with @c ::ArAnchorList_create.  If previously used, the
list is cleared first.
```

<a id="sym-1819066"></a>

## ArFrame_getUpdatedTrackables

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4800 · prototype

```
void ArFrame_getUpdatedTrackables(const ArSession * session,const ArFrame * frame,ArTrackableType filter_type,ArTrackableList * out_trackable_list)
```

Комментарий исходника

```
@ingroup ArFrame
Gets the set of trackables of a particular type that were changed by the
@c ::ArSession_update call that produced this Frame.

@param[in]    session            The ARCore session
@param[in]    frame              The current frame.
@param[in]    filter_type        The type(s) of trackables to return.  See
@c ::ArTrackableType for legal values.
@param[inout] out_trackable_list The list to fill.  This list must have
already been allocated with @c ::ArTrackableList_create.  If previously
used, the list is cleared first.
```

<a id="sym-1819067"></a>

## ArFrame_getUpdatedTrackData

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4822 · prototype

```
void ArFrame_getUpdatedTrackData(const ArSession * session,const ArFrame * frame,const uint8_t * track_id_uuid_16,ArTrackDataList * out_track_data_list)
```

Комментарий исходника

```
@ingroup ArFrame
Gets the set of data recorded to the given track available during playback
on this @c ::ArFrame. If frames are skipped during playback, which can
happen when the device is under load, played back track data will be
attached to a later frame in order.

Note, currently playback continues internally while the session is paused.
Track data from frames that were processed while the session was
paused will be discarded.

@param[in]    session            The ARCore session
@param[in]    frame              The current frame
@param[in]    track_id_uuid_16   The track ID as UUID as a byte
array of 16 bytes in size
@param[inout] out_track_data_list The list to fill. This list must have
already been allocated with @c ::ArTrackDataList_create. If previously
used, the list will first be cleared
```

<a id="sym-1819068"></a>

## ArTrackData_getFrameTimestamp

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4839 · prototype

```
void ArTrackData_getFrameTimestamp(const ArSession * session,const ArTrackData * track_data,int64_t * out_timestamp_ns)
```

Комментарий исходника

```
@ingroup ArTrackData
Retrieves the timestamp in nanoseconds of the frame the given
@c ::ArTrackData was recorded on. This timestamp is equal to the result of
@c ::ArFrame_getTimestamp on the frame during which the track data was
written.

@param[in]    session            The ARCore session
@param[in]    track_data         The @c ::ArTrackData to pull the timestamp
from
@param[inout] out_timestamp_ns   The @c int64_t timestamp value to be set
```

<a id="sym-1819069"></a>

## ArTrackData_getData

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4856 · prototype

```
void ArTrackData_getData(const ArSession * session,const ArTrackData * track_data,const uint8_t ** out_data,int32_t * out_size)
```

Комментарий исходника

```
@ingroup ArTrackData
Retrieves the @c ::ArTrackData byte data that was recorded by
@c ::ArFrame_recordTrackData.

The pointer returned by this function is valid until
@c ::ArTrackData_release is called.

@param[in]    session            The ARCore session
@param[in]    track_data         The @c ::ArTrackData to pull the data from
@param[inout] out_data           The pointer to the @c ::ArTrackDataList
byte data being populated. Will point to an empty list if no data present
@param[inout] out_size           The number of bytes that were populated in
@p out_data, 0 if list is empty
```

<a id="sym-1819070"></a>

## ArTrackData_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4868 · prototype

```
void ArTrackData_release(ArTrackData * track_data)
```

Комментарий исходника

```
@ingroup ArTrackData
Releases a reference to a @c ::ArTrackData. Acquire a @c ::ArTrackData with
@c ::ArTrackDataList_acquireItem.

This function may safely be called with @c NULL - it will do nothing.

@param[inout] track_data      The @c ::ArTrackData being released
```

<a id="sym-1819071"></a>

## ArTrackDataList_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4877 · prototype

```
void ArTrackDataList_create(const ArSession * session,ArTrackDataList ** out_track_data_list)
```

Комментарий исходника

```
@ingroup ArTrackData
Creates an @c ::ArTrackDataList object.

@param[in]    session             The ARCore session
@param[inout] out_track_data_list The pointer to the list to be initialized
```

<a id="sym-1819072"></a>

## ArTrackDataList_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4885 · prototype

```
void ArTrackDataList_destroy(ArTrackDataList * track_data_list)
```

Комментарий исходника

```
@ingroup ArTrackData
Releases the memory used by the @c ::ArTrackData list object

@param[inout] track_data_list The pointer to the @c ::ArTrackDataList
memory being released
```

<a id="sym-1819073"></a>

## ArTrackDataList_getSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4894 · prototype

```
void ArTrackDataList_getSize(const ArSession * session,const ArTrackDataList * track_data_list,int32_t * out_size)
```

Комментарий исходника

```
@ingroup ArTrackData
Retrieves the number of @c ::ArTrackData elements in the list.

@param[in]    session             The ARCore session.
@param[in]    track_data_list     The list being checked for size
@param[inout] out_size            The size of the list, 0 if
@p track_data_list is empty
```

<a id="sym-1819074"></a>

## ArTrackDataList_acquireItem

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4907 · prototype

```
void ArTrackDataList_acquireItem(const ArSession * session,const ArTrackDataList * track_data_list,int32_t index,ArTrackData ** out_track_data)
```

Комментарий исходника

```
@ingroup ArTrackData
Acquires a reference to an indexed entry in the list.  This call must
eventually be matched with a call to @c ::ArTrackData_release.

@param[in]    session             The ARCore session
@param[in]    track_data_list     The list being queried
@param[in]    index               The index of the list
@param[inout] out_track_data      The pointer to the @c ::ArTrackData
acquired at the given index in the list
```

<a id="sym-1819075"></a>

## ArFrame_acquireDepthImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 4977 · prototype

```
ArStatus ArFrame_acquireDepthImage(const ArSession * session,const ArFrame * frame,ArImage ** out_depth_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire a depth image that corresponds to the current frame.

The depth image has a single 16-bit plane at index 0, stored in
little-endian format. Each pixel contains the distance in millimeters along
the camera principal axis. Currently, the three most significant bits are
always set to 000. The remaining thirteen bits express values from 0 to
8191, representing depth in millimeters. To extract distance from a depth
map, see <a
href="https://developers.google.com/ar/develop/c/depth/developer-guide#extract-distance">the
Depth API developer guide</a>.

The actual size of the depth image depends on the device and its display
aspect ratio. The size of the depth image is typically around 160x120
pixels, with higher resolutions up to 640x480 on some devices. These sizes
may change in the future. The outputs of
@c ::ArFrame_acquireDepthImage, @c ::ArFrame_acquireRawDepthImage and
@c ::ArFrame_acquireRawDepthConfidenceImage will all have the exact same
size.

Optimal depth accuracy is achieved between 500 millimeters (50 centimeters)
and 5000 millimeters (5 meters) from the camera. Error increases
quadratically as distance from the camera increases.

Depth is estimated using data from the world-facing cameras, user motion,
and hardware depth sensors such as a time-of-flight sensor (or ToF sensor)
if available. As the user moves their device through the environment, 3D
depth data is collected and cached which improves the quality of subsequent
depth images and reducing the error introduced by camera distance.

If an up-to-date depth image isn't ready for the current frame, the most
recent depth image available from an earlier frame will be returned instead.
This is expected only to occur on compute-constrained devices. An up-to-date
depth image should typically become available again within a few frames.

The image must be released with @c ::ArImage_release once it is no
longer needed.

@param[in]  session                The ARCore session.
@param[in]  frame                  The current frame.
@param[out] out_depth_image        On successful return, this is filled out
with a pointer to an @c ::ArImage. On error return, this is filled out
with @c nullptr.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the session, frame, or depth image
arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if the number of observed camera frames is
not yet sufficient for depth estimation; or depth estimation was not
possible due to poor lighting, camera occlusion, or insufficient motion
observed.
- @c #AR_ERROR_NOT_TRACKING The session is not in the
@c #AR_TRACKING_STATE_TRACKING state, which is required to acquire depth
images.
- @c #AR_ERROR_ILLEGAL_STATE if a supported depth mode was not enabled in
Session configuration.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of depth images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided Frame is not the current
one.

@deprecated Deprecated in release 1.31.0. Please use
@c ::ArFrame_acquireDepthImage16Bits instead, which expands the depth range
from 8191mm to 65535mm. This deprecated version may be slower than
@c ::ArFrame_acquireDepthImage16Bits due to the clearing of the top 3 bits
per pixel.
```

<a id="sym-1819076"></a>

## ArFrame_acquireDepthImage16Bits

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5056 · prototype

```
ArStatus ArFrame_acquireDepthImage16Bits(const ArSession * session,const ArFrame * frame,ArImage ** out_depth_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire a depth image that corresponds to the current frame.

The depth image has format <a
href="https://developer.android.com/reference/android/hardware/HardwareBuffer#D_16">
HardwareBuffer.D_16</a>, which is a single 16-bit plane at index 0,
stored in little-endian format. Each pixel contains the distance in
millimeters along the camera principal axis, with the representable depth
range between 0 millimeters and 65535 millimeters, or about 65 meters.

To extract distance from a depth map, see <a
href="https://developers.google.com/ar/develop/c/depth/developer-guide#extract-distance">the
Depth API developer guide</a>.

The actual size of the depth image depends on the device and its display
aspect ratio. The size of the depth image is typically around 160x120
pixels, with higher resolutions up to 640x480 on some devices. These sizes
may change in the future. The outputs of
@c ::ArFrame_acquireDepthImage16Bits,
@c ::ArFrame_acquireRawDepthImage16Bits and
@c ::ArFrame_acquireRawDepthConfidenceImage will all have the exact same
size.

Optimal depth accuracy is achieved between 500 millimeters (50 centimeters)
and 15000 millimeters (15 meters) from the camera, with depth reliably
observed up to 25000 millimeters (25 meters). Error increases quadratically
as distance from the camera increases.

Depth is estimated using data from the world-facing cameras, user motion,
and hardware depth sensors such as a time-of-flight sensor (or ToF sensor)
if available. As the user moves their device through the environment, 3D
depth data is collected and cached which improves the quality of subsequent
depth images and reducing the error introduced by camera distance.

If an up-to-date depth image isn't ready for the current frame, the most
recent depth image available from an earlier frame will be returned instead.
This is expected only to occur on compute-constrained devices. An up-to-date
depth image should typically become available again within a few frames.

When the Geospatial API and the Depth API are enabled, output images
from the Depth API will include terrain and building geometry when in a
location with VPS coverage. See the <a
href="https://developers.google.com/ar/develop/c/depth/geospatial-depth">Geospatial
Depth Developer Guide</a> for more information.

The image must be released with @c ::ArImage_release once it is no
longer needed.

@param[in]  session                The ARCore session.
@param[in]  frame                  The current frame.
@param[out] out_depth_image        On successful return, this is filled out
with a pointer to an @c ::ArImage. On error return, this is filled out
with @c nullptr.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the session, frame, or depth image
arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if the number of observed camera frames is
not yet sufficient for depth estimation; or depth estimation was not
possible due to poor lighting, camera occlusion, or insufficient motion
observed.
- @c #AR_ERROR_NOT_TRACKING The session is not in the
@c #AR_TRACKING_STATE_TRACKING state, which is required to acquire depth
images.
- @c #AR_ERROR_ILLEGAL_STATE if a supported depth mode was not enabled in
Session configuration.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of depth images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided Frame is not the current
one.
```

<a id="sym-1819077"></a>

## ArFrame_acquireRawDepthImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5140 · prototype

```
ArStatus ArFrame_acquireRawDepthImage(const ArSession * session,const ArFrame * frame,ArImage ** out_depth_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire a "raw", mostly unfiltered, depth image that corresponds
to the current frame.

The raw depth image is sparse and does not provide valid depth for all
pixels. Pixels without a valid depth estimate have a pixel value of 0 and a
corresponding confidence value of 0 (see
@c ::ArFrame_acquireRawDepthConfidenceImage).

The depth image has a single 16-bit plane at index 0, stored in
little-endian format. Each pixel contains the distance in millimeters along
the camera principal axis. Currently, the three most significant bits are
always set to 000. The remaining thirteen bits express values from 0 to
8191, representing depth in millimeters. To extract distance from a depth
map, see <a
href="https://developers.google.com/ar/develop/c/depth/developer-guide#extract-distance">the
Depth API developer guide</a>.

The actual size of the depth image depends on the device and its display
aspect ratio. The size of the depth image is typically around 160x120
pixels, with higher resolutions up to 640x480 on some devices. These sizes
may change in the future. The outputs of
@c ::ArFrame_acquireDepthImage, @c ::ArFrame_acquireRawDepthImage and
@c ::ArFrame_acquireRawDepthConfidenceImage will all have the exact same
size.

Optimal depth accuracy occurs between 500 millimeters (50 centimeters) and
5000 millimeters (5 meters) from the camera. Error increases quadratically
as distance from the camera increases.

Depth is primarily estimated using data from the motion of world-facing
cameras. As the user moves their device through the environment, 3D depth
data is collected and cached, improving the quality of subsequent depth
images and reducing the error introduced by camera distance. Depth accuracy
and robustness improves if the device has a hardware depth sensor, such as a
time-of-flight (ToF) camera.

Not every raw depth image contains a new depth estimate. Typically there is
about 10 updates to the raw depth data per second. The depth images between
those updates are a 3D reprojection which transforms each depth pixel into a
3D point in space and renders those 3D points into a new raw depth image
based on the current camera pose. This effectively transforms raw depth
image data from a previous frame to account for device movement since the
depth data was calculated. For some applications it may be important to know
whether the raw depth image contains new depth data or is a 3D reprojection
(for example, to reduce the runtime cost of 3D reconstruction). To do that,
compare the current raw depth image timestamp, obtained via @c
::ArImage_getTimestamp, with the previously recorded raw depth image
timestamp. If they are different, the depth image contains new information.

The image must be released via @c ::ArImage_release once it is no longer
needed.

@param[in]  session                The ARCore session.
@param[in]  frame                  The current frame.
@param[out] out_depth_image        On successful return, this is filled out
with a pointer to an @c ::ArImage. On error return, this is filled out
filled out with @c nullptr.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the session, frame, or depth image
arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if the number of observed camera frames is
not yet sufficient for depth estimation; or depth estimation was not
possible due to poor lighting, camera occlusion, or insufficient motion
observed.
- @c #AR_ERROR_NOT_TRACKING The session is not in the
@c #AR_TRACKING_STATE_TRACKING state, which is required to acquire depth
images.
- @c #AR_ERROR_ILLEGAL_STATE if a supported depth mode was not enabled in
Session configuration.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of depth images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided @c ::ArFrame is not the
current one.

@deprecated Deprecated in release 1.31.0. Please use
@c ::ArFrame_acquireRawDepthImage16Bits instead, which expands the depth
range from 8191mm to 65535mm. This deprecated version may be slower than
@c ::ArFrame_acquireRawDepthImage16Bits due to the clearing of the top 3
bits per pixel.
```

<a id="sym-1819078"></a>

## ArFrame_acquireRawDepthImage16Bits

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5234 · prototype

```
ArStatus ArFrame_acquireRawDepthImage16Bits(const ArSession * session,const ArFrame * frame,ArImage ** out_depth_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire a "raw", mostly unfiltered, depth image that corresponds
to the current frame.

The raw depth image is sparse and does not provide valid depth for all
pixels. Pixels without a valid depth estimate have a pixel value of 0 and a
corresponding confidence value of 0 (see
@c ::ArFrame_acquireRawDepthConfidenceImage).

The depth image has format <a
href="https://developer.android.com/reference/android/hardware/HardwareBuffer#D_16">
HardwareBuffer.D_16</a>, which is a single 16-bit plane at index 0,
stored in little-endian format. Each pixel contains the distance in
millimeters along the camera principal axis, with the representable depth
range between 0 millimeters and 65535 millimeters, or about 65 meters.

To extract distance from a depth map, see <a
href="https://developers.google.com/ar/develop/c/depth/developer-guide#extract-distance">the
Depth API developer guide</a>.

The actual size of the depth image depends on the device and its display
aspect ratio. The size of the depth image is typically around 160x120
pixels, with higher resolutions up to 640x480 on some devices. These sizes
may change in the future. The outputs of
@c ::ArFrame_acquireDepthImage16Bits,
@c ::ArFrame_acquireRawDepthImage16Bits and
@c ::ArFrame_acquireRawDepthConfidenceImage will all have the exact same
size.

Optimal depth accuracy is achieved between 500 millimeters (50 centimeters)
and 15000 millimeters (15 meters) from the camera, with depth reliably
observed up to 25000 millimeters (25 meters). Error increases quadratically
as distance from the camera increases.

Depth is primarily estimated using data from the motion of world-facing
cameras. As the user moves their device through the environment, 3D depth
data is collected and cached, improving the quality of subsequent depth
images and reducing the error introduced by camera distance. Depth accuracy
and robustness improves if the device has a hardware depth sensor, such as a
time-of-flight (ToF) camera.

Not every raw depth image contains a new depth estimate. Typically there are
about 10 updates to the raw depth data per second. The depth images between
those updates are a 3D reprojection which transforms each depth pixel into a
3D point in space and renders those 3D points into a new raw depth image
based on the current camera pose. This effectively transforms raw depth
image data from a previous frame to account for device movement since the
depth data was calculated. For some applications it may be important to know
whether the raw depth image contains new depth data or is a 3D reprojection
(for example, to reduce the runtime cost of 3D reconstruction). To do that,
compare the current raw depth image timestamp, obtained via @c
::ArImage_getTimestamp, with the previously recorded raw depth image
timestamp. If they are different, the depth image contains new information.

When the Geospatial API and the Depth API are enabled, output images
from the Depth API will include terrain and building geometry when in a
location with VPS coverage. See the <a
href="https://developers.google.com/ar/develop/c/depth/geospatial-depth">Geospatial
Depth Developer Guide</a> for more information.

The image must be released via @c ::ArImage_release once it is no longer
needed.

@param[in]  session                The ARCore session.
@param[in]  frame                  The current frame.
@param[out] out_depth_image        On successful return, this is filled out
with a pointer to an @c ::ArImage. On error return, this is filled out
filled out with @c nullptr.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the session, frame, or depth image
arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if the number of observed camera frames is
not yet sufficient for depth estimation; or depth estimation was not
possible due to poor lighting, camera occlusion, or insufficient motion
observed.
- @c #AR_ERROR_NOT_TRACKING The session is not in the
@c #AR_TRACKING_STATE_TRACKING state, which is required to acquire depth
images.
- @c #AR_ERROR_ILLEGAL_STATE if a supported depth mode was not enabled in
Session configuration.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of depth images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided @c ::ArFrame is not the
current one.
```

<a id="sym-1819079"></a>

## ArFrame_acquireRawDepthConfidenceImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5290 · prototype

```
ArStatus ArFrame_acquireRawDepthConfidenceImage(const ArSession * session,const ArFrame * frame,ArImage ** out_confidence_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire the confidence image corresponding to the raw depth
image of the current frame.

The image must be released via @c ::ArImage_release once it is no longer
needed.

Each pixel is an 8-bit unsigned integer representing the estimated
confidence of the corresponding pixel in the raw depth image. The confidence
value is between 0 and 255, inclusive, with 0 representing the lowest
confidence and 255 representing the highest confidence in the measured depth
value. Pixels without a valid depth estimate have a confidence value of 0
and a corresponding depth value of 0 (see @c
::ArFrame_acquireRawDepthImage16Bits).

The scaling of confidence values is linear and continuous within this range.
Expect to see confidence values represented across the full range of 0 to
255, with values increasing as better observations are made of each
location.  If an application requires filtering out low-confidence pixels,
removing depth pixels below a confidence threshold of half confidence (128)
tends to work well.

The actual size of the depth image depends on the device and its display
aspect ratio. The size of the depth image is typically around 160x120
pixels, with higher resolutions up to 640x480 on some devices. These sizes
may change in the future. The outputs of
@c ::ArFrame_acquireDepthImage16Bits,
@c ::ArFrame_acquireRawDepthImage16Bits and
@c ::ArFrame_acquireRawDepthConfidenceImage will all have the exact same
size.

@param[in]  session                The ARCore session.
@param[in]  frame                  The current frame.
@param[out] out_confidence_image   On successful return, this is filled out
with a pointer to an @c ::ArImage. On error return, this is filled out
filled out with @c nullptr.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the session, frame, or depth image
arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if the number of observed camera frames is
not yet sufficient for depth estimation; or depth estimation was not
possible due to poor lighting, camera occlusion, or insufficient motion
observed.
- @c #AR_ERROR_NOT_TRACKING The session is not in the
@c #AR_TRACKING_STATE_TRACKING state, which is required to acquire depth
images.
- @c #AR_ERROR_ILLEGAL_STATE if a supported depth mode was not enabled in
Session configuration.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of depth images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided @c ::ArFrame is not the
current one.
```

<a id="sym-1819080"></a>

## ArFrame_acquireSemanticImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5327 · prototype

```
ArStatus ArFrame_acquireSemanticImage(const ArSession * session,const ArFrame * frame,ArImage ** out_semantic_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire the semantic image corresponding to the current frame.
Each pixel in the image is an 8-bit unsigned integer representing a semantic
class label: see @c ::ArSemanticLabel for a list of pixel labels and the
<a href="https://developers.google.com/ar/develop/c/scene-semantics">Scene
Semantics Developer Guide</a> for more information.

The image must be released via @c ::ArImage_release once it is no longer
needed.

In order to obtain a valid result from this function, you must set the
session's @c ::ArSemanticMode to @c #AR_SEMANTIC_MODE_ENABLED. Use
@c ::ArSession_isSemanticModeSupported to query for support for Scene
Semantics.

The width of the semantic image is currently 256 pixels. The height of the
image depends on the device and will match its display aspect ratio.

@param[in]  session                The ARCore session.
@param[in]  frame                  The current frame.
@param[out] out_semantic_image     On successful return, this is filled out
with a pointer to an @c ::ArImage formatted as UINT8, where each pixel
denotes the semantic class. On error return, this is filled out
with @c NULL.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the @p session, @p frame, or
@p out_semantic_image arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if no semantic image is available
that corresponds to the frame.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided @c ::ArFrame is not the
current one.
```

<a id="sym-1819081"></a>

## ArFrame_acquireSemanticConfidenceImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5368 · prototype

```
ArStatus ArFrame_acquireSemanticConfidenceImage(const ArSession * session,const ArFrame * frame,ArImage ** out_semantic_confidence_image)
```

Комментарий исходника

```
@ingroup ArFrame
Attempts to acquire the semantic confidence image corresponding to the
current frame. Each pixel is an 8-bit integer representing the estimated
confidence of the corresponding pixel in the semantic image. See the
<a href="https://developers.google.com/ar/develop/c/scene-semantics">Scene
Semantics Developer Guide</a> for more information.

The confidence value is between 0 and 255, inclusive, with 0 representing
the lowest confidence and 255 representing the highest confidence in the
semantic class prediction (see @c ::ArFrame_acquireSemanticImage).

The image must be released via @c ::ArImage_release once it is no longer
needed.

In order to obtain a valid result from this function, you must set the
session's @c ::ArSemanticMode to @c #AR_SEMANTIC_MODE_ENABLED. Use
@c ::ArSession_isSemanticModeSupported to query for support for Scene
Semantics.

The size of the semantic confidence image is the same size as the image
obtained by @c ::ArFrame_acquireSemanticImage.

@param[in]  session                          The ARCore session.
@param[in]  frame                            The current frame.
@param[out] out_semantic_confidence_image    On successful return, this is
filled out with a pointer to an @c ::ArImage, where each pixel denotes the
confidence corresponding to the semantic label. On error return, this is
filled out with @c nullptr.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if the @p session, @p frame, or
@p out_semantic_confidence_image arguments are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if no semantic image is available
that corresponds to the frame.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if the caller app has exceeded maximum
number of images that it can hold without releasing.
- @c #AR_ERROR_DEADLINE_EXCEEDED if the provided @c ::ArFrame is not the
current one.
```

<a id="sym-1819082"></a>

## ArFrame_getSemanticLabelFraction

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5395 · prototype

```
ArStatus ArFrame_getSemanticLabelFraction(const ArSession * session,const ArFrame * frame,ArSemanticLabel query_label,float * out_fraction)
```

Комментарий исходника

```
@ingroup ArFrame
Retrieves the fraction of the most recent semantics frame that are @p
query_label.

Queries the semantic image provided by @c ::ArFrame_acquireSemanticImage for
pixels labeled by @p query_label. This call is more efficient than
retrieving the @c ArImage and performing a pixel-wise search for the
detected labels.

@param[in]  session                          The ARCore session.
@param[in]  frame                            The current frame.
@param[in]  query_label                      The label to search for within
the semantic image for this frame.
@param[out] out_fraction                     The fraction of pixels in the
most recent semantic image that contain the query label.  This value is in
the range 0 to 1.  If no pixels are present with that label, or if an
invalid label is provided, this call returns 0.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT if @p session, @p frame, or @p query_label
are invalid.
- @c #AR_ERROR_NOT_YET_AVAILABLE if no semantic image has been generated
yet.
```

<a id="sym-1819083"></a>

## ArFrame_getHardwareBuffer

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5427 · prototype

```
ArStatus ArFrame_getHardwareBuffer(const ArSession * session,const ArFrame * frame,void ** out_hardware_buffer)
```

Комментарий исходника

```
@ingroup ArFrame
Gets the <a
href="https://developer.android.com/ndk/reference/group/a-hardware-buffer">@c
AHardwareBuffer </a> for this frame. See <a
href="https://developers.google.com/ar/develop/c/vulkan">Vulkan Rendering
developer guide</a> for more information.

The result in @p out_hardware_buffer is
only valid when a configuration is active that uses @c
#AR_TEXTURE_UPDATE_MODE_EXPOSE_HARDWARE_BUFFER.

This hardware buffer is only guaranteed to be valid until the next call to
@c ::ArSession_update(). If you want to use the hardware buffer beyond that,
such as for rendering, you must call <a
href="https://developer.android.com/ndk/reference/group/a-hardware-buffer#ahardwarebuffer_acquire">@c
AHardwareBuffer_acquire </a> and then call <a
href="https://developer.android.com/ndk/reference/group/a-hardware-buffer#ahardwarebuffer_release">@c
AHardwareBuffer_release </a> after your rendering is complete.

@param[in]    session  The ARCore session.
@param[in]    frame    The current frame.
@param[out]   out_hardware_buffer The destination @c AHardwareBuffer
representing a memory chunk of a camera image.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT - one or more input arguments are invalid.
- @c #AR_ERROR_DEADLINE_EXCEEDED - the input frame is not the current frame.
- @c #AR_ERROR_NOT_YET_AVAILABLE - the camera failed to produce the image.
```

<a id="sym-1819084"></a>

## ArFrame_getCameraTextureName

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5441 · prototype

```
void ArFrame_getCameraTextureName(const ArSession * session,const ArFrame * frame,uint32_t * out_texture_id)
```

Комментарий исходника

```
@ingroup ArFrame
Returns the OpenGL ES camera texture name (ID) associated with this frame.
This is guaranteed to be one of the texture names previously set via
@c ::ArSession_setCameraTextureNames or @c ::ArSession_setCameraTextureName.
Texture names (IDs) are returned in a round robin fashion in sequential
frames.

@param[in]   session         The ARCore session.
@param[in]   frame           The current frame.
@param[out]  out_texture_id  Where to store the texture name (ID).
```

<a id="sym-1819085"></a>

## ArMesh_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5450 · prototype

```
void ArMesh_release(ArMesh * mesh)
```

Комментарий исходника

```
@ingroup ArMesh
Releases a reference to the Mesh.
This must match a call to @c ::ArStreetscapeGeometry_acquireMesh.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819086"></a>

## ArMesh_getVertexListSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5458 · prototype

```
void ArMesh_getVertexListSize(const ArSession * session,const ArMesh * mesh,int32_t * out_num_vertices)
```

Комментарий исходника

```
@ingroup ArMesh
Retrieves the number of vertices in this mesh.

@param[in]  session                   The ARCore session.
@param[in]  mesh                      The mesh object to query.
@param[out] out_num_vertices          The number of vertices in this mesh.
```

<a id="sym-1819087"></a>

## ArMesh_getVertexList

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5474 · prototype

```
void ArMesh_getVertexList(const ArSession * session,const ArMesh * mesh,const float ** out_vertex_positions_xyz)
```

Комментарий исходника

```
@ingroup ArMesh
Retrieves the vertex coordinate data for this mesh. Each vertex is three
@c float values, stored in XYZ order. The total number of @c float values in
@p out_vertex_positions_xyz is 3 * @c ::ArMesh_getVertexListSize.

The array returned in @p out_vertex_positions_xyz will only remain valid as
long as @p mesh is valid.

@param[in]  session                   The ARCore session.
@param[in]  mesh                      The mesh object to query.
@param[out] out_vertex_positions_xyz  Where to store the vertex positions
positions.
```

<a id="sym-1819088"></a>

## ArMesh_getIndexListSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5492 · prototype

```
void ArMesh_getIndexListSize(const ArSession * session,const ArMesh * mesh,int32_t * out_num_indices)
```

Комментарий исходника

```
@ingroup ArMesh
Retrieves the number of triangle indices (represented by @c
::ArMesh_getIndexList) in this mesh. The indices should always be used as a
triangle list, with three indices per triangle. The result can be passed as
the @c indices parameter to <a
href="https://registry.khronos.org/OpenGL-Refpages/es3.0/html/glDrawElements.xhtml">@c
glDrawElements </a> or copied into a buffer bound via <a
href="https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDrawIndexed.html">@c
vkCmdDrawIndexed </a>.

@param[in]  session                The ARCore session.
@param[in]  mesh                   The mesh object to query.
@param[out] out_num_indices        The number of indices in this mesh. This
will always be a multiple of 3.
```

<a id="sym-1819089"></a>

## ArMesh_getIndexList

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5510 · prototype

```
void ArMesh_getIndexList(const ArSession * session,const ArMesh * mesh,const uint32_t ** out_indices)
```

Комментарий исходника

```
@ingroup ArMesh
Retrieves the triangle data for this mesh in an array of length @c
::ArMesh_getIndexListSize. Each face is a triplet of indices into the
vertices array. The indices should always be used as a triangle list, with
three indices per triangle. The result can be passed as the "indices"
parameter to @c glDrawElements or copied into a buffer bound via
@c vkCmdBindIndexBuffer.

@param[in]  session                The ARCore session.
@param[in]  mesh                   The mesh object to query.
@param[out] out_indices            Where to store the concatenated indices
of mesh vertices that correspond to each
face.  This length is @c out_num_indices
from @c ::ArMesh_getIndexListSize().
```

<a id="sym-1819090"></a>

## ArPointCloud_getNumberOfPoints

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5519 · prototype

```
void ArPointCloud_getNumberOfPoints(const ArSession * session,const ArPointCloud * point_cloud,int32_t * out_number_of_points)
```

Комментарий исходника

```
@ingroup ArPointCloud
Retrieves the number of points in the Point Cloud.
```

<a id="sym-1819091"></a>

## ArPointCloud_getData

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5541 · prototype

```
void ArPointCloud_getData(const ArSession * session,const ArPointCloud * point_cloud,const float ** out_point_cloud_data)
```

Комментарий исходника

```
@ingroup ArPointCloud
Retrieves a pointer to the Point Cloud data.

Each point is represented by four consecutive values in the array; first the
X, Y, Z position coordinates, followed by a confidence value. This is the
same format as described in <a
href="https://developer.android.com/reference/android/graphics/ImageFormat.html#DEPTH_POINT_CLOUD"
>DEPTH_POINT_CLOUD</a>.

The pointer returned by this function is valid until
@c ::ArPointCloud_release is called. If the number of points is zero, then
the value of
@p *out_point_cloud_data is undefined.

If your app needs to keep some Point Cloud data, for example to compare
Point Cloud data frame to frame, consider copying just the data points your
app needs, and then calling @c ::ArPointCloud_release to reduce the amount
of memory required.
```

<a id="sym-1819092"></a>

## ArPointCloud_getPointIds

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5563 · prototype

```
void ArPointCloud_getPointIds(const ArSession * session,const ArPointCloud * point_cloud,const int32_t ** out_point_ids)
```

Комментарий исходника

```
@ingroup ArPointCloud
Retrieves a pointer to the Point Cloud point IDs. The number of IDs is the
same as number of points, and is given by
@c ::ArPointCloud_getNumberOfPoints.

Each point has a unique identifier (within a session) that is persistent
across frames. That is, if a point from Point Cloud 1 has the same id as the
point from Point Cloud 2, then it represents the same point in space.

The pointer returned by this function is valid until
@c ::ArPointCloud_release is called. If the number of points is zero, then
the value of
@p *out_point_ids is undefined.

If your app needs to keep some Point Cloud data, for example to compare
Point Cloud data frame to frame, consider copying just the data points your
app needs, and then calling @c ::ArPointCloud_release to reduce the amount
of memory required.
```

<a id="sym-1819093"></a>

## ArPointCloud_getTimestamp

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5570 · prototype

```
void ArPointCloud_getTimestamp(const ArSession * session,const ArPointCloud * point_cloud,int64_t * out_timestamp_ns)
```

Комментарий исходника

```
@ingroup ArPointCloud
Returns the timestamp in nanoseconds when this Point Cloud was observed.
This timestamp uses the same time base as @c ::ArFrame_getTimestamp.
```

<a id="sym-1819094"></a>

## ArPointCloud_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5579 · prototype

```
void ArPointCloud_release(ArPointCloud * point_cloud)
```

Комментарий исходника

```
@ingroup ArPointCloud
Releases a reference to the Point Cloud.  This must match a call to
@c ::ArFrame_acquirePointCloud.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819095"></a>

## ArImageMetadata_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5588 · prototype

```
void ArImageMetadata_release(ArImageMetadata * metadata)
```

Комментарий исходника

```
@ingroup ArImageMetadata
Releases a reference to the metadata.  This must match a call to
@c ::ArFrame_acquireImageMetadata.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819096"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5592 · function

```
AR_DEFINE_ENUM(ArImageFormat)
```

Текст тела в диапазоне Ctags · строки 5592–5626

```
5595 Строка реализации — AR_IMAGE_FORMAT_INVALID = 0,
5602 Строка реализации — AR_IMAGE_FORMAT_YUV_420_888 = 0x23,
5608 Строка реализации — AR_IMAGE_FORMAT_DEPTH16 = 0x44363159,
5615 Строка реализации — AR_IMAGE_FORMAT_D_16 = 0x00000030,
5620 Строка реализации — AR_IMAGE_FORMAT_Y8 = 0x20203859,
5625 Строка реализации — AR_IMAGE_FORMAT_RGBA_FP16 = 0x16,
```

<a id="sym-1819097"></a>

## ArImage_getWidth

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5634 · prototype

```
void ArImage_getWidth(const ArSession * session,const ArImage * image,int32_t * out_width)
```

Комментарий исходника

```
@ingroup ArImage
Gets the width of the input @c ::ArImage.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[inout] out_width              The width of the image in pixels.
```

<a id="sym-1819098"></a>

## ArImage_getHeight

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5644 · prototype

```
void ArImage_getHeight(const ArSession * session,const ArImage * image,int32_t * out_height)
```

Комментарий исходника

```
@ingroup ArImage
Gets the height of the input @c ::ArImage.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[inout] out_height             The height of the image in pixels.
```

<a id="sym-1819099"></a>

## ArImage_getTimestamp

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5660 · prototype

```
void ArImage_getTimestamp(const ArSession * session,const ArImage * image,int64_t * out_timestamp_ns)
```

Комментарий исходника

```
@ingroup ArImage
Gets the source-specific timestamp of the provided @c ::ArImage in
nanoseconds. The timestamp is normally monotonically increasing. The
timestamps for the images from different sources may have different
timebases and should not be compared with each other. The specific meaning
and timebase of the returned timestamp depends on the source providing
images.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[inout] out_timestamp_ns       The timestamp of the image in
nanoseconds.
```

<a id="sym-1819100"></a>

## ArImage_getFormat

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5671 · prototype

```
void ArImage_getFormat(const ArSession * session,const ArImage * image,ArImageFormat * out_format)
```

Комментарий исходника

```
@ingroup ArImage
Gets the image format of the provided @c ::ArImage.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[inout] out_format             The image format, one of
@c ::ArImageFormat values.
```

<a id="sym-1819101"></a>

## ArImage_getNumberOfPlanes

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5683 · prototype

```
void ArImage_getNumberOfPlanes(const ArSession * session,const ArImage * image,int32_t * out_num_planes)
```

Комментарий исходника

```
@ingroup ArImage
Gets the number of planes in the provided @c ::ArImage. The number of planes
and format of data in each plane is format dependent. Use
@c ::ArImage_getFormat to determine the format.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[inout] out_num_planes         The number of planes in the image.
```

<a id="sym-1819102"></a>

## ArImage_getPlanePixelStride

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5696 · prototype

```
void ArImage_getPlanePixelStride(const ArSession * session,const ArImage * image,int32_t plane_index,int32_t * out_pixel_stride)
```

Комментарий исходника

```
@ingroup ArImage
Gets the byte distance between the start of two consecutive pixels in
the image. The pixel stride is always greater than 0.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[in]    plane_index            The index of the plane, between 0 and
n-1, where n is number of planes for this image.
@param[inout] out_pixel_stride       The plane stride of the image in bytes.
```

<a id="sym-1819103"></a>

## ArImage_getPlaneRowStride

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5710 · prototype

```
void ArImage_getPlaneRowStride(const ArSession * session,const ArImage * image,int32_t plane_index,int32_t * out_row_stride)
```

Комментарий исходника

```
@ingroup ArImage
Gets the number of bytes between the start of two consecutive rows of pixels
in the image. The row stride is always greater than 0.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[in]    plane_index            The index of the plane, between 0 and
n-1, where n is number of planes for this image.
@param[inout] out_row_stride         The row stride of the image in bytes.
```

<a id="sym-1819104"></a>

## ArImage_getPlaneData

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5727 · prototype

```
void ArImage_getPlaneData(const ArSession * session,const ArImage * image,int32_t plane_index,const uint8_t ** out_data,int32_t * out_data_length)
```

Комментарий исходника

```
@ingroup ArImage
Gets the data pointer of the provided image for direct application access.
Note that once the @c ::ArImage data is released with @c ::ArImage_release,
the data pointer from the corresponding @c ::ArImage_getPlaneData call
becomes invalid. Do NOT use it after the @c ::ArImage is released.

@param[in]    session                The ARCore session.
@param[in]    image                  The @c ::ArImage of interest.
@param[in]    plane_index            The index of the plane, between 0 and
n-1, where n is number of planes for this image.
@param[inout] out_data               The data pointer to the image.
@param[inout] out_data_length        The length of data in bytes.
```

<a id="sym-1819105"></a>

## ArImage_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5736 · prototype

```
void ArImage_release(ArImage * image)
```

Комментарий исходника

```
@ingroup ArImage
Releases an instance of @c ::ArImage returned by
@c ::ArFrame_acquireCameraImage.
```

<a id="sym-1819106"></a>

## ArLightEstimate_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5742 · prototype

```
void ArLightEstimate_create(const ArSession * session,ArLightEstimate ** out_light_estimate)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Allocates an @c ::ArLightEstimate object.
```

<a id="sym-1819107"></a>

## ArLightEstimate_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5747 · prototype

```
void ArLightEstimate_destroy(ArLightEstimate * light_estimate)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Releases the provided @c ::ArLightEstimate object.
```

<a id="sym-1819108"></a>

## ArLightEstimate_getState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5754 · prototype

```
void ArLightEstimate_getState(const ArSession * session,const ArLightEstimate * light_estimate,ArLightEstimateState * out_light_estimate_state)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Retrieves the validity state of an @c ::ArLightEstimate.  If the resulting
value of
@p *out_light_estimate_state is not @c #AR_LIGHT_ESTIMATE_STATE_VALID, the
estimate should not be used for rendering.
```

<a id="sym-1819109"></a>

## ArLightEstimate_getPixelIntensity

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5770 · prototype

```
void ArLightEstimate_getPixelIntensity(const ArSession * session,const ArLightEstimate * light_estimate,float * out_pixel_intensity)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Retrieves the pixel intensity, in gamma color space, of the current camera
view. Values are in the range [0.0, 1.0], with zero being black and one
being white. If @c #AR_LIGHT_ESTIMATION_MODE_AMBIENT_INTENSITY mode is not
set, returns zero.

If rendering in gamma color space, divide this value by 0.466, which is
middle gray in gamma color space, and multiply against the final calculated
color after rendering. If rendering in linear space, first convert this
value to linear space by rising to the power 2.2. Normalize the result by
dividing it by 0.18 which is middle gray in linear space. Then multiply by
the final calculated color after rendering.
```

<a id="sym-1819110"></a>

## ArLightEstimate_getColorCorrection

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5803 · prototype

```
void ArLightEstimate_getColorCorrection(const ArSession * session,const ArLightEstimate * light_estimate,float * out_color_correction_4)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Gets the color correction values that are uploaded to the fragment shader.
Use the RGB scale factors (components 0-2) to match the color of the light
in the scene. Use the pixel intensity (component 3) to match the intensity
of the light in the scene. If @c #AR_LIGHT_ESTIMATION_MODE_AMBIENT_INTENSITY
mode is not set, returns all zeros.

`out_color_correction_4` components are:
- `[0]` Red channel scale factor. This value is larger or equal to zero.
- `[1]` Green channel scale factor. This value is always 1.0 as the green
channel is the reference baseline.
- `[2]` Blue channel scale factor. This value is larger or equal to zero.
- `[3]` Pixel intensity. This is the same value as the one return from
@c ::ArLightEstimate_getPixelIntensity.

The RGB scale factors can be used independently from the pixel intensity
value. They are put together for the convenience of only having to upload
one float4 to the fragment shader.

The RGB scale factors are not intended to brighten nor dim the scene.  They
are only to shift the color of the virtual object towards the color of the
light; not intensity of the light. The pixel intensity is used to match the
intensity of the light in the scene.

Color correction values are reported in gamma color space.
If rendering in gamma color space, multiply them component-wise against the
final calculated color after rendering. If rendering in linear space, first
convert the values to linear space by rising to the power 2.2. Then
multiply component-wise against the final calculated color after rendering.
```

<a id="sym-1819111"></a>

## ArLightEstimate_getTimestamp

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5815 · prototype

```
void ArLightEstimate_getTimestamp(const ArSession * session,const ArLightEstimate * light_estimate,int64_t * out_timestamp_ns)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Returns the timestamp of the given @c ::ArLightEstimate in nanoseconds.

ARCore returns a different timestamp when the underlying light estimate has
changed. Conversely, the same timestamp is returned if the light estimate
has not changed.

This timestamp uses the same time base as @c ::ArFrame_getTimestamp.
```

<a id="sym-1819112"></a>

## ArLightEstimate_getEnvironmentalHdrMainLightDirection

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5829 · prototype

```
void ArLightEstimate_getEnvironmentalHdrMainLightDirection(const ArSession * session,const ArLightEstimate * light_estimate,float * out_direction_3)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Returns the direction of the main directional light based on the inferred
Environmental HDR Lighting Estimation. If
@c #AR_LIGHT_ESTIMATION_MODE_ENVIRONMENTAL_HDR mode is not set, returns
[0.0, 1.0, 0.0], representing a light shining straight down from above.
@param[in]    session           The ARCore session.
@param[in]    light_estimate    The ArLightEstimate.
@param[out]   out_direction_3   Output lighting direction.
This array stores the normalized output lighting direction as 3 floats [x,
y, z].
```

<a id="sym-1819113"></a>

## ArLightEstimate_getEnvironmentalHdrMainLightIntensity

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5843 · prototype

```
void ArLightEstimate_getEnvironmentalHdrMainLightIntensity(const ArSession * session,const ArLightEstimate * light_estimate,float * out_intensity_3)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Returns the intensity of the main directional light based on the inferred
Environmental HDR Lighting Estimation. All return values are larger or equal
to zero. If @c #AR_LIGHT_ESTIMATION_MODE_ENVIRONMENTAL_HDR mode is not set,
returns zero for all elements of the array.
@param[in]    session           The ARCore session.
@param[in]    light_estimate    The ArLightEstimate.
@param[out]   out_intensity_3   Output lighting intensity.
This array stores the output lighting intensity as 3 floats [r, g, b].
```

<a id="sym-1819114"></a>

## ArLightEstimate_getEnvironmentalHdrAmbientSphericalHarmonics

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5860 · prototype

```
void ArLightEstimate_getEnvironmentalHdrAmbientSphericalHarmonics(const ArSession * session,const ArLightEstimate * light_estimate,float * out_coefficients_27)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Gets the spherical harmonics coefficients for the ambient illumination based
on the inferred Environmental HDR Lighting Estimation.
@param[in]    session              The ARCore session.
@param[in]    light_estimate       The ArLightEstimate.
@param[out]   out_coefficients_27  The output spherical harmonics
coefficients for the ambient illumination. This array contains 9 sets of
per-channel coefficients, or a total of 27 values of 32-bit floating
point type. The coefficients are stored in a channel-major fashion e.g.
[r0, g0, b0, r1, g1, b1, ... , r8, g8, b8]. If
@c #AR_LIGHT_ESTIMATION_MODE_ENVIRONMENTAL_HDR mode is not set, returns
zero for all 27 coefficients.
```

<a id="sym-1819115"></a>

## ArLightEstimate_acquireEnvironmentalHdrCubemap

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5887 · prototype

```
void ArLightEstimate_acquireEnvironmentalHdrCubemap(const ArSession * session,const ArLightEstimate * light_estimate,ArImageCubemap out_textures_6)
```

Комментарий исходника

```
@ingroup ArLightEstimate
Gets the 6 cubemap textures in OpenGL texture format based on the inferred
Environmental HDR lighting.
@param[in]    session          The ARCore session.
@param[in]    light_estimate   The ArLightEstimate.
@param[out]   out_textures_6   The fixed size array for 6 cubemap textures.
@c ::ArImageCubemap type has been created to
facilitate representing the array of
@c ::ArImage pointers.
out_textures_6 contains 6 images in @c AIMAGE_FORMAT_RGBA_FP16 format for
the HDR cubemap. The memory layout for the image data is identical to
@c GL_RGBA16F. The pixel values are in linear color space. The order of the
images corresponds to the cubemap order as follows:
out_textures_6[0]: GL_TEXTURE_CUBE_MAP_POSITIVE_X
out_textures_6[1]: GL_TEXTURE_CUBE_MAP_NEGATIVE_X
out_textures_6[2]: GL_TEXTURE_CUBE_MAP_POSITIVE_Y
out_textures_6[3]: GL_TEXTURE_CUBE_MAP_NEGATIVE_Y
out_textures_6[4]: GL_TEXTURE_CUBE_MAP_POSITIVE_Z
out_textures_6[5]: GL_TEXTURE_CUBE_MAP_NEGATIVE_Z
If @c #AR_LIGHT_ESTIMATION_MODE_ENVIRONMENTAL_HDR mode is not set, all
textures will be assigned with zero pixel values. All 6 acquired images must
be released with @c ::ArImage_release once they are no longer needed.
```

<a id="sym-1819116"></a>

## ArAnchorList_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5896 · prototype

```
void ArAnchorList_create(const ArSession * session,ArAnchorList ** out_anchor_list)
```

Комментарий исходника

```
@ingroup ArAnchor
Creates an anchor list object.
```

<a id="sym-1819117"></a>

## ArAnchorList_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5902 · prototype

```
void ArAnchorList_destroy(ArAnchorList * anchor_list)
```

Комментарий исходника

```
@ingroup ArAnchor
Releases the memory used by an anchor list object, along with all the anchor
references it holds.
```

<a id="sym-1819118"></a>

## ArAnchorList_getSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5906 · prototype

```
void ArAnchorList_getSize(const ArSession * session,const ArAnchorList * anchor_list,int32_t * out_size)
```

Комментарий исходника

```
@ingroup ArAnchor
Retrieves the number of anchors in this list.
```

<a id="sym-1819119"></a>

## ArAnchorList_acquireItem

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5913 · prototype

```
void ArAnchorList_acquireItem(const ArSession * session,const ArAnchorList * anchor_list,int32_t index,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArAnchor
Acquires a reference to an indexed entry in the list.  This call must
eventually be matched with a call to @c ::ArAnchor_release.
```

<a id="sym-1819120"></a>

## ArAnchor_getPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5930 · prototype

```
void ArAnchor_getPose(const ArSession * session,const ArAnchor * anchor,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArAnchor
Retrieves the pose of the anchor in the world coordinate space. This pose
produced by this call may change each time @c ::ArSession_update is called.
This pose should only be used for rendering if
@c ::ArAnchor_getTrackingState returns @c #AR_TRACKING_STATE_TRACKING.

@param[in]    session  The ARCore session.
@param[in]    anchor   The anchor to retrieve the pose of.
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819121"></a>

## ArAnchor_getTrackingState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5942 · prototype

```
void ArAnchor_getTrackingState(const ArSession * session,const ArAnchor * anchor,ArTrackingState * out_tracking_state)
```

Комментарий исходника

```
@ingroup ArAnchor
Retrieves the current state of the pose of this anchor.

Note: Starting in ARCore 1.12, changing the active camera config using
@c ::ArSession_setCameraConfig may cause the tracking state on certain
devices to become permanently @c #AR_TRACKING_STATE_PAUSED. For consistent
behavior across all supported devices, release any previously created
anchors and trackables when setting a new camera config.
```

<a id="sym-1819122"></a>

## ArAnchor_detach

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5950 · prototype

```
void ArAnchor_detach(ArSession * session,ArAnchor * anchor)
```

Комментарий исходника

```
@ingroup ArAnchor
Tells ARCore to stop tracking and forget this anchor.  This call does not
release any references to the anchor - that must be done separately using
@c ::ArAnchor_release.
```

<a id="sym-1819123"></a>

## ArAnchor_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5957 · prototype

```
void ArAnchor_release(ArAnchor * anchor)
```

Комментарий исходника

```
@ingroup ArAnchor
Releases a reference to an anchor. To stop tracking for this anchor, call
@c ::ArAnchor_detach first.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819124"></a>

## ArAnchor_acquireCloudAnchorId

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5972 · prototype

```
void ArAnchor_acquireCloudAnchorId(ArSession * session,ArAnchor * anchor,char ** out_cloud_anchor_id)
```

Комментарий исходника

```
@ingroup ArAnchor
Acquires the Cloud Anchor ID of the anchor. The ID acquired is an ASCII
null-terminated string. The acquired ID must be released after use by the
@c ::ArString_release function. For anchors with cloud state
@c #AR_CLOUD_ANCHOR_STATE_NONE or @c
#AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS, this will always be an empty
string.

@param[in]    session             The ARCore session.
@param[in]    anchor              The anchor to retrieve the cloud ID of.
@param[inout] out_cloud_anchor_id A pointer to the acquired ID string.
@deprecated Use @c ::ArHostCloudAnchorFuture_acquireResultCloudAnchorId
instead.
```

<a id="sym-1819125"></a>

## ArAnchor_getCloudAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 5993 · prototype

```
void ArAnchor_getCloudAnchorState(const ArSession * session,const ArAnchor * anchor,ArCloudAnchorState * out_state)
```

Комментарий исходника

```
@ingroup ArAnchor
Gets the current Cloud Anchor state of the anchor. This state is guaranteed
not to change until @c ::ArSession_update is called.

@param[in]    session   The ARCore session.
@param[in]    anchor    The anchor to retrieve the cloud state of.
@param[inout] out_state The current cloud state of the anchor.
@deprecated Use @c ::ArHostCloudAnchorFuture_getResultCloudAnchorState or
@c ::ArResolveCloudAnchorFuture_getResultCloudAnchorState instead.
```

<a id="sym-1819126"></a>

## ArTrackableList_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6009 · prototype

```
void ArTrackableList_create(const ArSession * session,ArTrackableList ** out_trackable_list)
```

Комментарий исходника

```
@ingroup ArTrackable
Creates a trackable list object.
```

<a id="sym-1819127"></a>

## ArTrackableList_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6015 · prototype

```
void ArTrackableList_destroy(ArTrackableList * trackable_list)
```

Комментарий исходника

```
@ingroup ArTrackable
Releases the memory used by a trackable list object, along with all the
anchor references it holds.
```

<a id="sym-1819128"></a>

## ArTrackableList_getSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6019 · prototype

```
void ArTrackableList_getSize(const ArSession * session,const ArTrackableList * trackable_list,int32_t * out_size)
```

Комментарий исходника

```
@ingroup ArTrackable
Retrieves the number of trackables in this list.
```

<a id="sym-1819129"></a>

## ArTrackableList_acquireItem

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6026 · prototype

```
void ArTrackableList_acquireItem(const ArSession * session,const ArTrackableList * trackable_list,int32_t index,ArTrackable ** out_trackable)
```

Комментарий исходника

```
@ingroup ArTrackable
Acquires a reference to an indexed entry in the list.  This call must
eventually be matched with a call to @c ::ArTrackable_release.
```

<a id="sym-1819130"></a>

## ArTrackable_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6039 · prototype

```
void ArTrackable_release(ArTrackable * trackable)
```

Комментарий исходника

```
@ingroup ArTrackable
Releases a reference to a trackable. This does not mean that the trackable
will necessarily stop tracking. The same trackable may still be included in
from other calls, for example @c ::ArSession_getAllTrackables.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819131"></a>

## ArTrackable_getType

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6044 · prototype

```
void ArTrackable_getType(const ArSession * session,const ArTrackable * trackable,ArTrackableType * out_trackable_type)
```

Комментарий исходника

```
@ingroup ArTrackable
Retrieves the type of the trackable.  See @c ::ArTrackableType for valid
types.
```

<a id="sym-1819132"></a>

## ArTrackable_getTrackingState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6057 · prototype

```
void ArTrackable_getTrackingState(const ArSession * session,const ArTrackable * trackable,ArTrackingState * out_tracking_state)
```

Комментарий исходника

```
@ingroup ArTrackable
Retrieves the current state of ARCore's knowledge of the pose of this
trackable.

Note: Starting in ARCore 1.12, changing the active camera config using
@c ::ArSession_setCameraConfig may cause the tracking state on certain
devices to become permanently @c #AR_TRACKING_STATE_PAUSED. For consistent
behavior across all supported devices, release any previously created
trackables when setting a new camera config.
```

<a id="sym-1819133"></a>

## ArTrackable_acquireNewAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6075 · prototype

```
ArStatus ArTrackable_acquireNewAnchor(ArSession * session,ArTrackable * trackable,ArPose * pose,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArTrackable
Creates an Anchor at the given pose in the world coordinate space, attached
to this Trackable, and acquires a reference to it. The type of Trackable
will determine the semantics of attachment and how the Anchor's pose will be
updated to maintain this relationship. Note that the relative offset between
the pose of multiple Anchors attached to a Trackable may adjust slightly
over time as ARCore updates its model of the world.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_NOT_TRACKING if the trackable's tracking state was not
@c #AR_TRACKING_STATE_TRACKING
- @c #AR_ERROR_SESSION_PAUSED if the session was paused
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many anchors exist
- @c #AR_ERROR_ILLEGAL_STATE if this trackable doesn't support anchors
```

<a id="sym-1819134"></a>

## ArTrackable_getAnchors

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6088 · prototype

```
void ArTrackable_getAnchors(const ArSession * session,const ArTrackable * trackable,ArAnchorList * out_anchor_list)
```

Комментарий исходника

```
@ingroup ArTrackable
Gets the set of anchors attached to this trackable.

@param[in]    session         The ARCore session
@param[in]    trackable       The trackable to query the anchors of.
@param[inout] out_anchor_list The list to fill.  This list must have
already been allocated with @c ::ArAnchorList_create.  If previously
used, the list will first be cleared.
```

<a id="sym-1819135"></a>

## ArPlane_acquireSubsumedBy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6108 · prototype

```
void ArPlane_acquireSubsumedBy(const ArSession * session,const ArPlane * plane,ArPlane ** out_subsumed_by)
```

Комментарий исходника

```
@ingroup ArPlane
Acquires a reference to the plane subsuming this plane.

Two or more planes may be automatically merged into a single parent plane,
resulting in this function acquiring the parent plane when called with each
child plane. A subsumed plane becomes identical to the parent plane, and
will continue behaving as if it were independently tracked, for example
being included in the output of @c ::ArFrame_getUpdatedTrackables.

In cases where a subsuming plane is itself subsumed, this function
will always return the topmost non-subsumed plane.

Note: this function will set @p *out_subsumed_by to @c NULL if the plane is
not subsumed.
```

<a id="sym-1819136"></a>

## ArPlane_getType

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6114 · prototype

```
void ArPlane_getType(const ArSession * session,const ArPlane * plane,ArPlaneType * out_plane_type)
```

Комментарий исходника

```
@ingroup ArPlane
Retrieves the type (orientation) of the plane.  See @c ::ArPlaneType.
```

<a id="sym-1819137"></a>

## ArPlane_getCenterPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6128 · prototype

```
void ArPlane_getCenterPose(const ArSession * session,const ArPlane * plane,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArPlane
Returns the pose of the center position of the plane's bounding rectangle.
The pose's transformed +Y axis will be a normal vector pointing out of
plane. The transformed +X and +Z axes represent right and up relative to the
plane.

@param[in]    session  The ARCore session.
@param[in]    plane    The plane for which to retrieve center pose.
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819138"></a>

## ArPlane_getExtentX

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6136 · prototype

```
void ArPlane_getExtentX(const ArSession * session,const ArPlane * plane,float * out_extent_x)
```

Комментарий исходника

```
@ingroup ArPlane
Retrieves the length of this plane's bounding rectangle measured along the
local X-axis of the coordinate space defined by the output of
@c ::ArPlane_getCenterPose.
```

<a id="sym-1819139"></a>

## ArPlane_getExtentZ

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6144 · prototype

```
void ArPlane_getExtentZ(const ArSession * session,const ArPlane * plane,float * out_extent_z)
```

Комментарий исходника

```
@ingroup ArPlane
Retrieves the length of this plane's bounding rectangle measured along the
local Z-axis of the coordinate space defined by the output of
@c ::ArPlane_getCenterPose.
```

<a id="sym-1819140"></a>

## ArPlane_getPolygonSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6151 · prototype

```
void ArPlane_getPolygonSize(const ArSession * session,const ArPlane * plane,int32_t * out_polygon_size)
```

Комментарий исходника

```
@ingroup ArPlane
Retrieves the number of elements (not vertices) in the boundary polygon.
The number of vertices is half this size.
```

<a id="sym-1819141"></a>

## ArPlane_getPolygon

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6167 · prototype

```
void ArPlane_getPolygon(const ArSession * session,const ArPlane * plane,float * out_polygon_xz)
```

Комментарий исходника

```
@ingroup ArPlane
Returns the 2D vertices of a convex polygon approximating the detected
plane, in the form <tt>[x1, z1, x2, z2, ...]</tt>. These @c x and @c z
values are in the plane's local X-Z plane (@c y=0) and must be transformed
by the pose (@c ::ArPlane_getCenterPose) to get the boundary in world
coordinates.

@param[in]    session        The ARCore session.
@param[in]    plane          The plane to retrieve the polygon from.
@param[inout] out_polygon_xz A pointer to an array of floats.  The length of
this array must be at least that reported by @c
::ArPlane_getPolygonSize.
```

<a id="sym-1819142"></a>

## ArPlane_isPoseInExtents

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6174 · prototype

```
void ArPlane_isPoseInExtents(const ArSession * session,const ArPlane * plane,const ArPose * pose,int32_t * out_pose_in_extents)
```

Комментарий исходника

```
@ingroup ArPlane
Sets @p *out_pose_in_extents to non-zero if the given pose (usually obtained
from an @c ::ArHitResult) is in the plane's rectangular extents.
```

<a id="sym-1819143"></a>

## ArPlane_isPoseInPolygon

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6182 · prototype

```
void ArPlane_isPoseInPolygon(const ArSession * session,const ArPlane * plane,const ArPose * pose,int32_t * out_pose_in_polygon)
```

Комментарий исходника

```
@ingroup ArPlane
Sets @p *out_pose_in_extents to non-zero if the given pose (usually obtained
from an @c ::ArHitResult) is in the plane's polygon.
```

<a id="sym-1819144"></a>

## ArPoint_getPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6201 · prototype

```
void ArPoint_getPose(const ArSession * session,const ArPoint * point,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArPoint
Returns the pose of the point.
If @c ::ArPoint_getOrientationMode returns
@c #AR_POINT_ORIENTATION_ESTIMATED_SURFACE_NORMAL, the orientation will
follow the behavior described in @c ::ArHitResult_getHitPose. If
@c ::ArPoint_getOrientationMode returns
@c #AR_POINT_ORIENTATION_INITIALIZED_TO_IDENTITY, then returns an
orientation that is identity or close to identity.
@param[in]    session  The ARCore session.
@param[in]    point    The point to retrieve the pose of.
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819145"></a>

## ArPoint_getOrientationMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6215 · prototype

```
void ArPoint_getOrientationMode(const ArSession * session,const ArPoint * point,ArPointOrientationMode * out_orientation_mode)
```

Комментарий исходника

```
@ingroup ArPoint
Returns the @c ::ArPointOrientationMode of the point. For @c ::ArPoint
objects created by @c ::ArFrame_hitTest. If @c ::ArPointOrientationMode is
@c #AR_POINT_ORIENTATION_ESTIMATED_SURFACE_NORMAL, then normal of the
surface centered around the @c ::ArPoint was estimated successfully.

@param[in]    session              The ARCore session.
@param[in]    point                The point to retrieve the pose of.
@param[inout] out_orientation_mode OrientationMode output result for the
point.
```

<a id="sym-1819146"></a>

## ArInstantPlacementPoint_getPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6226 · prototype

```
void ArInstantPlacementPoint_getPose(const ArSession * session,const ArInstantPlacementPoint * instant_placement_point,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArInstantPlacementPoint
Returns the pose of the @c ::ArInstantPlacementPoint.
@param[in]    session  The ARCore session.
@param[in]    instant_placement_point  The Instant Placement point to
retrieve the pose of.
@param[inout] out_pose An @c ::ArPose object already-allocated via
@c ::ArPose_create into which the pose will be stored.
```

<a id="sym-1819147"></a>

## ArInstantPlacementPoint_getTrackingMethod

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6239 · prototype

```
void ArInstantPlacementPoint_getTrackingMethod(const ArSession * session,const ArInstantPlacementPoint * instant_placement_point,ArInstantPlacementPointTrackingMethod * out_tracking_method)
```

Комментарий исходника

```
@ingroup ArInstantPlacementPoint
Returns the tracking method of the @c ::ArInstantPlacementPoint.
@param[in]    session  The ARCore session.
@param[in]    instant_placement_point  The Instant Placement point to
retrieve the tracking method of.
@param[inout] out_tracking_method An already-allocated
@c ::ArInstantPlacementPointTrackingMethod object into which the
tracking  method will be stored.
```

<a id="sym-1819148"></a>

## ArAugmentedImage_getCenterPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6256 · prototype

```
void ArAugmentedImage_getCenterPose(const ArSession * session,const ArAugmentedImage * augmented_image,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArAugmentedImage
Returns the pose of the center of the Augmented Image, in world coordinates.
The pose's transformed +Y axis will be the normal out of the plane. The
pose's transformed +X axis points from left to right on the image, and the
transformed +Z axis points from top to bottom on the image.

If the tracking state is @c #AR_TRACKING_STATE_PAUSED or
@c #AR_TRACKING_STATE_STOPPED, this returns the pose when the image state
was last @c #AR_TRACKING_STATE_TRACKING, or the identity pose if the image
state has never been @c #AR_TRACKING_STATE_TRACKING.
```

<a id="sym-1819149"></a>

## ArAugmentedImage_getExtentX

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6277 · prototype

```
void ArAugmentedImage_getExtentX(const ArSession * session,const ArAugmentedImage * augmented_image,float * out_extent_x)
```

Комментарий исходника

```
@ingroup ArAugmentedImage
Retrieves the estimated width, in metres, of the corresponding physical
image, as measured along the local X-axis of the coordinate space with
origin and axes as defined by @c ::ArAugmentedImage_getCenterPose.

ARCore will attempt to estimate the physical image's width and continuously
update this estimate based on its understanding of the world. If the
optional physical size is specified in the image database, this estimation
process will happen more quickly. However, the estimated size may be
different from the originally specified size.

If the tracking state is
@c #AR_TRACKING_STATE_PAUSED or @c #AR_TRACKING_STATE_STOPPED, this returns
the estimated width when the image state was last @c
#AR_TRACKING_STATE_TRACKING. If the image state has never been @c
#AR_TRACKING_STATE_TRACKING, this returns 0, even the image has a specified
physical size in the image database.
```

<a id="sym-1819150"></a>

## ArAugmentedImage_getExtentZ

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6298 · prototype

```
void ArAugmentedImage_getExtentZ(const ArSession * session,const ArAugmentedImage * augmented_image,float * out_extent_z)
```

Комментарий исходника

```
@ingroup ArAugmentedImage
Retrieves the estimated height, in metres, of the corresponding physical
image, as measured along the local Z-axis of the coordinate space with
origin and axes as defined by @c ::ArAugmentedImage_getCenterPose.

ARCore will attempt to estimate the physical image's height and continuously
update this estimate based on its understanding of the world. If an optional
physical size is specified in the image database, this estimation process
will happen more quickly. However, the estimated size may be different from
the originally specified size.

If the tracking state is
@c #AR_TRACKING_STATE_PAUSED or @c #AR_TRACKING_STATE_STOPPED, this returns
the estimated height when the image state was last @c
#AR_TRACKING_STATE_TRACKING. If the image state has never been @c
#AR_TRACKING_STATE_TRACKING, this returns 0, even the image has a specified
physical size in the image database.
```

<a id="sym-1819151"></a>

## ArAugmentedImage_getIndex

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6307 · prototype

```
void ArAugmentedImage_getIndex(const ArSession * session,const ArAugmentedImage * augmented_image,int32_t * out_index)
```

Комментарий исходника

```
@ingroup ArAugmentedImage
Returns the zero-based positional index of this image from its originating
image database.

This index serves as the unique identifier for the image in the database.
```

<a id="sym-1819152"></a>

## ArAugmentedImage_acquireName

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6319 · prototype

```
void ArAugmentedImage_acquireName(const ArSession * session,const ArAugmentedImage * augmented_image,char ** out_augmented_image_name)
```

Комментарий исходника

```
@ingroup ArAugmentedImage
Returns the name of this image.

The image name is not guaranteed to be unique.

This function will allocate memory for the name string, and set
*out_augmented_image_name to point to that string. The caller must release
the string using @c ::ArString_release when the string is no longer needed.
```

<a id="sym-1819153"></a>

## ArAugmentedImage_getTrackingMethod

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6325 · prototype

```
void ArAugmentedImage_getTrackingMethod(const ArSession * session,const ArAugmentedImage * image,ArAugmentedImageTrackingMethod * out_tracking_method)
```

Комментарий исходника

```
@ingroup ArAugmentedImage
Returns the current method being used to track this Augmented Image.
```

<a id="sym-1819154"></a>

## ArAugmentedFace_getMeshVertices

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6350 · prototype

```
void ArAugmentedFace_getMeshVertices(const ArSession * session,const ArAugmentedFace * face,const float ** out_vertices,int32_t * out_number_of_vertices)
```

Комментарий исходника

```
@ingroup ArAugmentedFace
Returns a pointer to an array of 3D vertices in (x, y, z) packing. These
vertices are relative to the center pose of the face with units in meters.

The pointer returned by this function is valid until
@c ::ArTrackable_release or the next @c ::ArSession_update is called. The
application must copy the data if they wish to retain it for longer.

If the face's tracking state is @c #AR_TRACKING_STATE_PAUSED, then the
value of the size of the returned array is 0.

@param[in]  session                The ARCore session.
@param[in]  face                   The face for which to retrieve vertices.
@param[out] out_vertices           A pointer to an array of 3D vertices in
(x, y, z) packing.
@param[out] out_number_of_vertices The number of vertices in the mesh. The
returned pointer will point to an array of size
@p out_number_of_vertices * 3 or @c NULL if the size is 0.
```

<a id="sym-1819155"></a>

## ArAugmentedFace_getMeshNormals

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6375 · prototype

```
void ArAugmentedFace_getMeshNormals(const ArSession * session,const ArAugmentedFace * face,const float ** out_normals,int32_t * out_number_of_normals)
```

Комментарий исходника

```
@ingroup ArAugmentedFace
Returns a pointer to an array of 3D normals in (x, y, z) packing, where each
(x, y, z) is a unit vector of the normal to the surface at each vertex.
There is exactly one normal vector for each vertex. These normals are
relative to the center pose of the face.

The pointer returned by this function is valid until
@c ::ArTrackable_release or the next @c ::ArSession_update is called. The
application must copy the data if they wish to retain it for longer.

If the face's tracking state is @c #AR_TRACKING_STATE_PAUSED, then the
value of the size of the returned array is 0.

@param[in]  session               The ARCore session.
@param[in]  face                  The face for which to retrieve normals.
@param[out] out_normals           A pointer to an array of 3D normals in
(x, y, z) packing.
@param[out] out_number_of_normals The number of normals in the mesh. The
returned pointer will point to an array of size
@p out_number_of_normals * 3, or @c NULL if the size is 0.
```

<a id="sym-1819156"></a>

## ArAugmentedFace_getMeshTextureCoordinates

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6401 · prototype

```
void ArAugmentedFace_getMeshTextureCoordinates(const ArSession * session,const ArAugmentedFace * face,const float ** out_texture_coordinates,int32_t * out_number_of_texture_coordinates)
```

Комментарий исходника

```
@ingroup ArAugmentedFace
Returns a pointer to an array of UV texture coordinates in (u, v) packing.
There is a pair of texture coordinates for each vertex. These values
never change.

The pointer returned by this function is valid until
@c ::ArTrackable_release or the next @c ::ArSession_update is called. The
application must copy the data if they wish to retain it for longer.

If the face's tracking state is @c #AR_TRACKING_STATE_PAUSED, then the
value of the size of the returned array is 0.

@param[in]  session                 The ARCore session.
@param[in]  face                    The face for which to retrieve texture
coordinates.
@param[out] out_texture_coordinates A pointer to an array of UV texture
coordinates in (u, v) packing.
@param[out] out_number_of_texture_coordinates The number of texture
coordinates in the mesh. The returned pointer will point to an array of
size @p out_number_of_texture_coordinates * 2,
or @c NULL if the size is 0.
```

<a id="sym-1819157"></a>

## ArAugmentedFace_getMeshTriangleIndices

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6430 · prototype

```
void ArAugmentedFace_getMeshTriangleIndices(const ArSession * session,const ArAugmentedFace * face,const uint16_t ** out_triangle_indices,int32_t * out_number_of_triangles)
```

Комментарий исходника

```
@ingroup ArAugmentedFace
Returns a pointer to an array of triangles indices in consecutive triplets.

Every three consecutive values are indices that represent a triangle. The
vertex position and texture coordinates are mapped by the indices. The front
face of each triangle is defined by the face where the vertices are in
counter clockwise winding order. These values never change.

The pointer returned by this function is valid until
@c ::ArTrackable_release or the next @c ::ArSession_update is called. The
application must copy the data if they wish to retain it for longer.

If the face's tracking state is @c #AR_TRACKING_STATE_PAUSED, then the
value of the size of the returned array is 0.

@param[in]  session                 The ARCore session.
@param[in]  face                    The face for which to retrieve triangle
indices.
@param[out] out_triangle_indices    A pointer to an array of triangle
indices packed in consecutive triplets.
@param[out] out_number_of_triangles The number of triangles in the mesh. The
returned pointer will point to an array of size
@p out_number_of_triangles * 3, or @c NULL if the size is 0.
```

<a id="sym-1819158"></a>

## ArAugmentedFace_getRegionPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6447 · prototype

```
void ArAugmentedFace_getRegionPose(const ArSession * session,const ArAugmentedFace * face,const ArAugmentedFaceRegionType region_type,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArAugmentedFace
Returns the pose of a face region in world coordinates when the face
trackable state is @c #AR_TRACKING_STATE_TRACKING. When face trackable state
is @c #AR_TRACKING_STATE_PAUSED, the identity pose will be returned.

@param[in]  session     The ARCore session.
@param[in]  face        The face for which to retrieve face region pose.
@param[in]  region_type The face region for which to get the pose.
@param[out] out_pose    The Pose of the selected region when
@c #AR_TRACKING_STATE_TRACKING, or an identity pose when
@c #AR_TRACKING_STATE_PAUSED.
```

<a id="sym-1819159"></a>

## ArAugmentedFace_getCenterPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6459 · prototype

```
void ArAugmentedFace_getCenterPose(const ArSession * session,const ArAugmentedFace * face,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArAugmentedFace
Returns the pose of the center of the face.

@param[in]    session  The ARCore session.
@param[in]    face     The face for which to retrieve center pose.
@param[inout] out_pose An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819160"></a>

## ArAugmentedImageDatabase_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6467 · prototype

```
void ArAugmentedImageDatabase_create(const ArSession * session,ArAugmentedImageDatabase ** out_augmented_image_database)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Creates a new empty image database.
```

<a id="sym-1819161"></a>

## ArAugmentedImageDatabase_deserialize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6484 · prototype

```
ArStatus ArAugmentedImageDatabase_deserialize(const ArSession * session,const uint8_t * database_raw_bytes,int64_t database_raw_bytes_size,ArAugmentedImageDatabase ** out_augmented_image_database)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Creates a new image database from a byte array. The contents of the byte
array must have been generated by the command-line database generation tool
provided in the SDK, or at runtime from
@c ::ArAugmentedImageDatabase_serialize.

Note: this function takes about 10-20ms for a 5MB byte array. Run this in a
background thread if this affects your application.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_DATA_INVALID_FORMAT - the bytes are in an invalid format.
- @c #AR_ERROR_DATA_UNSUPPORTED_VERSION - the database is not supported by
this version of the SDK.
```

<a id="sym-1819162"></a>

## ArAugmentedImageDatabase_serialize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6497 · prototype

```
void ArAugmentedImageDatabase_serialize(const ArSession * session,const ArAugmentedImageDatabase * augmented_image_database,uint8_t ** out_image_database_raw_bytes,int64_t * out_image_database_raw_bytes_size)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Serializes an image database to a byte array.

This function will allocate memory for the serialized raw byte array, and
set @p *out_image_database_raw_bytes to point to that byte array. The caller
is expected to release the byte array using @c ::ArByteArray_release when
the byte array is no longer needed.
```

<a id="sym-1819163"></a>

## ArAugmentedImageDatabase_addImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6532 · prototype

```
ArStatus ArAugmentedImageDatabase_addImage(const ArSession * session,ArAugmentedImageDatabase * augmented_image_database,const char * image_name,const uint8_t * image_grayscale_pixels,int32_t image_width_in_pixels,int32_t image_height_in_pixels,int32_t image_stride_in_pixels,int32_t * out_index)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Adds a single named image of unknown physical size to an image database,
from an array of grayscale pixel values. Returns the zero-based positional
index of the image within the image database.

If the physical size of the image is known, use
@c ::ArAugmentedImageDatabase_addImageWithPhysicalSize instead, to improve
image detection time.

For images added via @c ::ArAugmentedImageDatabase_addImage, ARCore
estimates the physical image's size and pose at runtime when the physical
image is visible and is being tracked. This extra estimation step will
require the user to move their device to view the physical image from
different viewpoints before the size and pose of the physical image can be
estimated.

This function takes time to perform non-trivial image processing (20-30ms),
and should be run on a background thread.

The image name is expected to be a null-terminated string in UTF-8 format.

Currently, only images for which the stride is equal to the width are
supported.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_IMAGE_INSUFFICIENT_QUALITY - image quality is insufficient,
e.g. because of lack of features in the image.
- @c #AR_ERROR_INVALID_ARGUMENT - if @p image_stride_in_pixels is not equal
to @p image_width_in_pixels.
```

<a id="sym-1819164"></a>

## ArAugmentedImageDatabase_addImageWithPhysicalSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6572 · prototype

```
ArStatus ArAugmentedImageDatabase_addImageWithPhysicalSize(const ArSession * session,ArAugmentedImageDatabase * augmented_image_database,const char * image_name,const uint8_t * image_grayscale_pixels,int32_t image_width_in_pixels,int32_t image_height_in_pixels,int32_t image_stride_in_pixels,float image_width_in_meters,int32_t * out_index)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Adds a single named image to an image database, from an array of grayscale
pixel values, along with a positive physical width in meters for this image.
Returns the zero-based positional index of the image within the image
database.

If the physical size of the image is not known, use
@c ::ArAugmentedImageDatabase_addImage instead, at the expense of an
increased image detection time.

For images added via @c ::ArAugmentedImageDatabase_addImageWithPhysicalSize,
ARCore can estimate the pose of the physical image at runtime as soon as
ARCore detects the physical image, without requiring the user to move the
device to view the physical image from different viewpoints. Note that
ARCore will refine the estimated size and pose of the physical image as it
is viewed from different viewpoints.

This function takes time to perform non-trivial image processing (20-30ms),
and should be run on a background thread.

The image name is expected to be a null-terminated string in UTF-8 format.

Currently, only images for which the stride is equal to the width are
supported.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_IMAGE_INSUFFICIENT_QUALITY - image quality is insufficient,
e.g. because of lack of features in the image.
- @c #AR_ERROR_INVALID_ARGUMENT - @p image_width_in_meters is <= 0 or if
image_stride_in_pixels is not equal to @p image_width_in_pixels.
```

<a id="sym-1819165"></a>

## ArAugmentedImageDatabase_getNumImages

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6585 · prototype

```
void ArAugmentedImageDatabase_getNumImages(const ArSession * session,const ArAugmentedImageDatabase * augmented_image_database,int32_t * out_number_of_images)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Returns the number of images in the image database.
```

<a id="sym-1819166"></a>

## ArAugmentedImageDatabase_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6592 · prototype

```
void ArAugmentedImageDatabase_destroy(ArAugmentedImageDatabase * augmented_image_database)
```

Комментарий исходника

```
@ingroup ArAugmentedImageDatabase
Releases memory used by an image database.
```

<a id="sym-1819167"></a>

## ArHitResultList_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6599 · prototype

```
void ArHitResultList_create(const ArSession * session,ArHitResultList ** out_hit_result_list)
```

Комментарий исходника

```
@ingroup ArHitResult
Creates a hit result list object.
```

<a id="sym-1819168"></a>

## ArHitResultList_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6605 · prototype

```
void ArHitResultList_destroy(ArHitResultList * hit_result_list)
```

Комментарий исходника

```
@ingroup ArHitResult
Releases the memory used by a hit result list object, along with all the
trackable references it holds.
```

<a id="sym-1819169"></a>

## ArHitResultList_getSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6609 · prototype

```
void ArHitResultList_getSize(const ArSession * session,const ArHitResultList * hit_result_list,int32_t * out_size)
```

Комментарий исходника

```
@ingroup ArHitResult
Retrieves the number of hit results in this list.
```

<a id="sym-1819170"></a>

## ArHitResultList_getItem

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6623 · prototype

```
void ArHitResultList_getItem(const ArSession * session,const ArHitResultList * hit_result_list,int32_t index,ArHitResult * out_hit_result)
```

Комментарий исходника

```
@ingroup ArHitResult
Copies an indexed entry in the list.  This acquires a reference to any
trackable referenced by the item, and releases any reference currently held
by the provided result object.

@param[in]    session           The ARCore session.
@param[in]    hit_result_list   The list from which to copy an item.
@param[in]    index             Index of the entry to copy.
@param[inout] out_hit_result    An already-allocated @c ::ArHitResult object
into which the result will be copied.
```

<a id="sym-1819171"></a>

## ArHitResult_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6632 · prototype

```
void ArHitResult_create(const ArSession * session,ArHitResult ** out_hit_result)
```

Комментарий исходника

```
@ingroup ArHitResult
Allocates an empty hit result object.
```

<a id="sym-1819172"></a>

## ArHitResult_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6637 · prototype

```
void ArHitResult_destroy(ArHitResult * hit_result)
```

Комментарий исходника

```
@ingroup ArHitResult
Releases the memory used by a hit result object, along with any
trackable reference it holds.
```

<a id="sym-1819173"></a>

## ArHitResult_getDistance

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6641 · prototype

```
void ArHitResult_getDistance(const ArSession * session,const ArHitResult * hit_result,float * out_distance)
```

Комментарий исходника

```
@ingroup ArHitResult
Returns the distance from the camera to the hit location, in meters.
```

<a id="sym-1819174"></a>

## ArHitResult_getHitPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6678 · prototype

```
void ArHitResult_getHitPose(const ArSession * session,const ArHitResult * hit_result,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArHitResult
Returns the pose of the intersection between a ray and detected real-world
geometry. The position is the location in space where the ray intersected
the geometry. The orientation is a best effort to face the ray origin,
and its exact definition differs depending on the Trackable that was hit.

@c ::ArPlane : X+ is perpendicular to the cast ray and parallel to the
plane, Y+ points along the plane normal (up, for @c
#AR_PLANE_HORIZONTAL_UPWARD_FACING planes), and Z+ is parallel to the plane,
pointing roughly toward the ray origin.

@c ::ArPoint :
Attempt to estimate the normal of the surface centered around the hit test.
Surface normal estimation is most likely to succeed on textured surfaces
and with camera motion.
If @c ::ArPoint_getOrientationMode returns
@c #AR_POINT_ORIENTATION_ESTIMATED_SURFACE_NORMAL, then X+ is perpendicular
to the cast ray and parallel to the physical surface centered around the hit
test, Y+ points along the estimated surface normal, and Z+ points roughly
toward the ray origin. If
@c ::ArPoint_getOrientationMode returns
@c #AR_POINT_ORIENTATION_INITIALIZED_TO_IDENTITY, then X+ is perpendicular
to the cast ray and points right from the perspective of the ray origin,
Y+ points up, and Z+ points roughly toward the ray origin.

If you wish to retain the location of this pose beyond the duration of a
single frame, create an anchor using @c ::ArHitResult_acquireNewAnchor to
save the pose in a physically consistent way.

@param[in]    session    The ARCore session.
@param[in]    hit_result The hit result to retrieve the pose of.
@param[inout] out_pose   An already-allocated @c ::ArPose object into which
the pose will be stored.
```

<a id="sym-1819175"></a>

## ArHitResult_acquireTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6685 · prototype

```
void ArHitResult_acquireTrackable(const ArSession * session,const ArHitResult * hit_result,ArTrackable ** out_trackable)
```

Комментарий исходника

```
@ingroup ArHitResult
Acquires reference to the hit trackable. This call must be paired with a
call to @c ::ArTrackable_release.
```

<a id="sym-1819176"></a>

## ArHitResult_acquireNewAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6700 · prototype

```
ArStatus ArHitResult_acquireNewAnchor(ArSession * session,ArHitResult * hit_result,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArHitResult
Creates a new anchor at the hit location. See @c ::ArHitResult_getHitPose
for details.  This is equivalent to creating an anchor on the hit trackable
at the hit pose.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_NOT_TRACKING
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_RESOURCE_EXHAUSTED
- @c #AR_ERROR_DEADLINE_EXCEEDED - hit result must be used before the next
call to @c ::ArSession_update.
```

<a id="sym-1819177"></a>

## ArString_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6710 · prototype

```
void ArString_release(char * str)
```

Комментарий исходника

```
@ingroup utility_functions
Releases a string acquired using an ARCore API function.

@param[in] str The string to be released.
```

<a id="sym-1819178"></a>

## ArByteArray_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6714 · prototype

```
void ArByteArray_release(uint8_t * byte_array)
```

Комментарий исходника

```
@ingroup utility_functions
Releases a byte array created using an ARCore API function.
```

<a id="sym-1819179"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6723 · function

```
AR_DEFINE_ENUM(ArEarthState)
```

Текст тела в диапазоне Ctags · строки 6723–6761

```
6726 Строка реализации — AR_EARTH_STATE_ENABLED = 0,
6731 Строка реализации — AR_EARTH_STATE_ERROR_INTERNAL = -1,
6737 Строка реализации — AR_EARTH_STATE_ERROR_GEOSPATIAL_MODE_DISABLED = -2,
6750 Строка реализации — AR_EARTH_STATE_ERROR_NOT_AUTHORIZED = -3,
6757 Строка реализации — AR_EARTH_STATE_ERROR_RESOURCE_EXHAUSTED = -4,
6760 Строка реализации — AR_EARTH_STATE_ERROR_APK_VERSION_TOO_OLD = -5,
```

<a id="sym-1819180"></a>

## ArEarth_getEarthState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6770 · prototype

```
void ArEarth_getEarthState(const ArSession * session,const ArEarth * earth,ArEarthState * out_state)
```

Комментарий исходника

```
@ingroup ArEarth
Gets the current @c ::ArEarthState of the @c ::ArEarth. This state is
guaranteed not to change until @c ::ArSession_update is called.

@param[in]    session   The ARCore session.
@param[in]    earth     The earth object.
@param[inout] out_state The current state of @c ::ArEarth.
```

<a id="sym-1819181"></a>

## ArEarth_getCameraGeospatialPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6790 · prototype

```
void ArEarth_getCameraGeospatialPose(const ArSession * session,const ArEarth * earth,ArGeospatialPose * out_camera_geospatial_pose)
```

Комментарий исходника

```
@ingroup ArEarth
Returns the Earth-relative camera pose for the latest frame.

The orientation of the obtained @c ::ArGeospatialPose approximates the
direction the user is facing in the EUS coordinate system. The EUS
coordinate system has X+ pointing east, Y+ pointing up, and Z+ pointing
south.

Note: This pose is only valid when @c ::ArTrackable_getTrackingState is @c
#AR_TRACKING_STATE_TRACKING. Otherwise, the resulting @c ::ArGeospatialPose
will contain default values.

@param[in]    session                    The ARCore session.
@param[in]    earth                      The @c ::ArEarth object.
@param[out]   out_camera_geospatial_pose Pointer to a @c ::ArGeospatialPose
to receive the Geospatial pose.
```

<a id="sym-1819182"></a>

## ArEarth_getGeospatialPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6815 · prototype

```
ArStatus ArEarth_getGeospatialPose(const ArSession * session,const ArEarth * earth,const ArPose * pose,ArGeospatialPose * out_geospatial_pose)
```

Комментарий исходника

```
@ingroup ArEarth
Converts the provided @p pose to a @c ::ArGeospatialPose with respect to the
Earth. The @p out_geospatial_pose's rotation quaternion is a rotation with
respect to an East-Up-South coordinate frame. An identity quaternion will
have the anchor oriented such that X+ points to the east, Y+ points up away
from the center of the earth, and Z+ points to the south.

The heading value for a @c ::ArGeospatialPose obtained by this function
will be 0. See @c ::ArGeospatialPose_getEastUpSouthQuaternion for an
orientation in 3D space.

@param[in] session   The ARCore session.
@param[in] earth     The @c ::ArEarth handle.
@param[in] pose      The local pose to translate to an Earth pose.
@param[out] out_geospatial_pose Pointer to a @c ::ArGeospatialPose
that receives the Geospatial pose.
@return @c #AR_SUCCESS, or any of:
- @c #AR_ERROR_NOT_TRACKING if the Earth's tracking state is not @c
#AR_TRACKING_STATE_TRACKING.
- @c #AR_ERROR_INVALID_ARGUMENT if any of the parameters are null.
```

<a id="sym-1819183"></a>

## ArEarth_getPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6845 · prototype

```
ArStatus ArEarth_getPose(const ArSession * session,const ArEarth * earth,double latitude,double longitude,double altitude,const float * eus_quaternion_4,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArEarth
Converts the provided Earth specified horizontal position, altitude and
rotation with respect to an east-up-south coordinate frame to a pose with
respect to GL world coordinates.

Position near the north pole or south pole is not supported. If the
latitude is within 0.1 degrees of the north pole or south pole (90 degrees
or -90 degrees), this function will return @c #AR_ERROR_INVALID_ARGUMENT.

@param[in] session   The ARCore session.
@param[in] earth     The @c ::ArEarth handle.
@param[in] latitude         The latitude of the anchor relative to the WGS84
ellipsoid.
@param[in] longitude        The longitude of the anchor relative to the
WGS84 ellipsoid.
@param[in] altitude         The altitude of the anchor relative to the WGS84
ellipsoid, in meters.
@param[in] eus_quaternion_4 The rotation quaternion as {qx, qy, qx, qw}.
@param[out] out_pose A pointer to @c ::ArPose of the local pose with the
latest frame.
@return @c #AR_SUCCESS, or any of:
- @c #AR_ERROR_NOT_TRACKING if the Earth's tracking state is not @c
#AR_TRACKING_STATE_TRACKING.
- @c #AR_ERROR_INVALID_ARGUMENT, if any of the parameters are null or @p
latitude is outside the allowable range.
```

<a id="sym-1819184"></a>

## ArEarth_acquireNewAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6895 · prototype

```
ArStatus ArEarth_acquireNewAnchor(ArSession * session,ArEarth * earth,double latitude,double longitude,double altitude,const float * eus_quaternion_4,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArEarth
Creates a new @c ::ArAnchor at the specified geodetic location and
orientation relative to the Earth.

Latitude and longitude are defined by the
<a href="https://en.wikipedia.org/wiki/World_Geodetic_System">WGS84
specification</a>, and altitude values are defined as the elevation above
the WGS84 ellipsoid in meters.

The rotation provided by @p eus_quaternion_4 is a rotation with respect to
an east-up-south coordinate frame. An identity rotation will have the anchor
oriented such that X+ points to the east, Y+ points up away from the center
of the earth, and Z+ points to the south.

An anchor's @c ::ArTrackingState will be @c #AR_TRACKING_STATE_PAUSED while
@c ::ArEarth is @c #AR_TRACKING_STATE_PAUSED. The tracking state will
permanently become @c #AR_TRACKING_STATE_STOPPED if the @c ::ArSession
configuration is set to @c #AR_GEOSPATIAL_MODE_DISABLED.

Creating anchors near the north pole or south pole is not supported. If the
latitude is within 0.1 degrees of the north pole or south pole (90 degrees
or -90 degrees), this function will return @c #AR_ERROR_INVALID_ARGUMENT and
the anchor will fail to be created.

@param[in] session          The ARCore session.
@param[in] earth            The @c ::ArEarth handle.
@param[in] latitude         The latitude of the anchor relative to the WGS84
ellipsoid.
@param[in] longitude        The longitude of the anchor relative to the
WGS84 ellipsoid.
@param[in] altitude         The altitude of the anchor relative to the WGS84
ellipsoid, in meters.
@param[in] eus_quaternion_4 The rotation quaternion as {qx, qy, qx, qw}.
@param[out] out_anchor      The newly-created @c ::ArAnchor. This will be
set to  @c NULL if no anchor was created.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_ILLEGAL_STATE if @p earth is @c #AR_TRACKING_STATE_STOPPED
due to @c #AR_GEOSPATIAL_MODE_DISABLED configured on the @c ::ArSession.
Reacquire @c ::ArEarth if earth mode was reenabled.
- @c #AR_ERROR_INVALID_ARGUMENT if @p latitude is outside the allowable
range, or if either @p session, @p earth, or @p eus_quaternion_4 is @c
NULL.
```

<a id="sym-1819185"></a>

## ArEarth_resolveAndAcquireNewAnchorOnTerrain

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6966 · prototype

```
ArStatus ArEarth_resolveAndAcquireNewAnchorOnTerrain(ArSession * session,ArEarth * earth,double latitude,double longitude,double altitude_above_terrain,const float * eus_quaternion_4,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArEarth
Creates an anchor at a specified horizontal position and altitude relative
to the horizontal position’s terrain. Terrain means the ground, or ground
floor inside a building with VPS coverage. For areas not covered by VPS,
consider using @c ::ArEarth_acquireNewAnchor to attach anchors to Earth.

The specified altitude is interpreted to be relative to the Earth's terrain
(or floor) at the specified latitude/longitude geodetic coordinates, rather
than relative to the WGS-84 ellipsoid. Specifying an altitude of 0 will
position the anchor directly on the terrain (or floor) whereas specifying a
positive altitude will position the anchor above the terrain (or floor),
against the direction of gravity.

This creates a new @c ::ArAnchor and schedules a task to resolve the
anchor's pose using the given parameters. You may resolve multiple anchors
at a time, but a session cannot be tracking more than 100 Terrain anchors at
time. Attempting to resolve more than 100 Terrain anchors will result in
resolve calls returning status @c #AR_ERROR_RESOURCE_EXHAUSTED.

If this function returns @c #AR_SUCCESS, the terrain anchor state of @p
out_terrain_anchor will be @c #AR_TERRAIN_ANCHOR_STATE_TASK_IN_PROGRESS, and
its tracking state will be @c #AR_TRACKING_STATE_PAUSED. This anchor
remains in this state until its pose has been successfully resolved. If
the resolving task results in an error, the tracking state will be set to @c
#AR_TRACKING_STATE_STOPPED. If the return value is not @c #AR_SUCCESS, then
@p out_cloud_anchor will be set to @c NULL.

Creating a terrain anchor requires an active @c ::ArEarth for which the @c
::ArEarthState is @c #AR_EARTH_STATE_ENABLED and @c ::ArTrackingState is @c
#AR_TRACKING_STATE_TRACKING. If it is not, then this function returns @c
#AR_ERROR_ILLEGAL_STATE. This call also requires a working internet
connection to communicate with the ARCore API on Google Cloud. ARCore will
continue to retry if it is unable to establish a connection to the ARCore
service.

Latitude and longitude are defined by the
<a href="https://en.wikipedia.org/wiki/World_Geodetic_System">WGS84
specification</a>.

The rotation provided by @p eus_quaternion_4 is a rotation with respect to
an east-up-south coordinate frame. An identity rotation will have the anchor
oriented such that X+ points to the east, Y+ points up away from the center
of the earth, and Z+ points to the south.

@param[in] session          The ARCore session.
@param[in] earth            The @c ::ArEarth handle.
@param[in] latitude         The latitude of the anchor relative to the
WGS-84 ellipsoid.
@param[in] longitude        The longitude of the anchor relative to the
WGS-84 ellipsoid.
@param[in] altitude_above_terrain The altitude of the anchor above the
Earth's terrain (or floor).
@param[in] eus_quaternion_4 The rotation quaternion as {qx, qy, qx, qw}.
@param[out] out_anchor      The newly-created anchor.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_ILLEGAL_STATE if @c ::ArEarthState is not
@c #AR_EARTH_STATE_ENABLED.
- @c #AR_ERROR_INVALID_ARGUMENT if @p latitude is outside the allowable
range, or if either @p session, @p earth, or @p eus_quaternion_4 is @c
NULL.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many terrain anchors are currently
held.
@deprecated Use @c ::ArEarth_resolveAnchorOnTerrainAsync instead.
```

<a id="sym-1819186"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 6978 · function

```
AR_DEFINE_ENUM(ArTerrainAnchorState)
```

AST с фрагментами · строки 6978–7012

```
6980 Операция — AR_TERRAIN_ANCHOR_STATE_NONE = 0, /// Resolving the Terrain anchor is in progress. Once the task completes in /// the background, the anchor will get a new state after the next @c /// ::ArSession_update call. AR_TERRAIN_ANCHOR_STATE_TASK_IN_PROGRESS AR_DEPRECATED( "Not returned by async APIs - replaced by " "AR_FUTURE_STATE_PENDING.") = 1, /// A resolving task for this anchor has been successfully resolved. AR_TERRAIN_ANCHOR_STATE_SUCCESS = 2, /// Resolving task for this anchor finished with an internal /// error. The app should not attempt to recover from this error. AR_TERRAIN_ANCHOR_STATE_ERROR_INTERNAL = -1, /// The authorization provided by the application is not valid. /// - The Google Cloud project may not have enabled the ARCore API. /// - When using API key authentication, this will happen if the API key in /// the manifest is invalid or unauthorized. It may also fail if the API /// key is restricted to a set of apps not including the current one. /// - When using keyless authentication, this may happen when no OAuth /// client has been created, or when the signing key and package name /// combination does not match the values used in the Google Cloud /// project. It may also fail if Google Play Services isn't installed, /// is too old, or is malfunctioning for some reason (e.g. killed /// due to memory pressure). AR_TERRAIN_ANCHOR_STATE_ERROR_NOT_AUTHORIZED = -2, /// There is no terrain info at this location, such as the center of the /// ocean. AR_TERRAIN_ANCHOR_STATE_ERROR_UNSUPPORTED_LOCATION = -3
```

<a id="sym-1819187"></a>

## ArAnchor_getTerrainAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7025 · prototype

```
void ArAnchor_getTerrainAnchorState(const ArSession * session,const ArAnchor * anchor,ArTerrainAnchorState * out_state)
```

Комментарий исходника

```
@ingroup ArAnchor
Gets the current Terrain anchor state of the anchor. This state is
guaranteed not to change until @c ::ArSession_update is called.

@param[in]    session   The ARCore session.
@param[in]    anchor    The anchor to retrieve the terrain anchor state of.
@param[inout] out_state The current terrain anchor state of the anchor.
Non-terrain anchors will always be in
@c #AR_TERRAIN_ANCHOR_STATE_NONE state.
@deprecated Use @c
::ArResolveAnchorOnTerrainFuture_getResultTerrainAnchorState.
```

<a id="sym-1819188"></a>

## ArResolveAnchorOnTerrainFuture_acquireResultAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7040 · prototype

```
void ArResolveAnchorOnTerrainFuture_acquireResultAnchor(const ArSession * session,const ArResolveAnchorOnTerrainFuture * future,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArResolveAnchorOnTerrainFuture
Gets the resolved Terrain anchor. If the operation isn't done yet or the
operation failed, this will be @c NULL. The caller must release the anchor
using @c ::ArAnchor_release.

@param[in] session     The ARCore session.
@param[in] future      The handle for the asynchronous operation.
@param[out] out_anchor The anchor.
```

<a id="sym-1819189"></a>

## ArResolveAnchorOnTerrainFuture_getResultTerrainAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7051 · prototype

```
void ArResolveAnchorOnTerrainFuture_getResultTerrainAnchorState(const ArSession * session,const ArResolveAnchorOnTerrainFuture * future,ArTerrainAnchorState * out_terrain_anchor_state)
```

Комментарий исходника

```
@ingroup ArResolveAnchorOnTerrainFuture
Gets the result status of the resolving operation, if the operation is done.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_terrain_anchor_state The result status.
```

<a id="sym-1819190"></a>

## ArEarth_resolveAnchorOnTerrainAsync

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7133 · prototype

```
ArStatus ArEarth_resolveAnchorOnTerrainAsync(ArSession * session,ArEarth * earth,double latitude,double longitude,double altitude_above_terrain,const float * eus_quaternion_4,void * context,ArResolveAnchorOnTerrainCallback callback,ArResolveAnchorOnTerrainFuture ** out_future)
```

Комментарий исходника

```
@ingroup ArEarth
Asynchronously creates an anchor at a specified horizontal position and
altitude relative to the horizontal position’s terrain. See the <a
href="https://developers.google.com/ar/develop/geospatial/c/anchors#terrain-anchors">Terrain
anchors developer guide</a> for more information.

The specified altitude is interpreted to be relative to the Earth's terrain
(or floor) at the specified latitude/longitude geodetic coordinates, rather
than relative to the WGS-84 ellipsoid. Specifying an altitude of 0 will
position the anchor directly on the terrain (or floor) whereas specifying a
positive altitude will position the anchor above the terrain (or floor),
against the direction of gravity.

This launches an asynchronous operation used to query the Google Cloud
ARCore API. See @c ::ArFuture for information on obtaining results and
cancelling the operation.

You may resolve multiple anchors at a time, but a session cannot
be tracking more than 100 Terrain and Rooftop anchors at time. Attempting to
resolve more than 100 Terrain or Rooftop anchors will result in resolve
calls returning status @c #AR_ERROR_RESOURCE_EXHAUSTED.

Creating a terrain anchor requires an active @c ::ArEarth for which the @c
::ArEarthState is @c #AR_EARTH_STATE_ENABLED and @c ::ArTrackingState is @c
#AR_TRACKING_STATE_TRACKING. If it is not, then this function returns @c
#AR_ERROR_ILLEGAL_STATE. This call also requires a working internet
connection to communicate with the ARCore API on Google Cloud. ARCore will
continue to retry if it is unable to establish a connection to the ARCore
service.

Latitude and longitude are defined by the
<a href="https://en.wikipedia.org/wiki/World_Geodetic_System">WGS84
specification</a>.

The rotation provided by @p eus_quaternion_4 is a rotation with respect to
an east-up-south coordinate frame. An identity rotation will have the anchor
oriented such that X+ points to the east, Y+ points up away from the center
of the earth, and Z+ points to the south.

@param[in] session          The ARCore session.
@param[in] earth            The @c ::ArEarth handle.
@param[in] latitude         The latitude of the anchor relative to the
WGS-84 ellipsoid.
@param[in] longitude        The longitude of the anchor relative to the
WGS-84 ellipsoid.
@param[in] altitude_above_terrain The altitude of the anchor above the
Earth's terrain (or floor).
@param[in] eus_quaternion_4 The rotation quaternion as {qx, qy, qx, qw}.
@param[in] context An optional void pointer passed when using a @ref
future_callback "callback".
@param[in] callback A @ref future_callback "callback function".
@param[out] out_future An optional @c ::ArFuture which can be @ref
future_polling "polled".
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_ILLEGAL_STATE if @c ::ArEarthState is not
@c #AR_EARTH_STATE_ENABLED.
- @c #AR_ERROR_INVALID_ARGUMENT if @p latitude is outside the allowable
range, or if either @p session, @p earth, or @p eus_quaternion_4 is @c
NULL, or both @p callback and @p out_future are @c NULL.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many anchors (counting both Terrain
and Rooftop anchors) are currently held or are being resolved.
```

<a id="sym-1819191"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7148 · function

```
AR_DEFINE_ENUM(ArRooftopAnchorState)
```

Текст тела в диапазоне Ctags · строки 7148–7174

```
7150 Строка реализации — AR_ROOFTOP_ANCHOR_STATE_NONE = 0,
7152 Строка реализации — AR_ROOFTOP_ANCHOR_STATE_SUCCESS = 1,
7156 Строка реализации — AR_ROOFTOP_ANCHOR_STATE_ERROR_INTERNAL = -1,
7169 Строка реализации — AR_ROOFTOP_ANCHOR_STATE_ERROR_NOT_AUTHORIZED = -2,
7173 Строка реализации — AR_ROOFTOP_ANCHOR_STATE_ERROR_UNSUPPORTED_LOCATION = -3,
```

<a id="sym-1819192"></a>

## ArResolveAnchorOnRooftopFuture_acquireResultAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7184 · prototype

```
void ArResolveAnchorOnRooftopFuture_acquireResultAnchor(const ArSession * session,const ArResolveAnchorOnRooftopFuture * future,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArResolveAnchorOnRooftopFuture
Gets the resolved Rooftop anchor. If the operation isn't done yet or the
operation failed, this will be @c NULL. The caller must release the anchor
using @c ::ArAnchor_release.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_anchor The anchor.
```

<a id="sym-1819193"></a>

## ArResolveAnchorOnRooftopFuture_getResultRooftopAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7195 · prototype

```
void ArResolveAnchorOnRooftopFuture_getResultRooftopAnchorState(const ArSession * session,const ArResolveAnchorOnRooftopFuture * future,ArRooftopAnchorState * out_rooftop_anchor_state)
```

Комментарий исходника

```
@ingroup ArResolveAnchorOnRooftopFuture
Gets the result status of the resolving operation, if the operation is done.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_rooftop_anchor_state The result status.
```

<a id="sym-1819194"></a>

## ArEarth_resolveAnchorOnRooftopAsync

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7289 · prototype

```
ArStatus ArEarth_resolveAnchorOnRooftopAsync(ArSession * session,ArEarth * earth,double latitude,double longitude,double altitude_above_rooftop,const float * eus_quaternion_4,void * context,ArResolveAnchorOnRooftopCallback callback,ArResolveAnchorOnRooftopFuture ** out_future)
```

Комментарий исходника

```
@ingroup ArEarth
Asynchronously creates an anchor at a specified horizontal position and
altitude relative to the horizontal position’s rooftop. See the <a
href="https://developers.google.com/ar/develop/geospatial/c/anchors#rooftop-anchors">Rooftop
anchors developer guide</a> for more information.

The specified @p altitude_above_rooftop is interpreted to be relative to the
top of a building at the given horizontal location, rather than relative to
the WGS84 ellipsoid. If there is no building at the given location, then the
altitude is interpreted to be relative to the terrain instead. Specifying an
altitude of 0 will position the anchor directly on the rooftop whereas
specifying a positive altitude will position the anchor above the rooftop,
against the direction of gravity.

This launches an asynchronous operation used to query the Google Cloud
ARCore API. See @c ::ArFuture for information on obtaining results and
cancelling the operation.

You may resolve multiple anchors at a time, but a session cannot
be tracking more than 100 Terrain and Rooftop anchors at time. Attempting to
resolve more than 100 Terrain or Rooftop anchors will result in resolve
calls returning status @c #AR_ERROR_RESOURCE_EXHAUSTED.

Creating a Rooftop anchor requires an active @c ::ArEarth for which the @c
::ArEarthState is @c #AR_EARTH_STATE_ENABLED and @c ::ArTrackingState is @c
#AR_TRACKING_STATE_TRACKING. If it is not, then this function returns @c
#AR_ERROR_ILLEGAL_STATE. This call also requires a working internet
connection to communicate with the ARCore API on Google Cloud. ARCore will
continue to retry if it is unable to establish a connection to the ARCore
service.

Latitude and longitude are defined by the
<a href="https://en.wikipedia.org/wiki/World_Geodetic_System">WGS84
specification</a>.

The rotation provided by @p eus_quaternion_4 is a rotation with respect to
an east-up-south coordinate frame. An identity rotation will have the anchor
oriented such that X+ points to the east, Y+ points up away from the center
of the earth, and Z+ points to the south.

To create an anchor that has the +Z axis pointing in the same direction as
heading obtained from @c ::ArGeospatialPose, use the following formula:

\code
{qx, qy, qz, qw} = {0, sin((pi - heading * M_PI / 180.0) / 2), 0, cos((pi -
heading * M_PI / 180.0) / 2)}}.
\endcode

@param[in] session          The ARCore session.
@param[in] earth            The @c ::ArEarth handle.
@param[in] latitude         The latitude of the anchor relative to the
WGS-84 ellipsoid.
@param[in] longitude        The longitude of the anchor relative to the
WGS-84 ellipsoid.
@param[in] altitude_above_rooftop The altitude of the anchor above the
Earth's rooftop.
@param[in] eus_quaternion_4 The rotation quaternion as {qx, qy, qx, qw}.
@param[in] context An optional void pointer passed when using a @ref
future_callback "callback".
@param[in] callback A @ref future_callback "callback function".
@param[out] out_future An optional @c ::ArFuture which can be @ref
future_polling "polled".
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_ILLEGAL_STATE if @p earth is @c #AR_TRACKING_STATE_STOPPED
and
@c ::ArEarthState is not AR_EARTH_STATE_ENABLED due to @c
#AR_GEOSPATIAL_MODE_DISABLED configured on the @c ::ArSession.
Reacquire @c ::ArEarth if geospatial mode was reenabled.
- @c #AR_ERROR_INVALID_ARGUMENT if @p latitude is outside the allowable
range, or if either @p session, @p earth, or @p eus_quaternion_4 is @c
NULL, or both @p callback and @p out_future are null.
- @c #AR_ERROR_RESOURCE_EXHAUSTED if too many Rooftop and Terrain anchors
are currently held.
```

<a id="sym-1819195"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7304 · function

```
AR_DEFINE_ENUM(ArVpsAvailability)
```

Текст тела в диапазоне Ctags · строки 7304–7324

```
7307 Строка реализации — AR_VPS_AVAILABILITY_UNKNOWN = 0,
7309 Строка реализации — AR_VPS_AVAILABILITY_AVAILABLE = 1,
7311 Строка реализации — AR_VPS_AVAILABILITY_UNAVAILABLE = 2,
7313 Строка реализации — AR_VPS_AVAILABILITY_ERROR_INTERNAL = -1,
7316 Строка реализации — AR_VPS_AVAILABILITY_ERROR_NETWORK_CONNECTION = -2,
7321 Строка реализации — AR_VPS_AVAILABILITY_ERROR_NOT_AUTHORIZED = -3,
7323 Строка реализации — AR_VPS_AVAILABILITY_ERROR_RESOURCE_EXHAUSTED = -4,
```

<a id="sym-1819196"></a>

## ArAsFuture

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7358 · function

```
ArFuture * ArAsFuture(ArVpsAvailabilityFuture * future)
```

AST · строки 7358–7360

```
7359 Возвращает reinterpret_cast<ArFuture *>(future)
```

<a id="sym-1819197"></a>

## ArSession_checkVpsAvailabilityAsync

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7394 · prototype

```
ArStatus ArSession_checkVpsAvailabilityAsync(ArSession * session,double latitude_degrees,double longitude_degrees,void * context,ArVpsAvailabilityCallback callback,ArVpsAvailabilityFuture ** out_future)
```

Комментарий исходника

```
@ingroup ArSession
Gets the availability of the Visual Positioning System (VPS) at a specified
horizontal position. The availability of VPS in a given location helps to
improve the quality of Geospatial localization and tracking accuracy. See <a
href="https://developers.google.com/ar/develop/c/geospatial/check-vps-availability">Check
VPS Availability</a> for more details.

This launches an asynchronous operation used to query the Google Cloud
ARCore API. See @c ::ArFuture for information on obtaining results and
cancelling the operation.

This may be called without first calling @c ::ArSession_resume
or @c ::ArSession_configure, for example to present an "Enter AR" button
only when VPS is available.

Your app must be properly set up to communicate with the Google Cloud ARCore
API in order to obtain a result from this call.

@param[in] session             The ARCore session.
@param[in] latitude_degrees    The latitude to query, in degrees.
@param[in] longitude_degrees   The longitude to query, in degrees.
@param[in] context An optional void pointer passed when using a @ref
future_callback "callback".
@param[in] callback A @ref future_callback "callback function".
@param[out] out_future An optional @c ::ArFuture which can be @ref
future_polling "polled".
@return @c #AR_SUCCESS, or any of:
- @c #AR_ERROR_INTERNET_PERMISSION_NOT_GRANTED if the @c INTERNET permission
has not been granted.
- @c #AR_ERROR_INVALID_ARGUMENT if @p session is null, or both @p callback
and @p out_future are null.
```

<a id="sym-1819198"></a>

## ArVpsAvailabilityFuture_getState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7408 · prototype

```
void ArVpsAvailabilityFuture_getState(const ArSession * session,const ArVpsAvailabilityFuture * future,ArFutureState * out_state)
```

Комментарий исходника

```
@ingroup ArVpsAvailabilityFuture
Gets the state of an asynchronous operation.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_state The state of the operation.
```

<a id="sym-1819199"></a>

## ArVpsAvailabilityFuture_getResult

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7421 · prototype

```
void ArVpsAvailabilityFuture_getResult(const ArSession * session,const ArVpsAvailabilityFuture * future,ArVpsAvailability * out_result_availability)
```

Комментарий исходника

```
@ingroup ArVpsAvailabilityFuture
Returns the result of an asynchronous operation. The returned result is only
valid when @c ::ArFuture_getState returns @c #AR_FUTURE_STATE_DONE.

@param[in] session The ARCore session.
@param[in] future The handle for the asynchronous operation.
@param[out] out_result_availability The result of the operation, if the
Future's state is @c #AR_FUTURE_STATE_DONE.
```

<a id="sym-1819200"></a>

## ArVpsAvailabilityFuture_cancel

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7436 · prototype

```
void ArVpsAvailabilityFuture_cancel(const ArSession * session,ArVpsAvailabilityFuture * future,int32_t * out_was_cancelled)
```

Комментарий исходника

```
@ingroup ArVpsAvailabilityFuture
Tries to cancel execution of this operation. @p out_was_cancelled will be
set to 1 if the operation was cancelled by this invocation, and in that case
it is a best practice to free @c context memory provided to @c
::ArSession_checkVpsAvailabilityAsync.

@param[in] session The ARCore session.
@param[in] future The handle for the asynchronous operation.
@param[out] out_was_cancelled Set to 1 if this invocation successfully
cancelled the operation, 0 otherwise. This may be null.
```

<a id="sym-1819201"></a>

## ArVpsAvailabilityFuture_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7446 · prototype

```
void ArVpsAvailabilityFuture_release(ArVpsAvailabilityFuture * future)
```

Комментарий исходника

```
@ingroup ArVpsAvailabilityFuture
Releases a reference to a future. This does not mean that the operation will
be terminated - see @c ::ArFuture_cancel.

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1819202"></a>

## ArGeospatialPose_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7458 · prototype

```
void ArGeospatialPose_create(const ArSession * session,ArGeospatialPose ** out_pose)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Allocates and initializes a new instance. This function may be used in cases
where an instance of this type needs to be created to receive a pose.
It must be destroyed with @c ::ArGeospatialPose_destroy after use.

@param[in] session an @c ::ArSession instance.
@param[out] out_pose the new pose.
```

<a id="sym-1819203"></a>

## ArGeospatialPose_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7465 · prototype

```
void ArGeospatialPose_destroy(ArGeospatialPose * pose)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Releases memory used by the given @p pose object.

@param[in] pose the pose to destroy.
```

<a id="sym-1819204"></a>

## ArGeospatialPose_getLatitudeLongitude

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7478 · prototype

```
void ArGeospatialPose_getLatitudeLongitude(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_latitude_degrees,double * out_longitude_degrees)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's latitude and longitude in degrees, with
positive values being north of the equator and east of the prime meridian,
as defined by the <a
href="https://en.wikipedia.org/wiki/World_Geodetic_System">WGS84
specification</a>.

@param[in]    session                The ARCore session.
@param[in]    geospatial_pose        The geospatial pose.
@param[out]   out_latitude_degrees   The latitude of the pose in degrees.
@param[out]   out_longitude_degrees  The longitude of the pose in degrees.
```

<a id="sym-1819205"></a>

## ArGeospatialPose_getHorizontalAccuracy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7504 · prototype

```
void ArGeospatialPose_getHorizontalAccuracy(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_horizontal_accuracy_meters)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's estimated horizontal accuracy in meters
with respect to latitude and longitude.

We define horizontal accuracy as the radius of the 68th percentile
confidence level around the estimated horizontal location. In other words,
if you draw a circle centered at this @c ::ArGeospatialPose's latitude and
longitude, and with a radius equal to the horizontal accuracy, then there is
a 68% probability that the true location is inside the circle. Larger
numbers indicate lower accuracy.

For example, if the latitude is 10, longitude is 10, and @p
out_horizontal_accuracy_meters is 15, then there is a 68% probability that
the true location is within 15 meters of the (10°, 10°) latitude/longitude
coordinate.

@param[in]    session                        The ARCore session.
@param[in]    geospatial_pose                The geospatial pose.
@param[out]   out_horizontal_accuracy_meters The estimated horizontal
accuracy of this @c ::ArGeospatialPose, radial, in meters.
```

<a id="sym-1819206"></a>

## ArGeospatialPose_getAltitude

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7518 · prototype

```
void ArGeospatialPose_getAltitude(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_altitude_meters)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's altitude in meters as elevation above the
<a href="https://en.wikipedia.org/wiki/World_Geodetic_System">WGS84
ellipsoid</a>.

@param[in]    session                The ARCore session.
@param[in]    geospatial_pose        The Geospatial pose.
@param[out]   out_altitude_meters    The altitude of the pose in meters
above the WGS84 ellipsoid.
```

<a id="sym-1819207"></a>

## ArGeospatialPose_getVerticalAccuracy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7540 · prototype

```
void ArGeospatialPose_getVerticalAccuracy(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_vertical_accuracy_meters)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's estimated altitude accuracy.

We define vertical accuracy as the radius of the 68th percentile confidence
level around the estimated altitude. In other words, there is a 68%
probability that the true altitude is within @p out_vertical_accuracy_meters
of this @c ::ArGeospatialPose's altitude (above or below). Larger numbers
indicate lower accuracy.

For example, if this @c ::ArGeospatialPose's
altitude is 100 meters, and @p out_vertical_accuracy_meters is 20 meters,
there is a 68% chance that the true altitude is within 20 meters of 100
meters.

@param[in]    session                    The ARCore session.
@param[in]    geospatial_pose            The Geospatial pose.
@param[out] out_vertical_accuracy_meters The estimated vertical accuracy in
meters.
```

<a id="sym-1819208"></a>

## ArGeospatialPose_getHeading

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7580 · prototype

```
void ArGeospatialPose_getHeading(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_heading_degrees)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's heading.

This function will return valid values for @c ::ArGeospatialPose's
from @c ::ArEarth_getCameraGeospatialPose and returns 0 for all other @c
::ArGeospatialPose objects.

Heading is specified in degrees clockwise from true north and approximates
the direction the device is facing. The value returned when facing north is
0°, when facing east is 90°, when facing south is +/-180°, and when facing
west is -90°.

The heading approximation is based on the rotation of the device in its
current orientation mode (i.e., portrait or landscape) and pitch. For
example, when the device is held vertically or upright, the heading is based
on the camera optical axis. If the device is held horizontally, looking
downwards, the heading is based on the top of the device, with respect to
the orientation mode.

Note: Heading is currently only supported in the device's default
orientation mode, which is portrait mode for most supported devices.

@param[in]    session                The ARCore session.
@param[in]    geospatial_pose        The Geospatial pose.
@param[out]   out_heading_degrees    The heading component of this pose's
orientation in [-180.0, 180.0] degree range.

@deprecated This function has been deprecated in favor of
@c ::ArGeospatialPose_getEastUpSouthQuaternion, which provides orientation
values in 3D space. To determine a value analogous to the heading value,
calculate the yaw, pitch, and roll values from @c
::ArGeospatialPose_getEastUpSouthQuaternion. When the device is pointing
downwards, i.e. perpendicular to the ground, heading is analoguous to roll,
and when the device is upright in the device's default orientation mode,
heading is analogous to yaw.
```

<a id="sym-1819209"></a>

## ArGeospatialPose_getHeadingAccuracy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7612 · prototype

```
void ArGeospatialPose_getHeadingAccuracy(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_heading_accuracy_degrees)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's estimated heading accuracy.

This function will return valid values for @c ::ArGeospatialPose's
from @c ::ArEarth_getCameraGeospatialPose and returns 0 for all other @c
::ArGeospatialPose's objects.

We define heading accuracy as the estimated radius of the 68th percentile
confidence level around @c ::ArGeospatialPose_getHeading. In other words,
there is a 68% probability that the true heading is within @p
out_heading_accuracy_degrees of this @c ::ArGeospatialPose's heading. Larger
numbers indicate lower accuracy.

For example, if the estimated heading is 60°, and @p
out_heading_accuracy_degrees is 10°, then there is a 68% probability of the
true heading being between 50° and 70°.

@param[in]    session                      The ARCore session.
@param[in]    geospatial_pose              The geospatial pose.
@param[out]   out_heading_accuracy_degrees The accuracy of the heading
confidence in degrees.

@deprecated This function has deprecated in favor of @c
::ArGeospatialPose_getOrientationYawAccuracy, which provides the accuracy
analogous to the heading accuracy when the device is held upright in the
default orientation mode.
```

<a id="sym-1819210"></a>

## ArGeospatialPose_getEastUpSouthQuaternion

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7628 · prototype

```
void ArGeospatialPose_getEastUpSouthQuaternion(const ArSession * session,const ArGeospatialPose * geospatial_pose,float * out_quaternion_4)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Extracts the orientation from a Geospatial pose. It represents rotation of
the target with respect to the east-up-south coordinates. That is, X+ points
east, Y+ points up, and Z+ points south. Right handed coordinate system.

@param[in]  session          The ARCore session.
@param[in]  geospatial_pose  The geospatial pose.
@param[out] out_quaternion_4 A pointer of 4 float values, which will store
the quaternion values as [x, y, z, w].
```

<a id="sym-1819211"></a>

## ArGeospatialPose_getOrientationYawAccuracy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7654 · prototype

```
void ArGeospatialPose_getOrientationYawAccuracy(const ArSession * session,const ArGeospatialPose * geospatial_pose,double * out_orientation_yaw_accuracy_degrees)
```

Комментарий исходника

```
@ingroup ArGeospatialPose
Gets the @c ::ArGeospatialPose's estimated orientation yaw angle accuracy.
Yaw rotation is the angle between the pose's compass direction and
north, and can be determined from @c
::ArGeospatialPose_getEastUpSouthQuaternion.

We define yaw accuracy as the estimated radius of the 68th percentile
confidence level around yaw angles from
@c ::ArGeospatialPose_getEastUpSouthQuaternion. In other words, there is a
68% probability that the true yaw angle is within
@p out_orientation_yaw_accuracy_degrees of this @c ::ArGeospatialPose's
rotation. Larger numbers indicate lower accuracy.

For example, if the estimated yaw angle is 60°, and @p
out_orientation_yaw_accuracy_degrees is 10°, then there is a 68% probability
of the true yaw angle being between 50° and 70°.

@param[in]    session                      The ARCore session.
@param[in]    geospatial_pose              The Geospatial pose.
@param[out]   out_orientation_yaw_accuracy_degrees The accuracy of the
orientation confidence in degrees.
```

<a id="sym-1819212"></a>

## ArStreetscapeGeometry_getMeshPose

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7665 · prototype

```
void ArStreetscapeGeometry_getMeshPose(const ArSession * session,const ArStreetscapeGeometry * streetscape_geometry,ArPose * out_pose)
```

Комментарий исходника

```
@ingroup ArStreetscapeGeometry
Gets the origin pose of the @p streetscape_geometry. This pose
should be applied to all the points in the geometry from @c
::ArStreetscapeGeometry_acquireMesh.
```

<a id="sym-1819213"></a>

## ArStreetscapeGeometry_getType

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7672 · prototype

```
void ArStreetscapeGeometry_getType(const ArSession * session,const ArStreetscapeGeometry * streetscape_geometry,ArStreetscapeGeometryType * out_type)
```

Комментарий исходника

```
@ingroup ArStreetscapeGeometry
Gets the @c ::ArStreetscapeGeometryType corresponding to this geometry.
```

<a id="sym-1819214"></a>

## ArStreetscapeGeometry_getQuality

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7679 · prototype

```
void ArStreetscapeGeometry_getQuality(const ArSession * session,const ArStreetscapeGeometry * streetscape_geometry,ArStreetscapeGeometryQuality * out_quality)
```

Комментарий исходника

```
@ingroup ArStreetscapeGeometry
Gets the @c ::ArStreetscapeGeometryQuality corresponding to this geometry.
```

<a id="sym-1819215"></a>

## ArStreetscapeGeometry_acquireMesh

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7690 · prototype

```
void ArStreetscapeGeometry_acquireMesh(const ArSession * session,const ArStreetscapeGeometry * streetscape_geometry,ArMesh ** out_mesh)
```

Комментарий исходника

```
@ingroup ArStreetscapeGeometry
Acquires a polygon @c ::ArMesh that corresponds to this geometry. A @c
::ArMesh describes the geometry as a collection of polygons which should be
transformed by @c ::ArStreetscapeGeometry_getMeshPose.

@c ::ArMesh must be released by calling @c ::ArMesh_release.
```

<a id="sym-1819216"></a>

## ArImageMetadata_getAllKeys

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7758 · prototype

```
void ArImageMetadata_getAllKeys(const ArSession * session,const ArImageMetadata * image_metadata,int32_t * out_number_of_tags,const uint32_t ** out_tags)
```

Комментарий исходника

```
@ingroup ArImageMetadata
Retrieves the list of the supported image metadata tags that can be queried
for their value.

The @p out_tags list remains valid until @p image_metadata is released via
@c ::ArImageMetadata_release.

@param[in]  session             The ARCore session.
@param[in]  image_metadata      @c ::ArImageMetadata struct obtained from
@c ::ArFrame_acquireImageMetadata.
@param[out] out_number_of_tags  Number of metadata tags returned in the
list.
@param[out] out_tags            The data pointer to the beginning of the
list of @c uint32_t tags.
TODO(b/161001774) Finalize documentation
```

<a id="sym-1819217"></a>

## ArImageMetadata_getConstEntry

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 7784 · prototype

```
ArStatus ArImageMetadata_getConstEntry(const ArSession * session,const ArImageMetadata * image_metadata,uint32_t tag,ArImageMetadata_const_entry * out_metadata_entry)
```

Комментарий исходника

```
@ingroup ArImageMetadata
Get a metadata entry for the provided @c ::ArImageMetadata and tag.

The returned @p out_metadata_entry remains valid until the provided @p
image_metadata is released via @c ::ArImageMetadata_release.

@param[in]  session             The ARCore session.
@param[in]  image_metadata      @c ::ArImageMetadata struct obtained from
@c ::ArFrame_acquireImageMetadata.
@param[in]  tag                 The desired @c uint32_t metadata tag to be
retrieved from the provided @c ::ArImageMetadata struct.
@param[out] out_metadata_entry  The @c ::ArImageMetadata_const_entry struct
to which the metadata tag data should be written to, updated only when
function returns @c #AR_SUCCESS.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_INVALID_ARGUMENT - if either @p session, @p image_metadata or
@p out_metadata_entry is null.
- @c #AR_ERROR_METADATA_NOT_FOUND - if @p image_metadata does not contain an
entry of the @p tag value.
TODO(b/161001774) Finalize documentation
```

<a id="sym-1819218"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 41 · function

```
AR_DEFINE_ENUM(ArStatus)
```

Текст тела в диапазоне Ctags · строки 41–62

```
43 Строка реализации — AR_SUCCESS = 0,
47 Строка реализации — AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE = -101,
51 Строка реализации — AR_ERROR_INVALID_ARGUMENT = -1,
55 Строка реализации — AR_ERROR_NOT_TRACKING = -5,
58 Строка реализации — AR_ERROR_RESOURCE_EXHAUSTED = -11,
61 Строка реализации — AR_ERROR_ANCHOR_NOT_SUPPORTED_FOR_HOSTING = -16,
```

<a id="sym-1819219"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 65 · function

```
AR_DEFINE_ENUM(ArTrackingState)
```

Текст тела в диапазоне Ctags · строки 65–79

```
67 Строка реализации — AR_TRACKING_STATE_TRACKING = 0,
74 Строка реализации — AR_TRACKING_STATE_PAUSED = 1,
78 Строка реализации — AR_TRACKING_STATE_STOPPED = 2,
```

<a id="sym-1819220"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 82 · function

```
AR_DEFINE_ENUM(ArCloudAnchorState)
```

AST с фрагментами · строки 82–154

```
84 Операция — AR_CLOUD_ANCHOR_STATE_NONE = 0, /// A hosting/resolving task for the anchor is in progress. Once the task /// completes in the background, the anchor will get a new cloud state after /// the next update() call. AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS = 1, /// A hosting/resolving task for this anchor completed successfully. AR_CLOUD_ANCHOR_STATE_SUCCESS = 2, /// A hosting/resolving task for this anchor finished with an internal /// error. The app should not attempt to recover from this error. AR_CLOUD_ANCHOR_STATE_ERROR_INTERNAL = -1, /// The app cannot communicate with the ARCore Cloud because of an invalid /// or unauthorized API key, or because no API key was provided. AR_CLOUD_ANCHOR_STATE_ERROR_NOT_AUTHORIZED = -2, /// The ARCore Cloud was unreachable. This can happen because of a number of /// reasons. The request sent to the server could have timed out with no /// response, there could be a bad network connection, DNS unavailability, /// firewall issues, or anything that could affect the device's ability to
    /// connect to the ARCore Cloud.
    /// @deprecated This error will no longer occur in ARCore SDK 1.12 or later.
    /// For hosted anchors, the new ERROR_HOSTING_SERVICE_UNAVAILABLE state
    /// may be returned instead.
    AR_CLOUD_ANCHOR_STATE_ERROR_SERVICE_UNAVAILABLE
        __attribute__((deprecated("Deprecated in ARCore SDK 1.12. "
                                  "See the CHANGELOG to learn more."))) = -3,

    /// The application has exhausted the request quota allotted to the given
    /// API key. The developer should request additional quota for the ARCore
    /// Cloud for their API key from the Google Developers Console.
    AR_CLOUD_ANCHOR_STATE_ERROR_RESOURCE_EXHAUSTED = -4,

    /// Hosting failed, because the server could not successfully process the
    /// dataset for the given anchor. The developer should try again after the
    /// device has gathered more data from the environment.
    AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_DATASET_PROCESSING_FAILED = -5,

    /// Resolving failed, because the ARCore Cloud could not find the provided
    /// cloud anchor ID.
    AR_CLOUD_ANCHOR_STATE_ERROR_CLOUD_ID_NOT_FOUND = -6,

    /// The server could not match the visual features provided by ARCore
    /// against the localization dataset of the requested cloud anchor ID. This
    /// means that the anchor pose being requested was likely not created in the
    /// user's surroundings. /// @deprecated This error will no longer occur in ARCore SDK 1.12 or later. AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_LOCALIZATION_NO_MATCH __attribute__((deprecated("Deprecated in ARCore SDK 1.12. " "See the CHANGELOG to learn more."))) = -7, /// The anchor could not be resolved because the SDK used to host the anchor /// was newer than and incompatible with the version being used to acquire /// it. AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_OLD = -8, /// The anchor could not be acquired because the SDK used to host the anchor /// was older than and incompatible with the version being used to acquire /// it. AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_NEW = -9, /// The ARCore Cloud was unreachable. This can happen because of a number of /// reasons. For example, the device is in airplane mode or has no working /// network connection. A request sent to the server could have timed out /// with no response, there could be a bad network connection, DNS /// unavailability, firewall issues, or anything that could affect the /// device's ability to connect to the ARCore Cloud. AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_SERVICE_UNAVAILABLE = -10
```

<a id="sym-1819221"></a>

## ArSession_create

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 175 · prototype

```
ArStatus ArSession_create(const char * api_key,const char * bundle_identifier,ArSession ** out_session_pointer)
```

Комментарий исходника

```
Constructs a new ArSession. Multiple instances may be created, although this
is not recommended.

@param[in] api_key Your API key for the ARCore Cloud Anchor service. Must be
a 0-terminated string or NULL.
@param[in] bundle_identifier The bundle identifier registered with your API
key. If NULL, defaults to the value of
[[NSBundle mainBundle] bundleIdentifier]. Must be a 0-terminated string
or NULL.
@param[out] out_session_pointer Out parameter for new ArSession.
@return AR_SUCCESS on success. Possible error values:
- #AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE - this device is not supported.
- #AR_ERROR_INVALID_ARGUMENT - invalid API key or NULL out param.
```

<a id="sym-1819222"></a>

## ArSession_destroy

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 181 · prototype

```
void ArSession_destroy(ArSession * session)
```

Комментарий исходника

```
Releases resources used by an ARCore iOS session.

@param[in] session The ARCore iOS session.
```

<a id="sym-1819223"></a>

## ArSession_reportEngineType

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 188 · prototype

```
void ArSession_reportEngineType(ArSession * session,const char * engine_type,const char * engine_version)
```

Комментарий исходника

```
Report engine usage for analytics.

@param[in] session The ARCore iOS session.
@param[in] engine_type The engine type, e.g. 'Unity'.
@param[in] engine_version The engine version string.
```

<a id="sym-1819224"></a>

## ArSession_updateAndAcquireArFrame

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 206 · prototype

```
ArStatus ArSession_updateAndAcquireArFrame(ArSession * session,ARKitFrame * arkit_frame,ArFrame ** out_ar_frame)
```

Комментарий исходника

```
Feeds an ARKitFrame to the ArSession and gets back the corresponding
ArFrame. This may be called inside an update loop method. This must be
called at >= 30fps, and if possible, every single ARKitFrame should be
passed. If the ARKitFrame passed in is the same as the previous one, the
same instance of ArFrame will be returned (however, you will have to release
it again).

@param[in] session The ARCore iOS session
@param[in] arkit_frame ARKitFrame to feed to the ArSession.
@param[out] out_ar_frame Out param for returned ArFrame.
@return AR_SUCCESS on success. Possible error values:
- #AR_ERROR_INVALID_ARGUMENT - one of the arguments is NULL, or the frame is
older than a previously passed-in frame. This should not occur if
calling synchronously from update loop method or ARSessionDelegate
didUpdateFrame: method, and not calling from anywhere else.
```

<a id="sym-1819225"></a>

## ArSession_hostAndAcquireNewCloudAnchor

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 219 · prototype

```
ArStatus ArSession_hostAndAcquireNewCloudAnchor(ArSession * session,const ARKitAnchor * arkit_anchor,ArAnchor ** out_cloud_anchor)
```

Комментарий исходника

```
Hosts an ARKitAnchor and acquires the resulting new ArAnchor.

@param[in] session The ARCore iOS session
@param[in] arkit_anchor The ARKit anchor to host.
@param[out] out_cloud_anchor Out param for returned ArAnchor.
@return AR_SUCCESS on success. Possible error values:
- #AR_ERROR_INVALID_ARGUMENT - one of the arguments is NULL.
- #AR_ERROR_NOT_TRACKING - bad current tracking state.
- #AR_ERROR_RESOURCE_EXHAUSTED - tried to create too many Cloud Anchors.
```

<a id="sym-1819226"></a>

## ArSession_resolveAndAcquireNewCloudAnchor

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 235 · prototype

```
ArStatus ArSession_resolveAndAcquireNewCloudAnchor(ArSession * session,const char * cloud_anchor_id,ArAnchor ** out_cloud_anchor)
```

Комментарий исходника

```
Resolves a cloud anchor and acquires the resulting new ArAnchor. If
resolving fails, the anchor will be automatically removed from the session
and its tracking state will be set to AR_TRACKING_STATE_STOPPED.

@param[in] session The ARCore iOS session
@param[in] cloud_anchor_id The cloud anchor identifier. Must be a non-empty
0-terminated string.
@param[out] out_cloud_anchor Out param for returned ArAnchor.
@return AR_SUCCESS on success. Possible error values:
- #AR_ERROR_INVALID_ARGUMENT - one of the arguments is NULL, or
cloud_anchor_id is the empty string.
- #AR_ERROR_RESOURCE_EXHAUSTED - tried to create too many Cloud Anchors.
```

<a id="sym-1819227"></a>

## ArSession_getAllAnchors

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 246 · prototype

```
void ArSession_getAllAnchors(const ArSession * session,ArAnchorList * out_anchor_list)
```

Комментарий исходника

```
Returns all known ARCore anchors. Anchors forgotten by ARCore due to a call
to ArAnchor_detach() or entering the STOPPED state will not be returned.

@param[in] session The ARCore iOS session.
@param[out] out_anchor_list The list to fill. This list must have already
been allocated with ArAnchorList_create(). If previously used, the list
will first be cleared.
```

<a id="sym-1819228"></a>

## ArFrame_getTimestamp

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 259 · prototype

```
void ArFrame_getTimestamp(const ArSession * session,const ArFrame * frame,int64_t * out_timestamp_ns)
```

Комментарий исходника

```
Gets the timestamp of the ArFrame. This is equal to the timestamp of the
corresponding ARKitFrame but converted to nanoseconds.

@param[in] session The ARCore iOS session
@param[in] frame The ArFrame acquired from
ArSession_updateAndAcquireArFrame().
@param[out] out_timestamp_ns Out param for returned timestamp in
nanoseconds. Defaults to 0 if frame is NULL.
```

<a id="sym-1819229"></a>

## ArFrame_getUpdatedAnchors

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 270 · prototype

```
void ArFrame_getUpdatedAnchors(const ArSession * session,const ArFrame * frame,ArAnchorList * out_anchor_list)
```

Комментарий исходника

```
Gets the set of anchors that were changed by the call to
ArSession_updateAndAcquireArFrame() that produced this ArFrame.

@param[in] session The ARCore iOS session.
@param[in] frame The ArFrame.
@param[out] out_anchor_list The list to fill. This list must have already
been allocated with ArAnchorList_create(). If previously used, the list
will first be cleared.
```

<a id="sym-1819230"></a>

## ArFrame_release

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 276 · prototype

```
void ArFrame_release(ArFrame * frame)
```

Комментарий исходника

```
Releases an ArFrame acquired by ArSession_updateAndAcquireArFrame.

@param[in] frame The ArFrame to release.
```

<a id="sym-1819231"></a>

## ARKitAnchor_create

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 284 · prototype

```
void ARKitAnchor_create(const ArPose * pose,ARKitAnchor ** out_arkit_anchor)
```

Комментарий исходника

```
Creates an ARKitAnchor using an ArPose.

@param[in] pose ArPose to create an ARKitAnchor with.
@param[out] out_arkit_anchor Out param for ARKitAnchor.
```

<a id="sym-1819232"></a>

## ARKitAnchor_release

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 289 · prototype

```
void ARKitAnchor_release(ARKitAnchor * arkit_anchor)
```

Комментарий исходника

```
Releases an ARKitAnchor created by ARKitAnchor_create.

@param[in] arkit_anchor ARKitAnchor to release.
```

<a id="sym-1819233"></a>

## ArAnchorList_create

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 297 · prototype

```
void ArAnchorList_create(const ArSession * session,ArAnchorList ** out_anchor_list)
```

Комментарий исходника

```
Creates an anchor list object.

@param[in] session The ARCore iOS session.
@param[out] out_anchor_list Out param for anchor list.
```

<a id="sym-1819234"></a>

## ArAnchorList_destroy

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 304 · prototype

```
void ArAnchorList_destroy(ArAnchorList * anchor_list)
```

Комментарий исходника

```
Releases the memory used by an anchor list object, along with all the anchor
references it holds.

@param[in] anchor_list Anchor list to destroy.
```

<a id="sym-1819235"></a>

## ArAnchorList_getSize

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 311 · prototype

```
void ArAnchorList_getSize(const ArSession * session,const ArAnchorList * anchor_list,int32_t * out_size)
```

Комментарий исходника

```
Retrieves the number of anchors in this list.

@param[in] session The ARCore iOS session.
@param[in] anchor_list The anchor list.
@param[out] out_size Out param for size.
```

<a id="sym-1819236"></a>

## ArAnchorList_acquireItem

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 321 · prototype

```
void ArAnchorList_acquireItem(const ArSession * session,const ArAnchorList * anchor_list,int32_t index,ArAnchor ** out_anchor)
```

Комментарий исходника

```
Acquires a reference to an indexed entry in the list. This call must
eventually be matched with a call to ArAnchor_release().

@param[in] session The ARCore iOS session.
@param[in] anchor_list The anchor list.
@param[in] index The index.
@param[out] Out param for ArAnchor.
```

<a id="sym-1819237"></a>

## ArAnchor_getPose

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 337 · prototype

```
void ArAnchor_getPose(const ArSession * session,const ArAnchor * anchor,ArPose * out_pose)
```

Комментарий исходника

```
Retrieves the pose of the anchor in the world coordinate space. The pose
produced by this call may change each time
ArSession_updateAndAcquireArFrame() is called. This pose should only be used
for rendering if ArAnchor_getTrackingState() returns
#AR_TRACKING_STATE_TRACKING.

@param[in] session The ARCore iOS session.
@param[in] anchor The anchor to retrieve the pose of.
@param[out] out_pose An already-allocated ArPose object into which the pose
will be stored.
```

<a id="sym-1819238"></a>

## ArAnchor_getTrackingState

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 345 · prototype

```
void ArAnchor_getTrackingState(const ArSession * session,const ArAnchor * anchor,ArTrackingState * out_tracking_state)
```

Комментарий исходника

```
Retrieves the current tracking state of an anchor.

@param[in] session The ARCore iOS session.
@param[in] anchor The ArAnchor.
@param[out] out_tracking_state Out param for tracking state.
```

<a id="sym-1819239"></a>

## ArAnchor_detach

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 354 · prototype

```
void ArAnchor_detach(ArSession * session,ArAnchor * anchor)
```

Комментарий исходника

```
Removes an anchor from the session. Recommended to prevent ongoing
processing costs for anchors that are no longer needed. This function does
nothing if either argument is NULL.

@param[in] session The ARCore iOS session.
@param[in] anchor  The ArAnchor to remove.
```

<a id="sym-1819240"></a>

## ArAnchor_release

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 361 · prototype

```
void ArAnchor_release(ArAnchor * anchor)
```

Комментарий исходника

```
Releases a reference to an anchor. This does not mean that the anchor will
stop tracking, as it will be obtainable from e.g. ArSession_getAllAnchors()
if any other references exist.

@param[in] anchor Anchor to release.
```

<a id="sym-1819241"></a>

## ArAnchor_acquireCloudAnchorId

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 372 · prototype

```
void ArAnchor_acquireCloudAnchorId(ArSession * session,ArAnchor * anchor,char ** out_cloud_anchor_id)
```

Комментарий исходника

```
Acquires the cloud anchor ID of the anchor. The ID acquired is an ASCII
null-terminated string. The acquired ID must be released after use by the
@c ArString_release function. For anchors with cloud state
#AR_CLOUD_ANCHOR_STATE_NONE or #AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS, this
will always be an empty string.

@param[in] session The ARCore iOS session.
@param[in] anchor The anchor to retrieve the cloud ID of.
@param[out] out_cloud_anchor_id Out param for cloud ID.
```

<a id="sym-1819242"></a>

## ArAnchor_getCloudAnchorState

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 381 · prototype

```
void ArAnchor_getCloudAnchorState(const ArSession * session,const ArAnchor * anchor,ArCloudAnchorState * out_state)
```

Комментарий исходника

```
Gets the current cloud anchor state of the anchor. This state is guaranteed
not to change until update() is called.

@param[in] session The ARCore iOS session.
@param[in] anchor The anchor to retrieve the cloud state of.
@param[out] out_state Out param for cloud anchor state.
```

<a id="sym-1819243"></a>

## ArPose_create

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 398 · prototype

```
void ArPose_create(const ArSession * session,const float * pose_raw,ArPose ** out_pose)
```

Комментарий исходника

```
Allocates and initializes a new pose object. @c pose_raw points to an array
of 7 floats, describing the rotation (quaternion) and translation of the
pose in the same order.

The order of the values is: qx, qy, qz, qw, tx, ty, tz.

If @c pose_raw is NULL, initializes with the identity pose.

@param[in] session The ARCore iOS session.
@param[in] pose_raw The raw pose values, or NULL.
@param[out] out_pose Out param for ArPose.
```

<a id="sym-1819244"></a>

## ArPose_destroy

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 404 · prototype

```
void ArPose_destroy(ArPose * pose)
```

Комментарий исходника

```
Releases memory used by a pose object.

@param[in] pose Pose to release.
```

<a id="sym-1819245"></a>

## ArPose_getPoseRaw

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 412 · prototype

```
void ArPose_getPoseRaw(const ArSession * session,const ArPose * pose,float * out_pose_raw)
```

Комментарий исходника

```
Extracts the quaternion rotation and translation from a pose object.

@param[in] session The ARCore iOS session.
@param[in] pose The pose to extract values from.
@param[out] out_pose_raw Pointer to an array of 7 floats, to be filled with
the quaternion rotation and translation as described in ArPose_create().
```

<a id="sym-1819246"></a>

## ArPose_getMatrix

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 422 · prototype

```
void ArPose_getMatrix(const ArSession * session,const ArPose * pose,float * out_matrix_col_major_4x4)
```

Комментарий исходника

```
Converts a pose into a 4x4 transformation matrix.

@param[in] session The ARCore iOS session.
@param[in] pose The pose to convert.
@param[out] out_matrix_col_major_4x4 Pointer to an array of 16 floats, to be
filled with a column-major homogenous transformation matrix, as used by
OpenGL.
```

<a id="sym-1819247"></a>

## ArString_release

Source/ThirdParty/GoogleARCore/include/arcore_ios_c_api.h, строка 430 · prototype

```
void ArString_release(char * str)
```

Комментарий исходника

```
Releases a string acquired by an ARCore C API function.

@param[in] str String to release.
```

<a id="sym-1819248"></a>

## swappy::CPUTracer::CPUTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 25 · function

```
swappy::CPUTracer::CPUTracer()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1819249"></a>

## swappy::CPUTracer::~CPUTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 27 · function

```
swappy::CPUTracer::~CPUTracer()
```

Передаёт управление joinThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает joinThread()
```

<a id="sym-1819250"></a>

## swappy::CPUTracer::joinThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 29 · function

```
void swappy::CPUTracer::joinThread()
```

AST · строки 29–42

```
30 Объявляет — bool join = false;
31 Если (mThread && mThread->joinable())
32   Объявляет — std::lock_guard<std::mutex> lock(mMutex);
33   Записывает в mTrace значение false
34   Записывает в mRunning значение false
35   Вызывает mCond.notify_one()
36   Записывает в join значение true
38 Если (join)
39   Вызывает mThread->join()
41 Вызывает mThread.reset()
```

<a id="sym-1819251"></a>

## swappy::CPUTracer::startTrace

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 44 · function

```
void swappy::CPUTracer::startTrace()
```

AST · строки 44–56

```
45 Если (TRACE_ENABLED())
46   Объявляет — std::lock_guard<std::mutex> lock(mMutex);
47   Если (!mThread)
48     Записывает в mRunning значение true
49     Записывает в mThread значение std::make_unique<Thread>([this]() { threadMain(); })
51   Записывает в mTrace значение true
52   Вызывает mCond.notify_one()
53 Иначе
54   Вызывает joinThread()
```

<a id="sym-1819252"></a>

## swappy::CPUTracer::startTrace::__anon35a826b70102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 49 · function

```
swappy::CPUTracer::startTrace::__anon35a826b70102()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [this]
49 Вызывает threadMain()
```

<a id="sym-1819253"></a>

## swappy::CPUTracer::endTrace

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 58 · function

```
void swappy::CPUTracer::endTrace()
```

AST · строки 58–66

```
59 Если (TRACE_ENABLED())
60   Объявляет — std::lock_guard<std::mutex> lock(mMutex);
61   Записывает в mTrace значение false
62   Вызывает mCond.notify_one()
63 Иначе
64   Вызывает joinThread()
```

<a id="sym-1819254"></a>

## swappy::CPUTracer::threadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.cpp, строка 68 · function

```
void swappy::CPUTracer::threadMain()
```

Границы Ctags · строки 68–78

```
69 Объявляет — std::unique_lock<std::mutex> lock(mMutex);
70 Цикл с условием — while (mRunning)
71   Если (mTrace)
72     Объявляет — gamesdk::ScopedTrace trace("Swappy: CPU frame time");
73     Вызывает mCond.wait(lock)
74   Иначе
75     Вызывает mCond.wait(lock)
```

<a id="sym-1819255"></a>

## swappy::CPUTracer::CPUTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 29 · prototype

```
swappy::CPUTracer::CPUTracer()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819248)

<a id="sym-1819256"></a>

## swappy::CPUTracer::~CPUTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 30 · prototype

```
swappy::CPUTracer::~CPUTracer()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819249)

<a id="sym-1819257"></a>

## swappy::CPUTracer::CPUTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 32 · prototype

```
swappy::CPUTracer::CPUTracer(CPUTracer &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1819258"></a>

## swappy::CPUTracer::startTrace

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 34 · prototype

```
void swappy::CPUTracer::startTrace()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819251)

<a id="sym-1819259"></a>

## swappy::CPUTracer::endTrace

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 35 · prototype

```
void swappy::CPUTracer::endTrace()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819253)

<a id="sym-1819260"></a>

## swappy::CPUTracer::threadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 38 · prototype

```
void swappy::CPUTracer::threadMain()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819254)

<a id="sym-1819261"></a>

## swappy::CPUTracer::joinThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 39 · prototype

```
void swappy::CPUTracer::joinThread()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819250)

<a id="sym-1819262"></a>

## swappy::CPUTracer::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 42 · prototype

```
std::condition_variable_any mCond swappy::CPUTracer::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819263"></a>

## swappy::CPUTracer::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 44 · prototype

```
bool mRunning swappy::CPUTracer::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819264"></a>

## swappy::CPUTracer::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CPUTracer.h, строка 45 · prototype

```
bool mTrace swappy::CPUTracer::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819265"></a>

## __anonaae89dbd0111::Timer::Timer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 40 · function

```
__anonaae89dbd0111::Timer::Timer(std::chrono::nanoseconds refreshPeriod,std::chrono::nanoseconds appToSfDelay)
```

AST · строки 40–42

```
42 Инициализирует — : mRefreshPeriod(refreshPeriod), mAppToSfDelay(appToSfDelay)
42 Пустое тело функции.
```

<a id="sym-1819266"></a>

## __anonaae89dbd0111::Timer::addTimestamp

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 46 · function

```
bool __anonaae89dbd0111::Timer::addTimestamp(time_point point)
```

AST · строки 46–84

```
51 Если (point == mLastTimestamp)
52   Если (mRepeatCount++ > 5)
53     Возвращает false
55 Иначе
56   Записывает в mRepeatCount значение 0
58 Записывает в mLastTimestamp значение point
60 Обновляет point операцией += с mAppToSfDelay
62 Объявляет — bool moreThanOneRefreshPeriodElapsed = mBaseTime + mRefreshPeriod * 1.5 < point;
64 Если (moreThanOneRefreshPeriodElapsed)
65   Тело цикла — do
66     Обновляет mBaseTime операцией += с mRefreshPeriod
65   Условие продолжения — (mBaseTime + mRefreshPeriod * 1.5 < point)
68   Обновляет mBaseTime операцией += с mRefreshPeriod
70   Возвращает true
73 Объявляет — std::chrono::nanoseconds delta = (point - (mBaseTime + mRefreshPeriod));
74 Если (delta < -mRefreshPeriod / 2)
76   Возвращает true
80 Обновляет mRefreshPeriod операцией += с delta / 25
81 Обновляет mBaseTime операцией += с mRefreshPeriod
83 Возвращает true
```

<a id="sym-1819267"></a>

## __anonaae89dbd0111::Timer::sleep

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 86 · function

```
void __anonaae89dbd0111::Timer::sleep(std::chrono::nanoseconds offset)
```

AST · строки 86–98

```
87 Если (offset < -(mRefreshPeriod / 2) || offset > mRefreshPeriod / 2)
88   Записывает в offset значение 0ms
91 Объявляет — const auto now = std::chrono::steady_clock::now();
92 Объявляет — auto targetTime = mBaseTime + mRefreshPeriod + offset;
93 Цикл с условием — while (targetTime < now)
94   Обновляет targetTime операцией += с mRefreshPeriod
97 Вызывает std::this_thread::sleep_until(targetTime)
```

<a id="sym-1819268"></a>

## swappy::ChoreographerFilter::ChoreographerFilter

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 114 · function

```
swappy::ChoreographerFilter::ChoreographerFilter(std::chrono::nanoseconds refreshPeriod,std::chrono::nanoseconds appToSfDelay,Worker doWork)
```

AST · строки 114–125

```
117 Инициализирует — : mRefreshPeriod(refreshPeriod), mAppToSfDelay(appToSfDelay), mDoWork(doWork)
120 Вызывает Settings::getInstance()->addListener([this]() { onSettingsChanged(); })
122 Объявляет — std::lock_guard<std::mutex> lock(mThreadPoolMutex);
123 Записывает в mUseAffinity значение Settings::getInstance()->getUseAffinity()
124 Вызывает launchThreadsLocked()
```

<a id="sym-1819269"></a>

## swappy::ChoreographerFilter::ChoreographerFilter::__anonaae89dbd0202

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 120 · function

```
swappy::ChoreographerFilter::ChoreographerFilter::__anonaae89dbd0202()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Вызывает onSettingsChanged()
```

<a id="sym-1819270"></a>

## swappy::ChoreographerFilter::~ChoreographerFilter

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 127 · function

```
swappy::ChoreographerFilter::~ChoreographerFilter()
```

AST · строки 127–130

```
128 Объявляет — std::lock_guard<std::mutex> lock(mThreadPoolMutex);
129 Вызывает terminateThreadsLocked()
```

<a id="sym-1819271"></a>

## swappy::ChoreographerFilter::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 132 · function

```
void swappy::ChoreographerFilter::onChoreographer(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

AST · строки 132–139

```
134 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
135 Записывает в mLastTimestamp значение std::chrono::steady_clock::now()
136 Записывает в mSfToVsyncDelay значение sfToVsyncDelay
137 Операция — ++mSequenceNumber
138 Вызывает mCondition.notify_all()
```

<a id="sym-1819272"></a>

## swappy::ChoreographerFilter::launchThreadsLocked

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 141 · function

```
void swappy::ChoreographerFilter::launchThreadsLocked()
```

AST · строки 141–152

```
143 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
144 Записывает в mIsRunning значение true
147 Объявляет — const int32_t numThreads = getNumCpus() > 2 ? 2 : 1;
148 Цикл — for (int32_t thread = 0; thread < numThreads; ++thread)
149   Вызывает mThreadPool.push_back( Thread([this, thread]() { threadMain(mUseAffinity, thread); }))
```

<a id="sym-1819273"></a>

## swappy::ChoreographerFilter::launchThreadsLocked::__anonaae89dbd0302

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 150 · function

```
swappy::ChoreographerFilter::launchThreadsLocked::__anonaae89dbd0302()
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this, thread]
150 Вызывает threadMain(mUseAffinity, thread)
```

<a id="sym-1819274"></a>

## swappy::ChoreographerFilter::terminateThreadsLocked

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 154 · function

```
void swappy::ChoreographerFilter::terminateThreadsLocked()
```

AST · строки 154–165

```
156 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
157 Записывает в mIsRunning значение false
158 Вызывает mCondition.notify_all()
161 Перебор — for (auto& thread : mThreadPool)
162   Вызывает thread.join()
164 Вызывает mThreadPool.clear()
```

<a id="sym-1819275"></a>

## swappy::ChoreographerFilter::onSettingsChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 167 · function

```
void swappy::ChoreographerFilter::onSettingsChanged()
```

AST · строки 167–188

```
168 Объявляет — const bool useAffinity = Settings::getInstance()->getUseAffinity();
169 Объявляет — const Settings::DisplayTimings& displayTimings = Settings::getInstance()->getDisplayTimings();
171 Объявляет — std::lock_guard<std::mutex> lock(mThreadPoolMutex);
172 Если (useAffinity == mUseAffinity && mRefreshPeriod == displayTimings.refreshPeriod)
174   Завершает вызов без значения
177 Вызывает terminateThreadsLocked()
178 Записывает в mUseAffinity значение useAffinity
179 Записывает в mRefreshPeriod значение displayTimings.refreshPeriod
180 Записывает в mAppToSfDelay значение displayTimings.sfOffset - displayTimings.appOffset
181 Вызывает SWAPPY_LOGV( "onSettingsChanged(): refreshPeriod=%lld, appOffset=%lld, " "sfOffset=%lld", (long long)displayTimings.refreshPeriod.count(), (long long)displayTimings.appOffset.count(), (long long)displayTimings.sfOffset.count())
187 Вызывает launchThreadsLocked()
```

<a id="sym-1819276"></a>

## swappy::ChoreographerFilter::threadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 190 · function

```
void swappy::ChoreographerFilter::threadMain(bool useAffinity,int32_t thread)
```

AST · строки 190–240

```
191 Объявляет — Timer timer(mRefreshPeriod, mAppToSfDelay);
194 Объявляет — int cpu = getNumCpus() - 1 - thread;
195 Если (cpu >= 0)
196   Вызывает setAffinity(cpu)
200 Объявляет — std::string threadName = "Filter";
201 Обновляет threadName операцией += с swappy::to_string(thread)
202 Вызывает pthread_setname_np(pthread_self(), threadName.c_str())
204 Объявляет — std::unique_lock<std::mutex> lock(mMutex);
205 Цикл с условием — while (true)
206   Объявляет — auto timestamp = mLastTimestamp;
207   Объявляет — auto workDuration = mWorkDuration;
208   Вызывает lock.unlock()
215   Если (!timer.addTimestamp(timestamp))
216     Вызывает lock.lock()
217     Вызывает mCondition.wait(lock, [=]() { return !mIsRunning || (mLastTimestamp != timestamp); })
220     Записывает в timestamp значение mLastTimestamp
221     Вызывает lock.unlock()
222     Вызывает timer.addTimestamp(timestamp)
225   Если (!mIsRunning)
225     Выходит из ближайшего цикла или switch — break;
227   Вызывает timer.sleep(-workDuration)
229   Объявляет — std::unique_lock<std::mutex> workLock(mWorkMutex);
230   Объявляет — const auto now = std::chrono::steady_clock::now();
231   Если (now - mLastWorkRun > mRefreshPeriod / 2)
233     Объявляет — gamesdk::ScopedTrace trace("doWork");
234     Записывает в mWorkDuration значение mDoWork(mSfToVsyncDelay)
235     Записывает в mLastWorkRun значение now
238   Вызывает lock.lock()
```

<a id="sym-1819277"></a>

## swappy::ChoreographerFilter::threadMain::__anonaae89dbd0402

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.cpp, строка 217 · function

```
swappy::ChoreographerFilter::threadMain::__anonaae89dbd0402()
```

Лямбда AST · строки 217–219

```
217 Захват лямбды — [=]
218 Возвращает !mIsRunning || (mLastTimestamp != timestamp)
```

<a id="sym-1819278"></a>

## swappy::ChoreographerFilter::ChoreographerFilter

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 34 · prototype

```
swappy::ChoreographerFilter::ChoreographerFilter(std::chrono::nanoseconds refreshPeriod,std::chrono::nanoseconds appToSfDelay,Worker doWork)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819268)

<a id="sym-1819279"></a>

## swappy::ChoreographerFilter::~ChoreographerFilter

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 37 · prototype

```
swappy::ChoreographerFilter::~ChoreographerFilter()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819270)

<a id="sym-1819280"></a>

## swappy::ChoreographerFilter::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 39 · prototype

```
void swappy::ChoreographerFilter::onChoreographer(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819271)

<a id="sym-1819281"></a>

## swappy::ChoreographerFilter::launchThreadsLocked

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 43 · prototype

```
void swappy::ChoreographerFilter::launchThreadsLocked()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819272)

<a id="sym-1819282"></a>

## swappy::ChoreographerFilter::terminateThreadsLocked

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 44 · prototype

```
void swappy::ChoreographerFilter::terminateThreadsLocked()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819274)

<a id="sym-1819283"></a>

## swappy::ChoreographerFilter::onSettingsChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 46 · prototype

```
void swappy::ChoreographerFilter::onSettingsChanged()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819275)

<a id="sym-1819284"></a>

## swappy::ChoreographerFilter::threadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerFilter.h, строка 48 · prototype

```
void swappy::ChoreographerFilter::threadMain(bool useAffinity,int32_t thread)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819276)

<a id="sym-1819285"></a>

## swappy::Java_com_google_androidgamesdk_ChoreographerCallback_nOnChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 81 · prototype

```
JNIEXPORT void JNICALL swappy::Java_com_google_androidgamesdk_ChoreographerCallback_nOnChoreographer(JNIEnv *,jobject,jlong cookie,jlong)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819308)

<a id="sym-1819286"></a>

## swappy::NDKChoreographerThread::NDKChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 89 · prototype

```
swappy::NDKChoreographerThread::NDKChoreographerThread(ChoreographerCallback onChoreographer,RefreshRateChangedCallback onRefreshRateChanged)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819292)

<a id="sym-1819287"></a>

## swappy::NDKChoreographerThread::looperThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 94 · prototype

```
void swappy::NDKChoreographerThread::looperThread()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819295)

<a id="sym-1819288"></a>

## swappy::NDKChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 95 · prototype

```
void swappy::NDKChoreographerThread::scheduleNextFrameCallback()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819297)

<a id="sym-1819289"></a>

## swappy::NDKChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 118 · prototype

```
ALooper * mLooper swappy::NDKChoreographerThread::GUARDED_BY(mWaitingMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819290"></a>

## swappy::NDKChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 119 · prototype

```
bool mThreadRunning swappy::NDKChoreographerThread::GUARDED_BY(mWaitingMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819291"></a>

## swappy::NDKChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 120 · prototype

```
AChoreographer * mChoreographer swappy::NDKChoreographerThread::GUARDED_BY(mWaitingMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819292"></a>

## swappy::NDKChoreographerThread::NDKChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 124 · function

```
swappy::NDKChoreographerThread::NDKChoreographerThread(ChoreographerCallback onChoreographer,RefreshRateChangedCallback onRefreshRateChanged)
```

AST с фрагментами · строки 124–206

```
127 Инициализирует — : ChoreographerThread(onChoreographer), mOnRefreshRateChanged(onRefreshRateChanged)
129 Записывает в mLibAndroid значение dlopen("libandroid.so", RTLD_NOW | RTLD_LOCAL)
130 Если (mLibAndroid == nullptr)
131   Вызывает SWAPPY_LOGE("FATAL: cannot open libandroid.so: %s", strerror(errno))
132   Завершает вызов без значения
135 Записывает в mAChoreographer_getInstance значение reinterpret_cast<PFN_AChoreographer_getInstance>( dlsym(mLibAndroid, "AChoreographer_getInstance"))
139 Записывает в mAChoreographer_postFrameCallbackDelayed значение reinterpret_cast<PFN_AChoreographer_postFrameCallbackDelayed>( dlsym(mLibAndroid, "AChoreographer_postFrameCallbackDelayed"))
143 Записывает в mAChoreographer_registerRefreshRateCallback значение reinterpret_cast<PFN_AChoreographer_registerRefreshRateCallback>( dlsym(mLibAndroid, "AChoreographer_registerRefreshRateCallback"))
147 Записывает в mAChoreographer_unregisterRefreshRateCallback значение reinterpret_cast<PFN_AChoreographer_unregisterRefreshRateCallback>( dlsym(mLibAndroid, "AChoreographer_unregisterRefreshRateCallback"))
151 Записывает в mAChoreographer_postVsyncCallback значение reinterpret_cast<PFN_AChoreographer_postVsyncCallback>( dlsym(mLibAndroid, "AChoreographer_postVsyncCallback"))
155 Записывает в mAChoreographerFrameCallbackData_getPreferredFrameTimelineIndex значение reinterpret_cast< PFN_AChoreographerFrameCallbackData_getPreferredFrameTimelineIndex>( dlsym(mLibAndroid, "AChoreographerFrameCallbackData_" "getPreferredFrameTimelineIndex"))
162 Записывает в mAChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos значение reinterpret_cast< PFN_AChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos>( dlsym(mLibAndroid, "AChoreographerFrameCallbackData_" "getFrameTimelineExpectedPresentationTimeNanos"))
169 Записывает в mAChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos значение reinterpret_cast< PFN_AChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos>( dlsym(mLibAndroid, "AChoreographerFrameCallbackData_" "getFrameTimelineDeadlineNanos"))
176 Если (!mAChoreographer_getInstance || !mAChoreographer_postFrameCallbackDelayed)
178   Вызывает SWAPPY_LOGE("FATAL: cannot get AChoreographer symbols")
179   Завершает вызов без значения
182 Если (mAChoreographer_postVsyncCallback)
183   Если (!mAChoreographerFrameCallbackData_getPreferredFrameTimelineIndex || !mAChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos || !mAChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos)
186     Вызывает SWAPPY_LOGE( "FATAL: cannot get mAChoreographer_postVsyncCallback helper " "symbols")
189     Завершает вызов без значения
193 Объявляет — std::unique_lock<std::mutex> lock(mWaitingMutex);
195 Записывает в mThreadRunning значение true
196 Записывает в mThread значение Thread([this]() { looperThread(); })
199 Вызывает mWaitingCondition.wait_for(lock, 1s, [&]() REQUIRES(mWaitingMutex) { return mChoreographer != nullptr; })
203 Если (mChoreographer != nullptr)
204   Записывает в mInitialized значение true
```

<a id="sym-1819293"></a>

## swappy::NDKChoreographerThread::NDKChoreographerThread::__anon6b8f90ef0102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 196 · function

```
swappy::NDKChoreographerThread::NDKChoreographerThread::__anon6b8f90ef0102()
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [this]
196 Вызывает looperThread()
```

<a id="sym-1819294"></a>

## swappy::NDKChoreographerThread::~NDKChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 208 · function

```
swappy::NDKChoreographerThread::~NDKChoreographerThread()
```

AST · строки 208–222

```
209 Вызывает SWAPPY_LOGI("Destroying NDKChoreographerThread")
210 Если (mLibAndroid != nullptr)
210   Вызывает dlclose(mLibAndroid)
212 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
213 Если (!mLooper)
214   Завершает вызов без значения
216 Вызывает ALooper_acquire(mLooper)
217 Записывает в mThreadRunning значение false
218 Вызывает ALooper_wake(mLooper)
220 Вызывает mThread.join()
221 Вызывает ALooper_release(mLooper)
```

<a id="sym-1819295"></a>

## swappy::NDKChoreographerThread::looperThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 224 · function

```
void swappy::NDKChoreographerThread::looperThread()
```

AST · строки 224–289

```
225 Объявляет — int outFd, outEvents;
226 Объявляет — void *outData;
227 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
229 Записывает в mLooper значение ALooper_prepare(0)
230 Если (!mLooper)
231   Вызывает SWAPPY_LOGE("ALooper_prepare failed")
232   Завершает вызов без значения
235 Записывает в mChoreographer значение mAChoreographer_getInstance()
236 Если (!mChoreographer)
237   Вызывает SWAPPY_LOGE("AChoreographer_getInstance failed")
238   Завершает вызов без значения
241 Объявляет — AChoreographer_refreshRateCallback callback = [](int64_t vsyncPeriodNanos, void *data) { reinterpret_cast<NDKChoreographerThread *>(data) ->mOnRefreshRateChanged(); };
247 Если (mAChoreographer_registerRefreshRateCallback && mOnRefreshRateChanged)
248   Вызывает mAChoreographer_registerRefreshRateCallback(mChoreographer, callback, this)
251 Вызывает mWaitingCondition.notify_all()
253 Объявляет — const char *name = "SwappyChoreographer";
255 Объявляет — CpuInfo cpu;
256 Объявляет — cpu_set_t cpu_set;
257 Вызывает CPU_ZERO(&cpu_set)
258 Вызывает CPU_SET(0, &cpu_set)
260 Если (cpu.getNumberOfCpus() > 0)
261   Вызывает SWAPPY_LOGI("Swappy found %d CPUs [%s].", cpu.getNumberOfCpus(), cpu.getHardware().c_str())
263   Если (cpu.getNumberOfLittleCores() > 0)
264     Записывает в cpu_set значение cpu.getLittleCoresMask()
268 Объявляет — const auto tid = gettid();
269 Вызывает SWAPPY_LOGI("Setting '%s' thread [%d-0x%x] affinity mask to 0x%x.", name, tid, tid, to_mask(cpu_set))
271 Вызывает sched_setaffinity(tid, sizeof(cpu_set), &cpu_set)
273 Вызывает pthread_setname_np(pthread_self(), name)
275 Цикл с условием — while (mThreadRunning)
277   Вызывает mWaitingMutex.unlock()
278   Вызывает ALooper_pollOnce(-1, &outFd, &outEvents, &outData)
279   Вызывает mWaitingMutex.lock()
281 Если (mAChoreographer_unregisterRefreshRateCallback && mOnRefreshRateChanged)
283   Вызывает mAChoreographer_unregisterRefreshRateCallback(mChoreographer, callback, this)
286 Вызывает SWAPPY_LOGI("Terminating Looper thread")
288 Завершает вызов без значения
```

<a id="sym-1819296"></a>

## swappy::NDKChoreographerThread::looperThread::__anon6b8f90ef0202

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 242 · function

```
swappy::NDKChoreographerThread::looperThread::__anon6b8f90ef0202(int64_t vsyncPeriodNanos, void *data)
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — []
243 Вызывает reinterpret_cast<NDKChoreographerThread *>(data) ->mOnRefreshRateChanged()
```

<a id="sym-1819297"></a>

## swappy::NDKChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 291 · function

```
void swappy::NDKChoreographerThread::scheduleNextFrameCallback()
```

AST · строки 291–324

```
292 Если (mAChoreographer_postVsyncCallback)
293   Объявляет — AChoreographer_vsyncCallback frameCallback = [](const AChoreographerFrameCallbackData *frameData, void *data) { auto *me = reinterpret_cast<NDKChoreographerThread *>(data); const auto idx = me->mAChoreographerFrameCallbackData_getPreferredFrameTimelineIndex( frameData); const auto expectedVsync = me->mAChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos( frameData, idx); const auto expectedDeadline = me->mAChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos( frameData, idx); const auto sfToVsyncDelay = std::chrono::nanoseconds(expectedVsync - expectedDeadline); me->onChoreographer(sfToVsyncDelay); };
313   Вызывает mAChoreographer_postVsyncCallback(mChoreographer, frameCallback, this)
314 Иначе
315   Объявляет — AChoreographer_frameCallback frameCallback = [](long frameTimeNanos, void *data) { reinterpret_cast<NDKChoreographerThread *>(data)->onChoreographer( std::nullopt); };
321   Вызывает mAChoreographer_postFrameCallbackDelayed(mChoreographer, frameCallback, this, 1)
```

<a id="sym-1819298"></a>

## swappy::NDKChoreographerThread::scheduleNextFrameCallback::__anon6b8f90ef0302

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 295 · function

```
swappy::NDKChoreographerThread::scheduleNextFrameCallback::__anon6b8f90ef0302(const AChoreographerFrameCallbackData *frameData, void *data)
```

Лямбда AST · строки 295–311

```
293 Захват лямбды — []
296 Объявляет — auto *me = reinterpret_cast<NDKChoreographerThread *>(data);
298 Объявляет — const auto idx = me->mAChoreographerFrameCallbackData_getPreferredFrameTimelineIndex( frameData);
301 Объявляет — const auto expectedVsync = me->mAChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos( frameData, idx);
304 Объявляет — const auto expectedDeadline = me->mAChoreographerFrameCallbackData_getFrameTimelineDeadlineNanos( frameData, idx);
307 Объявляет — const auto sfToVsyncDelay = std::chrono::nanoseconds(expectedVsync - expectedDeadline);
310 Вызывает me->onChoreographer(sfToVsyncDelay)
```

<a id="sym-1819299"></a>

## swappy::NDKChoreographerThread::scheduleNextFrameCallback::__anon6b8f90ef0402

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 316 · function

```
swappy::NDKChoreographerThread::scheduleNextFrameCallback::__anon6b8f90ef0402(long frameTimeNanos, void *data)
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — []
317 Вызывает reinterpret_cast<NDKChoreographerThread *>(data)->onChoreographer( std::nullopt)
```

<a id="sym-1819300"></a>

## swappy::JavaChoreographerThread::JavaChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 328 · prototype

```
swappy::JavaChoreographerThread::JavaChoreographerThread(JavaVM * vm,jobject jactivity,ChoreographerCallback onChoreographer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819304)

<a id="sym-1819301"></a>

## swappy::JavaChoreographerThread::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 331 · prototype

```
void swappy::JavaChoreographerThread::onChoreographer(jlong cookie)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819307)

<a id="sym-1819302"></a>

## swappy::JavaChoreographerThread::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 332 · function

```
void swappy::JavaChoreographerThread::onChoreographer(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

Передаёт управление ChoreographerThread::onChoreographer с аргументами sfToVsyncDelay. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает ChoreographerThread::onChoreographer(sfToVsyncDelay)
```

<a id="sym-1819303"></a>

## swappy::JavaChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 338 · prototype

```
void swappy::JavaChoreographerThread::scheduleNextFrameCallback()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819306)

<a id="sym-1819304"></a>

## swappy::JavaChoreographerThread::JavaChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 346 · function

```
swappy::JavaChoreographerThread::JavaChoreographerThread(JavaVM * vm,jobject jactivity,ChoreographerCallback onChoreographer)
```

AST · строки 346–377

```
348 Инициализирует — : ChoreographerThread(onChoreographer), mJVM(vm)
349 Если (!vm || !jactivity)
350   Завершает вызов без значения
352 Объявляет — JNIEnv *env;
353 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
355 Объявляет — jclass choreographerCallbackClass = gamesdk::loadClass( env, jactivity, ChoreographerThread::CT_CLASS, (JNINativeMethod *)ChoreographerThread::CTNativeMethods, ChoreographerThread::CTNativeMethodsSize);
360 Если (!choreographerCallbackClass)
360   Завершает вызов без значения
362 Объявляет — jmethodID constructor = env->GetMethodID(choreographerCallbackClass, "<init>", "(J)V");
365 Записывает в mJpostFrameCallback значение env->GetMethodID(choreographerCallbackClass, "postFrameCallback", "()V")
368 Записывает в mJterminate значение env->GetMethodID(choreographerCallbackClass, "terminate", "()V")
371 Объявляет — jobject choreographerCallback = env->NewObject( choreographerCallbackClass, constructor, reinterpret_cast<jlong>(this));
374 Записывает в mJobj значение env->NewGlobalRef(choreographerCallback)
376 Записывает в mInitialized значение true
```

<a id="sym-1819305"></a>

## swappy::JavaChoreographerThread::~JavaChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 379 · function

```
swappy::JavaChoreographerThread::~JavaChoreographerThread()
```

AST · строки 379–404

```
380 Вызывает SWAPPY_LOGI("Destroying JavaChoreographerThread")
382 Если (!mJobj)
383   Завершает вызов без значения
386 Объявляет — JNIEnv *env;
388 Объявляет — jint result = mJVM->GetEnv(reinterpret_cast<void **>(&env), JNI_VERSION_1_2);
390 Если (result != JNI_OK)
391   Если (result == JNI_EVERSION)
392     Записывает в result значение mJVM->GetEnv(reinterpret_cast<void **>(&env), JNI_VERSION_1_1)
395   Если (result == JNI_EDETACHED)
396     Вызывает mJVM->AttachCurrentThread(&env, nullptr)
399 Вызывает env->CallVoidMethod(mJobj, mJterminate)
400 Вызывает env->DeleteGlobalRef(mJobj)
401 Если (result == JNI_EDETACHED)
402   Вызывает mJVM->DetachCurrentThread()
```

<a id="sym-1819306"></a>

## swappy::JavaChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 406 · function

```
void swappy::JavaChoreographerThread::scheduleNextFrameCallback()
```

AST · строки 406–410

```
407 Объявляет — JNIEnv *env;
408 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
409 Вызывает env->CallVoidMethod(mJobj, mJpostFrameCallback)
```

<a id="sym-1819307"></a>

## swappy::JavaChoreographerThread::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 412 · function

```
void swappy::JavaChoreographerThread::onChoreographer(jlong cookie)
```

AST · строки 412–416

```
413 Объявляет — JavaChoreographerThread *me = reinterpret_cast<JavaChoreographerThread *>(cookie);
415 Вызывает me->onChoreographer(std::nullopt)
```

<a id="sym-1819308"></a>

## swappy::Java_com_google_androidgamesdk_ChoreographerCallback_nOnChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 421 · function

```
JNIEXPORT void JNICALL swappy::Java_com_google_androidgamesdk_ChoreographerCallback_nOnChoreographer(JNIEnv *,jobject,jlong cookie,jlong)
```

Передаёт управление JavaChoreographerThread::onChoreographer с аргументами cookie. Сам вызов записан как отдельная инструкция.

AST · строки 421–425

```
424 Вызывает JavaChoreographerThread::onChoreographer(cookie)
```

<a id="sym-1819309"></a>

## swappy::NoChoreographerThread::NoChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 431 · prototype

```
swappy::NoChoreographerThread::NoChoreographerThread(ChoreographerCallback onChoreographer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819318)

<a id="sym-1819310"></a>

## swappy::NoChoreographerThread::~NoChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 432 · prototype

```
swappy::NoChoreographerThread::~NoChoreographerThread()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819321)

<a id="sym-1819311"></a>

## swappy::NoChoreographerThread::postFrameCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 435 · prototype

```
void swappy::NoChoreographerThread::postFrameCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819324)

<a id="sym-1819312"></a>

## swappy::NoChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 436 · prototype

```
void swappy::NoChoreographerThread::scheduleNextFrameCallback()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819325)

<a id="sym-1819313"></a>

## swappy::NoChoreographerThread::looperThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 437 · prototype

```
void swappy::NoChoreographerThread::looperThread()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819323)

<a id="sym-1819314"></a>

## swappy::NoChoreographerThread::onSettingsChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 438 · prototype

```
void swappy::NoChoreographerThread::onSettingsChanged()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819322)

<a id="sym-1819315"></a>

## swappy::NoChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 441 · prototype

```
bool mThreadRunning swappy::NoChoreographerThread::GUARDED_BY(mWaitingMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819316"></a>

## swappy::NoChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 442 · prototype

```
std::condition_variable_any mWaitingCondition swappy::NoChoreographerThread::GUARDED_BY(mWaitingMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819317"></a>

## swappy::NoChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 443 · prototype

```
std::chrono::nanoseconds mRefreshPeriod swappy::NoChoreographerThread::GUARDED_BY(mWaitingMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819318"></a>

## swappy::NoChoreographerThread::NoChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 446 · function

```
swappy::NoChoreographerThread::NoChoreographerThread(ChoreographerCallback onChoreographer)
```

AST · строки 446–454

```
448 Инициализирует — : ChoreographerThread(onChoreographer)
449 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
450 Вызывает Settings::getInstance()->addListener([this]() { onSettingsChanged(); })
451 Записывает в mThreadRunning значение true
452 Записывает в mThread значение Thread([this]() { looperThread(); })
453 Записывает в mInitialized значение true
```

<a id="sym-1819319"></a>

## swappy::NoChoreographerThread::NoChoreographerThread::__anon6b8f90ef0502

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 450 · function

```
swappy::NoChoreographerThread::NoChoreographerThread::__anon6b8f90ef0502()
```

Лямбда AST · строки 450–450

```
450 Захват лямбды — [this]
450 Вызывает onSettingsChanged()
```

<a id="sym-1819320"></a>

## swappy::NoChoreographerThread::NoChoreographerThread::__anon6b8f90ef0602

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 452 · function

```
swappy::NoChoreographerThread::NoChoreographerThread::__anon6b8f90ef0602()
```

Лямбда AST · строки 452–452

```
452 Захват лямбды — [this]
452 Вызывает looperThread()
```

<a id="sym-1819321"></a>

## swappy::NoChoreographerThread::~NoChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 456 · function

```
swappy::NoChoreographerThread::~NoChoreographerThread()
```

AST · строки 456–464

```
457 Вызывает SWAPPY_LOGI("Destroying NoChoreographerThread")
459 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
460 Записывает в mThreadRunning значение false
462 Вызывает mWaitingCondition.notify_all()
463 Вызывает mThread.join()
```

<a id="sym-1819322"></a>

## swappy::NoChoreographerThread::onSettingsChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 466 · function

```
void swappy::NoChoreographerThread::onSettingsChanged()
```

AST · строки 466–473

```
467 Объявляет — const Settings::DisplayTimings &displayTimings = Settings::getInstance()->getDisplayTimings();
469 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
470 Записывает в mRefreshPeriod значение displayTimings.refreshPeriod
471 Вызывает SWAPPY_LOGV("onSettingsChanged(): refreshPeriod=%lld", (long long)displayTimings.refreshPeriod.count())
```

<a id="sym-1819323"></a>

## swappy::NoChoreographerThread::looperThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 475 · function

```
void swappy::NoChoreographerThread::looperThread()
```

AST · строки 475–521

```
476 Объявляет — const char *name = "SwappyChoreographer";
478 Объявляет — CpuInfo cpu;
479 Объявляет — cpu_set_t cpu_set;
480 Вызывает CPU_ZERO(&cpu_set)
481 Вызывает CPU_SET(0, &cpu_set)
483 Если (cpu.getNumberOfCpus() > 0)
484   Вызывает SWAPPY_LOGI("Swappy found %d CPUs [%s].", cpu.getNumberOfCpus(), cpu.getHardware().c_str())
486   Если (cpu.getNumberOfLittleCores() > 0)
487     Записывает в cpu_set значение cpu.getLittleCoresMask()
491 Объявляет — const auto tid = gettid();
492 Вызывает SWAPPY_LOGI("Setting '%s' thread [%d-0x%x] affinity mask to 0x%x.", name, tid, tid, to_mask(cpu_set))
494 Вызывает sched_setaffinity(tid, sizeof(cpu_set), &cpu_set)
496 Вызывает pthread_setname_np(pthread_self(), name)
498 Объявляет — auto wakeTime = std::chrono::steady_clock::now();
500 Цикл с условием — while (true)
503   Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
504   Если (!mThreadRunning)
505     Выходит из ближайшего цикла или switch — break;
507   Вызывает mWaitingCondition.wait(mWaitingMutex)
508   Если (!mThreadRunning)
509     Выходит из ближайшего цикла или switch — break;
512   Объявляет — const auto timePassed = std::chrono::steady_clock::now() - wakeTime;
513   Объявляет — const int intervals = std::floor(timePassed / mRefreshPeriod);
514   Обновляет wakeTime операцией += с (intervals + 1) * mRefreshPeriod
517   Вызывает std::this_thread::sleep_until(wakeTime)
518   Вызывает mCallback(std::nullopt)
520 Вызывает SWAPPY_LOGI("Terminating choreographer thread")
```

<a id="sym-1819324"></a>

## swappy::NoChoreographerThread::postFrameCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 523 · function

```
void swappy::NoChoreographerThread::postFrameCallbacks()
```

AST · строки 523–526

```
524 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
525 Вызывает mWaitingCondition.notify_one()
```

<a id="sym-1819325"></a>

## swappy::NoChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 528 · function

```
void swappy::NoChoreographerThread::scheduleNextFrameCallback()
```

AST · строки 528–528

```
528 Пустое тело функции.
```

<a id="sym-1819326"></a>

## swappy::ChoreographerThread::ChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 538 · function

```
swappy::ChoreographerThread::ChoreographerThread(ChoreographerCallback onChoreographer)
```

AST · строки 538–539

```
539 Инициализирует — : mCallback(onChoreographer)
539 Пустое тело функции.
```

<a id="sym-1819327"></a>

## swappy::ChoreographerThread::~ChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 541 · prototype

```
swappy::ChoreographerThread::~ChoreographerThread()
```

Явное объявление · строки 541–541

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1819328"></a>

## swappy::ChoreographerThread::postFrameCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 543 · function

```
void swappy::ChoreographerThread::postFrameCallbacks()
```

AST · строки 543–555

```
544 Вызывает TRACE_CALL()
550 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
551 Если (mCallbacksBeforeIdle == 0)
552   Вызывает scheduleNextFrameCallback()
554 Записывает в mCallbacksBeforeIdle значение MAX_CALLBACKS_BEFORE_IDLE
```

<a id="sym-1819329"></a>

## swappy::ChoreographerThread::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 557 · function

```
void swappy::ChoreographerThread::onChoreographer(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

AST · строки 557–570

```
559 Вызывает TRACE_CALL()
562 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
563 Операция — mCallbacksBeforeIdle--
565 Если (mCallbacksBeforeIdle > 0)
566   Вызывает scheduleNextFrameCallback()
569 Вызывает mCallback(sfToVsyncDelay)
```

<a id="sym-1819330"></a>

## swappy::ChoreographerThread::createChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.cpp, строка 573 · function

```
std::unique_ptr<ChoreographerThread> swappy::ChoreographerThread::createChoreographerThread(Type type,JavaVM * vm,jobject jactivity,ChoreographerCallback onChoreographer,RefreshRateChangedCallback onRefreshRateChanged,SdkVersion sdkVersion)
```

AST · строки 573–606

```
577 Если (type == Type::App)
578   Вызывает SWAPPY_LOGI("Using Application's Choreographer")
579   Возвращает std::make_unique<NoChoreographerThread>(onChoreographer)
582 Если (vm == nullptr || sdkVersion.sdkInt >= NDKChoreographerThread::MIN_SDK_VERSION)
584   Вызывает SWAPPY_LOGI("Using NDK Choreographer")
585   Объявляет — const auto usingDisplayManager = SwappyDisplayManager::useSwappyDisplayManager(sdkVersion);
587   Объявляет — const auto refreshRateCallback = usingDisplayManager ? RefreshRateChangedCallback() : onRefreshRateChanged;
590   Возвращает std::make_unique<NDKChoreographerThread>(onChoreographer, refreshRateCallback)
594 Если (vm != nullptr && jactivity != nullptr)
595   Объявляет — std::unique_ptr<ChoreographerThread> javaChoreographerThread = std::make_unique<JavaChoreographerThread>(vm, jactivity, onChoreographer);
598   Если (javaChoreographerThread->isInitialized())
599     Вызывает SWAPPY_LOGI("Using Java Choreographer")
600     Возвращает javaChoreographerThread
604 Вызывает SWAPPY_LOGI("Using no Choreographer (Best Effort)")
605 Возвращает std::make_unique<NoChoreographerThread>(onChoreographer)
```

<a id="sym-1819331"></a>

## swappy::ChoreographerThread::createChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 46 · prototype

```
std::unique_ptr<ChoreographerThread> swappy::ChoreographerThread::createChoreographerThread(Type type,JavaVM * vm,jobject jactivity,ChoreographerCallback onChoreographer,RefreshRateChangedCallback onRefreshRateChanged,SdkVersion sdkVersion)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819330)

<a id="sym-1819332"></a>

## swappy::ChoreographerThread::~ChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 51 · prototype

```
swappy::ChoreographerThread::~ChoreographerThread()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819333"></a>

## swappy::ChoreographerThread::postFrameCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 53 · prototype

```
void swappy::ChoreographerThread::postFrameCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819328)

<a id="sym-1819334"></a>

## swappy::ChoreographerThread::isInitialized

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 55 · function

```
bool swappy::ChoreographerThread::isInitialized()
```

AST · строки 55–55

```
55 Возвращает mInitialized
```

<a id="sym-1819335"></a>

## swappy::ChoreographerThread::ChoreographerThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 58 · prototype

```
swappy::ChoreographerThread::ChoreographerThread(ChoreographerCallback onChoreographer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819326)

<a id="sym-1819336"></a>

## swappy::ChoreographerThread::scheduleNextFrameCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 59 · prototype

```
void swappy::ChoreographerThread::scheduleNextFrameCallback()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 552](symbols-1820.md#sym-1819328) · [строка 566](symbols-1820.md#sym-1819329)

<a id="sym-1819337"></a>

## swappy::ChoreographerThread::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 60 · prototype

```
void swappy::ChoreographerThread::onChoreographer(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819329)

<a id="sym-1819338"></a>

## swappy::ChoreographerThread::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/ChoreographerThread.h, строка 64 · prototype

```
int mCallbacksBeforeIdle swappy::ChoreographerThread::GUARDED_BY(mWaitingMutex)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819339"></a>

## __anondec9f2c20111::startsWith

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 26 · function

```
bool __anondec9f2c20111::startsWith(std::string & mainStr,const char * toMatch)
```

AST · строки 26–29

```
28 Возвращает mainStr.find(toMatch) == 0
```

<a id="sym-1819340"></a>

## __anondec9f2c20111::split

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 31 · function

```
std::vector<std::string> __anondec9f2c20111::split(const std::string & s,char c)
```

AST · строки 31–46

```
32 Объявляет — std::vector<std::string> v;
33 Объявляет — std::string::size_type i = 0;
34 Объявляет — std::string::size_type j = s.find(c);
36 Цикл с условием — while (j != std::string::npos)
37   Вызывает v.push_back(s.substr(i, j - i))
38   Записывает в i значение ++j
39   Записывает в j значение s.find(c, j)
41   Если (j == std::string::npos)
42     Вызывает v.push_back(s.substr(i, s.length()))
45 Возвращает v
```

<a id="sym-1819341"></a>

## __anondec9f2c20111::ReadFile

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 48 · function

```
std::string __anondec9f2c20111::ReadFile(const std::string & path)
```

AST · строки 48–56

```
49 Объявляет — char buf[10240];
50 Объявляет — FILE *fp = fopen(path.c_str(), "r");
51 Если (fp == nullptr)
51   Возвращает std::string()
53 Вызывает fgets(buf, 10240, fp)
54 Вызывает fclose(fp)
55 Возвращает std::string(buf)
```

<a id="sym-1819342"></a>

## swappy::to_string

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 62 · function

```
std::string swappy::to_string(int n)
```

AST · строки 62–67

```
63 Объявляет — constexpr int kBufSize = 12;
64 Объявляет — static char buf[kBufSize];
65 Вызывает snprintf(buf, kBufSize, "%d", n)
66 Возвращает buf
```

<a id="sym-1819343"></a>

## swappy::CpuInfo::CpuInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 69 · function

```
swappy::CpuInfo::CpuInfo()
```

AST · строки 69–124

```
70 Объявляет — const auto BUFFER_LENGTH = 10240;
72 Объявляет — char buf[BUFFER_LENGTH];
73 Объявляет — FILE *fp = fopen("/proc/cpuinfo", "r");
75 Если (!fp)
76   Завершает вызов без значения
79 Объявляет — long mMaxFrequency = 0;
80 Объявляет — long mMinFrequency = std::numeric_limits<long>::max();
82 Цикл с условием — while (fgets(buf, BUFFER_LENGTH, fp) != NULL)
83   Записывает в buf[strlen(buf) - 1] значение '\0'
84   Объявляет — std::string line = buf;
86   Если (startsWith(line, "processor"))
87     Объявляет — Cpu core;
88     Записывает в core.id значение mCpus.size()
90     Объявляет — auto core_path = std::string("/sys/devices/system/cpu/cpu") + to_string(core.id);
93     Объявляет — auto package_id = ReadFile(core_path + "/topology/physical_package_id");
95     Объявляет — auto frequency = ReadFile(core_path + "/cpufreq/cpuinfo_max_freq");
97     Записывает в core.package_id значение atol(package_id.c_str())
98     Записывает в core.frequency значение atol(frequency.c_str())
100     Записывает в mMinFrequency значение std::min(mMinFrequency, core.frequency)
101     Записывает в mMaxFrequency значение std::max(mMaxFrequency, core.frequency)
103     Вызывает mCpus.push_back(core)
104   Иначе
104     Если (startsWith(line, "Hardware"))
105       Записывает в mHardware значение split(line, ':')[1]
108 Вызывает fclose(fp)
110 Вызывает CPU_ZERO(&mLittleCoresMask)
111 Вызывает CPU_ZERO(&mBigCoresMask)
113 Перебор — for (auto cpu : mCpus)
114   Если (cpu.frequency == mMinFrequency)
115     Операция — ++mNumberOfLittleCores
116     Записывает в cpu.type значение Cpu::Type::Little
117     Вызывает CPU_SET(cpu.id, &mLittleCoresMask)
118   Иначе
119     Операция — ++mNumberOfBigCores
120     Записывает в cpu.type значение Cpu::Type::Big
121     Вызывает CPU_SET(cpu.id, &mBigCoresMask)
```

<a id="sym-1819344"></a>

## swappy::CpuInfo::getNumberOfCpus

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 126 · function

```
unsigned int swappy::CpuInfo::getNumberOfCpus() const
```

Возвращает результат mCpus.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает mCpus.size()
```

<a id="sym-1819345"></a>

## swappy::CpuInfo::getCpus

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 128 · function

```
const std::vector<CpuInfo::Cpu> & swappy::CpuInfo::getCpus() const
```

Границы Ctags · строки 128–128

```
128 Возвращает mCpus
```

<a id="sym-1819346"></a>

## swappy::CpuInfo::getHardware

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 130 · function

```
const std::string swappy::CpuInfo::getHardware() const
```

AST · строки 130–130

```
130 Возвращает mHardware
```

<a id="sym-1819347"></a>

## swappy::CpuInfo::getNumberOfLittleCores

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 132 · function

```
unsigned int swappy::CpuInfo::getNumberOfLittleCores() const
```

AST · строки 132–134

```
133 Возвращает mNumberOfLittleCores
```

<a id="sym-1819348"></a>

## swappy::CpuInfo::getNumberOfBigCores

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 136 · function

```
unsigned int swappy::CpuInfo::getNumberOfBigCores() const
```

AST · строки 136–136

```
136 Возвращает mNumberOfBigCores
```

<a id="sym-1819349"></a>

## swappy::CpuInfo::getLittleCoresMask

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 138 · function

```
cpu_set_t swappy::CpuInfo::getLittleCoresMask() const
```

AST · строки 138–138

```
138 Возвращает mLittleCoresMask
```

<a id="sym-1819350"></a>

## swappy::CpuInfo::getBigCoresMask

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 140 · function

```
cpu_set_t swappy::CpuInfo::getBigCoresMask() const
```

AST · строки 140–140

```
140 Возвращает mBigCoresMask
```

<a id="sym-1819351"></a>

## swappy::to_mask

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.cpp, строка 142 · function

```
unsigned int swappy::to_mask(cpu_set_t cpu_set)
```

AST · строки 142–149

```
143 Объявляет — std::bitset<32> mask;
145 Цикл — for (int i = 0; i < CPU_SETSIZE; ++i)
146   Если (CPU_ISSET(i, &cpu_set))
146     Записывает в mask[i] значение 1
148 Возвращает (int)mask.to_ulong()
```

<a id="sym-1819352"></a>

## swappy::CpuInfo::CpuInfo

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 39 · prototype

```
swappy::CpuInfo::CpuInfo()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819343)

<a id="sym-1819353"></a>

## swappy::CpuInfo::getNumberOfCpus

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 41 · prototype

```
unsigned int swappy::CpuInfo::getNumberOfCpus() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819344)

<a id="sym-1819354"></a>

## swappy::CpuInfo::getCpus

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 43 · prototype

```
const std::vector<Cpu> & swappy::CpuInfo::getCpus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1819355"></a>

## swappy::CpuInfo::getHardware

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 44 · prototype

```
const std::string swappy::CpuInfo::getHardware() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819346)

<a id="sym-1819356"></a>

## swappy::CpuInfo::getNumberOfLittleCores

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 46 · prototype

```
unsigned int swappy::CpuInfo::getNumberOfLittleCores() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819347)

<a id="sym-1819357"></a>

## swappy::CpuInfo::getNumberOfBigCores

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 47 · prototype

```
unsigned int swappy::CpuInfo::getNumberOfBigCores() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819348)

<a id="sym-1819358"></a>

## swappy::CpuInfo::getLittleCoresMask

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 49 · prototype

```
cpu_set_t swappy::CpuInfo::getLittleCoresMask() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819349)

<a id="sym-1819359"></a>

## swappy::CpuInfo::getBigCoresMask

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 50 · prototype

```
cpu_set_t swappy::CpuInfo::getBigCoresMask() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819350)

<a id="sym-1819360"></a>

## swappy::to_mask

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/CpuInfo.h, строка 63 · prototype

```
unsigned int swappy::to_mask(cpu_set_t cpu_set)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819351)

<a id="sym-1819361"></a>

## swappy::FrameStatistics::getFrameDelta

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 29 · function

```
int32_t swappy::FrameStatistics::getFrameDelta(int64_t deltaTimeNS,uint64_t refreshPeriod)
```

AST · строки 29–35

```
31 Объявляет — int32_t numFrames = deltaTimeNS / refreshPeriod;
32 Записывает в numFrames значение std::max( 0, std::min(numFrames, static_cast<int32_t>(MAX_FRAME_BUCKETS) - 1))
34 Возвращает numFrames
```

<a id="sym-1819362"></a>

## swappy::FrameStatistics::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 37 · function

```
void swappy::FrameStatistics::clearStats()
```

AST · строки 37–47

```
38 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
39 Записывает в mStats.totalFrames значение 0
41 Цикл — for (int i = 0; i < MAX_FRAME_BUCKETS; i++)
42   Записывает в mStats.idleFrames[i] значение 0
43   Записывает в mStats.lateFrames[i] значение 0
44   Записывает в mStats.offsetFromPreviousFrame[i] значение 0
45   Записывает в mStats.latencyFrames[i] значение 0
```

<a id="sym-1819363"></a>

## swappy::FrameStatistics::invalidateLastFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 49 · function

```
void swappy::FrameStatistics::invalidateLastFrame()
```

AST · строки 49–49

```
49 Записывает в mLast значение {0, 0, 0, 0}
```

<a id="sym-1819364"></a>

## swappy::FrameStatistics::updateFrameStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 51 · function

```
void swappy::FrameStatistics::updateFrameStats(FrameTimings current,uint64_t refreshPeriod)
```

AST · строки 51–84

```
53 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
55 Объявляет — int latency = getFrameDelta( current.actualPresentTime - current.startFrameTime, refreshPeriod);
59 Если (mFullStatsEnabled)
60   Объявляет — int idle = getFrameDelta(current.presentMargin, refreshPeriod);
61   Объявляет — int late = getFrameDelta( current.actualPresentTime - current.desiredPresentTime, refreshPeriod);
65   Операция — mStats.totalFrames++
66   Операция — mStats.idleFrames[idle]++
67   Операция — mStats.lateFrames[late]++
68   Операция — mStats.latencyFrames[latency]++
71   Если (mLast.actualPresentTime)
72     Объявляет — int offset = getFrameDelta( current.actualPresentTime - mLast.actualPresentTime, refreshPeriod);
76     Операция — mStats.offsetFromPreviousFrame[offset]++
79   Вызывает logFrames()
82 Записывает в mLastLatency значение latency
83 Записывает в mLast значение current
```

<a id="sym-1819365"></a>

## swappy::FrameStatistics::logFrames

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 85 · function

```
void swappy::FrameStatistics::logFrames()
```

AST с фрагментами · строки 85–125

```
86 Объявляет — static auto previousLogTime = std::chrono::steady_clock::now();
88 Если (std::chrono::steady_clock::now() - previousLogTime < LOG_EVERY_N_NS)
89   Завершает вызов без значения
92 Объявляет — std::string message;
93 Вызывает SWAPPY_LOGI("== Frame statistics ==")
94 Вызывает SWAPPY_LOGI("total frames: %" PRIu64, mStats.totalFrames)
95 Обновляет message операцией += с "Buckets:                    "
96 Цикл — for (int i = 0; i < MAX_FRAME_BUCKETS; i++)
97   Обновляет message операцией += с "\t[" + swappy::to_string(i) + "]"
98 Вызывает SWAPPY_LOGI("%s", message.c_str())
100 Записывает в message значение ""
101 Обновляет message операцией += с "idle frames:                "
102 Цикл — for (int i = 0; i < MAX_FRAME_BUCKETS; i++)
103   Обновляет message операцией += с "\t " + swappy::to_string(mStats.idleFrames[i])
104 Вызывает SWAPPY_LOGI("%s", message.c_str())
106 Записывает в message значение ""
107 Обновляет message операцией += с "late frames:                "
108 Цикл — for (int i = 0; i < MAX_FRAME_BUCKETS; i++)
109   Обновляет message операцией += с "\t " + swappy::to_string(mStats.lateFrames[i])
110 Вызывает SWAPPY_LOGI("%s", message.c_str())
112 Записывает в message значение ""
113 Обновляет message операцией += с "offset from previous frame: "
114 Цикл — for (int i = 0; i < MAX_FRAME_BUCKETS; i++)
115   Обновляет message операцией += с "\t " + swappy::to_string(mStats.offsetFromPreviousFrame[i])
116 Вызывает SWAPPY_LOGI("%s", message.c_str())
118 Записывает в message значение ""
119 Обновляет message операцией += с "frame latency:              "
120 Цикл — for (int i = 0; i < MAX_FRAME_BUCKETS; i++)
121   Обновляет message операцией += с "\t " + swappy::to_string(mStats.latencyFrames[i])
122 Вызывает SWAPPY_LOGI("%s", message.c_str())
124 Записывает в previousLogTime значение std::chrono::steady_clock::now()
```

<a id="sym-1819366"></a>

## swappy::FrameStatistics::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 127 · function

```
void swappy::FrameStatistics::enableStats(bool enabled)
```

Выполняет присваивание mFullStatsEnabled из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в mFullStatsEnabled значение enabled
```

<a id="sym-1819367"></a>

## swappy::FrameStatistics::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.cpp, строка 129 · function

```
SwappyStats swappy::FrameStatistics::getStats()
```

AST · строки 129–132

```
130 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
131 Возвращает mStats
```

<a id="sym-1819368"></a>

## swappy::FrameStatistics::~FrameStatistics

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 44 · prototype

```
swappy::FrameStatistics::~FrameStatistics()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1819369"></a>

## swappy::FrameStatistics::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 46 · prototype

```
void swappy::FrameStatistics::enableStats(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819366)

<a id="sym-1819370"></a>

## swappy::FrameStatistics::updateFrameStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 47 · prototype

```
void swappy::FrameStatistics::updateFrameStats(FrameTimings currentFrameTimings,uint64_t refreshPeriod)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819364)

<a id="sym-1819371"></a>

## swappy::FrameStatistics::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 49 · prototype

```
SwappyStats swappy::FrameStatistics::getStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819367)

<a id="sym-1819372"></a>

## swappy::FrameStatistics::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 50 · prototype

```
void swappy::FrameStatistics::clearStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819362)

<a id="sym-1819373"></a>

## swappy::FrameStatistics::invalidateLastFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 51 · prototype

```
void swappy::FrameStatistics::invalidateLastFrame()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819363)

<a id="sym-1819374"></a>

## swappy::FrameStatistics::lastLatencyRecorded

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 53 · function

```
int32_t swappy::FrameStatistics::lastLatencyRecorded()
```

AST · строки 53–53

```
53 Возвращает mLastLatency
```

<a id="sym-1819375"></a>

## swappy::FrameStatistics::logFrames

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 57 · prototype

```
void swappy::FrameStatistics::logFrames()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819365)

<a id="sym-1819376"></a>

## swappy::FrameStatistics::getFrameDelta

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 59 · prototype

```
int32_t swappy::FrameStatistics::getFrameDelta(int64_t deltaTimeNS,uint64_t refreshPeriod)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819361)

<a id="sym-1819377"></a>

## swappy::FrameStatistics::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/FrameStatistics.h, строка 62 · prototype

```
SwappyStats mStats swappy::FrameStatistics::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819378"></a>

## swappy::Settings::getInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 23 · function

```
Settings * swappy::Settings::getInstance()
```

AST · строки 23–28

```
24 Если (!instance)
25   Записывает в instance значение std::make_unique<Settings>(ConstructorTag{})
27 Возвращает instance.get()
```

<a id="sym-1819379"></a>

## swappy::Settings::reset

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 30 · function

```
void swappy::Settings::reset()
```

Передаёт управление instance.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает instance.reset()
```

<a id="sym-1819380"></a>

## swappy::Settings::addListener

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 32 · function

```
void swappy::Settings::addListener(Listener listener)
```

AST · строки 32–35

```
33 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
34 Вызывает mListeners.emplace_back(std::move(listener))
```

<a id="sym-1819381"></a>

## swappy::Settings::removeAllListeners

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 37 · function

```
void swappy::Settings::removeAllListeners()
```

AST · строки 37–40

```
38 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
39 Вызывает mListeners.clear()
```

<a id="sym-1819382"></a>

## swappy::Settings::setDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 42 · function

```
void swappy::Settings::setDisplayTimings(const DisplayTimings & displayTimings)
```

AST · строки 42–49

```
44 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
45 Записывает в mDisplayTimings значение displayTimings
48 Вызывает notifyListeners()
```

<a id="sym-1819383"></a>

## swappy::Settings::setSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 50 · function

```
void swappy::Settings::setSwapDuration(uint64_t swapNs)
```

AST · строки 50–57

```
52 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
53 Записывает в mSwapDuration значение std::chrono::nanoseconds(swapNs)
56 Вызывает notifyListeners()
```

<a id="sym-1819384"></a>

## swappy::Settings::setUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 59 · function

```
void swappy::Settings::setUseAffinity(bool tf)
```

AST · строки 59–66

```
61 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
62 Записывает в mUseAffinity значение tf
65 Вызывает notifyListeners()
```

<a id="sym-1819385"></a>

## swappy::Settings::getDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 68 · function

```
const Settings::DisplayTimings & swappy::Settings::getDisplayTimings() const
```

Границы Ctags · строки 68–71

```
69 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
70 Возвращает mDisplayTimings
```

<a id="sym-1819386"></a>

## swappy::Settings::getSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 73 · function

```
std::chrono::nanoseconds swappy::Settings::getSwapDuration() const
```

AST · строки 73–76

```
74 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
75 Возвращает mSwapDuration
```

<a id="sym-1819387"></a>

## swappy::Settings::getUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 78 · function

```
bool swappy::Settings::getUseAffinity() const
```

AST · строки 78–81

```
79 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
80 Возвращает mUseAffinity
```

<a id="sym-1819388"></a>

## swappy::Settings::notifyListeners

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.cpp, строка 83 · function

```
void swappy::Settings::notifyListeners()
```

AST · строки 83–95

```
85 Объявляет — std::vector<Listener> listeners;
87 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
88 Записывает в listeners значение mListeners
92 Перебор — for (const auto& listener : listeners)
93   Вызывает listener()
```

<a id="sym-1819389"></a>

## swappy::Settings::Settings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 44 · function

```
swappy::Settings::Settings(ConstructorTag)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1819390"></a>

## swappy::Settings::getInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 46 · prototype

```
Settings * swappy::Settings::getInstance()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819378)

<a id="sym-1819391"></a>

## swappy::Settings::reset

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 48 · prototype

```
void swappy::Settings::reset()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819379)

<a id="sym-1819392"></a>

## swappy::Settings::addListener

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 51 · prototype

```
void swappy::Settings::addListener(Listener listener)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819380)

<a id="sym-1819393"></a>

## swappy::Settings::removeAllListeners

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 52 · prototype

```
void swappy::Settings::removeAllListeners()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819381)

<a id="sym-1819394"></a>

## swappy::Settings::setDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 54 · prototype

```
void swappy::Settings::setDisplayTimings(const DisplayTimings & displayTimings)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819382)

<a id="sym-1819395"></a>

## swappy::Settings::setSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 55 · prototype

```
void swappy::Settings::setSwapDuration(uint64_t swapNs)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819383)

<a id="sym-1819396"></a>

## swappy::Settings::setUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 56 · prototype

```
void swappy::Settings::setUseAffinity(bool)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819384)

<a id="sym-1819397"></a>

## swappy::Settings::getDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 58 · prototype

```
const DisplayTimings & swappy::Settings::getDisplayTimings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1819398"></a>

## swappy::Settings::getSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 59 · prototype

```
std::chrono::nanoseconds swappy::Settings::getSwapDuration() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819386)

<a id="sym-1819399"></a>

## swappy::Settings::getUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 60 · prototype

```
bool swappy::Settings::getUseAffinity() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819387)

<a id="sym-1819400"></a>

## swappy::Settings::notifyListeners

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 63 · prototype

```
void swappy::Settings::notifyListeners()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819388)

<a id="sym-1819401"></a>

## swappy::Settings::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 68 · prototype

```
std::vector<Listener> mListeners swappy::Settings::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819402"></a>

## swappy::Settings::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 70 · prototype

```
DisplayTimings mDisplayTimings swappy::Settings::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819403"></a>

## swappy::Settings::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 71 · prototype

```
std::chrono::nanoseconds mSwapDuration swappy::Settings::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819404"></a>

## swappy::Settings::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Settings.h, строка 73 · prototype

```
bool mUseAffinity swappy::Settings::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819405"></a>

## swappy::SwappyCommonSettings::getFromApp

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 66 · function

```
bool swappy::SwappyCommonSettings::getFromApp(JNIEnv * env,jobject jactivity,SwappyCommonSettings * out)
```

AST · строки 66–131

```
68 Если (out == nullptr)
68   Возвращает false
70 Вызывает SWAPPY_LOGI("Swappy version %d.%d", SWAPPY_MAJOR_VERSION, SWAPPY_MINOR_VERSION)
73 Записывает в out->sdkVersion значение getSDKVersion(env)
75 Объявляет — jclass activityClass = env->FindClass("android/app/NativeActivity");
76 Объявляет — jclass windowManagerClass = env->FindClass("android/view/WindowManager");
77 Объявляет — jclass displayClass = env->FindClass("android/view/Display");
79 Объявляет — jmethodID getWindowManager = env->GetMethodID( activityClass, "getWindowManager", "()Landroid/view/WindowManager;");
82 Объявляет — jmethodID getDefaultDisplay = env->GetMethodID( windowManagerClass, "getDefaultDisplay", "()Landroid/view/Display;");
85 Объявляет — jobject wm = env->CallObjectMethod(jactivity, getWindowManager);
86 Объявляет — jobject display = env->CallObjectMethod(wm, getDefaultDisplay);
88 Объявляет — jmethodID getRefreshRate = env->GetMethodID(displayClass, "getRefreshRate", "()F");
91 Объявляет — const float refreshRateHz = env->CallFloatMethod(display, getRefreshRate);
93 Объявляет — jmethodID getAppVsyncOffsetNanos = env->GetMethodID(displayClass, "getAppVsyncOffsetNanos", "()J");
98 Если (getAppVsyncOffsetNanos == 0 || env->ExceptionOccurred())
99   Вызывает SWAPPY_LOGE("Error while getting method: getAppVsyncOffsetNanos")
100   Вызывает env->ExceptionClear()
101   Возвращает false
103 Объявляет — const long appVsyncOffsetNanos = env->CallLongMethod(display, getAppVsyncOffsetNanos);
106 Объявляет — jmethodID getPresentationDeadlineNanos = env->GetMethodID(displayClass, "getPresentationDeadlineNanos", "()J");
109 Если (getPresentationDeadlineNanos == 0 || env->ExceptionOccurred())
110   Вызывает SWAPPY_LOGE("Error while getting method: getPresentationDeadlineNanos")
111   Возвращает false
114 Объявляет — const long vsyncPresentationDeadlineNanos = env->CallLongMethod(display, getPresentationDeadlineNanos);
117 Объявляет — const long ONE_MS_IN_NS = 1000 * 1000;
118 Объявляет — const long ONE_S_IN_NS = ONE_MS_IN_NS * 1000;
120 Объявляет — const long vsyncPeriodNanos = static_cast<long>(ONE_S_IN_NS / refreshRateHz);
122 Объявляет — const long sfVsyncOffsetNanos = vsyncPeriodNanos - (vsyncPresentationDeadlineNanos - ONE_MS_IN_NS);
125 Объявляет — using std::chrono::nanoseconds;
126 Записывает в out->refreshPeriod значение nanoseconds(vsyncPeriodNanos)
127 Записывает в out->appVsyncOffset значение nanoseconds(appVsyncOffsetNanos)
128 Записывает в out->sfVsyncOffset значение nanoseconds(sfVsyncOffsetNanos)
130 Возвращает true
```

<a id="sym-1819406"></a>

## swappy::SwappyCommon::SwappyCommon

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 133 · function

```
swappy::SwappyCommon::SwappyCommon(JNIEnv * env,jobject jactivity)
```

AST · строки 133–203

```
134 Инициализирует — : mJactivity(env->NewGlobalRef(jactivity)), mMeasuredSwapDuration(nanoseconds(0)), mAutoSwapInterval(1), mValid(false)
138 Записывает в mLibAndroid значение dlopen("libandroid.so", RTLD_NOW | RTLD_LOCAL)
139 Если (mLibAndroid == nullptr)
140   Вызывает SWAPPY_LOGE("FATAL: cannot open libandroid.so: %s", strerror(errno))
141   Завершает вызов без значения
144 Если (!SwappyCommonSettings::getFromApp(env, mJactivity, &mCommonSettings))
145   Завершает вызов без значения
147 Вызывает env->GetJavaVM(&mJVM)
149 Если (isDeviceUnsupported())
150   Вызывает SWAPPY_LOGE("Device is unsupported")
151   Завершает вызов без значения
154 Если (!SwappyDisplayManager::useSwappyDisplayManager( mCommonSettings.sdkVersion))
156   Записывает в mANativeWindow_setFrameRate значение reinterpret_cast<PFN_ANativeWindow_setFrameRate>( dlsym(mLibAndroid, "ANativeWindow_setFrameRate"))
161 Записывает в mChoreographerFilter значение std::make_unique<ChoreographerFilter>( mCommonSettings.refreshPeriod, mCommonSettings.sfVsyncOffset - mCommonSettings.appVsyncOffset, [this](std::optional<std::chrono::nanoseconds> sfToVsyncDelay) { return wakeClient(sfToVsyncDelay); })
168 Записывает в mChoreographerThread значение ChoreographerThread::createChoreographerThread( ChoreographerThread::Type::Swappy, mJVM, jactivity, [this](std::optional<std::chrono::nanoseconds> sfToVsyncDelay) { mChoreographerFilter->onChoreographer(sfToVsyncDelay); }, [this] { onRefreshRateChanged(); }, mCommonSettings.sdkVersion)
174 Если (!mChoreographerThread->isInitialized())
175   Вызывает SWAPPY_LOGE("failed to initialize ChoreographerThread")
176   Завершает вызов без значения
178 Если (USE_DISPLAY_MANAGER && SwappyDisplayManager::usesMinSdkOrLater(mCommonSettings.sdkVersion))
180   Записывает в mDisplayManager значение std::make_unique<SwappyDisplayManager>(mJVM, jactivity)
183   Если (!mDisplayManager->isInitialized())
184     Записывает в mDisplayManager значение nullptr
185     Вызывает SWAPPY_LOGE("failed to initialize DisplayManager")
186     Завершает вызов без значения
190 Вызывает Settings::getInstance()->addListener([this]() { onSettingsChanged(); })
191 Вызывает Settings::getInstance()->setDisplayTimings({mCommonSettings.refreshPeriod, mCommonSettings.appVsyncOffset, mCommonSettings.sfVsyncOffset})
195 Записывает в mInitialRefreshPeriod значение mCommonSettings.refreshPeriod
196 Вызывает SWAPPY_LOGI( "Initialized Swappy with vsyncPeriod=%lld, appOffset=%lld, " "sfOffset=%lld", (long long)mCommonSettings.refreshPeriod.count(), (long long)mCommonSettings.appVsyncOffset.count(), (long long)mCommonSettings.sfVsyncOffset.count())
202 Записывает в mValid значение true
```

<a id="sym-1819407"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0202

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 164 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0202(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

Лямбда AST · строки 164–166

```
164 Захват лямбды — [this]
165 Возвращает wakeClient(sfToVsyncDelay)
```

<a id="sym-1819408"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0302

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 170 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0302(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

Лямбда AST · строки 170–172

```
170 Захват лямбды — [this]
171 Вызывает mChoreographerFilter->onChoreographer(sfToVsyncDelay)
```

<a id="sym-1819409"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0402

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 173 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0402
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this]
173 Вызывает onRefreshRateChanged()
```

<a id="sym-1819410"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0502

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 190 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0502()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Вызывает onSettingsChanged()
```

<a id="sym-1819411"></a>

## swappy::SwappyCommon::SwappyCommon

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 206 · function

```
swappy::SwappyCommon::SwappyCommon(const SwappyCommonSettings & settings)
```

AST · строки 206–238

```
207 Инициализирует — : mJactivity(nullptr), mCommonSettings(settings), mMeasuredSwapDuration(nanoseconds(0)), mAutoSwapInterval(1), mValid(true)
212 Записывает в mChoreographerFilter значение std::make_unique<ChoreographerFilter>( mCommonSettings.refreshPeriod, mCommonSettings.sfVsyncOffset - mCommonSettings.appVsyncOffset, [this](std::optional<std::chrono::nanoseconds> sfToVsyncDelay) { return wakeClient(sfToVsyncDelay); })
218 Записывает в mUsingExternalChoreographer значение true
219 Записывает в mChoreographerThread значение ChoreographerThread::createChoreographerThread( ChoreographerThread::Type::App, nullptr, nullptr, [this](std::optional<std::chrono::nanoseconds> sfToVsyncDelay) { mChoreographerFilter->onChoreographer(sfToVsyncDelay); }, [] {}, mCommonSettings.sdkVersion)
226 Вызывает Settings::getInstance()->addListener([this]() { onSettingsChanged(); })
227 Вызывает Settings::getInstance()->setDisplayTimings({mCommonSettings.refreshPeriod, mCommonSettings.appVsyncOffset, mCommonSettings.sfVsyncOffset})
231 Записывает в mInitialRefreshPeriod значение mCommonSettings.refreshPeriod
232 Вызывает SWAPPY_LOGI( "Initialized Swappy with vsyncPeriod=%lld, appOffset=%lld, " "sfOffset=%lld", (long long)mCommonSettings.refreshPeriod.count(), (long long)mCommonSettings.appVsyncOffset.count(), (long long)mCommonSettings.sfVsyncOffset.count())
```

<a id="sym-1819412"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0602

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 215 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0602(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

Лямбда AST · строки 215–217

```
215 Захват лямбды — [this]
216 Возвращает wakeClient(sfToVsyncDelay)
```

<a id="sym-1819413"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0702

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 221 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0702(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

Лямбда AST · строки 221–223

```
221 Захват лямбды — [this]
222 Вызывает mChoreographerFilter->onChoreographer(sfToVsyncDelay)
```

<a id="sym-1819414"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0802

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 224 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0802
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Пустое тело функции.
```

<a id="sym-1819415"></a>

## swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0902

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 226 · function

```
swappy::SwappyCommon::SwappyCommon::__anonfcd6215b0902()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Вызывает onSettingsChanged()
```

<a id="sym-1819416"></a>

## swappy::SwappyCommon::~SwappyCommon

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 240 · function

```
swappy::SwappyCommon::~SwappyCommon()
```

AST · строки 240–256

```
243 Вызывает Settings::getInstance()->removeAllListeners()
245 Вызывает mChoreographerThread.reset()
246 Вызывает mChoreographerFilter.reset()
248 Вызывает Settings::reset()
250 Если (mJactivity != nullptr)
251   Объявляет — JNIEnv* env;
252   Вызывает mJVM->AttachCurrentThread(&env, nullptr)
254   Вызывает env->DeleteGlobalRef(mJactivity)
```

<a id="sym-1819417"></a>

## swappy::SwappyCommon::onRefreshRateChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 258 · function

```
void swappy::SwappyCommon::onRefreshRateChanged()
```

AST · строки 258–275

```
259 Объявляет — JNIEnv* env;
260 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
262 Вызывает SWAPPY_LOGV("onRefreshRateChanged")
264 Объявляет — SwappyCommonSettings settings;
265 Если (!SwappyCommonSettings::getFromApp(env, mJactivity, &settings))
266   Вызывает SWAPPY_LOGE("failed to query display timings")
267   Завершает вызов без значения
270 Вызывает Settings::getInstance()->setDisplayTimings({settings.refreshPeriod, settings.appVsyncOffset, settings.sfVsyncOffset})
273 Вызывает SWAPPY_LOGV("onRefreshRateChanged: refresh rate: %.0fHz", 1e9f / settings.refreshPeriod.count())
```

<a id="sym-1819418"></a>

## swappy::SwappyCommon::wakeClient

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 277 · function

```
nanoseconds swappy::SwappyCommon::wakeClient(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

AST · строки 277–291

```
279 Объявляет — std::lock_guard<std::mutex> lock(mWaitingMutex);
280 Операция — ++mCurrentFrame
285 Записывает в mCurrentFrameTimestamp значение std::chrono::steady_clock::now() + mMeasuredSwapDuration.load() + 1ms
288 Записывает в mSfToVsyncDelay значение sfToVsyncDelay
289 Вызывает mWaitingCondition.notify_all()
290 Возвращает mMeasuredSwapDuration
```

<a id="sym-1819419"></a>

## swappy::SwappyCommon::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 293 · function

```
void swappy::SwappyCommon::onChoreographer(int64_t frameTimeNanos)
```

AST · строки 293–307

```
294 Вызывает TRACE_CALL()
296 Если (!mUsingExternalChoreographer)
297   Записывает в mUsingExternalChoreographer значение true
298   Записывает в mChoreographerThread значение ChoreographerThread::createChoreographerThread( ChoreographerThread::Type::App, nullptr, nullptr, [this](std::optional<std::chrono::nanoseconds> sfToVsyncDelay) { mChoreographerFilter->onChoreographer(sfToVsyncDelay); }, [this] { onRefreshRateChanged(); }, mCommonSettings.sdkVersion)
306 Вызывает mChoreographerThread->postFrameCallbacks()
```

<a id="sym-1819420"></a>

## swappy::SwappyCommon::onChoreographer::__anonfcd6215b0a02

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 300 · function

```
swappy::SwappyCommon::onChoreographer::__anonfcd6215b0a02(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

Лямбда AST · строки 300–302

```
300 Захват лямбды — [this]
301 Вызывает mChoreographerFilter->onChoreographer(sfToVsyncDelay)
```

<a id="sym-1819421"></a>

## swappy::SwappyCommon::onChoreographer::__anonfcd6215b0b02

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 303 · function

```
swappy::SwappyCommon::onChoreographer::__anonfcd6215b0b02
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [this]
303 Вызывает onRefreshRateChanged()
```

<a id="sym-1819422"></a>

## swappy::SwappyCommon::waitForNextFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 309 · function

```
bool swappy::SwappyCommon::waitForNextFrame(const SwapHandlers & h)
```

AST · строки 309–365

```
310 Объявляет — int lateFrames = 0;
311 Объявляет — bool presentationTimeIsNeeded;
315 Вызывает mMutex.lock()
316 Объявляет — bool localAutoSwapIntervalEnabled = mAutoSwapIntervalEnabled;
317 Объявляет — bool localFramePacingEnabled = mFramePacingEnabled;
321 Объявляет — bool localBlockingWaitEnabled = mBlockingWaitEnabled || mFramePacingEnabled;
322 Вызывает mMutex.unlock()
324 Объявляет — const nanoseconds cpuTime = (mStartFrameTime.time_since_epoch().count() == 0) ? 0ns : std::chrono::steady_clock::now() - mStartFrameTime;
328 Вызывает mCPUTracer.endTrace()
330 Вызывает preWaitCallbacks()
335 Если (mCommonSettings.refreshPeriod * mAutoSwapInterval <= mAutoSwapIntervalThreshold.load() || !localAutoSwapIntervalEnabled)
338   Если (localFramePacingEnabled)
338     Вызывает waitUntilTargetFrame()
340   Если (localBlockingWaitEnabled)
342     Цикл с условием — while (!h.lastFrameIsComplete())
343       Операция — lateFrames++
344       Вызывает waitOneFrame()
348   Обновляет mPresentationTime операцией += с lateFrames * mCommonSettings.refreshPeriod
349   Записывает в presentationTimeIsNeeded значение localFramePacingEnabled
350 Иначе
351   Записывает в presentationTimeIsNeeded значение false
355 Объявляет — const nanoseconds gpuTime = (h.lastFrameIsComplete()) ? h.getPrevFrameGpuTime() : -1ns;
359 Если (localFramePacingEnabled)
360   Вызывает addFrameDuration({cpuTime, gpuTime, mCurrentFrame > mTargetFrame})
362 Вызывает postWaitCallbacks(cpuTime, gpuTime)
364 Возвращает presentationTimeIsNeeded
```

<a id="sym-1819423"></a>

## swappy::SwappyCommon::updateDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 367 · function

```
void swappy::SwappyCommon::updateDisplayTimings()
```

AST · строки 367–444

```
369 Если (mDisplayManager)
370   Записывает в mSupportedRefreshPeriods значение mDisplayManager->getSupportedRefreshPeriods()
374 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
375 Вызывает SWAPPY_LOGW_ONCE_IF(!mWindow, "ANativeWindow not configured, frame rate will not be " "reported to Android platform")
379 Если (mFramePacingToggleRequested)
381   Записывает в mFramePacingEnabled значение !mFramePacingEnabled
382   Записывает в mFramePacingToggleRequested значение false
384 Если (mFramePacingResetRequested)
386   Вызывает setPreferredRefreshPeriod(mInitialRefreshPeriod)
387   Записывает в mFramePacingResetRequested значение false
388   Завершает вызов без значения
391 Если (!mFramePacingEnabled)
392   Завершает вызов без значения
395 Если (!mTimingSettingsNeedUpdate && !mWindowChanged)
396   Завершает вызов без значения
399 Записывает в mTimingSettingsNeedUpdate значение false
401 Если (!mWindowChanged && mCommonSettings.refreshPeriod == mNextTimingSettings.refreshPeriod && mSwapDuration == mNextTimingSettings.swapDuration)
404   Завершает вызов без значения
407 Записывает в mWindowChanged значение false
408 Записывает в mCommonSettings.refreshPeriod значение mNextTimingSettings.refreshPeriod
410 Объявляет — const auto pipelineFrameTime = mFrameDurations.getAverageFrameTime().getTime(PipelineMode::On);
412 Объявляет — const auto swapDuration = pipelineFrameTime != 0ns ? pipelineFrameTime : mSwapDuration;
414 Записывает в mAutoSwapInterval значение calculateSwapInterval(swapDuration, mCommonSettings.refreshPeriod)
416 Записывает в mPipelineMode значение PipelineMode::On
418 Объявляет — const bool swapIntervalValid = mNextTimingSettings.refreshPeriod * mAutoSwapInterval >= mNextTimingSettings.swapDuration;
421 Объявляет — const bool swapIntervalChangedBySettings = mSwapDuration != mNextTimingSettings.swapDuration;
424 Записывает в mSwapDuration значение mNextTimingSettings.swapDuration
425 Если (!mAutoSwapIntervalEnabled || swapIntervalChangedBySettings || !swapIntervalValid)
427   Записывает в mAutoSwapInterval значение calculateSwapInterval(mSwapDuration, mCommonSettings.refreshPeriod)
429   Записывает в mPipelineMode значение PipelineMode::On
430   Вызывает setPreferredRefreshPeriod(mSwapDuration)
433 Если (mNextModeId == -1 && mLatestFrameRateVote == 0)
434   Вызывает setPreferredRefreshPeriod(mSwapDuration)
437 Вызывает mFrameDurations.clear()
439 Вызывает TRACE_INT("mSwapDuration", int(mSwapDuration.count()))
440 Вызывает TRACE_INT("mAutoSwapInterval", mAutoSwapInterval)
441 Вызывает TRACE_INT("mCommonSettings.refreshPeriod", mCommonSettings.refreshPeriod.count())
443 Вызывает TRACE_INT("mPipelineMode", static_cast<int>(mPipelineMode))
```

<a id="sym-1819424"></a>

## swappy::SwappyCommon::onPreSwap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 446 · function

```
void swappy::SwappyCommon::onPreSwap(const SwapHandlers & h)
```

AST · строки 446–463

```
447 Если (!mUsingExternalChoreographer)
448   Вызывает mChoreographerThread->postFrameCallbacks()
453 Если (mPipelineMode == PipelineMode::On)
454   Записывает в mPresentationTimeNeeded значение waitForNextFrame(h)
455 Иначе
456   Записывает в mPresentationTimeNeeded значение (mCommonSettings.refreshPeriod * mAutoSwapInterval <= mAutoSwapIntervalThreshold.load())
461 Записывает в mSwapTime значение std::chrono::steady_clock::now()
462 Вызывает preSwapBuffersCallbacks()
```

<a id="sym-1819425"></a>

## swappy::SwappyCommon::onPostSwap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 465 · function

```
void swappy::SwappyCommon::onPostSwap(const SwapHandlers & h)
```

AST · строки 465–483

```
466 Вызывает postSwapBuffersCallbacks()
468 Вызывает updateMeasuredSwapDuration(std::chrono::steady_clock::now() - mSwapTime)
470 Если (mPipelineMode == PipelineMode::Off)
471   Вызывает waitForNextFrame(h)
474 Если (updateSwapInterval())
475   Вызывает swapIntervalChangedCallbacks()
476   Вызывает TRACE_INT("mPipelineMode", static_cast<int>(mPipelineMode))
477   Вызывает TRACE_INT("mAutoSwapInterval", mAutoSwapInterval)
480 Вызывает updateDisplayTimings()
482 Вызывает startFrame()
```

<a id="sym-1819426"></a>

## swappy::SwappyCommon::updateMeasuredSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 485 · function

```
void swappy::SwappyCommon::updateMeasuredSwapDuration(nanoseconds duration)
```

AST · строки 485–499

```
487 Записывает в mMeasuredSwapDuration значение (mMeasuredSwapDuration.load() * 4 / 5) + duration / 5
496 Если (mMeasuredSwapDuration.load() > (mCommonSettings.refreshPeriod / 2))
497   Вызывает mMeasuredSwapDuration.store(mCommonSettings.refreshPeriod / 2)
```

<a id="sym-1819427"></a>

## swappy::SwappyCommon::getSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 501 · function

```
nanoseconds swappy::SwappyCommon::getSwapDuration()
```

AST · строки 501–504

```
502 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
503 Возвращает mAutoSwapInterval * mCommonSettings.refreshPeriod
```

<a id="sym-1819428"></a>

## swappy::SwappyCommon::FrameDurations::add

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 506 · function

```
void swappy::SwappyCommon::FrameDurations::add(FrameDuration frameDuration)
```

Границы Ctags · строки 506–522

```
507 Объявляет — const auto now = std::chrono::steady_clock::now();
508 Вызывает mFrames.push_back({now, frameDuration})
509 Обновляет mFrameDurationsSum операцией += с frameDuration
510 Если (frameDuration.frameMiss())
511   Операция — mMissedFrameCount++
514 Цикл с условием — while (mFrames.size() >= 2 && now - (mFrames.begin() + 1)->first > FRAME_DURATION_SAMPLE_SECONDS)
516   Обновляет mFrameDurationsSum операцией -= с mFrames.front().second
517   Если (mFrames.front().second.frameMiss())
518     Операция — mMissedFrameCount--
520   Вызывает mFrames.pop_front()
```

<a id="sym-1819429"></a>

## swappy::SwappyCommon::FrameDurations::hasEnoughSamples

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 524 · function

```
bool swappy::SwappyCommon::FrameDurations::hasEnoughSamples() const
```

Границы Ctags · строки 524–527

```
525 Возвращает (!mFrames.empty()) && (mFrames.back().first - mFrames.front().first > FRAME_DURATION_SAMPLE_SECONDS)
```

<a id="sym-1819430"></a>

## swappy::SwappyCommon::FrameDurations::getAverageFrameTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 529 · function

```
SwappyCommon::FrameDuration swappy::SwappyCommon::FrameDurations::getAverageFrameTime() const
```

Границы Ctags · строки 529–536

```
531 Если (hasEnoughSamples())
532   Возвращает mFrameDurationsSum / mFrames.size()
535 Возвращает {}
```

<a id="sym-1819431"></a>

## swappy::SwappyCommon::FrameDurations::getMissedFramePercent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 538 · function

```
int swappy::SwappyCommon::FrameDurations::getMissedFramePercent() const
```

Границы Ctags · строки 538–540

```
539 Возвращает round(mMissedFrameCount * 100.0f / mFrames.size())
```

<a id="sym-1819432"></a>

## swappy::SwappyCommon::FrameDurations::clear

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 542 · function

```
void swappy::SwappyCommon::FrameDurations::clear()
```

Границы Ctags · строки 542–546

```
543 Вызывает mFrames.clear()
544 Записывает в mFrameDurationsSum значение {}
545 Записывает в mMissedFrameCount значение 0
```

<a id="sym-1819433"></a>

## swappy::SwappyCommon::addFrameDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 548 · function

```
void swappy::SwappyCommon::addFrameDuration(FrameDuration duration)
```

AST · строки 548–555

```
549 Вызывает SWAPPY_LOGV("cpuTime = %.2f", duration.getCpuTime().count() / 1e6f)
550 Вызывает SWAPPY_LOGV("gpuTime = %.2f", duration.getGpuTime().count() / 1e6f)
551 Вызывает SWAPPY_LOGV("frame %s", duration.frameMiss() ? "MISS" : "on time")
553 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
554 Вызывает mFrameDurations.add(duration)
```

<a id="sym-1819434"></a>

## swappy::SwappyCommon::swapSlower

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 557 · function

```
bool swappy::SwappyCommon::swapSlower(const FrameDuration & averageFrameTime,const nanoseconds & upperBound,int newSwapInterval)
```

AST · строки 557–591

```
560 Объявляет — bool swappedSlower = false;
561 Вызывает SWAPPY_LOGV("Rendering takes too much time for the given config")
563 Объявляет — const auto frameFitsUpperBound = averageFrameTime.getTime(PipelineMode::On) <= upperBound;
565 Объявляет — const auto swapDurationWithinThreshold = mCommonSettings.refreshPeriod * mAutoSwapInterval <= mAutoSwapIntervalThreshold.load() + FRAME_MARGIN;
570 Если ((mPipelineMode == PipelineMode::On || !frameFitsUpperBound) && swapDurationWithinThreshold)
572   Объявляет — int originalAutoSwapInterval = mAutoSwapInterval;
573   Если (newSwapInterval > mAutoSwapInterval)
574     Записывает в mAutoSwapInterval значение newSwapInterval
575   Иначе
576     Операция — mAutoSwapInterval++
578   Если (mAutoSwapInterval != originalAutoSwapInterval)
579     Вызывает SWAPPY_LOGV("Changing Swap interval to %d from %d", mAutoSwapInterval, originalAutoSwapInterval)
581     Записывает в swappedSlower значение true
585 Если (mPipelineMode == PipelineMode::Off)
586   Вызывает SWAPPY_LOGV("turning on pipelining")
587   Записывает в mPipelineMode значение PipelineMode::On
590 Возвращает swappedSlower
```

<a id="sym-1819435"></a>

## swappy::SwappyCommon::swapFaster

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 593 · function

```
bool swappy::SwappyCommon::swapFaster(int newSwapInterval)
```

AST · строки 593–612

```
594 Объявляет — bool swappedFaster = false;
595 Объявляет — int originalAutoSwapInterval = mAutoSwapInterval;
596 Цикл с условием — while (newSwapInterval < mAutoSwapInterval && swapFasterCondition())
597   Операция — mAutoSwapInterval--
600 Если (mAutoSwapInterval != originalAutoSwapInterval)
601   Вызывает SWAPPY_LOGV("Rendering is much shorter for the given config")
602   Вызывает SWAPPY_LOGV("Changing Swap interval to %d from %d", mAutoSwapInterval, originalAutoSwapInterval)
606   Вызывает SWAPPY_LOGV("Turning on pipelining")
607   Записывает в mPipelineMode значение PipelineMode::On
608   Записывает в swappedFaster значение true
611 Возвращает swappedFaster
```

<a id="sym-1819436"></a>

## swappy::SwappyCommon::updateSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 614 · function

```
bool swappy::SwappyCommon::updateSwapInterval()
```

AST · строки 614–699

```
615 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
619 Если (mFramePacingResetRequested)
620   Записывает в mAutoSwapInterval значение 1
621   Записывает в mMeasuredSwapDuration значение 0ns
622   Записывает в mSwapDuration значение 0ns
623   Записывает в mCommonSettings.refreshPeriod значение mInitialRefreshPeriod
624   Вызывает mFrameDurations.clear()
625   Возвращает true
627 Если (!mAutoSwapIntervalEnabled)
627   Возвращает false
629 Если (!mFrameDurations.hasEnoughSamples())
629   Возвращает false
631 Объявляет — const auto averageFrameTime = mFrameDurations.getAverageFrameTime();
632 Объявляет — const auto pipelineFrameTime = averageFrameTime.getTime(PipelineMode::On);
633 Объявляет — const auto nonPipelineFrameTime = averageFrameTime.getTime(PipelineMode::Off);
639 Объявляет — const int newSwapInterval = calculateSwapInterval(pipelineFrameTime, mCommonSettings.refreshPeriod);
643 Объявляет — const nanoseconds upperBoundForThisRefresh = mCommonSettings.refreshPeriod * mAutoSwapInterval;
645 Объявляет — const nanoseconds lowerBoundForThisRefresh = mCommonSettings.refreshPeriod * (mAutoSwapInterval - 1) - FRAME_MARGIN;
648 Объявляет — const int missedFramesPercent = mFrameDurations.getMissedFramePercent();
650 Вызывает SWAPPY_LOGV("mPipelineMode = %d", static_cast<int>(mPipelineMode))
651 Вызывает SWAPPY_LOGV("Average cpu frame time = %.2f", (averageFrameTime.getCpuTime().count()) / 1e6f)
653 Вызывает SWAPPY_LOGV("Average gpu frame time = %.2f", (averageFrameTime.getGpuTime().count()) / 1e6f)
655 Вызывает SWAPPY_LOGV("upperBound = %.2f", upperBoundForThisRefresh.count() / 1e6f)
656 Вызывает SWAPPY_LOGV("lowerBound = %.2f", lowerBoundForThisRefresh.count() / 1e6f)
657 Вызывает SWAPPY_LOGV("frame missed = %d%%", missedFramesPercent)
659 Объявляет — bool configChanged = false;
660 Вызывает SWAPPY_LOGV("pipelineFrameTime = %.2f", pipelineFrameTime.count() / 1e6f)
661 Объявляет — const auto nonPipelinePercent = (100.f + NON_PIPELINE_PERCENT) / 100.f;
665 Если (missedFramesPercent > FRAME_DROP_THRESHOLD)
666   Если (swapSlower(averageFrameTime, upperBoundForThisRefresh, newSwapInterval))
668     Записывает в configChanged значение true
674 Иначе
674   Если (missedFramesPercent == 0 && swapFasterCondition() && pipelineFrameTime < lowerBoundForThisRefresh)
676     Если (swapFaster(newSwapInterval))
676       Записывает в configChanged значение true
683   Иначе
683     Если (mPipelineModeAutoMode && mPipelineMode == PipelineMode::On && nonPipelineFrameTime * nonPipelinePercent < upperBoundForThisRefresh)
686       Вызывает SWAPPY_LOGV( "Rendering time fits the current swap interval without pipelining")
688       Записывает в mPipelineMode значение PipelineMode::Off
689       Записывает в configChanged значение true
692 Если (configChanged)
693   Вызывает mFrameDurations.clear()
696 Вызывает setPreferredRefreshPeriod(pipelineFrameTime)
698 Возвращает configChanged
```

<a id="sym-1819437"></a>

## swappy::addToTracers

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 702 · function

```
void swappy::addToTracers(Tracers & tracers,Func func,void * userData)
```

AST · строки 702–706

```
703 Если (func != nullptr)
704   Вызывает tracers.push_back({func, userData})
```

<a id="sym-1819438"></a>

## swappy::removeFromTracers

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 709 · function

```
void swappy::removeFromTracers(Tracers & tracers,Func func)
```

AST · строки 709–719

```
710 Если (func != nullptr)
711   Цикл — for (auto it = tracers.begin(); it != tracers.end();)
712     Объявляет — auto jt = it;
713     Операция — it++
714     Если (jt->function == func)
715       Вызывает tracers.erase(jt)
```

<a id="sym-1819439"></a>

## swappy::SwappyCommon::addTracerCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 721 · function

```
void swappy::SwappyCommon::addTracerCallbacks(const SwappyTracer & tracer)
```

AST · строки 721–732

```
722 Вызывает addToTracers(mInjectedTracers.preWait, tracer.preWait, tracer.userData)
723 Вызывает addToTracers(mInjectedTracers.postWait, tracer.postWait, tracer.userData)
724 Вызывает addToTracers(mInjectedTracers.preSwapBuffers, tracer.preSwapBuffers, tracer.userData)
726 Вызывает addToTracers(mInjectedTracers.postSwapBuffers, tracer.postSwapBuffers, tracer.userData)
728 Вызывает addToTracers(mInjectedTracers.startFrame, tracer.startFrame, tracer.userData)
730 Вызывает addToTracers(mInjectedTracers.swapIntervalChanged, tracer.swapIntervalChanged, tracer.userData)
```

<a id="sym-1819440"></a>

## swappy::SwappyCommon::removeTracerCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 734 · function

```
void swappy::SwappyCommon::removeTracerCallbacks(const SwappyTracer & tracer)
```

AST · строки 734–742

```
735 Вызывает removeFromTracers(mInjectedTracers.preWait, tracer.preWait)
736 Вызывает removeFromTracers(mInjectedTracers.postWait, tracer.postWait)
737 Вызывает removeFromTracers(mInjectedTracers.preSwapBuffers, tracer.preSwapBuffers)
738 Вызывает removeFromTracers(mInjectedTracers.postSwapBuffers, tracer.postSwapBuffers)
739 Вызывает removeFromTracers(mInjectedTracers.startFrame, tracer.startFrame)
740 Вызывает removeFromTracers(mInjectedTracers.swapIntervalChanged, tracer.swapIntervalChanged)
```

<a id="sym-1819441"></a>

## swappy::executeTracers

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 745 · function

```
void swappy::executeTracers(T & tracers,Args...args)
```

AST · строки 745–749

```
746 Перебор — for (const auto& tracer : tracers)
747   Вызывает tracer.function(tracer.userData, std::forward<Args>(args)...)
```

<a id="sym-1819442"></a>

## swappy::SwappyCommon::preSwapBuffersCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 751 · function

```
void swappy::SwappyCommon::preSwapBuffersCallbacks()
```

Передаёт управление executeTracers с аргументами mInjectedTracers.preSwapBuffers. Сам вызов записан как отдельная инструкция.

AST · строки 751–753

```
752 Вызывает executeTracers(mInjectedTracers.preSwapBuffers)
```

<a id="sym-1819443"></a>

## swappy::SwappyCommon::postSwapBuffersCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 755 · function

```
void swappy::SwappyCommon::postSwapBuffersCallbacks()
```

AST · строки 755–758

```
756 Вызывает executeTracers(mInjectedTracers.postSwapBuffers, (int64_t)mPresentationTime.time_since_epoch().count())
```

<a id="sym-1819444"></a>

## swappy::SwappyCommon::preWaitCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 760 · function

```
void swappy::SwappyCommon::preWaitCallbacks()
```

Передаёт управление executeTracers с аргументами mInjectedTracers.preWait. Сам вызов записан как отдельная инструкция.

AST · строки 760–762

```
761 Вызывает executeTracers(mInjectedTracers.preWait)
```

<a id="sym-1819445"></a>

## swappy::SwappyCommon::postWaitCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 764 · function

```
void swappy::SwappyCommon::postWaitCallbacks(nanoseconds cpuTime,nanoseconds gpuTime)
```

AST · строки 764–766

```
765 Вызывает executeTracers(mInjectedTracers.postWait, cpuTime.count(), gpuTime.count())
```

<a id="sym-1819446"></a>

## swappy::SwappyCommon::startFrameCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 768 · function

```
void swappy::SwappyCommon::startFrameCallbacks()
```

AST · строки 768–771

```
769 Вызывает executeTracers(mInjectedTracers.startFrame, mCurrentFrame, (int64_t)mPresentationTime.time_since_epoch().count())
```

<a id="sym-1819447"></a>

## swappy::SwappyCommon::swapIntervalChangedCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 773 · function

```
void swappy::SwappyCommon::swapIntervalChangedCallbacks()
```

Передаёт управление executeTracers с аргументами mInjectedTracers.swapIntervalChanged. Сам вызов записан как отдельная инструкция.

AST · строки 773–775

```
774 Вызывает executeTracers(mInjectedTracers.swapIntervalChanged)
```

<a id="sym-1819448"></a>

## swappy::SwappyCommon::setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 777 · function

```
void swappy::SwappyCommon::setAutoSwapInterval(bool enabled)
```

AST · строки 777–786

```
778 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
779 Записывает в mAutoSwapIntervalEnabled значение enabled
782 Если (!enabled)
783   Записывает в mPipelineMode значение PipelineMode::On
784   Вызывает TRACE_INT("mPipelineMode", static_cast<int>(mPipelineMode))
```

<a id="sym-1819449"></a>

## swappy::SwappyCommon::setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 788 · function

```
void swappy::SwappyCommon::setAutoPipelineMode(bool enabled)
```

AST · строки 788–796

```
789 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
790 Записывает в mPipelineModeAutoMode значение enabled
791 Вызывает TRACE_INT("mPipelineModeAutoMode", mPipelineModeAutoMode)
792 Если (!enabled)
793   Записывает в mPipelineMode значение PipelineMode::On
794   Вызывает TRACE_INT("mPipelineMode", static_cast<int>(mPipelineMode))
```

<a id="sym-1819450"></a>

## swappy::SwappyCommon::setPreferredDisplayModeId

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 798 · function

```
void swappy::SwappyCommon::setPreferredDisplayModeId(int modeId)
```

AST · строки 798–806

```
799 Если (!mDisplayManager || modeId < 0 || mNextModeId == modeId)
800   Завершает вызов без значения
803 Записывает в mNextModeId значение modeId
804 Вызывает mDisplayManager->setPreferredDisplayModeId(modeId)
805 Вызывает SWAPPY_LOGV("setPreferredDisplayModeId set to %d", modeId)
```

<a id="sym-1819451"></a>

## swappy::SwappyCommon::calculateSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 808 · function

```
int swappy::SwappyCommon::calculateSwapInterval(nanoseconds frameTime,nanoseconds refreshPeriod)
```

AST · строки 808–820

```
810 Если (frameTime < refreshPeriod)
811   Возвращает 1
814 Объявляет — auto div_result = div(frameTime.count(), refreshPeriod.count());
815 Объявляет — auto framesPerRefresh = div_result.quot;
816 Объявляет — auto framesPerRefreshRemainder = div_result.rem;
818 Возвращает (framesPerRefresh + (framesPerRefreshRemainder > REFRESH_RATE_MARGIN.count() ? 1 : 0))
```

<a id="sym-1819452"></a>

## swappy::SwappyCommon::setPreferredRefreshPeriod

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 822 · function

```
void swappy::SwappyCommon::setPreferredRefreshPeriod(nanoseconds frameTime)
```

AST · строки 822–879

```
823 Объявляет — const bool useSwappyDisplayManager = SwappyDisplayManager::useSwappyDisplayManager(mCommonSettings.sdkVersion);
826 Если (!useSwappyDisplayManager && mANativeWindow_setFrameRate && mWindow)
827   Объявляет — auto frameRate = 1e9f / frameTime.count();
829   Записывает в frameRate значение std::min(frameRate, 1e9f / (mSwapDuration).count())
830   Если (std::abs(mLatestFrameRateVote - frameRate) > FRAME_RATE_VOTE_MARGIN)
832     Записывает в mLatestFrameRateVote значение frameRate
833     Вызывает SWAPPY_LOGV("ANativeWindow_setFrameRate(%.2f)", frameRate)
834     Вызывает mANativeWindow_setFrameRate( mWindow, frameRate, ANATIVEWINDOW_FRAME_RATE_COMPATIBILITY_DEFAULT)
839   Вызывает TRACE_INT("preferredRefreshPeriod", (int)frameRate)
840 Иначе
841   Если (!mDisplayManager || !mSupportedRefreshPeriods)
842     Завершает вызов без значения
849   Объявляет — std::pair<nanoseconds, int> bestRefreshConfig;
850   Объявляет — nanoseconds minSwapDuration = 1s;
851   Перебор — for (const auto& refreshConfig : *mSupportedRefreshPeriods)
852     Объявляет — const auto period = refreshConfig.first;
853     Объявляет — const int swapIntervalForPeriod = calculateSwapInterval(frameTime, period);
855     Объявляет — const nanoseconds swapDuration = period * swapIntervalForPeriod;
859     Если (swapDuration + FRAME_MARGIN < mSwapDuration)
860       Переходит к следующей итерации — continue;
866     Если (swapDuration < minSwapDuration + FRAME_MARGIN)
867       Записывает в minSwapDuration значение swapDuration
868       Записывает в bestRefreshConfig значение refreshConfig
874   Вызывает TRACE_INT("preferredRefreshPeriod", bestRefreshConfig.first.count())
876   Вызывает setPreferredDisplayModeId(bestRefreshConfig.second)
```

<a id="sym-1819453"></a>

## swappy::SwappyCommon::onSettingsChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 881 · function

```
void swappy::SwappyCommon::onSettingsChanged()
```

AST · строки 881–893

```
882 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
884 Объявляет — TimingSettings timingSettings = TimingSettings::from(*Settings::getInstance());
889 Если (timingSettings != mNextTimingSettings)
890   Записывает в mNextTimingSettings значение timingSettings
891   Записывает в mTimingSettingsNeedUpdate значение true
```

<a id="sym-1819454"></a>

## swappy::SwappyCommon::startFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 895 · function

```
void swappy::SwappyCommon::startFrame()
```

AST · строки 895–959

```
896 Вызывает TRACE_CALL()
898 Объявляет — int32_t currentFrame;
899 Объявляет — std::chrono::steady_clock::time_point currentFrameTimestamp;
900 Объявляет — std::optional<std::chrono::nanoseconds> sfToVsyncDelay;
902 Объявляет — std::unique_lock<std::mutex> lock(mWaitingMutex);
903 Записывает в currentFrame значение mCurrentFrame
904 Записывает в currentFrameTimestamp значение mCurrentFrameTimestamp
905 Записывает в sfToVsyncDelay значение mSfToVsyncDelay
909 Объявляет — bool waitFrame = false;
911 Объявляет — const int intervals = (mPipelineMode == PipelineMode::On) ? 2 : 1;
914 Если (mBufferStuffingFixWait > 0 && mLastLatencyRecorded)
915   Объявляет — int32_t lastLatency = mLastLatencyRecorded();
916   Объявляет — int expectedLatency = mAutoSwapInterval * intervals;
917   Если (sfToVsyncDelay)
918     Обновляет expectedLatency операцией += с *sfToVsyncDelay / mCommonSettings.refreshPeriod
920   Вызывает TRACE_INT("ExpectedLatency", expectedLatency)
921   Если (mBufferStuffingFixCounter == 0)
922     Если (lastLatency > expectedLatency)
923       Операция — mMissedFrameCounter++
924       Если (mMissedFrameCounter >= mBufferStuffingFixWait)
925         Записывает в waitFrame значение true
926         Записывает в mBufferStuffingFixCounter значение 2 * lastLatency
927         Вызывает TRACE_INT("BufferStuffingFix", mBufferStuffingFixCounter)
929     Иначе
930       Записывает в mMissedFrameCounter значение 0
932   Иначе
933     Операция — --mBufferStuffingFixCounter
934     Вызывает TRACE_INT("BufferStuffingFix", mBufferStuffingFixCounter)
937 Записывает в mTargetFrame значение currentFrame + mAutoSwapInterval
938 Если (waitFrame)
938   Обновляет mTargetFrame операцией += с 1
942 Если (sfToVsyncDelay)
943   Обновляет currentFrameTimestamp операцией += с *sfToVsyncDelay - mCommonSettings.refreshPeriod / 2 - mMeasuredSwapDuration.load() - 1ms
951 Записывает в mPresentationTime значение currentFrameTimestamp + (mAutoSwapInterval * intervals) * mCommonSettings.refreshPeriod
955 Записывает в mStartFrameTime значение std::chrono::steady_clock::now()
956 Вызывает mCPUTracer.startTrace()
958 Вызывает startFrameCallbacks()
```

<a id="sym-1819455"></a>

## swappy::SwappyCommon::waitUntil

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 961 · function

```
void swappy::SwappyCommon::waitUntil(int32_t target)
```

AST · строки 961–973

```
962 Вызывает TRACE_CALL()
963 Объявляет — std::unique_lock<std::mutex> lock(mWaitingMutex);
964 Вызывает mWaitingCondition.wait(lock, [&]() { if (mCurrentFrame < target) { if (!mUsingExternalChoreographer) { mChoreographerThread->postFrameCallbacks(); } return false; } return true; })
```

<a id="sym-1819456"></a>

## swappy::SwappyCommon::waitUntil::__anonfcd6215b0c02

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 964 · function

```
swappy::SwappyCommon::waitUntil::__anonfcd6215b0c02()
```

Лямбда AST · строки 964–972

```
964 Захват лямбды — [&]
965 Если (mCurrentFrame < target)
966   Если (!mUsingExternalChoreographer)
967     Вызывает mChoreographerThread->postFrameCallbacks()
969   Возвращает false
971 Возвращает true
```

<a id="sym-1819457"></a>

## swappy::SwappyCommon::waitUntilTargetFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 975 · function

```
void swappy::SwappyCommon::waitUntilTargetFrame()
```

Передаёт управление waitUntil с аргументами mTargetFrame. Сам вызов записан как отдельная инструкция.

AST · строки 975–975

```
975 Вызывает waitUntil(mTargetFrame)
```

<a id="sym-1819458"></a>

## swappy::SwappyCommon::waitOneFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 977 · function

```
void swappy::SwappyCommon::waitOneFrame()
```

Передаёт управление waitUntil с аргументами mCurrentFrame + 1. Сам вызов записан как отдельная инструкция.

AST · строки 977–977

```
977 Вызывает waitUntil(mCurrentFrame + 1)
```

<a id="sym-1819459"></a>

## swappy::SwappyCommonSettings::getSDKVersion

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 979 · function

```
SdkVersion swappy::SwappyCommonSettings::getSDKVersion(JNIEnv * env)
```

AST · строки 979–1019

```
980 Объявляет — const jclass buildClass = env->FindClass("android/os/Build$VERSION");
981 Если (env->ExceptionCheck())
982   Вызывает env->ExceptionClear()
983   Вызывает SWAPPY_LOGE("Failed to get Build.VERSION class")
984   Возвращает SdkVersion{0, 0}
987 Объявляет — const jfieldID sdkInt = env->GetStaticFieldID(buildClass, "SDK_INT", "I");
988 Если (env->ExceptionCheck())
989   Вызывает env->ExceptionClear()
990   Вызывает SWAPPY_LOGE("Failed to get Build.VERSION.SDK_INT field")
991   Возвращает SdkVersion{0, 0}
994 Объявляет — const jint sdk = env->GetStaticIntField(buildClass, sdkInt);
995 Если (env->ExceptionCheck())
996   Вызывает env->ExceptionClear()
997   Вызывает SWAPPY_LOGE("Failed to get SDK version")
998   Возвращает SdkVersion{0, 0}
1001 Объявляет — jint sdkPreview = 0;
1002 Если (sdk >= 23)
1003   Объявляет — const jfieldID previewSdkInt = env->GetStaticFieldID(buildClass, "PREVIEW_SDK_INT", "I");
1005   Если (env->ExceptionCheck())
1006     Вызывает env->ExceptionClear()
1007     Вызывает SWAPPY_LOGE("Failed to get Build.VERSION.PREVIEW_SDK_INT field")
1010   Записывает в sdkPreview значение env->GetStaticIntField(buildClass, previewSdkInt)
1011   Если (env->ExceptionCheck())
1012     Вызывает env->ExceptionClear()
1013     Вызывает SWAPPY_LOGE("Failed to get preview SDK version")
1017 Вызывает SWAPPY_LOGI("SDK version = %d preview = %d", sdk, sdkPreview)
1018 Возвращает SdkVersion{sdk, sdkPreview}
```

<a id="sym-1819460"></a>

## swappy::SwappyCommon::setANativeWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1021 · function

```
void swappy::SwappyCommon::setANativeWindow(ANativeWindow * window)
```

AST · строки 1021–1037

```
1022 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
1023 Если (mWindow == window)
1024   Завершает вызов без значения
1027 Если (mWindow != nullptr)
1028   Вызывает ANativeWindow_release(mWindow)
1031 Записывает в mWindow значение window
1032 Если (mWindow != nullptr)
1033   Вызывает ANativeWindow_acquire(mWindow)
1034   Записывает в mWindowChanged значение true
1035   Записывает в mLatestFrameRateVote значение 0
```

<a id="sym-1819461"></a>

## swappy::__anonfcd6215b0d11::GetStaticStringField

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1041 · function

```
std::string swappy::__anonfcd6215b0d11::GetStaticStringField(JNIEnv * env,jclass clz,const char * name)
```

AST · строки 1041–1063

```
1043 Объявляет — const jfieldID fieldId = env->GetStaticFieldID(clz, name, "Ljava/lang/String;");
1045 Если (env->ExceptionCheck())
1046   Вызывает env->ExceptionClear()
1047   Вызывает SWAPPY_LOGE("Failed to get string field %s", name)
1048   Возвращает ""
1051 Объявляет — const jstring jstr = (jstring)env->GetStaticObjectField(clz, fieldId);
1052 Если (env->ExceptionCheck())
1053   Вызывает env->ExceptionClear()
1054   Вызывает SWAPPY_LOGE("Failed to get string %s", name)
1055   Возвращает ""
1057 Объявляет — auto cstr = env->GetStringUTFChars(jstr, nullptr);
1058 Объявляет — auto length = env->GetStringUTFLength(jstr);
1059 Объявляет — std::string retValue(cstr, length);
1060 Вызывает env->ReleaseStringUTFChars(jstr, cstr)
1061 Вызывает env->DeleteLocalRef(jstr)
1062 Возвращает retValue
```

<a id="sym-1819462"></a>

## swappy::__anonfcd6215b0d11::DeviceIdentifier::match

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1072 · function

```
bool swappy::__anonfcd6215b0d11::DeviceIdentifier::match(const std::string & manufacturer_in,const std::string & model_in,const std::string & display_in)
```

AST · строки 1072–1078

```
1074 Если (!matchStartOfString(manufacturer, manufacturer_in))
1074   Возвращает false
1075 Если (!matchStartOfString(model, model_in))
1075   Возвращает false
1076 Если (!matchStartOfString(display, display_in))
1076   Возвращает false
1077 Возвращает true
```

<a id="sym-1819463"></a>

## swappy::__anonfcd6215b0d11::DeviceIdentifier::matchStartOfString

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1079 · function

```
bool swappy::__anonfcd6215b0d11::DeviceIdentifier::matchStartOfString(const std::string & start,const std::string & sample)
```

AST · строки 1079–1082

```
1081 Возвращает start.empty() || start == sample.substr(0, start.length())
```

<a id="sym-1819464"></a>

## swappy::SwappyCommon::isDeviceUnsupported

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1087 · function

```
bool swappy::SwappyCommon::isDeviceUnsupported()
```

AST · строки 1087–1116

```
1088 Объявляет — JNIEnv* env;
1089 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
1092 Объявляет — static std::vector<DeviceIdentifier> unsupportedDevices = { {"OPPO", "A37", ""}};
1095 Объявляет — const jclass buildClass = env->FindClass("android/os/Build");
1096 Если (env->ExceptionCheck())
1097   Вызывает env->ExceptionClear()
1098   Вызывает SWAPPY_LOGE("Failed to get Build class")
1099   Возвращает false
1102 Объявляет — auto manufacturer = GetStaticStringField(env, buildClass, "MANUFACTURER");
1103 Если (manufacturer.empty())
1103   Возвращает false
1105 Объявляет — auto model = GetStaticStringField(env, buildClass, "MODEL");
1106 Если (model.empty())
1106   Возвращает false
1108 Объявляет — auto display = GetStaticStringField(env, buildClass, "DISPLAY");
1109 Если (display.empty())
1109   Возвращает false
1111 Перебор — for (auto& device : unsupportedDevices)
1112   Если (device.match(manufacturer, model, display))
1112     Возвращает true
1115 Возвращает false
```

<a id="sym-1819465"></a>

## swappy::SwappyCommon::getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1118 · function

```
int swappy::SwappyCommon::getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

AST · строки 1118–1135

```
1120 Если (mDisplayManager)
1121   Записывает в mSupportedRefreshPeriods значение mDisplayManager->getSupportedRefreshPeriods()
1125 Если (!mSupportedRefreshPeriods)
1125   Возвращает 0
1126 Если (!out_refreshrates)
1126   Возвращает (*mSupportedRefreshPeriods).size()
1128 Объявляет — int counter = 0;
1129 Перебор — for (const auto& pair : *mSupportedRefreshPeriods)
1130   Записывает в out_refreshrates[counter] значение pair.first.count()
1131   Операция — ++counter
1134 Возвращает (*mSupportedRefreshPeriods).size()
```

<a id="sym-1819466"></a>

## swappy::SwappyCommon::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1137 · function

```
void swappy::SwappyCommon::resetFramePacing()
```

AST · строки 1137–1142

```
1138 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
1141 Записывает в mFramePacingResetRequested значение true
```

<a id="sym-1819467"></a>

## swappy::SwappyCommon::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1144 · function

```
void swappy::SwappyCommon::enableFramePacing(bool enable)
```

AST · строки 1144–1152

```
1145 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
1148 Если (mFramePacingEnabled != enable)
1149   Записывает в mFramePacingToggleRequested значение true
1150   Записывает в mFramePacingResetRequested значение true
```

<a id="sym-1819468"></a>

## swappy::SwappyCommon::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.cpp, строка 1154 · function

```
void swappy::SwappyCommon::enableBlockingWait(bool enable)
```

AST · строки 1154–1158

```
1155 Объявляет — std::lock_guard<std::mutex> lock(mMutex);
1157 Записывает в mBlockingWaitEnabled значение enable
```

<a id="sym-1819469"></a>

## swappy::SwappyCommonSettings::getFromApp

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 53 · prototype

```
bool swappy::SwappyCommonSettings::getFromApp(JNIEnv * env,jobject jactivity,SwappyCommonSettings * out)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819405)

<a id="sym-1819470"></a>

## swappy::SwappyCommonSettings::getSDKVersion

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 55 · prototype

```
SdkVersion swappy::SwappyCommonSettings::getSDKVersion(JNIEnv * env)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819459)

<a id="sym-1819471"></a>

## swappy::SwappyCommonSettings::queryDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 56 · prototype

```
bool swappy::SwappyCommonSettings::queryDisplayTimings(JNIEnv * env,jobject jactivity,SwappyCommonSettings * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1819472"></a>

## swappy::SwappyCommon::SwappyCommon

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 71 · prototype

```
swappy::SwappyCommon::SwappyCommon(JNIEnv * env,jobject jactivity)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819406)

<a id="sym-1819473"></a>

## swappy::SwappyCommon::~SwappyCommon

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 73 · prototype

```
swappy::SwappyCommon::~SwappyCommon()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819416)

<a id="sym-1819474"></a>

## swappy::SwappyCommon::getSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 75 · prototype

```
std::chrono::nanoseconds swappy::SwappyCommon::getSwapDuration()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819427)

<a id="sym-1819475"></a>

## swappy::SwappyCommon::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 77 · prototype

```
void swappy::SwappyCommon::onChoreographer(int64_t frameTimeNanos)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819419)

<a id="sym-1819476"></a>

## swappy::SwappyCommon::onPreSwap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 79 · prototype

```
void swappy::SwappyCommon::onPreSwap(const SwapHandlers & h)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819424)

<a id="sym-1819477"></a>

## swappy::SwappyCommon::needToSetPresentationTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 81 · function

```
bool swappy::SwappyCommon::needToSetPresentationTime()
```

AST · строки 81–81

```
81 Возвращает mPresentationTimeNeeded
```

<a id="sym-1819478"></a>

## swappy::SwappyCommon::onPostSwap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 83 · prototype

```
void swappy::SwappyCommon::onPostSwap(const SwapHandlers & h)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819425)

<a id="sym-1819479"></a>

## swappy::SwappyCommon::getCurrentPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 85 · function

```
PipelineMode swappy::SwappyCommon::getCurrentPipelineMode()
```

AST · строки 85–85

```
85 Возвращает mPipelineMode
```

<a id="sym-1819480"></a>

## swappy::SwappyCommon::addTracerCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 93 · prototype

```
void swappy::SwappyCommon::addTracerCallbacks(const SwappyTracer & tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819439)

<a id="sym-1819481"></a>

## swappy::SwappyCommon::removeTracerCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 95 · prototype

```
void swappy::SwappyCommon::removeTracerCallbacks(const SwappyTracer & tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819440)

<a id="sym-1819482"></a>

## swappy::SwappyCommon::setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 97 · prototype

```
void swappy::SwappyCommon::setAutoSwapInterval(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819448)

<a id="sym-1819483"></a>

## swappy::SwappyCommon::setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 98 · prototype

```
void swappy::SwappyCommon::setAutoPipelineMode(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819449)

<a id="sym-1819484"></a>

## swappy::SwappyCommon::setMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 100 · function

```
void swappy::SwappyCommon::setMaxAutoSwapDuration(std::chrono::nanoseconds swapDuration)
```

Выполняет присваивание mAutoSwapIntervalThreshold из swapDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–102

```
101 Записывает в mAutoSwapIntervalThreshold значение swapDuration
```

<a id="sym-1819485"></a>

## swappy::SwappyCommon::getPresentationTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 104 · function

```
std::chrono::steady_clock::time_point swappy::SwappyCommon::getPresentationTime()
```

AST · строки 104–106

```
105 Возвращает mPresentationTime
```

<a id="sym-1819486"></a>

## swappy::SwappyCommon::getRefreshPeriod

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 107 · function

```
std::chrono::nanoseconds swappy::SwappyCommon::getRefreshPeriod() const
```

AST · строки 107–109

```
108 Возвращает mCommonSettings.refreshPeriod
```

<a id="sym-1819487"></a>

## swappy::SwappyCommon::isValid

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 111 · function

```
bool swappy::SwappyCommon::isValid()
```

AST · строки 111–111

```
111 Возвращает mValid
```

<a id="sym-1819488"></a>

## swappy::SwappyCommon::getFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 113 · function

```
std::chrono::nanoseconds swappy::SwappyCommon::getFenceTimeout() const
```

AST · строки 113–113

```
113 Возвращает mFenceTimeout
```

<a id="sym-1819489"></a>

## swappy::SwappyCommon::setFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 114 · function

```
void swappy::SwappyCommon::setFenceTimeout(std::chrono::nanoseconds t)
```

Выполняет присваивание mFenceTimeout из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в mFenceTimeout значение t
```

<a id="sym-1819490"></a>

## swappy::SwappyCommon::isDeviceUnsupported

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 116 · prototype

```
bool swappy::SwappyCommon::isDeviceUnsupported()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819464)

<a id="sym-1819491"></a>

## swappy::SwappyCommon::setANativeWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 118 · prototype

```
void swappy::SwappyCommon::setANativeWindow(ANativeWindow * window)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819460)

<a id="sym-1819492"></a>

## swappy::SwappyCommon::setBufferStuffingFixWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 120 · function

```
void swappy::SwappyCommon::setBufferStuffingFixWait(int32_t nFrames)
```

AST · строки 120–122

```
121 Записывает в mBufferStuffingFixWait значение std::max(0, nFrames)
```

<a id="sym-1819493"></a>

## swappy::SwappyCommon::getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 124 · prototype

```
int swappy::SwappyCommon::getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819465)

<a id="sym-1819494"></a>

## swappy::SwappyCommon::setLastLatencyRecordedCallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 127 · function

```
void swappy::SwappyCommon::setLastLatencyRecordedCallback(std::function<int32_t ()> callback)
```

Выполняет присваивание mLastLatencyRecorded из callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–129

```
128 Записывает в mLastLatencyRecorded значение callback
```

<a id="sym-1819495"></a>

## swappy::SwappyCommon::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 131 · prototype

```
void swappy::SwappyCommon::resetFramePacing()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819466)

<a id="sym-1819496"></a>

## swappy::SwappyCommon::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 133 · prototype

```
void swappy::SwappyCommon::enableFramePacing(bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819467)

<a id="sym-1819497"></a>

## swappy::SwappyCommon::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 134 · prototype

```
void swappy::SwappyCommon::enableBlockingWait(bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819468)

<a id="sym-1819498"></a>

## swappy::SwappyCommon::SwappyCommon

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 138 · prototype

```
swappy::SwappyCommon::SwappyCommon(const SwappyCommonSettings & settings)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819411)

Комментарий исходника

```
Used for testing
```

<a id="sym-1819499"></a>

## swappy::SwappyCommon::FrameDuration::FrameDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 143 · prototype

```
swappy::SwappyCommon::FrameDuration::FrameDuration()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1819500"></a>

## swappy::SwappyCommon::FrameDuration::FrameDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 145 · function

```
swappy::SwappyCommon::FrameDuration::FrameDuration(std::chrono::nanoseconds cpuTime,std::chrono::nanoseconds gpuTime,bool frameMissedDeadline)
```

AST · строки 145–153

```
148 Инициализирует — : mCpuTime(cpuTime), mGpuTime(gpuTime), mFrameMissedDeadline(frameMissedDeadline)
151 Записывает в mCpuTime значение std::min(mCpuTime, MAX_DURATION)
152 Записывает в mGpuTime значение std::min(mGpuTime, MAX_DURATION)
```

<a id="sym-1819501"></a>

## swappy::SwappyCommon::FrameDuration::getCpuTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 155 · function

```
std::chrono::nanoseconds swappy::SwappyCommon::FrameDuration::getCpuTime() const
```

AST · строки 155–155

```
155 Возвращает mCpuTime
```

<a id="sym-1819502"></a>

## swappy::SwappyCommon::FrameDuration::getGpuTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 156 · function

```
std::chrono::nanoseconds swappy::SwappyCommon::FrameDuration::getGpuTime() const
```

AST · строки 156–156

```
156 Возвращает mGpuTime
```

<a id="sym-1819503"></a>

## swappy::SwappyCommon::FrameDuration::frameMiss

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 158 · function

```
bool swappy::SwappyCommon::FrameDuration::frameMiss() const
```

AST · строки 158–158

```
158 Возвращает mFrameMissedDeadline
```

<a id="sym-1819504"></a>

## swappy::SwappyCommon::FrameDuration::getTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 160 · function

```
std::chrono::nanoseconds swappy::SwappyCommon::FrameDuration::getTime(PipelineMode pipeline) const
```

AST · строки 160–170

```
161 Если (mCpuTime == 0ns && mGpuTime == 0ns)
162   Возвращает 0ns
165 Если (pipeline == PipelineMode::On)
166   Возвращает std::max(mCpuTime, mGpuTime) + FRAME_MARGIN
169 Возвращает mCpuTime + mGpuTime + FRAME_MARGIN
```

<a id="sym-1819505"></a>

## swappy::SwappyCommon::FrameDuration::operator +=

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 172 · function

```
FrameDuration & swappy::SwappyCommon::FrameDuration::operator +=(const FrameDuration & other)
```

Границы Ctags · строки 172–176

```
173 Обновляет mCpuTime операцией += с other.mCpuTime
174 Обновляет mGpuTime операцией += с other.mGpuTime
175 Возвращает *this
```

<a id="sym-1819506"></a>

## swappy::SwappyCommon::FrameDuration::operator -=

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 178 · function

```
FrameDuration & swappy::SwappyCommon::FrameDuration::operator -=(const FrameDuration & other)
```

Границы Ctags · строки 178–182

```
179 Обновляет mCpuTime операцией -= с other.mCpuTime
180 Обновляет mGpuTime операцией -= с other.mGpuTime
181 Возвращает *this
```

<a id="sym-1819507"></a>

## swappy::SwappyCommon::operator /

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 184 · function

```
FrameDuration swappy::SwappyCommon::operator /(FrameDuration lhs,int rhs)
```

AST · строки 184–188

```
185 Обновляет lhs.mCpuTime операцией /= с rhs
186 Обновляет lhs.mGpuTime операцией /= с rhs
187 Возвращает lhs
```

<a id="sym-1819508"></a>

## swappy::SwappyCommon::addFrameDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 199 · prototype

```
void swappy::SwappyCommon::addFrameDuration(FrameDuration duration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819433)

<a id="sym-1819509"></a>

## swappy::SwappyCommon::wakeClient

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 200 · prototype

```
std::chrono::nanoseconds swappy::SwappyCommon::wakeClient(std::optional<std::chrono::nanoseconds> sfToVsyncDelay)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819418)

<a id="sym-1819510"></a>

## swappy::SwappyCommon::swapFaster

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 203 · prototype

```
bool swappy::SwappyCommon::swapFaster(int newSwapInterval)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819435)

<a id="sym-1819511"></a>

## swappy::SwappyCommon::swapSlower

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 205 · prototype

```
bool swappy::SwappyCommon::swapSlower(const FrameDuration & averageFrameTime,const std::chrono::nanoseconds & upperBound,int newSwapInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1819512"></a>

## swappy::SwappyCommon::updateSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 208 · prototype

```
bool swappy::SwappyCommon::updateSwapInterval()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819436)

<a id="sym-1819513"></a>

## swappy::SwappyCommon::preSwapBuffersCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 209 · prototype

```
void swappy::SwappyCommon::preSwapBuffersCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819442)

<a id="sym-1819514"></a>

## swappy::SwappyCommon::postSwapBuffersCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 210 · prototype

```
void swappy::SwappyCommon::postSwapBuffersCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819443)

<a id="sym-1819515"></a>

## swappy::SwappyCommon::preWaitCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 211 · prototype

```
void swappy::SwappyCommon::preWaitCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819444)

<a id="sym-1819516"></a>

## swappy::SwappyCommon::postWaitCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 212 · prototype

```
void swappy::SwappyCommon::postWaitCallbacks(std::chrono::nanoseconds cpuTime,std::chrono::nanoseconds gpuTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 362](symbols-1820.md#sym-1819422)

<a id="sym-1819517"></a>

## swappy::SwappyCommon::startFrameCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 214 · prototype

```
void swappy::SwappyCommon::startFrameCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819446)

<a id="sym-1819518"></a>

## swappy::SwappyCommon::swapIntervalChangedCallbacks

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 215 · prototype

```
void swappy::SwappyCommon::swapIntervalChangedCallbacks()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819447)

<a id="sym-1819519"></a>

## swappy::SwappyCommon::onSettingsChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 216 · prototype

```
void swappy::SwappyCommon::onSettingsChanged()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819453)

<a id="sym-1819520"></a>

## swappy::SwappyCommon::updateMeasuredSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 217 · prototype

```
void swappy::SwappyCommon::updateMeasuredSwapDuration(std::chrono::nanoseconds duration)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 468](symbols-1820.md#sym-1819425)

<a id="sym-1819521"></a>

## swappy::SwappyCommon::startFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 218 · prototype

```
void swappy::SwappyCommon::startFrame()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819454)

<a id="sym-1819522"></a>

## swappy::SwappyCommon::waitUntil

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 219 · prototype

```
void swappy::SwappyCommon::waitUntil(int32_t target)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819455)

<a id="sym-1819523"></a>

## swappy::SwappyCommon::waitUntilTargetFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 220 · prototype

```
void swappy::SwappyCommon::waitUntilTargetFrame()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819457)

<a id="sym-1819524"></a>

## swappy::SwappyCommon::waitOneFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 221 · prototype

```
void swappy::SwappyCommon::waitOneFrame()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819458)

<a id="sym-1819525"></a>

## swappy::SwappyCommon::setPreferredDisplayModeId

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 222 · prototype

```
void swappy::SwappyCommon::setPreferredDisplayModeId(int index)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819450)

<a id="sym-1819526"></a>

## swappy::SwappyCommon::setPreferredRefreshPeriod

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 223 · prototype

```
void swappy::SwappyCommon::setPreferredRefreshPeriod(std::chrono::nanoseconds frameTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1820.md#sym-1819423) · [строка 696](symbols-1820.md#sym-1819436)

<a id="sym-1819527"></a>

## swappy::SwappyCommon::calculateSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 225 · prototype

```
int swappy::SwappyCommon::calculateSwapInterval(std::chrono::nanoseconds frameTime,std::chrono::nanoseconds refreshPeriod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1819528"></a>

## swappy::SwappyCommon::updateDisplayTimings

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 227 · prototype

```
void swappy::SwappyCommon::updateDisplayTimings()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819423)

<a id="sym-1819529"></a>

## swappy::SwappyCommon::waitForNextFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 231 · prototype

```
bool swappy::SwappyCommon::waitForNextFrame(const SwapHandlers & h)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819422)

Комментарий исходника

```
Waits for the next frame, considering both Choreographer and the prior
frame's completion
```

<a id="sym-1819530"></a>

## swappy::SwappyCommon::onRefreshRateChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 233 · prototype

```
void swappy::SwappyCommon::onRefreshRateChanged()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819417)

<a id="sym-1819531"></a>

## swappy::SwappyCommon::swapFasterCondition

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 235 · function

```
bool swappy::SwappyCommon::swapFasterCondition()
```

AST · строки 235–239

```
236 Возвращает mSwapDuration <= mCommonSettings.refreshPeriod * (mAutoSwapInterval - 1) + DURATION_ROUNDING_MARGIN
```

<a id="sym-1819532"></a>

## swappy::SwappyCommon::FrameDurations::add

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 267 · prototype

```
void swappy::SwappyCommon::FrameDurations::add(FrameDuration frameDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819428)

<a id="sym-1819533"></a>

## swappy::SwappyCommon::FrameDurations::hasEnoughSamples

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 268 · prototype

```
bool swappy::SwappyCommon::FrameDurations::hasEnoughSamples() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819429)

<a id="sym-1819534"></a>

## swappy::SwappyCommon::FrameDurations::getAverageFrameTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 269 · prototype

```
FrameDuration swappy::SwappyCommon::FrameDurations::getAverageFrameTime() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819430)

<a id="sym-1819535"></a>

## swappy::SwappyCommon::FrameDurations::getMissedFramePercent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 270 · prototype

```
int swappy::SwappyCommon::FrameDurations::getMissedFramePercent() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819431)

<a id="sym-1819536"></a>

## swappy::SwappyCommon::FrameDurations::clear

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 271 · prototype

```
void swappy::SwappyCommon::FrameDurations::clear()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819432)

<a id="sym-1819537"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 284 · prototype

```
FrameDurations mFrameDurations swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819538"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 286 · prototype

```
bool mAutoSwapIntervalEnabled swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819539"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 287 · prototype

```
bool mPipelineModeAutoMode swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819540"></a>

## swappy::SwappyCommon::TimingSettings::from

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 334 · function

```
TimingSettings swappy::SwappyCommon::TimingSettings::from(const Settings & settings)
```

AST · строки 334–341

```
335 Объявляет — TimingSettings timingSettings;
337 Записывает в timingSettings.refreshPeriod значение settings.getDisplayTimings().refreshPeriod
339 Записывает в timingSettings.swapDuration значение settings.getSwapDuration()
340 Возвращает timingSettings
```

<a id="sym-1819541"></a>

## swappy::SwappyCommon::TimingSettings::operator !=

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 343 · function

```
bool swappy::SwappyCommon::TimingSettings::operator !=(const TimingSettings & other) const
```

AST · строки 343–346

```
344 Возвращает (refreshPeriod != other.refreshPeriod) || (swapDuration != other.swapDuration)
```

<a id="sym-1819542"></a>

## swappy::SwappyCommon::TimingSettings::operator ==

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 348 · function

```
bool swappy::SwappyCommon::TimingSettings::operator ==(const TimingSettings & other) const
```

AST · строки 348–350

```
349 Возвращает !(*this != other)
```

<a id="sym-1819543"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 352 · prototype

```
TimingSettings mNextTimingSettings swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819544"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 353 · prototype

```
bool mTimingSettingsNeedUpdate swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819545"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 357 · prototype

```
ANativeWindow * mWindow swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819546"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 358 · prototype

```
bool mWindowChanged swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819547"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 359 · prototype

```
float mLatestFrameRateVote swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819548"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 377 · prototype

```
bool mFramePacingResetRequested swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819549"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 381 · prototype

```
bool mFramePacingToggleRequested swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819550"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 382 · prototype

```
bool mFramePacingEnabled swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819551"></a>

## swappy::SwappyCommon::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyCommon.h, строка 383 · prototype

```
bool mBlockingWaitEnabled swappy::SwappyCommon::GUARDED_BY(mMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819552"></a>

## swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nSetSupportedRefreshPeriods

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 36 · prototype

```
JNIEXPORT void JNICALL swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nSetSupportedRefreshPeriods(JNIEnv * env,jobject,jlong cookie,jlongArray refreshPeriods,jintArray modeIds)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819565)

<a id="sym-1819553"></a>

## swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nOnRefreshPeriodChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 41 · prototype

```
JNIEXPORT void JNICALL swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nOnRefreshPeriodChanged(JNIEnv * env,jobject,jlong cookie,jlong refreshPeriod,jlong appOffset,jlong sfOffset)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819566)

<a id="sym-1819554"></a>

## swappy::SwappyDisplayManager::usesMinSdkOrLater

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 57 · function

```
bool swappy::SwappyDisplayManager::usesMinSdkOrLater(SdkVersion sdkVersion)
```

Результат определяет оператор >= для левого операнда sdkVersion.sdkInt и правого операнда MIN_SDK_VERSION.

AST · строки 57–59

```
58 Возвращает sdkVersion.sdkInt >= MIN_SDK_VERSION
```

<a id="sym-1819555"></a>

## swappy::SwappyDisplayManager::useSwappyDisplayManager

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 61 · function

```
bool swappy::SwappyDisplayManager::useSwappyDisplayManager(SdkVersion sdkVersion)
```

AST · строки 61–74

```
64 Если (!usesMinSdkOrLater(sdkVersion))
65   Возвращает false
72 Возвращает true
```

<a id="sym-1819556"></a>

## swappy::SwappyDisplayManager::SwappyDisplayManager

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 76 · function

```
swappy::SwappyDisplayManager::SwappyDisplayManager(JavaVM * vm,jobject mainActivity)
```

AST · строки 76–103

```
77 Инициализирует — : mJVM(vm)
78 Если (!vm || !mainActivity)
79   Завершает вызов без значения
82 Объявляет — JNIEnv *env;
83 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
85 Объявляет — jclass swappyDisplayManagerClass = gamesdk::loadClass( env, mainActivity, SwappyDisplayManager::SDM_CLASS, (JNINativeMethod *)SwappyDisplayManager::SDMNativeMethods, SwappyDisplayManager::SDMNativeMethodsSize);
90 Если (!swappyDisplayManagerClass)
90   Завершает вызов без значения
92 Объявляет — jmethodID constructor = env->GetMethodID( swappyDisplayManagerClass, "<init>", "(JLandroid/app/Activity;)V");
94 Записывает в mSetPreferredDisplayModeId значение env->GetMethodID( swappyDisplayManagerClass, "setPreferredDisplayModeId", "(I)V")
96 Записывает в mTerminate значение env->GetMethodID(swappyDisplayManagerClass, "terminate", "()V")
98 Объявляет — jobject swappyDisplayManager = env->NewObject( swappyDisplayManagerClass, constructor, (jlong)this, mainActivity);
100 Записывает в mJthis значение env->NewGlobalRef(swappyDisplayManager)
102 Записывает в mInitialized значение true
```

<a id="sym-1819557"></a>

## swappy::SwappyDisplayManager::~SwappyDisplayManager

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 105 · function

```
swappy::SwappyDisplayManager::~SwappyDisplayManager()
```

AST · строки 105–111

```
106 Объявляет — JNIEnv *env;
107 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
109 Вызывает env->CallVoidMethod(mJthis, mTerminate)
110 Вызывает env->DeleteGlobalRef(mJthis)
```

<a id="sym-1819558"></a>

## swappy::SwappyDisplayManager::getSupportedRefreshPeriods

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 114 · function

```
std::shared_ptr<SwappyDisplayManager::RefreshPeriodMap> swappy::SwappyDisplayManager::getSupportedRefreshPeriods()
```

AST · строки 114–120

```
115 Объявляет — std::unique_lock<std::mutex> lock(mMutex);
117 Вызывает mCondition.wait( lock, [&]() { return mSupportedRefreshPeriods.get() != nullptr; })
119 Возвращает mSupportedRefreshPeriods
```

<a id="sym-1819559"></a>

## swappy::SwappyDisplayManager::getSupportedRefreshPeriods::__anon093f84c30102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 118 · function

```
swappy::SwappyDisplayManager::getSupportedRefreshPeriods::__anon093f84c30102()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [&]
118 Возвращает mSupportedRefreshPeriods.get() != nullptr
```

<a id="sym-1819560"></a>

## swappy::SwappyDisplayManager::setPreferredDisplayModeId

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 122 · function

```
void swappy::SwappyDisplayManager::setPreferredDisplayModeId(int index)
```

AST · строки 122–127

```
123 Объявляет — JNIEnv *env;
124 Вызывает mJVM->AttachCurrentThread(&env, nullptr)
126 Вызывает env->CallVoidMethod(mJthis, mSetPreferredDisplayModeId, index)
```

<a id="sym-1819561"></a>

## swappy::SwappyDisplayManagerJNI::onSetSupportedRefreshPeriods

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 132 · prototype

```
void swappy::SwappyDisplayManagerJNI::onSetSupportedRefreshPeriods(jlong,std::shared_ptr<SwappyDisplayManager::RefreshPeriodMap>)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819563)

<a id="sym-1819562"></a>

## swappy::SwappyDisplayManagerJNI::onRefreshPeriodChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 134 · prototype

```
void swappy::SwappyDisplayManagerJNI::onRefreshPeriodChanged(jlong,long,long,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1819563"></a>

## swappy::SwappyDisplayManagerJNI::onSetSupportedRefreshPeriods

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 137 · function

```
void swappy::SwappyDisplayManagerJNI::onSetSupportedRefreshPeriods(jlong cookie,std::shared_ptr<SwappyDisplayManager::RefreshPeriodMap> refreshPeriods)
```

AST · строки 137–145

```
140 Объявляет — auto *sDM = reinterpret_cast<SwappyDisplayManager *>(cookie);
142 Объявляет — std::lock_guard<std::mutex> lock(sDM->mMutex);
143 Записывает в sDM->mSupportedRefreshPeriods значение std::move(refreshPeriods)
144 Вызывает sDM->mCondition.notify_one()
```

<a id="sym-1819564"></a>

## swappy::SwappyDisplayManagerJNI::onRefreshPeriodChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 147 · function

```
void swappy::SwappyDisplayManagerJNI::onRefreshPeriodChanged(jlong,long refreshPeriod,long appOffset,long sfOffset)
```

AST · строки 147–159

```
151 Вызывает SWAPPY_LOGV("onRefreshPeriodChanged: refresh rate: %.0fHz", 1e9f / refreshPeriod)
153 Объявляет — using std::chrono::nanoseconds;
154 Объявляет — Settings::DisplayTimings displayTimings;
155 Записывает в displayTimings.refreshPeriod значение nanoseconds(refreshPeriod)
156 Записывает в displayTimings.appOffset значение nanoseconds(appOffset)
157 Записывает в displayTimings.sfOffset значение nanoseconds(sfOffset)
158 Вызывает Settings::getInstance()->setDisplayTimings(displayTimings)
```

<a id="sym-1819565"></a>

## swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nSetSupportedRefreshPeriods

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 164 · function

```
JNIEXPORT void JNICALL swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nSetSupportedRefreshPeriods(JNIEnv * env,jobject,jlong cookie,jlongArray refreshPeriods,jintArray modeIds)
```

AST · строки 164–182

```
167 Объявляет — int length = env->GetArrayLength(refreshPeriods);
168 Объявляет — auto refreshPeriodsMap = std::make_shared<SwappyDisplayManager::RefreshPeriodMap>();
171 Объявляет — jlong *refreshPeriodsArr = env->GetLongArrayElements(refreshPeriods, 0);
172 Объявляет — jint *modeIdsArr = env->GetIntArrayElements(modeIds, 0);
173 Цикл — for (int i = 0; i < length; i++)
174   Записывает в (*refreshPeriodsMap)[std::chrono::nanoseconds(refreshPeriodsArr[i])] значение modeIdsArr[i]
177 Вызывает env->ReleaseLongArrayElements(refreshPeriods, refreshPeriodsArr, 0)
178 Вызывает env->ReleaseIntArrayElements(modeIds, modeIdsArr, 0)
180 Вызывает SwappyDisplayManagerJNI::onSetSupportedRefreshPeriods(cookie, refreshPeriodsMap)
```

<a id="sym-1819566"></a>

## swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nOnRefreshPeriodChanged

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.cpp, строка 185 · function

```
JNIEXPORT void JNICALL swappy::Java_com_google_androidgamesdk_SwappyDisplayManager_nOnRefreshPeriodChanged(JNIEnv * env,jobject,jlong cookie,jlong refreshPeriod,jlong appOffset,jlong sfOffset)
```

Передаёт управление SwappyDisplayManagerJNI::onRefreshPeriodChanged с аргументами cookie, refreshPeriod, appOffset, sfOffset. Сам вызов записан как отдельная инструкция.

AST · строки 185–190

```
188 Вызывает SwappyDisplayManagerJNI::onRefreshPeriodChanged(cookie, refreshPeriod, appOffset, sfOffset)
```

<a id="sym-1819567"></a>

## swappy::SwappyDisplayManager::useSwappyDisplayManager

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 41 · prototype

```
bool swappy::SwappyDisplayManager::useSwappyDisplayManager(SdkVersion sdkVersion)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819555)

<a id="sym-1819568"></a>

## swappy::SwappyDisplayManager::usesMinSdkOrLater

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 42 · prototype

```
bool swappy::SwappyDisplayManager::usesMinSdkOrLater(SdkVersion sdkVersion)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819554)

<a id="sym-1819569"></a>

## swappy::SwappyDisplayManager::SwappyDisplayManager

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 44 · prototype

```
swappy::SwappyDisplayManager::SwappyDisplayManager(JavaVM *,jobject mainActivity)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819556)

<a id="sym-1819570"></a>

## swappy::SwappyDisplayManager::~SwappyDisplayManager

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 45 · prototype

```
swappy::SwappyDisplayManager::~SwappyDisplayManager()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819557)

<a id="sym-1819571"></a>

## swappy::SwappyDisplayManager::isInitialized

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 47 · function

```
bool swappy::SwappyDisplayManager::isInitialized()
```

AST · строки 47–47

```
47 Возвращает mInitialized
```

<a id="sym-1819572"></a>

## swappy::SwappyDisplayManager::getSupportedRefreshPeriods

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 52 · prototype

```
std::shared_ptr<RefreshPeriodMap> swappy::SwappyDisplayManager::getSupportedRefreshPeriods()
```

Реализация для этой записи пока не установлена.

<a id="sym-1819573"></a>

## swappy::SwappyDisplayManager::setPreferredDisplayModeId

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyDisplayManager.h, строка 54 · prototype

```
void swappy::SwappyDisplayManager::setPreferredDisplayModeId(int index)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819560)

<a id="sym-1819574"></a>

## swappy::to_string

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/SwappyLog.h, строка 67 · prototype

```
std::string swappy::to_string(int value)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819342)

<a id="sym-1819575"></a>

## swappy::getNumCpus

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 31 · function

```
int32_t swappy::getNumCpus()
```

AST · строки 31–47

```
32 Объявляет — static int32_t sNumCpus = []() { pid_t pid = gettid(); cpu_set_t cpuSet; CPU_ZERO(&cpuSet); sched_getaffinity(pid, sizeof(cpuSet), &cpuSet); int32_t numCpus = 0; while (CPU_ISSET(numCpus, &cpuSet)) { ++numCpus; } return numCpus; }();
46 Возвращает sNumCpus
```

<a id="sym-1819576"></a>

## swappy::getNumCpus::__anon5e1b2f060102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 32 · function

```
swappy::getNumCpus::__anon5e1b2f060102()
```

Лямбда AST · строки 32–44

```
32 Захват лямбды — []
33 Объявляет — pid_t pid = gettid();
34 Объявляет — cpu_set_t cpuSet;
35 Вызывает CPU_ZERO(&cpuSet)
36 Вызывает sched_getaffinity(pid, sizeof(cpuSet), &cpuSet)
38 Объявляет — int32_t numCpus = 0;
39 Цикл с условием — while (CPU_ISSET(numCpus, &cpuSet))
40   Операция — ++numCpus
43 Возвращает numCpus
```

<a id="sym-1819577"></a>

## swappy::setAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 49 · function

```
void swappy::setAffinity(int32_t cpu)
```

AST · строки 49–54

```
50 Объявляет — cpu_set_t cpuSet;
51 Вызывает CPU_ZERO(&cpuSet)
52 Вызывает CPU_SET(cpu, &cpuSet)
53 Вызывает sched_setaffinity(gettid(), sizeof(cpuSet), &cpuSet)
```

<a id="sym-1819578"></a>

## swappy::setAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 56 · function

```
void swappy::setAffinity(Affinity affinity)
```

AST · строки 56–76

```
57 Объявляет — const int32_t numCpus = getNumCpus();
59 Объявляет — cpu_set_t cpuSet;
60 Вызывает CPU_ZERO(&cpuSet)
61 Цикл — for (int32_t cpu = 0; cpu < numCpus; ++cpu)
62   Выбор ветви — switch (affinity)
63     Ветка Affinity::None
64       Вызывает CPU_SET(cpu, &cpuSet)
65       Выходит из ближайшего цикла или switch — break;
66     Ветка Affinity::Even
67       Если (cpu % 2 == 0)
67         Вызывает CPU_SET(cpu, &cpuSet)
68       Выходит из ближайшего цикла или switch — break;
69     Ветка Affinity::Odd
70       Если (cpu % 2 == 1)
70         Вызывает CPU_SET(cpu, &cpuSet)
71       Выходит из ближайшего цикла или switch — break;
75 Вызывает sched_setaffinity(gettid(), sizeof(cpuSet), &cpuSet)
```

<a id="sym-1819579"></a>

## swappy::ThreadImpl::~ThreadImpl

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 81 · function

```
swappy::ThreadImpl::~ThreadImpl()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1819580"></a>

## swappy::ThreadImpl::joinable

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 82 · prototype

```
bool swappy::ThreadImpl::joinable()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819581"></a>

## swappy::ThreadImpl::join

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 83 · prototype

```
void swappy::ThreadImpl::join()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819582"></a>

## swappy::ExtThreadImpl::ExtThreadImpl

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 91 · function

```
swappy::ExtThreadImpl::ExtThreadImpl(std::function<void ()> && fn)
```

AST · строки 91–95

```
91 Инициализирует — : fn_(std::move(fn))
92 Если (s_ext_thread_manager->start(&id_, startThread, this) != 0)
93   Вызывает SWAPPY_LOGE("Couldn't create thread")
```

<a id="sym-1819583"></a>

## swappy::ExtThreadImpl::join

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 96 · function

```
void swappy::ExtThreadImpl::join()
```

Передаёт управление s_ext_thread_manager->join с аргументами id_. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает s_ext_thread_manager->join(id_)
```

<a id="sym-1819584"></a>

## swappy::ExtThreadImpl::joinable

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 97 · function

```
bool swappy::ExtThreadImpl::joinable()
```

Возвращает результат s_ext_thread_manager->joinable с аргументами id_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает s_ext_thread_manager->joinable(id_)
```

<a id="sym-1819585"></a>

## swappy::ExtThreadImpl::startThread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 98 · function

```
void * swappy::ExtThreadImpl::startThread(void * x)
```

AST · строки 98–102

```
99 Объявляет — ExtThreadImpl* impl = (ExtThreadImpl*)x;
100 Вызывает impl->fn_()
101 Возвращает nullptr
```

<a id="sym-1819586"></a>

## swappy::StlThreadImpl::StlThreadImpl

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 109 · function

```
swappy::StlThreadImpl::StlThreadImpl(std::function<void ()> && fn)
```

AST · строки 109–109

```
109 Инициализирует — : thread_(std::move(fn))
109 Пустое тело функции.
```

<a id="sym-1819587"></a>

## swappy::StlThreadImpl::join

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 110 · function

```
void swappy::StlThreadImpl::join()
```

Передаёт управление thread_.join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает thread_.join()
```

<a id="sym-1819588"></a>

## swappy::StlThreadImpl::joinable

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 111 · function

```
bool swappy::StlThreadImpl::joinable()
```

Возвращает результат thread_.joinable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает thread_.joinable()
```

<a id="sym-1819589"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 114 · function

```
swappy::Thread::Thread()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1819590"></a>

## swappy::Thread::~Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 116 · function

```
swappy::Thread::~Thread()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1819591"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 118 · function

```
swappy::Thread::Thread(std::function<void ()> && fn)
```

AST · строки 118–124

```
119 Если (s_ext_thread_manager != nullptr)
120   Записывает в impl_ значение std::make_unique<ExtThreadImpl>(std::move(fn))
121 Иначе
122   Записывает в impl_ значение std::make_unique<StlThreadImpl>(std::move(fn))
```

<a id="sym-1819592"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 126 · function

```
swappy::Thread::Thread(Thread && rhs)
```

AST · строки 126–126

```
126 Инициализирует — : impl_(std::move(rhs.impl_))
126 Пустое тело функции.
```

<a id="sym-1819593"></a>

## swappy::Thread::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 128 · function

```
Thread & swappy::Thread::operator =(Thread && rhs)
```

Границы Ctags · строки 128–133

```
129 Если (&rhs != this)
130   Записывает в impl_ значение std::move(rhs.impl_)
132 Возвращает *this
```

<a id="sym-1819594"></a>

## swappy::Thread::join

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 135 · function

```
void swappy::Thread::join()
```

AST · строки 135–139

```
136 Если (impl_.get())
137   Вызывает impl_->join()
```

<a id="sym-1819595"></a>

## swappy::Thread::joinable

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 141 · function

```
bool swappy::Thread::joinable()
```

AST · строки 141–143

```
142 Возвращает (impl_.get() != nullptr && impl_->joinable())
```

<a id="sym-1819596"></a>

## Swappy_setThreadFunctions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.cpp, строка 147 · function

```
void Swappy_setThreadFunctions(const SwappyThreadFunctions * mgr)
```

Выполняет присваивание swappy::s_ext_thread_manager из mgr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–149

```
148 Записывает в swappy::s_ext_thread_manager значение mgr
```

<a id="sym-1819597"></a>

## swappy::getNumCpus

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 53 · prototype

```
int32_t swappy::getNumCpus()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819575)

<a id="sym-1819598"></a>

## swappy::setAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 54 · prototype

```
void swappy::setAffinity(int32_t cpu)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819577)

<a id="sym-1819599"></a>

## swappy::setAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 55 · prototype

```
void swappy::setAffinity(Affinity affinity)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819578)

<a id="sym-1819600"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 63 · prototype

```
swappy::Thread::Thread()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819589)

<a id="sym-1819601"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 64 · prototype

```
swappy::Thread::Thread(std::function<void ()> && fn)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819591)

<a id="sym-1819602"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 65 · prototype

```
swappy::Thread::Thread(Thread && rhs)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819592)

<a id="sym-1819603"></a>

## swappy::Thread::Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 66 · prototype

```
swappy::Thread::Thread(const Thread &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1819604"></a>

## swappy::Thread::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 67 · prototype

```
Thread & swappy::Thread::operator =(Thread && rhs)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819593)

<a id="sym-1819605"></a>

## swappy::Thread::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 68 · prototype

```
Thread & swappy::Thread::operator =(const Thread & rhs)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1819606"></a>

## swappy::Thread::~Thread

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 69 · prototype

```
swappy::Thread::~Thread()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819590)

<a id="sym-1819607"></a>

## swappy::Thread::join

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 70 · prototype

```
void swappy::Thread::join()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819594)

<a id="sym-1819608"></a>

## swappy::Thread::joinable

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/Thread.h, строка 71 · prototype

```
bool swappy::Thread::joinable()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819595)

<a id="sym-1819609"></a>

## SWAPPY_VERSION_SYMBOL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/swappy_c.cpp, строка 23 · function

```
void SWAPPY_VERSION_SYMBOL()
```

AST · строки 23–26

```
23 Пустое тело функции.
```

<a id="sym-1819610"></a>

## Swappy_version

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/swappy_c.cpp, строка 28 · function

```
uint32_t Swappy_version()
```

AST · строки 28–28

```
28 Возвращает SWAPPY_PACKED_VERSION
```

<a id="sym-1819611"></a>

## Swappy_versionString

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/common/swappy_c.cpp, строка 30 · function

```
const char * Swappy_versionString()
```

AST · строки 30–35

```
31 Объявляет — static const char version[] = AGDK_STRING_VERSION(SWAPPY_MAJOR_VERSION, SWAPPY_MINOR_VERSION, SWAPPY_BUGFIX_VERSION, AGDK_GIT_COMMIT);
34 Возвращает version
```

<a id="sym-1819612"></a>

## swappy::EGL::create

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 32 · function

```
std::unique_ptr<EGL> swappy::EGL::create(std::chrono::nanoseconds fenceTimeout)
```

AST · строки 32–137

```
33 Объявляет — auto eglLib = dlopen("libEGL.so", RTLD_LAZY | RTLD_LOCAL);
34 Если (eglLib == nullptr)
35   Вызывает SWAPPY_LOGE("Can't load libEGL")
36   Возвращает nullptr
38 Объявляет — auto eglGetProcAddress = reinterpret_cast<eglGetProcAddress_type>( dlsym(eglLib, "eglGetProcAddress"));
40 Если (eglGetProcAddress == nullptr)
41   Вызывает SWAPPY_LOGE("Failed to load eglGetProcAddress")
42   Возвращает nullptr
45 Объявляет — auto eglSwapBuffers = reinterpret_cast<eglSwapBuffers_type>(dlsym(eglLib, "eglSwapBuffers"));
47 Если (eglSwapBuffers == nullptr)
48   Вызывает SWAPPY_LOGE("Failed to load eglSwapBuffers")
49   Возвращает nullptr
52 Объявляет — auto eglPresentationTimeANDROID = reinterpret_cast<eglPresentationTimeANDROID_type>( eglGetProcAddress("eglPresentationTimeANDROID"));
55 Если (eglPresentationTimeANDROID == nullptr)
56   Вызывает SWAPPY_LOGE("Failed to load eglPresentationTimeANDROID")
57   Возвращает nullptr
60 Объявляет — auto eglCreateSyncKHR = reinterpret_cast<eglCreateSyncKHR_type>( eglGetProcAddress("eglCreateSyncKHR"));
62 Если (eglCreateSyncKHR == nullptr)
63   Вызывает SWAPPY_LOGE("Failed to load eglCreateSyncKHR")
64   Возвращает nullptr
67 Объявляет — auto eglDestroySyncKHR = reinterpret_cast<eglDestroySyncKHR_type>( eglGetProcAddress("eglDestroySyncKHR"));
69 Если (eglDestroySyncKHR == nullptr)
70   Вызывает SWAPPY_LOGE("Failed to load eglDestroySyncKHR")
71   Возвращает nullptr
74 Объявляет — auto eglGetSyncAttribKHR = reinterpret_cast<eglGetSyncAttribKHR_type>( eglGetProcAddress("eglGetSyncAttribKHR"));
76 Если (eglGetSyncAttribKHR == nullptr)
77   Вызывает SWAPPY_LOGE("Failed to load eglGetSyncAttribKHR")
78   Возвращает nullptr
81 Объявляет — auto eglClientWaitSyncKHR = reinterpret_cast<eglClientWaitSyncKHR_type>( eglGetProcAddress("eglClientWaitSyncKHR"));
83 Если (eglClientWaitSyncKHR == nullptr)
84   Вызывает SWAPPY_LOGE("Failed to load eglClientWaitSyncKHR")
85   Возвращает nullptr
88 Объявляет — auto eglGetError = reinterpret_cast<eglGetError_type>(eglGetProcAddress("eglGetError"));
90 Если (eglGetError == nullptr)
91   Вызывает SWAPPY_LOGE("Failed to load eglGetError")
92   Возвращает nullptr
95 Объявляет — auto eglSurfaceAttrib = reinterpret_cast<eglSurfaceAttrib_type>( eglGetProcAddress("eglSurfaceAttrib"));
97 Если (eglSurfaceAttrib == nullptr)
98   Вызывает SWAPPY_LOGE("Failed to load eglSurfaceAttrib")
99   Возвращает nullptr
103 Объявляет — auto eglGetNextFrameIdANDROID = reinterpret_cast<eglGetNextFrameIdANDROID_type>( eglGetProcAddress("eglGetNextFrameIdANDROID"));
106 Если (eglGetNextFrameIdANDROID == nullptr)
107   Вызывает SWAPPY_LOGI("Failed to load eglGetNextFrameIdANDROID")
110 Объявляет — auto eglGetFrameTimestampsANDROID = reinterpret_cast<eglGetFrameTimestampsANDROID_type>( eglGetProcAddress("eglGetFrameTimestampsANDROID"));
113 Если (eglGetFrameTimestampsANDROID == nullptr)
114   Вызывает SWAPPY_LOGI("Failed to load eglGetFrameTimestampsANDROID")
117 Объявляет — auto egl = std::make_unique<EGL>(fenceTimeout, eglGetProcAddress, ConstructorTag{});
119 Записывает в egl->eglLib значение eglLib
120 Записывает в egl->eglSwapBuffers значение eglSwapBuffers
121 Записывает в egl->eglGetProcAddress значение eglGetProcAddress
122 Записывает в egl->eglPresentationTimeANDROID значение eglPresentationTimeANDROID
123 Записывает в egl->eglCreateSyncKHR значение eglCreateSyncKHR
124 Записывает в egl->eglClientWaitSyncKHR значение eglClientWaitSyncKHR
125 Записывает в egl->eglDestroySyncKHR значение eglDestroySyncKHR
126 Записывает в egl->eglGetSyncAttribKHR значение eglGetSyncAttribKHR
127 Записывает в egl->eglGetError значение eglGetError
128 Записывает в egl->eglSurfaceAttrib значение eglSurfaceAttrib
129 Записывает в egl->eglGetNextFrameIdANDROID значение eglGetNextFrameIdANDROID
130 Записывает в egl->eglGetFrameTimestampsANDROID значение eglGetFrameTimestampsANDROID
132 Объявляет — std::lock_guard<std::mutex> lock(egl->mWaiterThreadContext.lock);
133 Записывает в egl->mWaiterThreadContext.thread значение Thread([egl = egl.get()]() { egl->waitForFenceThreadMain(); })
136 Возвращает egl
```

<a id="sym-1819613"></a>

## swappy::EGL::create::__anon1e3930620102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 134 · function

```
swappy::EGL::create::__anon1e3930620102()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [egl = egl.get()]
134 Вызывает egl->waitForFenceThreadMain()
```

<a id="sym-1819614"></a>

## swappy::EGL::~EGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 139 · function

```
swappy::EGL::~EGL()
```

AST · строки 139–162

```
142 Объявляет — std::lock_guard<std::mutex> lock(mWaiterThreadContext.lock);
143 Записывает в mWaiterThreadContext.running значение false
144 Вызывает mWaiterThreadContext.condition.notify_one()
147 Вызывает mWaiterThreadContext.thread.join()
149 Цикл с условием — while (mWaitPendingSyncs.size() > 0)
150   Объявляет — auto sync = mWaitPendingSyncs.front();
151   Вызывает mWaitPendingSyncs.pop_front()
154   Объявляет — EGLBoolean result = eglDestroySyncKHR(sync.display, sync.fence);
155   Если (result == EGL_FALSE)
156     Вызывает SWAPPY_LOGE("Failed to destroy sync fence")
159 Если (eglLib)
160   Вызывает dlclose(eglLib)
```

<a id="sym-1819615"></a>

## swappy::EGL::setPresentationTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 164 · function

```
bool swappy::EGL::setPresentationTime(EGLDisplay display,EGLSurface surface,std::chrono::steady_clock::time_point time)
```

AST · строки 164–169

```
166 Вызывает eglPresentationTimeANDROID(display, surface, time.time_since_epoch().count())
168 Возвращает EGL_TRUE
```

<a id="sym-1819616"></a>

## swappy::EGL::statsSupported

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 171 · function

```
bool swappy::EGL::statsSupported()
```

AST · строки 171–174

```
172 Возвращает (eglGetNextFrameIdANDROID != nullptr && eglGetFrameTimestampsANDROID != nullptr)
```

<a id="sym-1819617"></a>

## swappy::EGL::getNextFrameId

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 176 · function

```
std::pair<bool,EGLuint64KHR> swappy::EGL::getNextFrameId(EGLDisplay dpy,EGLSurface surface) const
```

AST · строки 176–191

```
178 Если (eglGetNextFrameIdANDROID == nullptr)
179   Вызывает SWAPPY_LOGE("stats are not supported on this platform")
180   Возвращает {false, 0}
183 Объявляет — EGLuint64KHR frameId;
184 Объявляет — EGLBoolean result = eglGetNextFrameIdANDROID(dpy, surface, &frameId);
185 Если (result == EGL_FALSE)
186   Вызывает SWAPPY_LOGE("Failed to get next frame ID")
187   Возвращает {false, 0}
190 Возвращает {true, frameId}
```

<a id="sym-1819618"></a>

## swappy::EGL::getFrameTimestamps

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 193 · function

```
std::unique_ptr<EGL::FrameTimestamps> swappy::EGL::getFrameTimestamps(EGLDisplay dpy,EGLSurface surface,EGLuint64KHR frameId) const
```

AST с фрагментами · строки 193–239

```
195 Ветка препроцессора — #if (not defined ANDROID_NDK_VERSION) || ANDROID_NDK_VERSION >= 15
196   Если (eglGetFrameTimestampsANDROID == nullptr)
197     Вызывает SWAPPY_LOGE("stats are not supported on this platform")
198     Возвращает nullptr
200   Объявляет — const std::vector<EGLint> timestamps = { EGL_REQUESTED_PRESENT_TIME_ANDROID, EGL_RENDERING_COMPLETE_TIME_ANDROID, EGL_COMPOSITION_LATCH_TIME_ANDROID, EGL_DISPLAY_PRESENT_TIME_ANDROID, };
207   Объявляет — std::vector<EGLnsecsANDROID> values(timestamps.size());
209   Объявляет — EGLBoolean result = eglGetFrameTimestampsANDROID(dpy, surface, frameId, timestamps.size(), timestamps.data(), values.data());
212   Если (result == EGL_FALSE)
213     Объявляет — EGLint reason = eglGetError();
214     Если (reason == EGL_BAD_SURFACE)
215       Вызывает eglSurfaceAttrib(dpy, surface, EGL_TIMESTAMPS_ANDROID, EGL_TRUE)
216     Иначе
217       Вызывает SWAPPY_LOGE_ONCE("Failed to get timestamps for frame %llu", (unsigned long long)frameId)
220     Возвращает nullptr
224   Перебор — for (auto i : values)
225     Если (i == EGL_TIMESTAMP_PENDING_ANDROID)
225       Возвращает nullptr
228   Объявляет — std::unique_ptr<EGL::FrameTimestamps> frameTimestamps = std::make_unique<EGL::FrameTimestamps>();
230   Записывает в frameTimestamps->requested значение values[0]
231   Записывает в frameTimestamps->renderingCompleted значение values[1]
232   Записывает в frameTimestamps->compositionLatched значение values[2]
233   Записывает в frameTimestamps->presented значение values[3]
235   Возвращает frameTimestamps
236   Ветка препроцессора — #else
237     Возвращает nullptr
```

<a id="sym-1819619"></a>

## swappy::EGL::insertSyncFence

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 241 · function

```
void swappy::EGL::insertSyncFence(EGLDisplay display)
```

AST · строки 241–255

```
242 Объявляет — EGLSyncKHR sync_fence = eglCreateSyncKHR(display, EGL_SYNC_FENCE_KHR, nullptr);
245 Если (sync_fence != EGL_NO_SYNC_KHR)
246   Объявляет — EGLSync sync = {display, sync_fence};
248   Объявляет — std::lock_guard<std::mutex> lock(mWaiterThreadContext.lock);
249   Вызывает mWaitPendingSyncs.push_back(sync)
250   Записывает в mWaiterThreadContext.hasPendingWork значение true
251   Вызывает mWaiterThreadContext.condition.notify_all()
252 Иначе
253   Вызывает SWAPPY_LOGE("Failed to create sync fence")
```

<a id="sym-1819620"></a>

## swappy::EGL::lastFrameIsComplete

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 257 · function

```
bool swappy::EGL::lastFrameIsComplete(EGLDisplay display,bool pipelineMode)
```

AST · строки 257–266

```
258 Объявляет — std::lock_guard<std::mutex> lock(mWaiterThreadContext.lock);
259 Если (pipelineMode)
261   Возвращает mWaitPendingSyncs.size() < 2
265 Возвращает mWaitPendingSyncs.empty()
```

<a id="sym-1819621"></a>

## swappy::EGL::waitForFenceThreadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.cpp, строка 268 · function

```
void swappy::EGL::waitForFenceThreadMain()
```

AST с фрагментами · строки 268–332

```
269 Цикл с условием — while (true)
270   Объявляет — bool waitingSyncsEmpty;
272   Объявляет — std::lock_guard<std::mutex> lock(mWaiterThreadContext.lock);
274   Вызывает mWaiterThreadContext.condition.wait( mWaiterThreadContext.lock, [&]() REQUIRES(mWaiterThreadContext.lock) { return mWaiterThreadContext.hasPendingWork || !mWaiterThreadContext.running; })
281   Записывает в mWaiterThreadContext.hasPendingWork значение false
283   Если (!mWaiterThreadContext.running)
284     Выходит из ближайшего цикла или switch — break;
287   Записывает в waitingSyncsEmpty значение mWaitPendingSyncs.empty()
293   Цикл с условием — while (!waitingSyncsEmpty)
294     Объявляет — EGLSync sync;
297     Объявляет — std::lock_guard<std::mutex> lock(mWaiterThreadContext.lock);
298     Записывает в sync значение mWaitPendingSyncs.front()
301     Объявляет — gamesdk::ScopedTrace tracer("Swappy: GPU frame time");
302     Объявляет — const auto startTime = std::chrono::steady_clock::now();
304     Объявляет — EGLBoolean result = eglClientWaitSyncKHR(sync.display, sync.fence, 0, mFenceTimeout.count());
306     Выбор ветви — switch (result)
307       Ветка EGL_FALSE
308         Вызывает SWAPPY_LOGE("Failed to wait sync")
309         Выходит из ближайшего цикла или switch — break;
310       Ветка EGL_TIMEOUT_EXPIRED_KHR
311         Вызывает SWAPPY_LOGE("Timeout waiting for fence")
312         Выходит из ближайшего цикла или switch — break;
315     Записывает в mFencePendingTime значение std::chrono::steady_clock::now() - startTime
318     Объявляет — std::lock_guard<std::mutex> lock(mWaiterThreadContext.lock);
319     Вызывает mWaitPendingSyncs.pop_front()
324     Записывает в result значение eglDestroySyncKHR(sync.display, sync.fence)
325     Если (result == EGL_FALSE)
326       Вызывает SWAPPY_LOGE("Failed to destroy sync fence")
328     Записывает в waitingSyncsEmpty значение mWaitPendingSyncs.empty()
```

<a id="sym-1819622"></a>

## swappy::EGL::EGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 50 · function

```
swappy::EGL::EGL(std::chrono::nanoseconds fenceTimeout,eglGetProcAddress_type getProcAddress,ConstructorTag)
```

AST · строки 50–52

```
52 Инициализирует — : mFenceTimeout(fenceTimeout)
52 Пустое тело функции.
```

<a id="sym-1819623"></a>

## swappy::EGL::~EGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 53 · prototype

```
swappy::EGL::~EGL()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819614)

<a id="sym-1819624"></a>

## swappy::EGL::create

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 54 · prototype

```
std::unique_ptr<EGL> swappy::EGL::create(std::chrono::nanoseconds fenceTimeout)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819612)

<a id="sym-1819625"></a>

## swappy::EGL::insertSyncFence

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 56 · prototype

```
void swappy::EGL::insertSyncFence(EGLDisplay display)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819619)

<a id="sym-1819626"></a>

## swappy::EGL::lastFrameIsComplete

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 57 · prototype

```
bool swappy::EGL::lastFrameIsComplete(EGLDisplay display,bool pipelineMode)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819620)

<a id="sym-1819627"></a>

## swappy::EGL::setPresentationTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 58 · prototype

```
bool swappy::EGL::setPresentationTime(EGLDisplay display,EGLSurface surface,std::chrono::steady_clock::time_point time)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819615)

<a id="sym-1819628"></a>

## swappy::EGL::getFencePendingTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 60 · function

```
std::chrono::nanoseconds swappy::EGL::getFencePendingTime() const
```

Возвращает результат mFencePendingTime.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает mFencePendingTime.load()
```

<a id="sym-1819629"></a>

## swappy::EGL::statsSupported

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 65 · prototype

```
bool swappy::EGL::statsSupported()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819616)

Комментарий исходника

```
for stats
```

<a id="sym-1819630"></a>

## swappy::EGL::getNextFrameId

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 66 · prototype

```
std::pair<bool,EGLuint64KHR> swappy::EGL::getNextFrameId(EGLDisplay dpy,EGLSurface surface) const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819617)

<a id="sym-1819631"></a>

## swappy::EGL::getFrameTimestamps

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 68 · prototype

```
std::unique_ptr<FrameTimestamps> swappy::EGL::getFrameTimestamps(EGLDisplay dpy,EGLSurface surface,EGLuint64KHR frameId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1819632"></a>

## swappy::EGL::swapBuffers

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 70 · function

```
EGLBoolean swappy::EGL::swapBuffers(EGLDisplay dpy,EGLSurface surface)
```

Возвращает результат this->eglSwapBuffers с аргументами dpy, surface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает this->eglSwapBuffers(dpy, surface)
```

<a id="sym-1819633"></a>

## swappy::EGL::WaiterThreadContext::WaiterThreadContext

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 120 · function

```
swappy::EGL::WaiterThreadContext::WaiterThreadContext()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1819634"></a>

## swappy::EGL::WaiterThreadContext::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 124 · prototype

```
bool running swappy::EGL::WaiterThreadContext::GUARDED_BY(lock)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819635"></a>

## swappy::EGL::WaiterThreadContext::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 125 · prototype

```
bool hasPendingWork swappy::EGL::WaiterThreadContext::GUARDED_BY(lock)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819636"></a>

## swappy::EGL::waitForFenceThreadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/EGL.h, строка 129 · prototype

```
void swappy::EGL::waitForFenceThreadMain()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819621)

<a id="sym-1819637"></a>

## swappy::FrameStatisticsGL::FrameStatisticsGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 30 · function

```
swappy::FrameStatisticsGL::FrameStatisticsGL(const EGL & egl,const SwappyCommon & swappyCommon)
```

AST · строки 30–34

```
32 Инициализирует — : mEgl(egl), mSwappyCommon(swappyCommon)
33 Вызывает mPendingFrames.reserve(MAX_FRAME_LAG + 1)
```

<a id="sym-1819638"></a>

## swappy::FrameStatisticsGL::getThisFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 36 · function

```
FrameStatisticsGL::ThisFrame swappy::FrameStatisticsGL::getThisFrame(EGLDisplay dpy,EGLSurface surface)
```

AST · строки 36–70

```
38 Объявляет — const TimePoint frameStartTime = std::chrono::steady_clock::now();
41 Объявляет — std::pair<bool, EGLuint64KHR> nextFrameId = mEgl.getNextFrameId(dpy, surface);
43 Если (nextFrameId.first)
44   Вызывает mPendingFrames.push_back( {dpy, surface, nextFrameId.second, frameStartTime})
48 Если (mPendingFrames.empty())
49   Возвращает {}
52 Объявляет — EGLFrame frame = mPendingFrames.front();
54 Если (nextFrameId.first && nextFrameId.second - frame.id > MAX_FRAME_LAG)
55   Цикл с условием — while (mPendingFrames.size() > 1)
56     Вызывает mPendingFrames.erase(mPendingFrames.begin())
57   Вызывает mFrameStatsCommon.invalidateLastFrame()
58   Записывает в frame значение mPendingFrames.front()
60 Объявляет — std::unique_ptr<EGL::FrameTimestamps> frameStats = mEgl.getFrameTimestamps(frame.dpy, frame.surface, frame.id);
63 Если (!frameStats)
64   Возвращает {frame.startFrameTime}
67 Вызывает mPendingFrames.erase(mPendingFrames.begin())
69 Возвращает {frame.startFrameTime, std::move(frameStats)}
```

<a id="sym-1819639"></a>

## swappy::FrameStatisticsGL::capture

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 73 · function

```
void swappy::FrameStatisticsGL::capture(EGLDisplay dpy,EGLSurface surface)
```

AST · строки 73–87

```
74 Объявляет — auto frame = getThisFrame(dpy, surface);
76 Если (!frame.stats)
76   Завершает вызов без значения
78 Объявляет — FrameTimings current = { static_cast<uint64_t>(frame.startTime.time_since_epoch().count()), static_cast<uint64_t>(frame.stats->requested), static_cast<uint64_t>(frame.stats->presented), static_cast<uint64_t>(frame.stats->compositionLatched - frame.stats->renderingCompleted)};
85 Вызывает mFrameStatsCommon.updateFrameStats( current, mSwappyCommon.getRefreshPeriod().count())
```

<a id="sym-1819640"></a>

## swappy::FrameStatisticsGL::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 89 · function

```
void swappy::FrameStatisticsGL::enableStats(bool enabled)
```

Передаёт управление mFrameStatsCommon.enableStats с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает mFrameStatsCommon.enableStats(enabled)
```

<a id="sym-1819641"></a>

## swappy::FrameStatisticsGL::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 93 · function

```
SwappyStats swappy::FrameStatisticsGL::getStats()
```

Возвращает результат mFrameStatsCommon.getStats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает mFrameStatsCommon.getStats()
```

<a id="sym-1819642"></a>

## swappy::FrameStatisticsGL::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 97 · function

```
void swappy::FrameStatisticsGL::clearStats()
```

Передаёт управление mFrameStatsCommon.clearStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает mFrameStatsCommon.clearStats()
```

<a id="sym-1819643"></a>

## swappy::FrameStatisticsGL::lastLatencyRecorded

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.cpp, строка 99 · function

```
int32_t swappy::FrameStatisticsGL::lastLatencyRecorded()
```

Возвращает результат mFrameStatsCommon.lastLatencyRecorded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает mFrameStatsCommon.lastLatencyRecorded()
```

<a id="sym-1819644"></a>

## swappy::FrameStatisticsGL::FrameStatisticsGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 36 · prototype

```
swappy::FrameStatisticsGL::FrameStatisticsGL(const EGL & egl,const SwappyCommon & swappyCommon)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819637)

<a id="sym-1819645"></a>

## swappy::FrameStatisticsGL::~FrameStatisticsGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 37 · prototype

```
swappy::FrameStatisticsGL::~FrameStatisticsGL()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1819646"></a>

## swappy::FrameStatisticsGL::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 39 · prototype

```
void swappy::FrameStatisticsGL::enableStats(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819640)

<a id="sym-1819647"></a>

## swappy::FrameStatisticsGL::capture

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 40 · prototype

```
void swappy::FrameStatisticsGL::capture(EGLDisplay dpy,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819639)

<a id="sym-1819648"></a>

## swappy::FrameStatisticsGL::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 41 · prototype

```
SwappyStats swappy::FrameStatisticsGL::getStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819641)

<a id="sym-1819649"></a>

## swappy::FrameStatisticsGL::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 42 · prototype

```
void swappy::FrameStatisticsGL::clearStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819642)

<a id="sym-1819650"></a>

## swappy::FrameStatisticsGL::lastLatencyRecorded

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 44 · prototype

```
int32_t swappy::FrameStatisticsGL::lastLatencyRecorded()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819643)

<a id="sym-1819651"></a>

## swappy::FrameStatisticsGL::getThisFrame

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/FrameStatisticsGL.h, строка 52 · prototype

```
ThisFrame swappy::FrameStatisticsGL::getThisFrame(EGLDisplay dpy,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819638)

<a id="sym-1819652"></a>

## swappy::SwappyGL::init

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 37 · function

```
bool swappy::SwappyGL::init(JNIEnv * env,jobject jactivity)
```

AST · строки 37–50

```
38 Объявляет — std::lock_guard<std::mutex> lock(sInstanceMutex);
39 Если (sInstance)
40   Вызывает SWAPPY_LOGE("Attempted to initialize SwappyGL twice")
41   Возвращает false
43 Записывает в sInstance значение std::make_unique<SwappyGL>(env, jactivity, ConstructorTag{})
44 Если (!sInstance->mEnableSwappy)
45   Вызывает SWAPPY_LOGE("Failed to initialize SwappyGL")
46   Возвращает false
49 Возвращает true
```

<a id="sym-1819653"></a>

## swappy::SwappyGL::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 52 · function

```
void swappy::SwappyGL::onChoreographer(int64_t frameTimeNanos)
```

AST · строки 52–61

```
53 Вызывает TRACE_CALL()
55 Объявляет — SwappyGL *swappy = getInstance();
56 Если (!swappy)
57   Завершает вызов без значения
60 Вызывает swappy->mCommonBase.onChoreographer(frameTimeNanos)
```

<a id="sym-1819654"></a>

## swappy::SwappyGL::setWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 63 · function

```
bool swappy::SwappyGL::setWindow(ANativeWindow * window)
```

AST · строки 63–74

```
64 Вызывает TRACE_CALL()
66 Объявляет — SwappyGL *swappy = getInstance();
67 Если (!swappy)
68   Вызывает SWAPPY_LOGE("Failed to get SwappyGL instance in setWindow")
69   Возвращает false
72 Вызывает swappy->mCommonBase.setANativeWindow(window)
73 Возвращает true
```

<a id="sym-1819655"></a>

## swappy::SwappyGL::swap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 76 · function

```
bool swappy::SwappyGL::swap(EGLDisplay display,EGLSurface surface)
```

AST · строки 76–89

```
77 Вызывает TRACE_CALL()
79 Объявляет — SwappyGL *swappy = getInstance();
80 Если (!swappy)
81   Возвращает EGL_FALSE
84 Если (swappy->enabled())
85   Возвращает swappy->swapInternal(display, surface)
86 Иначе
87   Возвращает swappy->getEgl()->swapBuffers(display, surface) == EGL_TRUE
```

<a id="sym-1819656"></a>

## swappy::SwappyGL::lastFrameIsComplete

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 91 · function

```
bool swappy::SwappyGL::lastFrameIsComplete(EGLDisplay display)
```

AST · строки 91–100

```
92 Объявляет — bool pipelineMode = (mCommonBase.getCurrentPipelineMode() == SwappyCommon::PipelineMode::On);
94 Если (!getEgl()->lastFrameIsComplete(display, pipelineMode))
95   Объявляет — gamesdk::ScopedTrace trace("lastFrameIncomplete");
96   Вызывает SWAPPY_LOGV("lastFrameIncomplete")
97   Возвращает false
99 Возвращает true
```

<a id="sym-1819657"></a>

## swappy::SwappyGL::swapInternal

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 102 · function

```
bool swappy::SwappyGL::swapInternal(EGLDisplay display,EGLSurface surface)
```

AST · строки 102–126

```
103 Объявляет — const SwappyCommon::SwapHandlers handlers = { .lastFrameIsComplete = [&]() { return lastFrameIsComplete(display); }, .getPrevFrameGpuTime = [&]() { return getEgl()->getFencePendingTime(); }, };
109 Вызывает getEgl()->insertSyncFence(display)
111 Вызывает mCommonBase.onPreSwap(handlers)
113 Если (mCommonBase.needToSetPresentationTime())
114   Объявляет — bool setPresentationTimeResult = setPresentationTime(display, surface);
115   Если (!setPresentationTimeResult)
116     Возвращает setPresentationTimeResult
120 Объявляет — bool swapBuffersResult = (getEgl()->swapBuffers(display, surface) == EGL_TRUE);
123 Вызывает mCommonBase.onPostSwap(handlers)
125 Возвращает swapBuffersResult
```

<a id="sym-1819658"></a>

## swappy::SwappyGL::swapInternal::__anon2baf83410102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 104 · function

```
swappy::SwappyGL::swapInternal::__anon2baf83410102()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [&]
104 Возвращает lastFrameIsComplete(display)
```

<a id="sym-1819659"></a>

## swappy::SwappyGL::swapInternal::__anon2baf83410202

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 106 · function

```
swappy::SwappyGL::swapInternal::__anon2baf83410202()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [&]
106 Возвращает getEgl()->getFencePendingTime()
```

<a id="sym-1819660"></a>

## swappy::SwappyGL::addTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 128 · function

```
void swappy::SwappyGL::addTracer(const SwappyTracer * tracer)
```

AST · строки 128–135

```
129 Объявляет — SwappyGL *swappy = getInstance();
130 Если (!swappy)
131   Завершает вызов без значения
133 Если (swappy->enabled() && tracer != nullptr)
134   Вызывает swappy->mCommonBase.addTracerCallbacks(*tracer)
```

<a id="sym-1819661"></a>

## swappy::SwappyGL::removeTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 137 · function

```
void swappy::SwappyGL::removeTracer(const SwappyTracer * tracer)
```

AST · строки 137–144

```
138 Объявляет — SwappyGL *swappy = getInstance();
139 Если (!swappy)
140   Завершает вызов без значения
142 Если (swappy->enabled() && tracer != nullptr)
143   Вызывает swappy->mCommonBase.removeTracerCallbacks(*tracer)
```

<a id="sym-1819662"></a>

## swappy::SwappyGL::getSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 146 · function

```
nanoseconds swappy::SwappyGL::getSwapDuration()
```

AST · строки 146–152

```
147 Объявляет — SwappyGL *swappy = getInstance();
148 Если (!swappy || !swappy->enabled())
149   Возвращает -1ns
151 Возвращает swappy->mCommonBase.getSwapDuration()
```

<a id="sym-1819663"></a>

## swappy::SwappyGL::setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 154 · function

```
void swappy::SwappyGL::setAutoSwapInterval(bool enabled)
```

AST · строки 154–160

```
155 Объявляет — SwappyGL *swappy = getInstance();
156 Если (!swappy)
157   Завершает вызов без значения
159 Если (swappy->enabled())
159   Вызывает swappy->mCommonBase.setAutoSwapInterval(enabled)
```

<a id="sym-1819664"></a>

## swappy::SwappyGL::setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 162 · function

```
void swappy::SwappyGL::setAutoPipelineMode(bool enabled)
```

AST · строки 162–168

```
163 Объявляет — SwappyGL *swappy = getInstance();
164 Если (!swappy)
165   Завершает вызов без значения
167 Если (swappy->enabled())
167   Вызывает swappy->mCommonBase.setAutoPipelineMode(enabled)
```

<a id="sym-1819665"></a>

## swappy::SwappyGL::setMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 170 · function

```
void swappy::SwappyGL::setMaxAutoSwapDuration(std::chrono::nanoseconds maxDuration)
```

AST · строки 170–177

```
171 Объявляет — SwappyGL *swappy = getInstance();
172 Если (!swappy)
173   Завершает вызов без значения
175 Если (swappy->enabled())
176   Вызывает swappy->mCommonBase.setMaxAutoSwapDuration(maxDuration)
```

<a id="sym-1819666"></a>

## swappy::SwappyGL::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 179 · function

```
void swappy::SwappyGL::enableStats(bool enabled)
```

AST · строки 179–188

```
180 Объявляет — SwappyGL *swappy = getInstance();
181 Если (!swappy)
182   Завершает вызов без значения
185 Если (swappy->mFrameStatistics)
186   Вызывает swappy->mFrameStatistics->enableStats(enabled)
```

<a id="sym-1819667"></a>

## swappy::SwappyGL::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 190 · function

```
void swappy::SwappyGL::recordFrameStart(EGLDisplay display,EGLSurface surface)
```

AST · строки 190–200

```
191 Вызывает TRACE_CALL()
192 Объявляет — SwappyGL *swappy = getInstance();
193 Если (!swappy)
194   Завершает вызов без значения
197 Если (swappy->mFrameStatistics)
198   Вызывает swappy->mFrameStatistics->capture(display, surface)
```

<a id="sym-1819668"></a>

## swappy::SwappyGL::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 202 · function

```
void swappy::SwappyGL::getStats(SwappyStats * stats)
```

AST · строки 202–210

```
203 Объявляет — SwappyGL *swappy = getInstance();
204 Если (!swappy)
205   Завершает вызов без значения
207 Если (swappy->mFrameStatistics)
208   Записывает в *stats значение swappy->mFrameStatistics->getStats()
```

<a id="sym-1819669"></a>

## swappy::SwappyGL::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 212 · function

```
void swappy::SwappyGL::clearStats()
```

AST · строки 212–220

```
213 Объявляет — SwappyGL *swappy = getInstance();
214 Если (!swappy)
215   Завершает вызов без значения
217 Если (swappy->mFrameStatistics)
218   Вызывает swappy->mFrameStatistics->clearStats()
```

<a id="sym-1819670"></a>

## swappy::SwappyGL::getInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 222 · function

```
SwappyGL * swappy::SwappyGL::getInstance()
```

AST · строки 222–225

```
223 Объявляет — std::lock_guard<std::mutex> lock(sInstanceMutex);
224 Возвращает sInstance.get()
```

<a id="sym-1819671"></a>

## swappy::SwappyGL::isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 227 · function

```
bool swappy::SwappyGL::isEnabled()
```

AST · строки 227–236

```
228 Объявляет — SwappyGL *swappy = getInstance();
229 Если (!swappy)
233   Возвращает false
235 Возвращает swappy->enabled()
```

<a id="sym-1819672"></a>

## swappy::SwappyGL::destroyInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 238 · function

```
void swappy::SwappyGL::destroyInstance()
```

AST · строки 238–241

```
239 Объявляет — std::lock_guard<std::mutex> lock(sInstanceMutex);
240 Вызывает sInstance.reset()
```

<a id="sym-1819673"></a>

## swappy::SwappyGL::setFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 243 · function

```
void swappy::SwappyGL::setFenceTimeout(std::chrono::nanoseconds t)
```

AST · строки 243–249

```
244 Объявляет — SwappyGL *swappy = getInstance();
245 Если (!swappy || !swappy->enabled())
246   Завершает вызов без значения
248 Вызывает swappy->mCommonBase.setFenceTimeout(t)
```

<a id="sym-1819674"></a>

## swappy::SwappyGL::getFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 251 · function

```
std::chrono::nanoseconds swappy::SwappyGL::getFenceTimeout()
```

AST · строки 251–257

```
252 Объявляет — SwappyGL *swappy = getInstance();
253 Если (!swappy || !swappy->enabled())
254   Возвращает std::chrono::nanoseconds(0)
256 Возвращает swappy->mCommonBase.getFenceTimeout()
```

<a id="sym-1819675"></a>

## swappy::SwappyGL::getEgl

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 259 · function

```
EGL * swappy::SwappyGL::getEgl()
```

AST · строки 259–266

```
260 Объявляет — static thread_local EGL *egl = nullptr;
261 Если (!egl)
262   Объявляет — std::lock_guard<std::mutex> lock(mEglMutex);
263   Записывает в egl значение mEgl.get()
265 Возвращает egl
```

<a id="sym-1819676"></a>

## swappy::SwappyGL::SwappyGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 268 · function

```
swappy::SwappyGL::SwappyGL(JNIEnv * env,jobject jactivity,ConstructorTag)
```

AST · строки 268–302

```
269 Инициализирует — : mFrameStatistics(nullptr), mCommonBase(env, jactivity)
271 Объявляет — std::lock_guard<std::mutex> lock(mEglMutex);
272 Записывает в mEgl значение EGL::create(mCommonBase.getFenceTimeout())
273 Если (!mEgl)
274   Вызывает SWAPPY_LOGE("Failed to load EGL functions")
275   Записывает в mEnableSwappy значение false
276   Завершает вызов без значения
280 Если (!mCommonBase.isValid())
281   Вызывает SWAPPY_LOGE("SwappyCommon could not initialize correctly.")
282   Записывает в mEnableSwappy значение false
283   Завершает вызов без значения
286 Записывает в mEnableSwappy значение !gamesdk::GetSystemPropAsBool(SWAPPY_SYSTEM_PROP_KEY_DISABLE, false)
288 Если (!enabled())
289   Вызывает SWAPPY_LOGI("Swappy is disabled")
290   Завершает вызов без значения
293 Если (mEgl->statsSupported())
294   Записывает в mFrameStatistics значение std::make_unique<FrameStatisticsGL>(*mEgl, mCommonBase)
296   Вызывает mCommonBase.setLastLatencyRecordedCallback( [this]() { return this->mFrameStatistics->lastLatencyRecorded(); })
298 Иначе
299   Вызывает SWAPPY_LOGI("stats are not suppored on this platform")
301 Вызывает SWAPPY_LOGI("SwappyGL initialized successfully")
```

<a id="sym-1819677"></a>

## swappy::SwappyGL::SwappyGL::__anon2baf83410302

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 297 · function

```
swappy::SwappyGL::SwappyGL::__anon2baf83410302()
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [this]
297 Возвращает this->mFrameStatistics->lastLatencyRecorded()
```

<a id="sym-1819678"></a>

## swappy::SwappyGL::setPresentationTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 304 · function

```
bool swappy::SwappyGL::setPresentationTime(EGLDisplay display,EGLSurface surface)
```

AST · строки 304–317

```
305 Вызывает TRACE_CALL()
307 Объявляет — auto displayTimings = Settings::getInstance()->getDisplayTimings();
311 Если ((mCommonBase.getPresentationTime() - std::chrono::steady_clock::now()) < (mCommonBase.getRefreshPeriod() - displayTimings.sfOffset))
313   Возвращает EGL_TRUE
315 Возвращает getEgl()->setPresentationTime(display, surface, mCommonBase.getPresentationTime())
```

<a id="sym-1819679"></a>

## swappy::SwappyGL::setBufferStuffingFixWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 319 · function

```
void swappy::SwappyGL::setBufferStuffingFixWait(int32_t n_frames)
```

AST · строки 319–326

```
320 Вызывает TRACE_CALL()
321 Объявляет — SwappyGL *swappy = getInstance();
322 Если (!swappy)
323   Завершает вызов без значения
325 Вызывает swappy->mCommonBase.setBufferStuffingFixWait(n_frames)
```

<a id="sym-1819680"></a>

## swappy::SwappyGL::getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 328 · function

```
int swappy::SwappyGL::getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

AST · строки 328–337

```
330 Вызывает TRACE_CALL()
331 Объявляет — SwappyGL *swappy = getInstance();
332 Если (!swappy)
333   Возвращает -1
335 Возвращает swappy->mCommonBase.getSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries)
```

<a id="sym-1819681"></a>

## swappy::SwappyGL::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 339 · function

```
void swappy::SwappyGL::resetFramePacing()
```

AST · строки 339–346

```
340 Вызывает TRACE_CALL()
341 Объявляет — SwappyGL *swappy = getInstance();
342 Если (!swappy)
343   Завершает вызов без значения
345 Вызывает swappy->mCommonBase.resetFramePacing()
```

<a id="sym-1819682"></a>

## swappy::SwappyGL::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 348 · function

```
void swappy::SwappyGL::enableFramePacing(bool enable)
```

AST · строки 348–355

```
349 Вызывает TRACE_INT("enableFramePacing", (int)enable)
350 Объявляет — SwappyGL *swappy = getInstance();
351 Если (!swappy)
352   Завершает вызов без значения
354 Вызывает swappy->mCommonBase.enableFramePacing(enable)
```

<a id="sym-1819683"></a>

## swappy::SwappyGL::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.cpp, строка 357 · function

```
void swappy::SwappyGL::enableBlockingWait(bool enable)
```

AST · строки 357–364

```
358 Вызывает TRACE_INT("enableBlockingWait", (int)enable)
359 Объявляет — SwappyGL *swappy = getInstance();
360 Если (!swappy)
361   Завершает вызов без значения
363 Вызывает swappy->mCommonBase.enableBlockingWait(enable)
```

<a id="sym-1819684"></a>

## swappy::SwappyGL::SwappyGL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 45 · prototype

```
swappy::SwappyGL::SwappyGL(JNIEnv * env,jobject jactivity,ConstructorTag)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819676)

<a id="sym-1819685"></a>

## swappy::SwappyGL::init

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 46 · prototype

```
bool swappy::SwappyGL::init(JNIEnv * env,jobject jactivity)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819652)

<a id="sym-1819686"></a>

## swappy::SwappyGL::setWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 48 · prototype

```
bool swappy::SwappyGL::setWindow(ANativeWindow * window)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819654)

<a id="sym-1819687"></a>

## swappy::SwappyGL::onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 50 · prototype

```
void swappy::SwappyGL::onChoreographer(int64_t frameTimeNanos)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819653)

<a id="sym-1819688"></a>

## swappy::SwappyGL::swap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 52 · prototype

```
bool swappy::SwappyGL::swap(EGLDisplay display,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819655)

<a id="sym-1819689"></a>

## swappy::SwappyGL::addTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 55 · prototype

```
void swappy::SwappyGL::addTracer(const SwappyTracer * tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819660)

Комментарий исходника

```
Pass callbacks for tracing within the swap function
```

<a id="sym-1819690"></a>

## swappy::SwappyGL::removeTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 57 · prototype

```
void swappy::SwappyGL::removeTracer(const SwappyTracer * tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819661)

<a id="sym-1819691"></a>

## swappy::SwappyGL::getSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 59 · prototype

```
std::chrono::nanoseconds swappy::SwappyGL::getSwapDuration()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819662)

<a id="sym-1819692"></a>

## swappy::SwappyGL::setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 61 · prototype

```
void swappy::SwappyGL::setAutoSwapInterval(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819663)

<a id="sym-1819693"></a>

## swappy::SwappyGL::setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 63 · prototype

```
void swappy::SwappyGL::setAutoPipelineMode(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819664)

<a id="sym-1819694"></a>

## swappy::SwappyGL::setMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 65 · prototype

```
void swappy::SwappyGL::setMaxAutoSwapDuration(std::chrono::nanoseconds maxDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819665)

<a id="sym-1819695"></a>

## swappy::SwappyGL::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 67 · prototype

```
void swappy::SwappyGL::enableStats(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819666)

<a id="sym-1819696"></a>

## swappy::SwappyGL::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 68 · prototype

```
void swappy::SwappyGL::recordFrameStart(EGLDisplay display,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819667)

<a id="sym-1819697"></a>

## swappy::SwappyGL::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 69 · prototype

```
void swappy::SwappyGL::getStats(SwappyStats * stats)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819668)

<a id="sym-1819698"></a>

## swappy::SwappyGL::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 70 · prototype

```
void swappy::SwappyGL::clearStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819669)

<a id="sym-1819699"></a>

## swappy::SwappyGL::isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 72 · prototype

```
bool swappy::SwappyGL::isEnabled()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819671)

<a id="sym-1819700"></a>

## swappy::SwappyGL::destroyInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 73 · prototype

```
void swappy::SwappyGL::destroyInstance()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819672)

<a id="sym-1819701"></a>

## swappy::SwappyGL::setFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 75 · prototype

```
void swappy::SwappyGL::setFenceTimeout(std::chrono::nanoseconds t)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819673)

<a id="sym-1819702"></a>

## swappy::SwappyGL::getFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 76 · prototype

```
std::chrono::nanoseconds swappy::SwappyGL::getFenceTimeout()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819674)

<a id="sym-1819703"></a>

## swappy::SwappyGL::setBufferStuffingFixWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 78 · prototype

```
void swappy::SwappyGL::setBufferStuffingFixWait(int32_t n_frames)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819679)

<a id="sym-1819704"></a>

## swappy::SwappyGL::getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 80 · prototype

```
int swappy::SwappyGL::getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819680)

<a id="sym-1819705"></a>

## swappy::SwappyGL::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 83 · prototype

```
void swappy::SwappyGL::resetFramePacing()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819681)

<a id="sym-1819706"></a>

## swappy::SwappyGL::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 85 · prototype

```
void swappy::SwappyGL::enableFramePacing(bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819682)

<a id="sym-1819707"></a>

## swappy::SwappyGL::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 86 · prototype

```
void swappy::SwappyGL::enableBlockingWait(bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819683)

<a id="sym-1819708"></a>

## swappy::SwappyGL::getInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 89 · prototype

```
SwappyGL * swappy::SwappyGL::getInstance()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819670)

<a id="sym-1819709"></a>

## swappy::SwappyGL::enabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 91 · function

```
bool swappy::SwappyGL::enabled() const
```

AST · строки 91–91

```
91 Возвращает mEnableSwappy
```

<a id="sym-1819710"></a>

## swappy::SwappyGL::getEgl

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 93 · prototype

```
EGL * swappy::SwappyGL::getEgl()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819675)

<a id="sym-1819711"></a>

## swappy::SwappyGL::swapInternal

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 95 · prototype

```
bool swappy::SwappyGL::swapInternal(EGLDisplay display,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819657)

<a id="sym-1819712"></a>

## swappy::SwappyGL::lastFrameIsComplete

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 97 · prototype

```
bool swappy::SwappyGL::lastFrameIsComplete(EGLDisplay display)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819656)

<a id="sym-1819713"></a>

## swappy::SwappyGL::setPresentationTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 101 · prototype

```
bool swappy::SwappyGL::setPresentationTime(EGLDisplay display,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819678)

Комментарий исходника

```
Computes the desired presentation time based on the swap interval and
sets it using eglPresentationTimeANDROID
```

<a id="sym-1819714"></a>

## swappy::SwappyGL::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/SwappyGL.h, строка 106 · prototype

```
std::unique_ptr<SwappyGL> sInstance swappy::SwappyGL::GUARDED_BY(sInstanceMutex)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819715"></a>

## SWAPPY_VERSION_SYMBOL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 30 · prototype

```
void SWAPPY_VERSION_SYMBOL()
```

Комментарий исходника

```
Internal function to track Swappy version bundled in a binary.
```

<a id="sym-1819716"></a>

## SwappyGL_init

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 40 · function

```
bool SwappyGL_init(JNIEnv * env,jobject jactivity)
```

AST · строки 40–46

```
44 Вызывает SWAPPY_VERSION_SYMBOL()
45 Возвращает SwappyGL::init(env, jactivity)
```

<a id="sym-1819717"></a>

## SwappyGL_destroy

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 48 · function

```
void SwappyGL_destroy()
```

Передаёт управление SwappyGL::destroyInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает SwappyGL::destroyInstance()
```

<a id="sym-1819718"></a>

## SwappyGL_onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 50 · function

```
void SwappyGL_onChoreographer(int64_t frameTimeNanos)
```

Передаёт управление SwappyGL::onChoreographer с аргументами frameTimeNanos. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает SwappyGL::onChoreographer(frameTimeNanos)
```

<a id="sym-1819719"></a>

## SwappyGL_setWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 54 · function

```
bool SwappyGL_setWindow(ANativeWindow * window)
```

Возвращает результат SwappyGL::setWindow с аргументами window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает SwappyGL::setWindow(window)
```

<a id="sym-1819720"></a>

## SwappyGL_swap

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 58 · function

```
bool SwappyGL_swap(EGLDisplay display,EGLSurface surface)
```

Возвращает результат SwappyGL::swap с аргументами display, surface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает SwappyGL::swap(display, surface)
```

<a id="sym-1819721"></a>

## SwappyGL_setUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 62 · function

```
void SwappyGL_setUseAffinity(bool tf)
```

AST · строки 62–64

```
63 Вызывает Settings::getInstance()->setUseAffinity(tf)
```

<a id="sym-1819722"></a>

## SwappyGL_setSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 66 · function

```
void SwappyGL_setSwapIntervalNS(uint64_t swap_ns)
```

AST · строки 66–68

```
67 Вызывает Settings::getInstance()->setSwapDuration(swap_ns)
```

<a id="sym-1819723"></a>

## SwappyGL_getRefreshPeriodNanos

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 70 · function

```
uint64_t SwappyGL_getRefreshPeriodNanos()
```

AST · строки 70–72

```
71 Возвращает Settings::getInstance()->getDisplayTimings().refreshPeriod.count()
```

<a id="sym-1819724"></a>

## SwappyGL_getUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 74 · function

```
bool SwappyGL_getUseAffinity()
```

AST · строки 74–76

```
75 Возвращает Settings::getInstance()->getUseAffinity()
```

<a id="sym-1819725"></a>

## SwappyGL_getSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 78 · function

```
uint64_t SwappyGL_getSwapIntervalNS()
```

AST · строки 78–80

```
79 Возвращает SwappyGL::getSwapDuration().count()
```

<a id="sym-1819726"></a>

## SwappyGL_injectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 82 · function

```
void SwappyGL_injectTracer(const SwappyTracer * t)
```

Передаёт управление SwappyGL::addTracer с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает SwappyGL::addTracer(t)
```

<a id="sym-1819727"></a>

## SwappyGL_setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 84 · function

```
void SwappyGL_setAutoSwapInterval(bool enabled)
```

Передаёт управление SwappyGL::setAutoSwapInterval с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 84–86

```
85 Вызывает SwappyGL::setAutoSwapInterval(enabled)
```

<a id="sym-1819728"></a>

## SwappyGL_setMaxAutoSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 88 · function

```
void SwappyGL_setMaxAutoSwapIntervalNS(uint64_t max_swap_ns)
```

AST · строки 88–90

```
89 Вызывает SwappyGL::setMaxAutoSwapDuration(std::chrono::nanoseconds(max_swap_ns))
```

<a id="sym-1819729"></a>

## SwappyGL_setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 92 · function

```
void SwappyGL_setAutoPipelineMode(bool enabled)
```

Передаёт управление SwappyGL::setAutoPipelineMode с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 92–94

```
93 Вызывает SwappyGL::setAutoPipelineMode(enabled)
```

<a id="sym-1819730"></a>

## SwappyGL_enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 96 · function

```
void SwappyGL_enableStats(bool enabled)
```

Передаёт управление SwappyGL::enableStats с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает SwappyGL::enableStats(enabled)
```

<a id="sym-1819731"></a>

## SwappyGL_recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 98 · function

```
void SwappyGL_recordFrameStart(EGLDisplay display,EGLSurface surface)
```

Передаёт управление SwappyGL::recordFrameStart с аргументами display, surface. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает SwappyGL::recordFrameStart(display, surface)
```

<a id="sym-1819732"></a>

## SwappyGL_getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 102 · function

```
void SwappyGL_getStats(SwappyStats * stats)
```

Передаёт управление SwappyGL::getStats с аргументами stats. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает SwappyGL::getStats(stats)
```

<a id="sym-1819733"></a>

## SwappyGL_clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 104 · function

```
void SwappyGL_clearStats()
```

Передаёт управление SwappyGL::clearStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает SwappyGL::clearStats()
```

<a id="sym-1819734"></a>

## SwappyGL_isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 106 · function

```
bool SwappyGL_isEnabled()
```

Возвращает результат SwappyGL::isEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает SwappyGL::isEnabled()
```

<a id="sym-1819735"></a>

## SwappyGL_setFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 108 · function

```
void SwappyGL_setFenceTimeoutNS(uint64_t t)
```

AST · строки 108–110

```
109 Вызывает SwappyGL::setFenceTimeout(std::chrono::nanoseconds(t))
```

<a id="sym-1819736"></a>

## SwappyGL_getFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 112 · function

```
uint64_t SwappyGL_getFenceTimeoutNS()
```

AST · строки 112–114

```
113 Возвращает SwappyGL::getFenceTimeout().count()
```

<a id="sym-1819737"></a>

## SwappyGL_setBufferStuffingFixWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 116 · function

```
void SwappyGL_setBufferStuffingFixWait(int32_t n_frames)
```

Передаёт управление SwappyGL::setBufferStuffingFixWait с аргументами n_frames. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает SwappyGL::setBufferStuffingFixWait(n_frames)
```

<a id="sym-1819738"></a>

## SwappyGL_uninjectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 120 · function

```
void SwappyGL_uninjectTracer(const SwappyTracer * t)
```

Передаёт управление SwappyGL::removeTracer с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 120–122

```
121 Вызывает SwappyGL::removeTracer(t)
```

<a id="sym-1819739"></a>

## SwappyGL_getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 124 · function

```
int SwappyGL_getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

Возвращает результат SwappyGL::getSupportedRefreshPeriodsNS с аргументами out_refreshrates, allocated_entries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–128

```
126 Возвращает SwappyGL::getSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries)
```

<a id="sym-1819740"></a>

## SwappyGL_resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 130 · function

```
void SwappyGL_resetFramePacing()
```

Передаёт управление SwappyGL::resetFramePacing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает SwappyGL::resetFramePacing()
```

<a id="sym-1819741"></a>

## SwappyGL_enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 132 · function

```
void SwappyGL_enableFramePacing(bool enable)
```

Передаёт управление SwappyGL::enableFramePacing с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 132–134

```
133 Вызывает SwappyGL::enableFramePacing(enable)
```

<a id="sym-1819742"></a>

## SwappyGL_enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/opengl/swappyGL_c.cpp, строка 136 · function

```
void SwappyGL_enableBlockingWait(bool enable)
```

Передаёт управление SwappyGL::enableBlockingWait с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 136–138

```
137 Вызывает SwappyGL::enableBlockingWait(enable)
```

<a id="sym-1819743"></a>

## operator ==

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 44 · function

```
bool operator ==(const SwappyTracer & t1,const SwappyTracer & t2)
```

AST · строки 44–53

```
45 Операция — static_assert(sizeof(SwappyTracer) == sizeof(SwappyTracerLocalStruct), "SwappyTracer struct appears to have changed, please " "consider updating locally.");
48 Возвращает (t1.preWait == t2.preWait) && (t1.postWait == t2.postWait) && (t1.preSwapBuffers == t2.preSwapBuffers) && (t1.postSwapBuffers == t2.postSwapBuffers) && (t1.startFrame == t2.startFrame) && (t1.userData == t2.userData) && (t1.swapIntervalChanged == t2.swapIntervalChanged)
```

<a id="sym-1819744"></a>

## swappy::DefaultSwappyVkFunctionProvider::Init

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 59 · function

```
bool swappy::DefaultSwappyVkFunctionProvider::Init()
```

AST · строки 59–69

```
60 Если (!mLibVulkan)
62   Записывает в mLibVulkan значение dlopen("libvulkan.so", RTLD_NOW | RTLD_LOCAL)
63   Если (!mLibVulkan)
65     Возвращает false
68 Возвращает true
```

<a id="sym-1819745"></a>

## swappy::DefaultSwappyVkFunctionProvider::GetProcAddr

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 70 · function

```
void * swappy::DefaultSwappyVkFunctionProvider::GetProcAddr(const char * name)
```

AST · строки 70–73

```
71 Если (!mLibVulkan && !Init())
71   Возвращает nullptr
72 Возвращает dlsym(mLibVulkan, name)
```

<a id="sym-1819746"></a>

## swappy::DefaultSwappyVkFunctionProvider::Close

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 74 · function

```
void swappy::DefaultSwappyVkFunctionProvider::Close()
```

AST · строки 74–79

```
75 Если (mLibVulkan)
76   Вызывает dlclose(mLibVulkan)
77   Записывает в mLibVulkan значение nullptr
```

<a id="sym-1819747"></a>

## swappy::SwappyVk::InitFunctions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 87 · function

```
bool swappy::SwappyVk::InitFunctions()
```

AST · строки 87–101

```
88 Если (pFunctionProvider == nullptr)
89   Объявляет — static SwappyVkFunctionProvider c_provider;
90   Записывает в c_provider.init значение &DefaultSwappyVkFunctionProvider::Init
91   Записывает в c_provider.getProcAddr значение &DefaultSwappyVkFunctionProvider::GetProcAddr
92   Записывает в c_provider.close значение &DefaultSwappyVkFunctionProvider::Close
93   Записывает в pFunctionProvider значение &c_provider
95 Если (pFunctionProvider->init())
96   Вызывает LoadVulkanFunctions(pFunctionProvider)
97   Возвращает true
98 Иначе
99   Возвращает false
```

<a id="sym-1819748"></a>

## swappy::SwappyVk::SetFunctionProvider

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 102 · function

```
void swappy::SwappyVk::SetFunctionProvider(const SwappyVkFunctionProvider * functionProvider)
```

AST · строки 102–106

```
104 Если (pFunctionProvider != nullptr)
104   Вызывает pFunctionProvider->close()
105 Записывает в pFunctionProvider значение functionProvider
```

<a id="sym-1819749"></a>

## swappy::SwappyVk::swappyVkDetermineDeviceExtensions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 111 · function

```
void swappy::SwappyVk::swappyVkDetermineDeviceExtensions(VkPhysicalDevice physicalDevice,uint32_t availableExtensionCount,VkExtensionProperties * pAvailableExtensions,uint32_t * pRequiredExtensionCount,char ** pRequiredExtensions)
```

AST с фрагментами · строки 111–141

```
115 Ветка препроцессора — #if (not defined ANDROID_NDK_VERSION) || ANDROID_NDK_VERSION >= 15
117   Если (!pRequiredExtensions)
118     Цикл — for (uint32_t i = 0; i < availableExtensionCount; i++)
119       Если (!strcmp(VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME, pAvailableExtensions[i].extensionName))
121         Операция — (*pRequiredExtensionCount)++
124   Иначе
125     Записывает в doesPhysicalDeviceHaveGoogleDisplayTiming[physicalDevice] значение false
126     Цикл — for (uint32_t i = 0, j = 0; i < availableExtensionCount; i++)
127       Если (!strcmp(VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME, pAvailableExtensions[i].extensionName))
129         Если (j < *pRequiredExtensionCount)
130           Вызывает strcpy(pRequiredExtensions[j++], VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME)
132           Записывает в doesPhysicalDeviceHaveGoogleDisplayTiming[physicalDevice] значение true
138   Ветка препроцессора — #else
139     Записывает в doesPhysicalDeviceHaveGoogleDisplayTiming[physicalDevice] значение false
```

<a id="sym-1819750"></a>

## swappy::SwappyVk::SetQueueFamilyIndex

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 143 · function

```
void swappy::SwappyVk::SetQueueFamilyIndex(VkDevice device,VkQueue queue,uint32_t queueFamilyIndex)
```

AST · строки 143–146

```
145 Записывает в perQueueFamilyIndex[queue] значение {device, queueFamilyIndex}
```

<a id="sym-1819751"></a>

## swappy::SwappyVk::GetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 151 · function

```
bool swappy::SwappyVk::GetRefreshCycleDuration(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

AST с фрагментами · строки 151–205

```
156 Объявляет — auto& pImplementation = perSwapchainImplementation[swapchain];
157 Если (!pImplementation)
158   Если (!InitFunctions())
160     Возвращает false
163   Ветка препроцессора — #if (not defined ANDROID_NDK_VERSION) || ANDROID_NDK_VERSION >= 15
167     Если (doesPhysicalDeviceHaveGoogleDisplayTiming[physicalDevice])
168       Записывает в pImplementation значение std::make_shared<SwappyVkGoogleDisplayTiming>( env, jactivity, physicalDevice, device, pFunctionProvider)
170       Вызывает SWAPPY_LOGV( "SwappyVk initialized for VkDevice %p using " "VK_GOOGLE_display_timing on Android", device)
174     Фрагмент с неоднозначным синтаксисом — else
177   Записывает в pImplementation значение std::make_shared<SwappyVkFallback>( env, jactivity, physicalDevice, device, pFunctionProvider)
179   Вызывает SWAPPY_LOGV( "SwappyVk initialized for VkDevice %p using Android fallback", device)
184   Если (!pImplementation)
185     Вызывает SWAPPY_LOGE( "SwappyVk could not find or create correct implementation for " "the current environment: " "%p, %p", physicalDevice, device)
190     Возвращает false
197 Объявляет — std::lock_guard<std::mutex> lock(tracer_list_lock);
198 Перебор — for (const auto& tracer : tracer_list)
199   Вызывает pImplementation->addTracer(&tracer)
203 Возвращает pImplementation->doGetRefreshCycleDuration(swapchain, pRefreshDuration)
```

<a id="sym-1819752"></a>

## swappy::SwappyVk::SetWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 210 · function

```
void swappy::SwappyVk::SetWindow(VkDevice device,VkSwapchainKHR swapchain,ANativeWindow * window)
```

AST · строки 210–217

```
212 Объявляет — auto& pImplementation = perSwapchainImplementation[swapchain];
213 Если (!pImplementation)
214   Завершает вызов без значения
216 Вызывает pImplementation->doSetWindow(window)
```

<a id="sym-1819753"></a>

## swappy::SwappyVk::SetSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 222 · function

```
void swappy::SwappyVk::SetSwapDuration(VkDevice device,VkSwapchainKHR swapchain,uint64_t swapNs)
```

AST · строки 222–229

```
224 Объявляет — auto& pImplementation = perSwapchainImplementation[swapchain];
225 Если (!pImplementation)
226   Завершает вызов без значения
228 Вызывает pImplementation->doSetSwapInterval(swapchain, swapNs)
```

<a id="sym-1819754"></a>

## swappy::SwappyVk::QueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 234 · function

```
VkResult swappy::SwappyVk::QueuePresent(VkQueue queue,const VkPresentInfoKHR * pPresentInfo)
```

AST · строки 234–262

```
236 Если (perQueueFamilyIndex.find(queue) == perQueueFamilyIndex.end())
237   Вызывает SWAPPY_LOGE( "Unknown queue %p. Did you call SwappyVkSetQueueFamilyIndex ?", queue)
240   Возвращает VK_INCOMPLETE
246 Если ((pPresentInfo->swapchainCount == 0) || (!pPresentInfo->pSwapchains))
248   Возвращает VK_ERROR_DEVICE_LOST
250 Объявляет — auto& pImplementation = perSwapchainImplementation[*pPresentInfo->pSwapchains];
252 Если (pImplementation)
253   Возвращает pImplementation->doQueuePresent( queue, perQueueFamilyIndex[queue].queueFamilyIndex, pPresentInfo)
255 Иначе
260   Возвращает VK_ERROR_DEVICE_LOST
```

<a id="sym-1819755"></a>

## swappy::SwappyVk::DestroySwapchain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 264 · function

```
void swappy::SwappyVk::DestroySwapchain(VkDevice,VkSwapchainKHR swapchain)
```

AST · строки 264–268

```
265 Объявляет — auto swapchain_it = perSwapchainImplementation.find(swapchain);
266 Если (swapchain_it == perSwapchainImplementation.end())
266   Завершает вызов без значения
267 Вызывает perSwapchainImplementation.erase(swapchain)
```

<a id="sym-1819756"></a>

## swappy::SwappyVk::DestroyDevice

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 270 · function

```
void swappy::SwappyVk::DestroyDevice(VkDevice device)
```

AST · строки 270–293

```
273 Объявляет — auto it = perSwapchainImplementation.begin();
274 Цикл с условием — while (it != perSwapchainImplementation.end())
275   Если (it->second->getDevice() == device)
276     Записывает в it значение perSwapchainImplementation.erase(it)
277   Иначе
278     Операция — ++it
284 Объявляет — auto it = perQueueFamilyIndex.begin();
285 Цикл с условием — while (it != perQueueFamilyIndex.end())
286   Если (it->second.device == device)
287     Записывает в it значение perQueueFamilyIndex.erase(it)
288   Иначе
289     Операция — ++it
```

<a id="sym-1819757"></a>

## swappy::SwappyVk::SetAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 295 · function

```
void swappy::SwappyVk::SetAutoSwapInterval(bool enabled)
```

AST · строки 295–299

```
296 Перебор — for (auto i : perSwapchainImplementation)
297   Вызывает i.second->setAutoSwapInterval(enabled)
```

<a id="sym-1819758"></a>

## swappy::SwappyVk::SetAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 301 · function

```
void swappy::SwappyVk::SetAutoPipelineMode(bool enabled)
```

AST · строки 301–305

```
302 Перебор — for (auto i : perSwapchainImplementation)
303   Вызывает i.second->setAutoPipelineMode(enabled)
```

<a id="sym-1819759"></a>

## swappy::SwappyVk::SetMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 307 · function

```
void swappy::SwappyVk::SetMaxAutoSwapDuration(std::chrono::nanoseconds maxDuration)
```

AST · строки 307–311

```
308 Перебор — for (auto i : perSwapchainImplementation)
309   Вызывает i.second->setMaxAutoSwapDuration(maxDuration)
```

<a id="sym-1819760"></a>

## swappy::SwappyVk::SetFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 313 · function

```
void swappy::SwappyVk::SetFenceTimeout(std::chrono::nanoseconds t)
```

AST · строки 313–317

```
314 Перебор — for (auto i : perSwapchainImplementation)
315   Вызывает i.second->setFenceTimeout(t)
```

<a id="sym-1819761"></a>

## swappy::SwappyVk::GetFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 319 · function

```
std::chrono::nanoseconds swappy::SwappyVk::GetFenceTimeout() const
```

AST · строки 319–325

```
320 Объявляет — auto it = perSwapchainImplementation.begin();
321 Если (it != perSwapchainImplementation.end())
322   Возвращает it->second->getFenceTimeout()
324 Возвращает std::chrono::nanoseconds(0)
```

<a id="sym-1819762"></a>

## swappy::SwappyVk::GetSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 327 · function

```
std::chrono::nanoseconds swappy::SwappyVk::GetSwapInterval(VkSwapchainKHR swapchain)
```

AST · строки 327–332

```
328 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
329 Если (it != perSwapchainImplementation.end())
330   Возвращает it->second->getSwapInterval()
331 Возвращает std::chrono::nanoseconds(0)
```

<a id="sym-1819763"></a>

## swappy::SwappyVk::addTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 334 · function

```
void swappy::SwappyVk::addTracer(const SwappyTracer * t)
```

AST · строки 334–343

```
335 Если (t != nullptr)
336   Объявляет — std::lock_guard<std::mutex> lock(tracer_list_lock);
337   Вызывает tracer_list.push_back(*t)
339   Перебор — for (const auto& i : perSwapchainImplementation)
340     Вызывает i.second->addTracer(t)
```

<a id="sym-1819764"></a>

## swappy::SwappyVk::removeTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 345 · function

```
void swappy::SwappyVk::removeTracer(const SwappyTracer * t)
```

AST · строки 345–354

```
346 Если (t != nullptr)
347   Объявляет — std::lock_guard<std::mutex> lock(tracer_list_lock);
348   Вызывает tracer_list.remove(*t)
350   Перебор — for (const auto& i : perSwapchainImplementation)
351     Вызывает i.second->removeTracer(t)
```

<a id="sym-1819765"></a>

## swappy::SwappyVk::GetSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 356 · function

```
int swappy::SwappyVk::GetSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries,VkSwapchainKHR swapchain)
```

AST · строки 356–361

```
359 Возвращает (*perSwapchainImplementation[swapchain]) .getSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries)
```

<a id="sym-1819766"></a>

## swappy::SwappyVk::IsEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 363 · function

```
bool swappy::SwappyVk::IsEnabled(VkSwapchainKHR swapchain,bool * isEnabled)
```

AST · строки 363–368

```
364 Объявляет — auto& pImplementation = perSwapchainImplementation[swapchain];
365 Если (!pImplementation || !isEnabled)
365   Возвращает false
366 Записывает в *isEnabled значение pImplementation->isEnabled()
367 Возвращает true
```

<a id="sym-1819767"></a>

## swappy::SwappyVk::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 370 · function

```
void swappy::SwappyVk::enableStats(VkSwapchainKHR swapchain,bool enabled)
```

AST · строки 370–374

```
371 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
372 Если (it != perSwapchainImplementation.end())
373   Вызывает it->second->enableStats(enabled)
```

<a id="sym-1819768"></a>

## swappy::SwappyVk::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 376 · function

```
void swappy::SwappyVk::getStats(VkSwapchainKHR swapchain,SwappyStats * swappyStats)
```

AST · строки 376–380

```
377 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
378 Если (it != perSwapchainImplementation.end())
379   Вызывает it->second->getStats(swappyStats)
```

<a id="sym-1819769"></a>

## swappy::SwappyVk::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 382 · function

```
void swappy::SwappyVk::recordFrameStart(VkQueue queue,VkSwapchainKHR swapchain,uint32_t image)
```

AST · строки 382–387

```
384 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
385 Если (it != perSwapchainImplementation.end())
386   Вызывает it->second->recordFrameStart(queue, image)
```

<a id="sym-1819770"></a>

## swappy::SwappyVk::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 389 · function

```
void swappy::SwappyVk::clearStats(VkSwapchainKHR swapchain)
```

AST · строки 389–392

```
390 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
391 Если (it != perSwapchainImplementation.end())
391   Вызывает it->second->clearStats()
```

<a id="sym-1819771"></a>

## swappy::SwappyVk::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 394 · function

```
void swappy::SwappyVk::resetFramePacing(VkSwapchainKHR swapchain)
```

AST · строки 394–397

```
395 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
396 Если (it != perSwapchainImplementation.end())
396   Вызывает it->second->resetFramePacing()
```

<a id="sym-1819772"></a>

## swappy::SwappyVk::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 399 · function

```
void swappy::SwappyVk::enableFramePacing(VkSwapchainKHR swapchain,bool enable)
```

AST · строки 399–403

```
400 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
401 Если (it != perSwapchainImplementation.end())
402   Вызывает it->second->enableFramePacing(enable)
```

<a id="sym-1819773"></a>

## swappy::SwappyVk::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.cpp, строка 405 · function

```
void swappy::SwappyVk::enableBlockingWait(VkSwapchainKHR swapchain,bool enable)
```

AST · строки 405–409

```
406 Объявляет — auto it = perSwapchainImplementation.find(swapchain);
407 Если (it != perSwapchainImplementation.end())
408   Вызывает it->second->enableBlockingWait(enable)
```

<a id="sym-1819774"></a>

## swappy::SwappyVk::getInstance

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 47 · function

```
SwappyVk & swappy::SwappyVk::getInstance()
```

Границы Ctags · строки 47–50

```
48 Объявляет — static SwappyVk instance;
49 Возвращает instance
```

<a id="sym-1819775"></a>

## swappy::SwappyVk::~SwappyVk

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 52 · function

```
swappy::SwappyVk::~SwappyVk()
```

AST · строки 52–56

```
53 Если (pFunctionProvider)
54   Вызывает pFunctionProvider->close()
```

<a id="sym-1819776"></a>

## swappy::SwappyVk::swappyVkDetermineDeviceExtensions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 58 · prototype

```
void swappy::SwappyVk::swappyVkDetermineDeviceExtensions(VkPhysicalDevice physicalDevice,uint32_t availableExtensionCount,VkExtensionProperties * pAvailableExtensions,uint32_t * pRequiredExtensionCount,char ** pRequiredExtensions)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819749)

<a id="sym-1819777"></a>

## swappy::SwappyVk::SetQueueFamilyIndex

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 62 · prototype

```
void swappy::SwappyVk::SetQueueFamilyIndex(VkDevice device,VkQueue queue,uint32_t queueFamilyIndex)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819750)

<a id="sym-1819778"></a>

## swappy::SwappyVk::GetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 64 · prototype

```
bool swappy::SwappyVk::GetRefreshCycleDuration(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819751)

<a id="sym-1819779"></a>

## swappy::SwappyVk::SetWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 68 · prototype

```
void swappy::SwappyVk::SetWindow(VkDevice device,VkSwapchainKHR swapchain,ANativeWindow * window)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819752)

<a id="sym-1819780"></a>

## swappy::SwappyVk::SetSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 70 · prototype

```
void swappy::SwappyVk::SetSwapDuration(VkDevice device,VkSwapchainKHR swapchain,uint64_t swapNs)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819753)

<a id="sym-1819781"></a>

## swappy::SwappyVk::QueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 72 · prototype

```
VkResult swappy::SwappyVk::QueuePresent(VkQueue queue,const VkPresentInfoKHR * pPresentInfo)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819754)

<a id="sym-1819782"></a>

## swappy::SwappyVk::DestroySwapchain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 73 · prototype

```
void swappy::SwappyVk::DestroySwapchain(VkDevice device,VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819755)

<a id="sym-1819783"></a>

## swappy::SwappyVk::DestroyDevice

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 74 · prototype

```
void swappy::SwappyVk::DestroyDevice(VkDevice device)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819756)

<a id="sym-1819784"></a>

## swappy::SwappyVk::SetAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 76 · prototype

```
void swappy::SwappyVk::SetAutoSwapInterval(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819757)

<a id="sym-1819785"></a>

## swappy::SwappyVk::SetAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 77 · prototype

```
void swappy::SwappyVk::SetAutoPipelineMode(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819758)

<a id="sym-1819786"></a>

## swappy::SwappyVk::SetMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 78 · prototype

```
void swappy::SwappyVk::SetMaxAutoSwapDuration(std::chrono::nanoseconds maxDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819759)

<a id="sym-1819787"></a>

## swappy::SwappyVk::SetFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 79 · prototype

```
void swappy::SwappyVk::SetFenceTimeout(std::chrono::nanoseconds duration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819760)

<a id="sym-1819788"></a>

## swappy::SwappyVk::GetFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 80 · prototype

```
std::chrono::nanoseconds swappy::SwappyVk::GetFenceTimeout() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819761)

<a id="sym-1819789"></a>

## swappy::SwappyVk::GetSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 81 · prototype

```
std::chrono::nanoseconds swappy::SwappyVk::GetSwapInterval(VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819762)

<a id="sym-1819790"></a>

## swappy::SwappyVk::GetSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 82 · prototype

```
int swappy::SwappyVk::GetSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries,VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819765)

<a id="sym-1819791"></a>

## swappy::SwappyVk::addTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 86 · prototype

```
void swappy::SwappyVk::addTracer(const SwappyTracer * t)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819763)

<a id="sym-1819792"></a>

## swappy::SwappyVk::removeTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 87 · prototype

```
void swappy::SwappyVk::removeTracer(const SwappyTracer * t)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819764)

<a id="sym-1819793"></a>

## swappy::SwappyVk::SetFunctionProvider

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 89 · prototype

```
void swappy::SwappyVk::SetFunctionProvider(const SwappyVkFunctionProvider * pFunctionProvider)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819748)

<a id="sym-1819794"></a>

## swappy::SwappyVk::InitFunctions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 90 · prototype

```
bool swappy::SwappyVk::InitFunctions()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819747)

<a id="sym-1819795"></a>

## swappy::SwappyVk::IsEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 92 · prototype

```
bool swappy::SwappyVk::IsEnabled(VkSwapchainKHR swapchain,bool * isEnabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819766)

<a id="sym-1819796"></a>

## swappy::SwappyVk::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 95 · prototype

```
void swappy::SwappyVk::enableStats(VkSwapchainKHR swapchain,bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819767)

Комментарий исходника

```
Frame statistics.
```

<a id="sym-1819797"></a>

## swappy::SwappyVk::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 96 · prototype

```
void swappy::SwappyVk::getStats(VkSwapchainKHR swapchain,SwappyStats * swappyStats)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819768)

<a id="sym-1819798"></a>

## swappy::SwappyVk::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 97 · prototype

```
void swappy::SwappyVk::recordFrameStart(VkQueue queue,VkSwapchainKHR swapchain,uint32_t image)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819769)

<a id="sym-1819799"></a>

## swappy::SwappyVk::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 99 · prototype

```
void swappy::SwappyVk::clearStats(VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819770)

<a id="sym-1819800"></a>

## swappy::SwappyVk::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 101 · prototype

```
void swappy::SwappyVk::resetFramePacing(VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819771)

<a id="sym-1819801"></a>

## swappy::SwappyVk::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 102 · prototype

```
void swappy::SwappyVk::enableFramePacing(VkSwapchainKHR swapchain,bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819772)

<a id="sym-1819802"></a>

## swappy::SwappyVk::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 103 · prototype

```
void swappy::SwappyVk::enableBlockingWait(VkSwapchainKHR swapchain,bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819773)

<a id="sym-1819803"></a>

## swappy::SwappyVk::SwappyVk

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 119 · function

```
swappy::SwappyVk::SwappyVk()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1819804"></a>

## swappy::SwappyVk::SwappyVk

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 122 · prototype

```
swappy::SwappyVk::SwappyVk(SwappyVk const &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1819805"></a>

## swappy::SwappyVk::operator =

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 123 · prototype

```
void swappy::SwappyVk::operator =(SwappyVk const &)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1819806"></a>

## swappy::SwappyVk::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVk.h, строка 126 · prototype

```
std::list<SwappyTracer> tracer_list swappy::SwappyVk::GUARDED_BY(tracer_list_lock)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819807"></a>

## AllocatorWorkaround::Alloc

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 28 · function

```
VKAPI_ATTR void * AllocatorWorkaround::Alloc(void * UserData,size_t Size,size_t Alignment,VkSystemAllocationScope AllocScope)
```

Возвращает результат malloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает malloc(Size)
```

<a id="sym-1819808"></a>

## AllocatorWorkaround::Free

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 32 · function

```
VKAPI_ATTR void AllocatorWorkaround::Free(void * UserData,void * Mem)
```

Передаёт управление free с аргументами Mem. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает free(Mem)
```

<a id="sym-1819809"></a>

## AllocatorWorkaround::Realloc

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 36 · function

```
VKAPI_ATTR void * AllocatorWorkaround::Realloc(void * UserData,void * Original,size_t Size,size_t Alignment,VkSystemAllocationScope AllocScope)
```

Возвращает результат realloc с аргументами Original, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает realloc(Original, Size)
```

<a id="sym-1819810"></a>

## swappy::LoadVulkanFunctions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 73 · function

```
void swappy::LoadVulkanFunctions(const SwappyVkFunctionProvider * pFunctionProvider)
```

AST · строки 73–111

```
74 Если (vkCreateCommandPool == nullptr)
75   Записывает в vkCreateCommandPool значение reinterpret_cast<PFN_vkCreateCommandPool>( pFunctionProvider->getProcAddr("vkCreateCommandPool"))
77   Записывает в vkDestroyCommandPool значение reinterpret_cast<PFN_vkDestroyCommandPool>( pFunctionProvider->getProcAddr("vkDestroyCommandPool"))
79   Записывает в vkCreateFence значение reinterpret_cast<PFN_vkCreateFence>( pFunctionProvider->getProcAddr("vkCreateFence"))
81   Записывает в vkDestroyFence значение reinterpret_cast<PFN_vkDestroyFence>( pFunctionProvider->getProcAddr("vkDestroyFence"))
83   Записывает в vkWaitForFences значение reinterpret_cast<PFN_vkWaitForFences>( pFunctionProvider->getProcAddr("vkWaitForFences"))
85   Записывает в vkGetFenceStatus значение reinterpret_cast<PFN_vkGetFenceStatus>( pFunctionProvider->getProcAddr("vkGetFenceStatus"))
87   Записывает в vkResetFences значение reinterpret_cast<PFN_vkResetFences>( pFunctionProvider->getProcAddr("vkResetFences"))
89   Записывает в vkCreateSemaphore значение reinterpret_cast<PFN_vkCreateSemaphore>( pFunctionProvider->getProcAddr("vkCreateSemaphore"))
91   Записывает в vkDestroySemaphore значение reinterpret_cast<PFN_vkDestroySemaphore>( pFunctionProvider->getProcAddr("vkDestroySemaphore"))
93   Записывает в vkCreateEvent значение reinterpret_cast<PFN_vkCreateEvent>( pFunctionProvider->getProcAddr("vkCreateEvent"))
95   Записывает в vkDestroyEvent значение reinterpret_cast<PFN_vkDestroyEvent>( pFunctionProvider->getProcAddr("vkDestroyEvent"))
97   Записывает в vkCmdSetEvent значение reinterpret_cast<PFN_vkCmdSetEvent>( pFunctionProvider->getProcAddr("vkCmdSetEvent"))
99   Записывает в vkAllocateCommandBuffers значение reinterpret_cast<PFN_vkAllocateCommandBuffers>( pFunctionProvider->getProcAddr("vkAllocateCommandBuffers"))
102   Записывает в vkFreeCommandBuffers значение reinterpret_cast<PFN_vkFreeCommandBuffers>( pFunctionProvider->getProcAddr("vkFreeCommandBuffers"))
104   Записывает в vkBeginCommandBuffer значение reinterpret_cast<PFN_vkBeginCommandBuffer>( pFunctionProvider->getProcAddr("vkBeginCommandBuffer"))
106   Записывает в vkEndCommandBuffer значение reinterpret_cast<PFN_vkEndCommandBuffer>( pFunctionProvider->getProcAddr("vkEndCommandBuffer"))
108   Записывает в vkQueueSubmit значение reinterpret_cast<PFN_vkQueueSubmit>( pFunctionProvider->getProcAddr("vkQueueSubmit"))
```

<a id="sym-1819811"></a>

## swappy::SwappyVkBase::SwappyVkBase

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 113 · function

```
swappy::SwappyVkBase::SwappyVkBase(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,const SwappyVkFunctionProvider * pFunctionProvider)
```

AST · строки 113–136

```
116 Инициализирует — : mCommonBase(env, jactivity), mPhysicalDevice(physicalDevice), mDevice(device), mpFunctionProvider(pFunctionProvider), mInitialized(false), mEnabled(false)
122 Если (!mCommonBase.isValid())
123   Вызывает SWAPPY_LOGE("SwappyCommon could not initialize correctly.")
124   Завершает вызов без значения
127 Записывает в mpfnGetDeviceProcAddr значение reinterpret_cast<PFN_vkGetDeviceProcAddr>( mpFunctionProvider->getProcAddr("vkGetDeviceProcAddr"))
129 Записывает в mpfnQueuePresentKHR значение reinterpret_cast<PFN_vkQueuePresentKHR>( mpfnGetDeviceProcAddr(mDevice, "vkQueuePresentKHR"))
132 Вызывает initGoogExtension()
134 Записывает в mEnabled значение !gamesdk::GetSystemPropAsBool(SWAPPY_SYSTEM_PROP_KEY_DISABLE, false)
```

<a id="sym-1819812"></a>

## swappy::SwappyVkBase::initGoogExtension

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 138 · function

```
void swappy::SwappyVkBase::initGoogExtension()
```

AST с фрагментами · строки 138–148

```
139 Ветка препроцессора — #if (not defined ANDROID_NDK_VERSION) || ANDROID_NDK_VERSION >= 15
140   Записывает в mpfnGetRefreshCycleDurationGOOGLE значение reinterpret_cast<PFN_vkGetRefreshCycleDurationGOOGLE>( mpfnGetDeviceProcAddr(mDevice, "vkGetRefreshCycleDurationGOOGLE"))
143   Записывает в mpfnGetPastPresentationTimingGOOGLE значение reinterpret_cast<PFN_vkGetPastPresentationTimingGOOGLE>( mpfnGetDeviceProcAddr(mDevice, "vkGetPastPresentationTimingGOOGLE"))
```

<a id="sym-1819813"></a>

## swappy::SwappyVkBase::~SwappyVkBase

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 150 · function

```
swappy::SwappyVkBase::~SwappyVkBase()
```

Передаёт управление destroyVkSyncObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает destroyVkSyncObjects()
```

<a id="sym-1819814"></a>

## swappy::SwappyVkBase::doSetWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 152 · function

```
void swappy::SwappyVkBase::doSetWindow(ANativeWindow * window)
```

Передаёт управление mCommonBase.setANativeWindow с аргументами window. Сам вызов записан как отдельная инструкция.

AST · строки 152–154

```
153 Вызывает mCommonBase.setANativeWindow(window)
```

<a id="sym-1819815"></a>

## swappy::SwappyVkBase::doSetSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 156 · function

```
void swappy::SwappyVkBase::doSetSwapInterval(VkSwapchainKHR swapchain,uint64_t swapNs)
```

AST · строки 156–159

```
158 Вызывает Settings::getInstance()->setSwapDuration(swapNs)
```

<a id="sym-1819816"></a>

## swappy::SwappyVkBase::initializeVkSyncObjects

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 161 · function

```
VkResult swappy::SwappyVkBase::initializeVkSyncObjects(VkQueue queue,uint32_t queueFamilyIndex)
```

AST · строки 161–264

```
163 Если (mCommandPool.find(queue) != mCommandPool.end())
164   Возвращает VK_SUCCESS
167 Объявляет — VkSync sync;
169 Объявляет — const VkCommandPoolCreateInfo cmd_pool_info = { .sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, .pNext = NULL, .flags = 0, .queueFamilyIndex = queueFamilyIndex, };
176 Объявляет — VkResult res = vkCreateCommandPool( mDevice, &cmd_pool_info, &AllocatorWorkaround::AllocationCallbacks, &mCommandPool[queue]);
179 Если (res)
180   Вызывает SWAPPY_LOGE("vkCreateCommandPool failed %d", res)
181   Возвращает res
183 Объявляет — const VkCommandBufferAllocateInfo present_cmd_info = { .sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, .pNext = NULL, .commandPool = mCommandPool[queue], .level = VK_COMMAND_BUFFER_LEVEL_PRIMARY, .commandBufferCount = 1, };
191 Цикл — for (int i = 0; i < MAX_PENDING_FENCES; i++)
192   Объявляет — VkFenceCreateInfo fence_ci = { .sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO, .pNext = NULL, .flags = VK_FENCE_CREATE_SIGNALED_BIT};
196   Записывает в res значение vkCreateFence(mDevice, &fence_ci, NULL, &sync.fence)
197   Если (res)
198     Вызывает SWAPPY_LOGE("failed to create fence: %d", res)
199     Возвращает res
202   Объявляет — VkSemaphoreCreateInfo semaphore_ci = { .sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO, .pNext = NULL, .flags = 0};
206   Записывает в res значение vkCreateSemaphore(mDevice, &semaphore_ci, NULL, &sync.semaphore)
207   Если (res)
208     Вызывает SWAPPY_LOGE("failed to create semaphore: %d", res)
209     Возвращает res
212   Записывает в res значение vkAllocateCommandBuffers(mDevice, &present_cmd_info, &sync.command)
214   Если (res)
215     Вызывает SWAPPY_LOGE("vkAllocateCommandBuffers failed %d", res)
216     Возвращает res
219   Объявляет — const VkCommandBufferBeginInfo cmd_buf_info = { .sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, .pNext = NULL, .flags = VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT, .pInheritanceInfo = NULL, };
225   Записывает в res значение vkBeginCommandBuffer(sync.command, &cmd_buf_info)
226   Если (res)
227     Вызывает SWAPPY_LOGE("vkAllocateCommandBuffers failed %d", res)
228     Возвращает res
231   Объявляет — VkEventCreateInfo event_info = { .sType = VK_STRUCTURE_TYPE_EVENT_CREATE_INFO, .pNext = NULL, .flags = 0, };
236   Записывает в res значение vkCreateEvent(mDevice, &event_info, NULL, &sync.event)
237   Если (res)
238     Вызывает SWAPPY_LOGE("vkCreateEvent failed %d", res)
239     Возвращает res
242   Вызывает vkCmdSetEvent(sync.command, sync.event, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT)
245   Записывает в res значение vkEndCommandBuffer(sync.command)
246   Если (res)
247     Вызывает SWAPPY_LOGE("vkCreateEvent failed %d", res)
248     Возвращает res
251   Вызывает mFreeSyncPool[queue].push_back(sync)
255 Объявляет — auto emplaceResult = mThreads.emplace(queue, std::make_unique<ThreadContext>(queue));
257 Объявляет — auto& threadContext = emplaceResult.first->second;
260 Объявляет — std::lock_guard<std::mutex> lock(threadContext->lock);
261 Записывает в threadContext->thread значение Thread([&]() { waitForFenceThreadMain(*threadContext); })
263 Возвращает VK_SUCCESS
```

<a id="sym-1819817"></a>

## swappy::SwappyVkBase::initializeVkSyncObjects::__anon2c4ce7360102

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 262 · function

```
swappy::SwappyVkBase::initializeVkSyncObjects::__anon2c4ce7360102()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [&]
262 Вызывает waitForFenceThreadMain(*threadContext)
```

<a id="sym-1819818"></a>

## swappy::SwappyVkBase::destroyVkSyncObjects

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 266 · function

```
void swappy::SwappyVkBase::destroyVkSyncObjects()
```

AST · строки 266–316

```
268 Цикл — for (auto it = mThreads.begin(); it != mThreads.end(); it++)
270   Объявляет — std::lock_guard<std::mutex> lock(it->second->lock);
271   Записывает в it->second->running значение false
272   Вызывает it->second->condition.notify_one()
274   Вызывает it->second->thread.join()
278 Цикл — for (auto it = mWaitingSyncs.begin(); it != mWaitingSyncs.end(); it++)
279   Объявляет — auto queue = it->first;
280   Объявляет — auto syncList = it->second;
281   Цикл с условием — while (syncList.size() > 0)
282     Объявляет — VkSync sync = syncList.front();
283     Вызывает syncList.pop_front()
284     Вызывает vkWaitForFences(mDevice, 1, &sync.fence, VK_TRUE, UINT64_MAX)
285     Вызывает mSignaledSyncs[queue].push_back(sync)
290 Цикл — for (auto it = mSignaledSyncs.begin(); it != mSignaledSyncs.end(); it++)
291   Объявляет — auto queue = it->first;
292   Вызывает reclaimSignaledFences(queue)
296 Цикл — for (auto it = mFreeSyncPool.begin(); it != mFreeSyncPool.end(); it++)
297   Объявляет — auto syncList = it->second;
298   Цикл с условием — while (syncList.size() > 0)
299     Объявляет — VkSync sync = syncList.front();
300     Вызывает syncList.pop_front()
301     Вызывает vkFreeCommandBuffers(mDevice, mCommandPool[it->first], 1, &sync.command)
303     Вызывает vkDestroyEvent(mDevice, sync.event, NULL)
304     Вызывает vkDestroySemaphore(mDevice, sync.semaphore, NULL)
305     Вызывает vkResetFences(mDevice, 1, &sync.fence)
306     Вызывает vkDestroyFence(mDevice, sync.fence, NULL)
311 Цикл — for (auto it = mCommandPool.begin(); it != mCommandPool.end(); it++)
312   Объявляет — auto commandPool = it->second;
313   Вызывает vkDestroyCommandPool(mDevice, commandPool, &AllocatorWorkaround::AllocationCallbacks)
```

<a id="sym-1819819"></a>

## swappy::SwappyVkBase::reclaimSignaledFences

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 318 · function

```
void swappy::SwappyVkBase::reclaimSignaledFences(VkQueue queue)
```

AST · строки 318–325

```
319 Объявляет — std::lock_guard<std::mutex> lock(mThreads[queue]->lock);
320 Цикл с условием — while (!mSignaledSyncs[queue].empty())
321   Объявляет — VkSync sync = mSignaledSyncs[queue].front();
322   Вызывает mSignaledSyncs[queue].pop_front()
323   Вызывает mFreeSyncPool[queue].push_back(sync)
```

<a id="sym-1819820"></a>

## swappy::SwappyVkBase::lastFrameIsCompleted

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 327 · function

```
bool swappy::SwappyVkBase::lastFrameIsCompleted(VkQueue queue)
```

AST · строки 327–338

```
328 Объявляет — auto pipelineMode = mCommonBase.getCurrentPipelineMode();
329 Объявляет — std::lock_guard<std::mutex> lock(mThreads[queue]->lock);
330 Если (pipelineMode == SwappyCommon::PipelineMode::On)
332   Возвращает mWaitingSyncs[queue].size() < 2
337 Возвращает mWaitingSyncs[queue].empty()
```

<a id="sym-1819821"></a>

## swappy::SwappyVkBase::injectFence

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 340 · function

```
VkResult swappy::SwappyVkBase::injectFence(VkQueue queue,const VkPresentInfoKHR * pPresentInfo,VkSemaphore * pSemaphore)
```

AST · строки 340–380

```
343 Вызывает reclaimSignaledFences(queue)
347 Если (mFreeSyncPool[queue].empty() || vkGetFenceStatus(mDevice, mFreeSyncPool[queue].front().fence) != VK_SUCCESS)
350   Записывает в *pSemaphore значение VK_NULL_HANDLE
351   Возвращает VK_SUCCESS
354 Объявляет — VkSync sync = mFreeSyncPool[queue].front();
355 Вызывает mFreeSyncPool[queue].pop_front()
357 Вызывает vkResetFences(mDevice, 1, &sync.fence)
359 Объявляет — VkPipelineStageFlags pipe_stage_flags;
360 Объявляет — VkSubmitInfo submit_info;
361 Записывает в submit_info.sType значение VK_STRUCTURE_TYPE_SUBMIT_INFO
362 Записывает в submit_info.pNext значение NULL
363 Записывает в submit_info.pWaitDstStageMask значение &pipe_stage_flags
364 Записывает в pipe_stage_flags значение VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
365 Записывает в submit_info.waitSemaphoreCount значение pPresentInfo->waitSemaphoreCount
366 Записывает в submit_info.pWaitSemaphores значение pPresentInfo->pWaitSemaphores
367 Записывает в submit_info.commandBufferCount значение 1
368 Записывает в submit_info.pCommandBuffers значение &sync.command
369 Записывает в submit_info.signalSemaphoreCount значение 1
370 Записывает в submit_info.pSignalSemaphores значение &sync.semaphore
371 Объявляет — VkResult res = vkQueueSubmit(queue, 1, &submit_info, sync.fence);
372 Записывает в *pSemaphore значение sync.semaphore
374 Объявляет — std::lock_guard<std::mutex> lock(mThreads[queue]->lock);
375 Вызывает mWaitingSyncs[queue].push_back(sync)
376 Записывает в mThreads[queue]->hasPendingWork значение true
377 Вызывает mThreads[queue]->condition.notify_all()
379 Возвращает res
```

<a id="sym-1819822"></a>

## swappy::SwappyVkBase::setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 382 · function

```
void swappy::SwappyVkBase::setAutoSwapInterval(bool enabled)
```

Передаёт управление mCommonBase.setAutoSwapInterval с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 382–384

```
383 Вызывает mCommonBase.setAutoSwapInterval(enabled)
```

<a id="sym-1819823"></a>

## swappy::SwappyVkBase::setMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 386 · function

```
void swappy::SwappyVkBase::setMaxAutoSwapDuration(std::chrono::nanoseconds swapMaxNS)
```

Передаёт управление mCommonBase.setMaxAutoSwapDuration с аргументами swapMaxNS. Сам вызов записан как отдельная инструкция.

AST · строки 386–388

```
387 Вызывает mCommonBase.setMaxAutoSwapDuration(swapMaxNS)
```

<a id="sym-1819824"></a>

## swappy::SwappyVkBase::setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 390 · function

```
void swappy::SwappyVkBase::setAutoPipelineMode(bool enabled)
```

Передаёт управление mCommonBase.setAutoPipelineMode с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 390–392

```
391 Вызывает mCommonBase.setAutoPipelineMode(enabled)
```

<a id="sym-1819825"></a>

## swappy::SwappyVkBase::waitForFenceThreadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 394 · function

```
void swappy::SwappyVkBase::waitForFenceThreadMain(ThreadContext & thread)
```

AST с фрагментами · строки 394–440

```
395 Цикл с условием — while (true)
396   Объявляет — bool waitingSyncsEmpty;
398   Объявляет — std::lock_guard<std::mutex> lock(thread.lock);
400   Вызывает thread.condition.wait(thread.lock, [&]() REQUIRES(thread.lock) { return thread.hasPendingWork || !thread.running; })
404   Записывает в thread.hasPendingWork значение false
406   Если (!thread.running)
407     Выходит из ближайшего цикла или switch — break;
410   Записывает в waitingSyncsEmpty значение mWaitingSyncs[thread.queue].empty()
413   Цикл с условием — while (!waitingSyncsEmpty)
414     Объявляет — VkSync sync;
416     Объявляет — std::lock_guard<std::mutex> lock(thread.lock);
417     Записывает в sync значение mWaitingSyncs[thread.queue].front()
420     Объявляет — gamesdk::ScopedTrace tracer("Swappy: GPU frame time");
421     Объявляет — const auto startTime = std::chrono::steady_clock::now();
422     Объявляет — VkResult result = vkWaitForFences(mDevice, 1, &sync.fence, VK_TRUE, mCommonBase.getFenceTimeout().count());
425     Если (result)
426       Вызывает SWAPPY_LOGW_ONCE("Failed to wait for fence %d", result)
428     Записывает в mLastFenceTime значение std::chrono::steady_clock::now() - startTime
432     Объявляет — std::lock_guard<std::mutex> lock(thread.lock);
433     Вызывает mWaitingSyncs[thread.queue].pop_front()
435     Вызывает mSignaledSyncs[thread.queue].push_back(sync)
436     Записывает в waitingSyncsEmpty значение mWaitingSyncs[thread.queue].empty()
```

<a id="sym-1819826"></a>

## swappy::SwappyVkBase::getLastFenceTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 442 · function

```
std::chrono::nanoseconds swappy::SwappyVkBase::getLastFenceTime(VkQueue queue)
```

AST · строки 442–444

```
443 Возвращает mLastFenceTime
```

<a id="sym-1819827"></a>

## swappy::SwappyVkBase::setFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 446 · function

```
void swappy::SwappyVkBase::setFenceTimeout(std::chrono::nanoseconds duration)
```

Передаёт управление mCommonBase.setFenceTimeout с аргументами duration. Сам вызов записан как отдельная инструкция.

AST · строки 446–448

```
447 Вызывает mCommonBase.setFenceTimeout(duration)
```

<a id="sym-1819828"></a>

## swappy::SwappyVkBase::getFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 450 · function

```
std::chrono::nanoseconds swappy::SwappyVkBase::getFenceTimeout() const
```

Возвращает результат mCommonBase.getFenceTimeout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает mCommonBase.getFenceTimeout()
```

<a id="sym-1819829"></a>

## swappy::SwappyVkBase::getSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 454 · function

```
std::chrono::nanoseconds swappy::SwappyVkBase::getSwapInterval()
```

Возвращает результат mCommonBase.getSwapDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–456

```
455 Возвращает mCommonBase.getSwapDuration()
```

<a id="sym-1819830"></a>

## swappy::SwappyVkBase::addTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 458 · function

```
void swappy::SwappyVkBase::addTracer(const SwappyTracer * tracer)
```

Передаёт управление mCommonBase.addTracerCallbacks с аргументами *tracer. Сам вызов записан как отдельная инструкция.

AST · строки 458–460

```
459 Вызывает mCommonBase.addTracerCallbacks(*tracer)
```

<a id="sym-1819831"></a>

## swappy::SwappyVkBase::removeTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 462 · function

```
void swappy::SwappyVkBase::removeTracer(const SwappyTracer * tracer)
```

Передаёт управление mCommonBase.removeTracerCallbacks с аргументами *tracer. Сам вызов записан как отдельная инструкция.

AST · строки 462–464

```
463 Вызывает mCommonBase.removeTracerCallbacks(*tracer)
```

<a id="sym-1819832"></a>

## swappy::SwappyVkBase::getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 466 · function

```
int swappy::SwappyVkBase::getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

Возвращает результат mCommonBase.getSupportedRefreshPeriodsNS с аргументами out_refreshrates, allocated_entries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–470

```
468 Возвращает mCommonBase.getSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries)
```

<a id="sym-1819833"></a>

## swappy::SwappyVkBase::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 472 · function

```
void swappy::SwappyVkBase::resetFramePacing()
```

Передаёт управление mCommonBase.resetFramePacing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 472–472

```
472 Вызывает mCommonBase.resetFramePacing()
```

<a id="sym-1819834"></a>

## swappy::SwappyVkBase::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 474 · function

```
void swappy::SwappyVkBase::enableFramePacing(bool enable)
```

Передаёт управление mCommonBase.enableFramePacing с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 474–476

```
475 Вызывает mCommonBase.enableFramePacing(enable)
```

<a id="sym-1819835"></a>

## swappy::SwappyVkBase::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.cpp, строка 478 · function

```
void swappy::SwappyVkBase::enableBlockingWait(bool enable)
```

Передаёт управление mCommonBase.enableBlockingWait с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 478–480

```
479 Вызывает mCommonBase.enableBlockingWait(enable)
```

<a id="sym-1819836"></a>

## swappy::LoadVulkanFunctions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 106 · prototype

```
void swappy::LoadVulkanFunctions(const SwappyVkFunctionProvider * pFunctionProvider)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819810)

<a id="sym-1819837"></a>

## swappy::SwappyVkBase::SwappyVkBase

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 110 · prototype

```
swappy::SwappyVkBase::SwappyVkBase(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,const SwappyVkFunctionProvider * pFunctionProvider)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819811)

<a id="sym-1819838"></a>

## swappy::SwappyVkBase::~SwappyVkBase

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 114 · prototype

```
swappy::SwappyVkBase::~SwappyVkBase()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819813)

<a id="sym-1819839"></a>

## swappy::SwappyVkBase::doGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 116 · prototype

```
bool swappy::SwappyVkBase::doGetRefreshCycleDuration(VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819840"></a>

## swappy::SwappyVkBase::doQueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 119 · prototype

```
VkResult swappy::SwappyVkBase::doQueuePresent(VkQueue queue,uint32_t queueFamilyIndex,const VkPresentInfoKHR * pPresentInfo)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819841"></a>

## swappy::SwappyVkBase::doSetWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 122 · prototype

```
void swappy::SwappyVkBase::doSetWindow(ANativeWindow * window)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819814)

<a id="sym-1819842"></a>

## swappy::SwappyVkBase::doSetSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 123 · prototype

```
void swappy::SwappyVkBase::doSetSwapInterval(VkSwapchainKHR swapchain,uint64_t swapNs)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819815)

<a id="sym-1819843"></a>

## swappy::SwappyVkBase::injectFence

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 125 · prototype

```
VkResult swappy::SwappyVkBase::injectFence(VkQueue queue,const VkPresentInfoKHR * pPresentInfo,VkSemaphore * pSemaphore)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819821)

<a id="sym-1819844"></a>

## swappy::SwappyVkBase::isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 128 · function

```
bool swappy::SwappyVkBase::isEnabled()
```

AST · строки 128–128

```
128 Возвращает mEnabled
```

<a id="sym-1819845"></a>

## swappy::SwappyVkBase::setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 130 · prototype

```
void swappy::SwappyVkBase::setAutoSwapInterval(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819822)

<a id="sym-1819846"></a>

## swappy::SwappyVkBase::setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 131 · prototype

```
void swappy::SwappyVkBase::setAutoPipelineMode(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819824)

<a id="sym-1819847"></a>

## swappy::SwappyVkBase::setMaxAutoSwapDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 133 · prototype

```
void swappy::SwappyVkBase::setMaxAutoSwapDuration(std::chrono::nanoseconds swapMaxNS)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819823)

<a id="sym-1819848"></a>

## swappy::SwappyVkBase::setFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 135 · prototype

```
void swappy::SwappyVkBase::setFenceTimeout(std::chrono::nanoseconds duration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819827)

<a id="sym-1819849"></a>

## swappy::SwappyVkBase::getFenceTimeout

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 136 · prototype

```
std::chrono::nanoseconds swappy::SwappyVkBase::getFenceTimeout() const
```

[Разбор связанной реализации](symbols-1820.md#sym-1819828)

<a id="sym-1819850"></a>

## swappy::SwappyVkBase::getSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 137 · prototype

```
std::chrono::nanoseconds swappy::SwappyVkBase::getSwapInterval()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819829)

<a id="sym-1819851"></a>

## swappy::SwappyVkBase::addTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 139 · prototype

```
void swappy::SwappyVkBase::addTracer(const SwappyTracer * tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819830)

<a id="sym-1819852"></a>

## swappy::SwappyVkBase::removeTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 140 · prototype

```
void swappy::SwappyVkBase::removeTracer(const SwappyTracer * tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819831)

<a id="sym-1819853"></a>

## swappy::SwappyVkBase::getDevice

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 142 · function

```
VkDevice swappy::SwappyVkBase::getDevice() const
```

AST · строки 142–142

```
142 Возвращает mDevice
```

<a id="sym-1819854"></a>

## swappy::SwappyVkBase::getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 144 · prototype

```
int swappy::SwappyVkBase::getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819832)

<a id="sym-1819855"></a>

## swappy::SwappyVkBase::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 147 · prototype

```
void swappy::SwappyVkBase::enableStats(bool enabled)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819856"></a>

## swappy::SwappyVkBase::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 148 · prototype

```
void swappy::SwappyVkBase::getStats(SwappyStats * swappyStats)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819857"></a>

## swappy::SwappyVkBase::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 149 · prototype

```
void swappy::SwappyVkBase::recordFrameStart(VkQueue queue,uint32_t image)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819858"></a>

## swappy::SwappyVkBase::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 150 · prototype

```
void swappy::SwappyVkBase::clearStats()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1819859"></a>

## swappy::SwappyVkBase::resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 152 · prototype

```
void swappy::SwappyVkBase::resetFramePacing()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819833)

<a id="sym-1819860"></a>

## swappy::SwappyVkBase::enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 153 · prototype

```
void swappy::SwappyVkBase::enableFramePacing(bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819834)

<a id="sym-1819861"></a>

## swappy::SwappyVkBase::enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 154 · prototype

```
void swappy::SwappyVkBase::enableBlockingWait(bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819835)

<a id="sym-1819862"></a>

## swappy::SwappyVkBase::ThreadContext::ThreadContext

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 165 · function

```
swappy::SwappyVkBase::ThreadContext::ThreadContext(VkQueue queue)
```

AST · строки 165–165

```
165 Инициализирует — : queue(queue)
165 Пустое тело функции.
```

<a id="sym-1819863"></a>

## swappy::SwappyVkBase::ThreadContext::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 168 · prototype

```
bool running swappy::SwappyVkBase::ThreadContext::GUARDED_BY(lock)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819864"></a>

## swappy::SwappyVkBase::ThreadContext::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 169 · prototype

```
bool hasPendingWork swappy::SwappyVkBase::ThreadContext::GUARDED_BY(lock)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819865"></a>

## swappy::SwappyVkBase::ThreadContext::GUARDED_BY

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 172 · prototype

```
VkQueue queue swappy::SwappyVkBase::ThreadContext::GUARDED_BY(lock)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1819866"></a>

## swappy::SwappyVkBase::initGoogExtension

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 209 · prototype

```
void swappy::SwappyVkBase::initGoogExtension()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819812)

<a id="sym-1819867"></a>

## swappy::SwappyVkBase::initializeVkSyncObjects

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 210 · prototype

```
VkResult swappy::SwappyVkBase::initializeVkSyncObjects(VkQueue queue,uint32_t queueFamilyIndex)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819816)

<a id="sym-1819868"></a>

## swappy::SwappyVkBase::destroyVkSyncObjects

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 211 · prototype

```
void swappy::SwappyVkBase::destroyVkSyncObjects()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819818)

<a id="sym-1819869"></a>

## swappy::SwappyVkBase::reclaimSignaledFences

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 212 · prototype

```
void swappy::SwappyVkBase::reclaimSignaledFences(VkQueue queue)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819819)

<a id="sym-1819870"></a>

## swappy::SwappyVkBase::lastFrameIsCompleted

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 213 · prototype

```
bool swappy::SwappyVkBase::lastFrameIsCompleted(VkQueue queue)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819820)

<a id="sym-1819871"></a>

## swappy::SwappyVkBase::getLastFenceTime

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 214 · prototype

```
std::chrono::nanoseconds swappy::SwappyVkBase::getLastFenceTime(VkQueue queue)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819826)

<a id="sym-1819872"></a>

## swappy::SwappyVkBase::waitForFenceThreadMain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkBase.h, строка 215 · prototype

```
void swappy::SwappyVkBase::waitForFenceThreadMain(ThreadContext & thread)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819825)

<a id="sym-1819873"></a>

## swappy::SwappyVkFallback::SwappyVkFallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 24 · function

```
swappy::SwappyVkFallback::SwappyVkFallback(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,const SwappyVkFunctionProvider * provider)
```

AST · строки 24–28

```
28 Инициализирует — : SwappyVkBase(env, jactivity, physicalDevice, device, provider)
28 Пустое тело функции.
```

<a id="sym-1819874"></a>

## swappy::SwappyVkFallback::doGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 30 · function

```
bool swappy::SwappyVkFallback::doGetRefreshCycleDuration(VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

AST с фрагментами · строки 30–48

```
32 Если (!isEnabled())
33   Вызывает SWAPPY_LOGE("Swappy is disabled.")
34   Возвращает false
38 Вызывает mCommonBase.setAutoPipelineMode(false)
40 Записывает в *pRefreshDuration значение mCommonBase.getRefreshPeriod().count()
43 Объявляет — [[maybe_unused]] double refreshRate = 1000000000.0 / *pRefreshDuration;
44 Вызывает SWAPPY_LOGI("Returning refresh duration of %" PRIu64 " nsec (approx %f Hz)", *pRefreshDuration, refreshRate)
47 Возвращает true
```

<a id="sym-1819875"></a>

## swappy::SwappyVkFallback::doQueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 50 · function

```
VkResult swappy::SwappyVkFallback::doQueuePresent(VkQueue queue,uint32_t queueFamilyIndex,const VkPresentInfoKHR * pPresentInfo)
```

AST · строки 50–102

```
53 Если (!isEnabled())
54   Вызывает SWAPPY_LOGE("Swappy is disabled.")
55   Возвращает VK_ERROR_INITIALIZATION_FAILED
58 Объявляет — VkResult result = initializeVkSyncObjects(queue, queueFamilyIndex);
59 Если (result)
60   Возвращает result
63 Объявляет — const SwappyCommon::SwapHandlers handlers = { .lastFrameIsComplete = std::bind(&SwappyVkFallback::lastFrameIsCompleted, this, queue), .getPrevFrameGpuTime = std::bind(&SwappyVkFallback::getLastFenceTime, this, queue), };
72 Объявляет — VkSemaphore semaphore;
73 Записывает в result значение injectFence(queue, pPresentInfo, &semaphore)
74 Если (result)
75   Вызывает SWAPPY_LOGE("Failed to vkQueueSubmit %d", result)
76   Возвращает result
79 Объявляет — uint32_t waitSemaphoreCount;
80 Объявляет — const VkSemaphore* pWaitSemaphores;
81 Если (semaphore != VK_NULL_HANDLE)
82   Записывает в waitSemaphoreCount значение 1
83   Записывает в pWaitSemaphores значение &semaphore
84 Иначе
85   Записывает в waitSemaphoreCount значение pPresentInfo->waitSemaphoreCount
86   Записывает в pWaitSemaphores значение pPresentInfo->pWaitSemaphores
89 Вызывает mCommonBase.onPreSwap(handlers)
91 Объявляет — VkPresentInfoKHR replacementPresentInfo = { pPresentInfo->sType, nullptr, waitSemaphoreCount, pWaitSemaphores, pPresentInfo->swapchainCount, pPresentInfo->pSwapchains, pPresentInfo->pImageIndices, pPresentInfo->pResults};
97 Записывает в result значение mpfnQueuePresentKHR(queue, &replacementPresentInfo)
99 Вызывает mCommonBase.onPostSwap(handlers)
101 Возвращает result
```

<a id="sym-1819876"></a>

## swappy::SwappyVkFallback::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 104 · function

```
void swappy::SwappyVkFallback::enableStats(bool enabled)
```

Передаёт управление SWAPPY_LOGE с аргументами "Frame Statistics Unsupported - API ignored". Сам вызов записан как отдельная инструкция.

AST · строки 104–106

```
105 Вызывает SWAPPY_LOGE("Frame Statistics Unsupported - API ignored")
```

<a id="sym-1819877"></a>

## swappy::SwappyVkFallback::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 108 · function

```
void swappy::SwappyVkFallback::getStats(SwappyStats * swappyStats)
```

Передаёт управление SWAPPY_LOGE с аргументами "Frame Statistics Unsupported - API ignored". Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает SWAPPY_LOGE("Frame Statistics Unsupported - API ignored")
```

<a id="sym-1819878"></a>

## swappy::SwappyVkFallback::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 112 · function

```
void swappy::SwappyVkFallback::recordFrameStart(VkQueue queue,uint32_t image)
```

Передаёт управление SWAPPY_LOGE с аргументами "Frame Statistics Unsupported - API ignored". Сам вызов записан как отдельная инструкция.

AST · строки 112–114

```
113 Вызывает SWAPPY_LOGE("Frame Statistics Unsupported - API ignored")
```

<a id="sym-1819879"></a>

## swappy::SwappyVkFallback::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.cpp, строка 116 · function

```
void swappy::SwappyVkFallback::clearStats()
```

Передаёт управление SWAPPY_LOGE с аргументами "Frame Statistics Unsupported - API ignored". Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает SWAPPY_LOGE("Frame Statistics Unsupported - API ignored")
```

<a id="sym-1819880"></a>

## swappy::SwappyVkFallback::SwappyVkFallback

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 32 · prototype

```
swappy::SwappyVkFallback::SwappyVkFallback(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,const SwappyVkFunctionProvider * provider)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819873)

<a id="sym-1819881"></a>

## swappy::SwappyVkFallback::doGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 36 · prototype

```
bool swappy::SwappyVkFallback::doGetRefreshCycleDuration(VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819874)

<a id="sym-1819882"></a>

## swappy::SwappyVkFallback::doQueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 39 · prototype

```
VkResult swappy::SwappyVkFallback::doQueuePresent(VkQueue queue,uint32_t queueFamilyIndex,const VkPresentInfoKHR * pPresentInfo)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819875)

<a id="sym-1819883"></a>

## swappy::SwappyVkFallback::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 43 · prototype

```
void swappy::SwappyVkFallback::enableStats(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819876)

<a id="sym-1819884"></a>

## swappy::SwappyVkFallback::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 44 · prototype

```
void swappy::SwappyVkFallback::recordFrameStart(VkQueue queue,uint32_t image)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819878)

<a id="sym-1819885"></a>

## swappy::SwappyVkFallback::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 45 · prototype

```
void swappy::SwappyVkFallback::getStats(SwappyStats * swappyStats)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819877)

<a id="sym-1819886"></a>

## swappy::SwappyVkFallback::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkFallback.h, строка 46 · prototype

```
void swappy::SwappyVkFallback::clearStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819879)

<a id="sym-1819887"></a>

## swappy::SwappyVkGoogleDisplayTiming::SwappyVkGoogleDisplayTiming

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 28 · function

```
swappy::SwappyVkGoogleDisplayTiming::SwappyVkGoogleDisplayTiming(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,const SwappyVkFunctionProvider * provider)
```

AST · строки 28–33

```
31 Инициализирует — : SwappyVkBase(env, jactivity, physicalDevice, device, provider)
32 Вызывает mPendingFrames.reserve(MAX_FRAME_LAG + 1)
```

<a id="sym-1819888"></a>

## swappy::SwappyVkGoogleDisplayTiming::doGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 35 · function

```
bool swappy::SwappyVkGoogleDisplayTiming::doGetRefreshCycleDuration(VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

AST с фрагментами · строки 35–59

```
37 Если (!isEnabled())
38   Вызывает SWAPPY_LOGE("Swappy is disabled.")
39   Возвращает false
42 Объявляет — VkRefreshCycleDurationGOOGLE refreshCycleDuration;
43 Объявляет — VkResult res = mpfnGetRefreshCycleDurationGOOGLE(mDevice, swapchain, &refreshCycleDuration);
45 Если (res != VK_SUCCESS)
46   Вызывает SWAPPY_LOGE("mpfnGetRefreshCycleDurationGOOGLE failed %d", res)
47   Возвращает false
50 Записывает в *pRefreshDuration значение mCommonBase.getRefreshPeriod().count()
53 Объявляет — [[maybe_unused]] double refreshRate = 1000000000.0 / *pRefreshDuration;
54 Вызывает SWAPPY_LOGI("Returning refresh duration of %" PRIu64 " nsec (approx %f Hz)", *pRefreshDuration, refreshRate)
57 Записывает в mSwapchain значение swapchain
58 Возвращает true
```

<a id="sym-1819889"></a>

## swappy::SwappyVkGoogleDisplayTiming::doQueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 61 · function

```
VkResult swappy::SwappyVkGoogleDisplayTiming::doQueuePresent(VkQueue queue,uint32_t queueFamilyIndex,const VkPresentInfoKHR * pPresentInfo)
```

AST · строки 61–130

```
64 Если (!isEnabled())
65   Вызывает SWAPPY_LOGE("Swappy is disabled.")
66   Возвращает VK_ERROR_INITIALIZATION_FAILED
69 Объявляет — VkResult res = initializeVkSyncObjects(queue, queueFamilyIndex);
70 Если (res)
71   Возвращает res
74 Объявляет — const SwappyCommon::SwapHandlers handlers = { .lastFrameIsComplete = std::bind( &SwappyVkGoogleDisplayTiming::lastFrameIsCompleted, this, queue), .getPrevFrameGpuTime = std::bind( &SwappyVkGoogleDisplayTiming::getLastFenceTime, this, queue), };
81 Объявляет — VkSemaphore semaphore;
82 Записывает в res значение injectFence(queue, pPresentInfo, &semaphore)
83 Если (res)
84   Вызывает SWAPPY_LOGE("Failed to vkQueueSubmit %d", res)
85   Возвращает res
88 Объявляет — uint32_t waitSemaphoreCount;
89 Объявляет — const VkSemaphore* pWaitSemaphores;
90 Если (semaphore != VK_NULL_HANDLE)
91   Записывает в waitSemaphoreCount значение 1
92   Записывает в pWaitSemaphores значение &semaphore
93 Иначе
94   Записывает в waitSemaphoreCount значение pPresentInfo->waitSemaphoreCount
95   Записывает в pWaitSemaphores значение pPresentInfo->pWaitSemaphores
98 Вызывает mCommonBase.onPreSwap(handlers)
100 Объявляет — VkPresentTimeGOOGLE pPresentTimes[pPresentInfo->swapchainCount];
101 Объявляет — VkPresentInfoKHR replacementPresentInfo;
102 Объявляет — VkPresentTimesInfoGOOGLE presentTimesInfo;
105 Объявляет — uint64_t desiredPresentTime = mCommonBase.needToSetPresentationTime() ? mCommonBase.getPresentationTime().time_since_epoch().count() : 0;
109 Цикл — for (uint32_t i = 0; i < pPresentInfo->swapchainCount; i++)
110   Записывает в pPresentTimes[i].presentID значение mPresentID
111   Записывает в pPresentTimes[i].desiredPresentTime значение desiredPresentTime
114 Записывает в presentTimesInfo значение {VK_STRUCTURE_TYPE_PRESENT_TIMES_INFO_GOOGLE, pPresentInfo->pNext, pPresentInfo->swapchainCount, pPresentTimes}
118 Записывает в replacementPresentInfo значение { pPresentInfo->sType, &presentTimesInfo, waitSemaphoreCount, pWaitSemaphores, pPresentInfo->swapchainCount, pPresentInfo->pSwapchains, pPresentInfo->pImageIndices, pPresentInfo->pResults}
124 Операция — mPresentID++
126 Записывает в res значение mpfnQueuePresentKHR(queue, &replacementPresentInfo)
127 Вызывает mCommonBase.onPostSwap(handlers)
129 Возвращает res
```

<a id="sym-1819890"></a>

## swappy::SwappyVkGoogleDisplayTiming::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 132 · function

```
void swappy::SwappyVkGoogleDisplayTiming::enableStats(bool enabled)
```

Передаёт управление mFrameStatisticsCommon.enableStats с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 132–134

```
133 Вызывает mFrameStatisticsCommon.enableStats(enabled)
```

<a id="sym-1819891"></a>

## swappy::SwappyVkGoogleDisplayTiming::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 136 · function

```
void swappy::SwappyVkGoogleDisplayTiming::recordFrameStart(VkQueue queue,uint32_t image)
```

AST · строки 136–207

```
138 Объявляет — uint64_t frameStartTime = static_cast<uint64_t>( std::chrono::steady_clock::now().time_since_epoch().count());
140 Вызывает mPendingFrames.push_back({mPresentID, frameStartTime})
146 Если (mPendingFrames.size() < MIN_FRAME_LAG)
146   Завершает вызов без значения
167 Объявляет — uint32_t pastTimingsCount = MAX_FRAME_LAG;
168 Объявляет — VkResult result = mpfnGetPastPresentationTimingGOOGLE( mDevice, mSwapchain, &pastTimingsCount, &mPastTimes[0]);
171 Если (result == VK_INCOMPLETE)
172   Вызывает SWAPPY_LOGI( "More past presentation times available. Consider increasing " "MAX_FRAME_LAG")
176 Если (result != VK_SUCCESS && result != VK_INCOMPLETE)
177   Вызывает SWAPPY_LOGE("Error collecting past presentation times with result %d", result)
179   Завершает вызов без значения
182 Объявляет — int i = 0;
183 Цикл с условием — while (i < pastTimingsCount && mPendingFrames.size() > 1)
184   Объявляет — auto frame = mPendingFrames.front();
186   Если (frame.id == mPastTimes[i].presentID)
187     Объявляет — FrameTimings current = { frame.startFrameTime, mPastTimes[i].desiredPresentTime, mPastTimes[i].actualPresentTime, mPastTimes[i].presentMargin};
191     Вызывает mFrameStatisticsCommon.updateFrameStats( current, mCommonBase.getRefreshPeriod().count())
193     Операция — i++
197   Вызывает mPendingFrames.erase(mPendingFrames.begin())
201 Если (mPendingFrames.size() > MAX_FRAME_LAG)
202   Цикл с условием — while (mPendingFrames.size() > MIN_FRAME_LAG)
203     Вызывает mPendingFrames.erase(mPendingFrames.begin())
205   Вызывает mFrameStatisticsCommon.invalidateLastFrame()
```

<a id="sym-1819892"></a>

## swappy::SwappyVkGoogleDisplayTiming::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 209 · function

```
void swappy::SwappyVkGoogleDisplayTiming::getStats(SwappyStats * swappyStats)
```

AST · строки 209–211

```
210 Записывает в *swappyStats значение mFrameStatisticsCommon.getStats()
```

<a id="sym-1819893"></a>

## swappy::SwappyVkGoogleDisplayTiming::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.cpp, строка 213 · function

```
void swappy::SwappyVkGoogleDisplayTiming::clearStats()
```

Передаёт управление mFrameStatisticsCommon.clearStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–215

```
214 Вызывает mFrameStatisticsCommon.clearStats()
```

<a id="sym-1819894"></a>

## swappy::SwappyVkGoogleDisplayTiming::SwappyVkGoogleDisplayTiming

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 69 · prototype

```
swappy::SwappyVkGoogleDisplayTiming::SwappyVkGoogleDisplayTiming(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,const SwappyVkFunctionProvider * provider)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819887)

<a id="sym-1819895"></a>

## swappy::SwappyVkGoogleDisplayTiming::doGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 74 · prototype

```
bool swappy::SwappyVkGoogleDisplayTiming::doGetRefreshCycleDuration(VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819888)

<a id="sym-1819896"></a>

## swappy::SwappyVkGoogleDisplayTiming::doQueuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 77 · prototype

```
VkResult swappy::SwappyVkGoogleDisplayTiming::doQueuePresent(VkQueue queue,uint32_t queueFamilyIndex,const VkPresentInfoKHR * pPresentInfo)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819889)

<a id="sym-1819897"></a>

## swappy::SwappyVkGoogleDisplayTiming::enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 81 · prototype

```
void swappy::SwappyVkGoogleDisplayTiming::enableStats(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819890)

<a id="sym-1819898"></a>

## swappy::SwappyVkGoogleDisplayTiming::recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 82 · prototype

```
void swappy::SwappyVkGoogleDisplayTiming::recordFrameStart(VkQueue queue,uint32_t image)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819891)

<a id="sym-1819899"></a>

## swappy::SwappyVkGoogleDisplayTiming::getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 83 · prototype

```
void swappy::SwappyVkGoogleDisplayTiming::getStats(SwappyStats * swappyStats)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819892)

<a id="sym-1819900"></a>

## swappy::SwappyVkGoogleDisplayTiming::clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/SwappyVkGoogleDisplayTiming.h, строка 84 · prototype

```
void swappy::SwappyVkGoogleDisplayTiming::clearStats()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819893)

<a id="sym-1819901"></a>

## SWAPPY_VERSION_SYMBOL

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 25 · prototype

```
void SWAPPY_VERSION_SYMBOL()
```

Комментарий исходника

```
Internal function to track Swappy version bundled in a binary.
```

<a id="sym-1819902"></a>

## SwappyVk_determineDeviceExtensions

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 27 · function

```
void SwappyVk_determineDeviceExtensions(VkPhysicalDevice physicalDevice,uint32_t availableExtensionCount,VkExtensionProperties * pAvailableExtensions,uint32_t * pRequiredExtensionCount,char ** pRequiredExtensions)
```

AST · строки 27–36

```
31 Вызывает TRACE_CALL()
32 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
33 Вызывает swappy.swappyVkDetermineDeviceExtensions( physicalDevice, availableExtensionCount, pAvailableExtensions, pRequiredExtensionCount, pRequiredExtensions)
```

<a id="sym-1819903"></a>

## SwappyVk_setQueueFamilyIndex

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 38 · function

```
void SwappyVk_setQueueFamilyIndex(VkDevice device,VkQueue queue,uint32_t queueFamilyIndex)
```

AST · строки 38–43

```
40 Вызывает TRACE_CALL()
41 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
42 Вызывает swappy.SetQueueFamilyIndex(device, queue, queueFamilyIndex)
```

<a id="sym-1819904"></a>

## SwappyVk_initAndGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 45 · function

```
bool SwappyVk_initAndGetRefreshCycleDuration(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

AST · строки 45–55

```
50 Вызывает SWAPPY_VERSION_SYMBOL()
51 Вызывает TRACE_CALL()
52 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
53 Возвращает swappy.GetRefreshCycleDuration(env, jactivity, physicalDevice, device, swapchain, pRefreshDuration)
```

<a id="sym-1819905"></a>

## SwappyVk_setWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 57 · function

```
void SwappyVk_setWindow(VkDevice device,VkSwapchainKHR swapchain,ANativeWindow * window)
```

AST · строки 57–62

```
59 Вызывает TRACE_CALL()
60 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
61 Вызывает swappy.SetWindow(device, swapchain, window)
```

<a id="sym-1819906"></a>

## SwappyVk_setSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 64 · function

```
void SwappyVk_setSwapIntervalNS(VkDevice device,VkSwapchainKHR swapchain,uint64_t swap_ns)
```

AST · строки 64–69

```
66 Вызывает TRACE_CALL()
67 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
68 Вызывает swappy.SetSwapDuration(device, swapchain, swap_ns)
```

<a id="sym-1819907"></a>

## SwappyVk_queuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 71 · function

```
VkResult SwappyVk_queuePresent(VkQueue queue,const VkPresentInfoKHR * pPresentInfo)
```

AST · строки 71–76

```
73 Вызывает TRACE_CALL()
74 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
75 Возвращает swappy.QueuePresent(queue, pPresentInfo)
```

<a id="sym-1819908"></a>

## SwappyVk_destroySwapchain

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 78 · function

```
void SwappyVk_destroySwapchain(VkDevice device,VkSwapchainKHR swapchain)
```

AST · строки 78–82

```
79 Вызывает TRACE_CALL()
80 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
81 Вызывает swappy.DestroySwapchain(device, swapchain)
```

<a id="sym-1819909"></a>

## SwappyVk_destroyDevice

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 84 · function

```
void SwappyVk_destroyDevice(VkDevice device)
```

AST · строки 84–88

```
85 Вызывает TRACE_CALL()
86 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
87 Вызывает swappy.DestroyDevice(device)
```

<a id="sym-1819910"></a>

## SwappyVk_setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 90 · function

```
void SwappyVk_setAutoSwapInterval(bool enabled)
```

AST · строки 90–94

```
91 Вызывает TRACE_CALL()
92 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
93 Вызывает swappy.SetAutoSwapInterval(enabled)
```

<a id="sym-1819911"></a>

## SwappyVk_setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 96 · function

```
void SwappyVk_setAutoPipelineMode(bool enabled)
```

AST · строки 96–100

```
97 Вызывает TRACE_CALL()
98 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
99 Вызывает swappy.SetAutoPipelineMode(enabled)
```

<a id="sym-1819912"></a>

## SwappyVk_setFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 102 · function

```
void SwappyVk_setFenceTimeoutNS(uint64_t fence_timeout_ns)
```

AST · строки 102–106

```
103 Вызывает TRACE_CALL()
104 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
105 Вызывает swappy.SetFenceTimeout(std::chrono::nanoseconds(fence_timeout_ns))
```

<a id="sym-1819913"></a>

## SwappyVk_setMaxAutoSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 108 · function

```
void SwappyVk_setMaxAutoSwapIntervalNS(uint64_t max_swap_ns)
```

AST · строки 108–112

```
109 Вызывает TRACE_CALL()
110 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
111 Вызывает swappy.SetMaxAutoSwapDuration(std::chrono::nanoseconds(max_swap_ns))
```

<a id="sym-1819914"></a>

## SwappyVk_getFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 114 · function

```
uint64_t SwappyVk_getFenceTimeoutNS()
```

AST · строки 114–118

```
115 Вызывает TRACE_CALL()
116 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
117 Возвращает swappy.GetFenceTimeout().count()
```

<a id="sym-1819915"></a>

## SwappyVk_injectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 120 · function

```
void SwappyVk_injectTracer(const SwappyTracer * t)
```

AST · строки 120–124

```
121 Вызывает TRACE_CALL()
122 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
123 Вызывает swappy.addTracer(t)
```

<a id="sym-1819916"></a>

## SwappyVk_uninjectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 126 · function

```
void SwappyVk_uninjectTracer(const SwappyTracer * t)
```

AST · строки 126–130

```
127 Вызывает TRACE_CALL()
128 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
129 Вызывает swappy.removeTracer(t)
```

<a id="sym-1819917"></a>

## SwappyVk_setFunctionProvider

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 132 · function

```
void SwappyVk_setFunctionProvider(const SwappyVkFunctionProvider * pSwappyVkFunctionProvider)
```

AST · строки 132–137

```
134 Вызывает TRACE_CALL()
135 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
136 Вызывает swappy.SetFunctionProvider(pSwappyVkFunctionProvider)
```

<a id="sym-1819918"></a>

## SwappyVk_getSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 139 · function

```
uint64_t SwappyVk_getSwapIntervalNS(VkSwapchainKHR swapchain)
```

AST · строки 139–143

```
140 Вызывает TRACE_CALL()
141 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
142 Возвращает swappy.GetSwapInterval(swapchain).count()
```

<a id="sym-1819919"></a>

## SwappyVk_getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 145 · function

```
int SwappyVk_getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries,VkSwapchainKHR swapchain)
```

AST · строки 145–152

```
148 Вызывает TRACE_CALL()
149 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
150 Возвращает swappy.GetSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries, swapchain)
```

<a id="sym-1819920"></a>

## SwappyVk_isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 154 · function

```
bool SwappyVk_isEnabled(VkSwapchainKHR swapchain,bool * isEnabled)
```

AST · строки 154–158

```
155 Вызывает TRACE_CALL()
156 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
157 Возвращает swappy.IsEnabled(swapchain, isEnabled)
```

<a id="sym-1819921"></a>

## SwappyVk_enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 160 · function

```
void SwappyVk_enableStats(VkSwapchainKHR swapchain,bool enabled)
```

AST · строки 160–164

```
161 Вызывает TRACE_CALL()
162 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
163 Вызывает swappy.enableStats(swapchain, enabled)
```

<a id="sym-1819922"></a>

## SwappyVk_getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 166 · function

```
void SwappyVk_getStats(VkSwapchainKHR swapchain,SwappyStats * swappyStats)
```

AST · строки 166–170

```
167 Вызывает TRACE_CALL()
168 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
169 Вызывает swappy.getStats(swapchain, swappyStats)
```

<a id="sym-1819923"></a>

## SwappyVk_recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 172 · function

```
void SwappyVk_recordFrameStart(VkQueue queue,VkSwapchainKHR swapchain,uint32_t image)
```

AST · строки 172–177

```
174 Вызывает TRACE_CALL()
175 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
176 Вызывает swappy.recordFrameStart(queue, swapchain, image)
```

<a id="sym-1819924"></a>

## SwappyVk_clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 179 · function

```
void SwappyVk_clearStats(VkSwapchainKHR swapchain)
```

AST · строки 179–183

```
180 Вызывает TRACE_CALL()
181 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
182 Вызывает swappy.clearStats(swapchain)
```

<a id="sym-1819925"></a>

## SwappyVk_resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 185 · function

```
void SwappyVk_resetFramePacing(VkSwapchainKHR swapchain)
```

AST · строки 185–189

```
186 Вызывает TRACE_CALL()
187 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
188 Вызывает swappy.resetFramePacing(swapchain)
```

<a id="sym-1819926"></a>

## SwappyVk_enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 191 · function

```
void SwappyVk_enableFramePacing(VkSwapchainKHR swapchain,bool enable)
```

AST · строки 191–195

```
192 Вызывает TRACE_INT("enableFramePacing", (int)enable)
193 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
194 Вызывает swappy.enableFramePacing(swapchain, enable)
```

<a id="sym-1819927"></a>

## SwappyVk_enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/games-frame-pacing/vulkan/swappyVk_c.cpp, строка 197 · function

```
void SwappyVk_enableBlockingWait(VkSwapchainKHR swapchain,bool enable)
```

AST · строки 197–201

```
198 Вызывает TRACE_INT("enableBlockingWait", (int)enable)
199 Объявляет — swappy::SwappyVk& swappy = swappy::SwappyVk::getInstance();
200 Вызывает swappy.enableBlockingWait(swapchain, enable)
```

<a id="sym-1819928"></a>

## SwappyGL_init

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 44 · prototype

```
bool SwappyGL_init(JNIEnv * env,jobject jactivity)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819716)

Комментарий исходника

```
@brief Initialize Swappy, getting the required Android parameters from the
display subsystem via JNI.
@param env The JNI environment where Swappy is used
@param jactivity The activity where Swappy is used
@return false if Swappy failed to initialize.
@see SwappyGL_destroy
```

<a id="sym-1819929"></a>

## SwappyGL_isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 51 · prototype

```
bool SwappyGL_isEnabled()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819734)

Комментарий исходника

```
@brief Check if Swappy was successfully initialized.
@return false if either the `swappy.disable` system property is not `false`
or the required OpenGL extensions are not available for Swappy to work.
```

<a id="sym-1819930"></a>

## SwappyGL_destroy

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 57 · prototype

```
void SwappyGL_destroy()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819717)

Комментарий исходника

```
@brief Destroy resources and stop all threads that Swappy has created.
@see SwappyGL_init
```

<a id="sym-1819931"></a>

## SwappyGL_setWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 65 · prototype

```
bool SwappyGL_setWindow(ANativeWindow * window)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819719)

Комментарий исходника

```
@brief Tell Swappy which ANativeWindow to use when calling to ANativeWindow_*
API.
@param window ANativeWindow that was used to create the EGLSurface.
@return true on success, false if Swappy was not initialized.
```

<a id="sym-1819932"></a>

## SwappyGL_swap

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 75 · prototype

```
bool SwappyGL_swap(EGLDisplay display,EGLSurface surface)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819720)

Комментарий исходника

```
@brief Replace calls to eglSwapBuffers with this. Swappy will wait for the
previous frame's buffer to be processed by the GPU before actually calling
eglSwapBuffers.
@return true on success or false if
1) Swappy is not initialized or 2) eglSwapBuffers did not return EGL_TRUE.
In the latter case, eglGetError can be used to get the error code.
```

<a id="sym-1819933"></a>

## SwappyGL_setUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 79 · prototype

```
void SwappyGL_setUseAffinity(bool tf)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819721)

<a id="sym-1819934"></a>

## SwappyGL_setSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 101 · prototype

```
void SwappyGL_setSwapIntervalNS(uint64_t swap_ns)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819722)

Комментарий исходника

```
@brief Override the swap interval

By default, Swappy will adjust the swap interval based on actual frame
rendering time.

If an app wants to override the swap interval calculated by Swappy, it can
call this function:

* This will temporarily override Swappy's frame timings but, unless
  `SwappyGL_setAutoSwapInterval(false)` is called, the timings will continue
to be be updated dynamically, so the swap interval may change.

* This set the **minimal** interval to run. For example,
`SwappyGL_setSwapIntervalNS(SWAPPY_SWAP_30FPS)` will not allow Swappy to swap
faster, even if auto mode decides that it can. But it can go slower if auto
mode is on.

@param swap_ns The new swap interval value, in nanoseconds.
```

<a id="sym-1819935"></a>

## SwappyGL_setFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 107 · prototype

```
void SwappyGL_setFenceTimeoutNS(uint64_t fence_timeout_ns)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819735)

Комментарий исходника

```
@brief Set the fence timeout parameter, for devices with faulty
drivers. Its default value is 50,000,000ns (50ms).
```

<a id="sym-1819936"></a>

## SwappyGL_getRefreshPeriodNanos

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 114 · prototype

```
uint64_t SwappyGL_getRefreshPeriodNanos()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819723)

Комментарий исходника

```
@brief Get the refresh period value, in nanoseconds.
```

<a id="sym-1819937"></a>

## SwappyGL_getSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 119 · prototype

```
uint64_t SwappyGL_getSwapIntervalNS()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819725)

Комментарий исходника

```
@brief Get the swap interval value, in nanoseconds.
```

<a id="sym-1819938"></a>

## SwappyGL_getUseAffinity

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 121 · prototype

```
bool SwappyGL_getUseAffinity()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819724)

<a id="sym-1819939"></a>

## SwappyGL_getFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 126 · prototype

```
uint64_t SwappyGL_getFenceTimeoutNS()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819736)

Комментарий исходника

```
@brief Get the fence timeout value, in nanoseconds.
```

<a id="sym-1819940"></a>

## SwappyGL_setBufferStuffingFixWait

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 132 · prototype

```
void SwappyGL_setBufferStuffingFixWait(int32_t n_frames)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819737)

Комментарий исходника

```
@brief Set the number of bad frames to wait before applying a fix for buffer
stuffing. Set to zero in order to turn off this feature. Default value = 0.
```

<a id="sym-1819941"></a>

## SwappyGL_getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL.h, строка 141 · prototype

```
int SwappyGL_getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819739)

Комментарий исходника

```
@brief Get the supported refresh periods of this device. Call once with
out_refreshrates set to nullptr to get the number of supported refresh
periods, then call again passing that number as allocated_entries and
an array of size equal to allocated_entries that will be filled with the
refresh periods.
```

<a id="sym-1819942"></a>

## SwappyGL_onChoreographer

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 44 · prototype

```
void SwappyGL_onChoreographer(int64_t frameTimeNanos)
```

Комментарий исходника

```
@brief If an app wishes to use the Android choreographer to provide ticks to
Swappy, it can call this function.

@warning This function *must* be called before the first `Swappy_swap()`
call. Afterwards, call this function every choreographer tick.
```

<a id="sym-1819943"></a>

## SwappyGL_injectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 47 · prototype

```
void SwappyGL_injectTracer(const SwappyTracer * t)
```

Комментарий исходника

```
@brief Pass callbacks to be called each frame to trace execution.
```

<a id="sym-1819944"></a>

## SwappyGL_setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 59 · prototype

```
void SwappyGL_setAutoSwapInterval(bool enabled)
```

Комментарий исходника

```
@brief Toggle auto-swap interval detection on/off

By default, Swappy will adjust the swap interval based on actual frame
rendering time. If an app wants to override the swap interval calculated by
Swappy, it can call `SwappyGL_setSwapIntervalNS`. This will temporarily
override Swappy's frame timings but, unless
`SwappyGL_setAutoSwapInterval(false)` is called, the timings will continue to
be be updated dynamically, so the swap interval may change.
```

<a id="sym-1819945"></a>

## SwappyGL_setMaxAutoSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 68 · prototype

```
void SwappyGL_setMaxAutoSwapIntervalNS(uint64_t max_swap_ns)
```

Комментарий исходника

```
@brief Sets the maximal duration for auto-swap interval in milliseconds.

If Swappy is operating in auto-swap interval and the frame duration is longer
than `max_swap_ns`, Swappy will not do any pacing and just submit the frame
as soon as possible.
```

<a id="sym-1819946"></a>

## SwappyGL_setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 77 · prototype

```
void SwappyGL_setAutoPipelineMode(bool enabled)
```

Комментарий исходника

```
@brief Toggle auto-pipeline mode on/off

By default, if auto-swap interval is on, auto-pipelining is on and Swappy
will try to reduce latency by scheduling cpu and gpu work in the same
pipeline stage, if it fits.
```

<a id="sym-1819947"></a>

## SwappyGL_enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 89 · prototype

```
void SwappyGL_enableStats(bool enabled)
```

Комментарий исходника

```
@brief Toggle statistics collection on/off

By default, stats collection is off and there is no overhead related to
stats. An app can turn on stats collection by calling
`SwappyGL_enableStats(true)`. Then, the app is expected to call
::SwappyGL_recordFrameStart for each frame before starting to do any CPU
related work. Stats will be logged to logcat with a 'FrameStatistics' tag. An
app can get the stats by calling ::SwappyGL_getStats.
```

<a id="sym-1819948"></a>

## SwappyGL_recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 100 · prototype

```
void SwappyGL_recordFrameStart(EGLDisplay display,EGLSurface surface)
```

Комментарий исходника

```
@brief Should be called if stats have been enabled with SwappyGL_enableStats.

When stats collection is enabled with SwappyGL_enableStats, the app is
expected to call this function for each frame before starting to do any CPU
related work.

@see SwappyGL_enableStats.
```

<a id="sym-1819949"></a>

## SwappyGL_getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 110 · prototype

```
void SwappyGL_getStats(SwappyStats * swappyStats)
```

Комментарий исходника

```
@brief Returns the stats collected, if statistics collection was toggled on.

@param swappyStats Pointer to a SwappyStats that will be populated with
collected stats.
@see SwappyStats
@see SwappyGL_enableStats
```

<a id="sym-1819950"></a>

## SwappyGL_clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 118 · prototype

```
void SwappyGL_clearStats(void)
```

Комментарий исходника

```
@brief Clears the frame statistics collected so far.

All the frame statistics collected are reset to 0, frame statistics are
collected normally after this call.
```

<a id="sym-1819951"></a>

## SwappyGL_uninjectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 122 · prototype

```
void SwappyGL_uninjectTracer(const SwappyTracer * t)
```

Комментарий исходника

```
@brief Remove callbacks that were previously added using
SwappyGL_injectTracer.
```

<a id="sym-1819952"></a>

## SwappyGL_resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 134 · prototype

```
void SwappyGL_resetFramePacing(void)
```

Комментарий исходника

```
@brief Reset the swappy pacing mechanism

In cases where the frame timing history is irrelevant (for example during
scene/level transitions or after loading screens), calling this would
remove all the history for frame pacing. Calling this entry point
would reset the frame rate to the initial state at the end of the current frame.
Then swappy would just pace as normal with fresh state from next frame. There
are no error conditions associated with this call.
```

<a id="sym-1819953"></a>

## SwappyGL_enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 150 · prototype

```
void SwappyGL_enableFramePacing(bool enable)
```

Комментарий исходника

```
@brief Enable/Disable the swappy pacing mechanism

By default frame pacing is enabled when swappy is used, however it can be
disabled at runtime by calling `SwappyGL_enableFramePacing(false)`. When the
frame pacing is disabled, ::SwappyGL_enableBlockingWait will control whether
::SwappyGL_swap will return immediately, or will block until the previous
frame's GPU work is completed. All enabling/disabling effects take place from
next frame. Once disabled,
`SwappyGL_enableFramePacing(true)` will enable frame pacing again with a
fresh frame time state - equivalent of calling ::SwappyGL_resetFramePacing().

@param enable  If true, enables frame pacing otherwise disables it
```

<a id="sym-1819954"></a>

## SwappyGL_enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyGL_extra.h, строка 168 · prototype

```
void SwappyGL_enableBlockingWait(bool enable)
```

Комментарий исходника

```
@brief Enable/Disable blocking wait when frame-pacing is disabled

By default ::SwappyGL_swap will do a blocking wait until previous frame's GPU
work is completed. However when frame pacing is disabled, calling
`SwappyGL_enableBlockingWait(false)` will ensure that ::SwappyGL_swap returns
without waiting for previous frame's GPU work. This behaviour impacts the
GPU time returned in the ::SwappyPostWaitCallback callback. If the last
frame's GPU work is done by the time ::SwappyGL_swap for this frame is
called, then the previous frame's GPU time will be returned otherwise `-1`
will be delivered in the callback for the frame. This setting has no impact
when frame pacing is enabled.

@param enable  If true, ::SwappyGL_swap will block until the previous frame's
               GPU work is complete.
```

<a id="sym-1819955"></a>

## SwappyVk_determineDeviceExtensions

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 73 · prototype

```
void SwappyVk_determineDeviceExtensions(VkPhysicalDevice physicalDevice,uint32_t availableExtensionCount,VkExtensionProperties * pAvailableExtensions,uint32_t * pRequiredExtensionCount,char ** pRequiredExtensions)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819902)

Комментарий исходника

```
@brief Determine any Vulkan device extensions that must be enabled for a new
VkDevice.

Swappy-for-Vulkan (SwappyVk) benefits from certain Vulkan device extensions
(e.g. VK_GOOGLE_display_timing).  Before the application calls
vkCreateDevice, SwappyVk needs to look at the list of available extensions
(returned by vkEnumerateDeviceExtensionProperties) and potentially identify
one or more extensions that the application must add to:

- VkDeviceCreateInfo::enabledExtensionCount
- VkDeviceCreateInfo::ppEnabledExtensionNames

before the application calls vkCreateDevice.  For each VkPhysicalDevice that
the application will call vkCreateDevice for, the application must call this
function, and then must add the identified extension(s) to the list that are
enabled for the VkDevice.  Similar to many Vulkan functions, this function
can be called twice, once to identify the number of required extensions, and
again with application-allocated memory that the function can write into.

@param[in]    physicalDevice          - The VkPhysicalDevice associated with
the available extensions.
@param[in]    availableExtensionCount - This is the returned value of
                   pPropertyCount from vkEnumerateDeviceExtensionProperties.
@param[in]    pAvailableExtensions    - This is the returned value of
                   pProperties from vkEnumerateDeviceExtensionProperties.
@param[inout] pRequiredExtensionCount - If pRequiredExtensions is nullptr,
the function sets this to the number of extensions that are required.  If
pRequiredExtensions is non-nullptr, this is the number of required extensions
that the function should write into pRequiredExtensions.
@param[inout] pRequiredExtensions - If non-nullptr, this is
application-allocated memory into which the function will write the names of
                   required extensions.  It is a pointer to an array of
                   char* strings (i.e. the same as
                   VkDeviceCreateInfo::ppEnabledExtensionNames).
```

<a id="sym-1819956"></a>

## SwappyVk_setQueueFamilyIndex

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 90 · prototype

```
void SwappyVk_setQueueFamilyIndex(VkDevice device,VkQueue queue,uint32_t queueFamilyIndex)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819903)

Комментарий исходника

```
@brief Tell Swappy the queueFamilyIndex used to create a specific VkQueue

Swappy needs to know the queueFamilyIndex used for creating a specific
VkQueue so it can use it when presenting.

@param[in]  device            - The VkDevice associated with the queue
@param[in]  queue             - A device queue.
@param[in]  queueFamilyIndex  - The queue family index used to create the
VkQueue.
```

<a id="sym-1819957"></a>

## SwappyVk_initAndGetRefreshCycleDuration_internal

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 101 · prototype

```
bool SwappyVk_initAndGetRefreshCycleDuration_internal(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

Комментарий исходника

```
Internal init function. Do not call directly.
See SwappyVk_initAndGetRefreshCycleDuration instead.
@private
```

<a id="sym-1819958"></a>

## SwappyVk_initAndGetRefreshCycleDuration

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 136 · prototype

```
bool SwappyVk_initAndGetRefreshCycleDuration(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819904)

Комментарий исходника

```
@brief Initialize SwappyVk for a given device and swapchain, and obtain the
approximate time duration between vertical-blanking periods.

Uses JNI to query AppVsyncOffset and PresentationDeadline.

If your application presents to more than one swapchain at a time, you must
call this for each swapchain before calling swappyVkSetSwapInterval() for it.

The duration between vertical-blanking periods (an interval) is expressed as
the approximate number of nanoseconds between vertical-blanking periods of
the swapchain’s physical display.

If the application converts this number to a fraction (e.g. 16,666,666 nsec
to 0.016666666) and divides one by that fraction, it will be the approximate
refresh rate of the display (e.g. 16,666,666 nanoseconds corresponds to a
60Hz display, 11,111,111 nsec corresponds to a 90Hz display).

@param[in]  env - JNIEnv that is assumed to be from AttachCurrentThread
function
@param[in]  jactivity - NativeActivity object handle, used for JNI
@param[in]  physicalDevice   - The VkPhysicalDevice associated with the
swapchain
@param[in]  device    - The VkDevice associated with the swapchain
@param[in]  swapchain - The VkSwapchainKHR the application wants Swappy to
swap
@param[out] pRefreshDuration - The returned refresh cycle duration

@return bool            - true if the value returned by pRefreshDuration is
valid, otherwise false if an error.
```

<a id="sym-1819959"></a>

## SwappyVk_setWindow

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 151 · prototype

```
void SwappyVk_setWindow(VkDevice device,VkSwapchainKHR swapchain,ANativeWindow * window)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819905)

Комментарий исходника

```
@brief Tell Swappy which ANativeWindow to use when calling to ANativeWindow_*
API.
@param[in]  device    - The VkDevice associated with the swapchain
@param[in]  swapchain - The VkSwapchainKHR the application wants Swappy to
swap
@param[in]  window    - The ANativeWindow that was used to create the
VkSwapchainKHR
```

<a id="sym-1819960"></a>

## SwappyVk_setSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 167 · prototype

```
void SwappyVk_setSwapIntervalNS(VkDevice device,VkSwapchainKHR swapchain,uint64_t swap_ns)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819906)

Комментарий исходника

```
@brief Tell Swappy the duration of that each presented image should be
visible.

If your application presents to more than one swapchain at a time, you must
call this for each swapchain before presenting to it.

@param[in]  device    - The VkDevice associated with the swapchain
@param[in]  swapchain - The VkSwapchainKHR the application wants Swappy to
swap
@param[in]  swap_ns   - The duration of that each presented image should be
                   visible in nanoseconds
```

<a id="sym-1819961"></a>

## SwappyVk_queuePresent

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 188 · prototype

```
VkResult SwappyVk_queuePresent(VkQueue queue,const VkPresentInfoKHR * pPresentInfo)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819907)

Комментарий исходника

```
@brief Tell Swappy to present one or more images to corresponding swapchains.

Swappy will call vkQueuePresentKHR for your application.  Swappy may insert a
struct to the pNext-chain of VkPresentInfoKHR, or it may insert other Vulkan
commands in order to attempt to honor the desired swap interval.

@note If your application presents to more than one swapchain at a time, and
if you use a different swap interval for each swapchain, Swappy will attempt
to honor the swap interval for each swapchain (being more successful on
devices that support an underlying presentation-timing extension, such as
VK_GOOGLE_display_timing).

@param[in]  queue     - The VkQueue associated with the device and swapchain
@param[in]  pPresentInfo - A pointer to the VkPresentInfoKHR containing the
                   information about what image(s) to present on which
                   swapchain(s).
```

<a id="sym-1819962"></a>

## SwappyVk_destroySwapchain

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 201 · prototype

```
void SwappyVk_destroySwapchain(VkDevice device,VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819908)

Комментарий исходника

```
@brief Destroy the SwappyVk instance associated with a swapchain.

This API is expected to be called before calling vkDestroySwapchainKHR()
so Swappy can cleanup its internal state.

@param[in]  device    - The VkDevice associated with SwappyVk
@param[in]  swapchain - The VkSwapchainKHR the application wants Swappy to
destroy
```

<a id="sym-1819963"></a>

## SwappyVk_destroyDevice

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 212 · prototype

```
void SwappyVk_destroyDevice(VkDevice device)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819909)

Комментарий исходника

```
@brief Destroy any swapchains associated with the device and clean up the
device's resources

This function should be called after SwappyVk_destroySwapchain if you no
longer need the device.

@param[in]  device     - The VkDevice associated with SwappyVk
```

<a id="sym-1819964"></a>

## SwappyVk_setAutoSwapInterval

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 222 · prototype

```
void SwappyVk_setAutoSwapInterval(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819910)

Комментарий исходника

```
@brief Enables Auto-Swap-Interval feature for all instances.

By default this feature is enabled. Changing it is completely
optional for fine-tuning swappy behaviour.

@param[in]  enabled - True means enable, false means disable
```

<a id="sym-1819965"></a>

## SwappyVk_setAutoPipelineMode

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 232 · prototype

```
void SwappyVk_setAutoPipelineMode(bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819911)

Комментарий исходника

```
@brief Enables Auto-Pipeline-Mode feature for all instances.

By default this feature is enabled. Changing it is completely
optional for fine-tuning swappy behaviour.

@param[in]  enabled - True means enable, false means disable
```

<a id="sym-1819966"></a>

## SwappyVk_setMaxAutoSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 244 · prototype

```
void SwappyVk_setMaxAutoSwapIntervalNS(uint64_t max_swap_ns)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819913)

Комментарий исходника

```
@brief Sets the maximal swap duration for all instances.

Sets the maximal duration for Auto-Swap-Interval in milliseconds.
If SwappyVk is operating in Auto-Swap-Interval and the frame duration is
longer than the provided duration, SwappyVk will not do any pacing and just
submit the frame as soon as possible.

@param[in]  max_swap_ns - maximal swap duration in milliseconds.
```

<a id="sym-1819967"></a>

## SwappyVk_setFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 250 · prototype

```
void SwappyVk_setFenceTimeoutNS(uint64_t fence_timeout_ns)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819912)

Комментарий исходника

```
@brief The fence timeout parameter can be set for devices with faulty
drivers. Its default value is 50,000,000.
```

<a id="sym-1819968"></a>

## SwappyVk_getFenceTimeoutNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 256 · prototype

```
uint64_t SwappyVk_getFenceTimeoutNS()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819914)

Комментарий исходника

```
@brief Get the fence timeout parameter, for devices with faulty
drivers. Its default value is 50,000,000.
```

<a id="sym-1819969"></a>

## SwappyVk_injectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 263 · prototype

```
void SwappyVk_injectTracer(const SwappyTracer * tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819915)

Комментарий исходника

```
@brief Inject callback functions to be called each frame.

@param[in]  tracer - Collection of callback functions
```

<a id="sym-1819970"></a>

## SwappyVk_uninjectTracer

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 275 · prototype

```
void SwappyVk_uninjectTracer(const SwappyTracer * tracer)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819916)

Комментарий исходника

```
@brief Remove callbacks that were previously added using
SwappyVk_injectTracer.

Only removes callbacks that were previously added using
SwappyVK_injectTracer. If SwappyVK_injectTracker was not called with the
tracer, then there is no effect.

@param[in]  tracer - Collection of callback functions
```

<a id="sym-1819971"></a>

## SwappyVk_setFunctionProvider

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 323 · prototype

```
void SwappyVk_setFunctionProvider(const SwappyVkFunctionProvider * pSwappyVkFunctionProvider)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819917)

Комментарий исходника

```
@brief Set the Vulkan function provider.

This enables you to provide an object that will be used to look up Vulkan
functions, e.g. to hook usage of these functions.

To use this functionality, you *must* call this function before any others.

Usage of this function is entirely optional. If you do not use it, the Vulkan
functions required by Swappy will be dynamically loaded from libvulkan.so.

@param[in] provider - provider object
```

<a id="sym-1819972"></a>

## SwappyVk_getSwapIntervalNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 331 · prototype

```
uint64_t SwappyVk_getSwapIntervalNS(VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819918)

Комментарий исходника

```
@brief Get the swap interval value, in nanoseconds, for a given swapchain.

@param[in] swapchain - the swapchain to query
```

<a id="sym-1819973"></a>

## SwappyVk_getSupportedRefreshPeriodsNS

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 340 · prototype

```
int SwappyVk_getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries,VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819919)

Комментарий исходника

```
@brief Get the supported refresh periods of this device. Call once with
out_refreshrates set to nullptr to get the number of supported refresh
periods, then call again passing that number as allocated_entries and
an array of size equal to allocated_entries that will be filled with the
refresh periods.
```

<a id="sym-1819974"></a>

## SwappyVk_isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 349 · prototype

```
bool SwappyVk_isEnabled(VkSwapchainKHR swapchain,bool * isEnabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819920)

Комментарий исходника

```
@brief Check if Swappy is enabled for the specified swapchain.

@return false if SwappyVk_initAndGetRefreshCycleDuration was not
called for the specified swapchain, true otherwise.
```

<a id="sym-1819975"></a>

## SwappyVk_enableStats

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 370 · prototype

```
void SwappyVk_enableStats(VkSwapchainKHR swapchain,bool enabled)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819921)

Комментарий исходника

```
@brief Toggle statistics collection on/off

By default, stats collection is off and there is no overhead related to
stats. An app can turn on stats collection by calling
`SwappyVk_enableStats(swapchain, true)`. Then, the app is expected to call
::SwappyVk_recordFrameStart for each frame before starting to do any CPU
related work. Stats will be logged to logcat with a 'FrameStatistics' tag. An
app can get the stats by calling ::SwappyVk_getStats.

SwappyVk_initAndGetRefreshCycleDuration must have been called successfully
before for this swapchain, otherwise there is no effect in this call. Frame
stats are only available if the platform supports VK_GOOGLE_display_timing
extension.

@param[in]  swapchain - The swapchain for which frame stat collection is
                          configured.
@param      enabled   - Whether to enable/disable frame stat collection.
```

<a id="sym-1819976"></a>

## SwappyVk_recordFrameStart

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 387 · prototype

```
void SwappyVk_recordFrameStart(VkQueue queue,VkSwapchainKHR swapchain,uint32_t image)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819923)

Комментарий исходника

```
@brief Should be called if stats have been enabled with SwappyVk_enableStats.

When stats collection is enabled with SwappyVk_enableStats, the app is
expected to call this function for each frame before starting to do any CPU
related work. It is assumed that this function will be called after a
successful call to vkAcquireNextImageKHR. See ::SwappyVk_enableStats for more
conditions.

@param[in]  queue     - The VkQueue associated with the device and swapchain
@param[in]  swapchain - The swapchain where the frame is presented to.
@param[in]  image     - The image in swapchain that corresponds to the frame.

@see SwappyVk_enableStats.
```

<a id="sym-1819977"></a>

## SwappyVk_getStats

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 403 · prototype

```
void SwappyVk_getStats(VkSwapchainKHR swapchain,SwappyStats * swappyStats)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819922)

Комментарий исходника

```
@brief Returns the stats collected, if statistics collection was toggled on.

Given that this API uses VkSwapchainKHR and the potential for this call to be
done on different threads, all calls to ::SwappyVk_getStats
must be externally synchronized with other SwappyVk calls. Unsynchronized
calls may lead to undefined behavior. See ::SwappyVk_enableStats for more
conditions.

@param[in]  swapchain   - The swapchain for which stats are being queried.
@param      swappyStats - Pointer to a SwappyStats that will be populated with
                            the collected stats. Cannot be NULL.
@see SwappyStats
```

<a id="sym-1819978"></a>

## SwappyVk_clearStats

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 414 · prototype

```
void SwappyVk_clearStats(VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819924)

Комментарий исходника

```
@brief Clears the frame statistics collected so far.

All the frame statistics collected are reset to 0, frame statistics are
collected normally after this call. See ::SwappyVk_enableStats for more
conditions.

@param[in]  swapchain   - The swapchain for which stats are being cleared.
```

<a id="sym-1819979"></a>

## SwappyVk_resetFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 428 · prototype

```
void SwappyVk_resetFramePacing(VkSwapchainKHR swapchain)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819925)

Комментарий исходника

```
@brief Reset the swappy pacing mechanism

In cases where the frame timing history is irrelevant (for example during
scene/level transitions or after loading screens), calling this would
remove all the history for frame pacing. Calling this entry point
would reset the frame rate to the initial state at the end of the current frame.
Then swappy would just pace as normal with fresh state from next frame. There
are no error conditions associated with this call.

@param[in]  swapchain   - The swapchain for which frame pacing is reset.
```

<a id="sym-1819980"></a>

## SwappyVk_enableFramePacing

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 445 · prototype

```
void SwappyVk_enableFramePacing(VkSwapchainKHR swapchain,bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819926)

Комментарий исходника

```
@brief Enable/Disable the swappy pacing mechanism

By default frame pacing is enabled when swappy is used, however it can be
disabled at runtime by calling `SwappyVk_enableFramePacing(swapchain, false)`. When the
frame pacing is disabled, ::SwappyVk_enableBlockingWait will control whether
::SwappyVk_queuePresent will return immediately, or will block until the previous
frame's GPU work is completed. All enabling/disabling effects take place from
next frame. Once disabled,
`SwappyVk_enableFramePacing(swapchain, true)` will enable frame pacing again with a
fresh frame time state - equivalent of calling ::SwappyVk_resetFramePacing().

@param[in]  swapchain   - The swapchain for which stats are being queried.
@param      enable      - If true, enables frame pacing otherwise disables it
```

<a id="sym-1819981"></a>

## SwappyVk_enableBlockingWait

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappyVk.h, строка 464 · prototype

```
void SwappyVk_enableBlockingWait(VkSwapchainKHR swapchain,bool enable)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819927)

Комментарий исходника

```
@brief Enable/Disable blocking wait when frame-pacing is disabled

By default ::SwappyVk_queuePresent will do a blocking wait until previous frame's GPU
work is completed. However when frame pacing is disabled, calling
`SwappyVk_enableBlockingWait(swapchain, false)` will ensure that ::SwappyVk_queuePresent returns
without waiting for previous frame's GPU work. This behaviour impacts the
GPU time returned in the ::SwappyPostWaitCallback callback. If the last
frame's GPU work is done by the time ::SwappyVk_queuePresent for this frame is
called, then the previous frame's GPU time will be returned otherwise `-1`
will be delivered in the callback for the frame. This setting has no impact
when frame pacing is enabled.

@param[in]  swapchain   - The swapchain for which stats are being queried.
@param      enable      - If true, ::SwappyVk_queuePresent will block until the previous frame's
                          GPU work is complete.
```

<a id="sym-1819982"></a>

## Swappy_version

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappy_common.h, строка 118 · prototype

```
uint32_t Swappy_version()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819610)

Комментарий исходника

```
@brief Return the version of the Swappy library at runtime.
```

<a id="sym-1819983"></a>

## Swappy_setThreadFunctions

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappy_common.h, строка 128 · prototype

```
void Swappy_setThreadFunctions(const SwappyThreadFunctions * thread_functions)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819596)

Комментарий исходника

```
@brief Call this before any other functions in order to use a custom thread
manager.

Usage of this function is entirely optional. Swappy uses std::thread by
default.
```

<a id="sym-1819984"></a>

## Swappy_versionString

Source/ThirdParty/GoogleGameSDK/gamesdk/include/swappy/swappy_common.h, строка 134 · prototype

```
const char * Swappy_versionString()
```

[Разбор связанной реализации](symbols-1820.md#sym-1819611)

Комментарий исходника

```
@brief Return the full version of the Swappy library at runtime, e.g.
"1.9.0_8a85ab7c46"
```

<a id="sym-1819985"></a>

## gamesdk::saveBytesToFile

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/JNIUtil.h, строка 47 · function

```
bool gamesdk::saveBytesToFile(std::string fileName,const char * bytes,size_t size)
```

AST · строки 47–55

```
49 Объявляет — std::ofstream save_file(fileName, std::ios::binary);
50 Если (save_file.good())
51   Вызывает save_file.write(bytes, size)
52   Возвращает true
54 Возвращает false
```

<a id="sym-1819986"></a>

## gamesdk::deleteFile

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/JNIUtil.h, строка 57 · function

```
bool gamesdk::deleteFile(std::string fileName)
```

AST · строки 57–62

```
58 Если (remove(fileName.c_str()) != 0)
59   Возвращает false
60 Иначе
61   Возвращает true
```

<a id="sym-1819987"></a>

## gamesdk::createTempFile

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/JNIUtil.h, строка 64 · function

```
bool gamesdk::createTempFile(JNIEnv * env,jobject activity,const char * ext,std::string & tempFileName)
```

AST · строки 64–106

```
66 Объявляет — bool result = false;
67 Объявляет — jclass activityClass = env->GetObjectClass(activity);
68 Объявляет — jmethodID getCacheDir = env->GetMethodID(activityClass, "getCacheDir", "()Ljava/io/File;");
70 Объявляет — jobject cacheDir = env->CallObjectMethod(activity, getCacheDir);
71 Если (env->ExceptionCheck())
72   Вызывает env->ExceptionDescribe()
73   Вызывает env->ExceptionClear()
74 Иначе
75   Объявляет — jclass fileClass = env->FindClass("java/io/File");
76   Объявляет — jmethodID createTempFile = env->GetStaticMethodID(fileClass, "createTempFile", "(Ljava/lang/String;Ljava/lang/String;Ljava/" "io/File;)Ljava/io/File;");
80   Объявляет — jstring prefix = env->NewStringUTF("ags");
81   Объявляет — jstring suffix = env->NewStringUTF(ext);
82   Объявляет — jobject tempFile = env->CallStaticObjectMethod( fileClass, createTempFile, prefix, suffix, cacheDir);
84   Если (env->ExceptionCheck())
85     Вызывает env->ExceptionDescribe()
86     Вызывает env->ExceptionClear()
87   Иначе
88     Объявляет — jmethodID getPath = env->GetMethodID(fileClass, "getPath", "()Ljava/lang/String;");
90     Объявляет — jstring pathString = (jstring)env->CallObjectMethod(tempFile, getPath);
92     Если (env->ExceptionCheck())
93       Вызывает env->ExceptionDescribe()
94       Вызывает env->ExceptionClear()
95     Иначе
96       Объявляет — const char* path = env->GetStringUTFChars(pathString, NULL);
97       Вызывает tempFileName.assign(path)
98       Вызывает env->ReleaseStringUTFChars(pathString, path)
99       Записывает в result значение true
102   Вызывает env->DeleteLocalRef(prefix)
103   Вызывает env->DeleteLocalRef(suffix)
105 Возвращает result
```

<a id="sym-1819988"></a>

## gamesdk::loadClass

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/JNIUtil.h, строка 110 · function

```
jclass gamesdk::loadClass(JNIEnv * env,jobject activity,const char * name,JNINativeMethod * nativeMethods,size_t nativeMethodsSize)
```

AST · строки 110–237

```
120 Если (!env || !activity || !name)
121   Возвращает nullptr
123 Объявляет — jclass activityClass = env->GetObjectClass(activity);
124 Объявляет — jclass classLoaderClass = env->FindClass("java/lang/ClassLoader");
125 Объявляет — jmethodID getClassLoader = env->GetMethodID(activityClass, "getClassLoader", "()Ljava/lang/ClassLoader;");
127 Объявляет — jobject classLoaderObj = env->CallObjectMethod(activity, getClassLoader);
128 Объявляет — jmethodID loadClass = env->GetMethodID( classLoaderClass, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;");
130 Объявляет — jstring className = env->NewStringUTF(name);
131 Объявляет — jclass targetClass = static_cast<jclass>( env->CallObjectMethod(classLoaderObj, loadClass, className));
133 Если (env->ExceptionCheck())
134   Вызывает env->ExceptionClear()
136   Ветка препроцессора — #ifdef ANDROIDGAMESDK_NO_BINARY_DEX_LINKAGE
137     Вызывает ALOGE( "Couldn't find class %s and ANDROIDGAMESDK_NO_BINARY_DEX_LINKAGE " "is defined", name)
141     Ветка препроцессора — #else
142       Объявляет — jstring dexLoaderClassName = env->NewStringUTF("dalvik/system/InMemoryDexClassLoader");
144       Объявляет — jclass imclassloaderClass = static_cast<jclass>(env->CallObjectMethod( classLoaderObj, loadClass, dexLoaderClassName));
146       Вызывает env->DeleteLocalRef(dexLoaderClassName)
148       Если (env->ExceptionCheck() || !imclassloaderClass)
149         Вызывает env->ExceptionClear()
152         Записывает в dexLoaderClassName значение env->NewStringUTF("dalvik/system/PathClassLoader")
154         Записывает в imclassloaderClass значение static_cast<jclass>(env->CallObjectMethod( classLoaderObj, loadClass, dexLoaderClassName))
156         Вызывает env->DeleteLocalRef(dexLoaderClassName)
157         Если (env->ExceptionCheck() || !imclassloaderClass)
158           Вызывает env->ExceptionDescribe()
159           Вызывает env->ExceptionClear()
160           Вызывает ALOGE("Unable to find dalvik/system/PathClassLoader.")
161           Записывает в targetClass значение nullptr
162         Иначе
163           Объявляет — jmethodID constructor = env->GetMethodID( imclassloaderClass, "<init>", "(Ljava/lang/String;Ljava/lang/ClassLoader;)V");
166           Объявляет — std::string tempPath;
167           Если (!createTempFile(env, activity, ".dex", tempPath))
168             Вызывает ALOGE( "Unable to create a temporary file to store DEX with " "Java classes.")
171           Иначе
172             Объявляет — size_t dex_file_size = (size_t)(&_binary_classes_dex_end - &_binary_classes_dex_start);
174             Если (!saveBytesToFile(tempPath, &_binary_classes_dex_start, dex_file_size))
176               Вызывает ALOGE("Unable to write to %s file.", tempPath.c_str())
177             Иначе
178               Объявляет — jstring dexPathString = env->NewStringUTF(tempPath.c_str());
180               Объявляет — jobject imclassloaderObj = env->NewObject(imclassloaderClass, constructor, dexPathString, classLoaderObj);
183               Вызывает env->DeleteLocalRef(dexPathString)
184               Записывает в targetClass значение static_cast<jclass>(env->CallObjectMethod( imclassloaderObj, loadClass, className))
186               Если (env->ExceptionCheck())
187                 Вызывает env->ExceptionDescribe()
188                 Вызывает env->ExceptionClear()
189                 Вызывает ALOGE("Unable to find %s class", name)
190               Иначе
191                 Вызывает env->RegisterNatives(targetClass, nativeMethods, nativeMethodsSize)
193                 Вызывает ALOGI("Using internal %s class from dex bytes.", name)
196               Если (imclassloaderObj)
197                 Вызывает env->DeleteLocalRef(imclassloaderObj)
200             Вызывает deleteFile(tempPath)
203       Иначе
204         Объявляет — jmethodID constructor = env->GetMethodID( imclassloaderClass, "<init>", "(Ljava/nio/ByteBuffer;Ljava/lang/ClassLoader;)V");
208         Объявляет — size_t dex_file_size = (size_t)(&_binary_classes_dex_end - &_binary_classes_dex_start);
210         Объявляет — auto byteBuffer = env->NewDirectByteBuffer( (void*)&_binary_classes_dex_start, dex_file_size);
212         Объявляет — jobject imclassloaderObj = env->NewObject( imclassloaderClass, constructor, byteBuffer, classLoaderObj);
215         Записывает в targetClass значение static_cast<jclass>( env->CallObjectMethod(imclassloaderObj, loadClass, className))
217         Если (env->ExceptionCheck())
218           Вызывает env->ExceptionDescribe()
219           Вызывает env->ExceptionClear()
220           Вызывает ALOGE("Unable to find %s class", name)
221         Иначе
222           Вызывает env->RegisterNatives(targetClass, nativeMethods, nativeMethodsSize)
224           Вызывает ALOGI("Using internal %s class from dex bytes.", name)
226         Если (imclassloaderObj)
227           Вызывает env->DeleteLocalRef(imclassloaderObj)
230       Если (imclassloaderClass)
231         Вызывает env->DeleteLocalRef(imclassloaderClass)
235 Вызывает env->DeleteLocalRef(className)
236 Возвращает targetClass
```

<a id="sym-1819989"></a>

## swappy::to_string

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Log.h, строка 58 · prototype

```
std::string swappy::to_string(int value)
```

[Разбор связанной реализации](symbols-1820.md#sym-1819342)

<a id="sym-1819990"></a>

## std::to_string

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/StringShim.h, строка 29 · function

```
std::string std::to_string(T value)
```

AST · строки 29–33

```
30 Объявляет — std::stringstream os;
31 Операция — os << value
32 Возвращает os.str()
```

<a id="sym-1819991"></a>

## std::to_wstring

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/StringShim.h, строка 35 · function

```
std::wstring std::to_wstring(T value)
```

AST · строки 35–39

```
36 Объявляет — std::wstringstream os;
37 Операция — os << value
38 Возвращает os.str()
```

<a id="sym-1819992"></a>

## std::stold

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/StringShim.h, строка 49 · function

```
long double std::stold(const std::string & str,std::size_t * pos=nullptr)
```

AST · строки 49–58

```
50 Объявляет — long double d;
51 Объявляет — std::stringstream is(str);
52 Объявляет — auto p0 = is.tellg();
53 Операция — is >> d
54 Если (pos != nullptr)
55   Записывает в *pos значение is.tellg() - p0
57 Возвращает d
```

<a id="sym-1819993"></a>

## gamesdk::Trace::Trace

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 40 · function

```
gamesdk::Trace::Trace()
```

Передаёт управление __android_log_print с аргументами ANDROID_LOG_INFO, "Trace", "Unable to load NDK tracing APIs". Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
41 Вызывает __android_log_print(ANDROID_LOG_INFO, "Trace", "Unable to load NDK tracing APIs")
```

<a id="sym-1819994"></a>

## gamesdk::Trace::Trace

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 45 · function

```
gamesdk::Trace::Trace(ATrace_beginSection_type beginSection,ATrace_endSection_type endSection,ATrace_isEnabled_type isEnabled,ATrace_beginAsyncSection_type beginAsyncSection,ATrace_endAsyncSection_type endAsyncSection,ATrace_setCounter_type setCounter)
```

AST · строки 45–55

```
50 Инициализирует — : ATrace_beginSection(beginSection), ATrace_endSection(endSection), ATrace_isEnabled(isEnabled), ATrace_beginAsyncSection(beginAsyncSection), ATrace_endAsyncSection(endAsyncSection), ATrace_setCounter(setCounter)
55 Пустое тело функции.
```

<a id="sym-1819995"></a>

## gamesdk::Trace::create

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 57 · function

```
std::unique_ptr<Trace> gamesdk::Trace::create()
```

AST · строки 57–100

```
58 Объявляет — void *libandroid = dlopen("libandroid.so", RTLD_NOW | RTLD_LOCAL);
59 Если (!libandroid)
60   Возвращает std::make_unique<Trace>()
63 Объявляет — auto beginSection = reinterpret_cast<ATrace_beginSection_type>( dlsym(libandroid, "ATrace_beginSection"));
65 Если (!beginSection)
66   Возвращает std::make_unique<Trace>()
69 Объявляет — auto endSection = reinterpret_cast<ATrace_endSection_type>( dlsym(libandroid, "ATrace_endSection"));
71 Если (!endSection)
72   Возвращает std::make_unique<Trace>()
75 Объявляет — auto isEnabled = reinterpret_cast<ATrace_isEnabled_type>( dlsym(libandroid, "ATrace_isEnabled"));
77 Если (!isEnabled)
78   Возвращает std::make_unique<Trace>()
81 Объявляет — auto setCounter = reinterpret_cast<ATrace_setCounter_type>( dlsym(libandroid, "ATrace_setCounter"));
86 Объявляет — auto beginAsyncSection = reinterpret_cast<ATrace_beginAsyncSection_type>( dlsym(libandroid, "ATrace_beginAsyncSection"));
92 Объявляет — auto endAsyncSection = reinterpret_cast<ATrace_endAsyncSection_type>( dlsym(libandroid, "ATrace_endAsyncSection"));
97 Возвращает std::make_unique<Trace>(beginSection, endSection, isEnabled, beginAsyncSection, endAsyncSection, setCounter)
```

<a id="sym-1819996"></a>

## gamesdk::Trace::isAvailable

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 102 · function

```
bool gamesdk::Trace::isAvailable() const
```

Результат определяет оператор != для левого операнда ATrace_beginSection и правого операнда nullptr.

AST · строки 102–102

```
102 Возвращает ATrace_beginSection != nullptr
```

<a id="sym-1819997"></a>

## gamesdk::Trace::isEnabled

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 104 · function

```
bool gamesdk::Trace::isEnabled() const
```

AST · строки 104–106

```
105 Возвращает (ATrace_isEnabled != nullptr) && ATrace_isEnabled()
```

<a id="sym-1819998"></a>

## gamesdk::Trace::beginSection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 108 · function

```
void gamesdk::Trace::beginSection(const char * name) const
```

AST · строки 108–114

```
109 Если (!ATrace_beginSection)
110   Завершает вызов без значения
113 Вызывает ATrace_beginSection(name)
```

<a id="sym-1819999"></a>

## gamesdk::Trace::endSection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 116 · function

```
void gamesdk::Trace::endSection() const
```

AST · строки 116–122

```
117 Если (!ATrace_endSection)
118   Завершает вызов без значения
121 Вызывает ATrace_endSection()
```

<a id="sym-1820000"></a>

## gamesdk::Trace::beginAsyncSection

Source/ThirdParty/GoogleGameSDK/gamesdk/src/common/Trace.h, строка 124 · function

```
void gamesdk::Trace::beginAsyncSection(const char * name,int64_t value)
```

AST · строки 124–130

```
125 Если (!ATrace_beginAsyncSection || !isEnabled())
126   Завершает вызов без значения
129 Вызывает ATrace_beginAsyncSection(name, value)
```

