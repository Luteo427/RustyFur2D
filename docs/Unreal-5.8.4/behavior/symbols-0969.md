# Записи 968001–969000

[По модулям](README.md) · [Предыдущий том](symbols-0968.md) · [Следующий том](symbols-0970.md)

<a id="sym-968001"></a>

## TNonDesktopTargetPlatformBase::HasEditorOnlyData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 593 · function

```
bool TNonDesktopTargetPlatformBase::HasEditorOnlyData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 593–596

```
595 Возвращает false
```

<a id="sym-968002"></a>

## TNonDesktopTargetPlatformBase::IsServerOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 598 · function

```
bool TNonDesktopTargetPlatformBase::IsServerOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 598–601

```
600 Возвращает false
```

<a id="sym-968003"></a>

## TNonDesktopTargetPlatformBase::IsClientOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 603 · function

```
bool TNonDesktopTargetPlatformBase::IsClientOnly() const
```

AST · строки 603–606

```
605 Возвращает bIsClientOnly
```

<a id="sym-968004"></a>

## TNonDesktopTargetPlatformBase::IsRunningPlatform

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 608 · function

```
bool TNonDesktopTargetPlatformBase::IsRunningPlatform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 608–612

```
611 Возвращает false
```

<a id="sym-968005"></a>

## FTargetPlatformMerged::FTargetPlatformMerged

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 625 · function

```
FTargetPlatformMerged::FTargetPlatformMerged(ITargetPlatformSettings * InTargetPlatformSettings,ITargetPlatformControls * InTargetPlatformControls)
```

AST · строки 625–630

```
626 Инициализирует — : TargetPlatformSettings(InTargetPlatformSettings) , TargetPlatformControls(InTargetPlatformControls)
628 Пустое тело функции.
```

<a id="sym-968006"></a>

## FTargetPlatformMerged::AddDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 631 · function

```
bool FTargetPlatformMerged::AddDevice(const FString & DeviceName,bool bDefault)
```

Возвращает результат TargetPlatformControls->AddDevice с аргументами DeviceName, bDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает TargetPlatformControls->AddDevice(DeviceName, bDefault)
```

<a id="sym-968007"></a>

## FTargetPlatformMerged::AddDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 635 · function

```
bool FTargetPlatformMerged::AddDevice(const FString & DeviceId,const FString & DeviceUserFriendlyName,const FString & Username,const FString & Password,bool bDefault)
```

Возвращает результат TargetPlatformControls->AddDevice с аргументами DeviceId, DeviceUserFriendlyName, Username, Password, bDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает TargetPlatformControls->AddDevice(DeviceId, DeviceUserFriendlyName, Username, Password, bDefault)
```

<a id="sym-968008"></a>

## FTargetPlatformMerged::PlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 639 · function

```
FString FTargetPlatformMerged::PlatformName() const
```

Возвращает результат TargetPlatformControls->PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает TargetPlatformControls->PlatformName()
```

<a id="sym-968009"></a>

## FTargetPlatformMerged::DisplayName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 643 · function

```
FText FTargetPlatformMerged::DisplayName() const
```

Возвращает результат TargetPlatformControls->DisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает TargetPlatformControls->DisplayName()
```

<a id="sym-968010"></a>

## FTargetPlatformMerged::CheckRequirements

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 647 · function

```
int32 FTargetPlatformMerged::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

Возвращает результат TargetPlatformControls->CheckRequirements с аргументами bProjectHasCode, Configuration, bRequiresAssetNativization, OutTutorialPath, OutDocumentationPath, CustomizedLogMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает TargetPlatformControls->CheckRequirements(bProjectHasCode, Configuration, bRequiresAssetNativization, OutTutorialPath, OutDocumentationPath, CustomizedLogMessage)
```

<a id="sym-968011"></a>

## FTargetPlatformMerged::RequiresTempTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 651 · function

```
bool FTargetPlatformMerged::RequiresTempTarget(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FText & OutReason) const
```

Возвращает результат TargetPlatformControls->RequiresTempTarget с аргументами bProjectHasCode, Configuration, bRequiresAssetNativization, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает TargetPlatformControls->RequiresTempTarget(bProjectHasCode, Configuration, bRequiresAssetNativization, OutReason)
```

<a id="sym-968012"></a>

## FTargetPlatformMerged::GetTargetPlatformInfo

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 655 · function

```
const PlatformInfo::FTargetPlatformInfo & FTargetPlatformMerged::GetTargetPlatformInfo() const
```

Возвращает результат TargetPlatformControls->GetTargetPlatformInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 655–658

```
657 Возвращает TargetPlatformControls->GetTargetPlatformInfo()
```

<a id="sym-968013"></a>

## FTargetPlatformMerged::GetPlatformInfo

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 659 · function

```
const FDataDrivenPlatformInfo & FTargetPlatformMerged::GetPlatformInfo() const
```

Возвращает результат TargetPlatformControls->GetPlatformInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 659–662

```
661 Возвращает TargetPlatformControls->GetPlatformInfo()
```

<a id="sym-968014"></a>

## FTargetPlatformMerged::GetConfigSystem

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 663 · function

```
FConfigCacheIni * FTargetPlatformMerged::GetConfigSystem() const
```

Возвращает результат TargetPlatformSettings->GetConfigSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает TargetPlatformSettings->GetConfigSystem()
```

<a id="sym-968015"></a>

## FTargetPlatformMerged::IniPlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 667 · function

```
FString FTargetPlatformMerged::IniPlatformName() const
```

Возвращает результат TargetPlatformSettings->IniPlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает TargetPlatformSettings->IniPlatformName()
```

<a id="sym-968016"></a>

## FTargetPlatformMerged::CookingDeviceProfileName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 671 · function

```
FString FTargetPlatformMerged::CookingDeviceProfileName() const
```

Возвращает результат TargetPlatformControls->CookingDeviceProfileName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает TargetPlatformControls->CookingDeviceProfileName()
```

<a id="sym-968017"></a>

## FTargetPlatformMerged::EnableDeviceCheck

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 675 · function

```
void FTargetPlatformMerged::EnableDeviceCheck(bool OnOff)
```

Передаёт управление TargetPlatformControls->EnableDeviceCheck с аргументами OnOff. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает TargetPlatformControls->EnableDeviceCheck(OnOff)
```

<a id="sym-968018"></a>

## FTargetPlatformMerged::GetAllDevices

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 679 · function

```
void FTargetPlatformMerged::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

Передаёт управление TargetPlatformControls->GetAllDevices с аргументами OutDevices. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает TargetPlatformControls->GetAllDevices(OutDevices)
```

<a id="sym-968019"></a>

## FTargetPlatformMerged::RefreshAllDevices

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 683 · function

```
void FTargetPlatformMerged::RefreshAllDevices()
```

Передаёт управление TargetPlatformControls->RefreshAllDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 683–686

```
685 Вызывает TargetPlatformControls->RefreshAllDevices()
```

<a id="sym-968020"></a>

## FTargetPlatformMerged::GetZlibReplacementFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 687 · function

```
FName FTargetPlatformMerged::GetZlibReplacementFormat() const
```

Возвращает результат TargetPlatformControls->GetZlibReplacementFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает TargetPlatformControls->GetZlibReplacementFormat()
```

<a id="sym-968021"></a>

## FTargetPlatformMerged::GetMemoryMappingAlignment

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 691 · function

```
int64 FTargetPlatformMerged::GetMemoryMappingAlignment() const
```

Возвращает результат TargetPlatformControls->GetMemoryMappingAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает TargetPlatformControls->GetMemoryMappingAlignment()
```

<a id="sym-968022"></a>

## FTargetPlatformMerged::GenerateStreamingInstallManifest

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 695 · function

```
bool FTargetPlatformMerged::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Возвращает результат TargetPlatformControls->GenerateStreamingInstallManifest с аргументами PakchunkMap, PakchunkIndicesInUse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает TargetPlatformControls->GenerateStreamingInstallManifest(PakchunkMap, PakchunkIndicesInUse)
```

<a id="sym-968023"></a>

## FTargetPlatformMerged::GetDefaultDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 699 · function

```
ITargetDevicePtr FTargetPlatformMerged::GetDefaultDevice() const
```

Возвращает результат TargetPlatformControls->GetDefaultDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает TargetPlatformControls->GetDefaultDevice()
```

<a id="sym-968024"></a>

## FTargetPlatformMerged::GetDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 703 · function

```
ITargetDevicePtr FTargetPlatformMerged::GetDevice(const FTargetDeviceId & DeviceId)
```

Возвращает результат TargetPlatformControls->GetDevice с аргументами DeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает TargetPlatformControls->GetDevice(DeviceId)
```

<a id="sym-968025"></a>

## FTargetPlatformMerged::HasEditorOnlyData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 707 · function

```
bool FTargetPlatformMerged::HasEditorOnlyData() const
```

Возвращает результат TargetPlatformControls->HasEditorOnlyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает TargetPlatformControls->HasEditorOnlyData()
```

<a id="sym-968026"></a>

## FTargetPlatformMerged::AllowsEditorObjects

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 711 · function

```
bool FTargetPlatformMerged::AllowsEditorObjects() const
```

Возвращает результат TargetPlatformControls->AllowsEditorObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–714

```
713 Возвращает TargetPlatformControls->AllowsEditorObjects()
```

<a id="sym-968027"></a>

## FTargetPlatformMerged::AllowsDevelopmentObjects

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 715 · function

```
bool FTargetPlatformMerged::AllowsDevelopmentObjects() const
```

Возвращает результат TargetPlatformControls->AllowsDevelopmentObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает TargetPlatformControls->AllowsDevelopmentObjects()
```

<a id="sym-968028"></a>

## FTargetPlatformMerged::IsClientOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 719 · function

```
bool FTargetPlatformMerged::IsClientOnly() const
```

Возвращает результат TargetPlatformControls->IsClientOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–722

```
721 Возвращает TargetPlatformControls->IsClientOnly()
```

<a id="sym-968029"></a>

## FTargetPlatformMerged::IsLittleEndian

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 723 · function

```
bool FTargetPlatformMerged::IsLittleEndian() const
```

Возвращает результат TargetPlatformControls->IsLittleEndian без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает TargetPlatformControls->IsLittleEndian()
```

<a id="sym-968030"></a>

## FTargetPlatformMerged::IsRunningPlatform

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 727 · function

```
bool FTargetPlatformMerged::IsRunningPlatform() const
```

Возвращает результат TargetPlatformSettings->IsRunningPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–730

```
729 Возвращает TargetPlatformSettings->IsRunningPlatform()
```

<a id="sym-968031"></a>

## FTargetPlatformMerged::IsServerOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 731 · function

```
bool FTargetPlatformMerged::IsServerOnly() const
```

Возвращает результат TargetPlatformControls->IsServerOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает TargetPlatformControls->IsServerOnly()
```

<a id="sym-968032"></a>

## FTargetPlatformMerged::IsEnabledForPlugin

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 735 · function

```
bool FTargetPlatformMerged::IsEnabledForPlugin(const IPlugin & Plugin) const
```

Возвращает результат TargetPlatformControls->IsEnabledForPlugin с аргументами Plugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает TargetPlatformControls->IsEnabledForPlugin(Plugin)
```

<a id="sym-968033"></a>

## FTargetPlatformMerged::CanSupportRemoteShaderCompile

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 739 · function

```
bool FTargetPlatformMerged::CanSupportRemoteShaderCompile() const
```

Возвращает результат TargetPlatformControls->CanSupportRemoteShaderCompile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает TargetPlatformControls->CanSupportRemoteShaderCompile()
```

<a id="sym-968034"></a>

## FTargetPlatformMerged::GetShaderCompilerDependencies

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 743 · function

```
void FTargetPlatformMerged::GetShaderCompilerDependencies(TArray<FString> & OutDependencies) const
```

Передаёт управление TargetPlatformControls->GetShaderCompilerDependencies с аргументами OutDependencies. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает TargetPlatformControls->GetShaderCompilerDependencies(OutDependencies)
```

<a id="sym-968035"></a>

## FTargetPlatformMerged::IsSdkInstalled

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 747 · function

```
bool FTargetPlatformMerged::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

Возвращает результат TargetPlatformControls->IsSdkInstalled с аргументами bProjectHasCode, OutDocumentationPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает TargetPlatformControls->IsSdkInstalled(bProjectHasCode, OutDocumentationPath)
```

<a id="sym-968036"></a>

## FTargetPlatformMerged::RequiresCookedData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 751 · function

```
bool FTargetPlatformMerged::RequiresCookedData() const
```

Возвращает результат TargetPlatformControls->RequiresCookedData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает TargetPlatformControls->RequiresCookedData()
```

<a id="sym-968037"></a>

## FTargetPlatformMerged::RequiresOriginalReleaseVersionForPatch

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 755 · function

```
bool FTargetPlatformMerged::RequiresOriginalReleaseVersionForPatch() const
```

Возвращает результат TargetPlatformControls->RequiresOriginalReleaseVersionForPatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает TargetPlatformControls->RequiresOriginalReleaseVersionForPatch()
```

<a id="sym-968038"></a>

## FTargetPlatformMerged::HasNonTrivialPatchGeneration

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 759 · function

```
bool FTargetPlatformMerged::HasNonTrivialPatchGeneration() const
```

Возвращает результат TargetPlatformControls->HasNonTrivialPatchGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает TargetPlatformControls->HasNonTrivialPatchGeneration()
```

<a id="sym-968039"></a>

## FTargetPlatformMerged::HasSecurePackageFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 763 · function

```
bool FTargetPlatformMerged::HasSecurePackageFormat() const
```

Возвращает результат TargetPlatformControls->HasSecurePackageFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает TargetPlatformControls->HasSecurePackageFormat()
```

<a id="sym-968040"></a>

## FTargetPlatformMerged::RequiresUserCredentials

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 767 · function

```
EPlatformAuthentication FTargetPlatformMerged::RequiresUserCredentials() const
```

Возвращает результат TargetPlatformControls->RequiresUserCredentials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает TargetPlatformControls->RequiresUserCredentials()
```

<a id="sym-968041"></a>

## FTargetPlatformMerged::SupportsAutoSDK

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 771 · function

```
bool FTargetPlatformMerged::SupportsAutoSDK() const
```

Возвращает результат TargetPlatformControls->SupportsAutoSDK без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает TargetPlatformControls->SupportsAutoSDK()
```

<a id="sym-968042"></a>

## FTargetPlatformMerged::SupportsBuildTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 775 · function

```
bool FTargetPlatformMerged::SupportsBuildTarget(EBuildTargetType TargetType) const
```

Возвращает результат TargetPlatformControls->SupportsBuildTarget с аргументами TargetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает TargetPlatformControls->SupportsBuildTarget(TargetType)
```

<a id="sym-968043"></a>

## FTargetPlatformMerged::GetRuntimePlatformType

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 779 · function

```
EBuildTargetType FTargetPlatformMerged::GetRuntimePlatformType() const
```

Возвращает результат TargetPlatformControls->GetRuntimePlatformType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает TargetPlatformControls->GetRuntimePlatformType()
```

<a id="sym-968044"></a>

## FTargetPlatformMerged::SupportsFeature

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 783 · function

```
bool FTargetPlatformMerged::SupportsFeature(ETargetPlatformFeatures Feature) const
```

Возвращает результат TargetPlatformSettings->SupportsFeature с аргументами Feature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает TargetPlatformSettings->SupportsFeature(Feature)
```

<a id="sym-968045"></a>

## FTargetPlatformMerged::SupportsValueForType

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 787 · function

```
bool FTargetPlatformMerged::SupportsValueForType(FName SupportedType,FName RequiredSupportedValue) const
```

Возвращает результат TargetPlatformSettings->SupportsValueForType с аргументами SupportedType, RequiredSupportedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает TargetPlatformSettings->SupportsValueForType(SupportedType, RequiredSupportedValue)
```

<a id="sym-968046"></a>

## FTargetPlatformMerged::UsesForwardShading

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 791 · function

```
bool FTargetPlatformMerged::UsesForwardShading() const
```

Возвращает результат TargetPlatformSettings->UsesForwardShading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает TargetPlatformSettings->UsesForwardShading()
```

<a id="sym-968047"></a>

## FTargetPlatformMerged::UsesDBuffer

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 795 · function

```
bool FTargetPlatformMerged::UsesDBuffer() const
```

Возвращает результат TargetPlatformSettings->UsesDBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает TargetPlatformSettings->UsesDBuffer()
```

<a id="sym-968048"></a>

## FTargetPlatformMerged::UsesBasePassVelocity

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 799 · function

```
bool FTargetPlatformMerged::UsesBasePassVelocity() const
```

Возвращает результат TargetPlatformSettings->UsesBasePassVelocity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает TargetPlatformSettings->UsesBasePassVelocity()
```

<a id="sym-968049"></a>

## FTargetPlatformMerged::UsesSelectiveBasePassOutputs

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 803 · function

```
bool FTargetPlatformMerged::UsesSelectiveBasePassOutputs() const
```

Возвращает результат TargetPlatformSettings->UsesSelectiveBasePassOutputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает TargetPlatformSettings->UsesSelectiveBasePassOutputs()
```

<a id="sym-968050"></a>

## FTargetPlatformMerged::ShouldStripNaniteFallbackMeshes

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 807 · function

```
bool FTargetPlatformMerged::ShouldStripNaniteFallbackMeshes() const
```

Возвращает результат TargetPlatformSettings->ShouldStripNaniteFallbackMeshes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает TargetPlatformSettings->ShouldStripNaniteFallbackMeshes()
```

<a id="sym-968051"></a>

## FTargetPlatformMerged::UsesDistanceFields

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 811 · function

```
bool FTargetPlatformMerged::UsesDistanceFields() const
```

Возвращает результат TargetPlatformSettings->UsesDistanceFields без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает TargetPlatformSettings->UsesDistanceFields()
```

<a id="sym-968052"></a>

## FTargetPlatformMerged::UsesRayTracing

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 815 · function

```
bool FTargetPlatformMerged::UsesRayTracing() const
```

Возвращает результат TargetPlatformSettings->UsesRayTracing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает TargetPlatformSettings->UsesRayTracing()
```

<a id="sym-968053"></a>

## FTargetPlatformMerged::GetRayTracingMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 819 · function

```
ERayTracingRuntimeMode FTargetPlatformMerged::GetRayTracingMode() const
```

Возвращает результат TargetPlatformSettings->GetRayTracingMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает TargetPlatformSettings->GetRayTracingMode()
```

<a id="sym-968054"></a>

## FTargetPlatformMerged::GetSupportedHardwareMask

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 823 · function

```
uint32 FTargetPlatformMerged::GetSupportedHardwareMask() const
```

Возвращает результат TargetPlatformSettings->GetSupportedHardwareMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–826

```
825 Возвращает TargetPlatformSettings->GetSupportedHardwareMask()
```

<a id="sym-968055"></a>

## FTargetPlatformMerged::GetStaticMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 827 · function

```
EOfflineBVHMode FTargetPlatformMerged::GetStaticMeshOfflineBVHMode() const
```

Возвращает результат TargetPlatformSettings->GetStaticMeshOfflineBVHMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает TargetPlatformSettings->GetStaticMeshOfflineBVHMode()
```

<a id="sym-968056"></a>

## FTargetPlatformMerged::GetStaticMeshOfflineBVHCompression

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 831 · function

```
bool FTargetPlatformMerged::GetStaticMeshOfflineBVHCompression() const
```

Возвращает результат TargetPlatformSettings->GetStaticMeshOfflineBVHCompression без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает TargetPlatformSettings->GetStaticMeshOfflineBVHCompression()
```

<a id="sym-968057"></a>

## FTargetPlatformMerged::GetSkeletalMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 835 · function

```
EOfflineBVHMode FTargetPlatformMerged::GetSkeletalMeshOfflineBVHMode() const
```

Возвращает результат TargetPlatformSettings->GetSkeletalMeshOfflineBVHMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–838

```
837 Возвращает TargetPlatformSettings->GetSkeletalMeshOfflineBVHMode()
```

<a id="sym-968058"></a>

## FTargetPlatformMerged::ForcesSimpleSkyDiffuse

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 839 · function

```
bool FTargetPlatformMerged::ForcesSimpleSkyDiffuse() const
```

Возвращает результат TargetPlatformSettings->ForcesSimpleSkyDiffuse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает TargetPlatformSettings->ForcesSimpleSkyDiffuse()
```

<a id="sym-968059"></a>

## FTargetPlatformMerged::VelocityEncodeDepth

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 843 · function

```
bool FTargetPlatformMerged::VelocityEncodeDepth() const
```

Возвращает результат TargetPlatformSettings->VelocityEncodeDepth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает TargetPlatformSettings->VelocityEncodeDepth()
```

<a id="sym-968060"></a>

## FTargetPlatformMerged::GetDownSampleMeshDistanceFieldDivider

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 847 · function

```
float FTargetPlatformMerged::GetDownSampleMeshDistanceFieldDivider() const
```

Возвращает результат TargetPlatformSettings->GetDownSampleMeshDistanceFieldDivider без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает TargetPlatformSettings->GetDownSampleMeshDistanceFieldDivider()
```

<a id="sym-968061"></a>

## FTargetPlatformMerged::GetHeightFogModeForOpaque

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 851 · function

```
int32 FTargetPlatformMerged::GetHeightFogModeForOpaque() const
```

Возвращает результат TargetPlatformSettings->GetHeightFogModeForOpaque без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает TargetPlatformSettings->GetHeightFogModeForOpaque()
```

<a id="sym-968062"></a>

## FTargetPlatformMerged::UsesMobileDBuffer

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 855 · function

```
bool FTargetPlatformMerged::UsesMobileDBuffer() const
```

Возвращает результат TargetPlatformSettings->UsesMobileDBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает TargetPlatformSettings->UsesMobileDBuffer()
```

<a id="sym-968063"></a>

## FTargetPlatformMerged::UsesASTCHDR

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 859 · function

```
bool FTargetPlatformMerged::UsesASTCHDR() const
```

Возвращает результат TargetPlatformSettings->UsesASTCHDR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает TargetPlatformSettings->UsesASTCHDR()
```

<a id="sym-968064"></a>

## FTargetPlatformMerged::GetFallbackASTCHDR

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 863 · function

```
FName FTargetPlatformMerged::GetFallbackASTCHDR() const
```

Возвращает результат TargetPlatformSettings->GetFallbackASTCHDR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает TargetPlatformSettings->GetFallbackASTCHDR()
```

<a id="sym-968065"></a>

## FTargetPlatformMerged::GetAllPossibleShaderFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 867 · function

```
void FTargetPlatformMerged::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

Передаёт управление TargetPlatformSettings->GetAllPossibleShaderFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 867–870

```
869 Вызывает TargetPlatformSettings->GetAllPossibleShaderFormats(OutFormats)
```

<a id="sym-968066"></a>

## FTargetPlatformMerged::GetAllTargetedShaderFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 871 · function

```
void FTargetPlatformMerged::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

Передаёт управление TargetPlatformSettings->GetAllTargetedShaderFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 871–874

```
873 Вызывает TargetPlatformSettings->GetAllTargetedShaderFormats(OutFormats)
```

<a id="sym-968067"></a>

## FTargetPlatformMerged::GetRayTracingShaderFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 875 · function

```
void FTargetPlatformMerged::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

Передаёт управление TargetPlatformSettings->GetRayTracingShaderFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает TargetPlatformSettings->GetRayTracingShaderFormats(OutFormats)
```

<a id="sym-968068"></a>

## FTargetPlatformMerged::GetPossibleArchitectures

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 879 · function

```
void FTargetPlatformMerged::GetPossibleArchitectures(TArray<FString> & OutArchitectures) const
```

Передаёт управление TargetPlatformSettings->GetPossibleArchitectures с аргументами OutArchitectures. Сам вызов записан как отдельная инструкция.

AST · строки 879–882

```
881 Вызывает TargetPlatformSettings->GetPossibleArchitectures(OutArchitectures)
```

<a id="sym-968069"></a>

## FTargetPlatformMerged::GetHostArchitecture

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 883 · function

```
FString FTargetPlatformMerged::GetHostArchitecture() const
```

Возвращает результат TargetPlatformSettings->GetHostArchitecture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает TargetPlatformSettings->GetHostArchitecture()
```

<a id="sym-968070"></a>

## FTargetPlatformMerged::GetPlatformSpecificProjectAnalytics

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 887 · function

```
void FTargetPlatformMerged::GetPlatformSpecificProjectAnalytics(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

Передаёт управление TargetPlatformControls->GetPlatformSpecificProjectAnalytics с аргументами AnalyticsParamArray. Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает TargetPlatformControls->GetPlatformSpecificProjectAnalytics(AnalyticsParamArray)
```

<a id="sym-968071"></a>

## FTargetPlatformMerged::GetPhysicsFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 892 · function

```
FName FTargetPlatformMerged::GetPhysicsFormat(class UBodySetup * Body) const
```

Возвращает результат TargetPlatformControls->GetPhysicsFormat с аргументами Body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–895

```
894 Возвращает TargetPlatformControls->GetPhysicsFormat(Body)
```

<a id="sym-968072"></a>

## FTargetPlatformMerged::GetReflectionCaptureFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 896 · function

```
void FTargetPlatformMerged::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

Передаёт управление TargetPlatformSettings->GetReflectionCaptureFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 896–899

```
898 Вызывает TargetPlatformSettings->GetReflectionCaptureFormats(OutFormats)
```

<a id="sym-968073"></a>

## FTargetPlatformMerged::GetShaderFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 900 · function

```
void FTargetPlatformMerged::GetShaderFormatModuleHints(TArray<FName> & OutModuleNames) const
```

Передаёт управление TargetPlatformSettings->GetShaderFormatModuleHints с аргументами OutModuleNames. Сам вызов записан как отдельная инструкция.

AST · строки 900–903

```
902 Вызывает TargetPlatformSettings->GetShaderFormatModuleHints(OutModuleNames)
```

<a id="sym-968074"></a>

## FTargetPlatformMerged::GetTextureFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 904 · function

```
void FTargetPlatformMerged::GetTextureFormats(const class UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

Передаёт управление TargetPlatformControls->GetTextureFormats с аргументами Texture, OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 904–907

```
906 Вызывает TargetPlatformControls->GetTextureFormats(Texture, OutFormats)
```

<a id="sym-968075"></a>

## FTargetPlatformMerged::GetTextureSizeLimits

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 909 · function

```
void FTargetPlatformMerged::GetTextureSizeLimits(uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes) const
```

Передаёт управление TargetPlatformControls->GetTextureSizeLimits с аргументами OutMaximumSurfaceBytes,OutMaximumPackageBytes. Сам вызов записан как отдельная инструкция.

AST · строки 909–912

```
911 Вызывает TargetPlatformControls->GetTextureSizeLimits(OutMaximumSurfaceBytes,OutMaximumPackageBytes)
```

<a id="sym-968076"></a>

## FTargetPlatformMerged::GetTextureFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 914 · function

```
void FTargetPlatformMerged::GetTextureFormatModuleHints(TArray<FName> & OutModuleNames) const
```

Передаёт управление TargetPlatformControls->GetTextureFormatModuleHints с аргументами OutModuleNames. Сам вызов записан как отдельная инструкция.

AST · строки 914–917

```
916 Вызывает TargetPlatformControls->GetTextureFormatModuleHints(OutModuleNames)
```

<a id="sym-968077"></a>

## FTargetPlatformMerged::FinalizeVirtualTextureLayerFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 918 · function

```
FName FTargetPlatformMerged::FinalizeVirtualTextureLayerFormat(FName Format) const
```

Возвращает результат TargetPlatformControls->FinalizeVirtualTextureLayerFormat с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает TargetPlatformControls->FinalizeVirtualTextureLayerFormat(Format)
```

<a id="sym-968078"></a>

## FTargetPlatformMerged::SupportsLQCompressionTextureFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 922 · function

```
bool FTargetPlatformMerged::SupportsLQCompressionTextureFormat() const
```

Возвращает результат TargetPlatformControls->SupportsLQCompressionTextureFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает TargetPlatformControls->SupportsLQCompressionTextureFormat()
```

<a id="sym-968079"></a>

## FTargetPlatformMerged::GetWaveFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 926 · function

```
FName FTargetPlatformMerged::GetWaveFormat(const class USoundWave * Wave) const
```

Возвращает результат TargetPlatformControls->GetWaveFormat с аргументами Wave. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–929

```
928 Возвращает TargetPlatformControls->GetWaveFormat(Wave)
```

<a id="sym-968080"></a>

## FTargetPlatformMerged::GetAllWaveFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 930 · function

```
void FTargetPlatformMerged::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

Передаёт управление TargetPlatformControls->GetAllWaveFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 930–933

```
932 Вызывает TargetPlatformControls->GetAllWaveFormats(OutFormats)
```

<a id="sym-968081"></a>

## FTargetPlatformMerged::GetWaveFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 934 · function

```
void FTargetPlatformMerged::GetWaveFormatModuleHints(TArray<FName> & OutModuleNames) const
```

Передаёт управление TargetPlatformControls->GetWaveFormatModuleHints с аргументами OutModuleNames. Сам вызов записан как отдельная инструкция.

AST · строки 934–937

```
936 Вызывает TargetPlatformControls->GetWaveFormatModuleHints(OutModuleNames)
```

<a id="sym-968082"></a>

## FTargetPlatformMerged::AllowAudioVisualData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 938 · function

```
bool FTargetPlatformMerged::AllowAudioVisualData() const
```

Возвращает результат TargetPlatformControls->AllowAudioVisualData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–941

```
940 Возвращает TargetPlatformControls->AllowAudioVisualData()
```

<a id="sym-968083"></a>

## FTargetPlatformMerged::AllowObject

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 942 · function

```
bool FTargetPlatformMerged::AllowObject(const class UObject * Object) const
```

Возвращает результат TargetPlatformControls->AllowObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает TargetPlatformControls->AllowObject(Object)
```

<a id="sym-968084"></a>

## FTargetPlatformMerged::GetTextureLODSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 946 · function

```
const class UTextureLODSettings & FTargetPlatformMerged::GetTextureLODSettings() const
```

Возвращает результат TargetPlatformSettings->GetTextureLODSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 946–949

```
948 Возвращает TargetPlatformSettings->GetTextureLODSettings()
```

<a id="sym-968085"></a>

## FTargetPlatformMerged::RegisterTextureLODSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 950 · function

```
void FTargetPlatformMerged::RegisterTextureLODSettings(const class UTextureLODSettings * InTextureLODSettings)
```

Передаёт управление TargetPlatformSettings->RegisterTextureLODSettings с аргументами InTextureLODSettings. Сам вызов записан как отдельная инструкция.

AST · строки 950–953

```
952 Вызывает TargetPlatformSettings->RegisterTextureLODSettings(InTextureLODSettings)
```

<a id="sym-968086"></a>

## FTargetPlatformMerged::GetStaticMeshLODSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 954 · function

```
const class FStaticMeshLODSettings & FTargetPlatformMerged::GetStaticMeshLODSettings() const
```

Возвращает результат TargetPlatformSettings->GetStaticMeshLODSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 954–957

```
956 Возвращает TargetPlatformSettings->GetStaticMeshLODSettings()
```

<a id="sym-968087"></a>

## FTargetPlatformMerged::GetMeshBuilderModuleName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 958 · function

```
FName FTargetPlatformMerged::GetMeshBuilderModuleName() const
```

Возвращает результат TargetPlatformControls->GetMeshBuilderModuleName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–961

```
960 Возвращает TargetPlatformControls->GetMeshBuilderModuleName()
```

<a id="sym-968088"></a>

## FTargetPlatformMerged::PackageBuild

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 963 · function

```
bool FTargetPlatformMerged::PackageBuild(const FString & InPackgeDirectory)
```

Возвращает результат TargetPlatformControls->PackageBuild с аргументами InPackgeDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–966

```
965 Возвращает TargetPlatformControls->PackageBuild(InPackgeDirectory)
```

<a id="sym-968089"></a>

## FTargetPlatformMerged::SupportsVariants

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 967 · function

```
bool FTargetPlatformMerged::SupportsVariants() const
```

Возвращает результат TargetPlatformControls->SupportsVariants без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–970

```
969 Возвращает TargetPlatformControls->SupportsVariants()
```

<a id="sym-968090"></a>

## FTargetPlatformMerged::GetVariantPriority

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 971 · function

```
float FTargetPlatformMerged::GetVariantPriority() const
```

Возвращает результат TargetPlatformControls->SupportsVariants без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–974

```
973 Возвращает TargetPlatformControls->SupportsVariants()
```

<a id="sym-968091"></a>

## FTargetPlatformMerged::SendLowerCaseFilePaths

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 975 · function

```
bool FTargetPlatformMerged::SendLowerCaseFilePaths() const
```

Возвращает результат TargetPlatformControls->SupportsVariants без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает TargetPlatformControls->SupportsVariants()
```

<a id="sym-968092"></a>

## FTargetPlatformMerged::GetBuildProjectSettingKeys

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 979 · function

```
void FTargetPlatformMerged::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

Передаёт управление TargetPlatformControls->GetBuildProjectSettingKeys с аргументами OutSection, InBoolKeys, InIntKeys, InStringKeys. Сам вызов записан как отдельная инструкция.

AST · строки 979–982

```
981 Вызывает TargetPlatformControls->GetBuildProjectSettingKeys(OutSection, InBoolKeys, InIntKeys, InStringKeys)
```

<a id="sym-968093"></a>

## FTargetPlatformMerged::GetPlatformOrdinal

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 983 · function

```
int32 FTargetPlatformMerged::GetPlatformOrdinal() const
```

Возвращает результат TargetPlatformControls->GetPlatformOrdinal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает TargetPlatformControls->GetPlatformOrdinal()
```

<a id="sym-968094"></a>

## FTargetPlatformMerged::GetCustomWidgetCreator

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 987 · function

```
TSharedPtr<IDeviceManagerCustomPlatformWidgetCreator> FTargetPlatformMerged::GetCustomWidgetCreator() const
```

Возвращает результат TargetPlatformControls->GetCustomWidgetCreator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–990

```
989 Возвращает TargetPlatformControls->GetCustomWidgetCreator()
```

<a id="sym-968095"></a>

## FTargetPlatformMerged::ShouldExpandTo32Bit

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 991 · function

```
bool FTargetPlatformMerged::ShouldExpandTo32Bit(const uint16 * Indices,const int32 NumIndices) const
```

Возвращает результат TargetPlatformControls->ShouldExpandTo32Bit с аргументами Indices, NumIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–994

```
993 Возвращает TargetPlatformControls->ShouldExpandTo32Bit(Indices, NumIndices)
```

<a id="sym-968096"></a>

## FTargetPlatformMerged::CopyFileToTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 995 · function

```
bool FTargetPlatformMerged::CopyFileToTarget(const FString & DeviceId,const FString & HostFilename,const FString & TargetFilename,const TMap<FString,FString> & CustomPlatformData)
```

Возвращает результат TargetPlatformControls->CopyFileToTarget с аргументами DeviceId, HostFilename, TargetFilename, CustomPlatformData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–998

```
997 Возвращает TargetPlatformControls->CopyFileToTarget(DeviceId, HostFilename, TargetFilename, CustomPlatformData)
```

<a id="sym-968097"></a>

## FTargetPlatformMerged::InitializeForCook

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 999 · function

```
void FTargetPlatformMerged::InitializeForCook()
```

Передаёт управление TargetPlatformControls->InitializeForCook без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 999–1002

```
1001 Вызывает TargetPlatformControls->InitializeForCook()
```

<a id="sym-968098"></a>

## FTargetPlatformMerged::GetExtraPackagesToCook

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 1003 · function

```
void FTargetPlatformMerged::GetExtraPackagesToCook(TArray<FName> & PackageNames) const
```

Передаёт управление TargetPlatformControls->GetExtraPackagesToCook с аргументами PackageNames. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает TargetPlatformControls->GetExtraPackagesToCook(PackageNames)
```

<a id="sym-968099"></a>

## FTargetPlatformMerged::InitializeHostPlatform

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 1007 · function

```
bool FTargetPlatformMerged::InitializeHostPlatform()
```

Возвращает результат TargetPlatformControls->InitializeHostPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1007–1010

```
1009 Возвращает TargetPlatformControls->InitializeHostPlatform()
```

<a id="sym-968100"></a>

## FTargetPlatformMerged::~FTargetPlatformMerged

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 1015 · prototype

```
FTargetPlatformMerged::~FTargetPlatformMerged()
```

Явное объявление · строки 1015–1015

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968101"></a>

## FTargetPlatformControlsBase::AddDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 25 · function

```
bool FTargetPlatformControlsBase::AddDevice(const FString & DeviceName,bool bDefault)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-968102"></a>

## FTargetPlatformControlsBase::AddDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 30 · function

```
bool FTargetPlatformControlsBase::AddDevice(const FString & DeviceId,const FString & DeviceUserFriendlyName,const FString & Username,const FString & Password,bool bDefault)
```

Возвращает результат AddDevice с аргументами DeviceId, bDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает AddDevice(DeviceId, bDefault)
```

<a id="sym-968103"></a>

## FTargetPlatformControlsBase::DisplayName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 35 · function

```
FText FTargetPlatformControlsBase::DisplayName() const
```

AST · строки 35–38

```
37 Возвращает PlatformInfo->DisplayName
```

<a id="sym-968104"></a>

## FTargetPlatformControlsBase::GetTargetPlatformInfo

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 40 · function

```
const PlatformInfo::FTargetPlatformInfo & FTargetPlatformControlsBase::GetTargetPlatformInfo() const
```

Границы Ctags · строки 40–43

```
42 Возвращает *PlatformInfo
```

<a id="sym-968105"></a>

## FTargetPlatformControlsBase::GetPlatformInfo

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 45 · function

```
const FDataDrivenPlatformInfo & FTargetPlatformControlsBase::GetPlatformInfo() const
```

Границы Ctags · строки 45–48

```
47 Возвращает *PlatformInfo->DataDrivenPlatformInfo
```

<a id="sym-968106"></a>

## FTargetPlatformControlsBase::IsEnabledForPlugin

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 50 · prototype

```
bool FTargetPlatformControlsBase::IsEnabledForPlugin(const IPlugin & Plugin) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967797)

<a id="sym-968107"></a>

## FTargetPlatformControlsBase::GetPlatformSpecificProjectAnalytics

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 51 · prototype

```
void FTargetPlatformControlsBase::GetPlatformSpecificProjectAnalytics(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967788)

<a id="sym-968108"></a>

## FTargetPlatformControlsBase::FinalizeVirtualTextureLayerFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 54 · function

```
FName FTargetPlatformControlsBase::FinalizeVirtualTextureLayerFormat(FName Format) const
```

AST · строки 54–57

```
56 Возвращает Format
```

<a id="sym-968109"></a>

## FTargetPlatformControlsBase::SupportsLQCompressionTextureFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 58 · function

```
bool FTargetPlatformControlsBase::SupportsLQCompressionTextureFormat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-968110"></a>

## FTargetPlatformControlsBase::PackageBuild

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 61 · function

```
bool FTargetPlatformControlsBase::PackageBuild(const FString & InPackgeDirectory)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-968111"></a>

## FTargetPlatformControlsBase::CanSupportRemoteShaderCompile

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 66 · function

```
bool FTargetPlatformControlsBase::CanSupportRemoteShaderCompile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-968112"></a>

## FTargetPlatformControlsBase::GetShaderCompilerDependencies

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 71 · function

```
void FTargetPlatformControlsBase::GetShaderCompilerDependencies(TArray<FString> & OutDependencies) const
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-968113"></a>

## FTargetPlatformControlsBase::AddDependencySCArrayHelper

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 76 · function

```
void FTargetPlatformControlsBase::AddDependencySCArrayHelper(TArray<FString> & OutDependencies,const FString & DependencyRelativePath)
```

AST · строки 76–82

```
78 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
79 Объявляет — FString DependencyAbsolutePath = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*(FPaths::EngineDir() / DependencyRelativePath));
80 Вызывает FPaths::NormalizeDirectoryName(DependencyAbsolutePath)
81 Вызывает OutDependencies.AddUnique(DependencyAbsolutePath)
```

<a id="sym-968114"></a>

## FTargetPlatformControlsBase::IsSdkInstalled

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 84 · function

```
bool FTargetPlatformControlsBase::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-968115"></a>

## FTargetPlatformControlsBase::CheckRequirements

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 89 · function

```
int32 FTargetPlatformControlsBase::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

AST · строки 89–97

```
91 Объявляет — int32 bReadyToBuild = ETargetPlatformReadyStatus::Ready;
92 Если (!IsSdkInstalled(bProjectHasCode, OutTutorialPath))
94   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::SDKNotFound
96 Возвращает bReadyToBuild
```

<a id="sym-968116"></a>

## FTargetPlatformControlsBase::RequiresTempTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 99 · prototype

```
bool FTargetPlatformControlsBase::RequiresTempTarget(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FText & OutReason) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967796)

<a id="sym-968117"></a>

## FTargetPlatformControlsBase::SupportsVariants

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 101 · function

```
bool FTargetPlatformControlsBase::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-968118"></a>

## FTargetPlatformControlsBase::GetVariantPriority

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 106 · function

```
float FTargetPlatformControlsBase::GetVariantPriority() const
```

AST · строки 106–109

```
108 Возвращает IsClientOnly() ? 0.0f : 0.2f
```

<a id="sym-968119"></a>

## FTargetPlatformControlsBase::SendLowerCaseFilePaths

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 111 · function

```
bool FTargetPlatformControlsBase::SendLowerCaseFilePaths() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-968120"></a>

## FTargetPlatformControlsBase::AllowsEditorObjects

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 116 · function

```
bool FTargetPlatformControlsBase::AllowsEditorObjects() const
```

Возвращает результат HasEditorOnlyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает HasEditorOnlyData()
```

<a id="sym-968121"></a>

## FTargetPlatformControlsBase::AllowsDevelopmentObjects

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 121 · function

```
bool FTargetPlatformControlsBase::AllowsDevelopmentObjects() const
```

Возвращает результат AllowsEditorObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает AllowsEditorObjects()
```

<a id="sym-968122"></a>

## FTargetPlatformControlsBase::GetBuildProjectSettingKeys

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 126 · function

```
void FTargetPlatformControlsBase::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

AST · строки 126–129

```
127 Пустое тело функции.
```

<a id="sym-968123"></a>

## FTargetPlatformControlsBase::GetPlatformOrdinal

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 131 · function

```
int32 FTargetPlatformControlsBase::GetPlatformOrdinal() const
```

AST · строки 131–134

```
133 Возвращает PlatformOrdinal
```

<a id="sym-968124"></a>

## FTargetPlatformControlsBase::GetCustomWidgetCreator

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 136 · prototype

```
TSharedPtr<IDeviceManagerCustomPlatformWidgetCreator> FTargetPlatformControlsBase::GetCustomWidgetCreator() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967798)

<a id="sym-968125"></a>

## FTargetPlatformControlsBase::ShouldExpandTo32Bit

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 138 · function

```
bool FTargetPlatformControlsBase::ShouldExpandTo32Bit(const uint16 * Indices,const int32 NumIndices) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–141

```
140 Возвращает false
```

<a id="sym-968126"></a>

## FTargetPlatformControlsBase::AllowAudioVisualData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 144 · function

```
bool FTargetPlatformControlsBase::AllowAudioVisualData() const
```

AST · строки 144–147

```
146 Возвращает !IsServerOnly()
```

<a id="sym-968127"></a>

## FTargetPlatformControlsBase::AllowObject

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 149 · function

```
bool FTargetPlatformControlsBase::AllowObject(const class UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-968128"></a>

## FTargetPlatformControlsBase::GetMeshBuilderModuleName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 154 · function

```
FName FTargetPlatformControlsBase::GetMeshBuilderModuleName() const
```

AST · строки 154–159

```
157 Объявляет — static const FName NAME_MeshBuilder(TEXT("MeshBuilder"));
158 Возвращает NAME_MeshBuilder
```

<a id="sym-968129"></a>

## FTargetPlatformControlsBase::GetTextureFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 162 · function

```
void FTargetPlatformControlsBase::GetTextureFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-968130"></a>

## FTargetPlatformControlsBase::GetWaveFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 166 · prototype

```
FName FTargetPlatformControlsBase::GetWaveFormat(const class USoundWave * Wave) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967803)

<a id="sym-968131"></a>

## FTargetPlatformControlsBase::GetAllWaveFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 168 · prototype

```
void FTargetPlatformControlsBase::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967804)

<a id="sym-968132"></a>

## FTargetPlatformControlsBase::GetWaveFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 170 · prototype

```
void FTargetPlatformControlsBase::GetWaveFormatModuleHints(TArray<FName> & OutModuleNames) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967805)

<a id="sym-968133"></a>

## FTargetPlatformControlsBase::GetTextureSizeLimitsDefault

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 172 · prototype

```
void FTargetPlatformControlsBase::GetTextureSizeLimitsDefault(FConfigCacheIni * ConfigSystem,uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes)
```

[Разбор связанной реализации](symbols-0968.md#sym-967806)

<a id="sym-968134"></a>

## FTargetPlatformControlsBase::GetTextureSizeLimits

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 175 · function

```
void FTargetPlatformControlsBase::GetTextureSizeLimits(uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes) const
```

AST · строки 175–178

```
177 Вызывает GetTextureSizeLimitsDefault(TargetPlatformSettings->GetConfigSystem(),OutMaximumSurfaceBytes,OutMaximumPackageBytes)
```

<a id="sym-968135"></a>

## FTargetPlatformControlsBase::CopyFileToTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 182 · function

```
bool FTargetPlatformControlsBase::CopyFileToTarget(const FString & TargetAddress,const FString & HostFilename,const FString & TargetFilename,const TMap<FString,FString> & CustomPlatformData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–185

```
184 Возвращает false
```

<a id="sym-968136"></a>

## FTargetPlatformControlsBase::InitializeForCook

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 187 · function

```
void FTargetPlatformControlsBase::InitializeForCook()
```

AST · строки 187–190

```
188 Пустое тело функции.
```

<a id="sym-968137"></a>

## FTargetPlatformControlsBase::GetExtraPackagesToCook

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 192 · function

```
void FTargetPlatformControlsBase::GetExtraPackagesToCook(TArray<FName> & PackageNames) const
```

AST · строки 192–195

```
193 Пустое тело функции.
```

<a id="sym-968138"></a>

## FTargetPlatformControlsBase::InitializeHostPlatform

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 197 · function

```
bool FTargetPlatformControlsBase::InitializeHostPlatform()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 197–201

```
200 Возвращает true
```

<a id="sym-968139"></a>

## FTargetPlatformControlsBase::FTargetPlatformControlsBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 204 · prototype

```
FTargetPlatformControlsBase::FTargetPlatformControlsBase(const PlatformInfo::FTargetPlatformInfo * const InPlatformInfo,ITargetPlatformSettings * TargetPlatformSettings)
```

[Разбор связанной реализации](symbols-0968.md#sym-967801)

<a id="sym-968140"></a>

## FTargetPlatformControlsBase::GetAudioFormatSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 210 · prototype

```
const Audio::FAudioFormatSettings & FTargetPlatformControlsBase::GetAudioFormatSettings() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967802)

<a id="sym-968141"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigBool

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 213 · prototype

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigBool(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967789)

Комментарий исходника

```
Analytics helper functions
```

<a id="sym-968142"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigInt

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 214 · prototype

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigInt(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967790)

<a id="sym-968143"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigFloat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 215 · prototype

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigFloat(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967791)

<a id="sym-968144"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigString

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 216 · prototype

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigString(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967792)

<a id="sym-968145"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigArray

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 217 · prototype

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigArray(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967793)

<a id="sym-968146"></a>

## FTargetPlatformControlsBase::HasDefaultBuildSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 222 · prototype

```
bool FTargetPlatformControlsBase::HasDefaultBuildSettings() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967799)

<a id="sym-968147"></a>

## FTargetPlatformControlsBase::DoProjectSettingsMatchDefault

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 223 · prototype

```
bool FTargetPlatformControlsBase::DoProjectSettingsMatchDefault(const FString & InPlatformName,const FString & InSection,const TArray<FString> * InBoolKeys,const TArray<FString> * InIntKeys,const TArray<FString> * InStringKeys)
```

[Разбор связанной реализации](symbols-0968.md#sym-967800)

<a id="sym-968148"></a>

## FTargetPlatformControlsBase::IsPluginEnabledForTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 224 · prototype

```
bool FTargetPlatformControlsBase::IsPluginEnabledForTarget(const IPlugin & Plugin,const struct FProjectDescriptor * Project,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType)
```

[Разбор связанной реализации](symbols-0968.md#sym-967794)

<a id="sym-968149"></a>

## TTargetPlatformControlsBase::IsUsable

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 236 · function

```
bool TTargetPlatformControlsBase::IsUsable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-968150"></a>

## TTargetPlatformControlsBase::TTargetPlatformControlsBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 244 · function

```
TTargetPlatformControlsBase::TTargetPlatformControlsBase(const PlatformInfo::FTargetPlatformInfo * const InPlatformInfo,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 244–249

```
245 Инициализирует — : FTargetPlatformControlsBase(InPlatformInfo, TargetPlatformSettings)
248 Вызывает check(TPlatformProperties::HasEditorOnlyData() != TPlatformProperties::RequiresCookedData())
```

<a id="sym-968151"></a>

## TTargetPlatformControlsBase::TTargetPlatformControlsBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 254 · function

```
TTargetPlatformControlsBase::TTargetPlatformControlsBase(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 254–265

```
255 Инициализирует — : TTargetPlatformControlsBase(new PlatformInfo::FTargetPlatformInfo( TPlatformProperties::IniPlatformName(), TPlatformProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TPlatformProperties::IsServerOnly() ? EBuildTargetType::Server : TPlatformProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("")), TargetPlatformSettings )
264 Пустое тело функции.
```

<a id="sym-968152"></a>

## TTargetPlatformControlsBase::HasEditorOnlyData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 267 · function

```
bool TTargetPlatformControlsBase::HasEditorOnlyData() const
```

Возвращает результат TPlatformProperties::HasEditorOnlyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает TPlatformProperties::HasEditorOnlyData()
```

<a id="sym-968153"></a>

## TTargetPlatformControlsBase::IsLittleEndian

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 272 · function

```
bool TTargetPlatformControlsBase::IsLittleEndian() const
```

Возвращает результат TPlatformProperties::IsLittleEndian без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает TPlatformProperties::IsLittleEndian()
```

<a id="sym-968154"></a>

## TTargetPlatformControlsBase::IsServerOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 277 · function

```
bool TTargetPlatformControlsBase::IsServerOnly() const
```

Возвращает результат TPlatformProperties::IsServerOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает TPlatformProperties::IsServerOnly()
```

<a id="sym-968155"></a>

## TTargetPlatformControlsBase::IsClientOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 282 · function

```
bool TTargetPlatformControlsBase::IsClientOnly() const
```

Возвращает результат TPlatformProperties::IsClientOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает TPlatformProperties::IsClientOnly()
```

<a id="sym-968156"></a>

## TTargetPlatformControlsBase::PlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 287 · function

```
FString TTargetPlatformControlsBase::PlatformName() const
```

AST · строки 287–293

```
290 Вызывает checkSlow(this->PlatformInfo->Name == TPlatformProperties::PlatformName())
292 Возвращает FString(TPlatformProperties::PlatformName())
```

<a id="sym-968157"></a>

## TTargetPlatformControlsBase::CookingDeviceProfileName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 295 · function

```
FString TTargetPlatformControlsBase::CookingDeviceProfileName() const
```

Возвращает результат PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–299

```
298 Возвращает PlatformName()
```

<a id="sym-968158"></a>

## TTargetPlatformControlsBase::RequiresCookedData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 301 · function

```
bool TTargetPlatformControlsBase::RequiresCookedData() const
```

Возвращает результат TPlatformProperties::RequiresCookedData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает TPlatformProperties::RequiresCookedData()
```

<a id="sym-968159"></a>

## TTargetPlatformControlsBase::RequiresOriginalReleaseVersionForPatch

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 306 · function

```
bool TTargetPlatformControlsBase::RequiresOriginalReleaseVersionForPatch() const
```

Возвращает результат TPlatformProperties::RequiresOriginalReleaseVersionForPatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает TPlatformProperties::RequiresOriginalReleaseVersionForPatch()
```

<a id="sym-968160"></a>

## TTargetPlatformControlsBase::HasNonTrivialPatchGeneration

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 311 · function

```
bool TTargetPlatformControlsBase::HasNonTrivialPatchGeneration() const
```

Возвращает результат TPlatformProperties::HasNonTrivialPatchGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает TPlatformProperties::HasNonTrivialPatchGeneration()
```

<a id="sym-968161"></a>

## TTargetPlatformControlsBase::HasSecurePackageFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 316 · function

```
bool TTargetPlatformControlsBase::HasSecurePackageFormat() const
```

Возвращает результат TPlatformProperties::HasSecurePackageFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает TPlatformProperties::HasSecurePackageFormat()
```

<a id="sym-968162"></a>

## TTargetPlatformControlsBase::RequiresUserCredentials

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 321 · function

```
EPlatformAuthentication TTargetPlatformControlsBase::RequiresUserCredentials() const
```

AST · строки 321–331

```
323 Если (TPlatformProperties::RequiresUserCredentials())
325   Возвращает EPlatformAuthentication::Always
327 Иначе
329   Возвращает EPlatformAuthentication::Never
```

<a id="sym-968163"></a>

## TTargetPlatformControlsBase::SupportsBuildTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 333 · function

```
bool TTargetPlatformControlsBase::SupportsBuildTarget(EBuildTargetType TargetType) const
```

Возвращает результат TPlatformProperties::SupportsBuildTarget с аргументами TargetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает TPlatformProperties::SupportsBuildTarget(TargetType)
```

<a id="sym-968164"></a>

## TTargetPlatformControlsBase::GetRuntimePlatformType

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 338 · function

```
EBuildTargetType TTargetPlatformControlsBase::GetRuntimePlatformType() const
```

AST · строки 338–346

```
340 Если (AllowsEditorObjects())
343   Возвращает EBuildTargetType::Editor
345 Возвращает PlatformInfo->PlatformType
```

<a id="sym-968165"></a>

## TTargetPlatformControlsBase::SupportsAutoSDK

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 348 · function

```
bool TTargetPlatformControlsBase::SupportsAutoSDK() const
```

Возвращает результат TPlatformProperties::SupportsAutoSDK без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает TPlatformProperties::SupportsAutoSDK()
```

<a id="sym-968166"></a>

## TTargetPlatformControlsBase::GetZlibReplacementFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 353 · function

```
FName TTargetPlatformControlsBase::GetZlibReplacementFormat() const
```

AST · строки 353–356

```
355 Возвращает TPlatformProperties::GetZlibReplacementFormat() != nullptr ? FName(TPlatformProperties::GetZlibReplacementFormat()) : NAME_Zlib
```

<a id="sym-968167"></a>

## TTargetPlatformControlsBase::GetMemoryMappingAlignment

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 358 · function

```
int64 TTargetPlatformControlsBase::GetMemoryMappingAlignment() const
```

Возвращает результат TPlatformProperties::GetMemoryMappingAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает TPlatformProperties::GetMemoryMappingAlignment()
```

<a id="sym-968168"></a>

## TTargetPlatformControlsBase::GetPhysicsFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 364 · function

```
FName TTargetPlatformControlsBase::GetPhysicsFormat(class UBodySetup * Body) const
```

AST · строки 364–367

```
366 Возвращает FName(TPlatformProperties::GetPhysicsFormat())
```

<a id="sym-968169"></a>

## TNonDesktopTargetPlatformControlsBase::TNonDesktopTargetPlatformControlsBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 376 · function

```
TNonDesktopTargetPlatformControlsBase::TNonDesktopTargetPlatformControlsBase(bool bInIsClientOnly,ITargetPlatformSettings * InTargetPlatformSettings,const TCHAR * CookFlavor=nullptr,const TCHAR * OverrideIniPlatformName=nullptr)
```

AST · строки 376–384

```
377 Инициализирует — : TTargetPlatformControlsBase<TPlatformProperties>(new PlatformInfo::FTargetPlatformInfo( OverrideIniPlatformName ? FString(OverrideIniPlatformName) : FString(TPlatformProperties::IniPlatformName()), bInIsClientOnly ? EBuildTargetType::Client : EBuildTargetType::Game, CookFlavor), InTargetPlatformSettings) , bIsClientOnly(bInIsClientOnly)
382 Пустое тело функции.
```

<a id="sym-968170"></a>

## TNonDesktopTargetPlatformControlsBase::PlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 385 · function

```
FString TNonDesktopTargetPlatformControlsBase::PlatformName() const
```

Возвращает результат this->PlatformInfo->Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–389

```
388 Возвращает this->PlatformInfo->Name.ToString()
```

<a id="sym-968171"></a>

## TNonDesktopTargetPlatformControlsBase::CookingDeviceProfileName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 391 · function

```
FString TNonDesktopTargetPlatformControlsBase::CookingDeviceProfileName() const
```

Возвращает результат this->PlatformInfo->IniPlatformName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–395

```
394 Возвращает this->PlatformInfo->IniPlatformName.ToString()
```

<a id="sym-968172"></a>

## TNonDesktopTargetPlatformControlsBase::HasEditorOnlyData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 397 · function

```
bool TNonDesktopTargetPlatformControlsBase::HasEditorOnlyData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 397–400

```
399 Возвращает false
```

<a id="sym-968173"></a>

## TNonDesktopTargetPlatformControlsBase::IsServerOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 402 · function

```
bool TNonDesktopTargetPlatformControlsBase::IsServerOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 402–405

```
404 Возвращает false
```

<a id="sym-968174"></a>

## TNonDesktopTargetPlatformControlsBase::IsClientOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformControlsBase.h, строка 407 · function

```
bool TNonDesktopTargetPlatformControlsBase::IsClientOnly() const
```

AST · строки 407–410

```
409 Возвращает bIsClientOnly
```

<a id="sym-968175"></a>

## FTargetPlatformSettingsBase::GetConfigSystem

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 17 · function

```
FConfigCacheIni * FTargetPlatformSettingsBase::GetConfigSystem() const
```

AST · строки 17–20

```
19 Возвращает FConfigCacheIni::ForPlatform(*IniPlatformName())
```

<a id="sym-968176"></a>

## FTargetPlatformSettingsBase::UsesForwardShading

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 22 · prototype

```
bool FTargetPlatformSettingsBase::UsesForwardShading() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967881)

<a id="sym-968177"></a>

## FTargetPlatformSettingsBase::UsesDBuffer

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 23 · prototype

```
bool FTargetPlatformSettingsBase::UsesDBuffer() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967882)

<a id="sym-968178"></a>

## FTargetPlatformSettingsBase::UsesBasePassVelocity

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 25 · prototype

```
bool FTargetPlatformSettingsBase::UsesBasePassVelocity() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967883)

<a id="sym-968179"></a>

## FTargetPlatformSettingsBase::VelocityEncodeDepth

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 26 · prototype

```
bool FTargetPlatformSettingsBase::VelocityEncodeDepth() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967884)

<a id="sym-968180"></a>

## FTargetPlatformSettingsBase::UsesSelectiveBasePassOutputs

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 27 · prototype

```
bool FTargetPlatformSettingsBase::UsesSelectiveBasePassOutputs() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967885)

<a id="sym-968181"></a>

## FTargetPlatformSettingsBase::ShouldStripNaniteFallbackMeshes

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 28 · prototype

```
bool FTargetPlatformSettingsBase::ShouldStripNaniteFallbackMeshes() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967886)

<a id="sym-968182"></a>

## FTargetPlatformSettingsBase::UsesDistanceFields

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 29 · prototype

```
bool FTargetPlatformSettingsBase::UsesDistanceFields() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967887)

<a id="sym-968183"></a>

## FTargetPlatformSettingsBase::UsesRayTracing

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 30 · prototype

```
bool FTargetPlatformSettingsBase::UsesRayTracing() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967888)

<a id="sym-968184"></a>

## FTargetPlatformSettingsBase::GetRayTracingMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 31 · prototype

```
ERayTracingRuntimeMode FTargetPlatformSettingsBase::GetRayTracingMode() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967889)

<a id="sym-968185"></a>

## FTargetPlatformSettingsBase::GetSupportedHardwareMask

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 32 · prototype

```
uint32 FTargetPlatformSettingsBase::GetSupportedHardwareMask() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967891)

<a id="sym-968186"></a>

## FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 33 · prototype

```
EOfflineBVHMode FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHMode() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967892)

<a id="sym-968187"></a>

## FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHCompression

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 34 · prototype

```
bool FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHCompression() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967893)

<a id="sym-968188"></a>

## FTargetPlatformSettingsBase::GetSkeletalMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 35 · prototype

```
EOfflineBVHMode FTargetPlatformSettingsBase::GetSkeletalMeshOfflineBVHMode() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967894)

<a id="sym-968189"></a>

## FTargetPlatformSettingsBase::ForcesSimpleSkyDiffuse

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 36 · prototype

```
bool FTargetPlatformSettingsBase::ForcesSimpleSkyDiffuse() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967895)

<a id="sym-968190"></a>

## FTargetPlatformSettingsBase::GetDownSampleMeshDistanceFieldDivider

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 37 · prototype

```
float FTargetPlatformSettingsBase::GetDownSampleMeshDistanceFieldDivider() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967896)

<a id="sym-968191"></a>

## FTargetPlatformSettingsBase::GetHeightFogModeForOpaque

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 38 · prototype

```
int32 FTargetPlatformSettingsBase::GetHeightFogModeForOpaque() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967897)

<a id="sym-968192"></a>

## FTargetPlatformSettingsBase::UsesMobileDBuffer

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 39 · prototype

```
bool FTargetPlatformSettingsBase::UsesMobileDBuffer() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967898)

<a id="sym-968193"></a>

## FTargetPlatformSettingsBase::UsesASTCHDR

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 40 · prototype

```
bool FTargetPlatformSettingsBase::UsesASTCHDR() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967899)

<a id="sym-968194"></a>

## FTargetPlatformSettingsBase::GetFallbackASTCHDR

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 41 · prototype

```
FName FTargetPlatformSettingsBase::GetFallbackASTCHDR() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967900)

<a id="sym-968195"></a>

## FTargetPlatformSettingsBase::GetRayTracingShaderFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 42 · prototype

```
void FTargetPlatformSettingsBase::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967901)

<a id="sym-968196"></a>

## FTargetPlatformSettingsBase::GetPossibleArchitectures

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 43 · prototype

```
void FTargetPlatformSettingsBase::GetPossibleArchitectures(TArray<FString> & OutArchitectures) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967902)

<a id="sym-968197"></a>

## FTargetPlatformSettingsBase::GetHostArchitecture

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 44 · prototype

```
FString FTargetPlatformSettingsBase::GetHostArchitecture() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967903)

<a id="sym-968198"></a>

## FTargetPlatformSettingsBase::GetShaderFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 47 · function

```
void FTargetPlatformSettingsBase::GetShaderFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-968199"></a>

## FTargetPlatformSettingsBase::GetReflectionCaptureFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 51 · function

```
void FTargetPlatformSettingsBase::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 51–54

```
53 Вызывает OutFormats.Add(FName(TEXT("FullHDR")))
```

<a id="sym-968200"></a>

## FTargetPlatformSettingsBase::SupportsValueForType

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 57 · function

```
bool FTargetPlatformSettingsBase::SupportsValueForType(FName SupportedType,FName RequiredSupportedValue) const
```

AST · строки 57–68

```
60 Если (SupportedType == TEXT("ShaderFormat"))
62   Объявляет — TArray<FName> AllPossibleShaderFormats;
63   Вызывает GetAllPossibleShaderFormats(AllPossibleShaderFormats)
64   Возвращает AllPossibleShaderFormats.Contains(RequiredSupportedValue)
67 Возвращает false
```

<a id="sym-968201"></a>

## FTargetPlatformSettingsBase::IsRunningPlatform

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 70 · function

```
bool FTargetPlatformSettingsBase::IsRunningPlatform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–74

```
73 Возвращает false
```

<a id="sym-968202"></a>

## FTargetPlatformSettingsBase::ParseRuntimeRayTracingMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 78 · prototype

```
ERayTracingRuntimeMode FTargetPlatformSettingsBase::ParseRuntimeRayTracingMode(const TCHAR * SectionName) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967890)

<a id="sym-968203"></a>

## FTargetPlatformSettingsBase::FTargetPlatformSettingsBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 80 · function

```
FTargetPlatformSettingsBase::FTargetPlatformSettingsBase()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-968204"></a>

## TTargetPlatformSettingsBase::TTargetPlatformSettingsBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 88 · function

```
TTargetPlatformSettingsBase::TTargetPlatformSettingsBase(const TCHAR * CookFlavor=nullptr,const TCHAR * OverrideIniPlatformName=nullptr)
```

AST · строки 88–92

```
89 Инициализирует — : FTargetPlatformSettingsBase()
91 Записывает в IniPlatformNameValue значение OverrideIniPlatformName != nullptr ? FString(OverrideIniPlatformName): FString(TPlatformProperties::IniPlatformName())
```

<a id="sym-968205"></a>

## TTargetPlatformSettingsBase::IniPlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 94 · function

```
FString TTargetPlatformSettingsBase::IniPlatformName() const
```

AST · строки 94–97

```
96 Возвращает IniPlatformNameValue
```

<a id="sym-968206"></a>

## TTargetPlatformSettingsBase::UsesRayTracing

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 99 · function

```
bool TTargetPlatformSettingsBase::UsesRayTracing() const
```

AST · строки 99–106

```
101 Если (TPlatformProperties::SupportsRayTracing())
103   Возвращает FTargetPlatformSettingsBase::UsesRayTracing()
105 Возвращает false
```

<a id="sym-968207"></a>

## TTargetPlatformSettingsBase::SupportsFeature

Source/Developer/TargetPlatform/Public/Common/TargetPlatformSettingsBase.h, строка 108 · function

```
bool TTargetPlatformSettingsBase::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 108–178

```
110 Выбор ветви — switch (Feature)
112   Ветка ETargetPlatformFeatures::AudioStreaming
113     Возвращает TPlatformProperties::SupportsAudioStreaming()
115   Ветка ETargetPlatformFeatures::DistanceFieldShadows
116     Возвращает TPlatformProperties::SupportsDistanceFieldShadows()
118   Ветка ETargetPlatformFeatures::DistanceFieldAO
119     Возвращает TPlatformProperties::SupportsDistanceFieldAO()
121   Ветка ETargetPlatformFeatures::GrayscaleSRGB
122     Возвращает TPlatformProperties::SupportsGrayscaleSRGB()
124   Ветка ETargetPlatformFeatures::HighQualityLightmaps
125     Возвращает TPlatformProperties::SupportsHighQualityLightmaps()
127   Ветка ETargetPlatformFeatures::LowQualityLightmaps
128     Возвращает TPlatformProperties::SupportsLowQualityLightmaps()
130   Ветка ETargetPlatformFeatures::MultipleGameInstances
131     Возвращает TPlatformProperties::SupportsMultipleGameInstances()
133   Ветка ETargetPlatformFeatures::Packaging
134     Возвращает false
136   Ветка ETargetPlatformFeatures::CanCookPackages
137     Возвращает false
139   Ветка ETargetPlatformFeatures::ShowAggregateDevice
140     Возвращает true
142   Ветка ETargetPlatformFeatures::TextureStreaming
143     Возвращает TPlatformProperties::SupportsTextureStreaming()
144   Ветка ETargetPlatformFeatures::MeshLODStreaming
145     Возвращает TPlatformProperties::SupportsMeshLODStreaming()
147   Ветка ETargetPlatformFeatures::MemoryMappedFiles
148     Возвращает TPlatformProperties::SupportsMemoryMappedFiles()
150   Ветка ETargetPlatformFeatures::MemoryMappedAudio
151     Возвращает TPlatformProperties::SupportsMemoryMappedAudio()
152   Ветка ETargetPlatformFeatures::MemoryMappedAnimation
153     Возвращает TPlatformProperties::SupportsMemoryMappedAnimation()
155   Ветка ETargetPlatformFeatures::SdkConnectDisconnect
156   Ветка ETargetPlatformFeatures::UserCredentials
157     Выходит из ближайшего цикла или switch — break;
159   Ветка ETargetPlatformFeatures::MobileRendering
160     Возвращает false
161   Ветка ETargetPlatformFeatures::DeferredRendering
162     Возвращает true
164   Ветка ETargetPlatformFeatures::ShouldSplitPaksIntoSmallerSizes
165     Возвращает false
167   Ветка ETargetPlatformFeatures::HalfFloatVertexFormat
168     Возвращает true
170   Ветка ETargetPlatformFeatures::LumenGI
171     Возвращает TPlatformProperties::SupportsLumenGI()
173   Ветка ETargetPlatformFeatures::HardwareLZDecompression
174     Возвращает TPlatformProperties::SupportsHardwareLZDecompression()
177 Возвращает false
```

<a id="sym-968208"></a>

## IAudioFormat::GetModularFeatureName

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 51 · function

```
FName IAudioFormat::GetModularFeatureName()
```

AST · строки 51–55

```
53 Объявляет — static const FName Name(TEXT("IAudioFormat"));
54 Возвращает Name
```

<a id="sym-968209"></a>

## IAudioFormat::AllowParallelBuild

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 65 · function

```
bool IAudioFormat::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-968210"></a>

## IAudioFormat::Cook

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 79 · prototype

```
bool IAudioFormat::Cook(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968211"></a>

## IAudioFormat::CookSurround

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 90 · prototype

```
bool IAudioFormat::CookSurround(FName Format,const TArray<TArray<uint8>> & SrcBuffers,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968212"></a>

## IAudioFormat::GetSupportedFormats

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 97 · prototype

```
void IAudioFormat::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968213"></a>

## IAudioFormat::GetVersion

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 105 · prototype

```
uint16 IAudioFormat::GetVersion(FName Format) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968214"></a>

## IAudioFormat::Recompress

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 118 · prototype

```
int32 IAudioFormat::Recompress(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968215"></a>

## IAudioFormat::GetMinimumSizeForInitialChunk

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 128 · function

```
int32 IAudioFormat::GetMinimumSizeForInitialChunk(FName Format,const TArray<uint8> & SrcBuffer) const
```

AST · строки 128–128

```
128 Возвращает 0
```

<a id="sym-968216"></a>

## IAudioFormat::SplitDataForStreaming

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 139 · function

```
bool IAudioFormat::SplitDataForStreaming(const TArray<uint8> & SrcBuffer,TArray<TArray<uint8>> & OutBuffers,const int32 FirstChunkMaxSize,const int32 MaxChunkSize) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–139

```
139 Возвращает false
```

<a id="sym-968217"></a>

## IAudioFormat::RequiresStreamingSeekTable

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 141 · function

```
bool IAudioFormat::RequiresStreamingSeekTable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-968218"></a>

## IAudioFormat::ExtractSeekTableForStreaming

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 156 · function

```
bool IAudioFormat::ExtractSeekTableForStreaming(TArray<uint8> & InOutBuffer,FSeekTable & OutSeektable) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–156

```
156 Возвращает false
```

<a id="sym-968219"></a>

## IAudioFormat::IsPlatformSupported

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 161 · function

```
bool IAudioFormat::IsPlatformSupported(const FName InPlatformName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-968220"></a>

## IAudioFormat::IsHardwareFormat

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 166 · function

```
bool IAudioFormat::IsHardwareFormat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-968221"></a>

## IAudioFormat::IsSampleRateSupported

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 173 · function

```
bool IAudioFormat::IsSampleRateSupported(const int32 InSampleRate) const
```

AST · строки 173–184

```
176 Объявляет — const TConstArrayView<int32> SupportedRates = GetSupportedSampleRates();
177 Если (SupportedRates.Num() > 0)
179   Возвращает Algo::IndexOf(SupportedRates, InSampleRate) != INDEX_NONE
183 Возвращает true
```

<a id="sym-968222"></a>

## IAudioFormat::IsChannelCountSupported

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 191 · function

```
bool IAudioFormat::IsChannelCountSupported(const int32 InChannelCount) const
```

AST · строки 191–202

```
194 Объявляет — const TConstArrayView<int32> SupportedCounts = GetSupportedChannelCounts();
195 Если (SupportedCounts.Num() > 0)
197   Возвращает Algo::IndexOf(SupportedCounts, InChannelCount) != INDEX_NONE
201 Возвращает true
```

<a id="sym-968223"></a>

## IAudioFormat::GetSupportedSampleRates

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 209 · function

```
TConstArrayView<int32> IAudioFormat::GetSupportedSampleRates() const
```

AST · строки 209–209

```
209 Возвращает {}
```

<a id="sym-968224"></a>

## IAudioFormat::GetSupportedChannelCounts

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 216 · function

```
TConstArrayView<int32> IAudioFormat::GetSupportedChannelCounts() const
```

AST · строки 216–216

```
216 Возвращает {}
```

<a id="sym-968225"></a>

## IAudioFormat::IAudioFormat

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 219 · function

```
IAudioFormat::IAudioFormat()
```

AST · строки 219–222

```
221 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-968226"></a>

## IAudioFormat::~IAudioFormat

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormat.h, строка 225 · function

```
IAudioFormat::~IAudioFormat()
```

AST · строки 225–228

```
227 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-968227"></a>

## IAudioFormatModule::GetAudioFormat

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormatModule.h, строка 23 · prototype

```
IAudioFormat * IAudioFormatModule::GetAudioFormat()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968228"></a>

## IAudioFormatModule::~IAudioFormatModule

Source/Developer/TargetPlatform/Public/Interfaces/IAudioFormatModule.h, строка 28 · prototype

```
IAudioFormatModule::~IAudioFormatModule()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968229"></a>

## IDeviceManagerCustomPlatformWidgetCreator::CreateAddDeviceWidget

Source/Developer/TargetPlatform/Public/Interfaces/IDeviceManagerCustomPlatformWidgetCreator.h, строка 13 · prototype

```
TSharedPtr<SWidget> IDeviceManagerCustomPlatformWidgetCreator::CreateAddDeviceWidget(const FString & InPlatformName)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968230"></a>

## IDeviceManagerCustomPlatformWidgetCreator::IsAddDeviceInputValid

Source/Developer/TargetPlatform/Public/Interfaces/IDeviceManagerCustomPlatformWidgetCreator.h, строка 14 · prototype

```
bool IDeviceManagerCustomPlatformWidgetCreator::IsAddDeviceInputValid(const FString & InPlatformName,const TSharedPtr<SWidget> & UserData)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968231"></a>

## IDeviceManagerCustomPlatformWidgetCreator::CreateDeviceInfoWidget

Source/Developer/TargetPlatform/Public/Interfaces/IDeviceManagerCustomPlatformWidgetCreator.h, строка 16 · prototype

```
TSharedPtr<SWidget> IDeviceManagerCustomPlatformWidgetCreator::CreateDeviceInfoWidget(const FString & InPlatformName,const ITargetDevicePtr & InDevice)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968232"></a>

## IDeviceManagerCustomPlatformWidgetCreator::AddDevice

Source/Developer/TargetPlatform/Public/Interfaces/IDeviceManagerCustomPlatformWidgetCreator.h, строка 18 · prototype

```
void IDeviceManagerCustomPlatformWidgetCreator::AddDevice(const FString & InPlatformName,const TSharedPtr<SWidget> & UserData)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968233"></a>

## IProjectBuildMutatorFeature::RequiresProjectBuild

Source/Developer/TargetPlatform/Public/Interfaces/IProjectBuildMutatorFeature.h, строка 13 · prototype

```
bool IProjectBuildMutatorFeature::RequiresProjectBuild(const FName & InPlatformInfoName,FText & OutReason) const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968234"></a>

## IShaderFormat::GetVersion

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 32 · prototype

```
uint32 IShaderFormat::GetVersion(FName Format) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968235"></a>

## IShaderFormat::GetSupportedFormats

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 39 · prototype

```
void IShaderFormat::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968236"></a>

## IShaderFormat::CanStripShaderCode

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 47 · function

```
bool IShaderFormat::CanStripShaderCode(bool const bNativeFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-968237"></a>

## IShaderFormat::StripShaderCode

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 57 · function

```
bool IShaderFormat::StripShaderCode(TArray<uint8> & Code,FString const & DebugOutputDir,bool const bNative) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-968238"></a>

## IShaderFormat::SupportsShaderArchives

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 64 · function

```
bool IShaderFormat::SupportsShaderArchives() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-968239"></a>

## IShaderFormat::CreateShaderArchive

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 77 · function

```
bool IShaderFormat::CreateShaderArchive(FString const & LibraryName,FName ShaderFormatAndShaderPlatformName,const FString & WorkingDirectory,const FString & OutputDir,const FString & DebugOutputDir,const FSerializedShaderArchive & SerializedShaders,const TArray<FSharedBuffer> & ShaderCode,TArray<FString> * OutputFiles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–87

```
86 Возвращает false
```

<a id="sym-968240"></a>

## IShaderFormat::CanCompileBinaryShaders

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 93 · function

```
bool IShaderFormat::CanCompileBinaryShaders() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-968241"></a>

## IShaderFormat::GetPlatformIncludeDirectory

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 100 · prototype

```
const TCHAR * IShaderFormat::GetPlatformIncludeDirectory() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968242"></a>

## IShaderFormat::ModifyShaderCompilerInput

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 107 · function

```
void IShaderFormat::ModifyShaderCompilerInput(FShaderCompilerInput & Input) const
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-968243"></a>

## IShaderFormat::NotifyShaderCompiled

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 113 · function

```
void IShaderFormat::NotifyShaderCompiled(const FCompressedBuffer & SymbolData,FName Format,const FString & DebugInfo=FString ()) const
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-968244"></a>

## IShaderFormat::NotifyShaderCompilersShutdown

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 116 · function

```
void IShaderFormat::NotifyShaderCompilersShutdown(FName Format) const
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-968245"></a>

## IShaderFormat::AppendToKeyString

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 122 · function

```
void IShaderFormat::AppendToKeyString(FString & KeyString) const
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-968246"></a>

## IShaderFormat::PreprocessShader

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 127 · function

```
bool IShaderFormat::PreprocessShader(const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment,FShaderPreprocessOutput & PreprocessOutput) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-968247"></a>

## IShaderFormat::CompilePreprocessedShader

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 132 · function

```
void IShaderFormat::CompilePreprocessedShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output) const
```

AST · строки 132–135

```
135 Пустое тело функции.
```

<a id="sym-968248"></a>

## IShaderFormat::CompilePreprocessedShader

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 144 · function

```
void IShaderFormat::CompilePreprocessedShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PrimaryPreprocessOutput,const FShaderPreprocessOutput & SecondaryPreprocessOutput,FShaderCompilerOutput & PrimaryOutput,FShaderCompilerOutput & SecondaryOutput) const
```

AST · строки 144–149

```
149 Пустое тело функции.
```

<a id="sym-968249"></a>

## IShaderFormat::RequiresSecondaryCompile

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 161 · function

```
bool IShaderFormat::RequiresSecondaryCompile(const FShaderCompilerInput & Input,const FShaderCompilerEnvironment & Environment,const FShaderPreprocessOutput & PreprocessOutput) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–164

```
164 Возвращает false
```

<a id="sym-968250"></a>

## IShaderFormat::GetSecondaryCompileName

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 170 · function

```
FStringView IShaderFormat::GetSecondaryCompileName() const
```

Возвращает результат TEXTVIEW с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает TEXTVIEW("")
```

<a id="sym-968251"></a>

## IShaderFormat::GetPackedShaderKey

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 177 · function

```
int32 IShaderFormat::GetPackedShaderKey() const
```

AST · строки 177–177

```
177 Возвращает 0
```

<a id="sym-968252"></a>

## IShaderFormat::OutputDebugData

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 188 · function

```
void IShaderFormat::OutputDebugData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderCompilerOutput & Output,FShaderDebugDataContext & Ctx) const
```

Границы Ctags · строки 188–192

```
192 Пустое тело функции.
```

<a id="sym-968253"></a>

## IShaderFormat::OutputDebugData

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 200 · function

```
void IShaderFormat::OutputDebugData(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,const FShaderPreprocessOutput & SecondaryPreprocessOutput,const FShaderCompilerOutput & Output,const FShaderCompilerOutput & SecondaryOutput,FShaderDebugDataContext & Ctx) const
```

Границы Ctags · строки 200–206

```
206 Пустое тело функции.
```

<a id="sym-968254"></a>

## IShaderFormat::OutputDebugDataMinimal

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 209 · function

```
void IShaderFormat::OutputDebugDataMinimal(const FShaderCompilerInput & Input,FShaderDebugDataContext & Ctx) const
```

Границы Ctags · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-968255"></a>

## IShaderFormat::~IShaderFormat

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormat.h, строка 213 · prototype

```
IShaderFormat::~IShaderFormat()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968256"></a>

## IShaderFormatModule::GetShaderFormat

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormatModule.h, строка 23 · prototype

```
IShaderFormat * IShaderFormatModule::GetShaderFormat()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968257"></a>

## IShaderFormatModule::~IShaderFormatModule

Source/Developer/TargetPlatform/Public/Interfaces/IShaderFormatModule.h, строка 28 · prototype

```
IShaderFormatModule::~IShaderFormatModule()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968258"></a>

## TargetDeviceTypes::ToString

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 94 · function

```
FString TargetDeviceTypes::ToString(ETargetDeviceTypes DeviceType)
```

AST · строки 94–120

```
96 Выбор ветви — switch (DeviceType)
98   Ветка ETargetDeviceTypes::Browser
99     Возвращает FString("Browser")
101   Ветка ETargetDeviceTypes::Console
102     Возвращает FString("Console")
104   Ветка ETargetDeviceTypes::Desktop
105     Возвращает FString("Desktop")
107   Ветка ETargetDeviceTypes::Phone
108     Возвращает FString("Phone")
110   Ветка ETargetDeviceTypes::Tablet
111     Возвращает FString("Tablet")
113   Ветка ETargetDeviceTypes::HMD
114     Возвращает FString("HMD")
116   Ветка ETargetDeviceTypes::Indeterminate
117   Ветка default
118     Возвращает FString("Indeterminate")
```

<a id="sym-968259"></a>

## TargetDeviceConnectionTypes::ToString

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 131 · function

```
FString TargetDeviceConnectionTypes::ToString(ETargetDeviceConnectionTypes DeviceConnectionType)
```

AST · строки 131–154

```
133 Выбор ветви — switch (DeviceConnectionType)
135   Ветка ETargetDeviceConnectionTypes::USB
136     Возвращает FString("USB")
138   Ветка ETargetDeviceConnectionTypes::Wifi
139     Возвращает FString("Wifi")
141   Ветка ETargetDeviceConnectionTypes::Ethernet
142     Возвращает FString("Ethernet")
144   Ветка ETargetDeviceConnectionTypes::Simulator
145     Возвращает FString("Simulator")
147   Ветка ETargetDeviceConnectionTypes::Proprietary
148     Возвращает FString("Proprietary")
150   Ветка ETargetDeviceConnectionTypes::Unknown
151   Ветка default
152     Возвращает FString("Unknown")
```

<a id="sym-968260"></a>

## ITargetDevice::Connect

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 278 · prototype

```
bool ITargetDevice::Connect()
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968261"></a>

## ITargetDevice::Disconnect

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 283 · prototype

```
void ITargetDevice::Disconnect()
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968262"></a>

## ITargetDevice::GetDeviceType

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 290 · prototype

```
ETargetDeviceTypes ITargetDevice::GetDeviceType() const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968263"></a>

## ITargetDevice::GetModelId

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 297 · function

```
FString ITargetDevice::GetModelId() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает FString()
```

<a id="sym-968264"></a>

## ITargetDevice::GetOSVersion

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 304 · function

```
FString ITargetDevice::GetOSVersion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает FString()
```

<a id="sym-968265"></a>

## ITargetDevice::GetArchitecture

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 311 · function

```
FStringView ITargetDevice::GetArchitecture() const
```

AST · строки 311–314

```
313 Возвращает {}
```

<a id="sym-968266"></a>

## ITargetDevice::GetDeviceConnectionType

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 321 · function

```
ETargetDeviceConnectionTypes ITargetDevice::GetDeviceConnectionType() const
```

AST · строки 321–321

```
321 Возвращает ETargetDeviceConnectionTypes::Unknown
```

<a id="sym-968267"></a>

## ITargetDevice::GetId

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 329 · prototype

```
FTargetDeviceId ITargetDevice::GetId() const
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968268"></a>

## ITargetDevice::GetName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 342 · prototype

```
FString ITargetDevice::GetName() const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968269"></a>

## ITargetDevice::GetOperatingSystemName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 349 · prototype

```
FString ITargetDevice::GetOperatingSystemName()
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968270"></a>

## ITargetDevice::GetProcessSnapshot

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 357 · prototype

```
int32 ITargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968271"></a>

## ITargetDevice::GetProcessSnapshotAsync

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 366 · function

```
bool ITargetDevice::GetProcessSnapshotAsync(TFunction<void (const TArray<FTargetDeviceProcessInfo> &)> CompleteHandler)
```

AST · строки 366–372

```
368 Объявляет — TArray<FTargetDeviceProcessInfo> InProcessInfos;
369 Вызывает GetProcessSnapshot(InProcessInfos)
370 Вызывает CompleteHandler(InProcessInfos)
371 Возвращает true
```

<a id="sym-968272"></a>

## ITargetDevice::GetTargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 379 · function

```
const class ITargetPlatform & ITargetDevice::GetTargetPlatform() const
```

Границы Ctags · строки 379–385

```
381 Вызывает unimplemented()
382 Объявляет — static ITargetPlatform* DummyReference = nullptr;
384 Возвращает *DummyReference
```

<a id="sym-968273"></a>

## ITargetDevice::GetPlatformSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 388 · prototype

```
const class ITargetPlatformSettings & ITargetDevice::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967821)

<a id="sym-968274"></a>

## ITargetDevice::GetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 389 · prototype

```
const class ITargetPlatformControls & ITargetDevice::GetPlatformControls() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967822)

<a id="sym-968275"></a>

## ITargetDevice::IsConnected

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 396 · prototype

```
bool ITargetDevice::IsConnected()
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968276"></a>

## ITargetDevice::IsDefault

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 405 · prototype

```
bool ITargetDevice::IsDefault() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968277"></a>

## ITargetDevice::IsAuthorized

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 414 · function

```
bool ITargetDevice::IsAuthorized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 414–414

```
414 Возвращает true
```

<a id="sym-968278"></a>

## ITargetDevice::PowerOff

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 422 · prototype

```
bool ITargetDevice::PowerOff(bool Force)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968279"></a>

## ITargetDevice::PowerOn

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 429 · prototype

```
bool ITargetDevice::PowerOn()
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968280"></a>

## ITargetDevice::Reboot

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 437 · prototype

```
bool ITargetDevice::Reboot(bool bReconnect=false)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968281"></a>

## ITargetDevice::SupportsFeature

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 445 · prototype

```
bool ITargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968282"></a>

## ITargetDevice::TerminateProcess

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 453 · prototype

```
bool ITargetDevice::TerminateProcess(const int64 ProcessId)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968283"></a>

## ITargetDevice::SetUserCredentials

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 461 · prototype

```
void ITargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968284"></a>

## ITargetDevice::GetUserCredentials

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 470 · prototype

```
bool ITargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968285"></a>

## ITargetDevice::ExecuteConsoleCommand

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 477 · function

```
void ITargetDevice::ExecuteConsoleCommand(const FString & ExecCommand) const
```

Границы Ctags · строки 477–477

```
477 Пустое тело функции.
```

<a id="sym-968286"></a>

## ITargetDevice::CreateDeviceOutputRouter

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 488 · function

```
ITargetDeviceOutputPtr ITargetDevice::CreateDeviceOutputRouter(FOutputDevice * Output) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 488–488

```
488 Возвращает nullptr
```

<a id="sym-968287"></a>

## ITargetDevice::TerminateLaunchedProcess

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 494 · function

```
bool ITargetDevice::TerminateLaunchedProcess(const FString & ProcessIdentifier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 494–494

```
494 Возвращает false
```

<a id="sym-968288"></a>

## ITargetDevice::ReloadGlobalShadersMap

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 501 · function

```
void ITargetDevice::ReloadGlobalShadersMap(const FString & GlobalShaderMapDirectory) const
```

AST · строки 501–504

```
503 Возвращает ExecuteConsoleCommand(TEXT("ReloadGlobalShaders"))
```

<a id="sym-968289"></a>

## ITargetDevice::OpenConnection

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 522 · function

```
ITargetDeviceSocketPtr ITargetDevice::OpenConnection(uint32 ProtocolIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 522–522

```
522 Возвращает nullptr
```

<a id="sym-968290"></a>

## ITargetDevice::CloseConnection

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 530 · function

```
void ITargetDevice::CloseConnection(ITargetDeviceSocketPtr Socket)
```

AST · строки 530–530

```
530 Пустое тело функции.
```

<a id="sym-968291"></a>

## ITargetDevice::IsProtocolAvailable

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 540 · function

```
bool ITargetDevice::IsProtocolAvailable(uint32 ProtocolIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 540–540

```
540 Возвращает false
```

<a id="sym-968292"></a>

## ITargetDevice::IsPlatformAggregated

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 549 · function

```
bool ITargetDevice::IsPlatformAggregated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–549

```
549 Возвращает false
```

<a id="sym-968293"></a>

## ITargetDevice::GetAllDevicesName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 556 · function

```
FString ITargetDevice::GetAllDevicesName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает FString()
```

<a id="sym-968294"></a>

## ITargetDevice::GetAllDevicesDefaultVariant

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 563 · function

```
FName ITargetDevice::GetAllDevicesDefaultVariant() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–563

```
563 Возвращает FName()
```

<a id="sym-968295"></a>

## ITargetDevice::~ITargetDevice

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDevice.h, строка 568 · prototype

```
ITargetDevice::~ITargetDevice()
```

Явное объявление · строки 568–568

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968296"></a>

## ITargetDeviceOutput::~ITargetDeviceOutput

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDeviceOutput.h, строка 14 · prototype

```
ITargetDeviceOutput::~ITargetDeviceOutput()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968297"></a>

## ITargetDeviceSocket::Send

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDeviceSocket.h, строка 32 · prototype

```
bool ITargetDeviceSocket::Send(const void * Data,uint64 BytesToSend)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968298"></a>

## ITargetDeviceSocket::Receive

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDeviceSocket.h, строка 49 · prototype

```
bool ITargetDeviceSocket::Receive(void * Data,uint64 BytesToReceive)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968299"></a>

## ITargetDeviceSocket::Connected

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDeviceSocket.h, строка 54 · prototype

```
bool ITargetDeviceSocket::Connected() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968300"></a>

## ITargetDeviceSocket::~ITargetDeviceSocket

Source/Developer/TargetPlatform/Public/Interfaces/ITargetDeviceSocket.h, строка 59 · prototype

```
ITargetDeviceSocket::~ITargetDeviceSocket()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968301"></a>

## ITargetPlatform::GetTargetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 40 · function

```
const ITargetPlatformControls * ITargetPlatform::GetTargetPlatformControls() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 40–40

```
40 Возвращает this
```

<a id="sym-968302"></a>

## ITargetPlatform::ITargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 43 · function

```
ITargetPlatform::ITargetPlatform()
```

AST · строки 43–43

```
43 Инициализирует — :ITargetPlatformControls(this)
43 Пустое тело функции.
```

<a id="sym-968303"></a>

## ITargetPlatform::GetPlatformFromOrdinal

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 47 · prototype

```
const ITargetPlatform * ITargetPlatform::GetPlatformFromOrdinal(int32 Ordinal)
```

Комментарий исходника

```
Given a platform ordinal number, returns the corresponding ITargetPlatform instance
```

<a id="sym-968304"></a>

## ITargetPlatform::DECLARE_EVENT_OneParam

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 51 · prototype

```
ITargetPlatform::DECLARE_EVENT_OneParam(ITargetPlatform,FOnTargetDeviceDiscovered,ITargetDeviceRef)
```

Явное объявление · строки 51–51

```
Объявляет событие. Аргументы объявления — (ITargetPlatform,FOnTargetDeviceDiscovered,ITargetDeviceRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-968305"></a>

## ITargetPlatform::OnDeviceDiscovered

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 53 · prototype

```
FOnTargetDeviceDiscovered & ITargetPlatform::OnDeviceDiscovered()
```

[Разбор связанной реализации](symbols-0968.md#sym-967823)

<a id="sym-968306"></a>

## ITargetPlatform::DECLARE_EVENT_OneParam

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 58 · prototype

```
ITargetPlatform::DECLARE_EVENT_OneParam(ITargetPlatform,FOnTargetDeviceLost,ITargetDeviceRef)
```

Явное объявление · строки 58–58

```
Объявляет событие. Аргументы объявления — (ITargetPlatform,FOnTargetDeviceLost,ITargetDeviceRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-968307"></a>

## ITargetPlatform::OnDeviceLost

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 60 · prototype

```
FOnTargetDeviceLost & ITargetPlatform::OnDeviceLost()
```

[Разбор связанной реализации](symbols-0968.md#sym-967824)

<a id="sym-968308"></a>

## ITargetPlatform::~ITargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 65 · prototype

```
ITargetPlatform::~ITargetPlatform()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968309"></a>

## ITargetPlatform::AssignPlatformOrdinal

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 68 · prototype

```
int32 ITargetPlatform::AssignPlatformOrdinal(const ITargetPlatform & Platform)
```

[Разбор связанной реализации](symbols-0968.md#sym-967818)

<a id="sym-968310"></a>

## FTargetPlatform::FTargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 83 · function

```
FTargetPlatform::FTargetPlatform(const ITargetPlatform & Platform)
```

AST · строки 83–86

```
85 Записывает в Ordinal значение Platform.GetPlatformOrdinal()
```

<a id="sym-968311"></a>

## FTargetPlatform::GetOrdinal

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 88 · function

```
uint32 FTargetPlatform::GetOrdinal() const
```

AST · строки 88–88

```
88 Возвращает Ordinal
```

<a id="sym-968312"></a>

## FTargetPlatform::operator <

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 90 · function

```
bool FTargetPlatform::operator <(const FTargetPlatform & Other) const
```

Результат определяет оператор < для левого операнда Ordinal и правого операнда Other.Ordinal.

AST · строки 90–93

```
92 Возвращает Ordinal < Other.Ordinal
```

<a id="sym-968313"></a>

## FTargetPlatform::operator ==

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 95 · function

```
bool FTargetPlatform::operator ==(const FTargetPlatform & Other) const
```

Результат определяет оператор == для левого операнда Ordinal и правого операнда Other.Ordinal.

AST · строки 95–98

```
97 Возвращает Ordinal == Other.Ordinal
```

<a id="sym-968314"></a>

## GetTypeHash

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 100 · function

```
uint32 GetTypeHash(const FTargetPlatform & Key)
```

Возвращает результат Key.GetOrdinal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает Key.GetOrdinal()
```

<a id="sym-968315"></a>

## FTargetPlatformSet::Add

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 112 · function

```
void FTargetPlatformSet::Add(const FTargetPlatform & Platform)
```

AST · строки 112–117

```
114 Объявляет — const uint32 Ordinal = Platform.GetOrdinal();
116 Обновляет Mask операцией |= с 1ull << Ordinal
```

<a id="sym-968316"></a>

## FTargetPlatformSet::Remove

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 119 · function

```
void FTargetPlatformSet::Remove(const FTargetPlatform & Platform)
```

AST · строки 119–124

```
121 Объявляет — const uint32 Ordinal = Platform.GetOrdinal();
123 Обновляет Mask операцией &= с ~(1ull << Ordinal)
```

<a id="sym-968317"></a>

## FTargetPlatformSet::Remove

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 127 · function

```
void FTargetPlatformSet::Remove(const FTargetPlatformSet & Platforms)
```

AST · строки 127–130

```
129 Обновляет Mask операцией &= с ~Platforms.Mask
```

<a id="sym-968318"></a>

## FTargetPlatformSet::Contains

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 133 · function

```
bool FTargetPlatformSet::Contains(const FTargetPlatform & Platform) const
```

AST · строки 133–138

```
135 Объявляет — const uint32 Ordinal = Platform.GetOrdinal();
137 Возвращает !!(Mask & (1ull << Ordinal))
```

<a id="sym-968319"></a>

## FTargetPlatformSet::ContainsAny

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 141 · function

```
bool FTargetPlatformSet::ContainsAny(const FTargetPlatformSet & Other) const
```

AST · строки 141–144

```
143 Возвращает !!(Mask & Other.Mask)
```

<a id="sym-968320"></a>

## FTargetPlatformSet::IsEmpty

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 146 · function

```
bool FTargetPlatformSet::IsEmpty() const
```

Результат определяет оператор == для левого операнда Mask и правого операнда 0.

AST · строки 146–149

```
148 Возвращает Mask == 0
```

<a id="sym-968321"></a>

## FTargetPlatformSet::Merge

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 151 · function

```
void FTargetPlatformSet::Merge(const FTargetPlatformSet & Other)
```

AST · строки 151–154

```
153 Обновляет Mask операцией |= с Other.Mask
```

<a id="sym-968322"></a>

## FTargetPlatformSet::Clear

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 156 · function

```
void FTargetPlatformSet::Clear()
```

Выполняет присваивание Mask из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в Mask значение 0
```

<a id="sym-968323"></a>

## FTargetPlatformSet::operator ==

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 161 · function

```
bool FTargetPlatformSet::operator ==(const FTargetPlatformSet & Other) const
```

Результат определяет оператор == для левого операнда this->Mask и правого операнда Other.Mask.

AST · строки 161–164

```
163 Возвращает this->Mask == Other.Mask
```

<a id="sym-968324"></a>

## FTargetPlatformSet::GetHash

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 166 · function

```
uint32 FTargetPlatformSet::GetHash() const
```

AST · строки 166–170

```
169 Возвращает uint32(this->Mask ^ (this->Mask >> 32))
```

<a id="sym-968325"></a>

## FTargetPlatformSet::ForEach

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatform.h, строка 178 · function

```
void FTargetPlatformSet::ForEach(Func && Callback) const
```

AST · строки 178–197

```
184 Объявляет — uint64 IterMask = Mask;
185 Объявляет — int Ordinal = 0;
187 Цикл с условием — while(IterMask)
189   Если (IterMask & 1)
191     Вызывает Callback(ITargetPlatform::GetPlatformFromOrdinal(Ordinal))
194   Обновляет IterMask операцией >>= с 1
195   Операция — ++Ordinal
```

<a id="sym-968326"></a>

## ITargetPlatformControls::ITargetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 64 · function

```
ITargetPlatformControls::ITargetPlatformControls(ITargetPlatformSettings * InTargetPlatformSettings)
```

AST · строки 64–64

```
64 Инициализирует — :TargetPlatformSettings(InTargetPlatformSettings)
64 Пустое тело функции.
```

<a id="sym-968327"></a>

## ITargetPlatformControls::AddDevice

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 72 · prototype

```
bool ITargetPlatformControls::AddDevice(const FString & DeviceName,bool bDefault)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968328"></a>

## ITargetPlatformControls::AddDevice

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 84 · prototype

```
bool ITargetPlatformControls::AddDevice(const FString & DeviceId,const FString & DeviceUserFriendlyName,const FString & Username,const FString & Password,bool bDefault)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968329"></a>

## ITargetPlatformControls::PlatformName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 92 · prototype

```
FString ITargetPlatformControls::PlatformName() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968330"></a>

## ITargetPlatformControls::DisplayName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 99 · prototype

```
FText ITargetPlatformControls::DisplayName() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968331"></a>

## ITargetPlatformControls::CheckRequirements

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 112 · prototype

```
int32 ITargetPlatformControls::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968332"></a>

## ITargetPlatformControls::RequiresTempTarget

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 123 · prototype

```
bool ITargetPlatformControls::RequiresTempTarget(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FText & OutReason) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968333"></a>

## ITargetPlatformControls::GetTargetPlatformInfo

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 128 · prototype

```
const PlatformInfo::FTargetPlatformInfo & ITargetPlatformControls::GetTargetPlatformInfo() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968334"></a>

## ITargetPlatformControls::GetPlatformInfo

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 133 · prototype

```
const FDataDrivenPlatformInfo & ITargetPlatformControls::GetPlatformInfo() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968335"></a>

## ITargetPlatformControls::CookingDeviceProfileName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 138 · prototype

```
FString ITargetPlatformControls::CookingDeviceProfileName() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968336"></a>

## ITargetPlatformControls::EnableDeviceCheck

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 143 · prototype

```
void ITargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968337"></a>

## ITargetPlatformControls::GetAllDevices

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 150 · prototype

```
void ITargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968338"></a>

## ITargetPlatformControls::GetZlibReplacementFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 157 · prototype

```
FName ITargetPlatformControls::GetZlibReplacementFormat() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968339"></a>

## ITargetPlatformControls::GetMemoryMappingAlignment

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 164 · prototype

```
int64 ITargetPlatformControls::GetMemoryMappingAlignment() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968340"></a>

## ITargetPlatformControls::GenerateStreamingInstallManifest

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 173 · prototype

```
bool ITargetPlatformControls::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968341"></a>

## ITargetPlatformControls::GetDefaultDevice

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 182 · prototype

```
ITargetDevicePtr ITargetPlatformControls::GetDefaultDevice() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968342"></a>

## ITargetPlatformControls::GetDevice

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 190 · prototype

```
ITargetDevicePtr ITargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968343"></a>

## ITargetPlatformControls::HasEditorOnlyData

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 197 · prototype

```
bool ITargetPlatformControls::HasEditorOnlyData() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968344"></a>

## ITargetPlatformControls::AllowsEditorObjects

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 206 · prototype

```
bool ITargetPlatformControls::AllowsEditorObjects() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968345"></a>

## ITargetPlatformControls::AllowsDevelopmentObjects

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 214 · prototype

```
bool ITargetPlatformControls::AllowsDevelopmentObjects() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968346"></a>

## ITargetPlatformControls::IsClientOnly

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 221 · prototype

```
bool ITargetPlatformControls::IsClientOnly() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968347"></a>

## ITargetPlatformControls::IsLittleEndian

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 228 · prototype

```
bool ITargetPlatformControls::IsLittleEndian() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968348"></a>

## ITargetPlatformControls::IsServerOnly

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 235 · prototype

```
bool ITargetPlatformControls::IsServerOnly() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968349"></a>

## ITargetPlatformControls::IsEnabledForPlugin

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 240 · prototype

```
bool ITargetPlatformControls::IsEnabledForPlugin(const IPlugin & Plugin) const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968350"></a>

## ITargetPlatformControls::CanSupportRemoteShaderCompile

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 247 · prototype

```
bool ITargetPlatformControls::CanSupportRemoteShaderCompile() const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968351"></a>

## ITargetPlatformControls::GetShaderCompilerDependencies

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 254 · prototype

```
void ITargetPlatformControls::GetShaderCompilerDependencies(TArray<FString> & OutDependencies) const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968352"></a>

## ITargetPlatformControls::IsSdkInstalled

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 264 · prototype

```
bool ITargetPlatformControls::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968353"></a>

## ITargetPlatformControls::RequiresCookedData

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 271 · prototype

```
bool ITargetPlatformControls::RequiresCookedData() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968354"></a>

## ITargetPlatformControls::RequiresOriginalReleaseVersionForPatch

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 279 · prototype

```
bool ITargetPlatformControls::RequiresOriginalReleaseVersionForPatch() const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968355"></a>

## ITargetPlatformControls::HasNonTrivialPatchGeneration

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 287 · prototype

```
bool ITargetPlatformControls::HasNonTrivialPatchGeneration() const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968356"></a>

## ITargetPlatformControls::HasSecurePackageFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 294 · prototype

```
bool ITargetPlatformControls::HasSecurePackageFormat() const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968357"></a>

## ITargetPlatformControls::RequiresUserCredentials

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 301 · prototype

```
EPlatformAuthentication ITargetPlatformControls::RequiresUserCredentials() const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968358"></a>

## ITargetPlatformControls::SupportsAutoSDK

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 306 · prototype

```
bool ITargetPlatformControls::SupportsAutoSDK() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968359"></a>

## ITargetPlatformControls::SupportsBuildTarget

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 314 · prototype

```
bool ITargetPlatformControls::SupportsBuildTarget(EBuildTargetType TargetType) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968360"></a>

## ITargetPlatformControls::GetRuntimePlatformType

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 322 · prototype

```
EBuildTargetType ITargetPlatformControls::GetRuntimePlatformType() const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968361"></a>

## ITargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 327 · prototype

```
void ITargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968362"></a>

## ITargetPlatformControls::RefreshAllDevices

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 333 · function

```
void ITargetPlatformControls::RefreshAllDevices()
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-968363"></a>

## ITargetPlatformControls::GetPhysicsFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 341 · prototype

```
FName ITargetPlatformControls::GetPhysicsFormat(class UBodySetup * Body) const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968364"></a>

## ITargetPlatformControls::GetTextureFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 350 · prototype

```
void ITargetPlatformControls::GetTextureFormats(const class UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968365"></a>

## ITargetPlatformControls::GetTextureSizeLimits

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 357 · prototype

```
void ITargetPlatformControls::GetTextureSizeLimits(uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes) const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968366"></a>

## ITargetPlatformControls::GetAllTextureFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 365 · function

```
void ITargetPlatformControls::GetAllTextureFormats(TArray<FName> & OutFormats) const
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-968367"></a>

## ITargetPlatformControls::GetTextureFormatModuleHints

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 370 · prototype

```
void ITargetPlatformControls::GetTextureFormatModuleHints(TArray<FName> & OutModuleNames) const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968368"></a>

## ITargetPlatformControls::FinalizeVirtualTextureLayerFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 376 · prototype

```
FName ITargetPlatformControls::FinalizeVirtualTextureLayerFormat(FName Format) const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968369"></a>

## ITargetPlatformControls::SupportsLQCompressionTextureFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 379 · prototype

```
bool ITargetPlatformControls::SupportsLQCompressionTextureFormat() const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968370"></a>

## ITargetPlatformControls::GetWaveFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 387 · prototype

```
FName ITargetPlatformControls::GetWaveFormat(const class USoundWave * Wave) const
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968371"></a>

## ITargetPlatformControls::GetAllWaveFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 394 · prototype

```
void ITargetPlatformControls::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968372"></a>

## ITargetPlatformControls::GetWaveFormatModuleHints

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 401 · prototype

```
void ITargetPlatformControls::GetWaveFormatModuleHints(TArray<FName> & OutModuleNames) const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968373"></a>

## ITargetPlatformControls::AllowAudioVisualData

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 409 · prototype

```
bool ITargetPlatformControls::AllowAudioVisualData() const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968374"></a>

## ITargetPlatformControls::AllowObject

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 412 · prototype

```
bool ITargetPlatformControls::AllowObject(const class UObject * Object) const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968375"></a>

## ITargetPlatformControls::GetMeshBuilderModuleName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 420 · prototype

```
FName ITargetPlatformControls::GetMeshBuilderModuleName() const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968376"></a>

## ITargetPlatformControls::PackageBuild

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 429 · prototype

```
bool ITargetPlatformControls::PackageBuild(const FString & InPackgeDirectory)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968377"></a>

## ITargetPlatformControls::SupportsVariants

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 434 · prototype

```
bool ITargetPlatformControls::SupportsVariants() const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968378"></a>

## ITargetPlatformControls::GetVariantPriority

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 441 · prototype

```
float ITargetPlatformControls::GetVariantPriority() const
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968379"></a>

## ITargetPlatformControls::SendLowerCaseFilePaths

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 446 · prototype

```
bool ITargetPlatformControls::SendLowerCaseFilePaths() const
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968380"></a>

## ITargetPlatformControls::GetBuildProjectSettingKeys

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 451 · prototype

```
void ITargetPlatformControls::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968381"></a>

## ITargetPlatformControls::GetPlatformOrdinal

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 462 · prototype

```
int32 ITargetPlatformControls::GetPlatformOrdinal() const
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968382"></a>

## ITargetPlatformControls::GetPlatformFromOrdinal

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 467 · prototype

```
const ITargetPlatformControls * ITargetPlatformControls::GetPlatformFromOrdinal(int32 Ordinal)
```

[Разбор связанной реализации](symbols-0968.md#sym-967820)

Комментарий исходника

```
Given a platform ordinal number, returns the corresponding ITargetPlatform instance
```

<a id="sym-968383"></a>

## ITargetPlatformControls::GetCustomWidgetCreator

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 472 · prototype

```
TSharedPtr<IDeviceManagerCustomPlatformWidgetCreator> ITargetPlatformControls::GetCustomWidgetCreator() const
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968384"></a>

## ITargetPlatformControls::ShouldExpandTo32Bit

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 477 · prototype

```
bool ITargetPlatformControls::ShouldExpandTo32Bit(const uint16 * Indices,const int32 NumIndices) const
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968385"></a>

## ITargetPlatformControls::CopyFileToTarget

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 482 · prototype

```
bool ITargetPlatformControls::CopyFileToTarget(const FString & DeviceId,const FString & HostFilename,const FString & TargetFilename,const TMap<FString,FString> & CustomPlatformData)
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968386"></a>

## ITargetPlatformControls::InitializeForCook

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 488 · prototype

```
void ITargetPlatformControls::InitializeForCook()
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968387"></a>

## ITargetPlatformControls::GetExtraPackagesToCook

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 493 · prototype

```
void ITargetPlatformControls::GetExtraPackagesToCook(TArray<FName> & PackageNames) const
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968388"></a>

## ITargetPlatformControls::InitializeHostPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 498 · prototype

```
bool ITargetPlatformControls::InitializeHostPlatform()
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968389"></a>

## ITargetPlatformControls::GetTargetPlatformSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 500 · function

```
ITargetPlatformSettings * ITargetPlatformControls::GetTargetPlatformSettings() const
```

AST · строки 500–503

```
502 Возвращает TargetPlatformSettings
```

<a id="sym-968390"></a>

## ITargetPlatformControls::~ITargetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 506 · prototype

```
ITargetPlatformControls::~ITargetPlatformControls()
```

Явное объявление · строки 506–506

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968391"></a>

## ITargetPlatformControls::DECLARE_EVENT_OneParam

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 511 · prototype

```
ITargetPlatformControls::DECLARE_EVENT_OneParam(ITargetPlatformControls,FOnTargetDeviceDiscovered,ITargetDeviceRef)
```

Явное объявление · строки 511–511

```
Объявляет событие. Аргументы объявления — (ITargetPlatformControls,FOnTargetDeviceDiscovered,ITargetDeviceRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-968392"></a>

## ITargetPlatformControls::OnDeviceDiscovered

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 512 · prototype

```
FOnTargetDeviceDiscovered & ITargetPlatformControls::OnDeviceDiscovered()
```

[Разбор связанной реализации](symbols-0968.md#sym-967825)

<a id="sym-968393"></a>

## ITargetPlatformControls::DECLARE_EVENT_OneParam

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 517 · prototype

```
ITargetPlatformControls::DECLARE_EVENT_OneParam(ITargetPlatformControls,FOnTargetDeviceLost,ITargetDeviceRef)
```

Явное объявление · строки 517–517

```
Объявляет событие. Аргументы объявления — (ITargetPlatformControls,FOnTargetDeviceLost,ITargetDeviceRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-968394"></a>

## ITargetPlatformControls::OnDeviceLost

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 518 · prototype

```
FOnTargetDeviceLost & ITargetPlatformControls::OnDeviceLost()
```

[Разбор связанной реализации](symbols-0968.md#sym-967826)

<a id="sym-968395"></a>

## ITargetPlatformControls::AssignPlatformOrdinal

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControls.h, строка 522 · prototype

```
int32 ITargetPlatformControls::AssignPlatformOrdinal(const ITargetPlatformControls & Platform)
```

[Разбор связанной реализации](symbols-0968.md#sym-967819)

<a id="sym-968396"></a>

## ITargetPlatformControlsModule::~ITargetPlatformControlsModule

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControlsModule.h, строка 18 · function

```
ITargetPlatformControlsModule::~ITargetPlatformControlsModule()
```

AST · строки 18–25

```
20 Перебор — for (ITargetPlatformControls* TP : AllTargetPlatforms)
22   Операция — delete TP
24 Вызывает AllTargetPlatforms.Empty()
```

<a id="sym-968397"></a>

## ITargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControlsModule.h, строка 33 · function

```
TArray<ITargetPlatformControls * > ITargetPlatformControlsModule::GetTargetPlatformControls(FName & PlatformSettingsModuleName)
```

AST · строки 33–41

```
35 Если (AllTargetPlatforms.Num() == 0)
37   Вызывает GetTargetPlatformControls(AllTargetPlatforms, PlatformSettingsModuleName)
40 Возвращает AllTargetPlatforms
```

<a id="sym-968398"></a>

## ITargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformControlsModule.h, строка 48 · prototype

```
void ITargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968399"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnTargetPlatformsInvalidated)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTargetPlatformsInvalidated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-968400"></a>

## ITargetPlatformManagerModule::Get

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 25 · function

```
ITargetPlatformManagerModule * ITargetPlatformManagerModule::Get()
```

Границы Ctags · строки 25–33

```
27 Объявляет — ITargetPlatformManagerModule* Module = FModuleManager::LoadModulePtr<ITargetPlatformManagerModule>("TargetPlatform");
28 Если (Module)
30   Вызывает Module->Initialize()
32 Возвращает Module
```

<a id="sym-968401"></a>

## ITargetPlatformManagerModule::FindAudioFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 41 · prototype

```
const class IAudioFormat * ITargetPlatformManagerModule::FindAudioFormat(FName Name)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968402"></a>

## ITargetPlatformManagerModule::FindPhysXCooking

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 49 · prototype

```
const class IPhysXCooking * ITargetPlatformManagerModule::FindPhysXCooking(FName Name)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968403"></a>

## ITargetPlatformManagerModule::FindShaderFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 57 · prototype

```
const class IShaderFormat * ITargetPlatformManagerModule::FindShaderFormat(FName Name)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968404"></a>

## ITargetPlatformManagerModule::FindTextureFormat

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 65 · prototype

```
const class ITextureFormat * ITargetPlatformManagerModule::FindTextureFormat(FName Name)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968405"></a>

## ITargetPlatformManagerModule::FindTargetDevice

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 73 · prototype

```
ITargetDevicePtr ITargetPlatformManagerModule::FindTargetDevice(const FTargetDeviceId & DeviceId)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968406"></a>

## ITargetPlatformManagerModule::FindTargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 81 · prototype

```
ITargetPlatform * ITargetPlatformManagerModule::FindTargetPlatform(FStringView Name)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968407"></a>

## ITargetPlatformManagerModule::FindTargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 89 · prototype

```
ITargetPlatform * ITargetPlatformManagerModule::FindTargetPlatform(FName Name)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968408"></a>

## ITargetPlatformManagerModule::FindTargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 97 · prototype

```
ITargetPlatform * ITargetPlatformManagerModule::FindTargetPlatform(const TCHAR * Name)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968409"></a>

## ITargetPlatformManagerModule::FindTargetPlatformWithSupport

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 106 · prototype

```
ITargetPlatform * ITargetPlatformManagerModule::FindTargetPlatformWithSupport(FName SupportType,FName RequiredSupportedValue)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968410"></a>

## ITargetPlatformManagerModule::GetCookingTargetPlatforms

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 114 · prototype

```
const TArray<ITargetPlatform * > & ITargetPlatformManagerModule::GetCookingTargetPlatforms()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968411"></a>

## ITargetPlatformManagerModule::GetActiveTargetPlatforms

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 121 · prototype

```
const TArray<ITargetPlatform * > & ITargetPlatformManagerModule::GetActiveTargetPlatforms()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968412"></a>

## ITargetPlatformManagerModule::GetAudioFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 128 · prototype

```
const TArray<const class IAudioFormat * > & ITargetPlatformManagerModule::GetAudioFormats()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968413"></a>

## ITargetPlatformManagerModule::GetPhysXCooking

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 135 · prototype

```
const TArray<const class IPhysXCooking * > & ITargetPlatformManagerModule::GetPhysXCooking()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968414"></a>

## ITargetPlatformManagerModule::GetRunningTargetPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 144 · prototype

```
ITargetPlatform * ITargetPlatformManagerModule::GetRunningTargetPlatform()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968415"></a>

## ITargetPlatformManagerModule::GetShaderFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 151 · prototype

```
const TArray<const class IShaderFormat * > & ITargetPlatformManagerModule::GetShaderFormats()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968416"></a>

## ITargetPlatformManagerModule::GetTargetPlatforms

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 158 · prototype

```
const TArray<ITargetPlatform * > & ITargetPlatformManagerModule::GetTargetPlatforms()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968417"></a>

## ITargetPlatformManagerModule::GetTargetPlatformControls

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 159 · prototype

```
const TArray<ITargetPlatformControls * > & ITargetPlatformManagerModule::GetTargetPlatformControls()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968418"></a>

## ITargetPlatformManagerModule::GetTargetPlatformSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 160 · prototype

```
const TArray<ITargetPlatformSettings * > & ITargetPlatformManagerModule::GetTargetPlatformSettings()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968419"></a>

## ITargetPlatformManagerModule::GetTextureFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 168 · function

```
TArray<const class ITextureFormat * > ITargetPlatformManagerModule::GetTextureFormats()
```

AST · строки 168–168

```
168 Возвращает {}
```

<a id="sym-968420"></a>

## ITargetPlatformManagerModule::HasInitErrors

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 176 · prototype

```
bool ITargetPlatformManagerModule::HasInitErrors(FString * OutErrorMessages) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968421"></a>

## ITargetPlatformManagerModule::Invalidate

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 184 · prototype

```
void ITargetPlatformManagerModule::Invalidate()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968422"></a>

## ITargetPlatformManagerModule::RestrictFormatsToRuntimeOnly

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 191 · prototype

```
bool ITargetPlatformManagerModule::RestrictFormatsToRuntimeOnly()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968423"></a>

## ITargetPlatformManagerModule::ShaderFormatVersion

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 199 · prototype

```
uint32 ITargetPlatformManagerModule::ShaderFormatVersion(FName Name)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968424"></a>

## ITargetPlatformManagerModule::UpdatePlatformEnvironment

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 205 · function

```
bool ITargetPlatformManagerModule::UpdatePlatformEnvironment(const FString & PlatformName,TArray<FString> & Keys,TArray<FString> & Values)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 205–205

```
205 Возвращает false
```

<a id="sym-968425"></a>

## ITargetPlatformManagerModule::SetupEnvironmentVariables

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 210 · prototype

```
void ITargetPlatformManagerModule::SetupEnvironmentVariables(TArray<FString> & EnvVarNames,const TArray<FString> & EnvVarValues)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968426"></a>

## ITargetPlatformManagerModule::GetOnTargetPlatformsInvalidatedDelegate

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 213 · prototype

```
FOnTargetPlatformsInvalidated & ITargetPlatformManagerModule::GetOnTargetPlatformsInvalidatedDelegate()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968427"></a>

## ITargetPlatformManagerModule::UpdateAfterSDKInstall

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 217 · prototype

```
bool ITargetPlatformManagerModule::UpdateAfterSDKInstall(FName TargetPlatformName)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968428"></a>

## ITargetPlatformManagerModule::~ITargetPlatformManagerModule

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 221 · prototype

```
ITargetPlatformManagerModule::~ITargetPlatformManagerModule()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968429"></a>

## ITargetPlatformManagerModule::Initialize

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformManagerModule.h, строка 230 · prototype

```
void ITargetPlatformManagerModule::Initialize()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968430"></a>

## ITargetPlatformModule::~ITargetPlatformModule

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformModule.h, строка 24 · function

```
ITargetPlatformModule::~ITargetPlatformModule()
```

AST · строки 24–31

```
26 Перебор — for (ITargetPlatform* TP : AllTargetPlatforms)
28   Операция — delete TP
30 Вызывает AllTargetPlatforms.Empty()
```

<a id="sym-968431"></a>

## ITargetPlatformModule::GetTargetPlatforms

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformModule.h, строка 39 · function

```
TArray<ITargetPlatform * > ITargetPlatformModule::GetTargetPlatforms()
```

AST · строки 39–47

```
41 Если (AllTargetPlatforms.Num() == 0)
43   Вызывает GetTargetPlatforms(AllTargetPlatforms, PlatformSettings, PlatformControls)
46 Возвращает AllTargetPlatforms
```

<a id="sym-968432"></a>

## ITargetPlatformModule::GetTargetPlatforms

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformModule.h, строка 57 · prototype

```
void ITargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968433"></a>

## ITargetPlatformModule::GetTargetPlatforms

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformModule.h, строка 58 · function

```
void ITargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

Передаёт управление GetTargetPlatforms с аргументами TargetPlatforms. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает GetTargetPlatforms(TargetPlatforms)
```

<a id="sym-968434"></a>

## ITargetPlatformSettings::GetConfigSystem

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 125 · prototype

```
FConfigCacheIni * ITargetPlatformSettings::GetConfigSystem() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968435"></a>

## ITargetPlatformSettings::IniPlatformName

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 132 · prototype

```
FString ITargetPlatformSettings::IniPlatformName() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968436"></a>

## ITargetPlatformSettings::SupportsValueForType

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 141 · prototype

```
bool ITargetPlatformSettings::SupportsValueForType(FName SupportedType,FName RequiredSupportedValue) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968437"></a>

## ITargetPlatformSettings::UsesForwardShading

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 146 · prototype

```
bool ITargetPlatformSettings::UsesForwardShading() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968438"></a>

## ITargetPlatformSettings::UsesDBuffer

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 151 · prototype

```
bool ITargetPlatformSettings::UsesDBuffer() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968439"></a>

## ITargetPlatformSettings::UsesBasePassVelocity

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 156 · prototype

```
bool ITargetPlatformSettings::UsesBasePassVelocity() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968440"></a>

## ITargetPlatformSettings::UsesSelectiveBasePassOutputs

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 161 · prototype

```
bool ITargetPlatformSettings::UsesSelectiveBasePassOutputs() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968441"></a>

## ITargetPlatformSettings::ShouldStripNaniteFallbackMeshes

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 166 · prototype

```
bool ITargetPlatformSettings::ShouldStripNaniteFallbackMeshes() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968442"></a>

## ITargetPlatformSettings::UsesDistanceFields

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 171 · prototype

```
bool ITargetPlatformSettings::UsesDistanceFields() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968443"></a>

## ITargetPlatformSettings::UsesRayTracing

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 176 · prototype

```
bool ITargetPlatformSettings::UsesRayTracing() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968444"></a>

## ITargetPlatformSettings::GetRayTracingMode

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 181 · prototype

```
ERayTracingRuntimeMode ITargetPlatformSettings::GetRayTracingMode() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968445"></a>

## ITargetPlatformSettings::GetSupportedHardwareMask

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 189 · prototype

```
uint32 ITargetPlatformSettings::GetSupportedHardwareMask() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968446"></a>

## ITargetPlatformSettings::GetStaticMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 194 · prototype

```
EOfflineBVHMode ITargetPlatformSettings::GetStaticMeshOfflineBVHMode() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968447"></a>

## ITargetPlatformSettings::GetStaticMeshOfflineBVHCompression

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 199 · prototype

```
bool ITargetPlatformSettings::GetStaticMeshOfflineBVHCompression() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968448"></a>

## ITargetPlatformSettings::GetSkeletalMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 204 · prototype

```
EOfflineBVHMode ITargetPlatformSettings::GetSkeletalMeshOfflineBVHMode() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968449"></a>

## ITargetPlatformSettings::ForcesSimpleSkyDiffuse

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 209 · prototype

```
bool ITargetPlatformSettings::ForcesSimpleSkyDiffuse() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968450"></a>

## ITargetPlatformSettings::VelocityEncodeDepth

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 214 · prototype

```
bool ITargetPlatformSettings::VelocityEncodeDepth() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968451"></a>

## ITargetPlatformSettings::GetDownSampleMeshDistanceFieldDivider

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 221 · prototype

```
float ITargetPlatformSettings::GetDownSampleMeshDistanceFieldDivider() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968452"></a>

## ITargetPlatformSettings::GetHeightFogModeForOpaque

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 227 · prototype

```
int32 ITargetPlatformSettings::GetHeightFogModeForOpaque() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968453"></a>

## ITargetPlatformSettings::UsesMobileDBuffer

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 232 · prototype

```
bool ITargetPlatformSettings::UsesMobileDBuffer() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968454"></a>

## ITargetPlatformSettings::UsesASTCHDR

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 237 · prototype

```
bool ITargetPlatformSettings::UsesASTCHDR() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968455"></a>

## ITargetPlatformSettings::GetFallbackASTCHDR

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 242 · prototype

```
FName ITargetPlatformSettings::GetFallbackASTCHDR() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968456"></a>

## ITargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 249 · prototype

```
void ITargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968457"></a>

## ITargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 256 · prototype

```
void ITargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968458"></a>

## ITargetPlatformSettings::GetRayTracingShaderFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 263 · prototype

```
void ITargetPlatformSettings::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968459"></a>

## ITargetPlatformSettings::SupportsFeature

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 271 · prototype

```
bool ITargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968460"></a>

## ITargetPlatformSettings::GetPossibleArchitectures

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 278 · prototype

```
void ITargetPlatformSettings::GetPossibleArchitectures(TArray<FString> & OutArchitectures) const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968461"></a>

## ITargetPlatformSettings::GetHostArchitecture

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 285 · prototype

```
FString ITargetPlatformSettings::GetHostArchitecture() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968462"></a>

## ITargetPlatformSettings::GetShaderFormatModuleHints

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 293 · prototype

```
void ITargetPlatformSettings::GetShaderFormatModuleHints(TArray<FName> & OutModuleNames) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968463"></a>

## ITargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 300 · prototype

```
void ITargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968464"></a>

## ITargetPlatformSettings::GetTextureLODSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 312 · prototype

```
const class UTextureLODSettings & ITargetPlatformSettings::GetTextureLODSettings() const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968465"></a>

## ITargetPlatformSettings::RegisterTextureLODSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 317 · prototype

```
void ITargetPlatformSettings::RegisterTextureLODSettings(const class UTextureLODSettings * InTextureLODSettings)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968466"></a>

## ITargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 324 · prototype

```
const class FStaticMeshLODSettings & ITargetPlatformSettings::GetStaticMeshLODSettings() const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968467"></a>

## ITargetPlatformSettings::IsRunningPlatform

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 335 · prototype

```
bool ITargetPlatformSettings::IsRunningPlatform() const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968468"></a>

## ITargetPlatformSettings::~ITargetPlatformSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettings.h, строка 338 · prototype

```
ITargetPlatformSettings::~ITargetPlatformSettings()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968469"></a>

## ITargetPlatformSettingsModule::~ITargetPlatformSettingsModule

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettingsModule.h, строка 19 · function

```
ITargetPlatformSettingsModule::~ITargetPlatformSettingsModule()
```

AST · строки 19–26

```
21 Перебор — for (ITargetPlatformSettings* TP : AllTargetPlatforms)
23   Операция — delete TP
25 Вызывает AllTargetPlatforms.Empty()
```

<a id="sym-968470"></a>

## ITargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettingsModule.h, строка 34 · function

```
TArray<ITargetPlatformSettings * > ITargetPlatformSettingsModule::GetTargetPlatformSettings()
```

AST · строки 34–42

```
36 Если (AllTargetPlatforms.Num() == 0)
38   Вызывает GetTargetPlatformSettings(AllTargetPlatforms)
41 Возвращает AllTargetPlatforms
```

<a id="sym-968471"></a>

## ITargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/TargetPlatform/Public/Interfaces/ITargetPlatformSettingsModule.h, строка 49 · prototype

```
void ITargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968472"></a>

## FTargetDeviceId::FTargetDeviceId

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 15 · function

```
FTargetDeviceId::FTargetDeviceId()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-968473"></a>

## FTargetDeviceId::FTargetDeviceId

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 23 · function

```
FTargetDeviceId::FTargetDeviceId(const FString & InPlatformName,const FString & InDeviceName)
```

AST · строки 23–26

```
24 Инициализирует — : PlatformName(InPlatformName) , DeviceName(InDeviceName)
26 Пустое тело функции.
```

<a id="sym-968474"></a>

## FTargetDeviceId::operator ==

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 36 · function

```
bool FTargetDeviceId::operator ==(const FTargetDeviceId & Other) const
```

AST · строки 36–39

```
38 Возвращает ((PlatformName == Other.PlatformName) && (DeviceName == Other.DeviceName))
```

<a id="sym-968475"></a>

## FTargetDeviceId::operator !=

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 47 · function

```
bool FTargetDeviceId::operator !=(const FTargetDeviceId & Other) const
```

AST · строки 47–50

```
49 Возвращает ((PlatformName != Other.PlatformName) || (DeviceName != Other.DeviceName))
```

<a id="sym-968476"></a>

## operator <<

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 59 · function

```
FArchive & operator <<(FArchive & Ar,FTargetDeviceId & Uri)
```

Границы Ctags · строки 59–62

```
61 Возвращает Ar << Uri.PlatformName << Uri.DeviceName
```

<a id="sym-968477"></a>

## FTargetDeviceId::GetDeviceName

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 71 · function

```
const FString & FTargetDeviceId::GetDeviceName() const
```

Границы Ctags · строки 71–74

```
73 Возвращает DeviceName
```

<a id="sym-968478"></a>

## FTargetDeviceId::GetPlatformName

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 81 · function

```
const FString & FTargetDeviceId::GetPlatformName() const
```

Границы Ctags · строки 81–84

```
83 Возвращает PlatformName
```

<a id="sym-968479"></a>

## FTargetDeviceId::IsValid

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 91 · function

```
bool FTargetDeviceId::IsValid() const
```

AST · строки 91–94

```
93 Возвращает (!PlatformName.IsEmpty() && !DeviceName.IsEmpty())
```

<a id="sym-968480"></a>

## FTargetDeviceId::ToString

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 101 · function

```
FString FTargetDeviceId::ToString() const
```

AST · строки 101–104

```
103 Возвращает PlatformName + TEXT("@") + DeviceName
```

<a id="sym-968481"></a>

## GetTypeHash

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 114 · function

```
uint32 GetTypeHash(const FTargetDeviceId & Uri)
```

AST · строки 114–117

```
116 Возвращает GetTypeHash(Uri.ToString())
```

<a id="sym-968482"></a>

## FTargetDeviceId::Parse

Source/Developer/TargetPlatform/Public/Interfaces/TargetDeviceId.h, строка 128 · function

```
bool FTargetDeviceId::Parse(const FString & IdString,FTargetDeviceId & OutId)
```

AST · строки 128–131

```
130 Возвращает IdString.Split(TEXT("@"), &OutId.PlatformName, &OutId.DeviceName, ESearchCase::CaseSensitive)
```

<a id="sym-968483"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureBuildFunction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968484"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 42 · function

```
void ReadCbField(FCbFieldView Field,bool & OutValue)
```

AST · строки 42–42

```
42 Записывает в OutValue значение Field.AsBool(OutValue)
```

<a id="sym-968485"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 43 · function

```
void ReadCbField(FCbFieldView Field,int32 & OutValue)
```

AST · строки 43–43

```
43 Записывает в OutValue значение Field.AsInt32(OutValue)
```

<a id="sym-968486"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 44 · function

```
void ReadCbField(FCbFieldView Field,uint8 & OutValue)
```

AST · строки 44–44

```
44 Записывает в OutValue значение Field.AsUInt8(OutValue)
```

<a id="sym-968487"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 45 · function

```
void ReadCbField(FCbFieldView Field,uint32 & OutValue)
```

AST · строки 45–45

```
45 Записывает в OutValue значение Field.AsUInt32(OutValue)
```

<a id="sym-968488"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 46 · function

```
void ReadCbField(FCbFieldView Field,float & OutValue)
```

AST · строки 46–46

```
46 Записывает в OutValue значение Field.AsFloat(OutValue)
```

<a id="sym-968489"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 47 · function

```
void ReadCbField(FCbFieldView Field,FGuid & OutValue)
```

AST · строки 47–47

```
47 Записывает в OutValue значение Field.AsUuid()
```

<a id="sym-968490"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 49 · function

```
void ReadCbField(FCbFieldView Field,FName & OutValue)
```

AST · строки 49–55

```
51 Если (Field.IsString())
53   Записывает в OutValue значение FName(FUTF8ToTCHAR(Field.AsString()))
```

<a id="sym-968491"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 57 · function

```
void ReadCbField(FCbFieldView Field,FColor & OutValue)
```

AST · строки 57–64

```
59 Объявляет — FCbFieldViewIterator It = Field.AsArrayView().CreateViewIterator();
60 Записывает в OutValue.A значение It++->AsUInt8(OutValue.A)
61 Записывает в OutValue.R значение It++->AsUInt8(OutValue.R)
62 Записывает в OutValue.G значение It++->AsUInt8(OutValue.G)
63 Записывает в OutValue.B значение It++->AsUInt8(OutValue.B)
```

<a id="sym-968492"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 66 · function

```
void ReadCbField(FCbFieldView Field,FVector2f & OutValue)
```

AST · строки 66–71

```
68 Объявляет — FCbFieldViewIterator It = Field.AsArrayView().CreateViewIterator();
69 Записывает в OutValue.X значение It++->AsFloat(OutValue.X)
70 Записывает в OutValue.Y значение It++->AsFloat(OutValue.Y)
```

<a id="sym-968493"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 73 · function

```
void ReadCbField(FCbFieldView Field,FVector4f & OutValue)
```

AST · строки 73–80

```
75 Объявляет — FCbFieldViewIterator It = Field.AsArrayView().CreateViewIterator();
76 Записывает в OutValue.X значение It++->AsFloat(OutValue.X)
77 Записывает в OutValue.Y значение It++->AsFloat(OutValue.Y)
78 Записывает в OutValue.Z значение It++->AsFloat(OutValue.Z)
79 Записывает в OutValue.W значение It++->AsFloat(OutValue.W)
```

<a id="sym-968494"></a>

## ReadCbField

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 82 · function

```
void ReadCbField(FCbFieldView Field,FIntPoint & OutValue)
```

AST · строки 82–87

```
84 Объявляет — FCbFieldViewIterator It = Field.AsArrayView().CreateViewIterator();
85 Записывает в OutValue.X значение It++->AsInt32(OutValue.X)
86 Записывает в OutValue.Y значение It++->AsInt32(OutValue.Y)
```

<a id="sym-968495"></a>

## ReadBuildSettingsFromCompactBinary

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 89 · function

```
FTextureBuildSettings ReadBuildSettingsFromCompactBinary(const FCbObjectView & Object)
```

AST · строки 89–175

```
91 Объявляет — FTextureBuildSettings BuildSettings;
92 Записывает в BuildSettings.FormatConfigOverride значение Object["FormatConfigOverride"].AsObjectView()
93 Объявляет — FCbObjectView ColorAdjustmentCbObj = Object["ColorAdjustment"].AsObjectView();
94 Объявляет — FColorAdjustmentParameters& ColorAdjustment = BuildSettings.ColorAdjustment;
95 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustBrightness"], ColorAdjustment.AdjustBrightness)
96 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustBrightnessCurve"], ColorAdjustment.AdjustBrightnessCurve)
97 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustSaturation"], ColorAdjustment.AdjustSaturation)
98 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustVibrance"], ColorAdjustment.AdjustVibrance)
99 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustRGBCurve"], ColorAdjustment.AdjustRGBCurve)
100 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustHue"], ColorAdjustment.AdjustHue)
101 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustMinAlpha"], ColorAdjustment.AdjustMinAlpha)
102 Вызывает ReadCbField(ColorAdjustmentCbObj["AdjustMaxAlpha"], ColorAdjustment.AdjustMaxAlpha)
103 Записывает в BuildSettings.bUseNewMipFilter значение Object["bUseNewMipFilter"].AsBool(BuildSettings.bUseNewMipFilter)
104 Записывает в BuildSettings.bNormalizeNormals значение Object["bNormalizeNormals"].AsBool(BuildSettings.bNormalizeNormals)
105 Записывает в BuildSettings.bDoScaleMipsForAlphaCoverage значение Object["bDoScaleMipsForAlphaCoverage"].AsBool(BuildSettings.bDoScaleMipsForAlphaCoverage)
106 Вызывает ReadCbField(Object["AlphaCoverageThresholds"], BuildSettings.AlphaCoverageThresholds)
107 Вызывает ReadCbField(Object["MipSharpening"], BuildSettings.MipSharpening)
108 Вызывает ReadCbField(Object["DiffuseConvolveMipLevel"], BuildSettings.DiffuseConvolveMipLevel)
109 Вызывает ReadCbField(Object["SharpenMipKernelSize"], BuildSettings.SharpenMipKernelSize)
110 Вызывает ReadCbField(Object["MaxTextureResolution"], BuildSettings.MaxTextureResolution)
111 Вызывает check( BuildSettings.MaxTextureResolution != 0 )
112 Вызывает ReadCbField(Object["TextureFormatName"], BuildSettings.TextureFormatName)
113 Вызывает ReadCbField(Object["bHDRSource"], BuildSettings.bHDRSource)
114 Вызывает ReadCbField(Object["MipGenSettings"], BuildSettings.MipGenSettings)
115 Записывает в BuildSettings.bCubemap значение Object["bCubemap"].AsBool(BuildSettings.bCubemap)
116 Записывает в BuildSettings.bTextureArray значение Object["bTextureArray"].AsBool(BuildSettings.bTextureArray)
117 Записывает в BuildSettings.bVolume значение Object["bVolume"].AsBool(BuildSettings.bVolume)
118 Записывает в BuildSettings.bLongLatSource значение Object["bLongLatSource"].AsBool(BuildSettings.bLongLatSource)
119 Записывает в BuildSettings.bSRGB значение Object["bSRGB"].AsBool(BuildSettings.bSRGB)
120 Вызывает ReadCbField(Object["SourceEncodingOverride"], BuildSettings.SourceEncodingOverride)
121 Записывает в BuildSettings.bHasColorSpaceDefinition значение Object["bHasColorSpaceDefinition"].AsBool(BuildSettings.bHasColorSpaceDefinition)
122 Вызывает ReadCbField(Object["RedChromaticityCoordinate"], BuildSettings.RedChromaticityCoordinate)
123 Вызывает ReadCbField(Object["GreenChromaticityCoordinate"], BuildSettings.GreenChromaticityCoordinate)
124 Вызывает ReadCbField(Object["BlueChromaticityCoordinate"], BuildSettings.BlueChromaticityCoordinate)
125 Вызывает ReadCbField(Object["WhiteChromaticityCoordinate"], BuildSettings.WhiteChromaticityCoordinate)
126 Вызывает ReadCbField(Object["ChromaticAdaptationMethod"], BuildSettings.ChromaticAdaptationMethod)
127 Записывает в BuildSettings.bUseLegacyGamma значение Object["bUseLegacyGamma"].AsBool(BuildSettings.bUseLegacyGamma)
128 Записывает в BuildSettings.bPreserveBorder значение Object["bPreserveBorder"].AsBool(BuildSettings.bPreserveBorder)
129 Записывает в BuildSettings.bForceNoAlphaChannel значение Object["bForceNoAlphaChannel"].AsBool(BuildSettings.bForceNoAlphaChannel)
130 Записывает в BuildSettings.bForceAlphaChannel значение Object["bForceAlphaChannel"].AsBool(BuildSettings.bForceAlphaChannel)
131 Записывает в BuildSettings.bComputeBokehAlpha значение Object["bComputeBokehAlpha"].AsBool(BuildSettings.bComputeBokehAlpha)
132 Записывает в BuildSettings.bReplicateRed значение Object["bReplicateRed"].AsBool(BuildSettings.bReplicateRed)
133 Записывает в BuildSettings.bReplicateAlpha значение Object["bReplicateAlpha"].AsBool(BuildSettings.bReplicateAlpha)
134 Записывает в BuildSettings.bDownsampleWithAverage значение Object["bDownsampleWithAverage"].AsBool(BuildSettings.bDownsampleWithAverage)
135 Записывает в BuildSettings.bSharpenWithoutColorShift значение Object["bSharpenWithoutColorShift"].AsBool(BuildSettings.bSharpenWithoutColorShift)
136 Записывает в BuildSettings.bBorderColorBlack значение Object["bBorderColorBlack"].AsBool(BuildSettings.bBorderColorBlack)
137 Записывает в BuildSettings.bFlipGreenChannel значение Object["bFlipGreenChannel"].AsBool(BuildSettings.bFlipGreenChannel)
138 Записывает в BuildSettings.bApplyYCoCgBlockScale значение Object["bApplyYCoCgBlockScale"].AsBool(BuildSettings.bApplyYCoCgBlockScale)
139 Записывает в BuildSettings.bApplyKernelToTopMip значение Object["bApplyKernelToTopMip"].AsBool(BuildSettings.bApplyKernelToTopMip)
140 Записывает в BuildSettings.bRenormalizeTopMip значение Object["bRenormalizeTopMip"].AsBool(BuildSettings.bRenormalizeTopMip)
141 Записывает в BuildSettings.bCPUAccessible значение Object["bCPUAccessible"].AsBool(BuildSettings.bCPUAccessible)
142 Вызывает ReadCbField(Object["CompositeTextureMode"], BuildSettings.CompositeTextureMode)
143 Вызывает ReadCbField(Object["CompositePower"], BuildSettings.CompositePower)
144 Вызывает ReadCbField(Object["LODBias"], BuildSettings.LODBias)
145 Вызывает ReadCbField(Object["LODBiasWithCinematicMips"], BuildSettings.LODBiasWithCinematicMips)
146 Записывает в BuildSettings.bStreamable_Unused значение Object["bStreamable"].AsBool(BuildSettings.bStreamable_Unused)
147 Записывает в BuildSettings.bVirtualStreamable значение Object["bVirtualStreamable"].AsBool(BuildSettings.bVirtualStreamable)
148 Записывает в BuildSettings.bChromaKeyTexture значение Object["bChromaKeyTexture"].AsBool(BuildSettings.bChromaKeyTexture)
149 Вызывает ReadCbField(Object["PowerOfTwoMode"], BuildSettings.PowerOfTwoMode)
150 Вызывает ReadCbField(Object["PaddingColor"], BuildSettings.PaddingColor)
151 Записывает в BuildSettings.bPadWithBorderColor значение Object["bPadWithBorderColor"].AsBool(BuildSettings.bPadWithBorderColor)
152 Вызывает ReadCbField(Object["ResizeDuringBuildX"], BuildSettings.ResizeDuringBuildX)
153 Вызывает ReadCbField(Object["ResizeDuringBuildY"], BuildSettings.ResizeDuringBuildY)
154 Вызывает ReadCbField(Object["ChromaKeyColor"], BuildSettings.ChromaKeyColor)
155 Вызывает ReadCbField(Object["ChromaKeyThreshold"], BuildSettings.ChromaKeyThreshold)
156 Вызывает ReadCbField(Object["CompressionQuality"], BuildSettings.CompressionQuality)
157 Вызывает ReadCbField(Object["LossyCompressionAmount"], BuildSettings.LossyCompressionAmount)
158 Вызывает ReadCbField(Object["Downscale"], BuildSettings.Downscale)
159 Вызывает ReadCbField(Object["DownscaleOptions"], BuildSettings.DownscaleOptions)
160 Вызывает ReadCbField(Object["VirtualAddressingModeX"], BuildSettings.VirtualAddressingModeX)
161 Вызывает ReadCbField(Object["VirtualAddressingModeY"], BuildSettings.VirtualAddressingModeY)
162 Вызывает ReadCbField(Object["VirtualTextureTileSize"], BuildSettings.VirtualTextureTileSize)
163 Вызывает ReadCbField(Object["VirtualTextureBorderSize"], BuildSettings.VirtualTextureBorderSize)
164 Записывает в BuildSettings.OodleEncodeEffort значение Object["OodleEncodeEffort"].AsUInt8(BuildSettings.OodleEncodeEffort)
165 Записывает в BuildSettings.OodleUniversalTiling значение Object["OodleUniversalTiling"].AsUInt8(BuildSettings.OodleUniversalTiling)
166 Записывает в BuildSettings.bOodleUsesRDO значение Object["bOodleUsesRDO"].AsBool(BuildSettings.bOodleUsesRDO)
167 Записывает в BuildSettings.OodleRDO значение Object["OodleRDO"].AsUInt8(BuildSettings.OodleRDO)
168 Записывает в BuildSettings.bOodlePreserveExtremes значение Object["bOodlePreserveExtremes"].AsBool(BuildSettings.bOodlePreserveExtremes)
169 Вызывает ReadCbField(Object["OodleTextureSdkVersion"], BuildSettings.OodleTextureSdkVersion)
170 Вызывает ReadCbField(Object["TextureAddressModeX"], BuildSettings.TextureAddressModeX)
171 Вызывает ReadCbField(Object["TextureAddressModeY"], BuildSettings.TextureAddressModeY)
172 Вызывает ReadCbField(Object["TextureAddressModeZ"], BuildSettings.TextureAddressModeZ)
174 Возвращает BuildSettings
```

<a id="sym-968496"></a>

## GetResolvedBuildSettings

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 178 · function

```
bool GetResolvedBuildSettings(const FCbObject & Settings,FTextureBuildSettings * OutBuildSettings,const ITextureFormat ** OutTextureFormat)
```

AST · строки 178–225

```
180 Записывает в *OutBuildSettings значение ReadBuildSettingsFromCompactBinary(Settings["Build"].AsObjectView())
182 Объявляет — const uint16 RequiredTextureFormatVersion = Settings["FormatVersion"].AsUInt16();
183 Объявляет — const ITextureFormat* TextureFormat = nullptr;
184 Если (ITextureFormatManagerModule* TFM = GetTextureFormatManager())
186   Записывает в TextureFormat значение TFM->FindTextureFormat(OutBuildSettings->TextureFormatName)
188 Иначе
190   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "TextureFormatManager not found!")
191   Возвращает false
194 Если (!TextureFormat)
196   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "Texture format %ls not found", *WriteToString<128>(OutBuildSettings->TextureFormatName))
197   Возвращает false
200 Если (OutTextureFormat)
202   Записывает в *OutTextureFormat значение TextureFormat
205 Объявляет — const uint16 CurrentTextureFormatVersion = TextureFormat->GetVersion(OutBuildSettings->TextureFormatName, OutBuildSettings);
206 Если (CurrentTextureFormatVersion != RequiredTextureFormatVersion)
208   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "%ls has version %hu when version %hu is required.", *OutBuildSettings->TextureFormatName.ToString(), CurrentTextureFormatVersion, RequiredTextureFormatVersion)
209   Операция — ;
210   Возвращает false
213 Объявляет — const FChildTextureFormat* ChildTextureFormat = TextureFormat->GetChildFormat();
214 Если (ChildTextureFormat)
216   Записывает в OutBuildSettings->BaseTextureFormatName значение ChildTextureFormat->GetBaseFormatName(OutBuildSettings->TextureFormatName)
218 Иначе
220   Записывает в OutBuildSettings->BaseTextureFormatName значение OutBuildSettings->TextureFormatName
223 Записывает в OutBuildSettings->BaseTextureFormat значение GetTextureFormatManager()->FindTextureFormat(OutBuildSettings->BaseTextureFormatName)
224 Возвращает true
```

<a id="sym-968497"></a>

## GetImageInfoFromCb

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 228 · function

```
bool GetImageInfoFromCb(FCbFieldView InSource,FImageInfo * OutImageInfo,int32 * OutMipCount)
```

AST · строки 228–239

```
230 Записывает в OutImageInfo->Format значение FImageCoreUtils::ConvertToRawImageFormat((ETextureSourceFormat)InSource["SourceFormat"].AsUInt8())
231 Записывает в OutImageInfo->GammaSpace значение (EGammaSpace)InSource["GammaSpace"].AsUInt8()
232 Записывает в OutImageInfo->NumSlices значение InSource["NumSlices"].AsInt32()
233 Записывает в OutImageInfo->SizeX значение InSource["SizeX"].AsInt32()
234 Записывает в OutImageInfo->SizeY значение InSource["SizeY"].AsInt32()
236 Записывает в *OutMipCount значение InSource["Mips"].AsArrayView().Num()
238 Возвращает true
```

<a id="sym-968498"></a>

## TryReadTextureSourceFromCompactBinary

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 242 · function

```
bool TryReadTextureSourceFromCompactBinary(FCbFieldView Source,UE::DerivedData::FBuildContext & Context,bool bVolume,TArray<FImage> & OutMips)
```

AST · строки 242–308

```
245 Объявляет — FSharedBuffer InputBuffer = Context.FindInput(Source.GetName());
246 Если (!InputBuffer)
248   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "Missing input '%ls'.", *WriteToString<64>(Source.GetName()))
249   Возвращает false
251 Если ( InputBuffer.GetSize() == 0 )
253   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "Input size zero '%ls'.", *WriteToString<64>(Source.GetName()))
254   Возвращает false
258 Объявляет — ETextureSourceFormat SourceFormat = (ETextureSourceFormat)Source["SourceFormat"].AsUInt8();
260 Объявляет — ERawImageFormat::Type RawImageFormat = FImageCoreUtils::ConvertToRawImageFormat(SourceFormat);
262 Объявляет — EGammaSpace GammaSpace = (EGammaSpace)Source["GammaSpace"].AsUInt8();
263 Объявляет — int32 NumSlices = Source["NumSlices"].AsInt32();
264 Объявляет — int32 SizeX = Source["SizeX"].AsInt32();
265 Объявляет — int32 SizeY = Source["SizeY"].AsInt32();
266 Объявляет — int32 MipSizeX = SizeX;
267 Объявляет — int32 MipSizeY = SizeY;
269 Объявляет — const uint8* DecompressedSourceData = (const uint8*)InputBuffer.GetData();
270 Объявляет — int64 DecompressedSourceDataSize = InputBuffer.GetSize();
272 Объявляет — FCbArrayView MipsCbArrayView = Source["Mips"].AsArrayView();
273 Вызывает OutMips.Reserve(IntCastChecked<int32>(MipsCbArrayView.Num()))
274 Перебор — for (FCbFieldView MipsCbArrayIt : MipsCbArrayView)
276   Объявляет — FCbObjectView MipCbObjectView = MipsCbArrayIt.AsObjectView();
277   Объявляет — int64 MipOffset = MipCbObjectView["Offset"].AsInt64();
278   Объявляет — int64 MipSize = MipCbObjectView["Size"].AsInt64();
280   Объявляет — FImage& SourceMip = OutMips.Emplace_GetRef( MipSizeX, MipSizeY, NumSlices, RawImageFormat, GammaSpace );
287   Вызывает check( MipOffset + MipSize <= DecompressedSourceDataSize )
288   Вызывает check( SourceMip.GetImageSizeBytes() == MipSize )
290   Вызывает SourceMip.RawData.Reset(MipSize)
291   Вызывает SourceMip.RawData.AddUninitialized(MipSize)
293   Вызывает FMemory::Memcpy( SourceMip.RawData.GetData(), DecompressedSourceData + MipOffset, MipSize )
299   Записывает в MipSizeX значение FEncodedTextureDescription::GetMipWidth(MipSizeX, 1)
300   Записывает в MipSizeY значение FEncodedTextureDescription::GetMipHeight(MipSizeY, 1)
301   Если ( bVolume )
303     Записывает в NumSlices значение FEncodedTextureDescription::GetMipDepth(NumSlices, 1, true)
307 Возвращает true
```

<a id="sym-968499"></a>

## FTextureBuildFunction::GetVersion

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 310 · function

```
FGuid FTextureBuildFunction::GetVersion() const
```

AST · строки 310–329

```
312 Объявляет — UE::DerivedData::FBuildVersionBuilder Builder;
313 Операция — Builder << TextureBuildFunctionVersion
314 Объявляет — ITextureFormat* TextureFormat = nullptr;
315 Вызывает GetVersion(Builder, TextureFormat)
316 Если (TextureFormat)
318   Объявляет — TArray<FName> SupportedFormats;
319   Вызывает TextureFormat->GetSupportedFormats(SupportedFormats)
320   Объявляет — TArray<uint16> SupportedFormatVersions;
321   Перебор — for (const FName& SupportedFormat : SupportedFormats)
323     Вызывает SupportedFormatVersions.AddUnique(TextureFormat->GetVersion(SupportedFormat))
325   Вызывает SupportedFormatVersions.Sort()
326   Операция — Builder << SupportedFormatVersions
328 Возвращает Builder.Build()
```

<a id="sym-968500"></a>

## FTextureBuildFunction::Configure

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 331 · function

```
void FTextureBuildFunction::Configure(UE::DerivedData::FBuildConfigContext & Context) const
```

AST · строки 331–351

```
333 Вызывает Context.SetTypeName(UTF8TEXTVIEW("Texture"))
334 Вызывает Context.SetCacheBucket(UE::DerivedData::FCacheBucket(ANSITEXTVIEW("Texture")))
336 Объявляет — const FCbObject Settings = Context.FindConstant(UTF8TEXTVIEW("Settings"));
340 Объявляет — FTextureBuildSettings BuildSettings;
341 Если (GetResolvedBuildSettings(Settings, &BuildSettings, nullptr))
343   Объявляет — FImageInfo SourceImageInfo;
344   Объявляет — int32 SourceMipCount = 0;
345   Если (GetImageInfoFromCb(Settings["Source"], &SourceImageInfo, &SourceMipCount))
347     Объявляет — const int64 RequiredMemoryEstimate = UE::TextureBuildUtilities::GetPhysicalTextureBuildMemoryEstimate(&BuildSettings, SourceImageInfo, SourceMipCount);
348     Вызывает Context.SetRequiredMemory(RequiredMemoryEstimate)
```

<a id="sym-968501"></a>

## ReadChildBuildInputs

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 369 · function

```
bool ReadChildBuildInputs(FChildBuildData & OutChildBuildInputs,UE::DerivedData::FBuildContext & Context)
```

AST · строки 369–447

```
372 Объявляет — FSharedBuffer RawTextureDescription = Context.FindInput(UTF8TEXTVIEW("EncodedTextureDescription"));
373 Если (!RawTextureDescription)
375   Вызывает Context.AddError(TEXTVIEW("Missing EncodedTextureDescription"))
376   Возвращает false
378 Вызывает UE::TextureBuildUtilities::EncodedTextureDescription::FromCompactBinary(OutChildBuildInputs.TextureDescription, FCbObject(RawTextureDescription))
382 Объявляет — FSharedBuffer RawTextureExtendedData = Context.FindInput(UTF8TEXTVIEW("EncodedTextureExtendedData"));
383 Если (!RawTextureExtendedData)
385   Вызывает Context.AddError(TEXTVIEW("Missing EncodedTextureExtendedData"))
386   Возвращает false
388 Вызывает UE::TextureBuildUtilities::EncodedTextureExtendedData::FromCompactBinary(OutChildBuildInputs.TextureExtendedData, FCbObject(RawTextureExtendedData))
392 Объявляет — FCbObject EngineParametersCb = Context.FindConstant(UTF8TEXTVIEW("EngineParameters"));
393 Вызывает UE::TextureBuildUtilities::TextureEngineParameters::FromCompactBinary(OutChildBuildInputs.EngineParameters, EngineParametersCb)
396 Записывает в OutChildBuildInputs.NumStreamingMips значение OutChildBuildInputs.TextureDescription.GetNumStreamingMips(&OutChildBuildInputs.TextureExtendedData, OutChildBuildInputs.EngineParameters)
397 Записывает в OutChildBuildInputs.NumEncodedMips значение OutChildBuildInputs.TextureDescription.GetNumEncodedMips(&OutChildBuildInputs.TextureExtendedData)
400 Вызывает check(OutChildBuildInputs.TextureExtendedData.MipSizesInBytes.Num() == OutChildBuildInputs.TextureDescription.NumMips)
403 Объявляет — FSharedBuffer InputTextureMipTailData;
404 Если (OutChildBuildInputs.TextureDescription.NumMips > OutChildBuildInputs.NumStreamingMips)
406   Записывает в InputTextureMipTailData значение Context.FindInput(UTF8TEXTVIEW("MipTail"))
407   Если (!InputTextureMipTailData)
409     Вызывает Context.AddError(TEXTVIEW("Couldn't find expected packed non-streaming mips in build"))
410     Возвращает false
414 Объявляет — uint64 CurrentMipTailOffset = 0;
415 Цикл — for (int32 MipIndex = 0; MipIndex < OutChildBuildInputs.NumEncodedMips; MipIndex++)
417   Объявляет — FSharedBuffer MipData;
418   Если (MipIndex >= OutChildBuildInputs.NumStreamingMips)
421     Объявляет — uint64 SourceMipSize = OutChildBuildInputs.TextureExtendedData.MipSizesInBytes[MipIndex];
422     Записывает в MipData значение FSharedBuffer::MakeView(InputTextureMipTailData.GetView().Mid(CurrentMipTailOffset, SourceMipSize), InputTextureMipTailData)
423     Обновляет CurrentMipTailOffset операцией += с SourceMipSize
425   Иначе
427     Объявляет — TUtf8StringBuilder<10> StreamingMipName;
428     Операция — StreamingMipName << "Mip" << MipIndex
429     Записывает в MipData значение Context.FindInput(StreamingMipName)
432   Если (MipData.GetSize() != OutChildBuildInputs.TextureExtendedData.MipSizesInBytes[MipIndex])
434     Объявляет — TStringBuilder<256> Error;
435     Вызывает Error.Appendf(TEXT("Unexpected mip size when unpacking parent build: got %d, expected %d"), MipData.GetSize(), OutChildBuildInputs.TextureExtendedData.MipSizesInBytes[MipIndex])
436     Вызывает Context.AddError(Error)
437     Возвращает false
439   Вызывает OutChildBuildInputs.MipBuffers.Add(MipData)
443 Записывает в OutChildBuildInputs.CPUCopyImageInfo значение FCompositeBuffer(Context.FindInput(UTF8TEXTVIEW("CPUCopyImageInfo")))
444 Записывает в OutChildBuildInputs.CPUCopyRawData значение Context.FindInput(UTF8TEXTVIEW("CPUCopyRawData"))
446 Возвращает true
```

<a id="sym-968502"></a>

## WriteChildBuildOutputs

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 449 · function

```
void WriteChildBuildOutputs(UE::DerivedData::FBuildContext & Context,FChildBuildData && BuildOutputs)
```

AST · строки 449–495

```
451 Цикл — for (int32 MipIndex = 0; MipIndex < BuildOutputs.NumStreamingMips; MipIndex++)
453   Объявляет — TUtf8StringBuilder<10> StreamingMipName;
454   Операция — StreamingMipName << "Mip" << MipIndex
455   Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(StreamingMipName), MoveTemp(BuildOutputs.MipBuffers[MipIndex]))
463 Если (BuildOutputs.TextureExtendedData.NumMipsInTail)
465   Объявляет — int32 UnadjustedNumStreamingMips = BuildOutputs.TextureDescription.GetNumStreamingMips(nullptr, BuildOutputs.EngineParameters);
466   Если (UnadjustedNumStreamingMips != BuildOutputs.NumStreamingMips)
468     Объявляет — FSharedBuffer EmptyBuffer = FUniqueBuffer::Alloc(0).MoveToShared();
469     Цикл — for (int32 EmptyStreamingMipIndex = BuildOutputs.NumStreamingMips; EmptyStreamingMipIndex < UnadjustedNumStreamingMips; EmptyStreamingMipIndex++)
471       Объявляет — TUtf8StringBuilder<10> StreamingMipName;
472       Операция — StreamingMipName << "Mip" << EmptyStreamingMipIndex
473       Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(StreamingMipName), EmptyBuffer)
478 Если (BuildOutputs.NumStreamingMips != BuildOutputs.NumEncodedMips)
481   Объявляет — TArray<FSharedBuffer> NonStreamingMips;
482   Вызывает NonStreamingMips.Reserve(BuildOutputs.NumEncodedMips - BuildOutputs.NumStreamingMips)
483   Цикл — for (int32 MipIndex = BuildOutputs.NumStreamingMips; MipIndex < BuildOutputs.NumEncodedMips; MipIndex++)
485     Вызывает NonStreamingMips.Add(BuildOutputs.MipBuffers[MipIndex])
487   Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(UTF8TEXTVIEW("MipTail")), FCompositeBuffer(MoveTemp(NonStreamingMips)))
490 Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(UTF8TEXTVIEW("EncodedTextureDescription")), UE::TextureBuildUtilities::EncodedTextureDescription::ToCompactBinary(BuildOutputs.TextureDescription))
491 Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(UTF8TEXTVIEW("EncodedTextureExtendedData")), UE::TextureBuildUtilities::EncodedTextureExtendedData::ToCompactBinary(BuildOutputs.TextureExtendedData))
493 Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(UTF8TEXTVIEW("CPUCopyImageInfo")), BuildOutputs.CPUCopyImageInfo)
494 Вызывает Context.AddValue(UE::DerivedData::FValueId::FromName(UTF8TEXTVIEW("CPUCopyRawData")), BuildOutputs.CPUCopyRawData)
```

<a id="sym-968503"></a>

## FTextureBuildFunction::Build

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 498 · function

```
void FTextureBuildFunction::Build(UE::DerivedData::FBuildContext & Context) const
```

AST · строки 498–797

```
500 Объявляет — const FCbObject Settings = Context.FindConstant(UTF8TEXTVIEW("Settings"));
501 Если (!Settings)
503   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "Settings are not available.")
504   Завершает вызов без значения
507 Объявляет — const ITextureFormat* TextureFormat = nullptr;
508 Объявляет — FTextureBuildSettings BuildSettings;
509 Если (!GetResolvedBuildSettings(Settings, &BuildSettings, &TextureFormat))
511   Завершает вызов без значения
514 Объявляет — TArray<FImage> SourceMips;
515 Если (!TryReadTextureSourceFromCompactBinary(Settings["Source"], Context, BuildSettings.bVolume, SourceMips))
517   Завершает вызов без значения
520 Объявляет — FSharedImageRef CPUCopy;
521 Если (BuildSettings.bCPUAccessible)
523   Записывает в CPUCopy значение new FSharedImage()
524   Вызывает SourceMips[0].CopyTo(*CPUCopy)
527   Вызывает SourceMips.Empty()
528   Объявляет — FImage& Placeholder = SourceMips.AddDefaulted_GetRef();
529   Вызывает UE::TextureBuildUtilities::GetPlaceholderTextureImage(&Placeholder)
532 Объявляет — TArray<FImage> AssociatedNormalSourceMips;
533 Если (FCbFieldView CompositeSource = Settings["CompositeSource"]; CompositeSource && !TryReadTextureSourceFromCompactBinary(CompositeSource, Context, BuildSettings.bVolume, AssociatedNormalSourceMips))
536   Завершает вызов без значения
540 Объявляет — const int32 SourceMipsNum = SourceMips.Num();
541 Объявляет — const int32 SourceMipsNumSlices = SourceMips[0].NumSlices;
542 Объявляет — const int32 SourceMip0SizeX = SourceMips[0].SizeX;
543 Объявляет — const int32 SourceMip0SizeY = SourceMips[0].SizeY;
544 Объявляет — bool bHasCompositeSource = AssociatedNormalSourceMips.Num() > 0;
549 Вызывает UE_LOGF(LogTextureBuildFunction, Display, "Compressing [%ls] from %dx%d (%d slices, %d mips) to %ls...%ls%ls%ls%ls%ls RequiredMemory=%.3f MB", *Context.GetName(), SourceMip0SizeX, SourceMip0SizeY, SourceMipsNumSlices, SourceMipsNum, *BuildSettings.TextureFormatName.ToString(), bHasCompositeSource ? TEXT(" Composite") : TEXT(""), BuildSettings.bVolume ? TEXT(" Volume") : TEXT(""), BuildSettings.bCubemap ? TEXT(" Cube") : TEXT(""), BuildSettings.bLongLatSource ? TEXT(" LongLat") : TEXT(""), BuildSettings.bTextureArray ? TEXT(" Array") : TEXT(""), Context.GetRequiredMemory()/(1024.0*1024) )
561 Объявляет — ITextureCompressorModule& TextureCompressorModule = FModuleManager::GetModuleChecked<ITextureCompressorModule>(TEXTURE_COMPRESSOR_MODULENAME);
563 Объявляет — bool DoMemoryCheck = false;
565 Ветка препроцессора — #if !(WITH_EDITOR) // is standalone TBW
567   Если ( FParse::Param(FCommandLine::Get(), TEXT("tbfmemcheck")) )
569     Записывает в DoMemoryCheck значение true
570     Если ( ! FParse::Param(FCommandLine::Get(), TEXT("ansimalloc")) )
572       Вызывает UE_LOGF(LogTextureBuildFunction, Display, "NOTE: Memory use report may be inaccurate; use -ansimalloc.")
577 Если ( DoMemoryCheck )
582   Объявляет — TArray<FImage> FakeSourceMips;
583   Вызывает FakeSourceMips.SetNum(1)
584   Вызывает FImageCore::ResizeImageAllocDest(SourceMips[0],FakeSourceMips[0],4,4)
586   Объявляет — TArray<FImage> FakeAssociatedNormalSourceMips;
587   Если ( bHasCompositeSource )
589     Записывает в FakeAssociatedNormalSourceMips значение FakeSourceMips
592   Объявляет — TArray<FCompressedImage2D> FakeCompressedMips;
593   Объявляет — uint32 FakeNumMipsInTail;
594   Объявляет — uint32 FakeExtData;
595   Объявляет — UE::TextureBuildUtilities::FTextureBuildMetadata FakeBuildMetadata;
597   Вызывает TextureCompressorModule.BuildTexture( FakeSourceMips, FakeAssociatedNormalSourceMips, BuildSettings, Context.GetName(), FakeCompressedMips, FakeNumMipsInTail, FakeExtData, &FakeBuildMetadata )
609 Объявляет — FPlatformMemoryStats MemStatsBefore = FPlatformMemory::GetStats();
613 Объявляет — TArray<FCompressedImage2D> CompressedMips;
614 Объявляет — uint32 NumMipsInTail;
615 Объявляет — uint32 ExtData;
616 Объявляет — UE::TextureBuildUtilities::FTextureBuildMetadata BuildMetadata;
617 Объявляет — bool bBuildSucceeded = TextureCompressorModule.BuildTexture( SourceMips, AssociatedNormalSourceMips, BuildSettings, Context.GetName(), CompressedMips, NumMipsInTail, ExtData, &BuildMetadata );
627 Если (!bBuildSucceeded)
629   Завершает вызов без значения
631 Вызывает check(CompressedMips.Num() > 0)
633 Вызывает SourceMips.Reset()
635 Объявляет — uint64 BuildMemAllocated = 0;
637 Если ( DoMemoryCheck )
642   Объявляет — FPlatformMemoryStats MemStatsAfter = FPlatformMemory::GetStats();
644   Если ( MemStatsAfter.PeakUsedVirtual == MemStatsBefore.PeakUsedVirtual )
649     Записывает в BuildMemAllocated значение 0
651   Иначе
654     Записывает в BuildMemAllocated значение MemStatsAfter.PeakUsedVirtual - MemStatsBefore.UsedVirtual
660 Объявляет — int32 CompressedMipCount = CompressedMips.Num();
662 Объявляет — int64 CompressedDataSizeTotal = 0;
663 Перебор — for( const FCompressedImage2D & CompressedMip : CompressedMips )
665   Обновляет CompressedDataSizeTotal операцией += с CompressedMip.RawData.Num()
668 Объявляет — const FCompressedImage2D & CompressedImage = CompressedMips[0];
671 Вызывает UE_LOGF(LogTextureBuildFunction, Display, "Built texture: %d Mips PF=%d=%ls : %dx%dx%d : CompressedDataSize=%lld , MemAllocated = %.3f MB", //[%.*s] DebugTexturePathName.Len(),DebugTexturePathName.GetData(), CompressedMipCount, (int)CompressedImage.PixelFormat, GetPixelFormatString((EPixelFormat)CompressedImage.PixelFormat), CompressedImage.SizeX, CompressedImage.SizeY, CompressedImage.NumSlicesWithDepth, CompressedDataSizeTotal, BuildMemAllocated/(1024.0*1024))
681 Объявляет — FString CSVFilename;
682 Если ( FParse::Value(FCommandLine::Get(), TEXT("tbfcsv="),CSVFilename) || FParse::Param(FCommandLine::Get(), TEXT("tbfcsv")) )
685   Если ( CSVFilename.IsEmpty() || CSVFilename[0] == TEXT('-') )
687     Записывает в CSVFilename значение TEXT("tbf.csv")
690   Объявляет — TUniquePtr<FArchive> OutputArchive(IFileManager::Get().CreateFileWriter(*CSVFilename, FILEWRITE_Append));
691   Если (!OutputArchive.IsValid())
693     Вызывает UE_LOGF(LogTextureBuildFunction, Display, "Failed to save CSV file %ls", *CSVFilename)
695   Иначе
697     Вызывает OutputArchive->Logf( TEXT("%s,%d,%d,%d,%d,%lld,%s,%s,%s%s%s%s%s,%d,%d,%d,%lld,%.3f,%.3f"), *Context.GetName(), // @todo : we want texture name and the build.action file name both SourceMip0SizeX, SourceMip0SizeY, SourceMipsNumSlices, SourceMipsNum, (int64)SourceMip0SizeX*SourceMip0SizeY*SourceMipsNumSlices, *BuildSettings.TextureFormatName.ToString(), GetPixelFormatString((EPixelFormat)CompressedImage.PixelFormat), bHasCompositeSource ? TEXT(" Composite") : TEXT(""), BuildSettings.bVolume ? TEXT(" Volume") : TEXT(""), BuildSettings.bCubemap ? TEXT(" Cube") : TEXT(""), BuildSettings.bLongLatSource ? TEXT(" LongLat") : TEXT(""), BuildSettings.bTextureArray ? TEXT(" Array") : TEXT(""), CompressedImage.SizeX, CompressedImage.SizeY, CompressedImage.NumSlicesWithDepth, CompressedDataSizeTotal, Context.GetRequiredMemory()/(1024.0*1024), BuildMemAllocated/(1024.0*1024) )
716     Вызывает OutputArchive->Flush()
721 Если ( DoMemoryCheck )
725   Объявляет — uint64 RequiredMemPadded = Context.GetRequiredMemory() + 1024*1024;
727   Если ( BuildMemAllocated > RequiredMemPadded )
729     Вызывает UE_LOGF(LogTextureBuildFunction, Warning, "BuildMemAllocated (%lld) > RequiredMemPadded (%lld)", BuildMemAllocated,RequiredMemPadded)
737 Объявляет — FChildBuildData OutputData;
739 Объявляет — FTextureEngineParameters EngineParameters;
740 Если (UE::TextureBuildUtilities::TextureEngineParameters::FromCompactBinary(EngineParameters, Context.FindConstant(UTF8TEXTVIEW("EngineParameters"))) == false)
742   Вызывает UE_LOGF(LogTextureBuildFunction, Error, "Engine parameters are not available.")
743   Завершает вызов без значения
745 Записывает в OutputData.EngineParameters значение EngineParameters
749 Объявляет — FEncodedTextureDescription TextureDescription;
750 Объявляет — int32 CalculatedMip0SizeX = 0, CalculatedMip0SizeY = 0, CalculatedMip0NumSlices = 0;
751 Объявляет — int32 CalculatedMipCount = TextureCompressorModule.GetMipCountForBuildSettings(SourceMip0SizeX, SourceMip0SizeY, SourceMipsNumSlices, SourceMipsNum, BuildSettings, CalculatedMip0SizeX, CalculatedMip0SizeY, CalculatedMip0NumSlices);
752 Вызывает BuildSettings.GetEncodedTextureDescriptionWithPixelFormat(&TextureDescription, (EPixelFormat)CompressedMips[0].PixelFormat, CalculatedMip0SizeX, CalculatedMip0SizeY, CalculatedMip0NumSlices, CalculatedMipCount)
753 Записывает в OutputData.TextureDescription значение MoveTemp(TextureDescription)
764 Объявляет — FEncodedTextureExtendedData ExtendedData;
765 Записывает в ExtendedData.NumMipsInTail значение NumMipsInTail
766 Записывает в ExtendedData.ExtData значение ExtData
768 Записывает в OutputData.NumEncodedMips значение OutputData.TextureDescription.GetNumEncodedMips(&ExtendedData)
769 Вызывает ExtendedData.MipSizesInBytes.AddUninitialized(OutputData.NumEncodedMips)
770 Цикл — for (int32 MipIndex = 0; MipIndex < OutputData.NumEncodedMips; MipIndex++)
772   Записывает в ExtendedData.MipSizesInBytes[MipIndex] значение CompressedMips[MipIndex].RawData.Num()
774   Вызывает OutputData.MipBuffers.Add(MakeSharedBufferFromArray(MoveTemp(CompressedMips[MipIndex].RawData)))
777 Записывает в OutputData.TextureExtendedData значение MoveTemp(ExtendedData)
781 Записывает в OutputData.NumStreamingMips значение OutputData.TextureDescription.GetNumStreamingMips(&OutputData.TextureExtendedData, OutputData.EngineParameters)
784 Если (CPUCopy.IsValid())
786   Объявляет — FCbObject ImageInfoMetadata;
787   Вызывает CPUCopy->ImageInfoToCompactBinary(ImageInfoMetadata)
788   Записывает в OutputData.CPUCopyImageInfo значение ImageInfoMetadata.GetBuffer()
790   Записывает в OutputData.CPUCopyRawData значение MakeSharedBufferFromArray(MoveTemp(CPUCopy->RawData))
795 Вызывает WriteChildBuildOutputs(Context, MoveTemp(OutputData))
```

<a id="sym-968504"></a>

## GenericTextureTilingBuildFunction

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 799 · function

```
void GenericTextureTilingBuildFunction(UE::DerivedData::FBuildContext & Context,const ITextureTiler * Tiler,const UE::FUtf8SharedString & BuildFunctionName)
```

AST · строки 799–853

```
801 Объявляет — FChildBuildData ChildBuildData;
802 Если (!ReadChildBuildInputs(ChildBuildData, Context))
804   Объявляет — TStringBuilder<256> Error;
805   Вызывает Error.Appendf(TEXT("Failed to read child build inputs for tiling texture %s, build function %s."), *Context.GetName(), StringCast<TCHAR>(*BuildFunctionName).Get())
806   Вызывает Context.AddError(Error.ToView())
807   Завершает вызов без значения
811 Объявляет — FCbObject LODBiasCb = Context.FindConstant(UTF8TEXTVIEW("LODBias"));
812 Записывает в ChildBuildData.TextureExtendedData значение Tiler->GetExtendedDataForTexture(ChildBuildData.TextureDescription, LODBiasCb["LODBias"].AsInt8())
813 Записывает в ChildBuildData.NumEncodedMips значение ChildBuildData.TextureDescription.GetNumEncodedMips(&ChildBuildData.TextureExtendedData)
814 Записывает в ChildBuildData.NumStreamingMips значение ChildBuildData.TextureDescription.GetNumStreamingMips(&ChildBuildData.TextureExtendedData, ChildBuildData.EngineParameters)
816 Вызывает UE_LOGF(LogTextureBuildFunction, Display, "Tiling %ls with %ls -> %d source mip(s) with a tail of %d...", *Context.GetName(), StringCast<TCHAR>(*BuildFunctionName).Get(), ChildBuildData.TextureDescription.NumMips, ChildBuildData.TextureExtendedData.NumMipsInTail)
825 Объявляет — int32 FirstMipTailIndex;
826 Объявляет — int32 MipTailCount;
827 Вызывает ChildBuildData.TextureDescription.GetEncodedMipIterators(&ChildBuildData.TextureExtendedData, FirstMipTailIndex, MipTailCount)
830 Объявляет — TArray<FMemoryView, TInlineAllocator<FEncodedTextureExtendedData::MAX_TEXTURE_MIP_COUNT>> MipViews;
831 Перебор — for (FSharedBuffer& MipBuffer : ChildBuildData.MipBuffers)
833   Вызывает MipViews.Add(MipBuffer.GetView())
837 Цикл — for (int32 MipIndex = 0; MipIndex < FirstMipTailIndex + 1; MipIndex++)
839   Объявляет — int32 MipsRepresentedThisIndex = MipIndex == FirstMipTailIndex ? MipTailCount : 1;
841   Объявляет — TArrayView<FMemoryView> MipsThisIndex = MakeArrayView(MipViews.GetData() + MipIndex, MipsRepresentedThisIndex);
843   Объявляет — FSharedBuffer MipData = Tiler->ProcessMipLevel(ChildBuildData.TextureDescription, ChildBuildData.TextureExtendedData, MipsThisIndex, MipIndex);
847   Вызывает check(ChildBuildData.TextureExtendedData.MipSizesInBytes[MipIndex] == MipData.GetSize())
849   Записывает в ChildBuildData.MipBuffers[MipIndex] значение MoveTemp(MipData)
852 Вызывает WriteChildBuildOutputs(Context, MoveTemp(ChildBuildData))
```

<a id="sym-968505"></a>

## GenericTextureDecodeBuildFunction

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 855 · function

```
void GenericTextureDecodeBuildFunction(UE::DerivedData::FBuildContext & Context,const UE::FUtf8SharedString & BuildFunctionName)
```

AST · строки 855–946

```
857 Объявляет — FChildBuildData ChildBuildInputs;
858 Если (!ReadChildBuildInputs(ChildBuildInputs, Context))
860   Объявляет — TStringBuilder<256> Error;
861   Вызывает Error.Appendf(TEXT("Failed to read child build inputs for decoding texture %s, build function %s."), *Context.GetName(), StringCast<TCHAR>(*BuildFunctionName).Get())
862   Вызывает Context.AddError(Error.ToView())
863   Завершает вызов без значения
867 Объявляет — FName BaseTextureFormatName = NAME_None;
868 Объявляет — bool bSRGB = false;
869 Объявляет — const ITextureFormat* BaseTextureFormat = nullptr;
871 Объявляет — FCbObject TextureInfoCb = Context.FindConstant(UTF8TEXTVIEW("TextureInfo"));
872 Вызывает ReadCbField(TextureInfoCb["BaseFormatName"], BaseTextureFormatName)
873 Объявляет — uint16 RequiredVersion = TextureInfoCb["BaseFormatVersion"].AsUInt16();
874 Записывает в bSRGB значение TextureInfoCb["bSRGB"].AsBool()
876 Если (ITextureFormatManagerModule* TFM = GetTextureFormatManager())
878   Записывает в BaseTextureFormat значение TFM->FindTextureFormat(BaseTextureFormatName)
881 Если (!BaseTextureFormat)
883   Объявляет — TStringBuilder<256> Error;
884   Операция — Error << TEXT("Missing texture format: ") << BaseTextureFormatName
885   Вызывает Context.AddError(Error.ToView())
886   Завершает вызов без значения
889 Объявляет — uint16 OurVersion = BaseTextureFormat->GetVersion(BaseTextureFormatName);
890 Если (OurVersion != RequiredVersion)
892   Объявляет — TStringBuilder<256> Error;
893   Вызывает Error.Appendf(TEXT("%s has version %hu when version %hu is required."), *BaseTextureFormatName.ToString(), OurVersion, RequiredVersion)
894   Вызывает Context.AddError(Error.ToView())
895   Завершает вызов без значения
899 Вызывает UE_LOGF(LogTextureBuildFunction, Display, "Decoding %ls with %ls...", *Context.GetName(), StringCast<TCHAR>(*BuildFunctionName).Get())
902 Если (!BaseTextureFormat->CanDecodeFormat(ChildBuildInputs.TextureDescription.PixelFormat))
904   Объявляет — TStringBuilder<256> Error;
905   Вызывает Error.Appendf(TEXT("Texture format %s can't decode image format %s"), *BaseTextureFormatName.ToString(), GetPixelFormatString(ChildBuildInputs.TextureDescription.PixelFormat))
906   Вызывает Context.AddError(Error)
907   Завершает вызов без значения
910 Объявляет — EPixelFormat DecodedPixelFormat = PF_Unknown;
911 Цикл — for (int32 MipIndex = 0; MipIndex < ChildBuildInputs.NumEncodedMips; MipIndex++)
913   Объявляет — int32 NumSlicesWithDepth = ChildBuildInputs.TextureDescription.GetNumSlices_WithDepth(MipIndex);
914   Объявляет — int32 SizeX = ChildBuildInputs.TextureDescription.GetMipWidth(MipIndex);
915   Объявляет — int32 SizeY = ChildBuildInputs.TextureDescription.GetMipHeight(MipIndex);
917   Объявляет — FImage DecodedImage;
918   Если (!BaseTextureFormat->DecodeImage(SizeX, SizeY, NumSlicesWithDepth, ChildBuildInputs.TextureDescription.PixelFormat, bSRGB, BaseTextureFormatName, ChildBuildInputs.MipBuffers[MipIndex], DecodedImage, Context.GetName()))
921     Объявляет — TStringBuilder<256> Error;
922     Вызывает Error.Appendf(TEXT("Texture format %s failed to decode image format %s, mip %d"), *BaseTextureFormatName.ToString(), GetPixelFormatString(ChildBuildInputs.TextureDescription.PixelFormat), MipIndex)
923     Вызывает Context.AddError(Error)
924     Завершает вызов без значения
927   Объявляет — ERawImageFormat::Type NeededConversion;
928   Записывает в DecodedPixelFormat значение FImageCoreUtils::GetPixelFormatForRawImageFormat(DecodedImage.Format, &NeededConversion)
929   Если (NeededConversion != DecodedImage.Format)
931     Объявляет — FImage ConvertedImage;
932     Вызывает DecodedImage.CopyTo(ConvertedImage, NeededConversion, DecodedImage.GammaSpace)
933     Записывает в ChildBuildInputs.MipBuffers[MipIndex] значение MakeSharedBufferFromArray(MoveTemp(ConvertedImage.RawData))
935   Иначе
937     Записывает в ChildBuildInputs.MipBuffers[MipIndex] значение MakeSharedBufferFromArray(MoveTemp(DecodedImage.RawData))
940   Записывает в ChildBuildInputs.TextureExtendedData.MipSizesInBytes[MipIndex] значение ChildBuildInputs.MipBuffers[MipIndex].GetSize()
943 Записывает в ChildBuildInputs.TextureDescription.PixelFormat значение DecodedPixelFormat
945 Вызывает WriteChildBuildOutputs(Context, MoveTemp(ChildBuildInputs))
```

<a id="sym-968506"></a>

## GenericTextureDetileBuildFunction

Source/Developer/TextureBuild/Private/TextureBuildFunction.cpp, строка 948 · function

```
void GenericTextureDetileBuildFunction(UE::DerivedData::FBuildContext & Context,const ITextureTiler * Tiler,const UE::FUtf8SharedString & BuildFunctionName)
```

AST · строки 948–977

```
950 Объявляет — FChildBuildData ChildBuildInputs;
951 Если (!ReadChildBuildInputs(ChildBuildInputs, Context))
953   Объявляет — TStringBuilder<256> Error;
954   Вызывает Error.Appendf(TEXT("Failed to read child build inputs for detiling texture %s, build function %s."), *Context.GetName(), StringCast<TCHAR>(*BuildFunctionName).Get())
955   Вызывает Context.AddError(Error.ToView())
956   Завершает вызов без значения
959 Вызывает UE_LOGF(LogTextureBuildFunction, Display, "De-Tiling %ls with %ls -> %d source mip(s) with a tail of %d...", *Context.GetName(), StringCast<TCHAR>(*BuildFunctionName).Get(), ChildBuildInputs.TextureDescription.NumMips, ChildBuildInputs.TextureExtendedData.NumMipsInTail)
962 Объявляет — FEncodedTextureDescription::FUniqueBufferMipChain LinearMips;
963 Вызывает Tiler->DetileMipChain(LinearMips, ChildBuildInputs.MipBuffers, ChildBuildInputs.TextureDescription, ChildBuildInputs.TextureExtendedData, *Context.GetName())
965 Вызывает ChildBuildInputs.MipBuffers.Reset(LinearMips.Num())
966 Перебор — for (FUniqueBuffer& Buffer : LinearMips)
968   Вызывает ChildBuildInputs.MipBuffers.Add(Buffer.MoveToShared())
972 Записывает в ChildBuildInputs.TextureExtendedData значение FEncodedTextureExtendedData()
973 Записывает в ChildBuildInputs.NumEncodedMips значение ChildBuildInputs.TextureDescription.GetNumEncodedMips(nullptr)
974 Записывает в ChildBuildInputs.NumStreamingMips значение ChildBuildInputs.TextureDescription.GetNumStreamingMips(nullptr, ChildBuildInputs.EngineParameters)
976 Вызывает WriteChildBuildOutputs(Context, MoveTemp(ChildBuildInputs))
```

<a id="sym-968507"></a>

## FTextureBuildFunction::GetVersion

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 19 · prototype

```
FGuid FTextureBuildFunction::GetVersion() const
```

[Разбор связанной реализации](symbols-0969.md#sym-968499)

<a id="sym-968508"></a>

## FTextureBuildFunction::Configure

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 20 · prototype

```
void FTextureBuildFunction::Configure(UE::DerivedData::FBuildConfigContext & Context) const
```

[Разбор связанной реализации](symbols-0969.md#sym-968500)

<a id="sym-968509"></a>

## FTextureBuildFunction::Build

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 21 · prototype

```
void FTextureBuildFunction::Build(UE::DerivedData::FBuildContext & Context) const
```

[Разбор связанной реализации](symbols-0969.md#sym-968503)

<a id="sym-968510"></a>

## FTextureBuildFunction::GetVersion

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 24 · prototype

```
void FTextureBuildFunction::GetVersion(UE::DerivedData::FBuildVersionBuilder & Builder,ITextureFormat * & OutTextureFormatVersioning) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968511"></a>

## GenericTextureTilingBuildFunction

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 31 · prototype

```
void GenericTextureTilingBuildFunction(UE::DerivedData::FBuildContext & Context,const ITextureTiler * Tiler,const UE::FUtf8SharedString & BuildFunctionName)
```

[Разбор связанной реализации](symbols-0969.md#sym-968504)

Комментарий исходника

```
This function does the meat of breaking out the inputs from the build context and handing them
to the tiler, then packing them back up for the build process.
```

<a id="sym-968512"></a>

## FGenericTextureTilingBuildFunction::Build

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 43 · function

```
void FGenericTextureTilingBuildFunction::Build(UE::DerivedData::FBuildContext & Context) const
```

AST · строки 43–47

```
45 Объявляет — ITextureTilerObject Tiler;
46 Вызывает GenericTextureTilingBuildFunction(Context, &Tiler, GetName())
```

<a id="sym-968513"></a>

## FGenericTextureTilingBuildFunction::Configure

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 48 · function

```
void FGenericTextureTilingBuildFunction::Configure(UE::DerivedData::FBuildConfigContext & Context) const
```

AST · строки 48–51

```
50 Вызывает Context.SetCacheBucket(UE::DerivedData::FCacheBucket(UTF8TEXTVIEW("TiledTextures")))
```

<a id="sym-968514"></a>

## FGenericTextureTilingBuildFunction::GetVersion

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 52 · function

```
FGuid FGenericTextureTilingBuildFunction::GetVersion() const
```

Возвращает результат ITextureTilerObject::GetBuildFunctionVersionGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ITextureTilerObject::GetBuildFunctionVersionGuid()
```

<a id="sym-968515"></a>

## FGenericTextureTilingBuildFunction::GetName

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 53 · function

```
const UE::FUtf8SharedString & FGenericTextureTilingBuildFunction::GetName() const
```

Границы Ctags · строки 53–57

```
55 Объявляет — static UE::FUtf8SharedString Name(ITextureTilerObject::GetBuildFunctionNameStatic());
56 Возвращает Name
```

<a id="sym-968516"></a>

## GenericTextureDetileBuildFunction

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 60 · prototype

```
void GenericTextureDetileBuildFunction(UE::DerivedData::FBuildContext & Context,const ITextureTiler * Tiler,const UE::FUtf8SharedString & BuildFunctionName)
```

[Разбор связанной реализации](symbols-0969.md#sym-968506)

<a id="sym-968517"></a>

## FGenericTextureDetileBuildFunction::Build

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 65 · function

```
void FGenericTextureDetileBuildFunction::Build(UE::DerivedData::FBuildContext & Context) const
```

AST · строки 65–69

```
67 Объявляет — ITextureTilerObject Tiler;
68 Вызывает GenericTextureDetileBuildFunction(Context, &Tiler, GetName())
```

<a id="sym-968518"></a>

## FGenericTextureDetileBuildFunction::Configure

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 70 · function

```
void FGenericTextureDetileBuildFunction::Configure(UE::DerivedData::FBuildConfigContext & Context) const
```

AST · строки 70–73

```
72 Вызывает Context.SetCacheBucket(UE::DerivedData::FCacheBucket(UTF8TEXTVIEW("DetiledTextures")))
```

<a id="sym-968519"></a>

## FGenericTextureDetileBuildFunction::GetVersion

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 74 · function

```
FGuid FGenericTextureDetileBuildFunction::GetVersion() const
```

Возвращает результат ITextureTilerObject::GetBuildFunctionVersionGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает ITextureTilerObject::GetBuildFunctionVersionGuid()
```

<a id="sym-968520"></a>

## FGenericTextureDetileBuildFunction::GetName

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 75 · function

```
const UE::FUtf8SharedString & FGenericTextureDetileBuildFunction::GetName() const
```

Границы Ctags · строки 75–79

```
77 Объявляет — static UE::FUtf8SharedString Name(ITextureTilerObject::GetDetileBuildFunctionNameStatic());
78 Возвращает Name
```

<a id="sym-968521"></a>

## GenericTextureDecodeBuildFunction

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 82 · prototype

```
void GenericTextureDecodeBuildFunction(UE::DerivedData::FBuildContext & Context,const UE::FUtf8SharedString & BuildFunctionName)
```

[Разбор связанной реализации](symbols-0969.md#sym-968505)

<a id="sym-968522"></a>

## FGenericTextureDecodeBuildFunction::Build

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 87 · function

```
void FGenericTextureDecodeBuildFunction::Build(UE::DerivedData::FBuildContext & Context) const
```

AST · строки 87–90

```
89 Вызывает GenericTextureDecodeBuildFunction(Context, GetName())
```

<a id="sym-968523"></a>

## FGenericTextureDecodeBuildFunction::Configure

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 91 · function

```
void FGenericTextureDecodeBuildFunction::Configure(UE::DerivedData::FBuildConfigContext & Context) const
```

AST · строки 91–94

```
93 Вызывает Context.SetCacheBucket(UE::DerivedData::FCacheBucket(UTF8TEXTVIEW("DecodedTextures")))
```

<a id="sym-968524"></a>

## FGenericTextureDecodeBuildFunction::GetVersion

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 95 · function

```
FGuid FGenericTextureDecodeBuildFunction::GetVersion() const
```

Возвращает результат ITextureFormatObject::GetDecodeBuildFunctionVersionGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ITextureFormatObject::GetDecodeBuildFunctionVersionGuid()
```

<a id="sym-968525"></a>

## FGenericTextureDecodeBuildFunction::GetName

Source/Developer/TextureBuild/Public/TextureBuildFunction.h, строка 96 · function

```
const UE::FUtf8SharedString & FGenericTextureDecodeBuildFunction::GetName() const
```

Границы Ctags · строки 96–100

```
98 Объявляет — static UE::FUtf8SharedString Name(ITextureFormatObject::GetDecodeBuildFunctionNameStatic());
99 Возвращает Name
```

<a id="sym-968526"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureBuildUtilities,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968527"></a>

## UE::TextureBuildUtilities::TextureFormatIsHdr

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 21 · function

```
bool UE::TextureBuildUtilities::TextureFormatIsHdr(FName const & InName)
```

AST · строки 21–38

```
25 Объявляет — static FName NameRGBA16F(TEXT("RGBA16F"));
26 Объявляет — static FName NameRGBA32F(TEXT("RGBA32F"));
27 Объявляет — static FName NameR16F(TEXT("R16F"));
28 Объявляет — static FName NameR32F(TEXT("R32F"));
29 Объявляет — static FName NameBC6H(TEXT("BC6H"));
31 Если ( InName == NameRGBA16F )
31   Возвращает true
32 Если ( InName == NameRGBA32F )
32   Возвращает true
33 Если ( InName == NameR16F )
33   Возвращает true
34 Если ( InName == NameR32F )
34   Возвращает true
35 Если ( InName == NameBC6H )
35   Возвращает true
37 Возвращает false
```

<a id="sym-968528"></a>

## UE::TextureBuildUtilities::TextureFormatRemovePlatformPrefixFromName

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 40 · function

```
const FName UE::TextureBuildUtilities::TextureFormatRemovePlatformPrefixFromName(FName const & InName)
```

AST · строки 40–73

```
42 Объявляет — FString NameString = InName.ToString();
54 Объявляет — int32 UnderscoreIndexIgnored = INDEX_NONE;
55 Если ( ! NameString.FindChar(TCHAR('_'), UnderscoreIndexIgnored))
57   Возвращает InName
60 Перебор — for (FName PlatformName : FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType::AllPlatformInfos))
62   Объявляет — FString PlatformTextureFormatPrefix = PlatformName.ToString();
63   Обновляет PlatformTextureFormatPrefix операцией += с TEXT('_')
64   Если (NameString.StartsWith(PlatformTextureFormatPrefix, ESearchCase::IgnoreCase))
67     Объявляет — FString PlatformRemoved = NameString.RightChop(PlatformTextureFormatPrefix.Len());
68     Возвращает FName( PlatformRemoved )
72 Возвращает InName
```

<a id="sym-968529"></a>

## UE::TextureBuildUtilities::TextureFormatRemovePrefixFromName

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 75 · function

```
const FName UE::TextureBuildUtilities::TextureFormatRemovePrefixFromName(FName const & InNameWithPlatform,FName & OutPrefix)
```

AST · строки 75–112

```
78 Объявляет — FName NameWithoutPlatform = TextureFormatRemovePlatformPrefixFromName( InNameWithPlatform );
79 Объявляет — FString NameString = NameWithoutPlatform.ToString();
82 Объявляет — int32 UnderscoreIndex = INDEX_NONE;
83 Если ( ! NameString.FindChar(TCHAR('_'), UnderscoreIndex))
85   Возвращает NameWithoutPlatform
92 Объявляет — FString Prefix = NameString.Left(UnderscoreIndex + 1);
93 Если ( Prefix == "OODLE_" || Prefix == "TFO_" )
96   Записывает в OutPrefix значение FName( Prefix )
97   Возвращает FName( NameString.RightChop(UnderscoreIndex + 1) )
99 Иначе
99   Если ( Prefix == "ASTC_" || Prefix == "ETC2_" )
102     Возвращает NameWithoutPlatform
104   Иначе
108     Вызывает UE_LOGF(LogCore,Warning,"Texture Format Prefix not recognized: %ls [%ls]",*Prefix,*InNameWithPlatform.ToString())
110     Возвращает NameWithoutPlatform
```

<a id="sym-968530"></a>

## UE::TextureBuildUtilities::GetVirtualTextureBuildIntermediateFormat

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 115 · function

```
ERawImageFormat::Type UE::TextureBuildUtilities::GetVirtualTextureBuildIntermediateFormat(const FTextureBuildSettings & BuildSettings)
```

Границы Ctags · строки 115–138

```
118 Объявляет — const FName TextureFormatName = TextureFormatRemovePrefixFromName(BuildSettings.TextureFormatName);
124 Объявляет — const bool bIsHdr = BuildSettings.bHDRSource || TextureFormatIsHdr(TextureFormatName);
126 Если (bIsHdr)
128   Возвращает ERawImageFormat::RGBA16F
130 Иначе
130   Если ( TextureFormatName == "G16" )
132     Возвращает ERawImageFormat::G16
134   Иначе
136     Возвращает ERawImageFormat::BGRA8
```

<a id="sym-968531"></a>

## UE::TextureBuildUtilities::GetPixelFormatFromUtf8

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 144 · function

```
EPixelFormat UE::TextureBuildUtilities::GetPixelFormatFromUtf8(const FUtf8StringView & InPixelFormatStr)
```

AST с фрагментами · строки 144–150

```
146 Операция — #define TEXT_TO_PIXELFORMAT(f) TEXT_TO_ENUM(f, InPixelFormatStr);
147 Вызывает FOREACH_ENUM_EPIXELFORMAT_CORE(TEXT_TO_PIXELFORMAT)
148 Операция — #undef TEXT_TO_PIXELFORMAT
149 Возвращает PF_Unknown
```

<a id="sym-968532"></a>

## UE::TextureBuildUtilities::EncodedTextureExtendedData::ToCompactBinary

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 155 · function

```
FCbObject UE::TextureBuildUtilities::EncodedTextureExtendedData::ToCompactBinary(const FEncodedTextureExtendedData & InExtendedData)
```

AST · строки 155–169

```
157 Объявляет — FCbWriter Writer;
158 Вызывает Writer.BeginObject()
159 Вызывает Writer.AddInteger("NumMipsInTail", InExtendedData.NumMipsInTail)
160 Вызывает Writer.AddInteger("ExtData", InExtendedData.ExtData)
161 Вызывает Writer.BeginArray("MipSizes")
162 Перебор — for (uint64 MipSize : InExtendedData.MipSizesInBytes)
164   Вызывает Writer.AddInteger(MipSize)
166 Вызывает Writer.EndArray()
167 Вызывает Writer.EndObject()
168 Возвращает Writer.Save().AsObject()
```

<a id="sym-968533"></a>

## UE::TextureBuildUtilities::EncodedTextureExtendedData::FromCompactBinary

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 171 · function

```
bool UE::TextureBuildUtilities::EncodedTextureExtendedData::FromCompactBinary(FEncodedTextureExtendedData & OutExtendedData,FCbObject InCbObject)
```

AST · строки 171–182

```
173 Записывает в OutExtendedData.ExtData значение InCbObject["ExtData"].AsUInt32()
174 Записывает в OutExtendedData.NumMipsInTail значение InCbObject["NumMipsInTail"].AsInt32()
176 Объявляет — FCbArrayView MipArrayView = InCbObject["MipSizes"].AsArrayView();
177 Перебор — for (FCbFieldView MipFieldView : MipArrayView)
179   Вызывает OutExtendedData.MipSizesInBytes.Add(MipFieldView.AsUInt64())
181 Возвращает true
```

<a id="sym-968534"></a>

## UE::TextureBuildUtilities::EncodedTextureDescription::ToCompactBinary

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 187 · function

```
FCbObject UE::TextureBuildUtilities::EncodedTextureDescription::ToCompactBinary(const FEncodedTextureDescription & InDescription)
```

AST · строки 187–202

```
189 Объявляет — FCbWriter Writer;
190 Вызывает Writer.BeginObject()
191 Вызывает Writer.AddInteger("TopMipSizeX", InDescription.TopMipSizeX)
192 Вызывает Writer.AddInteger("TopMipSizeY", InDescription.TopMipSizeY)
193 Вызывает Writer.AddInteger("TopMipVolumeSizeZ", InDescription.TopMipVolumeSizeZ)
194 Вызывает Writer.AddInteger("ArraySlices", InDescription.ArraySlices)
195 Вызывает Writer.AddString("PixelFormat", GetPixelFormatString(InDescription.PixelFormat))
196 Вызывает Writer.AddInteger("NumMips", InDescription.NumMips)
197 Вызывает Writer.AddBool("bCubeMap", InDescription.bCubeMap)
198 Вызывает Writer.AddBool("bTextureArray", InDescription.bTextureArray)
199 Вызывает Writer.AddBool("bVolumeTexture", InDescription.bVolumeTexture)
200 Вызывает Writer.EndObject()
201 Возвращает Writer.Save().AsObject()
```

<a id="sym-968535"></a>

## UE::TextureBuildUtilities::EncodedTextureDescription::FromCompactBinary

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 204 · function

```
bool UE::TextureBuildUtilities::EncodedTextureDescription::FromCompactBinary(FEncodedTextureDescription & OutDescription,FCbObject InCbObject)
```

AST · строки 204–216

```
206 Записывает в OutDescription.TopMipSizeX значение InCbObject["TopMipSizeX"].AsInt32()
207 Записывает в OutDescription.TopMipSizeY значение InCbObject["TopMipSizeY"].AsInt32()
208 Записывает в OutDescription.TopMipVolumeSizeZ значение InCbObject["TopMipVolumeSizeZ"].AsInt32()
209 Записывает в OutDescription.ArraySlices значение InCbObject["ArraySlices"].AsInt32()
210 Записывает в OutDescription.PixelFormat значение GetPixelFormatFromUtf8(InCbObject["PixelFormat"].AsString())
211 Записывает в OutDescription.NumMips значение (uint8)InCbObject["NumMips"].AsInt32()
212 Записывает в OutDescription.bCubeMap значение InCbObject["bCubeMap"].AsBool()
213 Записывает в OutDescription.bTextureArray значение InCbObject["bTextureArray"].AsBool()
214 Записывает в OutDescription.bVolumeTexture значение InCbObject["bVolumeTexture"].AsBool()
215 Возвращает true
```

<a id="sym-968536"></a>

## UE::TextureBuildUtilities::TextureEngineParameters::ToCompactBinaryWithDefaults

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 223 · function

```
FCbObject UE::TextureBuildUtilities::TextureEngineParameters::ToCompactBinaryWithDefaults(const FTextureEngineParameters & InEngineParameters)
```

AST · строки 223–243

```
225 Объявляет — FTextureEngineParameters Defaults;
227 Объявляет — FCbWriter Writer;
228 Вызывает Writer.BeginObject()
229 Если (InEngineParameters.bEngineSupportsTexture2DArrayStreaming != Defaults.bEngineSupportsTexture2DArrayStreaming)
231   Вызывает Writer.AddBool("bEngineSupportsTexture2DArrayStreaming", InEngineParameters.bEngineSupportsTexture2DArrayStreaming)
233 Если (InEngineParameters.bEngineSupportsVolumeTextureStreaming != Defaults.bEngineSupportsVolumeTextureStreaming)
235   Вызывает Writer.AddBool("bEngineSupportsVolumeTextureStreaming", InEngineParameters.bEngineSupportsVolumeTextureStreaming)
237 Если (InEngineParameters.NumInlineDerivedMips != Defaults.NumInlineDerivedMips)
239   Вызывает Writer.AddInteger("NumInlineDerivedMips", InEngineParameters.NumInlineDerivedMips)
241 Вызывает Writer.EndObject()
242 Возвращает Writer.Save().AsObject()
```

<a id="sym-968537"></a>

## UE::TextureBuildUtilities::TextureEngineParameters::FromCompactBinary

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 245 · function

```
bool UE::TextureBuildUtilities::TextureEngineParameters::FromCompactBinary(FTextureEngineParameters & OutEngineParameters,FCbObject InCbObject)
```

AST · строки 245–253

```
247 Записывает в OutEngineParameters значение FTextureEngineParameters()
249 Записывает в OutEngineParameters.NumInlineDerivedMips значение InCbObject["NumInlineDerivedMips"].AsInt32(OutEngineParameters.NumInlineDerivedMips)
250 Записывает в OutEngineParameters.bEngineSupportsTexture2DArrayStreaming значение InCbObject["bEngineSupportsTexture2DArrayStreaming"].AsBool(OutEngineParameters.bEngineSupportsTexture2DArrayStreaming)
251 Записывает в OutEngineParameters.bEngineSupportsVolumeTextureStreaming значение InCbObject["bEngineSupportsVolumeTextureStreaming"].AsBool(OutEngineParameters.bEngineSupportsVolumeTextureStreaming)
252 Возвращает true
```

<a id="sym-968538"></a>

## UE::TextureBuildUtilities::FTextureBuildMetadata::ToCompactBinaryWithDefaults

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 256 · function

```
FCbObject UE::TextureBuildUtilities::FTextureBuildMetadata::ToCompactBinaryWithDefaults() const
```

AST · строки 256–268

```
258 Объявляет — FTextureBuildMetadata Defaults;
260 Объявляет — FCbWriter Writer;
261 Вызывает Writer.BeginObject()
262 Если (PreEncodeMipsHash != Defaults.PreEncodeMipsHash)
264   Операция — Writer << UTF8TEXTVIEW("PreEncodeMipsHash") << PreEncodeMipsHash
266 Вызывает Writer.EndObject()
267 Возвращает Writer.Save().AsObject()
```

<a id="sym-968539"></a>

## UE::TextureBuildUtilities::FTextureBuildMetadata::FTextureBuildMetadata

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 270 · function

```
UE::TextureBuildUtilities::FTextureBuildMetadata::FTextureBuildMetadata(FCbObject InCbObject)
```

AST · строки 270–273

```
272 Записывает в PreEncodeMipsHash значение InCbObject["PreEncodeMipsHash"].AsUInt64(PreEncodeMipsHash)
```

<a id="sym-968540"></a>

## UE::TextureBuildUtilities::GetPlaceholderTextureImageInfo

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 275 · function

```
void UE::TextureBuildUtilities::GetPlaceholderTextureImageInfo(FImageInfo * OutImageInfo)
```

AST · строки 275–282

```
277 Записывает в OutImageInfo->SizeX значение 4
278 Записывает в OutImageInfo->SizeY значение 4
279 Записывает в OutImageInfo->GammaSpace значение EGammaSpace::sRGB
280 Записывает в OutImageInfo->Format значение ERawImageFormat::BGRA8
281 Записывает в OutImageInfo->NumSlices значение 1
```

<a id="sym-968541"></a>

## UE::TextureBuildUtilities::GetPlaceholderTextureImage

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 283 · function

```
void UE::TextureBuildUtilities::GetPlaceholderTextureImage(FImage * OutImage)
```

AST · строки 283–294

```
285 Записывает в *OutImage значение FImage()
287 Вызывает GetPlaceholderTextureImageInfo(OutImage)
288 Вызывает OutImage->RawData.AddUninitialized(sizeof(FColor) * OutImage->SizeX * OutImage->SizeY)
289 Перебор — for (FColor& Color : OutImage->AsBGRA8())
291   Записывает в Color значение FColor::Black
```

<a id="sym-968542"></a>

## UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 298 · function

```
bool UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize(int32 InMip0SizeX,int32 InMip0SizeY,int32 InMip0NumSlices,bool bInIsVolume,ETexturePowerOfTwoSetting::Type InPow2Setting,int32 InResizeDuringBuildX,int32 InResizeDuringBuildY,int32 & OutTargetSizeX,int32 & OutTargetSizeY,int32 & OutTargetSizeZ)
```

AST · строки 298–355

```
300 Объявляет — int32 TargetTextureSizeX = InMip0SizeX;
301 Объявляет — int32 TargetTextureSizeY = InMip0SizeY;
302 Объявляет — int32 TargetTextureSizeZ = bInIsVolume ? InMip0NumSlices : 1;
304 Объявляет — const int32 PowerOfTwoTextureSizeX = FMath::RoundUpToPowerOfTwo(TargetTextureSizeX);
305 Объявляет — const int32 PowerOfTwoTextureSizeY = FMath::RoundUpToPowerOfTwo(TargetTextureSizeY);
306 Объявляет — const int32 PowerOfTwoTextureSizeZ = FMath::RoundUpToPowerOfTwo(TargetTextureSizeZ);
308 Выбор ветви — switch (InPow2Setting)
310   Ветка ETexturePowerOfTwoSetting::None
311     Выходит из ближайшего цикла или switch — break;
313   Ветка ETexturePowerOfTwoSetting::PadToPowerOfTwo
314   Ветка ETexturePowerOfTwoSetting::StretchToPowerOfTwo
315     Записывает в TargetTextureSizeX значение PowerOfTwoTextureSizeX
316     Записывает в TargetTextureSizeY значение PowerOfTwoTextureSizeY
317     Записывает в TargetTextureSizeZ значение PowerOfTwoTextureSizeZ
318     Выходит из ближайшего цикла или switch — break;
320   Ветка ETexturePowerOfTwoSetting::PadToSquarePowerOfTwo
321   Ветка ETexturePowerOfTwoSetting::StretchToSquarePowerOfTwo
322     Записывает в TargetTextureSizeX значение TargetTextureSizeY = TargetTextureSizeZ = FMath::Max3<int32>(PowerOfTwoTextureSizeX, PowerOfTwoTextureSizeY, PowerOfTwoTextureSizeZ)
324     Выходит из ближайшего цикла или switch — break;
326   Ветка ETexturePowerOfTwoSetting::ResizeToSpecificResolution
327     Если (InResizeDuringBuildX)
329       Записывает в TargetTextureSizeX значение InResizeDuringBuildX
331     Если (InResizeDuringBuildY)
333       Записывает в TargetTextureSizeY значение InResizeDuringBuildY
335     Выходит из ближайшего цикла или switch — break;
337   Ветка default
338     Вызывает checkf(false, TEXT("Unknown entry in ETexturePowerOfTwoSetting::Type"))
339     Выходит из ближайшего цикла или switch — break;
343 Если (bInIsVolume == false)
345   Записывает в TargetTextureSizeZ значение InMip0NumSlices
348 Записывает в OutTargetSizeX значение TargetTextureSizeX
349 Записывает в OutTargetSizeY значение TargetTextureSizeY
350 Записывает в OutTargetSizeZ значение TargetTextureSizeZ
352 Возвращает (TargetTextureSizeX != InMip0SizeX) || (TargetTextureSizeY != InMip0SizeY) || (bInIsVolume && TargetTextureSizeZ != InMip0NumSlices)
```

<a id="sym-968543"></a>

## UE::TextureBuildUtilities::TextureNeedsDecodeForPC

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 357 · function

```
bool UE::TextureBuildUtilities::TextureNeedsDecodeForPC(EPixelFormat InPixelFormat,int32 InCreateMip0SizeX,int32 InCreateMip0SizeY)
```

AST · строки 357–372

```
359 Если (RequiresBlock4Alignment(InPixelFormat))
362   Если (InCreateMip0SizeX % 4 || InCreateMip0SizeY % 4)
365     Возвращает true
371 Возвращает !EnumHasAnyFlags(GPixelFormats[InPixelFormat].Capabilities, EPixelFormatCapabilities::Texture2D)
```

<a id="sym-968544"></a>

## UE::TextureBuildUtilities::GetWithinSliceRDOMemoryUsePerPixel

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 375 · function

```
int UE::TextureBuildUtilities::GetWithinSliceRDOMemoryUsePerPixel(EPixelFormat PixelFormat)
```

AST · строки 375–409

```
379 Объявляет — const int MemUse_BC1 = 57;
380 Объявляет — const int MemUse_BC4 = 90;
381 Объявляет — const int MemUse_BC5 = 2 * MemUse_BC4;
382 Объявляет — const int MemUse_BC6 = 8;
383 Объявляет — const int MemUse_BC7 = 30;
384 Объявляет — const int MemUse_BC3 = MemUse_BC4;
386 Выбор ветви — switch (PixelFormat)
388   Ветка PF_DXT1
389     Возвращает MemUse_BC1
390   Ветка PF_DXT3
391   Ветка PF_DXT5
392     Возвращает MemUse_BC3
393   Ветка PF_BC4
394     Возвращает MemUse_BC4
395   Ветка PF_BC5
396     Возвращает MemUse_BC5
397   Ветка PF_BC6H
398     Возвращает MemUse_BC6
399   Ветка PF_BC7
400     Возвращает MemUse_BC7
401   Ветка default
403     Вызывает UE_CALL_ONCE([&]() { UE_LOGF(LogTextureBuildUtilities, Display, "Unexpected non-BC PixelFormat: %d.", (int)PixelFormat); })
407     Возвращает 100
```

<a id="sym-968545"></a>

## UE::TextureBuildUtilities::GetWithinSliceRDOMemoryUsePerPixel::__anon0565c13e0102

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 403 · function

```
UE::TextureBuildUtilities::GetWithinSliceRDOMemoryUsePerPixel::__anon0565c13e0102()
```

Лямбда AST · строки 403–405

```
403 Захват лямбды — [&]
404 Вызывает UE_LOGF(LogTextureBuildUtilities, Display, "Unexpected non-BC PixelFormat: %d.", (int)PixelFormat)
```

<a id="sym-968546"></a>

## UE::TextureBuildUtilities::CalculateTextureSourceBytesFromImageInfo

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 411 · function

```
int64 UE::TextureBuildUtilities::CalculateTextureSourceBytesFromImageInfo(const FImageInfo & InImageInfoConst,const int32 InMipCountConst,const bool bInVolume)
```

AST · строки 411–431

```
413 Объявляет — FImageInfo ImageInfo = InImageInfoConst;
414 Объявляет — int32 MipCount = InMipCountConst;
416 Объявляет — int64 SourceBytes = 0;
417 Цикл с условием — while (MipCount)
419   Обновляет SourceBytes операцией += с ImageInfo.GetImageSizeBytes()
421   Записывает в ImageInfo.SizeX значение FEncodedTextureDescription::GetMipWidth(ImageInfo.SizeX, 1)
422   Записывает в ImageInfo.SizeY значение FEncodedTextureDescription::GetMipHeight(ImageInfo.SizeY, 1)
423   Если (bInVolume)
425     Записывает в ImageInfo.NumSlices значение FEncodedTextureDescription::GetMipDepth(ImageInfo.NumSlices, 1, true)
427   Операция — MipCount--
430 Возвращает SourceBytes
```

<a id="sym-968547"></a>

## UE::TextureBuildUtilities::GetOutputPixelFormatWithFallback

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 434 · function

```
EPixelFormat UE::TextureBuildUtilities::GetOutputPixelFormatWithFallback(const FTextureBuildSettings & InBuildSettings,bool bInKnownAlphaFallback)
```

AST · строки 434–483

```
436 Если (InBuildSettings.BaseTextureFormat == nullptr)
438   Возвращает PF_Unknown
441 Объявляет — bool bHasAlpha = false;
442 Вызывает InBuildSettings.GetOutputAlphaFromKnownAlphaOrFallback(&bHasAlpha, bInKnownAlphaFallback)
446 Объявляет — bool bNeedsBaseCopy = false;
447 Если (InBuildSettings.TextureFormatName != InBuildSettings.BaseTextureFormatName)
451   Объявляет — TStringBuilder<32> FormatName;
452   Операция — FormatName << InBuildSettings.BaseTextureFormatName
453   Если (FormatName.Len() < 4 || FCString::Strncmp(FormatName.GetData(), TEXT("TFO_"), 4))
457     Записывает в bNeedsBaseCopy значение true
461 Если (InBuildSettings.BaseTextureFormat == nullptr)
463   Возвращает PF_Unknown
466 Объявляет — EPixelFormat PixelFormat = PF_Unknown;
467 Если (bNeedsBaseCopy)
472   Объявляет — FTextureBuildSettings BaseTextureBuildSettings = InBuildSettings;
473   Записывает в BaseTextureBuildSettings.TextureFormatName значение BaseTextureBuildSettings.BaseTextureFormatName
474   Записывает в PixelFormat значение InBuildSettings.BaseTextureFormat->GetEncodedPixelFormat(BaseTextureBuildSettings, bHasAlpha)
476 Иначе
478   Записывает в PixelFormat значение InBuildSettings.BaseTextureFormat->GetEncodedPixelFormat(InBuildSettings, bHasAlpha)
480 Вызывает check(PixelFormat != PF_Unknown)
482 Возвращает PixelFormat
```

<a id="sym-968548"></a>

## UE::TextureBuildUtilities::GetVirtualTextureRequiredMemoryEstimate

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 486 · function

```
int64 UE::TextureBuildUtilities::GetVirtualTextureRequiredMemoryEstimate(const FTextureBuildSettings * InBuildSettingsPerLayer,TConstArrayView<ERawImageFormat::Type> InLayerFormats,TConstArrayView<UE::TextureBuildUtilities::FVirtualTextureSourceBlockInfo> InSourceBlocks)
```

AST · строки 486–702

```
490 Объявляет — const bool bRDO = true;
497 Объявляет — int64 MaxNumberOfWorkers = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
512 Объявляет — int64 TotalSourceBytes = 0;
513 Объявляет — int64 TotalTopMipNumPixelsPerLayer = 0;
514 Объявляет — int64 LargestBlockTopMipNumPixels = 0;
516 Объявляет — int64 ResizingPhaseMemUsePerLayer = 0;
519 Цикл — for (int32 BlockIndex = 0; BlockIndex < InSourceBlocks.Num(); ++BlockIndex)
521   Объявляет — const UE::TextureBuildUtilities::FVirtualTextureSourceBlockInfo& SourceBlock = InSourceBlocks[BlockIndex];
523   Цикл — for (int32 LayerIndex = 0; LayerIndex < InLayerFormats.Num(); ++LayerIndex)
526     Объявляет — FImageInfo LayerBlock;
527     Записывает в LayerBlock.GammaSpace значение EGammaSpace::Linear
528     Записывает в LayerBlock.Format значение InLayerFormats[LayerIndex]
529     Записывает в LayerBlock.SizeX значение SourceBlock.SizeX
530     Записывает в LayerBlock.SizeY значение SourceBlock.SizeY
531     Записывает в LayerBlock.NumSlices значение SourceBlock.NumSlices
533     Обновляет TotalSourceBytes операцией += с CalculateTextureSourceBytesFromImageInfo(LayerBlock, SourceBlock.NumMips, false)
537   Объявляет — const FTextureBuildSettings& LayerBuildSettings = InBuildSettingsPerLayer[0];
539   Вызывает check( ! LayerBuildSettings.bVolume )
540   Вызывает check( ! LayerBuildSettings.bCubemap )
541   Вызывает check( ! LayerBuildSettings.bLongLatSource )
543   Объявляет — int32 TargetSizeX, TargetSizeY, TargetSizeZ;
544   Объявляет — bool bDidPow2 = UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize(SourceBlock.SizeX, SourceBlock.SizeY, SourceBlock.NumSlices, LayerBuildSettings.bVolume, (ETexturePowerOfTwoSetting::Type)LayerBuildSettings.PowerOfTwoMode, LayerBuildSettings.ResizeDuringBuildX, LayerBuildSettings.ResizeDuringBuildY, TargetSizeX, TargetSizeY, TargetSizeZ);
549   Объявляет — int64 AfterPow2TopMipNumPixels = (int64) TargetSizeX * TargetSizeY * TargetSizeZ;
552   Если ( LayerBuildSettings.MaxTextureResolution != TNumericLimits<uint32>::Max() )
555     Обновляет ResizingPhaseMemUsePerLayer операцией += с AfterPow2TopMipNumPixels * 20
559     Цикл с условием — while( (uint32)TargetSizeX > LayerBuildSettings.MaxTextureResolution || (uint32)TargetSizeY > LayerBuildSettings.MaxTextureResolution )
561       Записывает в TargetSizeX значение FMath::Max(TargetSizeX>>1,1)
562       Записывает в TargetSizeY значение FMath::Max(TargetSizeY>>1,1)
565       Вызывает check( ! LayerBuildSettings.bVolume )
568   Иначе
568     Если ( bDidPow2 )
572       Объявляет — int64 SourceBlockNumPixels = (int64)SourceBlock.SizeX * SourceBlock.SizeY * SourceBlock.NumSlices;
573       Обновляет ResizingPhaseMemUsePerLayer операцией += с SourceBlockNumPixels * 16
575       Обновляет ResizingPhaseMemUsePerLayer операцией += с AfterPow2TopMipNumPixels * 16
580   Объявляет — int64 CurrentBlockTopMipNumPixels = (int64)TargetSizeX * TargetSizeY * TargetSizeZ;
582   Обновляет TotalTopMipNumPixelsPerLayer операцией += с CurrentBlockTopMipNumPixels
584   Записывает в LargestBlockTopMipNumPixels значение FMath::Max(CurrentBlockTopMipNumPixels, LargestBlockTopMipNumPixels)
587 Если (TotalSourceBytes <= 0)
589   Возвращает -1
592 Объявляет — int64 ResizingPhaseMemUse = TotalSourceBytes + ResizingPhaseMemUsePerLayer * InLayerFormats.Num();
597 Объявляет — int64 TotalPixelsPerLayer = (TotalTopMipNumPixelsPerLayer * 4) / 3;
599 Объявляет — int64 TotalNumPixels = TotalPixelsPerLayer * InLayerFormats.Num();
602 Объявляет — int64 IntermediateFloatColorBytes = (LargestBlockTopMipNumPixels * sizeof(FLinearColor) * 4) / 3;
604 Объявляет — int64 TileSize = InBuildSettingsPerLayer[0].VirtualTextureTileSize;
605 Объявляет — int64 BorderSize = InBuildSettingsPerLayer[0].VirtualTextureBorderSize;
607 Объявляет — int64 NumTilesPerLayer = FMath::DivideAndRoundUp<int64>(TotalPixelsPerLayer, TileSize * TileSize);
608 Объявляет — int64 NumTiles = NumTilesPerLayer * InLayerFormats.Num();
609 Объявляет — int64 TilePixels = (TileSize + 2 * BorderSize) * (TileSize + 2 * BorderSize);
611 Объявляет — int64 NumOutputPixelsPerLayer = NumTilesPerLayer * TilePixels;
614 Объявляет — int64 VTIntermediateSizeBytes = IntermediateFloatColorBytes;
615 Объявляет — int64 OutputSizeBytes = 0;
617 Объявляет — int64 MaxPerPixelEncoderMemUse = 0;
619 Цикл — for (int32 LayerIndex = 0; LayerIndex < InLayerFormats.Num(); ++LayerIndex)
621   Объявляет — const FTextureBuildSettings& LayerBuildSettings = InBuildSettingsPerLayer[LayerIndex];
625   Объявляет — ERawImageFormat::Type IntermediateImageFormat = UE::TextureBuildUtilities::GetVirtualTextureBuildIntermediateFormat(LayerBuildSettings);
627   Объявляет — int64 IntermediateBytesPerPixel = ERawImageFormat::GetBytesPerPixel(IntermediateImageFormat);
634   Объявляет — EPixelFormat PixelFormat = UE::TextureBuildUtilities::GetOutputPixelFormatWithFallback(LayerBuildSettings, true);
636   Если (PixelFormat == PF_Unknown)
638     Возвращает -1
641   Объявляет — const FPixelFormatInfo& PFI = GPixelFormats[PixelFormat];
643   Обновляет OutputSizeBytes операцией += с (NumOutputPixelsPerLayer * PFI.BlockBytes) / (PFI.BlockSizeX * PFI.BlockSizeY)
646   Если (PFI.BlockSizeX > 1)
649     Объявляет — int CurPerPixelEncoderMemUse = IntermediateBytesPerPixel;
651     Если (bRDO)
653       Объявляет — int RDOMemUse = GetWithinSliceRDOMemoryUsePerPixel(PixelFormat);
654       Обновляет CurPerPixelEncoderMemUse операцией += с 4
655       Обновляет CurPerPixelEncoderMemUse операцией += с RDOMemUse
656       Обновляет CurPerPixelEncoderMemUse операцией += с 1
660     Записывает в MaxPerPixelEncoderMemUse значение FMath::Max(MaxPerPixelEncoderMemUse, CurPerPixelEncoderMemUse)
670 Объявляет — int64 NumberOfWorkingTiles = FMath::Min(NumTiles, MaxNumberOfWorkers);
673 Объявляет — int64 MemoryUsePerTile = MaxPerPixelEncoderMemUse * TilePixels;
685 Объявляет — int64 TileCompressionBytes = NumberOfWorkingTiles * MemoryUsePerTile;
687 Объявляет — int64 MemoryEstimate = TotalSourceBytes + VTIntermediateSizeBytes;
692 Обновляет MemoryEstimate операцией += с FMath::Max(IntermediateFloatColorBytes, TileCompressionBytes + OutputSizeBytes)
695 Записывает в MemoryEstimate значение FMath::Max(ResizingPhaseMemUse,MemoryEstimate)
697 Обновляет MemoryEstimate операцией += с 1024 * 1024
701 Возвращает MemoryEstimate
```

<a id="sym-968549"></a>

## UE::TextureBuildUtilities::GetPhysicalTextureBuildMemoryEstimate

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 706 · function

```
int64 UE::TextureBuildUtilities::GetPhysicalTextureBuildMemoryEstimate(const FTextureBuildSettings * InSettingsPerLayerFetchFirst,const FImageInfo & InSourceImageInfo,int32 InMipCount)
```

AST · строки 706–940

```
708 Если (InSettingsPerLayerFetchFirst->BaseTextureFormat == nullptr)
711   Возвращает -1
714 Объявляет — const bool bRDO = true;
721 Объявляет — int64 MaxNumberOfWorkers = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
723 Объявляет — const FTextureBuildSettings& BuildSettings = InSettingsPerLayerFetchFirst[0];
727 Объявляет — int64 TotalSourceBytes = CalculateTextureSourceBytesFromImageInfo(InSourceImageInfo, InMipCount, BuildSettings.bVolume);
728 Если (TotalSourceBytes <= 0)
730   Возвращает -1
735 Объявляет — int32 TargetSizeX, TargetSizeY, TargetSizeZ;
736 Объявляет — bool bDidPow2 = UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize(InSourceImageInfo.SizeX, InSourceImageInfo.SizeY, InSourceImageInfo.NumSlices, BuildSettings.bVolume, (ETexturePowerOfTwoSetting::Type)BuildSettings.PowerOfTwoMode, BuildSettings.ResizeDuringBuildX, BuildSettings.ResizeDuringBuildY, TargetSizeX, TargetSizeY, TargetSizeZ);
741 Объявляет — int64 ResizingPhaseMemUse = TotalSourceBytes;
744 Если (bDidPow2)
747   Объявляет — int64 SourceDataMipNumPixels = (int64)InSourceImageInfo.SizeX * InSourceImageInfo.SizeY * InSourceImageInfo.NumSlices;
748   Обновляет ResizingPhaseMemUse операцией += с SourceDataMipNumPixels * 16
753 Объявляет — int64 InitialTopMipNumPixels = (int64) TargetSizeX * TargetSizeY * TargetSizeZ;
754 Обновляет ResizingPhaseMemUse операцией += с InitialTopMipNumPixels * 16
756 Если ( BuildSettings.bLongLatSource )
759   Записывает в TargetSizeX значение TargetSizeY = ComputeLongLatCubemapExtents(TargetSizeX,BuildSettings.MaxTextureResolution)
762   Записывает в TargetSizeZ значение InSourceImageInfo.NumSlices * 6
765   Обновляет ResizingPhaseMemUse операцией += с (int64) TargetSizeX * TargetSizeY * TargetSizeZ * 16
767 Иначе
767   Если ( BuildSettings.MaxTextureResolution != TNumericLimits<uint32>::Max() )
774     Обновляет ResizingPhaseMemUse операцией += с (InitialTopMipNumPixels/4) * 16
776     Цикл с условием — while( (uint32)TargetSizeX > BuildSettings.MaxTextureResolution || (uint32)TargetSizeY > BuildSettings.MaxTextureResolution )
778       Записывает в TargetSizeX значение FMath::Max(TargetSizeX>>1,1)
779       Записывает в TargetSizeY значение FMath::Max(TargetSizeY>>1,1)
781       Если ( BuildSettings.bVolume )
783         Записывает в TargetSizeZ значение FMath::Max(TargetSizeZ>>1,1)
790 Объявляет — int64 TotalTopMipNumPixels = (int64)TargetSizeX * TargetSizeY * TargetSizeZ;
794 Объявляет — int64 TotalNumPixels = (TotalTopMipNumPixels * 4) / 3;
798 Объявляет — int64 IntermediateFloatColorBytes = TotalNumPixels * sizeof(FLinearColor);
801 Объявляет — int64 MemoryEstimate = TotalSourceBytes + IntermediateFloatColorBytes;
804 Объявляет — const bool bHasAlphaFallback = true;
805 Объявляет — EPixelFormat PixelFormat = GetOutputPixelFormatWithFallback(BuildSettings, bHasAlphaFallback);
807 Если (PixelFormat == PF_Unknown)
809   Возвращает -1
812 Объявляет — const FPixelFormatInfo& PFI = GPixelFormats[PixelFormat];
814 Объявляет — const int64 OutputSizeBytes = (TotalNumPixels * PFI.BlockBytes) / (PFI.BlockSizeX * PFI.BlockSizeY);
816 Обновляет MemoryEstimate операцией += с OutputSizeBytes
819 Если (IsDXTCBlockCompressedTextureFormat(PixelFormat))
823   Если (bRDO)
827     Обновляет MemoryEstimate операцией += с OutputSizeBytes * 2
834   Объявляет — int IntermediateBytesPerPixel;
835   Объявляет — bool bNeedsIntermediateCopy = true;
838   Если (PixelFormat == PF_BC6H)
840     Записывает в IntermediateBytesPerPixel значение 16
841     Записывает в bNeedsIntermediateCopy значение false
843   Иначе
843     Если (PixelFormat == PF_BC4 || PixelFormat == PF_BC5)
846       Записывает в IntermediateBytesPerPixel значение 8
848     Иначе
850       Записывает в IntermediateBytesPerPixel значение 4
853   Объявляет — int NumIntermediateCopies = 1;
854   Если (bNeedsIntermediateCopy)
854     Операция — NumIntermediateCopies++
856   Обновляет MemoryEstimate операцией += с NumIntermediateCopies * IntermediateBytesPerPixel * TotalNumPixels
858   Если (bRDO)
864     Объявляет — int ActivityBytesPerPixel;
866     Если (PixelFormat == PF_BC4)
866       Записывает в ActivityBytesPerPixel значение 12
867     Иначе
867       Если (PixelFormat == PF_BC5)
867         Записывает в ActivityBytesPerPixel значение 16
868       Иначе
868         Записывает в ActivityBytesPerPixel значение 24
870     Объявляет — int64 RDOPhase1MemUse = ActivityBytesPerPixel * TotalNumPixels;
878     Объявляет — int64 PixelsPerSlice = (64 * 1024 * TotalNumPixels) / OutputSizeBytes;
879     Объявляет — int64 NumberofSlices = FMath::DivideAndRoundUp<int64>(TotalNumPixels, PixelsPerSlice);
880     Если (NumberofSlices <= 4)
882       Записывает в PixelsPerSlice значение TotalNumPixels / NumberofSlices
885     Объявляет — int64 MemoryUsePerWorker = PixelsPerSlice * GetWithinSliceRDOMemoryUsePerPixel(PixelFormat);
887     Объявляет — int64 NumberOfWorkers = FMath::Min(NumberofSlices, MaxNumberOfWorkers);
889     Объявляет — int64 RDOPhase2MemUse = 4 * TotalNumPixels;
890     Обновляет RDOPhase2MemUse операцией += с NumberOfWorkers * MemoryUsePerWorker
895     Обновляет MemoryEstimate операцией += с FMath::Max(RDOPhase1MemUse, RDOPhase2MemUse)
898 Иначе
898   Если (IsASTCBlockCompressedTextureFormat(PixelFormat))
901     Обновляет MemoryEstimate операцией += с (IsHDR(PixelFormat) ? 8 : 4) * TotalNumPixels
905     Обновляет MemoryEstimate операцией += с 10 * TotalNumPixels
907   Иначе
907     Если ( PFI.BlockSizeX > 1 )
914       Обновляет MemoryEstimate операцией += с 16 * TotalNumPixels
916     Иначе
922       Обновляет MemoryEstimate операцией += с 4 * TotalNumPixels
926 Записывает в MemoryEstimate значение FMath::Max(MemoryEstimate,ResizingPhaseMemUse)
928 Обновляет MemoryEstimate операцией += с 1024 * 1024
932 Возвращает MemoryEstimate
```

<a id="sym-968550"></a>

## UE::TextureBuildUtilities::ComputeLongLatCubemapExtents

Source/Developer/TextureBuildUtilities/Private/TextureBuildUtilities.cpp, строка 942 · function

```
uint32 UE::TextureBuildUtilities::ComputeLongLatCubemapExtents(int32 SrcImageSizeX,uint32 MaxCubemapTextureResolution)
```

AST · строки 942–965

```
945 Если ( MaxCubemapTextureResolution == 0 )
947   Записывает в MaxCubemapTextureResolution значение TNumericLimits<uint32>::Max()
950 Объявляет — uint32 Out = 1U << FMath::FloorLog2(SrcImageSizeX / 2);
952 Если ( Out <= 32 || MaxCubemapTextureResolution <= 32 )
954   Возвращает 32
956 Иначе
956   Если ( Out > MaxCubemapTextureResolution )
959     Возвращает 1U << FMath::FloorLog2(MaxCubemapTextureResolution)
961   Иначе
963     Возвращает Out
```

<a id="sym-968551"></a>

## UE::TextureBuildUtilities::EncodedTextureExtendedData::ToCompactBinary

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 37 · prototype

```
FCbObject UE::TextureBuildUtilities::EncodedTextureExtendedData::ToCompactBinary(const FEncodedTextureExtendedData & InExtendedData)
```

[Разбор связанной реализации](symbols-0969.md#sym-968532)

<a id="sym-968552"></a>

## UE::TextureBuildUtilities::EncodedTextureExtendedData::FromCompactBinary

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 38 · prototype

```
bool UE::TextureBuildUtilities::EncodedTextureExtendedData::FromCompactBinary(FEncodedTextureExtendedData & OutExtendedData,FCbObject InCbObject)
```

[Разбор связанной реализации](symbols-0969.md#sym-968533)

<a id="sym-968553"></a>

## UE::TextureBuildUtilities::EncodedTextureDescription::ToCompactBinary

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 43 · prototype

```
FCbObject UE::TextureBuildUtilities::EncodedTextureDescription::ToCompactBinary(const FEncodedTextureDescription & InDescription)
```

[Разбор связанной реализации](symbols-0969.md#sym-968534)

<a id="sym-968554"></a>

## UE::TextureBuildUtilities::EncodedTextureDescription::FromCompactBinary

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 44 · prototype

```
bool UE::TextureBuildUtilities::EncodedTextureDescription::FromCompactBinary(FEncodedTextureDescription & OutDescription,FCbObject InCbObject)
```

[Разбор связанной реализации](symbols-0969.md#sym-968535)

<a id="sym-968555"></a>

## UE::TextureBuildUtilities::TextureEngineParameters::ToCompactBinaryWithDefaults

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 49 · prototype

```
FCbObject UE::TextureBuildUtilities::TextureEngineParameters::ToCompactBinaryWithDefaults(const FTextureEngineParameters & InEngineParameters)
```

[Разбор связанной реализации](symbols-0969.md#sym-968536)

<a id="sym-968556"></a>

## UE::TextureBuildUtilities::TextureEngineParameters::FromCompactBinary

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 50 · prototype

```
bool UE::TextureBuildUtilities::TextureEngineParameters::FromCompactBinary(FTextureEngineParameters & OutEngineParameters,FCbObject InCbObject)
```

[Разбор связанной реализации](symbols-0969.md#sym-968537)

<a id="sym-968557"></a>

## UE::TextureBuildUtilities::FTextureBuildMetadata::ToCompactBinaryWithDefaults

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 60 · prototype

```
UE_API FCbObject UE::TextureBuildUtilities::FTextureBuildMetadata::ToCompactBinaryWithDefaults() const
```

[Разбор связанной реализации](symbols-0969.md#sym-968538)

<a id="sym-968558"></a>

## UE::TextureBuildUtilities::FTextureBuildMetadata::FTextureBuildMetadata

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 61 · prototype

```
UE_API UE::TextureBuildUtilities::FTextureBuildMetadata::FTextureBuildMetadata(FCbObject InCbObject)
```

[Разбор связанной реализации](symbols-0969.md#sym-968539)

<a id="sym-968559"></a>

## UE::TextureBuildUtilities::FTextureBuildMetadata::FTextureBuildMetadata

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 62 · prototype

```
UE::TextureBuildUtilities::FTextureBuildMetadata::FTextureBuildMetadata()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968560"></a>

## UE::TextureBuildUtilities::TextureFormatIsHdr

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 65 · prototype

```
bool UE::TextureBuildUtilities::TextureFormatIsHdr(FName const & InName)
```

[Разбор связанной реализации](symbols-0969.md#sym-968527)

<a id="sym-968561"></a>

## UE::TextureBuildUtilities::TextureNeedsDecodeForPC

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 69 · prototype

```
bool UE::TextureBuildUtilities::TextureNeedsDecodeForPC(EPixelFormat InPixelFormat,int32 InCreateMip0SizeX,int32 InCreateMip0SizeY)
```

[Разбор связанной реализации](symbols-0969.md#sym-968543)

Комментарий исходника

```
Pass in the dimensions of the texture that will be created on the PC (i.e. take in to consideration whether
LODBias mips will be stripped or not)
```

<a id="sym-968562"></a>

## UE::TextureBuildUtilities::TextureFormatRemovePrefixFromName

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 74 · prototype

```
const FName UE::TextureBuildUtilities::TextureFormatRemovePrefixFromName(FName const & InName,FName & OutPrefix)
```

[Разбор связанной реализации](symbols-0969.md#sym-968529)

Комментарий исходника

```
Removes platform and other custom prefixes from the name.
Returns plain format name and the non-platform prefix (with trailing underscore).
i.e. PLAT_BLAH_AutoDXT returns AutoDXT and writes BLAH_ to OutPrefix.
```

<a id="sym-968563"></a>

## UE::TextureBuildUtilities::TextureFormatRemovePlatformPrefixFromName

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 77 · prototype

```
const FName UE::TextureBuildUtilities::TextureFormatRemovePlatformPrefixFromName(FName const & InName)
```

[Разбор связанной реализации](symbols-0969.md#sym-968528)

Комментарий исходника

```
removes platform prefix but leaves other custom prefixes :
```

<a id="sym-968564"></a>

## UE::TextureBuildUtilities::TextureFormatRemovePrefixFromName

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 79 · function

```
const FName UE::TextureBuildUtilities::TextureFormatRemovePrefixFromName(FName const & InName)
```

AST · строки 79–83

```
81 Объявляет — FName OutPrefix;
82 Возвращает TextureFormatRemovePrefixFromName(InName,OutPrefix)
```

<a id="sym-968565"></a>

## UE::TextureBuildUtilities::GetVirtualTextureBuildIntermediateFormat

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 87 · prototype

```
ERawImageFormat::Type UE::TextureBuildUtilities::GetVirtualTextureBuildIntermediateFormat(const FTextureBuildSettings & BuildSettings)
```

[Разбор связанной реализации](symbols-0969.md#sym-968530)

Комментарий исходника

```
Get the format to use for output of the VT Intermediate stage, cutting into tiles and processing
the next step will then encode from this format to the desired output format
```

<a id="sym-968566"></a>

## UE::TextureBuildUtilities::GetPlaceholderTextureImageInfo

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 89 · prototype

```
void UE::TextureBuildUtilities::GetPlaceholderTextureImageInfo(FImageInfo * OutImageInfo)
```

[Разбор связанной реализации](symbols-0969.md#sym-968540)

<a id="sym-968567"></a>

## UE::TextureBuildUtilities::GetPlaceholderTextureImage

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 90 · prototype

```
void UE::TextureBuildUtilities::GetPlaceholderTextureImage(FImage * OutImage)
```

[Разбор связанной реализации](symbols-0969.md#sym-968541)

<a id="sym-968568"></a>

## UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 94 · prototype

```
bool UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize(int32 InMip0SizeX,int32 InMip0SizeY,int32 InMip0NumSlices,bool bInIsVolume,ETexturePowerOfTwoSetting::Type InPow2Setting,int32 InResizeDuringBuildX,int32 InResizeDuringBuildY,int32 & OutTargetSizeX,int32 & OutTargetSizeY,int32 & OutTargetSizeZ)
```

[Разбор связанной реализации](symbols-0969.md#sym-968542)

Комментарий исходника

```
Returns true if the target texture size is different and padding/stretching is required.
if InPow2Setting == None, the Out sizes match the In sizes, and false is returned
```

<a id="sym-968569"></a>

## UE::TextureBuildUtilities::GetOutputPixelFormatWithFallback

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 98 · prototype

```
EPixelFormat UE::TextureBuildUtilities::GetOutputPixelFormatWithFallback(const FTextureBuildSettings & InBuildSettings,bool bInKnownAlphaFallback)
```

[Разбор связанной реализации](symbols-0969.md#sym-968547)

Комментарий исходника

```
Return the final output pixel format. When we don't know the source's alpha channel information this might not be knowable. In those cases
treat such sources as having an alpha channel if bKnownAlphaFallback is true.
```

<a id="sym-968570"></a>

## UE::TextureBuildUtilities::GetPhysicalTextureBuildMemoryEstimate

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 101 · prototype

```
int64 UE::TextureBuildUtilities::GetPhysicalTextureBuildMemoryEstimate(const FTextureBuildSettings * InBuildSettings,const FImageInfo & InSourceImageInfo,int32 InMipCount)
```

[Разбор связанной реализации](symbols-0969.md#sym-968549)

Комментарий исходника

```
Return the estimate for how much memory a physical texture will take to build, for managing memory resources during build dispatch.
```

<a id="sym-968571"></a>

## UE::TextureBuildUtilities::GetVirtualTextureRequiredMemoryEstimate

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 125 · prototype

```
int64 UE::TextureBuildUtilities::GetVirtualTextureRequiredMemoryEstimate(const FTextureBuildSettings * InBuildSettingsPerLayer,TConstArrayView<ERawImageFormat::Type> InLayerFormats,TConstArrayView<UE::TextureBuildUtilities::FVirtualTextureSourceBlockInfo> InSourceBlocks)
```

[Разбор связанной реализации](symbols-0969.md#sym-968548)

Комментарий исходника

```
Return the estimate for how much memory a virtual texture will take to build, for managing memory resources during build dispatch.
```

<a id="sym-968572"></a>

## UE::TextureBuildUtilities::ComputeLongLatCubemapExtents

Source/Developer/TextureBuildUtilities/Public/TextureBuildUtilities.h, строка 130 · prototype

```
uint32 UE::TextureBuildUtilities::ComputeLongLatCubemapExtents(int32 SrcImageSizeX,uint32 MaxCubemapTextureResolution)
```

[Разбор связанной реализации](symbols-0969.md#sym-968550)

Комментарий исходника

```
ComputeLongLatCubemapExtents is done after pad-to-pow2
```

<a id="sym-968573"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureCompressor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968574"></a>

## FImageView2D::FImageView2D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 69 · function

```
FImageView2D::FImageView2D()
```

AST · строки 69–69

```
69 Инициализирует — : SliceColors(nullptr), SizeX(0), SizeY(0)
69 Пустое тело функции.
```

<a id="sym-968575"></a>

## FImageView2D::FImageView2D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 72 · function

```
FImageView2D::FImageView2D(FImage & Image,int32 SliceIndex)
```

AST · строки 72–78

```
74 Записывает в SizeX значение Image.SizeX
75 Записывает в SizeY значение Image.SizeY
76 Вызывает check( SliceIndex < Image.NumSlices )
77 Записывает в SliceColors значение (&Image.AsRGBA32F()[0]) + SliceIndex * SizeY * SizeX
```

<a id="sym-968576"></a>

## FImageView2D::Access

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 81 · function

```
FLinearColor & FImageView2D::Access(int32 X,int32 Y)
```

Границы Ctags · строки 81–84

```
83 Возвращает SliceColors[X + Y * SizeX]
```

<a id="sym-968577"></a>

## FImageView2D::Access

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 87 · function

```
const FLinearColor & FImageView2D::Access(int32 X,int32 Y) const
```

Границы Ctags · строки 87–90

```
89 Возвращает SliceColors[X + Y * SizeX]
```

<a id="sym-968578"></a>

## FImageView2D::IsValid

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 92 · function

```
bool FImageView2D::IsValid() const
```

Результат определяет оператор != для левого операнда SliceColors и правого операнда nullptr.

AST · строки 92–92

```
92 Возвращает SliceColors != nullptr
```

<a id="sym-968579"></a>

## FImageView2D::ConstructConst

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 94 · function

```
const FImageView2D FImageView2D::ConstructConst(const FImage & Image,int32 SliceIndex)
```

AST · строки 94–97

```
96 Возвращает FImageView2D(const_cast<FImage&>(Image), SliceIndex)
```

<a id="sym-968580"></a>

## LookupSourceMip

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 104 · function

```
const FLinearColor & LookupSourceMip(const FImageView2D & SourceImageData,int32 X,int32 Y)
```

Границы Ctags · строки 104–137

```
106 Если (AddressMode == MGTAM_Wrap)
110   Вызывает checkSlow( FMath::IsPowerOfTwo(SourceImageData.SizeX) )
111   Вызывает checkSlow( FMath::IsPowerOfTwo(SourceImageData.SizeY) )
113   Записывает в X значение (int32)((uint32)X) & (SourceImageData.SizeX - 1)
114   Записывает в Y значение (int32)((uint32)Y) & (SourceImageData.SizeY - 1)
116 Иначе
116   Если (AddressMode == MGTAM_Clamp)
119     Записывает в X значение FMath::Clamp(X, 0, SourceImageData.SizeX - 1)
120     Записывает в Y значение FMath::Clamp(Y, 0, SourceImageData.SizeY - 1)
122   Иначе
122     Если (AddressMode == MGTAM_BorderBlack)
125       Если ((uint32)X >= (uint32)SourceImageData.SizeX || (uint32)Y >= (uint32)SourceImageData.SizeY)
128         Объявляет — static FLinearColor Black(0, 0, 0, 0);
129         Возвращает Black
132     Иначе
134       Вызывает check(0)
136 Возвращает SourceImageData.Access(X, Y)
```

<a id="sym-968581"></a>

## LookupSourceMip

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 141 · function

```
const FLinearColor & LookupSourceMip(const FLinearColor * Data,int32 Size,int32 X)
```

Границы Ctags · строки 141–170

```
143 Если (AddressMode == MGTAM_Wrap)
147   Вызывает checkSlow( FMath::IsPowerOfTwo(Size) )
149   Записывает в X значение (int32)((uint32)X) & (Size - 1)
151 Иначе
151   Если (AddressMode == MGTAM_Clamp)
154     Записывает в X значение FMath::Clamp(X, 0, Size - 1)
156   Иначе
156     Если (AddressMode == MGTAM_BorderBlack)
159       Если ((uint32)X >= (uint32)Size)
161         Объявляет — static FLinearColor Black(0, 0, 0, 0);
162         Возвращает Black
165     Иначе
167       Вызывает check(0)
169 Возвращает Data[X]
```

<a id="sym-968582"></a>

## FImageKernel2D::FImageKernel2D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 177 · function

```
FImageKernel2D::FImageKernel2D()
```

AST · строки 177–179

```
177 Инициализирует — :FilterTableSize(0)
178 Пустое тело функции.
```

<a id="sym-968583"></a>

## FImageKernel2D::BuildSeparatableGaussWithSharpen

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 184 · function

```
void FImageKernel2D::BuildSeparatableGaussWithSharpen(uint32 TableSize1D,float SharpenFactor=0.0f)
```

AST · строки 184–257

```
186 Если (TableSize1D > MaxKernelExtend)
188   Записывает в TableSize1D значение MaxKernelExtend
191 Объявляет — float* Table1D = KernelWeights1D;
192 Объявляет — float NegativeTable1D[MaxKernelExtend];
194 Записывает в FilterTableSize значение TableSize1D
196 Если (TableSize1D == 2)
201   Записывает в Table1D[0] значение Table1D[1] = 0.5f
202   Записывает в KernelWeights[0] значение KernelWeights[1] = KernelWeights[2] = KernelWeights[3] = 0.25f
203   Завершает вызов без значения
205 Иначе
205   Если (SharpenFactor < 0.0f)
211     Вызывает check( TableSize1D > 2 )
213     Вызывает BuildGaussian1D(Table1D, TableSize1D, 1.0f, -SharpenFactor)
214     Вызывает BuildFilterTable2DFrom1D(KernelWeights, Table1D, TableSize1D)
215     Завершает вызов без значения
217   Иначе
217     Если (TableSize1D == 4)
223       Вызывает BuildFilterTable1DBase(Table1D, TableSize1D, 1.0f + SharpenFactor)
224       Вызывает BuildFilterTable1DBase(NegativeTable1D, TableSize1D, -SharpenFactor)
225       Вызывает BlurFilterTable1D(NegativeTable1D, TableSize1D, 1)
227     Иначе
227       Если (TableSize1D == 6)
231         Вызывает BuildFilterTable1DBase(Table1D, TableSize1D, 1.0f + SharpenFactor)
232         Вызывает BuildFilterTable1DBase(NegativeTable1D, TableSize1D, -SharpenFactor)
233         Вызывает BlurFilterTable1D(NegativeTable1D, TableSize1D, 2)
235       Иначе
235         Если (TableSize1D == 8)
241           Записывает в SharpenFactor значение SharpenFactor * 2.0f
243           Вызывает BuildFilterTable1DBase(Table1D, TableSize1D, 1.0f + SharpenFactor)
245           Вызывает BlurFilterTable1D(Table1D, TableSize1D, 1)
246           Вызывает BuildFilterTable1DBase(NegativeTable1D, TableSize1D, -SharpenFactor)
247           Вызывает BlurFilterTable1D(NegativeTable1D, TableSize1D, 3)
249         Иначе
252           Вызывает check(0)
255 Вызывает AddFilterTable1D(Table1D, NegativeTable1D, TableSize1D)
256 Вызывает BuildFilterTable2DFrom1D(KernelWeights, Table1D, TableSize1D)
```

<a id="sym-968584"></a>

## FImageKernel2D::GetFilterTableSize

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 259 · function

```
uint32 FImageKernel2D::GetFilterTableSize() const
```

AST · строки 259–262

```
261 Возвращает FilterTableSize
```

<a id="sym-968585"></a>

## FImageKernel2D::Get1D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 264 · function

```
float FImageKernel2D::Get1D(uint32 X) const
```

AST · строки 264–268

```
266 Вызывает checkSlow(X < FilterTableSize)
267 Возвращает KernelWeights1D[X]
```

<a id="sym-968586"></a>

## FImageKernel2D::GetAt

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 270 · function

```
float FImageKernel2D::GetAt(uint32 X,uint32 Y) const
```

AST · строки 270–275

```
272 Вызывает checkSlow(X < FilterTableSize)
273 Вызывает checkSlow(Y < FilterTableSize)
274 Возвращает KernelWeights[X + Y * FilterTableSize]
```

<a id="sym-968587"></a>

## FImageKernel2D::NormalDistribution

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 279 · function

```
float FImageKernel2D::NormalDistribution(float X,float Variance)
```

AST · строки 279–283

```
281 Объявляет — const float StandardDeviation = FMath::Sqrt(Variance);
282 Возвращает FMath::Exp(-FMath::Square(X) / (2.0f * Variance)) / (StandardDeviation * FMath::Sqrt(2.0f * (float)PI))
```

<a id="sym-968588"></a>

## FImageKernel2D::BuildGaussian1D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 286 · function

```
void FImageKernel2D::BuildGaussian1D(float * InOutTable,uint32 TableSize,float Sum,float Variance)
```

AST · строки 286–302

```
288 Объявляет — float Center = (float)TableSize * 0.5f - 0.5f;
289 Объявляет — float CurrentSum = 0;
290 Цикл — for(uint32 i = 0; i < TableSize; ++i)
292   Объявляет — float Actual = NormalDistribution((float)i - Center, Variance);
293   Записывает в InOutTable[i] значение Actual
294   Обновляет CurrentSum операцией += с Actual
297 Объявляет — float InvSum = Sum / CurrentSum;
298 Цикл — for(uint32 i = 0; i < TableSize; ++i)
300   Обновляет InOutTable[i] операцией *= с InvSum
```

<a id="sym-968589"></a>

## FImageKernel2D::BuildFilterTable1DBase

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 305 · function

```
void FImageKernel2D::BuildFilterTable1DBase(float * InOutTable,uint32 TableSize,float Sum)
```

AST · строки 305–326

```
308 Вызывает check(TableSize % 2 == 0)
310 Объявляет — float Inner = 0.5f * Sum;
312 Объявляет — uint32 Center = TableSize / 2;
313 Цикл — for(uint32 x = 0; x < TableSize; ++x)
315   Если (x == Center || x == Center - 1)
318     Записывает в InOutTable[x] значение Inner
320   Иначе
323     Записывает в InOutTable[x] значение 0.0f
```

<a id="sym-968590"></a>

## FImageKernel2D::AddFilterTable1D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 329 · function

```
void FImageKernel2D::AddFilterTable1D(float * InOutTable,const float * InTable,uint32 TableSize)
```

AST · строки 329–335

```
331 Цикл — for(uint32 x = 0; x < TableSize; ++x)
333   Обновляет InOutTable[x] операцией += с InTable[x]
```

<a id="sym-968591"></a>

## FImageKernel2D::BlurFilterTable1D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 339 · function

```
void FImageKernel2D::BlurFilterTable1D(float * InOutTable,uint32 TableSize,uint32 Times)
```

AST · строки 339–369

```
341 Вызывает check(Times>0)
342 Вызывает check(TableSize<32)
344 Объявляет — float Intermediate[32];
346 Цикл — for(uint32 Pass = 0; Pass < Times; ++Pass)
348   Цикл — for(uint32 x = 0; x < TableSize; ++x)
350     Записывает в Intermediate[x] значение InOutTable[x]
353   Цикл — for(uint32 x = 0; x < TableSize; ++x)
355     Объявляет — float sum = Intermediate[x];
357     Если (x)
359       Обновляет sum операцией += с Intermediate[x-1]
361     Если (x < TableSize - 1)
363       Обновляет sum операцией += с Intermediate[x+1]
366     Записывает в InOutTable[x] значение sum / 3.0f
```

<a id="sym-968592"></a>

## FImageKernel2D::BuildFilterTable2DFrom1D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 371 · function

```
void FImageKernel2D::BuildFilterTable2DFrom1D(float * OutTable2D,float * InTable1D,uint32 TableSize)
```

AST · строки 371–380

```
373 Цикл — for(uint32 y = 0; y < TableSize; ++y)
375   Цикл — for(uint32 x = 0; x < TableSize; ++x)
377     Записывает в OutTable2D[x + y * TableSize] значение InTable1D[y] * InTable1D[x]
```

<a id="sym-968593"></a>

## DetermineScaledThreshold

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 391 · function

```
float DetermineScaledThreshold(float Threshold,float Scale)
```

AST · строки 391–446

```
393 Вызывает check(Threshold > 0.f && Scale > 0.f)
422 Объявляет — float ScaledThreshold = Threshold / Scale;
423 Объявляет — float SteppedDown = std::nextafter(ScaledThreshold, 0.f);
430 Если (SteppedDown * Scale >= Threshold)
433   Записывает в ScaledThreshold значение SteppedDown
435 Иначе
435   Если (ScaledThreshold * Scale < Threshold)
438     Записывает в ScaledThreshold значение std::nextafter(ScaledThreshold, 2.f * ScaledThreshold)
442 Вызывает check(ScaledThreshold * Scale >= Threshold)
443 Вызывает check(std::nextafter(ScaledThreshold, 0.f) * Scale < Threshold)
445 Возвращает ScaledThreshold
```

<a id="sym-968594"></a>

## ComputeAlphaCoverage

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 449 · function

```
FVector4f ComputeAlphaCoverage(const FVector4f Thresholds,const FVector4f Scales,const FImageView2D & SourceImageData)
```

AST · строки 449–548

```
451 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.ComputeAlphaCoverage)
453 Объявляет — FVector4f Coverage(0, 0, 0, 0);
455 Объявляет — int32 NumRowsEachJob;
456 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob,SourceImageData.SizeX,SourceImageData.SizeY);
458 Если ( Thresholds[0] == 0.f && Thresholds[1] == 0.f && Thresholds[2] == 0.f )
462   Вызывает check( Thresholds[3] != 0.f )
464   Объявляет — const float ThresholdScaled = DetermineScaledThreshold(Thresholds[3] , Scales[3]);
466   Объявляет — int64 CommonResult = 0;
467   Вызывает ParallelFor( TEXT("Texture.ComputeAlphaCoverage.PF"),NumJobs,1, [&](int32 Index) { int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, SourceImageData.SizeY); int32 LocalCoverage = 0; for (int32 y = StartIndex; y < EndIndex; ++y) { const FLinearColor * RowPixels = &SourceImageData.Access(0,y); for (int32 x = 0; x < SourceImageData.SizeX; ++x) { LocalCoverage += (RowPixels[x].A >= ThresholdScaled); } } FPlatformAtomics::InterlockedAdd(&CommonResult, LocalCoverage); }, EParallelForFlags::Unbalanced)
485   Записывает в Coverage[3] значение float(CommonResult) / float( (int64) SourceImageData.SizeX * SourceImageData.SizeY)
487   Вызывает UE_LOGF(LogTextureCompressor, VeryVerbose, "Thresholds = 000 %f Coverage = 000 %f", \ Thresholds[3], Coverage[3] )
490 Иначе
492   Объявляет — FVector4f ThresholdsScaled;
494   Цикл — for (int32 i = 0; i < 4; ++i)
497     Если (Thresholds[i] == 0)
500       Записывает в ThresholdsScaled[i] значение FLT_MAX
502     Иначе
504       Вызывает check( Scales[i] != 0.f )
505       Записывает в ThresholdsScaled[i] значение DetermineScaledThreshold( Thresholds[i] , Scales[i] )
509   Объявляет — int64 CommonResults[4] = { 0, 0, 0, 0 };
510   Вызывает ParallelFor( TEXT("Texture.ComputeAlphaCoverage.PF"),NumJobs,1, [&](int32 Index) { int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, SourceImageData.SizeY); int32 LocalCoverage[4] = { 0, 0, 0, 0 }; for (int32 y = StartIndex; y < EndIndex; ++y) { const FLinearColor * RowPixels = &SourceImageData.Access(0,y); for (int32 x = 0; x < SourceImageData.SizeX; ++x) { const FLinearColor & PixelValue = RowPixels[x]; // Calculate coverage for each channel for (int32 i = 0; i < 4; ++i) { LocalCoverage[i] += ( PixelValue.Component(i) >= ThresholdsScaled[i] ); } } } for (int32 i = 0; i < 4; ++i) { FPlatformAtomics::InterlockedAdd(&CommonResults[i], LocalCoverage[i]); } }, EParallelForFlags::Unbalanced)
537   Цикл — for (int32 i = 0; i < 4; ++i)
539     Записывает в Coverage[i] значение float(CommonResults[i]) / float((int64) SourceImageData.SizeX * SourceImageData.SizeY)
542   Вызывает UE_LOGF(LogTextureCompressor, VeryVerbose, "Thresholds = %f %f %f %f Coverage = %f %f %f %f", \ Thresholds[0], Thresholds[1], Thresholds[2], Thresholds[3], \ Coverage[0], Coverage[1], Coverage[2], Coverage[3] )
547 Возвращает Coverage
```

<a id="sym-968595"></a>

## ComputeAlphaCoverage::__anonceceff060102

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 468 · function

```
ComputeAlphaCoverage::__anonceceff060102(int32 Index)
```

Лямбда AST · строки 468–483

```
467 Захват лямбды — [&]
469 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
470 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, SourceImageData.SizeY);
471 Объявляет — int32 LocalCoverage = 0;
472 Цикл — for (int32 y = StartIndex; y < EndIndex; ++y)
474   Объявляет — const FLinearColor * RowPixels = &SourceImageData.Access(0,y);
476   Цикл — for (int32 x = 0; x < SourceImageData.SizeX; ++x)
478     Обновляет LocalCoverage операцией += с (RowPixels[x].A >= ThresholdScaled)
482 Вызывает FPlatformAtomics::InterlockedAdd(&CommonResult, LocalCoverage)
```

<a id="sym-968596"></a>

## ComputeAlphaCoverage::__anonceceff060202

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 511 · function

```
ComputeAlphaCoverage::__anonceceff060202(int32 Index)
```

Лямбда AST · строки 511–535

```
510 Захват лямбды — [&]
512 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
513 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, SourceImageData.SizeY);
514 Объявляет — int32 LocalCoverage[4] = { 0, 0, 0, 0 };
515 Цикл — for (int32 y = StartIndex; y < EndIndex; ++y)
517   Объявляет — const FLinearColor * RowPixels = &SourceImageData.Access(0,y);
519   Цикл — for (int32 x = 0; x < SourceImageData.SizeX; ++x)
521     Объявляет — const FLinearColor & PixelValue = RowPixels[x];
524     Цикл — for (int32 i = 0; i < 4; ++i)
526       Обновляет LocalCoverage[i] операцией += с ( PixelValue.Component(i) >= ThresholdsScaled[i] )
531 Цикл — for (int32 i = 0; i < 4; ++i)
533   Вызывает FPlatformAtomics::InterlockedAdd(&CommonResults[i], LocalCoverage[i])
```

<a id="sym-968597"></a>

## ComputeAlphaScale

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 550 · function

```
FVector4f ComputeAlphaScale(const FVector4f Coverages,const FVector4f AlphaThresholds,const FImageView2D & SourceImageData)
```

AST · строки 550–604

```
552 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.ComputeAlphaScale)
561 Объявляет — FVector4f MinAlphaScales (0, 0, 0, 0);
562 Объявляет — FVector4f MaxAlphaScales (4, 4, 4, 4);
563 Объявляет — FVector4f AlphaScales (1, 1, 1, 1);
567 Цикл — for (int32 i = 0; i < 8; ++i)
569   Объявляет — FVector4f ComputedCoverages = ComputeAlphaCoverage(AlphaThresholds, AlphaScales, SourceImageData);
571   Вызывает UE_LOGF(LogTextureCompressor, VeryVerbose, "Tried AlphaScale = %f ComputedCoverage = %f Goal = %f", AlphaScales[3], ComputedCoverages[3], Coverages[3] )
573   Цикл — for (int32 j = 0; j < 4; ++j)
575     Если (AlphaThresholds[j] == 0 || fabsf(ComputedCoverages[j] - Coverages[j]) < KINDA_SMALL_NUMBER)
577       Переходит к следующей итерации — continue;
580     Если (ComputedCoverages[j] < Coverages[j])
582       Записывает в MinAlphaScales[j] значение AlphaScales[j]
584     Иначе
584       Если (ComputedCoverages[j] > Coverages[j])
586         Записывает в MaxAlphaScales[j] значение AlphaScales[j]
591     Записывает в AlphaScales[j] значение (MinAlphaScales[j] + MaxAlphaScales[j]) * 0.5f
595   Если (ComputedCoverages.Equals(Coverages))
597     Выходит из ближайшего цикла или switch — break;
601 Вызывает UE_LOGF(LogTextureCompressor, VeryVerbose, "Final AlphaScales = %f %f %f %f", AlphaScales[0], AlphaScales[1], AlphaScales[2], AlphaScales[3] )
603 Возвращает AlphaScales
```

<a id="sym-968598"></a>

## GenerateMip2x2Simple

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 607 · function

```
void GenerateMip2x2Simple(const FImageView2D & SourceImageData,FImageView2D & DestImageData)
```

AST · строки 607–640

```
611 Объявляет — int32 NumRowsEachJob;
612 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob,DestImageData.SizeX,DestImageData.SizeY);
614 Вызывает ParallelFor( TEXT("Texture.GenerateMip2x2Simple.PF"),NumJobs,1, [&](int32 Index) { int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY); for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY) { float* DestRow = &DestImageData.Access(0, DestY).Component(0); const float* SourceRow0 = &SourceImageData.Access(0, 2*DestY).Component(0); const float* SourceRow1 = &SourceImageData.Access(0, 2*DestY+1).Component(0); const VectorRegister4Float Mul = VectorSetFloat1(0.25f); for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++) { VectorRegister4Float A = VectorLoad(&SourceRow0[0]); VectorRegister4Float B = VectorLoad(&SourceRow0[4]); VectorRegister4Float C = VectorLoad(&SourceRow1[0]); VectorRegister4Float D = VectorLoad(&SourceRow1[4]); VectorRegister4Float Sum = VectorAdd(VectorAdd(VectorAdd(A, B), C), D); VectorRegister4Float Avg = VectorMultiply(Sum, Mul); VectorStore(Avg, &DestRow[0]); SourceRow0 += 8; SourceRow1 += 8; DestRow += 4; } } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968599"></a>

## GenerateMip2x2Simple::__anonceceff060302

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 615 · function

```
GenerateMip2x2Simple::__anonceceff060302(int32 Index)
```

Лямбда AST · строки 615–639

```
614 Захват лямбды — [&]
616 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
617 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY);
618 Цикл — for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY)
620   Объявляет — float* DestRow = &DestImageData.Access(0, DestY).Component(0);
621   Объявляет — const float* SourceRow0 = &SourceImageData.Access(0, 2*DestY).Component(0);
622   Объявляет — const float* SourceRow1 = &SourceImageData.Access(0, 2*DestY+1).Component(0);
624   Объявляет — const VectorRegister4Float Mul = VectorSetFloat1(0.25f);
625   Цикл — for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++)
627     Объявляет — VectorRegister4Float A = VectorLoad(&SourceRow0[0]);
628     Объявляет — VectorRegister4Float B = VectorLoad(&SourceRow0[4]);
629     Объявляет — VectorRegister4Float C = VectorLoad(&SourceRow1[0]);
630     Объявляет — VectorRegister4Float D = VectorLoad(&SourceRow1[4]);
631     Объявляет — VectorRegister4Float Sum = VectorAdd(VectorAdd(VectorAdd(A, B), C), D);
632     Объявляет — VectorRegister4Float Avg = VectorMultiply(Sum, Mul);
633     Вызывает VectorStore(Avg, &DestRow[0])
634     Обновляет SourceRow0 операцией += с 8
635     Обновляет SourceRow1 операцией += с 8
636     Обновляет DestRow операцией += с 4
```

<a id="sym-968600"></a>

## GenerateMipUnfiltered

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 643 · function

```
void GenerateMipUnfiltered(const FImageView2D & SourceImageData,FImageView2D & DestImageData,FVector4f AlphaScale,uint32 ScaleFactor)
```

AST · строки 643–670

```
645 Объявляет — int32 NumRowsEachJob;
646 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob, DestImageData.SizeX, DestImageData.SizeY);
648 Вызывает ParallelFor(TEXT("Texture.GenerateMipUnfiltered.PF"), NumJobs, 1, [&](int32 Index) { VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]); int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY); for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY) { for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++) { const int32 SourceX = DestX * ScaleFactor; const int32 SourceY = DestY * ScaleFactor; const FLinearColor& Sample = LookupSourceMip<AddressMode>(SourceImageData, SourceX, SourceY); VectorRegister4Float FilteredColor = VectorLoad(&Sample.Component(0)); // Apply computed alpha scales to each channel FilteredColor = VectorMultiply(FilteredColor, AlphaScaleV); // Set the destination pixel. VectorStore(FilteredColor, &DestImageData.Access(DestX, DestY).Component(0)); } } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968601"></a>

## GenerateMipUnfiltered::__anonceceff060402

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 649 · function

```
GenerateMipUnfiltered::__anonceceff060402(int32 Index)
```

Лямбда AST · строки 649–669

```
648 Захват лямбды — [&]
650 Объявляет — VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]);
651 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
652 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY);
653 Цикл — for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY)
655   Цикл — for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++)
657     Объявляет — const int32 SourceX = DestX * ScaleFactor;
658     Объявляет — const int32 SourceY = DestY * ScaleFactor;
659     Объявляет — const FLinearColor& Sample = LookupSourceMip<AddressMode>(SourceImageData, SourceX, SourceY);
660     Объявляет — VectorRegister4Float FilteredColor = VectorLoad(&Sample.Component(0));
663     Записывает в FilteredColor значение VectorMultiply(FilteredColor, AlphaScaleV)
666     Вызывает VectorStore(FilteredColor, &DestImageData.Access(DestX, DestY).Component(0))
```

<a id="sym-968602"></a>

## GenerateMip2x2

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 673 · function

```
void GenerateMip2x2(const FImageView2D & SourceImageData,FImageView2D & DestImageData,FVector4f AlphaScale,uint32 ScaleFactor)
```

AST · строки 673–705

```
675 Объявляет — int32 NumRowsEachJob;
676 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob, DestImageData.SizeX, DestImageData.SizeY);
678 Вызывает ParallelFor(TEXT("Texture.GenerateMip2x2.PF"), NumJobs, 1, [&](int32 Index) { VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]); int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY); for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY) { for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++) { const int32 SourceX = DestX * ScaleFactor; const int32 SourceY = DestY * ScaleFactor; VectorRegister4Float A = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 0).Component(0)); VectorRegister4Float B = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 0).Component(0)); VectorRegister4Float C = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 1).Component(0)); VectorRegister4Float D = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 1).Component(0)); VectorRegister4Float FilteredColor = VectorAdd(VectorAdd(VectorAdd(A, B), C), D); FilteredColor = VectorMultiply(FilteredColor, VectorSetFloat1(0.25f)); // Apply computed alpha scales to each channel FilteredColor = VectorMultiply(FilteredColor, AlphaScaleV); // Set the destination pixel. VectorStore(FilteredColor, &DestImageData.Access(DestX, DestY).Component(0)); } } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968603"></a>

## GenerateMip2x2::__anonceceff060502

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 679 · function

```
GenerateMip2x2::__anonceceff060502(int32 Index)
```

Лямбда AST · строки 679–704

```
678 Захват лямбды — [&]
680 Объявляет — VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]);
681 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
682 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY);
683 Цикл — for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY)
685   Цикл — for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++)
687     Объявляет — const int32 SourceX = DestX * ScaleFactor;
688     Объявляет — const int32 SourceY = DestY * ScaleFactor;
690     Объявляет — VectorRegister4Float A = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 0).Component(0));
691     Объявляет — VectorRegister4Float B = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 0).Component(0));
692     Объявляет — VectorRegister4Float C = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 1).Component(0));
693     Объявляет — VectorRegister4Float D = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 1).Component(0));
694     Объявляет — VectorRegister4Float FilteredColor = VectorAdd(VectorAdd(VectorAdd(A, B), C), D);
695     Записывает в FilteredColor значение VectorMultiply(FilteredColor, VectorSetFloat1(0.25f))
698     Записывает в FilteredColor значение VectorMultiply(FilteredColor, AlphaScaleV)
701     Вызывает VectorStore(FilteredColor, &DestImageData.Access(DestX, DestY).Component(0))
```

<a id="sym-968604"></a>

## AllocateTempForMips

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 707 · function

```
void AllocateTempForMips(TArray64<FLinearColor> & TempData,int32 SourceSizeX,int32 SourceSizeY,int32 DestSizeX,int32 DestSizeY,bool bDoScaleMipsForAlphaCoverage,const FImageKernel2D & Kernel,uint32 ScaleFactor,bool bSharpenWithoutColorShift,bool bUnfiltered,bool bUseNewMipFilter)
```

AST · строки 707–760

```
720 Если (!bUseNewMipFilter)
723   Завершает вызов без значения
726 Объявляет — int32 KernelFilterTableSize = (int32)Kernel.GetFilterTableSize();
728 Если (KernelFilterTableSize == 2 && ScaleFactor == 2 && DestSizeX * 2 == SourceSizeX && DestSizeY * 2 == SourceSizeY && !bDoScaleMipsForAlphaCoverage && !bUnfiltered)
736   Завершает вызов без значения
739 Если (bUnfiltered)
742   Завершает вызов без значения
745 Если (KernelFilterTableSize == 2)
748   Завершает вызов без значения
751 Объявляет — int32 NumRowsEachJob;
752 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob, DestSizeX, DestSizeY);
756 Объявляет — int64 SizeInBytes = (sizeof(FLinearColor) * SourceSizeX + PLATFORM_CACHE_LINE_SIZE) * NumJobs;
758 Объявляет — int64 ElementCount = FMath::DivideAndRoundUp<int64>(SizeInBytes, sizeof(FLinearColor));
759 Вызывает TempData.AddUninitialized(ElementCount)
```

<a id="sym-968605"></a>

## GenerateMipSharpened

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 763 · function

```
void GenerateMipSharpened(const FImageView2D & SourceImageData,FImageView2D & DestImageData,const FImageKernel2D & Kernel,FVector4f AlphaScale,uint32 ScaleFactor)
```

AST · строки 763–852

```
770 Объявляет — int32 NumRowsEachJob;
771 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob, DestImageData.SizeX, DestImageData.SizeY);
773 Вызывает ParallelFor(TEXT("Texture.GenerateMipSharpened.PF"), NumJobs, 1, [&](int32 Index) { // In case kernel size is passed as template argument use it as constant // This will allow compiler to unroll inner loops below const int32 KernelFilterTableSize = KernelSize ? KernelSize : (int32)Kernel.GetFilterTableSize(); // if KernelFilterTableSize is odd, centered in-place filter can be applied // KernelFilterTableSize should be even for standard down-sampling const int32 KernelCenter = (KernelFilterTableSize - 1) / 2; VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]); int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY); for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY) { for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++) { const int32 SourceX = DestX * ScaleFactor; const int32 SourceY = DestY * ScaleFactor; VectorRegister4Float Color = VectorZeroFloat(); for (int32 KernelY = 0; KernelY < KernelFilterTableSize; ++KernelY) { for (int32 KernelX = 0; KernelX < KernelFilterTableSize; ++KernelX) { const FLinearColor& Sample = LookupSourceMip<AddressMode>(SourceImageData, SourceX + KernelX - KernelCenter, SourceY + KernelY - KernelCenter); VectorRegister4Float Weight = VectorSetFloat1(Kernel.GetAt(KernelX, KernelY)); VectorRegister4Float WeightSample = VectorMultiply(Weight, VectorLoad(&Sample.Component(0))); Color = VectorAdd(Color, WeightSample); } } // This condition will be optimized away because it is constant template argument if (bSharpenWithoutColorShift) { VectorRegister4Float SharpenedColor = Color; // Luminace weights from FLinearColor::GetLuminance() function VectorRegister4Float LuminanceWeights = MakeVectorRegisterFloat(0.3f, 0.59f, 0.11f, 0.f); VectorRegister4Float NewLuminance = VectorDot3(SharpenedColor, LuminanceWeights); // simple 2x2 kernel to compute the color VectorRegister4Float A = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 0).Component(0)); VectorRegister4Float B = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 0).Component(0)); VectorRegister4Float C = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 1).Component(0)); VectorRegister4Float D = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 1).Component(0)); VectorRegister4Float FilteredColor = VectorAdd(VectorAdd(VectorAdd(A, B), C), D); FilteredColor = VectorMultiply(FilteredColor, VectorSetFloat1(0.25f)); VectorRegister4Float OldLuminance = VectorDot3(FilteredColor, LuminanceWeights); // if (OldLuminance > 0.001f) FilteredColor.RGB *= NewLuminance / OldLuminance; VectorRegister4Float CompareMask = VectorCompareGT(OldLuminance, VectorSetFloat1(0.001f)); VectorRegister4Float Temp = VectorMultiply(FilteredColor, VectorDivide(NewLuminance, OldLuminance)); FilteredColor = VectorSelect(CompareMask, Temp, FilteredColor); // FilteredColor.A = SharpenedColor.A VectorRegister4Float AlphaMask = MakeVectorRegisterFloatMask(0, 0, 0, 0xffffffff); FilteredColor = VectorSelect(AlphaMask, SharpenedColor, FilteredColor); // Apply computed alpha scales to each channel FilteredColor = VectorMultiply(FilteredColor, AlphaScaleV); // Set the destination pixel. VectorStore(FilteredColor, &DestImageData.Access(DestX, DestY).Component(0)); } else { // Apply computed alpha scales to each channel Color = VectorMultiply(Color, AlphaScaleV); // Set the destination pixel. VectorStore(Color, &DestImageData.Access(DestX, DestY).Component(0)); } } } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968606"></a>

## GenerateMipSharpened::__anonceceff060602

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 774 · function

```
GenerateMipSharpened::__anonceceff060602(int32 Index)
```

Лямбда AST · строки 774–851

```
773 Захват лямбды — [&]
777 Объявляет — const int32 KernelFilterTableSize = KernelSize ? KernelSize : (int32)Kernel.GetFilterTableSize();
781 Объявляет — const int32 KernelCenter = (KernelFilterTableSize - 1) / 2;
783 Объявляет — VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]);
785 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
786 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY);
788 Цикл — for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY)
790   Цикл — for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++)
792     Объявляет — const int32 SourceX = DestX * ScaleFactor;
793     Объявляет — const int32 SourceY = DestY * ScaleFactor;
795     Объявляет — VectorRegister4Float Color = VectorZeroFloat();
796     Цикл — for (int32 KernelY = 0; KernelY < KernelFilterTableSize; ++KernelY)
798       Цикл — for (int32 KernelX = 0; KernelX < KernelFilterTableSize; ++KernelX)
800         Объявляет — const FLinearColor& Sample = LookupSourceMip<AddressMode>(SourceImageData, SourceX + KernelX - KernelCenter, SourceY + KernelY - KernelCenter);
801         Объявляет — VectorRegister4Float Weight = VectorSetFloat1(Kernel.GetAt(KernelX, KernelY));
802         Объявляет — VectorRegister4Float WeightSample = VectorMultiply(Weight, VectorLoad(&Sample.Component(0)));
803         Записывает в Color значение VectorAdd(Color, WeightSample)
808     Если (bSharpenWithoutColorShift)
810       Объявляет — VectorRegister4Float SharpenedColor = Color;
813       Объявляет — VectorRegister4Float LuminanceWeights = MakeVectorRegisterFloat(0.3f, 0.59f, 0.11f, 0.f);
814       Объявляет — VectorRegister4Float NewLuminance = VectorDot3(SharpenedColor, LuminanceWeights);
817       Объявляет — VectorRegister4Float A = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 0).Component(0));
818       Объявляет — VectorRegister4Float B = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 0).Component(0));
819       Объявляет — VectorRegister4Float C = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 0, SourceY + 1).Component(0));
820       Объявляет — VectorRegister4Float D = VectorLoad(&LookupSourceMip<AddressMode>(SourceImageData, SourceX + 1, SourceY + 1).Component(0));
821       Объявляет — VectorRegister4Float FilteredColor = VectorAdd(VectorAdd(VectorAdd(A, B), C), D);
822       Записывает в FilteredColor значение VectorMultiply(FilteredColor, VectorSetFloat1(0.25f))
824       Объявляет — VectorRegister4Float OldLuminance = VectorDot3(FilteredColor, LuminanceWeights);
827       Объявляет — VectorRegister4Float CompareMask = VectorCompareGT(OldLuminance, VectorSetFloat1(0.001f));
828       Объявляет — VectorRegister4Float Temp = VectorMultiply(FilteredColor, VectorDivide(NewLuminance, OldLuminance));
829       Записывает в FilteredColor значение VectorSelect(CompareMask, Temp, FilteredColor)
832       Объявляет — VectorRegister4Float AlphaMask = MakeVectorRegisterFloatMask(0, 0, 0, 0xffffffff);
833       Записывает в FilteredColor значение VectorSelect(AlphaMask, SharpenedColor, FilteredColor)
836       Записывает в FilteredColor значение VectorMultiply(FilteredColor, AlphaScaleV)
839       Вызывает VectorStore(FilteredColor, &DestImageData.Access(DestX, DestY).Component(0))
841     Иначе
844       Записывает в Color значение VectorMultiply(Color, AlphaScaleV)
847       Вызывает VectorStore(Color, &DestImageData.Access(DestX, DestY).Component(0))
```

<a id="sym-968607"></a>

## GenerateMipSharpenedSeparable

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 855 · function

```
void GenerateMipSharpenedSeparable(const FImageView2D & SourceImageData,TArray64<FLinearColor> & TempData,FImageView2D & DestImageData,const FImageKernel2D & Kernel,FVector4f AlphaScale,uint32 ScaleFactor)
```

AST · строки 855–924

```
863 Объявляет — int32 NumRowsEachJob;
864 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob, DestImageData.SizeX, DestImageData.SizeY);
868 Вызывает check(TempData.Num() >= SourceImageData.SizeX * NumJobs)
870 Вызывает ParallelFor(TEXT("Texture.GenerateMipSharpenedSeparable.PF"), NumJobs, 1, [&](int32 Index) { // In case kernel size is passed as template argument use it as constant // This will allow compiler to unroll inner loops below const int32 KernelFilterTableSize = KernelSize ? KernelSize : (int32)Kernel.GetFilterTableSize(); // if KernelFilterTableSize is odd, centered in-place filter can be applied // KernelFilterTableSize should be even for standard down-sampling const int32 KernelCenter = (KernelFilterTableSize - 1) / 2; VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]); int32 StartIndex = Index * NumRowsEachJob; int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY); FLinearColor* Temp = &TempData[Index * (TempData.Num() / NumJobs)]; for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY) { const int32 SourceY = DestY * ScaleFactor; for (int32 SourceX = 0; SourceX < SourceImageData.SizeX; SourceX++) { VectorRegister4Float Color = VectorZeroFloat(); for (int32 KernelY = 0; KernelY < KernelFilterTableSize; ++KernelY) { const FLinearColor& Sample = LookupSourceMip<AddressMode>(SourceImageData, SourceX, SourceY + KernelY - KernelCenter); VectorRegister4Float Weight = VectorSetFloat1(Kernel.Get1D(KernelY)); VectorRegister4Float WeightSample = VectorMultiply(Weight, VectorLoad(&Sample.Component(0))); Color = VectorAdd(Color, WeightSample); } VectorStore(Color, &Temp[SourceX].Component(0)); } for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++) { const int32 SourceX = DestX * ScaleFactor; VectorRegister4Float Color = VectorZeroFloat(); for (int32 KernelX = 0; KernelX < KernelFilterTableSize; ++KernelX) { const FLinearColor& Sample = LookupSourceMip<AddressMode>(Temp, SourceImageData.SizeX, SourceX + KernelX - KernelCenter); VectorRegister4Float Weight = VectorSetFloat1(Kernel.Get1D(KernelX)); VectorRegister4Float WeightSample = VectorMultiply(Weight, VectorLoad(&Sample.Component(0))); Color = VectorAdd(Color, WeightSample); } // Apply computed alpha scales to each channel Color = VectorMultiply(Color, AlphaScaleV); // Set the destination pixel. VectorStore(Color, &DestImageData.Access(DestX, DestY).Component(0)); } } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968608"></a>

## GenerateMipSharpenedSeparable::__anonceceff060702

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 871 · function

```
GenerateMipSharpenedSeparable::__anonceceff060702(int32 Index)
```

Лямбда AST · строки 871–923

```
870 Захват лямбды — [&]
874 Объявляет — const int32 KernelFilterTableSize = KernelSize ? KernelSize : (int32)Kernel.GetFilterTableSize();
878 Объявляет — const int32 KernelCenter = (KernelFilterTableSize - 1) / 2;
880 Объявляет — VectorRegister4Float AlphaScaleV = VectorLoad(&AlphaScale[0]);
882 Объявляет — int32 StartIndex = Index * NumRowsEachJob;
883 Объявляет — int32 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, DestImageData.SizeY);
885 Объявляет — FLinearColor* Temp = &TempData[Index * (TempData.Num() / NumJobs)];
886 Цикл — for (int32 DestY = StartIndex; DestY < EndIndex; ++DestY)
888   Объявляет — const int32 SourceY = DestY * ScaleFactor;
890   Цикл — for (int32 SourceX = 0; SourceX < SourceImageData.SizeX; SourceX++)
892     Объявляет — VectorRegister4Float Color = VectorZeroFloat();
893     Цикл — for (int32 KernelY = 0; KernelY < KernelFilterTableSize; ++KernelY)
895       Объявляет — const FLinearColor& Sample = LookupSourceMip<AddressMode>(SourceImageData, SourceX, SourceY + KernelY - KernelCenter);
896       Объявляет — VectorRegister4Float Weight = VectorSetFloat1(Kernel.Get1D(KernelY));
897       Объявляет — VectorRegister4Float WeightSample = VectorMultiply(Weight, VectorLoad(&Sample.Component(0)));
898       Записывает в Color значение VectorAdd(Color, WeightSample)
900     Вызывает VectorStore(Color, &Temp[SourceX].Component(0))
903   Цикл — for (int32 DestX = 0; DestX < DestImageData.SizeX; DestX++)
905     Объявляет — const int32 SourceX = DestX * ScaleFactor;
907     Объявляет — VectorRegister4Float Color = VectorZeroFloat();
908     Цикл — for (int32 KernelX = 0; KernelX < KernelFilterTableSize; ++KernelX)
910       Объявляет — const FLinearColor& Sample = LookupSourceMip<AddressMode>(Temp, SourceImageData.SizeX, SourceX + KernelX - KernelCenter);
911       Объявляет — VectorRegister4Float Weight = VectorSetFloat1(Kernel.Get1D(KernelX));
912       Объявляет — VectorRegister4Float WeightSample = VectorMultiply(Weight, VectorLoad(&Sample.Component(0)));
913       Записывает в Color значение VectorAdd(Color, WeightSample)
917     Записывает в Color значение VectorMultiply(Color, AlphaScaleV)
920     Вызывает VectorStore(Color, &DestImageData.Access(DestX, DestY).Component(0))
```

<a id="sym-968609"></a>

## GenerateSharpenedMipB8G8R8A8Templ

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 938 · function

```
void GenerateSharpenedMipB8G8R8A8Templ(const FImageView2D & SourceImageData,TArray64<FLinearColor> & TempData,FImageView2D & DestImageData,bool bDoScaleMipsForAlphaCoverage,const FVector4f AlphaCoverages,const FVector4f AlphaThresholds,const FImageKernel2D & Kernel,uint32 ScaleFactor,bool bSharpenWithoutColorShift,bool bUnfiltered,bool bUseNewMipFilter)
```

AST · строки 938–1031

```
951 Вызывает check( ScaleFactor == 1 || ScaleFactor == 2 )
952 Вызывает check( (SourceImageData.SizeX/ScaleFactor) == DestImageData.SizeX || DestImageData.SizeX == 1 )
953 Вызывает check( (SourceImageData.SizeY/ScaleFactor) == DestImageData.SizeY || DestImageData.SizeY == 1 )
955 Объявляет — int32 KernelFilterTableSize = (int32) Kernel.GetFilterTableSize();
957 Вызывает checkf( KernelFilterTableSize >= 2, TEXT("Kernel table size %d, expected at least 2!"), KernelFilterTableSize)
958 Если ( KernelFilterTableSize == 2 )
961   Вызывает check( Kernel.GetAt(0,0) == 0.25f )
965 Если ( KernelFilterTableSize == 2 && ScaleFactor == 2 && DestImageData.SizeX*2 == SourceImageData.SizeX && DestImageData.SizeY*2 == SourceImageData.SizeY && ! bDoScaleMipsForAlphaCoverage && ! bUnfiltered )
973   Вызывает GenerateMip2x2Simple(SourceImageData,DestImageData)
974   Завершает вызов без значения
977 Объявляет — FVector4f AlphaScale(1, 1, 1, 1);
978 Если (bDoScaleMipsForAlphaCoverage)
980   Записывает в AlphaScale значение ComputeAlphaScale(AlphaCoverages, AlphaThresholds, SourceImageData)
983 Если (bUnfiltered)
985   Вызывает GenerateMipUnfiltered<AddressMode>(SourceImageData, DestImageData, AlphaScale, ScaleFactor)
986   Завершает вызов без значения
989 Если (KernelFilterTableSize == 2)
991   Вызывает GenerateMip2x2<AddressMode>(SourceImageData, DestImageData, AlphaScale, ScaleFactor)
992   Завершает вызов без значения
995 Если (bUseNewMipFilter)
997   Если (KernelFilterTableSize == 8)
999     Вызывает GenerateMipSharpenedSeparable<AddressMode, 8>(SourceImageData, TempData, DestImageData, Kernel, AlphaScale, ScaleFactor)
1001   Иначе
1003     Вызывает GenerateMipSharpenedSeparable<AddressMode>(SourceImageData, TempData, DestImageData, Kernel, AlphaScale, ScaleFactor)
1006 Иначе
1008   Если (bSharpenWithoutColorShift)
1010     Если (KernelFilterTableSize == 8)
1012       Вызывает GenerateMipSharpened<AddressMode, true, 8>(SourceImageData, DestImageData, Kernel, AlphaScale, ScaleFactor)
1014     Иначе
1016       Вызывает GenerateMipSharpened<AddressMode, true>(SourceImageData, DestImageData, Kernel, AlphaScale, ScaleFactor)
1019   Иначе
1021     Если (KernelFilterTableSize == 8)
1023       Вызывает GenerateMipSharpened<AddressMode, false, 8>(SourceImageData, DestImageData, Kernel, AlphaScale, ScaleFactor)
1025     Иначе
1027       Вызывает GenerateMipSharpened<AddressMode, false>(SourceImageData, DestImageData, Kernel, AlphaScale, ScaleFactor)
```

<a id="sym-968610"></a>

## GenerateMipBorder

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1033 · prototype

```
void GenerateMipBorder(const FImageView2D & SrcImageData,FImageView2D & DestImageData)
```

[Разбор связанной реализации](symbols-0969.md#sym-968612)

<a id="sym-968611"></a>

## GenerateSharpenedMipB8G8R8A8

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1040 · function

```
void GenerateSharpenedMipB8G8R8A8(const FImageView2D & SourceImageData,const FImageView2D & SourceImageData2,TArray64<FLinearColor> & TempData,FImageView2D & DestImageData,EMipGenAddressMode AddressMode,bool bDoScaleMipsForAlphaCoverage,FVector4f AlphaCoverages,FVector4f AlphaThresholds,const FImageKernel2D & Kernel,uint32 ScaleFactor,bool bSharpenWithoutColorShift,bool bUnfiltered,bool bUseNewMipFilter,bool bReDrawBorder=false)
```

AST · строки 1040–1107

```
1057 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateSharpenedMip)
1059 Выбор ветви — switch(AddressMode)
1061   Ветка MGTAM_Wrap
1062     Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_Wrap>(SourceImageData, TempData, DestImageData, bDoScaleMipsForAlphaCoverage, AlphaCoverages, AlphaThresholds, Kernel, ScaleFactor, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1063     Выходит из ближайшего цикла или switch — break;
1064   Ветка MGTAM_Clamp
1065     Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_Clamp>(SourceImageData, TempData, DestImageData, bDoScaleMipsForAlphaCoverage, AlphaCoverages, AlphaThresholds, Kernel, ScaleFactor, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1066     Выходит из ближайшего цикла или switch — break;
1067   Ветка MGTAM_BorderBlack
1068     Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_BorderBlack>(SourceImageData, TempData, DestImageData, bDoScaleMipsForAlphaCoverage, AlphaCoverages, AlphaThresholds, Kernel, ScaleFactor, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1069     Выходит из ближайшего цикла или switch — break;
1070   Ветка default
1071     Вызывает check(0)
1075 Если (SourceImageData2.IsValid() && !bUnfiltered)
1077   Объявляет — FImage Temp(DestImageData.SizeX, DestImageData.SizeY, 1, ERawImageFormat::RGBA32F);
1078   Объявляет — FImageView2D TempImageData (Temp, 0);
1080   Выбор ветви — switch(AddressMode)
1082     Ветка MGTAM_Wrap
1083       Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_Wrap>(SourceImageData2, TempData, TempImageData, bDoScaleMipsForAlphaCoverage, AlphaCoverages, AlphaThresholds, Kernel, ScaleFactor, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1084       Выходит из ближайшего цикла или switch — break;
1085     Ветка MGTAM_Clamp
1086       Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_Clamp>(SourceImageData2, TempData, TempImageData, bDoScaleMipsForAlphaCoverage, AlphaCoverages, AlphaThresholds, Kernel, ScaleFactor, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1087       Выходит из ближайшего цикла или switch — break;
1088     Ветка MGTAM_BorderBlack
1089       Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_BorderBlack>(SourceImageData2, TempData, TempImageData, bDoScaleMipsForAlphaCoverage, AlphaCoverages, AlphaThresholds, Kernel, ScaleFactor, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1090       Выходит из ближайшего цикла или switch — break;
1091     Ветка default
1092       Вызывает check(0)
1095   Объявляет — const int32 NumColors = DestImageData.SizeX * DestImageData.SizeY;
1096   Цикл — for (int32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
1098     Записывает в DestImageData.SliceColors[ColorIndex] значение (DestImageData.SliceColors[ColorIndex] + TempImageData.SliceColors[ColorIndex]) * 0.5f
1103 Если ( bReDrawBorder )
1105   Вызывает GenerateMipBorder( SourceImageData, DestImageData )
```

<a id="sym-968612"></a>

## GenerateMipBorder

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1110 · function

```
void GenerateMipBorder(const FImageView2D & SrcImageData,FImageView2D & DestImageData)
```

AST · строки 1110–1177

```
1115 Вызывает check( (SrcImageData.SizeX/2) == DestImageData.SizeX || DestImageData.SizeX == 1 )
1116 Вызывает check( (SrcImageData.SizeY/2) == DestImageData.SizeY || DestImageData.SizeY == 1 )
1119 Объявляет — bool bIsPow2 = FMath::IsPowerOfTwo(SrcImageData.SizeX) && FMath::IsPowerOfTwo(SrcImageData.SizeY);
1121 Цикл — for ( int32 DestY = 0; DestY < DestImageData.SizeY; DestY++ )
1123   Цикл — for ( int32 DestX = 0; DestX < DestImageData.SizeX; )
1125     Объявляет — FLinearColor FilteredColor(0, 0, 0, 0);
1127     Объявляет — float WeightSum = 0.0f;
1128     Цикл — for ( int32 KernelY = 0; KernelY < 2; ++KernelY )
1130       Цикл — for ( int32 KernelX = 0; KernelX < 2; ++KernelX )
1132         Объявляет — const int32 SourceX = DestX * 2 + KernelX;
1133         Объявляет — const int32 SourceY = DestY * 2 + KernelY;
1136         Если ( SourceX == 0 || SourceX == SrcImageData.SizeX - 1 || SourceY == 0 || SourceY == SrcImageData.SizeY - 1 )
1143           Объявляет — FLinearColor Sample;
1144           Если ( bIsPow2 )
1146             Записывает в Sample значение LookupSourceMip<MGTAM_Wrap>( SrcImageData, SourceX, SourceY )
1148           Иначе
1150             Записывает в Sample значение LookupSourceMip<MGTAM_Clamp>( SrcImageData, SourceX, SourceY )
1152           Обновляет FilteredColor операцией += с Sample
1153           Обновляет WeightSum операцией += с 1.0f
1157     Обновляет FilteredColor операцией /= с WeightSum
1162     Объявляет — FLinearColor& DestColor = DestImageData.Access(DestX, DestY);
1163     Записывает в DestColor значение FilteredColor
1165     Операция — ++DestX
1167     Если ( DestY > 0 && DestY < DestImageData.SizeY - 1 && DestX > 0 && DestX < DestImageData.SizeX - 1 )
1173       Обновляет DestX операцией += с FMath::Max( 1, DestImageData.SizeX - 2 )
```

<a id="sym-968613"></a>

## ComputeAddressMode

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1180 · function

```
EMipGenAddressMode ComputeAddressMode(const FImage & Image,const FTextureBuildSettings & Settings)
```

AST · строки 1180–1243

```
1182 Если ( Settings.bPreserveBorder )
1184   Возвращает Settings.bBorderColorBlack ? MGTAM_BorderBlack : MGTAM_Clamp
1189 Если ( Settings.bCubemap && Settings.bUseNewMipFilter )
1192   Возвращает MGTAM_Clamp
1196 Объявляет — bool bIsPow2 = FMath::IsPowerOfTwo(Image.SizeX) && FMath::IsPowerOfTwo(Image.SizeY);
1205 Если ( ! bIsPow2 )
1207   Возвращает MGTAM_Clamp
1211 Объявляет — EMipGenAddressMode AddressMode = MGTAM_Wrap;
1213 Если ( Settings.bUseNewMipFilter )
1220   Объявляет — bool bAddressXWrap = (Settings.TextureAddressModeX == TA_Wrap);
1221   Объявляет — bool bAddressYWrap = (Settings.TextureAddressModeY == TA_Wrap);
1223   Если ( !bAddressXWrap && !bAddressYWrap )
1225     Записывает в AddressMode значение MGTAM_Clamp
1227   Иначе
1227     Если ( bAddressXWrap && bAddressYWrap )
1229       Записывает в AddressMode значение MGTAM_Wrap
1231     Иначе
1236       Записывает в AddressMode значение MGTAM_Wrap
1238       Вызывает UE_LOGF(LogTextureCompressor, Verbose, "Not ideal: Heterogeneous XY Wrap/Clamp will generate mips with Wrap on both dimensions" )
1242 Возвращает AddressMode
```

<a id="sym-968614"></a>

## GenerateTopMip

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1245 · function

```
void GenerateTopMip(const FImage & SrcImage,FImage & DestImage,const FTextureBuildSettings & Settings)
```

AST · строки 1245–1303

```
1247 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateTopMip)
1252 Объявляет — EMipGenAddressMode AddressMode = ComputeAddressMode(SrcImage,Settings);
1254 Объявляет — FImageKernel2D KernelDownsample;
1256 Если ( Settings.MipSharpening < 0.f )
1260   Объявляет — int32 OddMipKernelSize = Settings.SharpenMipKernelSize | 1;
1261   Вызывает KernelDownsample.BuildSeparatableGaussWithSharpen( OddMipKernelSize, Settings.MipSharpening )
1263 Иначе
1268   Вызывает UE_LOGF(LogTextureCompressor, Warning, "GenerateTopMip used with non-Gaussian blur filter will cause half pixel shift")
1270   Вызывает KernelDownsample.BuildSeparatableGaussWithSharpen( Settings.SharpenMipKernelSize, Settings.MipSharpening )
1273 Вызывает DestImage.Init(SrcImage.SizeX, SrcImage.SizeY, SrcImage.NumSlices, SrcImage.Format, SrcImage.GammaSpace)
1275 Объявляет — const bool bSharpenWithoutColorShift = Settings.bSharpenWithoutColorShift;
1276 Объявляет — const bool bUnfiltered = Settings.MipGenSettings == TMGS_Unfiltered;
1277 Объявляет — const bool bUseNewMipFilter = Settings.bUseNewMipFilter;
1279 Объявляет — TArray64<FLinearColor> TempData;
1280 Вызывает AllocateTempForMips(TempData, SrcImage.SizeX, SrcImage.SizeY, DestImage.SizeX, DestImage.SizeY, false, KernelDownsample, 1, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1282 Цикл — for (int32 SliceIndex = 0; SliceIndex < SrcImage.NumSlices; ++SliceIndex)
1284   Объявляет — FImageView2D SrcView((FImage&)SrcImage, SliceIndex);
1285   Объявляет — FImageView2D DestView(DestImage, SliceIndex);
1288   Вызывает GenerateSharpenedMipB8G8R8A8( SrcView, FImageView2D(), TempData, DestView, AddressMode, false, FVector4f(0, 0, 0, 0), FVector4f(0, 0, 0, 0), KernelDownsample, 1, Settings.bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
```

<a id="sym-968615"></a>

## Bilerp

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1305 · function

```
FLinearColor Bilerp(const FLinearColor & Sample00,const FLinearColor & Sample10,const FLinearColor & Sample01,const FLinearColor & Sample11,float FracX,float FracY)
```

AST · строки 1305–1336

```
1316 Объявляет — VectorRegister4Float V00 = VectorLoad(&Sample00.Component(0));
1317 Объявляет — VectorRegister4Float V10 = VectorLoad(&Sample10.Component(0));
1318 Объявляет — VectorRegister4Float V01 = VectorLoad(&Sample01.Component(0));
1319 Объявляет — VectorRegister4Float V11 = VectorLoad(&Sample11.Component(0));
1321 Объявляет — VectorRegister4Float S0 = VectorAdd(V00, VectorMultiply(VectorSetFloat1(FracX), VectorSubtract(V10,V00)));
1322 Объявляет — VectorRegister4Float S1 = VectorAdd(V01, VectorMultiply(VectorSetFloat1(FracX), VectorSubtract(V11,V01)));
1323 Объявляет — VectorRegister4Float SS = VectorAdd(S0 , VectorMultiply(VectorSetFloat1(FracY), VectorSubtract(S1 ,S0 )));
1324 Объявляет — FLinearColor Out;
1325 Вызывает VectorStore(SS,&Out.Component(0))
1335 Возвращает Out
```

<a id="sym-968616"></a>

## LookupSourceMipBilinear

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1340 · function

```
FLinearColor LookupSourceMipBilinear(const FImageView2D & SourceImageData,float X,float Y)
```

AST · строки 1340–1357

```
1342 Записывает в X значение FMath::Clamp(X, 0.f, (float)SourceImageData.SizeX - 1.f)
1343 Записывает в Y значение FMath::Clamp(Y, 0.f, (float)SourceImageData.SizeY - 1.f)
1344 Объявляет — int32 IntX0 = FMath::TruncToInt32(X);
1345 Объявляет — int32 IntY0 = FMath::TruncToInt32(Y);
1346 Объявляет — float FractX = X - (float)IntX0;
1347 Объявляет — float FractY = Y - (float)IntY0;
1348 Объявляет — int32 IntX1 = FMath::Min(IntX0+1, SourceImageData.SizeX-1);
1349 Объявляет — int32 IntY1 = FMath::Min(IntY0+1, SourceImageData.SizeY-1);
1351 Объявляет — const FLinearColor & Sample00 = SourceImageData.Access(IntX0,IntY0);
1352 Объявляет — const FLinearColor & Sample10 = SourceImageData.Access(IntX1,IntY0);
1353 Объявляет — const FLinearColor & Sample01 = SourceImageData.Access(IntX0,IntY1);
1354 Объявляет — const FLinearColor & Sample11 = SourceImageData.Access(IntX1,IntY1);
1356 Возвращает Bilerp(Sample00,Sample10,Sample01,Sample11,FractX,FractY)
```

<a id="sym-968617"></a>

## LookupSourceMipBilinearUV

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1360 · function

```
FLinearColor LookupSourceMipBilinearUV(const FImageView2D & SourceImageData,float U,float V)
```

AST · строки 1360–1365

```
1362 Объявляет — float X = U * (float)SourceImageData.SizeX - 0.5f;
1363 Объявляет — float Y = V * (float)SourceImageData.SizeY - 0.5f;
1364 Возвращает LookupSourceMipBilinear(SourceImageData,X,Y)
```

<a id="sym-968618"></a>

## LookupFloatBilinear

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1369 · function

```
float LookupFloatBilinear(const float * FloatPlane,int32 SizeX,int32 SizeY,float X,float Y)
```

AST · строки 1369–1388

```
1371 Записывает в X значение FMath::Clamp(X, 0.f, (float)SizeX - 1.f)
1372 Записывает в Y значение FMath::Clamp(Y, 0.f, (float)SizeY - 1.f)
1373 Объявляет — int32 IntX0 = FMath::TruncToInt32(X);
1374 Объявляет — int32 IntY0 = FMath::TruncToInt32(Y);
1375 Объявляет — float FractX = X - (float)IntX0;
1376 Объявляет — float FractY = Y - (float)IntY0;
1377 Объявляет — int32 IntX1 = FMath::Min(IntX0+1, SizeX-1);
1378 Объявляет — int32 IntY1 = FMath::Min(IntY0+1, SizeY-1);
1380 Объявляет — float Sample00 = FloatPlane[ IntX0 + IntY0 * (int64) SizeX ];
1381 Объявляет — float Sample10 = FloatPlane[ IntX1 + IntY0 * (int64) SizeX ];
1382 Объявляет — float Sample01 = FloatPlane[ IntX0 + IntY1 * (int64) SizeX ];
1383 Объявляет — float Sample11 = FloatPlane[ IntX1 + IntY1 * (int64) SizeX ];
1384 Объявляет — float Sample0 = FMath::Lerp(Sample00, Sample10, FractX);
1385 Объявляет — float Sample1 = FMath::Lerp(Sample01, Sample11, FractX);
1387 Возвращает FMath::Lerp(Sample0, Sample1, FractY)
```

<a id="sym-968619"></a>

## LookupFloatBilinearUV

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1391 · function

```
float LookupFloatBilinearUV(const float * FloatPlane,int32 SizeX,int32 SizeY,float U,float V)
```

AST · строки 1391–1396

```
1393 Объявляет — float X = U * (float)SizeX - 0.5f;
1394 Объявляет — float Y = V * (float)SizeY - 0.5f;
1395 Возвращает LookupFloatBilinear(FloatPlane,SizeX,SizeY,X,Y)
```

<a id="sym-968620"></a>

## FTextureDownscaleSettings::FTextureDownscaleSettings

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1405 · function

```
FTextureDownscaleSettings::FTextureDownscaleSettings(const FTextureBuildSettings & BuildSettings)
```

AST · строки 1405–1411

```
1407 Записывает в Downscale значение BuildSettings.Downscale
1408 Записывает в DownscaleOptions значение BuildSettings.DownscaleOptions
1409 Записывает в BlockSize значение 4
1410 Записывает в UseNewMipFilter значение BuildSettings.bUseNewMipFilter
```

<a id="sym-968621"></a>

## GetDownscaleFinalSizeAndClampedDownscale

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1414 · function

```
float GetDownscaleFinalSizeAndClampedDownscale(int32 SrcImageWidth,int32 SrcImageHeight,const FTextureDownscaleSettings & Settings,int32 & OutWidth,int32 & OutHeight)
```

AST · строки 1414–1485

```
1416 Вызывает check(Settings.Downscale > 1.0f)
1418 Объявляет — float Downscale = FMath::Clamp(Settings.Downscale, 1.f, 8.f);
1423 Объявляет — bool bKeepBlockSizeAligned = (Settings.BlockSize > 1 && (SrcImageWidth % Settings.BlockSize) == 0 && (SrcImageHeight % Settings.BlockSize) == 0);
1427 Объявляет — int32 FinalSizeX,FinalSizeY;
1429 Если ( Settings.UseNewMipFilter )
1433   Если ( bKeepBlockSizeAligned )
1438     Объявляет — int32 FinalNumBlocksX,FinalNumBlocksY;
1439     Если ( SrcImageWidth >= SrcImageHeight )
1441       Записывает в FinalNumBlocksY значение FMath::RoundToInt( SrcImageHeight / (Downscale * Settings.BlockSize) )
1442       Записывает в FinalNumBlocksX значение FMath::RoundToInt( FinalNumBlocksY * SrcImageWidth / (float)SrcImageHeight )
1444     Иначе
1446       Записывает в FinalNumBlocksX значение FMath::RoundToInt( SrcImageWidth / (Downscale * Settings.BlockSize) )
1447       Записывает в FinalNumBlocksY значение FMath::RoundToInt( FinalNumBlocksX * SrcImageHeight / (float)SrcImageWidth )
1450     Записывает в FinalSizeX значение FMath::Max(FinalNumBlocksX,1)*Settings.BlockSize
1451     Записывает в FinalSizeY значение FMath::Max(FinalNumBlocksY,1)*Settings.BlockSize
1453   Иначе
1455     Записывает в FinalSizeX значение FMath::Max(1, FMath::RoundToInt(SrcImageWidth / Downscale))
1456     Записывает в FinalSizeY значение FMath::Max(1, FMath::RoundToInt(SrcImageHeight / Downscale))
1459 Иначе
1464   Записывает в FinalSizeX значение FMath::CeilToInt((float)SrcImageWidth / Downscale)
1465   Записывает в FinalSizeY значение FMath::CeilToInt((float)SrcImageHeight / Downscale)
1467   Если ( bKeepBlockSizeAligned )
1471     Объявляет — int32 GCD = FMath::GreatestCommonDivisor(SrcImageWidth, SrcImageHeight);
1472     Объявляет — int32 ScalingGridSizeX = (SrcImageWidth / GCD) * Settings.BlockSize;
1475     Записывает в FinalSizeX значение FMath::GridSnap(FinalSizeX, ScalingGridSizeX)
1476     Записывает в FinalSizeX значение FMath::Max(ScalingGridSizeX, FinalSizeX)
1477     Записывает в FinalSizeY значение (int32)( ((int64)FinalSizeX * SrcImageHeight) / SrcImageWidth )
1482 Записывает в OutWidth значение FinalSizeX
1483 Записывает в OutHeight значение FinalSizeY
1484 Возвращает Downscale
```

<a id="sym-968622"></a>

## DownscaleImage

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1487 · function

```
void DownscaleImage(const FImage & SrcImage,FImage & DstImage,const FTextureDownscaleSettings & Settings)
```

AST · строки 1487–1722

```
1490 Если (Settings.Downscale <= 1.f)
1492   Завершает вызов без значения
1499 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.DownscaleImage)
1501 Объявляет — int32 FinalSizeX = 0, FinalSizeY =0;
1502 Объявляет — float Downscale = GetDownscaleFinalSizeAndClampedDownscale(SrcImage.SizeX, SrcImage.SizeY, Settings, FinalSizeX, FinalSizeY);
1504 Если ( Settings.UseNewMipFilter )
1509   Объявляет — FImageCore::EResizeImageFilter Filter;
1514   Выбор ветви — switch( (ETextureDownscaleOptions)Settings.DownscaleOptions )
1516     Ветка ETextureDownscaleOptions::Default
1517       Записывает в Filter значение FImageCore::EResizeImageFilter::CubicMitchell
1518       Выходит из ближайшего цикла или switch — break;
1519     Ветка ETextureDownscaleOptions::Unfiltered
1520       Записывает в Filter значение FImageCore::EResizeImageFilter::PointSample
1521       Выходит из ближайшего цикла или switch — break;
1522     Ветка ETextureDownscaleOptions::SimpleAverage
1523       Записывает в Filter значение FImageCore::EResizeImageFilter::Triangle
1524       Выходит из ближайшего цикла или switch — break;
1533     Ветка ETextureDownscaleOptions::Sharpen0
1534       Записывает в Filter значение FImageCore::EResizeImageFilter::CubicGaussian
1535       Выходит из ближайшего цикла или switch — break;
1536     Ветка ETextureDownscaleOptions::Sharpen1
1537     Ветка ETextureDownscaleOptions::Sharpen2
1538       Записывает в Filter значение FImageCore::EResizeImageFilter::CubicMitchell
1539       Выходит из ближайшего цикла или switch — break;
1540     Ветка ETextureDownscaleOptions::Sharpen3
1541     Ветка ETextureDownscaleOptions::Sharpen4
1542       Записывает в Filter значение FImageCore::EResizeImageFilter::MitchellOneQuarter
1543       Выходит из ближайшего цикла или switch — break;
1544     Ветка ETextureDownscaleOptions::Sharpen5
1545     Ветка ETextureDownscaleOptions::Sharpen6
1546       Записывает в Filter значение FImageCore::EResizeImageFilter::MitchellOneSixth
1547       Выходит из ближайшего цикла или switch — break;
1548     Ветка ETextureDownscaleOptions::Sharpen7
1549     Ветка ETextureDownscaleOptions::Sharpen8
1550       Записывает в Filter значение FImageCore::EResizeImageFilter::CubicSharp
1551       Выходит из ближайшего цикла или switch — break;
1552     Ветка ETextureDownscaleOptions::Sharpen9
1554       Записывает в Filter значение FImageCore::EResizeImageFilter::MitchellNegOneSixth
1555       Выходит из ближайшего цикла или switch — break;
1556     Ветка ETextureDownscaleOptions::Sharpen10
1558       Записывает в Filter значение FImageCore::EResizeImageFilter::MitchellNegOneThird
1559       Выходит из ближайшего цикла или switch — break;
1561     Ветка default
1562       Вызывает UE_LOGF(LogTextureCompressor, Warning, "Downscale option not recognized : %d",(int)Settings.DownscaleOptions)
1563       Записывает в Filter значение FImageCore::EResizeImageFilter::CubicMitchell
1564       Выходит из ближайшего цикла или switch — break;
1567   Объявляет — FImage Temp;
1568   Вызывает FImageCore::ResizeImageAllocDest(SrcImage,Temp,FinalSizeX,FinalSizeY,Filter)
1569   Вызывает Temp.Swap(DstImage)
1570   Завершает вызов без значения
1582 Записывает в Downscale значение (float)SrcImage.SizeX / (float)FinalSizeX
1586 Объявляет — FImage Image0;
1587 Объявляет — FImage Image1;
1588 Объявляет — FImage* ImageChain[2] = {&const_cast<FImage&>(SrcImage), &Image1};
1589 Объявляет — const bool bUnfiltered = Settings.DownscaleOptions == (uint8)ETextureDownscaleOptions::Unfiltered;
1590 Объявляет — const bool bUseNewMipFilter = Settings.UseNewMipFilter;
1593 Объявляет — FImageKernel2D AvgKernel;
1594 Вызывает AvgKernel.BuildSeparatableGaussWithSharpen(2)
1596 Объявляет — TArray64<FLinearColor> TempData;
1597 Вызывает AllocateTempForMips(TempData, SrcImage.SizeX, SrcImage.SizeY, FMath::Max(1, SrcImage.SizeX / 2), FMath::Max(1, SrcImage.SizeY / 2), false, AvgKernel, 2, false, bUnfiltered, bUseNewMipFilter)
1599 Объявляет — int32 NumIterations = 0;
1600 Цикл с условием — while(Downscale > 2.0f) // NOT == 2.0
1602   Объявляет — int32 DstSizeX = FMath::Max(1, ImageChain[0]->SizeX / 2 );
1603   Объявляет — int32 DstSizeY = FMath::Max(1, ImageChain[0]->SizeY / 2 );
1604   Вызывает ImageChain[1]->Init(DstSizeX, DstSizeY, ImageChain[0]->NumSlices, ImageChain[0]->Format, ImageChain[0]->GammaSpace)
1606   Объявляет — FImageView2D SrcImageData(*ImageChain[0], 0);
1607   Объявляет — FImageView2D DstImageData(*ImageChain[1], 0);
1608   Вызывает GenerateSharpenedMipB8G8R8A8Templ<MGTAM_Clamp>( SrcImageData, TempData, DstImageData, false, FVector4f(0, 0, 0, 0), FVector4f(0, 0, 0, 0), AvgKernel, 2, false, bUnfiltered, bUseNewMipFilter)
1621   Если (NumIterations == 0)
1623     Записывает в ImageChain[0] значение &Image0
1625   Вызывает Swap(ImageChain[0], ImageChain[1])
1627   Операция — NumIterations++
1628   Обновляет Downscale операцией /= с 2.f
1631 Если (ImageChain[0]->SizeX == FinalSizeX && ImageChain[0]->SizeY == FinalSizeY)
1634   Вызывает ImageChain[0]->CopyTo(DstImage, ImageChain[0]->Format, ImageChain[0]->GammaSpace)
1635   Завершает вызов без значения
1638 Объявляет — int32 KernelSize = 2;
1639 Объявляет — float Sharpening = 0.0f;
1640 Объявляет — bool bBilinear = false;
1641 Если (Settings.DownscaleOptions >= (uint8)ETextureDownscaleOptions::Sharpen0 && Settings.DownscaleOptions <= (uint8)ETextureDownscaleOptions::Sharpen10)
1644   Записывает в Sharpening значение (float)((int32)Settings.DownscaleOptions - (int32)ETextureDownscaleOptions::Sharpen0) * 0.2f
1645   Записывает в KernelSize значение 8
1647 Иначе
1650   Вызывает check( Settings.DownscaleOptions != (uint8)ETextureDownscaleOptions::Default )
1652   Записывает в bBilinear значение Settings.DownscaleOptions == (uint8)ETextureDownscaleOptions::SimpleAverage
1653   Вызывает check( bBilinear || bUnfiltered )
1656 Объявляет — FImageKernel2D KernelSharpen;
1657 Вызывает KernelSharpen.BuildSeparatableGaussWithSharpen(KernelSize, Sharpening)
1658 Объявляет — const int32 KernelCenter = (int32)KernelSharpen.GetFilterTableSize() / 2 - 1;
1660 Записывает в ImageChain[1] значение &DstImage
1661 Если (ImageChain[0] == ImageChain[1])
1663   Вызывает ImageChain[0]->CopyTo(Image0, ImageChain[0]->Format, ImageChain[0]->GammaSpace)
1664   Записывает в ImageChain[0] значение &Image0
1667 Вызывает ImageChain[1]->Init(FinalSizeX, FinalSizeY, ImageChain[0]->NumSlices, ImageChain[0]->Format, ImageChain[0]->GammaSpace)
1671 Записывает в Downscale значение (float)ImageChain[0]->SizeX / (float)FinalSizeX
1673 Объявляет — FImageView2D SrcImageData(*ImageChain[0], 0);
1674 Объявляет — FImageView2D DstImageData(*ImageChain[1], 0);
1678 Цикл — for (int32 Y = 0; Y < FinalSizeY; ++Y)
1680   Объявляет — float SourceY = (float)Y * Downscale;
1681   Объявляет — int32 IntSourceY = FMath::RoundToInt(SourceY);
1683   Цикл — for (int32 X = 0; X < FinalSizeX; ++X)
1685     Объявляет — float SourceX = (float)X * Downscale;
1687     Объявляет — FLinearColor FilteredColor(0,0,0,0);
1689     Если (bUnfiltered)
1691       Объявляет — int32 IntSourceX = FMath::RoundToInt(SourceX);
1692       Записывает в FilteredColor значение LookupSourceMip<MGTAM_Clamp>(SrcImageData, IntSourceX, IntSourceY)
1694     Иначе
1694       Если (bBilinear)
1702         Записывает в FilteredColor значение LookupSourceMipBilinear(SrcImageData, SourceX, SourceY)
1704       Иначе
1706         Цикл — for (uint32 KernelY = 0; KernelY < KernelSharpen.GetFilterTableSize(); ++KernelY)
1708           Цикл — for (uint32 KernelX = 0; KernelX < KernelSharpen.GetFilterTableSize(); ++KernelX)
1710             Объявляет — float Weight = KernelSharpen.GetAt(KernelX, KernelY);
1711             Объявляет — FLinearColor Sample = LookupSourceMipBilinear(SrcImageData, SourceX + (float)KernelX - (float)KernelCenter, SourceY + (float)KernelY - (float)KernelCenter);
1712             Обновляет FilteredColor операцией += с Weight * Sample
1718     Объявляет — FLinearColor& DestColor = DstImageData.Access(X, Y);
1719     Записывает в DestColor значение FilteredColor
```

<a id="sym-968623"></a>

## LinearizeToWorkingColorSpace

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1725 · function

```
void LinearizeToWorkingColorSpace(const FImage & SrcImage,FImage & DstImage,const FTextureBuildSettings & BuildSettings)
```

AST · строки 1725–1797

```
1727 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.LinearizeToWorkingColorSpace)
1730 Вызывает DstImage.Init(SrcImage.SizeX, SrcImage.SizeY, SrcImage.NumSlices, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
1732 Объявляет — FImageView SrcImageView(SrcImage);
1733 Объявляет — const UE::Color::EEncoding SourceEncodingOverride = static_cast<UE::Color::EEncoding>(BuildSettings.SourceEncodingOverride);
1735 Если ( ! BuildSettings.bHasColorSpaceDefinition )
1737   Если ( SourceEncodingOverride == UE::Color::EEncoding::Linear )
1739     Записывает в SrcImageView.GammaSpace значение EGammaSpace::Linear
1740     Вызывает FImageCore::CopyImage(SrcImageView, DstImage)
1741     Завершает вызов без значения
1743   Иначе
1743     Если ( SourceEncodingOverride == UE::Color::EEncoding::sRGB && ERawImageFormat::GetFormatNeedsGammaSpace(SrcImage.Format) )
1746       Записывает в SrcImageView.GammaSpace значение EGammaSpace::sRGB
1747       Вызывает FImageCore::CopyImage(SrcImageView, DstImage)
1748       Завершает вызов без значения
1750     Иначе
1750       Если ( SourceEncodingOverride == UE::Color::EEncoding::Gamma22 && ERawImageFormat::GetFormatNeedsGammaSpace(SrcImage.Format) )
1753         Записывает в SrcImageView.GammaSpace значение EGammaSpace::Pow22
1754         Вызывает FImageCore::CopyImage(SrcImageView, DstImage)
1755         Завершает вызов без значения
1761 Если (SourceEncodingOverride != UE::Color::EEncoding::None)
1763   Записывает в SrcImageView.GammaSpace значение DstImage.GammaSpace
1767 Вызывает FImageCore::CopyImage(SrcImageView, DstImage)
1770 Если (SourceEncodingOverride != UE::Color::EEncoding::None || BuildSettings.bHasColorSpaceDefinition)
1772   Объявляет — FOpenColorIOWrapperSourceColorSettings SrcSettings;
1773   Записывает в SrcSettings.EncodingOverride значение SourceEncodingOverride
1775   Если (BuildSettings.bHasColorSpaceDefinition)
1779     Объявляет — TStaticArray<FVector2d, 4> SourceChromaticities;
1780     Записывает в SourceChromaticities[0] значение FVector2d(BuildSettings.RedChromaticityCoordinate)
1781     Записывает в SourceChromaticities[1] значение FVector2d(BuildSettings.GreenChromaticityCoordinate)
1782     Записывает в SourceChromaticities[2] значение FVector2d(BuildSettings.BlueChromaticityCoordinate)
1783     Записывает в SourceChromaticities[3] значение FVector2d(BuildSettings.WhiteChromaticityCoordinate)
1785     Записывает в SrcSettings.ColorSpaceOverride значение MoveTemp(SourceChromaticities)
1786     Записывает в SrcSettings.ChromaticAdaptationMethod значение static_cast<UE::Color::EChromaticAdaptationMethod>(BuildSettings.ChromaticAdaptationMethod)
1790   Объявляет — const FOpenColorIOWrapperProcessor Processor = FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace(SrcSettings);
1791   Объявляет — const bool bSuccess = Processor.TransformImage(DstImage);
1792   Если (!bSuccess)
1794     Вызывает UE_LOGF(LogTextureCompressor, Error, "Failed to linearize the texture to the working color space.")
```

<a id="sym-968624"></a>

## ITextureCompressorModule::GenerateMipChain

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1799 · function

```
void ITextureCompressorModule::GenerateMipChain(const FTextureBuildSettings & Settings,const FImage & BaseImage,TArray<FImage> & OutMipChain,uint32 MipChainDepth)
```

AST · строки 1799–2090

```
1806 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateMipChain)
1812 Если ( MipChainDepth == 0 )
1814   Завершает вызов без значения
1817 Вызывает check(BaseImage.Format == ERawImageFormat::RGBA32F && BaseImage.GammaSpace == EGammaSpace::Linear)
1819 Объявляет — const FImage& BaseMip = BaseImage;
1820 Объявляет — const int32 SrcWidth = BaseMip.SizeX;
1821 Объявляет — const int32 SrcHeight= BaseMip.SizeY;
1822 Объявляет — const int32 SrcNumSlices = BaseMip.NumSlices;
1823 Объявляет — const ERawImageFormat::Type ImageFormat = ERawImageFormat::RGBA32F;
1826 Объявляет — FImageKernel2D KernelSimpleAverage;
1827 Объявляет — FImageKernel2D KernelDownsample;
1828 Вызывает KernelSimpleAverage.BuildSeparatableGaussWithSharpen( 2 )
1829 Вызывает KernelDownsample.BuildSeparatableGaussWithSharpen( Settings.SharpenMipKernelSize, Settings.MipSharpening )
1831 Объявляет — bool bDownsampleWithAverage = Settings.bDownsampleWithAverage;
1832 Если ( Settings.SharpenMipKernelSize == 2 )
1837   Записывает в bDownsampleWithAverage значение false
1870 Объявляет — const FImage* IntermediateSrcPtr = nullptr;
1871 Объявляет — FImage* IntermediateDstPtr = nullptr;
1874 Объявляет — FImage FirstTempImage;
1877 Записывает в IntermediateSrcPtr значение &BaseMip
1880 Объявляет — FImage SecondTempImage;
1882 Если ( bDownsampleWithAverage )
1884   Вызывает SecondTempImage.Init(FMath::Max<uint32>( 1, SrcWidth >> 1 ), FMath::Max<uint32>( 1, SrcHeight >> 1 ), Settings.bVolume ? FMath::Max<uint32>( 1, SrcNumSlices >> 1 ) : SrcNumSlices, ImageFormat)
1887   Вызывает FirstTempImage.Init( FMath::Max<uint32>( 1, SrcWidth >> 2 ), FMath::Max<uint32>( 1, SrcHeight >> 2 ), Settings.bVolume ? FMath::Max<uint32>( 1, SrcNumSlices >> 2 ) : SrcNumSlices, ImageFormat )
1889   Записывает в IntermediateDstPtr значение &SecondTempImage
1892 Объявляет — EMipGenAddressMode AddressMode = ComputeAddressMode(*IntermediateSrcPtr,Settings);
1893 Объявляет — bool bReDrawBorder = false;
1894 Если ( Settings.bPreserveBorder )
1896   Записывает в bReDrawBorder значение !Settings.bBorderColorBlack
1900 Объявляет — FVector4f AlphaCoverages(0, 0, 0, 0);
1901 Если ( Settings.bDoScaleMipsForAlphaCoverage )
1903   Вызывает check(Settings.AlphaCoverageThresholds != FVector4f(0,0,0,0))
1904   Вызывает check(IntermediateSrcPtr)
1905   Объявляет — const FImageView2D IntermediateSrcView = FImageView2D::ConstructConst(*IntermediateSrcPtr, 0);
1907   Объявляет — const FVector4f AlphaScales(1, 1, 1, 1);
1908   Записывает в AlphaCoverages значение ComputeAlphaCoverage(Settings.AlphaCoverageThresholds, AlphaScales, IntermediateSrcView)
1911 Объявляет — int32 FirstMipSizeX = FMath::Max(BaseMip.SizeX>>1,1);
1912 Объявляет — int32 FirstMipSizeY = FMath::Max(BaseMip.SizeY>>1,1);
1914 Объявляет — TArray64<FLinearColor> DownsampleTempData;
1915 Объявляет — TArray64<FLinearColor> AverageTempData;
1916 Объявляет — const bool bDoScaleMipsForAlphaCoverage = Settings.bDoScaleMipsForAlphaCoverage;
1917 Объявляет — const bool bSharpenWithoutColorShift = Settings.bSharpenWithoutColorShift;
1918 Объявляет — const bool bUnfiltered = Settings.MipGenSettings == TMGS_Unfiltered;
1919 Объявляет — const bool bUseNewMipFilter = Settings.bUseNewMipFilter;
1920 Вызывает AllocateTempForMips(DownsampleTempData, BaseMip.SizeX, BaseMip.SizeY, FirstMipSizeX, FirstMipSizeY, bDoScaleMipsForAlphaCoverage, KernelDownsample, 2, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1922 Если ( bDownsampleWithAverage )
1924   Вызывает AllocateTempForMips(AverageTempData, BaseMip.SizeX, BaseMip.SizeY, FirstMipSizeX, FirstMipSizeY, bDoScaleMipsForAlphaCoverage, KernelSimpleAverage, 2, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter)
1930 Цикл — for (; MipChainDepth != 0 ; --MipChainDepth)
1932   Вызывает check(IntermediateSrcPtr)
1933   Объявляет — const FImage& IntermediateSrc = *IntermediateSrcPtr;
1935   Если ( IntermediateSrc.SizeX == 1 && IntermediateSrc.SizeY == 1 && (!Settings.bVolume || IntermediateSrc.NumSlices == 1))
1938     Вызывает check(0)
1939     Выходит из ближайшего цикла или switch — break;
1942   Объявляет — int32 DstSizeX = FMath::Max( 1, IntermediateSrc.SizeX >> 1 );
1943   Объявляет — int32 DstSizeY = FMath::Max( 1, IntermediateSrc.SizeY >> 1 );
1944   Объявляет — int32 DstNumSlices = Settings.bVolume ? FMath::Max( 1, IntermediateSrc.NumSlices >> 1 ) : SrcNumSlices;
1946   Если ( bDownsampleWithAverage )
1951     Вызывает check(IntermediateDstPtr)
1954     Записывает в IntermediateDstPtr->SizeX значение DstSizeX
1955     Записывает в IntermediateDstPtr->SizeY значение DstSizeY
1956     Записывает в IntermediateDstPtr->NumSlices значение DstNumSlices
1961   Вызывает check( OutMipChain.GetSlack() > 0 )
1962   Объявляет — FImage& DestImage = OutMipChain.Emplace_GetRef(DstSizeX, DstSizeY, DstNumSlices, ImageFormat);
1964   Цикл — for (int32 SliceIndex = 0; SliceIndex < DstNumSlices; ++SliceIndex)
1966     Объявляет — const int32 SrcSliceIndex = Settings.bVolume ? (SliceIndex * 2) : SliceIndex;
1967     Объявляет — const FImageView2D IntermediateSrcView = FImageView2D::ConstructConst(IntermediateSrc, SrcSliceIndex);
1968     Объявляет — FImageView2D IntermediateSrcView2;
1969     Если ( Settings.bVolume )
1971       Объявляет — const int32 SrcSliceIndex2 = FMath::Min(SrcSliceIndex + 1,IntermediateSrc.NumSlices-1);
1972       Записывает в IntermediateSrcView2 значение FImageView2D::ConstructConst(IntermediateSrc, SrcSliceIndex2)
1974     Объявляет — FImageView2D DestView(DestImage, SliceIndex);
1977     Объявляет — auto MakeDestImageMip = [&](FImageView2D & ArgDestView,TArray64<FLinearColor> & ArgTempData,FImageKernel2D & ArgKernel) { // DestView is the output mip GenerateSharpenedMipB8G8R8A8( IntermediateSrcView, IntermediateSrcView2, ArgTempData, ArgDestView, AddressMode, bDoScaleMipsForAlphaCoverage, AlphaCoverages, Settings.AlphaCoverageThresholds, ArgKernel, 2, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter, bReDrawBorder); };
1998     Если ( bDownsampleWithAverage )
2001       Объявляет — UE::Tasks::TTask<void> MakeDestImageMipTask = UE::Tasks::Launch( TEXT("MakeDestImageMip.Task"), [&](){ MakeDestImageMip(DestView,DownsampleTempData,KernelDownsample); } );
2005       Объявляет — FImageView2D IntermediateDstView(*IntermediateDstPtr, SliceIndex);
2009       Вызывает MakeDestImageMip(IntermediateDstView,AverageTempData,KernelSimpleAverage)
2017       Вызывает MakeDestImageMipTask.GetResult()
2019     Иначе
2024       Вызывает MakeDestImageMip(DestView,DownsampleTempData,KernelDownsample)
2029   Если ( DstSizeX == 1 && DstSizeY == 1 && (!Settings.bVolume || DstNumSlices == 1))
2031     Выходит из ближайшего цикла или switch — break;
2034   Если ( bDownsampleWithAverage )
2037     Если (IntermediateDstPtr == &SecondTempImage)
2039       Записывает в IntermediateDstPtr значение &FirstTempImage
2040       Записывает в IntermediateSrcPtr значение &SecondTempImage
2042     Иначе
2044       Записывает в IntermediateDstPtr значение &SecondTempImage
2045       Записывает в IntermediateSrcPtr значение &FirstTempImage
2048   Иначе
2052     Записывает в IntermediateSrcPtr значение &DestImage
2057 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateMipChain.Free)
2068 Операция — struct JunkToFree { TArray64<uint8> A; TArray64<uint8> B; TArray<FLinearColor> C; TArray<FLinearColor> D; }
2076 Объявляет — JunkToFree * Junk = new JunkToFree;
2077 Записывает в Junk->A значение MoveTemp( FirstTempImage.RawData )
2078 Записывает в Junk->B значение MoveTemp( SecondTempImage.RawData )
2079 Записывает в Junk->C значение MoveTemp( DownsampleTempData )
2080 Записывает в Junk->D значение MoveTemp( AverageTempData )
2082 Вызывает UE::Tasks::Launch(TEXT("Texture.GenerateMipChain.Free"), [Junk]() // by value, not ref { TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateMipChain.Free); delete Junk; }, LowLevelTasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-968625"></a>

## ITextureCompressorModule::GenerateMipChain::__anonceceff060802

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 1977 · function

```
ITextureCompressorModule::GenerateMipChain::__anonceceff060802(FImageView2D & ArgDestView,TArray64<FLinearColor> & ArgTempData,FImageKernel2D & ArgKernel)
```

Лямбда AST · строки 1977–1994

```
1977 Захват лямбды — [&]
1979 Вызывает GenerateSharpenedMipB8G8R8A8( IntermediateSrcView, IntermediateSrcView2, ArgTempData, ArgDestView, AddressMode, bDoScaleMipsForAlphaCoverage, AlphaCoverages, Settings.AlphaCoverageThresholds, ArgKernel, 2, bSharpenWithoutColorShift, bUnfiltered, bUseNewMipFilter, bReDrawBorder)
```

<a id="sym-968626"></a>

## ITextureCompressorModule::GenerateMipChain::__anonceceff060902

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2001 · function

```
ITextureCompressorModule::GenerateMipChain::__anonceceff060902()
```

Лямбда AST · строки 2001–2003

```
2001 Захват лямбды — [&]
2002 Вызывает MakeDestImageMip(DestView,DownsampleTempData,KernelDownsample)
```

<a id="sym-968627"></a>

## ITextureCompressorModule::GenerateMipChain::__anonceceff060a02

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2084 · function

```
ITextureCompressorModule::GenerateMipChain::__anonceceff060a02()
```

Лямбда AST · строки 2084–2087

```
2083 Захват лямбды — [Junk]
2085 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateMipChain.Free)
2086 Операция — delete Junk
```

<a id="sym-968628"></a>

## FImageViewLongLat::FImageViewLongLat

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2109 · function

```
FImageViewLongLat::FImageViewLongLat(FImage & Image,int32 SliceIndex)
```

AST · строки 2109–2114

```
2111 Записывает в SizeX значение Image.SizeX
2112 Записывает в SizeY значение Image.SizeY
2113 Записывает в ImageColors значение (&Image.AsRGBA32F()[0]) + SliceIndex * SizeY * SizeX
```

<a id="sym-968629"></a>

## FImageViewLongLat::Access

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2117 · function

```
const FLinearColor & FImageViewLongLat::Access(int32 X,int32 Y) const
```

Границы Ctags · строки 2117–2120

```
2119 Возвращает ImageColors[X + Y * SizeX]
```

<a id="sym-968630"></a>

## FImageViewLongLat::LookupFiltered

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2123 · function

```
FLinearColor FImageViewLongLat::LookupFiltered(float X,float Y) const
```

AST · строки 2123–2160

```
2127 Вызывает checkSlow( X > 0.f && X < SizeX )
2128 Вызывает checkSlow( Y > 0.f && Y < SizeY )
2130 Объявляет — int32 X0 = (int32)X;
2131 Объявляет — int32 Y0 = (int32)Y;
2133 Объявляет — float FracX = X - (float)X0;
2134 Объявляет — float FracY = Y - (float)Y0;
2136 Объявляет — int32 X1 = X0 + 1;
2137 Объявляет — int32 Y1 = Y0 + 1;
2140 Вызывает checkSlow( X0 >= 0 && X0 < SizeX )
2141 Если ( X1 >= SizeX )
2143   Записывает в X1 значение 0
2148 Вызывает checkSlow( Y0 >= 0 && Y0 < SizeY )
2149 Если ( Y1 >= SizeY )
2151   Записывает в Y1 значение SizeY-1
2154 Объявляет — const FLinearColor & CornerRGB00 = Access(X0, Y0);
2155 Объявляет — const FLinearColor & CornerRGB10 = Access(X1, Y0);
2156 Объявляет — const FLinearColor & CornerRGB01 = Access(X0, Y1);
2157 Объявляет — const FLinearColor & CornerRGB11 = Access(X1, Y1);
2159 Возвращает Bilerp(CornerRGB00,CornerRGB10,CornerRGB01,CornerRGB11,FracX,FracY)
```

<a id="sym-968631"></a>

## FImageViewLongLat::LookupLongLatFloat

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2169 · function

```
FLinearColor FImageViewLongLat::LookupLongLatFloat(const FVector & NormalizedDirection) const
```

AST · строки 2169–2180

```
2173 Объявляет — const FVector3f NormalizedDirectionFloat { NormalizedDirection };
2175 Объявляет — const float invPI = 1.f/PI;
2176 Объявляет — float X = (1.f + atan2f(NormalizedDirectionFloat.X, -NormalizedDirectionFloat.Z) * invPI) * 0.5f * (float)SizeX;
2177 Объявляет — float Y = acosf(NormalizedDirectionFloat.Y)*invPI * (float)SizeY;
2179 Возвращает LookupFiltered(X, Y)
```

<a id="sym-968632"></a>

## FImageViewLongLat::LookupLongLatDouble

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2182 · function

```
FLinearColor FImageViewLongLat::LookupLongLatDouble(const FVector & NormalizedDirection) const
```

AST · строки 2182–2190

```
2186 Объявляет — float X = (float)((1 + atan2(NormalizedDirection.X, -NormalizedDirection.Z) / PI) / 2 * (float)SizeX);
2187 Объявляет — float Y = (float)(acos(NormalizedDirection.Y) / PI * (float)SizeY);
2189 Возвращает LookupFiltered(X, Y)
```

<a id="sym-968633"></a>

## TransformSideToWorldSpace

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2194 · function

```
FVector TransformSideToWorldSpace(uint32 CubemapFace,const FVector & InDirection)
```

AST · строки 2194–2214

```
2196 Объявляет — double x = InDirection.X, y = InDirection.Y, z = InDirection.Z;
2198 Объявляет — FVector Ret;
2201 Выбор ветви — switch(CubemapFace)
2203   Ветка default
2203     Вызывает checkSlow(0)
2204   Ветка 0
2204     Записывает в Ret значение FVector(+z, -y, -x)
2204     Выходит из ближайшего цикла или switch — break;
2205   Ветка 1
2205     Записывает в Ret значение FVector(-z, -y, +x)
2205     Выходит из ближайшего цикла или switch — break;
2206   Ветка 2
2206     Записывает в Ret значение FVector(+x, +z, +y)
2206     Выходит из ближайшего цикла или switch — break;
2207   Ветка 3
2207     Записывает в Ret значение FVector(+x, -z, -y)
2207     Выходит из ближайшего цикла или switch — break;
2208   Ветка 4
2208     Записывает в Ret значение FVector(+x, -y, +z)
2208     Выходит из ближайшего цикла или switch — break;
2209   Ветка 5
2209     Записывает в Ret значение FVector(-x, -y, -z)
2209     Выходит из ближайшего цикла или switch — break;
2213 Возвращает FVector(Ret.X, Ret.Z, Ret.Y)
```

<a id="sym-968634"></a>

## TransformWorldToSideSpace

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2217 · function

```
FVector TransformWorldToSideSpace(uint32 CubemapFace,const FVector & InDirection)
```

AST · строки 2217–2237

```
2220 Объявляет — double x = InDirection.X, y = InDirection.Z, z = InDirection.Y;
2222 Объявляет — FVector Ret;
2225 Выбор ветви — switch(CubemapFace)
2227   Ветка default
2227     Вызывает checkSlow(0)
2228   Ветка 0
2228     Записывает в Ret значение FVector(-z, -y, +x)
2228     Выходит из ближайшего цикла или switch — break;
2229   Ветка 1
2229     Записывает в Ret значение FVector(+z, -y, -x)
2229     Выходит из ближайшего цикла или switch — break;
2230   Ветка 2
2230     Записывает в Ret значение FVector(+x, +z, +y)
2230     Выходит из ближайшего цикла или switch — break;
2231   Ветка 3
2231     Записывает в Ret значение FVector(+x, -z, -y)
2231     Выходит из ближайшего цикла или switch — break;
2232   Ветка 4
2232     Записывает в Ret значение FVector(+x, -y, +z)
2232     Выходит из ближайшего цикла или switch — break;
2233   Ветка 5
2233     Записывает в Ret значение FVector(-x, -y, -z)
2233     Выходит из ближайшего цикла или switch — break;
2236 Возвращает Ret
```

<a id="sym-968635"></a>

## ComputeSSCubeDirectionAtTexelCenter

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2239 · function

```
FVector ComputeSSCubeDirectionAtTexelCenter(uint32 x,uint32 y,float InvSideExtent)
```

AST · строки 2239–2245

```
2242 Объявляет — FVector DirectionSS(((float)x + 0.5f) * InvSideExtent * 2 - 1, ((float)y + 0.5f) * InvSideExtent * 2 - 1, 1);
2243 Вызывает DirectionSS.Normalize()
2244 Возвращает DirectionSS
```

<a id="sym-968636"></a>

## ComputeWSCubeDirectionAtTexelCenter

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2247 · function

```
FVector ComputeWSCubeDirectionAtTexelCenter(uint32 CubemapFace,uint32 x,uint32 y,float InvSideExtent)
```

AST · строки 2247–2252

```
2249 Объявляет — FVector DirectionSS = ComputeSSCubeDirectionAtTexelCenter(x, y, InvSideExtent);
2250 Объявляет — FVector DirectionWS = TransformSideToWorldSpace(CubemapFace, DirectionSS);
2251 Возвращает DirectionWS
```

<a id="sym-968637"></a>

## ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2254 · function

```
void ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D(FImage * OutMip,const FImage & SrcImage,const uint32 MaxCubemapTextureResolution,uint8 SourceEncodingOverride)
```

AST · строки 2254–2262

```
2256 Объявляет — FTextureBuildSettings TempBuildSettings;
2257 Записывает в TempBuildSettings.MaxTextureResolution значение MaxCubemapTextureResolution
2258 Записывает в TempBuildSettings.SourceEncodingOverride значение SourceEncodingOverride
2259 Записывает в TempBuildSettings.bHasColorSpaceDefinition значение false
2261 Вызывает GenerateBaseCubeMipFromLongitudeLatitude2D(OutMip, SrcImage, TempBuildSettings)
```

<a id="sym-968638"></a>

## ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2264 · function

```
void ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D(FImage * OutMip,const FImage & SrcImage,const FTextureBuildSettings & InBuildSettings)
```

AST · строки 2264–2294

```
2266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CubeMipFromLongLat)
2268 Объявляет — FImage LongLatImage;
2269 Вызывает LinearizeToWorkingColorSpace(SrcImage, LongLatImage, InBuildSettings)
2272 Объявляет — uint32 Extent = UE::TextureBuildUtilities::ComputeLongLatCubemapExtents(LongLatImage.SizeX, InBuildSettings.MaxTextureResolution);
2273 Объявляет — float InvExtent = 1.0f / (float)Extent;
2274 Вызывает OutMip->Init(Extent, Extent, SrcImage.NumSlices * 6, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
2276 Цикл — for (int32 Slice = 0; Slice < SrcImage.NumSlices; ++Slice)
2278   Объявляет — FImageViewLongLat LongLatView(LongLatImage, Slice);
2281   Вызывает ParallelFor( TEXT("Texture.CubeMipFromLongLat.PF"),6,1, [&](int32 Face) { FImageView2D MipView(*OutMip, Slice * 6 + Face); for (uint32 y = 0; y < Extent; ++y) { for (uint32 x = 0; x < Extent; ++x) { FVector DirectionWS = ComputeWSCubeDirectionAtTexelCenter(Face, x, y, InvExtent); MipView.Access(x, y) = LongLatView.LookupLongLatDouble(DirectionWS); } } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968639"></a>

## ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D::__anonceceff060b02

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2282 · function

```
ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D::__anonceceff060b02(int32 Face)
```

Лямбда AST · строки 2282–2292

```
2281 Захват лямбды — [&]
2283 Объявляет — FImageView2D MipView(*OutMip, Slice * 6 + Face);
2284 Цикл — for (uint32 y = 0; y < Extent; ++y)
2286   Цикл — for (uint32 x = 0; x < Extent; ++x)
2288     Объявляет — FVector DirectionWS = ComputeWSCubeDirectionAtTexelCenter(Face, x, y, InvExtent);
2289     Записывает в MipView.Access(x, y) значение LongLatView.LookupLongLatDouble(DirectionWS)
```

<a id="sym-968640"></a>

## FTexelProcessor::FTexelProcessor

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2301 · function

```
FTexelProcessor::FTexelProcessor(const FVector & InConeAxisSS,float ConeAngle,const FLinearColor * InSideData,const float * InTexelAreaArray,uint32 InFullExtent)
```

AST · строки 2301–2324

```
2302 Инициализирует — : ConeAxisSS(InConeAxisSS) , AccumulatedColor(0, 0, 0, 0) , SideData(InSideData) , TexelAreaArray(InTexelAreaArray) , FullExtent(InFullExtent)
2308 Записывает в ConeAngleSin значение sinf(ConeAngle)
2309 Записывает в ConeAngleCos значение cosf(ConeAngle)
2313 Записывает в PositionToWorldScale значение 2.0f / (float)InFullExtent
2314 Записывает в InvFullExtent значение 1.0f / (float)FullExtent
2317 Записывает в DirDot значение FMath::Min(FMath::Cos(ConeAngle), 0.9999f)
2319 Записывает в InvDirOneMinusDot значение 1.0f / (1.0f - DirDot)
2322 Объявляет — float Sqrt8 = 2.8284271f;
2323 Записывает в RadiusToWorldScale значение Sqrt8 / (float)InFullExtent
```

<a id="sym-968641"></a>

## FTexelProcessor::TestIfRelevant

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2327 · function

```
bool FTexelProcessor::TestIfRelevant(uint32 x,uint32 y,uint32 LocalExtent) const
```

AST · строки 2327–2338

```
2329 Объявляет — float HalfExtent = (float)LocalExtent * 0.5f;
2330 Объявляет — float U = ((float)x + HalfExtent) * PositionToWorldScale - 1.0f;
2331 Объявляет — float V = ((float)y + HalfExtent) * PositionToWorldScale - 1.0f;
2333 Объявляет — float SphereRadius = RadiusToWorldScale * (float)LocalExtent;
2335 Объявляет — FVector SpherePos(U, V, 1);
2337 Возвращает FMath::SphereConeIntersection(SpherePos, SphereRadius, ConeAxisSS, ConeAngleSin, ConeAngleCos)
```

<a id="sym-968642"></a>

## FTexelProcessor::Process

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2340 · function

```
void FTexelProcessor::Process(uint32 x,uint32 y)
```

AST · строки 2340–2367

```
2342 Объявляет — const FLinearColor* In = &SideData[x + y * FullExtent];
2344 Объявляет — FVector DirectionSS = ComputeSSCubeDirectionAtTexelCenter(x, y, InvFullExtent);
2346 Объявляет — float DotValue = static_cast<float>(ConeAxisSS | DirectionSS);
2348 Если (DotValue > DirDot)
2351   Объявляет — float KernelWeight = 1.0f - (1.0f - DotValue) * InvDirOneMinusDot;
2354   Записывает в KernelWeight значение KernelWeight * KernelWeight * (3 - 2 * KernelWeight)
2356   Объявляет — float AreaCompensation = TexelAreaArray[x + y * FullExtent];
2360   Объявляет — float Weight = KernelWeight;
2362   Обновляет AccumulatedColor.R операцией += с Weight * In->R
2363   Обновляет AccumulatedColor.G операцией += с Weight * In->G
2364   Обновляет AccumulatedColor.B операцией += с Weight * In->B
2365   Обновляет AccumulatedColor.A операцией += с Weight
```

<a id="sym-968643"></a>

## TCubemapSideRasterizer

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2391 · function

```
void TCubemapSideRasterizer(TVisitor & TexelProcessor,int32 x,uint32 y,uint32 Extent)
```

AST · строки 2391–2410

```
2393 Если (Extent > 1)
2395   Если (!TexelProcessor.TestIfRelevant(x, y, Extent))
2397     Завершает вызов без значения
2399   Обновляет Extent операцией /= с 2
2401   Вызывает TCubemapSideRasterizer(TexelProcessor, x, y, Extent)
2402   Вызывает TCubemapSideRasterizer(TexelProcessor, x + Extent, y, Extent)
2403   Вызывает TCubemapSideRasterizer(TexelProcessor, x, y + Extent, Extent)
2404   Вызывает TCubemapSideRasterizer(TexelProcessor, x + Extent, y + Extent, Extent)
2406 Иначе
2408   Вызывает TexelProcessor.Process(x, y)
```

<a id="sym-968644"></a>

## IntegrateAngularArea

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2412 · function

```
FLinearColor IntegrateAngularArea(FImage & Image,FVector FilterDirectionWS,float ConeAngle,const float * TexelAreaArray)
```

AST · строки 2412–2446

```
2415 Объявляет — FLinearColor ret(0, 0, 0, 0);
2416 Объявляет — int32 Extent = Image.SizeX;
2418 Цикл — for(uint32 Face = 0; Face < 6; ++Face)
2420   Объявляет — FImageView2D ImageView(Image, Face);
2421   Объявляет — FVector FilterDirectionSS = TransformWorldToSideSpace(Face, FilterDirectionWS);
2422   Объявляет — FTexelProcessor Processor(FilterDirectionSS, ConeAngle, &ImageView.Access(0,0), TexelAreaArray, Extent);
2425   Вызывает TCubemapSideRasterizer(Processor, 0, 0, Extent)
2426   Обновляет ret операцией += с Processor.AccumulatedColor
2429 Если (ret.A != 0)
2431   Объявляет — float Inv = 1.0f / ret.A;
2433   Обновляет ret.R операцией *= с Inv
2434   Обновляет ret.G операцией *= с Inv
2435   Обновляет ret.B операцией *= с Inv
2437 Иначе
2443 Записывает в ret.A значение 0
2445 Возвращает ret
```

<a id="sym-968645"></a>

## TriangleArea2_3D

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2449 · function

```
float TriangleArea2_3D(FVector A,FVector B,FVector C)
```

AST · строки 2449–2452

```
2451 Возвращает static_cast<float>(((A-B) ^ (C-B)).Size())
```

<a id="sym-968646"></a>

## ComputeTexelArea

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2454 · function

```
float ComputeTexelArea(uint32 x,uint32 y,float InvSideExtentMul2)
```

AST · строки 2454–2470

```
2456 Объявляет — float fU = (float)x * InvSideExtentMul2 - 1;
2457 Объявляет — float fV = (float)y * InvSideExtentMul2 - 1;
2459 Объявляет — FVector CornerA = FVector(fU, fV, 1);
2460 Объявляет — FVector CornerB = FVector(fU + InvSideExtentMul2, fV, 1);
2461 Объявляет — FVector CornerC = FVector(fU, fV + InvSideExtentMul2, 1);
2462 Объявляет — FVector CornerD = FVector(fU + InvSideExtentMul2, fV + InvSideExtentMul2, 1);
2464 Вызывает CornerA.Normalize()
2465 Вызывает CornerB.Normalize()
2466 Вызывает CornerC.Normalize()
2467 Вызывает CornerD.Normalize()
2469 Возвращает TriangleArea2_3D(CornerA, CornerB, CornerC) + TriangleArea2_3D(CornerC, CornerB, CornerD) * 0.5f
```

<a id="sym-968647"></a>

## GenerateAngularFilteredMip

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2478 · function

```
void GenerateAngularFilteredMip(FImage * DestMip,FImage & SrcMip,float ConeAngle)
```

AST с фрагментами · строки 2478–2570

```
2480 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateAngularFilteredMip)
2482 Объявляет — int32 MipExtent = DestMip->SizeX;
2483 Объявляет — float MipInvSideExtent = 1.0f / (float)MipExtent;
2485 Объявляет — TArray<float> TexelAreaArray;
2486 Вызывает TexelAreaArray.AddUninitialized(SrcMip.SizeX * SrcMip.SizeY)
2489 Цикл — for(int32 y = 0; y < SrcMip.SizeY; ++y)
2491   Цикл — for(int32 x = 0; x < SrcMip.SizeX; ++x)
2493     Записывает в TexelAreaArray[x + y * (int64) SrcMip.SizeX] значение ComputeTexelArea(x, y, MipInvSideExtent * 2)
2498 Если (SrcMip.SizeX >= 128)
2501   Операция — struct FAsyncGenerateMipsPerFaceWorker : public FNonAbandonableTask { int32 Face; FImage* DestMip; int32 Extent; float ConeAngle; const float* TexelAreaArray; FImage* SrcMip; FAsyncGenerateMipsPerFaceWorker(int32 InFace, FImage* InDestMip, int32 InExtent, float InConeAngle, const float* InTexelAreaArray, FImage* InSrcMip) : Face(InFace), DestMip(InDestMip), Extent(InExtent), ConeAngle(InConeAngle), TexelAreaArray(InTexelAreaArray), SrcMip(InSrcMip) { } void DoWork() { const float InvSideExtent = 1.0f / (float)Extent; FImageView2D DestMipView(*DestMip, Face); for (int32 y = 0; y < Extent; ++y) { for (int32 x = 0; x < Extent; ++x) { FVector DirectionWS = ComputeWSCubeDirectionAtTexelCenter(Face, x, y, InvSideExtent); DestMipView.Access(x, y) = IntegrateAngularArea(*SrcMip, DirectionWS, ConeAngle, TexelAreaArray); } } } FORCEINLINE TStatId GetStatId() const { RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncGenerateMipsPerFaceWorker, STATGROUP_ThreadPoolAsyncTasks); } }
2539   Операция — typedef FAsyncTask<FAsyncGenerateMipsPerFaceWorker> FAsyncGenerateMipsPerFaceTask;
2540   Объявляет — TIndirectArray<FAsyncGenerateMipsPerFaceTask> AsyncTasks;
2542   Цикл — for (int32 Face = 0; Face < 6; ++Face)
2544     Объявляет — auto* AsyncTask = new FAsyncGenerateMipsPerFaceTask(Face, DestMip, MipExtent, ConeAngle, TexelAreaArray.GetData(), &SrcMip);
2545     Вызывает AsyncTasks.Add(AsyncTask)
2546     Вызывает AsyncTask->StartBackgroundTask()
2549   Цикл — for (int32 TaskIndex = 0; TaskIndex < AsyncTasks.Num(); ++TaskIndex)
2551     Объявляет — auto& AsyncTask = AsyncTasks[TaskIndex];
2552     Вызывает AsyncTask.EnsureCompletion()
2555 Иначе
2557   Цикл — for (int32 Face = 0; Face < 6; ++Face)
2559     Объявляет — FImageView2D DestMipView(*DestMip, Face);
2560     Цикл — for (int32 y = 0; y < MipExtent; ++y)
2562       Цикл — for (int32 x = 0; x < MipExtent; ++x)
2564         Объявляет — FVector DirectionWS = ComputeWSCubeDirectionAtTexelCenter(Face, x, y, MipInvSideExtent);
2565         Записывает в DestMipView.Access(x, y) значение IntegrateAngularArea(SrcMip, DirectionWS, ConeAngle, TexelAreaArray.GetData())
```

<a id="sym-968648"></a>

## GenerateAngularFilteredMip::FAsyncGenerateMipsPerFaceWorker::FAsyncGenerateMipsPerFaceWorker

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2509 · function

```
GenerateAngularFilteredMip::FAsyncGenerateMipsPerFaceWorker::FAsyncGenerateMipsPerFaceWorker(int32 InFace,FImage * InDestMip,int32 InExtent,float InConeAngle,const float * InTexelAreaArray,FImage * InSrcMip)
```

AST · строки 2509–2517

```
2509 Инициализирует — : Face(InFace), DestMip(InDestMip), Extent(InExtent), ConeAngle(InConeAngle), TexelAreaArray(InTexelAreaArray), SrcMip(InSrcMip)
2516 Пустое тело функции.
```

<a id="sym-968649"></a>

## GenerateAngularFilteredMip::FAsyncGenerateMipsPerFaceWorker::DoWork

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2519 · function

```
void GenerateAngularFilteredMip::FAsyncGenerateMipsPerFaceWorker::DoWork()
```

AST · строки 2519–2531

```
2521 Объявляет — const float InvSideExtent = 1.0f / (float)Extent;
2522 Объявляет — FImageView2D DestMipView(*DestMip, Face);
2523 Цикл — for (int32 y = 0; y < Extent; ++y)
2525   Цикл — for (int32 x = 0; x < Extent; ++x)
2527     Объявляет — FVector DirectionWS = ComputeWSCubeDirectionAtTexelCenter(Face, x, y, InvSideExtent);
2528     Записывает в DestMipView.Access(x, y) значение IntegrateAngularArea(*SrcMip, DirectionWS, ConeAngle, TexelAreaArray)
```

<a id="sym-968650"></a>

## GenerateAngularFilteredMip::FAsyncGenerateMipsPerFaceWorker::GetStatId

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2533 · function

```
TStatId GenerateAngularFilteredMip::FAsyncGenerateMipsPerFaceWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncGenerateMipsPerFaceWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 2533–2536

```
2535 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncGenerateMipsPerFaceWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-968651"></a>

## ITextureCompressorModule::GenerateAngularFilteredMips

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2572 · function

```
void ITextureCompressorModule::GenerateAngularFilteredMips(TArray<FImage> & InOutMipChain,int32 NumMips,uint32 DiffuseConvolveMipLevel)
```

AST · строки 2572–2654

```
2574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.GenerateAngularFilteredMips)
2576 Объявляет — TArray<FImage> SrcMipChain;
2577 Вызывает Exchange(SrcMipChain, InOutMipChain)
2578 Вызывает InOutMipChain.Empty(NumMips)
2582 Вызывает check( SrcMipChain[0].NumSlices == 6 )
2585 Цикл — for (int32 MipIndex = SrcMipChain.Num(); MipIndex < NumMips; ++MipIndex)
2587   Объявляет — FImage& BaseMip = SrcMipChain[MipIndex - 1];
2588   Объявляет — int32 BaseExtent = BaseMip.SizeX;
2589   Объявляет — int32 MipExtent = FMath::Max(BaseExtent >> 1, 1);
2590   Объявляет — FImage& Mip = SrcMipChain.Emplace_GetRef(MipExtent, MipExtent, BaseMip.NumSlices, BaseMip.Format);
2592   Цикл — for(int32 Face = 0; Face < 6; ++Face)
2594     Объявляет — FImageView2D BaseMipView(BaseMip, Face);
2595     Объявляет — FImageView2D MipView(Mip, Face);
2597     Цикл — for(int32 y = 0; y < MipExtent; ++y)
2599       Цикл — for(int32 x = 0; x < MipExtent; ++x)
2601         Объявляет — FLinearColor Sum = ( BaseMipView.Access(x*2, y*2) + BaseMipView.Access(x*2+1, y*2) + BaseMipView.Access(x*2, y*2+1) + BaseMipView.Access(x*2+1, y*2+1) ) * 0.25f;
2607         Записывает в MipView.Access(x,y) значение Sum
2613 Объявляет — int32 Extent = 1 << (NumMips - 1);
2614 Объявляет — int32 BaseExtent = Extent;
2615 Цикл — for (int32 i = 0; i < NumMips; ++i)
2618   Объявляет — float NormalizedMipLevel = (float)i / (float)(NumMips - DiffuseConvolveMipLevel);
2619   Объявляет — float AdjustedMipLevel = NormalizedMipLevel * (float)NumMips;
2620   Объявляет — float NormalizedWidth = (float)BaseExtent * FMath::Pow(2.0f, -AdjustedMipLevel);
2621   Объявляет — float TexelSize = 1.0f / NormalizedWidth;
2626   Объявляет — float ConeAngle = PI / 2.0f * TexelSize;
2629   Записывает в ConeAngle значение FMath::Clamp(ConeAngle, 0.002f, (float)PI / 2.0f)
2631   Вызывает UE_LOGF(LogTextureCompressor, Verbose, "GenerateAngularFilteredMips  %f %f %f %f %f", NormalizedMipLevel, AdjustedMipLevel, NormalizedWidth, TexelSize, ConeAngle * 180 / PI)
2634   Объявляет — float QualityBias = 3.0f;
2638   Объявляет — float SphereRadius = 0.28209478f;
2639   Объявляет — float SegmentHeight = SphereRadius * (1.0f - FMath::Cos(ConeAngle));
2641   Объявляет — float AreaCoveredInNormalizedArea = 2 * PI * SphereRadius * SegmentHeight;
2642   Вызывает checkSlow(AreaCoveredInNormalizedArea <= 0.5f)
2647   Объявляет — float FloatInputMip = 0.5f * FMath::Log2(AreaCoveredInNormalizedArea) + (float)NumMips - QualityBias;
2648   Объявляет — uint32 InputMip = FMath::Clamp(FMath::TruncToInt(FloatInputMip), 0, NumMips - 1);
2650   Объявляет — FImage& Mip = InOutMipChain.Emplace_GetRef(Extent, Extent, 6, ERawImageFormat::RGBA32F);
2651   Вызывает GenerateAngularFilteredMip(&Mip, SrcMipChain[InputMip], ConeAngle)
2652   Записывает в Extent значение FMath::Max(Extent >> 1, 1)
```

<a id="sym-968652"></a>

## NeedAdjustImageColors

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2656 · function

```
bool NeedAdjustImageColors(const FTextureBuildSettings & InBuildSettings)
```

AST · строки 2656–2670

```
2658 Объявляет — const FColorAdjustmentParameters& InParams = InBuildSettings.ColorAdjustment;
2660 Возвращает !FMath::IsNearlyEqual(InParams.AdjustBrightness, 1.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustBrightnessCurve, 1.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustSaturation, 1.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustVibrance, 0.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustRGBCurve, 1.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustHue, 0.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustMinAlpha, 0.0f, (float)KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(InParams.AdjustMaxAlpha, 1.0f, (float)KINDA_SMALL_NUMBER) || InBuildSettings.bChromaKeyTexture
```

<a id="sym-968653"></a>

## AdjustColorsOld

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2672 · function

```
void AdjustColorsOld(FLinearColor * Colors,int64 Count,const FTextureBuildSettings & InBuildSettings)
```

AST · строки 2672–2823

```
2674 Объявляет — const FColorAdjustmentParameters& Params = InBuildSettings.ColorAdjustment;
2681 Объявляет — bool bAdjustBrightnessCurve = (!FMath::IsNearlyEqual(Params.AdjustBrightnessCurve, 1.0f, (float)KINDA_SMALL_NUMBER) && Params.AdjustBrightnessCurve != 0.0f);
2682 Объявляет — bool bAdjustVibrance = (!FMath::IsNearlyZero(Params.AdjustVibrance, (float)KINDA_SMALL_NUMBER));
2683 Объявляет — bool bAdjustRGBCurve = (!FMath::IsNearlyEqual(Params.AdjustRGBCurve, 1.0f, (float)KINDA_SMALL_NUMBER) && Params.AdjustRGBCurve != 0.0f);
2684 Объявляет — bool bAdjustSaturation = ( Params.AdjustSaturation != 1.f || bAdjustVibrance );
2685 Объявляет — bool bAdjustValue = ( Params.AdjustBrightness != 1.f ) || bAdjustBrightnessCurve;
2687 Объявляет — float AdjustHue = Params.AdjustHue;
2688 Если ( AdjustHue != 0.f )
2691   Если ( AdjustHue < 0.f || AdjustHue > 360.f )
2693     Записывает в AdjustHue значение fmodf(AdjustHue, 360.0f)
2694     Если ( AdjustHue < 0.f )
2696       Обновляет AdjustHue операцией += с 360.f
2702 Объявляет — FLinearColor ChromaKeyColor(InBuildSettings.ChromaKeyColor);
2704 Объявляет — bool bHDRSource = InBuildSettings.bHDRSource;
2705 Объявляет — bool bChromaKeyTexture = InBuildSettings.bChromaKeyTexture;
2706 Объявляет — float ChromaKeyThreshold = InBuildSettings.ChromaKeyThreshold + SMALL_NUMBER;
2708 Цикл — for(int64 i=0;i<Count;i++)
2710   Объявляет — FLinearColor OriginalColor = Colors[i];
2716   Если (bChromaKeyTexture && (OriginalColor.Equals(ChromaKeyColor, ChromaKeyThreshold)))
2718     Записывает в OriginalColor значение FLinearColor::Transparent
2731   Объявляет — FLinearColor HSVColor = OriginalColor.LinearRGBToHSV();
2732   Объявляет — float& PixelHue = HSVColor.R;
2733   Объявляет — float& PixelSaturation = HSVColor.G;
2734   Объявляет — float& PixelValue = HSVColor.B;
2736   Объявляет — float OriginalLuminance = PixelValue;
2738   Если ( bAdjustValue )
2741     Обновляет PixelValue операцией *= с Params.AdjustBrightness
2744     Если ( bAdjustBrightnessCurve )
2747       Записывает в PixelValue значение FMath::Pow(PixelValue, Params.AdjustBrightnessCurve)
2751     Если (!bHDRSource)
2753       Записывает в PixelValue значение FMath::Clamp(PixelValue, 0.0f, 1.0f)
2757   Если ( bAdjustSaturation )
2763     Если ( bAdjustVibrance )
2767       Объявляет — const float SatRaisePow = 5.0f;
2768       Объявляет — const float InvSatRaised = FMath::Pow(1.0f - PixelSaturation, SatRaisePow);
2770       Объявляет — const float ClampedVibrance = FMath::Clamp(Params.AdjustVibrance, 0.0f, 1.0f);
2771       Объявляет — const float HalfVibrance = ClampedVibrance * 0.5f;
2773       Объявляет — const float SatProduct = HalfVibrance * InvSatRaised;
2775       Обновляет PixelSaturation операцией += с SatProduct
2779     Обновляет PixelSaturation операцией *= с Params.AdjustSaturation
2780     Записывает в PixelSaturation значение FMath::Clamp(PixelSaturation, 0.0f, 1.0f)
2784   Если ( AdjustHue != 0.f )
2787     Обновляет PixelHue операцией += с AdjustHue
2790     Если ( PixelHue >= 360.f )
2792       Обновляет PixelHue операцией -= с 360.f
2797   Объявляет — FLinearColor LinearColor = HSVColor.HSVToLinearRGB();
2800   Если ( bAdjustRGBCurve )
2802     Записывает в LinearColor.R значение FMath::Pow(LinearColor.R, Params.AdjustRGBCurve)
2803     Записывает в LinearColor.G значение FMath::Pow(LinearColor.G, Params.AdjustRGBCurve)
2804     Записывает в LinearColor.B значение FMath::Pow(LinearColor.B, Params.AdjustRGBCurve)
2811   Если (bHDRSource)
2813     Записывает в LinearColor.R значение FMath::Clamp(LinearColor.R, 0.0f, (OriginalLuminance > 1.0f ? OriginalLuminance : 1.0f))
2814     Записывает в LinearColor.G значение FMath::Clamp(LinearColor.G, 0.0f, (OriginalLuminance > 1.0f ? OriginalLuminance : 1.0f))
2815     Записывает в LinearColor.B значение FMath::Clamp(LinearColor.B, 0.0f, (OriginalLuminance > 1.0f ? OriginalLuminance : 1.0f))
2819   Записывает в LinearColor.A значение FMath::Lerp(Params.AdjustMinAlpha, Params.AdjustMaxAlpha, OriginalColor.A)
2821   Записывает в Colors[i] значение LinearColor
```

<a id="sym-968654"></a>

## AdjustColorsNew

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2826 · function

```
void AdjustColorsNew(FLinearColor * Colors,int64 Count,const FTextureBuildSettings & InBuildSettings)
```

AST · строки 2826–2957

```
2828 Объявляет — const FColorAdjustmentParameters& Params = InBuildSettings.ColorAdjustment;
2832 Объявляет — bool bAdjustBrightnessCurve = (!FMath::IsNearlyEqual(Params.AdjustBrightnessCurve, 1.0f, (float)KINDA_SMALL_NUMBER) && Params.AdjustBrightnessCurve != 0.0f);
2833 Объявляет — bool bAdjustVibrance = (!FMath::IsNearlyZero(Params.AdjustVibrance, (float)KINDA_SMALL_NUMBER));
2834 Объявляет — bool bAdjustRGBCurve = (!FMath::IsNearlyEqual(Params.AdjustRGBCurve, 1.0f, (float)KINDA_SMALL_NUMBER) && Params.AdjustRGBCurve != 0.0f);
2835 Объявляет — bool bAdjustSaturation = ( Params.AdjustSaturation != 1.f || bAdjustVibrance );
2836 Объявляет — bool bAdjustValue = ( Params.AdjustBrightness != 1.f ) || bAdjustBrightnessCurve;
2838 Объявляет — float AdjustHue = Params.AdjustHue;
2839 Если ( AdjustHue != 0.f )
2842   Если ( AdjustHue < 0.f || AdjustHue > 360.f )
2844     Записывает в AdjustHue значение fmodf(AdjustHue, 360.0f)
2845     Если ( AdjustHue < 0.f )
2847       Обновляет AdjustHue операцией += с 360.f
2853 Объявляет — FLinearColor ChromaKeyColor(InBuildSettings.ChromaKeyColor);
2854 Объявляет — bool bChromaKeyTexture = InBuildSettings.bChromaKeyTexture;
2855 Объявляет — float ChromaKeyThreshold = InBuildSettings.ChromaKeyThreshold + SMALL_NUMBER;
2857 Объявляет — bool bHDRSource = InBuildSettings.bHDRSource;
2859 Цикл — for (int64 i=0; i<Count; i++)
2861   Если (bChromaKeyTexture && (Colors[i].Equals(ChromaKeyColor, ChromaKeyThreshold)))
2863     Записывает в Colors[i] значение FLinearColor::Transparent
2864     Переходит к следующей итерации — continue;
2867   Объявляет — FLinearColor OriginalColor = Colors[i];
2869   Если (!bHDRSource)
2873     Записывает в OriginalColor.R значение FMath::Clamp(OriginalColor.R, 0.0f, 1.f)
2874     Записывает в OriginalColor.G значение FMath::Clamp(OriginalColor.G, 0.0f, 1.f)
2875     Записывает в OriginalColor.B значение FMath::Clamp(OriginalColor.B, 0.0f, 1.f)
2878   Иначе
2882     Записывает в OriginalColor.R значение FMath::Max(OriginalColor.R, 0.0f)
2883     Записывает в OriginalColor.G значение FMath::Max(OriginalColor.G, 0.0f)
2884     Записывает в OriginalColor.B значение FMath::Max(OriginalColor.B, 0.0f)
2888   Объявляет — const FLinearColor OriginalHSVColor = OriginalColor.LinearRGBToHSV();
2889   Объявляет — float PixelHue = OriginalHSVColor.R;
2890   Объявляет — float PixelSaturation = OriginalHSVColor.G;
2891   Объявляет — float PixelValue = OriginalHSVColor.B;
2893   Если ( bAdjustValue )
2896     Обновляет PixelValue операцией *= с Params.AdjustBrightness
2899     Если ( bAdjustBrightnessCurve )
2902       Записывает в PixelValue значение FMath::Pow(PixelValue, Params.AdjustBrightnessCurve)
2906     Если (!bHDRSource)
2908       Записывает в PixelValue значение FMath::Clamp(PixelValue, 0.0f, 1.0f)
2912   Если ( bAdjustSaturation )
2918     Если ( bAdjustVibrance )
2920       Объявляет — const float InvSat = 1.0f - PixelSaturation;
2921       Объявляет — const float InvSatRaised = InvSat * InvSat * InvSat * InvSat * InvSat;
2923       Объявляет — const float ClampedVibrance = FMath::Clamp(Params.AdjustVibrance, 0.0f, 1.0f);
2924       Объявляет — const float HalfVibrance = ClampedVibrance * 0.5f;
2926       Объявляет — const float SatProduct = HalfVibrance * InvSatRaised;
2928       Обновляет PixelSaturation операцией += с SatProduct
2932     Обновляет PixelSaturation операцией *= с Params.AdjustSaturation
2937   Обновляет PixelHue операцией += с AdjustHue
2940   Объявляет — FLinearColor HSVColor(PixelHue,PixelSaturation,PixelValue);
2942   Объявляет — FLinearColor LinearColor = HSVColor.HSVToLinearRGB();
2945   Если ( bAdjustRGBCurve )
2947     Записывает в LinearColor.R значение FMath::Pow(LinearColor.R, Params.AdjustRGBCurve)
2948     Записывает в LinearColor.G значение FMath::Pow(LinearColor.G, Params.AdjustRGBCurve)
2949     Записывает в LinearColor.B значение FMath::Pow(LinearColor.B, Params.AdjustRGBCurve)
2953   Записывает в LinearColor.A значение FMath::Lerp(Params.AdjustMinAlpha, Params.AdjustMaxAlpha, FMath::Clamp(OriginalColor.A, 0.f, 1.f))
2955   Записывает в Colors[i] значение LinearColor
```

<a id="sym-968655"></a>

## ITextureCompressorModule::AdjustImageColors

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2959 · function

```
void ITextureCompressorModule::AdjustImageColors(FImage & Image,const FTextureBuildSettings & InBuildSettings)
```

AST · строки 2959–2994

```
2961 Объявляет — const FColorAdjustmentParameters& InParams = InBuildSettings.ColorAdjustment;
2962 Вызывает check( Image.SizeX > 0 && Image.SizeY > 0 )
2969 Объявляет — bool bAdjustNeeded = NeedAdjustImageColors(InBuildSettings);
2971 Если ( bAdjustNeeded )
2973   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.AdjustImageColors)
2975   Вызывает FImageCore::ImageParallelFor( TEXT("Texture.AdjustImageColorsFunc.PF"),Image, [&](FImageView & ImagePart,int64 RowY) { TArrayView64<FLinearColor> ImageColors = ImagePart.AsRGBA32F(); FLinearColor * First = &ImageColors[0]; int64 Count = ImageColors.Num(); // Use new AdjustColors code only for newly added textures // So existing textures maintain exactly same output as before if (InBuildSettings.bUseNewMipFilter) { AdjustColorsNew(First, Count, InBuildSettings); } else { AdjustColorsOld(First, Count, InBuildSettings); } })
```

<a id="sym-968656"></a>

## ITextureCompressorModule::AdjustImageColors::__anonceceff060c02

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2976 · function

```
ITextureCompressorModule::AdjustImageColors::__anonceceff060c02(FImageView & ImagePart,int64 RowY)
```

Лямбда AST · строки 2976–2992

```
2975 Захват лямбды — [&]
2977 Объявляет — TArrayView64<FLinearColor> ImageColors = ImagePart.AsRGBA32F();
2979 Объявляет — FLinearColor * First = &ImageColors[0];
2980 Объявляет — int64 Count = ImageColors.Num();
2984 Если (InBuildSettings.bUseNewMipFilter)
2986   Вызывает AdjustColorsNew(First, Count, InBuildSettings)
2988 Иначе
2990   Вызывает AdjustColorsOld(First, Count, InBuildSettings)
```

<a id="sym-968657"></a>

## ITextureCompressorModule::DetermineAlphaChannelTransparency

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 2998 · function

```
bool ITextureCompressorModule::DetermineAlphaChannelTransparency(const FTextureBuildSettings & InBuildSettings,const FLinearColor & InChannelMin,const FLinearColor & InChannelMax,bool & bOutAlphaIsTransparent)
```

AST · строки 2998–3089

```
3013 Если (InBuildSettings.bForceNoAlphaChannel)
3015   Записывает в bOutAlphaIsTransparent значение false
3016   Возвращает true
3019 Если (InBuildSettings.bForceAlphaChannel || InBuildSettings.bChromaKeyTexture // If they have a chroma key they are expecting transparency! )
3023   Записывает в bOutAlphaIsTransparent значение true
3024   Возвращает true
3028 Если (InBuildSettings.bHasColorSpaceDefinition)
3037   Если (InBuildSettings.bReplicateRed)
3039     Возвращает false
3043 Если (InBuildSettings.bComputeBokehAlpha)
3046   Записывает в bOutAlphaIsTransparent значение true
3047   Возвращает true
3050 Объявляет — FLinearColor ChannelMinMax[2] = {InChannelMin, InChannelMax};
3054 Если (NeedAdjustImageColors(InBuildSettings))
3056   Если (InBuildSettings.bUseNewMipFilter)
3058     Вызывает AdjustColorsNew(ChannelMinMax, 2, InBuildSettings)
3060   Иначе
3062     Вызывает AdjustColorsOld(ChannelMinMax, 2, InBuildSettings)
3066 Если (InBuildSettings.bReplicateRed)
3068   Записывает в ChannelMinMax[0].A значение ChannelMinMax[0].R
3069   Записывает в ChannelMinMax[1].A значение ChannelMinMax[1].R
3074 Объявляет — const float FloatNonOpaqueAlpha = 254.5f / 255.f;
3076 Объявляет — float MinAlpha = FMath::Min(ChannelMinMax[0].A ,ChannelMinMax[1].A);
3078 Записывает в bOutAlphaIsTransparent значение ( MinAlpha <= FloatNonOpaqueAlpha )
3088 Возвращает true
```

<a id="sym-968658"></a>

## ComputeBokehAlpha

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3096 · function

```
void ComputeBokehAlpha(FImage & Image)
```

AST · строки 3096–3128

```
3098 Вызывает check( Image.SizeX > 0 && Image.SizeY > 0 )
3101 Объявляет — FLinearColor LinearAverage = FImageCore::ComputeImageLinearAverage(Image);
3103 Объявляет — FLinearColor Scale(1, 1, 1, 1);
3107 Объявляет — float RGBLum = (LinearAverage.R + LinearAverage.G + LinearAverage.B) * (1.f/3.0f);
3111 Объявляет — const float LumGoal = 0.25f;
3114 Обновляет Scale операцией *= с LumGoal / FMath::Max(RGBLum, 0.001f)
3117 Вызывает FImageCore::ImageParallelProcessLinearPixels(TEXT("PF.ComputeBokehAlpha"),Image,[&](TArrayView64<FLinearColor> & Colors,int64 RowY) { for( FLinearColor & Color : Colors ) { // Convert to a linear color FLinearColor LinearColor = Color * Scale; float RGBLum = (LinearColor.R + LinearColor.G + LinearColor.B) * (1.f/3.0f); LinearColor.A = FMath::Clamp(RGBLum, 0.0f, 1.0f); Color = LinearColor; } return FImageCore::ProcessLinearPixelsAction::Modified; } )
```

<a id="sym-968659"></a>

## ComputeBokehAlpha::__anonceceff060d02

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3117 · function

```
ComputeBokehAlpha::__anonceceff060d02(TArrayView64<FLinearColor> & Colors,int64 RowY)
```

Лямбда AST · строки 3117–3127

```
3117 Захват лямбды — [&]
3118 Перебор — for( FLinearColor & Color : Colors )
3121   Объявляет — FLinearColor LinearColor = Color * Scale;
3122   Объявляет — float RGBLum = (LinearColor.R + LinearColor.G + LinearColor.B) * (1.f/3.0f);
3123   Записывает в LinearColor.A значение FMath::Clamp(RGBLum, 0.0f, 1.0f)
3124   Записывает в Color значение LinearColor
3126 Возвращает FImageCore::ProcessLinearPixelsAction::Modified
```

<a id="sym-968660"></a>

## ReplicateRedChannel

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3133 · function

```
void ReplicateRedChannel(TArray<FImage> & InOutMipChain)
```

AST · строки 3133–3146

```
3135 Объявляет — const uint32 MipCount = InOutMipChain.Num();
3136 Цикл — for ( uint32 MipIndex = 0; MipIndex < MipCount; ++MipIndex )
3138   Объявляет — FImage& SrcMip = InOutMipChain[MipIndex];
3139   Объявляет — FLinearColor* FirstColor = (&SrcMip.AsRGBA32F()[0]);
3140   Объявляет — FLinearColor* LastColor = FirstColor + SrcMip.GetNumPixels();
3141   Цикл — for ( FLinearColor* Color = FirstColor; Color < LastColor; ++Color )
3143     Записывает в *Color значение FLinearColor( Color->R, Color->R, Color->R, Color->R )
```

<a id="sym-968661"></a>

## ReplicateAlphaChannel

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3151 · function

```
void ReplicateAlphaChannel(TArray<FImage> & InOutMipChain)
```

AST · строки 3151–3164

```
3153 Объявляет — const uint32 MipCount = InOutMipChain.Num();
3154 Цикл — for ( uint32 MipIndex = 0; MipIndex < MipCount; ++MipIndex )
3156   Объявляет — FImage& SrcMip = InOutMipChain[MipIndex];
3157   Объявляет — FLinearColor* FirstColor = (&SrcMip.AsRGBA32F()[0]);
3158   Объявляет — FLinearColor* LastColor = FirstColor + SrcMip.GetNumPixels();
3159   Цикл — for ( FLinearColor* Color = FirstColor; Color < LastColor; ++Color )
3161     Записывает в *Color значение FLinearColor( Color->A, Color->A, Color->A, Color->A )
```

<a id="sym-968662"></a>

## FlipGreenChannel

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3170 · function

```
void FlipGreenChannel(FImage & Image)
```

AST · строки 3170–3178

```
3172 Объявляет — FLinearColor* FirstColor = (&Image.AsRGBA32F()[0]);
3173 Объявляет — FLinearColor* LastColor = FirstColor + (Image.SizeX * Image.SizeY * Image.NumSlices);
3174 Цикл — for ( FLinearColor* Color = FirstColor; Color < LastColor; ++Color )
3176   Записывает в Color->G значение 1.0f - FMath::Clamp(Color->G, 0.0f, 1.0f)
```

<a id="sym-968663"></a>

## ApplyYCoCgBlockScale

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3181 · function

```
void ApplyYCoCgBlockScale(TArray<FImage> & InOutMipChain)
```

AST · строки 3181–3237

```
3183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.ApplyYCoCgBlockScale)
3185 Объявляет — const uint32 MipCount = InOutMipChain.Num();
3186 Цикл — for (uint32 MipIndex = 0; MipIndex < MipCount; ++MipIndex)
3188   Объявляет — FImage& SrcMip = InOutMipChain[MipIndex];
3189   Объявляет — FLinearColor* FirstColor = (&SrcMip.AsRGBA32F()[0]);
3191   Объявляет — int32 BlockWidthX = SrcMip.SizeX / 4;
3192   Объявляет — int32 BlockWidthY = SrcMip.SizeY / 4;
3194   Цикл — for (int32 Slice = 0; Slice < SrcMip.NumSlices; ++Slice)
3196     Объявляет — FLinearColor* SliceFirstColor = FirstColor + SrcMip.GetSliceNumPixels() * Slice;
3198     Цикл — for (int32 Y = 0; Y < BlockWidthY; ++Y)
3200       Объявляет — FLinearColor* RowFirstColor = SliceFirstColor + Y * 4 * (int64) SrcMip.SizeX;
3202       Цикл — for (int32 X = 0; X < BlockWidthX; ++X)
3204         Объявляет — FLinearColor* BlockFirstColor = RowFirstColor + (X * 4);
3207         Объявляет — float MaxComponent = 0.f;
3208         Цикл — for (int32 BlockY = 0; BlockY < 4; ++BlockY)
3210           Объявляет — FLinearColor* Color = BlockFirstColor + BlockY * SrcMip.SizeX;
3211           Цикл — for (int32 BlockX = 0; BlockX < 4; ++BlockX, ++Color)
3213             Записывает в MaxComponent значение FMath::Max(FMath::Abs(Color->R - 128.f / 255.f), MaxComponent)
3214             Записывает в MaxComponent значение FMath::Max(FMath::Abs(Color->G - 128.f / 255.f), MaxComponent)
3218         Объявляет — const float Scale = (MaxComponent < 32.f / 255.f) ? 4.f : (MaxComponent < 64.f / 255.f) ? 2.f : 1.f;
3219         Объявляет — const float OutB = (Scale - 1.f) * 8.f / 255.f;
3222         Цикл — for (int32 BlockY = 0; BlockY < 4; ++BlockY)
3224           Объявляет — FLinearColor* Color = BlockFirstColor + BlockY * SrcMip.SizeX;
3225           Цикл — for (int32 BlockX = 0; BlockX < 4; ++BlockX, ++Color)
3227             Объявляет — const float OutR = (Color->R - 128.f / 255.f) * Scale + 128.f / 255.f;
3228             Объявляет — const float OutG = (Color->G - 128.f / 255.f) * Scale + 128.f / 255.f;
3230             Записывает в *Color значение FLinearColor(OutR, OutG, OutB, Color->A)
```

<a id="sym-968664"></a>

## CompositeNormalLengthToRoughness

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3259 · function

```
float CompositeNormalLengthToRoughness(const float LengthN,float Roughness,float CompositePower)
```

AST · строки 3259–3284

```
3261 Объявляет — float Variance = ( 1.0f - LengthN ) / LengthN;
3262 Записывает в Variance значение Variance - 0.00004f
3263 Если ( Variance <= 0.f )
3265   Возвращает Roughness
3268 Обновляет Variance операцией *= с CompositePower
3270 Ветка препроцессора — #if 0
3271   Объявляет — float Power = RoughnessToSpecularPower( Roughness );
3272   Записывает в Power значение Power / ( 1.0f + Variance * Power )
3273   Записывает в Roughness значение SpecularPowerToRoughness( Power )
3274   Ветка препроцессора — #else
3276     Объявляет — float a = Roughness * Roughness;
3277     Объявляет — float a2 = a * a;
3278     Объявляет — float B = 2.0f * Variance * (a2 - 1.0f);
3279     Записывает в a2 значение ( B - a2 ) / ( B - 1.0f )
3280     Записывает в Roughness значение FMath::Pow( a2, 0.25f )
3283 Возвращает Roughness
```

<a id="sym-968665"></a>

## CompositeNormalToRoughness

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3286 · function

```
float CompositeNormalToRoughness(const FLinearColor & NormalColor,float Roughness,float CompositePower)
```

AST · строки 3286–3294

```
3288 Объявляет — FVector3f Normal = FVector3f(NormalColor.R * 2.0f - 1.0f, NormalColor.G * 2.0f - 1.0f, NormalColor.B * 2.0f - 1.0f);
3291 Объявляет — float LengthN = FMath::Min( Normal.Size(), 1.0f );
3293 Возвращает CompositeNormalLengthToRoughness(LengthN,Roughness,CompositePower)
```

<a id="sym-968666"></a>

## ApplyCompositeTexture

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3298 · function

```
bool ApplyCompositeTexture(FImage & DestRoughness,const FImage & SourceNormals,uint8 CompositeTextureMode,float CompositePower)
```

AST · строки 3298–3396

```
3300 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.ApplyCompositeTexture)
3302 Объявляет — FLinearColor* FirstColor = (&DestRoughness.AsRGBA32F()[0]);
3304 Объявляет — float* TargetValuePtr;
3306 Выбор ветви — switch((ECompositeTextureMode)CompositeTextureMode)
3308   Ветка CTM_NormalRoughnessToRed
3309     Записывает в TargetValuePtr значение &FirstColor->R
3310     Выходит из ближайшего цикла или switch — break;
3311   Ветка CTM_NormalRoughnessToGreen
3312     Записывает в TargetValuePtr значение &FirstColor->G
3313     Выходит из ближайшего цикла или switch — break;
3314   Ветка CTM_NormalRoughnessToBlue
3315     Записывает в TargetValuePtr значение &FirstColor->B
3316     Выходит из ближайшего цикла или switch — break;
3317   Ветка CTM_NormalRoughnessToAlpha
3318     Записывает в TargetValuePtr значение &FirstColor->A
3319     Выходит из ближайшего цикла или switch — break;
3320   Ветка default
3321     Вызывает UE_LOGF(LogTextureCompressor, Error, "Invalid CompositeTextureMode")
3322     Возвращает false
3325 Если ( DestRoughness.SizeX == SourceNormals.SizeX && DestRoughness.SizeY == SourceNormals.SizeY && DestRoughness.NumSlices == SourceNormals.NumSlices )
3328   Объявляет — int64 Count = (int64) DestRoughness.SizeX * DestRoughness.SizeY * DestRoughness.NumSlices;
3330   Объявляет — const FLinearColor* NormalColors = (&SourceNormals.AsRGBA32F()[0]);
3332   Цикл — for ( int64 i=0; i<Count; i++ )
3334     Объявляет — const FLinearColor & NormalColor = NormalColors[i];
3336     Объявляет — float Roughness = TargetValuePtr[i*4];
3337     Записывает в TargetValuePtr[i*4] значение CompositeNormalToRoughness(NormalColor,Roughness,CompositePower)
3340 Иначе
3344   Если ( SourceNormals.NumSlices != 1 || DestRoughness.NumSlices != 1 )
3347     Вызывает UE_LOGF(LogTextureCompressor, Warning, "CompositeTexture XY sizes don't match, stretch not supported because slice count is not 1 : %d vs %d", SourceNormals.NumSlices,DestRoughness.NumSlices)
3349     Возвращает false
3352   Объявляет — TArray64<float> SourceNormalLengths;
3355   Объявляет — int64 SourceNormalCount = (int64) SourceNormals.SizeX * SourceNormals.SizeY;
3356   Вызывает SourceNormalLengths.SetNum(SourceNormalCount)
3358   Объявляет — const FLinearColor* NormalColors = (&SourceNormals.AsRGBA32F()[0]);
3360   Цикл — for ( int64 i=0; i<SourceNormalCount; i++ )
3362     Объявляет — const FLinearColor & NormalColor = NormalColors[i];
3364     Объявляет — FVector3f Normal = FVector3f(NormalColor.R * 2.0f - 1.0f, NormalColor.G * 2.0f - 1.0f, NormalColor.B * 2.0f - 1.0f);
3366     Объявляет — float LengthN = FMath::Min( Normal.Size(), 1.0f );
3368     Записывает в SourceNormalLengths[i] значение LengthN
3373   Объявляет — const float * SourceNormalLengthsPlane = &SourceNormalLengths[0];
3375   Объявляет — float InvDestW = 1.f/(float)DestRoughness.SizeX;
3376   Объявляет — float InvDestH = 1.f/(float)DestRoughness.SizeY;
3378   Цикл — for( int64 DestY=0; DestY< DestRoughness.SizeY; DestY++)
3380     Объявляет — float V = ((float)DestY + 0.5f) * InvDestH;
3381     Цикл — for( int64 DestX=0; DestX< DestRoughness.SizeX; DestX++)
3383       Объявляет — float U = ((float)DestX + 0.5f) * InvDestW;
3386       Объявляет — const float NormalLength = LookupFloatBilinearUV(SourceNormalLengthsPlane,SourceNormals.SizeX,SourceNormals.SizeY,U,V);
3388       Объявляет — float Roughness = *TargetValuePtr;
3389       Записывает в *TargetValuePtr значение CompositeNormalLengthToRoughness(NormalLength,Roughness,CompositePower)
3390       Обновляет TargetValuePtr операцией += с 4
3395 Возвращает true
```

<a id="sym-968667"></a>

## FTextureBuildSettings::GetEncodedTextureDescriptionWithPixelFormat

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3402 · function

```
void FTextureBuildSettings::GetEncodedTextureDescriptionWithPixelFormat(FEncodedTextureDescription * OutTextureDescription,EPixelFormat InEncodedPixelFormat,int32 InEncodedMip0SizeX,int32 InEncodedMip0SizeY,int32 InEncodedMip0NumSlices,int32 InMipCount) const
```

AST · строки 3402–3430

```
3404 Объявляет — FEncodedTextureDescription& TextureDescription = *OutTextureDescription;
3405 Записывает в TextureDescription значение FEncodedTextureDescription()
3406 Записывает в TextureDescription.bCubeMap значение bCubemap
3407 Записывает в TextureDescription.bTextureArray значение bTextureArray
3408 Записывает в TextureDescription.bVolumeTexture значение bVolume
3409 Записывает в TextureDescription.NumMips значение IntCastChecked<uint8>(InMipCount)
3410 Записывает в TextureDescription.PixelFormat значение InEncodedPixelFormat
3412 Записывает в TextureDescription.TopMipSizeX значение InEncodedMip0SizeX
3413 Записывает в TextureDescription.TopMipSizeY значение InEncodedMip0SizeY
3414 Записывает в TextureDescription.TopMipVolumeSizeZ значение bVolume ? InEncodedMip0NumSlices : 1
3415 Если (bTextureArray)
3417   Если (bCubemap)
3419     Записывает в TextureDescription.ArraySlices значение InEncodedMip0NumSlices / 6
3421   Иначе
3423     Записывает в TextureDescription.ArraySlices значение InEncodedMip0NumSlices
3426 Иначе
3428   Записывает в TextureDescription.ArraySlices значение 1
```

<a id="sym-968668"></a>

## FTextureBuildSettings::GetOpenColorIOVersion

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3432 · function

```
uint32 FTextureBuildSettings::GetOpenColorIOVersion()
```

Возвращает результат OpenColorIOWrapper::GetVersionHex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3432–3435

```
3434 Возвращает OpenColorIOWrapper::GetVersionHex()
```

<a id="sym-968669"></a>

## FTextureBuildSettings::GetEncodedTextureDescription

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3437 · function

```
void FTextureBuildSettings::GetEncodedTextureDescription(FEncodedTextureDescription * OutTextureDescription,const ITextureFormat * InTextureFormat,int32 InEncodedMip0SizeX,int32 InEncodedMip0SizeY,int32 InEncodedMip0NumSlices,int32 InMipCount,bool bInImageHasAlphaChannel) const
```

AST · строки 3437–3441

```
3439 Объявляет — EPixelFormat EncodedPixelFormat = InTextureFormat->GetEncodedPixelFormat(*this, bInImageHasAlphaChannel);
3440 Вызывает GetEncodedTextureDescriptionWithPixelFormat(OutTextureDescription, EncodedPixelFormat, InEncodedMip0SizeX, InEncodedMip0SizeY, InEncodedMip0NumSlices, InMipCount)
```

<a id="sym-968670"></a>

## FTextureBuildSettings::GetEncodedTextureDescriptionFromSourceMips

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3443 · function

```
bool FTextureBuildSettings::GetEncodedTextureDescriptionFromSourceMips(FEncodedTextureDescription * OutTextureDescription,const ITextureFormat * InTextureFormat,int32 InSourceMip0SizeX,int32 InSourceMip0SizeY,int32 InSourceMip0NumSlices,int32 InSourceMipCount,bool bInImageHasAlphaChannel) const
```

AST · строки 3443–3459

```
3448 Объявляет — int32 EncodedSizeX, EncodedSizeY, EncodedNumSlices, EncodedMipCount;
3449 Если (!GetOutputMipInfo( InSourceMip0SizeX, InSourceMip0SizeY, InSourceMip0NumSlices, InSourceMipCount, EncodedSizeX, EncodedSizeY, EncodedNumSlices, EncodedMipCount))
3453   Возвращает false
3456 Объявляет — EPixelFormat EncodedPixelFormat = InTextureFormat->GetEncodedPixelFormat(*this, bInImageHasAlphaChannel);
3457 Вызывает GetEncodedTextureDescriptionWithPixelFormat(OutTextureDescription, EncodedPixelFormat, EncodedSizeX, EncodedSizeY, EncodedNumSlices, EncodedMipCount)
3458 Возвращает true
```

<a id="sym-968671"></a>

## CompressMipChain

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3462 · function

```
bool CompressMipChain(const ITextureFormat * TextureFormat,TArray<FImage> & MipChain,const FTextureBuildSettings & Settings,const bool bImageHasAlphaChannel,FStringView DebugTexturePathName,TArray<FCompressedImage2D> & OutMips,uint32 & OutNumMipsInTail,uint32 & OutExtData)
```

AST с фрагментами · строки 3462–3626

```
3472 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressMipChain)
3475 Объявляет — FEncodedTextureExtendedData ExtendedData;
3476 Объявляет — FEncodedTextureDescription TextureDescription;
3477 Вызывает Settings.GetEncodedTextureDescription(&TextureDescription, TextureFormat, MipChain[0].SizeX, MipChain[0].SizeY, MipChain[0].NumSlices, MipChain.Num(), bImageHasAlphaChannel)
3479 Записывает в ExtendedData значение TextureFormat->GetExtendedDataForTexture(TextureDescription, Settings.LODBias)
3480 Записывает в OutNumMipsInTail значение ExtendedData.NumMipsInTail
3481 Записывает в OutExtData значение ExtendedData.ExtData
3484 Объявляет — int32 MipCount = MipChain.Num();
3485 Вызывает check(MipCount >= (int32)ExtendedData.NumMipsInTail)
3488 Объявляет — const int32 MinAsyncCompressionSize = 512;
3489 Объявляет — const bool bAllowParallelBuild = TextureFormat->AllowParallelBuild();
3490 Объявляет — bool bCompressionSucceeded = true;
3495 Объявляет — int32 FirstMipTailIndex = MipCount - 1;
3496 Объявляет — int32 MipTailCount = 1;
3498 Если (ExtendedData.NumMipsInTail > 1)
3500   Записывает в MipTailCount значение ExtendedData.NumMipsInTail
3501   Записывает в FirstMipTailIndex значение MipCount - MipTailCount
3504 Объявляет — uint32 StartCycles = FPlatformTime::Cycles();
3511 Вызывает OutMips.SetNum(MipCount)
3513 Объявляет — FIntVector3 Mip0Dimensions = TextureDescription.GetMipDimensions(0);
3514 Объявляет — int32 Mip0NumSlicesNoDepth = TextureDescription.GetNumSlices_NoDepth();
3516 Объявляет — UE::Tasks::FCancellationToken* CancellationToken = UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken();
3518 Объявляет — auto ProcessMips = [&TextureFormat, &MipChain, &OutMips, &Mip0Dimensions, Mip0NumSlicesNoDepth, FirstMipTailIndex, MipTailCount, ExtData = ExtendedData.ExtData, &Settings, &DebugTexturePathName, bImageHasAlphaChannel, CancellationToken](int32 MipBegin, int32 MipEnd) { bool bSuccess = true; UE::Tasks::FCancellationTokenScope CancellationScope(CancellationToken); for (int32 MipIndex = MipBegin; MipIndex < MipEnd; ++MipIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressImage); // We always compress 1 mip at a time, unless the platform requests that the mip tail // gets packed in to a single mip level (NumMipsInTail). int32 MipsToCompress = 1; if (MipIndex == FirstMipTailIndex) { MipsToCompress = MipTailCount; } if (CancellationToken && CancellationToken->IsCanceled()) { bSuccess = false; } else { bSuccess = bSuccess && TextureFormat->CompressImageEx( &MipChain[MipIndex], MipsToCompress, Settings, Mip0Dimensions, Mip0NumSlicesNoDepth, MipIndex, OutMips.Num(), DebugTexturePathName, bImageHasAlphaChannel, ExtData, OutMips[MipIndex] ); } { TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressImage.Free); // CompressImageEx can free images as it works on them // go ahead and always immediately free here for consistency MipChain[MipIndex].FreeData(true); } } return bSuccess; };
3570 Если (bAllowParallelBuild && FirstMipTailIndex > 0 && FMath::Min(MipChain[0].SizeX, MipChain[0].SizeY) >= MinAsyncCompressionSize)
3575   Объявляет — auto AsyncTask = UE::Tasks::Launch(TEXT("Texture.CompressLowerMips"), [&ProcessMips, FirstMipTailIndex]() { TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressLowerMips); return ProcessMips(1, FirstMipTailIndex + 1); }, LowLevelTasks::ETaskPriority::BackgroundNormal //IsInGameThread() ? ETaskPriority::Normal : ETaskPriority::BackgroundNormal // ?? );
3586   Записывает в bCompressionSucceeded значение ProcessMips(0, 1)
3587   Обновляет bCompressionSucceeded операцией &= с AsyncTask.GetResult()
3589 Иначе
3592   Записывает в bCompressionSucceeded значение ProcessMips(0, FirstMipTailIndex + 1)
3596 Цикл — for (int32 MipIndex = FirstMipTailIndex + 1; MipIndex < MipCount; ++MipIndex)
3598   Объявляет — FCompressedImage2D& PrevMip = OutMips[MipIndex - 1];
3599   Объявляет — FCompressedImage2D& DestMip = OutMips[MipIndex];
3600   Записывает в DestMip.SizeX значение FMath::Max(1, PrevMip.SizeX >> 1)
3601   Записывает в DestMip.SizeY значение FMath::Max(1, PrevMip.SizeY >> 1)
3602   Записывает в DestMip.NumSlicesWithDepth значение Settings.bVolume ? FMath::Max(1, PrevMip.NumSlicesWithDepth >> 1) : PrevMip.NumSlicesWithDepth
3603   Записывает в DestMip.PixelFormat значение PrevMip.PixelFormat
3606 Если (!bCompressionSucceeded)
3608   Вызывает OutMips.Empty()
3611 Если (CancellationToken && CancellationToken->IsCanceled())
3613   Возвращает false
3616 Объявляет — uint32 EndCycles = FPlatformTime::Cycles();
3617 Вызывает UE_LOGF(LogTextureCompressor,Verbose,"Compressed %dx%dx%d %ls in %fms", MipChain[0].SizeX, MipChain[0].SizeY, MipChain[0].NumSlices, *Settings.TextureFormatName.ToString(), FPlatformTime::ToMilliseconds( EndCycles-StartCycles ) )
3625 Возвращает bCompressionSucceeded
```

<a id="sym-968672"></a>

## CompressMipChain::__anonceceff060e02

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3520 · function

```
CompressMipChain::__anonceceff060e02(int32 MipBegin, int32 MipEnd)
```

Лямбда AST · строки 3520–3568

```
3519 Захват лямбды — [&TextureFormat, &MipChain, &OutMips, &Mip0Dimensions, Mip0NumSlicesNoDepth, FirstMipTailIndex, MipTailCount, ExtData = ExtendedData.ExtData, &Settings, &DebugTexturePathName, bImageHasAlphaChannel, CancellationToken]
3521 Объявляет — bool bSuccess = true;
3523 Объявляет — UE::Tasks::FCancellationTokenScope CancellationScope(CancellationToken);
3525 Цикл — for (int32 MipIndex = MipBegin; MipIndex < MipEnd; ++MipIndex)
3527   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressImage)
3531   Объявляет — int32 MipsToCompress = 1;
3532   Если (MipIndex == FirstMipTailIndex)
3534     Записывает в MipsToCompress значение MipTailCount
3537   Если (CancellationToken && CancellationToken->IsCanceled())
3539     Записывает в bSuccess значение false
3541   Иначе
3543     Записывает в bSuccess значение bSuccess && TextureFormat->CompressImageEx( &MipChain[MipIndex], MipsToCompress, Settings, Mip0Dimensions, Mip0NumSlicesNoDepth, MipIndex, OutMips.Num(), DebugTexturePathName, bImageHasAlphaChannel, ExtData, OutMips[MipIndex] )
3559   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressImage.Free)
3563   Вызывает MipChain[MipIndex].FreeData(true)
3567 Возвращает bSuccess
```

<a id="sym-968673"></a>

## CompressMipChain::__anonceceff060f02

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3577 · function

```
CompressMipChain::__anonceceff060f02()
```

Лямбда AST · строки 3577–3580

```
3576 Захват лямбды — [&ProcessMips, FirstMipTailIndex]
3578 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CompressLowerMips)
3579 Возвращает ProcessMips(1, FirstMipTailIndex + 1)
```

<a id="sym-968674"></a>

## NormalizeMip

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3629 · function

```
void NormalizeMip(FImage & InOutMip)
```

AST · строки 3629–3666

```
3631 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.NormalizeMip)
3634 Объявляет — const FVector NormalIfZero(0.f,0.f,1.f);
3636 Объявляет — int64 NumPixels = InOutMip.GetNumPixels();
3637 Объявляет — int64 NumPixelsEachJob;
3638 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(NumPixelsEachJob,NumPixels);
3640 Объявляет — FLinearColor * ImageColors = InOutMip.AsRGBA32F().GetData();
3642 Вызывает ParallelFor( TEXT("Texture.NormalizeMip.PF"),NumJobs,1, [&](int32 Index) { int64 StartIndex = Index * NumPixelsEachJob; int64 EndIndex = FMath::Min(StartIndex + NumPixelsEachJob, NumPixels); for (int64 i = StartIndex; i < EndIndex; ++i) { // @todo Oodle: SIMD NormalizeColors FLinearColor& Color = ImageColors[i]; // this uses doubles due to FVector :( FVector Normal(Color.R * 2.0f - 1.0f, Color.G * 2.0f - 1.0f, Color.B * 2.0f - 1.0f); // GetSafeNormal returns Vec(0,0,0) by default for tiny input, instead return flat/up Normal = Normal.GetSafeNormal(UE_SMALL_NUMBER,NormalIfZero); Color = FLinearColor( static_cast<float>(Normal.X * 0.5f + 0.5f), static_cast<float>(Normal.Y * 0.5f + 0.5f), static_cast<float>(Normal.Z * 0.5f + 0.5f), Color.A); } }, EParallelForFlags::Unbalanced)
```

<a id="sym-968675"></a>

## NormalizeMip::__anonceceff061002

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3643 · function

```
NormalizeMip::__anonceceff061002(int32 Index)
```

Лямбда AST · строки 3643–3665

```
3642 Захват лямбды — [&]
3644 Объявляет — int64 StartIndex = Index * NumPixelsEachJob;
3645 Объявляет — int64 EndIndex = FMath::Min(StartIndex + NumPixelsEachJob, NumPixels);
3646 Цикл — for (int64 i = StartIndex; i < EndIndex; ++i)
3650   Объявляет — FLinearColor& Color = ImageColors[i];
3654   Объявляет — FVector Normal(Color.R * 2.0f - 1.0f, Color.G * 2.0f - 1.0f, Color.B * 2.0f - 1.0f);
3657   Записывает в Normal значение Normal.GetSafeNormal(UE_SMALL_NUMBER,NormalIfZero)
3659   Записывает в Color значение FLinearColor( static_cast<float>(Normal.X * 0.5f + 0.5f), static_cast<float>(Normal.Y * 0.5f + 0.5f), static_cast<float>(Normal.Z * 0.5f + 0.5f), Color.A)
```

<a id="sym-968676"></a>

## FTextureBuildSettings::GetOutputMipInfo

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3668 · function

```
bool FTextureBuildSettings::GetOutputMipInfo(int32 InMip0SizeX,int32 InMip0SizeY,int32 InMip0NumSlices,int32 InExistingMipCount,int32 & OutMip0SizeX,int32 & OutMip0SizeY,int32 & OutMip0NumSlices,int32 & OutMipCount) const
```

AST · строки 3668–3790

```
3675 Если (this->bCPUAccessible)
3678   Объявляет — FImageInfo PlaceholderInfo;
3679   Вызывает UE::TextureBuildUtilities::GetPlaceholderTextureImageInfo(&PlaceholderInfo)
3680   Записывает в OutMip0SizeX значение PlaceholderInfo.SizeX
3681   Записывает в OutMip0SizeY значение PlaceholderInfo.SizeY
3682   Записывает в OutMip0NumSlices значение PlaceholderInfo.NumSlices
3683   Записывает в OutMipCount значение 1
3684   Возвращает true
3687 Объявляет — int32 BaseSizeX = InMip0SizeX;
3688 Объявляет — int32 BaseSizeY = InMip0SizeY;
3689 Объявляет — int32 BaseSizeZ = this->bVolume ? InMip0NumSlices : 1;
3691 Объявляет — ETexturePowerOfTwoSetting::Type PowerOfTwoModeLocal = (ETexturePowerOfTwoSetting::Type)this->PowerOfTwoMode;
3692 Если (this->MipGenSettings != TMGS_LeaveExistingMips && PowerOfTwoModeLocal != ETexturePowerOfTwoSetting::None)
3695   Объявляет — int32 TargetSizeX, TargetSizeY, TargetSizeZ;
3696   Объявляет — bool NeedsAdjustment = UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize(BaseSizeX, BaseSizeY, BaseSizeZ, this->bVolume, PowerOfTwoModeLocal, this->ResizeDuringBuildX, this->ResizeDuringBuildY, TargetSizeX, TargetSizeY, TargetSizeZ);
3697   Если (NeedsAdjustment)
3700     Записывает в InExistingMipCount значение 1
3701     Записывает в BaseSizeX значение TargetSizeX
3702     Записывает в BaseSizeY значение TargetSizeY
3703     Записывает в BaseSizeZ значение TargetSizeZ
3710 Если (this->bLongLatSource == false)
3714   Объявляет — int32 GeneratedMipCount = FImageCoreUtils::GetMipCountFromDimensions(BaseSizeX, BaseSizeY, BaseSizeZ, this->bVolume);
3715   Объявляет — int32 i = 0;
3716   Цикл — for (; i < GeneratedMipCount; i++)
3721     Объявляет — int32 MipSizeX = FMath::Max<uint32>(1, BaseSizeX >> i);
3722     Объявляет — int32 MipSizeY = FMath::Max<uint32>(1, BaseSizeY >> i);
3723     Объявляет — int32 MipSizeZ = this->bVolume ? FMath::Max<uint32>(1, BaseSizeZ >> i) : BaseSizeZ;
3725     Если ((uint32)MipSizeX <= this->MaxTextureResolution && (uint32)MipSizeY <= this->MaxTextureResolution)
3728       Записывает в BaseSizeX значение MipSizeX
3729       Записывает в BaseSizeY значение MipSizeY
3730       Записывает в BaseSizeZ значение MipSizeZ
3731       Выходит из ближайшего цикла или switch — break;
3735   Если (this->Downscale > 1.0f)
3737     Объявляет — int32 DownscaledSizeX = 0, DownscaledSizeY = 0;
3738     Вызывает GetDownscaleFinalSizeAndClampedDownscale(BaseSizeX, BaseSizeY, FTextureDownscaleSettings(*this), DownscaledSizeX, DownscaledSizeY)
3740     Если (this->bVolume)
3742       Вызывает UE_LOGF(LogTextureCompressor, Error, "Downscaling volumes not yet supported - should have been handled in GetTextureBuildSettings!")
3743       Возвращает false
3746     Записывает в BaseSizeX значение DownscaledSizeX
3747     Записывает в BaseSizeY значение DownscaledSizeY
3751   Если (this->bVolume == false)
3753     Записывает в OutMip0NumSlices значение InMip0NumSlices
3755   Иначе
3757     Записывает в OutMip0NumSlices значение BaseSizeZ
3760 Иначе
3762   Объявляет — uint32 LongLatCubemapExtents = UE::TextureBuildUtilities::ComputeLongLatCubemapExtents(BaseSizeX, this->MaxTextureResolution);
3763   Записывает в BaseSizeX значение LongLatCubemapExtents
3764   Записывает в BaseSizeY значение LongLatCubemapExtents
3765   Записывает в OutMip0NumSlices значение 6 * InMip0NumSlices
3769 Записывает в OutMip0SizeX значение BaseSizeX
3770 Записывает в OutMip0SizeY значение BaseSizeY
3772 Если (this->MipGenSettings == TMGS_NoMipmaps)
3774   Записывает в OutMipCount значение 1
3775   Возвращает true
3779 Если (this->MipGenSettings == TMGS_LeaveExistingMips && InExistingMipCount == 1)
3782   Записывает в OutMipCount значение 1
3783   Возвращает true
3788 Записывает в OutMipCount значение FImageCoreUtils::GetMipCountFromDimensions(BaseSizeX, BaseSizeY, BaseSizeZ, this->bVolume)
3789 Возвращает true
```

<a id="sym-968677"></a>

## FTextureCompressorModule::FTextureCompressorModule

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3799 · function

```
FTextureCompressorModule::FTextureCompressorModule()
```

AST · строки 3799–3801

```
3800 Пустое тело функции.
```

<a id="sym-968678"></a>

## FTextureCompressorModule::ComputeMipChainHash

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3807 · function

```
uint64 FTextureCompressorModule::ComputeMipChainHash(const TArray<FImage> & IntermediateMipChain)
```

AST · строки 3807–3861

```
3809 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.ComputeMipChainHash)
3811 Объявляет — TArray<UE::Tasks::TTask<FXxHash64>, TInlineAllocator<16>> MipHashTasks;
3812 Вызывает MipHashTasks.Reserve(IntermediateMipChain.Num())
3814 Объявляет — TArray<FXxHash64> MipHashResults;
3815 Вызывает MipHashResults.Reserve(IntermediateMipChain.Num())
3819 Объявляет — FXxHash64Builder MipHashBuilder;
3820 Перебор — for (const FImage& Mip : IntermediateMipChain)
3822   Объявляет — const FImageInfo* Info = &Mip;
3824   Вызывает MipHashBuilder.Update(&Info->SizeX, sizeof(Info->SizeX))
3825   Вызывает MipHashBuilder.Update(&Info->SizeY, sizeof(Info->SizeY))
3826   Вызывает MipHashBuilder.Update(&Info->NumSlices, sizeof(Info->NumSlices))
3827   Вызывает MipHashBuilder.Update(&Info->Format, sizeof(Info->Format))
3828   Вызывает MipHashBuilder.Update(&Info->GammaSpace, sizeof(Info->GammaSpace))
3830   Вызывает check( Mip.RawData.Num() != 0 )
3832   Объявляет — const int64 ChunkSize = 256*1024;
3833   Объявляет — auto MipMem = MakeMemoryView(Mip.RawData);
3835   Если ( Mip.RawData.Num() >= ChunkSize )
3838     Вызывает MipHashTasks.Add(UE::Tasks::Launch(TEXT("ComputeMipChainHash"), [MipMem] { return FXxHash64::HashBufferChunked(MipMem, ChunkSize); }))
3840   Иначе
3843     Вызывает MipHashResults.Add( FXxHash64::HashBufferChunked(MipMem, ChunkSize) )
3848 Перебор — for (UE::Tasks::TTask<FXxHash64>& HashTask : MipHashTasks)
3850   Объявляет — FXxHash64 MipHash = HashTask.GetResult();
3851   Вызывает MipHashBuilder.Update(&MipHash.Hash, sizeof(MipHash.Hash))
3855 Перебор — for (const FXxHash64 & MipHash : MipHashResults)
3857   Вызывает MipHashBuilder.Update(&MipHash.Hash, sizeof(MipHash.Hash))
3860 Возвращает MipHashBuilder.Finalize().Hash
```

<a id="sym-968679"></a>

## FTextureCompressorModule::ComputeMipChainHash::__anonceceff061102

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3838 · function

```
FTextureCompressorModule::ComputeMipChainHash::__anonceceff061102
```

Лямбда AST · строки 3838–3838

```
3838 Захват лямбды — [MipMem]
3838 Возвращает FXxHash64::HashBufferChunked(MipMem, ChunkSize)
```

<a id="sym-968680"></a>

## FTextureCompressorModule::BuildTexture

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 3864 · function

```
bool FTextureCompressorModule::BuildTexture(TArray<FImage> & SourceMips,TArray<FImage> & AssociatedNormalSourceMips,const FTextureBuildSettings & BuildSettings,FStringView DebugTexturePathName,TArray<FCompressedImage2D> & OutTextureMips,uint32 & OutNumMipsInTail,uint32 & OutExtData,UE::TextureBuildUtilities::FTextureBuildMetadata * OutMetadata)
```

AST · строки 3864–4109

```
3877 Объявляет — const ITextureFormat* TextureFormat = nullptr;
3879 Объявляет — ITextureFormatManagerModule* TFM = GetTextureFormatManager();
3880 Если (TFM)
3882   Записывает в TextureFormat значение TFM->FindTextureFormat(BuildSettings.TextureFormatName)
3884 Если (TextureFormat == nullptr)
3886   Вызывает UE_LOGF(LogTextureCompressor, Warning, "Failed to find compressor for texture format '%ls'. [%.*ls]", *BuildSettings.TextureFormatName.ToString(), DebugTexturePathName.Len(),DebugTexturePathName.GetData() )
3892   Возвращает false
3895 Объявляет — TStringBuilder<32> AlphaLogs;
3896 Объявляет — const bool bDoDetailedAlphaLogging = CVarDetailedMipAlphaLogging.GetValueOnAnyThread() != 0;
3902 Объявляет — TArray<FImage> IntermediateMipChain;
3904 Объявляет — bool bSourceMipsExpectAlpha = false;
3905 Если (bDoDetailedAlphaLogging)
3907   Вызывает AlphaLogs.Append(DebugTexturePathName)
3909   Записывает в bSourceMipsExpectAlpha значение FImageCore::DetectAlphaChannel(SourceMips[0])
3911   Вызывает AlphaLogs.Appendf(TEXT("\nSource Mips: %d / Analyzed: %d (%s)"), bSourceMipsExpectAlpha, BuildSettings.bHasTransparentAlpha, BuildSettings.bKnowAlphaTransparency ? TEXT("valid") : TEXT("INVALID"))
3914 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
3916   Возвращает false
3921 Объявляет — const bool bNeedLinearize = !TextureFormat->CanAcceptNonF32Source(BuildSettings.TextureFormatName) || AssociatedNormalSourceMips.Num() != 0;
3922 Если (!BuildTextureMips(SourceMips, BuildSettings, bNeedLinearize, bDoDetailedAlphaLogging ? &AlphaLogs : nullptr, IntermediateMipChain, DebugTexturePathName))
3924   Возвращает false
3927 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
3929   Возвращает false
3932 Вызывает SourceMips.Empty()
3935 Если (AssociatedNormalSourceMips.Num())
3937   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.AssociatedNormalSourceMips)
3942   Объявляет — TArray<FImage> IntermediateAssociatedNormalSourceMipChain;
3944   Объявляет — FTextureBuildSettings DefaultSettings;
3951   Записывает в DefaultSettings.MipSharpening значение -3.5f
3953   Записывает в DefaultSettings.SharpenMipKernelSize значение 6
3954   Записывает в DefaultSettings.bApplyKernelToTopMip значение true
3958   Записывает в DefaultSettings.bRenormalizeTopMip значение true
3959   Записывает в DefaultSettings.bNormalizeNormals значение false
3962   Записывает в DefaultSettings.bUseNewMipFilter значение BuildSettings.bUseNewMipFilter
3964   Если (!BuildTextureMips(AssociatedNormalSourceMips, DefaultSettings, true, bDoDetailedAlphaLogging ? &AlphaLogs : nullptr, IntermediateAssociatedNormalSourceMipChain, DebugTexturePathName))
3966     Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
3968       Возвращает false
3971     Вызывает UE_LOGF(LogTextureCompressor, Warning, "Failed to generate texture mips for composite texture [%.*ls]", DebugTexturePathName.Len(),DebugTexturePathName.GetData())
3974     Возвращает false
3977   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
3979     Возвращает false
3982   Вызывает AssociatedNormalSourceMips.Empty()
3984   Если (!ApplyCompositeTextureToMips(IntermediateMipChain, IntermediateAssociatedNormalSourceMipChain, BuildSettings.CompositeTextureMode, BuildSettings.CompositePower, BuildSettings.LODBias))
3986     Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
3988       Возвращает false
3991     Вызывает UE_LOGF(LogTextureCompressor, Display, "ApplyCompositeTextureToMips failed [%.*ls]", DebugTexturePathName.Len(),DebugTexturePathName.GetData())
3994     Возвращает false
3997   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
3999     Возвращает false
4002   Если (bDoDetailedAlphaLogging)
4004     Вызывает AlphaLogs.Appendf(TEXT("\nAssociated Normal Mips: %d"), FImageCore::DetectAlphaChannel(IntermediateMipChain[0]))
4008 Объявляет — bool bKnowAlphaTransparency = BuildSettings.bKnowAlphaTransparency;
4009 Объявляет — bool bHasTransparentAlpha = BuildSettings.bHasTransparentAlpha;
4014 Если (!bKnowAlphaTransparency)
4019   Объявляет — EPixelFormat FormatWithAlpha = TextureFormat->GetEncodedPixelFormat(BuildSettings, true);
4020   Объявляет — EPixelFormat FormatWithoutAlpha = TextureFormat->GetEncodedPixelFormat(BuildSettings, false);
4021   Если (FormatWithAlpha != FormatWithoutAlpha)
4025     Вызывает UE_LOGF(LogTextureCompressor, Warning, "Scanning intermediate mips for alpha: %.*ls", DebugTexturePathName.Len(), DebugTexturePathName.GetData())
4027     Объявляет — bool bIntermediateMipsAlphaDetected = FImageCore::DetectAlphaChannel(IntermediateMipChain[0]);
4028     Записывает в bHasTransparentAlpha значение BuildSettings.GetTextureExpectsAlphaInPixelFormat(bIntermediateMipsAlphaDetected)
4029     Записывает в bKnowAlphaTransparency значение true
4031   Иначе
4035     Записывает в bHasTransparentAlpha значение false
4039 Если (bDoDetailedAlphaLogging)
4041   Объявляет — bool bIntermediateMipsAlphaDetected = FImageCore::DetectAlphaChannel(IntermediateMipChain[0]);
4042   Вызывает AlphaLogs.Appendf(TEXT("\nIntermediate Mips: %d"), bIntermediateMipsAlphaDetected)
4043   Вызывает AlphaLogs.Appendf(TEXT("\nAlpha Channel Needed: %d"), BuildSettings.GetTextureExpectsAlphaInPixelFormat(bIntermediateMipsAlphaDetected))
4046   Объявляет — EPixelFormat FormatWithAlpha = TextureFormat->GetEncodedPixelFormat(BuildSettings, true);
4047   Объявляет — EPixelFormat FormatWithoutAlpha = TextureFormat->GetEncodedPixelFormat(BuildSettings, false);
4049   Если (FormatWithAlpha != FormatWithoutAlpha && BuildSettings.GetTextureExpectsAlphaInPixelFormat(bIntermediateMipsAlphaDetected) != bSourceMipsExpectAlpha)
4052     Вызывает AlphaLogs.Appendf(TEXT("\nSource / Intermediate diff (force %d force no %d)"), BuildSettings.bForceAlphaChannel, BuildSettings.bForceNoAlphaChannel)
4056     Вызывает UE_LOGF(LogTextureCompressor, Warning, "%ls", *AlphaLogs)
4058   Иначе
4060     Вызывает UE_LOGF(LogTextureCompressor, Display, "%ls", *AlphaLogs)
4064 Если (OutMetadata)
4066   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.MipHashBuilder)
4068   Записывает в OutMetadata->PreEncodeMipsHash значение ComputeMipChainHash(IntermediateMipChain)
4072 Объявляет — bool bCompressSucceeded = CompressMipChain(TextureFormat, IntermediateMipChain, BuildSettings, bHasTransparentAlpha, DebugTexturePathName, OutTextureMips, OutNumMipsInTail, OutExtData);
4076 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.Free_IntermediateMipChain)
4079 Вызывает IntermediateMipChain.Empty()
4082 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
4084   Возвращает false
4087 Если ( bCompressSucceeded )
4092   Цикл — for(int32 MipIndex=0;MipIndex < OutTextureMips.Num();MipIndex++)
4094     Объявляет — const FCompressedImage2D & CompressedImage = OutTextureMips[MipIndex];
4096     Объявляет — int64 CompressedDataSize = CompressedImage.RawData.Num();
4099     Вызывает UE_LOGF(LogTextureCompressor, Verbose, "Built texture: [%.*ls] Compressed Mip %d PF=%d=%ls : %dx%dx%d : CompressedDataSize=%lld", DebugTexturePathName.Len(),DebugTexturePathName.GetData(), MipIndex, (int)CompressedImage.PixelFormat, GetPixelFormatString((EPixelFormat)CompressedImage.PixelFormat), CompressedImage.SizeX, CompressedImage.SizeY, CompressedImage.NumSlicesWithDepth, CompressedDataSize)
4108 Возвращает bCompressSucceeded
```

<a id="sym-968681"></a>

## FTextureCompressorModule::StartupModule

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 4112 · function

```
void FTextureCompressorModule::StartupModule()
```

Передаёт управление IOpenColorIOWrapperModule::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4112–4116

```
4115 Вызывает IOpenColorIOWrapperModule::Get()
```

<a id="sym-968682"></a>

## FTextureCompressorModule::ShutdownModule

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 4118 · function

```
void FTextureCompressorModule::ShutdownModule()
```

AST · строки 4118–4120

```
4119 Пустое тело функции.
```

<a id="sym-968683"></a>

## FTextureCompressorModule::BuildTextureMips

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 4126 · function

```
bool FTextureCompressorModule::BuildTextureMips(TArray<FImage> & InSourceMipChain,const FTextureBuildSettings & BuildSettings,const bool bNeedLinearize,TStringBuilder<32> * InAlphaLogs,TArray<FImage> & OutMipChain,FStringView DebugTexturePathName)
```

AST · строки 4126–4721

```
4134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.BuildTextureMips)
4136 Вызывает check(InSourceMipChain.Num() > 0)
4137 Вызывает check(InSourceMipChain[0].SizeX > 0 && InSourceMipChain[0].SizeY > 0 && InSourceMipChain[0].NumSlices > 0)
4139 Объявляет — int32 InSourceMipChainNum = InSourceMipChain.Num();
4142 Объявляет — int32 CalculatedMip0SizeX, CalculatedMip0SizeY, CalculatedMip0NumSlices;
4143 Объявляет — int32 CalculatedMipCount = GetMipCountForBuildSettings( InSourceMipChain[0].SizeX, InSourceMipChain[0].SizeY, InSourceMipChain[0].NumSlices, InSourceMipChain.Num(), BuildSettings, CalculatedMip0SizeX, CalculatedMip0SizeY, CalculatedMip0NumSlices);
4148 Объявляет — const bool bLongLatCubemap = BuildSettings.bLongLatSource;
4149 Если (BuildSettings.bCubemap && !bLongLatCubemap)
4151   Если (BuildSettings.bTextureArray && (InSourceMipChain[0].NumSlices % 6) != 0)
4154     Возвращает false
4156   Если (!BuildSettings.bTextureArray && InSourceMipChain[0].NumSlices != 6)
4159     Возвращает false
4170 Объявляет — TArray<FImage> * pSourceMips = &InSourceMipChain;
4173 Объявляет — ETexturePowerOfTwoSetting::Type PowerOfTwoMode = (ETexturePowerOfTwoSetting::Type) BuildSettings.PowerOfTwoMode;
4176 Объявляет — TArray<FImage> PaddedSourceMips;
4178 Если ( PowerOfTwoMode != ETexturePowerOfTwoSetting::None )
4180   Объявляет — const FImage& FirstSourceMipImage = (*pSourceMips)[0];
4182   Объявляет — int32 TargetTextureSizeX = 0;
4183   Объявляет — int32 TargetTextureSizeY = 0;
4184   Объявляет — int32 TargetTextureSizeZ = 0;
4185   Объявляет — bool bPadOrStretchTexture = UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize( FirstSourceMipImage.SizeX, FirstSourceMipImage.SizeY, FirstSourceMipImage.NumSlices, BuildSettings.bVolume, PowerOfTwoMode, BuildSettings.ResizeDuringBuildX, BuildSettings.ResizeDuringBuildY, TargetTextureSizeX, TargetTextureSizeY, TargetTextureSizeZ);
4190   Если (bPadOrStretchTexture)
4192     Если (BuildSettings.MipGenSettings == TMGS_LeaveExistingMips)
4195       Вызывает UE_LOGF(LogTextureCompressor, Error, "Texture padding or resizing is not allowed when leaving existing mips.")
4196       Возвращает false
4200     Объявляет — bool bResizeTexture = PowerOfTwoMode == ETexturePowerOfTwoSetting::StretchToPowerOfTwo || PowerOfTwoMode == ETexturePowerOfTwoSetting::StretchToSquarePowerOfTwo || PowerOfTwoMode == ETexturePowerOfTwoSetting::ResizeToSpecificResolution;
4203     Объявляет — bool bSuitableFormat = FirstSourceMipImage.Format == ERawImageFormat::RGBA32F;
4205     Объявляет — FImage Temp;
4206     Если (!bSuitableFormat)
4209       Вызывает FirstSourceMipImage.CopyTo(Temp, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
4213     Объявляет — const FImage& SourceImage = bSuitableFormat ? FirstSourceMipImage : Temp;
4214     Объявляет — FImage& TargetImage = PaddedSourceMips.Emplace_GetRef(TargetTextureSizeX, TargetTextureSizeY, BuildSettings.bVolume ? TargetTextureSizeZ : SourceImage.NumSlices, SourceImage.Format);
4216     Если (bResizeTexture)
4227       Вызывает FImageCore::ResizeImageAllocDest(SourceImage,TargetImage, TargetTextureSizeX, TargetTextureSizeY)
4229     Иначе
4231       Объявляет — FLinearColor FillColor = BuildSettings.PaddingColor;
4232       Объявляет — bool bPadWithBorderColor = BuildSettings.bPadWithBorderColor;
4234       Объявляет — FLinearColor* TargetPtr = (FLinearColor*)TargetImage.RawData.GetData();
4235       Объявляет — FLinearColor* SourcePtr = (FLinearColor*)SourceImage.RawData.GetData();
4236       Вызывает check(SourceImage.GetBytesPerPixel() == sizeof(FLinearColor))
4237       Вызывает check(TargetImage.GetBytesPerPixel() == sizeof(FLinearColor))
4239       Цикл — for (int32 SliceIndex = 0; SliceIndex < SourceImage.NumSlices; ++SliceIndex)
4241         Цикл — for (int32 Y = 0; Y < TargetTextureSizeY; ++Y)
4243           Если (Y < SourceImage.SizeY)
4245             Вызывает FMemory::Memcpy(TargetPtr, SourcePtr, SourceImage.SizeX * sizeof(FLinearColor))
4246             Обновляет SourcePtr операцией += с SourceImage.SizeX
4247             Обновляет TargetPtr операцией += с SourceImage.SizeX
4249             Объявляет — int32 PadCount = TargetImage.SizeX - SourceImage.SizeX;
4250             Если ( bPadWithBorderColor )
4252               Объявляет — const FLinearColor BorderColor = TargetPtr[-1];
4253               Цикл — for (int32 i=0;i<PadCount;i++)
4255                 Записывает в *TargetPtr++ значение BorderColor
4258             Иначе
4260               Цикл — for (int32 i=0;i<PadCount;i++)
4262                 Записывает в *TargetPtr++ значение FillColor
4266           Иначе
4266             Если (bPadWithBorderColor)
4270               Вызывает FMemory::Memcpy(TargetPtr, TargetPtr - TargetImage.SizeX, TargetImage.SizeX * sizeof(FLinearColor))
4271               Обновляет TargetPtr операцией += с TargetImage.SizeX
4273             Иначе
4277               Цикл — for (int32 i=0;i<TargetImage.SizeX;i++)
4279                 Записывает в *TargetPtr++ значение FillColor
4285       Цикл — for (int32 SliceIndex = SourceImage.NumSlices; SliceIndex < TargetImage.NumSlices; ++SliceIndex)
4287         Цикл — for (int32 Y = 0; Y < TargetImage.SizeY; ++Y)
4289           Если (bPadWithBorderColor)
4293             Вызывает FMemory::Memcpy(TargetPtr, TargetPtr - (int64) TargetImage.SizeX * TargetImage.SizeY, TargetImage.SizeX * sizeof(FLinearColor))
4294             Обновляет TargetPtr операцией += с TargetImage.SizeX
4296           Иначе
4298             Цикл — for (int32 X = 0; X < TargetImage.SizeX; ++X)
4300               Записывает в *TargetPtr++ значение FillColor
4307     Вызывает pSourceMips->Empty()
4308     Записывает в pSourceMips значение &PaddedSourceMips
4315 Объявляет — int32 StartMip = 0;
4317 Объявляет — TArray<FImage> BuildSourceImageMips;
4319 Если ( ! bLongLatCubemap )
4321   Объявляет — int32 NumSourceMips = (BuildSettings.MipGenSettings == TMGS_LeaveExistingMips) ? pSourceMips->Num() : 1;
4323   Объявляет — int64 MaxTextureResolution = BuildSettings.MaxTextureResolution;
4331   Цикл с условием — while( StartMip < NumSourceMips && ( (*pSourceMips)[StartMip].SizeX > MaxTextureResolution || (*pSourceMips)[StartMip].SizeY > MaxTextureResolution ) )
4335     Операция — StartMip++
4338   Если ( StartMip == NumSourceMips )
4342     Вызывает check( ! bLongLatCubemap )
4346     Объявляет — const FImage& BaseImage = pSourceMips->Last();
4348     Вызывает check( MaxTextureResolution > 0 )
4349     Вызывает check( BaseImage.SizeX > MaxTextureResolution || BaseImage.SizeY > MaxTextureResolution )
4352     Вызывает UE_LOGF(LogTextureCompressor, Verbose, "Source image %dx%d too large for compressors max dimension (%d). Resizing.", BaseImage.SizeX, BaseImage.SizeY, BuildSettings.MaxTextureResolution )
4359     Если ( BuildSettings.bUseNewMipFilter && ! BuildSettings.bVolume && ! BuildSettings.bDoScaleMipsForAlphaCoverage && ! BuildSettings.bPreserveBorder )
4363       Вызывает BuildSourceImageMips.SetNum(1)
4364       Объявляет — FImage & DestImage = BuildSourceImageMips[0];
4369       Объявляет — int64 DestSizeX = BaseImage.SizeX;
4370       Объявляет — int64 DestSizeY = BaseImage.SizeY;
4371       Цикл с условием — while( DestSizeX > MaxTextureResolution || DestSizeY > MaxTextureResolution )
4373         Записывает в DestSizeX значение FMath::Max(DestSizeX>>1,1)
4374         Записывает в DestSizeY значение FMath::Max(DestSizeY>>1,1)
4377       Вызывает DestImage.Init(DestSizeX,DestSizeY,BaseImage.NumSlices,ERawImageFormat::RGBA32F, EGammaSpace::Linear)
4384       Вызывает check( ! BuildSettings.bVolume )
4389       Объявляет — FImageCore::EResizeImageFilter ResizeFilter = FImageCore::EResizeImageFilter::Default;
4390       Вызывает FImageCore::ResizeImage(BaseImage,DestImage,ResizeFilter)
4392     Иначе
4396       Объявляет — FImage Temp;
4397       Объявляет — bool bSuitableFormat = BaseImage.Format == ERawImageFormat::RGBA32F;
4398       Если (!bSuitableFormat)
4401         Вызывает BaseImage.CopyTo(Temp, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
4405       Объявляет — constexpr int BuildSourceImageMipsMaxCount = 20;
4406       Вызывает BuildSourceImageMips.Empty(BuildSourceImageMipsMaxCount)
4411       Объявляет — const FImage& BaseMip = bSuitableFormat ? BaseImage : Temp;
4412       Вызывает GenerateMipChain(BuildSettings, BaseMip, BuildSourceImageMips, 1)
4415       Вызывает Temp.RawData.Empty()
4416       Вызывает pSourceMips->Empty()
4419       Цикл с условием — while( BuildSourceImageMips.Last().SizeX > MaxTextureResolution || BuildSourceImageMips.Last().SizeY > MaxTextureResolution )
4424         Вызывает check( BuildSourceImageMips.Num() < BuildSourceImageMipsMaxCount )
4425         Объявляет — FImage& LastMip = BuildSourceImageMips.Last();
4426         Вызывает GenerateMipChain(BuildSettings, LastMip, BuildSourceImageMips, 1)
4429         Вызывает LastMip.RawData.Empty()
4433     Вызывает check( BuildSourceImageMips.Last().SizeX <= MaxTextureResolution && BuildSourceImageMips.Last().SizeY <= MaxTextureResolution )
4437     Вызывает pSourceMips->Empty()
4438     Записывает в pSourceMips значение &BuildSourceImageMips
4439     Записывает в StartMip значение BuildSourceImageMips.Num() - 1
4448 Объявляет — int32 CopyCount = pSourceMips->Num() - StartMip;
4449 Вызывает check( CopyCount > 0 )
4451 Объявляет — int32 NumOutputMips;
4453 Если ( BuildSettings.MipGenSettings == TMGS_NoMipmaps )
4455   Записывает в NumOutputMips значение 1
4456   Записывает в CopyCount значение 1
4458 Иначе
4460   Объявляет — const FImage & TopMip = (*pSourceMips)[StartMip];
4464   Если (bLongLatCubemap)
4466     Объявляет — uint32 Extents = UE::TextureBuildUtilities::ComputeLongLatCubemapExtents(TopMip.SizeX, BuildSettings.MaxTextureResolution);
4467     Записывает в NumOutputMips значение FImageCoreUtils::GetMipCountFromDimensions(Extents, Extents, 6, false)
4469   Иначе
4471     Записывает в NumOutputMips значение FImageCoreUtils::GetMipCountFromDimensions(TopMip.SizeX, TopMip.SizeY, TopMip.NumSlices, BuildSettings.bVolume)
4476   Если (BuildSettings.MipGenSettings == TMGS_LeaveExistingMips && InSourceMipChainNum == 1)
4479     Записывает в NumOutputMips значение 1
4480     Вызывает check(CopyCount == 1)
4484   Если (BuildSettings.MipGenSettings != TMGS_LeaveExistingMips)
4486     Записывает в CopyCount значение 1
4491 Вызывает OutMipChain.Empty(NumOutputMips)
4493 Объявляет — int32 GenerateCount = NumOutputMips - CopyCount;
4494 Вызывает check( GenerateCount >= 0 )
4498 Объявляет — const bool bNeedAdjustImageColors = NeedAdjustImageColors(BuildSettings);
4499 Объявляет — const bool bLinearize = bNeedLinearize || (GenerateCount > 0) || BuildSettings.bRenormalizeTopMip || (BuildSettings.Downscale > 1.f) || BuildSettings.bHasColorSpaceDefinition || BuildSettings.bComputeBokehAlpha || BuildSettings.bFlipGreenChannel || BuildSettings.bReplicateRed || BuildSettings.bReplicateAlpha || BuildSettings.bApplyYCoCgBlockScale || (BuildSettings.SourceEncodingOverride != 0) || bNeedAdjustImageColors || BuildSettings.bNormalizeNormals;
4504 Цикл — for (int32 MipIndex = StartMip; MipIndex < StartMip + CopyCount; ++MipIndex)
4506   Объявляет — FImage& Image = (*pSourceMips)[MipIndex];
4508   Если (InAlphaLogs)
4510     Вызывает InAlphaLogs->Appendf(TEXT("\nPre Process: %d"), FImageCore::DetectAlphaChannel(Image))
4517   Объявляет — FImage& Mip = OutMipChain.AddDefaulted_GetRef();
4519   Если (bLongLatCubemap)
4522     Вызывает GenerateBaseCubeMipFromLongitudeLatitude2D(&Mip, Image, BuildSettings)
4523     Вызывает check( CopyCount == 1 )
4525   Иначе
4528     Если (BuildSettings.bApplyKernelToTopMip)
4530       Объявляет — FImage Temp;
4531       Вызывает LinearizeToWorkingColorSpace(Image, Temp, BuildSettings)
4532       Если (BuildSettings.bRenormalizeTopMip)
4534         Вызывает NormalizeMip(Temp)
4537       Вызывает GenerateTopMip(Temp, Mip, BuildSettings)
4539       Если (InAlphaLogs)
4541         Вызывает InAlphaLogs->Appendf(TEXT("\nApplyKernel: %d"), FImageCore::DetectAlphaChannel(Mip))
4544     Иначе
4546       Если (bLinearize)
4548         Вызывает LinearizeToWorkingColorSpace(Image, Mip, BuildSettings)
4549         Если (BuildSettings.bRenormalizeTopMip)
4551           Вызывает NormalizeMip(Mip)
4554         Если (InAlphaLogs)
4556           Вызывает InAlphaLogs->Appendf(TEXT("\nLinearize: %d"), FImageCore::DetectAlphaChannel(Mip))
4559       Иначе
4562         Вызывает Image.Swap(Mip)
4564         Если (InAlphaLogs)
4566           Вызывает InAlphaLogs->Appendf(TEXT("\nCopy: %d"), FImageCore::DetectAlphaChannel(Mip))
4573   Вызывает Image.FreeData(true)
4575   Если (BuildSettings.Downscale > 1.f)
4577     Вызывает DownscaleImage(Mip, Mip, FTextureDownscaleSettings(BuildSettings))
4579     Если (InAlphaLogs)
4581       Вызывает InAlphaLogs->Appendf(TEXT("\nDownscale: %d"), FImageCore::DetectAlphaChannel(Mip))
4586   Вызывает AdjustImageColors(Mip, BuildSettings)
4588   Если (InAlphaLogs)
4590     Вызывает InAlphaLogs->Appendf(TEXT("\nColorAdjust: %d"), FImageCore::DetectAlphaChannel(Mip))
4593   Если (BuildSettings.bComputeBokehAlpha)
4596     Вызывает ComputeBokehAlpha(Mip)
4598     Если (InAlphaLogs)
4600       Вызывает InAlphaLogs->Appendf(TEXT("\nBokeh: %d"), FImageCore::DetectAlphaChannel(Mip))
4603   Если (BuildSettings.bFlipGreenChannel)
4605     Вызывает FlipGreenChannel(Mip)
4609 Вызывает check( OutMipChain.Num() == CopyCount )
4610 Вызывает check( GenerateCount == NumOutputMips - OutMipChain.Num() )
4613 Вызывает pSourceMips->Empty()
4614 Записывает в pSourceMips значение nullptr
4617 Если ( GenerateCount > 0 )
4620   Если (BuildSettings.MipGenSettings == TMGS_Angular)
4622     Вызывает check( BuildSettings.bCubemap )
4630     Вызывает GenerateAngularFilteredMips(OutMipChain, NumOutputMips, BuildSettings.DiffuseConvolveMipLevel)
4632   Иначе
4641     Объявляет — int StartImageIndex = OutMipChain.Num()-1;
4642     Вызывает GenerateMipChain(BuildSettings, OutMipChain[StartImageIndex], OutMipChain, MAX_uint32)
4645 Вызывает check(OutMipChain.Num() == NumOutputMips)
4647 Если (CalculatedMipCount != NumOutputMips || CalculatedMip0SizeX != OutMipChain[0].SizeX || CalculatedMip0SizeY != OutMipChain[0].SizeY || CalculatedMip0NumSlices != OutMipChain[0].NumSlices)
4652   Вызывает UE_LOGF(LogTextureCompressor, Error, "Texture %.*ls generated unexpected mip chain: GetMipCountForBuildSettings expected %d mips, %dx%dx%d, got %d mips, %dx%dx%d!", DebugTexturePathName.Len(), DebugTexturePathName.GetData(), CalculatedMipCount, CalculatedMip0SizeX, CalculatedMip0SizeY, CalculatedMip0NumSlices, NumOutputMips, OutMipChain[0].SizeX, OutMipChain[0].SizeY, OutMipChain[0].NumSlices)
4658 Если (InAlphaLogs)
4660   Вызывает InAlphaLogs->Appendf(TEXT("\nBeginPost: %d"), FImageCore::DetectAlphaChannel(OutMipChain[0]))
4665 Если ( BuildSettings.bNormalizeNormals )
4667   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.NormalizeMipChain)
4670   Объявляет — int32 NumParallelMips = OutMipChain.Num();
4671   Цикл с условием — while ( NumParallelMips > 0 && OutMipChain[NumParallelMips-1].GetNumPixels() < 16384 )
4673     Операция — NumParallelMips--
4676   Вызывает ParallelFor( TEXT("Texture.NormalizeMipChain.PF"),NumParallelMips,1, [&](int32 Mip) { if ( Mip == NumParallelMips-1 ) { // tiny mips in the tail done on one job: do { NormalizeMip(OutMipChain[Mip]); ++Mip; } while( Mip < OutMipChain.Num() ); } else { NormalizeMip(OutMipChain[Mip]); } }, EParallelForFlags::Unbalanced)
4695 Если (BuildSettings.bReplicateRed)
4697   Вызывает check( !BuildSettings.bReplicateAlpha )
4698   Вызывает ReplicateRedChannel(OutMipChain)
4700   Если (InAlphaLogs)
4702     Вызывает InAlphaLogs->Appendf(TEXT("\nReplicateRed: %d"), FImageCore::DetectAlphaChannel(OutMipChain[0]))
4705 Иначе
4705   Если (BuildSettings.bReplicateAlpha)
4707     Вызывает ReplicateAlphaChannel(OutMipChain)
4710 Если (BuildSettings.bApplyYCoCgBlockScale)
4712   Вызывает ApplyYCoCgBlockScale(OutMipChain)
4715 Если (InAlphaLogs)
4717   Вызывает InAlphaLogs->Appendf(TEXT("\nEnd: %d"), FImageCore::DetectAlphaChannel(OutMipChain[0]))
4720 Возвращает true
```

<a id="sym-968684"></a>

## FTextureCompressorModule::BuildTextureMips::__anonceceff061202

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 4677 · function

```
FTextureCompressorModule::BuildTextureMips::__anonceceff061202(int32 Mip)
```

Лямбда AST · строки 4677–4691

```
4676 Захват лямбды — [&]
4678 Если ( Mip == NumParallelMips-1 )
4681   Тело цикла — do
4683     Вызывает NormalizeMip(OutMipChain[Mip])
4684     Операция — ++Mip
4681   Условие продолжения — ( Mip < OutMipChain.Num() )
4687 Иначе
4689   Вызывает NormalizeMip(OutMipChain[Mip])
```

<a id="sym-968685"></a>

## FTextureCompressorModule::ApplyCompositeTextureToMips

Source/Developer/TextureCompressor/Private/TextureCompressorModule.cpp, строка 4725 · function

```
bool FTextureCompressorModule::ApplyCompositeTextureToMips(TArray<FImage> & DestRoughnessMips,const TArray<FImage> & NormalSourceMips,uint8 CompositeTextureMode,float CompositePower,int32 DestLODBias)
```

AST · строки 4725–4788

```
4727 Вызывает check( DestRoughnessMips.Num() > 0 )
4728 Вызывает check( NormalSourceMips.Num() > 0 )
4734 Цикл — for(int32 DestLevel = 0; DestLevel < DestRoughnessMips.Num(); ++DestLevel)
4736   Если ( DestRoughnessMips[DestLevel].SizeX > NormalSourceMips[0].SizeX && DestRoughnessMips[DestLevel].SizeY > NormalSourceMips[0].SizeY )
4742     Переходит к следующей итерации — continue;
4746   Объявляет — int32 SourceNormalMipLevel = FMath::Min(DestLevel,NormalSourceMips.Num()-1);
4747   Цикл с условием — while( SourceNormalMipLevel > 0 && ( NormalSourceMips[SourceNormalMipLevel].SizeX < DestRoughnessMips[DestLevel].SizeX || NormalSourceMips[SourceNormalMipLevel].SizeY < DestRoughnessMips[DestLevel].SizeY) )
4751     Операция — SourceNormalMipLevel--
4753   Цикл с условием — while( SourceNormalMipLevel < NormalSourceMips.Num()-1 && ( NormalSourceMips[SourceNormalMipLevel].SizeX > DestRoughnessMips[DestLevel].SizeX || NormalSourceMips[SourceNormalMipLevel].SizeY > DestRoughnessMips[DestLevel].SizeY) )
4757     Операция — SourceNormalMipLevel++
4760   Если ( DestRoughnessMips[DestLevel].SizeX != NormalSourceMips[SourceNormalMipLevel].SizeX || DestRoughnessMips[DestLevel].SizeY != NormalSourceMips[SourceNormalMipLevel].SizeY )
4764     Вызывает UE_LOGF(LogTextureCompressor, Display, "ApplyCompositeTexture: Couldn't find matching mip size, will stretch.  (dest: %dx%d with %d mips, source: %dx%d with %d mips).  current: (dest: %dx%d at %d, source: %dx%d at %d)", DestRoughnessMips[0].SizeX, DestRoughnessMips[0].SizeY, DestRoughnessMips.Num(), NormalSourceMips[0].SizeX, NormalSourceMips[0].SizeY, NormalSourceMips.Num(), DestRoughnessMips[DestLevel].SizeX, DestRoughnessMips[DestLevel].SizeY, DestLevel, NormalSourceMips[SourceNormalMipLevel].SizeX, NormalSourceMips[SourceNormalMipLevel].SizeY, SourceNormalMipLevel )
4781   Если ( ! ApplyCompositeTexture(DestRoughnessMips[DestLevel], NormalSourceMips[SourceNormalMipLevel], CompositeTextureMode, CompositePower) )
4783     Возвращает false
4787 Возвращает true
```

<a id="sym-968686"></a>

## FCompressedImage2D::GetRHIStyleSizeZ

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 44 · function

```
int32 FCompressedImage2D::GetRHIStyleSizeZ(bool bTextureArray,bool bVolume) const
```

AST · строки 44–47

```
46 Возвращает (bVolume || bTextureArray) ? NumSlicesWithDepth : 1
```

<a id="sym-968687"></a>

## FColorAdjustmentParameters::FColorAdjustmentParameters

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 82 · function

```
FColorAdjustmentParameters::FColorAdjustmentParameters()
```

AST · строки 82–92

```
83 Инициализирует — : AdjustBrightness( 1.0f ), AdjustBrightnessCurve( 1.0f ), AdjustSaturation( 1.0f ), AdjustVibrance( 0.0f ), AdjustRGBCurve( 1.0f ), AdjustHue( 0.0f ), AdjustMinAlpha( 0.0f ), AdjustMaxAlpha( 1.0f )
91 Пустое тело функции.
```

<a id="sym-968688"></a>

## FTextureBuildSettings::FTextureBuildSettings

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 298 · function

```
FTextureBuildSettings::FTextureBuildSettings()
```

AST · строки 298–365

```
299 Инициализирует — : bDoScaleMipsForAlphaCoverage(false) , AlphaCoverageThresholds(0, 0, 0, 0) , bUseNewMipFilter(false) , bNormalizeNormals(false) , MipSharpening(0.0f) , DiffuseConvolveMipLevel(0) , SharpenMipKernelSize(2) , MaxTextureResolution(MaxTextureResolutionDefault) , bHDRSource(false) , MipGenSettings(1 /*TMGS_SimpleAverage*/) , bCubemap(false) , bTextureArray(false) , bVolume(false) , bLongLatSource(false) , bSRGB(false) , SourceEncodingOverride(0 /*UE::Color::EEncoding::None*/) , bHasColorSpaceDefinition(false) , RedChromaticityCoordinate(0, 0) , GreenChromaticityCoordinate(0, 0) , BlueChromaticityCoordinate(0, 0) , WhiteChromaticityCoordinate(0, 0) , ChromaticAdaptationMethod(1 /*UE::Color::DEFAULT_CHROMATIC_ADAPTATION_METHOD*/) , bUseLegacyGamma(false) , bPreserveBorder(false) , bForceNoAlphaChannel(false) , bForceAlphaChannel(false) , bComputeBokehAlpha(false) , bReplicateRed(false) , bReplicateAlpha(false) , bDownsampleWithAverage(false) , bSharpenWithoutColorShift(false) , bBorderColorBlack(false) , bFlipGreenChannel(false) , bApplyYCoCgBlockScale(false) , bApplyKernelToTopMip(false) , bRenormalizeTopMip(false) , bCPUAccessible(false) , CompositeTextureMode(0 /*CTM_Disabled*/) , CompositePower(1.0f) , LODBias(0) , LODBiasWithCinematicMips(0) , bStreamable_Unused(false) , bVirtualStreamable(false) , bChromaKeyTexture(false) , PowerOfTwoMode(0 /*ETexturePowerOfTwoSetting::None*/) , PaddingColor(FColor::Black) , bPadWithBorderColor(false) , ResizeDuringBuildX(0) , ResizeDuringBuildY(0) , ChromaKeyColor(FColorList::Magenta) , ChromaKeyThreshold(1.0f / 255.0f) , CompressionQuality(-1) , LossyCompressionAmount(0 /* TLCA_Default */) , OodleTextureSdkVersion() // FName() == NAME_None , bOodlePreserveExtremes(false) , OodleRDO(30) , OodleEncodeEffort(0 /* ETextureEncodeEffort::Default */) , OodleUniversalTiling(0 /* ETextureUniversalTiling::Disabled */) , bOodleUsesRDO(false) , Downscale(0.0) , DownscaleOptions(0) , VirtualAddressingModeX(0) , VirtualAddressingModeY(0) , VirtualTextureTileSize(0) , VirtualTextureBorderSize(0)
364 Пустое тело функции.
```

<a id="sym-968689"></a>

## FTextureBuildSettings::GetSourceGammaSpace

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 370 · function

```
EGammaSpace FTextureBuildSettings::GetSourceGammaSpace() const
```

AST · строки 370–373

```
372 Возвращает bSRGB ? ( bUseLegacyGamma ? EGammaSpace::Pow22 : EGammaSpace::sRGB ) : EGammaSpace::Linear
```

<a id="sym-968690"></a>

## FTextureBuildSettings::GetDestGammaSpace

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 375 · function

```
EGammaSpace FTextureBuildSettings::GetDestGammaSpace() const
```

Выбирает возвращаемое выражение по условию bSRGB. При истинном условии вычисляется EGammaSpace::sRGB, при ложном — EGammaSpace::Linear.

AST · строки 375–378

```
377 Возвращает bSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear
```

<a id="sym-968691"></a>

## FTextureBuildSettings::GetGammaSpace

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 381 · function

```
EGammaSpace FTextureBuildSettings::GetGammaSpace() const
```

Возвращает результат GetDestGammaSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает GetDestGammaSpace()
```

<a id="sym-968692"></a>

## FTextureBuildSettings::GetTextureExpectsAlphaInPixelFormat

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 388 · function

```
bool FTextureBuildSettings::GetTextureExpectsAlphaInPixelFormat(bool bTopMipAlphaDetected) const
```

AST · строки 388–400

```
391 Если (bForceNoAlphaChannel)
393   Возвращает false
395 Если (bForceAlphaChannel)
397   Возвращает true
399 Возвращает bTopMipAlphaDetected
```

<a id="sym-968693"></a>

## FTextureBuildSettings::GetOutputAlphaFromKnownAlphaOrFallback

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 403 · function

```
void FTextureBuildSettings::GetOutputAlphaFromKnownAlphaOrFallback(bool * bOutOutputHasAlpha,bool bUnknownSourceAlphaFallback=true) const
```

AST · строки 403–414

```
405 Если ( bKnowAlphaTransparency )
407   Записывает в *bOutOutputHasAlpha значение bHasTransparentAlpha
409 Иначе
412   Записывает в *bOutOutputHasAlpha значение GetTextureExpectsAlphaInPixelFormat(bUnknownSourceAlphaFallback)
```

<a id="sym-968694"></a>

## FTextureBuildSettings::GetOutputAlphaFromKnownAlphaOrFail

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 417 · function

```
bool FTextureBuildSettings::GetOutputAlphaFromKnownAlphaOrFail(bool * bOutOutputHasAlpha) const
```

AST · строки 417–436

```
419 Если (bKnowAlphaTransparency)
421   Записывает в *bOutOutputHasAlpha значение bHasTransparentAlpha
422   Возвращает true
425 Если (bForceNoAlphaChannel)
427   Записывает в *bOutOutputHasAlpha значение false
428   Возвращает true
430 Если (bForceAlphaChannel)
432   Записывает в *bOutOutputHasAlpha значение true
433   Возвращает true
435 Возвращает false
```

<a id="sym-968695"></a>

## FTextureBuildSettings::GetEncodedTextureDescription

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 443 · prototype

```
void FTextureBuildSettings::GetEncodedTextureDescription(FEncodedTextureDescription * OutTextureDescription,const ITextureFormat * InTextureFormat,int32 InEncodedMip0SizeX,int32 InEncodedMip0SizeY,int32 InEncodedMip0NumSlices,int32 InMipCount,bool bInImageHasAlphaChannel) const
```

[Разбор связанной реализации](symbols-0969.md#sym-968669)

Комментарий исходника

```
Convert the build settings to an actual texture description containing enough information to describe the texture
to hardware APIs.
```

<a id="sym-968696"></a>

## FTextureBuildSettings::GetEncodedTextureDescriptionWithPixelFormat

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 444 · prototype

```
void FTextureBuildSettings::GetEncodedTextureDescriptionWithPixelFormat(FEncodedTextureDescription * OutTextureDescription,EPixelFormat InEncodedPixelFormat,int32 InEncodedMip0SizeX,int32 InEncodedMip0SizeY,int32 InEncodedMip0NumSlices,int32 InMipCount) const
```

[Разбор связанной реализации](symbols-0969.md#sym-968667)

<a id="sym-968697"></a>

## FTextureBuildSettings::GetEncodedTextureDescriptionFromSourceMips

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 447 · prototype

```
bool FTextureBuildSettings::GetEncodedTextureDescriptionFromSourceMips(FEncodedTextureDescription * OutTextureDescription,const ITextureFormat * InTextureFormat,int32 InSourceMip0SizeX,int32 InSourceMip0SizeY,int32 InSourceMip0NumSlices,int32 InSourceMipCount,bool bInImageHasAlphaChannel) const
```

[Разбор связанной реализации](symbols-0969.md#sym-968670)

Комментарий исходника

```
As per GetEncodedTextureDescription but the mip sizes are pre encoding. Return false for same reasons as GetOutputMipInfo
```

<a id="sym-968698"></a>

## FTextureBuildSettings::GetOutputMipInfo

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 453 · prototype

```
bool FTextureBuildSettings::GetOutputMipInfo(int32 InMip0SizeX,int32 InMip0SizeY,int32 InMip0NumSlices,int32 InExistingMipCount,int32 & OutMip0SizeX,int32 & OutMip0SizeY,int32 & OutMip0NumSlices,int32 & OutMipCount) const
```

[Разбор связанной реализации](symbols-0969.md#sym-968676)

Комментарий исходника

```
Return the expected size and mip count for a texture processed with these build settings.
returns false on virtual textures - physical textures only!
returns false if there's an invalid build settings - should never happen - build settings should
never get generated such that this fails!
```

<a id="sym-968699"></a>

## FTextureBuildSettings::GetOpenColorIOVersion

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 458 · prototype

```
uint32 FTextureBuildSettings::GetOpenColorIOVersion()
```

[Разбор связанной реализации](symbols-0969.md#sym-968668)

Комментарий исходника

```
Obtain the OpenColorIO library version, primarily used for DDC invalidation.
```

<a id="sym-968700"></a>

## ITextureCompressorModule::BuildTexture

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 480 · prototype

```
bool ITextureCompressorModule::BuildTexture(TArray<struct FImage> & SourceMips,TArray<struct FImage> & AssociatedNormalSourceMips,const FTextureBuildSettings & BuildSettings,FStringView DebugTexturePathName,TArray<FCompressedImage2D> & OutTextureMips,uint32 & OutNumMipsInTail,uint32 & OutExtData,UE::TextureBuildUtilities::FTextureBuildMetadata * OutMetadata)
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968701"></a>

## ITextureCompressorModule::GenerateMipChain

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 499 · prototype

```
void ITextureCompressorModule::GenerateMipChain(const FTextureBuildSettings & Settings,const FImage & BaseImage,TArray<FImage> & OutMipChain,uint32 MipChainDepth)
```

[Разбор связанной реализации](symbols-0969.md#sym-968624)

Комментарий исходника

```
Generate a full mip chain. The input mip chain must have one or more mips.
@param Settings - Preprocess settings.
@param BaseImage - An image that will serve as the source for the generation of the mip chain.
@param OutMipChain - An array that will contain the resultant mip images. Generated mip levels are appended to the array.
@param MipChainDepth - number of mip images to produce. Mips chain is finished when either a 1x1 mip is produced or 'MipChainDepth' images have been produced.
```

<a id="sym-968702"></a>

## ITextureCompressorModule::DetermineAlphaChannelTransparency

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 516 · prototype

```
bool ITextureCompressorModule::DetermineAlphaChannelTransparency(const FTextureBuildSettings & InBuildSettings,const FLinearColor & InChannelMin,const FLinearColor & InChannelMax,bool & bOutAlphaIsTransparent)
```

[Разбор связанной реализации](symbols-0969.md#sym-968657)

Комментарий исходника

```
Given the channel min/max for the top mip of a texture's source, determine whether there will be any transparency
after image processing occurs, and thus the texture will need to be BC3 for the purposes of AutoDXT format selection.

@param bOutAlphaIsTransparent		*This is undetermined if the return is false!*. If true, we expect the image after
								processing to require an alpha channel.
@return							Whether the alpha channel can be determined. There are plenty of edge cases where 
								it's not feasible to determine the result prior to full processing, however these
								are rare in practice.
```

<a id="sym-968703"></a>

## ITextureCompressorModule::AdjustImageColors

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 524 · prototype

```
void ITextureCompressorModule::AdjustImageColors(FImage & Image,const FTextureBuildSettings & InBuildSettings)
```

[Разбор связанной реализации](symbols-0969.md#sym-968655)

Комментарий исходника

```
Adjusts the colors of the image using the specified settings

@param	Image			Image to adjust
@param	InBuildSettings	Image build settings
```

<a id="sym-968704"></a>

## ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 532 · prototype

```
void ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D(FImage * OutMip,const FImage & SrcImage,const uint32 MaxCubemapTextureResolution,uint8 SourceEncodingOverride=0)
```

[Разбор связанной реализации](symbols-0969.md#sym-968637)

Комментарий исходника

```
Generates the base cubemap mip from a longitude-latitude 2D image.
@param OutMip - The output mip.
@param SrcImage - The source longlat image.
```

<a id="sym-968705"></a>

## ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 540 · prototype

```
void ITextureCompressorModule::GenerateBaseCubeMipFromLongitudeLatitude2D(FImage * OutMip,const FImage & SrcImage,const FTextureBuildSettings & InBuildSettings)
```

[Разбор связанной реализации](symbols-0969.md#sym-968638)

Комментарий исходника

```
Generates the base cubemap mip from a longitude-latitude 2D image.
@param OutMip - The output mip.
@param SrcImage - The source longlat image.
@param InBuildSettings - Image build settings
```

<a id="sym-968706"></a>

## ITextureCompressorModule::GenerateAngularFilteredMips

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 548 · prototype

```
void ITextureCompressorModule::GenerateAngularFilteredMips(TArray<FImage> & InOutMipChain,int32 NumMips,uint32 DiffuseConvolveMipLevel)
```

[Разбор связанной реализации](symbols-0969.md#sym-968651)

Комментарий исходника

```
Generates angularly filtered mips.
@param InOutMipChain - The mip chain to angularly filter.
@param NumMips - The number of mips the chain should have.
@param DiffuseConvolveMipLevel - The mip level that contains the diffuse convolution.
```

<a id="sym-968707"></a>

## ITextureCompressorModule::GetMipCountForBuildSettings

Source/Developer/TextureCompressor/Public/TextureCompressorModule.h, строка 555 · function

```
int32 ITextureCompressorModule::GetMipCountForBuildSettings(int32 InMip0SizeX,int32 InMip0SizeY,int32 InMip0NumSlices,int32 InExistingMipCount,const FTextureBuildSettings & InBuildSettings,int32 & OutMip0SizeX,int32 & OutMip0SizeY,int32 & OutMip0NumSlices)
```

AST · строки 555–564

```
560 Объявляет — int32 OutMipCount = 0;
561 Объявляет — bool bSucceeded = InBuildSettings.GetOutputMipInfo(InMip0SizeX, InMip0SizeY, InMip0NumSlices, InExistingMipCount, OutMip0SizeX, OutMip0SizeY, OutMip0NumSlices, OutMipCount);
562 Вызывает check(bSucceeded)
563 Возвращает OutMipCount
```

<a id="sym-968708"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureFormatManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968709"></a>

## FTextureFormatManagerModule::FTextureFormatManagerModule

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 31 · function

```
FTextureFormatManagerModule::FTextureFormatManagerModule()
```

AST · строки 31–40

```
32 Инициализирует — : ModuleName(TEXT("TextureFormat")) , bForceCacheUpdate(true) , TextureFormatsInitPhase(EInitPhase::JustConstructedNotInit)
36 Вызывает UpdateTextureFormatList()
39 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FTextureFormatManagerModule::ModulesChangesCallback)
```

<a id="sym-968710"></a>

## FTextureFormatManagerModule::~FTextureFormatManagerModule

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 43 · prototype

```
FTextureFormatManagerModule::~FTextureFormatManagerModule()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968711"></a>

## FTextureFormatManagerModule::ShutdownModule

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 45 · function

```
void FTextureFormatManagerModule::ShutdownModule()
```

AST · строки 45–48

```
47 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
```

<a id="sym-968712"></a>

## FTextureFormatManagerModule::UpdateTextureFormatList

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 50 · function

```
void FTextureFormatManagerModule::UpdateTextureFormatList()
```

AST · строки 50–161

```
52 Объявляет — FScopeLock Lock(&ModuleMutex);
55 Вызывает check( TextureFormatsInitPhase!= EInitPhase::GetTextureFormatsInProgressDontTouch )
58 Если ( bForceCacheUpdate )
61   Записывает в bForceCacheUpdate значение false
62   Записывает в TextureFormatsInitPhase значение EInitPhase::GetTextureFormatsInProgressDontTouch
67   Вызывает TextureFormats.Empty(TextureFormats.Num())
68   Вызывает TextureFormatMetadata.Empty(TextureFormatMetadata.Num())
70   Объявляет — TArray<FName> Modules;
72   Вызывает FModuleManager::Get().FindModules(TEXT("*TextureFormat*"), Modules)
74   Если (!Modules.Num())
76     Вызывает UE_LOGF(LogTextureFormatManager, Error, "No texture formats found!")
81   Объявляет — TArray<FTextureFormatMetadata> BaseModules;
82   Объявляет — TArray<FTextureFormatMetadata> ChildModules;
84   Цикл — for (int32 Index = 0; Index < Modules.Num(); Index++)
86     Если (Modules[Index] != ModuleName)
88       Объявляет — ITextureFormatModule* Module = FModuleManager::LoadModulePtr<ITextureFormatModule>(Modules[Index]);
89       Если (Module)
91         Объявляет — FTextureFormatMetadata ModuleMeta;
92         Записывает в ModuleMeta.Module значение Module
93         Записывает в ModuleMeta.ModuleName значение Modules[Index]
94         Если (Module->CanCallGetTextureFormats())
96           Вызывает ChildModules.Add(ModuleMeta)
98         Иначе
100           Вызывает BaseModules.Add(ModuleMeta)
107   Цикл — for (int32 Index = 0; Index < BaseModules.Num(); Index++)
109     Объявляет — ITextureFormatModule* Module = BaseModules[Index].Module;
111     Объявляет — ITextureFormat* Format = Module->GetTextureFormat();
112     Если (Format != nullptr)
115       Ветка препроцессора — #ifndef VerboseIfNotEditor
116         Ветка препроцессора — #if WITH_EDITOR
117           Операция — #define VerboseIfNotEditor Display
118           Ветка препроцессора — #else
119             Операция — #define VerboseIfNotEditor Verbose
123       Вызывает UE_LOGF(LogTextureFormatManager, VerboseIfNotEditor,"Loaded Base TextureFormat: %ls",*BaseModules[Index].ModuleName.ToString())
125       Вызывает TextureFormats.Add(Format)
126       Вызывает TextureFormatMetadata.Add(BaseModules[Index])
131   Записывает в TextureFormatsInitPhase значение EInitPhase::GetTextureFormatsPartialOkayToRead
135   Объявляет — TArray<TPair<ITextureFormat*, int32>, TInlineAllocator<32>> ReadyChildModules;
136   Цикл — for (int32 Index = 0; Index < ChildModules.Num(); Index++)
138     Объявляет — ITextureFormatModule* Module = ChildModules[Index].Module;
140     Объявляет — ITextureFormat* Format = Module->GetTextureFormat();
141     Если (Format != nullptr)
143       Вызывает UE_LOGF(LogTextureFormatManager,VerboseIfNotEditor,"Loaded Child TextureFormat: %ls",*ChildModules[Index].ModuleName.ToString())
146       Вызывает ReadyChildModules.Add({Format, Index})
150   Перебор — for (TPair<ITextureFormat*, int32>& ReadyChild : ReadyChildModules)
152     Вызывает TextureFormats.Add(ReadyChild.Key)
153     Вызывает TextureFormatMetadata.Add(ChildModules[ReadyChild.Value])
157   Записывает в TextureFormatsInitPhase значение EInitPhase::GetTextureFormatsDone
160 Вызывает check( (int)TextureFormatsInitPhase >= (int)EInitPhase::GetTextureFormatsPartialOkayToRead )
```

<a id="sym-968713"></a>

## FTextureFormatManagerModule::GetAllTextureFormats

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 163 · function

```
TArray<const class ITextureFormat * > FTextureFormatManagerModule::GetAllTextureFormats()
```

AST · строки 163–177

```
168 Объявляет — TArray<const class ITextureFormat*> Ret;
172 Объявляет — FScopeLock Lock(&ModuleMutex);
173 Записывает в Ret значение TextureFormats
176 Возвращает MoveTemp(Ret)
```

<a id="sym-968714"></a>

## FTextureFormatManagerModule::FindTextureFormat

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 179 · function

```
const ITextureFormat * FTextureFormatManagerModule::FindTextureFormat(FName Name)
```

AST · строки 179–185

```
182 Объявляет — FName ModuleNameUnused;
183 Объявляет — ITextureFormatModule* ModuleUnused;
184 Возвращает FindTextureFormatAndModule(Name, ModuleNameUnused, ModuleUnused)
```

<a id="sym-968715"></a>

## FTextureFormatManagerModule::FindTextureFormatAndModule

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 187 · function

```
const class ITextureFormat * FTextureFormatManagerModule::FindTextureFormatAndModule(FName Name,FName & OutModuleName,ITextureFormatModule * & OutModule)
```

AST · строки 187–213

```
189 Объявляет — FScopeLock Lock(&ModuleMutex);
190 Вызывает check( (int)TextureFormatsInitPhase >= (int)EInitPhase::GetTextureFormatsPartialOkayToRead )
192 Вызывает check( ! bForceCacheUpdate )
194 Цикл — for (int32 Index = 0; Index < TextureFormats.Num(); Index++)
196   Объявляет — TArray<FName> Formats;
198   Вызывает TextureFormats[Index]->GetSupportedFormats(Formats)
200   Цикл — for (int32 FormatIndex = 0; FormatIndex < Formats.Num(); FormatIndex++)
202     Если (Formats[FormatIndex] == Name)
204       Объявляет — const FTextureFormatMetadata& FoundMeta = TextureFormatMetadata[Index];
205       Записывает в OutModuleName значение FoundMeta.ModuleName
206       Записывает в OutModule значение FoundMeta.Module
207       Возвращает TextureFormats[Index]
212 Возвращает nullptr
```

<a id="sym-968716"></a>

## FTextureFormatManagerModule::ModulesChangesCallback

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 218 · function

```
void FTextureFormatManagerModule::ModulesChangesCallback(FName InModuleName,EModuleChangeReason ReasonForChange)
```

AST · строки 218–248

```
231 Если (ReasonForChange != EModuleChangeReason::PluginDirectoryChanged || // only care about discovery (InModuleName == ModuleName) || // don't care about _this_ module !InModuleName.ToString().Contains(TEXT("TextureFormat")))
235   Завершает вызов без значения
247 Вызывает UpdateTextureFormatList()
```

<a id="sym-968717"></a>

## IMPLEMENT_MODULE

Source/Developer/TextureFormat/Private/TextureFormatManagerModule.cpp, строка 271 · prototype

```
IMPLEMENT_MODULE(FTextureFormatManagerModule,TextureFormat)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-968718"></a>

## FChildTextureFormat::FChildTextureFormat

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 32 · function

```
FChildTextureFormat::FChildTextureFormat(const TCHAR * PlatformFormatPrefix)
```

AST · строки 32–36

```
33 Инициализирует — : FormatPrefix(PlatformFormatPrefix)
34 Пустое тело функции.
```

<a id="sym-968719"></a>

## FChildTextureFormat::GetChildFormat

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 38 · function

```
const FChildTextureFormat * FChildTextureFormat::GetChildFormat() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 38–41

```
40 Возвращает this
```

<a id="sym-968720"></a>

## FChildTextureFormat::GetTiler

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 49 · function

```
const ITextureTiler * FChildTextureFormat::GetTiler() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–52

```
51 Возвращает nullptr
```

<a id="sym-968721"></a>

## FChildTextureFormat::GetBaseFormatName

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 54 · function

```
FName FChildTextureFormat::GetBaseFormatName(FName ChildFormatName) const
```

AST · строки 54–57

```
56 Возвращает FName(*(ChildFormatName.ToString().Replace(*FormatPrefix, TEXT(""))))
```

<a id="sym-968722"></a>

## FChildTextureFormat::GetBaseFormatObject

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 62 · function

```
const ITextureFormat * FChildTextureFormat::GetBaseFormatObject(FName FormatName) const
```

AST · строки 62–72

```
64 Объявляет — FName BaseFormatName = GetBaseFormatName(FormatName);
66 Объявляет — ITextureFormatManagerModule& TFM = GetTextureFormatManagerRef();
67 Объявляет — const ITextureFormat* FormatObject = TFM.FindTextureFormat(BaseFormatName);
69 Вызывает checkf(FormatObject != nullptr, TEXT("Bad FormatName %s passed to FChildTextureFormat::GetBaseFormatObject()"), *BaseFormatName.ToString())
71 Возвращает FormatObject
```

<a id="sym-968723"></a>

## FChildTextureFormat::AddBaseTextureFormatModules

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 77 · function

```
void FChildTextureFormat::AddBaseTextureFormatModules(const TCHAR * ModuleNameWildcard)
```

AST · строки 77–94

```
79 Объявляет — TArray<FName> Modules;
80 Вызывает FModuleManager::Get().FindModules(ModuleNameWildcard, Modules)
82 Перебор — for (FName ModuleName : Modules)
84   Объявляет — ITextureFormatModule * TFModule = FModuleManager::LoadModulePtr<ITextureFormatModule>(ModuleName);
85   Если ( TFModule != nullptr )
87     Объявляет — ITextureFormat* BaseFormat = TFModule->GetTextureFormat();
88     Если ( BaseFormat != nullptr )
90       Вызывает BaseFormat->GetSupportedFormats(BaseFormats)
```

<a id="sym-968724"></a>

## FChildTextureFormat::FinishAddBaseTextureFormatModules

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 96 · function

```
void FChildTextureFormat::FinishAddBaseTextureFormatModules()
```

AST · строки 96–109

```
99 Вызывает BaseFormats.Sort( FNameFastLess() )
100 Вызывает BaseFormats.SetNum( Algo::Unique( BaseFormats ) )
102 Вызывает check( SupportedFormatsCached.IsEmpty() )
103 Вызывает SupportedFormatsCached.Empty(BaseFormats.Num())
104 Перебор — for (FName BaseFormat : BaseFormats)
106   Объявляет — FName ChildFormat(*(FormatPrefix + BaseFormat.ToString()));
107   Вызывает SupportedFormatsCached.Add(ChildFormat)
```

<a id="sym-968725"></a>

## FChildTextureFormat::GetBaseFormatConfigOverride

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 112 · function

```
FCbObjectView FChildTextureFormat::GetBaseFormatConfigOverride(const FCbObjectView & ObjView) const
```

AST · строки 112–115

```
114 Возвращает ObjView.FindView("BaseTextureFormatConfig").AsObjectView()
```

<a id="sym-968726"></a>

## FChildTextureFormat::GetBaseTextureBuildSettings

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 117 · function

```
FTextureBuildSettings FChildTextureFormat::GetBaseTextureBuildSettings(const FTextureBuildSettings & BuildSettings) const
```

AST · строки 117–123

```
119 Объявляет — FTextureBuildSettings BaseSettings = BuildSettings;
120 Записывает в BaseSettings.TextureFormatName значение GetBaseFormatName(BuildSettings.TextureFormatName)
121 Записывает в BaseSettings.FormatConfigOverride значение GetBaseFormatConfigOverride(BuildSettings.FormatConfigOverride)
122 Возвращает BaseSettings
```

<a id="sym-968727"></a>

## FChildTextureFormat::GetChildFormatVersion

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 129 · prototype

```
uint8 FChildTextureFormat::GetChildFormatVersion(FName Format,const FTextureBuildSettings * BuildSettings) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968728"></a>

## FChildTextureFormat::GetChildDerivedDataKeyString

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 135 · prototype

```
FString FChildTextureFormat::GetChildDerivedDataKeyString(const FTextureBuildSettings & InBuildSettings,int32 InMipCount,const FIntVector3 & InMip0Dimensions) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968729"></a>

## FChildTextureFormat::ExportGlobalChildFormatConfig

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 143 · function

```
FCbObject FChildTextureFormat::ExportGlobalChildFormatConfig(const FTextureBuildSettings & BuildSettings) const
```

Возвращает результат FCbObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FCbObject()
```

<a id="sym-968730"></a>

## FChildTextureFormat::GetChildFormatConfigOverride

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 154 · function

```
FCbObjectView FChildTextureFormat::GetChildFormatConfigOverride(const FCbObjectView & ObjView) const
```

AST · строки 154–157

```
156 Возвращает ObjView.FindView("ChildTextureFormatConfig").AsObjectView()
```

<a id="sym-968731"></a>

## FChildTextureFormat::GetSupportedFormats

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 163 · function

```
void FChildTextureFormat::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление OutFormats.Append с аргументами SupportedFormatsCached. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OutFormats.Append(SupportedFormatsCached)
```

<a id="sym-968732"></a>

## FChildTextureFormat::SupportsEncodeSpeed

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 168 · function

```
bool FChildTextureFormat::SupportsEncodeSpeed(FName Format,const ITargetPlatformSettings * TargetPlatform) const
```

AST · строки 168–171

```
170 Возвращает GetBaseFormatObject(Format)->SupportsEncodeSpeed(Format, TargetPlatform)
```

<a id="sym-968733"></a>

## FChildTextureFormat::CanAcceptNonF32Source

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 173 · function

```
bool FChildTextureFormat::CanAcceptNonF32Source(FName Format) const
```

AST · строки 173–176

```
175 Возвращает GetBaseFormatObject(Format)->CanAcceptNonF32Source(Format)
```

<a id="sym-968734"></a>

## FChildTextureFormat::GetEncoderName

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 178 · function

```
FName FChildTextureFormat::GetEncoderName(FName Format) const
```

AST · строки 178–181

```
180 Возвращает GetBaseFormatObject(Format)->GetEncoderName(Format)
```

<a id="sym-968735"></a>

## FChildTextureFormat::GetVersion

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 183 · function

```
uint16 FChildTextureFormat::GetVersion(FName Format,const FTextureBuildSettings * BuildSettings) const
```

AST · строки 183–192

```
185 Объявляет — uint16 BaseVersion = GetBaseFormatObject(Format)->GetVersion(Format, BuildSettings);
186 Вызывает checkf(BaseVersion < 256, TEXT("BaseFormat for %s had too large a version (%d), must fit in 8bits"), *Format.ToString(), BaseVersion)
188 Объявляет — uint8 ChildVersion = GetChildFormatVersion(Format, BuildSettings);
191 Возвращает (uint16)((BaseVersion << 8) | ChildVersion)
```

<a id="sym-968736"></a>

## FChildTextureFormat::GetDerivedDataKeyString

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 194 · function

```
FString FChildTextureFormat::GetDerivedDataKeyString(const FTextureBuildSettings & InBuildSettings,int32 InMipCount,const FIntVector3 & InMip0Dimensions) const
```

AST · строки 194–202

```
196 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(InBuildSettings);
198 Объявляет — FString BaseString = GetBaseFormatObject(InBuildSettings.TextureFormatName)->GetDerivedDataKeyString(BaseSettings, InMipCount, InMip0Dimensions);
199 Объявляет — FString ChildString = GetChildDerivedDataKeyString(InBuildSettings, InMipCount, InMip0Dimensions);
201 Возвращает BaseString + ChildString
```

<a id="sym-968737"></a>

## FChildTextureFormat::GetEncodedPixelFormat

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 204 · function

```
EPixelFormat FChildTextureFormat::GetEncodedPixelFormat(const FTextureBuildSettings & InBuildSettings,bool bImageHasAlphaChannel) const
```

AST · строки 204–208

```
206 Объявляет — FTextureBuildSettings Settings = GetBaseTextureBuildSettings(InBuildSettings);
207 Возвращает GetBaseFormatObject(InBuildSettings.TextureFormatName)->GetEncodedPixelFormat(Settings, bImageHasAlphaChannel)
```

<a id="sym-968738"></a>

## FChildTextureFormat::CompressBaseImage

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 210 · function

```
bool FChildTextureFormat::CompressBaseImage(const FImage & InImage,const FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,FCompressedImage2D & OutCompressedImage) const
```

AST · строки 210–231

```
222 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(BuildSettings);
225 Если (GetBaseFormatObject(BuildSettings.TextureFormatName)->CompressImage(InImage, BaseSettings, InMip0Dimensions, InMip0NumSlicesNoDepth, InMipIndex, InMipCount, DebugTexturePathName, bImageHasAlphaChannel, OutCompressedImage) == false)
227   Вызывает UE_LOGF(LogTemp, Error, "Failed to compress with base compressor [format %ls]", *BaseSettings.TextureFormatName.ToString())
228   Возвращает false
230 Возвращает true
```

<a id="sym-968739"></a>

## FChildTextureFormat::CompressBaseImageTiled

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 233 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FChildTextureFormat::CompressBaseImageTiled(const FImage * Images,uint32 NumImages,const FTextureBuildSettings & BuildSettings,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,TSharedPtr<FTilerSettings> & TilerSettings,FCompressedImage2D & OutCompressedImage) const
```

AST · строки 233–252

```
243 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(BuildSettings);
246 Если (GetBaseFormatObject(BuildSettings.TextureFormatName)->CompressImageTiled(Images, NumImages, BaseSettings, DebugTexturePathName, bImageHasAlphaChannel, TilerSettings, OutCompressedImage) == false)
248   Вызывает UE_LOGF(LogTemp, Error, "Failed to compress with base tiled compressor [format %ls]", *BaseSettings.TextureFormatName.ToString())
249   Возвращает false
251 Возвращает true
```

<a id="sym-968740"></a>

## FChildTextureFormat::PrepareTiling

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 254 · function

```
bool FChildTextureFormat::PrepareTiling(const FImage * Images,const uint32 NumImages,const FTextureBuildSettings & BuildSettings,bool bImageHasAlphaChannel,TSharedPtr<FTilerSettings> & OutTilerSettings,TArray<FCompressedImage2D> & OutCompressedImages) const
```

AST · строки 254–266

```
263 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(BuildSettings);
265 Возвращает GetBaseFormatObject(BuildSettings.TextureFormatName)->PrepareTiling(Images, NumImages, BaseSettings, bImageHasAlphaChannel, OutTilerSettings, OutCompressedImages)
```

<a id="sym-968741"></a>

## FChildTextureFormat::SetTiling

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 268 · function

```
bool FChildTextureFormat::SetTiling(const FTextureBuildSettings & BuildSettings,TSharedPtr<FTilerSettings> & TilerSettings,const TArray64<uint8> & ReorderedBlocks,uint32 NumBlocks) const
```

AST · строки 268–278

```
275 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(BuildSettings);
277 Возвращает GetBaseFormatObject(BuildSettings.TextureFormatName)->SetTiling(BaseSettings, TilerSettings, ReorderedBlocks, NumBlocks)
```

<a id="sym-968742"></a>

## FChildTextureFormat::ReleaseTiling

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 280 · function

```
void FChildTextureFormat::ReleaseTiling(const FTextureBuildSettings & BuildSettings,TSharedPtr<FTilerSettings> & TilerSettings) const
```

AST · строки 280–285

```
282 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(BuildSettings);
284 Возвращает GetBaseFormatObject(BuildSettings.TextureFormatName)->ReleaseTiling(BuildSettings, TilerSettings)
```

<a id="sym-968743"></a>

## FChildTextureFormat::ExportGlobalFormatConfig

Source/Developer/TextureFormat/Public/ChildTextureFormat.h, строка 289 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FCbObject FChildTextureFormat::ExportGlobalFormatConfig(const FTextureBuildSettings & BuildSettings) const
```

AST · строки 289–317

```
291 Объявляет — FTextureBuildSettings BaseSettings = GetBaseTextureBuildSettings(BuildSettings);
293 Объявляет — FCbObject BaseObj = GetBaseFormatObject(BuildSettings.TextureFormatName)->ExportGlobalFormatConfig(BaseSettings);
294 Объявляет — FCbObject ChildObj = ExportGlobalChildFormatConfig(BuildSettings);
296 Если (!BaseObj && !ChildObj)
298   Возвращает FCbObject()
301 Объявляет — FCbWriter Writer;
302 Вызывает Writer.BeginObject("TextureFormatConfig")
304 Если (BaseObj)
306   Вызывает Writer.AddObject("BaseTextureFormatConfig", BaseObj)
309 Если (ChildObj)
311   Вызывает Writer.AddObject("ChildTextureFormatConfig", ChildObj)
314 Вызывает Writer.EndObject()
316 Возвращает Writer.Save().AsObject()
```

<a id="sym-968744"></a>

## FTextureFormatCompressorCaps::FTextureFormatCompressorCaps

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 19 · function

```
FTextureFormatCompressorCaps::FTextureFormatCompressorCaps()
```

AST · строки 19–23

```
20 Инициализирует — : MaxTextureDimension_DEPRECATED(TNumericLimits<uint32>::Max()) , NumMipsInTail_DEPRECATED(0) , ExtData_DEPRECATED(0)
23 Пустое тело функции.
```

<a id="sym-968745"></a>

## GetStreamingDisabledForNonVirtualTextureProperties

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 49 · function

```
bool GetStreamingDisabledForNonVirtualTextureProperties(bool bInCubeMap,bool bInVolumeTexture,bool bInTextureArray,const FTextureEngineParameters & InEngineParameters)
```

AST · строки 49–64

```
51 Если (bInCubeMap)
53   Возвращает true
55 Если (bInVolumeTexture && InEngineParameters.bEngineSupportsVolumeTextureStreaming == false)
57   Возвращает true
59 Если (bInTextureArray && InEngineParameters.bEngineSupportsTexture2DArrayStreaming == false)
61   Возвращает true
63 Возвращает false
```

<a id="sym-968746"></a>

## GetNumStreamingMipsDirect

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 122 · function

```
int32 GetNumStreamingMipsDirect(int32 InNumMips,bool bInCubeMap,bool bInVolumeTexture,bool bInTextureArray,const FEncodedTextureExtendedData * InExtendedData,const FTextureEngineParameters & InEngineParameters)
```

AST · строки 122–146

```
124 Объявляет — bool bAllowStreaming = true;
126 Объявляет — const bool bDisableStreaming = GetStreamingDisabledForNonVirtualTextureProperties(bInCubeMap, bInVolumeTexture, bInTextureArray, InEngineParameters);
127 Если (bDisableStreaming)
128   Записывает в bAllowStreaming значение false
131 Объявляет — int32 NumStreamingMips = 0;
132 Если (bAllowStreaming)
136   Объявляет — int32 NumMipsInTail = 0;
137   Если (InExtendedData)
139     Записывает в NumMipsInTail значение InExtendedData->NumMipsInTail
142   Объявляет — int32 NumInlineMips = FMath::Max(NumMipsInTail, InEngineParameters.NumInlineDerivedMips);
143   Записывает в NumStreamingMips значение FMath::Max(0, InNumMips - NumInlineMips)
145 Возвращает NumStreamingMips
```

<a id="sym-968747"></a>

## GetNumNonStreamingMipsDirect

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 157 · function

```
int32 GetNumNonStreamingMipsDirect(int32 InNumMips,int32 InTopMipSizeX,int32 InTopMipSizeY,EPixelFormat InPixelFormat,int32 InNumMipsInTail,int32 InNumInlineDerivedMips)
```

AST · строки 157–195

```
159 Если (InNumMips <= 1)
161   Возвращает InNumMips
164 Объявляет — int32 NumNonStreamingMips = 1;
167 Если (InNumMipsInTail)
170   Записывает в NumNonStreamingMips значение FMath::Max(NumNonStreamingMips, InNumMipsInTail)
172 Записывает в NumNonStreamingMips значение FMath::Max(NumNonStreamingMips, InNumInlineDerivedMips)
173 Записывает в NumNonStreamingMips значение FMath::Min(NumNonStreamingMips, InNumMips)
175 Если ( RequiresBlock4Alignment(InPixelFormat) )
180   Если ( FMath::IsPowerOfTwo(InTopMipSizeX) && FMath::IsPowerOfTwo(InTopMipSizeY) )
184     Записывает в NumNonStreamingMips значение FMath::Max<int32>(NumNonStreamingMips, InNumMips - FPlatformMath::FloorLog2(InTopMipSizeX / 4))
185     Записывает в NumNonStreamingMips значение FMath::Max<int32>(NumNonStreamingMips, InNumMips - FPlatformMath::FloorLog2(InTopMipSizeY / 4))
187   Иначе
190     Записывает в NumNonStreamingMips значение InNumMips
194 Возвращает NumNonStreamingMips
```

<a id="sym-968748"></a>

## FEncodedTextureDescription::operator ==

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 217 · function

```
bool FEncodedTextureDescription::operator ==(const FEncodedTextureDescription & OtherTextureDescription) const
```

AST · строки 217–228

```
219 Возвращает TopMipSizeX == OtherTextureDescription.TopMipSizeX && TopMipSizeY == OtherTextureDescription.TopMipSizeY && TopMipVolumeSizeZ == OtherTextureDescription.TopMipVolumeSizeZ && ArraySlices == OtherTextureDescription.ArraySlices && PixelFormat == OtherTextureDescription.PixelFormat && NumMips == OtherTextureDescription.NumMips && bCubeMap == OtherTextureDescription.bCubeMap && bTextureArray == OtherTextureDescription.bTextureArray && bVolumeTexture == OtherTextureDescription.bVolumeTexture
```

<a id="sym-968749"></a>

## FEncodedTextureDescription::GetRHIStyleSizeZ

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 234 · function

```
int32 FEncodedTextureDescription::GetRHIStyleSizeZ(int32 InMipIndex) const
```

AST · строки 234–237

```
236 Возвращает (bVolumeTexture || bTextureArray) ? GetNumSlices_WithDepth(InMipIndex) : 1
```

<a id="sym-968750"></a>

## FEncodedTextureDescription::GetNumSlices_WithDepth

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 241 · function

```
int32 FEncodedTextureDescription::GetNumSlices_WithDepth(int32 InMipIndex) const
```

AST · строки 241–257

```
243 Если (bVolumeTexture)
245   Вызывает check(bTextureArray == false && bCubeMap == false)
246   Вызывает check(InMipIndex < NumMips)
247   Возвращает FMath::Max(TopMipVolumeSizeZ >> InMipIndex, 1)
250 Вызывает check ((bTextureArray && ArraySlices >= 1) || (!bTextureArray && ArraySlices == 1))
251 Объявляет — int32 Slices = ArraySlices;
252 Если (bCubeMap)
254   Обновляет Slices операцией *= с 6
256 Возвращает Slices
```

<a id="sym-968751"></a>

## FEncodedTextureDescription::GetNumSlices_NoDepth

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 261 · function

```
int32 FEncodedTextureDescription::GetNumSlices_NoDepth() const
```

AST · строки 261–276

```
263 Если (bVolumeTexture)
265   Вызывает check(bTextureArray == false && bCubeMap == false)
266   Возвращает 1
269 Вызывает check((bTextureArray && ArraySlices >= 1) || (!bTextureArray && ArraySlices == 1))
270 Объявляет — int32 Slices = ArraySlices;
271 Если (bCubeMap)
273   Обновляет Slices операцией *= с 6
275 Возвращает Slices
```

<a id="sym-968752"></a>

## FEncodedTextureDescription::GetMipWidth

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 278 · function

```
int32 FEncodedTextureDescription::GetMipWidth(int32 InMipIndex) const
```

Возвращает результат FMath::Max с аргументами TopMipSizeX >> InMipIndex, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает FMath::Max(TopMipSizeX >> InMipIndex, 1)
```

<a id="sym-968753"></a>

## FEncodedTextureDescription::GetMipHeight

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 282 · function

```
int32 FEncodedTextureDescription::GetMipHeight(int32 InMipIndex) const
```

Возвращает результат FMath::Max с аргументами TopMipSizeY >> InMipIndex, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает FMath::Max(TopMipSizeY >> InMipIndex, 1)
```

<a id="sym-968754"></a>

## FEncodedTextureDescription::GetMipDepth

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 287 · function

```
int32 FEncodedTextureDescription::GetMipDepth(int32 InMipIndex) const
```

AST · строки 287–290

```
289 Возвращает bVolumeTexture ? FMath::Max(TopMipVolumeSizeZ >> InMipIndex, 1) : 1
```

<a id="sym-968755"></a>

## FEncodedTextureDescription::GetMipWidth

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 291 · function

```
int32 FEncodedTextureDescription::GetMipWidth(int32 InTextureWidth,int32 InMipIndex)
```

Возвращает результат FMath::Max с аргументами InTextureWidth >> InMipIndex, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает FMath::Max(InTextureWidth >> InMipIndex, 1)
```

<a id="sym-968756"></a>

## FEncodedTextureDescription::GetMipHeight

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 295 · function

```
int32 FEncodedTextureDescription::GetMipHeight(int32 InTextureHeight,int32 InMipIndex)
```

Возвращает результат FMath::Max с аргументами InTextureHeight >> InMipIndex, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает FMath::Max(InTextureHeight >> InMipIndex, 1)
```

<a id="sym-968757"></a>

## FEncodedTextureDescription::GetMipDepth

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 299 · function

```
int32 FEncodedTextureDescription::GetMipDepth(int32 InTextureDepth,int32 InMipIndex,bool bInVolumeTexture)
```

AST · строки 299–302

```
301 Возвращает bInVolumeTexture ? FMath::Max(InTextureDepth >> InMipIndex, 1) : 1
```

<a id="sym-968758"></a>

## FEncodedTextureDescription::GetMipDimensions

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 306 · function

```
FIntVector3 FEncodedTextureDescription::GetMipDimensions(int32 InMipIndex) const
```

AST · строки 306–313

```
308 Объявляет — FIntVector3 Results;
309 Записывает в Results.X значение GetMipWidth(InMipIndex)
310 Записывает в Results.Y значение GetMipHeight(InMipIndex)
311 Записывает в Results.Z значение GetMipDepth(InMipIndex)
312 Возвращает Results
```

<a id="sym-968759"></a>

## FEncodedTextureDescription::GetMipSizeInBytes

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 316 · function

```
uint64 FEncodedTextureDescription::GetMipSizeInBytes(int32 InMipIndex) const
```

AST · строки 316–321

```
318 Объявляет — FIntVector3 MipDims = GetMipDimensions(InMipIndex);
319 Объявляет — uint64 SliceByteCount = GPixelFormats[PixelFormat].Get2DImageSizeInBytes(MipDims.X, MipDims.Y);
320 Возвращает SliceByteCount * GetNumSlices_WithDepth(InMipIndex)
```

<a id="sym-968760"></a>

## FEncodedTextureDescription::GetMipSliceSizeInBytes

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 324 · function

```
uint64 FEncodedTextureDescription::GetMipSliceSizeInBytes(int32 InMipIndex) const
```

AST · строки 324–328

```
326 Объявляет — FIntVector3 MipDims = GetMipDimensions(InMipIndex);
327 Возвращает GPixelFormats[PixelFormat].Get2DImageSizeInBytes(MipDims.X, MipDims.Y)
```

<a id="sym-968761"></a>

## FEncodedTextureDescription::GetMipSliceRowPitchBytes

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 331 · function

```
uint64 FEncodedTextureDescription::GetMipSliceRowPitchBytes(int32 InMipIndex) const
```

AST · строки 331–335

```
333 Объявляет — const uint64 WidthInBlocks = GPixelFormats[PixelFormat].GetBlockCountForWidth(GetMipWidth(InMipIndex));
334 Возвращает WidthInBlocks * GPixelFormats[PixelFormat].BlockBytes
```

<a id="sym-968762"></a>

## FEncodedTextureDescription::GetNumStreamingMips

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 339 · function

```
int32 FEncodedTextureDescription::GetNumStreamingMips(const FEncodedTextureExtendedData * InExtendedData,const FTextureEngineParameters & InEngineParameters) const
```

Возвращает результат GetNumStreamingMipsDirect с аргументами NumMips, bCubeMap, bVolumeTexture, bTextureArray, InExtendedData, InEngineParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает GetNumStreamingMipsDirect(NumMips, bCubeMap, bVolumeTexture, bTextureArray, InExtendedData, InEngineParameters)
```

<a id="sym-968763"></a>

## FEncodedTextureDescription::GetNumNonStreamingMips

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 346 · function

```
int32 FEncodedTextureDescription::GetNumNonStreamingMips(const FEncodedTextureExtendedData * InExtendedData,const FTextureEngineParameters & InEngineParameters)
```

Возвращает результат GetNumNonStreamingMipsDirect с аргументами NumMips, TopMipSizeX, TopMipSizeY, PixelFormat, InExtendedData ? InExtendedData->NumMipsInTail : 0, InEngineParameters.NumInlineDerivedMips. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает GetNumNonStreamingMipsDirect(NumMips, TopMipSizeX, TopMipSizeY, PixelFormat, InExtendedData ? InExtendedData->NumMipsInTail : 0, InEngineParameters.NumInlineDerivedMips)
```

<a id="sym-968764"></a>

## FEncodedTextureDescription::GetLinearMipSizesInBytes

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 353 · function

```
void FEncodedTextureDescription::GetLinearMipSizesInBytes(TArray<uint64,TInlineAllocator<FEncodedTextureExtendedData::MAX_TEXTURE_MIP_COUNT>> & OutMipSizesInBytes) const
```

AST · строки 353–360

```
355 Вызывает OutMipSizesInBytes.SetNumUninitialized(NumMips)
356 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; MipIndex++)
358   Записывает в OutMipSizesInBytes[MipIndex] значение GetMipSizeInBytes(MipIndex)
```

<a id="sym-968765"></a>

## FEncodedTextureDescription::GetEncodedMipIterators

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 372 · function

```
void FEncodedTextureDescription::GetEncodedMipIterators(const FEncodedTextureExtendedData * InExtendedData,int32 & OutMipTailIndex,int32 & OutMipsInTail) const
```

AST · строки 372–381

```
374 Записывает в OutMipTailIndex значение NumMips - 1
375 Записывает в OutMipsInTail значение 1
376 Если (InExtendedData && InExtendedData->NumMipsInTail > 1)
378   Записывает в OutMipsInTail значение InExtendedData->NumMipsInTail
379   Записывает в OutMipTailIndex значение NumMips - OutMipsInTail
```

<a id="sym-968766"></a>

## FEncodedTextureDescription::GetNumEncodedMips

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 386 · function

```
int32 FEncodedTextureDescription::GetNumEncodedMips(const FEncodedTextureExtendedData * InExtendedData) const
```

AST · строки 386–394

```
388 Если (InExtendedData && InExtendedData->NumMipsInTail > 1)
391   Возвращает NumMips - InExtendedData->NumMipsInTail + 1
393 Возвращает NumMips
```

<a id="sym-968767"></a>

## FEncodedTextureDescription::GetDescriptionForMipLevel

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 397 · function

```
FEncodedTextureDescription FEncodedTextureDescription::GetDescriptionForMipLevel(const FEncodedTextureExtendedData * InExtendedData,int32 InMipIndex) const
```

AST · строки 397–416

```
399 Вызывает check(InMipIndex < NumMips)
401 Объявляет — FEncodedTextureDescription MipTextureDescription = *this;
402 Объявляет — FIntVector3 TailFirstMipDims = GetMipDimensions(InMipIndex);
403 Записывает в MipTextureDescription.TopMipSizeX значение TailFirstMipDims.X
404 Записывает в MipTextureDescription.TopMipSizeY значение TailFirstMipDims.Y
405 Записывает в MipTextureDescription.TopMipVolumeSizeZ значение TailFirstMipDims.Z
406 Записывает в MipTextureDescription.NumMips значение 1
407 Если (InExtendedData && InExtendedData->NumMipsInTail && InMipIndex >= NumMips - InExtendedData->NumMipsInTail)
410   Вызывает check(InMipIndex == NumMips - InExtendedData->NumMipsInTail)
413   Записывает в MipTextureDescription.NumMips значение IntCastChecked<uint8>(InExtendedData->NumMipsInTail)
415 Возвращает MipTextureDescription
```

<a id="sym-968768"></a>

## FEncodedTextureDescription::RemoveTopMips

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 418 · function

```
FEncodedTextureDescription FEncodedTextureDescription::RemoveTopMips(const FEncodedTextureExtendedData * InExtendedData,int32 InRemoveCount) const
```

AST · строки 418–437

```
420 Вызывает check(InRemoveCount < NumMips)
422 Объявляет — FEncodedTextureDescription MipTextureDescription = *this;
423 Объявляет — FIntVector3 TailFirstMipDims = GetMipDimensions(InRemoveCount);
424 Записывает в MipTextureDescription.TopMipSizeX значение TailFirstMipDims.X
425 Записывает в MipTextureDescription.TopMipSizeY значение TailFirstMipDims.Y
426 Записывает в MipTextureDescription.TopMipVolumeSizeZ значение TailFirstMipDims.Z
427 Записывает в MipTextureDescription.NumMips значение NumMips - static_cast<uint8>(InRemoveCount)
428 Если (InExtendedData && InExtendedData->NumMipsInTail && InRemoveCount >= NumMips - InExtendedData->NumMipsInTail)
431   Вызывает check(InRemoveCount == NumMips - InExtendedData->NumMipsInTail)
434   Записывает в MipTextureDescription.NumMips значение IntCastChecked<uint8>(InExtendedData->NumMipsInTail)
436 Возвращает MipTextureDescription
```

<a id="sym-968769"></a>

## ITextureTiler::GetExtendedDataForTexture

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 458 · prototype

```
FEncodedTextureExtendedData ITextureTiler::GetExtendedDataForTexture(const FEncodedTextureDescription & InTextureDescription,int8 InLODBias) const
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968770"></a>

## ITextureTiler::GetBuildFunctionName

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 460 · prototype

```
const FUtf8StringView ITextureTiler::GetBuildFunctionName() const
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968771"></a>

## ITextureTiler::GetDetileBuildFunctionName

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 461 · prototype

```
const FUtf8StringView ITextureTiler::GetDetileBuildFunctionName() const
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968772"></a>

## ITextureTiler::ProcessMipLevel

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 468 · prototype

```
FSharedBuffer ITextureTiler::ProcessMipLevel(const FEncodedTextureDescription & InTextureDescription,const FEncodedTextureExtendedData & InExtendedData,TArrayView<FMemoryView> InLinearSurfaces,int32 InMipIndex) const
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968773"></a>

## ITextureTiler::DetileMipChain

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 474 · function

```
bool ITextureTiler::DetileMipChain(FEncodedTextureDescription::FUniqueBufferMipChain & OutLinearMips,FEncodedTextureDescription::FSharedBufferMipChain InTiledMips,const FEncodedTextureDescription & InTextureDescription,const FEncodedTextureExtendedData & InExtendedData,const FString & InTexturePathName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 474–477

```
476 Возвращает false
```

<a id="sym-968774"></a>

## ITextureFormat::AllowParallelBuild

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 496 · function

```
bool ITextureFormat::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 496–499

```
498 Возвращает false
```

<a id="sym-968775"></a>

## ITextureFormat::GetEncoderName

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 506 · prototype

```
FName ITextureFormat::GetEncoderName(FName Format) const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968776"></a>

## ITextureFormat::SupportsEncodeSpeed

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 512 · function

```
bool ITextureFormat::SupportsEncodeSpeed(FName Format,const ITargetPlatformSettings * TargetPlatform) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 512–515

```
514 Возвращает false
```

<a id="sym-968777"></a>

## ITextureFormat::CanAcceptNonF32Source

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 520 · function

```
bool ITextureFormat::CanAcceptNonF32Source(FName Format) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 520–523

```
522 Возвращает false
```

<a id="sym-968778"></a>

## ITextureFormat::GetDecodeBuildFunctionName

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 526 · function

```
const FUtf8StringView ITextureFormat::GetDecodeBuildFunctionName() const
```

Возвращает результат UTF8TEXTVIEW с аргументами "DecodeUnsupported". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает UTF8TEXTVIEW("DecodeUnsupported")
```

<a id="sym-968779"></a>

## ITextureFormat::GetVersion

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 537 · prototype

```
uint16 ITextureFormat::GetVersion(FName Format,const FTextureBuildSettings * BuildSettings=nullptr) const
```

Явное объявление · строки 537–537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968780"></a>

## ITextureFormat::GetDerivedDataKeyString

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 551 · function

```
FString ITextureFormat::GetDerivedDataKeyString(const FTextureBuildSettings & InBuildSettings,int32 InMipCount,const FIntVector3 & InMip0Dimensions) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает TEXT("")
```

<a id="sym-968781"></a>

## ITextureFormat::GetSupportedFormats

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 561 · prototype

```
void ITextureFormat::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968782"></a>

## ITextureFormat::GetFormatCapabilities

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 569 · function

```
FTextureFormatCompressorCaps ITextureFormat::GetFormatCapabilities() const
```

Возвращает результат FTextureFormatCompressorCaps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает FTextureFormatCompressorCaps()
```

<a id="sym-968783"></a>

## ITextureFormat::GetFormatCapabilitiesEx

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 577 · function

```
FTextureFormatCompressorCaps ITextureFormat::GetFormatCapabilitiesEx(const FTextureBuildSettings & BuildSettings,uint32 NumMips,const struct FImage & ExampleImage,bool bImageHasAlphaChannel) const
```

Возвращает результат FTextureFormatCompressorCaps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает FTextureFormatCompressorCaps()
```

<a id="sym-968784"></a>

## ITextureFormat::GetPixelFormatForImage

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 586 · function

```
EPixelFormat ITextureFormat::GetPixelFormatForImage(const FTextureBuildSettings & BuildSettings,const struct FImage & Image,bool bImageHasAlphaChannel) const
```

Возвращает результат GetEncodedPixelFormat с аргументами BuildSettings, bImageHasAlphaChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает GetEncodedPixelFormat(BuildSettings, bImageHasAlphaChannel)
```

<a id="sym-968785"></a>

## ITextureFormat::GetEncodedPixelFormat

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 598 · function

```
EPixelFormat ITextureFormat::GetEncodedPixelFormat(const FTextureBuildSettings & InBuildSettings,bool bInImageHasAlphaChannel) const
```

AST · строки 598–601

```
600 Возвращает PF_Unknown
```

<a id="sym-968786"></a>

## ITextureFormat::GetExtendedDataForTexture

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 608 · function

```
FEncodedTextureExtendedData ITextureFormat::GetExtendedDataForTexture(const FEncodedTextureDescription & InTextureDescription,int8 InLODBias) const
```

AST · строки 608–613

```
610 Объявляет — FEncodedTextureExtendedData ExtendedData;
611 Вызывает InTextureDescription.GetLinearMipSizesInBytes(ExtendedData.MipSizesInBytes)
612 Возвращает ExtendedData
```

<a id="sym-968787"></a>

## ITextureFormat::CanDecodeFormat

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 616 · function

```
bool ITextureFormat::CanDecodeFormat(EPixelFormat InPixelFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 616–616

```
616 Возвращает false
```

<a id="sym-968788"></a>

## ITextureFormat::DecodeImage

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 621 · function

```
bool ITextureFormat::DecodeImage(int32 InSizeX,int32 InSizeY,int32 InNumSlices,EPixelFormat InPixelFormat,bool bInSRGB,const FName & InTextureFormatName,FSharedBuffer InEncodedData,FImage & OutImage,FStringView InTextureName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 621–624

```
623 Возвращает false
```

<a id="sym-968789"></a>

## ITextureFormat::CompressImage

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 640 · prototype

```
bool ITextureFormat::CompressImage(const FImage & Image,const FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,struct FCompressedImage2D & OutCompressedImage) const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968790"></a>

## ITextureFormat::CompressImageEx

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 668 · function

```
bool ITextureFormat::CompressImageEx(const FImage * Images,const uint32 NumImages,const FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,uint32 ExtData,FCompressedImage2D & OutCompressedImage) const
```

AST · строки 668–688

```
682 Если (Images == nullptr || NumImages > 1)
684   Возвращает false
687 Возвращает CompressImage(*Images, BuildSettings, InMip0Dimensions, InMip0NumSlicesNoDepth, InMipIndex, InMipCount, DebugTexturePathName, bImageHasAlphaChannel, OutCompressedImage)
```

<a id="sym-968791"></a>

## ITextureFormat::CompressImageTiled

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 711 · function

```
bool ITextureFormat::CompressImageTiled(const FImage * Images,uint32 NumImages,const FTextureBuildSettings & BuildSettings,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,TSharedPtr<FTilerSettings> & TilerSettings,struct FCompressedImage2D & OutCompressedImage) const
```

AST · строки 711–722

```
720 Вызывает unimplemented()
721 Возвращает false
```

<a id="sym-968792"></a>

## ITextureFormat::SupportsTiling

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 732 · function

```
bool ITextureFormat::SupportsTiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 732–735

```
734 Возвращает false
```

<a id="sym-968793"></a>

## ITextureFormat::PrepareTiling

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 748 · function

```
bool ITextureFormat::PrepareTiling(const FImage * Images,const uint32 NumImages,const FTextureBuildSettings & BuildSettings,bool bImageHasAlphaChannel,TSharedPtr<FTilerSettings> & OutTilerSettings,TArray<FCompressedImage2D> & OutCompressedImage) const
```

AST · строки 748–759

```
757 Вызывает unimplemented()
758 Возвращает false
```

<a id="sym-968794"></a>

## ITextureFormat::SetTiling

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 771 · function

```
bool ITextureFormat::SetTiling(const FTextureBuildSettings & BuildSettings,TSharedPtr<FTilerSettings> & TilerSettings,const TArray64<uint8> & ReorderedBlocks,uint32 NumBlocks) const
```

AST · строки 771–780

```
778 Вызывает unimplemented()
779 Возвращает false
```

<a id="sym-968795"></a>

## ITextureFormat::ReleaseTiling

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 789 · function

```
void ITextureFormat::ReleaseTiling(const FTextureBuildSettings & BuildSettings,TSharedPtr<FTilerSettings> & TilerSettings) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает unimplemented()
```

<a id="sym-968796"></a>

## ITextureFormat::ExportGlobalFormatConfig

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 803 · function

```
FCbObject ITextureFormat::ExportGlobalFormatConfig(const FTextureBuildSettings & BuildSettings) const
```

Возвращает результат FCbObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает FCbObject()
```

<a id="sym-968797"></a>

## ITextureFormat::GetAlternateTextureFormatPrefix

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 811 · function

```
FString ITextureFormat::GetAlternateTextureFormatPrefix() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает FString()
```

<a id="sym-968798"></a>

## ITextureFormat::GetChildFormat

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 816 · function

```
const FChildTextureFormat * ITextureFormat::GetChildFormat() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 816–819

```
818 Возвращает nullptr
```

<a id="sym-968799"></a>

## ITextureFormat::GetLatestSdkVersion

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 825 · function

```
FName ITextureFormat::GetLatestSdkVersion() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает FName()
```

<a id="sym-968800"></a>

## ITextureFormat::UsesTaskGraph

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 831 · function

```
bool ITextureFormat::UsesTaskGraph() const
```

AST · строки 831–835

```
833 Вызывает unimplemented()
834 Возвращает true
```

<a id="sym-968801"></a>

## ITextureFormat::~ITextureFormat

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormat.h, строка 840 · prototype

```
ITextureFormat::~ITextureFormat()
```

Явное объявление · строки 840–840

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968802"></a>

## ITextureFormatManagerModule::FindTextureFormat

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatManagerModule.h, строка 22 · prototype

```
const class ITextureFormat * ITextureFormatManagerModule::FindTextureFormat(FName Name)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968803"></a>

## ITextureFormatManagerModule::FindTextureFormatAndModule

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatManagerModule.h, строка 33 · prototype

```
const class ITextureFormat * ITextureFormatManagerModule::FindTextureFormatAndModule(FName Name,FName & OutModuleName,class ITextureFormatModule * & OutModule)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968804"></a>

## ITextureFormatManagerModule::GetAllTextureFormats

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatManagerModule.h, строка 40 · prototype

```
TArray<const class ITextureFormat * > ITextureFormatManagerModule::GetAllTextureFormats()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968805"></a>

## ITextureFormatManagerModule::Invalidate

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatManagerModule.h, строка 48 · function

```
void ITextureFormatManagerModule::Invalidate()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-968806"></a>

## ITextureFormatManagerModule::~ITextureFormatManagerModule

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatManagerModule.h, строка 53 · prototype

```
ITextureFormatManagerModule::~ITextureFormatManagerModule()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968807"></a>

## ITextureFormatModule::GetTextureFormat

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatModule.h, строка 23 · prototype

```
ITextureFormat * ITextureFormatModule::GetTextureFormat()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968808"></a>

## ITextureFormatModule::CanCallGetTextureFormats

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatModule.h, строка 29 · prototype

```
bool ITextureFormatModule::CanCallGetTextureFormats()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-968809"></a>

## ITextureFormatModule::~ITextureFormatModule

Source/Developer/TextureFormat/Public/Interfaces/ITextureFormatModule.h, строка 34 · prototype

```
ITextureFormatModule::~ITextureFormatModule()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-968810"></a>

## GetTextureFormatManager

Source/Developer/TextureFormat/Public/TextureFormatManager.h, строка 10 · function

```
ITextureFormatManagerModule * GetTextureFormatManager()
```

AST · строки 10–20

```
14 Объявляет — ITextureFormatManagerModule* TFMM = FModuleManager::GetModulePtr<ITextureFormatManagerModule>("TextureFormat");
15 Если ( TFMM == nullptr )
17   Вызывает UE_LOGF(LogInit, Error, "Texture format manager Ptr was requested but not available.")
19 Возвращает TFMM
```

<a id="sym-968811"></a>

## GetTextureFormatManagerRef

Source/Developer/TextureFormat/Public/TextureFormatManager.h, строка 23 · function

```
ITextureFormatManagerModule & GetTextureFormatManagerRef()
```

Границы Ctags · строки 23–32

```
25 Объявляет — class ITextureFormatManagerModule* TextureFormatManager = GetTextureFormatManager();
26 Если (!TextureFormatManager)
28   Вызывает UE_LOGF(LogInit, Fatal, "Texture format manager Ref was requested, but not available.")
29   Вызывает CA_ASSUME( TextureFormatManager != NULL )
31 Возвращает *TextureFormatManager
```

<a id="sym-968812"></a>

## FMemory_AstcThunk_Malloc

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 29 · function

```
void * FMemory_AstcThunk_Malloc(size_t Size,size_t Alignment)
```

Возвращает результат FMemory::Malloc с аргументами  Size ? Size : 1, Alignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FMemory::Malloc( Size ? Size : 1, Alignment )
```

<a id="sym-968813"></a>

## FMemory_AstcThunk_Free

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 34 · function

```
void FMemory_AstcThunk_Free(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами  Ptr . Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FMemory::Free( Ptr )
```

<a id="sym-968814"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 76 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureFormatASTC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968815"></a>

## FASTCTextureBuildFunction::GetName

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 80 · function

```
const UE::FUtf8SharedString & FASTCTextureBuildFunction::GetName() const
```

Границы Ctags · строки 80–84

```
82 Объявляет — static const UE::FUtf8SharedString Name(UTF8TEXTVIEW("ASTCTexture"));
83 Возвращает Name
```

<a id="sym-968816"></a>

## FASTCTextureBuildFunction::GetVersion

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 86 · function

```
void FASTCTextureBuildFunction::GetVersion(UE::DerivedData::FBuildVersionBuilder & Builder,ITextureFormat * & OutTextureFormatVersioning) const
```

AST · строки 86–91

```
88 Объявляет — static FGuid Version(TEXT("4788dab5-b99c-479f-bc34-6d7df1cf30e5"));
89 Операция — Builder << Version
90 Записывает в OutTextureFormatVersioning значение FModuleManager::GetModuleChecked<ITextureFormatModule>(TEXT("TextureFormatASTC")).GetTextureFormat()
```

<a id="sym-968817"></a>

## ENUM_SUPPORTED_FORMATS

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 109 · prototype

```
ENUM_SUPPORTED_FORMATS(DECL_FORMAT_NAME)
```

[Одноимённые определения макроса](macros.md#macro-514)

<a id="sym-968818"></a>

## IsNormalMapFormat

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 141 · function

```
bool IsNormalMapFormat(FName TextureFormatName)
```

AST · строки 141–148

```
143 Возвращает TextureFormatName == GTextureFormatNameASTC_NormalAG || TextureFormatName == GTextureFormatNameASTC_NormalRG || TextureFormatName == GTextureFormatNameASTC_NormalLA || TextureFormatName == GTextureFormatNameASTC_NormalRG_Precise
```

<a id="sym-968819"></a>

## IsHDRFormat

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 150 · function

```
bool IsHDRFormat(FName TextureFormatName)
```

Результат определяет оператор == для левого операнда TextureFormatName и правого операнда GTextureFormatNameASTC_RGB_HDR.

AST · строки 150–153

```
152 Возвращает TextureFormatName == GTextureFormatNameASTC_RGB_HDR
```

<a id="sym-968820"></a>

## IsRDOEncode

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 155 · function

```
bool IsRDOEncode(const FTextureBuildSettings & InBuildSettings)
```

AST · строки 155–172

```
157 Если (InBuildSettings.AstcEncVersion == NAME_None)
160   Возвращает false
163 Если (!IsHDRFormat(InBuildSettings.TextureFormatName))
166   Если (InBuildSettings.bOodleUsesRDO && InBuildSettings.OodleRDO != 0)
168     Возвращает true
171 Возвращает false
```

<a id="sym-968821"></a>

## GetDefaultCompressionBySizeValue

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 175 · function

```
int32 GetDefaultCompressionBySizeValue(FCbObjectView InFormatConfigOverride)
```

AST · строки 175–205

```
178 Если (InFormatConfigOverride)
181   Объявляет — FCbFieldView FieldView = InFormatConfigOverride.FindView("DefaultASTCQualityBySize");
182   Вызывает checkf(FieldView.HasValue(), TEXT("Missing DefaultASTCQualityBySize key from FormatConfigOverride"))
183   Объявляет — int32 CompressionModeValue = FieldView.AsInt32();
184   Вызывает checkf(!FieldView.HasError(), TEXT("Failed to parse DefaultASTCQualityBySize value from FormatConfigOverride"))
185   Возвращает CompressionModeValue
187 Иначе
191   Объявляет — auto GetCompressionModeValue = []() { // start at default quality, then lookup in .ini file int32 CompressionModeValue = 3; GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySize"), CompressionModeValue, GEngineIni); FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybysize="), CompressionModeValue); return FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SIZE); };
201   Объявляет — static int32 CompressionModeValue = GetCompressionModeValue();
203   Возвращает CompressionModeValue
```

<a id="sym-968822"></a>

## GetDefaultCompressionBySizeValue::__anond548678e0102

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 191 · function

```
GetDefaultCompressionBySizeValue::__anond548678e0102()
```

Лямбда AST · строки 191–199

```
191 Захват лямбды — []
193 Объявляет — int32 CompressionModeValue = 3;
194 Вызывает GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySize"), CompressionModeValue, GEngineIni)
196 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybysize="), CompressionModeValue)
198 Возвращает FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SIZE)
```

<a id="sym-968823"></a>

## GetDefaultCompressionBySizeValueHQ

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 207 · function

```
int32 GetDefaultCompressionBySizeValueHQ(FCbObjectView InFormatConfigOverride)
```

AST · строки 207–237

```
210 Если (InFormatConfigOverride)
213   Объявляет — FCbFieldView FieldView = InFormatConfigOverride.FindView("DefaultASTCQualityBySizeHQ");
214   Вызывает checkf(FieldView.HasValue(), TEXT("Missing DefaultASTCQualityBySizeHQ key from FormatConfigOverride"))
215   Объявляет — int32 CompressionModeValue = FieldView.AsInt32();
216   Вызывает checkf(!FieldView.HasError(), TEXT("Failed to parse DefaultASTCQualityBySizeHQ value from FormatConfigOverride"))
217   Возвращает CompressionModeValue
219 Иначе
223   Объявляет — auto GetCompressionModeValue = []() { // start at default quality, then lookup in .ini file int32 CompressionModeValue = 4; GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySizeHQ"), CompressionModeValue, GEngineIni); FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybysizehq="), CompressionModeValue); return FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SIZE); };
233   Объявляет — static int32 CompressionModeValue = GetCompressionModeValue();
235   Возвращает CompressionModeValue
```

<a id="sym-968824"></a>

## GetDefaultCompressionBySizeValueHQ::__anond548678e0202

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 223 · function

```
GetDefaultCompressionBySizeValueHQ::__anond548678e0202()
```

Лямбда AST · строки 223–231

```
223 Захват лямбды — []
225 Объявляет — int32 CompressionModeValue = 4;
226 Вызывает GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySizeHQ"), CompressionModeValue, GEngineIni)
228 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybysizehq="), CompressionModeValue)
230 Возвращает FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SIZE)
```

<a id="sym-968825"></a>

## GetDefaultCompressionBySpeedValue

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 239 · function

```
int32 GetDefaultCompressionBySpeedValue(FCbObjectView InFormatConfigOverride)
```

AST · строки 239–269

```
241 Если (InFormatConfigOverride)
244   Объявляет — FCbFieldView FieldView = InFormatConfigOverride.FindView("DefaultASTCQualityBySpeed");
245   Вызывает checkf(FieldView.HasValue(), TEXT("Missing DefaultASTCQualityBySpeed key from FormatConfigOverride"))
246   Объявляет — int32 CompressionModeValue = FieldView.AsInt32();
247   Вызывает checkf(!FieldView.HasError(), TEXT("Failed to parse DefaultASTCQualityBySpeed value from FormatConfigOverride"))
248   Возвращает CompressionModeValue
250 Иначе
255   Объявляет — auto GetCompressionModeValue = []() { // start at default quality, then lookup in .ini file int32 CompressionModeValue = 2; GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySpeed"), CompressionModeValue, GEngineIni); FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybyspeed="), CompressionModeValue); return FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SPEED); };
265   Объявляет — static int32 CompressionModeValue = GetCompressionModeValue();
267   Возвращает CompressionModeValue
```

<a id="sym-968826"></a>

## GetDefaultCompressionBySpeedValue::__anond548678e0302

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 255 · function

```
GetDefaultCompressionBySpeedValue::__anond548678e0302()
```

Лямбда AST · строки 255–263

```
255 Захват лямбды — []
257 Объявляет — int32 CompressionModeValue = 2;
258 Вызывает GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySpeed"), CompressionModeValue, GEngineIni)
260 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybyspeed="), CompressionModeValue)
262 Возвращает FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SPEED)
```

<a id="sym-968827"></a>

## GetQualityFormat

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 271 · function

```
EPixelFormat GetQualityFormat(const FTextureBuildSettings & BuildSettings)
```

AST · строки 271–343

```
275 Объявляет — const FCbObjectView& InFormatConfigOverride = BuildSettings.FormatConfigOverride;
276 Объявляет — int32 OverrideSizeValue= BuildSettings.CompressionQuality;
278 Объявляет — bool bIsNormalMap = IsNormalMapFormat(BuildSettings.TextureFormatName);
280 Если ( bIsNormalMap )
285   Если ( BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalRG_Precise )
287     Возвращает PF_ASTC_6x6_NORM_RG
289   Иначе
291     Возвращает PF_ASTC_6x6
294 Иначе
294   Если (BuildSettings.bVirtualStreamable)
296     Возвращает PF_ASTC_4x4
301 Объявляет — bool bIsHQ = BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGBA_HQ;
302 Объявляет — bool bHDRFormat = IsHDRFormat(BuildSettings.TextureFormatName);
304 Если ( OverrideSizeValue < 0 )
306   Если ( bIsHQ )
308     Записывает в OverrideSizeValue значение GetDefaultCompressionBySizeValueHQ(InFormatConfigOverride)
310   Иначе
312     Записывает в OverrideSizeValue значение GetDefaultCompressionBySizeValue(InFormatConfigOverride)
317 Объявляет — EPixelFormat Format = PF_Unknown;
318 Если (bHDRFormat)
320   Выбор ветви — switch (OverrideSizeValue)
322     Ветка 0
322       Записывает в Format значение PF_ASTC_12x12_HDR
322       Выходит из ближайшего цикла или switch — break;
323     Ветка 1
323       Записывает в Format значение PF_ASTC_10x10_HDR
323       Выходит из ближайшего цикла или switch — break;
324     Ветка 2
324       Записывает в Format значение PF_ASTC_8x8_HDR
324       Выходит из ближайшего цикла или switch — break;
325     Ветка 3
325       Записывает в Format значение PF_ASTC_6x6_HDR
325       Выходит из ближайшего цикла или switch — break;
326     Ветка 4
326       Записывает в Format значение PF_ASTC_4x4_HDR
326       Выходит из ближайшего цикла или switch — break;
327     Ветка default
327       Вызывает UE_LOGF(LogTextureFormatASTC, Fatal, "Max quality higher than expected")
330 Иначе
332   Выбор ветви — switch (OverrideSizeValue)
334     Ветка 0
334       Записывает в Format значение PF_ASTC_12x12
334       Выходит из ближайшего цикла или switch — break;
335     Ветка 1
335       Записывает в Format значение PF_ASTC_10x10
335       Выходит из ближайшего цикла или switch — break;
336     Ветка 2
336       Записывает в Format значение PF_ASTC_8x8
336       Выходит из ближайшего цикла или switch — break;
337     Ветка 3
337       Записывает в Format значение PF_ASTC_6x6
337       Выходит из ближайшего цикла или switch — break;
338     Ветка 4
338       Записывает в Format значение PF_ASTC_4x4
338       Выходит из ближайшего цикла или switch — break;
339     Ветка default
339       Вызывает UE_LOGF(LogTextureFormatASTC, Fatal, "Max quality higher than expected")
342 Возвращает Format
```

<a id="sym-968828"></a>

## IsASTCPixelFormatHDR

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 345 · function

```
bool IsASTCPixelFormatHDR(EPixelFormat PF)
```

AST · строки 345–359

```
347 Выбор ветви — switch (PF)
349   Ветка PF_ASTC_4x4_HDR
350   Ветка PF_ASTC_6x6_HDR
351   Ветка PF_ASTC_8x8_HDR
352   Ветка PF_ASTC_10x10_HDR
353   Ветка PF_ASTC_12x12_HDR
355     Возвращает true
358 Возвращает false
```

<a id="sym-968829"></a>

## ASTCEnc_Compress

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 373 · function

```
bool ASTCEnc_Compress(const FAstcEncThunk * Thunk,const FImage & InImage,const FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,FCompressedImage2D & OutCompressedImage)
```

AST · строки 373–633

```
383 Объявляет — bool bHDRImage = IsHDRFormat(BuildSettings.TextureFormatName);
385 Объявляет — bool bSRGB = BuildSettings.GetDestGammaSpace() == EGammaSpace::sRGB;
386 Вызывает check( !bHDRImage || !bSRGB )
390 Объявляет — FImage Image;
391 Вызывает InImage.CopyTo(Image, bHDRImage ? ERawImageFormat::RGBA16F : ERawImageFormat::BGRA8, BuildSettings.GetDestGammaSpace())
393 Если (bHDRImage)
398   Вызывает FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H(Image)
401 Объявляет — bool bIsNormalMap = IsNormalMapFormat(BuildSettings.TextureFormatName);
404 Объявляет — EPixelFormat CompressedPixelFormat = GetQualityFormat(BuildSettings);
406 Объявляет — FAstcEncThunk_CreateParams CreateParams;
408 Записывает в CreateParams.Flags значение EAstcEncThunk_Flags::NONE
409 Если (bIsNormalMap)
411   Обновляет CreateParams.Flags операцией |= с EAstcEncThunk_Flags::NORMAL_MAP
414 Если (!bHDRImage && IsRDOEncode(BuildSettings))
417   Обновляет CreateParams.Flags операцией |= с EAstcEncThunk_Flags::LZ_RDO
420 Записывает в CreateParams.Profile значение (bHDRImage ? EAstcEncThunk_Profile::HDR_RGB_LDR_A : (bSRGB ? EAstcEncThunk_Profile::LDR_SRGB : EAstcEncThunk_Profile::LDR))
422 Записывает в CreateParams.Quality значение EAstcEncThunk_Quality::FAST
423 Выбор ветви — switch (GetDefaultCompressionBySpeedValue(BuildSettings.FormatConfigOverride))
425   Ветка 0
425     Записывает в CreateParams.Quality значение EAstcEncThunk_Quality::FASTEST
425     Выходит из ближайшего цикла или switch — break;
426   Ветка 1
426     Записывает в CreateParams.Quality значение EAstcEncThunk_Quality::FAST
426     Выходит из ближайшего цикла или switch — break;
427   Ветка 2
427     Записывает в CreateParams.Quality значение EAstcEncThunk_Quality::MEDIUM
427     Выходит из ближайшего цикла или switch — break;
428   Ветка 3
428     Записывает в CreateParams.Quality значение EAstcEncThunk_Quality::THOROUGH
428     Выходит из ближайшего цикла или switch — break;
429   Ветка default
429     Вызывает UE_LOGF(LogTextureFormatASTC, Fatal, "ASTC speed quality higher than expected")
432 Записывает в CreateParams.BlockSize значение GPixelFormats[CompressedPixelFormat].BlockSizeX
434 Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_R
435 Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_G
436 Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_B
437 Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_A
439 Если (bHDRImage)
442   Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
444 Иначе
444   Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGB || BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGBA || BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGBAuto || BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGBA_HQ)
449     Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGB || !bImageHasAlphaChannel)
456       Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
460     Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_B
461     Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_R
463   Иначе
463     Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalAG)
466       Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_1
467       Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_G
468       Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_0
469       Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_B
471       Записывает в CreateParams.bDbLimitGreaterThan60 значение true
473       Записывает в CreateParams.ErrorWeightR значение 0.0f
474       Записывает в CreateParams.ErrorWeightG значение 1.0f
475       Записывает в CreateParams.ErrorWeightB значение 0.0f
476       Записывает в CreateParams.ErrorWeightA значение 1.0f
478     Иначе
478       Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalRG)
480         Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_B
481         Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_G
482         Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_0
483         Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
485         Записывает в CreateParams.bDbLimitGreaterThan60 значение true
487         Записывает в CreateParams.ErrorWeightR значение 1.0f
488         Записывает в CreateParams.ErrorWeightG значение 1.0f
489         Записывает в CreateParams.ErrorWeightB значение 0.0f
490         Записывает в CreateParams.ErrorWeightA значение 0.0f
492       Иначе
492         Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalLA || BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalRG_Precise)
495           Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_B
496           Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_B
497           Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_B
498           Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_G
500           Записывает в CreateParams.bDbLimitGreaterThan60 значение true
502           Записывает в CreateParams.ErrorWeightR значение 1.0f
503           Записывает в CreateParams.ErrorWeightG значение 0.0f
504           Записывает в CreateParams.ErrorWeightB значение 0.0f
505           Записывает в CreateParams.ErrorWeightA значение 1.0f
507         Иначе
509           Вызывает check(false)
512 Если (CreateParams.Flags & EAstcEncThunk_Flags::LZ_RDO)
514   Записывает в CreateParams.LZRdoLambda значение BuildSettings.OodleRDO
519 Объявляет — const int AlignedSizeX = AlignArbitrary(Image.SizeX, CreateParams.BlockSize);
520 Объявляет — const int AlignedSizeY = AlignArbitrary(Image.SizeY, CreateParams.BlockSize);
521 Объявляет — const int WidthInBlocks = AlignedSizeX / CreateParams.BlockSize;
522 Объявляет — const int HeightInBlocks = AlignedSizeY / CreateParams.BlockSize;
523 Объявляет — const int64 SizePerSlice = (int64)WidthInBlocks * HeightInBlocks * 16;
524 Вызывает OutCompressedImage.RawData.AddUninitialized(SizePerSlice * Image.NumSlices)
526 Записывает в CreateParams.OutputImageBuffer значение OutCompressedImage.RawData.GetData()
527 Записывает в CreateParams.OutputImageBufferSize значение OutCompressedImage.RawData.Num()
531 Объявляет — TArray<uint8*, TInlineAllocator<6>> ImageSrcData;
534 Вызывает ImageSrcData.Reserve(Image.NumSlices)
536 Цикл — for (int32 SliceIdx = 0; SliceIdx < Image.NumSlices; SliceIdx++)
538   Объявляет — FImageView Slice = Image.GetSlice(SliceIdx);
539   Объявляет — uint8* SliceData;
540   Если (bHDRImage)
542     Записывает в SliceData значение (uint8*)Slice.AsRGBA16F().GetData()
544   Иначе
546     Записывает в SliceData значение (uint8*)Slice.AsBGRA8().GetData()
548   Вызывает ImageSrcData.Add(SliceData)
551 Записывает в CreateParams.SizeX значение Image.SizeX
552 Записывает в CreateParams.SizeY значение Image.SizeY
553 Записывает в CreateParams.NumSlices значение Image.NumSlices
554 Записывает в CreateParams.ImageSlices значение (void**)ImageSrcData.GetData()
555 Записывает в CreateParams.ImageDataType значение (bHDRImage ? EAstcEncThunk_Type::F16 : EAstcEncThunk_Type::U8)
563 Объявляет — uint32 ChunksX = FMath::DivideAndRoundUp(CreateParams.SizeX, 256U);
564 Объявляет — uint32 ChunksY = FMath::DivideAndRoundUp(CreateParams.SizeY, 256U);
565 Объявляет — uint32 ChunksZ = CreateParams.NumSlices;
567 Записывает в CreateParams.TaskCount значение ChunksX * ChunksY * ChunksZ
569 Объявляет — uint32 WorkerThreadCount = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
570 Записывает в CreateParams.TaskCount значение FMath::Min(CreateParams.TaskCount, WorkerThreadCount)
573 Объявляет — AstcEncThunk_Context Context;
574 Объявляет — char const* ThunkError = Thunk->Create(CreateParams, &Context);
575 Если (ThunkError)
577   Вызывает UE_LOGF(LogTextureFormatASTC, Error, "Failed to create astcenc thunk: %ls", ANSI_TO_TCHAR(ThunkError))
578   Вызывает Thunk->Destroy(Context)
579   Возвращает false
582 Объявляет — TArray<char const*, TInlineAllocator<8>> Results;
583 Вызывает Results.SetNumZeroed(CreateParams.TaskCount)
585 Объявляет — TArray<UE::Tasks::FTask, TInlineAllocator<8>> EncodeTasks;
586 Вызывает EncodeTasks.Reserve(CreateParams.TaskCount)
589 Цикл — for (uint32 TaskIndex = 1; TaskIndex < CreateParams.TaskCount; TaskIndex++)
591   Объявляет — UE::Tasks::FTask Task = UE::Tasks::Launch(TEXT("ASTCWorker"), [TaskIndex, &Context, Thunk, &Results]() { TRACE_CPUPROFILER_EVENT_SCOPE(ASTCCompressWorker); Results[TaskIndex] = Thunk->DoWork(Context, TaskIndex); });
597   Вызывает EncodeTasks.Add(Task)
602 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ASTCCompressInline)
603 Записывает в Results[0] значение Thunk->DoWork(Context, 0)
606 Вызывает UE::Tasks::Wait(EncodeTasks)
608 Вызывает Thunk->Destroy(Context)
610 Объявляет — bool bSucceeded = true;
611 Цикл — for (uint32 TaskIndex = 0; TaskIndex < CreateParams.TaskCount; TaskIndex++)
613   Если (Results[TaskIndex])
615     Вызывает UE_LOGF(LogTextureFormatASTC, Error, "Astcenc Thunk DoWork has failed: %ls", ANSI_TO_TCHAR(Results[TaskIndex]))
616     Записывает в bSucceeded значение false
617     Выходит из ближайшего цикла или switch — break;
621 Если (bSucceeded)
623   Записывает в OutCompressedImage.SizeX значение Image.SizeX
624   Записывает в OutCompressedImage.SizeY значение Image.SizeY
625   Записывает в OutCompressedImage.NumSlicesWithDepth значение Image.NumSlices
626   Записывает в OutCompressedImage.PixelFormat значение CompressedPixelFormat
627   Возвращает true
629 Иначе
631   Возвращает false
```

<a id="sym-968830"></a>

## ASTCEnc_Compress::__anond548678e0402

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 592 · function

```
ASTCEnc_Compress::__anond548678e0402()
```

Лямбда AST · строки 592–595

```
591 Захват лямбды — [TaskIndex, &Context, Thunk, &Results]
593 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ASTCCompressWorker)
594 Записывает в Results[TaskIndex] значение Thunk->DoWork(Context, TaskIndex)
```

<a id="sym-968831"></a>

## FTextureFormatASTC::FTextureFormatASTC

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 642 · function

```
FTextureFormatASTC::FTextureFormatASTC()
```

AST · строки 642–653

```
648 Объявляет — const FAstcEncThunk* DecodeThunk = LoadAstcVersion(SupportedAstcEncVersions[SupportedAstcEncVersionCount-1]);
649 Если (!DecodeThunk)
651   Вызывает UE_LOGF(LogTextureFormatASTC, Fatal, "Couldn't find latest ASTC enc version lib: %ls", AstcEncVersionStrings[SupportedAstcEncVersionCount-1])
```

<a id="sym-968832"></a>

## FTextureFormatASTC::~FTextureFormatASTC

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 655 · function

```
FTextureFormatASTC::~FTextureFormatASTC()
```

AST · строки 655–666

```
657 Цикл — for (size_t i = 0; i < SupportedAstcEncVersionCount; i++)
659   Если (AstcVersions[i].LibHandle)
661     Вызывает FPlatformProcess::FreeDllHandle(AstcVersions[i].LibHandle)
662     Записывает в AstcVersions[i].LibHandle значение 0
```

<a id="sym-968833"></a>

## FTextureFormatASTC::GetDecodeBuildFunctionVersionGuid

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 668 · function

```
FGuid FTextureFormatASTC::GetDecodeBuildFunctionVersionGuid()
```

AST · строки 668–672

```
670 Объявляет — static FGuid Version(TEXT("0520C2CC-FD1D-48FE-BDCB-4E6E07E01E5B"));
671 Возвращает Version
```

<a id="sym-968834"></a>

## FTextureFormatASTC::GetDecodeBuildFunctionNameStatic

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 673 · function

```
FUtf8StringView FTextureFormatASTC::GetDecodeBuildFunctionNameStatic()
```

Возвращает результат UTF8TEXTVIEW с аргументами "FDecodeTextureFormatASTC". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает UTF8TEXTVIEW("FDecodeTextureFormatASTC")
```

<a id="sym-968835"></a>

## FTextureFormatASTC::GetDecodeBuildFunctionName

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 677 · function

```
const FUtf8StringView FTextureFormatASTC::GetDecodeBuildFunctionName() const
```

Возвращает результат GetDecodeBuildFunctionNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает GetDecodeBuildFunctionNameStatic()
```

<a id="sym-968836"></a>

## FTextureFormatASTC::SupportsEncodeSpeed

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 682 · function

```
bool FTextureFormatASTC::SupportsEncodeSpeed(FName,const ITargetPlatformSettings * TargetPlatform) const
```

AST · строки 682–722

```
686 Объявляет — static bool bIsInitialized = [this]() mutable { // save off which platforms we use RDO for. const TArray<ITargetPlatformSettings*>& TargetPlatforms = GetTargetPlatformManagerRef().GetTargetPlatformSettings(); for (const ITargetPlatformSettings* TargetPlatform : TargetPlatforms) { // Platforms get added multiple times due to different shader possibilities or whatnot. if (!RDOEnabledByPlatform.Contains(TargetPlatform->IniPlatformName())) { bool bRDOEnabled = false; const FString& SectionName = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(TargetPlatform->IniPlatformName()).TargetSettingsIniSectionName; TargetPlatform->GetConfigSystem()->GetBool(*SectionName, TEXT("bASTCUseRDO"), bRDOEnabled, GEngineIni); RDOEnabledByPlatform.Add(TargetPlatform->IniPlatformName(), bRDOEnabled); if (bRDOEnabled) { UE_LOGF(LogTextureFormatASTC, Display, "ArmASTC RDO: %ls from section %ls on platform %ls", bRDOEnabled ? TEXT("enabled") : TEXT("disabled"), *SectionName, *WriteToString<40>(TargetPlatform->IniPlatformName())); } } } return true; }();
716 Объявляет — const bool* RDOEnabledPtr = RDOEnabledByPlatform.Find(TargetPlatform->IniPlatformName());
717 Если (RDOEnabledPtr && *RDOEnabledPtr)
719   Возвращает true
721 Возвращает false
```

<a id="sym-968837"></a>

## FTextureFormatASTC::SupportsEncodeSpeed::__anond548678e0502

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 687 · function

```
FTextureFormatASTC::SupportsEncodeSpeed::__anond548678e0502()
```

Лямбда AST · строки 687–712

```
686 Захват лямбды — [this]
689 Объявляет — const TArray<ITargetPlatformSettings*>& TargetPlatforms = GetTargetPlatformManagerRef().GetTargetPlatformSettings();
690 Перебор — for (const ITargetPlatformSettings* TargetPlatform : TargetPlatforms)
693   Если (!RDOEnabledByPlatform.Contains(TargetPlatform->IniPlatformName()))
695     Объявляет — bool bRDOEnabled = false;
696     Объявляет — const FString& SectionName = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(TargetPlatform->IniPlatformName()).TargetSettingsIniSectionName;
698     Вызывает TargetPlatform->GetConfigSystem()->GetBool(*SectionName, TEXT("bASTCUseRDO"), bRDOEnabled, GEngineIni)
700     Вызывает RDOEnabledByPlatform.Add(TargetPlatform->IniPlatformName(), bRDOEnabled)
702     Если (bRDOEnabled)
704       Вызывает UE_LOGF(LogTextureFormatASTC, Display, "ArmASTC RDO: %ls from section %ls on platform %ls", bRDOEnabled ? TEXT("enabled") : TEXT("disabled"), *SectionName, *WriteToString<40>(TargetPlatform->IniPlatformName()))
711 Возвращает true
```

<a id="sym-968838"></a>

## FTextureFormatASTC::AllowParallelBuild

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 724 · function

```
bool FTextureFormatASTC::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 724–727

```
726 Возвращает true
```

<a id="sym-968839"></a>

## FTextureFormatASTC::GetEncoderName

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 728 · function

```
FName FTextureFormatASTC::GetEncoderName(FName Format) const
```

AST · строки 728–732

```
730 Объявляет — static const FName ASTCName("ArmASTC");
731 Возвращает ASTCName
```

<a id="sym-968840"></a>

## FTextureFormatASTC::ExportGlobalFormatConfig

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 734 · function

```
FCbObject FTextureFormatASTC::ExportGlobalFormatConfig(const FTextureBuildSettings & BuildSettings) const
```

AST · строки 734–743

```
736 Объявляет — FCbWriter Writer;
737 Вызывает Writer.BeginObject("TextureFormatASTCSettings")
738 Вызывает Writer.AddInteger("DefaultASTCQualityBySize", GetDefaultCompressionBySizeValue(FCbObjectView()))
739 Вызывает Writer.AddInteger("DefaultASTCQualityBySizeHQ", GetDefaultCompressionBySizeValueHQ(FCbObjectView()))
740 Вызывает Writer.AddInteger("DefaultASTCQualityBySpeed", GetDefaultCompressionBySpeedValue(FCbObjectView()))
741 Вызывает Writer.EndObject()
742 Возвращает Writer.Save().AsObject()
```

<a id="sym-968841"></a>

## FTextureFormatASTC::GetVersion

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 746 · function

```
uint16 FTextureFormatASTC::GetVersion(FName Format,const FTextureBuildSettings * BuildSettings=nullptr) const
```

AST · строки 746–752

```
751 Возвращает BASE_ASTC_FORMAT_VERSION
```

<a id="sym-968842"></a>

## FTextureFormatASTC::GetDerivedDataKeyString

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 754 · function

```
FString FTextureFormatASTC::GetDerivedDataKeyString(const FTextureBuildSettings & InBuildSettings,int32 InMipCount,const FIntVector3 & InMip0Dimensions) const
```

AST · строки 754–780

```
757 Объявляет — EPixelFormat PixelFormat = GetQualityFormat(InBuildSettings);
758 Объявляет — int Speed = GetDefaultCompressionBySpeedValue(InBuildSettings.FormatConfigOverride);
760 Объявляет — TStringBuilder<64> ASTCSuffix;
761 Операция — ASTCSuffix << TEXT("ASTC_")
762 Операция — ASTCSuffix << (int)PixelFormat
763 Операция — ASTCSuffix << TEXT("_")
764 Операция — ASTCSuffix << Speed
767 Если (IsRDOEncode(InBuildSettings))
769   Операция — ASTCSuffix << TEXT("RDO_") << InBuildSettings.OodleRDO
773 Если (InBuildSettings.AstcEncVersion != NAME_None && InBuildSettings.AstcEncVersion != SupportedAstcEncVersions[0])
776   Операция — ASTCSuffix << TEXT("V_") << InBuildSettings.AstcEncVersion
779 Возвращает FString(ASTCSuffix)
```

<a id="sym-968843"></a>

## FTextureFormatASTC::GetSupportedFormats

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 782 · function

```
void FTextureFormatASTC::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 782–785

```
784 Вызывает OutFormats.Append(GSupportedTextureFormatNames, sizeof(GSupportedTextureFormatNames)/sizeof(GSupportedTextureFormatNames[0]) )
```

<a id="sym-968844"></a>

## FTextureFormatASTC::GetEncodedPixelFormat

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 787 · function

```
EPixelFormat FTextureFormatASTC::GetEncodedPixelFormat(const FTextureBuildSettings & InBuildSettings,bool bInImageHasAlphaChannel) const
```

Возвращает результат GetQualityFormat с аргументами InBuildSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает GetQualityFormat(InBuildSettings)
```

<a id="sym-968845"></a>

## FTextureFormatASTC::CanDecodeFormat

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 793 · function

```
bool FTextureFormatASTC::CanDecodeFormat(EPixelFormat InPixelFormat) const
```

Возвращает результат IsASTCBlockCompressedTextureFormat с аргументами InPixelFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает IsASTCBlockCompressedTextureFormat(InPixelFormat)
```

<a id="sym-968846"></a>

## FTextureFormatASTC::DecodeImage

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 798 · function

```
bool FTextureFormatASTC::DecodeImage(int32 InSizeX,int32 InSizeY,int32 InNumSlices,EPixelFormat InPixelFormat,bool bInSRGB,const FName & InTextureFormatName,FSharedBuffer InEncodedData,FImage & OutImage,FStringView InTextureName) const
```

AST · строки 798–915

```
801 Объявляет — const FAstcEncThunk* DecodeThunk = LoadAstcVersion(SupportedAstcEncVersions[SupportedAstcEncVersionCount-1]);
803 Объявляет — FAstcEncThunk_CreateParams CreateParams;
805 Объявляет — bool bHDRImage = IsASTCPixelFormatHDR(InPixelFormat);
807 Записывает в CreateParams.Profile значение (bHDRImage ? EAstcEncThunk_Profile::HDR_RGB_LDR_A : (bInSRGB ? EAstcEncThunk_Profile::LDR_SRGB : EAstcEncThunk_Profile::LDR))
808 Записывает в CreateParams.BlockSize значение GPixelFormats[InPixelFormat].BlockSizeX
809 Записывает в CreateParams.Quality значение EAstcEncThunk_Quality::THOROUGH
810 Записывает в CreateParams.Flags значение EAstcEncThunk_Flags::DECOMPRESS_ONLY
811 Записывает в CreateParams.TaskCount значение 1
814 Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_R
815 Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_G
816 Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_B
817 Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_A
819 Если (IsASTCPixelFormatHDR(InPixelFormat))
822   Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
824 Иначе
828   Если (InTextureFormatName == GTextureFormatNameASTC_NormalAG)
830     Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_A
831     Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_G
832     Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_0
833     Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
835   Иначе
835     Если (InTextureFormatName == GTextureFormatNameASTC_NormalRG)
837       Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_R
838       Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_G
839       Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_0
840       Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
842     Иначе
842       Если (InTextureFormatName == GTextureFormatNameASTC_NormalLA || InTextureFormatName == GTextureFormatNameASTC_NormalRG_Precise)
844         Записывает в CreateParams.SwizzleR значение EAstcEncThunk_SwizzleComp::SELECT_R
845         Записывает в CreateParams.SwizzleG значение EAstcEncThunk_SwizzleComp::SELECT_A
846         Записывает в CreateParams.SwizzleB значение EAstcEncThunk_SwizzleComp::SELECT_0
847         Записывает в CreateParams.SwizzleA значение EAstcEncThunk_SwizzleComp::SELECT_1
851   Вызывает Swap(CreateParams.SwizzleR, CreateParams.SwizzleB)
857 Объявляет — TArray<uint8*, TInlineAllocator<6>> ImageSrcData;
859 Записывает в OutImage.Format значение bHDRImage ? ERawImageFormat::RGBA16F : ERawImageFormat::BGRA8
860 Записывает в OutImage.GammaSpace значение bInSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear
861 Записывает в OutImage.SizeX значение InSizeX
862 Записывает в OutImage.SizeY значение InSizeY
863 Записывает в OutImage.NumSlices значение InNumSlices
865 Объявляет — const FPixelFormatInfo& OutputPF = GPixelFormats[bHDRImage ? PF_FloatRGBA : PF_B8G8R8A8];
867 Объявляет — uint64 SliceSizeBytes = OutputPF.Get2DImageSizeInBytes(InSizeX, InSizeY);
869 Вызывает OutImage.RawData.AddUninitialized(SliceSizeBytes * InNumSlices)
871 Вызывает ImageSrcData.Reserve(OutImage.NumSlices)
872 Цикл — for (int32 SliceIdx = 0; SliceIdx < OutImage.NumSlices; SliceIdx++)
874   Объявляет — FImageView Slice = OutImage.GetSlice(SliceIdx);
875   Объявляет — uint8* SliceData;
876   Если (bHDRImage)
878     Записывает в SliceData значение (uint8*)Slice.AsRGBA16F().GetData()
880   Иначе
882     Записывает в SliceData значение (uint8*)Slice.AsBGRA8().GetData()
884   Вызывает ImageSrcData.Add(SliceData)
888 Записывает в CreateParams.ImageSlices значение (void**)ImageSrcData.GetData()
889 Записывает в CreateParams.SizeX значение OutImage.SizeX
890 Записывает в CreateParams.SizeY значение OutImage.SizeY
891 Записывает в CreateParams.NumSlices значение OutImage.NumSlices
892 Записывает в CreateParams.ImageDataType значение (bHDRImage ? EAstcEncThunk_Type::F16 : EAstcEncThunk_Type::U8)
894 Записывает в CreateParams.OutputImageBuffer значение (uint8_t*)InEncodedData.GetData()
895 Записывает в CreateParams.OutputImageBufferSize значение InEncodedData.GetSize()
898 Объявляет — AstcEncThunk_Context Context;
899 Объявляет — const char* Error = DecodeThunk->Create(CreateParams, &Context);
901 Если (!Error)
903   Записывает в Error значение DecodeThunk->DoWork(Context, 0)
906 Вызывает DecodeThunk->Destroy(Context)
908 Если (Error)
910   Вызывает UE_LOGF(LogTextureFormatASTC, Error, "Failed to decode astc image: %ls - texture %.*ls", ANSI_TO_TCHAR(Error), InTextureName.Len(), InTextureName.GetData())
911   Возвращает false
914 Возвращает true
```

<a id="sym-968847"></a>

## FTextureFormatASTC::CompressImage

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 918 · function

```
bool FTextureFormatASTC::CompressImage(const FImage & InImage,const FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,FCompressedImage2D & OutCompressedImage) const
```

AST с фрагментами · строки 918–944

```
930 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ASTC.CompressImage)
932 Вызывает UE_CALL_ONCE( [&](){ UE_LOGF(LogTextureFormatASTC, Display, "TextureFormatASTC using astcenc") } )
936 Объявляет — const FAstcEncThunk* Thunk = LoadAstcVersion(BuildSettings.AstcEncVersion);
938 Если (!Thunk)
940   Возвращает false
943 Возвращает ASTCEnc_Compress(Thunk, InImage, BuildSettings, InMip0Dimensions, InMip0NumSlicesNoDepth, DebugTexturePathName, bImageHasAlphaChannel, OutCompressedImage)
```

<a id="sym-968848"></a>

## FTextureFormatASTC::CompressImage::__anond548678e0602

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 932 · function

```
FTextureFormatASTC::CompressImage::__anond548678e0602()
```

Лямбда AST с фрагментами · строки 932–934

```
932 Захват лямбды — [&]
933 Вызывает UE_LOGF(LogTextureFormatASTC, Display, "TextureFormatASTC using astcenc")
```

<a id="sym-968849"></a>

## FTextureFormatASTC::LoadAstcVersion

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 948 · function

```
const FAstcEncThunk * FTextureFormatASTC::LoadAstcVersion(FName Version) const
```

AST · строки 948–1013

```
951 Если (Version == NAME_None)
953   Записывает в Version значение SupportedAstcEncVersions[0]
956 Цикл — for (size_t i = 0; i < SupportedAstcEncVersionCount; i++)
958   Если (SupportedAstcEncVersions[i] == Version)
960     Объявляет — FAstcEncThunk* ThunkVersion = (FAstcEncThunk*)&AstcVersions[i];
962     Объявляет — UE::TUniqueLock Lock(ThunkVersion->LoaderLock);
963     Если (ThunkVersion->bHasAttemptedLoad)
965       Возвращает ThunkVersion->Create ? ThunkVersion : nullptr
968     Записывает в ThunkVersion->bHasAttemptedLoad значение true
971     Объявляет — TStringBuilder<128> DllName;
972     Операция — DllName << ASTCENC_DLL_PREFIX << AstcEncVersionStrings[i] << ASTCENC_DLL_SUFFIX
974     Записывает в ThunkVersion->LibHandle значение FPlatformProcess::GetDllHandle(DllName.ToString())
975     Если (!ThunkVersion->LibHandle)
977       Если (i != SupportedAstcEncVersionCount-1)
979         Вызывает UE_LOGF(LogTextureFormatASTC, Warning, "ASTCEnc version %ls requested but not found.", AstcEncVersionStrings[i])
981       Иначе
983         Вызывает UE_LOGF(LogTextureFormatASTC, Fatal, "Latest ASTCEnc version %ls required but not found.", AstcEncVersionStrings[i])
985       Возвращает nullptr
988     Записывает в ThunkVersion->Create значение (AstcThunk_CreateFnType*)FPlatformProcess::GetDllExport(ThunkVersion->LibHandle, TEXT("AstcEncThunk_Create"))
989     Записывает в ThunkVersion->Destroy значение (AstcThunk_DestroyFnType*)FPlatformProcess::GetDllExport(ThunkVersion->LibHandle, TEXT("AstcEncThunk_Destroy"))
990     Записывает в ThunkVersion->DoWork значение (AstcThunk_DoWorkFnType*)FPlatformProcess::GetDllExport(ThunkVersion->LibHandle, TEXT("AstcEncThunk_DoWork"))
992     Объявляет — AstcThunk_SetAllocatorsFnType* SetAllocators = (AstcThunk_SetAllocatorsFnType*)FPlatformProcess::GetDllExport(ThunkVersion->LibHandle, TEXT("AstcEncThunk_SetAllocators"));
996     Если (!ThunkVersion->Create || !ThunkVersion->Destroy || !ThunkVersion->DoWork || !SetAllocators)
1001       Вызывает UE_LOGF(LogTextureFormatASTC, Fatal, "ASTCEnc version %ls library loaded but has missing exports", AstcEncVersionStrings[i])
1002       Возвращает nullptr
1005     Вызывает UE_LOGF(LogTextureFormatASTC, Display, "ASTCEnc version %ls library loaded", AstcEncVersionStrings[i])
1007     Вызывает SetAllocators(FMemory_AstcThunk_Malloc, FMemory_AstcThunk_Free)
1008     Возвращает ThunkVersion
1012 Возвращает nullptr
```

<a id="sym-968850"></a>

## FTextureFormatASTCModule::FTextureFormatASTCModule

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 1040 · function

```
FTextureFormatASTCModule::FTextureFormatASTCModule()
```

AST · строки 1040–1042

```
1041 Пустое тело функции.
```

<a id="sym-968851"></a>

## FTextureFormatASTCModule::~FTextureFormatASTCModule

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 1043 · function

```
FTextureFormatASTCModule::~FTextureFormatASTCModule()
```

AST · строки 1043–1047

```
1045 Операция — delete Singleton
1046 Записывает в Singleton значение NULL
```

<a id="sym-968852"></a>

## FTextureFormatASTCModule::StartupModule

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 1049 · function

```
void FTextureFormatASTCModule::StartupModule()
```

AST · строки 1049–1051

```
1050 Пустое тело функции.
```

<a id="sym-968853"></a>

## FTextureFormatASTCModule::CanCallGetTextureFormats

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 1053 · function

```
bool FTextureFormatASTCModule::CanCallGetTextureFormats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1053–1053

```
1053 Возвращает false
```

<a id="sym-968854"></a>

## FTextureFormatASTCModule::GetTextureFormat

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 1055 · function

```
ITextureFormat * FTextureFormatASTCModule::GetTextureFormat()
```

AST · строки 1055–1062

```
1057 Если (!Singleton)
1059   Записывает в Singleton значение new FTextureFormatASTC()
1061 Возвращает Singleton
```

<a id="sym-968855"></a>

## IMPLEMENT_MODULE

Source/Developer/TextureFormatASTC/Private/TextureFormatASTC.cpp, строка 1068 · prototype

```
IMPLEMENT_MODULE(FTextureFormatASTCModule,TextureFormatASTC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-968856"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 25 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogTextureFormatDXT,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968857"></a>

## FDXTTextureBuildFunction::GetName

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 29 · function

```
const UE::FUtf8SharedString & FDXTTextureBuildFunction::GetName() const
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const UE::FUtf8SharedString Name(UTF8TEXTVIEW("DXTTexture"));
32 Возвращает Name
```

<a id="sym-968858"></a>

## FDXTTextureBuildFunction::GetVersion

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 35 · function

```
void FDXTTextureBuildFunction::GetVersion(UE::DerivedData::FBuildVersionBuilder & Builder,ITextureFormat * & OutTextureFormatVersioning) const
```

AST · строки 35–40

```
37 Объявляет — static FGuid Version(TEXT("c2d5dbc5-131c-4525-a332-843230076d99"));
38 Операция — Builder << Version
39 Записывает в OutTextureFormatVersioning значение FModuleManager::GetModuleChecked<ITextureFormatModule>(TEXT("TextureFormatDXT")).GetTextureFormat()
```

<a id="sym-968859"></a>

## ENUM_SUPPORTED_FORMATS

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 56 · prototype

```
ENUM_SUPPORTED_FORMATS(DECL_FORMAT_NAME)
```

[Одноимённые определения макроса](macros.md#macro-514)

<a id="sym-968860"></a>

## FNVOutputHandler::FNVOutputHandler

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 73 · function

```
FNVOutputHandler::FNVOutputHandler(uint8 * InBuffer,int64 InBufferSize)
```

AST · строки 73–77

```
74 Инициализирует — : Buffer(InBuffer) , BufferEnd(InBuffer + InBufferSize)
76 Пустое тело функции.
```

<a id="sym-968861"></a>

## FNVOutputHandler::~FNVOutputHandler

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 79 · function

```
FNVOutputHandler::~FNVOutputHandler()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-968862"></a>

## FNVOutputHandler::beginImage

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 83 · function

```
void FNVOutputHandler::beginImage(int size,int width,int height,int depth,int face,int miplevel)
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-968863"></a>

## FNVOutputHandler::writeData

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 87 · function

```
bool FNVOutputHandler::writeData(const void * data,int size)
```

AST · строки 87–94

```
89 Вызывает check(data)
90 Вызывает check(Buffer + size <= BufferEnd)
91 Вызывает FMemory::Memcpy(Buffer, data, size)
92 Обновляет Buffer операцией += с size
93 Возвращает true
```

<a id="sym-968864"></a>

## FNVOutputHandler::endImage

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 96 · function

```
void FNVOutputHandler::endImage()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-968865"></a>

## FNVErrorHandler::FNVErrorHandler

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 109 · function

```
FNVErrorHandler::FNVErrorHandler()
```

AST · строки 109–111

```
109 Инициализирует — : bSuccess(true)
111 Пустое тело функции.
```

<a id="sym-968866"></a>

## FNVErrorHandler::error

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 113 · function

```
void FNVErrorHandler::error(nvtt::Error e)
```

AST · строки 113–117

```
115 Вызывает UE_LOGF(LogTextureFormatDXT, Warning, "nvtt::compress() failed with error '%ls'", ANSI_TO_TCHAR(nvtt::errorString(e)))
116 Записывает в bSuccess значение false
```

<a id="sym-968867"></a>

## FNVTTCompressor::FNVTTCompressor

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 136 · function

```
FNVTTCompressor::FNVTTCompressor(const void * SourceData,EPixelFormat PixelFormat,int32 SizeX,int32 SizeY,bool bSRGB,bool bIsNormalMap,uint8 * OutBuffer,int64 BufferSize,bool bPreview=false)
```

AST · строки 136–242

```
146 Инициализирует — : OutputHandler(OutBuffer, BufferSize)
152 Объявляет — const bool bUseCUDAAcceleration = false;
155 Объявляет — const bool bSupportDXT1a = false;
158 Объявляет — const nvtt::Quality QualityLevel = bPreview ? nvtt::Quality_Fastest : nvtt::Quality_Production;
160 Объявляет — nvtt::Format TextureFormat = nvtt::Format_DXT1;
161 Если (PixelFormat == PF_DXT1)
163   Записывает в TextureFormat значение bSupportDXT1a ? nvtt::Format_DXT1a : nvtt::Format_DXT1
165 Иначе
165   Если (PixelFormat == PF_DXT3)
167     Записывает в TextureFormat значение nvtt::Format_DXT3
169   Иначе
169     Если (PixelFormat == PF_DXT5 && bIsNormalMap)
171       Записывает в TextureFormat значение nvtt::Format_DXT5n
173     Иначе
173       Если (PixelFormat == PF_DXT5)
175         Записывает в TextureFormat значение nvtt::Format_DXT5
177       Иначе
177         Если (PixelFormat == PF_B8G8R8A8)
179           Записывает в TextureFormat значение nvtt::Format_RGBA
181         Иначе
181           Если (PixelFormat == PF_BC4)
183             Записывает в TextureFormat значение nvtt::Format_BC4
185           Иначе
185             Если (PixelFormat == PF_BC5)
187               Записывает в TextureFormat значение nvtt::Format_BC5
189             Иначе
191               Вызывает UE_LOGF(LogTextureFormatDXT,Fatal, "Unsupported EPixelFormat for compression: %u", (uint32)PixelFormat )
197 Вызывает InputOptions.setTextureLayout(nvtt::TextureType_2D, SizeX, SizeY)
200 Вызывает InputOptions.setMipmapGeneration(false, -1)
201 Вызывает verify(InputOptions.setMipmapData(SourceData, SizeX, SizeY))
203 Если (bSRGB)
205   Вызывает InputOptions.setGamma(2.2f, 2.2f)
207 Иначе
209   Вызывает InputOptions.setGamma(1.0f, 1.0f)
213 Вызывает InputOptions.setWrapMode(nvtt::WrapMode_Mirror)
214 Вызывает InputOptions.setFormat(nvtt::InputFormat_BGRA_8UB)
218 Вызывает CompressionOptions.setQuality(QualityLevel)
219 Вызывает CompressionOptions.setFormat(TextureFormat)
221 Если ( bIsNormalMap )
224   Вызывает CompressionOptions.setColorWeights( 1.0f, 1.0f, 0.0f )
229 Иначе
231   Вызывает CompressionOptions.setColorWeights(1, 1, 1)
234 Вызывает Compressor.enableCudaAcceleration(bUseCUDAAcceleration)
236 Вызывает check(OutputHandler.BufferEnd - OutputHandler.Buffer <= Compressor.estimateSize(InputOptions, CompressionOptions))
239 Вызывает OutputOptions.setOutputHeader( false )
240 Вызывает OutputOptions.setOutputHandler( &OutputHandler )
241 Вызывает OutputOptions.setErrorHandler( &ErrorHandler )
```

<a id="sym-968868"></a>

## FNVTTCompressor::Compress

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 245 · function

```
bool FNVTTCompressor::Compress()
```

AST · строки 245–249

```
247 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FNVTTCompressor::Compress)
248 Возвращает Compressor.process(InputOptions, CompressionOptions, OutputOptions) && ErrorHandler.bSuccess
```

<a id="sym-968869"></a>

## FAsyncNVTTWorker::FAsyncNVTTWorker

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 261 · function

```
FAsyncNVTTWorker::FAsyncNVTTWorker(FNVTTCompressor * InCompressor)
```

AST · строки 261–265

```
262 Инициализирует — : Compressor(InCompressor)
264 Вызывает check(Compressor)
```

<a id="sym-968870"></a>

## FAsyncNVTTWorker::DoWork

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 268 · function

```
void FAsyncNVTTWorker::DoWork()
```

AST · строки 268–271

```
270 Записывает в bCompressionResults значение Compressor->Compress()
```

<a id="sym-968871"></a>

## FAsyncNVTTWorker::GetCompressionResults

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 274 · function

```
bool FAsyncNVTTWorker::GetCompressionResults() const
```

AST · строки 274–274

```
274 Возвращает bCompressionResults
```

<a id="sym-968872"></a>

## CompressImageUsingNVTT

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 303 · function

```
bool CompressImageUsingNVTT(const void * SourceData,EPixelFormat PixelFormat,int32 SizeX,int32 SizeY,bool bSRGB,bool bIsNormalMap,bool bIsPreview,TArray64<uint8> & OutCompressedData)
```

AST · строки 303–418

```
314 Вызывает check(PixelFormat == PF_DXT1 || PixelFormat == PF_DXT3 || PixelFormat == PF_DXT5 || PixelFormat == PF_BC4 || PixelFormat == PF_BC5)
317 Объявляет — const int32 BlockSizeX = 4;
318 Объявляет — const int32 BlockSizeY = 4;
319 Объявляет — const int32 BlockBytes = (PixelFormat == PF_DXT1 || PixelFormat == PF_BC4) ? 8 : 16;
320 Объявляет — const int32 ImageBlocksX = FMath::Max( FMath::DivideAndRoundUp( SizeX , BlockSizeX), 1);
321 Объявляет — const int32 ImageBlocksY = FMath::Max( FMath::DivideAndRoundUp( SizeY , BlockSizeY), 1);
322 Объявляет — const int32 BlocksPerBatch = FMath::Max<int32>(ImageBlocksX, FMath::RoundUpToPowerOfTwo(CompressionSettings::BlocksPerBatch));
323 Объявляет — const int32 RowsPerBatch = BlocksPerBatch / ImageBlocksX;
324 Объявляет — const int32 NumBatches = ImageBlocksY / RowsPerBatch;
328 Объявляет — int64 OutDataSize = (int64)ImageBlocksX * ImageBlocksY * BlockBytes;
329 Если (OutDataSize > MAX_uint32)
331   Возвращает false
335 Вызывает OutCompressedData.Empty(OutDataSize)
336 Вызывает OutCompressedData.AddUninitialized(OutDataSize)
338 Если (ImageBlocksX * ImageBlocksY <= BlocksPerBatch || BlocksPerBatch % ImageBlocksX != 0 || RowsPerBatch * NumBatches != ImageBlocksY)
342   Объявляет — FNVTTCompressor* Compressor = NULL;
344   Записывает в Compressor значение new FNVTTCompressor( SourceData, PixelFormat, SizeX, SizeY, bSRGB, bIsNormalMap, OutCompressedData.GetData(), OutCompressedData.Num(), bIsPreview )
356   Объявляет — bool bSuccess = Compressor->Compress();
358   Операция — delete Compressor
359   Записывает в Compressor значение NULL
361   Возвращает bSuccess
364 Объявляет — int64 UncompressedStride = (int64)RowsPerBatch * BlockSizeY * SizeX * sizeof(FColor);
365 Объявляет — int32 CompressedStride = RowsPerBatch * ImageBlocksX * BlockBytes;
368 Объявляет — TIndirectArray<FNVTTCompressor> Compressors;
369 Вызывает Compressors.Empty(NumBatches)
371 Объявляет — const uint8* Src = (const uint8*)SourceData;
372 Объявляет — uint8* Dest = OutCompressedData.GetData();
373 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
375   Вызывает Compressors.Add(new FNVTTCompressor( Src, PixelFormat, SizeX, RowsPerBatch * BlockSizeY, bSRGB, bIsNormalMap, Dest, CompressedStride ))
385   Обновляет Src операцией += с UncompressedStride
386   Обновляет Dest операцией += с CompressedStride
391 Объявляет — bool bSuccess = true;
393 Объявляет — TArray<FAsyncNVTTWorker> AsyncTasks;
394 Вызывает AsyncTasks.Reserve(NumBatches)
396 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
398   Вызывает AsyncTasks.Emplace(&Compressors[BatchIndex])
401 Вызывает ParallelForTemplate(AsyncTasks.Num(), [&AsyncTasks](int32 TaskIndex) { AsyncTasks[TaskIndex].DoWork(); }, EParallelForFlags::Unbalanced)
406 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
408   Записывает в bSuccess значение bSuccess && AsyncTasks[BatchIndex].GetCompressionResults()
414 Вызывает Compressors.Empty()
417 Возвращает bSuccess
```

<a id="sym-968873"></a>

## CompressImageUsingNVTT::__anon9dfb2fb80102

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 402 · function

```
CompressImageUsingNVTT::__anon9dfb2fb80102(int32 TaskIndex)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [&AsyncTasks]
403 Вызывает AsyncTasks[TaskIndex].DoWork()
```

<a id="sym-968874"></a>

## FTextureFormatDXT::AllowParallelBuild

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 426 · function

```
bool FTextureFormatDXT::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 426–429

```
428 Возвращает true
```

<a id="sym-968875"></a>

## FTextureFormatDXT::GetEncoderName

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 431 · function

```
FName FTextureFormatDXT::GetEncoderName(FName Format) const
```

AST · строки 431–435

```
433 Объявляет — static const FName DXTName("EngineDXT");
434 Возвращает DXTName
```

<a id="sym-968876"></a>

## FTextureFormatDXT::GetVersion

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 437 · function

```
uint16 FTextureFormatDXT::GetVersion(FName Format,const struct FTextureBuildSettings * BuildSettings=nullptr) const
```

AST · строки 437–443

```
442 Возвращает 0
```

<a id="sym-968877"></a>

## FTextureFormatDXT::GetSupportedFormats

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 445 · function

```
void FTextureFormatDXT::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 445–451

```
447 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(GSupportedTextureFormatNames); ++i)
449   Вызывает OutFormats.Add(GSupportedTextureFormatNames[i])
```

<a id="sym-968878"></a>

## FTextureFormatDXT::GetEncodedPixelFormat

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 453 · function

```
EPixelFormat FTextureFormatDXT::GetEncodedPixelFormat(const FTextureBuildSettings & BuildSettings,bool bImageHasAlphaChannel) const
```

AST · строки 453–486

```
455 Если (BuildSettings.TextureFormatName == GTextureFormatNameDXT1)
457   Возвращает PF_DXT1
459 Иначе
459   Если (BuildSettings.TextureFormatName == GTextureFormatNameDXT3)
461     Возвращает PF_DXT3
463   Иначе
463     Если (BuildSettings.TextureFormatName == GTextureFormatNameDXT5)
465       Возвращает PF_DXT5
467     Иначе
467       Если (BuildSettings.TextureFormatName == GTextureFormatNameAutoDXT)
469         Возвращает bImageHasAlphaChannel ? PF_DXT5 : PF_DXT1
471       Иначе
471         Если (BuildSettings.TextureFormatName == GTextureFormatNameDXT5n)
473           Возвращает PF_DXT5
475         Иначе
475           Если (BuildSettings.TextureFormatName == GTextureFormatNameBC5)
477             Возвращает PF_BC5
479           Иначе
479             Если (BuildSettings.TextureFormatName == GTextureFormatNameBC4)
481               Возвращает PF_BC4
484 Вызывает UE_LOGF(LogTextureFormatDXT, Fatal, "Unhandled texture format '%ls' given to FTextureFormatDXT::GetEncodedPixelFormat()", *BuildSettings.TextureFormatName.ToString())
485 Возвращает PF_Unknown
```

<a id="sym-968879"></a>

## FTextureFormatDXT::CompressImage

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 488 · function

```
bool FTextureFormatDXT::CompressImage(const FImage & InImage,const struct FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,FCompressedImage2D & OutCompressedImage) const
```

AST · строки 488–559

```
500 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextureFormatDXT::CompressImage)
503 Вызывает const_cast<FTextureFormatDXT *>(this)->LoadDLL()
505 Объявляет — FImage Image;
506 Вызывает InImage.CopyTo(Image, ERawImageFormat::BGRA8, BuildSettings.GetDestGammaSpace())
508 Объявляет — EPixelFormat CompressedPixelFormat = GetEncodedPixelFormat(BuildSettings, bImageHasAlphaChannel);
509 Объявляет — bool bIsNormalMap = BuildSettings.TextureFormatName == GTextureFormatNameDXT5n || BuildSettings.TextureFormatName == GTextureFormatNameBC5;
511 Объявляет — bool bCompressionSucceeded = true;
512 Объявляет — int64 SliceSize = (int64)Image.SizeX * Image.SizeY;
514 Если (Image.NumSlices == 1 && OutCompressedImage.RawData.Num() == 0)
517   Записывает в bCompressionSucceeded значение CompressImageUsingNVTT( (&Image.AsBGRA8()[0]), CompressedPixelFormat, Image.SizeX, Image.SizeY, Image.IsGammaCorrected(), bIsNormalMap, false, // Daniel Lamb: Testing with this set to true didn't give large performance gain to lightmaps. Encoding of 140 lightmaps was 19.2seconds with preview 20.1 without preview. 11/30/2015 OutCompressedImage.RawData )
528 Иначе
530   Цикл — for (int32 SliceIndex = 0; SliceIndex < Image.NumSlices && bCompressionSucceeded; ++SliceIndex)
532     Объявляет — TArray64<uint8> CompressedSliceData;
533     Записывает в bCompressionSucceeded значение CompressImageUsingNVTT( (&Image.AsBGRA8()[0]) + SliceIndex * SliceSize, CompressedPixelFormat, Image.SizeX, Image.SizeY, Image.IsGammaCorrected(), bIsNormalMap, false, // Daniel Lamb: Testing with this set to true didn't give large performance gain to lightmaps. Encoding of 140 lightmaps was 19.2seconds with preview 20.1 without preview. 11/30/2015 CompressedSliceData )
543     Вызывает OutCompressedImage.RawData.Append(MoveTemp(CompressedSliceData))
547 Если (bCompressionSucceeded)
550   Записывает в OutCompressedImage.SizeX значение Image.SizeX
551   Записывает в OutCompressedImage.SizeY значение Image.SizeY
555   Записывает в OutCompressedImage.NumSlicesWithDepth значение Image.NumSlices
556   Записывает в OutCompressedImage.PixelFormat значение CompressedPixelFormat
558 Возвращает bCompressionSucceeded
```

<a id="sym-968880"></a>

## FTextureFormatDXT::FTextureFormatDXT

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 561 · function

```
FTextureFormatDXT::FTextureFormatDXT()
```

AST · строки 561–564

```
562 Пустое тело функции.
```

<a id="sym-968881"></a>

## FTextureFormatDXT::LoadDLL

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 566 · function

```
void FTextureFormatDXT::LoadDLL()
```

AST · строки 566–599

```
568 Ветка препроцессора — #if PLATFORM_WINDOWS
573   Если ( nvTextureToolsHandle != nullptr )
575     Завершает вызов без значения
579   Объявляет — FScopeLock HandleLock(&nvTextureToolsHandleLock);
582   Если ( nvTextureToolsHandle != nullptr )
584     Завершает вызов без значения
586   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
587     Записывает в nvTextureToolsHandle значение FPlatformProcess::GetDllHandle(*(FPaths::EngineDir() / TEXT("Binaries/ThirdParty/nvTextureTools/Win64/arm64/nvtt_64.dll")))
588     Ветка препроцессора — #else
589       Если (FWindowsPlatformMisc::HasAVX2InstructionSupport())
591         Записывает в nvTextureToolsHandle значение FPlatformProcess::GetDllHandle(*(FPaths::EngineDir() / TEXT("Binaries/ThirdParty/nvTextureTools/Win64/AVX2/nvtt_64.dll")))
593       Иначе
595         Записывает в nvTextureToolsHandle значение FPlatformProcess::GetDllHandle(*(FPaths::EngineDir() / TEXT("Binaries/ThirdParty/nvTextureTools/Win64/nvtt_64.dll")))
```

<a id="sym-968882"></a>

## FTextureFormatDXT::~FTextureFormatDXT

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 601 · function

```
FTextureFormatDXT::~FTextureFormatDXT()
```

AST · строки 601–610

```
603 Ветка препроцессора — #if PLATFORM_WINDOWS
604   Если ( nvTextureToolsHandle != nullptr )
606     Вызывает FPlatformProcess::FreeDllHandle(nvTextureToolsHandle)
607     Записывает в nvTextureToolsHandle значение nullptr
```

<a id="sym-968883"></a>

## FTextureFormatDXTModule::~FTextureFormatDXTModule

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 627 · function

```
FTextureFormatDXTModule::~FTextureFormatDXTModule()
```

AST · строки 627–631

```
629 Операция — delete Singleton
630 Записывает в Singleton значение NULL
```

<a id="sym-968884"></a>

## FTextureFormatDXTModule::CanCallGetTextureFormats

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 633 · function

```
bool FTextureFormatDXTModule::CanCallGetTextureFormats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 633–633

```
633 Возвращает false
```

<a id="sym-968885"></a>

## FTextureFormatDXTModule::GetTextureFormat

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 635 · function

```
ITextureFormat * FTextureFormatDXTModule::GetTextureFormat()
```

AST · строки 635–642

```
637 Если (!Singleton)
639   Записывает в Singleton значение new FTextureFormatDXT()
641 Возвращает Singleton
```

<a id="sym-968886"></a>

## FTextureFormatDXTModule::StartupModule

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 645 · function

```
void FTextureFormatDXTModule::StartupModule()
```

AST · строки 645–647

```
646 Пустое тело функции.
```

<a id="sym-968887"></a>

## FTextureFormatDXTModule::ShutdownModule

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 649 · function

```
void FTextureFormatDXTModule::ShutdownModule()
```

AST · строки 649–651

```
650 Пустое тело функции.
```

<a id="sym-968888"></a>

## IMPLEMENT_MODULE

Source/Developer/TextureFormatDXT/Private/TextureFormatDXT.cpp, строка 658 · prototype

```
IMPLEMENT_MODULE(FTextureFormatDXTModule,TextureFormatDXT)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-968889"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureFormatETC2,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968890"></a>

## FETC2TextureBuildFunction::GetName

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 39 · function

```
const UE::FUtf8SharedString & FETC2TextureBuildFunction::GetName() const
```

Границы Ctags · строки 39–43

```
41 Объявляет — static const UE::FUtf8SharedString Name(UTF8TEXTVIEW("ETC2Texture"));
42 Возвращает Name
```

<a id="sym-968891"></a>

## FETC2TextureBuildFunction::GetVersion

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 45 · function

```
void FETC2TextureBuildFunction::GetVersion(UE::DerivedData::FBuildVersionBuilder & Builder,ITextureFormat * & OutTextureFormatVersioning) const
```

AST · строки 45–50

```
47 Объявляет — static FGuid Version(TEXT("af5192f4-351f-422f-b539-f6bd4abadfae"));
48 Операция — Builder << Version
49 Записывает в OutTextureFormatVersioning значение FModuleManager::GetModuleChecked<ITextureFormatModule>(TEXT("TextureFormatETC2")).GetTextureFormat()
```

<a id="sym-968892"></a>

## ENUM_SUPPORTED_FORMATS

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 64 · prototype

```
ENUM_SUPPORTED_FORMATS(DECL_FORMAT_NAME)
```

[Одноимённые определения макроса](macros.md#macro-514)

<a id="sym-968893"></a>

## CompressImageUsingEtc2comp

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 77 · function

```
bool CompressImageUsingEtc2comp(FLinearColor * InSourceColors,EPixelFormat PixelFormat,int32 SizeX,int32 SizeY,int64 NumPixels,EGammaSpace TargetGammaSpace,TArray64<uint8> & OutCompressedData)
```

AST · строки 77–194

```
86 Объявляет — using namespace Etc;
88 Объявляет — Image::Format EtcFormat = Image::Format::UNKNOWN;
89 Выбор ветви — switch (PixelFormat)
91   Ветка PF_ETC2_RGB
92     Записывает в EtcFormat значение Image::Format::RGB8
93     Выходит из ближайшего цикла или switch — break;
94   Ветка PF_ETC2_RGBA
95     Записывает в EtcFormat значение Image::Format::RGBA8
96     Выходит из ближайшего цикла или switch — break;
97   Ветка PF_ETC2_R11_EAC
98     Записывает в EtcFormat значение Image::Format::R11
99     Выходит из ближайшего цикла или switch — break;
100   Ветка PF_ETC2_RG11_EAC
101     Записывает в EtcFormat значение Image::Format::RG11
102     Выходит из ближайшего цикла или switch — break;
103   Ветка default
104     Вызывает UE_LOGF(LogTextureFormatETC2, Fatal, "Unsupported EPixelFormat for compression: %u", (uint32)PixelFormat)
105     Возвращает false
109 Объявляет — const Etc::ErrorMetric EtcErrorMetric = Etc::RGBX;
110 Объявляет — const float EtcEffort = ETCCOMP_DEFAULT_EFFORT_LEVEL;
112 Объявляет — const unsigned int MAX_JOBS = 8;
113 Объявляет — const unsigned int NUM_JOBS = 8;
118 Объявляет — unsigned char* paucEncodingBits = nullptr;
119 Объявляет — unsigned int uiEncodingBitsBytes = 0;
120 Объявляет — unsigned int uiExtendedWidth = 0;
121 Объявляет — unsigned int uiExtendedHeight = 0;
122 Объявляет — int iEncodingTime_ms = 0;
123 Объявляет — float* SourceData = &InSourceColors[0].Component(0);
126 Объявляет — TArray64<float> IntermediateData;
127 Если (TargetGammaSpace == EGammaSpace::sRGB)
129   Вызывает IntermediateData.Reserve(NumPixels * 4)
130   Вызывает IntermediateData.AddUninitialized(NumPixels * 4)
132   Цикл — for (int64 Idx = 0; Idx < IntermediateData.Num(); Idx += 4)
134     Объявляет — const FLinearColor& LinColor = *(FLinearColor*)(SourceData + Idx);
135     Объявляет — FColor Color = LinColor.ToFColorSRGB();
136     Записывает в IntermediateData[Idx + 0] значение Color.R / 255.f
137     Записывает в IntermediateData[Idx + 1] значение Color.G / 255.f
138     Записывает в IntermediateData[Idx + 2] значение Color.B / 255.f
139     Записывает в IntermediateData[Idx + 3] значение Color.A / 255.f
142   Записывает в SourceData значение IntermediateData.GetData()
144 Иначе
146   Объявляет — int64 NumFloats = NumPixels * 4;
148   Цикл — for(int64 Idx =0 ;Idx < NumFloats;Idx++)
151     Объявляет — float f = SourceData[Idx];
152     Если ( f >= -FLT_MAX && f <= FLT_MAX )
157     Иначе
157       Если ( f > FLT_MAX )
160         Записывает в SourceData[Idx] значение FLT_MAX
162       Иначе
162         Если ( f < -FLT_MAX )
165           Записывает в SourceData[Idx] значение -FLT_MAX
167         Иначе
170           Записывает в SourceData[Idx] значение 0.f
177 Вызывает Encode( SourceData, SizeX, SizeY, EtcFormat, EtcErrorMetric, EtcEffort, NUM_JOBS, MAX_JOBS, &paucEncodingBits, &uiEncodingBitsBytes, &uiExtendedWidth, &uiExtendedHeight, &iEncodingTime_ms )
190 Вызывает OutCompressedData.SetNumUninitialized(uiEncodingBitsBytes)
191 Вызывает FMemory::Memcpy(OutCompressedData.GetData(), paucEncodingBits, uiEncodingBitsBytes)
192 Операция — delete[] paucEncodingBits
193 Возвращает true
```

<a id="sym-968894"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 196 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(Etc::Image::Format,GPrivateFormatPtr,Etc::Image,m_format)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-968895"></a>

## FTextureFormatETC2::GetDecodeBuildFunctionVersionGuid

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 204 · function

```
FGuid FTextureFormatETC2::GetDecodeBuildFunctionVersionGuid()
```

AST · строки 204–208

```
206 Объявляет — static FGuid Version(TEXT("B1C15A49-199A-4CD0-8F03-E19FB13292C2"));
207 Возвращает Version
```

<a id="sym-968896"></a>

## FTextureFormatETC2::GetDecodeBuildFunctionNameStatic

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 209 · function

```
FUtf8StringView FTextureFormatETC2::GetDecodeBuildFunctionNameStatic()
```

Возвращает результат UTF8TEXTVIEW с аргументами "FDecodeTextureFormatETC2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает UTF8TEXTVIEW("FDecodeTextureFormatETC2")
```

<a id="sym-968897"></a>

## FTextureFormatETC2::GetDecodeBuildFunctionName

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 213 · function

```
const FUtf8StringView FTextureFormatETC2::GetDecodeBuildFunctionName() const
```

Возвращает результат GetDecodeBuildFunctionNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает GetDecodeBuildFunctionNameStatic()
```

<a id="sym-968898"></a>

## FTextureFormatETC2::AllowParallelBuild

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 219 · function

```
bool FTextureFormatETC2::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–222

```
221 Возвращает true
```

<a id="sym-968899"></a>

## FTextureFormatETC2::GetVersion

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 224 · function

```
uint16 FTextureFormatETC2::GetVersion(FName Format,const struct FTextureBuildSettings * BuildSettings=nullptr) const
```

AST · строки 224–230

```
229 Возвращает 3
```

<a id="sym-968900"></a>

## FTextureFormatETC2::GetEncoderName

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 232 · function

```
FName FTextureFormatETC2::GetEncoderName(FName Format) const
```

AST · строки 232–236

```
234 Объявляет — static const FName ETC2Name("ETC2");
235 Возвращает ETC2Name
```

<a id="sym-968901"></a>

## FTextureFormatETC2::GetSupportedFormats

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 238 · function

```
void FTextureFormatETC2::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 238–241

```
240 Вызывает OutFormats.Append(GSupportedTextureFormatNames, UE_ARRAY_COUNT(GSupportedTextureFormatNames))
```

<a id="sym-968902"></a>

## FTextureFormatETC2::GetEncodedPixelFormat

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 243 · function

```
EPixelFormat FTextureFormatETC2::GetEncodedPixelFormat(const FTextureBuildSettings & BuildSettings,bool bImageHasAlphaChannel) const
```

AST · строки 243–273

```
245 Если (BuildSettings.TextureFormatName == GTextureFormatNameETC2_RGB || BuildSettings.TextureFormatName == GTextureFormatNameETC2_RGBA || BuildSettings.TextureFormatName == GTextureFormatNameAutoETC2 )
249   Если ( BuildSettings.TextureFormatName == GTextureFormatNameETC2_RGB || !bImageHasAlphaChannel )
254     Возвращает PF_ETC2_RGB
256   Иначе
258     Возвращает PF_ETC2_RGBA
262 Если (BuildSettings.TextureFormatName == GTextureFormatNameETC2_R11)
264   Возвращает PF_ETC2_R11_EAC
266 Иначе
266   Если (BuildSettings.TextureFormatName == GTextureFormatNameETC2_RG11)
268     Возвращает PF_ETC2_RG11_EAC
271 Вызывает UE_LOGF(LogTextureFormatETC2, Fatal, "Unhandled texture format '%ls' given to FTextureFormatAndroid::GetEncodedPixelFormat()", *BuildSettings.TextureFormatName.ToString())
272 Возвращает PF_Unknown
```

<a id="sym-968903"></a>

## FTextureFormatETC2::CanDecodeFormat

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 275 · function

```
bool FTextureFormatETC2::CanDecodeFormat(EPixelFormat InPixelFormat) const
```

Возвращает результат IsETCBlockCompressedPixelFormat с аргументами InPixelFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает IsETCBlockCompressedPixelFormat(InPixelFormat)
```

<a id="sym-968904"></a>

## FTextureFormatETC2::DecodeImage

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 280 · function

```
bool FTextureFormatETC2::DecodeImage(int32 InSizeX,int32 InSizeY,int32 InNumSlices,EPixelFormat InPixelFormat,bool bInSRGB,const FName & InTextureFormatName,FSharedBuffer InEncodedData,FImage & OutImage,FStringView InTextureName) const
```

AST с фрагментами · строки 280–402

```
282 Объявляет — Etc::Image::Format EtcFormat;
283 Выбор ветви — switch (InPixelFormat)
285   Ветка PF_ETC2_RGBA
285     Записывает в EtcFormat значение Etc::Image::Format::RGBA8
285     Выходит из ближайшего цикла или switch — break;
286   Ветка PF_ETC2_RGB
286     Записывает в EtcFormat значение Etc::Image::Format::RGB8
286     Выходит из ближайшего цикла или switch — break;
287   Ветка PF_ETC2_R11_EAC
287     Записывает в EtcFormat значение Etc::Image::Format::R11
287     Выходит из ближайшего цикла или switch — break;
288   Ветка PF_ETC2_RG11_EAC
288     Записывает в EtcFormat значение Etc::Image::Format::RG11
288     Выходит из ближайшего цикла или switch — break;
289   Ветка default
289     Вызывает check(0)
289     Возвращает false
292 Объявляет — uint32 BytesPerBlock = GPixelFormats[InPixelFormat].BlockBytes;
293 Вызывает check(BytesPerBlock == 16 || BytesPerBlock == 8)
295 Объявляет — uint64 PitchInPixels = InSizeX;
296 Объявляет — uint64 NumBlocksX = (InSizeX + 3) >> 2;
297 Объявляет — uint64 NumBlocksY = (InSizeY + 3) >> 2;
298 Объявляет — uint64 NumSlices = InNumSlices;
299 Объявляет — uint64 BytesPerSlice = BytesPerBlock * NumBlocksX * NumBlocksY;
301 Если (NumSlices * NumBlocksX * NumBlocksY * BytesPerBlock != InEncodedData.GetSize())
303   Вызывает UE_LOG(LogTextureFormatETC2, Error, TEXT("Can't decode ETC2 image: incorrect amount of encoded data for image size: %d x %d x %" UINT64_FMT ", expected %" UINT64_FMT " got %" UINT64_FMT), InSizeX, InSizeY, NumSlices, NumSlices * NumBlocksX * NumBlocksY * BytesPerBlock, InEncodedData.GetSize())
305   Возвращает false
310 Объявляет — TArray64<uint8> GarbageSourceBits;
311 Вызывает GarbageSourceBits.AddUninitialized(InSizeX * InSizeY * sizeof(FLinearColor))
312 Объявляет — Etc::Image SourceImage((float*)GarbageSourceBits.GetData(), InSizeX, InSizeY, Etc::ErrorMetric::RGBA);
317 Записывает в SourceImage.*GPrivateFormatPtr значение EtcFormat
321 Объявляет — FImage LinearImage(4, 4, 1, ERawImageFormat::RGBA32F, EGammaSpace::Linear);
322 Объявляет — FImage FColorImage(4, 4, 1, ERawImageFormat::BGRA8, EGammaSpace::Linear);
324 Объявляет — FLinearColor* LinearBlock = (FLinearColor*)LinearImage.RawData.GetData();
325 Объявляет — FColor* FColorBlock = (FColor*)FColorImage.RawData.GetData();
327 Вызывает OutImage.Init(InSizeX, InSizeY, InNumSlices, ERawImageFormat::BGRA8, EGammaSpace::Linear)
330 Цикл — for (uint64 Slice = 0; Slice < NumSlices; Slice++)
332   Цикл — for (uint64 BlockY = 0; BlockY < NumBlocksY; BlockY++)
334     Цикл — for (uint64 BlockX = 0; BlockX < NumBlocksX; BlockX++)
336       Объявляет — uint64 BlockOffset = BytesPerBlock * (BlockY * NumBlocksX + BlockX) + BytesPerSlice * Slice;
337       Если (BlockOffset + BytesPerBlock > InEncodedData.GetSize())
339         Вызывает UE_LOGF(LogTextureFormatETC2, Error, "Invalid block offset calculated during DecodeImage: %llu + %d, have %llu bytes available. Texture %.*ls", BlockOffset, BytesPerBlock, InEncodedData.GetSize(), InTextureName.Len(), InTextureName.GetData())
340         Вызывает UE_LOGF(LogTextureFormatETC2, Error, "....Slice %llu BlockX %llu BlockY %llu NumBlocksX %llu NumBlocksY %llu BytesPerSlice %llu", Slice, BlockX, BlockY, NumBlocksX, NumBlocksY, BytesPerSlice)
341         Возвращает false
343       Объявляет — const uint8* BlockBits = (uint8*)InEncodedData.GetData() + BlockOffset;
345       Объявляет — Etc::Block4x4 Block;
346       Вызывает Block.InitFromEtcEncodingBits(EtcFormat, BlockX * 4, BlockY * 4, (uint8*)BlockBits, &SourceImage, Etc::ErrorMetric::RGBA)
349       Объявляет — Etc::ColorFloatRGBA* DecodedColors = Block.GetDecodedColors();
350       Цикл — for (uint64 PixelX = 0; PixelX < 4; PixelX++)
352         Цикл — for (uint64 PixelY = 0; PixelY < 4; PixelY++)
354           Записывает в LinearBlock[PixelY * 4 + PixelX].R значение DecodedColors[PixelX * 4 + PixelY].fR
355           Записывает в LinearBlock[PixelY * 4 + PixelX].G значение DecodedColors[PixelX * 4 + PixelY].fG
356           Записывает в LinearBlock[PixelY * 4 + PixelX].B значение DecodedColors[PixelX * 4 + PixelY].fB
357           Записывает в LinearBlock[PixelY * 4 + PixelX].A значение 1.0f
361       Если (InPixelFormat == PF_ETC2_RGBA || InPixelFormat == PF_ETC2_RG11_EAC)
364         Объявляет — float* DecodedAlphas = Block.GetDecodedAlphas();
365         Цикл — for (uint64 PixelX = 0; PixelX < 4; PixelX++)
367           Цикл — for (uint64 PixelY = 0; PixelY < 4; PixelY++)
369             Записывает в LinearBlock[PixelY * 4 + PixelX].A значение DecodedAlphas[PixelX * 4 + PixelY]
375       Вызывает LinearImage.CopyTo(FColorImage, ERawImageFormat::BGRA8, EGammaSpace::Linear)
379       Объявляет — FColor* OutputBlock = (FColor*)OutImage.GetPixelPointer(BlockX * 4, BlockY * 4, Slice);
381       Объявляет — uint64 BlockPixelsW = 4;
382       Объявляет — uint64 BlockPixelsH = 4;
383       Если (BlockX == NumBlocksX - 1)
385         Записывает в BlockPixelsW значение InSizeX - BlockX * 4
387       Если (BlockY == NumBlocksY - 1)
389         Записывает в BlockPixelsH значение InSizeY - BlockY * 4
392       Цикл — for (uint64 PixelY = 0; PixelY < BlockPixelsH; PixelY++)
394         Вызывает FMemory::Memcpy(OutputBlock + PixelY * PitchInPixels, FColorBlock + PixelY * 4, sizeof(FColor)*BlockPixelsW)
401 Возвращает true
```

<a id="sym-968905"></a>

## FTextureFormatETC2::CompressImage

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 404 · function

```
bool FTextureFormatETC2::CompressImage(const FImage & InImage,const struct FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,FCompressedImage2D & OutCompressedImage) const
```

AST · строки 404–450

```
416 Объявляет — const FImage& Image = InImage;
418 Вызывает check(Image.Format == ERawImageFormat::RGBA32F)
420 Объявляет — EPixelFormat CompressedPixelFormat = GetEncodedPixelFormat(BuildSettings, bImageHasAlphaChannel);
422 Объявляет — bool bCompressionSucceeded = true;
423 Объявляет — int64 SliceSize = Image.GetSliceNumPixels();
424 Цикл — for (int32 SliceIndex = 0; SliceIndex < Image.NumSlices && bCompressionSucceeded; ++SliceIndex)
426   Объявляет — TArray64<uint8> CompressedSliceData;
428   Объявляет — const FLinearColor * SlicePixels = Image.AsRGBA32F().GetData() + SliceIndex * SliceSize;
429   Записывает в bCompressionSucceeded значение CompressImageUsingEtc2comp( const_cast<FLinearColor *>(SlicePixels), CompressedPixelFormat, Image.SizeX, Image.SizeY, SliceSize, BuildSettings.GetDestGammaSpace(), CompressedSliceData )
438   Вызывает OutCompressedImage.RawData.Append(CompressedSliceData)
441 Если (bCompressionSucceeded)
443   Записывает в OutCompressedImage.SizeX значение Image.SizeX
444   Записывает в OutCompressedImage.SizeY значение Image.SizeY
445   Записывает в OutCompressedImage.NumSlicesWithDepth значение Image.NumSlices
446   Записывает в OutCompressedImage.PixelFormat значение CompressedPixelFormat
449 Возвращает bCompressionSucceeded
```

<a id="sym-968906"></a>

## FTextureFormatETC2Module::FTextureFormatETC2Module

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 458 · function

```
FTextureFormatETC2Module::FTextureFormatETC2Module()
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-968907"></a>

## FTextureFormatETC2Module::~FTextureFormatETC2Module

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 459 · function

```
FTextureFormatETC2Module::~FTextureFormatETC2Module()
```

AST · строки 459–466

```
461 Если ( Singleton )
463   Операция — delete Singleton
464   Записывает в Singleton значение nullptr
```

<a id="sym-968908"></a>

## FTextureFormatETC2Module::StartupModule

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 468 · function

```
void FTextureFormatETC2Module::StartupModule()
```

AST · строки 468–470

```
469 Пустое тело функции.
```

<a id="sym-968909"></a>

## FTextureFormatETC2Module::CanCallGetTextureFormats

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 472 · function

```
bool FTextureFormatETC2Module::CanCallGetTextureFormats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 472–472

```
472 Возвращает false
```

<a id="sym-968910"></a>

## FTextureFormatETC2Module::GetTextureFormat

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 474 · function

```
ITextureFormat * FTextureFormatETC2Module::GetTextureFormat()
```

AST · строки 474–482

```
476 Если ( Singleton == nullptr )
478   Объявляет — FTextureFormatETC2* ptr = new FTextureFormatETC2();
479   Записывает в Singleton значение ptr
481 Возвращает Singleton
```

<a id="sym-968911"></a>

## IMPLEMENT_MODULE

Source/Developer/TextureFormatETC2/Private/TextureFormatETC2.cpp, строка 488 · prototype

```
IMPLEMENT_MODULE(FTextureFormatETC2Module,TextureFormatETC2)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-968912"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureFormatIntelISPCTexComp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-968913"></a>

## FIntelISPCTexCompTextureBuildFunction::GetName

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 29 · function

```
const UE::FUtf8SharedString & FIntelISPCTexCompTextureBuildFunction::GetName() const
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const UE::FUtf8SharedString Name(UTF8TEXTVIEW("IntelISPCTexCompTexture"));
32 Возвращает Name
```

<a id="sym-968914"></a>

## FIntelISPCTexCompTextureBuildFunction::GetVersion

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 35 · function

```
void FIntelISPCTexCompTextureBuildFunction::GetVersion(UE::DerivedData::FBuildVersionBuilder & Builder,ITextureFormat * & OutTextureFormatVersioning) const
```

AST · строки 35–40

```
37 Объявляет — static FGuid Version(TEXT("19d413ad-f529-4687-902a-3b71919cfd72"));
38 Операция — Builder << Version
39 Записывает в OutTextureFormatVersioning значение FModuleManager::GetModuleChecked<ITextureFormatModule>(TEXT("TextureFormatIntelISPCTexComp")).GetTextureFormat()
```

<a id="sym-968915"></a>

## ENUM_SUPPORTED_FORMATS

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 57 · prototype

```
ENUM_SUPPORTED_FORMATS(DECL_FORMAT_NAME)
```

[Одноимённые определения макроса](macros.md#macro-514)

<a id="sym-968916"></a>

## ENUM_ASTC_FORMATS

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 84 · prototype

```
ENUM_ASTC_FORMATS(DECL_FORMAT_NAME)
```

[Одноимённые определения макроса](macros.md#macro-507)

<a id="sym-968917"></a>

## __anon26b62e4e0111::operator <<

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 114 · function

```
FArchive & __anon26b62e4e0111::operator <<(FArchive & Ar,FBitmapFileHeader & H)
```

Границы Ctags · строки 114–118

```
116 Операция — Ar << H.bfType << H.bfSize << H.bfReserved1 << H.bfReserved2 << H.bfOffBits
117 Возвращает Ar
```

<a id="sym-968918"></a>

## __anon26b62e4e0111::operator <<

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 137 · function

```
FArchive & __anon26b62e4e0111::operator <<(FArchive & Ar,FBitmapInfoHeader & H)
```

Границы Ctags · строки 137–145

```
139 Операция — Ar << H.biSize << H.biWidth << H.biHeight
140 Операция — Ar << H.biPlanes << H.biBitCount
141 Операция — Ar << H.biCompression << H.biSizeImage
142 Операция — Ar << H.biXPelsPerMeter << H.biYPelsPerMeter
143 Операция — Ar << H.biClrUsed << H.biClrImportant
144 Возвращает Ar
```

<a id="sym-968919"></a>

## __anon26b62e4e0111::SaveImageAsBMP

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 150 · function

```
void __anon26b62e4e0111::SaveImageAsBMP(FArchive & Ar,const uint8 * RawData,int SourceBytesPerPixel,int SizeX,int SizeY)
```

AST · строки 150–215

```
152 Объявляет — FBitmapFileHeader bmf;
153 Объявляет — FBitmapInfoHeader bmh;
156 Записывает в bmf.bfType значение 'B' + (256 * (int32)'M')
157 Записывает в bmf.bfReserved1 значение 0
158 Записывает в bmf.bfReserved2 значение 0
159 Объявляет — int32 biSizeImage = SizeX * SizeY * 3;
160 Записывает в bmf.bfOffBits значение sizeof(FBitmapFileHeader) + sizeof(FBitmapInfoHeader)
161 Записывает в bmh.biBitCount значение 24
163 Записывает в bmf.bfSize значение bmf.bfOffBits + biSizeImage
164 Операция — Ar << bmf
167 Записывает в bmh.biSize значение sizeof(FBitmapInfoHeader)
168 Записывает в bmh.biWidth значение SizeX
169 Записывает в bmh.biHeight значение SizeY
170 Записывает в bmh.biPlanes значение 1
171 Записывает в bmh.biCompression значение BCBI_RGB
172 Записывает в bmh.biSizeImage значение biSizeImage
173 Записывает в bmh.biXPelsPerMeter значение 0
174 Записывает в bmh.biYPelsPerMeter значение 0
175 Записывает в bmh.biClrUsed значение 0
176 Записывает в bmh.biClrImportant значение 0
177 Операция — Ar << bmh
179 Объявляет — bool bIsRGBA16 = (SourceBytesPerPixel == 8);
182 Объявляет — int PaddingX = Align(SizeX * 3, 4) - SizeX * 3;
185 Цикл — for (int32 i = SizeY - 1; i >= 0; i--)
187   Объявляет — const uint8* ScreenPtr = &RawData[i*SizeX*SourceBytesPerPixel];
188   Цикл — for (int32 j = SizeX; j > 0; j--)
190     Объявляет — uint8 R, G, B;
191     Если (bIsRGBA16)
193       Записывает в R значение ScreenPtr[1]
194       Записывает в G значение ScreenPtr[3]
195       Записывает в B значение ScreenPtr[5]
196       Обновляет ScreenPtr операцией += с 8
198     Иначе
200       Записывает в R значение ScreenPtr[0]
201       Записывает в G значение ScreenPtr[1]
202       Записывает в B значение ScreenPtr[2]
203       Обновляет ScreenPtr операцией += с 4
205     Операция — Ar << R
206     Операция — Ar << G
207     Операция — Ar << B
209   Цикл — for (int32 j = 0; j < PaddingX; ++j)
211     Объявляет — int8 PadByte = 0;
212     Операция — Ar << PadByte
```

<a id="sym-968920"></a>

## __anon26b62e4e0111::SaveImageAsASTC

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 233 · function

```
void __anon26b62e4e0111::SaveImageAsASTC(FArchive & Ar,uint8 * RawData,int SizeX,int SizeY,int block_width,int block_height)
```

AST · строки 233–257

```
235 Объявляет — astc_header file_header;
237 Объявляет — uint32_t magic = MAGIC_FILE_CONSTANT;
238 Вызывает FMemory::Memcpy(file_header.magic, &magic, 4)
239 Записывает в file_header.blockdim_x значение block_width
240 Записывает в file_header.blockdim_y значение block_height
241 Записывает в file_header.blockdim_z значение 1
243 Объявляет — int32 xsize = SizeX;
244 Объявляет — int32 ysize = SizeY;
245 Объявляет — int32 zsize = 1;
247 Вызывает FMemory::Memcpy(file_header.xsize, &xsize, 3)
248 Вызывает FMemory::Memcpy(file_header.ysize, &ysize, 3)
249 Вызывает FMemory::Memcpy(file_header.zsize, &zsize, 3)
251 Вызывает Ar.Serialize(&file_header, sizeof(file_header))
253 Объявляет — size_t height_in_blocks = (SizeY + block_height - 1) / block_height;
254 Объявляет — size_t width_in_blocks = (SizeX + block_width - 1) / block_width;
255 Объявляет — int stride = width_in_blocks * BLOCK_SIZE_IN_BYTES;
256 Вызывает Ar.Serialize(RawData, height_in_blocks * stride)
```

<a id="sym-968921"></a>

## FMultithreadedCompression::Compress

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 274 · function

```
void FMultithreadedCompression::Compress(FMultithreadSettings & MultithreadSettings,EncoderSettingsType & EncoderSettings,FImage & Image,FCompressedImage2D & OutCompressedImage,CompressFunction FunctionCallback,bool bUseTasks)
```

AST · строки 274–338

```
276 Если (bUseTasks)
278   Операция — class FIntelCompressWorker { public: FIntelCompressWorker(EncoderSettingsType* pEncSettings, FImage* pInImage, FCompressedImage2D* pOutImage, int yStart, int yEnd, int SliceIndex, CompressFunction InFunctionCallback) : mpEncSettings(pEncSettings) , mpInImage(pInImage) , mpOutImage(pOutImage) , mYStart(yStart) , mYEnd(yEnd) , mSliceIndex(SliceIndex) , mCallback(InFunctionCallback) { } void DoWork() { mCallback(mpEncSettings, mpInImage, mpOutImage, mYStart, mYEnd, mSliceIndex); } EncoderSettingsType* mpEncSettings; FImage* mpInImage; FCompressedImage2D* mpOutImage; int mYStart; int mYEnd; int mSliceIndex; CompressFunction mCallback; }
307   Объявляет — TArray<FIntelCompressWorker> CompressionTasks;
308   Объявляет — const int NumStasksPerSlice = MultithreadSettings.iNumTasks + 1;
309   Вызывает CompressionTasks.Reserve(NumStasksPerSlice * Image.NumSlices - 1)
310   Цикл — for (int SliceIndex = 0; SliceIndex < Image.NumSlices; ++SliceIndex)
312     Цикл — for (int iTask = 0; iTask < NumStasksPerSlice; ++iTask)
315       Если (SliceIndex < (Image.NumSlices - 1) || iTask < (NumStasksPerSlice - 1))
317         Вызывает CompressionTasks.Emplace(&EncoderSettings, &Image, &OutCompressedImage, iTask * MultithreadSettings.iScansPerTask, (iTask + 1) * MultithreadSettings.iScansPerTask, SliceIndex, FunctionCallback)
322   Вызывает ParallelForWithPreWork(CompressionTasks.Num(), [&CompressionTasks](int32 TaskIndex) { CompressionTasks[TaskIndex].DoWork(); }, [&EncoderSettings, &Image, &OutCompressedImage, &MultithreadSettings, &FunctionCallback]() { FunctionCallback(&EncoderSettings, &Image, &OutCompressedImage, MultithreadSettings.iScansPerTask * MultithreadSettings.iNumTasks, Image.SizeY, Image.NumSlices - 1); }, EParallelForFlags::Unbalanced)
331 Иначе
333   Цикл — for (int SliceIndex = 0; SliceIndex < Image.NumSlices; ++SliceIndex)
335     Вызывает FunctionCallback(&EncoderSettings, &Image, &OutCompressedImage, 0, Image.SizeY, SliceIndex)
```

<a id="sym-968922"></a>

## FMultithreadedCompression::Compress::FIntelCompressWorker::FIntelCompressWorker

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 281 · function

```
FMultithreadedCompression::Compress::FIntelCompressWorker::FIntelCompressWorker(EncoderSettingsType * pEncSettings,FImage * pInImage,FCompressedImage2D * pOutImage,int yStart,int yEnd,int SliceIndex,CompressFunction InFunctionCallback)
```

AST · строки 281–290

```
282 Инициализирует — : mpEncSettings(pEncSettings) , mpInImage(pInImage) , mpOutImage(pOutImage) , mYStart(yStart) , mYEnd(yEnd) , mSliceIndex(SliceIndex) , mCallback(InFunctionCallback)
289 Пустое тело функции.
```

<a id="sym-968923"></a>

## FMultithreadedCompression::Compress::FIntelCompressWorker::DoWork

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 292 · function

```
void FMultithreadedCompression::Compress::FIntelCompressWorker::DoWork()
```

Передаёт управление mCallback с аргументами mpEncSettings, mpInImage, mpOutImage, mYStart, mYEnd, mSliceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает mCallback(mpEncSettings, mpInImage, mpOutImage, mYStart, mYEnd, mSliceIndex)
```

<a id="sym-968924"></a>

## FMultithreadedCompression::Compress::__anon26b62e4e0202

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 323 · function

```
FMultithreadedCompression::Compress::__anon26b62e4e0202(int32 TaskIndex)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [&CompressionTasks]
324 Вызывает CompressionTasks[TaskIndex].DoWork()
```

<a id="sym-968925"></a>

## FMultithreadedCompression::Compress::__anon26b62e4e0302

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 327 · function

```
FMultithreadedCompression::Compress::__anon26b62e4e0302()
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&EncoderSettings, &Image, &OutCompressedImage, &MultithreadSettings, &FunctionCallback]
328 Вызывает FunctionCallback(&EncoderSettings, &Image, &OutCompressedImage, MultithreadSettings.iScansPerTask * MultithreadSettings.iNumTasks, Image.SizeY, Image.NumSlices - 1)
```

<a id="sym-968926"></a>

## IntelBC6HCompressScans

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 344 · function

```
void IntelBC6HCompressScans(bc6h_enc_settings * pEncSettings,FImage * pInImage,FCompressedImage2D * pOutImage,int yStart,int yEnd,int SliceIndex)
```

AST · строки 344–369

```
346 Вызывает check(pInImage->Format == ERawImageFormat::RGBA16F)
347 Вызывает check((yStart % 4) == 0)
349 Вызывает check((pInImage->SizeX % 4) == 0)
350 Вызывает check((yStart >= 0) && (yStart <= pInImage->SizeY))
351 Вызывает check((yEnd >= 0) && (yEnd <= pInImage->SizeY))
353 Объявляет — const int64 InStride = (int64)pInImage->SizeX * 8;
354 Объявляет — const int64 OutStride = (int64)((pInImage->SizeX + 3) / 4) * BLOCK_SIZE_IN_BYTES;
355 Объявляет — const int64 InSliceSize = (int64)pInImage->SizeY * InStride;
356 Объявляет — const int64 OutSliceSize = (int64)((pInImage->SizeY +3) / 4) * OutStride;
358 Объявляет — uint8* pInTexels = reinterpret_cast<uint8*>(&pInImage->RawData[0]) + InSliceSize * SliceIndex;
359 Объявляет — uint8* pOutTexels = reinterpret_cast<uint8*>(&pOutImage->RawData[0]) + OutSliceSize * SliceIndex;
361 Объявляет — rgba_surface insurface;
362 Записывает в insurface.ptr значение pInTexels + (yStart * InStride)
363 Записывает в insurface.width значение pInImage->SizeX
364 Записывает в insurface.height значение yEnd - yStart
365 Записывает в insurface.stride значение pInImage->SizeX * 8
367 Обновляет pOutTexels операцией += с yStart / 4 * OutStride
368 Вызывает CompressBlocksBC6H(&insurface, pOutTexels, pEncSettings)
```

<a id="sym-968927"></a>

## IntelBC7CompressScans

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 374 · function

```
void IntelBC7CompressScans(bc7_enc_settings * pEncSettings,FImage * pInImage,FCompressedImage2D * pOutImage,int yStart,int yEnd,int SliceIndex)
```

AST · строки 374–413

```
376 Вызывает check(pInImage->Format == ERawImageFormat::BGRA8)
377 Вызывает check((yStart % 4) == 0)
379 Вызывает check((pInImage->SizeX % 4) == 0)
380 Вызывает check((yStart >= 0) && (yStart <= pInImage->SizeY))
381 Вызывает check((yEnd >= 0) && (yEnd <= pInImage->SizeY))
383 Объявляет — const int64 InStride = (int64)pInImage->SizeX * 4;
384 Объявляет — const int64 OutStride = (int64)((pInImage->SizeX + 3) / 4) * BLOCK_SIZE_IN_BYTES;
385 Объявляет — const int64 InSliceSize = (int64)pInImage->SizeY * InStride;
386 Объявляет — const int64 OutSliceSize = (int64)((pInImage->SizeY + 3) / 4) * OutStride;
388 Объявляет — uint8* pInTexels = reinterpret_cast<uint8*>(&pInImage->RawData[0]) + InSliceSize * SliceIndex;
389 Объявляет — uint8* pOutTexels = reinterpret_cast<uint8*>(&pOutImage->RawData[0]) + OutSliceSize * SliceIndex;
392 Цикл — for ( int y=yStart; y < yEnd; ++y )
394   Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
395   Цикл — for ( int x=0; x < pInImage->SizeX; ++x )
397     Объявляет — const uint8 r = pInTexelsSwap[0];
398     Записывает в pInTexelsSwap[0] значение pInTexelsSwap[2]
399     Записывает в pInTexelsSwap[2] значение r
401     Обновляет pInTexelsSwap операцией += с 4
405 Объявляет — rgba_surface insurface;
406 Записывает в insurface.ptr значение pInTexels + (yStart * InStride)
407 Записывает в insurface.width значение pInImage->SizeX
408 Записывает в insurface.height значение yEnd - yStart
409 Записывает в insurface.stride значение pInImage->SizeX * 4
411 Обновляет pOutTexels операцией += с yStart / 4 * OutStride
412 Вызывает CompressBlocksBC7(&insurface, pOutTexels, pEncSettings)
```

<a id="sym-968928"></a>

## GetDefaultCompressionBySizeValue

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 417 · function

```
uint16 GetDefaultCompressionBySizeValue(FCbObjectView InFormatConfigOverride)
```

AST · строки 417–448

```
420 Если (InFormatConfigOverride)
423   Объявляет — FCbFieldView FieldView = InFormatConfigOverride.FindView("DefaultASTCQualityBySize");
424   Вызывает checkf(FieldView.HasValue(), TEXT("Missing DefaultASTCQualityBySize key from FormatConfigOverride"))
425   Объявляет — int32 CompressionModeValue = FieldView.AsInt32();
426   Вызывает checkf(!FieldView.HasError(), TEXT("Failed to parse DefaultASTCQualityBySize value from FormatConfigOverride"))
427   Возвращает IntCastChecked<uint16>(CompressionModeValue)
429 Иначе
434   Объявляет — auto GetCompressionModeValue = []() { // start at default quality, then lookup in .ini file int32 CompressionModeValue = 0; GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySize"), CompressionModeValue, GEngineIni); FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybysize="), CompressionModeValue); return FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SIZE); };
444   Объявляет — static uint16 CompressionModeValue = IntCastChecked<uint16>(GetCompressionModeValue());
446   Возвращает CompressionModeValue
```

<a id="sym-968929"></a>

## GetDefaultCompressionBySizeValue::__anon26b62e4e0402

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 434 · function

```
GetDefaultCompressionBySizeValue::__anon26b62e4e0402()
```

Лямбда AST · строки 434–442

```
434 Захват лямбды — []
436 Объявляет — int32 CompressionModeValue = 0;
437 Вызывает GConfig->GetInt(TEXT("/Script/UnrealEd.CookerSettings"), TEXT("DefaultASTCQualityBySize"), CompressionModeValue, GEngineIni)
439 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-astcqualitybysize="), CompressionModeValue)
441 Возвращает FMath::Min<uint32>(CompressionModeValue, MAX_QUALITY_BY_SIZE)
```

<a id="sym-968930"></a>

## GetASTCQualityFormat

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 450 · function

```
EPixelFormat GetASTCQualityFormat(int & BlockWidth,int & BlockHeight,const FTextureBuildSettings & BuildSettings)
```

AST · строки 450–488

```
454 Объявляет — const FCbObjectView& InFormatConfigOverride = BuildSettings.FormatConfigOverride;
455 Объявляет — int32 OverrideSizeValue= BuildSettings.CompressionQuality;
457 Объявляет — bool bIsNormalMap = (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalAG || BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalRG);
458 Объявляет — bool bIsHQ = BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGBA_HQ;
459 Объявляет — bool bHDRFormat = BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGB_HDR;
460 Вызывает check( ! bHDRFormat )
462 Если ( bIsNormalMap )
464   Записывает в BlockWidth значение BlockHeight = 6
465   Возвращает PF_ASTC_6x6
467 Иначе
467   Если ( bIsHQ || BuildSettings.bVirtualStreamable )
470     Записывает в BlockWidth значение BlockHeight = 4
471     Возвращает PF_ASTC_4x4
475 Объявляет — EPixelFormat Format = PF_Unknown;
476 Выбор ветви — switch (OverrideSizeValue >= 0 ? OverrideSizeValue : GetDefaultCompressionBySizeValue(InFormatConfigOverride))
479   Ветка 0
480   Ветка 1
481   Ветка 2
481     Записывает в Format значение PF_ASTC_8x8
481     Записывает в BlockWidth значение BlockHeight = 8
481     Выходит из ближайшего цикла или switch — break;
482   Ветка 3
482     Записывает в Format значение PF_ASTC_6x6
482     Записывает в BlockWidth значение BlockHeight = 6
482     Выходит из ближайшего цикла или switch — break;
483   Ветка 4
483     Записывает в Format значение PF_ASTC_4x4
483     Записывает в BlockWidth значение BlockHeight = 4
483     Выходит из ближайшего цикла или switch — break;
484   Ветка default
484     Вызывает UE_LOGF(LogTemp, Fatal, "Max quality higher than expected")
487 Возвращает Format
```

<a id="sym-968931"></a>

## FASTCEncoderSettings::FASTCEncoderSettings

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 495 · function

```
FASTCEncoderSettings::FASTCEncoderSettings()
```

AST · строки 495–500

```
498 Объявляет — astc_enc_settings * parent = this;
499 Вызывает memset(parent,0,sizeof(*parent))
```

<a id="sym-968932"></a>

## IntelASTCCompressScans

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 507 · function

```
void IntelASTCCompressScans(FASTCEncoderSettings * pEncSettings,FImage * pInImage,FCompressedImage2D * pOutImage,int yStart,int yEnd,int SliceIndex)
```

AST · строки 507–662

```
509 Вызывает check(pInImage->Format == ERawImageFormat::BGRA8)
510 Вызывает check((yStart % pEncSettings->block_height) == 0)
513 Вызывает check((pInImage->SizeX % pEncSettings->block_width) == 0)
514 Вызывает check((yStart >= 0) && (yStart <= pInImage->SizeY))
515 Вызывает check((yEnd >= 0) && (yEnd <= pInImage->SizeY))
517 Объявляет — const int64 InStride = (int64)pInImage->SizeX * 4;
518 Объявляет — const int64 OutStride = (int64)FMath::DivideAndRoundUp( pInImage->SizeX , pEncSettings->block_width) * BLOCK_SIZE_IN_BYTES;
519 Объявляет — const int64 InSliceSize = (int64)pInImage->SizeY * InStride;
520 Объявляет — const int64 OutSliceSize = (int64)FMath::DivideAndRoundUp( pInImage->SizeY , pEncSettings->block_height) * OutStride;
522 Объявляет — uint8* pInTexels = reinterpret_cast<uint8*>(&pInImage->RawData[0]) + InSliceSize * SliceIndex;
523 Объявляет — uint8* pOutTexels = reinterpret_cast<uint8*>(&pOutImage->RawData[0]) + OutSliceSize * SliceIndex;
528 Если (pEncSettings->TextureFormatName == GTextureFormatNameASTC_RGB)
532   Цикл — for (int y = yStart; y < yEnd; ++y)
534     Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
535     Цикл — for (int x = 0; x < pInImage->SizeX; ++x)
537       Объявляет — const uint8 r = pInTexelsSwap[0];
538       Записывает в pInTexelsSwap[0] значение pInTexelsSwap[2]
539       Записывает в pInTexelsSwap[2] значение r
540       Записывает в pInTexelsSwap[3] значение 255
542       Обновляет pInTexelsSwap операцией += с 4
546 Иначе
546   Если (pEncSettings->TextureFormatName == GTextureFormatNameASTC_RGBA || pEncSettings->TextureFormatName == GTextureFormatNameASTC_RGBA_HQ)
549     Цикл — for (int y = yStart; y < yEnd; ++y)
551       Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
552       Цикл — for (int x = 0; x < pInImage->SizeX; ++x)
554         Объявляет — const uint8 r = pInTexelsSwap[0];
555         Записывает в pInTexelsSwap[0] значение pInTexelsSwap[2]
556         Записывает в pInTexelsSwap[2] значение r
558         Обновляет pInTexelsSwap операцией += с 4
562   Иначе
562     Если (pEncSettings->TextureFormatName == GTextureFormatNameASTC_NormalAG)
566       Если ( pEncSettings->bISPCTexcompNormalizeNormals )
571         Цикл — for (int y = yStart; y < yEnd; ++y)
573           Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
574           Цикл — for (int x = 0; x < pInImage->SizeX; ++x)
576             Объявляет — FVector Normal = FVector(pInTexelsSwap[2] / 255.0f * 2.0f - 1.0f, pInTexelsSwap[1] / 255.0f * 2.0f - 1.0f, pInTexelsSwap[0] / 255.0f * 2.0f - 1.0f);
577             Записывает в Normal значение Normal.GetSafeNormal()
578             Записывает в pInTexelsSwap[0] значение 0
579             Записывает в pInTexelsSwap[1] значение static_cast<uint8>(FMath::RoundToInt((Normal.Y * 0.5f + 0.5f) * 255.f))
580             Записывает в pInTexelsSwap[2] значение 0
581             Записывает в pInTexelsSwap[3] значение static_cast<uint8>(FMath::RoundToInt((Normal.X * 0.5f + 0.5f) * 255.f))
583             Обновляет pInTexelsSwap операцией += с 4
587       Иначе
590         Цикл — for (int y = yStart; y < yEnd; ++y)
592           Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
593           Цикл — for (int x = 0; x < pInImage->SizeX; ++x)
595             Записывает в pInTexelsSwap[0] значение 0
597             Записывает в pInTexelsSwap[3] значение pInTexelsSwap[2]
598             Записывает в pInTexelsSwap[2] значение 0
600             Обновляет pInTexelsSwap операцией += с 4
605     Иначе
605       Если (pEncSettings->TextureFormatName == GTextureFormatNameASTC_NormalRG)
609         Если ( pEncSettings->bISPCTexcompNormalizeNormals )
614           Цикл — for (int y = yStart; y < yEnd; ++y)
616             Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
617             Цикл — for (int x = 0; x < pInImage->SizeX; ++x)
619               Объявляет — FVector Normal = FVector(pInTexelsSwap[2] / 255.0f * 2.0f - 1.0f, pInTexelsSwap[1] / 255.0f * 2.0f - 1.0f, pInTexelsSwap[0] / 255.0f * 2.0f - 1.0f);
620               Записывает в Normal значение Normal.GetSafeNormal()
621               Записывает в pInTexelsSwap[0] значение static_cast<uint8>(FMath::RoundToInt((Normal.X * 0.5f + 0.5f) * 255.f))
622               Записывает в pInTexelsSwap[1] значение static_cast<uint8>(FMath::RoundToInt((Normal.Y * 0.5f + 0.5f) * 255.f))
623               Записывает в pInTexelsSwap[2] значение 0
624               Записывает в pInTexelsSwap[3] значение 255
626               Обновляет pInTexelsSwap операцией += с 4
630         Иначе
633           Цикл — for (int y = yStart; y < yEnd; ++y)
635             Объявляет — uint8* pInTexelsSwap = pInTexels + (y * InStride);
636             Цикл — for (int x = 0; x < pInImage->SizeX; ++x)
638               Записывает в pInTexelsSwap[0] значение pInTexelsSwap[2]
640               Записывает в pInTexelsSwap[2] значение 0
641               Записывает в pInTexelsSwap[3] значение 255
643               Обновляет pInTexelsSwap операцией += с 4
648       Иначе
650         Вызывает checkNoEntry()
653 Объявляет — rgba_surface insurface;
654 Записывает в insurface.ptr значение pInTexels + (yStart * InStride)
655 Записывает в insurface.width значение pInImage->SizeX
656 Записывает в insurface.height значение yEnd - yStart
657 Записывает в insurface.stride значение pInImage->SizeX * 4
659 Вызывает check((yStart % pEncSettings->block_height) == 0)
660 Обновляет pOutTexels операцией += с (yStart / pEncSettings->block_height) * OutStride
661 Вызывает CompressBlocksASTC(&insurface, pOutTexels, pEncSettings)
```

<a id="sym-968933"></a>

## FTextureFormatIntelISPCTexComp::FTextureFormatIntelISPCTexComp

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 673 · function

```
FTextureFormatIntelISPCTexComp::FTextureFormatIntelISPCTexComp()
```

AST · строки 673–675

```
674 Пустое тело функции.
```

<a id="sym-968934"></a>

## FTextureFormatIntelISPCTexComp::~FTextureFormatIntelISPCTexComp

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 676 · function

```
FTextureFormatIntelISPCTexComp::~FTextureFormatIntelISPCTexComp()
```

AST · строки 676–683

```
678 Если ( mDllHandle != nullptr )
680   Вызывает FPlatformProcess::FreeDllHandle(mDllHandle)
681   Записывает в mDllHandle значение nullptr
```

<a id="sym-968935"></a>

## FTextureFormatIntelISPCTexComp::LoadDLLOnce

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 685 · function

```
void FTextureFormatIntelISPCTexComp::LoadDLLOnce()
```

AST · строки 685–713

```
689 Вызывает check( mDllHandle == nullptr )
691 Объявляет — FString DLLPath;
692 Ветка препроцессора — #if PLATFORM_WINDOWS
693   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
694     Записывает в DLLPath значение FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Intel/ISPCTexComp/WinArm64-Release/ispc_texcomp.dll")
695     Ветка препроцессора — #else
696       Записывает в DLLPath значение FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Intel/ISPCTexComp/Win64-Release/ispc_texcomp.dll")
698   Ветка препроцессора — #elif PLATFORM_MAC
699     Записывает в DLLPath значение FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Intel/ISPCTexComp/Mac64-Release/libispc_texcomp.dylib")
700     Ветка препроцессора — #elif PLATFORM_LINUX
701       Записывает в DLLPath значение FPaths::EngineDir() / TEXT("Binaries/ThirdParty/Intel/ISPCTexComp/Linux64-Release/libispc_texcomp.so")
704 Если (DLLPath.Len() > 0)
706   Записывает в mDllHandle значение FPlatformProcess::GetDllHandle(*DLLPath)
707   Вызывает UE_CLOGF(mDllHandle == nullptr, LogTextureFormatIntelISPCTexComp, Error, "Unable to load %ls", *DLLPath)
709 Иначе
711   Вызывает UE_LOGF(LogTextureFormatIntelISPCTexComp, Error, "Platform does not have an ispc_texcomp DLL/library")
```

<a id="sym-968936"></a>

## FTextureFormatIntelISPCTexComp::AllowParallelBuild

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 716 · function

```
bool FTextureFormatIntelISPCTexComp::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 716–719

```
718 Возвращает true
```

<a id="sym-968937"></a>

## FTextureFormatIntelISPCTexComp::GetEncoderName

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 720 · function

```
FName FTextureFormatIntelISPCTexComp::GetEncoderName(FName Format) const
```

AST · строки 720–724

```
722 Объявляет — static const FName IntelName("IntelISPC");
723 Возвращает IntelName
```

<a id="sym-968938"></a>

## FTextureFormatIntelISPCTexComp::ExportGlobalFormatConfig

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 726 · function

```
FCbObject FTextureFormatIntelISPCTexComp::ExportGlobalFormatConfig(const FTextureBuildSettings & BuildSettings) const
```

AST · строки 726–733

```
728 Объявляет — FCbWriter Writer;
729 Вызывает Writer.BeginObject("TextureFormatIntelISPCTexCompSettings")
730 Вызывает Writer.AddInteger("DefaultASTCQualityBySize", GetDefaultCompressionBySizeValue(FCbObjectView()))
731 Вызывает Writer.EndObject()
732 Возвращает Writer.Save().AsObject()
```

<a id="sym-968939"></a>

## FTextureFormatIntelISPCTexComp::GetVersion

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 736 · function

```
uint16 FTextureFormatIntelISPCTexComp::GetVersion(FName Format,const FTextureBuildSettings * BuildSettings=nullptr) const
```

AST · строки 736–742

```
741 Возвращает BASE_ISPC_DX11_FORMAT_VERSION
```

<a id="sym-968940"></a>

## FTextureFormatIntelISPCTexComp::GetDerivedDataKeyString

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 744 · function

```
FString FTextureFormatIntelISPCTexComp::GetDerivedDataKeyString(const FTextureBuildSettings & InBuildSettings,int32 InMipCount,const FIntVector3 & InMip0Dimensions) const
```

AST · строки 744–750

```
747 Объявляет — EPixelFormat PixelFormat = GetPixelFormatForBuildSettings(InBuildSettings);
749 Возвращает FString::Printf(TEXT("ISPC_%d"), (int)PixelFormat)
```

<a id="sym-968941"></a>

## FTextureFormatIntelISPCTexComp::GetSupportedFormats

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 752 · function

```
void FTextureFormatIntelISPCTexComp::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 752–755

```
754 Вызывает OutFormats.Append(GSupportedTextureFormatNames, UE_ARRAY_COUNT(GSupportedTextureFormatNames))
```

<a id="sym-968942"></a>

## FTextureFormatIntelISPCTexComp::SetupScans

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 757 · function

```
void FTextureFormatIntelISPCTexComp::SetupScans(const FImage & InImage,int BlockWidth,int BlockHeight,FCompressedImage2D & OutCompressedImage,FMultithreadSettings & MultithreadSettings)
```

AST · строки 757–773

```
759 Объявляет — const int AlignedSizeX = AlignArbitrary(InImage.SizeX, BlockWidth);
760 Объявляет — const int AlignedSizeY = AlignArbitrary(InImage.SizeY, BlockHeight);
761 Объявляет — const int WidthInBlocks = AlignedSizeX / BlockWidth;
762 Объявляет — const int HeightInBlocks = AlignedSizeY / BlockHeight;
763 Объявляет — const int64 SizePerSlice = (int64)WidthInBlocks * HeightInBlocks * BLOCK_SIZE_IN_BYTES;
765 Вызывает OutCompressedImage.RawData.AddUninitialized(SizePerSlice * InImage.NumSlices)
766 Записывает в OutCompressedImage.SizeX значение InImage.SizeX
767 Записывает в OutCompressedImage.SizeY значение InImage.SizeY
771 Записывает в MultithreadSettings.iScansPerTask значение BlockHeight
772 Записывает в MultithreadSettings.iNumTasks значение FMath::Max((AlignedSizeY / MultithreadSettings.iScansPerTask) - 1, 0)
```

<a id="sym-968943"></a>

## FTextureFormatIntelISPCTexComp::PadImageToBlockSize

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 775 · function

```
void FTextureFormatIntelISPCTexComp::PadImageToBlockSize(FImage & InOutImage,int BlockWidth,int BlockHeight,int BytesPerPixel)
```

AST · строки 775–833

```
777 Объявляет — const int AlignedSizeX = AlignArbitrary(InOutImage.SizeX, BlockWidth);
778 Объявляет — const int AlignedSizeY = AlignArbitrary(InOutImage.SizeY, BlockHeight);
779 Объявляет — const int64 AlignedSliceSize = (int64)AlignedSizeX * AlignedSizeY * BytesPerPixel;
780 Объявляет — const int64 AlignedTotalSize = AlignedSliceSize * InOutImage.NumSlices;
781 Объявляет — const int64 OriginalSliceSize = (int64)InOutImage.SizeX * InOutImage.SizeY * BytesPerPixel;
784 Если (AlignedSizeX == InOutImage.SizeX && AlignedSizeY == InOutImage.SizeY)
786   Завершает вызов без значения
792 Объявляет — TArray64<uint8> TempBuffer;
793 Вызывает TempBuffer.SetNumUninitialized(AlignedTotalSize)
795 Объявляет — const int PaddingX = AlignedSizeX - InOutImage.SizeX;
796 Объявляет — const int PaddingY = AlignedSizeY - InOutImage.SizeY;
797 Объявляет — const int SrcStride = InOutImage.SizeX * BytesPerPixel;
798 Объявляет — const int DstStride = AlignedSizeX * BytesPerPixel;
800 Цикл — for (int SliceIndex = 0; SliceIndex < InOutImage.NumSlices; ++SliceIndex)
802   Объявляет — uint8* DstData = ((uint8*)TempBuffer.GetData()) + SliceIndex * AlignedSliceSize;
803   Объявляет — const uint8* SrcData = ((uint8*)InOutImage.RawData.GetData()) + SliceIndex * OriginalSliceSize;
806   Цикл — for (int Y = 0; Y < InOutImage.SizeY; ++Y)
808     Вызывает FMemory::Memcpy(DstData, SrcData, SrcStride)
809     Обновляет SrcData операцией += с SrcStride - BytesPerPixel
810     Обновляет DstData операцией += с SrcStride
811     Цикл — for (int PadX = 0; PadX < PaddingX; PadX++)
814       Вызывает FMemory::Memcpy(DstData, SrcData, BytesPerPixel)
815       Обновляет DstData операцией += с BytesPerPixel
817     Обновляет SrcData операцией += с BytesPerPixel
821   Записывает в SrcData значение DstData - DstStride
822   Цикл — for (int PadY = 0; PadY < PaddingY; PadY++)
824     Вызывает FMemory::Memcpy(DstData, SrcData, DstStride)
825     Обновляет DstData операцией += с DstStride
830 Записывает в InOutImage.RawData значение MoveTemp(TempBuffer)
831 Записывает в InOutImage.SizeX значение AlignedSizeX
832 Записывает в InOutImage.SizeY значение AlignedSizeY
```

<a id="sym-968944"></a>

## FTextureFormatIntelISPCTexComp::GetEncodedPixelFormat

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 835 · function

```
EPixelFormat FTextureFormatIntelISPCTexComp::GetEncodedPixelFormat(const FTextureBuildSettings & InBuildSettings,bool bInImageHasAlphaChannel) const
```

Возвращает результат GetPixelFormatForBuildSettings с аргументами InBuildSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–838

```
837 Возвращает GetPixelFormatForBuildSettings(InBuildSettings)
```

<a id="sym-968945"></a>

## FTextureFormatIntelISPCTexComp::GetPixelFormatForBuildSettings

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 840 · function

```
EPixelFormat FTextureFormatIntelISPCTexComp::GetPixelFormatForBuildSettings(const FTextureBuildSettings & BuildSettings) const
```

AST · строки 840–856

```
842 Если (BuildSettings.TextureFormatName == GTextureFormatNameBC6H)
844   Возвращает PF_BC6H
846 Иначе
846   Если (BuildSettings.TextureFormatName == GTextureFormatNameBC7)
848     Возвращает PF_BC7
850   Иначе
852     Объявляет — int _Width, _Height;
854     Возвращает GetASTCQualityFormat(_Width, _Height, BuildSettings)
```

<a id="sym-968946"></a>

## FTextureFormatIntelISPCTexComp::CompressImage

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 858 · function

```
bool FTextureFormatIntelISPCTexComp::CompressImage(const FImage & InImage,const FTextureBuildSettings & BuildSettings,const FIntVector3 & InMip0Dimensions,int32 InMip0NumSlicesNoDepth,int32 InMipIndex,int32 InMipCount,FStringView DebugTexturePathName,bool bImageHasAlphaChannel,FCompressedImage2D & OutCompressedImage) const
```

AST · строки 858–1068

```
870 Вызывает check(InImage.SizeX > 0)
871 Вызывает check(InImage.SizeY > 0)
872 Вызывает check(InImage.NumSlices > 0)
875 Вызывает UE_CALL_ONCE( const_cast<FTextureFormatIntelISPCTexComp *>(this)->LoadDLLOnce )
877 Объявляет — bool bCompressionSucceeded = false;
879 Объявляет — int BlockWidth = 0;
880 Объявляет — int BlockHeight = 0;
882 Объявляет — const bool bUseTasks = true;
883 Объявляет — FMultithreadSettings MultithreadSettings;
885 Объявляет — EPixelFormat CompressedPixelFormat = GetEncodedPixelFormat(BuildSettings, bImageHasAlphaChannel);
887 Если ( BuildSettings.TextureFormatName == GTextureFormatNameBC6H )
889   Объявляет — FImage Image;
890   Вызывает InImage.CopyTo(Image, ERawImageFormat::RGBA16F, EGammaSpace::Linear)
892   Вызывает FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H(Image)
894   Объявляет — bc6h_enc_settings settings;
895   Вызывает GetProfile_bc6h_basic(&settings)
897   Вызывает SetupScans(Image, 4, 4, OutCompressedImage, MultithreadSettings)
898   Вызывает PadImageToBlockSize(Image, 4, 4, 4*2)
899   Вызывает FMultithreadedCompression<bc6h_enc_settings>::Compress(MultithreadSettings, settings, Image, OutCompressedImage, &IntelBC6HCompressScans, bUseTasks)
901   Записывает в bCompressionSucceeded значение true
903 Иначе
903   Если ( BuildSettings.TextureFormatName == GTextureFormatNameBC7 )
905     Объявляет — FImage Image;
906     Вызывает InImage.CopyTo(Image, ERawImageFormat::BGRA8, BuildSettings.GetDestGammaSpace())
908     Объявляет — bc7_enc_settings settings;
909     Если ( bImageHasAlphaChannel )
911       Вызывает GetProfile_alpha_basic(&settings)
913     Иначе
915       Вызывает GetProfile_basic(&settings)
918     Вызывает SetupScans(Image, 4, 4, OutCompressedImage, MultithreadSettings)
919     Вызывает PadImageToBlockSize(Image, 4, 4, 4*1)
920     Вызывает FMultithreadedCompression<bc7_enc_settings>::Compress(MultithreadSettings, settings, Image, OutCompressedImage, &IntelBC7CompressScans, bUseTasks)
922     Записывает в bCompressionSucceeded значение true
924   Иначе
926     Объявляет — bool bIsNormalMap = (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalAG || BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalRG);
929     Объявляет — bool bHDRImage = BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGB_HDR;
930     Вызывает check( ! bHDRImage )
932     Вызывает GetASTCQualityFormat( BlockWidth, BlockHeight, BuildSettings )
934     Объявляет — FASTCEncoderSettings EncoderSettings;
935     Записывает в EncoderSettings.TextureFormatName значение BuildSettings.TextureFormatName
937     Если ( bIsNormalMap )
939       Вызывает check( BlockWidth == 6 && BlockHeight == 6 )
941       Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalAG)
943         Вызывает GetProfile_astc_alpha_fast(&EncoderSettings, BlockWidth, BlockHeight)
945       Иначе
945         Если (BuildSettings.TextureFormatName == GTextureFormatNameASTC_NormalRG)
947           Вызывает GetProfile_astc_fast(&EncoderSettings, BlockWidth, BlockHeight)
949         Иначе
951           Вызывает checkNoEntry()
954       Если ( BuildSettings.bNormalizeNormals || BuildSettings.bUseNewMipFilter )
958         Записывает в EncoderSettings.bISPCTexcompNormalizeNormals значение false
960       Иначе
965         Записывает в EncoderSettings.bISPCTexcompNormalizeNormals значение true
968     Иначе
970       Если ( BuildSettings.TextureFormatName == GTextureFormatNameASTC_RGB || !bImageHasAlphaChannel )
975         Записывает в EncoderSettings.TextureFormatName значение GTextureFormatNameASTC_RGB
977         Вызывает GetProfile_astc_fast(&EncoderSettings, BlockWidth, BlockHeight)
979       Иначе
981         Записывает в EncoderSettings.TextureFormatName значение GTextureFormatNameASTC_RGBA
983         Вызывает GetProfile_astc_alpha_fast(&EncoderSettings, BlockWidth, BlockHeight)
988     Вызывает check(EncoderSettings.block_width!=0)
990     Объявляет — FImage Image;
991     Вызывает InImage.CopyTo(Image, ERawImageFormat::BGRA8, BuildSettings.GetDestGammaSpace())
993     Вызывает SetupScans(Image, EncoderSettings.block_width, EncoderSettings.block_height, OutCompressedImage, MultithreadSettings)
994     Вызывает PadImageToBlockSize(Image, EncoderSettings.block_width, EncoderSettings.block_height, 4 * 1)
996     Ветка препроцессора — #if DEBUG_SAVE_INTERMEDIATE_IMAGES
1000       Объявляет — static FString DebugDumpFilter(TEXT("*"));
1003       Объявляет — bool SaveInputOutput = false;
1004       Если ( ! DebugDumpFilter.IsEmpty() )
1006         Записывает в SaveInputOutput значение FWildcardString::IsMatchSubstring(*DebugDumpFilter, DebugTexturePathName.GetData(), DebugTexturePathName.GetData() + DebugTexturePathName.Len(), ESearchCase::IgnoreCase)
1009       Объявляет — FString DebugDumpFileNameBase;
1010       Если (SaveInputOutput)
1012         Объявляет — FString FileName = FString::Printf(TEXT("%.*s_%dx%d_%s_%dx%d"), DebugTexturePathName.Len(), DebugTexturePathName.GetData(), Image.SizeX, Image.SizeY, *BuildSettings.TextureFormatName.ToString(), BlockWidth,BlockHeight);
1016         Записывает в FileName значение FPaths::MakeValidFileName(FileName, TEXT('_'))
1018         Записывает в FileName значение FPaths::ProjectSavedDir() + TEXT("ISPCDebugImages/") + FileName
1021         Если ( FileName.Len() >= 256 )
1023           Записывает в FileName значение FileName.Right(255)
1026         Записывает в DebugDumpFileNameBase значение FileName
1029       Если (SaveInputOutput)
1031         Объявляет — const FString FileName = FString::Printf(TEXT("%s-in.bmp"), *DebugDumpFileNameBase );
1032         Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*FileName);
1033         Вызывает SaveImageAsBMP(*FileWriter, Image.RawData.GetData(), 4, Image.SizeX, Image.SizeY)
1034         Операция — delete FileWriter
1038     Вызывает FMultithreadedCompression<FASTCEncoderSettings>::Compress(MultithreadSettings, EncoderSettings, Image, OutCompressedImage, &IntelASTCCompressScans, bUseTasks)
1040     Записывает в bCompressionSucceeded значение true
1042     Ветка препроцессора — #if DEBUG_SAVE_INTERMEDIATE_IMAGES
1044       Если (SaveInputOutput)
1046         Объявляет — const FString FileName = FString::Printf(TEXT("%s-in-swiz.bmp"), *DebugDumpFileNameBase );
1047         Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*FileName);
1048         Вызывает SaveImageAsBMP(*FileWriter, Image.RawData.GetData(), 4, Image.SizeX, Image.SizeY)
1049         Операция — delete FileWriter
1053       Если (SaveInputOutput)
1055         Объявляет — const FString FileName = FString::Printf(TEXT("%s-out.astc"), *DebugDumpFileNameBase );
1056         Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*FileName);
1057         Вызывает SaveImageAsASTC(*FileWriter, OutCompressedImage.RawData.GetData(), OutCompressedImage.SizeX, OutCompressedImage.SizeY, EncoderSettings.block_width, EncoderSettings.block_height)
1058         Операция — delete FileWriter
1063 Записывает в OutCompressedImage.PixelFormat значение CompressedPixelFormat
1064 Записывает в OutCompressedImage.SizeX значение InImage.SizeX
1065 Записывает в OutCompressedImage.SizeY значение InImage.SizeY
1066 Записывает в OutCompressedImage.NumSlicesWithDepth значение InImage.NumSlices
1067 Возвращает bCompressionSucceeded
```

<a id="sym-968947"></a>

## FTextureFormatIntelISPCTexCompModule::FTextureFormatIntelISPCTexCompModule

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 1079 · function

```
FTextureFormatIntelISPCTexCompModule::FTextureFormatIntelISPCTexCompModule()
```

AST · строки 1079–1081

```
1080 Пустое тело функции.
```

<a id="sym-968948"></a>

## FTextureFormatIntelISPCTexCompModule::~FTextureFormatIntelISPCTexCompModule

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 1083 · function

```
FTextureFormatIntelISPCTexCompModule::~FTextureFormatIntelISPCTexCompModule()
```

AST · строки 1083–1090

```
1085 Если ( Singleton )
1087   Операция — delete Singleton
1088   Записывает в Singleton значение nullptr
```

<a id="sym-968949"></a>

## FTextureFormatIntelISPCTexCompModule::CanCallGetTextureFormats

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 1092 · function

```
bool FTextureFormatIntelISPCTexCompModule::CanCallGetTextureFormats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1092–1092

```
1092 Возвращает false
```

<a id="sym-968950"></a>

## FTextureFormatIntelISPCTexCompModule::GetTextureFormat

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 1094 · function

```
ITextureFormat * FTextureFormatIntelISPCTexCompModule::GetTextureFormat()
```

AST · строки 1094–1101

```
1096 Если (!Singleton)
1098   Записывает в Singleton значение new FTextureFormatIntelISPCTexComp()
1100 Возвращает Singleton
```

<a id="sym-968951"></a>

## IMPLEMENT_MODULE

Source/Developer/TextureFormatIntelISPCTexComp/Private/TextureFormatIntelISPCTexComp.cpp, строка 1106 · prototype

```
IMPLEMENT_MODULE(FTextureFormatIntelISPCTexCompModule,TextureFormatIntelISPCTexComp)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-968952"></a>

## OodleTex_Plugins_SetAllocators

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 578 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugins_SetAllocators(t_fp_OodleTex_Plugin_MallocAligned * fp_OodleMallocAligned,t_fp_OodleTex_Plugin_Free * fp_OodleFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-968953"></a>

## OodleTex_Plugins_SetJobSystem

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 642 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugins_SetJobSystem(t_fp_OodleTex_Plugin_RunJob * fp_RunJob,t_fp_OodleTex_Plugin_WaitJob * fp_WaitJob)
```

Реализация для этой записи пока не установлена.

<a id="sym-968954"></a>

## OodleTex_Plugins_SetJobSystemAndCount

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 651 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugins_SetJobSystemAndCount(t_fp_OodleTex_Plugin_RunJob * fp_RunJob,t_fp_OodleTex_Plugin_WaitJob * fp_WaitJob,int target_parallelism)
```

Реализация для этой записи пока не установлена.

<a id="sym-968955"></a>

## OodleTex_Plugins_SetPrintf

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 703 · prototype

```
OOFUNC1 t_fp_OodleTex_Plugin_Printf * OOFUNC2 OodleTex_Plugins_SetPrintf(t_fp_OodleTex_Plugin_Printf * fp_rrRawPrintf)
```

Реализация для этой записи пока не установлена.

<a id="sym-968956"></a>

## OodleTex_Plugins_SetAssertion

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 738 · prototype

```
OOFUNC1 t_fp_OodleTex_Plugin_DisplayAssertion * OOFUNC2 OodleTex_Plugins_SetAssertion(t_fp_OodleTex_Plugin_DisplayAssertion * fp_rrDisplayAssertion)
```

Реализация для этой записи пока не установлена.

<a id="sym-968957"></a>

## OodleTex_Plugin_MallocAligned_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 757 · prototype

```
OOFUNC1 void * OOFUNC2 OodleTex_Plugin_MallocAligned_Default(OO_SINTa size,OO_S32 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-968958"></a>

## OodleTex_Plugin_Free_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 758 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_Free_Default(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968959"></a>

## OodleTex_Plugin_Printf_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 759 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_Printf_Default(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-968960"></a>

## OodleTex_Plugin_Printf_Verbose

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 760 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_Printf_Verbose(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-968961"></a>

## OodleTex_Plugin_DisplayAssertion_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 761 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleTex_Plugin_DisplayAssertion_Default(const char * file,const int line,const char * function,const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-968962"></a>

## OodleTex_Plugin_RunJob_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 762 · prototype

```
OOFUNC1 OO_U64 OOFUNC2 OodleTex_Plugin_RunJob_Default(t_fp_Oodle_Job * fp_job,void * job_data,OO_U64 * dependencies,int num_dependencies,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968963"></a>

## OodleTex_Plugin_WaitJob_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 763 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_WaitJob_Default(OO_U64 job_handle,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968964"></a>

## OodleTex_LogVersion

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 769 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_LogVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-968965"></a>

## OodleTex_Err_GetName

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 778 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleTex_Err_GetName(OodleTex_Err error)
```

Реализация для этой записи пока не установлена.

<a id="sym-968966"></a>

## OodleTex_PixelFormat_GetName

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 782 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleTex_PixelFormat_GetName(OodleTex_PixelFormat pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-968967"></a>

## OodleTex_BC_GetName

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 786 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleTex_BC_GetName(OodleTex_BC bcn)
```

Реализация для этой записи пока не установлена.

<a id="sym-968968"></a>

## OodleTex_RDO_UniversalTiling_GetName

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 790 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleTex_RDO_UniversalTiling_GetName(OodleTex_RDO_UniversalTiling tiling)
```

Реализация для этой записи пока не установлена.

<a id="sym-968969"></a>

## OodleTex_BC_BytesPerBlock

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 794 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleTex_BC_BytesPerBlock(OodleTex_BC bcn)
```

Реализация для этой записи пока не установлена.

<a id="sym-968970"></a>

## OodleTex_PixelFormat_BytesPerPixel

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 803 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleTex_PixelFormat_BytesPerPixel(OodleTex_PixelFormat pf)
```

Реализация для этой записи пока не установлена.

<a id="sym-968971"></a>

## OodleTex_BC_GetNaturalDecodeFormat

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 811 · prototype

```
OOFUNC1 OodleTex_PixelFormat OOFUNC2 OodleTex_BC_GetNaturalDecodeFormat(OodleTex_BC bcn)
```

Реализация для этой записи пока не установлена.

<a id="sym-968972"></a>

## OodleTex_EncodeBCN_LinearSurfaces

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 819 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_EncodeBCN_LinearSurfaces(OodleTex_BC to_bcn,void * to_bcn_blocks,OO_SINTa num_blocks,const OodleTex_Surface * from_surfaces,OO_SINTa num_from_surfaces,OodleTex_PixelFormat from_format,const OodleTex_Layout * layout,OodleTex_EncodeEffortLevel level,OodleTex_BCNFlags flags,int num_job_threads,void * jobify_user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968973"></a>

## OodleTex_EncodeBCN_Blocks

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 859 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_EncodeBCN_Blocks(OodleTex_BC to_bcn,void * to_bcn_blocks,OO_SINTa num_blocks,const void * from_pixel_blocks,OodleTex_PixelFormat from_format,OodleTex_EncodeEffortLevel level,OodleTex_BCNFlags flags,int num_job_threads,void * jobify_user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968974"></a>

## OodleTex_EncodeBCN_RDO

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 897 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_EncodeBCN_RDO(OodleTex_BC to_bcn,void * to_bcn_blocks,OO_SINTa num_blocks,const OodleTex_Surface * from_surfaces,OO_SINTa num_from_surfaces,OodleTex_PixelFormat from_format,const OodleTex_Layout * layout,int rdo_lagrange_lambda,OodleTex_BCNFlags flags,OodleTex_RDO_ErrorMetric rdo_metric,int num_job_threads,void * jobify_user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968975"></a>

## OodleTex_EncodeBCN_RDO_Ex

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 960 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_EncodeBCN_RDO_Ex(OodleTex_BC to_bcn,void * to_bcn_blocks,OO_SINTa num_blocks,const OodleTex_Surface * from_surfaces,OO_SINTa num_from_surfaces,OodleTex_PixelFormat from_format,const OodleTex_Layout * layout,int rdo_lagrange_lambda,const OodleTex_RDO_Options * options,int num_job_threads,void * jobify_user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968976"></a>

## OodleTex_DecodeBCN_Blocks

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1017 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_DecodeBCN_Blocks(void * to_pixel_blocks,OodleTex_PixelFormat to_format,OO_SINTa num_blocks,OodleTex_BC from_bcn,const void * from_bcn_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-968977"></a>

## OodleTex_DecodeBCN_Blocks_Ex

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1042 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_DecodeBCN_Blocks_Ex(void * to_pixel_blocks,OodleTex_PixelFormat to_format,OO_SINTa num_blocks,OodleTex_BC from_bcn,const void * from_bcn_blocks,OodleTex_BCNDecodeFlags flags)
```

Комментарий исходника

```
Decode Block Compressed surface to pixels in 4x4 block order.

$:to_pixel_blocks   memory to write output pixels to 
$:to_format         format of pixels in _to_pixel_blocks_
$:num_blocks        number of blocks to process
$:from_bcn          Block Compressed texture format contained in _from_bcn_blocks_
$:from_bcn_blocks   array of BCN blocks to read
$:return            $OodleTex_Err indicating the error condition, or $OodleTex_Err_OK on success.

Decodes _num_blocks_ BCN blocks and writes them to _to_pixel_blocks_ in 4x4 block order.

_to_format_ may be $OodleTex_BC_GetNaturalDecodeFormat or any other.

Decoding of BC1-5 is only specified within error bounds, not precisely.  We decode to a compromise
approximation in between AMD, Apple, Intel and NVidia GPU hardware.  The approximation is also within
the allowed tolerances of the D3D12 reference specification.  This behavior has changed in Oodle 2.9.5,
see $OodleTex_About_BCNDecoding for details.

See also $OodleTex_DecodeBCN_LinearSurfaces.
```

<a id="sym-968978"></a>

## OodleTex_DecodeBCN_LinearSurfaces

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1059 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_DecodeBCN_LinearSurfaces(OodleTex_Surface * to_surfaces,OO_SINTa num_to_surfaces,OodleTex_PixelFormat to_format,OodleTex_BC from_bcn,const void * from_bcn_blocks,OO_SINTa num_blocks,const OodleTex_Layout * layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-968979"></a>

## OodleTex_DecodeBCN_LinearSurfaces_Ex

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1096 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_DecodeBCN_LinearSurfaces_Ex(OodleTex_Surface * to_surfaces,OO_SINTa num_to_surfaces,OodleTex_PixelFormat to_format,OodleTex_BC from_bcn,const void * from_bcn_blocks,OO_SINTa num_blocks,const OodleTex_Layout * layout,OodleTex_BCNDecodeFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-968980"></a>

## OodleTex_BC7Prep_MinEncodeOutputSize

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1140 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleTex_BC7Prep_MinEncodeOutputSize(OO_SINTa nblocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-968981"></a>

## OodleTex_BC7Prep_MinEncodeScratchSize

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1145 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleTex_BC7Prep_MinEncodeScratchSize(OO_SINTa nblocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-968982"></a>

## OodleTex_BC7Prep_Encode

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1150 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleTex_BC7Prep_Encode(OodleTexRT_BC7PrepHeader * out_header,void * output_buf,OO_SINTa output_size,const void * input_bc7,OO_SINTa num_blocks,void * scratch_buf,OO_SINTa scratch_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-968983"></a>

## OodleTex_Layout_Create

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1180 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_Layout_Create(OodleTex_BC bcn_format,const OodleTex_Surface * surfaces,int num_surfaces,OodleTex_Layout ** out_layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-968984"></a>

## OodleTex_Layout_Destroy

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1225 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Layout_Destroy(OodleTex_Layout * layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-968985"></a>

## OodleTex_Layout_GenerateBlockIDs

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1229 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_Layout_GenerateBlockIDs(const OodleTex_Layout * layout,int surface_index,void * block_ids,OO_SINTa block_id_row_stride_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-968986"></a>

## OodleTex_Layout_SetBlockLayout

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1258 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_Layout_SetBlockLayout(OodleTex_Layout * layout,const void * reordered_block_ids,OO_SINTa num_reordered_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-968987"></a>

## OodleTex_Layout_CopyBCNToLinear

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1299 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_Layout_CopyBCNToLinear(OodleTex_BC bcn,OodleTex_Surface * to_surfaces,OO_SINTa num_to_surfaces,const void * from_bcn_blocks,OO_SINTa num_blocks,const OodleTex_Layout * layout)
```

Реализация для этой записи пока не установлена.

<a id="sym-968988"></a>

## OodleTex_RMSE_Normalized_BCNAware

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1330 · prototype

```
OOFUNC1 OO_F32 OOFUNC2 OodleTex_RMSE_Normalized_BCNAware(OodleTex_BC was_bcn,const OodleTex_Surface * surf1,OodleTex_PixelFormat format1,const OodleTex_Surface * surf2,OodleTex_PixelFormat format2)
```

Реализация для этой записи пока не установлена.

<a id="sym-968989"></a>

## OodleTex_BlitNormalized

Source/Developer/TextureFormatOodle/Sdks/2.9.10/include/oodle2tex.h, строка 1398 · prototype

```
OOFUNC1 OodleTex_Err OOFUNC2 OodleTex_BlitNormalized(OodleTex_Surface * to_surf,OodleTex_PixelFormat to_format,const OodleTex_Surface * from_surf,OodleTex_PixelFormat from_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-968990"></a>

## OodleTex_Plugins_SetAllocators

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 578 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugins_SetAllocators(t_fp_OodleTex_Plugin_MallocAligned * fp_OodleMallocAligned,t_fp_OodleTex_Plugin_Free * fp_OodleFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-968991"></a>

## OodleTex_Plugins_SetJobSystem

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 642 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugins_SetJobSystem(t_fp_OodleTex_Plugin_RunJob * fp_RunJob,t_fp_OodleTex_Plugin_WaitJob * fp_WaitJob)
```

Реализация для этой записи пока не установлена.

<a id="sym-968992"></a>

## OodleTex_Plugins_SetJobSystemAndCount

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 651 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugins_SetJobSystemAndCount(t_fp_OodleTex_Plugin_RunJob * fp_RunJob,t_fp_OodleTex_Plugin_WaitJob * fp_WaitJob,int target_parallelism)
```

Реализация для этой записи пока не установлена.

<a id="sym-968993"></a>

## OodleTex_Plugins_SetPrintf

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 703 · prototype

```
OOFUNC1 t_fp_OodleTex_Plugin_Printf * OOFUNC2 OodleTex_Plugins_SetPrintf(t_fp_OodleTex_Plugin_Printf * fp_rrRawPrintf)
```

Реализация для этой записи пока не установлена.

<a id="sym-968994"></a>

## OodleTex_Plugins_SetAssertion

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 738 · prototype

```
OOFUNC1 t_fp_OodleTex_Plugin_DisplayAssertion * OOFUNC2 OodleTex_Plugins_SetAssertion(t_fp_OodleTex_Plugin_DisplayAssertion * fp_rrDisplayAssertion)
```

Реализация для этой записи пока не установлена.

<a id="sym-968995"></a>

## OodleTex_Plugin_MallocAligned_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 757 · prototype

```
OOFUNC1 void * OOFUNC2 OodleTex_Plugin_MallocAligned_Default(OO_SINTa size,OO_S32 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-968996"></a>

## OodleTex_Plugin_Free_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 758 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_Free_Default(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-968997"></a>

## OodleTex_Plugin_Printf_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 759 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_Printf_Default(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-968998"></a>

## OodleTex_Plugin_Printf_Verbose

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 760 · prototype

```
OOFUNC1 void OOFUNC2 OodleTex_Plugin_Printf_Verbose(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-968999"></a>

## OodleTex_Plugin_DisplayAssertion_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 761 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleTex_Plugin_DisplayAssertion_Default(const char * file,const int line,const char * function,const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-969000"></a>

## OodleTex_Plugin_RunJob_Default

Source/Developer/TextureFormatOodle/Sdks/2.9.11/include/oodle2tex.h, строка 762 · prototype

```
OOFUNC1 OO_U64 OOFUNC2 OodleTex_Plugin_RunJob_Default(t_fp_Oodle_Job * fp_job,void * job_data,OO_U64 * dependencies,int num_dependencies,void * user_ptr)
```

Реализация для этой записи пока не установлена.

