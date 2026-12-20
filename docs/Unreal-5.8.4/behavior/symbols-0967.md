# Записи 966001–967000

[По модулям](README.md) · [Предыдущий том](symbols-0966.md) · [Следующий том](symbols-0968.md)

<a id="sym-966001"></a>

## USourceControlHelpers::CopyFileUnderSourceControl

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 539 · prototype

```
UE_API bool USourceControlHelpers::CopyFileUnderSourceControl(const FString & InDestFile,const FString & InSourceFile,const FText & InFileDescription,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0966.md#sym-965490)

Комментарий исходника

```
Helper function to copy a file into our 'source controlled' directories, handling checkout/add etc.
@note	Blocks until action is complete. Older C++ only version of CopyFile().

@param	InDestFile			The path to the destination file
@param	InSourceFile		The path to the source file
@param	InFileDescription	Description of the file to display to the user, e.g. "Text" or "Image"
@param	OutFailReason		Text describing why the operation failed
@return	Success or failure of the operation
```

<a id="sym-966002"></a>

## USourceControlHelpers::QueryFileState

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 551 · prototype

```
UE_API FSourceControlState USourceControlHelpers::QueryFileState(const FString & InFile,bool bSilent=false,bool bUseSourceControlStateCache=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965473)

Комментарий исходника

```
Use currently set source control provider to query a file's source control state.
@note	Blocks until action is complete.

@param	InFile			The file to query - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent			if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@return	Source control state - see USourceControlState. It will have bIsValid set to false if
		it could not have its values set.
```

<a id="sym-966003"></a>

## USourceControlHelpers::QueryFileStates

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 554 · prototype

```
UE_API TArray<FSourceControlState> USourceControlHelpers::QueryFileStates(TArray<FString> InFiles,bool bSilent=false,bool bUseSourceControlStateCache=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965471)

<a id="sym-966004"></a>

## USourceControlHelpers::DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 557 · prototype

```
USourceControlHelpers::DECLARE_DYNAMIC_DELEGATE_OneParam(FQueryFileStateDelegate,FSourceControlState,FileStateOut)
```

Явное объявление · строки 557–557

```
Объявляет одноадресный делегат. Аргументы объявления — (FQueryFileStateDelegate,FSourceControlState,FileStateOut). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-966005"></a>

## USourceControlHelpers::AsyncQueryFileState

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 566 · prototype

```
UE_API void USourceControlHelpers::AsyncQueryFileState(FQueryFileStateDelegate FileStateCallback,const FString & InFile,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965477)

Комментарий исходника

```
Query the source control state of the specified file, asynchronously.

@param	FileStateCallback Source control state - see USourceControlState. It will have bIsValid set to false if it could not have its values set.
@param	InFile			  The file to query - can be either fully qualified path, relative path, long package name, asset path or export text path (often stored on clipboard)
@param	bSilent			  if false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
```

<a id="sym-966006"></a>

## USourceControlHelpers::AsyncQueryFileStates

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 568 · prototype

```
UE_API void USourceControlHelpers::AsyncQueryFileStates(FQueryFileStateDelegate FileStateCallback,TArray<FString> InFiles,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965475)

<a id="sym-966007"></a>

## USourceControlHelpers::GetFilesInDepotAtPath

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 581 · prototype

```
UE_API bool USourceControlHelpers::GetFilesInDepotAtPath(const FString & Path,TArray<FString> & OutFilesList,bool bIncludeDeleted=false,bool bSilent=false,bool bIsFileRegexSearch=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965478)

Комментарий исходника

```
Use currently set source control provider to query the list of files in the depot under a certain path.
@note	Blocks until action is complete.

@param	Path				The path which we want to query the list of files from.
@param	OutFilesList		An array containing the list of files under the queried path.
@param	bIncludeDeleted		Include files that have been deleted from the depot.
@param	bSilent				If false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@param	bIsFileRegexSearch	If false, it is a folder search. If true, it is a file regex search
@return	Success or failure of the operation
```

<a id="sym-966008"></a>

## USourceControlHelpers::GetFilesInDepotAtPaths

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 594 · prototype

```
UE_API bool USourceControlHelpers::GetFilesInDepotAtPaths(const TArray<FString> & Paths,TArray<FString> & OutFilesList,bool bIncludeDeleted=false,bool bSilent=false,bool bIsFileRegexSearch=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965479)

Комментарий исходника

```
Use currently set source control provider to query the list of files in the depot under a list of paths.
@note	Blocks until action is complete.

@param	Paths				The paths which we want to query the list of files from.
@param	OutFilesList		An array containing the list of files under the queried path.
@param	bIncludeDeleted		Include files that have been deleted from the depot.
@param	bSilent				If false (default) then write out any error info to the Log. Any error text can be retrieved by LastErrorMsg() regardless.
@param	bIsFileRegexSearch	If false, it is a folder search. If true, it is a file regex search
@return	Success or failure of the operation
```

<a id="sym-966009"></a>

## USourceControlHelpers::PackageFilename

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 601 · prototype

```
UE_API FString USourceControlHelpers::PackageFilename(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-0966.md#sym-965481)

Комментарий исходника

```
Helper function to get a filename for a package name.
@param	InPackageName	The package name to get the filename for
@return the filename
```

<a id="sym-966010"></a>

## USourceControlHelpers::PackageFilename

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 608 · prototype

```
UE_API FString USourceControlHelpers::PackageFilename(const UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0966.md#sym-965482)

Комментарий исходника

```
Helper function to get a filename for a package.
@param	InPackage	The package to get the filename for
@return the filename
```

<a id="sym-966011"></a>

## USourceControlHelpers::PackageFilenames

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 615 · prototype

```
UE_API TArray<FString> USourceControlHelpers::PackageFilenames(const TArray<FString> & InPackageNames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965484)

Комментарий исходника

```
Helper function to convert package name array into a filename array.
@param	InPackageNames	The package name array
@return an array of filenames
```

<a id="sym-966012"></a>

## USourceControlHelpers::PackageFilenames

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 622 · prototype

```
UE_API TArray<FString> USourceControlHelpers::PackageFilenames(const TArray<UPackage * > & InPackages)
```

[Разбор связанной реализации](symbols-0966.md#sym-965483)

Комментарий исходника

```
Helper function to convert package array into filename array.
@param	InPackages	The package array
@return an array of filenames
```

<a id="sym-966013"></a>

## USourceControlHelpers::AbsoluteFilenames

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 629 · prototype

```
UE_API TArray<FString> USourceControlHelpers::AbsoluteFilenames(const TArray<FString> & InFileNames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965485)

Комментарий исходника

```
Helper function to convert a filename array to absolute paths.
@param	InFileNames	The filename array
@return an array of filenames, transformed into absolute paths
```

<a id="sym-966014"></a>

## USourceControlHelpers::AnnotateFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 639 · prototype

```
UE_API bool USourceControlHelpers::AnnotateFile(ISourceControlProvider & InProvider,const FString & InLabel,const FString & InFile,TArray<FAnnotationLine> & OutLines)
```

[Разбор связанной реализации](symbols-0966.md#sym-965487)

Комментарий исходника

```
Helper function to annotate a file using a label
@param	InProvider	The provider to use
@param	InLabel		The label to use to retrieve the file
@param	InFile		The file to annotate
@param	OutLines	Output array of annotated lines
@returns true if successful
```

<a id="sym-966015"></a>

## USourceControlHelpers::AnnotateFile

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 649 · prototype

```
UE_API bool USourceControlHelpers::AnnotateFile(ISourceControlProvider & InProvider,int32 InCheckInIdentifier,const FString & InFile,TArray<FAnnotationLine> & OutLines)
```

[Разбор связанной реализации](symbols-0966.md#sym-965488)

Комментарий исходника

```
Helper function to annotate a file using a changelist/checkin identifier
@param	InProvider				The provider to use
@param	InCheckInIdentifier		The changelist/checkin identifier to use to retrieve the file
@param	InFile					The file to annotate
@param	OutLines				Output array of annotated lines
@returns true if successful
```

<a id="sym-966016"></a>

## USourceControlHelpers::BranchPackage

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 659 · prototype

```
UE_API bool USourceControlHelpers::BranchPackage(UPackage * DestPackage,UPackage * SourcePackage,EStateCacheUsage::Type StateCacheUsage=EStateCacheUsage::ForceUpdate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965493)

Комментарий исходника

```
Helper function to branch/integrate packages from one location to another maintaining
a relationship between the files in source control (when possible)
@param	DestPackage			The destination package
@param	SourcePackage		The source package
@Param	StateCacheUsage		Whether to use the source control state cache
@return true if the file packages were successfully branched.
```

<a id="sym-966017"></a>

## USourceControlHelpers::CopyPackage

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 668 · prototype

```
UE_API bool USourceControlHelpers::CopyPackage(UPackage * DestPackage,UPackage * SourcePackage,EStateCacheUsage::Type StateCacheUsage=EStateCacheUsage::ForceUpdate)
```

[Разбор связанной реализации](symbols-0966.md#sym-965494)

Комментарий исходника

```
Helper function to copy a package from one location to another
@param	DestPackage             The destination package
@param	SourcePackage           The source package
@Param	StateCacheUsage         Whether to use the source control state cache
@return true if the file packages were successfully branched.
```

<a id="sym-966018"></a>

## USourceControlHelpers::GetSettingsIni

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 674 · prototype

```
UE_API const FString & USourceControlHelpers::GetSettingsIni()
```

[Разбор связанной реализации](symbols-0966.md#sym-965495)

Комментарий исходника

```
Helper function to get the ini filename for storing source control settings
@return the filename
```

<a id="sym-966019"></a>

## USourceControlHelpers::GetGlobalSettingsIni

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 680 · prototype

```
UE_API const FString & USourceControlHelpers::GetGlobalSettingsIni()
```

[Разбор связанной реализации](symbols-0966.md#sym-965496)

Комментарий исходника

```
Helper function to get the ini filename for storing global source control settings
@return the filename
```

<a id="sym-966020"></a>

## USourceControlHelpers::GetAssetData

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 686 · prototype

```
UE_API bool USourceControlHelpers::GetAssetData(const FString & InFileName,const FString & InPackageName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies=nullptr)
```

[Разбор связанной реализации](symbols-0966.md#sym-965499)

Комментарий исходника

```
Helper function to retrieve the FAssetData associated with a given file
@return Whether the asset data could be retrieved or not
```

<a id="sym-966021"></a>

## USourceControlHelpers::GetAssetData

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 692 · prototype

```
UE_API bool USourceControlHelpers::GetAssetData(const FString & InFileName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies=nullptr)
```

[Разбор связанной реализации](symbols-0966.md#sym-965497)

Комментарий исходника

```
Helper function to retrieve the FAssetData associated with a given file
@return Whether the asset data could be retrieved or not
```

<a id="sym-966022"></a>

## USourceControlHelpers::GetAssetDataFromPackage

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 698 · prototype

```
UE_API bool USourceControlHelpers::GetAssetDataFromPackage(const FString & InPackageName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies=nullptr)
```

[Разбор связанной реализации](symbols-0966.md#sym-965498)

Комментарий исходника

```
Helper function to retrieve the FAssetData associated with a given package name
@return Whether the asset data could be retrieved or not
```

<a id="sym-966023"></a>

## USourceControlHelpers::GetAssetDataFromFileHistory

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 704 · prototype

```
UE_API bool USourceControlHelpers::GetAssetDataFromFileHistory(const FString & InFileName,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies=nullptr,int64 MaxFetchSize=-1)
```

[Разбор связанной реализации](symbols-0966.md#sym-965500)

Комментарий исходника

```
Helper function to get the asset data from a file's history
Note: will not query history to prevent recursion
```

<a id="sym-966024"></a>

## USourceControlHelpers::GetAssetDataFromFileHistory

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 710 · prototype

```
UE_API bool USourceControlHelpers::GetAssetDataFromFileHistory(FSourceControlStatePtr InSourceControlState,TArray<FAssetData> & OutAssets,TArray<FName> * OutDependencies=nullptr,int64 MaxFetchSize=-1)
```

[Разбор связанной реализации](symbols-0966.md#sym-965501)

Комментарий исходника

```
Helper function to get the asset data from a file's history
Note: will not query history to prevent recursion
```

<a id="sym-966025"></a>

## USourceControlHelpers::ListRevertablePackages

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 715 · prototype

```
UE_API bool USourceControlHelpers::ListRevertablePackages(TArray<FString> & OutRevertablePackageNames)
```

[Разбор связанной реализации](symbols-0966.md#sym-965459)

Комментарий исходника

```
Find packages that can be reverted in Source Control locations
```

<a id="sym-966026"></a>

## USourceControlHelpers::GetSourceControlLocations

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 722 · prototype

```
UE_API TArray<FString> USourceControlHelpers::GetSourceControlLocations(const bool bContentOnly=false)
```

[Разбор связанной реализации](symbols-0966.md#sym-965458)

Комментарий исходника

```
Get the list of files and directories that source control should check when looking for changes.

@param	bContentOnly	True to only include content directories.
```

<a id="sym-966027"></a>

## FScopedSourceControl::FScopedSourceControl

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 735 · prototype

```
UE_API FScopedSourceControl::FScopedSourceControl()
```

[Разбор связанной реализации](symbols-0966.md#sym-965502)

Комментарий исходника

```
Constructor; Initializes Source Control Provider
```

<a id="sym-966028"></a>

## FScopedSourceControl::~FScopedSourceControl

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 738 · prototype

```
UE_API FScopedSourceControl::~FScopedSourceControl()
```

[Разбор связанной реализации](symbols-0966.md#sym-965503)

Комментарий исходника

```
Destructor; Closes Source Control Provider
```

<a id="sym-966029"></a>

## FScopedSourceControl::GetProvider

Source/Developer/SourceControl/Public/SourceControlHelpers.h, строка 741 · prototype

```
UE_API ISourceControlProvider & FScopedSourceControl::GetProvider()
```

[Разбор связанной реализации](symbols-0966.md#sym-965504)

Комментарий исходника

```
Get the provider we are using
```

<a id="sym-966030"></a>

## FSourceControlInitSettings::FSourceControlInitSettings

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 42 · prototype

```
UE_API FSourceControlInitSettings::FSourceControlInitSettings(EBehavior Behavior)
```

[Разбор связанной реализации](symbols-0966.md#sym-965505)

<a id="sym-966031"></a>

## FSourceControlInitSettings::FSourceControlInitSettings

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 43 · prototype

```
UE_API FSourceControlInitSettings::FSourceControlInitSettings(EBehavior Behavior,ECmdLineFlags CmdLineFlags)
```

[Разбор связанной реализации](symbols-0966.md#sym-965506)

<a id="sym-966032"></a>

## FSourceControlInitSettings::~FSourceControlInitSettings

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 44 · prototype

```
FSourceControlInitSettings::~FSourceControlInitSettings()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966033"></a>

## FSourceControlInitSettings::SetConfigBehavior

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 46 · prototype

```
UE_API void FSourceControlInitSettings::SetConfigBehavior(EConfigBehavior Behavior)
```

[Разбор связанной реализации](symbols-0966.md#sym-965507)

<a id="sym-966034"></a>

## FSourceControlInitSettings::CanWriteToConfigFile

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 48 · prototype

```
UE_API bool FSourceControlInitSettings::CanWriteToConfigFile() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965508)

<a id="sym-966035"></a>

## FSourceControlInitSettings::CanReadFromConfigFile

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 49 · prototype

```
UE_API bool FSourceControlInitSettings::CanReadFromConfigFile() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965509)

<a id="sym-966036"></a>

## FSourceControlInitSettings::AddSetting

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 51 · prototype

```
UE_API void FSourceControlInitSettings::AddSetting(FStringView SettingName,FStringView SettingValue)
```

[Разбор связанной реализации](symbols-0966.md#sym-965510)

<a id="sym-966037"></a>

## FSourceControlInitSettings::OverrideSetting

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 52 · prototype

```
UE_API void FSourceControlInitSettings::OverrideSetting(FStringView SettingName,FString & InOutSettingValue)
```

[Разбор связанной реализации](symbols-0966.md#sym-965511)

<a id="sym-966038"></a>

## FSourceControlInitSettings::HasOverrides

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 54 · prototype

```
UE_API bool FSourceControlInitSettings::HasOverrides() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965512)

<a id="sym-966039"></a>

## FSourceControlInitSettings::IsOverridden

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 55 · prototype

```
UE_API bool FSourceControlInitSettings::IsOverridden(FStringView SettingName) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965513)

<a id="sym-966040"></a>

## FSourceControlInitSettings::SetCmdLineFlags

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 57 · prototype

```
UE_API void FSourceControlInitSettings::SetCmdLineFlags(ECmdLineFlags Flags)
```

[Разбор связанной реализации](symbols-0966.md#sym-965514)

<a id="sym-966041"></a>

## FSourceControlInitSettings::ShouldReadFromCmdLine

Source/Developer/SourceControl/Public/SourceControlInitSettings.h, строка 58 · prototype

```
UE_API bool FSourceControlInitSettings::ShouldReadFromCmdLine() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965515)

<a id="sym-966042"></a>

## FSourceControlOperationBase::FSourceControlOperationBase

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 22 · prototype

```
EFlags FSourceControlOperationBase::FSourceControlOperationBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966043"></a>

## FSourceControlOperationBase::~FSourceControlOperationBase

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 23 · prototype

```
FSourceControlOperationBase::~FSourceControlOperationBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966044"></a>

## FSourceControlOperationBase::GetResultInfo

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 26 · function

```
const FSourceControlResultInfo & FSourceControlOperationBase::GetResultInfo() const
```

Границы Ctags · строки 26–29

```
28 Возвращает ResultInfo
```

<a id="sym-966045"></a>

## FSourceControlOperationBase::AddInfoMessge

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 32 · function

```
void FSourceControlOperationBase::AddInfoMessge(const FText & InInfo)
```

Передаёт управление ResultInfo.InfoMessages.Add с аргументами InInfo. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает ResultInfo.InfoMessages.Add(InInfo)
```

<a id="sym-966046"></a>

## FSourceControlOperationBase::AddErrorMessge

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 38 · function

```
void FSourceControlOperationBase::AddErrorMessge(const FText & InError)
```

Передаёт управление ResultInfo.ErrorMessages.Add с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает ResultInfo.ErrorMessages.Add(InError)
```

<a id="sym-966047"></a>

## FSourceControlOperationBase::AddTag

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 44 · function

```
void FSourceControlOperationBase::AddTag(const FString & InTag)
```

Передаёт управление ResultInfo.Tags.Add с аргументами InTag. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает ResultInfo.Tags.Add(InTag)
```

<a id="sym-966048"></a>

## FSourceControlOperationBase::AppendResultInfo

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 53 · function

```
void FSourceControlOperationBase::AppendResultInfo(const FSourceControlResultInfo & InResultInfo)
```

Передаёт управление ResultInfo.Append с аргументами InResultInfo. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ResultInfo.Append(InResultInfo)
```

<a id="sym-966049"></a>

## FSourceControlOperationBase::SetEnableErrorLogging

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 58 · function

```
void FSourceControlOperationBase::SetEnableErrorLogging(bool bEnabled)
```

AST · строки 58–68

```
60 Если (bEnabled)
62   Вызывает EnumRemoveFlags(Flags, EFlags::DisableErrorLogging)
64 Иначе
66   Вызывает EnumAddFlags(Flags, EFlags::DisableErrorLogging)
```

<a id="sym-966050"></a>

## FSourceControlOperationBase::ShouldLogErrors

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 70 · function

```
bool FSourceControlOperationBase::ShouldLogErrors() const
```

AST · строки 70–73

```
72 Возвращает !EnumHasAllFlags(Flags, EFlags::DisableErrorLogging)
```

<a id="sym-966051"></a>

## FSourceControlOperationBase::SetEnableInfoLogging

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 75 · function

```
void FSourceControlOperationBase::SetEnableInfoLogging(bool bEnabled)
```

AST · строки 75–85

```
77 Если (bEnabled)
79   Вызывает EnumRemoveFlags(Flags, EFlags::DisableInfoLogging)
81 Иначе
83   Вызывает EnumAddFlags(Flags, EFlags::DisableInfoLogging)
```

<a id="sym-966052"></a>

## FSourceControlOperationBase::ShouldLogInfos

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 87 · function

```
bool FSourceControlOperationBase::ShouldLogInfos() const
```

AST · строки 87–90

```
89 Возвращает !EnumHasAllFlags(Flags, EFlags::DisableInfoLogging)
```

<a id="sym-966053"></a>

## ENUM_CLASS_FLAGS

Source/Developer/SourceControl/Public/SourceControlOperationBase.h, строка 98 · prototype

```
ENUM_CLASS_FLAGS(FSourceControlOperationBase::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-966054"></a>

## FConnect::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 32 · function

```
FName FConnect::GetName() const
```

AST · строки 32–35

```
34 Возвращает "Connect"
```

<a id="sym-966055"></a>

## FConnect::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 37 · function

```
FText FConnect::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_Connecting", "Connecting to Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("SourceControl_Connecting", "Connecting to Revision Control...")
```

<a id="sym-966056"></a>

## FConnect::GetPassword

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 42 · function

```
const FString & FConnect::GetPassword() const
```

Границы Ctags · строки 42–45

```
44 Возвращает Password
```

<a id="sym-966057"></a>

## FConnect::SetPassword

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 47 · function

```
void FConnect::SetPassword(const FString & InPassword)
```

Выполняет присваивание Password из InPassword. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Password значение InPassword
```

<a id="sym-966058"></a>

## FConnect::GetErrorText

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 52 · function

```
const FText & FConnect::GetErrorText() const
```

Границы Ctags · строки 52–55

```
54 Возвращает OutErrorText
```

<a id="sym-966059"></a>

## FConnect::SetErrorText

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 57 · function

```
void FConnect::SetErrorText(const FText & InErrorText)
```

Выполняет присваивание OutErrorText из InErrorText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в OutErrorText значение InErrorText
```

<a id="sym-966060"></a>

## FCheckIn::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 77 · function

```
FName FCheckIn::GetName() const
```

AST · строки 77–80

```
79 Возвращает "CheckIn"
```

<a id="sym-966061"></a>

## FCheckIn::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 82 · function

```
FText FCheckIn::GetInProgressString() const
```

AST · строки 82–85

```
84 Возвращает LOCTEXT("SourceControl_CheckIn", "Checking file(s) into Revision Control...")
```

<a id="sym-966062"></a>

## FCheckIn::SetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 87 · function

```
void FCheckIn::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в Description значение InDescription
```

<a id="sym-966063"></a>

## FCheckIn::GetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 92 · function

```
const FText & FCheckIn::GetDescription() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Description
```

<a id="sym-966064"></a>

## FCheckIn::SetSuccessMessage

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 97 · function

```
void FCheckIn::SetSuccessMessage(const FText & InSuccessMessage)
```

Выполняет присваивание SuccessMessage из InSuccessMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в SuccessMessage значение InSuccessMessage
```

<a id="sym-966065"></a>

## FCheckIn::GetSuccessMessage

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 102 · function

```
const FText & FCheckIn::GetSuccessMessage() const
```

Границы Ctags · строки 102–105

```
104 Возвращает SuccessMessage
```

<a id="sym-966066"></a>

## FCheckIn::SetKeepCheckedOut

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 107 · function

```
void FCheckIn::SetKeepCheckedOut(const bool bInKeepCheckedOut)
```

Выполняет присваивание bKeepCheckedOut из bInKeepCheckedOut. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в bKeepCheckedOut значение bInKeepCheckedOut
```

<a id="sym-966067"></a>

## FCheckIn::GetKeepCheckedOut

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 112 · function

```
bool FCheckIn::GetKeepCheckedOut()
```

AST · строки 112–115

```
114 Возвращает bKeepCheckedOut
```

<a id="sym-966068"></a>

## FCheckOut::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 135 · function

```
FName FCheckOut::GetName() const
```

AST · строки 135–138

```
137 Возвращает "CheckOut"
```

<a id="sym-966069"></a>

## FCheckOut::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 140 · function

```
FText FCheckOut::GetInProgressString() const
```

AST · строки 140–143

```
142 Возвращает LOCTEXT("SourceControl_CheckOut", "Checking file(s) out of Revision Control...")
```

<a id="sym-966070"></a>

## FGetFileList::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 159 · function

```
FName FGetFileList::GetName() const
```

AST · строки 159–162

```
161 Возвращает "GetFileList"
```

<a id="sym-966071"></a>

## FGetFileList::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 164 · function

```
FText FGetFileList::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetFileList", "Getting file list out of Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LOCTEXT("SourceControl_GetFileList", "Getting file list out of Revision Control...")
```

<a id="sym-966072"></a>

## FGetFileList::SetIncludeDeleted

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 169 · function

```
void FGetFileList::SetIncludeDeleted(const bool bInIncludeDeleted)
```

Выполняет присваивание bIncludeDeleted из bInIncludeDeleted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в bIncludeDeleted значение bInIncludeDeleted
```

<a id="sym-966073"></a>

## FGetFileList::GetIncludeDeleted

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 174 · function

```
bool FGetFileList::GetIncludeDeleted()
```

AST · строки 174–177

```
176 Возвращает bIncludeDeleted
```

<a id="sym-966074"></a>

## FGetFileList::SetQuiet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 179 · function

```
void FGetFileList::SetQuiet(bool bInQuiet)
```

Выполняет присваивание bForceQuiet из bInQuiet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в bForceQuiet значение bInQuiet
```

<a id="sym-966075"></a>

## FGetFileList::ShouldBeQuiet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 184 · function

```
bool FGetFileList::ShouldBeQuiet() const
```

AST · строки 184–187

```
186 Возвращает bForceQuiet
```

<a id="sym-966076"></a>

## FGetFileList::SetMethodUsed

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 189 · function

```
void FGetFileList::SetMethodUsed(const EGetFileListMethod & InMethodUsed)
```

Выполняет присваивание MethodUsed из InMethodUsed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в MethodUsed значение InMethodUsed
```

<a id="sym-966077"></a>

## FGetFileList::GetMethodUsed

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 194 · function

```
EGetFileListMethod FGetFileList::GetMethodUsed()
```

AST · строки 194–197

```
196 Возвращает MethodUsed
```

<a id="sym-966078"></a>

## FGetFileList::GetFilesList

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 199 · function

```
const TArray<FString> & FGetFileList::GetFilesList() const
```

Границы Ctags · строки 199–202

```
201 Возвращает FilesList
```

<a id="sym-966079"></a>

## FGetFileList::SetFilesList

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 204 · function

```
void FGetFileList::SetFilesList(TArray<FString> && InFilesList)
```

AST · строки 204–207

```
206 Записывает в FilesList значение MoveTemp(InFilesList)
```

<a id="sym-966080"></a>

## FGetFileList::GetSearchPatterns

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 209 · function

```
const TArray<FString> & FGetFileList::GetSearchPatterns() const
```

Границы Ctags · строки 209–212

```
211 Возвращает SearchPatterns
```

<a id="sym-966081"></a>

## FGetFileList::SetSearchPattern

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 214 · function

```
void FGetFileList::SetSearchPattern(const TArray<FString> & InSearchPatterns)
```

Выполняет присваивание SearchPatterns из InSearchPatterns. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–217

```
216 Записывает в SearchPatterns значение InSearchPatterns
```

<a id="sym-966082"></a>

## FMarkForAdd::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 243 · function

```
FName FMarkForAdd::GetName() const
```

AST · строки 243–246

```
245 Возвращает "MarkForAdd"
```

<a id="sym-966083"></a>

## FMarkForAdd::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 248 · function

```
FText FMarkForAdd::GetInProgressString() const
```

AST · строки 248–251

```
250 Возвращает LOCTEXT("SourceControl_Add", "Adding file(s) to Revision Control...")
```

<a id="sym-966084"></a>

## FDelete::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 261 · function

```
FName FDelete::GetName() const
```

AST · строки 261–264

```
263 Возвращает "Delete"
```

<a id="sym-966085"></a>

## FDelete::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 266 · function

```
FText FDelete::GetInProgressString() const
```

AST · строки 266–269

```
268 Возвращает LOCTEXT("SourceControl_Delete", "Deleting file(s) from Revision Control...")
```

<a id="sym-966086"></a>

## FRevert::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 279 · function

```
FName FRevert::GetName() const
```

AST · строки 279–282

```
281 Возвращает "Revert"
```

<a id="sym-966087"></a>

## FRevert::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 284 · function

```
FText FRevert::GetInProgressString() const
```

AST · строки 284–287

```
286 Возвращает LOCTEXT("SourceControl_Revert", "Reverting file(s) in Revision Control...")
```

<a id="sym-966088"></a>

## FRevert::SetSoftRevert

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 289 · function

```
void FRevert::SetSoftRevert(const bool bInSoftRevert)
```

Выполняет присваивание bIsSoftRevert из bInSoftRevert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–292

```
291 Записывает в bIsSoftRevert значение bInSoftRevert
```

<a id="sym-966089"></a>

## FRevert::IsSoftRevert

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 294 · function

```
bool FRevert::IsSoftRevert() const
```

AST · строки 294–297

```
296 Возвращает bIsSoftRevert
```

<a id="sym-966090"></a>

## FRevert::SetRevertAll

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 299 · function

```
void FRevert::SetRevertAll(const bool bInRevertAll)
```

Выполняет присваивание bIsRevertAll из bInRevertAll. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в bIsRevertAll значение bInRevertAll
```

<a id="sym-966091"></a>

## FRevert::IsRevertAll

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 304 · function

```
bool FRevert::IsRevertAll() const
```

AST · строки 304–307

```
306 Возвращает bIsRevertAll
```

<a id="sym-966092"></a>

## FRevert::ShouldDeleteNewFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 309 · function

```
bool FRevert::ShouldDeleteNewFiles() const
```

Возвращает результат USourceControlPreferences::ShouldDeleteNewFilesOnRevert без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает USourceControlPreferences::ShouldDeleteNewFilesOnRevert()
```

<a id="sym-966093"></a>

## FRevert::GetDeletedFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 314 · function

```
const TArray<FString> & FRevert::GetDeletedFiles() const
```

Границы Ctags · строки 314–314

```
314 Возвращает DeletedFiles
```

<a id="sym-966094"></a>

## FRevert::AddDeletedFile

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 316 · function

```
void FRevert::AddDeletedFile(const FString & InDeletedFile)
```

Передаёт управление DeletedFiles.Add с аргументами InDeletedFile. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает DeletedFiles.Add(InDeletedFile)
```

<a id="sym-966095"></a>

## FSyncPreview::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 334 · function

```
FName FSyncPreview::GetName() const
```

AST · строки 334–337

```
336 Возвращает "SyncPreview"
```

<a id="sym-966096"></a>

## FSyncPreview::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 339 · function

```
FText FSyncPreview::GetInProgressString() const
```

AST · строки 339–342

```
341 Возвращает LOCTEXT("SourceControl_SyncPreview", "Previewing sync file(s) from Revision Control...")
```

<a id="sym-966097"></a>

## FSyncPreview::SetRevision

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 344 · function

```
void FSyncPreview::SetRevision(const FString & InRevision)
```

Выполняет присваивание Revision из InRevision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в Revision значение InRevision
```

<a id="sym-966098"></a>

## FSyncPreview::GetRevision

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 349 · function

```
const FString & FSyncPreview::GetRevision() const
```

Границы Ctags · строки 349–352

```
351 Возвращает Revision
```

<a id="sym-966099"></a>

## FSyncPreview::SetHeadRevisionFlag

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 354 · function

```
void FSyncPreview::SetHeadRevisionFlag(const bool bInHeadRevision)
```

Выполняет присваивание bHeadRevision из bInHeadRevision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 354–357

```
356 Записывает в bHeadRevision значение bInHeadRevision
```

<a id="sym-966100"></a>

## FSyncPreview::IsHeadRevisionFlagSet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 359 · function

```
bool FSyncPreview::IsHeadRevisionFlagSet() const
```

AST · строки 359–362

```
361 Возвращает bHeadRevision
```

<a id="sym-966101"></a>

## FSyncPreview::SetTransferSize

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 364 · function

```
void FSyncPreview::SetTransferSize(const int64 InTransferSize)
```

Выполняет присваивание TransferSize из InTransferSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–367

```
366 Записывает в TransferSize значение InTransferSize
```

<a id="sym-966102"></a>

## FSyncPreview::GetTransferSize

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 369 · function

```
int64 FSyncPreview::GetTransferSize() const
```

AST · строки 369–372

```
371 Возвращает TransferSize
```

<a id="sym-966103"></a>

## FSyncPreview::SetAffectedFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 374 · function

```
void FSyncPreview::SetAffectedFiles(TArray<FString> && InAffectedFiles)
```

AST · строки 374–377

```
376 Записывает в AffectedFiles значение MoveTemp(InAffectedFiles)
```

<a id="sym-966104"></a>

## FSyncPreview::GetAffectedFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 379 · function

```
const TArray<FString> & FSyncPreview::GetAffectedFiles() const
```

Границы Ctags · строки 379–382

```
381 Возвращает AffectedFiles
```

<a id="sym-966105"></a>

## FSync::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 405 · function

```
FName FSync::GetName() const
```

AST · строки 405–408

```
407 Возвращает "Sync"
```

<a id="sym-966106"></a>

## FSync::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 410 · function

```
FText FSync::GetInProgressString() const
```

AST · строки 410–413

```
412 Возвращает LOCTEXT("SourceControl_Sync", "Syncing file(s) from Revision Control...")
```

<a id="sym-966107"></a>

## FSync::SetRevisionNumber

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 416 · function

```
void FSync::SetRevisionNumber(int32 InRevisionNumber)
```

AST · строки 416–419

```
418 Вызывает SetRevision(FString::Printf(TEXT("%d"), InRevisionNumber))
```

<a id="sym-966108"></a>

## FSync::SetRevision

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 420 · function

```
void FSync::SetRevision(const FString & InRevision)
```

Выполняет присваивание Revision из InRevision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–423

```
422 Записывает в Revision значение InRevision
```

<a id="sym-966109"></a>

## FSync::GetRevision

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 425 · function

```
const FString & FSync::GetRevision() const
```

Границы Ctags · строки 425–428

```
427 Возвращает Revision
```

<a id="sym-966110"></a>

## FSync::SetHeadRevisionFlag

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 430 · function

```
void FSync::SetHeadRevisionFlag(const bool bInHeadRevision)
```

Выполняет присваивание bHeadRevision из bInHeadRevision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в bHeadRevision значение bInHeadRevision
```

<a id="sym-966111"></a>

## FSync::IsHeadRevisionFlagSet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 435 · function

```
bool FSync::IsHeadRevisionFlagSet() const
```

AST · строки 435–438

```
437 Возвращает bHeadRevision
```

<a id="sym-966112"></a>

## FSync::SetForce

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 440 · function

```
void FSync::SetForce(const bool bInForce)
```

Выполняет присваивание bForce из bInForce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 440–443

```
442 Записывает в bForce значение bInForce
```

<a id="sym-966113"></a>

## FSync::IsForced

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 445 · function

```
bool FSync::IsForced() const
```

AST · строки 445–448

```
447 Возвращает bForce
```

<a id="sym-966114"></a>

## FSync::SetLastSyncedFlag

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 450 · function

```
void FSync::SetLastSyncedFlag(const bool bInLastSynced)
```

Выполняет присваивание bLastSynced из bInLastSynced. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 450–453

```
452 Записывает в bLastSynced значение bInLastSynced
```

<a id="sym-966115"></a>

## FSync::IsLastSyncedFlagSet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 455 · function

```
bool FSync::IsLastSyncedFlagSet() const
```

AST · строки 455–458

```
457 Возвращает bLastSynced
```

<a id="sym-966116"></a>

## FUpdateStatus::FUpdateStatus

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 480 · function

```
FUpdateStatus::FUpdateStatus()
```

AST · строки 480–490

```
481 Инициализирует — : bUpdateHistory(false) , bGetOpenedOnly(false) , bUpdateModifiedState(false) , bUpdateModifiedStateToLocalRevision(false) , bCheckingAllFiles(false) , bForceQuiet(false) , bForceUpdate(false) , bSetRequireDirPathEndWithSeparator(false)
489 Пустое тело функции.
```

<a id="sym-966117"></a>

## FUpdateStatus::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 493 · function

```
FName FUpdateStatus::GetName() const
```

AST · строки 493–496

```
495 Возвращает "UpdateStatus"
```

<a id="sym-966118"></a>

## FUpdateStatus::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 498 · function

```
FText FUpdateStatus::GetInProgressString() const
```

AST · строки 498–501

```
500 Возвращает LOCTEXT("SourceControl_Update", "Updating file(s) Revision Control status...")
```

<a id="sym-966119"></a>

## FUpdateStatus::SetUpdateHistory

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 503 · function

```
void FUpdateStatus::SetUpdateHistory(bool bInUpdateHistory)
```

Выполняет присваивание bUpdateHistory из bInUpdateHistory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 503–506

```
505 Записывает в bUpdateHistory значение bInUpdateHistory
```

<a id="sym-966120"></a>

## FUpdateStatus::SetGetOpenedOnly

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 508 · function

```
void FUpdateStatus::SetGetOpenedOnly(bool bInGetOpenedOnly)
```

Выполняет присваивание bGetOpenedOnly из bInGetOpenedOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–511

```
510 Записывает в bGetOpenedOnly значение bInGetOpenedOnly
```

<a id="sym-966121"></a>

## FUpdateStatus::SetUpdateModifiedState

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 513 · function

```
void FUpdateStatus::SetUpdateModifiedState(bool bInUpdateModifiedState)
```

Выполняет присваивание bUpdateModifiedState из bInUpdateModifiedState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 513–516

```
515 Записывает в bUpdateModifiedState значение bInUpdateModifiedState
```

<a id="sym-966122"></a>

## FUpdateStatus::SetUpdateModifiedStateToLocalRevision

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 518 · function

```
void FUpdateStatus::SetUpdateModifiedStateToLocalRevision(bool bInUpdateModifiedStateToLocalRevision)
```

Выполняет присваивание bUpdateModifiedStateToLocalRevision из bInUpdateModifiedStateToLocalRevision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 518–521

```
520 Записывает в bUpdateModifiedStateToLocalRevision значение bInUpdateModifiedStateToLocalRevision
```

<a id="sym-966123"></a>

## FUpdateStatus::SetCheckingAllFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 523 · function

```
void FUpdateStatus::SetCheckingAllFiles(bool bInCheckingAllFiles)
```

Выполняет присваивание bCheckingAllFiles из bInCheckingAllFiles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–526

```
525 Записывает в bCheckingAllFiles значение bInCheckingAllFiles
```

<a id="sym-966124"></a>

## FUpdateStatus::SetQuiet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 528 · function

```
void FUpdateStatus::SetQuiet(bool bInQuiet)
```

Выполняет присваивание bForceQuiet из bInQuiet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 528–531

```
530 Записывает в bForceQuiet значение bInQuiet
```

<a id="sym-966125"></a>

## FUpdateStatus::SetRequireDirPathEndWithSeparator

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 544 · function

```
void FUpdateStatus::SetRequireDirPathEndWithSeparator(bool bFlag)
```

Выполняет присваивание bSetRequireDirPathEndWithSeparator из bFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в bSetRequireDirPathEndWithSeparator значение bFlag
```

<a id="sym-966126"></a>

## FUpdateStatus::SetForceUpdate

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 549 · function

```
void FUpdateStatus::SetForceUpdate(const bool bInForceUpdate)
```

Выполняет присваивание bForceUpdate из bInForceUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в bForceUpdate значение bInForceUpdate
```

<a id="sym-966127"></a>

## FUpdateStatus::ShouldUpdateHistory

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 554 · function

```
bool FUpdateStatus::ShouldUpdateHistory() const
```

AST · строки 554–557

```
556 Возвращает bUpdateHistory
```

<a id="sym-966128"></a>

## FUpdateStatus::ShouldGetOpenedOnly

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 559 · function

```
bool FUpdateStatus::ShouldGetOpenedOnly() const
```

AST · строки 559–562

```
561 Возвращает bGetOpenedOnly
```

<a id="sym-966129"></a>

## FUpdateStatus::ShouldUpdateModifiedState

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 564 · function

```
bool FUpdateStatus::ShouldUpdateModifiedState() const
```

AST · строки 564–567

```
566 Возвращает bUpdateModifiedState
```

<a id="sym-966130"></a>

## FUpdateStatus::ShouldUpdateModifiedStateToLocalRevision

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 569 · function

```
bool FUpdateStatus::ShouldUpdateModifiedStateToLocalRevision() const
```

AST · строки 569–572

```
571 Возвращает bUpdateModifiedStateToLocalRevision
```

<a id="sym-966131"></a>

## FUpdateStatus::ShouldCheckAllFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 574 · function

```
bool FUpdateStatus::ShouldCheckAllFiles() const
```

AST · строки 574–577

```
576 Возвращает bCheckingAllFiles
```

<a id="sym-966132"></a>

## FUpdateStatus::ShouldBeQuiet

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 579 · function

```
bool FUpdateStatus::ShouldBeQuiet() const
```

AST · строки 579–582

```
581 Возвращает bForceQuiet
```

<a id="sym-966133"></a>

## FUpdateStatus::ShouldForceUpdate

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 584 · function

```
bool FUpdateStatus::ShouldForceUpdate() const
```

AST · строки 584–587

```
586 Возвращает bForceUpdate
```

<a id="sym-966134"></a>

## FUpdateStatus::IsDirectoryPath

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 600 · prototype

```
bool FUpdateStatus::IsDirectoryPath(const FString & Path) const
```

[Разбор связанной реализации](symbols-0966.md#sym-965627)

Комментарий исходника

```
Returns if the given path should be considered a directory or not.
If bSetRequireDirPathEndWithSeparator is not set (the default) then
we will poll the file system. However in some cases this can be very
slow, in which case bSetRequireDirPathEndWithSeparator can be set 
to true and we require that any directory path must be terminated
by a path separator (/ or \) so that we can tell by simply looking at
the path itself.
This is opt in behavior to avoid breaking existing 3rd party code that
relies on the default behavior.
```

<a id="sym-966135"></a>

## FCopy::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 635 · function

```
FName FCopy::GetName() const
```

AST · строки 635–638

```
637 Возвращает "Copy"
```

<a id="sym-966136"></a>

## FCopy::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 640 · function

```
FText FCopy::GetInProgressString() const
```

AST · строки 640–643

```
642 Возвращает LOCTEXT("SourceControl_Copy", "Copying file(s) in Revision Control...")
```

<a id="sym-966137"></a>

## FCopy::SetDestination

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 645 · function

```
void FCopy::SetDestination(const FString & InDestination)
```

Выполняет присваивание Destination из InDestination. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 645–648

```
647 Записывает в Destination значение InDestination
```

<a id="sym-966138"></a>

## FCopy::SetDestination

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 650 · function

```
void FCopy::SetDestination(FString && InDestination)
```

AST · строки 650–653

```
652 Записывает в Destination значение MoveTemp(InDestination)
```

<a id="sym-966139"></a>

## FCopy::GetDestination

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 655 · function

```
const FString & FCopy::GetDestination() const
```

Границы Ctags · строки 655–658

```
657 Возвращает Destination
```

<a id="sym-966140"></a>

## FResolve::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 690 · function

```
FName FResolve::GetName() const
```

AST · строки 690–693

```
692 Возвращает "Resolve"
```

<a id="sym-966141"></a>

## FResolve::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 695 · function

```
FText FResolve::GetInProgressString() const
```

AST · строки 695–698

```
697 Возвращает LOCTEXT("SourceControl_Resolve", "Resolving file(s) in Revision Control...")
```

<a id="sym-966142"></a>

## FGetPendingChangelists::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 708 · function

```
FName FGetPendingChangelists::GetName() const
```

AST · строки 708–711

```
710 Возвращает "GetPendingChangelists"
```

<a id="sym-966143"></a>

## FGetPendingChangelists::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 713 · function

```
FText FGetPendingChangelists::GetInProgressString() const
```

AST · строки 713–716

```
715 Возвращает LOCTEXT("SourceControl_GetPendingChangelists", "Retrieving pending changelist(s) from Revision Control...")
```

<a id="sym-966144"></a>

## FGetSubmittedChangelists::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 726 · function

```
FName FGetSubmittedChangelists::GetName() const
```

AST · строки 726–729

```
728 Возвращает "GetSubmittedChangelists"
```

<a id="sym-966145"></a>

## FGetSubmittedChangelists::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 731 · function

```
FText FGetSubmittedChangelists::GetInProgressString() const
```

AST · строки 731–734

```
733 Возвращает LOCTEXT("SourceControl_GetSubmittedChangelists", "Retrieving submitted changelist(s) from Revision Control...")
```

<a id="sym-966146"></a>

## FGetSubmittedChangelists::SetDateFromFilter

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 737 · function

```
void FGetSubmittedChangelists::SetDateFromFilter(const FDateTime & InDateFrom)
```

Выполняет присваивание DateFrom из InDateFrom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 737–740

```
739 Записывает в DateFrom значение InDateFrom
```

<a id="sym-966147"></a>

## FGetSubmittedChangelists::SetDateToFilter

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 742 · function

```
void FGetSubmittedChangelists::SetDateToFilter(const FDateTime & InDateTo)
```

Выполняет присваивание DateTo из InDateTo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 742–745

```
744 Записывает в DateTo значение InDateTo
```

<a id="sym-966148"></a>

## FGetSubmittedChangelists::SetOwnedFilter

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 747 · function

```
void FGetSubmittedChangelists::SetOwnedFilter(bool InOwned)
```

Выполняет присваивание Owned из InOwned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 747–750

```
749 Записывает в Owned значение InOwned
```

<a id="sym-966149"></a>

## FGetSubmittedChangelists::SetPaginationLimit

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 752 · function

```
void FGetSubmittedChangelists::SetPaginationLimit(int32 InLimit)
```

AST · строки 752–758

```
754 Если (InLimit > 0)
756   Записывает в PaginationLimit значение InLimit
```

<a id="sym-966150"></a>

## FGetSubmittedChangelists::SetPaginationOffset

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 760 · function

```
void FGetSubmittedChangelists::SetPaginationOffset(int32 InOffset)
```

AST · строки 760–766

```
762 Если (InOffset >= 0)
764   Записывает в PaginationOffset значение InOffset
```

<a id="sym-966151"></a>

## FGetSubmittedChangelists::ShouldFilterByDateFrom

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 768 · function

```
bool FGetSubmittedChangelists::ShouldFilterByDateFrom(FDateTime & OutDateFrom)
```

AST · строки 768–776

```
770 Если (DateFrom != FDateTime::MinValue())
772   Записывает в OutDateFrom значение DateFrom
773   Возвращает true
775 Возвращает false
```

<a id="sym-966152"></a>

## FGetSubmittedChangelists::ShouldFilterByDateTo

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 778 · function

```
bool FGetSubmittedChangelists::ShouldFilterByDateTo(FDateTime & OutDateTo)
```

AST · строки 778–786

```
780 Если (DateTo != FDateTime::MinValue())
782   Записывает в OutDateTo значение DateTo
783   Возвращает true
785 Возвращает false
```

<a id="sym-966153"></a>

## FGetSubmittedChangelists::ShouldFilterByOwned

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 788 · function

```
bool FGetSubmittedChangelists::ShouldFilterByOwned()
```

AST · строки 788–791

```
790 Возвращает Owned
```

<a id="sym-966154"></a>

## FGetSubmittedChangelists::ShouldUsePaginationLimit

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 793 · function

```
bool FGetSubmittedChangelists::ShouldUsePaginationLimit(int32 & OutPaginationLimit)
```

AST · строки 793–801

```
795 Если (PaginationLimit != -1)
797   Записывает в OutPaginationLimit значение PaginationLimit
798   Возвращает true
800 Возвращает false
```

<a id="sym-966155"></a>

## FGetSubmittedChangelists::ShouldUsePaginationOffset

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 803 · function

```
bool FGetSubmittedChangelists::ShouldUsePaginationOffset(int32 & OutPaginationOffset)
```

AST · строки 803–811

```
805 Если (PaginationOffset != -1)
807   Записывает в OutPaginationOffset значение PaginationOffset
808   Возвращает true
810 Возвращает false
```

<a id="sym-966156"></a>

## FGetSubmittedChangelists::SetBranch

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 814 · function

```
void FGetSubmittedChangelists::SetBranch(const FString & InBranch)
```

Выполняет присваивание Branch из InBranch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 814–817

```
816 Записывает в Branch значение InBranch
```

<a id="sym-966157"></a>

## FGetSubmittedChangelists::GetBranch

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 819 · function

```
const FString & FGetSubmittedChangelists::GetBranch()
```

Границы Ctags · строки 819–822

```
821 Возвращает Branch
```

<a id="sym-966158"></a>

## FGetSubmittedChangelists::GetSubmittedChangelists

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 824 · function

```
const TArray<FSourceControlChangelistRef> & FGetSubmittedChangelists::GetSubmittedChangelists() const
```

Границы Ctags · строки 824–824

```
824 Возвращает Changelists
```

<a id="sym-966159"></a>

## FGetSubmittedChangelists::AddSubmittedChangelist

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 826 · function

```
void FGetSubmittedChangelists::AddSubmittedChangelist(FSourceControlChangelistRef Changelist)
```

Передаёт управление Changelists.Add с аргументами Changelist. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает Changelists.Add(Changelist)
```

<a id="sym-966160"></a>

## FGetChangelistDetails::FGetChangelistDetails

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 850 · prototype

```
FGetChangelistDetails::FGetChangelistDetails()
```

Явное объявление · строки 850–850

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966161"></a>

## FGetChangelistDetails::FGetChangelistDetails

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 852 · function

```
FGetChangelistDetails::FGetChangelistDetails(FString && InChangelistNumber)
```

AST · строки 852–856

```
853 Инициализирует — : ChangelistNumber(MoveTemp(InChangelistNumber))
854 Пустое тело функции.
```

<a id="sym-966162"></a>

## FGetChangelistDetails::FGetChangelistDetails

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 858 · function

```
FGetChangelistDetails::FGetChangelistDetails(FStringView InChangelistNumber)
```

AST · строки 858–862

```
859 Инициализирует — : ChangelistNumber(InChangelistNumber)
860 Пустое тело функции.
```

<a id="sym-966163"></a>

## FGetChangelistDetails::~FGetChangelistDetails

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 864 · prototype

```
FGetChangelistDetails::~FGetChangelistDetails()
```

Явное объявление · строки 864–864

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966164"></a>

## FGetChangelistDetails::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 867 · function

```
FName FGetChangelistDetails::GetName() const
```

AST · строки 867–870

```
869 Возвращает "GetChangelistDetails"
```

<a id="sym-966165"></a>

## FGetChangelistDetails::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 872 · function

```
FText FGetChangelistDetails::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetChangelistDetails", "Retrieving changelist details from Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–875

```
874 Возвращает LOCTEXT("SourceControl_GetChangelistDetails", "Retrieving changelist details from Revision Control...")
```

<a id="sym-966166"></a>

## FGetChangelistDetails::GetChangelistNumber

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 877 · function

```
const FString & FGetChangelistDetails::GetChangelistNumber()
```

Границы Ctags · строки 877–877

```
877 Возвращает ChangelistNumber
```

<a id="sym-966167"></a>

## FGetChangelistDetails::GetChangelistDetails

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 879 · function

```
const TArray<TMap<FString,FString>> & FGetChangelistDetails::GetChangelistDetails()
```

Границы Ctags · строки 879–879

```
879 Возвращает OutChangelistDetails
```

<a id="sym-966168"></a>

## FGetChangelistDetails::SetChangelistNumber

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 881 · function

```
void FGetChangelistDetails::SetChangelistNumber(const FString & InChangelistNumber)
```

Выполняет присваивание ChangelistNumber из InChangelistNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 881–884

```
883 Записывает в ChangelistNumber значение InChangelistNumber
```

<a id="sym-966169"></a>

## FGetChangelistDetails::SetChangelistDetails

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 886 · function

```
void FGetChangelistDetails::SetChangelistDetails(TArray<TMap<FString,FString>> && InChangelistDetails)
```

AST · строки 886–889

```
888 Записывает в OutChangelistDetails значение MoveTemp(InChangelistDetails)
```

<a id="sym-966170"></a>

## FUpdatePendingChangelistsStatus::SetUpdateFilesStates

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 902 · function

```
void FUpdatePendingChangelistsStatus::SetUpdateFilesStates(bool bInUpdateFilesStates)
```

Выполняет присваивание bUpdateFilesStates из bInUpdateFilesStates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 902–905

```
904 Записывает в bUpdateFilesStates значение bInUpdateFilesStates
```

<a id="sym-966171"></a>

## FUpdatePendingChangelistsStatus::ShouldUpdateFilesStates

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 907 · function

```
bool FUpdatePendingChangelistsStatus::ShouldUpdateFilesStates() const
```

AST · строки 907–910

```
909 Возвращает bUpdateFilesStates
```

<a id="sym-966172"></a>

## FUpdatePendingChangelistsStatus::SetUpdateShelvedFilesStates

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 912 · function

```
void FUpdatePendingChangelistsStatus::SetUpdateShelvedFilesStates(bool bInUpdateShelvedFilesStates)
```

Выполняет присваивание bUpdateShelvedFilesStates из bInUpdateShelvedFilesStates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 912–915

```
914 Записывает в bUpdateShelvedFilesStates значение bInUpdateShelvedFilesStates
```

<a id="sym-966173"></a>

## FUpdatePendingChangelistsStatus::ShouldUpdateShelvedFilesStates

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 917 · function

```
bool FUpdatePendingChangelistsStatus::ShouldUpdateShelvedFilesStates() const
```

AST · строки 917–920

```
919 Возвращает bUpdateShelvedFilesStates
```

<a id="sym-966174"></a>

## FUpdatePendingChangelistsStatus::SetUpdateAllChangelists

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 922 · function

```
void FUpdatePendingChangelistsStatus::SetUpdateAllChangelists(bool bInUpdateAllChangelists)
```

AST · строки 922–926

```
924 Записывает в bUpdateAllChangelists значение bInUpdateAllChangelists
925 Вызывает ChangelistsToUpdate.Empty()
```

<a id="sym-966175"></a>

## FUpdatePendingChangelistsStatus::ShouldUpdateAllChangelists

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 928 · function

```
bool FUpdatePendingChangelistsStatus::ShouldUpdateAllChangelists() const
```

AST · строки 928–931

```
930 Возвращает bUpdateAllChangelists
```

<a id="sym-966176"></a>

## FUpdatePendingChangelistsStatus::SetChangelistsToUpdate

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 933 · function

```
void FUpdatePendingChangelistsStatus::SetChangelistsToUpdate(const TArray<FSourceControlChangelistRef> & InChangelistsToUpdate)
```

AST · строки 933–937

```
935 Записывает в ChangelistsToUpdate значение InChangelistsToUpdate
936 Записывает в bUpdateAllChangelists значение false
```

<a id="sym-966177"></a>

## FUpdatePendingChangelistsStatus::SetChangelistsToUpdate

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 939 · function

```
void FUpdatePendingChangelistsStatus::SetChangelistsToUpdate(const TArrayView<FSourceControlChangelistRef> & InChangelistsToUpdate)
```

AST · строки 939–943

```
941 Записывает в ChangelistsToUpdate значение InChangelistsToUpdate
942 Записывает в bUpdateAllChangelists значение false
```

<a id="sym-966178"></a>

## FUpdatePendingChangelistsStatus::GetChangelistsToUpdate

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 945 · function

```
const TArray<FSourceControlChangelistRef> & FUpdatePendingChangelistsStatus::GetChangelistsToUpdate() const
```

Границы Ctags · строки 945–948

```
947 Возвращает ChangelistsToUpdate
```

<a id="sym-966179"></a>

## FUpdatePendingChangelistsStatus::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 951 · function

```
FName FUpdatePendingChangelistsStatus::GetName() const
```

AST · строки 951–954

```
953 Возвращает "UpdateChangelistsStatus"
```

<a id="sym-966180"></a>

## FUpdatePendingChangelistsStatus::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 956 · function

```
FText FUpdatePendingChangelistsStatus::GetInProgressString() const
```

AST · строки 956–959

```
958 Возвращает LOCTEXT("SourceControl_UpdateChangelistsStatus", "Updating changelist(s) status from Revision Control...")
```

<a id="sym-966181"></a>

## FNewChangelist::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 975 · function

```
FName FNewChangelist::GetName() const
```

AST · строки 975–978

```
977 Возвращает "NewChangelist"
```

<a id="sym-966182"></a>

## FNewChangelist::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 980 · function

```
FText FNewChangelist::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_NewChangelist", "Creating new changelist from Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает LOCTEXT("SourceControl_NewChangelist", "Creating new changelist from Revision Control...")
```

<a id="sym-966183"></a>

## FNewChangelist::SetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 985 · function

```
void FNewChangelist::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 985–988

```
987 Записывает в Description значение InDescription
```

<a id="sym-966184"></a>

## FNewChangelist::GetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 990 · function

```
const FText & FNewChangelist::GetDescription() const
```

Границы Ctags · строки 990–993

```
992 Возвращает Description
```

<a id="sym-966185"></a>

## FNewChangelist::SetNewChangelist

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 995 · function

```
void FNewChangelist::SetNewChangelist(FSourceControlChangelistPtr InNewChangelist)
```

Выполняет присваивание NewChangelist из InNewChangelist. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 995–998

```
997 Записывает в NewChangelist значение InNewChangelist
```

<a id="sym-966186"></a>

## FNewChangelist::GetNewChangelist

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1000 · function

```
const FSourceControlChangelistPtr & FNewChangelist::GetNewChangelist() const
```

Границы Ctags · строки 1000–1003

```
1002 Возвращает NewChangelist
```

<a id="sym-966187"></a>

## FDeleteChangelist::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1017 · function

```
FName FDeleteChangelist::GetName() const
```

AST · строки 1017–1020

```
1019 Возвращает "DeleteChangelist"
```

<a id="sym-966188"></a>

## FDeleteChangelist::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1022 · function

```
FText FDeleteChangelist::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_DeleteChangelist", "Deleting a changelist from Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1025

```
1024 Возвращает LOCTEXT("SourceControl_DeleteChangelist", "Deleting a changelist from Revision Control...")
```

<a id="sym-966189"></a>

## FEditChangelist::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1034 · function

```
FName FEditChangelist::GetName() const
```

AST · строки 1034–1037

```
1036 Возвращает "EditChangelist"
```

<a id="sym-966190"></a>

## FEditChangelist::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1039 · function

```
FText FEditChangelist::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_EditChangelist", "Editing a changelist from Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает LOCTEXT("SourceControl_EditChangelist", "Editing a changelist from Revision Control...")
```

<a id="sym-966191"></a>

## FEditChangelist::SetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1044 · function

```
void FEditChangelist::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1044–1047

```
1046 Записывает в Description значение InDescription
```

<a id="sym-966192"></a>

## FEditChangelist::GetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1049 · function

```
const FText & FEditChangelist::GetDescription() const
```

Границы Ctags · строки 1049–1052

```
1051 Возвращает Description
```

<a id="sym-966193"></a>

## FRevertUnchanged::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1065 · function

```
FName FRevertUnchanged::GetName() const
```

AST · строки 1065–1068

```
1067 Возвращает "RevertUnchanged"
```

<a id="sym-966194"></a>

## FRevertUnchanged::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1070 · function

```
FText FRevertUnchanged::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_RevertUnchanged", "Reverting unchanged files from Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает LOCTEXT("SourceControl_RevertUnchanged", "Reverting unchanged files from Revision Control...")
```

<a id="sym-966195"></a>

## FMoveToChangelist::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1083 · function

```
FName FMoveToChangelist::GetName() const
```

AST · строки 1083–1086

```
1085 Возвращает "MoveToChangelist"
```

<a id="sym-966196"></a>

## FMoveToChangelist::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1088 · function

```
FText FMoveToChangelist::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_MoveToChangelist", "Moving files to target changelist...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает LOCTEXT("SourceControl_MoveToChangelist", "Moving files to target changelist...")
```

<a id="sym-966197"></a>

## FShelve::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1101 · function

```
FName FShelve::GetName() const
```

AST · строки 1101–1104

```
1103 Возвращает "Shelve"
```

<a id="sym-966198"></a>

## FShelve::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1106 · function

```
FText FShelve::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_ShelveOperation", "Shelving files in changelist...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1109

```
1108 Возвращает LOCTEXT("SourceControl_ShelveOperation", "Shelving files in changelist...")
```

<a id="sym-966199"></a>

## FShelve::SetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1111 · function

```
void FShelve::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1111–1114

```
1113 Записывает в Description значение InDescription
```

<a id="sym-966200"></a>

## FShelve::GetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1116 · function

```
const FText & FShelve::GetDescription() const
```

Границы Ctags · строки 1116–1119

```
1118 Возвращает Description
```

<a id="sym-966201"></a>

## FUnshelve::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1133 · function

```
FName FUnshelve::GetName() const
```

AST · строки 1133–1136

```
1135 Возвращает "Unshelve"
```

<a id="sym-966202"></a>

## FUnshelve::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1138 · function

```
FText FUnshelve::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_UnshelveOperation", "Unshelving files from changelist...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1138–1141

```
1140 Возвращает LOCTEXT("SourceControl_UnshelveOperation", "Unshelving files from changelist...")
```

<a id="sym-966203"></a>

## FDeleteShelved::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1151 · function

```
FName FDeleteShelved::GetName() const
```

AST · строки 1151–1154

```
1153 Возвращает "DeleteShelved"
```

<a id="sym-966204"></a>

## FDeleteShelved::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1156 · function

```
FText FDeleteShelved::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_DeleteShelvedOperation", "Deleting shelved files from changelist...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1159

```
1158 Возвращает LOCTEXT("SourceControl_DeleteShelvedOperation", "Deleting shelved files from changelist...")
```

<a id="sym-966205"></a>

## FDownloadFile::FDownloadFile

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1181 · prototype

```
FDownloadFile::FDownloadFile()
```

Явное объявление · строки 1181–1181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966206"></a>

## FDownloadFile::FDownloadFile

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1184 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDownloadFile::FDownloadFile(EVerbosity InVerbosity)
```

AST · строки 1184–1190

```
1186 Если (InVerbosity == EVerbosity::None)
1188   Вызывает SetEnableErrorLogging(false)
```

<a id="sym-966207"></a>

## FDownloadFile::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1194 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName FDownloadFile::GetName() const
```

AST · строки 1194–1197

```
1196 Возвращает "DownloadFile"
```

<a id="sym-966208"></a>

## FDownloadFile::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1200 · function

```
FText FDownloadFile::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_PrintOperation", "Downloading file from server...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1200–1203

```
1202 Возвращает LOCTEXT("SourceControl_PrintOperation", "Downloading file from server...")
```

<a id="sym-966209"></a>

## FDownloadFile::CanBeCalledFromBackgroundThreads

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1206 · function

```
bool FDownloadFile::CanBeCalledFromBackgroundThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1206–1209

```
1208 Возвращает true
```

<a id="sym-966210"></a>

## FDownloadFile::FDownloadFile

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1213 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDownloadFile::FDownloadFile(FStringView InTargetDirectory,EVerbosity InVerbosity)
```

[Разбор связанной реализации](symbols-0966.md#sym-965628)

<a id="sym-966211"></a>

## FDownloadFile::FDownloadFile

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1217 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FDownloadFile::FDownloadFile(FStringView InTargetDirectory)
```

[Разбор связанной реализации](symbols-0966.md#sym-965629)

Комментарий исходника

```
This version of FDownloadFile will download the files to the given target directory
```

<a id="sym-966212"></a>

## FDownloadFile::GetTargetDirectory

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1224 · function

```
FString FDownloadFile::GetTargetDirectory() const
```

AST · строки 1224–1227

```
1226 Возвращает TargetDirectory
```

<a id="sym-966213"></a>

## FDownloadFile::GetFileData

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1234 · prototype

```
FSharedBuffer FDownloadFile::GetFileData(const FStringView & Filename)
```

[Разбор связанной реализации](symbols-0966.md#sym-965630)

Комментарий исходника

```
If no target directory was given to download the files too then the command will keep
the files in memory which can be accessed via this method. If the file failed to download
then a null FSharedBuffer will be returned.
```

<a id="sym-966214"></a>

## FDownloadFile::ShouldLogToStdOutput

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1237 · function

```
bool FDownloadFile::ShouldLogToStdOutput() const
```

AST · строки 1237–1240

```
1239 Возвращает !EnumHasAllFlags(Flags, EFlags::DisableErrorLogging)
```

<a id="sym-966215"></a>

## FDownloadFile::__Internal_AddFileData

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1246 · function

```
void FDownloadFile::__Internal_AddFileData(const FString & Filename,FSharedBuffer FileData)
```

Передаёт управление FileDataMap.Add с аргументами Filename, FileData. Сам вызов записан как отдельная инструкция.

AST · строки 1246–1249

```
1248 Вызывает FileDataMap.Add(Filename, FileData)
```

<a id="sym-966216"></a>

## FDownloadFile::AddFileData

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1252 · function

```
void FDownloadFile::AddFileData(const FString & Filename,FSharedBuffer FileData)
```

Передаёт управление __Internal_AddFileData с аргументами Filename, FileData. Сам вызов записан как отдельная инструкция.

AST · строки 1252–1255

```
1254 Вызывает __Internal_AddFileData(Filename, FileData)
```

<a id="sym-966217"></a>

## FGetSourceControlRevisionInfo::FGetSourceControlRevisionInfo

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1270 · prototype

```
FGetSourceControlRevisionInfo::FGetSourceControlRevisionInfo()
```

Явное объявление · строки 1270–1270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-966218"></a>

## FGetSourceControlRevisionInfo::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1273 · function

```
FName FGetSourceControlRevisionInfo::GetName() const
```

AST · строки 1273–1276

```
1275 Возвращает "GetSourceControlRevisionInfo"
```

<a id="sym-966219"></a>

## FGetSourceControlRevisionInfo::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1279 · function

```
FText FGetSourceControlRevisionInfo::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetRevisionInfoPending", "Getting SourceControl info for file revision...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1282

```
1281 Возвращает LOCTEXT("SourceControl_GetRevisionInfoPending", "Getting SourceControl info for file revision...")
```

<a id="sym-966220"></a>

## FGetSourceControlRevisionInfo::CanBeCalledFromBackgroundThreads

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1285 · function

```
bool FGetSourceControlRevisionInfo::CanBeCalledFromBackgroundThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1285–1288

```
1287 Возвращает true
```

<a id="sym-966221"></a>

## FGetSourceControlRevisionInfo::ShouldLogToStdOutput

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1291 · function

```
bool FGetSourceControlRevisionInfo::ShouldLogToStdOutput() const
```

AST · строки 1291–1294

```
1293 Возвращает !EnumHasAllFlags(Flags, EFlags::DisableErrorLogging)
```

<a id="sym-966222"></a>

## FGetSourceControlRevisionInfo::GetChangelist

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1296 · function

```
FString FGetSourceControlRevisionInfo::GetChangelist() const
```

AST · строки 1296–1299

```
1298 Возвращает Changelist
```

<a id="sym-966223"></a>

## FGetSourceControlRevisionInfo::GetDateTime

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1301 · function

```
FDateTime FGetSourceControlRevisionInfo::GetDateTime() const
```

AST · строки 1301–1304

```
1303 Возвращает DateTime
```

<a id="sym-966224"></a>

## FGetSourceControlRevisionInfo::GetAuthor

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1306 · function

```
FString FGetSourceControlRevisionInfo::GetAuthor() const
```

AST · строки 1306–1309

```
1308 Возвращает Author
```

<a id="sym-966225"></a>

## FGetSourceControlRevisionInfo::InternalSetResults

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1315 · function

```
void FGetSourceControlRevisionInfo::InternalSetResults(const FString & InChangelist,const FDateTime & InDateTime,const FString & InAuthor)
```

AST · строки 1315–1320

```
1317 Записывает в Changelist значение InChangelist
1318 Записывает в DateTime значение InDateTime
1319 Записывает в Author значение InAuthor
```

<a id="sym-966226"></a>

## FCreateWorkspace::FCreateWorkspace

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1346 · prototype

```
FCreateWorkspace::FCreateWorkspace()
```

Явное объявление · строки 1346–1346

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-966227"></a>

## FCreateWorkspace::FCreateWorkspace

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1354 · prototype

```
FCreateWorkspace::FCreateWorkspace(FStringView WorkspaceName,FStringView WorkspaceRoot)
```

[Разбор связанной реализации](symbols-0966.md#sym-965631)

Комментарий исходника

```
Constructor

@param WorkspaceName	The name of the workspace to create
@param WorkspaceRoom	The file path to the workspace root (can be relative to the project)
```

<a id="sym-966228"></a>

## FCreateWorkspace::SetDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1357 · function

```
void FCreateWorkspace::SetDescription(FStringView Desciption)
```

Выполняет присваивание WorkspaceDescription из Desciption. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1357–1360

```
1359 Записывает в WorkspaceDescription значение Desciption
```

<a id="sym-966229"></a>

## FCreateWorkspace::SetStream

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1363 · function

```
void FCreateWorkspace::SetStream(FStringView Stream)
```

Выполняет присваивание WorkspaceStream из Stream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1363–1366

```
1365 Записывает в WorkspaceStream значение Stream
```

<a id="sym-966230"></a>

## FCreateWorkspace::AddNativeClientViewMapping

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1375 · function

```
void FCreateWorkspace::AddNativeClientViewMapping(FStringView DepotPath,FStringView ClientPath)
```

Передаёт управление ClientView.Emplace с аргументами DepotPath, ClientPath. Сам вызов записан как отдельная инструкция.

AST · строки 1375–1378

```
1377 Вызывает ClientView.Emplace(DepotPath, ClientPath)
```

<a id="sym-966231"></a>

## FCreateWorkspace::ClearClientViewMappings

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1381 · function

```
void FCreateWorkspace::ClearClientViewMappings()
```

Передаёт управление ClientView.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1381–1384

```
1383 Вызывает ClientView.Empty()
```

<a id="sym-966232"></a>

## FCreateWorkspace::SetType

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1387 · function

```
void FCreateWorkspace::SetType(EType InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1387–1390

```
1389 Записывает в Type значение InType
```

<a id="sym-966233"></a>

## FCreateWorkspace::GetWorkspaceName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1392 · function

```
const FString & FCreateWorkspace::GetWorkspaceName() const
```

Границы Ctags · строки 1392–1395

```
1394 Возвращает WorkspaceName
```

<a id="sym-966234"></a>

## FCreateWorkspace::GetWorkspaceRoot

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1397 · function

```
const FString & FCreateWorkspace::GetWorkspaceRoot() const
```

Границы Ctags · строки 1397–1400

```
1399 Возвращает WorkspaceRoot
```

<a id="sym-966235"></a>

## FCreateWorkspace::GetWorkspaceDescription

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1402 · function

```
const FString & FCreateWorkspace::GetWorkspaceDescription() const
```

Границы Ctags · строки 1402–1405

```
1404 Возвращает WorkspaceDescription
```

<a id="sym-966236"></a>

## FCreateWorkspace::GetWorkspaceStream

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1407 · function

```
const FString & FCreateWorkspace::GetWorkspaceStream() const
```

Границы Ctags · строки 1407–1410

```
1409 Возвращает WorkspaceStream
```

<a id="sym-966237"></a>

## FCreateWorkspace::GetClientView

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1412 · function

```
const TArray<FClientViewMapping> FCreateWorkspace::GetClientView() const
```

AST · строки 1412–1415

```
1414 Возвращает ClientView
```

<a id="sym-966238"></a>

## FCreateWorkspace::GetType

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1417 · function

```
EType FCreateWorkspace::GetType() const
```

AST · строки 1417–1420

```
1419 Возвращает Type
```

<a id="sym-966239"></a>

## FCreateWorkspace::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1424 · function

```
FName FCreateWorkspace::GetName() const
```

AST · строки 1424–1427

```
1426 Возвращает "CreateWorkspace"
```

<a id="sym-966240"></a>

## FCreateWorkspace::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1429 · function

```
FText FCreateWorkspace::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_CreateWorkspaceOperation", "Creating a workspace...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1429–1432

```
1431 Возвращает LOCTEXT("SourceControl_CreateWorkspaceOperation", "Creating a workspace...")
```

<a id="sym-966241"></a>

## FDeleteWorkspace::FDeleteWorkspace

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1451 · prototype

```
FDeleteWorkspace::FDeleteWorkspace()
```

Явное объявление · строки 1451–1451

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-966242"></a>

## FDeleteWorkspace::FDeleteWorkspace

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1458 · function

```
FDeleteWorkspace::FDeleteWorkspace(FStringView InWorkspaceName)
```

AST · строки 1458–1462

```
1459 Инициализирует — : WorkspaceName(InWorkspaceName)
1460 Пустое тело функции.
```

<a id="sym-966243"></a>

## FDeleteWorkspace::GetWorkspaceName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1464 · function

```
const FString & FDeleteWorkspace::GetWorkspaceName() const
```

Границы Ctags · строки 1464–1467

```
1466 Возвращает WorkspaceName
```

<a id="sym-966244"></a>

## FDeleteWorkspace::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1471 · function

```
FName FDeleteWorkspace::GetName() const
```

AST · строки 1471–1474

```
1473 Возвращает "DeleteWorkspace"
```

<a id="sym-966245"></a>

## FDeleteWorkspace::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1476 · function

```
FText FDeleteWorkspace::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_DeleteWorkspaceOperation", "Deleting a workspace...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1476–1479

```
1478 Возвращает LOCTEXT("SourceControl_DeleteWorkspaceOperation", "Deleting a workspace...")
```

<a id="sym-966246"></a>

## FGetWorkspaces::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1500 · function

```
FName FGetWorkspaces::GetName() const
```

AST · строки 1500–1503

```
1502 Возвращает "GetWorkspaces"
```

<a id="sym-966247"></a>

## FGetFile::FGetFile

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1517 · function

```
FGetFile::FGetFile(const FString & InChangelistNumber,const FString & InRevisionNumber,const FString & InDepotFilePath,bool bInIsShelve=false)
```

AST · строки 1517–1522

```
1518 Инициализирует — : ChangelistNumber(InChangelistNumber) , RevisionNumber(InRevisionNumber) , DepotFilePath(InDepotFilePath) , bIsShelve(bInIsShelve)
1522 Пустое тело функции.
```

<a id="sym-966248"></a>

## FGetFile::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1525 · function

```
FName FGetFile::GetName() const
```

AST · строки 1525–1528

```
1527 Возвращает "GetFile"
```

<a id="sym-966249"></a>

## FGetFile::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1530 · function

```
FText FGetFile::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "SourceControl_GetFile", "Retrieving file from Revision Control...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1530–1533

```
1532 Возвращает LOCTEXT("SourceControl_GetFile", "Retrieving file from Revision Control...")
```

<a id="sym-966250"></a>

## FGetFile::GetChangelistNumber

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1535 · function

```
const FString & FGetFile::GetChangelistNumber() const
```

Границы Ctags · строки 1535–1535

```
1535 Возвращает ChangelistNumber
```

<a id="sym-966251"></a>

## FGetFile::GetRevisionNumber

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1537 · function

```
const FString & FGetFile::GetRevisionNumber() const
```

Границы Ctags · строки 1537–1537

```
1537 Возвращает RevisionNumber
```

<a id="sym-966252"></a>

## FGetFile::GetDepotFilePath

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1539 · function

```
const FString & FGetFile::GetDepotFilePath() const
```

Границы Ctags · строки 1539–1539

```
1539 Возвращает DepotFilePath
```

<a id="sym-966253"></a>

## FGetFile::IsShelve

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1541 · function

```
bool FGetFile::IsShelve() const
```

AST · строки 1541–1541

```
1541 Возвращает bIsShelve
```

<a id="sym-966254"></a>

## FGetFile::GetOutPackageFilename

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1543 · function

```
const FString & FGetFile::GetOutPackageFilename() const
```

Границы Ctags · строки 1543–1543

```
1543 Возвращает OutPackageFilename
```

<a id="sym-966255"></a>

## FGetFile::SetOutPackageFilename

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1545 · function

```
void FGetFile::SetOutPackageFilename(const FString & InOutPackageFilename)
```

Выполняет присваивание OutPackageFilename из InOutPackageFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1545–1548

```
1547 Записывает в OutPackageFilename значение InOutPackageFilename
```

<a id="sym-966256"></a>

## FWhere::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1574 · function

```
FName FWhere::GetName() const
```

AST · строки 1574–1577

```
1576 Возвращает "Where"
```

<a id="sym-966257"></a>

## FWhere::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1579 · function

```
FText FWhere::GetInProgressString() const
```

AST · строки 1579–1582

```
1581 Возвращает LOCTEXT("SourceControl_Where", "Locating file(s) in Revision Control...")
```

<a id="sym-966258"></a>

## FWhere::SetFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1584 · function

```
void FWhere::SetFiles(TArray<FileInfo> && InFiles)
```

AST · строки 1584–1584

```
1584 Записывает в Files значение MoveTemp(InFiles)
```

<a id="sym-966259"></a>

## FWhere::GetFiles

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1585 · function

```
const TArray<FileInfo> & FWhere::GetFiles() const
```

Границы Ctags · строки 1585–1585

```
1585 Возвращает Files
```

<a id="sym-966260"></a>

## FSave::GetName

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1598 · function

```
FName FSave::GetName() const
```

AST · строки 1598–1601

```
1600 Возвращает "Save"
```

<a id="sym-966261"></a>

## FSave::GetInProgressString

Source/Developer/SourceControl/Public/SourceControlOperations.h, строка 1603 · function

```
FText FSave::GetInProgressString() const
```

AST · строки 1603–1606

```
1605 Возвращает LOCTEXT("SourceControl_Save", "Saving file(s) into Revision Control...")
```

<a id="sym-966262"></a>

## USourceControlPreferences::IsValidationTagEnabled

Source/Developer/SourceControl/Public/SourceControlPreferences.h, строка 29 · prototype

```
UE_API bool USourceControlPreferences::IsValidationTagEnabled()
```

[Разбор связанной реализации](symbols-0966.md#sym-965632)

Комментарий исходника

```
Helper to access easily Enable Validation Tag setting
```

<a id="sym-966263"></a>

## USourceControlPreferences::ShouldDeleteNewFilesOnRevert

Source/Developer/SourceControl/Public/SourceControlPreferences.h, строка 32 · prototype

```
UE_API bool USourceControlPreferences::ShouldDeleteNewFilesOnRevert()
```

[Разбор связанной реализации](symbols-0966.md#sym-965633)

Комментарий исходника

```
Helper to access easily Should Delete New Files On Revert setting
```

<a id="sym-966264"></a>

## USourceControlPreferences::AreUncontrolledChangelistsEnabled

Source/Developer/SourceControl/Public/SourceControlPreferences.h, строка 35 · prototype

```
UE_API bool USourceControlPreferences::AreUncontrolledChangelistsEnabled()
```

[Разбор связанной реализации](symbols-0966.md#sym-965634)

Комментарий исходника

```
Helper to access easily Enable Uncontrolled Changelists setting
```

<a id="sym-966265"></a>

## USourceControlPreferences::RequiresRevisionControlToRenameLocalizableAssets

Source/Developer/SourceControl/Public/SourceControlPreferences.h, строка 38 · prototype

```
UE_API bool USourceControlPreferences::RequiresRevisionControlToRenameLocalizableAssets()
```

[Разбор связанной реализации](symbols-0966.md#sym-965635)

Комментарий исходника

```
Helper to access easily Requires Revision Control To Rename Localizable Assets setting
```

<a id="sym-966266"></a>

## SourceControlProviders::GetDefaultProviderName

Source/Developer/SourceControl/Public/SourceControlProviders.h, строка 10 · function

```
const TCHAR * SourceControlProviders::GetDefaultProviderName()
```

Возвращает результат TEXT с аргументами "None". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает TEXT("None")
```

<a id="sym-966267"></a>

## SourceControlProviders::GetUrcProviderName

Source/Developer/SourceControl/Public/SourceControlProviders.h, строка 16 · function

```
const TCHAR * SourceControlProviders::GetUrcProviderName()
```

Возвращает результат TEXT с аргументами "Unreal Revision Control". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("Unreal Revision Control")
```

<a id="sym-966268"></a>

## SourceControlProviders::GetLegacySkeinProviderName

Source/Developer/SourceControl/Public/SourceControlProviders.h, строка 22 · function

```
const TCHAR * SourceControlProviders::GetLegacySkeinProviderName()
```

Возвращает результат TEXT с аргументами "Skein". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("Skein")
```

<a id="sym-966269"></a>

## SourceControlProviders::GetPerforceProviderName

Source/Developer/SourceControl/Public/SourceControlProviders.h, строка 28 · function

```
const TCHAR * SourceControlProviders::GetPerforceProviderName()
```

Возвращает результат TEXT с аргументами "Perforce". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TEXT("Perforce")
```

<a id="sym-966270"></a>

## FSourceControlResultInfo::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 23 · prototype

```
FSourceControlResultInfo::FRIEND_ENUM_CLASS_FLAGS(EAdditionalErrorContext)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-966271"></a>

## FSourceControlResultInfo::Append

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 26 · function

```
void FSourceControlResultInfo::Append(const FSourceControlResultInfo & InResultInfo)
```

AST · строки 26–33

```
28 Вызывает InfoMessages.Append(InResultInfo.InfoMessages)
29 Вызывает ErrorMessages.Append(InResultInfo.ErrorMessages)
30 Вызывает Tags.Append(InResultInfo.Tags)
32 Обновляет AdditionalErrorContext операцией |= с InResultInfo.AdditionalErrorContext
```

<a id="sym-966272"></a>

## FSourceControlResultInfo::OnConnectionFailed

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 35 · prototype

```
void FSourceControlResultInfo::OnConnectionFailed()
```

[Разбор связанной реализации](symbols-0966.md#sym-965636)

<a id="sym-966273"></a>

## FSourceControlResultInfo::OnConnectionDroped

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 36 · prototype

```
void FSourceControlResultInfo::OnConnectionDroped()
```

[Разбор связанной реализации](symbols-0966.md#sym-965637)

<a id="sym-966274"></a>

## FSourceControlResultInfo::DidConnectionFail

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 38 · prototype

```
bool FSourceControlResultInfo::DidConnectionFail() const
```

[Разбор связанной реализации](symbols-0966.md#sym-965638)

<a id="sym-966275"></a>

## FSourceControlResultInfo::HasErrors

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 40 · function

```
bool FSourceControlResultInfo::HasErrors() const
```

AST · строки 40–43

```
42 Возвращает !ErrorMessages.IsEmpty()
```

<a id="sym-966276"></a>

## ENUM_CLASS_FLAGS

Source/Developer/SourceControl/Public/SourceControlResultInfo.h, строка 59 · prototype

```
ENUM_CLASS_FLAGS(FSourceControlResultInfo::EAdditionalErrorContext)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-966277"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::FAsyncCommandHelper

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 16 · function

```
SourceControlAutomationCommon::FAsyncCommandHelper::FAsyncCommandHelper(const FString & InParameter=FString ())
```

AST · строки 16–22

```
17 Инициализирует — : Parameter(InParameter) , bDispatched(false) , bDone(false) , bSuccessful(false)
21 Пустое тело функции.
```

<a id="sym-966278"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::SourceControlOperationComplete

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 24 · function

```
void SourceControlAutomationCommon::FAsyncCommandHelper::SourceControlOperationComplete(const FSourceControlOperationRef & Operation,ECommandResult::Type InResult)
```

AST · строки 24–28

```
26 Записывает в bDone значение true
27 Записывает в bSuccessful значение InResult == ECommandResult::Succeeded
```

<a id="sym-966279"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::GetParameter

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 30 · function

```
const FString & SourceControlAutomationCommon::FAsyncCommandHelper::GetParameter() const
```

Границы Ctags · строки 30–33

```
32 Возвращает Parameter
```

<a id="sym-966280"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::IsDispatched

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 35 · function

```
bool SourceControlAutomationCommon::FAsyncCommandHelper::IsDispatched() const
```

AST · строки 35–38

```
37 Возвращает bDispatched
```

<a id="sym-966281"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::SetDispatched

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 40 · function

```
void SourceControlAutomationCommon::FAsyncCommandHelper::SetDispatched()
```

Выполняет присваивание bDispatched из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в bDispatched значение true
```

<a id="sym-966282"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::IsDone

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 45 · function

```
bool SourceControlAutomationCommon::FAsyncCommandHelper::IsDone() const
```

AST · строки 45–48

```
47 Возвращает bDone
```

<a id="sym-966283"></a>

## SourceControlAutomationCommon::FAsyncCommandHelper::IsSuccessful

Source/Developer/SourceControl/Public/Tests/SourceControlAutomationCommon.h, строка 50 · function

```
bool SourceControlAutomationCommon::FAsyncCommandHelper::IsSuccessful() const
```

AST · строки 50–53

```
52 Возвращает bSuccessful
```

<a id="sym-966284"></a>

## FSourceControlCheckInPromptModule::FSourceControlCheckInPromptModule

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 26 · function

```
FSourceControlCheckInPromptModule::FSourceControlCheckInPromptModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-966285"></a>

## FSourceControlCheckInPromptModule::StartupModule

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 30 · function

```
void FSourceControlCheckInPromptModule::StartupModule()
```

AST · строки 30–38

```
32 Записывает в SourceControlCheckInPrompter значение MakeShared<FSourceControlCheckInPrompter>()
33 Вызывает SourceControlCheckInPrompter->Init()
35 Записывает в ProviderChangedHandle значение ISourceControlModule::Get().RegisterProviderChanged( FSourceControlProviderChanged::FDelegate::CreateRaw(this, &FSourceControlCheckInPromptModule::OnProviderChanged) )
```

<a id="sym-966286"></a>

## FSourceControlCheckInPromptModule::ShutdownModule

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 40 · function

```
void FSourceControlCheckInPromptModule::ShutdownModule()
```

AST · строки 40–49

```
42 Если (ProviderChangedHandle.IsValid())
44   Вызывает ISourceControlModule::Get().UnregisterProviderChanged(ProviderChangedHandle)
45   Вызывает ProviderChangedHandle.Reset()
48 Вызывает SourceControlCheckInPrompter.Reset()
```

<a id="sym-966287"></a>

## FSourceControlCheckInPromptModule::ShowModal

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 51 · function

```
void FSourceControlCheckInPromptModule::ShowModal(const FText & InMessage)
```

AST · строки 51–66

```
53 Объявляет — FText Title = LOCTEXT("CheckInModal_Title", "Check In Changes");
55 Объявляет — FSuppressableWarningDialog::FSetupInfo Info(InMessage, Title, "CheckInModal_Warning");
56 Записывает в Info.ConfirmText значение LOCTEXT("CheckInModal_Yes", "Check In Changes")
57 Записывает в Info.CancelText значение LOCTEXT("CheckInModal_No", "Skip Check-In")
58 Записывает в Info.CheckBoxText значение FText::GetEmpty()
59 Записывает в Info.Image значение const_cast<FSlateBrush*>(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.HasLocalChanges"))
61 Объявляет — FSuppressableWarningDialog CheckInWarning(Info);
62 Если (CheckInWarning.ShowModal() != FSuppressableWarningDialog::Cancel)
64   Вызывает FSourceControlWindows::ChoosePackagesToCheckIn()
```

<a id="sym-966288"></a>

## FSourceControlCheckInPromptModule::ShowToast

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 68 · function

```
void FSourceControlCheckInPromptModule::ShowToast(const FText & InMessage)
```

AST · строки 68–90

```
70 Если (TSharedPtr<SNotificationItem> CheckInNotificationPin = CheckInNotification.Pin())
72   Вызывает CheckInNotificationPin->SetCompletionState(SNotificationItem::CS_None)
73   Вызывает CheckInNotificationPin->ExpireAndFadeout()
76 Объявляет — FNotificationInfo Info(InMessage);
77 Записывает в Info.bFireAndForget значение false
78 Записывает в Info.bUseThrobber значение false
79 Записывает в Info.ExpireDuration значение 0.0f
80 Записывает в Info.FadeOutDuration значение 0.0f
81 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("CheckInToast_CheckIn", "Check In"), LOCTEXT("CheckInToast_CheckIn_Tooltip", "Open the submit files dialog to check in your work"), FSimpleDelegate::CreateRaw(this, &FSourceControlCheckInPromptModule::OnNotificationCheckInClicked)))
82 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("CheckInToast_Dismiss", "Dismiss"), LOCTEXT("CheckInToast_Dismiss_Tooltip", "Dismiss this notification"), FSimpleDelegate::CreateRaw(this, &FSourceControlCheckInPromptModule::OnNotificationDismissClicked)))
83 Записывает в Info.Image значение FRevisionControlStyleManager::Get().GetBrush("RevisionControl.StatusBar.HasLocalChanges")
84 Записывает в CheckInNotification значение FSlateNotificationManager::Get().AddNotification(Info)
86 Если (TSharedPtr<SNotificationItem> CheckInNotificationPin = CheckInNotification.Pin())
88   Вызывает CheckInNotificationPin->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-966289"></a>

## FSourceControlCheckInPromptModule::OnNotificationCheckInClicked

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 92 · function

```
void FSourceControlCheckInPromptModule::OnNotificationCheckInClicked()
```

AST · строки 92–103

```
94 Если (TSharedPtr<SNotificationItem> CheckInNotificationPin = CheckInNotification.Pin())
96   Вызывает CheckInNotificationPin->SetCompletionState(SNotificationItem::CS_None)
97   Вызывает CheckInNotificationPin->SetExpireDuration(0.0f)
98   Вызывает CheckInNotificationPin->SetFadeOutDuration(0.0f)
99   Вызывает CheckInNotificationPin->ExpireAndFadeout()
102 Вызывает FSourceControlWindows::ChoosePackagesToCheckIn()
```

<a id="sym-966290"></a>

## FSourceControlCheckInPromptModule::OnNotificationDismissClicked

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 105 · function

```
void FSourceControlCheckInPromptModule::OnNotificationDismissClicked()
```

AST · строки 105–114

```
107 Если (TSharedPtr<SNotificationItem> CheckInNotificationPin = CheckInNotification.Pin())
109   Вызывает CheckInNotificationPin->SetCompletionState(SNotificationItem::CS_None)
110   Вызывает CheckInNotificationPin->SetExpireDuration(0.0f)
111   Вызывает CheckInNotificationPin->SetFadeOutDuration(0.0f)
112   Вызывает CheckInNotificationPin->ExpireAndFadeout()
```

<a id="sym-966291"></a>

## FSourceControlCheckInPromptModule::OnProviderChanged

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 116 · function

```
void FSourceControlCheckInPromptModule::OnProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 116–125

```
118 Если (TSharedPtr<SNotificationItem> CheckInNotificationPin = CheckInNotification.Pin())
120   Вызывает CheckInNotificationPin->SetCompletionState(SNotificationItem::CS_None)
121   Вызывает CheckInNotificationPin->SetExpireDuration(0.0f)
122   Вызывает CheckInNotificationPin->SetFadeOutDuration(0.0f)
123   Вызывает CheckInNotificationPin->ExpireAndFadeout()
```

<a id="sym-966292"></a>

## IMPLEMENT_MODULE

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.cpp, строка 127 · prototype

```
IMPLEMENT_MODULE(FSourceControlCheckInPromptModule,SourceControlCheckInPrompt)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-966293"></a>

## FSourceControlCheckInPromptModule::FSourceControlCheckInPromptModule

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 16 · prototype

```
FSourceControlCheckInPromptModule::FSourceControlCheckInPromptModule()
```

[Разбор связанной реализации](symbols-0967.md#sym-966284)

<a id="sym-966294"></a>

## FSourceControlCheckInPromptModule::StartupModule

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 19 · prototype

```
void FSourceControlCheckInPromptModule::StartupModule()
```

[Разбор связанной реализации](symbols-0967.md#sym-966285)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-966295"></a>

## FSourceControlCheckInPromptModule::ShutdownModule

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 20 · prototype

```
void FSourceControlCheckInPromptModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0967.md#sym-966286)

<a id="sym-966296"></a>

## FSourceControlCheckInPromptModule::ShowModal

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 23 · prototype

```
void FSourceControlCheckInPromptModule::ShowModal(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0967.md#sym-966287)

Комментарий исходника

```
ISourceControlCheckInPromptModule implementation
```

<a id="sym-966297"></a>

## FSourceControlCheckInPromptModule::ShowToast

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 24 · prototype

```
void FSourceControlCheckInPromptModule::ShowToast(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0967.md#sym-966288)

<a id="sym-966298"></a>

## FSourceControlCheckInPromptModule::Get

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 31 · function

```
FSourceControlCheckInPromptModule & FSourceControlCheckInPromptModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked<FSourceControlCheckInPromptModule>("SourceControlCheckInPrompt")
```

<a id="sym-966299"></a>

## FSourceControlCheckInPromptModule::TryGet

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 36 · function

```
FSourceControlCheckInPromptModule * FSourceControlCheckInPromptModule::TryGet()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::GetModulePtr<FSourceControlCheckInPromptModule>("SourceControlCheckInPrompt")
```

<a id="sym-966300"></a>

## FSourceControlCheckInPromptModule::OnNotificationCheckInClicked

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 42 · prototype

```
void FSourceControlCheckInPromptModule::OnNotificationCheckInClicked()
```

[Разбор связанной реализации](symbols-0967.md#sym-966289)

<a id="sym-966301"></a>

## FSourceControlCheckInPromptModule::OnNotificationDismissClicked

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 43 · prototype

```
void FSourceControlCheckInPromptModule::OnNotificationDismissClicked()
```

[Разбор связанной реализации](symbols-0967.md#sym-966290)

<a id="sym-966302"></a>

## FSourceControlCheckInPromptModule::OnProviderChanged

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPromptModule.h, строка 45 · prototype

```
void FSourceControlCheckInPromptModule::OnProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0967.md#sym-966291)

<a id="sym-966303"></a>

## GetEditorMapName

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 23 · function

```
FString GetEditorMapName()
```

AST · строки 23–38

```
25 Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
27   Если (UPackage* EditorWorldPackage = EditorWorld->GetPackage())
29     Объявляет — const FString EditorWorldPackageName = EditorWorldPackage->GetName();
30     Если (!EditorWorldPackageName.StartsWith(TEXT("/Temp/")))
32       Возвращает EditorWorldPackageName
37 Возвращает FString()
```

<a id="sym-966304"></a>

## FSourceControlCheckInPrompter::FSourceControlCheckInPrompter

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 40 · function

```
FSourceControlCheckInPrompter::FSourceControlCheckInPrompter()
```

AST · строки 40–46

```
41 Инициализирует — : PromptFlowMapName() , TimeCheckInPromptShown() , TimeGetSubmittedChangelistsExecuted() , bPromptDelayed(false)
45 Пустое тело функции.
```

<a id="sym-966305"></a>

## FSourceControlCheckInPrompter::~FSourceControlCheckInPrompter

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 48 · function

```
FSourceControlCheckInPrompter::~FSourceControlCheckInPrompter()
```

Передаёт управление UPackage::PackageSavedWithContextEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
```

<a id="sym-966306"></a>

## FSourceControlCheckInPrompter::Init

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 53 · function

```
void FSourceControlCheckInPrompter::Init()
```

AST · строки 53–78

```
55 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FSourceControlCheckInPrompter::OnPackageSaved)
58 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSPLambda(this, [this] (float DeltaTime) { FString SourceControlProjectDir = ISourceControlModule::Get().GetSourceControlProjectDir(); if (ProjectDirectory != SourceControlProjectDir) { ProjectDirectory = SourceControlProjectDir; ProjectActivationTime = FDateTime::UtcNow(); bPromptDelayed = false; } if (bPromptDelayed) { CheckPrompt(); } return true; } ), 60.f)
```

<a id="sym-966307"></a>

## FSourceControlCheckInPrompter::Init::__anon8a9f9dcd0102

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 61 · function

```
FSourceControlCheckInPrompter::Init::__anon8a9f9dcd0102(float DeltaTime)
```

Лямбда AST · строки 61–76

```
60 Захват лямбды — [this]
62 Объявляет — FString SourceControlProjectDir = ISourceControlModule::Get().GetSourceControlProjectDir();
63 Если (ProjectDirectory != SourceControlProjectDir)
65   Записывает в ProjectDirectory значение SourceControlProjectDir
66   Записывает в ProjectActivationTime значение FDateTime::UtcNow()
67   Записывает в bPromptDelayed значение false
70 Если (bPromptDelayed)
72   Вызывает CheckPrompt()
75 Возвращает true
```

<a id="sym-966308"></a>

## FSourceControlCheckInPrompter::OnPackageSaved

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 80 · function

```
void FSourceControlCheckInPrompter::OnPackageSaved(const FString & Filename,UPackage * Pkg,FObjectPostSaveContext ObjectSaveContext)
```

Передаёт управление CheckPrompt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает CheckPrompt()
```

<a id="sym-966309"></a>

## FSourceControlCheckInPrompter::OnStartPrompt

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 87 · function

```
void FSourceControlCheckInPrompter::OnStartPrompt()
```

AST · строки 87–109

```
90 Объявляет — TSharedRef<FGetSubmittedChangelists> Operation = ISourceControlOperation::Create<FGetSubmittedChangelists>();
91 Вызывает Operation->SetDateToFilter(FDateTime::UtcNow())
92 Вызывает Operation->SetDateFromFilter(FDateTime::UtcNow() - IntervalNoCheckins)
93 Вызывает Operation->SetOwnedFilter(true)
95 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
96 Если (SourceControlProvider.IsAvailable() && SourceControlProvider.CanExecuteOperation(Operation))
99   Записывает в PromptFlowMapName значение GetEditorMapName()
102   Вызывает TimeGetSubmittedChangelistsExecuted.Add(PromptFlowMapName, FDateTime::Now())
105   Вызывает SourceControlProvider.Execute(Operation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &FSourceControlCheckInPrompter::OnSourceControlOperationComplete) )
```

<a id="sym-966310"></a>

## FSourceControlCheckInPrompter::OnSourceControlOperationComplete

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 114 · function

```
void FSourceControlCheckInPrompter::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 114–146

```
116 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
118 Если (InOperation->GetName() == TEXT("GetSubmittedChangelists"))
120   Если (InResult == ECommandResult::Succeeded)
122     Объявляет — TSharedRef<FGetSubmittedChangelists, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FGetSubmittedChangelists>(InOperation);
124     Объявляет — const TArray<FSourceControlChangelistRef> SubmittedChangelists = Operation->GetSubmittedChangelists();
125     Если (SubmittedChangelists.Num() == 0)
129       Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSP(this, &FSourceControlCheckInPrompter::OnAttemptPrompt), 1.0f )
133     Иначе
135       Вызывает PromptFlowMapName.Empty()
138   Иначе
141     Записывает в bPromptDelayed значение true
142     Вызывает TimeGetSubmittedChangelistsExecuted.Remove(PromptFlowMapName)
143     Вызывает PromptFlowMapName.Empty()
```

<a id="sym-966311"></a>

## FSourceControlCheckInPrompter::OnAttemptPrompt

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 149 · function

```
bool FSourceControlCheckInPrompter::OnAttemptPrompt(float)
```

AST · строки 149–169

```
152 Объявляет — FString EditorMapName = GetEditorMapName();
153 Если (PromptFlowMapName != EditorMapName)
155   Вызывает PromptFlowMapName.Empty()
156   Возвращает false
160 Вызывает TimeCheckInPromptShown.Add(EditorMapName, FDateTime::Now())
163 Вызывает FSourceControlCheckInPromptModule::Get().ShowToast( LOCTEXT("MessageToast", "It's been more than 24 hours since you checked in. Check in to revision control to back up your project?") )
167 Вызывает PromptFlowMapName.Empty()
168 Возвращает false
```

<a id="sym-966312"></a>

## FSourceControlCheckInPrompter::CheckPrompt

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 171 · function

```
void FSourceControlCheckInPrompter::CheckPrompt()
```

AST · строки 171–200

```
173 Объявляет — FString EditorMapName = GetEditorMapName();
174 Если (PromptFlowMapName.IsEmpty() && !EditorMapName.IsEmpty())
176   Объявляет — bool bPromptEnabled = CVarSourceControlEnablePeriodicCheckInPrompt.GetValueOnGameThread();
177   Если (!bPromptEnabled)
179     Завершает вызов без значения
184   Записывает в bPromptDelayed значение (FDateTime::UtcNow() - IntervalSessionLength < ProjectActivationTime)
186   Если (bPromptDelayed)
188     Завершает вызов без значения
192   Объявляет — bool bIsPromptAllowed = IsPromptAllowed();
193   Объявляет — bool bIsGetSubmittedChangelistsAllowed = IsGetSubmittedChangelistsAllowed();
194   Объявляет — bool bPromptShow = bIsPromptAllowed && bIsGetSubmittedChangelistsAllowed;
195   Если (bPromptShow)
197     Вызывает OnStartPrompt()
```

<a id="sym-966313"></a>

## FSourceControlCheckInPrompter::IsPromptAllowed

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 202 · function

```
bool FSourceControlCheckInPrompter::IsPromptAllowed() const
```

AST · строки 202–244

```
205 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
206 Если (!SourceControlProvider.IsAvailable())
208   Возвращает false
212 Если (SourceControlProvider.HasChangesToCheckIn().IsSet())
214   Если (!SourceControlProvider.HasChangesToCheckIn().GetValue())
216     Возвращает false
221 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
222 Если (EditorWorld == nullptr)
224   Возвращает false
228 Объявляет — FString SourceControlProjectDir = ISourceControlModule::Get().GetSourceControlProjectDir();
229 Если (ProjectDirectory != SourceControlProjectDir)
231   Возвращает false
235 Объявляет — FString PackageName = EditorWorld->GetPackage()->GetName();
236 Если (const FDateTime* LastPrompt = TimeCheckInPromptShown.Find(PackageName))
238   Возвращает FDateTime::Now() >= *LastPrompt + IntervalBetweenPrompts
240 Иначе
242   Возвращает true
```

<a id="sym-966314"></a>

## FSourceControlCheckInPrompter::IsGetSubmittedChangelistsAllowed

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.cpp, строка 246 · function

```
bool FSourceControlCheckInPrompter::IsGetSubmittedChangelistsAllowed() const
```

AST · строки 246–272

```
249 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
250 Если (!SourceControlProvider.IsAvailable())
252   Возвращает false
256 Объявляет — UWorld* EditorWorld = GEditor->GetEditorWorldContext().World();
257 Если (EditorWorld == nullptr)
259   Возвращает false
263 Объявляет — FString PackageName = EditorWorld->GetPackage()->GetName();
264 Если (const FDateTime* LastOperation = TimeGetSubmittedChangelistsExecuted.Find(PackageName))
266   Возвращает FDateTime::Now() >= *LastOperation + IntervalBetweenGetSubmittedChangelists
268 Иначе
270   Возвращает true
```

<a id="sym-966315"></a>

## FSourceControlCheckInPrompter::FSourceControlCheckInPrompter

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 15 · prototype

```
FSourceControlCheckInPrompter::FSourceControlCheckInPrompter()
```

[Разбор связанной реализации](symbols-0967.md#sym-966304)

<a id="sym-966316"></a>

## FSourceControlCheckInPrompter::~FSourceControlCheckInPrompter

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 16 · prototype

```
FSourceControlCheckInPrompter::~FSourceControlCheckInPrompter()
```

[Разбор связанной реализации](symbols-0967.md#sym-966305)

<a id="sym-966317"></a>

## FSourceControlCheckInPrompter::Init

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 21 · prototype

```
void FSourceControlCheckInPrompter::Init()
```

[Разбор связанной реализации](symbols-0967.md#sym-966306)

Комментарий исходника

```
Initializes the instance.
```

<a id="sym-966318"></a>

## FSourceControlCheckInPrompter::OnPackageSaved

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 30 · prototype

```
void FSourceControlCheckInPrompter::OnPackageSaved(const FString & Filename,UPackage * Pkg,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0967.md#sym-966308)

Комментарий исходника

```
Called when a package has been saved.

@param Filename The filename the package was saved to
@param Obj The package that was saved
```

<a id="sym-966319"></a>

## FSourceControlCheckInPrompter::OnStartPrompt

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 36 · prototype

```
void FSourceControlCheckInPrompter::OnStartPrompt()
```

[Разбор связанной реализации](symbols-0967.md#sym-966309)

Комментарий исходника

```
Called when a prompt flow should start, which might result in one being shown if
it's been over a day since the last commit.
```

<a id="sym-966320"></a>

## FSourceControlCheckInPrompter::OnSourceControlOperationComplete

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 41 · prototype

```
void FSourceControlCheckInPrompter::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0967.md#sym-966310)

Комментарий исходника

```
Called when an executed source control operation completes.
```

<a id="sym-966321"></a>

## FSourceControlCheckInPrompter::OnAttemptPrompt

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 47 · prototype

```
bool FSourceControlCheckInPrompter::OnAttemptPrompt(float)
```

[Разбор связанной реализации](symbols-0967.md#sym-966311)

Комментарий исходника

```
Called when a check-in prompt should attempted to be shown.
@param DeltaTime argument is the time since the last game frame
```

<a id="sym-966322"></a>

## FSourceControlCheckInPrompter::IsPromptAllowed

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 53 · prototype

```
bool FSourceControlCheckInPrompter::IsPromptAllowed() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966313)

Комментарий исходника

```
Checks if it's allowed to display the periodic check-in prompt.
The prompt is only expected to be shown once every X hours.
```

<a id="sym-966323"></a>

## FSourceControlCheckInPrompter::IsGetSubmittedChangelistsAllowed

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 59 · prototype

```
bool FSourceControlCheckInPrompter::IsGetSubmittedChangelistsAllowed() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966314)

Комментарий исходника

```
Checks if it's allow to perform an asynchronous get submitted changelist operation.
The operation is only expected to be executed once every X minutes.
```

<a id="sym-966324"></a>

## FSourceControlCheckInPrompter::CheckPrompt

Source/Developer/SourceControlCheckInPrompt/Private/SourceControlCheckInPrompter.h, строка 64 · prototype

```
void FSourceControlCheckInPrompter::CheckPrompt()
```

[Разбор связанной реализации](symbols-0967.md#sym-966312)

Комментарий исходника

```
Called when a check should happen whether a prompt should be shown.
```

<a id="sym-966325"></a>

## ISourceControlCheckInPromptModule::ShowModal

Source/Developer/SourceControlCheckInPrompt/Public/ISourceControlCheckInPromptModule.h, строка 17 · prototype

```
void ISourceControlCheckInPromptModule::ShowModal(const FText & InMessage)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-966326"></a>

## ISourceControlCheckInPromptModule::ShowToast

Source/Developer/SourceControlCheckInPrompt/Public/ISourceControlCheckInPromptModule.h, строка 23 · prototype

```
void ISourceControlCheckInPromptModule::ShowToast(const FText & InMessage)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-966327"></a>

## ISourceControlCheckInPromptModule::Get

Source/Developer/SourceControlCheckInPrompt/Public/ISourceControlCheckInPromptModule.h, строка 31 · function

```
ISourceControlCheckInPromptModule & ISourceControlCheckInPromptModule::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FName SourceControlCheckInPromptModule("SourceControlCheckInPrompt");
34 Возвращает FModuleManager::LoadModuleChecked<ISourceControlCheckInPromptModule>(SourceControlCheckInPromptModule)
```

<a id="sym-966328"></a>

## ISourceControlCheckInPromptModule::TryGet

Source/Developer/SourceControlCheckInPrompt/Public/ISourceControlCheckInPromptModule.h, строка 37 · function

```
ISourceControlCheckInPromptModule * ISourceControlCheckInPromptModule::TryGet()
```

AST · строки 37–41

```
39 Объявляет — static FName SourceControlCheckInPromptModule("SourceControlCheckInPrompt");
40 Возвращает FModuleManager::GetModulePtr<ISourceControlCheckInPromptModule>(SourceControlCheckInPromptModule)
```

<a id="sym-966329"></a>

## URevisionControlOverlaySettings::NotifyOverlayStatesChanged

Source/Developer/SourceControlViewport/Private/RevisionControlOverlaySettings.cpp, строка 10 · function

```
void URevisionControlOverlaySettings::NotifyOverlayStatesChanged()
```

Передаёт управление OnOverlayStatesChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает OnOverlayStatesChanged.Broadcast()
```

<a id="sym-966330"></a>

## URevisionControlOverlaySettings::NotifyOverlayColorsChanged

Source/Developer/SourceControlViewport/Private/RevisionControlOverlaySettings.cpp, строка 15 · function

```
void URevisionControlOverlaySettings::NotifyOverlayColorsChanged()
```

Передаёт управление OnOverlayColorsChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает OnOverlayColorsChanged.Broadcast()
```

<a id="sym-966331"></a>

## URevisionControlOverlaySettings::PostEditChangeProperty

Source/Developer/SourceControlViewport/Private/RevisionControlOverlaySettings.cpp, строка 21 · function

```
void URevisionControlOverlaySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–37

```
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
25 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
26 Если (PropertyName == GET_MEMBER_NAME_CHECKED(URevisionControlOverlaySettings, OverlayAlpha))
28   Вызывает NotifyOverlayColorsChanged()
30 Иначе
30   Если (PropertyName == GET_MEMBER_NAME_CHECKED(URevisionControlOverlaySettings, bShowCheckedOutByOtherUser) || PropertyName == GET_MEMBER_NAME_CHECKED(URevisionControlOverlaySettings, bShowNotAtHeadRevision) || PropertyName == GET_MEMBER_NAME_CHECKED(URevisionControlOverlaySettings, bShowCheckedOut) || PropertyName == GET_MEMBER_NAME_CHECKED(URevisionControlOverlaySettings, bShowOpenForAdd))
35     Вызывает NotifyOverlayStatesChanged()
```

<a id="sym-966332"></a>

## FSourceControlViewportMenu::FSourceControlViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 18 · function

```
FSourceControlViewportMenu::FSourceControlViewportMenu()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-966333"></a>

## FSourceControlViewportMenu::~FSourceControlViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 22 · function

```
FSourceControlViewportMenu::~FSourceControlViewportMenu()
```

Передаёт управление RemoveViewportMenu без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает RemoveViewportMenu()
```

<a id="sym-966334"></a>

## FSourceControlViewportMenu::Init

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 27 · function

```
void FSourceControlViewportMenu::Init()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-966335"></a>

## FSourceControlViewportMenu::SetEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 31 · function

```
void FSourceControlViewportMenu::SetEnabled(bool bInEnabled)
```

AST · строки 31–41

```
33 Если (bInEnabled)
35   Вызывает InsertViewportMenu()
37 Иначе
39   Вызывает RemoveViewportMenu()
```

<a id="sym-966336"></a>

## FSourceControlViewportMenu::InsertViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 43 · function

```
void FSourceControlViewportMenu::InsertViewportMenu()
```

AST · строки 43–55

```
45 Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
47   Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName);
48   Если (Menu != nullptr)
50     Вызывает Menu->AddDynamicSection(SectionName, FNewToolMenuDelegate::CreateSP(this, &FSourceControlViewportMenu::PopulateViewportMenu) )
```

<a id="sym-966337"></a>

## FSourceControlViewportMenu::PopulateViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 57 · function

```
void FSourceControlViewportMenu::PopulateViewportMenu(UToolMenu * InMenu)
```

AST · строки 57–71

```
59 Вызывает check(InMenu)
61 Объявляет — FToolMenuSection& RevisionControlSection = InMenu->FindOrAddSection(TEXT("AllShowFlags"));
63 Вызывает RevisionControlSection.AddSubMenu( SubMenuName, LOCTEXT("RevisionControlSubMenu", "Revision Control"), LOCTEXT("RevisionControlSubMenu_ToolTip", "Toggle revision control viewport options on or off."), FNewToolMenuDelegate::CreateSP(this, &FSourceControlViewportMenu::PopulateRevisionControlMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.RevisionControl") )
```

<a id="sym-966338"></a>

## FSourceControlViewportMenu::PopulateRevisionControlMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 73 · function

```
void FSourceControlViewportMenu::PopulateRevisionControlMenu(UToolMenu * InMenu)
```

AST · строки 73–175

```
75 Объявляет — TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InMenu);
76 Если (!Viewport)
78   Завершает вызов без значения
81 Объявляет — FToolMenuSection& DefaultSection = InMenu->AddSection(NAME_None, LOCTEXT("RevisionControlSectionStatus", "Status Highlights"));
83 Вызывает DefaultSection.AddMenuEntry( NAME_None, LOCTEXT("ShowAll", "Show All"), LOCTEXT("ShowAll_ToolTip", "Enable highlighting for all statuses"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSourceControlViewportMenu::ShowAll, Viewport.ToWeakPtr()) ), EUserInterfaceActionType::Button )
94 Вызывает DefaultSection.AddMenuEntry( NAME_None, LOCTEXT("HideAll", "Hide All"), LOCTEXT("HideAll_ToolTip", "Disable highlighting for all statuses"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSourceControlViewportMenu::HideAll, Viewport.ToWeakPtr()) ), EUserInterfaceActionType::Button )
105 Вызывает DefaultSection.AddSeparator(NAME_None)
107 Вызывает DefaultSection.AddMenuEntry( NAME_None, LOCTEXT("HighlightCheckedOutByOtherUser", "Checked Out by Others"), LOCTEXT("HighlightCheckedOutByOtherUser_ToolTip", "Highlight objects that are checked out by someone else."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ShowMenu.CheckedOutByOtherUser"), FUIAction( FExecuteAction::CreateSP(this, &FSourceControlViewportMenu::ToggleHighlight, Viewport.ToWeakPtr(), ESourceControlStatus::CheckedOutByOtherUser), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSourceControlViewportMenu::IsHighlighted, Viewport.ToWeakPtr(), ESourceControlStatus::CheckedOutByOtherUser) ), EUserInterfaceActionType::ToggleButton )
120 Вызывает DefaultSection.AddMenuEntry( NAME_None, LOCTEXT("HighlightNotAtHeadRevision", "Out of Date"), LOCTEXT("HighlightNotAtHeadRevision_ToolTip", "Highlight objects that are not at the latest revision."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ShowMenu.NotAtHeadRevision"), FUIAction( FExecuteAction::CreateSP(this, &FSourceControlViewportMenu::ToggleHighlight, Viewport.ToWeakPtr(), ESourceControlStatus::NotAtHeadRevision), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSourceControlViewportMenu::IsHighlighted, Viewport.ToWeakPtr(), ESourceControlStatus::NotAtHeadRevision) ), EUserInterfaceActionType::ToggleButton )
133 Вызывает DefaultSection.AddMenuEntry( NAME_None, LOCTEXT("HighlightCheckedOut", "Checked Out by Me"), LOCTEXT("HighlightCheckedOut_ToolTip", "Highlight objects that are checked out by me."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ShowMenu.CheckedOut"), FUIAction( FExecuteAction::CreateSP(this, &FSourceControlViewportMenu::ToggleHighlight, Viewport.ToWeakPtr(), ESourceControlStatus::CheckedOut), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSourceControlViewportMenu::IsHighlighted, Viewport.ToWeakPtr(), ESourceControlStatus::CheckedOut) ), EUserInterfaceActionType::ToggleButton )
146 Вызывает DefaultSection.AddMenuEntry( NAME_None, LOCTEXT("HighlightOpenForAdd", "Newly Added"), LOCTEXT("HighlightOpenForAdd_ToolTip", "Highlight objects that have been added by me."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ShowMenu.OpenForAdd"), FUIAction( FExecuteAction::CreateSP(this, &FSourceControlViewportMenu::ToggleHighlight, Viewport.ToWeakPtr(), ESourceControlStatus::OpenForAdd), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSourceControlViewportMenu::IsHighlighted, Viewport.ToWeakPtr(), ESourceControlStatus::OpenForAdd) ), EUserInterfaceActionType::ToggleButton )
159 Объявляет — TSharedRef<SSpinBox<uint8>> OpacityWidget = SNew(SSpinBox<uint8>) .ClearKeyboardFocusOnCommit(true) .OnValueChanged(this, &FSourceControlViewportMenu::SetOpacityValue, Viewport.ToWeakPtr()) .OnValueCommitted(this, &FSourceControlViewportMenu::OnOpacityCommitted, Viewport.ToWeakPtr()) .Value(this, &FSourceControlViewportMenu::GetOpacityValue, Viewport.ToWeakPtr()) .MinValue(0) .MinSliderValue(0) .MaxValue(100) .MaxSliderValue(100);
169 Вызывает DefaultSection.AddEntry(FToolMenuEntry::InitWidget( NAME_None, OpacityWidget, LOCTEXT("Opacity", "Opacity") ) )
```

<a id="sym-966339"></a>

## FSourceControlViewportMenu::RemoveViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 177 · function

```
void FSourceControlViewportMenu::RemoveViewportMenu()
```

AST · строки 177–187

```
179 Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
181   Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu(MenuName);
182   Если (Menu != nullptr)
184     Вызывает Menu->RemoveSection(SectionName)
```

<a id="sym-966340"></a>

## FSourceControlViewportMenu::ShowAll

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 189 · function

```
void FSourceControlViewportMenu::ShowAll(TWeakPtr<SLevelViewport> Viewport)
```

AST · строки 189–202

```
191 Если (TSharedPtr<SLevelViewport> Pinned = Viewport.Pin())
193   Объявляет — FLevelEditorViewportClient* ViewportClient = &Pinned->GetLevelViewportClient();
195   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::CheckedOutByOtherUser, /*bEnabled=*/true)
196   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::NotAtHeadRevision, /*bEnabled=*/true)
197   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::CheckedOut, /*bEnabled=*/true)
198   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::OpenForAdd, /*bEnabled=*/true)
200   Вызывает RecordToggleEvent(TEXT("All"), /*bEnabled=*/true)
```

<a id="sym-966341"></a>

## FSourceControlViewportMenu::HideAll

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 204 · function

```
void FSourceControlViewportMenu::HideAll(TWeakPtr<SLevelViewport> Viewport)
```

AST · строки 204–216

```
206 Если (TSharedPtr<SLevelViewport> Pinned = Viewport.Pin())
208   Объявляет — FLevelEditorViewportClient* ViewportClient = &Pinned->GetLevelViewportClient();
209   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::CheckedOutByOtherUser, /*bEnabled=*/false)
210   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::NotAtHeadRevision, /*bEnabled=*/false)
211   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::CheckedOut, /*bEnabled=*/false)
212   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, ESourceControlStatus::OpenForAdd, /*bEnabled=*/false)
214   Вызывает RecordToggleEvent(TEXT("All"), /*bEnabled=*/false)
```

<a id="sym-966342"></a>

## FSourceControlViewportMenu::ToggleHighlight

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 218 · function

```
void FSourceControlViewportMenu::ToggleHighlight(TWeakPtr<SLevelViewport> Viewport,ESourceControlStatus Status)
```

AST · строки 218–231

```
220 Если (TSharedPtr<SLevelViewport> Pinned = Viewport.Pin())
222   Объявляет — FLevelEditorViewportClient* ViewportClient = &Pinned->GetLevelViewportClient();
223   Объявляет — bool bOld = SourceControlViewportUtils::GetFeedbackEnabled(ViewportClient, Status);
224   Объявляет — bool bNew = bOld ? false : true;
225   Вызывает SourceControlViewportUtils::SetFeedbackEnabled(ViewportClient, Status, bNew)
227   Объявляет — FString EnumValueWithoutType = UEnum::GetValueAsString(Status) .Replace(TEXT("ESourceControlStatus::"), TEXT(""));
229   Вызывает RecordToggleEvent(EnumValueWithoutType, bNew)
```

<a id="sym-966343"></a>

## FSourceControlViewportMenu::IsHighlighted

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 233 · function

```
bool FSourceControlViewportMenu::IsHighlighted(TWeakPtr<SLevelViewport> Viewport,ESourceControlStatus Status) const
```

AST · строки 233–240

```
235 Если (TSharedPtr<SLevelViewport> Pinned = Viewport.Pin())
237   Возвращает SourceControlViewportUtils::GetFeedbackEnabled(&Pinned->GetLevelViewportClient(), Status)
239 Возвращает false
```

<a id="sym-966344"></a>

## FSourceControlViewportMenu::OnOpacityCommitted

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 242 · function

```
void FSourceControlViewportMenu::OnOpacityCommitted(uint8 NewValue,ETextCommit::Type CommitType,TWeakPtr<SLevelViewport> Viewport)
```

AST · строки 242–246

```
244 Вызывает SetOpacityValue(NewValue, Viewport)
245 Вызывает SourceControlViewportUtils::SaveFeedbackSettings()
```

<a id="sym-966345"></a>

## FSourceControlViewportMenu::SetOpacityValue

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 248 · function

```
void FSourceControlViewportMenu::SetOpacityValue(uint8 NewValue,TWeakPtr<SLevelViewport> Viewport)
```

AST · строки 248–254

```
250 Если (TSharedPtr<SLevelViewport> Pinned = Viewport.Pin())
252   Вызывает SourceControlViewportUtils::SetFeedbackOpacity(&Pinned->GetLevelViewportClient(), NewValue)
```

<a id="sym-966346"></a>

## FSourceControlViewportMenu::GetOpacityValue

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 256 · function

```
uint8 FSourceControlViewportMenu::GetOpacityValue(TWeakPtr<SLevelViewport> Viewport) const
```

AST · строки 256–263

```
258 Если (TSharedPtr<SLevelViewport> Pinned = Viewport.Pin())
260   Возвращает SourceControlViewportUtils::GetFeedbackOpacity(&Pinned->GetLevelViewportClient())
262 Возвращает 0
```

<a id="sym-966347"></a>

## FSourceControlViewportMenu::RecordToggleEvent

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.cpp, строка 265 · function

```
void FSourceControlViewportMenu::RecordToggleEvent(const FString & Param,bool bEnabled) const
```

AST · строки 265–273

```
267 Если (FEngineAnalytics::IsAvailable())
269   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Editor.Usage.SourceControl.Settings"), Param, bEnabled ? TEXT("True") : TEXT("False") )
```

<a id="sym-966348"></a>

## FSourceControlViewportMenu::FSourceControlViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 18 · prototype

```
FSourceControlViewportMenu::FSourceControlViewportMenu()
```

[Разбор связанной реализации](symbols-0967.md#sym-966332)

<a id="sym-966349"></a>

## FSourceControlViewportMenu::~FSourceControlViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 19 · prototype

```
FSourceControlViewportMenu::~FSourceControlViewportMenu()
```

[Разбор связанной реализации](symbols-0967.md#sym-966333)

<a id="sym-966350"></a>

## FSourceControlViewportMenu::Init

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 22 · prototype

```
void FSourceControlViewportMenu::Init()
```

[Разбор связанной реализации](symbols-0967.md#sym-966334)

<a id="sym-966351"></a>

## FSourceControlViewportMenu::SetEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 23 · prototype

```
void FSourceControlViewportMenu::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0967.md#sym-966335)

<a id="sym-966352"></a>

## FSourceControlViewportMenu::InsertViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 26 · prototype

```
void FSourceControlViewportMenu::InsertViewportMenu()
```

[Разбор связанной реализации](symbols-0967.md#sym-966336)

<a id="sym-966353"></a>

## FSourceControlViewportMenu::PopulateViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 27 · prototype

```
void FSourceControlViewportMenu::PopulateViewportMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0967.md#sym-966337)

<a id="sym-966354"></a>

## FSourceControlViewportMenu::PopulateRevisionControlMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 28 · prototype

```
void FSourceControlViewportMenu::PopulateRevisionControlMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0967.md#sym-966338)

<a id="sym-966355"></a>

## FSourceControlViewportMenu::RemoveViewportMenu

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 29 · prototype

```
void FSourceControlViewportMenu::RemoveViewportMenu()
```

[Разбор связанной реализации](symbols-0967.md#sym-966339)

<a id="sym-966356"></a>

## FSourceControlViewportMenu::ShowAll

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 32 · prototype

```
void FSourceControlViewportMenu::ShowAll(TWeakPtr<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-0967.md#sym-966340)

<a id="sym-966357"></a>

## FSourceControlViewportMenu::HideAll

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 33 · prototype

```
void FSourceControlViewportMenu::HideAll(TWeakPtr<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-0967.md#sym-966341)

<a id="sym-966358"></a>

## FSourceControlViewportMenu::ToggleHighlight

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 35 · prototype

```
void FSourceControlViewportMenu::ToggleHighlight(TWeakPtr<SLevelViewport> Viewport,ESourceControlStatus Status)
```

[Разбор связанной реализации](symbols-0967.md#sym-966342)

<a id="sym-966359"></a>

## FSourceControlViewportMenu::IsHighlighted

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 36 · prototype

```
bool FSourceControlViewportMenu::IsHighlighted(TWeakPtr<SLevelViewport> Viewport,ESourceControlStatus Status) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966343)

<a id="sym-966360"></a>

## FSourceControlViewportMenu::OnOpacityCommitted

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 38 · prototype

```
void FSourceControlViewportMenu::OnOpacityCommitted(uint8 NewValue,ETextCommit::Type CommitType,TWeakPtr<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-0967.md#sym-966344)

<a id="sym-966361"></a>

## FSourceControlViewportMenu::SetOpacityValue

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 39 · prototype

```
void FSourceControlViewportMenu::SetOpacityValue(uint8 NewValue,TWeakPtr<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-0967.md#sym-966345)

<a id="sym-966362"></a>

## FSourceControlViewportMenu::GetOpacityValue

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 40 · prototype

```
uint8 FSourceControlViewportMenu::GetOpacityValue(TWeakPtr<SLevelViewport> Viewport) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966346)

<a id="sym-966363"></a>

## FSourceControlViewportMenu::RecordToggleEvent

Source/Developer/SourceControlViewport/Private/SourceControlViewportMenu.h, строка 43 · prototype

```
void FSourceControlViewportMenu::RecordToggleEvent(const FString & Param,bool bEnabled) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966347)

<a id="sym-966364"></a>

## FSourceControlViewportModule::StartupModule

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.cpp, строка 14 · function

```
void FSourceControlViewportModule::StartupModule()
```

AST · строки 14–32

```
16 Записывает в ViewportMenu значение MakeShared<FSourceControlViewportMenu>()
17 Вызывает ViewportMenu->Init()
18 Записывает в ViewportToolTips значение MakeShared<FSourceControlViewportToolTips>()
19 Вызывает ViewportToolTips->Init()
21 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.ViewportStatus.Enable")); ensure(CVar))
23   Вызывает CVar->OnChangedDelegate().AddRaw(this, &FSourceControlViewportModule::HandleCVarChanged)
26 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.RevisionControl.AutoPopulateState")); ensure(CVar))
28   Вызывает CVar->OnChangedDelegate().AddRaw(this, &FSourceControlViewportModule::HandleCVarChanged)
31 Вызывает UpdateSettings()
```

<a id="sym-966365"></a>

## FSourceControlViewportModule::ShutdownModule

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.cpp, строка 34 · function

```
void FSourceControlViewportModule::ShutdownModule()
```

AST · строки 34–48

```
36 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.RevisionControl.AutoPopulateState")); ensure(CVar))
38   Вызывает CVar->OnChangedDelegate().RemoveAll(this)
41 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.ViewportStatus.Enable")); ensure(CVar))
43   Вызывает CVar->OnChangedDelegate().RemoveAll(this)
46 Вызывает ViewportToolTips.Reset()
47 Вызывает ViewportMenu.Reset()
```

<a id="sym-966366"></a>

## FSourceControlViewportModule::HandleCVarChanged

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.cpp, строка 50 · function

```
void FSourceControlViewportModule::HandleCVarChanged(IConsoleVariable * Variable)
```

Передаёт управление UpdateSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает UpdateSettings()
```

<a id="sym-966367"></a>

## FSourceControlViewportModule::UpdateSettings

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.cpp, строка 55 · function

```
void FSourceControlViewportModule::UpdateSettings()
```

AST · строки 55–77

```
58 Объявляет — bool bEnabled = true;
60 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.ViewportStatus.Enable")); ensure(CVar))
62   Обновляет bEnabled операцией &= с CVar->GetBool()
64 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("TEDS.RevisionControl.AutoPopulateState")); ensure(CVar))
66   Обновляет bEnabled операцией &= с CVar->GetBool()
70 Вызывает ViewportMenu->SetEnabled(bEnabled)
71 Вызывает ViewportToolTips->SetEnabled(bEnabled)
73 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("RevisionControl.Overlays.Enable")); ensure(CVar))
75   Вызывает CVar->Set(bEnabled)
```

<a id="sym-966368"></a>

## IMPLEMENT_MODULE

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.cpp, строка 79 · prototype

```
IMPLEMENT_MODULE(FSourceControlViewportModule,SourceControlViewport)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-966369"></a>

## FSourceControlViewportModule::StartupModule

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.h, строка 15 · prototype

```
void FSourceControlViewportModule::StartupModule()
```

[Разбор связанной реализации](symbols-0967.md#sym-966364)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-966370"></a>

## FSourceControlViewportModule::ShutdownModule

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.h, строка 16 · prototype

```
void FSourceControlViewportModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0967.md#sym-966365)

<a id="sym-966371"></a>

## FSourceControlViewportModule::Get

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.h, строка 23 · function

```
FSourceControlViewportModule & FSourceControlViewportModule::Get()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FName SourceControlViewportModule("SourceControlViewport");
26 Возвращает FModuleManager::LoadModuleChecked<FSourceControlViewportModule>(SourceControlViewportModule)
```

<a id="sym-966372"></a>

## FSourceControlViewportModule::TryGet

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.h, строка 29 · function

```
FSourceControlViewportModule * FSourceControlViewportModule::TryGet()
```

AST · строки 29–33

```
31 Объявляет — static FName SourceControlViewportModule("SourceControlViewport");
32 Возвращает FModuleManager::GetModulePtr<FSourceControlViewportModule>(SourceControlViewportModule)
```

<a id="sym-966373"></a>

## FSourceControlViewportModule::HandleCVarChanged

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.h, строка 36 · prototype

```
void FSourceControlViewportModule::HandleCVarChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-0967.md#sym-966366)

<a id="sym-966374"></a>

## FSourceControlViewportModule::UpdateSettings

Source/Developer/SourceControlViewport/Private/SourceControlViewportModule.h, строка 37 · prototype

```
void FSourceControlViewportModule::UpdateSettings()
```

[Разбор связанной реализации](symbols-0967.md#sym-966367)

<a id="sym-966375"></a>

## FSourceControlViewportToolTips::FSourceControlViewportToolTips

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 19 · function

```
FSourceControlViewportToolTips::FSourceControlViewportToolTips()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-966376"></a>

## FSourceControlViewportToolTips::~FSourceControlViewportToolTips

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 23 · function

```
FSourceControlViewportToolTips::~FSourceControlViewportToolTips()
```

AST · строки 23–27

```
25 Вызывает FTSTicker::RemoveTicker(TickHandle)
26 Вызывает TickHandle.Reset()
```

<a id="sym-966377"></a>

## FSourceControlViewportToolTips::Init

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 29 · function

```
void FSourceControlViewportToolTips::Init()
```

AST · строки 29–34

```
31 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateRaw(this, &FSourceControlViewportToolTips::Tick) )
```

<a id="sym-966378"></a>

## FSourceControlViewportToolTips::SetEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 36 · function

```
void FSourceControlViewportToolTips::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в bEnabled значение bInEnabled
```

<a id="sym-966379"></a>

## FSourceControlViewportToolTips::Tick

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 41 · function

```
bool FSourceControlViewportToolTips::Tick(float DeltaTime)
```

AST · строки 41–45

```
43 Вызывает UpdateCanvas(DeltaTime)
44 Возвращает true
```

<a id="sym-966380"></a>

## FSourceControlViewportToolTips::UpdateCanvas

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 47 · function

```
void FSourceControlViewportToolTips::UpdateCanvas(float DeltaTime)
```

AST · строки 47–126

```
49 Если (CanvasWidget.IsValid())
52   Если (GCurrentLevelEditingViewportClient != nullptr)
54     Объявляет — TSharedPtr<SLevelViewport> LevelViewportWidget = StaticCastSharedPtr<SLevelViewport>(GCurrentLevelEditingViewportClient->GetEditorViewportWidget());
55     Если (LevelViewportWidget != ViewportWidget)
57       Вызывает RemoveCanvas()
62 Если (CanvasWidget.IsValid() && !bEnabled)
65   Вызывает RemoveCanvas()
68 Если (!CanvasWidget.IsValid() && bEnabled)
71   Вызывает InsertCanvas()
74 Если (CanvasWidget.IsValid() && ToolTipWidget.IsValid() && ViewportWidget.IsValid())
76   Если (TSharedPtr<SLevelViewport> ViewportWidgetPtr = ViewportWidget.Pin())
78     Объявляет — FViewport* Viewport = ViewportWidgetPtr->GetViewportClient()->Viewport;
79     Если (Viewport && Viewport->GetRenderTargetTexture())
81       Объявляет — int32 MouseX = Viewport->GetMouseX();
82       Объявляет — int32 MouseY = Viewport->GetMouseY();
83       Если (ActorMouseX != MouseX || ActorMouseY != MouseY)
85         Вызывает Actor.Reset()
86         Вызывает UpdateToolTip()
87         Записывает в DelayTime значение 0
89         Записывает в ActorMouseX значение MouseX
90         Записывает в ActorMouseY значение MouseY
92       Иначе
94         Обновляет DelayTime операцией += с DeltaTime
97       Если (DelayTime >= 0.15f)
99         Объявляет — HActor* ActorHitProxy = HitProxyCast<HActor>(Viewport->GetHitProxy(MouseX, MouseY));
100         Если (ActorHitProxy == nullptr)
102           Вызывает Actor.Reset()
103           Вызывает UpdateToolTip()
105         Если (ActorHitProxy != nullptr && ActorHitProxy->Actor != Actor)
107           Вызывает Actor.Reset()
108           Вызывает UpdateToolTip()
110           Записывает в Actor значение MakeWeakObjectPtr(ActorHitProxy->Actor)
113         Если (Actor.IsValid())
115           Вызывает UpdateToolTip()
119     Иначе
121       Вызывает Actor.Reset()
122       Вызывает UpdateToolTip()
```

<a id="sym-966381"></a>

## FSourceControlViewportToolTips::UpdateToolTip

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 128 · function

```
void FSourceControlViewportToolTips::UpdateToolTip()
```

AST · строки 128–194

```
130 Записывает в ToolTipText значение FText::GetEmpty()
132 Если (Actor.IsValid())
134   Объявляет — bool bExternal = Actor->IsPackageExternal();
135   Объявляет — bool bIgnored = !bExternal;
136   Объявляет — bool bSelected = Actor->IsSelected();
137   Объявляет — bool bHidden = Actor->IsHidden();
138   Если (!bIgnored && !bSelected && !bHidden)
140     Если (UPackage* Package = Actor->GetPackage())
142       Объявляет — FString SourceFileName = SourceControlHelpers::PackageFilename(Package);
144       Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
145       Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
146       Если (SourceControlModule.IsEnabled())
148         Объявляет — FSourceControlStatePtr State = SourceControlProvider.GetState(SourceFileName, EStateCacheUsage::Use);
149         Если (State.IsValid() && State->IsSourceControlled())
151           Объявляет — FString Who;
153           Объявляет — bool bNotAtHeadRevision = !State->IsCurrent();
154           Объявляет — bool bCheckedOutByOtherUser = State->IsCheckedOutOther(&Who);
155           Объявляет — bool bCheckedOut = State->IsCheckedOut();
156           Объявляет — bool bOpenForAdd = State->IsAdded();
158           Объявляет — bool bNotAtHeadRevisionEnabled = false;
159           Объявляет — bool bCheckedOutByOtherUserEnabled = false;
160           Объявляет — bool bCheckedOutEnabled = false;
161           Объявляет — bool bOpenForAddEnabled = false;
163           Если (TSharedPtr<SLevelViewport> ViewportWidgetPtr = ViewportWidget.Pin())
165             Записывает в bNotAtHeadRevisionEnabled значение SourceControlViewportUtils::GetFeedbackEnabled(ViewportWidgetPtr->GetViewportClient().Get(), ESourceControlStatus::NotAtHeadRevision)
166             Записывает в bCheckedOutByOtherUserEnabled значение SourceControlViewportUtils::GetFeedbackEnabled(ViewportWidgetPtr->GetViewportClient().Get(), ESourceControlStatus::CheckedOutByOtherUser)
167             Записывает в bCheckedOutEnabled значение SourceControlViewportUtils::GetFeedbackEnabled(ViewportWidgetPtr->GetViewportClient().Get(), ESourceControlStatus::CheckedOut)
168             Записывает в bOpenForAddEnabled значение SourceControlViewportUtils::GetFeedbackEnabled(ViewportWidgetPtr->GetViewportClient().Get(), ESourceControlStatus::OpenForAdd)
171           Если (bNotAtHeadRevision && bNotAtHeadRevisionEnabled)
173             Записывает в ToolTipText значение LOCTEXT("NotAtHeadRevision", "File(s) out of sync")
175           Иначе
175             Если (bCheckedOutByOtherUser && bCheckedOutByOtherUserEnabled)
177               Записывает в ToolTipText значение FText::Format(LOCTEXT("CheckedOutOtherUser", "File(s) checked out by {0}"), FText::FromString(Who))
179             Иначе
179               Если (bCheckedOut && bCheckedOutEnabled)
181                 Записывает в ToolTipText значение LOCTEXT("CheckedOut", "File(s) checked out by you")
183               Иначе
183                 Если (bOpenForAdd && bOpenForAddEnabled)
185                   Записывает в ToolTipText значение LOCTEXT("OpenForAdd", "File(s) added by you")
193 Вызывает ToolTipWidget->SetVisibility(ToolTipText.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-966382"></a>

## FSourceControlViewportToolTips::InsertCanvas

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 196 · function

```
void FSourceControlViewportToolTips::InsertCanvas()
```

AST · строки 196–222

```
198 Вызывает check(!CanvasWidget.IsValid())
199 Вызывает check(!ToolTipWidget.IsValid())
200 Вызывает check(!ViewportWidget.IsValid())
202 Если (GCurrentLevelEditingViewportClient != nullptr && GCurrentLevelEditingViewportClient->IsPerspective())
204   Объявляет — TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(GCurrentLevelEditingViewportClient->GetEditorViewportWidget());
205   Если (LevelViewport.IsValid())
207     Записывает в CanvasWidget значение SNew(SCanvas) +SCanvas::Slot() .Position(this, &FSourceControlViewportToolTips::GetToolTipPosition) .Size(this, &FSourceControlViewportToolTips::GetToolTipSize) [ SAssignNew(ToolTipWidget, SToolTip) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.Font")) .Text_Lambda([this]() { return ToolTipText; }) .Visibility(EVisibility::Hidden) ]
218     Записывает в ViewportWidget значение LevelViewport
219     Вызывает ViewportWidget.Pin()->AddOverlayWidget(CanvasWidget.ToSharedRef())
```

<a id="sym-966383"></a>

## FSourceControlViewportToolTips::InsertCanvas::__anon00ff7c460102

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 214 · function

```
FSourceControlViewportToolTips::InsertCanvas::__anon00ff7c460102()
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — [this]
214 Возвращает ToolTipText
```

<a id="sym-966384"></a>

## FSourceControlViewportToolTips::RemoveCanvas

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 224 · function

```
void FSourceControlViewportToolTips::RemoveCanvas()
```

AST · строки 224–234

```
226 Если (TSharedPtr<SLevelViewport> ViewportWidgetPtr = ViewportWidget.Pin())
228   Вызывает ViewportWidgetPtr->RemoveOverlayWidget(CanvasWidget.ToSharedRef())
231 Вызывает CanvasWidget.Reset()
232 Вызывает ToolTipWidget.Reset()
233 Вызывает ViewportWidget.Reset()
```

<a id="sym-966385"></a>

## FSourceControlViewportToolTips::GetToolTipPosition

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 236 · function

```
FVector2D FSourceControlViewportToolTips::GetToolTipPosition() const
```

AST · строки 236–276

```
238 Объявляет — FVector2D Result = FVector2D::Zero();
241 Объявляет — static const FVector2f TooltipOffsetFromMouse(12.0f, 8.0f);
242 Объявляет — static const FVector2f TooltipOffsetFromForceField(4.0f, 3.0f);
244 Если (TSharedPtr<SLevelViewport> ViewportWidgetPtr = ViewportWidget.Pin())
246   Объявляет — FIntPoint ViewportOrigin;
247   Объявляет — FIntPoint ViewportSize;
248   Вызывает ViewportWidgetPtr->GetViewportClient()->GetViewportDimensions(ViewportOrigin, ViewportSize)
250   Объявляет — int32 MouseX = 0;
251   Объявляет — int32 MouseY = 0;
252   Если (FViewport* Viewport = ViewportWidgetPtr->GetViewportClient()->Viewport)
254     Записывает в MouseX значение Viewport->GetMouseX()
255     Записывает в MouseY значение Viewport->GetMouseY()
258   Объявляет — FVector2D ToolTipPos(MouseX + TooltipOffsetFromMouse.X, MouseY + TooltipOffsetFromMouse.Y);
259   Объявляет — FVector2D ToolTipSize = GetToolTipSize();
261   Если (ToolTipPos.X + ToolTipSize.X + TooltipOffsetFromForceField.X > ViewportSize.X)
264     Записывает в ToolTipPos.X значение MouseX - TooltipOffsetFromMouse.X - ToolTipSize.X
266   Если (ToolTipPos.Y + ToolTipSize.Y + TooltipOffsetFromForceField.Y > ViewportSize.Y)
269     Записывает в ToolTipPos.Y значение MouseY - TooltipOffsetFromMouse.Y - ToolTipSize.Y
272   Записывает в Result значение ToolTipPos
275 Возвращает Result
```

<a id="sym-966386"></a>

## FSourceControlViewportToolTips::GetToolTipSize

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.cpp, строка 278 · function

```
FVector2D FSourceControlViewportToolTips::GetToolTipSize() const
```

AST · строки 278–293

```
280 Объявляет — FVector2D Result = FVector2D::Zero();
282 Если (ToolTipWidget.IsValid())
284   Объявляет — FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("ToolTip.Font");
286   Объявляет — FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(ToolTipText, FontInfo);
287   Объявляет — FVector2D TextMargin = FVector2D(2 * 11.f, 2 * 11.f);
289   Записывает в Result значение TextSize + TextMargin
292 Возвращает Result
```

<a id="sym-966387"></a>

## FSourceControlViewportToolTips::FSourceControlViewportToolTips

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 18 · prototype

```
FSourceControlViewportToolTips::FSourceControlViewportToolTips()
```

[Разбор связанной реализации](symbols-0967.md#sym-966375)

<a id="sym-966388"></a>

## FSourceControlViewportToolTips::~FSourceControlViewportToolTips

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 19 · prototype

```
FSourceControlViewportToolTips::~FSourceControlViewportToolTips()
```

[Разбор связанной реализации](symbols-0967.md#sym-966376)

<a id="sym-966389"></a>

## FSourceControlViewportToolTips::Init

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 22 · prototype

```
void FSourceControlViewportToolTips::Init()
```

[Разбор связанной реализации](symbols-0967.md#sym-966377)

<a id="sym-966390"></a>

## FSourceControlViewportToolTips::SetEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 23 · prototype

```
void FSourceControlViewportToolTips::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0967.md#sym-966378)

<a id="sym-966391"></a>

## FSourceControlViewportToolTips::Tick

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 25 · prototype

```
bool FSourceControlViewportToolTips::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0967.md#sym-966379)

<a id="sym-966392"></a>

## FSourceControlViewportToolTips::UpdateCanvas

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 28 · prototype

```
void FSourceControlViewportToolTips::UpdateCanvas(float DeltaTime)
```

[Разбор связанной реализации](symbols-0967.md#sym-966380)

<a id="sym-966393"></a>

## FSourceControlViewportToolTips::UpdateToolTip

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 29 · prototype

```
void FSourceControlViewportToolTips::UpdateToolTip()
```

[Разбор связанной реализации](symbols-0967.md#sym-966381)

<a id="sym-966394"></a>

## FSourceControlViewportToolTips::InsertCanvas

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 31 · prototype

```
void FSourceControlViewportToolTips::InsertCanvas()
```

[Разбор связанной реализации](symbols-0967.md#sym-966382)

<a id="sym-966395"></a>

## FSourceControlViewportToolTips::RemoveCanvas

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 32 · prototype

```
void FSourceControlViewportToolTips::RemoveCanvas()
```

[Разбор связанной реализации](symbols-0967.md#sym-966384)

<a id="sym-966396"></a>

## FSourceControlViewportToolTips::GetToolTipSize

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 34 · prototype

```
FVector2D FSourceControlViewportToolTips::GetToolTipSize() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966386)

<a id="sym-966397"></a>

## FSourceControlViewportToolTips::GetToolTipPosition

Source/Developer/SourceControlViewport/Private/SourceControlViewportToolTips.h, строка 35 · prototype

```
FVector2D FSourceControlViewportToolTips::GetToolTipPosition() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966385)

<a id="sym-966398"></a>

## SourceControlViewportUtils::Private::FindSettingForStatus

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.cpp, строка 13 · function

```
bool * SourceControlViewportUtils::Private::FindSettingForStatus(URevisionControlOverlaySettings * Settings,ESourceControlStatus Status)
```

AST · строки 13–33

```
15 Если (!Settings)
17   Возвращает nullptr
20 Выбор ветви — switch (Status)
22   Ветка ESourceControlStatus::CheckedOutByOtherUser
23     Возвращает &Settings->bShowCheckedOutByOtherUser
24   Ветка ESourceControlStatus::NotAtHeadRevision
25     Возвращает &Settings->bShowNotAtHeadRevision
26   Ветка ESourceControlStatus::CheckedOut
27     Возвращает &Settings->bShowCheckedOut
28   Ветка ESourceControlStatus::OpenForAdd
29     Возвращает &Settings->bShowOpenForAdd
31 Вызывает checkNoEntry()
32 Возвращает nullptr
```

<a id="sym-966399"></a>

## SourceControlViewportUtils::GetFeedbackEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.cpp, строка 36 · function

```
bool SourceControlViewportUtils::GetFeedbackEnabled(FViewportClient * ViewportClient,ESourceControlStatus Status)
```

AST · строки 36–44

```
38 Объявляет — const URevisionControlOverlaySettings* Settings = GetDefault<URevisionControlOverlaySettings>();
39 Если (const bool* Value = Private::FindSettingForStatus(const_cast<URevisionControlOverlaySettings*>(Settings), Status))
41   Возвращает *Value
43 Возвращает false
```

<a id="sym-966400"></a>

## SourceControlViewportUtils::SetFeedbackEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.cpp, строка 46 · function

```
void SourceControlViewportUtils::SetFeedbackEnabled(FViewportClient * ViewportClient,ESourceControlStatus Status,bool bEnabled)
```

AST · строки 46–58

```
48 Объявляет — URevisionControlOverlaySettings* Settings = GetMutableDefault<URevisionControlOverlaySettings>();
49 Если (bool* Value = Private::FindSettingForStatus(Settings, Status))
51   Если (*Value != bEnabled)
53     Записывает в *Value значение bEnabled
54     Вызывает Settings->SaveConfig()
55     Вызывает URevisionControlOverlaySettings::NotifyOverlayStatesChanged()
```

<a id="sym-966401"></a>

## SourceControlViewportUtils::GetFeedbackOpacity

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.cpp, строка 60 · function

```
uint8 SourceControlViewportUtils::GetFeedbackOpacity(FViewportClient * ViewportClient)
```

AST · строки 60–64

```
62 Объявляет — const URevisionControlOverlaySettings* Settings = GetDefault<URevisionControlOverlaySettings>();
63 Возвращает static_cast<uint8>(FMath::Clamp(Settings->OverlayAlpha, 0, 100))
```

<a id="sym-966402"></a>

## SourceControlViewportUtils::SetFeedbackOpacity

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.cpp, строка 66 · function

```
void SourceControlViewportUtils::SetFeedbackOpacity(FViewportClient * ViewportClient,uint8 Opacity)
```

AST · строки 66–75

```
68 Объявляет — URevisionControlOverlaySettings* Settings = GetMutableDefault<URevisionControlOverlaySettings>();
69 Объявляет — const int32 Clamped = FMath::Clamp(static_cast<int32>(Opacity), 0, 100);
70 Если (Settings->OverlayAlpha != Clamped)
72   Записывает в Settings->OverlayAlpha значение Clamped
73   Вызывает URevisionControlOverlaySettings::NotifyOverlayColorsChanged()
```

<a id="sym-966403"></a>

## SourceControlViewportUtils::SaveFeedbackSettings

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.cpp, строка 77 · function

```
void SourceControlViewportUtils::SaveFeedbackSettings()
```

AST · строки 77–80

```
79 Вызывает GetMutableDefault<URevisionControlOverlaySettings>()->SaveConfig()
```

<a id="sym-966404"></a>

## SourceControlViewportUtils::GetFeedbackEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.h, строка 31 · prototype

```
bool SourceControlViewportUtils::GetFeedbackEnabled(FViewportClient * ViewportClient,ESourceControlStatus Status)
```

[Разбор связанной реализации](symbols-0967.md#sym-966399)

Комментарий исходника

```
Helper method to get the viewport feedback value from the viewport.
```

<a id="sym-966405"></a>

## SourceControlViewportUtils::SetFeedbackEnabled

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.h, строка 34 · prototype

```
void SourceControlViewportUtils::SetFeedbackEnabled(FViewportClient * ViewportClient,ESourceControlStatus Status,bool bEnabled)
```

[Разбор связанной реализации](symbols-0967.md#sym-966400)

Комментарий исходника

```
Helper method to set the viewport feedback on or off on the viewport.
```

<a id="sym-966406"></a>

## SourceControlViewportUtils::GetFeedbackOpacity

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.h, строка 37 · prototype

```
uint8 SourceControlViewportUtils::GetFeedbackOpacity(FViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-0967.md#sym-966401)

Комментарий исходника

```
Helper method to get the opacity value.
```

<a id="sym-966407"></a>

## SourceControlViewportUtils::SetFeedbackOpacity

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.h, строка 40 · prototype

```
void SourceControlViewportUtils::SetFeedbackOpacity(FViewportClient * ViewportClient,uint8 Opacity)
```

[Разбор связанной реализации](symbols-0967.md#sym-966402)

Комментарий исходника

```
Helper method to set the opacity value. Refreshes the viewport but does not persist; call SaveFeedbackSettings when the user commits.
```

<a id="sym-966408"></a>

## SourceControlViewportUtils::SaveFeedbackSettings

Source/Developer/SourceControlViewport/Private/SourceControlViewportUtils.h, строка 43 · prototype

```
void SourceControlViewportUtils::SaveFeedbackSettings()
```

[Разбор связанной реализации](symbols-0967.md#sym-966403)

Комментарий исходника

```
Persist current overlay settings to ini.
```

<a id="sym-966409"></a>

## URevisionControlOverlaySettings::GetCategoryName

Source/Developer/SourceControlViewport/Public/RevisionControlOverlaySettings.h, строка 18 · function

```
FName URevisionControlOverlaySettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "ContentEditors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("ContentEditors")
```

<a id="sym-966410"></a>

## URevisionControlOverlaySettings::NotifyOverlayStatesChanged

Source/Developer/SourceControlViewport/Public/RevisionControlOverlaySettings.h, строка 38 · prototype

```
void URevisionControlOverlaySettings::NotifyOverlayStatesChanged()
```

[Разбор связанной реализации](symbols-0967.md#sym-966329)

<a id="sym-966411"></a>

## URevisionControlOverlaySettings::NotifyOverlayColorsChanged

Source/Developer/SourceControlViewport/Public/RevisionControlOverlaySettings.h, строка 39 · prototype

```
void URevisionControlOverlaySettings::NotifyOverlayColorsChanged()
```

[Разбор связанной реализации](symbols-0967.md#sym-966330)

<a id="sym-966412"></a>

## URevisionControlOverlaySettings::PostEditChangeProperty

Source/Developer/SourceControlViewport/Public/RevisionControlOverlaySettings.h, строка 42 · prototype

```
void URevisionControlOverlaySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0967.md#sym-966331)

<a id="sym-966413"></a>

## FSlateOpenGLContext::FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLContext.cpp, строка 7 · function

```
FSlateOpenGLContext::FSlateOpenGLContext()
```

AST · строки 7–11

```
8 Инициализирует — : WindowHandle(NULL) , Context(NULL)
10 Пустое тело функции.
```

<a id="sym-966414"></a>

## FSlateOpenGLContext::~FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLContext.cpp, строка 13 · function

```
FSlateOpenGLContext::~FSlateOpenGLContext()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Destroy()
```

<a id="sym-966415"></a>

## FSlateOpenGLContext::Initialize

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLContext.cpp, строка 18 · function

```
void FSlateOpenGLContext::Initialize(void * InWindow,const FSlateOpenGLContext * SharedContext)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-966416"></a>

## FSlateOpenGLContext::Destroy

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLContext.cpp, строка 22 · function

```
void FSlateOpenGLContext::Destroy()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-966417"></a>

## FSlateOpenGLContext::MakeCurrent

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLContext.cpp, строка 26 · function

```
void FSlateOpenGLContext::MakeCurrent()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-966418"></a>

## HandleSlateAppTouches

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLESView.cpp, строка 28 · function

```
void HandleSlateAppTouches(UIView * View,NSSet * Touches,TouchType Type)
```

AST с фрагментами · строки 28–51

```
31 Объявляет — SlateOpenGLESView* GLView = static_cast<SlateOpenGLESView*>( View );
32 Объявляет — CGFloat Scale = [[UIScreen mainScreen] scale]; TArray<TouchInput> TouchesArray;
35 Фрагмент с неоднозначным синтаксисом — for (UITouch* Touch in Touches) { // get info from the touch CGPoint Loc = [Touch locationInView:View]; CGPoint PrevLoc = [Touch previousLocationInView:View]; //@todo zombie - Get the actual Controller ID, and touch pad index. Also, figure out how to deal with touch phases. TouchInput TouchMessage; TouchMessage.Handle = (int)Touch; TouchMessage.Type = Type; TouchMessage.Position = FVector2D(Loc.x, Loc.y) * Scale; TouchMessage.LastPosition = FVector2D(PrevLoc.x, PrevLoc.y) * Scale; TouchesArray.Add(TouchMessage); } FIOSInputInterface::QueueTouchInput(TouchesArray);
```

<a id="sym-966419"></a>

## HandleSlateAppTouches

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLESView.cpp, строка 61 · prototype

```
HandleSlateAppTouches(self,touches,TouchBegan)
```

Реализация для этой записи пока не установлена.

<a id="sym-966420"></a>

## HandleSlateAppTouches

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLESView.cpp, строка 66 · prototype

```
HandleSlateAppTouches(self,touches,TouchMoved)
```

Реализация для этой записи пока не установлена.

<a id="sym-966421"></a>

## HandleSlateAppTouches

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLESView.cpp, строка 71 · prototype

```
HandleSlateAppTouches(self,touches,TouchEnded)
```

Реализация для этой записи пока не установлена.

<a id="sym-966422"></a>

## HandleSlateAppTouches

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLESView.cpp, строка 76 · prototype

```
HandleSlateAppTouches(self,touches,TouchEnded)
```

Реализация для этой записи пока не установлена.

<a id="sym-966423"></a>

## FSlateOpenGLViewport::FSlateOpenGLViewport

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLViewport.cpp, строка 14 · function

```
FSlateOpenGLViewport::FSlateOpenGLViewport()
```

AST · строки 14–17

```
15 Инициализирует — : bFullscreen( true )
16 Пустое тело функции.
```

<a id="sym-966424"></a>

## FSlateOpenGLViewport::Initialize

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLViewport.cpp, строка 19 · function

```
void FSlateOpenGLViewport::Initialize(TSharedRef<SWindow> InWindow,const FSlateOpenGLContext & SharedContext)
```

AST с фрагментами · строки 19–45

```
21 Объявляет — TSharedRef<FGenericWindow> NativeWindow = InWindow->GetNativeWindow().ToSharedRef();
22 Записывает в RenderingContext.WindowHandle значение (UIWindow*)NativeWindow->GetOSWindowHandle()
24 Объявляет — FSlateRect FullScreenSize = InWindow->GetFullScreenInfo();
26 Объявляет — const int Width = FMath::TruncToInt(FullScreenSize.Right - FullScreenSize.Left);
27 Объявляет — const int Height = FMath::TruncToInt(FullScreenSize.Bottom - FullScreenSize.Top);
30 Вызывает InWindow->SetCachedSize( FVector2D(Width, Height) )
31 Вызывает InWindow->SetCachedScreenPosition( FVector2D(0, 0))
33 Записывает в ProjectionMatrix значение CreateProjectionMatrix( Width, Height )
35 Записывает в ViewportRect.Right значение Width
36 Записывает в ViewportRect.Bottom значение Height
37 Записывает в ViewportRect.Top значение 0
38 Записывает в ViewportRect.Left значение 0
40 Объявляет — UIWindow* MainWindow = (UIWindow*)RenderingContext.WindowHandle;
41 Объявляет — SlateOpenGLESViewController* RootView = (SlateOpenGLESViewController *)MainWindow.rootViewController;
42 Объявляет — SlateOpenGLESView * View = (SlateOpenGLESView *)[RootView view]; RenderingContext.Context = View.context;
44 Фрагмент с неоднозначным синтаксисом — [EAGLContext setCurrentContext: RenderingContext.Context]
44 Операция — ;
```

<a id="sym-966425"></a>

## FSlateOpenGLViewport::Destroy

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLViewport.cpp, строка 47 · function

```
void FSlateOpenGLViewport::Destroy()
```

AST с фрагментами · строки 47–57

```
49 Если ( RenderingContext.WindowHandle )
51   Объявляет — UIWindow* MainWindow = (UIWindow*)RenderingContext.WindowHandle;
52   Объявляет — SlateOpenGLESView * View = (SlateOpenGLESView *)[MainWindow.rootViewController view]; [View removeFromSuperview]; RenderingContext.WindowHandle = NULL;
55   Записывает в RenderingContext.Context значение NULL
```

<a id="sym-966426"></a>

## FSlateOpenGLViewport::MakeCurrent

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLViewport.cpp, строка 59 · function

```
void FSlateOpenGLViewport::MakeCurrent()
```

AST с фрагментами · строки 59–64

```
61 Объявляет — UIWindow* MainWindow = (UIWindow*)RenderingContext.WindowHandle;
62 Объявляет — SlateOpenGLESView * View = (SlateOpenGLESView *)[MainWindow.rootViewController view]; [View bindDrawable];
```

<a id="sym-966427"></a>

## FSlateOpenGLViewport::SwapBuffers

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLViewport.cpp, строка 66 · function

```
void FSlateOpenGLViewport::SwapBuffers()
```

AST с фрагментами · строки 66–71

```
68 Объявляет — UIWindow* MainWindow = (UIWindow*)RenderingContext.WindowHandle;
69 Объявляет — SlateOpenGLESView * View = (SlateOpenGLESView *)[MainWindow.rootViewController view]; [View display];
```

<a id="sym-966428"></a>

## FSlateOpenGLViewport::Resize

Source/Developer/StandaloneRenderer/Private/IOS/SlateOpenGLViewport.cpp, строка 73 · function

```
void FSlateOpenGLViewport::Resize(int Width,int Height,bool bInFullscreen)
```

AST с фрагментами · строки 73–104

```
75 Объявляет — UIWindow* MainWindow = (UIWindow*)RenderingContext.WindowHandle;
76 Объявляет — SlateOpenGLESView * View = (SlateOpenGLESView *)[MainWindow.rootViewController view];
78 Объявляет — int ViewportWidth = Width;
79 Объявляет — int ViewportHeight = Height;
81 Если (bInFullscreen)
83   Объявляет — CGRect Frame = [[UIScreen mainScreen] bounds];
84   Объявляет — CGFloat Scale = [[UIScreen mainScreen] scale]; IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
87   Если (!AppDelegate.bDeviceInPortraitMode)
89     Вызывает Swap<float>(Frame.size.width, Frame.size.height)
92   Записывает в ViewportWidth значение FMath::TruncToInt(Frame.size.width * Scale)
93   Записывает в ViewportHeight значение FMath::TruncToInt(Frame.size.height * Scale)
96 Записывает в View.frame значение CGRectMake(0, 0, ViewportWidth, ViewportHeight)
98 Записывает в ProjectionMatrix значение CreateProjectionMatrix( ViewportWidth, ViewportHeight )
100 Записывает в ViewportRect.Right значение ViewportWidth
101 Записывает в ViewportRect.Bottom значение ViewportHeight
102 Записывает в ViewportRect.Top значение 0
103 Записывает в ViewportRect.Left значение 0
```

<a id="sym-966429"></a>

## GetOpenGLDebugSourceStringARB

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 15 · function

```
const TCHAR * GetOpenGLDebugSourceStringARB(GLenum Source)
```

AST · строки 15–32

```
17 Объявляет — static const TCHAR* SourceStrings[] = { TEXT("API"), TEXT("System"), TEXT("ShaderCompiler"), TEXT("ThirdParty"), TEXT("Application"), TEXT("Other") };
27 Если (Source >= GL_DEBUG_SOURCE_API_ARB && Source <= GL_DEBUG_SOURCE_OTHER_ARB)
29   Возвращает SourceStrings[Source - GL_DEBUG_SOURCE_API_ARB]
31 Возвращает TEXT("Unknown")
```

<a id="sym-966430"></a>

## GetOpenGLDebugTypeStringARB

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 37 · function

```
const TCHAR * GetOpenGLDebugTypeStringARB(GLenum Type)
```

AST · строки 37–69

```
39 Объявляет — static const TCHAR* TypeStrings[] = { TEXT("Error"), TEXT("Deprecated"), TEXT("UndefinedBehavior"), TEXT("Portability"), TEXT("Performance"), TEXT("Other") };
49 Если (Type >= GL_DEBUG_TYPE_ERROR_ARB && Type <= GL_DEBUG_TYPE_OTHER_ARB)
51   Возвращает TypeStrings[Type - GL_DEBUG_TYPE_ERROR_ARB]
53 Ветка препроцессора — #ifdef GL_KHR_debug
55   Объявляет — static const TCHAR* KHRTypeStrings[] = { TEXT("Marker"), TEXT("PushGroup"), TEXT("PopGroup"), };
62   Если (Type >= GL_DEBUG_TYPE_MARKER && Type <= GL_DEBUG_TYPE_POP_GROUP)
64     Возвращает KHRTypeStrings[Type - GL_DEBUG_TYPE_MARKER]
68 Возвращает TEXT("Unknown")
```

<a id="sym-966431"></a>

## GetOpenGLDebugSeverityStringARB

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 74 · function

```
const TCHAR * GetOpenGLDebugSeverityStringARB(GLenum Severity)
```

AST · строки 74–92

```
76 Объявляет — static const TCHAR* SeverityStrings[] = { TEXT("High"), TEXT("Medium"), TEXT("Low") };
83 Если (Severity >= GL_DEBUG_SEVERITY_HIGH_ARB && Severity <= GL_DEBUG_SEVERITY_LOW_ARB)
85   Возвращает SeverityStrings[Severity - GL_DEBUG_SEVERITY_HIGH_ARB]
87 Ветка препроцессора — #ifdef GL_KHR_debug
88   Если (Severity == GL_DEBUG_SEVERITY_NOTIFICATION)
89     Возвращает TEXT("Notification")
91 Возвращает TEXT("Unknown")
```

<a id="sym-966432"></a>

## OpenGLDebugMessageCallbackARB

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 97 · function

```
void APIENTRY OpenGLDebugMessageCallbackARB(GLenum Source,GLenum Type,GLuint Id,GLenum Severity,GLsizei Length,const GLchar * Message,GLvoid * UserParam)
```

AST · строки 97–138

```
106 Ветка препроцессора — #if !NO_LOGGING
107   Объявляет — const TCHAR* SourceStr = GetOpenGLDebugSourceStringARB(Source);
108   Объявляет — const TCHAR* TypeStr = GetOpenGLDebugTypeStringARB(Type);
109   Объявляет — const TCHAR* SeverityStr = GetOpenGLDebugSeverityStringARB(Severity);
111   Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::Warning;
112   Если (Type == GL_DEBUG_TYPE_ERROR_ARB && Severity == GL_DEBUG_SEVERITY_HIGH_ARB)
114     Записывает в Verbosity значение ELogVerbosity::Fatal
117   Если ((Verbosity & ELogVerbosity::VerbosityMask) <= FLogCategoryLogStandaloneRenderer::CompileTimeVerbosity)
119     Если (!LogStandaloneRenderer.IsSuppressed(Verbosity))
121       Вызывает FMsg::Logf(__FILE__, __LINE__, LogStandaloneRenderer.GetCategoryName(), Verbosity, TEXT("[%s][%s][%s][%u] %s"), SourceStr, TypeStr, SeverityStr, Id, ANSI_TO_TCHAR(Message) )
132     Если (Id == 131186)
134       Объявляет — int A = 5;
```

<a id="sym-966433"></a>

## PlatformOpenGLDebugCtx

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 145 · function

```
bool PlatformOpenGLDebugCtx()
```

AST · строки 145–152

```
147 Ветка препроцессора — #if UE_BUILD_DEBUG
148   Возвращает ! FParse::Param(FCommandLine::Get(),TEXT("openglNoDebug"))
149   Ветка препроцессора — #else
150     Возвращает FParse::Param(FCommandLine::Get(),TEXT("openglDebug"))
150     Операция — ;
```

<a id="sym-966434"></a>

## CreateDummyGLWindow

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 154 · function

```
SDL_Window * CreateDummyGLWindow()
```

AST · строки 154–169

```
156 Вызывает FPlatformApplicationMisc::InitSDL()
158 Ветка препроцессора — #if DO_CHECK
159   Объявляет — uint32 InitializedSubsystems = SDL_WasInit(SDL_INIT_VIDEO);
160   Вызывает check(InitializedSubsystems & SDL_INIT_VIDEO)
164 Объявляет — SDL_Window *h_wnd = SDL_CreateWindow( NULL, 1, 1, SDL_WINDOW_OPENGL | SDL_WINDOW_BORDERLESS | SDL_WINDOW_HIDDEN );
168 Возвращает h_wnd
```

<a id="sym-966435"></a>

## FSlateOpenGLContext::FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 171 · function

```
FSlateOpenGLContext::FSlateOpenGLContext()
```

AST · строки 171–179

```
172 Инициализирует — : WindowHandle(NULL) , Context(NULL) , bReleaseWindowOnDestroy(false) #if LINUX_USE_OPENGL_3_2 , VertexArrayObject(0)
178 Пустое тело функции.
```

<a id="sym-966436"></a>

## FSlateOpenGLContext::~FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 181 · function

```
FSlateOpenGLContext::~FSlateOpenGLContext()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает Destroy()
```

<a id="sym-966437"></a>

## FSlateOpenGLContext::Initialize

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 186 · function

```
void FSlateOpenGLContext::Initialize(void * InWindow,const FSlateOpenGLContext * SharedContext)
```

AST · строки 186–281

```
188 Записывает в WindowHandle значение (SDL_Window*)InWindow
190 Если ( WindowHandle == NULL )
192   Записывает в WindowHandle значение CreateDummyGLWindow()
193   Записывает в bReleaseWindowOnDestroy значение true
196 Если (SDL_GL_LoadLibrary(nullptr) == false)
198   Объявляет — FString SdlError(ANSI_TO_TCHAR(SDL_GetError()));
199   Вызывает UE_LOGF(LogInit, Fatal, "FSlateOpenGLContext::Initialize - Unable to dynamically load libGL: %ls\n.", *SdlError)
202 Объявляет — int OpenGLMajorVersionToUse = 2;
203 Объявляет — int OpenGLMinorVersionToUse = 1;
205 Ветка препроцессора — #if LINUX_USE_OPENGL_3_2
206   Записывает в OpenGLMajorVersionToUse значение 3
207   Записывает в OpenGLMinorVersionToUse значение 2
210 Вызывает SDL_GL_SetAttribute( SDL_GL_CONTEXT_MAJOR_VERSION, OpenGLMajorVersionToUse )
211 Вызывает SDL_GL_SetAttribute( SDL_GL_CONTEXT_MINOR_VERSION, OpenGLMinorVersionToUse )
212 Вызывает SDL_GL_SetAttribute( SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE )
214 Если (PlatformOpenGLDebugCtx())
216   Вызывает SDL_GL_SetAttribute(SDL_GL_CONTEXT_FLAGS, SDL_GL_CONTEXT_DEBUG_FLAG)
219 Если ( SharedContext )
221   Вызывает SDL_GL_SetAttribute( SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 1 )
222   Вызывает SDL_GL_MakeCurrent( SharedContext->WindowHandle, SharedContext->Context )
224 Иначе
226   Вызывает SDL_GL_SetAttribute( SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 0 )
229 Вызывает UE_LOGF(LogInit, Log, "FSlateOpenGLContext::Initialize - creating OpenGL %d.%d context", OpenGLMajorVersionToUse, OpenGLMinorVersionToUse)
230 Записывает в Context значение SDL_GL_CreateContext( WindowHandle )
231 Если (Context == nullptr)
233   Объявляет — FString SdlError(ANSI_TO_TCHAR(SDL_GetError()));
236   Объявляет — int OpenGLMajorVersion = -1;
237   Объявляет — int OpenGLMinorVersion = -1;
238   Вызывает SDL_GL_GetAttribute( SDL_GL_CONTEXT_MAJOR_VERSION, &OpenGLMajorVersion )
239   Вызывает SDL_GL_GetAttribute( SDL_GL_CONTEXT_MINOR_VERSION, &OpenGLMinorVersion )
241   Вызывает UE_LOGF(LogInit, Fatal, "FSlateOpenGLContext::Initialize - Could not create OpenGL %d.%d context, SDL error: '%ls'", OpenGLMajorVersion, OpenGLMinorVersion, *SdlError )
246   Завершает вызов без значения
248 Вызывает SDL_GL_MakeCurrent( WindowHandle, Context )
250 Вызывает LoadOpenGLExtensions()
252 Если (PlatformOpenGLDebugCtx())
254   Если (glDebugMessageCallbackARB)
256     Ветка препроцессора — #if GL_ARB_debug_output || GL_KHR_debug
258       Вызывает glEnable(GL_DEBUG_OUTPUT_SYNCHRONOUS)
259       Вызывает glDebugMessageCallbackARB(GLDEBUGPROCARB(OpenGLDebugMessageCallbackARB), /*UserParam=*/ nullptr)
260       Вызывает checkf(glGetError() == GL_NO_ERROR, TEXT("Could not register glDebugMessageCallbackARB()"))
262       Если (glDebugMessageControlARB)
264         Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_APPLICATION_ARB, GL_DEBUG_TYPE_MARKER, GL_DONT_CARE, 0, NULL, GL_FALSE)
265         Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_APPLICATION_ARB, GL_DEBUG_TYPE_PUSH_GROUP, GL_DONT_CARE, 0, NULL, GL_FALSE)
266         Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_APPLICATION_ARB, GL_DEBUG_TYPE_POP_GROUP, GL_DONT_CARE, 0, NULL, GL_FALSE)
267         Ветка препроцессора — #ifdef GL_KHR_debug
268           Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_API_ARB, GL_DEBUG_TYPE_OTHER_ARB, GL_DEBUG_SEVERITY_NOTIFICATION, 0, NULL, GL_FALSE)
270         Вызывает UE_LOGF(LogStandaloneRenderer,Verbose,"disabling reporting back of debug groups and markers to the OpenGL debug output callback")
276 Ветка препроцессора — #if LINUX_USE_OPENGL_3_2
278   Вызывает glGenVertexArrays(1, &VertexArrayObject)
279   Вызывает glBindVertexArray(VertexArrayObject)
```

<a id="sym-966438"></a>

## FSlateOpenGLContext::Destroy

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 283 · function

```
void FSlateOpenGLContext::Destroy()
```

AST · строки 283–301

```
285 Если ( WindowHandle != NULL )
287   Вызывает SDL_GL_MakeCurrent( NULL, NULL )
288   Ветка препроцессора — #if LINUX_USE_OPENGL_3_2
289     Вызывает glDeleteVertexArrays(1, &VertexArrayObject)
291   Вызывает SDL_GL_DestroyContext( Context )
293   Если ( bReleaseWindowOnDestroy )
295     Вызывает SDL_DestroyWindow( WindowHandle )
298   Записывает в WindowHandle значение NULL
```

<a id="sym-966439"></a>

## FSlateOpenGLContext::MakeCurrent

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLContext.cpp, строка 303 · function

```
void FSlateOpenGLContext::MakeCurrent()
```

AST · строки 303–314

```
305 Если ( WindowHandle )
307   Если (SDL_GL_MakeCurrent( WindowHandle, Context ) == 0)
309     Ветка препроцессора — #if LINUX_USE_OPENGL_3_2
310       Вызывает glBindVertexArray(VertexArrayObject)
```

<a id="sym-966440"></a>

## FSlateOpenGLViewport::FSlateOpenGLViewport

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLViewport.cpp, строка 9 · function

```
FSlateOpenGLViewport::FSlateOpenGLViewport()
```

AST · строки 9–12

```
10 Инициализирует — : bFullscreen(false)
11 Пустое тело функции.
```

<a id="sym-966441"></a>

## FSlateOpenGLViewport::Initialize

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLViewport.cpp, строка 14 · function

```
void FSlateOpenGLViewport::Initialize(TSharedRef<SWindow> InWindow,const FSlateOpenGLContext & SharedContext)
```

AST · строки 14–29

```
16 Объявляет — TSharedRef<FGenericWindow> NativeWindow = InWindow->GetNativeWindow().ToSharedRef();
17 Вызывает RenderingContext.Initialize(NativeWindow->GetOSWindowHandle(), &SharedContext)
20 Объявляет — const int32 Width = FMath::TruncToInt(InWindow->GetSizeInScreen().X);
21 Объявляет — const int32 Height = FMath::TruncToInt(InWindow->GetSizeInScreen().Y);
23 Записывает в ProjectionMatrix значение CreateProjectionMatrix( Width, Height )
25 Записывает в ViewportRect.Right значение Width
26 Записывает в ViewportRect.Bottom значение Height
27 Записывает в ViewportRect.Top значение 0
28 Записывает в ViewportRect.Left значение 0
```

<a id="sym-966442"></a>

## FSlateOpenGLViewport::Destroy

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLViewport.cpp, строка 31 · function

```
void FSlateOpenGLViewport::Destroy()
```

Передаёт управление RenderingContext.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает RenderingContext.Destroy()
```

<a id="sym-966443"></a>

## FSlateOpenGLViewport::MakeCurrent

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLViewport.cpp, строка 36 · function

```
void FSlateOpenGLViewport::MakeCurrent()
```

Передаёт управление RenderingContext.MakeCurrent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает RenderingContext.MakeCurrent()
```

<a id="sym-966444"></a>

## FSlateOpenGLViewport::SwapBuffers

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLViewport.cpp, строка 41 · function

```
void FSlateOpenGLViewport::SwapBuffers()
```

Передаёт управление SDL_GL_SwapWindow с аргументами  RenderingContext.WindowHandle . Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает SDL_GL_SwapWindow( RenderingContext.WindowHandle )
```

<a id="sym-966445"></a>

## FSlateOpenGLViewport::Resize

Source/Developer/StandaloneRenderer/Private/Linux/OpenGL/SlateOpenGLViewport.cpp, строка 46 · function

```
void FSlateOpenGLViewport::Resize(int32 Width,int32 Height,bool bInFullscreen)
```

AST · строки 46–53

```
48 Записывает в ViewportRect.Right значение Width
49 Записывает в ViewportRect.Bottom значение Height
50 Записывает в bFullscreen значение bInFullscreen
52 Записывает в ProjectionMatrix значение CreateProjectionMatrix( Width, Height )
```

<a id="sym-966446"></a>

## LockGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 17 · function

```
void LockGLContext(NSOpenGLContext * Context)
```

AST с фрагментами · строки 17–20

```
19 Фрагмент с неоднозначным синтаксисом — [Context lock]
19 Операция — ;
```

<a id="sym-966447"></a>

## UnlockGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 22 · function

```
void UnlockGLContext(NSOpenGLContext * Context)
```

AST с фрагментами · строки 22–26

```
25 Фрагмент с неоднозначным синтаксисом — [Context unlock]
25 Операция — ;
```

<a id="sym-966448"></a>

## LockGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 65 · prototype

```
LockGLContext(context)
```

Реализация для этой записи пока не установлена.

<a id="sym-966449"></a>

## glBindFramebuffer

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 109 · prototype

```
glBindFramebuffer(GL_READ_FRAMEBUFFER,Framebuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-966450"></a>

## glReadBuffer

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 110 · prototype

```
glReadBuffer(GL_COLOR_ATTACHMENT0)
```

Реализация для этой записи пока не установлена.

<a id="sym-966451"></a>

## glBindFramebuffer

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 113 · prototype

```
glBindFramebuffer(GL_READ_FRAMEBUFFER,CurrentReadFramebuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-966452"></a>

## glClear

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 118 · prototype

```
glClear(GL_COLOR_BUFFER_BIT)
```

Реализация для этой записи пока не установлена.

<a id="sym-966453"></a>

## MacOpenGLContextReconfigurationCallBack

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 135 · function

```
@end void MacOpenGLContextReconfigurationCallBack(CGDirectDisplayID Display,CGDisplayChangeSummaryFlags Flags,void * UserInfo)
```

AST · строки 135–142

```
137 Объявляет — FSlateOpenGLContext* Context = (FSlateOpenGLContext*)UserInfo;
138 Если (Context)
140   Записывает в Context->bNeedsUpdate значение true
```

<a id="sym-966454"></a>

## FSlateOpenGLContext::FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 144 · function

```
FSlateOpenGLContext::FSlateOpenGLContext()
```

AST · строки 144–150

```
145 Инициализирует — : View(NULL) , PixelFormat(NULL) , Context(NULL) , bNeedsUpdate(false)
149 Пустое тело функции.
```

<a id="sym-966455"></a>

## FSlateOpenGLContext::~FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 152 · function

```
FSlateOpenGLContext::~FSlateOpenGLContext()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Destroy()
```

<a id="sym-966456"></a>

## FSlateOpenGLContext::Initialize

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 157 · function

```
void FSlateOpenGLContext::Initialize(void * InWindow,const FSlateOpenGLContext * SharedContext)
```

AST с фрагментами · строки 157–201

```
159 Объявляет — NSOpenGLPixelFormatAttribute Attributes[] = { kCGLPFAAccelerated, kCGLPFANoRecovery, kCGLPFASupportsAutomaticGraphicsSwitching, kCGLPFADoubleBuffer, kCGLPFAColorSize, 32, 0 };
170 Обновляет PixelFormat операцией = [[NSOpenGLPixelFormat alloc] initWithAttributes:Attributes]; с Context = [[NSOpenGLContext alloc] initWithFormat:PixelFormat shareContext:SharedContext ? SharedContext->Context : NULL
173 Объявляет — NSWindow* Window = (NSWindow*)InWindow;
174 Если (Window)
176   Объявляет — const NSRect ViewRect = NSMakeRect(0, 0, Window.frame.size.width, Window.frame.size.height);
177   Операция — View = [[FSlateCocoaView alloc] initWithFrame:ViewRect context:Context pixelFormat:PixelFormat];
178   Фрагмент с неоднозначным синтаксисом — [View setAutoresizingMask:NSViewWidthSizable | NSViewHeightSizable]
178   Операция — ;
179   Если (FPlatformApplicationMisc::IsHighDPIModeEnabled())
181     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS [View setWantsBestResolutionOpenGLSurface : YES]
183     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS } MainThreadCall(^{ [View setWantsLayer:YES]; [Window setContentView:View]; [[Window standardWindowButton:NSWindowCloseButton] setAction:@selector(performClose:)]; });
193     Записывает в View.layer.magnificationFilter значение kCAFilterNearest
194     Записывает в View.layer.minificationFilter значение kCAFilterNearest
197   Фрагмент с неоднозначным синтаксисом — [Context update]
197   Операция — ;
198   Вызывает MakeCurrent()
200   Вызывает CGDisplayRegisterReconfigurationCallback(&MacOpenGLContextReconfigurationCallBack, this)
```

<a id="sym-966457"></a>

## FSlateOpenGLContext::Destroy

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 203 · function

```
void FSlateOpenGLContext::Destroy()
```

AST с фрагментами · строки 203–236

```
205 Если (View)
207   Вызывает LockGLContext(Context)
208   Объявляет — NSOpenGLContext* Current = [NSOpenGLContext currentContext]; [Context makeCurrentContext]; FSlateCocoaView* SlateView = ((FSlateCocoaView*)View);
211   Если (SlateView->Framebuffer)
213     Вызывает glDeleteFramebuffers(1, &SlateView->Framebuffer)
214     Записывает в SlateView->Framebuffer значение 0
216   Если (SlateView->Renderbuffer)
218     Вызывает glDeleteRenderbuffers(1, &SlateView->Renderbuffer)
219     Записывает в SlateView->Renderbuffer значение 0
221   Фрагмент с неоднозначным синтаксисом — [Current makeCurrentContext]; [View release]
223   Операция — ;
224   Записывает в View значение NULL
227   Вызывает CGDisplayRemoveReconfigurationCallback(&MacOpenGLContextReconfigurationCallBack, this)
229   Фрагмент с неоднозначным синтаксисом — [PixelFormat release]; [Context clearDrawable]
230   Операция — ;
231   Вызывает UnlockGLContext(Context)
232   Фрагмент с неоднозначным синтаксисом — [Context release]
232   Операция — ;
233   Записывает в PixelFormat значение NULL
234   Записывает в Context значение NULL
```

<a id="sym-966458"></a>

## FSlateOpenGLContext::MakeCurrent

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLContext.cpp, строка 238 · function

```
void FSlateOpenGLContext::MakeCurrent()
```

AST с фрагментами · строки 238–246

```
240 Если (bNeedsUpdate)
242   Фрагмент с неоднозначным синтаксисом — [Context update]
242   Операция — ;
243   Записывает в bNeedsUpdate значение false
245 Фрагмент с неоднозначным синтаксисом — [Context makeCurrentContext]
245 Операция — ;
```

<a id="sym-966459"></a>

## LockGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLMac.h, строка 13 · prototype

```
void LockGLContext(NSOpenGLContext * Context)
```

[Разбор связанной реализации](symbols-0967.md#sym-966446)

<a id="sym-966460"></a>

## UnlockGLContext

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLMac.h, строка 14 · prototype

```
void UnlockGLContext(NSOpenGLContext * Context)
```

[Разбор связанной реализации](symbols-0967.md#sym-966447)

<a id="sym-966461"></a>

## FSlateOpenGLViewport::FSlateOpenGLViewport

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLViewport.cpp, строка 11 · function

```
FSlateOpenGLViewport::FSlateOpenGLViewport()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-966462"></a>

## FSlateOpenGLViewport::Initialize

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLViewport.cpp, строка 15 · function

```
void FSlateOpenGLViewport::Initialize(TSharedRef<SWindow> InWindow,const FSlateOpenGLContext & SharedContext)
```

AST · строки 15–27

```
17 Объявляет — TSharedRef<FGenericWindow> NativeWindow = InWindow->GetNativeWindow().ToSharedRef();
18 Вызывает RenderingContext.Initialize(NativeWindow->GetOSWindowHandle(), &SharedContext)
20 Объявляет — const int32 Width = FMath::TruncToInt(InWindow->GetSizeInScreen().X);
21 Объявляет — const int32 Height = FMath::TruncToInt(InWindow->GetSizeInScreen().Y);
23 Записывает в ViewportRect.Top значение 0
24 Записывает в ViewportRect.Left значение 0
26 Вызывает Resize(Width, Height, false)
```

<a id="sym-966463"></a>

## FSlateOpenGLViewport::Destroy

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLViewport.cpp, строка 29 · function

```
void FSlateOpenGLViewport::Destroy()
```

Передаёт управление RenderingContext.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает RenderingContext.Destroy()
```

<a id="sym-966464"></a>

## FSlateOpenGLViewport::MakeCurrent

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLViewport.cpp, строка 34 · function

```
void FSlateOpenGLViewport::MakeCurrent()
```

AST · строки 34–39

```
36 Вызывает LockGLContext(RenderingContext.Context)
37 Вызывает RenderingContext.MakeCurrent()
38 Вызывает glBindFramebuffer(GL_FRAMEBUFFER, ((FSlateCocoaView*)RenderingContext.View)->Framebuffer)
```

<a id="sym-966465"></a>

## FSlateOpenGLViewport::SwapBuffers

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLViewport.cpp, строка 41 · function

```
void FSlateOpenGLViewport::SwapBuffers()
```

AST с фрагментами · строки 41–50

```
43 Вызывает glFlushRenderAPPLE()
44 Фрагмент с неоднозначным синтаксисом — [(FCocoaWindow*)[RenderingContext.View window] startRendering]
44 Операция — ;
45 Операция — MainThreadCall(^{ [RenderingContext.View setNeedsDisplay:YES]; }, false
48 Вызывает glBindFramebuffer(GL_FRAMEBUFFER, ((FSlateCocoaView*)RenderingContext.View)->Framebuffer)
49 Вызывает UnlockGLContext(RenderingContext.Context)
```

<a id="sym-966466"></a>

## FSlateOpenGLViewport::Resize

Source/Developer/StandaloneRenderer/Private/Mac/OpenGL/SlateOpenGLViewport.cpp, строка 52 · function

```
void FSlateOpenGLViewport::Resize(int32 Width,int32 Height,bool bInFullscreen)
```

AST с фрагментами · строки 52–98

```
54 Записывает в ViewportRect.Right значение Width
55 Записывает в ViewportRect.Bottom значение Height
58 Записывает в ProjectionMatrix значение CreateProjectionMatrix(Width, Height)
60 Если (RenderingContext.Context && RenderingContext.View && Width > 0 && Height > 0)
62   Вызывает LockGLContext(RenderingContext.Context)
63   Записывает в ((FSlateCocoaView*)RenderingContext.View)->ViewportRect значение ViewportRect
65   Объявляет — GLuint& Framebuffer = ((FSlateCocoaView*)RenderingContext.View)->Framebuffer;
66   Объявляет — GLuint& Renderbuffer = ((FSlateCocoaView*)RenderingContext.View)->Renderbuffer;
68   Если (Framebuffer == 0)
70     Вызывает glGenFramebuffers(1, &Framebuffer)
71     Вызывает check(Framebuffer)
74   Если (Renderbuffer == 0)
76     Вызывает glGenRenderbuffers(1, &Renderbuffer)
77     Вызывает check(Renderbuffer)
80   Объявляет — int32 CurrentDrawFramebuffer = 0;
81   Объявляет — int32 CurrentReadFramebuffer = 0;
82   Вызывает glGetIntegerv(GL_DRAW_FRAMEBUFFER_BINDING, &CurrentDrawFramebuffer)
83   Вызывает glGetIntegerv(GL_READ_FRAMEBUFFER_BINDING, &CurrentReadFramebuffer)
85   Вызывает glBindRenderbuffer(GL_RENDERBUFFER, Renderbuffer)
86   Вызывает glRenderbufferStorage(GL_RENDERBUFFER, GL_RGB, Width, Height)
87   Вызывает glBindRenderbuffer(GL_RENDERBUFFER, 0)
89   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Framebuffer)
90   Вызывает glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, Renderbuffer)
92   Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, CurrentDrawFramebuffer)
93   Вызывает glBindFramebuffer(GL_READ_FRAMEBUFFER, CurrentReadFramebuffer)
95   Фрагмент с неоднозначным синтаксисом — [RenderingContext.Context update]
95   Операция — ;
96   Вызывает UnlockGLContext(RenderingContext.Context)
```

<a id="sym-966467"></a>

## LoadOpenGLExtensions

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLExtensions.cpp, строка 79 · function

```
void LoadOpenGLExtensions()
```

AST · строки 79–133

```
81 Ветка препроцессора — #if PLATFORM_WINDOWS
82   Если ( !bOpenGLExtensionsLoaded )
85     Записывает в bOpenGLExtensionsLoaded значение true
86     Записывает в glGenBuffers значение (PFNGLGENBUFFERSARBPROC) wglGetProcAddress("glGenBuffers")
87     Записывает в glBindBuffer значение (PFNGLBINDBUFFERARBPROC) wglGetProcAddress("glBindBuffer")
88     Записывает в glBufferData значение (PFNGLBUFFERDATAARBPROC) wglGetProcAddress("glBufferData")
89     Записывает в glDeleteBuffers значение (PFNGLDELETEBUFFERSARBPROC) wglGetProcAddress("glDeleteBuffers")
90     Записывает в glMapBuffer значение (PFNGLMAPBUFFERARBPROC) wglGetProcAddress("glMapBuffer")
91     Записывает в glUnmapBuffer значение (PFNGLUNMAPBUFFERARBPROC) wglGetProcAddress("glUnmapBuffer")
92     Записывает в glDrawRangeElements значение (PFNGLDRAWRANGEELEMENTSPROC) wglGetProcAddress("glDrawRangeElements")
93     Записывает в glBlendEquation значение (PFNGLBLENDEQUATIONPROC) wglGetProcAddress("glBlendEquation")
94     Записывает в glActiveTexture значение (PFNGLACTIVETEXTUREARBPROC) wglGetProcAddress("glActiveTexture")
96     Записывает в glCreateShader значение (PFNGLCREATESHADERPROC) wglGetProcAddress("glCreateShader")
97     Записывает в glShaderSource значение (PFNGLSHADERSOURCEPROC) wglGetProcAddress("glShaderSource")
98     Записывает в glCompileShader значение (PFNGLCOMPILESHADERPROC) wglGetProcAddress("glCompileShader")
99     Записывает в glGetShaderInfoLog значение (PFNGLGETSHADERINFOLOGPROC) wglGetProcAddress("glGetShaderInfoLog")
100     Записывает в glCreateProgram значение (PFNGLCREATEPROGRAMPROC) wglGetProcAddress("glCreateProgram")
101     Записывает в glAttachShader значение (PFNGLATTACHSHADERPROC) wglGetProcAddress("glAttachShader")
102     Записывает в glDetachShader значение (PFNGLDETACHSHADERPROC) wglGetProcAddress("glDetachShader")
103     Записывает в glLinkProgram значение (PFNGLLINKPROGRAMPROC) wglGetProcAddress("glLinkProgram")
104     Записывает в glGetProgramInfoLog значение (PFNGLGETPROGRAMINFOLOGPROC) wglGetProcAddress("glGetProgramInfoLog")
105     Записывает в glUseProgram значение (PFNGLUSEPROGRAMPROC) wglGetProcAddress("glUseProgram")
106     Записывает в glDeleteShader значение (PFNGLDELETESHADERPROC) wglGetProcAddress("glDeleteShader")
107     Записывает в glDeleteProgram значение (PFNGLDELETEPROGRAMPROC) wglGetProcAddress("glDeleteProgram")
108     Записывает в glGetShaderiv значение (PFNGLGETPROGRAMIVPROC) wglGetProcAddress("glGetShaderiv")
109     Записывает в glGetProgramiv значение (PFNGLGETPROGRAMIVPROC) wglGetProcAddress("glGetProgramiv")
110     Записывает в glGetUniformLocation значение (PFNGLGETUNIFORMLOCATIONPROC) wglGetProcAddress("glGetUniformLocation")
111     Записывает в glUniform1f значение (PFNGLUNIFORM1FPROC) wglGetProcAddress("glUniform1f")
112     Записывает в glUniform2f значение (PFNGLUNIFORM2FPROC) wglGetProcAddress("glUniform2f")
113     Записывает в glUniform3f значение (PFNGLUNIFORM3FPROC) wglGetProcAddress("glUniform3f")
114     Записывает в glUniform3fv значение (PFNGLUNIFORM3FVPROC) wglGetProcAddress("glUniform3fv")
115     Записывает в glUniform4f значение (PFNGLUNIFORM4FPROC) wglGetProcAddress("glUniform4f")
116     Записывает в glUniform4fv значение (PFNGLUNIFORM4FVPROC) wglGetProcAddress("glUniform4fv")
117     Записывает в glUniform1i значение (PFNGLUNIFORM1IPROC) wglGetProcAddress("glUniform1i")
118     Записывает в glUniformMatrix4fv значение (PFNGLUNIFORMMATRIX4FVPROC) wglGetProcAddress("glUniformMatrix4fv")
119     Записывает в glVertexAttribPointer значение (PFNGLVERTEXATTRIBPOINTERPROC) wglGetProcAddress("glVertexAttribPointer")
120     Записывает в glBindAttribLocation значение (PFNGLBINDATTRIBLOCATIONPROC) wglGetProcAddress("glBindAttribLocation")
121     Записывает в glEnableVertexAttribArray значение (PFNGLENABLEVERTEXATTRIBARRAYPROC) wglGetProcAddress("glEnableVertexAttribArray")
122     Записывает в glDisableVertexAttribArray значение (PFNGLDISABLEVERTEXATTRIBARRAYPROC)wglGetProcAddress("glDisableVertexAttribArray")
123     Записывает в glGetActiveAttrib значение (PFNGLGETACTIVEATTRIBPROC) wglGetProcAddress("glGetActiveAttrib")
124     Записывает в glGetActiveUniform значение (PFNGLGETACTIVEUNIFORMPROC) wglGetProcAddress("glGetActiveUniform")
125     Записывает в glGetAttachedShaders значение (PFNGLGETATTACHEDSHADERSPROC) wglGetProcAddress("glGetAttachedShaders")
126     Записывает в glGetAttribLocation значение (PFNGLGETATTRIBLOCATIONPROC) wglGetProcAddress("glGetAttribLocation")
128   Ветка препроцессора — #elif PLATFORM_LINUX
129     Операция — #define GET_GL_ENTRYPOINTS(Type,Func) { Func = reinterpret_cast<Type>(SDL_GL_GetProcAddress(#Func)); if (NULL == Func) { UE_LOGF(LogInit, Fatal, "Failed to find entry point for %ls", TEXT(#Func)); }}
130     Вызывает ENUM_GL_ENTRYPOINTS(GET_GL_ENTRYPOINTS)
```

<a id="sym-966468"></a>

## ENUM_GL_ENTRYPOINTS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLExtensions.h, строка 125 · prototype

```
ENUM_GL_ENTRYPOINTS(DECLARE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-509)

Употребления имени в той же области · [строка 130](symbols-0967.md#sym-966467)

<a id="sym-966469"></a>

## LoadOpenGLExtensions

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLExtensions.h, строка 129 · prototype

```
void LoadOpenGLExtensions()
```

[Разбор связанной реализации](symbols-0967.md#sym-966467)

<a id="sym-966470"></a>

## FSlateOpenGLIndexBuffer::FSlateOpenGLIndexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 8 · function

```
FSlateOpenGLIndexBuffer::FSlateOpenGLIndexBuffer()
```

AST · строки 8–13

```
9 Инициализирует — : MaxNumIndices(0) , BufferID(0)
11 Пустое тело функции.
```

<a id="sym-966471"></a>

## FSlateOpenGLIndexBuffer::~FSlateOpenGLIndexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 15 · function

```
FSlateOpenGLIndexBuffer::~FSlateOpenGLIndexBuffer()
```

Передаёт управление DestroyBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает DestroyBuffer()
```

<a id="sym-966472"></a>

## FSlateOpenGLIndexBuffer::ConditionalCreateBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 23 · function

```
void FSlateOpenGLIndexBuffer::ConditionalCreateBuffer()
```

AST · строки 23–30

```
26 Если ( !IsValid() )
28   Вызывает glGenBuffers( 1, &BufferID )
```

<a id="sym-966473"></a>

## FSlateOpenGLIndexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 36 · function

```
void FSlateOpenGLIndexBuffer::ResizeBuffer(uint32 NumIndices)
```

AST · строки 36–84

```
39 Если ( NumIndices > MaxNumIndices )
42   Объявляет — uint32 CurrentBufferSize = MaxNumIndices*sizeof(SlateIndex);
43   Объявляет — uint8 *SavedIndices = NULL;
46   Если ( MaxNumIndices > 0 )
48     Объявляет — void *Indices = Lock( 0 );
50     Записывает в SavedIndices значение new uint8[CurrentBufferSize]
51     Вызывает FMemory::Memcpy( SavedIndices, Indices, CurrentBufferSize )
53     Вызывает Unlock()
56     Вызывает DestroyBuffer()
60   Записывает в BufferSize значение NumIndices*sizeof(SlateIndex)
62   Вызывает ConditionalCreateBuffer()
65   Вызывает Bind()
67   Записывает в MaxNumIndices значение NumIndices
70   Вызывает glBufferData( GL_ELEMENT_ARRAY_BUFFER, BufferSize, NULL, GL_DYNAMIC_DRAW )
73   Если ( SavedIndices )
75     Объявляет — void *Indices = Lock( 0 );
77     Вызывает FMemory::Memcpy( Indices, SavedIndices, CurrentBufferSize )
79     Вызывает Unlock()
81     Операция — delete[] SavedIndices
```

<a id="sym-966474"></a>

## FSlateOpenGLIndexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 89 · function

```
void * FSlateOpenGLIndexBuffer::Lock(uint32 FirstIndex)
```

AST · строки 89–102

```
92 Вызывает Bind()
96 Вызывает glBufferData( GL_ELEMENT_ARRAY_BUFFER, BufferSize, NULL, GL_DYNAMIC_DRAW )
97 Объявляет — void* Data = glMapBuffer( GL_ELEMENT_ARRAY_BUFFER, GL_WRITE_ONLY );
98 Вызывает check(Data)
100 Объявляет — uint32 Offset = FirstIndex * sizeof(SlateIndex);
101 Возвращает (void*)((SlateIndex*)Data + FirstIndex)
```

<a id="sym-966475"></a>

## FSlateOpenGLIndexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 107 · function

```
void FSlateOpenGLIndexBuffer::Unlock()
```

AST · строки 107–111

```
109 Вызывает Bind()
110 Вызывает glUnmapBuffer( GL_ELEMENT_ARRAY_BUFFER )
```

<a id="sym-966476"></a>

## FSlateOpenGLIndexBuffer::Bind

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 116 · function

```
void FSlateOpenGLIndexBuffer::Bind()
```

Передаёт управление glBindBuffer с аргументами  GL_ELEMENT_ARRAY_BUFFER, BufferID . Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает glBindBuffer( GL_ELEMENT_ARRAY_BUFFER, BufferID )
```

<a id="sym-966477"></a>

## FSlateOpenGLIndexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.cpp, строка 124 · function

```
void FSlateOpenGLIndexBuffer::DestroyBuffer()
```

AST · строки 124–131

```
126 Если ( IsValid() )
128   Вызывает glDeleteBuffers( 1, &BufferID )
129   Записывает в BufferID значение 0
```

<a id="sym-966478"></a>

## FSlateOpenGLIndexBuffer::FSlateOpenGLIndexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 15 · prototype

```
FSlateOpenGLIndexBuffer::FSlateOpenGLIndexBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966470)

<a id="sym-966479"></a>

## FSlateOpenGLIndexBuffer::~FSlateOpenGLIndexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 16 · prototype

```
FSlateOpenGLIndexBuffer::~FSlateOpenGLIndexBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966471)

<a id="sym-966480"></a>

## FSlateOpenGLIndexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 21 · prototype

```
void FSlateOpenGLIndexBuffer::DestroyBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966477)

Комментарий исходника

```
Releases the index buffers resource.
```

<a id="sym-966481"></a>

## FSlateOpenGLIndexBuffer::GetMaxNumIndices

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 26 · function

```
uint32 FSlateOpenGLIndexBuffer::GetMaxNumIndices() const
```

AST · строки 26–26

```
26 Возвращает MaxNumIndices
```

<a id="sym-966482"></a>

## FSlateOpenGLIndexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 32 · prototype

```
void FSlateOpenGLIndexBuffer::ResizeBuffer(uint32 NumIndices)
```

[Разбор связанной реализации](symbols-0967.md#sym-966473)

Комментарий исходника

```
Resizes the buffer to the passed in number of indices.  
Preserves internal data
```

<a id="sym-966483"></a>

## FSlateOpenGLIndexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 37 · prototype

```
void * FSlateOpenGLIndexBuffer::Lock(uint32 FirstIndex)
```

[Разбор связанной реализации](symbols-0967.md#sym-966474)

Комментарий исходника

```
Locks the index buffer, returning a pointer to the indices
```

<a id="sym-966484"></a>

## FSlateOpenGLIndexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 42 · prototype

```
void FSlateOpenGLIndexBuffer::Unlock()
```

[Разбор связанной реализации](symbols-0967.md#sym-966475)

Комментарий исходника

```
Unlocks the buffer.  Pointers to buffer data will no longer be valid after this call
```

<a id="sym-966485"></a>

## FSlateOpenGLIndexBuffer::Bind

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 47 · prototype

```
void FSlateOpenGLIndexBuffer::Bind()
```

[Разбор связанной реализации](symbols-0967.md#sym-966476)

Комментарий исходника

```
Binds the buffer so it can be accessed
```

<a id="sym-966486"></a>

## FSlateOpenGLIndexBuffer::IsValid

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 52 · function

```
bool FSlateOpenGLIndexBuffer::IsValid() const
```

Результат определяет оператор != для левого операнда BufferID и правого операнда 0.

AST · строки 52–52

```
52 Возвращает BufferID != 0
```

<a id="sym-966487"></a>

## FSlateOpenGLIndexBuffer::ConditionalCreateBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 57 · prototype

```
void FSlateOpenGLIndexBuffer::ConditionalCreateBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966472)

Комментарий исходника

```
Initializes the index buffers resource if needed
```

<a id="sym-966488"></a>

## FSlateOpenGLIndexBuffer::FSlateOpenGLIndexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 66 · prototype

```
FSlateOpenGLIndexBuffer::FSlateOpenGLIndexBuffer(const FSlateOpenGLIndexBuffer &)
```

Комментарий исходника

```
Hidden copy methods.
```

<a id="sym-966489"></a>

## FSlateOpenGLIndexBuffer::operator =

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLIndexBuffer.h, строка 67 · prototype

```
void FSlateOpenGLIndexBuffer::operator =(const FSlateOpenGLIndexBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-966490"></a>

## FSlateOpenGLFontAtlasFactory::~FSlateOpenGLFontAtlasFactory

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 23 · function

```
FSlateOpenGLFontAtlasFactory::~FSlateOpenGLFontAtlasFactory()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-966491"></a>

## FSlateOpenGLFontAtlasFactory::GetAtlasSize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 27 · function

```
FIntPoint FSlateOpenGLFontAtlasFactory::GetAtlasSize(ESlateFontAtlasContentType InContentType) const
```

AST · строки 27–42

```
29 Выбор ветви — switch (InContentType)
31   Ветка ESlateFontAtlasContentType::Alpha
32     Возвращает FIntPoint(GrayscaleTextureSize, GrayscaleTextureSize)
33   Ветка ESlateFontAtlasContentType::Color
34     Возвращает FIntPoint(ColorTextureSize, ColorTextureSize)
35   Ветка ESlateFontAtlasContentType::Msdf
36     Возвращает FIntPoint(SdfTextureSize, SdfTextureSize)
37   Ветка default
38     Вызывает checkNoEntry()
40     Возвращает FIntPoint(ColorTextureSize, ColorTextureSize)
```

<a id="sym-966492"></a>

## FSlateOpenGLFontAtlasFactory::CreateFontAtlas

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 44 · function

```
TSharedRef<FSlateFontAtlas> FSlateOpenGLFontAtlasFactory::CreateFontAtlas(ESlateFontAtlasContentType InContentType) const
```

AST · строки 44–52

```
46 Объявляет — const FIntPoint AtlasSize = GetAtlasSize(InContentType);
48 Объявляет — TSharedRef<FSlateFontTextureOpenGL> FontTexture = MakeShareable(new FSlateFontTextureOpenGL(AtlasSize.X, AtlasSize.Y, InContentType));
49 Вызывает FontTexture->CreateFontTexture()
51 Возвращает FontTexture
```

<a id="sym-966493"></a>

## FSlateOpenGLFontAtlasFactory::CreateNonAtlasedTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 54 · function

```
TSharedPtr<ISlateFontTexture> FSlateOpenGLFontAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–57

```
56 Возвращает nullptr
```

<a id="sym-966494"></a>

## CreateOpenGLFontServices

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 67 · function

```
TSharedRef<FSlateFontServices> CreateOpenGLFontServices()
```

AST · строки 67–72

```
69 Объявляет — const TSharedRef<FSlateFontCache> FontCache = MakeShareable(new FSlateFontCache(MakeShareable(new FSlateOpenGLFontAtlasFactory), ESlateTextureAtlasThreadId::Game));
71 Возвращает MakeShareable(new FSlateFontServices(FontCache, FontCache))
```

<a id="sym-966495"></a>

## FSlateOpenGLRenderer::FSlateOpenGLRenderer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 74 · function

```
FSlateOpenGLRenderer::FSlateOpenGLRenderer(const ISlateStyle & InStyle)
```

AST · строки 74–87

```
75 Инициализирует — : FSlateRenderer( CreateOpenGLFontServices() ) , Style( InStyle )
79 Записывает в ViewMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1))
84 Ветка препроцессора — #if PLATFORM_LINUX
85   Вызывает FPlatformApplicationMisc::UsingOpenGL()
```

<a id="sym-966496"></a>

## FSlateOpenGLRenderer::~FSlateOpenGLRenderer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 89 · function

```
FSlateOpenGLRenderer::~FSlateOpenGLRenderer()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-966497"></a>

## FSlateOpenGLRenderer::AcquireDrawBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 94 · function

```
FSlateDrawBuffer & FSlateOpenGLRenderer::AcquireDrawBuffer()
```

Границы Ctags · строки 94–103

```
96 Вызывает ensureMsgf(!DrawBuffer.IsLocked(), TEXT("The DrawBuffer is already locked. Make sure to ReleaseDrawBuffer the DrawBuffer"))
97 Вызывает DrawBuffer.Lock()
100 Вызывает DrawBuffer.ClearBuffer()
102 Возвращает DrawBuffer
```

<a id="sym-966498"></a>

## FSlateOpenGLRenderer::ReleaseDrawBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 105 · function

```
void FSlateOpenGLRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

AST · строки 105–109

```
107 Вызывает ensureMsgf(&DrawBuffer == &InWindowDrawBuffer, TEXT("It release a DrawBuffer that is not a member of the SlateNullRenderer"))
108 Вызывает InWindowDrawBuffer.Unlock()
```

<a id="sym-966499"></a>

## FSlateOpenGLRenderer::Initialize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 111 · function

```
bool FSlateOpenGLRenderer::Initialize()
```

AST · строки 111–132

```
113 Вызывает SharedContext.Initialize( NULL, NULL )
115 Записывает в TextureManager значение MakeShareable( new FSlateOpenGLTextureManager )
117 Записывает в RenderingPolicy значение MakeShareable( new FSlateOpenGLRenderingPolicy( SlateFontServices.ToSharedRef(), TextureManager.ToSharedRef() ) )
119 Записывает в ElementBatcher значение MakeUnique<FSlateElementBatcher>(RenderingPolicy.ToSharedRef())
121 Ветка препроцессора — #if !PLATFORM_USES_GLES
123   Вызывает LoadOpenGLExtensions()
126 Вызывает TextureManager->LoadUsedTextures()
129 Вызывает RenderingPolicy->ConditionalInitializeResources()
131 Возвращает true
```

<a id="sym-966500"></a>

## FSlateOpenGLRenderer::DrawWindows

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 139 · function

```
void FSlateOpenGLRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

AST · строки 139–213

```
141 Объявляет — const TSharedRef<FSlateFontCache> FontCache = SlateFontServices->GetFontCache();
144 Объявляет — const TArray< TSharedRef<FSlateWindowElementList> >& WindowElementLists = InWindowDrawBuffer.GetWindowElementLists();
146 Цикл — for( int32 ListIndex = 0; ListIndex < WindowElementLists.Num(); ++ListIndex )
148   Объявляет — FSlateWindowElementList& ElementList = *WindowElementLists[ListIndex];
150   Если ( ElementList.GetRenderWindow() )
152     Объявляет — SWindow* WindowToDraw = ElementList.GetRenderWindow();
154     Объявляет — const FVector2D WindowSize = WindowToDraw->GetSizeInScreen();
155     Если (WindowSize.X > 0 && WindowSize.Y > 0)
157       Объявляет — FSlateOpenGLViewport* Viewport = WindowToViewportMap.Find( WindowToDraw );
158       Вызывает check(Viewport)
161       Если ( WindowSize.X != Viewport->ViewportRect.Right || WindowSize.Y != Viewport->ViewportRect.Bottom )
164         Объявляет — const bool bFullscreen = false;
165         Вызывает Private_ResizeViewport( UE::Slate::CastToVector2f(WindowSize), *Viewport, bFullscreen )
168       Вызывает Viewport->MakeCurrent()
171       Вызывает TextureManager->UpdateCache()
174       Вызывает ElementBatcher->AddElements(ElementList)
177       Вызывает FontCache->UpdateCache()
181       Объявляет — bool bRequiresStencilTest = false;
183       Вызывает ElementBatcher->ResetBatches()
185       Объявляет — FSlateBatchData& BatchData = ElementList.GetBatchData();
187       Вызывает RenderingPolicy->BuildRenderingBuffers( BatchData )
189       Вызывает check(Viewport)
191       Вызывает glViewport( Viewport->ViewportRect.Left, Viewport->ViewportRect.Top, Viewport->ViewportRect.Right, Viewport->ViewportRect.Bottom )
193       Если (BatchData.GetRenderBatches().Num() > 0)
196         Вызывает RenderingPolicy->DrawElements( ViewMatrix*Viewport->ProjectionMatrix, WindowSize, BatchData.GetRenderBatches() )
199       Вызывает Viewport->SwapBuffers()
202       Вызывает ElementBatcher->ResetBatches()
208 Вызывает FontCache->ConditionalFlushCache()
209 Вызывает TextureManager->ConditionalFlushCache()
212 Вызывает DynamicBrushesToRemove.Empty()
```

<a id="sym-966501"></a>

## FSlateOpenGLRenderer::OnWindowDestroyed

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 218 · function

```
void FSlateOpenGLRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 218–228

```
220 Объявляет — FSlateOpenGLViewport* Viewport = WindowToViewportMap.Find( &InWindow.Get() );
221 Если ( Viewport )
223   Вызывает Viewport->Destroy()
225 Вызывает WindowToViewportMap.Remove( &InWindow.Get() )
227 Вызывает SharedContext.MakeCurrent()
```

<a id="sym-966502"></a>

## FSlateOpenGLRenderer::CreateViewport

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 230 · function

```
void FSlateOpenGLRenderer::CreateViewport(const TSharedRef<SWindow> InWindow)
```

AST · строки 230–240

```
232 Ветка препроцессора — #if UE_BUILD_DEBUG
234   Объявляет — FSlateOpenGLViewport* Viewport = WindowToViewportMap.Find( &InWindow.Get() );
235   Вызывает check(!Viewport)
238 Объявляет — FSlateOpenGLViewport& NewViewport = WindowToViewportMap.Add( &InWindow.Get(), FSlateOpenGLViewport() );
239 Вызывает NewViewport.Initialize( InWindow, SharedContext )
```

<a id="sym-966503"></a>

## FSlateOpenGLRenderer::RequestResize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 243 · function

```
void FSlateOpenGLRenderer::RequestResize(const TSharedPtr<SWindow> & InWindow,uint32 NewSizeX,uint32 NewSizeY)
```

AST · строки 243–246

```
244 Пустое тело функции.
```

<a id="sym-966504"></a>

## FSlateOpenGLRenderer::Private_ResizeViewport

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 248 · function

```
void FSlateOpenGLRenderer::Private_ResizeViewport(FVector2f WindowSize,FSlateOpenGLViewport & InViewport,bool bFullscreen)
```

AST · строки 248–254

```
250 Объявляет — uint32 Width = FMath::TruncToInt(WindowSize.X);
251 Объявляет — uint32 Height = FMath::TruncToInt(WindowSize.Y);
253 Вызывает InViewport.Resize( Width, Height, bFullscreen )
```

<a id="sym-966505"></a>

## FSlateOpenGLRenderer::UpdateFullscreenState

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 256 · function

```
void FSlateOpenGLRenderer::UpdateFullscreenState(const TSharedRef<SWindow> InWindow,uint32 OverrideResX,uint32 OverrideResY)
```

AST · строки 256–270

```
258 Объявляет — FSlateOpenGLViewport* Viewport = WindowToViewportMap.Find( &InWindow.Get() );
260 Если ( Viewport )
262   Объявляет — bool bFullscreen = IsViewportFullscreen( *InWindow );
268   Вызывает Private_ResizeViewport( FVector2f( Viewport->ViewportRect.Right, Viewport->ViewportRect.Bottom ), *Viewport, bFullscreen )
```

<a id="sym-966506"></a>

## FSlateOpenGLRenderer::ReleaseDynamicResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 273 · function

```
void FSlateOpenGLRenderer::ReleaseDynamicResource(const FSlateBrush & Brush)
```

Передаёт управление TextureManager->ReleaseDynamicTextureResource с аргументами  Brush . Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает TextureManager->ReleaseDynamicTextureResource( Brush )
```

<a id="sym-966507"></a>

## FSlateOpenGLRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 279 · function

```
bool FSlateOpenGLRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

AST · строки 279–282

```
281 Возвращает TextureManager->CreateDynamicTextureResource(ResourceName, Width, Height, Bytes) != NULL
```

<a id="sym-966508"></a>

## FSlateOpenGLRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 284 · function

```
bool FSlateOpenGLRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

AST · строки 284–287

```
286 Возвращает GenerateDynamicImageResource(ResourceName, TextureData->GetWidth(), TextureData->GetHeight(), TextureData->GetRawBytes())
```

<a id="sym-966509"></a>

## FSlateOpenGLRenderer::GetResourceHandle

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 290 · function

```
FSlateResourceHandle FSlateOpenGLRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Возвращает результат TextureManager->GetResourceHandle с аргументами Brush, LocalSize, DrawScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает TextureManager->GetResourceHandle(Brush, LocalSize, DrawScale)
```

<a id="sym-966510"></a>

## FSlateOpenGLRenderer::RemoveDynamicBrushResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 295 · function

```
void FSlateOpenGLRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

Передаёт управление DynamicBrushesToRemove.Add с аргументами  BrushToRemove . Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает DynamicBrushesToRemove.Add( BrushToRemove )
```

<a id="sym-966511"></a>

## FSlateOpenGLRenderer::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 301 · function

```
void FSlateOpenGLRenderer::LoadStyleResources(const ISlateStyle & InStyle)
```

AST · строки 301–307

```
303 Если ( TextureManager.IsValid() )
305   Вызывает TextureManager->LoadStyleResources( InStyle )
```

<a id="sym-966512"></a>

## FSlateOpenGLRenderer::CreateUpdatableTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 309 · function

```
FSlateUpdatableTexture * FSlateOpenGLRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

AST · строки 309–316

```
311 Объявляет — TArray<uint8> RawData;
312 Вызывает RawData.AddZeroed(Width * Height * 4)
313 Объявляет — FSlateOpenGLTexture* NewTexture = new FSlateOpenGLTexture(Width, Height);
314 Вызывает NewTexture->Init(GL_RGBA, RawData)
315 Возвращает NewTexture
```

<a id="sym-966513"></a>

## FSlateOpenGLRenderer::CreateSharedHandleTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 318 · function

```
FSlateUpdatableTexture * FSlateOpenGLRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

AST · строки 318–323

```
320 Объявляет — FSlateOpenGLTexture* NewTexture = new FSlateOpenGLTexture();
321 Вызывает NewTexture->Init(SharedHandle)
322 Возвращает NewTexture
```

<a id="sym-966514"></a>

## FSlateOpenGLRenderer::ReleaseUpdatableTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 325 · function

```
void FSlateOpenGLRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

Передаёт управление Texture->Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает Texture->Cleanup()
```

<a id="sym-966515"></a>

## FSlateOpenGLRenderer::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 330 · function

```
ISlateAtlasProvider * FSlateOpenGLRenderer::GetTextureAtlasProvider()
```

AST · строки 330–338

```
332 Если ( TextureManager.IsValid() )
334   Возвращает TextureManager->GetTextureAtlasProvider()
337 Возвращает nullptr
```

<a id="sym-966516"></a>

## FSlateOpenGLRenderer::GetResourceCriticalSection

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 340 · function

```
FCriticalSection * FSlateOpenGLRenderer::GetResourceCriticalSection()
```

Применяет унарный оператор & к ResourceCriticalSection и возвращает результат.

AST · строки 340–343

```
342 Возвращает &ResourceCriticalSection
```

<a id="sym-966517"></a>

## FSlateOpenGLRenderer::RegisterCurrentScene_Impl

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 345 · function

```
void FSlateOpenGLRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

AST · строки 345–348

```
346 Пустое тело функции.
```

<a id="sym-966518"></a>

## FSlateOpenGLRenderer::GetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 350 · function

```
int32 FSlateOpenGLRenderer::GetCurrentSceneIndex() const
```

AST · строки 350–354

```
353 Возвращает -1
```

<a id="sym-966519"></a>

## FSlateOpenGLRenderer::SetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 356 · function

```
void FSlateOpenGLRenderer::SetCurrentSceneIndex(int32 InIndex)
```

AST · строки 356–359

```
357 Пустое тело функции.
```

<a id="sym-966520"></a>

## FSlateOpenGLRenderer::ClearScenes

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.cpp, строка 361 · function

```
void FSlateOpenGLRenderer::ClearScenes()
```

AST · строки 361–364

```
362 Пустое тело функции.
```

<a id="sym-966521"></a>

## FSlateOpenGLContext::FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 69 · prototype

```
FSlateOpenGLContext::FSlateOpenGLContext()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966413) · [вариант 2](symbols-0967.md#sym-966435) · [вариант 3](symbols-0967.md#sym-966454) · [вариант 4](symbols-0968.md#sym-967056)

<a id="sym-966522"></a>

## FSlateOpenGLContext::~FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 70 · prototype

```
FSlateOpenGLContext::~FSlateOpenGLContext()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966414) · [вариант 2](symbols-0967.md#sym-966436) · [вариант 3](symbols-0967.md#sym-966455) · [вариант 4](symbols-0968.md#sym-967057)

<a id="sym-966523"></a>

## FSlateOpenGLContext::Initialize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 78 · prototype

```
void FSlateOpenGLContext::Initialize(void * InWindow,const FSlateOpenGLContext * SharedContext)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966415) · [вариант 2](symbols-0967.md#sym-966437) · [вариант 3](symbols-0967.md#sym-966456) · [вариант 4](symbols-0968.md#sym-967058)

Комментарий исходника

```
Initializes the context

@param InWindow			Window owning this context or NULL
@param SharedContext		The OpneGL context to share resources with or NULL
```

<a id="sym-966524"></a>

## FSlateOpenGLContext::Destroy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 80 · prototype

```
void FSlateOpenGLContext::Destroy()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966416) · [вариант 2](symbols-0967.md#sym-966438) · [вариант 3](symbols-0967.md#sym-966457) · [вариант 4](symbols-0968.md#sym-967059)

Комментарий исходника

```
Releases the OpenGL context
```

<a id="sym-966525"></a>

## FSlateOpenGLContext::MakeCurrent

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 82 · prototype

```
void FSlateOpenGLContext::MakeCurrent()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966417) · [вариант 2](symbols-0967.md#sym-966439) · [вариант 3](symbols-0967.md#sym-966458) · [вариант 4](symbols-0968.md#sym-967060)

Комментарий исходника

```
Sets this context as active
```

<a id="sym-966526"></a>

## FSlateOpenGLViewport::FSlateOpenGLViewport

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 96 · prototype

```
FSlateOpenGLViewport::FSlateOpenGLViewport()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966423) · [вариант 2](symbols-0967.md#sym-966440) · [вариант 3](symbols-0967.md#sym-966461) · [вариант 4](symbols-0968.md#sym-967061)

<a id="sym-966527"></a>

## FSlateOpenGLViewport::~FSlateOpenGLViewport

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 97 · function

```
FSlateOpenGLViewport::~FSlateOpenGLViewport()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает Destroy()
```

<a id="sym-966528"></a>

## FSlateOpenGLViewport::Initialize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 105 · prototype

```
void FSlateOpenGLViewport::Initialize(TSharedRef<SWindow> InWindow,const FSlateOpenGLContext & SharedContext)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966424) · [вариант 2](symbols-0967.md#sym-966441) · [вариант 3](symbols-0967.md#sym-966462) · [вариант 4](symbols-0968.md#sym-967062)

Комментарий исходника

```
Initializes the viewport

@param InWindow			Window owning this viewport
@param SharedContext		The OpneGL context to share resources with or NULL
```

<a id="sym-966529"></a>

## FSlateOpenGLViewport::Destroy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 107 · prototype

```
void FSlateOpenGLViewport::Destroy()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966425) · [вариант 2](symbols-0967.md#sym-966442) · [вариант 3](symbols-0967.md#sym-966463) · [вариант 4](symbols-0968.md#sym-967063)

Комментарий исходника

```
Releases the OpenGL context
```

<a id="sym-966530"></a>

## FSlateOpenGLViewport::MakeCurrent

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 110 · prototype

```
void FSlateOpenGLViewport::MakeCurrent()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966426) · [вариант 2](symbols-0967.md#sym-966443) · [вариант 3](symbols-0967.md#sym-966464) · [вариант 4](symbols-0968.md#sym-967064)

Комментарий исходника

```
Sets this viewport's OpenGL context as active
```

<a id="sym-966531"></a>

## FSlateOpenGLViewport::SwapBuffers

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 112 · prototype

```
void FSlateOpenGLViewport::SwapBuffers()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966427) · [вариант 2](symbols-0967.md#sym-966444) · [вариант 3](symbols-0967.md#sym-966465) · [вариант 4](symbols-0968.md#sym-967065)

Комментарий исходника

```
Brings the contents of the back buffer to screen
```

<a id="sym-966532"></a>

## FSlateOpenGLViewport::Resize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 115 · prototype

```
void FSlateOpenGLViewport::Resize(int32 Width,int32 Height,bool bInFullscreen)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0967.md#sym-966445) · [вариант 2](symbols-0967.md#sym-966466) · [вариант 3](symbols-0968.md#sym-967066)

Комментарий исходника

```
Updates the OpenGL context and projection matrix on resize
```

<a id="sym-966533"></a>

## FSlateOpenGLViewport::CreateProjectionMatrix

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 125 · function

```
FMatrix FSlateOpenGLViewport::CreateProjectionMatrix(uint32 Width,uint32 Height) const
```

AST · строки 125–140

```
128 Объявляет — const float Left = 0.0f;
129 Объявляет — const float Right = Left+Width;
130 Объявляет — const float Top = 0.0f;
131 Объявляет — const float Bottom = Top+Height;
132 Объявляет — const float ZNear = -100.0f;
133 Объявляет — const float ZFar = 100.0f;
135 Возвращает FMatrix( FPlane(2.0f/(Right-Left), 0, 0, 0 ), FPlane(0, 2.0f/(Top-Bottom), 0, 0 ), FPlane(0, 0, 1/(ZNear-ZFar), 0 ), FPlane((Left+Right)/(Left-Right), (Top+Bottom)/(Bottom-Top), ZNear/(ZNear-ZFar), 1 ) )
```

<a id="sym-966534"></a>

## FSlateOpenGLRenderer::FSlateOpenGLRenderer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 149 · prototype

```
FSlateOpenGLRenderer::FSlateOpenGLRenderer(const ISlateStyle & InStyle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966495)

<a id="sym-966535"></a>

## FSlateOpenGLRenderer::~FSlateOpenGLRenderer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 150 · prototype

```
FSlateOpenGLRenderer::~FSlateOpenGLRenderer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966496)

<a id="sym-966536"></a>

## FSlateOpenGLRenderer::AcquireDrawBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 153 · prototype

```
FSlateDrawBuffer & FSlateOpenGLRenderer::AcquireDrawBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966497)

Комментарий исходника

```
FSlateRenderer interface
```

<a id="sym-966537"></a>

## FSlateOpenGLRenderer::ReleaseDrawBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 154 · prototype

```
void FSlateOpenGLRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-0967.md#sym-966498)

<a id="sym-966538"></a>

## FSlateOpenGLRenderer::Initialize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 155 · prototype

```
bool FSlateOpenGLRenderer::Initialize()
```

[Разбор связанной реализации](symbols-0967.md#sym-966499)

<a id="sym-966539"></a>

## FSlateOpenGLRenderer::Destroy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 156 · function

```
void FSlateOpenGLRenderer::Destroy()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-966540"></a>

## FSlateOpenGLRenderer::DrawWindows

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 157 · prototype

```
void FSlateOpenGLRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-0967.md#sym-966500)

<a id="sym-966541"></a>

## FSlateOpenGLRenderer::OnWindowDestroyed

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 158 · prototype

```
void FSlateOpenGLRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0967.md#sym-966501)

<a id="sym-966542"></a>

## FSlateOpenGLRenderer::CreateViewport

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 159 · prototype

```
void FSlateOpenGLRenderer::CreateViewport(const TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-0967.md#sym-966502)

<a id="sym-966543"></a>

## FSlateOpenGLRenderer::RequestResize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 160 · prototype

```
void FSlateOpenGLRenderer::RequestResize(const TSharedPtr<SWindow> & InWindow,uint32 NewSizeX,uint32 NewSizeY)
```

[Разбор связанной реализации](symbols-0967.md#sym-966503)

<a id="sym-966544"></a>

## FSlateOpenGLRenderer::UpdateFullscreenState

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 161 · prototype

```
void FSlateOpenGLRenderer::UpdateFullscreenState(const TSharedRef<SWindow> InWindow,uint32 OverrideResX,uint32 OverrideResY)
```

[Разбор связанной реализации](symbols-0967.md#sym-966505)

<a id="sym-966545"></a>

## FSlateOpenGLRenderer::SetSystemResolution

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 162 · function

```
void FSlateOpenGLRenderer::SetSystemResolution(uint32 Width,uint32 Height)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-966546"></a>

## FSlateOpenGLRenderer::RestoreSystemResolution

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 163 · function

```
void FSlateOpenGLRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-966547"></a>

## FSlateOpenGLRenderer::ReleaseDynamicResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 164 · prototype

```
void FSlateOpenGLRenderer::ReleaseDynamicResource(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-0967.md#sym-966506)

<a id="sym-966548"></a>

## FSlateOpenGLRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 165 · prototype

```
bool FSlateOpenGLRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0967.md#sym-966507)

<a id="sym-966549"></a>

## FSlateOpenGLRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 166 · prototype

```
bool FSlateOpenGLRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966508)

<a id="sym-966550"></a>

## FSlateOpenGLRenderer::GetResourceHandle

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 167 · prototype

```
FSlateResourceHandle FSlateOpenGLRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-0967.md#sym-966509)

<a id="sym-966551"></a>

## FSlateOpenGLRenderer::RemoveDynamicBrushResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 168 · prototype

```
void FSlateOpenGLRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

[Разбор связанной реализации](symbols-0967.md#sym-966510)

<a id="sym-966552"></a>

## FSlateOpenGLRenderer::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 169 · prototype

```
void FSlateOpenGLRenderer::LoadStyleResources(const ISlateStyle & Style)
```

[Разбор связанной реализации](symbols-0967.md#sym-966511)

<a id="sym-966553"></a>

## FSlateOpenGLRenderer::CreateUpdatableTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 170 · prototype

```
FSlateUpdatableTexture * FSlateOpenGLRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-0967.md#sym-966512)

<a id="sym-966554"></a>

## FSlateOpenGLRenderer::CreateSharedHandleTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 171 · prototype

```
FSlateUpdatableTexture * FSlateOpenGLRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966513)

<a id="sym-966555"></a>

## FSlateOpenGLRenderer::ReleaseUpdatableTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 172 · prototype

```
void FSlateOpenGLRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

[Разбор связанной реализации](symbols-0967.md#sym-966514)

<a id="sym-966556"></a>

## FSlateOpenGLRenderer::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 173 · prototype

```
ISlateAtlasProvider * FSlateOpenGLRenderer::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-0967.md#sym-966515)

<a id="sym-966557"></a>

## FSlateOpenGLRenderer::GetResourceCriticalSection

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 174 · prototype

```
FCriticalSection * FSlateOpenGLRenderer::GetResourceCriticalSection()
```

[Разбор связанной реализации](symbols-0967.md#sym-966516)

<a id="sym-966558"></a>

## FSlateOpenGLRenderer::GetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 175 · prototype

```
int32 FSlateOpenGLRenderer::GetCurrentSceneIndex() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966518)

<a id="sym-966559"></a>

## FSlateOpenGLRenderer::SetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 176 · prototype

```
void FSlateOpenGLRenderer::SetCurrentSceneIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0967.md#sym-966519)

<a id="sym-966560"></a>

## FSlateOpenGLRenderer::ClearScenes

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 177 · prototype

```
void FSlateOpenGLRenderer::ClearScenes()
```

[Разбор связанной реализации](symbols-0967.md#sym-966520)

<a id="sym-966561"></a>

## FSlateOpenGLRenderer::RegisterCurrentScene_Impl

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 180 · prototype

```
void FSlateOpenGLRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0967.md#sym-966517)

<a id="sym-966562"></a>

## FSlateOpenGLRenderer::Private_ResizeViewport

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderer.h, строка 189 · prototype

```
void FSlateOpenGLRenderer::Private_ResizeViewport(FVector2f WindowSize,FSlateOpenGLViewport & InViewport,bool bFullscreen)
```

[Разбор связанной реализации](symbols-0967.md#sym-966504)

Комментарий исходника

```
Resizes an OpenGL Viewport

@param WindowSize    The Size of the window in pixels
@param InViewport    The viewport to resize
```

<a id="sym-966563"></a>

## GetOpenGLPrimitiveType

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 22 · function

```
GLenum GetOpenGLPrimitiveType(ESlateDrawPrimitive SlateType)
```

AST · строки 22–33

```
24 Выбор ветви — switch( SlateType )
26   Ветка ESlateDrawPrimitive::LineList
27     Возвращает GL_LINES
28   Ветка ESlateDrawPrimitive::TriangleList
29   Ветка default
30     Возвращает GL_TRIANGLES
```

<a id="sym-966564"></a>

## FSlateOpenGLRenderingPolicy::FSlateOpenGLRenderingPolicy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 36 · function

```
FSlateOpenGLRenderingPolicy::FSlateOpenGLRenderingPolicy(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateOpenGLTextureManager> InTextureManager)
```

AST · строки 36–43

```
37 Инициализирует — : FSlateRenderingPolicy( InSlateFontServices, PixelCenterOffsetOpenGL ) , VertexBuffer( sizeof(FSlateVertex) ) , WhiteTexture( NULL ) , TextureManager( InTextureManager ) , bIsInitialized( false )
42 Пустое тело функции.
```

<a id="sym-966565"></a>

## FSlateOpenGLRenderingPolicy::~FSlateOpenGLRenderingPolicy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 45 · function

```
FSlateOpenGLRenderingPolicy::~FSlateOpenGLRenderingPolicy()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ReleaseResources()
```

<a id="sym-966566"></a>

## FSlateOpenGLRenderingPolicy::ConditionalInitializeResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 53 · function

```
void FSlateOpenGLRenderingPolicy::ConditionalInitializeResources()
```

AST · строки 53–70

```
55 Если ( !bIsInitialized )
58   Вызывает VertexShader.Create( FString::Printf( TEXT("%sShaders/StandaloneRenderer/OpenGL/SlateVertexShader.glsl"), *FPaths::EngineDir() ) )
59   Вызывает PixelShader.Create( FString::Printf( TEXT("%sShaders/StandaloneRenderer/OpenGL/SlateElementPixelShader.glsl"), *FPaths::EngineDir() ) )
62   Вызывает ElementProgram.CreateProgram( VertexShader, PixelShader )
65   Вызывает check( WhiteTexture == NULL )
66   Записывает в WhiteTexture значение TextureManager->CreateColorTexture( TEXT("DefaultWhite"), FColor::White )->GetSlateResource()
68   Записывает в bIsInitialized значение true
```

<a id="sym-966567"></a>

## FSlateOpenGLRenderingPolicy::ReleaseResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 75 · function

```
void FSlateOpenGLRenderingPolicy::ReleaseResources()
```

AST · строки 75–79

```
77 Вызывает VertexBuffer.DestroyBuffer()
78 Вызывает IndexBuffer.DestroyBuffer()
```

<a id="sym-966568"></a>

## FSlateOpenGLRenderingPolicy::BuildRenderingBuffers

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 87 · function

```
void FSlateOpenGLRenderingPolicy::BuildRenderingBuffers(FSlateBatchData & InBatchData)
```

AST · строки 87–142

```
89 Если ( InBatchData.GetRenderBatches().Num() > 0 )
91   Объявляет — const FSlateVertexArray& FinalVertexData = InBatchData.GetFinalVertexData();
92   Объявляет — const FSlateIndexArray& FinalIndexData = InBatchData.GetFinalIndexData();
94   Если ( FinalVertexData.Num() > 0 )
96     Объявляет — const uint32 NumVertices = FinalVertexData.Num();
99     Если ( NumVertices*sizeof(FSlateVertex) > VertexBuffer.GetBufferSize() )
101       Объявляет — uint32 NumBytesNeeded = NumVertices*sizeof(FSlateVertex);
104       Вызывает VertexBuffer.ResizeBuffer( NumBytesNeeded + 200*sizeof(FSlateVertex) )
108   Если ( FinalIndexData.Num() > 0 )
110     Объявляет — const uint32 NumIndices = FinalIndexData.Num();
113     Если ( NumIndices > IndexBuffer.GetMaxNumIndices() )
117       Вызывает IndexBuffer.ResizeBuffer( NumIndices + 100 )
121   Объявляет — uint8* VerticesPtr = (uint8*)VertexBuffer.Lock(0);
122   Объявляет — uint8* IndicesPtr = (uint8*)IndexBuffer.Lock(0);
125   Если ((nullptr != VerticesPtr) && (nullptr != IndicesPtr))
127     Вызывает FMemory::Memcpy(VerticesPtr, FinalVertexData.GetData(), FinalVertexData.Num() * sizeof(FSlateVertex))
128     Вызывает FMemory::Memcpy(IndicesPtr, FinalIndexData.GetData(), FinalIndexData.Num() * sizeof(SlateIndex))
132   Если (nullptr != VerticesPtr)
134     Вызывает VertexBuffer.Unlock()
137   Если (nullptr != IndicesPtr)
139     Вызывает IndexBuffer.Unlock()
```

<a id="sym-966569"></a>

## FSlateOpenGLRenderingPolicy::DrawElements

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 144 · function

```
void FSlateOpenGLRenderingPolicy::DrawElements(const FMatrix & ViewProjectionMatrix,FVector2D ViewportSize,TArrayView<const FSlateRenderBatch> RenderBatches)
```

AST · строки 144–339

```
147 Вызывает VertexBuffer.Bind()
150 Вызывает ElementProgram.BindProgram()
153 Вызывает ElementProgram.SetViewProjectionMatrix( ViewProjectionMatrix )
156 Вызывает glDisable(GL_DEPTH_TEST)
157 Вызывает glDisable(GL_CULL_FACE)
158 Ветка препроцессора — #if !PLATFORM_USES_GLES && !PLATFORM_LINUX
159   Вызывает glEnable(GL_TEXTURE_2D)
163 Ветка препроцессора — #if !PLATFORM_USES_GLES && !PLATFORM_LINUX
164   Вызывает glEnable(GL_ALPHA_TEST)
165   Вызывает glAlphaFunc( GL_GREATER, 0.0f )
169 Вызывает glBlendFunc( GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA )
170 Вызывает glBlendEquation( GL_FUNC_ADD )
173 Вызывает glStencilMask(0xFF)
174 Вызывает glStencilFunc(GL_GREATER, 0, 0xFF)
175 Вызывает glStencilOp(GL_KEEP, GL_INCR, GL_INCR)
177 Объявляет — const FSlateClippingState* LastClippingState = nullptr;
179 Объявляет — int32 NextRenderBatchIndex = 0;
180 Цикл с условием — while (NextRenderBatchIndex != INDEX_NONE)
182   Объявляет — const FSlateRenderBatch& RenderBatch = RenderBatches[NextRenderBatchIndex];
184   Записывает в NextRenderBatchIndex значение RenderBatch.NextBatchIndex
186   Объявляет — const FSlateShaderResource* ShaderResource = RenderBatch.GetShaderResource();
188   Объявляет — const ESlateBatchDrawFlag DrawFlags = RenderBatch.GetDrawFlags();
190   Если ( EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::NoBlending) )
192     Вызывает glDisable( GL_BLEND )
194   Иначе
196     Вызывает glEnable( GL_BLEND )
199   Ветка препроцессора — #if !PLATFORM_USES_GLES
200     Если ( EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::Wireframe) )
202       Вызывает glPolygonMode( GL_FRONT_AND_BACK, GL_LINE )
203       Вызывает glDisable(GL_BLEND)
205     Иначе
207       Вызывает glPolygonMode( GL_FRONT_AND_BACK, GL_FILL )
211   Если (EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::NoGamma))
213     Вызывает ElementProgram.SetGammaValues(FVector2f(1.0f, 1.0f))
215   Иначе
217     Вызывает ElementProgram.SetGammaValues(FVector2f(1, 1 / 2.2f))
220   Вызывает ElementProgram.SetShaderType( static_cast<uint8>(RenderBatch.GetShaderType()) )
221   Вызывает ElementProgram.SetShaderParams(RenderBatch.GetShaderParams())
222   Вызывает ElementProgram.SetDrawEffects( RenderBatch.GetDrawEffects() )
225   Вызывает glDisable(GL_STENCIL_TEST)
227   Если ( RenderBatch.GetShaderType() == ESlateShader::LineSegment )
230     Вызывает glEnable(GL_STENCIL_TEST)
232   Иначе
232     Если (ShaderResource)
234       Объявляет — uint32 RepeatU = EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::TileU) ? GL_REPEAT : GL_CLAMP_TO_EDGE;
235       Объявляет — uint32 RepeatV = EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::TileV) ? GL_REPEAT : GL_CLAMP_TO_EDGE;
237       Ветка препроцессора — #if PLATFORM_USES_GLES
238         Если (!FMath::IsPowerOfTwo(Texture->GetWidth()) || !FMath::IsPowerOfTwo(Texture->GetHeight()))
240           Записывает в RepeatU значение GL_CLAMP_TO_EDGE
241           Записывает в RepeatV значение GL_CLAMP_TO_EDGE
245       Вызывает ElementProgram.SetTexture( (FSlateOpenGLTexture*)ShaderResource, RepeatU, RepeatV )
247     Иначе
249       Вызывает ElementProgram.SetTexture( (FSlateOpenGLTexture*)WhiteTexture, GL_CLAMP_TO_EDGE, GL_CLAMP_TO_EDGE )
252   Вызывает check( RenderBatch.GetNumIndices() > 0 )
254   Объявляет — const uint32 IndexCount = RenderBatch.GetNumIndices();
255   Вызывает check(IndexCount > 0)
257   Объявляет — uint32 Offset = 0;
259   Объявляет — uint32 BaseVertexIndex = RenderBatch.GetVertexOffset();
261   Объявляет — uint32 StartIndex = RenderBatch.GetIndexOffset() * sizeof(SlateIndex);
265   Объявляет — const uint32 Stride = sizeof(FSlateVertex);
268   Вызывает glEnableVertexAttribArray(0)
269   Записывает в Offset значение STRUCT_OFFSET(FSlateVertex, TexCoords)
270   Вызывает glVertexAttribPointer(0, 4, GL_FLOAT, GL_FALSE, Stride, BUFFER_OFFSET(Stride*BaseVertexIndex+Offset))
272   Вызывает glEnableVertexAttribArray(1)
273   Записывает в Offset значение STRUCT_OFFSET(FSlateVertex, Position)
274   Вызывает glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, Stride, BUFFER_OFFSET(Stride*BaseVertexIndex+Offset))
276   Вызывает glEnableVertexAttribArray(2)
277   Записывает в Offset значение STRUCT_OFFSET(FSlateVertex, Color)
278   Вызывает glVertexAttribPointer(2, 4, GL_UNSIGNED_BYTE, GL_TRUE, Stride, BUFFER_OFFSET(Stride*BaseVertexIndex+Offset))
280   Вызывает glEnableVertexAttribArray(3)
281   Записывает в Offset значение STRUCT_OFFSET(FSlateVertex, SecondaryColor)
282   Вызывает glVertexAttribPointer(3, 4, GL_UNSIGNED_BYTE, GL_TRUE, Stride, BUFFER_OFFSET(Stride*BaseVertexIndex+Offset))
285   Вызывает IndexBuffer.Bind()
288   Если (RenderBatch.GetClippingState() != LastClippingState)
290     Записывает в LastClippingState значение RenderBatch.GetClippingState()
292     Если (LastClippingState)
294       Объявляет — const FSlateClippingState& ClipState = *LastClippingState;
295       Если (ClipState.ScissorRect.IsSet())
297         Объявляет — const FSlateClippingZone& ScissorRect = ClipState.ScissorRect.GetValue();
299         Вызывает glEnable(GL_SCISSOR_TEST)
301         Объявляет — const float ScissorWidth = FVector2f::Distance(ScissorRect.TopLeft, ScissorRect.TopRight);
302         Объявляет — const float ScissorHeight = FVector2f::Distance(ScissorRect.TopLeft, ScissorRect.BottomLeft);
303         Вызывает glScissor(ScissorRect.TopLeft.X, ViewportSize.Y - ScissorRect.BottomLeft.Y, ScissorWidth, ScissorHeight)
305       Иначе
308         Вызывает glDisable(GL_SCISSOR_TEST)
311     Иначе
313       Вызывает glDisable(GL_SCISSOR_TEST)
317   Ветка препроцессора — #if SLATE_USE_32BIT_INDICES
318     Операция — #define GL_INDEX_FORMAT GL_UNSIGNED_INT
319     Ветка препроцессора — #else
320       Операция — #define GL_INDEX_FORMAT GL_UNSIGNED_SHORT
323   Ветка препроцессора — #if PLATFORM_USES_GLES
324     Вызывает glDrawElements(GetOpenGLPrimitiveType(RenderBatch.GetDrawPrimitiveType()), RenderBatch.GetNumIndices(), GL_INDEX_FORMAT, (void*)StartIndex)
325     Ветка препроцессора — #else
327       Вызывает glDrawRangeElements( GetOpenGLPrimitiveType(RenderBatch.GetDrawPrimitiveType()), 0, RenderBatch.GetNumVertices(), RenderBatch.GetNumIndices(), GL_INDEX_FORMAT, (void*)(PTRINT)StartIndex )
329   Операция — CHECK_GL_ERRORS
334 Вызывает glDisable(GL_SCISSOR_TEST)
335 Вызывает glActiveTexture( GL_TEXTURE0 )
336 Вызывает glBindTexture( GL_TEXTURE_2D, 0 )
337 Вызывает glUseProgram(0)
```

<a id="sym-966570"></a>

## FSlateOpenGLRenderingPolicy::GetResourceManager

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.cpp, строка 341 · function

```
TSharedRef<FSlateShaderResourceManager> FSlateOpenGLRenderingPolicy::GetResourceManager() const
```

Возвращает результат TextureManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает TextureManager.ToSharedRef()
```

<a id="sym-966571"></a>

## FSlateOpenGLRenderingPolicy::FSlateOpenGLRenderingPolicy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 22 · prototype

```
FSlateOpenGLRenderingPolicy::FSlateOpenGLRenderingPolicy(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateOpenGLTextureManager> InTextureManager)
```

[Разбор связанной реализации](symbols-0967.md#sym-966564)

<a id="sym-966572"></a>

## FSlateOpenGLRenderingPolicy::~FSlateOpenGLRenderingPolicy

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 23 · prototype

```
FSlateOpenGLRenderingPolicy::~FSlateOpenGLRenderingPolicy()
```

[Разбор связанной реализации](symbols-0967.md#sym-966565)

<a id="sym-966573"></a>

## FSlateOpenGLRenderingPolicy::BuildRenderingBuffers

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 30 · prototype

```
void FSlateOpenGLRenderingPolicy::BuildRenderingBuffers(FSlateBatchData & BatchData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966568)

Комментарий исходника

```
Updates vertex and index buffers used in drawing

@param BatchData	The batch data that contains rendering data we need to upload to the buffers
```

<a id="sym-966574"></a>

## FSlateOpenGLRenderingPolicy::DrawElements

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 38 · prototype

```
void FSlateOpenGLRenderingPolicy::DrawElements(const FMatrix & ViewProjectionMatrix,FVector2D ViewportSize,TArrayView<const FSlateRenderBatch> RenderBatches)
```

[Разбор связанной реализации](symbols-0967.md#sym-966569)

Комментарий исходника

```
Draws Slate elements

@param ViewProjectionMatrix	The view projection matrix to pass to the vertex shader
@param RenderBatches			A list of batches that should be rendered.
```

<a id="sym-966575"></a>

## FSlateOpenGLRenderingPolicy::GetResourceManager

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 40 · prototype

```
TSharedRef<FSlateShaderResourceManager> FSlateOpenGLRenderingPolicy::GetResourceManager() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966570)

<a id="sym-966576"></a>

## FSlateOpenGLRenderingPolicy::IsVertexColorInLinearSpace

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 42 · function

```
bool FSlateOpenGLRenderingPolicy::IsVertexColorInLinearSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-966577"></a>

## FSlateOpenGLRenderingPolicy::ConditionalInitializeResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 47 · prototype

```
void FSlateOpenGLRenderingPolicy::ConditionalInitializeResources()
```

[Разбор связанной реализации](symbols-0967.md#sym-966566)

Комментарий исходника

```
Initializes resources if needed
```

<a id="sym-966578"></a>

## FSlateOpenGLRenderingPolicy::ReleaseResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLRenderingPolicy.h, строка 52 · prototype

```
void FSlateOpenGLRenderingPolicy::ReleaseResources()
```

[Разбор связанной реализации](symbols-0967.md#sym-966567)

Комментарий исходника

```
Releases rendering resources
```

<a id="sym-966579"></a>

## GetGLSLProgramLog

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 14 · function

```
FString GetGLSLProgramLog(GLuint Program)
```

AST · строки 14–33

```
16 Объявляет — GLint Len;
17 Объявляет — FString ProgramLog;
18 Вызывает glGetProgramiv( Program, GL_INFO_LOG_LENGTH, &Len )
20 Если ( Len > 0 )
22   Объявляет — GLchar* Log = new GLchar[Len];
24   Объявляет — GLsizei ActualLen;
25   Вызывает glGetProgramInfoLog( Program, Len, &ActualLen, Log )
27   Записывает в ProgramLog значение ANSI_TO_TCHAR( Log )
29   Операция — delete[] Log
32 Возвращает ProgramLog
```

<a id="sym-966580"></a>

## GetGLSLShaderLog

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 38 · function

```
FString GetGLSLShaderLog(GLuint Shader)
```

AST · строки 38–58

```
40 Объявляет — GLint Len;
41 Объявляет — FString ShaderLog;
43 Вызывает glGetShaderiv(Shader, GL_INFO_LOG_LENGTH, &Len)
45 Если (Len > 0)
47   Объявляет — GLsizei ActualLen;
48   Объявляет — GLchar *Log = new GLchar[Len];
50   Вызывает glGetShaderInfoLog(Shader, Len, &ActualLen, Log)
52   Записывает в ShaderLog значение ANSI_TO_TCHAR( Log )
54   Операция — delete[] Log
57 Возвращает ShaderLog
```

<a id="sym-966581"></a>

## FSlateOpenGLShader::FSlateOpenGLShader

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 60 · function

```
FSlateOpenGLShader::FSlateOpenGLShader()
```

AST · строки 60–64

```
61 Инициализирует — : ShaderID(0)
62 Пустое тело функции.
```

<a id="sym-966582"></a>

## FSlateOpenGLShader::~FSlateOpenGLShader

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 66 · function

```
FSlateOpenGLShader::~FSlateOpenGLShader()
```

AST · строки 66–72

```
68 Если ( ShaderID > 0 )
70   Вызывает glDeleteShader( ShaderID )
```

<a id="sym-966583"></a>

## FSlateOpenGLShader::CompileShader

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 81 · function

```
void FSlateOpenGLShader::CompileShader(const FString & Filename,GLenum ShaderType)
```

AST · строки 81–156

```
84 Записывает в ShaderID значение glCreateShader( ShaderType )
85 Объявляет — GLint CompileStatus = GL_FALSE;
87 Вызывает check( ShaderID )
90 Объявляет — FString Source;
91 Объявляет — bool bFileFound = FFileHelper::LoadFileToString( Source, *Filename );
92 Вызывает check(bFileFound)
94 Объявляет — FString Header;
97 Ветка препроцессора — #if PLATFORM_USES_GLES
98   Вызывает Header.Append("#define PLATFORM_USES_GLES 1\n")
99   Ветка препроцессора — #elif PLATFORM_LINUX
100     Ветка препроцессора — #if LINUX_USE_OPENGL_3_2
101       Вызывает Header.Append("#version 150\n#define PLATFORM_USES_GLES 0\n")
102       Ветка препроцессора — #else
103         Вызывает Header.Append("#version 120\n#define PLATFORM_USES_GLES 0\n")
105     Ветка препроцессора — #else
106       Вызывает Header.Append("#version 120\n#define PLATFORM_USES_GLES 0\n")
109 Ветка препроцессора — #if PLATFORM_LINUX
110   Вызывает Header.Append("#define PLATFORM_LINUX 1\n")
111   Ветка препроцессора — #else
112     Вызывает Header.Append("#define PLATFORM_LINUX 0\n")
115 Ветка препроцессора — #if PLATFORM_MAC
116   Вызывает Header.Append("#define PLATFORM_MAC 1\n")
117   Ветка препроцессора — #else
118     Вызывает Header.Append("#define PLATFORM_MAC 0\n")
121 Ветка препроцессора — #if USE_709
122   Вызывает Header.Append("#define USE_709 1\n")
123   Ветка препроцессора — #else
124     Вызывает Header.Append("#define USE_709 0\n")
128 Объявляет — ANSICHAR* Chars[2] = {0};
130 Записывает в Chars[0] значение new ANSICHAR[Header.Len()+1]
131 Вызывает FCStringAnsi::Strncpy(Chars[0], TCHAR_TO_ANSI(*Header), Header.Len() + 1)
133 Записывает в Chars[1] значение new ANSICHAR[Source.Len()+1]
134 Вызывает FCStringAnsi::Strncpy(Chars[1], TCHAR_TO_ANSI(*Source), Source.Len() + 1)
137 Вызывает glShaderSource( ShaderID, 2, (const ANSICHAR**)Chars, NULL )
138 Операция — delete[] Chars[0]
139 Операция — delete[] Chars[1]
142 Вызывает glCompileShader( ShaderID )
144 Вызывает glGetShaderiv( ShaderID, GL_COMPILE_STATUS, &CompileStatus )
145 Если ( CompileStatus == GL_FALSE )
148   Объявляет — FString Log = GetGLSLShaderLog( ShaderID );
150   Вызывает checkf(false, TEXT("Failed to compile shader: %s\n%s"), *Filename, *Log )
153   Вызывает glDeleteShader( ShaderID )
154   Записывает в ShaderID значение 0
```

<a id="sym-966584"></a>

## FSlateOpenGLVS::FSlateOpenGLVS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 158 · function

```
FSlateOpenGLVS::FSlateOpenGLVS()
```

AST · строки 158–161

```
159 Пустое тело функции.
```

<a id="sym-966585"></a>

## FSlateOpenGLVS::~FSlateOpenGLVS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 163 · function

```
FSlateOpenGLVS::~FSlateOpenGLVS()
```

AST · строки 163–169

```
165 Если ( ShaderID > 0 )
167   Вызывает glDeleteShader( ShaderID )
```

<a id="sym-966586"></a>

## FSlateOpenGLVS::Create

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 172 · function

```
void FSlateOpenGLVS::Create(const FString & Filename)
```

AST · строки 172–177

```
174 Вызывает check( ShaderID==0 )
176 Вызывает CompileShader( Filename, GL_VERTEX_SHADER )
```

<a id="sym-966587"></a>

## FSlateOpenGLPS::FSlateOpenGLPS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 179 · function

```
FSlateOpenGLPS::FSlateOpenGLPS()
```

AST · строки 179–182

```
180 Пустое тело функции.
```

<a id="sym-966588"></a>

## FSlateOpenGLPS::~FSlateOpenGLPS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 184 · function

```
FSlateOpenGLPS::~FSlateOpenGLPS()
```

AST · строки 184–190

```
186 Если ( ShaderID > 0 )
188   Вызывает glDeleteShader( ShaderID )
```

<a id="sym-966589"></a>

## FSlateOpenGLPS::Create

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 192 · function

```
void FSlateOpenGLPS::Create(const FString & Filename)
```

AST · строки 192–197

```
194 Вызывает check( ShaderID==0 )
196 Вызывает CompileShader( Filename, GL_FRAGMENT_SHADER )
```

<a id="sym-966590"></a>

## FSlateOpenGLShaderProgram::FSlateOpenGLShaderProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 199 · function

```
FSlateOpenGLShaderProgram::FSlateOpenGLShaderProgram()
```

AST · строки 199–203

```
200 Инициализирует — : ProgramID(0)
201 Пустое тело функции.
```

<a id="sym-966591"></a>

## FSlateOpenGLShaderProgram::~FSlateOpenGLShaderProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 205 · function

```
FSlateOpenGLShaderProgram::~FSlateOpenGLShaderProgram()
```

AST · строки 205–212

```
207 Если ( ProgramID > 0 )
209   Вызывает glDeleteProgram(ProgramID)
210   Записывает в ProgramID значение 0
```

<a id="sym-966592"></a>

## FSlateOpenGLShaderProgram::BindProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 214 · function

```
void FSlateOpenGLShaderProgram::BindProgram()
```

AST · строки 214–218

```
216 Вызывает glUseProgram( ProgramID )
217 Операция — CHECK_GL_ERRORS
```

<a id="sym-966593"></a>

## FSlateOpenGLShaderProgram::LinkShaders

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 226 · function

```
void FSlateOpenGLShaderProgram::LinkShaders(const FSlateOpenGLVS & VertexShader,const FSlateOpenGLPS & PixelShader)
```

AST · строки 226–265

```
229 Вызывает check( ProgramID == 0 )
231 Объявляет — GLuint VertexShaderID = VertexShader.GetShaderID();
232 Объявляет — GLuint PixelShaderID = PixelShader.GetShaderID();
235 Вызывает check( VertexShaderID && PixelShaderID )
238 Записывает в ProgramID значение glCreateProgram()
239 Вызывает glAttachShader( ProgramID, VertexShaderID )
240 Вызывает glAttachShader( ProgramID, PixelShaderID )
241 Операция — CHECK_GL_ERRORS
244 Вызывает glBindAttribLocation(ProgramID, 0, "InTexCoords")
245 Вызывает glBindAttribLocation(ProgramID, 1, "InPosition")
246 Вызывает glBindAttribLocation(ProgramID, 2, "InColor")
247 Вызывает glBindAttribLocation(ProgramID, 3, "InSecondaryColor")
250 Вызывает glLinkProgram( ProgramID )
251 Операция — CHECK_GL_ERRORS
254 Объявляет — GLint LinkStatus;
255 Вызывает glGetProgramiv( ProgramID, GL_LINK_STATUS, &LinkStatus )
256 Если ( LinkStatus == GL_FALSE )
259   Объявляет — FString Log = GetGLSLProgramLog( ProgramID );
261   Вызывает checkf(false, TEXT("Failed to link GLSL program: %s"), *Log )
264 Операция — CHECK_GL_ERRORS
```

<a id="sym-966594"></a>

## FSlateOpenGLElementProgram::CreateProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 267 · function

```
void FSlateOpenGLElementProgram::CreateProgram(const FSlateOpenGLVS & VertexShader,const FSlateOpenGLPS & PixelShader)
```

AST · строки 267–289

```
270 Вызывает LinkShaders( VertexShader, PixelShader )
273 Записывает в ViewProjectionMatrixParam значение glGetUniformLocation( ProgramID, "ViewProjectionMatrix" )
274 Записывает в VertexShaderParam значение glGetUniformLocation( ProgramID, "VertexShaderParams" )
275 Записывает в TextureParam значение glGetUniformLocation( ProgramID, "ElementTexture" )
276 Записывает в EffectsDisabledParam значение glGetUniformLocation( ProgramID, "EffectsDisabled" )
277 Записывает в IgnoreTextureAlphaParam значение glGetUniformLocation( ProgramID, "IgnoreTextureAlpha" )
278 Ветка препроцессора — #if PLATFORM_MAC
279   Записывает в TextureRectParam значение glGetUniformLocation( ProgramID, "ElementRectTexture" )
280   Записывает в UseTextureRectangle значение glGetUniformLocation( ProgramID, "UseTextureRectangle" )
281   Записывает в SizeParam значение glGetUniformLocation( ProgramID, "Size" )
283 Записывает в ShaderTypeParam значение glGetUniformLocation( ProgramID, "ShaderType" )
284 Записывает в ShaderParamsParam значение glGetUniformLocation( ProgramID, "ShaderParams" )
285 Записывает в ShaderParams2Param значение glGetUniformLocation(ProgramID, "ShaderParams2")
286 Записывает в GammaValuesParam значение glGetUniformLocation(ProgramID, "GammaValues")
288 Операция — CHECK_GL_ERRORS
```

<a id="sym-966595"></a>

## FSlateOpenGLElementProgram::SetTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 292 · function

```
void FSlateOpenGLElementProgram::SetTexture(FSlateOpenGLTexture * Texture,uint32 AddressU,uint32 AddressV)
```

AST · строки 292–327

```
294 Объявляет — GLint TargetTextureType = Texture->GetTextureTargetType();
295 Ветка препроцессора — #if PLATFORM_MAC
297   Если (TargetTextureType == GL_TEXTURE_RECTANGLE_ARB)
299     Вызывает glUniform1i( UseTextureRectangle, 1 )
300     Вызывает glUniform2f( SizeParam, (GLfloat)Texture->GetWidth(), (GLfloat)Texture->GetHeight() )
302     Вызывает glActiveTexture( GL_TEXTURE1 )
304   Иначе
306     Вызывает glUniform1i( UseTextureRectangle, 0 )
308     Вызывает glActiveTexture( GL_TEXTURE0 )
311   Вызывает glUniform1i(TextureRectParam, 1)
312   Ветка препроцессора — #else
314     Вызывает glActiveTexture(GL_TEXTURE0)
316 Вызывает glUniform1i( TextureParam, 0 )
317 Операция — CHECK_GL_ERRORS
319 Вызывает glEnable(TargetTextureType)
321 Вызывает glBindTexture(TargetTextureType, Texture->GetTypedResource() )
323 Вызывает glTexParameteri(TargetTextureType, GL_TEXTURE_WRAP_S, AddressU)
324 Вызывает glTexParameteri(TargetTextureType, GL_TEXTURE_WRAP_T, AddressV)
326 Операция — CHECK_GL_ERRORS
```

<a id="sym-966596"></a>

## FSlateOpenGLElementProgram::SetViewProjectionMatrix

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 329 · function

```
void FSlateOpenGLElementProgram::SetViewProjectionMatrix(const FMatrix & InVP)
```

AST · строки 329–335

```
331 Объявляет — FMatrix44f InVPFlt(InVP);
332 Объявляет — const GLfloat* Param = &InVPFlt.M[0][0];
333 Вызывает glUniformMatrix4fv( ViewProjectionMatrixParam, 1, GL_FALSE, Param )
334 Операция — CHECK_GL_ERRORS
```

<a id="sym-966597"></a>

## FSlateOpenGLElementProgram::SetVertexShaderParams

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 337 · function

```
void FSlateOpenGLElementProgram::SetVertexShaderParams(const FVector4f & ShaderParams)
```

AST · строки 337–341

```
339 Вызывает glUniform4f( VertexShaderParam, ShaderParams.X, ShaderParams.Y, ShaderParams.Z, ShaderParams.W )
340 Операция — CHECK_GL_ERRORS
```

<a id="sym-966598"></a>

## FSlateOpenGLElementProgram::SetDrawEffects

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 343 · function

```
void FSlateOpenGLElementProgram::SetDrawEffects(ESlateDrawEffect InDrawEffects)
```

AST · строки 343–348

```
345 Вызывает glUniform1i( EffectsDisabledParam, EnumHasAllFlags(InDrawEffects, ESlateDrawEffect::DisabledEffect) ? 1 : 0 )
346 Вызывает glUniform1i( IgnoreTextureAlphaParam, EnumHasAllFlags(InDrawEffects, ESlateDrawEffect::IgnoreTextureAlpha) ? 1 : 0 )
347 Операция — CHECK_GL_ERRORS
```

<a id="sym-966599"></a>

## FSlateOpenGLElementProgram::SetShaderType

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 351 · function

```
void FSlateOpenGLElementProgram::SetShaderType(uint32 InShaderType)
```

AST · строки 351–355

```
353 Вызывает glUniform1i( ShaderTypeParam, InShaderType )
354 Операция — CHECK_GL_ERRORS
```

<a id="sym-966600"></a>

## FSlateOpenGLElementProgram::SetShaderParams

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 357 · function

```
void FSlateOpenGLElementProgram::SetShaderParams(const FShaderParams & InShaderParams)
```

AST · строки 357–366

```
359 Объявляет — const GLfloat* Params = (GLfloat*)&InShaderParams.PixelParams;
360 Вызывает glUniform4fv(ShaderParamsParam, 1, Params)
362 Объявляет — const GLfloat* Params2 = (GLfloat*)&InShaderParams.PixelParams2;
363 Вызывает glUniform4fv(ShaderParams2Param, 1, Params2)
365 Операция — CHECK_GL_ERRORS
```

<a id="sym-966601"></a>

## FSlateOpenGLElementProgram::SetGammaValues

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.cpp, строка 368 · function

```
void FSlateOpenGLElementProgram::SetGammaValues(const FVector2f & InGammaValues)
```

AST · строки 368–372

```
370 Вызывает glUniform2f(GammaValuesParam, InGammaValues.X, InGammaValues.Y)
371 Операция — CHECK_GL_ERRORS
```

<a id="sym-966602"></a>

## FSlateOpenGLShader::FSlateOpenGLShader

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 19 · prototype

```
FSlateOpenGLShader::FSlateOpenGLShader()
```

[Разбор связанной реализации](symbols-0967.md#sym-966581)

<a id="sym-966603"></a>

## FSlateOpenGLShader::~FSlateOpenGLShader

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 20 · prototype

```
FSlateOpenGLShader::~FSlateOpenGLShader()
```

[Разбор связанной реализации](symbols-0967.md#sym-966582)

<a id="sym-966604"></a>

## FSlateOpenGLShader::Create

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 21 · prototype

```
void FSlateOpenGLShader::Create(const FString & Filename)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-966605"></a>

## FSlateOpenGLShader::GetShaderID

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 22 · function

```
GLuint FSlateOpenGLShader::GetShaderID() const
```

AST · строки 22–22

```
22 Возвращает ShaderID
```

<a id="sym-966606"></a>

## FSlateOpenGLShader::CompileShader

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 24 · prototype

```
void FSlateOpenGLShader::CompileShader(const FString & Filename,GLenum ShaderType)
```

[Разбор связанной реализации](symbols-0967.md#sym-966583)

<a id="sym-966607"></a>

## FSlateOpenGLVS::FSlateOpenGLVS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 34 · prototype

```
FSlateOpenGLVS::FSlateOpenGLVS()
```

[Разбор связанной реализации](symbols-0967.md#sym-966584)

<a id="sym-966608"></a>

## FSlateOpenGLVS::~FSlateOpenGLVS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 35 · prototype

```
FSlateOpenGLVS::~FSlateOpenGLVS()
```

[Разбор связанной реализации](symbols-0967.md#sym-966585)

<a id="sym-966609"></a>

## FSlateOpenGLVS::Create

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 36 · prototype

```
void FSlateOpenGLVS::Create(const FString & Filename)
```

[Разбор связанной реализации](symbols-0967.md#sym-966586)

<a id="sym-966610"></a>

## FSlateOpenGLPS::FSlateOpenGLPS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 45 · prototype

```
FSlateOpenGLPS::FSlateOpenGLPS()
```

[Разбор связанной реализации](symbols-0967.md#sym-966587)

<a id="sym-966611"></a>

## FSlateOpenGLPS::~FSlateOpenGLPS

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 46 · prototype

```
FSlateOpenGLPS::~FSlateOpenGLPS()
```

[Разбор связанной реализации](symbols-0967.md#sym-966588)

<a id="sym-966612"></a>

## FSlateOpenGLPS::Create

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 47 · prototype

```
void FSlateOpenGLPS::Create(const FString & Filename)
```

[Разбор связанной реализации](symbols-0967.md#sym-966589)

<a id="sym-966613"></a>

## FSlateOpenGLShaderProgram::FSlateOpenGLShaderProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 54 · prototype

```
FSlateOpenGLShaderProgram::FSlateOpenGLShaderProgram()
```

[Разбор связанной реализации](symbols-0967.md#sym-966590)

<a id="sym-966614"></a>

## FSlateOpenGLShaderProgram::~FSlateOpenGLShaderProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 55 · prototype

```
FSlateOpenGLShaderProgram::~FSlateOpenGLShaderProgram()
```

[Разбор связанной реализации](symbols-0967.md#sym-966591)

<a id="sym-966615"></a>

## FSlateOpenGLShaderProgram::CreateProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 56 · prototype

```
void FSlateOpenGLShaderProgram::CreateProgram(const FSlateOpenGLVS & VertexShader,const FSlateOpenGLPS & PixelShader)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-966616"></a>

## FSlateOpenGLShaderProgram::BindProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 57 · prototype

```
void FSlateOpenGLShaderProgram::BindProgram()
```

[Разбор связанной реализации](symbols-0967.md#sym-966592)

<a id="sym-966617"></a>

## FSlateOpenGLShaderProgram::LinkShaders

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 59 · prototype

```
void FSlateOpenGLShaderProgram::LinkShaders(const FSlateOpenGLVS & VertexShader,const FSlateOpenGLPS & PixelShader)
```

[Разбор связанной реализации](symbols-0967.md#sym-966593)

<a id="sym-966618"></a>

## FSlateOpenGLElementProgram::CreateProgram

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 67 · prototype

```
void FSlateOpenGLElementProgram::CreateProgram(const FSlateOpenGLVS & VertexShader,const FSlateOpenGLPS & PixelShader)
```

[Разбор связанной реализации](symbols-0967.md#sym-966594)

<a id="sym-966619"></a>

## FSlateOpenGLElementProgram::SetViewProjectionMatrix

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 68 · prototype

```
void FSlateOpenGLElementProgram::SetViewProjectionMatrix(const FMatrix & InVP)
```

[Разбор связанной реализации](symbols-0967.md#sym-966596)

<a id="sym-966620"></a>

## FSlateOpenGLElementProgram::SetVertexShaderParams

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 69 · prototype

```
void FSlateOpenGLElementProgram::SetVertexShaderParams(const FVector4f & ShaderParams)
```

[Разбор связанной реализации](symbols-0967.md#sym-966597)

<a id="sym-966621"></a>

## FSlateOpenGLElementProgram::SetTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 70 · prototype

```
void FSlateOpenGLElementProgram::SetTexture(FSlateOpenGLTexture * Texture,uint32 AddressU,uint32 AddressV)
```

[Разбор связанной реализации](symbols-0967.md#sym-966595)

<a id="sym-966622"></a>

## FSlateOpenGLElementProgram::SetDrawEffects

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 71 · prototype

```
void FSlateOpenGLElementProgram::SetDrawEffects(ESlateDrawEffect InDrawEffects)
```

[Разбор связанной реализации](symbols-0967.md#sym-966598)

<a id="sym-966623"></a>

## FSlateOpenGLElementProgram::SetShaderType

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 72 · prototype

```
void FSlateOpenGLElementProgram::SetShaderType(uint32 InShaderType)
```

[Разбор связанной реализации](symbols-0967.md#sym-966599)

<a id="sym-966624"></a>

## FSlateOpenGLElementProgram::SetShaderParams

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 73 · prototype

```
void FSlateOpenGLElementProgram::SetShaderParams(const FShaderParams & InShaderParams)
```

[Разбор связанной реализации](symbols-0967.md#sym-966600)

<a id="sym-966625"></a>

## FSlateOpenGLElementProgram::SetGammaValues

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLShaders.h, строка 74 · prototype

```
void FSlateOpenGLElementProgram::SetGammaValues(const FVector2f & InGammaValues)
```

[Разбор связанной реализации](symbols-0967.md#sym-966601)

<a id="sym-966626"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSlateOpenGL,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-966627"></a>

## FSlateOpenGLTextureAtlasFactory::CreateTextureAtlas

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 20 · function

```
TUniquePtr<FSlateTextureAtlas> FSlateOpenGLTextureAtlasFactory::CreateTextureAtlas(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization) const
```

Возвращает результат CreateTextureAtlasInternal с аргументами AtlasSize, AtlasStride, PaddingStyle, bUpdatesAfterInitialization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает CreateTextureAtlasInternal(AtlasSize, AtlasStride, PaddingStyle, bUpdatesAfterInitialization)
```

<a id="sym-966628"></a>

## FSlateOpenGLTextureAtlasFactory::CreateNonAtlasedTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 25 · function

```
TUniquePtr<FSlateShaderResource> FSlateOpenGLTextureAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,const TArray<uint8> & InRawData) const
```

AST · строки 25–36

```
28 Объявляет — TUniquePtr<FSlateOpenGLTexture> NewTexture = MakeUnique<FSlateOpenGLTexture>(InWidth, InHeight);
29 Ветка препроцессора — #if !PLATFORM_USES_GLES
30   Вызывает NewTexture->Init(GL_SRGB8_ALPHA8, InRawData)
31   Ветка препроцессора — #else
32     Вызывает NewTexture->Init(GL_SRGB8_ALPHA8_EXT, InRawData)
35 Возвращает NewTexture
```

<a id="sym-966629"></a>

## FSlateOpenGLTextureAtlasFactory::ReleaseTextureAtlases

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 38 · function

```
void FSlateOpenGLTextureAtlasFactory::ReleaseTextureAtlases(const TArray<TUniquePtr<FSlateTextureAtlas>> & InTextureAtlases,const TArray<TUniquePtr<FSlateShaderResource>> & InNonAtlasedTextures,const bool bWaitForRelease) const
```

AST · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-966630"></a>

## FSlateOpenGLTextureAtlasFactory::CreateTextureAtlasInternal

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 43 · function

```
TUniquePtr<FSlateTextureAtlasOpenGL> FSlateOpenGLTextureAtlasFactory::CreateTextureAtlasInternal(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization)
```

AST · строки 43–46

```
45 Возвращает MakeUnique<FSlateTextureAtlasOpenGL>(AtlasSize, AtlasSize, AtlasStride, PaddingStyle)
```

<a id="sym-966631"></a>

## FSlateOpenGLTextureManager::FDynamicTextureResource::FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 50 · function

```
FSlateOpenGLTextureManager::FDynamicTextureResource::FDynamicTextureResource(FSlateOpenGLTexture * InOpenGLTexture)
```

Границы Ctags · строки 50–54

```
53 Пустое тело функции.
```

<a id="sym-966632"></a>

## FSlateOpenGLTextureManager::FDynamicTextureResource::~FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 56 · function

```
FSlateOpenGLTextureManager::FDynamicTextureResource::~FDynamicTextureResource()
```

Границы Ctags · строки 56–67

```
58 Если (Proxy)
60   Операция — delete Proxy
63 Если (OpenGLTexture)
65   Операция — delete OpenGLTexture
```

<a id="sym-966633"></a>

## FSlateOpenGLTextureManager::FSlateOpenGLTextureManager

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 70 · function

```
FSlateOpenGLTextureManager::FSlateOpenGLTextureManager()
```

AST · строки 70–73

```
72 Записывает в VectorGraphicsCache значение MakeUnique<FSlateVectorGraphicsCache>(MakeShared<FSlateOpenGLTextureAtlasFactory>())
```

<a id="sym-966634"></a>

## FSlateOpenGLTextureManager::~FSlateOpenGLTextureManager

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 75 · function

```
FSlateOpenGLTextureManager::~FSlateOpenGLTextureManager()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-966635"></a>

## FSlateOpenGLTextureManager::LoadUsedTextures

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 79 · function

```
void FSlateOpenGLTextureManager::LoadUsedTextures()
```

AST · строки 79–85

```
81 Объявляет — TArray< const FSlateBrush* > Resources;
82 Вызывает FSlateStyleRegistry::GetAllResources(Resources)
84 Вызывает CreateTextures(Resources)
```

<a id="sym-966636"></a>

## FSlateOpenGLTextureManager::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 87 · function

```
void FSlateOpenGLTextureManager::LoadStyleResources(const ISlateStyle & Style)
```

AST · строки 87–93

```
89 Объявляет — TArray< const FSlateBrush* > Resources;
90 Вызывает Style.GetResources(Resources)
92 Вызывает CreateTextures(Resources)
```

<a id="sym-966637"></a>

## FSlateOpenGLTextureManager::CreateTextures

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 95 · function

```
void FSlateOpenGLTextureManager::CreateTextures(const TArray<const FSlateBrush * > & Resources)
```

AST · строки 95–149

```
97 Объявляет — TMap<FName, FNewTextureInfo> TextureInfoMap;
99 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex)
101   Объявляет — const FSlateBrush& Brush = *Resources[ResourceIndex];
103   Объявляет — const FName TextureName = Brush.GetResourceName();
105   Если (Brush.GetImageType() != ESlateBrushImageType::Vector && TextureName != NAME_None && !ResourceMap.Contains(TextureName))
108     Объявляет — FNewTextureInfo& Info = TextureInfoMap.FindOrAdd(TextureName);
109     Записывает в Info.bSrgb значение (Brush.ImageType != ESlateBrushImageType::Linear)
112     Обновляет Info.bShouldAtlas операцией &= с (Brush.Tiling == ESlateBrushTileType::NoTile && Info.bSrgb)
114     Если (!Info.TextureData.IsValid())
116       Объявляет — uint32 Width = 0;
117       Объявляет — uint32 Height = 0;
118       Объявляет — TArray<uint8> RawData;
119       Объявляет — bool bSucceeded = LoadTexture(Brush, Width, Height, RawData);
120       Объявляет — const uint32 Stride = 4;
121       Записывает в Info.TextureData значение MakeShareable(new FSlateTextureData(Width, Height, Stride, RawData))
123       Объявляет — const bool bTooLargeForAtlas = (Width >= 256 || Height >= 256);
125       Обновляет Info.bShouldAtlas операцией &= с !bTooLargeForAtlas
127       Если (!bSucceeded)
129         Вызывает TextureInfoMap.Remove(TextureName)
136 Вызывает TextureInfoMap.ValueSort(FCompareFNewTextureInfoByTextureSize())
138 Цикл — for (TMap<FName, FNewTextureInfo>::TConstIterator It(TextureInfoMap); It; ++It)
140   Объявляет — const FNewTextureInfo& Info = It.Value();
141   Объявляет — FName TextureName = It.Key();
142   Объявляет — FString NameStr = TextureName.ToString();
144   Объявляет — FSlateShaderResourceProxy* NewTexture = GenerateTextureResource(Info, TextureName);
146   Вызывает ResourceMap.Add(TextureName, NewTexture)
```

<a id="sym-966638"></a>

## FSlateOpenGLTextureManager::LoadTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 156 · function

```
bool FSlateOpenGLTextureManager::LoadTexture(const FSlateBrush & InBrush,uint32 & OutWidth,uint32 & OutHeight,TArray<uint8> & OutDecodedImage)
```

AST · строки 156–209

```
158 Объявляет — FName TextureName = InBrush.GetResourceName();
160 Объявляет — bool bSucceeded = false;
163 Объявляет — FString ResourcePath = GetResourcePath(InBrush);
166 Объявляет — TArray<uint8> Buffer;
167 Если (FFileHelper::LoadFileToArray(Buffer, *ResourcePath, FILEREAD_Silent))
169   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
172   Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(Buffer.GetData(), Buffer.Num());
173   Если (ImageFormat == EImageFormat::Invalid)
175     Записывает в ImageFormat значение EImageFormat::PNG
177   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
179   Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(Buffer.GetData(), Buffer.Num()))
182     Объявляет — const uint8 BlockSize = 4;
184     Записывает в OutWidth значение ImageWrapper->GetWidth()
185     Записывает в OutHeight значение ImageWrapper->GetHeight()
188     Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, OutDecodedImage))
190       Записывает в bSucceeded значение true
192     Иначе
194       Вызывает UE_LOGF(LogSlateOpenGL, Log, "Couldn't convert to raw data. [%ls] '%ls'", *InBrush.GetResourceName().ToString(), *ResourcePath)
197   Иначе
199     Вызывает UE_LOGF(LogSlateOpenGL, Log, "Only pngs are supported in Slate. [%ls] '%ls'", *InBrush.GetResourceName().ToString(), *ResourcePath)
202 Иначе
204   Вызывает UE_CLOGF(!IsRunningCommandlet(), LogSlateOpenGL, Log, "Could not load file for Slate resource: [%ls] '%ls'", *InBrush.GetResourceName().ToString(), *ResourcePath)
208 Возвращает bSucceeded
```

<a id="sym-966639"></a>

## FSlateOpenGLTextureManager::CreateColorTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 211 · function

```
FSlateOpenGLTexture * FSlateOpenGLTextureManager::CreateColorTexture(const FName TextureName,FColor InColor)
```

AST · строки 211–234

```
213 Объявляет — FNewTextureInfo Info;
215 Объявляет — TArray<uint8> RawData;
216 Вызывает RawData.AddUninitialized(4)
217 Записывает в RawData[0] значение InColor.R
218 Записывает в RawData[1] значение InColor.G
219 Записывает в RawData[2] значение InColor.B
220 Записывает в RawData[3] значение InColor.A
221 Записывает в Info.bShouldAtlas значение false
223 Объявляет — uint32 Width = 1;
224 Объявляет — uint32 Height = 1;
225 Объявляет — uint32 Stride = 4;
226 Записывает в Info.TextureData значение MakeShareable(new FSlateTextureData(Width, Height, Stride, RawData))
228 Объявляет — FSlateShaderResourceProxy* TextureProxy = GenerateTextureResource(Info, TextureName);
231 Вызывает ResourceMap.Add(TextureName, TextureProxy)
233 Возвращает (FSlateOpenGLTexture*)TextureProxy->Resource
```

<a id="sym-966640"></a>

## FSlateOpenGLTextureManager::GenerateTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 236 · function

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GenerateTextureResource(const FNewTextureInfo & Info,FName TextureName)
```

AST · строки 236–310

```
238 Объявляет — FSlateShaderResourceProxy* NewProxy = NULL;
240 Объявляет — const uint32 Width = Info.TextureData->GetWidth();
241 Объявляет — const uint32 Height = Info.TextureData->GetHeight();
243 Если (Info.bShouldAtlas)
245   Объявляет — const uint32 AtlasSize = 1024;
247   Объявляет — const uint32 AtlasStride = 4;
249   Объявляет — const uint8 Padding = 1;
250   Объявляет — const FAtlasedTextureSlot* NewSlot = nullptr;
252   Объявляет — FSlateTextureAtlasOpenGL* Atlas = nullptr;
254   Цикл — for (int32 AtlasIndex = 0; AtlasIndex < PrecachedTextureAtlases.Num(); ++AtlasIndex)
256     Записывает в Atlas значение PrecachedTextureAtlases[AtlasIndex].Get()
257     Записывает в NewSlot значение Atlas->AddTexture(Width, Height, Info.TextureData->GetRawBytes())
258     Если (NewSlot)
260       Выходит из ближайшего цикла или switch — break;
265   Если (!NewSlot)
268     Объявляет — TUniquePtr<FSlateTextureAtlasOpenGL> NewAtlas = FSlateOpenGLTextureAtlasFactory::CreateTextureAtlasInternal(AtlasSize, AtlasStride, ESlateTextureAtlasPaddingStyle::DilateBorder, true);
269     Записывает в NewSlot значение NewAtlas->AddTexture(Width, Height, Info.TextureData->GetRawBytes())
271     Записывает в Atlas значение NewAtlas.Get()
273     Вызывает PrecachedTextureAtlases.Emplace(MoveTemp(NewAtlas))
276   Вызывает check(Atlas && NewSlot)
278   Ветка препроцессора — #if WITH_ATLAS_DEBUGGING
279     Вызывает AtlasDebugData.Add(NewSlot, TextureName)
282   Записывает в NewProxy значение new FSlateShaderResourceProxy
283   Записывает в NewProxy->Resource значение Atlas->GetAtlasTexture()
285   Записывает в NewProxy->StartUV значение FVector2f((float)(NewSlot->X + Padding) / Atlas->GetWidth(), (float)(NewSlot->Y + Padding) / Atlas->GetHeight())
286   Записывает в NewProxy->SizeUV значение FVector2f((float)(NewSlot->Width - Padding * 2) / Atlas->GetWidth(), (float)(NewSlot->Height - Padding * 2) / Atlas->GetHeight())
287   Записывает в NewProxy->ActualSize значение FIntPoint(Width, Height)
289 Иначе
292   Объявляет — TUniquePtr<FSlateOpenGLTexture> NewTexture = MakeUnique<FSlateOpenGLTexture>(Width, Height);
293   Ветка препроцессора — #if !PLATFORM_USES_GLES
294     Вызывает NewTexture->Init(Info.bSrgb ? GL_SRGB8_ALPHA8 : GL_RGBA8, Info.TextureData->GetRawBytes())
295     Ветка препроцессора — #else
296       Вызывает NewTexture->Init(Info.bSrgb ? GL_SRGB8_ALPHA8_EXT : GL_RGBA8, Info.TextureData->GetRawBytes())
299   Записывает в NewProxy значение new FSlateShaderResourceProxy
301   Записывает в NewProxy->Resource значение NewTexture.Get()
302   Записывает в NewProxy->StartUV значение FVector2f(0.0f, 0.0f)
303   Записывает в NewProxy->SizeUV значение FVector2f(1.0f, 1.0f)
304   Записывает в NewProxy->ActualSize значение FIntPoint(Width, Height)
306   Вызывает NonAtlasedTextures.Add(MoveTemp(NewTexture))
309 Возвращает NewProxy
```

<a id="sym-966641"></a>

## FSlateOpenGLTextureManager::GetDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 312 · function

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GetDynamicTextureResource(const FSlateBrush & InBrush)
```

AST · строки 312–350

```
314 Объявляет — const FName ResourceName = InBrush.GetResourceName();
317 Объявляет — TSharedPtr<FDynamicTextureResource> TextureResource = DynamicTextureMap.FindRef(ResourceName);
318 Если (TextureResource.IsValid())
320   Возвращает TextureResource->Proxy
323 Если (InBrush.IsDynamicallyLoaded())
325   Объявляет — uint32 Width = 0;
326   Объявляет — uint32 Height = 0;
327   Объявляет — TArray<uint8> RawData;
328   Объявляет — bool bSucceeded = LoadTexture(InBrush, Width, Height, RawData);
330   Если (bSucceeded)
332     Возвращает CreateDynamicTextureResource(ResourceName, Width, Height, RawData)
334   Иначе
336     Записывает в TextureResource значение MakeShareable(new FDynamicTextureResource(NULL))
339     Вызывает DynamicTextureMap.Add(ResourceName, TextureResource)
343 Если (TextureResource.IsValid())
345   Возвращает TextureResource->Proxy
349 Возвращает NULL
```

<a id="sym-966642"></a>

## FSlateOpenGLTextureManager::CreateDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 352 · function

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::CreateDynamicTextureResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & RawData)
```

AST · строки 352–382

```
355 Объявляет — TSharedPtr<FDynamicTextureResource> TextureResource = DynamicTextureMap.FindRef(ResourceName);
356 Если (TextureResource.IsValid())
358   Возвращает TextureResource->Proxy
362 Объявляет — FSlateOpenGLTexture* LoadedTexture = new FSlateOpenGLTexture(Width, Height);
364 Объявляет — FNewTextureInfo Info;
365 Записывает в Info.bShouldAtlas значение false
367 Ветка препроцессора — #if !PLATFORM_USES_GLES
368   Вызывает LoadedTexture->Init(Info.bSrgb ? GL_SRGB8_ALPHA8 : GL_RGBA8, RawData)
369   Ветка препроцессора — #else
370     Вызывает LoadedTexture->Init(Info.bSrgb ? GL_SRGB8_ALPHA8_EXT : GL_RGBA8, RawData)
373 Записывает в TextureResource значение MakeShareable(new FDynamicTextureResource(LoadedTexture))
375 Записывает в TextureResource->Proxy->ActualSize значение FIntPoint(Width, Height)
376 Записывает в TextureResource->Proxy->Resource значение TextureResource->OpenGLTexture
379 Вызывает DynamicTextureMap.Add(ResourceName, TextureResource)
381 Возвращает TextureResource->Proxy
```

<a id="sym-966643"></a>

## FSlateOpenGLTextureManager::ReleaseDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 384 · function

```
void FSlateOpenGLTextureManager::ReleaseDynamicTextureResource(const FSlateBrush & InBrush)
```

AST · строки 384–399

```
387 Если (InBrush.IsDynamicallyLoaded())
389   Объявляет — const FName ResourceName = InBrush.GetResourceName();
390   Объявляет — TSharedPtr<FDynamicTextureResource> TextureResource = DynamicTextureMap.FindRef(ResourceName);
391   Если (TextureResource.IsValid())
394     Вызывает DynamicTextureMap.Remove(ResourceName)
396     Вызывает check(TextureResource.IsUnique())
```

<a id="sym-966644"></a>

## FSlateOpenGLTextureManager::UpdateCache

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 401 · function

```
void FSlateOpenGLTextureManager::UpdateCache()
```

AST · строки 401–409

```
403 Перебор — for (TUniquePtr<FSlateTextureAtlasOpenGL>& Atlas : PrecachedTextureAtlases)
405   Вызывает Atlas->ConditionalUpdateTexture()
408 Вызывает VectorGraphicsCache->UpdateCache()
```

<a id="sym-966645"></a>

## FSlateOpenGLTextureManager::ConditionalFlushCache

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 411 · function

```
void FSlateOpenGLTextureManager::ConditionalFlushCache()
```

Передаёт управление VectorGraphicsCache->ConditionalFlushCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает VectorGraphicsCache->ConditionalFlushCache()
```

<a id="sym-966646"></a>

## FSlateOpenGLTextureManager::GetShaderResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 419 · function

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

AST · строки 419–436

```
421 Объявляет — FSlateShaderResourceProxy* Texture = NULL;
422 Если (Brush.GetImageType() == ESlateBrushImageType::Vector)
424   Записывает в Texture значение GetVectorResource(Brush, LocalSize, DrawScale)
426 Иначе
426   Если (Brush.IsDynamicallyLoaded())
428     Записывает в Texture значение GetDynamicTextureResource(Brush)
430   Иначе
432     Записывает в Texture значение ResourceMap.FindRef(Brush.GetResourceName())
435 Возвращает Texture
```

<a id="sym-966647"></a>

## FSlateOpenGLTextureManager::GetVectorResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 438 · function

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GetVectorResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Возвращает результат VectorGraphicsCache->GetShaderResource с аргументами Brush, LocalSize, DrawScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает VectorGraphicsCache->GetShaderResource(Brush, LocalSize, DrawScale)
```

<a id="sym-966648"></a>

## FSlateOpenGLTextureManager::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 444 · function

```
ISlateAtlasProvider * FSlateOpenGLTextureManager::GetTextureAtlasProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 444–447

```
446 Возвращает this
```

<a id="sym-966649"></a>

## FSlateOpenGLTextureManager::GetNumAtlasPages

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 450 · function

```
int32 FSlateOpenGLTextureManager::GetNumAtlasPages() const
```

AST · строки 450–453

```
452 Возвращает PrecachedTextureAtlases.Num() + VectorGraphicsCache->GetNumAtlasPages()
```

<a id="sym-966650"></a>

## FSlateOpenGLTextureManager::GetAtlasPageResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 455 · function

```
FSlateShaderResource * FSlateOpenGLTextureManager::GetAtlasPageResource(const int32 InIndex) const
```

AST · строки 455–458

```
457 Возвращает InIndex < PrecachedTextureAtlases.Num() ? PrecachedTextureAtlases[InIndex]->GetAtlasTexture() : VectorGraphicsCache->GetAtlasPageResource(InIndex - PrecachedTextureAtlases.Num())
```

<a id="sym-966651"></a>

## FSlateOpenGLTextureManager::IsAtlasPageResourceAlphaOnly

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 461 · function

```
bool FSlateOpenGLTextureManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 461–464

```
463 Возвращает false
```

<a id="sym-966652"></a>

## FSlateOpenGLTextureManager::GetAtlasSlotInfoAtPosition

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.cpp, строка 467 · function

```
FAtlasSlotInfo FSlateOpenGLTextureManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

AST · строки 467–493

```
469 Объявляет — const FSlateTextureAtlas* Atlas = nullptr;
471 Объявляет — bool bIsPrecachedTextureAtlases = PrecachedTextureAtlases.IsValidIndex(AtlasIndex);
472 Если (bIsPrecachedTextureAtlases)
474   Записывает в Atlas значение PrecachedTextureAtlases[AtlasIndex].Get()
476 Иначе
478   Записывает в Atlas значение VectorGraphicsCache->GetAtlas(AtlasIndex - PrecachedTextureAtlases.Num())
481 Объявляет — FAtlasSlotInfo NewInfo;
482 Если (Atlas)
484   Объявляет — const FAtlasedTextureSlot* Slot = Atlas->GetSlotAtPosition(InPosition);
485   Если (Slot)
487     Записывает в NewInfo.AtlasSlotRect значение FSlateRect(FVector2f(Slot->X, Slot->Y), FVector2f(Slot->X + Slot->Width, Slot->Y + Slot->Height))
488     Записывает в NewInfo.TextureName значение bIsPrecachedTextureAtlases ? AtlasDebugData.FindRef(Slot) : VectorGraphicsCache->GetAtlasDebugData(Slot)
492 Возвращает NewInfo
```

<a id="sym-966653"></a>

## FSlateOpenGLTextureManager::FSlateOpenGLTextureManager

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 23 · prototype

```
FSlateOpenGLTextureManager::FSlateOpenGLTextureManager()
```

[Разбор связанной реализации](symbols-0967.md#sym-966633)

<a id="sym-966654"></a>

## FSlateOpenGLTextureManager::~FSlateOpenGLTextureManager

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 24 · prototype

```
FSlateOpenGLTextureManager::~FSlateOpenGLTextureManager()
```

[Разбор связанной реализации](symbols-0967.md#sym-966634)

<a id="sym-966655"></a>

## FSlateOpenGLTextureManager::LoadUsedTextures

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 26 · prototype

```
void FSlateOpenGLTextureManager::LoadUsedTextures()
```

[Разбор связанной реализации](symbols-0967.md#sym-966635)

<a id="sym-966656"></a>

## FSlateOpenGLTextureManager::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 27 · prototype

```
void FSlateOpenGLTextureManager::LoadStyleResources(const ISlateStyle & Style)
```

[Разбор связанной реализации](symbols-0967.md#sym-966636)

<a id="sym-966657"></a>

## FSlateOpenGLTextureManager::GetShaderResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 32 · prototype

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-0967.md#sym-966646)

Комментарий исходника

```
Returns a texture with the passed in name or NULL if it cannot be found.
```

<a id="sym-966658"></a>

## FSlateOpenGLTextureManager::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 35 · prototype

```
ISlateAtlasProvider * FSlateOpenGLTextureManager::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-0967.md#sym-966648)

<a id="sym-966659"></a>

## FSlateOpenGLTextureManager::GetNumAtlasPages

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 38 · prototype

```
int32 FSlateOpenGLTextureManager::GetNumAtlasPages() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966649)

Комментарий исходника

```
ISlateAtlasProvider
```

<a id="sym-966660"></a>

## FSlateOpenGLTextureManager::GetAtlasPageResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 39 · prototype

```
FSlateShaderResource * FSlateOpenGLTextureManager::GetAtlasPageResource(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966650)

<a id="sym-966661"></a>

## FSlateOpenGLTextureManager::IsAtlasPageResourceAlphaOnly

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 40 · prototype

```
bool FSlateOpenGLTextureManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966651)

<a id="sym-966662"></a>

## FSlateOpenGLTextureManager::GetAtlasSlotInfoAtPosition

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 42 · prototype

```
FAtlasSlotInfo FSlateOpenGLTextureManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966652)

<a id="sym-966663"></a>

## FSlateOpenGLTextureManager::CreateColorTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 51 · prototype

```
FSlateOpenGLTexture * FSlateOpenGLTextureManager::CreateColorTexture(const FName TextureName,FColor InColor)
```

[Разбор связанной реализации](symbols-0967.md#sym-966639)

Комментарий исходника

```
Creates a 1x1 texture of the specified color

@param TextureName	The name of the texture
@param InColor		The color for the texture
```

<a id="sym-966664"></a>

## FSlateOpenGLTextureManager::CreateDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 53 · prototype

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::CreateDynamicTextureResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & RawData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966642)

<a id="sym-966665"></a>

## FSlateOpenGLTextureManager::ReleaseDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 55 · prototype

```
void FSlateOpenGLTextureManager::ReleaseDynamicTextureResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-0967.md#sym-966643)

<a id="sym-966666"></a>

## FSlateOpenGLTextureManager::UpdateCache

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 57 · prototype

```
void FSlateOpenGLTextureManager::UpdateCache()
```

[Разбор связанной реализации](symbols-0967.md#sym-966644)

<a id="sym-966667"></a>

## FSlateOpenGLTextureManager::ConditionalFlushCache

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 58 · prototype

```
void FSlateOpenGLTextureManager::ConditionalFlushCache()
```

[Разбор связанной реализации](symbols-0967.md#sym-966645)

<a id="sym-966668"></a>

## FSlateOpenGLTextureManager::CreateTextures

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 65 · prototype

```
void FSlateOpenGLTextureManager::CreateTextures(const TArray<const FSlateBrush * > & Resources)
```

[Разбор связанной реализации](symbols-0967.md#sym-966637)

Комментарий исходника

```
Creates textures from files on disk and atlases them if possible

@param Resources	The brush resources to load images for
```

<a id="sym-966669"></a>

## FSlateOpenGLTextureManager::LoadTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 67 · prototype

```
bool FSlateOpenGLTextureManager::LoadTexture(const FSlateBrush & InBrush,uint32 & OutWidth,uint32 & OutHeight,TArray<uint8> & OutDecodedImage)
```

[Разбор связанной реализации](symbols-0967.md#sym-966638)

<a id="sym-966670"></a>

## FSlateOpenGLTextureManager::GenerateTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 69 · prototype

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GenerateTextureResource(const FNewTextureInfo & Info,FName TextureName)
```

[Разбор связанной реализации](symbols-0967.md#sym-966640)

<a id="sym-966671"></a>

## FSlateOpenGLTextureManager::GetDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 71 · prototype

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GetDynamicTextureResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-0967.md#sym-966641)

<a id="sym-966672"></a>

## FSlateOpenGLTextureManager::GetVectorResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 73 · prototype

```
FSlateShaderResourceProxy * FSlateOpenGLTextureManager::GetVectorResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-0967.md#sym-966647)

<a id="sym-966673"></a>

## FSlateOpenGLTextureManager::FDynamicTextureResource::FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 81 · prototype

```
FSlateOpenGLTextureManager::FDynamicTextureResource::FDynamicTextureResource(FSlateOpenGLTexture * OpenGLTexture)
```

[Разбор связанной реализации](symbols-0967.md#sym-966631)

<a id="sym-966674"></a>

## FSlateOpenGLTextureManager::FDynamicTextureResource::~FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextureManager.h, строка 82 · prototype

```
FSlateOpenGLTextureManager::FDynamicTextureResource::~FDynamicTextureResource()
```

[Разбор связанной реализации](symbols-0967.md#sym-966632)

<a id="sym-966675"></a>

## FSlateOpenGLTexture::Init

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 12 · function

```
void FSlateOpenGLTexture::Init(GLenum InTexFormat,const TArray<uint8> & TextureData)
```

AST с фрагментами · строки 12–44

```
14 Ветка препроцессора — #if PLATFORM_MAC
15   Вызывает LockGLContext([NSOpenGLContext currentContext])
18 Вызывает glGenTextures(1, &ShaderResource)
19 Операция — CHECK_GL_ERRORS
22 Ветка препроцессора — #if USE_DEPRECATED_OPENGL_FUNCTIONALITY
23   Вызывает glEnable(GL_TEXTURE_2D)
25 Вызывает glBindTexture(GL_TEXTURE_2D, ShaderResource)
26 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR)
27 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
28 Ветка препроцессора — #if USE_DEPRECATED_OPENGL_FUNCTIONALITY
29   Вызывает glTexEnvi( GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE )
33 Объявляет — const GLint Format = GL_RGBA;
35 Записывает в TexFormat значение InTexFormat
38 Вызывает glTexImage2D( GL_TEXTURE_2D, 0, TexFormat, SizeX, SizeY, 0, Format, GL_UNSIGNED_INT_8_8_8_8_REV, TextureData.GetData() )
39 Записывает в bHasPendingResize значение false
40 Операция — CHECK_GL_ERRORS
41 Ветка препроцессора — #if PLATFORM_MAC
42   Вызывает UnlockGLContext([NSOpenGLContext currentContext])
```

<a id="sym-966676"></a>

## FSlateOpenGLTexture::Init

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 46 · function

```
void FSlateOpenGLTexture::Init(GLuint TextureID)
```

AST · строки 46–50

```
48 Записывает в ShaderResource значение TextureID
49 Записывает в bHasPendingResize значение false
```

<a id="sym-966677"></a>

## FSlateOpenGLTexture::Init

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 52 · function

```
void FSlateOpenGLTexture::Init(void * TextureHandle)
```

AST с фрагментами · строки 52–77

```
54 Ветка препроцессора — #if PLATFORM_MAC
55   Вызывает LockGLContext([NSOpenGLContext currentContext])
58   Вызывает glGenTextures(1, &ShaderResource)
59   Операция — CHECK_GL_ERRORS
61   Вызывает glBindTexture(GL_TEXTURE_RECTANGLE_ARB, ShaderResource)
62   Вызывает glTexParameteri(GL_TEXTURE_RECTANGLE_ARB, GL_TEXTURE_MIN_FILTER, GL_LINEAR)
63   Вызывает glTexParameteri(GL_TEXTURE_RECTANGLE_ARB, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
65   Объявляет — IOSurfaceRef LastHandle = (IOSurfaceRef)TextureHandle;
67   Объявляет — CGLContextObj cglContext = CGLGetCurrentContext();
69   Записывает в SizeX значение IOSurfaceGetWidth(LastHandle)
70   Записывает в SizeY значение IOSurfaceGetHeight(LastHandle)
72   Записывает в bHasPendingResize значение false
73   Вызывает UnlockGLContext([NSOpenGLContext currentContext])
74   Ветка препроцессора — #else
75     Вызывает checkf( false, TEXT("Needs Implementation") )
```

<a id="sym-966678"></a>

## FSlateOpenGLTexture::ResizeTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 80 · function

```
void FSlateOpenGLTexture::ResizeTexture(uint32 Width,uint32 Height)
```

AST · строки 80–85

```
82 Записывает в SizeX значение Width
83 Записывает в SizeY значение Height
84 Записывает в bHasPendingResize значение true
```

<a id="sym-966679"></a>

## FSlateOpenGLTexture::UpdateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 87 · function

```
void FSlateOpenGLTexture::UpdateTexture(const TArray<uint8> & Bytes)
```

AST · строки 87–90

```
89 Вызывает UpdateTextureRaw(Bytes.GetData(), FIntRect())
```

<a id="sym-966680"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeRaw

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 92 · function

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeRaw(uint32 Width,uint32 Height,const void * Buffer,const FIntRect & Dirty)
```

AST · строки 92–99

```
94 Если (SizeX != Width || SizeY != Height)
96   Вызывает ResizeTexture(Width, Height)
98 Вызывает UpdateTextureRaw(Buffer, Dirty)
```

<a id="sym-966681"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeWithTextureData

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 101 · function

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * TextureData)
```

AST · строки 101–105

```
103 Вызывает UpdateTextureThreadSafeRaw(TextureData->GetWidth(), TextureData->GetHeight(), TextureData->GetRawBytesPtr())
104 Операция — delete TextureData
```

<a id="sym-966682"></a>

## FSlateOpenGLTexture::UpdateTextureRaw

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 108 · function

```
void FSlateOpenGLTexture::UpdateTextureRaw(const void * Buffer,const FIntRect & Dirty)
```

AST с фрагментами · строки 108–146

```
110 Ветка препроцессора — #if PLATFORM_MAC
111   Вызывает LockGLContext([NSOpenGLContext currentContext])
114 Ветка препроцессора — #if USE_DEPRECATED_OPENGL_FUNCTIONALITY
115   Вызывает glEnable(GL_TEXTURE_2D)
117 Вызывает glBindTexture(GL_TEXTURE_2D, ShaderResource)
118 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR)
119 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
120 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
121 Ветка препроцессора — #if USE_DEPRECATED_OPENGL_FUNCTIONALITY
122   Вызывает glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE)
126 Ветка препроцессора — #if !PLATFORM_USES_GLES
128   Если (bHasPendingResize || Dirty.Area() == 0)
130     Вызывает glTexImage2D(GL_TEXTURE_2D, 0, TexFormat, SizeX, SizeY, 0, GL_RGBA, GL_UNSIGNED_INT_8_8_8_8_REV, Buffer)
131     Записывает в bHasPendingResize значение false
133   Иначе
135     Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, SizeX)
136     Вызывает glTexSubImage2D(GL_TEXTURE_2D, 0, Dirty.Min.X, Dirty.Min.Y, Dirty.Width(), Dirty.Height(), TexFormat, GL_UNSIGNED_INT_8_8_8_8_REV, (uint8*)Buffer + Dirty.Min.Y * SizeX * 4 + Dirty.Min.X * 4)
137     Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, 0)
139   Ветка препроцессора — #else
140     Вызывает glTexImage2D(GL_TEXTURE_2D, 0, TexFormat, SizeX, SizeY, 0, GL_RGBA, GL_UNSIGNED_INT_8_8_8_8_REV, Buffer)
142 Операция — CHECK_GL_ERRORS
143 Ветка препроцессора — #if PLATFORM_MAC
144   Вызывает UnlockGLContext([NSOpenGLContext currentContext])
```

<a id="sym-966683"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 149 · function

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & Dirty)
```

AST с фрагментами · строки 149–189

```
151 Вызывает LockGLContext([NSOpenGLContext currentContext])
152 Вызывает glEnable(GL_TEXTURE_RECTANGLE_ARB)
153 Вызывает glActiveTexture(GL_TEXTURE1)
155 Вызывает glBindTexture(GL_TEXTURE_RECTANGLE_ARB, ShaderResource)
156 Вызывает glTexParameteri(GL_TEXTURE_RECTANGLE_ARB, GL_TEXTURE_MIN_FILTER, GL_LINEAR)
157 Вызывает glTexParameteri(GL_TEXTURE_RECTANGLE_ARB, GL_TEXTURE_MAG_FILTER, GL_LINEAR)
158 Вызывает glTexParameteri(GL_TEXTURE_RECTANGLE_ARB, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
160 Операция — CHECK_GL_ERRORS
162 Объявляет — IOSurfaceRef LastHandle = (IOSurfaceRef)TextureHandle;
163 Если (LastHandle != nullptr)
167   Объявляет — CGLContextObj cglContext = CGLGetCurrentContext();
169   Объявляет — GLsizei SurfaceWidth = IOSurfaceGetWidth(LastHandle);
170   Объявляет — GLsizei SurfaceHeight = IOSurfaceGetHeight(LastHandle);
172   Если (SurfaceWidth != SizeX || SurfaceHeight != SizeY )
175     Записывает в SizeX значение SurfaceWidth
176     Записывает в SizeY значение SurfaceHeight
178   Записывает в bHasPendingResize значение false
180   Объявляет — CGLError cglError = CGLTexImageIOSurface2D(cglContext, GL_TEXTURE_RECTANGLE_ARB, GL_SRGB, SurfaceWidth, SurfaceHeight, GL_BGRA, GL_UNSIGNED_INT_8_8_8_8_REV, LastHandle, 0);
183   Вызывает checkf( cglError == kCGLNoError, TEXT("CGL error: 0x%x"), cglError )
186 Вызывает glActiveTexture(GL_TEXTURE0)
188 Вызывает UnlockGLContext([NSOpenGLContext currentContext])
```

<a id="sym-966684"></a>

## FSlateFontTextureOpenGL::FSlateFontTextureOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 192 · function

```
FSlateFontTextureOpenGL::FSlateFontTextureOpenGL(uint32 Width,uint32 Height,ESlateFontAtlasContentType InContentType)
```

AST · строки 192–196

```
193 Инициализирует — : FSlateFontAtlas(Width, Height, InContentType, NoPadding) , FontTexture(nullptr)
195 Пустое тело функции.
```

<a id="sym-966685"></a>

## FSlateFontTextureOpenGL::~FSlateFontTextureOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 198 · function

```
FSlateFontTextureOpenGL::~FSlateFontTextureOpenGL()
```

AST · строки 198–201

```
200 Операция — delete FontTexture
```

<a id="sym-966686"></a>

## FSlateFontTextureOpenGL::CreateFontTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 203 · function

```
void FSlateFontTextureOpenGL::CreateFontTexture()
```

AST · строки 203–224

```
206 Объявляет — GLuint TextureID;
207 Вызывает glGenTextures(1, &TextureID)
210 Вызывает glBindTexture(GL_TEXTURE_2D, TextureID)
211 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST)
212 Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
214 Объявляет — GLint InternalFormat = GetGLTextureInternalFormat();
215 Объявляет — GLint Format = GetGLTextureFormat();
216 Объявляет — GLint Type = GetGLTextureType();
219 Вызывает glTexImage2D( GL_TEXTURE_2D, 0, InternalFormat, AtlasWidth, AtlasHeight, 0, Format, Type, NULL )
222 Записывает в FontTexture значение new FSlateOpenGLTexture( AtlasWidth, AtlasHeight )
223 Вызывает FontTexture->Init( TextureID )
```

<a id="sym-966687"></a>

## FSlateFontTextureOpenGL::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 226 · function

```
void FSlateFontTextureOpenGL::ConditionalUpdateTexture()
```

AST · строки 226–253

```
229 Если ( bNeedsUpdate && FontTexture )
231   Вызывает check(AtlasData.Num()>0)
234   Вызывает glBindTexture(GL_TEXTURE_2D, FontTexture->GetTypedResource() )
236   Ветка препроцессора — #if PLATFORM_MAC // Make this texture use a DMA'd client storage backing store on OS X, where these extensions always exist
239     Вызывает glTextureRangeAPPLE(GL_TEXTURE_2D, AtlasData.Num(), AtlasData.GetData())
240     Вызывает glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_STORAGE_HINT_APPLE, GL_STORAGE_CACHED_APPLE)
241     Вызывает glPixelStorei(GL_UNPACK_CLIENT_STORAGE_APPLE, GL_TRUE)
243   Объявляет — GLint InternalFormat = GetGLTextureInternalFormat();
244   Объявляет — GLint Format = GetGLTextureFormat();
245   Объявляет — GLint Type = GetGLTextureType();
246   Вызывает glTexImage2D( GL_TEXTURE_2D, 0, InternalFormat, AtlasWidth, AtlasHeight, 0, Format, Type, AtlasData.GetData() )
247   Ветка препроцессора — #if PLATFORM_MAC
248     Вызывает glPixelStorei(GL_UNPACK_CLIENT_STORAGE_APPLE, GL_FALSE)
251   Записывает в bNeedsUpdate значение false
```

<a id="sym-966688"></a>

## FSlateFontTextureOpenGL::GetGLTextureInternalFormat

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 255 · function

```
GLint FSlateFontTextureOpenGL::GetGLTextureInternalFormat() const
```

AST · строки 255–278

```
257 Выбор ветви — switch (GetContentType())
259   Ветка ESlateFontAtlasContentType::Alpha
260   Ветка препроцессора — #if USE_DEPRECATED_OPENGL_FUNCTIONALITY
261     Возвращает GL_ALPHA
262     Ветка препроцессора — #else
263       Возвращает GL_RED
265   Ветка default
266     Вызывает checkNoEntry()
269   Ветка ESlateFontAtlasContentType::Color
270   Ветка препроцессора — #if !PLATFORM_USES_GLES
271     Возвращает GL_SRGB8_ALPHA8
272     Ветка препроцессора — #else
273       Возвращает GL_SRGB8_ALPHA8_EXT
275   Ветка ESlateFontAtlasContentType::Msdf
276     Возвращает GL_RGBA
```

<a id="sym-966689"></a>

## FSlateFontTextureOpenGL::GetGLTextureFormat

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 280 · function

```
GLint FSlateFontTextureOpenGL::GetGLTextureFormat() const
```

AST · строки 280–298

```
282 Выбор ветви — switch (GetContentType())
284   Ветка ESlateFontAtlasContentType::Alpha
285   Ветка препроцессора — #if USE_DEPRECATED_OPENGL_FUNCTIONALITY
286     Возвращает GL_ALPHA
287     Ветка препроцессора — #else
288       Возвращает GL_RED
290   Ветка ESlateFontAtlasContentType::Color
291   Ветка ESlateFontAtlasContentType::Msdf
292     Возвращает GL_RGBA
293   Ветка default
294     Вызывает checkNoEntry()
296     Возвращает GL_RGBA
```

<a id="sym-966690"></a>

## FSlateFontTextureOpenGL::GetGLTextureType

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 300 · function

```
GLint FSlateFontTextureOpenGL::GetGLTextureType() const
```

AST · строки 300–314

```
302 Выбор ветви — switch (GetContentType())
304   Ветка ESlateFontAtlasContentType::Alpha
305     Возвращает GL_UNSIGNED_BYTE
306   Ветка ESlateFontAtlasContentType::Color
307   Ветка ESlateFontAtlasContentType::Msdf
308     Возвращает GL_UNSIGNED_INT_8_8_8_8_REV
309   Ветка default
310     Вызывает checkNoEntry()
312     Возвращает GL_UNSIGNED_INT_8_8_8_8_REV
```

<a id="sym-966691"></a>

## FSlateTextureAtlasOpenGL::FSlateTextureAtlasOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 316 · function

```
FSlateTextureAtlasOpenGL::FSlateTextureAtlasOpenGL(uint32 Width,uint32 Height,uint32 StrideBytes,ESlateTextureAtlasPaddingStyle PaddingStyle)
```

AST · строки 316–320

```
317 Инициализирует — : FSlateTextureAtlas(Width, Height, StrideBytes, PaddingStyle, true)
319 Вызывает InitAtlasTexture()
```

<a id="sym-966692"></a>

## FSlateTextureAtlasOpenGL::~FSlateTextureAtlasOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 322 · function

```
FSlateTextureAtlasOpenGL::~FSlateTextureAtlasOpenGL()
```

AST · строки 322–328

```
324 Если (AtlasTexture)
326   Операция — delete AtlasTexture
```

<a id="sym-966693"></a>

## FSlateTextureAtlasOpenGL::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 330 · function

```
void FSlateTextureAtlasOpenGL::ConditionalUpdateTexture()
```

AST · строки 330–337

```
332 Если (bNeedsUpdate)
334   Вызывает AtlasTexture->UpdateTexture(AtlasData)
335   Записывает в bNeedsUpdate значение false
```

<a id="sym-966694"></a>

## FSlateTextureAtlasOpenGL::InitAtlasTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.cpp, строка 339 · function

```
void FSlateTextureAtlasOpenGL::InitAtlasTexture()
```

AST · строки 339–348

```
341 Записывает в AtlasTexture значение new FSlateOpenGLTexture(AtlasWidth, AtlasHeight)
343 Ветка препроцессора — #if !PLATFORM_USES_GLES
344   Вызывает AtlasTexture->Init(GL_SRGB8_ALPHA8, TArray<uint8>())
345   Ветка препроцессора — #else
346     Вызывает AtlasTexture->Init(GL_SRGB8_ALPHA8_EXT, TArray<uint8>())
```

<a id="sym-966695"></a>

## FSlateOpenGLTexture::FSlateOpenGLTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 19 · function

```
FSlateOpenGLTexture::FSlateOpenGLTexture(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 19–26

```
20 Инициализирует — : TSlateTexture( FSlateOpenGLTexture::NullTexture ) , SizeX(InSizeX) , SizeY(InSizeY) , TextureTargetType(GL_TEXTURE_2D)
24 Пустое тело функции.
```

<a id="sym-966696"></a>

## FSlateOpenGLTexture::FSlateOpenGLTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 28 · function

```
FSlateOpenGLTexture::FSlateOpenGLTexture()
```

AST · строки 28–39

```
29 Инициализирует — : TSlateTexture( FSlateOpenGLTexture::NullTexture ) , SizeX(0) , SizeY(0) #if PLATFORM_LINUX , TextureTargetType(GL_TEXTURE_RECTANGLE) #else , TextureTargetType(GL_TEXTURE_RECTANGLE_ARB)
37 Пустое тело функции.
```

<a id="sym-966697"></a>

## FSlateOpenGLTexture::Init

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 41 · prototype

```
void FSlateOpenGLTexture::Init(GLenum InTexFormat,const TArray<uint8> & TextureData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966675)

<a id="sym-966698"></a>

## FSlateOpenGLTexture::Init

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 43 · prototype

```
void FSlateOpenGLTexture::Init(GLuint TextureID)
```

[Разбор связанной реализации](symbols-0967.md#sym-966676)

<a id="sym-966699"></a>

## FSlateOpenGLTexture::Init

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 45 · prototype

```
void FSlateOpenGLTexture::Init(void * TextureHandle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966677)

<a id="sym-966700"></a>

## FSlateOpenGLTexture::~FSlateOpenGLTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 47 · function

```
FSlateOpenGLTexture::~FSlateOpenGLTexture()
```

Передаёт управление glDeleteTextures с аргументами  1, &ShaderResource . Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает glDeleteTextures( 1, &ShaderResource )
```

<a id="sym-966701"></a>

## FSlateOpenGLTexture::Cleanup

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 52 · function

```
void FSlateOpenGLTexture::Cleanup()
```

AST · строки 52–52

```
52 Операция — delete this
```

<a id="sym-966702"></a>

## FSlateOpenGLTexture::GetWidth

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 54 · function

```
uint32 FSlateOpenGLTexture::GetWidth() const
```

AST · строки 54–54

```
54 Возвращает SizeX
```

<a id="sym-966703"></a>

## FSlateOpenGLTexture::GetHeight

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 55 · function

```
uint32 FSlateOpenGLTexture::GetHeight() const
```

AST · строки 55–55

```
55 Возвращает SizeY
```

<a id="sym-966704"></a>

## FSlateOpenGLTexture::GetSlateResource

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 58 · function

```
FSlateShaderResource * FSlateOpenGLTexture::GetSlateResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 58–58

```
58 Возвращает this
```

<a id="sym-966705"></a>

## FSlateOpenGLTexture::ResizeTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 59 · prototype

```
void FSlateOpenGLTexture::ResizeTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-0967.md#sym-966678)

<a id="sym-966706"></a>

## FSlateOpenGLTexture::UpdateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 60 · prototype

```
void FSlateOpenGLTexture::UpdateTexture(const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0967.md#sym-966679)

<a id="sym-966707"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafe

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 61 · function

```
void FSlateOpenGLTexture::UpdateTextureThreadSafe(const TArray<uint8> & Bytes)
```

Передаёт управление UpdateTexture с аргументами Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает UpdateTexture(Bytes)
```

<a id="sym-966708"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeRaw

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 62 · prototype

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeRaw(uint32 Width,uint32 Height,const void * Buffer,const FIntRect & Dirty=FIntRect ())
```

[Разбор связанной реализации](symbols-0967.md#sym-966680)

<a id="sym-966709"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeWithTextureData

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 63 · prototype

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * TextureData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966681)

<a id="sym-966710"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 66 · prototype

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & Dirty=FIntRect ())
```

[Разбор связанной реализации](symbols-0967.md#sym-966711)

Комментарий исходника

```
only macOS has support for texture handles currently
```

<a id="sym-966711"></a>

## FSlateOpenGLTexture::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 68 · function

```
void FSlateOpenGLTexture::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & Dirty=FIntRect ())
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-966712"></a>

## FSlateOpenGLTexture::GetTextureTargetType

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 71 · function

```
uint32 FSlateOpenGLTexture::GetTextureTargetType() const
```

AST · строки 71–71

```
71 Возвращает TextureTargetType
```

<a id="sym-966713"></a>

## FSlateOpenGLTexture::UpdateTextureRaw

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 74 · prototype

```
void FSlateOpenGLTexture::UpdateTextureRaw(const void * Buffer,const FIntRect & Dirty)
```

[Разбор связанной реализации](symbols-0967.md#sym-966682)

Комментарий исходника

```
Helper method used by the different UpdateTexture* methods
```

<a id="sym-966714"></a>

## FSlateFontTextureOpenGL::FSlateFontTextureOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 91 · prototype

```
FSlateFontTextureOpenGL::FSlateFontTextureOpenGL(uint32 Width,uint32 Height,ESlateFontAtlasContentType InContentType)
```

[Разбор связанной реализации](symbols-0967.md#sym-966684)

<a id="sym-966715"></a>

## FSlateFontTextureOpenGL::~FSlateFontTextureOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 92 · prototype

```
FSlateFontTextureOpenGL::~FSlateFontTextureOpenGL()
```

[Разбор связанной реализации](symbols-0967.md#sym-966685)

<a id="sym-966716"></a>

## FSlateFontTextureOpenGL::CreateFontTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 94 · prototype

```
void FSlateFontTextureOpenGL::CreateFontTexture()
```

[Разбор связанной реализации](symbols-0967.md#sym-966686)

<a id="sym-966717"></a>

## FSlateFontTextureOpenGL::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 97 · prototype

```
void FSlateFontTextureOpenGL::ConditionalUpdateTexture()
```

[Разбор связанной реализации](symbols-0967.md#sym-966687)

Комментарий исходника

```
FSlateFontAtlas interface
```

<a id="sym-966718"></a>

## FSlateFontTextureOpenGL::GetSlateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 98 · function

```
class:FSlateShaderResource * FSlateFontTextureOpenGL::GetSlateTexture() const
```

AST · строки 98–98

```
98 Возвращает FontTexture
```

<a id="sym-966719"></a>

## FSlateFontTextureOpenGL::GetEngineTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 99 · function

```
class:FTextureResource * FSlateFontTextureOpenGL::GetEngineTexture()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–99

```
99 Возвращает nullptr
```

<a id="sym-966720"></a>

## FSlateFontTextureOpenGL::ReleaseResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 100 · function

```
void FSlateFontTextureOpenGL::ReleaseResources()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-966721"></a>

## FSlateFontTextureOpenGL::GetGLTextureInternalFormat

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 103 · prototype

```
GLint FSlateFontTextureOpenGL::GetGLTextureInternalFormat() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966688)

<a id="sym-966722"></a>

## FSlateFontTextureOpenGL::GetGLTextureFormat

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 104 · prototype

```
GLint FSlateFontTextureOpenGL::GetGLTextureFormat() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966689)

<a id="sym-966723"></a>

## FSlateFontTextureOpenGL::GetGLTextureType

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 105 · prototype

```
GLint FSlateFontTextureOpenGL::GetGLTextureType() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966690)

<a id="sym-966724"></a>

## FSlateTextureAtlasOpenGL::FSlateTextureAtlasOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 117 · prototype

```
FSlateTextureAtlasOpenGL::FSlateTextureAtlasOpenGL(uint32 Width,uint32 Height,uint32 StrideBytes,ESlateTextureAtlasPaddingStyle PaddingStyle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966691)

<a id="sym-966725"></a>

## FSlateTextureAtlasOpenGL::~FSlateTextureAtlasOpenGL

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 118 · prototype

```
FSlateTextureAtlasOpenGL::~FSlateTextureAtlasOpenGL()
```

[Разбор связанной реализации](symbols-0967.md#sym-966692)

<a id="sym-966726"></a>

## FSlateTextureAtlasOpenGL::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 121 · prototype

```
void FSlateTextureAtlasOpenGL::ConditionalUpdateTexture()
```

[Разбор связанной реализации](symbols-0967.md#sym-966693)

<a id="sym-966727"></a>

## FSlateTextureAtlasOpenGL::ReleaseResources

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 122 · function

```
void FSlateTextureAtlasOpenGL::ReleaseResources()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-966728"></a>

## FSlateTextureAtlasOpenGL::GetAtlasTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 124 · function

```
FSlateOpenGLTexture * FSlateTextureAtlasOpenGL::GetAtlasTexture() const
```

AST · строки 124–124

```
124 Возвращает AtlasTexture
```

<a id="sym-966729"></a>

## FSlateTextureAtlasOpenGL::InitAtlasTexture

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLTextures.h, строка 126 · prototype

```
void FSlateTextureAtlasOpenGL::InitAtlasTexture()
```

[Разбор связанной реализации](symbols-0967.md#sym-966694)

<a id="sym-966730"></a>

## FSlateOpenGLVertexBuffer::FSlateOpenGLVertexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 8 · function

```
FSlateOpenGLVertexBuffer::FSlateOpenGLVertexBuffer(uint32 InStride)
```

AST · строки 8–14

```
9 Инициализирует — : BufferSize(0) , Stride(InStride) , BufferID(0)
13 Вызывает check( InStride > 0 )
```

<a id="sym-966731"></a>

## FSlateOpenGLVertexBuffer::~FSlateOpenGLVertexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 16 · function

```
FSlateOpenGLVertexBuffer::~FSlateOpenGLVertexBuffer()
```

Передаёт управление DestroyBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает DestroyBuffer()
```

<a id="sym-966732"></a>

## FSlateOpenGLVertexBuffer::ConditionalCreateBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 24 · function

```
void FSlateOpenGLVertexBuffer::ConditionalCreateBuffer()
```

AST · строки 24–32

```
27 Если ( !IsValid() )
29   Вызывает glGenBuffers( 1, &BufferID )
31 Операция — CHECK_GL_ERRORS
```

<a id="sym-966733"></a>

## FSlateOpenGLVertexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 37 · function

```
void FSlateOpenGLVertexBuffer::DestroyBuffer()
```

AST · строки 37–44

```
39 Если ( IsValid() )
41   Вызывает glDeleteBuffers( 1, &BufferID )
42   Записывает в BufferID значение 0
```

<a id="sym-966734"></a>

## FSlateOpenGLVertexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 50 · function

```
void FSlateOpenGLVertexBuffer::ResizeBuffer(uint32 NewSize)
```

AST · строки 50–96

```
52 Вызывает ConditionalCreateBuffer()
55 Если ( NewSize > BufferSize )
57   Объявляет — uint8 *SavedVertices = NULL;
60   Если ( BufferSize > 0 )
62     Объявляет — void *Vertices = Lock( 0 );
64     Записывает в SavedVertices значение new uint8[BufferSize]
65     Вызывает FMemory::Memcpy( SavedVertices, Vertices, BufferSize )
67     Вызывает Unlock()
69     Вызывает DestroyBuffer()
73   Вызывает ConditionalCreateBuffer()
76   Вызывает Bind()
79   Вызывает glBufferData( GL_ARRAY_BUFFER, NewSize, NULL, GL_DYNAMIC_DRAW )
82   Если ( SavedVertices )
84     Объявляет — void *Vertices = Lock( 0 );
86     Вызывает FMemory::Memcpy( Vertices, SavedVertices, BufferSize )
88     Вызывает Unlock()
90     Операция — delete[] SavedVertices
93   Записывает в BufferSize значение NewSize
```

<a id="sym-966735"></a>

## FSlateOpenGLVertexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 101 · function

```
void * FSlateOpenGLVertexBuffer::Lock(uint32 Offset)
```

AST · строки 101–115

```
104 Вызывает Bind()
108 Вызывает glBufferData( GL_ARRAY_BUFFER, BufferSize, NULL, GL_DYNAMIC_DRAW )
109 Объявляет — void* Data = glMapBuffer( GL_ARRAY_BUFFER, GL_WRITE_ONLY );
110 Операция — CHECK_GL_ERRORS
112 Вызывает check(Data)
114 Возвращает (void*)((uint8*)Data + Offset)
```

<a id="sym-966736"></a>

## FSlateOpenGLVertexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 120 · function

```
void FSlateOpenGLVertexBuffer::Unlock()
```

AST · строки 120–125

```
122 Вызывает Bind()
123 Вызывает glUnmapBuffer(GL_ARRAY_BUFFER)
124 Операция — CHECK_GL_ERRORS
```

<a id="sym-966737"></a>

## FSlateOpenGLVertexBuffer::Bind

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.cpp, строка 130 · function

```
void FSlateOpenGLVertexBuffer::Bind()
```

AST · строки 130–134

```
132 Вызывает glBindBuffer( GL_ARRAY_BUFFER, BufferID )
133 Операция — CHECK_GL_ERRORS
```

<a id="sym-966738"></a>

## FSlateOpenGLVertexBuffer::FSlateOpenGLVertexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 17 · prototype

```
FSlateOpenGLVertexBuffer::FSlateOpenGLVertexBuffer(uint32 InStride)
```

[Разбор связанной реализации](symbols-0967.md#sym-966730)

<a id="sym-966739"></a>

## FSlateOpenGLVertexBuffer::~FSlateOpenGLVertexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 18 · prototype

```
FSlateOpenGLVertexBuffer::~FSlateOpenGLVertexBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966731)

<a id="sym-966740"></a>

## FSlateOpenGLVertexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 23 · prototype

```
void FSlateOpenGLVertexBuffer::DestroyBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966733)

Комментарий исходника

```
Releases the vertex buffers resource.
```

<a id="sym-966741"></a>

## FSlateOpenGLVertexBuffer::GetBufferSize

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 28 · function

```
uint32 FSlateOpenGLVertexBuffer::GetBufferSize() const
```

AST · строки 28–28

```
28 Возвращает BufferSize
```

<a id="sym-966742"></a>

## FSlateOpenGLVertexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 34 · prototype

```
void FSlateOpenGLVertexBuffer::ResizeBuffer(uint32 NewSize)
```

[Разбор связанной реализации](symbols-0967.md#sym-966734)

Комментарий исходника

```
Resizes the buffer to the passed in number of indices.  
Preserves internal data
```

<a id="sym-966743"></a>

## FSlateOpenGLVertexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 39 · prototype

```
void * FSlateOpenGLVertexBuffer::Lock(uint32 Offset)
```

[Разбор связанной реализации](symbols-0967.md#sym-966735)

Комментарий исходника

```
Locks the vertex buffer, returning a pointer to its vertices
```

<a id="sym-966744"></a>

## FSlateOpenGLVertexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 44 · prototype

```
void FSlateOpenGLVertexBuffer::Unlock()
```

[Разбор связанной реализации](symbols-0967.md#sym-966736)

Комментарий исходника

```
Unlocks the buffer.  Pointers to buffer data will no longer be valid after this call
```

<a id="sym-966745"></a>

## FSlateOpenGLVertexBuffer::Bind

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 49 · prototype

```
void FSlateOpenGLVertexBuffer::Bind()
```

[Разбор связанной реализации](symbols-0967.md#sym-966737)

Комментарий исходника

```
Binds the buffer so it can be accessed
```

<a id="sym-966746"></a>

## FSlateOpenGLVertexBuffer::IsValid

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 54 · function

```
bool FSlateOpenGLVertexBuffer::IsValid() const
```

Результат определяет оператор != для левого операнда BufferID и правого операнда 0.

AST · строки 54–54

```
54 Возвращает BufferID != 0
```

<a id="sym-966747"></a>

## FSlateOpenGLVertexBuffer::ConditionalCreateBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 59 · prototype

```
void FSlateOpenGLVertexBuffer::ConditionalCreateBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966732)

Комментарий исходника

```
Initializes the vertex buffers resource if needed
```

<a id="sym-966748"></a>

## FSlateOpenGLVertexBuffer::FSlateOpenGLVertexBuffer

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 68 · prototype

```
FSlateOpenGLVertexBuffer::FSlateOpenGLVertexBuffer(const FSlateOpenGLVertexBuffer &)
```

Комментарий исходника

```
Hidden copy methods.
```

<a id="sym-966749"></a>

## FSlateOpenGLVertexBuffer::operator =

Source/Developer/StandaloneRenderer/Private/OpenGL/SlateOpenGLVertexBuffer.h, строка 69 · prototype

```
void FSlateOpenGLVertexBuffer::operator =(const FSlateOpenGLVertexBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-966750"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/StandaloneRenderer/Private/StandaloneRenderer.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogStandaloneRenderer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-966751"></a>

## GetStandardStandaloneRenderer

Source/Developer/StandaloneRenderer/Private/StandaloneRenderer.cpp, строка 24 · function

```
TSharedRef<FSlateRenderer> GetStandardStandaloneRenderer()
```

AST с фрагментами · строки 24–51

```
27 Объявляет — TSharedPtr<FSlateRenderer> Renderer = NULL;
28 Если (FApp::CanEverRender())
30   Ветка препроцессора — #if PLATFORM_WINDOWS
31     Объявляет — bool bUseOpenGL = FParse::Param( FCommandLine::Get(), TEXT("opengl") );
32     Если ( bUseOpenGL )
34       Операция — #endif
35       Записывает в Renderer значение TSharedPtr<FSlateRenderer>( new FSlateOpenGLRenderer( FCoreStyle::Get() ) )
36       Ветка препроцессора — #if PLATFORM_WINDOWS
38     Иначе
40       Записывает в Renderer значение TSharedPtr<FSlateRenderer>( new FSlateD3DRenderer( FCoreStyle::Get() ) )
44 Иначе
46   Записывает в Renderer значение FModuleManager::Get().LoadModuleChecked<ISlateNullRendererModule>("SlateNullRenderer").CreateSlateNullRenderer()
50 Возвращает Renderer.ToSharedRef()
```

<a id="sym-966752"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/StandaloneRenderer/Private/StandaloneRendererLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStandaloneRenderer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-966753"></a>

## FSlateD3DConstantBuffer::Create

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DConstantBuffer.h, строка 14 · function

```
void FSlateD3DConstantBuffer::Create()
```

AST · строки 14–31

```
16 Объявляет — D3D11_BUFFER_DESC Desc;
17 Записывает в Desc.BindFlags значение D3D11_BIND_CONSTANT_BUFFER
18 Записывает в Desc.Usage значение D3D11_USAGE_DYNAMIC
19 Записывает в Desc.ByteWidth значение sizeof(BufferType)
20 Записывает в Desc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
21 Записывает в Desc.MiscFlags значение 0
22 Записывает в Desc.StructureByteStride значение 0
24 Объявляет — HRESULT Hr = GD3DDevice->CreateBuffer(&Desc, NULL, Buffer.GetInitReference() );
25 Если (FAILED(Hr))
27   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DConstantBuffer::Create() - ID3D11Device::CreateBuffer"), Hr)
28   Записывает в GEncounteredCriticalD3DDeviceError значение true
29   Завершает вызов без значения
```

<a id="sym-966754"></a>

## FSlateD3DConstantBuffer::GetResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DConstantBuffer.h, строка 33 · function

```
TRefCountPtr<ID3D11Buffer> FSlateD3DConstantBuffer::GetResource()
```

AST · строки 33–33

```
33 Возвращает Buffer
```

<a id="sym-966755"></a>

## FSlateD3DConstantBuffer::GetBufferData

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DConstantBuffer.h, строка 34 · function

```
BufferType & FSlateD3DConstantBuffer::GetBufferData()
```

Границы Ctags · строки 34–34

```
34 Возвращает BufferData
```

<a id="sym-966756"></a>

## FSlateD3DConstantBuffer::UpdateBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DConstantBuffer.h, строка 35 · function

```
void FSlateD3DConstantBuffer::UpdateBuffer()
```

AST · строки 35–40

```
37 Объявляет — void* Data = Lock();
38 Вызывает FMemory::Memcpy(Data, &BufferData, sizeof(BufferType) )
39 Вызывает Unlock()
```

<a id="sym-966757"></a>

## FSlateD3DConstantBuffer::Lock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DConstantBuffer.h, строка 42 · function

```
void * FSlateD3DConstantBuffer::Lock()
```

AST · строки 42–47

```
44 Объявляет — D3D11_MAPPED_SUBRESOURCE Resource;
45 Вызывает GD3DDeviceContext->Map( Buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, &Resource )
46 Возвращает Resource.pData
```

<a id="sym-966758"></a>

## FSlateD3DConstantBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DConstantBuffer.h, строка 49 · function

```
void FSlateD3DConstantBuffer::Unlock()
```

Передаёт управление GD3DDeviceContext->Unmap с аргументами  Buffer, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает GD3DDeviceContext->Unmap( Buffer, 0 )
```

<a id="sym-966759"></a>

## UE::StandaloneRenderer::D3D::Private::IsDelayLoadException

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 24 · function

```
bool UE::StandaloneRenderer::D3D::Private::IsDelayLoadException(PEXCEPTION_POINTERS ExceptionPointers)
```

AST · строки 24–34

```
26 Выбор ветви — switch (ExceptionPointers->ExceptionRecord->ExceptionCode)
28   Ветка VcppException(ERROR_SEVERITY_ERROR, ERROR_MOD_NOT_FOUND)
29   Ветка VcppException(ERROR_SEVERITY_ERROR, ERROR_PROC_NOT_FOUND)
30     Возвращает EXCEPTION_EXECUTE_HANDLER
31   Ветка default
32     Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-966760"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::FFindBestDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 39 · function

```
UE::StandaloneRenderer::D3D::FFindBestDevice::FFindBestDevice()
```

AST · строки 39–45

```
41 Записывает в ChosenFeatureLevel значение D3D_FEATURE_LEVEL_1_0_CORE
42 Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_UNSPECIFIED
43 Вызывает LoadSettings()
44 Вызывает SelectAdapter()
```

<a id="sym-966761"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::~FFindBestDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 47 · function

```
UE::StandaloneRenderer::D3D::FFindBestDevice::~FFindBestDevice()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-966762"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::IsValid

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 50 · function

```
bool UE::StandaloneRenderer::D3D::FFindBestDevice::IsValid() const
```

AST · строки 50–53

```
52 Возвращает ChosenAdapter.IsValid() && ChosenFeatureLevel != D3D_FEATURE_LEVEL_1_0_CORE
```

<a id="sym-966763"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::CreateDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 55 · function

```
bool UE::StandaloneRenderer::D3D::FFindBestDevice::CreateDevice(ID3D11Device ** Device,ID3D11DeviceContext ** DeviceContext)
```

AST · строки 55–79

```
57 Если (!IsValid())
59   Возвращает false
63 Объявляет — D3D_DRIVER_TYPE DriverType = D3D_DRIVER_TYPE_HARDWARE;
65 Объявляет — uint32 DeviceFlags = D3D11_CREATE_DEVICE_SINGLETHREADED;
66 Если (bDebug)
68   Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
71 Объявляет — D3D_FEATURE_LEVEL CreatedFeatureLevel = D3D_FEATURE_LEVEL_1_0_CORE;
72 Объявляет — HRESULT Hr = D3D11CreateDevice(ChosenAdapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, DeviceFlags, &ChosenFeatureLevel, 1, D3D11_SDK_VERSION, Device, &CreatedFeatureLevel, DeviceContext);
73 Если (FAILED(Hr))
75   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::CreateDevice() - D3D11CreateDevice"), Hr)
77 Вызывает check(CreatedFeatureLevel == ChosenFeatureLevel)
78 Возвращает SUCCEEDED(Hr)
```

<a id="sym-966764"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::GetFeatureLevelString

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 81 · function

```
const TCHAR * UE::StandaloneRenderer::D3D::FFindBestDevice::GetFeatureLevelString(D3D_FEATURE_LEVEL FeatureLevel)
```

AST · строки 81–90

```
84 Выбор ветви — switch (FeatureLevel)
86   Ветка D3D_FEATURE_LEVEL_11_0
86     Возвращает TEXT("11_0")
87   Ветка D3D_FEATURE_LEVEL_11_1
87     Возвращает TEXT("11_1")
89 Возвращает TEXT("X_X")
```

<a id="sym-966765"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::LoadSettings

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 92 · function

```
void UE::StandaloneRenderer::D3D::FFindBestDevice::LoadSettings()
```

AST · строки 92–141

```
94 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ExplicitAdapterValue="), ExplicitAdapterValue)
95 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-PreferedAdapterVendor="), PreferedAdapterVendor)
96 Записывает в bAllowSoftwareRendering значение FParse::Param(FCommandLine::Get(), TEXT("AllowSoftwareRendering"))
97 Записывает в bPreferedMinimalPower значение FParse::Param(FCommandLine::Get(), TEXT("PreferedMinimalPower"))
98 Записывает в bPreferedHighPerformance значение FParse::Param(FCommandLine::Get(), TEXT("PreferedHighPerformance"))
99 Записывает в bDebug значение FParse::Param(FCommandLine::Get(), TEXT("d3ddebug"))
101 Вызывает CreateDXGIFactory1(__uuidof(IDXGIFactory1), (void**)DXGIFactory1.GetInitReference())
102 Если (DXGIFactory1)
104   Вызывает DXGIFactory1->QueryInterface(__uuidof(IDXGIFactory6), (void**)DXGIFactory6.GetInitReference())
107 Если (bPreferedMinimalPower)
109   Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_MINIMUM_POWER
111 Иначе
113   Записывает в GpuPreference значение DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE
116 Вызывает UE_LOGF(LogStandaloneRenderer, Log, "D3D11 adapters settings:")
117 Если (ExplicitAdapterValue >= 0)
119   Вызывает UE_LOGF(LogStandaloneRenderer, Log, "ExplicitAdapterValue=%d", ExplicitAdapterValue)
121 Если (PreferedAdapterVendor >= 0)
123   Вызывает UE_LOGF(LogStandaloneRenderer, Log, "PreferedAdapterVendor=%d", PreferedAdapterVendor)
125 Если (bAllowSoftwareRendering)
127   Вызывает UE_LOGF(LogStandaloneRenderer, Log, "bAllowSoftwareRendering=%ls", (bAllowSoftwareRendering ? TEXT("true") : TEXT("false")))
129 Если (bPreferedMinimalPower)
131   Вызывает UE_LOGF(LogStandaloneRenderer, Log, "bPreferedMinimalPower=%ls", (bPreferedMinimalPower ? TEXT("true") : TEXT("false")))
133 Иначе
133   Если (bPreferedHighPerformance)
135     Вызывает UE_LOGF(LogStandaloneRenderer, Log, "bPreferedHighPerformance=%ls", (bPreferedHighPerformance ? TEXT("true") : TEXT("false")))
137 Если (bDebug)
139   Вызывает UE_LOGF(LogStandaloneRenderer, Log, "bPreferedHighPerformance=%ls", (bPreferedHighPerformance ? TEXT("true") : TEXT("false")))
```

<a id="sym-966766"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::EnumerateAdapters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 143 · function

```
HRESULT UE::StandaloneRenderer::D3D::FFindBestDevice::EnumerateAdapters(UINT AdapterIndex,IDXGIAdapter ** Adapter)
```

AST · строки 143–153

```
145 Если (!DXGIFactory6 || GpuPreference == DXGI_GPU_PREFERENCE_UNSPECIFIED)
147   Возвращает DXGIFactory1->EnumAdapters(AdapterIndex, Adapter)
149 Иначе
151   Возвращает DXGIFactory6->EnumAdapterByGpuPreference(AdapterIndex, (DXGI_GPU_PREFERENCE)GpuPreference, __uuidof(IDXGIAdapter), (void**)Adapter)
```

<a id="sym-966767"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::CreateTesingDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 155 · function

```
bool UE::StandaloneRenderer::D3D::FFindBestDevice::CreateTesingDevice(IDXGIAdapter * Adapter,D3D_FEATURE_LEVEL & ResultFeatureLevel)
```

AST · строки 155–192

```
157 Объявляет — ID3D11Device* D3DDevice = nullptr;
158 Объявляет — ID3D11DeviceContext* D3DDeviceContext = nullptr;
160 Объявляет — uint32 DeviceFlags = D3D11_CREATE_DEVICE_SINGLETHREADED;
161 Если (bDebug)
163   Обновляет DeviceFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
166 Объявляет — const D3D_FEATURE_LEVEL RequestedFeatureLevels[] = { D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0 };
167 Объявляет — const int32 NumAllowedFeatureLevels = UE_ARRAY_COUNT(RequestedFeatureLevels);
169 Записывает в ResultFeatureLevel значение D3D_FEATURE_LEVEL_1_0_CORE
170 Операция — __try { HRESULT CreateDeviceResult; CreateDeviceResult = D3D11CreateDevice(Adapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, DeviceFlags, RequestedFeatureLevels, NumAllowedFeatureLevels, D3D11_SDK_VERSION, &D3DDevice, &ResultFeatureLevel, &D3DDeviceContext); if (SUCCEEDED(CreateDeviceResult)) { D3DDevice->Release(); D3DDeviceContext->Release(); return true; } else { UE_LOGF(LogStandaloneRenderer, Log, "Failed to create device [0x%08X]", CreateDeviceResult); } } __except (Private::IsDelayLoadException(GetExceptionInformation())) { // We suppress warning C6322: Empty _except block. Appropriate checks are made upon returning. CA_SUPPRESS(6322); }
191 Возвращает false
```

<a id="sym-966768"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::SelectAdapter

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.cpp, строка 194 · function

```
void UE::StandaloneRenderer::D3D::FFindBestDevice::SelectAdapter()
```

AST · строки 194–308

```
196 Объявляет — TRefCountPtr<IDXGIAdapter> FirstDXGIAdapterWithoutIntegratedAdapter;
197 Объявляет — TRefCountPtr<IDXGIAdapter> FirstDXGIAdapterAdapter;
198 Объявляет — D3D_FEATURE_LEVEL FirstFeatureLevelWithoutIntegratedAdapter = D3D_FEATURE_LEVEL_1_0_CORE;
199 Объявляет — D3D_FEATURE_LEVEL FirstFeatureLeveAdapter = D3D_FEATURE_LEVEL_1_0_CORE;
201 Вызывает UE_LOGF(LogStandaloneRenderer, Log, "D3D11 adapters:")
204 Объявляет — TRefCountPtr<IDXGIAdapter> TestingAdapter;
205 Цикл — for (uint32 AdapterIndex = 0; EnumerateAdapters(AdapterIndex, TestingAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
207   Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
208   Если (HRESULT DescResult = TestingAdapter->GetDesc(&AdapterDesc); FAILED(DescResult))
210     Вызывает UE_LOGF(LogStandaloneRenderer, Warning, "Failed to get description for adapter %u.", AdapterIndex)
212   Иначе
214     Вызывает UE_LOGF(LogStandaloneRenderer, Log, "Testing D3D11 adapter: %u. Description: '%ls'. VendorId: %04x. DeviceId: %04x." , AdapterIndex, AdapterDesc.Description, AdapterDesc.VendorId, AdapterDesc.DeviceId)
218   Объявляет — D3D_FEATURE_LEVEL FeatureLevel;
219   Если (!CreateTesingDevice(TestingAdapter, FeatureLevel))
221     Вызывает UE_LOGF(LogStandaloneRenderer, Log, "  Failed to create test device.")
222     Переходит к следующей итерации — continue;
225   Вызывает UE_LOGF(LogStandaloneRenderer, Log, "  %u. '%ls'. Feature level: %ls", AdapterIndex, AdapterDesc.Description, GetFeatureLevelString(FeatureLevel))
227   Объявляет — const bool bIsMicrosoft = AdapterDesc.VendorId == 0x1414;
228   Объявляет — const bool bIsSoftware = bIsMicrosoft;
229   Объявляет — const bool bSkipSoftwareAdapter = bIsSoftware && !bAllowSoftwareRendering && ExplicitAdapterValue < 0;
230   Объявляет — const bool bSkipExplicitAdapter = ExplicitAdapterValue >= 0 && AdapterIndex != ExplicitAdapterValue;
231   Объявляет — const bool bSkipAdapter = bSkipSoftwareAdapter || bSkipExplicitAdapter;
233   Если (bSkipAdapter)
235     Вызывает UE_LOGF(LogStandaloneRenderer, Log, "  Skip adapter.")
236     Переходит к следующей итерации — continue;
240   Объявляет — bool bIsNonLocalMemoryPresent = false;
242   Объявляет — TRefCountPtr<IDXGIAdapter3> TempDxgiAdapter3;
243   Объявляет — DXGI_QUERY_VIDEO_MEMORY_INFO NonLocalVideoMemoryInfo;
244   Если (SUCCEEDED(TestingAdapter->QueryInterface(_uuidof(IDXGIAdapter3), (void**)TempDxgiAdapter3.GetInitReference())) && TempDxgiAdapter3.IsValid() && SUCCEEDED(TempDxgiAdapter3->QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &NonLocalVideoMemoryInfo)))
247     Записывает в bIsNonLocalMemoryPresent значение NonLocalVideoMemoryInfo.Budget != 0
250   Объявляет — const bool bIsIntegrated = !bIsNonLocalMemoryPresent;
252   Если (!bIsIntegrated && !FirstDXGIAdapterWithoutIntegratedAdapter.IsValid())
254     Записывает в FirstDXGIAdapterWithoutIntegratedAdapter значение TestingAdapter
255     Записывает в FirstFeatureLevelWithoutIntegratedAdapter значение FeatureLevel
257   Иначе
257     Если (PreferedAdapterVendor == AdapterDesc.VendorId && FirstDXGIAdapterWithoutIntegratedAdapter.IsValid())
259       Записывает в FirstDXGIAdapterWithoutIntegratedAdapter значение TestingAdapter
260       Записывает в FirstFeatureLevelWithoutIntegratedAdapter значение FeatureLevel
263   Если (!FirstDXGIAdapterAdapter.IsValid())
265     Записывает в FirstDXGIAdapterAdapter значение TestingAdapter
266     Записывает в FirstFeatureLeveAdapter значение FeatureLevel
268   Иначе
268     Если (PreferedAdapterVendor == AdapterDesc.VendorId && FirstDXGIAdapterAdapter.IsValid())
270       Записывает в FirstDXGIAdapterAdapter значение TestingAdapter
271       Записывает в FirstFeatureLeveAdapter значение FeatureLevel
275 Объявляет — const bool bFavorNonIntegrated = ExplicitAdapterValue == -1;
276 Если (bFavorNonIntegrated)
278   Записывает в ChosenAdapter значение FirstDXGIAdapterWithoutIntegratedAdapter
279   Записывает в ChosenFeatureLevel значение FirstFeatureLevelWithoutIntegratedAdapter
282   Если (!ChosenAdapter.IsValid())
284     Записывает в ChosenAdapter значение FirstDXGIAdapterAdapter
285     Записывает в ChosenFeatureLevel значение FirstFeatureLeveAdapter
288 Иначе
290   Записывает в ChosenAdapter значение FirstDXGIAdapterAdapter
291   Записывает в ChosenFeatureLevel значение FirstFeatureLeveAdapter
294 Если (ChosenAdapter.IsValid())
296   Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
297   Объявляет — HRESULT DescResult = ChosenAdapter->GetDesc(&AdapterDesc);
298   Если (FAILED(DescResult))
300     Вызывает UE_LOGF(LogStandaloneRenderer, Warning, "Failed to get description for selected adapter.")
302   Иначе
304     Вызывает UE_LOGF(LogStandaloneRenderer, Log, "Selected D3D11 Description: '%ls'. VendorId: %04x. DeviceId: %04x." , AdapterDesc.Description, AdapterDesc.VendorId, AdapterDesc.DeviceId)
```

<a id="sym-966769"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::FFindBestDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 18 · prototype

```
UE::StandaloneRenderer::D3D::FFindBestDevice::FFindBestDevice()
```

[Разбор связанной реализации](symbols-0967.md#sym-966760)

<a id="sym-966770"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::~FFindBestDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 19 · prototype

```
UE::StandaloneRenderer::D3D::FFindBestDevice::~FFindBestDevice()
```

[Разбор связанной реализации](symbols-0967.md#sym-966761)

<a id="sym-966771"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::IsValid

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 21 · prototype

```
bool UE::StandaloneRenderer::D3D::FFindBestDevice::IsValid() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966762)

<a id="sym-966772"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::CreateDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 23 · prototype

```
bool UE::StandaloneRenderer::D3D::FFindBestDevice::CreateDevice(ID3D11Device ** Device,ID3D11DeviceContext ** DeviceContext)
```

[Разбор связанной реализации](symbols-0967.md#sym-966763)

<a id="sym-966773"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::GetFeatureLevelString

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 25 · prototype

```
const TCHAR * UE::StandaloneRenderer::D3D::FFindBestDevice::GetFeatureLevelString(D3D_FEATURE_LEVEL FeatureLevel)
```

[Разбор связанной реализации](symbols-0967.md#sym-966764)

<a id="sym-966774"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::LoadSettings

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 28 · prototype

```
void UE::StandaloneRenderer::D3D::FFindBestDevice::LoadSettings()
```

[Разбор связанной реализации](symbols-0967.md#sym-966765)

<a id="sym-966775"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::SelectAdapter

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 29 · prototype

```
void UE::StandaloneRenderer::D3D::FFindBestDevice::SelectAdapter()
```

[Разбор связанной реализации](symbols-0967.md#sym-966768)

<a id="sym-966776"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::EnumerateAdapters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 31 · prototype

```
HRESULT UE::StandaloneRenderer::D3D::FFindBestDevice::EnumerateAdapters(UINT AdapterIndex,IDXGIAdapter ** Adapter)
```

[Разбор связанной реализации](symbols-0967.md#sym-966766)

<a id="sym-966777"></a>

## UE::StandaloneRenderer::D3D::FFindBestDevice::CreateTesingDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DFindBestDevice.h, строка 32 · prototype

```
bool UE::StandaloneRenderer::D3D::FFindBestDevice::CreateTesingDevice(IDXGIAdapter * Adapter,D3D_FEATURE_LEVEL & ResultFeatureLevel)
```

[Разбор связанной реализации](symbols-0967.md#sym-966767)

<a id="sym-966778"></a>

## FSlateD3DIndexBuffer::FSlateD3DIndexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 6 · function

```
FSlateD3DIndexBuffer::FSlateD3DIndexBuffer()
```

AST · строки 6–10

```
7 Инициализирует — : MaxNumIndices(0)
8 Пустое тело функции.
```

<a id="sym-966779"></a>

## FSlateD3DIndexBuffer::~FSlateD3DIndexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 12 · function

```
FSlateD3DIndexBuffer::~FSlateD3DIndexBuffer()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-966780"></a>

## FSlateD3DIndexBuffer::CreateBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 18 · function

```
void FSlateD3DIndexBuffer::CreateBuffer()
```

AST · строки 18–40

```
20 Если ( MaxNumIndices == 0 )
22   Записывает в MaxNumIndices значение 1000
25 Объявляет — uint32 SizeBytes = MaxNumIndices * sizeof(SlateIndex);
27 Объявляет — D3D11_BUFFER_DESC BufferDesc;
28 Записывает в BufferDesc.Usage значение D3D11_USAGE_DYNAMIC
29 Записывает в BufferDesc.ByteWidth значение SizeBytes
30 Записывает в BufferDesc.BindFlags значение D3D11_BIND_INDEX_BUFFER
31 Записывает в BufferDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
32 Записывает в BufferDesc.MiscFlags значение 0
34 Объявляет — HRESULT Hr = GD3DDevice->CreateBuffer( &BufferDesc, NULL, Buffer.GetInitReference() ) ;
35 Если (!SUCCEEDED(Hr))
37   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DIndexBuffer::CreateBuffer() - ID3D11Device::CreateBuffer"), Hr)
38   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966781"></a>

## FSlateD3DIndexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 43 · function

```
void FSlateD3DIndexBuffer::ResizeBuffer(uint32 NumIndices)
```

AST · строки 43–89

```
45 Если ( NumIndices > MaxNumIndices )
47   Объявляет — uint32 BufferSize = MaxNumIndices*sizeof(SlateIndex);
48   Объявляет — uint8 *SavedIndices = NULL;
51   Объявляет — void *Indices = Lock(0);
53   Записывает в SavedIndices значение new uint8[MaxNumIndices*sizeof(SlateIndex)]
54   Вызывает FMemory::Memcpy( SavedIndices, Indices, BufferSize )
56   Вызывает Unlock()
59   Объявляет — D3D11_BUFFER_DESC BufferDesc;
60   Записывает в BufferDesc.Usage значение D3D11_USAGE_DYNAMIC
61   Записывает в BufferDesc.ByteWidth значение NumIndices*sizeof(SlateIndex)
62   Записывает в BufferDesc.BindFlags значение D3D11_BIND_INDEX_BUFFER
63   Записывает в BufferDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
64   Записывает в BufferDesc.MiscFlags значение 0
66   Объявляет — HRESULT Hr = GD3DDevice->CreateBuffer( &BufferDesc, NULL, Buffer.GetInitReference() ) ;
68   Если (SUCCEEDED(Hr))
70     Если (SavedIndices)
72       Объявляет — void *Indices = Lock(0);
74       Вызывает FMemory::Memcpy(Indices, SavedIndices, BufferSize)
76       Вызывает Unlock()
79     Записывает в MaxNumIndices значение NumIndices
81   Иначе
83     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DIndexBuffer::ResizeBuffer() - ID3D11Device::CreateBuffer"), Hr)
84     Записывает в GEncounteredCriticalD3DDeviceError значение true
87   Операция — delete[] SavedIndices
```

<a id="sym-966782"></a>

## FSlateD3DIndexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 92 · function

```
void * FSlateD3DIndexBuffer::Lock(uint32 FirstIndex)
```

AST · строки 92–100

```
94 Объявляет — D3D11_MAPPED_SUBRESOURCE Resource;
95 Вызывает GD3DDeviceContext->Map( Buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, &Resource )
96 Объявляет — void* Data = Resource.pData;
98 Объявляет — uint32 Offset = FirstIndex * sizeof(SlateIndex);
99 Возвращает (void*)((uint8*)Data + Offset)
```

<a id="sym-966783"></a>

## FSlateD3DIndexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 102 · function

```
void FSlateD3DIndexBuffer::Unlock()
```

Передаёт управление GD3DDeviceContext->Unmap с аргументами  Buffer, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает GD3DDeviceContext->Unmap( Buffer, 0 )
```

<a id="sym-966784"></a>

## FSlateD3DIndexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.cpp, строка 108 · function

```
void FSlateD3DIndexBuffer::DestroyBuffer()
```

Передаёт управление Buffer.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Buffer.SafeRelease()
```

<a id="sym-966785"></a>

## FSlateD3DIndexBuffer::FSlateD3DIndexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 12 · prototype

```
FSlateD3DIndexBuffer::FSlateD3DIndexBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966778)

<a id="sym-966786"></a>

## FSlateD3DIndexBuffer::~FSlateD3DIndexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 13 · prototype

```
FSlateD3DIndexBuffer::~FSlateD3DIndexBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966779)

<a id="sym-966787"></a>

## FSlateD3DIndexBuffer::CreateBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 16 · prototype

```
void FSlateD3DIndexBuffer::CreateBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966780)

Комментарий исходника

```
Initializes the index buffers resource.
```

<a id="sym-966788"></a>

## FSlateD3DIndexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 19 · prototype

```
void FSlateD3DIndexBuffer::DestroyBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966784)

Комментарий исходника

```
Releases the index buffers resource.
```

<a id="sym-966789"></a>

## FSlateD3DIndexBuffer::GetMaxNumIndices

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 22 · function

```
uint32 FSlateD3DIndexBuffer::GetMaxNumIndices() const
```

AST · строки 22–22

```
22 Возвращает MaxNumIndices
```

<a id="sym-966790"></a>

## FSlateD3DIndexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 25 · prototype

```
void FSlateD3DIndexBuffer::ResizeBuffer(uint32 NumIndices)
```

[Разбор связанной реализации](symbols-0967.md#sym-966781)

Комментарий исходника

```
Resizes the buffer to the passed in size.  Preserves internal data
```

<a id="sym-966791"></a>

## FSlateD3DIndexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 28 · prototype

```
void * FSlateD3DIndexBuffer::Lock(uint32 FirstIndex)
```

[Разбор связанной реализации](symbols-0967.md#sym-966782)

Комментарий исходника

```
Locks the index buffer, returning a pointer to the indices
```

<a id="sym-966792"></a>

## FSlateD3DIndexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 31 · prototype

```
void FSlateD3DIndexBuffer::Unlock()
```

[Разбор связанной реализации](symbols-0967.md#sym-966783)

Комментарий исходника

```
Unlocks the index buffer
```

<a id="sym-966793"></a>

## FSlateD3DIndexBuffer::GetResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 33 · function

```
TRefCountPtr<ID3D11Buffer> FSlateD3DIndexBuffer::GetResource()
```

AST · строки 33–33

```
33 Возвращает Buffer
```

<a id="sym-966794"></a>

## FSlateD3DIndexBuffer::FSlateD3DIndexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 38 · prototype

```
FSlateD3DIndexBuffer::FSlateD3DIndexBuffer(const FSlateD3DIndexBuffer &)
```

Комментарий исходника

```
Hidden copy methods.
```

<a id="sym-966795"></a>

## FSlateD3DIndexBuffer::operator =

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DIndexBuffer.h, строка 39 · prototype

```
void FSlateD3DIndexBuffer::operator =(const FSlateD3DIndexBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-966796"></a>

## CreateProjectionMatrixD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 17 · function

```
FMatrix CreateProjectionMatrixD3D(uint32 Width,uint32 Height)
```

AST · строки 17–32

```
20 Объявляет — const float Left = 0.0f;
21 Объявляет — const float Right = Left+Width;
22 Объявляет — const float Top = 0.0f;
23 Объявляет — const float Bottom = Top+Height;
24 Объявляет — const float ZNear = 0;
25 Объявляет — const float ZFar = 1;
27 Возвращает FMatrix( FPlane(2.0f/(Right-Left), 0, 0, 0 ), FPlane(0, 2.0f/(Top-Bottom), 0, 0 ), FPlane(0, 0, 1/(ZNear-ZFar), 0 ), FPlane((Left+Right)/(Left-Right), (Top+Bottom)/(Bottom-Top), ZNear/(ZNear-ZFar), 1 ) )
```

<a id="sym-966797"></a>

## GetReadableResult

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 34 · function

```
FString GetReadableResult(HRESULT Hr)
```

AST с фрагментами · строки 34–66

```
36 Выбор ветви — switch (Hr)
38   Операция — #define CASE(A) case A: return TEXT(#A);
39   Вызывает CASE(DXGI_ERROR_DEVICE_HUNG)
40   Вызывает CASE(DXGI_ERROR_DEVICE_REMOVED)
41   Вызывает CASE(DXGI_ERROR_DEVICE_RESET)
42   Вызывает CASE(DXGI_ERROR_DRIVER_INTERNAL_ERROR)
43   Вызывает CASE(DXGI_ERROR_FRAME_STATISTICS_DISJOINT)
44   Вызывает CASE(DXGI_ERROR_GRAPHICS_VIDPN_SOURCE_IN_USE)
45   Вызывает CASE(DXGI_ERROR_INVALID_CALL)
46   Вызывает CASE(DXGI_ERROR_MORE_DATA)
47   Вызывает CASE(DXGI_ERROR_NONEXCLUSIVE)
48   Вызывает CASE(DXGI_ERROR_NOT_CURRENTLY_AVAILABLE)
49   Вызывает CASE(DXGI_ERROR_NOT_FOUND)
50   Вызывает CASE(DXGI_ERROR_REMOTE_CLIENT_DISCONNECTED)
51   Вызывает CASE(DXGI_ERROR_REMOTE_OUTOFMEMORY)
52   Вызывает CASE(DXGI_ERROR_WAS_STILL_DRAWING)
53   Вызывает CASE(DXGI_ERROR_UNSUPPORTED)
54   Вызывает CASE(DXGI_ERROR_ACCESS_LOST)
55   Вызывает CASE(DXGI_ERROR_WAIT_TIMEOUT)
56   Вызывает CASE(DXGI_ERROR_SESSION_DISCONNECTED)
57   Вызывает CASE(DXGI_ERROR_RESTRICT_TO_OUTPUT_STALE)
58   Вызывает CASE(DXGI_ERROR_CANNOT_PROTECT_CONTENT)
59   Вызывает CASE(DXGI_ERROR_ACCESS_DENIED)
60   Вызывает CASE(DXGI_ERROR_NAME_ALREADY_EXISTS)
61   Вызывает CASE(DXGI_ERROR_SDK_COMPONENT_MISSING)
62   Операция — #undef CASE
65 Возвращает FString::Printf(TEXT("DXGI_ERROR_%08X"), (int32)Hr)
```

<a id="sym-966798"></a>

## LogSlateD3DRendererFailure

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 68 · function

```
void LogSlateD3DRendererFailure(const FString & Description,HRESULT Hr)
```

AST · строки 68–77

```
70 Вызывает UE_LOGF(LogStandaloneRenderer, Warning, "%ls Result: %ls [%X]", *Description, *GetReadableResult(Hr), Hr)
72 Если (Hr == DXGI_ERROR_DEVICE_REMOVED && IsValidRef(GD3DDevice))
74   Объявляет — HRESULT ReasonHr = GD3DDevice->GetDeviceRemovedReason();
75   Вызывает UE_LOGF(LogStandaloneRenderer, Warning, "%ls Reason: %ls [0x%08X]", *Description, *GetReadableResult(ReasonHr), ReasonHr)
```

<a id="sym-966799"></a>

## FSlateD3DFontAtlasFactory::~FSlateD3DFontAtlasFactory

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 83 · function

```
FSlateD3DFontAtlasFactory::~FSlateD3DFontAtlasFactory()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-966800"></a>

## FSlateD3DFontAtlasFactory::GetAtlasSize

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 87 · function

```
FIntPoint FSlateD3DFontAtlasFactory::GetAtlasSize(ESlateFontAtlasContentType InContentType) const
```

AST · строки 87–102

```
89 Выбор ветви — switch (InContentType)
91   Ветка ESlateFontAtlasContentType::Alpha
92     Возвращает FIntPoint(GrayscaleTextureSize, GrayscaleTextureSize)
93   Ветка ESlateFontAtlasContentType::Color
94     Возвращает FIntPoint(ColorTextureSize, ColorTextureSize)
95   Ветка ESlateFontAtlasContentType::Msdf
96     Возвращает FIntPoint(SdfTextureSize, SdfTextureSize)
97   Ветка default
98     Вызывает checkNoEntry()
100     Возвращает FIntPoint(ColorTextureSize, ColorTextureSize)
```

<a id="sym-966801"></a>

## FSlateD3DFontAtlasFactory::CreateFontAtlas

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 104 · function

```
TSharedRef<FSlateFontAtlas> FSlateD3DFontAtlasFactory::CreateFontAtlas(ESlateFontAtlasContentType InContentType) const
```

AST · строки 104–108

```
106 Объявляет — const FIntPoint AtlasSize = GetAtlasSize(InContentType);
107 Возвращает MakeShareable(new FSlateFontAtlasD3D(AtlasSize.X, AtlasSize.Y, InContentType))
```

<a id="sym-966802"></a>

## FSlateD3DFontAtlasFactory::CreateNonAtlasedTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 110 · function

```
TSharedPtr<ISlateFontTexture> FSlateD3DFontAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–113

```
112 Возвращает nullptr
```

<a id="sym-966803"></a>

## CreateD3DFontServices

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 123 · function

```
TSharedRef<FSlateFontServices> CreateD3DFontServices()
```

AST · строки 123–128

```
125 Объявляет — const TSharedRef<FSlateFontCache> FontCache = MakeShareable(new FSlateFontCache(MakeShareable(new FSlateD3DFontAtlasFactory), ESlateTextureAtlasThreadId::Game));
127 Возвращает MakeShareable(new FSlateFontServices(FontCache, FontCache))
```

<a id="sym-966804"></a>

## FSlateD3DRenderer::FSlateD3DRenderer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 131 · function

```
FSlateD3DRenderer::FSlateD3DRenderer(const ISlateStyle & InStyle)
```

AST · строки 131–141

```
132 Инициализирует — : FSlateRenderer( CreateD3DFontServices() ) , bHasAttemptedInitialization(false)
136 Записывает в ViewMatrix значение FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1))
```

<a id="sym-966805"></a>

## FSlateD3DRenderer::~FSlateD3DRenderer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 143 · function

```
FSlateD3DRenderer::~FSlateD3DRenderer()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-966806"></a>

## FSlateD3DRenderer::Initialize

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 147 · function

```
bool FSlateD3DRenderer::Initialize()
```

AST · строки 147–181

```
149 Если (!bHasAttemptedInitialization)
151   Объявляет — bool bResult = CreateDevice();
152   Если (bResult)
154     Записывает в GEncounteredCriticalD3DDeviceError значение false
156     Записывает в TextureManager значение MakeShareable(new FSlateD3DTextureManager)
158     Если (!GEncounteredCriticalD3DDeviceError)
160       Вызывает TextureManager->LoadUsedTextures()
163     Если (!GEncounteredCriticalD3DDeviceError)
165       Записывает в RenderingPolicy значение MakeShareable(new FSlateD3D11RenderingPolicy(SlateFontServices.ToSharedRef(), TextureManager.ToSharedRef()))
168     Если (!GEncounteredCriticalD3DDeviceError)
170       Записывает в ElementBatcher значение MakeUnique<FSlateElementBatcher>(RenderingPolicy.ToSharedRef())
173   Иначе
175     Записывает в GEncounteredCriticalD3DDeviceError значение true
179 Записывает в bHasAttemptedInitialization значение true
180 Возвращает bHasAttemptedInitialization && !GEncounteredCriticalD3DDeviceError
```

<a id="sym-966807"></a>

## FSlateD3DRenderer::Destroy

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 183 · function

```
void FSlateD3DRenderer::Destroy()
```

AST · строки 183–191

```
185 Вызывает FSlateShaderParameterMap::Get().Shutdown()
186 Вызывает ElementBatcher.Reset()
187 Вызывает RenderingPolicy.Reset()
188 Вызывает TextureManager.Reset()
189 Вызывает GD3DDevice.SafeRelease()
190 Вызывает GD3DDeviceContext.SafeRelease()
```

<a id="sym-966808"></a>

## FSlateD3DRenderer::CreateDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 193 · function

```
bool FSlateD3DRenderer::CreateDevice()
```

AST · строки 193–211

```
195 Объявляет — bool bResult = true;
197 Если ( !IsValidRef( GD3DDevice ) || !IsValidRef( GD3DDeviceContext ) )
199   Объявляет — UE::StandaloneRenderer::D3D::FFindBestDevice BestDeviceFinder;
200   Если (BestDeviceFinder.IsValid())
202     Записывает в bResult значение BestDeviceFinder.CreateDevice(GD3DDevice.GetInitReference(), GD3DDeviceContext.GetInitReference())
203     Если (!bResult)
205       Записывает в GEncounteredCriticalD3DDeviceError значение true
210 Возвращает bResult
```

<a id="sym-966809"></a>

## FSlateD3DRenderer::AcquireDrawBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 213 · function

```
FSlateDrawBuffer & FSlateD3DRenderer::AcquireDrawBuffer()
```

Границы Ctags · строки 213–222

```
215 Вызывает ensureMsgf(!DrawBuffer.IsLocked(), TEXT("The DrawBuffer is already locked. Make sure to call ReleaseDrawBuffer to release the DrawBuffer"))
216 Вызывает DrawBuffer.Lock()
219 Вызывает DrawBuffer.ClearBuffer()
221 Возвращает DrawBuffer
```

<a id="sym-966810"></a>

## FSlateD3DRenderer::ReleaseDrawBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 224 · function

```
void FSlateD3DRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

AST · строки 224–228

```
226 Вызывает ensureMsgf(&DrawBuffer == &InWindowDrawBuffer, TEXT("It release a DrawBuffer that is not a member of the SlateD3DRenderer"))
227 Вызывает InWindowDrawBuffer.Unlock()
```

<a id="sym-966811"></a>

## FSlateD3DRenderer::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 230 · function

```
void FSlateD3DRenderer::LoadStyleResources(const ISlateStyle & Style)
```

AST · строки 230–236

```
232 Если ( TextureManager.IsValid() )
234   Вызывает TextureManager->LoadStyleResources( Style )
```

<a id="sym-966812"></a>

## FSlateD3DRenderer::CreateUpdatableTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 238 · function

```
FSlateUpdatableTexture * FSlateD3DRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

AST · строки 238–243

```
240 Объявляет — FSlateD3DTexture* NewTexture = new FSlateD3DTexture(Width, Height);
241 Вызывает NewTexture->Init(DXGI_FORMAT_B8G8R8A8_UNORM, NULL, true, true)
242 Возвращает NewTexture
```

<a id="sym-966813"></a>

## FSlateD3DRenderer::CreateSharedHandleTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 245 · function

```
FSlateUpdatableTexture * FSlateD3DRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

AST · строки 245–250

```
247 Объявляет — FSlateD3DTexture* NewTexture = new FSlateD3DTexture();
248 Вызывает NewTexture->Init(SharedHandle)
249 Возвращает NewTexture
```

<a id="sym-966814"></a>

## FSlateD3DRenderer::ReleaseUpdatableTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 253 · function

```
void FSlateD3DRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

Передаёт управление Texture->Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Texture->Cleanup()
```

<a id="sym-966815"></a>

## FSlateD3DRenderer::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 258 · function

```
ISlateAtlasProvider * FSlateD3DRenderer::GetTextureAtlasProvider()
```

AST · строки 258–266

```
260 Если ( TextureManager.IsValid() )
262   Возвращает TextureManager->GetTextureAtlasProvider()
265 Возвращает nullptr
```

<a id="sym-966816"></a>

## FSlateD3DRenderer::GetResourceCriticalSection

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 268 · function

```
FCriticalSection * FSlateD3DRenderer::GetResourceCriticalSection()
```

Применяет унарный оператор & к ResourceCriticalSection и возвращает результат.

AST · строки 268–271

```
270 Возвращает &ResourceCriticalSection
```

<a id="sym-966817"></a>

## FSlateD3DRenderer::RegisterCurrentScene_Impl

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 273 · function

```
void FSlateD3DRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

AST · строки 273–276

```
274 Пустое тело функции.
```

<a id="sym-966818"></a>

## FSlateD3DRenderer::GetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 278 · function

```
int32 FSlateD3DRenderer::GetCurrentSceneIndex() const
```

AST · строки 278–282

```
281 Возвращает -1
```

<a id="sym-966819"></a>

## FSlateD3DRenderer::SetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 284 · function

```
void FSlateD3DRenderer::SetCurrentSceneIndex(int32 InIndex)
```

AST · строки 284–287

```
285 Пустое тело функции.
```

<a id="sym-966820"></a>

## FSlateD3DRenderer::ClearScenes

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 289 · function

```
void FSlateD3DRenderer::ClearScenes()
```

AST · строки 289–292

```
290 Пустое тело функции.
```

<a id="sym-966821"></a>

## FSlateD3DRenderer::Private_CreateViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 295 · function

```
void FSlateD3DRenderer::Private_CreateViewport(TSharedRef<SWindow> InWindow,const FVector2D & WindowSize)
```

AST · строки 295–389

```
297 Объявляет — TSharedRef< FGenericWindow > NativeWindow = InWindow->GetNativeWindow().ToSharedRef();
299 Объявляет — bool bFullscreen = IsViewportFullscreen( *InWindow );
300 Объявляет — bool bWindowed = true;
302 Объявляет — DXGI_SWAP_CHAIN_DESC SwapChainDesc;
303 Вызывает FMemory::Memzero(&SwapChainDesc, sizeof(SwapChainDesc) )
304 Записывает в SwapChainDesc.BufferCount значение 1
305 Записывает в SwapChainDesc.BufferDesc.Width значение FMath::TruncToInt(WindowSize.X)
306 Записывает в SwapChainDesc.BufferDesc.Height значение FMath::TruncToInt(WindowSize.Y)
307 Записывает в SwapChainDesc.BufferDesc.Format значение DXGI_FORMAT_B8G8R8A8_UNORM
308 Записывает в SwapChainDesc.BufferDesc.RefreshRate.Numerator значение 0
309 Записывает в SwapChainDesc.BufferDesc.RefreshRate.Denominator значение 1
310 Записывает в SwapChainDesc.BufferUsage значение DXGI_USAGE_RENDER_TARGET_OUTPUT
311 Записывает в SwapChainDesc.OutputWindow значение (HWND)NativeWindow->GetOSWindowHandle()
312 Записывает в SwapChainDesc.SampleDesc.Count значение 1
313 Записывает в SwapChainDesc.SampleDesc.Quality значение 0
314 Записывает в SwapChainDesc.Windowed значение bWindowed
315 Записывает в SwapChainDesc.SwapEffect значение DXGI_SWAP_EFFECT_DISCARD
316 Записывает в SwapChainDesc.Flags значение DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH
318 Объявляет — TRefCountPtr<IDXGIDevice1> DXGIDevice;
319 Объявляет — HRESULT Hr = GD3DDevice->QueryInterface( __uuidof(IDXGIDevice1), (void**)DXGIDevice.GetInitReference() );
320 Если (!SUCCEEDED(Hr))
322   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_CreateViewport() - ID3D11Device::QueryInterface"), Hr)
323   Записывает в GEncounteredCriticalD3DDeviceError значение true
324   Завершает вызов без значения
327 Объявляет — TRefCountPtr<IDXGIAdapter1> DXGIAdapter;
328 Записывает в Hr значение DXGIDevice->GetParent(__uuidof(IDXGIAdapter1), (void **)DXGIAdapter.GetInitReference())
329 Если (!SUCCEEDED(Hr))
331   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_CreateViewport() - IDXGIDevice1::GetParent(IDXGIAdapter1)"), Hr)
332   Записывает в GEncounteredCriticalD3DDeviceError значение true
333   Завершает вызов без значения
336 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory;
337 Записывает в Hr значение DXGIAdapter->GetParent(__uuidof(IDXGIFactory1), (void **)DXGIFactory.GetInitReference())
338 Если (!SUCCEEDED(Hr))
340   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_CreateViewport() - IDXGIAdapter1::GetParent(IDXGIFactory1)"), Hr)
341   Записывает в GEncounteredCriticalD3DDeviceError значение true
342   Завершает вызов без значения
345 Объявляет — FSlateD3DViewport Viewport;
347 Записывает в Hr значение DXGIFactory->CreateSwapChain(DXGIDevice.GetReference(), &SwapChainDesc, Viewport.D3DSwapChain.GetInitReference())
348 Если (!SUCCEEDED(Hr))
350   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_CreateViewport() - IDXGIFactory1::CreateSwapChain"), Hr)
351   Записывает в GEncounteredCriticalD3DDeviceError значение true
352   Завершает вызов без значения
355 Записывает в Hr значение DXGIFactory->MakeWindowAssociation((HWND)NativeWindow->GetOSWindowHandle(), DXGI_MWA_NO_ALT_ENTER)
356 Если (!SUCCEEDED(Hr))
358   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_CreateViewport() - IDXGIFactory1::MakeWindowAssociation"), Hr)
359   Записывает в GEncounteredCriticalD3DDeviceError значение true
360   Завершает вызов без значения
363 Объявляет — uint32 Width = FMath::TruncToInt(WindowSize.X);
364 Объявляет — uint32 Height = FMath::TruncToInt(WindowSize.Y);
366 Записывает в Viewport.ViewportInfo.MaxDepth значение 1.0f
367 Записывает в Viewport.ViewportInfo.MinDepth значение 0.0f
368 Записывает в Viewport.ViewportInfo.Width значение Width
369 Записывает в Viewport.ViewportInfo.Height значение Height
370 Записывает в Viewport.ViewportInfo.TopLeftX значение 0
371 Записывает в Viewport.ViewportInfo.TopLeftY значение 0
373 Вызывает CreateBackBufferResources(Viewport.D3DSwapChain, Viewport.BackBufferTexture, Viewport.RenderTargetView)
375 Если (Width > 0 && Height > 0)
377   Записывает в Viewport.ProjectionMatrix значение CreateProjectionMatrixD3D(Width, Height)
379 Иначе
381   Вызывает Viewport.ProjectionMatrix.SetIdentity()
384 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
385   Вызывает ensure(!Viewport.ProjectionMatrix.ContainsNaN())
388 Вызывает WindowToViewportMap.Add(&InWindow.Get(), Viewport)
```

<a id="sym-966822"></a>

## FSlateD3DRenderer::RequestResize

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 391 · function

```
void FSlateD3DRenderer::RequestResize(const TSharedPtr<SWindow> & InWindow,uint32 NewSizeX,uint32 NewSizeY)
```

AST · строки 391–395

```
393 Объявляет — const bool bFullscreen = IsViewportFullscreen( *InWindow );
394 Вызывает Private_ResizeViewport( InWindow.ToSharedRef(), NewSizeX, NewSizeY, bFullscreen )
```

<a id="sym-966823"></a>

## FSlateD3DRenderer::UpdateFullscreenState

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 397 · function

```
void FSlateD3DRenderer::UpdateFullscreenState(const TSharedRef<SWindow> InWindow,uint32 OverrideResX,uint32 OverrideResY)
```

AST · строки 397–400

```
398 Пустое тело функции.
```

<a id="sym-966824"></a>

## FSlateD3DRenderer::ReleaseDynamicResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 402 · function

```
void FSlateD3DRenderer::ReleaseDynamicResource(const FSlateBrush & Brush)
```

AST · строки 402–408

```
404 Если (TextureManager.IsValid())
406   Вызывает TextureManager->ReleaseDynamicTextureResource( Brush )
```

<a id="sym-966825"></a>

## FSlateD3DRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 410 · function

```
bool FSlateD3DRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

AST · строки 410–420

```
412 Объявляет — FSlateShaderResourceProxy* Result = nullptr;
414 Если (TextureManager.IsValid())
416   Записывает в Result значение TextureManager->CreateDynamicTextureResource(ResourceName, Width, Height, Bytes)
419 Возвращает Result != nullptr
```

<a id="sym-966826"></a>

## FSlateD3DRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 422 · function

```
bool FSlateD3DRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

AST · строки 422–425

```
424 Возвращает GenerateDynamicImageResource(ResourceName, TextureData->GetWidth(), TextureData->GetHeight(), TextureData->GetRawBytes())
```

<a id="sym-966827"></a>

## FSlateD3DRenderer::GetResourceHandle

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 427 · function

```
FSlateResourceHandle FSlateD3DRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

AST · строки 427–435

```
429 Если (!TextureManager.IsValid())
431   Возвращает FSlateResourceHandle()
434 Возвращает TextureManager->GetResourceHandle(Brush, LocalSize, DrawScale)
```

<a id="sym-966828"></a>

## FSlateD3DRenderer::RemoveDynamicBrushResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 437 · function

```
void FSlateD3DRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

Передаёт управление DynamicBrushesToRemove.Add с аргументами  BrushToRemove . Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает DynamicBrushesToRemove.Add( BrushToRemove )
```

<a id="sym-966829"></a>

## FSlateD3DRenderer::Private_ResizeViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 442 · function

```
void FSlateD3DRenderer::Private_ResizeViewport(const TSharedRef<SWindow> InWindow,uint32 Width,uint32 Height,bool bFullscreen)
```

AST · строки 442–490

```
444 Объявляет — FSlateD3DViewport* Viewport = WindowToViewportMap.Find( &InWindow.Get() );
446 Если ( Viewport && ( Width != Viewport->ViewportInfo.Width || Height != Viewport->ViewportInfo.Height || bFullscreen != Viewport->bFullscreen ) )
448   Вызывает GD3DDeviceContext->OMSetRenderTargets(0,NULL,NULL)
450   Вызывает Viewport->BackBufferTexture.SafeRelease()
451   Вызывает Viewport->RenderTargetView.SafeRelease()
452   Вызывает Viewport->DepthStencilView.SafeRelease()
454   Записывает в Viewport->ViewportInfo.Width значение Width
455   Записывает в Viewport->ViewportInfo.Height значение Height
456   Записывает в Viewport->bFullscreen значение bFullscreen
458   Если (Width > 0 && Height > 0)
460     Записывает в Viewport->ProjectionMatrix значение CreateProjectionMatrixD3D( Width, Height )
462   Иначе
464     Вызывает Viewport->ProjectionMatrix.SetIdentity()
467   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
468     Вызывает ensure(!Viewport->ProjectionMatrix.ContainsNaN())
471   Объявляет — DXGI_SWAP_CHAIN_DESC Desc;
472   Объявляет — HRESULT Hr = Viewport->D3DSwapChain->GetDesc( &Desc );
473   Если (FAILED(Hr))
475     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_ResizeViewport() - FSlateD3DViewport::IDXGISwapChain::GetDesc"), Hr)
476     Записывает в GEncounteredCriticalD3DDeviceError значение true
477     Завершает вызов без значения
480   Записывает в Hr значение Viewport->D3DSwapChain->ResizeBuffers(Desc.BufferCount, Viewport->ViewportInfo.Width, Viewport->ViewportInfo.Height, Desc.BufferDesc.Format, Desc.Flags)
481   Если (FAILED(Hr))
483     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::Private_ResizeViewport() - FSlateD3DViewport::IDXGISwapChain::ResizeBuffers"), Hr)
484     Записывает в GEncounteredCriticalD3DDeviceError значение true
485     Завершает вызов без значения
488   Вызывает CreateBackBufferResources(Viewport->D3DSwapChain, Viewport->BackBufferTexture, Viewport->RenderTargetView)
```

<a id="sym-966830"></a>

## FSlateD3DRenderer::CreateBackBufferResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 492 · function

```
void FSlateD3DRenderer::CreateBackBufferResources(TRefCountPtr<IDXGISwapChain> & InSwapChain,TRefCountPtr<ID3D11Texture2D> & OutBackBuffer,TRefCountPtr<ID3D11RenderTargetView> & OutRTV)
```

AST · строки 492–506

```
494 Вызывает InSwapChain->GetBuffer( 0, __uuidof(ID3D11Texture2D), (void**)OutBackBuffer.GetInitReference() )
496 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
497 Записывает в RTVDesc.Format значение DXGI_FORMAT_B8G8R8A8_UNORM
498 Записывает в RTVDesc.ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE2D
499 Записывает в RTVDesc.Texture2D.MipSlice значение 0
500 Объявляет — HRESULT Hr = GD3DDevice->CreateRenderTargetView( OutBackBuffer, &RTVDesc, OutRTV.GetInitReference() );
501 Если (!SUCCEEDED(Hr))
503   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::CreateBackBufferResources() - ID3D11Device::CreateRenderTargetView"), Hr)
504   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966831"></a>

## FSlateD3DRenderer::CreateViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 508 · function

```
void FSlateD3DRenderer::CreateViewport(const TSharedRef<SWindow> InWindow)
```

AST · строки 508–519

```
510 Ветка препроцессора — #if UE_BUILD_DEBUG
512   Объявляет — FSlateD3DViewport* Viewport = WindowToViewportMap.Find( &InWindow.Get() );
513   Вызывает check(!Viewport)
516 Объявляет — FVector2D WindowSize = InWindow->GetSizeInScreen();
518 Вызывает Private_CreateViewport( InWindow, WindowSize )
```

<a id="sym-966832"></a>

## FSlateD3DRenderer::CreateDepthStencilBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 521 · function

```
void FSlateD3DRenderer::CreateDepthStencilBuffer(FSlateD3DViewport & Viewport)
```

AST · строки 521–560

```
523 Объявляет — TRefCountPtr<ID3D11Texture2D> DepthStencil;
524 Объявляет — D3D11_TEXTURE2D_DESC DescDepth;
526 Записывает в DescDepth.Width значение Viewport.ViewportInfo.Width
527 Записывает в DescDepth.Height значение Viewport.ViewportInfo.Height
528 Записывает в DescDepth.MipLevels значение 1
529 Записывает в DescDepth.ArraySize значение 1
530 Записывает в DescDepth.Format значение DXGI_FORMAT_D24_UNORM_S8_UINT
531 Записывает в DescDepth.SampleDesc.Count значение 1
532 Записывает в DescDepth.SampleDesc.Quality значение 0
533 Записывает в DescDepth.Usage значение D3D11_USAGE_DEFAULT
534 Записывает в DescDepth.BindFlags значение D3D11_BIND_DEPTH_STENCIL
535 Записывает в DescDepth.CPUAccessFlags значение 0
536 Записывает в DescDepth.MiscFlags значение 0
537 Объявляет — HRESULT Hr = GD3DDevice->CreateTexture2D( &DescDepth, NULL, DepthStencil.GetInitReference() );
538 Если (SUCCEEDED(Hr))
540   Объявляет — D3D11_DEPTH_STENCIL_VIEW_DESC DescDSV;
541   Записывает в DescDSV.Format значение DXGI_FORMAT_D24_UNORM_S8_UINT
542   Записывает в DescDSV.ViewDimension значение D3D11_DSV_DIMENSION_TEXTURE2D
543   Записывает в DescDSV.Texture2D.MipSlice значение 0
544   Записывает в DescDSV.Flags значение 0
547   Записывает в Hr значение GD3DDevice->CreateDepthStencilView(DepthStencil, &DescDSV, Viewport.DepthStencilView.GetInitReference())
549   Если (!SUCCEEDED(Hr))
551     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::CreateDepthStencilBuffer() - ID3D11Device::CreateDepthStencilView"), Hr)
552     Записывает в GEncounteredCriticalD3DDeviceError значение true
555 Иначе
557   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::CreateDepthStencilBuffer() - ID3D11Device::CreateTexture2D"), Hr)
558   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966833"></a>

## FSlateD3DRenderer::HasLostDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 562 · function

```
bool FSlateD3DRenderer::HasLostDevice() const
```

AST · строки 562–565

```
564 Возвращает (bHasAttemptedInitialization && (GEncounteredCriticalD3DDeviceError || !IsValidRef(GD3DDevice) || FAILED(GD3DDevice->GetDeviceRemovedReason())))
```

<a id="sym-966834"></a>

## FSlateD3DRenderer::DrawWindows

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 567 · function

```
void FSlateD3DRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

AST · строки 567–656

```
569 Если (HasLostDevice())
571   Завершает вызов без значения
574 Объявляет — const TSharedRef<FSlateFontCache> FontCache = SlateFontServices->GetFontCache();
577 Объявляет — const TArray< TSharedRef<FSlateWindowElementList> >& WindowElementLists = InWindowDrawBuffer.GetWindowElementLists();
578 Цикл — for( int32 ListIndex = 0; ListIndex < WindowElementLists.Num(); ++ListIndex )
580   Объявляет — FSlateWindowElementList& ElementList = *WindowElementLists[ListIndex];
582   Если ( ElementList.GetRenderWindow() )
584     Если (HasLostDevice())
586       Выходит из ближайшего цикла или switch — break;
589     Объявляет — SWindow* WindowToDraw = ElementList.GetRenderWindow();
591     Вызывает TextureManager->UpdateCache()
594     Вызывает ElementBatcher->AddElements(ElementList)
597     Вызывает FontCache->UpdateCache()
600     Объявляет — FVector2D WindowSize = WindowToDraw->GetSizeInScreen();
602     Объявляет — FSlateD3DViewport* Viewport = WindowToViewportMap.Find( WindowToDraw );
603     Вызывает check(Viewport)
605     Объявляет — FSlateBatchData& BatchData = ElementList.GetBatchData();
608     Вызывает RenderingPolicy->BuildRenderingBuffers(BatchData)
611     Вызывает check(Viewport)
612     Вызывает GD3DDeviceContext->RSSetViewports(1, &Viewport->ViewportInfo )
614     Объявляет — ID3D11RenderTargetView* RTV = Viewport->RenderTargetView;
615     Объявляет — ID3D11DepthStencilView* DSV = Viewport->DepthStencilView;
617     Ветка препроцессора — #if ALPHA_BLENDED_WINDOWS
618       Если ( WindowToDraw->GetTransparencySupport() == EWindowTransparency::PerPixel )
620         Вызывает GD3DDeviceContext->ClearRenderTargetView(RTV, &FLinearColor::Transparent.R)
623     Вызывает GD3DDeviceContext->OMSetRenderTargets( 1, &RTV, NULL )
625     Если (HasLostDevice())
627       Выходит из ближайшего цикла или switch — break;
629     Иначе
631       Вызывает RenderingPolicy->DrawElements(ViewMatrix * Viewport->ProjectionMatrix, BatchData.GetFirstRenderBatchIndex(), BatchData.GetRenderBatches())
634     Вызывает GD3DDeviceContext->OMSetRenderTargets(0, NULL, NULL)
636     Объявляет — const bool bUseVSync = false;
637     Объявляет — HRESULT Hr = Viewport->D3DSwapChain->Present( bUseVSync ? 1 : 0, 0);
638     Если (FAILED(Hr))
640       Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DRenderer::DrawWindows() - IDXGISwapChain::Viewport->D3DSwapChain->Present( bUseVSync ? 1 : 0, 0)"), Hr)
641       Записывает в GEncounteredCriticalD3DDeviceError значение true
642       Выходит из ближайшего цикла или switch — break;
646     Вызывает ElementBatcher->ResetBatches()
651 Вызывает FontCache->ConditionalFlushCache()
652 Вызывает TextureManager->ConditionalFlushCache()
655 Вызывает DynamicBrushesToRemove.Empty()
```

<a id="sym-966835"></a>

## FSlateD3DRenderer::OnWindowDestroyed

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.cpp, строка 658 · function

```
void FSlateD3DRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 658–661

```
660 Вызывает WindowToViewportMap.Remove(&InWindow.Get())
```

<a id="sym-966836"></a>

## FSlateD3DViewport::FSlateD3DViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 24 · function

```
FSlateD3DViewport::FSlateD3DViewport()
```

AST · строки 24–28

```
25 Инициализирует — : bFullscreen( false )
26 Пустое тело функции.
```

<a id="sym-966837"></a>

## FSlateD3DViewport::~FSlateD3DViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 30 · function

```
FSlateD3DViewport::~FSlateD3DViewport()
```

AST · строки 30–36

```
32 Вызывает BackBufferTexture.SafeRelease()
33 Вызывает RenderTargetView.SafeRelease()
34 Вызывает DepthStencilView.SafeRelease()
35 Вызывает D3DSwapChain.SafeRelease()
```

<a id="sym-966838"></a>

## LogSlateD3DRendererFailure

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 44 · prototype

```
void LogSlateD3DRendererFailure(const FString & Description,HRESULT Hr)
```

[Разбор связанной реализации](symbols-0967.md#sym-966798)

<a id="sym-966839"></a>

## FSlateD3DRenderer::FSlateD3DRenderer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 49 · prototype

```
FSlateD3DRenderer::FSlateD3DRenderer(const ISlateStyle & InStyle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966804)

<a id="sym-966840"></a>

## FSlateD3DRenderer::~FSlateD3DRenderer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 50 · prototype

```
FSlateD3DRenderer::~FSlateD3DRenderer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966805)

<a id="sym-966841"></a>

## FSlateD3DRenderer::Initialize

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 53 · prototype

```
bool FSlateD3DRenderer::Initialize()
```

[Разбор связанной реализации](symbols-0967.md#sym-966806)

Комментарий исходника

```
FSlateRenderer Interface
```

<a id="sym-966842"></a>

## FSlateD3DRenderer::Destroy

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 54 · prototype

```
void FSlateD3DRenderer::Destroy()
```

[Разбор связанной реализации](symbols-0967.md#sym-966807)

<a id="sym-966843"></a>

## FSlateD3DRenderer::AcquireDrawBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 55 · prototype

```
FSlateDrawBuffer & FSlateD3DRenderer::AcquireDrawBuffer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966809)

<a id="sym-966844"></a>

## FSlateD3DRenderer::ReleaseDrawBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 56 · prototype

```
void FSlateD3DRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-0967.md#sym-966810)

<a id="sym-966845"></a>

## FSlateD3DRenderer::DrawWindows

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 57 · prototype

```
void FSlateD3DRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-0967.md#sym-966834)

<a id="sym-966846"></a>

## FSlateD3DRenderer::OnWindowDestroyed

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 58 · prototype

```
void FSlateD3DRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0967.md#sym-966835)

<a id="sym-966847"></a>

## FSlateD3DRenderer::CreateViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 59 · prototype

```
void FSlateD3DRenderer::CreateViewport(const TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-0967.md#sym-966831)

<a id="sym-966848"></a>

## FSlateD3DRenderer::RequestResize

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 60 · prototype

```
void FSlateD3DRenderer::RequestResize(const TSharedPtr<SWindow> & InWindow,uint32 NewSizeX,uint32 NewSizeY)
```

[Разбор связанной реализации](symbols-0967.md#sym-966822)

<a id="sym-966849"></a>

## FSlateD3DRenderer::UpdateFullscreenState

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 61 · prototype

```
void FSlateD3DRenderer::UpdateFullscreenState(const TSharedRef<SWindow> InWindow,uint32 OverrideResX,uint32 OverrideResY)
```

[Разбор связанной реализации](symbols-0967.md#sym-966823)

<a id="sym-966850"></a>

## FSlateD3DRenderer::SetSystemResolution

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 62 · function

```
void FSlateD3DRenderer::SetSystemResolution(uint32 Width,uint32 Height)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-966851"></a>

## FSlateD3DRenderer::RestoreSystemResolution

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 63 · function

```
void FSlateD3DRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-966852"></a>

## FSlateD3DRenderer::ReleaseDynamicResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 64 · prototype

```
void FSlateD3DRenderer::ReleaseDynamicResource(const FSlateBrush & Brush)
```

[Разбор связанной реализации](symbols-0967.md#sym-966824)

<a id="sym-966853"></a>

## FSlateD3DRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 65 · prototype

```
bool FSlateD3DRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0967.md#sym-966825)

<a id="sym-966854"></a>

## FSlateD3DRenderer::GenerateDynamicImageResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 66 · prototype

```
bool FSlateD3DRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966826)

<a id="sym-966855"></a>

## FSlateD3DRenderer::GetResourceHandle

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 67 · prototype

```
FSlateResourceHandle FSlateD3DRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-0967.md#sym-966827)

<a id="sym-966856"></a>

## FSlateD3DRenderer::RemoveDynamicBrushResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 68 · prototype

```
void FSlateD3DRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

[Разбор связанной реализации](symbols-0967.md#sym-966828)

<a id="sym-966857"></a>

## FSlateD3DRenderer::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 69 · prototype

```
void FSlateD3DRenderer::LoadStyleResources(const ISlateStyle & Style)
```

[Разбор связанной реализации](symbols-0967.md#sym-966811)

<a id="sym-966858"></a>

## FSlateD3DRenderer::CreateUpdatableTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 70 · prototype

```
FSlateUpdatableTexture * FSlateD3DRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-0967.md#sym-966812)

<a id="sym-966859"></a>

## FSlateD3DRenderer::CreateSharedHandleTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 71 · prototype

```
FSlateUpdatableTexture * FSlateD3DRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966813)

<a id="sym-966860"></a>

## FSlateD3DRenderer::ReleaseUpdatableTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 72 · prototype

```
void FSlateD3DRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

[Разбор связанной реализации](symbols-0967.md#sym-966814)

<a id="sym-966861"></a>

## FSlateD3DRenderer::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 73 · prototype

```
ISlateAtlasProvider * FSlateD3DRenderer::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-0967.md#sym-966815)

<a id="sym-966862"></a>

## FSlateD3DRenderer::GetResourceCriticalSection

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 74 · prototype

```
FCriticalSection * FSlateD3DRenderer::GetResourceCriticalSection()
```

[Разбор связанной реализации](symbols-0967.md#sym-966816)

<a id="sym-966863"></a>

## FSlateD3DRenderer::GetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 75 · prototype

```
int32 FSlateD3DRenderer::GetCurrentSceneIndex() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966818)

<a id="sym-966864"></a>

## FSlateD3DRenderer::SetCurrentSceneIndex

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 76 · prototype

```
void FSlateD3DRenderer::SetCurrentSceneIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0967.md#sym-966819)

<a id="sym-966865"></a>

## FSlateD3DRenderer::ClearScenes

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 77 · prototype

```
void FSlateD3DRenderer::ClearScenes()
```

[Разбор связанной реализации](symbols-0967.md#sym-966820)

<a id="sym-966866"></a>

## FSlateD3DRenderer::RegisterCurrentScene_Impl

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 80 · prototype

```
void FSlateD3DRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0967.md#sym-966817)

<a id="sym-966867"></a>

## FSlateD3DRenderer::CreateDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 84 · prototype

```
bool FSlateD3DRenderer::CreateDevice()
```

[Разбор связанной реализации](symbols-0967.md#sym-966808)

<a id="sym-966868"></a>

## FSlateD3DRenderer::CreateDepthStencilBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 85 · prototype

```
void FSlateD3DRenderer::CreateDepthStencilBuffer(FSlateD3DViewport & Viewport)
```

[Разбор связанной реализации](symbols-0967.md#sym-966832)

<a id="sym-966869"></a>

## FSlateD3DRenderer::HasLostDevice

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 87 · prototype

```
bool FSlateD3DRenderer::HasLostDevice() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966833)

<a id="sym-966870"></a>

## FSlateD3DRenderer::Private_CreateViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 90 · prototype

```
void FSlateD3DRenderer::Private_CreateViewport(TSharedRef<SWindow> InWindow,const FVector2D & WindowSize)
```

[Разбор связанной реализации](symbols-0967.md#sym-966821)

<a id="sym-966871"></a>

## FSlateD3DRenderer::Private_ResizeViewport

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 91 · prototype

```
void FSlateD3DRenderer::Private_ResizeViewport(const TSharedRef<SWindow> InWindow,uint32 Width,uint32 Height,bool bFullscreen)
```

[Разбор связанной реализации](symbols-0967.md#sym-966829)

<a id="sym-966872"></a>

## FSlateD3DRenderer::CreateBackBufferResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderer.h, строка 92 · prototype

```
void FSlateD3DRenderer::CreateBackBufferResources(TRefCountPtr<IDXGISwapChain> & InSwapChain,TRefCountPtr<ID3D11Texture2D> & OutBackBuffer,TRefCountPtr<ID3D11RenderTargetView> & OutRTV)
```

[Разбор связанной реализации](symbols-0967.md#sym-966830)

<a id="sym-966873"></a>

## GetD3D11PrimitiveType

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 14 · function

```
D3D11_PRIMITIVE_TOPOLOGY GetD3D11PrimitiveType(ESlateDrawPrimitive SlateType)
```

AST · строки 14–25

```
16 Выбор ветви — switch( SlateType )
18   Ветка ESlateDrawPrimitive::LineList
19     Возвращает D3D11_PRIMITIVE_TOPOLOGY_LINELIST
20   Ветка ESlateDrawPrimitive::TriangleList
21   Ветка default
22     Возвращает D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST
```

<a id="sym-966874"></a>

## FSlateD3D11RenderingPolicy::FSlateD3D11RenderingPolicy

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 27 · function

```
FSlateD3D11RenderingPolicy::FSlateD3D11RenderingPolicy(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateD3DTextureManager> InTexureManager)
```

AST · строки 27–32

```
28 Инициализирует — : FSlateRenderingPolicy( InSlateFontServices, PixelCenterOffsetD3D11 ) , TextureManager( InTexureManager )
31 Вызывает InitResources()
```

<a id="sym-966875"></a>

## FSlateD3D11RenderingPolicy::~FSlateD3D11RenderingPolicy

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 34 · function

```
FSlateD3D11RenderingPolicy::~FSlateD3D11RenderingPolicy()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает ReleaseResources()
```

<a id="sym-966876"></a>

## FSlateD3D11RenderingPolicy::InitResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 39 · function

```
void FSlateD3D11RenderingPolicy::InitResources()
```

AST · строки 39–188

```
41 Записывает в VertexShader значение nullptr
42 Записывает в PixelShader значение nullptr
44 Объявляет — D3D11_SAMPLER_DESC SamplerDesc;
45 Вызывает FMemory::Memzero( &SamplerDesc, sizeof(D3D11_SAMPLER_DESC) )
46 Записывает в SamplerDesc.Filter значение D3D11_FILTER_MIN_MAG_MIP_POINT
47 Записывает в SamplerDesc.AddressU значение D3D11_TEXTURE_ADDRESS_WRAP
48 Записывает в SamplerDesc.AddressV значение D3D11_TEXTURE_ADDRESS_WRAP
49 Записывает в SamplerDesc.AddressW значение D3D11_TEXTURE_ADDRESS_WRAP
50 Записывает в SamplerDesc.MaxAnisotropy значение 1
51 Записывает в SamplerDesc.ComparisonFunc значение D3D11_COMPARISON_NEVER
52 Записывает в SamplerDesc.MaxLOD значение D3D11_FLOAT32_MAX
53 Записывает в SamplerDesc.MinLOD значение 0
55 Объявляет — HRESULT Hr = GD3DDevice->CreateSamplerState( &SamplerDesc, PointSamplerState_Wrap.GetInitReference() );
56 Если (FAILED(Hr))
58   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateSamplerState"), Hr)
59   Записывает в GEncounteredCriticalD3DDeviceError значение true
60   Завершает вызов без значения
63 Записывает в SamplerDesc.Filter значение D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT
64 Записывает в Hr значение GD3DDevice->CreateSamplerState( &SamplerDesc, BilinearSamplerState_Wrap.GetInitReference() )
65 Если (FAILED(Hr))
67   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateSamplerState(BilinearSamplerState_Wrap)"), Hr)
68   Записывает в GEncounteredCriticalD3DDeviceError значение true
69   Завершает вызов без значения
72 Записывает в SamplerDesc.AddressU значение D3D11_TEXTURE_ADDRESS_CLAMP
73 Записывает в SamplerDesc.AddressV значение D3D11_TEXTURE_ADDRESS_CLAMP
74 Записывает в SamplerDesc.AddressW значение D3D11_TEXTURE_ADDRESS_CLAMP
76 Записывает в Hr значение GD3DDevice->CreateSamplerState( &SamplerDesc, BilinearSamplerState_Clamp.GetInitReference() )
77 Если (FAILED(Hr))
79   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateSamplerState(BilinearSamplerState_Clamp)"), Hr)
80   Записывает в GEncounteredCriticalD3DDeviceError значение true
81   Завершает вызов без значения
84 Записывает в SamplerDesc.Filter значение D3D11_FILTER_MIN_MAG_MIP_POINT
85 Записывает в Hr значение GD3DDevice->CreateSamplerState( &SamplerDesc, PointSamplerState_Clamp.GetInitReference() )
86 Если (FAILED(Hr))
88   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateSamplerState(PointSamplerState_Clamp)"), Hr)
89   Записывает в GEncounteredCriticalD3DDeviceError значение true
90   Завершает вызов без значения
93 Записывает в WhiteTexture значение TextureManager->CreateColorTexture( TEXT("DefaultWhite"), FColor::White )->Resource
95 Вызывает VertexBuffer.CreateBuffer( sizeof(FSlateVertex) )
96 Вызывает IndexBuffer.CreateBuffer()
98 Записывает в VertexShader значение new FSlateDefaultVS
99 Записывает в PixelShader значение new FSlateDefaultPS
101 Объявляет — D3D11_BLEND_DESC BlendDesc;
102 Записывает в BlendDesc.AlphaToCoverageEnable значение false
103 Записывает в BlendDesc.IndependentBlendEnable значение false
104 Записывает в BlendDesc.RenderTarget[0].BlendEnable значение true
105 Записывает в BlendDesc.RenderTarget[0].SrcBlend значение D3D11_BLEND_SRC_ALPHA
106 Записывает в BlendDesc.RenderTarget[0].DestBlend значение D3D11_BLEND_INV_SRC_ALPHA
107 Записывает в BlendDesc.RenderTarget[0].BlendOp значение D3D11_BLEND_OP_ADD
108 Записывает в BlendDesc.RenderTarget[0].SrcBlendAlpha значение D3D11_BLEND_ONE
109 Записывает в BlendDesc.RenderTarget[0].DestBlendAlpha значение D3D11_BLEND_INV_SRC_ALPHA
110 Записывает в BlendDesc.RenderTarget[0].BlendOpAlpha значение D3D11_BLEND_OP_ADD
111 Записывает в BlendDesc.RenderTarget[0].RenderTargetWriteMask значение D3D11_COLOR_WRITE_ENABLE_ALL
113 Записывает в Hr значение GD3DDevice->CreateBlendState( &BlendDesc, AlphaBlendState.GetInitReference() )
114 Если (FAILED(Hr))
116   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateBlendState( &BlendDesc, AlphaBlendState.GetInitReference() )"), Hr)
117   Записывает в GEncounteredCriticalD3DDeviceError значение true
118   Завершает вызов без значения
121 Записывает в BlendDesc.RenderTarget[0].BlendEnable значение false
122 Записывает в Hr значение GD3DDevice->CreateBlendState( &BlendDesc, NoBlendState.GetInitReference() )
123 Если (FAILED(Hr))
125   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateBlendState( &BlendDesc, NoBlendState.GetInitReference() )"), Hr)
126   Записывает в GEncounteredCriticalD3DDeviceError значение true
127   Завершает вызов без значения
130 Объявляет — D3D11_RASTERIZER_DESC RasterDesc;
131 Записывает в RasterDesc.CullMode значение D3D11_CULL_NONE
132 Записывает в RasterDesc.FillMode значение D3D11_FILL_SOLID
133 Записывает в RasterDesc.FrontCounterClockwise значение true
134 Записывает в RasterDesc.DepthBias значение 0
135 Записывает в RasterDesc.DepthBiasClamp значение 0
136 Записывает в RasterDesc.SlopeScaledDepthBias значение 0
137 Записывает в RasterDesc.ScissorEnable значение false
138 Записывает в RasterDesc.MultisampleEnable значение false
139 Записывает в RasterDesc.AntialiasedLineEnable значение false
141 Записывает в Hr значение GD3DDevice->CreateRasterizerState( &RasterDesc, NormalRasterState.GetInitReference() )
142 Если (FAILED(Hr))
144   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateRasterizerState( &RasterDesc, NormalRasterState.GetInitReference() )"), Hr)
145   Записывает в GEncounteredCriticalD3DDeviceError значение true
146   Завершает вызов без значения
149 Записывает в RasterDesc.ScissorEnable значение true
150 Записывает в Hr значение GD3DDevice->CreateRasterizerState( &RasterDesc, ScissorRasterState.GetInitReference() )
151 Если (FAILED(Hr))
153   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateRasterizerState( &RasterDesc, ScissorRasterState.GetInitReference())"), Hr)
154   Записывает в GEncounteredCriticalD3DDeviceError значение true
155   Завершает вызов без значения
158 Записывает в RasterDesc.AntialiasedLineEnable значение false
159 Записывает в RasterDesc.ScissorEnable значение false
160 Записывает в RasterDesc.FillMode значение D3D11_FILL_WIREFRAME
161 Записывает в Hr значение GD3DDevice->CreateRasterizerState( &RasterDesc, WireframeRasterState.GetInitReference() )
162 Если (FAILED(Hr))
164   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateRasterizerState( &RasterDesc, WireframeRasterState.GetInitReference() )"), Hr)
165   Записывает в GEncounteredCriticalD3DDeviceError значение true
166   Завершает вызов без значения
169 Объявляет — D3D11_DEPTH_STENCIL_DESC DSDesc;
172 Записывает в DSDesc.DepthEnable значение false
173 Записывает в DSDesc.DepthWriteMask значение D3D11_DEPTH_WRITE_MASK_ZERO
174 Записывает в DSDesc.DepthFunc значение D3D11_COMPARISON_LESS
177 Записывает в DSDesc.StencilEnable значение false
178 Записывает в DSDesc.StencilReadMask значение 0xFF
179 Записывает в DSDesc.StencilWriteMask значение 0xFF
181 Записывает в Hr значение GD3DDevice->CreateDepthStencilState(&DSDesc, DSStateOff.GetInitReference())
182 Если (FAILED(Hr))
184   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3D11RenderingPolicy::InitResources() - ID3D11Device::CreateDepthStencilState"), Hr)
185   Записывает в GEncounteredCriticalD3DDeviceError значение true
186   Завершает вызов без значения
```

<a id="sym-966877"></a>

## FSlateD3D11RenderingPolicy::ReleaseResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 191 · function

```
void FSlateD3D11RenderingPolicy::ReleaseResources()
```

AST · строки 191–207

```
193 Вызывает VertexBuffer.DestroyBuffer()
194 Вызывает IndexBuffer.DestroyBuffer()
196 Если (VertexShader != nullptr)
198   Операция — delete VertexShader
199   Записывает в VertexShader значение nullptr
202 Если (PixelShader != nullptr)
204   Операция — delete PixelShader
205   Записывает в PixelShader значение nullptr
```

<a id="sym-966878"></a>

## FSlateD3D11RenderingPolicy::BuildRenderingBuffers

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 209 · function

```
void FSlateD3D11RenderingPolicy::BuildRenderingBuffers(FSlateBatchData & InBatchData)
```

AST · строки 209–262

```
211 Если (!VertexBuffer.GetResource().IsValid() || !IndexBuffer.GetResource().IsValid())
214   Завершает вызов без значения
217 Если ( InBatchData.GetRenderBatches().Num() > 0 )
219   Объявляет — const FSlateVertexArray& FinalVertexData = InBatchData.GetFinalVertexData();
220   Объявляет — const FSlateIndexArray& FinalIndexData = InBatchData.GetFinalIndexData();
222   Если (FinalVertexData.Num() > 0)
224     Объявляет — const uint32 NumVertices = FinalVertexData.Num();
227     Если ( NumVertices*sizeof(FSlateVertex) > VertexBuffer.GetBufferSize() )
229       Объявляет — uint32 NumBytesNeeded = NumVertices*sizeof(FSlateVertex);
230       Вызывает VertexBuffer.ResizeBuffer( NumBytesNeeded + (NumVertices / 4) * sizeof(FSlateVertex) )
234   Если (FinalIndexData.Num() > 0)
236     Объявляет — const uint32 NumIndices = FinalIndexData.Num();
239     Если ( NumIndices > IndexBuffer.GetMaxNumIndices() )
241       Вызывает IndexBuffer.ResizeBuffer( NumIndices + (NumIndices / 4) )
245   Объявляет — uint8* VerticesPtr = nullptr;
246   Объявляет — uint8* IndicesPtr = nullptr;
248   Записывает в VerticesPtr значение (uint8*)VertexBuffer.Lock(0)
249   Записывает в IndicesPtr значение (uint8*)IndexBuffer.Lock(0)
253   Вызывает FMemory::Memcpy(VerticesPtr, FinalVertexData.GetData(), FinalVertexData.Num() * sizeof(FSlateVertex))
254   Вызывает FMemory::Memcpy(IndicesPtr, FinalIndexData.GetData(), FinalIndexData.Num() * sizeof(SlateIndex))
258   Вызывает VertexBuffer.Unlock()
259   Вызывает IndexBuffer.Unlock()
```

<a id="sym-966879"></a>

## FSlateD3D11RenderingPolicy::DrawElements

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 264 · function

```
void FSlateD3D11RenderingPolicy::DrawElements(const FMatrix & ViewProjectionMatrix,int32 FirstBatchIndex,const TArray<FSlateRenderBatch> & RenderBatches)
```

AST · строки 264–409

```
266 Если (!VertexBuffer.GetResource().IsValid() || !IndexBuffer.GetResource().IsValid())
269   Завершает вызов без значения
272 Вызывает VertexShader->BindShader()
274 Объявляет — ID3D11Buffer* Buffer = VertexBuffer.GetResource();
275 Объявляет — const uint32 Stride = sizeof(FSlateVertex);
277 Ветка препроцессора — #if SLATE_USE_32BIT_INDICES
278   Операция — #define D3D_INDEX_FORMAT DXGI_FORMAT_R32_UINT
279   Ветка препроцессора — #else
280     Операция — #define D3D_INDEX_FORMAT DXGI_FORMAT_R16_UINT
284 Вызывает GD3DDeviceContext->IASetIndexBuffer( IndexBuffer.GetResource(), D3D_INDEX_FORMAT, 0 )
286 Вызывает VertexShader->SetViewProjection( ViewProjectionMatrix )
288 Вызывает PixelShader->BindShader()
290 Объявляет — const FSlateClippingState* LastClippingState = nullptr;
292 Объявляет — int32 NextRenderBatchIndex = FirstBatchIndex;
293 Цикл с условием — while(NextRenderBatchIndex != INDEX_NONE)
295   Объявляет — const FSlateRenderBatch& RenderBatch = RenderBatches[NextRenderBatchIndex];
297   Записывает в NextRenderBatchIndex значение RenderBatch.NextBatchIndex
299   Объявляет — const FSlateShaderResource* ShaderResource = RenderBatch.GetShaderResource();
301   Объявляет — const ESlateBatchDrawFlag DrawFlags = RenderBatch.GetDrawFlags();
303   Объявляет — const ESlateDrawEffect DrawEffects = RenderBatch.GetDrawEffects();
305   Объявляет — const FShaderParams& ShaderParams = RenderBatch.GetShaderParams();
307   Вызывает VertexShader->BindParameters()
309   Если ( EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::NoBlending) )
311     Вызывает GD3DDeviceContext->OMSetBlendState( NoBlendState, 0, 0xFFFFFFFF )
313   Иначе
315     Вызывает GD3DDeviceContext->OMSetBlendState( AlphaBlendState, 0, 0xFFFFFFFF )
318   Если ( EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::Wireframe) )
320     Вызывает GD3DDeviceContext->RSSetState( WireframeRasterState )
323   Если (EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::NoGamma))
325     Вызывает PixelShader->SetGammaValues(FVector2f(1.0f, 1.0f))
327   Иначе
329     Вызывает PixelShader->SetGammaValues(FVector2f(1, 1 / 2.2f))
332   Объявляет — const FSlateClippingState* ClippingState = RenderBatch.GetClippingState();
333   Если (ClippingState != LastClippingState)
335     Записывает в LastClippingState значение ClippingState
337     Если (ClippingState)
339       Объявляет — const FSlateClippingState& ClipState = *ClippingState;
340       Если (ClipState.ScissorRect.IsSet())
342         Объявляет — const FSlateClippingZone& ScissorRect = ClipState.ScissorRect.GetValue();
344         Объявляет — D3D11_RECT R;
345         Записывает в R.left значение ScissorRect.TopLeft.X
346         Записывает в R.top значение ScissorRect.TopLeft.Y
347         Записывает в R.right значение ScissorRect.BottomRight.X
348         Записывает в R.bottom значение ScissorRect.BottomRight.Y
349         Вызывает GD3DDeviceContext->RSSetScissorRects(1, &R)
350         Вызывает GD3DDeviceContext->RSSetState(ScissorRasterState)
352       Иначе
355         Вызывает GD3DDeviceContext->RSSetState(NormalRasterState)
358     Иначе
360       Вызывает GD3DDeviceContext->RSSetState(NormalRasterState)
364   Вызывает PixelShader->SetShaderType( static_cast<uint8>(RenderBatch.GetShaderType()) )
367   Вызывает GD3DDeviceContext->OMSetDepthStencilState( DSStateOff, 0x00)
369   Если (ShaderResource)
371     Объявляет — TRefCountPtr<ID3D11SamplerState> SamplerState;
372     Если ( EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::TileU) || EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::TileV) )
374       Записывает в SamplerState значение BilinearSamplerState_Wrap
376     Иначе
378       Записывает в SamplerState значение BilinearSamplerState_Clamp
381     Вызывает PixelShader->SetTexture( ((FSlateD3DTexture*)ShaderResource)->GetTypedResource(), SamplerState )
383   Иначе
385     Вызывает PixelShader->SetTexture( ((FSlateD3DTexture*)WhiteTexture)->GetTypedResource(), BilinearSamplerState_Clamp )
388   Вызывает PixelShader->SetShaderParams(ShaderParams)
389   Вызывает PixelShader->SetDrawEffects( DrawEffects )
391   Вызывает PixelShader->BindParameters()
393   Объявляет — const uint32 Offset = RenderBatch.VertexOffset * sizeof(FSlateVertex);
395   Вызывает GD3DDeviceContext->IASetPrimitiveTopology(GetD3D11PrimitiveType(RenderBatch.GetDrawPrimitiveType()))
397   Объявляет — const uint32 IndexCount = RenderBatch.GetNumIndices();
399   Вызывает check(IndexCount > 0)
401   Вызывает GD3DDeviceContext->IASetVertexBuffers(0, 1, &Buffer, &Stride, &Offset)
402   Вызывает check(RenderBatch.GetIndexOffset() + RenderBatch.GetNumIndices() <= IndexBuffer.GetMaxNumIndices())
403   Вызывает GD3DDeviceContext->DrawIndexed(IndexCount, RenderBatch.GetIndexOffset(), 0)
408 Вызывает GD3DDeviceContext->RSSetState(NormalRasterState)
```

<a id="sym-966880"></a>

## FSlateD3D11RenderingPolicy::GetResourceManager

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.cpp, строка 411 · function

```
TSharedRef<FSlateShaderResourceManager> FSlateD3D11RenderingPolicy::GetResourceManager() const
```

AST · строки 411–414

```
413 Возвращает TextureManager
```

<a id="sym-966881"></a>

## FSlateD3D11RenderingPolicy::FSlateD3D11RenderingPolicy

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 17 · prototype

```
FSlateD3D11RenderingPolicy::FSlateD3D11RenderingPolicy(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateD3DTextureManager> InTextureManager)
```

[Разбор связанной реализации](symbols-0967.md#sym-966874)

<a id="sym-966882"></a>

## FSlateD3D11RenderingPolicy::~FSlateD3D11RenderingPolicy

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 18 · prototype

```
FSlateD3D11RenderingPolicy::~FSlateD3D11RenderingPolicy()
```

[Разбор связанной реализации](symbols-0967.md#sym-966875)

<a id="sym-966883"></a>

## FSlateD3D11RenderingPolicy::BuildRenderingBuffers

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 20 · prototype

```
void FSlateD3D11RenderingPolicy::BuildRenderingBuffers(FSlateBatchData & InBatchData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966878)

<a id="sym-966884"></a>

## FSlateD3D11RenderingPolicy::DrawElements

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 21 · prototype

```
void FSlateD3D11RenderingPolicy::DrawElements(const FMatrix & ViewProjectionMatrix,int32 FirstBatchIndex,const TArray<FSlateRenderBatch> & RenderBatches)
```

[Разбор связанной реализации](symbols-0967.md#sym-966879)

<a id="sym-966885"></a>

## FSlateD3D11RenderingPolicy::GetResourceManager

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 23 · prototype

```
TSharedRef<FSlateShaderResourceManager> FSlateD3D11RenderingPolicy::GetResourceManager() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966880)

<a id="sym-966886"></a>

## FSlateD3D11RenderingPolicy::IsVertexColorInLinearSpace

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 24 · function

```
bool FSlateD3D11RenderingPolicy::IsVertexColorInLinearSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-966887"></a>

## FSlateD3D11RenderingPolicy::InitResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 27 · prototype

```
void FSlateD3D11RenderingPolicy::InitResources()
```

[Разбор связанной реализации](symbols-0967.md#sym-966876)

<a id="sym-966888"></a>

## FSlateD3D11RenderingPolicy::ReleaseResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DRenderingPolicy.h, строка 28 · prototype

```
void FSlateD3D11RenderingPolicy::ReleaseResources()
```

[Разбор связанной реализации](symbols-0967.md#sym-966877)

<a id="sym-966889"></a>

## GetCompilerModule

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 23 · function

```
HMODULE GetCompilerModule()
```

AST · строки 23–51

```
26 Объявляет — FString CompilerPath = FPaths::EngineDir();
27 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
28   Вызывает CompilerPath.Append(TEXT("Binaries/ThirdParty/Windows/DirectX/arm64/d3dcompiler_47.dll"))
29   Ветка препроцессора — #else
30     Вызывает CompilerPath.Append(TEXT("Binaries/ThirdParty/Windows/DirectX/x64/d3dcompiler_47.dll"))
32 Объявляет — static bool bHasCompiler = false;
33 Объявляет — static HMODULE CompilerDLL = 0;
35 Если (bHasCompiler == false)
37   Записывает в CompilerDLL значение LoadLibrary(*CompilerPath)
40 Если (CompilerDLL == NULL)
43   Записывает в CompilerDLL значение LoadLibrary(TEXT("d3dcompiler_47.dll"))
46 Если (CompilerDLL == NULL)
48   Вызывает LogSlateD3DRendererFailure(FString::Printf(TEXT("Critical error. Compiler DLL %s could not be found, and loading the system one failed"), *CompilerPath), E_FAIL)
50 Возвращает CompilerDLL
```

<a id="sym-966890"></a>

## GetD3DCompileFunc

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 54 · function

```
pD3DCompile GetD3DCompileFunc()
```

AST · строки 54–64

```
56 Объявляет — static HMODULE CompilerDLL = GetCompilerModule();
58 Если (CompilerDLL)
60   Возвращает (pD3DCompile)(void*)GetProcAddress(CompilerDLL, "D3DCompile")
63 Возвращает nullptr
```

<a id="sym-966891"></a>

## GetD3DReflectFunc

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 67 · function

```
pD3DReflect GetD3DReflectFunc()
```

AST · строки 67–76

```
69 Объявляет — static HMODULE CompilerDLL = GetCompilerModule();
70 Если (CompilerDLL)
72   Возвращает (pD3DReflect)(void*)GetProcAddress(CompilerDLL, "D3DReflect")
75 Возвращает nullptr
```

<a id="sym-966892"></a>

## StandaloneD3DIncluder::~StandaloneD3DIncluder

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 82 · function

```
StandaloneD3DIncluder::~StandaloneD3DIncluder()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-966893"></a>

## StandaloneD3DIncluder::STDMETHOD

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 86 · function

```
StandaloneD3DIncluder::STDMETHOD(Open)
```

AST · строки 86–102

```
88 Объявляет — FString FileName(ANSI_TO_TCHAR(pFileName));
89 Объявляет — FString IncludePath = FPaths::EngineDir();
90 Вызывает IncludePath.Append(TEXT("Shaders/StandaloneRenderer/D3D/"))
91 Вызывает IncludePath.Append(FileName)
93 Объявляет — TArray<uint8>* ShaderFilePtr = new TArray<uint8>();
94 Вызывает FFileHelper::LoadFileToArray(*ShaderFilePtr, *IncludePath)
96 Записывает в *ppData значение ShaderFilePtr->GetData()
97 Записывает в *pBytes значение ShaderFilePtr->Num()
99 Вызывает IncludeMap.Add(*ppData, ShaderFilePtr)
101 Возвращает S_OK
```

<a id="sym-966894"></a>

## StandaloneD3DIncluder::STDMETHOD

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 104 · function

```
StandaloneD3DIncluder::STDMETHOD(Close)
```

AST · строки 104–111

```
106 Объявляет — TArray<uint8>* ShaderFilePtr = IncludeMap.FindChecked(pData);
107 Вызывает IncludeMap.Remove(pData)
108 Операция — delete ShaderFilePtr
110 Возвращает S_OK
```

<a id="sym-966895"></a>

## CompileShader

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 116 · function

```
bool CompileShader(const FString & Filename,const FString & EntryPoint,const FString & ShaderModel,TRefCountPtr<ID3DBlob> & OutBlob)
```

AST · строки 116–165

```
118 Объявляет — uint32 ShaderFlags = D3DCOMPILE_ENABLE_STRICTNESS;
119 Ветка препроцессора — #if UE_BUILD_DEBUG
120   Обновляет ShaderFlags операцией |= с D3DCOMPILE_DEBUG
121   Ветка препроцессора — #else
122     Обновляет ShaderFlags операцией |= с D3DCOMPILE_OPTIMIZATION_LEVEL3
125 Объявляет — pD3DCompile D3DCompilerFunc = GetD3DCompileFunc();
126 Если (D3DCompilerFunc == nullptr)
128   Записывает в GEncounteredCriticalD3DDeviceError значение true
129   Возвращает false
132 Объявляет — StandaloneD3DIncluder Includer;
134 Объявляет — TArray<uint8> ShaderFile;
135 Если (FFileHelper::LoadFileToArray(ShaderFile, *Filename))
137   Объявляет — TRefCountPtr<ID3DBlob> ErrorBlob;
138   Объявляет — HRESULT Hr = D3DCompilerFunc(ShaderFile.GetData(), ShaderFile.Num(), NULL, NULL, &Includer, TCHAR_TO_ANSI(*EntryPoint), TCHAR_TO_ANSI(*ShaderModel), ShaderFlags, 0, OutBlob.GetInitReference(), ErrorBlob.GetInitReference());
140   Если (FAILED(Hr))
142     Вызывает LogSlateD3DRendererFailure(TEXT("SlateD3DShaders::CompileShader() - D3DCompilerFunc"), Hr)
143     Записывает в GEncounteredCriticalD3DDeviceError значение true
145     Если (ErrorBlob.GetReference())
147       Вызывает LogSlateD3DRendererFailure(ANSI_TO_TCHAR(ErrorBlob->GetBufferPointer()), Hr)
149     Иначе
151       Вызывает LogSlateD3DRendererFailure(TEXT("D3DCompilerFunc failed, no error text provided"), Hr)
154     Возвращает false
157 Иначе
159   Вызывает LogSlateD3DRendererFailure(FString::Printf(TEXT("Failed to compile shader.  %s could not be found "), *Filename), E_FAIL)
160   Записывает в GEncounteredCriticalD3DDeviceError значение true
161   Возвращает false
164 Возвращает true
```

<a id="sym-966896"></a>

## GetShaderBindings

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 167 · function

```
void GetShaderBindings(TRefCountPtr<ID3D11ShaderReflection> Reflector,FSlateD3DShaderBindings & OutBindings)
```

AST · строки 167–205

```
169 Объявляет — D3D11_SHADER_DESC ShaderDesc;
170 Вызывает Reflector->GetDesc( &ShaderDesc )
172 Цикл — for( uint32 I = 0; I < ShaderDesc.BoundResources; ++I )
174   Объявляет — D3D11_SHADER_INPUT_BIND_DESC Desc;
175   Вызывает Reflector->GetResourceBindingDesc( I, &Desc )
177   Объявляет — FSlateD3DShaderParameter* Param = FSlateShaderParameterMap::Get().Find( Desc.Name );
178   Если ( Param )
180     Если ( Desc.Type == D3D_SIT_TEXTURE )
182       Вызывает OutBindings.ResourceViews.Add( (TSlateD3DTypedShaderParameter<ID3D11ShaderResourceView>*)Param )
184     Иначе
184       Если ( Desc.Type == D3D_SIT_CBUFFER )
186         Вызывает OutBindings.ConstantBuffers.Add( (TSlateD3DTypedShaderParameter<ID3D11Buffer>*)Param )
188       Иначе
188         Если ( Desc.Type == D3D_SIT_SAMPLER )
190           Вызывает OutBindings.SamplerStates.Add( (TSlateD3DTypedShaderParameter<ID3D11SamplerState>*)Param )
192         Иначе
195           Вызывает check(0)
198   Иначе
201     Вызывает check(0)
```

<a id="sym-966897"></a>

## FSlateD3DVS::Create

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 207 · function

```
void FSlateD3DVS::Create(const FString & Filename,const FString & EntryPoint,const FString & ShaderModel,D3D11_INPUT_ELEMENT_DESC * VertexLayout,uint32 VertexLayoutCount)
```

AST · строки 207–250

```
209 Объявляет — TRefCountPtr<ID3DBlob> Blob;
210 Если (CompileShader( Filename, EntryPoint, ShaderModel, Blob))
212   Объявляет — HRESULT Hr = GD3DDevice->CreateVertexShader(Blob->GetBufferPointer(), Blob->GetBufferSize(), NULL, VertexShader.GetInitReference());
213   Если (FAILED(Hr))
215     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DVS::Create() - ID3D11Device::CreateVertexShader"), Hr)
216     Записывает в GEncounteredCriticalD3DDeviceError значение true
217     Завершает вызов без значения
220   Записывает в Hr значение GD3DDevice->CreateInputLayout(VertexLayout, VertexLayoutCount, Blob->GetBufferPointer(), Blob->GetBufferSize(), InputLayout.GetInitReference())
221   Если (FAILED(Hr))
223     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DVS::Create() - ID3D11Device::CreateInputLayout"), Hr)
224     Записывает в GEncounteredCriticalD3DDeviceError значение true
225     Завершает вызов без значения
228   Объявляет — pD3DReflect D3DReflectFunc = GetD3DReflectFunc();
229   Если (D3DReflectFunc == nullptr)
231     Записывает в GEncounteredCriticalD3DDeviceError значение true
232     Завершает вызов без значения
235   Объявляет — TRefCountPtr<ID3D11ShaderReflection> Reflector;
236   Записывает в Hr значение D3DReflectFunc(Blob->GetBufferPointer(), Blob->GetBufferSize(), IID_ID3D11ShaderReflectionForCurrentCompiler, (void**)Reflector.GetInitReference())
237   Если (FAILED(Hr))
239     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DVS::Create() - D3DReflect"), Hr)
240     Записывает в GEncounteredCriticalD3DDeviceError значение true
241     Завершает вызов без значения
244   Вызывает GetShaderBindings(Reflector, ShaderBindings)
246 Иначе
248   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966898"></a>

## FSlateD3DVS::BindShader

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 253 · function

```
void FSlateD3DVS::BindShader()
```

AST · строки 253–257

```
255 Вызывает GD3DDeviceContext->IASetInputLayout( InputLayout )
256 Вызывает GD3DDeviceContext->VSSetShader( VertexShader, NULL, 0 )
```

<a id="sym-966899"></a>

## FSlateD3DVS::BindParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 259 · function

```
void FSlateD3DVS::BindParameters()
```

AST с фрагментами · строки 259–290

```
261 Вызывает UpdateParameters()
263 Объявляет — int32 NumViews = ShaderBindings.ResourceViews.Num();
264 Если ( NumViews > 0 )
266   Объявляет — ID3D11ShaderResourceView** const Views = new ID3D11ShaderResourceView*[ NumViews ];
267   Цикл — for( int32 I = 0; I < NumViews; ++I )
269     Записывает в Views[I] значение ShaderBindings.ResourceViews[I]->GetParameter().GetReference()
272   Вызывает GD3DDeviceContext->VSSetShaderResources(0, NumViews, Views)
274   Операция — delete[] Views
277 Если ( ShaderBindings.ConstantBuffers.Num() > 0 )
279   Объявляет — const uint32 BufferCount = ShaderBindings.ConstantBuffers.Num();
280   Объявляет — ID3D11Buffer** const ConstantBuffers = new ID3D11Buffer*[ BufferCount ];
281   Цикл — for( uint32 I = 0; I < BufferCount; ++I )
283     Записывает в ConstantBuffers[I] значение ShaderBindings.ConstantBuffers[I]->GetParameter().GetReference()
286   Вызывает GD3DDeviceContext->VSSetConstantBuffers(0, ShaderBindings.ConstantBuffers.Num(), ConstantBuffers)
288   Операция — delete[] ConstantBuffers
```

<a id="sym-966900"></a>

## FSlateD3DPS::Create

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 292 · function

```
void FSlateD3DPS::Create(const FString & Filename,const FString & EntryPoint,const FString & ShaderModel)
```

AST · строки 292–327

```
294 Объявляет — TRefCountPtr<ID3DBlob> Blob;
295 Если (CompileShader( Filename, EntryPoint, ShaderModel, Blob))
297   Объявляет — HRESULT Hr = GD3DDevice->CreatePixelShader(Blob->GetBufferPointer(), Blob->GetBufferSize(), NULL, PixelShader.GetInitReference());
298   Если (FAILED(Hr))
300     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DPS::Create() - ID3D11Device::CreatePixelShader"), Hr)
301     Записывает в GEncounteredCriticalD3DDeviceError значение true
302     Завершает вызов без значения
305   Объявляет — pD3DReflect D3DReflectFunc = GetD3DReflectFunc();
306   Если (D3DReflectFunc == nullptr)
308     Записывает в GEncounteredCriticalD3DDeviceError значение true
309     Завершает вызов без значения
312   Объявляет — TRefCountPtr<ID3D11ShaderReflection> Reflector;
313   Записывает в Hr значение D3DReflectFunc(Blob->GetBufferPointer(), Blob->GetBufferSize(), IID_ID3D11ShaderReflectionForCurrentCompiler, (void**)Reflector.GetInitReference())
314   Если (FAILED(Hr))
316     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DPS::Create() - D3DReflect"), Hr)
317     Записывает в GEncounteredCriticalD3DDeviceError значение true
318     Завершает вызов без значения
321   Вызывает GetShaderBindings(Reflector, ShaderBindings)
323 Иначе
325   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966901"></a>

## FSlateD3DPS::BindShader

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 330 · function

```
void FSlateD3DPS::BindShader()
```

Передаёт управление GD3DDeviceContext->PSSetShader с аргументами  PixelShader, NULL, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает GD3DDeviceContext->PSSetShader( PixelShader, NULL, 0 )
```

<a id="sym-966902"></a>

## FSlateD3DPS::BindParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 335 · function

```
void FSlateD3DPS::BindParameters()
```

AST с фрагментами · строки 335–382

```
337 Вызывает UpdateParameters()
339 Объявляет — int32 NumViews = ShaderBindings.ResourceViews.Num();
341 Если ( NumViews )
343   Объявляет — ID3D11ShaderResourceView** const Views = new ID3D11ShaderResourceView*[ NumViews ];
344   Цикл — for( int32 I = 0; I < NumViews; ++I )
346     Записывает в Views[I] значение ShaderBindings.ResourceViews[I]->GetParameter().GetReference()
349   Вызывает GD3DDeviceContext->PSSetShaderResources(0, NumViews, Views)
351   Операция — delete[] Views
354 Объявляет — int32 NumBuffers = ShaderBindings.ConstantBuffers.Num();
356 Если ( NumBuffers )
358   Объявляет — ID3D11Buffer** const ConstantBuffers = new ID3D11Buffer*[ NumBuffers ];
359   Цикл — for( int32 I = 0; I < NumBuffers; ++I )
361     Записывает в ConstantBuffers[I] значение ShaderBindings.ConstantBuffers[I]->GetParameter().GetReference()
364   Вызывает GD3DDeviceContext->PSSetConstantBuffers(0, NumBuffers, ConstantBuffers)
366   Операция — delete[] ConstantBuffers
369 Если ( ShaderBindings.SamplerStates.Num() )
371   Объявляет — const uint32 StateCount = ShaderBindings.SamplerStates.Num();
372   Объявляет — ID3D11SamplerState** const SamplerStates = new ID3D11SamplerState*[ StateCount ];
373   Цикл — for( uint32 I = 0; I < StateCount; ++I )
375     Записывает в SamplerStates[I] значение ShaderBindings.SamplerStates[I]->GetParameter().GetReference()
378   Вызывает GD3DDeviceContext->PSSetSamplers(0, ShaderBindings.SamplerStates.Num(), SamplerStates)
380   Операция — delete[] SamplerStates
```

<a id="sym-966903"></a>

## FSlateDefaultVS::FSlateDefaultVS

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 385 · function

```
FSlateDefaultVS::FSlateDefaultVS()
```

AST · строки 385–401

```
387 Записывает в Constants значение &FSlateShaderParameterMap::Get().RegisterParameter<ID3D11Buffer>( "PerElementVSConstants" )
389 Вызывает ConstantBuffer.Create()
391 Объявляет — D3D11_INPUT_ELEMENT_DESC Layout[] = { { "TEXCOORD", 0, DXGI_FORMAT_R32G32B32A32_FLOAT, 0, 0, D3D11_INPUT_PER_VERTEX_DATA, 0 }, { "TEXCOORD", 1, DXGI_FORMAT_R32G32_FLOAT, 0, D3D11_APPEND_ALIGNED_ELEMENT, D3D11_INPUT_PER_VERTEX_DATA, 0 }, { "POSITION", 0, DXGI_FORMAT_R32G32_FLOAT, 0, D3D11_APPEND_ALIGNED_ELEMENT, D3D11_INPUT_PER_VERTEX_DATA, 0 }, { "COLOR", 0, DXGI_FORMAT_B8G8R8A8_UNORM, 0, D3D11_APPEND_ALIGNED_ELEMENT, D3D11_INPUT_PER_VERTEX_DATA, 0 }, { "COLOR", 1, DXGI_FORMAT_B8G8R8A8_UNORM, 0, D3D11_APPEND_ALIGNED_ELEMENT, D3D11_INPUT_PER_VERTEX_DATA, 0 }, };
400 Вызывает Create( FString::Printf( TEXT("%s/StandaloneRenderer/D3D/SlateDefaultVertexShader.hlsl"), FPlatformProcess::ShaderDir() ), TEXT("Main"), TEXT("vs_4_0"), Layout, UE_ARRAY_COUNT(Layout) )
```

<a id="sym-966904"></a>

## FSlateDefaultVS::SetViewProjection

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 403 · function

```
void FSlateDefaultVS::SetViewProjection(const FMatrix & ViewProjectionMatrix)
```

AST · строки 403–406

```
405 Записывает в ConstantBuffer.GetBufferData().ViewProjection значение (FMatrix44f)ViewProjectionMatrix
```

<a id="sym-966905"></a>

## FSlateDefaultVS::SetShaderParams

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 408 · function

```
void FSlateDefaultVS::SetShaderParams(const FVector4 & InShaderParams)
```

AST · строки 408–411

```
410 Записывает в ConstantBuffer.GetBufferData().VertexShaderParams значение FVector4f(InShaderParams)
```

<a id="sym-966906"></a>

## FSlateDefaultVS::UpdateParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 413 · function

```
void FSlateDefaultVS::UpdateParameters()
```

AST · строки 413–420

```
416 Вызывает ConstantBuffer.UpdateBuffer()
419 Вызывает Constants->SetParameter( ConstantBuffer.GetResource() )
```

<a id="sym-966907"></a>

## FSlateDefaultPS::FSlateDefaultPS

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 423 · function

```
FSlateDefaultPS::FSlateDefaultPS()
```

AST · строки 423–443

```
425 Записывает в Texture значение &FSlateShaderParameterMap::Get().RegisterParameter<ID3D11ShaderResourceView>( "ElementTexture" )
426 Записывает в TextureSampler значение &FSlateShaderParameterMap::Get().RegisterParameter<ID3D11SamplerState>( "ElementTextureSampler" )
427 Записывает в PerFrameCBufferParam значение &FSlateShaderParameterMap::Get().RegisterParameter<ID3D11Buffer>("PerFramePSConstants")
428 Записывает в PerElementCBufferParam значение &FSlateShaderParameterMap::Get().RegisterParameter<ID3D11Buffer>("PerElementPSConstants")
430 Вызывает PerFrameConstants.Create()
431 Вызывает PerElementConstants.Create()
433 Записывает в PerFrameConstants.GetBufferData().GammaValues значение FVector2f(1, 1 / 2.2f)
435 Вызывает PerFrameCBufferParam->SetParameter(PerFrameConstants.GetResource())
439 Вызывает PerElementCBufferParam->SetParameter(PerElementConstants.GetResource())
441 Вызывает Create( FString::Printf( TEXT("%s/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl"), FPlatformProcess::ShaderDir()), TEXT("Main"), TEXT("ps_4_0") )
```

<a id="sym-966908"></a>

## FSlateDefaultPS::SetShaderType

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 445 · function

```
void FSlateDefaultPS::SetShaderType(uint32 InShaderType)
```

AST · строки 445–448

```
447 Записывает в PerElementConstants.GetBufferData().ShaderType значение InShaderType
```

<a id="sym-966909"></a>

## FSlateDefaultPS::SetDrawEffects

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 450 · function

```
void FSlateDefaultPS::SetDrawEffects(ESlateDrawEffect InDrawEffects)
```

AST · строки 450–454

```
452 Записывает в PerElementConstants.GetBufferData().IgnoreTextureAlpha значение (uint32)(InDrawEffects & ESlateDrawEffect::IgnoreTextureAlpha)
453 Записывает в PerElementConstants.GetBufferData().DisableEffect значение (uint32)(InDrawEffects & ESlateDrawEffect::DisabledEffect)
```

<a id="sym-966910"></a>

## FSlateDefaultPS::SetShaderParams

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 456 · function

```
void FSlateDefaultPS::SetShaderParams(const FShaderParams & InShaderParams)
```

AST · строки 456–460

```
458 Записывает в PerElementConstants.GetBufferData().ShaderParams значение InShaderParams.PixelParams
459 Записывает в PerElementConstants.GetBufferData().ShaderParams2 значение InShaderParams.PixelParams2
```

<a id="sym-966911"></a>

## FSlateDefaultPS::SetGammaValues

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 462 · function

```
void FSlateDefaultPS::SetGammaValues(const FVector2f & InGammaValues)
```

AST · строки 462–465

```
464 Записывает в PerFrameConstants.GetBufferData().GammaValues значение InGammaValues
```

<a id="sym-966912"></a>

## FSlateDefaultPS::UpdateParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.cpp, строка 467 · function

```
void FSlateDefaultPS::UpdateParameters()
```

AST · строки 467–473

```
469 Вызывает PerFrameConstants.UpdateBuffer()
470 Вызывает PerElementConstants.UpdateBuffer()
472 Вызывает TextureSampler->SetParameter( SamplerState )
```

<a id="sym-966913"></a>

## FSlateD3DShaderParameter::~FSlateD3DShaderParameter

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 13 · function

```
FSlateD3DShaderParameter::~FSlateD3DShaderParameter()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-966914"></a>

## TSlateD3DTypedShaderParameter::SetParameter

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 20 · function

```
void TSlateD3DTypedShaderParameter::SetParameter(const TRefCountPtr<ParamType> & InParam)
```

Выполняет присваивание Param из InParam. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в Param значение InParam
```

<a id="sym-966915"></a>

## TSlateD3DTypedShaderParameter::GetParameter

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 21 · function

```
const TRefCountPtr<ParamType> & TSlateD3DTypedShaderParameter::GetParameter() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Param
```

<a id="sym-966916"></a>

## FSlateShaderParameterMap::Get

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 29 · function

```
FSlateShaderParameterMap & FSlateShaderParameterMap::Get()
```

Границы Ctags · строки 29–38

```
31 Объявляет — static TSharedPtr<FSlateShaderParameterMap> Instance;
32 Если ( !Instance.IsValid() )
34   Записывает в Instance значение MakeShareable( new FSlateShaderParameterMap )
37 Возвращает *Instance
```

<a id="sym-966917"></a>

## FSlateShaderParameterMap::RegisterParameter

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 41 · function

```
TSlateD3DTypedShaderParameter<ParamType> & FSlateShaderParameterMap::RegisterParameter(const FString & ParamName)
```

Границы Ctags · строки 41–56

```
43 Вызывает check( ParamName.Len() > 0 )
45 Объявляет — FSlateD3DShaderParameter** Param = NameToParameterMap.Find( ParamName );
46 Если ( !Param )
48   Объявляет — TSlateD3DTypedShaderParameter<ParamType>* NewParam = new TSlateD3DTypedShaderParameter<ParamType>;
49   Вызывает NameToParameterMap.Add( ParamName, NewParam )
50   Возвращает *NewParam
52 Иначе
54   Возвращает **(TSlateD3DTypedShaderParameter<ParamType>**)Param
```

<a id="sym-966918"></a>

## FSlateShaderParameterMap::Find

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 58 · function

```
FSlateD3DShaderParameter * FSlateShaderParameterMap::Find(const FString & ParamName)
```

AST · строки 58–70

```
60 Вызывает check( ParamName.Len() > 0 )
61 Объявляет — FSlateD3DShaderParameter** Param = NameToParameterMap.Find( ParamName );
62 Если ( !Param )
64   Возвращает NULL
66 Иначе
68   Возвращает *Param
```

<a id="sym-966919"></a>

## FSlateShaderParameterMap::Shutdown

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 72 · function

```
void FSlateShaderParameterMap::Shutdown()
```

AST · строки 72–80

```
74 Цикл — for( TMap<FString,FSlateD3DShaderParameter*>::TIterator It(NameToParameterMap); It; ++It)
76   Операция — delete It.Value()
79 Вызывает NameToParameterMap.Empty()
```

<a id="sym-966920"></a>

## FSlateShaderParameterMap::~FSlateShaderParameterMap

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 82 · function

```
FSlateShaderParameterMap::~FSlateShaderParameterMap()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Shutdown()
```

<a id="sym-966921"></a>

## FSlateShaderParameterMap::FSlateShaderParameterMap

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 88 · function

```
FSlateShaderParameterMap::FSlateShaderParameterMap()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-966922"></a>

## FSlateD3DVS::~FSlateD3DVS

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 105 · function

```
FSlateD3DVS::~FSlateD3DVS()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-966923"></a>

## FSlateD3DVS::Create

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 106 · prototype

```
void FSlateD3DVS::Create(const FString & Filename,const FString & EntryPoint,const FString & ShaderModel,D3D11_INPUT_ELEMENT_DESC * VertexLayout,uint32 VertexLayoutCount)
```

[Разбор связанной реализации](symbols-0967.md#sym-966897)

<a id="sym-966924"></a>

## FSlateD3DVS::BindShader

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 107 · prototype

```
void FSlateD3DVS::BindShader()
```

[Разбор связанной реализации](symbols-0967.md#sym-966898)

<a id="sym-966925"></a>

## FSlateD3DVS::BindParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 108 · prototype

```
void FSlateD3DVS::BindParameters()
```

[Разбор связанной реализации](symbols-0967.md#sym-966899)

<a id="sym-966926"></a>

## FSlateD3DVS::UpdateParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 110 · function

```
void FSlateD3DVS::UpdateParameters()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-966927"></a>

## FSlateD3DPS::~FSlateD3DPS

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 121 · function

```
FSlateD3DPS::~FSlateD3DPS()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-966928"></a>

## FSlateD3DPS::Create

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 122 · prototype

```
void FSlateD3DPS::Create(const FString & Filename,const FString & EntryPoint,const FString & ShaderModel)
```

[Разбор связанной реализации](symbols-0967.md#sym-966900)

<a id="sym-966929"></a>

## FSlateD3DPS::BindShader

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 123 · prototype

```
void FSlateD3DPS::BindShader()
```

[Разбор связанной реализации](symbols-0967.md#sym-966901)

<a id="sym-966930"></a>

## FSlateD3DPS::BindParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 124 · prototype

```
void FSlateD3DPS::BindParameters()
```

[Разбор связанной реализации](symbols-0967.md#sym-966902)

<a id="sym-966931"></a>

## FSlateD3DPS::UpdateParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 126 · function

```
void FSlateD3DPS::UpdateParameters()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-966932"></a>

## FSlateDefaultVS::FSlateDefaultVS

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 135 · prototype

```
FSlateDefaultVS::FSlateDefaultVS()
```

[Разбор связанной реализации](symbols-0967.md#sym-966903)

<a id="sym-966933"></a>

## FSlateDefaultVS::SetViewProjection

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 136 · prototype

```
void FSlateDefaultVS::SetViewProjection(const FMatrix & ViewProjectionMatrix)
```

[Разбор связанной реализации](symbols-0967.md#sym-966904)

<a id="sym-966934"></a>

## FSlateDefaultVS::SetShaderParams

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 137 · prototype

```
void FSlateDefaultVS::SetShaderParams(const FVector4 & InShaderParams)
```

[Разбор связанной реализации](symbols-0967.md#sym-966905)

<a id="sym-966935"></a>

## FSlateDefaultVS::UpdateParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 139 · prototype

```
void FSlateDefaultVS::UpdateParameters()
```

[Разбор связанной реализации](symbols-0967.md#sym-966906)

<a id="sym-966936"></a>

## FSlateDefaultPS::FSlateDefaultPS

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 156 · prototype

```
FSlateDefaultPS::FSlateDefaultPS()
```

[Разбор связанной реализации](symbols-0967.md#sym-966907)

<a id="sym-966937"></a>

## FSlateDefaultPS::SetTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 158 · function

```
void FSlateDefaultPS::SetTexture(const TRefCountPtr<ID3D11ShaderResourceView> & InTexture,TRefCountPtr<ID3D11SamplerState> & InSamplerState)
```

AST · строки 158–162

```
160 Вызывает Texture->SetParameter( InTexture )
161 Записывает в SamplerState значение InSamplerState
```

<a id="sym-966938"></a>

## FSlateDefaultPS::SetShaderType

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 164 · prototype

```
void FSlateDefaultPS::SetShaderType(uint32 InShaderType)
```

[Разбор связанной реализации](symbols-0967.md#sym-966908)

<a id="sym-966939"></a>

## FSlateDefaultPS::SetDrawEffects

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 165 · prototype

```
void FSlateDefaultPS::SetDrawEffects(ESlateDrawEffect InDrawEffects)
```

[Разбор связанной реализации](symbols-0967.md#sym-966909)

<a id="sym-966940"></a>

## FSlateDefaultPS::SetShaderParams

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 166 · prototype

```
void FSlateDefaultPS::SetShaderParams(const FShaderParams & InShaderParams)
```

[Разбор связанной реализации](symbols-0967.md#sym-966910)

<a id="sym-966941"></a>

## FSlateDefaultPS::SetGammaValues

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 167 · prototype

```
void FSlateDefaultPS::SetGammaValues(const FVector2f & InGammaValues)
```

[Разбор связанной реализации](symbols-0967.md#sym-966911)

<a id="sym-966942"></a>

## FSlateDefaultPS::UpdateParameters

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DShaders.h, строка 169 · prototype

```
void FSlateDefaultPS::UpdateParameters()
```

[Разбор связанной реализации](symbols-0967.md#sym-966912)

<a id="sym-966943"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSlateD3D,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-966944"></a>

## FSlateD3DTextureAtlasFactory::CreateTextureAtlas

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 22 · function

```
TUniquePtr<FSlateTextureAtlas> FSlateD3DTextureAtlasFactory::CreateTextureAtlas(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization) const
```

Возвращает результат CreateTextureAtlasInternal с аргументами AtlasSize, AtlasStride, PaddingStyle, bUpdatesAfterInitialization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает CreateTextureAtlasInternal(AtlasSize, AtlasStride, PaddingStyle, bUpdatesAfterInitialization)
```

<a id="sym-966945"></a>

## FSlateD3DTextureAtlasFactory::CreateNonAtlasedTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 27 · function

```
TUniquePtr<FSlateShaderResource> FSlateD3DTextureAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,const TArray<uint8> & InRawData) const
```

AST · строки 27–39

```
30 Объявляет — TUniquePtr<FSlateD3DTexture> Texture = MakeUnique<FSlateD3DTexture>(InWidth, InHeight);
32 Объявляет — D3D11_SUBRESOURCE_DATA InitData;
33 Записывает в InitData.pSysMem значение InRawData.GetData()
34 Записывает в InitData.SysMemPitch значение InWidth * 4
36 Вызывает Texture->Init(DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, &InitData)
38 Возвращает Texture
```

<a id="sym-966946"></a>

## FSlateD3DTextureAtlasFactory::ReleaseTextureAtlases

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 41 · function

```
void FSlateD3DTextureAtlasFactory::ReleaseTextureAtlases(const TArray<TUniquePtr<FSlateTextureAtlas>> & InTextureAtlases,const TArray<TUniquePtr<FSlateShaderResource>> & InNonAtlasedTextures,const bool bWaitForRelease) const
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-966947"></a>

## FSlateD3DTextureAtlasFactory::CreateTextureAtlasInternal

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 46 · function

```
TUniquePtr<FSlateTextureAtlasD3D> FSlateD3DTextureAtlasFactory::CreateTextureAtlasInternal(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization)
```

AST · строки 46–49

```
48 Возвращает MakeUnique<FSlateTextureAtlasD3D>(AtlasSize, AtlasSize, AtlasStride, PaddingStyle)
```

<a id="sym-966948"></a>

## FSlateD3DTextureManager::FDynamicTextureResource::FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 52 · function

```
FSlateD3DTextureManager::FDynamicTextureResource::FDynamicTextureResource(FSlateD3DTexture * ExistingTexture)
```

Границы Ctags · строки 52–56

```
55 Пустое тело функции.
```

<a id="sym-966949"></a>

## FSlateD3DTextureManager::FDynamicTextureResource::~FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 58 · function

```
FSlateD3DTextureManager::FDynamicTextureResource::~FDynamicTextureResource()
```

Границы Ctags · строки 58–69

```
60 Если ( Proxy )
62   Операция — delete Proxy
65 Если ( D3DTexture )
67   Операция — delete D3DTexture
```

<a id="sym-966950"></a>

## FSlateD3DTextureManager::FSlateD3DTextureManager

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 71 · function

```
FSlateD3DTextureManager::FSlateD3DTextureManager()
```

AST · строки 71–74

```
73 Записывает в VectorGraphicsCache значение MakeUnique<FSlateVectorGraphicsCache>(MakeShared<FSlateD3DTextureAtlasFactory>())
```

<a id="sym-966951"></a>

## FSlateD3DTextureManager::~FSlateD3DTextureManager

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 76 · function

```
FSlateD3DTextureManager::~FSlateD3DTextureManager()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-966952"></a>

## FSlateD3DTextureManager::GetNumAtlasPages

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 80 · function

```
int32 FSlateD3DTextureManager::GetNumAtlasPages() const
```

AST · строки 80–83

```
82 Возвращает PrecachedTextureAtlases.Num() + VectorGraphicsCache->GetNumAtlasPages()
```

<a id="sym-966953"></a>

## FSlateD3DTextureManager::GetAtlasPageResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 85 · function

```
FSlateShaderResource * FSlateD3DTextureManager::GetAtlasPageResource(const int32 InIndex) const
```

AST · строки 85–88

```
87 Возвращает InIndex < PrecachedTextureAtlases.Num() ? PrecachedTextureAtlases[InIndex]->GetAtlasTexture() : VectorGraphicsCache->GetAtlasPageResource(InIndex - PrecachedTextureAtlases.Num())
```

<a id="sym-966954"></a>

## FSlateD3DTextureManager::IsAtlasPageResourceAlphaOnly

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 91 · function

```
bool FSlateD3DTextureManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–94

```
93 Возвращает false
```

<a id="sym-966955"></a>

## FSlateD3DTextureManager::GetAtlasSlotInfoAtPosition

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 97 · function

```
FAtlasSlotInfo FSlateD3DTextureManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

AST · строки 97–123

```
99 Объявляет — const FSlateTextureAtlas* Atlas = nullptr;
101 Объявляет — bool bIsPrecachedTextureAtlases = PrecachedTextureAtlases.IsValidIndex(AtlasIndex);
102 Если (bIsPrecachedTextureAtlases)
104   Записывает в Atlas значение PrecachedTextureAtlases[AtlasIndex].Get()
106 Иначе
108   Записывает в Atlas значение VectorGraphicsCache->GetAtlas(AtlasIndex - PrecachedTextureAtlases.Num())
111 Объявляет — FAtlasSlotInfo NewInfo;
112 Если (Atlas)
114   Объявляет — const FAtlasedTextureSlot* Slot = Atlas->GetSlotAtPosition(InPosition);
115   Если (Slot)
117     Записывает в NewInfo.AtlasSlotRect значение FSlateRect(FVector2f(Slot->X, Slot->Y), FVector2f(Slot->X + Slot->Width, Slot->Y + Slot->Height))
118     Записывает в NewInfo.TextureName значение bIsPrecachedTextureAtlases ? AtlasDebugData.FindRef(Slot) : VectorGraphicsCache->GetAtlasDebugData(Slot)
122 Возвращает NewInfo
```

<a id="sym-966956"></a>

## FSlateD3DTextureManager::LoadUsedTextures

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 126 · function

```
void FSlateD3DTextureManager::LoadUsedTextures()
```

AST · строки 126–132

```
128 Объявляет — TArray< const FSlateBrush* > Resources;
129 Вызывает FSlateStyleRegistry::GetAllResources( Resources )
131 Вызывает CreateTextures( Resources )
```

<a id="sym-966957"></a>

## FSlateD3DTextureManager::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 134 · function

```
void FSlateD3DTextureManager::LoadStyleResources(const ISlateStyle & Style)
```

AST · строки 134–140

```
136 Объявляет — TArray< const FSlateBrush* > Resources;
137 Вызывает Style.GetResources( Resources )
139 Вызывает CreateTextures( Resources )
```

<a id="sym-966958"></a>

## FSlateD3DTextureManager::CreateTextures

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 143 · function

```
void FSlateD3DTextureManager::CreateTextures(const TArray<const FSlateBrush * > & Resources)
```

AST · строки 143–198

```
145 Объявляет — TMap<FName,FNewTextureInfo> TextureInfoMap;
147 Цикл — for( int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex )
149   Объявляет — const FSlateBrush& Brush = *Resources[ResourceIndex];
150   Объявляет — const FName TextureName = Brush.GetResourceName();
152   Если (Brush.GetImageType() != ESlateBrushImageType::Vector && TextureName != NAME_None && !ResourceMap.Contains(TextureName) )
155     Объявляет — FNewTextureInfo& Info = TextureInfoMap.FindOrAdd( TextureName );
157     Записывает в Info.bSrgb значение (Brush.ImageType != ESlateBrushImageType::Linear)
160     Обновляет Info.bShouldAtlas операцией &= с (Brush.Tiling == ESlateBrushTileType::NoTile && Info.bSrgb )
163     Если ( !Info.TextureData.IsValid())
165       Объявляет — uint32 Width = 0;
166       Объявляет — uint32 Height = 0;
167       Объявляет — TArray<uint8> RawData;
168       Объявляет — bool bSucceeded = LoadTexture( Brush, Width, Height, RawData );
170       Объявляет — const uint32 Stride = 4;
172       Записывает в Info.TextureData значение MakeShareable( new FSlateTextureData( Width, Height, Stride, RawData ) )
174       Объявляет — const bool bTooLargeForAtlas = (Width >= 256 || Height >= 256);
176       Обновляет Info.bShouldAtlas операцией &= с !bTooLargeForAtlas
178       Если ( !bSucceeded )
180         Вызывает TextureInfoMap.Remove( TextureName )
186 Вызывает TextureInfoMap.ValueSort( FCompareFNewTextureInfoByTextureSize() )
188 Цикл — for( TMap<FName,FNewTextureInfo>::TConstIterator It(TextureInfoMap); It; ++It )
190   Объявляет — const FNewTextureInfo& Info = It.Value();
191   Объявляет — FName TextureName = It.Key();
192   Объявляет — FString NameStr = TextureName.ToString();
194   Объявляет — FSlateShaderResourceProxy* NewTexture = GenerateTextureResource( Info, TextureName );
196   Вызывает ResourceMap.Add( TextureName, NewTexture )
```

<a id="sym-966959"></a>

## FSlateD3DTextureManager::GetShaderResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 203 · function

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

AST · строки 203–220

```
205 Объявляет — FSlateShaderResourceProxy* Texture = NULL;
206 Если (Brush.GetImageType() == ESlateBrushImageType::Vector)
208   Записывает в Texture значение GetVectorResource(Brush, LocalSize, DrawScale)
210 Иначе
210   Если ( Brush.IsDynamicallyLoaded() )
212     Записывает в Texture значение GetDynamicTextureResource( Brush )
214   Иначе
216     Записывает в Texture значение ResourceMap.FindRef( Brush.GetResourceName() )
219 Возвращает Texture
```

<a id="sym-966960"></a>

## FSlateD3DTextureManager::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 222 · function

```
ISlateAtlasProvider * FSlateD3DTextureManager::GetTextureAtlasProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 222–225

```
224 Возвращает this
```

<a id="sym-966961"></a>

## FSlateD3DTextureManager::LoadTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 227 · function

```
bool FSlateD3DTextureManager::LoadTexture(const FSlateBrush & InBrush,uint32 & OutWidth,uint32 & OutHeight,TArray<uint8> & OutDecodedImage)
```

AST · строки 227–271

```
229 Объявляет — FString ResourcePath = GetResourcePath( InBrush );
231 Объявляет — uint32 BytesPerPixel = 4;
232 Объявляет — bool bSucceeded = false;
233 Объявляет — TArray<uint8> RawFileData;
234 Если ( FFileHelper::LoadFileToArray( RawFileData, *ResourcePath, FILEREAD_Silent) )
236   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>( FName("ImageWrapper") );
239   Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(RawFileData.GetData(), RawFileData.Num());
240   Если (ImageFormat == EImageFormat::Invalid)
242     Записывает в ImageFormat значение EImageFormat::PNG
244   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
246   Если ( ImageWrapper.IsValid() && ImageWrapper->SetCompressed( RawFileData.GetData(), RawFileData.Num() ) )
248     Записывает в OutWidth значение ImageWrapper->GetWidth()
249     Записывает в OutHeight значение ImageWrapper->GetHeight()
251     Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, OutDecodedImage))
253       Записывает в bSucceeded значение true
255     Иначе
257       Вызывает UE_LOGF(LogSlateD3D, Warning, "Invalid texture format %d for Slate resource only RGBA and RGB pngs are supported: %ls", int(ImageFormat), *InBrush.GetResourceName().ToString() )
260   Иначе
262     Вызывает UE_LOGF(LogSlateD3D, Warning, "Only pngs are supported in Slate. [%ls] '%ls'", *InBrush.GetResourceName().ToString(), *ResourcePath)
265 Иначе
267   Вызывает UE_CLOGF(!IsRunningCommandlet(), LogSlateD3D, Warning, "Could not load file for Slate resource: [%ls] '%ls'", *InBrush.GetResourceName().ToString(), *ResourcePath)
270 Возвращает bSucceeded
```

<a id="sym-966962"></a>

## FSlateD3DTextureManager::CreateColorTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 273 · function

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::CreateColorTexture(const FName TextureName,FColor InColor)
```

AST · строки 273–296

```
275 Объявляет — FNewTextureInfo Info;
277 Объявляет — TArray<uint8> RawData;
278 Вызывает RawData.AddUninitialized(4)
279 Записывает в RawData[0] значение InColor.R
280 Записывает в RawData[1] значение InColor.G
281 Записывает в RawData[2] значение InColor.B
282 Записывает в RawData[3] значение InColor.A
283 Записывает в Info.bShouldAtlas значение false
285 Объявляет — uint32 Width = 1;
286 Объявляет — uint32 Height = 1;
287 Объявляет — uint32 Stride = 4;
288 Записывает в Info.TextureData значение MakeShareable( new FSlateTextureData( Width, Height, Stride, RawData ) )
291 Объявляет — FSlateShaderResourceProxy* NewTexture = GenerateTextureResource( Info, TextureName );
292 Вызывает checkSlow( !ResourceMap.Contains( TextureName ) )
293 Вызывает ResourceMap.Add( TextureName, NewTexture )
295 Возвращает NewTexture
```

<a id="sym-966963"></a>

## FSlateD3DTextureManager::GetDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 298 · function

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GetDynamicTextureResource(const FSlateBrush & InBrush)
```

AST · строки 298–336

```
300 Объявляет — const FName ResourceName = InBrush.GetResourceName();
303 Объявляет — TSharedPtr<FDynamicTextureResource> TextureResource = DynamicTextureMap.FindRef(ResourceName);
304 Если (TextureResource.IsValid())
306   Возвращает TextureResource->Proxy
309 Если ( InBrush.IsDynamicallyLoaded() )
311   Объявляет — uint32 Width = 0;
312   Объявляет — uint32 Height = 0;
313   Объявляет — TArray<uint8> RawData;
314   Объявляет — bool bSucceeded = LoadTexture( InBrush, Width, Height, RawData );
316   Если ( bSucceeded )
318     Возвращает CreateDynamicTextureResource(ResourceName, Width, Height, RawData)
320   Иначе
322     Записывает в TextureResource значение MakeShareable( new FDynamicTextureResource( NULL ) )
325     Вызывает DynamicTextureMap.Add( ResourceName, TextureResource )
329 Если ( TextureResource.IsValid() )
331   Возвращает TextureResource->Proxy
335 Возвращает NULL
```

<a id="sym-966964"></a>

## FSlateD3DTextureManager::GetVectorResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 338 · function

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GetVectorResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Возвращает результат VectorGraphicsCache->GetShaderResource с аргументами Brush, LocalSize, DrawScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает VectorGraphicsCache->GetShaderResource(Brush, LocalSize, DrawScale)
```

<a id="sym-966965"></a>

## FSlateD3DTextureManager::CreateDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 343 · function

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::CreateDynamicTextureResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & RawData)
```

AST · строки 343–372

```
346 Объявляет — TSharedPtr<FDynamicTextureResource> TextureResource = DynamicTextureMap.FindRef(ResourceName);
347 Если (TextureResource.IsValid())
349   Возвращает TextureResource->Proxy
353 Объявляет — FSlateD3DTexture* LoadedTexture = new FSlateD3DTexture(Width, Height);
355 Записывает в TextureResource значение MakeShareable(new FDynamicTextureResource(LoadedTexture))
357 Объявляет — D3D11_SUBRESOURCE_DATA InitData;
358 Записывает в InitData.pSysMem значение RawData.GetData()
359 Записывает в InitData.SysMemPitch значение Width * 4
361 Объявляет — FNewTextureInfo Info;
362 Записывает в Info.bShouldAtlas значение false
363 Вызывает LoadedTexture->Init(Info.bSrgb ? DXGI_FORMAT_B8G8R8A8_UNORM_SRGB : DXGI_FORMAT_B8G8R8A8_UNORM, &InitData)
365 Записывает в TextureResource->Proxy->ActualSize значение FIntPoint(Width, Height)
366 Записывает в TextureResource->Proxy->Resource значение TextureResource->D3DTexture
369 Вызывает DynamicTextureMap.Add(ResourceName, TextureResource)
371 Возвращает TextureResource->Proxy
```

<a id="sym-966966"></a>

## FSlateD3DTextureManager::ReleaseDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 374 · function

```
void FSlateD3DTextureManager::ReleaseDynamicTextureResource(const FSlateBrush & InBrush)
```

AST · строки 374–389

```
377 Если ( InBrush.IsDynamicallyLoaded() )
379   Объявляет — const FName ResourceName = InBrush.GetResourceName();
380   Объявляет — TSharedPtr<FDynamicTextureResource> TextureResource = DynamicTextureMap.FindRef(ResourceName);
381   Если ( TextureResource.IsValid() )
384     Вызывает DynamicTextureMap.Remove( ResourceName )
386     Вызывает check( TextureResource.IsUnique() )
```

<a id="sym-966967"></a>

## FSlateD3DTextureManager::UpdateCache

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 391 · function

```
void FSlateD3DTextureManager::UpdateCache()
```

AST · строки 391–399

```
393 Перебор — for (TUniquePtr<FSlateTextureAtlasD3D>& Atlas : PrecachedTextureAtlases)
395   Вызывает Atlas->ConditionalUpdateTexture()
398 Вызывает VectorGraphicsCache->UpdateCache()
```

<a id="sym-966968"></a>

## FSlateD3DTextureManager::ConditionalFlushCache

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 401 · function

```
void FSlateD3DTextureManager::ConditionalFlushCache()
```

Передаёт управление VectorGraphicsCache->ConditionalFlushCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает VectorGraphicsCache->ConditionalFlushCache()
```

<a id="sym-966969"></a>

## FSlateD3DTextureManager::GenerateTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.cpp, строка 406 · function

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GenerateTextureResource(const FNewTextureInfo & Info,FName TextureName)
```

AST · строки 406–482

```
408 Объявляет — FSlateShaderResourceProxy* NewProxy = NULL;
410 Объявляет — const uint32 Width = Info.TextureData->GetWidth();
411 Объявляет — const uint32 Height = Info.TextureData->GetHeight();
413 Если ( Info.bShouldAtlas )
415   Объявляет — const uint32 AtlasSize = 1024;
417   Объявляет — const uint32 AtlasStride = 4;
419   Объявляет — const uint8 Padding = 1;
420   Объявляет — const FAtlasedTextureSlot* NewSlot = nullptr;
422   Объявляет — FSlateTextureAtlasD3D* Atlas = nullptr;
424   Цикл — for( int32 AtlasIndex = 0; AtlasIndex < PrecachedTextureAtlases.Num(); ++AtlasIndex )
426     Записывает в Atlas значение PrecachedTextureAtlases[AtlasIndex].Get()
427     Записывает в NewSlot значение Atlas->AddTexture( Width, Height, Info.TextureData->GetRawBytes() )
428     Если ( NewSlot )
430       Выходит из ближайшего цикла или switch — break;
435   Если ( !NewSlot )
438     Объявляет — TUniquePtr<FSlateTextureAtlasD3D> NewAtlas = FSlateD3DTextureAtlasFactory::CreateTextureAtlasInternal(AtlasSize, AtlasStride, ESlateTextureAtlasPaddingStyle::DilateBorder, true);
439     Записывает в NewSlot значение NewAtlas->AddTexture( Width, Height, Info.TextureData->GetRawBytes() )
441     Записывает в Atlas значение NewAtlas.Get()
443     Вызывает PrecachedTextureAtlases.Emplace(MoveTemp(NewAtlas))
446   Вызывает check(Atlas && NewSlot)
448   Ветка препроцессора — #if WITH_ATLAS_DEBUGGING
449     Вызывает AtlasDebugData.Add(NewSlot, TextureName)
452   Записывает в NewProxy значение new FSlateShaderResourceProxy
453   Записывает в NewProxy->Resource значение Atlas->GetAtlasTexture()
455   Записывает в NewProxy->StartUV значение FVector2f( (float)(NewSlot->X+Padding) / Atlas->GetWidth(), (float)(NewSlot->Y+Padding) / Atlas->GetHeight() )
456   Записывает в NewProxy->SizeUV значение FVector2f( (float)(NewSlot->Width-Padding*2) / Atlas->GetWidth(), (float)(NewSlot->Height-Padding*2) / Atlas->GetHeight() )
457   Записывает в NewProxy->ActualSize значение FIntPoint( Width, Height )
459 Иначе
462   Записывает в NewProxy значение new FSlateShaderResourceProxy
465   Объявляет — TUniquePtr<FSlateD3DTexture> Texture = MakeUnique<FSlateD3DTexture>( Width, Height );
467   Записывает в NewProxy->Resource значение Texture.Get()
468   Записывает в NewProxy->StartUV значение FVector2f(0.0f,0.0f)
469   Записывает в NewProxy->SizeUV значение FVector2f(1.0f, 1.0f)
470   Записывает в NewProxy->ActualSize значение FIntPoint( Width, Height )
472   Объявляет — D3D11_SUBRESOURCE_DATA InitData;
473   Записывает в InitData.pSysMem значение Info.TextureData->GetRawBytes().GetData()
474   Записывает в InitData.SysMemPitch значение Width * 4
476   Вызывает Texture->Init( Info.bSrgb ? DXGI_FORMAT_B8G8R8A8_UNORM_SRGB : DXGI_FORMAT_B8G8R8A8_UNORM, &InitData )
478   Вызывает NonAtlasedTextures.Add(MoveTemp(Texture))
481 Возвращает NewProxy
```

<a id="sym-966970"></a>

## FSlateD3DTextureManager::FSlateD3DTextureManager

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 18 · prototype

```
FSlateD3DTextureManager::FSlateD3DTextureManager()
```

[Разбор связанной реализации](symbols-0967.md#sym-966950)

<a id="sym-966971"></a>

## FSlateD3DTextureManager::~FSlateD3DTextureManager

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 19 · prototype

```
FSlateD3DTextureManager::~FSlateD3DTextureManager()
```

[Разбор связанной реализации](symbols-0967.md#sym-966951)

<a id="sym-966972"></a>

## FSlateD3DTextureManager::GetNumAtlasPages

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 22 · prototype

```
int32 FSlateD3DTextureManager::GetNumAtlasPages() const
```

[Разбор связанной реализации](symbols-0967.md#sym-966952)

Комментарий исходника

```
ISlateAtlasProvider
```

<a id="sym-966973"></a>

## FSlateD3DTextureManager::GetAtlasPageResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 23 · prototype

```
FSlateShaderResource * FSlateD3DTextureManager::GetAtlasPageResource(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966953)

<a id="sym-966974"></a>

## FSlateD3DTextureManager::IsAtlasPageResourceAlphaOnly

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 24 · prototype

```
bool FSlateD3DTextureManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966954)

<a id="sym-966975"></a>

## FSlateD3DTextureManager::GetAtlasSlotInfoAtPosition

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 26 · prototype

```
FAtlasSlotInfo FSlateD3DTextureManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

[Разбор связанной реализации](symbols-0967.md#sym-966955)

<a id="sym-966976"></a>

## FSlateD3DTextureManager::LoadUsedTextures

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 33 · prototype

```
void FSlateD3DTextureManager::LoadUsedTextures()
```

[Разбор связанной реализации](symbols-0967.md#sym-966956)

Комментарий исходника

```
Loads and creates rendering resources for all used textures.  
In this implementation all textures must be known at startup time or they will not be found
```

<a id="sym-966977"></a>

## FSlateD3DTextureManager::LoadStyleResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 35 · prototype

```
void FSlateD3DTextureManager::LoadStyleResources(const ISlateStyle & Style)
```

[Разбор связанной реализации](symbols-0967.md#sym-966957)

<a id="sym-966978"></a>

## FSlateD3DTextureManager::GetShaderResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 41 · prototype

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-0967.md#sym-966959)

Комментарий исходника

```
Returns a texture with the passed in name or NULL if it cannot be found.
```

<a id="sym-966979"></a>

## FSlateD3DTextureManager::GetTextureAtlasProvider

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 43 · prototype

```
ISlateAtlasProvider * FSlateD3DTextureManager::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-0967.md#sym-966960)

<a id="sym-966980"></a>

## FSlateD3DTextureManager::CreateColorTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 51 · prototype

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::CreateColorTexture(const FName TextureName,FColor InColor)
```

[Разбор связанной реализации](symbols-0967.md#sym-966962)

Комментарий исходника

```
Creates a 1x1 texture of the specified color

@param TextureName	The name of the texture
@param InColor		The color for the texture
```

<a id="sym-966981"></a>

## FSlateD3DTextureManager::CreateDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 53 · prototype

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::CreateDynamicTextureResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & RawData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966965)

<a id="sym-966982"></a>

## FSlateD3DTextureManager::ReleaseDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 60 · prototype

```
void FSlateD3DTextureManager::ReleaseDynamicTextureResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-0967.md#sym-966966)

Комментарий исходника

```
Releases a dynamic texture resource

@param InBrush	The brush to with texture to release
```

<a id="sym-966983"></a>

## FSlateD3DTextureManager::UpdateCache

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 62 · prototype

```
void FSlateD3DTextureManager::UpdateCache()
```

[Разбор связанной реализации](symbols-0967.md#sym-966967)

<a id="sym-966984"></a>

## FSlateD3DTextureManager::ConditionalFlushCache

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 63 · prototype

```
void FSlateD3DTextureManager::ConditionalFlushCache()
```

[Разбор связанной реализации](symbols-0967.md#sym-966968)

<a id="sym-966985"></a>

## FSlateD3DTextureManager::GetDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 70 · prototype

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GetDynamicTextureResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-0967.md#sym-966963)

Комментарий исходника

```
Gets a dynamic texture resource

@param InBrush	The brush to with texture to get
```

<a id="sym-966986"></a>

## FSlateD3DTextureManager::GetVectorResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 79 · prototype

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GetVectorResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-0967.md#sym-966964)

Комментарий исходника

```
Gets a vector graphics resource (may generate it internally)

@param InBrush	The brush to with texture to get
@param LocalSize	The unscaled local size of the final image
@param DrawScale	Any scaling applied to the final image
```

<a id="sym-966987"></a>

## FSlateD3DTextureManager::CreateTextures

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 86 · prototype

```
void FSlateD3DTextureManager::CreateTextures(const TArray<const FSlateBrush * > & Resources)
```

[Разбор связанной реализации](symbols-0967.md#sym-966958)

Комментарий исходника

```
Creates textures from files on disk and atlases them if possible

@param Resources	The brush resources to load images for
```

<a id="sym-966988"></a>

## FSlateD3DTextureManager::LoadTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 88 · prototype

```
bool FSlateD3DTextureManager::LoadTexture(const FSlateBrush & InBrush,uint32 & OutWidth,uint32 & OutHeight,TArray<uint8> & OutDecodedImage)
```

[Разбор связанной реализации](symbols-0967.md#sym-966961)

<a id="sym-966989"></a>

## FSlateD3DTextureManager::GenerateTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 95 · prototype

```
FSlateShaderResourceProxy * FSlateD3DTextureManager::GenerateTextureResource(const FNewTextureInfo & Info,FName TextureName)
```

[Разбор связанной реализации](symbols-0967.md#sym-966969)

Комментарий исходника

```
Generates rendering resources for a texture

@param Info	Information on how to generate the texture resource
```

<a id="sym-966990"></a>

## FSlateD3DTextureManager::FDynamicTextureResource::FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 105 · prototype

```
FSlateD3DTextureManager::FDynamicTextureResource::FDynamicTextureResource(FSlateD3DTexture * ExistingTexture)
```

[Разбор связанной реализации](symbols-0967.md#sym-966948)

<a id="sym-966991"></a>

## FSlateD3DTextureManager::FDynamicTextureResource::~FDynamicTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextureManager.h, строка 106 · prototype

```
FSlateD3DTextureManager::FDynamicTextureResource::~FDynamicTextureResource()
```

[Разбор связанной реализации](symbols-0967.md#sym-966949)

<a id="sym-966992"></a>

## FSlateD3DTexture::Init

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 6 · function

```
void FSlateD3DTexture::Init(DXGI_FORMAT InFormat,D3D11_SUBRESOURCE_DATA * InitalData,bool bUpdatable,bool bUseStagingTexture)
```

AST · строки 6–76

```
8 Вызывает check(bUseStagingTexture ? bUpdatable : true)
9 Объявляет — D3D11_USAGE Usage = D3D11_USAGE_DEFAULT;
10 Объявляет — uint32 InCPUAccessFlags = 0;
11 Объявляет — uint32 BindFlags = D3D11_BIND_SHADER_RESOURCE;
14 Записывает в BytesPerPixel значение InFormat == DXGI_FORMAT_A8_UNORM ? 1 : 4
17 Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
18 Записывает в TexDesc.Width значение SizeX
19 Записывает в TexDesc.Height значение SizeY
20 Записывает в TexDesc.MipLevels значение 1
21 Записывает в TexDesc.ArraySize значение 1
22 Записывает в TexDesc.Format значение InFormat
23 Записывает в TexDesc.SampleDesc.Count значение 1
24 Записывает в TexDesc.SampleDesc.Quality значение 0
25 Записывает в TexDesc.Usage значение (bUpdatable && !bUseStagingTexture) ? D3D11_USAGE_DYNAMIC : D3D11_USAGE_DEFAULT
26 Записывает в TexDesc.BindFlags значение D3D11_BIND_SHADER_RESOURCE
27 Записывает в TexDesc.CPUAccessFlags значение (bUpdatable && !bUseStagingTexture) ? D3D11_CPU_ACCESS_WRITE : 0
28 Записывает в TexDesc.MiscFlags значение 0
30 Объявляет — HRESULT Hr = GD3DDevice->CreateTexture2D( &TexDesc, InitalData, D3DTexture.GetInitReference() );
31 Если (SUCCEEDED(Hr))
34   Объявляет — D3D11_SHADER_RESOURCE_VIEW_DESC SrvDesc;
35   Записывает в SrvDesc.Format значение TexDesc.Format
36   Записывает в SrvDesc.ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE2D
37   Записывает в SrvDesc.Texture2D.MostDetailedMip значение 0
38   Записывает в SrvDesc.Texture2D.MipLevels значение 1
41   Записывает в Hr значение GD3DDevice->CreateShaderResourceView(D3DTexture, &SrvDesc, ShaderResource.GetInitReference())
42   Если (SUCCEEDED(Hr))
45     Если (bUpdatable && bUseStagingTexture)
47       Записывает в TexDesc.Usage значение D3D11_USAGE_STAGING
48       Записывает в TexDesc.BindFlags значение 0
49       Записывает в TexDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE | D3D11_CPU_ACCESS_READ
51       Записывает в Hr значение GD3DDevice->CreateTexture2D(&TexDesc, InitalData, StagingTexture.GetInitReference())
53       Если (FAILED(Hr))
55         Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::Init() - ID3D11Device::CreateTexture2D"), Hr)
56         Записывает в GEncounteredCriticalD3DDeviceError значение true
57         Записывает в StagingTexture значение nullptr
60     Иначе
62       Записывает в StagingTexture значение nullptr
65   Иначе
67     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::Init() - ID3D11Device::CreateShaderResourceView"), Hr)
68     Записывает в GEncounteredCriticalD3DDeviceError значение true
71 Иначе
73   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::Init() - ID3D11Device::CreateTexture2D"), Hr)
74   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966993"></a>

## FSlateD3DTexture::ResizeTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 78 · function

```
void FSlateD3DTexture::ResizeTexture(uint32 Width,uint32 Height)
```

AST · строки 78–86

```
81 Записывает в SizeX значение Width
82 Записывает в SizeY значение Height
83 Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
84 Вызывает D3DTexture->GetDesc(&TextureDesc)
85 Вызывает Init(TextureDesc.Format, NULL, true, StagingTexture.IsValid())
```

<a id="sym-966994"></a>

## FSlateD3DTexture::UpdateTextureRaw

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 88 · function

```
void FSlateD3DTexture::UpdateTextureRaw(const void * Buffer,const FIntRect & Dirty)
```

AST · строки 88–139

```
90 Объявляет — bool bUseStagingTexture = StagingTexture.IsValid();
91 Объявляет — ID3D11Texture2D* TextureToUpdate = bUseStagingTexture ? StagingTexture : D3DTexture;
93 Объявляет — D3D11_BOX Region;
94 Записывает в Region.front значение 0
95 Записывает в Region.back значение 1
97 Если (bUseStagingTexture && Dirty.Area() > 0)
99   Записывает в Region.left значение Dirty.Min.X
100   Записывает в Region.top значение Dirty.Min.Y
101   Записывает в Region.right значение Dirty.Max.X
102   Записывает в Region.bottom значение Dirty.Max.Y
104 Иначе
106   Записывает в Region.left значение 0
107   Записывает в Region.right значение SizeX
108   Записывает в Region.top значение 0
109   Записывает в Region.bottom значение SizeY
112 Объявляет — D3D11_MAPPED_SUBRESOURCE Resource;
113 Объявляет — HRESULT Hr = GD3DDeviceContext->Map(TextureToUpdate, 0, bUseStagingTexture ? D3D11_MAP_READ_WRITE : D3D11_MAP_WRITE_DISCARD, 0, &Resource);
115 Если (SUCCEEDED(Hr))
117   Объявляет — uint32 SourcePitch = SizeX * BytesPerPixel;
118   Объявляет — uint32 CopyRowBytes = (Region.right - Region.left) * BytesPerPixel;
119   Объявляет — uint8* Destination = (uint8*)Resource.pData + Region.left * BytesPerPixel + Region.top * Resource.RowPitch;
120   Объявляет — uint8* Source = (uint8*)Buffer + Region.left * BytesPerPixel + Region.top * SourcePitch;
121   Цикл — for (uint32 Row = Region.top; Row < Region.bottom; ++Row, Destination += Resource.RowPitch, Source += SourcePitch)
124     Вызывает FMemory::Memcpy(Destination, Source, CopyRowBytes)
127   Вызывает GD3DDeviceContext->Unmap(TextureToUpdate, 0)
129   Если (bUseStagingTexture)
131     Вызывает GD3DDeviceContext->CopySubresourceRegion(D3DTexture, 0, Region.left, Region.top, Region.front, StagingTexture, 0, &Region)
134 Иначе
136   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::UpdateTextureRaw() - ID3D11DeviceContext::Map"), Hr)
137   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-966995"></a>

## FSlateD3DTexture::UpdateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 141 · function

```
void FSlateD3DTexture::UpdateTexture(const TArray<uint8> & Bytes)
```

AST · строки 141–144

```
143 Вызывает UpdateTextureRaw(Bytes.GetData(), FIntRect())
```

<a id="sym-966996"></a>

## FSlateD3DTexture::UpdateTextureThreadSafeRaw

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 146 · function

```
void FSlateD3DTexture::UpdateTextureThreadSafeRaw(uint32 Width,uint32 Height,const void * Buffer,const FIntRect & Dirty)
```

AST · строки 146–157

```
148 Если (Width == SizeX && Height == SizeY)
150   Вызывает UpdateTextureRaw(Buffer, Dirty)
152 Иначе
154   Вызывает ResizeTexture(Width, Height)
155   Вызывает UpdateTextureRaw(Buffer, FIntRect())
```

<a id="sym-966997"></a>

## FSlateD3DTexture::UpdateTextureThreadSafeWithTextureData

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 159 · function

```
void FSlateD3DTexture::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * TextureData)
```

AST · строки 159–163

```
161 Вызывает UpdateTextureThreadSafeRaw(TextureData->GetWidth(), TextureData->GetHeight(), TextureData->GetRawBytesPtr())
162 Операция — delete TextureData
```

<a id="sym-966998"></a>

## FSlateD3DTexture::Init

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 165 · function

```
void FSlateD3DTexture::Init(void * ShareHandleIn)
```

AST · строки 165–193

```
167 Объявляет — ID3D11Device1* dev1 = nullptr;
168 Объявляет — HRESULT Hr = GD3DDevice->QueryInterface(__uuidof(ID3D11Device1), reinterpret_cast<void**>(&dev1));
169 Если (FAILED(Hr))
171   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DSharedTexture::Init() - ID3D11Device::QueryInterface"), Hr)
172   Записывает в GEncounteredCriticalD3DDeviceError значение true
173   Завершает вызов без значения
176 Объявляет — ID3D11Texture2D* tex = nullptr;
177 Записывает в Hr значение dev1->OpenSharedResource1(ShareHandleIn, __uuidof(ID3D11Texture2D), (void**)(&tex))
178 Если (FAILED(Hr))
180   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DSharedTexture::Init() - ID3D11Device::OpenSharedResource"), Hr)
181   Записывает в GEncounteredCriticalD3DDeviceError значение true
182   Завершает вызов без значения
185 Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
186 Вызывает tex->GetDesc(&TexDesc)
188 Записывает в SizeX значение TexDesc.Width
189 Записывает в SizeY значение TexDesc.Height
190 Записывает в ShareHandle значение ShareHandleIn
192 Вызывает Init(TexDesc.Format, NULL, true, false)
```

<a id="sym-966999"></a>

## FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 195 · function

```
void FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & InDirty)
```

AST · строки 195–272

```
197 Объявляет — FIntRect Dirty = InDirty;
198 Если (ShareHandle != TextureHandle)
200   Вызывает Init(TextureHandle)
201   Записывает в Dirty значение FIntRect()
204 Объявляет — ID3D11Device1* dev1 = nullptr;
205 Объявляет — HRESULT Hr = GD3DDevice->QueryInterface(__uuidof(ID3D11Device1), reinterpret_cast<void**>(&dev1));
206 Если (FAILED(Hr))
208   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle() - ID3D11Device::QueryInterface"), Hr)
209   Записывает в GEncounteredCriticalD3DDeviceError значение true
210   Завершает вызов без значения
213 Объявляет — ID3D11Texture2D* Tex = nullptr;
214 Записывает в Hr значение dev1->OpenSharedResource1(ShareHandle, __uuidof(ID3D11Texture2D), (void**)(&Tex))
215 Если (FAILED(Hr))
217   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle() - ID3D11Device::OpenSharedResource"), Hr)
218   Записывает в GEncounteredCriticalD3DDeviceError значение true
219   Завершает вызов без значения
222 Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
223 Вызывает Tex->GetDesc(&TexDesc)
224 Если (SizeX != TexDesc.Width || SizeY != TexDesc.Height)
226   Вызывает ResizeTexture(TexDesc.Width, TexDesc.Height)
227   Записывает в Dirty значение FIntRect()
230 Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
231 Записывает в Hr значение Tex->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
232 Если (FAILED(Hr))
234   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle() - ID3D11Texture2D::IDXGIKeyedMutex"), Hr)
235   Записывает в GEncounteredCriticalD3DDeviceError значение true
236   Завершает вызов без значения
239 Если (KeyedMutex)
241   Если (KeyedMutex->AcquireSync(KeyLockVal, INFINITE) == S_OK)
243     Объявляет — D3D11_BOX Region;
244     Записывает в Region.front значение 0
245     Записывает в Region.back значение 1
246     Если (Dirty.Area() > 0)
248       Записывает в Region.left значение Dirty.Min.X
249       Записывает в Region.top значение Dirty.Min.Y
250       Записывает в Region.right значение Dirty.Max.X
251       Записывает в Region.bottom значение Dirty.Max.Y
253     Иначе
255       Записывает в Region.left значение 0
256       Записывает в Region.right значение SizeX
257       Записывает в Region.top значение 0
258       Записывает в Region.bottom значение SizeY
261     Вызывает GD3DDeviceContext->CopySubresourceRegion(D3DTexture, 0, Region.left, Region.top, Region.front, Tex, 0, &Region)
263     Вызывает KeyedMutex->ReleaseSync(KeyUnlockVal)
266 Иначе
268   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DSharedTexture::UpdateTextureThreadSafeWithKeyedTextureHandle() - missing KeyedMutex"), E_FAIL)
269   Записывает в GEncounteredCriticalD3DDeviceError значение true
270   Завершает вызов без значения
```

<a id="sym-967000"></a>

## FSlateTextureAtlasD3D::FSlateTextureAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 274 · function

```
FSlateTextureAtlasD3D::FSlateTextureAtlasD3D(uint32 Width,uint32 Height,uint32 StrideBytes,ESlateTextureAtlasPaddingStyle PaddingStyle)
```

AST · строки 274–279

```
275 Инициализирует — : FSlateTextureAtlas(Width, Height, StrideBytes, PaddingStyle, true) , AtlasTexture(nullptr)
278 Вызывает InitAtlasTexture()
```

