# Записи 158001–159000

[По модулям](README.md) · [Предыдущий том](symbols-0158.md) · [Следующий том](symbols-0160.md)

<a id="sym-158001"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsUnknown

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 139 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsUnknown() const
```

AST · строки 139–142

```
141 Возвращает ActualState.IsValid() && ActualState->IsUnknown()
```

<a id="sym-158002"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsModified

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 143 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsModified() const
```

AST · строки 143–146

```
145 Возвращает ActualState.IsValid() && ActualState->IsModified()
```

<a id="sym-158003"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::CanAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 147 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::CanAdd() const
```

AST · строки 147–150

```
149 Возвращает ActualState.IsValid() && ActualState->CanAdd()
```

<a id="sym-158004"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsConflicted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 151 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsConflicted() const
```

AST · строки 151–154

```
153 Возвращает ActualState.IsValid() && ActualState->IsConflicted()
```

<a id="sym-158005"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::CanRevert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 155 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::CanRevert() const
```

AST · строки 155–158

```
157 Возвращает ActualState.IsValid() && ActualState->CanRevert()
```

<a id="sym-158006"></a>

## UE::FileSandboxCore::FSandboxedSourceControl::FSandboxedSourceControl

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/SandboxedSourceControl.cpp, строка 7 · function

```
UE::FileSandboxCore::FSandboxedSourceControl::FSandboxedSourceControl(FSandboxInstance & InSandboxInstance,const FSourceControlProxyConfig & InStateProxyConfig)
```

AST · строки 7–16

```
8 Инициализирует — : SandboxInstance(InSandboxInstance) , SourceControlProviderProxy(InSandboxInstance, InStateProxyConfig) , Override(SourceControlProviderProxy)
12 Вызывает Override.OnProxiedProviderChanged().AddLambda([this](ISourceControlProvider& InRestoreProvider) { SourceControlProviderProxy.SetUnderlyingSourceControlProvider(&InRestoreProvider); })
```

<a id="sym-158007"></a>

## UE::FileSandboxCore::FSandboxedSourceControl::FSandboxedSourceControl::__anonee03f1940102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/SandboxedSourceControl.cpp, строка 13 · function

```
UE::FileSandboxCore::FSandboxedSourceControl::FSandboxedSourceControl::__anonee03f1940102(ISourceControlProvider& InRestoreProvider)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — [this]
14 Вызывает SourceControlProviderProxy.SetUnderlyingSourceControlProvider(&InRestoreProvider)
```

<a id="sym-158008"></a>

## UE::FileSandboxCore::FSandboxedSourceControl::FSandboxedSourceControl

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/SandboxedSourceControl.h, строка 20 · prototype

```
UE::FileSandboxCore::FSandboxedSourceControl::FSandboxedSourceControl(FSandboxInstance & InSandboxInstance UE_LIFETIMEBOUND,const FSourceControlProxyConfig & InStateProxyConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-158009"></a>

## UE::FileSandboxCore::FSandboxedSourceControl::GetProxiedSourceControl

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/SandboxedSourceControl.h, строка 23 · function

```
ISourceControlProvider & UE::FileSandboxCore::FSandboxedSourceControl::GetProxiedSourceControl() const
```

Возвращает результат Override.GetProxiedSourceControlProvider без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает Override.GetProxiedSourceControlProvider()
```

<a id="sym-158010"></a>

## UE::FileSandboxCore::__anon2a12ccba0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.cpp, строка 15 · function

```
UE::FileSandboxCore::__anon2a12ccba0102
```

Лямбда AST · строки 15–18

```
14 Захват лямбды — [this]
16 Объявляет — ISourceControlModule& SourceControl = ISourceControlModule::Get();
17 Возвращает SourceControl.RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateRaw(this, &FScopedSourceControlOverride::HandleProviderChanged))
```

<a id="sym-158011"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::FScopedSourceControlOverride

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.cpp, строка 11 · function

```
UE::FileSandboxCore::FScopedSourceControlOverride::FScopedSourceControlOverride(ISourceControlProvider & InInitialProvider)
```

AST · строки 11–21

```
12 Инициализирует — : DesiredRootProvider(&InInitialProvider) , ProxiedSourceControlProvider(&ISourceControlModule::Get().GetProvider()) , ProviderChangedHandle([this] { ISourceControlModule& SourceControl = ISourceControlModule::Get(); return SourceControl.RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateRaw(this, &FScopedSourceControlOverride::HandleProviderChanged)); }())
20 Вызывает SetRootProvider(*DesiredRootProvider)
```

<a id="sym-158012"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::~FScopedSourceControlOverride

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.cpp, строка 23 · function

```
UE::FileSandboxCore::FScopedSourceControlOverride::~FScopedSourceControlOverride()
```

AST · строки 23–30

```
25 Если (ISourceControlModule* SourceControl = ISourceControlModule::GetPtr())
27   Вызывает SourceControl->UnregisterProviderChanged(ProviderChangedHandle)
28   Вызывает SourceControl->SetProvider(ProxiedSourceControlProvider->GetName())
```

<a id="sym-158013"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::SetRootProvider

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.cpp, строка 32 · function

```
void UE::FileSandboxCore::FScopedSourceControlOverride::SetRootProvider(ISourceControlProvider & InNewProvider)
```

AST · строки 32–38

```
34 Объявляет — const TGuardValue<bool> ReentrancyGuard(bHandlingProviderChanges, true);
35 Записывает в DesiredRootProvider значение &InNewProvider
36 Объявляет — ISourceControlModule& SourceControl = ISourceControlModule::Get();
37 Вызывает SourceControl.SetProvider(DesiredRootProvider->GetName())
```

<a id="sym-158014"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::HandleProviderChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.cpp, строка 40 · function

```
void UE::FileSandboxCore::FScopedSourceControlOverride::HandleProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 40–54

```
43 Если (bHandlingProviderChanges)
45   Завершает вызов без значения
47 Объявляет — const TGuardValue<bool> ReentrancyGuard(bHandlingProviderChanges, true);
50 Вызывает check(&OldProvider == DesiredRootProvider)
51 Записывает в ProxiedSourceControlProvider значение &NewProvider
52 Вызывает OnProxiedProviderChangedDelegate.Broadcast(NewProvider)
53 Вызывает ISourceControlModule::Get().SetProvider(DesiredRootProvider->GetName())
```

<a id="sym-158015"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 15 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam(FSourceControlProviderEvent,ISourceControlProvider &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FSourceControlProviderEvent,ISourceControlProvider &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158016"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::FScopedSourceControlOverride

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 22 · prototype

```
UE::FileSandboxCore::FScopedSourceControlOverride::FScopedSourceControlOverride(ISourceControlProvider & InInitialProvider UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-158017"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::~FScopedSourceControlOverride

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 23 · prototype

```
UE::FileSandboxCore::FScopedSourceControlOverride::~FScopedSourceControlOverride()
```

[Разбор связанной реализации](symbols-0159.md#sym-158012)

<a id="sym-158018"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::SetRootProvider

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 26 · prototype

```
void UE::FileSandboxCore::FScopedSourceControlOverride::SetRootProvider(ISourceControlProvider & InNewProvider)
```

[Разбор связанной реализации](symbols-0159.md#sym-158013)

Комментарий исходника

```
Changes the root source control provider again, as if ~FScopedSourceControlOverride() and FScopedSourceControlOverride were called again.
```

<a id="sym-158019"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::GetProxiedSourceControlProvider

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 29 · function

```
ISourceControlProvider & UE::FileSandboxCore::FScopedSourceControlOverride::GetProxiedSourceControlProvider() const
```

Границы Ctags · строки 29–29

```
29 Возвращает *ProxiedSourceControlProvider
```

<a id="sym-158020"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::OnProxiedProviderChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 32 · function

```
FSourceControlProviderEvent & UE::FileSandboxCore::FScopedSourceControlOverride::OnProxiedProviderChanged()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnProxiedProviderChangedDelegate
```

<a id="sym-158021"></a>

## UE::FileSandboxCore::FScopedSourceControlOverride::HandleProviderChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/ScopedSourceControlOverride.h, строка 51 · prototype

```
void UE::FileSandboxCore::FScopedSourceControlOverride::HandleProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

[Разбор связанной реализации](symbols-0159.md#sym-158014)

Комментарий исходника

```
Delegate to handle provider change and change our underlying provider.
```

<a id="sym-158022"></a>

## UE::FileSandboxCore::END_DEFINE_SPEC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 17 · prototype

```
UE::FileSandboxCore::END_DEFINE_SPEC(FMountPointUtilsSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-158023"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 19 · function

```
void UE::FileSandboxCore::FMountPointUtilsSpec::Define()
```

AST · строки 19–308

```
21 Вызывает BeforeEach([this] { // Old project layout, as captured in a manifest. Mount RootPaths are stored with a trailing // directory separator, matching the convention from FPackageName::LongPackageNameToFilename. ManifestMountPoints.Reset(); ManifestMountPoints.Emplace(TEXT("/Game/"), TEXT("C:/MyProject/Content/")); ManifestMountPoints.Emplace(TEXT("/Engine/"), TEXT("C:/UE/Engine/Content/")); ManifestMountPoints.Emplace(TEXT("/MyPlugin/"), TEXT("C:/MyProject/Plugins/MyPlugin/Content/")); // New project layout, after the user moved the .uproject. CurrentMountPoints.Reset(); CurrentMountPoints.Emplace(TEXT("/Game/"), TEXT("D:/NewLocation/MyProject/Content/")); CurrentMountPoints.Emplace(TEXT("/Engine/"), TEXT("D:/UE/Engine/Content/")); CurrentMountPoints.Emplace(TEXT("/MyPlugin/"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/")); })
37 Вызывает Describe("MigrateMountPoint", [this] { It("rebases a file path onto the current mount with the same MountName", [this] { const TArray<FString> Inputs = { TEXT("C:/MyProject/Content/MyBlueprint.uasset"), TEXT("C:/UE/Engine/Content/Core/Foo.uasset"), TEXT("C:/MyProject/Plugins/MyPlugin/Content/Sub/Asset.uasset"), }; const TArray<FString> Expected = { TEXT("D:/NewLocation/MyProject/Content/MyBlueprint.uasset"), TEXT("D:/UE/Engine/Content/Core/Foo.uasset"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/Sub/Asset.uasset"), }; for (int32 Index = 0; Index < Inputs.Num(); ++Index) { const TOptional<FString> Migrated = MigrateMountPoint(Inputs[Index], ManifestMountPoints, CurrentMountPoints); const FString Description = FString::Printf(TEXT("[%d] %s"), Index, *Inputs[Index]); if (TestTrue(Description + TEXT(" matched"), Migrated.IsSet())) { TestEqual(*Description, *Migrated, Expected[Index]); } } }); It("rebases a path that is exactly a mount root", [this] { // A bare RootPath (no relative tail) is just the mount root itself. const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Content/"), ManifestMountPoints, CurrentMountPoints ); if (TestTrue(TEXT("matched"), Migrated.IsSet())) { TestEqual(TEXT("rebased"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Content/"))); } }); It("is case-insensitive on the prefix match", [this] { const TOptional<FString> Migrated = MigrateMountPoint( TEXT("c:/myproject/content/MyBlueprint.uasset"), ManifestMountPoints, CurrentMountPoints ); if (TestTrue(TEXT("matched"), Migrated.IsSet())) { // The relative tail is preserved verbatim from the input. TestEqual(TEXT("rebased"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Content/MyBlueprint.uasset"))); } }); It("returns unset when no manifest mount is a prefix of the input", [this] { const TArray<FString> Inputs = { TEXT("C:/SomeOtherDir/Foo.uasset"), TEXT(""), TEXT("C:/MyProject"), // shorter than any RootPath in the manifest }; for (const FString& Input : Inputs) { const TOptional<FString> Migrated = MigrateMountPoint(Input, ManifestMountPoints, CurrentMountPoints); TestFalse(FString::Printf(TEXT("no match for '%s'"), *Input), Migrated.IsSet()); } }); It("does not falsely match across non-separator boundaries", [this] { // "C:/MyProject/Content" must not be treated as a prefix of "C:/MyProject/ContentExtra/...". const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/ContentExtra/Foo.uasset"), ManifestMountPoints, CurrentMountPoints ); TestFalse(TEXT("rejected"), Migrated.IsSet()); }); It("picks the longest matching mount when mounts are nested", [this] { // Add a parent mount that also prefixes the plugin path. The plugin mount is the longer // match and must win, otherwise the path would be rebased through the parent mount. ManifestMountPoints.Emplace(TEXT("/Project/"), TEXT("C:/MyProject/Plugins/")); CurrentMountPoints.Emplace(TEXT("/Project/"), TEXT("D:/NewLocation/MyProject/Plugins/")); const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Plugins/MyPlugin/Content/Asset.uasset"), ManifestMountPoints, CurrentMountPoints ); if (TestTrue(TEXT("matched"), Migrated.IsSet())) { TestEqual( TEXT("longest match wins"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/Asset.uasset")) ); } }); It("returns unset when the matched manifest mount has no current counterpart", [this] { // The manifest still has /MyPlugin/ but the current mount points no longer include it // (e.g. plugin was uninstalled). The path cannot be rebased. CurrentMountPoints.RemoveAll([](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == TEXT("/MyPlugin/"); }); const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Plugins/MyPlugin/Content/Asset.uasset"), ManifestMountPoints, CurrentMountPoints ); TestFalse(TEXT("no current mount for /MyPlugin/"), Migrated.IsSet()); }); })
160 Вызывает Describe("MigrateMountPoints", [this] { It("updates each manifest mount's RootPath from its current counterpart", [this] { MigrateMountPoints(ManifestMountPoints, CurrentMountPoints); const TArray<FString> ExpectedRootPaths = { TEXT("D:/NewLocation/MyProject/Content/"), TEXT("D:/UE/Engine/Content/"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/"), }; if (TestEqual(TEXT("count"), ManifestMountPoints.Num(), ExpectedRootPaths.Num())) { for (int32 Index = 0; Index < ManifestMountPoints.Num(); ++Index) { TestEqual( *FString::Printf(TEXT("[%d] %s RootPath"), Index, *ManifestMountPoints[Index].MountName), ManifestMountPoints[Index].RootPath, ExpectedRootPaths[Index] ); } } }); It("preserves MountName for each entry", [this] { const TArray<FString> ExpectedNames = { TEXT("/Game/"), TEXT("/Engine/"), TEXT("/MyPlugin/"), }; MigrateMountPoints(ManifestMountPoints, CurrentMountPoints); if (TestEqual(TEXT("count"), ManifestMountPoints.Num(), ExpectedNames.Num())) { for (int32 Index = 0; Index < ManifestMountPoints.Num(); ++Index) { TestEqual( *FString::Printf(TEXT("[%d] MountName"), Index), ManifestMountPoints[Index].MountName, ExpectedNames[Index] ); } } }); It("leaves mount points with no current counterpart untouched", [this] { // /RemovedPlugin/ exists only in the manifest. The header contract says unmatched // mount points are left as they were. ManifestMountPoints.Emplace(TEXT("/RemovedPlugin/"), TEXT("C:/MyProject/Plugins/RemovedPlugin/Content/")); MigrateMountPoints(ManifestMountPoints, CurrentMountPoints); const FFileSandboxCore_MountPoint* Removed = ManifestMountPoints.FindByPredicate( [](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == TEXT("/RemovedPlugin/"); }); if (TestNotNull(TEXT("still present"), Removed)) { TestEqual( TEXT("RootPath unchanged"), Removed->RootPath, FString(TEXT("C:/MyProject/Plugins/RemovedPlugin/Content/")) ); } }); })
234 Вызывает Describe("MigrateManifestFilePaths", [this] { It("rebases manifest file paths and mount points using the engine's current mounts", [this] { // Pick whatever mount the engine currently has registered as the test subject — // the migration logic itself doesn't care which mount name is used.
			FFileSandboxCore_MountPointsInfo CurrentInfo;
			CurrentInfo.Initialize();
			if (!TestFalse(TEXT("engine has at least one registered mount"), CurrentInfo.MountPoints.IsEmpty()))
			{
				return;
			}
			const FString MountName  = CurrentInfo.MountPoints[0].MountName;
			const FString CurrentRoot = CurrentInfo.MountPoints[0].RootPath;

			// Build a manifest whose mount points reference a stale RootPath, and whose file
			// paths live under that stale RootPath.
			const FString StaleRoot = TEXT("X:/Stale/Mount");

			FFileSandboxCore_ManifestData Manifest;
			Manifest.MountPoints.MountPoints.Emplace(MountName, StaleRoot);
			Manifest.ModifiedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Modified.uasset")));
			Manifest.AddedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Added.uasset")));

			const FDateTime DeletedTimestamp(2024, 1, 1);
			Manifest.DeletedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Deleted.uasset")), DeletedTimestamp);

			MigrateManifestFilePaths(Manifest);

			// File paths must now live under the current mount root, not the stale one.
			const FString ExpectedModified = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Modified.uasset")));
			const FString ExpectedAdded    = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Added.uasset")));
			const FString ExpectedDeleted  = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Deleted.uasset")));

			TestTrue(TEXT("ModifiedFiles rebased"), Manifest.ModifiedFiles.GetFiles().Contains(ExpectedModified));
			TestTrue(TEXT("AddedFiles rebased"),    Manifest.AddedFiles.GetFiles().Contains(ExpectedAdded));
			TestTrue(TEXT("DeletedFiles rebased"),  Manifest.DeletedFiles.GetFiles().Contains(ExpectedDeleted));

			// The timestamp recorded against the deleted file must survive migration.
			const TOptional<FDateTime> RetrievedTimestamp = Manifest.DeletedFiles.GetTimestamp(ExpectedDeleted);
			if (TestTrue(TEXT("timestamp present"), RetrievedTimestamp.IsSet()))
			{
				TestEqual(TEXT("timestamp preserved"), *RetrievedTimestamp, DeletedTimestamp);
			}

			// The manifest's own mount points must now reflect the current RootPath. const FFileSandboxCore_MountPoint* MigratedMount = Manifest.MountPoints.MountPoints.FindByPredicate( [&MountName](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == MountName; }); if (TestNotNull(TEXT("mount still present"), MigratedMount)) { TestEqual(TEXT("mount RootPath updated to current"), MigratedMount->RootPath, CurrentRoot); } }); It("leaves paths that match no mount untouched", [this] { // Build a manifest whose mount points have no counterpart in the engine. File paths // under those mounts cannot be rebased and must be left alone. FFileSandboxCore_ManifestData Manifest; Manifest.MountPoints.MountPoints.Emplace(TEXT("/MountThatDoesNotExist/"), TEXT("X:/Foreign/Root")); const FString UnchangedPath = FPaths::ConvertRelativePathToFull(TEXT("X:/Foreign/Root/Asset.uasset")); Manifest.ModifiedFiles.Add(UnchangedPath); MigrateManifestFilePaths(Manifest); TestTrue( TEXT("Path with no matching mount is preserved"), Manifest.ModifiedFiles.GetFiles().Contains(UnchangedPath) ); }); })
```

<a id="sym-158024"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 22 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0102
```

Лямбда AST · строки 22–35

```
21 Захват лямбды — [this]
25 Вызывает ManifestMountPoints.Reset()
26 Вызывает ManifestMountPoints.Emplace(TEXT("/Game/"), TEXT("C:/MyProject/Content/"))
27 Вызывает ManifestMountPoints.Emplace(TEXT("/Engine/"), TEXT("C:/UE/Engine/Content/"))
28 Вызывает ManifestMountPoints.Emplace(TEXT("/MyPlugin/"), TEXT("C:/MyProject/Plugins/MyPlugin/Content/"))
31 Вызывает CurrentMountPoints.Reset()
32 Вызывает CurrentMountPoints.Emplace(TEXT("/Game/"), TEXT("D:/NewLocation/MyProject/Content/"))
33 Вызывает CurrentMountPoints.Emplace(TEXT("/Engine/"), TEXT("D:/UE/Engine/Content/"))
34 Вызывает CurrentMountPoints.Emplace(TEXT("/MyPlugin/"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/"))
```

<a id="sym-158025"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 38 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202
```

Лямбда AST · строки 38–158

```
37 Захват лямбды — [this]
39 Вызывает It("rebases a file path onto the current mount with the same MountName", [this] { const TArray<FString> Inputs = { TEXT("C:/MyProject/Content/MyBlueprint.uasset"), TEXT("C:/UE/Engine/Content/Core/Foo.uasset"), TEXT("C:/MyProject/Plugins/MyPlugin/Content/Sub/Asset.uasset"), }; const TArray<FString> Expected = { TEXT("D:/NewLocation/MyProject/Content/MyBlueprint.uasset"), TEXT("D:/UE/Engine/Content/Core/Foo.uasset"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/Sub/Asset.uasset"), }; for (int32 Index = 0; Index < Inputs.Num(); ++Index) { const TOptional<FString> Migrated = MigrateMountPoint(Inputs[Index], ManifestMountPoints, CurrentMountPoints); const FString Description = FString::Printf(TEXT("[%d] %s"), Index, *Inputs[Index]); if (TestTrue(Description + TEXT(" matched"), Migrated.IsSet())) { TestEqual(*Description, *Migrated, Expected[Index]); } } })
65 Вызывает It("rebases a path that is exactly a mount root", [this] { // A bare RootPath (no relative tail) is just the mount root itself. const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Content/"), ManifestMountPoints, CurrentMountPoints ); if (TestTrue(TEXT("matched"), Migrated.IsSet())) { TestEqual(TEXT("rebased"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Content/"))); } })
79 Вызывает It("is case-insensitive on the prefix match", [this] { const TOptional<FString> Migrated = MigrateMountPoint( TEXT("c:/myproject/content/MyBlueprint.uasset"), ManifestMountPoints, CurrentMountPoints ); if (TestTrue(TEXT("matched"), Migrated.IsSet())) { // The relative tail is preserved verbatim from the input. TestEqual(TEXT("rebased"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Content/MyBlueprint.uasset"))); } })
93 Вызывает It("returns unset when no manifest mount is a prefix of the input", [this] { const TArray<FString> Inputs = { TEXT("C:/SomeOtherDir/Foo.uasset"), TEXT(""), TEXT("C:/MyProject"), // shorter than any RootPath in the manifest }; for (const FString& Input : Inputs) { const TOptional<FString> Migrated = MigrateMountPoint(Input, ManifestMountPoints, CurrentMountPoints); TestFalse(FString::Printf(TEXT("no match for '%s'"), *Input), Migrated.IsSet()); } })
109 Вызывает It("does not falsely match across non-separator boundaries", [this] { // "C:/MyProject/Content" must not be treated as a prefix of "C:/MyProject/ContentExtra/...". const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/ContentExtra/Foo.uasset"), ManifestMountPoints, CurrentMountPoints ); TestFalse(TEXT("rejected"), Migrated.IsSet()); })
120 Вызывает It("picks the longest matching mount when mounts are nested", [this] { // Add a parent mount that also prefixes the plugin path. The plugin mount is the longer // match and must win, otherwise the path would be rebased through the parent mount. ManifestMountPoints.Emplace(TEXT("/Project/"), TEXT("C:/MyProject/Plugins/")); CurrentMountPoints.Emplace(TEXT("/Project/"), TEXT("D:/NewLocation/MyProject/Plugins/")); const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Plugins/MyPlugin/Content/Asset.uasset"), ManifestMountPoints, CurrentMountPoints ); if (TestTrue(TEXT("matched"), Migrated.IsSet())) { TestEqual( TEXT("longest match wins"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/Asset.uasset")) ); } })
142 Вызывает It("returns unset when the matched manifest mount has no current counterpart", [this] { // The manifest still has /MyPlugin/ but the current mount points no longer include it // (e.g. plugin was uninstalled). The path cannot be rebased. CurrentMountPoints.RemoveAll([](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == TEXT("/MyPlugin/"); }); const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Plugins/MyPlugin/Content/Asset.uasset"), ManifestMountPoints, CurrentMountPoints ); TestFalse(TEXT("no current mount for /MyPlugin/"), Migrated.IsSet()); })
```

<a id="sym-158026"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 40 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0302
```

Лямбда AST · строки 40–63

```
39 Захват лямбды — [this]
41 Объявляет — const TArray<FString> Inputs = { TEXT("C:/MyProject/Content/MyBlueprint.uasset"), TEXT("C:/UE/Engine/Content/Core/Foo.uasset"), TEXT("C:/MyProject/Plugins/MyPlugin/Content/Sub/Asset.uasset"), };
47 Объявляет — const TArray<FString> Expected = { TEXT("D:/NewLocation/MyProject/Content/MyBlueprint.uasset"), TEXT("D:/UE/Engine/Content/Core/Foo.uasset"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/Sub/Asset.uasset"), };
54 Цикл — for (int32 Index = 0; Index < Inputs.Num(); ++Index)
56   Объявляет — const TOptional<FString> Migrated = MigrateMountPoint(Inputs[Index], ManifestMountPoints, CurrentMountPoints);
57   Объявляет — const FString Description = FString::Printf(TEXT("[%d] %s"), Index, *Inputs[Index]);
58   Если (TestTrue(Description + TEXT(" matched"), Migrated.IsSet()))
60     Вызывает TestEqual(*Description, *Migrated, Expected[Index])
```

<a id="sym-158027"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 66 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0402
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — [this]
68 Объявляет — const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Content/"), ManifestMountPoints, CurrentMountPoints );
73 Если (TestTrue(TEXT("matched"), Migrated.IsSet()))
75   Вызывает TestEqual(TEXT("rebased"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Content/")))
```

<a id="sym-158028"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 80 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0502
```

Лямбда AST · строки 80–91

```
79 Захват лямбды — [this]
81 Объявляет — const TOptional<FString> Migrated = MigrateMountPoint( TEXT("c:/myproject/content/MyBlueprint.uasset"), ManifestMountPoints, CurrentMountPoints );
86 Если (TestTrue(TEXT("matched"), Migrated.IsSet()))
89   Вызывает TestEqual(TEXT("rebased"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Content/MyBlueprint.uasset")))
```

<a id="sym-158029"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 94 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0602
```

Лямбда AST · строки 94–107

```
93 Захват лямбды — [this]
95 Объявляет — const TArray<FString> Inputs = { TEXT("C:/SomeOtherDir/Foo.uasset"), TEXT(""), TEXT("C:/MyProject"), // shorter than any RootPath in the manifest };
102 Перебор — for (const FString& Input : Inputs)
104   Объявляет — const TOptional<FString> Migrated = MigrateMountPoint(Input, ManifestMountPoints, CurrentMountPoints);
105   Вызывает TestFalse(FString::Printf(TEXT("no match for '%s'"), *Input), Migrated.IsSet())
```

<a id="sym-158030"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0702

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 110 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0702
```

Лямбда AST · строки 110–118

```
109 Захват лямбды — [this]
112 Объявляет — const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/ContentExtra/Foo.uasset"), ManifestMountPoints, CurrentMountPoints );
117 Вызывает TestFalse(TEXT("rejected"), Migrated.IsSet())
```

<a id="sym-158031"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0802

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 121 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0802
```

Лямбда AST · строки 121–140

```
120 Захват лямбды — [this]
124 Вызывает ManifestMountPoints.Emplace(TEXT("/Project/"), TEXT("C:/MyProject/Plugins/"))
125 Вызывает CurrentMountPoints.Emplace(TEXT("/Project/"), TEXT("D:/NewLocation/MyProject/Plugins/"))
127 Объявляет — const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Plugins/MyPlugin/Content/Asset.uasset"), ManifestMountPoints, CurrentMountPoints );
132 Если (TestTrue(TEXT("matched"), Migrated.IsSet()))
134   Вызывает TestEqual( TEXT("longest match wins"), *Migrated, FString(TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/Asset.uasset")) )
```

<a id="sym-158032"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0902

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 143 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0902
```

Лямбда AST · строки 143–157

```
142 Захват лямбды — [this]
146 Вызывает CurrentMountPoints.RemoveAll([](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == TEXT("/MyPlugin/"); })
151 Объявляет — const TOptional<FString> Migrated = MigrateMountPoint( TEXT("C:/MyProject/Plugins/MyPlugin/Content/Asset.uasset"), ManifestMountPoints, CurrentMountPoints );
156 Вызывает TestFalse(TEXT("no current mount for /MyPlugin/"), Migrated.IsSet())
```

<a id="sym-158033"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0902::__anon4cc208cb0a02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 147 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0202::__anon4cc208cb0902::__anon4cc208cb0a02(const FFileSandboxCore_MountPoint& InMount)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает InMount.MountName == TEXT("/MyPlugin/")
```

<a id="sym-158034"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 161 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02
```

Лямбда AST · строки 161–232

```
160 Захват лямбды — [this]
162 Вызывает It("updates each manifest mount's RootPath from its current counterpart", [this] { MigrateMountPoints(ManifestMountPoints, CurrentMountPoints); const TArray<FString> ExpectedRootPaths = { TEXT("D:/NewLocation/MyProject/Content/"), TEXT("D:/UE/Engine/Content/"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/"), }; if (TestEqual(TEXT("count"), ManifestMountPoints.Num(), ExpectedRootPaths.Num())) { for (int32 Index = 0; Index < ManifestMountPoints.Num(); ++Index) { TestEqual( *FString::Printf(TEXT("[%d] %s RootPath"), Index, *ManifestMountPoints[Index].MountName), ManifestMountPoints[Index].RootPath, ExpectedRootPaths[Index] ); } } })
186 Вызывает It("preserves MountName for each entry", [this] { const TArray<FString> ExpectedNames = { TEXT("/Game/"), TEXT("/Engine/"), TEXT("/MyPlugin/"), }; MigrateMountPoints(ManifestMountPoints, CurrentMountPoints); if (TestEqual(TEXT("count"), ManifestMountPoints.Num(), ExpectedNames.Num())) { for (int32 Index = 0; Index < ManifestMountPoints.Num(); ++Index) { TestEqual( *FString::Printf(TEXT("[%d] MountName"), Index), ManifestMountPoints[Index].MountName, ExpectedNames[Index] ); } } })
210 Вызывает It("leaves mount points with no current counterpart untouched", [this] { // /RemovedPlugin/ exists only in the manifest. The header contract says unmatched // mount points are left as they were. ManifestMountPoints.Emplace(TEXT("/RemovedPlugin/"), TEXT("C:/MyProject/Plugins/RemovedPlugin/Content/")); MigrateMountPoints(ManifestMountPoints, CurrentMountPoints); const FFileSandboxCore_MountPoint* Removed = ManifestMountPoints.FindByPredicate( [](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == TEXT("/RemovedPlugin/"); }); if (TestNotNull(TEXT("still present"), Removed)) { TestEqual( TEXT("RootPath unchanged"), Removed->RootPath, FString(TEXT("C:/MyProject/Plugins/RemovedPlugin/Content/")) ); } })
```

<a id="sym-158035"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0c02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 163 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0c02
```

Лямбда AST · строки 163–184

```
162 Захват лямбды — [this]
164 Вызывает MigrateMountPoints(ManifestMountPoints, CurrentMountPoints)
166 Объявляет — const TArray<FString> ExpectedRootPaths = { TEXT("D:/NewLocation/MyProject/Content/"), TEXT("D:/UE/Engine/Content/"), TEXT("D:/NewLocation/MyProject/Plugins/MyPlugin/Content/"), };
173 Если (TestEqual(TEXT("count"), ManifestMountPoints.Num(), ExpectedRootPaths.Num()))
175   Цикл — for (int32 Index = 0; Index < ManifestMountPoints.Num(); ++Index)
177     Вызывает TestEqual( *FString::Printf(TEXT("[%d] %s RootPath"), Index, *ManifestMountPoints[Index].MountName), ManifestMountPoints[Index].RootPath, ExpectedRootPaths[Index] )
```

<a id="sym-158036"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0d02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 187 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0d02
```

Лямбда AST · строки 187–208

```
186 Захват лямбды — [this]
188 Объявляет — const TArray<FString> ExpectedNames = { TEXT("/Game/"), TEXT("/Engine/"), TEXT("/MyPlugin/"), };
195 Вызывает MigrateMountPoints(ManifestMountPoints, CurrentMountPoints)
197 Если (TestEqual(TEXT("count"), ManifestMountPoints.Num(), ExpectedNames.Num()))
199   Цикл — for (int32 Index = 0; Index < ManifestMountPoints.Num(); ++Index)
201     Вызывает TestEqual( *FString::Printf(TEXT("[%d] MountName"), Index), ManifestMountPoints[Index].MountName, ExpectedNames[Index] )
```

<a id="sym-158037"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0e02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 211 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0e02
```

Лямбда AST · строки 211–231

```
210 Захват лямбды — [this]
214 Вызывает ManifestMountPoints.Emplace(TEXT("/RemovedPlugin/"), TEXT("C:/MyProject/Plugins/RemovedPlugin/Content/"))
216 Вызывает MigrateMountPoints(ManifestMountPoints, CurrentMountPoints)
218 Объявляет — const FFileSandboxCore_MountPoint* Removed = ManifestMountPoints.FindByPredicate( [](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == TEXT("/RemovedPlugin/"); });
223 Если (TestNotNull(TEXT("still present"), Removed))
225   Вызывает TestEqual( TEXT("RootPath unchanged"), Removed->RootPath, FString(TEXT("C:/MyProject/Plugins/RemovedPlugin/Content/")) )
```

<a id="sym-158038"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0e02::__anon4cc208cb0f02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 220 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb0b02::__anon4cc208cb0e02::__anon4cc208cb0f02(const FFileSandboxCore_MountPoint& InMount)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Возвращает InMount.MountName == TEXT("/RemovedPlugin/")
```

<a id="sym-158039"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 235 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002
```

Лямбда AST · строки 235–307

```
234 Захват лямбды — [this]
236 Вызывает It("rebases manifest file paths and mount points using the engine's current mounts", [this] { // Pick whatever mount the engine currently has registered as the test subject — // the migration logic itself doesn't care which mount name is used.
			FFileSandboxCore_MountPointsInfo CurrentInfo;
			CurrentInfo.Initialize();
			if (!TestFalse(TEXT("engine has at least one registered mount"), CurrentInfo.MountPoints.IsEmpty()))
			{
				return;
			}
			const FString MountName  = CurrentInfo.MountPoints[0].MountName;
			const FString CurrentRoot = CurrentInfo.MountPoints[0].RootPath;

			// Build a manifest whose mount points reference a stale RootPath, and whose file
			// paths live under that stale RootPath.
			const FString StaleRoot = TEXT("X:/Stale/Mount");

			FFileSandboxCore_ManifestData Manifest;
			Manifest.MountPoints.MountPoints.Emplace(MountName, StaleRoot);
			Manifest.ModifiedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Modified.uasset")));
			Manifest.AddedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Added.uasset")));

			const FDateTime DeletedTimestamp(2024, 1, 1);
			Manifest.DeletedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Deleted.uasset")), DeletedTimestamp);

			MigrateManifestFilePaths(Manifest);

			// File paths must now live under the current mount root, not the stale one.
			const FString ExpectedModified = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Modified.uasset")));
			const FString ExpectedAdded    = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Added.uasset")));
			const FString ExpectedDeleted  = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Deleted.uasset")));

			TestTrue(TEXT("ModifiedFiles rebased"), Manifest.ModifiedFiles.GetFiles().Contains(ExpectedModified));
			TestTrue(TEXT("AddedFiles rebased"),    Manifest.AddedFiles.GetFiles().Contains(ExpectedAdded));
			TestTrue(TEXT("DeletedFiles rebased"),  Manifest.DeletedFiles.GetFiles().Contains(ExpectedDeleted));

			// The timestamp recorded against the deleted file must survive migration.
			const TOptional<FDateTime> RetrievedTimestamp = Manifest.DeletedFiles.GetTimestamp(ExpectedDeleted);
			if (TestTrue(TEXT("timestamp present"), RetrievedTimestamp.IsSet()))
			{
				TestEqual(TEXT("timestamp preserved"), *RetrievedTimestamp, DeletedTimestamp);
			}

			// The manifest's own mount points must now reflect the current RootPath. const FFileSandboxCore_MountPoint* MigratedMount = Manifest.MountPoints.MountPoints.FindByPredicate( [&MountName](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == MountName; }); if (TestNotNull(TEXT("mount still present"), MigratedMount)) { TestEqual(TEXT("mount RootPath updated to current"), MigratedMount->RootPath, CurrentRoot); } })
291 Вызывает It("leaves paths that match no mount untouched", [this] { // Build a manifest whose mount points have no counterpart in the engine. File paths // under those mounts cannot be rebased and must be left alone. FFileSandboxCore_ManifestData Manifest; Manifest.MountPoints.MountPoints.Emplace(TEXT("/MountThatDoesNotExist/"), TEXT("X:/Foreign/Root")); const FString UnchangedPath = FPaths::ConvertRelativePathToFull(TEXT("X:/Foreign/Root/Asset.uasset")); Manifest.ModifiedFiles.Add(UnchangedPath); MigrateManifestFilePaths(Manifest); TestTrue( TEXT("Path with no matching mount is preserved"), Manifest.ModifiedFiles.GetFiles().Contains(UnchangedPath) ); })
```

<a id="sym-158040"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002::__anon4cc208cb1102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 237 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002::__anon4cc208cb1102
```

Лямбда AST · строки 237–289

```
236 Захват лямбды — [this]
240 Объявляет — FFileSandboxCore_MountPointsInfo CurrentInfo;
241 Вызывает CurrentInfo.Initialize()
242 Если (!TestFalse(TEXT("engine has at least one registered mount"), CurrentInfo.MountPoints.IsEmpty()))
244   Завершает вызов без значения
246 Объявляет — const FString MountName = CurrentInfo.MountPoints[0].MountName;
247 Объявляет — const FString CurrentRoot = CurrentInfo.MountPoints[0].RootPath;
251 Объявляет — const FString StaleRoot = TEXT("X:/Stale/Mount");
253 Объявляет — FFileSandboxCore_ManifestData Manifest;
254 Вызывает Manifest.MountPoints.MountPoints.Emplace(MountName, StaleRoot)
255 Вызывает Manifest.ModifiedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Modified.uasset")))
256 Вызывает Manifest.AddedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Added.uasset")))
258 Объявляет — const FDateTime DeletedTimestamp(2024, 1, 1);
259 Вызывает Manifest.DeletedFiles.Add(FPaths::Combine(StaleRoot, TEXT("Deleted.uasset")), DeletedTimestamp)
261 Вызывает MigrateManifestFilePaths(Manifest)
264 Объявляет — const FString ExpectedModified = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Modified.uasset")));
265 Объявляет — const FString ExpectedAdded = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Added.uasset")));
266 Объявляет — const FString ExpectedDeleted = FPaths::ConvertRelativePathToFull(FPaths::Combine(CurrentRoot, TEXT("Deleted.uasset")));
268 Вызывает TestTrue(TEXT("ModifiedFiles rebased"), Manifest.ModifiedFiles.GetFiles().Contains(ExpectedModified))
269 Вызывает TestTrue(TEXT("AddedFiles rebased"), Manifest.AddedFiles.GetFiles().Contains(ExpectedAdded))
270 Вызывает TestTrue(TEXT("DeletedFiles rebased"), Manifest.DeletedFiles.GetFiles().Contains(ExpectedDeleted))
273 Объявляет — const TOptional<FDateTime> RetrievedTimestamp = Manifest.DeletedFiles.GetTimestamp(ExpectedDeleted);
274 Если (TestTrue(TEXT("timestamp present"), RetrievedTimestamp.IsSet()))
276   Вызывает TestEqual(TEXT("timestamp preserved"), *RetrievedTimestamp, DeletedTimestamp)
280 Объявляет — const FFileSandboxCore_MountPoint* MigratedMount = Manifest.MountPoints.MountPoints.FindByPredicate( [&MountName](const FFileSandboxCore_MountPoint& InMount) { return InMount.MountName == MountName; });
285 Если (TestNotNull(TEXT("mount still present"), MigratedMount))
287   Вызывает TestEqual(TEXT("mount RootPath updated to current"), MigratedMount->RootPath, CurrentRoot)
```

<a id="sym-158041"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002::__anon4cc208cb1102::__anon4cc208cb1202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 282 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002::__anon4cc208cb1102::__anon4cc208cb1202(const FFileSandboxCore_MountPoint& InMount)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [&MountName]
283 Возвращает InMount.MountName == MountName
```

<a id="sym-158042"></a>

## UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002::__anon4cc208cb1302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/MountPointMigration.spec.cpp, строка 292 · function

```
UE::FileSandboxCore::FMountPointUtilsSpec::Define::__anon4cc208cb1002::__anon4cc208cb1302
```

Лямбда AST · строки 292–306

```
291 Захват лямбды — [this]
295 Объявляет — FFileSandboxCore_ManifestData Manifest;
296 Вызывает Manifest.MountPoints.MountPoints.Emplace(TEXT("/MountThatDoesNotExist/"), TEXT("X:/Foreign/Root"))
297 Объявляет — const FString UnchangedPath = FPaths::ConvertRelativePathToFull(TEXT("X:/Foreign/Root/Asset.uasset"));
298 Вызывает Manifest.ModifiedFiles.Add(UnchangedPath)
300 Вызывает MigrateManifestFilePaths(Manifest)
302 Вызывает TestTrue( TEXT("Path with no matching mount is preserved"), Manifest.ModifiedFiles.GetFiles().Contains(UnchangedPath) )
```

<a id="sym-158043"></a>

## UE::FileSandboxCore::TrimToReferencedMountPointsTests::CollectMountNames

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 16 · function

```
TArray<FString> UE::FileSandboxCore::TrimToReferencedMountPointsTests::CollectMountNames(const FFileSandboxCore_ManifestData & InManifest)
```

AST · строки 16–25

```
18 Объявляет — TArray<FString> Names;
19 Вызывает Names.Reserve(InManifest.MountPoints.MountPoints.Num())
20 Перебор — for (const FFileSandboxCore_MountPoint& MountPoint : InManifest.MountPoints.MountPoints)
22   Вызывает Names.Add(MountPoint.MountName)
24 Возвращает Names
```

<a id="sym-158044"></a>

## UE::FileSandboxCore::END_DEFINE_SPEC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 30 · prototype

```
UE::FileSandboxCore::END_DEFINE_SPEC(FTrimToReferencedMountPointsSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-158045"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 32 · function

```
void UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define()
```

AST · строки 32–234

```
34 Вызывает BeforeEach([this] { // A manifest with three registered mount points but no file references yet. // Each test adds files (or doesn't) to drive which mount points should survive. Manifest = FFileSandboxCore_ManifestData{}; Manifest.MountPoints.MountPoints.Emplace(TEXT("/Game/"), TEXT("C:/MyProject/Content")); Manifest.MountPoints.MountPoints.Emplace(TEXT("/Engine/"), TEXT("C:/UE/Engine/Content")); Manifest.MountPoints.MountPoints.Emplace(TEXT("/MyPlugin/"), TEXT("C:/MyProject/Plugins/MyPlugin/Content")); })
44 Вызывает It("removes mount points that are not referenced by any file", [this] { // Only /Game/ is referenced. /Engine/ and /MyPlugin/ have no files under their RootPaths // and must be trimmed. const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("MyBlueprint.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/Game/"), }; for (const FString& Path : InputAddedFiles) { Manifest.AddedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
67 Вызывает It("keeps a mount referenced only by AddedFiles", [this] { const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Asset.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/MyPlugin/"), }; for (const FString& Path : InputAddedFiles) { Manifest.AddedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
88 Вызывает It("keeps a mount referenced only by ModifiedFiles", [this] { const TArray<FString> InputModifiedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Asset.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/MyPlugin/"), }; for (const FString& Path : InputModifiedFiles) { Manifest.ModifiedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
109 Вызывает It("keeps a mount referenced only by DeletedFiles", [this] { const TArray<FString> InputDeletedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Asset.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/MyPlugin/"), }; for (const FString& Path : InputDeletedFiles) { Manifest.DeletedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
130 Вызывает It("keeps all mounts when each is referenced by a different bucket", [this] { // One reference per bucket, each pointing at a different mount. All three should survive. const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("Added.uasset")), }; const TArray<FString> InputModifiedFiles = { FPaths::Combine(TEXT("C:/UE/Engine/Content"), TEXT("Modified.uasset")), }; const TArray<FString> InputDeletedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Deleted.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/Game/"), TEXT("/Engine/"), TEXT("/MyPlugin/"), }; for (const FString& Path : InputAddedFiles) { Manifest.AddedFiles.Add(Path); } for (const FString& Path : InputModifiedFiles) { Manifest.ModifiedFiles.Add(Path); } for (const FString& Path : InputDeletedFiles) { Manifest.DeletedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
161 Вызывает It("removes all mount points when no files are referenced", [this] { // No files added in any bucket — every mount point must be trimmed. const TArray<FString> ExpectedRemainingMountNames; TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
171 Вызывает It("does not falsely keep a mount whose RootPath is a non-separator prefix of a file", [this] { // "C:/MyProject/Content" must NOT be treated as a prefix of "C:/MyProject/ContentExtra/...", // so /Game/ should be trimmed even though the string-level prefix matches. Manifest.MountPoints.MountPoints.Emplace(TEXT("/ContentExtra/"), TEXT("C:/MyProject/ContentExtra")); const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/ContentExtra"), TEXT("Asset.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/ContentExtra/"), }; for (const FString& Path : InputAddedFiles) { Manifest.AddedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
196 Вызывает It("is a no-op when the manifest has no mount points", [this] { // Files are present but the mount point list is empty — nothing to trim, no crash. Manifest.MountPoints.MountPoints.Reset(); Manifest.AddedFiles.Add(FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("Asset.uasset"))); const TArray<FString> ExpectedRemainingMountNames; TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
209 Вызывает It("keeps mount points whose RootPath ends with a directory separator", [this] { // Some pipelines store RootPath with a trailing separator. Ensure that variant still matches // the file paths recorded against it. Manifest.MountPoints.MountPoints.Reset(); Manifest.MountPoints.MountPoints.Emplace(TEXT("/Game/"), TEXT("C:/MyProject/Content/")); const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("MyBlueprint.uasset")), }; const TArray<FString> ExpectedRemainingMountNames = { TEXT("/Game/"), }; for (const FString& Path : InputAddedFiles) { Manifest.AddedFiles.Add(Path); } TrimToReferencedMountPoints(Manifest); TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames); })
```

<a id="sym-158046"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 35 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00102
```

Лямбда AST · строки 35–42

```
34 Захват лямбды — [this]
38 Записывает в Manifest значение FFileSandboxCore_ManifestData{}
39 Вызывает Manifest.MountPoints.MountPoints.Emplace(TEXT("/Game/"), TEXT("C:/MyProject/Content"))
40 Вызывает Manifest.MountPoints.MountPoints.Emplace(TEXT("/Engine/"), TEXT("C:/UE/Engine/Content"))
41 Вызывает Manifest.MountPoints.MountPoints.Emplace(TEXT("/MyPlugin/"), TEXT("C:/MyProject/Plugins/MyPlugin/Content"))
```

<a id="sym-158047"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 45 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00202
```

Лямбда AST · строки 45–65

```
44 Захват лямбды — [this]
48 Объявляет — const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("MyBlueprint.uasset")), };
52 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/Game/"), };
57 Перебор — for (const FString& Path : InputAddedFiles)
59   Вызывает Manifest.AddedFiles.Add(Path)
62 Вызывает TrimToReferencedMountPoints(Manifest)
64 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158048"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 68 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00302
```

Лямбда AST · строки 68–86

```
67 Захват лямбды — [this]
69 Объявляет — const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Asset.uasset")), };
73 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/MyPlugin/"), };
78 Перебор — for (const FString& Path : InputAddedFiles)
80   Вызывает Manifest.AddedFiles.Add(Path)
83 Вызывает TrimToReferencedMountPoints(Manifest)
85 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158049"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 89 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00402
```

Лямбда AST · строки 89–107

```
88 Захват лямбды — [this]
90 Объявляет — const TArray<FString> InputModifiedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Asset.uasset")), };
94 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/MyPlugin/"), };
99 Перебор — for (const FString& Path : InputModifiedFiles)
101   Вызывает Manifest.ModifiedFiles.Add(Path)
104 Вызывает TrimToReferencedMountPoints(Manifest)
106 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158050"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 110 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00502
```

Лямбда AST · строки 110–128

```
109 Захват лямбды — [this]
111 Объявляет — const TArray<FString> InputDeletedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Asset.uasset")), };
115 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/MyPlugin/"), };
120 Перебор — for (const FString& Path : InputDeletedFiles)
122   Вызывает Manifest.DeletedFiles.Add(Path)
125 Вызывает TrimToReferencedMountPoints(Manifest)
127 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158051"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 131 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00602
```

Лямбда AST · строки 131–159

```
130 Захват лямбды — [this]
133 Объявляет — const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("Added.uasset")), };
137 Объявляет — const TArray<FString> InputModifiedFiles = { FPaths::Combine(TEXT("C:/UE/Engine/Content"), TEXT("Modified.uasset")), };
141 Объявляет — const TArray<FString> InputDeletedFiles = { FPaths::Combine(TEXT("C:/MyProject/Plugins/MyPlugin/Content"), TEXT("Deleted.uasset")), };
145 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/Game/"), TEXT("/Engine/"), TEXT("/MyPlugin/"), };
152 Перебор — for (const FString& Path : InputAddedFiles)
152   Вызывает Manifest.AddedFiles.Add(Path)
153 Перебор — for (const FString& Path : InputModifiedFiles)
153   Вызывает Manifest.ModifiedFiles.Add(Path)
154 Перебор — for (const FString& Path : InputDeletedFiles)
154   Вызывает Manifest.DeletedFiles.Add(Path)
156 Вызывает TrimToReferencedMountPoints(Manifest)
158 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158052"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00702

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 162 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00702
```

Лямбда AST · строки 162–169

```
161 Захват лямбды — [this]
164 Объявляет — const TArray<FString> ExpectedRemainingMountNames;
166 Вызывает TrimToReferencedMountPoints(Manifest)
168 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158053"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00802

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 172 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00802
```

Лямбда AST · строки 172–194

```
171 Захват лямбды — [this]
175 Вызывает Manifest.MountPoints.MountPoints.Emplace(TEXT("/ContentExtra/"), TEXT("C:/MyProject/ContentExtra"))
177 Объявляет — const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/ContentExtra"), TEXT("Asset.uasset")), };
181 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/ContentExtra/"), };
186 Перебор — for (const FString& Path : InputAddedFiles)
188   Вызывает Manifest.AddedFiles.Add(Path)
191 Вызывает TrimToReferencedMountPoints(Manifest)
193 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158054"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00902

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 197 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00902
```

Лямбда AST · строки 197–207

```
196 Захват лямбды — [this]
199 Вызывает Manifest.MountPoints.MountPoints.Reset()
200 Вызывает Manifest.AddedFiles.Add(FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("Asset.uasset")))
202 Объявляет — const TArray<FString> ExpectedRemainingMountNames;
204 Вызывает TrimToReferencedMountPoints(Manifest)
206 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158055"></a>

## UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00a02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Tests/TrimMountPoints.spec.cpp, строка 210 · function

```
UE::FileSandboxCore::FTrimToReferencedMountPointsSpec::Define::__anon03d930f00a02
```

Лямбда AST · строки 210–233

```
209 Захват лямбды — [this]
213 Вызывает Manifest.MountPoints.MountPoints.Reset()
214 Вызывает Manifest.MountPoints.MountPoints.Emplace(TEXT("/Game/"), TEXT("C:/MyProject/Content/"))
216 Объявляет — const TArray<FString> InputAddedFiles = { FPaths::Combine(TEXT("C:/MyProject/Content"), TEXT("MyBlueprint.uasset")), };
220 Объявляет — const TArray<FString> ExpectedRemainingMountNames = { TEXT("/Game/"), };
225 Перебор — for (const FString& Path : InputAddedFiles)
227   Вызывает Manifest.AddedFiles.Add(Path)
230 Вызывает TrimToReferencedMountPoints(Manifest)
232 Вызывает TestEqual(TEXT("remaining mount names"), TrimToReferencedMountPointsTests::CollectMountNames(Manifest), ExpectedRemainingMountNames)
```

<a id="sym-158056"></a>

## UE::FileSandboxCore::LexToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Types/Manager/LoadSandboxError.cpp, строка 9 · function

```
FString UE::FileSandboxCore::LexToString(ELoadSandboxLoadErrorReason InReason)
```

AST · строки 9–22

```
11 Операция — static_assert(static_cast<int32>(ELoadSandboxLoadErrorReason::Count) == 6, "Update this switch");
12 Выбор ветви — switch (InReason)
14   Ветка ELoadSandboxLoadErrorReason::InvalidDirectory
14     Возвращает TEXT("InvalidDirectory")
15   Ветка ELoadSandboxLoadErrorReason::InvalidName
15     Возвращает TEXT("InvalidName")
16   Ветка ELoadSandboxLoadErrorReason::IOError
16     Возвращает TEXT("IOError")
17   Ветка ELoadSandboxLoadErrorReason::CannotLeaveSandbox
17     Возвращает TEXT("CannotLeaveSandbox")
18   Ветка ELoadSandboxLoadErrorReason::IncompatibleVersion
18     Возвращает TEXT("IncompatibleVersion")
19   Ветка ELoadSandboxLoadErrorReason::Unspecified
19     Возвращает TEXT("Unspecified")
20   Ветка default
20     Вызывает checkNoEntry()
20     Возвращает TEXT("Unknown")
```

<a id="sym-158057"></a>

## UE::FileSandboxCore::LexToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Types/Manager/NewSandboxError.cpp, строка 10 · function

```
FString UE::FileSandboxCore::LexToString(ENewSandboxErrorReason InReason)
```

AST · строки 10–21

```
12 Операция — static_assert(static_cast<int32>(ENewSandboxErrorReason::Count) == 4, "Update this switch");
13 Выбор ветви — switch (InReason)
15   Ветка ENewSandboxErrorReason::UnsuitablePath
15     Возвращает TEXT("UnsuitablePath")
16   Ветка ENewSandboxErrorReason::IOError
16     Возвращает TEXT("IOError")
17   Ветка ENewSandboxErrorReason::CannotLeaveSandbox
17     Возвращает TEXT("CannotLeaveSandbox")
18   Ветка ENewSandboxErrorReason::Unspecified
18     Возвращает TEXT("Unspecified")
19   Ветка default
19     Вызывает checkNoEntry()
19     Возвращает TEXT("Unknown")
```

<a id="sym-158058"></a>

## UE::FileSandboxCore::ReplayChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.cpp, строка 28 · function

```
void UE::FileSandboxCore::ReplayChanges(IPackageReloadHandler & InReloaderHandler,TConstArrayView<FString> DeletedFiles,TConstArrayView<FString> ModifiedFiles,TConstArrayView<FString> AddedFiles,ESandboxPackageReloadPhase InPhase)
```

AST · строки 28–97

```
35 Объявляет — TArray<FName> PackagesPendingHotReload;
36 Перебор — for (const FString& Modified : ModifiedFiles)
38   Объявляет — FString PackageName;
39   Если (FPackageName::TryConvertFilenameToLongPackageName(Modified, PackageName))
41     Вызывает PackagesPendingHotReload.Add(FName(*PackageName))
46 Объявляет — TArray<FName> PackagesPendingPurge;
47 Объявляет — IFileManager& FileManager = IFileManager::Get();
48 Перебор — for (const FString& Deleted : DeletedFiles)
50   Объявляет — FString PackageName;
51   Если (FPackageName::TryConvertFilenameToLongPackageName(Deleted, PackageName))
53     Вызывает PackagesPendingPurge.Add(FName(*PackageName))
54     Вызывает FileManager.Delete(*Deleted)
58 Ветка препроцессора — #if WITH_EDITOR
65   Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
67     Объявляет — TArray<FString> FilesToRescan;
68     Вызывает FilesToRescan.Reserve(AddedFiles.Num() + ModifiedFiles.Num())
69     Вызывает FilesToRescan.Append(AddedFiles.GetData(), AddedFiles.Num())
70     Вызывает FilesToRescan.Append(ModifiedFiles.GetData(), ModifiedFiles.Num())
71     Если (!FilesToRescan.IsEmpty())
73       Вызывает AssetRegistry->ScanFilesSynchronous(FilesToRescan, /*bForceRescan=*/true)
81 Вызывает AppendExternalPersistentLevelForReload(PackagesPendingHotReload, PackagesPendingPurge)
83 Вызывает InReloaderHandler.HotReloadPackages(FHotReloadPackageArgs(InPhase, PackagesPendingHotReload))
84 Вызывает InReloaderHandler.PurgePackages(FPurgePackageArgs(InPhase, PackagesPendingPurge))
87 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
88   Объявляет — TArray<FFileChangeData> FileChanges;
89   Вызывает Algo::Transform(AddedFiles, FileChanges, [](const FString& File){ return FFileChangeData(File, FFileChangeData::FCA_Added); })
90   Если (FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded())
92     Вызывает DirectoryWatcherModule->RegisterExternalChanges(FileChanges)
96 Вызывает SynchronizeAssetRegistry()
```

<a id="sym-158059"></a>

## UE::FileSandboxCore::ReplayChanges::__anon8c5f21fa0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.cpp, строка 89 · function

```
UE::FileSandboxCore::ReplayChanges::__anon8c5f21fa0102(const FString& File)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает FFileChangeData(File, FFileChangeData::FCA_Added)
```

<a id="sym-158060"></a>

## UE::FileSandboxCore::SynchronizeAssetRegistry

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.cpp, строка 99 · function

```
void UE::FileSandboxCore::SynchronizeAssetRegistry()
```

AST · строки 99–110

```
101 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
102   Объявляет — IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcherIfLoaded();
103   Если (!DirectoryWatcher)
105     Завершает вызов без значения
108   Вызывает DirectoryWatcher->Tick(0.0f)
```

<a id="sym-158061"></a>

## UE::FileSandboxCore::FlushPackageLoading

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.cpp, строка 112 · function

```
void UE::FileSandboxCore::FlushPackageLoading(const FString & InPackageName,bool bForceBulkDataLoad)
```

AST · строки 112–132

```
114 Объявляет — UPackage* ExistingPackage = FindPackage(nullptr, *InPackageName);
115 Если (ExistingPackage)
117   Если (!ExistingPackage->IsFullyLoaded())
119     Вызывает FlushAsyncLoading()
120     Вызывает ExistingPackage->FullyLoad()
123   Если (bForceBulkDataLoad)
125     Вызывает ResetLoaders(ExistingPackage)
127   Иначе
127     Если (ExistingPackage->GetLinker())
129       Вызывает ExistingPackage->GetLinker()->Detach()
```

<a id="sym-158062"></a>

## UE::FileSandboxCore::FlushPackageFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.cpp, строка 134 · function

```
bool UE::FileSandboxCore::FlushPackageFile(const FString & InFilename,FName * OutPackageName,bool bForceLoad)
```

AST · строки 134–147

```
136 Объявляет — FString PackageName;
137 Если (FPackageName::TryConvertFilenameToLongPackageName(InFilename, PackageName))
139   Вызывает FlushPackageLoading(PackageName, bForceLoad)
140   Если (OutPackageName)
142     Записывает в *OutPackageName значение *PackageName
144   Возвращает true
146 Возвращает false
```

<a id="sym-158063"></a>

## UE::FileSandboxCore::ReplayChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.h, строка 18 · prototype

```
void UE::FileSandboxCore::ReplayChanges(IPackageReloadHandler & InReloaderHandler,TConstArrayView<FString> DeletedFiles,TConstArrayView<FString> ModifiedFiles,TConstArrayView<FString> AddedFiles,ESandboxPackageReloadPhase InPhase=ESandboxPackageReloadPhase::Startup)
```

[Разбор связанной реализации](symbols-0159.md#sym-158058)

Комментарий исходника

```
Utility for applying changes from manifest file to the current IPlatformFile.
```

<a id="sym-158064"></a>

## UE::FileSandboxCore::SynchronizeAssetRegistry

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.h, строка 25 · prototype

```
void UE::FileSandboxCore::SynchronizeAssetRegistry()
```

[Разбор связанной реализации](symbols-0159.md#sym-158060)

Комментарий исходника

```
Refreshes the assets registry after making underlying file changes.
```

<a id="sym-158065"></a>

## UE::FileSandboxCore::FlushPackageLoading

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.h, строка 28 · prototype

```
void UE::FileSandboxCore::FlushPackageLoading(const FString & InPackageName,bool bForceBulkDataLoad=true)
```

[Разбор связанной реализации](symbols-0159.md#sym-158061)

Комментарий исходника

```
Finishes loading the package, if currently async loading, and detaches the linker.
```

<a id="sym-158066"></a>

## UE::FileSandboxCore::FlushPackageFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/AssetUtils.h, строка 30 · prototype

```
bool UE::FileSandboxCore::FlushPackageFile(const FString & InFilename,FName * OutPackageName=nullptr,bool bForceLoad=true)
```

[Разбор связанной реализации](symbols-0159.md#sym-158062)

Комментарий исходника

```
Alternate variant that flushes package loading by filename instead.
```

<a id="sym-158067"></a>

## UE::FileSandboxCore::CommandDetail::HandleDeleteNamedSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.cpp, строка 37 · function

```
void UE::FileSandboxCore::CommandDetail::HandleDeleteNamedSandbox()
```

AST · строки 37–48

```
39 Объявляет — FString Name;
40 Если (FParse::Value(FCommandLine::Get(), DeleteSandboxByName, Name))
42   Объявляет — ISandboxManager& SandboxManager = IFileSandboxCoreModule::Get().GetSandboxManager();
43   Объявляет — const FDeleteSandboxResult DeleteResult = SandboxManager.DeleteNamedSandbox(FDeleteSandboxByNameArgs(Name));
45   Вызывает UE_CLOGF(DeleteResult.IsSuccess(), LogFileSandbox, Log, "Deleted named sandbox '%ls' from command line", *Name)
46   Вызывает UE_CLOGF(!DeleteResult.IsSuccess(), LogFileSandbox, Error, "Failed to delete named sandbox '%ls from command line'", *Name)
```

<a id="sym-158068"></a>

## UE::FileSandboxCore::CommandDetail::HandleDeleteSandboxByPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.cpp, строка 50 · function

```
void UE::FileSandboxCore::CommandDetail::HandleDeleteSandboxByPath()
```

AST · строки 50–63

```
52 Объявляет — FString Path;
53 Если (FParse::Value(FCommandLine::Get(), DeleteSandboxByPath, Path))
55   Объявляет — ISandboxManager& SandboxManager = IFileSandboxCoreModule::Get().GetSandboxManager();
56   Объявляет — const FDeleteSandboxResult DeleteResult = SandboxManager.DeleteSandbox( FDeleteSandboxByDirectoryArgs(Path) );
60   Вызывает UE_CLOGF(DeleteResult.IsSuccess(), LogFileSandbox, Log, "Deleted sandbox by path '%ls' from command line", *Path)
61   Вызывает UE_CLOGF(!DeleteResult.IsSuccess(), LogFileSandbox, Error, "Failed sandbox by path '%ls from command line'", *Path)
```

<a id="sym-158069"></a>

## UE::FileSandboxCore::CommandDetail::HandleStartWithSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.cpp, строка 65 · function

```
void UE::FileSandboxCore::CommandDetail::HandleStartWithSandbox()
```

AST · строки 65–93

```
67 Объявляет — FString Name;
68 Если (!FParse::Value(FCommandLine::Get(), StartWithSandbox, Name))
70   Завершает вызов без значения
73 Если (Name.IsEmpty())
75   Вызывает UE_LOGF(LogFileSandbox, Error, "Cannot start sandbox  from command line because no name was specified")
76   Завершает вызов без значения
79 Объявляет — FString Description = TEXT("Command Line Sandbox");
80 Вызывает FParse::Value(FCommandLine::Get(), SandboxDescription, Description)
82 Объявляет — FString BaseDirectory = GetBaseSandboxDirectory();
83 Вызывает FParse::Value(FCommandLine::Get(), SandboxBaseDirectory, BaseDirectory)
85 Объявляет — FNewSandboxArgs Args(Name, Description);
86 Записывает в Args.SandboxBasePath значение BaseDirectory
87 Вызывает Args.MetaData.Tags.Add(Tag_CommandLineSandbox)
88 Объявляет — ISandboxManager& SandboxManager = IFileSandboxCoreModule::Get().GetSandboxManager();
89 Объявляет — const FNewSandboxResult Result = SandboxManager.CreateNewSandbox(Args);
91 Вызывает UE_CLOGF(Result.HasValue(), LogFileSandbox, Log, "Started sandbox '%ls' from command line", *Name)
92 Вызывает UE_CLOGF(Result.HasError(), LogFileSandbox, Error, "Failed to start sandbox '%ls' from command line'", *Name)
```

<a id="sym-158070"></a>

## UE::FileSandboxCore::RegisterStartupCommandLineDelegate

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.cpp, строка 96 · function

```
void UE::FileSandboxCore::RegisterStartupCommandLineDelegate()
```

AST · строки 96–102

```
98 Если (!IsRunningCommandlet())
100   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddStatic(&ParseStartupCommandLine)
```

<a id="sym-158071"></a>

## UE::FileSandboxCore::ParseStartupCommandLine

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.cpp, строка 104 · function

```
void UE::FileSandboxCore::ParseStartupCommandLine()
```

AST · строки 104–109

```
106 Вызывает CommandDetail::HandleDeleteNamedSandbox()
107 Вызывает CommandDetail::HandleDeleteSandboxByPath()
108 Вызывает CommandDetail::HandleStartWithSandbox()
```

<a id="sym-158072"></a>

## UE::FileSandboxCore::ParseDefaultSandboxDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.cpp, строка 111 · function

```
FString UE::FileSandboxCore::ParseDefaultSandboxDirectory()
```

AST · строки 111–118

```
113 Объявляет — FString CommandLineDirectory;
114 Объявляет — const bool bHasOverride = FParse::Value(FCommandLine::Get(), CommandDetail::DefaultSandboxDirectory, CommandLineDirectory);
115 Возвращает bHasOverride && FPaths::ValidatePath(CommandLineDirectory) ? CommandLineDirectory : FString()
```

<a id="sym-158073"></a>

## UE::FileSandboxCore::RegisterStartupCommandLineDelegate

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.h, строка 10 · prototype

```
void UE::FileSandboxCore::RegisterStartupCommandLineDelegate()
```

[Разбор связанной реализации](symbols-0159.md#sym-158070)

Комментарий исходника

```
Parses the command line once engine start up is done; this is only done if command line arguments should be parsed, i.e. not running commandlet.
```

<a id="sym-158074"></a>

## UE::FileSandboxCore::ParseStartupCommandLine

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.h, строка 13 · prototype

```
void UE::FileSandboxCore::ParseStartupCommandLine()
```

[Разбор связанной реализации](symbols-0159.md#sym-158071)

Комментарий исходника

```
Parses command line commands that are intended for engine startup.
```

<a id="sym-158075"></a>

## UE::FileSandboxCore::ParseDefaultSandboxDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/CommandLineUtils.h, строка 16 · prototype

```
FString UE::FileSandboxCore::ParseDefaultSandboxDirectory()
```

[Разбор связанной реализации](symbols-0159.md#sym-158072)

Комментарий исходника

```
@return The default sandbox directory set via command line, or empty no (valid) directory is set.
```

<a id="sym-158076"></a>

## UE::FileSandboxCore::ToDirectoryWatcherAction

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/FileChange/EFileChangeAction.h, строка 21 · prototype

```
FFileChangeData::EFileChangeAction UE::FileSandboxCore::ToDirectoryWatcherAction(EFileChangeAction InAction)
```

[Разбор связанной реализации](symbols-0159.md#sym-158077)

Комментарий исходника

```
@return Converts the change action to the equivalent IDirectoryWatcher type.
```

<a id="sym-158077"></a>

## UE::FileSandboxCore::ToDirectoryWatcherAction

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/FileChange/EFileChangeAction.h, строка 28 · function

```
FFileChangeData::EFileChangeAction UE::FileSandboxCore::ToDirectoryWatcherAction(EFileChangeAction InAction)
```

AST · строки 28–37

```
30 Выбор ветви — switch (InAction)
32   Ветка EFileChangeAction::Added
32     Возвращает FFileChangeData::FCA_Added
33   Ветка EFileChangeAction::Modified
33     Возвращает FFileChangeData::FCA_Modified
34   Ветка EFileChangeAction::Removed
34     Возвращает FFileChangeData::FCA_Removed
35   Ветка default
35     Вызывает checkNoEntry()
35     Возвращает FFileChangeData::FCA_Unknown
```

<a id="sym-158078"></a>

## UE::FileSandboxCore::FFileChange::FFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/FileChange/FileChange.h, строка 17 · function

```
UE::FileSandboxCore::FFileChange::FFileChange(const FString & InFilename,EFileChangeAction InAction)
```

AST · строки 17–22

```
18 Инициализирует — : Filename(InFilename) , Action(InAction)
21 Вызывает FPaths::MakeStandardFilename(Filename)
```

<a id="sym-158079"></a>

## UE::FileSandboxCore::FFileChange::ToDirectoryWatcherChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/FileChange/FileChange.h, строка 26 · function

```
FFileChangeData UE::FileSandboxCore::FFileChange::ToDirectoryWatcherChange() const
```

AST · строки 26–29

```
28 Возвращает FFileChangeData(Filename, ToDirectoryWatcherAction(Action))
```

<a id="sym-158080"></a>

## UE::FileSandboxCore::MountPointDetail::FindMountPointByName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 14 · function

```
const FFileSandboxCore_MountPoint * UE::FileSandboxCore::MountPointDetail::FindMountPointByName(TConstArrayView<FFileSandboxCore_MountPoint> InMountPoints,const FString & InMountName)
```

AST · строки 14–24

```
19 Возвращает InMountPoints.FindByPredicate( [&InMountName](const FFileSandboxCore_MountPoint& InMountPoint) { return InMountPoint.MountName == InMountName; })
```

<a id="sym-158081"></a>

## UE::FileSandboxCore::MountPointDetail::FindMountPointByName::__anon33a773570102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 21 · function

```
UE::FileSandboxCore::MountPointDetail::FindMountPointByName::__anon33a773570102(const FFileSandboxCore_MountPoint& InMountPoint)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&InMountName]
22 Возвращает InMountPoint.MountName == InMountName
```

<a id="sym-158082"></a>

## UE::FileSandboxCore::MigrateMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 27 · function

```
TOptional<FString> UE::FileSandboxCore::MigrateMountPoint(const FString & InPath,TConstArrayView<FFileSandboxCore_MountPoint> InManifestMountPoints,TConstArrayView<FFileSandboxCore_MountPoint> InCurrentMountPoints)
```

AST · строки 27–63

```
38 Объявляет — const FFileSandboxCore_MountPoint* BestMatch = nullptr;
39 Объявляет — FStringView BestRelativePath;
40 Перебор — for (const FFileSandboxCore_MountPoint& ManifestMount : InManifestMountPoints)
42   Объявляет — FStringView RelativePath;
43   Если (FPathViews::TryMakeChildPathRelativeTo(InPath, ManifestMount.RootPath, RelativePath) && (!BestMatch || ManifestMount.RootPath.Len() > BestMatch->RootPath.Len()))
46     Записывает в BestMatch значение &ManifestMount
47     Записывает в BestRelativePath значение RelativePath
51 Если (!BestMatch)
53   Возвращает {}
56 Объявляет — const FFileSandboxCore_MountPoint* CurrentMount = MountPointDetail::FindMountPointByName(InCurrentMountPoints, BestMatch->MountName);
57 Если (!CurrentMount)
59   Возвращает {}
62 Возвращает FPaths::Combine(CurrentMount->RootPath, BestRelativePath)
```

<a id="sym-158083"></a>

## UE::FileSandboxCore::MigrateMountPoints

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 65 · function

```
void UE::FileSandboxCore::MigrateMountPoints(TArrayView<FFileSandboxCore_MountPoint> InManifestMountPoints,TConstArrayView<FFileSandboxCore_MountPoint> InCurrentMountPoints)
```

AST · строки 65–82

```
70 Перебор — for (FFileSandboxCore_MountPoint& ManifestMount : InManifestMountPoints)
72   Объявляет — TOptional<FString> MigratedRootPath = MigrateMountPoint( ManifestMount.RootPath, InManifestMountPoints, InCurrentMountPoints );
77   Если (MigratedRootPath.IsSet())
79     Записывает в ManifestMount.RootPath значение MoveTemp(*MigratedRootPath)
```

<a id="sym-158084"></a>

## UE::FileSandboxCore::MigrateManifestFilePaths

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 84 · function

```
void UE::FileSandboxCore::MigrateManifestFilePaths(FFileSandboxCore_ManifestData & InManifest)
```

AST · строки 84–137

```
88 Объявляет — const TArray<FFileSandboxCore_MountPoint> OriginalManifestMountPoints = InManifest.MountPoints.MountPoints;
90 Объявляет — FFileSandboxCore_MountPointsInfo CurrentMountPoints;
91 Вызывает CurrentMountPoints.Initialize()
93 Объявляет — const auto MigrateOrKeep = [&OriginalManifestMountPoints, &CurrentMountPoints](const FString& InPath) -> FString { TOptional<FString> Migrated = MigrateMountPoint(InPath, OriginalManifestMountPoints, CurrentMountPoints.MountPoints); return Migrated.IsSet() ? MoveTemp(*Migrated) : InPath; };
100 Объявляет — const TArray<FString> OldFiles = InManifest.ModifiedFiles.GetFiles();
101 Вызывает InManifest.ModifiedFiles.Empty()
102 Перебор — for (const FString& OldPath : OldFiles)
104   Вызывает InManifest.ModifiedFiles.Add(MigrateOrKeep(OldPath))
109 Объявляет — const TArray<FString> OldFiles = InManifest.AddedFiles.GetFiles();
110 Вызывает InManifest.AddedFiles.Empty()
111 Перебор — for (const FString& OldPath : OldFiles)
113   Вызывает InManifest.AddedFiles.Add(MigrateOrKeep(OldPath))
118 Объявляет — const bool bTimestampsValid = InManifest.DeletedFiles.AreTimestampsValid();
119 Объявляет — const TArray<FString> OldFiles = InManifest.DeletedFiles.GetFiles();
120 Объявляет — const TArray<FDateTime> OldTimestamps = InManifest.DeletedFiles.GetTimestamps();
121 Вызывает InManifest.DeletedFiles.Empty()
122 Цикл — for (int32 Index = 0; Index < OldFiles.Num(); ++Index)
124   Объявляет — const FString NewPath = MigrateOrKeep(OldFiles[Index]);
125   Если (bTimestampsValid)
127     Вызывает InManifest.DeletedFiles.Add(NewPath, OldTimestamps[Index])
129   Иначе
131     Вызывает InManifest.DeletedFiles.Add(NewPath)
136 Вызывает MigrateMountPoints(InManifest.MountPoints.MountPoints, CurrentMountPoints.MountPoints)
```

<a id="sym-158085"></a>

## UE::FileSandboxCore::MigrateManifestFilePaths::__anon33a773570202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 94 · function

```
FString UE::FileSandboxCore::MigrateManifestFilePaths::__anon33a773570202(const FString& InPath)
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [&OriginalManifestMountPoints, &CurrentMountPoints]
95 Объявляет — TOptional<FString> Migrated = MigrateMountPoint(InPath, OriginalManifestMountPoints, CurrentMountPoints.MountPoints);
96 Возвращает Migrated.IsSet() ? MoveTemp(*Migrated) : InPath
```

<a id="sym-158086"></a>

## UE::FileSandboxCore::TrimToReferencedMountPoints

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 139 · function

```
void UE::FileSandboxCore::TrimToReferencedMountPoints(FFileSandboxCore_ManifestData & InManifest)
```

AST · строки 139–162

```
141 Объявляет — const auto IsReferencedBy = [](const FFileSandboxCore_MountPoint& InMountPoint, TConstArrayView<FString> InFiles) { for (const FString& File : InFiles) { if (FPathViews::IsParentPathOf(InMountPoint.RootPath, File)) { return true; } } return false; };
153 Вызывает InManifest.MountPoints.MountPoints.RemoveAll( [&InManifest, &IsReferencedBy](const FFileSandboxCore_MountPoint& InMountPoint) { const bool bReferenced = IsReferencedBy(InMountPoint, InManifest.AddedFiles.GetFiles()) || IsReferencedBy(InMountPoint, InManifest.ModifiedFiles.GetFiles()) || IsReferencedBy(InMountPoint, InManifest.DeletedFiles.GetFiles()); return !bReferenced; })
```

<a id="sym-158087"></a>

## UE::FileSandboxCore::TrimToReferencedMountPoints::__anon33a773570302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 142 · function

```
UE::FileSandboxCore::TrimToReferencedMountPoints::__anon33a773570302(const FFileSandboxCore_MountPoint& InMountPoint, TConstArrayView<FString> InFiles)
```

Лямбда AST · строки 142–151

```
141 Захват лямбды — []
143 Перебор — for (const FString& File : InFiles)
145   Если (FPathViews::IsParentPathOf(InMountPoint.RootPath, File))
147     Возвращает true
150 Возвращает false
```

<a id="sym-158088"></a>

## UE::FileSandboxCore::TrimToReferencedMountPoints::__anon33a773570402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.cpp, строка 155 · function

```
UE::FileSandboxCore::TrimToReferencedMountPoints::__anon33a773570402(const FFileSandboxCore_MountPoint& InMountPoint)
```

Лямбда AST · строки 155–161

```
154 Захват лямбды — [&InManifest, &IsReferencedBy]
156 Объявляет — const bool bReferenced = IsReferencedBy(InMountPoint, InManifest.AddedFiles.GetFiles()) || IsReferencedBy(InMountPoint, InManifest.ModifiedFiles.GetFiles()) || IsReferencedBy(InMountPoint, InManifest.DeletedFiles.GetFiles());
160 Возвращает !bReferenced
```

<a id="sym-158089"></a>

## UE::FileSandboxCore::MigrateMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.h, строка 20 · prototype

```
TOptional<FString> UE::FileSandboxCore::MigrateMountPoint(const FString & InPath,TConstArrayView<FFileSandboxCore_MountPoint> InManifestMountPoints,TConstArrayView<FFileSandboxCore_MountPoint> InCurrentMountPoints)
```

[Разбор связанной реализации](symbols-0159.md#sym-158082)

Комментарий исходника

```
Matches a path with any of InManifestMountPoints and tries to migrate it based off of InCurrentMountPoints.
@param InPath Path that was in the manifest
@param InManifestMountPoints The mount points when the path was saved
@param InCurrentMountPoints The current mount points
@return The migrated file path, or unset if no mount point could be matched.
```

<a id="sym-158090"></a>

## UE::FileSandboxCore::MigrateMountPoints

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.h, строка 39 · prototype

```
void UE::FileSandboxCore::MigrateMountPoints(TArrayView<FFileSandboxCore_MountPoint> InManifestMountPoints,TConstArrayView<FFileSandboxCore_MountPoint> InCurrentMountPoints)
```

[Разбор связанной реализации](symbols-0159.md#sym-158083)

Комментарий исходника

```
Updates FFileSandboxCore_MountPoint::RootPath from the current version.

For example, if
- InManifestMountPoints contains MountName = "/Game/" and RootPath = "C:/MyProject/Content"
- InCurrentMountPoints contains MountName = "/Game/" and RootPath = C:/NewLocation/MyProject/Content
Then the final RootPath for MountName = "/Game/" is "C:/NewLocation/MyProject/Content".

Unmatched mount points are left as they were.

@param InManifestMountPoints The mount points to migrate
@param InCurrentMountPoints The current mount points
```

<a id="sym-158091"></a>

## UE::FileSandboxCore::MigrateManifestFilePaths

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.h, строка 55 · prototype

```
void UE::FileSandboxCore::MigrateManifestFilePaths(FFileSandboxCore_ManifestData & InManifest)
```

[Разбор связанной реализации](symbols-0159.md#sym-158084)

Комментарий исходника

```
Tries to migrate file paths based off of mount points.

This is relevant for sandboxes that have been imported or if the user has moved the uproject location since the sandbox was created.
Old file paths will be matched to the mount points that existed when the manifest was saved.

For example, if
- "C:/MyProject/Content/MyBlueprint.uasset" is in the removed files
- the uproject has since moved to "D:/NewProjectLocation"
Then the removed file will be migrated to "D:/NewProjectLocation/Game/MyBlueprint.uasset"
```

<a id="sym-158092"></a>

## UE::FileSandboxCore::TrimToReferencedMountPoints

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/MountPointUtils.h, строка 67 · prototype

```
void UE::FileSandboxCore::TrimToReferencedMountPoints(FFileSandboxCore_ManifestData & InManifest)
```

[Разбор связанной реализации](symbols-0159.md#sym-158086)

Комментарий исходника

```
Removes all mount points that are not being referenced by added, edited, or deleted files.

For example, if
- MountsPoints contains 
- MountName = "/Game/" and RootPath = "C:/MyProject/Content"
- MountName = "/MyPlugin/" and RootPath = "C:/MyProject/Plugins/MyPlugin/Content"
- Removed files contains "C:/MyProject/Content/MyBlueprint.uasset"
then the mount point with MountName = "/MyPlugin/" will be removed from the manifest.
```

<a id="sym-158093"></a>

## UE::FileSandboxCore::GetCurrentWorld

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 23 · function

```
UWorld * UE::FileSandboxCore::GetCurrentWorld()
```

AST с фрагментами · строки 23–38

```
25 Объявляет — UWorld* CurrentWorld = nullptr;
26 Ветка препроцессора — #if WITH_EDITOR
27   Если (GIsEditor)
29     Записывает в CurrentWorld значение GEditor->GetEditorWorldContext().World()
31   Фрагмент с неоднозначным синтаксисом — else
33 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
35   Записывает в CurrentWorld значение GameEngine->GetGameWorld()
37 Возвращает CurrentWorld
```

<a id="sym-158094"></a>

## UE::FileSandboxCore::ShouldReloadPersistentLevel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 40 · function

```
bool UE::FileSandboxCore::ShouldReloadPersistentLevel(UPackage * PackageToReload)
```

AST · строки 40–56

```
42 Объявляет — UWorld* CurrentWorld = GetCurrentWorld();
43 Если (CurrentWorld)
45   Объявляет — const TArray<ULevel*> Levels = CurrentWorld->GetLevels();
46   Перебор — for (ULevel* Level : Levels)
48     Если (Level->GetPackage() == PackageToReload)
50       Возвращает true
55 Возвращает false
```

<a id="sym-158095"></a>

## UE::FileSandboxCore::PurgePackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 58 · function

```
void UE::FileSandboxCore::PurgePackages(const TConstArrayView<FName> & InPackageNames)
```

AST · строки 58–151

```
60 Если (InPackageNames.Num() == 0)
62   Завершает вызов без значения
65 Ветка препроцессора — #if WITH_EDITOR
66   Объявляет — TArray<UObject*> ObjectsToPurge;
67   Объявляет — auto CollectObjectToPurge = [&ObjectsToPurge](UObject* InObject) { ObjectsToPurge.Add(InObject); };
73   Объявляет — bool bEditedMapPurged = false;
74   Объявляет — UWorld* CurrentWorld = GetCurrentWorld();
75   Объявляет — UPackage* EditedMapPackage = CurrentWorld ? CurrentWorld->GetOutermost(): nullptr;
78   Перебор — for (const FName& PackageName : InPackageNames)
80     Объявляет — UPackage* ExistingPackage = FindPackage(nullptr, *PackageName.ToString());
81     Если (ExistingPackage)
84       Вызывает ExistingPackage->SetDirtyFlag(false)
86       Вызывает CollectObjectToPurge(ExistingPackage)
87       Вызывает ForEachObjectWithPackage(ExistingPackage, [&CollectObjectToPurge](UObject* InObject) { CollectObjectToPurge(InObject); return true; })
93       Обновляет bEditedMapPurged операцией |= с EditedMapPackage == ExistingPackage
100   Перебор — for (UObject* Object : ObjectsToPurge)
102     Если (Object->IsAsset() && GIsEditor)
104       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(Object)
105       Вызывает GEditor->GetSelectedObjects()->Deselect(Object)
110   Вызывает FEditorDelegates::OnAssetsPreDelete.Broadcast(ObjectsToPurge)
113   Перебор — for (UObject* Object : ObjectsToPurge)
115     Если (Object->IsRooted())
117       Вызывает Object->RemoveFromRoot()
119     Вызывает Object->ClearFlags(RF_Public | RF_Standalone)
131   Если (bEditedMapPurged)
134     Объявляет — FString StartupMapPackage = GetDefault<UGameMapsSettings>()->EditorStartupMap.GetLongPackageName();
135     Если (FPackageName::DoesPackageExist(StartupMapPackage))
137       Вызывает UEditorLoadingAndSavingUtils::NewMapFromTemplate(StartupMapPackage, /*bSaveExistingMap*/false)
139     Иначе
141       Вызывает UEditorLoadingAndSavingUtils::NewBlankMap(/*bSaveExistingMap*/false)
145   Иначе
145     Если (ObjectsToPurge.Num() > 0)
147       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-158096"></a>

## UE::FileSandboxCore::PurgePackages::__anondd1b61750102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 68 · function

```
UE::FileSandboxCore::PurgePackages::__anondd1b61750102(UObject* InObject)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [&ObjectsToPurge]
69 Вызывает ObjectsToPurge.Add(InObject)
```

<a id="sym-158097"></a>

## UE::FileSandboxCore::PurgePackages::__anondd1b61750202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 88 · function

```
UE::FileSandboxCore::PurgePackages::__anondd1b61750202(UObject* InObject)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [&CollectObjectToPurge]
89 Вызывает CollectObjectToPurge(InObject)
90 Возвращает true
```

<a id="sym-158098"></a>

## UE::FileSandboxCore::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 153 · function

```
bool UE::FileSandboxCore::HotReloadPackages(const TConstArrayView<FName> & InPackageNames)
```

AST · строки 153–185

```
155 Если (InPackageNames.Num() == 0)
157   Возвращает true
160 Ветка препроцессора — #if WITH_EDITOR
162   Вызывает FlushAsyncLoading()
164   Объявляет — bool bRunGC = false;
165   Перебор — for (const FName& PackageName : InPackageNames)
167     Обновляет bRunGC операцией |= с FLinkerLoad::RemoveKnownMissingPackage(PackageName)
169   Если (bRunGC)
171     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
176   Объявляет — TArray<UPackage*> ExistingPackages;
177   Вызывает Algo::Transform(InPackageNames, ExistingPackages, [](FName PackageName) { return FindPackage(nullptr, *PackageName.ToString()); })
181   Возвращает HotReloadPackages(ExistingPackages)
182   Ветка препроцессора — #else
183     Возвращает true
```

<a id="sym-158099"></a>

## UE::FileSandboxCore::HotReloadPackages::__anondd1b61750302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 178 · function

```
UE::FileSandboxCore::HotReloadPackages::__anondd1b61750302(FName PackageName)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Возвращает FindPackage(nullptr, *PackageName.ToString())
```

<a id="sym-158100"></a>

## UE::FileSandboxCore::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 187 · function

```
bool UE::FileSandboxCore::HotReloadPackages(const TConstArrayView<UPackage * > & InPackages)
```

AST · строки 187–238

```
189 Ветка препроцессора — #if WITH_EDITOR
190   Объявляет — bool bAddPersistentLevel = false;
192   Объявляет — TArray<UPackage*> FilteredPackages;
193   Перебор — for (UPackage* Package : InPackages)
195     Если (Package)
197       Если (Package->HasAnyPackageFlags(PKG_NewlyCreated))
199         Вызывает Package->ClearPackageFlags(PKG_NewlyCreated)
201       Если (Package->ContainsMap())
203         Записывает в bAddPersistentLevel значение ShouldReloadPersistentLevel(Package)
206       Если (!Package->ContainsMap() || Package->IsDirty())
208         Вызывает FilteredPackages.Add(Package)
213   Объявляет — UWorld* CurrentWorld = GetCurrentWorld();
214   Если (CurrentWorld && bAddPersistentLevel)
216     Объявляет — ULevel* PersistentLevel = CurrentWorld->PersistentLevel;
217     Если (PersistentLevel && !FilteredPackages.Contains(PersistentLevel->GetPackage()))
219       Вызывает FilteredPackages.Add(PersistentLevel->GetPackage())
223   Если (FilteredPackages.Num() > 0)
225     Вызывает FlushRenderingCommands()
227     Объявляет — FText ErrorMessage;
228     Вызывает UPackageTools::ReloadPackages(FilteredPackages, ErrorMessage, UPackageTools::EReloadPackagesInteractionMode::AssumePositive)
230     Если (!ErrorMessage.IsEmpty())
232       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
233       Возвращает false
237 Возвращает true
```

<a id="sym-158101"></a>

## UE::FileSandboxCore::GetDirtyPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 240 · function

```
TArray<UPackage * > UE::FileSandboxCore::GetDirtyPackages()
```

AST · строки 240–248

```
242 Объявляет — TArray<UPackage*> DirtyPackages;
243 Ветка препроцессора — #if WITH_EDITOR
244   Вызывает UEditorLoadingAndSavingUtils::GetDirtyMapPackages(DirtyPackages)
245   Вызывает UEditorLoadingAndSavingUtils::GetDirtyContentPackages(DirtyPackages)
247 Возвращает DirtyPackages
```

<a id="sym-158102"></a>

## UE::FileSandboxCore::AppendExternalPersistentLevelForReload

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/PackageSandboxUtils.cpp, строка 250 · function

```
void UE::FileSandboxCore::AppendExternalPersistentLevelForReload(TArray<FName> & InOutPackagesPendingHotReload,TConstArrayView<FName> InPackagesPendingPurge)
```

AST · строки 250–274

```
254 Ветка препроцессора — #if WITH_EDITOR
255   Объявляет — UWorld* CurrentWorld = GetCurrentWorld();
256   Если (!CurrentWorld)
258     Завершает вызов без значения
261   Объявляет — ULevel* PersistentLevel = CurrentWorld->PersistentLevel;
262   Если (!PersistentLevel || !PersistentLevel->IsUsingExternalObjects())
264     Завершает вызов без значения
267   Объявляет — const FName PackageName = PersistentLevel->GetPackage()->GetFName();
268   Если (!InPackagesPendingPurge.Contains(PackageName) && !InOutPackagesPendingHotReload.Contains(PackageName))
271     Вызывает InOutPackagesPendingHotReload.Add(PackageName)
```

<a id="sym-158103"></a>

## UE::FileSandboxCore::GetMaximumSandboxNameLength

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 50 · function

```
int32 UE::FileSandboxCore::GetMaximumSandboxNameLength()
```

AST · строки 50–54

```
52 Объявляет — const int32 Value = CVarMaximumSandboxNameLength.GetValueOnAnyThread();
53 Возвращает FMath::Clamp(Value, MinSandboxNameLength, MaxSandboxNameLength)
```

<a id="sym-158104"></a>

## UE::FileSandboxCore::GetBaseSandboxDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 56 · function

```
FString UE::FileSandboxCore::GetBaseSandboxDirectory()
```

AST · строки 56–62

```
58 Объявляет — const FString CommandLineOverride = ParseDefaultSandboxDirectory();
59 Возвращает CommandLineOverride.IsEmpty() ? FPaths::ProjectIntermediateDir() / TEXT("Sandboxes") : CommandLineOverride
```

<a id="sym-158105"></a>

## UE::FileSandboxCore::ValidateManifestContent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 64 · function

```
bool UE::FileSandboxCore::ValidateManifestContent(const FString & InFileContent)
```

AST · строки 64–67

```
66 Возвращает LoadManifestFromContent(InFileContent).IsSet()
```

<a id="sym-158106"></a>

## UE::FileSandboxCore::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 69 · function

```
void UE::FileSandboxCore::ForEachSandbox(TFunctionRef<FProcessSandboxDirectorySignature> InProcessSandbox,const FString & InBaseDirectory)
```

AST · строки 69–84

```
74 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
75 Вызывает PlatformFile.IterateDirectory(*InBaseDirectory, [&InProcessSandbox](const TCHAR* FilenameOrDirectory, const bool bIsDirectory) { if (!bIsDirectory || !IsRootSandboxDirectory(FilenameOrDirectory)) { return true; } return InProcessSandbox(FilenameOrDirectory) == EBreakBehavior::Continue; })
```

<a id="sym-158107"></a>

## UE::FileSandboxCore::ForEachSandbox::__anon6ee4651e0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 76 · function

```
UE::FileSandboxCore::ForEachSandbox::__anon6ee4651e0102(const TCHAR* FilenameOrDirectory, const bool bIsDirectory)
```

Лямбда AST · строки 76–83

```
75 Захват лямбды — [&InProcessSandbox]
77 Если (!bIsDirectory || !IsRootSandboxDirectory(FilenameOrDirectory))
79   Возвращает true
82 Возвращает InProcessSandbox(FilenameOrDirectory) == EBreakBehavior::Continue
```

<a id="sym-158108"></a>

## UE::FileSandboxCore::IsRootSandboxDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 86 · function

```
bool UE::FileSandboxCore::IsRootSandboxDirectory(const FString & InRootDirectory)
```

AST · строки 86–92

```
88 Объявляет — const bool bDirectoryExists = FPaths::DirectoryExists(InRootDirectory);
89 Объявляет — const bool bHasManifest = FPaths::FileExists(InRootDirectory / GetManifestFileName());
90 Объявляет — const bool bHasMetadata = FPaths::FileExists(InRootDirectory / GetMetadataFileName());
91 Возвращает bDirectoryExists && bHasManifest && bHasMetadata
```

<a id="sym-158109"></a>

## UE::FileSandboxCore::SaveMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 94 · function

```
bool UE::FileSandboxCore::SaveMetaData(const FFileSandboxCore_SandboxMetaData & NewMetaData,const FString & InSandboxDirectory)
```

AST · строки 94–108

```
98 Объявляет — FString JSONPayload;
99 Вызывает FJsonObjectConverter::UStructToJsonObjectString( NewMetaData, JSONPayload, 0, 0 )
104 Объявляет — const FString AbsFileName = InSandboxDirectory / GetMetadataFileName();
105 Объявляет — const bool bSuccess = FFileHelper::SaveStringToFile(JSONPayload, *AbsFileName);
106 Вызывает UE_CLOGF(!bSuccess, LogFileSandbox, Error, "Failed to write sandbox metadata file %ls", *AbsFileName)
107 Возвращает bSuccess
```

<a id="sym-158110"></a>

## UE::FileSandboxCore::LoadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 110 · function

```
TOptional<FFileSandboxCore_SandboxMetaData> UE::FileSandboxCore::LoadMetaData(const FString & InSandboxDirectory)
```

AST · строки 110–121

```
112 Объявляет — FString JSONPayload;
113 Объявляет — const FString AbsFileName = InSandboxDirectory / GetMetadataFileName();
114 Если (FFileHelper::LoadFileToString(JSONPayload, *AbsFileName))
116   Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> Result = LoadMetaDataFromFileContent(JSONPayload);
117   Вызывает UE_CLOGF(!Result.IsSet(), LogFileSandbox, Error, "Failed to parse sandbox metadata file %ls", *AbsFileName)
118   Возвращает Result
120 Возвращает {}
```

<a id="sym-158111"></a>

## UE::FileSandboxCore::LoadMetaDataFromFileContent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 123 · function

```
TOptional<FFileSandboxCore_SandboxMetaData> UE::FileSandboxCore::LoadMetaDataFromFileContent(const FString & InFileContent)
```

AST · строки 123–129

```
125 Объявляет — FFileSandboxCore_SandboxMetaData ManifestPlatformFileState;
126 Объявляет — const FString& JSONPayload = InFileContent;
127 Объявляет — const bool bParsed = FJsonObjectConverter::JsonObjectStringToUStruct(JSONPayload, &ManifestPlatformFileState, 0, 0);
128 Возвращает bParsed ? ManifestPlatformFileState : TOptional<FFileSandboxCore_SandboxMetaData>{}
```

<a id="sym-158112"></a>

## UE::FileSandboxCore::RenameSandboxWithDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 131 · function

```
bool UE::FileSandboxCore::RenameSandboxWithDirectory(const FString & InNewName,const FString & InOldName,const FString & InBaseDirectory,const FFileSandboxCore_SandboxMetaData * InNewMetaData)
```

AST · строки 131–156

```
135 Если (CanRenameSandboxWithDirectory(InNewName, InOldName, InBaseDirectory) != ESandboxRenameSuitability::Allowed)
137   Возвращает false
140 Объявляет — const FString OldSandboxDir = InBaseDirectory / InOldName;
141 Объявляет — TOptional<FFileSandboxCore_SandboxMetaData> NewMetaData = InNewMetaData ? TOptional(*InNewMetaData) : LoadMetaData(*OldSandboxDir);
143 Если (!NewMetaData)
145   Возвращает false
148 Записывает в NewMetaData->Name значение InNewName
149 Если (!SaveMetaData(*NewMetaData, OldSandboxDir))
151   Возвращает false
154 Объявляет — const FString NewDir = InBaseDirectory / InNewName;
155 Возвращает IFileManager::Get().Move(*NewDir, *OldSandboxDir)
```

<a id="sym-158113"></a>

## UE::FileSandboxCore::CanRenameSandboxWithDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 158 · function

```
ESandboxRenameSuitability UE::FileSandboxCore::CanRenameSandboxWithDirectory(const FString & InNewName,const FString & InOldName,const FString & InBaseDirectory)
```

AST · строки 158–190

```
160 Если (InNewName.IsEmpty())
162   Возвращает ESandboxRenameSuitability::EmptyName
165 Если (InNewName == InOldName)
167   Возвращает ESandboxRenameSuitability::NameIsSame
170 Объявляет — const FString OldDir = InBaseDirectory / InOldName;
171 Объявляет — const bool bSandboxExists = IsRootSandboxDirectory(*OldDir);
172 Если (!bSandboxExists)
174   Возвращает ESandboxRenameSuitability::SandboxDoesNotExist
177 Если (!IsAllowedToRenameSandbox(OldDir))
179   Возвращает ESandboxRenameSuitability::ActiveSandbox
182 Объявляет — const FString NewDirectory = InBaseDirectory / InNewName;
183 Объявляет — const bool bNewDirectoryIsAvailable = FPaths::ValidatePath(NewDirectory) && !FPaths::DirectoryExists(NewDirectory);
184 Если (!bNewDirectoryIsAvailable)
186   Возвращает ESandboxRenameSuitability::InvalidDirectory
189 Возвращает ESandboxRenameSuitability::Allowed
```

<a id="sym-158114"></a>

## UE::FileSandboxCore::IsAllowedToRenameSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 192 · function

```
bool UE::FileSandboxCore::IsAllowedToRenameSandbox(const FString & InSandboxDirectory)
```

AST · строки 192–198

```
195 Объявляет — ISandboxInstance* ActiveSandbox = IFileSandboxCoreModule::Get().GetSandboxManager().GetActiveSandboxInstance();
196 Объявляет — const bool bIsNotActiveSandbox = !ActiveSandbox || !FPaths::IsSamePath(InSandboxDirectory, ActiveSandbox->GetRootDirectory());
197 Возвращает bIsNotActiveSandbox
```

<a id="sym-158115"></a>

## UE::FileSandboxCore::GetLastModified

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 200 · function

```
FDateTime UE::FileSandboxCore::GetLastModified(const FString & InSandboxDirectory)
```

AST · строки 200–205

```
202 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
203 Объявляет — const FString ManifestFile = FPaths::Combine(InSandboxDirectory, GetManifestFileName());
204 Возвращает PlatformFile.GetTimeStampLocal(*ManifestFile)
```

<a id="sym-158116"></a>

## UE::FileSandboxCore::LoadVersionInfo

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 207 · function

```
FFileSandboxCore_VersionInfo UE::FileSandboxCore::LoadVersionInfo(const FString & InSandboxDirectory)
```

AST · строки 207–211

```
209 Объявляет — const TOptional<FFileSandboxCore_ManifestData> Manifest = LoadManifest(InSandboxDirectory);
210 Возвращает Manifest ? Manifest->VersionInfo : FFileSandboxCore_VersionInfo()
```

<a id="sym-158117"></a>

## UE::FileSandboxCore::FindSandboxByName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 213 · function

```
TOptional<FString> UE::FileSandboxCore::FindSandboxByName(const FString & InSandboxName,const FString & InBaseDirectory)
```

AST · строки 213–255

```
218 Объявляет — TOptional<FString> Result;
221 Вызывает ForEachSandbox([&InSandboxName, &Result](const FString& InPath) { if (FPaths::GetPathLeaf(InPath) != InSandboxName) { return EBreakBehavior::Continue; } const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InPath); if (MetaData && MetaData->Name == InSandboxName) { Result = InPath; } return EBreakBehavior::Break; }, InBaseDirectory)
237 Если (Result)
239   Возвращает Result
243 Вызывает ForEachSandbox([&InSandboxName, &Result](const FString& InPath) { const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InPath); if (MetaData && MetaData->Name == InSandboxName) { Result = InPath; return EBreakBehavior::Break; } return EBreakBehavior::Continue; }, InBaseDirectory)
254 Возвращает Result
```

<a id="sym-158118"></a>

## UE::FileSandboxCore::FindSandboxByName::__anon6ee4651e0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 222 · function

```
UE::FileSandboxCore::FindSandboxByName::__anon6ee4651e0202(const FString& InPath)
```

Лямбда AST · строки 222–235

```
221 Захват лямбды — [&InSandboxName, &Result]
223 Если (FPaths::GetPathLeaf(InPath) != InSandboxName)
225   Возвращает EBreakBehavior::Continue
228 Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InPath);
229 Если (MetaData && MetaData->Name == InSandboxName)
231   Записывает в Result значение InPath
234 Возвращает EBreakBehavior::Break
```

<a id="sym-158119"></a>

## UE::FileSandboxCore::FindSandboxByName::__anon6ee4651e0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 244 · function

```
UE::FileSandboxCore::FindSandboxByName::__anon6ee4651e0302(const FString& InPath)
```

Лямбда AST · строки 244–252

```
243 Захват лямбды — [&InSandboxName, &Result]
245 Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InPath);
246 Если (MetaData && MetaData->Name == InSandboxName)
248   Записывает в Result значение InPath
249   Возвращает EBreakBehavior::Break
251 Возвращает EBreakBehavior::Continue
```

<a id="sym-158120"></a>

## UE::FileSandboxCore::DetermineDirectorySuitability

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 257 · function

```
EDirectorySuitability UE::FileSandboxCore::DetermineDirectorySuitability(const FString & InSandboxName,const FString & InBaseDirectory,FText * OutReason)
```

AST · строки 257–291

```
259 Если (InSandboxName.IsEmpty())
261   Возвращает EDirectorySuitability::EmptyName
265 Объявляет — const int32 MaxLength = GetMaximumSandboxNameLength();
266 Если (InSandboxName.Len() > MaxLength)
268   Возвращает EDirectorySuitability::NameTooLong
271 Объявляет — const FString NewDirectory = FPaths::Combine(InBaseDirectory, InSandboxName);
272 Если (!FPaths::ValidatePath(NewDirectory))
274   Возвращает EDirectorySuitability::InvalidPath
277 Если (FindSandboxByName(InSandboxName, InBaseDirectory))
279   Возвращает EDirectorySuitability::DuplicateName
283 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
284 Объявляет — const bool bDirectoryAlreadyExists = PlatformFile.DirectoryExists(*NewDirectory);
285 Если (bDirectoryAlreadyExists)
287   Возвращает EDirectorySuitability::DirectoryAlreadyExists
290 Возвращает EDirectorySuitability::Suitable
```

<a id="sym-158121"></a>

## UE::FileSandboxCore::FormatDirectorySuitabilityAsReason

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 293 · function

```
FText UE::FileSandboxCore::FormatDirectorySuitabilityAsReason(EDirectorySuitability Suitability,const FString & InSandboxName,const FString & InBaseDirectory)
```

AST · строки 293–322

```
295 Выбор ветви — switch (Suitability)
297   Ветка EDirectorySuitability::Suitable
297     Возвращает LOCTEXT("Suitability.Suitable", "Suitable")
298   Ветка EDirectorySuitability::EmptyName
298     Возвращает LOCTEXT("Suitability.EmptyName", "Sandbox name cannot be empty")
299   Ветка EDirectorySuitability::NameTooLong
300     Возвращает FText::Format( LOCTEXT("Suitability.NameTooLong", "Sandbox name is too long ({0} characters). Maximum length is {1} characters."), FText::AsNumber(InSandboxName.Len()), FText::AsNumber(GetMaximumSandboxNameLength()) )
305   Ветка EDirectorySuitability::DuplicateName
306     Возвращает FText::Format(LOCTEXT("Suitability.DuplicateName", "Sandbox name {0} already exists"), FText::FromString(InSandboxName))
308   Ветка EDirectorySuitability::InvalidPath
309     Возвращает FText::Format( LOCTEXT("Suitability.InvalidPath", "Directory {0} is malformed"), FText::FromString(FPaths::Combine(InBaseDirectory, InSandboxName)) )
314   Ветка EDirectorySuitability::DirectoryAlreadyExists
315     Возвращает FText::Format( LOCTEXT("Suitability.DirectoryAlreadyExists", "Directory {0} already exists"), FText::FromString(FPaths::Combine(InBaseDirectory, InSandboxName)) )
320   Ветка default
320     Вызывает checkNoEntry()
320     Возвращает FText::GetEmpty()
```

<a id="sym-158122"></a>

## UE::FileSandboxCore::GetSandboxPathFor

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 324 · function

```
TOptional<FString> UE::FileSandboxCore::GetSandboxPathFor(const FString & InSandboxDirectory,const FString & InNonSandboxPath)
```

AST · строки 324–353

```
326 Если (!IsRootSandboxDirectory(InSandboxDirectory))
328   Возвращает {}
334 Объявляет — const FString SandboxContentDirectory = GetSandboxMountPointRoot(InSandboxDirectory);
336 Объявляет — TOptional<FString> Result;
337 Вызывает EnumerateMountPoints([&SandboxContentDirectory, &InNonSandboxPath, &Result](const FString& InAssetPath, const FString& InFilesystemPath) { const FSandboxedPlatformFilePath MountPointPath = FSandboxedPlatformFilePath::CreateMountPoint( *SandboxContentDirectory, InAssetPath, InFilesystemPath ); const TOptional<FSandboxedPlatformFilePath> Path = MakeSandboxedFilePathIfInMountPoint(InNonSandboxPath, MountPointPath); if (Path && !Path->GetSandboxPath().IsEmpty()) { Result = Path->GetSandboxPath(); return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
352 Возвращает Result
```

<a id="sym-158123"></a>

## UE::FileSandboxCore::GetSandboxPathFor::__anon6ee4651e0402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 338 · function

```
UE::FileSandboxCore::GetSandboxPathFor::__anon6ee4651e0402(const FString& InAssetPath, const FString& InFilesystemPath)
```

Лямбда AST · строки 338–350

```
337 Захват лямбды — [&SandboxContentDirectory, &InNonSandboxPath, &Result]
339 Объявляет — const FSandboxedPlatformFilePath MountPointPath = FSandboxedPlatformFilePath::CreateMountPoint( *SandboxContentDirectory, InAssetPath, InFilesystemPath );
342 Объявляет — const TOptional<FSandboxedPlatformFilePath> Path = MakeSandboxedFilePathIfInMountPoint(InNonSandboxPath, MountPointPath);
343 Если (Path && !Path->GetSandboxPath().IsEmpty())
345   Записывает в Result значение Path->GetSandboxPath()
346   Возвращает EBreakBehavior::Break
349 Возвращает EBreakBehavior::Continue
```

<a id="sym-158124"></a>

## UE::FileSandboxCore::GetSandboxName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxDirectoryUtils.cpp, строка 355 · function

```
TOptional<FString> UE::FileSandboxCore::GetSandboxName(const FString & InSandboxDirectory)
```

AST · строки 355–365

```
357 Если (!IsRootSandboxDirectory(InSandboxDirectory))
359   Возвращает {}
363 Объявляет — const FString& PathLeaf = FPaths::GetPathLeaf(InSandboxDirectory);
364 Возвращает ensure(!PathLeaf.IsEmpty()) ? PathLeaf : TOptional<FString>()
```

<a id="sym-158125"></a>

## UE::FileSandboxCore::SaveManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 19 · function

```
bool UE::FileSandboxCore::SaveManifest(const FFileSandboxCore_ManifestData & InData,const FString & InRootDirectory)
```

AST · строки 19–27

```
21 Объявляет — FString JSONPayload;
22 Вызывает FJsonObjectConverter::UStructToJsonObjectString(InData, JSONPayload, 0, 0)
23 Объявляет — const FString AbsFileName = InRootDirectory / GetManifestFileName();
24 Объявляет — const bool bSuccess = FFileHelper::SaveStringToFile(JSONPayload, *AbsFileName);
25 Вызывает UE_CLOGF(!bSuccess, LogFileSandbox, Error, "Failed to write sandbox manifest file %ls", *InRootDirectory)
26 Возвращает bSuccess
```

<a id="sym-158126"></a>

## UE::FileSandboxCore::LoadManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 29 · function

```
TOptional<FFileSandboxCore_ManifestData> UE::FileSandboxCore::LoadManifest(const FString & InRootDirectory,bool bLogErrorIfNotExist)
```

AST · строки 29–44

```
31 Объявляет — FFileSandboxCore_ManifestData ManifestPlatformFileState;
32 Объявляет — FString JSONPayload;
34 Объявляет — const FString AbsFileName = InRootDirectory / GetManifestFileName();
35 Если (FFileHelper::LoadFileToString(JSONPayload, *AbsFileName))
37   Объявляет — const TOptional<FFileSandboxCore_ManifestData> Result = LoadManifestFromContent(JSONPayload);
38   Вызывает UE_CLOGF(!Result.IsSet(), LogFileSandbox, Error, "Failed to parse sandbox manifest file %ls", *InRootDirectory)
39   Возвращает Result
42 Вызывает UE_CLOGF(bLogErrorIfNotExist, LogFileSandbox, Error, "Failed to load sandbox manifest file %ls", *InRootDirectory)
43 Возвращает {}
```

<a id="sym-158127"></a>

## UE::FileSandboxCore::LoadManifestFromContent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 46 · function

```
TOptional<FFileSandboxCore_ManifestData> UE::FileSandboxCore::LoadManifestFromContent(const FString & InFileContent)
```

AST · строки 46–52

```
48 Объявляет — FFileSandboxCore_ManifestData ManifestPlatformFileState;
49 Объявляет — const FString& JSONPayload = InFileContent;
50 Объявляет — const bool bSuccess = FJsonObjectConverter::JsonObjectStringToUStruct(JSONPayload, &ManifestPlatformFileState, 0, 0);
51 Возвращает bSuccess ? ManifestPlatformFileState : TOptional<FFileSandboxCore_ManifestData>{}
```

<a id="sym-158128"></a>

## UE::FileSandboxCore::GetManifestFileName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 54 · function

```
FString UE::FileSandboxCore::GetManifestFileName()
```

Возвращает результат TEXT с аргументами "manifest.json". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT("manifest.json")
```

<a id="sym-158129"></a>

## UE::FileSandboxCore::GetMetadataFileName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 59 · function

```
FString UE::FileSandboxCore::GetMetadataFileName()
```

Возвращает результат TEXT с аргументами "metadata.json". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("metadata.json")
```

<a id="sym-158130"></a>

## UE::FileSandboxCore::GetSandboxMountPointRoot

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 64 · function

```
FString UE::FileSandboxCore::GetSandboxMountPointRoot(const FString & InSandboxRootPath)
```

AST · строки 64–67

```
66 Возвращает InSandboxRootPath / TEXT("Sandbox")
```

<a id="sym-158131"></a>

## UE::FileSandboxCore::EnumerateMountPoints

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 69 · function

```
void UE::FileSandboxCore::EnumerateMountPoints(TFunctionRef<EBreakBehavior (const FString & InAssetPath,const FString & InFilesystemPath)> InProcess)
```

AST · строки 69–81

```
71 Объявляет — TArray<FString> RootPaths;
72 Вызывает FPackageName::QueryRootContentPaths(RootPaths)
73 Перебор — for (const FString& AssetPath : RootPaths)
75   Объявляет — const FString FilesystemPath = FPackageName::LongPackageNameToFilename(AssetPath);
76   Если (InProcess(AssetPath, FilesystemPath) == EBreakBehavior::Break)
78     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-158132"></a>

## UE::FileSandboxCore::GetSandboxTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 83 · function

```
TOptional<FDateTime> UE::FileSandboxCore::GetSandboxTimestamp(const FString & InNonSandboxPath,const FString & InRootSandboxPath,const FFileSandboxCore_ManifestData & InManifest)
```

AST · строки 83–116

```
88 Объявляет — const TArray<FString>& RemovedFiles = InManifest.DeletedFiles.GetFiles();
89 Объявляет — const int32 RemovedIndex = InManifest.DeletedFiles.GetFiles().IndexOfByPredicate([&InNonSandboxPath](const FString& RemovedFilePath) { return FPaths::IsSamePath(InNonSandboxPath, RemovedFilePath); });
93 Если (RemovedFiles.IsValidIndex(RemovedIndex))
96   Объявляет — const TArray<FDateTime>& Timestamps = InManifest.DeletedFiles.GetTimestamps();
97   Возвращает Timestamps.IsValidIndex(RemovedIndex) ? Timestamps[RemovedIndex] : FDateTime::MinValue()
100 Объявляет — FDateTime EditOrAddTime = FDateTime::MinValue();
101 Объявляет — const auto ProcessMountPoint = [&InRootSandboxPath, &InNonSandboxPath, &EditOrAddTime](const FString& InAssetPath, const FString& InFilesystemPath) { const FSandboxedPlatformFilePath MountPoint = FSandboxedPlatformFilePath::CreateMountPoint( GetSandboxMountPointRoot(InRootSandboxPath), InAssetPath, InFilesystemPath ); const TOptional<FSandboxedPlatformFilePath> FilePath = MakeSandboxedFilePathIfInMountPoint(InNonSandboxPath, MountPoint); if (FilePath && ensure(FilePath->HasSandboxPath())) { EditOrAddTime = IFileManager::Get().GetTimeStamp(*FilePath->GetSandboxPath()); return EBreakBehavior::Break; } return EBreakBehavior::Continue; };
114 Вызывает EnumerateMountPoints(ProcessMountPoint)
115 Возвращает EditOrAddTime
```

<a id="sym-158133"></a>

## UE::FileSandboxCore::GetSandboxTimestamp::__anone5e481690102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 90 · function

```
UE::FileSandboxCore::GetSandboxTimestamp::__anone5e481690102(const FString& RemovedFilePath)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&InNonSandboxPath]
91 Возвращает FPaths::IsSamePath(InNonSandboxPath, RemovedFilePath)
```

<a id="sym-158134"></a>

## UE::FileSandboxCore::GetSandboxTimestamp::__anone5e481690202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.cpp, строка 102 · function

```
UE::FileSandboxCore::GetSandboxTimestamp::__anone5e481690202(const FString& InAssetPath, const FString& InFilesystemPath)
```

Лямбда AST · строки 102–113

```
101 Захват лямбды — [&InRootSandboxPath, &InNonSandboxPath, &EditOrAddTime]
103 Объявляет — const FSandboxedPlatformFilePath MountPoint = FSandboxedPlatformFilePath::CreateMountPoint( GetSandboxMountPointRoot(InRootSandboxPath), InAssetPath, InFilesystemPath );
106 Объявляет — const TOptional<FSandboxedPlatformFilePath> FilePath = MakeSandboxedFilePathIfInMountPoint(InNonSandboxPath, MountPoint);
107 Если (FilePath && ensure(FilePath->HasSandboxPath()))
109   Записывает в EditOrAddTime значение IFileManager::Get().GetTimeStamp(*FilePath->GetSandboxPath())
110   Возвращает EBreakBehavior::Break
112 Возвращает EBreakBehavior::Continue
```

<a id="sym-158135"></a>

## UE::FileSandboxCore::SaveManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 18 · prototype

```
bool UE::FileSandboxCore::SaveManifest(const FFileSandboxCore_ManifestData & InData,const FString & InRootDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158125)

Комментарий исходника

```
Saves the manifest file.
```

<a id="sym-158136"></a>

## UE::FileSandboxCore::LoadManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 20 · prototype

```
TOptional<FFileSandboxCore_ManifestData> UE::FileSandboxCore::LoadManifest(const FString & InRootDirectory,bool bLogErrorIfNotExist=true)
```

[Разбор связанной реализации](symbols-0159.md#sym-158126)

Комментарий исходника

```
Loads the manifest file.
```

<a id="sym-158137"></a>

## UE::FileSandboxCore::LoadManifestFromContent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 22 · prototype

```
TOptional<FFileSandboxCore_ManifestData> UE::FileSandboxCore::LoadManifestFromContent(const FString & InFileContent)
```

[Разбор связанной реализации](symbols-0159.md#sym-158127)

Комментарий исходника

```
Loads the manifest if you already have the file content.
```

<a id="sym-158138"></a>

## UE::FileSandboxCore::LoadMetaDataFromFileContent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 25 · prototype

```
TOptional<FFileSandboxCore_SandboxMetaData> UE::FileSandboxCore::LoadMetaDataFromFileContent(const FString & InFileContent)
```

[Разбор связанной реализации](symbols-0159.md#sym-158111)

Комментарий исходника

```
Reads metadata about a sandbox if you already have the content of the file.
```

<a id="sym-158139"></a>

## UE::FileSandboxCore::GetManifestFileName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 28 · prototype

```
FString UE::FileSandboxCore::GetManifestFileName()
```

[Разбор связанной реализации](symbols-0159.md#sym-158128)

Комментарий исходника

```
@return The name to give the manifest file.
```

<a id="sym-158140"></a>

## UE::FileSandboxCore::GetMetadataFileName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 30 · prototype

```
FString UE::FileSandboxCore::GetMetadataFileName()
```

[Разбор связанной реализации](symbols-0159.md#sym-158129)

Комментарий исходника

```
@return The name to give the metadata file.
```

<a id="sym-158141"></a>

## UE::FileSandboxCore::GetSandboxMountPointRoot

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 33 · prototype

```
FString UE::FileSandboxCore::GetSandboxMountPointRoot(const FString & InSandboxRootPath)
```

[Разбор связанной реализации](symbols-0159.md#sym-158130)

Комментарий исходника

```
@return Path to directory in the sandbox file structure where mount points are stored, i.e. "MySandbox/Sandbox"
```

<a id="sym-158142"></a>

## UE::FileSandboxCore::EnumerateMountPoints

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 36 · prototype

```
void UE::FileSandboxCore::EnumerateMountPoints(TFunctionRef<EBreakBehavior (const FString & InAssetPath,const FString & InFilesystemPath)> InProcess)
```

[Разбор связанной реализации](symbols-0159.md#sym-158131)

Комментарий исходника

```
Enumerates all mount points in the engine.
```

<a id="sym-158143"></a>

## UE::FileSandboxCore::GetSandboxTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/SandboxFileUtils.h, строка 39 · prototype

```
TOptional<FDateTime> UE::FileSandboxCore::GetSandboxTimestamp(const FString & InNonSandboxPath,const FString & InRootSandboxPath,const FFileSandboxCore_ManifestData & InManifest)
```

[Разбор связанной реализации](symbols-0159.md#sym-158132)

Комментарий исходника

```
@return Timestamp in local time when InNonSandboxPath was edited, added, or removed by the sandbox.
```

<a id="sym-158144"></a>

## UE::FileSandboxCore::GetDirectoryWatcherModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.cpp, строка 13 · function

```
FDirectoryWatcherModule & UE::FileSandboxCore::GetDirectoryWatcherModule()
```

Границы Ctags · строки 13–17

```
15 Объявляет — const FName DirectoryWatcherModuleName = TEXT("DirectoryWatcher");
16 Возвращает FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(DirectoryWatcherModuleName)
```

<a id="sym-158145"></a>

## UE::FileSandboxCore::GetDirectoryWatcherModuleIfLoaded

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.cpp, строка 19 · function

```
FDirectoryWatcherModule * UE::FileSandboxCore::GetDirectoryWatcherModuleIfLoaded()
```

AST · строки 19–27

```
21 Объявляет — const FName DirectoryWatcherModuleName = TEXT("DirectoryWatcher");
22 Если (FModuleManager::Get().IsModuleLoaded(DirectoryWatcherModuleName))
24   Возвращает &FModuleManager::GetModuleChecked<FDirectoryWatcherModule>(DirectoryWatcherModuleName)
26 Возвращает nullptr
```

<a id="sym-158146"></a>

## UE::FileSandboxCore::GetDirectoryWatcher

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.cpp, строка 29 · function

```
IDirectoryWatcher * UE::FileSandboxCore::GetDirectoryWatcher()
```

AST · строки 29–33

```
31 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = GetDirectoryWatcherModule();
32 Возвращает DirectoryWatcherModule.Get()
```

<a id="sym-158147"></a>

## UE::FileSandboxCore::GetDirectoryWatcherIfLoaded

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.cpp, строка 35 · function

```
IDirectoryWatcher * UE::FileSandboxCore::GetDirectoryWatcherIfLoaded()
```

AST · строки 35–42

```
37 Если (FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded())
39   Возвращает DirectoryWatcherModule->Get()
41 Возвращает nullptr
```

<a id="sym-158148"></a>

## UE::FileSandboxCore::GetDirectoryWatcherModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.h, строка 12 · prototype

```
FDirectoryWatcherModule & UE::FileSandboxCore::GetDirectoryWatcherModule()
```

[Разбор связанной реализации](symbols-0159.md#sym-158144)

<a id="sym-158149"></a>

## UE::FileSandboxCore::GetDirectoryWatcherModuleIfLoaded

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.h, строка 13 · prototype

```
FDirectoryWatcherModule * UE::FileSandboxCore::GetDirectoryWatcherModuleIfLoaded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158145)

<a id="sym-158150"></a>

## UE::FileSandboxCore::GetDirectoryWatcher

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.h, строка 14 · prototype

```
IDirectoryWatcher * UE::FileSandboxCore::GetDirectoryWatcher()
```

[Разбор связанной реализации](symbols-0159.md#sym-158146)

<a id="sym-158151"></a>

## UE::FileSandboxCore::GetDirectoryWatcherIfLoaded

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/DirectoryWatcherUtils.h, строка 15 · prototype

```
IDirectoryWatcher * UE::FileSandboxCore::GetDirectoryWatcherIfLoaded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158147)

<a id="sym-158152"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.cpp, строка 12 · function

```
UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory(FString InDirectory,FDelegateHandle InHandle)
```

AST · строки 12–15

```
13 Инициализирует — : WatchedDirectory(InDirectory) , Handle(InHandle)
15 Пустое тело функции.
```

<a id="sym-158153"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.cpp, строка 17 · function

```
UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory(FScopedWatchedDirectory && Old)
```

AST · строки 17–21

```
18 Инициализирует — : FScopedWatchedDirectory(MoveTemp(Old.WatchedDirectory), Old.Handle)
20 Вызывает Old.Handle.Reset()
```

<a id="sym-158154"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::~FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.cpp, строка 23 · function

```
UE::FileSandboxCore::FScopedWatchedDirectory::~FScopedWatchedDirectory()
```

AST · строки 23–34

```
25 Если (!Handle.IsValid() || WatchedDirectory.IsEmpty())
27   Завершает вызов без значения
30 Если (IDirectoryWatcher* Watcher = GetDirectoryWatcherIfLoaded())
32   Вызывает Watcher->UnregisterDirectoryChangedCallback_Handle(WatchedDirectory, Handle)
```

<a id="sym-158155"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.h, строка 18 · prototype

```
UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158156"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.h, строка 19 · prototype

```
UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory(FString InDirectory,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0159.md#sym-158152)

<a id="sym-158157"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.h, строка 20 · prototype

```
UE::FileSandboxCore::FScopedWatchedDirectory::FScopedWatchedDirectory(FScopedWatchedDirectory && Old)
```

[Разбор связанной реализации](symbols-0159.md#sym-158153)

<a id="sym-158158"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::~FScopedWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.h, строка 21 · prototype

```
UE::FileSandboxCore::FScopedWatchedDirectory::~FScopedWatchedDirectory()
```

[Разбор связанной реализации](symbols-0159.md#sym-158154)

<a id="sym-158159"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::GetWatchedDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.h, строка 23 · function

```
const FString & UE::FileSandboxCore::FScopedWatchedDirectory::GetWatchedDirectory() const
```

Границы Ctags · строки 23–23

```
23 Возвращает WatchedDirectory
```

<a id="sym-158160"></a>

## UE::FileSandboxCore::FScopedWatchedDirectory::IsValid

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/Watcher/ScopedWatchedDirectory.h, строка 24 · function

```
bool UE::FileSandboxCore::FScopedWatchedDirectory::IsValid() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Handle.IsValid()
```

<a id="sym-158161"></a>

## UE::FileSandboxCore::ZipUtils::ZipDetail::ToLocalTime

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 30 · function

```
FDateTime UE::FileSandboxCore::ZipUtils::ZipDetail::ToLocalTime(const FDateTime & UtcTime)
```

AST · строки 30–36

```
32 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
33 Объявляет — const FDateTime Now = FDateTime::Now();
34 Объявляет — const FTimespan TimeZoneOffset = Now - UtcNow;
35 Возвращает UtcTime + TimeZoneOffset
```

<a id="sym-158162"></a>

## UE::FileSandboxCore::ZipUtils::ZipDetail::WriteToZip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 38 · function

```
bool UE::FileSandboxCore::ZipUtils::ZipDetail::WriteToZip(const FString & InSandboxRoot,IFileHandle & InZipFile,TConstArrayView<FString> InFilesToCompress)
```

AST с фрагментами · строки 38–75

```
40 Объявляет — IFileManager& FileManager = IFileManager::Get();
42 Объявляет — FZipArchiveWriter ZipArchiveWriter(&InZipFile, EZipArchiveOptions::RemoveDuplicate | EZipArchiveOptions::Deflate);
44 Перебор — for (const FString& FileToCompress : InFilesToCompress)
46   Объявляет — const TUniquePtr<FArchive> Reader = TUniquePtr<FArchive>(FileManager.CreateFileReader(*FileToCompress));
47   Если (!Reader)
49     Вызывает UE_LOGF(LogFileSandbox, Error, "Failed to open %ls for reading", *FileToCompress)
50     Возвращает false
53   Объявляет — const int64 Size = Reader->TotalSize();
54   Объявляет — TArray64<uint8> RawData;
55   Вызывает RawData.SetNumUninitialized(Size)
56   Вызывает Reader->Serialize(RawData.GetData(), Size)
57   Вызывает Reader->Close()
61   Объявляет — FString RelativeToRoot = FileToCompress;
62   Вызывает FPaths::MakePathRelativeTo(RelativeToRoot, *InSandboxRoot)
66   Объявляет — FDateTime Timestamp = ToLocalTime(FileManager.GetTimeStamp(*FileToCompress));
67   Объявляет — const bool bHasTimestamp = Timestamp != FDateTime::MinValue();
68   Объявляет — const FDateTime TimestampToSet = bHasTimestamp ? Timestamp : FDateTime::Now();
71   Вызывает ZipArchiveWriter.AddFile(RelativeToRoot, RawData, TimestampToSet)
74 Возвращает true
```

<a id="sym-158163"></a>

## UE::FileSandboxCore::ZipUtils::ExportSandboxToZip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 78 · function

```
bool UE::FileSandboxCore::ZipUtils::ExportSandboxToZip(const FString & InSandboxRoot,const FString & InOutputZipPath)
```

AST с фрагментами · строки 78–120

```
80 Если (!ensure(FileSandboxCore::IsRootSandboxDirectory(InSandboxRoot)))
82   Возвращает false
85 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
88 Объявляет — TArray<FString> FilesToCompress;
89 Вызывает PlatformFile.FindFilesRecursively(FilesToCompress, *InSandboxRoot, TEXT(""))
90 Если (FilesToCompress.IsEmpty())
92   Возвращает false
96 Объявляет — const FString CleansedOutput = FPaths::SetExtension(InOutputZipPath, TEXT("zip"));
99 Объявляет — const bool bZipExisted = PlatformFile.FileExists(*CleansedOutput);
100 Объявляет — IFileHandle* ZipFile = PlatformFile.OpenWrite(*CleansedOutput);
101 Если (!ZipFile)
103   Возвращает false
107 Если (!ZipDetail::WriteToZip(InSandboxRoot, *ZipFile, FilesToCompress))
112   Вызывает UE_CLOGF(bZipExisted, LogFileSandbox, Warning, "Failed to export sandbox. The Zip %ls already existed before. Clearing invalid data.", *CleansedOutput )
115   Вызывает PlatformFile.DeleteFile(*CleansedOutput)
116   Возвращает false
119 Возвращает true
```

<a id="sym-158164"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::GetFirstDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 128 · function

```
TOptional<FString> UE::FileSandboxCore::ZipUtils::ImportDetail::GetFirstDirectory(const FString & InPath)
```

AST · строки 128–146

```
130 Объявляет — FString Normalized = InPath;
131 Вызывает FPaths::NormalizeFilename(Normalized)
134 Если (Normalized.StartsWith(TEXT("/")))
136   Записывает в Normalized значение Normalized.RightChop(1)
139 Объявляет — int32 SlashIndex;
140 Если (Normalized.FindChar(TEXT('/'), SlashIndex))
142   Возвращает Normalized.Left(SlashIndex)
145 Возвращает Normalized
```

<a id="sym-158165"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::RemoveFirstDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 149 · function

```
TOptional<FString> UE::FileSandboxCore::ZipUtils::ImportDetail::RemoveFirstDirectory(const FString & InPath)
```

AST · строки 149–171

```
151 Объявляет — FString Normalized = InPath;
152 Вызывает FPaths::NormalizeFilename(Normalized)
155 Если (Normalized.StartsWith(TEXT("/")))
157   Записывает в Normalized значение Normalized.RightChop(1)
160 Объявляет — int32 SlashIndex;
161 Если (Normalized.FindChar(TEXT('/'), SlashIndex))
166   Возвращает Normalized.Right(Normalized.Len() - SlashIndex - 1)
170 Возвращает {}
```

<a id="sym-158166"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::GetDirectorySharedByAllFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 173 · function

```
TOptional<FString> UE::FileSandboxCore::ZipUtils::ImportDetail::GetDirectorySharedByAllFiles(const TArray<FString> & InAllFiles)
```

AST · строки 173–187

```
175 Объявляет — const TOptional<FString> SandboxName = InAllFiles.IsEmpty() ? TOptional<FString>() : ImportDetail::GetFirstDirectory(InAllFiles[0]);
176 Если (!SandboxName)
178   Возвращает SandboxName
181 Объявляет — const bool bAllFilesInSameDirectory = Algo::AllOf(InAllFiles, [&SandboxName](const FString& InFile) { const TOptional<FString> FileFirstDirectory = ImportDetail::GetFirstDirectory(InFile); return FileFirstDirectory && *FileFirstDirectory == *SandboxName; });
186 Возвращает bAllFilesInSameDirectory ? SandboxName : TOptional<FString>()
```

<a id="sym-158167"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::GetDirectorySharedByAllFiles::__anon251b36f20102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 182 · function

```
UE::FileSandboxCore::ZipUtils::ImportDetail::GetDirectorySharedByAllFiles::__anon251b36f20102(const FString& InFile)
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [&SandboxName]
183 Объявляет — const TOptional<FString> FileFirstDirectory = ImportDetail::GetFirstDirectory(InFile);
184 Возвращает FileFirstDirectory && *FileFirstDirectory == *SandboxName
```

<a id="sym-158168"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::CanParseRequiredFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 189 · function

```
bool UE::FileSandboxCore::ZipUtils::ImportDetail::CanParseRequiredFiles(const FString & InSandboxName,FImportInspectionResult & InOutResult)
```

AST · строки 189–212

```
191 Объявляет — FZipArchiveReader& FileReader = *InOutResult.Reader;
193 Объявляет — const FString ManifestFilePath = FPaths::Combine(*InSandboxName, FileSandboxCore::GetManifestFileName());
194 Объявляет — const FString MetadataFilePath = FPaths::Combine(*InSandboxName, FileSandboxCore::GetMetadataFileName());
196 Объявляет — TArray<uint8>& ManifestContentBytes = InOutResult.ManifestBytes;
197 Объявляет — TArray<uint8>& MetadataContentBytes = InOutResult.MetadataBytes;
198 Объявляет — const bool bHasManifest = FileReader.TryReadFile(ManifestFilePath, ManifestContentBytes);
199 Объявляет — const bool bHasMetadata = FileReader.TryReadFile(MetadataFilePath, MetadataContentBytes);
200 Если (!bHasManifest || !bHasMetadata)
202   Возвращает false
205 Объявляет — FString ManifestContent, MetadataContent;
206 Вызывает FFileHelper::BufferToString(ManifestContent, ManifestContentBytes.GetData(), ManifestContentBytes.Num())
207 Вызывает FFileHelper::BufferToString(MetadataContent, MetadataContentBytes.GetData(), MetadataContentBytes.Num())
209 Записывает в InOutResult.MetaData значение LoadMetaDataFromFileContent(MetadataContent)
210 Объявляет — const bool bCanParseRequiredFiles = InOutResult.MetaData.IsSet() && LoadManifestFromContent(ManifestContent).IsSet();
211 Возвращает bCanParseRequiredFiles
```

<a id="sym-158169"></a>

## UE::FileSandboxCore::ZipUtils::FImportInspectionResult::FImportInspectionResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 215 · function

```
UE::FileSandboxCore::ZipUtils::FImportInspectionResult::FImportInspectionResult(TUniquePtr<FZipArchiveReader> InReader)
```

AST · строки 215–218

```
216 Инициализирует — : Reader(MoveTemp(InReader)) , AllFileNames(Reader->GetFileNames())
218 Пустое тело функции.
```

<a id="sym-158170"></a>

## UE::FileSandboxCore::ZipUtils::InspectFileForImport

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 220 · function

```
TOptional<FImportInspectionResult> UE::FileSandboxCore::ZipUtils::InspectFileForImport(const FString & InPathToZip)
```

AST · строки 220–241

```
222 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
223 Объявляет — IFileHandle* ZipFile = PlatformFile.OpenRead(*InPathToZip);
224 Если (!ZipFile)
226   Возвращает {}
229 Объявляет — FImportInspectionResult Result(MakeUnique<FZipArchiveReader>(ZipFile));
230 Записывает в Result.AllFileNames значение Result.Reader->GetFileNames()
232 Объявляет — const TOptional<FString> SandboxName = ImportDetail::GetDirectorySharedByAllFiles(Result.AllFileNames);
233 Если (!SandboxName || !ImportDetail::CanParseRequiredFiles(*SandboxName, Result))
235   Возвращает Result
239 Записывает в Result.SandboxName значение *SandboxName
240 Возвращает Result
```

<a id="sym-158171"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::ImportZippedFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 246 · function

```
bool UE::FileSandboxCore::ZipUtils::ImportDetail::ImportZippedFile(const TArray<uint8> & InFileContent,const FString & InTargetFile,const TOptional<FDateTime> & InTimestamp)
```

AST · строки 246–273

```
248 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
249 Объявляет — const FString Directory = FPaths::GetPath(InTargetFile);
250 Если (!PlatformFile.CreateDirectoryTree(*Directory))
252   Возвращает false
255 Объявляет — IFileManager& FileManager = IFileManager::Get();
256 Объявляет — const TUniquePtr<FArchive> Archive(FileManager.CreateFileWriter(*InTargetFile, 0));
257 Если (!Archive)
259   Возвращает false
262 Вызывает Archive->Serialize(const_cast<uint8*>(InFileContent.GetData()), InFileContent.Num())
263 Вызывает Archive->Close()
264 Объявляет — const bool bIsSuccess = !Archive->IsError() && !Archive->IsCriticalError();
267 Если (bIsSuccess && InTimestamp)
269   Вызывает FileManager.SetTimeStamp(*InTargetFile, *InTimestamp)
272 Возвращает bIsSuccess
```

<a id="sym-158172"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::DeleteFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 275 · function

```
void UE::FileSandboxCore::ZipUtils::ImportDetail::DeleteFiles(const TArray<FString> & InFiles)
```

AST · строки 275–282

```
277 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
278 Перебор — for (const FString& File : InFiles)
280   Вызывает PlatformFile.DeleteFile(*File)
```

<a id="sym-158173"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::NotifyDirectoryWatcher

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 284 · function

```
void UE::FileSandboxCore::ZipUtils::ImportDetail::NotifyDirectoryWatcher(const TArray<FString> & InFiles)
```

AST · строки 284–301

```
286 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
288   Объявляет — FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded();
289   Если (!DirectoryWatcherModule)
291     Завершает вызов без значения
294   Объявляет — TArray<FFileChangeData> FileChanges;
295   Вызывает Algo::Transform(InFiles, FileChanges, [](const FString& InFile) { return FFileChangeData(InFile, FFileChangeData::FCA_Added); })
299   Вызывает DirectoryWatcherModule->RegisterExternalChanges(FileChanges)
```

<a id="sym-158174"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::NotifyDirectoryWatcher::__anon251b36f20202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 296 · function

```
UE::FileSandboxCore::ZipUtils::ImportDetail::NotifyDirectoryWatcher::__anon251b36f20202(const FString& InFile)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — []
297 Возвращает FFileChangeData(InFile, FFileChangeData::FCA_Added)
```

<a id="sym-158175"></a>

## UE::FileSandboxCore::ZipUtils::ImportDetail::ImportFromZip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 304 · function

```
requires std::is_invocable_r_v<const TArray<uint8> *,TGetCachedFileContent,const FString &> bool UE::FileSandboxCore::ZipUtils::ImportDetail::ImportFromZip(const FZipArchiveReader & InReader,const TArray<FString> & InFilesInZipArchive,const FString & InSandboxTargetRoot,TGetCachedFileContent && InGetCachedFileContent)
```

AST · строки 304–373

```
310 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
311 Вызывает PlatformFile.DeleteDirectoryRecursively(*InSandboxTargetRoot)
314 Объявляет — TArray<FString> FilesImportedSoFar;
315 Объявляет — TArray<uint8> FileContent;
316 Объявляет — bool bFreeOfErrors = true;
317 Цикл — for (int32 Index = 0; Index < InFilesInZipArchive.Num() && bFreeOfErrors; ++Index)
319   Объявляет — const FString& ZippedFile = InFilesInZipArchive[Index];
322   Объявляет — const TOptional<FString> PathInSandbox = RemoveFirstDirectory(ZippedFile);
323   Если (!ensure(PathInSandbox))
325     Записывает в bFreeOfErrors значение false
326     Выходит из ближайшего цикла или switch — break;
330   Объявляет — const FString Destination = FPaths::Combine(InSandboxTargetRoot, *PathInSandbox);
333   Если (!ensure(FPaths::IsUnderDirectory(Destination, InSandboxTargetRoot)))
335     Записывает в bFreeOfErrors значение false
336     Выходит из ближайшего цикла или switch — break;
340   Если (const TArray<uint8>* CachedContent = InGetCachedFileContent(ZippedFile))
342     Объявляет — const TOptional<FDateTime> NoTimestamp;
343     Обновляет bFreeOfErrors операцией &= с ImportZippedFile(*CachedContent, Destination, NoTimestamp)
344     Вызывает FilesImportedSoFar.Add(Destination)
345     Переходит к следующей итерации — continue;
348   Вызывает FileContent.Empty(FileContent.Num())
349   Объявляет — FileUtilities::FZipFileMetaData Metadata;
350   Если (InReader.TryReadFile(ZippedFile, FileContent, nullptr, &Metadata))
352     Обновляет bFreeOfErrors операцией &= с ImportZippedFile(FileContent, Destination, Metadata.Timestamp)
353     Вызывает FilesImportedSoFar.Add(Destination)
355   Иначе
357     Записывает в bFreeOfErrors значение false
362 Если (bFreeOfErrors)
365   Вызывает NotifyDirectoryWatcher(FilesImportedSoFar)
367 Иначе
369   Вызывает DeleteFiles(FilesImportedSoFar)
372 Возвращает bFreeOfErrors
```

<a id="sym-158176"></a>

## UE::FileSandboxCore::ZipUtils::ImportSandboxFromZip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 376 · function

```
bool UE::FileSandboxCore::ZipUtils::ImportSandboxFromZip(const FImportInspectionResult & InInspection,const FString & InSandboxTargetRoot)
```

AST · строки 376–411

```
378 Объявляет — const FString ManifestFilePath = FPaths::Combine(InInspection.SandboxName, FileSandboxCore::GetManifestFileName());
379 Объявляет — const FString MetadataFilePath = FPaths::Combine(InInspection.SandboxName, FileSandboxCore::GetMetadataFileName());
380 Объявляет — const bool bImported = ImportDetail::ImportFromZip(*InInspection.Reader, InInspection.AllFileNames, InSandboxTargetRoot, [&InInspection, &ManifestFilePath, &MetadataFilePath](const FString& InFileName) -> const TArray<uint8>* { if (InFileName == ManifestFilePath) { return &InInspection.ManifestBytes; } if (InFileName == MetadataFilePath) { return &InInspection.MetadataBytes; } return nullptr; });
394 Если (!bImported)
396   Возвращает false
403 Объявляет — TOptional<FFileSandboxCore_ManifestData> Manifest = FileSandboxCore::LoadManifest(InSandboxTargetRoot);
404 Если (!Manifest.IsSet())
406   Возвращает false
409 Вызывает FileSandboxCore::MigrateManifestFilePaths(*Manifest)
410 Возвращает FileSandboxCore::SaveManifest(*Manifest, InSandboxTargetRoot)
```

<a id="sym-158177"></a>

## UE::FileSandboxCore::ZipUtils::ImportSandboxFromZip::__anon251b36f20302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Utils/ZipTransferUtils.cpp, строка 382 · function

```
const TArray<uint8> * UE::FileSandboxCore::ZipUtils::ImportSandboxFromZip::__anon251b36f20302(const FString& InFileName)
```

Лямбда AST · строки 382–392

```
381 Захват лямбды — [&InInspection, &ManifestFilePath, &MetadataFilePath]
383 Если (InFileName == ManifestFilePath)
385   Возвращает &InInspection.ManifestBytes
387 Если (InFileName == MetadataFilePath)
389   Возвращает &InInspection.MetadataBytes
391 Возвращает nullptr
```

<a id="sym-158178"></a>

## FFileSandboxCore_InstancedStructMap::FindOrAddData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 17 · prototype

```
FStructView FFileSandboxCore_InstancedStructMap::FindOrAddData(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0159.md#sym-158184)

Комментарий исходника

```
@return The existing struct data, or newly created data.
```

<a id="sym-158179"></a>

## FFileSandboxCore_InstancedStructMap::FindData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 20 · prototype

```
FStructView FFileSandboxCore_InstancedStructMap::FindData(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0159.md#sym-158185)

Комментарий исходника

```
@return The existing struct data, or an empty view if not present.
```

<a id="sym-158180"></a>

## FFileSandboxCore_InstancedStructMap::Remove

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 23 · prototype

```
void FFileSandboxCore_InstancedStructMap::Remove(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0159.md#sym-158186)

Комментарий исходника

```
Removes a struct entry.
```

<a id="sym-158181"></a>

## FFileSandboxCore_InstancedStructMap::FindOrAddData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 27 · prototype

```
T & FFileSandboxCore_InstancedStructMap::FindOrAddData()
```

[Разбор связанной реализации](symbols-0159.md#sym-158187)

Комментарий исходника

```
@return The existing struct data, or newly created data.
```

<a id="sym-158182"></a>

## FFileSandboxCore_InstancedStructMap::FindData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 31 · prototype

```
T * FFileSandboxCore_InstancedStructMap::FindData()
```

[Разбор связанной реализации](symbols-0159.md#sym-158188)

Комментарий исходника

```
@return The existing struct data, or an empty view if not present.
```

<a id="sym-158183"></a>

## FFileSandboxCore_InstancedStructMap::Remove

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 35 · prototype

```
void FFileSandboxCore_InstancedStructMap::Remove()
```

[Разбор связанной реализации](symbols-0159.md#sym-158189)

Комментарий исходника

```
Removes a struct entry.
```

<a id="sym-158184"></a>

## FFileSandboxCore_InstancedStructMap::FindOrAddData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 43 · function

```
FStructView FFileSandboxCore_InstancedStructMap::FindOrAddData(UScriptStruct * InStruct)
```

AST · строки 43–53

```
45 Объявляет — FInstancedStruct& StructData = Data.FindOrAdd(InStruct);
46 Если (StructData.GetScriptStruct() == InStruct)
48   Возвращает StructData
51 Вызывает StructData.InitializeAs(InStruct)
52 Возвращает StructData
```

<a id="sym-158185"></a>

## FFileSandboxCore_InstancedStructMap::FindData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 55 · function

```
FStructView FFileSandboxCore_InstancedStructMap::FindData(UScriptStruct * InStruct)
```

AST · строки 55–59

```
57 Объявляет — FInstancedStruct* Struct = Data.Find(InStruct);
58 Возвращает Struct ? FStructView(*Struct) : FStructView()
```

<a id="sym-158186"></a>

## FFileSandboxCore_InstancedStructMap::Remove

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 61 · function

```
void FFileSandboxCore_InstancedStructMap::Remove(UScriptStruct * InStruct)
```

Передаёт управление Data.Remove с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Data.Remove(InStruct)
```

<a id="sym-158187"></a>

## FFileSandboxCore_InstancedStructMap::FindOrAddData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 67 · function

```
T & FFileSandboxCore_InstancedStructMap::FindOrAddData()
```

Границы Ctags · строки 67–70

```
69 Возвращает FindOrAddData(T::StaticStruct()).template Get<T>()
```

<a id="sym-158188"></a>

## FFileSandboxCore_InstancedStructMap::FindData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 73 · function

```
T * FFileSandboxCore_InstancedStructMap::FindData()
```

AST · строки 73–77

```
75 Объявляет — FStructView Result = FindData(T::StaticStruct());
76 Возвращает Result.GetPtr<T>()
```

<a id="sym-158189"></a>

## FFileSandboxCore_InstancedStructMap::Remove

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/InstancedStructMap.h, строка 80 · function

```
void FFileSandboxCore_InstancedStructMap::Remove()
```

AST · строки 80–83

```
82 Вызывает Remove(T::StaticStruct())
```

<a id="sym-158190"></a>

## FFileSandboxCore_SandboxMetaData::FFileSandboxCore_SandboxMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/SandboxMetaData.h, строка 30 · prototype

```
FFileSandboxCore_SandboxMetaData::FFileSandboxCore_SandboxMetaData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158191"></a>

## FFileSandboxCore_SandboxMetaData::FFileSandboxCore_SandboxMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/SandboxMetaData.h, строка 31 · function

```
FFileSandboxCore_SandboxMetaData::FFileSandboxCore_SandboxMetaData(FString InName,FString InDescription={})
```

AST · строки 31–34

```
32 Инициализирует — : Name(MoveTemp(InName)) , Description(MoveTemp(InDescription))
34 Пустое тело функции.
```

<a id="sym-158192"></a>

## FFileSandboxCore_FileVersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 25 · prototype

```
void FFileSandboxCore_FileVersionInfo::Initialize()
```

[Разбор связанной реализации](symbols-0158.md#sym-157555)

Комментарий исходника

```
Initialize this version info from the compiled in data
```

<a id="sym-158193"></a>

## FFileSandboxCore_FileVersionInfo::ToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 27 · prototype

```
FString FFileSandboxCore_FileVersionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157556)

Комментарий исходника

```
@return File version info as string
```

<a id="sym-158194"></a>

## FFileSandboxCore_EngineVersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 53 · prototype

```
void FFileSandboxCore_EngineVersionInfo::Initialize(const FEngineVersion & InVersion)
```

[Разбор связанной реализации](symbols-0158.md#sym-157557)

Комментарий исходника

```
Initialize this version info from the given version
```

<a id="sym-158195"></a>

## FFileSandboxCore_EngineVersionInfo::ToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 56 · prototype

```
FString FFileSandboxCore_EngineVersionInfo::ToString(bool bIncludeChangelist=true) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157558)

Комментарий исходника

```
@return Engine version info as string, e.g. "5.7.1-48893048"
```

<a id="sym-158196"></a>

## FFileSandboxCore_EngineVersionInfo::IsCompatibleWith

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 65 · prototype

```
bool FFileSandboxCore_EngineVersionInfo::IsCompatibleWith(const FFileSandboxCore_EngineVersionInfo & InCurrentVersion) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157559)

Комментарий исходника

```
Check if this version is compatible with the given version.
A sandbox version is compatible if it's not newer than the current version.
Comparison order: Major > Minor > Patch > Changelist
@param InCurrentVersion The current engine version to check against
@return true if this version can be loaded in the current version
```

<a id="sym-158197"></a>

## operator <<

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 74 · function

```
FArchive & operator <<(FArchive & Archive,FFileSandboxCore_CustomVersionInfo & VersionInfo)
```

Границы Ctags · строки 74–80

```
76 Операция — Archive << VersionInfo.FriendlyName
77 Операция — Archive << VersionInfo.Key
78 Операция — Archive << VersionInfo.Version
79 Возвращает Archive
```

<a id="sym-158198"></a>

## FFileSandboxCore_CustomVersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 95 · prototype

```
void FFileSandboxCore_CustomVersionInfo::Initialize(const FCustomVersion & InVersion)
```

[Разбор связанной реализации](symbols-0158.md#sym-157560)

Комментарий исходника

```
Initialize this version info from the given version
```

<a id="sym-158199"></a>

## FFileSandboxCore_VersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 117 · prototype

```
void FFileSandboxCore_VersionInfo::Initialize()
```

[Разбор связанной реализации](symbols-0158.md#sym-157561)

Комментарий исходника

```
Initialize this version info from the compiled in data
```

<a id="sym-158200"></a>

## FFileSandboxCore_VersionInfo::IsInitialized

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 119 · prototype

```
bool FFileSandboxCore_VersionInfo::IsInitialized() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157562)

Комментарий исходника

```
@return Whether any data is set.
```

<a id="sym-158201"></a>

## FFileSandboxCore_VersionInfo::ToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Data/VersionInfo.h, строка 122 · prototype

```
FString FFileSandboxCore_VersionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157563)

Комментарий исходника

```
@eturn File and version info as string. Does not include custom versions.
```

<a id="sym-158202"></a>

## UE::FileSandboxCore::IFileSandboxCoreModule::Get

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/IFileSandboxCoreModule.h, строка 24 · function

```
IFileSandboxCoreModule & UE::FileSandboxCore::IFileSandboxCoreModule::Get()
```

Границы Ctags · строки 24–24

```
24 Возвращает FModuleManager::LoadModuleChecked<IFileSandboxCoreModule>("FileSandboxCore")
```

<a id="sym-158203"></a>

## UE::FileSandboxCore::IFileSandboxCoreModule::IsAvailable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/IFileSandboxCoreModule.h, строка 31 · function

```
bool UE::FileSandboxCore::IFileSandboxCoreModule::IsAvailable()
```

AST · строки 31–31

```
31 Возвращает FModuleManager::Get().IsModuleLoaded("FileSandboxCore")
```

<a id="sym-158204"></a>

## UE::FileSandboxCore::IFileSandboxCoreModule::GetSandboxManager

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/IFileSandboxCoreModule.h, строка 34 · prototype

```
ISandboxManager & UE::FileSandboxCore::IFileSandboxCoreModule::GetSandboxManager()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158205"></a>

## UE::FileSandboxCore::IFileSandboxCoreModule::GetDefaultSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/IFileSandboxCoreModule.h, строка 37 · prototype

```
ISandboxRepository & UE::FileSandboxCore::IFileSandboxCoreModule::GetDefaultSandboxRepository()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158206"></a>

## UE::FileSandboxCore::ISandboxInstance::PersistAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 37 · prototype

```
UE_API bool UE::FileSandboxCore::ISandboxInstance::PersistAll()
```

[Разбор связанной реализации](symbols-0158.md#sym-157639)

Комментарий исходника

```
Persists all files.
```

<a id="sym-158207"></a>

## UE::FileSandboxCore::ISandboxInstance::PersistSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 44 · prototype

```
FPersistResult UE::FileSandboxCore::ISandboxInstance::PersistSandbox(const FPersistArgs & InArgs)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158208"></a>

## UE::FileSandboxCore::ISandboxInstance::RevertAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 48 · prototype

```
FRevertResult UE::FileSandboxCore::ISandboxInstance::RevertAll()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158209"></a>

## UE::FileSandboxCore::ISandboxInstance::RevertSpecified

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 52 · prototype

```
UE::FileSandboxCore::ISandboxInstance::RevertSpecified(const TConstArrayView<FString> & InFiles)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158210"></a>

## UE::FileSandboxCore::ISandboxInstance::RevertSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 63 · prototype

```
UE::FileSandboxCore::ISandboxInstance::RevertSandbox(const FRevertArgs & InArgs={})
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158211"></a>

## UE::FileSandboxCore::ISandboxInstance::GatherChangedFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 68 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_API FGatheredFileChanges UE::FileSandboxCore::ISandboxInstance::GatherChangedFiles(EFileChangeGatherFlags InFlags=EFileChangeGatherFlags::All) const
```

Комментарий исходника

```
Enumerates all files that have been changed (added, removed, or edited).
```

<a id="sym-158212"></a>

## UE::FileSandboxCore::ISandboxInstance::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 74 · prototype

```
void UE::FileSandboxCore::ISandboxInstance::EnumerateFileChanges(TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags=EFileEnumerationFlags::All) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158213"></a>

## UE::FileSandboxCore::ISandboxInstance::HasFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 83 · prototype

```
UE_API bool UE::FileSandboxCore::ISandboxInstance::HasFileChanges() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157642)

Комментарий исходника

```
@return Whether any changes have to any files.
@note This does not include packages with in-memory changes only.
@see GetDirtyPackages
```

<a id="sym-158214"></a>

## UE::FileSandboxCore::ISandboxInstance::GetSandboxedFileTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 86 · prototype

```
TOptional<FDateTime> UE::FileSandboxCore::ISandboxInstance::GetSandboxedFileTimestamp(const FString & InFilePath) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158215"></a>

## UE::FileSandboxCore::ISandboxInstance::DeletedPackageExistsInNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 90 · prototype

```
bool UE::FileSandboxCore::ISandboxInstance::DeletedPackageExistsInNonSandbox(const FString & InFilename) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158216"></a>

## UE::FileSandboxCore::ISandboxInstance::GetInitialMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 98 · prototype

```
const FFileSandboxCore_SandboxMetaData & UE::FileSandboxCore::ISandboxInstance::GetInitialMetaData() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158217"></a>

## UE::FileSandboxCore::ISandboxInstance::GetRootDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 101 · prototype

```
const TCHAR * UE::FileSandboxCore::ISandboxInstance::GetRootDirectory() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158218"></a>

## UE::FileSandboxCore::ISandboxInstance::OnSandboxedFilesChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 104 · prototype

```
FSimpleMulticastDelegate & UE::FileSandboxCore::ISandboxInstance::OnSandboxedFilesChanged()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158219"></a>

## UE::FileSandboxCore::ISandboxInstance::~ISandboxInstance

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxInstance.h, строка 106 · prototype

```
UE::FileSandboxCore::ISandboxInstance::~ISandboxInstance()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158220"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 23 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam(FSandboxInstanceEvent,ISandboxInstance &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FSandboxInstanceEvent,ISandboxInstance &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158221"></a>

## UE::FileSandboxCore::ISandboxManager::CreateNewSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 73 · prototype

```
FNewSandboxResult UE::FileSandboxCore::ISandboxManager::CreateNewSandbox(const FNewSandboxArgs & InArgs)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158222"></a>

## UE::FileSandboxCore::ISandboxManager::LoadNamedSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 86 · prototype

```
UE_API FLoadSandboxResult UE::FileSandboxCore::ISandboxManager::LoadNamedSandbox(const FLoadSandboxByNameArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157571)

Комментарий исходника

```
Puts the engine into a sandbox: applies the state from a pre-existing sandbox to any open assets.

Any assets that are currently open / in-memory will be hot-reloaded.
Effectively, this means that their file content will be re-loaded but from the sandboxed version of the .uasset file.

Tip: If you don't care about the specifics of potential errors, you can write if (ISandboxInstance* Instance = Manager->LoadNamedSandbox(...)).
@note Do not keep any raw reference to ISandboxInstance as it turns stale when the sandbox is shutdown.
@see FWeakSandboxPtr, GetGlobalSandboxInstance.
```

<a id="sym-158223"></a>

## UE::FileSandboxCore::ISandboxManager::LoadSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 89 · prototype

```
FLoadSandboxResult UE::FileSandboxCore::ISandboxManager::LoadSandbox(const FLoadSandboxByDirectoryArgs & InLoadArgs)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158224"></a>

## UE::FileSandboxCore::ISandboxManager::DeleteNamedSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 93 · prototype

```
UE_API FDeleteSandboxResult UE::FileSandboxCore::ISandboxManager::DeleteNamedSandbox(const FDeleteSandboxByNameArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157572)

Комментарий исходника

```
Deletes the sandbox with the given name, if found. It is valid to delete a sandbox if it is currently valid.
```

<a id="sym-158225"></a>

## UE::FileSandboxCore::ISandboxManager::DeleteSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 96 · prototype

```
FDeleteSandboxResult UE::FileSandboxCore::ISandboxManager::DeleteSandbox(const FDeleteSandboxByDirectoryArgs & InArgs)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158226"></a>

## UE::FileSandboxCore::ISandboxManager::LeaveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 100 · prototype

```
FLeaveSandboxResult UE::FileSandboxCore::ISandboxManager::LeaveSandbox(const FLeaveSandboxArgs & InLeaveArgs=FLeaveSandboxArgs ())
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158227"></a>

## UE::FileSandboxCore::ISandboxManager::GetActiveLock

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 107 · prototype

```
ISandboxLock * UE::FileSandboxCore::ISandboxManager::GetActiveLock() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158228"></a>

## UE::FileSandboxCore::ISandboxManager::CanLeaveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 110 · function

```
bool UE::FileSandboxCore::ISandboxManager::CanLeaveSandbox() const
```

AST · строки 110–110

```
110 Возвращает CanLeaveSandboxWithReason() == ELeaveSandboxErrorCode::Success
```

<a id="sym-158229"></a>

## UE::FileSandboxCore::ISandboxManager::CanLeaveSandboxWithReason

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 112 · prototype

```
UE_API ELeaveSandboxErrorCode UE::FileSandboxCore::ISandboxManager::CanLeaveSandboxWithReason() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157573)

Комментарий исходника

```
@return Why a LeaveSandbox call would be (un-)successful.
```

<a id="sym-158230"></a>

## UE::FileSandboxCore::ISandboxManager::GetActiveSandboxInstance

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 123 · prototype

```
ISandboxInstance * UE::FileSandboxCore::ISandboxManager::GetActiveSandboxInstance() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158231"></a>

## UE::FileSandboxCore::ISandboxManager::HasActiveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 126 · function

```
bool UE::FileSandboxCore::ISandboxManager::HasActiveSandbox() const
```

AST · строки 126–126

```
126 Возвращает GetActiveSandboxInstance() != nullptr
```

<a id="sym-158232"></a>

## UE::FileSandboxCore::ISandboxManager::EnumerateFileChangesByName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 141 · prototype

```
UE_API void UE::FileSandboxCore::ISandboxManager::EnumerateFileChangesByName(const FString & InSandboxName,TFunctionRef<FProcessFileChangeSignature> InProcess,const FString & InBaseDirectory=GetBaseSandboxDirectory ()) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157574)

Комментарий исходника

```
Invokes InProcess for every effective file change that would be performed if the sandbox was persisted.

Effective changes can differ from the actual actions performed during sandbox because external changes could have been made to the project
outside of sandbox.

The implementation respects file changes that have occured since the sandbox the last time the sandbox was active.
Examples: Suppose that while the engine is sandboxed file x is
- removed: then, outside of sandbox, file x is added. Then X would not be listed (InProcess not invoked).
- added: then, outside of sandbox, file x is added. Then X would be reported as edited.
- edited: then, outside of sandbox, file x is removed. Then X would be reported as added.
If no external changes are made, the file action is reported exactly as it was performed in the sandbox without changes.
```

<a id="sym-158233"></a>

## UE::FileSandboxCore::ISandboxManager::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 147 · prototype

```
void UE::FileSandboxCore::ISandboxManager::EnumerateFileChanges(const FString & InSandboxRootPath,TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags=EFileEnumerationFlags::All) const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158234"></a>

## UE::FileSandboxCore::ISandboxManager::GetSandboxedFileTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 153 · prototype

```
TOptional<FDateTime> UE::FileSandboxCore::ISandboxManager::GetSandboxedFileTimestamp(const FString & InSandboxRootPath,const FString & InFilePath) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158235"></a>

## UE::FileSandboxCore::ISandboxManager::OnPostSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 156 · prototype

```
FSandboxInstanceEvent & UE::FileSandboxCore::ISandboxManager::OnPostSandboxStartup()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158236"></a>

## UE::FileSandboxCore::ISandboxManager::OnPreSandboxShutdown

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 159 · prototype

```
FSandboxInstanceEvent & UE::FileSandboxCore::ISandboxManager::OnPreSandboxShutdown()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158237"></a>

## UE::FileSandboxCore::ISandboxManager::OnPostSandboxShutdown

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 161 · prototype

```
FSandboxShutdownEvent & UE::FileSandboxCore::ISandboxManager::OnPostSandboxShutdown()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158238"></a>

## UE::FileSandboxCore::ISandboxManager::~ISandboxManager

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxManager.h, строка 163 · prototype

```
UE::FileSandboxCore::ISandboxManager::~ISandboxManager()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158239"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 16 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSandboxesChanged,const FRepositoryChangedEvent &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSandboxesChanged,const FRepositoryChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158240"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 17 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSandboxMetaDataChanged,const FString &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSandboxMetaDataChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158241"></a>

## UE::FileSandboxCore::ISandboxRepository::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 34 · prototype

```
void UE::FileSandboxCore::ISandboxRepository::ForEachSandbox(TFunctionRef<EBreakBehavior (const FString & InRootPath,const FSandboxMetaInfo & MetaData)> InProcessSandboxes)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158242"></a>

## UE::FileSandboxCore::ISandboxRepository::NumSandboxes

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 37 · prototype

```
int32 UE::FileSandboxCore::ISandboxRepository::NumSandboxes() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158243"></a>

## UE::FileSandboxCore::ISandboxRepository::ReadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 45 · prototype

```
bool UE::FileSandboxCore::ISandboxRepository::ReadMetaData(const FString & InRootPath,TFunctionRef<void (const FSandboxMetaInfo &)> InProcessMetadata)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158244"></a>

## UE::FileSandboxCore::ISandboxRepository::OnSandboxesChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 49 · prototype

```
FOnSandboxesChanged & UE::FileSandboxCore::ISandboxRepository::OnSandboxesChanged()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158245"></a>

## UE::FileSandboxCore::ISandboxRepository::OnSandboxMetaDataChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 52 · prototype

```
FOnSandboxMetaDataChanged & UE::FileSandboxCore::ISandboxRepository::OnSandboxMetaDataChanged()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158246"></a>

## UE::FileSandboxCore::ISandboxRepository::~ISandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/ISandboxRepository.h, строка 55 · prototype

```
UE::FileSandboxCore::ISandboxRepository::~ISandboxRepository()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158247"></a>

## UE::FileSandboxCore::FDefaultPackageReloadHandler::PurgePackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/DefaultPackageReloadHandler.h, строка 17 · prototype

```
UE_API void UE::FileSandboxCore::FDefaultPackageReloadHandler::PurgePackages(const FPurgePackageArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157575)

Комментарий исходника

```
~ Begin IPackageReloadHandler Interface
```

<a id="sym-158248"></a>

## UE::FileSandboxCore::FDefaultPackageReloadHandler::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/DefaultPackageReloadHandler.h, строка 18 · prototype

```
UE_API void UE::FileSandboxCore::FDefaultPackageReloadHandler::HotReloadPackages(const FHotReloadPackageArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157576)

<a id="sym-158249"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::FAggregatePersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 16 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::FAggregatePersistFeedback(TArray<IPersistFeedback * > InErrorHandlers)
```

AST · строки 16–16

```
16 Инициализирует — : ErrorHandlers(MoveTemp(InErrorHandlers))
16 Пустое тело функции.
```

<a id="sym-158250"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::FAggregatePersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 17 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::FAggregatePersistFeedback(IPersistFeedback & InErrorHandler)
```

AST · строки 17–17

```
17 Инициализирует — : ErrorHandlers({ &InErrorHandler })
17 Пустое тело функции.
```

<a id="sym-158251"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::StartFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 20 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::StartFile(const TCHAR * InFilename)
```

AST · строки 20–29

```
22 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->StartFile(InFilename); } })
```

<a id="sym-158252"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::StartFile::__anon7b6b363c0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 23 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::StartFile::__anon7b6b363c0102(IPersistFeedback* Handler)
```

Лямбда AST · строки 23–28

```
22 Захват лямбды — [&]
24 Если (Handler)
26   Вызывает Handler->StartFile(InFilename)
```

<a id="sym-158253"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 30 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

AST · строки 30–39

```
32 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleSuccess(InFilename); } })
```

<a id="sym-158254"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleSuccess::__anon7b6b363c0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 33 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleSuccess::__anon7b6b363c0202(IPersistFeedback* Handler)
```

Лямбда AST · строки 33–38

```
32 Захват лямбды — [&]
34 Если (Handler)
36   Вызывает Handler->HandleSuccess(InFilename)
```

<a id="sym-158255"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_CheckoutNotAllowed

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 40 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_CheckoutNotAllowed(const TCHAR * InFilename)
```

AST · строки 40–49

```
42 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_CheckoutNotAllowed(InFilename); } })
```

<a id="sym-158256"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_CheckoutNotAllowed::__anon7b6b363c0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 43 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_CheckoutNotAllowed::__anon7b6b363c0302(IPersistFeedback* Handler)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — [&]
44 Если (Handler)
46   Вызывает Handler->HandleError_CheckoutNotAllowed(InFilename)
```

<a id="sym-158257"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Checkout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 50 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Checkout(const TCHAR * InFilename)
```

AST · строки 50–59

```
52 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_Checkout(InFilename); } })
```

<a id="sym-158258"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Checkout::__anon7b6b363c0402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 53 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Checkout::__anon7b6b363c0402(IPersistFeedback* Handler)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [&]
54 Если (Handler)
56   Вызывает Handler->HandleError_Checkout(InFilename)
```

<a id="sym-158259"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Revert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 60 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Revert(const TCHAR * InFilename)
```

AST · строки 60–69

```
62 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_Revert(InFilename); } })
```

<a id="sym-158260"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Revert::__anon7b6b363c0502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 63 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_Revert::__anon7b6b363c0502(IPersistFeedback* Handler)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [&]
64 Если (Handler)
66   Вызывает Handler->HandleError_Revert(InFilename)
```

<a id="sym-158261"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MarkForAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 70 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MarkForAdd(const TCHAR * InFilename)
```

AST · строки 70–79

```
72 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_MarkForAdd(InFilename); } })
```

<a id="sym-158262"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MarkForAdd::__anon7b6b363c0602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 73 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MarkForAdd::__anon7b6b363c0602(IPersistFeedback* Handler)
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [&]
74 Если (Handler)
76   Вызывает Handler->HandleError_MarkForAdd(InFilename)
```

<a id="sym-158263"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 80 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteSCC(const TCHAR * InFilename)
```

AST · строки 80–89

```
82 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_DeleteSCC(InFilename); } })
```

<a id="sym-158264"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteSCC::__anon7b6b363c0702

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 83 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteSCC::__anon7b6b363c0702(IPersistFeedback* Handler)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [&]
84 Если (Handler)
86   Вызывает Handler->HandleError_DeleteSCC(InFilename)
```

<a id="sym-158265"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MakeWritable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 90 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MakeWritable(const TCHAR * InFilename)
```

AST · строки 90–99

```
92 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_MakeWritable(InFilename); } })
```

<a id="sym-158266"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MakeWritable::__anon7b6b363c0802

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 93 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MakeWritable::__anon7b6b363c0802(IPersistFeedback* Handler)
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — [&]
94 Если (Handler)
96   Вызывает Handler->HandleError_MakeWritable(InFilename)
```

<a id="sym-158267"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 100 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MoveFile(const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

AST · строки 100–109

```
102 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_MoveFile(InToFilename, InFromFilename); } })
```

<a id="sym-158268"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MoveFile::__anon7b6b363c0902

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 103 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_MoveFile::__anon7b6b363c0902(IPersistFeedback* Handler)
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [&]
104 Если (Handler)
106   Вызывает Handler->HandleError_MoveFile(InToFilename, InFromFilename)
```

<a id="sym-158269"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 110 · function

```
void UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteFile(const TCHAR * InFilename)
```

AST · строки 110–119

```
112 Вызывает Algo::ForEach(ErrorHandlers, [&](IPersistFeedback* Handler) { if (Handler) { Handler->HandleError_DeleteFile(InFilename); } })
```

<a id="sym-158270"></a>

## UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteFile::__anon7b6b363c0a02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AggregatePersistFeedback.h, строка 113 · function

```
UE::FileSandboxCore::FAggregatePersistFeedback::HandleError_DeleteFile::__anon7b6b363c0a02(IPersistFeedback* Handler)
```

Лямбда AST · строки 113–118

```
112 Захват лямбды — [&]
114 Если (Handler)
116   Вызывает Handler->HandleError_DeleteFile(InFilename)
```

<a id="sym-158271"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::StartFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 20 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::StartFile(const TCHAR * InFilename)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-158272"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 21 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-158273"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_CheckoutNotAllowed

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 22 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_CheckoutNotAllowed(const TCHAR * InFilename)
```

AST · строки 22–28

```
24 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("CheckoutNotAllowed", "Checkout of file '{0}' from revision control was not allowed when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158274"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_Checkout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 29 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_Checkout(const TCHAR * InFilename)
```

AST · строки 29–35

```
31 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("Checkout", "Failed to checkout file '{0}' from revision control when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158275"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_Revert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 36 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_Revert(const TCHAR * InFilename)
```

AST · строки 36–42

```
38 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("Revert", "Failed to revert file '{0}' from revision control when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158276"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_MarkForAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 43 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_MarkForAdd(const TCHAR * InFilename)
```

AST · строки 43–49

```
45 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("MarkForAdd", "Failed to add file '{0}' to revision control when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158277"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_DeleteSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 50 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_DeleteSCC(const TCHAR * InFilename)
```

AST · строки 50–56

```
52 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("DeleteSCC", "Failed to delete file '{0}' from revision control when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158278"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_MakeWritable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 57 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_MakeWritable(const TCHAR * InFilename)
```

AST · строки 57–63

```
59 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("MakeWritable", "Failed to make '{0}' writeable using file system when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158279"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 64 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_MoveFile(const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

AST · строки 64–71

```
66 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("MoveFile", "Failed to move file '{0}' to '{1}' using file system when persisting sandbox state!"), FText::AsCultureInvariant(InFromFilename), FText::AsCultureInvariant(InToFilename) ))
```

<a id="sym-158280"></a>

## UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/Feedback/AppendTextErrorHandler.h, строка 72 · function

```
void UE::FileSandboxCore::FAppendTextPersistFeedback::HandleError_DeleteFile(const TCHAR * InFilename)
```

AST · строки 72–78

```
74 Вызывает AllErrors.Emplace(FText::Format( LOCTEXT("DeleteFile", "Failed to delete file '{0}' using file system when persisting sandbox state!"), FText::AsCultureInvariant(InFilename) ))
```

<a id="sym-158281"></a>

## UE::FileSandboxCore::IPackageReloadHandler::PurgePackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPackageReloadHandler.h, строка 20 · prototype

```
void UE::FileSandboxCore::IPackageReloadHandler::PurgePackages(const FPurgePackageArgs & InArgs)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158282"></a>

## UE::FileSandboxCore::IPackageReloadHandler::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPackageReloadHandler.h, строка 23 · prototype

```
void UE::FileSandboxCore::IPackageReloadHandler::HotReloadPackages(const FHotReloadPackageArgs & InArgs)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158283"></a>

## UE::FileSandboxCore::IPackageReloadHandler::~IPackageReloadHandler

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPackageReloadHandler.h, строка 25 · prototype

```
UE::FileSandboxCore::IPackageReloadHandler::~IPackageReloadHandler()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158284"></a>

## UE::FileSandboxCore::IPersistFeedback::StartFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 15 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::StartFile(const TCHAR * InFilename)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158285"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 16 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158286"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_CheckoutNotAllowed

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 18 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_CheckoutNotAllowed(const TCHAR * InFilename)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158287"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_Checkout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 19 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_Checkout(const TCHAR * InFilename)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158288"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_Revert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 20 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_Revert(const TCHAR * InFilename)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158289"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_MarkForAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 21 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_MarkForAdd(const TCHAR * InFilename)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158290"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_DeleteSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 22 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_DeleteSCC(const TCHAR * InFilename)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158291"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_MakeWritable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 24 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_MakeWritable(const TCHAR * InFilename)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158292"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 25 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_MoveFile(const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158293"></a>

## UE::FileSandboxCore::IPersistFeedback::HandleError_DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 26 · prototype

```
void UE::FileSandboxCore::IPersistFeedback::HandleError_DeleteFile(const TCHAR * InFilename)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158294"></a>

## UE::FileSandboxCore::IPersistFeedback::~IPersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/IPersistFeedback.h, строка 28 · prototype

```
UE::FileSandboxCore::IPersistFeedback::~IPersistFeedback()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158295"></a>

## UE::FileSandboxCore::ISandboxLock::CanLeaveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/ISandboxLock.h, строка 18 · prototype

```
bool UE::FileSandboxCore::ISandboxLock::CanLeaveSandbox(FText * OutReason=nullptr) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158296"></a>

## UE::FileSandboxCore::ISandboxLock::RequestLiftLock

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/ISandboxLock.h, строка 25 · prototype

```
bool UE::FileSandboxCore::ISandboxLock::RequestLiftLock(FText * OutReason=nullptr)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158297"></a>

## UE::FileSandboxCore::ISandboxLock::SupportsLiftingLock

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/ISandboxLock.h, строка 28 · prototype

```
bool UE::FileSandboxCore::ISandboxLock::SupportsLiftingLock() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158298"></a>

## UE::FileSandboxCore::ISandboxLock::~ISandboxLock

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Interface/ISandboxLock.h, строка 30 · prototype

```
UE::FileSandboxCore::ISandboxLock::~ISandboxLock()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158299"></a>

## UE::FileSandboxCore::ENUM_CLASS_FLAGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/GatheredFileChanges.h, строка 23 · prototype

```
UE::FileSandboxCore::ENUM_CLASS_FLAGS(EFileChangeGatherFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-158300"></a>

## UE::FileSandboxCore::FGatheredFileChanges::HasChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/GatheredFileChanges.h, строка 38 · function

```
bool UE::FileSandboxCore::FGatheredFileChanges::HasChanges() const
```

AST · строки 38–38

```
38 Возвращает !NonSandboxPaths.IsEmpty()
```

<a id="sym-158301"></a>

## UE::FileSandboxCore::FDeleteSandboxByDirectoryArgs::FDeleteSandboxByDirectoryArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/DeleteSandboxByDirectoryArgs.h, строка 15 · function

```
UE::FileSandboxCore::FDeleteSandboxByDirectoryArgs::FDeleteSandboxByDirectoryArgs(FString InDirectory)
```

AST · строки 15–17

```
16 Инициализирует — : Directory(MoveTemp(InDirectory))
17 Пустое тело функции.
```

<a id="sym-158302"></a>

## UE::FileSandboxCore::FDeleteSandboxByNameArgs::FDeleteSandboxByNameArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/DeleteSandboxByNameArgs.h, строка 19 · function

```
UE::FileSandboxCore::FDeleteSandboxByNameArgs::FDeleteSandboxByNameArgs(FString InName,FString InBaseDirectory=GetBaseSandboxDirectory ())
```

AST · строки 19–24

```
20 Инициализирует — : Name(MoveTemp(InName)) , BaseDirectory(MoveTemp(InBaseDirectory))
23 Вызывает check(!Name.IsEmpty())
```

<a id="sym-158303"></a>

## UE::FileSandboxCore::FDeleteSandboxResult::FDeleteSandboxResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/DeleteSandboxResult.h, строка 36 · prototype

```
UE::FileSandboxCore::FDeleteSandboxResult::FDeleteSandboxResult()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158304"></a>

## UE::FileSandboxCore::FDeleteSandboxResult::FDeleteSandboxResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/DeleteSandboxResult.h, строка 37 · function

```
UE::FileSandboxCore::FDeleteSandboxResult::FDeleteSandboxResult(EDeleteSandboxErrorCode InErrorCode)
```

AST · строки 37–37

```
37 Инициализирует — : ErrorCode(InErrorCode)
37 Пустое тело функции.
```

<a id="sym-158305"></a>

## UE::FileSandboxCore::FDeleteSandboxResult::IsSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/DeleteSandboxResult.h, строка 40 · function

```
bool UE::FileSandboxCore::FDeleteSandboxResult::IsSuccess() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда EDeleteSandboxErrorCode::Success.

AST · строки 40–40

```
40 Возвращает ErrorCode == EDeleteSandboxErrorCode::Success
```

<a id="sym-158306"></a>

## UE::FileSandboxCore::FLeaveSandboxResult::FLeaveSandboxResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LeaveSandboxResult.h, строка 28 · prototype

```
UE::FileSandboxCore::FLeaveSandboxResult::FLeaveSandboxResult()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158307"></a>

## UE::FileSandboxCore::FLeaveSandboxResult::FLeaveSandboxResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LeaveSandboxResult.h, строка 29 · function

```
UE::FileSandboxCore::FLeaveSandboxResult::FLeaveSandboxResult(ELeaveSandboxErrorCode InErrorCode)
```

AST · строки 29–29

```
29 Инициализирует — : ErrorCode(InErrorCode)
29 Пустое тело функции.
```

<a id="sym-158308"></a>

## UE::FileSandboxCore::FLeaveSandboxResult::IsSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LeaveSandboxResult.h, строка 32 · function

```
bool UE::FileSandboxCore::FLeaveSandboxResult::IsSuccess() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда ELeaveSandboxErrorCode::Success.

AST · строки 32–32

```
32 Возвращает ErrorCode == ELeaveSandboxErrorCode::Success
```

<a id="sym-158309"></a>

## UE::FileSandboxCore::FLeaveSandboxResult::operator bool

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LeaveSandboxResult.h, строка 34 · function

```
UE::FileSandboxCore::FLeaveSandboxResult::operator bool() const
```

Возвращает результат IsSuccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–34

```
34 Возвращает IsSuccess()
```

<a id="sym-158310"></a>

## UE::FileSandboxCore::FLoadSandboxByDirectoryArgs::FLoadSandboxByDirectoryArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LoadSandboxByDirectoryArgs.h, строка 19 · function

```
UE::FileSandboxCore::FLoadSandboxByDirectoryArgs::FLoadSandboxByDirectoryArgs(FString InSandboxRootPath)
```

AST · строки 19–22

```
19 Инициализирует — : SandboxRootPath(MoveTemp(InSandboxRootPath))
21 Вызывает check(!SandboxRootPath.IsEmpty())
```

<a id="sym-158311"></a>

## UE::FileSandboxCore::FLoadSandboxByNameArgs::FLoadSandboxByNameArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LoadSandboxByNameArgs.h, строка 22 · function

```
UE::FileSandboxCore::FLoadSandboxByNameArgs::FLoadSandboxByNameArgs(FString InName,FString InBaseDirectory=GetBaseSandboxDirectory ())
```

AST · строки 22–27

```
23 Инициализирует — : Name(MoveTemp(InName)) , BaseDirectory(MoveTemp(InBaseDirectory))
26 Вызывает check(!Name.IsEmpty())
```

<a id="sym-158312"></a>

## UE::FileSandboxCore::LexToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/LoadSandboxError.h, строка 53 · prototype

```
FString UE::FileSandboxCore::LexToString(ELoadSandboxLoadErrorReason InReason)
```

[Разбор связанной реализации](symbols-0159.md#sym-158056)

Комментарий исходника

```
@return Error reason converted to a string.
```

<a id="sym-158313"></a>

## UE::FileSandboxCore::FNewSandboxArgs::FNewSandboxArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/NewSandboxArgs.h, строка 28 · function

```
UE::FileSandboxCore::FNewSandboxArgs::FNewSandboxArgs(FString InName,FString InDescription={})
```

AST · строки 28–32

```
29 Инициализирует — : MetaData(MoveTemp(InName), MoveTemp(InDescription))
31 Вызывает check(!MetaData.Name.IsEmpty())
```

<a id="sym-158314"></a>

## UE::FileSandboxCore::FNewSandboxArgs::FNewSandboxArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/NewSandboxArgs.h, строка 34 · function

```
UE::FileSandboxCore::FNewSandboxArgs::FNewSandboxArgs(FFileSandboxCore_SandboxMetaData InMetaData)
```

AST · строки 34–37

```
34 Инициализирует — : MetaData(MoveTemp(InMetaData))
36 Вызывает check(!MetaData.Name.IsEmpty())
```

<a id="sym-158315"></a>

## UE::FileSandboxCore::LexToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/NewSandboxError.h, строка 44 · prototype

```
FString UE::FileSandboxCore::LexToString(ENewSandboxErrorReason InReason)
```

[Разбор связанной реализации](symbols-0159.md#sym-158057)

Комментарий исходника

```
@return Error reason converted to a string.
```

<a id="sym-158316"></a>

## UE::FileSandboxCore::TSandboxCreationResult::TSandboxCreationResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/SandboxCreationResult.h, строка 24 · function

```
UE::FileSandboxCore::TSandboxCreationResult::TSandboxCreationResult(TValueOrError<TNotNull<ISandboxInstance * >,TErrorType> Result)
```

AST · строки 24–24

```
24 Инициализирует — : Super(MoveTemp(Result))
24 Пустое тело функции.
```

<a id="sym-158317"></a>

## UE::FileSandboxCore::TSandboxCreationResult::operator ISandboxInstance*

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/SandboxCreationResult.h, строка 26 · function

```
UE::FileSandboxCore::TSandboxCreationResult::operator ISandboxInstance*() const
```

Границы Ctags · строки 26–26

```
26 Возвращает this->HasValue() ? this->GetValue() : nullptr
```

<a id="sym-158318"></a>

## UE::FileSandboxCore::FSandboxInitArgs::GetPlatformFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Manager/SandboxInitArgs.h, строка 38 · function

```
IPlatformFile & UE::FileSandboxCore::FSandboxInitArgs::GetPlatformFile() const
```

Границы Ctags · строки 38–38

```
38 Возвращает OverridePlatformFile ? *OverridePlatformFile : FPlatformFileManager::Get().GetPlatformFile()
```

<a id="sym-158319"></a>

## UE::FileSandboxCore::FHotReloadPackageArgs::FHotReloadPackageArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Package/HotReloadPackageArgs.h, строка 25 · function

```
UE::FileSandboxCore::FHotReloadPackageArgs::FHotReloadPackageArgs(ESandboxPackageReloadPhase Phase,const TConstArrayView<FName> & PackageNames)
```

AST · строки 25–28

```
26 Инициализирует — : Phase(Phase) , PackageNames(PackageNames)
28 Пустое тело функции.
```

<a id="sym-158320"></a>

## UE::FileSandboxCore::FPurgePackageArgs::FPurgePackageArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Package/PurgePackageArgs.h, строка 25 · function

```
UE::FileSandboxCore::FPurgePackageArgs::FPurgePackageArgs(ESandboxPackageReloadPhase Phase,const TConstArrayView<FName> & PackageNames)
```

AST · строки 25–28

```
26 Инициализирует — : Phase(Phase) , PackageNames(PackageNames)
28 Пустое тело функции.
```

<a id="sym-158321"></a>

## UE::FileSandboxCore::FRevertArgs::FRevertArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Sandbox/RevertArgs.h, строка 23 · prototype

```
UE::FileSandboxCore::FRevertArgs::FRevertArgs()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158322"></a>

## UE::FileSandboxCore::FRevertArgs::FRevertArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/Sandbox/RevertArgs.h, строка 24 · function

```
UE::FileSandboxCore::FRevertArgs::FRevertArgs(TConstArrayView<FString> InFilesToRevert)
```

AST · строки 24–26

```
25 Инициализирует — : FilesToRevert(InFilesToRevert)
26 Пустое тело функции.
```

<a id="sym-158323"></a>

## UE::FileSandboxCore::ENUM_CLASS_FLAGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/SandboxInitFlags.h, строка 23 · prototype

```
UE::FileSandboxCore::ENUM_CLASS_FLAGS(ESandboxInitFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-158324"></a>

## UE::FileSandboxCore::FSandboxMetaInfo::FSandboxMetaInfo

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/SandboxMetaInfo.h, строка 21 · function

```
UE::FileSandboxCore::FSandboxMetaInfo::FSandboxMetaInfo(FFileSandboxCore_SandboxMetaData InMetaData,FDateTime InLastModified,FFileSandboxCore_VersionInfo InVersionInfo)
```

AST · строки 21–25

```
24 Инициализирует — : UserMetaData(MoveTemp(InMetaData)), LastModified(InLastModified), VersionInfo(MoveTemp(InVersionInfo))
25 Пустое тело функции.
```

<a id="sym-158325"></a>

## UE::FileSandboxCore::ENUM_CLASS_FLAGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Types/SandboxedFileChangeInfo.h, строка 24 · prototype

```
UE::FileSandboxCore::ENUM_CLASS_FLAGS(EFileEnumerationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-158326"></a>

## UE::FileSandboxCore::PurgePackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/PackageSandboxUtils.h, строка 14 · prototype

```
UE_API void UE::FileSandboxCore::PurgePackages(const TConstArrayView<FName> & InPackageNames)
```

[Разбор связанной реализации](symbols-0159.md#sym-158095)

Комментарий исходника

```
Handles cleaning up assets that no longer exist.
```

<a id="sym-158327"></a>

## UE::FileSandboxCore::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/PackageSandboxUtils.h, строка 17 · prototype

```
UE_API bool UE::FileSandboxCore::HotReloadPackages(const TConstArrayView<FName> & InPackageNames)
```

[Разбор связанной реализации](symbols-0159.md#sym-158098)

Комментарий исходника

```
Reloads packages that were modified
```

<a id="sym-158328"></a>

## UE::FileSandboxCore::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/PackageSandboxUtils.h, строка 18 · prototype

```
UE_API bool UE::FileSandboxCore::HotReloadPackages(const TConstArrayView<UPackage * > & InPackages)
```

[Разбор связанной реализации](symbols-0159.md#sym-158100)

<a id="sym-158329"></a>

## UE::FileSandboxCore::GetDirtyPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/PackageSandboxUtils.h, строка 21 · prototype

```
UE_API TArray<UPackage * > UE::FileSandboxCore::GetDirtyPackages()
```

[Разбор связанной реализации](symbols-0159.md#sym-158101)

Комментарий исходника

```
@return Packages with in-memory changes.
```

<a id="sym-158330"></a>

## UE::FileSandboxCore::HasDirtyPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/PackageSandboxUtils.h, строка 23 · function

```
bool UE::FileSandboxCore::HasDirtyPackages()
```

AST · строки 23–23

```
23 Возвращает !GetDirtyPackages().IsEmpty()
```

<a id="sym-158331"></a>

## UE::FileSandboxCore::AppendExternalPersistentLevelForReload

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/PackageSandboxUtils.h, строка 33 · prototype

```
UE_API void UE::FileSandboxCore::AppendExternalPersistentLevelForReload(TArray<FName> & InOutPackagesPendingHotReload,TConstArrayView<FName> InPackagesPendingPurge)
```

[Разбор связанной реализации](symbols-0159.md#sym-158102)

Комментарий исходника

```
If the current editor world's persistent level uses external objects (i.e. a World Partition level),
schedule its package for hot reload. This ensures the full WP state is rebuilt from disk when a sandbox
is discarded, clearing any in-memory actors whose per-actor packages only existed in the sandbox.

No-op if the package is already scheduled for purge or already in the hot-reload list, or if the current
world's persistent level is not using external objects.
```

<a id="sym-158332"></a>

## UE::FileSandboxCore::GetBaseSandboxDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 22 · prototype

```
UE_API FString UE::FileSandboxCore::GetBaseSandboxDirectory()
```

[Разбор связанной реализации](symbols-0159.md#sym-158104)

Комментарий исходника

```
@return The base directory into which new sandboxes are stored.
```

<a id="sym-158333"></a>

## UE::FileSandboxCore::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 30 · prototype

```
UE_API void UE::FileSandboxCore::ForEachSandbox(TFunctionRef<FProcessSandboxDirectorySignature> InProcessSandbox,const FString & InBaseDirectory=GetBaseSandboxDirectory ())
```

[Разбор связанной реализации](symbols-0159.md#sym-158106)

Комментарий исходника

```
Enumerates all directories that contain a sandbox. The search only considers the top-level directories.
@param InProcessSandbox Invokes for each found sandbox.
@param InBaseDirectory Base directory search for. Either absolute or relative to the process BaseDir().
```

<a id="sym-158334"></a>

## UE::FileSandboxCore::IsRootSandboxDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 36 · prototype

```
UE_API bool UE::FileSandboxCore::IsRootSandboxDirectory(const FString & InRootDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158108)

Комментарий исходника

```
@return Whether this is a path to the root of a sandbox, i.e. whether it contains the manifest and the metadata file.
```

<a id="sym-158335"></a>

## UE::FileSandboxCore::SaveMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 48 · prototype

```
UE_API bool UE::FileSandboxCore::SaveMetaData(const FFileSandboxCore_SandboxMetaData & NewMetaData,const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158109)

Комментарий исходника

```
Writes new metadata for a sandbox.

You are allowed to change only the sandbox name. However, it will not rename the sandbox directory.
To rename the directory, @see RenameSandboxWithDirectory.

@param NewMetaData The new metadata to set for the sandbox.
@param InSandboxDirectory Path to the base directory of the sandbox, e.g. what's returned by ForEachSandbox. Either absolute or relative to the process BaseDir().
```

<a id="sym-158336"></a>

## UE::FileSandboxCore::LoadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 56 · prototype

```
UE_API TOptional<FFileSandboxCore_SandboxMetaData> UE::FileSandboxCore::LoadMetaData(const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158110)

Комментарий исходника

```
Reads metadata about a sandbox.
@param InSandboxDirectory Path to the base directory of the sandbox, e.g. what's returned by ForEachSandbox. Either absolute or relative to the process BaseDir().
```

<a id="sym-158337"></a>

## UE::FileSandboxCore::RenameSandboxWithDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 70 · prototype

```
UE_API bool UE::FileSandboxCore::RenameSandboxWithDirectory(const FString & InNewName,const FString & InOldName,const FString & InBaseDirectory=GetBaseSandboxDirectory (),const FFileSandboxCore_SandboxMetaData * InNewMetaData=nullptr)
```

[Разбор связанной реализации](symbols-0159.md#sym-158112)

Комментарий исходника

```
Renames the sandbox located in InBaseDirectory / InOldName. 

By default, sandboxes are placed in BaseDir / SandboxName. This function renames the containing directory to the new name.
This also updates the manifest file with the new name.

@param InNewName The new name the sandbox should have
@param InOldName The sandbox you want to rename. The sandbox root is located in InBaseDirectory / InOldName directory.
@param InBaseDirectory Base directory search for. Either absolute or relative to the process BaseDir().
@param InNewMetaData Optional additional metadata you want to set. Specifying this will avoid loading the metadata from disk first.
@return Whether the sandbox was successfully renamed
```

<a id="sym-158338"></a>

## UE::FileSandboxCore::CanRenameSandboxWithDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 95 · prototype

```
UE_API ESandboxRenameSuitability UE::FileSandboxCore::CanRenameSandboxWithDirectory(const FString & InNewName,const FString & InOldName,const FString & InBaseDirectory=GetBaseSandboxDirectory ())
```

[Разбор связанной реализации](symbols-0159.md#sym-158113)

Комментарий исходника

```
@return Whether InNewName is a valid new name for the sandbox located in InBaseDirectory / InOldName.
```

<a id="sym-158339"></a>

## UE::FileSandboxCore::IsAllowedToRenameSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 99 · prototype

```
UE_API bool UE::FileSandboxCore::IsAllowedToRenameSandbox(const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158114)

Комментарий исходника

```
@return Whether the given sandbox can be renamed, i.e. it is not active.
```

<a id="sym-158340"></a>

## UE::FileSandboxCore::GetLastModified

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 103 · prototype

```
UE_API FDateTime UE::FileSandboxCore::GetLastModified(const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158115)

Комментарий исходника

```
@return When the given sandbox was last modified. Returns FDateTime::MinValue() on failure.
```

<a id="sym-158341"></a>

## UE::FileSandboxCore::LoadVersionInfo

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 106 · prototype

```
UE_API FFileSandboxCore_VersionInfo UE::FileSandboxCore::LoadVersionInfo(const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158116)

Комментарий исходника

```
@return Version info for the sandbox saved in this directory. This loads the data from the manifest file. IsInitialized returns false if this fails.
```

<a id="sym-158342"></a>

## UE::FileSandboxCore::FindSandboxByName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 116 · prototype

```
UE_API TOptional<FString> UE::FileSandboxCore::FindSandboxByName(const FString & InSandboxName,const FString & InBaseDirectory=GetBaseSandboxDirectory ())
```

[Разбор связанной реализации](symbols-0159.md#sym-158117)

Комментарий исходника

```
Searches for sandboxes with the given name. The search only considers the top-level directories.

@param InSandboxName The name of the sandbox
@param InBaseDirectory Base directory search for. Either absolute or relative to the process BaseDir().
@return The path to the directory containing the sandbox with the specified name.
```

<a id="sym-158343"></a>

## UE::FileSandboxCore::DetermineDirectorySuitability

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 134 · prototype

```
UE_API EDirectorySuitability UE::FileSandboxCore::DetermineDirectorySuitability(const FString & InSandboxName,const FString & InBaseDirectory=GetBaseSandboxDirectory (),FText * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-0159.md#sym-158120)

Комментарий исходника

```
@return Whether a sandbox directory named InSandboxName can be put into the InBaseDirectory.
```

<a id="sym-158344"></a>

## UE::FileSandboxCore::FormatDirectorySuitabilityAsReason

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 141 · prototype

```
UE_API FText UE::FileSandboxCore::FormatDirectorySuitabilityAsReason(EDirectorySuitability Suitability,const FString & InSandboxName,const FString & InBaseDirectory=GetBaseSandboxDirectory ())
```

[Разбор связанной реализации](symbols-0159.md#sym-158121)

Комментарий исходника

```
@return EDirectorySuitability explained as reason to the user.
```

<a id="sym-158345"></a>

## UE::FileSandboxCore::GetSandboxPathFor

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 155 · prototype

```
UE_API TOptional<FString> UE::FileSandboxCore::GetSandboxPathFor(const FString & InSandboxDirectory,const FString & InNonSandboxPath)
```

[Разбор связанной реализации](symbols-0159.md#sym-158122)

Комментарий исходника

```
Gets the file path to the file that saves the sandboxed state of InNonSandboxPath. 
This only works for edited and added files. For removed files, this returns nothing.

@param InSandboxDirectory Path to the base directory of the sandbox, e.g. what's returned by ForEachSandbox. Either absolute or relative to the process BaseDir().
@param InNonSandboxPath Path to a non-sandbox file of which you want to get the sandbox file.
@return Path to sandboxed file corresponding to the non-sandbox file, if the file has a sandboxed edit or add operation. Unset, otherwise.
```

<a id="sym-158346"></a>

## UE::FileSandboxCore::GetSandboxName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/SandboxDirectoryUtils.h, строка 158 · prototype

```
UE_API TOptional<FString> UE::FileSandboxCore::GetSandboxName(const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0159.md#sym-158124)

Комментарий исходника

```
@return Name of the sandbox if the directory is the root of a sandbox. Unset otherwise.
```

<a id="sym-158347"></a>

## UE::FileSandboxCore::ZipUtils::ExportSandboxToZip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/ZipTransferUtils.h, строка 19 · prototype

```
UE_API bool UE::FileSandboxCore::ZipUtils::ExportSandboxToZip(const FString & InSandboxRoot,const FString & InOutputZipPath)
```

[Разбор связанной реализации](symbols-0159.md#sym-158163)

Комментарий исходника

```
Zips up a sandbox and saves it to the destination.
```

<a id="sym-158348"></a>

## UE::FileSandboxCore::ZipUtils::FImportInspectionResult::FImportInspectionResult

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/ZipTransferUtils.h, строка 41 · prototype

```
UE::FileSandboxCore::ZipUtils::FImportInspectionResult::FImportInspectionResult(TUniquePtr<FZipArchiveReader> InReader)
```

[Разбор связанной реализации](symbols-0159.md#sym-158169)

<a id="sym-158349"></a>

## UE::FileSandboxCore::ZipUtils::FImportInspectionResult::IsValid

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/ZipTransferUtils.h, строка 44 · function

```
bool UE::FileSandboxCore::ZipUtils::FImportInspectionResult::IsValid() const
```

AST · строки 44–44

```
44 Возвращает !SandboxName.IsEmpty() && MetaData.IsSet()
```

<a id="sym-158350"></a>

## UE::FileSandboxCore::ZipUtils::InspectFileForImport

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/ZipTransferUtils.h, строка 55 · prototype

```
UE_API TOptional<FImportInspectionResult> UE::FileSandboxCore::ZipUtils::InspectFileForImport(const FString & InPathToZip)
```

[Разбор связанной реализации](symbols-0159.md#sym-158170)

Комментарий исходника

```
Inspects whether a zip contains a sandbox valid for importing, i.e.
- the zip must be valid,
- must contain exactly one root directory with the name of the sandbox,
- must contain required files (manifest and metadata) 
@return Result of inspecting the zip. Unset if I/O errors occurs.
@note Creates IFileHandle that FZipArchiveReader takes ownership of until destroyed.
```

<a id="sym-158351"></a>

## UE::FileSandboxCore::ZipUtils::ImportSandboxFromZip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Public/Utils/ZipTransferUtils.h, строка 61 · prototype

```
UE_API bool UE::FileSandboxCore::ZipUtils::ImportSandboxFromZip(const FImportInspectionResult & InInspection,const FString & InSandboxTargetRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158176)

Комментарий исходника

```
Unzips a zip and imports it to the sandbox system reusing any data produced during inspection. 
@note Pre-existing files in the target directory will be deleted.
```

<a id="sym-158352"></a>

## UE::FileSandboxUI::MakeExternalSandboxActiveOverlay

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/EntryPointWidgetFactory.cpp, строка 10 · function

```
TSharedRef<SWidget> UE::FileSandboxUI::MakeExternalSandboxActiveOverlay(const TSharedRef<IExternalSandboxActiveViewModel> & InViewModel)
```

Возвращает результат SNew с аргументами SExternalSandboxActiveOverlay, InViewModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает SNew(SExternalSandboxActiveOverlay, InViewModel)
```

<a id="sym-158353"></a>

## UE::FileSandboxUI::MakeExternalSandboxActiveViewModel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/EntryPointWidgetFactory.cpp, строка 15 · function

```
TSharedRef<IExternalSandboxActiveViewModel> UE::FileSandboxUI::MakeExternalSandboxActiveViewModel(const TSharedRef<ISandboxEntryPoint> & InOwningEntryPoint)
```

AST · строки 15–20

```
19 Возвращает MakeShared<FExternalSandboxActiveViewModel>(InOwningEntryPoint)
```

<a id="sym-158354"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::FExternalSandboxActiveViewModel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 17 · function

```
UE::FileSandboxUI::FExternalSandboxActiveViewModel::FExternalSandboxActiveViewModel(const TSharedRef<ISandboxEntryPoint> & InOwningEntryPoint)
```

AST · строки 17–27

```
20 Инициализирует — : OwningEntryPoint(InOwningEntryPoint)
22 Объявляет — using namespace UE::FileSandboxCore;
23 Объявляет — IFileSandboxCoreModule& ModuleCore = IFileSandboxCoreModule::Get();
24 Объявляет — ISandboxManager& SandboxManager = ModuleCore.GetSandboxManager();
25 Вызывает SandboxManager.OnPostSandboxStartup().AddRaw(this, &FExternalSandboxActiveViewModel::OnSandboxStartup)
26 Вызывает SandboxManager.OnPostSandboxShutdown().AddRaw(this, &FExternalSandboxActiveViewModel::OnSandboxShutdown)
```

<a id="sym-158355"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::~FExternalSandboxActiveViewModel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 29 · function

```
UE::FileSandboxUI::FExternalSandboxActiveViewModel::~FExternalSandboxActiveViewModel()
```

AST · строки 29–39

```
31 Объявляет — using namespace UE::FileSandboxCore;
32 Если (IFileSandboxCoreModule::IsAvailable())
34   Объявляет — IFileSandboxCoreModule& ModuleCore = IFileSandboxCoreModule::Get();
35   Объявляет — ISandboxManager& SandboxManager = ModuleCore.GetSandboxManager();
36   Вызывает SandboxManager.OnPostSandboxStartup().RemoveAll(this)
37   Вызывает SandboxManager.OnPostSandboxShutdown().RemoveAll(this)
```

<a id="sym-158356"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsExternalSandboxActive

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 41 · function

```
bool UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsExternalSandboxActive() const
```

AST · строки 41–48

```
43 Объявляет — using namespace UE::FileSandboxCore;
44 Объявляет — IFileSandboxCoreModule& ModuleCore = IFileSandboxCoreModule::Get();
45 Объявляет — IFileSandboxUIModule& ModuleUI = IFileSandboxUIModule::Get();
46 Возвращает ModuleCore.GetSandboxManager().HasActiveSandbox() && ModuleUI.GetEntryPointRegistry().FindOwnerOfActiveSandbox() != OwningEntryPoint
```

<a id="sym-158357"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::SummonSandboxOwnerUI

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 50 · function

```
void UE::FileSandboxUI::FExternalSandboxActiveViewModel::SummonSandboxOwnerUI() const
```

AST · строки 50–57

```
52 Объявляет — IFileSandboxUIModule& ModuleUI = IFileSandboxUIModule::Get();
53 Если (const TSharedPtr<ISandboxEntryPoint> EntryPoint = ModuleUI.GetEntryPointRegistry().FindOwnerOfActiveSandbox())
55   Вызывает EntryPoint->SummonProviderUI()
```

<a id="sym-158358"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsSummoningSupported

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 59 · function

```
bool UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsSummoningSupported() const
```

AST · строки 59–64

```
61 Объявляет — IFileSandboxUIModule& ModuleUI = IFileSandboxUIModule::Get();
62 Объявляет — const TSharedPtr<ISandboxEntryPoint> EntryPoint = ModuleUI.GetEntryPointRegistry().FindOwnerOfActiveSandbox();
63 Возвращает EntryPoint && EntryPoint != OwningEntryPoint
```

<a id="sym-158359"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetSummonActionLabel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 66 · function

```
FText UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetSummonActionLabel() const
```

AST · строки 66–71

```
68 Объявляет — IFileSandboxUIModule& ModuleUI = IFileSandboxUIModule::Get();
69 Объявляет — const TSharedPtr<ISandboxEntryPoint> EntryPoint = ModuleUI.GetEntryPointRegistry().FindOwnerOfActiveSandbox();
70 Возвращает EntryPoint ? EntryPoint->GetEntryPointLabel() : FText::GetEmpty()
```

<a id="sym-158360"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetExternalSandboxActiveText

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.cpp, строка 73 · function

```
FText UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetExternalSandboxActiveText() const
```

AST · строки 73–90

```
75 Объявляет — IFileSandboxUIModule& ModuleUI = IFileSandboxUIModule::Get();
77 Если (const TSharedPtr<ISandboxEntryPoint> EntryPoint = ModuleUI.GetEntryPointRegistry().FindOwnerOfActiveSandbox())
79   Возвращает FText::Format( LOCTEXT("Unavailable.KnownEntryPointFmt", "{0} is unavailable because the engine is sandboxed by {1}."), OwningEntryPoint->GetEntryPointLabel(), EntryPoint->GetEntryPointLabel() )
86 Возвращает FText::Format( LOCTEXT("Unavailable.UnknownEntryPointFmt", "{0} is unavailable because the engine is sandboxed."), OwningEntryPoint->GetEntryPointLabel() )
```

<a id="sym-158361"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::FExternalSandboxActiveViewModel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 17 · prototype

```
UE::FileSandboxUI::FExternalSandboxActiveViewModel::FExternalSandboxActiveViewModel(const TSharedRef<ISandboxEntryPoint> & InOwningEntryPoint)
```

[Разбор связанной реализации](symbols-0159.md#sym-158354)

<a id="sym-158362"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsExternalSandboxActive

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 21 · prototype

```
bool UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsExternalSandboxActive() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158356)

Комментарий исходника

```
~ Begin IExternalSandboxActiveViewModel Interface
```

<a id="sym-158363"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::SummonSandboxOwnerUI

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 22 · prototype

```
void UE::FileSandboxUI::FExternalSandboxActiveViewModel::SummonSandboxOwnerUI() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158357)

<a id="sym-158364"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsSummoningSupported

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 23 · prototype

```
bool UE::FileSandboxUI::FExternalSandboxActiveViewModel::IsSummoningSupported() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158358)

<a id="sym-158365"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetSummonActionLabel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 24 · prototype

```
FText UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetSummonActionLabel() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158359)

<a id="sym-158366"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetExternalSandboxActiveText

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 25 · prototype

```
FText UE::FileSandboxUI::FExternalSandboxActiveViewModel::GetExternalSandboxActiveText() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158360)

<a id="sym-158367"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::OnVisibilityChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 26 · function

```
FSimpleMulticastDelegate & UE::FileSandboxUI::FExternalSandboxActiveViewModel::OnVisibilityChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnVisibilityChangedDelegate
```

<a id="sym-158368"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::OnSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 37 · function

```
void UE::FileSandboxUI::FExternalSandboxActiveViewModel::OnSandboxStartup(FileSandboxCore::ISandboxInstance & SandboxInstance)
```

Возвращает результат OnVisibilityChangedDelegate.Broadcast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает OnVisibilityChangedDelegate.Broadcast()
```

<a id="sym-158369"></a>

## UE::FileSandboxUI::FExternalSandboxActiveViewModel::OnSandboxShutdown

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/ExternalSandboxActiveViewModel.h, строка 38 · function

```
void UE::FileSandboxUI::FExternalSandboxActiveViewModel::OnSandboxShutdown()
```

Возвращает результат OnVisibilityChangedDelegate.Broadcast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает OnVisibilityChangedDelegate.Broadcast()
```

<a id="sym-158370"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::RegisterEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.cpp, строка 11 · function

```
void UE::FileSandboxUI::FSandboxEntryPointManager::RegisterEntryPoint(const TSharedRef<ISandboxEntryPoint> & InEntryPoint)
```

AST · строки 11–15

```
13 Вызывает EntryPoints.AddUnique(InEntryPoint)
14 Вызывает OnEntryPointsChangedDelegate.Broadcast()
```

<a id="sym-158371"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::UnregisterEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.cpp, строка 17 · function

```
void UE::FileSandboxUI::FSandboxEntryPointManager::UnregisterEntryPoint(const TSharedRef<ISandboxEntryPoint> & InEntryPoint)
```

AST · строки 17–21

```
19 Вызывает EntryPoints.RemoveSingle(InEntryPoint)
20 Вызывает OnEntryPointsChangedDelegate.Broadcast()
```

<a id="sym-158372"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::FindOwnerOfActiveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.cpp, строка 23 · function

```
TSharedPtr<ISandboxEntryPoint> UE::FileSandboxUI::FSandboxEntryPointManager::FindOwnerOfActiveSandbox() const
```

AST · строки 23–40

```
25 Объявляет — using namespace UE::FileSandboxCore;
26 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
27 Объявляет — const ISandboxInstance* Instance = Module.GetSandboxManager().GetActiveSandboxInstance();
28 Если (!Instance)
30   Возвращает nullptr
34 Объявляет — const int32 Index = EntryPoints.IndexOfByPredicate([Instance](const TWeakPtr<ISandboxEntryPoint>& WeakEntryPoint) { const TSharedPtr<ISandboxEntryPoint> EntryPointPin = WeakEntryPoint.Pin(); return EntryPointPin && EntryPointPin->OwnsSandbox(*Instance); });
39 Возвращает EntryPoints.IsValidIndex(Index) ? EntryPoints[Index].Pin() : nullptr
```

<a id="sym-158373"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::FindOwnerOfActiveSandbox::__anon4af1298f0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.cpp, строка 35 · function

```
UE::FileSandboxUI::FSandboxEntryPointManager::FindOwnerOfActiveSandbox::__anon4af1298f0102(const TWeakPtr<ISandboxEntryPoint>& WeakEntryPoint)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [Instance]
36 Объявляет — const TSharedPtr<ISandboxEntryPoint> EntryPointPin = WeakEntryPoint.Pin();
37 Возвращает EntryPointPin && EntryPointPin->OwnsSandbox(*Instance)
```

<a id="sym-158374"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::RegisterEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.h, строка 15 · prototype

```
void UE::FileSandboxUI::FSandboxEntryPointManager::RegisterEntryPoint(const TSharedRef<ISandboxEntryPoint> & InEntryPoint)
```

[Разбор связанной реализации](symbols-0159.md#sym-158370)

Комментарий исходника

```
~ Begin ISandboxEntryPointRegistry Interface
```

<a id="sym-158375"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::UnregisterEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.h, строка 16 · prototype

```
void UE::FileSandboxUI::FSandboxEntryPointManager::UnregisterEntryPoint(const TSharedRef<ISandboxEntryPoint> & InEntryPoint)
```

[Разбор связанной реализации](symbols-0159.md#sym-158371)

<a id="sym-158376"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::FindOwnerOfActiveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.h, строка 17 · prototype

```
TSharedPtr<ISandboxEntryPoint> UE::FileSandboxUI::FSandboxEntryPointManager::FindOwnerOfActiveSandbox() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158372)

<a id="sym-158377"></a>

## UE::FileSandboxUI::FSandboxEntryPointManager::OnEntryPointsChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/SandboxEntryPointManager.h, строка 18 · function

```
FSimpleMulticastDelegate & UE::FileSandboxUI::FSandboxEntryPointManager::OnEntryPointsChanged()
```

Границы Ctags · строки 18–18

```
18 Возвращает OnEntryPointsChangedDelegate
```

<a id="sym-158378"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::Construct

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.cpp, строка 17 · function

```
void UE::FileSandboxUI::SExternalSandboxActiveOverlay::Construct(const FArguments & InArgs,const TSharedRef<IExternalSandboxActiveViewModel> & InViewModel)
```

AST · строки 17–71

```
19 Записывает в ViewModel значение InViewModel
21 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .ZOrder(0) [ SNew(SImage) .Image(FFileSandboxStyle::Get().GetBrush("FileSandbox.TranslucentBackground")) ] +SOverlay::Slot() .ZOrder(1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SExternalSandboxActiveOverlay::GetTitleText) .Justification(ETextJustify::Center) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 10.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SActionButton) .Text(this, &SExternalSandboxActiveOverlay::GetSummonButtonLabel) .Visibility_Lambda([this]{ return ViewModel->IsSummoningSupported() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked(this, &SExternalSandboxActiveOverlay::OnSummonClicked) ] ] ] ]
67 Вызывает SetVisibility(TAttribute<EVisibility>::CreateLambda([this] { return ViewModel->IsExternalSandboxActive() ? EVisibility::Visible : EVisibility::Collapsed; }))
```

<a id="sym-158379"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::Construct::__anon99a5fd320102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.cpp, строка 59 · function

```
UE::FileSandboxUI::SExternalSandboxActiveOverlay::Construct::__anon99a5fd320102
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Возвращает ViewModel->IsSummoningSupported() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-158380"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::Construct::__anon99a5fd320202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.cpp, строка 68 · function

```
UE::FileSandboxUI::SExternalSandboxActiveOverlay::Construct::__anon99a5fd320202
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Возвращает ViewModel->IsExternalSandboxActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-158381"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetTitleText

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.cpp, строка 73 · function

```
FText UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetTitleText() const
```

Возвращает результат ViewModel->GetExternalSandboxActiveText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ViewModel->GetExternalSandboxActiveText()
```

<a id="sym-158382"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetSummonButtonLabel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.cpp, строка 78 · function

```
FText UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetSummonButtonLabel() const
```

AST · строки 78–81

```
80 Возвращает FText::Format(LOCTEXT("SummonUI.Label", "Go to {0}"), ViewModel->GetSummonActionLabel())
```

<a id="sym-158383"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::OnSummonClicked

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.cpp, строка 83 · function

```
FReply UE::FileSandboxUI::SExternalSandboxActiveOverlay::OnSummonClicked()
```

AST · строки 83–87

```
85 Вызывает ViewModel->SummonSandboxOwnerUI()
86 Возвращает FReply::Handled()
```

<a id="sym-158384"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.h, строка 20 · function

```
UE::FileSandboxUI::SExternalSandboxActiveOverlay::SLATE_BEGIN_ARGS(SExternalSandboxActiveOverlay)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-158385"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::SLATE_END_ARGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.h, строка 21 · prototype

```
UE::FileSandboxUI::SExternalSandboxActiveOverlay::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-158386"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetTitleText

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.h, строка 30 · prototype

```
FText UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetTitleText() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158381)

<a id="sym-158387"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetSummonButtonLabel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.h, строка 31 · prototype

```
FText UE::FileSandboxUI::SExternalSandboxActiveOverlay::GetSummonButtonLabel() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158382)

<a id="sym-158388"></a>

## UE::FileSandboxUI::SExternalSandboxActiveOverlay::OnSummonClicked

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/EntryPoint/Widgets/SExternalSandboxActiveOverlay.h, строка 32 · prototype

```
FReply UE::FileSandboxUI::SExternalSandboxActiveOverlay::OnSummonClicked()
```

[Разбор связанной реализации](symbols-0159.md#sym-158383)

<a id="sym-158389"></a>

## UE::FileSandboxUI::FFileSandboxStyle::Get

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxStyle.cpp, строка 10 · function

```
FFileSandboxStyle & UE::FileSandboxUI::FFileSandboxStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FFileSandboxStyle Style;
13 Возвращает Style
```

<a id="sym-158390"></a>

## UE::FileSandboxUI::FFileSandboxStyle::FFileSandboxStyle

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxStyle.cpp, строка 16 · function

```
UE::FileSandboxUI::FFileSandboxStyle::FFileSandboxStyle()
```

AST · строки 16–27

```
17 Инициализирует — : FSlateStyleSet("FileSandboxStyle")
19 Объявляет — const FString PluginContentDir = FPaths::EnginePluginsDir() / TEXT("Developer") / TEXT("Sandbox") / TEXT("FileSandboxCore") / TEXT("Content");
20 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate");
21 Вызывает SetContentRoot(PluginContentDir)
22 Вызывает SetCoreContentRoot(EngineEditorSlateDir)
24 Вызывает Set("FileSandbox.TranslucentBackground", new FSlateColorBrush(FLinearColor(0.f, 0.f, 0.f, 0.6f)))
26 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-158391"></a>

## UE::FileSandboxUI::FFileSandboxStyle::~FFileSandboxStyle

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxStyle.cpp, строка 29 · function

```
UE::FileSandboxUI::FFileSandboxStyle::~FFileSandboxStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-158392"></a>

## UE::FileSandboxUI::FFileSandboxStyle::Get

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxStyle.h, строка 17 · prototype

```
FFileSandboxStyle & UE::FileSandboxUI::FFileSandboxStyle::Get()
```

[Разбор связанной реализации](symbols-0159.md#sym-158389)

<a id="sym-158393"></a>

## UE::FileSandboxUI::FFileSandboxStyle::FFileSandboxStyle

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxStyle.h, строка 19 · prototype

```
UE::FileSandboxUI::FFileSandboxStyle::FFileSandboxStyle()
```

[Разбор связанной реализации](symbols-0159.md#sym-158390)

<a id="sym-158394"></a>

## UE::FileSandboxUI::FFileSandboxUIModule::StartupModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxUIModule.cpp, строка 9 · function

```
void UE::FileSandboxUI::FFileSandboxUIModule::StartupModule()
```

AST · строки 9–12

```
11 Записывает в EntryPoints значение MakeUnique<FSandboxEntryPointManager>()
```

<a id="sym-158395"></a>

## UE::FileSandboxUI::FFileSandboxUIModule::ShutdownModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxUIModule.cpp, строка 14 · function

```
void UE::FileSandboxUI::FFileSandboxUIModule::ShutdownModule()
```

Передаёт управление EntryPoints.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает EntryPoints.Reset()
```

<a id="sym-158396"></a>

## UE::FileSandboxUI::FFileSandboxUIModule::StartupModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxUIModule.h, строка 16 · prototype

```
void UE::FileSandboxUI::FFileSandboxUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0159.md#sym-158394)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-158397"></a>

## UE::FileSandboxUI::FFileSandboxUIModule::ShutdownModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxUIModule.h, строка 17 · prototype

```
void UE::FileSandboxUI::FFileSandboxUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0159.md#sym-158395)

<a id="sym-158398"></a>

## UE::FileSandboxUI::FFileSandboxUIModule::GetEntryPointRegistry

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/FileSandboxUIModule.h, строка 21 · function

```
ISandboxEntryPointRegistry & UE::FileSandboxUI::FFileSandboxUIModule::GetEntryPointRegistry()
```

Границы Ctags · строки 21–21

```
21 Возвращает *EntryPoints.Get()
```

<a id="sym-158399"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::FSummaryPersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/Persist/Feedback/SummaryPersistFeedback.cpp, строка 10 · function

```
UE::FileSandboxUI::FSummaryPersistFeedback::FSummaryPersistFeedback(TConstArrayView<FString> InPersistedFiles,TConstArrayView<FileSandboxCore::ESandboxFileChange> InFileActions)
```

AST · строки 10–21

```
15 Вызывает check(InPersistedFiles.Num() == InFileActions.Num())
16 Цикл — for (int32 Index = 0; Index < InPersistedFiles.Num(); ++Index)
18   Объявляет — const FileSandboxCore::ESandboxFileChange Change = InFileActions[Index];
19   Вызывает FileActions.Add(FPaths::ConvertRelativePathToFull(InPersistedFiles[Index]), Change)
```

<a id="sym-158400"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/Persist/Feedback/SummaryPersistFeedback.cpp, строка 23 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

AST · строки 23–45

```
25 Объявляет — FString Abs = FPaths::ConvertRelativePathToFull(InFilename);
27 Объявляет — const FileSandboxCore::ESandboxFileChange* FileChange = FileActions.Find(Abs);
28 Если (ensure(FileChange))
30   Выбор ветви — switch (*FileChange)
32     Ветка FileSandboxCore::ESandboxFileChange::Added
33       Операция — ++Summary.Added
34       Выходит из ближайшего цикла или switch — break;
35     Ветка FileSandboxCore::ESandboxFileChange::Removed
36       Операция — ++Summary.Deleted
37       Выходит из ближайшего цикла или switch — break;
38     Ветка FileSandboxCore::ESandboxFileChange::Edited
39       Операция — ++Summary.Edited
40       Выходит из ближайшего цикла или switch — break;
41     Ветка FileSandboxCore::ESandboxFileChange::None
41       Операция — [[fallthrough]];
42     Ветка default
42       Вызывает ensure(false)
```

<a id="sym-158401"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Private/Persist/Feedback/SummaryPersistFeedback.cpp, строка 47 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError(const TCHAR * InToFilename)
```

AST · строки 47–51

```
49 Объявляет — FString Abs = FPaths::ConvertRelativePathToFull(InToFilename);
50 Вызывает Summary.FailedFiles.Emplace(MoveTemp(Abs))
```

<a id="sym-158402"></a>

## UE::FileSandboxUI::MakeExternalSandboxActiveOverlay

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/EntryPointWidgetFactory.h, строка 18 · prototype

```
UE_API TSharedRef<SWidget> UE::FileSandboxUI::MakeExternalSandboxActiveOverlay(const TSharedRef<IExternalSandboxActiveViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158352)

Комментарий исходника

```
@return Widget to overlay your UI with when you want to tell the user that a sandbox owned by another editor system is blocking your feature.
```

<a id="sym-158403"></a>

## UE::FileSandboxUI::MakeExternalSandboxActiveViewModel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/EntryPointWidgetFactory.h, строка 21 · prototype

```
UE_API TSharedRef<IExternalSandboxActiveViewModel> UE::FileSandboxUI::MakeExternalSandboxActiveViewModel(const TSharedRef<ISandboxEntryPoint> & InOwningEntryPoint)
```

[Разбор связанной реализации](symbols-0159.md#sym-158353)

Комментарий исходника

```
@return A view model for the entry point.
```

<a id="sym-158404"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::IsExternalSandboxActive

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 19 · prototype

```
bool UE::FileSandboxUI::IExternalSandboxActiveViewModel::IsExternalSandboxActive() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158405"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::SummonSandboxOwnerUI

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 22 · prototype

```
void UE::FileSandboxUI::IExternalSandboxActiveViewModel::SummonSandboxOwnerUI() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158406"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::IsSummoningSupported

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 24 · prototype

```
bool UE::FileSandboxUI::IExternalSandboxActiveViewModel::IsSummoningSupported() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158407"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::GetSummonActionLabel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 26 · prototype

```
FText UE::FileSandboxUI::IExternalSandboxActiveViewModel::GetSummonActionLabel() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158408"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::GetExternalSandboxActiveText

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 29 · prototype

```
FText UE::FileSandboxUI::IExternalSandboxActiveViewModel::GetExternalSandboxActiveText() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158409"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::OnVisibilityChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 32 · prototype

```
FSimpleMulticastDelegate & UE::FileSandboxUI::IExternalSandboxActiveViewModel::OnVisibilityChanged()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158410"></a>

## UE::FileSandboxUI::IExternalSandboxActiveViewModel::~IExternalSandboxActiveViewModel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/IExternalSandboxActiveViewModel.h, строка 34 · prototype

```
UE::FileSandboxUI::IExternalSandboxActiveViewModel::~IExternalSandboxActiveViewModel()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158411"></a>

## UE::FileSandboxUI::ISandboxEntryPoint::SummonProviderUI

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPoint.h, строка 17 · prototype

```
void UE::FileSandboxUI::ISandboxEntryPoint::SummonProviderUI()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158412"></a>

## UE::FileSandboxUI::ISandboxEntryPoint::GetEntryPointLabel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPoint.h, строка 23 · prototype

```
FText UE::FileSandboxUI::ISandboxEntryPoint::GetEntryPointLabel() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158413"></a>

## UE::FileSandboxUI::ISandboxEntryPoint::OwnsSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPoint.h, строка 26 · prototype

```
bool UE::FileSandboxUI::ISandboxEntryPoint::OwnsSandbox(const FileSandboxCore::ISandboxInstance & InSandbox) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158414"></a>

## UE::FileSandboxUI::ISandboxEntryPoint::~ISandboxEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPoint.h, строка 28 · prototype

```
UE::FileSandboxUI::ISandboxEntryPoint::~ISandboxEntryPoint()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158415"></a>

## UE::FileSandboxUI::ISandboxEntryPointRegistry::RegisterEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPointRegistry.h, строка 20 · prototype

```
void UE::FileSandboxUI::ISandboxEntryPointRegistry::RegisterEntryPoint(const TSharedRef<ISandboxEntryPoint> & InEntryPoint)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158416"></a>

## UE::FileSandboxUI::ISandboxEntryPointRegistry::UnregisterEntryPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPointRegistry.h, строка 22 · prototype

```
void UE::FileSandboxUI::ISandboxEntryPointRegistry::UnregisterEntryPoint(const TSharedRef<ISandboxEntryPoint> & InEntryPoint)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158417"></a>

## UE::FileSandboxUI::ISandboxEntryPointRegistry::FindOwnerOfActiveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPointRegistry.h, строка 25 · prototype

```
TSharedPtr<ISandboxEntryPoint> UE::FileSandboxUI::ISandboxEntryPointRegistry::FindOwnerOfActiveSandbox() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158418"></a>

## UE::FileSandboxUI::ISandboxEntryPointRegistry::OnEntryPointsChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPointRegistry.h, строка 28 · prototype

```
FSimpleMulticastDelegate & UE::FileSandboxUI::ISandboxEntryPointRegistry::OnEntryPointsChanged()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158419"></a>

## UE::FileSandboxUI::ISandboxEntryPointRegistry::~ISandboxEntryPointRegistry

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/EntryPoint/ISandboxEntryPointRegistry.h, строка 30 · prototype

```
UE::FileSandboxUI::ISandboxEntryPointRegistry::~ISandboxEntryPointRegistry()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158420"></a>

## UE::FileSandboxUI::IFileSandboxUIModule::Get

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/IFileSandboxUIModule.h, строка 22 · function

```
IFileSandboxUIModule & UE::FileSandboxUI::IFileSandboxUIModule::Get()
```

Границы Ctags · строки 22–22

```
22 Возвращает FModuleManager::LoadModuleChecked<IFileSandboxUIModule>("FileSandboxUI")
```

<a id="sym-158421"></a>

## UE::FileSandboxUI::IFileSandboxUIModule::IsAvailable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/IFileSandboxUIModule.h, строка 29 · function

```
bool UE::FileSandboxUI::IFileSandboxUIModule::IsAvailable()
```

AST · строки 29–29

```
29 Возвращает FModuleManager::Get().IsModuleLoaded("FileSandboxUI")
```

<a id="sym-158422"></a>

## UE::FileSandboxUI::IFileSandboxUIModule::GetEntryPointRegistry

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/IFileSandboxUIModule.h, строка 32 · prototype

```
ISandboxEntryPointRegistry & UE::FileSandboxUI::IFileSandboxUIModule::GetEntryPointRegistry()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158423"></a>

## UE::FileSandboxUI::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 12 · prototype

```
UE::FileSandboxUI::DECLARE_DELEGATE_RetVal_OneParam(FText,FFormatPathDelegate,const TCHAR * InFileName)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FFormatPathDelegate,const TCHAR * InFileName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-158424"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::FSlowTaskPersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 28 · function

```
UE::FileSandboxUI::FSlowTaskPersistFeedback::FSlowTaskPersistFeedback(int32 InNumFilesToPersist,FFormatPathDelegate InFormatPath=FFormatPathDelegate ())
```

AST · строки 28–31

```
29 Инициализирует — : SlowTask(InNumFilesToPersist) , FormatPathDelegate(InFormatPath)
31 Пустое тело функции.
```

<a id="sym-158425"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::StartFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 34 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::StartFile(const TCHAR * InFilename)
```

AST · строки 34–43

```
36 Объявляет — const FText Text = FormatPathDelegate.IsBound() ? FormatPathDelegate.Execute(InFilename) : FText::Format( NSLOCTEXT("FProgressBarPersistFeedback", "PersistFileFmt", "Persisting {0}"), FText::AsCultureInvariant(FPaths::GetBaseFilename(InFilename)) );
42 Вызывает SlowTask.EnterProgressFrame(1, Text)
```

<a id="sym-158426"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 44 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-158427"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_CheckoutNotAllowed

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 45 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_CheckoutNotAllowed(const TCHAR * InFilename)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-158428"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_Checkout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 46 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_Checkout(const TCHAR * InFilename)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-158429"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_Revert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 47 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_Revert(const TCHAR * InFilename)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-158430"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_MarkForAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 48 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_MarkForAdd(const TCHAR * InFilename)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-158431"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_DeleteSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 49 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_DeleteSCC(const TCHAR * InFilename)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-158432"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_MakeWritable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 50 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_MakeWritable(const TCHAR * InFilename)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-158433"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 51 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_MoveFile(const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-158434"></a>

## UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SlowTaskPersistFeedback.h, строка 52 · function

```
void UE::FileSandboxUI::FSlowTaskPersistFeedback::HandleError_DeleteFile(const TCHAR * InFilename)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-158435"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::FSummaryPersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 28 · prototype

```
UE_API UE::FileSandboxUI::FSummaryPersistFeedback::FSummaryPersistFeedback(TConstArrayView<FString> InPersistedFiles,TConstArrayView<FileSandboxCore::ESandboxFileChange> InFileActions)
```

[Разбор связанной реализации](symbols-0159.md#sym-158399)

<a id="sym-158436"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::FSummaryPersistFeedback

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 33 · function

```
UE_API UE::FileSandboxUI::FSummaryPersistFeedback::FSummaryPersistFeedback(const FileSandboxCore::FGatheredFileChanges & InChanges)
```

Границы Ctags · строки 33–35

```
35 Пустое тело функции.
```

<a id="sym-158437"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::StartFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 38 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::StartFile(const TCHAR * InFilename)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-158438"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 39 · prototype

```
UE_API void UE::FileSandboxUI::FSummaryPersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0159.md#sym-158400)

<a id="sym-158439"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_CheckoutNotAllowed

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 40 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_CheckoutNotAllowed(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает HandleError(InFilename)
```

<a id="sym-158440"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_Checkout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 41 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_Checkout(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает HandleError(InFilename)
```

<a id="sym-158441"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_Revert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 42 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_Revert(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает HandleError(InFilename)
```

<a id="sym-158442"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_MarkForAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 43 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_MarkForAdd(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает HandleError(InFilename)
```

<a id="sym-158443"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_DeleteSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 44 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_DeleteSCC(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает HandleError(InFilename)
```

<a id="sym-158444"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_MakeWritable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 45 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_MakeWritable(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает HandleError(InFilename)
```

<a id="sym-158445"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 46 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_MoveFile(const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

Передаёт управление HandleError с аргументами InToFilename. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает HandleError(InToFilename)
```

<a id="sym-158446"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 47 · function

```
void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError_DeleteFile(const TCHAR * InFilename)
```

Передаёт управление HandleError с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает HandleError(InFilename)
```

<a id="sym-158447"></a>

## UE::FileSandboxUI::FSummaryPersistFeedback::HandleError

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/Public/Persist/Feedback/SummaryPersistFeedback.h, строка 52 · prototype

```
UE_API void UE::FileSandboxUI::FSummaryPersistFeedback::HandleError(const TCHAR * InToFilename)
```

[Разбор связанной реализации](symbols-0159.md#sym-158401)

<a id="sym-158448"></a>

## UE::SandboxedEditing::BrowserDetail::MakeSandboxColumns

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 26 · function

```
void UE::SandboxedEditing::BrowserDetail::MakeSandboxColumns(const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel,TMap<FName,TSharedRef<ISandboxColumnBehavior>> & OutBehaviors,TMap<FName,TSharedRef<ISandboxColumnWidgetFactory>> & OutFactories)
```

AST · строки 26–49

```
31 Объявляет — const TSharedRef<FNameSandboxColumn> Name = MakeShared<FNameSandboxColumn>(InControlsViewModel);
32 Объявляет — const TSharedRef<FDescriptionSandboxColumn> Description = MakeShared<FDescriptionSandboxColumn>();
33 Объявляет — const TSharedRef<FVersionSandboxColumn> Version = MakeShared<FVersionSandboxColumn>();
34 Объявляет — const TSharedRef<FLastModifiedSandboxColumn> LastModified = MakeShared<FLastModifiedSandboxColumn>();
35 Записывает в OutBehaviors значение TMap<FName, TSharedRef<ISandboxColumnBehavior>> { { NameSandboxColumn, Name }, { DescriptionSandboxColumn, Description }, { VersionSandboxNameColumn, Version }, { LastModifiedSandboxColumn, LastModified } }
42 Записывает в OutFactories значение TMap<FName, TSharedRef<ISandboxColumnWidgetFactory>> { { NameSandboxColumn, Name }, { DescriptionSandboxColumn, Description }, { VersionSandboxNameColumn, Version }, { LastModifiedSandboxColumn, LastModified } }
```

<a id="sym-158449"></a>

## UE::SandboxedEditing::BrowserDetail::MakeSandboxColumnRegistry

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 51 · function

```
FSandboxColumnRegistry UE::SandboxedEditing::BrowserDetail::MakeSandboxColumnRegistry(const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

AST · строки 51–56

```
53 Объявляет — FSandboxColumnRegistry Registry;
54 Вызывает MakeSandboxColumns(InControlsViewModel, Registry.ColumnBehaviors, Registry.ColumnFactories)
55 Возвращает Registry
```

<a id="sym-158450"></a>

## UE::SandboxedEditing::FBrowserFeature::FBrowserFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 59 · function

```
UE::SandboxedEditing::FBrowserFeature::FBrowserFeature(const TSharedRef<FSandboxSystemModel> & InSandboxModel,const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & InExternalSandboxViewModel)
```

AST · строки 59–64

```
63 Инициализирует — : FBrowserFeature(InSandboxModel, InExternalSandboxViewModel, MakeShared<FSandboxControlsViewModel>(InSandboxModel))
64 Пустое тело функции.
```

<a id="sym-158451"></a>

## UE::SandboxedEditing::FBrowserFeature::FBrowserFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 66 · function

```
UE::SandboxedEditing::FBrowserFeature::FBrowserFeature(const TSharedRef<FSandboxSystemModel> & InSandboxModel,const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & InExternalSandboxViewModel,const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

AST · строки 66–80

```
71 Инициализирует — : SandboxModel(InSandboxModel) , SandboxColumns(BrowserDetail::MakeSandboxColumnRegistry(InControlsViewModel)) , BrowserFileActionColumns(GetColumnsForBrowser()) , ActiveFileActionColumns(GetColumnsForActiveSandbox()) , ViewModels(SandboxColumns, BrowserFileActionColumns, ActiveFileActionColumns, SandboxModel, InExternalSandboxViewModel, InControlsViewModel) , Views(ViewModels.ControlsViewModel, ViewModels.PersistViewModel, ViewModels.LeaveViewModel) , CommandBindings(MakeShared<FBrowserCommandBindings>(ViewModels))
79 Вызывает RegisterTabSpawner()
```

<a id="sym-158452"></a>

## UE::SandboxedEditing::FBrowserFeature::~FBrowserFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 82 · function

```
UE::SandboxedEditing::FBrowserFeature::~FBrowserFeature()
```

Передаёт управление UnregisterTabSpawner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает UnregisterTabSpawner()
```

<a id="sym-158453"></a>

## UE::SandboxedEditing::FBrowserFeature::SummonUI

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 87 · function

```
void UE::SandboxedEditing::FBrowserFeature::SummonUI() const
```

AST · строки 87–90

```
89 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(BrowserDetail::SandboxedEditingTabName.Resolve())
```

<a id="sym-158454"></a>

## UE::SandboxedEditing::FBrowserFeature::RegisterTabSpawner

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 94 · function

```
void UE::SandboxedEditing::FBrowserFeature::RegisterTabSpawner()
```

AST · строки 94–107

```
96 Объявляет — FTabSpawnerEntry& BrowserSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner( BrowserDetail::SandboxedEditingTabName, FOnSpawnTab::CreateRaw(this, &FBrowserFeature::SpawnBrowserTab) );
100 Вызывает BrowserSpawnerEntry .SetIcon(FSlateIcon(FSandboxedEditingStyle::Get().GetStyleSetName(), TEXT("SandboxedEditing.Browser.Icon"))) .SetDisplayName(LOCTEXT("BrowserTabTitle", "Sandboxes")) .SetTooltipText(LOCTEXT("BrowserTooltipText", "Open the Sandbox browser")) .SetMenuType(ETabSpawnerMenuType::Enabled)
106 Вызывает BrowserSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory())
```

<a id="sym-158455"></a>

## UE::SandboxedEditing::FBrowserFeature::UnregisterTabSpawner

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 109 · function

```
void UE::SandboxedEditing::FBrowserFeature::UnregisterTabSpawner()
```

AST · строки 109–112

```
111 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(BrowserDetail::SandboxedEditingTabName)
```

<a id="sym-158456"></a>

## UE::SandboxedEditing::FBrowserFeature::SpawnBrowserTab

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.cpp, строка 114 · function

```
TSharedRef<SDockTab> UE::SandboxedEditing::FBrowserFeature::SpawnBrowserTab(const FSpawnTabArgs & InArgs)
```

AST · строки 114–125

```
116 Возвращает SNew(SDockTab) .TabRole(NomadTab) [ SNew(SSandboxedEditingRoot, ViewModels) .CommandList(CommandBindings->GetCommandList()) .SandboxColumnFactories(SandboxColumns.ColumnFactories) .BrowserFileActionsColumnFactories(BrowserFileActionColumns.ColumnFactories) .ActiveFileStateColumnsFactories(ActiveFileActionColumns.ColumnFactories) ]
```

<a id="sym-158457"></a>

## UE::SandboxedEditing::FBrowserFeature::FBrowserFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 33 · prototype

```
UE::SandboxedEditing::FBrowserFeature::FBrowserFeature(const TSharedRef<FSandboxSystemModel> & InSandboxModel,const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & InExternalSandboxViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158450)

Комментарий исходника

```
@param InSandboxModel Model that interacts with the core sandbox system.
@param InExternalSandboxViewModel View model to let us know when an external sandbox is active.
```

<a id="sym-158458"></a>

## UE::SandboxedEditing::FBrowserFeature::~FBrowserFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 37 · prototype

```
UE::SandboxedEditing::FBrowserFeature::~FBrowserFeature()
```

[Разбор связанной реализации](symbols-0159.md#sym-158452)

<a id="sym-158459"></a>

## UE::SandboxedEditing::FBrowserFeature::SummonUI

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 40 · prototype

```
void UE::SandboxedEditing::FBrowserFeature::SummonUI() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158453)

Комментарий исходника

```
Summons the browser tab.
```

<a id="sym-158460"></a>

## UE::SandboxedEditing::FBrowserFeature::FBrowserFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 62 · prototype

```
UE::SandboxedEditing::FBrowserFeature::FBrowserFeature(const TSharedRef<FSandboxSystemModel> & InSandboxModel,const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & InExternalSandboxViewModel,const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158451)

<a id="sym-158461"></a>

## UE::SandboxedEditing::FBrowserFeature::RegisterTabSpawner

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 68 · prototype

```
void UE::SandboxedEditing::FBrowserFeature::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0159.md#sym-158454)

<a id="sym-158462"></a>

## UE::SandboxedEditing::FBrowserFeature::UnregisterTabSpawner

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 69 · prototype

```
void UE::SandboxedEditing::FBrowserFeature::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0159.md#sym-158455)

<a id="sym-158463"></a>

## UE::SandboxedEditing::FBrowserFeature::SpawnBrowserTab

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/BrowserFeature.h, строка 70 · prototype

```
TSharedRef<SDockTab> UE::SandboxedEditing::FBrowserFeature::SpawnBrowserTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0159.md#sym-158456)

<a id="sym-158464"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::FBrowserCommandBindings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.cpp, строка 13 · function

```
UE::SandboxedEditing::FBrowserCommandBindings::FBrowserCommandBindings(const FBrowserViewModels & InViewModels)
```

AST · строки 13–33

```
14 Инициализирует — : ControlsViewModel(InViewModels.ControlsViewModel) , LeaveSandboxViewModel(InViewModels.LeaveViewModel) , PersistViewModel(InViewModels.PersistViewModel) , CommandList(MakeShared<FUICommandList>())
19 Объявляет — FBrowserCommands& BrowserCommands = FBrowserCommands::Get();
20 Вызывает CommandList->MapAction(BrowserCommands.CreateNewSandbox, FExecuteAction::CreateSP(ControlsViewModel, &FSandboxControlsViewModel::StartCreationWorkflow), FCanExecuteAction::CreateSP(ControlsViewModel, &FSandboxControlsViewModel::CanStartCreationWorkflow) )
24 Вызывает CommandList->MapAction(BrowserCommands.Cancel, FExecuteAction::CreateRaw(this, &FBrowserCommandBindings::HandleCancel))
25 Вызывает CommandList->MapAction(BrowserCommands.LeaveSandbox, FExecuteAction::CreateRaw(this, &FBrowserCommandBindings::HandleLeaveSandbox), FCanExecuteAction::CreateRaw(this, &FBrowserCommandBindings::CanLeaveSandbox) )
29 Вызывает CommandList->MapAction(BrowserCommands.PersistSandbox, FExecuteAction::CreateRaw(this, &FBrowserCommandBindings::HandlePersistSandbox), FCanExecuteAction::CreateRaw(this, &FBrowserCommandBindings::CanPersistSandbox) )
```

<a id="sym-158465"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::HandleCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.cpp, строка 35 · function

```
void UE::SandboxedEditing::FBrowserCommandBindings::HandleCancel() const
```

Передаёт управление ControlsViewModel->CancelWorkflows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ControlsViewModel->CancelWorkflows()
```

<a id="sym-158466"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::HandleLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.cpp, строка 40 · function

```
void UE::SandboxedEditing::FBrowserCommandBindings::HandleLeaveSandbox()
```

AST · строки 40–46

```
42 Если (CanLeaveSandbox())
44   Вызывает LeaveSandboxViewModel->LeaveSandbox()
```

<a id="sym-158467"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::CanLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.cpp, строка 48 · function

```
bool UE::SandboxedEditing::FBrowserCommandBindings::CanLeaveSandbox()
```

Возвращает результат LeaveSandboxViewModel->CanLeaveSandbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LeaveSandboxViewModel->CanLeaveSandbox()
```

<a id="sym-158468"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::HandlePersistSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.cpp, строка 53 · function

```
void UE::SandboxedEditing::FBrowserCommandBindings::HandlePersistSandbox()
```

Передаёт управление PersistViewModel->StartPersistWorkflowForActiveSandbox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает PersistViewModel->StartPersistWorkflowForActiveSandbox()
```

<a id="sym-158469"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::CanPersistSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.cpp, строка 58 · function

```
bool UE::SandboxedEditing::FBrowserCommandBindings::CanPersistSandbox()
```

Возвращает результат PersistViewModel->CanStartPersistWorkflowForActiveSandbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает PersistViewModel->CanStartPersistWorkflowForActiveSandbox()
```

<a id="sym-158470"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::FBrowserCommandBindings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 22 · prototype

```
UE::SandboxedEditing::FBrowserCommandBindings::FBrowserCommandBindings(const FBrowserViewModels & InViewModels)
```

[Разбор связанной реализации](symbols-0159.md#sym-158464)

<a id="sym-158471"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::GetCommandList

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 24 · function

```
const TSharedRef<FUICommandList> & UE::SandboxedEditing::FBrowserCommandBindings::GetCommandList() const
```

Границы Ctags · строки 24–24

```
24 Возвращает CommandList
```

<a id="sym-158472"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::HandleCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 42 · prototype

```
void UE::SandboxedEditing::FBrowserCommandBindings::HandleCancel() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158465)

Комментарий исходника

```
Cancels any active operation, such as renaming or creating a sandbox.
```

<a id="sym-158473"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::HandleLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 44 · prototype

```
void UE::SandboxedEditing::FBrowserCommandBindings::HandleLeaveSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158466)

<a id="sym-158474"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::CanLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 45 · prototype

```
bool UE::SandboxedEditing::FBrowserCommandBindings::CanLeaveSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158467)

<a id="sym-158475"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::HandlePersistSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 47 · prototype

```
void UE::SandboxedEditing::FBrowserCommandBindings::HandlePersistSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158468)

<a id="sym-158476"></a>

## UE::SandboxedEditing::FBrowserCommandBindings::CanPersistSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommandBindings.h, строка 48 · prototype

```
bool UE::SandboxedEditing::FBrowserCommandBindings::CanPersistSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158469)

<a id="sym-158477"></a>

## UE::SandboxedEditing::FBrowserCommands::FBrowserCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommands.cpp, строка 11 · function

```
UE::SandboxedEditing::FBrowserCommands::FBrowserCommands()
```

AST · строки 11–18

```
12 Инициализирует — : TCommands( TEXT("Browser"), LOCTEXT("Description", "Commands relevant to the sandbox browser"), NAME_None, FSandboxedEditingStyle::Get().GetStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-158478"></a>

## UE::SandboxedEditing::FBrowserCommands::RegisterCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommands.cpp, строка 20 · function

```
void UE::SandboxedEditing::FBrowserCommands::RegisterCommands()
```

AST · строки 20–30

```
22 Вызывает UI_COMMAND(CreateNewSandbox, "Create New Sandbox", "Creates a new sandbox", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(Cancel, "Cancel", "Cancel the current operation, such as renaming or creating a sandbox.", EUserInterfaceActionType::None, FInputChord(EKeys::Escape))
25 Вызывает UI_COMMAND(LeaveSandbox, "Leave Sandbox", "Leaves the current sandbox.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(PersistSandbox, "Persist Sandbox", "Persists the active sandbox.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ExportSandboxes, "Export", "Exports the sandboxes selected in the browser as zip archive.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(ImportSandboxes, "Import", "Imports sandboxes saved in zip archives.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-158479"></a>

## UE::SandboxedEditing::FBrowserCommands::FBrowserCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommands.h, строка 14 · prototype

```
UE::SandboxedEditing::FBrowserCommands::FBrowserCommands()
```

[Разбор связанной реализации](symbols-0159.md#sym-158477)

<a id="sym-158480"></a>

## UE::SandboxedEditing::FBrowserCommands::RegisterCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/BrowserCommands.h, строка 17 · prototype

```
void UE::SandboxedEditing::FBrowserCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0159.md#sym-158478)

Комментарий исходника

```
~ Begin TCommands Interface
```

<a id="sym-158481"></a>

## UE::SandboxedEditing::CommonMenuDetail::TransformSelectedItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 22 · function

```
TArray<FString> UE::SandboxedEditing::CommonMenuDetail::TransformSelectedItems(TSharedPtr<SFileStateListView> InListView)
```

AST · строки 22–31

```
24 Объявляет — const TArray<TSharedPtr<FFileStateItem>> SelectedItems = InListView->GetSelectedFiles();
25 Объявляет — TArray<FString> NonSandboxFiles;
26 Вызывает Algo::Transform(SelectedItems, NonSandboxFiles, [](const TSharedPtr<FFileStateItem>& InItem) { return InItem->NonSandboxFile; })
30 Возвращает NonSandboxFiles
```

<a id="sym-158482"></a>

## UE::SandboxedEditing::CommonMenuDetail::TransformSelectedItems::__anondeb0724b0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 27 · function

```
UE::SandboxedEditing::CommonMenuDetail::TransformSelectedItems::__anondeb0724b0102(const TSharedPtr<FFileStateItem>& InItem)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Возвращает InItem->NonSandboxFile
```

<a id="sym-158483"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::FFileStateCommandBindings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 34 · function

```
UE::SandboxedEditing::FFileStateCommandBindings::FFileStateCommandBindings(TAttribute<TOptional<FString>> InSelectedSandboxRootAttr,TAttribute<TArray<FString>> InSelectedFilePathsAttr)
```

AST · строки 34–39

```
35 Инициализирует — : SelectedSandboxRootAttr(MoveTemp(InSelectedSandboxRootAttr)) , SelectedFilePathsAttr(MoveTemp(InSelectedFilePathsAttr))
38 Вызывает BindCommands()
```

<a id="sym-158484"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::AppendMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 41 · function

```
void UE::SandboxedEditing::FFileStateCommandBindings::AppendMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 41–46

```
43 Вызывает InMenuBuilder.PushCommandList(CommandList)
44 Вызывает FileStateMenu::AppendMenu(InMenuBuilder)
45 Вызывает InMenuBuilder.PopCommandList()
```

<a id="sym-158485"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::BindCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 48 · function

```
void UE::SandboxedEditing::FFileStateCommandBindings::BindCommands()
```

AST · строки 48–65

```
50 Объявляет — FFileStateCommands Commands = FFileStateCommands::Get();
52 Вызывает CommandList->MapAction( Commands.BrowseToAsset, FExecuteAction::CreateRaw(this, &FFileStateCommandBindings::HandleBrowseToAsset), FCanExecuteAction::CreateRaw(this, &FFileStateCommandBindings::CanBrowseToAsset) )
57 Вызывает CommandList->MapAction( Commands.ShowRootInExplorer, FExecuteAction::CreateRaw(this, &FFileStateCommandBindings::HandleShowRootInExplorer) )
60 Вызывает CommandList->MapAction( Commands.ShowFileInExplorer, FExecuteAction::CreateRaw(this, &FFileStateCommandBindings::HandleShowFileInExplorer), FCanExecuteAction::CreateRaw(this, &FFileStateCommandBindings::CanShowFileInExplorer) )
```

<a id="sym-158486"></a>

## UE::SandboxedEditing::CommandDetails::GetAssetDataFromPaths

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 69 · function

```
TArray<FAssetData> UE::SandboxedEditing::CommandDetails::GetAssetDataFromPaths(const TArray<FString> & InAbsolutePaths)
```

AST · строки 69–86

```
71 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
73 Объявляет — TArray<FAssetData> Result;
74 Вызывает Result.Reserve(InAbsolutePaths.Num())
76 Перебор — for (const FString& AbsolutePath : InAbsolutePaths)
78   Объявляет — FString PackageName;
79   Если (FPackageName::TryConvertFilenameToLongPackageName(AbsolutePath, PackageName))
81     Вызывает AssetRegistry.GetAssetsByPackageName(FName(*PackageName), Result)
85 Возвращает Result
```

<a id="sym-158487"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::HandleBrowseToAsset

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 89 · function

```
void UE::SandboxedEditing::FFileStateCommandBindings::HandleBrowseToAsset() const
```

AST · строки 89–97

```
91 Объявляет — const TArray<FAssetData> Assets = CommandDetails::GetAssetDataFromPaths(SelectedFilePathsAttr.Get());
92 Если (!Assets.IsEmpty())
94   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
95   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-158488"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::CanBrowseToAsset

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 99 · function

```
bool UE::SandboxedEditing::FFileStateCommandBindings::CanBrowseToAsset() const
```

AST · строки 99–103

```
101 Объявляет — const TArray<FAssetData> Assets = CommandDetails::GetAssetDataFromPaths(SelectedFilePathsAttr.Get());
102 Возвращает !Assets.IsEmpty()
```

<a id="sym-158489"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::HandleShowRootInExplorer

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 105 · function

```
void UE::SandboxedEditing::FFileStateCommandBindings::HandleShowRootInExplorer() const
```

AST · строки 105–111

```
107 Если (const TOptional<FString> SandboxRoot = SelectedSandboxRootAttr.Get())
109   Вызывает FPlatformProcess::ExploreFolder(**SandboxRoot)
```

<a id="sym-158490"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::HandleShowFileInExplorer

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 113 · function

```
void UE::SandboxedEditing::FFileStateCommandBindings::HandleShowFileInExplorer() const
```

AST · строки 113–126

```
115 Объявляет — const TOptional<FString> SandboxRoot = SelectedSandboxRootAttr.Get();
116 Объявляет — const TArray<FString> SelectedPaths = SelectedFilePathsAttr.Get();
117 Если (!SandboxRoot || SelectedPaths.Num() != 1)
119   Завершает вызов без значения
122 Если (const TOptional<FString> NonSandboxPath = SandboxModel::GetSandboxPathFor(*SandboxRoot, SelectedPaths[0]))
124   Вызывает FPlatformProcess::ExploreFolder(**NonSandboxPath)
```

<a id="sym-158491"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::CanShowFileInExplorer

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.cpp, строка 128 · function

```
bool UE::SandboxedEditing::FFileStateCommandBindings::CanShowFileInExplorer() const
```

AST · строки 128–138

```
130 Объявляет — const TOptional<FString> SandboxRoot = SelectedSandboxRootAttr.Get();
131 Объявляет — const TArray<FString> SelectedPaths = SelectedFilePathsAttr.Get();
132 Если (!SandboxRoot || SelectedPaths.Num() != 1)
134   Возвращает false
137 Возвращает SandboxModel::GetSandboxPathFor(*SandboxRoot, SelectedPaths[0]).IsSet()
```

<a id="sym-158492"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::FFileStateCommandBindings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 26 · prototype

```
UE::SandboxedEditing::FFileStateCommandBindings::FFileStateCommandBindings(TAttribute<TOptional<FString>> InSelectedSandboxRootAttr,TAttribute<TArray<FString>> InSelectedFilePathsAttr)
```

[Разбор связанной реализации](symbols-0159.md#sym-158483)

<a id="sym-158493"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::AppendMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 31 · prototype

```
void UE::SandboxedEditing::FFileStateCommandBindings::AppendMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0159.md#sym-158484)

Комментарий исходника

```
Utility to append the commands to a menu builder.
```

<a id="sym-158494"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::BindCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 44 · prototype

```
void UE::SandboxedEditing::FFileStateCommandBindings::BindCommands()
```

[Разбор связанной реализации](symbols-0159.md#sym-158485)

Комментарий исходника

```
Binds the commands needed for the menu.
```

<a id="sym-158495"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::HandleBrowseToAsset

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 46 · prototype

```
void UE::SandboxedEditing::FFileStateCommandBindings::HandleBrowseToAsset() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158487)

<a id="sym-158496"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::CanBrowseToAsset

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 47 · prototype

```
bool UE::SandboxedEditing::FFileStateCommandBindings::CanBrowseToAsset() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158488)

<a id="sym-158497"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::HandleShowRootInExplorer

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 49 · prototype

```
void UE::SandboxedEditing::FFileStateCommandBindings::HandleShowRootInExplorer() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158489)

<a id="sym-158498"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::HandleShowFileInExplorer

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 51 · prototype

```
void UE::SandboxedEditing::FFileStateCommandBindings::HandleShowFileInExplorer() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158490)

<a id="sym-158499"></a>

## UE::SandboxedEditing::FFileStateCommandBindings::CanShowFileInExplorer

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommandBindings.h, строка 52 · prototype

```
bool UE::SandboxedEditing::FFileStateCommandBindings::CanShowFileInExplorer() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158491)

<a id="sym-158500"></a>

## UE::SandboxedEditing::FFileStateCommands::FFileStateCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommands.cpp, строка 11 · function

```
UE::SandboxedEditing::FFileStateCommands::FFileStateCommands()
```

AST · строки 11–18

```
12 Инициализирует — : TCommands( TEXT("FileState"), LOCTEXT("Description", "Commands relevant to the sandbox browser"), TEXT("Browser"), FSandboxedEditingStyle::Get().GetStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-158501"></a>

## UE::SandboxedEditing::FFileStateCommands::RegisterCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommands.cpp, строка 20 · function

```
void UE::SandboxedEditing::FFileStateCommands::RegisterCommands()
```

AST с фрагментами · строки 20–27

```
22 Вызывает UI_COMMAND(BrowseToAsset, "Browse to asset", "Shows this asset in the content browser.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(ShowRootInExplorer, "Show root sandbox folder", "Shows sandbox root directory in the system file manager.", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(ShowFileInExplorer, "Show sandbox file", "Shows the file's sandboxed counterpart in the system file manager.", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(PersistSelected, "Persist", "Open the persist dialogue with the currently selected files already pre-selected in the dialogue.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-158502"></a>

## UE::SandboxedEditing::FFileStateCommands::FFileStateCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommands.h, строка 14 · prototype

```
UE::SandboxedEditing::FFileStateCommands::FFileStateCommands()
```

[Разбор связанной реализации](symbols-0159.md#sym-158500)

<a id="sym-158503"></a>

## UE::SandboxedEditing::FFileStateCommands::RegisterCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Commands/FileStateActions/FileStateCommands.h, строка 17 · prototype

```
void UE::SandboxedEditing::FFileStateCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0159.md#sym-158501)

Комментарий исходника

```
~ Begin TCommands Interface
```

<a id="sym-158504"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::FActiveSandboxDetailsViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.cpp, строка 10 · function

```
UE::SandboxedEditing::FActiveSandboxDetailsViewModel::FActiveSandboxDetailsViewModel(const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FLeaveSandboxViewModel> & InLeaveSandboxViewModel)
```

AST · строки 10–16

```
14 Инициализирует — : Model(InModel) , LeaveSandboxViewModel(InLeaveSandboxViewModel)
16 Пустое тело функции.
```

<a id="sym-158505"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::LeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.cpp, строка 18 · function

```
void UE::SandboxedEditing::FActiveSandboxDetailsViewModel::LeaveSandbox()
```

Передаёт управление LeaveSandboxViewModel->LeaveSandbox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает LeaveSandboxViewModel->LeaveSandbox()
```

<a id="sym-158506"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::CanLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.cpp, строка 23 · function

```
bool UE::SandboxedEditing::FActiveSandboxDetailsViewModel::CanLeaveSandbox(FText * OutReason) const
```

Возвращает результат LeaveSandboxViewModel->CanLeaveSandbox с аргументами OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LeaveSandboxViewModel->CanLeaveSandbox(OutReason)
```

<a id="sym-158507"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.cpp, строка 28 · function

```
FString UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxName() const
```

Возвращает результат Model->GetActiveSandboxName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Model->GetActiveSandboxName()
```

<a id="sym-158508"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.cpp, строка 33 · function

```
FString UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxPath() const
```

Возвращает результат Model->GetActiveSandboxPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Model->GetActiveSandboxPath()
```

<a id="sym-158509"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::FActiveSandboxDetailsViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.h, строка 19 · prototype

```
UE::SandboxedEditing::FActiveSandboxDetailsViewModel::FActiveSandboxDetailsViewModel(const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FLeaveSandboxViewModel> & InLeaveSandboxViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158504)

<a id="sym-158510"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::LeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.h, строка 25 · prototype

```
void UE::SandboxedEditing::FActiveSandboxDetailsViewModel::LeaveSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158505)

Комментарий исходника

```
Leaves the active sandbox.
```

<a id="sym-158511"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::CanLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.h, строка 27 · prototype

```
bool UE::SandboxedEditing::FActiveSandboxDetailsViewModel::CanLeaveSandbox(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158506)

Комментарий исходника

```
@return Whether the sandbox can be left
```

<a id="sym-158512"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.h, строка 30 · prototype

```
FString UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxName() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158507)

Комментарий исходника

```
@return Name of the active sandbox.
```

<a id="sym-158513"></a>

## UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxDetailsViewModel.h, строка 32 · prototype

```
FString UE::SandboxedEditing::FActiveSandboxDetailsViewModel::GetSandboxPath() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158508)

Комментарий исходника

```
@return Path to active sandbox root.
```

<a id="sym-158514"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::FActiveSandboxTrackerViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.cpp, строка 9 · function

```
UE::SandboxedEditing::FActiveSandboxTrackerViewModel::FActiveSandboxTrackerViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 9–14

```
10 Инициализирует — : Model(InModel)
12 Вызывает Model->OnLoadSandbox().AddRaw(this, &FActiveSandboxTrackerViewModel::HandleSandboxedLoaded)
13 Вызывает Model->OnLeaveSandbox().AddRaw(this, &FActiveSandboxTrackerViewModel::HandleSandboxLeft)
```

<a id="sym-158515"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::~FActiveSandboxTrackerViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.cpp, строка 16 · function

```
UE::SandboxedEditing::FActiveSandboxTrackerViewModel::~FActiveSandboxTrackerViewModel()
```

AST · строки 16–20

```
18 Вызывает Model->OnLoadSandbox().RemoveAll(this)
19 Вызывает Model->OnLeaveSandbox().RemoveAll(this)
```

<a id="sym-158516"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HasActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.cpp, строка 22 · function

```
bool UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HasActiveSandbox() const
```

Возвращает результат Model->HasActiveSandbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Model->HasActiveSandbox()
```

<a id="sym-158517"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxedLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.cpp, строка 27 · function

```
void UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxedLoaded()
```

Передаёт управление OnLoadSandboxDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает OnLoadSandboxDelegate.Broadcast()
```

<a id="sym-158518"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.cpp, строка 32 · function

```
void UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxLeft()
```

Передаёт управление OnLeaveSandboxDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает OnLeaveSandboxDelegate.Broadcast()
```

<a id="sym-158519"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::FActiveSandboxTrackerViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 19 · prototype

```
UE::SandboxedEditing::FActiveSandboxTrackerViewModel::FActiveSandboxTrackerViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158514)

<a id="sym-158520"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::~FActiveSandboxTrackerViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 20 · prototype

```
UE::SandboxedEditing::FActiveSandboxTrackerViewModel::~FActiveSandboxTrackerViewModel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158515)

<a id="sym-158521"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HasActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 23 · prototype

```
bool UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HasActiveSandbox() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158516)

Комментарий исходника

```
@return Whether there is an active sandbox
```

<a id="sym-158522"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::OnLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 26 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FActiveSandboxTrackerViewModel::OnLoadSandbox()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnLoadSandboxDelegate
```

<a id="sym-158523"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::OnLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 28 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FActiveSandboxTrackerViewModel::OnLeaveSandbox()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnLeaveSandboxDelegate
```

<a id="sym-158524"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxedLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 41 · prototype

```
void UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxedLoaded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158517)

Комментарий исходника

```
Creates the view model and invokes OnLoadSandboxDelegate.
```

<a id="sym-158525"></a>

## UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Active/ActiveSandboxTrackerViewModel.h, строка 43 · prototype

```
void UE::SandboxedEditing::FActiveSandboxTrackerViewModel::HandleSandboxLeft()
```

[Разбор связанной реализации](symbols-0159.md#sym-158518)

Комментарий исходника

```
Cleans up the view model and invokes OnLeaveSandboxDelegate.
```

<a id="sym-158526"></a>

## UE::SandboxedEditing::FBrowserViewModels::FBrowserViewModels

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/BrowserViewModels.h, строка 66 · function

```
UE::SandboxedEditing::FBrowserViewModels::FBrowserViewModels(const FSandboxColumnRegistry & InSandboxColumns,const FFileStateColumnRegistry & InBrowserFileActionColumns,const FFileStateColumnRegistry & InActiveFileActionColumns,const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & InExternalSandboxViewModel,const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

AST · строки 66–87

```
74 Инициализирует — : FilterSandboxViewModel(MakeShared<FFilterSandboxViewModel>(InSandboxColumns.GetBehaviorArray())) , ListViewModel(MakeShared<FSandboxListViewModel>(InModel, FilterSandboxViewModel, InSandboxColumns.ColumnBehaviors)) , FilterUnloadedSandboxFileStateViewModel(MakeShared<FFilterFileStateViewModel>(InBrowserFileActionColumns.ToBehaviorArray())) , UnloadedSandboxFileStateViewModel(MakeShared<FUnloadedSandboxFileStateViewModel>(InModel, FilterUnloadedSandboxFileStateViewModel, InBrowserFileActionColumns.ColumnBehaviors)) , FilterActiveSandboxFileStateViewModel(MakeShared<FFilterFileStateViewModel>(InActiveFileActionColumns.ToBehaviorArray())) , ActiveSandboxFileStateViewModel(MakeShared<FActiveSandboxFileStateViewModel>(InModel, FilterActiveSandboxFileStateViewModel, InActiveFileActionColumns.ColumnBehaviors)) , ControlsViewModel(InControlsViewModel) , MetaDataViewModel(MakeShared<FSandboxMetaDataViewModel>(InModel)) , PersistViewModel(MakeShared<FPersistSandboxViewModel>(InModel)) , LeaveViewModel(MakeShared<FLeaveSandboxViewModel>(InModel, PersistViewModel)) , ActiveSandboxTrackerViewModel(MakeShared<FActiveSandboxTrackerViewModel>(InModel)) , ActiveSandboxDetailsViewModel(MakeShared<FActiveSandboxDetailsViewModel>(InModel, LeaveViewModel)) , ExternalSandboxViewModel(InExternalSandboxViewModel)
87 Пустое тело функции.
```

<a id="sym-158527"></a>

## UE::SandboxedEditing::ISearchableColumnBehavior::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Columns/ISearchableColumnBehavior.h, строка 16 · prototype

```
void UE::SandboxedEditing::ISearchableColumnBehavior::PopulateSearchTerms(const TRowData & InRowData,TArray<FString> & OutSearchTerms) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158528"></a>

## UE::SandboxedEditing::ISearchableColumnBehavior::~ISearchableColumnBehavior

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Columns/ISearchableColumnBehavior.h, строка 18 · prototype

```
UE::SandboxedEditing::ISearchableColumnBehavior::~ISearchableColumnBehavior()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158529"></a>

## UE::SandboxedEditing::ISortableColumnBehavior::CanSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Columns/ISortableColumnBehavior.h, строка 16 · prototype

```
bool UE::SandboxedEditing::ISortableColumnBehavior::CanSort() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158530"></a>

## UE::SandboxedEditing::ISortableColumnBehavior::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Columns/ISortableColumnBehavior.h, строка 25 · prototype

```
bool UE::SandboxedEditing::ISortableColumnBehavior::SortBy(const TRowData & Lhs,const TRowData & Rhs,EColumnSortMode::Type SortMode) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158531"></a>

## UE::SandboxedEditing::ISortableColumnBehavior::~ISortableColumnBehavior

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Columns/ISortableColumnBehavior.h, строка 27 · prototype

```
UE::SandboxedEditing::ISortableColumnBehavior::~ISortableColumnBehavior()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158532"></a>

## UE::SandboxedEditing::GetColumnsForBrowser

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.cpp, строка 15 · function

```
FFileStateColumnRegistry UE::SandboxedEditing::GetColumnsForBrowser()
```

AST · строки 15–35

```
17 Объявляет — const TSharedRef<FActionFileStateColumn> ActionColum = MakeShared<FActionFileStateColumn>();
18 Объявляет — const TSharedRef<FTimestampFileStateColumn> Timestamp = MakeShared<FTimestampFileStateColumn>();
19 Объявляет — const TSharedRef<FPathFileStateColumn> PathColumn = MakeShared<FPathFileStateColumn>();
21 Объявляет — FFileStateColumnRegistry Registry;
22 Записывает в Registry.ColumnBehaviors значение TMap<FName, TSharedRef<IFileStateColumnBehavior>> { { FileActionColumn, ActionColum }, { FileTimestampColumn, Timestamp }, { FilePathColumn, PathColumn } }
28 Записывает в Registry.ColumnFactories значение TMap<FName, TSharedRef<IFileStateColumnWidgetFactory>> { { FileActionColumn, ActionColum }, { FileTimestampColumn, Timestamp }, { FilePathColumn, PathColumn } }
34 Возвращает Registry
```

<a id="sym-158533"></a>

## UE::SandboxedEditing::GetColumnsForActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.cpp, строка 37 · function

```
FFileStateColumnRegistry UE::SandboxedEditing::GetColumnsForActiveSandbox()
```

AST · строки 37–57

```
39 Объявляет — const TSharedRef<FActionFileStateColumn> ActionColum = MakeShared<FActionFileStateColumn>();
40 Объявляет — const TSharedRef<FTimestampFileStateColumn> Timestamp = MakeShared<FTimestampFileStateColumn>();
41 Объявляет — const TSharedRef<FPathFileStateColumn> PathColumn = MakeShared<FPathFileStateColumn>();
43 Объявляет — FFileStateColumnRegistry Registry;
44 Записывает в Registry.ColumnBehaviors значение TMap<FName, TSharedRef<IFileStateColumnBehavior>> { { FileActionColumn, ActionColum }, { FileTimestampColumn, Timestamp }, { FilePathColumn, PathColumn }, }
50 Записывает в Registry.ColumnFactories значение TMap<FName, TSharedRef<IFileStateColumnWidgetFactory>> { { FileActionColumn, ActionColum }, { FileTimestampColumn, Timestamp }, { FilePathColumn, PathColumn }, }
56 Возвращает Registry
```

<a id="sym-158534"></a>

## UE::SandboxedEditing::GetColumnsForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.cpp, строка 59 · function

```
FFileStateColumnRegistry UE::SandboxedEditing::GetColumnsForPersist(const TSharedRef<FPersistOperationViewModel> & InViewModel)
```

AST · строки 59–82

```
61 Объявляет — const TSharedRef<FPersistFileStateColumn> CheckboxColumn = MakeShared<FPersistFileStateColumn>(InViewModel);
62 Объявляет — const TSharedRef<FActionFileStateColumn> ActionColum = MakeShared<FActionFileStateColumn>();
63 Объявляет — const TSharedRef<FTimestampFileStateColumn> Timestamp = MakeShared<FTimestampFileStateColumn>();
64 Объявляет — const TSharedRef<FPathFileStateColumn> PathColumn = MakeShared<FPathFileStateColumn>();
66 Объявляет — FFileStateColumnRegistry Registry;
67 Записывает в Registry.ColumnBehaviors значение TMap<FName, TSharedRef<IFileStateColumnBehavior>> { { PersistCheckboxColumn, CheckboxColumn }, { FileActionColumn, ActionColum }, { FileTimestampColumn, Timestamp }, { FilePathColumn, PathColumn }, }
74 Записывает в Registry.ColumnFactories значение TMap<FName, TSharedRef<IFileStateColumnWidgetFactory>> { { PersistCheckboxColumn, CheckboxColumn }, { FileActionColumn, ActionColum }, { FileTimestampColumn, Timestamp }, { FilePathColumn, PathColumn }, }
81 Возвращает Registry
```

<a id="sym-158535"></a>

## UE::SandboxedEditing::FFileStateColumnRegistry::ToBehaviorArray

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.h, строка 22 · function

```
TArray<TSharedRef<IFileStateColumnBehavior>> UE::SandboxedEditing::FFileStateColumnRegistry::ToBehaviorArray() const
```

AST · строки 22–27

```
24 Объявляет — TArray<TSharedRef<IFileStateColumnBehavior>> Behaviors;
25 Вызывает ColumnBehaviors.GenerateValueArray(Behaviors)
26 Возвращает Behaviors
```

<a id="sym-158536"></a>

## UE::SandboxedEditing::GetColumnsForBrowser

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.h, строка 31 · prototype

```
FFileStateColumnRegistry UE::SandboxedEditing::GetColumnsForBrowser()
```

[Разбор связанной реализации](symbols-0159.md#sym-158532)

Комментарий исходника

```
@return Columns to show in the browser view.
```

<a id="sym-158537"></a>

## UE::SandboxedEditing::GetColumnsForActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.h, строка 34 · prototype

```
FFileStateColumnRegistry UE::SandboxedEditing::GetColumnsForActiveSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158533)

Комментарий исходника

```
@return Columns to show in the active sandbox view.
```

<a id="sym-158538"></a>

## UE::SandboxedEditing::GetColumnsForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateColumnRegistry.h, строка 37 · prototype

```
FFileStateColumnRegistry UE::SandboxedEditing::GetColumnsForPersist(const TSharedRef<FPersistOperationViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158534)

Комментарий исходника

```
@return Columns to show in the persist view.
```

<a id="sym-158539"></a>

## UE::SandboxedEditing::FFileStateItem::FFileStateItem

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateItem.h, строка 23 · function

```
UE::SandboxedEditing::FFileStateItem::FFileStateItem(FString InNonSandboxFile,FileSandboxCore::ESandboxFileChange InAction,const FDateTime & InTimestamp)
```

AST · строки 23–27

```
24 Инициализирует — : NonSandboxFile(MoveTemp(InNonSandboxFile)) , Action(InAction) , Timestamp(InTimestamp)
27 Пустое тело функции.
```

<a id="sym-158540"></a>

## UE::SandboxedEditing::FFileStateItem::HasValidTimestamp

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateItem.h, строка 30 · function

```
bool UE::SandboxedEditing::FFileStateItem::HasValidTimestamp() const
```

AST · строки 30–30

```
30 Возвращает Timestamp != FDateTime::MinValue()
```

<a id="sym-158541"></a>

## UE::SandboxedEditing::MakeItemsFromFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateItemUtils.cpp, строка 12 · function

```
TArray<TSharedPtr<FFileStateItem>> UE::SandboxedEditing::MakeItemsFromFileChanges(const FileSandboxCore::FGatheredFileChanges & InChanges)
```

AST · строки 12–25

```
14 Объявляет — const TArray<FString>& NonSandboxPaths = InChanges.NonSandboxPaths;
15 Объявляет — const TArray<FileSandboxCore::ESandboxFileChange>& FileActions = InChanges.FileActions;
16 Объявляет — const TArray<FDateTime>& Timestamps = InChanges.Timestamps;
17 Вызывает check(NonSandboxPaths.Num() == FileActions.Num() && NonSandboxPaths.Num() == Timestamps.Num())
19 Объявляет — TArray<TSharedPtr<FFileStateItem>> Items;
20 Цикл — for (int32 Index = 0; Index < NonSandboxPaths.Num(); ++Index)
22   Вызывает Items.Emplace(MakeShared<FFileStateItem>(NonSandboxPaths[Index], FileActions[Index], Timestamps[Index]))
24 Возвращает Items
```

<a id="sym-158542"></a>

## UE::SandboxedEditing::MakeItemsFromFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FileStateItemUtils.h, строка 15 · prototype

```
TArray<TSharedPtr<FFileStateItem>> UE::SandboxedEditing::MakeItemsFromFileChanges(const FileSandboxCore::FGatheredFileChanges & InChanges)
```

[Разбор связанной реализации](symbols-0159.md#sym-158541)

Комментарий исходника

```
@return An item array transformed from FGatheredFileChanges
```

<a id="sym-158543"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::FFilterFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 9 · function

```
UE::SandboxedEditing::FFilterFileStateViewModel::FFilterFileStateViewModel(TAttribute<TArray<TSharedRef<IFileStateColumnBehavior>>> InVisibleColumns)
```

AST · строки 9–17

```
10 Инициализирует — : VisibleColumns(MoveTemp(InVisibleColumns)) , TextFilter(FFileActionTextFilter::FItemToStringArray::CreateRaw(this, &FFilterFileStateViewModel::ItemToString))
13 Вызывает TextFilter.OnChanged().AddLambda([this] { OnFilterChangedDelegate.Broadcast(); })
```

<a id="sym-158544"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::FFilterFileStateViewModel::__anon3baf534c0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 14 · function

```
UE::SandboxedEditing::FFilterFileStateViewModel::FFilterFileStateViewModel::__anon3baf534c0102
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — [this]
15 Вызывает OnFilterChangedDelegate.Broadcast()
```

<a id="sym-158545"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::GetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 19 · function

```
FText UE::SandboxedEditing::FFilterFileStateViewModel::GetSearchText() const
```

Возвращает результат TextFilter.GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TextFilter.GetRawFilterText()
```

<a id="sym-158546"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::SetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 24 · function

```
void UE::SandboxedEditing::FFilterFileStateViewModel::SetSearchText(const FText & InSearchText)
```

Передаёт управление TextFilter.SetRawFilterText с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает TextFilter.SetRawFilterText(InSearchText)
```

<a id="sym-158547"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::PassesFilter

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 29 · function

```
bool UE::SandboxedEditing::FFilterFileStateViewModel::PassesFilter(const TSharedRef<FFileStateItem> & InItem) const
```

Возвращает результат TextFilter.PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TextFilter.PassesFilter(InItem)
```

<a id="sym-158548"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::AreAnyFiltersActive

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 34 · function

```
bool UE::SandboxedEditing::FFilterFileStateViewModel::AreAnyFiltersActive() const
```

AST · строки 34–37

```
36 Возвращает !GetSearchText().IsEmpty()
```

<a id="sym-158549"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::ItemToString

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.cpp, строка 39 · function

```
void UE::SandboxedEditing::FFilterFileStateViewModel::ItemToString(const TSharedRef<FFileStateItem> & InItem,TArray<FString> & OutSearchTerms)
```

AST · строки 39–45

```
41 Перебор — for (const TSharedRef<IFileStateColumnBehavior>& Column : VisibleColumns.Get())
43   Вызывает Column->PopulateSearchTerms(InItem, OutSearchTerms)
```

<a id="sym-158550"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::FFilterFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 21 · prototype

```
UE::SandboxedEditing::FFilterFileStateViewModel::FFilterFileStateViewModel(TAttribute<TArray<TSharedRef<IFileStateColumnBehavior>>> InVisibleColumns)
```

[Разбор связанной реализации](symbols-0159.md#sym-158543)

<a id="sym-158551"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::GetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 24 · prototype

```
FText UE::SandboxedEditing::FFilterFileStateViewModel::GetSearchText() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158545)

Комментарий исходника

```
@return Current search text
```

<a id="sym-158552"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::SetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 26 · prototype

```
void UE::SandboxedEditing::FFilterFileStateViewModel::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0159.md#sym-158546)

Комментарий исходника

```
Sets the search text. Will trigger a refilter.
```

<a id="sym-158553"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::PassesFilter

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 29 · prototype

```
bool UE::SandboxedEditing::FFilterFileStateViewModel::PassesFilter(const TSharedRef<FFileStateItem> & InItem) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158547)

Комментарий исходника

```
@return Whether the item can be displayed.
```

<a id="sym-158554"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::AreAnyFiltersActive

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 32 · prototype

```
bool UE::SandboxedEditing::FFilterFileStateViewModel::AreAnyFiltersActive() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158548)

Комментарий исходника

```
@return Whether any filters are active.
```

<a id="sym-158555"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::OnFilterChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 35 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FFilterFileStateViewModel::OnFilterChanged()
```

Границы Ctags · строки 35–35

```
35 Возвращает OnFilterChangedDelegate
```

<a id="sym-158556"></a>

## UE::SandboxedEditing::FFilterFileStateViewModel::ItemToString

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/FilterFileStateViewModel.h, строка 49 · prototype

```
void UE::SandboxedEditing::FFilterFileStateViewModel::ItemToString(const TSharedRef<FFileStateItem> & InItem,TArray<FString> & OutSearchTerms)
```

[Разбор связанной реализации](symbols-0159.md#sym-158549)

Комментарий исходника

```
Converts an item to string.
```

<a id="sym-158557"></a>

## UE::SandboxedEditing::FMakeFileStateColumnWidgetArgs::FMakeFileStateColumnWidgetArgs

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateColumnWidgetFactory.h, строка 20 · function

```
UE::SandboxedEditing::FMakeFileStateColumnWidgetArgs::FMakeFileStateColumnWidgetArgs(TSharedPtr<FFileStateItem> InRowData,TAttribute<FText> InHighlightText)
```

AST · строки 20–23

```
21 Инициализирует — : RowData(MoveTemp(InRowData)) , HighlightText(MoveTemp(InHighlightText))
23 Пустое тело функции.
```

<a id="sym-158558"></a>

## UE::SandboxedEditing::IFileStateColumnWidgetFactory::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateColumnWidgetFactory.h, строка 32 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::IFileStateColumnWidgetFactory::MakeColumnArguments()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158559"></a>

## UE::SandboxedEditing::IFileStateColumnWidgetFactory::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateColumnWidgetFactory.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::IFileStateColumnWidgetFactory::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158560"></a>

## UE::SandboxedEditing::IFileStateColumnWidgetFactory::~IFileStateColumnWidgetFactory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateColumnWidgetFactory.h, строка 37 · prototype

```
UE::SandboxedEditing::IFileStateColumnWidgetFactory::~IFileStateColumnWidgetFactory()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158561"></a>

## UE::SandboxedEditing::IFileStateViewModel::GetItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 24 · prototype

```
const TArray<TSharedPtr<FFileStateItem>> & UE::SandboxedEditing::IFileStateViewModel::GetItems() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158562"></a>

## UE::SandboxedEditing::IFileStateViewModel::GetDisplayedColumns

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 27 · prototype

```
TArray<FName> UE::SandboxedEditing::IFileStateViewModel::GetDisplayedColumns() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158563"></a>

## UE::SandboxedEditing::IFileStateViewModel::OnItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 30 · prototype

```
FSimpleMulticastDelegate & UE::SandboxedEditing::IFileStateViewModel::OnItemsChanged()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158564"></a>

## UE::SandboxedEditing::IFileStateViewModel::GetColumnSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 39 · prototype

```
EColumnSortMode::Type UE::SandboxedEditing::IFileStateViewModel::GetColumnSortMode(const FName ColumnId) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158565"></a>

## UE::SandboxedEditing::IFileStateViewModel::GetColumnSortPriority

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 48 · prototype

```
EColumnSortPriority::Type UE::SandboxedEditing::IFileStateViewModel::GetColumnSortPriority(const FName ColumnId) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158566"></a>

## UE::SandboxedEditing::IFileStateViewModel::OnColumnSortModeChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 57 · prototype

```
void UE::SandboxedEditing::IFileStateViewModel::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158567"></a>

## UE::SandboxedEditing::IFileStateViewModel::~IFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/IFileStateViewModel.h, строка 59 · prototype

```
UE::SandboxedEditing::IFileStateViewModel::~IFileStateViewModel()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158568"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::FActiveSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 13 · function

```
UE::SandboxedEditing::FActiveSandboxFileStateViewModel::FActiveSandboxFileStateViewModel(const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel,TMap<FName,TSharedRef<IFileStateColumnBehavior>> InColumns)
```

AST · строки 13–29

```
18 Инициализирует — : FStaticFileStateViewModel(MoveTemp(InColumns), {}, InFilterViewModel) , Model(InModel)
21 Вызывает Model->OnLoadSandbox().AddRaw(this, &FActiveSandboxFileStateViewModel::OnSandboxLoaded)
22 Вызывает Model->OnLeaveSandbox().AddRaw(this, &FActiveSandboxFileStateViewModel::OnSandboxLeft)
23 Вызывает Model->OnSandboxFilesChanged().AddRaw(this, &FActiveSandboxFileStateViewModel::RefreshItems)
25 Если (Model->HasActiveSandbox())
27   Вызывает OnSandboxLoaded()
```

<a id="sym-158569"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::~FActiveSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 31 · function

```
UE::SandboxedEditing::FActiveSandboxFileStateViewModel::~FActiveSandboxFileStateViewModel()
```

AST · строки 31–36

```
33 Вызывает Model->OnLoadSandbox().RemoveAll(this)
34 Вызывает Model->OnLeaveSandbox().RemoveAll(this)
35 Вызывает Model->OnSandboxFilesChanged().RemoveAll(this)
```

<a id="sym-158570"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 38 · function

```
void UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems()
```

AST · строки 38–88

```
40 Если (!Model->HasActiveSandbox() && AllUnfilteredItems.IsEmpty())
42   Завершает вызов без значения
45 Если (!Model->HasActiveSandbox() && !AllUnfilteredItems.IsEmpty())
47   Вызывает AllUnfilteredItems.Empty()
48   Вызывает NotifyItemsChanged()
49   Завершает вызов без значения
52 Объявляет — bool bMadeChanges = false;
53 Объявляет — TArray<TSharedPtr<FFileStateItem>> OldItems = MoveTemp(AllUnfilteredItems);
54 Объявляет — const FString ActiveSandbox = Model->GetActiveSandboxPath();
55 Вызывает Model->EnumerateFileChanges(ActiveSandbox, [this, &bMadeChanges, &OldItems](const FileSandboxCore::FSandboxedFileChangeInfo& InChange) { const FString& NonSandboxPath = InChange.Path; const FileSandboxCore::ESandboxFileChange Action = InChange.Action; const FDateTime Timestamp = InChange.Timestamp; const TSharedPtr<FFileStateItem>* ReusedItem = OldItems.FindByPredicate([&NonSandboxPath](const TSharedPtr<FFileStateItem>& Item) { return FPaths::IsSamePath(Item->NonSandboxFile, NonSandboxPath); }); if (ReusedItem) { // Do this to make sure the item is up to date ReusedItem->Get()->Action = Action; ReusedItem->Get()->Timestamp = Timestamp; AllUnfilteredItems.Emplace(*ReusedItem); } else { bMadeChanges = true; AllUnfilteredItems.Emplace(MakeShared<FFileStateItem>(NonSandboxPath, Action, Timestamp)); } return FileSandboxCore::EBreakBehavior::Continue; })
83 Обновляет bMadeChanges операцией |= с OldItems.Num() != AllUnfilteredItems.Num()
84 Если (bMadeChanges)
86   Вызывает NotifyItemsChanged()
```

<a id="sym-158571"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems::__anonaa0b3a640102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 57 · function

```
UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems::__anonaa0b3a640102(const FileSandboxCore::FSandboxedFileChangeInfo& InChange)
```

Лямбда AST · строки 57–81

```
56 Захват лямбды — [this, &bMadeChanges, &OldItems]
58 Объявляет — const FString& NonSandboxPath = InChange.Path;
59 Объявляет — const FileSandboxCore::ESandboxFileChange Action = InChange.Action;
60 Объявляет — const FDateTime Timestamp = InChange.Timestamp;
62 Объявляет — const TSharedPtr<FFileStateItem>* ReusedItem = OldItems.FindByPredicate([&NonSandboxPath](const TSharedPtr<FFileStateItem>& Item) { return FPaths::IsSamePath(Item->NonSandboxFile, NonSandboxPath); });
66 Если (ReusedItem)
69   Записывает в ReusedItem->Get()->Action значение Action
70   Записывает в ReusedItem->Get()->Timestamp значение Timestamp
72   Вызывает AllUnfilteredItems.Emplace(*ReusedItem)
74 Иначе
76   Записывает в bMadeChanges значение true
77   Вызывает AllUnfilteredItems.Emplace(MakeShared<FFileStateItem>(NonSandboxPath, Action, Timestamp))
80 Возвращает FileSandboxCore::EBreakBehavior::Continue
```

<a id="sym-158572"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems::__anonaa0b3a640102::__anonaa0b3a640202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 63 · function

```
UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems::__anonaa0b3a640102::__anonaa0b3a640202(const TSharedPtr<FFileStateItem>& Item)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [&NonSandboxPath]
64 Возвращает FPaths::IsSamePath(Item->NonSandboxFile, NonSandboxPath)
```

<a id="sym-158573"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 90 · function

```
void UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLoaded()
```

Передаёт управление RefreshItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает RefreshItems()
```

<a id="sym-158574"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.cpp, строка 95 · function

```
void UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLeft()
```

Передаёт управление RefreshItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает RefreshItems()
```

<a id="sym-158575"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::FActiveSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.h, строка 16 · prototype

```
UE::SandboxedEditing::FActiveSandboxFileStateViewModel::FActiveSandboxFileStateViewModel(const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel,TMap<FName,TSharedRef<IFileStateColumnBehavior>> InColumns)
```

[Разбор связанной реализации](symbols-0159.md#sym-158568)

<a id="sym-158576"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::~FActiveSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.h, строка 21 · prototype

```
UE::SandboxedEditing::FActiveSandboxFileStateViewModel::~FActiveSandboxFileStateViewModel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158569)

<a id="sym-158577"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.h, строка 29 · prototype

```
void UE::SandboxedEditing::FActiveSandboxFileStateViewModel::RefreshItems()
```

[Разбор связанной реализации](symbols-0159.md#sym-158570)

Комментарий исходника

```
Refreshes the items from the active sandbox.
```

<a id="sym-158578"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.h, строка 31 · prototype

```
void UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLoaded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158573)

<a id="sym-158579"></a>

## UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/ActiveSandboxFileStateViewModel.h, строка 32 · prototype

```
void UE::SandboxedEditing::FActiveSandboxFileStateViewModel::OnSandboxLeft()
```

[Разбор связанной реализации](symbols-0159.md#sym-158574)

<a id="sym-158580"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::FStaticFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 10 · function

```
UE::SandboxedEditing::FStaticFileStateViewModel::FStaticFileStateViewModel(TMap<FName,TSharedRef<IFileStateColumnBehavior>> InColumns,TArray<TSharedPtr<FFileStateItem>> InItems,TSharedPtr<FFilterFileStateViewModel> InFilterViewModel)
```

AST · строки 10–24

```
15 Инициализирует — : Columns(MoveTemp(InColumns)) , FilterViewModel(MoveTemp(InFilterViewModel)) , AllUnfilteredItems(MoveTemp(InItems)) , FilteredItems(AllUnfilteredItems)
20 Если (FilterViewModel)
22   Вызывает FilterViewModel->OnFilterChanged().AddRaw(this, &FStaticFileStateViewModel::NotifyItemsChanged)
```

<a id="sym-158581"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::~FStaticFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 26 · function

```
UE::SandboxedEditing::FStaticFileStateViewModel::~FStaticFileStateViewModel()
```

AST · строки 26–32

```
28 Если (FilterViewModel)
30   Вызывает FilterViewModel->OnFilterChanged().RemoveAll(this)
```

<a id="sym-158582"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetDisplayedColumns

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 34 · function

```
TArray<FName> UE::SandboxedEditing::FStaticFileStateViewModel::GetDisplayedColumns() const
```

AST · строки 34–39

```
36 Объявляет — TArray<FName> ColumnNames;
37 Вызывает Columns.GenerateKeyArray(ColumnNames)
38 Возвращает ColumnNames
```

<a id="sym-158583"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::NotifyItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 41 · function

```
void UE::SandboxedEditing::FStaticFileStateViewModel::NotifyItemsChanged()
```

AST · строки 41–45

```
43 Вызывает FilterItems()
44 Вызывает OnItemsChangedDelegate.Broadcast()
```

<a id="sym-158584"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::FilterItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 47 · function

```
void UE::SandboxedEditing::FStaticFileStateViewModel::FilterItems()
```

AST · строки 47–64

```
49 Если (!FilterViewModel)
51   Записывает в FilteredItems значение AllUnfilteredItems
52   Завершает вызов без значения
55 Вызывает FilteredItems.Empty(AllUnfilteredItems.Num())
57 Перебор — for (const TSharedPtr<FFileStateItem>& Item : AllUnfilteredItems)
59   Если (ensure(Item) && FilterViewModel->PassesFilter(Item.ToSharedRef()))
61     Вызывает FilteredItems.Add(Item)
```

<a id="sym-158585"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 66 · function

```
EColumnSortMode::Type UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 66–77

```
68 Если (ColumnId == PrimarySortedColumn)
70   Возвращает PrimarySortMode
72 Если (ColumnId == SecondarySortedColumn)
74   Возвращает SecondarySortMode
76 Возвращает EColumnSortMode::None
```

<a id="sym-158586"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortPriority

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 79 · function

```
EColumnSortPriority::Type UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortPriority(const FName ColumnId) const
```

AST · строки 79–90

```
81 Если (ColumnId == PrimarySortedColumn)
83   Возвращает EColumnSortPriority::Primary
85 Если (ColumnId == SecondarySortedColumn)
87   Возвращает EColumnSortPriority::Secondary
89 Возвращает EColumnSortPriority::Max
```

<a id="sym-158587"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::OnColumnSortModeChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 92 · function

```
void UE::SandboxedEditing::FStaticFileStateViewModel::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 92–123

```
97 Если (SortPriority == EColumnSortPriority::Primary)
99   Записывает в PrimarySortedColumn значение ColumnId
100   Записывает в PrimarySortMode значение InSortMode
103   Если (ColumnId == SecondarySortedColumn)
105     Записывает в SecondarySortedColumn значение FName()
106     Записывает в SecondarySortMode значение EColumnSortMode::None
109 Иначе
109   Если (SortPriority == EColumnSortPriority::Secondary)
111     Записывает в SecondarySortedColumn значение ColumnId
112     Записывает в SecondarySortMode значение InSortMode
115     Если (ColumnId == PrimarySortedColumn)
117       Записывает в PrimarySortedColumn значение FName()
118       Записывает в PrimarySortMode значение EColumnSortMode::None
122 Вызывает RequestSort()
```

<a id="sym-158588"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::RequestSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 125 · function

```
void UE::SandboxedEditing::FStaticFileStateViewModel::RequestSort()
```

AST · строки 125–129

```
127 Вызывает SortItems()
128 Вызывает OnItemsChangedDelegate.Broadcast()
```

<a id="sym-158589"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::SortItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 131 · function

```
void UE::SandboxedEditing::FStaticFileStateViewModel::SortItems()
```

AST · строки 131–180

```
133 Если (PrimarySortedColumn.IsNone())
135   Завершает вызов без значения
138 Объявляет — const TSharedRef<IFileStateColumnBehavior>* PrimaryColumnBehavior = Columns.Find(PrimarySortedColumn);
139 Если (!PrimaryColumnBehavior || !PrimaryColumnBehavior->Get().CanSort())
141   Завершает вызов без значения
144 Объявляет — const TSharedRef<IFileStateColumnBehavior>* SecondaryColumnBehavior = nullptr;
145 Если (!SecondarySortedColumn.IsNone())
147   Записывает в SecondaryColumnBehavior значение Columns.Find(SecondarySortedColumn)
148   Если (SecondaryColumnBehavior && !SecondaryColumnBehavior->Get().CanSort())
150     Записывает в SecondaryColumnBehavior значение nullptr
154 Вызывает FilteredItems.Sort([&](const TSharedPtr<FFileStateItem>& Lhs, const TSharedPtr<FFileStateItem>& Rhs) { if (!Lhs || !Rhs) { return false; } // Try primary sort first if (PrimaryColumnBehavior->Get().SortBy(Lhs, Rhs, PrimarySortMode)) { return true; // Lhs must be before Rhs based on primary sort } // Check if they're equal on primary column by testing reverse if (PrimaryColumnBehavior->Get().SortBy(Rhs, Lhs, PrimarySortMode)) { return false; // Rhs must be before Lhs based on primary sort } // Equal on primary column - use secondary if available if (SecondaryColumnBehavior) { return SecondaryColumnBehavior->Get().SortBy(Lhs, Rhs, SecondarySortMode); } return false; })
```

<a id="sym-158590"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::SortItems::__anon239d9f410102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.cpp, строка 155 · function

```
UE::SandboxedEditing::FStaticFileStateViewModel::SortItems::__anon239d9f410102(const TSharedPtr<FFileStateItem>& Lhs, const TSharedPtr<FFileStateItem>& Rhs)
```

Лямбда AST · строки 155–179

```
154 Захват лямбды — [&]
156 Если (!Lhs || !Rhs)
158   Возвращает false
162 Если (PrimaryColumnBehavior->Get().SortBy(Lhs, Rhs, PrimarySortMode))
164   Возвращает true
167 Если (PrimaryColumnBehavior->Get().SortBy(Rhs, Lhs, PrimarySortMode))
169   Возвращает false
173 Если (SecondaryColumnBehavior)
175   Возвращает SecondaryColumnBehavior->Get().SortBy(Lhs, Rhs, SecondarySortMode)
178 Возвращает false
```

<a id="sym-158591"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::FStaticFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 24 · prototype

```
UE::SandboxedEditing::FStaticFileStateViewModel::FStaticFileStateViewModel(TMap<FName,TSharedRef<IFileStateColumnBehavior>> InColumns,TArray<TSharedPtr<FFileStateItem>> InItems={},TSharedPtr<FFilterFileStateViewModel> InFilterViewModel=nullptr)
```

[Разбор связанной реализации](symbols-0159.md#sym-158580)

<a id="sym-158592"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 32 · function

```
const TArray<TSharedPtr<FFileStateItem>> & UE::SandboxedEditing::FStaticFileStateViewModel::GetItems() const
```

Границы Ctags · строки 32–32

```
32 Возвращает FilteredItems
```

<a id="sym-158593"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetDisplayedColumns

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 33 · prototype

```
TArray<FName> UE::SandboxedEditing::FStaticFileStateViewModel::GetDisplayedColumns() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158582)

<a id="sym-158594"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::OnItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 34 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FStaticFileStateViewModel::OnItemsChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnItemsChangedDelegate
```

<a id="sym-158595"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 35 · prototype

```
EColumnSortMode::Type UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158585)

<a id="sym-158596"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortPriority

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 36 · prototype

```
EColumnSortPriority::Type UE::SandboxedEditing::FStaticFileStateViewModel::GetColumnSortPriority(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158586)

<a id="sym-158597"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::OnColumnSortModeChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 37 · prototype

```
void UE::SandboxedEditing::FStaticFileStateViewModel::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0159.md#sym-158587)

<a id="sym-158598"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::NotifyItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 52 · prototype

```
void UE::SandboxedEditing::FStaticFileStateViewModel::NotifyItemsChanged()
```

[Разбор связанной реализации](symbols-0159.md#sym-158583)

Комментарий исходника

```
Called by subclasses when they have changed AllUnfilteredItems.
```

<a id="sym-158599"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::FilterItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 69 · prototype

```
void UE::SandboxedEditing::FStaticFileStateViewModel::FilterItems()
```

[Разбор связанной реализации](symbols-0159.md#sym-158584)

Комментарий исходника

```
Refilters the items.
```

<a id="sym-158600"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::RequestSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 75 · prototype

```
void UE::SandboxedEditing::FStaticFileStateViewModel::RequestSort()
```

[Разбор связанной реализации](symbols-0159.md#sym-158588)

Комментарий исходника

```
Requests that the items be sorted according to the current sort column and mode.
Refreshes the list after sorting.
```

<a id="sym-158601"></a>

## UE::SandboxedEditing::FStaticFileStateViewModel::SortItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/StaticFileStateViewModel.h, строка 78 · prototype

```
void UE::SandboxedEditing::FStaticFileStateViewModel::SortItems()
```

[Разбор связанной реализации](symbols-0159.md#sym-158589)

Комментарий исходника

```
Sorts the items according to the current sort column and mode.
```

<a id="sym-158602"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::FUnloadedSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.cpp, строка 10 · function

```
UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::FUnloadedSandboxFileStateViewModel(const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel,const TMap<FName,TSharedRef<IFileStateColumnBehavior>> & InColumns)
```

AST · строки 10–19

```
15 Инициализирует — : FStaticFileStateViewModel(InColumns, {}, InFilterViewModel) , Model(InModel)
18 Вызывает Model->OnLeaveSandbox().AddRaw(this, &FUnloadedSandboxFileStateViewModel::OnSandboxLeft)
```

<a id="sym-158603"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::~FUnloadedSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.cpp, строка 21 · function

```
UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::~FUnloadedSandboxFileStateViewModel()
```

AST · строки 21–24

```
23 Вызывает Model->OnLeaveSandbox().RemoveAll(this)
```

<a id="sym-158604"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::SetContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.cpp, строка 26 · function

```
void UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::SetContent(const FString & InSandboxRoot)
```

AST · строки 26–34

```
28 Записывает в SelectedSandbox значение InSandboxRoot
30 Записывает в AllUnfilteredItems значение MakeItemsFromFileChanges( Model->GatherFileChanges(InSandboxRoot) )
33 Вызывает NotifyItemsChanged()
```

<a id="sym-158605"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::ClearContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.cpp, строка 36 · function

```
void UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::ClearContent()
```

AST · строки 36–41

```
38 Вызывает SelectedSandbox.Reset()
39 Вызывает AllUnfilteredItems.Empty()
40 Вызывает NotifyItemsChanged()
```

<a id="sym-158606"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::OnSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.cpp, строка 43 · function

```
void UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::OnSandboxLeft()
```

AST · строки 43–49

```
45 Если (SelectedSandbox)
47   Вызывает SetContent(*SelectedSandbox)
```

<a id="sym-158607"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::FUnloadedSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.h, строка 18 · prototype

```
UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::FUnloadedSandboxFileStateViewModel(const TSharedRef<FSandboxSystemModel> & InModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel,const TMap<FName,TSharedRef<IFileStateColumnBehavior>> & InColumns)
```

[Разбор связанной реализации](symbols-0159.md#sym-158602)

<a id="sym-158608"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::~FUnloadedSandboxFileStateViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.h, строка 23 · prototype

```
UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::~FUnloadedSandboxFileStateViewModel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158603)

<a id="sym-158609"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::SetContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.h, строка 26 · prototype

```
void UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::SetContent(const FString & InSandboxRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158604)

Комментарий исходника

```
Sets the content to be that of the specified sandbox.
```

<a id="sym-158610"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::ClearContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.h, строка 29 · prototype

```
void UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::ClearContent()
```

[Разбор связанной реализации](symbols-0159.md#sym-158605)

Комментарий исходника

```
Clears the content.
```

<a id="sym-158611"></a>

## UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::OnSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/FileState/Models/UnloadedSandboxFileStateViewModel.h, строка 40 · prototype

```
void UE::SandboxedEditing::FUnloadedSandboxFileStateViewModel::OnSandboxLeft()
```

[Разбор связанной реализации](symbols-0159.md#sym-158606)

Комментарий исходника

```
Refreshes the content, in case the active sandbox changed files.
```

<a id="sym-158612"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::FAskUserAboutDirtyPackagesWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.cpp, строка 9 · function

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::FAskUserAboutDirtyPackagesWorkflow(const TSharedRef<FSandboxSystemModel> & InSandboxModel,FOnCleanupWorkflow InCleanupWorkflowDelegate)
```

AST · строки 9–14

```
12 Инициализирует — : SandboxModel(InSandboxModel) , CleanupWorkflowDelegate(MoveTemp(InCleanupWorkflowDelegate))
14 Пустое тело функции.
```

<a id="sym-158613"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::RevertDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.cpp, строка 16 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::RevertDirtyPackages()
```

AST · строки 16–20

```
18 Объявляет — const bool bSuccess = SandboxModel->RevertDirtyPackages();
19 Вызывает BroadcastEndWorkflowDelegates(bSuccess ? EWorkflowResult::Success : EWorkflowResult::Error)
```

<a id="sym-158614"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::SaveDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.cpp, строка 22 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::SaveDirtyPackages()
```

AST · строки 22–26

```
24 Объявляет — const bool bSuccess = SandboxModel->SaveDirtyPackages();
25 Вызывает BroadcastEndWorkflowDelegates(bSuccess ? EWorkflowResult::Success : EWorkflowResult::Error)
```

<a id="sym-158615"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.cpp, строка 28 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::Cancel()
```

Передаёт управление BroadcastEndWorkflowDelegates с аргументами EWorkflowResult::Cancelled. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает BroadcastEndWorkflowDelegates(EWorkflowResult::Cancelled)
```

<a id="sym-158616"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::BroadcastEndWorkflowDelegates

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.cpp, строка 33 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::BroadcastEndWorkflowDelegates(EWorkflowResult InResult)
```

AST · строки 33–37

```
35 Вызывает OnWorkflowEndedDelegate.Broadcast(InResult)
36 Вызывает CleanupWorkflowDelegate.ExecuteIfBound(InResult)
```

<a id="sym-158617"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::DECLARE_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.h, строка 18 · prototype

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::DECLARE_DELEGATE_OneParam(FOnCleanupWorkflow,EWorkflowResult)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCleanupWorkflow,EWorkflowResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158618"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::RevertDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.h, строка 24 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::RevertDirtyPackages()
```

[Разбор связанной реализации](symbols-0159.md#sym-158613)

Комментарий исходника

```
Discards all dirty packages, and reloads them.
```

<a id="sym-158619"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::SaveDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.h, строка 27 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::SaveDirtyPackages()
```

[Разбор связанной реализации](symbols-0159.md#sym-158614)

Комментарий исходника

```
Saves all dirty packages.
```

<a id="sym-158620"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.h, строка 30 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::Cancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158615)

Комментарий исходника

```
Cancels this workflow
```

<a id="sym-158621"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::OnWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.h, строка 33 · function

```
FOnEndWorkflow & UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::OnWorkflowEnded()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnWorkflowEndedDelegate
```

<a id="sym-158622"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::BroadcastEndWorkflowDelegates

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserAboutDirtyPackagesWorkflow.h, строка 45 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesWorkflow::BroadcastEndWorkflowDelegates(EWorkflowResult InResult)
```

[Разбор связанной реализации](symbols-0159.md#sym-158616)

<a id="sym-158623"></a>

## UE::SandboxedEditing::FAskUserToPersistWorkflow::DECLARE_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserToPersistWorkflow.h, строка 25 · prototype

```
UE::SandboxedEditing::FAskUserToPersistWorkflow::DECLARE_DELEGATE_OneParam(FCleanupWorkflow,EAskUserToPersistResult)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FCleanupWorkflow,EAskUserToPersistResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158624"></a>

## UE::SandboxedEditing::FAskUserToPersistWorkflow::FAskUserToPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserToPersistWorkflow.h, строка 27 · function

```
UE::SandboxedEditing::FAskUserToPersistWorkflow::FAskUserToPersistWorkflow(FCleanupWorkflow InCleanupWorkflow)
```

AST · строки 27–29

```
28 Инициализирует — : CleanupWorkflow(MoveTemp(InCleanupWorkflow))
29 Пустое тело функции.
```

<a id="sym-158625"></a>

## UE::SandboxedEditing::FAskUserToPersistWorkflow::ProceedToPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserToPersistWorkflow.h, строка 32 · function

```
void UE::SandboxedEditing::FAskUserToPersistWorkflow::ProceedToPersist()
```

Передаёт управление CleanupWorkflow.ExecuteIfBound с аргументами EAskUserToPersistResult::ProceedToPersist. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает CleanupWorkflow.ExecuteIfBound(EAskUserToPersistResult::ProceedToPersist)
```

<a id="sym-158626"></a>

## UE::SandboxedEditing::FAskUserToPersistWorkflow::LeaveWithoutPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserToPersistWorkflow.h, строка 35 · function

```
void UE::SandboxedEditing::FAskUserToPersistWorkflow::LeaveWithoutPersist()
```

Передаёт управление CleanupWorkflow.ExecuteIfBound с аргументами EAskUserToPersistResult::LeaveWithoutPersist. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает CleanupWorkflow.ExecuteIfBound(EAskUserToPersistResult::LeaveWithoutPersist)
```

<a id="sym-158627"></a>

## UE::SandboxedEditing::FAskUserToPersistWorkflow::CancelLeave

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/AskUserToPersistWorkflow.h, строка 38 · function

```
void UE::SandboxedEditing::FAskUserToPersistWorkflow::CancelLeave()
```

Передаёт управление CleanupWorkflow.ExecuteIfBound с аргументами EAskUserToPersistResult::Cancelled. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает CleanupWorkflow.ExecuteIfBound(EAskUserToPersistResult::Cancelled)
```

<a id="sym-158628"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::FLeaveSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 14 · function

```
UE::SandboxedEditing::FLeaveSandboxViewModel::FLeaveSandboxViewModel(const TSharedRef<FSandboxSystemModel> InModel,const TSharedRef<FPersistSandboxViewModel> InPersistViewModel)
```

AST · строки 14–20

```
18 Инициализирует — : Model(InModel) , PersistViewModel(InPersistViewModel)
20 Пустое тело функции.
```

<a id="sym-158629"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::~FLeaveSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 22 · function

```
UE::SandboxedEditing::FLeaveSandboxViewModel::~FLeaveSandboxViewModel()
```

AST · строки 22–25

```
24 Вызывает PersistViewModel->OnEndPersistWorkflow().RemoveAll(this)
```

<a id="sym-158630"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::LeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 27 · function

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::LeaveSandbox()
```

AST · строки 27–65

```
29 Если (GEditor && GEditor->IsPlaySessionInProgress())
31   Вызывает ShowCannotLeaveDuringPlayMode()
32   Завершает вызов без значения
35 Если (!CanLeaveSandbox())
37   Завершает вызов без значения
40 Если (Model->CanLeaveSandboxWithoutFurtherActions())
42   Вызывает Model->LeaveSandbox()
43   Завершает вызов без значения
46 Объявляет — const TArray<UPackage*> DirtyPackages = Model->GetInMemoryChanges();
47 Если (!DirtyPackages.IsEmpty())
49   Записывает в LeaveWithDirtyPackagesWorkflow значение MakeUnique<FAskUserAboutDirtyPackagesWorkflow>( Model, FAskUserAboutDirtyPackagesWorkflow::FOnCleanupWorkflow::CreateRaw(this, &FLeaveSandboxViewModel::OnDirtyPackagesHandled) )
53   Вызывает OnCreateLeaveWithDirtyPackageWorkflowDelegate.Broadcast(*LeaveWithDirtyPackagesWorkflow)
54   Завершает вызов без значения
57 Объявляет — const FileSandboxCore::FGatheredFileChanges FileChanges = Model->GatherActiveFileChanges();
58 Если (FileChanges.HasChanges())
60   Записывает в AskUserToPersistWorkflow значение MakeUnique<FAskUserToPersistWorkflow>( FAskUserToPersistWorkflow::FCleanupWorkflow::CreateRaw(this, &FLeaveSandboxViewModel::OnUserDecidedWhetherToPersist) )
63   Вызывает AskUserToPersistWorkflowDelegate.Broadcast(*AskUserToPersistWorkflow)
```

<a id="sym-158631"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::CanLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 67 · function

```
bool UE::SandboxedEditing::FLeaveSandboxViewModel::CanLeaveSandbox(FText * OutReason) const
```

AST · строки 67–70

```
69 Возвращает !LeaveWithDirtyPackagesWorkflow && !PersistViewModel->GetPersistWorkflow() && Model->IsAllowedToLeaveSandbox(OutReason)
```

<a id="sym-158632"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnDirtyPackagesHandled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 72 · function

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::OnDirtyPackagesHandled(FAskUserAboutDirtyPackagesWorkflow::EWorkflowResult InResult)
```

AST · строки 72–81

```
74 Вызывает LeaveWithDirtyPackagesWorkflow.Reset()
76 Если (InResult == FAskUserAboutDirtyPackagesWorkflow::EWorkflowResult::Success)
79   Вызывает LeaveSandbox()
```

<a id="sym-158633"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnUserDecidedWhetherToPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 83 · function

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::OnUserDecidedWhetherToPersist(EAskUserToPersistResult InResult)
```

AST · строки 83–105

```
85 Вызывает AskUserToPersistWorkflow.Reset()
87 Выбор ветви — switch (InResult)
89   Ветка EAskUserToPersistResult::ProceedToPersist
91     Вызывает PersistViewModel->OnEndPersistWorkflow().AddRaw(this, &FLeaveSandboxViewModel::OnPersistOperationEnded)
93     Вызывает PersistViewModel->StartPersistWorkflow(Model->GatherActiveFileChanges())
96     Если (!PersistViewModel->GetPersistWorkflow())
98       Вызывает PersistViewModel->OnEndPersistWorkflow().RemoveAll(this)
100     Выходит из ближайшего цикла или switch — break;
101   Ветка EAskUserToPersistResult::LeaveWithoutPersist
101     Вызывает Model->LeaveSandbox()
101     Выходит из ближайшего цикла или switch — break;
102   Ветка EAskUserToPersistResult::Cancelled
102     Выходит из ближайшего цикла или switch — break;
103   Ветка default
103     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-158634"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnPersistOperationEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.cpp, строка 107 · function

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::OnPersistOperationEnded(EPersistWorkflowAction InAction) const
```

AST · строки 107–115

```
109 Если (InAction != EPersistWorkflowAction::Cancelled)
111   Вызывает Model->LeaveSandbox()
114 Вызывает PersistViewModel->OnEndPersistWorkflow().RemoveAll(this)
```

<a id="sym-158635"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 18 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FLeaveWithDirtyPackagesWorkflowDelegate,FAskUserAboutDirtyPackagesWorkflow &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FLeaveWithDirtyPackagesWorkflowDelegate,FAskUserAboutDirtyPackagesWorkflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158636"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 19 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FAskUserToPersistWorkflowDelegate,FAskUserToPersistWorkflow &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FAskUserToPersistWorkflowDelegate,FAskUserToPersistWorkflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158637"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::FLeaveSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 34 · prototype

```
UE::SandboxedEditing::FLeaveSandboxViewModel::FLeaveSandboxViewModel(const TSharedRef<FSandboxSystemModel> InModel,const TSharedRef<FPersistSandboxViewModel> InPersistViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158628)

<a id="sym-158638"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::~FLeaveSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 38 · prototype

```
UE::SandboxedEditing::FLeaveSandboxViewModel::~FLeaveSandboxViewModel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158629)

<a id="sym-158639"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::LeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 41 · prototype

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::LeaveSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158630)

Комментарий исходника

```
Leaves the active sandbox.
```

<a id="sym-158640"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::CanLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 43 · prototype

```
bool UE::SandboxedEditing::FLeaveSandboxViewModel::CanLeaveSandbox(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158631)

Комментарий исходника

```
@return Whether the sandbox can be left
```

<a id="sym-158641"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::GetLeaveWithDirtyPackageWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 46 · function

```
FAskUserAboutDirtyPackagesWorkflow * UE::SandboxedEditing::FLeaveSandboxViewModel::GetLeaveWithDirtyPackageWorkflow() const
```

Возвращает результат LeaveWithDirtyPackagesWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает LeaveWithDirtyPackagesWorkflow.Get()
```

<a id="sym-158642"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::GetAskUserToPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 48 · function

```
FAskUserToPersistWorkflow * UE::SandboxedEditing::FLeaveSandboxViewModel::GetAskUserToPersistWorkflow() const
```

Возвращает результат AskUserToPersistWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает AskUserToPersistWorkflow.Get()
```

<a id="sym-158643"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnCreateLeaveWithDirtyPackageWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 51 · function

```
FLeaveWithDirtyPackagesWorkflowDelegate & UE::SandboxedEditing::FLeaveSandboxViewModel::OnCreateLeaveWithDirtyPackageWorkflow()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnCreateLeaveWithDirtyPackageWorkflowDelegate
```

<a id="sym-158644"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnAskUserToPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 53 · function

```
FAskUserToPersistWorkflowDelegate & UE::SandboxedEditing::FLeaveSandboxViewModel::OnAskUserToPersistWorkflow()
```

Границы Ctags · строки 53–53

```
53 Возвращает AskUserToPersistWorkflowDelegate
```

<a id="sym-158645"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnDirtyPackagesHandled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 74 · prototype

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::OnDirtyPackagesHandled(FAskUserAboutDirtyPackagesWorkflow::EWorkflowResult InResult)
```

[Разбор связанной реализации](symbols-0159.md#sym-158632)

Комментарий исходника

```
Invoked when LeaveWithDirtyPackagesWorkflow finishes.
```

<a id="sym-158646"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnUserDecidedWhetherToPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 76 · prototype

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::OnUserDecidedWhetherToPersist(EAskUserToPersistResult InResult)
```

[Разбор связанной реализации](symbols-0159.md#sym-158633)

Комментарий исходника

```
Invoked when the FAskUserToPersistWorkflow ends.
```

<a id="sym-158647"></a>

## UE::SandboxedEditing::FLeaveSandboxViewModel::OnPersistOperationEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Leaving/LeaveSandboxViewModel.h, строка 78 · prototype

```
void UE::SandboxedEditing::FLeaveSandboxViewModel::OnPersistOperationEnded(EPersistWorkflowAction InAction) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158634)

Комментарий исходника

```
Invoked when the FPersistSandboxWorkflow has ended.
```

<a id="sym-158648"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::FFilterSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.cpp, строка 9 · function

```
UE::SandboxedEditing::FFilterSandboxViewModel::FFilterSandboxViewModel(TAttribute<TArray<TSharedRef<ISandboxColumnBehavior>>> InVisibleColumns)
```

AST · строки 9–17

```
10 Инициализирует — : VisibleColumns(MoveTemp(InVisibleColumns)) , TextFilter(FSandboxTextFilter::FItemToStringArray::CreateRaw(this, &FFilterSandboxViewModel::ItemToString))
13 Вызывает TextFilter.OnChanged().AddLambda([this] { OnFilterChangedDelegate.Broadcast(); })
```

<a id="sym-158649"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::FFilterSandboxViewModel::__anon944657750102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.cpp, строка 14 · function

```
UE::SandboxedEditing::FFilterSandboxViewModel::FFilterSandboxViewModel::__anon944657750102
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — [this]
15 Вызывает OnFilterChangedDelegate.Broadcast()
```

<a id="sym-158650"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::GetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.cpp, строка 19 · function

```
FText UE::SandboxedEditing::FFilterSandboxViewModel::GetSearchText() const
```

Возвращает результат TextFilter.GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TextFilter.GetRawFilterText()
```

<a id="sym-158651"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::SetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.cpp, строка 24 · function

```
void UE::SandboxedEditing::FFilterSandboxViewModel::SetSearchText(const FText & InSearchText)
```

Передаёт управление TextFilter.SetRawFilterText с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает TextFilter.SetRawFilterText(InSearchText)
```

<a id="sym-158652"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::PassesFilter

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.cpp, строка 29 · function

```
bool UE::SandboxedEditing::FFilterSandboxViewModel::PassesFilter(const TSharedRef<FSandboxListItem> & InItem) const
```

Возвращает результат TextFilter.PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TextFilter.PassesFilter(InItem)
```

<a id="sym-158653"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::ItemToString

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.cpp, строка 34 · function

```
void UE::SandboxedEditing::FFilterSandboxViewModel::ItemToString(const TSharedRef<FSandboxListItem> & InItem,TArray<FString> & OutSearchTerms)
```

AST · строки 34–40

```
36 Перебор — for (const TSharedRef<ISandboxColumnBehavior>& Column : VisibleColumns.Get())
38   Вызывает Column->PopulateSearchTerms(InItem, OutSearchTerms)
```

<a id="sym-158654"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::FFilterSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.h, строка 21 · prototype

```
UE::SandboxedEditing::FFilterSandboxViewModel::FFilterSandboxViewModel(TAttribute<TArray<TSharedRef<ISandboxColumnBehavior>>> InVisibleColumns)
```

[Разбор связанной реализации](symbols-0159.md#sym-158648)

<a id="sym-158655"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::GetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.h, строка 24 · prototype

```
FText UE::SandboxedEditing::FFilterSandboxViewModel::GetSearchText() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158650)

Комментарий исходника

```
@return Current search text
```

<a id="sym-158656"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::SetSearchText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.h, строка 26 · prototype

```
void UE::SandboxedEditing::FFilterSandboxViewModel::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0159.md#sym-158651)

Комментарий исходника

```
Sets the search text. Will trigger a refilter.
```

<a id="sym-158657"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::PassesFilter

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.h, строка 29 · prototype

```
bool UE::SandboxedEditing::FFilterSandboxViewModel::PassesFilter(const TSharedRef<FSandboxListItem> & InItem) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158652)

Комментарий исходника

```
@return Whether the item can be displayed.
```

<a id="sym-158658"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::OnFilterChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.h, строка 32 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FFilterSandboxViewModel::OnFilterChanged()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnFilterChangedDelegate
```

<a id="sym-158659"></a>

## UE::SandboxedEditing::FFilterSandboxViewModel::ItemToString

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/FilterSandboxViewModel.h, строка 46 · prototype

```
void UE::SandboxedEditing::FFilterSandboxViewModel::ItemToString(const TSharedRef<FSandboxListItem> & InItem,TArray<FString> & OutSearchTerms)
```

[Разбор связанной реализации](symbols-0159.md#sym-158653)

Комментарий исходника

```
Converts an item to string.
```

<a id="sym-158660"></a>

## UE::SandboxedEditing::FMakeSandboxColumnWidgetArgs::FMakeSandboxColumnWidgetArgs

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/ISandboxColumnWidgetFactory.h, строка 26 · function

```
UE::SandboxedEditing::FMakeSandboxColumnWidgetArgs::FMakeSandboxColumnWidgetArgs(TSharedPtr<FSandboxListItem> InRowData,TAttribute<FText> InHighlightText,FIsSelected InIsSelectedDelegate)
```

AST · строки 26–30

```
27 Инициализирует — : RowData(MoveTemp(InRowData)) , HighlightText(MoveTemp(InHighlightText)) , IsSelectedDelegate(MoveTemp(InIsSelectedDelegate))
30 Пустое тело функции.
```

<a id="sym-158661"></a>

## UE::SandboxedEditing::ISandboxColumnWidgetFactory::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/ISandboxColumnWidgetFactory.h, строка 39 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::ISandboxColumnWidgetFactory::MakeColumnArguments()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158662"></a>

## UE::SandboxedEditing::ISandboxColumnWidgetFactory::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/ISandboxColumnWidgetFactory.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::ISandboxColumnWidgetFactory::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-158663"></a>

## UE::SandboxedEditing::ISandboxColumnWidgetFactory::~ISandboxColumnWidgetFactory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/ISandboxColumnWidgetFactory.h, строка 44 · prototype

```
UE::SandboxedEditing::ISandboxColumnWidgetFactory::~ISandboxColumnWidgetFactory()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-158664"></a>

## UE::SandboxedEditing::FSandboxColumnRegistry::GetBehaviorArray

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxColumnRegistry.h, строка 21 · function

```
TArray<TSharedRef<ISandboxColumnBehavior>> UE::SandboxedEditing::FSandboxColumnRegistry::GetBehaviorArray() const
```

AST · строки 21–26

```
23 Объявляет — TArray<TSharedRef<ISandboxColumnBehavior>> Columns;
24 Вызывает ColumnBehaviors.GenerateValueArray(Columns)
25 Возвращает Columns
```

<a id="sym-158665"></a>

## UE::SandboxedEditing::FSandboxListItem::FSandboxListItem

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListItem.h, строка 17 · function

```
UE::SandboxedEditing::FSandboxListItem::FSandboxListItem(FSandboxInfo SandboxInfo)
```

AST · строки 17–19

```
18 Инициализирует — : SandboxInfo(MoveTemp(SandboxInfo))
19 Пустое тело функции.
```

<a id="sym-158666"></a>

## UE::SandboxedEditing::FSandboxListViewModel::FSandboxListViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 14 · function

```
UE::SandboxedEditing::FSandboxListViewModel::FSandboxListViewModel(const TSharedRef<FSandboxSystemModel> & InSandboxModel,const TSharedRef<FFilterSandboxViewModel> & InFilterViewModel,TMap<FName,TSharedRef<ISandboxColumnBehavior>> InColumns)
```

AST · строки 14–26

```
18 Инициализирует — : SandboxModel(InSandboxModel) , FilterViewModel(InFilterViewModel) , Columns(MoveTemp(InColumns))
22 Вызывает RefreshItems()
24 Вызывает SandboxModel->OnKnownSandboxesChanged().AddRaw(this, &FSandboxListViewModel::RefreshItems)
25 Вызывает FilterViewModel->OnFilterChanged().AddRaw(this, &FSandboxListViewModel::FilterItems)
```

<a id="sym-158667"></a>

## UE::SandboxedEditing::FSandboxListViewModel::~FSandboxListViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 28 · function

```
UE::SandboxedEditing::FSandboxListViewModel::~FSandboxListViewModel()
```

AST · строки 28–32

```
30 Вызывает SandboxModel->OnKnownSandboxesChanged().RemoveAll(this)
31 Вызывает FilterViewModel->OnFilterChanged().RemoveAll(this)
```

<a id="sym-158668"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetDisplayedColumns

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 34 · function

```
TArray<FName> UE::SandboxedEditing::FSandboxListViewModel::GetDisplayedColumns() const
```

AST · строки 34–45

```
36 Объявляет — TArray<FName> ColumnIds;
37 Перебор — for (const auto& Pair : Columns)
39   Если (!HiddenColumns.Contains(Pair.Key))
41     Вызывает ColumnIds.Add(Pair.Key)
44 Возвращает ColumnIds
```

<a id="sym-158669"></a>

## UE::SandboxedEditing::FSandboxListViewModel::IsColumnVisible

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 47 · function

```
bool UE::SandboxedEditing::FSandboxListViewModel::IsColumnVisible(FName InColumnName) const
```

AST · строки 47–50

```
49 Возвращает !HiddenColumns.Contains(InColumnName)
```

<a id="sym-158670"></a>

## UE::SandboxedEditing::FSandboxListViewModel::SetColumnVisibility

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 52 · function

```
void UE::SandboxedEditing::FSandboxListViewModel::SetColumnVisibility(FName InColumnName,bool bIsVisible)
```

AST · строки 52–76

```
55 Если (InColumnName == NameSandboxColumn)
57   Завершает вызов без значения
60 Объявляет — const bool bIsCurrentlyVisible = !HiddenColumns.Contains(InColumnName);
61 Если (bIsVisible == bIsCurrentlyVisible)
63   Завершает вызов без значения
66 Если (bIsVisible)
68   Вызывает HiddenColumns.Remove(InColumnName)
70 Иначе
72   Вызывает HiddenColumns.Add(InColumnName)
75 Вызывает OnItemsChangedDelegate.Broadcast()
```

<a id="sym-158671"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetSortPriority

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 78 · function

```
EColumnSortPriority::Type UE::SandboxedEditing::FSandboxListViewModel::GetSortPriority(FName InColumnName) const
```

AST · строки 78–82

```
81 Возвращает EColumnSortPriority::None
```

<a id="sym-158672"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 84 · function

```
EColumnSortMode::Type UE::SandboxedEditing::FSandboxListViewModel::GetSortMode(FName InColumnName) const
```

AST · строки 84–88

```
87 Возвращает EColumnSortMode::None
```

<a id="sym-158673"></a>

## UE::SandboxedEditing::FSandboxListViewModel::SetSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 90 · function

```
void UE::SandboxedEditing::FSandboxListViewModel::SetSortMode(const EColumnSortPriority::Type InSortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-158674"></a>

## UE::SandboxedEditing::FSandboxListViewModel::RefreshItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 95 · function

```
void UE::SandboxedEditing::FSandboxListViewModel::RefreshItems()
```

AST · строки 95–122

```
97 Объявляет — bool bMadeChanges = false;
98 Объявляет — TArray<TSharedPtr<FSandboxListItem>> OldItems = MoveTemp(AllUnfilteredItems);
99 Вызывает SandboxModel->ForEachSandbox([this, &bMadeChanges, &OldItems](const FSandboxInfo& Info) { const TSharedPtr<FSandboxListItem>* ReusedItem = OldItems.FindByPredicate([&Info](const TSharedPtr<FSandboxListItem>& Item) { return FPaths::IsSamePath(Item->SandboxInfo.SandboxRoot, Info.SandboxRoot); }); if (ReusedItem) { ReusedItem->Get()->SandboxInfo = Info; // Do this to make sure name and description are up to date. AllUnfilteredItems.Add(*ReusedItem); } else { bMadeChanges = true; AllUnfilteredItems.Emplace(MakeShared<FSandboxListItem>(Info)); } })
117 Обновляет bMadeChanges операцией |= с OldItems.Num() != AllUnfilteredItems.Num()
118 Если (bMadeChanges)
120   Вызывает FilterItems()
```

<a id="sym-158675"></a>

## UE::SandboxedEditing::FSandboxListViewModel::RefreshItems::__anon1989caab0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 100 · function

```
UE::SandboxedEditing::FSandboxListViewModel::RefreshItems::__anon1989caab0102(const FSandboxInfo& Info)
```

Лямбда AST · строки 100–115

```
99 Захват лямбды — [this, &bMadeChanges, &OldItems]
101 Объявляет — const TSharedPtr<FSandboxListItem>* ReusedItem = OldItems.FindByPredicate([&Info](const TSharedPtr<FSandboxListItem>& Item) { return FPaths::IsSamePath(Item->SandboxInfo.SandboxRoot, Info.SandboxRoot); });
105 Если (ReusedItem)
107   Записывает в ReusedItem->Get()->SandboxInfo значение Info
108   Вызывает AllUnfilteredItems.Add(*ReusedItem)
110 Иначе
112   Записывает в bMadeChanges значение true
113   Вызывает AllUnfilteredItems.Emplace(MakeShared<FSandboxListItem>(Info))
```

<a id="sym-158676"></a>

## UE::SandboxedEditing::FSandboxListViewModel::RefreshItems::__anon1989caab0102::__anon1989caab0202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 102 · function

```
UE::SandboxedEditing::FSandboxListViewModel::RefreshItems::__anon1989caab0102::__anon1989caab0202(const TSharedPtr<FSandboxListItem>& Item)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&Info]
103 Возвращает FPaths::IsSamePath(Item->SandboxInfo.SandboxRoot, Info.SandboxRoot)
```

<a id="sym-158677"></a>

## UE::SandboxedEditing::FSandboxListViewModel::FilterItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 124 · function

```
void UE::SandboxedEditing::FSandboxListViewModel::FilterItems()
```

AST · строки 124–138

```
126 Вызывает FilteredItems.Empty(AllUnfilteredItems.Num())
128 Перебор — for (const TSharedPtr<FSandboxListItem>& Item : AllUnfilteredItems)
130   Если (ensure(Item) && FilterViewModel->PassesFilter(Item.ToSharedRef()))
132     Вызывает FilteredItems.Add(Item)
136 Вызывает SortItems()
137 Вызывает OnItemsChangedDelegate.Broadcast()
```

<a id="sym-158678"></a>

## UE::SandboxedEditing::FSandboxListViewModel::SortItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.cpp, строка 140 · function

```
void UE::SandboxedEditing::FSandboxListViewModel::SortItems()
```

Передаёт управление AllUnfilteredItems.Sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–144

```
143 Вызывает AllUnfilteredItems.Sort()
```

<a id="sym-158679"></a>

## UE::SandboxedEditing::FSandboxListViewModel::FSandboxListViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 21 · prototype

```
UE::SandboxedEditing::FSandboxListViewModel::FSandboxListViewModel(const TSharedRef<FSandboxSystemModel> & InSandboxModel,const TSharedRef<FFilterSandboxViewModel> & InFilterViewModel,TMap<FName,TSharedRef<ISandboxColumnBehavior>> InColumns)
```

[Разбор связанной реализации](symbols-0159.md#sym-158666)

<a id="sym-158680"></a>

## UE::SandboxedEditing::FSandboxListViewModel::~FSandboxListViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 25 · prototype

```
UE::SandboxedEditing::FSandboxListViewModel::~FSandboxListViewModel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158667)

<a id="sym-158681"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 28 · function

```
const TArray<TSharedPtr<FSandboxListItem>> & UE::SandboxedEditing::FSandboxListViewModel::GetItems() const
```

Границы Ctags · строки 28–28

```
28 Возвращает FilteredItems
```

<a id="sym-158682"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetDisplayedColumns

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 31 · prototype

```
TArray<FName> UE::SandboxedEditing::FSandboxListViewModel::GetDisplayedColumns() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158668)

Комментарий исходника

```
@return The columns that should be displayed (taking visibility into account).
```

<a id="sym-158683"></a>

## UE::SandboxedEditing::FSandboxListViewModel::IsColumnVisible

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 34 · prototype

```
bool UE::SandboxedEditing::FSandboxListViewModel::IsColumnVisible(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158669)

Комментарий исходника

```
@return Whether a column is visible. Name column is always visible.
```

<a id="sym-158684"></a>

## UE::SandboxedEditing::FSandboxListViewModel::SetColumnVisibility

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 37 · prototype

```
void UE::SandboxedEditing::FSandboxListViewModel::SetColumnVisibility(FName InColumnName,bool bIsVisible)
```

[Разбор связанной реализации](symbols-0159.md#sym-158670)

Комментарий исходника

```
Sets whether a column is visible. Name column cannot be hidden.
```

<a id="sym-158685"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetSortPriority

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 40 · prototype

```
EColumnSortPriority::Type UE::SandboxedEditing::FSandboxListViewModel::GetSortPriority(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158671)

Комментарий исходника

```
@return The priority with which the column is sorted.
```

<a id="sym-158686"></a>

## UE::SandboxedEditing::FSandboxListViewModel::GetSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 42 · prototype

```
EColumnSortMode::Type UE::SandboxedEditing::FSandboxListViewModel::GetSortMode(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158672)

Комментарий исходника

```
@return How the column is sorted
```

<a id="sym-158687"></a>

## UE::SandboxedEditing::FSandboxListViewModel::SetSortMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 44 · prototype

```
void UE::SandboxedEditing::FSandboxListViewModel::SetSortMode(const EColumnSortPriority::Type InSortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0159.md#sym-158673)

Комментарий исходника

```
Changes the sort mode for the given column
```

<a id="sym-158688"></a>

## UE::SandboxedEditing::FSandboxListViewModel::OnItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 47 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxListViewModel::OnItemsChanged()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnItemsChangedDelegate
```

<a id="sym-158689"></a>

## UE::SandboxedEditing::FSandboxListViewModel::RefreshItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 71 · prototype

```
void UE::SandboxedEditing::FSandboxListViewModel::RefreshItems()
```

[Разбор связанной реализации](symbols-0159.md#sym-158674)

Комментарий исходника

```
Updates AllUnfilteredItems from the model. Tries to retain preexisting items.
```

<a id="sym-158690"></a>

## UE::SandboxedEditing::FSandboxListViewModel::FilterItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 74 · prototype

```
void UE::SandboxedEditing::FSandboxListViewModel::FilterItems()
```

[Разбор связанной реализации](symbols-0159.md#sym-158677)

<a id="sym-158691"></a>

## UE::SandboxedEditing::FSandboxListViewModel::SortItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/List/SandboxListViewModel.h, строка 77 · prototype

```
void UE::SandboxedEditing::FSandboxListViewModel::SortItems()
```

[Разбор связанной реализации](symbols-0159.md#sym-158678)

Комментарий исходника

```
Sorts the items.
```

<a id="sym-158692"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::FPersistOperationViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 11 · function

```
UE::SandboxedEditing::FPersistOperationViewModel::FPersistOperationViewModel(FPersistSandboxWorkflow & InWorkflow)
```

AST · строки 11–14

```
12 Инициализирует — : Workflow(InWorkflow) , FilesMarkedForPersist(true, Workflow.GetPersistableFiles().NonSandboxPaths.Num())
14 Пустое тело функции.
```

<a id="sym-158693"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::ConfirmPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 16 · function

```
void UE::SandboxedEditing::FPersistOperationViewModel::ConfirmPersist() const
```

AST · строки 16–31

```
18 Объявляет — TArray<FString> FilesToPersist;
19 Объявляет — const TArray<FString>& NonSandboxPaths = GetPersistableFiles().NonSandboxPaths;
20 Цикл — for (int32 Index = 0; Index < NonSandboxPaths.Num(); ++Index)
22   Если (IsFileMarkedForPersist(Index))
24     Вызывает FilesToPersist.Add(NonSandboxPaths[Index])
28 Вызывает Workflow.ConfirmPersist( MoveTemp(FilesToPersist) )
```

<a id="sym-158694"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::CancelPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 33 · function

```
void UE::SandboxedEditing::FPersistOperationViewModel::CancelPersist() const
```

Передаёт управление Workflow.CancelPersist без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Workflow.CancelPersist()
```

<a id="sym-158695"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::SetFilePersisted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 38 · function

```
void UE::SandboxedEditing::FPersistOperationViewModel::SetFilePersisted(int32 InIndex,bool bShouldPersist)
```

AST · строки 38–41

```
40 Записывает в FilesMarkedForPersist[InIndex] значение bShouldPersist
```

<a id="sym-158696"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::IsFileMarkedForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 43 · function

```
bool UE::SandboxedEditing::FPersistOperationViewModel::IsFileMarkedForPersist(int32 InIndex) const
```

Возвращает результат индексирования FilesMarkedForPersist значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа FilesMarkedForPersist.

AST · строки 43–46

```
45 Возвращает FilesMarkedForPersist[InIndex]
```

<a id="sym-158697"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::SetAllFilesPersisted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 48 · function

```
void UE::SandboxedEditing::FPersistOperationViewModel::SetAllFilesPersisted(bool bAllFiles)
```

AST · строки 48–51

```
50 Записывает в FilesMarkedForPersist значение TBitArray(bAllFiles, Workflow.GetPersistableFiles().NonSandboxPaths.Num())
```

<a id="sym-158698"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::AreAllFilesMarkedForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 53 · function

```
bool UE::SandboxedEditing::FPersistOperationViewModel::AreAllFilesMarkedForPersist() const
```

Возвращает результат Algo::AllOf с аргументами FilesMarkedForPersist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Algo::AllOf(FilesMarkedForPersist)
```

<a id="sym-158699"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::AreAnyFilesMarkedForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 58 · function

```
bool UE::SandboxedEditing::FPersistOperationViewModel::AreAnyFilesMarkedForPersist() const
```

Возвращает результат Algo::AnyOf с аргументами FilesMarkedForPersist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Algo::AnyOf(FilesMarkedForPersist)
```

<a id="sym-158700"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::GetPersistableFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.cpp, строка 63 · function

```
const FileSandboxCore::FGatheredFileChanges & UE::SandboxedEditing::FPersistOperationViewModel::GetPersistableFiles() const
```

Возвращает результат Workflow.GetPersistableFiles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–66

```
65 Возвращает Workflow.GetPersistableFiles()
```

<a id="sym-158701"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::FPersistOperationViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 18 · prototype

```
UE::SandboxedEditing::FPersistOperationViewModel::FPersistOperationViewModel(FPersistSandboxWorkflow & InWorkflow UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-158702"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::ConfirmPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 21 · prototype

```
void UE::SandboxedEditing::FPersistOperationViewModel::ConfirmPersist() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158693)

Комментарий исходника

```
Persists the files selected so far. Any follow-up operation, such as leaving the sandbox, will be performed.
```

<a id="sym-158703"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::CancelPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 24 · prototype

```
void UE::SandboxedEditing::FPersistOperationViewModel::CancelPersist() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158694)

Комментарий исходника

```
Cancels the workflow. No follow-up operation, such as leaving the sandbox, will be performed.
```

<a id="sym-158704"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::SetFilePersisted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 30 · prototype

```
void UE::SandboxedEditing::FPersistOperationViewModel::SetFilePersisted(int32 InIndex,bool bShouldPersist)
```

[Разбор связанной реализации](symbols-0159.md#sym-158695)

Комментарий исходника

```
@param InIndex Index to GetPersistableFiles().NonSandboxPaths
@param bShouldPersist Whether the files should be persisted
```

<a id="sym-158705"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::IsFileMarkedForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 35 · prototype

```
bool UE::SandboxedEditing::FPersistOperationViewModel::IsFileMarkedForPersist(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158696)

Комментарий исходника

```
@param InIndex Index to GetPersistableFiles().NonSandboxPaths
@return Whether the file is marked to be persisted
```

<a id="sym-158706"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::SetAllFilesPersisted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 38 · prototype

```
void UE::SandboxedEditing::FPersistOperationViewModel::SetAllFilesPersisted(bool bAllFiles)
```

[Разбор связанной реализации](symbols-0159.md#sym-158697)

Комментарий исходника

```
Marks all files to be persisted.
```

<a id="sym-158707"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::AreAllFilesMarkedForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 41 · prototype

```
bool UE::SandboxedEditing::FPersistOperationViewModel::AreAllFilesMarkedForPersist() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158698)

Комментарий исходника

```
@return Whether all files are marked to be persisted.
```

<a id="sym-158708"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::AreAnyFilesMarkedForPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 43 · prototype

```
bool UE::SandboxedEditing::FPersistOperationViewModel::AreAnyFilesMarkedForPersist() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158699)

Комментарий исходника

```
@return Whether any files are marked for persist.
```

<a id="sym-158709"></a>

## UE::SandboxedEditing::FPersistOperationViewModel::GetPersistableFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistOperationViewModel.h, строка 46 · prototype

```
const FileSandboxCore::FGatheredFileChanges & UE::SandboxedEditing::FPersistOperationViewModel::GetPersistableFiles() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158700)

Комментарий исходника

```
@return The modified files
```

<a id="sym-158710"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::FPersistSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.cpp, строка 12 · function

```
UE::SandboxedEditing::FPersistSandboxViewModel::FPersistSandboxViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 12–14

```
13 Инициализирует — : Model(InModel)
14 Пустое тело функции.
```

<a id="sym-158711"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.cpp, строка 16 · function

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflow(FileSandboxCore::FGatheredFileChanges InFileChanges,TConstArrayView<FString> InPreSelected)
```

AST · строки 16–28

```
18 Если (CanStartPersistWorkflow())
20   Записывает в ActivePersistWorkflow значение MakeUnique<FPersistSandboxWorkflow>(Model, MoveTemp(InFileChanges), FPersistSandboxWorkflow::FCleanupWorkflow::CreateRaw(this, &FPersistSandboxViewModel::OnCleanupPersistWorkflow) )
23   Вызывает OnStartPersistWorkflowDelegate.Broadcast(*ActivePersistWorkflow, InPreSelected)
24   Возвращает true
27 Возвращает false
```

<a id="sym-158712"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflowForActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.cpp, строка 30 · function

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflowForActiveSandbox(TConstArrayView<FString> InPreSelected)
```

AST · строки 30–34

```
32 Объявляет — FileSandboxCore::FGatheredFileChanges FileChanges = Model->GatherActiveFileChanges();
33 Возвращает FileChanges.HasChanges() && StartPersistWorkflow(MoveTemp(FileChanges), InPreSelected)
```

<a id="sym-158713"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.cpp, строка 36 · function

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflow() const
```

AST · строки 36–39

```
38 Возвращает !ActivePersistWorkflow.IsValid()
```

<a id="sym-158714"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflowForActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.cpp, строка 41 · function

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflowForActiveSandbox() const
```

AST · строки 41–44

```
43 Возвращает CanStartPersistWorkflow() && Model->GatherActiveFileChanges().HasChanges()
```

<a id="sym-158715"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::OnCleanupPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.cpp, строка 46 · function

```
void UE::SandboxedEditing::FPersistSandboxViewModel::OnCleanupPersistWorkflow(const FPersistWorkflowUserChoice & InPersistResult)
```

AST · строки 46–61

```
48 Если (InPersistResult.UserAction == EPersistWorkflowAction::Persist)
50   Объявляет — FileSandboxUI::FSlowTaskPersistFeedback ProgressBarFeedback(InPersistResult.FilesToPersist->Num());
51   Вызывает ProgressBarFeedback.SlowTask.MakeDialogDelayed(0.2f)
52   Объявляет — FileSandboxUI::FSummaryPersistFeedback SummaryFeedback(ActivePersistWorkflow->GetPersistableFiles());
53   Объявляет — FileSandboxCore::FAggregatePersistFeedback Aggregate({ &ProgressBarFeedback, &SummaryFeedback });
54   Вызывает Model->PersistFiles(*InPersistResult.FilesToPersist, &Aggregate)
56   Вызывает OnRequestPersistSummaryNotificationDelegate.Broadcast(SummaryFeedback.Summary)
59 Вызывает ActivePersistWorkflow.Reset()
60 Вызывает OnEndPersistWorkflowDelegate.Broadcast(InPersistResult.UserAction)
```

<a id="sym-158716"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 14 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_TwoParams(FPersistSandboxWorkflowDelegate,FPersistSandboxWorkflow &,TConstArrayView<FString>)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FPersistSandboxWorkflowDelegate,FPersistSandboxWorkflow &,TConstArrayView<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-158717"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::FPersistSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 23 · prototype

```
UE::SandboxedEditing::FPersistSandboxViewModel::FPersistSandboxViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158710)

<a id="sym-158718"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 26 · prototype

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflow(FileSandboxCore::FGatheredFileChanges InFileChanges,TConstArrayView<FString> InPreSelected={})
```

[Разбор связанной реализации](symbols-0159.md#sym-158711)

Комментарий исходника

```
Starts the persist workflow.
```

<a id="sym-158719"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflowForActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 31 · prototype

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::StartPersistWorkflowForActiveSandbox(TConstArrayView<FString> InPreSelected={})
```

[Разбор связанной реализации](symbols-0159.md#sym-158712)

Комментарий исходника

```
Starts a persist workflow by using the changes of the active sandbox.
@param
```

<a id="sym-158720"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 34 · prototype

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflow() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158713)

Комментарий исходника

```
@return Whether a persist workflow can be started
```

<a id="sym-158721"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflowForActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 36 · prototype

```
bool UE::SandboxedEditing::FPersistSandboxViewModel::CanStartPersistWorkflowForActiveSandbox() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158714)

Комментарий исходника

```
@return Whether a persist workflow can be started for the active sandbox
```

<a id="sym-158722"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::GetPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 39 · function

```
FPersistSandboxWorkflow * UE::SandboxedEditing::FPersistSandboxViewModel::GetPersistWorkflow() const
```

Возвращает результат ActivePersistWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ActivePersistWorkflow.Get()
```

<a id="sym-158723"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::OnStartPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 42 · function

```
FPersistSandboxWorkflowDelegate & UE::SandboxedEditing::FPersistSandboxViewModel::OnStartPersistWorkflow()
```

Границы Ctags · строки 42–42

```
42 Возвращает OnStartPersistWorkflowDelegate
```

<a id="sym-158724"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::OnEndPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 44 · function

```
FPersistWorkflowActionDelegate & UE::SandboxedEditing::FPersistSandboxViewModel::OnEndPersistWorkflow()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnEndPersistWorkflowDelegate
```

<a id="sym-158725"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::OnRequestPersistSummaryNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 47 · function

```
FRequestPersistSummaryNotificationDelegate & UE::SandboxedEditing::FPersistSandboxViewModel::OnRequestPersistSummaryNotification()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnRequestPersistSummaryNotificationDelegate
```

<a id="sym-158726"></a>

## UE::SandboxedEditing::FPersistSandboxViewModel::OnCleanupPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxViewModel.h, строка 66 · prototype

```
void UE::SandboxedEditing::FPersistSandboxViewModel::OnCleanupPersistWorkflow(const FPersistWorkflowUserChoice & InPersistResult)
```

[Разбор связанной реализации](symbols-0159.md#sym-158715)

Комментарий исходника

```
Handles the workflow ending, possibly persisting InFilesToPersist.
```

<a id="sym-158727"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::FPersistSandboxWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.cpp, строка 11 · function

```
UE::SandboxedEditing::FPersistSandboxWorkflow::FPersistSandboxWorkflow(const TSharedRef<FSandboxSystemModel> & InModel,FileSandboxCore::FGatheredFileChanges InChanges,FCleanupWorkflow InOnWorkflowEnded)
```

AST · строки 11–18

```
15 Инициализирует — : Model(InModel) , OnCleanupWorkflowDelegate(MoveTemp(InOnWorkflowEnded)) , PersistableFiles(InChanges)
18 Пустое тело функции.
```

<a id="sym-158728"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::ConfirmPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.cpp, строка 20 · function

```
void UE::SandboxedEditing::FPersistSandboxWorkflow::ConfirmPersist(TArray<FString> InFilesToPersist) const
```

AST · строки 20–26

```
22 Вызывает EndWorkflow(InFilesToPersist.IsEmpty() ? FPersistWorkflowUserChoice::MakePersistNone() : FPersistWorkflowUserChoice::MakePersist(MoveTemp(InFilesToPersist)) )
```

<a id="sym-158729"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::CancelPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.cpp, строка 28 · function

```
void UE::SandboxedEditing::FPersistSandboxWorkflow::CancelPersist() const
```

AST · строки 28–33

```
30 Вызывает EndWorkflow( FPersistWorkflowUserChoice::MakeCancelled() )
```

<a id="sym-158730"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::EndWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.cpp, строка 35 · function

```
void UE::SandboxedEditing::FPersistSandboxWorkflow::EndWorkflow(const FPersistWorkflowUserChoice & InResult) const
```

AST · строки 35–39

```
37 Вызывает OnWorkflowEndedDelegate.Broadcast()
38 Вызывает OnCleanupWorkflowDelegate.ExecuteIfBound(InResult)
```

<a id="sym-158731"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::DECLARE_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 33 · prototype

```
UE::SandboxedEditing::FPersistSandboxWorkflow::DECLARE_DELEGATE_OneParam(FCleanupWorkflow,const FPersistWorkflowUserChoice &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FCleanupWorkflow,const FPersistWorkflowUserChoice &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158732"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::FPersistSandboxWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 35 · prototype

```
UE::SandboxedEditing::FPersistSandboxWorkflow::FPersistSandboxWorkflow(const TSharedRef<FSandboxSystemModel> & InModel,FileSandboxCore::FGatheredFileChanges InChanges,FCleanupWorkflow InOnWorkflowEnded)
```

[Разбор связанной реализации](symbols-0159.md#sym-158727)

<a id="sym-158733"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::ConfirmPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 41 · prototype

```
void UE::SandboxedEditing::FPersistSandboxWorkflow::ConfirmPersist(TArray<FString> InFilesToPersist) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158728)

Комментарий исходника

```
Persists the files selected so far. Any follow-up operation, such as leaving the sandbox, will be performed.
```

<a id="sym-158734"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::CancelPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 44 · prototype

```
void UE::SandboxedEditing::FPersistSandboxWorkflow::CancelPersist() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158729)

Комментарий исходника

```
Cancels the workflow. No follow-up operation, such as leaving the sandbox, will be performed.
```

<a id="sym-158735"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::GetPersistableFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 47 · function

```
const FileSandboxCore::FGatheredFileChanges & UE::SandboxedEditing::FPersistSandboxWorkflow::GetPersistableFiles() const
```

Границы Ctags · строки 47–47

```
47 Возвращает PersistableFiles
```

<a id="sym-158736"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::OnWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 50 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FPersistSandboxWorkflow::OnWorkflowEnded()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnWorkflowEndedDelegate
```

<a id="sym-158737"></a>

## UE::SandboxedEditing::FPersistSandboxWorkflow::EndWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistSandboxWorkflow.h, строка 65 · prototype

```
void UE::SandboxedEditing::FPersistSandboxWorkflow::EndWorkflow(const FPersistWorkflowUserChoice & InResult) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158730)

<a id="sym-158738"></a>

## UE::SandboxedEditing::FPersistWorkflowUserChoice::MakePersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistWorkflowUserChoice.h, строка 33 · function

```
FPersistWorkflowUserChoice UE::SandboxedEditing::FPersistWorkflowUserChoice::MakePersist(TArray<FString> InFileToPersist)
```

AST · строки 33–36

```
35 Возвращает FPersistWorkflowUserChoice(EPersistWorkflowAction::Persist, MoveTemp(InFileToPersist))
```

<a id="sym-158739"></a>

## UE::SandboxedEditing::FPersistWorkflowUserChoice::MakePersistNone

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistWorkflowUserChoice.h, строка 37 · function

```
FPersistWorkflowUserChoice UE::SandboxedEditing::FPersistWorkflowUserChoice::MakePersistNone()
```

Возвращает результат FPersistWorkflowUserChoice с аргументами EPersistWorkflowAction::PersistNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FPersistWorkflowUserChoice(EPersistWorkflowAction::PersistNone)
```

<a id="sym-158740"></a>

## UE::SandboxedEditing::FPersistWorkflowUserChoice::MakeCancelled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Persist/PersistWorkflowUserChoice.h, строка 38 · function

```
FPersistWorkflowUserChoice UE::SandboxedEditing::FPersistWorkflowUserChoice::MakeCancelled()
```

Возвращает результат FPersistWorkflowUserChoice с аргументами EPersistWorkflowAction::Cancelled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FPersistWorkflowUserChoice(EPersistWorkflowAction::Cancelled)
```

<a id="sym-158741"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::FRenameSandboxWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.cpp, строка 10 · function

```
UE::SandboxedEditing::FRenameSandboxWorkflow::FRenameSandboxWorkflow(FString InRenamedRoot,const TSharedRef<FSandboxSystemModel> & InModel,FSimpleDelegate InOnWorkflowEndedDelegate)
```

AST · строки 10–19

```
15 Инициализирует — : Model(InModel) , RenamedSandboxRoot(MoveTemp(InRenamedRoot)) , InitialName(Model->GetSandboxInfo(RenamedSandboxRoot)->Name) , OnWorkflowEndedDelegate(MoveTemp(InOnWorkflowEndedDelegate))
19 Пустое тело функции.
```

<a id="sym-158742"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::Confirm

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.cpp, строка 21 · function

```
void UE::SandboxedEditing::FRenameSandboxWorkflow::Confirm()
```

AST · строки 21–28

```
23 Если (IsNameValid() && Model->RenameSandbox(RenamedSandboxRoot, NewName))
25   Вызывает OnSandboxRenamedDelegate.Broadcast(InitialName, NewName)
26   Вызывает OnWorkflowEndedDelegate.ExecuteIfBound()
```

<a id="sym-158743"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.cpp, строка 30 · function

```
void UE::SandboxedEditing::FRenameSandboxWorkflow::Cancel()
```

Передаёт управление OnWorkflowEndedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает OnWorkflowEndedDelegate.ExecuteIfBound()
```

<a id="sym-158744"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::IsNameValid

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.cpp, строка 35 · function

```
bool UE::SandboxedEditing::FRenameSandboxWorkflow::IsNameValid(FText * OutErrorText) const
```

AST · строки 35–43

```
37 Если (!bHasChangedName)
39   Возвращает true
42 Возвращает Model->CanRenameSandbox(RenamedSandboxRoot, NewName, OutErrorText)
```

<a id="sym-158745"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 11 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSandboxRenamed,const FString &,const FString &)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSandboxRenamed,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-158746"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::FRenameSandboxWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 20 · prototype

```
UE::SandboxedEditing::FRenameSandboxWorkflow::FRenameSandboxWorkflow(FString InRenamedRoot,const TSharedRef<FSandboxSystemModel> & InModel,FSimpleDelegate InOnWorkflowEndedDelegate)
```

[Разбор связанной реализации](symbols-0159.md#sym-158741)

<a id="sym-158747"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::Confirm

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 26 · prototype

```
void UE::SandboxedEditing::FRenameSandboxWorkflow::Confirm()
```

[Разбор связанной реализации](symbols-0159.md#sym-158742)

Комментарий исходника

```
Renames the sandbox if the name is valid, and stops the operation if successful.
```

<a id="sym-158748"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 28 · prototype

```
void UE::SandboxedEditing::FRenameSandboxWorkflow::Cancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158743)

Комментарий исходника

```
Cancels the operation.
```

<a id="sym-158749"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::SetName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 31 · function

```
void UE::SandboxedEditing::FRenameSandboxWorkflow::SetName(FString InName)
```

AST · строки 31–35

```
33 Обновляет bHasChangedName операцией |= с InitialName != InName
34 Записывает в NewName значение InName
```

<a id="sym-158750"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::IsNameValid

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 38 · prototype

```
bool UE::SandboxedEditing::FRenameSandboxWorkflow::IsNameValid(FText * OutErrorText=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158744)

Комментарий исходника

```
@return Whether the current name is valid, and an optional error message if this function returns false.
```

<a id="sym-158751"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::GetRenamedSandboxRoot

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 41 · function

```
const FString & UE::SandboxedEditing::FRenameSandboxWorkflow::GetRenamedSandboxRoot() const
```

Границы Ctags · строки 41–41

```
41 Возвращает RenamedSandboxRoot
```

<a id="sym-158752"></a>

## UE::SandboxedEditing::FRenameSandboxWorkflow::OnSandboxRenamed

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/RenameSandboxWorkflow.h, строка 44 · function

```
FOnSandboxRenamed & UE::SandboxedEditing::FRenameSandboxWorkflow::OnSandboxRenamed()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnSandboxRenamedDelegate
```

<a id="sym-158753"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::FSandboxControlsViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 11 · function

```
UE::SandboxedEditing::FSandboxControlsViewModel::FSandboxControlsViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 11–13

```
12 Инициализирует — : Model(InModel)
13 Пустое тело функции.
```

<a id="sym-158754"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CancelWorkflows

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 15 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::CancelWorkflows()
```

AST · строки 15–26

```
17 Если (CurrentCreationWorkflow)
19   Вызывает CurrentCreationWorkflow->Cancel()
22 Если (CurrentRenameWorkflow)
24   Вызывает CurrentRenameWorkflow->Cancel()
```

<a id="sym-158755"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 28 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartCreationWorkflow()
```

AST · строки 28–38

```
30 Если (CanStartCreationWorkflow())
32   Записывает в CurrentCreationWorkflow значение MakeUnique<FSandboxCreationWorkflow>( Model, FSimpleDelegate::CreateRaw(this, &FSandboxControlsViewModel::HandleCreationWorkflowEnded) )
36   Вызывает OnCreationWorkflowStartedDelegate.Broadcast(*CurrentCreationWorkflow)
```

<a id="sym-158756"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanStartCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 40 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanStartCreationWorkflow() const
```

AST · строки 40–43

```
42 Возвращает !HasActiveWorkflow()
```

<a id="sym-158757"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 45 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanLoadSandbox(const FString & InSandboxRoot,FText * OutReason) const
```

Возвращает результат Model->CanLoadSandbox с аргументами InSandboxRoot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Model->CanLoadSandbox(InSandboxRoot)
```

<a id="sym-158758"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 50 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox(const FString & InSandboxRoot)
```

AST · строки 50–99

```
52 Если (!CanLoadSandbox(InSandboxRoot))
54   Завершает вызов без значения
57 Если (InMemoryChangesNotification.IsValid())
60   Завершает вызов без значения
64 Объявляет — const TArray<UPackage*> DirtyPackages = Model->GetInMemoryChanges();
65 Если (!DirtyPackages.IsEmpty())
67   Если (CurrentCreationWorkflow)
69     Вызывает CurrentCreationWorkflow->Cancel()
73   Объявляет — const TOptional<FSandboxInfo> SandboxInfo = Model->GetSandboxInfo(InSandboxRoot);
74   Объявляет — const FString SandboxName = SandboxInfo.IsSet() ? SandboxInfo->Name : TEXT("Sandbox");
76   Объявляет — TWeakPtr<FSandboxSystemModel> WeakModel = Model;
78   Записывает в InMemoryChangesNotification значение ShowInMemoryChangesWarning( SandboxName, // OnDiscard: Discard changes and load sandbox [WeakModel, InSandboxRoot]() { if (TSharedPtr<FSandboxSystemModel> Model = WeakModel.Pin()) { Model->RevertDirtyPackages(); Model->LoadSandbox(InSandboxRoot); } }, // OnCancel: Do nothing []() { // User cancelled, do nothing } )
95   Завершает вызов без значения
98 Вызывает LoadSandboxInternal(InSandboxRoot)
```

<a id="sym-158759"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox::__anon8ad8d3f80102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 82 · function

```
UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox::__anon8ad8d3f80102()
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [WeakModel, InSandboxRoot]
83 Если (TSharedPtr<FSandboxSystemModel> Model = WeakModel.Pin())
85   Вызывает Model->RevertDirtyPackages()
86   Вызывает Model->LoadSandbox(InSandboxRoot)
```

<a id="sym-158760"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox::__anon8ad8d3f80202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 91 · function

```
UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox::__anon8ad8d3f80202()
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
91 Пустое тело функции.
```

<a id="sym-158761"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandboxInternal

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 101 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandboxInternal(const FString & InSandboxRoot)
```

AST · строки 101–109

```
103 Если (CurrentCreationWorkflow)
105   Вызывает CurrentCreationWorkflow->Cancel()
108 Вызывает Model->LoadSandbox(InSandboxRoot)
```

<a id="sym-158762"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanDeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 111 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanDeleteSandbox(const FString & InSandboxRoot,FText * OutReason) const
```

Возвращает результат Model->CanDeleteSandbox с аргументами InSandboxRoot, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Model->CanDeleteSandbox(InSandboxRoot, OutReason)
```

<a id="sym-158763"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::DeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 116 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::DeleteSandbox(const FString & InSandboxRoot)
```

AST · строки 116–120

```
118 Вызывает CancelWorkflows()
119 Вызывает Model->DeleteSandbox(InSandboxRoot)
```

<a id="sym-158764"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanRenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 122 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanRenameSandbox(const FString & InSandboxRoot,FText * OutError) const
```

AST · строки 122–125

```
124 Возвращает !HasActiveWorkflow() && Model->IsAllowedToRenameSandbox(InSandboxRoot, OutError)
```

<a id="sym-158765"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartRenameWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 127 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartRenameWorkflow(const FString & InSandboxRoot)
```

AST · строки 127–137

```
129 Если (CanRenameSandbox(InSandboxRoot))
131   Записывает в CurrentRenameWorkflow значение MakeUnique<FRenameSandboxWorkflow>( InSandboxRoot, Model, FSimpleDelegate::CreateRaw(this, &FSandboxControlsViewModel::HandleRenameWorkflowEnded) )
135   Вызывает OnRenameWorkflowStartedDelegate.Broadcast(*CurrentRenameWorkflow)
```

<a id="sym-158766"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanStartExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 139 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanStartExportWorkflow() const
```

AST · строки 139–142

```
141 Возвращает !HasActiveWorkflow()
```

<a id="sym-158767"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 144 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartExportWorkflow(const TArray<FString> & InSandboxRoots)
```

AST · строки 144–154

```
146 Если (CanStartExportWorkflow() && !InSandboxRoots.IsEmpty())
148   Записывает в CurrentExportWorkflow значение MakeUnique<FExportWorkflow>( InSandboxRoots, FSimpleDelegate::CreateRaw(this, &FSandboxControlsViewModel::HandleExportWorkflowEnded) )
152   Вызывает OnExportWorkflowStartedDelegate.Broadcast(*CurrentExportWorkflow)
```

<a id="sym-158768"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanStartImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 156 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanStartImportWorkflow() const
```

AST · строки 156–159

```
158 Возвращает !HasActiveWorkflow()
```

<a id="sym-158769"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 161 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartImportWorkflow()
```

AST · строки 161–170

```
163 Если (CanStartImportWorkflow())
165   Записывает в CurrentImportWorkflow значение MakeUnique<FImportWorkflow>( FSimpleDelegate::CreateRaw(this, &FSandboxControlsViewModel::HandleImportWorkflowEnded) )
168   Вызывает OnImportWorkflowStartedDelegate.Broadcast(*CurrentImportWorkflow)
```

<a id="sym-158770"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleCreationWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 172 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleCreationWorkflowEnded()
```

AST · строки 172–176

```
174 Вызывает CurrentCreationWorkflow.Reset()
175 Вызывает OnCreationWorkflowEndedDelegate.Broadcast()
```

<a id="sym-158771"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleRenameWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 178 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleRenameWorkflowEnded()
```

AST · строки 178–182

```
180 Вызывает CurrentRenameWorkflow.Reset()
181 Вызывает OnRenameWorkflowEndedDelegate.Broadcast()
```

<a id="sym-158772"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleExportWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 184 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleExportWorkflowEnded()
```

AST · строки 184–188

```
186 Вызывает CurrentExportWorkflow.Reset()
187 Вызывает OnExportWorkflowEndedDelegate.Broadcast()
```

<a id="sym-158773"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleImportWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.cpp, строка 190 · function

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleImportWorkflowEnded()
```

AST · строки 190–194

```
192 Вызывает CurrentImportWorkflow.Reset()
193 Вызывает OnImportWorkflowEndedDelegate.Broadcast()
```

<a id="sym-158774"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 19 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FCreationWorkflowDelegate,FSandboxCreationWorkflow &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FCreationWorkflowDelegate,FSandboxCreationWorkflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158775"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 20 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FRenameWorkflowDelegate,FRenameSandboxWorkflow &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FRenameWorkflowDelegate,FRenameSandboxWorkflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158776"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 21 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FExportWorkflowDelegate,FExportWorkflow &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FExportWorkflowDelegate,FExportWorkflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158777"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 22 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FImportWorkflowDelegate,FImportWorkflow &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FImportWorkflowDelegate,FImportWorkflow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158778"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::FSandboxControlsViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 34 · prototype

```
UE::SandboxedEditing::FSandboxControlsViewModel::FSandboxControlsViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158753)

<a id="sym-158779"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CancelWorkflows

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 37 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::CancelWorkflows()
```

[Разбор связанной реализации](symbols-0159.md#sym-158754)

Комментарий исходника

```
Cancels any workflows that may be active.
```

<a id="sym-158780"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 40 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartCreationWorkflow()
```

[Разбор связанной реализации](symbols-0159.md#sym-158755)

Комментарий исходника

```
Starts a workflow for creating a new sandbox.
```

<a id="sym-158781"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanStartCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 42 · prototype

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanStartCreationWorkflow() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158756)

Комментарий исходника

```
@return Whether a new sandbox creation workflow can currently be started.
```

<a id="sym-158782"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 44 · function

```
FSandboxCreationWorkflow * UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentCreationWorkflow() const
```

Возвращает результат CurrentCreationWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает CurrentCreationWorkflow.Get()
```

<a id="sym-158783"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 47 · prototype

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanLoadSandbox(const FString & InSandboxRoot,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158757)

Комментарий исходника

```
@return Whether the sandbox can be loaded.
```

<a id="sym-158784"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 49 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandbox(const FString & InSandboxRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158758)

Комментарий исходника

```
Loads the sandbox.
```

<a id="sym-158785"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanDeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 52 · prototype

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanDeleteSandbox(const FString & InSandboxRoot,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158762)

Комментарий исходника

```
@return Whether the sandbox can be deleted.
```

<a id="sym-158786"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::DeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 54 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::DeleteSandbox(const FString & InSandboxRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158763)

Комментарий исходника

```
Deletes the sandbox.
```

<a id="sym-158787"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanRenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 57 · prototype

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanRenameSandbox(const FString & InSandboxRoot,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158764)

Комментарий исходника

```
@return Whether a rename operation can be started for the sandbox.
```

<a id="sym-158788"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartRenameWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 59 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartRenameWorkflow(const FString & InSandboxRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158765)

Комментарий исходника

```
Starts a rename operation for the sandbox.
```

<a id="sym-158789"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentRenameWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 61 · function

```
FRenameSandboxWorkflow * UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentRenameWorkflow() const
```

Возвращает результат CurrentRenameWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает CurrentRenameWorkflow.Get()
```

<a id="sym-158790"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanStartExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 64 · prototype

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanStartExportWorkflow() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158766)

Комментарий исходника

```
@return Whether an export operation can be performed.
```

<a id="sym-158791"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 66 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartExportWorkflow(const TArray<FString> & InSandboxRoots)
```

[Разбор связанной реализации](symbols-0159.md#sym-158767)

Комментарий исходника

```
Starts an export workflow
```

<a id="sym-158792"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 68 · function

```
FExportWorkflow * UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentExportWorkflow() const
```

Возвращает результат CurrentExportWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает CurrentExportWorkflow.Get()
```

<a id="sym-158793"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::CanStartImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 71 · prototype

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::CanStartImportWorkflow() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158768)

Комментарий исходника

```
@return Whether an import operation can be performed.
```

<a id="sym-158794"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::StartImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 73 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::StartImportWorkflow()
```

[Разбор связанной реализации](symbols-0159.md#sym-158769)

Комментарий исходника

```
Starts an import workflow.
```

<a id="sym-158795"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 75 · function

```
FImportWorkflow * UE::SandboxedEditing::FSandboxControlsViewModel::GetCurrentImportWorkflow() const
```

Возвращает результат CurrentImportWorkflow.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает CurrentImportWorkflow.Get()
```

<a id="sym-158796"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnCreationWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 78 · function

```
FCreationWorkflowDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnCreationWorkflowStarted()
```

Границы Ctags · строки 78–78

```
78 Возвращает OnCreationWorkflowStartedDelegate
```

<a id="sym-158797"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnCreationWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 80 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnCreationWorkflowEnded()
```

Границы Ctags · строки 80–80

```
80 Возвращает OnCreationWorkflowEndedDelegate
```

<a id="sym-158798"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnRenameWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 83 · function

```
FRenameWorkflowDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnRenameWorkflowStarted()
```

Границы Ctags · строки 83–83

```
83 Возвращает OnRenameWorkflowStartedDelegate
```

<a id="sym-158799"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnRenameWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 85 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnRenameWorkflowEnded()
```

Границы Ctags · строки 85–85

```
85 Возвращает OnRenameWorkflowEndedDelegate
```

<a id="sym-158800"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnExportWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 88 · function

```
FExportWorkflowDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnExportWorkflowStarted()
```

Границы Ctags · строки 88–88

```
88 Возвращает OnExportWorkflowStartedDelegate
```

<a id="sym-158801"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnExportWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 90 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnExportWorkflowEnded()
```

Границы Ctags · строки 90–90

```
90 Возвращает OnExportWorkflowEndedDelegate
```

<a id="sym-158802"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnImportWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 93 · function

```
FImportWorkflowDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnImportWorkflowStarted()
```

Границы Ctags · строки 93–93

```
93 Возвращает OnImportWorkflowStartedDelegate
```

<a id="sym-158803"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::OnImportWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 95 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxControlsViewModel::OnImportWorkflowEnded()
```

Границы Ctags · строки 95–95

```
95 Возвращает OnImportWorkflowEndedDelegate
```

<a id="sym-158804"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandboxInternal

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 100 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::LoadSandboxInternal(const FString & InSandboxRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158761)

Комментарий исходника

```
Loads the sandbox without checking for in-memory changes.
```

<a id="sym-158805"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleCreationWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 138 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleCreationWorkflowEnded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158770)

Комментарий исходника

```
Called by CurrentCreationWorkflow when the workflow ends.
```

<a id="sym-158806"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleRenameWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 140 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleRenameWorkflowEnded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158771)

Комментарий исходника

```
Called by CurrentRenameWorkflow when the workflow ends.
```

<a id="sym-158807"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleExportWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 142 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleExportWorkflowEnded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158772)

Комментарий исходника

```
Called by CurrentExportWorkflow when the workflow ends.
```

<a id="sym-158808"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HandleImportWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 144 · prototype

```
void UE::SandboxedEditing::FSandboxControlsViewModel::HandleImportWorkflowEnded()
```

[Разбор связанной реализации](symbols-0159.md#sym-158773)

Комментарий исходника

```
Called by CurrentImportWorkflow when the workflow ends.
```

<a id="sym-158809"></a>

## UE::SandboxedEditing::FSandboxControlsViewModel::HasActiveWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxControlsViewModel.h, строка 147 · function

```
bool UE::SandboxedEditing::FSandboxControlsViewModel::HasActiveWorkflow() const
```

AST · строки 147–147

```
147 Возвращает CurrentCreationWorkflow || CurrentRenameWorkflow || CurrentExportWorkflow || CurrentImportWorkflow
```

<a id="sym-158810"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::FSandboxCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 10 · function

```
UE::SandboxedEditing::FSandboxCreationWorkflow::FSandboxCreationWorkflow(const TSharedRef<FSandboxSystemModel> & InModel,FSimpleDelegate InOnWorkflowEndedDelegate)
```

AST · строки 10–13

```
11 Инициализирует — : Model(InModel) , OnWorkflowEndedDelegate(MoveTemp(InOnWorkflowEndedDelegate))
13 Пустое тело функции.
```

<a id="sym-158811"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::Confirm

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 15 · function

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::Confirm()
```

AST · строки 15–28

```
17 Если (!CanConfirm())
19   Завершает вызов без значения
22 Если (!Model->CreateNewSandbox(FCreateSandboxArgs(Name, Description)))
24   Завершает вызов без значения
27 Вызывает OnWorkflowEndedDelegate.ExecuteIfBound()
```

<a id="sym-158812"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 30 · function

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::Cancel()
```

Передаёт управление OnWorkflowEndedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает OnWorkflowEndedDelegate.ExecuteIfBound()
```

<a id="sym-158813"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::CanConfirm

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 35 · function

```
bool UE::SandboxedEditing::FSandboxCreationWorkflow::CanConfirm(FText * OutReason) const
```

AST · строки 35–38

```
37 Возвращает IsValidName(Name, OutReason) && Model->CanCreateNewSandbox(Name, OutReason)
```

<a id="sym-158814"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::SetName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 40 · function

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::SetName(const FString & InNewName)
```

Выполняет присваивание Name из InNewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Name значение InNewName
```

<a id="sym-158815"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::IsValidName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 45 · function

```
bool UE::SandboxedEditing::FSandboxCreationWorkflow::IsValidName(const FString & InName,FText * OutReason) const
```

Возвращает результат Model->CanCreateNewSandbox с аргументами InName, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Model->CanCreateNewSandbox(InName, OutReason)
```

<a id="sym-158816"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::SetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.cpp, строка 50 · function

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::SetDescription(const FString & InNewDescription)
```

Выполняет присваивание Description из InNewDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в Description значение InNewDescription
```

<a id="sym-158817"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::FSandboxCreationWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 22 · prototype

```
UE::SandboxedEditing::FSandboxCreationWorkflow::FSandboxCreationWorkflow(const TSharedRef<FSandboxSystemModel> & InModel,FSimpleDelegate InOnWorkflowEndedDelegate)
```

[Разбор связанной реализации](symbols-0159.md#sym-158810)

<a id="sym-158818"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::Confirm

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 25 · prototype

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::Confirm()
```

[Разбор связанной реализации](symbols-0159.md#sym-158811)

Комментарий исходника

```
Finishes the workflow, if possible, resulting in the creation of the sandbox.
```

<a id="sym-158819"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 27 · prototype

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::Cancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158812)

Комментарий исходника

```
Stops the workflow.
```

<a id="sym-158820"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::CanConfirm

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 30 · prototype

```
bool UE::SandboxedEditing::FSandboxCreationWorkflow::CanConfirm(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158813)

Комментарий исходника

```
@return Whether the workflow can be confirmed, i.e. whether the sandbox can be created.
```

<a id="sym-158821"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::SetName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 33 · prototype

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::SetName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0159.md#sym-158814)

Комментарий исходника

```
Sets the name the user wants to give the sandbox. The name needn't be valid, however, it will prevent CanConfirm from returning true.
```

<a id="sym-158822"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::IsValidName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 35 · prototype

```
bool UE::SandboxedEditing::FSandboxCreationWorkflow::IsValidName(const FString & InName,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158815)

Комментарий исходника

```
@return Whether this name is a valid name to set.
```

<a id="sym-158823"></a>

## UE::SandboxedEditing::FSandboxCreationWorkflow::SetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxCreationWorkflow.h, строка 38 · prototype

```
void UE::SandboxedEditing::FSandboxCreationWorkflow::SetDescription(const FString & InNewDescription)
```

[Разбор связанной реализации](symbols-0159.md#sym-158816)

Комментарий исходника

```
Sets the description. There are no restrictions on the description.
```

<a id="sym-158824"></a>

## UE::SandboxedEditing::FSandboxMetaDataViewModel::FSandboxMetaDataViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxMetaDataViewModel.cpp, строка 10 · function

```
UE::SandboxedEditing::FSandboxMetaDataViewModel::FSandboxMetaDataViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 10–12

```
11 Инициализирует — : Model(InModel)
12 Пустое тело функции.
```

<a id="sym-158825"></a>

## UE::SandboxedEditing::FSandboxMetaDataViewModel::GetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxMetaDataViewModel.cpp, строка 14 · function

```
TOptional<FString> UE::SandboxedEditing::FSandboxMetaDataViewModel::GetDescription(const FString & InSandboxRoot) const
```

AST · строки 14–18

```
16 Объявляет — const TOptional<FSandboxInfo> Info = Model->GetSandboxInfo(InSandboxRoot);
17 Возвращает Info ? Info->Description : TOptional<FString>()
```

<a id="sym-158826"></a>

## UE::SandboxedEditing::FSandboxMetaDataViewModel::SetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxMetaDataViewModel.cpp, строка 20 · function

```
void UE::SandboxedEditing::FSandboxMetaDataViewModel::SetDescription(const FString & InSandboxRoot,const FString & InNewDescription)
```

Передаёт управление Model->SetDescription с аргументами InSandboxRoot, InNewDescription. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Model->SetDescription(InSandboxRoot, InNewDescription)
```

<a id="sym-158827"></a>

## UE::SandboxedEditing::FSandboxMetaDataViewModel::FSandboxMetaDataViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxMetaDataViewModel.h, строка 17 · prototype

```
UE::SandboxedEditing::FSandboxMetaDataViewModel::FSandboxMetaDataViewModel(const TSharedRef<FSandboxSystemModel> & InModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158824)

<a id="sym-158828"></a>

## UE::SandboxedEditing::FSandboxMetaDataViewModel::GetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxMetaDataViewModel.h, строка 20 · prototype

```
TOptional<FString> UE::SandboxedEditing::FSandboxMetaDataViewModel::GetDescription(const FString & InSandboxRoot) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158825)

Комментарий исходника

```
@return The description of the given sandbox. Unset if the sandbox root does not exist.
```

<a id="sym-158829"></a>

## UE::SandboxedEditing::FSandboxMetaDataViewModel::SetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/SandboxMetaDataViewModel.h, строка 23 · prototype

```
void UE::SandboxedEditing::FSandboxMetaDataViewModel::SetDescription(const FString & InSandboxRoot,const FString & InNewDescription)
```

[Разбор связанной реализации](symbols-0159.md#sym-158826)

Комментарий исходника

```
Sets the description of the sandbox
```

<a id="sym-158830"></a>

## UE::SandboxedEditing::ExportDetail::IsDirectoryPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 20 · function

```
bool UE::SandboxedEditing::ExportDetail::IsDirectoryPath(const FString & InPath)
```

AST · строки 20–23

```
22 Возвращает FPathViews::GetExtension(InPath).Len() == 0
```

<a id="sym-158831"></a>

## UE::SandboxedEditing::ExportDetail::ExportSingle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 25 · function

```
void UE::SandboxedEditing::ExportDetail::ExportSingle(const FString & InExportedSandboxPath,const FString & InExportPath,FExportWorkflowResult & OutResult)
```

AST · строки 25–49

```
27 Объявляет — const TOptional<FString> Name = SandboxModel::GetSandboxName(InExportedSandboxPath);
28 Если (!ensure(Name))
30   Завершает вызов без значения
33 Объявляет — const bool bIsDirectory = IsDirectoryPath(InExportPath);
34 Объявляет — const FString FinalExportPath = bIsDirectory ? FPaths::Combine(InExportPath, *Name) : InExportPath;
37 Объявляет — FScopedSlowTask SlowTask( 1.f, Name ? FText::Format(LOCTEXT("ZipSingle.ItemFmt", "Exporting {0}"), FText::AsCultureInvariant(Name.Get(TEXT("")))) : FText::GetEmpty() );
41 Вызывает SlowTask.MakeDialogDelayed(0.5f)
43 Объявляет — const bool bHasError = !FileSandboxCore::ZipUtils::ExportSandboxToZip(InExportedSandboxPath, FinalExportPath);
44 Записывает в OutResult.ExportResult значение bHasError ? EExportWorkflowResult::SomeErrors : EExportWorkflowResult::Success
45 Если (bHasError)
47   Вызывает OutResult.SandboxesWithErrors.Add(InExportedSandboxPath)
```

<a id="sym-158832"></a>

## UE::SandboxedEditing::ExportDetail::ExportMulti

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 51 · function

```
void UE::SandboxedEditing::ExportDetail::ExportMulti(const TArray<FString> & InExportedSandboxPaths,const FString & InExportBasePath,FExportWorkflowResult & OutResult)
```

AST · строки 51–86

```
53 Объявляет — bool bAnyErrors = false;
54 Объявляет — const auto AddError = [&OutResult, &bAnyErrors](FString InSandbox) { bAnyErrors = true; OutResult.SandboxesWithErrors.Emplace(MoveTemp(InSandbox)); };
61 Объявляет — FScopedSlowTask SlowTask(InExportedSandboxPaths.Num());
62 Вызывает SlowTask.MakeDialogDelayed(0.5f)
64 Перебор — for (const FString& SandboxRootPath : InExportedSandboxPaths)
66   Объявляет — const TOptional<FString> Name = SandboxModel::GetSandboxName(SandboxRootPath);
67   Вызывает SlowTask.EnterProgressFrame( 1.f, Name ? FText::Format(LOCTEXT("ZipMulti.ItemFmt", "Exporting {0}"), FText::AsCultureInvariant(*Name)) : FText::GetEmpty() )
72   Если (!ensure(Name))
74     Вызывает AddError(SandboxRootPath)
75     Переходит к следующей итерации — continue;
78   Объявляет — const FString Output = FPaths::Combine(InExportBasePath, *Name);
79   Если (!FileSandboxCore::ZipUtils::ExportSandboxToZip(SandboxRootPath, Output))
81     Вызывает AddError(SandboxRootPath)
85 Записывает в OutResult.ExportResult значение bAnyErrors ? EExportWorkflowResult::SomeErrors : EExportWorkflowResult::Success
```

<a id="sym-158833"></a>

## UE::SandboxedEditing::ExportDetail::ExportMulti::__anon7d067afa0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 55 · function

```
UE::SandboxedEditing::ExportDetail::ExportMulti::__anon7d067afa0102(FString InSandbox)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [&OutResult, &bAnyErrors]
56 Записывает в bAnyErrors значение true
57 Вызывает OutResult.SandboxesWithErrors.Emplace(MoveTemp(InSandbox))
```

<a id="sym-158834"></a>

## UE::SandboxedEditing::FExportWorkflow::FExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 89 · function

```
UE::SandboxedEditing::FExportWorkflow::FExportWorkflow(TArray<FString> InSandboxPaths,FSimpleDelegate InOnWorkflowEndedDelegate)
```

AST · строки 89–94

```
90 Инициализирует — : ExportedSandboxPaths(MoveTemp(InSandboxPaths)) , OnWorkflowEndedDelegate(MoveTemp(InOnWorkflowEndedDelegate))
93 Вызывает check(!ExportedSandboxPaths.IsEmpty())
```

<a id="sym-158835"></a>

## UE::SandboxedEditing::FExportWorkflow::CanExport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 96 · function

```
bool UE::SandboxedEditing::FExportWorkflow::CanExport()
```

AST · строки 96–99

```
98 Возвращает CanSingleExport() || CanMultiExport()
```

<a id="sym-158836"></a>

## UE::SandboxedEditing::FExportWorkflow::TryExportOrCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 101 · function

```
void UE::SandboxedEditing::FExportWorkflow::TryExportOrCancel()
```

AST · строки 101–122

```
103 Если (!CanExport())
105   Вызывает Cancel()
106   Завершает вызов без значения
109 Объявляет — FExportWorkflowResult Result { .ExportResult = EExportWorkflowResult::SomeErrors };
111 Если (CanSingleExport())
113   Вызывает ExportDetail::ExportSingle(ExportedSandboxPaths[0], ExportPath, Result)
115 Иначе
115   Если (CanMultiExport())
117     Вызывает ExportDetail::ExportMulti(ExportedSandboxPaths, ExportPath, Result)
120 Вызывает ExportEndedDelegate.Broadcast(Result)
121 Вызывает OnWorkflowEndedDelegate.Execute()
```

<a id="sym-158837"></a>

## UE::SandboxedEditing::FExportWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 124 · function

```
void UE::SandboxedEditing::FExportWorkflow::Cancel()
```

AST · строки 124–128

```
126 Вызывает ExportEndedDelegate.Broadcast(FExportWorkflowResult{ .ExportResult = EExportWorkflowResult::Cancelled })
127 Вызывает OnWorkflowEndedDelegate.Execute()
```

<a id="sym-158838"></a>

## UE::SandboxedEditing::FExportWorkflow::GetFilesOverridenByExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 130 · function

```
TArray<FString> UE::SandboxedEditing::FExportWorkflow::GetFilesOverridenByExportDirectory(const FString & InNewExportRoot) const
```

AST · строки 130–153

```
132 Вызывает check(GetExportType() == EExportPathType::Directory)
133 Объявляет — TArray<FString> Result;
135 Перебор — for (const FString& SandboxRootPath : ExportedSandboxPaths)
137   Объявляет — const TOptional<FString> Name = SandboxModel::GetSandboxName(SandboxRootPath);
138   Если (!Name)
140     Переходит к следующей итерации — continue;
143   Объявляет — const FString BaseFile = FPaths::Combine(InNewExportRoot, *Name);
144   Объявляет — const FString WithExtension = FPaths::SetExtension(BaseFile, TEXT("zip"));
145   Объявляет — const bool bExists = FPaths::FileExists(WithExtension) || FPaths::DirectoryExists(WithExtension);
146   Если (bExists)
148     Вызывает Result.Add(WithExtension)
152 Возвращает Result
```

<a id="sym-158839"></a>

## UE::SandboxedEditing::FExportWorkflow::SetExportPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 155 · function

```
void UE::SandboxedEditing::FExportWorkflow::SetExportPath(FString InNewExportRoot)
```

AST · строки 155–166

```
158 Если (GetExportType() == EExportPathType::Directory && !ensure(ExportDetail::IsDirectoryPath(InNewExportRoot)))
161   Завершает вызов без значения
164 Записывает в ExportPath значение MoveTemp(InNewExportRoot)
165 Вызывает UGlobalSandboxedEditingEditorSettings::Get()->SetDefaultExportDirectory(ExportPath)
```

<a id="sym-158840"></a>

## UE::SandboxedEditing::FExportWorkflow::GetExportPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 168 · function

```
const FString & UE::SandboxedEditing::FExportWorkflow::GetExportPath() const
```

Границы Ctags · строки 168–171

```
170 Возвращает ExportPath
```

<a id="sym-158841"></a>

## UE::SandboxedEditing::FExportWorkflow::GetExportType

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 173 · function

```
EExportPathType UE::SandboxedEditing::FExportWorkflow::GetExportType() const
```

AST · строки 173–178

```
175 Возвращает ExportedSandboxPaths.Num() == 1 ? EExportPathType::Zip : EExportPathType::Directory
```

<a id="sym-158842"></a>

## UE::SandboxedEditing::FExportWorkflow::GetDefaultExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 180 · function

```
FString UE::SandboxedEditing::FExportWorkflow::GetDefaultExportDirectory() const
```

AST · строки 180–186

```
182 Объявляет — UGlobalSandboxedEditingEditorSettings* Settings = UGlobalSandboxedEditingEditorSettings::Get();
183 Объявляет — const FString& DefaultExport = Settings->GetDefaultExportDirectory();
185 Возвращает DefaultExport.IsEmpty() ? Settings->GetDefaultImportDirectory() : DefaultExport
```

<a id="sym-158843"></a>

## UE::SandboxedEditing::FExportWorkflow::GetDefaultSandboxFileName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 188 · function

```
FString UE::SandboxedEditing::FExportWorkflow::GetDefaultSandboxFileName() const
```

AST · строки 188–204

```
190 Если (GetExportType() == EExportPathType::Directory)
192   Возвращает TEXT("")
195 Если (const TOptional<FString> SandboxName = SandboxModel::GetSandboxName(ExportedSandboxPaths[0]))
197   Возвращает FPaths::SetExtension( FPaths::Combine(GetDefaultExportDirectory(), *SandboxName), TEXT("zip") )
203 Возвращает TEXT("")
```

<a id="sym-158844"></a>

## UE::SandboxedEditing::FExportWorkflow::CanSingleExport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 206 · function

```
bool UE::SandboxedEditing::FExportWorkflow::CanSingleExport() const
```

AST · строки 206–209

```
208 Возвращает ExportedSandboxPaths.Num() == 1
```

<a id="sym-158845"></a>

## UE::SandboxedEditing::FExportWorkflow::CanMultiExport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.cpp, строка 211 · function

```
bool UE::SandboxedEditing::FExportWorkflow::CanMultiExport() const
```

AST · строки 211–215

```
213 Объявляет — const bool bIsDirectory = ExportDetail::IsDirectoryPath(ExportPath);
214 Возвращает ExportedSandboxPaths.Num() > 1 && ensure(bIsDirectory)
```

<a id="sym-158846"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 12 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FSandboxExportPathDelegate,const FString & InDefaultName)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FSandboxExportPathDelegate,const FString & InDefaultName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158847"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 13 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FExportEndedDelegate,const FExportWorkflowResult & InExportResult)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FExportEndedDelegate,const FExportWorkflowResult & InExportResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158848"></a>

## UE::SandboxedEditing::FExportWorkflow::FExportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 31 · prototype

```
UE::SandboxedEditing::FExportWorkflow::FExportWorkflow(TArray<FString> InSandboxPaths,FSimpleDelegate InOnWorkflowEndedDelegate)
```

[Разбор связанной реализации](symbols-0159.md#sym-158834)

<a id="sym-158849"></a>

## UE::SandboxedEditing::FExportWorkflow::CanExport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 34 · prototype

```
bool UE::SandboxedEditing::FExportWorkflow::CanExport()
```

[Разбор связанной реализации](symbols-0159.md#sym-158835)

Комментарий исходника

```
@return Whether the sandbox selection can be exported.
```

<a id="sym-158850"></a>

## UE::SandboxedEditing::FExportWorkflow::TryExportOrCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 36 · prototype

```
void UE::SandboxedEditing::FExportWorkflow::TryExportOrCancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158836)

Комментарий исходника

```
Exports the sandbox selection.
```

<a id="sym-158851"></a>

## UE::SandboxedEditing::FExportWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 39 · prototype

```
void UE::SandboxedEditing::FExportWorkflow::Cancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158837)

Комментарий исходника

```
Cancels the operation.
```

<a id="sym-158852"></a>

## UE::SandboxedEditing::FExportWorkflow::GetFilesOverridenByExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 42 · prototype

```
TArray<FString> UE::SandboxedEditing::FExportWorkflow::GetFilesOverridenByExportDirectory(const FString & InNewExportRoot) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158838)

Комментарий исходника

```
@return List of files that would be overriden if this path is chosen.
```

<a id="sym-158853"></a>

## UE::SandboxedEditing::FExportWorkflow::SetExportPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 45 · prototype

```
void UE::SandboxedEditing::FExportWorkflow::SetExportPath(FString InNewExportRoot)
```

[Разбор связанной реализации](symbols-0159.md#sym-158839)

Комментарий исходника

```
Sets the export path.
```

<a id="sym-158854"></a>

## UE::SandboxedEditing::FExportWorkflow::GetExportPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 47 · prototype

```
const FString & UE::SandboxedEditing::FExportWorkflow::GetExportPath() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158840)

Комментарий исходника

```
@return The export path
```

<a id="sym-158855"></a>

## UE::SandboxedEditing::FExportWorkflow::GetExportType

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 50 · prototype

```
EExportPathType UE::SandboxedEditing::FExportWorkflow::GetExportType() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158841)

Комментарий исходника

```
@return What type of path the user should select.
```

<a id="sym-158856"></a>

## UE::SandboxedEditing::FExportWorkflow::GetDefaultExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 53 · prototype

```
FString UE::SandboxedEditing::FExportWorkflow::GetDefaultExportDirectory() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158842)

Комментарий исходника

```
@return Default path to suggest to the user.
```

<a id="sym-158857"></a>

## UE::SandboxedEditing::FExportWorkflow::GetDefaultSandboxFileName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 55 · prototype

```
FString UE::SandboxedEditing::FExportWorkflow::GetDefaultSandboxFileName() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158843)

Комментарий исходника

```
@return Default filename to suggest to the user.
```

<a id="sym-158858"></a>

## UE::SandboxedEditing::FExportWorkflow::GetExportedSandboxRootPaths

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 58 · function

```
TConstArrayView<FString> UE::SandboxedEditing::FExportWorkflow::GetExportedSandboxRootPaths() const
```

AST · строки 58–58

```
58 Возвращает ExportedSandboxPaths
```

<a id="sym-158859"></a>

## UE::SandboxedEditing::FExportWorkflow::OnExportEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 61 · function

```
FExportEndedDelegate & UE::SandboxedEditing::FExportWorkflow::OnExportEnded()
```

Границы Ctags · строки 61–61

```
61 Возвращает ExportEndedDelegate
```

<a id="sym-158860"></a>

## UE::SandboxedEditing::FExportWorkflow::CanSingleExport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 81 · prototype

```
bool UE::SandboxedEditing::FExportWorkflow::CanSingleExport() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158844)

<a id="sym-158861"></a>

## UE::SandboxedEditing::FExportWorkflow::CanMultiExport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ExportWorkflow.h, строка 82 · prototype

```
bool UE::SandboxedEditing::FExportWorkflow::CanMultiExport() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158845)

<a id="sym-158862"></a>

## UE::SandboxedEditing::ImportWorkflowDetail::IsDirectoryEmpty

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 21 · function

```
bool UE::SandboxedEditing::ImportWorkflowDetail::IsDirectoryEmpty(const FString & DirectoryPath)
```

AST · строки 21–35

```
23 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
25 Объявляет — bool bHasFiles = false;
26 Вызывает PlatformFile.IterateDirectory( *DirectoryPath, [&bHasFiles](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { bHasFiles = true; return false; })
34 Возвращает !bHasFiles
```

<a id="sym-158863"></a>

## UE::SandboxedEditing::ImportWorkflowDetail::IsDirectoryEmpty::__anone6024d730102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 29 · function

```
UE::SandboxedEditing::ImportWorkflowDetail::IsDirectoryEmpty::__anone6024d730102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [&bHasFiles]
30 Записывает в bHasFiles значение true
31 Возвращает false
```

<a id="sym-158864"></a>

## UE::SandboxedEditing::ImportWorkflowDetail::GetImportToPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 37 · function

```
FString UE::SandboxedEditing::ImportWorkflowDetail::GetImportToPath(const FString & InSandboxName)
```

AST · строки 37–40

```
39 Возвращает FPaths::Combine(SandboxModel::GetBaseSandboxDirectory(), InSandboxName)
```

<a id="sym-158865"></a>

## UE::SandboxedEditing::ImportWorkflowDetail::ValidateFilesToImport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 42 · function

```
void UE::SandboxedEditing::ImportWorkflowDetail::ValidateFilesToImport(const TArray<FString> & InFilesToImport,const TArray<FileSandboxCore::ZipUtils::FImportInspectionResult> & InFileInspections,FImportValidationResult & OutResult)
```

AST · строки 42–65

```
48 Цикл — for (int32 Index = 0; Index < InFilesToImport.Num(); ++Index)
50   Объявляет — const FString& FileToImport = InFilesToImport[Index];
51   Объявляет — const FileSandboxCore::ZipUtils::FImportInspectionResult& Inspection = InFileInspections[Index];
53   Если (!Inspection.IsValid())
55     Вызывает OutResult.InvalidZips.Add(FileToImport)
56     Переходит к следующей итерации — continue;
59   Объявляет — const FString OutputPath = GetImportToPath(Inspection.SandboxName);
60   Если (!IsDirectoryEmpty(OutputPath))
62     Вызывает OutResult.AskForOverwrite.Add(OutputPath)
```

<a id="sym-158866"></a>

## UE::SandboxedEditing::FImportWorkflow::FImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 68 · function

```
UE::SandboxedEditing::FImportWorkflow::FImportWorkflow(FSimpleDelegate InOnWorkflowEndedDelegate)
```

AST · строки 68–70

```
69 Инициализирует — : OnWorkflowEndedDelegate(MoveTemp(InOnWorkflowEndedDelegate))
70 Пустое тело функции.
```

<a id="sym-158867"></a>

## UE::SandboxedEditing::FImportWorkflow::TryImportOrCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 72 · function

```
void UE::SandboxedEditing::FImportWorkflow::TryImportOrCancel()
```

AST · строки 72–109

```
74 Если (FilesToImport.IsEmpty())
76   Вызывает Cancel()
77   Завершает вызов без значения
81 Объявляет — FScopedSlowTask SlowTask(FilesToImport.Num(), LOCTEXT("Import.Title", "Importing sandbox"));
82 Вызывает SlowTask.MakeDialogDelayed(0.5f)
84 Объявляет — FImportWorkflowResult Result { .ResultCode = EImportWorkflowResult::Success };
85 Цикл — for (int32 Index = 0; Index < FilesToImport.Num(); ++Index)
87   Объявляет — const FString& FileToImport = FilesToImport[Index];
88   Объявляет — const FileSandboxCore::ZipUtils::FImportInspectionResult& Inspection = FileInspections[Index];
89   Если (!Inspection.IsValid())
91     Вызывает SlowTask.EnterProgressFrame(1.f)
92     Переходит к следующей итерации — continue;
95   Объявляет — const FString& SandboxName = Inspection.SandboxName;
96   Вызывает SlowTask.EnterProgressFrame(1.f, FText::Format(LOCTEXT("Import.ItemFmt", "Importing {0}"), FText::AsCultureInvariant(SandboxName)))
98   Объявляет — const FString ImportToPath = ImportWorkflowDetail::GetImportToPath(SandboxName);
99   Объявляет — const bool bSuccess = FileSandboxCore::ZipUtils::ImportSandboxFromZip(Inspection, ImportToPath);
100   Если (!bSuccess)
102     Записывает в Result.ResultCode значение EImportWorkflowResult::SomeErrors
103     Вызывает Result.Errors.Add(FileToImport)
107 Вызывает ImportEndedDelegate.Broadcast(Result)
108 Вызывает OnWorkflowEndedDelegate.Execute()
```

<a id="sym-158868"></a>

## UE::SandboxedEditing::FImportWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 111 · function

```
void UE::SandboxedEditing::FImportWorkflow::Cancel()
```

AST · строки 111–115

```
113 Вызывает ImportEndedDelegate.Broadcast(FImportWorkflowResult{ .ResultCode = EImportWorkflowResult::Cancelled })
114 Вызывает OnWorkflowEndedDelegate.Execute()
```

<a id="sym-158869"></a>

## UE::SandboxedEditing::FImportWorkflow::SetFilesToImport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 117 · function

```
FImportValidationResult UE::SandboxedEditing::FImportWorkflow::SetFilesToImport(TArray<FString> InFiles)
```

AST · строки 117–152

```
119 Объявляет — using namespace FileSandboxCore::ZipUtils;
120 Если (InFiles.IsEmpty())
122   Возвращает FImportValidationResult()
126 Вызывает UGlobalSandboxedEditingEditorSettings::Get()->SetDefaultImportDirectory(InFiles[0])
128 Объявляет — FImportValidationResult Result;
130 Записывает в FilesToImport значение MoveTemp(InFiles)
131 Вызывает FileInspections.Empty(FilesToImport.Num())
132 Цикл — for (int32 Index = 0; Index < FilesToImport.Num(); ++Index)
134   Объявляет — const FString& File = FilesToImport[Index];
136   Если (TOptional<FImportInspectionResult> InspectionResult = InspectFileForImport(File))
138     Вызывает FileInspections.Emplace(MoveTemp(*InspectionResult))
140   Иначе
143     Вызывает Result.InvalidZips.Add(File)
145     Вызывает FilesToImport.RemoveAt(Index)
146     Операция — --Index
150 Вызывает ImportWorkflowDetail::ValidateFilesToImport(FilesToImport, FileInspections, Result)
151 Возвращает Result
```

<a id="sym-158870"></a>

## UE::SandboxedEditing::FImportWorkflow::GetDefaultImportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.cpp, строка 154 · function

```
FString UE::SandboxedEditing::FImportWorkflow::GetDefaultImportDirectory() const
```

AST · строки 154–160

```
156 Объявляет — UGlobalSandboxedEditingEditorSettings* Settings = UGlobalSandboxedEditingEditorSettings::Get();
157 Объявляет — const FString& DefaultImport = Settings->GetDefaultImportDirectory();
159 Возвращает DefaultImport.IsEmpty() ? Settings->GetDefaultExportDirectory() : DefaultImport
```

<a id="sym-158871"></a>

## UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 19 · prototype

```
UE::SandboxedEditing::DECLARE_MULTICAST_DELEGATE_OneParam(FImportEndedDelegate,const FImportWorkflowResult & InImportResult)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FImportEndedDelegate,const FImportWorkflowResult & InImportResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-158872"></a>

## UE::SandboxedEditing::FImportWorkflow::FImportWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 26 · prototype

```
UE::SandboxedEditing::FImportWorkflow::FImportWorkflow(FSimpleDelegate InOnWorkflowEndedDelegate)
```

[Разбор связанной реализации](symbols-0159.md#sym-158866)

<a id="sym-158873"></a>

## UE::SandboxedEditing::FImportWorkflow::TryImportOrCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 28 · prototype

```
void UE::SandboxedEditing::FImportWorkflow::TryImportOrCancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158867)

<a id="sym-158874"></a>

## UE::SandboxedEditing::FImportWorkflow::Cancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 30 · prototype

```
void UE::SandboxedEditing::FImportWorkflow::Cancel()
```

[Разбор связанной реализации](symbols-0159.md#sym-158868)

<a id="sym-158875"></a>

## UE::SandboxedEditing::FImportWorkflow::SetFilesToImport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 33 · prototype

```
FImportValidationResult UE::SandboxedEditing::FImportWorkflow::SetFilesToImport(TArray<FString> InFiles)
```

[Разбор связанной реализации](symbols-0159.md#sym-158869)

Комментарий исходника

```
Sets the files that are supposed
```

<a id="sym-158876"></a>

## UE::SandboxedEditing::FImportWorkflow::GetFilesToImport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 35 · function

```
const TArray<FString> & UE::SandboxedEditing::FImportWorkflow::GetFilesToImport() const
```

Границы Ctags · строки 35–35

```
35 Возвращает FilesToImport
```

<a id="sym-158877"></a>

## UE::SandboxedEditing::FImportWorkflow::GetDefaultImportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 38 · prototype

```
FString UE::SandboxedEditing::FImportWorkflow::GetDefaultImportDirectory() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158870)

Комментарий исходника

```
@return Default path to suggest to the user.
```

<a id="sym-158878"></a>

## UE::SandboxedEditing::FImportWorkflow::OnImportEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/ViewModels/Transfer/ImportWorkflow.h, строка 41 · function

```
FImportEndedDelegate & UE::SandboxedEditing::FImportWorkflow::OnImportEnded()
```

Границы Ctags · строки 41–41

```
41 Возвращает ImportEndedDelegate
```

<a id="sym-158879"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::FAskUserAboutDirtyPackagesView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 13 · function

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::FAskUserAboutDirtyPackagesView(const TSharedRef<FLeaveSandboxViewModel> & InLeaveViewModel)
```

AST · строки 13–17

```
14 Инициализирует — : LeaveViewModel(InLeaveViewModel)
16 Вызывает LeaveViewModel->OnCreateLeaveWithDirtyPackageWorkflow().AddRaw(this, &FAskUserAboutDirtyPackagesView::ShowNotification)
```

<a id="sym-158880"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::~FAskUserAboutDirtyPackagesView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 19 · function

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::~FAskUserAboutDirtyPackagesView()
```

AST · строки 19–27

```
21 Вызывает LeaveViewModel->OnCreateLeaveWithDirtyPackageWorkflow().RemoveAll(this)
23 Если (FAskUserAboutDirtyPackagesWorkflow* Workflow = LeaveViewModel->GetLeaveWithDirtyPackageWorkflow())
25   Вызывает Workflow->OnWorkflowEnded().Remove(HandleWorkflowEndHandle)
```

<a id="sym-158881"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::ShowNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 29 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::ShowNotification(FAskUserAboutDirtyPackagesWorkflow & InWorkflow)
```

AST · строки 29–61

```
31 Вызывает HideNotification()
32 Записывает в HandleWorkflowEndHandle значение InWorkflow.OnWorkflowEnded().AddLambda([this](auto){ HideNotification(); })
34 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
36 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("Unsaved.Title", "In-memory changes"));
37 Записывает в NotificationInfo.SubText значение LOCTEXT("Unsaved.SubText", "You must either save or discard unsaved assets before leaving.")
38 Записывает в NotificationInfo.bFireAndForget значение false
39 Записывает в NotificationInfo.ButtonDetails значение { FNotificationButtonInfo( LOCTEXT("Unsaved.SaveAll.Title", "Save all"), LOCTEXT("Unsaved.SaveAll.ToolTip", "Save all unsaved assets"), FSimpleDelegate::CreateRaw(this, &FAskUserAboutDirtyPackagesView::HandleSaveAll), SNotificationItem::CS_None ), FNotificationButtonInfo( LOCTEXT("Unsaved.DiscardAll.Title", "Discard"), LOCTEXT("Unsaved.DiscardAll.ToolTip", "Discard all unsaved assets"), FSimpleDelegate::CreateRaw(this, &FAskUserAboutDirtyPackagesView::HandleRevert), SNotificationItem::CS_None ), FNotificationButtonInfo( LOCTEXT("Unsaved.Cancel.Title", "Cancel"), LOCTEXT("Unsaved.Cancel.ToolTip", "Does not leave the sandbox"), FSimpleDelegate::CreateRaw(this, &FAskUserAboutDirtyPackagesView::HandleCancel), SNotificationItem::CS_None ) }
60 Записывает в Notification значение NotificationManager.AddNotification(NotificationInfo)
```

<a id="sym-158882"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::ShowNotification::__anond372add70102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 32 · function

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::ShowNotification::__anond372add70102(auto)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Вызывает HideNotification()
```

<a id="sym-158883"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleSaveAll

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 63 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleSaveAll() const
```

AST · строки 63–69

```
65 Если (FAskUserAboutDirtyPackagesWorkflow* Workflow = LeaveViewModel->GetLeaveWithDirtyPackageWorkflow())
67   Вызывает Workflow->SaveDirtyPackages()
```

<a id="sym-158884"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleRevert

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 71 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleRevert() const
```

AST · строки 71–77

```
73 Если (FAskUserAboutDirtyPackagesWorkflow* Workflow = LeaveViewModel->GetLeaveWithDirtyPackageWorkflow())
75   Вызывает Workflow->RevertDirtyPackages()
```

<a id="sym-158885"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 79 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleCancel() const
```

AST · строки 79–85

```
81 Если (FAskUserAboutDirtyPackagesWorkflow* Workflow = LeaveViewModel->GetLeaveWithDirtyPackageWorkflow())
83   Вызывает Workflow->Cancel()
```

<a id="sym-158886"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HideNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.cpp, строка 87 · function

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HideNotification()
```

AST · строки 87–94

```
89 Если (Notification)
91   Вызывает Notification->ExpireAndFadeout()
92   Вызывает Notification.Reset()
```

<a id="sym-158887"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::FAskUserAboutDirtyPackagesView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 21 · prototype

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::FAskUserAboutDirtyPackagesView(const TSharedRef<FLeaveSandboxViewModel> & InLeaveViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158879)

<a id="sym-158888"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::~FAskUserAboutDirtyPackagesView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 22 · prototype

```
UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::~FAskUserAboutDirtyPackagesView()
```

[Разбор связанной реализации](symbols-0159.md#sym-158880)

<a id="sym-158889"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::ShowNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 35 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::ShowNotification(FAskUserAboutDirtyPackagesWorkflow & InWorkflow)
```

[Разбор связанной реализации](symbols-0159.md#sym-158881)

Комментарий исходника

```
Show the notification for when the user is trying to leave the sandbox even though there are modified assets.
```

<a id="sym-158890"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleSaveAll

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 38 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleSaveAll() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158883)

Комментарий исходника

```
Saves all dirty assets, hides the notification, and proceeds with the leave operation.
```

<a id="sym-158891"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleRevert

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 40 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleRevert() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158884)

Комментарий исходника

```
Discards all dirty assets, hides the notification, and proceeds with the leave operation.
```

<a id="sym-158892"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 42 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HandleCancel() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158885)

Комментарий исходника

```
Cancels the workflow.
```

<a id="sym-158893"></a>

## UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HideNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserAboutDirtyPackagesView.h, строка 45 · prototype

```
void UE::SandboxedEditing::FAskUserAboutDirtyPackagesView::HideNotification()
```

[Разбор связанной реализации](symbols-0159.md#sym-158886)

Комментарий исходника

```
Hides the notification.
```

<a id="sym-158894"></a>

## UE::SandboxedEditing::FAskUserToPersistView::FAskUserToPersistView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserToPersistView.cpp, строка 14 · function

```
UE::SandboxedEditing::FAskUserToPersistView::FAskUserToPersistView(const TSharedRef<FLeaveSandboxViewModel> & InLeaveViewModel)
```

AST · строки 14–18

```
15 Инициализирует — : LeaveViewModel(InLeaveViewModel)
17 Вызывает LeaveViewModel->OnAskUserToPersistWorkflow().AddRaw(this, &FAskUserToPersistView::ShowNotification)
```

<a id="sym-158895"></a>

## UE::SandboxedEditing::FAskUserToPersistView::~FAskUserToPersistView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserToPersistView.cpp, строка 20 · function

```
UE::SandboxedEditing::FAskUserToPersistView::~FAskUserToPersistView()
```

AST · строки 20–23

```
22 Вызывает LeaveViewModel->OnAskUserToPersistWorkflow().RemoveAll(this)
```

<a id="sym-158896"></a>

## UE::SandboxedEditing::FAskUserToPersistView::ShowNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserToPersistView.cpp, строка 25 · function

```
void UE::SandboxedEditing::FAskUserToPersistView::ShowNotification(FAskUserToPersistWorkflow & InWorkflow) const
```

AST · строки 25–46

```
27 Объявляет — USandboxedEditingSettings const* CurrentSettings = USandboxedEditingSettings::Get();
28 Если (CurrentSettings && !CurrentSettings->bAskToPersistWhenLeavingSandbox)
31   Вызывает InWorkflow.LeaveWithoutPersist()
32   Завершает вызов без значения
35 Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNoCancel, EAppReturnType::No, LOCTEXT("Question", "You are about to leave a sandbox containing changes. Do you want to persist the changes?") );
39 Выбор ветви — switch (Result)
41   Ветка EAppReturnType::Yes
41     Вызывает InWorkflow.ProceedToPersist()
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EAppReturnType::No
42     Вызывает InWorkflow.LeaveWithoutPersist()
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EAppReturnType::Cancel
43     Вызывает InWorkflow.CancelLeave()
43     Выходит из ближайшего цикла или switch — break;
44   Ветка default
44     Вызывает checkNoEntry()
44     Вызывает InWorkflow.CancelLeave()
```

<a id="sym-158897"></a>

## UE::SandboxedEditing::FAskUserToPersistView::FAskUserToPersistView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserToPersistView.h, строка 17 · prototype

```
UE::SandboxedEditing::FAskUserToPersistView::FAskUserToPersistView(const TSharedRef<FLeaveSandboxViewModel> & InLeaveViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158894)

<a id="sym-158898"></a>

## UE::SandboxedEditing::FAskUserToPersistView::~FAskUserToPersistView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserToPersistView.h, строка 18 · prototype

```
UE::SandboxedEditing::FAskUserToPersistView::~FAskUserToPersistView()
```

[Разбор связанной реализации](symbols-0159.md#sym-158895)

<a id="sym-158899"></a>

## UE::SandboxedEditing::FAskUserToPersistView::ShowNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/AskUserToPersistView.h, строка 25 · prototype

```
void UE::SandboxedEditing::FAskUserToPersistView::ShowNotification(FAskUserToPersistWorkflow & InWorkflow) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158896)

<a id="sym-158900"></a>

## UE::SandboxedEditing::FBrowserViews::FBrowserViews

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/BrowserViews.h, строка 40 · function

```
UE::SandboxedEditing::FBrowserViews::FBrowserViews(const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel,const TSharedRef<FPersistSandboxViewModel> & InPersistViewModel,const TSharedRef<FLeaveSandboxViewModel> & InLeaveViewModel)
```

AST · строки 40–51

```
45 Инициализирует — : AskUserAboutDirtyPackagesView(MakeShared<FAskUserAboutDirtyPackagesView>(InLeaveViewModel)) , AskUserToPersistView(MakeShared<FAskUserToPersistView>(InLeaveViewModel)) , PersistSandboxView(MakeShared<FPersistSandboxView>(InPersistViewModel)) , RenameWorkflowView(MakeShared<FRenameWorkflowView>(InControlsViewModel)) , ExportView(MakeShared<FExportView>(InControlsViewModel)) , ImportView(MakeShared<FImportView>(InControlsViewModel))
51 Пустое тело функции.
```

<a id="sym-158901"></a>

## UE::SandboxedEditing::FileStateMenu::TransformSelectedItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.cpp, строка 16 · function

```
TArray<FString> UE::SandboxedEditing::FileStateMenu::TransformSelectedItems(const TSharedRef<SFileStateListView> & InListView)
```

AST · строки 16–25

```
18 Объявляет — const TArray<TSharedPtr<FFileStateItem>> SelectedItems = InListView->GetSelectedFiles();
19 Объявляет — TArray<FString> NonSandboxFiles;
20 Вызывает Algo::Transform(SelectedItems, NonSandboxFiles, [](const TSharedPtr<FFileStateItem>& InItem) { return InItem->NonSandboxFile; })
24 Возвращает NonSandboxFiles
```

<a id="sym-158902"></a>

## UE::SandboxedEditing::FileStateMenu::TransformSelectedItems::__anon2bdef8630102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.cpp, строка 21 · function

```
UE::SandboxedEditing::FileStateMenu::TransformSelectedItems::__anon2bdef8630102(const TSharedPtr<FFileStateItem>& InItem)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Возвращает InItem->NonSandboxFile
```

<a id="sym-158903"></a>

## UE::SandboxedEditing::FileStateMenu::MakeSelectedFilesAttribute

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.cpp, строка 27 · function

```
TAttribute<TArray<FString>> UE::SandboxedEditing::FileStateMenu::MakeSelectedFilesAttribute(const TSharedRef<SFileStateListView> & InListView)
```

AST · строки 27–34

```
29 Возвращает TAttribute<TArray<FString>>::CreateLambda([WeakListView = InListView.ToWeakPtr()] { const TSharedPtr<SFileStateListView> ListViewPin = WeakListView.Pin(); return ListViewPin ? TransformSelectedItems(ListViewPin.ToSharedRef()) : TArray<FString>{}; })
```

<a id="sym-158904"></a>

## UE::SandboxedEditing::FileStateMenu::MakeSelectedFilesAttribute::__anon2bdef8630202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.cpp, строка 30 · function

```
UE::SandboxedEditing::FileStateMenu::MakeSelectedFilesAttribute::__anon2bdef8630202
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [WeakListView = InListView.ToWeakPtr()]
31 Объявляет — const TSharedPtr<SFileStateListView> ListViewPin = WeakListView.Pin();
32 Возвращает ListViewPin ? TransformSelectedItems(ListViewPin.ToSharedRef()) : TArray<FString>{}
```

<a id="sym-158905"></a>

## UE::SandboxedEditing::FileStateMenu::Detail::GetExploreFolderText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.cpp, строка 38 · function

```
FText UE::SandboxedEditing::FileStateMenu::Detail::GetExploreFolderText()
```

AST · строки 38–43

```
40 Объявляет — FFormatNamedArguments Args;
41 Вызывает Args.Add(TEXT("FileManagerName"), FPlatformMisc::GetFileManagerName())
42 Возвращает FText::Format(NSLOCTEXT("GenericPlatform", "ShowInFileManager", "Show in {FileManagerName}"), Args)
```

<a id="sym-158906"></a>

## UE::SandboxedEditing::FileStateMenu::AppendMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.cpp, строка 47 · function

```
void UE::SandboxedEditing::FileStateMenu::AppendMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 47–57

```
49 Вызывает InMenuBuilder.BeginSection(TEXT("Explorer"), LOCTEXT("Explorer", "Explorer"))
51 Объявляет — FFileStateCommands& Commands = FFileStateCommands::Get();
52 Вызывает InMenuBuilder.AddMenuEntry(Commands.BrowseToAsset)
53 Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowRootInExplorer)
54 Вызывает InMenuBuilder.AddMenuEntry(Commands.ShowFileInExplorer, NAME_None, Detail::GetExploreFolderText())
56 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-158907"></a>

## UE::SandboxedEditing::FileStateMenu::TransformSelectedItems

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.h, строка 16 · prototype

```
TArray<FString> UE::SandboxedEditing::FileStateMenu::TransformSelectedItems(const TSharedRef<SFileStateListView> & InListView)
```

[Разбор связанной реализации](symbols-0159.md#sym-158901)

Комментарий исходника

```
@return Gets the non-sandbox file paths selected in InListView.
```

<a id="sym-158908"></a>

## UE::SandboxedEditing::FileStateMenu::MakeSelectedFilesAttribute

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.h, строка 18 · prototype

```
TAttribute<TArray<FString>> UE::SandboxedEditing::FileStateMenu::MakeSelectedFilesAttribute(const TSharedRef<SFileStateListView> & InListView)
```

[Разбор связанной реализации](symbols-0159.md#sym-158903)

Комментарий исходника

```
@return Attribute returning result of TransformSelectedItems.
```

<a id="sym-158909"></a>

## UE::SandboxedEditing::FileStateMenu::AppendMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Menu/FileStateMenuUtils.h, строка 21 · prototype

```
void UE::SandboxedEditing::FileStateMenu::AppendMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0159.md#sym-158906)

Комментарий исходника

```
Appends entries that are shared across all menus.
```

<a id="sym-158910"></a>

## UE::SandboxedEditing::FPersistSandboxView::FPersistSandboxView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 17 · function

```
UE::SandboxedEditing::FPersistSandboxView::FPersistSandboxView(const TSharedRef<FPersistSandboxViewModel> & InPersistViewModel)
```

AST · строки 17–22

```
18 Инициализирует — : PersistViewModel(InPersistViewModel)
20 Вызывает PersistViewModel->OnStartPersistWorkflow().AddRaw(this, &FPersistSandboxView::ShowPersistWorkflow)
21 Вызывает PersistViewModel->OnRequestPersistSummaryNotification().AddRaw(this, &FPersistSandboxView::ShowPersistSummary)
```

<a id="sym-158911"></a>

## UE::SandboxedEditing::FPersistSandboxView::~FPersistSandboxView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 24 · function

```
UE::SandboxedEditing::FPersistSandboxView::~FPersistSandboxView()
```

AST · строки 24–28

```
26 Вызывает PersistViewModel->OnStartPersistWorkflow().RemoveAll(this)
27 Вызывает PersistViewModel->OnRequestPersistSummaryNotification().RemoveAll(this)
```

<a id="sym-158912"></a>

## UE::SandboxedEditing::PersistViewDetail::PreSelectFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 32 · function

```
void UE::SandboxedEditing::PersistViewDetail::PreSelectFiles(FPersistOperationViewModel & InViewModel,TConstArrayView<FString> InPreSelectedFiles)
```

AST · строки 32–52

```
34 Если (!InPreSelectedFiles.IsEmpty())
36   Вызывает InViewModel.SetAllFilesPersisted(false)
38   Объявляет — const TArray<FString>& NonSandboxPaths = InViewModel.GetPersistableFiles().NonSandboxPaths;
39   Перебор — for (const FString& PreSelected : InPreSelectedFiles)
41     Объявляет — const int32 Index = NonSandboxPaths.IndexOfByPredicate([&PreSelected](const FString& Path) { return FPaths::IsSamePath(Path, PreSelected); });
46     Если (ensure(NonSandboxPaths.IsValidIndex(Index)))
48       Вызывает InViewModel.SetFilePersisted(Index, true)
```

<a id="sym-158913"></a>

## UE::SandboxedEditing::PersistViewDetail::PreSelectFiles::__anon3113e7cc0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 42 · function

```
UE::SandboxedEditing::PersistViewDetail::PreSelectFiles::__anon3113e7cc0102(const FString& Path)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&PreSelected]
43 Возвращает FPaths::IsSamePath(Path, PreSelected)
```

<a id="sym-158914"></a>

## UE::SandboxedEditing::FPersistSandboxView::ShowPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 55 · function

```
void UE::SandboxedEditing::FPersistSandboxView::ShowPersistWorkflow(FPersistSandboxWorkflow & InWorkflow,TConstArrayView<FString> InPreSelectedFiles) const
```

AST · строки 55–83

```
57 Объявляет — const TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("PersistSubmitWindowTitle", "Persist Sandbox")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600, 600)) .SupportsMaximize(true) .SupportsMinimize(false);
64 Объявляет — const TSharedRef<FPersistOperationViewModel> ViewModel = MakeShared<FPersistOperationViewModel>(InWorkflow);
65 Вызывает PersistViewDetail::PreSelectFiles(*ViewModel, InPreSelectedFiles)
66 Вызывает NewWindow->SetContent( SNew(SPersistOperationWidget, ViewModel) )
70 Вызывает InWorkflow.OnWorkflowEnded().AddLambda([WeakWindow = NewWindow.ToWeakPtr()] { const TSharedPtr<SWindow> WindowPin = WeakWindow.Pin(); WindowPin->RequestDestroyWindow(); })
75 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, nullptr)
79 Если (FPersistSandboxWorkflow* Workflow = PersistViewModel->GetPersistWorkflow())
81   Вызывает Workflow->CancelPersist()
```

<a id="sym-158915"></a>

## UE::SandboxedEditing::FPersistSandboxView::ShowPersistWorkflow::__anon3113e7cc0202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 71 · function

```
UE::SandboxedEditing::FPersistSandboxView::ShowPersistWorkflow::__anon3113e7cc0202
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [WeakWindow = NewWindow.ToWeakPtr()]
72 Объявляет — const TSharedPtr<SWindow> WindowPin = WeakWindow.Pin();
73 Вызывает WindowPin->RequestDestroyWindow()
```

<a id="sym-158916"></a>

## UE::SandboxedEditing::PersistViewDetail::BuildErrorSubtext

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 87 · function

```
FText UE::SandboxedEditing::PersistViewDetail::BuildErrorSubtext(const FileSandboxUI::FPersistSummary & InSummary)
```

AST · строки 87–93

```
89 Возвращает FText::Format(LOCTEXT("Persist.SubText.WithErrorsFmt", "{0} persisted. {1} {0}|plural(one=error,other=errors).\nSee log for details."), InSummary.Edited + InSummary.Added + InSummary.Deleted, InSummary.FailedFiles.Num() )
```

<a id="sym-158917"></a>

## UE::SandboxedEditing::PersistViewDetail::BuildSuccessSubtext

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 94 · function

```
FText UE::SandboxedEditing::PersistViewDetail::BuildSuccessSubtext(const FileSandboxUI::FPersistSummary & InSummary)
```

AST · строки 94–102

```
96 Возвращает FText::Format( LOCTEXT("Persist.SubText.SuccessFmt", "{0}{1}{2}"), InSummary.Edited > 0 ? FText::Format(LOCTEXT("Edited", "Edited {0} {0}|plural(one=file,other=files).\n"), InSummary.Edited) : FText::GetEmpty(), InSummary.Added > 0 ? FText::Format(LOCTEXT("Added", "Added {0} {0}|plural(one=file,other=files).\n"), InSummary.Added) : FText::GetEmpty(), InSummary.Deleted > 0 ? FText::Format(LOCTEXT("Removed", "Removed {0} {0}|plural(one=file,other=files)."), InSummary.Deleted) : FText::GetEmpty() )
```

<a id="sym-158918"></a>

## UE::SandboxedEditing::FPersistSandboxView::ShowPersistSummary

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 105 · function

```
void UE::SandboxedEditing::FPersistSandboxView::ShowPersistSummary(const FileSandboxUI::FPersistSummary & InSummary) const
```

AST · строки 105–128

```
107 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
109 Объявляет — const bool bHasErrors = !InSummary.FailedFiles.IsEmpty();
110 Объявляет — const FText Title = bHasErrors ? LOCTEXT("Persist.Title.WithErrors", "Persist completed with errors") : LOCTEXT("Persist.Title.Success", "Persist successful");
114 Объявляет — FNotificationInfo Info(Title);
115 Записывает в Info.bFireAndForget значение false
116 Записывает в Info.SubText значение bHasErrors ? PersistViewDetail::BuildErrorSubtext(InSummary) : PersistViewDetail::BuildSuccessSubtext(InSummary)
118 Объявляет — const TSharedPtr<SNotificationItem> Item = NotificationManager.AddNotification(Info);
119 Вызывает Item->SetCompletionState(bHasErrors ? SNotificationItem::CS_Fail : SNotificationItem::CS_Success)
120 Вызывает Item->RegisterActiveTimer(3.f, FWidgetActiveTimerDelegate::CreateLambda([WeakItem = Item.ToWeakPtr()](auto, auto) { if (const TSharedPtr<SNotificationItem> ItemPin = WeakItem.Pin()) { ItemPin->ExpireAndFadeout(); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-158919"></a>

## UE::SandboxedEditing::FPersistSandboxView::ShowPersistSummary::__anon3113e7cc0302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.cpp, строка 121 · function

```
UE::SandboxedEditing::FPersistSandboxView::ShowPersistSummary::__anon3113e7cc0302(auto, auto)
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
122 Если (const TSharedPtr<SNotificationItem> ItemPin = WeakItem.Pin())
124   Вызывает ItemPin->ExpireAndFadeout()
126 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-158920"></a>

## UE::SandboxedEditing::FPersistSandboxView::FPersistSandboxView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.h, строка 18 · prototype

```
UE::SandboxedEditing::FPersistSandboxView::FPersistSandboxView(const TSharedRef<FPersistSandboxViewModel> & InPersistViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158910)

<a id="sym-158921"></a>

## UE::SandboxedEditing::FPersistSandboxView::~FPersistSandboxView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.h, строка 19 · prototype

```
UE::SandboxedEditing::FPersistSandboxView::~FPersistSandboxView()
```

[Разбор связанной реализации](symbols-0159.md#sym-158911)

<a id="sym-158922"></a>

## UE::SandboxedEditing::FPersistSandboxView::ShowPersistWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.h, строка 27 · prototype

```
void UE::SandboxedEditing::FPersistSandboxView::ShowPersistWorkflow(FPersistSandboxWorkflow & InWorkflow,TConstArrayView<FString> InPreSelectedFiles) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158914)

Комментарий исходника

```
Shows a modal in which the user can select the files to persist.
```

<a id="sym-158923"></a>

## UE::SandboxedEditing::FPersistSandboxView::ShowPersistSummary

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/PersistSandboxView.h, строка 29 · prototype

```
void UE::SandboxedEditing::FPersistSandboxView::ShowPersistSummary(const FileSandboxUI::FPersistSummary & InSummary) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158918)

Комментарий исходника

```
Shows a notification summarizing the result of the operation.
```

<a id="sym-158924"></a>

## UE::SandboxedEditing::FRenameWorkflowView::FRenameWorkflowView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.cpp, строка 13 · function

```
UE::SandboxedEditing::FRenameWorkflowView::FRenameWorkflowView(const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

AST · строки 13–17

```
14 Инициализирует — : ControlsViewModel(InControlsViewModel)
16 Вызывает ControlsViewModel->OnRenameWorkflowStarted().AddRaw(this, &FRenameWorkflowView::OnStartRenameOperation)
```

<a id="sym-158925"></a>

## UE::SandboxedEditing::FRenameWorkflowView::~FRenameWorkflowView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.cpp, строка 19 · function

```
UE::SandboxedEditing::FRenameWorkflowView::~FRenameWorkflowView()
```

AST · строки 19–26

```
21 Вызывает ControlsViewModel->OnRenameWorkflowStarted().RemoveAll(this)
22 Если (FRenameSandboxWorkflow* Workflow = ControlsViewModel->GetCurrentRenameWorkflow())
24   Вызывает Workflow->OnSandboxRenamed().RemoveAll(this)
```

<a id="sym-158926"></a>

## UE::SandboxedEditing::FRenameWorkflowView::OnStartRenameOperation

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.cpp, строка 28 · function

```
void UE::SandboxedEditing::FRenameWorkflowView::OnStartRenameOperation(FRenameSandboxWorkflow & InWorkflow) const
```

AST · строки 28–31

```
30 Вызывает InWorkflow.OnSandboxRenamed().AddRaw(this, &FRenameWorkflowView::OnSandboxRenamed)
```

<a id="sym-158927"></a>

## UE::SandboxedEditing::FRenameWorkflowView::OnSandboxRenamed

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.cpp, строка 33 · function

```
void UE::SandboxedEditing::FRenameWorkflowView::OnSandboxRenamed(const FString & InOldName,const FString & InNewName) const
```

AST · строки 33–44

```
35 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
36 Объявляет — const FText Title = FText::Format( LOCTEXT("Renamed", "Renamed sandbox \"{0}\" as \"{1}\""), FText::AsCultureInvariant(InOldName), FText::AsCultureInvariant(InNewName) );
42 Вызывает NotificationManager.AddNotification(Title) ->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-158928"></a>

## UE::SandboxedEditing::FRenameWorkflowView::FRenameWorkflowView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.h, строка 18 · prototype

```
UE::SandboxedEditing::FRenameWorkflowView::FRenameWorkflowView(const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158924)

<a id="sym-158929"></a>

## UE::SandboxedEditing::FRenameWorkflowView::~FRenameWorkflowView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.h, строка 19 · prototype

```
UE::SandboxedEditing::FRenameWorkflowView::~FRenameWorkflowView()
```

[Разбор связанной реализации](symbols-0159.md#sym-158925)

<a id="sym-158930"></a>

## UE::SandboxedEditing::FRenameWorkflowView::OnStartRenameOperation

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.h, строка 26 · prototype

```
void UE::SandboxedEditing::FRenameWorkflowView::OnStartRenameOperation(FRenameSandboxWorkflow & InWorkflow) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158926)

Комментарий исходника

```
Subscribes OnSandboxRenamed.
```

<a id="sym-158931"></a>

## UE::SandboxedEditing::FRenameWorkflowView::OnSandboxRenamed

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/RenameWorkflowView.h, строка 28 · prototype

```
void UE::SandboxedEditing::FRenameWorkflowView::OnSandboxRenamed(const FString & InOldName,const FString & InNewName) const
```

[Разбор связанной реализации](symbols-0159.md#sym-158927)

Комментарий исходника

```
Shows a slate notification that the sandbox was renamed.
```

<a id="sym-158932"></a>

## UE::SandboxedEditing::FExportView::FExportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 17 · function

```
UE::SandboxedEditing::FExportView::FExportView(const TSharedRef<FSandboxControlsViewModel> & InViewModel)
```

AST · строки 17–21

```
18 Инициализирует — : ViewModel(InViewModel)
20 Вызывает ViewModel->OnExportWorkflowStarted().AddRaw(this, &FExportView::OnExportWorkflowStarted)
```

<a id="sym-158933"></a>

## UE::SandboxedEditing::FExportView::~FExportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 23 · function

```
UE::SandboxedEditing::FExportView::~FExportView()
```

AST · строки 23–32

```
26 Вызывает ViewModel->OnExportWorkflowStarted().RemoveAll(this)
28 Если (FExportWorkflow* Workflow = ViewModel->GetCurrentExportWorkflow())
30   Вызывает Workflow->OnExportEnded().RemoveAll(this)
```

<a id="sym-158934"></a>

## UE::SandboxedEditing::ExportViewDetail::AskUserForZipPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 36 · function

```
TOptional<FString> UE::SandboxedEditing::ExportViewDetail::AskUserForZipPath(FExportWorkflow & InWorkflow,IDesktopPlatform & InDesktopPlatform)
```

AST · строки 36–49

```
38 Объявляет — TArray<FString> SelectedFileNames;
39 Объявляет — const bool bSuccess = InDesktopPlatform.SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportSandbox", "Export Sandbox").ToString(), InWorkflow.GetDefaultExportDirectory(), InWorkflow.GetDefaultSandboxFileName(), TEXT("*.zip"), EFileDialogFlags::None, SelectedFileNames );
48 Возвращает bSuccess && SelectedFileNames.Num() == 1 ? SelectedFileNames[0] : TOptional<FString>()
```

<a id="sym-158935"></a>

## UE::SandboxedEditing::ExportViewDetail::AskUserForDirectoryPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 51 · function

```
TOptional<FString> UE::SandboxedEditing::ExportViewDetail::AskUserForDirectoryPath(FExportWorkflow & InWorkflow,IDesktopPlatform & InDesktopPlatform)
```

AST · строки 51–86

```
53 Объявляет — FString SelectedDirectory;
54 Объявляет — const bool bSuccess = InDesktopPlatform.OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportSandboxes", "Export Sandboxes").ToString(), InWorkflow.GetDefaultExportDirectory(), SelectedDirectory );
60 Если (!bSuccess)
62   Возвращает TOptional<FString>()
65 Объявляет — const TArray<FString> OverridenFiles = InWorkflow.GetFilesOverridenByExportDirectory(SelectedDirectory);
66 Если (OverridenFiles.IsEmpty())
68   Возвращает SelectedDirectory
71 Объявляет — const FString FilesList = FString::JoinBy(OverridenFiles, TEXT("\n- "), [](const FString& FilePath) { return FPaths::GetCleanFilename(FilePath); });
75 Объявляет — const FText Message = FText::Format( LOCTEXT("Directory.OverrideFiles.Message", "The following files in {0} will be overwritten:\n- {1}\n\nDo you want to continue?"), FText::AsCultureInvariant(SelectedDirectory), FText::AsCultureInvariant(FilesList) );
80 Если (FMessageDialog::Open(EAppMsgType::OkCancel, Message, LOCTEXT("Directory.OverrideFiles.Title", "Override files")) == EAppReturnType::Ok)
82   Возвращает SelectedDirectory
85 Возвращает TOptional<FString>()
```

<a id="sym-158936"></a>

## UE::SandboxedEditing::ExportViewDetail::AskUserForDirectoryPath::__anon2d843e290102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 72 · function

```
UE::SandboxedEditing::ExportViewDetail::AskUserForDirectoryPath::__anon2d843e290102(const FString& FilePath)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает FPaths::GetCleanFilename(FilePath)
```

<a id="sym-158937"></a>

## UE::SandboxedEditing::ExportViewDetail::AskUserForExportPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 88 · function

```
TOptional<FString> UE::SandboxedEditing::ExportViewDetail::AskUserForExportPath(FExportWorkflow & InWorkflow)
```

AST · строки 88–103

```
90 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
91 Если (!ensure(DesktopPlatform))
93   Возвращает {}
96 Операция — static_assert(static_cast<int32>(EExportPathType::Count) == 2, "Update this logic.");
97 Выбор ветви — switch (InWorkflow.GetExportType())
99   Ветка EExportPathType::Directory
99     Возвращает AskUserForDirectoryPath(InWorkflow, *DesktopPlatform)
100   Ветка EExportPathType::Zip
100     Возвращает AskUserForZipPath(InWorkflow, *DesktopPlatform)
101   Ветка default
101     Вызывает checkNoEntry()
101     Возвращает {}
```

<a id="sym-158938"></a>

## UE::SandboxedEditing::FExportView::OnExportWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 106 · function

```
void UE::SandboxedEditing::FExportView::OnExportWorkflowStarted(FExportWorkflow & InWorkflow)
```

AST · строки 106–119

```
108 Вызывает InWorkflow.OnExportEnded().AddRaw(this, &FExportView::OnExportEnded)
110 Если (const TOptional<FString> ExportPath = ExportViewDetail::AskUserForExportPath(InWorkflow))
112   Вызывает InWorkflow.SetExportPath(*ExportPath)
113   Вызывает InWorkflow.TryExportOrCancel()
115 Иначе
117   Вызывает InWorkflow.Cancel()
```

<a id="sym-158939"></a>

## UE::SandboxedEditing::ExportViewDetail::ShowSuccess

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 125 · function

```
void UE::SandboxedEditing::ExportViewDetail::ShowSuccess(TConstArrayView<FString> InExportedSandboxes,const FString & InExportPath)
```

AST · строки 125–143

```
127 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
128 Объявляет — const bool bOnlyOne = InExportedSandboxes.Num() == 1;
129 Объявляет — const FText Title = bOnlyOne ? FText::Format( LOCTEXT("Success.SingleFmt", "Exported {0}"), FText::AsCultureInvariant(SandboxModel::GetSandboxName(InExportedSandboxes[0]).Get(TEXT("sandbox"))) ) : FText::Format(LOCTEXT("Success.MultipleFmt", "Exported {0} {0}|plural(one=sandbox,other=sandboxes)"), InExportedSandboxes.Num());
136 Объявляет — FNotificationInfo NotificationInfo(Title);
137 Записывает в NotificationInfo.SubText значение bOnlyOne ? FText::Format(LOCTEXT("Success.SingleSubtextFmt", "Exported to {0}"), FText::AsCultureInvariant(InExportPath)) : FText::GetEmpty()
140 Записывает в NotificationInfo.ExpireDuration значение FadeOutTime
141 Записывает в NotificationInfo.FadeOutDuration значение FadeOutTime
142 Вызывает NotificationManager.AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-158940"></a>

## UE::SandboxedEditing::ExportViewDetail::ShowWithErrors

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 145 · function

```
void UE::SandboxedEditing::ExportViewDetail::ShowWithErrors(const FExportWorkflowResult & InResult,int32 InNumExported)
```

AST · строки 145–157

```
147 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
148 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("WithErrors.Title", "Exported with errors"));
149 Записывает в NotificationInfo.SubText значение FText::Format( LOCTEXT("WithErrors.SubtextFmt", "Exported {0} {0}|plural(one=sandbox,other=sandboxes).\nFailed to export {1}{1}|plural(one=sandbox,other=sandboxes)"), InNumExported - InResult.SandboxesWithErrors.Num(), InResult.SandboxesWithErrors.Num() )
154 Записывает в NotificationInfo.ExpireDuration значение FadeOutTime
155 Записывает в NotificationInfo.FadeOutDuration значение FadeOutTime
156 Вызывает NotificationManager.AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-158941"></a>

## UE::SandboxedEditing::ExportViewDetail::ShowCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 159 · function

```
void UE::SandboxedEditing::ExportViewDetail::ShowCancel()
```

AST · строки 159–166

```
161 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
162 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("Cancelled", "Cancelled sandbox export"));
163 Записывает в NotificationInfo.ExpireDuration значение FadeOutTime
164 Записывает в NotificationInfo.FadeOutDuration значение FadeOutTime
165 Вызывает NotificationManager.AddNotification(NotificationInfo)
```

<a id="sym-158942"></a>

## UE::SandboxedEditing::FExportView::OnExportEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.cpp, строка 169 · function

```
void UE::SandboxedEditing::FExportView::OnExportEnded(const FExportWorkflowResult & InResult)
```

AST · строки 169–182

```
171 Объявляет — const FExportWorkflow* Workflow = ViewModel->GetCurrentExportWorkflow();
172 Вызывает check(Workflow)
174 Операция — static_assert(static_cast<int32>(EExportWorkflowResult::Count) == 3, "Update this switch");
175 Выбор ветви — switch (InResult.ExportResult)
177   Ветка EExportWorkflowResult::Success
177     Вызывает ExportViewDetail::ShowSuccess(Workflow->GetExportedSandboxRootPaths(), Workflow->GetExportPath())
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EExportWorkflowResult::SomeErrors
178     Вызывает ExportViewDetail::ShowWithErrors(InResult, Workflow->GetExportedSandboxRootPaths().Num())
178     Выходит из ближайшего цикла или switch — break;
179   Ветка EExportWorkflowResult::Cancelled
179     Вызывает ExportViewDetail::ShowCancel()
179     Выходит из ближайшего цикла или switch — break;
180   Ветка default
180     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-158943"></a>

## UE::SandboxedEditing::FExportView::FExportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.h, строка 18 · prototype

```
UE::SandboxedEditing::FExportView::FExportView(const TSharedRef<FSandboxControlsViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158932)

<a id="sym-158944"></a>

## UE::SandboxedEditing::FExportView::~FExportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.h, строка 19 · prototype

```
UE::SandboxedEditing::FExportView::~FExportView()
```

[Разбор связанной реализации](symbols-0159.md#sym-158933)

<a id="sym-158945"></a>

## UE::SandboxedEditing::FExportView::OnExportWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.h, строка 26 · prototype

```
void UE::SandboxedEditing::FExportView::OnExportWorkflowStarted(FExportWorkflow & InWorkflow)
```

[Разбор связанной реализации](symbols-0159.md#sym-158938)

<a id="sym-158946"></a>

## UE::SandboxedEditing::FExportView::OnExportEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ExportView.h, строка 27 · prototype

```
void UE::SandboxedEditing::FExportView::OnExportEnded(const FExportWorkflowResult & InResult)
```

[Разбор связанной реализации](symbols-0159.md#sym-158942)

<a id="sym-158947"></a>

## UE::SandboxedEditing::FImportView::FImportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 19 · function

```
UE::SandboxedEditing::FImportView::FImportView(const TSharedRef<FSandboxControlsViewModel> & InViewModel)
```

AST · строки 19–23

```
20 Инициализирует — : ViewModel(InViewModel)
22 Вызывает ViewModel->OnImportWorkflowStarted().AddRaw(this, &FImportView::OnImportWorkflowStarted)
```

<a id="sym-158948"></a>

## UE::SandboxedEditing::FImportView::~FImportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 25 · function

```
UE::SandboxedEditing::FImportView::~FImportView()
```

AST · строки 25–34

```
28 Вызывает ViewModel->OnImportWorkflowStarted().RemoveAll(this)
30 Если (FImportWorkflow* Workflow = ViewModel->GetCurrentImportWorkflow())
32   Вызывает Workflow->OnImportEnded().RemoveAll(this)
```

<a id="sym-158949"></a>

## UE::SandboxedEditing::ImportViewDetail::AskUserForFilesToImport

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 38 · function

```
TArray<FString> UE::SandboxedEditing::ImportViewDetail::AskUserForFilesToImport(FImportWorkflow & InWorkflow)
```

AST · строки 38–58

```
40 Объявляет — TArray<FString> Result;
42 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
43 Если (!ensure(DesktopPlatform))
45   Возвращает Result
48 Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportSandbox", "Import Sandbox").ToString(), InWorkflow.GetDefaultImportDirectory(), TEXT(""), TEXT("*.zip"), EFileDialogFlags::Multiple, Result )
57 Возвращает Result
```

<a id="sym-158950"></a>

## UE::SandboxedEditing::ImportViewDetail::MakeSandboxNameList

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 61 · function

```
FString UE::SandboxedEditing::ImportViewDetail::MakeSandboxNameList(const TArray<FString> & InStrings)
```

AST · строки 61–68

```
63 Возвращает FString::JoinBy(InStrings, TEXT("\n"), [](const FString& SandboxPath) { const FString& PathLeaf = FPaths::GetPathLeaf(SandboxPath); return FString::Printf(TEXT(" - %s"), *PathLeaf); })
```

<a id="sym-158951"></a>

## UE::SandboxedEditing::ImportViewDetail::MakeSandboxNameList::__anonb16fbc220102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 64 · function

```
UE::SandboxedEditing::ImportViewDetail::MakeSandboxNameList::__anonb16fbc220102(const FString& SandboxPath)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — []
65 Объявляет — const FString& PathLeaf = FPaths::GetPathLeaf(SandboxPath);
66 Возвращает FString::Printf(TEXT(" - %s"), *PathLeaf)
```

<a id="sym-158952"></a>

## UE::SandboxedEditing::ImportViewDetail::ShowInvalidZipSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 70 · function

```
void UE::SandboxedEditing::ImportViewDetail::ShowInvalidZipSelected(const TArray<FString> & InFilesToImport,const TArray<FString> & InInvalidZips)
```

AST · строки 70–88

```
72 Объявляет — const FText AllInvalid = FText::Format( LOCTEXT("Invalid.Message.All", "The selected {0}|plural(one=file does,other=files do) not contain any {0}|plural(one=sandbox,other=sandboxes)."), InFilesToImport.Num() );
77 Объявляет — const FText SomeInvalid = FText::Format( LOCTEXT("Invalid.Message.Some", "The following {0}|plural(one=file does,other=files do) not contain any sandbox."), InInvalidZips.Num(), FText::AsCultureInvariant(MakeSandboxNameList(InInvalidZips)) );
83 Вызывает FMessageDialog::Open( EAppMsgType::Ok, InFilesToImport.Num() == 1 || InFilesToImport.Num() == InInvalidZips.Num() ? AllInvalid : SomeInvalid, LOCTEXT("Invalid.Title", "Cannot import sandboxes") )
```

<a id="sym-158953"></a>

## UE::SandboxedEditing::ImportViewDetail::AskUserToOverwriteAndProceed

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 90 · function

```
void UE::SandboxedEditing::ImportViewDetail::AskUserToOverwriteAndProceed(FImportWorkflow & InWorkflow,TArray<FString> & InFilesToImport,const FImportValidationResult InValidationResult)
```

AST · строки 90–119

```
94 Объявляет — const FText Sandboxes = FText::AsCultureInvariant(MakeSandboxNameList(InValidationResult.AskForOverwrite));
95 Объявляет — const EAppReturnType::Type OverwriteFilesResponse = FMessageDialog::Open( EAppMsgType::YesNoCancel, FText::Format(LOCTEXT("Overwrite.MessageFmt", "The following sandboxes already exist:\n{0}\n\nDo you want to overwrite them?"), Sandboxes), LOCTEXT("Overwrite.Title", "Overwrite sandboxes") );
101 Выбор ветви — switch (OverwriteFilesResponse)
103   Ветка EAppReturnType::No
104     Вызывает InFilesToImport.SetNum(Algo::RemoveIf(InFilesToImport, [&InValidationResult](const FString& InFile) { return InValidationResult.AskForOverwrite.Contains(InFile); }))
108     Вызывает InWorkflow.SetFilesToImport(InFilesToImport)
109     Вызывает InWorkflow.TryImportOrCancel()
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EAppReturnType::Yes
112     Вызывает InWorkflow.TryImportOrCancel()
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EAppReturnType::Cancel
115     Вызывает InWorkflow.Cancel()
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
117     Вызывает checkNoEntry()
```

<a id="sym-158954"></a>

## UE::SandboxedEditing::ImportViewDetail::AskUserToOverwriteAndProceed::__anonb16fbc220202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 105 · function

```
UE::SandboxedEditing::ImportViewDetail::AskUserToOverwriteAndProceed::__anonb16fbc220202(const FString& InFile)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&InValidationResult]
106 Возвращает InValidationResult.AskForOverwrite.Contains(InFile)
```

<a id="sym-158955"></a>

## UE::SandboxedEditing::FImportView::OnImportWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 122 · function

```
void UE::SandboxedEditing::FImportView::OnImportWorkflowStarted(FImportWorkflow & InWorkflow)
```

AST · строки 122–149

```
124 Вызывает InWorkflow.OnImportEnded().AddRaw(this, &FImportView::OnImportEnded)
126 Объявляет — TArray<FString> FilesToImport = ImportViewDetail::AskUserForFilesToImport(InWorkflow);
127 Если (FilesToImport.IsEmpty())
129   Вызывает InWorkflow.Cancel()
130   Завершает вызов без значения
133 Объявляет — const FImportValidationResult ValidationResult = InWorkflow.SetFilesToImport(FilesToImport);
134 Объявляет — const TArray<FString>& InvalidZips = ValidationResult.InvalidZips;
135 Если (!InvalidZips.IsEmpty())
137   Вызывает ImportViewDetail::ShowInvalidZipSelected(FilesToImport, InvalidZips)
138   Вызывает InWorkflow.Cancel()
139   Завершает вызов без значения
142 Если (!ValidationResult.AskForOverwrite.IsEmpty())
144   Вызывает ImportViewDetail::AskUserToOverwriteAndProceed(InWorkflow, FilesToImport, ValidationResult)
145   Завершает вызов без значения
148 Вызывает InWorkflow.TryImportOrCancel()
```

<a id="sym-158956"></a>

## UE::SandboxedEditing::ImportViewDetail::ShowSuccess

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 155 · function

```
void UE::SandboxedEditing::ImportViewDetail::ShowSuccess(TConstArrayView<FString> InImportedSandboxed)
```

AST · строки 155–173

```
157 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
158 Объявляет — const bool bOnlyOne = InImportedSandboxed.Num() == 1;
159 Объявляет — const FText Title = bOnlyOne ? FText::Format( LOCTEXT("Success.SingleFmt", "Imported {0}"), FText::AsCultureInvariant(SandboxModel::GetSandboxName(InImportedSandboxed[0]).Get(TEXT("sandbox"))) ) : FText::Format(LOCTEXT("Success.MultipleFmt", "Imported {0} {0}|plural(one=sandbox,other=sandboxes)"), InImportedSandboxed.Num());
166 Объявляет — FNotificationInfo NotificationInfo(Title);
167 Записывает в NotificationInfo.SubText значение bOnlyOne ? FText::Format(LOCTEXT("Success.SingleSubtextFmt", "Imported from {0}"), FText::AsCultureInvariant(InImportedSandboxed[0])) : FText::GetEmpty()
170 Записывает в NotificationInfo.ExpireDuration значение FadeOutTime
171 Записывает в NotificationInfo.FadeOutDuration значение FadeOutTime
172 Вызывает NotificationManager.AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-158957"></a>

## UE::SandboxedEditing::ImportViewDetail::ShowWithErrors

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 175 · function

```
void UE::SandboxedEditing::ImportViewDetail::ShowWithErrors(const FImportWorkflowResult & InResult,TConstArrayView<FString> InFilesToImport)
```

AST · строки 175–197

```
177 Объявляет — const bool bOnlyOne = InFilesToImport.Num() == 1;
178 Объявляет — const FString& FirstSandboxName = FPaths::GetPathLeaf(InFilesToImport[0]);
180 Объявляет — const FText Title = bOnlyOne ? FText::Format(LOCTEXT("WithErrors.TitleOnlyOne", "Failed to import {0}"), FText::AsCultureInvariant(FirstSandboxName)) : LOCTEXT("WithErrors.Title", "Imported with errors");
183 Объявляет — const FText SubText = bOnlyOne ? FText::GetEmpty() : FText::Format( LOCTEXT("WithErrors.SubtextFmt", "Imported {0} {0}|plural(one=sandbox,other=sandboxes).\nFailed to import {1}{1}|plural(one=sandbox,other=sandboxes)"), InFilesToImport.Num() - InResult.Errors.Num(), InResult.Errors.Num() );
191 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
192 Объявляет — FNotificationInfo NotificationInfo(Title);
193 Записывает в NotificationInfo.SubText значение SubText
194 Записывает в NotificationInfo.ExpireDuration значение FadeOutTime
195 Записывает в NotificationInfo.FadeOutDuration значение FadeOutTime
196 Вызывает NotificationManager.AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-158958"></a>

## UE::SandboxedEditing::ImportViewDetail::ShowCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 199 · function

```
void UE::SandboxedEditing::ImportViewDetail::ShowCancel()
```

AST · строки 199–206

```
201 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
202 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("Cancelled", "Cancelled sandbox import"));
203 Записывает в NotificationInfo.ExpireDuration значение FadeOutTime
204 Записывает в NotificationInfo.FadeOutDuration значение FadeOutTime
205 Вызывает NotificationManager.AddNotification(NotificationInfo)
```

<a id="sym-158959"></a>

## UE::SandboxedEditing::FImportView::OnImportEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.cpp, строка 209 · function

```
void UE::SandboxedEditing::FImportView::OnImportEnded(const FImportWorkflowResult & InImportResult)
```

AST · строки 209–222

```
211 Объявляет — const FImportWorkflow* Workflow = ViewModel->GetCurrentImportWorkflow();
212 Вызывает check(Workflow)
214 Операция — static_assert(static_cast<int32>(EImportWorkflowResult::Count) == 3, "Update this switch");
215 Выбор ветви — switch (InImportResult.ResultCode)
217   Ветка EImportWorkflowResult::Success
217     Вызывает ImportViewDetail::ShowSuccess(Workflow->GetFilesToImport())
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EImportWorkflowResult::SomeErrors
218     Вызывает ImportViewDetail::ShowWithErrors(InImportResult, Workflow->GetFilesToImport())
218     Выходит из ближайшего цикла или switch — break;
219   Ветка EImportWorkflowResult::Cancelled
219     Вызывает ImportViewDetail::ShowCancel()
219     Выходит из ближайшего цикла или switch — break;
220   Ветка default
220     Вызывает checkNoEntry()
```

<a id="sym-158960"></a>

## UE::SandboxedEditing::FImportView::FImportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.h, строка 20 · prototype

```
UE::SandboxedEditing::FImportView::FImportView(const TSharedRef<FSandboxControlsViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0159.md#sym-158947)

<a id="sym-158961"></a>

## UE::SandboxedEditing::FImportView::~FImportView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.h, строка 21 · prototype

```
UE::SandboxedEditing::FImportView::~FImportView()
```

[Разбор связанной реализации](symbols-0159.md#sym-158948)

<a id="sym-158962"></a>

## UE::SandboxedEditing::FImportView::OnImportWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.h, строка 28 · prototype

```
void UE::SandboxedEditing::FImportView::OnImportWorkflowStarted(FImportWorkflow & InWorkflow)
```

[Разбор связанной реализации](symbols-0159.md#sym-158955)

<a id="sym-158963"></a>

## UE::SandboxedEditing::FImportView::OnImportEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Views/Transfer/ImportView.h, строка 29 · prototype

```
void UE::SandboxedEditing::FImportView::OnImportEnded(const FImportWorkflowResult & InImportResult)
```

[Разбор связанной реализации](symbols-0159.md#sym-158959)

<a id="sym-158964"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.cpp, строка 17 · function

```
void UE::SandboxedEditing::SSandboxedEditingRoot::Construct(const FArguments & InArgs,const FBrowserViewModels & InViewModels)
```

AST · строки 17–44

```
19 Записывает в CommandBindings значение InArgs._CommandList
20 Записывает в ActiveSandboxTrackerViewModel значение InViewModels.ActiveSandboxTrackerViewModel
21 Записывает в ExternalSandboxViewModel значение InViewModels.ExternalSandboxViewModel
22 Вызывает ActiveSandboxViewModels.Emplace( InViewModels.ActiveSandboxDetailsViewModel, InViewModels.MetaDataViewModel, InViewModels.ActiveSandboxFileStateViewModel, InViewModels.FilterActiveSandboxFileStateViewModel, InViewModels.PersistViewModel )
27 Записывает в ActiveFileStateColumnsAttr значение InArgs._ActiveFileStateColumnsFactories
29 Вызывает ActiveSandboxTrackerViewModel->OnLoadSandbox().AddSP(this, &SSandboxedEditingRoot::UpdateWidgetContent)
30 Вызывает ActiveSandboxTrackerViewModel->OnLeaveSandbox().AddSP(this, &SSandboxedEditingRoot::ShowBrowser)
31 Вызывает ExternalSandboxViewModel->OnVisibilityChanged().AddSP(this, &SSandboxedEditingRoot::UpdateWidgetContent)
33 Объявляет — const SSandboxedEditingBrowser::FViewModels ViewModels { InViewModels.FilterSandboxViewModel, InViewModels.ListViewModel, InViewModels.ControlsViewModel, InViewModels.MetaDataViewModel, InViewModels.UnloadedSandboxFileStateViewModel, InViewModels.FilterUnloadedSandboxFileStateViewModel };
38 Записывает в Browser значение SNew(SSandboxedEditingBrowser, ViewModels) .CommandList(CommandBindings) .SandboxColumnFactories(InArgs._SandboxColumnFactories) .FileActionsColumnFactories(InArgs._BrowserFileActionsColumnFactories)
43 Вызывает UpdateWidgetContent()
```

<a id="sym-158965"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::OnKeyDown

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.cpp, строка 46 · function

```
FReply UE::SandboxedEditing::SSandboxedEditingRoot::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 46–54

```
48 Если (CommandBindings && CommandBindings->ProcessCommandBindings(InKeyEvent))
50   Возвращает FReply::Handled()
53 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-158966"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::UpdateWidgetContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.cpp, строка 56 · function

```
void UE::SandboxedEditing::SSandboxedEditingRoot::UpdateWidgetContent()
```

AST · строки 56–66

```
58 Если (ActiveSandboxTrackerViewModel->HasActiveSandbox())
60   Вызывает ShowActiveSandbox()
62 Иначе
64   Вызывает ShowBrowser()
```

<a id="sym-158967"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::ShowActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.cpp, строка 68 · function

```
void UE::SandboxedEditing::SSandboxedEditingRoot::ShowActiveSandbox()
```

AST · строки 68–76

```
70 Операция — ChildSlot [ SNew(SActiveSandbox, *ActiveSandboxViewModels) .CommandList(CommandBindings) .ColumnFactories(ActiveFileStateColumnsAttr.Get()) ]
```

<a id="sym-158968"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::ShowBrowser

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.cpp, строка 78 · function

```
void UE::SandboxedEditing::SSandboxedEditingRoot::ShowBrowser()
```

AST · строки 78–98

```
80 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ Browser.ToSharedRef() ] +SOverlay::Slot() [ SNew(SBox) .Visibility_Lambda([this]{ return ExternalSandboxViewModel->IsExternalSandboxActive() ? EVisibility::Visible : EVisibility::Collapsed; }) [ FileSandboxUI::MakeExternalSandboxActiveOverlay(ExternalSandboxViewModel.ToSharedRef()) ] ] ]
```

<a id="sym-158969"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::ShowBrowser::__anon3da9a9740102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.cpp, строка 92 · function

```
UE::SandboxedEditing::SSandboxedEditingRoot::ShowBrowser::__anon3da9a9740102
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает ExternalSandboxViewModel->IsExternalSandboxActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-158970"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.h, строка 29 · function

```
UE::SandboxedEditing::SSandboxedEditingRoot::SLATE_BEGIN_ARGS(SSandboxedEditingRoot)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-158971"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.h, строка 31 · prototype

```
UE::SandboxedEditing::SSandboxedEditingRoot::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The command list to bind selection-based commands to.
```

<a id="sym-158972"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::OnKeyDown

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.h, строка 45 · prototype

```
FReply UE::SandboxedEditing::SSandboxedEditingRoot::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0159.md#sym-158965)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-158973"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::UpdateWidgetContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.h, строка 67 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingRoot::UpdateWidgetContent()
```

[Разбор связанной реализации](symbols-0159.md#sym-158966)

Комментарий исходника

```
Sets the widget content to the browser or active session widget depending on whether we're in a sandbox.
```

<a id="sym-158974"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::ShowActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.h, строка 69 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingRoot::ShowActiveSandbox()
```

[Разбор связанной реализации](symbols-0159.md#sym-158967)

<a id="sym-158975"></a>

## UE::SandboxedEditing::SSandboxedEditingRoot::ShowBrowser

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/SSandboxedEditingRoot.h, строка 70 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingRoot::ShowBrowser()
```

[Разбор связанной реализации](symbols-0159.md#sym-158968)

<a id="sym-158976"></a>

## UE::SandboxedEditing::SActiveSandbox::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.cpp, строка 27 · function

```
void UE::SandboxedEditing::SActiveSandbox::Construct(const FArguments & InArgs,const FViewModels & InViewModels)
```

AST · строки 27–69

```
29 Записывает в ActiveSandboxViewModel значение InViewModels.ActiveSandboxViewModel
31 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(1) [ SNew(SActiveSandboxToolbar, InViewModels.ActiveSandboxViewModel) .CommandList(InArgs._CommandList) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorThickness) .SeparatorImage(&FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorBrush) ] +SVerticalBox::Slot() .AutoHeight() .Padding(1) [ MakeDescription(InViewModels) ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(1) [ MakeFileChangesContent(InArgs, InViewModels) ] ] ]
```

<a id="sym-158977"></a>

## UE::SandboxedEditing::SActiveSandbox::MakeDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.cpp, строка 71 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SActiveSandbox::MakeDescription(const FViewModels & InViewModels)
```

AST · строки 71–89

```
73 Возвращает SNew(SExpandableArea) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Description.Label", "Description")) ] .BodyContent() [ SNew(SBox) .MinDesiredHeight(120) [ SNew(SSandboxDescription, InViewModels.MetaDataViewModel) .SandboxPath(ActiveSandboxViewModel->GetSandboxPath()) ] ]
```

<a id="sym-158978"></a>

## UE::SandboxedEditing::SActiveSandbox::MakeFileChangesContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.cpp, строка 91 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SActiveSandbox::MakeFileChangesContent(const FArguments & InArgs,const FViewModels & InViewModels)
```

AST · строки 91–112

```
93 Объявляет — const SActiveSandboxFileChanges::FViewModels ViewModels( InViewModels.ActiveSandboxViewModel, InViewModels.ActiveSandboxFileStateModel, InViewModels.FilterActiveSandboxFileStateModel, InViewModels.PersistViewModel );
98 Возвращает SNew(SExpandableArea) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("FileChanges.Label", "Changes")) .ToolTipText(LOCTEXT("FileChanges.Tooltip", "The file changes made in this sandbox")) ] .BodyContent() [ SNew(SActiveSandboxFileChanges, ViewModels) .CommandList(InArgs._CommandList) .ColumnFactories(InArgs._ColumnFactories) ]
```

<a id="sym-158979"></a>

## UE::SandboxedEditing::SActiveSandbox::FViewModels::FViewModels

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.h, строка 33 · function

```
UE::SandboxedEditing::SActiveSandbox::FViewModels::FViewModels(const TSharedRef<FActiveSandboxDetailsViewModel> & InActiveSandboxViewModel,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel,const TSharedRef<FActiveSandboxFileStateViewModel> & InActiveSandboxFileStateModel,const TSharedRef<FFilterFileStateViewModel> & InFilterActiveSandboxFileStateModel,const TSharedRef<FPersistSandboxViewModel> & InPersistViewModel)
```

AST · строки 33–45

```
40 Инициализирует — : ActiveSandboxViewModel(InActiveSandboxViewModel) , MetaDataViewModel(InMetaDataViewModel) , ActiveSandboxFileStateModel(InActiveSandboxFileStateModel) , FilterActiveSandboxFileStateModel(InFilterActiveSandboxFileStateModel) , PersistViewModel(InPersistViewModel)
45 Пустое тело функции.
```

<a id="sym-158980"></a>

## UE::SandboxedEditing::SActiveSandbox::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.h, строка 48 · function

```
UE::SandboxedEditing::SActiveSandbox::SLATE_BEGIN_ARGS(SActiveSandbox)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-158981"></a>

## UE::SandboxedEditing::SActiveSandbox::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.h, строка 50 · prototype

```
UE::SandboxedEditing::SActiveSandbox::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The command list to bind commands to.
```

<a id="sym-158982"></a>

## UE::SandboxedEditing::SActiveSandbox::MakeDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.h, строка 64 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SActiveSandbox::MakeDescription(const FViewModels & InViewModels)
```

[Разбор связанной реализации](symbols-0159.md#sym-158977)

Комментарий исходника

```
Make the description widget.
```

<a id="sym-158983"></a>

## UE::SandboxedEditing::SActiveSandbox::MakeFileChangesContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandbox.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SActiveSandbox::MakeFileChangesContent(const FArguments & InArgs,const FViewModels & InViewModels)
```

[Разбор связанной реализации](symbols-0159.md#sym-158978)

Комментарий исходника

```
Makes the widget that displays the files changed by the current sandbox.
```

<a id="sym-158984"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 28 · function

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::Construct(const FArguments & InArgs,const FViewModels & InViewModels)
```

AST · строки 28–44

```
32 Записывает в PersistViewModel значение InViewModels.PersistViewModel
33 Записывает в CommandList значение InArgs._CommandList
35 Операция — ChildSlot [ SAssignNew(FileActionWidget, SFilterableFileStateListView, InViewModels.FileActionsViewModel, InViewModels.FilterViewModel) .ColumnFactories(InArgs._ColumnFactories) .NoChangesText(LOCTEXT("NoItems", "File changes appear here once you edit, add, or remove a file.")) .OnContextMenuOpening(this, &SActiveSandboxFileChanges::MakeFileChangeContextMenu) ]
43 Вызывает BindCommands(InViewModels)
```

<a id="sym-158985"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::MakeFileChangeContextMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 46 · function

```
TSharedPtr<SWidget> UE::SandboxedEditing::SActiveSandboxFileChanges::MakeFileChangeContextMenu()
```

AST · строки 46–69

```
48 Объявляет — FMenuBuilder Menu(true, CommandList);
49 Объявляет — FFileStateCommands& FileStateCommands = FFileStateCommands::Get();
51 Вызывает Menu.BeginSection(TEXT("Actions"), LOCTEXT("FileActions", "File Actions"))
52 Вызывает Menu.AddMenuEntry(FileStateCommands.PersistSelected)
53 Если (ActiveFileChangesDetail::CVarAllowRevertUI.GetValueOnGameThread())
55   Вызывает Menu.AddMenuEntry( LOCTEXT("Revert", "Revert"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SActiveSandboxFileChanges::RevertSelection), FCanExecuteAction::CreateSP(this, &SActiveSandboxFileChanges::CanRevertSelection) ))
64 Вызывает Menu.EndSection()
66 Вызывает FileStateCommandBindings->AppendMenu(Menu)
68 Возвращает Menu.MakeWidget()
```

<a id="sym-158986"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::BindCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 71 · function

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::BindCommands(const FViewModels & InViewModels)
```

AST · строки 71–88

```
73 Записывает в FileStateCommandBindings значение MakeUnique<FFileStateCommandBindings>( InViewModels.ActiveSandboxViewModel->GetSandboxPath(), FileStateMenu::MakeSelectedFilesAttribute(FileActionWidget->GetListView().ToSharedRef()) )
78 Если (!CommandList)
80   Завершает вызов без значения
83 Объявляет — FFileStateCommands& FileStateCommands = FFileStateCommands::Get();
84 Вызывает CommandList->MapAction(FileStateCommands.PersistSelected, FExecuteAction::CreateSP(this, &SActiveSandboxFileChanges::HandlePersistSelected), FCanExecuteAction::CreateSP(this, &SActiveSandboxFileChanges::CanPersistSelected) )
```

<a id="sym-158987"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::HandlePersistSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 90 · function

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::HandlePersistSelected() const
```

AST · строки 90–98

```
92 Если (CanPersistSelected())
94   Вызывает PersistViewModel->StartPersistWorkflowForActiveSandbox( FileStateMenu::TransformSelectedItems(FileActionWidget->GetListView().ToSharedRef()) )
```

<a id="sym-158988"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::CanPersistSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 100 · function

```
bool UE::SandboxedEditing::SActiveSandboxFileChanges::CanPersistSelected() const
```

Возвращает результат PersistViewModel->CanStartPersistWorkflowForActiveSandbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает PersistViewModel->CanStartPersistWorkflowForActiveSandbox()
```

<a id="sym-158989"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::RevertSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 105 · function

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::RevertSelection() const
```

AST · строки 105–112

```
107 Если (CanRevertSelection())
109   Объявляет — const TArray<FString> Selection = FileStateMenu::TransformSelectedItems(FileActionWidget->GetListView().ToSharedRef());
110   Вызывает SandboxModel::RevertSpecifiedChanges(Selection)
```

<a id="sym-158990"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::CanRevertSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.cpp, строка 114 · function

```
bool UE::SandboxedEditing::SActiveSandboxFileChanges::CanRevertSelection() const
```

AST · строки 114–118

```
116 Объявляет — const TArray<FString> Selection = FileStateMenu::TransformSelectedItems(FileActionWidget->GetListView().ToSharedRef());
117 Возвращает !Selection.IsEmpty() && SandboxModel::CanRevertSpecifiedChanges(Selection)
```

<a id="sym-158991"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::FViewModels::FViewModels

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 32 · function

```
UE::SandboxedEditing::SActiveSandboxFileChanges::FViewModels::FViewModels(const TSharedRef<FActiveSandboxDetailsViewModel> & InActiveSandboxViewModel,const TSharedRef<IFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel,const TSharedRef<FPersistSandboxViewModel> & InPersistViewModel)
```

AST · строки 32–42

```
38 Инициализирует — : ActiveSandboxViewModel(InActiveSandboxViewModel) , FileActionsViewModel(InFileActionsViewModel) , FilterViewModel(InFilterViewModel) , PersistViewModel(InPersistViewModel)
42 Пустое тело функции.
```

<a id="sym-158992"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 45 · function

```
UE::SandboxedEditing::SActiveSandboxFileChanges::SLATE_BEGIN_ARGS(SActiveSandboxFileChanges)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-158993"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 47 · prototype

```
UE::SandboxedEditing::SActiveSandboxFileChanges::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The command list to bind commands to.
```

<a id="sym-158994"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::MakeFileChangeContextMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 69 · prototype

```
TSharedPtr<SWidget> UE::SandboxedEditing::SActiveSandboxFileChanges::MakeFileChangeContextMenu()
```

[Разбор связанной реализации](symbols-0159.md#sym-158985)

Комментарий исходника

```
@return The context menu for FileActionWidget.
```

<a id="sym-158995"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::BindCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 72 · prototype

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::BindCommands(const FViewModels & InViewModels)
```

[Разбор связанной реализации](symbols-0159.md#sym-158986)

Комментарий исходника

```
Binds the commands that this widget introduces.
```

<a id="sym-158996"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::HandlePersistSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 75 · prototype

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::HandlePersistSelected() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158987)

Комментарий исходника

```
Brings up the persist dialogue with the current selection pre-selected.
```

<a id="sym-158997"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::CanPersistSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 77 · prototype

```
bool UE::SandboxedEditing::SActiveSandboxFileChanges::CanPersistSelected() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158988)

Комментарий исходника

```
@return Whether the persist dialogue can be created at this time
```

<a id="sym-158998"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::RevertSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 80 · prototype

```
void UE::SandboxedEditing::SActiveSandboxFileChanges::RevertSelection() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158989)

Комментарий исходника

```
Handles command for reverting current selection.
```

<a id="sym-158999"></a>

## UE::SandboxedEditing::SActiveSandboxFileChanges::CanRevertSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxFileChanges.h, строка 82 · prototype

```
bool UE::SandboxedEditing::SActiveSandboxFileChanges::CanRevertSelection() const
```

[Разбор связанной реализации](symbols-0159.md#sym-158990)

Комментарий исходника

```
Whether there is a selection, and it can be reverted.
```

<a id="sym-159000"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.cpp, строка 21 · function

```
void UE::SandboxedEditing::SActiveSandboxToolbar::Construct(const FArguments & InArgs,const TSharedRef<FActiveSandboxDetailsViewModel> & InActiveSandboxViewModel)
```

AST · строки 21–85

```
23 Записывает в ActiveSandboxViewModel значение InActiveSandboxViewModel
25 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 1.0f)) [ MakeNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4, 3) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.0f)) [ MakePrimaryButtonByCommand( InArgs._CommandList, FBrowserCommands::Get().PersistSandbox, LOCTEXT("PersistLabel", "Persist") ) ] // Move all the other content to the right if the panel is big +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] // Leave button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.0f)) [ MakeIconButtonByCommand( FSandboxedEditingStyle::Get().GetBrush("SandboxedEditing.Browser.LeaveSandbox"), InArgs._CommandList, FBrowserCommands::Get().LeaveSandbox, TAttribute<FText>::CreateSP(this, &SActiveSandboxToolbar::GetLeaveButtonToolTipText) ) ] // Go to settings +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.0f)) [ CreateOpenSettingsButton() ] ]
```

