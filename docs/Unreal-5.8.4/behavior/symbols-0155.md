# Записи 154001–155000

[По модулям](README.md) · [Предыдущий том](symbols-0154.md) · [Следующий том](symbols-0156.md)

<a id="sym-154001"></a>

## FPlasticSourceControlProvider::RegisterStateBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 34 · function

```
void FPlasticSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRoot)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-154002"></a>

## FPlasticSourceControlProvider::GetStateBranchIndex

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 35 · function

```
int32 FPlasticSourceControlProvider::GetStateBranchIndex(const FString & InBranchName) const
```

AST · строки 35–35

```
35 Возвращает INDEX_NONE
```

<a id="sym-154003"></a>

## FPlasticSourceControlProvider::GetStateBranchAtIndex

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 36 · function

```
bool FPlasticSourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-154004"></a>

## FPlasticSourceControlProvider::GetState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 37 · prototype

```
ECommandResult::Type FPlasticSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-154005"></a>

## FPlasticSourceControlProvider::GetState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 38 · prototype

```
ECommandResult::Type FPlasticSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0154.md#sym-153959)

<a id="sym-154006"></a>

## FPlasticSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 39 · prototype

```
TArray<FSourceControlStateRef> FPlasticSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153962)

<a id="sym-154007"></a>

## FPlasticSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 40 · prototype

```
FDelegateHandle FPlasticSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

[Разбор связанной реализации](symbols-0154.md#sym-153964)

<a id="sym-154008"></a>

## FPlasticSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 41 · prototype

```
void FPlasticSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0154.md#sym-153965)

<a id="sym-154009"></a>

## FPlasticSourceControlProvider::Execute

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 42 · prototype

```
ECommandResult::Type FPlasticSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0154.md#sym-153966)

<a id="sym-154010"></a>

## FPlasticSourceControlProvider::CanExecuteOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 43 · prototype

```
bool FPlasticSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153967)

<a id="sym-154011"></a>

## FPlasticSourceControlProvider::CanCancelOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 44 · prototype

```
bool FPlasticSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153968)

<a id="sym-154012"></a>

## FPlasticSourceControlProvider::CancelOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 45 · prototype

```
void FPlasticSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0154.md#sym-153969)

<a id="sym-154013"></a>

## FPlasticSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 46 · prototype

```
bool FPlasticSourceControlProvider::UsesLocalReadOnlyState() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153970)

<a id="sym-154014"></a>

## FPlasticSourceControlProvider::UsesChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 47 · prototype

```
bool FPlasticSourceControlProvider::UsesChangelists() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153971)

<a id="sym-154015"></a>

## FPlasticSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 48 · prototype

```
bool FPlasticSourceControlProvider::UsesUncontrolledChangelists() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153972)

<a id="sym-154016"></a>

## FPlasticSourceControlProvider::UsesCheckout

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 49 · prototype

```
bool FPlasticSourceControlProvider::UsesCheckout() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153973)

<a id="sym-154017"></a>

## FPlasticSourceControlProvider::UsesFileRevisions

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 50 · prototype

```
bool FPlasticSourceControlProvider::UsesFileRevisions() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153974)

<a id="sym-154018"></a>

## FPlasticSourceControlProvider::UsesSnapshots

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 51 · prototype

```
bool FPlasticSourceControlProvider::UsesSnapshots() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153975)

<a id="sym-154019"></a>

## FPlasticSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 52 · prototype

```
bool FPlasticSourceControlProvider::UsesSoftRevertOnDelete() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153976)

<a id="sym-154020"></a>

## FPlasticSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 53 · prototype

```
bool FPlasticSourceControlProvider::AllowsDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153977)

<a id="sym-154021"></a>

## FPlasticSourceControlProvider::HasChangesToSync

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 54 · prototype

```
TOptional<bool> FPlasticSourceControlProvider::HasChangesToSync() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153978)

<a id="sym-154022"></a>

## FPlasticSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 55 · prototype

```
TOptional<bool> FPlasticSourceControlProvider::HasChangesToCheckIn() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153979)

<a id="sym-154023"></a>

## FPlasticSourceControlProvider::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 56 · prototype

```
void FPlasticSourceControlProvider::Tick()
```

[Разбор связанной реализации](symbols-0154.md#sym-153984)

<a id="sym-154024"></a>

## FPlasticSourceControlProvider::GetLabels

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 57 · prototype

```
TArray<TSharedRef<class ISourceControlLabel>> FPlasticSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153985)

<a id="sym-154025"></a>

## FPlasticSourceControlProvider::GetChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 58 · prototype

```
TArray<FSourceControlChangelistRef> FPlasticSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0154.md#sym-153986)

<a id="sym-154026"></a>

## FPlasticSourceControlProvider::MakeSettingsWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 60 · prototype

```
TSharedRef<class SWidget> FPlasticSourceControlProvider::MakeSettingsWidget() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153988)

<a id="sym-154027"></a>

## FPlasticSourceControlProvider::CheckPlasticAvailability

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 68 · prototype

```
void FPlasticSourceControlProvider::CheckPlasticAvailability()
```

[Разбор связанной реализации](symbols-0154.md#sym-153945)

Комментарий исходника

```
Run a Plastic "version" command to check the availability of the binary and of the workspace.
```

<a id="sym-154028"></a>

## FPlasticSourceControlProvider::IsPlasticAvailable

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 71 · function

```
bool FPlasticSourceControlProvider::IsPlasticAvailable() const
```

AST · строки 71–74

```
73 Возвращает bPlasticAvailable
```

<a id="sym-154029"></a>

## FPlasticSourceControlProvider::IsWorkspaceFound

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 77 · function

```
bool FPlasticSourceControlProvider::IsWorkspaceFound() const
```

AST · строки 77–80

```
79 Возвращает bWorkspaceFound
```

<a id="sym-154030"></a>

## FPlasticSourceControlProvider::GetPathToWorkspaceRoot

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 83 · function

```
const FString & FPlasticSourceControlProvider::GetPathToWorkspaceRoot() const
```

Границы Ctags · строки 83–86

```
85 Возвращает PathToWorkspaceRoot
```

<a id="sym-154031"></a>

## FPlasticSourceControlProvider::GetUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 89 · function

```
const FString & FPlasticSourceControlProvider::GetUserName() const
```

Границы Ctags · строки 89–92

```
91 Возвращает UserName
```

<a id="sym-154032"></a>

## FPlasticSourceControlProvider::GetWorkspaceName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 95 · function

```
const FString & FPlasticSourceControlProvider::GetWorkspaceName() const
```

Границы Ctags · строки 95–98

```
97 Возвращает WorkspaceName
```

<a id="sym-154033"></a>

## FPlasticSourceControlProvider::GetRepositoryName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 101 · function

```
const FString & FPlasticSourceControlProvider::GetRepositoryName() const
```

Границы Ctags · строки 101–104

```
103 Возвращает RepositoryName
```

<a id="sym-154034"></a>

## FPlasticSourceControlProvider::GetServerUrl

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 107 · function

```
const FString & FPlasticSourceControlProvider::GetServerUrl() const
```

Границы Ctags · строки 107–110

```
109 Возвращает ServerUrl
```

<a id="sym-154035"></a>

## FPlasticSourceControlProvider::GetBranchName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 113 · function

```
const FString & FPlasticSourceControlProvider::GetBranchName() const
```

Границы Ctags · строки 113–116

```
115 Возвращает BranchName
```

<a id="sym-154036"></a>

## FPlasticSourceControlProvider::GetWorkspaceSelector

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 118 · function

```
const FString & FPlasticSourceControlProvider::GetWorkspaceSelector() const
```

Границы Ctags · строки 118–121

```
120 Возвращает WorkspaceSelector
```

<a id="sym-154037"></a>

## FPlasticSourceControlProvider::SetWorkspaceSelector

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 122 · function

```
void FPlasticSourceControlProvider::SetWorkspaceSelector(const FString & InWorkspaceSelector,const FString & InBranchName)
```

AST · строки 122–126

```
124 Записывает в WorkspaceSelector значение InWorkspaceSelector
125 Записывает в BranchName значение InBranchName
```

<a id="sym-154038"></a>

## FPlasticSourceControlProvider::GetChangesetNumber

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 129 · function

```
int32 FPlasticSourceControlProvider::GetChangesetNumber() const
```

AST · строки 129–132

```
131 Возвращает ChangesetNumber
```

<a id="sym-154039"></a>

## FPlasticSourceControlProvider::IsPartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 135 · function

```
bool FPlasticSourceControlProvider::IsPartialWorkspace() const
```

AST · строки 135–138

```
137 Возвращает (ChangesetNumber == -1)
```

<a id="sym-154040"></a>

## FPlasticSourceControlProvider::GetPlasticScmVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 141 · function

```
const FSoftwareVersion & FPlasticSourceControlProvider::GetPlasticScmVersion() const
```

Границы Ctags · строки 141–144

```
143 Возвращает PlasticScmVersion
```

<a id="sym-154041"></a>

## FPlasticSourceControlProvider::GetPluginVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 147 · function

```
const FString & FPlasticSourceControlProvider::GetPluginVersion() const
```

Границы Ctags · строки 147–150

```
149 Возвращает PluginVersion
```

<a id="sym-154042"></a>

## FPlasticSourceControlProvider::GetCloudOrganization

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 153 · prototype

```
FString FPlasticSourceControlProvider::GetCloudOrganization() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153955)

Комментарий исходника

```
Return the name of the cloud organization from the ServerUrl if applicable (MyOrganization@cloud) or an empty string
```

<a id="sym-154043"></a>

## FPlasticSourceControlProvider::SetLastErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 156 · prototype

```
void FPlasticSourceControlProvider::SetLastErrors(const TArray<FString> & InErrors)
```

[Разбор связанной реализации](symbols-0154.md#sym-153956)

Комментарий исходника

```
Set list of error messages that occurred after last Plastic command
```

<a id="sym-154044"></a>

## FPlasticSourceControlProvider::GetLastErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 159 · prototype

```
TArray<FString> FPlasticSourceControlProvider::GetLastErrors() const
```

[Разбор связанной реализации](symbols-0154.md#sym-153957)

Комментарий исходника

```
Get list of error messages that occurred after last Plastic command
```

<a id="sym-154045"></a>

## FPlasticSourceControlProvider::GetStateInternal

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 162 · prototype

```
TSharedRef<class FPlasticSourceControlState,ESPMode::ThreadSafe> FPlasticSourceControlProvider::GetStateInternal(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0154.md#sym-153947)

Комментарий исходника

```
Helper function used to update state cache
```

<a id="sym-154046"></a>

## FPlasticSourceControlProvider::GetStateInternal

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 165 · prototype

```
TSharedRef<class FPlasticSourceControlChangelistState,ESPMode::ThreadSafe> FPlasticSourceControlProvider::GetStateInternal(const FPlasticSourceControlChangelist & InChangelist)
```

[Разбор связанной реализации](symbols-0154.md#sym-153948)

Комментарий исходника

```
Helper function used to update changelists state cache
```

<a id="sym-154047"></a>

## FPlasticSourceControlProvider::RegisterWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 171 · prototype

```
void FPlasticSourceControlProvider::RegisterWorker(const FName & InName,const FGetPlasticSourceControlWorker & InDelegate)
```

[Разбор связанной реализации](symbols-0154.md#sym-153981)

Комментарий исходника

```
Register a worker with the provider.
This is used internally so the provider can maintain a map of all available operations.
```

<a id="sym-154048"></a>

## FPlasticSourceControlProvider::RemoveFileFromCache

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 174 · prototype

```
bool FPlasticSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

[Разбор связанной реализации](symbols-0154.md#sym-153963)

Комментарий исходника

```
Remove a named file from the state cache
```

<a id="sym-154049"></a>

## FPlasticSourceControlProvider::RemoveChangelistFromCache

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 177 · prototype

```
bool FPlasticSourceControlProvider::RemoveChangelistFromCache(const FPlasticSourceControlChangelist & Changelist)
```

[Разбор связанной реализации](symbols-0154.md#sym-153960)

Комментарий исходника

```
Remove a changelist from the state cache
```

<a id="sym-154050"></a>

## FPlasticSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 180 · prototype

```
TArray<FSourceControlChangelistStateRef> FPlasticSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlChangelistStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153961)

Комментарий исходника

```
Returns a list of changelists from the cache based on a given predicate
```

<a id="sym-154051"></a>

## FPlasticSourceControlProvider::AccessSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 183 · function

```
FPlasticSourceControlSettings & FPlasticSourceControlProvider::AccessSettings()
```

Границы Ctags · строки 183–186

```
185 Возвращает PlasticSourceControlSettings
```

<a id="sym-154052"></a>

## FPlasticSourceControlProvider::AccessSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 187 · function

```
const FPlasticSourceControlSettings & FPlasticSourceControlProvider::AccessSettings() const
```

Границы Ctags · строки 187–190

```
189 Возвращает PlasticSourceControlSettings
```

<a id="sym-154053"></a>

## FPlasticSourceControlProvider::SaveSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 193 · function

```
void FPlasticSourceControlProvider::SaveSettings()
```

Передаёт управление PlasticSourceControlSettings.SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает PlasticSourceControlSettings.SaveSettings()
```

<a id="sym-154054"></a>

## FPlasticSourceControlProvider::CreateWorker

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 218 · prototype

```
TSharedPtr<class IPlasticSourceControlWorker,ESPMode::ThreadSafe> FPlasticSourceControlProvider::CreateWorker(const FName & InOperationName)
```

[Разбор связанной реализации](symbols-0154.md#sym-153980)

Комментарий исходника

```
Helper function for Execute()
```

<a id="sym-154055"></a>

## FPlasticSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 221 · prototype

```
ECommandResult::Type FPlasticSourceControlProvider::ExecuteSynchronousCommand(class FPlasticSourceControlCommand & InCommand,const FText & Task)
```

[Разбор связанной реализации](symbols-0154.md#sym-153989)

Комментарий исходника

```
Helper function for running command synchronously.
```

<a id="sym-154056"></a>

## FPlasticSourceControlProvider::IssueCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 223 · prototype

```
ECommandResult::Type FPlasticSourceControlProvider::IssueCommand(class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153990)

Комментарий исходника

```
Issue a command asynchronously if possible.
```

<a id="sym-154057"></a>

## FPlasticSourceControlProvider::OutputCommandMessages

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 226 · prototype

```
void FPlasticSourceControlProvider::OutputCommandMessages(const class FPlasticSourceControlCommand & InCommand) const
```

[Разбор связанной реализации](symbols-0154.md#sym-153982)

Комментарий исходника

```
Output any messages this command holds
```

<a id="sym-154058"></a>

## FPlasticSourceControlProvider::UpdateWorkspaceStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 229 · prototype

```
void FPlasticSourceControlProvider::UpdateWorkspaceStatus(const class FPlasticSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0154.md#sym-153983)

Комментарий исходника

```
Update workspace status on Connect and UpdateStatus operations
```

<a id="sym-154059"></a>

## FPlasticSourceControlProvider::HandlePackageSaved

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlProvider.h, строка 232 · prototype

```
void FPlasticSourceControlProvider::HandlePackageSaved(const FString & InPackageFilename,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0154.md#sym-153949)

Комментарий исходника

```
Called after a package has been saved to disk, to update the source control cache
```

<a id="sym-154060"></a>

## FPlasticSourceControlRevision::Get

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 14 · function

```
bool FPlasticSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency) const
```

AST · строки 14–78

```
17 Если (InOutFilename.IsEmpty())
20   Вызывает IFileManager::Get().MakeDirectory(*FPaths::DiffDir(), true)
22   Объявляет — FString TempFileName;
23   Если (ShelveId != ISourceControlState::INVALID_REVISION)
25     Записывает в TempFileName значение FString::Printf(TEXT("%stemp-sh%d-%s"), *FPaths::DiffDir(), ShelveId, *FPaths::GetCleanFilename(Filename))
27   Иначе
27     Если (RevisionId != ISourceControlState::INVALID_REVISION)
29       Записывает в TempFileName значение FString::Printf(TEXT("%stemp-rev%d-%s"), *FPaths::DiffDir(), RevisionId, *FPaths::GetCleanFilename(Filename))
31     Иначе
33       Записывает в TempFileName значение FString::Printf(TEXT("%stemp-cs%d-%s"), *FPaths::DiffDir(), ChangesetNumber, *FPaths::GetCleanFilename(Filename))
35   Записывает в InOutFilename значение FPaths::ConvertRelativePathToFull(TempFileName)
38 Объявляет — bool bCommandSuccessful = false;
39 Если (FPaths::FileExists(InOutFilename))
41   Записывает в bCommandSuccessful значение true
43 Иначе
45   Объявляет — FString RevisionSpecification;
46   Если (ShelveId != ISourceControlState::INVALID_REVISION)
50     Записывает в RevisionSpecification значение FString::Printf(TEXT("rev:%s#sh:%d"), *Filename, ShelveId)
52   Иначе
52     Если (RevisionId != ISourceControlState::INVALID_REVISION)
55       Записывает в RevisionSpecification значение FString::Printf(TEXT("rev:revid:%d"), RevisionId)
57     Иначе
57       Если (State)
60         Записывает в RevisionSpecification значение FString::Printf(TEXT("rev:%s#cs:%d@%s"), *Filename, ChangesetNumber, *State->RepSpec)
62       Иначе
64         Вызывает UE_LOGF(LogSourceControl, Error, "Unknown revision for %ls!", *Filename)
67   Если (!RevisionSpecification.IsEmpty())
69     Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunGetFile(RevisionSpecification, InOutFilename)
71   Если (!bCommandSuccessful && FPaths::FileExists(InOutFilename))
74     Вызывает IFileManager::Get().Delete(*InOutFilename)
77 Возвращает bCommandSuccessful
```

<a id="sym-154061"></a>

## FPlasticSourceControlRevision::GetAnnotated

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 80 · function

```
bool FPlasticSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–89

```
88 Возвращает false
```

<a id="sym-154062"></a>

## FPlasticSourceControlRevision::GetAnnotated

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 91 · function

```
bool FPlasticSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–95

```
94 Возвращает false
```

<a id="sym-154063"></a>

## FPlasticSourceControlRevision::GetFilename

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 97 · function

```
const FString & FPlasticSourceControlRevision::GetFilename() const
```

Границы Ctags · строки 97–100

```
99 Возвращает Filename
```

<a id="sym-154064"></a>

## FPlasticSourceControlRevision::GetRevisionNumber

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 102 · function

```
int32 FPlasticSourceControlRevision::GetRevisionNumber() const
```

AST · строки 102–105

```
104 Возвращает ChangesetNumber
```

<a id="sym-154065"></a>

## FPlasticSourceControlRevision::GetRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 107 · function

```
const FString & FPlasticSourceControlRevision::GetRevision() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Revision
```

<a id="sym-154066"></a>

## FPlasticSourceControlRevision::GetDescription

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 112 · function

```
const FString & FPlasticSourceControlRevision::GetDescription() const
```

Границы Ctags · строки 112–115

```
114 Возвращает Description
```

<a id="sym-154067"></a>

## FPlasticSourceControlRevision::GetUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 117 · function

```
const FString & FPlasticSourceControlRevision::GetUserName() const
```

Границы Ctags · строки 117–120

```
119 Возвращает UserName
```

<a id="sym-154068"></a>

## FPlasticSourceControlRevision::GetClientSpec

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 122 · function

```
const FString & FPlasticSourceControlRevision::GetClientSpec() const
```

Границы Ctags · строки 122–126

```
125 Возвращает Branch
```

<a id="sym-154069"></a>

## FPlasticSourceControlRevision::GetAction

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 128 · function

```
const FString & FPlasticSourceControlRevision::GetAction() const
```

Границы Ctags · строки 128–131

```
130 Возвращает Action
```

<a id="sym-154070"></a>

## FPlasticSourceControlRevision::GetBranchSource

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 133 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlRevision::GetBranchSource() const
```

AST · строки 133–137

```
136 Возвращает BranchSource
```

<a id="sym-154071"></a>

## FPlasticSourceControlRevision::GetDate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 139 · function

```
const FDateTime & FPlasticSourceControlRevision::GetDate() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Date
```

<a id="sym-154072"></a>

## FPlasticSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 144 · function

```
int32 FPlasticSourceControlRevision::GetCheckInIdentifier() const
```

AST · строки 144–147

```
146 Возвращает ChangesetNumber
```

<a id="sym-154073"></a>

## FPlasticSourceControlRevision::GetFileSize

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.cpp, строка 149 · function

```
int32 FPlasticSourceControlRevision::GetFileSize() const
```

AST · строки 149–152

```
151 Возвращает FileSize
```

<a id="sym-154074"></a>

## FPlasticSourceControlRevision::FPlasticSourceControlRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 15 · function

```
FPlasticSourceControlRevision::FPlasticSourceControlRevision()
```

AST · строки 15–21

```
16 Инициализирует — : ChangesetNumber(ISourceControlState::INVALID_REVISION) , RevisionId(ISourceControlState::INVALID_REVISION) , Date(0) , FileSize(0)
20 Пустое тело функции.
```

<a id="sym-154075"></a>

## FPlasticSourceControlRevision::Get

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 24 · prototype

```
bool FPlasticSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency=EConcurrency::Synchronous) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154060)

Комментарий исходника

```
ISourceControlRevision interface
```

<a id="sym-154076"></a>

## FPlasticSourceControlRevision::GetAnnotated

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 25 · prototype

```
bool FPlasticSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154061)

<a id="sym-154077"></a>

## FPlasticSourceControlRevision::GetAnnotated

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 26 · prototype

```
bool FPlasticSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154062)

<a id="sym-154078"></a>

## FPlasticSourceControlRevision::GetFilename

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 27 · prototype

```
const FString & FPlasticSourceControlRevision::GetFilename() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154063)

<a id="sym-154079"></a>

## FPlasticSourceControlRevision::GetRevisionNumber

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 28 · prototype

```
int32 FPlasticSourceControlRevision::GetRevisionNumber() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154064)

<a id="sym-154080"></a>

## FPlasticSourceControlRevision::GetRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 29 · prototype

```
const FString & FPlasticSourceControlRevision::GetRevision() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154065)

<a id="sym-154081"></a>

## FPlasticSourceControlRevision::GetDescription

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 30 · prototype

```
const FString & FPlasticSourceControlRevision::GetDescription() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154066)

<a id="sym-154082"></a>

## FPlasticSourceControlRevision::GetUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 31 · prototype

```
const FString & FPlasticSourceControlRevision::GetUserName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154067)

<a id="sym-154083"></a>

## FPlasticSourceControlRevision::GetClientSpec

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 32 · prototype

```
const FString & FPlasticSourceControlRevision::GetClientSpec() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154068)

<a id="sym-154084"></a>

## FPlasticSourceControlRevision::GetAction

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 33 · prototype

```
const FString & FPlasticSourceControlRevision::GetAction() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154069)

<a id="sym-154085"></a>

## FPlasticSourceControlRevision::GetBranchSource

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 34 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlRevision::GetBranchSource() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154070)

<a id="sym-154086"></a>

## FPlasticSourceControlRevision::GetDate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 35 · prototype

```
const FDateTime & FPlasticSourceControlRevision::GetDate() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154071)

<a id="sym-154087"></a>

## FPlasticSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 36 · prototype

```
int32 FPlasticSourceControlRevision::GetCheckInIdentifier() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154072)

<a id="sym-154088"></a>

## FPlasticSourceControlRevision::GetFileSize

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlRevision.h, строка 37 · prototype

```
int32 FPlasticSourceControlRevision::GetFileSize() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154073)

<a id="sym-154089"></a>

## FPlasticSourceControlSettings::GetBinaryPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 21 · function

```
FString FPlasticSourceControlSettings::GetBinaryPath() const
```

AST · строки 21–25

```
23 Объявляет — FScopeLock ScopeLock(&CriticalSection);
24 Возвращает BinaryPath
```

<a id="sym-154090"></a>

## FPlasticSourceControlSettings::SetBinaryPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 27 · function

```
bool FPlasticSourceControlSettings::SetBinaryPath(const FString & InString)
```

AST · строки 27–36

```
29 Объявляет — FScopeLock ScopeLock(&CriticalSection);
30 Объявляет — const bool bChanged = (BinaryPath != InString);
31 Если (bChanged)
33   Записывает в BinaryPath значение InString
35 Возвращает bChanged
```

<a id="sym-154091"></a>

## FPlasticSourceControlSettings::GetUpdateStatusAtStartup

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 38 · function

```
bool FPlasticSourceControlSettings::GetUpdateStatusAtStartup() const
```

AST · строки 38–42

```
40 Объявляет — FScopeLock ScopeLock(&CriticalSection);
41 Возвращает bUpdateStatusAtStartup
```

<a id="sym-154092"></a>

## FPlasticSourceControlSettings::SetUpdateStatusAtStartup

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 44 · function

```
void FPlasticSourceControlSettings::SetUpdateStatusAtStartup(const bool bInUpdateStatusAtStartup)
```

AST · строки 44–48

```
46 Объявляет — FScopeLock ScopeLock(&CriticalSection);
47 Записывает в bUpdateStatusAtStartup значение bInUpdateStatusAtStartup
```

<a id="sym-154093"></a>

## FPlasticSourceControlSettings::GetUpdateStatusOtherBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 50 · function

```
bool FPlasticSourceControlSettings::GetUpdateStatusOtherBranches() const
```

AST · строки 50–54

```
52 Объявляет — FScopeLock ScopeLock(&CriticalSection);
53 Возвращает bUpdateStatusOtherBranches
```

<a id="sym-154094"></a>

## FPlasticSourceControlSettings::SetUpdateStatusOtherBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 56 · function

```
void FPlasticSourceControlSettings::SetUpdateStatusOtherBranches(const bool bInUpdateStatusOtherBranches)
```

AST · строки 56–60

```
58 Объявляет — FScopeLock ScopeLock(&CriticalSection);
59 Записывает в bUpdateStatusOtherBranches значение bInUpdateStatusOtherBranches
```

<a id="sym-154095"></a>

## FPlasticSourceControlSettings::GetViewLocalChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 62 · function

```
bool FPlasticSourceControlSettings::GetViewLocalChanges() const
```

AST · строки 62–66

```
64 Объявляет — FScopeLock ScopeLock(&CriticalSection);
65 Возвращает bViewLocalChanges
```

<a id="sym-154096"></a>

## FPlasticSourceControlSettings::SetViewLocalChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 68 · function

```
void FPlasticSourceControlSettings::SetViewLocalChanges(const bool bInViewLocalChanges)
```

AST · строки 68–72

```
70 Объявляет — FScopeLock ScopeLock(&CriticalSection);
71 Записывает в bViewLocalChanges значение bInViewLocalChanges
```

<a id="sym-154097"></a>

## FPlasticSourceControlSettings::GetEnableVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 74 · function

```
bool FPlasticSourceControlSettings::GetEnableVerboseLogs() const
```

AST · строки 74–78

```
76 Объявляет — FScopeLock ScopeLock(&CriticalSection);
77 Возвращает bEnableVerboseLogs
```

<a id="sym-154098"></a>

## FPlasticSourceControlSettings::SetEnableVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 80 · function

```
void FPlasticSourceControlSettings::SetEnableVerboseLogs(const bool bInEnableVerboseLogs)
```

AST · строки 80–84

```
82 Объявляет — FScopeLock ScopeLock(&CriticalSection);
83 Записывает в bEnableVerboseLogs значение bInEnableVerboseLogs
```

<a id="sym-154099"></a>

## FPlasticSourceControlSettings::LoadSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 87 · function

```
void FPlasticSourceControlSettings::LoadSettings()
```

AST · строки 87–96

```
89 Объявляет — FScopeLock ScopeLock(&CriticalSection);
90 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
91 Вызывает GConfig->GetString(*PlasticSettingsConstants::SettingsSection, TEXT("BinaryPath"), BinaryPath, IniFile)
92 Вызывает GConfig->GetBool(*PlasticSettingsConstants::SettingsSection, TEXT("UpdateStatusAtStartup"), bUpdateStatusAtStartup, IniFile)
93 Вызывает GConfig->GetBool(*PlasticSettingsConstants::SettingsSection, TEXT("UpdateStatusOtherBranches"), bUpdateStatusOtherBranches, IniFile)
94 Вызывает GConfig->GetBool(*PlasticSettingsConstants::SettingsSection, TEXT("ViewLocalChanges"), bViewLocalChanges, IniFile)
95 Вызывает GConfig->GetBool(*PlasticSettingsConstants::SettingsSection, TEXT("EnableVerboseLogs"), bEnableVerboseLogs, IniFile)
```

<a id="sym-154100"></a>

## FPlasticSourceControlSettings::SaveSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.cpp, строка 98 · function

```
void FPlasticSourceControlSettings::SaveSettings() const
```

AST · строки 98–107

```
100 Объявляет — FScopeLock ScopeLock(&CriticalSection);
101 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
102 Вызывает GConfig->SetString(*PlasticSettingsConstants::SettingsSection, TEXT("BinaryPath"), *BinaryPath, IniFile)
103 Вызывает GConfig->SetBool(*PlasticSettingsConstants::SettingsSection, TEXT("UpdateStatusAtStartup"), bUpdateStatusAtStartup, IniFile)
104 Вызывает GConfig->SetBool(*PlasticSettingsConstants::SettingsSection, TEXT("UpdateStatusOtherBranches"), bUpdateStatusOtherBranches, IniFile)
105 Вызывает GConfig->SetBool(*PlasticSettingsConstants::SettingsSection, TEXT("ViewLocalChanges"), bViewLocalChanges, IniFile)
106 Вызывает GConfig->SetBool(*PlasticSettingsConstants::SettingsSection, TEXT("EnableVerboseLogs"), bEnableVerboseLogs, IniFile)
```

<a id="sym-154101"></a>

## FPlasticSourceControlSettings::GetBinaryPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 11 · prototype

```
FString FPlasticSourceControlSettings::GetBinaryPath() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154089)

Комментарий исходника

```
Get/Set the Plastic Binary Path
```

<a id="sym-154102"></a>

## FPlasticSourceControlSettings::SetBinaryPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 12 · prototype

```
bool FPlasticSourceControlSettings::SetBinaryPath(const FString & InString)
```

[Разбор связанной реализации](symbols-0155.md#sym-154090)

<a id="sym-154103"></a>

## FPlasticSourceControlSettings::GetUpdateStatusAtStartup

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 15 · prototype

```
bool FPlasticSourceControlSettings::GetUpdateStatusAtStartup() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154091)

Комментарий исходника

```
Enable an asynchronous "Update Status" at Editor Startup (default is no, can take a long time).
```

<a id="sym-154104"></a>

## FPlasticSourceControlSettings::SetUpdateStatusAtStartup

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 16 · prototype

```
void FPlasticSourceControlSettings::SetUpdateStatusAtStartup(const bool bInUpdateStatusAtStartup)
```

[Разбор связанной реализации](symbols-0155.md#sym-154092)

<a id="sym-154105"></a>

## FPlasticSourceControlSettings::GetUpdateStatusOtherBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 19 · prototype

```
bool FPlasticSourceControlSettings::GetUpdateStatusOtherBranches() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154093)

Комментарий исходника

```
Enable Update status to call "history" to detect recent changesets on other branches (can be slow).
```

<a id="sym-154106"></a>

## FPlasticSourceControlSettings::SetUpdateStatusOtherBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 20 · prototype

```
void FPlasticSourceControlSettings::SetUpdateStatusOtherBranches(const bool bInUpdateStatusOtherBranches)
```

[Разбор связанной реализации](symbols-0155.md#sym-154094)

<a id="sym-154107"></a>

## FPlasticSourceControlSettings::GetViewLocalChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 23 · prototype

```
bool FPlasticSourceControlSettings::GetViewLocalChanges() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154095)

Комментарий исходника

```
Enable the "View Changes" (changelists) window to also display locally Changed and Private files (can be slow).
```

<a id="sym-154108"></a>

## FPlasticSourceControlSettings::SetViewLocalChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 24 · prototype

```
void FPlasticSourceControlSettings::SetViewLocalChanges(const bool bInViewLocalChanges)
```

[Разбор связанной реализации](symbols-0155.md#sym-154096)

<a id="sym-154109"></a>

## FPlasticSourceControlSettings::GetEnableVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 27 · prototype

```
bool FPlasticSourceControlSettings::GetEnableVerboseLogs() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154097)

Комментарий исходника

```
Enable LogSourceControl Verbose logs
```

<a id="sym-154110"></a>

## FPlasticSourceControlSettings::SetEnableVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 28 · prototype

```
void FPlasticSourceControlSettings::SetEnableVerboseLogs(const bool bInEnableVerboseLogs)
```

[Разбор связанной реализации](symbols-0155.md#sym-154098)

<a id="sym-154111"></a>

## FPlasticSourceControlSettings::LoadSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 31 · prototype

```
void FPlasticSourceControlSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0155.md#sym-154099)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-154112"></a>

## FPlasticSourceControlSettings::SaveSettings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlSettings.h, строка 34 · prototype

```
void FPlasticSourceControlSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154100)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-154113"></a>

## PlasticSourceControlShell::_CleanupBackgroundCommandLineShell

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 47 · function

```
void PlasticSourceControlShell::_CleanupBackgroundCommandLineShell()
```

AST · строки 47–53

```
49 Вызывает FPlatformProcess::ClosePipe(ShellOutputPipeRead, ShellOutputPipeWrite)
50 Вызывает FPlatformProcess::ClosePipe(ShellInputPipeRead, ShellInputPipeWrite)
51 Записывает в ShellOutputPipeRead значение ShellOutputPipeWrite = nullptr
52 Записывает в ShellInputPipeRead значение ShellInputPipeWrite = nullptr
```

<a id="sym-154114"></a>

## PlasticSourceControlShell::_GetShellIsWarmedUp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 55 · function

```
bool PlasticSourceControlShell::_GetShellIsWarmedUp()
```

AST · строки 55–58

```
57 Возвращает bShellIsWarmedUp
```

<a id="sym-154115"></a>

## PlasticSourceControlShell::_SetShellIsWarmedUp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 60 · function

```
void PlasticSourceControlShell::_SetShellIsWarmedUp()
```

Выполняет присваивание bShellIsWarmedUp из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в bShellIsWarmedUp значение true
```

<a id="sym-154116"></a>

## PlasticSourceControlShell::_StartBackgroundPlasticShell

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 66 · function

```
bool PlasticSourceControlShell::_StartBackgroundPlasticShell(const FString & InPathToPlasticBinary,const FString & InWorkingDirectory)
```

AST · строки 66–111

```
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlShell::_StartBackgroundPlasticShell)
70 Объявляет — const FString FullCommand(TEXT("shell --encoding=UTF-8"));
72 Объявляет — const bool bLaunchDetached = false;
73 Объявляет — const bool bLaunchHidden = true;
74 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
76 Записывает в bShellIsWarmedUp значение false
78 Объявляет — const double StartTimestamp = FPlatformTime::Seconds();
80 Вызывает verify(FPlatformProcess::CreatePipe(ShellOutputPipeRead, ShellOutputPipeWrite, false))
81 Вызывает verify(FPlatformProcess::CreatePipe(ShellInputPipeRead, ShellInputPipeWrite, true))
83 Ветка препроцессора — #if !PLATFORM_LINUX // PLATFORM_WINDOWS || PLATFORM_MAC
84   Записывает в ShellProcessHandle значение FPlatformProcess::CreateProc(*InPathToPlasticBinary, *FullCommand, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, nullptr, 0, *InWorkingDirectory, ShellOutputPipeWrite, ShellInputPipeRead)
85   Ветка препроцессора — #else // PLATFORM_LINUX
87     Объявляет — char OriginalWorkingDirectory[PATH_MAX];
88     Вызывает getcwd(OriginalWorkingDirectory, PATH_MAX)
89     Вызывает chdir(TCHAR_TO_ANSI(*InWorkingDirectory))
91     Записывает в ShellProcessHandle значение FPlatformProcess::CreateProc(*InPathToPlasticBinary, *FullCommand, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, nullptr, 0, nullptr, ShellOutputPipeWrite, ShellInputPipeRead)
94     Вызывает chdir(OriginalWorkingDirectory)
97 Если (!ShellProcessHandle.IsValid())
99   Вызывает UE_LOGF(LogSourceControl, Warning, "Failed to launch 'cm shell'")
100   Вызывает _CleanupBackgroundCommandLineShell()
102 Иначе
104   Объявляет — const double ElapsedTime = (FPlatformTime::Seconds() - StartTimestamp);
105   Вызывает UE_LOGF(LogSourceControl, Verbose, "_StartBackgroundPlasticShell: '%ls %ls' ok (in %.3lfs, handle %lld)", *InPathToPlasticBinary, *FullCommand, ElapsedTime, uint64(ShellProcessHandle.Get()))
106   Записывает в ShellCommandCounter значение 0
107   Записывает в ShellCumulatedTime значение ElapsedTime
110 Возвращает ShellProcessHandle.IsValid()
```

<a id="sym-154117"></a>

## PlasticSourceControlShell::_ExitBackgroundCommandLineShell

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 115 · function

```
void PlasticSourceControlShell::_ExitBackgroundCommandLineShell(const bool bInForceExit=false)
```

AST · строки 115–155

```
117 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlShell::_ExitBackgroundCommandLineShell)
119 Если (ShellProcessHandle.IsValid())
121   Если (FPlatformProcess::IsProcRunning(ShellProcessHandle))
123     Если (bInForceExit)
125       Вызывает UE_LOGF(LogSourceControl, Verbose, "_ExitBackgroundCommandLineShell: TerminateProc")
126       Вызывает FPlatformProcess::TerminateProc(ShellProcessHandle)
128     Иначе
131       Вызывает UE_LOGF(LogSourceControl, Verbose, "_ExitBackgroundCommandLineShell: exit...")
132       Вызывает FPlatformProcess::WritePipe(ShellInputPipeWrite, TEXT("exit"))
134       Объявляет — const double Timeout = 1.0;
135       Объявляет — const double StartTimestamp = FPlatformTime::Seconds();
136       Цикл с условием — while (FPlatformProcess::IsProcRunning(ShellProcessHandle))
138         Если ((FPlatformTime::Seconds() - StartTimestamp) > Timeout)
140           Вызывает UE_LOGF(LogSourceControl, Warning, "_ExitBackgroundCommandLineShell: cm shell didn't stop gracefully in %lfs.", Timeout)
141           Вызывает FPlatformProcess::TerminateProc(ShellProcessHandle)
142           Выходит из ближайшего цикла или switch — break;
144         Вызывает FPlatformProcess::Sleep(0.01f)
148   Иначе
150     Вызывает UE_LOGF(LogSourceControl, Verbose, "_ExitBackgroundCommandLineShell: 'cm shell' already stopped")
152   Вызывает FPlatformProcess::CloseProc(ShellProcessHandle)
153   Вызывает _CleanupBackgroundCommandLineShell()
```

<a id="sym-154118"></a>

## PlasticSourceControlShell::_RestartBackgroundCommandLineShell

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 159 · function

```
void PlasticSourceControlShell::_RestartBackgroundCommandLineShell(const bool bInForceExit=false)
```

AST · строки 159–167

```
161 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
162 Объявляет — const FString& PathToPlasticBinary = Provider.AccessSettings().GetBinaryPath();
163 Объявляет — const FString& WorkingDirectory = Provider.GetPathToWorkspaceRoot();
165 Вызывает _ExitBackgroundCommandLineShell(bInForceExit)
166 Вызывает _StartBackgroundPlasticShell(PathToPlasticBinary, WorkingDirectory)
```

<a id="sym-154119"></a>

## PlasticSourceControlShell::_RunCommandInternal

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 170 · function

```
bool PlasticSourceControlShell::_RunCommandInternal(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,FString & OutResults,FString & OutErrors)
```

AST · строки 170–321

```
172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlShell::_RunCommandInternal)
174 Объявляет — bool bResult = false;
176 Операция — ShellCommandCounter++
179 Если (!FPlatformProcess::IsProcRunning(ShellProcessHandle))
181   Вызывает UE_LOGF(LogSourceControl, Warning, "RunCommand: 'cm shell' has stopped. Restarting!")
182   Вызывает _RestartBackgroundCommandLineShell()
186 Объявляет — FString FullCommand = InCommand;
188 Перебор — for (const FString& Parameter : InParameters)
190   Обновляет FullCommand операцией += с TEXT(" ")
191   Обновляет FullCommand операцией += с Parameter
193 Перебор — for (const FString& File : InFiles)
195   Обновляет FullCommand операцией += с TEXT(" \"")
196   Обновляет FullCommand операцией += с File
197   Обновляет FullCommand операцией += с TEXT("\"")
199 Объявляет — const FString LoggableCommand = FullCommand.Left(256);
200 Вызывает UE_LOGF(LogSourceControl, Verbose, "RunCommand: '%ls' (%d chars, %d files)", *LoggableCommand, FullCommand.Len()+1, InFiles.Num())
201 Обновляет FullCommand операцией += с TEXT('\n')
206 Объявляет — const FTCHARToUTF8 FullCommandUtf8(*FullCommand);
207 Объявляет — const bool bWriteOk = FPlatformProcess::WritePipe(ShellInputPipeWrite, reinterpret_cast<const uint8*>(FullCommandUtf8.Get()), FullCommandUtf8.Length());
210 Объявляет — static const double Timeout = 180.0;
211 Объявляет — const double StartTimestamp = FPlatformTime::Seconds();
212 Объявляет — double LastActivity = StartTimestamp;
213 Объявляет — double LastLog = StartTimestamp;
214 Объявляет — static const double LogInterval = 5.0;
215 Объявляет — int32 PreviousLogLen = 0;
216 Цикл с условием — while (FPlatformProcess::IsProcRunning(ShellProcessHandle))
218   Объявляет — FString Output = FPlatformProcess::ReadPipe(ShellOutputPipeRead);
219   Если (!Output.IsEmpty())
221     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlShell::_RunCommandInternal::ParseOutput)
223     Записывает в LastActivity значение FPlatformTime::Seconds()
224     Вызывает OutResults.Append(MoveTemp(Output))
226     Объявляет — const uint32 IndexCommandResult = OutResults.Find(ShellCommandResultText, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
227     Если (INDEX_NONE != IndexCommandResult)
229       Объявляет — const uint32 IndexEndResult = OutResults.Find(pchDelim, ESearchCase::CaseSensitive, ESearchDir::FromStart, IndexCommandResult + 14);
230       Если (INDEX_NONE != IndexEndResult)
232         Объявляет — const FString Result = OutResults.Mid(IndexCommandResult + 14, IndexEndResult - IndexCommandResult - 14);
233         Объявляет — const int32 ResultCode = FCString::Atoi(*Result);
234         Записывает в bResult значение (ResultCode == 0)
236         Вызывает OutResults.RemoveAt(IndexCommandResult, OutResults.Len() - IndexCommandResult)
237         Выходит из ближайшего цикла или switch — break;
242     Объявляет — const uint32 IndexPrompt = OutResults.Find(ShellUserInteractText, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
243     Если (INDEX_NONE != IndexPrompt)
245       Объявляет — const FText ShellRequiresInteractionError(LOCTEXT("SourceControlShell_AskAuthenticate", "Unity Version Control command line requires user interaction.\nSign in using the Unity Version Control client."));
246       Вызывает FNotification::DisplayFailure(ShellRequiresInteractionError)
249       Вызывает _RestartBackgroundCommandLineShell(true)
250       Выходит из ближайшего цикла или switch — break;
253   Иначе
253     Если ((FPlatformTime::Seconds() - LastLog > LogInterval) && (PreviousLogLen < OutResults.Len()))
256       Вызывает UE_LOGF(LogSourceControl, Log, "RunCommand: '%ls' in progress for %.3lfs... (%d chars):\n%ls", *InCommand, (FPlatformTime::Seconds() - StartTimestamp), OutResults.Len() - PreviousLogLen, *OutResults.Mid(PreviousLogLen))
257       Записывает в PreviousLogLen значение OutResults.Len()
258       Записывает в LastLog значение FPlatformTime::Seconds()
260     Иначе
260       Если (FPlatformTime::Seconds() - LastActivity > Timeout)
263         Вызывает UE_LOGF(LogSourceControl, Error, "RunCommand: '%ls' TIMEOUT after %.3lfs output (%d chars):\n%ls", *InCommand, (FPlatformTime::Seconds() - StartTimestamp), OutResults.Len(), *OutResults.Mid(PreviousLogLen))
264         Вызывает _RestartBackgroundCommandLineShell(true)
266         Записывает в OutErrors значение MoveTemp(OutResults)
267         Возвращает false
269       Иначе
269         Если (IsEngineExitRequested())
271           Вызывает UE_LOGF(LogSourceControl, Warning, "RunCommand: '%ls' Engine Exit was requested after %.3lfs output (%d chars):\n%ls", *InCommand, (FPlatformTime::Seconds() - StartTimestamp), OutResults.Len() - PreviousLogLen, *OutResults.Mid(PreviousLogLen))
272           Вызывает _ExitBackgroundCommandLineShell()
275   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlShell::_RunCommandInternal::Sleep)
276   Вызывает FPlatformProcess::Sleep(0.001f)
278 Объявляет — const double ElapsedTime = (FPlatformTime::Seconds() - StartTimestamp);
280 Если (!InCommand.Equals(TEXT("exit")))
282   Если (!FPlatformProcess::IsProcRunning(ShellProcessHandle))
285     Вызывает UE_LOGF(LogSourceControl, Error, "RunCommand: '%ls' 'cm shell' stopped after %.3lfs output (%d chars):\n%ls", *LoggableCommand, ElapsedTime, OutResults.Len(), *OutResults.Left(4096))
287   Иначе
287     Если (!bResult)
289       Вызывает UE_LOGF(LogSourceControl, Warning, "RunCommand: '%ls' (in %.3lfs) output (%d chars):\n%ls", *LoggableCommand, ElapsedTime, OutResults.Len(), *OutResults.Left(4096))
291     Иначе
293       Если (PreviousLogLen > 0)
295         Вызывает UE_LOGF(LogSourceControl, Log, "RunCommand: '%ls' (in %.3lfs) output (%d chars):\n%ls", *LoggableCommand, ElapsedTime, OutResults.Len(), *OutResults.Mid(PreviousLogLen).Left(4096))
297       Иначе
299         Если (OutResults.Len() <= 200)
301           Вызывает UE_LOGF(LogSourceControl, Log, "RunCommand: '%ls' (in %.3lfs) output (%d chars):\n%ls", *LoggableCommand, ElapsedTime, OutResults.Len(), *OutResults)
303         Иначе
305           Вызывает UE_LOGF(LogSourceControl, Log, "RunCommand: '%ls' (in %.3lfs) (output %d chars not displayed)", *LoggableCommand, ElapsedTime, OutResults.Len())
306           Вызывает UE_LOGF(LogSourceControl, Verbose, "\n%ls", *OutResults.Left(4096))
306           Операция — ;
312 Если (!bResult)
314   Записывает в OutErrors значение MoveTemp(OutResults)
317 Обновляет ShellCumulatedTime операцией += с ElapsedTime
318 Вызывает UE_LOGF(LogSourceControl, Verbose, "RunCommand: cumulated time spent in shell: %.3lfs (count %zu)", ShellCumulatedTime, ShellCommandCounter)
320 Возвращает bResult
```

<a id="sym-154120"></a>

## PlasticSourceControlShell::Launch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 324 · function

```
bool PlasticSourceControlShell::Launch(const FString & InPathToPlasticBinary,const FString & InWorkingDirectory)
```

AST · строки 324–333

```
327 Объявляет — FScopeLock Lock(&ShellCriticalSection);
330 Вызывает _ExitBackgroundCommandLineShell()
332 Возвращает _StartBackgroundPlasticShell(InPathToPlasticBinary, InWorkingDirectory)
```

<a id="sym-154121"></a>

## PlasticSourceControlShell::Terminate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 336 · function

```
void PlasticSourceControlShell::Terminate()
```

AST · строки 336–342

```
339 Объявляет — FScopeLock Lock(&ShellCriticalSection);
341 Вызывает _ExitBackgroundCommandLineShell()
```

<a id="sym-154122"></a>

## PlasticSourceControlShell::SetShellIsWarmedUp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 344 · function

```
void PlasticSourceControlShell::SetShellIsWarmedUp()
```

AST · строки 344–349

```
346 Объявляет — FScopeLock Lock(&ShellCriticalSection);
348 Вызывает _SetShellIsWarmedUp()
```

<a id="sym-154123"></a>

## PlasticSourceControlShell::GetShellIsWarmedUp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 351 · function

```
bool PlasticSourceControlShell::GetShellIsWarmedUp()
```

AST · строки 351–356

```
353 Объявляет — FScopeLock Lock(&ShellCriticalSection);
355 Возвращает _GetShellIsWarmedUp()
```

<a id="sym-154124"></a>

## PlasticSourceControlShell::RunCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.cpp, строка 359 · function

```
bool PlasticSourceControlShell::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,FString & OutResults,FString & OutErrors)
```

AST · строки 359–365

```
362 Объявляет — FScopeLock Lock(&ShellCriticalSection);
364 Возвращает _RunCommandInternal(InCommand, InParameters, InFiles, OutResults, OutErrors)
```

<a id="sym-154125"></a>

## PlasticSourceControlShell::Launch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.h, строка 23 · prototype

```
bool PlasticSourceControlShell::Launch(const FString & InPathToPlasticBinary,const FString & InWorkspaceRoot)
```

[Разбор связанной реализации](symbols-0155.md#sym-154120)

Комментарий исходника

```
Launch the Unity Version Control "shell" command line process to run it in the background.

@param	InPathToPlasticBinary	The path to the Plastic binary
@param	InWorkspaceRoot			The workspace from where to run the command - usually the Game directory
@returns true if the command succeeded and returned no errors
```

<a id="sym-154126"></a>

## PlasticSourceControlShell::Terminate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.h, строка 26 · prototype

```
void PlasticSourceControlShell::Terminate()
```

[Разбор связанной реализации](symbols-0155.md#sym-154121)

Комментарий исходника

```
Terminate the background 'cm shell' process and associated pipes
```

<a id="sym-154127"></a>

## PlasticSourceControlShell::SetShellIsWarmedUp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.h, строка 29 · prototype

```
void PlasticSourceControlShell::SetShellIsWarmedUp()
```

[Разбор связанной реализации](symbols-0155.md#sym-154122)

Комментарий исходника

```
Mark the current shell process as already warmed up - i.e. we already ran a preliminary 'status' command.
```

<a id="sym-154128"></a>

## PlasticSourceControlShell::GetShellIsWarmedUp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.h, строка 36 · prototype

```
bool PlasticSourceControlShell::GetShellIsWarmedUp()
```

[Разбор связанной реализации](symbols-0155.md#sym-154123)

Комментарий исходника

```
Retrieve whether the current shell process was already warmed up - i.e. we already ran a preliminary 'status' command.

@returns true if the shell process was already warmed up
```

<a id="sym-154129"></a>

## PlasticSourceControlShell::RunCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlShell.h, строка 49 · prototype

```
bool PlasticSourceControlShell::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,FString & OutResults,FString & OutErrors)
```

[Разбор связанной реализации](symbols-0155.md#sym-154124)

Комментарий исходника

```
Run a Plastic command - the result is the output of cm, as a multi-line string.

@param	InCommand			The Plastic command - e.g. commit
@param	InParameters		The parameters to the Plastic command
@param	InFiles				The files to be operated on
@param	OutResults			The results (from StdOut) as a multi-line string.
@param	OutErrors			Any errors (from StdErr) as a multi-line string.
@returns true if the command succeeded and returned no errors
```

<a id="sym-154130"></a>

## FPlasticSourceControlState::ToString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 13 · function

```
const TCHAR * FPlasticSourceControlState::ToString() const
```

AST · строки 13–33

```
15 Выбор ветви — switch (WorkspaceState)
17   Ветка EWorkspaceState::Ignored
17     Возвращает TEXT("Ignored")
18   Ветка EWorkspaceState::Controlled
18     Возвращает TEXT("Controlled")
19   Ветка EWorkspaceState::CheckedOutChanged
19     Возвращает TEXT("Checked-out (changed)")
20   Ветка EWorkspaceState::CheckedOutUnchanged
20     Возвращает TEXT("Checked-out (unchanged)")
21   Ветка EWorkspaceState::Added
21     Возвращает TEXT("Added")
22   Ветка EWorkspaceState::Moved
22     Возвращает TEXT("Moved")
23   Ветка EWorkspaceState::Copied
23     Возвращает TEXT("Copied")
24   Ветка EWorkspaceState::Replaced
24     Возвращает TEXT("Replaced")
25   Ветка EWorkspaceState::Deleted
25     Возвращает TEXT("Removed")
26   Ветка EWorkspaceState::LocallyDeleted
26     Возвращает TEXT("Deleted locally")
27   Ветка EWorkspaceState::Changed
27     Возвращает TEXT("Changed")
28   Ветка EWorkspaceState::Conflicted
28     Возвращает TEXT("Conflicted")
29   Ветка EWorkspaceState::Private
29     Возвращает TEXT("Private")
30   Ветка EWorkspaceState::Unknown
31   Ветка default
31     Возвращает TEXT("Unknown")
```

<a id="sym-154131"></a>

## FPlasticSourceControlState::ToText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 35 · function

```
FText FPlasticSourceControlState::ToText() const
```

AST · строки 35–69

```
37 Объявляет — static const FText Ignored = LOCTEXT("Ignored", "Ignored");
38 Объявляет — static const FText Controlled = LOCTEXT("Controlled", "Controlled");
39 Объявляет — static const FText CheckedOutChanged = LOCTEXT("CheckedOutChanged", "Checked-out (changed)");
40 Объявляет — static const FText CheckedOutUnchanged = LOCTEXT("CheckedOutUnchanged", "Checked-out (unchanged)");
41 Объявляет — static const FText Added = LOCTEXT("Added", "Added");
42 Объявляет — static const FText Moved = LOCTEXT("Moved", "Moved");
43 Объявляет — static const FText Copied = LOCTEXT("Copied", "Copied");
44 Объявляет — static const FText Replaced = LOCTEXT("Replaced", "Replaced");
45 Объявляет — static const FText Deleted = LOCTEXT("Deleted", "Removed");
46 Объявляет — static const FText LocallyDeleted = LOCTEXT("LocallyDeleted", "Deleted locally");
47 Объявляет — static const FText Changed = LOCTEXT("Changed", "Changed");
48 Объявляет — static const FText Conflicted = LOCTEXT("Conflicted", "Conflicted");
49 Объявляет — static const FText Private = LOCTEXT("Private", "Private");
50 Объявляет — static const FText Unknown = LOCTEXT("Unknown", "Unknown");
51 Выбор ветви — switch (WorkspaceState)
53   Ветка EWorkspaceState::Ignored
53     Возвращает Ignored
54   Ветка EWorkspaceState::Controlled
54     Возвращает Controlled
55   Ветка EWorkspaceState::CheckedOutChanged
55     Возвращает CheckedOutChanged
56   Ветка EWorkspaceState::CheckedOutUnchanged
56     Возвращает CheckedOutUnchanged
57   Ветка EWorkspaceState::Added
57     Возвращает Added
58   Ветка EWorkspaceState::Moved
58     Возвращает Moved
59   Ветка EWorkspaceState::Copied
59     Возвращает Copied
60   Ветка EWorkspaceState::Replaced
60     Возвращает Replaced
61   Ветка EWorkspaceState::Deleted
61     Возвращает Deleted
62   Ветка EWorkspaceState::LocallyDeleted
62     Возвращает LocallyDeleted
63   Ветка EWorkspaceState::Changed
63     Возвращает Changed
64   Ветка EWorkspaceState::Conflicted
64     Возвращает Conflicted
65   Ветка EWorkspaceState::Private
65     Возвращает Private
66   Ветка EWorkspaceState::Unknown
67   Ветка default
67     Возвращает Unknown
```

<a id="sym-154132"></a>

## FPlasticSourceControlState::GetHistorySize

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 71 · function

```
int32 FPlasticSourceControlState::GetHistorySize() const
```

Возвращает результат History.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает History.Num()
```

<a id="sym-154133"></a>

## FPlasticSourceControlState::GetHistoryItem

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 76 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

AST · строки 76–80

```
78 Вызывает check(History.IsValidIndex(HistoryIndex))
79 Возвращает History[HistoryIndex]
```

<a id="sym-154134"></a>

## FPlasticSourceControlState::FindHistoryRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 82 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

AST · строки 82–93

```
84 Перебор — for (const auto& Revision : History)
86   Если (Revision->GetRevisionNumber() == RevisionNumber)
88     Возвращает Revision
92 Возвращает nullptr
```

<a id="sym-154135"></a>

## FPlasticSourceControlState::FindHistoryRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 95 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

AST · строки 95–106

```
97 Перебор — for (const auto& Revision : History)
99   Если (Revision->GetRevision() == InRevision)
101     Возвращает Revision
105 Возвращает nullptr
```

<a id="sym-154136"></a>

## FPlasticSourceControlState::GetCurrentRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 108 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::GetCurrentRevision() const
```

AST · строки 108–120

```
110 Перебор — for (const auto& Revision : History)
113   Если (Revision->ChangesetNumber == LocalRevisionChangeset)
115     Возвращает Revision
119 Возвращает nullptr
```

<a id="sym-154137"></a>

## FPlasticSourceControlState::GetResolveInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 122 · function

```
ISourceControlState::FResolveInfo FPlasticSourceControlState::GetResolveInfo() const
```

AST · строки 122–125

```
124 Возвращает PendingResolveInfo
```

<a id="sym-154138"></a>

## FPlasticSourceControlState::GetIcon

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 129 · function

```
FSlateIcon FPlasticSourceControlState::GetIcon() const
```

AST · строки 129–179

```
131 Если (!IsCurrent())
133   Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotAtHeadRevision")
136 Если (!IsCheckedOutImplementation())
138   Если (IsCheckedOutOther())
140     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOutByOtherUser", NAME_None, "RevisionControl.CheckedOutByOtherUserBadge")
143   Если (IsRetainedInOtherBranch())
145     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOutByOtherUserOtherBranch", NAME_None, "RevisionControl.CheckedOutByOtherUserOtherBranchBadge")
148   Если (IsModifiedInOtherBranch())
150     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ModifiedOtherBranch", NAME_None, "RevisionControl.ModifiedBadge")
154 Выбор ветви — switch (WorkspaceState)
156   Ветка EWorkspaceState::CheckedOutChanged
157   Ветка EWorkspaceState::CheckedOutUnchanged
158   Ветка EWorkspaceState::Replaced
159     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOut")
160   Ветка EWorkspaceState::Added
161   Ветка EWorkspaceState::Copied
162     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.OpenForAdd")
163   Ветка EWorkspaceState::Moved
164     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Branched")
165   Ветка EWorkspaceState::Deleted
166   Ветка EWorkspaceState::LocallyDeleted
167     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.MarkedForDelete")
168   Ветка EWorkspaceState::Conflicted
169     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Conflicted")
170   Ветка EWorkspaceState::Private
171   Ветка EWorkspaceState::Changed
172     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotInDepot")
173   Ветка EWorkspaceState::Ignored
174   Ветка EWorkspaceState::Unknown
175   Ветка EWorkspaceState::Controlled
176   Ветка default
177     Возвращает FSlateIcon()
```

<a id="sym-154139"></a>

## FPlasticSourceControlState::GetDisplayName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 183 · function

```
FText FPlasticSourceControlState::GetDisplayName() const
```

AST · строки 183–245

```
185 Объявляет — FNumberFormattingOptions NoCommas;
186 Записывает в NoCommas.UseGrouping значение false
187 Если (!IsCurrent())
189   Возвращает FText::Format(LOCTEXT("NotCurrent", "Not at the head revision CS:{0} {1} (local revision is CS:{2})"), FText::AsNumber(DepotRevisionChangeset), FText::FromString(HeadUserName), FText::AsNumber(LocalRevisionChangeset, &NoCommas))
193 Если (!IsCheckedOutImplementation())
195   Если (IsCheckedOutOther())
197     Возвращает FText::Format(LOCTEXT("CheckedOutOther", "Checked out by {0} on {1} (in {2}) since {3}"), FText::FromString(LockedBy), FText::FromString(LockedBranch), FText::FromString(LockedWhere), FText::AsDateTime(LockedDate))
200   Если (IsRetainedInOtherBranch())
202     Возвращает FText::Format(LOCTEXT("RetainedLock", "Retained on {0} by {1} since {2}"), FText::FromString(LockedBranch), FText::FromString(RetainedBy), FText::AsDateTime(LockedDate))
205   Если (IsModifiedInOtherBranch())
207     Возвращает FText::Format(LOCTEXT("ModifiedOtherBranch", "Modified in {0} as CS:{1} by {2} (local revision is CS:{3})"), FText::FromString(HeadBranch), FText::AsNumber(HeadChangeList, &NoCommas), FText::FromString(HeadUserName), FText::AsNumber(LocalRevisionChangeset, &NoCommas))
212 Выбор ветви — switch (WorkspaceState)
214   Ветка EWorkspaceState::Unknown
215     Возвращает LOCTEXT("Unknown", "Unknown")
216   Ветка EWorkspaceState::Ignored
217     Возвращает LOCTEXT("Ignored", "Ignored")
218   Ветка EWorkspaceState::Controlled
219     Возвращает LOCTEXT("Controlled", "Controlled")
220   Ветка EWorkspaceState::CheckedOutChanged
221     Возвращает LOCTEXT("CheckedOutChanged", "Checked-out (changed)")
222   Ветка EWorkspaceState::CheckedOutUnchanged
223     Возвращает LOCTEXT("CheckedOutUnchanged", "Checked-out (unchanged)")
224   Ветка EWorkspaceState::Added
225     Возвращает LOCTEXT("Added", "Added")
226   Ветка EWorkspaceState::Moved
227     Возвращает LOCTEXT("Moved", "Moved")
228   Ветка EWorkspaceState::Copied
229     Возвращает LOCTEXT("Copied", "Copied")
230   Ветка EWorkspaceState::Replaced
231     Возвращает LOCTEXT("Replaced", "Replaced")
232   Ветка EWorkspaceState::Deleted
233     Возвращает LOCTEXT("Deleted", "Removed")
234   Ветка EWorkspaceState::LocallyDeleted
235     Возвращает LOCTEXT("LocallyDeleted", "Deleted locally")
236   Ветка EWorkspaceState::Changed
237     Возвращает LOCTEXT("Changed", "Changed")
238   Ветка EWorkspaceState::Conflicted
239     Возвращает LOCTEXT("Conflicted", "Conflicted")
240   Ветка EWorkspaceState::Private
241     Возвращает LOCTEXT("NotControlled", "Not Under Revision Control")
244 Возвращает FText()
```

<a id="sym-154140"></a>

## FPlasticSourceControlState::GetDisplayTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 247 · function

```
FText FPlasticSourceControlState::GetDisplayTooltip() const
```

AST · строки 247–315

```
249 Объявляет — FNumberFormattingOptions NoCommas;
250 Записывает в NoCommas.UseGrouping значение false
251 Если (!IsCurrent())
253   Возвращает FText::Format(LOCTEXT("NotCurrent_Tooltip", "Not at the head revision CS:{0} {1} (local revision is CS:{2})"), FText::AsNumber(DepotRevisionChangeset), FText::FromString(HeadUserName), FText::AsNumber(LocalRevisionChangeset, &NoCommas))
257 Если (!IsCheckedOutImplementation())
259   Если (IsCheckedOutOther())
261     Возвращает FText::Format(LOCTEXT("CheckedOutOther_Tooltip", "Checked out by {0} on {1} (in {2}) since {3}"), FText::FromString(LockedBy), FText::FromString(LockedBranch), FText::FromString(LockedWhere), FText::AsDateTime(LockedDate))
264   Если (IsRetainedInOtherBranch())
266     Возвращает FText::Format(LOCTEXT("RetainedLock_Tooltip", "Retained on {0} by {1} since {2}"), FText::FromString(LockedBranch), FText::FromString(RetainedBy), FText::AsDateTime(LockedDate))
269   Если (IsModifiedInOtherBranch())
271     Возвращает FText::Format(LOCTEXT("ModifiedOtherBranch_Tooltip", "Modified in {0} as CS:{1} by {2} (local revision is CS:{3})"), FText::FromString(HeadBranch), FText::AsNumber(HeadChangeList, &NoCommas), FText::FromString(HeadUserName), FText::AsNumber(LocalRevisionChangeset, &NoCommas))
276 Выбор ветви — switch (WorkspaceState)
278   Ветка EWorkspaceState::Unknown
279     Возвращает FText()
280   Ветка EWorkspaceState::Ignored
281     Возвращает LOCTEXT("Ignored_Tooltip", "Ignored")
282   Ветка EWorkspaceState::Controlled
283     Возвращает FText()
284   Ветка EWorkspaceState::CheckedOutChanged
285     Возвращает LOCTEXT("CheckedOutChanged_Tooltip", "Checked-out (changed)")
286   Ветка EWorkspaceState::CheckedOutUnchanged
287     Возвращает LOCTEXT("CheckedOutUnchanged_Tooltip", "Checked-out (unchanged)")
288   Ветка EWorkspaceState::Added
289     Возвращает LOCTEXT("Added_Tooltip", "Added")
290   Ветка EWorkspaceState::Moved
292     Объявляет — FString MoveOrigin = MovedFrom;
293     Вызывает FPaths::MakePathRelativeTo(MoveOrigin, *LocalFilename)
294     Возвращает FText::Format(LOCTEXT("Moved_Tooltip", "Moved from {0}"), FText::FromString(FPaths::GetBaseFilename(MoveOrigin, false)))
297   Ветка EWorkspaceState::Copied
298     Возвращает LOCTEXT("Copied_Tooltip", "Copied")
299   Ветка EWorkspaceState::Replaced
300     Возвращает LOCTEXT("Replaced_Tooltip", "Replaced (merged)")
301   Ветка EWorkspaceState::Deleted
302     Возвращает LOCTEXT("Deleted_Tooltip", "Removed")
303   Ветка EWorkspaceState::LocallyDeleted
304     Возвращает LOCTEXT("LocallyDeleted_Tooltip", "Deleted locally")
305   Ветка EWorkspaceState::Changed
306     Возвращает LOCTEXT("Modified_Tooltip", "Changed locally")
307   Ветка EWorkspaceState::Conflicted
308     Возвращает FText::Format(LOCTEXT("Conflicted_Tooltip", "Conflict merging from source/remote CS:{0} into target/local CS:{1})"), FText::FromString(PendingResolveInfo.RemoteRevision), FText::AsNumber(LocalRevisionChangeset, &NoCommas))
310   Ветка EWorkspaceState::Private
311     Возвращает LOCTEXT("NotControlled_Tooltip", "Private: not under revision control")
314 Возвращает FText()
```

<a id="sym-154141"></a>

## FPlasticSourceControlState::GetFilename

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 317 · function

```
const FString & FPlasticSourceControlState::GetFilename() const
```

Границы Ctags · строки 317–320

```
319 Возвращает LocalFilename
```

<a id="sym-154142"></a>

## FPlasticSourceControlState::GetTimeStamp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 322 · function

```
const FDateTime & FPlasticSourceControlState::GetTimeStamp() const
```

Границы Ctags · строки 322–325

```
324 Возвращает TimeStamp
```

<a id="sym-154143"></a>

## FPlasticSourceControlState::CanCheckIn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 327 · function

```
bool FPlasticSourceControlState::CanCheckIn() const
```

AST · строки 327–347

```
330 Объявляет — const bool bCanCheckIn = (WorkspaceState == EWorkspaceState::Added || WorkspaceState == EWorkspaceState::Deleted || WorkspaceState == EWorkspaceState::LocallyDeleted || WorkspaceState == EWorkspaceState::Changed || WorkspaceState == EWorkspaceState::Moved || WorkspaceState == EWorkspaceState::Copied || WorkspaceState == EWorkspaceState::Replaced || WorkspaceState == EWorkspaceState::CheckedOutChanged) && !IsCheckedOutOther() // Is not already checked-out elsewhere && IsCurrent();
341 Если (!IsUnknown())
343   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls CanCheckIn=%d", *LocalFilename, bCanCheckIn)
346 Возвращает bCanCheckIn
```

<a id="sym-154144"></a>

## FPlasticSourceControlState::CanCheckout

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 349 · function

```
bool FPlasticSourceControlState::CanCheckout() const
```

AST · строки 349–367

```
351 Если (!GetDefault<UPlasticSourceControlProjectSettings>()->bPromptForCheckoutOnChange)
353   Возвращает false
356 Объявляет — const bool bCanCheckout = (WorkspaceState == EWorkspaceState::Controlled // In source control, Unmodified || WorkspaceState == EWorkspaceState::Changed) // In source control, but not checked-out // && !IsCheckedOutOther() // Note: with multi-destination branches it is sometimes possible to checkout an asset already checked-out elsewhere. Let the user try. && IsCurrent();
361 Если (!IsUnknown())
363   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls CanCheckout=%d", *LocalFilename, bCanCheckout)
366 Возвращает bCanCheckout
```

<a id="sym-154145"></a>

## FPlasticSourceControlState::IsCheckedOut

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 369 · function

```
bool FPlasticSourceControlState::IsCheckedOut() const
```

AST · строки 369–388

```
371 Объявляет — const bool bIsCheckedOut = IsCheckedOutImplementation() || WorkspaceState == EWorkspaceState::Changed;
374 Если (bIsCheckedOut)
376   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls IsCheckedOut", *LocalFilename)
379 Если (GetDefault<UPlasticSourceControlProjectSettings>()->bPromptForCheckoutOnChange)
381   Возвращает bIsCheckedOut
383 Иначе
386   Возвращает IsSourceControlled()
```

<a id="sym-154146"></a>

## FPlasticSourceControlState::IsPendingChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 390 · function

```
bool FPlasticSourceControlState::IsPendingChanges() const
```

AST · строки 390–395

```
392 Возвращает WorkspaceState != EWorkspaceState::Unknown && WorkspaceState != EWorkspaceState::Ignored && WorkspaceState != EWorkspaceState::Controlled
```

<a id="sym-154147"></a>

## FPlasticSourceControlState::IsCheckedOutImplementation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 397 · function

```
bool FPlasticSourceControlState::IsCheckedOutImplementation() const
```

AST · строки 397–409

```
399 Объявляет — const bool bIsCheckedOut = WorkspaceState == EWorkspaceState::CheckedOutChanged || WorkspaceState == EWorkspaceState::CheckedOutUnchanged || WorkspaceState == EWorkspaceState::Added || WorkspaceState == EWorkspaceState::Deleted || WorkspaceState == EWorkspaceState::Copied || WorkspaceState == EWorkspaceState::Moved || WorkspaceState == EWorkspaceState::Conflicted // In source control, waiting for merge || WorkspaceState == EWorkspaceState::Replaced;
408 Возвращает bIsCheckedOut
```

<a id="sym-154148"></a>

## FPlasticSourceControlState::IsLocked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 411 · function

```
bool FPlasticSourceControlState::IsLocked() const
```

AST · строки 411–414

```
413 Возвращает !LockedBy.IsEmpty()
```

<a id="sym-154149"></a>

## FPlasticSourceControlState::IsRetainedInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 416 · function

```
bool FPlasticSourceControlState::IsRetainedInOtherBranch() const
```

AST · строки 416–419

```
418 Возвращает !RetainedBy.IsEmpty()
```

<a id="sym-154150"></a>

## FPlasticSourceControlState::IsCheckedOutOther

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 421 · function

```
bool FPlasticSourceControlState::IsCheckedOutOther(FString * Who) const
```

AST · строки 421–437

```
423 Если (Who != NULL)
425   Записывает в *Who значение LockedBy
429 Объявляет — const bool bIsLockedByOther = IsLocked() && !IsCheckedOutImplementation();
431 Если (bIsLockedByOther)
433   Вызывает UE_LOGF(LogSourceControl, VeryVerbose, "%ls IsCheckedOutOther by '%ls' (%ls)", *LocalFilename, *LockedBy, *LockedWhere)
436 Возвращает bIsLockedByOther
```

<a id="sym-154151"></a>

## FPlasticSourceControlState::IsCheckedOutInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 440 · function

```
bool FPlasticSourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch) const
```

Возвращает результат IsRetainedInOtherBranch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–445

```
444 Возвращает IsRetainedInOtherBranch()
```

<a id="sym-154152"></a>

## FPlasticSourceControlState::IsModifiedInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 448 · function

```
bool FPlasticSourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch) const
```

AST · строки 448–451

```
450 Возвращает !HeadBranch.IsEmpty()
```

<a id="sym-154153"></a>

## FPlasticSourceControlState::GetOtherBranchHeadModification

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 456 · function

```
bool FPlasticSourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

AST · строки 456–463

```
458 Записывает в HeadBranchOut значение HeadBranch
459 Записывает в ActionOut значение HeadAction
460 Записывает в HeadChangeListOut значение HeadChangeList
462 Возвращает !HeadBranch.IsEmpty()
```

<a id="sym-154154"></a>

## FPlasticSourceControlState::IsCurrent

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 465 · function

```
bool FPlasticSourceControlState::IsCurrent() const
```

AST · строки 465–476

```
468 Объявляет — const bool bIsCurrent = (LocalRevisionChangeset == DepotRevisionChangeset) || (WorkspaceState == EWorkspaceState::Deleted);
470 Если (bIsCurrent)
472   Вызывает UE_LOGF(LogSourceControl, VeryVerbose, "%ls IsCurrent", *LocalFilename)
475 Возвращает bIsCurrent
```

<a id="sym-154155"></a>

## FPlasticSourceControlState::IsSourceControlled

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 478 · function

```
bool FPlasticSourceControlState::IsSourceControlled() const
```

AST · строки 478–488

```
481 Объявляет — const bool bIsSourceControlled = WorkspaceState != EWorkspaceState::Private && WorkspaceState != EWorkspaceState::Ignored;
485 Если (!bIsSourceControlled && !IsUnknown())
485   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls NOT SourceControlled", *LocalFilename)
487 Возвращает bIsSourceControlled
```

<a id="sym-154156"></a>

## FPlasticSourceControlState::IsAdded

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 490 · function

```
bool FPlasticSourceControlState::IsAdded() const
```

AST · строки 490–498

```
492 Объявляет — const bool bIsAdded = WorkspaceState == EWorkspaceState::Added || WorkspaceState == EWorkspaceState::Copied;
495 Если (bIsAdded)
495   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls IsAdded", *LocalFilename)
497 Возвращает bIsAdded
```

<a id="sym-154157"></a>

## FPlasticSourceControlState::IsDeleted

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 500 · function

```
bool FPlasticSourceControlState::IsDeleted() const
```

AST · строки 500–508

```
502 Объявляет — const bool bIsDeleted = WorkspaceState == EWorkspaceState::Deleted || WorkspaceState == EWorkspaceState::LocallyDeleted;
505 Если (bIsDeleted)
505   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls IsDeleted", *LocalFilename)
507 Возвращает bIsDeleted
```

<a id="sym-154158"></a>

## FPlasticSourceControlState::IsIgnored

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 510 · function

```
bool FPlasticSourceControlState::IsIgnored() const
```

AST · строки 510–515

```
512 Если (WorkspaceState == EWorkspaceState::Ignored)
512   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls IsIgnored", *LocalFilename)
514 Возвращает WorkspaceState == EWorkspaceState::Ignored
```

<a id="sym-154159"></a>

## FPlasticSourceControlState::CanEdit

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 517 · function

```
bool FPlasticSourceControlState::CanEdit() const
```

AST · строки 517–529

```
519 Объявляет — const bool bCanEdit = WorkspaceState == EWorkspaceState::CheckedOutChanged || WorkspaceState == EWorkspaceState::CheckedOutUnchanged || WorkspaceState == EWorkspaceState::Added || WorkspaceState == EWorkspaceState::Moved || WorkspaceState == EWorkspaceState::Copied || WorkspaceState == EWorkspaceState::Replaced;
526 Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls CanEdit=%d", *LocalFilename, bCanEdit)
528 Возвращает bCanEdit
```

<a id="sym-154160"></a>

## FPlasticSourceControlState::CanDelete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 531 · function

```
bool FPlasticSourceControlState::CanDelete() const
```

AST · строки 531–534

```
533 Возвращает !IsCheckedOutOther() && IsSourceControlled() && IsCurrent()
```

<a id="sym-154161"></a>

## FPlasticSourceControlState::IsUnknown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 536 · function

```
bool FPlasticSourceControlState::IsUnknown() const
```

Результат определяет оператор == для левого операнда WorkspaceState и правого операнда EWorkspaceState::Unknown.

AST · строки 536–539

```
538 Возвращает WorkspaceState == EWorkspaceState::Unknown
```

<a id="sym-154162"></a>

## FPlasticSourceControlState::IsModified

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 541 · function

```
bool FPlasticSourceControlState::IsModified() const
```

AST · строки 541–566

```
553 Объявляет — const bool bIsModified = WorkspaceState == EWorkspaceState::CheckedOutChanged || WorkspaceState == EWorkspaceState::Added || WorkspaceState == EWorkspaceState::Moved || WorkspaceState == EWorkspaceState::Copied || WorkspaceState == EWorkspaceState::Replaced || WorkspaceState == EWorkspaceState::Deleted || WorkspaceState == EWorkspaceState::LocallyDeleted || WorkspaceState == EWorkspaceState::Changed || WorkspaceState == EWorkspaceState::Conflicted;
563 Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls IsModified=%d", *LocalFilename, bIsModified)
565 Возвращает bIsModified
```

<a id="sym-154163"></a>

## FPlasticSourceControlState::CanAdd

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 569 · function

```
bool FPlasticSourceControlState::CanAdd() const
```

AST · строки 569–574

```
571 Если (!IsUnknown())
571   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls CanAdd=%d", *LocalFilename, WorkspaceState == EWorkspaceState::Private)
573 Возвращает WorkspaceState == EWorkspaceState::Private
```

<a id="sym-154164"></a>

## FPlasticSourceControlState::IsConflicted

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 576 · function

```
bool FPlasticSourceControlState::IsConflicted() const
```

AST · строки 576–581

```
578 Если (WorkspaceState == EWorkspaceState::Conflicted)
578   Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls IsConflicted", *LocalFilename)
580 Возвращает WorkspaceState == EWorkspaceState::Conflicted
```

<a id="sym-154165"></a>

## FPlasticSourceControlState::CanRevert

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.cpp, строка 583 · function

```
bool FPlasticSourceControlState::CanRevert() const
```

AST · строки 583–586

```
585 Возвращает IsModified() || WorkspaceState == EWorkspaceState::CheckedOutUnchanged
```

<a id="sym-154166"></a>

## FPlasticSourceControlState::FPlasticSourceControlState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 33 · function

```
FPlasticSourceControlState::FPlasticSourceControlState(FString && InLocalFilename)
```

AST · строки 33–36

```
34 Инициализирует — : LocalFilename(MoveTemp(InLocalFilename))
35 Пустое тело функции.
```

<a id="sym-154167"></a>

## FPlasticSourceControlState::FPlasticSourceControlState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 38 · function

```
FPlasticSourceControlState::FPlasticSourceControlState(FString && InLocalFilename,EWorkspaceState InWorkspaceState)
```

AST · строки 38–42

```
39 Инициализирует — : LocalFilename(MoveTemp(InLocalFilename)) , WorkspaceState(InWorkspaceState)
41 Пустое тело функции.
```

<a id="sym-154168"></a>

## FPlasticSourceControlState::FPlasticSourceControlState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 44 · prototype

```
FPlasticSourceControlState::FPlasticSourceControlState()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-154169"></a>

## FPlasticSourceControlState::FPlasticSourceControlState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 45 · prototype

```
FPlasticSourceControlState::FPlasticSourceControlState(const FPlasticSourceControlState & InState)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-154170"></a>

## FPlasticSourceControlState::operator =

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 46 · prototype

```
const FPlasticSourceControlState & FPlasticSourceControlState::operator =(const FPlasticSourceControlState & InState)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-154171"></a>

## FPlasticSourceControlState::FPlasticSourceControlState

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 48 · function

```
FPlasticSourceControlState::FPlasticSourceControlState(FPlasticSourceControlState && InState)
```

AST · строки 48–51

```
50 Вызывает Move(MoveTemp(InState))
```

<a id="sym-154172"></a>

## FPlasticSourceControlState::operator ==

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 54 · function

```
bool FPlasticSourceControlState::operator ==(const FPlasticSourceControlState & InState) const
```

AST · строки 54–60

```
56 Возвращает (WorkspaceState == InState.WorkspaceState) && (LockedBy == InState.LockedBy) && (RetainedBy == InState.RetainedBy) && (IsCurrent() == InState.IsCurrent())
```

<a id="sym-154173"></a>

## FPlasticSourceControlState::operator !=

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 61 · function

```
bool FPlasticSourceControlState::operator !=(const FPlasticSourceControlState & InState) const
```

AST · строки 61–64

```
63 Возвращает !(*this == InState)
```

<a id="sym-154174"></a>

## FPlasticSourceControlState::operator =

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 66 · function

```
const FPlasticSourceControlState & FPlasticSourceControlState::operator =(FPlasticSourceControlState && InState)
```

Границы Ctags · строки 66–70

```
68 Вызывает Move(MoveTemp(InState))
69 Возвращает *this
```

<a id="sym-154175"></a>

## FPlasticSourceControlState::Move

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 72 · function

```
void FPlasticSourceControlState::Move(FPlasticSourceControlState && InState)
```

AST · строки 72–110

```
74 Если (InState.History.Num() > 0)
76   Записывает в History значение MoveTemp(InState.History)
78 Записывает в LocalFilename значение MoveTemp(InState.LocalFilename)
79 Записывает в WorkspaceState значение InState.WorkspaceState
80 Записывает в PendingResolveInfo значение MoveTemp(InState.PendingResolveInfo)
81 Записывает в PendingMergeParameters значение MoveTemp(InState.PendingMergeParameters)
84 Если (InState.DepotRevisionChangeset != INVALID_REVISION)
86   Записывает в LockedBy значение MoveTemp(InState.LockedBy)
87   Записывает в LockedWhere значение MoveTemp(InState.LockedWhere)
88   Записывает в LockedBranch значение MoveTemp(InState.LockedBranch)
89   Записывает в LockedId значение MoveTemp(InState.LockedId)
90   Записывает в LockedDate значение MoveTemp(InState.LockedDate)
91   Записывает в RetainedBy значение MoveTemp(InState.RetainedBy)
92   Записывает в RepSpec значение MoveTemp(InState.RepSpec)
93   Записывает в DepotRevisionChangeset значение InState.DepotRevisionChangeset
94   Записывает в LocalRevisionChangeset значение InState.LocalRevisionChangeset
96   Записывает в HeadBranch значение MoveTemp(InState.HeadBranch)
97   Записывает в HeadAction значение MoveTemp(InState.HeadAction)
98   Записывает в HeadChangeList значение MoveTemp(InState.HeadChangeList)
99   Записывает в HeadUserName значение MoveTemp(InState.HeadUserName)
100   Записывает в HeadModTime значение MoveTemp(InState.HeadModTime)
102 Записывает в MovedFrom значение MoveTemp(InState.MovedFrom)
103 Записывает в TimeStamp значение InState.TimeStamp
106 Перебор — for (const auto& Revision : History)
108   Записывает в Revision->State значение this
```

<a id="sym-154176"></a>

## FPlasticSourceControlState::ToString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 113 · prototype

```
const TCHAR * FPlasticSourceControlState::ToString() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154130)

Комментарий исходника

```
debug log utility
```

<a id="sym-154177"></a>

## FPlasticSourceControlState::ToText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 115 · prototype

```
FText FPlasticSourceControlState::ToText() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154131)

<a id="sym-154178"></a>

## FPlasticSourceControlState::PopulateSearchString

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 117 · function

```
void FPlasticSourceControlState::PopulateSearchString(TArray<FString> & OutStrings) const
```

Передаёт управление OutStrings.Emplace с аргументами LocalFilename. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает OutStrings.Emplace(LocalFilename)
```

<a id="sym-154179"></a>

## FPlasticSourceControlState::GetHistorySize

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 123 · prototype

```
int32 FPlasticSourceControlState::GetHistorySize() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154132)

Комментарий исходника

```
ISourceControlState interface
```

<a id="sym-154180"></a>

## FPlasticSourceControlState::GetHistoryItem

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 124 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154133)

<a id="sym-154181"></a>

## FPlasticSourceControlState::FindHistoryRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 125 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154134)

<a id="sym-154182"></a>

## FPlasticSourceControlState::FindHistoryRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 126 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154135)

<a id="sym-154183"></a>

## FPlasticSourceControlState::GetCurrentRevision

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 127 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FPlasticSourceControlState::GetCurrentRevision() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154136)

<a id="sym-154184"></a>

## FPlasticSourceControlState::GetResolveInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 128 · prototype

```
FResolveInfo FPlasticSourceControlState::GetResolveInfo() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154137)

<a id="sym-154185"></a>

## FPlasticSourceControlState::GetIcon

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 130 · prototype

```
FSlateIcon FPlasticSourceControlState::GetIcon() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154138)

<a id="sym-154186"></a>

## FPlasticSourceControlState::GetDisplayName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 132 · prototype

```
FText FPlasticSourceControlState::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154139)

<a id="sym-154187"></a>

## FPlasticSourceControlState::GetDisplayTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 133 · prototype

```
FText FPlasticSourceControlState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154140)

<a id="sym-154188"></a>

## FPlasticSourceControlState::GetFilename

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 134 · prototype

```
const FString & FPlasticSourceControlState::GetFilename() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154141)

<a id="sym-154189"></a>

## FPlasticSourceControlState::GetTimeStamp

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 135 · prototype

```
const FDateTime & FPlasticSourceControlState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154142)

<a id="sym-154190"></a>

## FPlasticSourceControlState::CanCheckIn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 136 · prototype

```
bool FPlasticSourceControlState::CanCheckIn() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154143)

<a id="sym-154191"></a>

## FPlasticSourceControlState::CanCheckout

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 137 · prototype

```
bool FPlasticSourceControlState::CanCheckout() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154144)

<a id="sym-154192"></a>

## FPlasticSourceControlState::IsCheckedOut

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 138 · prototype

```
bool FPlasticSourceControlState::IsCheckedOut() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154145)

<a id="sym-154193"></a>

## FPlasticSourceControlState::IsCheckedOutOther

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 139 · prototype

```
bool FPlasticSourceControlState::IsCheckedOutOther(FString * Who=nullptr) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154150)

<a id="sym-154194"></a>

## FPlasticSourceControlState::IsCheckedOutInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 140 · prototype

```
bool FPlasticSourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch=FString ()) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154151)

<a id="sym-154195"></a>

## FPlasticSourceControlState::IsModifiedInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 141 · prototype

```
bool FPlasticSourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154152)

<a id="sym-154196"></a>

## FPlasticSourceControlState::IsCheckedOutOrModifiedInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 142 · function

```
bool FPlasticSourceControlState::IsCheckedOutOrModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 142–142

```
142 Возвращает IsCheckedOutInOtherBranch(CurrentBranch) || IsModifiedInOtherBranch(CurrentBranch)
```

<a id="sym-154197"></a>

## FPlasticSourceControlState::GetCheckedOutBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 143 · function

```
TArray<FString> FPlasticSourceControlState::GetCheckedOutBranches() const
```

AST · строки 143–143

```
143 Возвращает TArray<FString>()
```

<a id="sym-154198"></a>

## FPlasticSourceControlState::GetOtherUserBranchCheckedOuts

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 144 · function

```
FString FPlasticSourceControlState::GetOtherUserBranchCheckedOuts() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FString()
```

<a id="sym-154199"></a>

## FPlasticSourceControlState::GetOtherBranchHeadModification

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 145 · prototype

```
bool FPlasticSourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154153)

<a id="sym-154200"></a>

## FPlasticSourceControlState::IsCurrent

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 146 · prototype

```
bool FPlasticSourceControlState::IsCurrent() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154154)

<a id="sym-154201"></a>

## FPlasticSourceControlState::IsSourceControlled

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 147 · prototype

```
bool FPlasticSourceControlState::IsSourceControlled() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154155)

<a id="sym-154202"></a>

## FPlasticSourceControlState::IsAdded

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 148 · prototype

```
bool FPlasticSourceControlState::IsAdded() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154156)

<a id="sym-154203"></a>

## FPlasticSourceControlState::IsDeleted

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 149 · prototype

```
bool FPlasticSourceControlState::IsDeleted() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154157)

<a id="sym-154204"></a>

## FPlasticSourceControlState::IsIgnored

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 150 · prototype

```
bool FPlasticSourceControlState::IsIgnored() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154158)

<a id="sym-154205"></a>

## FPlasticSourceControlState::CanEdit

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 151 · prototype

```
bool FPlasticSourceControlState::CanEdit() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154159)

<a id="sym-154206"></a>

## FPlasticSourceControlState::IsUnknown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 152 · prototype

```
bool FPlasticSourceControlState::IsUnknown() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154161)

<a id="sym-154207"></a>

## FPlasticSourceControlState::IsModified

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 153 · prototype

```
bool FPlasticSourceControlState::IsModified() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154162)

<a id="sym-154208"></a>

## FPlasticSourceControlState::CanAdd

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 154 · prototype

```
bool FPlasticSourceControlState::CanAdd() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154163)

<a id="sym-154209"></a>

## FPlasticSourceControlState::CanDelete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 155 · prototype

```
bool FPlasticSourceControlState::CanDelete() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154160)

<a id="sym-154210"></a>

## FPlasticSourceControlState::IsConflicted

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 156 · prototype

```
bool FPlasticSourceControlState::IsConflicted() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154164)

<a id="sym-154211"></a>

## FPlasticSourceControlState::CanRevert

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 157 · prototype

```
bool FPlasticSourceControlState::CanRevert() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154165)

<a id="sym-154212"></a>

## FPlasticSourceControlState::IsPendingChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 159 · prototype

```
bool FPlasticSourceControlState::IsPendingChanges() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154146)

<a id="sym-154213"></a>

## FPlasticSourceControlState::IsCheckedOutImplementation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 160 · prototype

```
bool FPlasticSourceControlState::IsCheckedOutImplementation() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154147)

<a id="sym-154214"></a>

## FPlasticSourceControlState::IsLocked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 161 · prototype

```
bool FPlasticSourceControlState::IsLocked() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154148)

<a id="sym-154215"></a>

## FPlasticSourceControlState::IsRetainedInOtherBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlState.h, строка 162 · prototype

```
bool FPlasticSourceControlState::IsRetainedInOtherBranch() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154149)

<a id="sym-154216"></a>

## PlasticSourceControlUtils::RunCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 38 · function

```
bool PlasticSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,FString & OutResults,FString & OutErrors)
```

Возвращает результат PlasticSourceControlShell::RunCommand с аргументами InCommand, InParameters, InFiles, OutResults, OutErrors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает PlasticSourceControlShell::RunCommand(InCommand, InParameters, InFiles, OutResults, OutErrors)
```

<a id="sym-154217"></a>

## PlasticSourceControlUtils::RunCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 44 · function

```
bool PlasticSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

AST · строки 44–65

```
46 Объявляет — FString Results;
47 Объявляет — FString Errors;
49 Объявляет — const bool bResult = PlasticSourceControlShell::RunCommand(InCommand, InParameters, InFiles, Results, Errors);
51 Если (!Results.IsEmpty())
53   Объявляет — TArray<FString> ParsedResults;
54   Вызывает Results.ParseIntoArray(ParsedResults, PlasticSourceControlShell::pchDelim, true)
55   Вызывает OutResults.Append(MoveTemp(ParsedResults))
57 Если (!Errors.IsEmpty())
59   Объявляет — TArray<FString> ParsedErrors;
60   Вызывает Errors.ParseIntoArray(ParsedErrors, PlasticSourceControlShell::pchDelim, true)
61   Вызывает OutErrorMessages.Append(MoveTemp(ParsedErrors))
64 Возвращает bResult
```

<a id="sym-154218"></a>

## PlasticSourceControlUtils::FindPlasticBinaryPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 67 · function

```
FString PlasticSourceControlUtils::FindPlasticBinaryPath()
```

AST · строки 67–74

```
69 Ветка препроцессора — #if PLATFORM_WINDOWS
70   Возвращает FString(TEXT("cm"))
71   Ветка препроцессора — #else
72     Возвращает FString(TEXT("/usr/bin/cm"))
```

<a id="sym-154219"></a>

## PlasticSourceControlUtils::FindDesktopApplicationPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 76 · function

```
FString PlasticSourceControlUtils::FindDesktopApplicationPath()
```

AST · строки 76–102

```
78 Объявляет — FString DesktopAppPath;
80 Ветка препроцессора — #if PLATFORM_WINDOWS
82   Объявляет — FString InstallLocation = TEXT("C:/Program Files/PlasticSCM5");
83   Если (FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Unity Software Inc.\\Unity DevOps Version Control"), TEXT("Location"), InstallLocation))
85     Вызывает FPaths::NormalizeDirectoryName(InstallLocation)
88   Объявляет — const TCHAR* PlasticExe = TEXT("client/plastic.exe");
89   Объявляет — const TCHAR* GluonExe = TEXT("client/gluon.exe");
90   Записывает в DesktopAppPath значение FPaths::Combine(InstallLocation, FPlasticSourceControlModule::Get().GetProvider().IsPartialWorkspace() ? GluonExe : PlasticExe)
91   Ветка препроцессора — #elif PLATFORM_MAC
92     Объявляет — const TCHAR* PlasticExe = TEXT("/Applications/PlasticSCM.app/Contents/MacOS/macplasticx");
93     Объявляет — const TCHAR* GluonExe = TEXT("/Applications/Gluon.app/Contents/MacOS/macgluonx");
94     Записывает в DesktopAppPath значение FPlasticSourceControlModule::Get().GetProvider().IsPartialWorkspace() ? GluonExe : PlasticExe
95     Ветка препроцессора — #elif PLATFORM_LINUX
96       Объявляет — const TCHAR* PlasticExe = TEXT("/usr/bin/plasticgui");
97       Объявляет — const TCHAR* GluonExe = TEXT("/usr/bin/gluon");
98       Записывает в DesktopAppPath значение FPlasticSourceControlModule::Get().GetProvider().IsPartialWorkspace() ? GluonExe : PlasticExe
101 Возвращает DesktopAppPath
```

<a id="sym-154220"></a>

## PlasticSourceControlUtils::OpenDesktopApplication

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 104 · function

```
bool PlasticSourceControlUtils::OpenDesktopApplication(const FString & InCommandLineArguments)
```

AST · строки 104–119

```
106 Объявляет — const FString DesktopAppPath = FindDesktopApplicationPath();
108 Вызывает UE_LOGF(LogSourceControl, Log, "Opening the Desktop application (%ls %ls)", *DesktopAppPath, *InCommandLineArguments)
110 Объявляет — FProcHandle Proc = FPlatformProcess::CreateProc(*DesktopAppPath, *InCommandLineArguments, true, false, false, nullptr, 0, nullptr, nullptr, nullptr);
111 Если (!Proc.IsValid())
113   Вызывает UE_LOGF(LogSourceControl, Error, "Opening the Desktop application (%ls %ls) failed.", *DesktopAppPath, *InCommandLineArguments)
114   Вызывает FPlatformProcess::CloseProc(Proc)
115   Возвращает false
118 Возвращает true
```

<a id="sym-154221"></a>

## PlasticSourceControlUtils::OpenDesktopApplication

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 121 · function

```
bool PlasticSourceControlUtils::OpenDesktopApplication(const bool bInBranchExplorer)
```

AST · строки 121–128

```
123 Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("--wk=\"%s\" %s"), *FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot(), bInBranchExplorer ? TEXT("--view=BranchExplorerView") : TEXT(""));
127 Возвращает OpenDesktopApplication(CommandLineArguments)
```

<a id="sym-154222"></a>

## PlasticSourceControlUtils::GetFullSpec

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 130 · function

```
FString PlasticSourceControlUtils::GetFullSpec(const int32 InChangesetId)
```

AST · строки 130–134

```
132 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
133 Возвращает FString::Printf(TEXT("cs:%d@%s@%s"), InChangesetId, *Provider.GetRepositoryName(), *Provider.GetServerUrl())
```

<a id="sym-154223"></a>

## PlasticSourceControlUtils::GetFullSpec

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 136 · function

```
FString PlasticSourceControlUtils::GetFullSpec(const FString & InBranchName)
```

AST · строки 136–140

```
138 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
139 Возвращает FString::Printf(TEXT("br:%s@%s@%s"), *InBranchName, *Provider.GetRepositoryName(), *Provider.GetServerUrl())
```

<a id="sym-154224"></a>

## PlasticSourceControlUtils::OpenDesktopApplicationForDiff

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 142 · function

```
bool PlasticSourceControlUtils::OpenDesktopApplicationForDiff(const int32 InChangesetId)
```

AST · строки 142–148

```
144 Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("--diffchangeset=\"%s\""), *GetFullSpec(InChangesetId));
147 Возвращает OpenDesktopApplication(CommandLineArguments)
```

<a id="sym-154225"></a>

## PlasticSourceControlUtils::OpenDesktopApplicationForDiff

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 150 · function

```
bool PlasticSourceControlUtils::OpenDesktopApplicationForDiff(const int32 InChangesetIdSrc,const int32 InChangesetIdDst)
```

AST · строки 150–156

```
152 Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("--diffchangesetsrc=\"%s\" --diffchangesetdst=\"%s\""), *GetFullSpec(InChangesetIdSrc), *GetFullSpec(InChangesetIdDst));
155 Возвращает OpenDesktopApplication(CommandLineArguments)
```

<a id="sym-154226"></a>

## PlasticSourceControlUtils::OpenDesktopApplicationForDiff

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 158 · function

```
bool PlasticSourceControlUtils::OpenDesktopApplicationForDiff(const FString & InBranchName)
```

AST · строки 158–164

```
160 Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("--diffbranch=\"%s\""), *GetFullSpec(InBranchName));
163 Возвращает OpenDesktopApplication(CommandLineArguments)
```

<a id="sym-154227"></a>

## PlasticSourceControlUtils::OpenLockRulesInCloudDashboard

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 166 · function

```
void PlasticSourceControlUtils::OpenLockRulesInCloudDashboard(const FString & InOrganizationName)
```

AST · строки 166–173

```
168 Объявляет — const FString OrganizationLockRulesURL = FString::Printf( TEXT("https://dashboard.unity3d.com/devops/organizations/default/plastic-scm/organizations/%s/lock-rules"), *InOrganizationName );
172 Вызывает FPlatformProcess::LaunchURL(*OrganizationLockRulesURL, NULL, NULL)
```

<a id="sym-154228"></a>

## PlasticSourceControlUtils::GetWorkspacePath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 176 · function

```
bool PlasticSourceControlUtils::GetWorkspacePath(const FString & InPath,FString & OutWorkspaceRoot)
```

AST · строки 176–195

```
178 Объявляет — TArray<FString> Results;
179 Объявляет — TArray<FString> ErrorMessages;
180 Объявляет — TArray<FString> Parameters;
181 Вызывает Parameters.Add(TEXT("--format={wkpath}"))
182 Вызывает Parameters.Add(TEXT("."))
183 Объявляет — const bool bFound = RunCommand(TEXT("getworkspacefrompath"), Parameters, TArray<FString>(), Results, ErrorMessages);
184 Если (bFound && Results.Num() > 0)
186   Записывает в OutWorkspaceRoot значение MoveTemp(Results[0])
187   Вызывает FPaths::NormalizeDirectoryName(OutWorkspaceRoot)
188   Вызывает OutWorkspaceRoot.AppendChar(TEXT('/'))
190 Иначе
192   Записывает в OutWorkspaceRoot значение InPath
194 Возвращает bFound
```

<a id="sym-154229"></a>

## PlasticSourceControlUtils::GetPlasticScmVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 198 · function

```
bool PlasticSourceControlUtils::GetPlasticScmVersion(FSoftwareVersion & OutPlasticScmVersion)
```

AST · строки 198–209

```
200 Объявляет — TArray<FString> Results;
201 Объявляет — TArray<FString> ErrorMessages;
202 Объявляет — const bool bResult = RunCommand(TEXT("version"), TArray<FString>(), TArray<FString>(), Results, ErrorMessages);
203 Если (bResult && Results.Num() > 0)
205   Записывает в OutPlasticScmVersion значение FSoftwareVersion(MoveTemp(Results[0]))
206   Возвращает true
208 Возвращает false
```

<a id="sym-154230"></a>

## PlasticSourceControlUtils::GetCmLocation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 211 · function

```
bool PlasticSourceControlUtils::GetCmLocation(FString & OutCmLocation)
```

AST · строки 211–222

```
213 Объявляет — TArray<FString> Results;
214 Объявляет — TArray<FString> ErrorMessages;
215 Объявляет — const bool bResult = RunCommand(TEXT("location"), TArray<FString>(), TArray<FString>(), Results, ErrorMessages);
216 Если (bResult && Results.Num() > 0)
218   Записывает в OutCmLocation значение MoveTemp(Results[0])
219   Возвращает true
221 Возвращает false
```

<a id="sym-154231"></a>

## PlasticSourceControlUtils::GetConfigSetFilesAsReadOnly

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 224 · function

```
bool PlasticSourceControlUtils::GetConfigSetFilesAsReadOnly()
```

AST · строки 224–239

```
226 Объявляет — TArray<FString> Results;
227 Объявляет — TArray<FString> ErrorMessages;
228 Объявляет — TArray<FString> Parameters;
229 Вызывает Parameters.Add(TEXT("setfileasreadonly"))
230 Объявляет — const bool bResult = RunCommand(TEXT("getconfig"), Parameters, TArray<FString>(), Results, ErrorMessages);
231 Если (bResult && Results.Num() > 0)
233   Если ((Results[0].Compare(TEXT("yes"), ESearchCase::IgnoreCase) == 0) || (Results[0].Compare(TEXT("true"), ESearchCase::IgnoreCase) == 0))
235     Возвращает true
238 Возвращает false
```

<a id="sym-154232"></a>

## PlasticSourceControlUtils::GetConfigDefaultRepServer

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 241 · function

```
FString PlasticSourceControlUtils::GetConfigDefaultRepServer()
```

AST · строки 241–254

```
243 Объявляет — FString ServerUrl;
244 Объявляет — TArray<FString> Results;
245 Объявляет — TArray<FString> ErrorMessages;
246 Объявляет — TArray<FString> Parameters;
247 Вызывает Parameters.Add(TEXT("defaultrepserver"))
248 Объявляет — const bool bResult = RunCommand(TEXT("getconfig"), Parameters, TArray<FString>(), Results, ErrorMessages);
249 Если (bResult && Results.Num() > 0)
251   Записывает в ServerUrl значение MoveTemp(Results[0])
253 Возвращает ServerUrl
```

<a id="sym-154233"></a>

## PlasticSourceControlUtils::GetDefaultUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 256 · function

```
FString PlasticSourceControlUtils::GetDefaultUserName()
```

AST · строки 256–268

```
258 Объявляет — FString UserName;
259 Объявляет — TArray<FString> Results;
260 Объявляет — TArray<FString> ErrorMessages;
261 Объявляет — const bool bResult = RunCommand(TEXT("whoami"), TArray<FString>(), TArray<FString>(), Results, ErrorMessages);
262 Если (bResult && Results.Num() > 0)
264   Записывает в UserName значение MoveTemp(Results[0])
267 Возвращает UserName
```

<a id="sym-154234"></a>

## PlasticSourceControlUtils::GetProfileUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 270 · function

```
FString PlasticSourceControlUtils::GetProfileUserName(const FString & InServerUrl)
```

AST · строки 270–285

```
272 Объявляет — FString UserName;
273 Объявляет — TArray<FString> Results;
274 Объявляет — TArray<FString> Parameters;
275 Объявляет — TArray<FString> ErrorMessages;
276 Вызывает Parameters.Add("list")
277 Вызывает Parameters.Add(TEXT("--format=\"{server};{user}\""))
278 Объявляет — bool bResult = RunCommand(TEXT("profile"), Parameters, TArray<FString>(), Results, ErrorMessages);
279 Если (bResult)
281   Записывает в bResult значение PlasticSourceControlParsers::ParseProfileInfo(Results, InServerUrl, UserName)
284 Возвращает UserName
```

<a id="sym-154235"></a>

## PlasticSourceControlUtils::GetWorkspaceName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 287 · function

```
bool PlasticSourceControlUtils::GetWorkspaceName(const FString & InWorkspaceRoot,FString & OutWorkspaceName,TArray<FString> & OutErrorMessages)
```

AST · строки 287–306

```
289 Объявляет — TArray<FString> Results;
290 Объявляет — TArray<FString> Parameters;
291 Вызывает Parameters.Add(TEXT("--format={wkname}"))
292 Объявляет — TArray<FString> Files;
293 Вызывает Files.Add(InWorkspaceRoot)
295 Объявляет — const bool bResult = RunCommand(TEXT("getworkspacefrompath"), Parameters, Files, Results, OutErrorMessages);
296 Если (bResult && Results.Num() > 0)
299   Если (!Results[0].EndsWith(TEXT(" is not in a workspace.")))
301     Записывает в OutWorkspaceName значение MoveTemp(Results[0])
305 Возвращает bResult
```

<a id="sym-154236"></a>

## PlasticSourceControlUtils::GetWorkspaceInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 308 · function

```
bool PlasticSourceControlUtils::GetWorkspaceInfo(FString & OutWorkspaceSelector,FString & OutBranchName,FString & OutRepositoryName,FString & OutServerUrl,TArray<FString> & OutErrorMessages)
```

AST · строки 308–318

```
310 Объявляет — TArray<FString> Results;
311 Объявляет — bool bResult = RunCommand(TEXT("workspaceinfo"), TArray<FString>(), TArray<FString>(), Results, OutErrorMessages);
312 Если (bResult)
314   Записывает в bResult значение PlasticSourceControlParsers::ParseWorkspaceInfo(Results, OutWorkspaceSelector, OutBranchName, OutRepositoryName, OutServerUrl)
317 Возвращает bResult
```

<a id="sym-154237"></a>

## PlasticSourceControlUtils::GetChangesetNumber

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 320 · function

```
bool PlasticSourceControlUtils::GetChangesetNumber(int32 & OutChangesetNumber,TArray<FString> & OutErrorMessages)
```

AST с фрагментами · строки 320–334

```
322 Объявляет — TArray<FString> Results;
323 Объявляет — TArray<FString> Parameters;
324 Вызывает Parameters.Add(TEXT("--header"))
325 Вызывает Parameters.Add(TEXT("--machinereadable"))
326 Вызывает Parameters.Add(TEXT("--fieldseparator=\"") FILE_STATUS_SEPARATOR TEXT("\""))
327 Объявляет — bool bResult = RunCommand(TEXT("status"), Parameters, TArray<FString>(), Results, OutErrorMessages);
328 Если (bResult)
330   Записывает в bResult значение PlasticSourceControlParsers::GetChangesetFromWorkspaceStatus(Results, OutChangesetNumber)
333 Возвращает bResult
```

<a id="sym-154238"></a>

## PlasticSourceControlUtils::RunCheckConnection

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 336 · function

```
bool PlasticSourceControlUtils::RunCheckConnection(FString & OutWorkspaceSelector,FString & OutBranchName,FString & OutRepositoryName,FString & OutServerUrl,TArray<FString> & OutInfoMessages,TArray<FString> & OutErrorMessages)
```

AST · строки 336–344

```
338 Объявляет — TArray<FString> Parameters;
339 Если (PlasticSourceControlUtils::GetWorkspaceInfo(OutWorkspaceSelector, OutBranchName, OutRepositoryName, OutServerUrl, OutErrorMessages))
341   Вызывает Parameters.Add(FString::Printf(TEXT("--server=%s"), *OutServerUrl))
343 Возвращает PlasticSourceControlUtils::RunCommand(TEXT("checkconnection"), Parameters, TArray<FString>(), OutInfoMessages, OutErrorMessages)
```

<a id="sym-154239"></a>

## PlasticSourceControlUtils::UserNameToDisplayName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 346 · function

```
FString PlasticSourceControlUtils::UserNameToDisplayName(const FString & InUserName)
```

AST · строки 346–362

```
348 Если (const FString* Result = GetDefault<UPlasticSourceControlProjectSettings>()->UserNameToDisplayName.Find(InUserName))
350   Возвращает *Result
352 Иначе
352   Если (GetDefault<UPlasticSourceControlProjectSettings>()->bHideEmailDomainInUsername)
354     Объявляет — int32 EmailDomainSeparatorIndex;
355     Если (InUserName.FindChar(TEXT('@'), EmailDomainSeparatorIndex))
357       Возвращает InUserName.Left(EmailDomainSeparatorIndex)
361 Возвращает InUserName
```

<a id="sym-154240"></a>

## PlasticSourceControlUtils::RunStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 379 · function

```
bool PlasticSourceControlUtils::RunStatus(const FString & InDir,TArray<FString> && InFiles,const EStatusSearchType InSearchType,TArray<FString> & OutErrorMessages,TArray<FPlasticSourceControlState> & OutStates,int32 & OutChangeset)
```

AST с фрагментами · строки 379–458

```
381 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunStatus)
383 Вызывает check(InFiles.Num() > 0)
385 Объявляет — TArray<FString> Parameters;
386 Вызывает Parameters.Add(TEXT("--machinereadable"))
387 Вызывает Parameters.Add(TEXT("--fieldseparator=\"") FILE_STATUS_SEPARATOR TEXT("\""))
388 Вызывает Parameters.Add(TEXT("--controlledchanged"))
389 Если (InSearchType == EStatusSearchType::All)
395   Вызывает Parameters.Add(TEXT("--changed"))
396   Вызывает Parameters.Add(TEXT("--localdeleted"))
397   Вызывает Parameters.Add(TEXT("--private"))
398   Вызывает Parameters.Add(TEXT("--ignored"))
402 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
403 Объявляет — const bool bUsesCheckedOutChanged = Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::StatusIsCheckedOutChanged;
404 Если (bUsesCheckedOutChanged)
406   Вызывает Parameters.Add(TEXT("--iscochanged"))
410 Объявляет — TArray<FString> OnePath;
413 Объявляет — const bool bSingleFile = (InFiles.Num() == 1) && (FPaths::FileExists(InFiles[0]));
414 Если (bSingleFile)
416   Вызывает OnePath.Add(InFiles[0])
418 Иначе
420   Вызывает OnePath.Add(InDir)
422 Объявляет — TArray<FString> Results;
423 Объявляет — TArray<FString> ErrorMessages;
424 Объявляет — const bool bResult = RunCommand(TEXT("status"), Parameters, OnePath, Results, ErrorMessages);
425 Вызывает OutErrorMessages.Append(MoveTemp(ErrorMessages))
426 Если (bResult)
429   Если (Results.Num() > 0)
431     Вызывает PlasticSourceControlParsers::GetChangesetFromWorkspaceStatus(Results, OutChangeset)
432     Вызывает Results.RemoveAt(0, EAllowShrinking::No)
436   Перебор — for (FString& Result : Results)
438     Вызывает FPaths::NormalizeFilename(Result)
441   Объявляет — const bool bWholeDirectory = (InFiles.Num() == 1) && (InFiles[0] == InDir);
442   Если (bWholeDirectory)
446     Вызывает UE_LOGF(LogSourceControl, Verbose, "RunStatus(%ls): 1) special case for status of a directory:", *InDir)
447     Вызывает PlasticSourceControlParsers::ParseDirectoryStatusResult(InDir, Results, OutStates)
449   Иначе
452     Вызывает UE_LOGF(LogSourceControl, Verbose, "RunStatus(%ls...): 2) general case for %d file(s) in a directory (%ls)", *InFiles[0], InFiles.Num(), *InDir)
453     Вызывает PlasticSourceControlParsers::ParseFileStatusResult(MoveTemp(InFiles), Results, OutStates)
457 Возвращает bResult
```

<a id="sym-154241"></a>

## PlasticSourceControlUtils::FLocksCache::Reset

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 464 · function

```
void PlasticSourceControlUtils::FLocksCache::Reset()
```

AST · строки 464–469

```
466 Объявляет — FScopeLock Lock(&CriticalSection);
467 Вызывает Locks.Reset()
468 Записывает в Timestamp значение FDateTime()
```

<a id="sym-154242"></a>

## PlasticSourceControlUtils::FLocksCache::SetLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 471 · function

```
void PlasticSourceControlUtils::FLocksCache::SetLocks(const TArray<FPlasticSourceControlLockRef> & InLocks)
```

AST · строки 471–476

```
473 Объявляет — FScopeLock Lock(&CriticalSection);
474 Записывает в Locks значение InLocks
475 Записывает в Timestamp значение FDateTime::Now()
```

<a id="sym-154243"></a>

## PlasticSourceControlUtils::FLocksCache::GetLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 478 · function

```
bool PlasticSourceControlUtils::FLocksCache::GetLocks(TArray<FPlasticSourceControlLockRef> & OutLocks)
```

AST · строки 478–488

```
480 Объявляет — FScopeLock Lock(&CriticalSection);
481 Объявляет — const FTimespan ElapsedTime = FDateTime::Now() - Timestamp;
482 Если (ElapsedTime.GetTotalSeconds() < 60.0)
484   Записывает в OutLocks значение Locks
485   Возвращает true
487 Возвращает false
```

<a id="sym-154244"></a>

## PlasticSourceControlUtils::InvalidateLocksCache

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 499 · function

```
void PlasticSourceControlUtils::InvalidateLocksCache()
```

AST · строки 499–503

```
501 Вызывает LocksCacheForAllDestBranches.Reset()
502 Вызывает LocksCacheForWorkingBranch.Reset()
```

<a id="sym-154245"></a>

## PlasticSourceControlUtils::RunListLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 505 · function

```
bool PlasticSourceControlUtils::RunListLocks(const FPlasticSourceControlProvider & InProvider,const bool bInForAllDestBranches,TArray<FPlasticSourceControlLockRef> & OutLocks)
```

AST с фрагментами · строки 505–547

```
507 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunListLocks)
509 Объявляет — FLocksCache& LocksCache = bInForAllDestBranches ? LocksCacheForAllDestBranches : LocksCacheForWorkingBranch;
511 Если (LocksCache.GetLocks(OutLocks))
512   Возвращает true
514 Объявляет — TArray<FString> Results;
515 Объявляет — TArray<FString> ErrorMessages;
516 Объявляет — TArray<FString> Parameters;
517 Вызывает Parameters.Add(TEXT("list"))
518 Вызывает Parameters.Add(TEXT("--machinereadable"))
519 Вызывает Parameters.Add(TEXT("--smartlocks"))
520 Вызывает Parameters.Add(FString::Printf(TEXT("--repository=%s"), *InProvider.GetRepositoryName()))
521 Вызывает Parameters.Add(TEXT("--anystatus"))
522 Вызывает Parameters.Add(TEXT("--fieldseparator=\"") FILE_STATUS_SEPARATOR TEXT("\""))
524 Вызывает Parameters.Add(TEXT("--dateformat=yyyy-MM-ddTHH:mm:ss"))
526 Если (!bInForAllDestBranches && (InProvider.GetPlasticScmVersion() >= PlasticSourceControlVersions::WorkingBranch))
529   Вызывает Parameters.Add(FString::Printf(TEXT("--workingbranch=%s"), *InProvider.GetBranchName()))
531 Объявляет — const bool bResult = RunCommand(TEXT("lock"), Parameters, TArray<FString>(), Results, ErrorMessages);
533 Если (bResult)
535   Вызывает OutLocks.Reserve(Results.Num())
536   Цикл — for (int32 IdxResult = 0; IdxResult < Results.Num(); IdxResult++)
538     Объявляет — const FString& Result = Results[IdxResult];
539     Объявляет — FPlasticSourceControlLock&& Lock = PlasticSourceControlParsers::ParseLockInfo(Result);
540     Вызывает OutLocks.Add(MakeShareable(new FPlasticSourceControlLock(Lock)))
543   Вызывает LocksCache.SetLocks(OutLocks)
546 Возвращает bResult
```

<a id="sym-154246"></a>

## PlasticSourceControlUtils::GetLocksForWorkingBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 549 · function

```
TArray<FPlasticSourceControlLockRef> PlasticSourceControlUtils::GetLocksForWorkingBranch(const FPlasticSourceControlProvider & InProvider,const TArray<FString> & InFiles)
```

AST · строки 549–574

```
551 Объявляет — TArray<FPlasticSourceControlLockRef> Locks;
554 Объявляет — const bool bInForAllDestBranches = false;
555 Вызывает RunListLocks(InProvider, bInForAllDestBranches, Locks)
557 Объявляет — TArray<FPlasticSourceControlLockRef> MatchingLocks;
558 Вызывает MatchingLocks.Reserve(InFiles.Num())
561 Перебор — for (const FString& File : InFiles)
563   Перебор — for (const FPlasticSourceControlLockRef& Lock : Locks)
565     Если (File.EndsWith(Lock->Path))
567       Вызывает MatchingLocks.Add(Lock)
568       Выходит из ближайшего цикла или switch — break;
573 Возвращает MatchingLocks
```

<a id="sym-154247"></a>

## PlasticSourceControlUtils::LocksToFileNames

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 576 · function

```
TArray<FString> PlasticSourceControlUtils::LocksToFileNames(const FString InWorkspaceRoot,const TArray<FPlasticSourceControlLockRef> & InLocks)
```

AST · строки 576–590

```
578 Объявляет — TArray<FString> Files;
581 Объявляет — const FString& WorkspaceRoot = InWorkspaceRoot[InWorkspaceRoot.Len() - 1] == TEXT('/') ? InWorkspaceRoot.LeftChop(1) : InWorkspaceRoot;
583 Вызывает Files.Reserve(InLocks.Num())
584 Перебор — for (const FPlasticSourceControlLockRef& Lock : InLocks)
586   Вызывает Files.AddUnique(FPaths::Combine(WorkspaceRoot, Lock->Path))
589 Возвращает Files
```

<a id="sym-154248"></a>

## PlasticSourceControlUtils::RunFileinfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 602 · function

```
bool PlasticSourceControlUtils::RunFileinfo(const bool bInWholeDirectory,const bool bInUpdateHistory,TArray<FString> & OutErrorMessages,TArray<FPlasticSourceControlState> & InOutStates)
```

AST · строки 602–657

```
604 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunFileinfo)
606 Объявляет — bool bResult = true;
607 Объявляет — TArray<FString> SelectedFiles;
609 Объявляет — TArray<FPlasticSourceControlState> SelectedStates;
610 Объявляет — TArray<FPlasticSourceControlState> OptimizedStates;
611 Перебор — for (FPlasticSourceControlState& State : InOutStates)
625   Если (bInUpdateHistory || ((State.WorkspaceState == EWorkspaceState::Controlled) && !bInWholeDirectory) || (State.WorkspaceState == EWorkspaceState::Changed) || (State.WorkspaceState == EWorkspaceState::LocallyDeleted) )
631     Вызывает SelectedFiles.Add(State.LocalFilename)
632     Вызывает SelectedStates.Add(MoveTemp(State))
634   Иначе
636     Вызывает OptimizedStates.Add(MoveTemp(State))
639 Записывает в InOutStates значение MoveTemp(OptimizedStates)
641 Если (SelectedStates.Num())
643   Объявляет — TArray<FString> Results;
644   Объявляет — TArray<FString> ErrorMessages;
645   Объявляет — TArray<FString> Parameters;
646   Вызывает Parameters.Add(TEXT("--format=\"{RevisionChangeset};{RevisionHeadChangeset};{RepSpec};{LockedBy};{LockedWhere};{ServerPath}\""))
647   Записывает в bResult значение RunCommand(TEXT("fileinfo"), Parameters, SelectedFiles, Results, ErrorMessages)
648   Вызывает OutErrorMessages.Append(MoveTemp(ErrorMessages))
649   Если (bResult)
651     Вызывает PlasticSourceControlParsers::ParseFileinfoResults(Results, SelectedStates)
652     Вызывает InOutStates.Append(MoveTemp(SelectedStates))
656 Возвращает bResult
```

<a id="sym-154249"></a>

## PlasticSourceControlUtils::RunCheckMergeStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 660 · function

```
bool PlasticSourceControlUtils::RunCheckMergeStatus(const TArray<FString> & InFiles,TArray<FString> & OutErrorMessages,TArray<FPlasticSourceControlState> & OutStates)
```

AST · строки 660–750

```
662 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunCheckMergeStatus)
664 Объявляет — bool bResult = false;
665 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
667 Объявляет — const FString MergeProgressFilename = FPaths::Combine(*Provider.GetPathToWorkspaceRoot(), TEXT(".plastic/plastic.mergeprogress"));
668 Если (FPaths::FileExists(MergeProgressFilename))
671   Объявляет — FString MergeProgressContent;
672   Если (FFileHelper::LoadFileToString(MergeProgressContent, *MergeProgressFilename))
674     Вызывает UE_LOGF(LogSourceControl, Verbose, "RunCheckMergeStatus: %ls:\n%ls", *MergeProgressFilename, *MergeProgressContent)
680     Объявляет — static const FString MergeFromString(TEXT("merged from: "));
681     Объявляет — const int32 MergeFromIndex = MergeProgressContent.Find(MergeFromString, ESearchCase::CaseSensitive);
682     Если (MergeFromIndex > INDEX_NONE)
684       Объявляет — const FString MergeType = MergeProgressContent.RightChop(MergeFromIndex + MergeFromString.Len());
685       Объявляет — int32 SpaceBeforeChangesetIndex;
686       Если (MergeType.FindChar(TEXT(' '), SpaceBeforeChangesetIndex))
689         Объявляет — const FString ChangesetString = MergeType.RightChop(SpaceBeforeChangesetIndex + 1);
690         Объявляет — const int32 Changeset = FCString::Atoi(*ChangesetString);
691         Объявляет — const FString ChangesetSpecification = FString::Printf(TEXT("cs:%d"), Changeset);
693         Объявляет — TArray<FString> Results;
694         Объявляет — TArray<FString> ErrorMessages;
695         Объявляет — TArray<FString> Parameters;
696         Вызывает Parameters.Add(ChangesetSpecification)
698         Объявляет — int32 SpaceBeforeChangeset2Index;
699         Если (ChangesetString.FindLastChar(TEXT(' '), SpaceBeforeChangeset2Index))
702           Объявляет — const FString Changeset2String = ChangesetString.RightChop(SpaceBeforeChangeset2Index + 1);
703           Объявляет — const int32 Changeset2 = FCString::Atoi(*Changeset2String);
704           Объявляет — const FString Changeset2Specification = FString::Printf(TEXT("--interval-origin=cs:%d"), Changeset2);
706           Вызывает Parameters.Add(Changeset2Specification)
708         Иначе
710           Если (MergeType.StartsWith(TEXT("Cherrypicking"), ESearchCase::CaseSensitive))
712             Вызывает Parameters.Add(TEXT("--cherrypicking"))
716         Объявляет — const TArray<FString> PendingMergeParameters = Parameters;
717         Вызывает Parameters.Add(TEXT("--machinereadable"))
719         Записывает в bResult значение RunCommand(TEXT("merge"), Parameters, TArray<FString>(), Results, ErrorMessages)
720         Вызывает OutErrorMessages.Append(MoveTemp(ErrorMessages))
722         Перебор — for (const FString& Result : Results)
724           Объявляет — PlasticSourceControlParsers::FPlasticMergeConflictParser MergeConflict(Result);
725           Вызывает UE_LOGF(LogSourceControl, Log, "MergeConflict.Filename: '%ls'", *MergeConflict.Filename)
726           Перебор — for (FPlasticSourceControlState& State : OutStates)
728             Вызывает UE_LOGF(LogSourceControl, Log, "State.LocalFilename: '%ls'", *State.LocalFilename)
729             Если (State.LocalFilename.EndsWith(MergeConflict.Filename, ESearchCase::CaseSensitive))
731               Вызывает UE_LOGF(LogSourceControl, Verbose, "MergeConflict '%ls' found Base cs:%ls From cs:%ls", *MergeConflict.Filename, *MergeConflict.BaseChangeset, *MergeConflict.SourceChangeset)
732               Записывает в State.WorkspaceState значение EWorkspaceState::Conflicted
733               Записывает в State.PendingResolveInfo значение { MergeConflict.Filename, MergeConflict.Filename, MergeConflict.SourceChangeset, MergeConflict.BaseChangeset }
739               Записывает в State.PendingMergeParameters значение PendingMergeParameters
740               Выходит из ближайшего цикла или switch — break;
749 Возвращает bResult
```

<a id="sym-154250"></a>

## PlasticSourceControlUtils::FindCommonDirectory

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 752 · function

```
FString PlasticSourceControlUtils::FindCommonDirectory(const FString & InPath1,const FString & InPath2)
```

AST · строки 752–768

```
754 Объявляет — const int32 MinLen = FMath::Min(InPath1.Len(), InPath2.Len());
755 Объявляет — int32 IndexAfterLastCommonSeparator = 0;
756 Цикл — for (int32 Index = 0; Index < MinLen; Index++)
758   Если (InPath1[Index] != InPath2[Index])
760     Выходит из ближайшего цикла или switch — break;
762   Если (InPath1[Index] == TEXT('/'))
764     Записывает в IndexAfterLastCommonSeparator значение Index + 1
767 Возвращает InPath1.Left(IndexAfterLastCommonSeparator)
```

<a id="sym-154251"></a>

## PlasticSourceControlUtils::RunUpdateStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 779 · function

```
bool PlasticSourceControlUtils::RunUpdateStatus(const TArray<FString> & InFiles,const EStatusSearchType InSearchType,const bool bInUpdateHistory,TArray<FString> & OutErrorMessages,TArray<FPlasticSourceControlState> & OutStates,int32 & OutChangeset)
```

AST · строки 779–894

```
781 Объявляет — bool bResults = true;
783 Объявляет — const FString& WorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot();
792 Объявляет — static TArray<FString> RootDirs = { FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()), FPaths::ConvertRelativePathToFull(FPaths::ProjectConfigDir()), FPaths::ConvertRelativePathToFull(FPaths::ProjectPluginsDir()), FPaths::ConvertRelativePathToFull(FPaths::GameSourceDir()), FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir()) };
802 Объявляет — TMap<FString, FFilesInCommonDir> GroupOfFiles;
803 Перебор — for (const FString& File : InFiles)
806   Если (!File.StartsWith(WorkspaceRoot))
808     Вызывает UE_LOGF(LogSourceControl, Verbose, "%ls is out of the Workspace", *File)
809     Переходит к следующей итерации — continue;
812   Объявляет — bool bDirFound = false;
813   Перебор — for (const auto& RootDir : RootDirs)
815     Если (File.StartsWith(RootDir))
817       Объявляет — FFilesInCommonDir* ExistingGroup = GroupOfFiles.Find(RootDir);
818       Если (ExistingGroup != nullptr)
821         Если (!File.StartsWith(ExistingGroup->CommonDir))
824           Записывает в ExistingGroup->CommonDir значение FindCommonDirectory(ExistingGroup->CommonDir, File)
826         Вызывает ExistingGroup->Files.Add(File)
828       Иначе
830         Объявляет — FString Path = FPaths::GetPath(File) + TEXT('/');
831         Вызывает GroupOfFiles.Add(RootDir, { MoveTemp(Path), {File}})
834       Записывает в bDirFound значение true
835       Выходит из ближайшего цикла или switch — break;
842   Если (!bDirFound)
844     Объявляет — const FString Path = FPaths::GetPath(File) + TEXT('/');
845     Объявляет — FFilesInCommonDir* ExistingGroup = GroupOfFiles.Find(Path);
846     Если (ExistingGroup != nullptr)
848       Вызывает ExistingGroup->Files.Add(File)
850     Иначе
852       Вызывает GroupOfFiles.Add(Path, { Path, {File} })
857 Если (InFiles.Num() > 0)
859   Вызывает UE_LOGF(LogSourceControl, Verbose, "RunUpdateStatus: %d file(s)/%d directory(ies) ('%ls'...)", InFiles.Num(), GroupOfFiles.Num(), *InFiles[0])
861 Иначе
863   Вызывает UE_LOGF(LogSourceControl, Warning, "RunUpdateStatus: NO file")
867 Перебор — for (auto& Group : GroupOfFiles)
869   Объявляет — const bool bWholeDirectory = ((Group.Value.Files.Num() == 1) && (Group.Value.CommonDir == Group.Value.Files[0]));
873   Объявляет — TArray<FPlasticSourceControlState> States;
874   Объявляет — const bool bGroupOk = RunStatus(Group.Value.CommonDir, MoveTemp(Group.Value.Files), InSearchType, OutErrorMessages, States, OutChangeset);
875   Если (!bGroupOk)
877     Записывает в bResults значение false
879   Иначе
879     Если (States.Num() > 0)
885       Обновляет bResults операцией &= с RunFileinfo(bWholeDirectory, bInUpdateHistory, OutErrorMessages, States)
887   Вызывает OutStates.Append(MoveTemp(States))
891 Вызывает RunCheckMergeStatus(InFiles, OutErrorMessages, OutStates)
893 Возвращает bResults
```

<a id="sym-154252"></a>

## PlasticSourceControlUtils::RunGetFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 897 · function

```
bool PlasticSourceControlUtils::RunGetFile(const FString & InRevSpec,const FString & InDumpFileName)
```

AST · строки 897–912

```
899 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunGetFile)
901 Объявляет — int32 ReturnCode = 0;
902 Объявляет — FString Results;
903 Объявляет — FString Errors;
905 Объявляет — TArray<FString> Parameters;
906 Вызывает Parameters.Add(FString::Printf(TEXT("\"%s\""), *InRevSpec))
907 Вызывает Parameters.Add(TEXT("--raw"))
908 Вызывает Parameters.Add(FString::Printf(TEXT("--file=\"%s\""), *InDumpFileName))
909 Объявляет — const bool bResult = PlasticSourceControlUtils::RunCommand(TEXT("getfile"), Parameters, TArray<FString>(), Results, Errors);
911 Возвращает bResult
```

<a id="sym-154253"></a>

## PlasticSourceControlUtils::RunGetHistory

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 915 · function

```
bool PlasticSourceControlUtils::RunGetHistory(const bool bInUpdateHistory,TArray<FPlasticSourceControlState> & InOutStates,TArray<FString> & OutErrorMessages)
```

AST · строки 915–973

```
917 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunGetHistory)
919 Объявляет — bool bResult = true;
920 Объявляет — FString Results;
921 Объявляет — FString Errors;
922 Объявляет — TArray<FString> Parameters;
924 Если (bInUpdateHistory)
926   Вызывает Parameters.Add(TEXT("--moveddeleted"))
928 Объявляет — const FScopedTempFile HistoryResultFile(TEXT("History-"), TEXT(".xml"));
929 Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *HistoryResultFile.GetFilename()))
930 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
931 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
932 Если (Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::NewHistoryLimit)
934   Если (bInUpdateHistory)
937     Вызывает Parameters.Add(FString::Printf(TEXT("--limit=%d"), GetDefault<UPlasticSourceControlProjectSettings>()->LimitNumberOfRevisionsInHistory))
939   Иначе
942     Вызывает Parameters.Add(TEXT("--limit=1"))
946 Объявляет — TArray<FString> Files;
947 Вызывает Files.Reserve(InOutStates.Num())
948 Перебор — for (const FPlasticSourceControlState& State : InOutStates)
951   Если (!bInUpdateHistory && State.DepotRevisionChangeset == ISourceControlState::INVALID_REVISION)
952     Переходит к следующей итерации — continue;
954   Если (State.IsSourceControlled() && !State.IsAdded())
956     Вызывает Files.Add(State.LocalFilename)
959 Если (Files.Num() > 0)
961   Записывает в bResult значение RunCommand(TEXT("history"), Parameters, Files, Results, Errors)
962   Если (bResult)
964     Записывает в bResult значение PlasticSourceControlParsers::ParseHistoryResults(bInUpdateHistory, HistoryResultFile.GetFilename(), InOutStates)
966   Если (!Errors.IsEmpty())
968     Вызывает OutErrorMessages.Add(MoveTemp(Errors))
972 Возвращает bResult
```

<a id="sym-154254"></a>

## PlasticSourceControlUtils::RunUpdate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 976 · function

```
bool PlasticSourceControlUtils::RunUpdate(const TArray<FString> & InFiles,const bool bInIsPartialWorkspace,const FString & InChangesetId,TArray<FString> & OutUpdatedFiles,TArray<FString> & OutErrorMessages)
```

AST · строки 976–1027

```
978 Объявляет — bool bResult = false;
980 Объявляет — TArray<FString> Parameters;
983 Если (!bInIsPartialWorkspace)
985   Объявляет — const FScopedTempFile UpdateResultFile(TEXT("Update-"), TEXT(".xml"));
986   Объявляет — TArray<FString> InfoMessages;
987   Если (!InChangesetId.IsEmpty())
989     Вызывает Parameters.Add(FString::Printf(TEXT("--changeset=%s"), *InChangesetId))
991   Иначе
993     Вызывает Parameters.Add(TEXT("--last"))
995   Вызывает Parameters.Add(TEXT("--dontmerge"))
996   Вызывает Parameters.Add(TEXT("--noinput"))
997   Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *UpdateResultFile.GetFilename()))
998   Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
999   Записывает в bResult значение PlasticSourceControlUtils::RunCommand(TEXT("update"), Parameters, TArray<FString>(), InfoMessages, OutErrorMessages)
1000   Если (bResult)
1003     Объявляет — FString Results;
1004     Если (FFileHelper::LoadFileToString(Results, *UpdateResultFile.GetFilename()))
1006       Записывает в bResult значение PlasticSourceControlParsers::ParseUpdateResults(Results, OutUpdatedFiles)
1010 Иначе
1012   Объявляет — TArray<FString> Results;
1013   Если (!InChangesetId.IsEmpty())
1015     Вызывает Parameters.Add(FString::Printf(TEXT("--changeset=%s"), *InChangesetId))
1017   Вызывает Parameters.Add(TEXT("--report"))
1018   Вызывает Parameters.Add(TEXT("--machinereadable"))
1019   Записывает в bResult значение PlasticSourceControlUtils::RunCommand(TEXT("partial update"), Parameters, InFiles, Results, OutErrorMessages)
1020   Если (bResult)
1022     Записывает в bResult значение PlasticSourceControlParsers::ParseUpdateResults(Results, OutUpdatedFiles)
1026 Возвращает bResult
```

<a id="sym-154255"></a>

## PlasticSourceControlUtils::RunGetChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1030 · function

```
bool PlasticSourceControlUtils::RunGetChangelists(TArray<FPlasticSourceControlChangelistState> & OutChangelistsStates,TArray<TArray<FPlasticSourceControlState>> & OutCLFilesStates,TArray<FString> & OutErrorMessages)
```

AST · строки 1030–1072

```
1032 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PlasticSourceControlUtils::RunGetChangelists)
1034 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1036 Объявляет — FString Results;
1037 Объявляет — FString Errors;
1038 Объявляет — const FScopedTempFile GetChangelistFile(TEXT("StatusChangelist-"), TEXT(".xml"));
1039 Объявляет — TArray<FString> Parameters;
1040 Вызывает Parameters.Add(TEXT("--changelists"))
1041 Вызывает Parameters.Add(TEXT("--controlledchanged"))
1042 Если (Provider.AccessSettings().GetViewLocalChanges())
1046   Вызывает Parameters.Add(TEXT("--changed"))
1047   Вызывает Parameters.Add(TEXT("--localdeleted"))
1048   Вызывает Parameters.Add(TEXT("--private"))
1052 Объявляет — const bool bUsesCheckedOutChanged = Provider.GetPlasticScmVersion() >= PlasticSourceControlVersions::StatusIsCheckedOutChanged;
1053 Если (bUsesCheckedOutChanged)
1055   Вызывает Parameters.Add(TEXT("--iscochanged"))
1058 Вызывает Parameters.Add(TEXT("--noheader"))
1059 Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *GetChangelistFile.GetFilename()))
1060 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1061 Объявляет — bool bResult = RunCommand(TEXT("status"), Parameters, TArray<FString>(), Results, Errors);
1062 Если (bResult)
1064   Записывает в bResult значение PlasticSourceControlParsers::ParseChangelistsResults(GetChangelistFile.GetFilename(), OutChangelistsStates, OutCLFilesStates)
1066 Если (!Errors.IsEmpty())
1068   Вызывает OutErrorMessages.Add(MoveTemp(Errors))
1071 Возвращает bResult
```

<a id="sym-154256"></a>

## PlasticSourceControlUtils::AddShelvedFileToChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1074 · function

```
void PlasticSourceControlUtils::AddShelvedFileToChangelist(FPlasticSourceControlChangelistState & InOutChangelistsState,FString && InFilename,EWorkspaceState InShelveStatus,FString && InMovedFrom)
```

AST · строки 1074–1105

```
1076 Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> ShelveState = MakeShared<FPlasticSourceControlState>(MoveTemp(InFilename), InShelveStatus);
1077 Записывает в ShelveState->MovedFrom значение MoveTemp(InMovedFrom)
1080 Если (InShelveStatus != EWorkspaceState::Deleted)
1082   Объявляет — const TSharedRef<FPlasticSourceControlRevision, ESPMode::ThreadSafe> SourceControlRevision = MakeShared<FPlasticSourceControlRevision>();
1083   Записывает в SourceControlRevision->State значение &ShelveState.Get()
1084   Записывает в SourceControlRevision->Filename значение ShelveState->GetFilename()
1085   Записывает в SourceControlRevision->ShelveId значение InOutChangelistsState.ShelveId
1086   Записывает в SourceControlRevision->ChangesetNumber значение InOutChangelistsState.ShelveId
1087   Записывает в SourceControlRevision->Date значение InOutChangelistsState.ShelveDate
1089   Вызывает ShelveState->History.Add(SourceControlRevision)
1093 Если (FSourceControlStateRef* ExistingShelveState = InOutChangelistsState.ShelvedFiles.FindByPredicate( [&ShelveState](const FSourceControlStateRef& State) { return State->GetFilename().Equals(ShelveState->GetFilename()); }))
1099   Записывает в *ExistingShelveState значение MoveTemp(ShelveState)
1101 Иначе
1103   Вызывает InOutChangelistsState.ShelvedFiles.Add(MoveTemp(ShelveState))
```

<a id="sym-154257"></a>

## PlasticSourceControlUtils::AddShelvedFileToChangelist::__anona075991b0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1095 · function

```
PlasticSourceControlUtils::AddShelvedFileToChangelist::__anona075991b0102(const FSourceControlStateRef& State)
```

Лямбда AST · строки 1095–1097

```
1094 Захват лямбды — [&ShelveState]
1096 Возвращает State->GetFilename().Equals(ShelveState->GetFilename())
```

<a id="sym-154258"></a>

## PlasticSourceControlUtils::RunGetShelveFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1112 · function

```
bool PlasticSourceControlUtils::RunGetShelveFiles(TArray<FPlasticSourceControlChangelistState> & InOutChangelistsStates,TArray<FString> & OutErrorMessages)
```

AST · строки 1112–1135

```
1114 Объявляет — bool bCommandSuccessful = true;
1116 Объявляет — const FString& WorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot();
1118 Перебор — for (FPlasticSourceControlChangelistState& ChangelistState : InOutChangelistsStates)
1120   Если (ChangelistState.ShelveId != ISourceControlState::INVALID_REVISION)
1122     Объявляет — TArray<FString> Results;
1123     Объявляет — TArray<FString> Parameters;
1125     Вызывает Parameters.Add(FString::Printf(TEXT("sh:%d"), ChangelistState.ShelveId))
1126     Объявляет — const bool bDiffSuccessful = PlasticSourceControlUtils::RunCommand(TEXT("diff"), Parameters, TArray<FString>(), Results, OutErrorMessages);
1127     Если (bDiffSuccessful)
1129       Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseShelveDiffResult(WorkspaceRoot, MoveTemp(Results), ChangelistState)
1134 Возвращает bCommandSuccessful
```

<a id="sym-154259"></a>

## PlasticSourceControlUtils::RunGetShelves

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1138 · function

```
bool PlasticSourceControlUtils::RunGetShelves(TArray<FPlasticSourceControlChangelistState> & InOutChangelistsStates,TArray<FString> & OutErrorMessages)
```

AST · строки 1138–1163

```
1140 Объявляет — bool bCommandSuccessful;
1142 Объявляет — FString Results;
1143 Объявляет — FString Errors;
1144 Объявляет — TArray<FString> Parameters;
1145 Вызывает Parameters.Add(TEXT("\"shelves where owner = 'me'\""))
1146 Вызывает Parameters.Add(TEXT("--xml"))
1147 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1148 Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("find"), Parameters, TArray<FString>(), Results, Errors)
1149 Если (bCommandSuccessful)
1151   Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseShelvesResults(Results, InOutChangelistsStates)
1152   Если (bCommandSuccessful)
1154     Записывает в bCommandSuccessful значение RunGetShelveFiles(InOutChangelistsStates, OutErrorMessages)
1157 Если (!Errors.IsEmpty())
1159   Вызывает OutErrorMessages.Add(MoveTemp(Errors))
1162 Возвращает bCommandSuccessful
```

<a id="sym-154260"></a>

## PlasticSourceControlUtils::RunGetShelveFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1170 · function

```
bool PlasticSourceControlUtils::RunGetShelveFiles(const int32 InShelveId,TArray<FPlasticSourceControlRevision> & OutBaseRevisions,TArray<FString> & OutErrorMessages)
```

AST · строки 1170–1191

```
1172 Объявляет — bool bCommandSuccessful = true;
1174 Объявляет — const FString& WorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot();
1176 Если (InShelveId != ISourceControlState::INVALID_REVISION)
1178   Объявляет — TArray<FString> Results;
1179   Объявляет — TArray<FString> Parameters;
1180   Вызывает Parameters.Add(FString::Printf(TEXT("sh:%d"), InShelveId))
1181   Вызывает Parameters.Add(TEXT("--format=\"{status};{baserevid};{path}\""))
1182   Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1183   Объявляет — const bool bDiffSuccessful = PlasticSourceControlUtils::RunCommand(TEXT("diff"), Parameters, TArray<FString>(), Results, OutErrorMessages);
1184   Если (bDiffSuccessful)
1186     Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseShelveDiffResults(WorkspaceRoot, MoveTemp(Results), OutBaseRevisions)
1190 Возвращает bCommandSuccessful
```

<a id="sym-154261"></a>

## PlasticSourceControlUtils::RunGetShelve

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1193 · function

```
bool PlasticSourceControlUtils::RunGetShelve(const int32 InShelveId,FString & OutComment,FDateTime & OutDate,FString & OutOwner,TArray<FPlasticSourceControlRevision> & OutBaseRevisions,TArray<FString> & OutErrorMessages)
```

AST · строки 1193–1218

```
1195 Объявляет — bool bCommandSuccessful;
1197 Объявляет — FString Results;
1198 Объявляет — FString Errors;
1199 Объявляет — TArray<FString> Parameters;
1200 Вызывает Parameters.Add(FString::Printf(TEXT("\"shelves where ShelveId = %d\""), InShelveId))
1201 Вызывает Parameters.Add(TEXT("--xml"))
1202 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1203 Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("find"), Parameters, TArray<FString>(), Results, Errors)
1204 Если (bCommandSuccessful)
1206   Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseShelvesResult(Results, OutComment, OutDate, OutOwner)
1207   Если (bCommandSuccessful)
1209     Записывает в bCommandSuccessful значение RunGetShelveFiles(InShelveId, OutBaseRevisions, OutErrorMessages)
1212 Если (!Errors.IsEmpty())
1214   Вызывает OutErrorMessages.Add(MoveTemp(Errors))
1217 Возвращает bCommandSuccessful
```

<a id="sym-154262"></a>

## PlasticSourceControlUtils::RunGetChangesets

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1220 · function

```
bool PlasticSourceControlUtils::RunGetChangesets(const FDateTime & InFromDate,TArray<FPlasticSourceControlChangesetRef> & OutChangesets,TArray<FString> & OutErrorMessages)
```

AST · строки 1220–1247

```
1222 Объявляет — bool bCommandSuccessful = false;
1224 Объявляет — const FScopedTempFile ChangesetResultFile(TEXT("FindChangeset-"), TEXT(".xml"));
1225 Объявляет — TArray<FString> Results;
1226 Объявляет — TArray<FString> Errors;
1227 Объявляет — TArray<FString> Parameters;
1228 Вызывает Parameters.Add(TEXT("changesets"))
1229 Если (InFromDate != FDateTime())
1231   Вызывает Parameters.Add(FString::Printf(TEXT("\"where date >= '%d/%d/%d'\""), InFromDate.GetYear(), InFromDate.GetMonth(), InFromDate.GetDay()))
1233 Вызывает Parameters.Add(TEXT("order by ChangesetId desc"))
1234 Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *ChangesetResultFile.GetFilename()))
1235 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1236 Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("find"), Parameters, TArray<FString>(), Results, Errors)
1237 Если (bCommandSuccessful && FPaths::FileExists(ChangesetResultFile.GetFilename()))
1239   Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseChangesetsResults(ChangesetResultFile.GetFilename(), OutChangesets)
1241 Если (Errors.Num() > 0)
1243   Вызывает OutErrorMessages.Append(MoveTemp(Errors))
1246 Возвращает bCommandSuccessful
```

<a id="sym-154263"></a>

## PlasticSourceControlUtils::RunGetChangesetFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1249 · function

```
bool PlasticSourceControlUtils::RunGetChangesetFiles(const FPlasticSourceControlChangesetRef & InChangeset,TArray<FPlasticSourceControlStateRef> & OutFiles,TArray<FString> & OutErrorMessages)
```

AST · строки 1249–1271

```
1251 Объявляет — bool bCommandSuccessful = false;
1253 Объявляет — const FScopedTempFile LogResultFile(TEXT("Log-"), TEXT(".xml"));
1254 Объявляет — FString Results;
1255 Объявляет — FString Errors;
1256 Объявляет — TArray<FString> Parameters;
1257 Вызывает Parameters.Add(FString::Printf(TEXT("cs:%d"), InChangeset->ChangesetId))
1258 Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *LogResultFile.GetFilename()))
1259 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1260 Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("log"), Parameters, TArray<FString>(), Results, Errors)
1261 Если (bCommandSuccessful && FPaths::FileExists(LogResultFile.GetFilename()))
1263   Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseLogResults(LogResultFile.GetFilename(), InChangeset, OutFiles)
1265 Если (!Errors.IsEmpty())
1267   Вызывает OutErrorMessages.Add(MoveTemp(Errors))
1270 Возвращает bCommandSuccessful
```

<a id="sym-154264"></a>

## PlasticSourceControlUtils::RunGetBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1273 · function

```
bool PlasticSourceControlUtils::RunGetBranches(const FDateTime & InFromDate,TArray<FPlasticSourceControlBranchRef> & OutBranches,TArray<FString> & OutErrorMessages)
```

AST · строки 1273–1303

```
1275 Объявляет — bool bCommandSuccessful;
1277 Объявляет — const FScopedTempFile BranchResultFile(TEXT("FindBranches-"), TEXT(".xml"));
1278 Объявляет — FString Results;
1279 Объявляет — FString Errors;
1280 Объявляет — TArray<FString> Parameters;
1281 Вызывает Parameters.Add(TEXT("branches"))
1282 Если (InFromDate != FDateTime())
1285   Вызывает Parameters.Add(FString::Printf(TEXT("\"where date >= '%d/%d/%d'\" or changesets >= '%d/%d/%d'"), InFromDate.GetYear(), InFromDate.GetMonth(), InFromDate.GetDay(), InFromDate.GetYear(), InFromDate.GetMonth(), InFromDate.GetDay() ))
1290 Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *BranchResultFile.GetFilename()))
1291 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1292 Записывает в bCommandSuccessful значение PlasticSourceControlUtils::RunCommand(TEXT("find"), Parameters, TArray<FString>(), Results, Errors)
1293 Если (bCommandSuccessful)
1295   Записывает в bCommandSuccessful значение PlasticSourceControlParsers::ParseBranchesResults(BranchResultFile.GetFilename(), OutBranches)
1297 Если (!Errors.IsEmpty())
1299   Вызывает OutErrorMessages.Add(MoveTemp(Errors))
1302 Возвращает bCommandSuccessful
```

<a id="sym-154265"></a>

## PlasticSourceControlUtils::RunSwitch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1305 · function

```
bool PlasticSourceControlUtils::RunSwitch(const FString & InBranchName,const int32 InChangesetId,const bool bInIsPartialWorkspace,TArray<FString> & OutUpdatedFiles,TArray<FString> & OutErrorMessages)
```

AST · строки 1305–1350

```
1307 Объявляет — bool bResult = false;
1309 Объявляет — const FScopedTempFile SwitchResultFile(TEXT("Switch-"), TEXT(".xml"));
1310 Объявляет — TArray<FString> InfoMessages;
1311 Объявляет — TArray<FString> Parameters;
1312 Если (InChangesetId != ISourceControlState::INVALID_REVISION)
1315   Вызывает Parameters.Add(FString::Printf(TEXT("cs:%d"), InChangesetId))
1317 Иначе
1319   Вызывает Parameters.Add(FString::Printf(TEXT("\"br:%s\""), *InBranchName))
1321 Вызывает Parameters.Add(TEXT("--noinput"))
1323 Если (!bInIsPartialWorkspace)
1325   Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *SwitchResultFile.GetFilename()))
1326   Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1327   Записывает в bResult значение PlasticSourceControlUtils::RunCommand(TEXT("switch"), Parameters, TArray<FString>(), InfoMessages, OutErrorMessages)
1328   Если (bResult)
1331     Объявляет — FString Results;
1332     Если (FFileHelper::LoadFileToString(Results, *SwitchResultFile.GetFilename()))
1334       Записывает в bResult значение PlasticSourceControlParsers::ParseUpdateResults(Results, OutUpdatedFiles)
1338 Иначе
1340   Объявляет — TArray<FString> Results;
1341   Вызывает Parameters.Add(TEXT("--report"))
1342   Записывает в bResult значение PlasticSourceControlUtils::RunCommand(TEXT("partial switch"), Parameters, TArray<FString>(), Results, OutErrorMessages)
1343   Если (bResult)
1345     Записывает в bResult значение PlasticSourceControlParsers::ParseUpdateResults(Results, OutUpdatedFiles)
1349 Возвращает bResult
```

<a id="sym-154266"></a>

## PlasticSourceControlUtils::RunMergeBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1352 · function

```
bool PlasticSourceControlUtils::RunMergeBranch(const FString & InBranchName,TArray<FString> & OutUpdatedFiles,TArray<FString> & OutErrorMessages)
```

AST · строки 1352–1375

```
1354 Объявляет — bool bResult = false;
1356 Объявляет — const FScopedTempFile MergeResultFile(TEXT("Merge-"), TEXT(".xml"));
1357 Объявляет — TArray<FString> InfoMessages;
1358 Объявляет — TArray<FString> Parameters;
1359 Вызывает Parameters.Add(FString::Printf(TEXT("--xml=\"%s\""), *MergeResultFile.GetFilename()))
1360 Вызывает Parameters.Add(TEXT("--encoding=\"utf-8\""))
1361 Вызывает Parameters.Add(TEXT("--merge"))
1362 Вызывает Parameters.Add(FString::Printf(TEXT("\"br:%s\""), *InBranchName))
1363 Записывает в bResult значение PlasticSourceControlUtils::RunCommand(TEXT("merge"), Parameters, TArray<FString>(), InfoMessages, OutErrorMessages)
1364 Если (bResult)
1367   Объявляет — FString Results;
1368   Если (FFileHelper::LoadFileToString(Results, *MergeResultFile.GetFilename()))
1370     Вызывает PlasticSourceControlParsers::ParseMergeResults(Results, OutUpdatedFiles)
1374 Возвращает bResult
```

<a id="sym-154267"></a>

## PlasticSourceControlUtils::RunCreateBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1377 · function

```
bool PlasticSourceControlUtils::RunCreateBranch(const FString & InBranchName,const FString & InComment,TArray<FString> & OutErrorMessages)
```

AST · строки 1377–1392

```
1380 Объявляет — const FScopedTempFile BranchCommentFile(InComment);
1381 Если (!BranchCommentFile.GetFilename().IsEmpty())
1383   Объявляет — TArray<FString> Parameters;
1384   Объявляет — TArray<FString> InfoMessages;
1385   Вызывает Parameters.Add(TEXT("create"))
1386   Вызывает Parameters.Add(FString::Printf(TEXT("\"%s\""), *InBranchName))
1387   Вызывает Parameters.Add(FString::Printf(TEXT("--commentsfile=\"%s\""), *BranchCommentFile.GetFilename()))
1388   Возвращает PlasticSourceControlUtils::RunCommand(TEXT("branch"), Parameters, TArray<FString>(), InfoMessages, OutErrorMessages)
1391 Возвращает false
```

<a id="sym-154268"></a>

## PlasticSourceControlUtils::RunRenameBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1394 · function

```
bool PlasticSourceControlUtils::RunRenameBranch(const FString & InOldName,const FString & InNewName,TArray<FString> & OutErrorMessages)
```

AST · строки 1394–1402

```
1396 Объявляет — TArray<FString> Parameters;
1397 Объявляет — TArray<FString> InfoMessages;
1398 Вызывает Parameters.Add(TEXT("rename"))
1399 Вызывает Parameters.Add(FString::Printf(TEXT("\"br:%s\""), *InOldName))
1400 Вызывает Parameters.Add(FString::Printf(TEXT("\"%s\""), *InNewName))
1401 Возвращает PlasticSourceControlUtils::RunCommand(TEXT("branch"), Parameters, TArray<FString>(), InfoMessages, OutErrorMessages)
```

<a id="sym-154269"></a>

## PlasticSourceControlUtils::RunDeleteBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1404 · function

```
bool PlasticSourceControlUtils::RunDeleteBranches(const TArray<FString> & InBranchNames,TArray<FString> & OutErrorMessages)
```

AST · строки 1404–1414

```
1406 Объявляет — TArray<FString> Parameters;
1407 Объявляет — TArray<FString> InfoMessages;
1408 Вызывает Parameters.Add(TEXT("delete"))
1409 Перебор — for (const FString& BranchName : InBranchNames)
1411   Вызывает Parameters.Add(FString::Printf(TEXT("\"br:%s\""), *BranchName))
1413 Возвращает PlasticSourceControlUtils::RunCommand(TEXT("branch"), Parameters, TArray<FString>(), InfoMessages, OutErrorMessages)
```

<a id="sym-154270"></a>

## PlasticSourceControlUtils::UpdateCachedStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1416 · function

```
bool PlasticSourceControlUtils::UpdateCachedStates(TArray<FPlasticSourceControlState> && InStates)
```

AST · строки 1416–1435

```
1418 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1419 Объявляет — const FDateTime Now = FDateTime::Now();
1421 Объявляет — bool bUpdatedStates = false;
1422 Перебор — for (auto&& InState : InStates)
1424   Объявляет — TSharedRef<FPlasticSourceControlState, ESPMode::ThreadSafe> State = Provider.GetStateInternal(InState.LocalFilename);
1426   Если (*State != InState)
1428     Записывает в bUpdatedStates значение true
1430   Записывает в *State значение MoveTemp(InState)
1431   Записывает в State->TimeStamp значение Now
1434 Возвращает bUpdatedStates
```

<a id="sym-154271"></a>

## PlasticSourceControlUtils::RemoveRedundantErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1437 · function

```
void PlasticSourceControlUtils::RemoveRedundantErrors(FPlasticSourceControlCommand & InCommand,const FString & InFilter)
```

AST · строки 1437–1456

```
1439 Объявляет — bool bFoundRedundantError = false;
1440 Перебор — for (const FString& ErrorMessage : InCommand.ErrorMessages)
1442   Если (ErrorMessage.Contains(InFilter, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
1444     Вызывает InCommand.InfoMessages.Add(ErrorMessage)
1445     Записывает в bFoundRedundantError значение true
1449 Вызывает InCommand.ErrorMessages.RemoveAll(PlasticSourceControlParsers::FRemoveRedundantErrors(InFilter))
1452 Если (bFoundRedundantError && InCommand.ErrorMessages.Num() == 0 && !InCommand.bCommandSuccessful)
1454   Записывает в InCommand.bCommandSuccessful значение true
```

<a id="sym-154272"></a>

## PlasticSourceControlUtils::SwitchVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.cpp, строка 1458 · function

```
void PlasticSourceControlUtils::SwitchVerboseLogs(const bool bInEnable)
```

AST · строки 1458–1468

```
1460 Если (bInEnable && LogSourceControl.GetVerbosity() < ELogVerbosity::Verbose)
1462   Вызывает LogSourceControl.SetVerbosity(ELogVerbosity::Verbose)
1464 Иначе
1464   Если (!bInEnable && LogSourceControl.GetVerbosity() == ELogVerbosity::Verbose)
1466     Вызывает LogSourceControl.SetVerbosity(ELogVerbosity::Log)
```

<a id="sym-154273"></a>

## PlasticSourceControlUtils::RunCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 34 · prototype

```
bool PlasticSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,FString & OutResults,FString & OutErrors)
```

[Разбор связанной реализации](symbols-0155.md#sym-154216)

Комментарий исходника

```
Run a Plastic command - the result is the output of cm, as a multi-line string.

@param	InCommand			The Plastic command - e.g. commit
@param	InParameters		The parameters to the Plastic command
@param	InFiles				The files to be operated on
@param	OutResults			The results (from StdOut) as a multi-line string.
@param	OutErrors			Any errors (from StdErr) as a multi-line string.
@returns true if the command succeeded and returned no errors
```

<a id="sym-154274"></a>

## PlasticSourceControlUtils::RunCommand

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 46 · prototype

```
bool PlasticSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InParameters,const TArray<FString> & InFiles,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154217)

Комментарий исходника

```
Run a Plastic command - the result is parsed in an array of strings.

@param	InCommand			The Plastic command - e.g. commit
@param	InParameters		The parameters to the Plastic command
@param	InFiles				The files to be operated on
@param	OutResults			The results (from StdOut) as an array per-line
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
@returns true if the command succeeded and returned no errors
```

<a id="sym-154275"></a>

## PlasticSourceControlUtils::FindPlasticBinaryPath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 51 · prototype

```
FString PlasticSourceControlUtils::FindPlasticBinaryPath()
```

[Разбор связанной реализации](symbols-0155.md#sym-154218)

Комментарий исходника

```
Find the path to the Plastic binary: for now relying on the Path to access the "cm" command.
```

<a id="sym-154276"></a>

## PlasticSourceControlUtils::OpenDesktopApplication

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 58 · prototype

```
bool PlasticSourceControlUtils::OpenDesktopApplication(const bool bInBranchExplorer=false)
```

[Разбор связанной реализации](symbols-0155.md#sym-154221)

Комментарий исходника

```
Open the Desktop Application.

@param	bInBranchExplorer	Should it open the Branch Explorer instead of the Workspace Explorer (false by default)?
```

<a id="sym-154277"></a>

## PlasticSourceControlUtils::OpenDesktopApplicationForDiff

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 65 · prototype

```
bool PlasticSourceControlUtils::OpenDesktopApplicationForDiff(const int32 InChangesetId)
```

[Разбор связанной реализации](symbols-0155.md#sym-154224)

Комментарий исходника

```
Open the Desktop Application for diffing a Changeset.

@param	InChangesetId		Changeset to diff
```

<a id="sym-154278"></a>

## PlasticSourceControlUtils::OpenDesktopApplicationForDiff

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 73 · prototype

```
bool PlasticSourceControlUtils::OpenDesktopApplicationForDiff(const int32 InChangesetIdSrc,const int32 InChangesetIdDst)
```

[Разбор связанной реализации](symbols-0155.md#sym-154225)

Комментарий исходника

```
Open the Desktop Application for diffing a couple of Changesets.

@param	InChangesetIdSrc	Source (Left) Changeset to diff
@param	InChangesetIdDst	Destination (Right) Changeset to diff
```

<a id="sym-154279"></a>

## PlasticSourceControlUtils::OpenDesktopApplicationForDiff

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 80 · prototype

```
bool PlasticSourceControlUtils::OpenDesktopApplicationForDiff(const FString & InBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154226)

Комментарий исходника

```
Open the Desktop Application for diffing a whole Branch.

@param	InBranchName		Name of the Branch to diff
```

<a id="sym-154280"></a>

## PlasticSourceControlUtils::OpenLockRulesInCloudDashboard

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 87 · prototype

```
void PlasticSourceControlUtils::OpenLockRulesInCloudDashboard(const FString & InOrganizationName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154227)

Комментарий исходника

```
Open the Unity Cloud Dashboard on the page to show and manage Lock Rules.

@param	InOrganizationName	Name of the organization to use, from the server URL
```

<a id="sym-154281"></a>

## PlasticSourceControlUtils::GetWorkspacePath

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 95 · prototype

```
bool PlasticSourceControlUtils::GetWorkspacePath(const FString & InPathToGameDir,FString & OutWorkspaceRoot)
```

[Разбор связанной реализации](symbols-0155.md#sym-154228)

Комментарий исходника

```
Find the root of the Plastic workspace, looking from the GameDir and upward in its parent directories
@param InPathToGameDir		The path to the Game Directory
@param OutWorkspaceRoot		The path to the root directory of the Plastic workspace if found, else the path to the GameDir
@returns true if the command succeeded
```

<a id="sym-154282"></a>

## PlasticSourceControlUtils::GetPlasticScmVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 102 · prototype

```
bool PlasticSourceControlUtils::GetPlasticScmVersion(FSoftwareVersion & OutPlasticScmVersion)
```

[Разбор связанной реализации](symbols-0155.md#sym-154229)

Комментарий исходника

```
Get Unity Version Control CLI version
@param	OutCliVersion		Version of the Unity Version Control Command Line Interface tool
@returns true if the command succeeded
```

<a id="sym-154283"></a>

## PlasticSourceControlUtils::GetCmLocation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 109 · prototype

```
bool PlasticSourceControlUtils::GetCmLocation(FString & OutCmLocation)
```

[Разбор связанной реализации](symbols-0155.md#sym-154230)

Комментарий исходника

```
Get Unity Version Control CLI location
@param	OutCmLocation		Path to the "cm" executable
@returns true if the command succeeded
```

<a id="sym-154284"></a>

## PlasticSourceControlUtils::GetConfigSetFilesAsReadOnly

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 115 · prototype

```
bool PlasticSourceControlUtils::GetConfigSetFilesAsReadOnly()
```

[Разбор связанной реализации](symbols-0155.md#sym-154231)

Комментарий исходника

```
Checks weather Unity Version Control is configured to set files as read-only on update & checkin
@returns true if SetFilesAsReadOnly is enabled in client.conf
```

<a id="sym-154285"></a>

## PlasticSourceControlUtils::GetConfigDefaultRepServer

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 121 · prototype

```
FString PlasticSourceControlUtils::GetConfigDefaultRepServer()
```

[Разбор связанной реализации](symbols-0155.md#sym-154232)

Комментарий исходника

```
Get from config the name of the default cloud organization or the url of the default on-prem server
@returns Returns the location of the default repository server
```

<a id="sym-154286"></a>

## PlasticSourceControlUtils::GetDefaultUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 127 · prototype

```
FString PlasticSourceControlUtils::GetDefaultUserName()
```

[Разбор связанной реализации](symbols-0155.md#sym-154233)

Комментарий исходника

```
Get Unity Version Control user for the default server
@returns	Name of the Unity Version Control user configured globally
```

<a id="sym-154287"></a>

## PlasticSourceControlUtils::GetProfileUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 134 · prototype

```
FString PlasticSourceControlUtils::GetProfileUserName(const FString & InServerUrl)
```

[Разбор связанной реализации](symbols-0155.md#sym-154234)

Комментарий исходника

```
Get Unity Version Control user for the specified server
@param	InServerUrl		Name of the specified server
@returns	Name of the Unity Version Control user for the specified server
```

<a id="sym-154288"></a>

## PlasticSourceControlUtils::GetWorkspaceName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 142 · prototype

```
bool PlasticSourceControlUtils::GetWorkspaceName(const FString & InWorkspaceRoot,FString & OutWorkspaceName,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154235)

Комментарий исходника

```
Get workspace name
@param	InWorkspaceRoot		The workspace from where to run the command - typically the Project path
@param	OutWorkspaceName	Name of the current workspace
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
```

<a id="sym-154289"></a>

## PlasticSourceControlUtils::GetWorkspaceInfo

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 153 · prototype

```
bool PlasticSourceControlUtils::GetWorkspaceInfo(FString & OutWorkspaceSelector,FString & OutBranchName,FString & OutRepositoryName,FString & OutServerUrl,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154236)

Комментарий исходника

```
Get workspace info: the current branch, repository name, and server URL

@param	OutWorkspaceSelector	Name of the current branch, changeset or label depending on the workspace selector
@param	OutBranchName		Name of the current branch
@param	OutRepositoryName	Name of the repository of the current workspace
@param	OutServerUrl		URL/Port of the server of the repository
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
```

<a id="sym-154290"></a>

## PlasticSourceControlUtils::GetChangesetNumber

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 162 · prototype

```
bool PlasticSourceControlUtils::GetChangesetNumber(int32 & OutChangesetNumber,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154237)

Комментарий исходника

```
Get the current changeset number from the workspace (-1 for a partial workspace)

@param	OutChangesetNumber	Current changeset number
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
```

<a id="sym-154291"></a>

## PlasticSourceControlUtils::RunCheckConnection

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 174 · prototype

```
bool PlasticSourceControlUtils::RunCheckConnection(FString & OutWorkspaceSelector,FString & OutBranchName,FString & OutRepositoryName,FString & OutServerUrl,TArray<FString> & OutInfoMessages,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154238)

Комментарий исходника

```
Get workspace info and check the connection to the server

@param	OutWorkspaceSelector	Name of the current branch, changeset or label depending on the workspace selector
@param	OutBranchName			Name of the current branch when available
@param	OutRepositoryName		Name of the repository of the current workspace
@param	OutServerUrl			URL/Port of the server of the repository
@param	OutInfoMessages			Result of the connection test
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154292"></a>

## PlasticSourceControlUtils::UserNameToDisplayName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 183 · prototype

```
FString PlasticSourceControlUtils::UserNameToDisplayName(const FString & InUserName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154239)

Комментарий исходника

```
Use the Project Settings to replace Unity Version Control full username/e-mail by a shorter version for display.

Used when retrieving the username of a revision, to display in history and content browser asset tooltip.

@param	InUserName			The Unity Version Control username to shorten for display.
```

<a id="sym-154293"></a>

## PlasticSourceControlUtils::InvalidateLocksCache

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 188 · prototype

```
void PlasticSourceControlUtils::InvalidateLocksCache()
```

[Разбор связанной реализации](symbols-0155.md#sym-154244)

Комментарий исходника

```
Invalidate the cache of locks so that the next call to RunListLocks() will not use it and actually run the cm lock list command
```

<a id="sym-154294"></a>

## PlasticSourceControlUtils::RunListLocks

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 198 · prototype

```
bool PlasticSourceControlUtils::RunListLocks(const FPlasticSourceControlProvider & InProvider,const bool bInForAllDestBranches,TArray<FPlasticSourceControlLockRef> & OutLocks)
```

[Разбор связанной реализации](symbols-0155.md#sym-154245)

Комментарий исходника

```
Run a Plastic "lock list" command and parse it.

@param	InProvider				The source control provider to get the repository and current branch to ask the locks for
@param   bInForAllDestBranches	Retrieve locks for all destination branches, or restrict them to only those applying to the working branch
@param	OutLocks				The list of locks
@returns true if the command succeeded and returned no errors
```

<a id="sym-154295"></a>

## PlasticSourceControlUtils::GetLocksForWorkingBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 207 · prototype

```
TArray<FPlasticSourceControlLockRef> PlasticSourceControlUtils::GetLocksForWorkingBranch(const FPlasticSourceControlProvider & InProvider,const TArray<FString> & InFiles)
```

[Разбор связанной реализации](symbols-0155.md#sym-154246)

Комментарий исходника

```
Get locks applying to the working branch for the specified files.

@param	InProvider			The source control provider to get the repository and current branch to ask the locks for
@param	InFiles				The files to be operated on (server paths)
@return	OutLocks			The list of corresponding locks if any
```

<a id="sym-154296"></a>

## PlasticSourceControlUtils::LocksToFileNames

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 215 · prototype

```
TArray<FString> PlasticSourceControlUtils::LocksToFileNames(const FString InWorkspaceRoot,const TArray<FPlasticSourceControlLockRef> & InLocks)
```

[Разбор связанной реализации](symbols-0155.md#sym-154247)

Комментарий исходника

```
Get the list of filenames from the list of locks
@param	InWorkspaceRoot		The workspace from where to run the command - typically the Project path
@param	InLocks				Locks to get the file names for
@return	List of absolute filenames
```

<a id="sym-154297"></a>

## PlasticSourceControlUtils::RunUpdateStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 235 · prototype

```
bool PlasticSourceControlUtils::RunUpdateStatus(const TArray<FString> & InFiles,const EStatusSearchType InSearchType,const bool bInUpdateHistory,TArray<FString> & OutErrorMessages,TArray<FPlasticSourceControlState> & OutStates,int32 & OutChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154251)

Комментарий исходника

```
Run a Plastic "status" command and parse it.

@param	InFiles				The files to be operated on
@param	InSearchType		Call "status" with "--all", or with just "--controlledchanged" when doing only a quick check following a source control operation
@param	bInUpdateHistory	If getting the history of files, force execute the fileinfo command required to do get RepSpec of xlinks (history view or visual diff)
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
@param	OutStates			States of the files
@param	OutChangeset		The current Changeset Number
@returns true if the command succeeded and returned no errors
```

<a id="sym-154298"></a>

## PlasticSourceControlUtils::RunGetFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 244 · prototype

```
bool PlasticSourceControlUtils::RunGetFile(const FString & InRevSpec,const FString & InDumpFileName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154252)

Комментарий исходника

```
Run a Plastic "cat" command to dump the binary content of a revision into a file.

@param	InRevSpec				The revision specification to get
@param	InDumpFileName			The temporary file to dump the revision
@returns true if the command succeeded and returned no errors
```

<a id="sym-154299"></a>

## PlasticSourceControlUtils::RunGetHistory

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 253 · prototype

```
bool PlasticSourceControlUtils::RunGetHistory(const bool bInUpdateHistory,TArray<FPlasticSourceControlState> & InOutStates,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154253)

Комментарий исходника

```
Run Plastic "history" and "log" commands and parse their XML results.

@param	bInUpdateHistory	If getting the history of files, versus only checking the heads of branches to detect newer commits
@param	InOutStates			The file states to update with the history
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
```

<a id="sym-154300"></a>

## PlasticSourceControlUtils::RunUpdate

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 264 · prototype

```
bool PlasticSourceControlUtils::RunUpdate(const TArray<FString> & InFiles,const bool bInIsPartialWorkspace,const FString & InChangesetId,TArray<FString> & OutUpdatedFiles,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154254)

Комментарий исходника

```
Run a Plastic "update" command to sync the workspace and parse its XML results.

@param	InFiles					The files or paths to sync
@param	bInIsPartialWorkspace	Whether running on a partial/gluon or regular/full workspace
@param	InChangesetId			The optional changeset to sync to (leave empty to sync to the latest in the branch)
@param	OutUpdatedFiles			The files that where updated
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154301"></a>

## PlasticSourceControlUtils::RunGetChangelists

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 272 · prototype

```
bool PlasticSourceControlUtils::RunGetChangelists(TArray<FPlasticSourceControlChangelistState> & OutChangelistsStates,TArray<TArray<FPlasticSourceControlState>> & OutCLFilesStates,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154255)

Комментарий исходника

```
Run a Plastic "status --changelist --xml" and parse its XML result.
@param	OutChangelistsStates	The list of changelists (without their files)
@param	OutCLFilesStates		The list of files per changelist
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154302"></a>

## PlasticSourceControlUtils::RunGetShelves

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 279 · prototype

```
bool PlasticSourceControlUtils::RunGetShelves(TArray<FPlasticSourceControlChangelistState> & InOutChangelistsStates,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154259)

Комментарий исходника

```
Run find "shelves where owner='me'" and for each shelve matching a changelist a "diff sh:<ShelveId>" and parse their results.
@param	InOutChangelistsStates	The list of changelists, filled with their shelved files
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154303"></a>

## PlasticSourceControlUtils::RunGetShelve

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 290 · prototype

```
bool PlasticSourceControlUtils::RunGetShelve(const int32 InShelveId,FString & OutComment,FDateTime & OutDate,FString & OutOwner,TArray<FPlasticSourceControlRevision> & OutBaseRevisions,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154261)

Комментарий исходника

```
Run find "shelves where ShelveId='NNN'" and a "diff sh:<ShelveId>" and parse their results.
@param	InShelveId			Shelve Id
@param	OutComment			Shelve Comment
@param	OutDate				Shelve Date
@param	OutOwner			Shelve Owner
@param	OutStates			Files in the shelve and their base revision id
@param	OutErrorMessages	Any errors (from StdErr) as an array per-line
```

<a id="sym-154304"></a>

## PlasticSourceControlUtils::AddShelvedFileToChangelist

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 299 · prototype

```
void PlasticSourceControlUtils::AddShelvedFileToChangelist(FPlasticSourceControlChangelistState & InOutChangelistsState,FString && InFilename,EWorkspaceState InShelveStatus,FString && InMovedFrom)
```

[Разбор связанной реализации](symbols-0155.md#sym-154256)

Комментарий исходника

```
Add a file to the shelve associated with a changelist.
@param	InOutChangelistsState	The changelist to add the file to
@param	InFilename				The file to add to the shelve
@param	InShelveStatus			The status of the file
@param	InMovedFrom				If moved, the original filename
```

<a id="sym-154305"></a>

## PlasticSourceControlUtils::RunGetChangesets

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 309 · prototype

```
bool PlasticSourceControlUtils::RunGetChangesets(const FDateTime & InFromDate,TArray<FPlasticSourceControlChangesetRef> & OutChangesets,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154262)

Комментарий исходника

```
Run find "changesets where date >= 'YYYY-MM-DD'" and parse the results.
@param	InFromDate				The date to search from
@param	OutChangesets			The list of changesets, without their files
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line

@see RunGetChangesetFiles() below used to populated a specific changeset with its list of files
```

<a id="sym-154306"></a>

## PlasticSourceControlUtils::RunGetChangesetFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 317 · prototype

```
bool PlasticSourceControlUtils::RunGetChangesetFiles(const FPlasticSourceControlChangesetRef & InChangeset,TArray<FPlasticSourceControlStateRef> & OutFiles,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154263)

Комментарий исходника

```
Run "log cs:<ChangesetId> --xml" and parse the results to populate the files from the specified changeset.
@param	InChangeset				The changeset to get the files changed
@param	OutFiles				The files changed in the specified changeset
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154307"></a>

## PlasticSourceControlUtils::RunGetBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 325 · prototype

```
bool PlasticSourceControlUtils::RunGetBranches(const FDateTime & InFromDate,TArray<FPlasticSourceControlBranchRef> & OutBranches,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154264)

Комментарий исходника

```
Run find "branches where date >= 'YYYY-MM-DD' or changesets >= 'YYYY-MM-DD'" and parse the results.
@param	InFromDate				The date to search from
@param	OutBranches				The list of branches
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154308"></a>

## PlasticSourceControlUtils::RunSwitch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 335 · prototype

```
bool PlasticSourceControlUtils::RunSwitch(const FString & InBranchName,const int32 InChangesetId,const bool bInIsPartialWorkspace,TArray<FString> & OutUpdatedFiles,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154265)

Комментарий исходника

```
Run switch br:/name and parse the results.
@param	InBranchName			The name of the branch to switch the workspace to (optional, only used if no InChangesetId)
@param	InChangesetId			The name of the changeset to switch the workspace to (optional, overrides InBranchName if set)
@param	bInIsPartialWorkspace	Whether running on a partial/gluon or regular/full workspace
@param	OutUpdatedFiles			The files that where updated
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154309"></a>

## PlasticSourceControlUtils::RunMergeBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 343 · prototype

```
bool PlasticSourceControlUtils::RunMergeBranch(const FString & InBranchName,TArray<FString> & OutUpdatedFiles,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154266)

Комментарий исходника

```
Run merge br:/name and parse the results.
@param	InBranchName			The name of the branch to merge to the current branch
@param	OutUpdatedFiles			The files that where updated
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154310"></a>

## PlasticSourceControlUtils::RunCreateBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 351 · prototype

```
bool PlasticSourceControlUtils::RunCreateBranch(const FString & InBranchName,const FString & InComment,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154267)

Комментарий исходника

```
Run branch create <name> --commentsfile
@param	InBranchName			The name of the branch to create
@param	InComment				The comment for the new branch to create
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154311"></a>

## PlasticSourceControlUtils::RunRenameBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 359 · prototype

```
bool PlasticSourceControlUtils::RunRenameBranch(const FString & InOldName,const FString & InNewName,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154268)

Комментарий исходника

```
Run branch rename <old name> <new name>
@param	InOldName				The old name of the branch to rename
@param	InNewName				The new name to rename the branch to
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154312"></a>

## PlasticSourceControlUtils::RunDeleteBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 366 · prototype

```
bool PlasticSourceControlUtils::RunDeleteBranches(const TArray<FString> & InBranchNames,TArray<FString> & OutErrorMessages)
```

[Разбор связанной реализации](symbols-0155.md#sym-154269)

Комментарий исходника

```
Run branch delete <name1> <name2 ...>
@param	InBranchNames			The name of the branch(es) to delete
@param	OutErrorMessages		Any errors (from StdErr) as an array per-line
```

<a id="sym-154313"></a>

## PlasticSourceControlUtils::UpdateCachedStates

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 372 · prototype

```
bool PlasticSourceControlUtils::UpdateCachedStates(TArray<FPlasticSourceControlState> && InStates)
```

[Разбор связанной реализации](symbols-0155.md#sym-154270)

Комментарий исходника

```
Helper function for various commands to update cached states.
@returns true if any states were updated
```

<a id="sym-154314"></a>

## PlasticSourceControlUtils::RemoveRedundantErrors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 378 · prototype

```
void PlasticSourceControlUtils::RemoveRedundantErrors(FPlasticSourceControlCommand & InCommand,const FString & InFilter)
```

[Разбор связанной реализации](symbols-0155.md#sym-154271)

Комментарий исходника

```
Remove redundant errors (that contain a particular string) and also
update the commands success status if all errors were removed.
```

<a id="sym-154315"></a>

## PlasticSourceControlUtils::SwitchVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 385 · prototype

```
void PlasticSourceControlUtils::SwitchVerboseLogs(const bool bInEnable)
```

[Разбор связанной реализации](symbols-0155.md#sym-154272)

Комментарий исходника

```
Change LogSourceControl verbosity level at startup and when toggled from the Plastic Source Control Settings

Override to Verbose or back to Log, but only if the current log verbosity is not already set to VeryVerbose
```

<a id="sym-154316"></a>

## PlasticSourceControlUtils::FindCommonDirectory

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlUtils.h, строка 391 · prototype

```
FString PlasticSourceControlUtils::FindCommonDirectory(const FString & InPath1,const FString & InPath2)
```

[Разбор связанной реализации](symbols-0155.md#sym-154250)

Комментарий исходника

```
Find the best(longest) common directory between two paths, terminated by a slash, returning an empty string if none.
Assumes that both input strings are already normalized paths, slash delimited, for performance reason.
```

<a id="sym-154317"></a>

## FPlasticSourceControlWorkspaceCreation::MakeWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 17 · function

```
void FPlasticSourceControlWorkspaceCreation::MakeWorkspace(const FParameters & InParameters)
```

AST · строки 17–23

```
19 Записывает в WorkspaceParams значение InParameters
22 Вызывает LaunchMakeWorkspaceOperation()
```

<a id="sym-154318"></a>

## FPlasticSourceControlWorkspaceCreation::LaunchMakeWorkspaceOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 26 · function

```
void FPlasticSourceControlWorkspaceCreation::LaunchMakeWorkspaceOperation()
```

AST · строки 26–44

```
28 Объявляет — TSharedRef<FPlasticMakeWorkspace, ESPMode::ThreadSafe> MakeWorkspaceOperation = ISourceControlOperation::Create<FPlasticMakeWorkspace>();
29 Записывает в MakeWorkspaceOperation->WorkspaceName значение WorkspaceParams.WorkspaceName.ToString()
30 Записывает в MakeWorkspaceOperation->RepositoryName значение WorkspaceParams.RepositoryName.ToString()
31 Записывает в MakeWorkspaceOperation->ServerUrl значение WorkspaceParams.ServerUrl.ToString()
32 Записывает в MakeWorkspaceOperation->bPartialWorkspace значение WorkspaceParams.bCreatePartialWorkspace
34 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
35 Объявляет — ECommandResult::Type Result = Provider.Execute(MakeWorkspaceOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlWorkspaceCreation::OnMakeWorkspaceOperationComplete));
36 Если (Result == ECommandResult::Succeeded)
38   Вызывает Notification.DisplayInProgress(MakeWorkspaceOperation->GetInProgressString())
40 Иначе
42   Вызывает FNotification::DisplayFailure(MakeWorkspaceOperation.Get())
```

<a id="sym-154319"></a>

## FPlasticSourceControlWorkspaceCreation::OnMakeWorkspaceOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 46 · function

```
void FPlasticSourceControlWorkspaceCreation::OnMakeWorkspaceOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 46–55

```
48 Вызывает OnSourceControlOperationComplete(InOperation, InResult)
50 Если (InResult == ECommandResult::Succeeded)
53   Вызывает LaunchMarkForAddOperation()
```

<a id="sym-154320"></a>

## FPlasticSourceControlWorkspaceCreation::LaunchMarkForAddOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 58 · function

```
void FPlasticSourceControlWorkspaceCreation::LaunchMarkForAddOperation()
```

AST · строки 58–84

```
60 Объявляет — TSharedRef<FMarkForAdd, ESPMode::ThreadSafe> MarkForAddOperation = ISourceControlOperation::Create<FMarkForAdd>();
61 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
64 Вызывает Provider.CheckPlasticAvailability()
66 Если (Provider.IsWorkspaceFound())
69   Объявляет — const TArray<FString> ProjectFiles = GetProjectFiles();
70   Объявляет — ECommandResult::Type Result = Provider.Execute(MarkForAddOperation, ProjectFiles, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlWorkspaceCreation::OnMarkForAddOperationComplete));
71   Если (Result == ECommandResult::Succeeded)
73     Вызывает Notification.DisplayInProgress(MarkForAddOperation->GetInProgressString())
75   Иначе
77     Вызывает FNotification::DisplayFailure(MarkForAddOperation.Get())
80 Иначе
82   Вызывает FNotification::DisplayFailure(MarkForAddOperation.Get())
```

<a id="sym-154321"></a>

## FPlasticSourceControlWorkspaceCreation::OnMarkForAddOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 86 · function

```
void FPlasticSourceControlWorkspaceCreation::OnMarkForAddOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 86–95

```
88 Вызывает OnSourceControlOperationComplete(InOperation, InResult)
90 Если (InResult == ECommandResult::Succeeded)
93   Вызывает LaunchCheckInOperation()
```

<a id="sym-154322"></a>

## FPlasticSourceControlWorkspaceCreation::LaunchCheckInOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 98 · function

```
void FPlasticSourceControlWorkspaceCreation::LaunchCheckInOperation()
```

AST · строки 98–113

```
100 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
101 Вызывает CheckInOperation->SetDescription(WorkspaceParams.InitialCommitMessage)
102 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
103 Объявляет — const TArray<FString> ProjectFiles = GetProjectFiles();
104 Объявляет — ECommandResult::Type Result = Provider.Execute(CheckInOperation, ProjectFiles, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw(this, &FPlasticSourceControlWorkspaceCreation::OnCheckInOperationComplete));
105 Если (Result == ECommandResult::Succeeded)
107   Вызывает Notification.DisplayInProgress(CheckInOperation->GetInProgressString())
109 Иначе
111   Вызывает FNotification::DisplayFailure(CheckInOperation.Get())
```

<a id="sym-154323"></a>

## FPlasticSourceControlWorkspaceCreation::OnCheckInOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 115 · function

```
void FPlasticSourceControlWorkspaceCreation::OnCheckInOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

Передаёт управление OnSourceControlOperationComplete с аргументами InOperation, InResult. Сам вызов записан как отдельная инструкция.

AST · строки 115–120

```
117 Вызывает OnSourceControlOperationComplete(InOperation, InResult)
```

<a id="sym-154324"></a>

## FPlasticSourceControlWorkspaceCreation::OnSourceControlOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 122 · function

```
void FPlasticSourceControlWorkspaceCreation::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 122–128

```
124 Вызывает Notification.RemoveInProgress()
127 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154325"></a>

## FPlasticSourceControlWorkspaceCreation::GetIgnoreFileName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 131 · function

```
const FString FPlasticSourceControlWorkspaceCreation::GetIgnoreFileName() const
```

AST · строки 131–136

```
133 Объявляет — const FString PathToWorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot();
134 Объявляет — const FString IgnoreFileName = FPaths::Combine(*PathToWorkspaceRoot, TEXT("ignore.conf"));
135 Возвращает IgnoreFileName
```

<a id="sym-154326"></a>

## FPlasticSourceControlWorkspaceCreation::GetProjectFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.cpp, строка 139 · function

```
TArray<FString> FPlasticSourceControlWorkspaceCreation::GetProjectFiles() const
```

AST · строки 139–154

```
141 Объявляет — TArray<FString> ProjectFiles;
142 Вызывает ProjectFiles.Add(FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()))
143 Вызывает ProjectFiles.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectConfigDir()))
144 Вызывает ProjectFiles.Add(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
145 Если (FPaths::DirectoryExists(FPaths::GameSourceDir()))
147   Вызывает ProjectFiles.Add(FPaths::ConvertRelativePathToFull(FPaths::GameSourceDir()))
149 Если (FPaths::FileExists(GetIgnoreFileName()))
151   Вызывает ProjectFiles.Add(GetIgnoreFileName())
153 Возвращает ProjectFiles
```

<a id="sym-154327"></a>

## FPlasticSourceControlWorkspaceCreation::MakeWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 27 · prototype

```
void FPlasticSourceControlWorkspaceCreation::MakeWorkspace(const FParameters & InParameters)
```

[Разбор связанной реализации](symbols-0155.md#sym-154317)

<a id="sym-154328"></a>

## FPlasticSourceControlWorkspaceCreation::LaunchMakeWorkspaceOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 31 · prototype

```
void FPlasticSourceControlWorkspaceCreation::LaunchMakeWorkspaceOperation()
```

[Разбор связанной реализации](symbols-0155.md#sym-154318)

Комментарий исходника

```
Launch initial asynchronous add and commit operations
```

<a id="sym-154329"></a>

## FPlasticSourceControlWorkspaceCreation::LaunchMarkForAddOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 32 · prototype

```
void FPlasticSourceControlWorkspaceCreation::LaunchMarkForAddOperation()
```

[Разбор связанной реализации](symbols-0155.md#sym-154320)

<a id="sym-154330"></a>

## FPlasticSourceControlWorkspaceCreation::LaunchCheckInOperation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 33 · prototype

```
void FPlasticSourceControlWorkspaceCreation::LaunchCheckInOperation()
```

[Разбор связанной реализации](symbols-0155.md#sym-154322)

<a id="sym-154331"></a>

## FPlasticSourceControlWorkspaceCreation::OnMakeWorkspaceOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 36 · prototype

```
void FPlasticSourceControlWorkspaceCreation::OnMakeWorkspaceOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154319)

Комментарий исходника

```
Delegates called when a source control operation has completed
```

<a id="sym-154332"></a>

## FPlasticSourceControlWorkspaceCreation::OnMarkForAddOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 37 · prototype

```
void FPlasticSourceControlWorkspaceCreation::OnMarkForAddOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154321)

<a id="sym-154333"></a>

## FPlasticSourceControlWorkspaceCreation::OnCheckInOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 38 · prototype

```
void FPlasticSourceControlWorkspaceCreation::OnCheckInOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154323)

<a id="sym-154334"></a>

## FPlasticSourceControlWorkspaceCreation::OnSourceControlOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 40 · prototype

```
void FPlasticSourceControlWorkspaceCreation::OnSourceControlOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154324)

Комментарий исходника

```
Generic notification handler
```

<a id="sym-154335"></a>

## FPlasticSourceControlWorkspaceCreation::GetIgnoreFileName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 45 · prototype

```
const FString FPlasticSourceControlWorkspaceCreation::GetIgnoreFileName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154325)

<a id="sym-154336"></a>

## FPlasticSourceControlWorkspaceCreation::GetProjectFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/PlasticSourceControlWorkspaceCreation.h, строка 46 · prototype

```
TArray<FString> FPlasticSourceControlWorkspaceCreation::GetProjectFiles() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154326)

<a id="sym-154337"></a>

## PlasticSourceControlBranchesListViewColumn::Name::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 14 · function

```
FName PlasticSourceControlBranchesListViewColumn::Name::Id()
```

Возвращает результат TEXT с аргументами "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–14

```
14 Возвращает TEXT("Name")
```

<a id="sym-154338"></a>

## PlasticSourceControlBranchesListViewColumn::Name::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 15 · function

```
FText PlasticSourceControlBranchesListViewColumn::Name::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Name_Column", "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15–15

```
15 Возвращает LOCTEXT("Name_Column", "Name")
```

<a id="sym-154339"></a>

## PlasticSourceControlBranchesListViewColumn::Name::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 16 · function

```
FText PlasticSourceControlBranchesListViewColumn::Name::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Name_Column_Tooltip", "Displays the asset/file name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–16

```
16 Возвращает LOCTEXT("Name_Column_Tooltip", "Displays the asset/file name")
```

<a id="sym-154340"></a>

## PlasticSourceControlBranchesListViewColumn::Repository::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 18 · function

```
FName PlasticSourceControlBranchesListViewColumn::Repository::Id()
```

Возвращает результат TEXT с аргументами "Repository". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает TEXT("Repository")
```

<a id="sym-154341"></a>

## PlasticSourceControlBranchesListViewColumn::Repository::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 19 · function

```
FText PlasticSourceControlBranchesListViewColumn::Repository::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Repository_Column", "Repository". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–19

```
19 Возвращает LOCTEXT("Repository_Column", "Repository")
```

<a id="sym-154342"></a>

## PlasticSourceControlBranchesListViewColumn::Repository::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 20 · function

```
FText PlasticSourceControlBranchesListViewColumn::Repository::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Repository_Column_Tooltip", "Displays the repository where the branch has been created". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–20

```
20 Возвращает LOCTEXT("Repository_Column_Tooltip", "Displays the repository where the branch has been created")
```

<a id="sym-154343"></a>

## PlasticSourceControlBranchesListViewColumn::CreatedBy::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 22 · function

```
FName PlasticSourceControlBranchesListViewColumn::CreatedBy::Id()
```

Возвращает результат TEXT с аргументами "CreatedBy". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает TEXT("CreatedBy")
```

<a id="sym-154344"></a>

## PlasticSourceControlBranchesListViewColumn::CreatedBy::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 23 · function

```
FText PlasticSourceControlBranchesListViewColumn::CreatedBy::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "CreatedBy_Column", "Created by". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает LOCTEXT("CreatedBy_Column", "Created by")
```

<a id="sym-154345"></a>

## PlasticSourceControlBranchesListViewColumn::CreatedBy::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 24 · function

```
FText PlasticSourceControlBranchesListViewColumn::CreatedBy::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "CreatedBy_Column_Tooltip", "Displays the name of the creator of the branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–24

```
24 Возвращает LOCTEXT("CreatedBy_Column_Tooltip", "Displays the name of the creator of the branch")
```

<a id="sym-154346"></a>

## PlasticSourceControlBranchesListViewColumn::Date::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 26 · function

```
FName PlasticSourceControlBranchesListViewColumn::Date::Id()
```

Возвращает результат TEXT с аргументами "Date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает TEXT("Date")
```

<a id="sym-154347"></a>

## PlasticSourceControlBranchesListViewColumn::Date::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 27 · function

```
FText PlasticSourceControlBranchesListViewColumn::Date::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Date_Column", "Creation date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–27

```
27 Возвращает LOCTEXT("Date_Column", "Creation date")
```

<a id="sym-154348"></a>

## PlasticSourceControlBranchesListViewColumn::Date::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 28 · function

```
FText PlasticSourceControlBranchesListViewColumn::Date::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Date_Column_Tooltip", "Displays the branch creation date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает LOCTEXT("Date_Column_Tooltip", "Displays the branch creation date")
```

<a id="sym-154349"></a>

## PlasticSourceControlBranchesListViewColumn::Comment::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 30 · function

```
FName PlasticSourceControlBranchesListViewColumn::Comment::Id()
```

Возвращает результат TEXT с аргументами "Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает TEXT("Comment")
```

<a id="sym-154350"></a>

## PlasticSourceControlBranchesListViewColumn::Comment::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 31 · function

```
FText PlasticSourceControlBranchesListViewColumn::Comment::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Comment_Column", "Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–31

```
31 Возвращает LOCTEXT("Comment_Column", "Comment")
```

<a id="sym-154351"></a>

## PlasticSourceControlBranchesListViewColumn::Comment::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 32 · function

```
FText PlasticSourceControlBranchesListViewColumn::Comment::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Comment_Column_Tooltip", "Displays the branch comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает LOCTEXT("Comment_Column_Tooltip", "Displays the branch comment")
```

<a id="sym-154352"></a>

## SPlasticSourceControlBranchRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 34 · function

```
void SPlasticSourceControlBranchRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 34–43

```
36 Записывает в BranchToVisualize значение InArgs._BranchToVisualize.Get()
37 Записывает в bIsCurrentBranch значение InArgs._bIsCurrentBranch
38 Записывает в HighlightText значение InArgs._HighlightText
40 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .ShowSelection(true);
42 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-154353"></a>

## SPlasticSourceControlBranchRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.cpp, строка 45 · function

```
TSharedRef<SWidget> SPlasticSourceControlBranchRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 45–103

```
47 Объявляет — const FSlateFontInfo FontInfo = bIsCurrentBranch ? FAppStyle::GetFontStyle("BoldFont") : FAppStyle::GetFontStyle("NormalFont");
49 Если (InColumnId == PlasticSourceControlBranchesListViewColumn::Name::Id())
51   Возвращает SNew(STextBlock) .Text(FText::FromString(BranchToVisualize->Name)) .ToolTipText(FText::FromString(BranchToVisualize->Name)) .Margin(FMargin(6.f, 1.f)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(FontInfo) .HighlightText(HighlightText)
59 Иначе
59   Если (InColumnId == PlasticSourceControlBranchesListViewColumn::Repository::Id())
61     Возвращает SNew(STextBlock) .Text(FText::FromString(BranchToVisualize->Repository)) .ToolTipText(FText::FromString(BranchToVisualize->Repository)) .Margin(FMargin(6.f, 1.f)) .Font(FontInfo) .HighlightText(HighlightText)
68   Иначе
68     Если (InColumnId == PlasticSourceControlBranchesListViewColumn::CreatedBy::Id())
70       Возвращает SNew(STextBlock) .Text(FText::FromString(PlasticSourceControlUtils::UserNameToDisplayName(BranchToVisualize->CreatedBy))) .ToolTipText(FText::FromString(BranchToVisualize->CreatedBy)) .Margin(FMargin(6.f, 1.f)) .Font(FontInfo) .HighlightText(HighlightText)
77     Иначе
77       Если (InColumnId == PlasticSourceControlBranchesListViewColumn::Date::Id())
79         Возвращает SNew(STextBlock) .Text(FText::AsDateTime(BranchToVisualize->Date)) .ToolTipText(FText::AsDateTime(BranchToVisualize->Date)) .Margin(FMargin(6.f, 1.f)) .Font(FontInfo)
85       Иначе
85         Если (InColumnId == PlasticSourceControlBranchesListViewColumn::Comment::Id())
88           Объявляет — FString CommentOnOneLine = BranchToVisualize->Comment;
89           Вызывает CommentOnOneLine.ReplaceCharInline(TEXT('\n'), TEXT(' '), ESearchCase::CaseSensitive)
91           Возвращает SNew(STextBlock) .Text(FText::FromString(MoveTemp(CommentOnOneLine))) .ToolTipText(FText::FromString(BranchToVisualize->Comment)) .Margin(FMargin(6.f, 1.f)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(FontInfo) .HighlightText(HighlightText)
99         Иначе
101           Возвращает SNullWidget::NullWidget
```

<a id="sym-154354"></a>

## PlasticSourceControlBranchesListViewColumn::Name::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 23 · prototype

```
FName PlasticSourceControlBranchesListViewColumn::Name::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154337)

<a id="sym-154355"></a>

## PlasticSourceControlBranchesListViewColumn::Name::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 24 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Name::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154338)

<a id="sym-154356"></a>

## PlasticSourceControlBranchesListViewColumn::Name::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 25 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Name::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154339)

<a id="sym-154357"></a>

## PlasticSourceControlBranchesListViewColumn::Repository::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 31 · prototype

```
FName PlasticSourceControlBranchesListViewColumn::Repository::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154340)

<a id="sym-154358"></a>

## PlasticSourceControlBranchesListViewColumn::Repository::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 32 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Repository::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154341)

<a id="sym-154359"></a>

## PlasticSourceControlBranchesListViewColumn::Repository::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 33 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Repository::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154342)

<a id="sym-154360"></a>

## PlasticSourceControlBranchesListViewColumn::CreatedBy::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 39 · prototype

```
FName PlasticSourceControlBranchesListViewColumn::CreatedBy::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154343)

<a id="sym-154361"></a>

## PlasticSourceControlBranchesListViewColumn::CreatedBy::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 40 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::CreatedBy::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154344)

<a id="sym-154362"></a>

## PlasticSourceControlBranchesListViewColumn::CreatedBy::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 41 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::CreatedBy::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154345)

<a id="sym-154363"></a>

## PlasticSourceControlBranchesListViewColumn::Date::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 47 · prototype

```
FName PlasticSourceControlBranchesListViewColumn::Date::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154346)

<a id="sym-154364"></a>

## PlasticSourceControlBranchesListViewColumn::Date::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 48 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Date::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154347)

<a id="sym-154365"></a>

## PlasticSourceControlBranchesListViewColumn::Date::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 49 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Date::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154348)

<a id="sym-154366"></a>

## PlasticSourceControlBranchesListViewColumn::Comment::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 55 · prototype

```
FName PlasticSourceControlBranchesListViewColumn::Comment::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154349)

<a id="sym-154367"></a>

## PlasticSourceControlBranchesListViewColumn::Comment::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 56 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Comment::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154350)

<a id="sym-154368"></a>

## PlasticSourceControlBranchesListViewColumn::Comment::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 57 · prototype

```
FText PlasticSourceControlBranchesListViewColumn::Comment::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154351)

<a id="sym-154369"></a>

## SPlasticSourceControlBranchRow::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 64 · function

```
SPlasticSourceControlBranchRow::SLATE_BEGIN_ARGS(SPlasticSourceControlBranchRow)
```

AST · строки 64–69

```
65 Инициализирует — : _BranchToVisualize(nullptr) , _bIsCurrentBranch(false) , _HighlightText()
68 Пустое тело функции.
```

<a id="sym-154370"></a>

## SPlasticSourceControlBranchRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 82 · prototype

```
void SPlasticSourceControlBranchRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-0155.md#sym-154352)

Комментарий исходника

```
Construct a row child widgets of the ListView.

@param InArgs Parameters including the branch to visualize in this row.
@param InOwner The owning ListView.
```

<a id="sym-154371"></a>

## SPlasticSourceControlBranchRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchRow.h, строка 85 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlBranchRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0155.md#sym-154353)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-154372"></a>

## SPlasticSourceControlBranchesWidget::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 41 · function

```
void SPlasticSourceControlBranchesWidget::Construct(const FArguments & InArgs)
```

AST · строки 41–228

```
43 Вызывает ISourceControlModule::Get().RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnSourceControlProviderChanged))
45 Записывает в SourceControlStateChangedDelegateHandle значение ISourceControlModule::Get().GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SPlasticSourceControlBranchesWidget::HandleSourceControlStateChanged))
47 Записывает в WorkspaceSelector значение FPlasticSourceControlModule::Get().GetProvider().GetWorkspaceSelector()
49 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const FPlasticSourceControlBranch&>>(TTextFilter<const FPlasticSourceControlBranch&>::FItemToStringArray::CreateSP(this, &SPlasticSourceControlBranchesWidget::PopulateItemSearchStrings))
50 Вызывает SearchTextFilter->OnChanged().AddSP(this, &SPlasticSourceControlBranchesWidget::OnRefreshUI)
52 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(7, FText::FromString(TEXT("Last week"))))
53 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(15, FText::FromString(TEXT("Last 15 days"))))
54 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(30, FText::FromString(TEXT("Last month"))))
55 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(91, FText::FromString(TEXT("Last 3 months"))))
56 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(182, FText::FromString(TEXT("Last 6 months"))))
57 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(365, FText::FromString(TEXT("Last year"))))
58 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(-1, FText::FromString(TEXT("All time"))))
60 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() // For the toolbar (Search box and Refresh button) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ CreateToolBar() ] +SHorizontalBox::Slot() .MaxWidth(10.0f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(300.0f) [ SAssignNew(BranchSearchBox, SSearchBox) .HintText(LOCTEXT("SearchBranches", "Search Branches")) .ToolTipText(LOCTEXT("PlasticBranchesSearch_Tooltip", "Filter the list of branches by keyword.")) .OnTextChanged(this, &SPlasticSourceControlBranchesWidget::OnSearchTextChanged) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(125.0f) .Padding(10.f, 0.f) [ SNew(SComboButton) .ToolTipText(LOCTEXT("PlasticBranchesDate_Tooltip", "Filter the list of branches by date of activity.")) .OnGetMenuContent(this, &SPlasticSourceControlBranchesWidget::BuildFromDateDropDownMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return FromDateInDaysValues[FromDateInDays]; }) ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ // Button to open the Changesets View SNew(SButton) .ContentPadding(FMargin(6.0f, 0.0f)) .ToolTipText(LOCTEXT("PlasticChangesetsWindowTooltip", "Open the Changesets window.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { FPlasticSourceControlModule::Get().GetChangesetsWindow().OpenTab(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SourceControl.Actions.History")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(LOCTEXT("PlasticChangesetsWindow", "Changesets")) ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ // Button to open the Branch Explorer SNew(SButton) .ContentPadding(FMargin(6.0f, 0.0f)) .ToolTipText(LOCTEXT("PlasticBranchExplorerTooltip", "Open the Branch Explorer of the Desktop Application for the current workspace.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { PlasticSourceControlUtils::OpenDesktopApplication(true); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SourceControl.Branch")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(LOCTEXT("OpenBranchExplorer", "Branch Explorer")) ] ] ] ] ] +SVerticalBox::Slot() // The main content: the list of branches [ SNew(SVerticalBox) +SVerticalBox::Slot() [ CreateContentPanel() ] +SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillHeight(1.0f) [ // Text to display when there is no branch displayed SNew(STextBlock) .Text(LOCTEXT("NoBranch", "There is no branch to display.")) .Visibility_Lambda([this]() { return SourceControlBranches.Num() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] +SVerticalBox::Slot() // Status bar (Always visible) .AutoHeight() [ SNew(SBox) .Padding(FMargin(0.f, 3.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return RefreshStatus; }) .Margin(FMargin(5.f, 0.f)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(WorkspaceSelector); }) .ToolTipText(LOCTEXT("PlasticBranchCurrent_Tooltip", "Current branch.")) ] ] ] ]
```

<a id="sym-154373"></a>

## SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 107 · function

```
SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70102()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Возвращает FromDateInDaysValues[FromDateInDays]
```

<a id="sym-154374"></a>

## SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 122 · function

```
SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70202()
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — []
123 Вызывает FPlasticSourceControlModule::Get().GetChangesetsWindow().OpenTab()
124 Возвращает FReply::Handled()
```

<a id="sym-154375"></a>

## SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 158 · function

```
SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70302()
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — []
159 Вызывает PlasticSourceControlUtils::OpenDesktopApplication(true)
160 Возвращает FReply::Handled()
```

<a id="sym-154376"></a>

## SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 200 · function

```
SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70402()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Возвращает SourceControlBranches.Num() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-154377"></a>

## SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 215 · function

```
SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70502()
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [this]
215 Возвращает RefreshStatus
```

<a id="sym-154378"></a>

## SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70602

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 222 · function

```
SPlasticSourceControlBranchesWidget::Construct::__anon33a566c70602()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Возвращает FText::FromString(WorkspaceSelector)
```

<a id="sym-154379"></a>

## SPlasticSourceControlBranchesWidget::CreateToolBar

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 230 · function

```
TSharedRef<SWidget> SPlasticSourceControlBranchesWidget::CreateToolBar()
```

AST · строки 230–242

```
232 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
234 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([this]() { bShouldRefresh = true; })), NAME_None, LOCTEXT("SourceControl_RefreshButton", "Refresh"), LOCTEXT("SourceControl_RefreshButton_Tooltip", "Refreshes branches from revision control provider."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Refresh"))
241 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-154380"></a>

## SPlasticSourceControlBranchesWidget::CreateToolBar::__anon33a566c70702

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 235 · function

```
SPlasticSourceControlBranchesWidget::CreateToolBar::__anon33a566c70702()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Записывает в bShouldRefresh значение true
```

<a id="sym-154381"></a>

## SPlasticSourceControlBranchesWidget::CreateContentPanel

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 244 · function

```
TSharedRef<SWidget> SPlasticSourceControlBranchesWidget::CreateContentPanel()
```

AST · строки 244–326

```
249 Объявляет — UPlasticSourceControlProjectSettings* Settings = GetMutableDefault<UPlasticSourceControlProjectSettings>();
250 Если (!Settings->bShowBranchRepositoryColumn)
252   Вызывает HiddenColumnsList.Add(PlasticSourceControlBranchesListViewColumn::Repository::Id())
254 Если (!Settings->bShowBranchCreatedByColumn)
256   Вызывает HiddenColumnsList.Add(PlasticSourceControlBranchesListViewColumn::CreatedBy::Id())
258 Если (!Settings->bShowBranchDateColumn)
260   Вызывает HiddenColumnsList.Add(PlasticSourceControlBranchesListViewColumn::Date::Id())
262 Если (!Settings->bShowBranchCommentColumn)
264   Вызывает HiddenColumnsList.Add(PlasticSourceControlBranchesListViewColumn::Comment::Id())
267 Объявляет — TSharedRef<SListView<FPlasticSourceControlBranchRef>> BranchView = SNew(SListView<FPlasticSourceControlBranchRef>) .ListItemsSource(&BranchRows) .OnGenerateRow(this, &SPlasticSourceControlBranchesWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SPlasticSourceControlBranchesWidget::OnOpenContextMenu) .OnMouseButtonDoubleClick(this, &SPlasticSourceControlBranchesWidget::OnItemDoubleClicked) .OnItemToString_Debug_Lambda([this](FPlasticSourceControlBranchRef Branch) { return Branch->Name; }) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(HiddenColumnsList) .OnHiddenColumnsListChanged(this, &SPlasticSourceControlBranchesWidget::OnHiddenColumnsListChanged) +SHeaderRow::Column(PlasticSourceControlBranchesListViewColumn::Name::Id()) .DefaultLabel(PlasticSourceControlBranchesListViewColumn::Name::GetDisplayText()) .DefaultTooltip(PlasticSourceControlBranchesListViewColumn::Name::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlBranchesWidget::GetColumnSortPriority, PlasticSourceControlBranchesListViewColumn::Name::Id()) .SortMode(this, &SPlasticSourceControlBranchesWidget::GetColumnSortMode, PlasticSourceControlBranchesListViewColumn::Name::Id()) .OnSort(this, &SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlBranchesListViewColumn::Repository::Id()) .DefaultLabel(PlasticSourceControlBranchesListViewColumn::Repository::GetDisplayText()) .DefaultTooltip(PlasticSourceControlBranchesListViewColumn::Repository::GetToolTipText()) .FillWidth(1.5f) .SortPriority(this, &SPlasticSourceControlBranchesWidget::GetColumnSortPriority, PlasticSourceControlBranchesListViewColumn::Repository::Id()) .SortMode(this, &SPlasticSourceControlBranchesWidget::GetColumnSortMode, PlasticSourceControlBranchesListViewColumn::Repository::Id()) .OnSort(this, &SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlBranchesListViewColumn::CreatedBy::Id()) .DefaultLabel(PlasticSourceControlBranchesListViewColumn::CreatedBy::GetDisplayText()) .DefaultTooltip(PlasticSourceControlBranchesListViewColumn::CreatedBy::GetToolTipText()) .FillWidth(2.5f) .SortPriority(this, &SPlasticSourceControlBranchesWidget::GetColumnSortPriority, PlasticSourceControlBranchesListViewColumn::CreatedBy::Id()) .SortMode(this, &SPlasticSourceControlBranchesWidget::GetColumnSortMode, PlasticSourceControlBranchesListViewColumn::CreatedBy::Id()) .OnSort(this, &SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlBranchesListViewColumn::Date::Id()) .DefaultLabel(PlasticSourceControlBranchesListViewColumn::Date::GetDisplayText()) .DefaultTooltip(PlasticSourceControlBranchesListViewColumn::Date::GetToolTipText()) .FillWidth(1.5f) .SortPriority(this, &SPlasticSourceControlBranchesWidget::GetColumnSortPriority, PlasticSourceControlBranchesListViewColumn::Date::Id()) .SortMode(this, &SPlasticSourceControlBranchesWidget::GetColumnSortMode, PlasticSourceControlBranchesListViewColumn::Date::Id()) .OnSort(this, &SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlBranchesListViewColumn::Comment::Id()) .DefaultLabel(PlasticSourceControlBranchesListViewColumn::Comment::GetDisplayText()) .DefaultTooltip(PlasticSourceControlBranchesListViewColumn::Comment::GetToolTipText()) .FillWidth(5.0f) .SortPriority(this, &SPlasticSourceControlBranchesWidget::GetColumnSortPriority, PlasticSourceControlBranchesListViewColumn::Comment::Id()) .SortMode(this, &SPlasticSourceControlBranchesWidget::GetColumnSortMode, PlasticSourceControlBranchesListViewColumn::Comment::Id()) .OnSort(this, &SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged) );
323 Записывает в BranchesListView значение BranchView
325 Возвращает BranchView
```

<a id="sym-154382"></a>

## SPlasticSourceControlBranchesWidget::CreateContentPanel::__anon33a566c70802

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 273 · function

```
SPlasticSourceControlBranchesWidget::CreateContentPanel::__anon33a566c70802(FPlasticSourceControlBranchRef Branch)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [this]
273 Возвращает Branch->Name
```

<a id="sym-154383"></a>

## SPlasticSourceControlBranchesWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 328 · function

```
TSharedRef<ITableRow> SPlasticSourceControlBranchesWidget::OnGenerateRow(FPlasticSourceControlBranchRef InBranch,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 328–335

```
330 Объявляет — const bool bIsCurrentBranch = InBranch->Name == WorkspaceSelector;
331 Возвращает SNew(SPlasticSourceControlBranchRow, OwnerTable) .BranchToVisualize(InBranch) .bIsCurrentBranch(bIsCurrentBranch) .HighlightText_Lambda([this]() { return BranchSearchBox->GetText(); })
```

<a id="sym-154384"></a>

## SPlasticSourceControlBranchesWidget::OnGenerateRow::__anon33a566c70902

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 334 · function

```
SPlasticSourceControlBranchesWidget::OnGenerateRow::__anon33a566c70902()
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [this]
334 Возвращает BranchSearchBox->GetText()
```

<a id="sym-154385"></a>

## SPlasticSourceControlBranchesWidget::OnHiddenColumnsListChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 337 · function

```
void SPlasticSourceControlBranchesWidget::OnHiddenColumnsListChanged()
```

AST · строки 337–369

```
340 Если (BranchesListView && BranchesListView->GetHeaderRow())
342   Объявляет — UPlasticSourceControlProjectSettings* Settings = GetMutableDefault<UPlasticSourceControlProjectSettings>();
343   Записывает в Settings->bShowBranchRepositoryColumn значение true
344   Записывает в Settings->bShowBranchCreatedByColumn значение true
345   Записывает в Settings->bShowBranchDateColumn значение true
346   Записывает в Settings->bShowBranchCommentColumn значение true
348   Перебор — for (const FName& ColumnId : BranchesListView->GetHeaderRow()->GetHiddenColumnIds())
350     Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Repository::Id())
352       Записывает в Settings->bShowBranchRepositoryColumn значение false
354     Иначе
354       Если (ColumnId == PlasticSourceControlBranchesListViewColumn::CreatedBy::Id())
356         Записывает в Settings->bShowBranchCreatedByColumn значение false
358       Иначе
358         Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Date::Id())
360           Записывает в Settings->bShowBranchDateColumn значение false
362         Иначе
362           Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Comment::Id())
364             Записывает в Settings->bShowBranchCommentColumn значение false
367   Вызывает Settings->SaveConfig()
```

<a id="sym-154386"></a>

## SPlasticSourceControlBranchesWidget::OnSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 371 · function

```
void SPlasticSourceControlBranchesWidget::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 371–375

```
373 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
374 Вызывает BranchSearchBox->SetError(SearchTextFilter->GetFilterErrorText())
```

<a id="sym-154387"></a>

## SPlasticSourceControlBranchesWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 377 · function

```
void SPlasticSourceControlBranchesWidget::PopulateItemSearchStrings(const FPlasticSourceControlBranch & InItem,TArray<FString> & OutStrings)
```

Передаёт управление InItem.PopulateSearchString с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает InItem.PopulateSearchString(OutStrings)
```

<a id="sym-154388"></a>

## SPlasticSourceControlBranchesWidget::OnFromDateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 382 · function

```
void SPlasticSourceControlBranchesWidget::OnFromDateChanged(int32 InFromDateInDays)
```

AST · строки 382–386

```
384 Записывает в FromDateInDays значение InFromDateInDays
385 Записывает в bShouldRefresh значение true
```

<a id="sym-154389"></a>

## SPlasticSourceControlBranchesWidget::BuildFromDateDropDownMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 388 · function

```
TSharedRef<SWidget> SPlasticSourceControlBranchesWidget::BuildFromDateDropDownMenu()
```

AST · строки 388–399

```
390 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
392 Перебор — for (const auto & FromDateInDaysValue : FromDateInDaysValues)
394   Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnFromDateChanged, FromDateInDaysValue.Key));
395   Вызывает MenuBuilder.AddMenuEntry(FromDateInDaysValue.Value, FromDateInDaysValue.Value, FSlateIcon(), MenuAction)
398 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-154390"></a>

## SPlasticSourceControlBranchesWidget::OnRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 401 · function

```
void SPlasticSourceControlBranchesWidget::OnRefreshUI()
```

AST · строки 401–421

```
403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlBranchesWidget::OnRefreshUI)
405 Объявляет — const int32 ItemCount = SourceControlBranches.Num();
406 Вызывает BranchRows.Empty(ItemCount)
407 Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCount; ++ItemIndex)
409   Объявляет — const FPlasticSourceControlBranchRef& Item = SourceControlBranches[ItemIndex];
410   Если (SearchTextFilter->PassesFilter(Item.Get()))
412     Вызывает BranchRows.Emplace(Item)
416 Если (GetListView())
418   Вызывает SortBranchView()
419   Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154391"></a>

## SPlasticSourceControlBranchesWidget::GetColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 423 · function

```
EColumnSortPriority::Type SPlasticSourceControlBranchesWidget::GetColumnSortPriority(const FName InColumnId) const
```

AST · строки 423–435

```
425 Если (InColumnId == PrimarySortedColumn)
427   Возвращает EColumnSortPriority::Primary
429 Иначе
429   Если (InColumnId == SecondarySortedColumn)
431     Возвращает EColumnSortPriority::Secondary
434 Возвращает EColumnSortPriority::Max
```

<a id="sym-154392"></a>

## SPlasticSourceControlBranchesWidget::GetColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 437 · function

```
EColumnSortMode::Type SPlasticSourceControlBranchesWidget::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 437–449

```
439 Если (InColumnId == PrimarySortedColumn)
441   Возвращает PrimarySortMode
443 Иначе
443   Если (InColumnId == SecondarySortedColumn)
445     Возвращает SecondarySortMode
448 Возвращает EColumnSortMode::None
```

<a id="sym-154393"></a>

## SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 451 · function

```
void SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 451–475

```
453 Если (InSortPriority == EColumnSortPriority::Primary)
455   Записывает в PrimarySortedColumn значение InColumnId
456   Записывает в PrimarySortMode значение InSortMode
458   Если (InColumnId == SecondarySortedColumn)
460     Записывает в SecondarySortedColumn значение FName()
461     Записывает в SecondarySortMode значение EColumnSortMode::None
464 Иначе
464   Если (InSortPriority == EColumnSortPriority::Secondary)
466     Записывает в SecondarySortedColumn значение InColumnId
467     Записывает в SecondarySortMode значение InSortMode
470 Если (GetListView())
472   Вызывает SortBranchView()
473   Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154394"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 477 · function

```
void SPlasticSourceControlBranchesWidget::SortBranchView()
```

AST · строки 477–596

```
479 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlBranchesWidget::SortBranchView)
481 Если (PrimarySortedColumn.IsNone() || BranchRows.Num() == 0)
483   Завершает вызов без значения
486 Объявляет — auto CompareNames = [](const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs) { return UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Name, *Rhs->Name); };
491 Объявляет — auto CompareRepository = [](const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs) { return UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Repository, *Rhs->Repository); };
496 Объявляет — auto CompareCreatedBy = [](const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs) { return FCString::Stricmp(*Lhs->CreatedBy, *Rhs->CreatedBy); };
501 Объявляет — auto CompareDate = [](const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs) { return Lhs->Date < Rhs->Date ? -1 : (Lhs->Date == Rhs->Date ? 0 : 1); };
506 Объявляет — auto CompareComment = [](const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs) { return FCString::Stricmp(*Lhs->Comment, *Rhs->Comment); };
511 Объявляет — auto GetCompareFunc = [&](const FName& ColumnId) { if (ColumnId == PlasticSourceControlBranchesListViewColumn::Name::Id()) { return TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareNames); } else if (ColumnId == PlasticSourceControlBranchesListViewColumn::Repository::Id()) { return TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareRepository); } else if (ColumnId == PlasticSourceControlBranchesListViewColumn::CreatedBy::Id()) { return TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareCreatedBy); } else if (ColumnId == PlasticSourceControlBranchesListViewColumn::Date::Id()) { return TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareDate); } else if (ColumnId == PlasticSourceControlBranchesListViewColumn::Comment::Id()) { return TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareComment); } else { checkNoEntry(); return TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(); }; };
540 Объявляет — TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)> PrimaryCompare = GetCompareFunc(PrimarySortedColumn);
541 Объявляет — TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)> SecondaryCompare;
542 Если (!SecondarySortedColumn.IsNone())
544   Записывает в SecondaryCompare значение GetCompareFunc(SecondarySortedColumn)
547 Если (PrimarySortMode == EColumnSortMode::Ascending)
552   Вызывает BranchRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlBranchPtr& Lhs, const FPlasticSourceControlBranchPtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())); if (Result < 0) { return true; } else if (Result > 0 || !SecondaryCompare) { return false; } else if (SecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) > 0; } })
573 Иначе
575   Вызывает BranchRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlBranchPtr& Lhs, const FPlasticSourceControlBranchPtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())); if (Result > 0) { return true; } else if (Result < 0 || !SecondaryCompare) { return false; } else if (SecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) > 0; } })
```

<a id="sym-154395"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70a02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 487 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70a02(const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs)
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — []
488 Возвращает UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Name, *Rhs->Name)
```

<a id="sym-154396"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70b02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 492 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70b02(const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — []
493 Возвращает UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Repository, *Rhs->Repository)
```

<a id="sym-154397"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70c02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 497 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70c02(const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs)
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — []
498 Возвращает FCString::Stricmp(*Lhs->CreatedBy, *Rhs->CreatedBy)
```

<a id="sym-154398"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70d02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 502 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70d02(const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — []
503 Возвращает Lhs->Date < Rhs->Date ? -1 : (Lhs->Date == Rhs->Date ? 0 : 1)
```

<a id="sym-154399"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70e02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 507 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70e02(const FPlasticSourceControlBranch* Lhs, const FPlasticSourceControlBranch* Rhs)
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — []
508 Возвращает FCString::Stricmp(*Lhs->Comment, *Rhs->Comment)
```

<a id="sym-154400"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70f02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 512 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c70f02(const FName& ColumnId)
```

Лямбда AST · строки 512–538

```
511 Захват лямбды — [&]
513 Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Name::Id())
515   Возвращает TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareNames)
517 Иначе
517   Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Repository::Id())
519     Возвращает TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareRepository)
521   Иначе
521     Если (ColumnId == PlasticSourceControlBranchesListViewColumn::CreatedBy::Id())
523       Возвращает TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareCreatedBy)
525     Иначе
525       Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Date::Id())
527         Возвращает TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareDate)
529       Иначе
529         Если (ColumnId == PlasticSourceControlBranchesListViewColumn::Comment::Id())
531           Возвращает TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>(CompareComment)
533         Иначе
535           Вызывает checkNoEntry()
536           Возвращает TFunction<int32(const FPlasticSourceControlBranch*, const FPlasticSourceControlBranch*)>()
537 Операция — ;
```

<a id="sym-154401"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c71002

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 553 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c71002(const FPlasticSourceControlBranchPtr& Lhs, const FPlasticSourceControlBranchPtr& Rhs)
```

Лямбда AST · строки 553–571

```
552 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
554 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get()));
555 Если (Result < 0)
557   Возвращает true
559 Иначе
559   Если (Result > 0 || !SecondaryCompare)
561     Возвращает false
563   Иначе
563     Если (SecondarySortMode == EColumnSortMode::Ascending)
565       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) < 0
567     Иначе
569       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) > 0
```

<a id="sym-154402"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c71102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 576 · function

```
SPlasticSourceControlBranchesWidget::SortBranchView::__anon33a566c71102(const FPlasticSourceControlBranchPtr& Lhs, const FPlasticSourceControlBranchPtr& Rhs)
```

Лямбда AST · строки 576–594

```
575 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
577 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get()));
578 Если (Result > 0)
580   Возвращает true
582 Иначе
582   Если (Result < 0 || !SecondaryCompare)
584     Возвращает false
586   Иначе
586     Если (SecondarySortMode == EColumnSortMode::Ascending)
588       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) < 0
590     Иначе
592       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlBranch*>(Lhs.Get()), static_cast<FPlasticSourceControlBranch*>(Rhs.Get())) > 0
```

<a id="sym-154403"></a>

## SPlasticSourceControlBranchesWidget::GetSelectedBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 598 · function

```
TArray<FString> SPlasticSourceControlBranchesWidget::GetSelectedBranches()
```

AST · строки 598–608

```
600 Объявляет — TArray<FString> SelectedBranches;
602 Перебор — for (const FPlasticSourceControlBranchRef& BranchRef : BranchesListView->GetSelectedItems())
604   Вызывает SelectedBranches.Add(BranchRef->Name)
607 Возвращает SelectedBranches
```

<a id="sym-154404"></a>

## SPlasticSourceControlBranchesWidget::OnOpenContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 610 · function

```
TSharedPtr<SWidget> SPlasticSourceControlBranchesWidget::OnOpenContextMenu()
```

AST · строки 610–721

```
612 Объявляет — const TArray<FString> SelectedBranches = GetSelectedBranches();
613 Объявляет — const FString& SelectedBranch = SelectedBranches.Num() == 1 ? SelectedBranches[0] : FString();
614 Если (SelectedBranches.Num() == 0)
616   Возвращает nullptr
618 Объявляет — const bool bSingleSelection = !SelectedBranch.IsEmpty();
619 Объявляет — const bool bSingleNotCurrent = bSingleSelection && (SelectedBranch != WorkspaceSelector);
621 Объявляет — const bool bMergeXml = FPlasticSourceControlModule::Get().GetProvider().GetPlasticScmVersion() >= PlasticSourceControlVersions::MergeXml;
623 Объявляет — static const FText SelectASingleBranchTooltip(LOCTEXT("SelectASingleBranchTooltip", "Select a single branch."));
624 Объявляет — static const FText SelectADifferentBranchTooltip(LOCTEXT("SelectADifferentBranchTooltip", "Select a branch that is not the current one."));
625 Объявляет — static const FText UpdateUVCSTooltip(LOCTEXT("MergeBranchXmlTooltip", "Update Unity Version Control (PlasticSCM) to 11.0.16.7726 or later."));
627 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
628 Объявляет — static const FName MenuName = "PlasticSourceControl.BranchesContextMenu";
629 Если (!ToolMenus->IsMenuRegistered(MenuName))
631   Объявляет — UToolMenu* RegisteredMenu = ToolMenus->RegisterMenu(MenuName);
633   Вызывает RegisteredMenu->AddSection("Source Control")
637 Объявляет — FToolMenuContext Context;
638 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
640 Объявляет — FToolMenuSection& Section = *Menu->FindSection("Source Control");
642 Объявляет — const FText CreateChildBranchTooltip(FText::Format(LOCTEXT("CreateChildBranchTooltip", "Create a child branch from {0}"), FText::FromString(SelectedBranch)));
644 Объявляет — const FText& CreateChildBranchTooltipDynamic = bSingleSelection ? CreateChildBranchTooltip : SelectASingleBranchTooltip;
645 Вызывает Section.AddMenuEntry( "CreateChildBranch", LOCTEXT("CreateChildBranch", "Create child branch..."), CreateChildBranchTooltipDynamic, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnCreateBranchClicked, SelectedBranch), FCanExecuteAction::CreateLambda([bSingleSelection]() { return bSingleSelection; }) ) )
656 Объявляет — const FText SwitchToBranchTooltip(FText::Format(LOCTEXT("SwitchToBranchTooltip", "Switch the workspace to the branch {0}"), FText::FromString(SelectedBranch)));
658 Объявляет — const FText& SwitchToBranchTooltipDynamic = bSingleNotCurrent ? SwitchToBranchTooltip : bSingleSelection ? SelectADifferentBranchTooltip : SelectASingleBranchTooltip;
661 Вызывает Section.AddMenuEntry( "SwitchToBranch", LOCTEXT("SwitchToBranch", "Switch workspace to this branch"), SwitchToBranchTooltipDynamic, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnSwitchToBranchClicked, SelectedBranch), FCanExecuteAction::CreateLambda([bSingleNotCurrent]() { return bSingleNotCurrent; }) ) )
672 Вызывает Section.AddSeparator("PlasticSeparator1")
674 Объявляет — const FText MergeBranchTooltip(FText::Format(LOCTEXT("MergeBranchTooltip", "Merge this branch {0} into the current branch {1}"), FText::FromString(SelectedBranch), FText::FromString(WorkspaceSelector)));
676 Объявляет — const FText& MergeBranchTooltipDynamic = !bMergeXml ? UpdateUVCSTooltip : bSingleNotCurrent ? MergeBranchTooltip : bSingleSelection ? SelectADifferentBranchTooltip : SelectASingleBranchTooltip;
680 Вызывает Section.AddMenuEntry( "MergeBranch", LOCTEXT("MergeBranch", "Merge from this branch..."), MergeBranchTooltipDynamic, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnMergeBranchClicked, SelectedBranch), FCanExecuteAction::CreateLambda([bMergeXml, bSingleNotCurrent]() { return bMergeXml && bSingleNotCurrent; }) ) )
691 Вызывает Section.AddSeparator("PlasticSeparator2")
693 Объявляет — const FText RenameBranchTooltip(FText::Format(LOCTEXT("RenameBranchTooltip", "Rename the branch {0}"), FText::FromString(SelectedBranch)));
695 Объявляет — const FText& RenameBranchTooltipDynamic = bSingleSelection ? RenameBranchTooltip : SelectASingleBranchTooltip;
696 Вызывает Section.AddMenuEntry( "RenameBranch", LOCTEXT("RenameBranch", "Rename..."), RenameBranchTooltipDynamic, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnRenameBranchClicked, SelectedBranch), FCanExecuteAction::CreateLambda([this, bSingleSelection]() { return bSingleSelection; }) ) )
706 Объявляет — const FText DeleteBranchTooltip = bSingleSelection ? FText::Format(LOCTEXT("DeleteBranchTooltip", "Delete the branch {0}"), FText::FromString(SelectedBranch)) : LOCTEXT("DeleteBranchesTooltip", "Delete the selected branches.");
709 Вызывает Section.AddMenuEntry( "DeleteBranch", LOCTEXT("DeleteBranch", "Delete"), DeleteBranchTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnDeleteBranchesClicked, SelectedBranches), FCanExecuteAction() ) )
720 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-154405"></a>

## SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 652 · function

```
SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71202()
```

Лямбда AST · строки 652–652

```
652 Захват лямбды — [bSingleSelection]
652 Возвращает bSingleSelection
```

<a id="sym-154406"></a>

## SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 668 · function

```
SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71302()
```

Лямбда AST · строки 668–668

```
668 Захват лямбды — [bSingleNotCurrent]
668 Возвращает bSingleNotCurrent
```

<a id="sym-154407"></a>

## SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 687 · function

```
SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71402()
```

Лямбда AST · строки 687–687

```
687 Захват лямбды — [bMergeXml, bSingleNotCurrent]
687 Возвращает bMergeXml && bSingleNotCurrent
```

<a id="sym-154408"></a>

## SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 703 · function

```
SPlasticSourceControlBranchesWidget::OnOpenContextMenu::__anon33a566c71502()
```

Лямбда AST · строки 703–703

```
703 Захват лямбды — [this, bSingleSelection]
703 Возвращает bSingleSelection
```

<a id="sym-154409"></a>

## SPlasticSourceControlBranchesWidget::CreateDialogWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 724 · function

```
TSharedPtr<SWindow> SPlasticSourceControlBranchesWidget::CreateDialogWindow(FText && InTitle)
```

AST · строки 724–733

```
726 Возвращает SNew(SWindow) .Title(InTitle) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea)
```

<a id="sym-154410"></a>

## SPlasticSourceControlBranchesWidget::OpenDialogWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 735 · function

```
void SPlasticSourceControlBranchesWidget::OpenDialogWindow(TSharedPtr<SWindow> & InDialogWindowPtr)
```

AST · строки 735–741

```
737 Вызывает InDialogWindowPtr->SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnDialogClosed))
739 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
740 Вызывает FSlateApplication::Get().AddModalWindow(InDialogWindowPtr.ToSharedRef(), RootWindow)
```

<a id="sym-154411"></a>

## SPlasticSourceControlBranchesWidget::OnDialogClosed

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 743 · function

```
void SPlasticSourceControlBranchesWidget::OnDialogClosed(const TSharedRef<SWindow> & InWindow)
```

Выполняет присваивание DialogWindowPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 743–746

```
745 Записывает в DialogWindowPtr значение nullptr
```

<a id="sym-154412"></a>

## SPlasticSourceControlBranchesWidget::OnCreateBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 748 · function

```
void SPlasticSourceControlBranchesWidget::OnCreateBranchClicked(FString InParentBranchName)
```

AST · строки 748–760

```
751 Записывает в DialogWindowPtr значение CreateDialogWindow(LOCTEXT("PlasticCreateBranchTitle", "Create Branch"))
754 Вызывает DialogWindowPtr->SetContent(SNew(SPlasticSourceControlCreateBranch) .BranchesWidget(SharedThis(this)) .ParentWindow(DialogWindowPtr) .ParentBranchName(InParentBranchName))
759 Вызывает OpenDialogWindow(DialogWindowPtr)
```

<a id="sym-154413"></a>

## SPlasticSourceControlBranchesWidget::CreateBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 762 · function

```
void SPlasticSourceControlBranchesWidget::CreateBranch(const FString & InParentBranchName,const FString & InNewBranchName,const FString & InNewBranchComment,const bool bInSwitchWorkspace)
```

AST · строки 762–793

```
764 Если (!Notification.IsInProgress())
767   Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
770   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
771   Объявляет — TSharedRef<FPlasticCreateBranch, ESPMode::ThreadSafe> CreateBranchOperation = ISourceControlOperation::Create<FPlasticCreateBranch>();
772   Записывает в CreateBranchOperation->BranchName значение InParentBranchName + TEXT("/") + InNewBranchName
773   Записывает в CreateBranchOperation->Comment значение InNewBranchComment
774   Объявляет — const ECommandResult::Type Result = Provider.Execute(CreateBranchOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnCreateBranchOperationComplete, bInSwitchWorkspace));
775   Если (Result == ECommandResult::Succeeded)
778     Вызывает Notification.DisplayInProgress(CreateBranchOperation->GetInProgressString())
779     Вызывает StartRefreshStatus()
781   Иначе
784     Вызывает FNotification::DisplayFailure(CreateBranchOperation.Get())
787 Иначе
789   Объявляет — FMessageLog SourceControlLog("SourceControl");
790   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
791   Вызывает SourceControlLog.Notify()
```

<a id="sym-154414"></a>

## SPlasticSourceControlBranchesWidget::OnSwitchToBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 795 · function

```
void SPlasticSourceControlBranchesWidget::OnSwitchToBranchClicked(FString InBranchName)
```

AST · строки 795–828

```
797 Если (!Notification.IsInProgress())
800   Вызывает PackageUtils::SaveDirtyPackages()
803   Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
806   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
807   Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> SwitchToBranchOperation = ISourceControlOperation::Create<FPlasticSwitch>();
808   Записывает в SwitchToBranchOperation->BranchName значение InBranchName
809   Объявляет — const ECommandResult::Type Result = Provider.Execute(SwitchToBranchOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnSwitchToBranchOperationComplete));
810   Если (Result == ECommandResult::Succeeded)
813     Вызывает Notification.DisplayInProgress(SwitchToBranchOperation->GetInProgressString())
814     Вызывает StartRefreshStatus()
816   Иначе
819     Вызывает FNotification::DisplayFailure(SwitchToBranchOperation.Get())
822 Иначе
824   Объявляет — FMessageLog SourceControlLog("SourceControl");
825   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
826   Вызывает SourceControlLog.Notify()
```

<a id="sym-154415"></a>

## SPlasticSourceControlBranchesWidget::OnMergeBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 830 · function

```
void SPlasticSourceControlBranchesWidget::OnMergeBranchClicked(FString InBranchName)
```

AST · строки 830–872

```
832 Объявляет — const FText MergeBranchQuestion = FText::Format(LOCTEXT("MergeBranchDialog", "Merge branch {0} into the current branch {1}?"), FText::FromString(InBranchName), FText::FromString(WorkspaceSelector));
833 Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, MergeBranchQuestion , LOCTEXT("MergeBranchTitle", "Merge Branch?") );
838 Если (Choice == EAppReturnType::Yes)
840   Если (!Notification.IsInProgress())
843     Вызывает PackageUtils::SaveDirtyPackages()
846     Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
849     Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
850     Объявляет — TSharedRef<FPlasticMergeBranch, ESPMode::ThreadSafe> MergeBranchOperation = ISourceControlOperation::Create<FPlasticMergeBranch>();
851     Записывает в MergeBranchOperation->BranchName значение InBranchName
852     Объявляет — const ECommandResult::Type Result = Provider.Execute(MergeBranchOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnMergeBranchOperationComplete));
853     Если (Result == ECommandResult::Succeeded)
856       Вызывает Notification.DisplayInProgress(MergeBranchOperation->GetInProgressString())
857       Вызывает StartRefreshStatus()
859     Иначе
862       Вызывает FNotification::DisplayFailure(MergeBranchOperation.Get())
865   Иначе
867     Объявляет — FMessageLog SourceControlLog("SourceControl");
868     Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
869     Вызывает SourceControlLog.Notify()
```

<a id="sym-154416"></a>

## SPlasticSourceControlBranchesWidget::OnRenameBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 874 · function

```
void SPlasticSourceControlBranchesWidget::OnRenameBranchClicked(FString InBranchName)
```

AST · строки 874–886

```
877 Записывает в DialogWindowPtr значение CreateDialogWindow(LOCTEXT("PlasticRenameBranchTitle", "Rename Branch"))
880 Вызывает DialogWindowPtr->SetContent(SNew(SPlasticSourceControlRenameBranch) .BranchesWidget(SharedThis(this)) .ParentWindow(DialogWindowPtr) .OldBranchName(InBranchName))
885 Вызывает OpenDialogWindow(DialogWindowPtr)
```

<a id="sym-154417"></a>

## SPlasticSourceControlBranchesWidget::RenameBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 888 · function

```
void SPlasticSourceControlBranchesWidget::RenameBranch(const FString & InOldBranchName,const FString & InNewBranchName)
```

AST · строки 888–916

```
890 Если (!Notification.IsInProgress())
893   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
894   Объявляет — TSharedRef<FPlasticRenameBranch, ESPMode::ThreadSafe> RenameBranchOperation = ISourceControlOperation::Create<FPlasticRenameBranch>();
895   Записывает в RenameBranchOperation->OldName значение InOldBranchName
896   Записывает в RenameBranchOperation->NewName значение InNewBranchName
897   Объявляет — const ECommandResult::Type Result = Provider.Execute(RenameBranchOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnRenameBranchOperationComplete));
898   Если (Result == ECommandResult::Succeeded)
901     Вызывает Notification.DisplayInProgress(RenameBranchOperation->GetInProgressString())
902     Вызывает StartRefreshStatus()
904   Иначе
907     Вызывает FNotification::DisplayFailure(RenameBranchOperation.Get())
910 Иначе
912   Объявляет — FMessageLog SourceControlLog("SourceControl");
913   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
914   Вызывает SourceControlLog.Notify()
```

<a id="sym-154418"></a>

## SPlasticSourceControlBranchesWidget::OnDeleteBranchesClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 918 · function

```
void SPlasticSourceControlBranchesWidget::OnDeleteBranchesClicked(TArray<FString> InBranchNames)
```

AST · строки 918–930

```
921 Записывает в DialogWindowPtr значение CreateDialogWindow(LOCTEXT("PlasticDeleteBranchesTitle", "Delete Branches"))
924 Вызывает DialogWindowPtr->SetContent(SNew(SPlasticSourceControlDeleteBranches) .BranchesWidget(SharedThis(this)) .ParentWindow(DialogWindowPtr) .BranchNames(InBranchNames))
929 Вызывает OpenDialogWindow(DialogWindowPtr)
```

<a id="sym-154419"></a>

## SPlasticSourceControlBranchesWidget::DeleteBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 932 · function

```
void SPlasticSourceControlBranchesWidget::DeleteBranches(const TArray<FString> & InBranchNames)
```

AST · строки 932–959

```
934 Если (!Notification.IsInProgress())
937   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
938   Объявляет — TSharedRef<FPlasticDeleteBranches, ESPMode::ThreadSafe> DeleteBranchesOperation = ISourceControlOperation::Create<FPlasticDeleteBranches>();
939   Записывает в DeleteBranchesOperation->BranchNames значение InBranchNames
940   Объявляет — const ECommandResult::Type Result = Provider.Execute(DeleteBranchesOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnDeleteBranchesOperationComplete));
941   Если (Result == ECommandResult::Succeeded)
944     Вызывает Notification.DisplayInProgress(DeleteBranchesOperation->GetInProgressString())
945     Вызывает StartRefreshStatus()
947   Иначе
950     Вызывает FNotification::DisplayFailure(DeleteBranchesOperation.Get())
953 Иначе
955   Объявляет — FMessageLog SourceControlLog("SourceControl");
956   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
957   Вызывает SourceControlLog.Notify()
```

<a id="sym-154420"></a>

## SPlasticSourceControlBranchesWidget::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 961 · function

```
void SPlasticSourceControlBranchesWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 961–987

```
963 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
965   Завершает вызов без значения
971 Если (ISourceControlModule::Get().IsEnabled() && !bSourceControlAvailable && ISourceControlModule::Get().GetProvider().IsAvailable())
973   Записывает в bSourceControlAvailable значение true
974   Записывает в bShouldRefresh значение true
977 Если (bShouldRefresh)
979   Вызывает RequestBranchesRefresh()
980   Записывает в bShouldRefresh значение false
983 Если (bIsRefreshing)
985   Вызывает TickRefreshStatus(InDeltaTime)
```

<a id="sym-154421"></a>

## SPlasticSourceControlBranchesWidget::IsBranchNameValid

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 989 · function

```
bool SPlasticSourceControlBranchesWidget::IsBranchNameValid(const FString & InBranchName)
```

AST · строки 989–1006

```
994 Объявляет — static const FString BranchNameInvalidChars(TEXT("@#/:\"?'\n\r\t"));
996 Перебор — for (TCHAR Char : InBranchName)
998   Объявляет — int32 Index;
999   Если (BranchNameInvalidChars.FindChar(Char, Index))
1001     Возвращает false
1005 Возвращает true
```

<a id="sym-154422"></a>

## SPlasticSourceControlBranchesWidget::StartRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1008 · function

```
void SPlasticSourceControlBranchesWidget::StartRefreshStatus()
```

AST · строки 1008–1015

```
1010 Если (!bIsRefreshing)
1012   Записывает в bIsRefreshing значение true
1013   Записывает в RefreshStatusStartSecs значение FPlatformTime::Seconds()
```

<a id="sym-154423"></a>

## SPlasticSourceControlBranchesWidget::TickRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1017 · function

```
void SPlasticSourceControlBranchesWidget::TickRefreshStatus(double InDeltaTime)
```

AST · строки 1017–1021

```
1019 Объявляет — const int32 RefreshStatusTimeElapsed = static_cast<int32>(FPlatformTime::Seconds() - RefreshStatusStartSecs);
1020 Записывает в RefreshStatus значение FText::Format(LOCTEXT("PlasticSourceControl_RefreshBranches", "Refreshing branches... ({0} s)"), FText::AsNumber(RefreshStatusTimeElapsed))
```

<a id="sym-154424"></a>

## SPlasticSourceControlBranchesWidget::EndRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1023 · function

```
void SPlasticSourceControlBranchesWidget::EndRefreshStatus()
```

AST · строки 1023–1027

```
1025 Записывает в bIsRefreshing значение false
1026 Записывает в RefreshStatus значение FText::GetEmpty()
```

<a id="sym-154425"></a>

## SPlasticSourceControlBranchesWidget::RequestBranchesRefresh

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1029 · function

```
void SPlasticSourceControlBranchesWidget::RequestBranchesRefresh()
```

AST · строки 1029–1046

```
1031 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
1033   Завершает вызов без значения
1036 Вызывает StartRefreshStatus()
1038 Объявляет — TSharedRef<FPlasticGetBranches, ESPMode::ThreadSafe> GetBranchesOperation = ISourceControlOperation::Create<FPlasticGetBranches>();
1039 Если (FromDateInDays > -1)
1041   Записывает в GetBranchesOperation->FromDate значение FDateTime::Now() - FTimespan::FromDays(FromDateInDays)
1044 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1045 Вызывает Provider.Execute(GetBranchesOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlBranchesWidget::OnGetBranchesOperationComplete))
```

<a id="sym-154426"></a>

## SPlasticSourceControlBranchesWidget::OnGetBranchesOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1048 · function

```
void SPlasticSourceControlBranchesWidget::OnGetBranchesOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1048–1059

```
1050 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlBranchesWidget::OnGetBranchesOperationComplete)
1052 Объявляет — TSharedRef<FPlasticGetBranches, ESPMode::ThreadSafe> OperationGetBranches = StaticCastSharedRef<FPlasticGetBranches>(InOperation);
1053 Записывает в SourceControlBranches значение MoveTemp(OperationGetBranches->Branches)
1055 Записывает в WorkspaceSelector значение FPlasticSourceControlModule::Get().GetProvider().GetWorkspaceSelector()
1057 Вызывает EndRefreshStatus()
1058 Вызывает OnRefreshUI()
```

<a id="sym-154427"></a>

## SPlasticSourceControlBranchesWidget::OnCreateBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1061 · function

```
void SPlasticSourceControlBranchesWidget::OnCreateBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,const bool bInSwitchWorkspace)
```

AST · строки 1061–1086

```
1063 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlBranchesWidget::OnCreateBranchOperationComplete)
1065 Вызывает Notification.RemoveInProgress()
1067 Вызывает FNotification::DisplayResult(InOperation, InResult)
1069 Если (InResult == ECommandResult::Succeeded)
1071   Если (bInSwitchWorkspace)
1073     Объявляет — TSharedRef<FPlasticCreateBranch, ESPMode::ThreadSafe> CreateBranchOperation = StaticCastSharedRef<FPlasticCreateBranch>(InOperation);
1074     Вызывает OnSwitchToBranchClicked(CreateBranchOperation->BranchName)
1076   Иначе
1079     Записывает в bShouldRefresh значение true
1082 Иначе
1084   Вызывает EndRefreshStatus()
```

<a id="sym-154428"></a>

## SPlasticSourceControlBranchesWidget::OnSwitchToBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1088 · function

```
void SPlasticSourceControlBranchesWidget::OnSwitchToBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1088–1102

```
1090 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlBranchesWidget::OnSwitchToBranchOperationComplete)
1093 Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> SwitchToBranchOperation = StaticCastSharedRef<FPlasticSwitch>(InOperation);
1094 Вызывает PackageUtils::ReloadPackages(SwitchToBranchOperation->UpdatedFiles)
1097 Записывает в bShouldRefresh значение true
1099 Вызывает Notification.RemoveInProgress()
1101 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154429"></a>

## SPlasticSourceControlBranchesWidget::OnMergeBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1104 · function

```
void SPlasticSourceControlBranchesWidget::OnMergeBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1104–1117

```
1106 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlBranchesWidget::OnMergeBranchOperationComplete)
1109 Объявляет — TSharedRef<FPlasticMergeBranch, ESPMode::ThreadSafe> MergeBranchOperation = StaticCastSharedRef<FPlasticMergeBranch>(InOperation);
1110 Вызывает PackageUtils::ReloadPackages(MergeBranchOperation->UpdatedFiles)
1112 Вызывает Notification.RemoveInProgress()
1114 Вызывает FNotification::DisplayResult(InOperation, InResult)
1116 Вызывает EndRefreshStatus()
```

<a id="sym-154430"></a>

## SPlasticSourceControlBranchesWidget::OnRenameBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1119 · function

```
void SPlasticSourceControlBranchesWidget::OnRenameBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1119–1127

```
1122 Записывает в bShouldRefresh значение true
1124 Вызывает Notification.RemoveInProgress()
1126 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154431"></a>

## SPlasticSourceControlBranchesWidget::OnDeleteBranchesOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1129 · function

```
void SPlasticSourceControlBranchesWidget::OnDeleteBranchesOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1129–1137

```
1132 Записывает в bShouldRefresh значение true
1134 Вызывает Notification.RemoveInProgress()
1136 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154432"></a>

## SPlasticSourceControlBranchesWidget::OnSourceControlProviderChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1139 · function

```
void SPlasticSourceControlBranchesWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 1139–1152

```
1141 Записывает в bSourceControlAvailable значение NewProvider.IsAvailable()
1142 Записывает в bShouldRefresh значение true
1144 Если (&NewProvider != &OldProvider)
1146   Вызывает BranchRows.Reset()
1147   Если (GetListView())
1149     Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154433"></a>

## SPlasticSourceControlBranchesWidget::SwitchToBranchWithConfirmation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1154 · function

```
void SPlasticSourceControlBranchesWidget::SwitchToBranchWithConfirmation(const FString & InSelectedBranch)
```

AST · строки 1154–1166

```
1156 Объявляет — const FText SwitchToBranchQuestion = FText::Format(LOCTEXT("SwitchToBranchDialog", "Switch workspace to branch {0}?"), FText::FromString(InSelectedBranch));
1157 Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, SwitchToBranchQuestion , LOCTEXT("SwitchToBranchTitle", "Switch Branch?") );
1162 Если (Choice == EAppReturnType::Yes)
1164   Вызывает OnSwitchToBranchClicked(InSelectedBranch)
```

<a id="sym-154434"></a>

## SPlasticSourceControlBranchesWidget::HandleSourceControlStateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1168 · function

```
void SPlasticSourceControlBranchesWidget::HandleSourceControlStateChanged()
```

AST · строки 1168–1174

```
1170 Если (WorkspaceSelector != FPlasticSourceControlModule::Get().GetProvider().GetWorkspaceSelector())
1172   Записывает в bShouldRefresh значение true
```

<a id="sym-154435"></a>

## SPlasticSourceControlBranchesWidget::OnItemDoubleClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1176 · function

```
void SPlasticSourceControlBranchesWidget::OnItemDoubleClicked(FPlasticSourceControlBranchRef InBranch)
```

AST · строки 1176–1183

```
1179 Если (InBranch->Name != WorkspaceSelector)
1181   Вызывает SwitchToBranchWithConfirmation(InBranch->Name)
```

<a id="sym-154436"></a>

## SPlasticSourceControlBranchesWidget::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.cpp, строка 1185 · function

```
FReply SPlasticSourceControlBranchesWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1185–1226

```
1187 Если (InKeyEvent.GetKey() == EKeys::F5)
1190   Записывает в bShouldRefresh значение true
1191   Возвращает FReply::Handled()
1193 Иначе
1193   Если (InKeyEvent.GetKey() == EKeys::Enter)
1196     Объявляет — const TArray<FString> SelectedBranches = GetSelectedBranches();
1197     Если (SelectedBranches.Num() == 1 && SelectedBranches[0] != WorkspaceSelector)
1199       Вызывает SwitchToBranchWithConfirmation(SelectedBranches[0])
1201     Возвращает FReply::Handled()
1203   Иначе
1203     Если (InKeyEvent.GetKey() == EKeys::F2)
1206       Объявляет — const TArray<FString> SelectedBranches = GetSelectedBranches();
1207       Если (SelectedBranches.Num() == 1)
1209         Объявляет — const FString& SelectedBranch = SelectedBranches[0];
1210         Вызывает OnRenameBranchClicked(SelectedBranch)
1212       Возвращает FReply::Handled()
1214     Иначе
1214       Если ((InKeyEvent.GetKey() == EKeys::Delete) || (InKeyEvent.GetKey() == EKeys::BackSpace))
1217         Объявляет — const TArray<FString> SelectedBranches = GetSelectedBranches();
1218         Если (SelectedBranches.Num() > 0)
1220           Вызывает OnDeleteBranchesClicked(SelectedBranches)
1222         Возвращает FReply::Handled()
1225 Возвращает FReply::Unhandled()
```

<a id="sym-154437"></a>

## SPlasticSourceControlBranchesWidget::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 25 · function

```
SPlasticSourceControlBranchesWidget::SLATE_BEGIN_ARGS(SPlasticSourceControlBranchesWidget)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-154438"></a>

## SPlasticSourceControlBranchesWidget::SLATE_END_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 26 · prototype

```
SPlasticSourceControlBranchesWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-154439"></a>

## SPlasticSourceControlBranchesWidget::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 30 · prototype

```
void SPlasticSourceControlBranchesWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0155.md#sym-154420)

<a id="sym-154440"></a>

## SPlasticSourceControlBranchesWidget::IsBranchNameValid

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 32 · prototype

```
bool SPlasticSourceControlBranchesWidget::IsBranchNameValid(const FString & InBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154421)

<a id="sym-154441"></a>

## SPlasticSourceControlBranchesWidget::CreateBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 34 · prototype

```
void SPlasticSourceControlBranchesWidget::CreateBranch(const FString & InParentBranchName,const FString & InNewBranchName,const FString & InNewBranchComment,const bool bInSwitchWorkspace)
```

[Разбор связанной реализации](symbols-0155.md#sym-154413)

<a id="sym-154442"></a>

## SPlasticSourceControlBranchesWidget::RenameBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 35 · prototype

```
void SPlasticSourceControlBranchesWidget::RenameBranch(const FString & InOldBranchName,const FString & InNewBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154417)

<a id="sym-154443"></a>

## SPlasticSourceControlBranchesWidget::DeleteBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 36 · prototype

```
void SPlasticSourceControlBranchesWidget::DeleteBranches(const TArray<FString> & InBranchNames)
```

[Разбор связанной реализации](symbols-0155.md#sym-154419)

<a id="sym-154444"></a>

## SPlasticSourceControlBranchesWidget::CreateToolBar

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 39 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlBranchesWidget::CreateToolBar()
```

[Разбор связанной реализации](symbols-0155.md#sym-154379)

<a id="sym-154445"></a>

## SPlasticSourceControlBranchesWidget::CreateContentPanel

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 40 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlBranchesWidget::CreateContentPanel()
```

[Разбор связанной реализации](symbols-0155.md#sym-154381)

<a id="sym-154446"></a>

## SPlasticSourceControlBranchesWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 42 · prototype

```
TSharedRef<ITableRow> SPlasticSourceControlBranchesWidget::OnGenerateRow(FPlasticSourceControlBranchRef InBranch,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0155.md#sym-154383)

<a id="sym-154447"></a>

## SPlasticSourceControlBranchesWidget::OnHiddenColumnsListChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 43 · prototype

```
void SPlasticSourceControlBranchesWidget::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0155.md#sym-154385)

<a id="sym-154448"></a>

## SPlasticSourceControlBranchesWidget::OnSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 45 · prototype

```
void SPlasticSourceControlBranchesWidget::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0155.md#sym-154386)

<a id="sym-154449"></a>

## SPlasticSourceControlBranchesWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 46 · prototype

```
void SPlasticSourceControlBranchesWidget::PopulateItemSearchStrings(const FPlasticSourceControlBranch & InItem,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0155.md#sym-154387)

<a id="sym-154450"></a>

## SPlasticSourceControlBranchesWidget::BuildFromDateDropDownMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 48 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlBranchesWidget::BuildFromDateDropDownMenu()
```

[Разбор связанной реализации](symbols-0155.md#sym-154389)

<a id="sym-154451"></a>

## SPlasticSourceControlBranchesWidget::OnFromDateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 49 · prototype

```
void SPlasticSourceControlBranchesWidget::OnFromDateChanged(int32 InFromDateInDays)
```

[Разбор связанной реализации](symbols-0155.md#sym-154388)

<a id="sym-154452"></a>

## SPlasticSourceControlBranchesWidget::OnRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 51 · prototype

```
void SPlasticSourceControlBranchesWidget::OnRefreshUI()
```

[Разбор связанной реализации](symbols-0155.md#sym-154390)

<a id="sym-154453"></a>

## SPlasticSourceControlBranchesWidget::GetColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 53 · prototype

```
EColumnSortPriority::Type SPlasticSourceControlBranchesWidget::GetColumnSortPriority(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154391)

<a id="sym-154454"></a>

## SPlasticSourceControlBranchesWidget::GetColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 54 · prototype

```
EColumnSortMode::Type SPlasticSourceControlBranchesWidget::GetColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154392)

<a id="sym-154455"></a>

## SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 55 · prototype

```
void SPlasticSourceControlBranchesWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0155.md#sym-154393)

<a id="sym-154456"></a>

## SPlasticSourceControlBranchesWidget::SortBranchView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 57 · prototype

```
void SPlasticSourceControlBranchesWidget::SortBranchView()
```

[Разбор связанной реализации](symbols-0155.md#sym-154394)

<a id="sym-154457"></a>

## SPlasticSourceControlBranchesWidget::GetSelectedBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 59 · prototype

```
TArray<FString> SPlasticSourceControlBranchesWidget::GetSelectedBranches()
```

[Разбор связанной реализации](symbols-0155.md#sym-154403)

<a id="sym-154458"></a>

## SPlasticSourceControlBranchesWidget::OnOpenContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 61 · prototype

```
TSharedPtr<SWidget> SPlasticSourceControlBranchesWidget::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-0155.md#sym-154404)

<a id="sym-154459"></a>

## SPlasticSourceControlBranchesWidget::CreateDialogWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 63 · prototype

```
TSharedPtr<SWindow> SPlasticSourceControlBranchesWidget::CreateDialogWindow(FText && InTitle)
```

[Разбор связанной реализации](symbols-0155.md#sym-154409)

<a id="sym-154460"></a>

## SPlasticSourceControlBranchesWidget::OpenDialogWindow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 64 · prototype

```
void SPlasticSourceControlBranchesWidget::OpenDialogWindow(TSharedPtr<SWindow> & InDialogWindowPtr)
```

[Разбор связанной реализации](symbols-0155.md#sym-154410)

<a id="sym-154461"></a>

## SPlasticSourceControlBranchesWidget::OnDialogClosed

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 65 · prototype

```
void SPlasticSourceControlBranchesWidget::OnDialogClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0155.md#sym-154411)

<a id="sym-154462"></a>

## SPlasticSourceControlBranchesWidget::OnCreateBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 67 · prototype

```
void SPlasticSourceControlBranchesWidget::OnCreateBranchClicked(FString InParentBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154412)

<a id="sym-154463"></a>

## SPlasticSourceControlBranchesWidget::OnSwitchToBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 68 · prototype

```
void SPlasticSourceControlBranchesWidget::OnSwitchToBranchClicked(FString InBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154414)

<a id="sym-154464"></a>

## SPlasticSourceControlBranchesWidget::OnMergeBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 69 · prototype

```
void SPlasticSourceControlBranchesWidget::OnMergeBranchClicked(FString InBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154415)

<a id="sym-154465"></a>

## SPlasticSourceControlBranchesWidget::OnRenameBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 70 · prototype

```
void SPlasticSourceControlBranchesWidget::OnRenameBranchClicked(FString InBranchName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154416)

<a id="sym-154466"></a>

## SPlasticSourceControlBranchesWidget::OnDeleteBranchesClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 71 · prototype

```
void SPlasticSourceControlBranchesWidget::OnDeleteBranchesClicked(TArray<FString> InBranchNames)
```

[Разбор связанной реализации](symbols-0155.md#sym-154418)

<a id="sym-154467"></a>

## SPlasticSourceControlBranchesWidget::StartRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 73 · prototype

```
void SPlasticSourceControlBranchesWidget::StartRefreshStatus()
```

[Разбор связанной реализации](symbols-0155.md#sym-154422)

<a id="sym-154468"></a>

## SPlasticSourceControlBranchesWidget::TickRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 74 · prototype

```
void SPlasticSourceControlBranchesWidget::TickRefreshStatus(double InDeltaTime)
```

[Разбор связанной реализации](symbols-0155.md#sym-154423)

<a id="sym-154469"></a>

## SPlasticSourceControlBranchesWidget::EndRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 75 · prototype

```
void SPlasticSourceControlBranchesWidget::EndRefreshStatus()
```

[Разбор связанной реализации](symbols-0155.md#sym-154424)

<a id="sym-154470"></a>

## SPlasticSourceControlBranchesWidget::RequestBranchesRefresh

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 77 · prototype

```
void SPlasticSourceControlBranchesWidget::RequestBranchesRefresh()
```

[Разбор связанной реализации](symbols-0155.md#sym-154425)

<a id="sym-154471"></a>

## SPlasticSourceControlBranchesWidget::OnGetBranchesOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 80 · prototype

```
void SPlasticSourceControlBranchesWidget::OnGetBranchesOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154426)

Комментарий исходника

```
Source control callbacks
```

<a id="sym-154472"></a>

## SPlasticSourceControlBranchesWidget::OnCreateBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 81 · prototype

```
void SPlasticSourceControlBranchesWidget::OnCreateBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,const bool bInSwitchWorkspace)
```

[Разбор связанной реализации](symbols-0155.md#sym-154427)

<a id="sym-154473"></a>

## SPlasticSourceControlBranchesWidget::OnSwitchToBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 82 · prototype

```
void SPlasticSourceControlBranchesWidget::OnSwitchToBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154428)

<a id="sym-154474"></a>

## SPlasticSourceControlBranchesWidget::OnMergeBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 83 · prototype

```
void SPlasticSourceControlBranchesWidget::OnMergeBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154429)

<a id="sym-154475"></a>

## SPlasticSourceControlBranchesWidget::OnRenameBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 84 · prototype

```
void SPlasticSourceControlBranchesWidget::OnRenameBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154430)

<a id="sym-154476"></a>

## SPlasticSourceControlBranchesWidget::OnDeleteBranchesOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 85 · prototype

```
void SPlasticSourceControlBranchesWidget::OnDeleteBranchesOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154431)

<a id="sym-154477"></a>

## SPlasticSourceControlBranchesWidget::OnSourceControlProviderChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 86 · prototype

```
void SPlasticSourceControlBranchesWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0155.md#sym-154432)

<a id="sym-154478"></a>

## SPlasticSourceControlBranchesWidget::HandleSourceControlStateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 89 · prototype

```
void SPlasticSourceControlBranchesWidget::HandleSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-0155.md#sym-154434)

Комментарий исходника

```
Delegate handler for when source control state changes
```

<a id="sym-154479"></a>

## SPlasticSourceControlBranchesWidget::GetListView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 91 · function

```
SListView<FPlasticSourceControlBranchRef> * SPlasticSourceControlBranchesWidget::GetListView() const
```

Возвращает результат BranchesListView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает BranchesListView.Get()
```

<a id="sym-154480"></a>

## SPlasticSourceControlBranchesWidget::SwitchToBranchWithConfirmation

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 96 · prototype

```
void SPlasticSourceControlBranchesWidget::SwitchToBranchWithConfirmation(const FString & InSelectedBranch)
```

[Разбор связанной реализации](symbols-0155.md#sym-154433)

<a id="sym-154481"></a>

## SPlasticSourceControlBranchesWidget::OnItemDoubleClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 99 · prototype

```
void SPlasticSourceControlBranchesWidget::OnItemDoubleClicked(FPlasticSourceControlBranchRef InBranch)
```

[Разбор связанной реализации](symbols-0155.md#sym-154435)

Комментарий исходника

```
Double click to switch to the branch
```

<a id="sym-154482"></a>

## SPlasticSourceControlBranchesWidget::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlBranchesWidget.h, строка 102 · prototype

```
FReply SPlasticSourceControlBranchesWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0155.md#sym-154436)

Комментарий исходника

```
Interpret F5, Enter and Delete keys
```

<a id="sym-154483"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Icon::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 17 · function

```
FName PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()
```

Возвращает результат TEXT с аргументами "Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–17

```
17 Возвращает TEXT("Icon")
```

<a id="sym-154484"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Icon::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 18 · function

```
FText PlasticSourceControlChangesetFilesListViewColumn::Icon::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Icon_Column", "Revision Control Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает LOCTEXT("Icon_Column", "Revision Control Status")
```

<a id="sym-154485"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Icon::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 19 · function

```
FText PlasticSourceControlChangesetFilesListViewColumn::Icon::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Icon_Column_Tooltip", "Icon displaying the type of change". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–19

```
19 Возвращает LOCTEXT("Icon_Column_Tooltip", "Icon displaying the type of change")
```

<a id="sym-154486"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Name::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 21 · function

```
FName PlasticSourceControlChangesetFilesListViewColumn::Name::Id()
```

Возвращает результат TEXT с аргументами "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–21

```
21 Возвращает TEXT("Name")
```

<a id="sym-154487"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Name::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 22 · function

```
FText PlasticSourceControlChangesetFilesListViewColumn::Name::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Name_Column", "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает LOCTEXT("Name_Column", "Name")
```

<a id="sym-154488"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Name::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 23 · function

```
FText PlasticSourceControlChangesetFilesListViewColumn::Name::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Name_Column_Tooltip", "Name of the file". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает LOCTEXT("Name_Column_Tooltip", "Name of the file")
```

<a id="sym-154489"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Path::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 25 · function

```
FName PlasticSourceControlChangesetFilesListViewColumn::Path::Id()
```

Возвращает результат TEXT с аргументами "Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–25

```
25 Возвращает TEXT("Path")
```

<a id="sym-154490"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Path::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 26 · function

```
FText PlasticSourceControlChangesetFilesListViewColumn::Path::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Path_Column", "Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает LOCTEXT("Path_Column", "Path")
```

<a id="sym-154491"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Path::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 27 · function

```
FText PlasticSourceControlChangesetFilesListViewColumn::Path::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Path_Column_Tooltip", "Path of the file relative to the workspace". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–27

```
27 Возвращает LOCTEXT("Path_Column_Tooltip", "Path of the file relative to the workspace")
```

<a id="sym-154492"></a>

## SPlasticSourceControlChangesetFileRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 29 · function

```
void SPlasticSourceControlChangesetFileRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 29–37

```
31 Записывает в FileToVisualize значение InArgs._FileToVisualize.Get()
32 Записывает в HighlightText значение InArgs._HighlightText
34 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .ShowSelection(true);
36 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-154493"></a>

## GetSCCFileWidget

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 39 · function

```
TSharedRef<SWidget> GetSCCFileWidget(FPlasticSourceControlState * InFileState)
```

AST · строки 39–67

```
41 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush("ContentBrowser.ColumnViewAssetIcon");
44 Объявляет — const float ICON_SCALING_FACTOR = 0.7f;
45 Объявляет — const float IconOverlaySize = static_cast<float>(IconBrush->ImageSize.X * ICON_SCALING_FACTOR);
47 Возвращает SNew(SOverlay) // The actual icon +SOverlay::Slot() [ SNew(SImage) .Image(IconBrush) ] // Source control state +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SBox) .WidthOverride(IconOverlaySize) .HeightOverride(IconOverlaySize) [ SNew(SLayeredImage, InFileState->GetIcon()) .ToolTipText(InFileState->GetDisplayTooltip()) ] ]
```

<a id="sym-154494"></a>

## SPlasticSourceControlChangesetFileRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.cpp, строка 70 · function

```
TSharedRef<SWidget> SPlasticSourceControlChangesetFileRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 70–100

```
72 Если (InColumnId == PlasticSourceControlChangesetFilesListViewColumn::Icon::Id())
74   Возвращает SNew(SBox) .WidthOverride(16.f) // Small Icons are usually 16x16 .ToolTipText(FileToVisualize->ToText()) .HAlign(HAlign_Center) [ GetSCCFileWidget(FileToVisualize) ]
82 Иначе
82   Если (InColumnId == PlasticSourceControlChangesetFilesListViewColumn::Name::Id())
84     Возвращает SNew(STextBlock) .Text(FText::FromString(FPaths::GetBaseFilename(FileToVisualize->LocalFilename, true))) // Just the name without its path or extension .ToolTipText(FText::FromString(FPaths::GetCleanFilename(FileToVisualize->LocalFilename))) // Name with extension .HighlightText(HighlightText)
89   Иначе
89     Если (InColumnId == PlasticSourceControlChangesetFilesListViewColumn::Path::Id())
91       Возвращает SNew(STextBlock) .Text(FText::FromString(FPaths::GetBaseFilename(FileToVisualize->LocalFilename, false))) // Relative Path without the extension .ToolTipText(FText::FromString(FileToVisualize->LocalFilename)) .HighlightText(HighlightText)
96     Иначе
98       Возвращает SNullWidget::NullWidget
```

<a id="sym-154495"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Icon::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 23 · prototype

```
FName PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154483)

<a id="sym-154496"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Icon::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 24 · prototype

```
FText PlasticSourceControlChangesetFilesListViewColumn::Icon::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154484)

<a id="sym-154497"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Icon::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 25 · prototype

```
FText PlasticSourceControlChangesetFilesListViewColumn::Icon::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154485)

<a id="sym-154498"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Name::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 31 · prototype

```
FName PlasticSourceControlChangesetFilesListViewColumn::Name::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154486)

<a id="sym-154499"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Name::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 32 · prototype

```
FText PlasticSourceControlChangesetFilesListViewColumn::Name::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154487)

<a id="sym-154500"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Name::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 33 · prototype

```
FText PlasticSourceControlChangesetFilesListViewColumn::Name::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154488)

<a id="sym-154501"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Path::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 39 · prototype

```
FName PlasticSourceControlChangesetFilesListViewColumn::Path::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154489)

<a id="sym-154502"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Path::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 40 · prototype

```
FText PlasticSourceControlChangesetFilesListViewColumn::Path::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154490)

<a id="sym-154503"></a>

## PlasticSourceControlChangesetFilesListViewColumn::Path::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 41 · prototype

```
FText PlasticSourceControlChangesetFilesListViewColumn::Path::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154491)

<a id="sym-154504"></a>

## SPlasticSourceControlChangesetFileRow::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 49 · function

```
SPlasticSourceControlChangesetFileRow::SLATE_BEGIN_ARGS(SPlasticSourceControlChangesetFileRow)
```

AST · строки 49–53

```
50 Инициализирует — : _FileToVisualize(nullptr) , _HighlightText()
52 Пустое тело функции.
```

<a id="sym-154505"></a>

## SPlasticSourceControlChangesetFileRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 65 · prototype

```
void SPlasticSourceControlChangesetFileRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-0155.md#sym-154492)

Комментарий исходника

```
Construct a row child widgets of the ListView.

@param InArgs Parameters including the File to visualize in this row.
@param InOwner The owning ListView.
```

<a id="sym-154506"></a>

## SPlasticSourceControlChangesetFileRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetFileRow.h, строка 68 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlChangesetFileRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0155.md#sym-154494)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-154507"></a>

## PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 14 · function

```
FName PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id()
```

Возвращает результат TEXT с аргументами "ChangesetId". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–14

```
14 Возвращает TEXT("ChangesetId")
```

<a id="sym-154508"></a>

## PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 15 · function

```
FText PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "ChangesetId_Column", "Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15–15

```
15 Возвращает LOCTEXT("ChangesetId_Column", "Name")
```

<a id="sym-154509"></a>

## PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 16 · function

```
FText PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "ChangesetId_Column_Tooltip", "Id of the changeset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–16

```
16 Возвращает LOCTEXT("ChangesetId_Column_Tooltip", "Id of the changeset")
```

<a id="sym-154510"></a>

## PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 18 · function

```
FName PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id()
```

Возвращает результат TEXT с аргументами "CreatedBy". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает TEXT("CreatedBy")
```

<a id="sym-154511"></a>

## PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 19 · function

```
FText PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "CreatedBy_Column", "Created by". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–19

```
19 Возвращает LOCTEXT("CreatedBy_Column", "Created by")
```

<a id="sym-154512"></a>

## PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 20 · function

```
FText PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "CreatedBy_Column_Tooltip", "Creator of the changeset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–20

```
20 Возвращает LOCTEXT("CreatedBy_Column_Tooltip", "Creator of the changeset")
```

<a id="sym-154513"></a>

## PlasticSourceControlChangesetsListViewColumn::Date::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 22 · function

```
FName PlasticSourceControlChangesetsListViewColumn::Date::Id()
```

Возвращает результат TEXT с аргументами "Date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает TEXT("Date")
```

<a id="sym-154514"></a>

## PlasticSourceControlChangesetsListViewColumn::Date::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 23 · function

```
FText PlasticSourceControlChangesetsListViewColumn::Date::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Date_Column", "Creation date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает LOCTEXT("Date_Column", "Creation date")
```

<a id="sym-154515"></a>

## PlasticSourceControlChangesetsListViewColumn::Date::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 24 · function

```
FText PlasticSourceControlChangesetsListViewColumn::Date::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Date_Column_Tooltip", "Date of creation of the changeset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–24

```
24 Возвращает LOCTEXT("Date_Column_Tooltip", "Date of creation of the changeset")
```

<a id="sym-154516"></a>

## PlasticSourceControlChangesetsListViewColumn::Comment::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 26 · function

```
FName PlasticSourceControlChangesetsListViewColumn::Comment::Id()
```

Возвращает результат TEXT с аргументами "Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает TEXT("Comment")
```

<a id="sym-154517"></a>

## PlasticSourceControlChangesetsListViewColumn::Comment::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 27 · function

```
FText PlasticSourceControlChangesetsListViewColumn::Comment::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Comment_Column", "Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–27

```
27 Возвращает LOCTEXT("Comment_Column", "Comment")
```

<a id="sym-154518"></a>

## PlasticSourceControlChangesetsListViewColumn::Comment::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 28 · function

```
FText PlasticSourceControlChangesetsListViewColumn::Comment::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Comment_Column_Tooltip", "Comment describing the changeset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает LOCTEXT("Comment_Column_Tooltip", "Comment describing the changeset")
```

<a id="sym-154519"></a>

## PlasticSourceControlChangesetsListViewColumn::Branch::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 30 · function

```
FName PlasticSourceControlChangesetsListViewColumn::Branch::Id()
```

Возвращает результат TEXT с аргументами "Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает TEXT("Branch")
```

<a id="sym-154520"></a>

## PlasticSourceControlChangesetsListViewColumn::Branch::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 31 · function

```
FText PlasticSourceControlChangesetsListViewColumn::Branch::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Branch_Column", "Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–31

```
31 Возвращает LOCTEXT("Branch_Column", "Branch")
```

<a id="sym-154521"></a>

## PlasticSourceControlChangesetsListViewColumn::Branch::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 32 · function

```
FText PlasticSourceControlChangesetsListViewColumn::Branch::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Branch_Column_Tooltip", "Branch where the changeset was created". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает LOCTEXT("Branch_Column_Tooltip", "Branch where the changeset was created")
```

<a id="sym-154522"></a>

## SPlasticSourceControlChangesetRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 34 · function

```
void SPlasticSourceControlChangesetRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 34–43

```
36 Записывает в ChangesetToVisualize значение InArgs._ChangesetToVisualize.Get()
37 Записывает в bIsCurrentChangeset значение InArgs._bIsCurrentChangeset
38 Записывает в HighlightText значение InArgs._HighlightText
40 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .ShowSelection(true);
42 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-154523"></a>

## SPlasticSourceControlChangesetRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.cpp, строка 45 · function

```
TSharedRef<SWidget> SPlasticSourceControlChangesetRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 45–103

```
47 Объявляет — const FSlateFontInfo FontInfo = bIsCurrentChangeset ? FAppStyle::GetFontStyle("BoldFont") : FAppStyle::GetFontStyle("NormalFont");
49 Если (InColumnId == PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id())
51   Возвращает SNew(STextBlock) .Text(FText::AsNumber(ChangesetToVisualize->ChangesetId)) .ToolTipText(FText::AsNumber(ChangesetToVisualize->ChangesetId)) .Margin(FMargin(6.f, 1.f)) .Font(FontInfo) .HighlightText(HighlightText)
58 Иначе
58   Если (InColumnId == PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id())
60     Возвращает SNew(STextBlock) .Text(FText::FromString(PlasticSourceControlUtils::UserNameToDisplayName(ChangesetToVisualize->CreatedBy))) .ToolTipText(FText::FromString(ChangesetToVisualize->CreatedBy)) .Margin(FMargin(6.f, 1.f)) .Font(FontInfo) .HighlightText(HighlightText)
67   Иначе
67     Если (InColumnId == PlasticSourceControlChangesetsListViewColumn::Date::Id())
69       Возвращает SNew(STextBlock) .Text(FText::AsDateTime(ChangesetToVisualize->Date)) .ToolTipText(FText::AsDateTime(ChangesetToVisualize->Date)) .Margin(FMargin(6.f, 1.f)) .Font(FontInfo)
75     Иначе
75       Если (InColumnId == PlasticSourceControlChangesetsListViewColumn::Comment::Id())
78         Объявляет — FString CommentOnOneLine = ChangesetToVisualize->Comment;
79         Вызывает CommentOnOneLine.ReplaceCharInline(TEXT('\n'), TEXT(' '), ESearchCase::CaseSensitive)
81         Возвращает SNew(STextBlock) .Text(FText::FromString(MoveTemp(CommentOnOneLine))) .ToolTipText(FText::FromString(ChangesetToVisualize->Comment)) .Margin(FMargin(6.f, 1.f)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(FontInfo) .HighlightText(HighlightText)
89       Иначе
89         Если (InColumnId == PlasticSourceControlChangesetsListViewColumn::Branch::Id())
91           Возвращает SNew(STextBlock) .Text(FText::FromString(ChangesetToVisualize->Branch)) .ToolTipText(FText::FromString(ChangesetToVisualize->Branch)) .Margin(FMargin(6.f, 1.f)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(FontInfo) .HighlightText(HighlightText)
99         Иначе
101           Возвращает SNullWidget::NullWidget
```

<a id="sym-154524"></a>

## PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 23 · prototype

```
FName PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154507)

<a id="sym-154525"></a>

## PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 24 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154508)

<a id="sym-154526"></a>

## PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 25 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154509)

<a id="sym-154527"></a>

## PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 31 · prototype

```
FName PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154510)

<a id="sym-154528"></a>

## PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 32 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154511)

<a id="sym-154529"></a>

## PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 33 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154512)

<a id="sym-154530"></a>

## PlasticSourceControlChangesetsListViewColumn::Date::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 39 · prototype

```
FName PlasticSourceControlChangesetsListViewColumn::Date::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154513)

<a id="sym-154531"></a>

## PlasticSourceControlChangesetsListViewColumn::Date::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 40 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::Date::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154514)

<a id="sym-154532"></a>

## PlasticSourceControlChangesetsListViewColumn::Date::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 41 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::Date::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154515)

<a id="sym-154533"></a>

## PlasticSourceControlChangesetsListViewColumn::Comment::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 47 · prototype

```
FName PlasticSourceControlChangesetsListViewColumn::Comment::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154516)

<a id="sym-154534"></a>

## PlasticSourceControlChangesetsListViewColumn::Comment::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 48 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::Comment::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154517)

<a id="sym-154535"></a>

## PlasticSourceControlChangesetsListViewColumn::Comment::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 49 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::Comment::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154518)

<a id="sym-154536"></a>

## PlasticSourceControlChangesetsListViewColumn::Branch::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 56 · prototype

```
FName PlasticSourceControlChangesetsListViewColumn::Branch::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154519)

<a id="sym-154537"></a>

## PlasticSourceControlChangesetsListViewColumn::Branch::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 57 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::Branch::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154520)

<a id="sym-154538"></a>

## PlasticSourceControlChangesetsListViewColumn::Branch::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 58 · prototype

```
FText PlasticSourceControlChangesetsListViewColumn::Branch::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154521)

<a id="sym-154539"></a>

## SPlasticSourceControlChangesetRow::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 65 · function

```
SPlasticSourceControlChangesetRow::SLATE_BEGIN_ARGS(SPlasticSourceControlChangesetRow)
```

AST · строки 65–70

```
66 Инициализирует — : _ChangesetToVisualize(nullptr) , _bIsCurrentChangeset(false) , _HighlightText()
69 Пустое тело функции.
```

<a id="sym-154540"></a>

## SPlasticSourceControlChangesetRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 83 · prototype

```
void SPlasticSourceControlChangesetRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-0155.md#sym-154522)

Комментарий исходника

```
Construct a row child widgets of the ListView.

@param InArgs Parameters including the Changeset to visualize in this row.
@param InOwner The owning ListView.
```

<a id="sym-154541"></a>

## SPlasticSourceControlChangesetRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetRow.h, строка 86 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlChangesetRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0155.md#sym-154523)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-154542"></a>

## SPlasticSourceControlChangesetsWidget::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 52 · function

```
void SPlasticSourceControlChangesetsWidget::Construct(const FArguments & InArgs)
```

AST · строки 52–255

```
54 Вызывает ISourceControlModule::Get().RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSourceControlProviderChanged))
56 Записывает в SourceControlStateChangedDelegateHandle значение ISourceControlModule::Get().GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SPlasticSourceControlChangesetsWidget::HandleSourceControlStateChanged))
58 Записывает в CurrentChangesetId значение FPlasticSourceControlModule::Get().GetProvider().GetChangesetNumber()
60 Записывает в ChangesetsSearchTextFilter значение MakeShared<TTextFilter<const FPlasticSourceControlChangeset&>>(TTextFilter<const FPlasticSourceControlChangeset&>::FItemToStringArray::CreateSP(this, &SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings))
61 Вызывает ChangesetsSearchTextFilter->OnChanged().AddSP(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI)
63 Записывает в FilesSearchTextFilter значение MakeShared<TTextFilter<const FPlasticSourceControlState&>>(TTextFilter<const FPlasticSourceControlState&>::FItemToStringArray::CreateSP(this, &SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings))
64 Вызывает FilesSearchTextFilter->OnChanged().AddSP(this, &SPlasticSourceControlChangesetsWidget::OnFilesRefreshUI)
66 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(7, FText::FromString(TEXT("Last week"))))
67 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(15, FText::FromString(TEXT("Last 15 days"))))
68 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(30, FText::FromString(TEXT("Last month"))))
69 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(91, FText::FromString(TEXT("Last 3 months"))))
70 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(182, FText::FromString(TEXT("Last 6 months"))))
71 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(365, FText::FromString(TEXT("Last year"))))
72 Вызывает FromDateInDaysValues.Add(TPair<int32, FText>(-1, FText::FromString(TEXT("All time"))))
75 Объявляет — const float ChangesetAreaRatio = 0.6f;
76 Объявляет — const float FileAreaRatio = 1.0f - ChangesetAreaRatio;
78 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() // For the toolbar (Search box and Refresh button) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ CreateToolBar() ] +SHorizontalBox::Slot() .MaxWidth(10.0f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(300.0f) [ SAssignNew(ChangesetsSearchBox, SSearchBox) .HintText(LOCTEXT("SearchChangesets", "Search changesets")) .ToolTipText(LOCTEXT("PlasticChangesetsSearch_Tooltip", "Filter the list of changesets by keyword.")) .OnTextChanged(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsSearchTextChanged) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(125.0f) .Padding(10.f, 0.f) [ SNew(SComboButton) .ToolTipText(LOCTEXT("PlasticChangesetesDate_Tooltip", "Filter the list of changesets by date of creation.")) .OnGetMenuContent(this, &SPlasticSourceControlChangesetsWidget::BuildFromDateDropDownMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return FromDateInDaysValues[FromDateInDays]; }) ] ] ] // TODO: add a button to update the workspace when the current changeset is not the last one of the branch! +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ // Button to open the Branches View SNew(SButton) .ContentPadding(FMargin(6.0f, 0.0f)) .ToolTipText(LOCTEXT("PlasticBranchesWindowTooltip", "Open the Branches window.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { FPlasticSourceControlModule::Get().GetBranchesWindow().OpenTab(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SourceControl.Branch")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(LOCTEXT("PlasticBranchesWindow", "Branches")) ] ] ] ] ] +SVerticalBox::Slot() // The main content: the splitter with the list of changesets, and the list of files in the selected changeset [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) .ResizeMode(ESplitterResizeMode::FixedPosition) // Left slot: Changesets area. +SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value(ChangesetAreaRatio) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ CreateChangesetsListView() ] +SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillHeight(1.0f) [ // Text to display when there is no changesets displayed SNew(STextBlock) .Text(LOCTEXT("NoChangeset", "There is no changeset to display.")) .Visibility_Lambda([this]() { return SourceControlChangesets.Num() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] // Right slot: Files associated to the selected changeset. +SSplitter::Slot() .Resizable(true) .SizeRule(SSplitter::FractionOfParent) .Value(FileAreaRatio) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.0f) .AutoHeight() [ SAssignNew(FilesSearchBox, SSearchBox) .MinDesiredWidth(200.0f) .HintText(LOCTEXT("SearchFiles", "Search the files")) .ToolTipText(LOCTEXT("PlasticFilesSearch_Tooltip", "Filter the list of files changed by keyword.")) .OnTextChanged(this, &SPlasticSourceControlChangesetsWidget::OnFilesSearchTextChanged) ] +SVerticalBox::Slot() [ CreateFilesListView() ] +SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillHeight(1.0f) [ // Text to display when there is no changeset selected SNew(STextBlock) .Text(LOCTEXT("NoChangesetSelected", "Select a changeset from the left panel to see its files.")) .Visibility_Lambda([this]() { return SourceControlChangesets.Num() == 0 || SourceSelectedChangeset.IsValid() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] ] +SVerticalBox::Slot() // Status bar (Always visible) .AutoHeight() [ SNew(SBox) .Padding(FMargin(0.f, 3.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return RefreshStatus; }) .Margin(FMargin(5.f, 0.f)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::AsNumber(CurrentChangesetId); }) .ToolTipText(LOCTEXT("PlasticChangesetCurrent_Tooltip", "Current changeset.")) ] ] ] ]
```

<a id="sym-154543"></a>

## SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 125 · function

```
SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460102()
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this]
125 Возвращает FromDateInDaysValues[FromDateInDays]
```

<a id="sym-154544"></a>

## SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 141 · function

```
SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460202()
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — []
142 Вызывает FPlasticSourceControlModule::Get().GetBranchesWindow().OpenTab()
143 Возвращает FReply::Handled()
```

<a id="sym-154545"></a>

## SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 193 · function

```
SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460302()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this]
193 Возвращает SourceControlChangesets.Num() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-154546"></a>

## SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 226 · function

```
SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460402()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Возвращает SourceControlChangesets.Num() == 0 || SourceSelectedChangeset.IsValid() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-154547"></a>

## SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 242 · function

```
SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460502()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает RefreshStatus
```

<a id="sym-154548"></a>

## SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460602

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 249 · function

```
SPlasticSourceControlChangesetsWidget::Construct::__anone58c97460602()
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Возвращает FText::AsNumber(CurrentChangesetId)
```

<a id="sym-154549"></a>

## SPlasticSourceControlChangesetsWidget::CreateToolBar

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 257 · function

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::CreateToolBar()
```

AST · строки 257–269

```
259 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
261 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([this]() { bShouldRefresh = true; })), NAME_None, LOCTEXT("SourceControl_RefreshButton", "Refresh"), LOCTEXT("SourceControl_RefreshButton_Tooltip", "Refreshes changesets from revision control provider."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Refresh"))
268 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-154550"></a>

## SPlasticSourceControlChangesetsWidget::CreateToolBar::__anone58c97460702

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 262 · function

```
SPlasticSourceControlChangesetsWidget::CreateToolBar::__anone58c97460702()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this]
262 Записывает в bShouldRefresh значение true
```

<a id="sym-154551"></a>

## SPlasticSourceControlChangesetsWidget::CreateChangesetsListView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 273 · function

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::CreateChangesetsListView()
```

AST · строки 273–353

```
275 Объявляет — UPlasticSourceControlProjectSettings* Settings = GetMutableDefault<UPlasticSourceControlProjectSettings>();
276 Если (!Settings->bShowChangesetCreatedByColumn)
278   Вызывает ChangesetsHiddenColumnsList.Add(PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id())
280 Если (!Settings->bShowChangesetDateColumn)
282   Вызывает ChangesetsHiddenColumnsList.Add(PlasticSourceControlChangesetsListViewColumn::Date::Id())
284 Если (!Settings->bShowChangesetCommentColumn)
286   Вызывает ChangesetsHiddenColumnsList.Add(PlasticSourceControlChangesetsListViewColumn::Comment::Id())
288 Если (!Settings->bShowChangesetBranchColumn)
290   Вызывает ChangesetsHiddenColumnsList.Add(PlasticSourceControlChangesetsListViewColumn::Branch::Id())
293 Объявляет — TSharedRef<SListView<FPlasticSourceControlChangesetRef>> ChangesetView = SNew(SListView<FPlasticSourceControlChangesetRef>) .ListItemsSource(&ChangesetRows) .OnGenerateRow(this, &SPlasticSourceControlChangesetsWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SPlasticSourceControlChangesetsWidget::OnSelectionChanged) .OnContextMenuOpening(this, &SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu) .OnMouseButtonDoubleClick(this, &SPlasticSourceControlChangesetsWidget::OnItemDoubleClicked) .OnItemToString_Debug_Lambda([this](FPlasticSourceControlChangesetRef Changeset) { return FString::FromInt(Changeset->ChangesetId); }) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(ChangesetsHiddenColumnsList) .OnHiddenColumnsListChanged(this, &SPlasticSourceControlChangesetsWidget::OnHiddenColumnsListChanged) +SHeaderRow::Column(PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id()) .DefaultLabel(PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetsListViewColumn::ChangesetId::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(0.6f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority, PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode, PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id()) .DefaultLabel(PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetsListViewColumn::CreatedBy::GetToolTipText()) .FillWidth(2.5f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority, PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode, PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlChangesetsListViewColumn::Date::Id()) .DefaultLabel(PlasticSourceControlChangesetsListViewColumn::Date::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetsListViewColumn::Date::GetToolTipText()) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority, PlasticSourceControlChangesetsListViewColumn::Date::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode, PlasticSourceControlChangesetsListViewColumn::Date::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlChangesetsListViewColumn::Comment::Id()) .DefaultLabel(PlasticSourceControlChangesetsListViewColumn::Comment::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetsListViewColumn::Comment::GetToolTipText()) .FillWidth(5.0f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority, PlasticSourceControlChangesetsListViewColumn::Comment::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode, PlasticSourceControlChangesetsListViewColumn::Comment::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlChangesetsListViewColumn::Branch::Id()) .DefaultLabel(PlasticSourceControlChangesetsListViewColumn::Branch::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetsListViewColumn::Branch::GetToolTipText()) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority, PlasticSourceControlChangesetsListViewColumn::Branch::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode, PlasticSourceControlChangesetsListViewColumn::Branch::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged) );
350 Записывает в ChangesetsListView значение ChangesetView
352 Возвращает ChangesetView
```

<a id="sym-154552"></a>

## SPlasticSourceControlChangesetsWidget::CreateChangesetsListView::__anone58c97460802

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 300 · function

```
SPlasticSourceControlChangesetsWidget::CreateChangesetsListView::__anone58c97460802(FPlasticSourceControlChangesetRef Changeset)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [this]
300 Возвращает FString::FromInt(Changeset->ChangesetId)
```

<a id="sym-154553"></a>

## SPlasticSourceControlChangesetsWidget::CreateFilesListView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 355 · function

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::CreateFilesListView()
```

AST · строки 355–420

```
358 Объявляет — TSharedRef<SListView<FPlasticSourceControlStateRef>> FilesView = SNew(SListView<FPlasticSourceControlStateRef>) .ListItemsSource(&FileRows) .OnGenerateRow(this, &SPlasticSourceControlChangesetsWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu) .OnMouseButtonDoubleClick(this, &SPlasticSourceControlChangesetsWidget::OnLocateFileClicked) .OnItemToString_Debug_Lambda([this](FPlasticSourceControlStateRef FileState) { return FileState->LocalFilename; }) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) +SHeaderRow::Column(PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()) .DefaultLabel(PlasticSourceControlChangesetFilesListViewColumn::Icon::GetDisplayText()) // Displayed in the drop down menu to show/hide columns .DefaultTooltip(PlasticSourceControlChangesetFilesListViewColumn::Icon::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillSized(18) .HeaderContentPadding(FMargin(0)) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority, PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode, PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(1, 0) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this](){ return GetFilesColumnSortMode(PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("SourceControl.ChangelistsTab")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] +SHeaderRow::Column(PlasticSourceControlChangesetFilesListViewColumn::Name::Id()) .DefaultLabel(PlasticSourceControlChangesetFilesListViewColumn::Name::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetFilesListViewColumn::Name::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(0.7f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority, PlasticSourceControlChangesetFilesListViewColumn::Name::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode, PlasticSourceControlChangesetFilesListViewColumn::Name::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlChangesetFilesListViewColumn::Path::Id()) .DefaultLabel(PlasticSourceControlChangesetFilesListViewColumn::Path::GetDisplayText()) .DefaultTooltip(PlasticSourceControlChangesetFilesListViewColumn::Path::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority, PlasticSourceControlChangesetFilesListViewColumn::Path::Id()) .SortMode(this, &SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode, PlasticSourceControlChangesetFilesListViewColumn::Path::Id()) .OnSort(this, &SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged) );
417 Записывает в FilesListView значение FilesView
419 Возвращает FilesView
```

<a id="sym-154554"></a>

## SPlasticSourceControlChangesetsWidget::CreateFilesListView::__anone58c97460902

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 364 · function

```
SPlasticSourceControlChangesetsWidget::CreateFilesListView::__anone58c97460902(FPlasticSourceControlStateRef FileState)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [this]
364 Возвращает FileState->LocalFilename
```

<a id="sym-154555"></a>

## SPlasticSourceControlChangesetsWidget::CreateFilesListView::__anone58c97460a02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 389 · function

```
SPlasticSourceControlChangesetsWidget::CreateFilesListView::__anone58c97460a02()
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [this]
389 Возвращает GetFilesColumnSortMode(PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()) == EColumnSortMode::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-154556"></a>

## SPlasticSourceControlChangesetsWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 422 · function

```
TSharedRef<ITableRow> SPlasticSourceControlChangesetsWidget::OnGenerateRow(FPlasticSourceControlChangesetRef InChangeset,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 422–429

```
424 Объявляет — const bool bIsCurrentChangeset = InChangeset->ChangesetId == CurrentChangesetId;
425 Возвращает SNew(SPlasticSourceControlChangesetRow, OwnerTable) .ChangesetToVisualize(InChangeset) .bIsCurrentChangeset(bIsCurrentChangeset) .HighlightText_Lambda([this]() { return ChangesetsSearchBox->GetText(); })
```

<a id="sym-154557"></a>

## SPlasticSourceControlChangesetsWidget::OnGenerateRow::__anone58c97460b02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 428 · function

```
SPlasticSourceControlChangesetsWidget::OnGenerateRow::__anone58c97460b02()
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — [this]
428 Возвращает ChangesetsSearchBox->GetText()
```

<a id="sym-154558"></a>

## SPlasticSourceControlChangesetsWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 431 · function

```
TSharedRef<ITableRow> SPlasticSourceControlChangesetsWidget::OnGenerateRow(FPlasticSourceControlStateRef InFile,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 431–436

```
433 Возвращает SNew(SPlasticSourceControlChangesetFileRow, OwnerTable) .FileToVisualize(InFile) .HighlightText_Lambda([this]() { return FilesSearchBox->GetText(); })
```

<a id="sym-154559"></a>

## SPlasticSourceControlChangesetsWidget::OnGenerateRow::__anone58c97460c02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 435 · function

```
SPlasticSourceControlChangesetsWidget::OnGenerateRow::__anone58c97460c02()
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [this]
435 Возвращает FilesSearchBox->GetText()
```

<a id="sym-154560"></a>

## SPlasticSourceControlChangesetsWidget::OnHiddenColumnsListChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 438 · function

```
void SPlasticSourceControlChangesetsWidget::OnHiddenColumnsListChanged()
```

AST · строки 438–470

```
441 Если (ChangesetsListView && ChangesetsListView->GetHeaderRow())
443   Объявляет — UPlasticSourceControlProjectSettings* Settings = GetMutableDefault<UPlasticSourceControlProjectSettings>();
444   Записывает в Settings->bShowChangesetCreatedByColumn значение true
445   Записывает в Settings->bShowChangesetDateColumn значение true
446   Записывает в Settings->bShowChangesetCommentColumn значение true
447   Записывает в Settings->bShowChangesetBranchColumn значение true
449   Перебор — for (const FName& ColumnId : ChangesetsListView->GetHeaderRow()->GetHiddenColumnIds())
451     Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id())
453       Записывает в Settings->bShowChangesetCreatedByColumn значение false
455     Иначе
455       Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::Date::Id())
457         Записывает в Settings->bShowChangesetDateColumn значение false
459       Иначе
459         Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::Comment::Id())
461           Записывает в Settings->bShowChangesetCommentColumn значение false
463         Иначе
463           Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::Branch::Id())
465             Записывает в Settings->bShowChangesetBranchColumn значение false
468   Вызывает Settings->SaveConfig()
```

<a id="sym-154561"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 472 · function

```
void SPlasticSourceControlChangesetsWidget::OnChangesetsSearchTextChanged(const FText & InFilterText)
```

AST · строки 472–476

```
474 Вызывает ChangesetsSearchTextFilter->SetRawFilterText(InFilterText)
475 Вызывает ChangesetsSearchBox->SetError(ChangesetsSearchTextFilter->GetFilterErrorText())
```

<a id="sym-154562"></a>

## SPlasticSourceControlChangesetsWidget::OnFilesSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 478 · function

```
void SPlasticSourceControlChangesetsWidget::OnFilesSearchTextChanged(const FText & InFilterText)
```

AST · строки 478–482

```
480 Вызывает FilesSearchTextFilter->SetRawFilterText(InFilterText)
481 Вызывает FilesSearchBox->SetError(FilesSearchTextFilter->GetFilterErrorText())
```

<a id="sym-154563"></a>

## SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 484 · function

```
void SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings(const FPlasticSourceControlChangeset & InItem,TArray<FString> & OutStrings)
```

Передаёт управление InItem.PopulateSearchString с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает InItem.PopulateSearchString(OutStrings)
```

<a id="sym-154564"></a>

## SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 489 · function

```
void SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings(const FPlasticSourceControlState & InItem,TArray<FString> & OutStrings)
```

Передаёт управление InItem.PopulateSearchString с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает InItem.PopulateSearchString(OutStrings)
```

<a id="sym-154565"></a>

## SPlasticSourceControlChangesetsWidget::OnFromDateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 494 · function

```
void SPlasticSourceControlChangesetsWidget::OnFromDateChanged(int32 InFromDateInDays)
```

AST · строки 494–498

```
496 Записывает в FromDateInDays значение InFromDateInDays
497 Записывает в bShouldRefresh значение true
```

<a id="sym-154566"></a>

## SPlasticSourceControlChangesetsWidget::BuildFromDateDropDownMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 500 · function

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::BuildFromDateDropDownMenu()
```

AST · строки 500–511

```
502 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
504 Перебор — for (const auto & FromDateInDaysValue : FromDateInDaysValues)
506   Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnFromDateChanged, FromDateInDaysValue.Key));
507   Вызывает MenuBuilder.AddMenuEntry(FromDateInDaysValue.Value, FromDateInDaysValue.Value, FSlateIcon(), MenuAction)
510 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-154567"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 513 · function

```
void SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI()
```

AST · строки 513–556

```
515 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI)
517 Объявляет — const int32 ItemCount = SourceControlChangesets.Num();
518 Вызывает ChangesetRows.Empty(ItemCount)
519 Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCount; ++ItemIndex)
521   Объявляет — const FPlasticSourceControlChangesetRef& Item = SourceControlChangesets[ItemIndex];
522   Если (ChangesetsSearchTextFilter->PassesFilter(Item.Get()))
524     Вызывает ChangesetRows.Emplace(Item)
528 Если (ChangesetsListView)
530   Вызывает SortChangesetsView()
531   Вызывает ChangesetsListView->RequestListRefresh()
534   Если (SourceSelectedChangeset.IsValid())
536     Если (const FPlasticSourceControlChangesetRef* SelectedChangeset = SourceControlChangesets.FindByPredicate([this](const FPlasticSourceControlChangesetRef& Changeset) { return Changeset->ChangesetId == SourceSelectedChangeset->ChangesetId; }))
538       Записывает в SourceSelectedChangeset значение *SelectedChangeset
539       Вызывает ChangesetsListView->SetSelection(*SelectedChangeset, ESelectInfo::Direct)
541     Иначе
543       Вызывает SourceSelectedChangeset.Reset()
547   Если (!SourceSelectedChangeset.IsValid() && (ChangesetRows.Num() > 0))
549     Записывает в SourceSelectedChangeset значение ChangesetRows[0]
550     Вызывает ChangesetsListView->SetSelection(ChangesetRows[0], ESelectInfo::Direct)
555 Вызывает OnFilesRefreshUI()
```

<a id="sym-154568"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI::__anone58c97460d02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 536 · function

```
SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI::__anone58c97460d02(const FPlasticSourceControlChangesetRef& Changeset)
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [this]
536 Возвращает Changeset->ChangesetId == SourceSelectedChangeset->ChangesetId
```

<a id="sym-154569"></a>

## SPlasticSourceControlChangesetsWidget::OnFilesRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 558 · function

```
void SPlasticSourceControlChangesetsWidget::OnFilesRefreshUI()
```

AST · строки 558–585

```
560 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::OnFilesRefreshUI)
562 Если (SourceSelectedChangeset.IsValid())
564   Объявляет — const int32 ItemCount = SourceSelectedChangeset->Files.Num();
565   Вызывает FileRows.Empty(ItemCount)
566   Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCount; ++ItemIndex)
568     Объявляет — const FPlasticSourceControlStateRef& Item = SourceSelectedChangeset->Files[ItemIndex];
569     Если (FilesSearchTextFilter->PassesFilter(Item.Get()))
571       Вызывает FileRows.Emplace(Item)
575 Иначе
577   Вызывает FileRows.Reset()
580 Если (FilesListView)
582   Вызывает SortFilesView()
583   Вызывает FilesListView->RequestListRefresh()
```

<a id="sym-154570"></a>

## SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 587 · function

```
EColumnSortPriority::Type SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority(const FName InColumnId) const
```

AST · строки 587–599

```
589 Если (InColumnId == ChangesetsPrimarySortedColumn)
591   Возвращает EColumnSortPriority::Primary
593 Иначе
593   Если (InColumnId == ChangesetsSecondarySortedColumn)
595     Возвращает EColumnSortPriority::Secondary
598 Возвращает EColumnSortPriority::Max
```

<a id="sym-154571"></a>

## SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 601 · function

```
EColumnSortMode::Type SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode(const FName InColumnId) const
```

AST · строки 601–613

```
603 Если (InColumnId == ChangesetsPrimarySortedColumn)
605   Возвращает ChangesetsPrimarySortMode
607 Иначе
607   Если (InColumnId == ChangesetsSecondarySortedColumn)
609     Возвращает ChangesetsSecondarySortMode
612 Возвращает EColumnSortMode::None
```

<a id="sym-154572"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 615 · function

```
void SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 615–639

```
617 Если (InSortPriority == EColumnSortPriority::Primary)
619   Записывает в ChangesetsPrimarySortedColumn значение InColumnId
620   Записывает в ChangesetsPrimarySortMode значение InSortMode
622   Если (InColumnId == ChangesetsSecondarySortedColumn)
624     Записывает в ChangesetsSecondarySortedColumn значение FName()
625     Записывает в ChangesetsSecondarySortMode значение EColumnSortMode::None
628 Иначе
628   Если (InSortPriority == EColumnSortPriority::Secondary)
630     Записывает в ChangesetsSecondarySortedColumn значение InColumnId
631     Записывает в ChangesetsSecondarySortMode значение InSortMode
634 Если (ChangesetsListView)
636   Вызывает SortChangesetsView()
637   Вызывает ChangesetsListView->RequestListRefresh()
```

<a id="sym-154573"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 641 · function

```
void SPlasticSourceControlChangesetsWidget::SortChangesetsView()
```

AST · строки 641–760

```
643 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::SortChangesetsView)
645 Если (ChangesetsPrimarySortedColumn.IsNone() || ChangesetRows.Num() == 0)
647   Завершает вызов без значения
650 Объявляет — auto CompareChangesetIds = [](const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs) { return Lhs->ChangesetId < Rhs->ChangesetId ? -1 : (Lhs->ChangesetId == Rhs->ChangesetId ? 0 : 1); };
655 Объявляет — auto CompareCreatedBys = [](const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs) { return FCString::Stricmp(*Lhs->CreatedBy, *Rhs->CreatedBy); };
660 Объявляет — auto CompareDates = [](const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs) { return Lhs->Date < Rhs->Date ? -1 : (Lhs->Date == Rhs->Date ? 0 : 1); };
665 Объявляет — auto CompareComments = [](const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs) { return FCString::Stricmp(*Lhs->Comment, *Rhs->Comment); };
670 Объявляет — auto CompareBranches = [](const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs) { return UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Branch, *Rhs->Branch); };
675 Объявляет — auto GetCompareFunc = [&](const FName& ColumnId) { if (ColumnId == PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id()) { return TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareChangesetIds); } else if (ColumnId == PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id()) { return TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareCreatedBys); } else if (ColumnId == PlasticSourceControlChangesetsListViewColumn::Date::Id()) { return TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareDates); } else if (ColumnId == PlasticSourceControlChangesetsListViewColumn::Comment::Id()) { return TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareComments); } else if (ColumnId == PlasticSourceControlChangesetsListViewColumn::Branch::Id()) { return TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareBranches); } else { checkNoEntry(); return TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(); }; };
704 Объявляет — TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)> PrimaryCompare = GetCompareFunc(ChangesetsPrimarySortedColumn);
705 Объявляет — TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)> SecondaryCompare;
706 Если (!ChangesetsSecondarySortedColumn.IsNone())
708   Записывает в SecondaryCompare значение GetCompareFunc(ChangesetsSecondarySortedColumn)
711 Если (ChangesetsPrimarySortMode == EColumnSortMode::Ascending)
716   Вызывает ChangesetRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlChangesetPtr& Lhs, const FPlasticSourceControlChangesetPtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())); if (Result < 0) { return true; } else if (Result > 0 || !SecondaryCompare) { return false; } else if (ChangesetsSecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) > 0; } })
737 Иначе
739   Вызывает ChangesetRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlChangesetPtr& Lhs, const FPlasticSourceControlChangesetPtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())); if (Result > 0) { return true; } else if (Result < 0 || !SecondaryCompare) { return false; } else if (ChangesetsSecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) > 0; } })
```

<a id="sym-154574"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97460e02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 651 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97460e02(const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs)
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — []
652 Возвращает Lhs->ChangesetId < Rhs->ChangesetId ? -1 : (Lhs->ChangesetId == Rhs->ChangesetId ? 0 : 1)
```

<a id="sym-154575"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97460f02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 656 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97460f02(const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs)
```

Лямбда AST · строки 656–658

```
655 Захват лямбды — []
657 Возвращает FCString::Stricmp(*Lhs->CreatedBy, *Rhs->CreatedBy)
```

<a id="sym-154576"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461002

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 661 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461002(const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs)
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — []
662 Возвращает Lhs->Date < Rhs->Date ? -1 : (Lhs->Date == Rhs->Date ? 0 : 1)
```

<a id="sym-154577"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 666 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461102(const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs)
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — []
667 Возвращает FCString::Stricmp(*Lhs->Comment, *Rhs->Comment)
```

<a id="sym-154578"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 671 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461202(const FPlasticSourceControlChangeset* Lhs, const FPlasticSourceControlChangeset* Rhs)
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — []
672 Возвращает UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Branch, *Rhs->Branch)
```

<a id="sym-154579"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 676 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461302(const FName& ColumnId)
```

Лямбда AST · строки 676–702

```
675 Захват лямбды — [&]
677 Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::ChangesetId::Id())
679   Возвращает TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareChangesetIds)
681 Иначе
681   Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::CreatedBy::Id())
683     Возвращает TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareCreatedBys)
685   Иначе
685     Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::Date::Id())
687       Возвращает TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareDates)
689     Иначе
689       Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::Comment::Id())
691         Возвращает TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareComments)
693       Иначе
693         Если (ColumnId == PlasticSourceControlChangesetsListViewColumn::Branch::Id())
695           Возвращает TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>(CompareBranches)
697         Иначе
699           Вызывает checkNoEntry()
700           Возвращает TFunction<int32(const FPlasticSourceControlChangeset*, const FPlasticSourceControlChangeset*)>()
701 Операция — ;
```

<a id="sym-154580"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 717 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461402(const FPlasticSourceControlChangesetPtr& Lhs, const FPlasticSourceControlChangesetPtr& Rhs)
```

Лямбда AST · строки 717–735

```
716 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
718 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get()));
719 Если (Result < 0)
721   Возвращает true
723 Иначе
723   Если (Result > 0 || !SecondaryCompare)
725     Возвращает false
727   Иначе
727     Если (ChangesetsSecondarySortMode == EColumnSortMode::Ascending)
729       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) < 0
731     Иначе
733       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) > 0
```

<a id="sym-154581"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 740 · function

```
SPlasticSourceControlChangesetsWidget::SortChangesetsView::__anone58c97461502(const FPlasticSourceControlChangesetPtr& Lhs, const FPlasticSourceControlChangesetPtr& Rhs)
```

Лямбда AST · строки 740–758

```
739 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
741 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get()));
742 Если (Result > 0)
744   Возвращает true
746 Иначе
746   Если (Result < 0 || !SecondaryCompare)
748     Возвращает false
750   Иначе
750     Если (ChangesetsSecondarySortMode == EColumnSortMode::Ascending)
752       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) < 0
754     Иначе
756       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlChangeset*>(Lhs.Get()), static_cast<FPlasticSourceControlChangeset*>(Rhs.Get())) > 0
```

<a id="sym-154582"></a>

## SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 762 · function

```
EColumnSortPriority::Type SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority(const FName InColumnId) const
```

AST · строки 762–774

```
764 Если (InColumnId == FilesPrimarySortedColumn)
766   Возвращает EColumnSortPriority::Primary
768 Иначе
768   Если (InColumnId == FilesSecondarySortedColumn)
770     Возвращает EColumnSortPriority::Secondary
773 Возвращает EColumnSortPriority::Max
```

<a id="sym-154583"></a>

## SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 776 · function

```
EColumnSortMode::Type SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode(const FName InColumnId) const
```

AST · строки 776–788

```
778 Если (InColumnId == FilesPrimarySortedColumn)
780   Возвращает FilesPrimarySortMode
782 Иначе
782   Если (InColumnId == FilesSecondarySortedColumn)
784     Возвращает FilesSecondarySortMode
787 Возвращает EColumnSortMode::None
```

<a id="sym-154584"></a>

## SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 790 · function

```
void SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 790–814

```
792 Если (InSortPriority == EColumnSortPriority::Primary)
794   Записывает в FilesPrimarySortedColumn значение InColumnId
795   Записывает в FilesPrimarySortMode значение InSortMode
797   Если (InColumnId == FilesSecondarySortedColumn)
799     Записывает в FilesSecondarySortedColumn значение FName()
800     Записывает в FilesSecondarySortMode значение EColumnSortMode::None
803 Иначе
803   Если (InSortPriority == EColumnSortPriority::Secondary)
805     Записывает в FilesSecondarySortedColumn значение InColumnId
806     Записывает в FilesSecondarySortMode значение InSortMode
809 Если (FilesListView)
811   Вызывает SortFilesView()
812   Вызывает FilesListView->RequestListRefresh()
```

<a id="sym-154585"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 816 · function

```
void SPlasticSourceControlChangesetsWidget::SortFilesView()
```

AST · строки 816–919

```
818 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::SortFilesView)
820 Если (FilesPrimarySortedColumn.IsNone() || FileRows.Num() == 0)
822   Завершает вызов без значения
825 Объявляет — auto CompareIcons = [](const FPlasticSourceControlState* Lhs, const FPlasticSourceControlState* Rhs) { const int32 LhsVal = static_cast<int32>(Lhs->WorkspaceState); const int32 RhsVal = static_cast<int32>(Rhs->WorkspaceState); return LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1); };
832 Объявляет — auto CompareNames = [](const FPlasticSourceControlState* Lhs, const FPlasticSourceControlState* Rhs) { return FCString::Stricmp(*FPaths::GetBaseFilename(Lhs->LocalFilename), *FPaths::GetBaseFilename(Rhs->LocalFilename)); };
837 Объявляет — auto ComparePaths = [](const FPlasticSourceControlState* Lhs, const FPlasticSourceControlState* Rhs) { return FCString::Stricmp(*Lhs->LocalFilename, *Rhs->LocalFilename); };
842 Объявляет — auto GetCompareFunc = [&](const FName& ColumnId) { if (ColumnId == PlasticSourceControlChangesetFilesListViewColumn::Icon::Id()) { return TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(CompareIcons); } else if (ColumnId == PlasticSourceControlChangesetFilesListViewColumn::Name::Id()) { return TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(CompareNames); } else if (ColumnId == PlasticSourceControlChangesetFilesListViewColumn::Path::Id()) { return TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(ComparePaths); } else { checkNoEntry(); return TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(); }; };
863 Объявляет — TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)> PrimaryCompare = GetCompareFunc(FilesPrimarySortedColumn);
864 Объявляет — TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)> SecondaryCompare;
865 Если (!FilesSecondarySortedColumn.IsNone())
867   Записывает в SecondaryCompare значение GetCompareFunc(FilesSecondarySortedColumn)
870 Если (FilesPrimarySortMode == EColumnSortMode::Ascending)
875   Вызывает FileRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlStatePtr& Lhs, const FPlasticSourceControlStatePtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())); if (Result < 0) { return true; } else if (Result > 0 || !SecondaryCompare) { return false; } else if (FilesSecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) > 0; } })
896 Иначе
898   Вызывает FileRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlStatePtr& Lhs, const FPlasticSourceControlStatePtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())); if (Result > 0) { return true; } else if (Result < 0 || !SecondaryCompare) { return false; } else if (FilesSecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) > 0; } })
```

<a id="sym-154586"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461602

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 826 · function

```
SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461602(const FPlasticSourceControlState* Lhs, const FPlasticSourceControlState* Rhs)
```

Лямбда AST · строки 826–830

```
825 Захват лямбды — []
827 Объявляет — const int32 LhsVal = static_cast<int32>(Lhs->WorkspaceState);
828 Объявляет — const int32 RhsVal = static_cast<int32>(Rhs->WorkspaceState);
829 Возвращает LhsVal < RhsVal ? -1 : (LhsVal == RhsVal ? 0 : 1)
```

<a id="sym-154587"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461702

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 833 · function

```
SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461702(const FPlasticSourceControlState* Lhs, const FPlasticSourceControlState* Rhs)
```

Лямбда AST · строки 833–835

```
832 Захват лямбды — []
834 Возвращает FCString::Stricmp(*FPaths::GetBaseFilename(Lhs->LocalFilename), *FPaths::GetBaseFilename(Rhs->LocalFilename))
```

<a id="sym-154588"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461802

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 838 · function

```
SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461802(const FPlasticSourceControlState* Lhs, const FPlasticSourceControlState* Rhs)
```

Лямбда AST · строки 838–840

```
837 Захват лямбды — []
839 Возвращает FCString::Stricmp(*Lhs->LocalFilename, *Rhs->LocalFilename)
```

<a id="sym-154589"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461902

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 843 · function

```
SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461902(const FName& ColumnId)
```

Лямбда AST · строки 843–861

```
842 Захват лямбды — [&]
844 Если (ColumnId == PlasticSourceControlChangesetFilesListViewColumn::Icon::Id())
846   Возвращает TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(CompareIcons)
848 Иначе
848   Если (ColumnId == PlasticSourceControlChangesetFilesListViewColumn::Name::Id())
850     Возвращает TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(CompareNames)
852   Иначе
852     Если (ColumnId == PlasticSourceControlChangesetFilesListViewColumn::Path::Id())
854       Возвращает TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>(ComparePaths)
856     Иначе
858       Вызывает checkNoEntry()
859       Возвращает TFunction<int32(const FPlasticSourceControlState*, const FPlasticSourceControlState*)>()
860 Операция — ;
```

<a id="sym-154590"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461a02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 876 · function

```
SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461a02(const FPlasticSourceControlStatePtr& Lhs, const FPlasticSourceControlStatePtr& Rhs)
```

Лямбда AST · строки 876–894

```
875 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
877 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get()));
878 Если (Result < 0)
880   Возвращает true
882 Иначе
882   Если (Result > 0 || !SecondaryCompare)
884     Возвращает false
886   Иначе
886     Если (FilesSecondarySortMode == EColumnSortMode::Ascending)
888       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) < 0
890     Иначе
892       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) > 0
```

<a id="sym-154591"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461b02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 899 · function

```
SPlasticSourceControlChangesetsWidget::SortFilesView::__anone58c97461b02(const FPlasticSourceControlStatePtr& Lhs, const FPlasticSourceControlStatePtr& Rhs)
```

Лямбда AST · строки 899–917

```
898 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
900 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get()));
901 Если (Result > 0)
903   Возвращает true
905 Иначе
905   Если (Result < 0 || !SecondaryCompare)
907     Возвращает false
909   Иначе
909     Если (FilesSecondarySortMode == EColumnSortMode::Ascending)
911       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) < 0
913     Иначе
915       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlState*>(Lhs.Get()), static_cast<FPlasticSourceControlState*>(Rhs.Get())) > 0
```

<a id="sym-154592"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 921 · function

```
TSharedPtr<SWidget> SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu()
```

AST · строки 921–1032

```
923 Объявляет — const TArray<FPlasticSourceControlChangesetRef> SelectedChangesets = ChangesetsListView->GetSelectedItems();
924 Если (SelectedChangesets.Num() == 0)
926   Возвращает nullptr
930 Объявляет — bool bSingleBranchSelected = false;
931 Объявляет — FPlasticSourceControlChangesetPtr SelectedChangeset;
932 Если (SelectedChangesets.Num() >= 1)
934   Записывает в SelectedChangeset значение SelectedChangesets[0]
935   Записывает в bSingleBranchSelected значение true
936   Цикл — for (int32 i = 1; i < SelectedChangesets.Num(); i++)
938     Если (SelectedChangesets[i]->Branch != SelectedChangeset->Branch)
940       Записывает в bSingleBranchSelected значение false
941       Вызывает SelectedChangeset.Reset()
942       Выходит из ближайшего цикла или switch — break;
946 Объявляет — const bool bSingleSelection = (SelectedChangesets.Num() == 1);
947 Объявляет — const bool bDoubleSelection = (SelectedChangesets.Num() == 2);
948 Объявляет — const bool bSingleNotCurrent = bSingleSelection && (SelectedChangeset->ChangesetId != CurrentChangesetId);
950 Объявляет — static const FText SelectASingleChangesetTooltip(LOCTEXT("SelectASingleChangesetTooltip", "Select a single changeset."));
951 Объявляет — static const FText SelectADifferentChangesetTooltip(LOCTEXT("SelectADifferentChangesetTooltip", "Select a changeset that is not the current one."));
952 Объявляет — static const FText SelectASingleBranchTooltip(LOCTEXT("SelectASingleBranchTooltip", "Select changesets from a single branch."));
954 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
955 Объявляет — static const FName MenuName = "PlasticSourceControl.ChangesetsContextMenu";
956 Если (!ToolMenus->IsMenuRegistered(MenuName))
958   Объявляет — UToolMenu* RegisteredMenu = ToolMenus->RegisterMenu(MenuName);
960   Вызывает RegisteredMenu->AddSection("Source Control")
964 Объявляет — FToolMenuContext Context;
965 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
967 Объявляет — FToolMenuSection& Section = *Menu->FindSection("Source Control");
969 Вызывает Section.AddMenuEntry( "DiffChangeset", bSingleSelection ? FText::Format(LOCTEXT("DiffChangesetDynamic", "Diff changeset {0}"), FText::AsNumber(SelectedChangeset->ChangesetId)) : LOCTEXT("DiffChangeset", "Diff changeset"), bSingleSelection ? LOCTEXT("DiffChangesetTooltip", "Launch the Desktop application diff window showing changes in this changeset.") : SelectASingleChangesetTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnDiffChangesetClicked, SelectedChangeset), FCanExecuteAction::CreateLambda([bSingleSelection]() { return bSingleSelection; }) ) )
980 Вызывает Section.AddMenuEntry( "DiffChangesets", LOCTEXT("DiffChangesets", "Diff selected changesets"), bDoubleSelection ? LOCTEXT("DiffChangesetsTooltip", "Launch the Desktop application diff window showing changes between the two selected changesets.") : LOCTEXT("DoubleSelection", "Select a couple of changesets."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnDiffChangesetsClicked, SelectedChangesets), FCanExecuteAction::CreateLambda([bDoubleSelection]() { return bDoubleSelection; }) ) )
991 Вызывает Section.AddSeparator("PlasticSeparator1")
993 Вызывает Section.AddMenuEntry( "DiffBranch", bSingleBranchSelected ? FText::Format(LOCTEXT("DiffBranchDynamic", "Diff branch {0}"), FText::FromString(SelectedChangeset->Branch)) : LOCTEXT("DiffBranch", "Diff branch"), bSingleBranchSelected ? LOCTEXT("DiffBranchTooltip", "Launch the Desktop application diff window showing all changes in the selected branch.") : SelectASingleBranchTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnDiffBranchClicked, SelectedChangeset), FCanExecuteAction::CreateLambda([bSingleBranchSelected]() { return bSingleBranchSelected; }) ) )
1004 Вызывает Section.AddSeparator("PlasticSeparator2")
1006 Вызывает Section.AddMenuEntry( "SwitchToBranch", bSingleBranchSelected ? FText::Format(LOCTEXT("SwitchToBranchDynamic", "Switch workspace to the branch {0}"), FText::FromString(SelectedChangeset->Branch)) : LOCTEXT("SwitchToBranch", "Switch workspace to this branch"), bSingleBranchSelected ? LOCTEXT("SwitchToBranchTooltip", "Switch the workspace to the head of the branch with this changeset.") : SelectASingleBranchTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSwitchToBranchClicked, SelectedChangeset), FCanExecuteAction::CreateLambda([bSingleBranchSelected]() { return bSingleBranchSelected; }) ) )
1017 Вызывает Section.AddMenuEntry( "SwitchToChangeset", bSingleSelection ? FText::Format(LOCTEXT("SwitchToChangesetDynamic", "Switch workspace to this changeset {0}"), FText::AsNumber(SelectedChangeset->ChangesetId)) : LOCTEXT("SwitchToChangeset", "Switch workspace to this changeset"), bSingleNotCurrent ? LOCTEXT("SwitchToChangesetsTooltip", "Switch the workspace to the specific changeset instead of a branch.\nSome information related to smart locks and to incoming changes won't be available.") : bSingleSelection ? SelectADifferentChangesetTooltip : SelectASingleChangesetTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetClicked, SelectedChangeset), FCanExecuteAction::CreateLambda([bSingleNotCurrent]() { return bSingleNotCurrent; }) ) )
1031 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-154593"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461c02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 976 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461c02()
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [bSingleSelection]
976 Возвращает bSingleSelection
```

<a id="sym-154594"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461d02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 987 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461d02()
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — [bDoubleSelection]
987 Возвращает bDoubleSelection
```

<a id="sym-154595"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461e02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1000 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461e02()
```

Лямбда AST · строки 1000–1000

```
1000 Захват лямбды — [bSingleBranchSelected]
1000 Возвращает bSingleBranchSelected
```

<a id="sym-154596"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461f02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1013 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97461f02()
```

Лямбда AST · строки 1013–1013

```
1013 Захват лямбды — [bSingleBranchSelected]
1013 Возвращает bSingleBranchSelected
```

<a id="sym-154597"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97462002

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1025 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu::__anone58c97462002()
```

Лямбда AST · строки 1025–1025

```
1025 Захват лямбды — [bSingleNotCurrent]
1025 Возвращает bSingleNotCurrent
```

<a id="sym-154598"></a>

## GetAssetsFromFilenames

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1035 · function

```
void GetAssetsFromFilenames(const TArray<FString> & Filenames,TArray<FAssetData> & OutNonActorAssets,TArray<FAssetData> & OutCurrentWorldLoadedActors,TArray<FAssetData> & OutCurrentWorldUnloadedActors)
```

AST · строки 1035–1074

```
1037 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
1039 Перебор — for (const FString& Filename : Filenames)
1041   Объявляет — TArray<FAssetData> OutAssets;
1042   Если (SourceControlHelpers::GetAssetData(Filename, OutAssets) && OutAssets.Num() == 1)
1044     Объявляет — const FAssetData& AssetData = OutAssets[0];
1045     Если (TSubclassOf<AActor> ActorClass = AssetData.GetClass())
1047       Если (CurrentWorld && AssetData.GetObjectPathString().StartsWith(CurrentWorld->GetPathName()))
1049         Если (AssetData.IsAssetLoaded())
1051           Вызывает OutCurrentWorldLoadedActors.Add(AssetData)
1053         Иначе
1055           Вызывает OutCurrentWorldUnloadedActors.Add(AssetData)
1058       Иначе
1060         Объявляет — TArray<FAssetData> OutWorldAsset;
1061         Объявляет — FString AssetPathName = AssetData.ToSoftObjectPath().GetLongPackageName();
1062         Если (SourceControlHelpers::GetAssetDataFromPackage(AssetPathName, OutWorldAsset) && OutWorldAsset.Num() == 1)
1064           Вызывает OutNonActorAssets.Add(OutWorldAsset[0])
1068     Иначе
1070       Вызывает OutNonActorAssets.Add(AssetData)
```

<a id="sym-154599"></a>

## ConvertRelativePathToFull

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1076 · function

```
FString ConvertRelativePathToFull(const FPlasticSourceControlStatePtr & InSelectedFile)
```

AST · строки 1076–1080

```
1078 Объявляет — static const FString& WorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot();
1079 Возвращает FPaths::Combine(WorkspaceRoot, InSelectedFile->LocalFilename)
```

<a id="sym-154600"></a>

## ConvertRelativePathToFull

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1082 · function

```
TArray<FString> ConvertRelativePathToFull(const TArray<FPlasticSourceControlStateRef> & InSelectedFiles)
```

AST · строки 1082–1091

```
1084 Объявляет — TArray<FString> AbsolutePaths;
1085 Вызывает AbsolutePaths.Reserve(InSelectedFiles.Num())
1086 Перебор — for (const FPlasticSourceControlStateRef& InSelectedFile : InSelectedFiles)
1088   Вызывает AbsolutePaths.Add(ConvertRelativePathToFull(InSelectedFile))
1090 Возвращает AbsolutePaths
```

<a id="sym-154601"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1093 · function

```
TSharedPtr<SWidget> SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu()
```

AST · строки 1093–1244

```
1095 Объявляет — const TArray<FPlasticSourceControlStateRef> SelectedFiles = FilesListView->GetSelectedItems();
1096 Если (SelectedFiles.Num() == 0)
1098   Возвращает nullptr
1100 Объявляет — const FPlasticSourceControlStateRef SelectedFile = SelectedFiles[0];
1101 Объявляет — const bool bSingleSelection = (SelectedFiles.Num() == 1);
1103 Объявляет — static const FText SelectASingleFileTooltip(LOCTEXT("SelectASingleFileTooltip", "Select a single file."));
1106 Объявляет — int32 DotIndex;
1107 Если (!SelectedFile->LocalFilename.FindChar(TEXT('.'), DotIndex))
1109   Возвращает nullptr
1113 Объявляет — TArray<FAssetData> SelectedAssets;
1114 Объявляет — TArray<FAssetData> CurrentWorldLoadedActors;
1115 Объявляет — TArray<FAssetData> CurrentWorldUnloadedActors;
1116 Вызывает GetAssetsFromFilenames(ConvertRelativePathToFull(SelectedFiles), SelectedAssets, CurrentWorldLoadedActors, CurrentWorldUnloadedActors)
1118 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1119 Объявляет — static const FName MenuName = "PlasticSourceControl.FilesContextMenu";
1120 Если (!ToolMenus->IsMenuRegistered(MenuName))
1122   Объявляет — UToolMenu* RegisteredMenu = ToolMenus->RegisterMenu(MenuName);
1124   Вызывает RegisteredMenu->AddSection("Source Control")
1128 Объявляет — FToolMenuContext Context;
1129 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
1131 Объявляет — FToolMenuSection& Section = *Menu->FindSection("Source Control");
1134 Если ((SelectedFile->WorkspaceState == EWorkspaceState::CheckedOutChanged) || (SelectedFile->WorkspaceState == EWorkspaceState::Moved))
1136   Вызывает Section.AddMenuEntry( "DiffAgainstPrevious", NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstPrev", "Diff Against Previous Revision"), bSingleSelection ? NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstPrevTooltip", "See changes between this revision and the previous one.") : SelectASingleFileTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnDiffRevisionClicked, SelectedFile), FCanExecuteAction::CreateLambda([bSingleSelection]() { return bSingleSelection; }) ) )
1149 Если ((SelectedAssets.Num() > 0) || (CurrentWorldLoadedActors.Num() > 0) || (CurrentWorldUnloadedActors.Num() > 0))
1151   Вызывает Section.AddMenuEntry( "DiffAgainstWorkspace", NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstWorkspace", "Diff Against Workspace File"), bSingleSelection ? NSLOCTEXT("SourceControl.HistoryWindow.Menu", "DiffAgainstWorkspaceTooltip", "See changes between this revision and your version of the asset.") : SelectASingleFileTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnDiffAgainstWorkspaceClicked, SelectedFile), FCanExecuteAction::CreateLambda([bSingleSelection]() { return bSingleSelection; }) ) )
1163 Если (SelectedFile->History.Num() > 0)
1165   Вызывает Section.AddMenuEntry( "SaveRevision", LOCTEXT("SaveRevision", "Save this revision as..."), bSingleSelection ? LOCTEXT("SaveRevisionTooltip", "Save the selected revision of the file.") : SelectASingleFileTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSaveRevisionClicked, SelectedFile), FCanExecuteAction::CreateLambda([bSingleSelection]() { return bSingleSelection; }) ) )
1178 Если (SelectedFiles[0]->History.Num() > 0)
1180   Вызывает Section.AddSeparator("PlasticSeparator0")
1182   Вызывает Section.AddMenuEntry( "RevertToRevision", LOCTEXT("RevertToRevision", "Revert files to this revision"), LOCTEXT("RevertToRevisionTooltip", "Revert these files to this revision, undoing any other changes done afterward."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnRevertToRevisionClicked, SelectedFiles), FCanExecuteAction() ) )
1196 Если ((SelectedAssets.Num() > 0) || (CurrentWorldLoadedActors.Num() > 0) || (CurrentWorldUnloadedActors.Num() > 0))
1198   Вызывает Section.AddSeparator("PlasticSeparator1")
1200   Вызывает Section.AddMenuEntry( "SCCHistory", LOCTEXT("SCCHistory", "History"), LOCTEXT("SCCHistoryTooltip", "Displays the history of the selected assets in revision control."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnShowHistoryClicked, SelectedFiles), FCanExecuteAction() ) )
1212 Если (CurrentWorldLoadedActors.Num() > 0)
1214   Вызывает Section.AddSeparator("PlasticSeparator2")
1216   Вызывает Section.AddMenuEntry( "SelectActors", LOCTEXT("SelectActors", "Select Actors"), LOCTEXT("SelectActors_Tooltip", "Select actors in the current level"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SPlasticSourceControlChangesetsWidget::SelectActors, CurrentWorldLoadedActors)))
1223 Если (CurrentWorldLoadedActors.Num() > 0)
1225   Вызывает Section.AddMenuEntry( "FocusActors", LOCTEXT("FocusActors", "Focus Actors"), LOCTEXT("FocusActors_Tooltip", "Focus actors in the current level"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SPlasticSourceControlChangesetsWidget::FocusActors, CurrentWorldLoadedActors)))
1232 Если (SelectedAssets.Num() > 0)
1234   Вызывает Section.AddSeparator("PlasticSeparator3")
1236   Вызывает Section.AddMenuEntry( "BrowseToAssets", LOCTEXT("BrowseToAssets", "Browse to Assets"), LOCTEXT("BrowseToAssets_Tooltip", "Browse to Assets in Content Browser"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SPlasticSourceControlChangesetsWidget::BrowseToAssets, SelectedAssets)))
1243 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-154602"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu::__anone58c97462102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1143 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu::__anone58c97462102()
```

Лямбда AST · строки 1143–1143

```
1143 Захват лямбды — [bSingleSelection]
1143 Возвращает bSingleSelection
```

<a id="sym-154603"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu::__anone58c97462202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1158 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu::__anone58c97462202()
```

Лямбда AST · строки 1158–1158

```
1158 Захват лямбды — [bSingleSelection]
1158 Возвращает bSingleSelection
```

<a id="sym-154604"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu::__anone58c97462302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1172 · function

```
SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu::__anone58c97462302()
```

Лямбда AST · строки 1172–1172

```
1172 Захват лямбды — [bSingleSelection]
1172 Возвращает bSingleSelection
```

<a id="sym-154605"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffChangesetClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1246 · function

```
void SPlasticSourceControlChangesetsWidget::OnDiffChangesetClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

AST · строки 1246–1252

```
1248 Если (InSelectedChangeset.IsValid())
1250   Вызывает PlasticSourceControlUtils::OpenDesktopApplicationForDiff(InSelectedChangeset->ChangesetId)
```

<a id="sym-154606"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffChangesetsClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1254 · function

```
void SPlasticSourceControlChangesetsWidget::OnDiffChangesetsClicked(TArray<FPlasticSourceControlChangesetRef> InSelectedChangesets)
```

AST · строки 1254–1260

```
1256 Если (InSelectedChangesets.Num() == 2)
1258   Вызывает PlasticSourceControlUtils::OpenDesktopApplicationForDiff(InSelectedChangesets[0]->ChangesetId, InSelectedChangesets[1]->ChangesetId)
```

<a id="sym-154607"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1262 · function

```
void SPlasticSourceControlChangesetsWidget::OnDiffBranchClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

AST · строки 1262–1268

```
1264 Если (InSelectedChangeset.IsValid())
1266   Вызывает PlasticSourceControlUtils::OpenDesktopApplicationForDiff(InSelectedChangeset->Branch)
```

<a id="sym-154608"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1270 · function

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToBranchClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

AST · строки 1270–1306

```
1272 Если (!InSelectedChangeset.IsValid())
1273   Завершает вызов без значения
1275 Если (!Notification.IsInProgress())
1278   Вызывает PackageUtils::SaveDirtyPackages()
1281   Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
1284   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1285   Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> SwitchToBranchOperation = ISourceControlOperation::Create<FPlasticSwitch>();
1286   Записывает в SwitchToBranchOperation->BranchName значение InSelectedChangeset->Branch
1287   Объявляет — const ECommandResult::Type Result = Provider.Execute(SwitchToBranchOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSwitchToBranchOperationComplete));
1288   Если (Result == ECommandResult::Succeeded)
1291     Вызывает Notification.DisplayInProgress(SwitchToBranchOperation->GetInProgressString())
1292     Вызывает StartRefreshStatus()
1294   Иначе
1297     Вызывает FNotification::DisplayFailure(SwitchToBranchOperation.Get())
1300 Иначе
1302   Объявляет — FMessageLog SourceControlLog("SourceControl");
1303   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
1304   Вызывает SourceControlLog.Notify()
```

<a id="sym-154609"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1308 · function

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

AST · строки 1308–1372

```
1310 Объявляет — const FText SwitchConfirmation = FText::Format(LOCTEXT("SwitchToChangesetDialog", "Are you sure you want to switch the workspace to the changeset {0} instead of a branch?\nSome information related to smart locks and to incoming changes won't be available."), FText::AsNumber(InSelectedChangeset->ChangesetId));
1312 Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, SwitchConfirmation , LOCTEXT("SwitchToChangesetTitle", "Switch to changeset?") );
1317 Если (Choice == EAppReturnType::Yes)
1319   Если (!Notification.IsInProgress())
1324     Вызывает PackageUtils::SaveDirtyPackages()
1327     Вызывает PackageUtils::UnlinkPackages(PackageUtils::ListAllPackages())
1329     Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1330     Если (!Provider.IsPartialWorkspace())
1332       Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> SwitchToChangesetOperation = ISourceControlOperation::Create<FPlasticSwitch>();
1333       Записывает в SwitchToChangesetOperation->ChangesetId значение InSelectedChangeset->ChangesetId
1334       Объявляет — const ECommandResult::Type Result = Provider.Execute(SwitchToChangesetOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete));
1335       Если (Result == ECommandResult::Succeeded)
1338         Вызывает Notification.DisplayInProgress(SwitchToChangesetOperation->GetInProgressString())
1339         Вызывает StartRefreshStatus()
1341       Иначе
1344         Вызывает FNotification::DisplayFailure(SwitchToChangesetOperation.Get())
1347     Иначе
1349       Объявляет — TSharedRef<FPlasticSyncAll, ESPMode::ThreadSafe> UpdateToChangesetOperation = ISourceControlOperation::Create<FPlasticSyncAll>();
1350       Вызывает UpdateToChangesetOperation->SetRevision(FString::Printf(TEXT("%d"), InSelectedChangeset->ChangesetId))
1351       Объявляет — const ECommandResult::Type Result = Provider.Execute(UpdateToChangesetOperation, TArray<FString>(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete));
1352       Если (Result == ECommandResult::Succeeded)
1355         Вызывает Notification.DisplayInProgress(UpdateToChangesetOperation->GetInProgressString())
1356         Вызывает StartRefreshStatus()
1358       Иначе
1361         Вызывает FNotification::DisplayFailure(UpdateToChangesetOperation.Get())
1365   Иначе
1367     Объявляет — FMessageLog SourceControlLog("SourceControl");
1368     Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
1369     Вызывает SourceControlLog.Notify()
```

<a id="sym-154610"></a>

## FindAssetInPackage

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1374 · function

```
UObject * FindAssetInPackage(const FString & InLocalFilename,UPackage * InAssetPackage)
```

AST · строки 1374–1392

```
1376 Объявляет — UObject* AssetObject = nullptr;
1378 Если (InAssetPackage)
1380   Объявляет — const FString AssetName = FPaths::GetBaseFilename(InLocalFilename);
1382   Записывает в AssetObject значение FindObject<UObject>(InAssetPackage, *AssetName)
1385   Если (!AssetObject)
1387     Записывает в AssetObject значение InAssetPackage->FindAssetInPackage()
1391 Возвращает AssetObject
```

<a id="sym-154611"></a>

## LoadPackage

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1394 · function

```
UPackage * LoadPackage(const FPlasticSourceControlStateRef & InSelectedFile)
```

AST · строки 1394–1410

```
1396 Объявляет — UPackage* AssetPackage = nullptr;
1398 Объявляет — const FString AbsolutePath = ConvertRelativePathToFull(InSelectedFile);
1399 Объявляет — FString AssetPackageName;
1400 Если (FPackageName::TryConvertFilenameToLongPackageName(AbsolutePath, AssetPackageName))
1402   Записывает в AssetPackage значение FindObject<UPackage>(nullptr, *AssetPackageName)
1403   Если (!AssetPackage)
1405     Записывает в AssetPackage значение LoadPackage(nullptr, *AssetPackageName, LOAD_None)
1409 Возвращает AssetPackage
```

<a id="sym-154612"></a>

## GetAssetRevisionObject

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1412 · function

```
UObject * GetAssetRevisionObject(FPlasticSourceControlRevisionRef & InRevision,FRevisionInfo & OutSelectedRevisionInfo)
```

AST · строки 1412–1426

```
1415 Объявляет — UPackage* AssetPackage = DiffUtils::LoadPackageForDiff(InRevision);
1418 Объявляет — UObject* AssetObject = FindAssetInPackage(InRevision->Filename, AssetPackage);
1421 Записывает в OutSelectedRevisionInfo.Revision значение InRevision->Revision
1422 Записывает в OutSelectedRevisionInfo.Changelist значение InRevision->ChangesetNumber
1423 Записывает в OutSelectedRevisionInfo.Date значение InRevision->Date
1425 Возвращает AssetObject
```

<a id="sym-154613"></a>

## GetAssetRevisionObject

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1428 · function

```
UObject * GetAssetRevisionObject(const FPlasticSourceControlStateRef & InSelectedFile,FRevisionInfo & OutSelectedRevisionInfo)
```

AST · строки 1428–1444

```
1430 Объявляет — FPlasticSourceControlRevisionRef SelectedRevision = InSelectedFile->History[0];
1433 Объявляет — UPackage* AssetPackage = DiffUtils::LoadPackageForDiff(SelectedRevision);
1436 Объявляет — UObject* AssetObject = FindAssetInPackage(InSelectedFile->LocalFilename, AssetPackage);
1439 Записывает в OutSelectedRevisionInfo.Revision значение SelectedRevision->Revision
1440 Записывает в OutSelectedRevisionInfo.Changelist значение SelectedRevision->ChangesetNumber
1441 Записывает в OutSelectedRevisionInfo.Date значение SelectedRevision->Date
1443 Возвращает AssetObject
```

<a id="sym-154614"></a>

## GetAssetWorkspaceObject

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1446 · function

```
UObject * GetAssetWorkspaceObject(const FPlasticSourceControlStateRef & InSelectedFile)
```

AST · строки 1446–1453

```
1449 Объявляет — UPackage* AssetPackage = LoadPackage(InSelectedFile);
1452 Возвращает FindAssetInPackage(InSelectedFile->LocalFilename, AssetPackage)
```

<a id="sym-154615"></a>

## SPlasticSourceControlChangesetsWidget::OnLocateFileClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1455 · function

```
void SPlasticSourceControlChangesetsWidget::OnLocateFileClicked(FPlasticSourceControlStateRef InSelectedFile)
```

AST · строки 1455–1459

```
1458 Вызывает ISourceControlWindowsModule::Get().OnChangelistFileDoubleClicked().Broadcast(ConvertRelativePathToFull(InSelectedFile))
```

<a id="sym-154616"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffRevisionClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1462 · function

```
void SPlasticSourceControlChangesetsWidget::OnDiffRevisionClicked(FPlasticSourceControlStateRef InSelectedFile)
```

AST · строки 1462–1512

```
1464 Объявляет — const FString AbsolutePath = ConvertRelativePathToFull(InSelectedFile);
1468 Объявляет — TArray<FString> PackageFilenames = TArray<FString>({ AbsolutePath });
1469 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
1470 Вызывает UpdateStatusOperation->SetUpdateHistory(true)
1471 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1472 Если (Provider.Execute(UpdateStatusOperation, PackageFilenames))
1475   Объявляет — FPlasticSourceControlStateRef FileSourceControlState = Provider.GetStateInternal(AbsolutePath);
1477   Если (FileSourceControlState->GetHistorySize() > 0)
1480     Объявляет — int32 SelectedRevisionIndex = ISourceControlState::INVALID_REVISION;
1482     Объявляет — FPlasticSourceControlRevisionRef SelectedRevision = InSelectedFile->History[0];
1483     Цикл — for (int32 i = 0; i < FileSourceControlState->History.Num(); i++)
1485       Объявляет — FPlasticSourceControlRevisionRef Revision = FileSourceControlState->History[i];
1486       Если (Revision->ChangesetNumber == SelectedRevision->ChangesetNumber)
1488         Записывает в SelectedRevisionIndex значение i
1489         Выходит из ближайшего цикла или switch — break;
1495     Если ((SelectedRevisionIndex != ISourceControlState::INVALID_REVISION) && (SelectedRevisionIndex < FileSourceControlState->History.Num() - 1))
1497       Объявляет — const int32 PreviousRevisionIndex = SelectedRevisionIndex + 1;
1499       Объявляет — FRevisionInfo SelectedRevisionInfo;
1500       Объявляет — FPlasticSourceControlRevisionRef SelectedRevision = FileSourceControlState->History[SelectedRevisionIndex];
1501       Объявляет — UObject* SelectedAsset = GetAssetRevisionObject(SelectedRevision, SelectedRevisionInfo);
1503       Объявляет — FRevisionInfo PreviousRevisionInfo;
1504       Объявляет — FPlasticSourceControlRevisionRef PreviousRevision = FileSourceControlState->History[PreviousRevisionIndex];
1505       Объявляет — UObject* PreviousAsset = GetAssetRevisionObject(PreviousRevision, PreviousRevisionInfo);
1507       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1508       Вызывает AssetToolsModule.Get().DiffAssets(PreviousAsset, SelectedAsset, PreviousRevisionInfo, SelectedRevisionInfo)
```

<a id="sym-154617"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffAgainstWorkspaceClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1514 · function

```
void SPlasticSourceControlChangesetsWidget::OnDiffAgainstWorkspaceClicked(FPlasticSourceControlStateRef InSelectedFile)
```

AST · строки 1514–1535

```
1516 Если (InSelectedFile->History.Num() == 0)
1518   Завершает вызов без значения
1522 Объявляет — FRevisionInfo SelectedRevisionInfo;
1523 Объявляет — UObject* SelectedAsset = GetAssetRevisionObject(InSelectedFile, SelectedRevisionInfo);
1526 Объявляет — FRevisionInfo CurrentRevisionInfo;
1527 Объявляет — UObject* CurrentAsset = GetAssetWorkspaceObject(InSelectedFile);
1530 Если (SelectedAsset && CurrentAsset)
1532   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1533   Вызывает AssetToolsModule.Get().DiffAssets(SelectedAsset, CurrentAsset, SelectedRevisionInfo, CurrentRevisionInfo)
```

<a id="sym-154618"></a>

## SaveFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1538 · function

```
bool SaveFile(const FString & Title,const FString & FileTypes,FString & InOutLastPath,const FString & DefaultFile,FString & OutFilename)
```

AST · строки 1538–1564

```
1540 Объявляет — bool bFileChosen = false;
1541 Записывает в OutFilename значение FString()
1543 Объявляет — TArray<FString> OutFilenames;
1544 Записывает в bFileChosen значение FDesktopPlatformModule::Get()->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, InOutLastPath, DefaultFile, FileTypes, EFileDialogFlags::None, OutFilenames )
1554 Записывает в bFileChosen значение (OutFilenames.Num() > 0)
1556 Если (bFileChosen)
1559   Записывает в InOutLastPath значение OutFilenames[0]
1560   Записывает в OutFilename значение OutFilenames[0]
1563 Возвращает bFileChosen
```

<a id="sym-154619"></a>

## SPlasticSourceControlChangesetsWidget::OnSaveRevisionClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1566 · function

```
void SPlasticSourceControlChangesetsWidget::OnSaveRevisionClicked(FPlasticSourceControlStateRef InSelectedFile)
```

AST · строки 1566–1595

```
1568 Вызывает check(InSelectedFile->History.Num() > 0)
1570 Объявляет — FPlasticSourceControlRevisionRef SelectedRevision = InSelectedFile->History[0];
1573 Объявляет — const FString Extension = FPaths::GetExtension(InSelectedFile->LocalFilename);
1574 Объявляет — const FString Filter = FString::Printf(TEXT("Assets (*.%s)|*.%s"), *Extension, *Extension);
1577 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(InSelectedFile->LocalFilename);
1578 Объявляет — const FString ProposedFilename = FString::Printf(TEXT("%s_cs%d.%s"), *BaseFilename, SelectedRevision->ChangesetNumber, *Extension);
1580 Объявляет — FString Filename;
1581 Объявляет — FString LastDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::UNR);
1582 Объявляет — const bool bFileChosen = SaveFile(LOCTEXT("SaveRevisionDialogTitle", "Save Revision").ToString(), Filter, LastDirectory, ProposedFilename, Filename);
1583 Если (bFileChosen)
1585   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::UNR, LastDirectory)
1587   Объявляет — FString AbsolutePath = FPaths::ConvertRelativePathToFull(Filename);
1590   Если (SelectedRevision->Get(AbsolutePath))
1592     Вызывает UE_LOGF(LogSourceControl, Log, "Revision saved to '%ls'", *AbsolutePath)
```

<a id="sym-154620"></a>

## SPlasticSourceControlChangesetsWidget::OnRevertToRevisionClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1597 · function

```
void SPlasticSourceControlChangesetsWidget::OnRevertToRevisionClicked(TArray<FPlasticSourceControlStateRef> InSelectedFiles)
```

AST · строки 1597–1636

```
1599 Вызывает check(InSelectedFiles.Num() > 0)
1600 Вызывает check(InSelectedFiles[0]->History.Num() > 0)
1602 Если (!Notification.IsInProgress())
1605   Вызывает PackageUtils::SaveDirtyPackages()
1607   Объявляет — const TArray<FString> Files = ConvertRelativePathToFull(InSelectedFiles);
1610   Вызывает PackageUtils::UnlinkPackages(Files)
1613   Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1614   Объявляет — TSharedRef<FPlasticRevertToRevision, ESPMode::ThreadSafe> RevertToRevisionOperation = ISourceControlOperation::Create<FPlasticRevertToRevision>();
1615   Объявляет — FPlasticSourceControlRevisionRef SelectedRevision = InSelectedFiles[0]->History[0];
1616   Записывает в RevertToRevisionOperation->ChangesetId значение SelectedRevision->ChangesetNumber
1617   Объявляет — const ECommandResult::Type Result = Provider.Execute(RevertToRevisionOperation, Files, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnRevertToRevisionOperationComplete));
1618   Если (Result == ECommandResult::Succeeded)
1621     Вызывает Notification.DisplayInProgress(RevertToRevisionOperation->GetInProgressString())
1622     Вызывает StartRefreshStatus()
1624   Иначе
1627     Вызывает FNotification::DisplayFailure(RevertToRevisionOperation.Get())
1630 Иначе
1632   Объявляет — FMessageLog SourceControlLog("SourceControl");
1633   Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
1634   Вызывает SourceControlLog.Notify()
```

<a id="sym-154621"></a>

## SPlasticSourceControlChangesetsWidget::OnShowHistoryClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1638 · function

```
void SPlasticSourceControlChangesetsWidget::OnShowHistoryClicked(TArray<FPlasticSourceControlStateRef> InSelectedFiles)
```

AST · строки 1638–1642

```
1641 Вызывает FSourceControlWindows::DisplayRevisionHistory(ConvertRelativePathToFull(InSelectedFiles))
```

<a id="sym-154622"></a>

## SPlasticSourceControlChangesetsWidget::SelectActors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1647 · function

```
void SPlasticSourceControlChangesetsWidget::SelectActors(const TArray<FAssetData> InActorsToSelect)
```

AST · строки 1647–1669

```
1649 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectActorsFromChangelist", "Select Actor(s)"));
1650 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
1651 Вызывает check(CurrentWorld)
1653 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
1654 Объявляет — bool bNotify = false;
1655 Объявляет — const bool bDeselectBSPSurfs = true;
1656 Вызывает GEditor->SelectNone(bNotify, bDeselectBSPSurfs)
1658 Перебор — for (const FAssetData& ActorToSelect : InActorsToSelect)
1660   Если (AActor* Actor = Cast<AActor>(ActorToSelect.FastGetAsset()))
1662     Объявляет — const bool bSelected = true;
1663     Вызывает GEditor->SelectActor(Actor, bSelected, bNotify)
1667 Записывает в bNotify значение true
1668 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(bNotify)
```

<a id="sym-154623"></a>

## SPlasticSourceControlChangesetsWidget::FocusActors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1671 · function

```
void SPlasticSourceControlChangesetsWidget::FocusActors(const TArray<FAssetData> InActorToFocus)
```

AST · строки 1671–1694

```
1673 Объявляет — FBox FocusBounds(EForceInit::ForceInit);
1674 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
1675 Вызывает check(CurrentWorld)
1676 Перебор — for (const FAssetData& ActorToFocus : InActorToFocus)
1678   Если (TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(ActorToFocus))
1680     Объявляет — const FBox EditorBounds = ActorDesc->GetEditorBounds();
1681     Если (EditorBounds.IsValid)
1683       Обновляет FocusBounds операцией += с EditorBounds
1688 Если (FocusBounds.IsValid)
1690   Объявляет — const bool bActiveViewportOnly = true;
1691   Объявляет — const float TimeInSeconds = 0.5f;
1692   Вызывает GEditor->MoveViewportCamerasToBox(FocusBounds, bActiveViewportOnly, TimeInSeconds)
```

<a id="sym-154624"></a>

## SPlasticSourceControlChangesetsWidget::BrowseToAssets

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1696 · function

```
void SPlasticSourceControlChangesetsWidget::BrowseToAssets(const TArray<FAssetData> InAssets)
```

AST · строки 1696–1699

```
1698 Вызывает GEditor->SyncBrowserToObjects(const_cast<TArray<FAssetData>&>(InAssets))
```

<a id="sym-154625"></a>

## SPlasticSourceControlChangesetsWidget::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1701 · function

```
void SPlasticSourceControlChangesetsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1701–1735

```
1703 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
1705   Завершает вызов без значения
1711 Если (ISourceControlModule::Get().IsEnabled() && !bSourceControlAvailable && ISourceControlModule::Get().GetProvider().IsAvailable())
1713   Записывает в bSourceControlAvailable значение true
1714   Записывает в bShouldRefresh значение true
1718 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1719 Если (CurrentTime - LastRefreshTime > (10 * 60))
1721   Записывает в bShouldRefresh значение true
1724 Если (bShouldRefresh)
1726   Вызывает RequestChangesetsRefresh()
1727   Записывает в LastRefreshTime значение CurrentTime
1728   Записывает в bShouldRefresh значение false
1731 Если (bIsRefreshing)
1733   Вызывает TickRefreshStatus(InDeltaTime)
```

<a id="sym-154626"></a>

## SPlasticSourceControlChangesetsWidget::StartRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1737 · function

```
void SPlasticSourceControlChangesetsWidget::StartRefreshStatus()
```

AST · строки 1737–1744

```
1739 Если (!bIsRefreshing)
1741   Записывает в bIsRefreshing значение true
1742   Записывает в RefreshStatusStartSecs значение FPlatformTime::Seconds()
```

<a id="sym-154627"></a>

## SPlasticSourceControlChangesetsWidget::TickRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1746 · function

```
void SPlasticSourceControlChangesetsWidget::TickRefreshStatus(double InDeltaTime)
```

AST · строки 1746–1750

```
1748 Объявляет — const int32 RefreshStatusTimeElapsed = static_cast<int32>(FPlatformTime::Seconds() - RefreshStatusStartSecs);
1749 Записывает в RefreshStatus значение FText::Format(LOCTEXT("PlasticSourceControl_RefreshChangesets", "Refreshing changesets... ({0} s)"), FText::AsNumber(RefreshStatusTimeElapsed))
```

<a id="sym-154628"></a>

## SPlasticSourceControlChangesetsWidget::EndRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1752 · function

```
void SPlasticSourceControlChangesetsWidget::EndRefreshStatus()
```

AST · строки 1752–1756

```
1754 Записывает в bIsRefreshing значение false
1755 Записывает в RefreshStatus значение FText::GetEmpty()
```

<a id="sym-154629"></a>

## SPlasticSourceControlChangesetsWidget::RequestChangesetsRefresh

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1758 · function

```
void SPlasticSourceControlChangesetsWidget::RequestChangesetsRefresh()
```

AST · строки 1758–1775

```
1760 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
1762   Завершает вызов без значения
1765 Вызывает StartRefreshStatus()
1767 Объявляет — TSharedRef<FPlasticGetChangesets, ESPMode::ThreadSafe> GetChangesetsOperation = ISourceControlOperation::Create<FPlasticGetChangesets>();
1768 Если (FromDateInDays > -1)
1770   Записывает в GetChangesetsOperation->FromDate значение FDateTime::Now() - FTimespan::FromDays(FromDateInDays)
1773 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1774 Вызывает Provider.Execute(GetChangesetsOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnGetChangesetsOperationComplete))
```

<a id="sym-154630"></a>

## SPlasticSourceControlChangesetsWidget::RequestGetChangesetFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1777 · function

```
void SPlasticSourceControlChangesetsWidget::RequestGetChangesetFiles(const FPlasticSourceControlChangesetPtr & InSelectedChangeset)
```

AST · строки 1777–1790

```
1779 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
1781   Завершает вызов без значения
1784 Вызывает StartRefreshStatus()
1786 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
1787 Объявляет — TSharedRef<FPlasticGetChangesetFiles, ESPMode::ThreadSafe> GetChangesetFilesOperation = ISourceControlOperation::Create<FPlasticGetChangesetFiles>();
1788 Записывает в GetChangesetFilesOperation->Changeset значение InSelectedChangeset
1789 Вызывает Provider.Execute(GetChangesetFilesOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlChangesetsWidget::OnGetChangesetFilesOperationComplete))
```

<a id="sym-154631"></a>

## SPlasticSourceControlChangesetsWidget::OnGetChangesetsOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1792 · function

```
void SPlasticSourceControlChangesetsWidget::OnGetChangesetsOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1792–1801

```
1794 Объявляет — TSharedRef<FPlasticGetChangesets, ESPMode::ThreadSafe> GetChangesetsOperation = StaticCastSharedRef<FPlasticGetChangesets>(InOperation);
1795 Записывает в SourceControlChangesets значение MoveTemp(GetChangesetsOperation->Changesets)
1797 Записывает в CurrentChangesetId значение FPlasticSourceControlModule::Get().GetProvider().GetChangesetNumber()
1799 Вызывает EndRefreshStatus()
1800 Вызывает OnChangesetsRefreshUI()
```

<a id="sym-154632"></a>

## SPlasticSourceControlChangesetsWidget::OnGetChangesetFilesOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1803 · function

```
void SPlasticSourceControlChangesetsWidget::OnGetChangesetFilesOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1803–1810

```
1805 Объявляет — TSharedRef<FPlasticGetChangesetFiles, ESPMode::ThreadSafe> GetChangesetFilesOperation = StaticCastSharedRef<FPlasticGetChangesetFiles>(InOperation);
1806 Записывает в GetChangesetFilesOperation->Changeset->Files значение MoveTemp(GetChangesetFilesOperation->Files)
1808 Вызывает EndRefreshStatus()
1809 Вызывает OnFilesRefreshUI()
```

<a id="sym-154633"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1812 · function

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1812–1826

```
1814 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::OnSwitchToBranchOperationComplete)
1817 Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> SwitchToBranchOperation = StaticCastSharedRef<FPlasticSwitch>(InOperation);
1818 Вызывает PackageUtils::ReloadPackages(SwitchToBranchOperation->UpdatedFiles)
1821 Записывает в bShouldRefresh значение true
1823 Вызывает Notification.RemoveInProgress()
1825 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154634"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1828 · function

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1828–1850

```
1830 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete)
1833 Если (!FPlasticSourceControlModule::Get().GetProvider().IsPartialWorkspace())
1835   Объявляет — TSharedRef<FPlasticSwitch, ESPMode::ThreadSafe> SwitchToChangesetOperation = StaticCastSharedRef<FPlasticSwitch>(InOperation);
1836   Вызывает PackageUtils::ReloadPackages(SwitchToChangesetOperation->UpdatedFiles)
1838 Иначе
1840   Объявляет — TSharedRef<FPlasticSyncAll, ESPMode::ThreadSafe> UpdateToChangesetOperation = StaticCastSharedRef<FPlasticSyncAll>(InOperation);
1841   Вызывает PackageUtils::ReloadPackages(UpdateToChangesetOperation->UpdatedFiles)
1845 Записывает в bShouldRefresh значение true
1847 Вызывает Notification.RemoveInProgress()
1849 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154635"></a>

## SPlasticSourceControlChangesetsWidget::OnRevertToRevisionOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1852 · function

```
void SPlasticSourceControlChangesetsWidget::OnRevertToRevisionOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 1852–1863

```
1854 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlChangesetsWidget::OnRevertToRevisionOperationComplete)
1857 Объявляет — TSharedRef<FPlasticRevertToRevision, ESPMode::ThreadSafe> RevertToRevisionOperation = StaticCastSharedRef<FPlasticRevertToRevision>(InOperation);
1858 Вызывает PackageUtils::ReloadPackages(RevertToRevisionOperation->UpdatedFiles)
1860 Вызывает Notification.RemoveInProgress()
1862 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154636"></a>

## SPlasticSourceControlChangesetsWidget::OnSourceControlProviderChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1865 · function

```
void SPlasticSourceControlChangesetsWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 1865–1884

```
1867 Записывает в bSourceControlAvailable значение NewProvider.IsAvailable()
1868 Записывает в bShouldRefresh значение true
1870 Если (&NewProvider != &OldProvider)
1872   Вызывает ChangesetRows.Reset()
1873   Если (ChangesetsListView)
1875     Вызывает ChangesetsListView->RequestListRefresh()
1878   Вызывает FileRows.Reset()
1879   Если (FilesListView)
1881     Вызывает FilesListView->RequestListRefresh()
```

<a id="sym-154637"></a>

## SPlasticSourceControlChangesetsWidget::HandleSourceControlStateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1886 · function

```
void SPlasticSourceControlChangesetsWidget::HandleSourceControlStateChanged()
```

AST · строки 1886–1897

```
1888 Записывает в bShouldRefresh значение true
1889 Если (ChangesetsListView)
1891   Вызывает ChangesetsListView->RequestListRefresh()
1893 Если (FilesListView)
1895   Вызывает FilesListView->RequestListRefresh()
```

<a id="sym-154638"></a>

## SPlasticSourceControlChangesetsWidget::OnSelectionChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1900 · function

```
void SPlasticSourceControlChangesetsWidget::OnSelectionChanged(FPlasticSourceControlChangesetPtr InSelectedChangeset,ESelectInfo::Type SelectInfo)
```

AST · строки 1900–1914

```
1902 Записывает в SourceSelectedChangeset значение InSelectedChangeset
1904 Если (InSelectedChangeset.IsValid() && SourceSelectedChangeset->Files.Num() == 0)
1907   Вызывает RequestGetChangesetFiles(SourceSelectedChangeset)
1909 Иначе
1912   Вызывает OnFilesRefreshUI()
```

<a id="sym-154639"></a>

## SPlasticSourceControlChangesetsWidget::OnItemDoubleClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1916 · function

```
void SPlasticSourceControlChangesetsWidget::OnItemDoubleClicked(FPlasticSourceControlChangesetRef InSelectedChangeset)
```

Передаёт управление OnDiffChangesetClicked с аргументами InSelectedChangeset. Сам вызов записан как отдельная инструкция.

AST · строки 1916–1919

```
1918 Вызывает OnDiffChangesetClicked(InSelectedChangeset)
```

<a id="sym-154640"></a>

## SPlasticSourceControlChangesetsWidget::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.cpp, строка 1921 · function

```
FReply SPlasticSourceControlChangesetsWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1921–1952

```
1923 Если (InKeyEvent.GetKey() == EKeys::F5)
1926   Записывает в bShouldRefresh значение true
1927   Возвращает FReply::Handled()
1929 Иначе
1929   Если (InKeyEvent.GetKey() == EKeys::Enter)
1932     Если (ChangesetsListView && FilesListView)
1934       Объявляет — const TArray<FPlasticSourceControlStateRef> SelectedFiles = FilesListView->GetSelectedItems();
1935       Если (SelectedFiles.Num() == 1)
1937         Вызывает OnDiffRevisionClicked(SelectedFiles[0])
1939       Иначе
1941         Объявляет — const TArray<FPlasticSourceControlChangesetRef> SelectedChangesets = ChangesetsListView->GetSelectedItems();
1942         Если (SelectedChangesets.Num() == 1)
1944           Вызывает OnDiffChangesetClicked(SelectedChangesets[0])
1948     Возвращает FReply::Handled()
1951 Возвращает FReply::Unhandled()
```

<a id="sym-154641"></a>

## SPlasticSourceControlChangesetsWidget::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 29 · function

```
SPlasticSourceControlChangesetsWidget::SLATE_BEGIN_ARGS(SPlasticSourceControlChangesetsWidget)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-154642"></a>

## SPlasticSourceControlChangesetsWidget::SLATE_END_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 30 · prototype

```
SPlasticSourceControlChangesetsWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-154643"></a>

## SPlasticSourceControlChangesetsWidget::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 34 · prototype

```
void SPlasticSourceControlChangesetsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0155.md#sym-154625)

<a id="sym-154644"></a>

## SPlasticSourceControlChangesetsWidget::CreateToolBar

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 37 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::CreateToolBar()
```

[Разбор связанной реализации](symbols-0155.md#sym-154549)

<a id="sym-154645"></a>

## SPlasticSourceControlChangesetsWidget::CreateChangesetsListView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 38 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::CreateChangesetsListView()
```

[Разбор связанной реализации](symbols-0155.md#sym-154551)

<a id="sym-154646"></a>

## SPlasticSourceControlChangesetsWidget::CreateFilesListView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 39 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::CreateFilesListView()
```

[Разбор связанной реализации](symbols-0155.md#sym-154553)

<a id="sym-154647"></a>

## SPlasticSourceControlChangesetsWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 41 · prototype

```
TSharedRef<ITableRow> SPlasticSourceControlChangesetsWidget::OnGenerateRow(FPlasticSourceControlChangesetRef InChangeset,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0155.md#sym-154556)

<a id="sym-154648"></a>

## SPlasticSourceControlChangesetsWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 42 · prototype

```
TSharedRef<ITableRow> SPlasticSourceControlChangesetsWidget::OnGenerateRow(FPlasticSourceControlStateRef InChangeset,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0155.md#sym-154558)

<a id="sym-154649"></a>

## SPlasticSourceControlChangesetsWidget::OnHiddenColumnsListChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 43 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0155.md#sym-154560)

<a id="sym-154650"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 45 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnChangesetsSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0155.md#sym-154561)

<a id="sym-154651"></a>

## SPlasticSourceControlChangesetsWidget::OnFilesSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 46 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnFilesSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0155.md#sym-154562)

<a id="sym-154652"></a>

## SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 47 · prototype

```
void SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings(const FPlasticSourceControlChangeset & InItem,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0155.md#sym-154563)

<a id="sym-154653"></a>

## SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 48 · prototype

```
void SPlasticSourceControlChangesetsWidget::PopulateItemSearchStrings(const FPlasticSourceControlState & InItem,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0155.md#sym-154564)

<a id="sym-154654"></a>

## SPlasticSourceControlChangesetsWidget::BuildFromDateDropDownMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 50 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlChangesetsWidget::BuildFromDateDropDownMenu()
```

[Разбор связанной реализации](symbols-0155.md#sym-154566)

<a id="sym-154655"></a>

## SPlasticSourceControlChangesetsWidget::OnFromDateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 51 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnFromDateChanged(int32 InFromDateInDays)
```

[Разбор связанной реализации](symbols-0155.md#sym-154565)

<a id="sym-154656"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 53 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnChangesetsRefreshUI()
```

[Разбор связанной реализации](symbols-0155.md#sym-154567)

<a id="sym-154657"></a>

## SPlasticSourceControlChangesetsWidget::OnFilesRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 54 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnFilesRefreshUI()
```

[Разбор связанной реализации](symbols-0155.md#sym-154569)

<a id="sym-154658"></a>

## SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 56 · prototype

```
EColumnSortPriority::Type SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortPriority(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154570)

<a id="sym-154659"></a>

## SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 57 · prototype

```
EColumnSortMode::Type SPlasticSourceControlChangesetsWidget::GetChangesetsColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154571)

<a id="sym-154660"></a>

## SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 58 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnChangesetsColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0155.md#sym-154572)

<a id="sym-154661"></a>

## SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 60 · prototype

```
EColumnSortPriority::Type SPlasticSourceControlChangesetsWidget::GetFilesColumnSortPriority(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154582)

<a id="sym-154662"></a>

## SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 61 · prototype

```
EColumnSortMode::Type SPlasticSourceControlChangesetsWidget::GetFilesColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154583)

<a id="sym-154663"></a>

## SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 62 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnFilesColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0155.md#sym-154584)

<a id="sym-154664"></a>

## SPlasticSourceControlChangesetsWidget::SortChangesetsView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 64 · prototype

```
void SPlasticSourceControlChangesetsWidget::SortChangesetsView()
```

[Разбор связанной реализации](symbols-0155.md#sym-154573)

<a id="sym-154665"></a>

## SPlasticSourceControlChangesetsWidget::SortFilesView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 65 · prototype

```
void SPlasticSourceControlChangesetsWidget::SortFilesView()
```

[Разбор связанной реализации](symbols-0155.md#sym-154585)

<a id="sym-154666"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 67 · prototype

```
TSharedPtr<SWidget> SPlasticSourceControlChangesetsWidget::OnOpenChangesetContextMenu()
```

[Разбор связанной реализации](symbols-0155.md#sym-154592)

<a id="sym-154667"></a>

## SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 68 · prototype

```
TSharedPtr<SWidget> SPlasticSourceControlChangesetsWidget::OnOpenFileContextMenu()
```

[Разбор связанной реализации](symbols-0155.md#sym-154601)

<a id="sym-154668"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffChangesetClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 70 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnDiffChangesetClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154605)

<a id="sym-154669"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffChangesetsClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 71 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnDiffChangesetsClicked(TArray<FPlasticSourceControlChangesetRef> InSelectedChangesets)
```

[Разбор связанной реализации](symbols-0155.md#sym-154606)

<a id="sym-154670"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 72 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnDiffBranchClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154607)

<a id="sym-154671"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToBranchClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 73 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToBranchClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154608)

<a id="sym-154672"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 74 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetClicked(FPlasticSourceControlChangesetPtr InSelectedChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154609)

<a id="sym-154673"></a>

## SPlasticSourceControlChangesetsWidget::OnLocateFileClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 75 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnLocateFileClicked(FPlasticSourceControlStateRef InSelectedFile)
```

[Разбор связанной реализации](symbols-0155.md#sym-154615)

<a id="sym-154674"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffRevisionClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 76 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnDiffRevisionClicked(FPlasticSourceControlStateRef InSelectedFile)
```

[Разбор связанной реализации](symbols-0155.md#sym-154616)

<a id="sym-154675"></a>

## SPlasticSourceControlChangesetsWidget::OnDiffAgainstWorkspaceClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 77 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnDiffAgainstWorkspaceClicked(FPlasticSourceControlStateRef InSelectedFile)
```

[Разбор связанной реализации](symbols-0155.md#sym-154617)

<a id="sym-154676"></a>

## SPlasticSourceControlChangesetsWidget::OnSaveRevisionClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 78 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSaveRevisionClicked(FPlasticSourceControlStateRef InSelectedFile)
```

[Разбор связанной реализации](symbols-0155.md#sym-154619)

<a id="sym-154677"></a>

## SPlasticSourceControlChangesetsWidget::OnRevertToRevisionClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 79 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnRevertToRevisionClicked(TArray<FPlasticSourceControlStateRef> InSelectedFiles)
```

[Разбор связанной реализации](symbols-0155.md#sym-154620)

<a id="sym-154678"></a>

## SPlasticSourceControlChangesetsWidget::OnShowHistoryClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 80 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnShowHistoryClicked(TArray<FPlasticSourceControlStateRef> InSelectedFiles)
```

[Разбор связанной реализации](symbols-0155.md#sym-154621)

<a id="sym-154679"></a>

## SPlasticSourceControlChangesetsWidget::SelectActors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 82 · prototype

```
void SPlasticSourceControlChangesetsWidget::SelectActors(const TArray<FAssetData> ActorsToSelect)
```

[Разбор связанной реализации](symbols-0155.md#sym-154622)

<a id="sym-154680"></a>

## SPlasticSourceControlChangesetsWidget::FocusActors

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 83 · prototype

```
void SPlasticSourceControlChangesetsWidget::FocusActors(const TArray<FAssetData> ActorToFocus)
```

[Разбор связанной реализации](symbols-0155.md#sym-154623)

<a id="sym-154681"></a>

## SPlasticSourceControlChangesetsWidget::BrowseToAssets

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 84 · prototype

```
void SPlasticSourceControlChangesetsWidget::BrowseToAssets(const TArray<FAssetData> Assets)
```

[Разбор связанной реализации](symbols-0155.md#sym-154624)

<a id="sym-154682"></a>

## SPlasticSourceControlChangesetsWidget::StartRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 86 · prototype

```
void SPlasticSourceControlChangesetsWidget::StartRefreshStatus()
```

[Разбор связанной реализации](symbols-0155.md#sym-154626)

<a id="sym-154683"></a>

## SPlasticSourceControlChangesetsWidget::TickRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 87 · prototype

```
void SPlasticSourceControlChangesetsWidget::TickRefreshStatus(double InDeltaTime)
```

[Разбор связанной реализации](symbols-0155.md#sym-154627)

<a id="sym-154684"></a>

## SPlasticSourceControlChangesetsWidget::EndRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 88 · prototype

```
void SPlasticSourceControlChangesetsWidget::EndRefreshStatus()
```

[Разбор связанной реализации](symbols-0155.md#sym-154628)

<a id="sym-154685"></a>

## SPlasticSourceControlChangesetsWidget::RequestChangesetsRefresh

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 90 · prototype

```
void SPlasticSourceControlChangesetsWidget::RequestChangesetsRefresh()
```

[Разбор связанной реализации](symbols-0155.md#sym-154629)

<a id="sym-154686"></a>

## SPlasticSourceControlChangesetsWidget::RequestGetChangesetFiles

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 91 · prototype

```
void SPlasticSourceControlChangesetsWidget::RequestGetChangesetFiles(const FPlasticSourceControlChangesetPtr & InSelectedChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154630)

<a id="sym-154687"></a>

## SPlasticSourceControlChangesetsWidget::OnGetChangesetsOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 94 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnGetChangesetsOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154631)

Комментарий исходника

```
Source control callbacks
```

<a id="sym-154688"></a>

## SPlasticSourceControlChangesetsWidget::OnGetChangesetFilesOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 95 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnGetChangesetFilesOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154632)

<a id="sym-154689"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToBranchOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 96 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToBranchOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154633)

<a id="sym-154690"></a>

## SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 97 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSwitchToChangesetOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154634)

<a id="sym-154691"></a>

## SPlasticSourceControlChangesetsWidget::OnRevertToRevisionOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 98 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnRevertToRevisionOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154635)

<a id="sym-154692"></a>

## SPlasticSourceControlChangesetsWidget::OnSourceControlProviderChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 99 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0155.md#sym-154636)

<a id="sym-154693"></a>

## SPlasticSourceControlChangesetsWidget::HandleSourceControlStateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 102 · prototype

```
void SPlasticSourceControlChangesetsWidget::HandleSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-0155.md#sym-154637)

Комментарий исходника

```
Delegate handler for when source control state changes
```

<a id="sym-154694"></a>

## SPlasticSourceControlChangesetsWidget::OnSelectionChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 104 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnSelectionChanged(FPlasticSourceControlChangesetPtr InSelectedChangeset,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0155.md#sym-154638)

<a id="sym-154695"></a>

## SPlasticSourceControlChangesetsWidget::OnItemDoubleClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 107 · prototype

```
void SPlasticSourceControlChangesetsWidget::OnItemDoubleClicked(FPlasticSourceControlChangesetRef InChangeset)
```

[Разбор связанной реализации](symbols-0155.md#sym-154639)

Комментарий исходника

```
Double click to diff the selected changeset
```

<a id="sym-154696"></a>

## SPlasticSourceControlChangesetsWidget::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlChangesetsWidget.h, строка 110 · prototype

```
FReply SPlasticSourceControlChangesetsWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0155.md#sym-154640)

Комментарий исходника

```
Interpret F5 and Enter keys
```

<a id="sym-154697"></a>

## SPlasticSourceControlCreateBranch::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 20 · function

```
void SPlasticSourceControlCreateBranch::Construct(const FArguments & InArgs)
```

AST · строки 20–154

```
22 Записывает в BranchesWidget значение InArgs._BranchesWidget
23 Записывает в ParentWindow значение InArgs._ParentWindow
24 Записывает в ParentBranchName значение InArgs._ParentBranchName
26 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("PlasticCreateBrancheDetails", "Create a new child branch from last changeset on branch {0}"), FText::FromString(ParentBranchName))) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PlasticCreateBrancheNameTooltip", "Enter a name for the new branch to create")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("PlasticCreateBrancheNameLabel", "Branch name:")) ] +SHorizontalBox::Slot() .FillWidth(6.0f) [ SAssignNew(BranchNameTextBox, SEditableTextBox) .HintText(LOCTEXT("PlasticCreateBrancheNameHint", "Name of the new branch")) .OnTextChanged_Lambda([this](const FText& InText) { NewBranchName = InText.ToString(); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { NewBranchName = InText.ToString(); if (TextCommitType == ETextCommit::OnEnter) { CreateClicked(); } }) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PlasticCreateBrancheCommentTooltip", "Enter optional comments for the new branch")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("PlasticCreateBrancheCommentLabel", "Comments:")) ] +SHorizontalBox::Slot() .FillWidth(6.0f) [ SNew(SBox) .MinDesiredHeight(120.0f) .WidthOverride(520.0f) [ SNew(SMultiLineEditableTextBox) .AutoWrapText(true) .HintText(LOCTEXT("PlasticCreateBrancheCommentHing", "Comments for the new branch")) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { NewBranchComment = InText.ToString(); }) ] ] ] // Option to switch workspace to this branch +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bSwitchWorkspace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SPlasticSourceControlCreateBranch::OnCheckedSwitchWorkspace) [ SNew(STextBlock) .Text(LOCTEXT("PlasticSwitchWorkspace", "Switch workspace to this branch")) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Create", "Create")) .IsEnabled(this, &SPlasticSourceControlCreateBranch::CanCreateBranch) .ToolTipText(this, &SPlasticSourceControlCreateBranch::CreateButtonTooltip) .OnClicked(this, &SPlasticSourceControlCreateBranch::CreateClicked) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SPlasticSourceControlCreateBranch::CancelClicked) ] ] ]
153 Вызывает ParentWindow.Pin()->SetWidgetToFocusOnActivate(BranchNameTextBox)
```

<a id="sym-154698"></a>

## SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 61 · function

```
SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0102(const FText& InText)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this]
62 Записывает в NewBranchName значение InText.ToString()
```

<a id="sym-154699"></a>

## SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 65 · function

```
SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0202(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 65–71

```
64 Захват лямбды — [this]
66 Записывает в NewBranchName значение InText.ToString()
67 Если (TextCommitType == ETextCommit::OnEnter)
69   Вызывает CreateClicked()
```

<a id="sym-154700"></a>

## SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 98 · function

```
SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0302(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Записывает в NewBranchComment значение InText.ToString()
```

<a id="sym-154701"></a>

## SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 115 · function

```
SPlasticSourceControlCreateBranch::Construct::__anon976b95ff0402()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this]
115 Возвращает bSwitchWorkspace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-154702"></a>

## SPlasticSourceControlCreateBranch::OnCheckedSwitchWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 156 · function

```
void SPlasticSourceControlCreateBranch::OnCheckedSwitchWorkspace(ECheckBoxState InState)
```

AST · строки 156–159

```
158 Записывает в bSwitchWorkspace значение (InState == ECheckBoxState::Checked)
```

<a id="sym-154703"></a>

## SPlasticSourceControlCreateBranch::CanCreateBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 162 · function

```
bool SPlasticSourceControlCreateBranch::CanCreateBranch() const
```

AST · строки 162–170

```
164 Если (NewBranchName.IsEmpty())
166   Возвращает false
169 Возвращает SPlasticSourceControlBranchesWidget::IsBranchNameValid(NewBranchName)
```

<a id="sym-154704"></a>

## SPlasticSourceControlCreateBranch::CreateButtonTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 172 · function

```
FText SPlasticSourceControlCreateBranch::CreateButtonTooltip() const
```

AST · строки 172–186

```
174 Если (NewBranchName.IsEmpty())
176   Возвращает LOCTEXT("CreateEmpty_Tooltip", "Enter a name for the new branch.")
179 Если (!SPlasticSourceControlBranchesWidget::IsBranchNameValid(NewBranchName))
181   Возвращает LOCTEXT("CreateInvalid_Tooltip", "Branch name cannot contain any of the following characters: @#/:\"?'\\n\\r\\t")
184 Возвращает FText::Format(LOCTEXT("CreateBranch_Tooltip", "Create branch {0}."), FText::FromString(ParentBranchName + TEXT("/") + NewBranchName))
```

<a id="sym-154705"></a>

## SPlasticSourceControlCreateBranch::CreateClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 188 · function

```
FReply SPlasticSourceControlCreateBranch::CreateClicked()
```

AST · строки 188–201

```
190 Если (TSharedPtr<SPlasticSourceControlBranchesWidget> Branches = BranchesWidget.Pin())
192   Вызывает Branches->CreateBranch(ParentBranchName, NewBranchName, NewBranchComment, bSwitchWorkspace)
195 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
197   Вызывает ParentWindowPin->RequestDestroyWindow()
200 Возвращает FReply::Handled()
```

<a id="sym-154706"></a>

## SPlasticSourceControlCreateBranch::CancelClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 203 · function

```
FReply SPlasticSourceControlCreateBranch::CancelClicked()
```

AST · строки 203–211

```
205 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
207   Вызывает ParentWindowPin->RequestDestroyWindow()
210 Возвращает FReply::Handled()
```

<a id="sym-154707"></a>

## SPlasticSourceControlCreateBranch::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.cpp, строка 213 · function

```
FReply SPlasticSourceControlCreateBranch::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 213–222

```
215 Если (InKeyEvent.GetKey() == EKeys::Escape)
218   Возвращает CancelClicked()
221 Возвращает FReply::Unhandled()
```

<a id="sym-154708"></a>

## SPlasticSourceControlCreateBranch::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 19 · function

```
SPlasticSourceControlCreateBranch::SLATE_BEGIN_ARGS(SPlasticSourceControlCreateBranch)
```

AST · строки 19–23

```
20 Инициализирует — : _BranchesWidget() , _ParentWindow() , _ParentBranchName()
23 Пустое тело функции.
```

<a id="sym-154709"></a>

## SPlasticSourceControlCreateBranch::SLATE_ARGUMENT

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 25 · prototype

```
SPlasticSourceControlCreateBranch::SLATE_ARGUMENT(TSharedPtr<SPlasticSourceControlBranchesWidget>,BranchesWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-154710"></a>

## SPlasticSourceControlCreateBranch::OnCheckedSwitchWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 34 · prototype

```
void SPlasticSourceControlCreateBranch::OnCheckedSwitchWorkspace(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154702)

<a id="sym-154711"></a>

## SPlasticSourceControlCreateBranch::CanCreateBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 36 · prototype

```
bool SPlasticSourceControlCreateBranch::CanCreateBranch() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154703)

<a id="sym-154712"></a>

## SPlasticSourceControlCreateBranch::CreateButtonTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 37 · prototype

```
FText SPlasticSourceControlCreateBranch::CreateButtonTooltip() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154704)

<a id="sym-154713"></a>

## SPlasticSourceControlCreateBranch::CreateClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 39 · prototype

```
FReply SPlasticSourceControlCreateBranch::CreateClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154705)

<a id="sym-154714"></a>

## SPlasticSourceControlCreateBranch::CancelClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 40 · prototype

```
FReply SPlasticSourceControlCreateBranch::CancelClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154706)

<a id="sym-154715"></a>

## SPlasticSourceControlCreateBranch::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlCreateBranch.h, строка 43 · prototype

```
FReply SPlasticSourceControlCreateBranch::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0155.md#sym-154707)

Комментарий исходника

```
Interpret Escape as Cancel
```

<a id="sym-154716"></a>

## SPlasticSourceControlDeleteBranches::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.cpp, строка 18 · function

```
void SPlasticSourceControlDeleteBranches::Construct(const FArguments & InArgs)
```

AST · строки 18–94

```
20 Записывает в BranchesWidget значение InArgs._BranchesWidget
21 Записывает в ParentWindow значение InArgs._ParentWindow
22 Записывает в BranchNames значение InArgs._BranchNames
24 Объявляет — FString Branches;
25 Цикл — for (int32 i = 0; i < FMath::Min(BranchNames.Num(), 10); i++)
27   Объявляет — const FString& BranchName = BranchNames[i];
28   Обновляет Branches операцией += с BranchName + TEXT("\n")
29   Если (i == 9 && BranchNames.Num() > 10)
31     Обновляет Branches операцией += с FString::Printf(TEXT("... and %d others."), BranchNames.Num() - 10)
35 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(BranchNames.Num() == 1 ? LOCTEXT("PlasticDeleteBranchDetails", "You are about to delete 1 branch:") : FText::Format(LOCTEXT("PlasticDeleteBranchesDetails", "You are about to delete {0} branches:"), FText::AsNumber(BranchNames.Num()))) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(Branches)) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(DeleteButtonPtr, SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Delete", "Delete")) .OnClicked(this, &SPlasticSourceControlDeleteBranches::DeleteClicked) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SPlasticSourceControlDeleteBranches::CancelClicked) ] ] ]
93 Вызывает ParentWindow.Pin()->SetWidgetToFocusOnActivate(DeleteButtonPtr)
```

<a id="sym-154717"></a>

## SPlasticSourceControlDeleteBranches::DeleteClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.cpp, строка 96 · function

```
FReply SPlasticSourceControlDeleteBranches::DeleteClicked()
```

AST · строки 96–109

```
98 Если (TSharedPtr<SPlasticSourceControlBranchesWidget> Branches = BranchesWidget.Pin())
100   Вызывает Branches->DeleteBranches(BranchNames)
103 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
105   Вызывает ParentWindowPin->RequestDestroyWindow()
108 Возвращает FReply::Handled()
```

<a id="sym-154718"></a>

## SPlasticSourceControlDeleteBranches::CancelClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.cpp, строка 111 · function

```
FReply SPlasticSourceControlDeleteBranches::CancelClicked()
```

AST · строки 111–119

```
113 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
115   Вызывает ParentWindowPin->RequestDestroyWindow()
118 Возвращает FReply::Handled()
```

<a id="sym-154719"></a>

## SPlasticSourceControlDeleteBranches::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.cpp, строка 121 · function

```
FReply SPlasticSourceControlDeleteBranches::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 121–130

```
123 Если (InKeyEvent.GetKey() == EKeys::Escape)
126   Возвращает CancelClicked()
129 Возвращает FReply::Unhandled()
```

<a id="sym-154720"></a>

## SPlasticSourceControlDeleteBranches::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.h, строка 18 · function

```
SPlasticSourceControlDeleteBranches::SLATE_BEGIN_ARGS(SPlasticSourceControlDeleteBranches)
```

AST · строки 18–22

```
19 Инициализирует — : _BranchesWidget() , _ParentWindow() , _BranchNames()
22 Пустое тело функции.
```

<a id="sym-154721"></a>

## SPlasticSourceControlDeleteBranches::SLATE_ARGUMENT

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.h, строка 24 · prototype

```
SPlasticSourceControlDeleteBranches::SLATE_ARGUMENT(TSharedPtr<SPlasticSourceControlBranchesWidget>,BranchesWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-154722"></a>

## SPlasticSourceControlDeleteBranches::DeleteClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.h, строка 33 · prototype

```
FReply SPlasticSourceControlDeleteBranches::DeleteClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154717)

<a id="sym-154723"></a>

## SPlasticSourceControlDeleteBranches::CancelClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.h, строка 34 · prototype

```
FReply SPlasticSourceControlDeleteBranches::CancelClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154718)

<a id="sym-154724"></a>

## SPlasticSourceControlDeleteBranches::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlDeleteBranches.h, строка 37 · prototype

```
FReply SPlasticSourceControlDeleteBranches::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0155.md#sym-154719)

Комментарий исходника

```
Interpret Escape as Cancel
```

<a id="sym-154725"></a>

## PlasticSourceControlLocksListViewColumn::ItemId::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 12 · function

```
FName PlasticSourceControlLocksListViewColumn::ItemId::Id()
```

Возвращает результат TEXT с аргументами "ItemId". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–12

```
12 Возвращает TEXT("ItemId")
```

<a id="sym-154726"></a>

## PlasticSourceControlLocksListViewColumn::ItemId::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 13 · function

```
FText PlasticSourceControlLocksListViewColumn::ItemId::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Id_Column", "Item Id". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13–13

```
13 Возвращает LOCTEXT("Id_Column", "Item Id")
```

<a id="sym-154727"></a>

## PlasticSourceControlLocksListViewColumn::ItemId::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 14 · function

```
FText PlasticSourceControlLocksListViewColumn::ItemId::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Id_Column_Tooltip", "Displays the Id of the locked Item". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–14

```
14 Возвращает LOCTEXT("Id_Column_Tooltip", "Displays the Id of the locked Item")
```

<a id="sym-154728"></a>

## PlasticSourceControlLocksListViewColumn::Path::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 16 · function

```
FName PlasticSourceControlLocksListViewColumn::Path::Id()
```

Возвращает результат TEXT с аргументами "Path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–16

```
16 Возвращает TEXT("Path")
```

<a id="sym-154729"></a>

## PlasticSourceControlLocksListViewColumn::Path::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 17 · function

```
FText PlasticSourceControlLocksListViewColumn::Path::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Path_Column", "Item". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–17

```
17 Возвращает LOCTEXT("Path_Column", "Item")
```

<a id="sym-154730"></a>

## PlasticSourceControlLocksListViewColumn::Path::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 18 · function

```
FText PlasticSourceControlLocksListViewColumn::Path::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Path_Column_Tooltip", "Displays the item path". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–18

```
18 Возвращает LOCTEXT("Path_Column_Tooltip", "Displays the item path")
```

<a id="sym-154731"></a>

## PlasticSourceControlLocksListViewColumn::Status::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 20 · function

```
FName PlasticSourceControlLocksListViewColumn::Status::Id()
```

Возвращает результат TEXT с аргументами "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–20

```
20 Возвращает TEXT("Status")
```

<a id="sym-154732"></a>

## PlasticSourceControlLocksListViewColumn::Status::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 21 · function

```
FText PlasticSourceControlLocksListViewColumn::Status::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Status_Column", "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–21

```
21 Возвращает LOCTEXT("Status_Column", "Status")
```

<a id="sym-154733"></a>

## PlasticSourceControlLocksListViewColumn::Status::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 22 · function

```
FText PlasticSourceControlLocksListViewColumn::Status::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Status_Column_Tooltip", "Displays the lock status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–22

```
22 Возвращает LOCTEXT("Status_Column_Tooltip", "Displays the lock status")
```

<a id="sym-154734"></a>

## PlasticSourceControlLocksListViewColumn::Date::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 24 · function

```
FName PlasticSourceControlLocksListViewColumn::Date::Id()
```

Возвращает результат TEXT с аргументами "Date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 24–24

```
24 Возвращает TEXT("Date")
```

<a id="sym-154735"></a>

## PlasticSourceControlLocksListViewColumn::Date::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 25 · function

```
FText PlasticSourceControlLocksListViewColumn::Date::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Date_Column", "Modification date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–25

```
25 Возвращает LOCTEXT("Date_Column", "Modification date")
```

<a id="sym-154736"></a>

## PlasticSourceControlLocksListViewColumn::Date::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 26 · function

```
FText PlasticSourceControlLocksListViewColumn::Date::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Date_Column_Tooltip", "Displays the lock modification date". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает LOCTEXT("Date_Column_Tooltip", "Displays the lock modification date")
```

<a id="sym-154737"></a>

## PlasticSourceControlLocksListViewColumn::Owner::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 28 · function

```
FName PlasticSourceControlLocksListViewColumn::Owner::Id()
```

Возвращает результат TEXT с аргументами "Owner". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–28

```
28 Возвращает TEXT("Owner")
```

<a id="sym-154738"></a>

## PlasticSourceControlLocksListViewColumn::Owner::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 29 · function

```
FText PlasticSourceControlLocksListViewColumn::Owner::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Owner_Column", "Owner". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает LOCTEXT("Owner_Column", "Owner")
```

<a id="sym-154739"></a>

## PlasticSourceControlLocksListViewColumn::Owner::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 30 · function

```
FText PlasticSourceControlLocksListViewColumn::Owner::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Owner_Column_Tooltip", "Displays the name of the owner of the lock". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает LOCTEXT("Owner_Column_Tooltip", "Displays the name of the owner of the lock")
```

<a id="sym-154740"></a>

## PlasticSourceControlLocksListViewColumn::DestinationBranch::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 32 · function

```
FName PlasticSourceControlLocksListViewColumn::DestinationBranch::Id()
```

Возвращает результат TEXT с аргументами "Destination Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает TEXT("Destination Branch")
```

<a id="sym-154741"></a>

## PlasticSourceControlLocksListViewColumn::DestinationBranch::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 33 · function

```
FText PlasticSourceControlLocksListViewColumn::DestinationBranch::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "DestinationBranch_Column", "Destination Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–33

```
33 Возвращает LOCTEXT("DestinationBranch_Column", "Destination Branch")
```

<a id="sym-154742"></a>

## PlasticSourceControlLocksListViewColumn::DestinationBranch::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 34 · function

```
FText PlasticSourceControlLocksListViewColumn::DestinationBranch::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "DestinationBranch_Column_Tooltip", "Displays the branch where the merge needs to happen in order to remove the lock". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–34

```
34 Возвращает LOCTEXT("DestinationBranch_Column_Tooltip", "Displays the branch where the merge needs to happen in order to remove the lock")
```

<a id="sym-154743"></a>

## PlasticSourceControlLocksListViewColumn::Branch::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 36 · function

```
FName PlasticSourceControlLocksListViewColumn::Branch::Id()
```

Возвращает результат TEXT с аргументами "Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–36

```
36 Возвращает TEXT("Branch")
```

<a id="sym-154744"></a>

## PlasticSourceControlLocksListViewColumn::Branch::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 37 · function

```
FText PlasticSourceControlLocksListViewColumn::Branch::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Branch_Column", "Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–37

```
37 Возвращает LOCTEXT("Branch_Column", "Branch")
```

<a id="sym-154745"></a>

## PlasticSourceControlLocksListViewColumn::Branch::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 38 · function

```
FText PlasticSourceControlLocksListViewColumn::Branch::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Branch_Column_Tooltip", "Displays the branch where the lock has been created". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–38

```
38 Возвращает LOCTEXT("Branch_Column_Tooltip", "Displays the branch where the lock has been created")
```

<a id="sym-154746"></a>

## PlasticSourceControlLocksListViewColumn::Workspace::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 40 · function

```
FName PlasticSourceControlLocksListViewColumn::Workspace::Id()
```

Возвращает результат TEXT с аргументами "Workspace". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–40

```
40 Возвращает TEXT("Workspace")
```

<a id="sym-154747"></a>

## PlasticSourceControlLocksListViewColumn::Workspace::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 41 · function

```
FText PlasticSourceControlLocksListViewColumn::Workspace::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "Workspace_Column", "Workspace". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает LOCTEXT("Workspace_Column", "Workspace")
```

<a id="sym-154748"></a>

## PlasticSourceControlLocksListViewColumn::Workspace::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 42 · function

```
FText PlasticSourceControlLocksListViewColumn::Workspace::GetToolTipText()
```

Возвращает результат LOCTEXT с аргументами "Workspace_Column_Tooltip", "Displays the workspace where the lock has been created". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает LOCTEXT("Workspace_Column_Tooltip", "Displays the workspace where the lock has been created")
```

<a id="sym-154749"></a>

## SPlasticSourceControlLockRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 44 · function

```
void SPlasticSourceControlLockRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 44–52

```
46 Записывает в LockToVisualize значение InArgs._LockToVisualize.Get()
47 Записывает в HighlightText значение InArgs._HighlightText
49 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .ShowSelection(true);
51 Вызывает FSuperRowType::Construct(Args, InOwner)
```

<a id="sym-154750"></a>

## SPlasticSourceControlLockRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.cpp, строка 54 · function

```
TSharedRef<SWidget> SPlasticSourceControlLockRow::GenerateWidgetForColumn(const FName & InColumnId)
```

AST · строки 54–124

```
56 Если (InColumnId == PlasticSourceControlLocksListViewColumn::ItemId::Id())
58   Возвращает SNew(STextBlock) .Text(FText::AsNumber(LockToVisualize->ItemId)) .ToolTipText(FText::AsNumber(LockToVisualize->ItemId)) .Margin(FMargin(6.f, 1.f)) .HighlightText(HighlightText)
64 Иначе
64   Если (InColumnId == PlasticSourceControlLocksListViewColumn::Path::Id())
66     Возвращает SNew(STextBlock) .Text(FText::FromString(LockToVisualize->Path)) .ToolTipText(FText::FromString(LockToVisualize->Path)) .Margin(FMargin(6.f, 1.f)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .HighlightText(HighlightText)
73   Иначе
73     Если (InColumnId == PlasticSourceControlLocksListViewColumn::Status::Id())
75       Возвращает SNew(STextBlock) .Text(FText::FromString(LockToVisualize->Status)) .ToolTipText(FText::FromString(LockToVisualize->Status)) .Margin(FMargin(6.f, 1.f)) .HighlightText(HighlightText)
81     Иначе
81       Если (InColumnId == PlasticSourceControlLocksListViewColumn::Date::Id())
83         Возвращает SNew(STextBlock) .Text(FText::AsDateTime(LockToVisualize->Date)) .ToolTipText(FText::AsDateTime(LockToVisualize->Date)) .Margin(FMargin(6.f, 1.f))
88       Иначе
88         Если (InColumnId == PlasticSourceControlLocksListViewColumn::Owner::Id())
90           Возвращает SNew(STextBlock) .Text(FText::FromString(PlasticSourceControlUtils::UserNameToDisplayName(LockToVisualize->Owner))) .ToolTipText(FText::FromString(LockToVisualize->Owner)) .Margin(FMargin(6.f, 1.f)) .HighlightText(HighlightText)
96         Иначе
96           Если (InColumnId == PlasticSourceControlLocksListViewColumn::DestinationBranch::Id())
98             Возвращает SNew(STextBlock) .Text(FText::FromString(LockToVisualize->DestinationBranch)) .ToolTipText(FText::FromString(LockToVisualize->DestinationBranch)) .Margin(FMargin(6.f, 1.f)) .HighlightText(HighlightText)
104           Иначе
104             Если (InColumnId == PlasticSourceControlLocksListViewColumn::Branch::Id())
106               Возвращает SNew(STextBlock) .Text(FText::FromString(LockToVisualize->Branch)) .ToolTipText(FText::FromString(LockToVisualize->Branch)) .Margin(FMargin(6.f, 1.f)) .HighlightText(HighlightText)
112             Иначе
112               Если (InColumnId == PlasticSourceControlLocksListViewColumn::Workspace::Id())
114                 Возвращает SNew(STextBlock) .Text(FText::FromString(LockToVisualize->Workspace)) .ToolTipText(FText::FromString(LockToVisualize->Workspace)) .Margin(FMargin(6.f, 1.f)) .HighlightText(HighlightText)
120               Иначе
122                 Возвращает SNullWidget::NullWidget
```

<a id="sym-154751"></a>

## PlasticSourceControlLocksListViewColumn::ItemId::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 23 · prototype

```
FName PlasticSourceControlLocksListViewColumn::ItemId::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154725)

<a id="sym-154752"></a>

## PlasticSourceControlLocksListViewColumn::ItemId::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 24 · prototype

```
FText PlasticSourceControlLocksListViewColumn::ItemId::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154726)

<a id="sym-154753"></a>

## PlasticSourceControlLocksListViewColumn::ItemId::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 25 · prototype

```
FText PlasticSourceControlLocksListViewColumn::ItemId::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154727)

<a id="sym-154754"></a>

## PlasticSourceControlLocksListViewColumn::Path::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 31 · prototype

```
FName PlasticSourceControlLocksListViewColumn::Path::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154728)

<a id="sym-154755"></a>

## PlasticSourceControlLocksListViewColumn::Path::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 32 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Path::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154729)

<a id="sym-154756"></a>

## PlasticSourceControlLocksListViewColumn::Path::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 33 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Path::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154730)

<a id="sym-154757"></a>

## PlasticSourceControlLocksListViewColumn::Status::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 39 · prototype

```
FName PlasticSourceControlLocksListViewColumn::Status::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154731)

<a id="sym-154758"></a>

## PlasticSourceControlLocksListViewColumn::Status::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 40 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Status::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154732)

<a id="sym-154759"></a>

## PlasticSourceControlLocksListViewColumn::Status::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 41 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Status::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154733)

<a id="sym-154760"></a>

## PlasticSourceControlLocksListViewColumn::Date::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 47 · prototype

```
FName PlasticSourceControlLocksListViewColumn::Date::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154734)

<a id="sym-154761"></a>

## PlasticSourceControlLocksListViewColumn::Date::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 48 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Date::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154735)

<a id="sym-154762"></a>

## PlasticSourceControlLocksListViewColumn::Date::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 49 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Date::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154736)

<a id="sym-154763"></a>

## PlasticSourceControlLocksListViewColumn::Owner::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 55 · prototype

```
FName PlasticSourceControlLocksListViewColumn::Owner::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154737)

<a id="sym-154764"></a>

## PlasticSourceControlLocksListViewColumn::Owner::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 56 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Owner::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154738)

<a id="sym-154765"></a>

## PlasticSourceControlLocksListViewColumn::Owner::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 57 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Owner::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154739)

<a id="sym-154766"></a>

## PlasticSourceControlLocksListViewColumn::DestinationBranch::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 63 · prototype

```
FName PlasticSourceControlLocksListViewColumn::DestinationBranch::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154740)

<a id="sym-154767"></a>

## PlasticSourceControlLocksListViewColumn::DestinationBranch::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 64 · prototype

```
FText PlasticSourceControlLocksListViewColumn::DestinationBranch::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154741)

<a id="sym-154768"></a>

## PlasticSourceControlLocksListViewColumn::DestinationBranch::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 65 · prototype

```
FText PlasticSourceControlLocksListViewColumn::DestinationBranch::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154742)

<a id="sym-154769"></a>

## PlasticSourceControlLocksListViewColumn::Branch::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 71 · prototype

```
FName PlasticSourceControlLocksListViewColumn::Branch::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154743)

<a id="sym-154770"></a>

## PlasticSourceControlLocksListViewColumn::Branch::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 72 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Branch::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154744)

<a id="sym-154771"></a>

## PlasticSourceControlLocksListViewColumn::Branch::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 73 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Branch::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154745)

<a id="sym-154772"></a>

## PlasticSourceControlLocksListViewColumn::Workspace::Id

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 79 · prototype

```
FName PlasticSourceControlLocksListViewColumn::Workspace::Id()
```

[Разбор связанной реализации](symbols-0155.md#sym-154746)

<a id="sym-154773"></a>

## PlasticSourceControlLocksListViewColumn::Workspace::GetDisplayText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 80 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Workspace::GetDisplayText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154747)

<a id="sym-154774"></a>

## PlasticSourceControlLocksListViewColumn::Workspace::GetToolTipText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 81 · prototype

```
FText PlasticSourceControlLocksListViewColumn::Workspace::GetToolTipText()
```

[Разбор связанной реализации](symbols-0155.md#sym-154748)

<a id="sym-154775"></a>

## SPlasticSourceControlLockRow::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 88 · function

```
SPlasticSourceControlLockRow::SLATE_BEGIN_ARGS(SPlasticSourceControlLockRow)
```

AST · строки 88–92

```
89 Инициализирует — : _LockToVisualize(nullptr) , _HighlightText()
91 Пустое тело функции.
```

<a id="sym-154776"></a>

## SPlasticSourceControlLockRow::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 104 · prototype

```
void SPlasticSourceControlLockRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

[Разбор связанной реализации](symbols-0155.md#sym-154749)

Комментарий исходника

```
Construct a row child widgets of the ListView.

@param InArgs Parameters including the lock to visualize in this row.
@param InOwner The owning ListView.
```

<a id="sym-154777"></a>

## SPlasticSourceControlLockRow::GenerateWidgetForColumn

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLockRow.h, строка 107 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlLockRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0155.md#sym-154750)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-154778"></a>

## SPlasticSourceControlLocksWidget::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 34 · function

```
void SPlasticSourceControlLocksWidget::Construct(const FArguments & InArgs)
```

AST · строки 34–164

```
36 Вызывает ISourceControlModule::Get().RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateSP(this, &SPlasticSourceControlLocksWidget::OnSourceControlProviderChanged))
38 Записывает в SourceControlStateChangedDelegateHandle значение ISourceControlModule::Get().GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateSP(this, &SPlasticSourceControlLocksWidget::HandleSourceControlStateChanged))
40 Записывает в WorkspaceSelector значение FPlasticSourceControlModule::Get().GetProvider().GetWorkspaceSelector()
42 Объявляет — const FString OrganizationName = FPlasticSourceControlModule::Get().GetProvider().GetCloudOrganization();
44 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const FPlasticSourceControlLock&>>(TTextFilter<const FPlasticSourceControlLock&>::FItemToStringArray::CreateSP(this, &SPlasticSourceControlLocksWidget::PopulateItemSearchStrings))
45 Вызывает SearchTextFilter->OnChanged().AddSP(this, &SPlasticSourceControlLocksWidget::OnRefreshUI)
47 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() // For the toolbar (Search box and Refresh button) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ CreateToolBar() ] +SHorizontalBox::Slot() .MaxWidth(10.0f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(300.0f) [ SAssignNew(LockSearchBox, SSearchBox) .HintText(LOCTEXT("SearchLocks", "Search Locks")) .ToolTipText(LOCTEXT("PlasticLocksSearch_Tooltip", "Filter the list of locks by keyword.")) .OnTextChanged(this, &SPlasticSourceControlLocksWidget::OnSearchTextChanged) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ // Button to Configure Lock Rules in the cloud (only enabled for a cloud repository) SNew(SButton) .ContentPadding(FMargin(6.0f, 0.0f)) .IsEnabled(!OrganizationName.IsEmpty()) .ToolTipText(OrganizationName.IsEmpty() ? LOCTEXT("PlasticLockRulesURLTooltipDisabled", "Web link to the Unity Dashboard disabled. Only available for Cloud repositories.") : LOCTEXT("PlasticLockRulesURLTooltipEnabled", "Navigate to lock rules configuration page in the Unity Dashboard.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPlasticSourceControlLocksWidget::OnConfigureLockRulesClicked, OrganizationName) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.Locked")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(LOCTEXT("ConfigureLockRules", "Configure rules")) ] ] ] ] ] +SVerticalBox::Slot() // The main content: the list of locks [ SNew(SVerticalBox) +SVerticalBox::Slot() [ CreateContentPanel() ] +SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillHeight(1.0f) [ // Text to display when there is no lock displayed SNew(STextBlock) .Text(LOCTEXT("NoLock", "There is no lock to display.")) .Visibility_Lambda([this]() { return SourceControlLocks.Num() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] +SVerticalBox::Slot() // Status bar (Always visible) .AutoHeight() [ SNew(SBox) .Padding(FMargin(0.f, 3.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this]() { return RefreshStatus; }) .Margin(FMargin(5.f, 0.f)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(WorkspaceSelector); }) .ToolTipText(LOCTEXT("PlasticBranchCurrent_Tooltip", "Current branch.")) ] ] ] ]
```

<a id="sym-154779"></a>

## SPlasticSourceControlLocksWidget::Construct::__anonae5c03bd0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 136 · function

```
SPlasticSourceControlLocksWidget::Construct::__anonae5c03bd0102()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает SourceControlLocks.Num() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-154780"></a>

## SPlasticSourceControlLocksWidget::Construct::__anonae5c03bd0202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 151 · function

```
SPlasticSourceControlLocksWidget::Construct::__anonae5c03bd0202()
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [this]
151 Возвращает RefreshStatus
```

<a id="sym-154781"></a>

## SPlasticSourceControlLocksWidget::Construct::__anonae5c03bd0302

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 158 · function

```
SPlasticSourceControlLocksWidget::Construct::__anonae5c03bd0302()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [this]
158 Возвращает FText::FromString(WorkspaceSelector)
```

<a id="sym-154782"></a>

## SPlasticSourceControlLocksWidget::CreateToolBar

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 166 · function

```
TSharedRef<SWidget> SPlasticSourceControlLocksWidget::CreateToolBar()
```

AST · строки 166–182

```
168 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None);
170 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([this]() { bShouldRefresh = true; bShouldInvalidateLocksCache = true; })), NAME_None, LOCTEXT("SourceControl_RefreshButton", "Refresh"), LOCTEXT("SourceControl_RefreshButton_Tooltip", "Refreshes locks from revision control provider."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Refresh"))
181 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-154783"></a>

## SPlasticSourceControlLocksWidget::CreateToolBar::__anonae5c03bd0402

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 172 · function

```
SPlasticSourceControlLocksWidget::CreateToolBar::__anonae5c03bd0402()
```

Лямбда AST · строки 172–175

```
171 Захват лямбды — [this]
173 Записывает в bShouldRefresh значение true
174 Записывает в bShouldInvalidateLocksCache значение true
```

<a id="sym-154784"></a>

## SPlasticSourceControlLocksWidget::CreateContentPanel

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 184 · function

```
TSharedRef<SWidget> SPlasticSourceControlLocksWidget::CreateContentPanel()
```

AST · строки 184–292

```
189 Объявляет — UPlasticSourceControlProjectSettings* Settings = GetMutableDefault<UPlasticSourceControlProjectSettings>();
190 Если (!Settings->bShowLockIdColumn)
192   Вызывает HiddenColumnsList.Add(PlasticSourceControlLocksListViewColumn::ItemId::Id())
194 Если (!Settings->bShowLockWorkspaceColumn)
196   Вызывает HiddenColumnsList.Add(PlasticSourceControlLocksListViewColumn::Workspace::Id())
198 Если (!Settings->bShowLockDateColumn)
200   Вызывает HiddenColumnsList.Add(PlasticSourceControlLocksListViewColumn::Date::Id())
202 Если (!Settings->bShowLockDestinationBranchColumn)
204   Вызывает HiddenColumnsList.Add(PlasticSourceControlLocksListViewColumn::DestinationBranch::Id())
207 Объявляет — TSharedRef<SListView<FPlasticSourceControlLockRef>> LockView = SNew(SListView<FPlasticSourceControlLockRef>) .ListItemsSource(&LockRows) .OnGenerateRow(this, &SPlasticSourceControlLocksWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SPlasticSourceControlLocksWidget::OnOpenContextMenu) .OnItemToString_Debug_Lambda([this](FPlasticSourceControlLockRef Lock) { return Lock->Path; }) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(HiddenColumnsList) .OnHiddenColumnsListChanged(this, &SPlasticSourceControlLocksWidget::OnHiddenColumnsListChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::ItemId::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::ItemId::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::ItemId::GetToolTipText()) .FillWidth(0.5f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::ItemId::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::ItemId::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::Path::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::Path::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::Path::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(4.0f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::Path::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::Path::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::Status::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::Status::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::Status::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(0.5f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::Status::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::Status::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::Date::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::Date::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::Date::GetToolTipText()) .FillWidth(1.5f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::Date::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::Date::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::Owner::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::Owner::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::Owner::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::Owner::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::Owner::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::DestinationBranch::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::DestinationBranch::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::DestinationBranch::GetToolTipText()) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::DestinationBranch::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::DestinationBranch::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::Branch::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::Branch::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::Branch::GetToolTipText()) .ShouldGenerateWidget(true) // Ensure the column cannot be hidden (grayed out in the show/hide drop down menu) .FillWidth(2.0f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::Branch::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::Branch::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) +SHeaderRow::Column(PlasticSourceControlLocksListViewColumn::Workspace::Id()) .DefaultLabel(PlasticSourceControlLocksListViewColumn::Workspace::GetDisplayText()) .DefaultTooltip(PlasticSourceControlLocksListViewColumn::Workspace::GetToolTipText()) .FillWidth(1.5f) .SortPriority(this, &SPlasticSourceControlLocksWidget::GetColumnSortPriority, PlasticSourceControlLocksListViewColumn::Workspace::Id()) .SortMode(this, &SPlasticSourceControlLocksWidget::GetColumnSortMode, PlasticSourceControlLocksListViewColumn::Workspace::Id()) .OnSort(this, &SPlasticSourceControlLocksWidget::OnColumnSortModeChanged) );
289 Записывает в LocksListView значение LockView
291 Возвращает LockView
```

<a id="sym-154785"></a>

## SPlasticSourceControlLocksWidget::CreateContentPanel::__anonae5c03bd0502

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 212 · function

```
SPlasticSourceControlLocksWidget::CreateContentPanel::__anonae5c03bd0502(FPlasticSourceControlLockRef Lock)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [this]
212 Возвращает Lock->Path
```

<a id="sym-154786"></a>

## SPlasticSourceControlLocksWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 294 · function

```
TSharedRef<ITableRow> SPlasticSourceControlLocksWidget::OnGenerateRow(FPlasticSourceControlLockRef InLock,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 294–299

```
296 Возвращает SNew(SPlasticSourceControlLockRow, OwnerTable) .LockToVisualize(InLock) .HighlightText_Lambda([this]() { return LockSearchBox->GetText(); })
```

<a id="sym-154787"></a>

## SPlasticSourceControlLocksWidget::OnGenerateRow::__anonae5c03bd0602

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 298 · function

```
SPlasticSourceControlLocksWidget::OnGenerateRow::__anonae5c03bd0602()
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [this]
298 Возвращает LockSearchBox->GetText()
```

<a id="sym-154788"></a>

## SPlasticSourceControlLocksWidget::OnHiddenColumnsListChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 301 · function

```
void SPlasticSourceControlLocksWidget::OnHiddenColumnsListChanged()
```

AST · строки 301–333

```
304 Если (LocksListView && LocksListView->GetHeaderRow())
306   Объявляет — UPlasticSourceControlProjectSettings* Settings = GetMutableDefault<UPlasticSourceControlProjectSettings>();
307   Записывает в Settings->bShowLockIdColumn значение true
308   Записывает в Settings->bShowLockWorkspaceColumn значение true
309   Записывает в Settings->bShowLockDateColumn значение true
310   Записывает в Settings->bShowLockDestinationBranchColumn значение true
312   Перебор — for (const FName& ColumnId : LocksListView->GetHeaderRow()->GetHiddenColumnIds())
314     Если (ColumnId == PlasticSourceControlLocksListViewColumn::ItemId::Id())
316       Записывает в Settings->bShowLockIdColumn значение false
318     Иначе
318       Если (ColumnId == PlasticSourceControlLocksListViewColumn::Workspace::Id())
320         Записывает в Settings->bShowLockWorkspaceColumn значение false
322       Иначе
322         Если (ColumnId == PlasticSourceControlLocksListViewColumn::Date::Id())
324           Записывает в Settings->bShowLockDateColumn значение false
326         Иначе
326           Если (ColumnId == PlasticSourceControlLocksListViewColumn::DestinationBranch::Id())
328             Записывает в Settings->bShowLockDestinationBranchColumn значение false
331   Вызывает Settings->SaveConfig()
```

<a id="sym-154789"></a>

## SPlasticSourceControlLocksWidget::OnSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 335 · function

```
void SPlasticSourceControlLocksWidget::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 335–339

```
337 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
338 Вызывает LockSearchBox->SetError(SearchTextFilter->GetFilterErrorText())
```

<a id="sym-154790"></a>

## SPlasticSourceControlLocksWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 341 · function

```
void SPlasticSourceControlLocksWidget::PopulateItemSearchStrings(const FPlasticSourceControlLock & InItem,TArray<FString> & OutStrings)
```

Передаёт управление InItem.PopulateSearchString с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает InItem.PopulateSearchString(OutStrings)
```

<a id="sym-154791"></a>

## SPlasticSourceControlLocksWidget::OnRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 346 · function

```
void SPlasticSourceControlLocksWidget::OnRefreshUI()
```

AST · строки 346–366

```
348 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlLocksWidget::OnRefreshUI)
350 Объявляет — const int32 ItemCount = SourceControlLocks.Num();
351 Вызывает LockRows.Empty(ItemCount)
352 Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCount; ++ItemIndex)
354   Объявляет — const FPlasticSourceControlLockRef& Item = SourceControlLocks[ItemIndex];
355   Если (SearchTextFilter->PassesFilter(Item.Get()))
357     Вызывает LockRows.Emplace(Item)
361 Если (GetListView())
363   Вызывает SortLockView()
364   Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154792"></a>

## SPlasticSourceControlLocksWidget::GetColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 368 · function

```
EColumnSortPriority::Type SPlasticSourceControlLocksWidget::GetColumnSortPriority(const FName InColumnId) const
```

AST · строки 368–380

```
370 Если (InColumnId == PrimarySortedColumn)
372   Возвращает EColumnSortPriority::Primary
374 Иначе
374   Если (InColumnId == SecondarySortedColumn)
376     Возвращает EColumnSortPriority::Secondary
379 Возвращает EColumnSortPriority::Max
```

<a id="sym-154793"></a>

## SPlasticSourceControlLocksWidget::GetColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 382 · function

```
EColumnSortMode::Type SPlasticSourceControlLocksWidget::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 382–394

```
384 Если (InColumnId == PrimarySortedColumn)
386   Возвращает PrimarySortMode
388 Иначе
388   Если (InColumnId == SecondarySortedColumn)
390     Возвращает SecondarySortMode
393 Возвращает EColumnSortMode::None
```

<a id="sym-154794"></a>

## SPlasticSourceControlLocksWidget::OnColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 396 · function

```
void SPlasticSourceControlLocksWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 396–420

```
398 Если (InSortPriority == EColumnSortPriority::Primary)
400   Записывает в PrimarySortedColumn значение InColumnId
401   Записывает в PrimarySortMode значение InSortMode
403   Если (InColumnId == SecondarySortedColumn)
405     Записывает в SecondarySortedColumn значение FName()
406     Записывает в SecondarySortMode значение EColumnSortMode::None
409 Иначе
409   Если (InSortPriority == EColumnSortPriority::Secondary)
411     Записывает в SecondarySortedColumn значение InColumnId
412     Записывает в SecondarySortMode значение InSortMode
415 Если (GetListView())
417   Вызывает SortLockView()
418   Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154795"></a>

## SPlasticSourceControlLocksWidget::SortLockView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 422 · function

```
void SPlasticSourceControlLocksWidget::SortLockView()
```

AST · строки 422–568

```
424 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlLocksWidget::SortLockView)
426 Если (PrimarySortedColumn.IsNone() || LockRows.Num() == 0)
428   Завершает вызов без значения
431 Объявляет — auto CompareItemIds = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return Lhs->ItemId < Rhs->ItemId ? -1 : (Lhs->ItemId == Rhs->ItemId ? 0 : 1); };
436 Объявляет — auto CompareStatuses = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return FCString::Stricmp(*Lhs->Status, *Rhs->Status); };
441 Объявляет — auto ComparePaths = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Path, *Rhs->Path); };
446 Объявляет — auto CompareOwners = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return FCString::Stricmp(*Lhs->Owner, *Rhs->Owner); };
451 Объявляет — auto CompareDestinationBranches = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return FCString::Stricmp(*Lhs->DestinationBranch, *Rhs->DestinationBranch); };
456 Объявляет — auto CompareBranches = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return FCString::Stricmp(*Lhs->Branch, *Rhs->Branch); };
461 Объявляет — auto CompareWorkspaces = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return FCString::Stricmp(*Lhs->Workspace, *Rhs->Workspace); };
466 Объявляет — auto CompareDates = [](const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs) { return Lhs->Date < Rhs->Date ? -1 : (Lhs->Date == Rhs->Date ? 0 : 1); };
471 Объявляет — auto GetCompareFunc = [&](const FName& ColumnId) { if (ColumnId == PlasticSourceControlLocksListViewColumn::ItemId::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareItemIds); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::Status::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareStatuses); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::Path::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(ComparePaths); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::Owner::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareOwners); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::DestinationBranch::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareDestinationBranches); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::Branch::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareBranches); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::Workspace::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareWorkspaces); } else if (ColumnId == PlasticSourceControlLocksListViewColumn::Date::Id()) { return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareDates); } else { checkNoEntry(); return TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(); }; };
512 Объявляет — TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)> PrimaryCompare = GetCompareFunc(PrimarySortedColumn);
513 Объявляет — TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)> SecondaryCompare;
514 Если (!SecondarySortedColumn.IsNone())
516   Записывает в SecondaryCompare значение GetCompareFunc(SecondarySortedColumn)
519 Если (PrimarySortMode == EColumnSortMode::Ascending)
524   Вызывает LockRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlLockPtr& Lhs, const FPlasticSourceControlLockPtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())); if (Result < 0) { return true; } else if (Result > 0 || !SecondaryCompare) { return false; } else if (SecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) > 0; } })
545 Иначе
547   Вызывает LockRows.Sort([this, &PrimaryCompare, &SecondaryCompare](const FPlasticSourceControlLockPtr& Lhs, const FPlasticSourceControlLockPtr& Rhs) { int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())); if (Result > 0) { return true; } else if (Result < 0 || !SecondaryCompare) { return false; } else if (SecondarySortMode == EColumnSortMode::Ascending) { return SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) < 0; } else { return SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) > 0; } })
```

<a id="sym-154796"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0702

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 432 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0702(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — []
433 Возвращает Lhs->ItemId < Rhs->ItemId ? -1 : (Lhs->ItemId == Rhs->ItemId ? 0 : 1)
```

<a id="sym-154797"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0802

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 437 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0802(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — []
438 Возвращает FCString::Stricmp(*Lhs->Status, *Rhs->Status)
```

<a id="sym-154798"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0902

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 442 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0902(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 442–444

```
441 Захват лямбды — []
443 Возвращает UE::ComparisonUtility::CompareNaturalOrder(*Lhs->Path, *Rhs->Path)
```

<a id="sym-154799"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0a02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 447 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0a02(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — []
448 Возвращает FCString::Stricmp(*Lhs->Owner, *Rhs->Owner)
```

<a id="sym-154800"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0b02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 452 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0b02(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — []
453 Возвращает FCString::Stricmp(*Lhs->DestinationBranch, *Rhs->DestinationBranch)
```

<a id="sym-154801"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0c02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 457 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0c02(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Возвращает FCString::Stricmp(*Lhs->Branch, *Rhs->Branch)
```

<a id="sym-154802"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0d02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 462 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0d02(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — []
463 Возвращает FCString::Stricmp(*Lhs->Workspace, *Rhs->Workspace)
```

<a id="sym-154803"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0e02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 467 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0e02(const FPlasticSourceControlLock* Lhs, const FPlasticSourceControlLock* Rhs)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — []
468 Возвращает Lhs->Date < Rhs->Date ? -1 : (Lhs->Date == Rhs->Date ? 0 : 1)
```

<a id="sym-154804"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0f02

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 472 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd0f02(const FName& ColumnId)
```

Лямбда AST · строки 472–510

```
471 Захват лямбды — [&]
473 Если (ColumnId == PlasticSourceControlLocksListViewColumn::ItemId::Id())
475   Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareItemIds)
477 Иначе
477   Если (ColumnId == PlasticSourceControlLocksListViewColumn::Status::Id())
479     Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareStatuses)
481   Иначе
481     Если (ColumnId == PlasticSourceControlLocksListViewColumn::Path::Id())
483       Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(ComparePaths)
485     Иначе
485       Если (ColumnId == PlasticSourceControlLocksListViewColumn::Owner::Id())
487         Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareOwners)
489       Иначе
489         Если (ColumnId == PlasticSourceControlLocksListViewColumn::DestinationBranch::Id())
491           Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareDestinationBranches)
493         Иначе
493           Если (ColumnId == PlasticSourceControlLocksListViewColumn::Branch::Id())
495             Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareBranches)
497           Иначе
497             Если (ColumnId == PlasticSourceControlLocksListViewColumn::Workspace::Id())
499               Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareWorkspaces)
501             Иначе
501               Если (ColumnId == PlasticSourceControlLocksListViewColumn::Date::Id())
503                 Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>(CompareDates)
505               Иначе
507                 Вызывает checkNoEntry()
508                 Возвращает TFunction<int32(const FPlasticSourceControlLock*, const FPlasticSourceControlLock*)>()
509 Операция — ;
```

<a id="sym-154805"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd1002

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 525 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd1002(const FPlasticSourceControlLockPtr& Lhs, const FPlasticSourceControlLockPtr& Rhs)
```

Лямбда AST · строки 525–543

```
524 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
526 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get()));
527 Если (Result < 0)
529   Возвращает true
531 Иначе
531   Если (Result > 0 || !SecondaryCompare)
533     Возвращает false
535   Иначе
535     Если (SecondarySortMode == EColumnSortMode::Ascending)
537       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) < 0
539     Иначе
541       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) > 0
```

<a id="sym-154806"></a>

## SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd1102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 548 · function

```
SPlasticSourceControlLocksWidget::SortLockView::__anonae5c03bd1102(const FPlasticSourceControlLockPtr& Lhs, const FPlasticSourceControlLockPtr& Rhs)
```

Лямбда AST · строки 548–566

```
547 Захват лямбды — [this, &PrimaryCompare, &SecondaryCompare]
549 Объявляет — int32 Result = PrimaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get()));
550 Если (Result > 0)
552   Возвращает true
554 Иначе
554   Если (Result < 0 || !SecondaryCompare)
556     Возвращает false
558   Иначе
558     Если (SecondarySortMode == EColumnSortMode::Ascending)
560       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) < 0
562     Иначе
564       Возвращает SecondaryCompare(static_cast<FPlasticSourceControlLock*>(Lhs.Get()), static_cast<FPlasticSourceControlLock*>(Rhs.Get())) > 0
```

<a id="sym-154807"></a>

## SPlasticSourceControlLocksWidget::OnOpenContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 570 · function

```
TSharedPtr<SWidget> SPlasticSourceControlLocksWidget::OnOpenContextMenu()
```

AST · строки 570–629

```
572 Объявляет — const TArray<FPlasticSourceControlLockRef> SelectedLocks = LocksListView->GetSelectedItems();
573 Если (SelectedLocks.Num() == 0)
575   Возвращает nullptr
579 Объявляет — bool bCanReleaseLocks = false;
580 Перебор — for (const FPlasticSourceControlLockRef& SelectedLock : SelectedLocks)
582   Если (SelectedLock->bIsLocked)
584     Записывает в bCanReleaseLocks значение true
585     Выходит из ближайшего цикла или switch — break;
589 Объявляет — static const FText SelectASingleLockTooltip(LOCTEXT("SelectASingleLockTooltip", "Select a single lock."));
590 Объявляет — static const FText UpdateUVCSTooltip(LOCTEXT("MergeLockXmlTooltip", "Update Unity Version Control (PlasticSCM) to 11.0.16.8101 with SmartLocks or later."));
592 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
593 Объявляет — static const FName MenuName = "PlasticSourceControl.LocksContextMenu";
594 Если (!ToolMenus->IsMenuRegistered(MenuName))
596   Объявляет — UToolMenu* RegisteredMenu = ToolMenus->RegisterMenu(MenuName);
598   Вызывает RegisteredMenu->AddSection("Source Control")
602 Объявляет — FToolMenuContext Context;
603 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
605 Объявляет — FToolMenuSection& Section = *Menu->FindSection("Source Control");
607 Вызывает Section.AddMenuEntry( "ReleaseLock", LOCTEXT("ReleaseLock", "Release"), LOCTEXT("ReleaseLocksTooltip", "Release Lock(s) on the selected assets.\nReleasing locks will allow other users to keep working on these files and retrieve locks (on the same branch, in the latest revision)."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlLocksWidget::OnReleaseLocksClicked, SelectedLocks), FCanExecuteAction::CreateLambda([bCanReleaseLocks]() { return bCanReleaseLocks; }) ) )
617 Вызывает Section.AddMenuEntry( "RemoveLock", LOCTEXT("RemoveLock", "Remove"), LOCTEXT("RemoveLocksTooltip", "Remove Lock(s) on the selected assets.\nRemoving locks will allow other users to edit these files anywhere (on any branch) increasing the risk of future merge conflicts."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPlasticSourceControlLocksWidget::OnRemoveLocksClicked, SelectedLocks), FCanExecuteAction() ) )
628 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-154808"></a>

## SPlasticSourceControlLocksWidget::OnOpenContextMenu::__anonae5c03bd1202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 614 · function

```
SPlasticSourceControlLocksWidget::OnOpenContextMenu::__anonae5c03bd1202()
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — [bCanReleaseLocks]
614 Возвращает bCanReleaseLocks
```

<a id="sym-154809"></a>

## SPlasticSourceControlLocksWidget::OnConfigureLockRulesClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 631 · function

```
FReply SPlasticSourceControlLocksWidget::OnConfigureLockRulesClicked(const FString InOrganizationName)
```

AST · строки 631–635

```
633 Вызывает PlasticSourceControlUtils::OpenLockRulesInCloudDashboard(InOrganizationName)
634 Возвращает FReply::Handled()
```

<a id="sym-154810"></a>

## SPlasticSourceControlLocksWidget::OnReleaseLocksClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 637 · function

```
void SPlasticSourceControlLocksWidget::OnReleaseLocksClicked(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

AST · строки 637–640

```
639 Вызывает ExecuteUnlock(MoveTemp(InSelectedLocks), false)
```

<a id="sym-154811"></a>

## SPlasticSourceControlLocksWidget::OnRemoveLocksClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 642 · function

```
void SPlasticSourceControlLocksWidget::OnRemoveLocksClicked(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

AST · строки 642–645

```
644 Вызывает ExecuteUnlock(MoveTemp(InSelectedLocks), true)
```

<a id="sym-154812"></a>

## SPlasticSourceControlLocksWidget::ExecuteUnlock

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 647 · function

```
void SPlasticSourceControlLocksWidget::ExecuteUnlock(TArray<FPlasticSourceControlLockRef> && InSelectedLocks,const bool bInRemove)
```

AST · строки 647–689

```
649 Объявляет — const FText UnlockQuestion = FText::Format(bInRemove ? LOCTEXT("RemoveLocksDialog", "Removing locks will allow other users to edit these files anywhere (on any branch) increasing the risk of future merge conflicts. Would you like to remove {0} lock(s)?") : LOCTEXT("ReleaseLocksDialog", "Releasing locks will allow other users to keep working on these files and retrieve locks (on the same branch, in the latest revision). Would you like to release {0} lock(s)?"), FText::AsNumber(InSelectedLocks.Num()));
653 Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, UnlockQuestion , bInRemove ? LOCTEXT("RemoveLocksTitle", "Remove Lock(s)?") : LOCTEXT("ReleaseLocksTitle", "Release Lock(s)?") );
658 Если (Choice == EAppReturnType::Yes)
660   Если (!Notification.IsInProgress())
663     Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
664     Объявляет — const FString& WorkspaceRoot = Provider.GetPathToWorkspaceRoot();
665     Объявляет — const TArray<FString> Files = PlasticSourceControlUtils::LocksToFileNames(WorkspaceRoot, InSelectedLocks);
666     Объявляет — TSharedRef<FPlasticUnlock, ESPMode::ThreadSafe> UnlockOperation = ISourceControlOperation::Create<FPlasticUnlock>();
667     Записывает в UnlockOperation->bRemove значение bInRemove
668     Записывает в UnlockOperation->Locks значение MoveTemp(InSelectedLocks)
669     Объявляет — const ECommandResult::Type Result = Provider.Execute(UnlockOperation, Files, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlLocksWidget::OnUnlockOperationComplete));
670     Если (Result == ECommandResult::Succeeded)
673       Вызывает Notification.DisplayInProgress(UnlockOperation->GetInProgressString())
674       Вызывает StartRefreshStatus()
676     Иначе
679       Вызывает FNotification::DisplayFailure(UnlockOperation.Get())
682   Иначе
684     Объявляет — FMessageLog SourceControlLog("SourceControl");
685     Вызывает SourceControlLog.Warning(LOCTEXT("SourceControlMenu_InProgress", "Source control operation already in progress"))
686     Вызывает SourceControlLog.Notify()
```

<a id="sym-154813"></a>

## SPlasticSourceControlLocksWidget::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 691 · function

```
void SPlasticSourceControlLocksWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 691–718

```
693 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
695   Завершает вызов без значения
701 Если (ISourceControlModule::Get().IsEnabled() && !bSourceControlAvailable && ISourceControlModule::Get().GetProvider().IsAvailable())
703   Записывает в bSourceControlAvailable значение true
704   Записывает в bShouldRefresh значение true
707 Если (bShouldRefresh)
709   Вызывает RequestLocksRefresh(bShouldInvalidateLocksCache)
710   Записывает в bShouldRefresh значение false
711   Записывает в bShouldInvalidateLocksCache значение false
714 Если (bIsRefreshing)
716   Вызывает TickRefreshStatus(InDeltaTime)
```

<a id="sym-154814"></a>

## SPlasticSourceControlLocksWidget::StartRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 720 · function

```
void SPlasticSourceControlLocksWidget::StartRefreshStatus()
```

AST · строки 720–727

```
722 Если (!bIsRefreshing)
724   Записывает в bIsRefreshing значение true
725   Записывает в RefreshStatusStartSecs значение FPlatformTime::Seconds()
```

<a id="sym-154815"></a>

## SPlasticSourceControlLocksWidget::TickRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 729 · function

```
void SPlasticSourceControlLocksWidget::TickRefreshStatus(double InDeltaTime)
```

AST · строки 729–733

```
731 Объявляет — const int32 RefreshStatusTimeElapsed = static_cast<int32>(FPlatformTime::Seconds() - RefreshStatusStartSecs);
732 Записывает в RefreshStatus значение FText::Format(LOCTEXT("PlasticSourceControl_RefreshLocks", "Refreshing locks... ({0} s)"), FText::AsNumber(RefreshStatusTimeElapsed))
```

<a id="sym-154816"></a>

## SPlasticSourceControlLocksWidget::EndRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 735 · function

```
void SPlasticSourceControlLocksWidget::EndRefreshStatus()
```

AST · строки 735–739

```
737 Записывает в bIsRefreshing значение false
738 Записывает в RefreshStatus значение FText::GetEmpty()
```

<a id="sym-154817"></a>

## SPlasticSourceControlLocksWidget::RequestLocksRefresh

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 741 · function

```
void SPlasticSourceControlLocksWidget::RequestLocksRefresh(const bool bInInvalidateLocksCache)
```

AST · строки 741–759

```
743 Если (!ISourceControlModule::Get().IsEnabled() || (!FPlasticSourceControlModule::Get().GetProvider().IsAvailable()))
745   Завершает вызов без значения
748 Вызывает StartRefreshStatus()
750 Если (bInInvalidateLocksCache)
752   Вызывает PlasticSourceControlUtils::InvalidateLocksCache()
755 Объявляет — TSharedRef<FPlasticGetLocks, ESPMode::ThreadSafe> GetLocksOperation = ISourceControlOperation::Create<FPlasticGetLocks>();
757 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
758 Вызывает Provider.Execute(GetLocksOperation, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SPlasticSourceControlLocksWidget::OnGetLocksOperationComplete))
```

<a id="sym-154818"></a>

## SPlasticSourceControlLocksWidget::OnGetLocksOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 761 · function

```
void SPlasticSourceControlLocksWidget::OnGetLocksOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 761–772

```
763 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPlasticSourceControlLocksWidget::OnGetLocksOperationComplete)
765 Объявляет — TSharedRef<FPlasticGetLocks, ESPMode::ThreadSafe> OperationGetLocks = StaticCastSharedRef<FPlasticGetLocks>(InOperation);
766 Записывает в SourceControlLocks значение MoveTemp(OperationGetLocks->Locks)
768 Записывает в WorkspaceSelector значение FPlasticSourceControlModule::Get().GetProvider().GetWorkspaceSelector()
770 Вызывает EndRefreshStatus()
771 Вызывает OnRefreshUI()
```

<a id="sym-154819"></a>

## SPlasticSourceControlLocksWidget::OnUnlockOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 774 · function

```
void SPlasticSourceControlLocksWidget::OnUnlockOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 774–782

```
777 Записывает в bShouldRefresh значение true
779 Вызывает Notification.RemoveInProgress()
781 Вызывает FNotification::DisplayResult(InOperation, InResult)
```

<a id="sym-154820"></a>

## SPlasticSourceControlLocksWidget::OnSourceControlProviderChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 784 · function

```
void SPlasticSourceControlLocksWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 784–797

```
786 Записывает в bSourceControlAvailable значение NewProvider.IsAvailable()
787 Записывает в bShouldRefresh значение true
789 Если (&NewProvider != &OldProvider)
791   Вызывает LockRows.Reset()
792   Если (GetListView())
794     Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154821"></a>

## SPlasticSourceControlLocksWidget::HandleSourceControlStateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 799 · function

```
void SPlasticSourceControlLocksWidget::HandleSourceControlStateChanged()
```

AST · строки 799–806

```
801 Записывает в bShouldRefresh значение true
802 Если (GetListView())
804   Вызывает GetListView()->RequestListRefresh()
```

<a id="sym-154822"></a>

## SPlasticSourceControlLocksWidget::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.cpp, строка 808 · function

```
FReply SPlasticSourceControlLocksWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 808–829

```
810 Если (InKeyEvent.GetKey() == EKeys::F5)
813   Записывает в bShouldRefresh значение true
814   Записывает в bShouldInvalidateLocksCache значение true
815   Возвращает FReply::Handled()
817 Иначе
817   Если ((InKeyEvent.GetKey() == EKeys::Delete) || (InKeyEvent.GetKey() == EKeys::BackSpace))
820     Объявляет — const TArray<FPlasticSourceControlLockRef> SelectedLocks = LocksListView->GetSelectedItems();
821     Если (SelectedLocks.Num() > 0)
823       Вызывает OnRemoveLocksClicked(SelectedLocks)
825     Возвращает FReply::Handled()
828 Возвращает FReply::Unhandled()
```

<a id="sym-154823"></a>

## SPlasticSourceControlLocksWidget::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 24 · function

```
SPlasticSourceControlLocksWidget::SLATE_BEGIN_ARGS(SPlasticSourceControlLocksWidget)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-154824"></a>

## SPlasticSourceControlLocksWidget::SLATE_END_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 25 · prototype

```
SPlasticSourceControlLocksWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-154825"></a>

## SPlasticSourceControlLocksWidget::Tick

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 29 · prototype

```
void SPlasticSourceControlLocksWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0155.md#sym-154813)

<a id="sym-154826"></a>

## SPlasticSourceControlLocksWidget::CreateToolBar

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 32 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlLocksWidget::CreateToolBar()
```

[Разбор связанной реализации](symbols-0155.md#sym-154782)

<a id="sym-154827"></a>

## SPlasticSourceControlLocksWidget::CreateContentPanel

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 33 · prototype

```
TSharedRef<SWidget> SPlasticSourceControlLocksWidget::CreateContentPanel()
```

[Разбор связанной реализации](symbols-0155.md#sym-154784)

<a id="sym-154828"></a>

## SPlasticSourceControlLocksWidget::OnGenerateRow

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 35 · prototype

```
TSharedRef<ITableRow> SPlasticSourceControlLocksWidget::OnGenerateRow(FPlasticSourceControlLockRef InLock,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0155.md#sym-154786)

<a id="sym-154829"></a>

## SPlasticSourceControlLocksWidget::OnHiddenColumnsListChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 36 · prototype

```
void SPlasticSourceControlLocksWidget::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0155.md#sym-154788)

<a id="sym-154830"></a>

## SPlasticSourceControlLocksWidget::OnSearchTextChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 38 · prototype

```
void SPlasticSourceControlLocksWidget::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0155.md#sym-154789)

<a id="sym-154831"></a>

## SPlasticSourceControlLocksWidget::PopulateItemSearchStrings

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 39 · prototype

```
void SPlasticSourceControlLocksWidget::PopulateItemSearchStrings(const FPlasticSourceControlLock & InItem,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0155.md#sym-154790)

<a id="sym-154832"></a>

## SPlasticSourceControlLocksWidget::OnRefreshUI

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 41 · prototype

```
void SPlasticSourceControlLocksWidget::OnRefreshUI()
```

[Разбор связанной реализации](symbols-0155.md#sym-154791)

<a id="sym-154833"></a>

## SPlasticSourceControlLocksWidget::GetColumnSortPriority

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 43 · prototype

```
EColumnSortPriority::Type SPlasticSourceControlLocksWidget::GetColumnSortPriority(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154792)

<a id="sym-154834"></a>

## SPlasticSourceControlLocksWidget::GetColumnSortMode

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 44 · prototype

```
EColumnSortMode::Type SPlasticSourceControlLocksWidget::GetColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154793)

<a id="sym-154835"></a>

## SPlasticSourceControlLocksWidget::OnColumnSortModeChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 45 · prototype

```
void SPlasticSourceControlLocksWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0155.md#sym-154794)

<a id="sym-154836"></a>

## SPlasticSourceControlLocksWidget::SortLockView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 47 · prototype

```
void SPlasticSourceControlLocksWidget::SortLockView()
```

[Разбор связанной реализации](symbols-0155.md#sym-154795)

<a id="sym-154837"></a>

## SPlasticSourceControlLocksWidget::OnOpenContextMenu

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 49 · prototype

```
TSharedPtr<SWidget> SPlasticSourceControlLocksWidget::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-0155.md#sym-154807)

<a id="sym-154838"></a>

## SPlasticSourceControlLocksWidget::OnConfigureLockRulesClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 51 · prototype

```
FReply SPlasticSourceControlLocksWidget::OnConfigureLockRulesClicked(const FString InOrganizationName)
```

[Разбор связанной реализации](symbols-0155.md#sym-154809)

<a id="sym-154839"></a>

## SPlasticSourceControlLocksWidget::OnReleaseLocksClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 53 · prototype

```
void SPlasticSourceControlLocksWidget::OnReleaseLocksClicked(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

[Разбор связанной реализации](symbols-0155.md#sym-154810)

<a id="sym-154840"></a>

## SPlasticSourceControlLocksWidget::OnRemoveLocksClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 54 · prototype

```
void SPlasticSourceControlLocksWidget::OnRemoveLocksClicked(TArray<FPlasticSourceControlLockRef> InSelectedLocks)
```

[Разбор связанной реализации](symbols-0155.md#sym-154811)

<a id="sym-154841"></a>

## SPlasticSourceControlLocksWidget::ExecuteUnlock

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 55 · prototype

```
void SPlasticSourceControlLocksWidget::ExecuteUnlock(TArray<FPlasticSourceControlLockRef> && InSelectedLocks,const bool bInRemove)
```

[Разбор связанной реализации](symbols-0155.md#sym-154812)

<a id="sym-154842"></a>

## SPlasticSourceControlLocksWidget::StartRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 57 · prototype

```
void SPlasticSourceControlLocksWidget::StartRefreshStatus()
```

[Разбор связанной реализации](symbols-0155.md#sym-154814)

<a id="sym-154843"></a>

## SPlasticSourceControlLocksWidget::TickRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 58 · prototype

```
void SPlasticSourceControlLocksWidget::TickRefreshStatus(double InDeltaTime)
```

[Разбор связанной реализации](symbols-0155.md#sym-154815)

<a id="sym-154844"></a>

## SPlasticSourceControlLocksWidget::EndRefreshStatus

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 59 · prototype

```
void SPlasticSourceControlLocksWidget::EndRefreshStatus()
```

[Разбор связанной реализации](symbols-0155.md#sym-154816)

<a id="sym-154845"></a>

## SPlasticSourceControlLocksWidget::RequestLocksRefresh

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 61 · prototype

```
void SPlasticSourceControlLocksWidget::RequestLocksRefresh(const bool bInInvalidateLocksCache)
```

[Разбор связанной реализации](symbols-0155.md#sym-154817)

<a id="sym-154846"></a>

## SPlasticSourceControlLocksWidget::OnGetLocksOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 64 · prototype

```
void SPlasticSourceControlLocksWidget::OnGetLocksOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154818)

Комментарий исходника

```
Source control callbacks
```

<a id="sym-154847"></a>

## SPlasticSourceControlLocksWidget::OnUnlockOperationComplete

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 65 · prototype

```
void SPlasticSourceControlLocksWidget::OnUnlockOperationComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-0155.md#sym-154819)

<a id="sym-154848"></a>

## SPlasticSourceControlLocksWidget::OnSourceControlProviderChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 66 · prototype

```
void SPlasticSourceControlLocksWidget::OnSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0155.md#sym-154820)

<a id="sym-154849"></a>

## SPlasticSourceControlLocksWidget::HandleSourceControlStateChanged

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 69 · prototype

```
void SPlasticSourceControlLocksWidget::HandleSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-0155.md#sym-154821)

Комментарий исходника

```
Delegate handler for when source control state changes
```

<a id="sym-154850"></a>

## SPlasticSourceControlLocksWidget::GetListView

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 71 · function

```
SListView<FPlasticSourceControlLockRef> * SPlasticSourceControlLocksWidget::GetListView() const
```

Возвращает результат LocksListView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LocksListView.Get()
```

<a id="sym-154851"></a>

## SPlasticSourceControlLocksWidget::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlLocksWidget.h, строка 77 · prototype

```
FReply SPlasticSourceControlLocksWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0155.md#sym-154822)

Комментарий исходника

```
Interpret F5, Enter and Delete keys
```

<a id="sym-154852"></a>

## GetShortBranchName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 19 · function

```
FString GetShortBranchName(const FString & InBranchName)
```

AST · строки 19–27

```
21 Объявляет — int32 LastSlashIndex;
22 Если (InBranchName.FindLastChar(TEXT('/'), LastSlashIndex))
24   Возвращает InBranchName.RightChop(LastSlashIndex + 1)
26 Возвращает FString()
```

<a id="sym-154853"></a>

## GetParentBranchName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 30 · function

```
FString GetParentBranchName(const FString & InBranchName)
```

AST · строки 30–38

```
32 Объявляет — int32 LastSlashIndex;
33 Если (InBranchName.FindLastChar(TEXT('/'), LastSlashIndex))
35   Возвращает InBranchName.Left(LastSlashIndex + 1)
37 Возвращает FString()
```

<a id="sym-154854"></a>

## SPlasticSourceControlRenameBranch::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 40 · function

```
void SPlasticSourceControlRenameBranch::Construct(const FArguments & InArgs)
```

AST · строки 40–128

```
42 Записывает в BranchesWidget значение InArgs._BranchesWidget
43 Записывает в ParentWindow значение InArgs._ParentWindow
44 Записывает в OldBranchName значение InArgs._OldBranchName
46 Записывает в NewBranchName значение GetShortBranchName(OldBranchName)
48 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("PlasticRenameBrancheDetails", "Rename branch {0}"), FText::FromString(OldBranchName))) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PlasticRenameBrancheNameTooltip", "Enter a new name for the branch")) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("PlasticRenameBrancheNameLabel", "New name: ")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SAssignNew(BranchNameTextBox, SEditableTextBox) .Text(FText::FromString(NewBranchName)) .OnTextChanged_Lambda([this](const FText& InText) { NewBranchName = InText.ToString(); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type TextCommitType) { NewBranchName = InText.ToString(); if (TextCommitType == ETextCommit::OnEnter) { RenamedClicked(); } }) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Rename", "Rename")) .IsEnabled(this, &SPlasticSourceControlRenameBranch::CanRenameBranch) .ToolTipText(this, &SPlasticSourceControlRenameBranch::RenameButtonTooltip) .OnClicked(this, &SPlasticSourceControlRenameBranch::RenamedClicked) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SPlasticSourceControlRenameBranch::CancelClicked) ] ] ]
127 Вызывает ParentWindow.Pin()->SetWidgetToFocusOnActivate(BranchNameTextBox)
```

<a id="sym-154855"></a>

## SPlasticSourceControlRenameBranch::Construct::__anonc282b4630102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 84 · function

```
SPlasticSourceControlRenameBranch::Construct::__anonc282b4630102(const FText& InText)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Записывает в NewBranchName значение InText.ToString()
```

<a id="sym-154856"></a>

## SPlasticSourceControlRenameBranch::Construct::__anonc282b4630202

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 88 · function

```
SPlasticSourceControlRenameBranch::Construct::__anonc282b4630202(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — [this]
89 Записывает в NewBranchName значение InText.ToString()
90 Если (TextCommitType == ETextCommit::OnEnter)
92   Вызывает RenamedClicked()
```

<a id="sym-154857"></a>

## SPlasticSourceControlRenameBranch::CanRenameBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 130 · function

```
bool SPlasticSourceControlRenameBranch::CanRenameBranch() const
```

AST · строки 130–143

```
132 Если (NewBranchName.IsEmpty())
134   Возвращает false
137 Если (NewBranchName == GetShortBranchName(OldBranchName))
139   Возвращает false
142 Возвращает SPlasticSourceControlBranchesWidget::IsBranchNameValid(NewBranchName)
```

<a id="sym-154858"></a>

## SPlasticSourceControlRenameBranch::RenameButtonTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 145 · function

```
FText SPlasticSourceControlRenameBranch::RenameButtonTooltip() const
```

AST · строки 145–165

```
147 Если (NewBranchName.IsEmpty())
149   Возвращает LOCTEXT("RenameEmpty_Tooltip", "Enter a name for the branch.")
152 Если (NewBranchName == GetShortBranchName(OldBranchName))
154   Возвращает LOCTEXT("RenameSame_Tooltip", "Enter a new name for the branch.")
157 Если (!SPlasticSourceControlBranchesWidget::IsBranchNameValid(NewBranchName))
159   Возвращает LOCTEXT("RenameInvalid_Tooltip", "Branch name cannot contain any of the following characters: @#/:\"?'\\n\\r\\t")
162 Возвращает FText::Format(LOCTEXT("RenameBranch_Tooltip", "Rename branch {0}\nto {1}."), FText::FromString(OldBranchName), FText::FromString(GetParentBranchName(OldBranchName) + NewBranchName))
```

<a id="sym-154859"></a>

## SPlasticSourceControlRenameBranch::RenamedClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 167 · function

```
FReply SPlasticSourceControlRenameBranch::RenamedClicked()
```

AST · строки 167–180

```
169 Если (TSharedPtr<SPlasticSourceControlBranchesWidget> Branches = BranchesWidget.Pin())
171   Вызывает Branches->RenameBranch(OldBranchName, NewBranchName)
174 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
176   Вызывает ParentWindowPin->RequestDestroyWindow()
179 Возвращает FReply::Handled()
```

<a id="sym-154860"></a>

## SPlasticSourceControlRenameBranch::CancelClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 182 · function

```
FReply SPlasticSourceControlRenameBranch::CancelClicked()
```

AST · строки 182–190

```
184 Если (TSharedPtr<SWindow> ParentWindowPin = ParentWindow.Pin())
186   Вызывает ParentWindowPin->RequestDestroyWindow()
189 Возвращает FReply::Handled()
```

<a id="sym-154861"></a>

## SPlasticSourceControlRenameBranch::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.cpp, строка 192 · function

```
FReply SPlasticSourceControlRenameBranch::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 192–201

```
194 Если (InKeyEvent.GetKey() == EKeys::Escape)
197   Возвращает CancelClicked()
200 Возвращает FReply::Unhandled()
```

<a id="sym-154862"></a>

## SPlasticSourceControlRenameBranch::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 18 · function

```
SPlasticSourceControlRenameBranch::SLATE_BEGIN_ARGS(SPlasticSourceControlRenameBranch)
```

AST · строки 18–22

```
19 Инициализирует — : _BranchesWidget() , _ParentWindow() , _OldBranchName()
22 Пустое тело функции.
```

<a id="sym-154863"></a>

## SPlasticSourceControlRenameBranch::SLATE_ARGUMENT

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 24 · prototype

```
SPlasticSourceControlRenameBranch::SLATE_ARGUMENT(TSharedPtr<SPlasticSourceControlBranchesWidget>,BranchesWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-154864"></a>

## SPlasticSourceControlRenameBranch::CanRenameBranch

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 33 · prototype

```
bool SPlasticSourceControlRenameBranch::CanRenameBranch() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154857)

<a id="sym-154865"></a>

## SPlasticSourceControlRenameBranch::RenameButtonTooltip

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 34 · prototype

```
FText SPlasticSourceControlRenameBranch::RenameButtonTooltip() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154858)

<a id="sym-154866"></a>

## SPlasticSourceControlRenameBranch::RenamedClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 36 · prototype

```
FReply SPlasticSourceControlRenameBranch::RenamedClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154859)

<a id="sym-154867"></a>

## SPlasticSourceControlRenameBranch::CancelClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 37 · prototype

```
FReply SPlasticSourceControlRenameBranch::CancelClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154860)

<a id="sym-154868"></a>

## SPlasticSourceControlRenameBranch::OnKeyDown

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlRenameBranch.h, строка 40 · prototype

```
FReply SPlasticSourceControlRenameBranch::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0155.md#sym-154861)

Комментарий исходника

```
Interpret Escape as Cancel
```

<a id="sym-154869"></a>

## SPlasticSourceControlSettings::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 28 · function

```
void SPlasticSourceControlSettings::Construct(const FArguments & InArgs)
```

AST · строки 28–431

```
30 Объявляет — const FSlateFontInfo Font = FAppStyle::GetFontStyle(TEXT("SourceControl.LoginWindow.Font"));
32 Записывает в bAutoCreateIgnoreFile значение CanAutoCreateIgnoreFile()
33 Записывает в WorkspaceParams.bAutoInitialCommit значение true
35 Записывает в WorkspaceParams.InitialCommitMessage значение LOCTEXT("InitialCommitMessage", "Initial checkin")
36 Записывает в WorkspaceParams.ServerUrl значение FText::FromString(FPlasticSourceControlModule::Get().GetProvider().GetServerUrl())
38 Если (FApp::HasProjectName())
40   Записывает в WorkspaceParams.WorkspaceName значение FText::FromString(FApp::GetProjectName())
41   Записывает в WorkspaceParams.RepositoryName значение WorkspaceParams.WorkspaceName
44 Операция — ChildSlot [ SNew(SVerticalBox) // Versions (Plugin & Unity Version Control) useful eg to help diagnose issues from screenshots +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PlasticVersions_Tooltip", "Unity Version Control (formerly Plastic SCM) and Plugin versions")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("PlasticVersions", "Unity Version Control")) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(STextBlock) .Text(this, &SPlasticSourceControlSettings::GetVersions) .Font(Font) ] ] // Unity Version Control command line tool not available warning and download link +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Visibility(this, &SPlasticSourceControlSettings::PlasticNotAvailable) .ToolTipText(LOCTEXT("PlasticNotAvailable_Tooltip", "Failed to launch Unity Version Control 'cm' command line tool.\nYou need to install it and make sure it is correctly configured with your credentials.")) .Text(LOCTEXT("PlasticNotAvailable", "Unity Version Control Command Line tool 'cm' failed to start.")) .Font(Font) .ColorAndOpacity(FLinearColor::Red) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SHyperlink) .Visibility(this, &SPlasticSourceControlSettings::PlasticNotAvailable) .ToolTipText(LOCTEXT("PlasticDownload_Tooltip", "Download Unity Version Control (Plastic SCM)")) .Text(LOCTEXT("PlasticDownload", "https://www.plasticscm.com/download/downloadinstaller/...")) .OnNavigate(FSimpleDelegate::CreateLambda([]() { #if PLATFORM_WINDOWS FPlatformProcess::LaunchURL(TEXT("https://www.plasticscm.com/download/downloadinstaller/last/plasticscm/windows/cloudedition"), NULL, NULL); #elif PLATFORM_MAC FPlatformProcess::LaunchURL(TEXT("https://www.plasticscm.com/download/downloadinstaller/last/plasticscm/macosx/cloudedition"), NULL, NULL); #elif PLATFORM_LINUX FPlatformProcess::LaunchURL(TEXT("https://www.plasticscm.com/plastic-for-linux"), NULL, NULL); #endif })) ] ] // Path to the Unity Version Control binary +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("BinaryPathLabel_Tooltip", "Path to the Unity Version Control Command Line tool 'cm' executable")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("PathLabel", "Path to cm")) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(SEditableTextBox) .Text(this, &SPlasticSourceControlSettings::GetBinaryPathText) .HintText(LOCTEXT("BinaryPathLabel", "Path to the Unity Version Control 'cm' executable")) .OnTextCommitted(this, &SPlasticSourceControlSettings::OnBinaryPathTextCommited) .Font(Font) ] ] // Root of the workspace +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(this, &SPlasticSourceControlSettings::GetPathToWorkspaceRoot) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("WorkspaceRootLabel", "Root of the workspace")) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(STextBlock) .Text(this, &SPlasticSourceControlSettings::GetPathToWorkspaceRoot) .Font(Font) ] ] // User Name +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("PlasticUserName_Tooltip", "User name configured for the Unity Version Control workspace")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("PlasticUserName", "User Name")) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(STextBlock) .Text(this, &SPlasticSourceControlSettings::GetUserName) .Font(Font) ] ] // Separator +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SSeparator) ] // Explanation text +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 5.0f) [ SNew(STextBlock) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) .ToolTipText(LOCTEXT("WorkspaceNotFound_Tooltip", "No Workspace found at the level or above the current Project. Use the form to create a new one.")) .Text(LOCTEXT("WorkspaceNotFound", "Current Project is not in a Unity Version Control Workspace. Create a new one:")) .Font(Font) ] // Workspace and Repository Name +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("WorkspaceRepositoryName", "Workspace & Repository")) .ToolTipText(LOCTEXT("WorkspaceRepositoryName_Tooltip", "Enter the Name of the new Workspace and Repository to create or use")) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SEditableTextBox) .Text(this, &SPlasticSourceControlSettings::GetWorkspaceName) .ToolTipText(LOCTEXT("WorkspaceName_Tooltip", "Enter the Name of the new Workspace to create")) .HintText(LOCTEXT("WorkspaceName_Hint", "Name of the Workspace to create")) .OnTextCommitted(this, &SPlasticSourceControlSettings::OnWorkspaceNameCommited) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SEditableTextBox) .Text(this, &SPlasticSourceControlSettings::GetRepositoryName) .ToolTipText(LOCTEXT("RepositoryName_Tooltip", "Enter the Name of the Repository to use or create")) .HintText(LOCTEXT("RepositoryName_Hint", "Name of the Repository to use or create")) .OnTextCommitted(this, &SPlasticSourceControlSettings::OnRepositoryNameCommited) .Font(Font) ] ] // Server URL address:port +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) .ToolTipText(LOCTEXT("ServerUrl_Tooltip", "Enter the Server URL in the form address:port (eg. YourOrganization@cloud, local, or something like ip:port, eg localhost:8087)")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("ServerUrl", "Server URL address:port")) .Font(Font) ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(SEditableTextBox) .Text(this, &SPlasticSourceControlSettings::GetServerUrl) .HintText(LOCTEXT("EnterServerUrl", "Enter the Server URL")) .OnTextCommitted(this, &SPlasticSourceControlSettings::OnServerUrlCommited) .Font(Font) ] ] // Option to create a Partial/Gluon Workspace designed +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) .ToolTipText(LOCTEXT("CreatePartialWorkspace_Tooltip", "Create the new workspace in Gluon/partial mode, designed for artists.")) .IsChecked(WorkspaceParams.bCreatePartialWorkspace) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedCreatePartialWorkspace) [ SNew(STextBlock) .Text(LOCTEXT("CreatePartialWorkspace", "Make the new workspace a Gluon partial workspace.")) .Font(Font) ] ] // Option to add a 'ignore.conf' file at Workspace creation time +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) .ToolTipText(LOCTEXT("CreateIgnoreFile_Tooltip", "Create and add a standard 'ignore.conf' file")) .IsEnabled(this, &SPlasticSourceControlSettings::CanAutoCreateIgnoreFile) .IsChecked(bAutoCreateIgnoreFile) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedCreateIgnoreFile) [ SNew(STextBlock) .Text(LOCTEXT("CreateIgnoreFile", "Add a ignore.conf file")) .Font(Font) ] ] // Option to Make the initial Unity Version Control checkin +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) .ToolTipText(LOCTEXT("InitialCommit_Tooltip", "Make the initial Unity Version Control checkin")) +SHorizontalBox::Slot() .FillWidth(0.7f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedInitialCommit) [ SNew(STextBlock) .Text(LOCTEXT("InitialCommit", "Initial Checkin")) .Font(Font) ] ] +SHorizontalBox::Slot() .FillWidth(1.4f) .Padding(2.0f) [ SNew(SMultiLineEditableTextBox) .Text(this, &SPlasticSourceControlSettings::GetInitialCommitMessage) .HintText(LOCTEXT("InitialCommitMessage_Hint", "Message for the initial checkin")) .OnTextCommitted(this, &SPlasticSourceControlSettings::OnInitialCommitMessageCommited) .Font(Font) ] ] // Option to run an Update Status operation at Editor Startup +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(SPlasticSourceControlSettings::IsUpdateStatusAtStartupChecked()) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedUpdateStatusAtStartup) .ToolTipText(LOCTEXT("UpdateStatusAtStartup_Tooltip", "Run an asynchronous Update Status at Editor startup (can be slow).")) [ SNew(STextBlock) .Text(LOCTEXT("UpdateStatusAtStartup", "Update workspace Status at Editor startup")) .Font(Font) ] ] // Option to call History as part of Update Status operation to check for potential recent changes in other branches +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("UpdateStatusOtherBranches_Tooltip", "Enable Update status to detect more recent changes on other branches in order to display warnings (can be slow).")) .IsChecked(SPlasticSourceControlSettings::IsUpdateStatusOtherBranchesChecked()) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedUpdateStatusOtherBranches) [ SNew(STextBlock) .Text(LOCTEXT("UpdateStatusOtherBranches", "Update Status also checks history to detect changes on other branches.")) .Font(Font) ] ] // Option for the View Changes (Changelists) window to also show locally Changed and Private files +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ViewLocalChanges_Tooltip", "Enable the \"View Changes\" window to search for and show locally Changed and Private files (can be slow).")) .IsChecked(SPlasticSourceControlSettings::IsViewLocalChangesChecked()) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedViewLocalChanges) [ SNew(STextBlock) .Text(LOCTEXT("ViewLocalChanges", "Show local Changes in the \"View Changes\" window.")) .Font(Font) ] ] // Option to enable Source Control Verbose logs +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnableVerboseLogs_Tooltip", "Override LogSourceControl default verbosity level to Verbose (except if already set to VeryVerbose).")) .IsChecked(SPlasticSourceControlSettings::IsEnableVerboseLogsChecked()) .OnCheckStateChanged(this, &SPlasticSourceControlSettings::OnCheckedEnableVerboseLogs) [ SNew(STextBlock) .Text(LOCTEXT("EnableVerboseLogs", "Enable Revision Control Verbose logs")) .Font(Font) ] ] // Button to create a new Workspace +SVerticalBox::Slot() .FillHeight(2.5f) .Padding(4.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SPlasticSourceControlSettings::CanCreatePlasticWorkspace) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .IsEnabled(this, &SPlasticSourceControlSettings::IsReadyToCreatePlasticWorkspace) .Text(LOCTEXT("PlasticInitWorkspace", "Create a new Unity Version Control workspace for the current project")) .ToolTipText(LOCTEXT("PlasticInitWorkspace_Tooltip", "Create a new Unity Version Control repository and workspace and for the current project")) .OnClicked(this, &SPlasticSourceControlSettings::OnClickedCreatePlasticWorkspace) .HAlign(HAlign_Center) .ContentPadding(6.0f) ] ] // Button to add a 'ignore.conf' file on an existing Workspace +SVerticalBox::Slot() .FillHeight(2.0f) .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SPlasticSourceControlSettings::CanAddIgnoreFile) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .Text(LOCTEXT("CreateIgnoreFile", "Add a ignore.conf file")) .ToolTipText(LOCTEXT("CreateIgnoreFile_Tooltip", "Create and add a standard 'ignore.conf' file")) .OnClicked(this, &SPlasticSourceControlSettings::OnClickedAddIgnoreFile) .HAlign(HAlign_Center) ] ] ]
```

<a id="sym-154870"></a>

## SPlasticSourceControlSettings::Construct::__anon99fee7ce0102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 95 · function

```
SPlasticSourceControlSettings::Construct::__anon99fee7ce0102()
```

Лямбда AST · строки 95–103

```
94 Захват лямбды — []
96 Ветка препроцессора — #if PLATFORM_WINDOWS
97   Вызывает FPlatformProcess::LaunchURL(TEXT("https://www.plasticscm.com/download/downloadinstaller/last/plasticscm/windows/cloudedition"), NULL, NULL)
98   Ветка препроцессора — #elif PLATFORM_MAC
99     Вызывает FPlatformProcess::LaunchURL(TEXT("https://www.plasticscm.com/download/downloadinstaller/last/plasticscm/macosx/cloudedition"), NULL, NULL)
100     Ветка препроцессора — #elif PLATFORM_LINUX
101       Вызывает FPlatformProcess::LaunchURL(TEXT("https://www.plasticscm.com/plastic-for-linux"), NULL, NULL)
```

<a id="sym-154871"></a>

## SPlasticSourceControlSettings::PlasticNotAvailable

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 433 · function

```
EVisibility SPlasticSourceControlSettings::PlasticNotAvailable() const
```

AST · строки 433–437

```
435 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
436 Возвращает Provider.IsPlasticAvailable() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-154872"></a>

## SPlasticSourceControlSettings::GetBinaryPathText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 439 · function

```
FText SPlasticSourceControlSettings::GetBinaryPathText() const
```

AST · строки 439–442

```
441 Возвращает FText::FromString(FPlasticSourceControlModule::Get().GetProvider().AccessSettings().GetBinaryPath())
```

<a id="sym-154873"></a>

## SPlasticSourceControlSettings::OnBinaryPathTextCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 444 · function

```
void SPlasticSourceControlSettings::OnBinaryPathTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 444–457

```
446 Объявляет — FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
447 Объявляет — const bool bChanged = Provider.AccessSettings().SetBinaryPath(InText.ToString());
448 Если (bChanged)
451   Вызывает Provider.CheckPlasticAvailability()
452   Если (Provider.IsPlasticAvailable())
454     Вызывает Provider.AccessSettings().SaveSettings()
```

<a id="sym-154874"></a>

## SPlasticSourceControlSettings::GetVersions

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 459 · function

```
FText SPlasticSourceControlSettings::GetVersions() const
```

AST · строки 459–463

```
461 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
462 Возвращает FText::FromString(Provider.GetPlasticScmVersion().String + TEXT("\t(plugin v") + Provider.GetPluginVersion() + TEXT(")"))
```

<a id="sym-154875"></a>

## SPlasticSourceControlSettings::GetPathToWorkspaceRoot

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 465 · function

```
FText SPlasticSourceControlSettings::GetPathToWorkspaceRoot() const
```

AST · строки 465–468

```
467 Возвращает FText::FromString(FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot())
```

<a id="sym-154876"></a>

## SPlasticSourceControlSettings::GetUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 470 · function

```
FText SPlasticSourceControlSettings::GetUserName() const
```

AST · строки 470–473

```
472 Возвращает FText::FromString(FPlasticSourceControlModule::Get().GetProvider().GetUserName())
```

<a id="sym-154877"></a>

## SPlasticSourceControlSettings::CanCreatePlasticWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 476 · function

```
EVisibility SPlasticSourceControlSettings::CanCreatePlasticWorkspace() const
```

AST · строки 476–482

```
478 Объявляет — const FPlasticSourceControlProvider& Provider = FPlasticSourceControlModule::Get().GetProvider();
479 Объявляет — const bool bPlasticAvailable = Provider.IsPlasticAvailable();
480 Объявляет — const bool bPlasticWorkspaceFound = Provider.IsWorkspaceFound();
481 Возвращает (bPlasticAvailable && !bPlasticWorkspaceFound) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-154878"></a>

## SPlasticSourceControlSettings::IsReadyToCreatePlasticWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 484 · function

```
bool SPlasticSourceControlSettings::IsReadyToCreatePlasticWorkspace() const
```

AST · строки 484–493

```
487 Объявляет — const bool bWorkspaceNameOk = !WorkspaceParams.WorkspaceName.IsEmpty();
489 Объявляет — const bool bRepositoryNameOk = !WorkspaceParams.RepositoryName.IsEmpty() && !WorkspaceParams.ServerUrl.IsEmpty();
491 Объявляет — const bool bInitialCommitOk = (!WorkspaceParams.bAutoInitialCommit || !WorkspaceParams.InitialCommitMessage.IsEmpty());
492 Возвращает bWorkspaceNameOk && bRepositoryNameOk && bInitialCommitOk
```

<a id="sym-154879"></a>

## SPlasticSourceControlSettings::OnWorkspaceNameCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 496 · function

```
void SPlasticSourceControlSettings::OnWorkspaceNameCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание WorkspaceParams.WorkspaceName из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–499

```
498 Записывает в WorkspaceParams.WorkspaceName значение InText
```

<a id="sym-154880"></a>

## SPlasticSourceControlSettings::GetWorkspaceName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 500 · function

```
FText SPlasticSourceControlSettings::GetWorkspaceName() const
```

AST · строки 500–503

```
502 Возвращает WorkspaceParams.WorkspaceName
```

<a id="sym-154881"></a>

## SPlasticSourceControlSettings::OnRepositoryNameCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 505 · function

```
void SPlasticSourceControlSettings::OnRepositoryNameCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание WorkspaceParams.RepositoryName из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 505–508

```
507 Записывает в WorkspaceParams.RepositoryName значение InText
```

<a id="sym-154882"></a>

## SPlasticSourceControlSettings::GetRepositoryName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 509 · function

```
FText SPlasticSourceControlSettings::GetRepositoryName() const
```

AST · строки 509–512

```
511 Возвращает WorkspaceParams.RepositoryName
```

<a id="sym-154883"></a>

## SPlasticSourceControlSettings::OnServerUrlCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 514 · function

```
void SPlasticSourceControlSettings::OnServerUrlCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание WorkspaceParams.ServerUrl из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 514–517

```
516 Записывает в WorkspaceParams.ServerUrl значение InText
```

<a id="sym-154884"></a>

## SPlasticSourceControlSettings::GetServerUrl

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 518 · function

```
FText SPlasticSourceControlSettings::GetServerUrl() const
```

AST · строки 518–521

```
520 Возвращает WorkspaceParams.ServerUrl
```

<a id="sym-154885"></a>

## SPlasticSourceControlSettings::CreatePartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 523 · function

```
bool SPlasticSourceControlSettings::CreatePartialWorkspace() const
```

AST · строки 523–526

```
525 Возвращает WorkspaceParams.bCreatePartialWorkspace
```

<a id="sym-154886"></a>

## SPlasticSourceControlSettings::OnCheckedCreatePartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 528 · function

```
void SPlasticSourceControlSettings::OnCheckedCreatePartialWorkspace(ECheckBoxState NewCheckedState)
```

AST · строки 528–531

```
530 Записывает в WorkspaceParams.bCreatePartialWorkspace значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-154887"></a>

## SPlasticSourceControlSettings::CanAutoCreateIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 533 · function

```
bool SPlasticSourceControlSettings::CanAutoCreateIgnoreFile() const
```

AST · строки 533–537

```
535 Объявляет — const bool bIgnoreFileFound = FPaths::FileExists(GetIgnoreFileName());
536 Возвращает !bIgnoreFileFound
```

<a id="sym-154888"></a>

## SPlasticSourceControlSettings::OnCheckedCreateIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 539 · function

```
void SPlasticSourceControlSettings::OnCheckedCreateIgnoreFile(ECheckBoxState NewCheckedState)
```

AST · строки 539–542

```
541 Записывает в bAutoCreateIgnoreFile значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-154889"></a>

## SPlasticSourceControlSettings::OnCheckedInitialCommit

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 544 · function

```
void SPlasticSourceControlSettings::OnCheckedInitialCommit(ECheckBoxState NewCheckedState)
```

AST · строки 544–547

```
546 Записывает в WorkspaceParams.bAutoInitialCommit значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-154890"></a>

## SPlasticSourceControlSettings::OnInitialCommitMessageCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 549 · function

```
void SPlasticSourceControlSettings::OnInitialCommitMessageCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Выполняет присваивание WorkspaceParams.InitialCommitMessage из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в WorkspaceParams.InitialCommitMessage значение InText
```

<a id="sym-154891"></a>

## SPlasticSourceControlSettings::GetInitialCommitMessage

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 554 · function

```
FText SPlasticSourceControlSettings::GetInitialCommitMessage() const
```

AST · строки 554–557

```
556 Возвращает WorkspaceParams.InitialCommitMessage
```

<a id="sym-154892"></a>

## SPlasticSourceControlSettings::OnClickedCreatePlasticWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 560 · function

```
FReply SPlasticSourceControlSettings::OnClickedCreatePlasticWorkspace()
```

AST · строки 560–576

```
562 Вызывает UE_LOGF(LogSourceControl, Log, "CreatePlasticWorkspace(%ls, %ls, %ls) PartialWorkspace=%d CreateIgnore=%d Commit=%d", *WorkspaceParams.WorkspaceName.ToString(), *WorkspaceParams.RepositoryName.ToString(), *WorkspaceParams.ServerUrl.ToString(), WorkspaceParams.bCreatePartialWorkspace, bAutoCreateIgnoreFile, WorkspaceParams.bAutoInitialCommit)
566 Если (bAutoCreateIgnoreFile)
569   Вызывает CreateIgnoreFile()
573 Вызывает FPlasticSourceControlModule::Get().GetWorkspaceCreation().MakeWorkspace(WorkspaceParams)
575 Возвращает FReply::Handled()
```

<a id="sym-154893"></a>

## SPlasticSourceControlSettings::CanAddIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 579 · function

```
EVisibility SPlasticSourceControlSettings::CanAddIgnoreFile() const
```

AST · строки 579–584

```
581 Объявляет — const bool bPlasticWorkspaceFound = FPlasticSourceControlModule::Get().GetProvider().IsWorkspaceFound();
582 Объявляет — const bool bIgnoreFileFound = FPaths::FileExists(GetIgnoreFileName());
583 Возвращает (bPlasticWorkspaceFound && !bIgnoreFileFound) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-154894"></a>

## SPlasticSourceControlSettings::OnClickedAddIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 587 · function

```
FReply SPlasticSourceControlSettings::OnClickedAddIgnoreFile() const
```

AST · строки 587–601

```
589 Если (CreateIgnoreFile())
592   Объявляет — TArray<FString> InfoMessages;
593   Объявляет — TArray<FString> ErrorMessages;
594   Объявляет — TArray<FString> Parameters;
595   Вызывает Parameters.Add(TEXT("-R"))
596   Объявляет — TArray<FString> Files;
597   Вызывает Files.Add(TEXT("ignore.conf"))
598   Вызывает PlasticSourceControlUtils::RunCommand(TEXT("add"), Parameters, Files, InfoMessages, ErrorMessages)
600 Возвращает FReply::Handled()
```

<a id="sym-154895"></a>

## SPlasticSourceControlSettings::OnCheckedUpdateStatusAtStartup

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 603 · function

```
void SPlasticSourceControlSettings::OnCheckedUpdateStatusAtStartup(ECheckBoxState NewCheckedState)
```

AST · строки 603–608

```
605 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
606 Вызывает PlasticSettings.SetUpdateStatusAtStartup(NewCheckedState == ECheckBoxState::Checked)
607 Вызывает PlasticSettings.SaveSettings()
```

<a id="sym-154896"></a>

## SPlasticSourceControlSettings::IsUpdateStatusAtStartupChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 610 · function

```
ECheckBoxState SPlasticSourceControlSettings::IsUpdateStatusAtStartupChecked() const
```

AST · строки 610–614

```
612 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
613 Возвращает PlasticSettings.GetUpdateStatusAtStartup() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-154897"></a>

## SPlasticSourceControlSettings::OnCheckedUpdateStatusOtherBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 616 · function

```
void SPlasticSourceControlSettings::OnCheckedUpdateStatusOtherBranches(ECheckBoxState NewCheckedState)
```

AST · строки 616–621

```
618 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
619 Вызывает PlasticSettings.SetUpdateStatusOtherBranches(NewCheckedState == ECheckBoxState::Checked)
620 Вызывает PlasticSettings.SaveSettings()
```

<a id="sym-154898"></a>

## SPlasticSourceControlSettings::IsUpdateStatusOtherBranchesChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 623 · function

```
ECheckBoxState SPlasticSourceControlSettings::IsUpdateStatusOtherBranchesChecked() const
```

AST · строки 623–627

```
625 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
626 Возвращает PlasticSettings.GetUpdateStatusOtherBranches() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-154899"></a>

## SPlasticSourceControlSettings::OnCheckedViewLocalChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 629 · function

```
void SPlasticSourceControlSettings::OnCheckedViewLocalChanges(ECheckBoxState NewCheckedState)
```

AST · строки 629–634

```
631 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
632 Вызывает PlasticSettings.SetViewLocalChanges(NewCheckedState == ECheckBoxState::Checked)
633 Вызывает PlasticSettings.SaveSettings()
```

<a id="sym-154900"></a>

## SPlasticSourceControlSettings::IsViewLocalChangesChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 636 · function

```
ECheckBoxState SPlasticSourceControlSettings::IsViewLocalChangesChecked() const
```

AST · строки 636–640

```
638 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
639 Возвращает PlasticSettings.GetViewLocalChanges() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-154901"></a>

## SPlasticSourceControlSettings::OnCheckedEnableVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 642 · function

```
void SPlasticSourceControlSettings::OnCheckedEnableVerboseLogs(ECheckBoxState NewCheckedState)
```

AST · строки 642–649

```
644 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
645 Вызывает PlasticSettings.SetEnableVerboseLogs(NewCheckedState == ECheckBoxState::Checked)
646 Вызывает PlasticSettings.SaveSettings()
648 Вызывает PlasticSourceControlUtils::SwitchVerboseLogs(NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-154902"></a>

## SPlasticSourceControlSettings::IsEnableVerboseLogsChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 651 · function

```
ECheckBoxState SPlasticSourceControlSettings::IsEnableVerboseLogsChecked() const
```

AST · строки 651–655

```
653 Объявляет — FPlasticSourceControlSettings& PlasticSettings = FPlasticSourceControlModule::Get().GetProvider().AccessSettings();
654 Возвращает PlasticSettings.GetEnableVerboseLogs() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-154903"></a>

## SPlasticSourceControlSettings::GetIgnoreFileName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 658 · function

```
const FString SPlasticSourceControlSettings::GetIgnoreFileName() const
```

AST · строки 658–663

```
660 Объявляет — const FString PathToWorkspaceRoot = FPlasticSourceControlModule::Get().GetProvider().GetPathToWorkspaceRoot();
661 Объявляет — const FString IgnoreFileName = FPaths::Combine(*PathToWorkspaceRoot, TEXT("ignore.conf"));
662 Возвращает IgnoreFileName
```

<a id="sym-154904"></a>

## SPlasticSourceControlSettings::CreateIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.cpp, строка 666 · function

```
bool SPlasticSourceControlSettings::CreateIgnoreFile() const
```

AST · строки 666–670

```
668 Объявляет — const FString IgnoreFileContent = TEXT("Binaries\nBuild\nDerivedDataCache\nIntermediate\nSaved\nScript\nenc_temp_folder\n.idea\n.vscode\n.vs\n.ignore\n*.VC.db\n*.opensdf\n*.opendb\n*.sdf\n*.sln\n*.suo\n*.code-workspace\n*.xcodeproj\n*.xcworkspace");
669 Возвращает FFileHelper::SaveStringToFile(IgnoreFileContent, *GetIgnoreFileName(), FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-154905"></a>

## SPlasticSourceControlSettings::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 17 · function

```
SPlasticSourceControlSettings::SLATE_BEGIN_ARGS(SPlasticSourceControlSettings)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-154906"></a>

## SPlasticSourceControlSettings::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 22 · prototype

```
void SPlasticSourceControlSettings::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0155.md#sym-154869)

<a id="sym-154907"></a>

## SPlasticSourceControlSettings::PlasticNotAvailable

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 25 · prototype

```
EVisibility SPlasticSourceControlSettings::PlasticNotAvailable() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154871)

<a id="sym-154908"></a>

## SPlasticSourceControlSettings::GetBinaryPathText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 28 · prototype

```
FText SPlasticSourceControlSettings::GetBinaryPathText() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154872)

Комментарий исходника

```
Delegate to get cm binary path from settings
```

<a id="sym-154909"></a>

## SPlasticSourceControlSettings::OnBinaryPathTextCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 31 · prototype

```
void SPlasticSourceControlSettings::OnBinaryPathTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0155.md#sym-154873)

Комментарий исходника

```
Delegate to commit cm binary path to settings
```

<a id="sym-154910"></a>

## SPlasticSourceControlSettings::GetVersions

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 34 · prototype

```
FText SPlasticSourceControlSettings::GetVersions() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154874)

Комментарий исходника

```
Delegate to get workspace root and user name from provider
```

<a id="sym-154911"></a>

## SPlasticSourceControlSettings::GetPathToWorkspaceRoot

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 35 · prototype

```
FText SPlasticSourceControlSettings::GetPathToWorkspaceRoot() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154875)

<a id="sym-154912"></a>

## SPlasticSourceControlSettings::GetUserName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 36 · prototype

```
FText SPlasticSourceControlSettings::GetUserName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154876)

<a id="sym-154913"></a>

## SPlasticSourceControlSettings::CanCreatePlasticWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 39 · prototype

```
EVisibility SPlasticSourceControlSettings::CanCreatePlasticWorkspace() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154877)

Комментарий исходника

```
Delegate to create a new Plastic workspace and repository
```

<a id="sym-154914"></a>

## SPlasticSourceControlSettings::IsReadyToCreatePlasticWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 40 · prototype

```
bool SPlasticSourceControlSettings::IsReadyToCreatePlasticWorkspace() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154878)

<a id="sym-154915"></a>

## SPlasticSourceControlSettings::OnWorkspaceNameCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 41 · prototype

```
void SPlasticSourceControlSettings::OnWorkspaceNameCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0155.md#sym-154879)

<a id="sym-154916"></a>

## SPlasticSourceControlSettings::GetWorkspaceName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 42 · prototype

```
FText SPlasticSourceControlSettings::GetWorkspaceName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154880)

<a id="sym-154917"></a>

## SPlasticSourceControlSettings::OnRepositoryNameCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 43 · prototype

```
void SPlasticSourceControlSettings::OnRepositoryNameCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0155.md#sym-154881)

<a id="sym-154918"></a>

## SPlasticSourceControlSettings::GetRepositoryName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 44 · prototype

```
FText SPlasticSourceControlSettings::GetRepositoryName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154882)

<a id="sym-154919"></a>

## SPlasticSourceControlSettings::OnServerUrlCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 45 · prototype

```
void SPlasticSourceControlSettings::OnServerUrlCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0155.md#sym-154883)

<a id="sym-154920"></a>

## SPlasticSourceControlSettings::GetServerUrl

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 46 · prototype

```
FText SPlasticSourceControlSettings::GetServerUrl() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154884)

<a id="sym-154921"></a>

## SPlasticSourceControlSettings::CreatePartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 47 · prototype

```
bool SPlasticSourceControlSettings::CreatePartialWorkspace() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154885)

<a id="sym-154922"></a>

## SPlasticSourceControlSettings::OnCheckedCreatePartialWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 48 · prototype

```
void SPlasticSourceControlSettings::OnCheckedCreatePartialWorkspace(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154886)

<a id="sym-154923"></a>

## SPlasticSourceControlSettings::CanAutoCreateIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 49 · prototype

```
bool SPlasticSourceControlSettings::CanAutoCreateIgnoreFile() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154887)

<a id="sym-154924"></a>

## SPlasticSourceControlSettings::OnCheckedCreateIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 50 · prototype

```
void SPlasticSourceControlSettings::OnCheckedCreateIgnoreFile(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154888)

<a id="sym-154925"></a>

## SPlasticSourceControlSettings::OnCheckedUpdateStatusAtStartup

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 53 · prototype

```
void SPlasticSourceControlSettings::OnCheckedUpdateStatusAtStartup(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154895)

<a id="sym-154926"></a>

## SPlasticSourceControlSettings::IsUpdateStatusAtStartupChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 54 · prototype

```
ECheckBoxState SPlasticSourceControlSettings::IsUpdateStatusAtStartupChecked() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154896)

<a id="sym-154927"></a>

## SPlasticSourceControlSettings::OnCheckedUpdateStatusOtherBranches

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 56 · prototype

```
void SPlasticSourceControlSettings::OnCheckedUpdateStatusOtherBranches(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154897)

<a id="sym-154928"></a>

## SPlasticSourceControlSettings::IsUpdateStatusOtherBranchesChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 57 · prototype

```
ECheckBoxState SPlasticSourceControlSettings::IsUpdateStatusOtherBranchesChecked() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154898)

<a id="sym-154929"></a>

## SPlasticSourceControlSettings::OnCheckedViewLocalChanges

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 59 · prototype

```
void SPlasticSourceControlSettings::OnCheckedViewLocalChanges(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154899)

<a id="sym-154930"></a>

## SPlasticSourceControlSettings::IsViewLocalChangesChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 60 · prototype

```
ECheckBoxState SPlasticSourceControlSettings::IsViewLocalChangesChecked() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154900)

<a id="sym-154931"></a>

## SPlasticSourceControlSettings::OnCheckedEnableVerboseLogs

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 62 · prototype

```
void SPlasticSourceControlSettings::OnCheckedEnableVerboseLogs(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154901)

<a id="sym-154932"></a>

## SPlasticSourceControlSettings::IsEnableVerboseLogsChecked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 63 · prototype

```
ECheckBoxState SPlasticSourceControlSettings::IsEnableVerboseLogsChecked() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154902)

<a id="sym-154933"></a>

## SPlasticSourceControlSettings::OnCheckedInitialCommit

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 65 · prototype

```
void SPlasticSourceControlSettings::OnCheckedInitialCommit(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0155.md#sym-154889)

<a id="sym-154934"></a>

## SPlasticSourceControlSettings::OnInitialCommitMessageCommited

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 66 · prototype

```
void SPlasticSourceControlSettings::OnInitialCommitMessageCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0155.md#sym-154890)

<a id="sym-154935"></a>

## SPlasticSourceControlSettings::GetInitialCommitMessage

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 67 · prototype

```
FText SPlasticSourceControlSettings::GetInitialCommitMessage() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154891)

<a id="sym-154936"></a>

## SPlasticSourceControlSettings::OnClickedCreatePlasticWorkspace

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 69 · prototype

```
FReply SPlasticSourceControlSettings::OnClickedCreatePlasticWorkspace()
```

[Разбор связанной реализации](symbols-0155.md#sym-154892)

<a id="sym-154937"></a>

## SPlasticSourceControlSettings::CanAddIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 75 · prototype

```
EVisibility SPlasticSourceControlSettings::CanAddIgnoreFile() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154893)

Комментарий исходника

```
Delegate to add a Plastic ignore.conf file to an existing Plastic workspace
```

<a id="sym-154938"></a>

## SPlasticSourceControlSettings::OnClickedAddIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 76 · prototype

```
FReply SPlasticSourceControlSettings::OnClickedAddIgnoreFile() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154894)

<a id="sym-154939"></a>

## SPlasticSourceControlSettings::GetIgnoreFileName

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 78 · prototype

```
const FString SPlasticSourceControlSettings::GetIgnoreFileName() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154903)

<a id="sym-154940"></a>

## SPlasticSourceControlSettings::CreateIgnoreFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlSettings.h, строка 79 · prototype

```
bool SPlasticSourceControlSettings::CreateIgnoreFile() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154904)

<a id="sym-154941"></a>

## SPlasticSourceControlStatusBar::Construct

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.cpp, строка 17 · function

```
void SPlasticSourceControlStatusBar::Construct(const FArguments & InArgs)
```

AST · строки 17–47

```
19 Операция — ChildSlot [ SNew(SButton) .ContentPadding(FMargin(6.0f, 0.0f)) .ToolTipText(LOCTEXT("PlasticBranchesWindowTooltip", "Open the Branches window.")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPlasticSourceControlStatusBar::OnClicked) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SourceControl.Branch")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text_Lambda([this]() { return GetStatusBarText(); }) ] ] ]
```

<a id="sym-154942"></a>

## SPlasticSourceControlStatusBar::Construct::__anon9fe4f2f60102

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.cpp, строка 43 · function

```
SPlasticSourceControlStatusBar::Construct::__anon9fe4f2f60102()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [this]
43 Возвращает GetStatusBarText()
```

<a id="sym-154943"></a>

## SPlasticSourceControlStatusBar::GetStatusBarText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.cpp, строка 49 · function

```
FText SPlasticSourceControlStatusBar::GetStatusBarText() const
```

AST · строки 49–52

```
50 Операция — ;
51 Возвращает FText::FromString(FPlasticSourceControlModule::Get().GetProvider().GetWorkspaceSelector())
```

<a id="sym-154944"></a>

## SPlasticSourceControlStatusBar::OnClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.cpp, строка 54 · function

```
FReply SPlasticSourceControlStatusBar::OnClicked()
```

AST · строки 54–59

```
56 Вызывает FPlasticSourceControlModule::Get().GetBranchesWindow().OpenTab()
58 Возвращает FReply::Handled()
```

<a id="sym-154945"></a>

## SPlasticSourceControlStatusBar::SLATE_BEGIN_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.h, строка 17 · function

```
SPlasticSourceControlStatusBar::SLATE_BEGIN_ARGS(SPlasticSourceControlStatusBar)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-154946"></a>

## SPlasticSourceControlStatusBar::SLATE_END_ARGS

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.h, строка 18 · prototype

```
SPlasticSourceControlStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-154947"></a>

## SPlasticSourceControlStatusBar::GetStatusBarText

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.h, строка 23 · prototype

```
FText SPlasticSourceControlStatusBar::GetStatusBarText() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154943)

<a id="sym-154948"></a>

## SPlasticSourceControlStatusBar::OnClicked

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SPlasticSourceControlStatusBar.h, строка 25 · prototype

```
FReply SPlasticSourceControlStatusBar::OnClicked()
```

[Разбор связанной реализации](symbols-0155.md#sym-154944)

<a id="sym-154949"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.cpp, строка 11 · function

```
FScopedTempFile::FScopedTempFile()
```

AST · строки 11–14

```
11 Инициализирует — : FScopedTempFile(TEXT("Temp-"), TEXT(".xml"))
13 Пустое тело функции.
```

<a id="sym-154950"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.cpp, строка 16 · function

```
FScopedTempFile::FScopedTempFile(const FString & InPrefix,const FString & InExtension)
```

AST · строки 16–19

```
18 Записывает в Filename значение FPaths::CreateTempFilename(*FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir()), *InPrefix, *InExtension)
```

<a id="sym-154951"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.cpp, строка 21 · function

```
FScopedTempFile::FScopedTempFile(const FString & InText)
```

AST · строки 21–28

```
21 Инициализирует — : FScopedTempFile(TEXT("Temp-"), TEXT(".txt"))
24 Если (!FFileHelper::SaveStringToFile(InText, *Filename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
26   Вызывает UE_LOGF(LogSourceControl, Error, "Failed to write to temp file: %ls", *Filename)
```

<a id="sym-154952"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.cpp, строка 30 · function

```
FScopedTempFile::FScopedTempFile(const FText & InText)
```

AST · строки 30–33

```
30 Инициализирует — : FScopedTempFile(InText.ToString())
32 Пустое тело функции.
```

<a id="sym-154953"></a>

## FScopedTempFile::~FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.cpp, строка 35 · function

```
FScopedTempFile::~FScopedTempFile()
```

AST · строки 35–44

```
37 Если (FPaths::FileExists(Filename))
39   Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*Filename))
41     Вызывает UE_LOGF(LogSourceControl, Error, "Failed to delete temp file: %ls", *Filename)
```

<a id="sym-154954"></a>

## FScopedTempFile::GetFilename

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.cpp, строка 46 · function

```
const FString & FScopedTempFile::GetFilename() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Filename
```

<a id="sym-154955"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.h, строка 14 · prototype

```
FScopedTempFile::FScopedTempFile()
```

[Разбор связанной реализации](symbols-0155.md#sym-154949)

Комментарий исходника

```
Default constructor - only hold a temp filename
```

<a id="sym-154956"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.h, строка 15 · prototype

```
FScopedTempFile::FScopedTempFile(const FString & InPrefix,const FString & InExtension)
```

[Разбор связанной реализации](symbols-0155.md#sym-154950)

<a id="sym-154957"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.h, строка 18 · prototype

```
FScopedTempFile::FScopedTempFile(const FString & InText)
```

[Разбор связанной реализации](symbols-0155.md#sym-154951)

Комментарий исходника

```
Constructor - open & write string to temp file
```

<a id="sym-154958"></a>

## FScopedTempFile::FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.h, строка 19 · prototype

```
FScopedTempFile::FScopedTempFile(const FText & InText)
```

[Разбор связанной реализации](symbols-0155.md#sym-154952)

<a id="sym-154959"></a>

## FScopedTempFile::~FScopedTempFile

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.h, строка 22 · prototype

```
FScopedTempFile::~FScopedTempFile()
```

[Разбор связанной реализации](symbols-0155.md#sym-154953)

Комментарий исходника

```
Destructor - delete temp file
```

<a id="sym-154960"></a>

## FScopedTempFile::GetFilename

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/ScopedTempFile.h, строка 25 · prototype

```
const FString & FScopedTempFile::GetFilename() const
```

[Разбор связанной реализации](symbols-0155.md#sym-154954)

Комментарий исходника

```
Get the filename of this temp file - empty if it failed to be created
```

<a id="sym-154961"></a>

## FSoftwareVersion::FSoftwareVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.cpp, строка 5 · function

```
FSoftwareVersion::FSoftwareVersion(FString && InVersionString)
```

AST · строки 5–17

```
7 Записывает в String значение MoveTemp(InVersionString)
8 Объявляет — TArray<FString> VersionElements;
9 Вызывает String.ParseIntoArray(VersionElements, TEXT("."))
10 Если (VersionElements.Num() == 4)
12   Записывает в Major значение FCString::Atoi(*VersionElements[0])
13   Записывает в Minor значение FCString::Atoi(*VersionElements[1])
14   Записывает в Patch значение FCString::Atoi(*VersionElements[2])
15   Записывает в Changeset значение FCString::Atoi(*VersionElements[3])
```

<a id="sym-154962"></a>

## operator ==

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.cpp, строка 19 · function

```
bool operator ==(const FSoftwareVersion & Rhs,const FSoftwareVersion & Lhs)
```

AST · строки 19–22

```
21 Возвращает (Rhs.Major == Lhs.Major) && (Rhs.Minor == Lhs.Minor) && (Rhs.Patch == Lhs.Patch) && (Rhs.Changeset == Lhs.Changeset)
```

<a id="sym-154963"></a>

## operator <

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.cpp, строка 24 · function

```
bool operator <(const FSoftwareVersion & Rhs,const FSoftwareVersion & Lhs)
```

AST · строки 24–35

```
26 Если (Rhs.Major < Lhs.Major)
26   Возвращает true
27 Если (Rhs.Major > Lhs.Major)
27   Возвращает false
28 Если (Rhs.Minor < Lhs.Minor)
28   Возвращает true
29 Если (Rhs.Minor > Lhs.Minor)
29   Возвращает false
30 Если (Rhs.Patch < Lhs.Patch)
30   Возвращает true
31 Если (Rhs.Patch > Lhs.Patch)
31   Возвращает false
32 Если (Rhs.Changeset < Lhs.Changeset)
32   Возвращает true
33 Если (Rhs.Changeset > Lhs.Changeset)
33   Возвращает false
34 Возвращает false
```

<a id="sym-154964"></a>

## operator >=

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.cpp, строка 37 · function

```
bool operator >=(const FSoftwareVersion & Rhs,const FSoftwareVersion & Lhs)
```

AST · строки 37–40

```
39 Возвращает !(Rhs < Lhs)
```

<a id="sym-154965"></a>

## FSoftwareVersion::FSoftwareVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.h, строка 12 · function

```
FSoftwareVersion::FSoftwareVersion()
```

AST · строки 12–12

```
12 Инициализирует — : String(TEXT("<unknown-version>"))
12 Пустое тело функции.
```

<a id="sym-154966"></a>

## FSoftwareVersion::FSoftwareVersion

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.h, строка 14 · prototype

```
FSoftwareVersion::FSoftwareVersion(FString && InVersionString)
```

[Разбор связанной реализации](symbols-0155.md#sym-154961)

<a id="sym-154967"></a>

## operator ==

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.h, строка 24 · prototype

```
bool operator ==(const FSoftwareVersion & Rhs,const FSoftwareVersion & Lhs)
```

[Разбор связанной реализации](symbols-0155.md#sym-154962)

<a id="sym-154968"></a>

## operator <

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.h, строка 25 · prototype

```
bool operator <(const FSoftwareVersion & Rhs,const FSoftwareVersion & Lhs)
```

[Разбор связанной реализации](symbols-0155.md#sym-154963)

<a id="sym-154969"></a>

## operator >=

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/Private/SoftwareVersion.h, строка 26 · prototype

```
bool operator >=(const FSoftwareVersion & Rhs,const FSoftwareVersion & Lhs)
```

[Разбор связанной реализации](symbols-0155.md#sym-154964)

<a id="sym-154970"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPluginUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-154971"></a>

## PluginUtils::ConstructPackageName

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 49 · function

```
FString PluginUtils::ConstructPackageName(const FString & RootPath,const TCHAR * Filename)
```

AST · строки 49–67

```
51 Объявляет — FString PackageName;
53 Объявляет — const FString ContentPath = FPaths::Combine(RootPath, TEXT("Content"));
54 Если (FPaths::IsUnderDirectory(Filename, ContentPath))
56   Объявляет — FStringView RelativePkgPath;
57   Если (FPathViews::TryMakeChildPathRelativeTo(Filename, ContentPath, RelativePkgPath))
59     Записывает в RelativePkgPath значение FPathViews::GetBaseFilenameWithPath(RelativePkgPath)
60     Если (RelativePkgPath.Len() > 0 && !RelativePkgPath.EndsWith(TEXT("/")))
62       Записывает в PackageName значение FPaths::Combine(TEXT("/"), FPaths::GetBaseFilename(RootPath), RelativePkgPath)
66 Возвращает PackageName
```

<a id="sym-154972"></a>

## PluginUtils::CopyPluginTemplateFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 69 · function

```
bool PluginUtils::CopyPluginTemplateFolder(const TCHAR * DestinationDirectory,const TCHAR * Source,const FString & PluginName,const FString & NameToReplace,TArray<FCoreRedirect> & InOutCoreRedirectList,TArray<FString> & InOutFilePathsWritten,FText * OutFailReason=nullptr)
```

AST · строки 69–256

```
71 Вызывает check(DestinationDirectory)
72 Вызывает check(Source)
74 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
76 Объявляет — FString DestDir(DestinationDirectory);
77 Вызывает FPaths::NormalizeDirectoryName(DestDir)
79 Объявляет — FString SourceDir(Source);
80 Вызывает FPaths::NormalizeDirectoryName(SourceDir)
83 Если (!PlatformFile.DirectoryExists(*SourceDir))
85   Если (OutFailReason)
87     Записывает в *OutFailReason значение FText::Format(LOCTEXT("InvalidPluginTemplateFolder", "Plugin template folder doesn't exist\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(SourceDir)))
89   Возвращает false
93 Если (!PlatformFile.DirectoryExists(*DestDir) && !PlatformFile.CreateDirectoryTree(*DestDir))
95   Если (OutFailReason)
97     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailedToCreateDestinationFolder", "Failed to create destination folder\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(DestDir)))
99   Возвращает false
103 Операция — struct FCopyPluginFilesAndDirs : public IPlatformFile::FDirectoryVisitor { IPlatformFile& PlatformFile; const TCHAR* SourceRoot; const TCHAR* DestRoot; const FString& PluginName; const FString& NameToReplace; TArray<FString> NameReplacementFileTypes; TArray<FString> IgnoredFileTypes; TArray<FString> CopyUnmodifiedFileTypes; TArray<FString>& FilePathsWritten; FText* FailReason; TArray<FCoreRedirect>& CoreRedirectList; FCopyPluginFilesAndDirs(IPlatformFile& InPlatformFile, const TCHAR* InSourceRoot, const TCHAR* InDestRoot, const FString& InPluginName, const FString& InNameToReplace, TArray<FString>& InFilePathsWritten, TArray<FCoreRedirect>& CoreRedirectList, FText* InFailReason) : PlatformFile(InPlatformFile) , SourceRoot(InSourceRoot) , DestRoot(InDestRoot) , PluginName(InPluginName) , NameToReplace(InNameToReplace) , FilePathsWritten(InFilePathsWritten) , FailReason(InFailReason) , CoreRedirectList(CoreRedirectList) { // Which file types we want to replace instances of PLUGIN_NAME with the new Plugin Name NameReplacementFileTypes.Add(TEXT("cs")); NameReplacementFileTypes.Add(TEXT("cpp")); NameReplacementFileTypes.Add(TEXT("h")); NameReplacementFileTypes.Add(TEXT("vcxproj")); NameReplacementFileTypes.Add(TEXT("uplugin")); // Which file types do we want to ignore IgnoredFileTypes.Add(TEXT("opensdf")); IgnoredFileTypes.Add(TEXT("sdf")); IgnoredFileTypes.Add(TEXT("user")); IgnoredFileTypes.Add(TEXT("suo")); // Which file types do we want to copy completely unmodified CopyUnmodifiedFileTypes.Add(TEXT("uasset")); CopyUnmodifiedFileTypes.Add(TEXT("umap")); } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { FString NewName(FilenameOrDirectory); // change the root and rename paths/files NewName.RemoveFromStart(SourceRoot); NewName = NewName.Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive); NewName = FPaths::Combine(DestRoot, *NewName); if (bIsDirectory) { // create new directory structure if (!PlatformFile.CreateDirectoryTree(*NewName) && !PlatformFile.DirectoryExists(*NewName)) { if (FailReason) { *FailReason = FText::Format(LOCTEXT("FailedToCreatePluginSubFolder", "Failed to create plugin subfolder\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(NewName))); } return false; } } else { FString NewExt = FPaths::GetExtension(FilenameOrDirectory); if (!IgnoredFileTypes.Contains(NewExt)) { if (CopyUnmodifiedFileTypes.Contains(NewExt)) { // Copy unmodified files with the original name, but do rename the directories FString CleanFilename = FPaths::GetCleanFilename(FilenameOrDirectory); FString CopyToPath = FPaths::GetPath(NewName); NewName = FPaths::Combine(CopyToPath, CleanFilename); // Redirect the template package name to the generated package name to fix up internal references. FString SourcePackageName = ConstructPackageName(SourceRoot, FilenameOrDirectory); FString DestPackageName = ConstructPackageName(DestRoot, *NewName); CoreRedirectList.Add(FCoreRedirect(ECoreRedirectFlags::Type_Package, SourcePackageName, DestPackageName)); } if (PlatformFile.FileExists(*NewName)) { // Delete destination file if it exists PlatformFile.DeleteFile(*NewName); } // If file of specified extension - open the file as text and replace PLUGIN_NAME in there before saving const bool bIsTagsIni = NewExt.Equals(TEXT("ini")) && NewName.Contains(TEXT("/Config/Tags/")); if (NameReplacementFileTypes.Contains(NewExt) || bIsTagsIni) { FString OutFileContents; if (!FFileHelper::LoadFileToString(OutFileContents, FilenameOrDirectory)) { if (FailReason) { *FailReason = FText::Format(LOCTEXT("FailedToReadPluginTemplateFile", "Failed to read plugin template file\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(FilenameOrDirectory))); } return false; } OutFileContents = OutFileContents.Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive); // For some content, we also want to export a PLUGIN_NAME_API text macro, which requires that the plugin name // be all capitalized FString ReplaceNameAPI = NameToReplace + TEXT("_API"); OutFileContents = OutFileContents.Replace(*ReplaceNameAPI, *ReplaceNameAPI.ToUpper(), ESearchCase::CaseSensitive); // Special case the .uplugin as we may be copying a real plugin and the filename will not be named PLUGIN_NAME // as it needs to be loaded by the editor. Ensure the new plugin name is used. if (NewExt == TEXT("uplugin")) { FString CopyToPath = FPaths::GetPath(NewName); NewName = FPaths::Combine(CopyToPath, PluginName) + TEXT(".uplugin"); } if (!FFileHelper::SaveStringToFile(OutFileContents, *NewName)) { if (FailReason) { *FailReason = FText::Format(LOCTEXT("FailedToWritePluginFile", "Failed to write plugin file\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(NewName))); } return false; } } else { // Copy file from source if (!PlatformFile.CopyFile(*NewName, FilenameOrDirectory)) { // Not all files could be copied if (FailReason) { *FailReason = FText::Format(LOCTEXT("FailedToCopyPluginTemplateFile", "Failed to copy plugin template file\nFrom: {0}\nTo: {1}"), FText::FromString(FPaths::ConvertRelativePathToFull(FilenameOrDirectory)), FText::FromString(FPaths::ConvertRelativePathToFull(NewName))); } return false; } } FilePathsWritten.Add(NewName); } } return true; // continue searching } }
252 Объявляет — FCopyPluginFilesAndDirs CopyFilesAndDirs(PlatformFile, *SourceDir, *DestDir, PluginName, NameToReplace, InOutFilePathsWritten, InOutCoreRedirectList, OutFailReason);
255 Возвращает PlatformFile.IterateDirectoryRecursively(*SourceDir, CopyFilesAndDirs)
```

<a id="sym-154973"></a>

## PluginUtils::CopyPluginTemplateFolder::FCopyPluginFilesAndDirs::FCopyPluginFilesAndDirs

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 117 · function

```
PluginUtils::CopyPluginTemplateFolder::FCopyPluginFilesAndDirs::FCopyPluginFilesAndDirs(IPlatformFile & InPlatformFile,const TCHAR * InSourceRoot,const TCHAR * InDestRoot,const FString & InPluginName,const FString & InNameToReplace,TArray<FString> & InFilePathsWritten,TArray<FCoreRedirect> & CoreRedirectList,FText * InFailReason)
```

AST · строки 117–143

```
118 Инициализирует — : PlatformFile(InPlatformFile) , SourceRoot(InSourceRoot) , DestRoot(InDestRoot) , PluginName(InPluginName) , NameToReplace(InNameToReplace) , FilePathsWritten(InFilePathsWritten) , FailReason(InFailReason) , CoreRedirectList(CoreRedirectList)
128 Вызывает NameReplacementFileTypes.Add(TEXT("cs"))
129 Вызывает NameReplacementFileTypes.Add(TEXT("cpp"))
130 Вызывает NameReplacementFileTypes.Add(TEXT("h"))
131 Вызывает NameReplacementFileTypes.Add(TEXT("vcxproj"))
132 Вызывает NameReplacementFileTypes.Add(TEXT("uplugin"))
135 Вызывает IgnoredFileTypes.Add(TEXT("opensdf"))
136 Вызывает IgnoredFileTypes.Add(TEXT("sdf"))
137 Вызывает IgnoredFileTypes.Add(TEXT("user"))
138 Вызывает IgnoredFileTypes.Add(TEXT("suo"))
141 Вызывает CopyUnmodifiedFileTypes.Add(TEXT("uasset"))
142 Вызывает CopyUnmodifiedFileTypes.Add(TEXT("umap"))
```

<a id="sym-154974"></a>

## PluginUtils::CopyPluginTemplateFolder::FCopyPluginFilesAndDirs::Visit

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 145 · function

```
bool PluginUtils::CopyPluginTemplateFolder::FCopyPluginFilesAndDirs::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 145–248

```
147 Объявляет — FString NewName(FilenameOrDirectory);
149 Вызывает NewName.RemoveFromStart(SourceRoot)
150 Записывает в NewName значение NewName.Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive)
151 Записывает в NewName значение FPaths::Combine(DestRoot, *NewName)
153 Если (bIsDirectory)
156   Если (!PlatformFile.CreateDirectoryTree(*NewName) && !PlatformFile.DirectoryExists(*NewName))
158     Если (FailReason)
160       Записывает в *FailReason значение FText::Format(LOCTEXT("FailedToCreatePluginSubFolder", "Failed to create plugin subfolder\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(NewName)))
162     Возвращает false
165 Иначе
167   Объявляет — FString NewExt = FPaths::GetExtension(FilenameOrDirectory);
169   Если (!IgnoredFileTypes.Contains(NewExt))
171     Если (CopyUnmodifiedFileTypes.Contains(NewExt))
174       Объявляет — FString CleanFilename = FPaths::GetCleanFilename(FilenameOrDirectory);
175       Объявляет — FString CopyToPath = FPaths::GetPath(NewName);
177       Записывает в NewName значение FPaths::Combine(CopyToPath, CleanFilename)
180       Объявляет — FString SourcePackageName = ConstructPackageName(SourceRoot, FilenameOrDirectory);
181       Объявляет — FString DestPackageName = ConstructPackageName(DestRoot, *NewName);
182       Вызывает CoreRedirectList.Add(FCoreRedirect(ECoreRedirectFlags::Type_Package, SourcePackageName, DestPackageName))
185     Если (PlatformFile.FileExists(*NewName))
188       Вызывает PlatformFile.DeleteFile(*NewName)
192     Объявляет — const bool bIsTagsIni = NewExt.Equals(TEXT("ini")) && NewName.Contains(TEXT("/Config/Tags/"));
193     Если (NameReplacementFileTypes.Contains(NewExt) || bIsTagsIni)
195       Объявляет — FString OutFileContents;
196       Если (!FFileHelper::LoadFileToString(OutFileContents, FilenameOrDirectory))
198         Если (FailReason)
200           Записывает в *FailReason значение FText::Format(LOCTEXT("FailedToReadPluginTemplateFile", "Failed to read plugin template file\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(FilenameOrDirectory)))
202         Возвращает false
205       Записывает в OutFileContents значение OutFileContents.Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive)
210       Объявляет — FString ReplaceNameAPI = NameToReplace + TEXT("_API");
212       Записывает в OutFileContents значение OutFileContents.Replace(*ReplaceNameAPI, *ReplaceNameAPI.ToUpper(), ESearchCase::CaseSensitive)
216       Если (NewExt == TEXT("uplugin"))
218         Объявляет — FString CopyToPath = FPaths::GetPath(NewName);
219         Записывает в NewName значение FPaths::Combine(CopyToPath, PluginName) + TEXT(".uplugin")
222       Если (!FFileHelper::SaveStringToFile(OutFileContents, *NewName))
224         Если (FailReason)
226           Записывает в *FailReason значение FText::Format(LOCTEXT("FailedToWritePluginFile", "Failed to write plugin file\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(NewName)))
228         Возвращает false
231     Иначе
234       Если (!PlatformFile.CopyFile(*NewName, FilenameOrDirectory))
237         Если (FailReason)
239           Записывает в *FailReason значение FText::Format(LOCTEXT("FailedToCopyPluginTemplateFile", "Failed to copy plugin template file\nFrom: {0}\nTo: {1}"), FText::FromString(FPaths::ConvertRelativePathToFull(FilenameOrDirectory)), FText::FromString(FPaths::ConvertRelativePathToFull(NewName)))
241         Возвращает false
244     Вызывает FilePathsWritten.Add(NewName)
247 Возвращает true
```

<a id="sym-154975"></a>

## PluginUtils::FixupPluginTemplateAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 258 · function

```
void PluginUtils::FixupPluginTemplateAssets(const FString & PluginName,const FString & NameToReplace,TMap<FString,FString> & OutModifiedAssetPaths)
```

AST · строки 258–442

```
260 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
262 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
264 Операция — struct FFixupPluginAssets : public IPlatformFile::FDirectoryVisitor { IPlatformFile& PlatformFile; const FString& NameToReplace; const FString& PluginBaseDir; TArray<FString> FilesToScan; FFixupPluginAssets(IPlatformFile& InPlatformFile, const FString& InNameToReplace, const FString& InPluginBaseDir) : PlatformFile(InPlatformFile) , NameToReplace(InNameToReplace) , PluginBaseDir(InPluginBaseDir) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (!bIsDirectory) { FString Extension = FPaths::GetExtension(FilenameOrDirectory); // Only interested in fixing up uassets and umaps...anything else we leave alone if (Extension == TEXT("uasset") || Extension == TEXT("umap")) { FilesToScan.Add(FilenameOrDirectory); } } return true; } void ReplaceGameplayTagsInObject(UObject* Object) { if (!Object) { return; } for (TPropertyValueIterator<FProperty> It(Object->GetClass(), Object, EPropertyValueIteratorFlags::FullRecursion); It; ++It) { if (const FStructProperty* StructProperty = CastField<FStructProperty>(It.Key())) { if (UScriptStruct* StructType = StructProperty->Struct) { if (StructType->IsChildOf(FGameplayTag::StaticStruct())) { const void* PropertyValue = It.Value(); const FGameplayTag* GameplayTag = reinterpret_cast<const FGameplayTag*>(PropertyValue); if (GameplayTag && GameplayTag->IsValid() && GameplayTag->ToString().Contains(PLUGIN_NAME)) { FGameplayTag NewTag = UGameplayTagsManager::Get().RequestGameplayTag(FName(GameplayTag->ToString().Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive))); It.Key()->CopyCompleteValue(const_cast<void*>(PropertyValue), &NewTag); } } } } } } /** * Fixes up any assets that contain the PLUGIN_NAME text macro, since those need to be renamed by the engine for the change to * stick (as opposed to just renaming the file) as well as regenerating the localization ids for the assets in the plugin. */ void PerformFixup(TMap<FString, FString>& OutModifiedAssetPaths) { TArray<FAssetRenameData> AssetRenameData; if (FilesToScan.Num() > 0) { IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get(); AssetRegistry.ScanFilesSynchronous(FilesToScan); TMap<TWeakObjectPtr<UObject>, FString> AssetToOriginalFilePathMap; for (const FString& File : FilesToScan) { TArray<FAssetData> Assets; FString PackageName; if (FPackageName::TryConvertFilenameToLongPackageName(File, PackageName)) { AssetRegistry.GetAssetsByPackageName(*PackageName, Assets); } for (FAssetData AssetData : Assets) { UObject* LoadedAsset = AssetData.GetAsset(); const UClass* LoadedClass = AssetData.GetClass(EResolveClass::Yes); if (LoadedClass == UBlueprint::StaticClass()) { if (UClass* BPClass = UEditorAssetLibrary::LoadBlueprintClass(AssetData.GetPackage()->GetPathName())) { LoadedAsset = BPClass->GetDefaultObject(); USubobjectDataSubsystem* DataSubsystem = USubobjectDataSubsystem::Get(); if (ensure(DataSubsystem)) { TArray<FSubobjectDataHandle> SubobjectData; DataSubsystem->GatherSubobjectData(LoadedAsset, SubobjectData); for (const FSubobjectDataHandle& Handle : SubobjectData) { if (UObject* SubObject = const_cast<UObject*>(Handle.GetData()->GetObjectForBlueprint(Cast<UBlueprint>(LoadedAsset)))) { ReplaceGameplayTagsInObject(SubObject); } } } } } ReplaceGameplayTagsInObject(LoadedAsset); const FString AssetName = AssetData.AssetName.ToString().Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive); const FString AssetPath = AssetData.PackagePath.ToString().Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive); // When the new name and old name are an exact match the on disk asset will be missing. This is because the clean up step of RenameAssetsWithDialog deletes the old file and no new file will be created. // This behaviour is not supported by the existing editor workflows. Rather than change the functionality, the rename step can instead be skipped. if (AssetName != AssetData.AssetName) { AssetToOriginalFilePathMap.Add(AssetData.GetAsset(), File); FAssetRenameData RenameData(AssetData.GetAsset(), AssetPath, AssetName); AssetRenameData.Add(RenameData); } #if USE_STABLE_LOCALIZATION_KEYS // ANY assets created/duplicated from a plugin template should have its package localization ID reset to avoid conflicts. if (UObject* Asset = AssetData.GetAsset()) { Asset->Modify(); TextNamespaceUtil::ClearPackageNamespace(Asset); TextNamespaceUtil::EnsurePackageNamespace(Asset); } #endif // USE_STABLE_LOCALIZATION_KEYS } } if (AssetRenameData.Num() > 0) { FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); AssetToolsModule.Get().RenameAssetsWithDialog(AssetRenameData); for(const FAssetRenameData& RenamedAsset : AssetRenameData) { if (RenamedAsset.Asset.IsValid()) { if (FString* OldPath = AssetToOriginalFilePathMap.Find(RenamedAsset.Asset)) { if (const UPackage* Package = RenamedAsset.Asset->GetPackage()) { FString PackageFilename; if (FPackageName::TryConvertLongPackageNameToFilename(Package->GetName(), PackageFilename, Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension())) { FString FullOldPath = FPaths::ConvertRelativePathToFull(*OldPath); FPaths::RemoveDuplicateSlashes(FullOldPath); OutModifiedAssetPaths.Add(FullOldPath, PackageFilename); } } } } } } } } }
432 Если (Plugin.IsValid())
434   Вызывает UGameplayTagsManager::Get().AddTagIniSearchPath(Plugin->GetBaseDir() / TEXT("Config") / TEXT("Tags"))
435   Вызывает UGameplayTagsManager::Get().EditorRefreshGameplayTagTree()
437   Объявляет — const FString PluginBaseDir = Plugin->GetBaseDir();
438   Объявляет — FFixupPluginAssets FixupPluginAssets(PlatformFile, NameToReplace, PluginBaseDir);
439   Вызывает PlatformFile.IterateDirectoryRecursively(*PluginBaseDir, FixupPluginAssets)
440   Вызывает FixupPluginAssets.PerformFixup(OutModifiedAssetPaths)
```

<a id="sym-154976"></a>

## PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::FFixupPluginAssets

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 272 · function

```
PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::FFixupPluginAssets(IPlatformFile & InPlatformFile,const FString & InNameToReplace,const FString & InPluginBaseDir)
```

AST · строки 272–277

```
273 Инициализирует — : PlatformFile(InPlatformFile) , NameToReplace(InNameToReplace) , PluginBaseDir(InPluginBaseDir)
276 Пустое тело функции.
```

<a id="sym-154977"></a>

## PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::Visit

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 279 · function

```
bool PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 279–293

```
281 Если (!bIsDirectory)
283   Объявляет — FString Extension = FPaths::GetExtension(FilenameOrDirectory);
286   Если (Extension == TEXT("uasset") || Extension == TEXT("umap"))
288     Вызывает FilesToScan.Add(FilenameOrDirectory)
292 Возвращает true
```

<a id="sym-154978"></a>

## PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::ReplaceGameplayTagsInObject

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 295 · function

```
void PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::ReplaceGameplayTagsInObject(UObject * Object)
```

AST · строки 295–322

```
297 Если (!Object)
299   Завершает вызов без значения
302 Цикл — for (TPropertyValueIterator<FProperty> It(Object->GetClass(), Object, EPropertyValueIteratorFlags::FullRecursion); It; ++It)
304   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(It.Key()))
306     Если (UScriptStruct* StructType = StructProperty->Struct)
308       Если (StructType->IsChildOf(FGameplayTag::StaticStruct()))
310         Объявляет — const void* PropertyValue = It.Value();
312         Объявляет — const FGameplayTag* GameplayTag = reinterpret_cast<const FGameplayTag*>(PropertyValue);
313         Если (GameplayTag && GameplayTag->IsValid() && GameplayTag->ToString().Contains(PLUGIN_NAME))
315           Объявляет — FGameplayTag NewTag = UGameplayTagsManager::Get().RequestGameplayTag(FName(GameplayTag->ToString().Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive)));
316           Вызывает It.Key()->CopyCompleteValue(const_cast<void*>(PropertyValue), &NewTag)
```

<a id="sym-154979"></a>

## PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::PerformFixup

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 328 · function

```
void PluginUtils::FixupPluginTemplateAssets::FFixupPluginAssets::PerformFixup(TMap<FString,FString> & OutModifiedAssetPaths)
```

AST · строки 328–429

```
330 Объявляет — TArray<FAssetRenameData> AssetRenameData;
332 Если (FilesToScan.Num() > 0)
334   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
335   Вызывает AssetRegistry.ScanFilesSynchronous(FilesToScan)
337   Объявляет — TMap<TWeakObjectPtr<UObject>, FString> AssetToOriginalFilePathMap;
338   Перебор — for (const FString& File : FilesToScan)
340     Объявляет — TArray<FAssetData> Assets;
342     Объявляет — FString PackageName;
343     Если (FPackageName::TryConvertFilenameToLongPackageName(File, PackageName))
345       Вызывает AssetRegistry.GetAssetsByPackageName(*PackageName, Assets)
348     Перебор — for (FAssetData AssetData : Assets)
350       Объявляет — UObject* LoadedAsset = AssetData.GetAsset();
351       Объявляет — const UClass* LoadedClass = AssetData.GetClass(EResolveClass::Yes);
352       Если (LoadedClass == UBlueprint::StaticClass())
354         Если (UClass* BPClass = UEditorAssetLibrary::LoadBlueprintClass(AssetData.GetPackage()->GetPathName()))
356           Записывает в LoadedAsset значение BPClass->GetDefaultObject()
358           Объявляет — USubobjectDataSubsystem* DataSubsystem = USubobjectDataSubsystem::Get();
360           Если (ensure(DataSubsystem))
362             Объявляет — TArray<FSubobjectDataHandle> SubobjectData;
363             Вызывает DataSubsystem->GatherSubobjectData(LoadedAsset, SubobjectData)
365             Перебор — for (const FSubobjectDataHandle& Handle : SubobjectData)
367               Если (UObject* SubObject = const_cast<UObject*>(Handle.GetData()->GetObjectForBlueprint(Cast<UBlueprint>(LoadedAsset))))
369                 Вызывает ReplaceGameplayTagsInObject(SubObject)
376       Вызывает ReplaceGameplayTagsInObject(LoadedAsset)
378       Объявляет — const FString AssetName = AssetData.AssetName.ToString().Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive);
379       Объявляет — const FString AssetPath = AssetData.PackagePath.ToString().Replace(*PLUGIN_NAME, *NameToReplace, ESearchCase::CaseSensitive);
383       Если (AssetName != AssetData.AssetName)
385         Вызывает AssetToOriginalFilePathMap.Add(AssetData.GetAsset(), File)
386         Объявляет — FAssetRenameData RenameData(AssetData.GetAsset(), AssetPath, AssetName);
388         Вызывает AssetRenameData.Add(RenameData)
391       Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
393         Если (UObject* Asset = AssetData.GetAsset())
395           Вызывает Asset->Modify()
396           Вызывает TextNamespaceUtil::ClearPackageNamespace(Asset)
397           Вызывает TextNamespaceUtil::EnsurePackageNamespace(Asset)
403   Если (AssetRenameData.Num() > 0)
405     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
406     Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetRenameData)
408     Перебор — for(const FAssetRenameData& RenamedAsset : AssetRenameData)
410       Если (RenamedAsset.Asset.IsValid())
412         Если (FString* OldPath = AssetToOriginalFilePathMap.Find(RenamedAsset.Asset))
414           Если (const UPackage* Package = RenamedAsset.Asset->GetPackage())
416             Объявляет — FString PackageFilename;
417             Если (FPackageName::TryConvertLongPackageNameToFilename(Package->GetName(), PackageFilename, Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()))
419               Объявляет — FString FullOldPath = FPaths::ConvertRelativePathToFull(*OldPath);
420               Вызывает FPaths::RemoveDuplicateSlashes(FullOldPath)
421               Вызывает OutModifiedAssetPaths.Add(FullOldPath, PackageFilename)
```

<a id="sym-154980"></a>

## PluginUtils::LoadPluginInternal

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 444 · function

```
TSharedPtr<IPlugin> PluginUtils::LoadPluginInternal(const FString & PluginName,const FString & PluginLocation,const FString & PluginFilePath,FPluginUtils::FLoadPluginParams & LoadParams,const bool bIsNewPlugin)
```

AST · строки 444–545

```
446 Записывает в LoadParams.bOutAlreadyLoaded значение false
448 Если (LoadParams.bUpdateProjectPluginSearchPath && !PluginLocation.IsEmpty())
450   Вызывает FPluginUtils::AddToPluginSearchPathIfNeeded(PluginLocation, /*bRefreshPlugins=*/false, /*bUpdateProjectFile=*/true)
451   Вызывает IPluginManager::Get().RefreshPluginsList()
453 Иначе
455   Если (!IPluginManager::Get().AddToPluginsList(PluginFilePath, LoadParams.OutFailReason))
457     Возвращает nullptr
462 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
463 Если (!Plugin)
465   Если (LoadParams.OutFailReason)
467     Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToRegisterPlugin", "Failed to register plugin\n{0}"), FText::FromString(PluginFilePath))
469   Возвращает nullptr
473 Если (!FPaths::IsSamePath(Plugin->GetDescriptorFileName(), PluginFilePath))
475   Если (LoadParams.OutFailReason)
477     Объявляет — const FString PluginFilePathFull = FPaths::ConvertRelativePathToFull(Plugin->GetDescriptorFileName());
478     Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("PluginNameAlreadyUsed", "There's already a plugin named {0} at this location:\n{1}"), FText::FromString(PluginName), FText::FromString(PluginFilePathFull))
480   Возвращает nullptr
483 Объявляет — const FString PluginRootFolder = Plugin->CanContainContent() ? Plugin->GetMountedAssetPath() : FString();
485 Записывает в LoadParams.bOutAlreadyLoaded значение !bIsNewPlugin && Plugin->IsEnabled() && (PluginRootFolder.IsEmpty() || FPackageName::MountPointExists(PluginRootFolder))
488 Если (LoadParams.bEnablePluginInProject)
490   Объявляет — FText FailReason;
491   Если (!IProjectManager::Get().SetPluginEnabled(PluginName, true, FailReason))
493     Если (LoadParams.OutFailReason)
495       Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToEnablePluginInProject", "Failed to enable plugin in current project\n{0}"), FailReason)
497     Возвращает nullptr
501 Если (!LoadParams.bOutAlreadyLoaded)
504   Если (bIsNewPlugin)
506     Вызывает IPluginManager::Get().MountNewlyCreatedPlugin(PluginName)
508   Иначе
510     Вызывает IPluginManager::Get().MountExplicitlyLoadedPlugin(PluginName)
513   Если (!Plugin->IsEnabled())
515     Если (LoadParams.OutFailReason)
517       Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToEnablePlugin", "Failed to enable plugin because it is not configured as bExplicitlyLoaded=true\n{0}"), FText::FromString(PluginFilePath))
519     Возвращает nullptr
523 Объявляет — const bool bSelectInContentBrowser = LoadParams.bSelectInContentBrowser && !IsRunningCommandlet();
525 Если ((bSelectInContentBrowser || LoadParams.bSynchronousAssetsScan) && !PluginRootFolder.IsEmpty() && (LoadParams.bOutAlreadyLoaded || FPackageName::MountPointExists(PluginRootFolder)))
527   Если (LoadParams.bSynchronousAssetsScan)
530     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
531     Вызывает AssetRegistry.ScanPathsSynchronous({ PluginRootFolder }, /*bForceRescan=*/ true)
534   Если (bSelectInContentBrowser)
537     Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
538     Объявляет — const bool bIsEnginePlugin = FPaths::IsUnderDirectory(PluginFilePath, FPaths::EnginePluginsDir());
539     Вызывает ContentBrowser.ForceShowPluginContent(bIsEnginePlugin)
540     Вызывает ContentBrowser.SetSelectedPaths({ PluginRootFolder }, /*bNeedsRefresh*/ true)
544 Возвращает Plugin
```

<a id="sym-154981"></a>

## PluginUtils::InitializeNewPluginParamsWithDescriptor

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 547 · function

```
void PluginUtils::InitializeNewPluginParamsWithDescriptor(const FString & PluginName,const FPluginUtils::FNewPluginParams & CreationParams,FPluginUtils::FNewPluginParamsWithDescriptor & ExCreationParams)
```

AST · строки 547–579

```
549 Записывает в ExCreationParams.PluginIconPath значение CreationParams.PluginIconPath
550 Записывает в ExCreationParams.TemplateFolders значение CreationParams.TemplateFolders
552 Записывает в ExCreationParams.PostCreatePythonScriptPath значение CreationParams.PostCreatePythonScriptPath
553 Записывает в ExCreationParams.PostCreatePythonScriptArguments значение CreationParams.PostCreatePythonScriptArguments
554 Записывает в ExCreationParams.PostCreatePythonScriptAdditionalArguments значение CreationParams.PostCreatePythonScriptAdditionalArguments
556 Записывает в ExCreationParams.Descriptor.FriendlyName значение CreationParams.FriendlyName.Len() > 0 ? CreationParams.FriendlyName : PluginName
557 Записывает в ExCreationParams.Descriptor.Version значение 1
558 Записывает в ExCreationParams.Descriptor.VersionName значение TEXT("1.0")
559 Записывает в ExCreationParams.Descriptor.Category значение TEXT("Other")
560 Записывает в ExCreationParams.Descriptor.CreatedBy значение CreationParams.CreatedBy
561 Записывает в ExCreationParams.Descriptor.CreatedByURL значение CreationParams.CreatedByURL
562 Записывает в ExCreationParams.Descriptor.Description значение CreationParams.Description
563 Записывает в ExCreationParams.Descriptor.bIsBetaVersion значение CreationParams.bIsBetaVersion
564 Записывает в ExCreationParams.Descriptor.bCanContainContent значение CreationParams.bCanContainContent
565 Записывает в ExCreationParams.Descriptor.bCanContainVerse значение CreationParams.bCanContainVerse
566 Записывает в ExCreationParams.Descriptor.EnabledByDefault значение CreationParams.EnabledByDefault
567 Записывает в ExCreationParams.Descriptor.bExplicitlyLoaded значение CreationParams.bExplicitelyLoaded
568 Записывает в ExCreationParams.Descriptor.VersePath значение CreationParams.VersePath
569 Записывает в ExCreationParams.Descriptor.VerseVersion значение CreationParams.VerseVersion
570 Записывает в ExCreationParams.Descriptor.bEnableSceneGraph значение CreationParams.bEnableSceneGraph
571 Записывает в ExCreationParams.Descriptor.bEnableSceneGraphAnimation значение CreationParams.bEnableSceneGraphAnimation
572 Записывает в ExCreationParams.Descriptor.bEnableVerseAssetReflection значение CreationParams.bEnableVerseAssetReflection
573 Записывает в ExCreationParams.Descriptor.bEnableIAD значение CreationParams.bEnableIAD
575 Если (CreationParams.bHasModules)
577   Вызывает ExCreationParams.Descriptor.Modules.Add(FModuleDescriptor(*PluginName, CreationParams.ModuleDescriptorType, CreationParams.LoadingPhase))
```

<a id="sym-154982"></a>

## PluginUtils::GetTemplatePluginNames

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 581 · function

```
FString PluginUtils::GetTemplatePluginNames(const TArray<FString> TemplateFolders)
```

AST · строки 581–601

```
583 Объявляет — FString PluginNames;
584 Перебор — for (const FString& TemplateFolder : TemplateFolders)
586   Объявляет — TArray<FString> UPluginFiles;
587   Вызывает IFileManager::Get().FindFiles(UPluginFiles, *TemplateFolder, TEXT("*.uplugin"))
589   Перебор — for (const FString& UPluginFile : UPluginFiles)
591     Если (!PluginNames.IsEmpty())
593       Обновляет PluginNames операцией += с ","
596     Обновляет PluginNames операцией += с FPaths::GetBaseFilename(UPluginFile)
600 Возвращает PluginNames
```

<a id="sym-154983"></a>

## PluginUtils::RunPostCreatePythonScript

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 603 · function

```
bool PluginUtils::RunPostCreatePythonScript(const FString & PluginName,const FString & PluginFolder,const TArray<FString> TemplateFolders,const FString & ScriptPath,const FString & TemplateArgs,const FString & AdditionalArgs,const bool IsEnginePlugin,FText & OutFailReason)
```

AST · строки 603–792

```
605 Ветка препроцессора — #if COMPILE_PYTHON
606   Объявляет — const TSharedPtr<IPlugin> PythonPlugin = IPluginManager::Get().FindPlugin(TEXT("PythonScriptPlugin"));
607   Если (!PythonPlugin.IsValid() || !PythonPlugin->IsEnabled())
609     Записывает в OutFailReason значение LOCTEXT("PostCreatePythonNotAvailable", "PythonScriptPlugin not loaded and enabled. Post Create Python Script cannot run without it.")
610     Возвращает false
613   Объявляет — IPythonScriptPlugin* PythonScriptPlugin = IPythonScriptPlugin::Get();
614   Если (!PythonScriptPlugin)
616     Записывает в OutFailReason значение LOCTEXT("PostCreatePythonModuleNotAvailable", "PythonScriptPlugin module not found. Post Create Python Script cannot run without it.")
617     Возвращает false
620   Если (!PythonScriptPlugin->IsPythonAvailable())
622     Записывает в OutFailReason значение LOCTEXT("PostCreatePythonNotAvailableOnTarget", "Engine does not have Python support enabled. Python is required to run Post Create python scripts.")
623     Возвращает false
626   Если (!PythonScriptPlugin->IsPythonInitialized())
628     Записывает в OutFailReason значение LOCTEXT("PostCreatePythonNotInitialized", "PythonScriptPlugin loaded and enabled but not initialized. Wait until it is initialized and try again.")
629     Возвращает false
632   Объявляет — const FString AbsScriptPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ScriptPath);
633   Если (!FPaths::FileExists(AbsScriptPath))
635     Записывает в OutFailReason значение FText::Format(LOCTEXT("PostCreateScriptNotFound", "Post Create Python Script not found in: {0}"), FText::FromString(AbsScriptPath))
636     Возвращает false
639   Объявляет — const FString PluginRoot = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*PluginFolder);
640   Если (!FPaths::DirectoryExists(PluginRoot))
642     Записывает в OutFailReason значение FText::Format(LOCTEXT("PostCreatePluginNotFound", "Plugin {0} not found in: {1}"), FText::FromString(PluginName), FText::FromString(PluginRoot))
643     Возвращает false
646   Объявляет — auto ValidateArgsBlob = [](const FString& In, FText& OutError) -> bool { if (In.IsEmpty()) { return true; // empty strings are valid } // Unbalanced quotes bool bInQuotes = false; int32 BackslashCount = 0; for (int32 i = 0; i < In.Len(); ++i) { const TCHAR Char = In[i]; // Invalid characters if (Char == '\0' || Char == '\r' || Char == '\n') { OutError = FText::Format(LOCTEXT("PostCreatePythonForbiddenCharsInArg", "Arguments passed in (\"{0}\") contain forbidden control characters."), FText::FromString(In)); return false; } if (Char == '\\') { BackslashCount++; continue; } if (Char == '"') { if (BackslashCount % 2 == 0) { bInQuotes = !bInQuotes; } } BackslashCount = 0; } if (bInQuotes) { OutError = FText::Format(LOCTEXT("PostCreatePythonUnbalancedQuotes", "Arguments passed in (\"{0}\") contain unbalanced quotes."), FText::FromString(In)); return false; } return true; };
692   Если (!ValidateArgsBlob(TemplateArgs, OutFailReason) || !ValidateArgsBlob(AdditionalArgs, OutFailReason))
694     Возвращает false
697   Объявляет — TArray<FString> Argv;
698   Вызывает Argv.Add(AbsScriptPath)
700   Вызывает Argv.Add(TEXT("--PluginName"))
701   Вызывает Argv.Add(PluginName)
703   Вызывает Argv.Add(TEXT("--PluginRoot"))
704   Вызывает Argv.Add(PluginRoot)
706   Вызывает Argv.Add(TEXT("--IsEnginePlugin"))
707   Вызывает Argv.Add(IsEnginePlugin ? TEXT("1") : TEXT("0"))
709   Перебор — for (const FString& Folder : TemplateFolders)
711     Вызывает Argv.Add(TEXT("--TemplatePath"))
712     Вызывает Argv.Add(FPaths::ConvertRelativePathToFull(Folder))
715   Объявляет — auto TokenizeArgsString = [](const FString& In, TArray<FString>& OutArgv) -> void { if (In.IsEmpty()) { return; // nothing to do } const TCHAR* Stream = *In; FString Arg; while(FParse::Token(Stream, Arg, /*bUseEscape=*/ true)) { OutArgv.Add(Arg); } };
730   Вызывает TokenizeArgsString(TemplateArgs, Argv)
731   Вызывает TokenizeArgsString(AdditionalArgs, Argv)
733   Объявляет — auto EscapeAndQuote = [](const FString& In) -> FString { const bool bAlreadyQuoted = In.Len() >= 2 && In.StartsWith(TEXT("\"")) && In.EndsWith(TEXT("\"")); FString InternalString = bAlreadyQuoted ? In.Mid(1, In.Len() - 2) : In; // Escape content InternalString = InternalString.Replace(TEXT("\\"), TEXT("\\\\")); InternalString = InternalString.Replace(TEXT("\""), TEXT("\\\"")); const bool bNeedsQuotes = InternalString.Contains(TEXT("\"")) || InternalString.Contains(TEXT(" ")) || InternalString.Contains(TEXT("\t")); return bNeedsQuotes ? FString::Printf(TEXT("\"%s\""), *InternalString) : InternalString; };
746   Объявляет — FString CommandLine;
747   Перебор — for (const FString& Arg : Argv)
749     Обновляет CommandLine операцией += с EscapeAndQuote(Arg) + TEXT(" ")
752   Объявляет — FPythonCommandEx PythonCommand;
753   Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::ExecuteFile
754   Обновляет PythonCommand.Flags операцией |= с EPythonCommandFlags::Unattended
755   Записывает в PythonCommand.Command значение CommandLine
757   Объявляет — FScopedSlowTask Progress(/*InAmountOfWork=*/ 1.f, LOCTEXT("RunningPostCreatePython", "Running post-create Python script..."), /*bInEnabled=*/ true, *GWarn);
758   Вызывает Progress.MakeDialog(/*bShowCancelButton=*/ false)
759   Вызывает Progress.EnterProgressFrame(1.f)
761   Вызывает UE_LOGF(LogPluginUtils, Display, "Running python post-create script...")
762   Объявляет — const bool bSuccess = PythonScriptPlugin->ExecPythonCommandEx(PythonCommand);
763   Вызывает UE_LOGF(LogPluginUtils, Display, "Python post-create script process completed.")
765   Перебор — for (const FPythonLogOutputEntry& LogOutputEntry : PythonCommand.LogOutput)
767     Выбор ветви — switch (LogOutputEntry.Type)
769       Ветка EPythonLogOutputType::Error
770         Вызывает UE_LOGF(LogPluginUtils, Error, "[PythonPostCreate] %ls", *LogOutputEntry.Output)
771         Выходит из ближайшего цикла или switch — break;
772       Ветка EPythonLogOutputType::Warning
773         Вызывает UE_LOGF(LogPluginUtils, Warning, "[PythonPostCreate] %ls", *LogOutputEntry.Output)
774         Выходит из ближайшего цикла или switch — break;
775       Ветка EPythonLogOutputType::Info
776         Вызывает UE_LOGF(LogPluginUtils, Display, "[PythonPostCreate] %ls", *LogOutputEntry.Output)
777         Выходит из ближайшего цикла или switch — break;
781   Если (!bSuccess)
783     Записывает в OutFailReason значение LOCTEXT("PostCreatePythonFailed", "Post Create Python Script failed. Check log for details.")
784     Возвращает false
787   Возвращает true
788   Ветка препроцессора — #else
789     Записывает в OutFailReason значение LOCTEXT("PostCreatePythonNotAvailableOnTarget", "Engine does not have Python support enabled. Python is required to run Post Create python scripts.")
790     Возвращает false
```

<a id="sym-154984"></a>

## PluginUtils::RunPostCreatePythonScript::__anon407008240102

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 647 · function

```
bool PluginUtils::RunPostCreatePythonScript::__anon407008240102(const FString& In, FText& OutError)
```

Лямбда AST · строки 647–690

```
646 Захват лямбды — []
648 Если (In.IsEmpty())
650   Возвращает true
654 Объявляет — bool bInQuotes = false;
655 Объявляет — int32 BackslashCount = 0;
656 Цикл — for (int32 i = 0; i < In.Len(); ++i)
658   Объявляет — const TCHAR Char = In[i];
661   Если (Char == '\0' || Char == '\r' || Char == '\n')
663     Записывает в OutError значение FText::Format(LOCTEXT("PostCreatePythonForbiddenCharsInArg", "Arguments passed in (\"{0}\") contain forbidden control characters."), FText::FromString(In))
664     Возвращает false
667   Если (Char == '\\')
669     Операция — BackslashCount++
670     Переходит к следующей итерации — continue;
673   Если (Char == '"')
675     Если (BackslashCount % 2 == 0)
677       Записывает в bInQuotes значение !bInQuotes
680   Записывает в BackslashCount значение 0
683 Если (bInQuotes)
685   Записывает в OutError значение FText::Format(LOCTEXT("PostCreatePythonUnbalancedQuotes", "Arguments passed in (\"{0}\") contain unbalanced quotes."), FText::FromString(In))
686   Возвращает false
689 Возвращает true
```

<a id="sym-154985"></a>

## PluginUtils::RunPostCreatePythonScript::__anon407008240202

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 716 · function

```
void PluginUtils::RunPostCreatePythonScript::__anon407008240202(const FString& In, TArray<FString>& OutArgv)
```

Лямбда AST · строки 716–728

```
715 Захват лямбды — []
717 Если (In.IsEmpty())
719   Завершает вызов без значения
722 Объявляет — const TCHAR* Stream = *In;
723 Объявляет — FString Arg;
724 Цикл с условием — while(FParse::Token(Stream, Arg, /*bUseEscape=*/ true))
726   Вызывает OutArgv.Add(Arg)
```

<a id="sym-154986"></a>

## PluginUtils::RunPostCreatePythonScript::__anon407008240302

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 734 · function

```
FString PluginUtils::RunPostCreatePythonScript::__anon407008240302(const FString& In)
```

Лямбда AST · строки 734–744

```
733 Захват лямбды — []
735 Объявляет — const bool bAlreadyQuoted = In.Len() >= 2 && In.StartsWith(TEXT("\"")) && In.EndsWith(TEXT("\""));
736 Объявляет — FString InternalString = bAlreadyQuoted ? In.Mid(1, In.Len() - 2) : In;
739 Записывает в InternalString значение InternalString.Replace(TEXT("\\"), TEXT("\\\\"))
740 Записывает в InternalString значение InternalString.Replace(TEXT("\""), TEXT("\\\""))
742 Объявляет — const bool bNeedsQuotes = InternalString.Contains(TEXT("\"")) || InternalString.Contains(TEXT(" ")) || InternalString.Contains(TEXT("\t"));
743 Возвращает bNeedsQuotes ? FString::Printf(TEXT("\"%s\""), *InternalString) : InternalString
```

<a id="sym-154987"></a>

## PluginUtils::CreateAndLoadNewPluginInternal

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 794 · function

```
TSharedPtr<IPlugin> PluginUtils::CreateAndLoadNewPluginInternal(const FString & PluginName,const FString & NameToReplace,const FString & PluginLocation,const FString & PluginFilePath,const FPluginUtils::FNewPluginParamsWithDescriptor & CreationParams,FPluginUtils::FLoadPluginParams & LoadParams)
```

AST · строки 794–1023

```
796 Если (!ensure(!PluginFilePath.IsEmpty()))
798   Возвращает nullptr
801 Если ((CreationParams.Descriptor.Modules.Num() > 0) && (CreationParams.TemplateFolders.Num() == 0))
803   Если (LoadParams.OutFailReason)
805     Записывает в *LoadParams.OutFailReason значение LOCTEXT("CreateNewPluginParam_NoTemplateFolder", "A template folder must be specified to create a plugin with code")
807   Возвращает nullptr
810 Объявляет — const FString PluginFolder = FPluginUtils::GetPluginFolder(PluginFilePath, /*bFullPath*/ true);
814 Объявляет — TArray<FCoreRedirect> CoreRedirectList;
816 Объявляет — TSharedPtr<IPlugin> NewPlugin;
817 Объявляет — bool bSucceeded = true;
818 Тело цикла — do
820   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
821   Объявляет — TArray<FString> NewFilePaths;
823   Если (!PlatformFile.DirectoryExists(*PluginFolder) && !PlatformFile.CreateDirectoryTree(*PluginFolder))
825     Если (LoadParams.OutFailReason)
827       Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToCreatePluginFolder", "Failed to create plugin folder\n{0}"), FText::FromString(PluginFolder))
829     Записывает в bSucceeded значение false
830     Выходит из ближайшего цикла или switch — break;
833   Если (CreationParams.Descriptor.bCanContainContent)
835     Объявляет — const FString PluginContentFolder = FPluginUtils::GetPluginContentFolder(PluginFilePath, /*bFullPath*/ true);
836     Если (!PlatformFile.DirectoryExists(*PluginContentFolder) && !PlatformFile.CreateDirectory(*PluginContentFolder))
838       Если (LoadParams.OutFailReason)
840         Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToCreatePluginContentFolder", "Failed to create plugin Content folder\n{0}"), FText::FromString(PluginContentFolder))
842       Записывает в bSucceeded значение false
843       Выходит из ближайшего цикла или switch — break;
848   Если (!CreationParams.Descriptor.Save(PluginFilePath, LoadParams.OutFailReason))
850     Записывает в bSucceeded значение false
851     Выходит из ближайшего цикла или switch — break;
853   Вызывает NewFilePaths.Add(PluginFilePath)
856   Если (!CreationParams.PluginIconPath.IsEmpty())
858     Объявляет — const FString ResourcesFolder = FPluginUtils::GetPluginResourcesFolder(PluginFilePath, /*bFullPath*/ true);
859     Объявляет — const FString DestinationPluginIconPath = FPaths::Combine(ResourcesFolder, TEXT("Icon128.png"));
860     Если (IFileManager::Get().Copy(*DestinationPluginIconPath, *CreationParams.PluginIconPath, /*bReplaceExisting=*/ false) != COPY_OK)
862       Если (LoadParams.OutFailReason)
864         Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToCopyPluginIcon", "Failed to copy plugin icon\nFrom: {0}\nTo: {1}"), FText::FromString(FPaths::ConvertRelativePathToFull(CreationParams.PluginIconPath)), FText::FromString(DestinationPluginIconPath))
866       Записывает в bSucceeded значение false
867       Выходит из ближайшего цикла или switch — break;
869     Вызывает NewFilePaths.Add(DestinationPluginIconPath)
873   Если (CreationParams.TemplateFolders.Num() > 0)
875     Вызывает GWarn->BeginSlowTask(LOCTEXT("CopyingPluginTemplate", "Copying plugin template files..."), /*ShowProgressDialog*/ true, /*bShowCancelButton*/ false)
876     Перебор — for (const FString& TemplateFolder : CreationParams.TemplateFolders)
878       Если (!PluginUtils::CopyPluginTemplateFolder(*PluginFolder, *TemplateFolder, PluginName, NameToReplace, CoreRedirectList, NewFilePaths, LoadParams.OutFailReason))
880         Если (LoadParams.OutFailReason)
882           Записывает в *LoadParams.OutFailReason значение FText::Format(LOCTEXT("FailedToCopyPluginTemplate", "Failed to copy plugin template files\nFrom: {0}\nTo: {1}\n{2}"), FText::FromString(FPaths::ConvertRelativePathToFull(TemplateFolder)), FText::FromString(PluginFolder), *LoadParams.OutFailReason)
884         Записывает в bSucceeded значение false
885         Выходит из ближайшего цикла или switch — break;
888     Вызывает GWarn->EndSlowTask()
891   Если (!bSucceeded)
893     Выходит из ближайшего цикла или switch — break;
896   Если (!CoreRedirectList.IsEmpty())
899     Вызывает FCoreRedirects::AddRedirectList(CoreRedirectList, TEXT("GenerateNewPlugin"))
903   Если (CreationParams.Descriptor.Modules.Num() > 0)
905     Объявляет — const FString ProjectFileName = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::GetProjectFilePath());
908     Объявляет — const bool bIsEnginePlugin = FPaths::IsUnderDirectory(PluginFilePath, FPaths::EnginePluginsDir());
909     Объявляет — const bool bIsProjectPlugin = FPaths::IsUnderDirectory(PluginFilePath, FPaths::ProjectPluginsDir());
910     Объявляет — const FString LocalPluginArgument = (bIsEnginePlugin || bIsProjectPlugin) ? FString::Printf(TEXT("-BuildPluginAsLocal ")) : FString();
912     Объявляет — const FString Arguments = FString::Printf(TEXT("%s %s %s -Plugin=\"%s\" -Project=\"%s\" %s-Progress -NoHotReloadFromIDE"), FPlatformMisc::GetUBTTargetName(), FModuleManager::Get().GetUBTConfiguration(), FPlatformMisc::GetUBTPlatform(), *PluginFilePath, *ProjectFileName, *LocalPluginArgument);
914     Если (!FDesktopPlatformModule::Get()->RunUnrealBuildTool(FText::Format(LOCTEXT("CompilingPlugin", "Compiling {0} plugin..."), FText::FromString(PluginName)), FPaths::RootDir(), Arguments, GWarn))
916       Если (LoadParams.OutFailReason)
918         Записывает в *LoadParams.OutFailReason значение LOCTEXT("FailedToCompilePlugin", "Failed to compile plugin source code. See output log for more information.")
920       Записывает в bSucceeded значение false
921       Выходит из ближайшего цикла или switch — break;
925     Вызывает FModuleManager::Get().ResetModulePathsCache()
928     Если (!FDesktopPlatformModule::Get()->GenerateProjectFiles(FPaths::RootDir(), FPaths::GetProjectFilePath(), GWarn))
930       Если (LoadParams.OutFailReason)
932         Записывает в *LoadParams.OutFailReason значение LOCTEXT("FailedToGenerateProjectFiles", "Failed to generate project files")
934       Записывает в bSucceeded значение false
935       Выходит из ближайшего цикла или switch — break;
940   Записывает в NewPlugin значение PluginUtils::LoadPluginInternal(PluginName, PluginLocation, PluginFilePath, LoadParams, /*bIsNewPlugin*/ true)
941   Если (!NewPlugin)
943     Записывает в bSucceeded значение false
944     Выходит из ближайшего цикла или switch — break;
948   Если (CreationParams.Descriptor.bCanContainContent)
950     Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingContent", "Loading Content..."), /*ShowProgressDialog*/ true, /*bShowCancelButton*/ false)
951     Объявляет — TMap<FString, FString> ModifiedAssetPaths;
952     Вызывает PluginUtils::FixupPluginTemplateAssets(PluginName, NameToReplace, ModifiedAssetPaths)
954     Перебор — for (FString& CopiedFilePath : NewFilePaths)
956       Объявляет — FString FullCopiedPath = FPaths::ConvertRelativePathToFull(CopiedFilePath);
957       Вызывает FPaths::RemoveDuplicateSlashes(FullCopiedPath)
958       Если (FString* NewPath = ModifiedAssetPaths.Find(FullCopiedPath))
960         Записывает в CopiedFilePath значение *NewPath
963     Вызывает GWarn->EndSlowTask()
967   Если (USourceControlHelpers::IsAvailable())
969     Вызывает GWarn->BeginSlowTask(LOCTEXT("AddingFilesToSourceControl", "Adding to Revision Control..."), /*ShowProgressDialog*/ true, /*bShowCancelButton*/ false)
970     Вызывает USourceControlHelpers::MarkFilesForAdd(NewFilePaths)
971     Вызывает GWarn->EndSlowTask()
818 Условие продолжения — (false)
976 Если (!CoreRedirectList.IsEmpty())
979   Вызывает FCoreRedirects::RemoveRedirectList(CoreRedirectList, TEXT("GenerateNewPlugin"))
982 Если (!CreationParams.PostCreatePythonScriptPath.IsEmpty())
984   Объявляет — const bool bIsEnginePlugin = FPaths::IsUnderDirectory(PluginFilePath, FPaths::EnginePluginsDir());
986   Объявляет — FText OutPythonScriptFailReason;
987   Объявляет — const bool bPythonOk = RunPostCreatePythonScript( PluginName, PluginFolder, CreationParams.TemplateFolders, CreationParams.PostCreatePythonScriptPath, CreationParams.PostCreatePythonScriptArguments, CreationParams.PostCreatePythonScriptAdditionalArguments, bIsEnginePlugin, OutPythonScriptFailReason );
998   Если (!bPythonOk)
1000     Если (LoadParams.OutFailReason)
1002       Записывает в *LoadParams.OutFailReason значение OutPythonScriptFailReason
1005     Записывает в bSucceeded значение false
1009 Если (!bSucceeded)
1012   Вызывает IFileManager::Get().DeleteDirectory(*PluginFolder, /*RequireExists*/ false, /*Tree*/ true)
1013   Если (NewPlugin)
1016     Вызывает IPluginManager::Get().RefreshPluginsList()
1017     Вызывает NewPlugin.Reset()
1018     Вызывает ensure(!IPluginManager::Get().FindPlugin(PluginName))
1022 Возвращает NewPlugin
```

<a id="sym-154988"></a>

## PluginUtils::ValidateNewPluginFilePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1025 · function

```
bool PluginUtils::ValidateNewPluginFilePath(const FString & PluginFilePath,FText * FailReason)
```

AST · строки 1025–1038

```
1028 Если (!PluginFilePath.IsEmpty() && FPaths::FileExists(PluginFilePath))
1030   Если (FailReason)
1032     Записывает в *FailReason значение FText::Format(LOCTEXT("PluginPathExists", "Plugin already exists at this location\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(PluginFilePath)))
1034   Возвращает false
1037 Возвращает true
```

<a id="sym-154989"></a>

## PluginUtils::ValidateNewPluginFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1040 · function

```
bool PluginUtils::ValidateNewPluginFolder(const FString & PluginFolder,FText * FailReason)
```

AST · строки 1040–1065

```
1044 Объявляет — FString ExistingFilePath = PluginFolder;
1045 Цикл с условием — while (!ExistingFilePath.IsEmpty())
1047   Если (FPaths::FileExists(ExistingFilePath))
1049     Выходит из ближайшего цикла или switch — break;
1051   Записывает в ExistingFilePath значение FPaths::GetPath(ExistingFilePath)
1054 Если (!ExistingFilePath.IsEmpty())
1056   Если (FailReason)
1058     Записывает в *FailReason значение FText::Format(LOCTEXT("PluginLocationIsFile", "Plugin location is invalid because the following file is in the way\n{0}"), FText::FromString(ExistingFilePath))
1060   Возвращает false
1064 Возвращает true
```

<a id="sym-154990"></a>

## PluginUtils::ValidateNewPluginName

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1067 · function

```
bool PluginUtils::ValidateNewPluginName(const FString & PluginName,FText * FailReason)
```

AST · строки 1067–1097

```
1070 Если (TSharedPtr<IPlugin> ExistingPlugin = IPluginManager::Get().FindPlugin(PluginName))
1072   Если (FailReason)
1074     Записывает в *FailReason значение FText::Format(LOCTEXT("PluginNameAlreadyInUse", "Plugin name is already in use by\n{0}"), FText::FromString(FPaths::ConvertRelativePathToFull(ExistingPlugin->GetDescriptorFileName())))
1076   Возвращает false
1081 Объявляет — FString MountPoint;
1082 Вызывает MountPoint.Reserve(PluginName.Len() + 2)
1083 Вызывает MountPoint.AppendChar(TEXT('/'))
1084 Вызывает MountPoint.Append(PluginName)
1085 Вызывает MountPoint.AppendChar(TEXT('/'))
1086 Если (FPackageName::MountPointExists(MountPoint))
1088   Если (FailReason)
1090     Записывает в *FailReason значение FText::Format(LOCTEXT("MountPointExists", "Mount point {0} already exists"), FText::FromString(MountPoint))
1092   Возвращает false
1096 Возвращает true
```

<a id="sym-154991"></a>

## FPluginUtils::GetPluginFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1100 · function

```
FString FPluginUtils::GetPluginFolder(const FString & PluginLocation,const FString & PluginName,bool bFullPath)
```

AST · строки 1100–1109

```
1102 Объявляет — FString PluginFolder = FPaths::Combine(PluginLocation, PluginName);
1103 Если (bFullPath)
1105   Записывает в PluginFolder значение FPaths::ConvertRelativePathToFull(PluginFolder)
1107 Вызывает FPaths::MakePlatformFilename(PluginFolder)
1108 Возвращает PluginFolder
```

<a id="sym-154992"></a>

## FPluginUtils::GetPluginFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1111 · function

```
FString FPluginUtils::GetPluginFolder(const FString & PluginFilePath,bool bFullPath)
```

AST · строки 1111–1120

```
1113 Объявляет — FString PluginFolder = FPaths::GetPath(PluginFilePath);
1114 Если (bFullPath)
1116   Записывает в PluginFolder значение FPaths::ConvertRelativePathToFull(PluginFolder)
1118 Вызывает FPaths::MakePlatformFilename(PluginFolder)
1119 Возвращает PluginFolder
```

<a id="sym-154993"></a>

## FPluginUtils::GetPluginFilePath

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1122 · function

```
FString FPluginUtils::GetPluginFilePath(const FString & PluginLocation,const FString & PluginName,bool bFullPath)
```

AST · строки 1122–1131

```
1124 Объявляет — FString PluginFilePath = FPaths::Combine(PluginLocation, PluginName, (PluginName + FPluginDescriptor::GetFileExtension()));
1125 Если (bFullPath)
1127   Записывает в PluginFilePath значение FPaths::ConvertRelativePathToFull(PluginFilePath)
1129 Вызывает FPaths::MakePlatformFilename(PluginFilePath)
1130 Возвращает PluginFilePath
```

<a id="sym-154994"></a>

## FPluginUtils::GetPluginName

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1133 · function

```
FString FPluginUtils::GetPluginName(const FString & PluginFilePath)
```

Возвращает результат FPaths::GetBaseFilename с аргументами PluginFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1136

```
1135 Возвращает FPaths::GetBaseFilename(PluginFilePath)
```

<a id="sym-154995"></a>

## FPluginUtils::GetPluginContentFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1138 · function

```
FString FPluginUtils::GetPluginContentFolder(const FString & PluginLocation,const FString & PluginName,bool bFullPath)
```

AST · строки 1138–1147

```
1140 Объявляет — FString PluginContentFolder = FPaths::Combine(PluginLocation, PluginName, TEXT("Content"));
1141 Если (bFullPath)
1143   Записывает в PluginContentFolder значение FPaths::ConvertRelativePathToFull(PluginContentFolder)
1145 Вызывает FPaths::MakePlatformFilename(PluginContentFolder)
1146 Возвращает PluginContentFolder
```

<a id="sym-154996"></a>

## FPluginUtils::GetPluginContentFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1149 · function

```
FString FPluginUtils::GetPluginContentFolder(const FString & PluginFilePath,bool bFullPath)
```

AST · строки 1149–1158

```
1151 Объявляет — FString PluginContentFolder = FPaths::Combine(FPaths::GetPath(PluginFilePath), TEXT("Content"));
1152 Если (bFullPath)
1154   Записывает в PluginContentFolder значение FPaths::ConvertRelativePathToFull(PluginContentFolder)
1156 Вызывает FPaths::MakePlatformFilename(PluginContentFolder)
1157 Возвращает PluginContentFolder
```

<a id="sym-154997"></a>

## FPluginUtils::GetPluginResourcesFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1160 · function

```
FString FPluginUtils::GetPluginResourcesFolder(const FString & PluginLocation,const FString & PluginName,bool bFullPath)
```

AST · строки 1160–1169

```
1162 Объявляет — FString PluginResourcesFolder = FPaths::Combine(PluginLocation, PluginName, TEXT("Resources"));
1163 Если (bFullPath)
1165   Записывает в PluginResourcesFolder значение FPaths::ConvertRelativePathToFull(PluginResourcesFolder)
1167 Вызывает FPaths::MakePlatformFilename(PluginResourcesFolder)
1168 Возвращает PluginResourcesFolder
```

<a id="sym-154998"></a>

## FPluginUtils::GetPluginResourcesFolder

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1171 · function

```
FString FPluginUtils::GetPluginResourcesFolder(const FString & PluginFilePath,bool bFullPath)
```

AST · строки 1171–1180

```
1173 Объявляет — FString PluginResourcesFolder = FPaths::Combine(FPaths::GetPath(PluginFilePath), TEXT("Resources"));
1174 Если (bFullPath)
1176   Записывает в PluginResourcesFolder значение FPaths::ConvertRelativePathToFull(PluginResourcesFolder)
1178 Вызывает FPaths::MakePlatformFilename(PluginResourcesFolder)
1179 Возвращает PluginResourcesFolder
```

<a id="sym-154999"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1182 · function

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginName,const FString & PluginLocation,const FNewPluginParams & CreationParams,FLoadPluginParams & LoadParams)
```

AST · строки 1182–1188

```
1184 Объявляет — FPluginUtils::FNewPluginParamsWithDescriptor ExCreationParams;
1185 Вызывает PluginUtils::InitializeNewPluginParamsWithDescriptor(PluginName, CreationParams, ExCreationParams)
1187 Возвращает CreateAndLoadNewPlugin(PluginName, PluginLocation, ExCreationParams, LoadParams)
```

<a id="sym-155000"></a>

## FPluginUtils::CreateAndLoadNewPlugin

Plugins/Developer/PluginUtils/Source/PluginUtils/Private/PluginUtils.cpp, строка 1190 · function

```
TSharedPtr<IPlugin> FPluginUtils::CreateAndLoadNewPlugin(const FString & PluginName,const FString & PluginLocation,const FNewPluginParamsWithDescriptor & CreationParams,FLoadPluginParams & LoadParams)
```

AST с фрагментами · строки 1190–1195

```
1192 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateAndLoadNewPlugin(PluginName, !CreationParams.NameToReplace.IsEmpty() ? CreationParams.NameToReplace : PluginName, PluginLocation, CreationParams, LoadParams);
1194 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

