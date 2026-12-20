# Fab

[Все модули](README.md)

## `` FabBrowserApi:AddToProject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DownloadUrl `` | `` FString `` | — | — |
| `` AssetMetadata `` | `` FFabAssetMetadata `` | out, reference, const | — |

`` /Script/Fab.FabBrowserApi:AddToProject ``

## `` FabBrowserApi:CopyToClipboard ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Content `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:CopyToClipboard ``

## `` FabBrowserApi:DragStart ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetMetadata `` | `` FFabAssetMetadata `` | out, reference, const | — |

`` /Script/Fab.FabBrowserApi:DragStart ``

## `` FabBrowserApi:GetApiVersion ``

В метаданных движка назначение этой функции не описано.

Результат — `` FFabApiVersion ``.

Флаги — Final, Native, Static, Public.

`` /Script/Fab.FabBrowserApi:GetApiVersion ``

## `` FabBrowserApi:GetAuthToken ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:GetAuthToken ``

## `` FabBrowserApi:GetRefreshToken ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:GetRefreshToken ``

## `` FabBrowserApi:GetSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` FFabFrontendSettings ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:GetSettings ``

## `` FabBrowserApi:GetUrl ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:GetUrl ``

## `` FabBrowserApi:InstallToEngine ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DownloadUrl `` | `` FString `` | — | — |
| `` AssetMetadata `` | `` FFabAssetMetadata `` | out, reference, const | — |

`` /Script/Fab.FabBrowserApi:InstallToEngine ``

## `` FabBrowserApi:InstallToProject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DownloadUrl `` | `` FString `` | — | — |
| `` AssetMetadata `` | `` FFabAssetMetadata `` | out, reference, const | — |

`` /Script/Fab.FabBrowserApi:InstallToProject ``

## `` FabBrowserApi:LogDisplay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Payload `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:LogDisplay ``

## `` FabBrowserApi:LogError ``

Log a message reported by the Fab web frontend.

Reached from JS as window.ue.fab.logerror / logwarning / logdisplay / logverbose — the web
bridge lowercases UFUNCTION names on both the CEF and the macOS WebKit backends. Payload is
either the frontend's captureError() JSON ({ message, stack, url, context }) or a plain
string; see FabWebLog.h.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Payload `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:LogError ``

## `` FabBrowserApi:LogVerbose ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Payload `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:LogVerbose ``

## `` FabBrowserApi:LogWarning ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Payload `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:LogWarning ``

## `` FabBrowserApi:Login ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:Login ``

## `` FabBrowserApi:Logout ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:Logout ``

## `` FabBrowserApi:OnDragInfoFailure ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetId `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:OnDragInfoFailure ``

## `` FabBrowserApi:OnDragInfoSuccess ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DownloadUrl `` | `` FString `` | — | — |
| `` AssetMetadata `` | `` FFabAssetMetadata `` | out, reference, const | — |

`` /Script/Fab.FabBrowserApi:OnDragInfoSuccess ``

## `` FabBrowserApi:OpenInNewTab ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Url `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:OpenInNewTab ``

## `` FabBrowserApi:OpenPluginSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:OpenPluginSettings ``

## `` FabBrowserApi:OpenUrlInBrowser ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Url `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:OpenUrlInBrowser ``

## `` FabBrowserApi:PluginOpened ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/Fab.FabBrowserApi:PluginOpened ``

## `` FabBrowserApi:RegisterCallbacks ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Callbacks `` | `` FFabCallbacks `` | out, reference, const | — |

`` /Script/Fab.FabBrowserApi:RegisterCallbacks ``

## `` FabBrowserApi:SetPreferredQualityTier ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PreferredQuality `` | `` FString `` | — | — |

`` /Script/Fab.FabBrowserApi:SetPreferredQualityTier ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomAffectDistanceFieldLighting ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomAffectDistanceFieldLighting ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomAlignToNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomAlignToNormal ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomRandomPitchAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomRandomPitchAngle ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomRandomYaw ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomRandomYaw ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaleX ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector2f `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaleX ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaleY ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector2f `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaleY ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaleZ ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector2f `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaleZ ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaling ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EFoliageScaling `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomScaling ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomStaticMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomStaticMesh ``

## `` InterchangeInstancedFoliageTypeFactoryNode:GetCustomWorldPositionOffsetDisableDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:GetCustomWorldPositionOffsetDisableDistance ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomAffectDistanceFieldLighting ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | const | — |
| `` bAddApplyDelegate `` | `` bool `` | const | `` true `` |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomAffectDistanceFieldLighting ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomAlignToNormal ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | const | — |
| `` bAddApplyDelegate `` | `` bool `` | const | `` true `` |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomAlignToNormal ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomRandomPitchAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` float `` | const | — |
| `` bAddApplyDelegate `` | `` bool `` | const | `` true `` |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomRandomPitchAngle ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomRandomYaw ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | const | — |
| `` bAddApplyDelegate `` | `` bool `` | const | `` true `` |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomRandomYaw ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaleX ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector2f `` | out, reference, const | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaleX ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaleY ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector2f `` | out, reference, const | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaleY ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaleZ ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FVector2f `` | out, reference, const | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaleZ ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaling ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` EFoliageScaling `` | const | — |
| `` bAddApplyDelegate `` | `` bool `` | const | `` true `` |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomScaling ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomStaticMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomStaticMesh ``

## `` InterchangeInstancedFoliageTypeFactoryNode:SetCustomWorldPositionOffsetDisableDistance ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | InstancedFoliageTypeFactory.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | const | — |
| `` bAddApplyDelegate `` | `` bool `` | const | `` true `` |

`` /Script/Fab.InterchangeInstancedFoliageTypeFactoryNode:SetCustomWorldPositionOffsetDisableDistance ``

