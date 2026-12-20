# Записи 935001–936000

[По модулям](README.md) · [Предыдущий том](symbols-0935.md) · [Следующий том](symbols-0937.md)

<a id="sym-935001"></a>

## IAssetTypeActions::HasActions

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 52 · function

```
bool IAssetTypeActions::HasActions(const TArray<UObject * > & InObjects) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-935002"></a>

## IAssetTypeActions::GetActions

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 55 · function

```
void IAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,class FMenuBuilder & MenuBuilder)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-935003"></a>

## IAssetTypeActions::GetActions

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 58 · function

```
void IAssetTypeActions::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-935004"></a>

## IAssetTypeActions::ShouldFindEditorForAsset

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 61 · prototype

```
bool IAssetTypeActions::ShouldFindEditorForAsset() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935005"></a>

## IAssetTypeActions::OpenAssetEditor

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 64 · prototype

```
void IAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935006"></a>

## IAssetTypeActions::OpenAssetEditor

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 67 · prototype

```
void IAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,const EAssetTypeActivationOpenedMethod OpenedMethod,TSharedPtr<IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935007"></a>

## IAssetTypeActions::AssetsActivatedOverride

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 70 · prototype

```
bool IAssetTypeActions::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935008"></a>

## IAssetTypeActions::CanRename

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 73 · prototype

```
bool IAssetTypeActions::CanRename(const FAssetData & InAsset,FText * OutErrorMsg) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935009"></a>

## IAssetTypeActions::CanDuplicate

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 76 · prototype

```
bool IAssetTypeActions::CanDuplicate(const FAssetData & InAsset,FText * OutErrorMsg) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935010"></a>

## IAssetTypeActions::GetValidAssetsForPreviewOrEdit

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 79 · prototype

```
TArray<FAssetData> IAssetTypeActions::GetValidAssetsForPreviewOrEdit(TArrayView<const FAssetData> InAssetDatas,bool bIsPreview)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935011"></a>

## IAssetTypeActions::CanFilter

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 82 · prototype

```
bool IAssetTypeActions::CanFilter()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935012"></a>

## IAssetTypeActions::GetFilterName

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 85 · prototype

```
FName IAssetTypeActions::GetFilterName() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935013"></a>

## IAssetTypeActions::CanLocalize

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 88 · prototype

```
bool IAssetTypeActions::CanLocalize() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935014"></a>

## IAssetTypeActions::CanMerge

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 91 · prototype

```
bool IAssetTypeActions::CanMerge() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935015"></a>

## IAssetTypeActions::Merge

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 94 · prototype

```
void IAssetTypeActions::Merge(UObject * InObject)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935016"></a>

## IAssetTypeActions::Merge

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 97 · prototype

```
void IAssetTypeActions::Merge(UObject * BaseAsset,UObject * RemoteAsset,UObject * LocalAsset,const FOnMergeResolved & ResolutionCallback)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935017"></a>

## IAssetTypeActions::GetCategories

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 100 · prototype

```
uint32 IAssetTypeActions::GetCategories()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935018"></a>

## IAssetTypeActions::GetObjectDisplayName

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 103 · prototype

```
FString IAssetTypeActions::GetObjectDisplayName(UObject * Object) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935019"></a>

## IAssetTypeActions::GetSubMenus

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 106 · prototype

```
const TArray<FText> & IAssetTypeActions::GetSubMenus() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935020"></a>

## IAssetTypeActions::ShouldForceWorldCentric

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 109 · prototype

```
bool IAssetTypeActions::ShouldForceWorldCentric()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935021"></a>

## IAssetTypeActions::PerformAssetDiff

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 112 · prototype

```
void IAssetTypeActions::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935022"></a>

## IAssetTypeActions::GetThumbnailInfo

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 115 · prototype

```
class:UThumbnailInfo * IAssetTypeActions::GetThumbnailInfo(UObject * Asset) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935023"></a>

## IAssetTypeActions::GetDefaultThumbnailPrimitiveType

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 119 · prototype

```
EThumbnailPrimType IAssetTypeActions::GetDefaultThumbnailPrimitiveType(UObject * Asset) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935024"></a>

## IAssetTypeActions::GetThumbnailOverlay

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 123 · prototype

```
TSharedPtr<class SWidget> IAssetTypeActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935025"></a>

## IAssetTypeActions::GetAssetDescription

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 126 · prototype

```
FText IAssetTypeActions::GetAssetDescription(const FAssetData & AssetData) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935026"></a>

## IAssetTypeActions::IsImportedAsset

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 129 · prototype

```
bool IAssetTypeActions::IsImportedAsset() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935027"></a>

## IAssetTypeActions::GetResolvedSourceFilePaths

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 132 · prototype

```
void IAssetTypeActions::GetResolvedSourceFilePaths(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFilePaths) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935028"></a>

## IAssetTypeActions::GetSourceFileLabels

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 135 · prototype

```
void IAssetTypeActions::GetSourceFileLabels(const TArray<UObject * > & TypeAssets,TArray<FString> & OutSourceFileLabels) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935029"></a>

## IAssetTypeActions::BuildBackendFilter

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 138 · prototype

```
void IAssetTypeActions::BuildBackendFilter(struct FARFilter & InFilter)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935030"></a>

## IAssetTypeActions::GetDisplayNameFromAssetData

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 141 · prototype

```
FText IAssetTypeActions::GetDisplayNameFromAssetData(const FAssetData & AssetData) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935031"></a>

## IAssetTypeActions::SetSupported

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 145 · function

```
void IAssetTypeActions::SetSupported(bool bInSupported)
```

AST · строки 145–145

```
145 Вызывает ensureMsgf(false, TEXT("Deprecated"))
```

<a id="sym-935032"></a>

## IAssetTypeActions::IsSupported

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 149 · function

```
bool IAssetTypeActions::IsSupported() const
```

AST · строки 149–149

```
149 Вызывает ensureMsgf(false, TEXT("Deprecated"))
149 Возвращает true
```

<a id="sym-935033"></a>

## IAssetTypeActions::GetClassPathName

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 153 · prototype

```
FTopLevelAssetPath IAssetTypeActions::GetClassPathName() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935034"></a>

## IAssetTypeActions::SupportsOpenedMethod

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 156 · prototype

```
bool IAssetTypeActions::SupportsOpenedMethod(const EAssetTypeActivationOpenedMethod OpenedMethod) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935035"></a>

## IAssetTypeActions::GetThumbnailBrush

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 159 · prototype

```
const FSlateBrush * IAssetTypeActions::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935036"></a>

## IAssetTypeActions::GetIconBrush

Source/Developer/AssetTools/Public/IAssetTypeActions.h, строка 162 · prototype

```
const FSlateBrush * IAssetTypeActions::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935037"></a>

## IClassTypeActions::~IClassTypeActions

Source/Developer/AssetTools/Public/IClassTypeActions.h, строка 13 · prototype

```
IClassTypeActions::~IClassTypeActions()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935038"></a>

## IClassTypeActions::GetSupportedClass

Source/Developer/AssetTools/Public/IClassTypeActions.h, строка 16 · prototype

```
UClass * IClassTypeActions::GetSupportedClass() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935039"></a>

## IClassTypeActions::GetThumbnailOverlay

Source/Developer/AssetTools/Public/IClassTypeActions.h, строка 19 · prototype

```
TSharedPtr<class SWidget> IClassTypeActions::GetThumbnailOverlay(const struct FAssetData & AssetData) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935040"></a>

## ILocalizedAssetTools::CanLocalize

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 46 · prototype

```
bool ILocalizedAssetTools::CanLocalize(const UClass * Class) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935041"></a>

## ILocalizedAssetTools::GetLocalizedVariantsOnDisk

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 49 · prototype

```
ELocalizedAssetsOnDiskResult ILocalizedAssetTools::GetLocalizedVariantsOnDisk(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySource,TArray<FName> * OutPackagesNotFound=nullptr) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935042"></a>

## ILocalizedAssetTools::GetLocalizedVariantsInRevisionControl

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 52 · prototype

```
ELocalizedAssetsInSCCResult ILocalizedAssetTools::GetLocalizedVariantsInRevisionControl(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySource,TArray<FName> * OutPackagesNotFound=nullptr) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935043"></a>

## ILocalizedAssetTools::GetLocalizedVariants

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 55 · prototype

```
ELocalizedAssetsResult ILocalizedAssetTools::GetLocalizedVariants(const TArray<FName> & InPackages,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySourceOnDisk,bool bAlsoCheckInRevisionControl,TMap<FName,TArray<FName>> & OutLocalizedVariantsBySourceInRevisionControl,TArray<FName> * OutPackagesNotFound=nullptr) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935044"></a>

## ILocalizedAssetTools::OpenRevisionControlRequiredDialog

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 58 · prototype

```
void ILocalizedAssetTools::OpenRevisionControlRequiredDialog() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935045"></a>

## ILocalizedAssetTools::OpenFilesInRevisionControlRequiredDialog

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 61 · prototype

```
void ILocalizedAssetTools::OpenFilesInRevisionControlRequiredDialog(const TArray<FText> & FileList) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935046"></a>

## ILocalizedAssetTools::OpenLocalizedVariantsListMessageDialog

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 64 · prototype

```
void ILocalizedAssetTools::OpenLocalizedVariantsListMessageDialog(const FText & Header,const FText & Message,const TArray<FText> & FileList) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935047"></a>

## ILocalizedAssetTools::OpenIncludeLocalizedVariantsListDialog

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 67 · prototype

```
ELocalizedVariantsInclusion ILocalizedAssetTools::OpenIncludeLocalizedVariantsListDialog(const TArray<FText> & FileList,ELocalizedVariantsInclusion RecommendedBehavior=ELocalizedVariantsInclusion::Include,bool bAllowOperationCanceling=true,ELocalizedVariantsInclusion UnattendedDefaultBehavior=ELocalizedVariantsInclusion::Exclude) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935048"></a>

## ILocalizedAssetTools::GetFilesNeedToBeOnDiskWarningText

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 70 · prototype

```
const FText & ILocalizedAssetTools::GetFilesNeedToBeOnDiskWarningText() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935049"></a>

## ILocalizedAssetTools::GetRevisionControlIsNotAvailableWarningText

Source/Developer/AssetTools/Public/ILocalizedAssetTools.h, строка 73 · prototype

```
const FText & ILocalizedAssetTools::GetRevisionControlIsNotAvailableWarningText() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935050"></a>

## UE::AssetTools::FPackageMigrationContext::GetCurrentStep

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 26 · prototype

```
UE_API EPackageMigrationStep UE::AssetTools::FPackageMigrationContext::GetCurrentStep() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934482)

<a id="sym-935051"></a>

## UE::AssetTools::FPackageMigrationContext::AddSucessfullMigrationMessage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 29 · prototype

```
UE_API void UE::AssetTools::FPackageMigrationContext::AddSucessfullMigrationMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0935.md#sym-934483)

Комментарий исходника

```
Notify the user that files where migrated. It should tell the user what was migrated and where it is in the destination.
```

<a id="sym-935052"></a>

## UE::AssetTools::FPackageMigrationContext::AddWarningMigrationMessage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 32 · prototype

```
UE_API void UE::AssetTools::FPackageMigrationContext::AddWarningMigrationMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0935.md#sym-934484)

Комментарий исходника

```
Notify the user that some asset may require some extra work to fully migrate
```

<a id="sym-935053"></a>

## UE::AssetTools::FPackageMigrationContext::AddErrorMigrationMessage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 35 · prototype

```
UE_API void UE::AssetTools::FPackageMigrationContext::AddErrorMigrationMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0935.md#sym-934485)

Комментарий исходника

```
Notify the user that some asset couldn't be migrated
```

<a id="sym-935054"></a>

## UE::AssetTools::FPackageMigrationContext::GetDestinationMountPoint

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 38 · prototype

```
UE_API const FScopedMountPoint & UE::AssetTools::FPackageMigrationContext::GetDestinationMountPoint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-935055"></a>

## UE::AssetTools::FPackageMigrationContext::GetMigrationPackagesData

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 42 · prototype

```
UE_API const TArray<FMigrationPackageData> & UE::AssetTools::FPackageMigrationContext::GetMigrationPackagesData() const
```

Комментарий исходника

```
Return the data associated to a package that is migrated
```

<a id="sym-935056"></a>

## UE::AssetTools::FPackageMigrationContext::GetMovedOutOfTheWayPackages

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 45 · prototype

```
UE_API const TArray<UPackage * > & UE::AssetTools::FPackageMigrationContext::GetMovedOutOfTheWayPackages() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934488)

Комментарий исходника

```
Return the array of non instanced package where moved because they were in the way of the migration
```

<a id="sym-935057"></a>

## UE::AssetTools::FPackageMigrationContext::GetExcludedDependencies

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 48 · prototype

```
UE_API const TArray<FString> & UE::AssetTools::FPackageMigrationContext::GetExcludedDependencies() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934489)

Комментарий исходника

```
Return the array of package dependencies that where not migrated because there where excluded by some automated filters
```

<a id="sym-935058"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 80 · prototype

```
UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint()
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-935059"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 81 · prototype

```
UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint(const FScopedMountPoint &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-935060"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::operator =

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 82 · prototype

```
FScopedMountPoint & UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::operator =(const FScopedMountPoint &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-935061"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 84 · prototype

```
UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint(FScopedMountPoint &&)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935062"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::operator =

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 85 · prototype

```
FScopedMountPoint & UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::operator =(FScopedMountPoint &&)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-935063"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetRootPath

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 87 · prototype

```
UE_API const FString & UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetRootPath() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934494)

<a id="sym-935064"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetContentPath

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 88 · prototype

```
UE_API const FString & UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetContentPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-935065"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetMigratedPackageFilename

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 90 · prototype

```
UE_API FString UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetMigratedPackageFilename(const FString & LongPackageName,const FStringView & InExtension) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934495)

<a id="sym-935066"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetNewPackageNameForMigration

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 93 · prototype

```
UE_API FString UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::GetNewPackageNameForMigration(const FString & LongPackageName) const
```

[Разбор связанной реализации](symbols-0935.md#sym-934496)

Комментарий исходника

```
Get name of package when moved under the destination mount point
```

<a id="sym-935067"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 100 · prototype

```
UE_API UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::FScopedMountPoint(FString && InRootPath,FString && InContentPath)
```

[Разбор связанной реализации](symbols-0935.md#sym-934497)

<a id="sym-935068"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::~FScopedMountPoint

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 101 · prototype

```
UE_API UE::AssetTools::FPackageMigrationContext::FScopedMountPoint::~FScopedMountPoint()
```

[Разбор связанной реализации](symbols-0935.md#sym-934498)

<a id="sym-935069"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackageName

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 111 · prototype

```
UE_API const FString & UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackageName() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934501)

<a id="sym-935070"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetOriginalPackageName

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 112 · prototype

```
UE_API const FString & UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetOriginalPackageName() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934502)

<a id="sym-935071"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetDestinationFilename

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 113 · prototype

```
UE_API const FString & UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetDestinationFilename() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934503)

<a id="sym-935072"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 115 · prototype

```
UE_API UPackage * UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::GetInstancedPackage() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934504)

<a id="sym-935073"></a>

## UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::FMigrationPackageData

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 123 · prototype

```
UE_API UE::AssetTools::FPackageMigrationContext::FMigrationPackageData::FMigrationPackageData(const FString & InInstancedPackageName,const FString & InOriginalPackageName,const FString & InDestinationFilename)
```

[Разбор связанной реализации](symbols-0935.md#sym-934505)

<a id="sym-935074"></a>

## UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 137 · prototype

```
UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext(const FPackageMigrationContext &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-935075"></a>

## UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 138 · prototype

```
UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext(FPackageMigrationContext &&)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-935076"></a>

## UE::AssetTools::FPackageMigrationContext::operator =

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 139 · prototype

```
FPackageMigrationContext UE::AssetTools::FPackageMigrationContext::operator =(const FPackageMigrationContext &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-935077"></a>

## UE::AssetTools::FPackageMigrationContext::operator =

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 140 · prototype

```
FPackageMigrationContext UE::AssetTools::FPackageMigrationContext::operator =(FPackageMigrationContext &&)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-935078"></a>

## UE::AssetTools::FPackageMigrationContext::AddReferencedObjects

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 143 · prototype

```
UE_API void UE::AssetTools::FPackageMigrationContext::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0935.md#sym-934492)

<a id="sym-935079"></a>

## UE::AssetTools::FPackageMigrationContext::GetReferencerName

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 145 · prototype

```
UE_API FString UE::AssetTools::FPackageMigrationContext::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0935.md#sym-934493)

<a id="sym-935080"></a>

## UE::AssetTools::FPackageMigrationContext::MoveInTheWayPackage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 153 · prototype

```
UE_API void UE::AssetTools::FPackageMigrationContext::MoveInTheWayPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-0935.md#sym-934490)

Комментарий исходника

```
Move a package out of the way for the duration of the migration
```

<a id="sym-935081"></a>

## UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 155 · prototype

```
UE_API UE::AssetTools::FPackageMigrationContext::FPackageMigrationContext(FScopedMountPoint && InMountPoint)
```

[Разбор связанной реализации](symbols-0935.md#sym-934491)

<a id="sym-935082"></a>

## UE::AssetTools::FPackageMigrationContext::~FPackageMigrationContext

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 157 · prototype

```
UE::AssetTools::FPackageMigrationContext::~FPackageMigrationContext()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935083"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::FScopedTemporalyMovedPackage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 163 · prototype

```
UE_API UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::FScopedTemporalyMovedPackage(UPackage * InPackageToMove)
```

[Разбор связанной реализации](symbols-0935.md#sym-934499)

<a id="sym-935084"></a>

## UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::~FScopedTemporalyMovedPackage

Source/Developer/AssetTools/Public/PackageMigrationContext.h, строка 165 · prototype

```
UE_API UE::AssetTools::FPackageMigrationContext::FScopedTemporalyMovedPackage::~FScopedTemporalyMovedPackage()
```

[Разбор связанной реализации](symbols-0935.md#sym-934500)

<a id="sym-935085"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAudioFormatADPCM,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-935086"></a>

## __anoncc0ac0a40111::GenerateWaveFile

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 33 · function

```
void __anoncc0ac0a40111::GenerateWaveFile(RiffDataChunk (& RiffDataChunks)[N],TArray<uint8> & CompressedDataStore)
```

AST · строки 33–67

```
36 Объявляет — uint32 RiffDataSize = sizeof(uint32);
39 Цикл — for (uint32 Scan = 0; Scan < N; ++Scan)
41   Объявляет — const RiffDataChunk& Chunk = RiffDataChunks[Scan];
42   Обновляет RiffDataSize операцией += с (sizeof(Chunk.ID) + sizeof(Chunk.DataSize) + Chunk.DataSize)
46 Объявляет — uint32 OutputDataSize = RiffDataSize + sizeof(uint32) + sizeof(uint32);
48 Вызывает CompressedDataStore.Empty(OutputDataSize)
49 Объявляет — FMemoryWriter CompressedData(CompressedDataStore);
51 Объявляет — uint32 rID = UE_MAKEFOURCC('R','I','F','F');
52 Вызывает CompressedData.Serialize(&rID, sizeof(rID))
53 Вызывает CompressedData.Serialize(&RiffDataSize, sizeof(RiffDataSize))
55 Записывает в rID значение UE_MAKEFOURCC('W','A','V','E')
56 Вызывает CompressedData.Serialize(&rID, sizeof(rID))
59 Цикл — for (uint32 Scan = 0; Scan < N; ++Scan)
61   Объявляет — RiffDataChunk& Chunk = RiffDataChunks[Scan];
63   Вызывает CompressedData.Serialize(&Chunk.ID, sizeof(Chunk.ID))
64   Вызывает CompressedData.Serialize(&Chunk.DataSize, sizeof(Chunk.DataSize))
65   Вызывает CompressedData.Serialize(Chunk.Data, Chunk.DataSize)
```

<a id="sym-935087"></a>

## __anoncc0ac0a40111::SignExtend

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 70 · function

```
T __anoncc0ac0a40111::SignExtend(const T ValueToExtend)
```

AST · строки 70–74

```
72 Объявляет — struct { T ExtendedValue:B; } SignExtender;
73 Возвращает SignExtender.ExtendedValue = ValueToExtend
```

<a id="sym-935088"></a>

## __anoncc0ac0a40111::ReadFromByteStream

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 77 · function

```
T __anoncc0ac0a40111::ReadFromByteStream(const uint8 * ByteStream,int32 & ReadIndex,bool bLittleEndian=true)
```

AST с фрагментами · строки 77–105

```
79 Объявляет — T ValueRaw = 0;
81 Если (bLittleEndian)
83   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
84     Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex) #else
86       Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex)
86         Операция — 
89   Обновляет ValueRaw операцией |= с ByteStream[ReadIndex++] << 8 * ByteIndex
92 Иначе
94   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
95     Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex) #else
97       Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex)
97         Операция — 
100   Обновляет ValueRaw операцией |= с ByteStream[ReadIndex++] << 8 * ByteIndex
104 Возвращает ValueRaw
```

<a id="sym-935089"></a>

## __anoncc0ac0a40111::WriteToByteStream

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 108 · function

```
void __anoncc0ac0a40111::WriteToByteStream(T Value,uint8 * ByteStream,int32 & WriteIndex,bool bLittleEndian=true)
```

AST с фрагментами · строки 108–132

```
110 Если (bLittleEndian)
112   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
113     Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex) #else
115       Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex)
115         Операция — 
118   Записывает в ByteStream[WriteIndex++] значение (Value >> (8 * ByteIndex)) & 0xFF
121 Иначе
123   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
124     Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex) #else
126       Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex)
126         Операция — 
129   Записывает в ByteStream[WriteIndex++] значение (Value >> (8 * ByteIndex)) & 0xFF
```

<a id="sym-935090"></a>

## __anoncc0ac0a40111::ReadFromArray

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 135 · function

```
T __anoncc0ac0a40111::ReadFromArray(const T * ElementArray,int32 & ReadIndex,int32 NumElements,int32 IndexStride=1)
```

AST · строки 135–146

```
137 Объявляет — T OutputValue = 0;
139 Если (ReadIndex >= 0 && ReadIndex < NumElements)
141   Записывает в OutputValue значение ElementArray[ReadIndex]
142   Обновляет ReadIndex операцией += с IndexStride
145 Возвращает OutputValue
```

<a id="sym-935091"></a>

## LPCM::Encode

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 151 · function

```
void LPCM::Encode(const TArray<uint8> & InputPCMData,TArray<uint8> & CompressedDataStore,const FSoundQualityInfo & QualityInfo)
```

AST · строки 151–172

```
153 Объявляет — WaveFormatHeader Format;
154 Записывает в Format.nChannels значение static_cast<uint16>(QualityInfo.NumChannels)
155 Записывает в Format.nSamplesPerSec значение QualityInfo.SampleRate
156 Записывает в Format.nBlockAlign значение static_cast<uint16>(Format.nChannels * sizeof(int16))
157 Записывает в Format.nAvgBytesPerSec значение Format.nBlockAlign * QualityInfo.SampleRate
158 Записывает в Format.wBitsPerSample значение 16
159 Записывает в Format.wFormatTag значение WAVE_FORMAT_LPCM
160 Записывает в Format.cbSize значение 0
162 Объявляет — RiffDataChunk RiffDataChunks[2];
163 Записывает в RiffDataChunks[0].ID значение UE_MAKEFOURCC('f','m','t',' ')
164 Записывает в RiffDataChunks[0].DataSize значение sizeof(Format)
165 Записывает в RiffDataChunks[0].Data значение reinterpret_cast<uint8*>(&Format)
167 Записывает в RiffDataChunks[1].ID значение UE_MAKEFOURCC('d','a','t','a')
168 Записывает в RiffDataChunks[1].DataSize значение InputPCMData.Num()
169 Записывает в RiffDataChunks[1].Data значение const_cast<uint8*>(InputPCMData.GetData())
171 Вызывает GenerateWaveFile(RiffDataChunks, CompressedDataStore)
```

<a id="sym-935092"></a>

## ADPCM::GetAdaptationTable

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 178 · function

```
void ADPCM::GetAdaptationTable(T (& OutAdaptationTable)[NUM_ADAPTATION_TABLE])
```

AST · строки 178–188

```
181 Объявляет — static T AdaptationTable[] = { 230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230 };
187 Вызывает FMemory::Memcpy(&OutAdaptationTable, AdaptationTable, sizeof(AdaptationTable))
```

<a id="sym-935093"></a>

## ADPCM::FAdaptationContext::FAdaptationContext

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 204 · function

```
ADPCM::FAdaptationContext::FAdaptationContext()
```

AST · строки 204–213

```
204 Инициализирует — : AdaptationDelta(0), Coefficient1(0), Coefficient2(0), Sample1(0), Sample2(0)
211 Вызывает GetAdaptationTable(AdaptationTable)
212 Вызывает GetAdaptationCoefficients(AdaptationCoefficient1, AdaptationCoefficient2)
```

<a id="sym-935094"></a>

## ADPCM::EncodeNibble

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 219 · function

```
uint8 ADPCM::EncodeNibble(FAdaptationContext & Context,int16 NextSample)
```

AST · строки 219–239

```
221 Объявляет — int32 PredictedSample = (Context.Sample1 * Context.Coefficient1 + Context.Sample2 * Context.Coefficient2) / 256;
222 Объявляет — int32 ErrorDelta = (NextSample - PredictedSample) / Context.AdaptationDelta;
223 Записывает в ErrorDelta значение FMath::Clamp(ErrorDelta, -8, 7)
226 Обновляет PredictedSample операцией += с (Context.AdaptationDelta * ErrorDelta)
227 Записывает в PredictedSample значение FMath::Clamp(PredictedSample, -32768, 32767)
229 Объявляет — int8 SmallDelta = static_cast<int8>(ErrorDelta);
230 Объявляет — uint8 EncodedNibble = reinterpret_cast<uint8&>(SmallDelta) & 0x0F;
233 Записывает в Context.Sample2 значение Context.Sample1
234 Записывает в Context.Sample1 значение static_cast<int16>(PredictedSample)
235 Записывает в Context.AdaptationDelta значение (Context.AdaptationDelta * Context.AdaptationTable[EncodedNibble]) / 256
236 Записывает в Context.AdaptationDelta значение FMath::Max(Context.AdaptationDelta, 16)
238 Возвращает EncodedNibble
```

<a id="sym-935095"></a>

## ADPCM::EncodeBlock

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 241 · function

```
int32 ADPCM::EncodeBlock(const int16 * InputPCMSamples,int32 SampleStride,int32 NumSamples,int32 BlockSize,uint8 * EncodedADPCMData)
```

AST · строки 241–274

```
243 Объявляет — FAdaptationContext Context;
244 Объявляет — int32 ReadIndex = 0;
245 Объявляет — int32 WriteIndex = 0;
248 Объявляет — uint8 CoefficientIndex = 0;
249 Записывает в Context.AdaptationDelta значение Context.AdaptationTable[0]
251 Записывает в Context.Sample2 значение ReadFromArray<int16>(InputPCMSamples, ReadIndex, NumSamples, SampleStride)
252 Записывает в Context.Sample1 значение ReadFromArray<int16>(InputPCMSamples, ReadIndex, NumSamples, SampleStride)
253 Записывает в Context.Coefficient1 значение Context.AdaptationCoefficient1[CoefficientIndex]
254 Записывает в Context.Coefficient2 значение Context.AdaptationCoefficient2[CoefficientIndex]
261 Вызывает WriteToByteStream<uint8>(CoefficientIndex, EncodedADPCMData, WriteIndex)
262 Вызывает WriteToByteStream<int16>(Context.AdaptationDelta, EncodedADPCMData, WriteIndex)
263 Вызывает WriteToByteStream<int16>(Context.Sample1, EncodedADPCMData, WriteIndex)
264 Вызывает WriteToByteStream<int16>(Context.Sample2, EncodedADPCMData, WriteIndex)
267 Цикл с условием — while (WriteIndex < BlockSize)
269   Записывает в EncodedADPCMData[WriteIndex] значение EncodeNibble(Context, ReadFromArray<int16>(InputPCMSamples, ReadIndex, NumSamples, SampleStride)) << 4
270   Обновляет EncodedADPCMData[WriteIndex++] операцией |= с EncodeNibble(Context, ReadFromArray<int16>(InputPCMSamples, ReadIndex, NumSamples, SampleStride))
273 Возвращает WriteIndex
```

<a id="sym-935096"></a>

## ADPCM::Encode

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 276 · function

```
void ADPCM::Encode(const TArray<uint8> & InputPCMData,TArray<uint8> & CompressedDataStore,const FSoundQualityInfo & QualityInfo)
```

AST · строки 276–340

```
278 Объявляет — const int32 SourceSampleStride = QualityInfo.NumChannels;
281 Объявляет — const int32 SourceNumSamples = QualityInfo.SampleDataSize / 2;
282 Объявляет — const int32 SourceNumSamplesPerChannel = SourceNumSamples / QualityInfo.NumChannels;
285 Объявляет — const int32 CompressedNumSamplesPerByte = 2;
286 Объявляет — const int32 PreambleSamples = 2;
287 Объявляет — const int32 BlockSize = 512;
288 Объявляет — const int32 PreambleSize = 2 * PreambleSamples + 3;
289 Объявляет — const int32 CompressedSamplesPerBlock = (BlockSize - PreambleSize) * CompressedNumSamplesPerByte + PreambleSamples;
290 Объявляет — int32 NumBlocksPerChannel = (SourceNumSamplesPerChannel + CompressedSamplesPerBlock - 1) / CompressedSamplesPerBlock;
292 Объявляет — const uint32 EncodedADPCMDataSize = NumBlocksPerChannel * BlockSize * QualityInfo.NumChannels;
293 Объявляет — uint8* EncodedADPCMData = static_cast<uint8*>(FMemory::Malloc(EncodedADPCMDataSize));
294 Вызывает FMemory::Memzero(EncodedADPCMData, EncodedADPCMDataSize)
296 Объявляет — const int16* InputPCMSamples = reinterpret_cast<const int16*>(InputPCMData.GetData());
297 Объявляет — uint8* EncodedADPCMChannelData = EncodedADPCMData;
300 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < QualityInfo.NumChannels; ++ChannelIndex)
302   Объявляет — const int16* ChannelPCMSamples = InputPCMSamples + ChannelIndex;
303   Объявляет — int32 SourceSampleOffset = 0;
304   Объявляет — int32 DestDataOffset = 0;
306   Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocksPerChannel; ++BlockIndex)
308     Вызывает EncodeBlock(ChannelPCMSamples + SourceSampleOffset, SourceSampleStride, SourceNumSamples - SourceSampleOffset, BlockSize, EncodedADPCMChannelData + DestDataOffset)
310     Обновляет SourceSampleOffset операцией += с CompressedSamplesPerBlock * SourceSampleStride
311     Обновляет DestDataOffset операцией += с BlockSize
314   Обновляет EncodedADPCMChannelData операцией += с DestDataOffset
317 Объявляет — ADPCMFormatHeader Format;
318 Записывает в Format.BaseFormat.nChannels значение static_cast<uint16>(QualityInfo.NumChannels)
319 Записывает в Format.BaseFormat.nSamplesPerSec значение QualityInfo.SampleRate
320 Записывает в Format.BaseFormat.nBlockAlign значение static_cast<uint16>(BlockSize)
321 Записывает в Format.BaseFormat.wBitsPerSample значение 4
322 Записывает в Format.BaseFormat.wFormatTag значение WAVE_FORMAT_ADPCM
323 Записывает в Format.wSamplesPerBlock значение static_cast<uint16>(CompressedSamplesPerBlock)
324 Записывает в Format.BaseFormat.nAvgBytesPerSec значение ((Format.BaseFormat.nSamplesPerSec / Format.wSamplesPerBlock) * Format.BaseFormat.nBlockAlign)
325 Записывает в Format.wNumCoef значение NUM_ADAPTATION_COEFF
326 Записывает в Format.SamplesPerChannel значение SourceNumSamplesPerChannel
327 Записывает в Format.BaseFormat.cbSize значение sizeof(Format) - sizeof(Format.BaseFormat)
329 Объявляет — RiffDataChunk RiffDataChunks[2];
330 Записывает в RiffDataChunks[0].ID значение UE_MAKEFOURCC('f','m','t',' ')
331 Записывает в RiffDataChunks[0].DataSize значение sizeof(Format)
332 Записывает в RiffDataChunks[0].Data значение reinterpret_cast<uint8*>(&Format)
334 Записывает в RiffDataChunks[1].ID значение UE_MAKEFOURCC('d','a','t','a')
335 Записывает в RiffDataChunks[1].DataSize значение EncodedADPCMDataSize
336 Записывает в RiffDataChunks[1].Data значение EncodedADPCMData
338 Вызывает GenerateWaveFile(RiffDataChunks, CompressedDataStore)
339 Вызывает FMemory::Free(EncodedADPCMData)
```

<a id="sym-935097"></a>

## ADPCM::Encode

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 342 · function

```
void ADPCM::Encode(const TArray<TArray<uint8>> & InputPCMData,TArray<uint8> & CompressedDataStore,const FSoundQualityInfo & QualityInfo)
```

AST · строки 342–411

```
344 Вызывает check(InputPCMData.Num() == QualityInfo.NumChannels)
346 Объявляет — const int32 SourceSampleStride = 1;
349 Объявляет — const int32 SourceNumSamplesPerChannel = (InputPCMData.Num() > 0) ? (InputPCMData[0].Num() / 2) : 0;
352 Объявляет — const int32 CompressedNumSamplesPerByte = 2;
353 Объявляет — const int32 PreambleSamples = 2;
354 Объявляет — const int32 BlockSize = 512;
355 Объявляет — const int32 PreambleSize = 2 * PreambleSamples + 3;
356 Объявляет — const int32 CompressedSamplesPerBlock = (BlockSize - PreambleSize) * CompressedNumSamplesPerByte + PreambleSamples;
357 Объявляет — int32 NumBlocksPerChannel = (SourceNumSamplesPerChannel + CompressedSamplesPerBlock - 1) / CompressedSamplesPerBlock;
359 Объявляет — const uint32 EncodedADPCMDataSize = NumBlocksPerChannel * BlockSize * QualityInfo.NumChannels;
360 Объявляет — uint8* EncodedADPCMData = static_cast<uint8*>(FMemory::Malloc(EncodedADPCMDataSize));
361 Вызывает FMemory::Memzero(EncodedADPCMData, EncodedADPCMDataSize)
363 Объявляет — uint8* EncodedADPCMChannelData = EncodedADPCMData;
366 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < QualityInfo.NumChannels; ++ChannelIndex)
368   Объявляет — const int16* ChannelPCMSamples = reinterpret_cast<const int16*>(InputPCMData[ChannelIndex].GetData());
370   Объявляет — int32 SourceSampleOffset = 0;
371   Объявляет — int32 DestDataOffset = 0;
373   Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocksPerChannel; ++BlockIndex)
375     Объявляет — const int16* InputPCMSampleOffset = ChannelPCMSamples + SourceSampleOffset;
376     Объявляет — const int32 NumBlockSamples = (SourceNumSamplesPerChannel * QualityInfo.NumChannels) - SourceSampleOffset;
377     Объявляет — uint8* NewlyEncodedADPCMData = EncodedADPCMChannelData + DestDataOffset;
379     Вызывает EncodeBlock(InputPCMSampleOffset, SourceSampleStride, NumBlockSamples, BlockSize, NewlyEncodedADPCMData)
381     Обновляет SourceSampleOffset операцией += с CompressedSamplesPerBlock * SourceSampleStride
382     Обновляет DestDataOffset операцией += с BlockSize
385   Обновляет EncodedADPCMChannelData операцией += с DestDataOffset
388 Объявляет — ADPCMFormatHeader Format;
389 Записывает в Format.BaseFormat.nChannels значение static_cast<uint16>(QualityInfo.NumChannels)
390 Записывает в Format.BaseFormat.nSamplesPerSec значение QualityInfo.SampleRate
391 Записывает в Format.BaseFormat.nBlockAlign значение static_cast<uint16>(BlockSize)
392 Записывает в Format.BaseFormat.wBitsPerSample значение 4
393 Записывает в Format.BaseFormat.wFormatTag значение WAVE_FORMAT_ADPCM
394 Записывает в Format.wSamplesPerBlock значение static_cast<uint16>(CompressedSamplesPerBlock)
395 Записывает в Format.BaseFormat.nAvgBytesPerSec значение ((Format.BaseFormat.nSamplesPerSec / Format.wSamplesPerBlock) * Format.BaseFormat.nBlockAlign)
396 Записывает в Format.wNumCoef значение NUM_ADAPTATION_COEFF
397 Записывает в Format.SamplesPerChannel значение SourceNumSamplesPerChannel
398 Записывает в Format.BaseFormat.cbSize значение sizeof(Format) - sizeof(Format.BaseFormat)
400 Объявляет — RiffDataChunk RiffDataChunks[2];
401 Записывает в RiffDataChunks[0].ID значение UE_MAKEFOURCC('f', 'm', 't', ' ')
402 Записывает в RiffDataChunks[0].DataSize значение sizeof(Format)
403 Записывает в RiffDataChunks[0].Data значение reinterpret_cast<uint8*>(&Format)
405 Записывает в RiffDataChunks[1].ID значение UE_MAKEFOURCC('d', 'a', 't', 'a')
406 Записывает в RiffDataChunks[1].DataSize значение EncodedADPCMDataSize
407 Записывает в RiffDataChunks[1].Data значение EncodedADPCMData
409 Вызывает GenerateWaveFile(RiffDataChunks, CompressedDataStore)
410 Вызывает FMemory::Free(EncodedADPCMData)
```

<a id="sym-935098"></a>

## FAudioFormatADPCM::InterleaveBuffers

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 423 · function

```
void FAudioFormatADPCM::InterleaveBuffers(const TArray<TArray<uint8>> & SrcBuffers,TArray<uint8> & InterleavedBuffer) const
```

AST · строки 423–444

```
425 Объявляет — int32 Channels = SrcBuffers.Num();
426 Объявляет — int32 Bytes = SrcBuffers[0].Num();
428 Вызывает InterleavedBuffer.Reserve(Bytes * Channels)
431 Объявляет — int32 CurrentByte = 0;
433 Цикл с условием — while (CurrentByte < Bytes)
435   Перебор — for (const TArray<uint8>& SrcBuffer : SrcBuffers)
438     Вызывает InterleavedBuffer.Push(SrcBuffer[CurrentByte])
439     Вызывает InterleavedBuffer.Push(SrcBuffer[CurrentByte + 1])
442   Обновляет CurrentByte операцией += с 2
```

<a id="sym-935099"></a>

## FAudioFormatADPCM::AllowParallelBuild

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 447 · function

```
bool FAudioFormatADPCM::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 447–450

```
449 Возвращает true
```

<a id="sym-935100"></a>

## FAudioFormatADPCM::GetVersion

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 452 · function

```
uint16 FAudioFormatADPCM::GetVersion(FName Format) const
```

AST · строки 452–456

```
454 Вызывает check(Format == Audio::NAME_ADPCM || Format == Audio::NAME_PCM)
455 Возвращает UE_AUDIO_ADPCM_VER
```

<a id="sym-935101"></a>

## FAudioFormatADPCM::GetSupportedFormats

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 459 · function

```
void FAudioFormatADPCM::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 459–463

```
461 Вызывает OutFormats.Add(Audio::NAME_ADPCM)
462 Вызывает OutFormats.Add(Audio::NAME_PCM)
```

<a id="sym-935102"></a>

## FAudioFormatADPCM::Cook

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 465 · function

```
bool FAudioFormatADPCM::Cook(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & CompressedDataStore) const
```

AST · строки 465–480

```
467 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatADPCM::Cook)
468 Вызывает check(Format == Audio::NAME_ADPCM || Format == Audio::NAME_PCM)
470 Если (QualityInfo.Quality == 100)
472   Вызывает LPCM::Encode(SrcBuffer, CompressedDataStore, QualityInfo)
474 Иначе
476   Вызывает ADPCM::Encode(SrcBuffer, CompressedDataStore, QualityInfo)
479 Возвращает CompressedDataStore.Num() > 0
```

<a id="sym-935103"></a>

## FAudioFormatADPCM::CookSurround

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 482 · function

```
bool FAudioFormatADPCM::CookSurround(FName Format,const TArray<TArray<uint8>> & SrcBuffers,FSoundQualityInfo & QualityInfo,TArray<uint8> & CompressedDataStore) const
```

AST · строки 482–508

```
484 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatADPCM::CookSurround)
487 Вызывает check(Format == Audio::NAME_ADPCM || Format == Audio::NAME_PCM)
489 Вызывает check(SrcBuffers.Num() > 1)
491 Вызывает check(SrcBuffers.Num() == QualityInfo.NumChannels)
493 Вызывает check((SrcBuffers[0].Num() % 1) == 0)
495 Если (QualityInfo.Quality == 100)
497   Объявляет — TArray<uint8> InterleavedSrc;
499   Вызывает InterleaveBuffers(SrcBuffers, InterleavedSrc)
500   Вызывает LPCM::Encode(InterleavedSrc, CompressedDataStore, QualityInfo)
502 Иначе
504   Вызывает ADPCM::Encode(SrcBuffers, CompressedDataStore, QualityInfo)
507 Возвращает true
```

<a id="sym-935104"></a>

## FAudioFormatADPCM::Recompress

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 510 · function

```
int32 FAudioFormatADPCM::Recompress(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

AST · строки 510–516

```
512 Вызывает check(Format == Audio::NAME_ADPCM || Format == Audio::NAME_PCM)
515 Возвращает 0
```

<a id="sym-935105"></a>

## FAudioFormatADPCM::GetMinimumSizeForInitialChunk

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 518 · function

```
int32 FAudioFormatADPCM::GetMinimumSizeForInitialChunk(FName Format,const TArray<uint8> & SrcBuffer) const
```

AST · строки 518–528

```
520 Объявляет — uint8 const* SrcData = SrcBuffer.GetData();
521 Объявляет — int32 SrcSize = SrcBuffer.Num();
522 Объявляет — uint32 BytesProcessed = 0;
524 Объявляет — FWaveModInfo WaveInfo;
525 Вызывает WaveInfo.ReadWaveInfo((uint8*)SrcData, SrcSize)
527 Возвращает WaveInfo.SampleDataStart - SrcData
```

<a id="sym-935106"></a>

## FAudioFormatADPCM::SplitDataForStreaming

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 530 · function

```
bool FAudioFormatADPCM::SplitDataForStreaming(const TArray<uint8> & SrcBuffer,TArray<TArray<uint8>> & OutBuffers,const int32 InitialMaxChunkSize,const int32 MaxChunkSize) const
```

AST · строки 530–633

```
532 Объявляет — uint8 const* SrcData = SrcBuffer.GetData();
533 Объявляет — int32 SrcSize = SrcBuffer.Num();
534 Объявляет — uint32 BytesProcessed = 0;
536 Объявляет — FWaveModInfo WaveInfo;
537 Вызывает WaveInfo.ReadWaveInfo((uint8*)SrcData, SrcSize)
549 Объявляет — const int32 NumChannels = *WaveInfo.pChannels;
551 Если (*WaveInfo.pFormatTag == WAVE_FORMAT_ADPCM)
553   Объявляет — int32 BlockSize = *WaveInfo.pBlockAlign;
554   Объявляет — const int32 NumBlocksPerChannel = (WaveInfo.SampleDataSize + BlockSize * NumChannels - 1) / (BlockSize * NumChannels);
557   Объявляет — int32 HeaderSize = WaveInfo.SampleDataStart - SrcData;
559   Вызывает check(InitialMaxChunkSize >= HeaderSize)
560   Вызывает AddNewChunk(OutBuffers, InitialMaxChunkSize)
561   Вызывает AddChunkData(OutBuffers, SrcData, HeaderSize)
562   Объявляет — int32 CurChunkDataSize = HeaderSize;
565   Объявляет — int32 ThisChunkMaxSize = InitialMaxChunkSize;
567   Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocksPerChannel; ++BlockIndex)
570     Если (CurChunkDataSize + NumChannels * BlockSize >= ThisChunkMaxSize)
573       Вызывает AddNewChunk(OutBuffers, MaxChunkSize)
574       Записывает в ThisChunkMaxSize значение MaxChunkSize
575       Записывает в CurChunkDataSize значение 0
579     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
582       Объявляет — const int32 Offset = (ChannelIndex * NumBlocksPerChannel + BlockIndex) * BlockSize;
582       Операция — ;
583       Объявляет — const uint8* DataPtr = WaveInfo.SampleDataStart + Offset;
584       Вызывает AddChunkData(OutBuffers, DataPtr, BlockSize)
585       Обновляет CurChunkDataSize операцией += с BlockSize
589 Иначе
589   Если (*WaveInfo.pFormatTag == WAVE_FORMAT_LPCM)
591     Объявляет — int32 FrameSize = sizeof(uint16) * NumChannels;
594     Вызывает AddNewChunk(OutBuffers, InitialMaxChunkSize)
597     Объявляет — int32 HeaderSize = WaveInfo.SampleDataStart - SrcData;
598     Вызывает check(InitialMaxChunkSize >= HeaderSize)
599     Вызывает AddChunkData(OutBuffers, SrcData, HeaderSize)
601     Обновляет SrcSize операцией -= с HeaderSize
602     Записывает в SrcData значение WaveInfo.SampleDataStart
604     Объявляет — int32 DataLeftInCurChunk = InitialMaxChunkSize - HeaderSize;
606     Цикл с условием — while (SrcSize > 0)
609       Записывает в DataLeftInCurChunk значение FMath::Min(DataLeftInCurChunk, SrcSize)
611       Объявляет — int32 NumFramesInNextChunk = DataLeftInCurChunk / FrameSize;
612       Объявляет — int32 SizeOfNewChunk = NumChannels * NumFramesInNextChunk * sizeof(uint16);
614       Вызывает AddChunkData(OutBuffers, SrcData, SizeOfNewChunk)
616       Обновляет SrcSize операцией -= с SizeOfNewChunk
617       Обновляет SrcData операцией += с SizeOfNewChunk
620       Если (SrcSize > 0)
622         Записывает в DataLeftInCurChunk значение MaxChunkSize
623         Вызывает AddNewChunk(OutBuffers, MaxChunkSize)
627   Иначе
629     Возвращает false
632 Возвращает true
```

<a id="sym-935107"></a>

## FAudioFormatADPCM::AddNewChunk

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 636 · function

```
void FAudioFormatADPCM::AddNewChunk(TArray<TArray<uint8>> & OutBuffers,int32 ChunkReserveSize) const
```

AST · строки 636–640

```
638 Объявляет — TArray<uint8>& NewBuffer = OutBuffers.AddDefaulted_GetRef();
639 Вызывает NewBuffer.Empty(ChunkReserveSize)
```

<a id="sym-935108"></a>

## FAudioFormatADPCM::AddChunkData

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 643 · function

```
void FAudioFormatADPCM::AddChunkData(TArray<TArray<uint8>> & OutBuffers,const uint8 * ChunkData,int32 ChunkDataSize) const
```

AST · строки 643–647

```
645 Объявляет — TArray<uint8>& TargetBuffer = OutBuffers[OutBuffers.Num() - 1];
646 Вызывает TargetBuffer.Append(ChunkData, ChunkDataSize)
```

<a id="sym-935109"></a>

## FAudioPlatformADPCMModule::~FAudioPlatformADPCMModule

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 660 · function

```
FAudioPlatformADPCMModule::~FAudioPlatformADPCMModule()
```

AST · строки 660–664

```
662 Операция — delete Singleton
663 Записывает в Singleton значение NULL
```

<a id="sym-935110"></a>

## FAudioPlatformADPCMModule::GetAudioFormat

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 665 · function

```
IAudioFormat * FAudioPlatformADPCMModule::GetAudioFormat()
```

AST · строки 665–673

```
667 Если (!Singleton)
670   Записывает в Singleton значение new FAudioFormatADPCM()
672 Возвращает Singleton
```

<a id="sym-935111"></a>

## IMPLEMENT_MODULE

Source/Developer/AudioFormatADPCM/Private/AudioFormatADPCM.cpp, строка 676 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformADPCMModule,AudioFormatADPCM)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935112"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAudioFormatBink,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-935113"></a>

## AudioFormatBinkPrivate::GetMaxFrameSizeSamples

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 18 · function

```
uint32 AudioFormatBinkPrivate::GetMaxFrameSizeSamples(const uint32 SampleRate)
```

AST · строки 18–32

```
20 Если (SampleRate >= 44100)
22   Возвращает 1920
24 Иначе
24   Если (SampleRate >= 22050)
26     Возвращает 960
28   Иначе
30     Возвращает 480
```

<a id="sym-935114"></a>

## AudioFormatBinkPrivate::GetCompressionLevelFromQualityIndex

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 34 · function

```
uint8 AudioFormatBinkPrivate::GetCompressionLevelFromQualityIndex(const int32 InQualityIndex)
```

AST · строки 34–49

```
37 Объявляет — static constexpr float BinkLowest = 4;
38 Объявляет — static constexpr float BinkHighest = 0;
41 Объявляет — static constexpr float QualityLowest = 1;
42 Объявляет — static constexpr float QualityHighest = 100;
45 Объявляет — const float BinkValue = FMath::GetMappedRangeValueClamped(FVector2D(QualityLowest, QualityHighest), FVector2D(BinkLowest + 1.f, BinkHighest), InQualityIndex);
48 Возвращает FMath::Clamp(FMath::FloorToInt(BinkValue), BinkHighest, BinkLowest)
```

<a id="sym-935115"></a>

## AudioFormatBinkPrivate::GetMaxSeekTableEntries

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 51 · function

```
uint16 AudioFormatBinkPrivate::GetMaxSeekTableEntries(const FSoundQualityInfo & InQualityInfo)
```

AST · строки 51–62

```
53 Объявляет — const uint64 DurationFrames = InQualityInfo.SampleDataSize / (InQualityInfo.NumChannels * sizeof(int16));
54 Объявляет — const uint64 MaxEntries = DurationFrames / GetMaxFrameSizeSamples(InQualityInfo.SampleRate);
56 Объявляет — static constexpr uint16 BinkDefault = 4096;
57 Объявляет — static constexpr uint16 BinkMax = TNumericLimits<uint16>::Max();
59 Объявляет — const uint64 Clamped = FMath::Clamp<uint64>(MaxEntries, BinkDefault, BinkMax);
61 Возвращает IntCastChecked<uint16>(Clamped)
```

<a id="sym-935116"></a>

## FAudioFormatBink::AllowParallelBuild

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 77 · function

```
bool FAudioFormatBink::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-935117"></a>

## FAudioFormatBink::GetVersion

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 82 · function

```
uint16 FAudioFormatBink::GetVersion(FName Format) const
```

AST · строки 82–86

```
84 Вызывает check(Format == NAME_BINKA)
85 Возвращает UE_AUDIO_BINK_VER
```

<a id="sym-935118"></a>

## FAudioFormatBink::GetSupportedFormats

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 88 · function

```
void FAudioFormatBink::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление OutFormats.Add с аргументами NAME_BINKA. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает OutFormats.Add(NAME_BINKA)
```

<a id="sym-935119"></a>

## FAudioFormatBink::BinkAlloc

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 93 · function

```
void * FAudioFormatBink::BinkAlloc(const size_t Bytes)
```

Возвращает результат FMemory::Malloc с аргументами Bytes, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FMemory::Malloc(Bytes, 16)
```

<a id="sym-935120"></a>

## FAudioFormatBink::BinkFree

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 97 · function

```
void FAudioFormatBink::BinkFree(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает FMemory::Free(Ptr)
```

<a id="sym-935121"></a>

## FAudioFormatBink::Cook

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 102 · function

```
bool FAudioFormatBink::Cook(FName InFormat,const TArray<uint8> & InSrcBuffer,FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutCompressedDataStore) const
```

AST с фрагментами · строки 102–141

```
104 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatBink::Cook)
105 Вызывает check(InFormat == NAME_BINKA)
107 Объявляет — const uint8 CompressionLevel = AudioFormatBinkPrivate::GetCompressionLevelFromQualityIndex(InQualityInfo.Quality);
110 Объявляет — const uint16 MaxSeektableSize = AudioFormatBinkPrivate::GetMaxSeekTableEntries(InQualityInfo);
112 Объявляет — void* CompressedData = 0;
113 Объявляет — uint32_t CompressedDataLen = 0;
114 Объявляет — uint8_t BinkCompressError = UECompressBinkAudio((void*)InSrcBuffer.GetData(), InSrcBuffer.Num(), InQualityInfo.SampleRate, InQualityInfo.NumChannels, CompressionLevel, 1, MaxSeektableSize, BinkAlloc, BinkFree, &CompressedData, &CompressedDataLen);
116 Объявляет — const TCHAR* CompressErrorStr = nullptr;
117 Выбор ветви — switch (BinkCompressError)
119   Ветка BINKA_COMPRESS_SUCCESS
119     Выходит из ближайшего цикла или switch — break;
120   Ветка BINKA_COMPRESS_ERROR_CHANS
120     Записывает в CompressErrorStr значение TEXT("Invalid channel count, max ")
120     Операция — BINKA_MAX_CHANS_STR
120     Выходит из ближайшего цикла или switch — break;
121   Ветка BINKA_COMPRESS_ERROR_SAMPLES
121     Записывает в CompressErrorStr значение TEXT("No sample data provided")
121     Выходит из ближайшего цикла или switch — break;
122   Ветка BINKA_COMPRESS_ERROR_RATE
122     Записывает в CompressErrorStr значение TEXT("Invalid sample rate provided, min ")
122     Объявляет — BINKA_MIN_RATE_STR TEXT(" max ")
122     Операция — BINKA_MAX_RATE_STR
122     Выходит из ближайшего цикла или switch — break;
123   Ветка BINKA_COMPRESS_ERROR_QUALITY
123     Записывает в CompressErrorStr значение TEXT("Invalid quality provided, valid is 0-9")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка BINKA_COMPRESS_ERROR_ALLOCATORS
124     Записывает в CompressErrorStr значение TEXT("No allocators provided!")
124     Выходит из ближайшего цикла или switch — break;
125   Ветка BINKA_COMPRESS_ERROR_OUTPUT
125     Записывает в CompressErrorStr значение TEXT("No output pointers provided!")
125     Выходит из ближайшего цикла или switch — break;
126   Ветка BINKA_COMPRESS_ERROR_SEEKTABLE
126     Записывает в CompressErrorStr значение TEXT("Invalid seektable size limit specified!")
126     Выходит из ближайшего цикла или switch — break;
127   Ветка BINKA_COMPRESS_ERROR_SIZE
127     Записывает в CompressErrorStr значение TEXT("Input file too big - can't fit offsets in seek table!")
127     Выходит из ближайшего цикла или switch — break;
130 Если (CompressErrorStr != nullptr)
132   Вызывает UE_LOGF(LogAudioFormatBink, Warning, "Failed to encode bink audio: %ls", CompressErrorStr)
133   Возвращает false
137 Вызывает OutCompressedDataStore.Empty()
138 Вызывает OutCompressedDataStore.Append((uint8*)CompressedData, CompressedDataLen)
139 Вызывает BinkFree(CompressedData)
140 Возвращает OutCompressedDataStore.Num() > 0
```

<a id="sym-935122"></a>

## FAudioFormatBink::CookSurround

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 143 · function

```
bool FAudioFormatBink::CookSurround(FName InFormat,const TArray<TArray<uint8>> & InSrcBuffers,FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutCompressedDataStore) const
```

AST · строки 143–168

```
145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatBink::CookSurround)
146 Вызывает check(InFormat == NAME_BINKA)
152 Объявляет — TArray<uint8> InterleavedSrcBuffers;
153 Вызывает InterleavedSrcBuffers.AddUninitialized(InSrcBuffers[0].Num() * InSrcBuffers.Num())
154 Объявляет — int16* Dest = (int16*)InterleavedSrcBuffers.GetData();
156 Объявляет — uint32 ChannelCount = InSrcBuffers.Num();
157 Объявляет — uint32 FrameCount = InSrcBuffers[0].Num() / sizeof(int16);
158 Цикл — for (uint32 FrameIndex = 0; FrameIndex < FrameCount; FrameIndex++)
160   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ChannelIndex++)
162     Объявляет — int16* Src = (int16*)InSrcBuffers[ChannelIndex].GetData();
163     Записывает в Dest[FrameIndex * ChannelCount + ChannelIndex] значение Src[FrameIndex]
167 Возвращает Cook(NAME_BINKA, InterleavedSrcBuffers, InQualityInfo, OutCompressedDataStore)
```

<a id="sym-935123"></a>

## FAudioFormatBink::Recompress

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 171 · function

```
int32 FAudioFormatBink::Recompress(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

AST · строки 171–174

```
173 Возвращает 0
```

<a id="sym-935124"></a>

## FAudioFormatBink::GetMinimumSizeForInitialChunk

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 176 · function

```
int32 FAudioFormatBink::GetMinimumSizeForInitialChunk(FName Format,const TArray<uint8> & SrcBuffer) const
```

AST · строки 176–187

```
179 Если (RequiresStreamingSeekTable())
181   Возвращает sizeof(BinkAudioFileHeader)
185 Объявляет — BinkAudioFileHeader const* Header = (BinkAudioFileHeader const*)SrcBuffer.GetData();
186 Возвращает sizeof(BinkAudioFileHeader) + Header->seek_table_entry_count * sizeof(uint16)
```

<a id="sym-935125"></a>

## FAudioFormatBink::SplitDataForStreaming

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 191 · function

```
bool FAudioFormatBink::SplitDataForStreaming(const TArray<uint8> & InSrcBuffer,TArray<TArray<uint8>> & OutBuffers,const int32 InMaxInitialChunkSize,const int32 InMaxChunkSize) const
```

AST · строки 191–266

```
194 Если (!ensure(RequiresStreamingSeekTable()==false))
196   Возвращает false
199 Объявляет — uint8 const* Source = InSrcBuffer.GetData();
200 Объявляет — uint32 SourceLen = InSrcBuffer.Num();
201 Объявляет — uint8 const* SourceEnd = Source + SourceLen;
203 Объявляет — uint8 const* ChunkStart = Source;
204 Объявляет — uint8 const* Current = Source;
206 Вызывает ensure(SourceLen > sizeof(BinkAudioFileHeader))
208 Объявляет — BinkAudioFileHeader const* Header = (BinkAudioFileHeader const*)Source;
209 Обновляет Current операцией += с sizeof(BinkAudioFileHeader)
211 Вызывает ensure(Header->tag == 'UEBA')
214 Обновляет Current операцией += с sizeof(uint16) * Header->seek_table_entry_count
217 Объявляет — uint16 CurrentFrameValue = *(uint16*)Current;
218 Вызывает ensure(BLOCK_HEADER_MAGIC == CurrentFrameValue)
220 Объявляет — int32 ChunkLimitBytes = InMaxInitialChunkSize;
221 Цикл — for (;;)
223   Если (Current >= SourceEnd)
226     Вызывает check(Current == SourceEnd)
227     Записывает в Current значение SourceEnd
228     Выходит из ближайшего цикла или switch — break;
232   Объявляет — uint32 BlockSize;
233   Если (BinkAudioBlockSize(Header->max_comp_space_needed, Current, (SourceEnd - Current), &BlockSize) == false)
237     Вызывает check(0)
238     Возвращает false
241   Если ((Current - ChunkStart) + BlockSize >= ChunkLimitBytes)
244     Объявляет — TArray<uint8> Chunk(ChunkStart, Current - ChunkStart);
245     Вызывает OutBuffers.Add(Chunk)
246     Записывает в ChunkStart значение Current
247     Записывает в ChunkLimitBytes значение InMaxChunkSize
250     Переходит к следующей итерации — continue;
253   Обновляет Current операцией += с BlockSize
257 Если (Current - ChunkStart)
260   Объявляет — TArray<uint8> Chunk(ChunkStart, Current - ChunkStart);
261   Вызывает OutBuffers.Add(Chunk)
262   Записывает в ChunkStart значение Current
265 Возвращает true
```

<a id="sym-935126"></a>

## FAudioFormatBink::StripSeek

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 268 · function

```
void FAudioFormatBink::StripSeek(TArray<uint8> & InOutBuffer)
```

AST · строки 268–289

```
270 Объявляет — void* CompressedData = InOutBuffer.GetData();
271 Объявляет — uint32_t CompressedDataLen = InOutBuffer.Num();
273 Вызывает check(CompressedDataLen > sizeof(BinkAudioFileHeader))
275 Объявляет — BinkAudioFileHeader* Header = (BinkAudioFileHeader*)CompressedData;
276 Объявляет — uint32 SeekTableBytes = Header->seek_table_entry_count * sizeof(uint16);
277 Вызывает check(CompressedDataLen > sizeof(BinkAudioFileHeader) + SeekTableBytes)
280 Записывает в Header->seek_table_entry_count значение 0
283 Объявляет — uint8* SeekTableStart = (uint8*)(Header + 1);
284 Вызывает FMemory::Memmove(SeekTableStart, SeekTableStart + SeekTableBytes, CompressedDataLen - SeekTableBytes - sizeof(BinkAudioFileHeader))
286 Обновляет CompressedDataLen операцией -= с SeekTableBytes
288 Вызывает InOutBuffer.SetNum(CompressedDataLen)
```

<a id="sym-935127"></a>

## FAudioFormatBink::RequiresStreamingSeekTable

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 291 · function

```
bool FAudioFormatBink::RequiresStreamingSeekTable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 291–294

```
293 Возвращает true
```

<a id="sym-935128"></a>

## FAudioFormatBink::ExtractSeekTableForStreaming

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 296 · function

```
bool FAudioFormatBink::ExtractSeekTableForStreaming(TArray<uint8> & InOutBuffer,IAudioFormat::FSeekTable & OutSeektable) const
```

AST · строки 296–342

```
299 Если (!ensure(RequiresStreamingSeekTable()))
301   Возвращает false
304 Объявляет — BinkAudioFileHeader const* Header = reinterpret_cast<BinkAudioFileHeader const*>(InOutBuffer.GetData());
305 Если (InOutBuffer.Num() < sizeof(BinkAudioFileHeader) || Header->tag != 'UEBA' || Header->seek_table_entry_count==0)
307   Возвращает false
312 Объявляет — static constexpr uint32 ActualAudioOffset = sizeof(BinkAudioFileHeader) + 0;
315 Объявляет — const uint16* EncodedSeekTable = reinterpret_cast<uint16*>(InOutBuffer.GetData() + sizeof(BinkAudioFileHeader));
316 Объявляет — uint32 CurrentSeekOffset = ActualAudioOffset;
317 Объявляет — uint32 CurrentTimeOffset = 0;
319 Объявляет — const int32 SamplesPerEntry = Header->blocks_per_seek_table_entry * AudioFormatBinkPrivate::GetMaxFrameSizeSamples(Header->rate);
320 Вызывает OutSeektable.Offsets.SetNum(Header->seek_table_entry_count)
321 Вызывает OutSeektable.Times.SetNum(Header->seek_table_entry_count)
323 Цикл — for (int32 i = 0; i < Header->seek_table_entry_count; ++i)
325   Записывает в OutSeektable.Times[i] значение CurrentTimeOffset
326   Записывает в OutSeektable.Offsets[i] значение CurrentSeekOffset
327   Обновляет CurrentSeekOffset операцией += с EncodedSeekTable[i]
328   Обновляет CurrentTimeOffset операцией += с SamplesPerEntry
333 Если (!ensure(InOutBuffer.Num() - OutSeektable.Offsets.Last() < 1024*1024))
335   Возвращает false
339 Вызывает StripSeek(InOutBuffer)
341 Возвращает true
```

<a id="sym-935129"></a>

## FAudioPlatformBinkModule::~FAudioPlatformBinkModule

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 351 · function

```
FAudioPlatformBinkModule::~FAudioPlatformBinkModule()
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-935130"></a>

## FAudioPlatformBinkModule::GetAudioFormat

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 353 · function

```
IAudioFormat * FAudioPlatformBinkModule::GetAudioFormat()
```

AST · строки 353–356

```
355 Возвращает BinkEncoder
```

<a id="sym-935131"></a>

## FAudioPlatformBinkModule::StartupModule

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 357 · function

```
void FAudioPlatformBinkModule::StartupModule()
```

AST · строки 357–360

```
359 Записывает в BinkEncoder значение new FAudioFormatBink()
```

<a id="sym-935132"></a>

## FAudioPlatformBinkModule::ShutdownModule

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 361 · function

```
void FAudioPlatformBinkModule::ShutdownModule()
```

AST · строки 361–365

```
363 Операция — delete BinkEncoder
364 Записывает в BinkEncoder значение nullptr
```

<a id="sym-935133"></a>

## IMPLEMENT_MODULE

Source/Developer/AudioFormatBink/Private/AudioFormatBink.cpp, строка 368 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformBinkModule,AudioFormatBink)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935134"></a>

## FAudioFormatOgg::AllowParallelBuild

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 38 · function

```
bool FAudioFormatOgg::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-935135"></a>

## FAudioFormatOgg::GetVersion

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 43 · function

```
uint16 FAudioFormatOgg::GetVersion(FName Format) const
```

AST · строки 43–47

```
45 Вызывает check(Format == NAME_OGG)
46 Возвращает UE_AUDIO_OGG_VER
```

<a id="sym-935136"></a>

## FAudioFormatOgg::GetSupportedFormats

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 50 · function

```
void FAudioFormatOgg::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление OutFormats.Add с аргументами NAME_OGG. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает OutFormats.Add(NAME_OGG)
```

<a id="sym-935137"></a>

## FAudioFormatOgg::Cook

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 55 · function

```
bool FAudioFormatOgg::Cook(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & CompressedDataStore) const
```

AST · строки 55–205

```
57 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatOgg::Cook)
58 Вызывает check(Format == NAME_OGG)
59 Ветка препроцессора — #if WITH_OGGVORBIS
62   Объявляет — short ReadBuffer[SAMPLES_TO_READ * SAMPLE_SIZE * 2];
64   Объявляет — ogg_stream_state os;
65   Объявляет — ogg_page og;
66   Объявляет — ogg_packet op;
67   Объявляет — vorbis_info vi;
68   Объявляет — vorbis_comment vc;
69   Объявляет — vorbis_dsp_state vd;
70   Объявляет — vorbis_block vb;
71   Объявляет — uint32 i;
72   Объявляет — bool eos;
75   Вызывает CompressedDataStore.Empty()
76   Объявляет — FMemoryWriter CompressedData( CompressedDataStore );
77   Объявляет — uint32 BufferOffset = 0;
79   Объявляет — float CompressionQuality = ( float )( QualityInfo.Quality * VORBIS_QUALITY_MODIFIER ) / 100.0f;
80   Записывает в CompressionQuality значение FMath::Clamp( CompressionQuality, -0.1f, 1.0f )
82   Вызывает vorbis_info_init( &vi )
84   Если ( vorbis_encode_init_vbr( &vi, QualityInfo.NumChannels, QualityInfo.SampleRate, CompressionQuality ) )
86     Возвращает false
90   Вызывает vorbis_comment_init( &vc )
91   Вызывает vorbis_comment_add_tag( &vc, "ENCODER", "UnrealEngine4" )
94   Вызывает vorbis_analysis_init( &vd, &vi )
95   Вызывает vorbis_block_init( &vd, &vb )
98   Вызывает ogg_stream_init( &os, 0 )
100   Объявляет — ogg_packet header;
101   Объявляет — ogg_packet header_comm;
102   Объявляет — ogg_packet header_code;
104   Вызывает vorbis_analysis_headerout( &vd, &vc, &header, &header_comm, &header_code)
105   Вызывает ogg_stream_packetin( &os, &header )
106   Вызывает ogg_stream_packetin( &os, &header_comm )
107   Вызывает ogg_stream_packetin( &os, &header_code )
110   Цикл с условием — while( true )
112     Объявляет — int result = ogg_stream_flush( &os, &og );
113     Если ( result == 0 )
115       Выходит из ближайшего цикла или switch — break;
118     Вызывает CompressedData.Serialize( og.header, og.header_len )
119     Вызывает CompressedData.Serialize( og.body, og.body_len )
122   Записывает в eos значение false
123   Цикл с условием — while( !eos )
126     Объявляет — uint32 BytesToRead = FMath::Min( SAMPLES_TO_READ * QualityInfo.NumChannels * SAMPLE_SIZE, QualityInfo.SampleDataSize - BufferOffset );
127     Вызывает FMemory::Memcpy( ReadBuffer, SrcBuffer.GetData() + BufferOffset, BytesToRead )
128     Обновляет BufferOffset операцией += с BytesToRead
130     Если ( BytesToRead == 0)
133       Вызывает vorbis_analysis_wrote( &vd, 0 )
135     Иначе
138       Объявляет — float **buffer = vorbis_analysis_buffer( &vd, SAMPLES_TO_READ );
140       Если ( QualityInfo.NumChannels == 1 )
142         Цикл — for( i = 0; i < BytesToRead / SAMPLE_SIZE; i++ )
144           Записывает в buffer[0][i] значение ( ReadBuffer[i] ) / 32768.0f
147       Иначе
149         Цикл — for( i = 0; i < BytesToRead / ( SAMPLE_SIZE * 2 ); i++ )
151           Записывает в buffer[0][i] значение ( ReadBuffer[i * 2] ) / 32768.0f
152           Записывает в buffer[1][i] значение ( ReadBuffer[i * 2 + 1] ) / 32768.0f
157       Вызывает vorbis_analysis_wrote( &vd, i )
161     Цикл с условием — while( vorbis_analysis_blockout( &vd, &vb ) == 1 )
164       Вызывает vorbis_analysis( &vb, NULL )
165       Вызывает vorbis_bitrate_addblock( &vb )
167       Цикл с условием — while( vorbis_bitrate_flushpacket( &vd, &op ) )
170         Вызывает ogg_stream_packetin( &os, &op )
173         Цикл с условием — while( !eos )
175           Объявляет — int result = ogg_stream_pageout( &os, &og );
176           Если ( result == 0 )
178             Выходит из ближайшего цикла или switch — break;
180           Вызывает CompressedData.Serialize( og.header, og.header_len )
181           Вызывает CompressedData.Serialize( og.body, og.body_len )
184           Если ( ogg_page_eos( &og ) )
186             Записывает в eos значение true
194   Вызывает ogg_stream_clear( &os )
195   Вызывает vorbis_block_clear( &vb )
196   Вызывает vorbis_dsp_clear( &vd )
197   Вызывает vorbis_comment_clear( &vc )
198   Вызывает vorbis_info_clear( &vi )
201   Возвращает CompressedDataStore.Num() > 0
202   Ветка препроцессора — #else
203     Возвращает false
```

<a id="sym-935138"></a>

## FAudioFormatOgg::CookSurround

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 207 · function

```
bool FAudioFormatOgg::CookSurround(FName Format,const TArray<TArray<uint8>> & SrcBuffers,FSoundQualityInfo & QualityInfo,TArray<uint8> & CompressedDataStore) const
```

AST · строки 207–371

```
209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatOgg::CookSurround)
210 Вызывает check(Format == NAME_OGG)
211 Ветка препроцессора — #if WITH_OGGVORBIS
214   Объявляет — ogg_stream_state os;
215   Объявляет — ogg_page og;
216   Объявляет — ogg_packet op;
217   Объявляет — vorbis_info vi;
218   Объявляет — vorbis_comment vc;
219   Объявляет — vorbis_dsp_state vd;
220   Объявляет — vorbis_block vb;
221   Объявляет — bool eos;
222   Объявляет — int j;
225   Вызывает CompressedDataStore.Empty()
226   Объявляет — FMemoryWriter CompressedData( CompressedDataStore );
227   Объявляет — uint32 BufferOffset = 0;
229   Объявляет — int32 Size = -1;
230   Цикл — for (int32 Index = 0; Index < SrcBuffers.Num(); Index++)
232     Если (!Index)
234       Записывает в Size значение SrcBuffers[Index].Num()
236     Иначе
238       Если (Size != SrcBuffers[Index].Num())
240         Возвращает false
244   Если (Size <= 0)
246     Возвращает false
250   Объявляет — float CompressionQuality = ( float )( QualityInfo.Quality * VORBIS_QUALITY_MODIFIER ) / 100.0f;
251   Записывает в CompressionQuality значение FMath::Clamp( CompressionQuality, 0.0f, 1.0f )
253   Вызывает vorbis_info_init( &vi )
255   Если ( vorbis_encode_init_vbr( &vi, SrcBuffers.Num(), QualityInfo.SampleRate, CompressionQuality ) )
257     Возвращает false
261   Вызывает vorbis_comment_init( &vc )
262   Вызывает vorbis_comment_add_tag( &vc, "ENCODER", "UnrealEngine4" )
265   Вызывает vorbis_analysis_init( &vd, &vi )
266   Вызывает vorbis_block_init( &vd, &vb )
269   Вызывает ogg_stream_init( &os, 0 )
271   Объявляет — ogg_packet header;
272   Объявляет — ogg_packet header_comm;
273   Объявляет — ogg_packet header_code;
275   Вызывает vorbis_analysis_headerout( &vd, &vc, &header, &header_comm, &header_code)
276   Вызывает ogg_stream_packetin( &os, &header )
277   Вызывает ogg_stream_packetin( &os, &header_comm )
278   Вызывает ogg_stream_packetin( &os, &header_code )
281   Цикл с условием — while( true )
283     Объявляет — int result = ogg_stream_flush( &os, &og );
284     Если ( result == 0 )
286       Выходит из ближайшего цикла или switch — break;
289     Вызывает CompressedData.Serialize( og.header, og.header_len )
290     Вызывает CompressedData.Serialize( og.body, og.body_len )
293   Объявляет — TArray<int32> ChannelOrder = GetChannelOrder(SrcBuffers.Num());
295   Записывает в eos значение false
296   Цикл с условием — while( !eos )
299     Объявляет — uint32 BytesToRead = FMath::Min( SAMPLES_TO_READ * SAMPLE_SIZE, Size - BufferOffset );
300     Если ( BytesToRead == 0)
303       Вызывает vorbis_analysis_wrote( &vd, 0 )
305     Иначе
308       Объявляет — float **buffer = vorbis_analysis_buffer( &vd, SAMPLES_TO_READ );
310       Объявляет — uint32 i = 0;
311       Цикл — for( j = 0; j < ChannelOrder.Num(); j++ )
313         Объявляет — short* ReadBuffer = (short*)(SrcBuffers[ChannelOrder[j]].GetData() + BufferOffset);
314         Цикл — for( i = 0; i < BytesToRead / SAMPLE_SIZE; i++ )
316           Записывает в buffer[j][i] значение ( ReadBuffer[i] ) / 32768.0f
321       Вызывает vorbis_analysis_wrote( &vd, i )
323     Обновляет BufferOffset операцией += с BytesToRead
326     Цикл с условием — while( vorbis_analysis_blockout( &vd, &vb ) == 1 )
329       Вызывает vorbis_analysis( &vb, NULL )
330       Вызывает vorbis_bitrate_addblock( &vb )
332       Цикл с условием — while( vorbis_bitrate_flushpacket( &vd, &op ) )
335         Вызывает ogg_stream_packetin( &os, &op )
338         Цикл с условием — while( !eos )
340           Объявляет — int result = ogg_stream_pageout( &os, &og );
341           Если ( result == 0 )
343             Выходит из ближайшего цикла или switch — break;
345           Вызывает CompressedData.Serialize( og.header, og.header_len )
346           Вызывает CompressedData.Serialize( og.body, og.body_len )
349           Если ( ogg_page_eos( &og ) )
351             Записывает в eos значение true
359   Вызывает ogg_stream_clear( &os )
360   Вызывает vorbis_block_clear( &vb )
361   Вызывает vorbis_dsp_clear( &vd )
362   Вызывает vorbis_comment_clear( &vc )
363   Вызывает vorbis_info_clear( &vi )
367   Возвращает CompressedDataStore.Num() > 0
368   Ветка препроцессора — #else
369     Возвращает false
```

<a id="sym-935139"></a>

## FAudioFormatOgg::GetChannelOrder

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 378 · function

```
TArray<int32> FAudioFormatOgg::GetChannelOrder(int32 NumChannels) const
```

AST · строки 378–406

```
380 Объявляет — TArray<int32> ChannelOrder;
382 Выбор ветви — switch(NumChannels)
384   Ветка 6
387     Цикл — for (int32 i = 0; i < NumChannels; i++)
389       Вызывает ChannelOrder.Add(VorbisChannelInfo::Order[NumChannels - 1][i])
391     Выходит из ближайшего цикла или switch — break;
394   Ветка default
397     Цикл — for( int32 i = 0; i < NumChannels; i++ )
399       Вызывает ChannelOrder.Add(i)
401     Выходит из ближайшего цикла или switch — break;
405 Возвращает ChannelOrder
```

<a id="sym-935140"></a>

## FAudioFormatOgg::Recompress

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 408 · function

```
int32 FAudioFormatOgg::Recompress(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

AST · строки 408–437

```
410 Вызывает check(Format == NAME_OGG)
411 Объявляет — FVorbisAudioInfo AudioInfo;
412 Объявляет — int32 CompressedSize = -1;
415 Если ( QualityInfo.NumChannels > 2 )
417   Возвращает 0
419 Объявляет — TArray<uint8> CompressedDataStore;
420 Если ( !Cook( Format, SrcBuffer, QualityInfo, CompressedDataStore ) )
422   Возвращает 0
426 Если (!AudioInfo.ReadCompressedInfo(CompressedDataStore.GetData(), CompressedDataStore.Num(), &QualityInfo))
428   Возвращает 0
432 Вызывает OutBuffer.Empty(QualityInfo.SampleDataSize)
433 Вызывает OutBuffer.AddZeroed(QualityInfo.SampleDataSize)
434 Вызывает AudioInfo.ExpandFile(OutBuffer.GetData(), &QualityInfo)
436 Возвращает CompressedDataStore.Num()
```

<a id="sym-935141"></a>

## FAudioFormatOgg::GetMinimumSizeForInitialChunk

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 439 · function

```
int32 FAudioFormatOgg::GetMinimumSizeForInitialChunk(FName Format,const TArray<uint8> & SrcBuffer) const
```

AST · строки 439–464

```
442 Объявляет — static const int32 OldDefaultSizeForBackwardsCompat = 6 * 1024;
444 Объявляет — uint8 const* SrcData = SrcBuffer.GetData();
445 Объявляет — uint32 SrcSize = SrcBuffer.Num();
447 Объявляет — FVorbisAudioInfo AudioInfo;
448 Объявляет — FSoundQualityInfo QualityInfo;
449 Если (!AudioInfo.ReadCompressedInfo((uint8*)SrcData, SrcSize, &QualityInfo))
451   Возвращает OldDefaultSizeForBackwardsCompat
456 Объявляет — int32 DataOffset = AudioInfo.GetAudioDataStartOffset();
457 Если (DataOffset > 0)
460   Возвращает FMath::Max(OldDefaultSizeForBackwardsCompat, DataOffset)
463 Возвращает OldDefaultSizeForBackwardsCompat
```

<a id="sym-935142"></a>

## FAudioFormatOgg::SplitDataForStreaming

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 466 · function

```
bool FAudioFormatOgg::SplitDataForStreaming(const TArray<uint8> & SrcBuffer,TArray<TArray<uint8>> & OutBuffers,const int32 InitialChunkMaxSize,const int32 MaxChunkSize) const
```

AST · строки 466–508

```
469 Объявляет — uint8 const* SrcData = SrcBuffer.GetData();
470 Объявляет — uint32 SrcSize = SrcBuffer.Num();
473 Объявляет — FVorbisAudioInfo AudioInfo;
474 Объявляет — FSoundQualityInfo QualityInfo;
475 Если (!AudioInfo.ReadCompressedInfo((uint8*)SrcData, SrcSize, &QualityInfo))
477   Возвращает false
482 Объявляет — uint32 ChunkSize = InitialChunkMaxSize;
483 Объявляет — uint32 CurChunkDataSize = FMath::Min<uint32>(SrcSize, ChunkSize);
485 Вызывает AddNewChunk(OutBuffers, CurChunkDataSize)
486 Вызывает AddChunkData(OutBuffers, SrcData, CurChunkDataSize)
488 Вызывает check(SrcSize >= CurChunkDataSize)
489 Обновляет SrcSize операцией -= с CurChunkDataSize
490 Обновляет SrcData операцией += с CurChunkDataSize
492 Записывает в ChunkSize значение MaxChunkSize
495 Цикл с условием — while(SrcSize > 0)
497   Записывает в CurChunkDataSize значение FMath::Min<uint32>(SrcSize, ChunkSize)
499   Вызывает AddNewChunk(OutBuffers, CurChunkDataSize)
500   Вызывает AddChunkData(OutBuffers, SrcData, CurChunkDataSize)
502   Вызывает check(SrcSize >= CurChunkDataSize)
503   Обновляет SrcSize операцией -= с CurChunkDataSize
504   Обновляет SrcData операцией += с CurChunkDataSize
507 Возвращает true
```

<a id="sym-935143"></a>

## FAudioFormatOgg::AddNewChunk

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 511 · function

```
void FAudioFormatOgg::AddNewChunk(TArray<TArray<uint8>> & OutBuffers,int32 ChunkReserveSize) const
```

AST · строки 511–515

```
513 Объявляет — TArray<uint8>& NewBuffer = OutBuffers.AddDefaulted_GetRef();
514 Вызывает NewBuffer.Empty(ChunkReserveSize)
```

<a id="sym-935144"></a>

## FAudioFormatOgg::AddChunkData

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 518 · function

```
void FAudioFormatOgg::AddChunkData(TArray<TArray<uint8>> & OutBuffers,const uint8 * ChunkData,int32 ChunkDataSize) const
```

AST · строки 518–522

```
520 Объявляет — TArray<uint8>& TargetBuffer = OutBuffers[OutBuffers.Num() - 1];
521 Вызывает TargetBuffer.Append(ChunkData, ChunkDataSize)
```

<a id="sym-935145"></a>

## FAudioPlatformOggModule::GetAudioFormat

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 534 · function

```
IAudioFormat * FAudioPlatformOggModule::GetAudioFormat()
```

AST · строки 534–539

```
536 Вызывает LoadVorbisLibraries()
537 Объявляет — static FAudioFormatOgg Instance;
538 Возвращает &Instance
```

<a id="sym-935146"></a>

## IMPLEMENT_MODULE

Source/Developer/AudioFormatOgg/Private/AudioFormatOgg.cpp, строка 542 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformOggModule,AudioFormatOgg)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935147"></a>

## FAudioFormatOpus::AllowParallelBuild

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 35 · function

```
bool FAudioFormatOpus::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-935148"></a>

## FAudioFormatOpus::GetVersion

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 40 · function

```
uint16 FAudioFormatOpus::GetVersion(FName Format) const
```

AST · строки 40–44

```
42 Вызывает check(Format == NAME_OPUS)
43 Возвращает UE_AUDIO_OPUS_VER
```

<a id="sym-935149"></a>

## FAudioFormatOpus::GetSupportedFormats

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 47 · function

```
void FAudioFormatOpus::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление OutFormats.Add с аргументами NAME_OPUS. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает OutFormats.Add(NAME_OPUS)
```

<a id="sym-935150"></a>

## FAudioFormatOpus::Cook

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 52 · function

```
bool FAudioFormatOpus::Cook(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & CompressedDataStore) const
```

AST · строки 52–160

```
54 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatOpus::Cook)
55 Вызывает check(Format == NAME_OPUS)
58 Объявляет — const uint32 kOpusSampleRate = GetMatchingOpusSampleRate(QualityInfo.SampleRate);
59 Объявляет — const int32 kOpusFrameSizeMs = 20;
61 Объявляет — const int32 kOpusFrameSizeSamples = (kOpusSampleRate * kOpusFrameSizeMs) / 1000;
62 Объявляет — const uint32 kSampleStride = SAMPLE_SIZE * QualityInfo.NumChannels;
63 Объявляет — const int32 kBytesPerFrame = kOpusFrameSizeSamples * kSampleStride;
65 Объявляет — const int32 kPrerollSkipCount = kOpusFrameSizeSamples * (80 / kOpusFrameSizeMs);
66 Объявляет — int32 NumPaddingSamplesAtEnd = 0;
69 Объявляет — uint32 TrueSampleCount = SrcBuffer.Num() / kSampleStride;
72 Объявляет — TArray<uint8> SrcBufferCopy = SrcBuffer;
73 Вызывает SrcBufferCopy.InsertZeroed(0, kPrerollSkipCount * SAMPLE_SIZE * QualityInfo.NumChannels)
76 Объявляет — OpusEncoder* Encoder = NULL;
77 Объявляет — int32 EncError = 0;
78 Ветка препроцессора — #if USE_UE_MEM_ALLOC
79   Объявляет — int32 EncSize = opus_encoder_get_size(QualityInfo.NumChannels);
80   Записывает в Encoder значение (OpusEncoder*)FMemory::Malloc(EncSize)
81   Записывает в EncError значение opus_encoder_init(Encoder, kOpusSampleRate, QualityInfo.NumChannels, OPUS_APPLICATION_AUDIO)
82   Ветка препроцессора — #else
83     Записывает в Encoder значение opus_encoder_create(kOpusSampleRate, QualityInfo.NumChannels, OPUS_APPLICATION_AUDIO, &EncError)
85 Если (EncError != OPUS_OK)
87   Вызывает Destroy(Encoder)
88   Возвращает false
91 Объявляет — int32 BitRate = GetBitRateFromQuality(QualityInfo);
92 Вызывает opus_encoder_ctl(Encoder, OPUS_SET_BITRATE(BitRate))
95 Объявляет — int32 PreSkip = 0;
96 Вызывает opus_encoder_ctl(Encoder, OPUS_GET_LOOKAHEAD(&PreSkip))
99 Вызывает SrcBufferCopy.AddZeroed(PreSkip * SAMPLE_SIZE * QualityInfo.NumChannels)
102 Вызывает CompressedDataStore.Empty()
103 Объявляет — FMemoryWriter CompressedData(CompressedDataStore);
104 Объявляет — int32 SrcBufferOffset = 0;
107 Объявляет — int64 FramesToEncode = SrcBufferCopy.Num() / kBytesPerFrame;
109 Если (SrcBufferCopy.Num() % kBytesPerFrame != 0)
111   Объявляет — int32 FrameDiff = kBytesPerFrame - (SrcBufferCopy.Num() % kBytesPerFrame);
112   Вызывает SrcBufferCopy.AddZeroed(FrameDiff)
113   Операция — ++FramesToEncode
114   Записывает в NumPaddingSamplesAtEnd значение FrameDiff / (SAMPLE_SIZE * QualityInfo.NumChannels)
117 Вызывает check(QualityInfo.NumChannels <= MAX_uint8)
118 Вызывает check(FramesToEncode <= MAX_uint32)
119 Объявляет — FOpusAudioInfo::FHeader Hdr;
120 Записывает в Hdr.NumChannels значение QualityInfo.NumChannels
121 Записывает в Hdr.SampleRate значение QualityInfo.SampleRate
122 Записывает в Hdr.EncodedSampleRate значение kOpusSampleRate
123 Записывает в Hdr.ActiveSampleCount значение TrueSampleCount
124 Записывает в Hdr.NumEncodedFrames значение (uint32)FramesToEncode
125 Записывает в Hdr.NumPreSkipSamples значение PreSkip
126 Записывает в Hdr.NumSilentSamplesAtBeginning значение kPrerollSkipCount
127 Записывает в Hdr.NumSilentSamplesAtEnd значение NumPaddingSamplesAtEnd
128 Вызывает SerializeHeaderData(CompressedData, Hdr)
131 Объявляет — TArray<uint8> TempCompressedData;
132 Вызывает TempCompressedData.AddUninitialized(kBytesPerFrame)
134 Цикл с условием — while (SrcBufferOffset < SrcBufferCopy.Num())
136   Объявляет — int32 CompressedLength = opus_encode(Encoder, (const opus_int16*)(SrcBufferCopy.GetData() + SrcBufferOffset), kOpusFrameSizeSamples, TempCompressedData.GetData(), TempCompressedData.Num());
138   Если (CompressedLength < 0)
140     Объявляет — const char* ErrorStr = opus_strerror(CompressedLength);
141     Вызывает UE_LOGF(LogAudio, Warning, "Failed to encode: [%d] %ls", CompressedLength, ANSI_TO_TCHAR(ErrorStr))
143     Вызывает Destroy(Encoder)
145     Вызывает CompressedDataStore.Empty()
146     Возвращает false
148   Иначе
151     Вызывает check(CompressedLength < MAX_uint16)
152     Вызывает SerialiseFrameData(CompressedData, TempCompressedData.GetData(), CompressedLength)
153     Обновляет SrcBufferOffset операцией += с kBytesPerFrame
157 Вызывает Destroy(Encoder)
159 Возвращает CompressedDataStore.Num() > 0
```

<a id="sym-935151"></a>

## FAudioFormatOpus::CookSurround

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 162 · function

```
bool FAudioFormatOpus::CookSurround(FName Format,const TArray<TArray<uint8>> & SrcBuffers,FSoundQualityInfo & QualityInfo,TArray<uint8> & CompressedDataStore) const
```

AST · строки 162–341

```
164 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatOpus::CookSurround)
165 Вызывает check(Format == NAME_OPUS)
168 Объявляет — const uint32 kOpusSampleRate = GetMatchingOpusSampleRate(QualityInfo.SampleRate);
169 Объявляет — const int32 kOpusFrameSizeMs = 20;
171 Объявляет — const int32 kOpusFrameSizeSamples = (kOpusSampleRate * kOpusFrameSizeMs) / 1000;
172 Объявляет — const uint32 kSampleStride = SAMPLE_SIZE * QualityInfo.NumChannels;
173 Объявляет — const int32 kBytesPerFrame = kOpusFrameSizeSamples * kSampleStride;
175 Объявляет — const int32 kPrerollSkipCount = kOpusFrameSizeSamples * (80 / kOpusFrameSizeMs);
177 Объявляет — TArray<TArray<uint8>> SrcBufferCopies;
178 Вызывает SrcBufferCopies.AddDefaulted(SrcBuffers.Num())
179 Цикл — for(int32 Index=0; Index<SrcBuffers.Num(); ++Index)
181   Записывает в SrcBufferCopies[Index] значение SrcBuffers[Index]
185 Объявляет — int32 SourceSize = -1;
186 Цикл — for (int32 Index=0; Index<SrcBufferCopies.Num(); ++Index)
188   Если (!Index)
190     Записывает в SourceSize значение SrcBufferCopies[Index].Num()
192   Иначе
194     Если (SourceSize != SrcBufferCopies[Index].Num())
196       Возвращает false
200 Если (SourceSize <= 0)
202   Возвращает false
206 Объявляет — uint32 TrueSampleCount = SourceSize / SAMPLE_SIZE;
209 Цикл — for (int32 Index = 0; Index < SrcBuffers.Num(); Index++)
211   Вызывает SrcBufferCopies[Index].InsertZeroed(0, kPrerollSkipCount * SAMPLE_SIZE)
213 Обновляет SourceSize операцией += с kPrerollSkipCount * SAMPLE_SIZE
216 Объявляет — OpusMSEncoder* Encoder = NULL;
217 Объявляет — int32 EncError = 0;
218 Объявляет — int32 streams = 0;
219 Объявляет — int32 coupled_streams = 0;
221 Объявляет — int32 mapping_family = 1;
222 Объявляет — TArray<uint8> mapping;
223 Вызывает mapping.AddUninitialized(QualityInfo.NumChannels)
224 Ветка препроцессора — #if USE_UE_MEM_ALLOC
225   Объявляет — int32 EncSize = opus_multistream_surround_encoder_get_size(QualityInfo.NumChannels, mapping_family);
226   Записывает в Encoder значение (OpusMSEncoder*)FMemory::Malloc(EncSize)
227   Записывает в EncError значение opus_multistream_surround_encoder_init(Encoder, kOpusSampleRate, QualityInfo.NumChannels, mapping_family, &streams, &coupled_streams, mapping.GetData(), OPUS_APPLICATION_AUDIO)
228   Ветка препроцессора — #else
229     Записывает в Encoder значение opus_multistream_surround_encoder_create(kOpusSampleRate, QualityInfo.NumChannels, mapping_family, &streams, &coupled_streams, mapping.GetData(), OPUS_APPLICATION_AUDIO, &EncError)
231 Если (EncError != OPUS_OK)
233   Вызывает Destroy(Encoder)
234   Возвращает false
237 Объявляет — int32 BitRate = GetBitRateFromQuality(QualityInfo);
238 Вызывает opus_multistream_encoder_ctl(Encoder, OPUS_SET_BITRATE(BitRate))
241 Объявляет — int32 PreSkip = 0;
242 Вызывает opus_multistream_encoder_ctl(Encoder, OPUS_GET_LOOKAHEAD(&PreSkip))
245 Цикл — for (int32 Index = 0; Index < SrcBuffers.Num(); Index++)
247   Вызывает SrcBufferCopies[Index].AddZeroed(PreSkip * SAMPLE_SIZE)
249 Обновляет SourceSize операцией += с PreSkip * SAMPLE_SIZE
252 Вызывает CompressedDataStore.Empty()
253 Объявляет — FMemoryWriter CompressedData(CompressedDataStore);
254 Объявляет — int32 SrcBufferOffset = 0;
257 Объявляет — int64 FramesToEncode = SourceSize / (kOpusFrameSizeSamples * SAMPLE_SIZE);
259 Объявляет — int32 NumSamplesInLastBlock = (SourceSize / SAMPLE_SIZE) % kOpusFrameSizeSamples;
260 Если (NumSamplesInLastBlock != 0)
263   Операция — ++FramesToEncode
266 Вызывает check(QualityInfo.NumChannels <= MAX_uint8)
267 Вызывает check(FramesToEncode <= MAX_uint32)
269 Объявляет — FOpusAudioInfo::FHeader Hdr;
270 Записывает в Hdr.NumChannels значение QualityInfo.NumChannels
271 Записывает в Hdr.SampleRate значение QualityInfo.SampleRate
272 Записывает в Hdr.EncodedSampleRate значение kOpusSampleRate
273 Записывает в Hdr.ActiveSampleCount значение TrueSampleCount
274 Записывает в Hdr.NumEncodedFrames значение (uint32) FramesToEncode
275 Записывает в Hdr.NumPreSkipSamples значение PreSkip
276 Записывает в Hdr.NumSilentSamplesAtBeginning значение kPrerollSkipCount
277 Записывает в Hdr.NumSilentSamplesAtEnd значение NumSamplesInLastBlock ? kOpusFrameSizeSamples - NumSamplesInLastBlock : 0
278 Вызывает SerializeHeaderData(CompressedData, Hdr)
281 Объявляет — TArray<uint8> TempInterleavedSrc;
282 Вызывает TempInterleavedSrc.AddUninitialized(kBytesPerFrame)
285 Объявляет — TArray<uint8> TempCompressedData;
286 Вызывает TempCompressedData.AddUninitialized(kBytesPerFrame)
288 Цикл с условием — while (SrcBufferOffset < SourceSize)
291   Цикл — for (int32 SampleIndex = 0; SampleIndex < kOpusFrameSizeSamples; ++SampleIndex)
293     Объявляет — int32 CurrSrcOffset = SrcBufferOffset + SampleIndex*SAMPLE_SIZE;
294     Объявляет — int32 CurrInterleavedOffset = SampleIndex*kSampleStride;
295     Если (CurrSrcOffset < SourceSize)
297       Вызывает check(QualityInfo.NumChannels <= 8)
298       Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < QualityInfo.NumChannels; ++ChannelIndex)
301         Объявляет — int32 OrderedChannelIndex = VorbisChannelInfo::Order[QualityInfo.NumChannels - 1][ChannelIndex];
302         Объявляет — int32 CurrInterleavedIndex = CurrInterleavedOffset + ChannelIndex*SAMPLE_SIZE;
305         Записывает в TempInterleavedSrc[CurrInterleavedIndex] значение SrcBufferCopies[OrderedChannelIndex][CurrSrcOffset]
306         Записывает в TempInterleavedSrc[CurrInterleavedIndex + 1] значение SrcBufferCopies[OrderedChannelIndex][CurrSrcOffset + 1]
309     Иначе
312       Вызывает FMemory::Memzero(TempInterleavedSrc.GetData() + CurrInterleavedOffset, kBytesPerFrame - CurrInterleavedOffset)
313       Записывает в SampleIndex значение kOpusFrameSizeSamples
317   Объявляет — int32 CompressedLength = opus_multistream_encode(Encoder, (const opus_int16*)(TempInterleavedSrc.GetData()), kOpusFrameSizeSamples, TempCompressedData.GetData(), TempCompressedData.Num());
319   Если (CompressedLength < 0)
321     Объявляет — const char* ErrorStr = opus_strerror(CompressedLength);
322     Вызывает UE_LOGF(LogAudio, Warning, "Failed to encode: [%d] %ls", CompressedLength, ANSI_TO_TCHAR(ErrorStr))
324     Вызывает Destroy(Encoder)
326     Вызывает CompressedDataStore.Empty()
327     Возвращает false
329   Иначе
332     Вызывает check(CompressedLength < MAX_uint16)
333     Вызывает SerialiseFrameData(CompressedData, TempCompressedData.GetData(), CompressedLength)
334     Обновляет SrcBufferOffset операцией += с kOpusFrameSizeSamples * SAMPLE_SIZE
338 Вызывает Destroy(Encoder)
340 Возвращает CompressedDataStore.Num() > 0
```

<a id="sym-935152"></a>

## FAudioFormatOpus::Recompress

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 343 · function

```
int32 FAudioFormatOpus::Recompress(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

AST · строки 343–372

```
345 Вызывает check(Format == NAME_OPUS)
346 Объявляет — FOpusAudioInfo AudioInfo;
349 Если ( QualityInfo.NumChannels > 2 )
351   Возвращает 0
354 Объявляет — TArray<uint8> CompressedDataStore;
355 Если ( !Cook( Format, SrcBuffer, QualityInfo, CompressedDataStore ) )
357   Возвращает 0
361 Если ( !AudioInfo.ReadCompressedInfo( CompressedDataStore.GetData(), CompressedDataStore.Num(), &QualityInfo ) )
363   Возвращает 0
367 Вызывает OutBuffer.Empty(QualityInfo.SampleDataSize)
368 Вызывает OutBuffer.AddZeroed(QualityInfo.SampleDataSize)
369 Вызывает AudioInfo.ExpandFile( OutBuffer.GetData(), &QualityInfo )
371 Возвращает CompressedDataStore.Num()
```

<a id="sym-935153"></a>

## FAudioFormatOpus::GetMinimumSizeForInitialChunk

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 374 · function

```
int32 FAudioFormatOpus::GetMinimumSizeForInitialChunk(FName Format,const TArray<uint8> & SrcBuffer) const
```

Возвращает результат FOpusAudioInfo::FHeader::HeaderSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает FOpusAudioInfo::FHeader::HeaderSize()
```

<a id="sym-935154"></a>

## FAudioFormatOpus::SplitDataForStreaming

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 379 · function

```
bool FAudioFormatOpus::SplitDataForStreaming(const TArray<uint8> & SrcBuffer,TArray<TArray<uint8>> & OutBuffers,const int32 MaxInitialChunkSize,const int32 MaxChunkSize) const
```

AST · строки 379–428

```
382 Если (!ensure(!RequiresStreamingSeekTable()))
384   Возвращает false
387 Если (SrcBuffer.Num() == 0)
389   Возвращает false
392 Объявляет — uint32 ReadOffset = 0;
393 Объявляет — uint32 WriteOffset = 0;
394 Объявляет — uint32 ProcessedFrames = 0;
395 Объявляет — const uint8* LockedSrc = SrcBuffer.GetData();
397 Объявляет — FOpusAudioInfo::FHeader Hdr;
398 Если (!FOpusAudioInfo::ParseHeader(Hdr, ReadOffset, LockedSrc, SrcBuffer.Num()))
400   Возвращает false
404 Вызывает check(ReadOffset - WriteOffset <= (uint32)MaxInitialChunkSize)
406 Объявляет — int32 ChunkSize = MaxInitialChunkSize;
408 Цикл с условием — while (ProcessedFrames < Hdr.NumEncodedFrames)
410   Объявляет — uint16 FrameSize = *((uint16*)(LockedSrc + ReadOffset));
412   Если ( (ReadOffset + sizeof(uint16) + FrameSize) - WriteOffset >= ChunkSize)
414     Обновляет WriteOffset операцией += с AddDataChunk(OutBuffers, LockedSrc + WriteOffset, ReadOffset - WriteOffset)
417   Обновляет ReadOffset операцией += с sizeof(uint16) + FrameSize
418   Операция — ProcessedFrames++
420   Записывает в ChunkSize значение MaxChunkSize
422 Если (WriteOffset < ReadOffset)
424   Обновляет WriteOffset операцией += с AddDataChunk(OutBuffers, LockedSrc + WriteOffset, ReadOffset - WriteOffset)
427 Возвращает true
```

<a id="sym-935155"></a>

## FAudioFormatOpus::RequiresStreamingSeekTable

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 430 · function

```
bool FAudioFormatOpus::RequiresStreamingSeekTable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 430–433

```
432 Возвращает true
```

<a id="sym-935156"></a>

## FAudioFormatOpus::ExtractSeekTableForStreaming

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 435 · function

```
bool FAudioFormatOpus::ExtractSeekTableForStreaming(TArray<uint8> & InOutBuffer,IAudioFormat::FSeekTable & OutSeektable) const
```

AST · строки 435–471

```
438 Если (!ensure(RequiresStreamingSeekTable()))
440   Возвращает false
443 Объявляет — FOpusAudioInfo::FHeader Hdr;
444 Объявляет — uint32 CurrentOffset = 0;
445 Объявляет — uint8* Data = InOutBuffer.GetData();
446 Если (!FOpusAudioInfo::ParseHeader(Hdr, CurrentOffset, Data, InOutBuffer.Num()))
448   Возвращает false
450 Обновляет Data операцией += с CurrentOffset
451 Объявляет — int32 NumFrames = Hdr.NumEncodedFrames;
452 Вызывает OutSeektable.Offsets.SetNum(NumFrames)
453 Вызывает OutSeektable.Times.SetNum(NumFrames)
455 Объявляет — const uint16 kOpusSampleRate = 48000;
456 Объявляет — const int32 kOpusFrameSizeMs = 20;
457 Объявляет — const int32 kOpusFrameSizeSamples = (kOpusSampleRate * kOpusFrameSizeMs) / 1000;
459 Объявляет — uint64 SamplePos = 0;
460 Объявляет — uint32 CompressedPos = CurrentOffset;
461 Цикл — for(int32 i=0; i<NumFrames; ++i)
463   Записывает в OutSeektable.Times[i] значение SamplePos
464   Записывает в OutSeektable.Offsets[i] значение CompressedPos
465   Объявляет — uint16 FrameSize = *reinterpret_cast<const uint16*>(Data);
466   Обновляет Data операцией += с FrameSize + sizeof(uint16)
467   Обновляет CompressedPos операцией += с FrameSize + sizeof(uint16)
468   Обновляет SamplePos операцией += с kOpusFrameSizeSamples
470 Возвращает true
```

<a id="sym-935157"></a>

## FAudioFormatOpus::GetBitRateFromQuality

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 473 · function

```
int32 FAudioFormatOpus::GetBitRateFromQuality(FSoundQualityInfo & QualityInfo) const
```

AST · строки 473–481

```
475 Объявляет — const int32 kMinBpsPerChannel = 16000;
476 Объявляет — const int32 kMaxBpsPerChannel = 96000;
477 Объявляет — const int32 kQuality = QualityInfo.Quality < 1 ? 1 : QualityInfo.Quality > 100 ? 100 : QualityInfo.Quality;
478 Объявляет — int32 Bps = (int32) FMath::GetMappedRangeValueClamped(FVector2f(1, 100), FVector2f(kMinBpsPerChannel, kMaxBpsPerChannel), (float)kQuality);
479 Обновляет Bps операцией *= с QualityInfo.NumChannels
480 Возвращает Bps
```

<a id="sym-935158"></a>

## FAudioFormatOpus::GetMatchingOpusSampleRate

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 483 · function

```
uint32 FAudioFormatOpus::GetMatchingOpusSampleRate(uint32 InRate) const
```

AST · строки 483–502

```
485 Если (InRate <= 8000)
487   Возвращает 8000
489 Иначе
489   Если (InRate <= 12000)
491     Возвращает 12000
493 Если (InRate <= 16000)
495   Возвращает 16000
497 Если (InRate <= 24000)
499   Возвращает 24000
501 Возвращает 48000
```

<a id="sym-935159"></a>

## FAudioFormatOpus::SerializeHeaderData

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 505 · function

```
void FAudioFormatOpus::SerializeHeaderData(FMemoryWriter & CompressedData,FOpusAudioInfo::FHeader & InHeader) const
```

AST · строки 505–519

```
507 Записывает в InHeader.Version значение 0
508 Вызывает FMemory::Memcpy(InHeader.Identifier, FOpusAudioInfo::FHeader::OPUS_ID, 8)
509 Вызывает CompressedData.Serialize(InHeader.Identifier, 8)
510 Вызывает CompressedData.Serialize(&InHeader.Version, sizeof(uint8))
511 Вызывает CompressedData.Serialize(&InHeader.NumChannels, sizeof(uint8))
512 Вызывает CompressedData.Serialize(&InHeader.SampleRate, sizeof(uint32))
513 Вызывает CompressedData.Serialize(&InHeader.EncodedSampleRate, sizeof(uint32))
514 Вызывает CompressedData.Serialize(&InHeader.ActiveSampleCount, sizeof(uint64))
515 Вызывает CompressedData.Serialize(&InHeader.NumEncodedFrames, sizeof(uint32))
516 Вызывает CompressedData.Serialize(&InHeader.NumPreSkipSamples, sizeof(int32))
517 Вызывает CompressedData.Serialize(&InHeader.NumSilentSamplesAtBeginning, sizeof(int32))
518 Вызывает CompressedData.Serialize(&InHeader.NumSilentSamplesAtEnd, sizeof(int32))
```

<a id="sym-935160"></a>

## FAudioFormatOpus::SerialiseFrameData

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 521 · function

```
void FAudioFormatOpus::SerialiseFrameData(FMemoryWriter & CompressedData,uint8 * FrameData,uint16 FrameSize) const
```

AST · строки 521–525

```
523 Вызывает CompressedData.Serialize(&FrameSize, sizeof(uint16))
524 Вызывает CompressedData.Serialize(FrameData, FrameSize)
```

<a id="sym-935161"></a>

## FAudioFormatOpus::Destroy

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 527 · function

```
void FAudioFormatOpus::Destroy(OpusEncoder * Encoder) const
```

AST · строки 527–534

```
529 Ветка препроцессора — #if USE_UE_MEM_ALLOC
530   Вызывает FMemory::Free(Encoder)
531   Ветка препроцессора — #else
532     Вызывает opus_encoder_destroy(Encoder)
```

<a id="sym-935162"></a>

## FAudioFormatOpus::Destroy

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 536 · function

```
void FAudioFormatOpus::Destroy(OpusMSEncoder * Encoder) const
```

AST · строки 536–543

```
538 Ветка препроцессора — #if USE_UE_MEM_ALLOC
539   Вызывает FMemory::Free(Encoder)
540   Ветка препроцессора — #else
541     Вызывает opus_multistream_encoder_destroy(Encoder)
```

<a id="sym-935163"></a>

## FAudioFormatOpus::AddDataChunk

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 553 · function

```
int32 FAudioFormatOpus::AddDataChunk(TArray<TArray<uint8>> & OutBuffers,const uint8 * ChunkData,int32 ChunkSize) const
```

AST · строки 553–560

```
555 Объявляет — TArray<uint8>& NewBuffer = OutBuffers.AddDefaulted_GetRef();
556 Вызывает NewBuffer.Empty(ChunkSize)
557 Вызывает NewBuffer.AddUninitialized(ChunkSize)
558 Вызывает FMemory::Memcpy(NewBuffer.GetData(), ChunkData, ChunkSize)
559 Возвращает ChunkSize
```

<a id="sym-935164"></a>

## FAudioPlatformOpusModule::~FAudioPlatformOpusModule

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 573 · function

```
FAudioPlatformOpusModule::~FAudioPlatformOpusModule()
```

AST · строки 573–577

```
575 Операция — delete Singleton
576 Записывает в Singleton значение NULL
```

<a id="sym-935165"></a>

## FAudioPlatformOpusModule::GetAudioFormat

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 578 · function

```
IAudioFormat * FAudioPlatformOpusModule::GetAudioFormat()
```

AST · строки 578–585

```
580 Если (!Singleton)
582   Записывает в Singleton значение new FAudioFormatOpus()
584 Возвращает Singleton
```

<a id="sym-935166"></a>

## IMPLEMENT_MODULE

Source/Developer/AudioFormatOpus/Private/AudioFormatOpus.cpp, строка 588 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformOpusModule,AudioFormatOpus)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935167"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAudioFormatRad,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-935168"></a>

## AudioFormatRadPrivate::GetCompressionLevelFromQualityIndex

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 18 · function

```
uint8 AudioFormatRadPrivate::GetCompressionLevelFromQualityIndex(const int32 InQualityIndex)
```

AST · строки 18–33

```
22 Объявляет — uint8 RadLevel = 5;
23 Если (InQualityIndex < 20)
25   Записывает в RadLevel значение FMath::RoundToInt(FMath::GetMappedRangeValueClamped(FVector2d(1, 19), FVector2d(1, 4), InQualityIndex))
27 Иначе
27   Если (InQualityIndex > 80)
29     Записывает в RadLevel значение FMath::RoundToInt(FMath::GetMappedRangeValueClamped(FVector2d(81, 100), FVector2d(6, 9), InQualityIndex))
32 Возвращает RadLevel
```

<a id="sym-935169"></a>

## FAudioFormatRad::AllowParallelBuild

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 48 · function

```
bool FAudioFormatRad::AllowParallelBuild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-935170"></a>

## FAudioFormatRad::GetVersion

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 53 · function

```
uint16 FAudioFormatRad::GetVersion(FName Format) const
```

AST · строки 53–57

```
55 Вызывает check(Format == NAME_RADA)
56 Возвращает UE_AUDIO_RAD_VER
```

<a id="sym-935171"></a>

## FAudioFormatRad::GetSupportedFormats

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 59 · function

```
void FAudioFormatRad::GetSupportedFormats(TArray<FName> & OutFormats) const
```

Передаёт управление OutFormats.Add с аргументами NAME_RADA. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает OutFormats.Add(NAME_RADA)
```

<a id="sym-935172"></a>

## FAudioFormatRad::GetSupportedSampleRates

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 64 · function

```
TConstArrayView<int32> FAudioFormatRad::GetSupportedSampleRates() const
```

AST · строки 64–68

```
66 Объявляет — static constexpr int32 Supported[] = { 48000, 44100, 32000, 24000 };
67 Возвращает Supported
```

<a id="sym-935173"></a>

## FAudioFormatRad::RadAlloc

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 70 · function

```
void * FAudioFormatRad::RadAlloc(const size_t Bytes)
```

Возвращает результат FMemory::Malloc с аргументами Bytes, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FMemory::Malloc(Bytes, 16)
```

<a id="sym-935174"></a>

## FAudioFormatRad::RadFree

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 74 · function

```
void FAudioFormatRad::RadFree(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FMemory::Free(Ptr)
```

<a id="sym-935175"></a>

## FAudioFormatRad::Cook

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 79 · function

```
bool FAudioFormatRad::Cook(FName InFormat,const TArray<uint8> & InSrcBuffer,FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutCompressedDataStore) const
```

AST · строки 79–130

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatRad::Cook)
82 Вызывает check(InFormat == NAME_RADA)
84 Ветка препроцессора — #ifdef RADA_BUILD_VERSION
85   Если (RadAGetBuildVersion() != RADA_BUILD_VERSION)
87     Вызывает UE_LOGF(LogAudioFormatRad, Error, "Header/library mismatch with Rad Audio! Header: %u, Library: %u - verify sync is correct", RADA_BUILD_VERSION, RadAGetBuildVersion())
88     Возвращает false
93 Объявляет — const uint8 CompressionLevel = AudioFormatRadPrivate::GetCompressionLevelFromQualityIndex(InQualityInfo.Quality);
98 Объявляет — const uint16 MaxSeektableSize = 65535;
100 Объявляет — uint8* CompressedData = nullptr;
101 Объявляет — uint64_t CompressedDataLen = 0;
105 Объявляет — uint8_t RadCompressError = EncodeRadAFile( (void*)InSrcBuffer.GetData(), InSrcBuffer.Num(), InQualityInfo.SampleRate, InQualityInfo.NumChannels, CompressionLevel, 0, 1, MaxSeektableSize, RadAlloc, RadFree, (void**)&CompressedData, &CompressedDataLen);
111 Если (RadCompressError)
113   Вызывает UE_LOGF(LogAudioFormatRad, Warning, "Failed to encode RAD Audio: %s", RadAErrorString(RadCompressError))
114   Если (RadCompressError == RADA_COMPRESS_ERROR_RATE)
116     Вызывает UE_LOGF(LogAudioFormatRad, Warning, "Sample rate provided: %u - please reimport at a valid sample rate.", InQualityInfo.SampleRate)
118   Иначе
118     Если (RadCompressError == RADA_COMPRESS_ERROR_CHANS)
120       Вызывает UE_LOGF(LogAudioFormatRad, Warning, "Channels provided: %u, max channels allowed: %d", InQualityInfo.NumChannels, RADA_MAX_CHANS)
122   Возвращает false
126 Вызывает OutCompressedDataStore.Empty()
127 Вызывает OutCompressedDataStore.Append((uint8*)CompressedData, CompressedDataLen)
128 Вызывает RadFree(CompressedData)
129 Возвращает OutCompressedDataStore.Num() > 0
```

<a id="sym-935176"></a>

## FAudioFormatRad::CookSurround

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 132 · function

```
bool FAudioFormatRad::CookSurround(FName InFormat,const TArray<TArray<uint8>> & InSrcBuffers,FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutCompressedDataStore) const
```

AST · строки 132–164

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioFormatRad::CookSurround)
135 Вызывает check(InFormat == NAME_RADA)
137 Ветка препроцессора — #ifdef RADA_BUILD_VERSION
138   Если (RadAGetBuildVersion() != RADA_BUILD_VERSION)
140     Вызывает UE_LOGF(LogAudioFormatRad, Error, "Header/library mismatch with Rad Audio! Header: %u, Library: %u - verify sync is correct", RADA_BUILD_VERSION, RadAGetBuildVersion())
141     Возвращает false
149 Объявляет — TArray<uint8> InterleavedSrcBuffers;
150 Вызывает InterleavedSrcBuffers.AddUninitialized(InSrcBuffers[0].Num() * InSrcBuffers.Num())
151 Объявляет — int16* Dest = (int16*)InterleavedSrcBuffers.GetData();
152 Объявляет — uint32 ChannelCount = InSrcBuffers.Num();
153 Объявляет — uint32 FrameCount = InSrcBuffers[0].Num() / sizeof(int16);
154 Цикл — for (uint32 FrameIndex = 0; FrameIndex < FrameCount; FrameIndex++)
156   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ChannelIndex++)
158     Объявляет — int16* Src = (int16*)InSrcBuffers[ChannelIndex].GetData();
159     Записывает в Dest[FrameIndex * ChannelCount + ChannelIndex] значение Src[FrameIndex]
163 Возвращает Cook(NAME_RADA, InterleavedSrcBuffers, InQualityInfo, OutCompressedDataStore)
```

<a id="sym-935177"></a>

## FAudioFormatRad::Recompress

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 167 · function

```
int32 FAudioFormatRad::Recompress(FName Format,const TArray<uint8> & SrcBuffer,FSoundQualityInfo & QualityInfo,TArray<uint8> & OutBuffer) const
```

AST · строки 167–170

```
169 Возвращает 0
```

<a id="sym-935178"></a>

## FAudioFormatRad::GetMinimumSizeForInitialChunk

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 172 · function

```
int32 FAudioFormatRad::GetMinimumSizeForInitialChunk(FName Format,const TArray<uint8> & SrcBuffer) const
```

AST · строки 172–195

```
177 Объявляет — bool bIncludeSeekTableSize = !RequiresStreamingSeekTable();
179 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(SrcBuffer.GetData(), SrcBuffer.Num());
180 Если (FileHeader == 0)
182   Вызывает UE_LOGF(LogAudioFormatRad, Error, "Invalid buffer passed to GetMinimumSizeForInitialChunk (size=%d)", SrcBuffer.Num())
183   Возвращает 0
186 Объявляет — int64_t BytesToFirstBlock = RadAGetBytesToOpen(FileHeader);
187 Если (!bIncludeSeekTableSize)
189   Обновляет BytesToFirstBlock операцией -= с RadAGetSeekTableSizeOnDisk(FileHeader)
190   Обновляет BytesToFirstBlock операцией -= с sizeof(RadASeekTableHeader)
191   Вызывает check(BytesToFirstBlock >= 0)
194 Возвращает IntCastChecked<int32>(BytesToFirstBlock)
```

<a id="sym-935179"></a>

## FAudioFormatRad::SplitDataForStreaming

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 199 · function

```
bool FAudioFormatRad::SplitDataForStreaming(const TArray<uint8> & InSrcBuffer,TArray<TArray<uint8>> & OutBuffers,const int32 InMaxInitialChunkSize,const int32 InMaxChunkSize) const
```

AST · строки 199–284

```
202 Если (!ensure(RequiresStreamingSeekTable()==false))
204   Возвращает false
207 Объявляет — uint8 const* Source = InSrcBuffer.GetData();
208 Объявляет — uint32 SourceLen = InSrcBuffer.Num();
209 Объявляет — uint8 const* SourceEnd = Source + SourceLen;
211 Объявляет — uint8 const* ChunkStart = Source;
212 Объявляет — uint8 const* Current = Source;
214 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(Source, SourceLen);
215 Если (FileHeader == 0)
217   Вызывает UE_LOGF(LogAudioFormatRad, Error, "Buffer provided to SplitDataForStreaming is not a RADA file!")
218   Возвращает false
222 Объявляет — uint32_t ContainerMemoryRequried = 0;
223 Если (RadAGetMemoryNeededToOpen(Source, SourceLen, &ContainerMemoryRequried) != 0)
226   Вызывает UE_LOGF(LogAudioFormatRad, Error, "Couldn't figure memory required to open Rada decoder - invalid file.")
227   Возвращает false
230 Объявляет — TArray<uint8> ContainerBytes;
231 Вызывает ContainerBytes.AddUninitialized(ContainerMemoryRequried)
232 Объявляет — RadAContainer* Container = (RadAContainer*)ContainerBytes.GetData();
233 Если (RadAOpenDecoder(Source, SourceLen, Container, ContainerMemoryRequried) == 0)
235   Вызывает UE_LOGF(LogAudioFormatRad, Error, "Couldn't open Rada decoder - invalid file.")
236   Возвращает false
239 Обновляет Current операцией += с RadAGetBytesToOpen(FileHeader)
241 Объявляет — int32 ChunkLimitBytes = InMaxInitialChunkSize;
242 Цикл — for (;;)
244   Если (Current >= SourceEnd)
247     Вызывает check(Current == SourceEnd)
248     Записывает в Current значение SourceEnd
249     Выходит из ближайшего цикла или switch — break;
252   Объявляет — uint32_t BlockSize = 0;
253   Объявляет — RadAExamineBlockResult Result = RadAExamineBlock(Container, Current, SourceEnd - Current, &BlockSize);
255   Если (Result != RadAExamineBlockResult::Valid)
257     Вызывает UE_LOGF(LogAudioFormatRad, Error, "Couldn't parse rada block in file, offset %d", (uint32_t)(SourceEnd - Current))
258     Возвращает false
262   Если ((Current - ChunkStart) + BlockSize >= ChunkLimitBytes)
265     Вызывает OutBuffers.Emplace(ChunkStart, Current - ChunkStart)
266     Записывает в ChunkStart значение Current
267     Записывает в ChunkLimitBytes значение InMaxChunkSize
270     Переходит к следующей итерации — continue;
273   Обновляет Current операцией += с BlockSize
277 Если (SourceEnd - ChunkStart)
280   Вызывает OutBuffers.Emplace(ChunkStart, SourceEnd - ChunkStart)
283 Возвращает true
```

<a id="sym-935180"></a>

## FAudioFormatRad::RequiresStreamingSeekTable

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 286 · function

```
bool FAudioFormatRad::RequiresStreamingSeekTable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 286–289

```
288 Возвращает true
```

<a id="sym-935181"></a>

## FAudioFormatRad::ExtractSeekTableForStreaming

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 291 · function

```
bool FAudioFormatRad::ExtractSeekTableForStreaming(TArray<uint8> & InOutBuffer,IAudioFormat::FSeekTable & OutSeekTable) const
```

AST · строки 291–361

```
294 Если (!ensure(RequiresStreamingSeekTable()))
296   Возвращает false
299 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(InOutBuffer.GetData(), InOutBuffer.Num());
300 Если (FileHeader == nullptr)
302   Возвращает false
305 Объявляет — const RadASeekTableHeader* SeekHeader = RadAGetSeekTableHeader(InOutBuffer.GetData(), InOutBuffer.Num());
306 Если (SeekHeader == nullptr)
308   Возвращает false
311 Объявляет — uint32_t SeekTableOffset = RadAGetOffsetToSeekTable(FileHeader);
312 Объявляет — uint32_t SeekTableSizeBytes = RadAGetSeekTableSizeOnDisk(FileHeader);
313 Объявляет — uint64_t SizeNeededForSeekTable = SeekTableOffset + SeekTableSizeBytes;
314 Если (SizeNeededForSeekTable > TNumericLimits<uint32>::Max())
316   Возвращает false
318 Если (SizeNeededForSeekTable > InOutBuffer.Num())
321   Возвращает false
324 Объявляет — uint8_t* SeekTableData = InOutBuffer.GetData() + SeekTableOffset;
326 Вызывает OutSeekTable.Offsets.SetNum(FileHeader->seek_table_entry_count)
327 Вызывает OutSeekTable.Times.SetNum(FileHeader->seek_table_entry_count)
329 Объявляет — size_t SeekTableSizeBytesConsumed = 0;
330 Объявляет — SeekTableEnumerationState EnumState;
331 Объявляет — RadASeekTableReturn DecodeResult = RadADecodeSeekTable( FileHeader, SeekHeader, SeekTableData, SeekTableSizeBytes, false, &EnumState, (uint8_t*)OutSeekTable.Times.GetData(), (uint8_t*)OutSeekTable.Offsets.GetData(), &SeekTableSizeBytesConsumed);
336 Если (DecodeResult != RadASeekTableReturn::Done)
338   Вызывает UE_LOGF(LogAudioFormatRad, Error, "Failed to decode seek table for streaming: result = %d", EnumToUnderlyingType(DecodeResult))
339   Возвращает false
344 Если (!ensure(InOutBuffer.Num() - OutSeekTable.Offsets.Last() < 1024*1024))
346   Возвращает false
350 Объявляет — size_t SizeAfterStripping = RadAStripSeekTable(InOutBuffer.GetData(), InOutBuffer.Num());
351 Вызывает InOutBuffer.SetNum((int32)SizeAfterStripping)
354 Объявляет — int32_t seek_table_bytes_to_remove = sizeof(RadASeekTableHeader) + SeekTableSizeBytes;
355 Перебор — for (uint32& ByteOffset : OutSeekTable.Offsets)
357   Обновляет ByteOffset операцией -= с seek_table_bytes_to_remove
360 Возвращает true
```

<a id="sym-935182"></a>

## FAudioPlatformRadModule::~FAudioPlatformRadModule

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 370 · function

```
FAudioPlatformRadModule::~FAudioPlatformRadModule()
```

AST · строки 370–370

```
370 Пустое тело функции.
```

<a id="sym-935183"></a>

## FAudioPlatformRadModule::GetAudioFormat

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 372 · function

```
IAudioFormat * FAudioPlatformRadModule::GetAudioFormat()
```

AST · строки 372–375

```
374 Возвращает RadEncoder
```

<a id="sym-935184"></a>

## FAudioPlatformRadModule::StartupModule

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 376 · function

```
void FAudioPlatformRadModule::StartupModule()
```

AST · строки 376–387

```
378 Ветка препроцессора — #ifdef RADA_BUILD_VERSION
379   Объявляет — uint32_t LibraryBuildVersion = RadAGetBuildVersion();
380   Если (LibraryBuildVersion != RADA_BUILD_VERSION)
382     Вызывает UE_LOGF(LogAudioFormatRad, Error, "Header/library mismatch with Rad Audio! Header: %u, Library: %u - verify sync is correct", RADA_BUILD_VERSION, LibraryBuildVersion)
386 Записывает в RadEncoder значение new FAudioFormatRad()
```

<a id="sym-935185"></a>

## FAudioPlatformRadModule::ShutdownModule

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 388 · function

```
void FAudioPlatformRadModule::ShutdownModule()
```

AST · строки 388–392

```
390 Операция — delete RadEncoder
391 Записывает в RadEncoder значение nullptr
```

<a id="sym-935186"></a>

## IMPLEMENT_MODULE

Source/Developer/AudioFormatRad/Private/AudioFormatRad.cpp, строка 395 · prototype

```
IMPLEMENT_MODULE(FAudioPlatformRadModule,AudioFormatRad)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935187"></a>

## IMPLEMENT_MODULE

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AudioSettingsEditor) const
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935188"></a>

## FAudioPluginWidgetManager::FAudioPluginWidgetManager

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 31 · function

```
FAudioPluginWidgetManager::FAudioPluginWidgetManager()
```

AST · строки 31–37

```
33 Записывает в ManualReverbEntry значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("Built-in Reverb"))))
34 Записывает в ManualSpatializationEntry значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("Built-in Spatialization"))))
35 Записывает в ManualOcclusionEntry значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("Built-in Occlusion"))))
36 Записывает в ManualSourceDataOverrideEntry значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("None"))))
```

<a id="sym-935189"></a>

## FAudioPluginWidgetManager::~FAudioPluginWidgetManager

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 39 · function

```
FAudioPluginWidgetManager::~FAudioPluginWidgetManager()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-935190"></a>

## FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 43 · function

```
TSharedRef<SWidget> FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget(const TSharedPtr<IPropertyHandle> & PropertyHandle,EAudioPlugin AudioPluginType,const FString & PlatformName)
```

AST · строки 43–273

```
45 Объявляет — TArray<TSharedPtr<FText>>* ValidPluginNames = nullptr;
46 Объявляет — FText TooltipText;
47 Объявляет — TSharedPtr<FText> DefaultEffectName;
49 Выбор ветви — switch (AudioPluginType)
51   Ветка EAudioPlugin::SPATIALIZATION
52     Записывает в ValidPluginNames значение &SpatializationPlugins
53     Записывает в TooltipText значение LOCTEXT("Spatialization", "Choose which audio plugin should be used for spatialization. If your desired spatialization isn't found in the drop down menu, ensure that it is enabled on the Plugins panel.")
54     Записывает в DefaultEffectName значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("Built-in Spatialization"))))
55     Записывает в SelectedSpatialization значение TSharedPtr<FText>(new FText(*DefaultEffectName))
56     Вызывает PropertyHandle->GetValueAsDisplayText(*SelectedSpatialization)
57     Выходит из ближайшего цикла или switch — break;
59   Ветка EAudioPlugin::REVERB
60     Записывает в ValidPluginNames значение &ReverbPlugins
61     Записывает в TooltipText значение LOCTEXT("Reverb", "Choose which audio plugin should be used for reverb. If your desired reverb plugin isn't found in the drop down menu, ensure that it is enabled on the Plugins panel.")
62     Записывает в DefaultEffectName значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("Built-in Reverb"))))
63     Записывает в SelectedReverb значение TSharedPtr<FText>(new FText(*DefaultEffectName))
64     Вызывает PropertyHandle->GetValueAsDisplayText(*SelectedReverb)
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EAudioPlugin::OCCLUSION
68     Записывает в ValidPluginNames значение &OcclusionPlugins
69     Записывает в TooltipText значение LOCTEXT("Occlusion", "Choose which audio plugin should be used for occlusion. If your desired occlusion plugin isn't found in the drop down menu, ensure that it is enabled on the Plugins panel.")
70     Записывает в DefaultEffectName значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("Built-in Occlusion"))))
71     Записывает в SelectedOcclusion значение TSharedPtr<FText>(new FText(*DefaultEffectName))
72     Вызывает PropertyHandle->GetValueAsDisplayText(*SelectedOcclusion)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка EAudioPlugin::SOURCEDATAOVERRIDE
76     Записывает в ValidPluginNames значение &SourceDataOverridePlugins
77     Записывает в TooltipText значение LOCTEXT("SourceDataOverride", "Choose which audio plugin should be used for source data override. If your desired source data override plugin isn't found in the drop down menu, ensure that it is enabled on the Plugins panel.")
78     Записывает в DefaultEffectName значение TSharedPtr<FText>(new FText(FText::FromString(TEXT("None"))))
79     Записывает в SelectedSourceDataOverride значение TSharedPtr<FText>(new FText(*DefaultEffectName))
80     Вызывает PropertyHandle->GetValueAsDisplayText(*SelectedSourceDataOverride)
81     Выходит из ближайшего цикла или switch — break;
83   Ветка default
84     Вызывает checkf(false, TEXT("Invalid plugin enumeration type. Need to add a handle for that case here."))
85     Выходит из ближайшего цикла или switch — break;
88 Вызывает ValidPluginNames->Add(DefaultEffectName)
91 Ветка препроцессора — #if WITH_ENGINE
93   Выбор ветви — switch (AudioPluginType)
95     Ветка EAudioPlugin::SPATIALIZATION
97       Вызывает IModularFeatures::Get().LockModularFeatureList()
98       Объявляет — TArray<IAudioSpatializationFactory*> AvailableSpatializationPlugins = IModularFeatures::Get().GetModularFeatureImplementations<IAudioSpatializationFactory>(IAudioSpatializationFactory::GetModularFeatureName());
99       Вызывает IModularFeatures::Get().UnlockModularFeatureList()
101       Перебор — for (IAudioSpatializationFactory* Plugin : AvailableSpatializationPlugins)
103         Если (Plugin->SupportsPlatform(PlatformName))
105           Вызывает ValidPluginNames->Add(TSharedPtr<FText>(new FText(FText::FromString(Plugin->GetDisplayName()))))
109       Выходит из ближайшего цикла или switch — break;
111     Ветка EAudioPlugin::REVERB
113       Вызывает IModularFeatures::Get().LockModularFeatureList()
114       Объявляет — TArray<IAudioReverbFactory*> AvailableReverbPlugins = IModularFeatures::Get().GetModularFeatureImplementations<IAudioReverbFactory>(IAudioReverbFactory::GetModularFeatureName());
115       Вызывает IModularFeatures::Get().UnlockModularFeatureList()
117       Перебор — for (IAudioReverbFactory* Plugin : AvailableReverbPlugins)
119         Если (Plugin->SupportsPlatform(PlatformName))
121           Вызывает ValidPluginNames->Add(TSharedPtr<FText>(new FText(FText::FromString(Plugin->GetDisplayName()))))
125       Выходит из ближайшего цикла или switch — break;
127     Ветка EAudioPlugin::OCCLUSION
129       Вызывает IModularFeatures::Get().LockModularFeatureList()
130       Объявляет — TArray<IAudioOcclusionFactory*> AvailableOcclusionPlugins = IModularFeatures::Get().GetModularFeatureImplementations<IAudioOcclusionFactory>(IAudioOcclusionFactory::GetModularFeatureName());
131       Вызывает IModularFeatures::Get().UnlockModularFeatureList()
133       Перебор — for (IAudioOcclusionFactory* Plugin : AvailableOcclusionPlugins)
135         Если (Plugin->SupportsPlatform(PlatformName))
137           Вызывает ValidPluginNames->Add(TSharedPtr<FText>(new FText(FText::FromString(Plugin->GetDisplayName()))))
141       Выходит из ближайшего цикла или switch — break;
143     Ветка EAudioPlugin::SOURCEDATAOVERRIDE
145       Вызывает IModularFeatures::Get().LockModularFeatureList()
146       Объявляет — TArray<IAudioSourceDataOverrideFactory*> AvailableSourceDataOverridePlugins = IModularFeatures::Get().GetModularFeatureImplementations<IAudioSourceDataOverrideFactory>(IAudioSourceDataOverrideFactory::GetModularFeatureName());
147       Вызывает IModularFeatures::Get().UnlockModularFeatureList()
149       Перебор — for (IAudioSourceDataOverrideFactory* Plugin : AvailableSourceDataOverridePlugins)
151         Если (Plugin->SupportsPlatform(PlatformName))
153           Вызывает ValidPluginNames->Add(TSharedPtr<FText>(new FText(FText::FromString(Plugin->GetDisplayName()))))
157       Выходит из ближайшего цикла или switch — break;
162     Ветка default
163       Вызывает IModularFeatures::Get().UnlockModularFeatureList()
164       Выходит из ближайшего цикла или switch — break;
169 Вызывает ValidPluginNames->Add(TSharedPtr<FText>(new FText(FText::FromString(ManualEntryItem))))
172 Объявляет — TSharedRef<SEditableTextBox> EditableTextBox = SNew(SEditableTextBox) .Text_Lambda([this, AudioPluginType]() { return OnGetPluginText(AudioPluginType); }) .OnTextCommitted_Raw(this, &FAudioPluginWidgetManager::OnPluginTextCommitted, AudioPluginType, PropertyHandle) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true);
179 Объявляет — TSharedRef<SWidget> ComboBox = SNew(SListView<TSharedPtr<FText>>) .ListItemsSource(ValidPluginNames) .ScrollbarVisibility(EVisibility::Collapsed) .OnGenerateRow_Lambda([](TSharedPtr<FText> InItem, const TSharedRef< class STableViewBase >& Owner) { return SNew(STableRow<TSharedPtr<FText>>, Owner) .Padding(FMargin(16, 4, 16, 4)) [ SNew(STextBlock).Text(*InItem) ]; }) .OnSelectionChanged_Lambda([this, AudioPluginType, PropertyHandle](TSharedPtr<FText> InText, ESelectInfo::Type) { const bool bSelectedManualEntry = (InText->ToString() == FString(ManualEntryItem)); switch (AudioPluginType) { case EAudioPlugin::SPATIALIZATION: if (bSelectedManualEntry) { SelectedSpatialization = ManualSpatializationEntry; } else { SelectedSpatialization = InText; } OnPluginSelected(bSelectedManualEntry ? ManualSpatializationEntry->ToString() : InText->ToString(), PropertyHandle); break; case EAudioPlugin::REVERB: if (bSelectedManualEntry) { SelectedReverb = ManualReverbEntry; } else { SelectedReverb = InText; } OnPluginSelected(bSelectedManualEntry ? ManualReverbEntry->ToString() : InText->ToString(), PropertyHandle); break; case EAudioPlugin::OCCLUSION: if (bSelectedManualEntry) { SelectedOcclusion = ManualOcclusionEntry; } else { SelectedOcclusion = InText; } OnPluginSelected((bSelectedManualEntry ? ManualOcclusionEntry->ToString() : InText->ToString()), PropertyHandle); break; case EAudioPlugin::SOURCEDATAOVERRIDE: if (bSelectedManualEntry) { SelectedSourceDataOverride = ManualSourceDataOverrideEntry; } else { SelectedSourceDataOverride = InText; } OnPluginSelected((bSelectedManualEntry ? ManualSourceDataOverrideEntry->ToString() : InText->ToString()), PropertyHandle); break; default: break; } });
255 Объявляет — const TSharedRef<SWidget> NewWidget = SNew(SComboButton) .ContentPadding(FMargin(0, 0, 5, 0)) .ToolTipText(TooltipText) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0, 0, 5, 0)) [ EditableTextBox ] ] .MenuContent() [ ComboBox ];
272 Возвращает NewWidget
```

<a id="sym-935191"></a>

## FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget::__anon97edafc50102

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 173 · function

```
FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget::__anon97edafc50102()
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this, AudioPluginType]
173 Возвращает OnGetPluginText(AudioPluginType)
```

<a id="sym-935192"></a>

## FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget::__anon97edafc50202

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 183 · function

```
FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget::__anon97edafc50202(TSharedPtr<FText> InItem, const TSharedRef< class STableViewBase >& Owner)
```

Лямбда AST · строки 183–189

```
182 Захват лямбды — []
184 Возвращает SNew(STableRow<TSharedPtr<FText>>, Owner) .Padding(FMargin(16, 4, 16, 4)) [ SNew(STextBlock).Text(*InItem) ]
```

<a id="sym-935193"></a>

## FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget::__anon97edafc50302

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 191 · function

```
FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget::__anon97edafc50302(TSharedPtr<FText> InText, ESelectInfo::Type)
```

Лямбда AST · строки 191–251

```
190 Захват лямбды — [this, AudioPluginType, PropertyHandle]
192 Объявляет — const bool bSelectedManualEntry = (InText->ToString() == FString(ManualEntryItem));
194 Выбор ветви — switch (AudioPluginType)
196   Ветка EAudioPlugin::SPATIALIZATION
197     Если (bSelectedManualEntry)
199       Записывает в SelectedSpatialization значение ManualSpatializationEntry
201     Иначе
203       Записывает в SelectedSpatialization значение InText
206     Вызывает OnPluginSelected(bSelectedManualEntry ? ManualSpatializationEntry->ToString() : InText->ToString(), PropertyHandle)
207     Выходит из ближайшего цикла или switch — break;
209   Ветка EAudioPlugin::REVERB
210     Если (bSelectedManualEntry)
212       Записывает в SelectedReverb значение ManualReverbEntry
214     Иначе
216       Записывает в SelectedReverb значение InText
219     Вызывает OnPluginSelected(bSelectedManualEntry ? ManualReverbEntry->ToString() : InText->ToString(), PropertyHandle)
220     Выходит из ближайшего цикла или switch — break;
222   Ветка EAudioPlugin::OCCLUSION
223     Если (bSelectedManualEntry)
225       Записывает в SelectedOcclusion значение ManualOcclusionEntry
227     Иначе
229       Записывает в SelectedOcclusion значение InText
232     Вызывает OnPluginSelected((bSelectedManualEntry ? ManualOcclusionEntry->ToString() : InText->ToString()), PropertyHandle)
233     Выходит из ближайшего цикла или switch — break;
235   Ветка EAudioPlugin::SOURCEDATAOVERRIDE
236     Если (bSelectedManualEntry)
238       Записывает в SelectedSourceDataOverride значение ManualSourceDataOverrideEntry
240     Иначе
242       Записывает в SelectedSourceDataOverride значение InText
245     Вызывает OnPluginSelected((bSelectedManualEntry ? ManualSourceDataOverrideEntry->ToString() : InText->ToString()), PropertyHandle)
246     Выходит из ближайшего цикла или switch — break;
248   Ветка default
249     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-935194"></a>

## FAudioPluginWidgetManager::BuildAudioCategory

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 275 · function

```
void FAudioPluginWidgetManager::BuildAudioCategory(IDetailLayoutBuilder & DetailLayout,const FString & PlatformName,const UStruct * ClassOuterMost)
```

AST · строки 275–378

```
277 Объявляет — IDetailCategoryBuilder& AudioCategory = DetailLayout.EditCategory(TEXT("Audio"));
279 Объявляет — TSharedPtr<IPropertyHandle> AudioSpatializationPropertyHandle = DetailLayout.GetProperty("SpatializationPlugin", ClassOuterMost);
280 Объявляет — IDetailPropertyRow& AudioSpatializationPropertyRow = AudioCategory.AddProperty(AudioSpatializationPropertyHandle);
282 Операция — AudioSpatializationPropertyRow.CustomWidget() .NameContent() [ AudioSpatializationPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ MakeAudioPluginSelectorWidget(AudioSpatializationPropertyHandle, EAudioPlugin::SPATIALIZATION, PlatformName) ]
294 Объявляет — TSharedPtr<IPropertyHandle> AudioReverbPropertyHandle = DetailLayout.GetProperty("ReverbPlugin", ClassOuterMost);
295 Объявляет — IDetailPropertyRow& AudioReverbPropertyRow = AudioCategory.AddProperty(AudioReverbPropertyHandle);
297 Операция — AudioReverbPropertyRow.CustomWidget() .NameContent() [ AudioReverbPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ MakeAudioPluginSelectorWidget(AudioReverbPropertyHandle, EAudioPlugin::REVERB, PlatformName) ]
309 Объявляет — TSharedPtr<IPropertyHandle> AudioOcclusionPropertyHandle = DetailLayout.GetProperty("OcclusionPlugin", ClassOuterMost);
310 Объявляет — IDetailPropertyRow& AudioOcclusionPropertyRow = AudioCategory.AddProperty(AudioOcclusionPropertyHandle);
312 Операция — AudioOcclusionPropertyRow.CustomWidget() .NameContent() [ AudioOcclusionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ MakeAudioPluginSelectorWidget(AudioOcclusionPropertyHandle, EAudioPlugin::OCCLUSION, PlatformName) ]
324 Объявляет — TSharedPtr<IPropertyHandle> AudioPropagationPropertyHandle = DetailLayout.GetProperty("SourceDataOverridePlugin", ClassOuterMost);
325 Объявляет — IDetailPropertyRow& AudioPropagationPropertyRow = AudioCategory.AddProperty(AudioPropagationPropertyHandle);
327 Операция — AudioPropagationPropertyRow.CustomWidget() .NameContent() [ AudioPropagationPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ MakeAudioPluginSelectorWidget(AudioPropagationPropertyHandle, EAudioPlugin::SOURCEDATAOVERRIDE, PlatformName) ]
340 Объявляет — TSharedPtr<IPropertyHandle> SoundQualityNamePropHandle = DetailLayout.GetProperty("SoundCueCookQualityIndex", ClassOuterMost);
341 Вызывает ensure(SoundQualityNamePropHandle.IsValid())
342 Объявляет — IDetailPropertyRow& SoundQualityNamePropRow = AudioCategory.AddProperty(SoundQualityNamePropHandle);
344 Операция — SoundQualityNamePropRow.CustomWidget() .NameContent() [ SoundQualityNamePropHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(500.0f) .MinDesiredWidth(100.0f) [ PropertyCustomizationHelpers::MakePropertyComboBox( SoundQualityNamePropHandle, FOnGetPropertyComboBoxStrings::CreateLambda([](TArray<TSharedPtr<FString>>& OutComboBoxStrings, TArray<TSharedPtr<SToolTip>>& OutToolTips, TArray<bool>& OutRestrictedItems) -> void { for (const FAudioQualitySettings& i : GetDefault<UAudioSettings>()->QualityLevels) { OutComboBoxStrings.Add(MakeShared<FString>(i.DisplayName.ToString())); OutRestrictedItems.Add(false); OutToolTips.Add(SNew(SToolTip).Text(i.DisplayName)); } }), FOnGetPropertyComboBoxValue::CreateLambda([SoundQualityNamePropHandle]() -> FString { int32 IndexVal = INDEX_NONE; SoundQualityNamePropHandle->GetValue(IndexVal); return GetDefault<UAudioSettings>()->FindQualityNameByIndex(IndexVal); }), FOnPropertyComboBoxValueSelected::CreateLambda([SoundQualityNamePropHandle](FString Value) -> void { const TArray<FAudioQualitySettings>& Values = GetDefault<UAudioSettings>()->QualityLevels; int32 Index = Values.IndexOfByPredicate([TextValue = FText::FromString(Value)](const FAudioQualitySettings& i) -> bool { return i.DisplayName.CompareTo(TextValue) == 0; }); SoundQualityNamePropHandle->SetValue(Index); }) ) ]
```

<a id="sym-935195"></a>

## FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50402

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 356 · function

```
void FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50402(TArray<TSharedPtr<FString>>& OutComboBoxStrings, TArray<TSharedPtr<SToolTip>>& OutToolTips, TArray<bool>& OutRestrictedItems)
```

Лямбда AST · строки 356–363

```
355 Захват лямбды — []
357 Перебор — for (const FAudioQualitySettings& i : GetDefault<UAudioSettings>()->QualityLevels)
359   Вызывает OutComboBoxStrings.Add(MakeShared<FString>(i.DisplayName.ToString()))
360   Вызывает OutRestrictedItems.Add(false)
361   Вызывает OutToolTips.Add(SNew(SToolTip).Text(i.DisplayName))
```

<a id="sym-935196"></a>

## FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50502

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 365 · function

```
FString FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50502()
```

Лямбда AST · строки 365–369

```
364 Захват лямбды — [SoundQualityNamePropHandle]
366 Объявляет — int32 IndexVal = INDEX_NONE;
367 Вызывает SoundQualityNamePropHandle->GetValue(IndexVal)
368 Возвращает GetDefault<UAudioSettings>()->FindQualityNameByIndex(IndexVal)
```

<a id="sym-935197"></a>

## FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50602

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 371 · function

```
void FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50602(FString Value)
```

Лямбда AST · строки 371–375

```
370 Захват лямбды — [SoundQualityNamePropHandle]
372 Объявляет — const TArray<FAudioQualitySettings>& Values = GetDefault<UAudioSettings>()->QualityLevels;
373 Объявляет — int32 Index = Values.IndexOfByPredicate([TextValue = FText::FromString(Value)](const FAudioQualitySettings& i) -> bool { return i.DisplayName.CompareTo(TextValue) == 0; });
374 Вызывает SoundQualityNamePropHandle->SetValue(Index)
```

<a id="sym-935198"></a>

## FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50602::__anon97edafc50702

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 373 · function

```
bool FAudioPluginWidgetManager::BuildAudioCategory::__anon97edafc50602::__anon97edafc50702(const FAudioQualitySettings& i)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [TextValue = FText::FromString(Value)]
373 Возвращает i.DisplayName.CompareTo(TextValue) == 0
```

<a id="sym-935199"></a>

## FAudioPluginWidgetManager::OnPluginSelected

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 380 · function

```
void FAudioPluginWidgetManager::OnPluginSelected(FString PluginName,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Передаёт управление PropertyHandle->SetValue с аргументами PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает PropertyHandle->SetValue(PluginName)
```

<a id="sym-935200"></a>

## FAudioPluginWidgetManager::OnPluginTextCommitted

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 385 · function

```
void FAudioPluginWidgetManager::OnPluginTextCommitted(const FText & InText,ETextCommit::Type CommitType,EAudioPlugin AudioPluginType,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 385–414

```
387 Выбор ветви — switch (AudioPluginType)
389   Ветка EAudioPlugin::SPATIALIZATION
390     Записывает в *ManualSpatializationEntry значение InText
391     Записывает в SelectedSpatialization значение ManualSpatializationEntry
392     Выходит из ближайшего цикла или switch — break;
394   Ветка EAudioPlugin::REVERB
395     Записывает в *ManualReverbEntry значение InText
396     Записывает в SelectedReverb значение ManualReverbEntry
397     Выходит из ближайшего цикла или switch — break;
399   Ветка EAudioPlugin::OCCLUSION
400     Записывает в *ManualOcclusionEntry значение InText
401     Записывает в SelectedOcclusion значение ManualOcclusionEntry
402     Выходит из ближайшего цикла или switch — break;
404   Ветка EAudioPlugin::SOURCEDATAOVERRIDE
405     Записывает в *ManualSourceDataOverrideEntry значение InText
406     Записывает в SelectedSourceDataOverride значение ManualSourceDataOverrideEntry
407     Выходит из ближайшего цикла или switch — break;
409   Ветка default
410     Выходит из ближайшего цикла или switch — break;
413 Вызывает OnPluginSelected(InText.ToString(), PropertyHandle)
```

<a id="sym-935201"></a>

## FAudioPluginWidgetManager::OnGetPluginText

Source/Developer/AudioSettingsEditor/Private/TargetPlatformAudioCustomization.cpp, строка 416 · function

```
FText FAudioPluginWidgetManager::OnGetPluginText(EAudioPlugin AudioPluginType)
```

AST · строки 416–435

```
418 Выбор ветви — switch (AudioPluginType)
420   Ветка EAudioPlugin::SPATIALIZATION
421     Возвращает *SelectedSpatialization
423   Ветка EAudioPlugin::REVERB
424     Возвращает *SelectedReverb
426   Ветка EAudioPlugin::OCCLUSION
427     Возвращает *SelectedOcclusion
429   Ветка EAudioPlugin::SOURCEDATAOVERRIDE
430     Возвращает *SelectedSourceDataOverride
432   Ветка default
433     Возвращает FText::FromString(FString(TEXT("ERROR")))
```

<a id="sym-935202"></a>

## FAudioPluginWidgetManager::FAudioPluginWidgetManager

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 16 · prototype

```
UE_API FAudioPluginWidgetManager::FAudioPluginWidgetManager()
```

[Разбор связанной реализации](symbols-0936.md#sym-935188)

<a id="sym-935203"></a>

## FAudioPluginWidgetManager::~FAudioPluginWidgetManager

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 17 · prototype

```
UE_API FAudioPluginWidgetManager::~FAudioPluginWidgetManager()
```

[Разбор связанной реализации](symbols-0936.md#sym-935189)

<a id="sym-935204"></a>

## FAudioPluginWidgetManager::BuildAudioCategory

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 20 · prototype

```
UE_API void FAudioPluginWidgetManager::BuildAudioCategory(IDetailLayoutBuilder & DetailLayout,const FString & PlatformName,const UStruct * ClassOuterMost=nullptr)
```

[Разбор связанной реализации](symbols-0936.md#sym-935194)

Комментарий исходника

```
Builds out the audio category for a specific audio section for a platform settings page.
```

<a id="sym-935205"></a>

## FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 23 · prototype

```
UE_API TSharedRef<SWidget> FAudioPluginWidgetManager::MakeAudioPluginSelectorWidget(const TSharedPtr<IPropertyHandle> & PropertyHandle,EAudioPlugin AudioPluginType,const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0936.md#sym-935190)

Комментарий исходника

```
Creates widget from a scan of loaded audio plugins for an individual plugin type.
```

<a id="sym-935206"></a>

## FAudioPluginWidgetManager::OnPluginSelected

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 27 · prototype

```
UE_API void FAudioPluginWidgetManager::OnPluginSelected(FString PluginName,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0936.md#sym-935199)

Комментарий исходника

```
Handles when a new plugin is selected.
```

<a id="sym-935207"></a>

## FAudioPluginWidgetManager::OnPluginTextCommitted

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 29 · prototype

```
UE_API void FAudioPluginWidgetManager::OnPluginTextCommitted(const FText & InText,ETextCommit::Type CommitType,EAudioPlugin AudioPluginType,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0936.md#sym-935200)

<a id="sym-935208"></a>

## FAudioPluginWidgetManager::OnGetPluginText

Source/Developer/AudioSettingsEditor/Public/TargetPlatformAudioCustomization.h, строка 31 · prototype

```
UE_API FText FAudioPluginWidgetManager::OnGetPluginText(EAudioPlugin AudioPluginType)
```

[Разбор связанной реализации](symbols-0936.md#sym-935201)

<a id="sym-935209"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationCommandLine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-935210"></a>

## FAutomationExecCmd::FAutomationExecCmd

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 50 · function

```
FAutomationExecCmd::FAutomationExecCmd()
```

AST · строки 50–56

```
52 Записывает в DelayTimer значение DefaultDelayTimer
53 Записывает в FindWorkersTimeout значение DefaultFindWorkersTimeout
54 Записывает в FindWorkerAttempts значение 0
55 Записывает в TestCount значение 0
```

<a id="sym-935211"></a>

## FAutomationExecCmd::Init

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 58 · function

```
void FAutomationExecCmd::Init()
```

AST · строки 58–90

```
60 Записывает в SessionID значение FApp::GetSessionId()
63 Записывает в AutomationTestState значение EAutomationTestState::Initializing
64 Записывает в DelayTimer значение DefaultDelayTimer
67 Объявляет — IAutomationControllerModule* AutomationControllerModule = &FModuleManager::LoadModuleChecked<IAutomationControllerModule>("AutomationController");
68 Записывает в AutomationController значение AutomationControllerModule->GetAutomationController()
70 Вызывает AutomationController->Init()
71 Вызывает FAutomationTestFramework::Get().LoadTestTagMappings()
74 Объявляет — const bool bFullSizeScreenshots = FParse::Param(FCommandLine::Get(), TEXT("FullSizeScreenshots"));
75 Объявляет — const bool bSendAnalytics = FParse::Param(FCommandLine::Get(), TEXT("SendAutomationAnalytics"));
78 Если (!TestsRefreshedHandle.IsValid())
79   Записывает в TestsRefreshedHandle значение AutomationController->OnTestsRefreshed().AddRaw(this, &FAutomationExecCmd::HandleRefreshTestCallback)
82 Если (!TickHandler.IsValid())
83   Записывает в TickHandler значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FAutomationExecCmd::Tick))
86 Объявляет — int32 NumTestLoops = 1;
87 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TestLoops="), NumTestLoops)
88 Вызывает AutomationController->SetNumPasses(NumTestLoops)
89 Вызывает SetUpFilterMapping()
```

<a id="sym-935212"></a>

## FAutomationExecCmd::SetUpFilterMapping

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 92 · function

```
void FAutomationExecCmd::SetUpFilterMapping()
```

AST · строки 92–103

```
94 Вызывает FilterMaps.Empty()
95 Вызывает FilterMaps.Add("Engine", EAutomationTestFlags::EngineFilter)
96 Вызывает FilterMaps.Add("Smoke", EAutomationTestFlags::SmokeFilter)
97 Вызывает FilterMaps.Add("Stress", EAutomationTestFlags::StressFilter)
98 Вызывает FilterMaps.Add("Perf", EAutomationTestFlags::PerfFilter)
99 Вызывает FilterMaps.Add("Product", EAutomationTestFlags::ProductFilter)
100 Вызывает FilterMaps.Add("Standard", EAutomationTestFlags::SmokeFilter | EAutomationTestFlags::EngineFilter | EAutomationTestFlags::ProductFilter | EAutomationTestFlags::PerfFilter)
101 Вызывает FilterMaps.Add("Negative", EAutomationTestFlags::NegativeFilter)
102 Вызывает FilterMaps.Add("All", EAutomationTestFlags_FilterMask)
```

<a id="sym-935213"></a>

## FAutomationExecCmd::Shutdown

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 105 · function

```
void FAutomationExecCmd::Shutdown()
```

AST · строки 105–115

```
107 Объявляет — IAutomationControllerModule* AutomationControllerModule = FModuleManager::GetModulePtr<IAutomationControllerModule>("AutomationController");
108 Если ( AutomationControllerModule )
110   Записывает в AutomationController значение AutomationControllerModule->GetAutomationController()
111   Вызывает AutomationController->OnTestsRefreshed().RemoveAll(this)
114 Вызывает FTSTicker::RemoveTicker(TickHandler)
```

<a id="sym-935214"></a>

## FAutomationExecCmd::IsTestingComplete

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 117 · function

```
bool FAutomationExecCmd::IsTestingComplete()
```

AST · строки 117–127

```
120 Если ((AutomationController->GetTestState() != EAutomationControllerModuleState::Running) && (AutomationTestState == EAutomationTestState::Complete) && (AutomationCommandQueue.Num() == 0))
122   Вызывает UE_LOGF(LogAutomationCommandLine, Display, "...Automation Test Queue Empty %d tests performed.", TestCount)
123   Записывает в TestCount значение 0
124   Возвращает true
126 Возвращает false
```

<a id="sym-935215"></a>

## FAutomationExecCmd::GenerateTestNamesFromCommandLine

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 129 · function

```
void FAutomationExecCmd::GenerateTestNamesFromCommandLine(TSharedPtr<AutomationFilterCollection> InFilters,TArray<FString> & OutFilteredTestNames)
```

AST · строки 129–241

```
131 Вызывает OutFilteredTestNames.Empty()
134 Объявляет — TArray<FString> ArgumentNames;
135 Вызывает StringCommand.ParseIntoArray(ArgumentNames, TEXT("+"), true)
138 Объявляет — UAutomationControllerSettings* Settings = UAutomationControllerSettings::StaticClass()->GetDefaultObject<UAutomationControllerSettings>();
144 Объявляет — FAutomationGroupFilter* FilterAny = new FAutomationGroupFilter();
145 Объявляет — TArray<FAutomatedTestFilter> FiltersList;
146 Цикл — for (int32 ArgumentIndex = 0; ArgumentIndex < ArgumentNames.Num(); ++ArgumentIndex)
148   Объявляет — const FString GroupPrefix = TEXT("Group:");
149   Объявляет — const FString FilterPrefix = TEXT("StartsWith:");
151   Объявляет — FString ArgumentName = ArgumentNames[ArgumentIndex].TrimStartAndEnd();
154   Если (ArgumentName.StartsWith(FilterPrefix))
156     Объявляет — FString FilterName = ArgumentName.RightChop(FilterPrefix.Len()).TrimStart();
158     Если (FilterName.EndsWith(TEXT(".")) == false)
160       Обновляет FilterName операцией += с TEXT(".")
163     Объявляет — FAutomatedTestFilter StartsWithFilter(FilterName, true, false);
165     Если (!TagFilter.IsEmpty())
167       Записывает в StartsWithFilter.Tags значение GetTestTagFilter(TagFilter)
170     Вызывает FiltersList.Add(StartsWithFilter)
172   Иначе
172     Если (ArgumentName.StartsWith(GroupPrefix))
175       Объявляет — FString GroupName = ArgumentName.RightChop(GroupPrefix.Len()).TrimStart();
177       Объявляет — bool FoundGroup = false;
179       Цикл — for (int32 i = 0; i < Settings->Groups.Num(); ++i)
181         Объявляет — FAutomatedTestGroup* GroupEntry = &(Settings->Groups[i]);
182         Если (GroupEntry && GroupEntry->Name == GroupName)
184           Записывает в FoundGroup значение true
186           Если (GroupEntry->Filters.Num() > 0)
188             Если (!TagFilter.IsEmpty())
190               Объявляет — auto TagsFilter = GetTestTagFilter(TagFilter);
191               Цикл — for (int32 j = 0; j < GroupEntry->Filters.Num(); ++j)
193                 Объявляет — FAutomatedTestFilter* Filter = &(GroupEntry->Filters[j]);
194                 Записывает в Filter->Tags значение TagsFilter
197             Вызывает FiltersList.Append(GroupEntry->Filters)
199           Иначе
201             Вызывает UE_LOGF(LogAutomationCommandLine, Warning, "Group %ls contains no filters", *GroupName)
206       Если (!FoundGroup)
208         Вызывает UE_LOGF(LogAutomationCommandLine, Error, "No matching group named %ls", *GroupName)
211     Иначе
213       Объявляет — bool bMatchFromStart = false;
214       Объявляет — bool bMatchFromEnd = false;
216       Если (ArgumentName.StartsWith("^"))
218         Записывает в bMatchFromStart значение true
219         Вызывает ArgumentName.RightChopInline(1)
221       Если (ArgumentName.EndsWith("$"))
223         Записывает в bMatchFromEnd значение true
224         Вызывает ArgumentName.LeftChopInline(1)
227       Вызывает FiltersList.Add(FAutomatedTestFilter(ArgumentName, bMatchFromStart, bMatchFromEnd))
231 Если (!FiltersList.IsEmpty())
233   Вызывает FilterAny->SetFilters(FiltersList)
234   Вызывает InFilters->Add(MakeShareable(FilterAny))
237   Вызывает AutomationController->SetFilter(InFilters)
239   Вызывает AutomationController->GetFilteredTestNames(OutFilteredTestNames)
```

<a id="sym-935216"></a>

## FAutomationExecCmd::FindWorkers

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 243 · function

```
void FAutomationExecCmd::FindWorkers(float DeltaTime)
```

AST · строки 243–255

```
245 Обновляет DelayTimer операцией -= с DeltaTime
247 Если (DelayTimer <= 0)
250   Вызывает AutomationController->RequestAvailableWorkers(SessionID)
251   Записывает в AutomationTestState значение EAutomationTestState::RequestTests
252   Записывает в FindWorkersTimeout значение DefaultFindWorkersTimeout
253   Операция — FindWorkerAttempts++
```

<a id="sym-935217"></a>

## FAutomationExecCmd::RequestTests

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 257 · function

```
void FAutomationExecCmd::RequestTests(float DeltaTime)
```

AST · строки 257–266

```
259 Обновляет FindWorkersTimeout операцией -= с DeltaTime
261 Если (FindWorkersTimeout <= 0)
264   Вызывает HandleRefreshTimeout()
```

<a id="sym-935218"></a>

## FAutomationExecCmd::HandleRefreshTimeout

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 268 · function

```
void FAutomationExecCmd::HandleRefreshTimeout()
```

AST · строки 268–282

```
270 Объявляет — const float TimeOut = GetDefault<UAutomationControllerSettings>()->GameInstanceLostTimerSeconds;
271 Если (FindWorkerAttempts * DefaultFindWorkersTimeout >= TimeOut)
273   Вызывает LogCommandLineError(FString::Printf(TEXT("Failed to find workers after %.02f seconds. Giving up"), TimeOut))
274   Записывает в AutomationTestState значение EAutomationTestState::Complete
276 Иначе
279   Вызывает UE_LOGF(LogAutomationCommandLine, Log, "Can't find any workers! Searching again")
280   Записывает в AutomationTestState значение EAutomationTestState::FindWorkers
```

<a id="sym-935219"></a>

## FAutomationExecCmd::ApplyCVarTagFilter

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 284 · function

```
void FAutomationExecCmd::ApplyCVarTagFilter(TSharedPtr<AutomationFilterCollection> AutomationFilters)
```

AST · строки 284–299

```
286 Если (IConsoleVariable* TagCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Automation.TestTagGlobalFilter")))
288   Объявляет — FString TagFilterValue = TagCVar->GetString();
289   Если (!TagFilterValue.IsEmpty())
291     Вызывает FAutomationTestFramework::Get().LoadTestTagMappings()
293     Вызывает UE_LOGF(LogAutomationCommandLine, Display, "Applying Automation Test tag filter '%ls'", *TagFilterValue)
294     Объявляет — FAutomationGroupFilter* FilterTags = new FAutomationGroupFilter();
295     Вызывает FilterTags->SetTagFilter(GetTestTagFilter(TagFilterValue))
296     Вызывает AutomationFilters->Add(MakeShareable(FilterTags))
```

<a id="sym-935220"></a>

## FAutomationExecCmd::GetTestTagFilter

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 301 · function

```
TArray<FAutomatedTestTagFilter> FAutomationExecCmd::GetTestTagFilter(FString InTagFilter)
```

AST · строки 301–306

```
303 Объявляет — TArray<FAutomatedTestTagFilter> TagList;
304 Вызывает TagList.Add(FAutomatedTestTagFilter(InTagFilter))
305 Возвращает TagList
```

<a id="sym-935221"></a>

## FAutomationExecCmd::HandleRefreshTestCallback

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 308 · function

```
void FAutomationExecCmd::HandleRefreshTestCallback()
```

AST · строки 308–423

```
310 Объявляет — TArray<FString> FilteredTestNames;
314 Если (AutomationController->GetNumDeviceClusters() == 0 || AutomationTestState != EAutomationTestState::RequestTests)
316   Вызывает UE_LOGF(LogAutomationCommandLine, Log, "Ignoring refresh from ControllerManager. NumDeviceClusters=%d, CurrentState=%d", AutomationController->GetNumDeviceClusters(), int(AutomationTestState))
317   Завершает вызов без значения
322 Объявляет — TSharedPtr <AutomationFilterCollection> AutomationFilters = MakeShareable(new AutomationFilterCollection());
323 Вызывает ApplyCVarTagFilter(AutomationFilters)
324 Вызывает AutomationController->SetFilter(AutomationFilters)
325 Вызывает AutomationController->SetVisibleTestsEnabled(true)
326 Вызывает AutomationController->GetEnabledTestNames(FilteredTestNames)
329 Объявляет — bool bRunTests = false;
331 Если (AutomationCommand == EAutomationCommand::ListAllTests)
333   Вызывает UE_LOGF(LogAutomationCommandLine, Display, "Found %d Automation Tests", FilteredTestNames.Num())
334   Перебор — for ( const FString& TestName : FilteredTestNames)
336     Вызывает UE_LOGF(LogAutomationCommandLine, Display, "\t'%ls'", *TestName)
340   Записывает в AutomationTestState значение EAutomationTestState::Complete
342 Иначе
342   Если (AutomationCommand == EAutomationCommand::RunCommandLineTests)
344     Вызывает GenerateTestNamesFromCommandLine(AutomationFilters, FilteredTestNames)
346     Если (FilteredTestNames.Num() == 0)
348       Если (bAllowZeroTestResults)
350         Вызывает UE_LOGF(LogAutomationCommandLine, Warning, "No automation tests matched '%ls'", *StringCommand)
352       Иначе
354         Вызывает LogCommandLineError(FString::Printf(TEXT("No automation tests matched '%s'"), *StringCommand))
357     Иначе
359       Вызывает UE_LOGF(LogAutomationCommandLine, Display, "Found %d automation tests based on '%ls'", FilteredTestNames.Num(), *StringCommand)
362     Перебор — for ( const FString& TestName : FilteredTestNames )
364       Вызывает UE_LOGF(LogAutomationCommandLine, Display, "\t%ls", *TestName)
367     Если (FilteredTestNames.Num())
369       Записывает в bRunTests значение true
371     Иначе
373       Записывает в AutomationTestState значение EAutomationTestState::Complete
376   Иначе
376     Если (AutomationCommand == EAutomationCommand::RunFilter)
378       Если (FilterMaps.Contains(StringCommand))
380         Вызывает UE_LOGF(LogAutomationCommandLine, Display, "Running %i Automation Tests", FilteredTestNames.Num())
381         Если (FilteredTestNames.Num() > 0)
383           Записывает в bRunTests значение true
385         Иначе
387           Записывает в AutomationTestState значение EAutomationTestState::Complete
390       Иначе
392         Записывает в AutomationTestState значение EAutomationTestState::Complete
393         Вызывает UE_LOGF(LogAutomationCommandLine, Display, "%ls is not a valid flag to filter on! Valid options are: ", *StringCommand)
394         Объявляет — TArray<FString> FlagNames;
395         Вызывает FilterMaps.GetKeys(FlagNames)
396         Цикл — for (int i = 0; i < FlagNames.Num(); i++)
398           Вызывает UE_LOGF(LogAutomationCommandLine, Display, "\t%ls", *FlagNames[i])
402     Иначе
402       Если (AutomationCommand == EAutomationCommand::RunAll)
404         Записывает в bRunTests значение true
407 Если (bRunTests)
409   Вызывает AutomationController->StopTests()
410   Вызывает AutomationController->SetEnabledTests(FilteredTestNames)
411   Записывает в TestCount значение FilteredTestNames.Num()
415   Вызывает AutomationController->OnTestsRefreshed().Remove(TestsRefreshedHandle)
416   Вызывает TestsRefreshedHandle.Reset()
418   Вызывает AutomationController->RunTests()
421   Записывает в AutomationTestState значение EAutomationTestState::DoingRequestedWork
```

<a id="sym-935222"></a>

## FAutomationExecCmd::MonitorTests

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 425 · function

```
void FAutomationExecCmd::MonitorTests()
```

AST · строки 425–432

```
427 Если (AutomationController->GetTestState() != EAutomationControllerModuleState::Running)
430   Записывает в AutomationTestState значение EAutomationTestState::Complete
```

<a id="sym-935223"></a>

## FAutomationExecCmd::Tick

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 434 · function

```
bool FAutomationExecCmd::Tick(float DeltaTime)
```

AST · строки 434–526

```
436 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAutomationExecCmd_Tick)
439 Вызывает AutomationController->Tick()
442 Выбор ветви — switch (AutomationTestState)
444   Ветка EAutomationTestState::Initializing
446     Если (AutomationController->IsReadyForTests())
448       Записывает в AutomationTestState значение EAutomationTestState::Idle
449       Вызывает UE_LOGF(LogAutomationCommandLine, Display, "Ready to start automation")
451     Записывает в FindWorkerAttempts значение 0
452     Выходит из ближайшего цикла или switch — break;
454   Ветка EAutomationTestState::FindWorkers
456     Вызывает FindWorkers(DeltaTime)
457     Выходит из ближайшего цикла или switch — break;
459   Ветка EAutomationTestState::RequestTests
461     Вызывает RequestTests(DeltaTime)
462     Выходит из ближайшего цикла или switch — break;
464   Ветка EAutomationTestState::DoingRequestedWork
466     Вызывает MonitorTests()
467     Выходит из ближайшего цикла или switch — break;
469   Ветка EAutomationTestState::Complete
470   Ветка EAutomationTestState::Idle
471   Ветка default
474     Если (AutomationCommandQueue.Num())
476       Записывает в AutomationCommand значение AutomationCommandQueue[0]
477       Вызывает AutomationCommandQueue.RemoveAt(0)
478       Если (AutomationCommand == EAutomationCommand::Quit || AutomationCommand == EAutomationCommand::SoftQuit)
480         Если (AutomationCommandQueue.IsValidIndex(0) && !IsQuitQueued())
483           Вызывает AutomationCommandQueue.Add(AutomationCommand)
484           Выходит из ближайшего цикла или switch — break;
487       Записывает в AutomationTestState значение EAutomationTestState::FindWorkers
491     Если (AutomationCommand == EAutomationCommand::Quit || AutomationCommand == EAutomationCommand::SoftQuit)
493       Если (!GIsCriticalError)
495         Если (AutomationController->ReportsHaveErrors() || Errors.Num())
497           Вызывает UE_LOGF(LogAutomationCommandLine, Display, "Setting GIsCriticalError due to test failures (will cause non-zero exit code).")
498           Записывает в GIsCriticalError значение true
501       Вызывает UE_LOGF(LogAutomationCommandLine, Log, "Shutting down. GIsCriticalError=%d", GIsCriticalError ? 1 : 0)
503       Вызывает UE_LOGF(LogAutomationCommandLine, Display, "**** TEST COMPLETE. EXIT CODE: %d ****", GIsCriticalError ? -1 : 0)
504       Вызывает FPlatformMisc::RequestExitWithStatus(AutomationCommand == EAutomationCommand::SoftQuit ? false : true, GIsCriticalError ? -1 : 0)
506       Записывает в AutomationTestState значение EAutomationTestState::Complete
508     Иначе
508       Если (!IsAboutToRunTest())
511         Если (!TestsRefreshedHandle.IsValid())
512           Записывает в TestsRefreshedHandle значение AutomationController->OnTestsRefreshed().AddRaw(this, &FAutomationExecCmd::HandleRefreshTestCallback)
515     Выходит из ближайшего цикла или switch — break;
519 Если (IsTestingComplete())
521   Записывает в AutomationTestState значение EAutomationTestState::Idle
522   Вызывает TickHandler.Reset()
523   Возвращает false
525 Возвращает true
```

<a id="sym-935224"></a>

## FAutomationExecCmd::IsRunTestQueued

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 528 · function

```
bool FAutomationExecCmd::IsRunTestQueued()
```

AST · строки 528–541

```
530 Перебор — for (auto Command : AutomationCommandQueue)
532   Если (Command == EAutomationCommand::RunCommandLineTests || Command == EAutomationCommand::RunAll || Command == EAutomationCommand::RunFilter)
536     Возвращает true
540 Возвращает false
```

<a id="sym-935225"></a>

## FAutomationExecCmd::IsAboutToRunTest

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 543 · function

```
bool FAutomationExecCmd::IsAboutToRunTest()
```

AST · строки 543–548

```
545 Возвращает (AutomationCommand == EAutomationCommand::RunCommandLineTests || AutomationCommand == EAutomationCommand::RunAll || AutomationCommand == EAutomationCommand::RunFilter)
```

<a id="sym-935226"></a>

## FAutomationExecCmd::IsQuitQueued

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 550 · function

```
bool FAutomationExecCmd::IsQuitQueued()
```

AST · строки 550–562

```
552 Перебор — for (auto Command : AutomationCommandQueue)
554   Если (Command == EAutomationCommand::Quit || Command == EAutomationCommand::SoftQuit)
557     Возвращает true
561 Возвращает false
```

<a id="sym-935227"></a>

## FAutomationExecCmd::Exec_Dev

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 566 · function

```
bool FAutomationExecCmd::Exec_Dev(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 566–811

```
568 Объявляет — bool bHandled = false;
570 Если (FParse::Command(&Cmd, TEXT("Automation")))
573   Если (FString(Cmd).StartsWith(TEXT(".")))
575     Возвращает false
579   Объявляет — FString FlagToUse = "";
581   Объявляет — TArray<FString> CommandList;
582   Вызывает FString(Cmd).ParseIntoArray(CommandList, TEXT(";"), true)
584   Вызывает Init()
587   Записывает в bHandled значение true
589   Цикл — for (int CommandIndex = 0; CommandIndex < CommandList.Num(); ++CommandIndex)
591     Объявляет — const TCHAR* TempCmd = *CommandList[CommandIndex];
592     Если (FParse::Command(&TempCmd, TEXT("StartRemoteSession")))
594       Объявляет — FString SessionString = TempCmd;
595       Если (!FGuid::Parse(SessionString, SessionID))
597         Вызывает Ar.Logf(TEXT("Automation: %s is not a valid session guid!"), *SessionString)
598         Записывает в bHandled значение false
599         Выходит из ближайшего цикла или switch — break;
602     Иначе
602       Если (FParse::Command(&TempCmd, TEXT("List")))
604         Вызывает AutomationCommandQueue.Add(EAutomationCommand::ListAllTests)
606       Иначе
606         Если (FParse::Command(&TempCmd, TEXT("Now")))
608           Записывает в DelayTimer значение 0.0f
610         Иначе
610           Если (FParse::Command(&TempCmd, TEXT("RunTests")) || FParse::Command(&TempCmd, TEXT("RunTest")))
612             Если (FParse::Command(&TempCmd, TEXT("Now")))
614               Записывает в DelayTimer значение 0.0f
615               Переходит к следующей итерации — continue;
619             Если (IsRunTestQueued())
621               Вызывает Ar.Logf(TEXT("Automation: A test run is already Queued: %s. Only one run is supported at a time."), *StringCommand)
622               Переходит к следующей итерации — continue;
625             Записывает в StringCommand значение TempCmd
626             Вызывает Ar.Logf(TEXT("Automation: RunTests='%s' Queued."), *StringCommand)
627             Вызывает AutomationCommandQueue.Add(EAutomationCommand::RunCommandLineTests)
629           Иначе
629             Если (FParse::Command(&TempCmd, TEXT("SetMinimumPriority")))
631               Записывает в FlagToUse значение TempCmd
632               Вызывает Ar.Logf(TEXT("Automation: Setting minimum priority of cases to run to: %s"), *FlagToUse)
633               Если (FlagToUse.Contains(TEXT("Low")))
635                 Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags_PriorityMask)
637               Иначе
637                 Если (FlagToUse.Contains(TEXT("Medium")))
639                   Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags_MediumPriorityAndAbove)
641                 Иначе
641                   Если (FlagToUse.Contains(TEXT("High")))
643                     Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags_HighPriorityAndAbove)
645                   Иначе
645                     Если (FlagToUse.Contains(TEXT("Critical")))
647                       Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::CriticalPriority)
649                     Иначе
649                       Если (FlagToUse.Contains(TEXT("None")))
651                         Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::None)
653                       Иначе
655                         Вызывает Ar.Logf(TEXT("Automation: %s is not a valid priority!\nValid priorities are Critical, High, Medium, Low, None"), *FlagToUse)
658             Иначе
658               Если (FParse::Command(&TempCmd, TEXT("SetPriority")))
660                 Записывает в FlagToUse значение TempCmd
661                 Вызывает Ar.Logf(TEXT("Setting explicit priority of cases to run to: %s"), *FlagToUse)
662                 Если (FlagToUse.Contains(TEXT("Low")))
664                   Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::LowPriority)
666                 Иначе
666                   Если (FlagToUse.Contains(TEXT("Medium")))
668                     Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::MediumPriority)
670                   Иначе
670                     Если (FlagToUse.Contains(TEXT("High")))
672                       Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::HighPriority)
674                     Иначе
674                       Если (FlagToUse.Contains(TEXT("Critical")))
676                         Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::CriticalPriority)
678                       Иначе
678                         Если (FlagToUse.Contains(TEXT("None")))
680                           Вызывает AutomationController->SetRequestedTestFlags(EAutomationTestFlags::None)
683                         Иначе
685                           Вызывает Ar.Logf(TEXT("Automation: %s is not a valid priority!\nValid priorities are Critical, High, Medium, Low, None"), *StringCommand)
688               Иначе
688                 Если (FParse::Command(&TempCmd, TEXT("RunFilter")))
691                   Если (IsRunTestQueued())
693                     Вызывает Ar.Logf(TEXT("Automation: A test run is already Queued: %s. Only one run is supported at a time."), *StringCommand)
694                     Переходит к следующей итерации — continue;
696                   Записывает в FlagToUse значение TempCmd
697                   Записывает в StringCommand значение TempCmd
698                   Если (FilterMaps.Contains(FlagToUse))
700                     Вызывает AutomationController->SetRequestedTestFlags(FilterMaps[FlagToUse])
701                     Вызывает Ar.Logf(TEXT("Automation: RunFilter='%s' Queued."), *FlagToUse)
703                   Вызывает AutomationCommandQueue.Add(EAutomationCommand::RunFilter)
705                 Иначе
705                   Если (FParse::Command(&TempCmd, TEXT("SetFilter")))
707                     Записывает в FlagToUse значение TempCmd
708                     Если (FilterMaps.Contains(FlagToUse))
710                       Вызывает AutomationController->SetRequestedTestFlags(FilterMaps[FlagToUse])
711                       Вызывает Ar.Logf(TEXT("Automation: Setting test filter: %s"), *FlagToUse)
714                   Иначе
714                     Если (FParse::Command(&TempCmd, TEXT("RunAll")))
717                       Если (IsRunTestQueued())
719                         Вызывает Ar.Logf(TEXT("Automation: A test run is already Queued: %s. Only one run is supported at a time."), *StringCommand)
720                         Переходит к следующей итерации — continue;
722                       Вызывает AutomationCommandQueue.Add(EAutomationCommand::RunAll)
723                       Вызывает AutomationController->SetRequestedTestFlags(FilterMaps["All"])
724                       Вызывает Ar.Logf(TEXT("Automation: RunAll Queued. NOTE: This may take a while."))
726                     Иначе
726                       Если (FParse::Command(&TempCmd, TEXT("Quit")))
728                         Если (IsQuitQueued())
730                           Вызывает Ar.Log(TEXT("Automation: Quit command is already Queued."))
731                           Переходит к следующей итерации — continue;
733                         Вызывает AutomationCommandQueue.Add(EAutomationCommand::Quit)
734                         Вызывает Ar.Logf(TEXT("Automation: Quit Command Queued."))
736                       Иначе
736                         Если (FParse::Command(&TempCmd, TEXT("SoftQuit")))
738                           Если (IsQuitQueued())
740                             Вызывает Ar.Log(TEXT("Automation: Quit command is already Queued."))
741                             Переходит к следующей итерации — continue;
743                           Вызывает AutomationCommandQueue.Add(EAutomationCommand::SoftQuit)
744                           Вызывает Ar.Logf(TEXT("Automation: SoftQuit Command Queued."))
746                         Иначе
746                           Если (FParse::Command(&TempCmd, TEXT("IgnoreLogEvents")))
748                             Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Automation.CaptureLogEvents")))
750                               Вызывает Ar.Logf(TEXT("Automation: Suppressing Log Events"))
751                               Вызывает CVar->Set(false)
754                           Иначе
754                             Если (FParse::Command(&TempCmd, TEXT("EnableStereoTests")))
756                               Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Automation.EnableStereoTestVariants")))
758                                 Вызывает Ar.Logf(TEXT("Automation: Enabling Stereo Test Variants"))
759                                 Вызывает CVar->Set(true)
762                             Иначе
762                               Если (FParse::Command(&TempCmd, TEXT("SetTagFilter")))
764                                 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Automation.TestTagGlobalFilter")))
766                                   Объявляет — FString FilterValue(TempCmd);
767                                   Вызывает Ar.Logf(TEXT("Automation: Setting test tag global filter to: '%s'"), *FilterValue)
768                                   Вызывает CVar->Set(*FilterValue)
771                               Иначе
771                                 Если (FParse::Command(&TempCmd, TEXT("ApplyTagFilter")))
773                                   Записывает в TagFilter значение FString(TempCmd).TrimStartAndEnd()
774                                   Вызывает Ar.Logf(TEXT("Automation: Storing tag filter to be applied: '%s'"), *TagFilter)
776                                 Иначе
776                                   Если (FParse::Command(&TempCmd, TEXT("AllowZeroTestResults")))
778                                     Записывает в bAllowZeroTestResults значение true
780                                   Иначе
780                                     Если (FParse::Command(&TempCmd, TEXT("Help")))
782                                       Вызывает Ar.Logf(TEXT("Supported commands are: "))
783                                       Вызывает Ar.Logf(TEXT("\tAutomation StartRemoteSession <sessionid>"))
784                                       Вызывает Ar.Logf(TEXT("\tAutomation List"))
785                                       Вызывает Ar.Logf(TEXT("\tAutomation RunTests <test string>"))
786                                       Вызывает Ar.Logf(TEXT("\tAutomation RunAll"))
787                                       Вызывает Ar.Logf(TEXT("\tAutomation RunFilter <filter name>"))
788                                       Вызывает Ar.Logf(TEXT("\tAutomation SetFilter <filter name>"))
789                                       Вызывает Ar.Logf(TEXT("\tAutomation SetMinimumPriority <minimum priority>"))
790                                       Вызывает Ar.Logf(TEXT("\tAutomation SetPriority <priority>"))
791                                       Вызывает Ar.Logf(TEXT("\tAutomation Now"))
792                                       Вызывает Ar.Logf(TEXT("\tAutomation Quit"))
793                                       Вызывает Ar.Logf(TEXT("\tAutomation SoftQuit"))
794                                       Вызывает Ar.Logf(TEXT("\tAutomation IgnoreLogEvents"))
795                                       Вызывает Ar.Logf(TEXT("\tAutomation EnableStereoTests"))
796                                       Вызывает Ar.Logf(TEXT("\tAutomation SetTagFilter"))
797                                       Вызывает Ar.Logf(TEXT("\tAutomation ApplyTagFilter"))
798                                       Вызывает Ar.Logf(TEXT("\tAutomation AllowZeroTestResults"))
799                                       Записывает в bHandled значение false
801                                     Иначе
803                                       Вызывает Ar.Logf(TEXT("Unknown Automation command '%s'! Use Help command for a detailed list."), TempCmd)
804                                       Записывает в bHandled значение false
810 Возвращает bHandled
```

<a id="sym-935228"></a>

## FAutomationExecCmd::LogCommandLineError

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 816 · function

```
void FAutomationExecCmd::LogCommandLineError(const FString & InErrorMsg)
```

AST · строки 816–820

```
818 Вызывает UE_LOGF(LogAutomationCommandLine, Error, "%ls", *InErrorMsg)
819 Вызывает Errors.Add(InErrorMsg)
```

<a id="sym-935229"></a>

## EmptyLinkFunctionForStaticInitializationAutomationExecCmd

Source/Developer/AutomationController/Private/AutomationCommandline.cpp, строка 875 · function

```
void EmptyLinkFunctionForStaticInitializationAutomationExecCmd()
```

AST · строки 875–879

```
876 Пустое тело функции.
```

<a id="sym-935230"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 48 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationController,Log,All)
```

Передаёт управление UE_LOG с аргументами LogAutomationController, Display, AutomationTestStarting, *Name, *Path. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 48–53

```
52 Вызывает UE_LOG(LogAutomationController, Display, AutomationTestStarting, *Name, *Path)
```

<a id="sym-935231"></a>

## FAutomationResultEmitter::EmitTestCompleted

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 55 · function

```
void FAutomationResultEmitter::EmitTestCompleted(const FString & State,const FString & Name,const FString & Path)
```

Передаёт управление UE_LOG с аргументами LogAutomationController, Display, AutomationStateFormat, *State, *Name, *Path. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает UE_LOG(LogAutomationController, Display, AutomationStateFormat, *State, *Name, *Path)
```

<a id="sym-935232"></a>

## FAutomationResultEmitter::EmitBeginEvents

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 60 · function

```
void FAutomationResultEmitter::EmitBeginEvents(const FString & Path)
```

Передаёт управление UE_LOG с аргументами LogAutomationController, Log, BeginEventsFormat, *Path. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает UE_LOG(LogAutomationController, Log, BeginEventsFormat, *Path)
```

<a id="sym-935233"></a>

## FAutomationResultEmitter::EmitEndEvents

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 65 · function

```
void FAutomationResultEmitter::EmitEndEvents(const FString & Path)
```

Передаёт управление UE_LOG с аргументами LogAutomationController, Log, EndEventsFormat, *Path. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает UE_LOG(LogAutomationController, Log, EndEventsFormat, *Path)
```

<a id="sym-935234"></a>

## FAutomationResultEmitter::EmitEntry

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 70 · function

```
void FAutomationResultEmitter::EmitEntry(const FAutomationExecutionEntry & Entry)
```

AST · строки 70–84

```
72 Выбор ветви — switch (Entry.Event.Type)
74   Ветка EAutomationEventType::Error
75     Вызывает UE_LOG(LogAutomationController, Error, TEXT("%s"), *Entry.ToString())
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EAutomationEventType::Warning
78     Вызывает UE_LOG(LogAutomationController, Warning, TEXT("%s"), *Entry.ToString())
79     Выходит из ближайшего цикла или switch — break;
80   Ветка default
81     Вызывает UE_LOG(LogAutomationController, Log, TEXT("%s"), *Entry.ToString())
82     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-935235"></a>

## FAutomatedTestPassResults::AddTestResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 88 · function

```
void FAutomatedTestPassResults::AddTestResult(const IAutomationReportPtr & TestReport)
```

AST · строки 88–104

```
90 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
91 Объявляет — const FString& FullTestPath = TestReport->GetFullTestPath();
92 Если (!TestsMapIndex.Contains(FullTestPath))
94   Объявляет — FAutomatedTestResult TestResult;
95   Записывает в TestResult.Test значение TestReport
96   Записывает в TestResult.TestDisplayName значение TestReport->GetDisplayName()
97   Записывает в TestResult.FullTestPath значение FullTestPath
98   Записывает в TestResult.Tags значение TestReport->GetTagsArray()
100   Вызывает TestsMapIndex.Add(FullTestPath, Tests.Num())
101   Вызывает Tests.Add(TestResult)
102   Операция — NotRun++
```

<a id="sym-935236"></a>

## FAutomatedTestPassResults::GetTestResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 106 · function

```
FAutomatedTestResult & FAutomatedTestPassResults::GetTestResult(const IAutomationReportPtr & TestReport)
```

Границы Ctags · строки 106–111

```
108 Объявляет — const FString& FullTestPath = TestReport->GetFullTestPath();
109 Вызывает check(TestsMapIndex.Contains(FullTestPath))
110 Возвращает Tests[TestsMapIndex[FullTestPath]]
```

<a id="sym-935237"></a>

## FAutomatedTestPassResults::ReBuildTestsMapIndex

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 113 · function

```
void FAutomatedTestPassResults::ReBuildTestsMapIndex()
```

AST · строки 113–122

```
115 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
116 Вызывает TestsMapIndex.Empty()
117 Объявляет — uint32 Index = 0;
118 Перебор — for (const FAutomatedTestResult& TestResult : Tests)
120   Вызывает TestsMapIndex.Add(TestResult.FullTestPath, Index++)
```

<a id="sym-935238"></a>

## FAutomatedTestPassResults::ReflectResultStateToReport

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 124 · function

```
bool FAutomatedTestPassResults::ReflectResultStateToReport(IAutomationReportPtr & TestReport)
```

AST · строки 124–143

```
126 Объявляет — const FString& FullTestPath = TestReport->GetFullTestPath();
127 Если (TestsMapIndex.Contains(FullTestPath))
129   Объявляет — FAutomatedTestResult& TestResult = Tests[TestsMapIndex[FullTestPath]];
130   Если (TestResult.State == EAutomationState::InProcess)
133     Вызывает TestResult.AddEvent(EAutomationEventType::Error, TEXT("Test did not run until completion. The test exited prematurely."))
134     Записывает в TestResult.State значение EAutomationState::Fail
135     Операция — InProcess--
136     Операция — Failed++
138   Вызывает TestReport->SetState(TestResult.State)
139   Записывает в TestResult.Test значение TestReport
140   Возвращает true
142 Возвращает false
```

<a id="sym-935239"></a>

## FAutomatedTestPassResults::UpdateTestResultStatus

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 145 · function

```
void FAutomatedTestPassResults::UpdateTestResultStatus(const IAutomationReportPtr & TestReport,EAutomationState State,bool bHasWarning)
```

AST · строки 145–191

```
147 Объявляет — FAutomatedTestResult& TestResult = GetTestResult(TestReport);
148 Если (TestResult.State == State)
149   Завершает вызов без значения
153 Выбор ветви — switch (TestResult.State)
155   Ветка EAutomationState::InProcess
156     Операция — InProcess--
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EAutomationState::NotRun
159     Операция — NotRun--
160     Выходит из ближайшего цикла или switch — break;
163 Выбор ветви — switch (State)
165   Ветка EAutomationState::Success
166     Если (bHasWarning)
168       Операция — SucceededWithWarnings++
170     Иначе
172       Операция — Succeeded++
174     Выходит из ближайшего цикла или switch — break;
175   Ветка EAutomationState::Fail
176     Операция — Failed++
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EAutomationState::InProcess
179     Записывает в TestResult.DateTime значение FDateTime::UtcNow()
180     Операция — InProcess++
181     Выходит из ближайшего цикла или switch — break;
182   Ветка EAutomationState::NotRun
183     Операция — NotRun++
184     Выходит из ближайшего цикла или switch — break;
185   Ветка EAutomationState::Skipped
187     Выходит из ближайшего цикла или switch — break;
190 Записывает в TestResult.State значение State
```

<a id="sym-935240"></a>

## FAutomationControllerManager::FAutomationControllerManager

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 193 · function

```
FAutomationControllerManager::FAutomationControllerManager()
```

AST · строки 193–248

```
196 Объявляет — UAutomationControllerSettings* Settings = UAutomationControllerSettings::StaticClass()->GetDefaultObject<UAutomationControllerSettings>();
198 Если (Settings->CheckTestIntervalSeconds > 0.0f)
200   Записывает в CheckTestIntervalSeconds значение Settings->CheckTestIntervalSeconds
203 Если (Settings->GameInstanceLostTimerSeconds > 0.0f)
205   Записывает в GameInstanceLostTimerSeconds значение Settings->GameInstanceLostTimerSeconds
208 Записывает в bKeepPIEOpen значение Settings->bKeepPIEOpen
209 Записывает в bSortTestsByFailure значение Settings->bSortTestsByFailure
210 Записывает в bPruneLogsOnSuccess значение Settings->bPruneLogsOnSuccess
212 Объявляет — FString DeveloperPath;
213 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ReportOutputPath="), ReportExportPath, false)
214 Вызывает FParse::Value(FCommandLine::Get(), TEXT("DisplayReportOutputPath="), ReportURLPath, false)
215 Вызывает FParse::Value(FCommandLine::Get(), TEXT("DeveloperReportOutputPath="), DeveloperPath, false)
217 Если (ReportExportPath.Len())
219   Вызывает UE_LOGF(LogAutomationController, Warning, "Argument -ReportOutputPath= is now -ReportExportPath=. Please update your command line!")
222 Если (ReportURLPath.Len())
224   Вызывает UE_LOGF(LogAutomationController, Warning, "Argument -DisplayReportOutputPath= is now -ReportURL=. Please update your command line!")
227 Если (DeveloperPath.Len())
229   Вызывает UE_LOGF(LogAutomationController, Warning, "Argument -DeveloperReportOutputPath= is now -DeveloperReport (no value). Please update your command line!")
233 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ReportExportPath="), ReportExportPath, false)
234 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ReportURL="), ReportURLPath, false)
235 Объявляет — bool bUseDeveloperPath = DeveloperPath.Len() > 0 || FParse::Param(FCommandLine::Get(), TEXT("DeveloperReport"));
237 Если (ReportExportPath.Len() && bUseDeveloperPath)
239   Записывает в ReportExportPath значение ReportExportPath / TEXT("dev") / FString(FPlatformProcess::UserName()).ToLower()
242 Если (ReportURLPath.Len() && bUseDeveloperPath)
244   Записывает в DeveloperReportUrl значение ReportURLPath / TEXT("dev") / FString(FPlatformProcess::UserName()).ToLower() / TEXT("index.html")
247 Записывает в bResumeRunTest значение FParse::Param(FCommandLine::Get(), TEXT("ResumeRunTest"))
```

<a id="sym-935241"></a>

## FAutomationControllerManager::IsReadyForTests

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 250 · function

```
bool FAutomationControllerManager::IsReadyForTests()
```

AST · строки 250–273

```
252 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
254 Если (AssetRegistryModule.Get().IsLoadingAssets())
256   Возвращает false
259 Ветка препроцессора — #if WITH_EDITOR && !UE_BUILD_SHIPPING && WITH_AUTOMATION_TESTS
260   Если (InteractiveFrameRateCheck == nullptr)
262     Записывает в InteractiveFrameRateCheck значение MakeShared<FWaitForInteractiveFrameRate>()
265   Если (!InteractiveFrameRateCheck->Update())
267     Возвращает false
270   Записывает в InteractiveFrameRateCheck значение nullptr
272 Возвращает true
```

<a id="sym-935242"></a>

## FAutomationControllerManager::RequestAvailableWorkers

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 275 · function

```
void FAutomationControllerManager::RequestAvailableWorkers(const FGuid & SessionId)
```

AST · строки 275–303

```
278 Операция — ++ExecutionCount
279 Вызывает DeviceClusterManager.Reset()
281 Вызывает ControllerResetDelegate.Broadcast()
284 Записывает в bTestResultsAvailable значение false
287 Записывает в ActiveSessionId значение SessionId
292 Объявляет — int32 ChangelistNumber = 10000;
293 Объявляет — FString ProcessName = TEXT("instance_name");
295 Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FAutomationWorkerFindWorkers>(ChangelistNumber, FApp::GetProjectName(), ProcessName, SessionId), EMessageScope::Network)
298 Записывает в LastTimeUpdateTicked значение FPlatformTime::Seconds()
299 Записывает в CheckTestTimer значение 0.f
301 Объявляет — IScreenShotToolsModule& ScreenShotModule = FModuleManager::LoadModuleChecked<IScreenShotToolsModule>("ScreenShotComparisonTools");
302 Записывает в ScreenshotManager значение ScreenShotModule.GetScreenShotManager()
```

<a id="sym-935243"></a>

## FAutomationControllerManager::RequestTests

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 305 · function

```
void FAutomationControllerManager::RequestTests()
```

AST · строки 305–330

```
308 Операция — ExecutionCount++
310 Записывает в RefreshTestResponses значение 0
312 Вызывает ReportManager.Empty()
314 Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < DeviceClusterManager.GetNumClusters(); ++ClusterIndex )
316   Объявляет — int32 DevicesInCluster = DeviceClusterManager.GetNumDevicesInCluster(ClusterIndex);
317   Если ( DevicesInCluster > 0 )
319     Объявляет — FMessageAddress MessageAddress = DeviceClusterManager.GetDeviceMessageAddress(ClusterIndex, 0);
321     Вызывает UE_LOGF(LogAutomationController, Log, "Requesting test list from %ls", *MessageAddress.ToString())
324     Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerRequestTests>(bDeveloperDirectoryIncluded, RequestedTestFlags), FAutomationWorkerRequestTests::StaticStruct(), MessageAddress)
```

<a id="sym-935244"></a>

## FAutomationControllerManager::RunTests

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 332 · function

```
void FAutomationControllerManager::RunTests(const bool bInIsLocalSession)
```

AST · строки 332–439

```
334 Операция — ExecutionCount++
335 Записывает в CurrentTestPass значение 0
336 Вызывает ReportManager.SetCurrentTestPass(CurrentTestPass)
337 Записывает в ClusterDistributionMask значение 0
338 Записывает в bTestResultsAvailable значение false
339 Вызывает TestRunningArray.Empty()
340 Записывает в bIsLocalSession значение bInIsLocalSession
343 Записывает в LastTimeUpdateTicked значение FPlatformTime::Seconds()
344 Записывает в CheckTestTimer значение 0.f
346 Ветка препроцессора — #if WITH_EDITOR
347   Объявляет — FMessageLog AutomationEditorLog("AutomationTestingLog");
348   Объявляет — FString NewPageName = FString::Printf(TEXT("-----Test Run %d----"), ExecutionCount);
349   Объявляет — FText NewPageNameText = FText::FromString(*NewPageName);
350   Вызывает AutomationEditorLog.Open()
351   Вызывает AutomationEditorLog.NewPage(NewPageNameText)
352   Вызывает AutomationEditorLog.Info(NewPageNameText)
355 Вызывает ReportManager.ResetForExecution(NumTestPasses)
358 Записывает в bRequiresReportGeneration значение (TestReportGeneratedDelegate.IsBound() || !ReportExportPath.IsEmpty())
359 Если (bRequiresReportGeneration)
361   Записывает в JsonTestPassResults.IsRequired значение true
362   Объявляет — TArray<IAutomationReportPtr> TestsToRun = ReportManager.GetEnabledTestReports();
365   Если (bResumeRunTest)
367     Если (!ReportExportPath.IsEmpty())
369       Объявляет — FString ReportFileName = FString::Printf(TEXT("%s/index.json"), *ReportExportPath);
370       Если (FPaths::FileExists(ReportFileName))
372         Вызывает LoadJsonTestPassSummary(ReportFileName, TestsToRun)
374       Иначе
376         Вызывает UE_LOGF(LogAutomationController, Warning, "Cannot load previous test results. ReportFileName '%ls' was not found.", *ReportFileName)
379     Иначе
381       Вызывает UE_LOGF(LogAutomationController, Warning, "Cannot load previous test results. Report export path not provided.")
385   Перебор — for (IAutomationReportPtr& TestReport : TestsToRun)
387     Вызывает JsonTestPassResults.AddTestResult(TestReport)
390   Если (!ReportExportPath.IsEmpty())
393     Вызывает GenerateTestPassHtmlIndex()
397 Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < DeviceClusterManager.GetNumClusters(); ++ClusterIndex )
400   Обновляет ClusterDistributionMask операцией |= с ( 1 << ClusterIndex )
403   Цикл — for ( int32 DeviceIndex = 0; DeviceIndex < DeviceClusterManager.GetNumDevicesInCluster(ClusterIndex); ++DeviceIndex )
406     Вызывает DeviceClusterManager.SetTest(ClusterIndex, DeviceIndex, NULL)
409     Объявляет — FMessageAddress MessageAddress = DeviceClusterManager.GetDeviceMessageAddress(ClusterIndex, DeviceIndex);
410     Вызывает UE_LOGF(LogAutomationController, Log, "Sending StartTestSession to %ls", *MessageAddress.ToString())
412     Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerStartTestSession>(), FAutomationWorkerStartTestSession::StaticStruct(), MessageAddress)
417     Вызывает StartedTestSessionWorkerInstanceIdSet.Add(DeviceClusterManager.GetClusterGameInstanceId(ClusterIndex, DeviceIndex))
420     Если (JsonTestPassResults.IsRequired)
422       Объявляет — const FAutomationDeviceInfo& DeviceInfo = DeviceClusterManager.GetDeviceInfo(ClusterIndex, DeviceIndex);
423       Вызывает JsonTestPassResults.Devices.Add(DeviceInfo)
429 Вызывает UE_LOGF(LogAutomationController, Display, "Clearing %ls and %ls", *FPaths::AutomationLogDir(), *FPaths::AutomationTransientDir())
430 Вызывает IFileManager::Get().DeleteDirectory(*FPaths::AutomationLogDir(), false, true)
431 Вызывает IFileManager::Get().DeleteDirectory(*FPaths::AutomationTransientDir(), false, true)
435 Если ( ClusterDistributionMask != 0 )
437   Вызывает SetControllerStatus(EAutomationControllerModuleState::Running)
```

<a id="sym-935245"></a>

## FAutomationControllerManager::StopTests

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 441 · function

```
void FAutomationControllerManager::StopTests()
```

AST · строки 441–488

```
443 Записывает в bTestResultsAvailable значение false
444 Записывает в ClusterDistributionMask значение 0
446 Вызывает ReportManager.StopRunningTests()
449 Если ( DeviceClusterManager.HasActiveDevice() )
451   Цикл — for (int32 ClusterIndex = 0; ClusterIndex < DeviceClusterManager.GetNumClusters(); ++ClusterIndex)
454     Цикл — for (int32 DeviceIndex = 0; DeviceIndex < DeviceClusterManager.GetNumDevicesInCluster(ClusterIndex); ++DeviceIndex)
457       Вызывает DeviceClusterManager.SetTest(ClusterIndex, DeviceIndex, NULL)
460       Объявляет — FMessageAddress MessageAddress = DeviceClusterManager.GetDeviceMessageAddress(ClusterIndex, DeviceIndex);
462       Вызывает UE_LOGF(LogAutomationController, Log, "Sending StopTests to %ls", *MessageAddress.ToString())
463       Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerStopTests>(), FAutomationWorkerStopTests::StaticStruct(), MessageAddress)
470   Вызывает SetControllerStatus(EAutomationControllerModuleState::Ready)
472 Иначе
474   Вызывает SetControllerStatus(EAutomationControllerModuleState::Disabled)
477 Вызывает TestRunningArray.Empty()
479 Вызывает StopStartedTestSessions()
482 Ветка препроцессора — #if WITH_EDITOR
483   Если (GUnrealEd && !bKeepPIEOpen)
485     Вызывает GUnrealEd->RequestEndPlayMap()
```

<a id="sym-935246"></a>

## FAutomationControllerManager::Init

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 490 · function

```
void FAutomationControllerManager::Init()
```

AST · строки 490–499

```
492 Объявляет — extern void EmptyLinkFunctionForStaticInitializationAutomationExecCmd();
493 Вызывает EmptyLinkFunctionForStaticInitializationAutomationExecCmd()
495 Записывает в AutomationTestState значение EAutomationControllerModuleState::Disabled
496 Записывает в bTestResultsAvailable значение false
497 Записывает в bSendAnalytics значение FParse::Param(FCommandLine::Get(), TEXT("SendAutomationAnalytics"))
498 Записывает в RequestedTestFlags значение EAutomationTestFlags::SmokeFilter | EAutomationTestFlags::EngineFilter | EAutomationTestFlags::ProductFilter | EAutomationTestFlags::PerfFilter
```

<a id="sym-935247"></a>

## FAutomationControllerManager::RequestLoadAsset

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 501 · function

```
void FAutomationControllerManager::RequestLoadAsset(const FString & InAssetName)
```

AST · строки 501–506

```
503 Ветка препроцессора — #if WITH_EDITOR
504   Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FAssetEditorRequestOpenAsset>(InAssetName), EMessageScope::Process)
```

<a id="sym-935248"></a>

## FAutomationControllerManager::Tick

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 508 · function

```
void FAutomationControllerManager::Tick()
```

AST · строки 508–512

```
510 Вызывает ProcessAvailableTasks()
511 Вызывает ProcessComparisonQueue()
```

<a id="sym-935249"></a>

## FAutomationControllerManager::ReportImageComparisonResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 514 · function

```
void FAutomationControllerManager::ReportImageComparisonResult(const FAutomationWorkerImageComparisonResults & Result)
```

AST · строки 514–554

```
517 Объявляет — int32 ClusterIndex;
518 Объявляет — int32 DeviceIndex;
519 Вызывает verify(DeviceClusterManager.FindDevice(Result.InstanceId, ClusterIndex, DeviceIndex))
522 Объявляет — TSharedPtr<IAutomationReport> Report = DeviceClusterManager.GetTest(ClusterIndex, DeviceIndex);
523 Если (Report.IsValid())
526   Объявляет — TMap<FString, FString> LocalFiles;
528   Объявляет — FString ScreenshotResultsFolder = FPaths::AutomationReportsDir();
531   Вызывает LocalFiles.Add(ComparisonFileTypes::Unapproved, FPaths::Combine(ScreenshotResultsFolder, Result.ReportIncomingFilePath))
534   Если (Result.ReportComparisonFilePath.Len())
536     Вызывает LocalFiles.Add(ComparisonFileTypes::Difference, FPaths::Combine(ScreenshotResultsFolder, Result.ReportComparisonFilePath))
540   Если (!Result.bSimilar)
542     Если (Result.ReportIncomingFilePath.Len())
544       Вызывает LocalFiles.Add(ComparisonFileTypes::Approved, FPaths::Combine(ScreenshotResultsFolder, Result.ReportApprovedFilePath))
548   Вызывает Report->AddArtifact(ClusterIndex, CurrentTestPass, FAutomationArtifact(Result.UniqueId, Result.ScreenshotPath, EAutomationArtifactType::Comparison, LocalFiles))
550 Иначе
552   Вызывает UE_LOGF(LogAutomationController, Error, "Cannot generate screenshot report for screenshot %ls as report is missing", *Result.IncomingFilePath)
```

<a id="sym-935250"></a>

## FAutomationControllerManager::ProcessComparisonQueue

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 556 · function

```
void FAutomationControllerManager::ProcessComparisonQueue()
```

AST · строки 556–600

```
558 Объявляет — TSharedPtr<FComparisonEntry> Entry;
559 Если ( ComparisonQueue.Peek(Entry) )
561   Если ( Entry->PendingComparison.IsReady() )
563     Объявляет — const bool Dequeued = ComparisonQueue.Dequeue(Entry);
564     Вызывает check(Dequeued)
566     Объявляет — FImageComparisonResult Result = Entry->PendingComparison.Get();
567     Объявляет — FAutomationWorkerImageComparisonResults ResultMessage( Entry->InstanceId, Result.ComparisonId, Result.ScreenshotPath, Result.IsNew(), Result.AreSimilar(), Result.MaxLocalDifference, Result.GlobalDifference, Result.ErrorMessage.ToString(), Result.IncomingFilePath, Result.ReportComparisonFilePath, Result.ReportApprovedFilePath, Result.ReportIncomingFilePath );
584     Объявляет — FAutomationWorkerImageComparisonResults* Message = FMessageEndpoint::MakeMessage<FAutomationWorkerImageComparisonResults>(ResultMessage);
586     Вызывает UE_LOGF(LogAutomationController, Log, "Sending ImageComparisonResult to %ls (IsNew=%d, AreSimilar=%d)", *Entry->Sender.ToString() , Result.IsNew() , Result.AreSimilar() )
591     Вызывает SendMessage(Message, Message->StaticStruct(), Entry->Sender)
594     Если (!Result.bSkipAttachingImages)
596       Вызывает ReportImageComparisonResult(ResultMessage)
```

<a id="sym-935251"></a>

## FAutomationControllerManager::ProcessAvailableTasks

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 602 · function

```
void FAutomationControllerManager::ProcessAvailableTasks()
```

AST · строки 602–651

```
605 Если ( ClusterDistributionMask != 0 )
608   Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < DeviceClusterManager.GetNumClusters(); ++ClusterIndex )
610     Объявляет — bool bAllTestsComplete = true;
613     Если ( ( ClusterDistributionMask & ( 1 << ClusterIndex ) ) && DeviceClusterManager.GetNumDevicesInCluster(ClusterIndex) > 0 )
615       Вызывает ExecuteNextTask(ClusterIndex, bAllTestsComplete)
619     Если ( bAllTestsComplete )
622       Обновляет ClusterDistributionMask операцией &= с ~( 1 << ClusterIndex )
624       Если ( ClusterDistributionMask == 0 )
626         Вызывает ProcessResults()
629         Ветка препроцессора — #if WITH_EDITOR
630           Если (GUnrealEd && !bKeepPIEOpen)
632             Вызывает GUnrealEd->RequestEndPlayMap()
637         Вызывает StopStartedTestSessions()
640         Вызывает TestsCompleteDelegate.Broadcast()
646 Если ( bIsLocalSession == false )
649   Вызывает UpdateTests()
```

<a id="sym-935252"></a>

## FAutomationControllerManager::ReportTestResults

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 653 · function

```
void FAutomationControllerManager::ReportTestResults()
```

AST · строки 653–660

```
655 Вызывает UE_LOGF(LogAutomationController, Log, "Test Pass Results:")
656 Цикл — for ( int32 i = 0; i < JsonTestPassResults.Tests.Num(); i++ )
658   Вызывает UE_LOGF(LogAutomationController, Log, "%ls: %ls", *JsonTestPassResults.Tests[i].TestDisplayName, *AutomationStateToString(JsonTestPassResults.Tests[i].State))
```

<a id="sym-935253"></a>

## FAutomationControllerManager::CollectTestResults

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 662 · function

```
void FAutomationControllerManager::CollectTestResults(TSharedPtr<IAutomationReport> Report,const FAutomationTestResults & Results)
```

AST · строки 662–723

```
664 Если (JsonTestPassResults.IsRequired)
666   Вызывает JsonTestPassResults.UpdateTestResultStatus(Report, Results.State, Results.GetWarningTotal() > 0)
667   Объявляет — FAutomatedTestResult& TestResult = JsonTestPassResults.GetTestResult(Report);
668   Вызывает TestResult.SetEvents(Results.GetEntries(), Results.GetWarningTotal(), Results.GetErrorTotal())
669   Вызывает TestResult.SetArtifacts(Results.Artifacts)
670   Записывает в TestResult.Duration значение Results.Duration
672   Если (TestResult.DeviceInstance.IsEmpty())
674     Записывает в TestResult.DeviceInstance значение { Results.GameInstance }
677   Обновляет JsonTestPassResults.TotalDuration операцией += с Results.Duration
680   Если (!ReportExportPath.IsEmpty())
682     Объявляет — FString ArtifactDirName = TEXT("imageCompare");
683     Если (FEngineVersion::Current().GetChangelist() != 0)
685       Записывает в ArtifactDirName значение ArtifactDirName / FString::FromInt(FEngineVersion::Current().GetChangelist())
687     Объявляет — FString ArtifactExportPath = ReportExportPath / ArtifactDirName;
690     Объявляет — FCriticalSection CS;
691     Перебор — for (FAutomationArtifact& Artifact : TestResult.GetArtifacts())
693       Объявляет — TArray<FString> Keys;
694       Вызывает Artifact.LocalFiles.GetKeys(Keys)
696       Вызывает ParallelFor(Keys.Num(), [&](int32 Index) { const FString& Key = Keys[Index]; FString Path = Artifact.LocalFiles[Key]; FPaths::MakePathRelativeTo(Path, *FPaths::AutomationReportsDir()); Path = ArtifactDirName / Path; { FScopeLock Lock(&CS); Artifact.Files.Add(Key, MoveTemp(Path)); } if (Artifact.Type == EAutomationArtifactType::Comparison && Key == ComparisonFileTypes::Unapproved) { // Trigger the copy of screenshot comparison artifacts only once, using 'Unapproved' key file as cue (since it is always generated) bool bOnlyGeneratedFiles = Keys.Num() < 3; FScreenshotExportResult ExportResult = ScreenshotManager->ExportScreenshotComparisonResult(Artifact.Name, ArtifactExportPath, bOnlyGeneratedFiles); FScopeLock Lock(&CS); if (!JsonTestPassResults.ComparisonExported && ExportResult.Success) { JsonTestPassResults.ComparisonExported = ExportResult.Success; JsonTestPassResults.ComparisonExportDirectory = ExportResult.ExportPath; } } })
```

<a id="sym-935254"></a>

## FAutomationControllerManager::CollectTestResults::__anona1bb35890102

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 697 · function

```
FAutomationControllerManager::CollectTestResults::__anona1bb35890102(int32 Index)
```

Лямбда AST · строки 697–719

```
696 Захват лямбды — [&]
698 Объявляет — const FString& Key = Keys[Index];
699 Объявляет — FString Path = Artifact.LocalFiles[Key];
700 Вызывает FPaths::MakePathRelativeTo(Path, *FPaths::AutomationReportsDir())
701 Записывает в Path значение ArtifactDirName / Path
703 Объявляет — FScopeLock Lock(&CS);
704 Вызывает Artifact.Files.Add(Key, MoveTemp(Path))
706 Если (Artifact.Type == EAutomationArtifactType::Comparison && Key == ComparisonFileTypes::Unapproved)
709   Объявляет — bool bOnlyGeneratedFiles = Keys.Num() < 3;
710   Объявляет — FScreenshotExportResult ExportResult = ScreenshotManager->ExportScreenshotComparisonResult(Artifact.Name, ArtifactExportPath, bOnlyGeneratedFiles);
712   Объявляет — FScopeLock Lock(&CS);
713   Если (!JsonTestPassResults.ComparisonExported && ExportResult.Success)
715     Записывает в JsonTestPassResults.ComparisonExported значение ExportResult.Success
716     Записывает в JsonTestPassResults.ComparisonExportDirectory значение ExportResult.ExportPath
```

<a id="sym-935255"></a>

## FAutomationControllerManager::GenerateJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 725 · function

```
bool FAutomationControllerManager::GenerateJsonTestPassSummary(FAutomatedTestPassResults & SerializedPassResults,FString & OutTestReportJson)
```

AST · строки 725–740

```
727 Вызывает UE_LOGF(LogAutomationController, Display, "Converting results to json object...")
728 Записывает в SerializedPassResults.ReportCreatedOn значение FDateTime::UtcNow()
730 Если (FJsonObjectConverter::UStructToJsonObjectString(SerializedPassResults, OutTestReportJson))
732   Возвращает true
734 Иначе
736   Вызывает UE_LOGF(LogAutomationController, Error, "Failed to convert test results to json object - No report will be generated.")
739 Возвращает false
```

<a id="sym-935256"></a>

## FAutomationControllerManager::SaveJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 742 · function

```
bool FAutomationControllerManager::SaveJsonTestPassSummary(const FString & TestReportJson)
```

AST · строки 742–769

```
744 Если (!TestReportJson.IsEmpty())
746   Объявляет — FString ReportFileName = FString::Printf(TEXT("%s/index.json"), *ReportExportPath);
747   Объявляет — const int32 WriteAttempts = 3;
748   Объявляет — const float SleepBetweenAttempts = 0.05f;
750   Цикл — for (int32 Attempt = 1; Attempt <= WriteAttempts; ++Attempt)
752     Если (FFileHelper::SaveStringToFile(TestReportJson, *ReportFileName, FFileHelper::EEncodingOptions::ForceUTF8))
754       Вызывает UE_LOGF(LogAutomationController, Display, "Successfully wrote json results file!")
755       Возвращает true
758     Вызывает FPlatformProcess::Sleep(SleepBetweenAttempts)
761   Вызывает UE_LOGF(LogAutomationController, Warning, "Failed to write test report json to '%ls' after 3 attempts - No report will be generated.", *ReportFileName)
763 Иначе
765   Вызывает UE_LOGF(LogAutomationController, Error, "Json is empty. No test results report has been generated.")
768 Возвращает false
```

<a id="sym-935257"></a>

## FAutomationControllerManager::BroadcastJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 771 · function

```
void FAutomationControllerManager::BroadcastJsonTestPassSummary(const FString & TestReportJson)
```

AST · строки 771–786

```
773 Если (!TestReportGeneratedDelegate.IsBound())
775   Завершает вызов без значения
778 Если (!TestReportJson.IsEmpty())
780   Вызывает TestReportGeneratedDelegate.Broadcast(TestReportJson)
782 Иначе
784   Вызывает UE_LOGF(LogAutomationController, Error, "Json is empty. No test results report has been broadcast.")
```

<a id="sym-935258"></a>

## FAutomationControllerManager::GenerateTestPassHtmlIndex

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 788 · function

```
bool FAutomationControllerManager::GenerateTestPassHtmlIndex()
```

AST · строки 788–818

```
790 Вызывает UE_LOGF(LogAutomationController, Display, "Loading results html template...")
792 Объявляет — FString ReportTemplate;
793 Если (FFileHelper::LoadFileToString(ReportTemplate, *(FPaths::EngineContentDir() / TEXT("Automation/Report-Template.html"))))
795   Объявляет — FString ReportFileName = FString::Printf(TEXT("%s/index.html"), *ReportExportPath);
796   Объявляет — const int32 WriteAttempts = 3;
797   Объявляет — const float SleepBetweenAttempts = 0.05f;
799   Цикл — for (int32 Attempt = 1; Attempt <= WriteAttempts; ++Attempt)
801     Если (FFileHelper::SaveStringToFile(ReportTemplate, *ReportFileName, FFileHelper::EEncodingOptions::ForceUTF8))
803       Вызывает UE_LOGF(LogAutomationController, Display, "Successfully wrote html results file!")
804       Возвращает true
807     Вызывает FPlatformProcess::Sleep(SleepBetweenAttempts)
810   Вызывает UE_LOGF(LogAutomationController, Warning, "Failed to write test report html to '%ls' after 3 attempts - No report will be generated.", *ReportFileName)
812 Иначе
814   Вызывает UE_LOGF(LogAutomationController, Error, "Failed to load test report html template - No report will be generated.")
817 Возвращает false
```

<a id="sym-935259"></a>

## FAutomationControllerManager::LoadJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 820 · function

```
bool FAutomationControllerManager::LoadJsonTestPassSummary(FString & ReportFilePath,TArray<IAutomationReportPtr> TestReports)
```

AST · строки 820–848

```
822 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
823 Объявляет — FString Json;
824 Если (!FFileHelper::LoadFileToString(Json, *ReportFilePath))
826   Вызывает UE_LOGF(LogAutomationController, Error, "Failed to read json results file '%ls'.", *ReportFilePath)
827   Возвращает false
829 Если (!FJsonObjectConverter::JsonObjectStringToUStruct(Json, &JsonTestPassResults))
831   Вызывает UE_LOGF(LogAutomationController, Error, "Failed to load json results file '%ls'.", *ReportFilePath)
832   Возвращает false
834 Вызывает UE_LOGF(LogAutomationController, Display, "Successfully loaded json results file.")
836 Вызывает JsonTestPassResults.ReBuildTestsMapIndex()
839 Перебор — for (IAutomationReportPtr& TestReport : TestReports)
841   Если (!JsonTestPassResults.ReflectResultStateToReport(TestReport))
843     Вызывает UE_LOGF(LogAutomationController, Warning, "No match to test '%ls' in json results.", *TestReport->GetFullTestPath())
847 Возвращает true
```

<a id="sym-935260"></a>

## FAutomationControllerManager::SlugString

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 850 · function

```
FString FAutomationControllerManager::SlugString(const FString & DisplayString) const
```

AST · строки 850–865

```
852 Объявляет — FString GeneratedName = DisplayString;
857 Цикл — for ( int32 BadCharacterIndex = 0; BadCharacterIndex < UE_ARRAY_COUNT(INVALID_OBJECTNAME_CHARACTERS) - 1; ++BadCharacterIndex )
859   Объявляет — const TCHAR TestChar[2] = { INVALID_OBJECTNAME_CHARACTERS[BadCharacterIndex], 0 };
860   Объявляет — const int32 NumReplacedChars = GeneratedName.ReplaceInline(TestChar, TEXT(""));
864 Возвращает GeneratedName
```

<a id="sym-935261"></a>

## FAutomationControllerManager::GetReportOutputPath

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 867 · function

```
FString FAutomationControllerManager::GetReportOutputPath() const
```

AST · строки 867–870

```
869 Возвращает ReportExportPath
```

<a id="sym-935262"></a>

## FAutomationControllerManager::ExecuteNextTask

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 872 · function

```
void FAutomationControllerManager::ExecuteNextTask(int32 ClusterIndex,OUT bool & bAllTestsCompleted)
```

AST · строки 872–984

```
874 Объявляет — bool bTestThatRequiresMultiplePraticipantsHadEnoughParticipants = false;
875 Объявляет — TArray< IAutomationReportPtr > TestsRunThisPass;
878 Объявляет — int32 NumDevicesInCluster = DeviceClusterManager.GetNumDevicesInCluster( ClusterIndex );
879 Цикл — for ( int32 DeviceIndex = 0; DeviceIndex < NumDevicesInCluster; ++DeviceIndex )
882   Если ( !DeviceClusterManager.GetTest(ClusterIndex, DeviceIndex).IsValid() && DeviceClusterManager.DeviceEnabled(ClusterIndex, DeviceIndex) )
885     Объявляет — TSharedPtr< IAutomationReport > NextTest = ReportManager.GetNextReportToExecute(bAllTestsCompleted, ClusterIndex, CurrentTestPass, NumDevicesInCluster);
886     Если ( NextTest.IsValid() )
889       Объявляет — EAutomationState TestState = NextTest->GetState(ClusterIndex, CurrentTestPass);
890       Если (TestState == EAutomationState::NotRun)
893         Вызывает DeviceClusterManager.SetTest(ClusterIndex, DeviceIndex, NextTest)
894         Вызывает TestsRunThisPass.Add(NextTest)
897         Объявляет — TArray<FMessageAddress> DeviceAddresses = DeviceClusterManager.GetDevicesReservedForTest(ClusterIndex, NextTest);
898         Если (DeviceAddresses.Num() == NextTest->GetNumParticipantsRequired())
900           Объявляет — TArray<FString> GameInstances;
903           Цикл — for (int32 AddressIndex = 0; AddressIndex < DeviceAddresses.Num(); ++AddressIndex)
905             Объявляет — const FAutomationDeviceInfo& DeviceInfo = DeviceClusterManager.GetDeviceInfo(ClusterIndex, DeviceIndex);
906             Объявляет — FAutomationTestResults TestResults;
907             Записывает в TestResults.GameInstance значение DeviceInfo.Instance.ToString()
908             Записывает в TestResults.State значение EAutomationState::InProcess
909             Вызывает GameInstances.Add(TestResults.GameInstance)
910             Вызывает NextTest->SetResults(ClusterIndex, CurrentTestPass, TestResults)
913             Объявляет — FMessageAddress DeviceAddress = DeviceAddresses[AddressIndex];
916             Вызывает UE_LOGF(LogAutomationController, Log, "Sending RunTest %ls to %ls", *NextTest->GetDisplayName(), *DeviceAddress.ToString())
918             Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerRunTests>(ExecutionCount, AddressIndex, NextTest->GetCommand(), NextTest->GetDisplayName(), NextTest->GetFullTestPath(), bSendAnalytics, bPruneLogsOnSuccess), FAutomationWorkerRunTests::StaticStruct(), DeviceAddress)
924             Вызывает TestRunningArray.Add(FTestRunningInfo(DeviceAddress, DeviceInfo.Instance))
927           Вызывает UE_LOG(LogAutomationController, Display, AutomationTestStarting, *NextTest->GetDisplayName(), *NextTest->GetFullTestPath())
929           Если (JsonTestPassResults.IsRequired)
931             Вызывает JsonTestPassResults.UpdateTestResultStatus(NextTest, EAutomationState::InProcess)
932             Объявляет — FAutomatedTestResult& TestResult = JsonTestPassResults.GetTestResult(NextTest);
933             Записывает в TestResult.DeviceInstance значение GameInstances
934             Если (!ReportExportPath.IsEmpty() && bResumeRunTest)
937               Объявляет — FString Json;
938               Если (GenerateJsonTestPassSummary(JsonTestPassResults, Json))
940                 Вызывает SaveJsonTestPassSummary(Json)
945           Вызывает NextTest->ResetNetworkCommandResponses()
950   Иначе
953     Записывает в bAllTestsCompleted значение false
958 Цикл — for ( int32 TestIndex = 0; TestIndex < TestsRunThisPass.Num(); TestIndex++ )
960   Объявляет — IAutomationReportPtr CurrentTest = TestsRunThisPass[TestIndex];
962   Если ( CurrentTest->GetNumDevicesRunningTest() != CurrentTest->GetNumParticipantsRequired() )
964     Если ( GetNumDevicesInCluster(ClusterIndex) < CurrentTest->GetNumParticipantsRequired() )
966       Объявляет — FAutomationTestResults TestResults;
967       Записывает в TestResults.State значение EAutomationState::Skipped
968       Вызывает TestResults.AddEvent(FAutomationEvent(EAutomationEventType::Warning, FString::Printf(TEXT("Skipped because the test needed %d devices to participate, Only had %d available."), CurrentTest->GetNumParticipantsRequired(), DeviceClusterManager.GetNumDevicesInCluster(ClusterIndex))))
970       Вызывает CurrentTest->SetResults(ClusterIndex, CurrentTestPass, TestResults)
971       Вызывает CollectTestResults(CurrentTest, TestResults)
972       Вызывает DeviceClusterManager.ResetAllDevicesRunningTest(ClusterIndex, CurrentTest)
978 Если ( bAllTestsCompleted && CurrentTestPass < NumTestPasses - 1 )
980   Операция — CurrentTestPass++
981   Вызывает ReportManager.SetCurrentTestPass(CurrentTestPass)
982   Записывает в bAllTestsCompleted значение false
```

<a id="sym-935263"></a>

## FAutomationControllerManager::Startup

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 987 · function

```
void FAutomationControllerManager::Startup()
```

AST · строки 987–1016

```
989 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FAutomationControllerModule") .Handling<FAutomationWorkerFindWorkersResponse>(this, &FAutomationControllerManager::HandleFindWorkersResponseMessage) .Handling<FAutomationWorkerPong>(this, &FAutomationControllerManager::HandlePongMessage) .Handling<FAutomationWorkerRequestNextNetworkCommand>(this, &FAutomationControllerManager::HandleRequestNextNetworkCommandMessage) .Handling<FAutomationWorkerRequestTestsReplyComplete>(this, &FAutomationControllerManager::HandleRequestTestsReplyCompleteMessage) .Handling<FAutomationWorkerRunTestsReply>(this, &FAutomationControllerManager::HandleRunTestsReplyMessage) .Handling<FAutomationWorkerScreenImage>(this, &FAutomationControllerManager::HandleReceivedScreenShot) .Handling<FAutomationWorkerImageComparisonResults>(this, &FAutomationControllerManager::HandleReceivedComparisonResult) .Handling<FAutomationWorkerTestDataRequest>(this, &FAutomationControllerManager::HandleTestDataRequest) .Handling<FAutomationWorkerWorkerOffline>(this, &FAutomationControllerManager::HandleWorkerOfflineMessage) .Handling<FAutomationWorkerTelemetryData>(this, &FAutomationControllerManager::HandleReceivedTelemetryData)
1001 Если ( MessageEndpoint.IsValid() )
1003   Вызывает MessageEndpoint->Subscribe<FAutomationWorkerWorkerOffline>()
1006 Записывает в ClusterDistributionMask значение 0
1007 Записывает в ExecutionCount значение 0
1008 Записывает в bDeveloperDirectoryIncluded значение false
1009 Записывает в RequestedTestFlags значение EAutomationTestFlags::SmokeFilter | EAutomationTestFlags::EngineFilter | EAutomationTestFlags::ProductFilter | EAutomationTestFlags::PerfFilter
1011 Записывает в NumTestPasses значение 1
1014 Записывает в DeviceGroupFlags значение 0
1015 Вызывает ToggleDeviceGroupFlag(EAutomationDeviceGroupTypes::MachineName)
```

<a id="sym-935264"></a>

## FAutomationControllerManager::Shutdown

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1018 · function

```
void FAutomationControllerManager::Shutdown()
```

AST · строки 1018–1023

```
1020 Вызывает MessageEndpoint.Reset()
1021 Вызывает ShutdownDelegate.Broadcast()
1022 Вызывает RemoveCallbacks()
```

<a id="sym-935265"></a>

## FAutomationControllerManager::RemoveCallbacks

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1025 · function

```
void FAutomationControllerManager::RemoveCallbacks()
```

AST · строки 1025–1032

```
1027 Вызывает ShutdownDelegate.Clear()
1028 Вызывает TestsAvailableDelegate.Clear()
1029 Вызывает TestsRefreshedDelegate.Clear()
1030 Вызывает TestsCompleteDelegate.Clear()
1031 Вызывает TestReportGeneratedDelegate.Clear()
```

<a id="sym-935266"></a>

## FAutomationControllerManager::SetTestNames

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1034 · function

```
void FAutomationControllerManager::SetTestNames(const FGuid & AutomationWorkerInstanceId,TArray<FAutomationTestInfo> & TestInfo)
```

AST с фрагментами · строки 1034–1073

```
1036 Объявляет — int32 DeviceClusterIndex = INDEX_NONE;
1037 Объявляет — int32 DeviceIndex = INDEX_NONE;
1040 Если ( DeviceClusterManager.FindDevice(AutomationWorkerInstanceId, DeviceClusterIndex, DeviceIndex) )
1043   Операция — struct FCompareAutomationTestInfo { FORCEINLINE bool operator()(const FAutomationTestInfo& A, const FAutomationTestInfo& B) const { return A.GetDisplayName() < B.GetDisplayName(); } }
1051   Вызывает TestInfo.Sort(FCompareAutomationTestInfo())
1054   Цикл — for ( int32 TestIndex = 0; TestIndex < TestInfo.Num(); ++TestIndex )
1057     Вызывает ReportManager.EnsureReportExists(TestInfo[TestIndex], DeviceClusterIndex, NumTestPasses)
1060 Иначе
1066 Операция — RefreshTestResponses++
1069 Если ( RefreshTestResponses == DeviceClusterManager.GetNumClusters() )
1071   Вызывает TestsRefreshedDelegate.Broadcast()
```

<a id="sym-935267"></a>

## FAutomationControllerManager::SetTestNames::FCompareAutomationTestInfo::operator ()

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1045 · function

```
bool FAutomationControllerManager::SetTestNames::FCompareAutomationTestInfo::operator ()(const FAutomationTestInfo & A,const FAutomationTestInfo & B) const
```

AST · строки 1045–1048

```
1047 Возвращает A.GetDisplayName() < B.GetDisplayName()
```

<a id="sym-935268"></a>

## FAutomationControllerManager::ProcessResults

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1075 · function

```
void FAutomationControllerManager::ProcessResults()
```

AST · строки 1075–1188

```
1077 Записывает в bHasErrors значение false
1078 Записывает в bHasWarning значение false
1079 Записывает в bHasLogs значение false
1081 Объявляет — TArray< TSharedPtr< IAutomationReport > > TestReports = GetEnabledReports();
1083 Если ( TestReports.Num() )
1085   Записывает в bTestResultsAvailable значение true
1087   Цикл — for ( int32 Index = 0; Index < TestReports.Num(); Index++ )
1089     Вызывает CheckChildResult(TestReports[Index])
1093 Если ( JsonTestPassResults.IsRequired )
1095   Вызывает UE_LOGF(LogAutomationController, Display, "Exporting Automation Report.")
1097   Объявляет — FAutomatedTestPassResults SerializedPassResults = JsonTestPassResults;
1099   Если (bSortTestsByFailure)
1102     Вызывает SerializedPassResults.Tests.StableSort([](const FAutomatedTestResult& A, const FAutomatedTestResult& B) { if (A.GetErrorTotal() > 0) { if (B.GetErrorTotal() > 0) return (A.FullTestPath < B.FullTestPath); else return true; } else if (B.GetErrorTotal() > 0) { return false; } if (A.State == EAutomationState::Skipped) { if (B.State == EAutomationState::Skipped) return (A.FullTestPath < B.FullTestPath); else return true; } else if (B.State == EAutomationState::Skipped) { return false; } if (A.GetWarningTotal() > 0) { if (B.GetWarningTotal() > 0) return (A.FullTestPath < B.FullTestPath); else return true; } else if (B.GetWarningTotal() > 0) { return false; } return A.FullTestPath < B.FullTestPath; })
1143   Если (bRequiresReportGeneration)
1146     Объявляет — FString Json;
1147     Если (GenerateJsonTestPassSummary(SerializedPassResults, Json))
1149       Если (!ReportExportPath.IsEmpty())
1151         Объявляет — FDateTime StepTime = FDateTime::Now();
1152         Вызывает UE_LOGF(LogAutomationController, Log, "Writing reports to %ls...", *ReportExportPath)
1154         Вызывает SaveJsonTestPassSummary(Json)
1155         Вызывает UE_LOGF(LogAutomationController, Log, "Exported report to '%ls' in %.02f Seconds", *ReportExportPath, (FDateTime::Now() - StepTime).GetTotalSeconds())
1158       Если (TestReportGeneratedDelegate.IsBound())
1160         Вызывает BroadcastJsonTestPassSummary(Json)
1163     Иначе
1165       Вызывает UE_LOGF(LogAutomationController, Error, "Failed to serialize test results into json. No test results report can be generated.")
1169   Если (!ReportURLPath.IsEmpty())
1171     Вызывает UE_LOGF(LogAutomationController, Display, "Report can be viewed in a browser at '%ls'", DeveloperReportUrl.IsEmpty() ? *ReportURLPath : *DeveloperReportUrl)
1173     Если (!DeveloperReportUrl.IsEmpty())
1175       Вызывает UE_LOGF(LogAutomationController, Display, "Launching Report URL %ls.", *DeveloperReportUrl)
1177       Вызывает FPlatformProcess::LaunchURL(*DeveloperReportUrl, nullptr, nullptr)
1181   Вызывает UE_LOGF(LogAutomationController, Display, "Report can be opened in the editor at '%ls'", ReportExportPath.IsEmpty() ? *FPaths::ConvertRelativePathToFull(FPaths::AutomationReportsDir()) : *ReportExportPath)
1185 Вызывает JsonTestPassResults.ClearAllEntries()
1187 Вызывает SetControllerStatus(EAutomationControllerModuleState::Ready)
```

<a id="sym-935269"></a>

## FAutomationControllerManager::ProcessResults::__anona1bb35890202

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1102 · function

```
FAutomationControllerManager::ProcessResults::__anona1bb35890202(const FAutomatedTestResult& A, const FAutomatedTestResult& B)
```

Лямбда AST · строки 1102–1140

```
1102 Захват лямбды — []
1103 Если (A.GetErrorTotal() > 0)
1105   Если (B.GetErrorTotal() > 0)
1106     Возвращает (A.FullTestPath < B.FullTestPath)
1107   Иначе
1108     Возвращает true
1110 Иначе
1110   Если (B.GetErrorTotal() > 0)
1112     Возвращает false
1115 Если (A.State == EAutomationState::Skipped)
1117   Если (B.State == EAutomationState::Skipped)
1118     Возвращает (A.FullTestPath < B.FullTestPath)
1119   Иначе
1120     Возвращает true
1122 Иначе
1122   Если (B.State == EAutomationState::Skipped)
1124     Возвращает false
1127 Если (A.GetWarningTotal() > 0)
1129   Если (B.GetWarningTotal() > 0)
1130     Возвращает (A.FullTestPath < B.FullTestPath)
1131   Иначе
1132     Возвращает true
1134 Иначе
1134   Если (B.GetWarningTotal() > 0)
1136     Возвращает false
1139 Возвращает A.FullTestPath < B.FullTestPath
```

<a id="sym-935270"></a>

## FAutomationControllerManager::CheckChildResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1190 · function

```
void FAutomationControllerManager::CheckChildResult(TSharedPtr<IAutomationReport> InReport)
```

AST · строки 1190–1221

```
1192 Объявляет — TArray<TSharedPtr<IAutomationReport> >& ChildReports = InReport->GetChildReports();
1194 Если ( ChildReports.Num() > 0 )
1196   Цикл — for ( int32 Index = 0; Index < ChildReports.Num(); Index++ )
1198     Вызывает CheckChildResult(ChildReports[Index])
1201 Иначе
1201   Если ( ( bHasErrors && bHasWarning && bHasLogs ) == false && InReport->IsEnabled() )
1203     Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < GetNumDeviceClusters(); ++ClusterIndex )
1205       Объявляет — FAutomationTestResults TestResults = InReport->GetResults(ClusterIndex, CurrentTestPass);
1207       Если ( TestResults.GetErrorTotal() > 0 )
1209         Записывает в bHasErrors значение true
1211       Если ( TestResults.GetWarningTotal() )
1213         Записывает в bHasWarning значение true
1215       Если ( TestResults.GetLogTotal() )
1217         Записывает в bHasLogs значение true
```

<a id="sym-935271"></a>

## FAutomationControllerManager::SetControllerStatus

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1223 · function

```
void FAutomationControllerManager::SetControllerStatus(EAutomationControllerModuleState::Type InAutomationTestState)
```

AST · строки 1223–1231

```
1225 Если ( InAutomationTestState != AutomationTestState )
1228   Записывает в AutomationTestState значение InAutomationTestState
1229   Вызывает TestsAvailableDelegate.Broadcast(AutomationTestState)
```

<a id="sym-935272"></a>

## FAutomationControllerManager::RemoveTestRunning

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1233 · function

```
void FAutomationControllerManager::RemoveTestRunning(const FGuid & OwnerInstanceId)
```

AST · строки 1233–1243

```
1235 Цикл — for ( int32 Index = 0; Index < TestRunningArray.Num(); Index++ )
1237   Если ( TestRunningArray[Index].OwnerInstanceId == OwnerInstanceId )
1239     Вызывает TestRunningArray.RemoveAt(Index)
1240     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-935273"></a>

## FAutomationControllerManager::AddPingResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1245 · function

```
void FAutomationControllerManager::AddPingResult(const FGuid & ResponderInstanceId)
```

AST · строки 1245–1255

```
1247 Цикл — for ( int32 Index = 0; Index < TestRunningArray.Num(); Index++ )
1249   Если (TestRunningArray[Index].OwnerInstanceId == ResponderInstanceId)
1251     Записывает в TestRunningArray[Index].LastPingTime значение 0
1252     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-935274"></a>

## FAutomationControllerManager::UpdateTests

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1257 · function

```
void FAutomationControllerManager::UpdateTests()
```

AST · строки 1257–1349

```
1259 Объявляет — const double kIgnoreAsFrameHitchDelta = 2.0f;
1260 Объявляет — const double TickDelta = FPlatformTime::Seconds() - LastTimeUpdateTicked;
1262 Записывает в LastTimeUpdateTicked значение FPlatformTime::Seconds()
1266 Если (TickDelta < kIgnoreAsFrameHitchDelta)
1268   Обновляет CheckTestTimer операцией += с TickDelta
1269   Если (CheckTestTimer > CheckTestIntervalSeconds)
1271     Цикл — for ( int32 Index = 0; Index < TestRunningArray.Num(); Index++ )
1273       Обновляет TestRunningArray[Index].LastPingTime операцией += с CheckTestTimer
1275       Если (TestRunningArray[Index].LastPingTime > GameInstanceLostTimerSeconds)
1278         Объявляет — int32 ClusterIndex;
1279         Объявляет — int32 DeviceIndex;
1280         Вызывает verify(DeviceClusterManager.FindDevice(TestRunningArray[Index].OwnerInstanceId, ClusterIndex, DeviceIndex))
1282         Объявляет — TSharedPtr <IAutomationReport> Report = DeviceClusterManager.GetTest(ClusterIndex, DeviceIndex);
1283         Вызывает check(Report.IsValid())
1285         Записывает в bHasErrors значение true
1287         Объявляет — FAutomationTestResults TestResults;
1288         Записывает в TestResults.State значение EAutomationState::Fail
1289         Записывает в TestResults.GameInstance значение DeviceClusterManager.GetClusterGameInstanceId(ClusterIndex, DeviceIndex).ToString()
1290         Объявляет — FString DeviceName = DeviceClusterManager.GetClusterDeviceName(ClusterIndex, DeviceIndex);
1291         Вызывает TestResults.AddEvent(FAutomationEvent(EAutomationEventType::Error, FString::Printf(TEXT("Timeout waiting for device %s"), *DeviceName)))
1293         Вызывает UE_LOGF(LogAutomationController, Error, "Removing test and marking failure after timeout waiting for device %ls LastPingTime was greater than %.1f", *DeviceName, GameInstanceLostTimerSeconds)
1296         Вызывает Report->SetResults(ClusterIndex, CurrentTestPass, TestResults)
1297         Записывает в bTestResultsAvailable значение true
1299         Объявляет — const FAutomationTestResults& FinalResults = Report->GetResults(ClusterIndex, CurrentTestPass);
1302         Вызывает CollectTestResults(Report, FinalResults)
1305         Вызывает DeviceClusterManager.DisableDevice(ClusterIndex, DeviceIndex)
1308         Вызывает TestRunningArray.RemoveAt(Index--)
1311         Если ( DeviceClusterManager.HasActiveDevice() == false )
1314           Вызывает ProcessResults()
1316           Вызывает UE_LOGF(LogAutomationController, Display, "Module disabled")
1317           Вызывает SetControllerStatus(EAutomationControllerModuleState::Disabled)
1318           Записывает в ClusterDistributionMask значение 0
1320         Иначе
1322           Вызывает UE_LOGF(LogAutomationController, Display, "Module not disabled. Keep looking.")
1324           Если ( DeviceClusterManager.GetNumActiveDevicesInCluster(ClusterIndex) == 0 )
1326             Обновляет ClusterDistributionMask операцией &= с ~( 1 << ClusterIndex )
1328           Если ( TestRunningArray.Num() == 0 )
1330             Вызывает SetControllerStatus(EAutomationControllerModuleState::Ready)
1334       Иначе
1336         Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerPing>(), FAutomationWorkerPing::StaticStruct(), TestRunningArray[Index].OwnerMessageAddress)
1342     Записывает в CheckTestTimer значение 0.f
1345 Иначе
1347   Вызывает UE_LOGF(LogAutomationController, Log, "Ignoring very large delta of %.02f seconds in calls to FAutomationControllerManager::Tick() and not penalizing unresponsive tests", TickDelta)
```

<a id="sym-935275"></a>

## FAutomationControllerManager::StopStartedTestSessions

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1351 · function

```
void FAutomationControllerManager::StopStartedTestSessions()
```

AST · строки 1351–1369

```
1353 Объявляет — int32 ClusterIndex = INDEX_NONE;
1354 Объявляет — int32 DeviceIndex = INDEX_NONE;
1357 Перебор — for (const auto& WorkerInstanceId : StartedTestSessionWorkerInstanceIdSet)
1359   Если (DeviceClusterManager.FindDevice(WorkerInstanceId, ClusterIndex, DeviceIndex))
1361     Объявляет — const FMessageAddress MessageAddress = DeviceClusterManager.GetDeviceMessageAddress(ClusterIndex, DeviceIndex);
1362     Вызывает UE_LOGF(LogAutomationController, Log, "Sending StopTestSession to %ls", *MessageAddress.ToString())
1363     Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerStopTestSession>(), FAutomationWorkerStopTestSession::StaticStruct(), MessageAddress)
```

<a id="sym-935276"></a>

## FAutomationControllerManager::SendMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1371 · function

```
void FAutomationControllerManager::SendMessage(FAutomationWorkerMessageBase * Message,UScriptStruct * TypeInfo,const FMessageAddress & ControllerAddress)
```

AST · строки 1371–1384

```
1373 Вызывает check(nullptr != Message)
1375 Записывает в Message->InstanceId значение FApp::GetInstanceId()
1376 Вызывает MessageEndpoint->Send( Message, TypeInfo, EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(ControllerAddress), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-935277"></a>

## FAutomationControllerManager::ExportReport

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1386 · function

```
const bool FAutomationControllerManager::ExportReport(uint32 FileExportTypeMask)
```

AST · строки 1386–1389

```
1388 Возвращает ReportManager.ExportReport(FileExportTypeMask, GetNumDeviceClusters())
```

<a id="sym-935278"></a>

## FAutomationControllerManager::IsTestRunnable

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1391 · function

```
bool FAutomationControllerManager::IsTestRunnable(IAutomationReportPtr InReport) const
```

AST · строки 1391–1408

```
1393 Объявляет — bool bIsRunnable = false;
1395 Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < GetNumDeviceClusters(); ++ClusterIndex )
1397   Если ( InReport->IsSupported(ClusterIndex) )
1399     Если ( GetNumDevicesInCluster(ClusterIndex) >= InReport->GetNumParticipantsRequired() )
1401       Записывает в bIsRunnable значение true
1402       Выходит из ближайшего цикла или switch — break;
1407 Возвращает bIsRunnable
```

<a id="sym-935279"></a>

## FAutomationControllerManager::HandleFindWorkersResponseMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1413 · function

```
void FAutomationControllerManager::HandleFindWorkersResponseMessage(const FAutomationWorkerFindWorkersResponse & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1413–1431

```
1415 Вызывает UE_LOGF(LogAutomationController, Log, "Received FindWorkersResponseMessage from %ls", *Context->GetSender().ToString())
1417 Если ( Message.SessionId == ActiveSessionId )
1419   Вызывает DeviceClusterManager.AddDeviceFromMessage(Context->GetSender(), Message, DeviceGroupFlags)
1422 Если (AutomationTestState == EAutomationControllerModuleState::Running)
1424   Вызывает UE_LOGF(LogAutomationController, Verbose, "Already running test. Don't request tests from %ls", *Context->GetSender().ToString())
1425   Завершает вызов без значения
1428 Вызывает RequestTests()
1430 Вызывает SetControllerStatus(EAutomationControllerModuleState::Ready)
```

<a id="sym-935280"></a>

## FAutomationControllerManager::HandlePongMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1433 · function

```
void FAutomationControllerManager::HandlePongMessage(const FAutomationWorkerPong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1433–1437

```
1435 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1436 Вызывает AddPingResult(Message.InstanceId)
```

<a id="sym-935281"></a>

## FAutomationControllerManager::HandleReceivedScreenShot

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1439 · function

```
void FAutomationControllerManager::HandleReceivedScreenShot(const FAutomationWorkerScreenImage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1439–1497

```
1441 Вызывает UE_LOGF(LogAutomationController, Log, "ReceivedScreenShot for %ls (%dx%d) from %ls", *Message.Metadata.TestName, Message.Metadata.Width, Message.Metadata.Height, *Context->GetSender().ToString())
1442 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1444 Объявляет — bool bTree = true;
1446 Объявляет — FString OutputSubFolder = FPaths::Combine(Message.Metadata.Context, Message.Metadata.ScreenShotName);
1447 Объявляет — FString OutputFolder = FPaths::Combine(FPaths::AutomationTransientDir(), FPaths::GetPath(Message.ScreenShotName));
1449 Объявляет — FString IncomingFileName = FPaths::Combine(OutputFolder,FPaths::GetCleanFilename(Message.ScreenShotName));
1450 Объявляет — FString TraceFileName = FPaths::ChangeExtension(IncomingFileName, TEXT(".rdc"));
1452 Объявляет — FString DirectoryPath = FPaths::GetPath(IncomingFileName);
1454 Если (!IFileManager::Get().MakeDirectory(*DirectoryPath, bTree))
1456   Вызывает UE_LOGF(LogAutomationController, Error, "Failed to create directory %ls for incoming screenshot", *DirectoryPath)
1457   Завершает вызов без значения
1460 Если (!FFileHelper::SaveArrayToFile(Message.ScreenImage, *IncomingFileName))
1462   Объявляет — uint32 WriteErrorCode = FPlatformMisc::GetLastError();
1463   Объявляет — TCHAR WriteErrorBuffer[2048];
1464   Вызывает FPlatformMisc::GetSystemErrorMessage(WriteErrorBuffer, 2048, WriteErrorCode)
1465   Вызывает UE_LOGF(LogAutomationController, Warning, "Fail to save screenshot to %ls. WriteError: %u (%ls)", *IncomingFileName, WriteErrorCode, WriteErrorBuffer)
1466   Завершает вызов без значения
1469 Если (Message.FrameTrace.Num() > 0)
1471   Если (!FFileHelper::SaveArrayToFile(Message.FrameTrace, *TraceFileName))
1473     Объявляет — uint32 WriteErrorCode = FPlatformMisc::GetLastError();
1474     Объявляет — TCHAR WriteErrorBuffer[2048];
1475     Вызывает FPlatformMisc::GetSystemErrorMessage(WriteErrorBuffer, 2048, WriteErrorCode)
1476     Вызывает UE_LOGF(LogAutomationController, Warning, "Faild to save frame trace to %ls. WriteError: %u (%ls)", *TraceFileName, WriteErrorCode, WriteErrorBuffer)
1483 Объявляет — FString Json;
1484 Если ( FJsonObjectConverter::UStructToJsonObjectString(Message.Metadata, Json) )
1486   Объявляет — FString MetadataPath = FPaths::ChangeExtension(IncomingFileName, TEXT("json"));
1487   Вызывает FFileHelper::SaveStringToFile(Json, *MetadataPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
1491 Объявляет — TSharedRef<FComparisonEntry> Comparison = MakeShareable(new FComparisonEntry());
1492 Записывает в Comparison->Sender значение Context->GetSender()
1493 Записывает в Comparison->InstanceId значение Message.InstanceId
1494 Записывает в Comparison->PendingComparison значение ScreenshotManager->CompareScreenshotAsync(IncomingFileName, Message.Metadata, EScreenShotCompareOptions::DiscardImage)
1496 Вызывает ComparisonQueue.Enqueue(Comparison)
```

<a id="sym-935282"></a>

## FAutomationControllerManager::HandleReceivedComparisonResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1499 · function

```
void FAutomationControllerManager::HandleReceivedComparisonResult(const FAutomationWorkerImageComparisonResults & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1499–1503

```
1501 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1502 Вызывает ReportImageComparisonResult(Message)
```

<a id="sym-935283"></a>

## FAutomationControllerManager::HandleTestDataRequest

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1505 · function

```
void FAutomationControllerManager::HandleTestDataRequest(const FAutomationWorkerTestDataRequest & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1505–1553

```
1507 Вызывает UE_LOGF(LogAutomationController, Log, "Received TestDataRequest from %ls", *Context->GetSender().ToString())
1508 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1510 Объявляет — const FString TestDataRoot = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TEXT("Test"));
1511 Объявляет — const FString DataFile = Message.DataType / Message.DataPlatform / Message.DataTestName / Message.DataName + TEXT(".json");
1512 Объявляет — const FString DataFullPath = TestDataRoot / DataFile;
1515 Объявляет — const bool bTree = true;
1516 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(DataFile), bTree)
1518 Объявляет — bool bIsNew = true;
1519 Объявляет — FString ResponseJsonData = Message.JsonData;
1521 Если ( FPaths::FileExists(DataFullPath) )
1523   Если ( FFileHelper::LoadFileToString(ResponseJsonData, *DataFullPath) )
1525     Записывает в bIsNew значение false
1527   Иначе
1533 Если ( bIsNew )
1536   Объявляет — FString IncomingTestData = FPaths::Combine(FPaths::AutomationTransientDir(), TEXT("Data/"), DataFile);
1538   Если ( FFileHelper::SaveStringToFile(Message.JsonData, *IncomingTestData) )
1542   Иначе
1548 Объявляет — FAutomationWorkerTestDataResponse* ResponseMessage = FMessageEndpoint::MakeMessage<FAutomationWorkerTestDataResponse>();
1549 Записывает в ResponseMessage->bIsNew значение bIsNew
1550 Записывает в ResponseMessage->JsonData значение ResponseJsonData
1552 Вызывает SendMessage(ResponseMessage, ResponseMessage->StaticStruct(), Context->GetSender())
```

<a id="sym-935284"></a>

## FAutomationControllerManager::HandlePerformanceDataRequest

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1555 · function

```
void FAutomationControllerManager::HandlePerformanceDataRequest(const FAutomationWorkerPerformanceDataRequest & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1555–1565

```
1558 Вызывает UE_LOGF(LogAutomationController, Log, "Received PerformanceDataRequest from %ls", *Context->GetSender().ToString())
1560 Объявляет — FAutomationWorkerPerformanceDataResponse* ResponseMessage = FMessageEndpoint::MakeMessage<FAutomationWorkerPerformanceDataResponse>();
1561 Записывает в ResponseMessage->bSuccess значение true
1562 Записывает в ResponseMessage->ErrorMessage значение TEXT("")
1564 Вызывает SendMessage(ResponseMessage, ResponseMessage->StaticStruct(), Context->GetSender())
```

<a id="sym-935285"></a>

## FAutomationControllerManager::HandleRequestNextNetworkCommandMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1567 · function

```
void FAutomationControllerManager::HandleRequestNextNetworkCommandMessage(const FAutomationWorkerRequestNextNetworkCommand & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1567–1609

```
1569 Вызывает UE_LOGF(LogAutomationController, Log, "Received RequestNextNetworkCommandMessage from %ls", *Context->GetSender().ToString())
1570 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1573 Если ( Message.ExecutionCount == ExecutionCount )
1576   Объявляет — int32 ClusterIndex;
1577   Объявляет — int32 DeviceIndex;
1579   Вызывает verify(DeviceClusterManager.FindDevice(Message.InstanceId, ClusterIndex, DeviceIndex))
1582   Объявляет — TSharedPtr<IAutomationReport> Report = DeviceClusterManager.GetTest(ClusterIndex, DeviceIndex);
1583   Вызывает check(Report.IsValid())
1586   Объявляет — bool bAllResponsesReceived = Report->IncrementNetworkCommandResponses();
1589   Если ( bAllResponsesReceived && ( ClusterDistributionMask & ( 1 << ClusterIndex ) ) )
1592     Вызывает Report->ResetNetworkCommandResponses()
1595     Объявляет — TArray<FMessageAddress> DeviceAddresses = DeviceClusterManager.GetDevicesReservedForTest(ClusterIndex, Report);
1596     Вызывает check(DeviceAddresses.Num() == Report->GetNumParticipantsRequired())
1599     Цикл — for ( int32 AddressIndex = 0; AddressIndex < DeviceAddresses.Num(); ++AddressIndex )
1602       Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerNextNetworkCommandReply>(), FAutomationWorkerNextNetworkCommandReply::StaticStruct(), DeviceAddresses[AddressIndex] )
```

<a id="sym-935286"></a>

## FAutomationControllerManager::HandleRequestTestsReplyCompleteMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1611 · function

```
void FAutomationControllerManager::HandleRequestTestsReplyCompleteMessage(const FAutomationWorkerRequestTestsReplyComplete & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1611–1628

```
1613 Вызывает UE_LOGF(LogAutomationController, Log, "Received RequestTestsReplyCompleteMessage from %ls", *Context->GetSender().ToString())
1614 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1616 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Controller"))
1617 Объявляет — TArray<FAutomationTestInfo> TestInfo;
1618 Вызывает TestInfo.Reset(Message.Tests.Num())
1619 Перебор — for (const FAutomationWorkerSingleTestReply& SingleTestReply : Message.Tests)
1621   Объявляет — FAutomationTestInfo NewTest = SingleTestReply.GetTestInfo();
1622   Вызывает TestInfo.Add(NewTest)
1625 Вызывает UE_LOGF(LogAutomationController, Log, "%d tests available on %ls", TestInfo.Num(), *Context->GetSender().ToString())
1627 Вызывает SetTestNames(Message.InstanceId, TestInfo)
```

<a id="sym-935287"></a>

## FAutomationControllerManager::HandleReceivedTelemetryData

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1630 · function

```
void FAutomationControllerManager::HandleReceivedTelemetryData(const FAutomationWorkerTelemetryData & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1630–1634

```
1632 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1633 Вызывает FAutomationTelemetry::HandleAddTelemetry(Message)
```

<a id="sym-935288"></a>

## FAutomationControllerManager::ReportAutomationResult

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1636 · function

```
void FAutomationControllerManager::ReportAutomationResult(const TSharedPtr<IAutomationReport> InReport,int32 ClusterIndex,int32 PassIndex)
```

AST · строки 1636–1719

```
1639 Объявляет — FName CategoryName = "LogAutomationController";
1640 Ветка препроцессора — #if WITH_EDITOR
1641   Объявляет — FMessageLog AutomationEditorLog("AutomationTestingLog");
1643   Вызывает AutomationEditorLog.SuppressLoggingToOutputLog(true)
1644   Вызывает AutomationEditorLog.Open()
1647 Объявляет — const FAutomationTestResults& Results = InReport->GetResults(ClusterIndex, PassIndex);
1648 Объявляет — const FString StateString = AutomationStateToString(Results.State);
1651 Ветка препроцессора — #if WITH_EDITOR
1652   Объявляет — FFormatNamedArguments Arguments;
1653   Вызывает Arguments.Add(TEXT("TestName"), FText::FromString(InReport->GetFullTestPath()))
1654   Вызывает Arguments.Add(TEXT("Result"), FText::FromString(StateString))
1655   Объявляет — TSharedRef<FTextToken> Token = FTextToken::Create(FText::Format(LOCTEXT("TestSuccessOrFailure", "Test '{TestName}' completed with result '{Result}'"), Arguments));
1657   Если (Results.State == EAutomationState::Success)
1659     Вызывает AutomationEditorLog.Info()->AddToken(Token)
1661   Иначе
1661     Если (Results.State == EAutomationState::Skipped)
1663       Вызывает AutomationEditorLog.Warning()->AddToken(Token)
1665     Иначе
1667       Вызывает AutomationEditorLog.Error()->AddToken(Token)
1672 Объявляет — FString ResultString = FString::Printf(AutomationStateFormat, *StateString, *InReport->GetDisplayName(), *InReport->GetFullTestPath());
1673 Если (Results.State == EAutomationState::Fail)
1675   Вызывает UE_LOGF(LogAutomationController, Error, "%ls", *ResultString)
1677 Иначе
1679   Вызывает UE_LOGF(LogAutomationController, Display, "%ls", *ResultString)
1683 Вызывает UE_LOG(LogAutomationController, Log, BeginEventsFormat, *InReport->GetFullTestPath())
1685 Перебор — for (const FAutomationExecutionEntry& Entry : Results.GetEntries())
1687   Ветка препроцессора — #if WITH_EDITOR
1688     Объявляет — TSharedRef<FTextToken> TextToken = FTextToken::Create(FText::FromString(Entry.ToStringFormattedEditorLog()), false);
1690   Выбор ветви — switch (Entry.Event.Type)
1692     Ветка EAutomationEventType::Info
1693       Вызывает UE_LOGF(LogAutomationController, Log, "%ls", *Entry.ToString())
1694     Ветка препроцессора — #if WITH_EDITOR
1695       Вызывает AutomationEditorLog.Info()->AddToken(TextToken)
1697     Выходит из ближайшего цикла или switch — break;
1698     Ветка EAutomationEventType::Warning
1699       Вызывает UE_LOGF(LogAutomationController, Warning, "%ls", *Entry.ToString())
1700     Ветка препроцессора — #if WITH_EDITOR
1701       Вызывает AutomationEditorLog.Warning()->AddToken(TextToken)
1703     Выходит из ближайшего цикла или switch — break;
1704     Ветка EAutomationEventType::Error
1705       Вызывает UE_LOGF(LogAutomationController, Error, "%ls", *Entry.ToString())
1706     Ветка препроцессора — #if WITH_EDITOR
1707       Вызывает AutomationEditorLog.Error()->AddToken(TextToken)
1709     Выходит из ближайшего цикла или switch — break;
1713 Вызывает UE_LOG(LogAutomationController, Log, EndEventsFormat, *InReport->GetFullTestPath())
1715 Операция — #undef AutomationSuccessFormat
1716 Операция — #undef AutomationFailureFormat
1717 Операция — #undef BeginEventsFormat
1718 Операция — #undef EndEventsFormat
```

<a id="sym-935289"></a>

## FAutomationControllerManager::HandleRunTestsReplyMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1722 · function

```
void FAutomationControllerManager::HandleRunTestsReplyMessage(const FAutomationWorkerRunTestsReply & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1722–1762

```
1724 Вызывает DeviceClusterManager.UpdateDeviceFromMessage(Context->GetSender(), Message)
1727 Если ( Message.ExecutionCount == ExecutionCount )
1729   Объявляет — FAutomationTestResults TestResults;
1731   Записывает в TestResults.State значение Message.State
1732   Записывает в TestResults.Duration значение Message.Duration
1735   Объявляет — int32 ClusterIndex;
1736   Объявляет — int32 DeviceIndex;
1738   Вызывает verify(DeviceClusterManager.FindDevice(Message.InstanceId, ClusterIndex, DeviceIndex))
1739   Записывает в TestResults.GameInstance значение DeviceClusterManager.GetClusterGameInstanceId(ClusterIndex, DeviceIndex).ToString()
1740   Вызывает TestResults.SetEvents(Message.Entries, Message.WarningTotal, Message.ErrorTotal)
1743   Объявляет — TSharedPtr<IAutomationReport> Report = DeviceClusterManager.GetTest(ClusterIndex, DeviceIndex);
1744   Если (Report.IsValid())
1746     Вызывает Report->SetResults(ClusterIndex, CurrentTestPass, TestResults)
1748     Объявляет — const FAutomationTestResults& FinalResults = Report->GetResults(ClusterIndex, CurrentTestPass);
1750     Вызывает ReportAutomationResult(Report, ClusterIndex, CurrentTestPass)
1753     Вызывает CollectTestResults(Report, FinalResults)
1757   Вызывает DeviceClusterManager.SetTest(ClusterIndex, DeviceIndex, NULL)
1761 Вызывает RemoveTestRunning(Message.InstanceId)
```

<a id="sym-935290"></a>

## FAutomationControllerManager::HandleWorkerOfflineMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1764 · function

```
void FAutomationControllerManager::HandleWorkerOfflineMessage(const FAutomationWorkerWorkerOffline & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1764–1768

```
1766 Объявляет — FGuid DeviceInstanceId = Message.InstanceId;
1767 Вызывает DeviceClusterManager.Remove(DeviceInstanceId)
```

<a id="sym-935291"></a>

## FAutomationControllerManager::IsDeviceGroupFlagSet

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1770 · function

```
bool FAutomationControllerManager::IsDeviceGroupFlagSet(EAutomationDeviceGroupTypes::Type InDeviceGroup) const
```

AST · строки 1770–1774

```
1772 Объявляет — const uint32 FlagMask = 1 << InDeviceGroup;
1773 Возвращает (DeviceGroupFlags & FlagMask) > 0
```

<a id="sym-935292"></a>

## FAutomationControllerManager::ToggleDeviceGroupFlag

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1776 · function

```
void FAutomationControllerManager::ToggleDeviceGroupFlag(EAutomationDeviceGroupTypes::Type InDeviceGroup)
```

AST · строки 1776–1780

```
1778 Объявляет — const uint32 FlagMask = 1 << InDeviceGroup;
1779 Записывает в DeviceGroupFlags значение DeviceGroupFlags ^ FlagMask
```

<a id="sym-935293"></a>

## FAutomationControllerManager::UpdateDeviceGroups

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1782 · function

```
void FAutomationControllerManager::UpdateDeviceGroups()
```

AST · строки 1782–1789

```
1784 Вызывает DeviceClusterManager.ReGroupDevices( DeviceGroupFlags )
1787 Объявляет — int32 NumOfClusters = DeviceClusterManager.GetNumClusters();
1788 Вызывает ReportManager.ClustersUpdated(NumOfClusters)
```

<a id="sym-935294"></a>

## FAutomationControllerManager::ResetAutomationTestTimeout

Source/Developer/AutomationController/Private/AutomationControllerManager.cpp, строка 1791 · function

```
void FAutomationControllerManager::ResetAutomationTestTimeout(const TCHAR * Reason)
```

AST · строки 1791–1795

```
1794 Записывает в LastTimeUpdateTicked значение FPlatformTime::Seconds()
```

<a id="sym-935295"></a>

## FAutomatedTestResult::FAutomatedTestResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 53 · function

```
FAutomatedTestResult::FAutomatedTestResult()
```

AST · строки 53–60

```
55 Записывает в Warnings значение 0
56 Записывает в Errors значение 0
57 Записывает в State значение EAutomationState::NotRun
58 Записывает в Duration значение 0
59 Записывает в DateTime значение 0
```

<a id="sym-935296"></a>

## FAutomatedTestResult::SetEvents

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 62 · function

```
void FAutomatedTestResult::SetEvents(const TArray<FAutomationExecutionEntry> & InEntries,int32 InWarnings,int32 InErrors)
```

AST · строки 62–67

```
64 Записывает в Entries значение InEntries
65 Записывает в Warnings значение InWarnings
66 Записывает в Errors значение InErrors
```

<a id="sym-935297"></a>

## FAutomatedTestResult::AddEvent

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 69 · function

```
void FAutomatedTestResult::AddEvent(EAutomationEventType EvenType,const FString & InMessage)
```

AST · строки 69–84

```
71 Вызывает Entries.Add(FAutomationExecutionEntry(FAutomationEvent(EvenType, InMessage)))
73 Выбор ветви — switch (EvenType)
75   Ветка EAutomationEventType::Warning
76     Операция — Warnings++
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EAutomationEventType::Error
79     Операция — Errors++
80     Выходит из ближайшего цикла или switch — break;
81   Ветка default
82     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-935298"></a>

## FAutomatedTestResult::SetArtifacts

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 86 · function

```
void FAutomatedTestResult::SetArtifacts(const TArray<FAutomationArtifact> & InArtifacts)
```

Выполняет присваивание Artifacts из InArtifacts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в Artifacts значение InArtifacts
```

<a id="sym-935299"></a>

## FAutomatedTestResult::GetWarningTotal

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 91 · function

```
int32 FAutomatedTestResult::GetWarningTotal() const
```

AST · строки 91–91

```
91 Возвращает Warnings
```

<a id="sym-935300"></a>

## FAutomatedTestResult::GetErrorTotal

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 92 · function

```
int32 FAutomatedTestResult::GetErrorTotal() const
```

AST · строки 92–92

```
92 Возвращает Errors
```

<a id="sym-935301"></a>

## FAutomatedTestResult::GetEntries

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 94 · function

```
const TArray<FAutomationExecutionEntry> & FAutomatedTestResult::GetEntries() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Entries
```

<a id="sym-935302"></a>

## FAutomatedTestResult::GetArtifacts

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 95 · function

```
TArray<FAutomationArtifact> & FAutomatedTestResult::GetArtifacts()
```

Границы Ctags · строки 95–95

```
95 Возвращает Artifacts
```

<a id="sym-935303"></a>

## FAutomatedTestPassResults::FAutomatedTestPassResults

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 118 · function

```
FAutomatedTestPassResults::FAutomatedTestPassResults()
```

AST · строки 118–129

```
119 Инициализирует — : ReportCreatedOn(0) , Succeeded(0) , SucceededWithWarnings(0) , Failed(0) , NotRun(0) , InProcess(0) , TotalDuration(0) , ComparisonExported(false) , IsRequired(false)
128 Пустое тело функции.
```

<a id="sym-935304"></a>

## FAutomatedTestPassResults::GetTotalTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 168 · function

```
int32 FAutomatedTestPassResults::GetTotalTests() const
```

AST · строки 168–171

```
170 Возвращает Succeeded + SucceededWithWarnings + Failed + NotRun + InProcess
```

<a id="sym-935305"></a>

## FAutomatedTestPassResults::AddTestResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 173 · prototype

```
void FAutomatedTestPassResults::AddTestResult(const IAutomationReportPtr & TestReport)
```

[Разбор связанной реализации](symbols-0936.md#sym-935235)

<a id="sym-935306"></a>

## FAutomatedTestPassResults::GetTestResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 175 · prototype

```
FAutomatedTestResult & FAutomatedTestPassResults::GetTestResult(const IAutomationReportPtr & TestReport)
```

[Разбор связанной реализации](symbols-0936.md#sym-935236)

<a id="sym-935307"></a>

## FAutomatedTestPassResults::ReBuildTestsMapIndex

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 177 · prototype

```
void FAutomatedTestPassResults::ReBuildTestsMapIndex()
```

[Разбор связанной реализации](symbols-0936.md#sym-935237)

<a id="sym-935308"></a>

## FAutomatedTestPassResults::ReflectResultStateToReport

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 179 · prototype

```
bool FAutomatedTestPassResults::ReflectResultStateToReport(IAutomationReportPtr & TestReport)
```

[Разбор связанной реализации](symbols-0936.md#sym-935238)

<a id="sym-935309"></a>

## FAutomatedTestPassResults::UpdateTestResultStatus

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 181 · prototype

```
void FAutomatedTestPassResults::UpdateTestResultStatus(const IAutomationReportPtr & TestReport,EAutomationState State,bool bHasWarning=false)
```

[Разбор связанной реализации](symbols-0936.md#sym-935239)

<a id="sym-935310"></a>

## FAutomatedTestPassResults::ClearAllEntries

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 183 · function

```
void FAutomatedTestPassResults::ClearAllEntries()
```

AST · строки 183–195

```
185 Вызывает Devices.Empty()
186 Записывает в Succeeded значение 0
187 Записывает в SucceededWithWarnings значение 0
188 Записывает в Failed значение 0
189 Записывает в NotRun значение 0
190 Записывает в InProcess значение 0
191 Записывает в TotalDuration значение 0
192 Записывает в IsRequired значение false
193 Вызывает TestsMapIndex.Empty()
194 Вызывает Tests.Empty()
```

<a id="sym-935311"></a>

## FAutomationControllerManager::FAutomationControllerManager

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 205 · prototype

```
FAutomationControllerManager::FAutomationControllerManager()
```

[Разбор связанной реализации](symbols-0936.md#sym-935240)

<a id="sym-935312"></a>

## FAutomationControllerManager::RequestAvailableWorkers

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 208 · prototype

```
void FAutomationControllerManager::RequestAvailableWorkers(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0936.md#sym-935242)

Комментарий исходника

```
IAutomationController Interface
```

<a id="sym-935313"></a>

## FAutomationControllerManager::IsReadyForTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 209 · prototype

```
bool FAutomationControllerManager::IsReadyForTests()
```

[Разбор связанной реализации](symbols-0936.md#sym-935241)

<a id="sym-935314"></a>

## FAutomationControllerManager::RequestTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 210 · prototype

```
void FAutomationControllerManager::RequestTests()
```

[Разбор связанной реализации](symbols-0936.md#sym-935243)

<a id="sym-935315"></a>

## FAutomationControllerManager::RunTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 211 · prototype

```
void FAutomationControllerManager::RunTests(const bool bIsLocalSession)
```

[Разбор связанной реализации](symbols-0936.md#sym-935244)

<a id="sym-935316"></a>

## FAutomationControllerManager::StopTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 212 · prototype

```
void FAutomationControllerManager::StopTests()
```

[Разбор связанной реализации](symbols-0936.md#sym-935245)

<a id="sym-935317"></a>

## FAutomationControllerManager::Init

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 213 · prototype

```
void FAutomationControllerManager::Init()
```

[Разбор связанной реализации](symbols-0936.md#sym-935246)

<a id="sym-935318"></a>

## FAutomationControllerManager::RequestLoadAsset

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 214 · prototype

```
void FAutomationControllerManager::RequestLoadAsset(const FString & InAssetName)
```

[Разбор связанной реализации](symbols-0936.md#sym-935247)

<a id="sym-935319"></a>

## FAutomationControllerManager::Tick

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 215 · prototype

```
void FAutomationControllerManager::Tick()
```

[Разбор связанной реализации](symbols-0936.md#sym-935248)

<a id="sym-935320"></a>

## FAutomationControllerManager::SetNumPasses

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 217 · function

```
void FAutomationControllerManager::SetNumPasses(const int32 InNumPasses)
```

Выполняет присваивание NumTestPasses из InNumPasses. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в NumTestPasses значение InNumPasses
```

<a id="sym-935321"></a>

## FAutomationControllerManager::GetNumPasses

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 222 · function

```
int32 FAutomationControllerManager::GetNumPasses()
```

AST · строки 222–225

```
224 Возвращает NumTestPasses
```

<a id="sym-935322"></a>

## FAutomationControllerManager::IsSendAnalytics

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 227 · function

```
bool FAutomationControllerManager::IsSendAnalytics() const
```

AST · строки 227–230

```
229 Возвращает bSendAnalytics
```

<a id="sym-935323"></a>

## FAutomationControllerManager::SetSendAnalytics

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 232 · function

```
void FAutomationControllerManager::SetSendAnalytics(const bool bNewValue)
```

Выполняет присваивание bSendAnalytics из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в bSendAnalytics значение bNewValue
```

<a id="sym-935324"></a>

## FAutomationControllerManager::KeepPIEOpen

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 237 · function

```
bool FAutomationControllerManager::KeepPIEOpen() const
```

AST · строки 237–240

```
239 Возвращает bKeepPIEOpen
```

<a id="sym-935325"></a>

## FAutomationControllerManager::SetKeepPIEOpen

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 242 · function

```
void FAutomationControllerManager::SetKeepPIEOpen(const bool bNewValue)
```

Выполняет присваивание bKeepPIEOpen из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в bKeepPIEOpen значение bNewValue
```

<a id="sym-935326"></a>

## FAutomationControllerManager::SetFilter

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 247 · function

```
void FAutomationControllerManager::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter)
```

Передаёт управление ReportManager.SetFilter с аргументами  InFilter . Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает ReportManager.SetFilter( InFilter )
```

<a id="sym-935327"></a>

## FAutomationControllerManager::GetFilteredReports

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 252 · function

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationControllerManager::GetFilteredReports()
```

Возвращает результат ReportManager.GetFilteredReports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–255

```
254 Возвращает ReportManager.GetFilteredReports()
```

<a id="sym-935328"></a>

## FAutomationControllerManager::GetEnabledReports

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 257 · function

```
TArray<TSharedPtr<IAutomationReport>> FAutomationControllerManager::GetEnabledReports()
```

Возвращает результат ReportManager.GetEnabledTestReports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает ReportManager.GetEnabledTestReports()
```

<a id="sym-935329"></a>

## FAutomationControllerManager::GetNumDeviceClusters

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 262 · function

```
int32 FAutomationControllerManager::GetNumDeviceClusters() const
```

Возвращает результат DeviceClusterManager.GetNumClusters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает DeviceClusterManager.GetNumClusters()
```

<a id="sym-935330"></a>

## FAutomationControllerManager::GetNumDevicesInCluster

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 267 · function

```
int32 FAutomationControllerManager::GetNumDevicesInCluster(const int32 ClusterIndex) const
```

Возвращает результат DeviceClusterManager.GetNumDevicesInCluster с аргументами ClusterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает DeviceClusterManager.GetNumDevicesInCluster(ClusterIndex)
```

<a id="sym-935331"></a>

## FAutomationControllerManager::GetClusterGroupName

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 272 · function

```
FString FAutomationControllerManager::GetClusterGroupName(const int32 ClusterIndex) const
```

Возвращает результат DeviceClusterManager.GetClusterGroupName с аргументами ClusterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает DeviceClusterManager.GetClusterGroupName(ClusterIndex)
```

<a id="sym-935332"></a>

## FAutomationControllerManager::GetDeviceTypeName

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 277 · function

```
FString FAutomationControllerManager::GetDeviceTypeName(const int32 ClusterIndex) const
```

Возвращает результат DeviceClusterManager.GetClusterDeviceType с аргументами ClusterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает DeviceClusterManager.GetClusterDeviceType(ClusterIndex)
```

<a id="sym-935333"></a>

## FAutomationControllerManager::GetDeviceName

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 282 · function

```
FString FAutomationControllerManager::GetDeviceName(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Возвращает результат DeviceClusterManager.GetClusterDeviceName с аргументами ClusterIndex, DeviceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает DeviceClusterManager.GetClusterDeviceName(ClusterIndex, DeviceIndex)
```

<a id="sym-935334"></a>

## FAutomationControllerManager::GetGameInstanceId

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 287 · function

```
FGuid FAutomationControllerManager::GetGameInstanceId(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Возвращает результат DeviceClusterManager.GetClusterGameInstanceId с аргументами ClusterIndex, DeviceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает DeviceClusterManager.GetClusterGameInstanceId(ClusterIndex, DeviceIndex)
```

<a id="sym-935335"></a>

## FAutomationControllerManager::GetGameInstanceName

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 292 · function

```
FString FAutomationControllerManager::GetGameInstanceName(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Возвращает результат DeviceClusterManager.GetClusterGameInstance с аргументами ClusterIndex, DeviceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает DeviceClusterManager.GetClusterGameInstance(ClusterIndex, DeviceIndex)
```

<a id="sym-935336"></a>

## FAutomationControllerManager::SetVisibleTestsEnabled

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 297 · function

```
void FAutomationControllerManager::SetVisibleTestsEnabled(const bool bEnabled)
```

AST · строки 297–300

```
299 Вызывает ReportManager.SetVisibleTestsEnabled (bEnabled)
```

<a id="sym-935337"></a>

## FAutomationControllerManager::GetEnabledTestsNum

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 302 · function

```
int32 FAutomationControllerManager::GetEnabledTestsNum() const
```

Возвращает результат ReportManager.GetEnabledTestsNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает ReportManager.GetEnabledTestsNum()
```

<a id="sym-935338"></a>

## FAutomationControllerManager::GetEnabledTestNames

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 307 · function

```
void FAutomationControllerManager::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames) const
```

Передаёт управление ReportManager.GetEnabledTestNames с аргументами OutEnabledTestNames. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает ReportManager.GetEnabledTestNames(OutEnabledTestNames)
```

<a id="sym-935339"></a>

## FAutomationControllerManager::GetFilteredTestNames

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 312 · function

```
void FAutomationControllerManager::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames) const
```

Передаёт управление ReportManager.GetFilteredTestNames с аргументами OutFilteredTestNames. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает ReportManager.GetFilteredTestNames(OutFilteredTestNames)
```

<a id="sym-935340"></a>

## FAutomationControllerManager::SetEnabledTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 317 · function

```
void FAutomationControllerManager::SetEnabledTests(const TArray<FString> & EnabledTests)
```

Передаёт управление ReportManager.SetEnabledTests с аргументами EnabledTests. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает ReportManager.SetEnabledTests(EnabledTests)
```

<a id="sym-935341"></a>

## FAutomationControllerManager::GetTestState

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 322 · function

```
EAutomationControllerModuleState::Type FAutomationControllerManager::GetTestState() const
```

AST · строки 322–325

```
324 Возвращает AutomationTestState
```

<a id="sym-935342"></a>

## FAutomationControllerManager::SetDeveloperDirectoryIncluded

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 327 · function

```
void FAutomationControllerManager::SetDeveloperDirectoryIncluded(const bool bInDeveloperDirectoryIncluded)
```

Выполняет присваивание bDeveloperDirectoryIncluded из bInDeveloperDirectoryIncluded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в bDeveloperDirectoryIncluded значение bInDeveloperDirectoryIncluded
```

<a id="sym-935343"></a>

## FAutomationControllerManager::IsDeveloperDirectoryIncluded

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 332 · function

```
bool FAutomationControllerManager::IsDeveloperDirectoryIncluded(void) const
```

AST · строки 332–335

```
334 Возвращает bDeveloperDirectoryIncluded
```

<a id="sym-935344"></a>

## FAutomationControllerManager::SetRequestedTestFlags

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 337 · function

```
void FAutomationControllerManager::SetRequestedTestFlags(const EAutomationTestFlags InRequestedTestFlags)
```

AST · строки 337–341

```
339 Записывает в RequestedTestFlags значение InRequestedTestFlags
340 Вызывает RequestTests()
```

<a id="sym-935345"></a>

## FAutomationControllerManager::CheckTestResultsAvailable

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 343 · function

```
const bool FAutomationControllerManager::CheckTestResultsAvailable() const
```

AST · строки 343–346

```
345 Возвращает bTestResultsAvailable
```

<a id="sym-935346"></a>

## FAutomationControllerManager::ReportsHaveErrors

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 348 · function

```
const bool FAutomationControllerManager::ReportsHaveErrors() const
```

AST · строки 348–351

```
350 Возвращает bHasErrors
```

<a id="sym-935347"></a>

## FAutomationControllerManager::ReportsHaveWarnings

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 353 · function

```
const bool FAutomationControllerManager::ReportsHaveWarnings() const
```

AST · строки 353–356

```
355 Возвращает bHasWarning
```

<a id="sym-935348"></a>

## FAutomationControllerManager::ReportsHaveLogs

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 358 · function

```
const bool FAutomationControllerManager::ReportsHaveLogs() const
```

AST · строки 358–361

```
360 Возвращает bHasLogs
```

<a id="sym-935349"></a>

## FAutomationControllerManager::ClearAutomationReports

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 363 · function

```
void FAutomationControllerManager::ClearAutomationReports()
```

Передаёт управление ReportManager.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает ReportManager.Empty()
```

<a id="sym-935350"></a>

## FAutomationControllerManager::ExportReport

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 368 · prototype

```
const bool FAutomationControllerManager::ExportReport(uint32 FileExportTypeMask)
```

[Разбор связанной реализации](symbols-0936.md#sym-935277)

<a id="sym-935351"></a>

## FAutomationControllerManager::IsTestRunnable

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 369 · prototype

```
bool FAutomationControllerManager::IsTestRunnable(IAutomationReportPtr InReport) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935278)

<a id="sym-935352"></a>

## FAutomationControllerManager::RemoveCallbacks

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 370 · prototype

```
void FAutomationControllerManager::RemoveCallbacks()
```

[Разбор связанной реализации](symbols-0936.md#sym-935265)

<a id="sym-935353"></a>

## FAutomationControllerManager::Shutdown

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 371 · prototype

```
void FAutomationControllerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0936.md#sym-935264)

<a id="sym-935354"></a>

## FAutomationControllerManager::Startup

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 372 · prototype

```
void FAutomationControllerManager::Startup()
```

[Разбор связанной реализации](symbols-0936.md#sym-935263)

<a id="sym-935355"></a>

## FAutomationControllerManager::OnShutdown

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 374 · function

```
FOnAutomationControllerManagerShutdown & FAutomationControllerManager::OnShutdown()
```

Границы Ctags · строки 374–377

```
376 Возвращает ShutdownDelegate
```

<a id="sym-935356"></a>

## FAutomationControllerManager::OnTestsAvailable

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 379 · function

```
FOnAutomationControllerManagerTestsAvailable & FAutomationControllerManager::OnTestsAvailable()
```

Границы Ctags · строки 379–382

```
381 Возвращает TestsAvailableDelegate
```

<a id="sym-935357"></a>

## FAutomationControllerManager::OnTestsRefreshed

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 384 · function

```
FOnAutomationControllerTestsRefreshed & FAutomationControllerManager::OnTestsRefreshed()
```

Границы Ctags · строки 384–387

```
386 Возвращает TestsRefreshedDelegate
```

<a id="sym-935358"></a>

## FAutomationControllerManager::OnTestsComplete

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 389 · function

```
FOnAutomationControllerTestsComplete & FAutomationControllerManager::OnTestsComplete()
```

Границы Ctags · строки 389–392

```
391 Возвращает TestsCompleteDelegate
```

<a id="sym-935359"></a>

## FAutomationControllerManager::OnControllerReset

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 394 · function

```
FOnAutomationControllerReset & FAutomationControllerManager::OnControllerReset()
```

Границы Ctags · строки 394–397

```
396 Возвращает ControllerResetDelegate
```

<a id="sym-935360"></a>

## FAutomationControllerManager::IsDeviceGroupFlagSet

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 400 · prototype

```
bool FAutomationControllerManager::IsDeviceGroupFlagSet(EAutomationDeviceGroupTypes::Type InDeviceGroup) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935291)

<a id="sym-935361"></a>

## FAutomationControllerManager::ToggleDeviceGroupFlag

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 401 · prototype

```
void FAutomationControllerManager::ToggleDeviceGroupFlag(EAutomationDeviceGroupTypes::Type InDeviceGroup)
```

[Разбор связанной реализации](symbols-0936.md#sym-935292)

<a id="sym-935362"></a>

## FAutomationControllerManager::UpdateDeviceGroups

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 402 · prototype

```
void FAutomationControllerManager::UpdateDeviceGroups()
```

[Разбор связанной реализации](symbols-0936.md#sym-935293)

<a id="sym-935363"></a>

## FAutomationControllerManager::GetReportOutputPath

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 404 · prototype

```
FString FAutomationControllerManager::GetReportOutputPath() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935261)

<a id="sym-935364"></a>

## FAutomationControllerManager::ResetAutomationTestTimeout

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 406 · prototype

```
void FAutomationControllerManager::ResetAutomationTestTimeout(const TCHAR * Reason)
```

[Разбор связанной реализации](symbols-0936.md#sym-935294)

<a id="sym-935365"></a>

## FAutomationControllerManager::AddPingResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 415 · prototype

```
void FAutomationControllerManager::AddPingResult(const FGuid & ResponderInstanceId)
```

[Разбор связанной реализации](symbols-0936.md#sym-935273)

Комментарий исходника

```
Adds a ping result from a running test.

@param ResponderInstanceId The worker instance identifier that responded to a ping.
```

<a id="sym-935366"></a>

## FAutomationControllerManager::ReportTestResults

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 420 · prototype

```
void FAutomationControllerManager::ReportTestResults()
```

[Разбор связанной реализации](symbols-0936.md#sym-935252)

Комментарий исходника

```
Spew all of our results of the test out to the log.
```

<a id="sym-935367"></a>

## FAutomationControllerManager::GenerateJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 425 · prototype

```
bool FAutomationControllerManager::GenerateJsonTestPassSummary(FAutomatedTestPassResults & SerializedPassResults,FString & OutTestReportJson)
```

[Разбор связанной реализации](symbols-0936.md#sym-935255)

Комментарий исходника

```
Generates a serialized json string that contains all of our test report data
```

<a id="sym-935368"></a>

## FAutomationControllerManager::SaveJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 430 · prototype

```
bool FAutomationControllerManager::SaveJsonTestPassSummary(const FString & TestReportJson)
```

[Разбор связанной реализации](symbols-0936.md#sym-935256)

Комментарий исходника

```
Create a json file that contains all of our test report data at /saved/automation/logs/AutomationReport-{CL}-{DateTime}.json
```

<a id="sym-935369"></a>

## FAutomationControllerManager::BroadcastJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 435 · prototype

```
void FAutomationControllerManager::BroadcastJsonTestPassSummary(const FString & TestReportJson)
```

[Разбор связанной реализации](symbols-0936.md#sym-935257)

Комментарий исходника

```
Braodcasts a serialized json string that contains all of our test report data
```

<a id="sym-935370"></a>

## FAutomationControllerManager::GenerateTestPassHtmlIndex

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 440 · prototype

```
bool FAutomationControllerManager::GenerateTestPassHtmlIndex()
```

[Разбор связанной реализации](symbols-0936.md#sym-935258)

Комментарий исходника

```
Generates a full html report of the testing, which may include links to images.  All of it will be bundled under a folder.
```

<a id="sym-935371"></a>

## FAutomationControllerManager::LoadJsonTestPassSummary

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 445 · prototype

```
bool FAutomationControllerManager::LoadJsonTestPassSummary(FString & ReportFilePath,TArray<IAutomationReportPtr> TestReports)
```

[Разбор связанной реализации](symbols-0936.md#sym-935259)

Комментарий исходника

```
Load test results from previous json test pass summary file and reflect results on reports
```

<a id="sym-935372"></a>

## FAutomationControllerManager::CollectTestResults

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 453 · prototype

```
void FAutomationControllerManager::CollectTestResults(TSharedPtr<IAutomationReport> Report,const FAutomationTestResults & Results)
```

[Разбор связанной реализации](symbols-0936.md#sym-935253)

Комментарий исходника

```
Gather all info, warning, and error lines generated over the course of a test.

@param TestName The test that was just run.
@param TestResult All of the messages of note generated during the test case.
```

<a id="sym-935373"></a>

## FAutomationControllerManager::CheckChildResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 460 · prototype

```
void FAutomationControllerManager::CheckChildResult(TSharedPtr<IAutomationReport> InReport)
```

[Разбор связанной реализации](symbols-0936.md#sym-935270)

Комментарий исходника

```
Checks the child result.

@param InReport The child result to check.
```

<a id="sym-935374"></a>

## FAutomationControllerManager::SlugString

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 462 · prototype

```
FString FAutomationControllerManager::SlugString(const FString & DisplayString) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935260)

<a id="sym-935375"></a>

## FAutomationControllerManager::CopyArtifact

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 464 · prototype

```
FString FAutomationControllerManager::CopyArtifact(const FString & DestFolder,const FString & SourceFile) const
```

Реализация для этой записи пока не установлена.

<a id="sym-935376"></a>

## FAutomationControllerManager::ExecuteNextTask

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 472 · prototype

```
void FAutomationControllerManager::ExecuteNextTask(int32 ClusterIndex,OUT bool & bAllTestsCompleted)
```

[Разбор связанной реализации](symbols-0936.md#sym-935262)

Комментарий исходника

```
Execute the next task thats available.

@param ClusterIndex The Cluster index of the device type we intend to use.
@param bAllTestsCompleted Whether all tests have been completed.
```

<a id="sym-935377"></a>

## FAutomationControllerManager::ReportImageComparisonResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 475 · prototype

```
void FAutomationControllerManager::ReportImageComparisonResult(const FAutomationWorkerImageComparisonResults & Result)
```

[Разбор связанной реализации](symbols-0936.md#sym-935249)

Комментарий исходника

```
Report an image comparison result
```

<a id="sym-935378"></a>

## FAutomationControllerManager::ProcessComparisonQueue

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 478 · prototype

```
void FAutomationControllerManager::ProcessComparisonQueue()
```

[Разбор связанной реализации](symbols-0936.md#sym-935250)

Комментарий исходника

```
Process the comparison queue to see if there are comparisons we need to respond to the test with.
```

<a id="sym-935379"></a>

## FAutomationControllerManager::ProcessAvailableTasks

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 481 · prototype

```
void FAutomationControllerManager::ProcessAvailableTasks()
```

[Разбор связанной реализации](symbols-0936.md#sym-935251)

Комментарий исходника

```
Distributes any tests that are pending and deal with tests finishing.
```

<a id="sym-935380"></a>

## FAutomationControllerManager::ProcessResults

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 484 · prototype

```
void FAutomationControllerManager::ProcessResults()
```

[Разбор связанной реализации](symbols-0936.md#sym-935268)

Комментарий исходника

```
Processes the results after tests are complete.
```

<a id="sym-935381"></a>

## FAutomationControllerManager::RemoveTestRunning

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 491 · prototype

```
void FAutomationControllerManager::RemoveTestRunning(const FGuid & OwnerInstanceId)
```

[Разбор связанной реализации](symbols-0936.md#sym-935272)

Комментарий исходника

```
Removes the test info.

@param OwnerInstanceId Instance identifier of the test to remove.
```

<a id="sym-935382"></a>

## FAutomationControllerManager::SetControllerStatus

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 494 · prototype

```
void FAutomationControllerManager::SetControllerStatus(EAutomationControllerModuleState::Type AutomationTestState)
```

[Разбор связанной реализации](symbols-0936.md#sym-935271)

Комментарий исходника

```
Changes the controller state.
```

<a id="sym-935383"></a>

## FAutomationControllerManager::SetTestNames

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 497 · prototype

```
void FAutomationControllerManager::SetTestNames(const FGuid & AutomationWorkerInstanceId,TArray<FAutomationTestInfo> & TestInfo)
```

[Разбор связанной реализации](symbols-0936.md#sym-935266)

Комментарий исходника

```
Stores the tests that are valid for a particular device classification.
```

<a id="sym-935384"></a>

## FAutomationControllerManager::UpdateTests

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 500 · prototype

```
void FAutomationControllerManager::UpdateTests()
```

[Разбор связанной реализации](symbols-0936.md#sym-935274)

Комментарий исходника

```
Updates the tests to ensure they are all still running.
```

<a id="sym-935385"></a>

## FAutomationControllerManager::StopStartedTestSessions

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 503 · prototype

```
void FAutomationControllerManager::StopStartedTestSessions()
```

[Разбор связанной реализации](symbols-0936.md#sym-935275)

Комментарий исходника

```
Sends stop session message to worker instances.
```

<a id="sym-935386"></a>

## FAutomationControllerManager::SendMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 512 · prototype

```
void FAutomationControllerManager::SendMessage(FAutomationWorkerMessageBase * Message,UScriptStruct * TypeInfo,const FMessageAddress & ControllerAddress)
```

[Разбор связанной реализации](symbols-0936.md#sym-935276)

Комментарий исходника

```
Send a message in an unified way with passing correct Instance Id into the message we are going to send.

@param Message The message to be sent.
@param TypeInfo The type information about the message to be sent.
@param ControllerAddress The message address of the receiver.
```

<a id="sym-935387"></a>

## FAutomationControllerManager::HandleFindWorkersResponseMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 517 · prototype

```
void FAutomationControllerManager::HandleFindWorkersResponseMessage(const FAutomationWorkerFindWorkersResponse & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935279)

Комментарий исходника

```
Handles FAutomationWorkerFindWorkersResponse messages.
```

<a id="sym-935388"></a>

## FAutomationControllerManager::HandlePongMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 520 · prototype

```
void FAutomationControllerManager::HandlePongMessage(const FAutomationWorkerPong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935280)

Комментарий исходника

```
Handles FAutomationWorkerPong messages.
```

<a id="sym-935389"></a>

## FAutomationControllerManager::HandleReceivedScreenShot

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 523 · prototype

```
void FAutomationControllerManager::HandleReceivedScreenShot(const FAutomationWorkerScreenImage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935281)

Комментарий исходника

```
Handles FAutomationWorkerScreenImage messages.
```

<a id="sym-935390"></a>

## FAutomationControllerManager::HandleReceivedComparisonResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 526 · prototype

```
void FAutomationControllerManager::HandleReceivedComparisonResult(const FAutomationWorkerImageComparisonResults & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935282)

Комментарий исходника

```
Handles FAutomationWorkerScreenshotComparisonResult messages.
```

<a id="sym-935391"></a>

## FAutomationControllerManager::HandleTestDataRequest

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 529 · prototype

```
void FAutomationControllerManager::HandleTestDataRequest(const FAutomationWorkerTestDataRequest & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935283)

Комментарий исходника

```
Handles FAutomationWorkerTestDataRequest messages.
```

<a id="sym-935392"></a>

## FAutomationControllerManager::HandlePerformanceDataRequest

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 532 · prototype

```
void FAutomationControllerManager::HandlePerformanceDataRequest(const FAutomationWorkerPerformanceDataRequest & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935284)

Комментарий исходника

```
Handles FAutomationWorkerPerformanceDataRequest messages.
```

<a id="sym-935393"></a>

## FAutomationControllerManager::HandleRequestNextNetworkCommandMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 535 · prototype

```
void FAutomationControllerManager::HandleRequestNextNetworkCommandMessage(const FAutomationWorkerRequestNextNetworkCommand & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935285)

Комментарий исходника

```
Handles FAutomationWorkerRequestNextNetworkCommand messages.
```

<a id="sym-935394"></a>

## FAutomationControllerManager::HandleRequestTestsReplyCompleteMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 538 · prototype

```
void FAutomationControllerManager::HandleRequestTestsReplyCompleteMessage(const FAutomationWorkerRequestTestsReplyComplete & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935286)

Комментарий исходника

```
Handles FAutomationWorkerRequestTestsReplyComplete messages.
```

<a id="sym-935395"></a>

## FAutomationControllerManager::HandleRunTestsReplyMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 541 · prototype

```
void FAutomationControllerManager::HandleRunTestsReplyMessage(const FAutomationWorkerRunTestsReply & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935289)

Комментарий исходника

```
Handles FAutomationWorkerRunTestsReply messages.
```

<a id="sym-935396"></a>

## FAutomationControllerManager::HandleWorkerOfflineMessage

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 544 · prototype

```
void FAutomationControllerManager::HandleWorkerOfflineMessage(const FAutomationWorkerWorkerOffline & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935290)

Комментарий исходника

```
Handles FAutomationWorkerWorkerOffline messages.
```

<a id="sym-935397"></a>

## FAutomationControllerManager::HandleReceivedTelemetryData

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 547 · prototype

```
void FAutomationControllerManager::HandleReceivedTelemetryData(const FAutomationWorkerTelemetryData & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0936.md#sym-935287)

Комментарий исходника

```
Handles FAutomationWorkerTelemetryData messages.
```

<a id="sym-935398"></a>

## FAutomationControllerManager::ReportAutomationResult

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 550 · prototype

```
void FAutomationControllerManager::ReportAutomationResult(const TSharedPtr<IAutomationReport> InReport,int32 ClusterIndex,int32 PassIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935288)

Комментарий исходника

```
Writes out this automation result to the log
```

<a id="sym-935399"></a>

## FAutomationControllerManager::FTestRunningInfo::FTestRunningInfo

Source/Developer/AutomationController/Private/AutomationControllerManager.h, строка 616 · function

```
FAutomationControllerManager::FTestRunningInfo::FTestRunningInfo(FMessageAddress InMessageAddress,FGuid InInstanceId)
```

AST · строки 616–621

```
616 Инициализирует — : OwnerMessageAddress( InMessageAddress), OwnerInstanceId( InInstanceId ), LastPingTime( 0.f )
620 Пустое тело функции.
```

<a id="sym-935400"></a>

## IMPLEMENT_MODULE

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FAutomationControllerModule,AutomationController)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935401"></a>

## FAutomationControllerModule::GetAutomationController

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 20 · function

```
IAutomationControllerManagerRef FAutomationControllerModule::GetAutomationController()
```

AST · строки 20–28

```
22 Если (!AutomationControllerSingleton.IsValid())
24   Записывает в AutomationControllerSingleton значение MakeShareable(new FAutomationControllerManager())
27 Возвращает AutomationControllerSingleton.ToSharedRef()
```

<a id="sym-935402"></a>

## FAutomationControllerModule::Init

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 30 · function

```
void FAutomationControllerModule::Init()
```

AST · строки 30–33

```
32 Вызывает GetAutomationController()->Init()
```

<a id="sym-935403"></a>

## FAutomationControllerModule::Tick

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 35 · function

```
void FAutomationControllerModule::Tick()
```

AST · строки 35–38

```
37 Вызывает GetAutomationController()->Tick()
```

<a id="sym-935404"></a>

## FAutomationControllerModule::ShutdownModule

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 40 · function

```
void FAutomationControllerModule::ShutdownModule()
```

AST · строки 40–52

```
42 Вызывает GetAutomationController()->Shutdown()
43 Вызывает AutomationControllerSingleton.Reset()
45 Ветка препроцессора — #if WITH_EDITOR
46   Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
48     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
49     Вызывает MessageLogModule.UnregisterLogListing("AutomationTestingLog")
```

<a id="sym-935405"></a>

## FAutomationControllerModule::StartupModule

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 54 · function

```
void FAutomationControllerModule::StartupModule()
```

AST · строки 54–66

```
56 Вызывает GetAutomationController()->Startup()
58 Ветка препроцессора — #if WITH_EDITOR
59   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
60   Объявляет — FMessageLogInitializationOptions InitOptions;
61   Записывает в InitOptions.bShowFilters значение true
62   Записывает в InitOptions.bShowPages значение true
63   Записывает в InitOptions.bScrollToBottom значение true
64   Вызывает MessageLogModule.RegisterLogListing("AutomationTestingLog", LOCTEXT("AutomationTesting", "Automation Testing Log"), InitOptions)
```

<a id="sym-935406"></a>

## FAutomationControllerModule::SupportsDynamicReloading

Source/Developer/AutomationController/Private/AutomationControllerModule.cpp, строка 68 · function

```
bool FAutomationControllerModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-935407"></a>

## FAutomationControllerModule::GetAutomationController

Source/Developer/AutomationController/Private/AutomationControllerModule.h, строка 18 · prototype

```
IAutomationControllerManagerRef FAutomationControllerModule::GetAutomationController()
```

[Разбор связанной реализации](symbols-0936.md#sym-935401)

<a id="sym-935408"></a>

## FAutomationControllerModule::Init

Source/Developer/AutomationController/Private/AutomationControllerModule.h, строка 19 · prototype

```
void FAutomationControllerModule::Init()
```

[Разбор связанной реализации](symbols-0936.md#sym-935402)

<a id="sym-935409"></a>

## FAutomationControllerModule::Tick

Source/Developer/AutomationController/Private/AutomationControllerModule.h, строка 20 · prototype

```
void FAutomationControllerModule::Tick()
```

[Разбор связанной реализации](symbols-0936.md#sym-935403)

<a id="sym-935410"></a>

## FAutomationControllerModule::StartupModule

Source/Developer/AutomationController/Private/AutomationControllerModule.h, строка 26 · prototype

```
void FAutomationControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0936.md#sym-935405)

<a id="sym-935411"></a>

## FAutomationControllerModule::ShutdownModule

Source/Developer/AutomationController/Private/AutomationControllerModule.h, строка 27 · prototype

```
void FAutomationControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0936.md#sym-935404)

<a id="sym-935412"></a>

## FAutomationControllerModule::SupportsDynamicReloading

Source/Developer/AutomationController/Private/AutomationControllerModule.h, строка 28 · prototype

```
bool FAutomationControllerModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-0936.md#sym-935406)

<a id="sym-935413"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AutomationController/Private/AutomationControllerSettings.cpp, строка 8 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationControllerSettings,Log,All)
```

Границы Ctags · строки 8–23

```
22 Пустое тело функции.
```

<a id="sym-935414"></a>

## UAutomationControllerSettings::PostInitProperties

Source/Developer/AutomationController/Private/AutomationControllerSettings.cpp, строка 25 · function

```
void UAutomationControllerSettings::PostInitProperties()
```

AST · строки 25–34

```
27 Вызывает Super::PostInitProperties()
29 Если (!bTreatLogWarningsAsTestErrors)
31   Вызывает UE_LOGF(LogAutomationControllerSettings, Warning, "UAutomationControllerSettings::bTreatLogWarningsAsTestErrors is deprecated. Use bElevateLogWarningsToErrors instead.")
32   Записывает в bElevateLogWarningsToErrors значение false
```

<a id="sym-935415"></a>

## FAutomationDeviceClusterManager::Reset

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 8 · function

```
void FAutomationDeviceClusterManager::Reset()
```

Передаёт управление Clusters.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Clusters.Empty()
```

<a id="sym-935416"></a>

## FAutomationDeviceClusterManager::AddDeviceFromMessage

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 13 · function

```
void FAutomationDeviceClusterManager::AddDeviceFromMessage(const FMessageAddress & MessageAddress,const FAutomationWorkerFindWorkersResponse & Message,const uint32 GroupFlags)
```

AST · строки 13–49

```
15 Вызывает check(Message.InstanceId.IsValid())
17 Объявляет — int32 TestClusterIndex = INDEX_NONE;
18 Объявляет — int32 TestDeviceIndex = INDEX_NONE;
20 Если (!FindDevice(Message.InstanceId, TestClusterIndex, TestDeviceIndex))
22   Объявляет — FDeviceState NewDevice(MessageAddress, Message);
23   Объявляет — FString GroupName = GetGroupNameForDevice(NewDevice, GroupFlags);
25   Объявляет — int32 ClusterIndex = 0;
26   Цикл — for (; ClusterIndex < Clusters.Num(); ++ClusterIndex)
28     Если (Clusters[ClusterIndex].ClusterName == GroupName)
31       Вызывает Clusters[ClusterIndex].Devices.Add(NewDevice)
32       Выходит из ближайшего цикла или switch — break;
36   Если (ClusterIndex == Clusters.Num())
38     Объявляет — FDeviceCluster NewCluster;
39     Записывает в NewCluster.ClusterName значение GroupName
40     Записывает в NewCluster.DeviceTypeName значение Message.Platform
41     Вызывает NewCluster.Devices.Add(NewDevice)
42     Вызывает Clusters.Add(NewCluster)
45 Иначе
47   Вызывает UpdateDeviceFromMessage(MessageAddress, Message)
```

<a id="sym-935417"></a>

## FAutomationDeviceClusterManager::UpdateDeviceFromMessage

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 51 · function

```
void FAutomationDeviceClusterManager::UpdateDeviceFromMessage(const FMessageAddress & MessageAddress,const FAutomationWorkerMessageBase & Message)
```

AST · строки 51–63

```
53 Вызывает check(Message.InstanceId.IsValid())
55 Объявляет — int32 TestClusterIndex = INDEX_NONE;
56 Объявляет — int32 TestDeviceIndex = INDEX_NONE;
58 Если (FindDevice(Message.InstanceId, TestClusterIndex, TestDeviceIndex))
61   Записывает в Clusters[TestClusterIndex].Devices[TestDeviceIndex].DeviceMessageAddress значение MessageAddress
```

<a id="sym-935418"></a>

## FAutomationDeviceClusterManager::Remove

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 65 · function

```
void FAutomationDeviceClusterManager::Remove(const FGuid & DeviceInstanceId)
```

AST · строки 65–77

```
67 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < Clusters.Num(); ++ClusterIndex)
69   Цикл — for (int32 DeviceIndex = Clusters[ClusterIndex].Devices.Num()-1; DeviceIndex >= 0; --DeviceIndex)
71     Если (DeviceInstanceId == Clusters[ClusterIndex].Devices[DeviceIndex].Info.Instance)
73       Вызывает Clusters[ClusterIndex].Devices.RemoveAt(DeviceIndex)
```

<a id="sym-935419"></a>

## FAutomationDeviceClusterManager::GetGroupNameForDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 80 · function

```
FString FAutomationDeviceClusterManager::GetGroupNameForDevice(const FDeviceState & DeviceState,const uint32 DeviceGroupFlags)
```

AST · строки 80–131

```
82 Объявляет — FString OutGroupName;
84 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::MachineName)) > 0 )
86   Обновляет OutGroupName операцией += с DeviceState.Info.DeviceName + TEXT("-")
89 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::Platform)) > 0 )
91   Обновляет OutGroupName операцией += с DeviceState.Info.Platform + TEXT("-")
94 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::OSVersion)) > 0 )
96   Обновляет OutGroupName операцией += с DeviceState.Info.OSVersion + TEXT("-")
99 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::Model)) > 0 )
101   Обновляет OutGroupName операцией += с DeviceState.Info.Model + TEXT("-")
104 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::GPU)) > 0 )
106   Обновляет OutGroupName операцией += с DeviceState.Info.GPU + TEXT("-")
109 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::CPUModel)) > 0 )
111   Обновляет OutGroupName операцией += с DeviceState.Info.CPUModel + TEXT("-")
114 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::RamInGB)) > 0 )
116   Обновляет OutGroupName операцией += с FString::Printf(TEXT("%uGB Ram-"),DeviceState.Info.RAMInGB)
119 Если ( (DeviceGroupFlags & (1 << EAutomationDeviceGroupTypes::RenderMode)) > 0 )
121   Обновляет OutGroupName операцией += с DeviceState.Info.RenderMode + TEXT("-")
124 Если ( OutGroupName.Len() > 0 )
127   Вызывает OutGroupName.LeftChopInline(1, EAllowShrinking::No)
130 Возвращает OutGroupName
```

<a id="sym-935420"></a>

## FAutomationDeviceClusterManager::ReGroupDevices

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 134 · function

```
void FAutomationDeviceClusterManager::ReGroupDevices(const uint32 GroupFlags)
```

AST · строки 134–172

```
137 Объявляет — TArray< FDeviceState > AllDevices;
138 Цикл — for(int32 i=0; i<GetNumClusters(); ++i)
140   Обновляет AllDevices операцией += с Clusters[i].Devices
144 Вызывает Reset()
147 Цикл — for(int32 i=0; i<AllDevices.Num(); ++i)
149   Объявляет — const FDeviceState* DeviceIt = &AllDevices[i];
150   Объявляет — FString GroupName = GetGroupNameForDevice(*DeviceIt, GroupFlags);
152   Объявляет — int32 ClusterIndex = 0;
153   Цикл — for (; ClusterIndex < Clusters.Num(); ++ClusterIndex)
155     Если (Clusters[ClusterIndex].ClusterName == GroupName)
158       Вызывает Clusters[ClusterIndex].Devices.Add(*DeviceIt)
159       Выходит из ближайшего цикла или switch — break;
163   Если (ClusterIndex == Clusters.Num())
165     Объявляет — FDeviceCluster NewCluster;
166     Записывает в NewCluster.ClusterName значение GroupName
167     Записывает в NewCluster.DeviceTypeName значение DeviceIt->Info.Platform
168     Вызывает NewCluster.Devices.Add(*DeviceIt)
169     Вызывает Clusters.Add(NewCluster)
```

<a id="sym-935421"></a>

## FAutomationDeviceClusterManager::GetNumClusters

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 175 · function

```
int32 FAutomationDeviceClusterManager::GetNumClusters() const
```

Возвращает результат Clusters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Clusters.Num()
```

<a id="sym-935422"></a>

## FAutomationDeviceClusterManager::GetTotalNumDevices

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 181 · function

```
int32 FAutomationDeviceClusterManager::GetTotalNumDevices() const
```

AST · строки 181–189

```
183 Объявляет — int Total = 0;
184 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < Clusters.Num(); ++ClusterIndex)
186   Обновляет Total операцией += с Clusters[ClusterIndex].Devices.Num()
188 Возвращает Total
```

<a id="sym-935423"></a>

## FAutomationDeviceClusterManager::GetNumDevicesInCluster

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 192 · function

```
int32 FAutomationDeviceClusterManager::GetNumDevicesInCluster(const int32 ClusterIndex) const
```

AST · строки 192–196

```
194 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
195 Возвращает Clusters[ClusterIndex].Devices.Num()
```

<a id="sym-935424"></a>

## FAutomationDeviceClusterManager::GetNumActiveDevicesInCluster

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 199 · function

```
int32 FAutomationDeviceClusterManager::GetNumActiveDevicesInCluster(const int32 ClusterIndex) const
```

AST · строки 199–211

```
201 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
202 Объявляет — int32 ActiveDevices = 0;
203 Цикл — for ( int32 Index = 0; Index < Clusters[ ClusterIndex ].Devices.Num(); Index++ )
205   Если ( Clusters[ ClusterIndex ].Devices[ Index ].IsDeviceAvailable )
207     Операция — ActiveDevices++
210 Возвращает ActiveDevices
```

<a id="sym-935425"></a>

## FAutomationDeviceClusterManager::GetClusterGroupName

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 214 · function

```
FString FAutomationDeviceClusterManager::GetClusterGroupName(const int32 ClusterIndex) const
```

AST · строки 214–218

```
216 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
217 Возвращает Clusters[ClusterIndex].ClusterName
```

<a id="sym-935426"></a>

## FAutomationDeviceClusterManager::GetClusterDeviceType

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 221 · function

```
FString FAutomationDeviceClusterManager::GetClusterDeviceType(const int32 ClusterIndex) const
```

AST · строки 221–225

```
223 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
224 Возвращает Clusters[ClusterIndex].DeviceTypeName
```

<a id="sym-935427"></a>

## FAutomationDeviceClusterManager::GetClusterDeviceName

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 227 · function

```
FString FAutomationDeviceClusterManager::GetClusterDeviceName(const int32 ClusterIndex,const int32 DeviceIndex) const
```

AST · строки 227–230

```
229 Возвращает GetDeviceInfo(ClusterIndex, DeviceIndex).DeviceName
```

<a id="sym-935428"></a>

## FAutomationDeviceClusterManager::GetClusterGameInstance

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 232 · function

```
FString FAutomationDeviceClusterManager::GetClusterGameInstance(const int32 ClusterIndex,const int32 DeviceIndex) const
```

AST · строки 232–235

```
234 Возвращает GetDeviceInfo(ClusterIndex, DeviceIndex).InstanceName
```

<a id="sym-935429"></a>

## FAutomationDeviceClusterManager::GetClusterGameInstanceId

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 237 · function

```
FGuid FAutomationDeviceClusterManager::GetClusterGameInstanceId(const int32 ClusterIndex,const int32 DeviceIndex) const
```

AST · строки 237–240

```
239 Возвращает GetDeviceInfo(ClusterIndex, DeviceIndex).Instance
```

<a id="sym-935430"></a>

## FAutomationDeviceClusterManager::GetDeviceInfo

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 243 · function

```
const FAutomationDeviceInfo & FAutomationDeviceClusterManager::GetDeviceInfo(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Границы Ctags · строки 243–248

```
245 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
246 Вызывает check((DeviceIndex >= 0) && (DeviceIndex < Clusters[ClusterIndex].Devices.Num()))
247 Возвращает Clusters[ClusterIndex].Devices[DeviceIndex].Info
```

<a id="sym-935431"></a>

## FAutomationDeviceClusterManager::FindDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 250 · function

```
bool FAutomationDeviceClusterManager::FindDevice(const FGuid & InstanceId,int32 & OutClusterIndex,int32 & OutDeviceIndex)
```

AST · строки 250–268

```
252 Записывает в OutClusterIndex значение INDEX_NONE
253 Записывает в OutDeviceIndex значение INDEX_NONE
254 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < Clusters.Num(); ++ClusterIndex)
256   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Clusters[ClusterIndex].Devices.Num(); ++DeviceIndex)
259     Если (InstanceId == Clusters[ClusterIndex].Devices[DeviceIndex].Info.Instance)
261       Записывает в OutClusterIndex значение ClusterIndex
262       Записывает в OutDeviceIndex значение DeviceIndex
263       Возвращает true
267 Возвращает false
```

<a id="sym-935432"></a>

## FAutomationDeviceClusterManager::GetDeviceMessageAddress

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 270 · function

```
FMessageAddress FAutomationDeviceClusterManager::GetDeviceMessageAddress(const int32 ClusterIndex,const int32 DeviceIndex) const
```

AST · строки 270–276

```
273 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
274 Вызывает check((DeviceIndex >= 0) && (DeviceIndex < Clusters[ClusterIndex].Devices.Num()))
275 Возвращает Clusters[ClusterIndex].Devices[DeviceIndex].DeviceMessageAddress
```

<a id="sym-935433"></a>

## FAutomationDeviceClusterManager::GetDevicesReservedForTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 279 · function

```
TArray<FMessageAddress> FAutomationDeviceClusterManager::GetDevicesReservedForTest(const int32 ClusterIndex,TSharedPtr<IAutomationReport> Report)
```

AST · строки 279–292

```
281 Объявляет — TArray<FMessageAddress> DeviceAddresses;
283 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
284 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Clusters[ClusterIndex].Devices.Num(); ++DeviceIndex)
286   Если (Clusters[ClusterIndex].Devices[DeviceIndex].Report == Report)
288     Вызывает DeviceAddresses.Add(Clusters[ClusterIndex].Devices[DeviceIndex].DeviceMessageAddress)
291 Возвращает DeviceAddresses
```

<a id="sym-935434"></a>

## FAutomationDeviceClusterManager::GetTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 295 · function

```
TSharedPtr<IAutomationReport> FAutomationDeviceClusterManager::GetTest(const int32 ClusterIndex,const int32 DeviceIndex) const
```

AST · строки 295–301

```
298 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
299 Вызывает check((DeviceIndex >= 0) && (DeviceIndex < Clusters[ClusterIndex].Devices.Num()))
300 Возвращает Clusters[ClusterIndex].Devices[DeviceIndex].Report
```

<a id="sym-935435"></a>

## FAutomationDeviceClusterManager::SetTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 304 · function

```
void FAutomationDeviceClusterManager::SetTest(const int32 ClusterIndex,const int32 DeviceIndex,TSharedPtr<IAutomationReport> NewReport)
```

AST · строки 304–310

```
307 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
308 Вызывает check((DeviceIndex >= 0) && (DeviceIndex < Clusters[ClusterIndex].Devices.Num()))
309 Записывает в Clusters[ClusterIndex].Devices[DeviceIndex].Report значение NewReport
```

<a id="sym-935436"></a>

## FAutomationDeviceClusterManager::ResetAllDevicesRunningTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 313 · function

```
void FAutomationDeviceClusterManager::ResetAllDevicesRunningTest(const int32 ClusterIndex,IAutomationReportPtr InTest)
```

AST · строки 313–325

```
315 Объявляет — TArray<FMessageAddress> DeviceAddresses;
317 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
318 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Clusters[ClusterIndex].Devices.Num(); ++DeviceIndex)
320   Если ( Clusters[ClusterIndex].Devices[DeviceIndex].Report == InTest )
322     Записывает в Clusters[ClusterIndex].Devices[DeviceIndex].Report значение NULL
```

<a id="sym-935437"></a>

## FAutomationDeviceClusterManager::DisableDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 328 · function

```
void FAutomationDeviceClusterManager::DisableDevice(const int32 ClusterIndex,const int32 DeviceIndex)
```

AST · строки 328–334

```
331 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
332 Вызывает check((DeviceIndex >= 0) && (DeviceIndex < Clusters[ClusterIndex].Devices.Num()))
333 Записывает в Clusters[ClusterIndex].Devices[DeviceIndex].IsDeviceAvailable значение false
```

<a id="sym-935438"></a>

## FAutomationDeviceClusterManager::DeviceEnabled

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 337 · function

```
bool FAutomationDeviceClusterManager::DeviceEnabled(const int32 ClusterIndex,const int32 DeviceIndex)
```

AST · строки 337–343

```
340 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Clusters.Num()))
341 Вызывает check((DeviceIndex >= 0) && (DeviceIndex < Clusters[ClusterIndex].Devices.Num()))
342 Возвращает Clusters[ClusterIndex].Devices[DeviceIndex].IsDeviceAvailable
```

<a id="sym-935439"></a>

## FAutomationDeviceClusterManager::HasActiveDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.cpp, строка 346 · function

```
bool FAutomationDeviceClusterManager::HasActiveDevice()
```

AST · строки 346–362

```
348 Объявляет — bool IsDeviceAvailable = false;
349 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < Clusters.Num(); ++ClusterIndex)
351   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Clusters[ClusterIndex].Devices.Num(); ++DeviceIndex)
354     Если ( Clusters[ClusterIndex].Devices[DeviceIndex].IsDeviceAvailable )
356       Записывает в IsDeviceAvailable значение true
357       Выходит из ближайшего цикла или switch — break;
361 Возвращает IsDeviceAvailable
```

<a id="sym-935440"></a>

## FAutomationDeviceClusterManager::Reset

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 76 · prototype

```
void FAutomationDeviceClusterManager::Reset()
```

[Разбор связанной реализации](symbols-0936.md#sym-935415)

Комментарий исходника

```
Clear out all clusters for a new session
```

<a id="sym-935441"></a>

## FAutomationDeviceClusterManager::AddDeviceFromMessage

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 85 · prototype

```
void FAutomationDeviceClusterManager::AddDeviceFromMessage(const FMessageAddress & MessageAddress,const FAutomationWorkerFindWorkersResponse & Message,const uint32 GroupFlags)
```

[Разбор связанной реализации](symbols-0936.md#sym-935416)

Комментарий исходника

```
Add a new device from an AutomationWorkerFindWorkersResponse message, creating new clusters as needed.

@param MessageAddress The network address of an available worker.
@param Message The message that contains the device info.
@param GroupFlags Used find out which group to put the new device into.
```

<a id="sym-935442"></a>

## FAutomationDeviceClusterManager::UpdateDeviceFromMessage

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 93 · prototype

```
void FAutomationDeviceClusterManager::UpdateDeviceFromMessage(const FMessageAddress & MessageAddress,const FAutomationWorkerMessageBase & Message)
```

[Разбор связанной реализации](symbols-0936.md#sym-935417)

Комментарий исходника

```
Update existing device's network address.

@param MessageAddress The network address of an available worker.
@param Message The message that contains the device info.
```

<a id="sym-935443"></a>

## FAutomationDeviceClusterManager::Remove

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 96 · prototype

```
void FAutomationDeviceClusterManager::Remove(const FGuid & DeviceInstanceId)
```

[Разбор связанной реализации](symbols-0936.md#sym-935418)

Комментарий исходника

```
Remove a device (went offline, etc).
```

<a id="sym-935444"></a>

## FAutomationDeviceClusterManager::GetNumClusters

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 99 · prototype

```
int32 FAutomationDeviceClusterManager::GetNumClusters() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935421)

Комментарий исходника

```
Returns number of unique device types.
```

<a id="sym-935445"></a>

## FAutomationDeviceClusterManager::GetTotalNumDevices

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 102 · prototype

```
int32 FAutomationDeviceClusterManager::GetTotalNumDevices() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935422)

Комментарий исходника

```
Returns the sum of the device counts per cluster.
```

<a id="sym-935446"></a>

## FAutomationDeviceClusterManager::GetNumDevicesInCluster

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 105 · prototype

```
int32 FAutomationDeviceClusterManager::GetNumDevicesInCluster(const int32 ClusterIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935423)

Комментарий исходника

```
Returns the number of devices in of a particular device type.
```

<a id="sym-935447"></a>

## FAutomationDeviceClusterManager::GetNumActiveDevicesInCluster

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 108 · prototype

```
int32 FAutomationDeviceClusterManager::GetNumActiveDevicesInCluster(const int32 ClusterIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935424)

Комментарий исходника

```
Returns the number of active devices in of a particular device type.
```

<a id="sym-935448"></a>

## FAutomationDeviceClusterManager::GetClusterGroupName

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 111 · prototype

```
FString FAutomationDeviceClusterManager::GetClusterGroupName(const int32 ClusterIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935425)

Комментарий исходника

```
Returns the name of the cluster group.
```

<a id="sym-935449"></a>

## FAutomationDeviceClusterManager::GetClusterDeviceType

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 114 · prototype

```
FString FAutomationDeviceClusterManager::GetClusterDeviceType(const int32 ClusterIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935426)

Комментарий исходника

```
Returns the name of the devices within this cluster.
```

<a id="sym-935450"></a>

## FAutomationDeviceClusterManager::GetClusterDeviceName

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 117 · prototype

```
FString FAutomationDeviceClusterManager::GetClusterDeviceName(const int32 ClusterIndex,const int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935427)

Комментарий исходника

```
Returns the name of a device within a cluster.
```

<a id="sym-935451"></a>

## FAutomationDeviceClusterManager::GetClusterGameInstance

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 120 · prototype

```
FString FAutomationDeviceClusterManager::GetClusterGameInstance(const int32 ClusterIndex,const int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935428)

Комментарий исходника

```
Returns the instance of the game within a cluster.
```

<a id="sym-935452"></a>

## FAutomationDeviceClusterManager::GetClusterGameInstanceId

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 123 · prototype

```
FGuid FAutomationDeviceClusterManager::GetClusterGameInstanceId(const int32 ClusterIndex,const int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935429)

Комментарий исходника

```
Returns the instance identifier of the game within a cluster.
```

<a id="sym-935453"></a>

## FAutomationDeviceClusterManager::GetDeviceInfo

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 126 · prototype

```
const FAutomationDeviceInfo & FAutomationDeviceClusterManager::GetDeviceInfo(const int32 ClusterIndex,const int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935430)

Комментарий исходника

```
Returns the name of a device within a cluster.
```

<a id="sym-935454"></a>

## FAutomationDeviceClusterManager::FindDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 136 · prototype

```
bool FAutomationDeviceClusterManager::FindDevice(const FGuid & InstanceId,int32 & OutClusterIndex,int32 & OutDeviceIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935431)

Комментарий исходника

```
Finds the cluster/device index for a particular GUID.

@param InstanceId The device instance identifier.
@param OutClusterIndex The index of the platform this device was in.
@param OutDeviceIndex The index of the device within OutClusterIndex.
@return true if the device was found within a cluster.
```

<a id="sym-935455"></a>

## FAutomationDeviceClusterManager::GetDeviceMessageAddress

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 146 · prototype

```
FMessageAddress FAutomationDeviceClusterManager::GetDeviceMessageAddress(const int32 ClusterIndex,const int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935432)

Комментарий исходника

```
Returns the message address of the device specified.

@param ClusterIndex Index of the device cluster.
@param DeviceIndex Index of the device within the cluster.

@return The message address of this device
```

<a id="sym-935456"></a>

## FAutomationDeviceClusterManager::GetDevicesReservedForTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 155 · prototype

```
TArray<FMessageAddress> FAutomationDeviceClusterManager::GetDevicesReservedForTest(const int32 ClusterIndex,TSharedPtr<IAutomationReport> Report)
```

[Разбор связанной реализации](symbols-0936.md#sym-935433)

Комментарий исходника

```
Returns the devices that have been reserved for a particular test.

@param ClusterIndex The device type we are testing.
@param Report The automation test that we are trying to run (when we have enough participants).
@return The array of devices that are currently signed up for running this test.
```

<a id="sym-935457"></a>

## FAutomationDeviceClusterManager::GetTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 164 · prototype

```
TSharedPtr<IAutomationReport> FAutomationDeviceClusterManager::GetTest(const int32 ClusterIndex,const int32 DeviceIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935434)

Комментарий исходника

```
Returns the current test this device should be running.

@param ClusterIndex Index of the device cluster.
@param DeviceIndex Index of the device within the cluster.
@return nullptr if this device is available or the test structure if it is in-process.
```

<a id="sym-935458"></a>

## FAutomationDeviceClusterManager::SetTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 173 · prototype

```
void FAutomationDeviceClusterManager::SetTest(const int32 ClusterIndex,const int32 DeviceIndex,TSharedPtr<IAutomationReport> NewReport)
```

[Разбор связанной реализации](symbols-0936.md#sym-935435)

Комментарий исходника

```
Sets the current test being run by the particular device.

@param ClusterIndex The Cluster which holds the device we intend to run the test on.
@param DeviceIndex The devices index in the cluster where we intend to run the test on.
@param NewReport The test we are going to run.
```

<a id="sym-935459"></a>

## FAutomationDeviceClusterManager::ResetAllDevicesRunningTest

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 181 · prototype

```
void FAutomationDeviceClusterManager::ResetAllDevicesRunningTest(const int32 ClusterIndex,IAutomationReportPtr InTest)
```

[Разбор связанной реализации](symbols-0936.md#sym-935436)

Комментарий исходника

```
Resets all cases on devices which are running the specified test to NULL.

@param ClusterIndex The Cluster where we want all devices running the test to cease.
@param InTest The test we are stopping.
```

<a id="sym-935460"></a>

## FAutomationDeviceClusterManager::DisableDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 189 · prototype

```
void FAutomationDeviceClusterManager::DisableDevice(const int32 ClusterIndex,const int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935437)

Комментарий исходника

```
Disable a device as it is no longer available - keep around to get the results.

@param ClusterIndex The index of the platform this device was in.
@param DeviceIndex The index of the device within OutClusterIndex.
```

<a id="sym-935461"></a>

## FAutomationDeviceClusterManager::DeviceEnabled

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 197 · prototype

```
bool FAutomationDeviceClusterManager::DeviceEnabled(const int32 ClusterIndex,const int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935438)

Комментарий исходника

```
Check if a device is enabled.

@param ClusterIndex The index of the platform this device was in.
@param DeviceIndex The index of the device within OutClusterIndex.
```

<a id="sym-935462"></a>

## FAutomationDeviceClusterManager::HasActiveDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 204 · prototype

```
bool FAutomationDeviceClusterManager::HasActiveDevice()
```

[Разбор связанной реализации](symbols-0936.md#sym-935439)

Комментарий исходника

```
Check if there are any active game instances left.

@return True if there are some game instances.
```

<a id="sym-935463"></a>

## FAutomationDeviceClusterManager::ReGroupDevices

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 207 · prototype

```
void FAutomationDeviceClusterManager::ReGroupDevices(const uint32 GroupFlags)
```

[Разбор связанной реализации](symbols-0936.md#sym-935420)

Комментарий исходника

```
Regroups the device clusters based off the current group flags.
```

<a id="sym-935464"></a>

## FAutomationDeviceClusterManager::FDeviceState::FDeviceState

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 215 · function

```
FAutomationDeviceClusterManager::FDeviceState::FDeviceState(FMessageAddress NewMessageAddress,const FAutomationWorkerFindWorkersResponse & Message)
```

AST · строки 215–231

```
217 Записывает в DeviceMessageAddress значение NewMessageAddress
218 Записывает в Info.DeviceName значение Message.DeviceName
219 Записывает в Info.Platform значение Message.Platform
220 Записывает в Info.OSVersion значение Message.OSVersionName
221 Записывает в Info.Model значение Message.ModelName
222 Записывает в Info.GPU значение Message.GPUName
223 Записывает в Info.CPUModel значение Message.CPUModelName
224 Записывает в Info.RAMInGB значение Message.RAMInGB
225 Записывает в Info.RenderMode значение Message.RenderModeName
226 Записывает в Info.RHI значение Message.RHIName
227 Записывает в Info.Instance значение Message.InstanceId
228 Записывает в Info.InstanceName значение Message.InstanceName
229 Вызывает Report.Reset()
230 Записывает в IsDeviceAvailable значение true
```

<a id="sym-935465"></a>

## FAutomationDeviceClusterManager::GetGroupNameForDevice

Source/Developer/AutomationController/Private/AutomationDeviceClusterManager.h, строка 263 · prototype

```
FString FAutomationDeviceClusterManager::GetGroupNameForDevice(const FDeviceState & DeviceState,const uint32 DeviceGroupFlags)
```

[Разбор связанной реализации](symbols-0936.md#sym-935419)

Комментарий исходника

```
Generates a group name based off the device info and current group flags
```

<a id="sym-935466"></a>

## FAutomationReport::FAutomationReport

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 7 · function

```
FAutomationReport::FAutomationReport(FAutomationTestInfo & InTestInfo,bool InIsParent)
```

AST · строки 7–34

```
8 Инициализирует — : bEnabled( false ) , bIsParent(InIsParent) , bNodeExpandInUI(false) , bSelfPassesFilter(false) , SupportFlags(0) , TestInfo( InTestInfo )
16 Если ( TestInfo.GetTestFlags() == EAutomationTestFlags::SmokeFilter )
18   Записывает в bEnabled значение true
24 Объявляет — const FString& TestPath = TestInfo.GetFullTestPath();
25 Если (!TestPath.IsEmpty())
27   Если (auto Entry = UAutomationTestExcludelist::Get()->GetExcludeTestEntry(TestPath))
29     Записывает в ExcludeTestInfo значение *Entry
30     Вызывает ExcludeTestInfo.SetPropagation(TestPath)
31     Записывает в bNeedToSkip значение true
```

<a id="sym-935467"></a>

## FAutomationReport::Empty

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 36 · function

```
void FAutomationReport::Empty()
```

AST · строки 36–42

```
39 Вызывает ChildReports.Empty()
40 Вызывает ChildReportNameHashes.Empty()
41 Вызывает FilteredChildReports.Empty()
```

<a id="sym-935468"></a>

## FAutomationReport::GetTestParameter

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 44 · function

```
FString FAutomationReport::GetTestParameter() const
```

Возвращает результат TestInfo.GetTestParameter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает TestInfo.GetTestParameter()
```

<a id="sym-935469"></a>

## FAutomationReport::GetTags

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 49 · function

```
FString FAutomationReport::GetTags() const
```

AST · строки 49–52

```
51 Возвращает FAutomationTestFramework::Get().GetTagsForAutomationTest(this->GetFullTestPath())
```

<a id="sym-935470"></a>

## FAutomationReport::GetTagsArray

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 54 · function

```
TArray<FString> FAutomationReport::GetTagsArray() const
```

AST · строки 54–57

```
56 Возвращает FAutomationTestFramework::Get().GetTagsForAutomationTestAsArray(this->GetFullTestPath())
```

<a id="sym-935471"></a>

## FAutomationReport::GetAssetPath

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 59 · function

```
FString FAutomationReport::GetAssetPath() const
```

Возвращает результат TestInfo.GetAssetPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TestInfo.GetAssetPath()
```

<a id="sym-935472"></a>

## FAutomationReport::GetOpenCommand

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 64 · function

```
FString FAutomationReport::GetOpenCommand() const
```

Возвращает результат TestInfo.GetOpenCommand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TestInfo.GetOpenCommand()
```

<a id="sym-935473"></a>

## FAutomationReport::GetCommand

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 69 · function

```
FString FAutomationReport::GetCommand() const
```

Возвращает результат TestInfo.GetTestName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TestInfo.GetTestName()
```

<a id="sym-935474"></a>

## FAutomationReport::GetDisplayName

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 74 · function

```
const FString & FAutomationReport::GetDisplayName() const
```

Возвращает результат TestInfo.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–77

```
76 Возвращает TestInfo.GetDisplayName()
```

<a id="sym-935475"></a>

## FAutomationReport::GetFullTestPath

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 79 · function

```
const FString & FAutomationReport::GetFullTestPath() const
```

Возвращает результат TestInfo.GetFullTestPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–82

```
81 Возвращает TestInfo.GetFullTestPath()
```

<a id="sym-935476"></a>

## FAutomationReport::GetDisplayNameWithDecoration

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 84 · function

```
FString FAutomationReport::GetDisplayNameWithDecoration() const
```

AST · строки 84–95

```
86 Объявляет — FString FinalDisplayName = TestInfo.GetDisplayName();
88 Если (FilteredChildReports.Num())
90   Объявляет — int32 NumChildren = GetTotalNumFilteredChildren();
92   Возвращает TestInfo.GetDisplayName() + FString::Printf(TEXT(" (%d)"), NumChildren)
94 Возвращает FinalDisplayName
```

<a id="sym-935477"></a>

## FAutomationReport::GetTotalNumChildren

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 97 · function

```
int32 FAutomationReport::GetTotalNumChildren() const
```

AST · строки 97–111

```
99 Объявляет — int32 Total = 0;
100 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
102   Объявляет — int ChildCount = ChildReports[ChildIndex]->GetTotalNumChildren();
104   Если (ChildCount == 0)
106     Операция — Total ++
108   Обновляет Total операцией += с ChildCount
110 Возвращает Total
```

<a id="sym-935478"></a>

## FAutomationReport::GetTotalNumFilteredChildren

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 113 · function

```
int32 FAutomationReport::GetTotalNumFilteredChildren() const
```

AST · строки 113–127

```
115 Объявляет — int32 Total = 0;
116 Цикл — for ( int32 ChildIndex = 0; ChildIndex < FilteredChildReports.Num(); ++ChildIndex )
118   Объявляет — int ChildCount = FilteredChildReports[ChildIndex]->GetTotalNumFilteredChildren();
120   Если ( ChildCount == 0 )
122     Операция — Total++
124   Обновляет Total операцией += с ChildCount
126 Возвращает Total
```

<a id="sym-935479"></a>

## FAutomationReport::GetEnabledTestNames

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 129 · function

```
void FAutomationReport::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames,FString CurrentPath) const
```

AST · строки 129–152

```
131 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
133 Если ((ChildReports.Num() == 0) && IsEnabled())
135   Объявляет — const FString FullTestName = CurrentPath.Len() > 0 ? CurrentPath.AppendChar(TCHAR('.')) + TestInfo.GetDisplayName() : TestInfo.GetDisplayName();
136   Вызывает OutEnabledTestNames.Add(FullTestName)
138 Иначе
140   Если ( !CurrentPath.IsEmpty() )
142     Обновляет CurrentPath операцией += с TEXT(".")
144   Обновляет CurrentPath операцией += с TestInfo.GetDisplayName()
146   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
148     Вызывает ChildReports[ChildIndex]->GetEnabledTestNames(OutEnabledTestNames,CurrentPath)
151 Завершает вызов без значения
```

<a id="sym-935480"></a>

## FAutomationReport::GetFilteredTestNames

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 154 · function

```
void FAutomationReport::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames,FString CurrentPath) const
```

AST · строки 154–188

```
156 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
158 Если (CurrentPath.IsEmpty())
160   Цикл — for (int32 FilteredChildIndex = 0; FilteredChildIndex < FilteredChildReports.Num(); ++FilteredChildIndex)
162     Вызывает FilteredChildReports[FilteredChildIndex]->GetFilteredTestNames(OutFilteredTestNames, TestInfo.GetDisplayName())
165 Иначе
168   Если (FilteredChildReports.Num() == 0)
170     Объявляет — const FString FullTestName = CurrentPath.Len() > 0 ? CurrentPath.AppendChar(TCHAR('.')) + TestInfo.GetDisplayName() : TestInfo.GetDisplayName();
171     Вызывает OutFilteredTestNames.Add(FullTestName)
173   Иначе
175     Если (!CurrentPath.IsEmpty())
177       Обновляет CurrentPath операцией += с TEXT(".")
179     Обновляет CurrentPath операцией += с TestInfo.GetDisplayName()
181     Цикл — for (int32 ChildIndex = 0; ChildIndex < FilteredChildReports.Num(); ++ChildIndex)
183       Вызывает FilteredChildReports[ChildIndex]->GetFilteredTestNames(OutFilteredTestNames, CurrentPath)
187 Завершает вызов без значения
```

<a id="sym-935481"></a>

## FAutomationReport::SetEnabledTests

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 190 · function

```
void FAutomationReport::SetEnabledTests(const TArray<FString> & InEnabledTests,FString CurrentPath)
```

AST · строки 190–218

```
192 Если (ChildReports.Num() == 0)
195   Объявляет — const FString FullTestName = CurrentPath.Len() > 0 ? CurrentPath.AppendChar(TCHAR('.')) + TestInfo.GetDisplayName() : TestInfo.GetDisplayName();
196   Объявляет — const bool bNewEnabled = InEnabledTests.Contains(FullTestName);
197   Вызывает SetEnabled(bNewEnabled)
199 Иначе
201   Если ( !CurrentPath.IsEmpty() )
203     Обновляет CurrentPath операцией += с TEXT(".")
205   Обновляет CurrentPath операцией += с TestInfo.GetDisplayName()
208   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
210     Вызывает ChildReports[ChildIndex]->SetEnabledTests(InEnabledTests,CurrentPath)
214   Объявляет — const int32 TotalNumChildern = GetTotalNumChildren();
215   Объявляет — const int32 EnabledChildren = GetEnabledTestsNum();
216   Записывает в bEnabled значение (TotalNumChildern == EnabledChildren)
```

<a id="sym-935482"></a>

## FAutomationReport::GetEnabledTestsNum

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 220 · function

```
int32 FAutomationReport::GetEnabledTestsNum() const
```

AST · строки 220–237

```
222 Объявляет — int32 Total = 0;
224 Если ((ChildReports.Num() == 0) && IsEnabled())
226   Операция — Total++
228 Иначе
231   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
233     Обновляет Total операцией += с ChildReports[ChildIndex]->GetEnabledTestsNum()
236 Возвращает Total
```

<a id="sym-935483"></a>

## FAutomationReport::IsEnabled

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 239 · function

```
bool FAutomationReport::IsEnabled() const
```

AST · строки 239–242

```
241 Возвращает bEnabled
```

<a id="sym-935484"></a>

## FAutomationReport::SetEnabled

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 244 · function

```
void FAutomationReport::SetEnabled(bool bShouldBeEnabled)
```

AST · строки 244–252

```
246 Записывает в bEnabled значение bShouldBeEnabled
248 Цикл — for (int32 ChildIndex = 0; ChildIndex < FilteredChildReports.Num(); ++ChildIndex)
250   Вызывает FilteredChildReports[ChildIndex]->SetEnabled(bShouldBeEnabled)
```

<a id="sym-935485"></a>

## FAutomationReport::SetSupport

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 254 · function

```
void FAutomationReport::SetSupport(const int32 ClusterIndex)
```

AST · строки 254–267

```
256 Обновляет SupportFlags операцией |= с (1<<ClusterIndex)
259 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
260 Цикл — for (int32 i = 0; i <= ClusterIndex; ++i)
263   Объявляет — TArray<FAutomationTestResults> AutomationTestResult;
264   Вызывает AutomationTestResult.Add( FAutomationTestResults() )
265   Вызывает Results.Add( AutomationTestResult )
```

<a id="sym-935486"></a>

## FAutomationReport::IsSupported

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 269 · function

```
bool FAutomationReport::IsSupported(const int32 ClusterIndex) const
```

AST · строки 269–272

```
271 Возвращает (SupportFlags & (1<<ClusterIndex)) ? true : false
```

<a id="sym-935487"></a>

## FAutomationReport::GetTestFlags

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 275 · function

```
EAutomationTestFlags FAutomationReport::GetTestFlags() const
```

Возвращает результат TestInfo.GetTestFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает TestInfo.GetTestFlags()
```

<a id="sym-935488"></a>

## FAutomationReport::GetSourceFile

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 280 · function

```
FString FAutomationReport::GetSourceFile() const
```

Возвращает результат TestInfo.GetSourceFile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает TestInfo.GetSourceFile()
```

<a id="sym-935489"></a>

## FAutomationReport::GetSourceFileLine

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 285 · function

```
int32 FAutomationReport::GetSourceFileLine() const
```

Возвращает результат TestInfo.GetSourceFileLine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает TestInfo.GetSourceFileLine()
```

<a id="sym-935490"></a>

## FAutomationReport::SetTestFlags

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 290 · function

```
void FAutomationReport::SetTestFlags(const EAutomationTestFlags InTestFlags)
```

AST · строки 290–298

```
292 Вызывает TestInfo.AddTestFlags( InTestFlags )
294 Если ( InTestFlags == EAutomationTestFlags::SmokeFilter )
296   Записывает в bEnabled значение true
```

<a id="sym-935491"></a>

## FAutomationReport::IsParent

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 300 · function

```
const bool FAutomationReport::IsParent()
```

AST · строки 300–303

```
302 Возвращает bIsParent
```

<a id="sym-935492"></a>

## FAutomationReport::IsSmokeTest

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 305 · function

```
const bool FAutomationReport::IsSmokeTest()
```

AST · строки 305–308

```
307 Возвращает !!(GetTestFlags() & EAutomationTestFlags::SmokeFilter)
```

<a id="sym-935493"></a>

## FAutomationReport::SetFilter

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 310 · function

```
bool FAutomationReport::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter,const bool ParentPassedFilter)
```

AST · строки 310–358

```
312 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
314 Объявляет — bool bSelfOrChildPassedFilter = false;
317 Записывает в bNodeExpandInUI значение false
320 Записывает в bSelfPassesFilter значение InFilter->PassesAllFilters( SharedThis( this ) )
322 Если ( IsParent() && ParentPassedFilter )
324   Записывает в bSelfPassesFilter значение true
328 Вызывает FilteredChildReports.Empty()
331 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex )
333   Объявляет — bool ThisChildPassedFilter = ChildReports[ChildIndex]->SetFilter( InFilter, bSelfPassesFilter );
335   Если ( ThisChildPassedFilter )
337     Если ( !ChildReports[ChildIndex]->IsParent() || ChildReports[ChildIndex]->GetFilteredChildren().Num() > 0 )
339       Вызывает FilteredChildReports.Add(ChildReports[ChildIndex])
343   Если ( bNodeExpandInUI == false && ThisChildPassedFilter == true )
346     Записывает в bNodeExpandInUI значение true
351 Если ( bSelfPassesFilter || bNodeExpandInUI )
354   Записывает в bSelfOrChildPassedFilter значение true
357 Возвращает bSelfOrChildPassedFilter
```

<a id="sym-935494"></a>

## FAutomationReport::GetFilteredChildren

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 360 · function

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationReport::GetFilteredChildren()
```

Границы Ctags · строки 360–363

```
362 Возвращает FilteredChildReports
```

<a id="sym-935495"></a>

## FAutomationReport::GetChildReports

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 365 · function

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationReport::GetChildReports()
```

Границы Ctags · строки 365–368

```
367 Возвращает ChildReports
```

<a id="sym-935496"></a>

## FAutomationReport::ClustersUpdated

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 370 · function

```
void FAutomationReport::ClustersUpdated(const int32 NumClusters)
```

AST · строки 370–403

```
372 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
373 Вызывает TestInfo.ResetNumDevicesRunningTest()
376 Записывает в SupportFlags значение 0
377 Цикл — for (int32 i = 0; i <= NumClusters; ++i)
379   Обновляет SupportFlags операцией |= с (1<<i)
383 Если ( NumClusters > Results.Num() )
385   Цикл — for( int32 ClusterIndex = Results.Num(); ClusterIndex < NumClusters; ++ClusterIndex )
388     Объявляет — TArray<FAutomationTestResults> AutomationTestResult;
389     Вызывает AutomationTestResult.Add( FAutomationTestResults() )
390     Вызывает Results.Add( AutomationTestResult )
393 Иначе
393   Если ( NumClusters < Results.Num() )
395     Вызывает Results.RemoveAt(NumClusters, Results.Num() - NumClusters)
399 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
401   Вызывает ChildReports[ChildIndex]->ClustersUpdated(NumClusters)
```

<a id="sym-935497"></a>

## FAutomationReport::ResetForExecution

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 405 · function

```
void FAutomationReport::ResetForExecution(const int32 NumTestPasses)
```

AST · строки 405–440

```
407 Вызывает TestInfo.ResetNumDevicesRunningTest()
410 Если (IsEnabled())
412   Цикл — for (int32 ClusterIndex = 0; ClusterIndex < Results.Num(); ++ClusterIndex)
415     Если ( NumTestPasses > Results[ClusterIndex].Num() )
417       Цикл — for(int32 PassCount = Results[ClusterIndex].Num(); PassCount < NumTestPasses; ++PassCount)
419         Вызывает Results[ClusterIndex].Add( FAutomationTestResults() )
422     Иначе
422       Если ( NumTestPasses < Results[ClusterIndex].Num() )
424         Вызывает Results[ClusterIndex].RemoveAt(NumTestPasses, Results[ClusterIndex].Num() - NumTestPasses)
427     Цикл — for( int32 PassIndex = 0; PassIndex < Results[ClusterIndex].Num(); ++PassIndex)
430       Вызывает Results[ClusterIndex][PassIndex].Reset()
436 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
438   Вызывает ChildReports[ChildIndex]->ResetForExecution(NumTestPasses)
```

<a id="sym-935498"></a>

## FAutomationReport::SetResults

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 442 · function

```
void FAutomationReport::SetResults(const int32 ClusterIndex,const int32 PassIndex,const FAutomationTestResults & InResults)
```

AST · строки 442–467

```
445 Вызывает check((ClusterIndex >= 0) && (ClusterIndex < Results.Num()))
446 Вызывает check((PassIndex >= 0) && (PassIndex < Results[ClusterIndex].Num()))
448 Если ( InResults.State == EAutomationState::InProcess )
450   Вызывает TestInfo.InformOfNewDeviceRunningTest()
453 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
454 Объявляет — const TArray<FAutomationArtifact> ExistingArtifacts = Results[ClusterIndex][PassIndex].Artifacts;
455 Записывает в Results[ClusterIndex][PassIndex] значение InResults
456 Вызывает Results[ClusterIndex][PassIndex].Artifacts.Append(ExistingArtifacts)
459 Если ( InResults.State == EAutomationState::Fail && InResults.GetErrorTotal() == 0 )
461   Объявляет — FString Msg = FString::Printf(TEXT("Test %s failed, but no errors were logged."), *TestInfo.GetFullTestPath());
462   Вызывает Results[ClusterIndex][PassIndex].AddEvent(FAutomationEvent(EAutomationEventType::Error, *Msg))
466 Вызывает OnSetResults.ExecuteIfBound(AsShared())
```

<a id="sym-935499"></a>

## FAutomationReport::AddArtifact

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 469 · function

```
void FAutomationReport::AddArtifact(const int32 ClusterIndex,const int32 PassIndex,const FAutomationArtifact & Artifact)
```

AST · строки 469–477

```
472 Вызывает check(( ClusterIndex >= 0 ) && ( ClusterIndex < Results.Num() ))
473 Вызывает check(( PassIndex >= 0 ) && ( PassIndex < Results[ClusterIndex].Num() ))
475 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
476 Вызывает Results[ClusterIndex][PassIndex].Artifacts.Add(Artifact)
```

<a id="sym-935500"></a>

## FAutomationReport::GetCompletionStatus

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 479 · function

```
void FAutomationReport::GetCompletionStatus(const int32 ClusterIndex,const int32 PassIndex,FAutomationCompleteState & OutCompletionState)
```

AST · строки 479–520

```
482 Если (IsSupported(ClusterIndex) && (ChildReports.Num()==0))
484   Объявляет — EAutomationState CurrentState = Results[ClusterIndex][PassIndex].State;
486   Если (IsEnabled())
488     Операция — OutCompletionState.TotalEnabled++
489     Если (CurrentState == EAutomationState::InProcess)
491       Операция — OutCompletionState.NumEnabledInProcess++
496   Если (Results[ClusterIndex][PassIndex].GetWarningTotal() > 0)
498     Операция — IsEnabled() ? OutCompletionState.NumEnabledTestsWarnings++ : OutCompletionState.NumDisabledTestsWarnings++
502   Если (CurrentState == EAutomationState::Success)
504     Операция — IsEnabled() ? OutCompletionState.NumEnabledTestsPassed++ : OutCompletionState.NumDisabledTestsPassed++
506   Иначе
506     Если (CurrentState == EAutomationState::Fail)
508       Операция — IsEnabled() ? OutCompletionState.NumEnabledTestsFailed++ : OutCompletionState.NumDisabledTestsFailed++
510     Иначе
510       Если ( CurrentState == EAutomationState::Skipped )
512         Операция — IsEnabled() ? OutCompletionState.NumEnabledTestsCouldntBeRun++ : OutCompletionState.NumDisabledTestsCouldntBeRun++
516 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
518   Вызывает ChildReports[ChildIndex]->GetCompletionStatus(ClusterIndex,PassIndex, OutCompletionState)
```

<a id="sym-935501"></a>

## FAutomationReport::GetState

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 523 · function

```
EAutomationState FAutomationReport::GetState(const int32 ClusterIndex,const int32 PassIndex) const
```

AST · строки 523–531

```
525 Если ((ClusterIndex >= 0) && (ClusterIndex < Results.Num()) && (PassIndex >= 0) && (PassIndex < Results[ClusterIndex].Num()))
528   Возвращает Results[ClusterIndex][PassIndex].State
530 Возвращает EAutomationState::NotRun
```

<a id="sym-935502"></a>

## FAutomationReport::SetState

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 533 · function

```
void FAutomationReport::SetState(const EAutomationState State)
```

AST · строки 533–545

```
535 Если (IsEnabled())
537   Цикл — for (int32 ResultsIndex = 0; ResultsIndex < Results.Num(); ++ResultsIndex)
539     Цикл — for (int32 PassIndex = 0; PassIndex < Results[ResultsIndex].Num(); ++PassIndex)
541       Записывает в Results[ResultsIndex][PassIndex].State значение State
```

<a id="sym-935503"></a>

## FAutomationReport::GetResults

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 547 · function

```
const FAutomationTestResults & FAutomationReport::GetResults(const int32 ClusterIndex,const int32 PassIndex)
```

Границы Ctags · строки 547–550

```
549 Возвращает Results[ClusterIndex][PassIndex]
```

<a id="sym-935504"></a>

## FAutomationReport::GetNumResults

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 552 · function

```
const int32 FAutomationReport::GetNumResults(const int32 ClusterIndex)
```

AST · строки 552–555

```
554 Возвращает Results[ClusterIndex].Num()
```

<a id="sym-935505"></a>

## FAutomationReport::GetCurrentPassIndex

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 557 · function

```
const int32 FAutomationReport::GetCurrentPassIndex(const int32 ClusterIndex)
```

AST · строки 557–573

```
559 Объявляет — int32 PassIndex = 1;
561 Если ( IsSupported(ClusterIndex) )
563   Цикл — for(; PassIndex < Results[ClusterIndex].Num(); ++PassIndex )
565     Если ( Results[ClusterIndex][PassIndex].State == EAutomationState::NotRun )
567       Выходит из ближайшего цикла или switch — break;
572 Возвращает PassIndex - 1
```

<a id="sym-935506"></a>

## FAutomationReport::GetGameInstanceName

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 575 · function

```
FString FAutomationReport::GetGameInstanceName(const int32 ClusterIndex)
```

AST · строки 575–578

```
577 Возвращает Results[ClusterIndex][0].GameInstance
```

<a id="sym-935507"></a>

## FAutomationReport::EnsureReportExists

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 580 · function

```
TSharedPtr<IAutomationReport> FAutomationReport::EnsureReportExists(FAutomationTestInfo & InTestInfo,const int32 ClusterIndex,const int32 NumPasses)
```

AST · строки 580–676

```
583 Объявляет — FString NameToMatch = InTestInfo.GetDisplayName();
584 Объявляет — FString FullPath = InTestInfo.GetFullTestPath();
585 Объявляет — FString NameRemainder;
587 Если (!InTestInfo.GetDisplayName().Split(TEXT("."), &NameToMatch, &NameRemainder))
589   Записывает в NameToMatch значение InTestInfo.GetDisplayName()
592 Если ( NameRemainder.Len() != 0 )
595   Вызывает InTestInfo.SetDisplayName( NameRemainder )
597   Вызывает FullPath.LeftChopInline(NameRemainder.Len() + 1)
600 Объявляет — uint32 NameToMatchHash = GetTypeHash(FullPath);
602 Объявляет — TSharedPtr<IAutomationReport> MatchTest;
604 Если (ChildReportNameHashes.Contains(NameToMatchHash))
607   Объявляет — int32 TestIndex = ChildReports.Num() - 1;
608   Цикл — for (; TestIndex >= 0; --TestIndex)
611     Если (ChildReports[TestIndex]->GetFullTestPath() == FullPath)
613       Записывает в MatchTest значение ChildReports[TestIndex]
614       Выходит из ближайшего цикла или switch — break;
620 Если (!MatchTest.IsValid())
622   Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Report"))
623   Если ( NameRemainder.Len() == 0 )
626     Записывает в MatchTest значение MakeShareable(new FAutomationReport(InTestInfo))
628   Иначе
631     Объявляет — FAutomationTestInfo ParentTestInfo(NameToMatch, FullPath, TEXT(""), InTestInfo.GetTestFlags(), InTestInfo.GetNumParticipantsRequired());
632     Записывает в MatchTest значение MakeShareable(new FAutomationReport(ParentTestInfo, true))
636   Объявляет — const int32 InsertAt = Algo::UpperBound<>(ChildReports, MatchTest, [](const TSharedPtr<IAutomationReport>& ReportA, const TSharedPtr<IAutomationReport>& ReportB) { bool AIsLeafNode = !ReportA->IsParent(); bool BIsLeafNode = !ReportB->IsParent(); if (AIsLeafNode == BIsLeafNode) // both leaves or both parents => normal comparison { return ReportA->GetDisplayName() < ReportB->GetDisplayName(); } else // leaf and parent => A is less than B when B is the leaf { return BIsLeafNode; } } );
653   Вызывает ChildReports.Insert(MatchTest, InsertAt)
654   Вызывает ChildReportNameHashes.Add(NameToMatchHash, NameToMatchHash)
658 Вызывает MatchTest->SetSupport(ClusterIndex)
660 Вызывает MatchTest->SetTestFlags( InTestInfo.GetTestFlags() )
661 Вызывает MatchTest->SetNumParticipantsRequired( MatchTest->GetNumParticipantsRequired() > InTestInfo.GetNumParticipantsRequired() ? MatchTest->GetNumParticipantsRequired() : InTestInfo.GetNumParticipantsRequired() )
663 Объявляет — TSharedPtr<IAutomationReport> FoundTest;
665 Если (NameRemainder.Len() == 0)
667   Записывает в FoundTest значение MatchTest
669 Иначе
672   Записывает в FoundTest значение MatchTest->EnsureReportExists(InTestInfo, ClusterIndex, NumPasses)
675 Возвращает FoundTest
```

<a id="sym-935508"></a>

## FAutomationReport::EnsureReportExists::__anon2bb2d6e60102

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 637 · function

```
FAutomationReport::EnsureReportExists::__anon2bb2d6e60102(const TSharedPtr<IAutomationReport>& ReportA, const TSharedPtr<IAutomationReport>& ReportB)
```

Лямбда AST · строки 637–649

```
636 Захват лямбды — []
638 Объявляет — bool AIsLeafNode = !ReportA->IsParent();
639 Объявляет — bool BIsLeafNode = !ReportB->IsParent();
641 Если (AIsLeafNode == BIsLeafNode)
643   Возвращает ReportA->GetDisplayName() < ReportB->GetDisplayName()
645 Иначе
647   Возвращает BIsLeafNode
```

<a id="sym-935509"></a>

## FAutomationReport::GetNextReportToExecute

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 679 · function

```
TSharedPtr<IAutomationReport> FAutomationReport::GetNextReportToExecute(bool & bOutAllTestsComplete,const int32 ClusterIndex,const int32 PassIndex,const int32 NumDevicesInCluster)
```

AST · строки 679–715

```
681 Объявляет — TSharedPtr<IAutomationReport> NextReport;
683 Если (ChildReports.Num())
685   Цикл — for (int32 ReportIndex = 0; ReportIndex < ChildReports.Num(); ++ReportIndex)
687     Записывает в NextReport значение ChildReports[ReportIndex]->GetNextReportToExecute(bOutAllTestsComplete, ClusterIndex, PassIndex, NumDevicesInCluster)
689     Если (NextReport.IsValid())
691       Выходит из ближайшего цикла или switch — break;
695 Иначе
698   Если (IsEnabled() && IsSupported(ClusterIndex))
700     Объявляет — EAutomationState TestState = GetState(ClusterIndex,PassIndex);
702     Если (TestState == EAutomationState::NotRun || TestState == EAutomationState::InProcess)
705       Записывает в bOutAllTestsComplete значение false
707     Если (TestState == EAutomationState::NotRun)
710       Записывает в NextReport значение AsShared()
714 Возвращает NextReport
```

<a id="sym-935510"></a>

## FAutomationReport::GetEnabledTestReports

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 717 · function

```
void FAutomationReport::GetEnabledTestReports(TArray<TSharedPtr<IAutomationReport>> & OutReports)
```

AST · строки 717–735

```
720 Если (ChildReports.Num())
722   Цикл — for (int32 ReportIndex = 0; ReportIndex < ChildReports.Num(); ++ReportIndex)
724     Вызывает ChildReports[ReportIndex]->GetEnabledTestReports(OutReports)
727 Иначе
729   Если (IsEnabled())
732     Вызывает OutReports.Add(AsShared())
```

<a id="sym-935511"></a>

## FAutomationReport::HasErrors

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 737 · function

```
const bool FAutomationReport::HasErrors()
```

AST · строки 737–754

```
739 Объявляет — bool bHasErrors = false;
740 Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < Results.Num(); ++ClusterIndex )
742   Цикл — for ( int32 PassIndex = 0; PassIndex < Results[ClusterIndex].Num(); ++PassIndex )
745     Если ( Results[ClusterIndex][PassIndex].GetErrorTotal() > 0 )
748       Записывает в bHasErrors значение true
749       Выходит из ближайшего цикла или switch — break;
753 Возвращает bHasErrors
```

<a id="sym-935512"></a>

## FAutomationReport::HasWarnings

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 756 · function

```
const bool FAutomationReport::HasWarnings()
```

AST · строки 756–773

```
758 Объявляет — bool bHasWarnings = false;
759 Цикл — for ( int32 ClusterIndex = 0; ClusterIndex < Results.Num(); ++ClusterIndex )
761   Цикл — for ( int32 PassIndex = 0; PassIndex < Results[ClusterIndex].Num(); ++PassIndex )
764     Если ( Results[ClusterIndex][PassIndex].GetWarningTotal() > 0 )
767       Записывает в bHasWarnings значение true
768       Выходит из ближайшего цикла или switch — break;
772 Возвращает bHasWarnings
```

<a id="sym-935513"></a>

## FAutomationReport::GetDurationRange

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 775 · function

```
const bool FAutomationReport::GetDurationRange(float & OutMinTime,float & OutMaxTime)
```

AST · строки 775–819

```
778 Записывает в OutMinTime значение MAX_FLT
779 Записывает в OutMaxTime значение 0.0f
780 Объявляет — bool bAnyResultsFound = false;
783 Объявляет — float ChildTotalMinTime = 0.0f;
784 Объявляет — float ChildTotalMaxTime = 0.0f;
785 Цикл — for (int32 ReportIndex = 0; ReportIndex < ChildReports.Num(); ++ReportIndex)
787   Объявляет — float ChildMinTime = MAX_FLT;
788   Объявляет — float ChildMaxTime = 0.0f;
789   Если (ChildReports[ReportIndex]->GetDurationRange(ChildMinTime, ChildMaxTime))
791     Обновляет ChildTotalMinTime операцией += с ChildMinTime
792     Обновляет ChildTotalMaxTime операцией += с ChildMaxTime
793     Записывает в bAnyResultsFound значение true
798 Если (bAnyResultsFound)
800   Записывает в OutMinTime значение ChildTotalMinTime
801   Записывает в OutMaxTime значение ChildTotalMaxTime
804 Цикл — for (int32 ClusterIndex = 0; ClusterIndex < Results.Num(); ++ClusterIndex )
806   Цикл — for( int32 PassIndex = 0; PassIndex < Results[ClusterIndex].Num(); ++PassIndex)
809     Если ( Results[ClusterIndex][PassIndex].State == EAutomationState::Success || Results[ClusterIndex][PassIndex].State == EAutomationState::Fail)
812       Записывает в OutMinTime значение FMath::Min(OutMinTime, Results[ClusterIndex][PassIndex].Duration )
813       Записывает в OutMaxTime значение FMath::Max(OutMaxTime, Results[ClusterIndex][PassIndex].Duration )
814       Записывает в bAnyResultsFound значение true
818 Возвращает bAnyResultsFound
```

<a id="sym-935514"></a>

## FAutomationReport::GetNumDevicesRunningTest

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 822 · function

```
const int32 FAutomationReport::GetNumDevicesRunningTest() const
```

Возвращает результат TestInfo.GetNumDevicesRunningTest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает TestInfo.GetNumDevicesRunningTest()
```

<a id="sym-935515"></a>

## FAutomationReport::GetNumParticipantsRequired

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 828 · function

```
const int32 FAutomationReport::GetNumParticipantsRequired() const
```

Возвращает результат TestInfo.GetNumParticipantsRequired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает TestInfo.GetNumParticipantsRequired()
```

<a id="sym-935516"></a>

## FAutomationReport::SetNumParticipantsRequired

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 834 · function

```
void FAutomationReport::SetNumParticipantsRequired(const int32 NewCount)
```

Передаёт управление TestInfo.SetNumParticipantsRequired с аргументами  NewCount . Сам вызов записан как отдельная инструкция.

AST · строки 834–837

```
836 Вызывает TestInfo.SetNumParticipantsRequired( NewCount )
```

<a id="sym-935517"></a>

## FAutomationReport::IncrementNetworkCommandResponses

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 840 · function

```
bool FAutomationReport::IncrementNetworkCommandResponses()
```

AST · строки 840–844

```
842 Операция — NumberNetworkResponsesReceived++
843 Возвращает (NumberNetworkResponsesReceived == TestInfo.GetNumParticipantsRequired())
```

<a id="sym-935518"></a>

## FAutomationReport::ResetNetworkCommandResponses

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 847 · function

```
void FAutomationReport::ResetNetworkCommandResponses()
```

Выполняет присваивание NumberNetworkResponsesReceived из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 847–850

```
849 Записывает в NumberNetworkResponsesReceived значение 0
```

<a id="sym-935519"></a>

## FAutomationReport::ExpandInUI

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 853 · function

```
const bool FAutomationReport::ExpandInUI() const
```

AST · строки 853–856

```
855 Возвращает bNodeExpandInUI
```

<a id="sym-935520"></a>

## FAutomationReport::StopRunningTest

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 859 · function

```
void FAutomationReport::StopRunningTest()
```

AST · строки 859–880

```
861 Если ( IsEnabled() )
863   Цикл — for( int32 ResultsIndex = 0; ResultsIndex < Results.Num(); ++ResultsIndex )
865     Цикл — for( int32 PassIndex = 0; PassIndex < Results[ResultsIndex].Num(); ++PassIndex)
867       Если ( Results[ResultsIndex][PassIndex].State == EAutomationState::InProcess )
869         Записывает в Results[ResultsIndex][PassIndex].State значение EAutomationState::NotRun
876 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex )
878   Вызывает ChildReports[ChildIndex]->StopRunningTest()
```

<a id="sym-935521"></a>

## FAutomationReport::IsToBeSkipped

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 882 · function

```
bool FAutomationReport::IsToBeSkipped(FName * OutReason,bool * OutWarn) const
```

AST · строки 882–911

```
884 Если (bNeedToSkip)
886   Если (OutReason != nullptr)
888     Если (!ExcludeTestInfo.Platforms.IsEmpty())
890       Записывает в *OutReason значение *(SetToShortString(ExcludeTestInfo.Platforms) + TEXT(": ") + ExcludeTestInfo.Reason.ToString())
892     Иначе
892       Если (!ExcludeTestInfo.RHIs.IsEmpty())
894         Записывает в *OutReason значение *(SetToShortString(ExcludeTestInfo.RHIs) + TEXT(": ") + ExcludeTestInfo.Reason.ToString())
896       Иначе
898         Записывает в *OutReason значение ExcludeTestInfo.Reason
902   Если (OutWarn != nullptr)
904     Записывает в *OutWarn значение ExcludeTestInfo.Warn
907   Возвращает true
910 Возвращает false
```

<a id="sym-935522"></a>

## FAutomationReport::IsToBeSkippedOnConditions

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 913 · function

```
bool FAutomationReport::IsToBeSkippedOnConditions() const
```

AST · строки 913–916

```
915 Возвращает bNeedToSkip && ExcludeTestInfo.HasConditions()
```

<a id="sym-935523"></a>

## FAutomationReport::IsToBeSkippedByPropagation

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 918 · function

```
bool FAutomationReport::IsToBeSkippedByPropagation() const
```

AST · строки 918–921

```
920 Возвращает bNeedToSkip && ExcludeTestInfo.bIsPropagated
```

<a id="sym-935524"></a>

## FAutomationReport::SetSkipFlag

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 923 · function

```
void FAutomationReport::SetSkipFlag(bool bEnableSkip,const FAutomationTestExcludelistEntry * Template,bool bFromPropagation)
```

AST · строки 923–1024

```
925 Если (IsToBeSkipped() == bEnableSkip)
927   Если (!bEnableSkip || Template == nullptr)
928     Завершает вызов без значения
930   Если (!bFromPropagation)
933     Вызывает UAutomationTestExcludelist::Get()->RemoveFromExcludeTest(TestInfo.GetFullTestPath())
937 Если (!bFromPropagation && !ExcludeTestInfo.IsEmpty() && ExcludeTestInfo.bIsPropagated && !ExcludeTestInfo.HasConditions())
938   Завершает вызов без значения
940 Записывает в bNeedToSkip значение bEnableSkip
942 Если (Template != nullptr)
945   Записывает в ExcludeTestInfo значение *Template
946   Записывает в ExcludeTestInfo.bIsPropagated значение bFromPropagation
949 Объявляет — auto ExcludedTestCached = UAutomationTestExcludelist::Get();
950 Если (bFromPropagation)
952   Объявляет — auto Entry = ExcludedTestCached->GetExcludeTestEntry(TestInfo.GetFullTestPath());
953   Если (bNeedToSkip)
956     Если (Entry != nullptr)
958       Записывает в ExcludeTestInfo значение *Entry
959       Вызывает ExcludeTestInfo.SetPropagation(TestInfo.GetFullTestPath())
962   Иначе
965     Если (Entry == nullptr)
967       Вызывает ExcludeTestInfo.Reset()
969     Иначе
972       Записывает в ExcludeTestInfo значение *Entry
973       Записывает в bNeedToSkip значение true
975       Записывает в Template значение Entry
979 Иначе
981   Если (bNeedToSkip)
983     Вызывает check(Template != nullptr)
984     Объявляет — auto Entry = ExcludedTestCached->GetExcludeTestEntry(TestInfo.GetFullTestPath());
985     Если (Entry != nullptr && ExcludeTestInfo.RemoveConditions(*Entry))
989       Записывает в Template значение &ExcludeTestInfo
991     Вызывает ExcludedTestCached->AddToExcludeTest(TestInfo.GetFullTestPath(), *Template)
993   Иначе
995     Вызывает ExcludedTestCached->RemoveFromExcludeTest(TestInfo.GetFullTestPath())
996     Объявляет — auto Entry = ExcludedTestCached->GetExcludeTestEntry(TestInfo.GetFullTestPath());
997     Если (Entry != nullptr)
1001       Записывает в ExcludeTestInfo значение *Entry
1002       Записывает в ExcludeTestInfo.bIsPropagated значение true
1003       Записывает в bNeedToSkip значение true
1005       Записывает в Template значение Entry
1011 Если (IsParent())
1013   Перебор — for (IAutomationReportPtr Child : GetChildReports())
1015     Вызывает Child->SetSkipFlag(bNeedToSkip, Template, true)
1019 Если (!bFromPropagation)
1022   Вызывает ExcludedTestCached->SaveToConfigs()
```

<a id="sym-935525"></a>

## FAutomationReport::GetExcludeOptions

Source/Developer/AutomationController/Private/AutomationReport.cpp, строка 1026 · function

```
TSharedPtr<FAutomationTestExcludeOptions> FAutomationReport::GetExcludeOptions()
```

AST · строки 1026–1030

```
1028 Записывает в ExcludeTestInfo.Test значение *TestInfo.GetFullTestPath()
1029 Возвращает ExcludeTestInfo.GetOptions()
```

<a id="sym-935526"></a>

## FAutomationReport::FAutomationReport

Source/Developer/AutomationController/Private/AutomationReport.h, строка 17 · prototype

```
FAutomationReport::FAutomationReport(FAutomationTestInfo & TestInfo,bool bIsParent=false)
```

[Разбор связанной реализации](symbols-0936.md#sym-935466)

<a id="sym-935527"></a>

## FAutomationReport::Empty

Source/Developer/AutomationController/Private/AutomationReport.h, строка 23 · prototype

```
void FAutomationReport::Empty()
```

[Разбор связанной реализации](symbols-0936.md#sym-935467)

<a id="sym-935528"></a>

## FAutomationReport::GetTestParameter

Source/Developer/AutomationController/Private/AutomationReport.h, строка 24 · prototype

```
FString FAutomationReport::GetTestParameter() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935468)

<a id="sym-935529"></a>

## FAutomationReport::GetTags

Source/Developer/AutomationController/Private/AutomationReport.h, строка 25 · prototype

```
FString FAutomationReport::GetTags() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935469)

<a id="sym-935530"></a>

## FAutomationReport::GetTagsArray

Source/Developer/AutomationController/Private/AutomationReport.h, строка 26 · prototype

```
TArray<FString> FAutomationReport::GetTagsArray() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935470)

<a id="sym-935531"></a>

## FAutomationReport::GetAssetPath

Source/Developer/AutomationController/Private/AutomationReport.h, строка 27 · prototype

```
FString FAutomationReport::GetAssetPath() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935471)

<a id="sym-935532"></a>

## FAutomationReport::GetOpenCommand

Source/Developer/AutomationController/Private/AutomationReport.h, строка 28 · prototype

```
FString FAutomationReport::GetOpenCommand() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935472)

<a id="sym-935533"></a>

## FAutomationReport::GetCommand

Source/Developer/AutomationController/Private/AutomationReport.h, строка 29 · prototype

```
FString FAutomationReport::GetCommand() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935473)

<a id="sym-935534"></a>

## FAutomationReport::GetDisplayName

Source/Developer/AutomationController/Private/AutomationReport.h, строка 30 · prototype

```
const FString & FAutomationReport::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935474)

<a id="sym-935535"></a>

## FAutomationReport::GetFullTestPath

Source/Developer/AutomationController/Private/AutomationReport.h, строка 31 · prototype

```
const FString & FAutomationReport::GetFullTestPath() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935475)

<a id="sym-935536"></a>

## FAutomationReport::GetDisplayNameWithDecoration

Source/Developer/AutomationController/Private/AutomationReport.h, строка 32 · prototype

```
FString FAutomationReport::GetDisplayNameWithDecoration() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935476)

<a id="sym-935537"></a>

## FAutomationReport::GetTotalNumChildren

Source/Developer/AutomationController/Private/AutomationReport.h, строка 33 · prototype

```
int32 FAutomationReport::GetTotalNumChildren() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935477)

<a id="sym-935538"></a>

## FAutomationReport::GetTotalNumFilteredChildren

Source/Developer/AutomationController/Private/AutomationReport.h, строка 34 · prototype

```
int32 FAutomationReport::GetTotalNumFilteredChildren() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935478)

<a id="sym-935539"></a>

## FAutomationReport::GetEnabledTestsNum

Source/Developer/AutomationController/Private/AutomationReport.h, строка 35 · prototype

```
int32 FAutomationReport::GetEnabledTestsNum() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935482)

<a id="sym-935540"></a>

## FAutomationReport::GetEnabledTestNames

Source/Developer/AutomationController/Private/AutomationReport.h, строка 36 · prototype

```
void FAutomationReport::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames,FString CurrentPath) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935479)

<a id="sym-935541"></a>

## FAutomationReport::GetFilteredTestNames

Source/Developer/AutomationController/Private/AutomationReport.h, строка 37 · prototype

```
void FAutomationReport::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames,FString CurrentPath) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935480)

<a id="sym-935542"></a>

## FAutomationReport::SetEnabledTests

Source/Developer/AutomationController/Private/AutomationReport.h, строка 38 · prototype

```
void FAutomationReport::SetEnabledTests(const TArray<FString> & EnabledTests,FString CurrentPath)
```

[Разбор связанной реализации](symbols-0936.md#sym-935481)

<a id="sym-935543"></a>

## FAutomationReport::IsEnabled

Source/Developer/AutomationController/Private/AutomationReport.h, строка 39 · prototype

```
bool FAutomationReport::IsEnabled() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935483)

<a id="sym-935544"></a>

## FAutomationReport::SetEnabled

Source/Developer/AutomationController/Private/AutomationReport.h, строка 40 · prototype

```
void FAutomationReport::SetEnabled(bool bShouldBeEnabled)
```

[Разбор связанной реализации](symbols-0936.md#sym-935484)

<a id="sym-935545"></a>

## FAutomationReport::SetSupport

Source/Developer/AutomationController/Private/AutomationReport.h, строка 41 · prototype

```
void FAutomationReport::SetSupport(const int32 ClusterIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935485)

<a id="sym-935546"></a>

## FAutomationReport::IsSupported

Source/Developer/AutomationController/Private/AutomationReport.h, строка 42 · prototype

```
bool FAutomationReport::IsSupported(const int32 ClusterIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935486)

<a id="sym-935547"></a>

## FAutomationReport::SetTestFlags

Source/Developer/AutomationController/Private/AutomationReport.h, строка 43 · prototype

```
void FAutomationReport::SetTestFlags(const EAutomationTestFlags TestFlags)
```

[Разбор связанной реализации](symbols-0936.md#sym-935490)

<a id="sym-935548"></a>

## FAutomationReport::GetTestFlags

Source/Developer/AutomationController/Private/AutomationReport.h, строка 44 · prototype

```
EAutomationTestFlags FAutomationReport::GetTestFlags() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935487)

<a id="sym-935549"></a>

## FAutomationReport::GetSourceFile

Source/Developer/AutomationController/Private/AutomationReport.h, строка 45 · prototype

```
FString FAutomationReport::GetSourceFile() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935488)

<a id="sym-935550"></a>

## FAutomationReport::GetSourceFileLine

Source/Developer/AutomationController/Private/AutomationReport.h, строка 46 · prototype

```
int32 FAutomationReport::GetSourceFileLine() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935489)

<a id="sym-935551"></a>

## FAutomationReport::IsParent

Source/Developer/AutomationController/Private/AutomationReport.h, строка 47 · prototype

```
const bool FAutomationReport::IsParent()
```

[Разбор связанной реализации](symbols-0936.md#sym-935491)

<a id="sym-935552"></a>

## FAutomationReport::IsSmokeTest

Source/Developer/AutomationController/Private/AutomationReport.h, строка 48 · prototype

```
const bool FAutomationReport::IsSmokeTest()
```

[Разбор связанной реализации](symbols-0936.md#sym-935492)

<a id="sym-935553"></a>

## FAutomationReport::SetFilter

Source/Developer/AutomationController/Private/AutomationReport.h, строка 49 · prototype

```
bool FAutomationReport::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter,const bool ParentPassedFilter=false)
```

[Разбор связанной реализации](symbols-0936.md#sym-935493)

<a id="sym-935554"></a>

## FAutomationReport::GetFilteredChildren

Source/Developer/AutomationController/Private/AutomationReport.h, строка 50 · prototype

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationReport::GetFilteredChildren()
```

[Разбор связанной реализации](symbols-0936.md#sym-935494)

<a id="sym-935555"></a>

## FAutomationReport::GetChildReports

Source/Developer/AutomationController/Private/AutomationReport.h, строка 51 · prototype

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationReport::GetChildReports()
```

[Разбор связанной реализации](symbols-0936.md#sym-935495)

<a id="sym-935556"></a>

## FAutomationReport::ClustersUpdated

Source/Developer/AutomationController/Private/AutomationReport.h, строка 52 · prototype

```
void FAutomationReport::ClustersUpdated(const int32 NumClusters)
```

[Разбор связанной реализации](symbols-0936.md#sym-935496)

<a id="sym-935557"></a>

## FAutomationReport::ResetForExecution

Source/Developer/AutomationController/Private/AutomationReport.h, строка 53 · prototype

```
void FAutomationReport::ResetForExecution(const int32 NumTestPasses)
```

[Разбор связанной реализации](symbols-0936.md#sym-935497)

<a id="sym-935558"></a>

## FAutomationReport::SetResults

Source/Developer/AutomationController/Private/AutomationReport.h, строка 54 · prototype

```
void FAutomationReport::SetResults(const int32 ClusterIndex,const int32 PassIndex,const FAutomationTestResults & InResults)
```

[Разбор связанной реализации](symbols-0936.md#sym-935498)

<a id="sym-935559"></a>

## FAutomationReport::AddArtifact

Source/Developer/AutomationController/Private/AutomationReport.h, строка 55 · prototype

```
void FAutomationReport::AddArtifact(const int32 ClusterIndex,const int32 PassIndex,const FAutomationArtifact & Artifact)
```

[Разбор связанной реализации](symbols-0936.md#sym-935499)

<a id="sym-935560"></a>

## FAutomationReport::GetCompletionStatus

Source/Developer/AutomationController/Private/AutomationReport.h, строка 56 · prototype

```
void FAutomationReport::GetCompletionStatus(const int32 ClusterIndex,const int32 PassIndex,FAutomationCompleteState & OutCompletionState)
```

[Разбор связанной реализации](symbols-0936.md#sym-935500)

<a id="sym-935561"></a>

## FAutomationReport::GetState

Source/Developer/AutomationController/Private/AutomationReport.h, строка 57 · prototype

```
EAutomationState FAutomationReport::GetState(const int32 ClusterIndex,const int32 PassIndex) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935501)

<a id="sym-935562"></a>

## FAutomationReport::SetState

Source/Developer/AutomationController/Private/AutomationReport.h, строка 58 · prototype

```
void FAutomationReport::SetState(const EAutomationState State)
```

[Разбор связанной реализации](symbols-0936.md#sym-935502)

<a id="sym-935563"></a>

## FAutomationReport::GetResults

Source/Developer/AutomationController/Private/AutomationReport.h, строка 59 · prototype

```
const FAutomationTestResults & FAutomationReport::GetResults(const int32 ClusterIndex,const int32 PassIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935503)

<a id="sym-935564"></a>

## FAutomationReport::GetNumResults

Source/Developer/AutomationController/Private/AutomationReport.h, строка 60 · prototype

```
const int32 FAutomationReport::GetNumResults(const int32 ClusterIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935504)

<a id="sym-935565"></a>

## FAutomationReport::GetCurrentPassIndex

Source/Developer/AutomationController/Private/AutomationReport.h, строка 61 · prototype

```
const int32 FAutomationReport::GetCurrentPassIndex(const int32 ClusterIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935505)

<a id="sym-935566"></a>

## FAutomationReport::GetGameInstanceName

Source/Developer/AutomationController/Private/AutomationReport.h, строка 62 · prototype

```
FString FAutomationReport::GetGameInstanceName(const int32 ClusterIndex)
```

[Разбор связанной реализации](symbols-0936.md#sym-935506)

<a id="sym-935567"></a>

## FAutomationReport::EnsureReportExists

Source/Developer/AutomationController/Private/AutomationReport.h, строка 63 · prototype

```
TSharedPtr<IAutomationReport> FAutomationReport::EnsureReportExists(FAutomationTestInfo & TestInfo,const int32 ClusterIndex,const int32 NumPasses)
```

[Разбор связанной реализации](symbols-0936.md#sym-935507)

<a id="sym-935568"></a>

## FAutomationReport::GetNextReportToExecute

Source/Developer/AutomationController/Private/AutomationReport.h, строка 64 · prototype

```
TSharedPtr<IAutomationReport> FAutomationReport::GetNextReportToExecute(bool & bOutAllTestsComplete,const int32 ClusterIndex,const int32 PassIndex,const int32 NumDevicesInCluster)
```

[Разбор связанной реализации](symbols-0936.md#sym-935509)

<a id="sym-935569"></a>

## FAutomationReport::GetEnabledTestReports

Source/Developer/AutomationController/Private/AutomationReport.h, строка 65 · prototype

```
void FAutomationReport::GetEnabledTestReports(TArray<TSharedPtr<IAutomationReport>> & OutReports)
```

[Разбор связанной реализации](symbols-0936.md#sym-935510)

<a id="sym-935570"></a>

## FAutomationReport::HasErrors

Source/Developer/AutomationController/Private/AutomationReport.h, строка 66 · prototype

```
const bool FAutomationReport::HasErrors()
```

[Разбор связанной реализации](symbols-0936.md#sym-935511)

<a id="sym-935571"></a>

## FAutomationReport::HasWarnings

Source/Developer/AutomationController/Private/AutomationReport.h, строка 67 · prototype

```
const bool FAutomationReport::HasWarnings()
```

[Разбор связанной реализации](symbols-0936.md#sym-935512)

<a id="sym-935572"></a>

## FAutomationReport::GetDurationRange

Source/Developer/AutomationController/Private/AutomationReport.h, строка 68 · prototype

```
const bool FAutomationReport::GetDurationRange(float & OutMinTime,float & OutMaxTime)
```

[Разбор связанной реализации](symbols-0936.md#sym-935513)

<a id="sym-935573"></a>

## FAutomationReport::GetNumDevicesRunningTest

Source/Developer/AutomationController/Private/AutomationReport.h, строка 69 · prototype

```
const int32 FAutomationReport::GetNumDevicesRunningTest() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935514)

<a id="sym-935574"></a>

## FAutomationReport::GetNumParticipantsRequired

Source/Developer/AutomationController/Private/AutomationReport.h, строка 70 · prototype

```
const int32 FAutomationReport::GetNumParticipantsRequired() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935515)

<a id="sym-935575"></a>

## FAutomationReport::SetNumParticipantsRequired

Source/Developer/AutomationController/Private/AutomationReport.h, строка 71 · prototype

```
void FAutomationReport::SetNumParticipantsRequired(const int32 NewCount)
```

[Разбор связанной реализации](symbols-0936.md#sym-935516)

<a id="sym-935576"></a>

## FAutomationReport::IncrementNetworkCommandResponses

Source/Developer/AutomationController/Private/AutomationReport.h, строка 72 · prototype

```
bool FAutomationReport::IncrementNetworkCommandResponses()
```

[Разбор связанной реализации](symbols-0936.md#sym-935517)

<a id="sym-935577"></a>

## FAutomationReport::ResetNetworkCommandResponses

Source/Developer/AutomationController/Private/AutomationReport.h, строка 73 · prototype

```
void FAutomationReport::ResetNetworkCommandResponses()
```

[Разбор связанной реализации](symbols-0936.md#sym-935518)

<a id="sym-935578"></a>

## FAutomationReport::ExpandInUI

Source/Developer/AutomationController/Private/AutomationReport.h, строка 74 · prototype

```
const bool FAutomationReport::ExpandInUI() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935519)

<a id="sym-935579"></a>

## FAutomationReport::StopRunningTest

Source/Developer/AutomationController/Private/AutomationReport.h, строка 75 · prototype

```
void FAutomationReport::StopRunningTest()
```

[Разбор связанной реализации](symbols-0936.md#sym-935520)

<a id="sym-935580"></a>

## FAutomationReport::IsToBeSkipped

Source/Developer/AutomationController/Private/AutomationReport.h, строка 76 · prototype

```
bool FAutomationReport::IsToBeSkipped(FName * OutReason=nullptr,bool * OutWarn=nullptr) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935521)

<a id="sym-935581"></a>

## FAutomationReport::IsToBeSkippedOnConditions

Source/Developer/AutomationController/Private/AutomationReport.h, строка 77 · prototype

```
bool FAutomationReport::IsToBeSkippedOnConditions() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935522)

<a id="sym-935582"></a>

## FAutomationReport::IsToBeSkippedByPropagation

Source/Developer/AutomationController/Private/AutomationReport.h, строка 78 · prototype

```
bool FAutomationReport::IsToBeSkippedByPropagation() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935523)

<a id="sym-935583"></a>

## FAutomationReport::SetSkipFlag

Source/Developer/AutomationController/Private/AutomationReport.h, строка 79 · prototype

```
void FAutomationReport::SetSkipFlag(bool bEnableSkip,const FAutomationTestExcludelistEntry * Template=nullptr,bool bFromPropagation=false)
```

[Разбор связанной реализации](symbols-0936.md#sym-935524)

<a id="sym-935584"></a>

## FAutomationReport::GetExcludeOptions

Source/Developer/AutomationController/Private/AutomationReport.h, строка 80 · prototype

```
TSharedPtr<FAutomationTestExcludeOptions> FAutomationReport::GetExcludeOptions()
```

[Разбор связанной реализации](symbols-0936.md#sym-935525)

<a id="sym-935585"></a>

## FAutomationReportManager::FAutomationReportManager

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 23 · function

```
FAutomationReportManager::FAutomationReportManager()
```

AST · строки 23–28

```
26 Объявляет — FAutomationTestInfo TestInfo;
27 Записывает в ReportRoot значение MakeShareable(new FAutomationReport( TestInfo ))
```

<a id="sym-935586"></a>

## FAutomationReportManager::Empty

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 31 · function

```
void FAutomationReportManager::Empty()
```

Передаёт управление ReportRoot->Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ReportRoot->Empty()
```

<a id="sym-935587"></a>

## FAutomationReportManager::ClustersUpdated

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 38 · function

```
void FAutomationReportManager::ClustersUpdated(const int32 NumClusters)
```

Передаёт управление ReportRoot->ClustersUpdated с аргументами NumClusters. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает ReportRoot->ClustersUpdated(NumClusters)
```

<a id="sym-935588"></a>

## FAutomationReportManager::ResetForExecution

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 44 · function

```
void FAutomationReportManager::ResetForExecution(const int32 NumTestPasses)
```

Передаёт управление ReportRoot->ResetForExecution с аргументами NumTestPasses. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает ReportRoot->ResetForExecution(NumTestPasses)
```

<a id="sym-935589"></a>

## FAutomationReportManager::StopRunningTests

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 51 · function

```
void FAutomationReportManager::StopRunningTests()
```

Передаёт управление ReportRoot->StopRunningTest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает ReportRoot->StopRunningTest()
```

<a id="sym-935590"></a>

## FAutomationReportManager::GetNextReportToExecute

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 57 · function

```
TSharedPtr<IAutomationReport> FAutomationReportManager::GetNextReportToExecute(bool & bOutAllTestsComplete,const int32 ClusterIndex,const int32 PassIndex,const int32 NumDevicesInCluster)
```

AST · строки 57–61

```
59 Объявляет — TSharedPtr<IAutomationReport> ReportToExecute = ReportRoot->GetNextReportToExecute(bOutAllTestsComplete, ClusterIndex, PassIndex, NumDevicesInCluster);
60 Возвращает ReportToExecute
```

<a id="sym-935591"></a>

## FAutomationReportManager::GetEnabledTestReports

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 63 · function

```
TArray<TSharedPtr<IAutomationReport>> FAutomationReportManager::GetEnabledTestReports()
```

AST · строки 63–68

```
65 Объявляет — TArray<TSharedPtr<IAutomationReport>> Reports;
66 Вызывает ReportRoot->GetEnabledTestReports(Reports)
67 Возвращает Reports
```

<a id="sym-935592"></a>

## FAutomationReportManager::EnsureReportExists

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 70 · function

```
TSharedPtr<IAutomationReport> FAutomationReportManager::EnsureReportExists(FAutomationTestInfo & TestInfo,const int32 ClusterIndex,const int32 NumPasses)
```

AST · строки 70–74

```
72 Объявляет — TSharedPtr<IAutomationReport> NewStatus = ReportRoot->EnsureReportExists (TestInfo, ClusterIndex, NumPasses);
73 Возвращает NewStatus
```

<a id="sym-935593"></a>

## FAutomationReportManager::SetFilter

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 77 · function

```
void FAutomationReportManager::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter)
```

Передаёт управление ReportRoot->SetFilter с аргументами  InFilter . Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ReportRoot->SetFilter( InFilter )
```

<a id="sym-935594"></a>

## FAutomationReportManager::GetFilteredReports

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 83 · function

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationReportManager::GetFilteredReports()
```

Возвращает результат ReportRoot->GetFilteredChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–86

```
85 Возвращает ReportRoot->GetFilteredChildren()
```

<a id="sym-935595"></a>

## FAutomationReportManager::SetVisibleTestsEnabled

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 89 · function

```
void FAutomationReportManager::SetVisibleTestsEnabled(const bool bEnabled)
```

Передаёт управление ReportRoot->SetEnabled с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает ReportRoot->SetEnabled(bEnabled)
```

<a id="sym-935596"></a>

## FAutomationReportManager::GetEnabledTestsNum

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 95 · function

```
int32 FAutomationReportManager::GetEnabledTestsNum() const
```

Возвращает результат ReportRoot->GetEnabledTestsNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает ReportRoot->GetEnabledTestsNum()
```

<a id="sym-935597"></a>

## FAutomationReportManager::GetEnabledTestNames

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 101 · function

```
void FAutomationReportManager::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames) const
```

AST · строки 101–104

```
103 Вызывает ReportRoot->GetEnabledTestNames(OutEnabledTestNames,FString())
```

<a id="sym-935598"></a>

## FAutomationReportManager::GetFilteredTestNames

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 106 · function

```
void FAutomationReportManager::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames) const
```

AST · строки 106–109

```
108 Вызывает ReportRoot->GetFilteredTestNames(OutFilteredTestNames, FString())
```

<a id="sym-935599"></a>

## FAutomationReportManager::SetEnabledTests

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 111 · function

```
void FAutomationReportManager::SetEnabledTests(const TArray<FString> & EnabledTests)
```

AST · строки 111–114

```
113 Вызывает ReportRoot->SetEnabledTests(EnabledTests,FString())
```

<a id="sym-935600"></a>

## FAutomationReportManager::ExportReport

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 117 · function

```
const bool FAutomationReportManager::ExportReport(uint32 FileExportTypeMask,const int32 NumDeviceClusters)
```

AST · строки 117–157

```
120 Объявляет — TArray<FString> ResultsLog = { ReportHeader };
123 Вызывает FindLeafReport(ReportRoot, NumDeviceClusters, ResultsLog, FileExportTypeMask)
126 Объявляет — bool ReportGenerated = false;
129 Если (ResultsLog.Num() > 1)
132   Объявляет — FString FileName = FString::Printf( TEXT( "Automation%s.csv" ), *FDateTime::Now().ToString() );
133   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::AutomationDir());
134   Объявляет — FString FullPath = FString::Printf( TEXT( "%s%s" ), *FileLocation, *FileName );
137   Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter( *FullPath );
139   Если (LogFile != NULL)
141     Цикл — for (int32 Index = 0; Index < ResultsLog.Num(); ++Index)
143       Объявляет — FString LogEntry = FString::Printf( TEXT( "%s" ), *ResultsLog[ Index ]) + LINE_TERMINATOR;
145       Вызывает LogFile->Serialize( TCHAR_TO_ANSI( *LogEntry ), LogEntry.Len() )
148     Вызывает LogFile->Close()
149     Операция — delete LogFile
152     Записывает в ReportGenerated значение true
156 Возвращает ReportGenerated
```

<a id="sym-935601"></a>

## FAutomationReportManager::AddResultReport

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 159 · function

```
void FAutomationReportManager::AddResultReport(TSharedPtr<IAutomationReport> InReport,const int32 NumDeviceClusters,TArray<FString> & ResultsLog,uint32 FileExportTypeMask)
```

AST · строки 159–253

```
161 Если (InReport->IsEnabled())
163   Цикл — for (int32 ClusterIndex = 0; ClusterIndex < NumDeviceClusters; ++ClusterIndex)
165     Объявляет — FAutomationTestResults TestResults = InReport->GetResults( ClusterIndex,CurrentTestPass );
168     Объявляет — bool AddReport = true;
169     Если ( !EFileExportType::IsSet( FileExportTypeMask, EFileExportType::FET_All ) && !EFileExportType::IsSet( FileExportTypeMask, EFileExportType::FET_Status ) )
171       Объявляет — uint32 ResultMask = 0;
173       Если (TestResults.GetErrorTotal() > 0)
175         Вызывает EFileExportType::SetFlag( ResultMask, EFileExportType::FET_Errors )
177       Если (TestResults.GetWarningTotal() > 0)
179         Вызывает EFileExportType::SetFlag( ResultMask, EFileExportType::FET_Warnings )
181       Если (TestResults.GetLogTotal())
183         Вызывает EFileExportType::SetFlag( ResultMask, EFileExportType::FET_Logs )
187       Если ( ( ResultMask & FileExportTypeMask ) == 0 )
189         Записывает в AddReport значение false
193     Если (AddReport)
196       Объявляет — float MinDuration;
197       Объявляет — float MaxDuration;
198       Объявляет — FString DurationString;
199       Если (InReport->GetDurationRange(MinDuration, MaxDuration ))
202         Если (MinDuration != MaxDuration)
204           Записывает в DurationString значение FString::Printf( TEXT( "%4.4fs - %4.4fs" ), MinDuration, MaxDuration )
206         Иначе
208           Записывает в DurationString значение FString::Printf( TEXT( "%4.4fs" ), MinDuration )
213       Объявляет — FString Status = AutomationStateToString(TestResults.State);
216       Объявляет — FString Info = FString::Printf( ReportLineFormatString, *InReport->GetGameInstanceName( ClusterIndex ), *FModuleManager::GetModuleChecked< IAutomationControllerModule >( "AutomationController" ).GetAutomationController()->GetDeviceTypeName( ClusterIndex ), *InReport->GetDisplayNameWithDecoration(), *DurationString, *Status );
223       Вызывает ResultsLog.Add( Info )
226       Перебор — for ( const FAutomationExecutionEntry& Entry : TestResults.GetEntries() )
228         Выбор ветви — switch (Entry.Event.Type )
230           Ветка EAutomationEventType::Info
231             Если ( EFileExportType::IsSet(FileExportTypeMask, EFileExportType::FET_All) || EFileExportType::IsSet(FileExportTypeMask, EFileExportType::FET_Logs) )
233               Вызывает ResultsLog.Add(ErrorReportLinePrefixText + Entry.ToString() + ErrorReportLineSufixText)
235             Выходит из ближайшего цикла или switch — break;
236           Ветка EAutomationEventType::Warning
237             Если ( EFileExportType::IsSet(FileExportTypeMask, EFileExportType::FET_All) || EFileExportType::IsSet(FileExportTypeMask, EFileExportType::FET_Warnings) )
239               Вызывает ResultsLog.Add(ErrorReportLinePrefixText + Entry.ToString() + ErrorReportLineSufixText)
241             Выходит из ближайшего цикла или switch — break;
242           Ветка EAutomationEventType::Error
243             Если ( EFileExportType::IsSet(FileExportTypeMask, EFileExportType::FET_All) || EFileExportType::IsSet(FileExportTypeMask, EFileExportType::FET_Errors) )
245               Вызывает ResultsLog.Add(ErrorReportLinePrefixText + Entry.ToString() + ErrorReportLineSufixText)
247             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-935602"></a>

## FAutomationReportManager::FindLeafReport

Source/Developer/AutomationController/Private/AutomationReportManager.cpp, строка 256 · function

```
void FAutomationReportManager::FindLeafReport(TSharedPtr<IAutomationReport> InReport,const int32 NumDeviceClusters,TArray<FString> & ResultsLog,uint32 FileExportTypeMask)
```

AST · строки 256–273

```
258 Объявляет — TArray< TSharedPtr< IAutomationReport > >& ChildReports = InReport->GetFilteredChildren();
261 Если (ChildReports.Num() == 0)
263   Вызывает AddResultReport( InReport, NumDeviceClusters, ResultsLog, FileExportTypeMask )
265 Иначе
268   Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildReports.Num(); ++ChildIndex)
270     Вызывает FindLeafReport( ChildReports[ ChildIndex ], NumDeviceClusters, ResultsLog, FileExportTypeMask )
```

<a id="sym-935603"></a>

## FAutomationReportManager::FAutomationReportManager

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 15 · prototype

```
FAutomationReportManager::FAutomationReportManager()
```

[Разбор связанной реализации](symbols-0936.md#sym-935585)

Комментарий исходника

```
default constructor
```

<a id="sym-935604"></a>

## FAutomationReportManager::Empty

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 18 · prototype

```
void FAutomationReportManager::Empty()
```

[Разбор связанной реализации](symbols-0936.md#sym-935586)

Комментарий исходника

```
Clears out all reports
```

<a id="sym-935605"></a>

## FAutomationReportManager::ClustersUpdated

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 21 · prototype

```
void FAutomationReportManager::ClustersUpdated(const int32 NumClusters)
```

[Разбор связанной реализации](symbols-0936.md#sym-935587)

Комментарий исходника

```
Updates the automation reports when the number of clusters changes
```

<a id="sym-935606"></a>

## FAutomationReportManager::ResetForExecution

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 27 · prototype

```
void FAutomationReportManager::ResetForExecution(const int32 NumTestPasses)
```

[Разбор связанной реализации](symbols-0936.md#sym-935588)

Комментарий исходника

```
Resets for the next run of tests 
@param NumTestPasses The number of test results to store
```

<a id="sym-935607"></a>

## FAutomationReportManager::StopRunningTests

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 30 · prototype

```
void FAutomationReportManager::StopRunningTests()
```

[Разбор связанной реализации](symbols-0936.md#sym-935589)

Комментарий исходника

```
Stops all tests from running
```

<a id="sym-935608"></a>

## FAutomationReportManager::GetNextReportToExecute

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 40 · prototype

```
TSharedPtr<IAutomationReport> FAutomationReportManager::GetNextReportToExecute(bool & bOutAllTestsComplete,const int32 ClusterIndex,const int32 PassIndex,const int32 NumDevicesInCluster)
```

[Разбор связанной реализации](symbols-0936.md#sym-935590)

Комментарий исходника

```
Searches for the next test to execute.

@param bOutAllTestsComplete Returns True if all tests for this device cluster have been completed.
@param ClusterIndex Index of the platform reporting the results of this test.  See AutomationDeviceClusterManager.
@param PassIndex Index of the current test pass we are on.
@param NumDevicesInCluster The number of devices which are available in this cluster.
```

<a id="sym-935609"></a>

## FAutomationReportManager::GetEnabledTestReports

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 47 · prototype

```
TArray<TSharedPtr<IAutomationReport>> FAutomationReportManager::GetEnabledTestReports()
```

[Разбор связанной реализации](symbols-0936.md#sym-935591)

Комментарий исходника

```
Returns all the enabled test reports.

@return an array of all reports
```

<a id="sym-935610"></a>

## FAutomationReportManager::EnsureReportExists

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 57 · prototype

```
TSharedPtr<IAutomationReport> FAutomationReportManager::EnsureReportExists(FAutomationTestInfo & TestInfo,const int32 ClusterIndex,const int32 NumPasses)
```

[Разбор связанной реализации](symbols-0936.md#sym-935592)

Комментарий исходника

```
Ensures the nested tree exists ("blueprint.test.all") would have 3 levels other than the root.

@param TestInfo Structure containing the test info.
@param ClusterIndex Index of the platform reporting the results of this test.  See AutomationDeviceClusterManager.
@param NumPasses The number of test passes to create reports for.
@return The automation report.
```

<a id="sym-935611"></a>

## FAutomationReportManager::SetFilter

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 60 · prototype

```
void FAutomationReportManager::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter)
```

[Разбор связанной реализации](symbols-0936.md#sym-935593)

Комментарий исходника

```
Filters the visible tests based on name, status, speed.
```

<a id="sym-935612"></a>

## FAutomationReportManager::GetFilteredReports

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 63 · prototype

```
TArray<TSharedPtr<IAutomationReport>> & FAutomationReportManager::GetFilteredReports()
```

[Разбор связанной реализации](symbols-0936.md#sym-935594)

Комментарий исходника

```
gets array of filtered tests to display in the UI.
```

<a id="sym-935613"></a>

## FAutomationReportManager::SetVisibleTestsEnabled

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 66 · prototype

```
void FAutomationReportManager::SetVisibleTestsEnabled(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0936.md#sym-935595)

Комментарий исходника

```
Sets whether all visible tests are enabled or not.
```

<a id="sym-935614"></a>

## FAutomationReportManager::GetEnabledTestsNum

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 69 · prototype

```
int32 FAutomationReportManager::GetEnabledTestsNum() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935596)

Комментарий исходника

```
Returns number of tests that will be run.
```

<a id="sym-935615"></a>

## FAutomationReportManager::GetEnabledTestNames

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 72 · prototype

```
void FAutomationReportManager::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935597)

Комментарий исходника

```
Gets the names of enabled tests.
```

<a id="sym-935616"></a>

## FAutomationReportManager::GetFilteredTestNames

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 75 · prototype

```
void FAutomationReportManager::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935598)

Комментарий исходника

```
Gets the names of filtered tests.
```

<a id="sym-935617"></a>

## FAutomationReportManager::SetEnabledTests

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 78 · prototype

```
void FAutomationReportManager::SetEnabledTests(const TArray<FString> & EnabledTests)
```

[Разбор связанной реализации](symbols-0936.md#sym-935599)

Комментарий исходника

```
Sets the enabled tests based off the passed list of enabled tests.
```

<a id="sym-935618"></a>

## FAutomationReportManager::SetCurrentTestPass

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 81 · function

```
void FAutomationReportManager::SetCurrentTestPass(int32 PassIndex)
```

Выполняет присваивание CurrentTestPass из PassIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в CurrentTestPass значение PassIndex
```

<a id="sym-935619"></a>

## FAutomationReportManager::ExportReport

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 89 · prototype

```
const bool FAutomationReportManager::ExportReport(uint32 FileExportTypeMask,const int32 NumDeviceClusters)
```

[Разбор связанной реализации](symbols-0936.md#sym-935600)

Комментарий исходника

```
Export the automation report.

@param FileExportTypeMask The file export mask - errors, warning etc.
@param NumDeviceClusters The number of devices in a cluster.
```

<a id="sym-935620"></a>

## FAutomationReportManager::AddResultReport

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 101 · prototype

```
void FAutomationReportManager::AddResultReport(TSharedPtr<IAutomationReport> InReport,const int32 NumDeviceClusters,TArray<FString> & ResultsLog,uint32 FileExportTypeMask)
```

[Разбор связанной реализации](symbols-0936.md#sym-935601)

Комментарий исходника

```
Used in report generation to find leaf reports.

@param InReport The report to add.
@param NumDeviceClusters - The number of devices in a cluster.
@param ResultsLog - Message log to store the test results.
@param FileExportTypeMask - The file export mask - errors, warning etc.
```

<a id="sym-935621"></a>

## FAutomationReportManager::FindLeafReport

Source/Developer/AutomationController/Private/AutomationReportManager.h, строка 111 · prototype

```
void FAutomationReportManager::FindLeafReport(TSharedPtr<IAutomationReport> InReport,const int32 NumDeviceClusters,TArray<FString> & ResultsLog,uint32 FileExportTypeMask)
```

[Разбор связанной реализации](symbols-0936.md#sym-935602)

Комментарий исходника

```
Used in report generation to find leaf reports.

@param InReport The parent report.
@param NumDeviceClusters The number of devices in a cluster.
@param ResultsLog Message log to store the test results.
@param FileExportTypeMask The file export mask - errors, warning etc.
```

<a id="sym-935622"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationTelemetry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-935623"></a>

## CreateDirectoryRecursively

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 18 · function

```
bool CreateDirectoryRecursively(const FString & FilePath)
```

AST · строки 18–43

```
20 Объявляет — FString DirectoryPath = FPaths::GetPath(FilePath);
21 Если (FPaths::IsDrive(DirectoryPath))
23   Возвращает true
26 Объявляет — IFileManager& GFileManager = IFileManager::Get();
27 Если (!GFileManager.DirectoryExists(*DirectoryPath))
29   Если (!CreateDirectoryRecursively(DirectoryPath))
31     Возвращает false
34   Вызывает GFileManager.MakeDirectory(*DirectoryPath)
35   Если (!GFileManager.DirectoryExists(*DirectoryPath))
38     Возвращает false
42 Возвращает true
```

<a id="sym-935624"></a>

## SaveStringToNewFile

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 45 · function

```
bool SaveStringToNewFile(const FString & FilePath,FString & SaveText)
```

AST · строки 45–53

```
47 Если (!CreateDirectoryRecursively(FilePath))
49   Возвращает false
52 Возвращает FFileHelper::SaveStringToFile(*SaveText, *FilePath)
```

<a id="sym-935625"></a>

## FAutomationTelemetry::ToColumnValue

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 55 · function

```
FString FAutomationTelemetry::ToColumnValue(uint8 Index,const FAutomationWorkerTelemetryData & Data,const FAutomationWorkerTelemetryItem & Item)
```

AST · строки 55–83

```
57 Выбор ветви — switch (Index)
59   Ветка Columns::Configuration
60     Возвращает Data.Configuration
62   Ветка Columns::Platform
63     Возвращает Data.Platform
65   Ветка Columns::DateTime
66     Возвращает FDateTime::Now().ToString()
68   Ветка Columns::TestName
69     Возвращает Data.TestName
71   Ветка Columns::Context
72     Возвращает Item.Context
74   Ветка Columns::DataPoint
75     Возвращает Item.DataPoint
77   Ветка Columns::Measurement
78     Возвращает FString::SanitizeFloat(Item.Measurement)
80   Ветка default
81     Возвращает TEXT("NULL")
```

<a id="sym-935626"></a>

## FAutomationTelemetry::Initialize

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 85 · function

```
void FAutomationTelemetry::Initialize()
```

AST · строки 85–115

```
88 Объявляет — const UAutomationControllerSettings* Settings = GetDefault<UAutomationControllerSettings>();
89 Записывает в bResetTelemetryStorageOnNewSession значение Settings->bResetTelemetryStorageOnNewSession
91 Объявляет — FString TelemetryDirectoryFromSettings;
92 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TelemetryDirectory="), TelemetryDirectoryFromSettings, false)
93 Если (TelemetryDirectoryFromSettings.IsEmpty())
95   Записывает в TelemetryDirectoryFromSettings значение Settings->TelemetryDirectory
98 Если (TelemetryDirectoryFromSettings.IsEmpty())
100   Записывает в TelemetryDirectory значение FPaths::AutomationDir() + TEXT("Telemetry")
102 Иначе
104   Если (FPaths::IsRelative(TelemetryDirectoryFromSettings))
106     Записывает в TelemetryDirectory значение FPaths::AutomationDir() + TelemetryDirectoryFromSettings
108   Иначе
110     Записывает в TelemetryDirectory значение TelemetryDirectoryFromSettings
114 Записывает в bIsInitialized значение true
```

<a id="sym-935627"></a>

## FAutomationTelemetry::IsInitialized

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 117 · function

```
bool FAutomationTelemetry::IsInitialized()
```

AST · строки 117–120

```
119 Возвращает bIsInitialized
```

<a id="sym-935628"></a>

## FAutomationTelemetry::GetStorageFilePath

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 122 · function

```
FString FAutomationTelemetry::GetStorageFilePath(const FString & StorageName)
```

AST · строки 122–125

```
124 Возвращает FPaths::SetExtension(TelemetryDirectory / (StorageName.IsEmpty()? TEXT("general") : StorageName), "csv")
```

<a id="sym-935629"></a>

## FAutomationTelemetry::InitiateStorage

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 127 · function

```
bool FAutomationTelemetry::InitiateStorage(const FString & StorageFilePath)
```

AST · строки 127–149

```
129 Если (bResetTelemetryStorageOnNewSession || !FPaths::FileExists(StorageFilePath))
131   Объявляет — FString Header;
132   Цикл — for (uint8 i = 0; i < Columns::Count; i++)
134     Обновляет Header операцией += с ToColumnName(i)
135     Если (i < Columns::Count - 1)
137       Обновляет Header операцией += с TEXT(",")
140   Обновляет Header операцией += с LINE_TERMINATOR
142   Если (!SaveStringToNewFile(StorageFilePath, Header))
144     Возвращает false
148 Возвращает true
```

<a id="sym-935630"></a>

## FAutomationTelemetry::HandleAddTelemetry

Source/Developer/AutomationController/Private/AutomationTelemetry.cpp, строка 151 · function

```
void FAutomationTelemetry::HandleAddTelemetry(const FAutomationWorkerTelemetryData & Data)
```

AST · строки 151–185

```
153 Если (!IsInitialized())
155   Вызывает Initialize()
158 Вызывает UE_LOGF(LogAutomationTelemetry, Verbose, "Received request for %ls", *Data.TestName)
160 Объявляет — FString StorageFilePath = GetStorageFilePath(Data.Storage);
161 Если (!InitiateStorage(StorageFilePath))
163   Вызывает UE_LOGF(LogAutomationTelemetry, Error, "Could not create Telemetry file '%ls'", *StorageFilePath)
164   Завершает вызов без значения
167 Объявляет — FString Row;
168 Перебор — for (const FAutomationWorkerTelemetryItem& Item : Data.Items)
170   Цикл — for (uint8 i = 0; i < Columns::Count; i++)
172     Обновляет Row операцией += с ToColumnValue(i, Data, Item)
173     Если (i < Columns::Count - 1)
175       Обновляет Row операцией += с TEXT(",")
178   Обновляет Row операцией += с LINE_TERMINATOR
181 Если (!FFileHelper::SaveStringToFile(*Row, *StorageFilePath, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), FILEWRITE_Append))
183   Вызывает UE_LOGF(LogAutomationTelemetry, Error, "Could not write in Telemetry file '%ls'", *StorageFilePath)
```

<a id="sym-935631"></a>

## FAutomationTelemetry::Initialize

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 17 · prototype

```
void FAutomationTelemetry::Initialize()
```

[Разбор связанной реализации](symbols-0936.md#sym-935626)

Комментарий исходника

```
Called to initialize the singleton.
```

<a id="sym-935632"></a>

## FAutomationTelemetry::IsInitialized

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 20 · prototype

```
bool FAutomationTelemetry::IsInitialized()
```

[Разбор связанной реализации](symbols-0936.md#sym-935627)

Комментарий исходника

```
Helper to check if the Analytics provider is Initialized
```

<a id="sym-935633"></a>

## FAutomationTelemetry::HandleAddTelemetry

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 25 · prototype

```
void FAutomationTelemetry::HandleAddTelemetry(const FAutomationWorkerTelemetryData & Data)
```

[Разбор связанной реализации](symbols-0936.md#sym-935630)

Комментарий исходника

```
Handle adding telemetry data to output
```

<a id="sym-935634"></a>

## FAutomationTelemetry::ToColumnName

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 46 · function

```
FString FAutomationTelemetry::ToColumnName(uint8 Index)
```

AST · строки 46–74

```
48 Выбор ветви — switch (Index)
50   Ветка Columns::Configuration
51     Возвращает TEXT("Configuration")
53   Ветка Columns::Platform
54     Возвращает TEXT("Platform")
56   Ветка Columns::DateTime
57     Возвращает TEXT("DateTime")
59   Ветка Columns::TestName
60     Возвращает TEXT("TestName")
62   Ветка Columns::Context
63     Возвращает TEXT("Context")
65   Ветка Columns::DataPoint
66     Возвращает TEXT("DataPoint")
68   Ветка Columns::Measurement
69     Возвращает TEXT("Measurement")
71   Ветка default
72     Возвращает TEXT("Unknown")
```

<a id="sym-935635"></a>

## FAutomationTelemetry::ToColumnValue

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 76 · prototype

```
FString FAutomationTelemetry::ToColumnValue(uint8 Index,const FAutomationWorkerTelemetryData & Data,const FAutomationWorkerTelemetryItem & Item)
```

[Разбор связанной реализации](symbols-0936.md#sym-935625)

<a id="sym-935636"></a>

## FAutomationTelemetry::InitiateStorage

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 79 · prototype

```
bool FAutomationTelemetry::InitiateStorage(const FString & StorageName)
```

[Разбор связанной реализации](symbols-0936.md#sym-935629)

Комментарий исходника

```
Initiate telemetry storage csv file
```

<a id="sym-935637"></a>

## FAutomationTelemetry::GetStorageFilePath

Source/Developer/AutomationController/Private/AutomationTelemetry.h, строка 82 · prototype

```
FString FAutomationTelemetry::GetStorageFilePath(const FString & StorageName)
```

[Разбор связанной реализации](symbols-0936.md#sym-935628)

Комментарий исходника

```
Get telemetry storage file path using automation settings
```

<a id="sym-935638"></a>

## FAutomatedTestFilterBase::FAutomatedTestFilterBase

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 31 · function

```
FAutomatedTestFilterBase::FAutomatedTestFilterBase(FString InContains,bool InMatchFromStart=false,bool InMatchFromEnd=false)
```

AST · строки 31–34

```
32 Инициализирует — : Contains(InContains), MatchFromStart(InMatchFromStart), MatchFromEnd(InMatchFromEnd)
33 Пустое тело функции.
```

<a id="sym-935639"></a>

## FAutomatedTestFilterBase::FAutomatedTestFilterBase

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 36 · function

```
FAutomatedTestFilterBase::FAutomatedTestFilterBase()
```

AST · строки 36–36

```
36 Инициализирует — : FAutomatedTestFilterBase(TEXT(""))
36 Пустое тело функции.
```

<a id="sym-935640"></a>

## FAutomatedTestFilterBase::~FAutomatedTestFilterBase

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 38 · prototype

```
FAutomatedTestFilterBase::~FAutomatedTestFilterBase()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935641"></a>

## FAutomatedTestFilterBase::PassesFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 52 · function

```
bool FAutomatedTestFilterBase::PassesFilter(const TSharedPtr<IAutomationReport> & InReport) const
```

AST · строки 52–74

```
54 Объявляет — bool bMeetsMatch = true;
56 Если (MatchFromStart || MatchFromEnd)
58   Если (MatchFromStart)
60     Записывает в bMeetsMatch значение InReport->GetFullTestPath().StartsWith(Contains)
63   Если (MatchFromEnd && bMeetsMatch)
65     Записывает в bMeetsMatch значение InReport->GetFullTestPath().EndsWith(Contains)
68 Иначе
70   Записывает в bMeetsMatch значение InReport->GetFullTestPath().Contains(Contains)
73 Возвращает bMeetsMatch
```

<a id="sym-935642"></a>

## FAutomatedTestTagFilter::FAutomatedTestTagFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 92 · function

```
FAutomatedTestTagFilter::FAutomatedTestTagFilter(const FString & InContains)
```

AST · строки 92–104

```
94 Объявляет — FString FilterString = InContains.TrimStartAndEnd();
95 Если (FilterString.IsEmpty())
97   Записывает в TagFilter значение nullptr
99 Иначе
101   Записывает в TagFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
102   Вызывает TagFilter->SetFilterText(FText::FromString(FilterString))
```

<a id="sym-935643"></a>

## FAutomatedTestTagFilter::~FAutomatedTestTagFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 106 · prototype

```
FAutomatedTestTagFilter::~FAutomatedTestTagFilter()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935644"></a>

## FAutomatedTestTagFilter::FAutomatedTestTagFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 108 · function

```
FAutomatedTestTagFilter::FAutomatedTestTagFilter()
```

AST · строки 108–108

```
108 Инициализирует — : FAutomatedTestTagFilter(TEXT(""))
108 Пустое тело функции.
```

<a id="sym-935645"></a>

## FAutomatedTestTagFilter::PassesFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 110 · function

```
bool FAutomatedTestTagFilter::PassesFilter(const TSharedPtr<IAutomationReport> & InReport) const
```

AST · строки 110–120

```
112 Если (TagFilter)
114   Возвращает TagFilter->TestTextFilter(FBasicStringFilterExpressionContext(InReport->GetTags()))
116 Иначе
118   Возвращает true
```

<a id="sym-935646"></a>

## FAutomatedTestFilter::FAutomatedTestFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 137 · function

```
FAutomatedTestFilter::FAutomatedTestFilter(FString InContains,bool InMatchFromStart=false,bool InMatchFromEnd=false)
```

AST · строки 137–140

```
138 Инициализирует — : FAutomatedTestFilterBase(InContains, InMatchFromStart, InMatchFromEnd)
139 Пустое тело функции.
```

<a id="sym-935647"></a>

## FAutomatedTestFilter::FAutomatedTestFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 142 · function

```
FAutomatedTestFilter::FAutomatedTestFilter()
```

AST · строки 142–142

```
142 Инициализирует — : FAutomatedTestFilter(TEXT(""))
142 Пустое тело функции.
```

<a id="sym-935648"></a>

## FAutomatedTestFilter::PassesFilter

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 152 · function

```
bool FAutomatedTestFilter::PassesFilter(const TSharedPtr<IAutomationReport> & InReport) const
```

AST · строки 152–182

```
154 Объявляет — bool bMeetsMatch = Super::PassesFilter(InReport);
156 Если (bMeetsMatch && !Exclude.IsEmpty())
159   Перебор — for (const FAutomatedTestFilterBase& Filter : Exclude)
161     Если (Filter.PassesFilter(InReport))
163       Возвращает false
169 Если (bMeetsMatch && !Tags.IsEmpty())
171   Перебор — for (const FAutomatedTestTagFilter& Filter : Tags)
173     Если (Filter.PassesFilter(InReport))
175       Возвращает true
178   Записывает в bMeetsMatch значение false
181 Возвращает bMeetsMatch
```

<a id="sym-935649"></a>

## UAutomationControllerSettings::PostInitProperties

Source/Developer/AutomationController/Public/AutomationControllerSettings.h, строка 272 · prototype

```
UE_API void UAutomationControllerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0936.md#sym-935414)

<a id="sym-935650"></a>

## FAutomationFilter::FAutomationFilter

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 15 · function

```
FAutomationFilter::FAutomationFilter()
```

AST · строки 15–20

```
16 Инициализирует — : OnlySmokeTests( false ) , ShowErrors( false ) , ShowWarnings( false ) , OnlyExcludedTests ( false )
20 Пустое тело функции.
```

<a id="sym-935651"></a>

## FAutomationFilter::SetShowWarnings

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 30 · function

```
void FAutomationFilter::SetShowWarnings(const bool InShowWarnings)
```

Выполняет присваивание ShowWarnings из InShowWarnings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в ShowWarnings значение InShowWarnings
```

<a id="sym-935652"></a>

## FAutomationFilter::ShouldShowWarnings

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 41 · function

```
const bool FAutomationFilter::ShouldShowWarnings() const
```

AST · строки 41–44

```
43 Возвращает ShowWarnings
```

<a id="sym-935653"></a>

## FAutomationFilter::SetShowErrors

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 52 · function

```
void FAutomationFilter::SetShowErrors(const bool InShowErrors)
```

Выполняет присваивание ShowErrors из InShowErrors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в ShowErrors значение InShowErrors
```

<a id="sym-935654"></a>

## FAutomationFilter::ShouldShowErrors

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 63 · function

```
const bool FAutomationFilter::ShouldShowErrors() const
```

AST · строки 63–66

```
65 Возвращает ShowErrors
```

<a id="sym-935655"></a>

## FAutomationFilter::SetOnlyShowSmokeTests

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 73 · function

```
void FAutomationFilter::SetOnlyShowSmokeTests(const bool InOnlySmokeTests)
```

Выполняет присваивание OnlySmokeTests из InOnlySmokeTests. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в OnlySmokeTests значение InOnlySmokeTests
```

<a id="sym-935656"></a>

## FAutomationFilter::OnlyShowSmokeTests

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 84 · function

```
const bool FAutomationFilter::OnlyShowSmokeTests() const
```

AST · строки 84–87

```
86 Возвращает OnlySmokeTests
```

<a id="sym-935657"></a>

## FAutomationFilter::ShouldShowOnlyExcludedTests

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 95 · function

```
const bool FAutomationFilter::ShouldShowOnlyExcludedTests() const
```

AST · строки 95–98

```
97 Возвращает OnlyExcludedTests
```

<a id="sym-935658"></a>

## FAutomationFilter::SetShowOnlyExcludedTests

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 105 · function

```
void FAutomationFilter::SetShowOnlyExcludedTests(const bool InOnlyExcludedTests)
```

Выполняет присваивание OnlyExcludedTests из InOnlyExcludedTests. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в OnlyExcludedTests значение InOnlyExcludedTests
```

<a id="sym-935659"></a>

## FAutomationFilter::DECLARE_DERIVED_EVENT

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 114 · prototype

```
FAutomationFilter::DECLARE_DERIVED_EVENT(FAutomationFilter,IFilter<const TSharedPtr<class IAutomationReport> &>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-935660"></a>

## FAutomationFilter::OnChanged

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 115 · function

```
FChangedEvent & FAutomationFilter::OnChanged()
```

Границы Ctags · строки 115–115

```
115 Возвращает ChangedEvent
```

<a id="sym-935661"></a>

## FAutomationFilter::PassesFilter

Source/Developer/AutomationController/Public/AutomationFilter.h, строка 117 · function

```
bool FAutomationFilter::PassesFilter(const TSharedPtr<IAutomationReport> & InReport) const
```

AST · строки 117–158

```
119 Объявляет — bool FilterPassed = true;
121 Если (OnlySmokeTests)
124   Если (!InReport->IsSmokeTest())
126     Возвращает false
129   Если (InReport->GetTotalNumChildren())
131     Возвращает false
135 Если (OnlyExcludedTests)
137   Если (!InReport->IsToBeSkipped())
139     Возвращает false
143 Если (ShowWarnings && ShowErrors)
145   Записывает в FilterPassed значение InReport->HasWarnings() || InReport->HasErrors()
147 Иначе
147   Если (!ShowWarnings && ShowErrors)
149     Записывает в FilterPassed значение InReport->HasErrors()
151   Иначе
151     Если (ShowWarnings && !ShowErrors)
154       Записывает в FilterPassed значение InReport->HasWarnings() && !InReport->HasErrors()
157 Возвращает FilterPassed
```

<a id="sym-935662"></a>

## FAutomationGroupFilter::FAutomationGroupFilter

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 16 · function

```
FAutomationGroupFilter::FAutomationGroupFilter()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-935663"></a>

## FAutomationGroupFilter::FAutomationGroupFilter

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 20 · function

```
FAutomationGroupFilter::FAutomationGroupFilter(const TArray<FAutomatedTestFilter> & InFilters)
```

AST · строки 20–22

```
21 Инициализирует — : Filters(InFilters)
22 Пустое тело функции.
```

<a id="sym-935664"></a>

## FAutomationGroupFilter::FAutomationGroupFilter

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 25 · function

```
FAutomationGroupFilter::FAutomationGroupFilter(const FAutomatedTestFilter & InFilter)
```

Передаёт управление Filters.Add с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Filters.Add(InFilter)
```

<a id="sym-935665"></a>

## FAutomationGroupFilter::SetFilters

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 37 · function

```
void FAutomationGroupFilter::SetFilters(const TArray<FAutomatedTestFilter> & InFilters)
```

AST · строки 37–41

```
39 Записывает в Filters значение InFilters
40 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-935666"></a>

## FAutomationGroupFilter::SetTagFilter

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 49 · function

```
void FAutomationGroupFilter::SetTagFilter(const TArray<FAutomatedTestTagFilter> & InFilters)
```

AST · строки 49–53

```
51 Записывает в TagFilters значение InFilters
52 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-935667"></a>

## FAutomationGroupFilter::DECLARE_DERIVED_EVENT

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 58 · prototype

```
FAutomationGroupFilter::DECLARE_DERIVED_EVENT(FAutomationGroupFilter,IFilter<const TSharedPtr<class IAutomationReport> &>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-935668"></a>

## FAutomationGroupFilter::OnChanged

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 59 · function

```
FChangedEvent & FAutomationGroupFilter::OnChanged()
```

Границы Ctags · строки 59–59

```
59 Возвращает ChangedEvent
```

<a id="sym-935669"></a>

## FAutomationGroupFilter::PassesFilter

Source/Developer/AutomationController/Public/AutomationGroupFilter.h, строка 61 · function

```
bool FAutomationGroupFilter::PassesFilter(const TSharedPtr<IAutomationReport> & InReport) const
```

AST · строки 61–86

```
64 Объявляет — bool NameFilterPassing = Filters.IsEmpty();
65 Объявляет — bool TagFilterPassing = TagFilters.IsEmpty();
67 Перебор — for (const FAutomatedTestFilter& NameFilter: Filters)
69   Если (NameFilter.PassesFilter(InReport))
71     Записывает в NameFilterPassing значение true
72     Выходит из ближайшего цикла или switch — break;
76 Перебор — for (const FAutomatedTestTagFilter& TagFilter : TagFilters)
78   Если (TagFilter.PassesFilter(InReport))
80     Записывает в TagFilterPassing значение true
81     Выходит из ближайшего цикла или switch — break;
85 Возвращает NameFilterPassing && TagFilterPassing
```

<a id="sym-935670"></a>

## EFileExportType::IsSet

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 55 · function

```
bool EFileExportType::IsSet(const uint32 & InMask,const EFileExportType::Type InFlag)
```

AST · строки 55–62

```
57 Если ( InMask & ( 1<<(uint32)InFlag ) )
59   Возвращает true
61 Возвращает false
```

<a id="sym-935671"></a>

## EFileExportType::RemoveFlag

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 70 · function

```
void EFileExportType::RemoveFlag(uint32 & InMask,const EFileExportType::Type InFlag)
```

AST · строки 70–73

```
72 Обновляет InMask операцией &= с ~( 1<<(uint32)InFlag )
```

<a id="sym-935672"></a>

## EFileExportType::SetFlag

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 81 · function

```
void EFileExportType::SetFlag(uint32 & InMask,const EFileExportType::Type InFlag)
```

AST · строки 81–84

```
83 Обновляет InMask операцией |= с ( 1<<(uint32)InFlag )
```

<a id="sym-935673"></a>

## EAutomationDeviceGroupTypes::ToName

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 104 · function

```
FText EAutomationDeviceGroupTypes::ToName(const Type DeviceGroupType)
```

AST · строки 104–119

```
106 Выбор ветви — switch( DeviceGroupType )
108   Ветка MachineName
108     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_MachineName", "Machine Name")
109   Ветка Platform
109     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_Platform", "Platform")
110   Ветка OSVersion
110     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_OSVersion", "OS Version")
111   Ветка Model
111     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_Model", "Model")
112   Ветка GPU
112     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_GPU", "GPU")
113   Ветка CPUModel
113     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_CPUModel", "CPU Model")
114   Ветка RamInGB
114     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_RAM", "RAM in GB")
115   Ветка RenderMode
115     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_RenderMode", "Render Mode")
117   Ветка default
117     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_InvalidOrMax", "InvalidOrMax")
```

<a id="sym-935674"></a>

## EAutomationDeviceGroupTypes::ToDescription

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 121 · function

```
FText EAutomationDeviceGroupTypes::ToDescription(const Type DeviceGroupType)
```

AST · строки 121–136

```
123 Выбор ветви — switch( DeviceGroupType )
125   Ветка MachineName
125     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_MachineName", "Group devices based off their machine name")
126   Ветка Platform
126     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_Platform", "Group devices based off their platform")
127   Ветка OSVersion
127     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_OSVersion", "Group devices based off their OS version")
128   Ветка Model
128     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_Model", "Group devices based off their device model")
129   Ветка GPU
129     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_GPU", "Group devices based off their GPU")
130   Ветка CPUModel
130     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_CPUModel", "Group devices based off their CPU model")
131   Ветка RamInGB
131     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_RAM", "Group devices based off memory (in GB)")
132   Ветка RenderMode
132     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroupTip_RenderMode", "Group devices based off the current render mode")
134   Ветка default
134     Возвращает NSLOCTEXT("AutomationTest", "AutomationDeviceGroup_InvalidOrMax", "InvalidOrMax")
```

<a id="sym-935675"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 141 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAutomationControllerReset)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutomationControllerReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-935676"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 144 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAutomationControllerTestsRefreshed)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutomationControllerTestsRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-935677"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 147 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAutomationControllerManagerTestsAvailable,EAutomationControllerModuleState::Type)
```

Явное объявление · строки 147–147

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutomationControllerManagerTestsAvailable,EAutomationControllerModuleState::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-935678"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 150 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAutomationControllerManagerShutdown)
```

Явное объявление · строки 150–150

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutomationControllerManagerShutdown). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-935679"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 153 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAutomationControllerTestsComplete)
```

Явное объявление · строки 153–153

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutomationControllerTestsComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-935680"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 156 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAutomationControllerReportGenerated,const FString &)
```

Явное объявление · строки 156–156

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutomationControllerReportGenerated,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-935681"></a>

## IAutomationControllerManager::RequestAvailableWorkers

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 171 · prototype

```
void IAutomationControllerManager::RequestAvailableWorkers(const FGuid & InSessionId)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935682"></a>

## IAutomationControllerManager::IsReadyForTests

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 177 · prototype

```
bool IAutomationControllerManager::IsReadyForTests()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935683"></a>

## IAutomationControllerManager::RequestTests

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 180 · prototype

```
void IAutomationControllerManager::RequestTests()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935684"></a>

## IAutomationControllerManager::RunTests

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 187 · prototype

```
void IAutomationControllerManager::RunTests(const bool bIsLocalSession=false)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935685"></a>

## IAutomationControllerManager::StopTests

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 190 · prototype

```
void IAutomationControllerManager::StopTests()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935686"></a>

## IAutomationControllerManager::Init

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 193 · prototype

```
void IAutomationControllerManager::Init()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935687"></a>

## IAutomationControllerManager::RequestLoadAsset

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 200 · prototype

```
void IAutomationControllerManager::RequestLoadAsset(const FString & InAssetName)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935688"></a>

## IAutomationControllerManager::Tick

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 203 · prototype

```
void IAutomationControllerManager::Tick()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935689"></a>

## IAutomationControllerManager::SetNumPasses

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 210 · prototype

```
void IAutomationControllerManager::SetNumPasses(const int32 InNumPasses)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935690"></a>

## IAutomationControllerManager::GetNumPasses

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 217 · prototype

```
int32 IAutomationControllerManager::GetNumPasses()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935691"></a>

## IAutomationControllerManager::IsSendAnalytics

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 222 · prototype

```
bool IAutomationControllerManager::IsSendAnalytics() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935692"></a>

## IAutomationControllerManager::SetSendAnalytics

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 227 · prototype

```
void IAutomationControllerManager::SetSendAnalytics(const bool bNewValue)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935693"></a>

## IAutomationControllerManager::KeepPIEOpen

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 232 · prototype

```
bool IAutomationControllerManager::KeepPIEOpen() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935694"></a>

## IAutomationControllerManager::SetKeepPIEOpen

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 237 · prototype

```
void IAutomationControllerManager::SetKeepPIEOpen(const bool bNewValue)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935695"></a>

## IAutomationControllerManager::SetFilter

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 242 · prototype

```
void IAutomationControllerManager::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935696"></a>

## IAutomationControllerManager::GetFilteredReports

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 247 · prototype

```
TArray<TSharedPtr<IAutomationReport>> & IAutomationControllerManager::GetFilteredReports()
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935697"></a>

## IAutomationControllerManager::GetEnabledReports

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 252 · prototype

```
TArray<TSharedPtr<IAutomationReport>> IAutomationControllerManager::GetEnabledReports()
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935698"></a>

## IAutomationControllerManager::GetNumDeviceClusters

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 257 · prototype

```
int32 IAutomationControllerManager::GetNumDeviceClusters() const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935699"></a>

## IAutomationControllerManager::GetNumDevicesInCluster

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 262 · prototype

```
int32 IAutomationControllerManager::GetNumDevicesInCluster(const int32 ClusterIndex) const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935700"></a>

## IAutomationControllerManager::GetClusterGroupName

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 267 · prototype

```
FString IAutomationControllerManager::GetClusterGroupName(const int32 ClusterIndex) const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935701"></a>

## IAutomationControllerManager::GetDeviceTypeName

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 272 · prototype

```
FString IAutomationControllerManager::GetDeviceTypeName(const int32 ClusterIndex) const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935702"></a>

## IAutomationControllerManager::GetGameInstanceId

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 281 · prototype

```
FGuid IAutomationControllerManager::GetGameInstanceId(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935703"></a>

## IAutomationControllerManager::GetGameInstanceName

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 289 · prototype

```
FString IAutomationControllerManager::GetGameInstanceName(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935704"></a>

## IAutomationControllerManager::GetDeviceName

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 297 · prototype

```
FString IAutomationControllerManager::GetDeviceName(const int32 ClusterIndex,const int32 DeviceIndex) const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935705"></a>

## IAutomationControllerManager::SetVisibleTestsEnabled

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 302 · prototype

```
void IAutomationControllerManager::SetVisibleTestsEnabled(const bool bEnabled)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935706"></a>

## IAutomationControllerManager::GetEnabledTestsNum

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 307 · prototype

```
int32 IAutomationControllerManager::GetEnabledTestsNum() const
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935707"></a>

## IAutomationControllerManager::GetEnabledTestNames

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 314 · prototype

```
void IAutomationControllerManager::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935708"></a>

## IAutomationControllerManager::GetFilteredTestNames

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 321 · prototype

```
void IAutomationControllerManager::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames) const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935709"></a>

## IAutomationControllerManager::SetEnabledTests

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 328 · prototype

```
void IAutomationControllerManager::SetEnabledTests(const TArray<FString> & EnabledTests)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935710"></a>

## IAutomationControllerManager::GetTestState

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 335 · prototype

```
EAutomationControllerModuleState::Type IAutomationControllerManager::GetTestState() const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935711"></a>

## IAutomationControllerManager::SetDeveloperDirectoryIncluded

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 340 · prototype

```
void IAutomationControllerManager::SetDeveloperDirectoryIncluded(const bool bInDeveloperDirectoryIncluded)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935712"></a>

## IAutomationControllerManager::IsDeveloperDirectoryIncluded

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 345 · prototype

```
bool IAutomationControllerManager::IsDeveloperDirectoryIncluded(void) const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935713"></a>

## IAutomationControllerManager::SetRequestedTestFlags

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 350 · prototype

```
void IAutomationControllerManager::SetRequestedTestFlags(const EAutomationTestFlags InRequestedTestFlags)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935714"></a>

## IAutomationControllerManager::CheckTestResultsAvailable

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 357 · prototype

```
const bool IAutomationControllerManager::CheckTestResultsAvailable() const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935715"></a>

## IAutomationControllerManager::ReportsHaveErrors

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 364 · prototype

```
const bool IAutomationControllerManager::ReportsHaveErrors() const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935716"></a>

## IAutomationControllerManager::ReportsHaveWarnings

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 371 · prototype

```
const bool IAutomationControllerManager::ReportsHaveWarnings() const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935717"></a>

## IAutomationControllerManager::ReportsHaveLogs

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 378 · prototype

```
const bool IAutomationControllerManager::ReportsHaveLogs() const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935718"></a>

## IAutomationControllerManager::ClearAutomationReports

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 383 · prototype

```
void IAutomationControllerManager::ClearAutomationReports()
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935719"></a>

## IAutomationControllerManager::ExportReport

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 390 · prototype

```
const bool IAutomationControllerManager::ExportReport(uint32 FileExportTypeMask)
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935720"></a>

## IAutomationControllerManager::IsTestRunnable

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 398 · prototype

```
bool IAutomationControllerManager::IsTestRunnable(IAutomationReportPtr InReport) const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935721"></a>

## IAutomationControllerManager::RemoveCallbacks

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 401 · prototype

```
void IAutomationControllerManager::RemoveCallbacks()
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935722"></a>

## IAutomationControllerManager::Shutdown

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 404 · prototype

```
void IAutomationControllerManager::Shutdown()
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935723"></a>

## IAutomationControllerManager::Startup

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 407 · prototype

```
void IAutomationControllerManager::Startup()
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935724"></a>

## IAutomationControllerManager::IsDeviceGroupFlagSet

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 410 · prototype

```
bool IAutomationControllerManager::IsDeviceGroupFlagSet(EAutomationDeviceGroupTypes::Type InDeviceGroup) const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935725"></a>

## IAutomationControllerManager::ToggleDeviceGroupFlag

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 413 · prototype

```
void IAutomationControllerManager::ToggleDeviceGroupFlag(EAutomationDeviceGroupTypes::Type InDeviceGroup)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935726"></a>

## IAutomationControllerManager::UpdateDeviceGroups

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 416 · prototype

```
void IAutomationControllerManager::UpdateDeviceGroups()
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935727"></a>

## IAutomationControllerManager::GetReportOutputPath

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 418 · prototype

```
FString IAutomationControllerManager::GetReportOutputPath() const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935728"></a>

## IAutomationControllerManager::ResetAutomationTestTimeout

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 420 · prototype

```
void IAutomationControllerManager::ResetAutomationTestTimeout(const TCHAR * Reason)
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935729"></a>

## IAutomationControllerManager::OnShutdown

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 429 · prototype

```
FOnAutomationControllerManagerShutdown & IAutomationControllerManager::OnShutdown()
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935730"></a>

## IAutomationControllerManager::OnTestsAvailable

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 436 · prototype

```
FOnAutomationControllerManagerTestsAvailable & IAutomationControllerManager::OnTestsAvailable()
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935731"></a>

## IAutomationControllerManager::OnTestsRefreshed

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 443 · prototype

```
FOnAutomationControllerTestsRefreshed & IAutomationControllerManager::OnTestsRefreshed()
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935732"></a>

## IAutomationControllerManager::OnTestsComplete

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 448 · prototype

```
FOnAutomationControllerTestsComplete & IAutomationControllerManager::OnTestsComplete()
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935733"></a>

## IAutomationControllerManager::OnControllerReset

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 455 · prototype

```
FOnAutomationControllerReset & IAutomationControllerManager::OnControllerReset()
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935734"></a>

## IAutomationControllerManager::OnTestReportGenerated

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 462 · function

```
FOnAutomationControllerReportGenerated & IAutomationControllerManager::OnTestReportGenerated()
```

Границы Ctags · строки 462–465

```
464 Возвращает TestReportGeneratedDelegate
```

<a id="sym-935735"></a>

## IAutomationControllerManager::~IAutomationControllerManager

Source/Developer/AutomationController/Public/IAutomationControllerManager.h, строка 470 · prototype

```
IAutomationControllerManager::~IAutomationControllerManager()
```

Явное объявление · строки 470–470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935736"></a>

## FAutomationResultEmitter::EmitTestStarted

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 23 · prototype

```
void FAutomationResultEmitter::EmitTestStarted(const FString & Name,const FString & Path)
```

Реализация для этой записи пока не установлена.

<a id="sym-935737"></a>

## FAutomationResultEmitter::EmitTestCompleted

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 24 · prototype

```
void FAutomationResultEmitter::EmitTestCompleted(const FString & State,const FString & Name,const FString & Path)
```

[Разбор связанной реализации](symbols-0936.md#sym-935231)

<a id="sym-935738"></a>

## FAutomationResultEmitter::EmitBeginEvents

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 25 · prototype

```
void FAutomationResultEmitter::EmitBeginEvents(const FString & Path)
```

[Разбор связанной реализации](symbols-0936.md#sym-935232)

<a id="sym-935739"></a>

## FAutomationResultEmitter::EmitEndEvents

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 26 · prototype

```
void FAutomationResultEmitter::EmitEndEvents(const FString & Path)
```

[Разбор связанной реализации](symbols-0936.md#sym-935233)

<a id="sym-935740"></a>

## FAutomationResultEmitter::EmitEntry

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 27 · prototype

```
void FAutomationResultEmitter::EmitEntry(const FAutomationExecutionEntry & Entry)
```

[Разбор связанной реализации](symbols-0936.md#sym-935234)

<a id="sym-935741"></a>

## IAutomationControllerModule::GetAutomationController

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 43 · prototype

```
IAutomationControllerManagerRef IAutomationControllerModule::GetAutomationController()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935742"></a>

## IAutomationControllerModule::Init

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 46 · prototype

```
void IAutomationControllerModule::Init()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935743"></a>

## IAutomationControllerModule::Tick

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 49 · prototype

```
void IAutomationControllerModule::Tick()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935744"></a>

## IAutomationControllerModule::Get

Source/Developer/AutomationController/Public/IAutomationControllerModule.h, строка 51 · function

```
IAutomationControllerModule & IAutomationControllerModule::Get()
```

Границы Ctags · строки 51–54

```
53 Возвращает FModuleManager::GetModuleChecked<IAutomationControllerModule>("AutomationController")
```

<a id="sym-935745"></a>

## FAutomationArtifact::FAutomationArtifact

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 49 · function

```
FAutomationArtifact::FAutomationArtifact()
```

AST · строки 49–53

```
50 Инициализирует — : Name() , Type(EAutomationArtifactType::None)
52 Пустое тело функции.
```

<a id="sym-935746"></a>

## FAutomationArtifact::FAutomationArtifact

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 55 · function

```
FAutomationArtifact::FAutomationArtifact(FGuid InUniqueId,const FString & InName,EAutomationArtifactType InType,const TMap<FString,FString> & InLocalFiles)
```

AST · строки 55–61

```
56 Инициализирует — : Id(InUniqueId) , Name(InName) , Type(InType) , LocalFiles(InLocalFiles)
60 Пустое тело функции.
```

<a id="sym-935747"></a>

## FAutomationTestResults::FAutomationTestResults

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 91 · function

```
FAutomationTestResults::FAutomationTestResults()
```

AST · строки 91–97

```
92 Инициализирует — : State( EAutomationState::NotRun ) //default to not having run yet , Duration( 0.0f ) , WarningTotal(0) , ErrorTotal(0)
96 Пустое тело функции.
```

<a id="sym-935748"></a>

## FAutomationTestResults::Reset

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 99 · function

```
void FAutomationTestResults::Reset()
```

AST · строки 99–106

```
101 Записывает в State значение EAutomationState::NotRun
102 Вызывает Entries.Empty()
103 Вызывает Artifacts.Empty()
104 Записывает в WarningTotal значение 0
105 Записывает в ErrorTotal значение 0
```

<a id="sym-935749"></a>

## FAutomationTestResults::SetEvents

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 108 · function

```
void FAutomationTestResults::SetEvents(const TArray<FAutomationExecutionEntry> & InEvents,int32 InWarningTotal,int32 InErrorTotal)
```

AST · строки 108–113

```
110 Записывает в Entries значение InEvents
111 Записывает в WarningTotal значение InWarningTotal
112 Записывает в ErrorTotal значение InErrorTotal
```

<a id="sym-935750"></a>

## FAutomationTestResults::AddEvent

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 115 · function

```
void FAutomationTestResults::AddEvent(const FAutomationExecutionEntry & Event)
```

AST · строки 115–128

```
117 Выбор ветви — switch ( Event.Event.Type )
119   Ветка EAutomationEventType::Warning
120     Операция — WarningTotal++
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EAutomationEventType::Error
123     Операция — ErrorTotal++
124     Выходит из ближайшего цикла или switch — break;
127 Вызывает Entries.Add(Event)
```

<a id="sym-935751"></a>

## FAutomationTestResults::GetEntries

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 130 · function

```
const TArray<FAutomationExecutionEntry> & FAutomationTestResults::GetEntries() const
```

Границы Ctags · строки 130–130

```
130 Возвращает Entries
```

<a id="sym-935752"></a>

## FAutomationTestResults::GetLogTotal

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 132 · function

```
int32 FAutomationTestResults::GetLogTotal() const
```

AST · строки 132–132

```
132 Возвращает Entries.Num() - (WarningTotal + ErrorTotal)
```

<a id="sym-935753"></a>

## FAutomationTestResults::GetWarningTotal

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 133 · function

```
int32 FAutomationTestResults::GetWarningTotal() const
```

AST · строки 133–133

```
133 Возвращает WarningTotal
```

<a id="sym-935754"></a>

## FAutomationTestResults::GetErrorTotal

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 134 · function

```
int32 FAutomationTestResults::GetErrorTotal() const
```

AST · строки 134–134

```
134 Возвращает ErrorTotal
```

<a id="sym-935755"></a>

## FAutomationCompleteState::FAutomationCompleteState

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 162 · function

```
FAutomationCompleteState::FAutomationCompleteState()
```

AST · строки 162–174

```
163 Инициализирует — : NumEnabledTestsPassed(0) , NumEnabledTestsWarnings(0) , NumEnabledTestsFailed(0) , NumEnabledTestsCouldntBeRun(0) , NumEnabledInProcess(0) , TotalEnabled(0) , NumDisabledTestsPassed(0) , NumDisabledTestsWarnings(0) , NumDisabledTestsFailed(0) , NumDisabledTestsCouldntBeRun(0)
173 Пустое тело функции.
```

<a id="sym-935756"></a>

## IAutomationReport::~IAutomationReport

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 198 · prototype

```
IAutomationReport::~IAutomationReport()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-935757"></a>

## IAutomationReport::Empty

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 201 · prototype

```
void IAutomationReport::Empty()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935758"></a>

## IAutomationReport::GetCommand

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 206 · prototype

```
FString IAutomationReport::GetCommand() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935759"></a>

## IAutomationReport::GetDisplayName

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 215 · prototype

```
const FString & IAutomationReport::GetDisplayName() const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935760"></a>

## IAutomationReport::GetFullTestPath

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 220 · prototype

```
const FString & IAutomationReport::GetFullTestPath() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935761"></a>

## IAutomationReport::GetDisplayNameWithDecoration

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 228 · prototype

```
FString IAutomationReport::GetDisplayNameWithDecoration() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935762"></a>

## IAutomationReport::GetTestParameter

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 235 · prototype

```
FString IAutomationReport::GetTestParameter() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935763"></a>

## IAutomationReport::GetTags

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 242 · prototype

```
FString IAutomationReport::GetTags() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935764"></a>

## IAutomationReport::GetTagsArray

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 249 · prototype

```
TArray<FString> IAutomationReport::GetTagsArray() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935765"></a>

## IAutomationReport::GetAssetPath

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 256 · prototype

```
FString IAutomationReport::GetAssetPath() const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935766"></a>

## IAutomationReport::GetOpenCommand

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 258 · prototype

```
FString IAutomationReport::GetOpenCommand() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935767"></a>

## IAutomationReport::GetTestFlags

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 265 · prototype

```
EAutomationTestFlags IAutomationReport::GetTestFlags() const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935768"></a>

## IAutomationReport::GetSourceFile

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 268 · prototype

```
FString IAutomationReport::GetSourceFile() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935769"></a>

## IAutomationReport::GetSourceFileLine

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 271 · prototype

```
int32 IAutomationReport::GetSourceFileLine() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935770"></a>

## IAutomationReport::GetTotalNumChildren

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 274 · prototype

```
int32 IAutomationReport::GetTotalNumChildren() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935771"></a>

## IAutomationReport::GetTotalNumFilteredChildren

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 277 · prototype

```
int32 IAutomationReport::GetTotalNumFilteredChildren() const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935772"></a>

## IAutomationReport::GetEnabledTestNames

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 280 · prototype

```
void IAutomationReport::GetEnabledTestNames(TArray<FString> & OutEnabledTestNames,FString CurrentPath) const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935773"></a>

## IAutomationReport::GetFilteredTestNames

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 283 · prototype

```
void IAutomationReport::GetFilteredTestNames(TArray<FString> & OutFilteredTestNames,FString CurrentPath) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935774"></a>

## IAutomationReport::SetEnabledTests

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 286 · prototype

```
void IAutomationReport::SetEnabledTests(const TArray<FString> & EnabledTests,FString CurrentPath)
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935775"></a>

## IAutomationReport::GetEnabledTestsNum

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 289 · prototype

```
int32 IAutomationReport::GetEnabledTestsNum() const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935776"></a>

## IAutomationReport::IsEnabled

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 292 · prototype

```
bool IAutomationReport::IsEnabled() const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935777"></a>

## IAutomationReport::IsParent

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 299 · prototype

```
const bool IAutomationReport::IsParent()
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935778"></a>

## IAutomationReport::IsSmokeTest

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 306 · prototype

```
const bool IAutomationReport::IsSmokeTest()
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935779"></a>

## IAutomationReport::SetEnabled

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 309 · prototype

```
void IAutomationReport::SetEnabled(bool bShouldBeEnabled)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935780"></a>

## IAutomationReport::SetSupport

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 312 · prototype

```
void IAutomationReport::SetSupport(const int32 ClusterIndex)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935781"></a>

## IAutomationReport::SetTestFlags

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 319 · prototype

```
void IAutomationReport::SetTestFlags(const EAutomationTestFlags InTestFlags)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935782"></a>

## IAutomationReport::IsSupported

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 322 · prototype

```
bool IAutomationReport::IsSupported(const int32 ClusterIndex) const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935783"></a>

## IAutomationReport::SetFilter

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 331 · prototype

```
bool IAutomationReport::SetFilter(TSharedPtr<AutomationFilterCollection> InFilter,const bool ParentPassedFilter=false)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935784"></a>

## IAutomationReport::GetFilteredChildren

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 334 · prototype

```
TArray<TSharedPtr<IAutomationReport>> & IAutomationReport::GetFilteredChildren()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935785"></a>

## IAutomationReport::GetChildReports

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 337 · prototype

```
TArray<TSharedPtr<IAutomationReport>> & IAutomationReport::GetChildReports()
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935786"></a>

## IAutomationReport::ClustersUpdated

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 340 · prototype

```
void IAutomationReport::ClustersUpdated(const int32 NumClusters)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935787"></a>

## IAutomationReport::ResetForExecution

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 347 · prototype

```
void IAutomationReport::ResetForExecution(const int32 NumTestPasses)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935788"></a>

## IAutomationReport::SetResults

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 356 · prototype

```
void IAutomationReport::SetResults(const int32 ClusterIndex,const int32 PassIndex,const FAutomationTestResults & InResults)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935789"></a>

## IAutomationReport::AddArtifact

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 358 · prototype

```
void IAutomationReport::AddArtifact(const int32 ClusterIndex,const int32 PassIndex,const FAutomationArtifact & Artifact)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935790"></a>

## IAutomationReport::GetCompletionStatus

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 367 · prototype

```
void IAutomationReport::GetCompletionStatus(const int32 ClusterIndex,const int32 PassIndex,FAutomationCompleteState & OutCompletionState)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935791"></a>

## IAutomationReport::GetState

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 376 · prototype

```
EAutomationState IAutomationReport::GetState(const int32 ClusterIndex,const int32 PassIndex) const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935792"></a>

## IAutomationReport::SetState

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 383 · prototype

```
void IAutomationReport::SetState(const EAutomationState State)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935793"></a>

## IAutomationReport::GetResults

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 392 · prototype

```
const FAutomationTestResults & IAutomationReport::GetResults(const int32 ClusterIndex,const int32 PassIndex)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935794"></a>

## IAutomationReport::GetNumResults

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 400 · prototype

```
const int32 IAutomationReport::GetNumResults(const int32 ClusterIndex)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935795"></a>

## IAutomationReport::GetCurrentPassIndex

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 407 · prototype

```
const int32 IAutomationReport::GetCurrentPassIndex(const int32 ClusterIndex)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935796"></a>

## IAutomationReport::GetGameInstanceName

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 415 · prototype

```
FString IAutomationReport::GetGameInstanceName(const int32 ClusterIndex)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935797"></a>

## IAutomationReport::EnsureReportExists

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 426 · prototype

```
TSharedPtr<IAutomationReport> IAutomationReport::EnsureReportExists(FAutomationTestInfo & TestInfo,const int32 ClusterIndex,const int32 NumPasses)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935798"></a>

## IAutomationReport::GetNextReportToExecute

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 437 · prototype

```
TSharedPtr<IAutomationReport> IAutomationReport::GetNextReportToExecute(bool & bOutAllTestsComplete,const int32 ClusterIndex,const int32 PassIndex,const int32 NumDevicesInCluster)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935799"></a>

## IAutomationReport::GetEnabledTestReports

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 444 · prototype

```
void IAutomationReport::GetEnabledTestReports(TArray<TSharedPtr<IAutomationReport>> & OutReports)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935800"></a>

## IAutomationReport::HasErrors

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 451 · prototype

```
const bool IAutomationReport::HasErrors()
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935801"></a>

## IAutomationReport::HasWarnings

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 458 · prototype

```
const bool IAutomationReport::HasWarnings()
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935802"></a>

## IAutomationReport::GetDurationRange

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 467 · prototype

```
const bool IAutomationReport::GetDurationRange(float & OutMinTime,float & OutMaxTime)
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935803"></a>

## IAutomationReport::GetNumDevicesRunningTest

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 474 · prototype

```
const int32 IAutomationReport::GetNumDevicesRunningTest() const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935804"></a>

## IAutomationReport::GetNumParticipantsRequired

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 481 · prototype

```
const int32 IAutomationReport::GetNumParticipantsRequired() const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935805"></a>

## IAutomationReport::SetNumParticipantsRequired

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 488 · prototype

```
void IAutomationReport::SetNumParticipantsRequired(const int32 NewCount)
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935806"></a>

## IAutomationReport::IncrementNetworkCommandResponses

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 495 · prototype

```
bool IAutomationReport::IncrementNetworkCommandResponses()
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935807"></a>

## IAutomationReport::ResetNetworkCommandResponses

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 498 · prototype

```
void IAutomationReport::ResetNetworkCommandResponses()
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935808"></a>

## IAutomationReport::ExpandInUI

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 505 · prototype

```
const bool IAutomationReport::ExpandInUI() const
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935809"></a>

## IAutomationReport::StopRunningTest

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 508 · prototype

```
void IAutomationReport::StopRunningTest()
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935810"></a>

## IAutomationReport::IsToBeSkipped

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 517 · prototype

```
bool IAutomationReport::IsToBeSkipped(FName * OutReason=nullptr,bool * OutWarn=nullptr) const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935811"></a>

## IAutomationReport::IsToBeSkippedOnConditions

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 524 · prototype

```
bool IAutomationReport::IsToBeSkippedOnConditions() const
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935812"></a>

## IAutomationReport::IsToBeSkippedByPropagation

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 531 · prototype

```
bool IAutomationReport::IsToBeSkippedByPropagation() const
```

Явное объявление · строки 531–531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935813"></a>

## IAutomationReport::SetSkipFlag

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 538 · prototype

```
void IAutomationReport::SetSkipFlag(bool bEnableSkip,const FAutomationTestExcludelistEntry * Template=nullptr,bool bFromPropagation=false)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935814"></a>

## IAutomationReport::GetExcludeOptions

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 545 · prototype

```
TSharedPtr<FAutomationTestExcludeOptions> IAutomationReport::GetExcludeOptions()
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935815"></a>

## IAutomationReport::DECLARE_DELEGATE_OneParam

Source/Developer/AutomationController/Public/IAutomationReport.h, строка 549 · prototype

```
IAutomationReport::DECLARE_DELEGATE_OneParam(FOnSetResultsEvent,TSharedPtr<IAutomationReport>)
```

Явное объявление · строки 549–549

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetResultsEvent,TSharedPtr<IAutomationReport>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-935816"></a>

## FAutomatedCursor::~FAutomatedCursor

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 13 · function

```
FAutomatedCursor::~FAutomatedCursor()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-935817"></a>

## FAutomatedCursor::GetPosition

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 16 · function

```
FVector2D FAutomatedCursor::GetPosition() const
```

AST · строки 16–34

```
18 Если (bAllowMessageHandling)
20   Если (RealCursor.IsValid())
22     Если (!bOverrideRealCursor)
24       Записывает в FakePosition значение RealCursor->GetPosition()
27   Иначе
29     Записывает в FakePosition значение FVector2D::ZeroVector
33 Возвращает FakePosition
```

<a id="sym-935818"></a>

## FAutomatedCursor::SetPosition

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 36 · function

```
void FAutomatedCursor::SetPosition(const int32 X,const int32 Y)
```

AST · строки 36–47

```
38 Записывает в FakePosition значение FVector2D(X, Y)
40 Если (bAllowMessageHandling)
42   Если (RealCursor.IsValid())
44     Вызывает RealCursor->SetPosition(X, Y)
```

<a id="sym-935819"></a>

## FAutomatedCursor::SetType

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 49 · function

```
void FAutomatedCursor::SetType(const EMouseCursor::Type InNewCursor)
```

AST · строки 49–60

```
51 Записывает в FakeMouseType значение InNewCursor
53 Если (bAllowMessageHandling)
55   Если (RealCursor.IsValid())
57     Вызывает RealCursor->SetType(InNewCursor)
```

<a id="sym-935820"></a>

## FAutomatedCursor::GetType

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 62 · function

```
EMouseCursor::Type FAutomatedCursor::GetType() const
```

AST · строки 62–77

```
64 Если (bAllowMessageHandling)
66   Если (RealCursor.IsValid())
68     Записывает в FakeMouseType значение RealCursor->GetType()
70   Иначе
72     Записывает в FakeMouseType значение EMouseCursor::Default
76 Возвращает FakeMouseType
```

<a id="sym-935821"></a>

## FAutomatedCursor::GetSize

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 79 · function

```
void FAutomatedCursor::GetSize(int32 & Width,int32 & Height) const
```

AST · строки 79–91

```
81 Если (bAllowMessageHandling)
83   Если (RealCursor.IsValid())
85     Вызывает RealCursor->GetSize(FakeSizeWidth, FakeSizeHeight)
89 Записывает в Width значение FakeSizeWidth
90 Записывает в Height значение FakeSizeHeight
```

<a id="sym-935822"></a>

## FAutomatedCursor::Show

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 93 · function

```
void FAutomatedCursor::Show(bool bShow)
```

AST · строки 93–102

```
95 Если (bAllowMessageHandling)
97   Если (RealCursor.IsValid())
99     Вызывает RealCursor->Show(bShow)
```

<a id="sym-935823"></a>

## FAutomatedCursor::Lock

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 104 · function

```
void FAutomatedCursor::Lock(const RECT * const Bounds)
```

AST · строки 104–113

```
106 Если (bAllowMessageHandling)
108   Если (RealCursor.IsValid())
110     Вызывает RealCursor->Lock(Bounds)
```

<a id="sym-935824"></a>

## FAutomatedCursor::SetTypeShape

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 115 · function

```
void FAutomatedCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

AST · строки 115–124

```
117 Если (bAllowMessageHandling)
119   Если (RealCursor.IsValid())
121     Вызывает RealCursor->SetTypeShape(InCursorType, CursorHandle)
```

<a id="sym-935825"></a>

## FAutomatedCursor::IsHandlingMessages

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 128 · function

```
bool FAutomatedCursor::IsHandlingMessages() const
```

AST · строки 128–131

```
130 Возвращает bAllowMessageHandling
```

<a id="sym-935826"></a>

## FAutomatedCursor::SetAllowMessageHandling

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 133 · function

```
void FAutomatedCursor::SetAllowMessageHandling(bool bValue)
```

Выполняет присваивание bAllowMessageHandling из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в bAllowMessageHandling значение bValue
```

<a id="sym-935827"></a>

## FAutomatedCursor::SetOverrideRealCursorCoordinates

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 138 · function

```
void FAutomatedCursor::SetOverrideRealCursorCoordinates(bool bOverride)
```

Выполняет присваивание bOverrideRealCursor из bOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в bOverrideRealCursor значение bOverride
```

<a id="sym-935828"></a>

## FAutomatedCursor::FAutomatedCursor

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 143 · function

```
FAutomatedCursor::FAutomatedCursor(const TSharedPtr<ICursor> & InRealCursor)
```

AST · строки 143–161

```
144 Инициализирует — : RealCursor(InRealCursor) , bAllowMessageHandling(false) , bOverrideRealCursor(false)
148 Если (RealCursor.IsValid())
150   Записывает в FakePosition значение RealCursor->GetPosition()
151   Записывает в FakeMouseType значение RealCursor->GetType()
152   Вызывает RealCursor->GetSize(FakeSizeWidth, FakeSizeHeight)
154 Иначе
156   Записывает в FakePosition значение FVector2D::ZeroVector
157   Записывает в FakeMouseType значение EMouseCursor::Default
158   Записывает в FakeSizeHeight значение 5
159   Записывает в FakeSizeWidth значение 5
```

<a id="sym-935829"></a>

## FAutomatedApplicationImpl::~FAutomatedApplicationImpl

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 185 · function

```
FAutomatedApplicationImpl::~FAutomatedApplicationImpl()
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-935830"></a>

## FAutomatedApplicationImpl::AllowPlatformMessageHandling

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 188 · function

```
void FAutomatedApplicationImpl::AllowPlatformMessageHandling()
```

AST · строки 188–199

```
190 Если (PassThroughMessageHandler.IsValid())
192   Вызывает PassThroughMessageHandler->SetAllowMessageHandling(true)
195 Если (AutomatedCursor.IsValid())
197   Вызывает AutomatedCursor->SetAllowMessageHandling(true)
```

<a id="sym-935831"></a>

## FAutomatedApplicationImpl::DisablePlatformMessageHandling

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 201 · function

```
void FAutomatedApplicationImpl::DisablePlatformMessageHandling()
```

AST · строки 201–212

```
203 Если (PassThroughMessageHandler.IsValid())
205   Вызывает PassThroughMessageHandler->SetAllowMessageHandling(false)
208 Если (AutomatedCursor.IsValid())
210   Вызывает AutomatedCursor->SetAllowMessageHandling(false)
```

<a id="sym-935832"></a>

## FAutomatedApplicationImpl::IsHandlingMessages

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 214 · function

```
bool FAutomatedApplicationImpl::IsHandlingMessages() const
```

AST · строки 214–227

```
216 Если (!PassThroughMessageHandler.IsValid() || !PassThroughMessageHandler->IsHandlingMessages())
218   Возвращает false
221 Если (!AutomatedCursor.IsValid() || !AutomatedCursor->IsHandlingMessages())
223   Возвращает false
226 Возвращает true
```

<a id="sym-935833"></a>

## FAutomatedApplicationImpl::SetOverrideRealCursorCoordinates

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 229 · function

```
void FAutomatedApplicationImpl::SetOverrideRealCursorCoordinates(bool bOverride)
```

AST · строки 229–235

```
231 Если (AutomatedCursor.IsValid())
233   Вызывает AutomatedCursor->SetOverrideRealCursorCoordinates(bOverride)
```

<a id="sym-935834"></a>

## FAutomatedApplicationImpl::SetMessageHandler

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 237 · function

```
void FAutomatedApplicationImpl::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 237–244

```
239 Записывает в RealMessageHandler значение InMessageHandler
240 Записывает в PassThroughMessageHandler значение PassThroughMessageHandlerFactory->Create(InMessageHandler)
242 Записывает в MessageHandler значение PassThroughMessageHandler.ToSharedRef()
243 Вызывает RealApplication->SetMessageHandler(MessageHandler)
```

<a id="sym-935835"></a>

## FAutomatedApplicationImpl::PollGameDeviceState

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 246 · function

```
void FAutomatedApplicationImpl::PollGameDeviceState(const float TimeDelta)
```

Передаёт управление RealApplication->PollGameDeviceState с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает RealApplication->PollGameDeviceState(TimeDelta)
```

<a id="sym-935836"></a>

## FAutomatedApplicationImpl::PumpMessages

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 251 · function

```
void FAutomatedApplicationImpl::PumpMessages(const float TimeDelta)
```

Передаёт управление RealApplication->PumpMessages с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает RealApplication->PumpMessages(TimeDelta)
```

<a id="sym-935837"></a>

## FAutomatedApplicationImpl::ProcessDeferredEvents

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 256 · function

```
void FAutomatedApplicationImpl::ProcessDeferredEvents(const float TimeDelta)
```

Передаёт управление RealApplication->ProcessDeferredEvents с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает RealApplication->ProcessDeferredEvents(TimeDelta)
```

<a id="sym-935838"></a>

## FAutomatedApplicationImpl::Tick

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 261 · function

```
void FAutomatedApplicationImpl::Tick(const float TimeDelta)
```

Передаёт управление RealApplication->Tick с аргументами TimeDelta. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает RealApplication->Tick(TimeDelta)
```

<a id="sym-935839"></a>

## FAutomatedApplicationImpl::MakeWindow

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 266 · function

```
TSharedRef<FGenericWindow> FAutomatedApplicationImpl::MakeWindow()
```

Возвращает результат RealApplication->MakeWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает RealApplication->MakeWindow()
```

<a id="sym-935840"></a>

## FAutomatedApplicationImpl::InitializeWindow

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 271 · function

```
void FAutomatedApplicationImpl::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & Definition,const TSharedPtr<FGenericWindow> & Parent,const bool bShowImmediately)
```

Передаёт управление RealApplication->InitializeWindow с аргументами Window, Definition, Parent, bShowImmediately. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает RealApplication->InitializeWindow(Window, Definition, Parent, bShowImmediately)
```

<a id="sym-935841"></a>

## FAutomatedApplicationImpl::SetCapture

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 276 · function

```
void FAutomatedApplicationImpl::SetCapture(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 276–284

```
278 Если (IsHandlingMessages())
280   Записывает в FakeCapture значение Window
283 Вызывает RealApplication->SetCapture(Window)
```

<a id="sym-935842"></a>

## FAutomatedApplicationImpl::GetCapture

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 286 · function

```
void * FAutomatedApplicationImpl::GetCapture(void) const
```

AST · строки 286–294

```
288 Если (IsHandlingMessages())
290   Возвращает (void*)FakeCapture.Get()
293 Возвращает RealApplication->GetCapture()
```

<a id="sym-935843"></a>

## FAutomatedApplicationImpl::GetModifierKeys

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 296 · function

```
FModifierKeysState FAutomatedApplicationImpl::GetModifierKeys() const
```

AST · строки 296–304

```
298 Если (IsHandlingMessages())
300   Возвращает FakeModifierKeys
303 Возвращает RealApplication->GetModifierKeys()
```

<a id="sym-935844"></a>

## FAutomatedApplicationImpl::SetFakeModifierKeys

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 306 · function

```
void FAutomatedApplicationImpl::SetFakeModifierKeys(FModifierKeysState Value)
```

Выполняет присваивание FakeModifierKeys из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в FakeModifierKeys значение Value
```

<a id="sym-935845"></a>

## FAutomatedApplicationImpl::InternalGetWindowUnderCursor

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 311 · function

```
TSharedPtr<SWindow> FAutomatedApplicationImpl::InternalGetWindowUnderCursor() const
```

AST · строки 311–328

```
313 Если (AutomatedCursor.IsValid())
315   Объявляет — TArray<TSharedRef<SWindow>> VisibleWindows;
316   Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(VisibleWindows)
318   Цикл — for (int32 Index = VisibleWindows.Num() - 1; Index >= 0; Index--)
320     Если (VisibleWindows[Index]->GetRectInScreen().ContainsPoint(AutomatedCursor->GetPosition()))
322       Возвращает VisibleWindows[Index]
327 Возвращает nullptr
```

<a id="sym-935846"></a>

## FAutomatedApplicationImpl::IsCursorDirectlyOverSlateWindow

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 330 · function

```
bool FAutomatedApplicationImpl::IsCursorDirectlyOverSlateWindow() const
```

AST · строки 330–338

```
332 Если (IsHandlingMessages())
334   Возвращает InternalGetWindowUnderCursor().IsValid()
337 Возвращает RealApplication->IsCursorDirectlyOverSlateWindow()
```

<a id="sym-935847"></a>

## FAutomatedApplicationImpl::GetWindowUnderCursor

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 340 · function

```
TSharedPtr<FGenericWindow> FAutomatedApplicationImpl::GetWindowUnderCursor()
```

AST · строки 340–354

```
342 Если (IsHandlingMessages())
344   Объявляет — TSharedPtr<SWindow> Window = InternalGetWindowUnderCursor();
345   Если (Window.IsValid())
347     Возвращает Window->GetNativeWindow()
350   Возвращает nullptr
353 Возвращает RealApplication->GetWindowUnderCursor()
```

<a id="sym-935848"></a>

## FAutomatedApplicationImpl::SetHighPrecisionMouseMode

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 356 · function

```
void FAutomatedApplicationImpl::SetHighPrecisionMouseMode(const bool bEnable,const TSharedPtr<FGenericWindow> & Window)
```

Передаёт управление RealApplication->SetHighPrecisionMouseMode с аргументами bEnable, Window. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает RealApplication->SetHighPrecisionMouseMode(bEnable, Window)
```

<a id="sym-935849"></a>

## FAutomatedApplicationImpl::IsUsingHighPrecisionMouseMode

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 361 · function

```
bool FAutomatedApplicationImpl::IsUsingHighPrecisionMouseMode() const
```

Возвращает результат RealApplication->IsUsingHighPrecisionMouseMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает RealApplication->IsUsingHighPrecisionMouseMode()
```

<a id="sym-935850"></a>

## FAutomatedApplicationImpl::IsUsingTrackpad

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 366 · function

```
bool FAutomatedApplicationImpl::IsUsingTrackpad() const
```

Возвращает результат RealApplication->IsUsingTrackpad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает RealApplication->IsUsingTrackpad()
```

<a id="sym-935851"></a>

## FAutomatedApplicationImpl::IsMouseAttached

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 371 · function

```
bool FAutomatedApplicationImpl::IsMouseAttached() const
```

Возвращает результат RealApplication->IsMouseAttached без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает RealApplication->IsMouseAttached()
```

<a id="sym-935852"></a>

## FAutomatedApplicationImpl::RegisterConsoleCommandListener

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 376 · function

```
void FAutomatedApplicationImpl::RegisterConsoleCommandListener(const FOnConsoleCommandListener & Listener)
```

Передаёт управление RealApplication->RegisterConsoleCommandListener с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает RealApplication->RegisterConsoleCommandListener(Listener)
```

<a id="sym-935853"></a>

## FAutomatedApplicationImpl::AddPendingConsoleCommand

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 381 · function

```
void FAutomatedApplicationImpl::AddPendingConsoleCommand(const FString & InCommand)
```

Передаёт управление RealApplication->AddPendingConsoleCommand с аргументами InCommand. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает RealApplication->AddPendingConsoleCommand(InCommand)
```

<a id="sym-935854"></a>

## FAutomatedApplicationImpl::GetWorkArea

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 386 · function

```
FPlatformRect FAutomatedApplicationImpl::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

Возвращает результат RealApplication->GetWorkArea с аргументами CurrentWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает RealApplication->GetWorkArea(CurrentWindow)
```

<a id="sym-935855"></a>

## FAutomatedApplicationImpl::TryCalculatePopupWindowPosition

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 391 · function

```
bool FAutomatedApplicationImpl::TryCalculatePopupWindowPosition(const FPlatformRect & Anchor,const FVector2D & Size,const FVector2D & ProposedPlacement,const EPopUpOrientation::Type Orientation,FVector2D * const OutCalculatedPopUpPosition) const
```

Возвращает результат RealApplication->TryCalculatePopupWindowPosition с аргументами Anchor, Size, ProposedPlacement, Orientation, OutCalculatedPopUpPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает RealApplication->TryCalculatePopupWindowPosition(Anchor, Size, ProposedPlacement, Orientation, OutCalculatedPopUpPosition)
```

<a id="sym-935856"></a>

## FAutomatedApplicationImpl::GetInitialDisplayMetrics

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 396 · function

```
void FAutomatedApplicationImpl::GetInitialDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

Передаёт управление RealApplication->GetInitialDisplayMetrics с аргументами OutDisplayMetrics. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает RealApplication->GetInitialDisplayMetrics(OutDisplayMetrics)
```

<a id="sym-935857"></a>

## FAutomatedApplicationImpl::GetWindowTitleAlignment

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 401 · function

```
EWindowTitleAlignment::Type FAutomatedApplicationImpl::GetWindowTitleAlignment() const
```

Возвращает результат RealApplication->GetWindowTitleAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает RealApplication->GetWindowTitleAlignment()
```

<a id="sym-935858"></a>

## FAutomatedApplicationImpl::GetWindowTransparencySupport

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 406 · function

```
EWindowTransparency FAutomatedApplicationImpl::GetWindowTransparencySupport() const
```

Возвращает результат RealApplication->GetWindowTransparencySupport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает RealApplication->GetWindowTransparencySupport()
```

<a id="sym-935859"></a>

## FAutomatedApplicationImpl::DestroyApplication

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 411 · function

```
void FAutomatedApplicationImpl::DestroyApplication()
```

Передаёт управление RealApplication->DestroyApplication без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает RealApplication->DestroyApplication()
```

<a id="sym-935860"></a>

## FAutomatedApplicationImpl::GetInputInterface

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 416 · function

```
IInputInterface * FAutomatedApplicationImpl::GetInputInterface()
```

Возвращает результат RealApplication->GetInputInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает RealApplication->GetInputInterface()
```

<a id="sym-935861"></a>

## FAutomatedApplicationImpl::GetTextInputMethodSystem

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 421 · function

```
ITextInputMethodSystem * FAutomatedApplicationImpl::GetTextInputMethodSystem()
```

Возвращает результат RealApplication->GetTextInputMethodSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает RealApplication->GetTextInputMethodSystem()
```

<a id="sym-935862"></a>

## FAutomatedApplicationImpl::SendAnalytics

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 426 · function

```
void FAutomatedApplicationImpl::SendAnalytics(IAnalyticsProvider * Provider)
```

Передаёт управление RealApplication->SendAnalytics с аргументами Provider. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает RealApplication->SendAnalytics(Provider)
```

<a id="sym-935863"></a>

## FAutomatedApplicationImpl::SupportsSystemHelp

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 431 · function

```
bool FAutomatedApplicationImpl::SupportsSystemHelp() const
```

Возвращает результат RealApplication->SupportsSystemHelp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает RealApplication->SupportsSystemHelp()
```

<a id="sym-935864"></a>

## FAutomatedApplicationImpl::ShowSystemHelp

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 436 · function

```
void FAutomatedApplicationImpl::ShowSystemHelp()
```

Передаёт управление RealApplication->ShowSystemHelp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает RealApplication->ShowSystemHelp()
```

<a id="sym-935865"></a>

## FAutomatedApplicationImpl::ApplicationLicenseValid

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 441 · function

```
bool FAutomatedApplicationImpl::ApplicationLicenseValid(FPlatformUserId PlatformUser=PLATFORMUSERID_NONE)
```

Возвращает результат RealApplication->ApplicationLicenseValid с аргументами PlatformUser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает RealApplication->ApplicationLicenseValid(PlatformUser)
```

<a id="sym-935866"></a>

## FAutomatedApplicationImpl::FAutomatedApplicationImpl

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 448 · function

```
FAutomatedApplicationImpl::FAutomatedApplicationImpl(const TSharedRef<GenericApplication> & InPlatformApplication,const TSharedRef<IPassThroughMessageHandlerFactory> & InPassThroughMessageHandlerFactory)
```

AST · строки 448–456

```
451 Инициализирует — : FAutomatedApplication(MakeShareable(new FAutomatedCursor(InPlatformApplication->Cursor))) , RealApplication(InPlatformApplication) , PassThroughMessageHandlerFactory(InPassThroughMessageHandlerFactory)
455 Записывает в AutomatedCursor значение StaticCastSharedPtr<FAutomatedCursor>(Cursor)
```

<a id="sym-935867"></a>

## FAutomatedApplicationFactory::Create

Source/Developer/AutomationDriver/Private/AutomatedApplication.cpp, строка 473 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<FAutomatedApplication> FAutomatedApplicationFactory::Create(const TSharedRef<GenericApplication> & PlatformApplication,const TSharedRef<IPassThroughMessageHandlerFactory> & PassThroughMessageHandlerFactory)
```

AST · строки 473–480

```
477 Возвращает MakeShareable(new FAutomatedApplicationImpl( PlatformApplication, PassThroughMessageHandlerFactory))
```

<a id="sym-935868"></a>

## FAutomatedApplication::GetRealMessageHandler

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 17 · function

```
TSharedRef<FGenericApplicationMessageHandler> FAutomatedApplication::GetRealMessageHandler()
```

Возвращает результат RealMessageHandler.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает RealMessageHandler.ToSharedRef()
```

<a id="sym-935869"></a>

## FAutomatedApplication::AllowPlatformMessageHandling

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 19 · prototype

```
void FAutomatedApplication::AllowPlatformMessageHandling()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935870"></a>

## FAutomatedApplication::DisablePlatformMessageHandling

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 20 · prototype

```
void FAutomatedApplication::DisablePlatformMessageHandling()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935871"></a>

## FAutomatedApplication::IsHandlingMessages

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 21 · prototype

```
bool FAutomatedApplication::IsHandlingMessages() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935872"></a>

## FAutomatedApplication::SetOverrideRealCursorCoordinates

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 22 · prototype

```
void FAutomatedApplication::SetOverrideRealCursorCoordinates(bool bOverrideRealCursor)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935873"></a>

## FAutomatedApplication::SetFakeModifierKeys

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 24 · prototype

```
void FAutomatedApplication::SetFakeModifierKeys(FModifierKeysState Value)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-935874"></a>

## FAutomatedApplication::FAutomatedApplication

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 26 · function

```
FAutomatedApplication::FAutomatedApplication(const TSharedPtr<ICursor> & InCursor)
```

AST · строки 26–29

```
28 Инициализирует — : GenericApplication(InCursor)
29 Пустое тело функции.
```

<a id="sym-935875"></a>

## FAutomatedApplicationFactory::Create

Source/Developer/AutomationDriver/Private/AutomatedApplication.h, строка 43 · prototype

```
TSharedRef<FAutomatedApplication> FAutomatedApplicationFactory::Create(const TSharedRef<GenericApplication> & PlatformApplication,const TSharedRef<IPassThroughMessageHandlerFactory> & PassThroughMessageHandlerFactory)
```

[Разбор связанной реализации](symbols-0936.md#sym-935867)

<a id="sym-935876"></a>

## FAsyncAutomationDriver::~FAsyncAutomationDriver

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 17 · function

```
FAsyncAutomationDriver::~FAsyncAutomationDriver()
```

AST · строки 17–20

```
19 Вызывает Application->SetFakeModifierKeys(FModifierKeysState())
```

<a id="sym-935877"></a>

## FAsyncAutomationDriver::PinActionSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 22 · function

```
bool FAsyncAutomationDriver::PinActionSequence(const TSharedPtr<IAsyncActionSequence,ESPMode::ThreadSafe> & Sequence)
```

AST · строки 22–32

```
24 Если (PinnedSequence && PinnedSequence->IsExecuting())
26   Вызывает FAutomationDriverLogging::CannotExecuteMultipleActionSequencesInParallel()
27   Возвращает false
30 Записывает в PinnedSequence значение Sequence
31 Возвращает true
```

<a id="sym-935878"></a>

## FAsyncAutomationDriver::UnpinActionSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 34 · function

```
bool FAsyncAutomationDriver::UnpinActionSequence(const TSharedPtr<IAsyncActionSequence,ESPMode::ThreadSafe> & Sequence)
```

AST · строки 34–50

```
36 Если (PinnedSequence != Sequence)
38   Вызывает FAutomationDriverLogging::CannotUnpinActionSequenceIfNotPinned()
39   Возвращает false
42 Если (PinnedSequence && PinnedSequence->IsExecuting())
44   Вызывает FAutomationDriverLogging::CannotUnpinActionSequenceIfExecuting()
45   Возвращает false
48 Вызывает PinnedSequence.Reset()
49 Возвращает true
```

<a id="sym-935879"></a>

## FAsyncAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 52 · function

```
TAsyncResult<bool> FAsyncAutomationDriver::Wait(FTimespan Timespan)
```

AST · строки 52–57

```
54 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = CreateSequence();
55 Вызывает Sequence->Actions().Wait(Timespan)
56 Возвращает Sequence->Perform()
```

<a id="sym-935880"></a>

## FAsyncAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 59 · function

```
TAsyncResult<bool> FAsyncAutomationDriver::Wait(const FDriverWaitDelegate & Delegate)
```

AST · строки 59–64

```
61 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = CreateSequence();
62 Вызывает Sequence->Actions().Wait(Delegate)
63 Возвращает Sequence->Perform()
```

<a id="sym-935881"></a>

## FAsyncAutomationDriver::CreateSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 66 · function

```
TSharedRef<IAsyncDriverSequence,ESPMode::ThreadSafe> FAsyncAutomationDriver::CreateSequence()
```

AST · строки 66–71

```
68 Возвращает FAsyncDriverSequenceFactory::Create(FAsyncActionSequenceFactory::Create( SharedThis(this), Application))
```

<a id="sym-935882"></a>

## FAsyncAutomationDriver::GetCursorPosition

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 73 · function

```
TAsyncResult<FVector2D> FAsyncAutomationDriver::GetCursorPosition() const
```

AST · строки 73–86

```
75 Объявляет — const TSharedRef<TPromise<FVector2D>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FVector2D>());
77 Вызывает AsyncTask( ENamedThreads::GameThread, [Promise]() { Promise->SetValue(FSlateApplication::Get().GetCursorPos()); } )
85 Возвращает TAsyncResult<FVector2D>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-935883"></a>

## FAsyncAutomationDriver::GetCursorPosition::__anone4bdf05e0102

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 80 · function

```
FAsyncAutomationDriver::GetCursorPosition::__anone4bdf05e0102()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [Promise]
81 Вызывает Promise->SetValue(FSlateApplication::Get().GetCursorPos())
```

<a id="sym-935884"></a>

## FAsyncAutomationDriver::GetModifierKeys

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 88 · function

```
TAsyncResult<FModifierKeysState> FAsyncAutomationDriver::GetModifierKeys() const
```

AST · строки 88–101

```
90 Объявляет — const TSharedRef<TPromise<FModifierKeysState>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FModifierKeysState>());
92 Вызывает AsyncTask( ENamedThreads::GameThread, [Promise]() { Promise->SetValue(FSlateApplication::Get().GetModifierKeys()); } )
100 Возвращает TAsyncResult<FModifierKeysState>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-935885"></a>

## FAsyncAutomationDriver::GetModifierKeys::__anone4bdf05e0202

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 95 · function

```
FAsyncAutomationDriver::GetModifierKeys::__anone4bdf05e0202()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [Promise]
96 Вызывает Promise->SetValue(FSlateApplication::Get().GetModifierKeys())
```

<a id="sym-935886"></a>

## FAsyncAutomationDriver::FindElement

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 103 · function

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> FAsyncAutomationDriver::FindElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 103–108

```
105 Возвращает FAsyncDriverElementFactory::Create( SharedThis(this), ElementLocator)
```

<a id="sym-935887"></a>

## FAsyncAutomationDriver::FindElements

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 110 · function

```
TSharedRef<IAsyncDriverElementCollection,ESPMode::ThreadSafe> FAsyncAutomationDriver::FindElements(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 110–115

```
112 Возвращает FAsyncDriverElementCollectionFactory::Create( SharedThis(this), ElementLocator)
```

<a id="sym-935888"></a>

## FAsyncAutomationDriver::GetConfiguration

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 117 · function

```
TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> FAsyncAutomationDriver::GetConfiguration() const
```

AST · строки 117–120

```
119 Возвращает Configuration
```

<a id="sym-935889"></a>

## FAsyncAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 122 · function

```
void FAsyncAutomationDriver::TrackPress(int32 KeyCode,int32 CharCode)
```

AST · строки 122–152

```
124 Если (KeyCode > 0)
126   Вызывает PressedKeys.Add(KeyCode)
129 Если (CharCode > 0)
131   Вызывает PressedChars.Add(CharCode)
134 Объявляет — FKey Key = FInputKeyManager::Get().GetKeyFromCodes(KeyCode, CharCode);
136 Если (Key.IsModifierKey())
138   Вызывает PressedModifiers.Add(Key)
140   Вызывает Application->SetFakeModifierKeys(FModifierKeysState( PressedModifiers.Contains(EKeys::LeftShift), PressedModifiers.Contains(EKeys::RightShift), PressedModifiers.Contains(EKeys::LeftControl), PressedModifiers.Contains(EKeys::RightControl), PressedModifiers.Contains(EKeys::LeftAlt), PressedModifiers.Contains(EKeys::RightAlt), PressedModifiers.Contains(EKeys::LeftCommand), PressedModifiers.Contains(EKeys::RightCommand), PressedModifiers.Contains(EKeys::CapsLock) ))
```

<a id="sym-935890"></a>

## FAsyncAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 154 · function

```
void FAsyncAutomationDriver::TrackPress(EMouseButtons::Type Button)
```

Передаёт управление PressedButtons.Add с аргументами Button. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает PressedButtons.Add(Button)
```

<a id="sym-935891"></a>

## FAsyncAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 159 · function

```
void FAsyncAutomationDriver::TrackRelease(int32 KeyCode,int32 CharCode)
```

AST · строки 159–189

```
161 Если (KeyCode > 0)
163   Вызывает PressedKeys.Remove(KeyCode)
166 Если (CharCode > 0)
168   Вызывает PressedChars.Remove(CharCode)
171 Объявляет — FKey Key = FInputKeyManager::Get().GetKeyFromCodes(KeyCode, CharCode);
173 Если (Key.IsModifierKey())
175   Вызывает PressedModifiers.Remove(Key)
177   Вызывает Application->SetFakeModifierKeys(FModifierKeysState( PressedModifiers.Contains(EKeys::LeftShift), PressedModifiers.Contains(EKeys::RightShift), PressedModifiers.Contains(EKeys::LeftControl), PressedModifiers.Contains(EKeys::RightControl), PressedModifiers.Contains(EKeys::LeftAlt), PressedModifiers.Contains(EKeys::RightAlt), PressedModifiers.Contains(EKeys::LeftCommand), PressedModifiers.Contains(EKeys::RightCommand), PressedModifiers.Contains(EKeys::CapsLock) ))
```

<a id="sym-935892"></a>

## FAsyncAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 191 · function

```
void FAsyncAutomationDriver::TrackRelease(EMouseButtons::Type Button)
```

Передаёт управление PressedButtons.Remove с аргументами Button. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает PressedButtons.Remove(Button)
```

<a id="sym-935893"></a>

## FAsyncAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 196 · function

```
bool FAsyncAutomationDriver::IsPressed(int32 KeyCode,int32 CharCode) const
```

AST · строки 196–199

```
198 Возвращает PressedKeys.Contains(KeyCode) || PressedChars.Contains(CharCode)
```

<a id="sym-935894"></a>

## FAsyncAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 201 · function

```
bool FAsyncAutomationDriver::IsPressed(EMouseButtons::Type Button) const
```

Возвращает результат PressedButtons.Contains с аргументами Button. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает PressedButtons.Contains(Button)
```

<a id="sym-935895"></a>

## FAsyncAutomationDriver::ProcessCharacterForControlCodes

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 206 · function

```
int32 FAsyncAutomationDriver::ProcessCharacterForControlCodes(int32 CharCode) const
```

AST · строки 206–220

```
208 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
210 Если (ModifierKeys.IsControlDown())
212   Объявляет — const int32* ControlCode = CharactersToControlCodes.Find(CharCode);
213   Если (ControlCode != nullptr)
215     Возвращает *ControlCode
219 Возвращает CharCode
```

<a id="sym-935896"></a>

## FAsyncAutomationDriver::Initialize

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 222 · function

```
void FAsyncAutomationDriver::Initialize()
```

AST · строки 222–286

```
224 Операция — #define AddControlCode(DisplayCharacter, ControlCharacter) CharactersToControlCodes.Add(DisplayCharacter, ControlCharacter);
225 Вызывает AddControlCode('@', 0)
226 Вызывает AddControlCode('A', 1)
227 Вызывает AddControlCode('B', 2)
228 Вызывает AddControlCode('C', 3)
229 Вызывает AddControlCode('D', 4)
230 Вызывает AddControlCode('E', 5)
231 Вызывает AddControlCode('F', 6)
232 Вызывает AddControlCode('G', 7)
233 Вызывает AddControlCode('H', 8)
234 Вызывает AddControlCode('I', 9)
235 Вызывает AddControlCode('J', 10)
236 Вызывает AddControlCode('K', 11)
237 Вызывает AddControlCode('L', 12)
238 Вызывает AddControlCode('M', 13)
239 Вызывает AddControlCode('N', 14)
240 Вызывает AddControlCode('O', 15)
241 Вызывает AddControlCode('P', 16)
242 Вызывает AddControlCode('Q', 17)
243 Вызывает AddControlCode('R', 18)
244 Вызывает AddControlCode('S', 19)
245 Вызывает AddControlCode('T', 20)
246 Вызывает AddControlCode('U', 21)
247 Вызывает AddControlCode('V', 22)
248 Вызывает AddControlCode('W', 23)
249 Вызывает AddControlCode('X', 24)
250 Вызывает AddControlCode('Y', 25)
251 Вызывает AddControlCode('Z', 26)
253 Вызывает AddControlCode('a', 1)
254 Вызывает AddControlCode('b', 2)
255 Вызывает AddControlCode('c', 3)
256 Вызывает AddControlCode('d', 4)
257 Вызывает AddControlCode('e', 5)
258 Вызывает AddControlCode('f', 6)
259 Вызывает AddControlCode('g', 7)
260 Вызывает AddControlCode('h', 8)
261 Вызывает AddControlCode('i', 9)
262 Вызывает AddControlCode('j', 10)
263 Вызывает AddControlCode('k', 11)
264 Вызывает AddControlCode('l', 12)
265 Вызывает AddControlCode('m', 13)
266 Вызывает AddControlCode('n', 14)
267 Вызывает AddControlCode('o', 15)
268 Вызывает AddControlCode('p', 16)
269 Вызывает AddControlCode('q', 17)
270 Вызывает AddControlCode('r', 18)
271 Вызывает AddControlCode('s', 19)
272 Вызывает AddControlCode('t', 20)
273 Вызывает AddControlCode('u', 21)
274 Вызывает AddControlCode('v', 22)
275 Вызывает AddControlCode('w', 23)
276 Вызывает AddControlCode('x', 24)
277 Вызывает AddControlCode('y', 25)
278 Вызывает AddControlCode('z', 26)
280 Вызывает AddControlCode('[', 27)
281 Вызывает AddControlCode('\\', 28)
282 Вызывает AddControlCode(']', 29)
283 Вызывает AddControlCode('^', 30)
284 Вызывает AddControlCode('_', 31)
285 Операция — #undef AddControlCode
```

<a id="sym-935897"></a>

## FAsyncAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 288 · function

```
TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> FAsyncAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication)
```

AST · строки 288–297

```
291 Объявляет — TSharedRef<FAsyncAutomationDriver, ESPMode::ThreadSafe> Instance = MakeShareable(new FAsyncAutomationDriver( AutomatedApplication, MakeShareable(new FDriverConfiguration())));
295 Вызывает Instance->Initialize()
296 Возвращает Instance
```

<a id="sym-935898"></a>

## FAsyncAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 299 · function

```
TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> FAsyncAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication,const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration)
```

AST · строки 299–306

```
303 Возвращает MakeShareable(new FAsyncAutomationDriver( AutomatedApplication, Configuration))
```

<a id="sym-935899"></a>

## FAutomationDriver::~FAutomationDriver

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 309 · function

```
FAutomationDriver::~FAutomationDriver()
```

AST · строки 309–312

```
310 Пустое тело функции.
```

<a id="sym-935900"></a>

## FAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 314 · function

```
bool FAutomationDriver::Wait(FTimespan Timespan)
```

AST · строки 314–319

```
316 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = CreateSequence();
317 Вызывает Sequence->Actions().Wait(MoveTemp(Timespan))
318 Возвращает Sequence->Perform()
```

<a id="sym-935901"></a>

## FAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 321 · function

```
bool FAutomationDriver::Wait(const FDriverWaitDelegate & Delegate)
```

AST · строки 321–326

```
323 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = CreateSequence();
324 Вызывает Sequence->Actions().Wait(Delegate)
325 Возвращает Sequence->Perform()
```

<a id="sym-935902"></a>

## FAutomationDriver::CreateSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 328 · function

```
TSharedRef<IDriverSequence,ESPMode::ThreadSafe> FAutomationDriver::CreateSequence()
```

AST · строки 328–334

```
330 Возвращает FDriverSequenceFactory::Create(FActionSequenceFactory::Create( SharedThis(this), AsyncDriver, Application))
```

<a id="sym-935903"></a>

## FAutomationDriver::GetCursorPosition

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 336 · function

```
FVector2D FAutomationDriver::GetCursorPosition() const
```

AST · строки 336–349

```
338 Объявляет — const TSharedRef<TPromise<FVector2D>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FVector2D>());
340 Вызывает AsyncTask( ENamedThreads::GameThread, [Promise]() { Promise->SetValue(FSlateApplication::Get().GetCursorPos()); } )
348 Возвращает Promise->GetFuture().Get()
```

<a id="sym-935904"></a>

## FAutomationDriver::GetCursorPosition::__anone4bdf05e0302

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 343 · function

```
FAutomationDriver::GetCursorPosition::__anone4bdf05e0302()
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [Promise]
344 Вызывает Promise->SetValue(FSlateApplication::Get().GetCursorPos())
```

<a id="sym-935905"></a>

## FAutomationDriver::GetModifierKeys

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 351 · function

```
FModifierKeysState FAutomationDriver::GetModifierKeys() const
```

AST · строки 351–364

```
353 Объявляет — const TSharedRef<TPromise<FModifierKeysState>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FModifierKeysState>());
355 Вызывает AsyncTask( ENamedThreads::GameThread, [Promise]() { Promise->SetValue(FSlateApplication::Get().GetModifierKeys()); } )
363 Возвращает Promise->GetFuture().Get()
```

<a id="sym-935906"></a>

## FAutomationDriver::GetModifierKeys::__anone4bdf05e0402

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 358 · function

```
FAutomationDriver::GetModifierKeys::__anone4bdf05e0402()
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [Promise]
359 Вызывает Promise->SetValue(FSlateApplication::Get().GetModifierKeys())
```

<a id="sym-935907"></a>

## FAutomationDriver::FindElement

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 366 · function

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> FAutomationDriver::FindElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 366–371

```
368 Возвращает FDriverElementFactory::Create( SharedThis(this), ElementLocator)
```

<a id="sym-935908"></a>

## FAutomationDriver::FindElements

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 373 · function

```
TSharedRef<IDriverElementCollection,ESPMode::ThreadSafe> FAutomationDriver::FindElements(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 373–378

```
375 Возвращает FDriverElementCollectionFactory::Create( SharedThis(this), ElementLocator)
```

<a id="sym-935909"></a>

## FAutomationDriver::GetConfiguration

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 380 · function

```
TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> FAutomationDriver::GetConfiguration() const
```

Возвращает результат AsyncDriver->GetConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает AsyncDriver->GetConfiguration()
```

<a id="sym-935910"></a>

## FAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 385 · function

```
void FAutomationDriver::TrackPress(int32 KeyCode,int32 CharCode)
```

Передаёт управление AsyncDriver->TrackPress с аргументами KeyCode, CharCode. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает AsyncDriver->TrackPress(KeyCode, CharCode)
```

<a id="sym-935911"></a>

## FAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 390 · function

```
void FAutomationDriver::TrackPress(EMouseButtons::Type Button)
```

Передаёт управление AsyncDriver->TrackPress с аргументами Button. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает AsyncDriver->TrackPress(Button)
```

<a id="sym-935912"></a>

## FAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 395 · function

```
void FAutomationDriver::TrackRelease(int32 KeyCode,int32 CharCode)
```

Передаёт управление AsyncDriver->TrackRelease с аргументами KeyCode, CharCode. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает AsyncDriver->TrackRelease(KeyCode, CharCode)
```

<a id="sym-935913"></a>

## FAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 400 · function

```
void FAutomationDriver::TrackRelease(EMouseButtons::Type Button)
```

Передаёт управление AsyncDriver->TrackRelease с аргументами Button. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает AsyncDriver->TrackRelease(Button)
```

<a id="sym-935914"></a>

## FAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 405 · function

```
bool FAutomationDriver::IsPressed(int32 KeyCode,int32 CharCode) const
```

Возвращает результат AsyncDriver->IsPressed с аргументами KeyCode, CharCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает AsyncDriver->IsPressed(KeyCode, CharCode)
```

<a id="sym-935915"></a>

## FAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 410 · function

```
bool FAutomationDriver::IsPressed(EMouseButtons::Type Button) const
```

Возвращает результат AsyncDriver->IsPressed с аргументами Button. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает AsyncDriver->IsPressed(Button)
```

<a id="sym-935916"></a>

## FAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 415 · function

```
TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication)
```

AST · строки 415–421

```
418 Возвращает MakeShareable(new FAutomationDriver( AutomatedApplication, FAsyncAutomationDriverFactory::Create(AutomatedApplication)))
```

<a id="sym-935917"></a>

## FAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.cpp, строка 423 · function

```
TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication,const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration)
```

AST · строки 423–430

```
427 Возвращает MakeShareable(new FAutomationDriver( AutomatedApplication, FAsyncAutomationDriverFactory::Create(AutomatedApplication, Configuration)))
```

<a id="sym-935918"></a>

## FAsyncAutomationDriver::~FAsyncAutomationDriver

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 26 · prototype

```
FAsyncAutomationDriver::~FAsyncAutomationDriver()
```

[Разбор связанной реализации](symbols-0936.md#sym-935876)

<a id="sym-935919"></a>

## FAsyncAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 28 · prototype

```
TAsyncResult<bool> FAsyncAutomationDriver::Wait(FTimespan Timespan)
```

[Разбор связанной реализации](symbols-0936.md#sym-935879)

<a id="sym-935920"></a>

## FAsyncAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 29 · prototype

```
TAsyncResult<bool> FAsyncAutomationDriver::Wait(const FDriverWaitDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0936.md#sym-935880)

<a id="sym-935921"></a>

## FAsyncAutomationDriver::CreateSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 31 · prototype

```
TSharedRef<IAsyncDriverSequence,ESPMode::ThreadSafe> FAsyncAutomationDriver::CreateSequence()
```

[Разбор связанной реализации](symbols-0936.md#sym-935881)

<a id="sym-935922"></a>

## FAsyncAutomationDriver::GetCursorPosition

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 33 · prototype

```
TAsyncResult<FVector2D> FAsyncAutomationDriver::GetCursorPosition() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935882)

<a id="sym-935923"></a>

## FAsyncAutomationDriver::GetModifierKeys

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 35 · prototype

```
TAsyncResult<FModifierKeysState> FAsyncAutomationDriver::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935884)

<a id="sym-935924"></a>

## FAsyncAutomationDriver::FindElement

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 37 · prototype

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> FAsyncAutomationDriver::FindElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935886)

<a id="sym-935925"></a>

## FAsyncAutomationDriver::FindElements

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 39 · prototype

```
TSharedRef<IAsyncDriverElementCollection,ESPMode::ThreadSafe> FAsyncAutomationDriver::FindElements(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935887)

<a id="sym-935926"></a>

## FAsyncAutomationDriver::GetConfiguration

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 41 · prototype

```
TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> FAsyncAutomationDriver::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935888)

<a id="sym-935927"></a>

## FAsyncAutomationDriver::PinActionSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 48 · prototype

```
bool FAsyncAutomationDriver::PinActionSequence(const TSharedPtr<IAsyncActionSequence,ESPMode::ThreadSafe> & Sequence)
```

[Разбор связанной реализации](symbols-0936.md#sym-935877)

Комментарий исходника

```
Saves a shared pointer to the action sequence object to ensure it remains in memory until execution is complete.
@param Sequence shared pointer to the action sequence.
@return true if the pointer has been saved successfully; false if another pinned sequence is currently being executed.
```

<a id="sym-935928"></a>

## FAsyncAutomationDriver::UnpinActionSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 55 · prototype

```
bool FAsyncAutomationDriver::UnpinActionSequence(const TSharedPtr<IAsyncActionSequence,ESPMode::ThreadSafe> & Sequence)
```

[Разбор связанной реализации](symbols-0936.md#sym-935878)

Комментарий исходника

```
Resets an internally stored shared pointer to the previously pinned action sequence object so that it can be deleted.
@param Sequence shared pointer to the action sequence.
@return true if the pointer has been reset successfully; false if the provided sequence hasn't been pinned previously or if it is still executing
```

<a id="sym-935929"></a>

## FAsyncAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 59 · prototype

```
void FAsyncAutomationDriver::TrackPress(int32 KeyCode,int32 CharCode)
```

[Разбор связанной реализации](symbols-0936.md#sym-935889)

<a id="sym-935930"></a>

## FAsyncAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 60 · prototype

```
void FAsyncAutomationDriver::TrackPress(EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0936.md#sym-935890)

<a id="sym-935931"></a>

## FAsyncAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 62 · prototype

```
void FAsyncAutomationDriver::TrackRelease(int32 KeyCode,int32 CharCode)
```

[Разбор связанной реализации](symbols-0936.md#sym-935891)

<a id="sym-935932"></a>

## FAsyncAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 63 · prototype

```
void FAsyncAutomationDriver::TrackRelease(EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0936.md#sym-935892)

<a id="sym-935933"></a>

## FAsyncAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 65 · prototype

```
bool FAsyncAutomationDriver::IsPressed(int32 KeyCode,int32 CharCode) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935893)

<a id="sym-935934"></a>

## FAsyncAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 66 · prototype

```
bool FAsyncAutomationDriver::IsPressed(EMouseButtons::Type Button) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935894)

<a id="sym-935935"></a>

## FAsyncAutomationDriver::ProcessCharacterForControlCodes

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 68 · prototype

```
int32 FAsyncAutomationDriver::ProcessCharacterForControlCodes(int32 CharCode) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935895)

<a id="sym-935936"></a>

## FAsyncAutomationDriver::FAsyncAutomationDriver

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 72 · function

```
FAsyncAutomationDriver::FAsyncAutomationDriver(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & InApplication,const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & InConfiguration)
```

AST · строки 72–77

```
75 Инициализирует — : Application(InApplication) , Configuration(InConfiguration)
77 Пустое тело функции.
```

<a id="sym-935937"></a>

## FAsyncAutomationDriver::Initialize

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 79 · prototype

```
void FAsyncAutomationDriver::Initialize()
```

[Разбор связанной реализации](symbols-0936.md#sym-935896)

<a id="sym-935938"></a>

## FAsyncAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 100 · prototype

```
TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> FAsyncAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication)
```

[Разбор связанной реализации](symbols-0936.md#sym-935897)

<a id="sym-935939"></a>

## FAsyncAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 103 · prototype

```
TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> FAsyncAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication,const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration)
```

[Разбор связанной реализации](symbols-0936.md#sym-935898)

<a id="sym-935940"></a>

## FAutomationDriver::~FAutomationDriver

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 117 · prototype

```
FAutomationDriver::~FAutomationDriver()
```

[Разбор связанной реализации](symbols-0936.md#sym-935899)

<a id="sym-935941"></a>

## FAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 119 · prototype

```
bool FAutomationDriver::Wait(FTimespan Timespan)
```

[Разбор связанной реализации](symbols-0936.md#sym-935900)

<a id="sym-935942"></a>

## FAutomationDriver::Wait

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 120 · prototype

```
bool FAutomationDriver::Wait(const FDriverWaitDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0936.md#sym-935901)

<a id="sym-935943"></a>

## FAutomationDriver::CreateSequence

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 122 · prototype

```
TSharedRef<IDriverSequence,ESPMode::ThreadSafe> FAutomationDriver::CreateSequence()
```

[Разбор связанной реализации](symbols-0936.md#sym-935902)

<a id="sym-935944"></a>

## FAutomationDriver::GetCursorPosition

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 124 · prototype

```
FVector2D FAutomationDriver::GetCursorPosition() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935903)

<a id="sym-935945"></a>

## FAutomationDriver::GetModifierKeys

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 126 · prototype

```
FModifierKeysState FAutomationDriver::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935905)

<a id="sym-935946"></a>

## FAutomationDriver::FindElement

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 128 · prototype

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> FAutomationDriver::FindElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935907)

<a id="sym-935947"></a>

## FAutomationDriver::FindElements

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 130 · prototype

```
TSharedRef<IDriverElementCollection,ESPMode::ThreadSafe> FAutomationDriver::FindElements(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935908)

<a id="sym-935948"></a>

## FAutomationDriver::GetConfiguration

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 132 · prototype

```
TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> FAutomationDriver::GetConfiguration() const
```

[Разбор связанной реализации](symbols-0936.md#sym-935909)

<a id="sym-935949"></a>

## FAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 136 · prototype

```
void FAutomationDriver::TrackPress(int32 KeyCode,int32 CharCode)
```

[Разбор связанной реализации](symbols-0936.md#sym-935910)

<a id="sym-935950"></a>

## FAutomationDriver::TrackPress

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 137 · prototype

```
void FAutomationDriver::TrackPress(EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0936.md#sym-935911)

<a id="sym-935951"></a>

## FAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 139 · prototype

```
void FAutomationDriver::TrackRelease(int32 KeyCode,int32 CharCode)
```

[Разбор связанной реализации](symbols-0936.md#sym-935912)

<a id="sym-935952"></a>

## FAutomationDriver::TrackRelease

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 140 · prototype

```
void FAutomationDriver::TrackRelease(EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0936.md#sym-935913)

<a id="sym-935953"></a>

## FAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 142 · prototype

```
bool FAutomationDriver::IsPressed(int32 KeyCode,int32 CharCode) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935914)

<a id="sym-935954"></a>

## FAutomationDriver::IsPressed

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 143 · prototype

```
bool FAutomationDriver::IsPressed(EMouseButtons::Type Button) const
```

[Разбор связанной реализации](symbols-0936.md#sym-935915)

<a id="sym-935955"></a>

## FAutomationDriver::FAutomationDriver

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 147 · function

```
FAutomationDriver::FAutomationDriver(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & InApplication,const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & InAsyncDriver)
```

AST · строки 147–152

```
150 Инициализирует — : Application(InApplication) , AsyncDriver(InAsyncDriver)
152 Пустое тело функции.
```

<a id="sym-935956"></a>

## FAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 166 · prototype

```
TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication)
```

[Разбор связанной реализации](symbols-0936.md#sym-935916)

<a id="sym-935957"></a>

## FAutomationDriverFactory::Create

Source/Developer/AutomationDriver/Private/AutomationDriver.h, строка 169 · prototype

```
TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverFactory::Create(const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & AutomatedApplication,const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration)
```

[Разбор связанной реализации](symbols-0936.md#sym-935917)

<a id="sym-935958"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAutomationDriver)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-935959"></a>

## FAutomationDriverLogging::TooManyElementsFound

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 9 · function

```
void FAutomationDriverLogging::TooManyElementsFound(const TArray<TSharedRef<IApplicationElement>> & Elements)
```

AST · строки 9–18

```
11 Вызывает UE_LOGF(LogAutomationDriver, Error, "Multiple elements found when 1 was expected\nExpected 1\n   Found %d", Elements.Num())
13 Цикл — for (int32 Index = 0; Index < Elements.Num(); Index++)
15   Объявляет — const TSharedRef<IApplicationElement>& Element = Elements[Index];
16   Вызывает UE_LOGF(LogAutomationDriver, Error, "    [%d] -> %ls", Index, *Element->ToDebugString())
```

<a id="sym-935960"></a>

## FAutomationDriverLogging::CannotFindElement

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 20 · function

```
void FAutomationDriverLogging::CannotFindElement(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 20–28

```
22 Вызывает UE_LOGF(LogAutomationDriver, Error, "Failed to locate element")
24 Если (ElementLocator.IsValid())
26   Вызывает UE_LOGF(LogAutomationDriver, Error, "    %ls", *ElementLocator->ToDebugString())
```

<a id="sym-935961"></a>

## FAutomationDriverLogging::ElementNotVisible

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 30 · function

```
void FAutomationDriverLogging::ElementNotVisible(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 30–42

```
32 Вызывает UE_LOGF(LogAutomationDriver, Error, "Failed to locate visible element")
34 Если (ElementLocator.IsValid())
36   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but not visible: %ls", *ElementLocator->ToDebugString())
38 Иначе
40   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but not visible")
```

<a id="sym-935962"></a>

## FAutomationDriverLogging::ElementNotInteractable

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 44 · function

```
void FAutomationDriverLogging::ElementNotInteractable(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 44–56

```
46 Вызывает UE_LOGF(LogAutomationDriver, Error, "Failed to locate interactable element")
48 Если (ElementLocator.IsValid())
50   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but not interactable: %ls", *ElementLocator->ToDebugString())
52 Иначе
54   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but not interactable")
```

<a id="sym-935963"></a>

## FAutomationDriverLogging::ElementHasNoWindow

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 58 · function

```
void FAutomationDriverLogging::ElementHasNoWindow(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 58–70

```
60 Вызывает UE_LOGF(LogAutomationDriver, Error, "Failed to locate window hosting element")
62 Если (ElementLocator.IsValid())
64   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but no window is associated with it: %ls", *ElementLocator->ToDebugString())
66 Иначе
68   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but no window is associated with it")
```

<a id="sym-935964"></a>

## FAutomationDriverLogging::CannotClickUnhoveredElement

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 72 · function

```
void FAutomationDriverLogging::CannotClickUnhoveredElement(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 72–84

```
74 Вызывает UE_LOGF(LogAutomationDriver, Error, "Failed to click element")
76 Если (ElementLocator.IsValid())
78   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but not located under the cursor: %ls", *ElementLocator->ToDebugString())
80 Иначе
82   Вызывает UE_LOGF(LogAutomationDriver, Error, "    Element found but not located under the cursor")
```

<a id="sym-935965"></a>

## FAutomationDriverLogging::CannotExecuteMultipleActionSequencesInParallel

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 86 · function

```
void FAutomationDriverLogging::CannotExecuteMultipleActionSequencesInParallel()
```

Передаёт управление UE_LOGF с аргументами LogAutomationDriver, Error, "Parallel execution of multiple action sequences is not supported". Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает UE_LOGF(LogAutomationDriver, Error, "Parallel execution of multiple action sequences is not supported")
```

<a id="sym-935966"></a>

## FAutomationDriverLogging::CannotUnpinActionSequenceIfNotPinned

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 91 · function

```
void FAutomationDriverLogging::CannotUnpinActionSequenceIfNotPinned()
```

Передаёт управление UE_LOGF с аргументами LogAutomationDriver, Error, "Cannot unpin action sequence if it's not pinned". Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает UE_LOGF(LogAutomationDriver, Error, "Cannot unpin action sequence if it's not pinned")
```

<a id="sym-935967"></a>

## FAutomationDriverLogging::CannotUnpinActionSequenceIfExecuting

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.cpp, строка 96 · function

```
void FAutomationDriverLogging::CannotUnpinActionSequenceIfExecuting()
```

Передаёт управление UE_LOGF с аргументами LogAutomationDriver, Error, "Cannot unpin action sequence if it's still executing". Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает UE_LOGF(LogAutomationDriver, Error, "Cannot unpin action sequence if it's still executing")
```

<a id="sym-935968"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutomationDriver,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-935969"></a>

## FAutomationDriverLogging::TooManyElementsFound

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 15 · prototype

```
void FAutomationDriverLogging::TooManyElementsFound(const TArray<TSharedRef<IApplicationElement>> & Elements)
```

[Разбор связанной реализации](symbols-0936.md#sym-935959)

<a id="sym-935970"></a>

## FAutomationDriverLogging::CannotFindElement

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 17 · prototype

```
void FAutomationDriverLogging::CannotFindElement(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935960)

<a id="sym-935971"></a>

## FAutomationDriverLogging::ElementNotVisible

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 19 · prototype

```
void FAutomationDriverLogging::ElementNotVisible(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935961)

<a id="sym-935972"></a>

## FAutomationDriverLogging::ElementNotInteractable

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 21 · prototype

```
void FAutomationDriverLogging::ElementNotInteractable(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935962)

<a id="sym-935973"></a>

## FAutomationDriverLogging::ElementHasNoWindow

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 23 · prototype

```
void FAutomationDriverLogging::ElementHasNoWindow(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935963)

<a id="sym-935974"></a>

## FAutomationDriverLogging::CannotClickUnhoveredElement

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 25 · prototype

```
void FAutomationDriverLogging::CannotClickUnhoveredElement(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0936.md#sym-935964)

<a id="sym-935975"></a>

## FAutomationDriverLogging::CannotExecuteMultipleActionSequencesInParallel

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 27 · prototype

```
void FAutomationDriverLogging::CannotExecuteMultipleActionSequencesInParallel()
```

[Разбор связанной реализации](symbols-0936.md#sym-935965)

<a id="sym-935976"></a>

## FAutomationDriverLogging::CannotUnpinActionSequenceIfNotPinned

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 29 · prototype

```
void FAutomationDriverLogging::CannotUnpinActionSequenceIfNotPinned()
```

[Разбор связанной реализации](symbols-0936.md#sym-935966)

<a id="sym-935977"></a>

## FAutomationDriverLogging::CannotUnpinActionSequenceIfExecuting

Source/Developer/AutomationDriver/Private/AutomationDriverLogging.h, строка 31 · prototype

```
void FAutomationDriverLogging::CannotUnpinActionSequenceIfExecuting()
```

[Разбор связанной реализации](symbols-0936.md#sym-935967)

<a id="sym-935978"></a>

## FAutomationDriverModule::StartupModule

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 14 · function

```
void FAutomationDriverModule::StartupModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-935979"></a>

## FAutomationDriverModule::ShutdownModule

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 19 · function

```
void FAutomationDriverModule::ShutdownModule()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-935980"></a>

## FAutomationDriverModule::CreateDriver

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 24 · function

```
TSharedRef<IAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverModule::CreateDriver() const
```

AST · строки 24–27

```
26 Возвращает FAutomationDriverFactory::Create(AutomatedApplication.ToSharedRef())
```

<a id="sym-935981"></a>

## FAutomationDriverModule::CreateDriver

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 29 · function

```
TSharedRef<IAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverModule::CreateDriver(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration) const
```

AST · строки 29–32

```
31 Возвращает FAutomationDriverFactory::Create(AutomatedApplication.ToSharedRef(), Configuration)
```

<a id="sym-935982"></a>

## FAutomationDriverModule::CreateAsyncDriver

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 34 · function

```
TSharedRef<IAsyncAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverModule::CreateAsyncDriver() const
```

AST · строки 34–37

```
36 Возвращает FAsyncAutomationDriverFactory::Create(AutomatedApplication.ToSharedRef())
```

<a id="sym-935983"></a>

## FAutomationDriverModule::CreateAsyncDriver

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 39 · function

```
TSharedRef<IAsyncAutomationDriver,ESPMode::ThreadSafe> FAutomationDriverModule::CreateAsyncDriver(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration) const
```

AST · строки 39–42

```
41 Возвращает FAsyncAutomationDriverFactory::Create(AutomatedApplication.ToSharedRef(), Configuration)
```

<a id="sym-935984"></a>

## FAutomationDriverModule::IsEnabled

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 44 · function

```
bool FAutomationDriverModule::IsEnabled() const
```

Возвращает результат AutomatedApplication.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает AutomatedApplication.IsValid()
```

<a id="sym-935985"></a>

## FAutomationDriverModule::Enable

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 49 · function

```
void FAutomationDriverModule::Enable()
```

AST · строки 49–68

```
51 Если (IsEnabled())
53   Завершает вызов без значения
56 Записывает в RealApplication значение FSlateApplication::Get().GetPlatformApplication()
57 Записывает в RealMessageHandler значение RealApplication->GetMessageHandler()
59 Записывает в AutomatedApplication значение FAutomatedApplicationFactory::Create( RealApplication.ToSharedRef(), FPassThroughMessageHandlerFactoryFactory::Create())
63 Если (AutomatedApplication.IsValid())
65   Вызывает FSlateApplication::Get().SetPlatformApplication(AutomatedApplication.ToSharedRef())
66   Вызывает AutomatedApplication->AllowPlatformMessageHandling()
```

<a id="sym-935986"></a>

## FAutomationDriverModule::Disable

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 70 · function

```
void FAutomationDriverModule::Disable()
```

AST · строки 70–96

```
72 Если (!IsEnabled())
74   Завершает вызов без значения
77 Вызывает AutomatedApplication->DisablePlatformMessageHandling()
79 Ветка препроцессора — #if WITH_ACCESSIBILITY
81   Объявляет — FGenericAccessibleUserRegistry& UserRegistry = AutomatedApplication->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
82   Вызывает UserRegistry.UnregisterUser(FGenericAccessibleUserRegistry::GetPrimaryUserIndex())
85 Вызывает FSlateApplication::Get().SetPlatformApplication(RealApplication.ToSharedRef())
86 Вызывает RealApplication->SetMessageHandler(RealMessageHandler.ToSharedRef())
88 Вызывает AutomatedApplication.Reset()
92 Вызывает FSlateApplication::Get().UsePlatformCursorForCursorUser(true)
94 Вызывает RealApplication.Reset()
95 Вызывает RealMessageHandler.Reset()
```

<a id="sym-935987"></a>

## IMPLEMENT_MODULE

Source/Developer/AutomationDriver/Private/AutomationDriverModule.cpp, строка 105 · prototype

```
IMPLEMENT_MODULE(FAutomationDriverModule,AutomationDriver)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-935988"></a>

## FDriverElementExtensions::LocateSingleElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 20 · function

```
TSharedPtr<IApplicationElement> FDriverElementExtensions::LocateSingleElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 20–37

```
22 Вызывает check(IsInGameThread())
24 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
25 Вызывает ElementLocator->Locate(Elements)
27 Если (Elements.Num() > 1)
29   Возвращает nullptr
31 Иначе
31   Если (Elements.Num() == 0)
33     Возвращает nullptr
36 Возвращает Elements[0]
```

<a id="sym-935989"></a>

## FDriverElementExtensions::CanFocus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 42 · function

```
bool FDriverElementExtensions::CanFocus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 42–52

```
44 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
46 Если (!Element.IsValid())
48   Возвращает false
51 Возвращает Element->CanFocus()
```

<a id="sym-935990"></a>

## FDriverElementExtensions::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 54 · function

```
bool FDriverElementExtensions::IsFocused(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 54–64

```
56 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
58 Если (!Element.IsValid())
60   Возвращает false
63 Возвращает Element->IsFocused()
```

<a id="sym-935991"></a>

## FDriverElementExtensions::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 66 · function

```
bool FDriverElementExtensions::IsFocused(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,uint32 UserIndex)
```

AST · строки 66–76

```
68 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
70 Если (!Element.IsValid())
72   Возвращает false
75 Возвращает Element->IsFocused(UserIndex)
```

<a id="sym-935992"></a>

## FDriverElementExtensions::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 78 · function

```
bool FDriverElementExtensions::HasFocusedDescendants(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 78–88

```
80 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
82 Если (!Element.IsValid())
84   Возвращает false
87 Возвращает Element->HasFocusedDescendants()
```

<a id="sym-935993"></a>

## FDriverElementExtensions::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 90 · function

```
bool FDriverElementExtensions::HasFocusedDescendants(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,uint32 UserIndex)
```

AST · строки 90–100

```
92 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
94 Если (!Element.IsValid())
96   Возвращает false
99 Возвращает Element->HasFocusedDescendants(UserIndex)
```

<a id="sym-935994"></a>

## FDriverElementExtensions::Exists

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 102 · function

```
bool FDriverElementExtensions::Exists(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 102–105

```
104 Возвращает LocateSingleElement(ElementLocator).IsValid()
```

<a id="sym-935995"></a>

## FDriverElementExtensions::IsChecked

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 107 · function

```
bool FDriverElementExtensions::IsChecked(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 107–117

```
109 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
111 Если (!Element.IsValid())
113   Возвращает false
116 Возвращает Element->IsChecked()
```

<a id="sym-935996"></a>

## FDriverElementExtensions::IsInteractable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 119 · function

```
bool FDriverElementExtensions::IsInteractable(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 119–129

```
121 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
123 Если (!Element.IsValid())
125   Возвращает false
128 Возвращает Element->IsInteractable()
```

<a id="sym-935997"></a>

## FDriverElementExtensions::IsHovered

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 131 · function

```
bool FDriverElementExtensions::IsHovered(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 131–141

```
133 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
135 Если (!Element.IsValid())
137   Возвращает false
140 Возвращает Element->IsHovered()
```

<a id="sym-935998"></a>

## FDriverElementExtensions::IsVisible

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 143 · function

```
bool FDriverElementExtensions::IsVisible(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 143–153

```
145 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
147 Если (!Element.IsValid())
149   Возвращает false
152 Возвращает Element->IsVisible()
```

<a id="sym-935999"></a>

## FDriverElementExtensions::IsScrollable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 155 · function

```
bool FDriverElementExtensions::IsScrollable(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 155–165

```
157 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
159 Если (!Element.IsValid())
161   Возвращает false
164 Возвращает Element->IsScrollable()
```

<a id="sym-936000"></a>

## FDriverElementExtensions::IsScrolledToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 167 · function

```
bool FDriverElementExtensions::IsScrolledToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 167–177

```
169 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
171 Если (!Element.IsValid())
173   Возвращает false
176 Возвращает Element->IsScrolledToBeginning()
```

