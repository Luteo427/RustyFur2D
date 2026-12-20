# Записи 945001–946000

[По модулям](README.md) · [Предыдущий том](symbols-0945.md) · [Следующий том](symbols-0947.md)

<a id="sym-945001"></a>

## IDesktopPlatform::RegisterEngineInstallation

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 174 · prototype

```
bool IDesktopPlatform::RegisterEngineInstallation(const FString & RootDir,FString & OutIdentifier)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945002"></a>

## IDesktopPlatform::EnumerateEngineInstallations

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 182 · prototype

```
void IDesktopPlatform::EnumerateEngineInstallations(TMap<FString,FString> & OutInstallations)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945003"></a>

## IDesktopPlatform::EnumerateLauncherEngineInstallations

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 189 · prototype

```
void IDesktopPlatform::EnumerateLauncherEngineInstallations(TMap<FString,FString> & OutInstallations)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945004"></a>

## IDesktopPlatform::EnumerateLauncherSampleInstallations

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 196 · prototype

```
void IDesktopPlatform::EnumerateLauncherSampleInstallations(TArray<FString> & OutInstallations)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945005"></a>

## IDesktopPlatform::EnumerateLauncherSampleProjects

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 203 · prototype

```
void IDesktopPlatform::EnumerateLauncherSampleProjects(TArray<FString> & OutFileNames)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945006"></a>

## IDesktopPlatform::GetEngineRootDirFromIdentifier

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 211 · prototype

```
bool IDesktopPlatform::GetEngineRootDirFromIdentifier(const FString & Identifier,FString & OutRootDir)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945007"></a>

## IDesktopPlatform::GetEngineIdentifierFromRootDir

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 219 · prototype

```
bool IDesktopPlatform::GetEngineIdentifierFromRootDir(const FString & RootDir,FString & OutIdentifier)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945008"></a>

## IDesktopPlatform::GetDefaultEngineIdentifier

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 227 · prototype

```
bool IDesktopPlatform::GetDefaultEngineIdentifier(FString & OutIdentifier)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945009"></a>

## IDesktopPlatform::IsPreferredEngineIdentifier

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 236 · prototype

```
bool IDesktopPlatform::IsPreferredEngineIdentifier(const FString & Identifier,const FString & OtherIdentifier)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945010"></a>

## IDesktopPlatform::GetDefaultEngineRootDir

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 244 · prototype

```
bool IDesktopPlatform::GetDefaultEngineRootDir(FString & OutRootDir)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945011"></a>

## IDesktopPlatform::GetEngineSavedConfigDirectory

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 252 · prototype

```
FString IDesktopPlatform::GetEngineSavedConfigDirectory(const FString & Identifier)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945012"></a>

## IDesktopPlatform::TryGetEngineVersion

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 263 · prototype

```
bool IDesktopPlatform::TryGetEngineVersion(const FString & RootDir,FEngineVersion & OutVersion)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945013"></a>

## IDesktopPlatform::IsStockEngineRelease

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 271 · prototype

```
bool IDesktopPlatform::IsStockEngineRelease(const FString & Identifier)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945014"></a>

## IDesktopPlatform::TryParseStockEngineVersion

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 280 · prototype

```
bool IDesktopPlatform::TryParseStockEngineVersion(const FString & Identifier,FEngineVersion & OutVersion)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945015"></a>

## IDesktopPlatform::IsSourceDistribution

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 287 · prototype

```
bool IDesktopPlatform::IsSourceDistribution(const FString & RootDir)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945016"></a>

## IDesktopPlatform::IsPerforceBuild

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 294 · prototype

```
bool IDesktopPlatform::IsPerforceBuild(const FString & RootDir)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945017"></a>

## IDesktopPlatform::IsValidRootDirectory

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 301 · prototype

```
bool IDesktopPlatform::IsValidRootDirectory(const FString & RootDir)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945018"></a>

## IDesktopPlatform::VerifyFileAssociations

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 308 · prototype

```
bool IDesktopPlatform::VerifyFileAssociations()
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945019"></a>

## IDesktopPlatform::UpdateFileAssociations

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 315 · prototype

```
bool IDesktopPlatform::UpdateFileAssociations()
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945020"></a>

## IDesktopPlatform::SetEngineIdentifierForProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 324 · prototype

```
bool IDesktopPlatform::SetEngineIdentifierForProject(const FString & ProjectFileName,const FString & Identifier)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945021"></a>

## IDesktopPlatform::GetEngineIdentifierForProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 333 · prototype

```
bool IDesktopPlatform::GetEngineIdentifierForProject(const FString & ProjectFileName,FString & OutIdentifier)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945022"></a>

## IDesktopPlatform::OpenProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 341 · prototype

```
bool IDesktopPlatform::OpenProject(const FString & ProjectFileName)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945023"></a>

## IDesktopPlatform::CleanGameProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 351 · prototype

```
bool IDesktopPlatform::CleanGameProject(const FString & ProjectDir,FString & OutFailPath,FFeedbackContext * Warn)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945024"></a>

## IDesktopPlatform::CompileGameProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 362 · prototype

```
bool IDesktopPlatform::CompileGameProject(const FString & RootDir,const FString & ProjectFileName,FFeedbackContext * Warn,ECompilationResult::Type * OutResult=nullptr)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945025"></a>

## IDesktopPlatform::GenerateProjectFiles

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 372 · prototype

```
bool IDesktopPlatform::GenerateProjectFiles(const FString & RootDir,const FString & ProjectFileName,FFeedbackContext * Warn,FString LogFilePath=FString ())
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945026"></a>

## IDesktopPlatform::IsUnrealBuildToolAvailable

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 379 · prototype

```
bool IDesktopPlatform::IsUnrealBuildToolAvailable()
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945027"></a>

## IDesktopPlatform::InvokeUnrealBuildToolSync

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 386 · prototype

```
bool IDesktopPlatform::InvokeUnrealBuildToolSync(const FString & InCmdLineParams,FOutputDevice & Ar,bool bSkipBuildUBT,int32 & OutReturnCode,FString & OutProcOutput)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945028"></a>

## IDesktopPlatform::InvokeUnrealBuildToolAsync

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 393 · prototype

```
FProcHandle IDesktopPlatform::InvokeUnrealBuildToolAsync(const FString & InCmdLineParams,FOutputDevice & Ar,void * & OutReadPipe,void * & OutWritePipe,bool bSkipBuildUBT=false)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945029"></a>

## IDesktopPlatform::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 404 · prototype

```
bool IDesktopPlatform::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945030"></a>

## IDesktopPlatform::RunUnrealBuildTool

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 416 · prototype

```
bool IDesktopPlatform::RunUnrealBuildTool(const FText & Description,const FString & RootDir,const FString & Arguments,FFeedbackContext * Warn,int32 & OutExitCode)
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945031"></a>

## IDesktopPlatform::IsUnrealBuildToolRunning

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 423 · prototype

```
bool IDesktopPlatform::IsUnrealBuildToolRunning()
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945032"></a>

## IDesktopPlatform::GetTargetsForProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 430 · prototype

```
const TArray<FTargetInfo> & IDesktopPlatform::GetTargetsForProject(const FString & ProjectFile) const
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945033"></a>

## IDesktopPlatform::GetTargetsForCurrentProject

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 437 · prototype

```
const TArray<FTargetInfo> & IDesktopPlatform::GetTargetsForCurrentProject() const
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945034"></a>

## IDesktopPlatform::GetUserTempPath

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 444 · prototype

```
FString IDesktopPlatform::GetUserTempPath()
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945035"></a>

## IDesktopPlatform::GetNativeFeedbackContext

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 451 · prototype

```
FFeedbackContext * IDesktopPlatform::GetNativeFeedbackContext()
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945036"></a>

## IDesktopPlatform::EnumerateProjectsKnownByEngine

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 461 · prototype

```
bool IDesktopPlatform::EnumerateProjectsKnownByEngine(const FString & Identifier,bool bIncludeNativeProjects,TArray<FString> & OutProjectFileNames)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945037"></a>

## IDesktopPlatform::GetDefaultProjectCreationPath

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 468 · prototype

```
FString IDesktopPlatform::GetDefaultProjectCreationPath()
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945038"></a>

## IDesktopPlatform::GetOidcAccessToken

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 483 · prototype

```
bool IDesktopPlatform::GetOidcAccessToken(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945039"></a>

## IDesktopPlatform::GetOidcAccessTokenWithRemoteConfig

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 497 · prototype

```
bool IDesktopPlatform::GetOidcAccessTokenWithRemoteConfig(const FString & RootDir,const FString & RemoteHost,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945040"></a>

## IDesktopPlatform::GetOidcAccessToken

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 513 · prototype

```
bool IDesktopPlatform::GetOidcAccessToken(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945041"></a>

## IDesktopPlatform::GetOidcAccessTokenWithRemoteConfig

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 528 · prototype

```
bool IDesktopPlatform::GetOidcAccessTokenWithRemoteConfig(const FString & RootDir,const FString & RemoteHost,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945042"></a>

## IDesktopPlatform::GetOidcTokenStatus

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 540 · prototype

```
bool IDesktopPlatform::GetOidcTokenStatus(const FString & RootDir,const FString & ProjectFileName,const FString & ProviderIdentifier,FFeedbackContext * Warn,int & OutStatus)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945043"></a>

## IDesktopPlatform::GetOidcTokenExecutableFilename

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 548 · prototype

```
UE_INTERNAL FString IDesktopPlatform::GetOidcTokenExecutableFilename(const FString & RootDir) const
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945044"></a>

## IDesktopPlatform::GetHordeUrl

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 557 · prototype

```
bool IDesktopPlatform::GetHordeUrl(FString & OutHordeUrl,FString * OutHordeUrlConfigSource=nullptr)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945045"></a>

## IDesktopPlatform::SetHordeUrl

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 564 · prototype

```
void IDesktopPlatform::SetHordeUrl(const FString & HordeUrl)
```

Явное объявление · строки 564–564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945046"></a>

## IDesktopPlatform::GetHordeAccessToken

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 577 · prototype

```
bool IDesktopPlatform::GetHordeAccessToken(const FString & HordeUrl,EDesktopLoginInteractionLevel InteractionLevel,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945047"></a>

## IDesktopPlatform::GetHordeAccessToken

Source/Developer/DesktopPlatform/Public/IDesktopPlatform.h, строка 591 · prototype

```
bool IDesktopPlatform::GetHordeAccessToken(const FString & HordeUrl,bool bUnattended,FFeedbackContext * Warn,FString & OutToken,FDateTime & OutTokenExpiresAt,bool & bOutWasInteractiveLogin)
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945048"></a>

## EProjectTypeFromString

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 25 · prototype

```
EProjectType EProjectTypeFromString(const FString & ProjectTypeName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944670)

<a id="sym-945049"></a>

## FInstalledPlatformInfo::Get

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 72 · prototype

```
UE_API FInstalledPlatformInfo & FInstalledPlatformInfo::Get()
```

[Разбор связанной реализации](symbols-0945.md#sym-944673)

Комментарий исходника

```
Accessor for singleton
```

<a id="sym-945050"></a>

## FInstalledPlatformInfo::IsValidConfiguration

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 77 · prototype

```
UE_API bool FInstalledPlatformInfo::IsValidConfiguration(const EBuildConfiguration Configuration,EProjectType ProjectType=EProjectType::Any) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944674)

Комментарий исходника

```
Queries whether a configuration is valid for any available platform
```

<a id="sym-945051"></a>

## FInstalledPlatformInfo::IsValidPlatform

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 82 · prototype

```
UE_API bool FInstalledPlatformInfo::IsValidPlatform(const FString & PlatformName,EProjectType ProjectType=EProjectType::Any) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944676)

Комментарий исходника

```
Queries whether a platform has any valid configurations
```

<a id="sym-945052"></a>

## FInstalledPlatformInfo::IsValidPlatformAndConfiguration

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 87 · prototype

```
UE_API bool FInstalledPlatformInfo::IsValidPlatformAndConfiguration(const EBuildConfiguration Configuration,const FString & PlatformName,EProjectType ProjectType=EProjectType::Any) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944678)

Комментарий исходника

```
Queries whether a platform and configuration combination is valid
```

<a id="sym-945053"></a>

## FInstalledPlatformInfo::CanDisplayPlatform

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 92 · prototype

```
UE_API bool FInstalledPlatformInfo::CanDisplayPlatform(const FString & PlatformName,EProjectType ProjectType) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944680)

Комментарий исходника

```
Queries whether a platform can be displayed as an option, even if it's not supported for the specified project type
```

<a id="sym-945054"></a>

## FInstalledPlatformInfo::IsValidTargetType

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 97 · prototype

```
UE_API bool FInstalledPlatformInfo::IsValidTargetType(EBuildTargetType TargetType) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944682)

Комментарий исходника

```
Queries whether a target type is valid for any configuration
```

<a id="sym-945055"></a>

## FInstalledPlatformInfo::IsValid

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 107 · prototype

```
UE_API bool FInstalledPlatformInfo::IsValid(TOptional<EBuildTargetType> TargetType,TOptional<FString> Platform,TOptional<EBuildConfiguration> Configuration,EProjectType ProjectType,EInstalledPlatformState State) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944684)

Комментарий исходника

```
Determines whether the given target type is supported
@param TargetType The target type being built
@param Platform The platform being built
@param Configuration The configuration being built
@param ProjectType The project type required
@param State State of the given platform support
@return True if the target can be built
```

<a id="sym-945056"></a>

## FInstalledPlatformInfo::IsValidPlatformArchitecture

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 114 · prototype

```
UE_API bool FInstalledPlatformInfo::IsValidPlatformArchitecture(const FString & PlatformName,const FString & Architecture) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944685)

Комментарий исходника

```
Queries whether a platform architecture is valid for any configuration
@param PlatformName Name of the platform's binary folder (eg. Win64, Android)
@param Architecture Either a full architecture name or a partial substring for CPU/GPU combinations (eg. "-armv7", "-es2")
```

<a id="sym-945057"></a>

## FInstalledPlatformInfo::IsPlatformMissingRequiredFile

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 119 · prototype

```
UE_API bool FInstalledPlatformInfo::IsPlatformMissingRequiredFile(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944687)

Комментарий исходника

```
Queries whether a platform has any missing required files
```

<a id="sym-945058"></a>

## FInstalledPlatformInfo::OpenInstallerOptions

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 126 · prototype

```
UE_API bool FInstalledPlatformInfo::OpenInstallerOptions()
```

[Разбор связанной реализации](symbols-0945.md#sym-944689)

Комментарий исходника

```
Attempts to open the Launcher to the Installer options so that additional platforms can be downloaded

@return false if the engine is not a stock release, user cancels action or launcher fails to load
```

<a id="sym-945059"></a>

## FInstalledPlatformInfo::FInstalledPlatformInfo

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 132 · prototype

```
FInstalledPlatformInfo::FInstalledPlatformInfo()
```

[Разбор связанной реализации](symbols-0945.md#sym-944671)

Комментарий исходника

```
Constructor
```

<a id="sym-945060"></a>

## FInstalledPlatformInfo::ParsePlatformConfiguration

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 137 · prototype

```
void FInstalledPlatformInfo::ParsePlatformConfiguration(FString PlatformConfiguration)
```

[Разбор связанной реализации](symbols-0945.md#sym-944672)

Комментарий исходника

```
Parse platform configuration info from a config file entry
```

<a id="sym-945061"></a>

## FInstalledPlatformInfo::ContainsValidConfiguration

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 142 · prototype

```
bool FInstalledPlatformInfo::ContainsValidConfiguration(TFunctionRef<bool (const FInstalledPlatformConfiguration)> ConfigFilter) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944690)

Комментарий исходника

```
Given a filter function, checks whether any configuration passes that filter and has required file
```

<a id="sym-945062"></a>

## FInstalledPlatformInfo::ContainsMatchingConfiguration

Source/Developer/DesktopPlatform/Public/InstalledPlatformInfo.h, строка 148 · prototype

```
bool FInstalledPlatformInfo::ContainsMatchingConfiguration(TFunctionRef<bool (const FInstalledPlatformConfiguration)> ConfigFilter) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944691)

Комментарий исходника

```
Given a filter function, checks whether any configuration passes that filter
Doesn't check whether required file exists, so that we can find platforms that can be optionally installed
```

<a id="sym-945063"></a>

## FMultiPlatformTargetReceiptBuildWorkers::FMultiPlatformTargetReceiptBuildWorkers

Source/Developer/DesktopPlatform/Public/MultiPlatformTargetReceiptBuildWorkers.h, строка 19 · prototype

```
UE_API FMultiPlatformTargetReceiptBuildWorkers::FMultiPlatformTargetReceiptBuildWorkers(FStringView TargetReceiptFilePath)
```

[Разбор связанной реализации](symbols-0945.md#sym-944794)

<a id="sym-945064"></a>

## FMultiPlatformTargetReceiptBuildWorkers::~FMultiPlatformTargetReceiptBuildWorkers

Source/Developer/DesktopPlatform/Public/MultiPlatformTargetReceiptBuildWorkers.h, строка 20 · prototype

```
UE_API FMultiPlatformTargetReceiptBuildWorkers::~FMultiPlatformTargetReceiptBuildWorkers()
```

[Разбор связанной реализации](symbols-0945.md#sym-944795)

<a id="sym-945065"></a>

## FMultiPlatformTargetReceiptBuildWorkers::FMultiPlatformTargetReceiptBuildWorkers

Source/Developer/DesktopPlatform/Public/MultiPlatformTargetReceiptBuildWorkers.h, строка 22 · prototype

```
FMultiPlatformTargetReceiptBuildWorkers::FMultiPlatformTargetReceiptBuildWorkers(const FMultiPlatformTargetReceiptBuildWorkers &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945066"></a>

## FMultiPlatformTargetReceiptBuildWorkers::operator =

Source/Developer/DesktopPlatform/Public/MultiPlatformTargetReceiptBuildWorkers.h, строка 23 · prototype

```
FMultiPlatformTargetReceiptBuildWorkers & FMultiPlatformTargetReceiptBuildWorkers::operator =(const FMultiPlatformTargetReceiptBuildWorkers &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945067"></a>

## PlatformInfo::FTargetPlatformInfo::FTargetPlatformInfo

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 51 · prototype

```
PlatformInfo::FTargetPlatformInfo::FTargetPlatformInfo(const FString & InIniPlatformName,EBuildTargetType InType,const FString & InCookFlavor)
```

[Разбор связанной реализации](symbols-0945.md#sym-944833)

<a id="sym-945068"></a>

## PlatformInfo::FTargetPlatformInfo::IsVanilla

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 84 · function

```
bool PlatformInfo::FTargetPlatformInfo::IsVanilla() const
```

Возвращает результат PlatformFlavor.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает PlatformFlavor.IsNone()
```

<a id="sym-945069"></a>

## PlatformInfo::FTargetPlatformInfo::IsFlavor

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 90 · function

```
bool PlatformInfo::FTargetPlatformInfo::IsFlavor() const
```

AST · строки 90–93

```
92 Возвращает !PlatformFlavor.IsNone()
```

<a id="sym-945070"></a>

## PlatformInfo::FTargetPlatformInfo::GetIconStyleName

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 96 · function

```
FName PlatformInfo::FTargetPlatformInfo::GetIconStyleName(const EPlatformIconSize InIconSize) const
```

Возвращает результат DataDrivenPlatformInfo->GetIconStyleName с аргументами InIconSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает DataDrivenPlatformInfo->GetIconStyleName(InIconSize)
```

<a id="sym-945071"></a>

## PlatformInfo::FindPlatformInfo

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 108 · prototype

```
const FTargetPlatformInfo * PlatformInfo::FindPlatformInfo(const FName & InPlatformName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944835)

Комментарий исходника

```
Try and find the information for the given platform
@param InPlatformName - The name of the platform to find
@return The platform info if the platform was found, null otherwise
```

<a id="sym-945072"></a>

## PlatformInfo::FindVanillaPlatformInfo

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 115 · prototype

```
const FTargetPlatformInfo * PlatformInfo::FindVanillaPlatformInfo(const FName & InPlatformName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944836)

Комментарий исходника

```
Try and find the vanilla information for the given platform
@param InPlatformName - The name of the platform to find (can be a flavor, but you'll still get back the vanilla platform)
@return The platform info if the platform was found, null otherwise
```

<a id="sym-945073"></a>

## PlatformInfo::GetPlatformInfoArray

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 121 · prototype

```
const TArray<FTargetPlatformInfo * > & PlatformInfo::GetPlatformInfoArray()
```

[Разбор связанной реализации](symbols-0945.md#sym-944838)

Комментарий исходника

```
Get an array of all the platforms we know about
@return The pointer to the start of the platform array
```

<a id="sym-945074"></a>

## PlatformInfo::GetVanillaPlatformInfoArray

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 127 · prototype

```
const TArray<FTargetPlatformInfo * > & PlatformInfo::GetVanillaPlatformInfoArray()
```

[Разбор связанной реализации](symbols-0945.md#sym-944839)

Комментарий исходника

```
Get an array of only the vanilla platforms
@return The pointer to the start of the platform array
```

<a id="sym-945075"></a>

## PlatformInfo::UpdatePlatformDisplayName

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 134 · prototype

```
void PlatformInfo::UpdatePlatformDisplayName(FString InPlatformName,FText InDisplayName)
```

[Разбор связанной реализации](symbols-0945.md#sym-944837)

Комментарий исходника

```
Update the display name for a platform
@param InPlatformName - The platform to update
@param InDisplayName - The new display name
```

<a id="sym-945076"></a>

## PlatformInfo::GetAllPlatformGroupNames

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 141 · prototype

```
const TArray<FName> & PlatformInfo::GetAllPlatformGroupNames()
```

[Разбор связанной реализации](symbols-0945.md#sym-944840)

Комментарий исходника

```
Returns a list of all defined Platform Groups, excluding None.
Used to to present a list in the Per-Platform Properties UI.
@return An array of FNames.
```

<a id="sym-945077"></a>

## PlatformInfo::GetAllVanillaPlatformNames

Source/Developer/DesktopPlatform/Public/PlatformInfo.h, строка 148 · prototype

```
const TArray<FName> & PlatformInfo::GetAllVanillaPlatformNames()
```

[Разбор связанной реализации](symbols-0945.md#sym-944841)

Комментарий исходника

```
Returns a list of all defined Platform, in vanilla form.
Used to to present a list in the Per-Platform Properties UI.
@return An array of FNames.
```

<a id="sym-945078"></a>

## TSteamDeckDevice::TSteamDeckDevice

Source/Developer/DesktopPlatform/Public/SteamDeck/SteamDeckDevice.h, строка 18 · function

```
TSteamDeckDevice::TSteamDeckDevice(FString InIpAddr,FString InDeviceName,FString InUserName,FString InPassword,const ITargetPlatformControls & InTargetPlatformControls,const TCHAR * InRuntimeOSName)
```

AST · строки 18–26

```
19 Инициализирует — : ParentDeviceClass(InTargetPlatformControls) , IpAddr(InIpAddr) , UserName(InUserName) , Password(InPassword) , RuntimeOSName(InRuntimeOSName)
25 Записывает в DeviceName значение FString::Printf(TEXT("%s (%s)"), *InDeviceName, InRuntimeOSName)
```

<a id="sym-945079"></a>

## TSteamDeckDevice::GetName

Source/Developer/DesktopPlatform/Public/SteamDeck/SteamDeckDevice.h, строка 28 · function

```
FString TSteamDeckDevice::GetName() const
```

AST · строки 28–31

```
30 Возвращает DeviceName
```

<a id="sym-945080"></a>

## TSteamDeckDevice::GetId

Source/Developer/DesktopPlatform/Public/SteamDeck/SteamDeckDevice.h, строка 33 · function

```
FTargetDeviceId TSteamDeckDevice::GetId() const
```

AST · строки 33–36

```
35 Возвращает FTargetDeviceId(this->TargetPlatformControls.PlatformName(), IpAddr)
```

<a id="sym-945081"></a>

## TSteamDeckDevice::GetOperatingSystemName

Source/Developer/DesktopPlatform/Public/SteamDeck/SteamDeckDevice.h, строка 38 · function

```
FString TSteamDeckDevice::GetOperatingSystemName()
```

AST · строки 38–41

```
40 Возвращает FString::Printf(TEXT("SteamOS (%s)"), *RuntimeOSName)
```

<a id="sym-945082"></a>

## TSteamDeckDevice::GetUserCredentials

Source/Developer/DesktopPlatform/Public/SteamDeck/SteamDeckDevice.h, строка 43 · function

```
bool TSteamDeckDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

AST · строки 43–49

```
45 Записывает в OutUserName значение UserName
46 Записывает в OutUserPassword значение Password
48 Возвращает true
```

<a id="sym-945083"></a>

## TSteamDeckDevice::DiscoverDevices

Source/Developer/DesktopPlatform/Public/SteamDeck/SteamDeckDevice.h, строка 51 · function

```
TArray<ITargetDevicePtr> TSteamDeckDevice::DiscoverDevices(const ITargetPlatformControls & TargetPlatformControls,const TCHAR * RuntimeOSName)
```

AST · строки 51–99

```
53 Объявляет — TArray<FString> EngineIniSteamDeckDevices;
56 Вызывает GConfig->GetArray(TEXT("SteamDeck"), TEXT("SteamDeckDevice"), EngineIniSteamDeckDevices, GEngineIni)
58 Объявляет — TArray<ITargetDevicePtr> SteamDevices;
59 Перебор — for (const FString& Device : EngineIniSteamDeckDevices)
61   Объявляет — FString IpAddr;
62   Объявляет — FString Name;
63   Объявляет — FString ConfigUserName;
64   Объявляет — FString ConfigPassword;
68   Объявляет — static const FString DefaultUserName = TEXT("deck");
70   Если (!FParse::Value(*Device, TEXT("IpAddr="), IpAddr))
72     Вызывает UE_LOGF(LogHAL, Error, "You must specify the 'IpAddr' field to connect to a SteamDeck!")
73     Переходит к следующей итерации — continue;
77   Если (!FParse::Value(*Device, TEXT("Name="), Name))
79     Объявляет — static const FString DefaultNamePrefix = "[SteamDeck] ";
80     Записывает в Name значение DefaultNamePrefix + IpAddr
84   Если (!FParse::Value(*Device, TEXT("UserName="), ConfigUserName))
86     Записывает в ConfigUserName значение DefaultUserName
90   Если (!FParse::Value(*Device, TEXT("Password="), ConfigPassword))
92     Записывает в ConfigPassword значение FString()
95   Вызывает SteamDevices.Add(MakeShareable(new TSteamDeckDevice<ParentDeviceClass>(IpAddr, Name, ConfigUserName, ConfigPassword, TargetPlatformControls, RuntimeOSName)))
98 Возвращает SteamDevices
```

<a id="sym-945084"></a>

## FTargetReceipt::Read

Source/Developer/DesktopPlatform/Public/TargetReceipt.h, строка 118 · prototype

```
UE_API bool FTargetReceipt::Read(const FString & FileName,bool bExpandVariables=true)
```

[Разбор связанной реализации](symbols-0945.md#sym-944843)

Комментарий исходника

```
Read a target receipt from disk

@param FileName The file to read from
@param bExpandVariables Whether variables should be expanded in paths or not
@return True if the file was read successfully
```

<a id="sym-945085"></a>

## FTargetReceipt::LaunchesCurrentExecutable

Source/Developer/DesktopPlatform/Public/TargetReceipt.h, строка 127 · prototype

```
UE_API bool FTargetReceipt::LaunchesCurrentExecutable(bool bCheckLaunchField=true,bool bCheckLaunchCmdField=true) const
```

[Разбор связанной реализации](symbols-0945.md#sym-944844)

Комментарий исходника

```
Compares the running executable's path to the `Launch` and/or `LaunchCmd` paths.

@param bCheckLaunchField Return true if the current executable is the one referred to by the `Launch` field.
@param bCheckLaunchCmdField Return true if the current executable is the one referred to by the `LaunchCmd` field.
@return True if either specified check matches; otherwise, false.
```

<a id="sym-945086"></a>

## FTargetReceipt::GetDefaultPath

Source/Developer/DesktopPlatform/Public/TargetReceipt.h, строка 139 · prototype

```
UE_API FString FTargetReceipt::GetDefaultPath(const TCHAR * BaseDir,const TCHAR * TargetName,const TCHAR * Platform,EBuildConfiguration Configuration,const TCHAR * BuildArchitecture)
```

[Разбор связанной реализации](symbols-0945.md#sym-944845)

Комментарий исходника

```
Gets the default path for a target receipt

@param BaseDir Base directory for the target being built; either the project directory or engine directory.
@param TargetName The target being built
@param Platform The target platform
@param Configuration The target configuration
@param BuildArchitecture The architecture being built
@return Path to the receipt for this target
```

<a id="sym-945087"></a>

## FTargetReceipt::ExpandVariables

Source/Developer/DesktopPlatform/Public/TargetReceipt.h, строка 147 · prototype

```
void FTargetReceipt::ExpandVariables(FString & Path)
```

[Разбор связанной реализации](symbols-0945.md#sym-944846)

Комментарий исходника

```
Expands the $(EngineDir) and $(ProjectDir) variables within a string

@param Path Path to expand variables within
```

<a id="sym-945088"></a>

## CreateBuildWorkerFromTargetReceipt

Source/Developer/DesktopPlatform/Public/TargetReceiptBuildWorker.h, строка 40 · prototype

```
UE_API TOptional<UE::DerivedData::FBuildWorker> CreateBuildWorkerFromTargetReceipt(FStringView TargetReceiptPath,UE::DerivedData::IBuildWorkerRegistry & Registry,const FTargetReceiptBuildWorkerParams & Params={})
```

[Разбор связанной реализации](symbols-0945.md#sym-944859)

Комментарий исходника

```
Creates a build worker package from the target receipt.

@param TargetReceiptPath   Path to load the target receipt from.
@param Registry   Registry provided to avoid DesktopPlatform requiring a link dependency on DerivedDataCache.
@param Params   Optional parameters to configure build worker package creation.
@return A build worker for a package saved to the path, or unset on error.
```

<a id="sym-945089"></a>

## FTargetReceiptBuildWorker::FTargetReceiptBuildWorker

Source/Developer/DesktopPlatform/Public/TargetReceiptBuildWorker.h, строка 52 · prototype

```
UE_API FTargetReceiptBuildWorker::FTargetReceiptBuildWorker(FStringView TargetReceiptFilePath)
```

[Разбор связанной реализации](symbols-0945.md#sym-944866)

<a id="sym-945090"></a>

## FTargetReceiptBuildWorker::~FTargetReceiptBuildWorker

Source/Developer/DesktopPlatform/Public/TargetReceiptBuildWorker.h, строка 53 · prototype

```
UE_API FTargetReceiptBuildWorker::~FTargetReceiptBuildWorker()
```

[Разбор связанной реализации](symbols-0945.md#sym-944867)

<a id="sym-945091"></a>

## FTargetReceiptBuildWorker::FTargetReceiptBuildWorker

Source/Developer/DesktopPlatform/Public/TargetReceiptBuildWorker.h, строка 55 · prototype

```
FTargetReceiptBuildWorker::FTargetReceiptBuildWorker(const FTargetReceiptBuildWorker &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945092"></a>

## FTargetReceiptBuildWorker::operator =

Source/Developer/DesktopPlatform/Public/TargetReceiptBuildWorker.h, строка 56 · prototype

```
FTargetReceiptBuildWorker & FTargetReceiptBuildWorker::operator =(const FTargetReceiptBuildWorker &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945093"></a>

## FDesktopWidgetsModule::StartupModule

Source/Developer/DesktopWidgets/Private/DesktopWidgetsModule.cpp, строка 21 · function

```
void FDesktopWidgetsModule::StartupModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-945094"></a>

## FDesktopWidgetsModule::ShutdownModule

Source/Developer/DesktopWidgets/Private/DesktopWidgetsModule.cpp, строка 22 · function

```
void FDesktopWidgetsModule::ShutdownModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-945095"></a>

## IMPLEMENT_MODULE

Source/Developer/DesktopWidgets/Private/DesktopWidgetsModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FDesktopWidgetsModule,DesktopWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-945096"></a>

## SDirectoryPicker::Construct

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 12 · function

```
void SDirectoryPicker::Construct(const FArguments & InArgs)
```

AST · строки 12–49

```
14 Записывает в OnDirectoryChanged значение InArgs._OnDirectoryChanged
16 Записывает в Directory значение InArgs._Directory
17 Записывает в File значение InArgs._File
18 Записывает в Message значение InArgs._Message
20 Объявляет — TSharedPtr<SButton> OpenButton;
21 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(EditableTextBox, SEditableTextBox) .Text(this, &SDirectoryPicker::GetFilePathText) .OnTextChanged(this, &SDirectoryPicker::OnDirectoryTextChanged) .OnTextCommitted(this, &SDirectoryPicker::OnDirectoryTextCommited) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(OpenButton, SButton) .ToolTipText(Message) .OnClicked(this, &SDirectoryPicker::BrowseForDirectory) [ SNew(STextBlock) .Text(FText::FromString(TEXT("..."))) ] ] ]
48 Вызывает OpenButton->SetEnabled(InArgs._IsEnabled)
```

<a id="sym-945097"></a>

## SDirectoryPicker::OnDirectoryTextChanged

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 51 · function

```
void SDirectoryPicker::OnDirectoryTextChanged(const FText & InDirectoryPath)
```

AST · строки 51–54

```
53 Записывает в Directory значение InDirectoryPath.ToString()
```

<a id="sym-945098"></a>

## SDirectoryPicker::OnDirectoryTextCommited

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 56 · function

```
void SDirectoryPicker::OnDirectoryTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 56–61

```
58 Записывает в Directory значение InText.ToString()
60 Вызывает OnDirectoryChanged.ExecuteIfBound(Directory)
```

<a id="sym-945099"></a>

## SDirectoryPicker::GetFilePath

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 63 · function

```
FString SDirectoryPicker::GetFilePath() const
```

Возвращает результат FPaths::Combine с аргументами *Directory, *File. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FPaths::Combine(*Directory, *File)
```

<a id="sym-945100"></a>

## SDirectoryPicker::GetFilePathText

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 68 · function

```
FText SDirectoryPicker::GetFilePathText() const
```

AST · строки 68–71

```
70 Возвращает FText::FromString(GetFilePath())
```

<a id="sym-945101"></a>

## SDirectoryPicker::OpenPlatformDirectoryPicker

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 73 · function

```
bool SDirectoryPicker::OpenPlatformDirectoryPicker(FString & OutDirectory,const FString & DefaultPath)
```

AST · строки 73–96

```
75 Объявляет — bool bFolderSelected = false;
76 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
77 Если ( DesktopPlatform )
79   Объявляет — void* TopWindowHandle = FSlateApplication::Get().GetActiveTopLevelWindow().IsValid() ? FSlateApplication::Get().GetActiveTopLevelWindow()->GetNativeWindow()->GetOSWindowHandle() : nullptr;
81   Объявляет — FString FolderName;
82   Записывает в bFolderSelected значение DesktopPlatform->OpenDirectoryDialog( TopWindowHandle, Message.ToString(), DefaultPath, FolderName )
89   Если ( bFolderSelected )
91     Записывает в OutDirectory значение FolderName
95 Возвращает bFolderSelected
```

<a id="sym-945102"></a>

## SDirectoryPicker::BrowseForDirectory

Source/Developer/DesktopWidgets/Private/Widgets/Input/SDirectoryPicker.cpp, строка 98 · function

```
FReply SDirectoryPicker::BrowseForDirectory()
```

AST · строки 98–106

```
100 Если ( OpenPlatformDirectoryPicker(Directory, Directory) )
102   Вызывает OnDirectoryChanged.ExecuteIfBound(Directory)
105 Возвращает FReply::Handled()
```

<a id="sym-945103"></a>

## SFilePathPicker::Construct

Source/Developer/DesktopWidgets/Private/Widgets/Input/SFilePathPicker.cpp, строка 18 · function

```
void SFilePathPicker::Construct(const FArguments & InArgs)
```

AST · строки 18–66

```
20 Записывает в BrowseDirectory значение InArgs._BrowseDirectory
21 Записывает в BrowseTitle значение InArgs._BrowseTitle
22 Записывает в FilePath значение InArgs._FilePath
23 Записывает в FileTypeFilter значение InArgs._FileTypeFilter
24 Записывает в OnPathPicked значение InArgs._OnPathPicked
25 Записывает в DialogReturnsFullPath значение InArgs._DialogReturnsFullPath
27 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ // file path text box SAssignNew(TextBox, SEditableTextBox) .Text(this, &SFilePathPicker::HandleTextBoxText) .Font(InArgs._Font) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .OnTextCommitted(this, &SFilePathPicker::HandleTextBoxTextCommitted) .SelectAllTextOnCommit(false) .IsReadOnly(InArgs._IsReadOnly) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ // browse button SNew(SButton) .ButtonStyle(InArgs._BrowseButtonStyle) .ToolTipText(InArgs._BrowseButtonToolTip) .OnClicked(this, &SFilePathPicker::HandleBrowseButtonClicked) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(InArgs._BrowseButtonImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-945104"></a>

## SFilePathPicker::SimulateTextInput

Source/Developer/DesktopWidgets/Private/Widgets/Input/SFilePathPicker.cpp, строка 68 · function

```
void SFilePathPicker::SimulateTextInput(const FText & NewText)
```

Передаёт управление HandleTextBoxTextCommitted с аргументами NewText, ETextCommit::Default. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает HandleTextBoxTextCommitted(NewText, ETextCommit::Default)
```

<a id="sym-945105"></a>

## SFilePathPicker::HandleBrowseButtonClicked

Source/Developer/DesktopWidgets/Private/Widgets/Input/SFilePathPicker.cpp, строка 76 · function

```
FReply SFilePathPicker::HandleBrowseButtonClicked()
```

AST · строки 76–110

```
78 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
80 Если (DesktopPlatform == nullptr)
82   Возвращает FReply::Handled()
85 Объявляет — const FString DefaultPath = BrowseDirectory.IsSet() ? BrowseDirectory.Get() : FPaths::GetPath(FilePath.Get());
90 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
91 Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
95 Объявляет — TArray<FString> OutFiles;
97 Если (DesktopPlatform->OpenFileDialog(ParentWindowHandle, BrowseTitle.Get().ToString(), DefaultPath, TEXT(""), FileTypeFilter.Get(), EFileDialogFlags::None, OutFiles))
99   Если (DialogReturnsFullPath.Get())
101     Вызывает OnPathPicked.ExecuteIfBound(FPaths::ConvertRelativePathToFull(OutFiles[0]))
103   Иначе
105     Вызывает OnPathPicked.ExecuteIfBound(OutFiles[0])
109 Возвращает FReply::Handled()
```

<a id="sym-945106"></a>

## SFilePathPicker::HandleTextBoxText

Source/Developer/DesktopWidgets/Private/Widgets/Input/SFilePathPicker.cpp, строка 113 · function

```
FText SFilePathPicker::HandleTextBoxText() const
```

AST · строки 113–116

```
115 Возвращает FText::FromString(FilePath.Get())
```

<a id="sym-945107"></a>

## SFilePathPicker::HandleTextBoxTextCommitted

Source/Developer/DesktopWidgets/Private/Widgets/Input/SFilePathPicker.cpp, строка 119 · function

```
void SFilePathPicker::HandleTextBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 119–122

```
121 Вызывает OnPathPicked.ExecuteIfBound(NewText.ToString())
```

<a id="sym-945108"></a>

## SDirectoryPicker::DECLARE_DELEGATE_OneParam

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 21 · prototype

```
SDirectoryPicker::DECLARE_DELEGATE_OneParam(FOnDirectoryChanged,const FString &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDirectoryChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-945109"></a>

## SDirectoryPicker::SLATE_BEGIN_ARGS

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 23 · function

```
SDirectoryPicker::SLATE_BEGIN_ARGS(SDirectoryPicker)
```

AST · строки 23–26

```
24 Инициализирует — : _IsEnabled(true)
26 Пустое тело функции.
```

<a id="sym-945110"></a>

## SDirectoryPicker::Construct

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 38 · prototype

```
UE_API void SDirectoryPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0946.md#sym-945096)

<a id="sym-945111"></a>

## SDirectoryPicker::GetFilePath

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 40 · prototype

```
UE_API FString SDirectoryPicker::GetFilePath() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945099)

<a id="sym-945112"></a>

## SDirectoryPicker::GetDirectory

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 42 · function

```
FString SDirectoryPicker::GetDirectory() const
```

AST · строки 42–42

```
42 Возвращает Directory
```

<a id="sym-945113"></a>

## SDirectoryPicker::DECLARE_DELEGATE_OneParam

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 49 · prototype

```
SDirectoryPicker::DECLARE_DELEGATE_OneParam(FOnDirectoryPicked,const FString &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDirectoryPicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-945114"></a>

## SDirectoryPicker::OnDirectoryTextChanged

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 52 · prototype

```
UE_API void SDirectoryPicker::OnDirectoryTextChanged(const FText & InDirectoryPath)
```

[Разбор связанной реализации](symbols-0946.md#sym-945097)

<a id="sym-945115"></a>

## SDirectoryPicker::OnDirectoryTextCommited

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 53 · prototype

```
UE_API void SDirectoryPicker::OnDirectoryTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0946.md#sym-945098)

<a id="sym-945116"></a>

## SDirectoryPicker::GetFilePathText

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 55 · prototype

```
UE_API FText SDirectoryPicker::GetFilePathText() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945100)

<a id="sym-945117"></a>

## SDirectoryPicker::OpenPlatformDirectoryPicker

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 57 · prototype

```
UE_API bool SDirectoryPicker::OpenPlatformDirectoryPicker(FString & OutDirectory,const FString & DefaultPath)
```

[Разбор связанной реализации](symbols-0946.md#sym-945101)

<a id="sym-945118"></a>

## SDirectoryPicker::BrowseForDirectory

Source/Developer/DesktopWidgets/Public/Widgets/Input/SDirectoryPicker.h, строка 59 · prototype

```
UE_API FReply SDirectoryPicker::BrowseForDirectory()
```

[Разбор связанной реализации](symbols-0946.md#sym-945102)

<a id="sym-945119"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPathPicked,const FString &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPathPicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-945120"></a>

## SFilePathPicker::SLATE_BEGIN_ARGS

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 35 · function

```
SFilePathPicker::SLATE_BEGIN_ARGS(SFilePathPicker)
```

AST · строки 35–41

```
36 Инициализирует — : _BrowseButtonToolTip(NSLOCTEXT("SFilePathPicker", "BrowseButtonToolTip", "Choose a file from this computer")) , _FileTypeFilter(TEXT("All files (*.*)|*.*")) , _Font() , _IsReadOnly(false) , _DialogReturnsFullPath(false)
41 Пустое тело функции.
```

<a id="sym-945121"></a>

## SFilePathPicker::SLATE_ATTRIBUTE

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 44 · prototype

```
SFilePathPicker::SLATE_ATTRIBUTE(const FSlateBrush *,BrowseButtonImage)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Browse button image resource.
```

<a id="sym-945122"></a>

## SFilePathPicker::SimulateTextInput

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 86 · prototype

```
UE_API void SFilePathPicker::SimulateTextInput(const FText & NewText)
```

[Разбор связанной реализации](symbols-0946.md#sym-945104)

Комментарий исходника

```
Method which simulates the text input in the path text box.
```

<a id="sym-945123"></a>

## SFilePathPicker::HandleBrowseButtonClicked

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 91 · prototype

```
UE_API FReply SFilePathPicker::HandleBrowseButtonClicked()
```

[Разбор связанной реализации](symbols-0946.md#sym-945105)

Комментарий исходника

```
Callback for clicking the browse button.
```

<a id="sym-945124"></a>

## SFilePathPicker::HandleTextBoxText

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 94 · prototype

```
UE_API FText SFilePathPicker::HandleTextBoxText() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945106)

Комментарий исходника

```
Callback for getting the text in the path text box.
```

<a id="sym-945125"></a>

## SFilePathPicker::HandleTextBoxTextCommitted

Source/Developer/DesktopWidgets/Public/Widgets/Input/SFilePathPicker.h, строка 97 · prototype

```
UE_API void SFilePathPicker::HandleTextBoxTextCommitted(const FText & NewText,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0946.md#sym-945107)

Комментарий исходника

```
Callback for committing the text in the path text box.
```

<a id="sym-945126"></a>

## UE::Http::Private::THttpDestroyer::operator ()

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 32 · function

```
void UE::Http::Private::THttpDestroyer::operator ()(void * Object) const
```

AST · строки 32–38

```
34 Если (Object)
36   Вызывает ((T*)Object)->Destroy()
```

<a id="sym-945127"></a>

## UE::LexToString

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 58 · prototype

```
FAnsiStringView UE::LexToString(EHttpMethod Method)
```

[Разбор связанной реализации](symbols-0946.md#sym-945344)

<a id="sym-945128"></a>

## UE::TryLexFromString

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 59 · prototype

```
bool UE::TryLexFromString(EHttpMethod & OutMethod,FAnsiStringView View)
```

[Разбор связанной реализации](symbols-0946.md#sym-945345)

<a id="sym-945129"></a>

## UE::LexToString

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 75 · prototype

```
FAnsiStringView UE::LexToString(EHttpMediaType MediaType)
```

[Разбор связанной реализации](symbols-0946.md#sym-945346)

<a id="sym-945130"></a>

## UE::TryLexFromString

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 76 · prototype

```
bool UE::TryLexFromString(EHttpMediaType & OutMediaType,FAnsiStringView View)
```

[Разбор связанной реализации](symbols-0946.md#sym-945347)

<a id="sym-945131"></a>

## UE::LexToString

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 122 · prototype

```
FAnsiStringView UE::LexToString(EHttpErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-0946.md#sym-945348)

<a id="sym-945132"></a>

## UE::TryLexFromString

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 123 · prototype

```
bool UE::TryLexFromString(EHttpErrorCode & OutErrorCode,FAnsiStringView View)
```

[Разбор связанной реализации](symbols-0946.md#sym-945349)

<a id="sym-945133"></a>

## UE::IHttpManager::Get

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 128 · prototype

```
IHttpManager & UE::IHttpManager::Get()
```

[Разбор связанной реализации](symbols-0946.md#sym-945343)

<a id="sym-945134"></a>

## UE::IHttpManager::CreateConnectionPool

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 130 · prototype

```
THttpUniquePtr<IHttpConnectionPool> UE::IHttpManager::CreateConnectionPool(const FHttpConnectionPoolParams & Params)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945135"></a>

## UE::IHttpConnectionPool::CreateClient

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 136 · prototype

```
THttpUniquePtr<IHttpClient> UE::IHttpConnectionPool::CreateClient(const FHttpClientParams & Params)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945136"></a>

## UE::IHttpConnectionPool::~IHttpConnectionPool

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 140 · prototype

```
UE::IHttpConnectionPool::~IHttpConnectionPool()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945137"></a>

## UE::IHttpConnectionPool::Destroy

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 141 · prototype

```
void UE::IHttpConnectionPool::Destroy()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945138"></a>

## UE::IHttpClient::TryCreateRequest

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 169 · prototype

```
THttpUniquePtr<IHttpRequest> UE::IHttpClient::TryCreateRequest(const FHttpRequestParams & Params)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945139"></a>

## UE::IHttpClient::~IHttpClient

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 173 · prototype

```
UE::IHttpClient::~IHttpClient()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945140"></a>

## UE::IHttpClient::Destroy

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 174 · prototype

```
void UE::IHttpClient::Destroy()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945141"></a>

## UE::FHttpClientParams::FHttpClientParams

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 222 · function

```
UE::FHttpClientParams::FHttpClientParams()
```

AST · строки 222–230

```
223 Инициализирует — : bFollowRedirects(false) , bFollow301Post(false) , bFollow302Post(false) , bFollow303Post(false) , bBypassProxy(false) , bVerbose(false)
229 Пустое тело функции.
```

<a id="sym-945142"></a>

## UE::IHttpRequest::Reset

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 241 · prototype

```
void UE::IHttpRequest::Reset()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945143"></a>

## UE::IHttpRequest::SetUri

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 244 · prototype

```
void UE::IHttpRequest::SetUri(FAnsiStringView Uri)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945144"></a>

## UE::IHttpRequest::SetUnixSocketPath

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 247 · prototype

```
void UE::IHttpRequest::SetUnixSocketPath(FAnsiStringView SocketPath)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945145"></a>

## UE::IHttpRequest::SetMethod

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 250 · prototype

```
void UE::IHttpRequest::SetMethod(EHttpMethod Method)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945146"></a>

## UE::IHttpRequest::SetBody

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 257 · prototype

```
void UE::IHttpRequest::SetBody(const FCompositeBuffer & Body)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945147"></a>

## UE::IHttpRequest::SetContentType

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 260 · prototype

```
void UE::IHttpRequest::SetContentType(EHttpMediaType Type,FAnsiStringView Param={})
```

[Разбор связанной реализации](symbols-0946.md#sym-945351)

Комментарий исходника

```
Set the Content-Type header with a known media type. Use AddHeader() for other types.
```

<a id="sym-945148"></a>

## UE::IHttpRequest::AddAcceptType

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 263 · prototype

```
void UE::IHttpRequest::AddAcceptType(EHttpMediaType Type,float Weight=1.0)
```

[Разбор связанной реализации](symbols-0946.md#sym-945352)

Комментарий исходника

```
Add an Accept header with a known media type. Use AddHeader() for other types.
```

<a id="sym-945149"></a>

## UE::IHttpRequest::AddHeader

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 266 · prototype

```
void UE::IHttpRequest::AddHeader(FAnsiStringView Name,FAnsiStringView Value)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945150"></a>

## UE::IHttpRequest::Send

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 276 · prototype

```
void UE::IHttpRequest::Send(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945151"></a>

## UE::IHttpRequest::SendAsync

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 288 · prototype

```
void UE::IHttpRequest::SendAsync(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945152"></a>

## UE::IHttpRequest::~IHttpRequest

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 292 · prototype

```
UE::IHttpRequest::~IHttpRequest()
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945153"></a>

## UE::IHttpRequest::Destroy

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 293 · prototype

```
void UE::IHttpRequest::Destroy()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945154"></a>

## UE::IHttpResponseMonitor::Cancel

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 306 · prototype

```
void UE::IHttpResponseMonitor::Cancel()
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945155"></a>

## UE::IHttpResponseMonitor::Wait

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 309 · prototype

```
void UE::IHttpResponseMonitor::Wait() const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945156"></a>

## UE::IHttpResponseMonitor::Poll

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 312 · prototype

```
bool UE::IHttpResponseMonitor::Poll() const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945157"></a>

## UE::IHttpResponseMonitor::AddRef

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 314 · prototype

```
void UE::IHttpResponseMonitor::AddRef() const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945158"></a>

## UE::IHttpResponseMonitor::Release

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 315 · prototype

```
void UE::IHttpResponseMonitor::Release() const
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945159"></a>

## UE::IHttpResponse::GetMonitor

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 322 · prototype

```
TRefCountPtr<IHttpResponseMonitor> UE::IHttpResponse::GetMonitor()
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945160"></a>

## UE::IHttpResponse::Cancel

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 325 · prototype

```
void UE::IHttpResponse::Cancel()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945161"></a>

## UE::IHttpResponse::Wait

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 328 · prototype

```
void UE::IHttpResponse::Wait() const
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945162"></a>

## UE::IHttpResponse::Poll

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 331 · prototype

```
bool UE::IHttpResponse::Poll() const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945163"></a>

## UE::IHttpResponse::GetUri

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 334 · prototype

```
FAnsiStringView UE::IHttpResponse::GetUri() const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945164"></a>

## UE::IHttpResponse::GetMethod

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 337 · prototype

```
EHttpMethod UE::IHttpResponse::GetMethod() const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945165"></a>

## UE::IHttpResponse::GetStatusCode

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 345 · prototype

```
int32 UE::IHttpResponse::GetStatusCode() const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945166"></a>

## UE::IHttpResponse::GetErrorCode

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 348 · prototype

```
EHttpErrorCode UE::IHttpResponse::GetErrorCode() const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945167"></a>

## UE::IHttpResponse::GetError

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 351 · prototype

```
FAnsiStringView UE::IHttpResponse::GetError() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945168"></a>

## UE::IHttpResponse::GetStats

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 354 · prototype

```
const FHttpResponseStats & UE::IHttpResponse::GetStats() const
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945169"></a>

## UE::IHttpResponse::GetAllHeaders

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 357 · prototype

```
TConstArrayView<FAnsiStringView> UE::IHttpResponse::GetAllHeaders() const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945170"></a>

## UE::IHttpResponse::GetHeader

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 360 · prototype

```
FAnsiStringView UE::IHttpResponse::GetHeader(FAnsiStringView Name) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945353)

Комментарий исходника

```
Returns the value of the first header matching the name, or empty if there was no matching header.
```

<a id="sym-945171"></a>

## UE::IHttpResponse::GetHeaders

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 367 · prototype

```
int32 UE::IHttpResponse::GetHeaders(FAnsiStringView Name,TArrayView<FAnsiStringView> OutValues) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945354)

Комментарий исходника

```
Fills the array of header values and returns the total number of headers matching the name.

The return value can be greater than the array size if there are more matching headers than the array can hold.
```

<a id="sym-945172"></a>

## UE::IHttpResponse::GetContentType

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 370 · prototype

```
EHttpMediaType UE::IHttpResponse::GetContentType() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945355)

Комментарий исходника

```
Returns the content type of the response, or Any if there was no matching header.
```

<a id="sym-945173"></a>

## UE::IHttpResponse::GetContentLength

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 373 · prototype

```
uint64 UE::IHttpResponse::GetContentLength() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945356)

Комментарий исходника

```
Returns the content length of the response, or MAX_uint64 if there was no matching header.
```

<a id="sym-945174"></a>

## UE::IHttpResponse::~IHttpResponse

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 377 · prototype

```
UE::IHttpResponse::~IHttpResponse()
```

Явное объявление · строки 377–377

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945175"></a>

## UE::IHttpResponse::Destroy

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 380 · prototype

```
void UE::IHttpResponse::Destroy()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945176"></a>

## UE::operator <<

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 384 · prototype

```
FStringBuilderBase & UE::operator <<(FStringBuilderBase & Builder,const IHttpResponse & Response)
```

[Разбор связанной реализации](symbols-0946.md#sym-945357)

Комментарий исходника

```
Appends the URI, method, status code, and optional error from the response to the builder.
```

<a id="sym-945177"></a>

## UE::FHttpResponseStats::GetLatency

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 411 · function

```
double UE::FHttpResponseStats::GetLatency() const
```

Возвращает результат FMath::Max с аргументами 0.0f, StartTransferTime - PreTransferTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает FMath::Max(0.0f, StartTransferTime - PreTransferTime)
```

<a id="sym-945178"></a>

## UE::IHttpReceiver::~IHttpReceiver

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 426 · prototype

```
UE::IHttpReceiver::~IHttpReceiver()
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945179"></a>

## UE::IHttpReceiver::OnCreate

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 433 · function

```
IHttpReceiver * UE::IHttpReceiver::OnCreate(IHttpResponse & Response)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 433–433

```
433 Возвращает this
```

<a id="sym-945180"></a>

## UE::IHttpReceiver::OnHeaders

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 440 · function

```
IHttpReceiver * UE::IHttpReceiver::OnHeaders(IHttpResponse & Response)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 440–440

```
440 Возвращает this
```

<a id="sym-945181"></a>

## UE::IHttpReceiver::OnBody

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 450 · function

```
IHttpReceiver * UE::IHttpReceiver::OnBody(IHttpResponse & Response,FMemoryView & Data)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 450–450

```
450 Возвращает this
```

<a id="sym-945182"></a>

## UE::IHttpReceiver::OnComplete

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 461 · function

```
IHttpReceiver * UE::IHttpReceiver::OnComplete(IHttpResponse & Response)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 461–461

```
461 Возвращает this
```

<a id="sym-945183"></a>

## UE::FHttpByteArrayReceiver::FHttpByteArrayReceiver

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 469 · prototype

```
UE::FHttpByteArrayReceiver::FHttpByteArrayReceiver(TArray64<uint8> & OutArray,IHttpReceiver * Next=nullptr)
```

[Разбор связанной реализации](symbols-0946.md#sym-945358)

<a id="sym-945184"></a>

## UE::FHttpByteArrayReceiver::OnBody

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 471 · prototype

```
IHttpReceiver * UE::FHttpByteArrayReceiver::OnBody(IHttpResponse & Response,FMemoryView & Data)
```

[Разбор связанной реализации](symbols-0946.md#sym-945359)

<a id="sym-945185"></a>

## UE::FHttpByteArrayReceiver::OnComplete

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 472 · function

```
IHttpReceiver * UE::FHttpByteArrayReceiver::OnComplete(IHttpResponse & Response)
```

AST · строки 472–472

```
472 Возвращает Next
```

<a id="sym-945186"></a>

## UE::FHttpRequestQueue::FHttpRequestQueue

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 486 · prototype

```
UE::FHttpRequestQueue::FHttpRequestQueue()
```

Явное объявление · строки 486–486

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945187"></a>

## UE::FHttpRequestQueue::FHttpRequestQueue

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 488 · prototype

```
UE::FHttpRequestQueue::FHttpRequestQueue(IHttpConnectionPool & ConnectionPool,const FHttpClientParams & ClientParams)
```

[Разбор связанной реализации](symbols-0946.md#sym-945363)

<a id="sym-945188"></a>

## UE::FHttpRequestQueue::CreateRequest

Source/Developer/DevHttp/Internal/Http/HttpClient.h, строка 491 · prototype

```
THttpUniquePtr<IHttpRequest> UE::FHttpRequestQueue::CreateRequest(const FHttpRequestParams & Params)
```

[Разбор связанной реализации](symbols-0946.md#sym-945364)

Комментарий исходника

```
Blocks until a request can be created on the underlying client.
```

<a id="sym-945189"></a>

## UE::FHttpHostBuilder::AddFromString

Source/Developer/DevHttp/Internal/Http/HttpHostBuilder.h, строка 17 · prototype

```
void UE::FHttpHostBuilder::AddFromString(FAnsiStringView HostList)
```

[Разбор связанной реализации](symbols-0946.md#sym-945380)

Комментарий исходника

```
accept a semicolon seperated list of hosts to pick from
```

<a id="sym-945190"></a>

## UE::FHttpHostBuilder::AddFromString

Source/Developer/DevHttp/Internal/Http/HttpHostBuilder.h, строка 18 · prototype

```
void UE::FHttpHostBuilder::AddFromString(FStringView HostList)
```

[Разбор связанной реализации](symbols-0946.md#sym-945382)

<a id="sym-945191"></a>

## UE::FHttpHostBuilder::AddFromEndpoint

Source/Developer/DevHttp/Internal/Http/HttpHostBuilder.h, строка 21 · prototype

```
void UE::FHttpHostBuilder::AddFromEndpoint(FAnsiStringView HostUrl,FAnsiStringView AccessToken)
```

[Разбор связанной реализации](symbols-0946.md#sym-945378)

Комментарий исходника

```
a url that is expected to host a /status/peers endpoint with endpoints we should attempt to use
```

<a id="sym-945192"></a>

## UE::FHttpHostBuilder::GetHostCandidatesString

Source/Developer/DevHttp/Internal/Http/HttpHostBuilder.h, строка 24 · prototype

```
FString UE::FHttpHostBuilder::GetHostCandidatesString() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945379)

Комментарий исходника

```
produces a string of all the host candidates used for display purposes
```

<a id="sym-945193"></a>

## UE::FHttpHostBuilder::ResolveHost

Source/Developer/DevHttp/Internal/Http/HttpHostBuilder.h, строка 26 · prototype

```
bool UE::FHttpHostBuilder::ResolveHost(double WarningTimeoutSeconds,double TimeoutSeconds,FAnsiStringBuilderBase & OutHost,double & OutLatency)
```

[Разбор связанной реализации](symbols-0946.md#sym-945384)

<a id="sym-945194"></a>

## UE::FHttpHostBuilder::BenchmarkHostList

Source/Developer/DevHttp/Internal/Http/HttpHostBuilder.h, строка 28 · prototype

```
bool UE::FHttpHostBuilder::BenchmarkHostList(TConstArrayView<FString> HostCandidates,double WarningTimeoutSeconds,double TimeoutSeconds,FAnsiStringBuilderBase & OutHost,double & OutLatency)
```

[Разбор связанной реализации](symbols-0946.md#sym-945385)

<a id="sym-945195"></a>

## UE::CurlHttp::Private::TryIncrement

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 57 · function

```
bool UE::CurlHttp::Private::TryIncrement(std::atomic<T> & Value,const T Max)
```

AST · строки 57–70

```
59 Цикл — for (T Existing = Value.load(std::memory_order_relaxed);;)
61   Если (Existing >= Max)
63     Возвращает false
65   Если (Value.compare_exchange_weak(Existing, Existing + 1, std::memory_order_relaxed))
67     Возвращает true
```

<a id="sym-945196"></a>

## UE::CurlHttp::Private::AtomicFetchOr

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 73 · function

```
T UE::CurlHttp::Private::AtomicFetchOr(std::atomic<T> & Atomic,const T Value,std::memory_order MemoryOrder=std::memory_order_seq_cst)
```

AST · строки 73–82

```
75 Цикл — for (T Existing = Atomic.load(MemoryOrder);;)
77   Если (Atomic.compare_exchange_weak(Existing, Existing | Value, MemoryOrder))
79     Возвращает Existing
```

<a id="sym-945197"></a>

## UE::CurlHttp::Private::AtomicFetchOrIf

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 85 · function

```
bool UE::CurlHttp::Private::AtomicFetchOrIf(std::atomic<T> & Atomic,const T Value,PredicateType Predicate,std::memory_order MemoryOrder=std::memory_order_seq_cst)
```

AST · строки 85–102

```
91 Цикл — for (T Existing = Atomic.load(MemoryOrder);;)
93   Если (!Predicate(Existing))
95     Возвращает false
97   Если (Atomic.compare_exchange_weak(Existing, Existing | Value, MemoryOrder))
99     Возвращает true
```

<a id="sym-945198"></a>

## UE::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 118 · prototype

```
UE::DEFINE_LOG_CATEGORY_STATIC(LogHttp,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-945199"></a>

## UE::FCurlHttpHeaders::FCurlHttpHeaders

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 123 · prototype

```
UE::FCurlHttpHeaders::FCurlHttpHeaders()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945200"></a>

## UE::FCurlHttpHeaders::FCurlHttpHeaders

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 124 · prototype

```
UE::FCurlHttpHeaders::FCurlHttpHeaders(const FCurlHttpHeaders &)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945201"></a>

## UE::FCurlHttpHeaders::operator =

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 125 · prototype

```
FCurlHttpHeaders & UE::FCurlHttpHeaders::operator =(const FCurlHttpHeaders &)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945202"></a>

## UE::FCurlHttpHeaders::~FCurlHttpHeaders

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 127 · function

```
UE::FCurlHttpHeaders::~FCurlHttpHeaders()
```

Передаёт управление curl_slist_free_all с аргументами List. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает curl_slist_free_all(List)
```

<a id="sym-945203"></a>

## UE::FCurlHttpHeaders::Reset

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 132 · function

```
void UE::FCurlHttpHeaders::Reset()
```

AST · строки 132–136

```
134 Вызывает curl_slist_free_all(List)
135 Записывает в List значение nullptr
```

<a id="sym-945204"></a>

## UE::FCurlHttpHeaders::AddHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 138 · function

```
void UE::FCurlHttpHeaders::AddHeader(const ANSICHAR * Header)
```

AST · строки 138–141

```
140 Записывает в List значение curl_slist_append(List, Header)
```

<a id="sym-945205"></a>

## UE::FCurlHttpHeaders::GetList

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 143 · function

```
curl_slist * UE::FCurlHttpHeaders::GetList() const
```

AST · строки 143–143

```
143 Возвращает List
```

<a id="sym-945206"></a>

## UE::FCurlHttpManager::FCurlHttpManager

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 152 · prototype

```
UE::FCurlHttpManager::FCurlHttpManager()
```

[Разбор связанной реализации](symbols-0946.md#sym-945277)

<a id="sym-945207"></a>

## UE::FCurlHttpManager::CreateConnectionPool

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 154 · prototype

```
THttpUniquePtr<IHttpConnectionPool> UE::FCurlHttpManager::CreateConnectionPool(const FHttpConnectionPoolParams & Params)
```

[Разбор связанной реализации](symbols-0946.md#sym-945278)

<a id="sym-945208"></a>

## UE::FCurlHttpManager::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 156 · prototype

```
void UE::FCurlHttpManager::SetDefaultOptions(CURL * Curl,FCurlHttpHeaders & Headers)
```

[Разбор связанной реализации](symbols-0946.md#sym-945279)

<a id="sym-945209"></a>

## UE::FCurlHttpConnectionPool::FCurlHttpConnectionPool

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 167 · prototype

```
UE::FCurlHttpConnectionPool::FCurlHttpConnectionPool(FCurlHttpManager & Manager,const FHttpConnectionPoolParams & Params)
```

[Разбор связанной реализации](symbols-0946.md#sym-945280)

<a id="sym-945210"></a>

## UE::FCurlHttpConnectionPool::CreateClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 169 · prototype

```
THttpUniquePtr<IHttpClient> UE::FCurlHttpConnectionPool::CreateClient(const FHttpClientParams & Params)
```

[Разбор связанной реализации](symbols-0946.md#sym-945282)

<a id="sym-945211"></a>

## UE::FCurlHttpConnectionPool::DeleteClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 170 · prototype

```
void UE::FCurlHttpConnectionPool::DeleteClient(FCurlHttpClient * Client)
```

[Разбор связанной реализации](symbols-0946.md#sym-945283)

<a id="sym-945212"></a>

## UE::FCurlHttpConnectionPool::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 172 · prototype

```
void UE::FCurlHttpConnectionPool::SetDefaultOptions(CURL * Curl,FCurlHttpHeaders & Headers) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945284)

<a id="sym-945213"></a>

## UE::FCurlHttpConnectionPool::BeginAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 174 · prototype

```
bool UE::FCurlHttpConnectionPool::BeginAsyncRequest(FCurlHttpResponse * Response)
```

[Разбор связанной реализации](symbols-0946.md#sym-945285)

<a id="sym-945214"></a>

## UE::FCurlHttpConnectionPool::CancelAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 175 · prototype

```
void UE::FCurlHttpConnectionPool::CancelAsyncRequest(FCurlHttpResponse * Response)
```

[Разбор связанной реализации](symbols-0946.md#sym-945287)

<a id="sym-945215"></a>

## UE::FCurlHttpConnectionPool::Destroy

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 179 · function

```
void UE::FCurlHttpConnectionPool::Destroy()
```

AST · строки 179–179

```
179 Операция — delete this
```

<a id="sym-945216"></a>

## UE::FCurlHttpConnectionPool::ThreadLoop

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 181 · prototype

```
void UE::FCurlHttpConnectionPool::ThreadLoop()
```

[Разбор связанной реализации](symbols-0946.md#sym-945288)

<a id="sym-945217"></a>

## UE::FCurlHttpConnectionPool::CompleteRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 182 · prototype

```
void UE::FCurlHttpConnectionPool::CompleteRequest(CURL * Curl,CURLcode * OptionalReturnCode)
```

[Разбор связанной реализации](symbols-0946.md#sym-945290)

<a id="sym-945218"></a>

## UE::FCurlHttpConnectionPool::CurlLock

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 184 · prototype

```
void UE::FCurlHttpConnectionPool::CurlLock(CURL * Curl,curl_lock_data Data,curl_lock_access Access,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945291)

<a id="sym-945219"></a>

## UE::FCurlHttpConnectionPool::CurlUnlock

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 185 · prototype

```
void UE::FCurlHttpConnectionPool::CurlUnlock(CURL * Curl,curl_lock_data Data,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945292)

<a id="sym-945220"></a>

## UE::FCurlHttpConnectionPool::AssertShareCodeOk

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 187 · prototype

```
void UE::FCurlHttpConnectionPool::AssertShareCodeOk(CURLSHcode Code)
```

[Разбор связанной реализации](symbols-0946.md#sym-945293)

<a id="sym-945221"></a>

## UE::FCurlHttpConnectionPool::AssertMultiCodeOk

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 188 · prototype

```
void UE::FCurlHttpConnectionPool::AssertMultiCodeOk(CURLMcode Code)
```

[Разбор связанной реализации](symbols-0946.md#sym-945294)

<a id="sym-945222"></a>

## UE::FCurlHttpClient::FCurlHttpClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 220 · prototype

```
UE::FCurlHttpClient::FCurlHttpClient(FCurlHttpConnectionPool & ConnectionPool,const FHttpClientParams & Params)
```

[Разбор связанной реализации](symbols-0946.md#sym-945295)

<a id="sym-945223"></a>

## UE::FCurlHttpClient::TryCreateRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 222 · prototype

```
THttpUniquePtr<IHttpRequest> UE::FCurlHttpClient::TryCreateRequest(const FHttpRequestParams & Params)
```

[Разбор связанной реализации](symbols-0946.md#sym-945297)

<a id="sym-945224"></a>

## UE::FCurlHttpClient::DeleteRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 223 · prototype

```
void UE::FCurlHttpClient::DeleteRequest(FCurlHttpRequest * Request)
```

[Разбор связанной реализации](symbols-0946.md#sym-945298)

<a id="sym-945225"></a>

## UE::FCurlHttpClient::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 225 · prototype

```
void UE::FCurlHttpClient::SetDefaultOptions(CURL * Curl,FCurlHttpHeaders & Headers) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945299)

<a id="sym-945226"></a>

## UE::FCurlHttpClient::BeginAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 227 · prototype

```
bool UE::FCurlHttpClient::BeginAsyncRequest(FCurlHttpResponse * Response)
```

[Разбор связанной реализации](symbols-0946.md#sym-945302)

<a id="sym-945227"></a>

## UE::FCurlHttpClient::CancelAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 228 · prototype

```
void UE::FCurlHttpClient::CancelAsyncRequest(FCurlHttpResponse * Response)
```

[Разбор связанной реализации](symbols-0946.md#sym-945303)

<a id="sym-945228"></a>

## UE::FCurlHttpClient::Destroy

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 232 · function

```
void UE::FCurlHttpClient::Destroy()
```

AST · строки 232–232

```
232 Операция — delete this
```

<a id="sym-945229"></a>

## UE::FCurlHttpClient::ConvertVersion

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 234 · prototype

```
long UE::FCurlHttpClient::ConvertVersion(EHttpVersion Version)
```

[Разбор связанной реализации](symbols-0946.md#sym-945300)

<a id="sym-945230"></a>

## UE::FCurlHttpClient::ConvertTlsLevel

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 235 · prototype

```
long UE::FCurlHttpClient::ConvertTlsLevel(EHttpTlsLevel Level)
```

[Разбор связанной реализации](symbols-0946.md#sym-945301)

<a id="sym-945231"></a>

## UE::FCurlHttpRequest::FCurlHttpRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 247 · prototype

```
UE::FCurlHttpRequest::FCurlHttpRequest(FCurlHttpClient & Client)
```

[Разбор связанной реализации](symbols-0946.md#sym-945304)

<a id="sym-945232"></a>

## UE::FCurlHttpRequest::Reset

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 250 · prototype

```
void UE::FCurlHttpRequest::Reset()
```

[Разбор связанной реализации](symbols-0946.md#sym-945306)

<a id="sym-945233"></a>

## UE::FCurlHttpRequest::SetUri

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 251 · prototype

```
void UE::FCurlHttpRequest::SetUri(FAnsiStringView Uri)
```

[Разбор связанной реализации](symbols-0946.md#sym-945309)

<a id="sym-945234"></a>

## UE::FCurlHttpRequest::SetUnixSocketPath

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 252 · prototype

```
void UE::FCurlHttpRequest::SetUnixSocketPath(FAnsiStringView Uri)
```

[Разбор связанной реализации](symbols-0946.md#sym-945310)

<a id="sym-945235"></a>

## UE::FCurlHttpRequest::SetMethod

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 253 · prototype

```
void UE::FCurlHttpRequest::SetMethod(EHttpMethod Method)
```

[Разбор связанной реализации](symbols-0946.md#sym-945311)

<a id="sym-945236"></a>

## UE::FCurlHttpRequest::SetBody

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 254 · prototype

```
void UE::FCurlHttpRequest::SetBody(const FCompositeBuffer & Body)
```

[Разбор связанной реализации](symbols-0946.md#sym-945312)

<a id="sym-945237"></a>

## UE::FCurlHttpRequest::AddHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 255 · prototype

```
void UE::FCurlHttpRequest::AddHeader(FAnsiStringView Name,FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-0946.md#sym-945313)

<a id="sym-945238"></a>

## UE::FCurlHttpRequest::Send

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 257 · prototype

```
void UE::FCurlHttpRequest::Send(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

[Разбор связанной реализации](symbols-0946.md#sym-945314)

<a id="sym-945239"></a>

## UE::FCurlHttpRequest::SendAsync

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 258 · prototype

```
void UE::FCurlHttpRequest::SendAsync(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

[Разбор связанной реализации](symbols-0946.md#sym-945315)

<a id="sym-945240"></a>

## UE::FCurlHttpRequest::OnComplete

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 260 · prototype

```
void UE::FCurlHttpRequest::OnComplete(CURLcode Code)
```

[Разбор связанной реализации](symbols-0946.md#sym-945317)

<a id="sym-945241"></a>

## UE::FCurlHttpRequest::Destroy

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 263 · function

```
void UE::FCurlHttpRequest::Destroy()
```

Передаёт управление Client.DeleteRequest с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 263–263

```
263 Вызывает Client.DeleteRequest(this)
```

<a id="sym-945242"></a>

## UE::FCurlHttpRequest::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 265 · prototype

```
void UE::FCurlHttpRequest::SetDefaultOptions()
```

[Разбор связанной реализации](symbols-0946.md#sym-945307)

<a id="sym-945243"></a>

## UE::FCurlHttpRequest::CheckIdle

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 266 · prototype

```
void UE::FCurlHttpRequest::CheckIdle(const TCHAR * FunctionName)
```

[Разбор связанной реализации](symbols-0946.md#sym-945308)

<a id="sym-945244"></a>

## UE::FCurlHttpRequest::CreateResponse

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 268 · prototype

```
FCurlHttpResponse * UE::FCurlHttpRequest::CreateResponse(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

[Разбор связанной реализации](symbols-0946.md#sym-945316)

<a id="sym-945245"></a>

## UE::FCurlHttpRequest::CurlRead

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 270 · prototype

```
size_t UE::FCurlHttpRequest::CurlRead(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945318)

<a id="sym-945246"></a>

## UE::FCurlHttpRequest::CurlSeek

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 271 · prototype

```
size_t UE::FCurlHttpRequest::CurlSeek(void * Param,curl_off_t Offset,int Origin)
```

[Разбор связанной реализации](symbols-0946.md#sym-945319)

<a id="sym-945247"></a>

## UE::FCurlHttpRequest::CurlSslContext

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 273 · prototype

```
CURLcode UE::FCurlHttpRequest::CurlSslContext(CURL * Curl,void * Context,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945320)

<a id="sym-945248"></a>

## UE::FCurlHttpRequest::SslCertVerify

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 274 · prototype

```
int UE::FCurlHttpRequest::SslCertVerify(int PreverifyOk,X509_STORE_CTX * Context)
```

[Разбор связанной реализации](symbols-0946.md#sym-945321)

<a id="sym-945249"></a>

## UE::ENUM_CLASS_FLAGS

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 295 · prototype

```
UE::ENUM_CLASS_FLAGS(ECurlHttpResponseState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-945250"></a>

## UE::FCurlHttpResponse::FCurlHttpResponse

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 300 · prototype

```
UE::FCurlHttpResponse::FCurlHttpResponse(CURL * Curl,EHttpMethod Method,FAnsiStringView Uri,IHttpReceiver * Receiver)
```

[Разбор связанной реализации](symbols-0946.md#sym-945323)

<a id="sym-945251"></a>

## UE::FCurlHttpResponse::Create

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 302 · prototype

```
bool UE::FCurlHttpResponse::Create()
```

[Разбор связанной реализации](symbols-0946.md#sym-945324)

<a id="sym-945252"></a>

## UE::FCurlHttpResponse::GetCurl

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 304 · function

```
CURL * UE::FCurlHttpResponse::GetCurl()
```

AST · строки 304–304

```
304 Возвращает Curl
```

<a id="sym-945253"></a>

## UE::FCurlHttpResponse::SetClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 305 · function

```
void UE::FCurlHttpResponse::SetClient(FCurlHttpClient * InClient)
```

Выполняет присваивание Client из InClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–305

```
305 Записывает в Client значение InClient
```

<a id="sym-945254"></a>

## UE::FCurlHttpResponse::SetComplete

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 306 · prototype

```
void UE::FCurlHttpResponse::SetComplete(CURLcode Code)
```

[Разбор связанной реализации](symbols-0946.md#sym-945330)

<a id="sym-945255"></a>

## UE::FCurlHttpResponse::GetMonitor

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 308 · function

```
TRefCountPtr<IHttpResponseMonitor> UE::FCurlHttpResponse::GetMonitor()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 308–308

```
308 Возвращает this
```

<a id="sym-945256"></a>

## UE::FCurlHttpResponse::Cancel

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 310 · prototype

```
void UE::FCurlHttpResponse::Cancel()
```

[Разбор связанной реализации](symbols-0946.md#sym-945333)

<a id="sym-945257"></a>

## UE::FCurlHttpResponse::Wait

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 311 · function

```
void UE::FCurlHttpResponse::Wait() const
```

Передаёт управление CompleteEvent.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–311

```
311 Вызывает CompleteEvent.Wait()
```

<a id="sym-945258"></a>

## UE::FCurlHttpResponse::Poll

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 312 · function

```
bool UE::FCurlHttpResponse::Poll() const
```

AST · строки 312–312

```
312 Возвращает EnumHasAnyFlags(State.load(), ECurlHttpResponseState::Complete)
```

<a id="sym-945259"></a>

## UE::FCurlHttpResponse::IsCanceled

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 313 · function

```
bool UE::FCurlHttpResponse::IsCanceled() const
```

AST · строки 313–313

```
313 Возвращает EnumHasAnyFlags(State.load(std::memory_order_relaxed), ECurlHttpResponseState::Canceled)
```

<a id="sym-945260"></a>

## UE::FCurlHttpResponse::GetUri

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 315 · function

```
FAnsiStringView UE::FCurlHttpResponse::GetUri() const
```

AST · строки 315–315

```
315 Возвращает Uri
```

<a id="sym-945261"></a>

## UE::FCurlHttpResponse::GetMethod

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 316 · function

```
EHttpMethod UE::FCurlHttpResponse::GetMethod() const
```

AST · строки 316–316

```
316 Возвращает Method
```

<a id="sym-945262"></a>

## UE::FCurlHttpResponse::GetStatusCode

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 317 · prototype

```
int32 UE::FCurlHttpResponse::GetStatusCode() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945335)

<a id="sym-945263"></a>

## UE::FCurlHttpResponse::GetErrorCode

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 318 · function

```
EHttpErrorCode UE::FCurlHttpResponse::GetErrorCode() const
```

AST · строки 318–318

```
318 Возвращает ErrorCode
```

<a id="sym-945264"></a>

## UE::FCurlHttpResponse::GetError

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 319 · function

```
FAnsiStringView UE::FCurlHttpResponse::GetError() const
```

AST · строки 319–319

```
319 Возвращает Error
```

<a id="sym-945265"></a>

## UE::FCurlHttpResponse::GetStats

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 320 · prototype

```
const FHttpResponseStats & UE::FCurlHttpResponse::GetStats() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945336)

<a id="sym-945266"></a>

## UE::FCurlHttpResponse::GetAllHeaders

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 321 · function

```
TConstArrayView<FAnsiStringView> UE::FCurlHttpResponse::GetAllHeaders() const
```

AST · строки 321–321

```
321 Возвращает HeaderViews
```

<a id="sym-945267"></a>

## UE::FCurlHttpResponse::AddRef

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 323 · prototype

```
void UE::FCurlHttpResponse::AddRef() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945341)

<a id="sym-945268"></a>

## UE::FCurlHttpResponse::Release

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 324 · prototype

```
void UE::FCurlHttpResponse::Release() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945342)

<a id="sym-945269"></a>

## UE::FCurlHttpResponse::Destroy

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 328 · prototype

```
void UE::FCurlHttpResponse::Destroy()
```

[Разбор связанной реализации](symbols-0946.md#sym-945326)

<a id="sym-945270"></a>

## UE::FCurlHttpResponse::ConditionallySetResponseStatus

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 330 · prototype

```
void UE::FCurlHttpResponse::ConditionallySetResponseStatus()
```

[Разбор связанной реализации](symbols-0946.md#sym-945327)

<a id="sym-945271"></a>

## UE::FCurlHttpResponse::WriteHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 331 · prototype

```
bool UE::FCurlHttpResponse::WriteHeader(FAnsiStringView Header)
```

[Разбор связанной реализации](symbols-0946.md#sym-945328)

<a id="sym-945272"></a>

## UE::FCurlHttpResponse::WriteBody

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 332 · prototype

```
bool UE::FCurlHttpResponse::WriteBody(FMemoryView Body)
```

[Разбор связанной реализации](symbols-0946.md#sym-945329)

<a id="sym-945273"></a>

## UE::FCurlHttpResponse::CurlDebug

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 334 · prototype

```
size_t UE::FCurlHttpResponse::CurlDebug(CURL * Curl,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945337)

<a id="sym-945274"></a>

## UE::FCurlHttpResponse::CurlHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 335 · prototype

```
size_t UE::FCurlHttpResponse::CurlHeader(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945338)

<a id="sym-945275"></a>

## UE::FCurlHttpResponse::CurlWrite

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 336 · prototype

```
size_t UE::FCurlHttpResponse::CurlWrite(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * Param)
```

[Разбор связанной реализации](symbols-0946.md#sym-945339)

<a id="sym-945276"></a>

## UE::FCurlHttpResponse::ConvertErrorCode

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 338 · prototype

```
EHttpErrorCode UE::FCurlHttpResponse::ConvertErrorCode(CURLcode Code)
```

[Разбор связанной реализации](symbols-0946.md#sym-945340)

<a id="sym-945277"></a>

## UE::FCurlHttpManager::FCurlHttpManager

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 372 · function

```
UE::FCurlHttpManager::FCurlHttpManager()
```

AST · строки 372–397

```
375 Объявляет — TUtf8StringBuilder<256> UserAgentBuilder;
376 Объявляет — const FEngineVersion& Version = FEngineVersion::Current();
377 Операция — UserAgentBuilder << ANSITEXTVIEW("User-Agent: UnrealEngine/") << Version.GetMajor() << '.' << Version.GetMinor() << '.' << Version.GetPatch() << '-' << Version.GetChangelist() << ANSITEXTVIEW(" (") << FPlatformProperties::PlatformName() << ANSITEXTVIEW("; ") << LexToString(FApp::GetBuildConfiguration()) << ' ' << LexToString(FApp::GetBuildTargetType()) << ANSITEXTVIEW("; ") << FApp::GetBranchName() << ANSITEXTVIEW(") ") << FApp::GetName()
384 Если (IsRunningCommandlet())
386   Объявляет — FString CommandletName;
387   Вызывает FParse::Value(FCommandLine::Get(), TEXT("Run="), CommandletName)
388   Вызывает CommandletName.ToLowerInline()
389   Операция — UserAgentBuilder << '[' << CommandletName << ']'
392 Если (FApp::HasProjectName() && FApp::GetName() != FApp::GetProjectName())
394   Операция — UserAgentBuilder << ANSITEXTVIEW(" (") << FApp::GetProjectName() << ')'
396 Записывает в UserAgent значение UserAgentBuilder
```

<a id="sym-945278"></a>

## UE::FCurlHttpManager::CreateConnectionPool

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 399 · function

```
THttpUniquePtr<IHttpConnectionPool> UE::FCurlHttpManager::CreateConnectionPool(const FHttpConnectionPoolParams & Params)
```

AST · строки 399–402

```
401 Возвращает THttpUniquePtr<IHttpConnectionPool>(new FCurlHttpConnectionPool(*this, Params))
```

<a id="sym-945279"></a>

## UE::FCurlHttpManager::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 404 · function

```
void UE::FCurlHttpManager::SetDefaultOptions(CURL * Curl,FCurlHttpHeaders & Headers)
```

AST · строки 404–415

```
406 Вызывает curl_easy_setopt(Curl, CURLOPT_NOSIGNAL, 1L)
407 Вызывает curl_easy_setopt(Curl, CURLOPT_USERAGENT, *UserAgent)
409 Вызывает Headers.AddHeader(*WriteToAnsiString<64>(ANSITEXTVIEW("UE-IsBuildMachine: "), GIsBuildMachine))
410 Вызывает Headers.AddHeader(*WriteToAnsiString<64>(ANSITEXTVIEW("UE-Session: "), SessionId))
411 Вызывает Headers.AddHeader(*WriteToAnsiString<32>(ANSITEXTVIEW("UE-Request: "), RequestId.fetch_add(1, std::memory_order_relaxed)))
414 Вызывает Headers.AddHeader("Expect:")
```

<a id="sym-945280"></a>

## UE::FCurlHttpConnectionPool::FCurlHttpConnectionPool

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 419 · function

```
UE::FCurlHttpConnectionPool::FCurlHttpConnectionPool(FCurlHttpManager & InManager,const FHttpConnectionPoolParams & Params)
```

AST · строки 419–452

```
420 Инициализирует — : Manager(InManager) , CurlShare() , CurlMulti() , bThreadStarting(false) , bThreadStopping(!Params.bAllowAsync || !FPlatformProcess::SupportsMultithreading())
426 Объявляет — CURLcode InitResult = (CURLcode)UE::Curl::ConditionalInitialize(UE::Curl::InitializeData);
427 Если (InitResult != CURLE_OK)
429   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpConnectionPool could not initialize libcurl (result=%d).", (int32)InitResult)
432 Записывает в CurlShare значение curl_share_init()
433 Записывает в CurlMulti значение curl_multi_init()
434 Вызывает curl_share_setopt(CurlShare, CURLSHOPT_USERDATA, this)
435 Вызывает curl_share_setopt(CurlShare, CURLSHOPT_LOCKFUNC, CurlLock)
436 Вызывает curl_share_setopt(CurlShare, CURLSHOPT_UNLOCKFUNC, CurlUnlock)
437 Вызывает curl_share_setopt(CurlShare, CURLSHOPT_SHARE, CURL_LOCK_DATA_DNS)
438 Вызывает curl_share_setopt(CurlShare, CURLSHOPT_SHARE, CURL_LOCK_DATA_SSL_SESSION)
440 Вызывает checkf(!Params.MaxConnections || !Params.MinConnections || Params.MinConnections <= Params.MaxConnections, TEXT("MinConnections (%u) exceeds MaxConnections (%u)"), Params.MinConnections, Params.MaxConnections)
442 Объявляет — constexpr uint32 DefaultConnectionCount = 8;
443 Объявляет — const uint32 MaxConnections = Params.MaxConnections ? Params.MaxConnections : FMath::Max(Params.MinConnections, DefaultConnectionCount);
444 Объявляет — const uint32 MinConnections = Params.MinConnections ? Params.MinConnections : FMath::Min(Params.MaxConnections, DefaultConnectionCount);
445 Вызывает curl_multi_setopt(CurlMulti, CURLMOPT_MAXCONNECTS, MinConnections)
446 Вызывает curl_multi_setopt(CurlMulti, CURLMOPT_MAX_TOTAL_CONNECTIONS, MaxConnections)
447 Если (Params.MaxRequestsPerConnection)
449   Вызывает curl_multi_setopt(CurlMulti, CURLMOPT_MAX_CONCURRENT_STREAMS, (long)FMath::Min(Params.MaxRequestsPerConnection, (uint32)MAX_int32))
451 Вызывает curl_multi_setopt(CurlMulti, CURLMOPT_PIPELINING, CURLPIPE_MULTIPLEX)
```

<a id="sym-945281"></a>

## UE::FCurlHttpConnectionPool::~FCurlHttpConnectionPool

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 454 · function

```
UE::FCurlHttpConnectionPool::~FCurlHttpConnectionPool()
```

AST · строки 454–470

```
456 Вызывает checkf(ClientCount.load(std::memory_order_relaxed) == 0, TEXT("Connection pool has %u clients that were not deleted."), ClientCount.load())
459 Вызывает bThreadStopping.store(true, std::memory_order_relaxed)
460 Вызывает AssertMultiCodeOk(curl_multi_wakeup(CurlMulti))
461 Если (Thread.IsJoinable())
463   Вызывает Thread.Join()
466 Вызывает check(ThreadCommands.IsEmpty())
468 Вызывает AssertMultiCodeOk(curl_multi_cleanup(CurlMulti))
469 Вызывает AssertShareCodeOk(curl_share_cleanup(CurlShare))
```

<a id="sym-945282"></a>

## UE::FCurlHttpConnectionPool::CreateClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 472 · function

```
THttpUniquePtr<IHttpClient> UE::FCurlHttpConnectionPool::CreateClient(const FHttpClientParams & Params)
```

AST · строки 472–476

```
474 Вызывает ClientCount.fetch_add(1, std::memory_order_relaxed)
475 Возвращает THttpUniquePtr<IHttpClient>(new FCurlHttpClient(*this, Params))
```

<a id="sym-945283"></a>

## UE::FCurlHttpConnectionPool::DeleteClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 478 · function

```
void UE::FCurlHttpConnectionPool::DeleteClient(FCurlHttpClient * Client)
```

Передаёт управление ClientCount.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 478–481

```
480 Вызывает ClientCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-945284"></a>

## UE::FCurlHttpConnectionPool::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 483 · function

```
void UE::FCurlHttpConnectionPool::SetDefaultOptions(CURL * Curl,FCurlHttpHeaders & Headers) const
```

AST · строки 483–488

```
485 Вызывает Manager.SetDefaultOptions(Curl, Headers)
487 Вызывает curl_easy_setopt(Curl, CURLOPT_SHARE, CurlShare)
```

<a id="sym-945285"></a>

## UE::FCurlHttpConnectionPool::BeginAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 490 · function

```
bool UE::FCurlHttpConnectionPool::BeginAsyncRequest(FCurlHttpResponse * Response)
```

AST · строки 490–505

```
492 Если (bThreadStopping.load(std::memory_order_relaxed))
494   Возвращает false
496 Если (ThreadCommands.ProduceItem(FThreadCommand{Response, EThreadCommandType::Begin}) == EConsumeAllMpmcQueueResult::WasEmpty)
498   Вызывает AssertMultiCodeOk(curl_multi_wakeup(CurlMulti))
500 Если (!bThreadStarting.load(std::memory_order_relaxed) && !bThreadStarting.exchange(true, std::memory_order_relaxed))
502   Записывает в Thread значение FThread(TEXT("HttpConnectionPool"), [this] { ThreadLoop(); }, 128 * 1024)
504 Возвращает true
```

<a id="sym-945286"></a>

## UE::FCurlHttpConnectionPool::BeginAsyncRequest::__anon0f2561d80102

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 502 · function

```
UE::FCurlHttpConnectionPool::BeginAsyncRequest::__anon0f2561d80102
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — [this]
502 Вызывает ThreadLoop()
```

<a id="sym-945287"></a>

## UE::FCurlHttpConnectionPool::CancelAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 507 · function

```
void UE::FCurlHttpConnectionPool::CancelAsyncRequest(FCurlHttpResponse * Response)
```

AST · строки 507–513

```
509 Если (ThreadCommands.ProduceItem(FThreadCommand{Response, EThreadCommandType::Cancel}) == EConsumeAllMpmcQueueResult::WasEmpty)
511   Вызывает AssertMultiCodeOk(curl_multi_wakeup(CurlMulti))
```

<a id="sym-945288"></a>

## UE::FCurlHttpConnectionPool::ThreadLoop

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 515 · function

```
void UE::FCurlHttpConnectionPool::ThreadLoop()
```

AST · строки 515–549

```
517 Цикл с условием — while (!ThreadCommands.IsEmpty() || !bThreadStopping.load(std::memory_order_relaxed))
519   Вызывает ThreadCommands.ConsumeAllFifo([this](FThreadCommand Command) { if (CURL* Curl = Command.Response->GetCurl()) { switch (Command.Type) { case EThreadCommandType::Begin: AssertMultiCodeOk(curl_multi_add_handle(CurlMulti, Curl)); break; case EThreadCommandType::Cancel: CompleteRequest(Curl, nullptr); break; } } })
535   Объявляет — int ActiveRequests = 0;
536   Вызывает AssertMultiCodeOk(curl_multi_perform(CurlMulti, &ActiveRequests))
538   Цикл — for (int MessagesInQueue = 0; CURLMsg* Message = curl_multi_info_read(CurlMulti, &MessagesInQueue);)
540     Если (Message->msg == CURLMSG_DONE)
542       Вызывает CompleteRequest(Message->easy_handle, &Message->data.result)
546   Объявляет — constexpr int WaitTimeMs = 60'000;
547   Вызывает AssertMultiCodeOk(curl_multi_poll(CurlMulti, nullptr, 0, WaitTimeMs, nullptr))
```

<a id="sym-945289"></a>

## UE::FCurlHttpConnectionPool::ThreadLoop::__anon0f2561d80202

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 520 · function

```
UE::FCurlHttpConnectionPool::ThreadLoop::__anon0f2561d80202(FThreadCommand Command)
```

Лямбда AST · строки 520–533

```
519 Захват лямбды — [this]
521 Если (CURL* Curl = Command.Response->GetCurl())
523   Выбор ветви — switch (Command.Type)
525     Ветка EThreadCommandType::Begin
526       Вызывает AssertMultiCodeOk(curl_multi_add_handle(CurlMulti, Curl))
527       Выходит из ближайшего цикла или switch — break;
528     Ветка EThreadCommandType::Cancel
529       Вызывает CompleteRequest(Curl, nullptr)
530       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-945290"></a>

## UE::FCurlHttpConnectionPool::CompleteRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 551 · function

```
void UE::FCurlHttpConnectionPool::CompleteRequest(CURL * Curl,CURLcode * OptionalReturnCode)
```

AST · строки 551–557

```
553 Вызывает AssertMultiCodeOk(curl_multi_remove_handle(CurlMulti, Curl))
554 Объявляет — void* Request = nullptr;
555 Вызывает curl_easy_getinfo(Curl, CURLINFO_PRIVATE, &Request)
556 Вызывает ((FCurlHttpRequest*)Request)->OnComplete(OptionalReturnCode ? *OptionalReturnCode : CURLE_OK)
```

<a id="sym-945291"></a>

## UE::FCurlHttpConnectionPool::CurlLock

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 559 · function

```
void UE::FCurlHttpConnectionPool::CurlLock(CURL * Curl,curl_lock_data Data,curl_lock_access Access,void * Param)
```

AST · строки 559–571

```
561 Объявляет — FCurlHttpConnectionPool& ConnectionPool = *(FCurlHttpConnectionPool*)Param;
562 Если (Access == CURL_LOCK_ACCESS_SHARED)
564   Вызывает ConnectionPool.Locks[Data].ReadLock()
566 Иначе
568   Вызывает ConnectionPool.Locks[Data].WriteLock()
569   Записывает в ConnectionPool.WriteLocked[Data] значение true
```

<a id="sym-945292"></a>

## UE::FCurlHttpConnectionPool::CurlUnlock

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 573 · function

```
void UE::FCurlHttpConnectionPool::CurlUnlock(CURL * Curl,curl_lock_data Data,void * Param)
```

AST · строки 573–585

```
575 Объявляет — FCurlHttpConnectionPool& ConnectionPool = *(FCurlHttpConnectionPool*)Param;
576 Если (!ConnectionPool.WriteLocked[Data])
578   Вызывает ConnectionPool.Locks[Data].ReadUnlock()
580 Иначе
582   Записывает в ConnectionPool.WriteLocked[Data] значение false
583   Вызывает ConnectionPool.Locks[Data].WriteUnlock()
```

<a id="sym-945293"></a>

## UE::FCurlHttpConnectionPool::AssertShareCodeOk

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 587 · function

```
void UE::FCurlHttpConnectionPool::AssertShareCodeOk(const CURLSHcode Code)
```

AST · строки 587–590

```
589 Вызывает checkf(Code == CURLSHE_OK, TEXT("Error in curl_share operation: %hs"), curl_share_strerror(Code))
```

<a id="sym-945294"></a>

## UE::FCurlHttpConnectionPool::AssertMultiCodeOk

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 592 · function

```
void UE::FCurlHttpConnectionPool::AssertMultiCodeOk(const CURLMcode Code)
```

AST · строки 592–595

```
594 Вызывает checkf(Code == CURLM_OK, TEXT("Error in curl_multi operation: %hs"), curl_multi_strerror(Code))
```

<a id="sym-945295"></a>

## UE::FCurlHttpClient::FCurlHttpClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 599 · function

```
UE::FCurlHttpClient::FCurlHttpClient(FCurlHttpConnectionPool & InConnectionPool,const FHttpClientParams & InParams)
```

AST · строки 599–607

```
600 Инициализирует — : ConnectionPool(InConnectionPool) , Params(InParams)
603 Вызывает checkf(!Params.MaxRequests || !Params.MinRequests || Params.MinRequests <= Params.MaxRequests, TEXT("MinRequests (%u) exceeds MaxRequests (%u)"), Params.MinRequests, Params.MaxRequests)
605 Записывает в Params.MaxRequests значение Params.MaxRequests ? Params.MaxRequests : FMath::Max(Params.MinRequests, 256u)
606 Записывает в Params.MinRequests значение Params.MinRequests ? Params.MinRequests : FMath::Min(Params.MaxRequests, 16u)
```

<a id="sym-945296"></a>

## UE::FCurlHttpClient::~FCurlHttpClient

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 609 · function

```
UE::FCurlHttpClient::~FCurlHttpClient()
```

AST · строки 609–622

```
611 Цикл с условием — while (FCurlHttpRequest* Request = RequestPool.Pop())
613   Операция — delete Request
614   Вызывает RequestCount.fetch_sub(1, std::memory_order_relaxed)
615   Вызывает RequestPoolCount.fetch_sub(1, std::memory_order_relaxed)
618 Вызывает checkf(RequestCount.load(std::memory_order_relaxed) == 0, TEXT("Client has %u requests that were not destroyed by IHttpRequest::Destroy()."), RequestCount.load())
621 Вызывает ConnectionPool.DeleteClient(this)
```

<a id="sym-945297"></a>

## UE::FCurlHttpClient::TryCreateRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 624 · function

```
THttpUniquePtr<IHttpRequest> UE::FCurlHttpClient::TryCreateRequest(const FHttpRequestParams & RequestParams)
```

AST · строки 624–642

```
626 Если (IHttpRequest* Request = RequestPool.Pop())
628   Вызывает RequestPoolCount.fetch_sub(1, std::memory_order_relaxed)
629   Возвращает THttpUniquePtr<IHttpRequest>(Request)
632 Если (RequestParams.bIgnoreMaxRequests)
634   Вызывает RequestCount.fetch_add(1, std::memory_order_relaxed)
636 Иначе
636   Если (!CurlHttp::Private::TryIncrement(RequestCount, Params.MaxRequests))
638     Возвращает nullptr
641 Возвращает THttpUniquePtr<IHttpRequest>(new FCurlHttpRequest(*this))
```

<a id="sym-945298"></a>

## UE::FCurlHttpClient::DeleteRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 644 · function

```
void UE::FCurlHttpClient::DeleteRequest(FCurlHttpRequest * Request)
```

AST · строки 644–661

```
646 Если (CurlHttp::Private::TryIncrement(RequestPoolCount, Params.MinRequests))
648   Вызывает Request->Reset()
649   Вызывает RequestPool.Push(Request)
651 Иначе
653   Операция — delete Request
654   Вызывает RequestCount.fetch_sub(1, std::memory_order_relaxed)
657 Если (Params.OnDestroyRequest)
659   Вызывает Params.OnDestroyRequest()
```

<a id="sym-945299"></a>

## UE::FCurlHttpClient::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 663 · function

```
void UE::FCurlHttpClient::SetDefaultOptions(CURL * Curl,FCurlHttpHeaders & Headers) const
```

AST · строки 663–685

```
665 Вызывает ConnectionPool.SetDefaultOptions(Curl, Headers)
667 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTP_VERSION, ConvertVersion(Params.Version))
669 Вызывает curl_easy_setopt(Curl, CURLOPT_DNS_CACHE_TIMEOUT, (long)FMath::Min(Params.DnsCacheTimeout, (uint32)MAX_int32))
670 Вызывает curl_easy_setopt(Curl, CURLOPT_CONNECTTIMEOUT_MS, long(Params.ConnectTimeoutMs))
671 Вызывает curl_easy_setopt(Curl, CURLOPT_TIMEOUT_MS, long(Params.TotalTimeoutMs))
672 Вызывает curl_easy_setopt(Curl, CURLOPT_LOW_SPEED_LIMIT, long(Params.LowSpeedLimit))
673 Вызывает curl_easy_setopt(Curl, CURLOPT_LOW_SPEED_TIME, long(Params.LowSpeedTime))
674 Вызывает curl_easy_setopt(Curl, CURLOPT_USE_SSL, ConvertTlsLevel(Params.TlsLevel))
675 Вызывает curl_easy_setopt(Curl, CURLOPT_FOLLOWLOCATION, long(Params.bFollowRedirects))
676 Вызывает curl_easy_setopt(Curl, CURLOPT_POSTREDIR, long( (Params.bFollow301Post ? CURL_REDIR_POST_301 : 0) | (Params.bFollow302Post ? CURL_REDIR_POST_302 : 0) | (Params.bFollow303Post ? CURL_REDIR_POST_303 : 0)))
680 Если (Params.bBypassProxy)
682   Вызывает curl_easy_setopt(Curl, CURLOPT_NOPROXY, "*")
684 Вызывает curl_easy_setopt(Curl, CURLOPT_VERBOSE, long(Params.bVerbose))
```

<a id="sym-945300"></a>

## UE::FCurlHttpClient::ConvertVersion

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 687 · function

```
long UE::FCurlHttpClient::ConvertVersion(const EHttpVersion Version)
```

AST · строки 687–698

```
689 Выбор ветви — switch (Version)
691   Ветка EHttpVersion::None
691     Возвращает CURL_HTTP_VERSION_NONE
692   Ветка EHttpVersion::V1_0
692     Возвращает CURL_HTTP_VERSION_1_0
693   Ветка EHttpVersion::V1_1
693     Возвращает CURL_HTTP_VERSION_1_1
694   Ветка EHttpVersion::V2
694     Возвращает CURL_HTTP_VERSION_2_0
695   Ветка EHttpVersion::V2Only
695     Возвращает CURL_HTTP_VERSION_2_PRIOR_KNOWLEDGE
696   Ветка default
696     Вызывает checkNoEntry()
696     Возвращает CURL_HTTP_VERSION_NONE
```

<a id="sym-945301"></a>

## UE::FCurlHttpClient::ConvertTlsLevel

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 700 · function

```
long UE::FCurlHttpClient::ConvertTlsLevel(const EHttpTlsLevel Level)
```

AST · строки 700–709

```
702 Выбор ветви — switch (Level)
704   Ветка EHttpTlsLevel::None
704     Возвращает CURLUSESSL_NONE
705   Ветка EHttpTlsLevel::Try
705     Возвращает CURLUSESSL_TRY
706   Ветка EHttpTlsLevel::All
706     Возвращает CURLUSESSL_ALL
707   Ветка default
707     Вызывает checkNoEntry()
707     Возвращает CURLUSESSL_NONE
```

<a id="sym-945302"></a>

## UE::FCurlHttpClient::BeginAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 711 · function

```
bool UE::FCurlHttpClient::BeginAsyncRequest(FCurlHttpResponse * Response)
```

AST · строки 711–715

```
713 Вызывает Response->SetClient(this)
714 Возвращает ConnectionPool.BeginAsyncRequest(Response)
```

<a id="sym-945303"></a>

## UE::FCurlHttpClient::CancelAsyncRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 717 · function

```
void UE::FCurlHttpClient::CancelAsyncRequest(FCurlHttpResponse * Response)
```

Передаёт управление ConnectionPool.CancelAsyncRequest с аргументами Response. Сам вызов записан как отдельная инструкция.

AST · строки 717–720

```
719 Вызывает ConnectionPool.CancelAsyncRequest(Response)
```

<a id="sym-945304"></a>

## UE::FCurlHttpRequest::FCurlHttpRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 724 · function

```
UE::FCurlHttpRequest::FCurlHttpRequest(FCurlHttpClient & InClient)
```

AST · строки 724–734

```
725 Инициализирует — : Client(InClient)
727 Объявляет — CURLcode InitResult = (CURLcode)UE::Curl::ConditionalInitialize(UE::Curl::InitializeData);
728 Если (InitResult != CURLE_OK)
730   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest could not initialize libcurl (result=%d).", (int32)InitResult)
732 Записывает в Curl значение curl_easy_init()
733 Вызывает SetDefaultOptions()
```

<a id="sym-945305"></a>

## UE::FCurlHttpRequest::~FCurlHttpRequest

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 736 · function

```
UE::FCurlHttpRequest::~FCurlHttpRequest()
```

AST · строки 736–746

```
739 Если (Response.load(std::memory_order_relaxed))
741   Вызывает UE_LOGFMT(LogHttp, Warning, "{Method} {Uri}: {FunctionName} requires the request to be idle.", LexToString(Method), Uri, TEXT("~FCurlHttpRequest"))
743   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
745 Вызывает curl_easy_cleanup(Curl)
```

<a id="sym-945306"></a>

## UE::FCurlHttpRequest::Reset

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 748 · function

```
void UE::FCurlHttpRequest::Reset()
```

AST · строки 748–757

```
750 Вызывает CheckIdle(TEXT("Reset"))
751 Вызывает curl_easy_reset(Curl)
752 Вызывает Headers.Reset()
753 Вызывает Uri.Reset()
754 Вызывает UnixSocketPath.Empty()
755 Вызывает Body.Reset()
756 Вызывает SetDefaultOptions()
```

<a id="sym-945307"></a>

## UE::FCurlHttpRequest::SetDefaultOptions

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 759 · function

```
void UE::FCurlHttpRequest::SetDefaultOptions()
```

AST · строки 759–774

```
761 Записывает в Method значение EHttpMethod::Get
763 Вызывает Client.SetDefaultOptions(Curl, Headers)
765 Вызывает curl_easy_setopt(Curl, CURLOPT_PRIVATE, this)
766 Вызывает curl_easy_setopt(Curl, CURLOPT_READDATA, this)
767 Вызывает curl_easy_setopt(Curl, CURLOPT_READFUNCTION, CurlRead)
768 Вызывает curl_easy_setopt(Curl, CURLOPT_SEEKDATA, this)
769 Вызывает curl_easy_setopt(Curl, CURLOPT_SEEKFUNCTION, CurlSeek)
770 Ветка препроцессора — #if WITH_SSL
771   Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_CTX_DATA, this)
772   Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_CTX_FUNCTION, CurlSslContext)
```

<a id="sym-945308"></a>

## UE::FCurlHttpRequest::CheckIdle

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 776 · function

```
void UE::FCurlHttpRequest::CheckIdle(const TCHAR * FunctionName)
```

AST · строки 776–781

```
778 Вызывает checkf(!Response.load(std::memory_order_relaxed), TEXT("%.*hs %hs: %s requires the request to be idle."), LexToString(Method).Len(), LexToString(Method).GetData(), *Uri, FunctionName)
```

<a id="sym-945309"></a>

## UE::FCurlHttpRequest::SetUri

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 783 · function

```
void UE::FCurlHttpRequest::SetUri(const FAnsiStringView InUri)
```

AST · строки 783–788

```
785 Вызывает CheckIdle(TEXT("SetUri"))
786 Записывает в Uri значение InUri
787 Вызывает curl_easy_setopt(Curl, CURLOPT_URL, *Uri)
```

<a id="sym-945310"></a>

## UE::FCurlHttpRequest::SetUnixSocketPath

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 790 · function

```
void UE::FCurlHttpRequest::SetUnixSocketPath(const FAnsiStringView InSocketPath)
```

AST · строки 790–804

```
792 Вызывает CheckIdle(TEXT("SetUnixSocketPath"))
793 Вызывает UnixSocketPath.Empty()
794 Вызывает UnixSocketPath.Append(InSocketPath)
796 Если (UnixSocketPath.Len() > 0)
798   Вызывает curl_easy_setopt(Curl, CURLOPT_UNIX_SOCKET_PATH, *UnixSocketPath)
800 Иначе
802   Вызывает curl_easy_setopt(Curl, CURLOPT_UNIX_SOCKET_PATH, NULL)
```

<a id="sym-945311"></a>

## UE::FCurlHttpRequest::SetMethod

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 806 · function

```
void UE::FCurlHttpRequest::SetMethod(const EHttpMethod InMethod)
```

AST · строки 806–831

```
808 Вызывает CheckIdle(TEXT("SetMethod"))
809 Записывает в Method значение InMethod
810 Выбор ветви — switch (Method)
812   Ветка EHttpMethod::Get
813     Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPGET, 1L)
814     Выходит из ближайшего цикла или switch — break;
815   Ветка EHttpMethod::Put
816     Вызывает curl_easy_setopt(Curl, CURLOPT_UPLOAD, 1L)
817     Выходит из ближайшего цикла или switch — break;
818   Ветка EHttpMethod::Post
819     Вызывает curl_easy_setopt(Curl, CURLOPT_POST, 1L)
820     Выходит из ближайшего цикла или switch — break;
821   Ветка EHttpMethod::Head
822     Вызывает curl_easy_setopt(Curl, CURLOPT_NOBODY, 1L)
823     Выходит из ближайшего цикла или switch — break;
824   Ветка EHttpMethod::Delete
825     Вызывает curl_easy_setopt(Curl, CURLOPT_CUSTOMREQUEST, "DELETE")
826     Выходит из ближайшего цикла или switch — break;
827   Ветка default
828     Вызывает checkNoEntry()
829     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-945312"></a>

## UE::FCurlHttpRequest::SetBody

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 833 · function

```
void UE::FCurlHttpRequest::SetBody(const FCompositeBuffer & InBody)
```

AST · строки 833–837

```
835 Вызывает CheckIdle(TEXT("SetBody"))
836 Записывает в Body значение InBody
```

<a id="sym-945313"></a>

## UE::FCurlHttpRequest::AddHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 839 · function

```
void UE::FCurlHttpRequest::AddHeader(const FAnsiStringView Name,const FAnsiStringView Value)
```

AST · строки 839–843

```
841 Вызывает CheckIdle(TEXT("AddHeader"))
842 Вызывает Headers.AddHeader(*WriteToAnsiString<256>(Name, ANSITEXTVIEW(": "), Value))
```

<a id="sym-945314"></a>

## UE::FCurlHttpRequest::Send

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 845 · function

```
void UE::FCurlHttpRequest::Send(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

AST · строки 845–852

```
847 Вызывает CheckIdle(TEXT("Send"))
848 Если (CreateResponse(Receiver, OutResponse))
850   Вызывает OnComplete(curl_easy_perform(Curl))
```

<a id="sym-945315"></a>

## UE::FCurlHttpRequest::SendAsync

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 854 · function

```
void UE::FCurlHttpRequest::SendAsync(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

AST · строки 854–864

```
856 Вызывает CheckIdle(TEXT("SendAsync"))
857 Если (FCurlHttpResponse* LocalResponse = CreateResponse(Receiver, OutResponse))
859   Если (!Client.BeginAsyncRequest(LocalResponse))
861     Вызывает OnComplete(curl_easy_perform(Curl))
```

<a id="sym-945316"></a>

## UE::FCurlHttpRequest::CreateResponse

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 866 · function

```
FCurlHttpResponse * UE::FCurlHttpRequest::CreateResponse(IHttpReceiver * Receiver,THttpUniquePtr<IHttpResponse> & OutResponse)
```

AST · строки 866–899

```
868 Записывает в BodyOffset значение 0
870 Если (const uint64 BodySize = Body.GetSize(); BodySize > 0)
872   Выбор ветви — switch (Method)
874     Ветка EHttpMethod::Put
875       Вызывает curl_easy_setopt(Curl, CURLOPT_INFILESIZE_LARGE, curl_off_t(BodySize))
876       Выходит из ближайшего цикла или switch — break;
877     Ветка EHttpMethod::Post
878       Вызывает curl_easy_setopt(Curl, CURLOPT_POSTFIELDSIZE_LARGE, curl_off_t(BodySize))
879       Выходит из ближайшего цикла или switch — break;
880     Ветка default
881       Вызывает checkf(false, TEXT("%s"), *WriteToString<256>(TEXTVIEW("Method "), LexToString(Method), TEXTVIEW(" must not include a body but a body of "), BodySize, TEXTVIEW(" bytes was provided.")))
883       Выходит из ближайшего цикла или switch — break;
887 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPHEADER, Headers.GetList())
889 Объявляет — FCurlHttpResponse* LocalResponse = new FCurlHttpResponse(Curl, Method, Uri, Receiver);
890 Записывает в OutResponse значение THttpUniquePtr<IHttpResponse>(LocalResponse)
892 Если (LocalResponse->Create())
894   Вызывает verify(!Response.exchange(LocalResponse, std::memory_order_release))
895   Возвращает LocalResponse
897 Вызывает LocalResponse->SetComplete(CURLE_OK)
898 Возвращает nullptr
```

<a id="sym-945317"></a>

## UE::FCurlHttpRequest::OnComplete

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 901 · function

```
void UE::FCurlHttpRequest::OnComplete(CURLcode Code)
```

AST · строки 901–907

```
903 Если (FCurlHttpResponse* LocalResponse = Response.exchange(nullptr, std::memory_order_acquire))
905   Вызывает LocalResponse->SetComplete(Code)
```

<a id="sym-945318"></a>

## UE::FCurlHttpRequest::CurlRead

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 909 · function

```
size_t UE::FCurlHttpRequest::CurlRead(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * Param)
```

AST · строки 909–918

```
911 Объявляет — FCurlHttpRequest* Request = (FCurlHttpRequest*)Param;
912 Объявляет — const size_t TotalSize = Request->Body.GetSize();
913 Объявляет — const size_t Offset = Request->BodyOffset;
914 Объявляет — const size_t Size = FMath::Min(TotalSize - Offset, SizeInBlocks * BlockSizeInBytes);
915 Вызывает Request->Body.CopyTo(MakeMemoryView(Ptr, Size), Offset)
916 Обновляет Request->BodyOffset операцией += с Size
917 Возвращает Size
```

<a id="sym-945319"></a>

## UE::FCurlHttpRequest::CurlSeek

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 920 · function

```
size_t UE::FCurlHttpRequest::CurlSeek(void * Param,curl_off_t Offset,int Origin)
```

AST · строки 920–941

```
922 Объявляет — FCurlHttpRequest* Request = (FCurlHttpRequest*)Param;
924 Объявляет — const size_t TotalSize = Request->Body.GetSize();
925 Объявляет — size_t AbsoluteOffset = 0;
927 Выбор ветви — switch (Origin)
929   Ветка SEEK_SET
929     Записывает в AbsoluteOffset значение Offset
929     Выходит из ближайшего цикла или switch — break;
930   Ветка SEEK_CUR
930     Записывает в AbsoluteOffset значение Request->BodyOffset + Offset
930     Выходит из ближайшего цикла или switch — break;
931   Ветка SEEK_END
931     Записывает в AbsoluteOffset значение TotalSize + Offset
931     Выходит из ближайшего цикла или switch — break;
934 Если (AbsoluteOffset > TotalSize)
936   Возвращает CURL_SEEKFUNC_FAIL
939 Записывает в Request->BodyOffset значение AbsoluteOffset
940 Возвращает CURL_SEEKFUNC_OK
```

<a id="sym-945320"></a>

## UE::FCurlHttpRequest::CurlSslContext

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 944 · function

```
CURLcode UE::FCurlHttpRequest::CurlSslContext(CURL * Curl,void * Context,void * Param)
```

AST · строки 944–951

```
946 Объявляет — SSL_CTX* SslContext = (SSL_CTX*)Context;
947 Вызывает FSslModule::Get().GetCertificateManager().AddCertificatesToSslContext(SslContext)
948 Вызывает SSL_CTX_set_verify(SslContext, SSL_CTX_get_verify_mode(SslContext), SslCertVerify)
949 Вызывает SSL_CTX_set_app_data(SslContext, Param)
950 Возвращает CURLE_OK
```

<a id="sym-945321"></a>

## UE::FCurlHttpRequest::SslCertVerify

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 953 · function

```
int UE::FCurlHttpRequest::SslCertVerify(int PreverifyOk,X509_STORE_CTX * Context)
```

AST · строки 953–1010

```
955 Если (PreverifyOk == 1)
957   Объявляет — SSL* Ssl = (SSL*)X509_STORE_CTX_get_ex_data(Context, SSL_get_ex_data_X509_STORE_CTX_idx());
958   Вызывает check(Ssl)
960   Объявляет — SSL_CTX* SslContext = SSL_get_SSL_CTX(Ssl);
961   Вызывает check(SslContext)
963   Объявляет — FCurlHttpRequest* Request = (FCurlHttpRequest*)SSL_CTX_get_app_data(SslContext);
964   Вызывает check(Request)
967   Объявляет — FAnsiStringView Domain = Request->Uri;
968   Если (const int32 SchemeIndex = String::FindFirst(Domain, ANSITEXTVIEW("://")); SchemeIndex != INDEX_NONE)
970     Вызывает Domain.RightChopInline(SchemeIndex + ANSITEXTVIEW("://").Len())
972   Если (const int32 SlashIndex = String::FindFirstChar(Domain, '/'); SlashIndex != INDEX_NONE)
974     Вызывает Domain.LeftInline(SlashIndex)
976   Если (const int32 AtIndex = String::FindFirstChar(Domain, '@'); AtIndex != INDEX_NONE)
978     Вызывает Domain.RightChopInline(AtIndex + 1)
980   Объявляет — const auto RemovePort = [](FAnsiStringView& Authority) { if (const int32 ColonIndex = String::FindLastChar(Authority, ':'); ColonIndex != INDEX_NONE) { Authority.LeftInline(ColonIndex); } };
987   Если (Domain.StartsWith('['))
989     Если (const int32 LastBracketIndex = String::FindLastChar(Domain, ']'); LastBracketIndex != INDEX_NONE)
991       Вызывает Domain.MidInline(1, LastBracketIndex - 1)
993     Иначе
995       Вызывает RemovePort(Domain)
998   Иначе
1000     Вызывает RemovePort(Domain)
1003   Если (!FSslModule::Get().GetCertificateManager().VerifySslCertificates(Context, FString(Domain)))
1005     Записывает в PreverifyOk значение 0
1009 Возвращает PreverifyOk
```

<a id="sym-945322"></a>

## UE::FCurlHttpRequest::SslCertVerify::__anon0f2561d80302

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 981 · function

```
UE::FCurlHttpRequest::SslCertVerify::__anon0f2561d80302(FAnsiStringView& Authority)
```

Лямбда AST · строки 981–986

```
980 Захват лямбды — []
982 Если (const int32 ColonIndex = String::FindLastChar(Authority, ':'); ColonIndex != INDEX_NONE)
984   Вызывает Authority.LeftInline(ColonIndex)
```

<a id="sym-945323"></a>

## UE::FCurlHttpResponse::FCurlHttpResponse

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1015 · function

```
UE::FCurlHttpResponse::FCurlHttpResponse(CURL * InCurl,EHttpMethod InMethod,FAnsiStringView InUri,IHttpReceiver * InReceiver)
```

AST · строки 1015–1035

```
1016 Инициализирует — : Method(InMethod) , Curl(InCurl) , Receiver(InReceiver)
1020 Вызывает CaptureInheritedContext()
1023 Вызывает AddRef()
1025 Записывает в Uri значение InUri
1026 Вызывает checkf(Receiver, TEXT("Receiver must not be null for %s"), *WriteToString<256>(*this))
1028 Вызывает curl_easy_setopt(Curl, CURLOPT_ERRORBUFFER, ErrorBuffer)
1029 Вызывает curl_easy_setopt(Curl, CURLOPT_DEBUGDATA, this)
1030 Вызывает curl_easy_setopt(Curl, CURLOPT_DEBUGFUNCTION, CurlDebug)
1031 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, this)
1032 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERFUNCTION, CurlHeader)
1033 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEDATA, this)
1034 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEFUNCTION, CurlWrite)
```

<a id="sym-945324"></a>

## UE::FCurlHttpResponse::Create

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1037 · function

```
bool UE::FCurlHttpResponse::Create()
```

AST · строки 1037–1050

```
1039 Цикл — for (TGuardValue GuardReceiverFunction(ReceiverFunction, EHttpReceiverFunction::OnCreate);;)
1041   Объявляет — IHttpReceiver* NewReceiver = Receiver->OnCreate(*this);
1042   Если (Receiver == NewReceiver)
1044     Выходит из ближайшего цикла или switch — break;
1046   Вызывает checkf(NewReceiver, TEXT("Receiver must not be null for %s"), *WriteToString<256>(*this))
1047   Записывает в Receiver значение NewReceiver
1049 Возвращает !IsCanceled()
```

<a id="sym-945325"></a>

## UE::FCurlHttpResponse::~FCurlHttpResponse

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1052 · function

```
UE::FCurlHttpResponse::~FCurlHttpResponse()
```

AST · строки 1052–1055

```
1054 Вызывает checkf(!Curl, TEXT("Response must be completed before it is destroyed for %s"), *WriteToString<256>(*this))
```

<a id="sym-945326"></a>

## UE::FCurlHttpResponse::Destroy

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1057 · function

```
void UE::FCurlHttpResponse::Destroy()
```

AST · строки 1057–1066

```
1059 Если (Curl)
1061   Вызывает Cancel()
1065 Вызывает Release()
```

<a id="sym-945327"></a>

## UE::FCurlHttpResponse::ConditionallySetResponseStatus

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1068 · function

```
void UE::FCurlHttpResponse::ConditionallySetResponseStatus()
```

AST · строки 1068–1079

```
1070 Если (StatusCode < 0)
1072   Объявляет — long ResponseCode;
1073   Вызывает curl_easy_getinfo(Curl, CURLINFO_RESPONSE_CODE, &ResponseCode)
1074   Если (ResponseCode > 0)
1076     Записывает в StatusCode значение int32(ResponseCode)
```

<a id="sym-945328"></a>

## UE::FCurlHttpResponse::WriteHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1081 · function

```
bool UE::FCurlHttpResponse::WriteHeader(FAnsiStringView Header)
```

AST · строки 1081–1127

```
1083 Если (bHasBody)
1085   Возвращает !EnumHasAnyFlags(State.load(std::memory_order_relaxed), ECurlHttpResponseState::Canceled)
1088 Объявляет — FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
1091 Если (!HeaderViews.IsEmpty())
1093   Вызывает HeaderLengths.Reset()
1094   Вызывает HeaderViews.Reset()
1095   Вызывает Headers.Reset()
1096   Записывает в StatusCode значение -1
1099 Вызывает ConditionallySetResponseStatus()
1101 Если (Header == ANSITEXTVIEW("\r\n"))
1103   Объявляет — const ANSICHAR* Data = Headers.GetData();
1104   Перебор — for (const int32 Len : HeaderLengths)
1106     Вызывает HeaderViews.Add(MakeStringView(Data, Len - 2))
1107     Обновляет Data операцией += с Len
1109   Цикл — for (TGuardValue GuardReceiverFunction(ReceiverFunction, EHttpReceiverFunction::OnHeaders);;)
1111     Объявляет — IHttpReceiver* NewReceiver = Receiver->OnHeaders(*this);
1112     Если (Receiver == NewReceiver)
1114       Выходит из ближайшего цикла или switch — break;
1116     Вызывает checkf(NewReceiver, TEXT("Receiver must not be null for %s"), *WriteToString<256>(*this))
1117     Записывает в Receiver значение NewReceiver
1120 Иначе
1122   Вызывает HeaderLengths.Add(Header.Len())
1123   Вызывает Headers.Append(Header)
1126 Возвращает !IsCanceled()
```

<a id="sym-945329"></a>

## UE::FCurlHttpResponse::WriteBody

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1129 · function

```
bool UE::FCurlHttpResponse::WriteBody(FMemoryView Body)
```

AST · строки 1129–1158

```
1131 Объявляет — FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
1133 Вызывает ConditionallySetResponseStatus()
1135 Записывает в bHasBody значение true
1137 Цикл с условием — while (!Body.IsEmpty() && !IsCanceled())
1139   Объявляет — const FMemoryView InitialBody = Body;
1140   Объявляет — IHttpReceiver* NewReceiver;
1142   Объявляет — TGuardValue GuardReceiverFunction(ReceiverFunction, EHttpReceiverFunction::OnBody);
1143   Записывает в NewReceiver значение Receiver->OnBody(*this, Body)
1145   Если (Receiver == NewReceiver)
1147     Вызывает checkf(Body.IsEmpty() || Body == InitialBody, TEXT("Receiver must consume the entire body for %s"), *WriteToString<256>(*this))
1149     Выходит из ближайшего цикла или switch — break;
1151   Вызывает checkf(Body.IsEmpty() || Body.GetDataEnd() == InitialBody.GetDataEnd(), TEXT("Receiver must consume the body sequentially for %s"), *WriteToString<256>(*this))
1153   Вызывает checkf(NewReceiver, TEXT("Receiver must not be null for %s"), *WriteToString<256>(*this))
1154   Записывает в Receiver значение NewReceiver
1157 Возвращает !IsCanceled()
```

<a id="sym-945330"></a>

## UE::FCurlHttpResponse::SetComplete

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1160 · function

```
void UE::FCurlHttpResponse::SetComplete(CURLcode Code)
```

AST · строки 1160–1243

```
1162 Записывает в Error значение ErrorBuffer
1163 Если (IsCanceled())
1165   Записывает в ErrorCode значение EHttpErrorCode::Canceled
1166   Записывает в Error значение ANSITEXTVIEW("Canceled using IHttpResponse::Cancel()")
1167   Записывает в StatusCode значение 0
1169 Иначе
1169   Если (Code == CURLE_OK)
1171     Записывает в ErrorCode значение EHttpErrorCode::None
1172     Вызывает ConditionallySetResponseStatus()
1174   Иначе
1176     Записывает в ErrorCode значение ConvertErrorCode(Code)
1177     Если (Error.IsEmpty())
1179       Записывает в Error значение curl_easy_strerror(Code)
1181     Записывает в StatusCode значение 0
1184 Объявляет — const auto GetSizeInfo = [this](CURLINFO Info) { curl_off_t Value; curl_easy_getinfo(Curl, Info, &Value); return uint64(Value); };
1190 Объявляет — const auto GetDoubleInfo = [this](CURLINFO Info) { double Value; curl_easy_getinfo(Curl, Info, &Value); return Value; };
1196 Записывает в Stats.SendSize значение GetSizeInfo(CURLINFO_SIZE_UPLOAD_T)
1197 Записывает в Stats.RecvSize значение GetSizeInfo(CURLINFO_SIZE_DOWNLOAD_T)
1198 Записывает в Stats.SendRate значение GetSizeInfo(CURLINFO_SPEED_UPLOAD_T)
1199 Записывает в Stats.RecvRate значение GetSizeInfo(CURLINFO_SPEED_DOWNLOAD_T)
1200 Записывает в Stats.NameResolveTime значение GetDoubleInfo(CURLINFO_NAMELOOKUP_TIME)
1201 Записывает в Stats.ConnectTime значение GetDoubleInfo(CURLINFO_CONNECT_TIME)
1202 Записывает в Stats.TlsConnectTime значение GetDoubleInfo(CURLINFO_APPCONNECT_TIME)
1203 Записывает в Stats.PreTransferTime значение GetDoubleInfo(CURLINFO_PRETRANSFER_TIME)
1204 Записывает в Stats.StartTransferTime значение GetDoubleInfo(CURLINFO_STARTTRANSFER_TIME)
1205 Записывает в Stats.TotalTime значение GetDoubleInfo(CURLINFO_TOTAL_TIME)
1207 Записывает в Curl значение nullptr
1208 Записывает в Client значение nullptr
1211 Объявляет — TRefCountPtr<FCurlHttpResponse> Self(this);
1212 Объявляет — FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
1214 Цикл — for (TGuardValue GuardReceiverFunction(ReceiverFunction, EHttpReceiverFunction::OnComplete);;)
1216   Объявляет — IHttpReceiver* NewReceiver = Receiver->OnComplete(*this);
1217   Если (Receiver == NewReceiver || !NewReceiver)
1219     Выходит из ближайшего цикла или switch — break;
1221   Записывает в Receiver значение NewReceiver
1224 Вызывает CurlHttp::Private::AtomicFetchOr(State, ECurlHttpResponseState::Complete)
1225 Вызывает CompleteEvent.Notify()
1227 Если (UE_LOG_ACTIVE(LogHttp, Verbose))
1229   Объявляет — TStringBuilder<80> StatsText;
1230   Если (Stats.SendSize)
1232     Операция — StatsText << TEXTVIEW("sent ") << Stats.SendSize << TEXTVIEW(" bytes, ")
1234   Если (Stats.RecvSize)
1236     Операция — StatsText << TEXTVIEW("received ") << Stats.RecvSize << TEXTVIEW(" bytes, ")
1238   Вызывает StatsText.Appendf(TEXT("%.3f seconds"), Stats.TotalTime)
1239   Вызывает UE_LOGF(LogHttp, Verbose, "%ls (%ls)", *WriteToString<256>(*this), *StatsText)
```

<a id="sym-945331"></a>

## UE::FCurlHttpResponse::SetComplete::__anon0f2561d80402

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1185 · function

```
UE::FCurlHttpResponse::SetComplete::__anon0f2561d80402(CURLINFO Info)
```

Лямбда AST · строки 1185–1189

```
1184 Захват лямбды — [this]
1186 Объявляет — curl_off_t Value;
1187 Вызывает curl_easy_getinfo(Curl, Info, &Value)
1188 Возвращает uint64(Value)
```

<a id="sym-945332"></a>

## UE::FCurlHttpResponse::SetComplete::__anon0f2561d80502

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1191 · function

```
UE::FCurlHttpResponse::SetComplete::__anon0f2561d80502(CURLINFO Info)
```

Лямбда AST · строки 1191–1195

```
1190 Захват лямбды — [this]
1192 Объявляет — double Value;
1193 Вызывает curl_easy_getinfo(Curl, Info, &Value)
1194 Возвращает Value
```

<a id="sym-945333"></a>

## UE::FCurlHttpResponse::Cancel

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1245 · function

```
void UE::FCurlHttpResponse::Cancel()
```

AST · строки 1245–1273

```
1247 Объявляет — const EHttpReceiverFunction LocalReceiverFunction = ReceiverFunction;
1248 Вызывает checkf(LocalReceiverFunction != EHttpReceiverFunction::OnComplete, TEXT("Cancel() must not be called from within OnComplete for %s"), *WriteToString<256>(*this))
1252 Объявляет — const auto NotCompleteOrCanceled = [](ECurlHttpResponseState CheckState) -> bool { return !EnumHasAnyFlags(CheckState, ECurlHttpResponseState::Complete | ECurlHttpResponseState::Canceled); };
1256 Если (CurlHttp::Private::AtomicFetchOrIf(State, ECurlHttpResponseState::Canceled, NotCompleteOrCanceled))
1261   Если (Client && LocalReceiverFunction == EHttpReceiverFunction::None)
1263     Вызывает Client->CancelAsyncRequest(this)
1269 Если (LocalReceiverFunction == EHttpReceiverFunction::None)
1271   Вызывает CompleteEvent.Wait()
```

<a id="sym-945334"></a>

## UE::FCurlHttpResponse::Cancel::__anon0f2561d80602

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1253 · function

```
bool UE::FCurlHttpResponse::Cancel::__anon0f2561d80602(ECurlHttpResponseState CheckState)
```

Лямбда AST · строки 1253–1255

```
1252 Захват лямбды — []
1254 Возвращает !EnumHasAnyFlags(CheckState, ECurlHttpResponseState::Complete | ECurlHttpResponseState::Canceled)
```

<a id="sym-945335"></a>

## UE::FCurlHttpResponse::GetStatusCode

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1275 · function

```
int32 UE::FCurlHttpResponse::GetStatusCode() const
```

AST · строки 1275–1278

```
1277 Возвращает ErrorCode == EHttpErrorCode::None ? StatusCode.load(std::memory_order_relaxed) : 0
```

<a id="sym-945336"></a>

## UE::FCurlHttpResponse::GetStats

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1280 · function

```
const FHttpResponseStats & UE::FCurlHttpResponse::GetStats() const
```

Границы Ctags · строки 1280–1284

```
1282 Вызывает checkf(!Curl, TEXT("Stats accessed before they are available for %s"), *WriteToString<256>(*this))
1283 Возвращает Stats
```

<a id="sym-945337"></a>

## UE::FCurlHttpResponse::CurlDebug

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1286 · function

```
size_t UE::FCurlHttpResponse::CurlDebug(CURL * Curl,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize,void * Param)
```

AST · строки 1286–1315

```
1288 Если (DebugInfoType != CURLINFO_TEXT && DebugInfoType != CURLINFO_HEADER_IN)
1290   Возвращает 0
1293 Объявляет — FAnsiStringView DebugText(DebugInfo, DebugInfoSize);
1294 Вызывает DebugText.TrimStartAndEndInline()
1295 Если (DebugText.IsEmpty())
1297   Возвращает 0
1300 Объявляет — FCurlHttpResponse* Response = (FCurlHttpResponse*)Param;
1301 Объявляет — const FAnsiStringView Method = LexToString(Response->GetMethod());
1302 Объявляет — const FAnsiStringView Uri = Response->GetUri();
1303 Выбор ветви — switch (DebugInfoType)
1305   Ветка CURLINFO_TEXT
1306     Вызывает UE_LOGF(LogHttp, VeryVerbose, "%.*s %.*s (%p): [TEXT] %.*s", Method.Len(), Method.GetData(), Uri.Len(), Uri.GetData(), Response, DebugText.Len(), DebugText.GetData())
1308     Выходит из ближайшего цикла или switch — break;
1309   Ветка CURLINFO_HEADER_IN
1310     Вызывает UE_LOGF(LogHttp, VeryVerbose, "%.*s %.*s (%p): [RESPONSE] %.*s", Method.Len(), Method.GetData(), Uri.Len(), Uri.GetData(), Response, DebugText.Len(), DebugText.GetData())
1312     Выходит из ближайшего цикла или switch — break;
1314 Возвращает 0
```

<a id="sym-945338"></a>

## UE::FCurlHttpResponse::CurlHeader

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1317 · function

```
size_t UE::FCurlHttpResponse::CurlHeader(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * Param)
```

AST · строки 1317–1321

```
1319 Объявляет — const int32 HeaderSize = IntCastChecked<int32>(SizeInBlocks * BlockSizeInBytes);
1320 Возвращает ((FCurlHttpResponse*)Param)->WriteHeader(MakeStringView((const ANSICHAR*)Ptr, HeaderSize)) ? HeaderSize : 0
```

<a id="sym-945339"></a>

## UE::FCurlHttpResponse::CurlWrite

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1323 · function

```
size_t UE::FCurlHttpResponse::CurlWrite(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * Param)
```

AST · строки 1323–1327

```
1325 Объявляет — const size_t Size = SizeInBlocks * BlockSizeInBytes;
1326 Возвращает ((FCurlHttpResponse*)Param)->WriteBody(MakeMemoryView(Ptr, Size)) ? Size : 0
```

<a id="sym-945340"></a>

## UE::FCurlHttpResponse::ConvertErrorCode

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1329 · function

```
EHttpErrorCode UE::FCurlHttpResponse::ConvertErrorCode(CURLcode Code)
```

AST · строки 1329–1348

```
1331 Выбор ветви — switch (Code)
1333   Ветка CURLE_OK
1334     Возвращает EHttpErrorCode::None
1335   Ветка CURLE_COULDNT_RESOLVE_HOST
1336     Возвращает EHttpErrorCode::ResolveHost
1337   Ветка CURLE_COULDNT_CONNECT
1338     Возвращает EHttpErrorCode::Connect
1339   Ветка CURLE_SSL_CONNECT_ERROR
1340     Возвращает EHttpErrorCode::TlsConnect
1341   Ветка CURLE_PEER_FAILED_VERIFICATION
1342     Возвращает EHttpErrorCode::TlsPeerVerification
1343   Ветка CURLE_OPERATION_TIMEDOUT
1344     Возвращает EHttpErrorCode::TimedOut
1345   Ветка default
1346     Возвращает EHttpErrorCode::Unknown
```

<a id="sym-945341"></a>

## UE::FCurlHttpResponse::AddRef

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1350 · function

```
void UE::FCurlHttpResponse::AddRef() const
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1350–1353

```
1352 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-945342"></a>

## UE::FCurlHttpResponse::Release

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1355 · function

```
void UE::FCurlHttpResponse::Release() const
```

AST · строки 1355–1361

```
1357 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
1359   Операция — delete this
```

<a id="sym-945343"></a>

## UE::IHttpManager::Get

Source/Developer/DevHttp/Private/CurlHttpClient.cpp, строка 1365 · function

```
IHttpManager & UE::IHttpManager::Get()
```

Границы Ctags · строки 1365–1369

```
1367 Объявляет — static FCurlHttpManager CurlHttpManager;
1368 Возвращает CurlHttpManager
```

<a id="sym-945344"></a>

## UE::LexToString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 16 · function

```
FAnsiStringView UE::LexToString(const EHttpMethod Method)
```

AST · строки 16–27

```
18 Выбор ветви — switch (Method)
20   Ветка EHttpMethod::Get
20     Возвращает ANSITEXTVIEW("GET")
21   Ветка EHttpMethod::Put
21     Возвращает ANSITEXTVIEW("PUT")
22   Ветка EHttpMethod::Post
22     Возвращает ANSITEXTVIEW("POST")
23   Ветка EHttpMethod::Head
23     Возвращает ANSITEXTVIEW("HEAD")
24   Ветка EHttpMethod::Delete
24     Возвращает ANSITEXTVIEW("DELETE")
25   Ветка default
25     Возвращает ANSITEXTVIEW("UNKNOWN")
```

<a id="sym-945345"></a>

## UE::TryLexFromString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 29 · function

```
bool UE::TryLexFromString(EHttpMethod & OutMethod,const FAnsiStringView View)
```

AST · строки 29–56

```
31 Если (View == ANSITEXTVIEW("GET"))
33   Записывает в OutMethod значение EHttpMethod::Get
35 Иначе
35   Если (View == ANSITEXTVIEW("PUT"))
37     Записывает в OutMethod значение EHttpMethod::Put
39   Иначе
39     Если (View == ANSITEXTVIEW("POST"))
41       Записывает в OutMethod значение EHttpMethod::Post
43     Иначе
43       Если (View == ANSITEXTVIEW("HEAD"))
45         Записывает в OutMethod значение EHttpMethod::Head
47       Иначе
47         Если (View == ANSITEXTVIEW("DELETE"))
49           Записывает в OutMethod значение EHttpMethod::Delete
51         Иначе
53           Возвращает false
55 Возвращает true
```

<a id="sym-945346"></a>

## UE::LexToString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 58 · function

```
FAnsiStringView UE::LexToString(const EHttpMediaType MediaType)
```

AST · строки 58–74

```
60 Выбор ветви — switch (MediaType)
62   Ветка EHttpMediaType::Any
62     Возвращает ANSITEXTVIEW("*/*")
63   Ветка EHttpMediaType::Binary
63     Возвращает ANSITEXTVIEW("application/octet-stream")
64   Ветка EHttpMediaType::Text
64     Возвращает ANSITEXTVIEW("text/plain")
65   Ветка EHttpMediaType::Json
65     Возвращает ANSITEXTVIEW("application/json")
66   Ветка EHttpMediaType::Yaml
66     Возвращает ANSITEXTVIEW("text/yaml")
67   Ветка EHttpMediaType::CbObject
67     Возвращает ANSITEXTVIEW("application/x-ue-cb")
68   Ветка EHttpMediaType::CbPackage
68     Возвращает ANSITEXTVIEW("application/x-ue-cbpkg")
69   Ветка EHttpMediaType::CbPackageOffer
69     Возвращает ANSITEXTVIEW("application/x-ue-offer")
70   Ветка EHttpMediaType::CompressedBinary
70     Возвращает ANSITEXTVIEW("application/x-ue-comp")
71   Ветка EHttpMediaType::FormUrlEncoded
71     Возвращает ANSITEXTVIEW("application/x-www-form-urlencoded")
72   Ветка default
72     Возвращает ANSITEXTVIEW("unknown")
```

<a id="sym-945347"></a>

## UE::TryLexFromString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 76 · function

```
bool UE::TryLexFromString(EHttpMediaType & OutMediaType,const FAnsiStringView View)
```

AST · строки 76–146

```
78 Объявляет — const int32 SlashIndex = String::FindFirstChar(View, '/');
79 Если (SlashIndex == INDEX_NONE)
81   Возвращает false
84 Объявляет — const FAnsiStringView Type = View.Left(SlashIndex);
85 Объявляет — const FAnsiStringView SubType = View.RightChop(SlashIndex + 1);
86 Если (Type == ANSITEXTVIEW("application"))
88   Если (SubType == ANSITEXTVIEW("octet-stream"))
90     Записывает в OutMediaType значение EHttpMediaType::Binary
92   Иначе
92     Если (SubType == ANSITEXTVIEW("json"))
94       Записывает в OutMediaType значение EHttpMediaType::Json
96     Иначе
96       Если (SubType == ANSITEXTVIEW("x-ue-cb"))
98         Записывает в OutMediaType значение EHttpMediaType::CbObject
100       Иначе
100         Если (SubType == ANSITEXTVIEW("x-ue-cbpkg"))
102           Записывает в OutMediaType значение EHttpMediaType::CbPackage
104         Иначе
104           Если (SubType == ANSITEXTVIEW("x-ue-offer"))
106             Записывает в OutMediaType значение EHttpMediaType::CbPackageOffer
108           Иначе
108             Если (SubType == ANSITEXTVIEW("x-ue-comp"))
110               Записывает в OutMediaType значение EHttpMediaType::CompressedBinary
112             Иначе
112               Если (SubType == ANSITEXTVIEW("x-www-form-urlencoded"))
114                 Записывает в OutMediaType значение EHttpMediaType::FormUrlEncoded
116               Иначе
118                 Возвращает false
121 Иначе
121   Если (Type == ANSITEXTVIEW("text"))
123     Если (SubType == ANSITEXTVIEW("plain"))
125       Записывает в OutMediaType значение EHttpMediaType::Text
127     Иначе
127       Если (SubType == ANSITEXTVIEW("yaml"))
129         Записывает в OutMediaType значение EHttpMediaType::Yaml
131       Иначе
133         Возвращает false
136   Иначе
136     Если (Type == ANSITEXTVIEW("*") && SubType == ANSITEXTVIEW("*"))
138       Записывает в OutMediaType значение EHttpMediaType::Any
140     Иначе
142       Возвращает false
145 Возвращает true
```

<a id="sym-945348"></a>

## UE::LexToString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 148 · function

```
FAnsiStringView UE::LexToString(EHttpErrorCode ErrorCode)
```

AST · строки 148–163

```
150 Выбор ветви — switch (ErrorCode)
152   Ветка EHttpErrorCode::None
152     Возвращает ANSITEXTVIEW("None")
153   Ветка EHttpErrorCode::Unknown
153     Возвращает ANSITEXTVIEW("Unknown")
154   Ветка EHttpErrorCode::Canceled
154     Возвращает ANSITEXTVIEW("Canceled")
155   Ветка EHttpErrorCode::ResolveHost
155     Возвращает ANSITEXTVIEW("ResolveHost")
156   Ветка EHttpErrorCode::Connect
156     Возвращает ANSITEXTVIEW("Connect")
157   Ветка EHttpErrorCode::TlsConnect
157     Возвращает ANSITEXTVIEW("TlsConnect")
158   Ветка EHttpErrorCode::TlsPeerVerification
158     Возвращает ANSITEXTVIEW("TlsPeerVerification")
159   Ветка EHttpErrorCode::TimedOut
159     Возвращает ANSITEXTVIEW("TimedOut")
160   Ветка default
160     Возвращает ANSITEXTVIEW("Invalid")
```

<a id="sym-945349"></a>

## UE::TryLexFromString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 165 · function

```
bool UE::TryLexFromString(EHttpErrorCode & OutErrorCode,FAnsiStringView View)
```

AST · строки 165–204

```
167 Если (View == ANSITEXTVIEW("None"))
169   Записывает в OutErrorCode значение EHttpErrorCode::None
171 Иначе
171   Если (View == ANSITEXTVIEW("Unknown"))
173     Записывает в OutErrorCode значение EHttpErrorCode::Unknown
175   Иначе
175     Если (View == ANSITEXTVIEW("Canceled"))
177       Записывает в OutErrorCode значение EHttpErrorCode::Canceled
179     Иначе
179       Если (View == ANSITEXTVIEW("ResolveHost"))
181         Записывает в OutErrorCode значение EHttpErrorCode::ResolveHost
183       Иначе
183         Если (View == ANSITEXTVIEW("Connect"))
185           Записывает в OutErrorCode значение EHttpErrorCode::Connect
187         Иначе
187           Если (View == ANSITEXTVIEW("TlsConnect"))
189             Записывает в OutErrorCode значение EHttpErrorCode::TlsConnect
191           Иначе
191             Если (View == ANSITEXTVIEW("TlsPeerVerification"))
193               Записывает в OutErrorCode значение EHttpErrorCode::TlsPeerVerification
195             Иначе
195               Если (View == ANSITEXTVIEW("TimedOut"))
197                 Записывает в OutErrorCode значение EHttpErrorCode::TimedOut
199               Иначе
201                 Возвращает false
203 Возвращает true
```

<a id="sym-945350"></a>

## UE::LexStatusCodeToString

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 206 · function

```
FAnsiStringView UE::LexStatusCodeToString(int HttpCode)
```

AST · строки 206–278

```
208 Выбор ветви — switch (HttpCode)
211   Ветка 100
211     Возвращает "Continue"
212   Ветка 101
212     Возвращает "Switching Protocols"
215   Ветка 200
215     Возвращает "OK"
216   Ветка 201
216     Возвращает "Created"
217   Ветка 202
217     Возвращает "Accepted"
218   Ветка 204
218     Возвращает "No Content"
219   Ветка 205
219     Возвращает "Reset Content"
220   Ветка 206
220     Возвращает "Partial Content"
223   Ветка 300
223     Возвращает "Multiple Choices"
224   Ветка 301
224     Возвращает "Moved Permanently"
225   Ветка 302
225     Возвращает "Found"
226   Ветка 303
226     Возвращает "See Other"
227   Ветка 304
227     Возвращает "Not Modified"
228   Ветка 305
228     Возвращает "Use Proxy"
229   Ветка 306
229     Возвращает "Switch Proxy"
230   Ветка 307
230     Возвращает "Temporary Redirect"
231   Ветка 308
231     Возвращает "Permanent Redirect"
234   Ветка 400
234     Возвращает "Bad Request"
235   Ветка 401
235     Возвращает "Unauthorized"
236   Ветка 402
236     Возвращает "Payment Required"
237   Ветка 403
237     Возвращает "Forbidden"
238   Ветка 404
238     Возвращает "Not Found"
239   Ветка 405
239     Возвращает "Method Not Allowed"
240   Ветка 406
240     Возвращает "Not Acceptable"
241   Ветка 407
241     Возвращает "Proxy Authentication Required"
242   Ветка 408
242     Возвращает "Request Timeout"
243   Ветка 409
243     Возвращает "Conflict"
244   Ветка 410
244     Возвращает "Gone"
245   Ветка 411
245     Возвращает "Length Required"
246   Ветка 412
246     Возвращает "Precondition Failed"
247   Ветка 413
247     Возвращает "Payload Too Large"
248   Ветка 414
248     Возвращает "URI Too Long"
249   Ветка 415
249     Возвращает "Unsupported Media Type"
250   Ветка 416
250     Возвращает "Range Not Satisfiable"
251   Ветка 417
251     Возвращает "Expectation Failed"
252   Ветка 418
252     Возвращает "I'm a teapot"
253   Ветка 421
253     Возвращает "Misdirected Request"
254   Ветка 422
254     Возвращает "Unprocessable Entity"
255   Ветка 423
255     Возвращает "Locked"
256   Ветка 424
256     Возвращает "Failed Dependency"
257   Ветка 425
257     Возвращает "Too Early"
258   Ветка 426
258     Возвращает "Upgrade Required"
259   Ветка 428
259     Возвращает "Precondition Required"
260   Ветка 429
260     Возвращает "Too Many Requests"
261   Ветка 431
261     Возвращает "Request Header Fields Too Large"
264   Ветка 500
264     Возвращает "Internal Server Error"
265   Ветка 501
265     Возвращает "Not Implemented"
266   Ветка 502
266     Возвращает "Bad Gateway"
267   Ветка 503
267     Возвращает "Service Unavailable"
268   Ветка 504
268     Возвращает "Gateway Timeout"
269   Ветка 505
269     Возвращает "HTTP Version Not Supported"
270   Ветка 506
270     Возвращает "Variant Also Negotiates"
271   Ветка 507
271     Возвращает "Insufficient Storage"
272   Ветка 508
272     Возвращает "Loop Detected"
273   Ветка 510
273     Возвращает "Not Extended"
274   Ветка 511
274     Возвращает "Network Authentication Required"
276   Ветка default
276     Возвращает "Unknown Result"
```

<a id="sym-945351"></a>

## UE::IHttpRequest::SetContentType

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 283 · function

```
void UE::IHttpRequest::SetContentType(const EHttpMediaType Type,const FAnsiStringView Param)
```

AST · строки 283–292

```
285 Объявляет — TAnsiStringBuilder<64> Value;
286 Операция — Value << LexToString(Type)
287 Если (!Param.IsEmpty())
289   Операция — Value << ANSITEXTVIEW("; ") << Param
291 Вызывает AddHeader(ANSITEXTVIEW("Content-Type"), Value)
```

<a id="sym-945352"></a>

## UE::IHttpRequest::AddAcceptType

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 294 · function

```
void UE::IHttpRequest::AddAcceptType(const EHttpMediaType Type,const float Weight)
```

AST · строки 294–303

```
296 Объявляет — TAnsiStringBuilder<64> Value;
297 Операция — Value << LexToString(Type)
298 Если (Weight != 1.0f)
300   Вызывает Value.Appendf(";q=%.3f", Weight)
302 Вызывает AddHeader(ANSITEXTVIEW("Accept"), Value)
```

<a id="sym-945353"></a>

## UE::IHttpResponse::GetHeader

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 307 · function

```
FAnsiStringView UE::IHttpResponse::GetHeader(const FAnsiStringView Name) const
```

AST · строки 307–319

```
309 Объявляет — const int32 NameLen = Name.Len();
310 Перебор — for (const FAnsiStringView& Header : GetAllHeaders())
312   Если (Header.StartsWith(Name, ESearchCase::IgnoreCase) && Header.Len() > NameLen && Header.GetData()[NameLen] == ':')
315     Возвращает Header.RightChop(NameLen + 1).TrimStartAndEnd()
318 Возвращает {}
```

<a id="sym-945354"></a>

## UE::IHttpResponse::GetHeaders

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 321 · function

```
int32 UE::IHttpResponse::GetHeaders(FAnsiStringView Name,TArrayView<FAnsiStringView> OutValues) const
```

AST · строки 321–340

```
323 Объявляет — int32 MatchIndex = 0;
324 Объявляет — const int32 NameLen = Name.Len();
325 Объявляет — const int32 ValuesCount = OutValues.Num();
326 Объявляет — FAnsiStringView* Values = OutValues.GetData();
327 Перебор — for (const FAnsiStringView& Header : GetAllHeaders())
329   Если (Header.StartsWith(Name, ESearchCase::IgnoreCase) && Header.Len() > NameLen && Header.GetData()[NameLen] == ':')
332     Если (ValuesCount > MatchIndex)
334       Записывает в Values[MatchIndex] значение Header.RightChop(NameLen + 1).TrimStartAndEnd()
336     Операция — ++MatchIndex
339 Возвращает MatchIndex
```

<a id="sym-945355"></a>

## UE::IHttpResponse::GetContentType

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 342 · function

```
EHttpMediaType UE::IHttpResponse::GetContentType() const
```

AST · строки 342–349

```
344 Объявляет — const FAnsiStringView ContentType = GetHeader(ANSITEXTVIEW("Content-Type"));
345 Объявляет — const FAnsiStringView ContentTypeNoParams = FAsciiSet::FindPrefixWithout(ContentType, "; \t");
346 Объявляет — EHttpMediaType MediaType = EHttpMediaType::Any;
347 Вызывает TryLexFromString(MediaType, ContentTypeNoParams)
348 Возвращает MediaType
```

<a id="sym-945356"></a>

## UE::IHttpResponse::GetContentLength

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 351 · function

```
uint64 UE::IHttpResponse::GetContentLength() const
```

AST · строки 351–362

```
353 Объявляет — const FAnsiStringView ContentLength = GetHeader(ANSITEXTVIEW("Content-Length"));
354 Объявляет — const FAnsiStringView ContentLengthNoParams = FAsciiSet::FindPrefixWithout(ContentLength, "; \t");
355 Если (ContentLengthNoParams.IsEmpty())
357   Возвращает -1
359 Объявляет — uint64 ContentLengthValue = static_cast<uint64>(-1);
360 Вызывает LexFromString(ContentLengthValue, ContentLengthNoParams)
361 Возвращает ContentLengthValue
```

<a id="sym-945357"></a>

## UE::operator <<

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 364 · function

```
FStringBuilderBase & UE::operator <<(FStringBuilderBase & Builder,const IHttpResponse & Response)
```

Границы Ctags · строки 364–379

```
366 Операция — Builder << LexToString(Response.GetMethod()) << TEXT(' ') << Response.GetUri()
368 Если (const int32 StatusCode = Response.GetStatusCode(); StatusCode > 0)
370   Операция — Builder << TEXTVIEW(" -> ") << LexStatusCodeToString(StatusCode) << " (" << StatusCode << ")"
373 Если (const FAnsiStringView Error = Response.GetError(); !Error.IsEmpty())
375   Операция — Builder << TEXTVIEW(": ") << Error
378 Возвращает Builder
```

<a id="sym-945358"></a>

## UE::FHttpByteArrayReceiver::FHttpByteArrayReceiver

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 383 · function

```
UE::FHttpByteArrayReceiver::FHttpByteArrayReceiver(TArray64<uint8> & OutArray,IHttpReceiver * InNext)
```

AST · строки 383–388

```
384 Инициализирует — : Array(OutArray) , Next(InNext)
387 Вызывает Array.Reset()
```

<a id="sym-945359"></a>

## UE::FHttpByteArrayReceiver::OnBody

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 390 · function

```
IHttpReceiver * UE::FHttpByteArrayReceiver::OnBody(IHttpResponse & Response,FMemoryView & Data)
```

AST · строки 390–412

```
392 Если (Array.IsEmpty())
394   Объявляет — constexpr int64 MaxReserveSize = 96 * 1024 * 1024;
395   Если (const FAnsiStringView View = Response.GetHeader(ANSITEXTVIEW("Content-Length")); !View.IsEmpty())
397     Объявляет — constexpr int32 MaxStringLen = 16;
398     Объявляет — ANSICHAR String[MaxStringLen];
399     Если (const int32 CopyLen = View.CopyString(String, MaxStringLen); CopyLen < MaxStringLen)
401       Записывает в String[CopyLen] значение '\0'
402       Объявляет — const int64 ContentLength = FCStringAnsi::Atoi64(String);
403       Если (ContentLength > 0 && ContentLength <= MaxReserveSize)
405         Вызывает Array.Reserve(ContentLength)
410 Вызывает Array.Append(static_cast<const uint8*>(Data.GetData()), int64(Data.GetSize()))
411 Возвращает this
```

<a id="sym-945360"></a>

## UE::Http::Private::FHttpRequestQueueData::FHttpRequestQueueData

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 424 · function

```
UE::Http::Private::FHttpRequestQueueData::FHttpRequestQueueData(IHttpConnectionPool & ConnectionPool,const FHttpClientParams & ClientParams)
```

AST · строки 424–446

```
426 Объявляет — FHttpClientParams QueueParams = ClientParams;
427 Записывает в QueueParams.OnDestroyRequest значение [this, OnDestroyRequest = MoveTemp(QueueParams.OnDestroyRequest)] { if (OnDestroyRequest) { OnDestroyRequest(); } if (!Waiters.IsEmpty()) { if (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest({})) { if (FWaiter* Waiter = Waiters.Pop()) { Waiter->Request = MoveTemp(Request); Waiter->Event.Notify(); } } } }
445 Записывает в Client значение ConnectionPool.CreateClient(QueueParams)
```

<a id="sym-945361"></a>

## UE::Http::Private::FHttpRequestQueueData::FHttpRequestQueueData::__anonb89714220102

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 428 · function

```
UE::Http::Private::FHttpRequestQueueData::FHttpRequestQueueData::__anonb89714220102
```

Лямбда AST · строки 428–444

```
427 Захват лямбды — [this, OnDestroyRequest = MoveTemp(QueueParams.OnDestroyRequest)]
429 Если (OnDestroyRequest)
431   Вызывает OnDestroyRequest()
433 Если (!Waiters.IsEmpty())
435   Если (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest({}))
437     Если (FWaiter* Waiter = Waiters.Pop())
439       Записывает в Waiter->Request значение MoveTemp(Request)
440       Вызывает Waiter->Event.Notify()
```

<a id="sym-945362"></a>

## UE::Http::Private::FHttpRequestQueueData::CreateRequest

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 448 · function

```
THttpUniquePtr<IHttpRequest> UE::Http::Private::FHttpRequestQueueData::CreateRequest(const FHttpRequestParams & Params)
```

AST · строки 448–491

```
450 Если (Params.bIgnoreMaxRequests)
452   Объявляет — THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest(Params);
453   Вызывает checkf(Request, TEXT("IHttpClient::TryCreateRequest returned null in spite of bIgnoreMaxRequests."))
454   Возвращает Request
457 Цикл с условием — while (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest(Params))
459   Если (FWaiter* Waiter = Waiters.Pop())
461     Записывает в Waiter->Request значение MoveTemp(Request)
462     Вызывает Waiter->Event.Notify()
464   Иначе
466     Возвращает Request
470 Объявляет — FWaiter LocalWaiter;
471 Вызывает Waiters.Push(&LocalWaiter)
473 Цикл с условием — while (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest(Params))
475   Если (FWaiter* Waiter = Waiters.Pop())
477     Записывает в Waiter->Request значение MoveTemp(Request)
478     Вызывает Waiter->Event.Notify()
480   Если (LocalWaiter.Event.IsNotified())
482     Вызывает checkf(LocalWaiter.Request, TEXT("CreateRequest returning null after IsNotified()."))
483     Возвращает MoveTemp(LocalWaiter.Request)
487 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpRequestQueue_Wait)
488 Вызывает LocalWaiter.Event.Wait()
489 Вызывает checkf(LocalWaiter.Request, TEXT("CreateRequest returning null after Wait()."))
490 Возвращает MoveTemp(LocalWaiter.Request)
```

<a id="sym-945363"></a>

## UE::FHttpRequestQueue::FHttpRequestQueue

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 497 · function

```
UE::FHttpRequestQueue::FHttpRequestQueue(IHttpConnectionPool & ConnectionPool,const FHttpClientParams & ClientParams)
```

AST · строки 497–500

```
498 Инициализирует — : Data(MakePimpl<Http::Private::FHttpRequestQueueData>(ConnectionPool, ClientParams))
499 Пустое тело функции.
```

<a id="sym-945364"></a>

## UE::FHttpRequestQueue::CreateRequest

Source/Developer/DevHttp/Private/HttpClient.cpp, строка 502 · function

```
THttpUniquePtr<IHttpRequest> UE::FHttpRequestQueue::CreateRequest(const FHttpRequestParams & Params)
```

AST · строки 502–507

```
504 Операция — static_assert(sizeof(Params) == sizeof(bool), "CreateRequest only handles bIgnoreMaxRequests");
505 Вызывает check(Data)
506 Возвращает Data->CreateRequest(Params)
```

<a id="sym-945365"></a>

## UE::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 26 · prototype

```
UE::DEFINE_LOG_CATEGORY_STATIC(LogHttpHostBuilder,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-945366"></a>

## UE::FHttpBenchmarkReceiver::FHttpBenchmarkReceiver

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 31 · prototype

```
UE::FHttpBenchmarkReceiver::FHttpBenchmarkReceiver(const FHttpBenchmarkReceiver &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945367"></a>

## UE::FHttpBenchmarkReceiver::operator =

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 32 · prototype

```
FHttpBenchmarkReceiver & UE::FHttpBenchmarkReceiver::operator =(const FHttpBenchmarkReceiver &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945368"></a>

## UE::FHttpBenchmarkReceiver::FHttpBenchmarkReceiver

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 36 · function

```
UE::FHttpBenchmarkReceiver::FHttpBenchmarkReceiver(const FStringView InHostEntry,FOnComplete && InOperationComplete,IHttpReceiver * InNext=nullptr)
```

AST · строки 36–41

```
37 Инициализирует — : HostEntry(InHostEntry) , OperationComplete(MoveTemp(InOperationComplete)) , Next(InNext)
40 Пустое тело функции.
```

<a id="sym-945369"></a>

## UE::FHttpBenchmarkReceiver::OnCreate

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 44 · function

```
IHttpReceiver * UE::FHttpBenchmarkReceiver::OnCreate(IHttpResponse & Response)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 44–47

```
46 Возвращает this
```

<a id="sym-945370"></a>

## UE::FHttpBenchmarkReceiver::OnComplete

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 49 · function

```
IHttpReceiver * UE::FHttpBenchmarkReceiver::OnComplete(IHttpResponse & Response)
```

AST · строки 49–54

```
51 Вызывает OperationComplete(Response, HostEntry)
53 Возвращает Next
```

<a id="sym-945371"></a>

## UE::FHttpBenchmarkOperation::FHttpBenchmarkOperation

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 65 · prototype

```
UE::FHttpBenchmarkOperation::FHttpBenchmarkOperation(const FHttpBenchmarkOperation &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945372"></a>

## UE::FHttpBenchmarkOperation::operator =

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 66 · prototype

```
FHttpBenchmarkOperation & UE::FHttpBenchmarkOperation::operator =(const FHttpBenchmarkOperation &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945373"></a>

## UE::FHttpBenchmarkOperation::FHttpBenchmarkOperation

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 70 · function

```
UE::FHttpBenchmarkOperation::FHttpBenchmarkOperation(const FStringView InHostEntry,THttpUniquePtr<IHttpRequest> && InRequest,FOnComplete && InOperationComplete)
```

AST · строки 70–77

```
71 Инициализирует — : HostEntry(InHostEntry) , OperationComplete(MoveTemp(InOperationComplete)) , Request(MoveTemp(InRequest)) , Response(nullptr)
76 Вызывает Request->SetUri(WriteToAnsiString<256>(HostEntry, ANSITEXTVIEW("/health/ready")))
```

<a id="sym-945374"></a>

## UE::FHttpBenchmarkOperation::SendAsync

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 79 · function

```
void UE::FHttpBenchmarkOperation::SendAsync()
```

Передаёт управление Request->SendAsync с аргументами this, Response. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Request->SendAsync(this, Response)
```

<a id="sym-945375"></a>

## UE::FHttpBenchmarkOperation::Cancel

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 84 · function

```
void UE::FHttpBenchmarkOperation::Cancel()
```

Передаёт управление Response->Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Response->Cancel()
```

<a id="sym-945376"></a>

## UE::FHttpBenchmarkOperation::OnCreate

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 90 · function

```
IHttpReceiver * UE::FHttpBenchmarkOperation::OnCreate(IHttpResponse & InResponse)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 90–93

```
92 Возвращает this
```

<a id="sym-945377"></a>

## UE::FHttpBenchmarkOperation::OnComplete

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 95 · function

```
IHttpReceiver * UE::FHttpBenchmarkOperation::OnComplete(IHttpResponse & InResponse)
```

AST · строки 95–100

```
97 Вызывает OperationComplete(InResponse, HostEntry)
99 Возвращает nullptr
```

<a id="sym-945378"></a>

## UE::FHttpHostBuilder::AddFromEndpoint

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 110 · function

```
void UE::FHttpHostBuilder::AddFromEndpoint(const FAnsiStringView HostUrl,const FAnsiStringView AccessToken)
```

AST · строки 110–155

```
112 Объявляет — FHttpConnectionPoolParams ConnectionPoolParams;
113 Объявляет — const THttpUniquePtr<IHttpConnectionPool> LocalConnectionPool = IHttpManager::Get().CreateConnectionPool(ConnectionPoolParams);
114 Объявляет — FHttpClientParams DefaultClientParams;
116 Записывает в DefaultClientParams.ConnectTimeoutMs значение 5000
117 Объявляет — THttpUniquePtr<IHttpClient> LocalClient = LocalConnectionPool->CreateClient(DefaultClientParams);
119 Объявляет — FHttpRequestParams RequestParams;
121 Записывает в RequestParams.bIgnoreMaxRequests значение true
123 Объявляет — TArray64<uint8> BodyArray;
124 Объявляет — FHttpByteArrayReceiver PeersReceiver(BodyArray);
126 Объявляет — THttpUniquePtr<IHttpRequest> Request = LocalClient->TryCreateRequest(RequestParams);
128 Если (!AccessToken.IsEmpty())
130   Вызывает Request->AddHeader(ANSITEXTVIEW("Authorization"), WriteToAnsiString<1024>(AccessToken))
132 Вызывает Request->AddHeader(ANSITEXTVIEW("Accept"), ANSITEXTVIEW("application/x-ue-cb"))
133 Объявляет — TAnsiStringBuilder<256> Uri(InPlace, HostUrl, ANSITEXTVIEW("/status/peers"));
134 Вызывает Request->SetUri(Uri)
135 Объявляет — THttpUniquePtr<IHttpResponse> Response;
136 Вызывает Request->Send(&PeersReceiver, Response)
138 Если (Response->GetStatusCode() != 200)
140   Вызывает UE_LOGFMT(LogHttpHostBuilder, Display, "Unsuccessful attempt to fetch hosts by endpoint from host: '{Host}'. Status code was: {Code}", Uri, Response->GetStatusCode())
141   Завершает вызов без значения
144 Объявляет — FSharedBuffer SharedBuffer = MakeSharedBufferFromArray(MoveTemp(BodyArray));
145 Объявляет — FCbObject PeersObject = FCbObject(SharedBuffer);
147 Перебор — for (FCbField Peer : PeersObject["peers"].AsArray())
149   Объявляет — FCbObject PeerObject = Peer.AsObject();
150   Перебор — for (FCbField Endpoint : PeerObject["endpoints"])
152     Вызывает HostCandidates.AddUnique(FString(Endpoint.AsString()))
```

<a id="sym-945379"></a>

## UE::FHttpHostBuilder::GetHostCandidatesString

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 157 · function

```
FString UE::FHttpHostBuilder::GetHostCandidatesString() const
```

AST · строки 157–160

```
159 Возвращает FString::Join(HostCandidates, TEXT(", "))
```

<a id="sym-945380"></a>

## UE::FHttpHostBuilder::AddFromString

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 162 · function

```
void UE::FHttpHostBuilder::AddFromString(const FAnsiStringView HostList)
```

AST · строки 162–168

```
164 Вызывает String::ParseTokens(HostList, ';', [this](FAnsiStringView Host) { this->HostCandidates.Emplace(Host); }, String::EParseTokensOptions::SkipEmpty | String::EParseTokensOptions::Trim)
```

<a id="sym-945381"></a>

## UE::FHttpHostBuilder::AddFromString::__anon1171d2c80102

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 165 · function

```
UE::FHttpHostBuilder::AddFromString::__anon1171d2c80102(FAnsiStringView Host)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Вызывает this->HostCandidates.Emplace(Host)
```

<a id="sym-945382"></a>

## UE::FHttpHostBuilder::AddFromString

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 170 · function

```
void UE::FHttpHostBuilder::AddFromString(const FStringView HostList)
```

AST · строки 170–176

```
172 Вызывает String::ParseTokens(HostList, ';', [this](FStringView Host) { this->HostCandidates.Emplace(Host); }, String::EParseTokensOptions::SkipEmpty | String::EParseTokensOptions::Trim)
```

<a id="sym-945383"></a>

## UE::FHttpHostBuilder::AddFromString::__anon1171d2c80202

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 173 · function

```
UE::FHttpHostBuilder::AddFromString::__anon1171d2c80202(FStringView Host)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [this]
174 Вызывает this->HostCandidates.Emplace(Host)
```

<a id="sym-945384"></a>

## UE::FHttpHostBuilder::ResolveHost

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 178 · function

```
bool UE::FHttpHostBuilder::ResolveHost(double WarningTimeoutSeconds,double TimeoutSeconds,FAnsiStringBuilderBase & OutHost,double & OutLatency)
```

AST · строки 178–206

```
180 Если (HostCandidates.Num() == 0)
183   Возвращает false
186 Если (HostCandidates.Num() == 1)
189   Вызывает OutHost.Reset()
190   Вызывает OutHost.Append(HostCandidates[0])
192   Записывает в OutLatency значение 0.0
193   Возвращает true
196 Объявляет — bool bHostFound = BenchmarkHostList(HostCandidates, WarningTimeoutSeconds, TimeoutSeconds, OutHost, OutLatency);
199 Если (!bHostFound)
201   Вызывает OutHost.Reset()
202   Вызывает OutHost.Append(HostCandidates[0])
203   Записывает в OutLatency значение 0.0
205 Возвращает bHostFound
```

<a id="sym-945385"></a>

## UE::FHttpHostBuilder::BenchmarkHostList

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 208 · function

```
bool UE::FHttpHostBuilder::BenchmarkHostList(TConstArrayView<FString> InHostCandidates,double WarningTimeoutSeconds,double TimeoutSeconds,FAnsiStringBuilderBase & OutHost,double & OutLatency)
```

AST с фрагментами · строки 208–340

```
210 Объявляет — const double StartTime = FPlatformTime::Seconds();
212 Объявляет — const uint32 MaxTotalConnections = InHostCandidates.Num();
213 Объявляет — FHttpConnectionPoolParams ConnectionPoolParams;
214 Записывает в ConnectionPoolParams.MaxConnections значение MaxTotalConnections
215 Записывает в ConnectionPoolParams.MinConnections значение MaxTotalConnections
216 Объявляет — const THttpUniquePtr<IHttpConnectionPool> LocalConnectionPool = IHttpManager::Get().CreateConnectionPool(ConnectionPoolParams);
217 Объявляет — const FHttpClientParams DefaultClientParams;
218 Объявляет — THttpUniquePtr<IHttpClient> LocalClient = LocalConnectionPool->CreateClient(DefaultClientParams);
220 Операция — struct FLatencySortableHost { double Latency; FString Host; }
225 Объявляет — TArray<FLatencySortableHost> SortedHostList;
226 Объявляет — TArray<TUniquePtr<FHttpBenchmarkOperation>> Operations;
228 Объявляет — FMutex Mutex;
229 Объявляет — FManualResetEvent HostBenchmarkDone;
231 Объявляет — std::atomic<int32> FailedBenchmarkAttempts = 0;
232 Объявляет — bool bAllHostsFailed = false;
233 Объявляет — const int32 CountOfBenchmarksToRun = InHostCandidates.Num();
234 Перебор — for (const FString& HostCandidate : InHostCandidates)
237   Объявляет — FHttpRequestParams RequestParams;
239   Записывает в RequestParams.bIgnoreMaxRequests значение true
241   Объявляет — TUniquePtr<FHttpBenchmarkOperation> Operation = MakeUnique<FHttpBenchmarkOperation>(HostCandidate, LocalClient->TryCreateRequest(RequestParams), [&SortedHostList, &Mutex, &HostBenchmarkDone, &FailedBenchmarkAttempts, &bAllHostsFailed, &CountOfBenchmarksToRun](const IHttpResponse& Response, FString& Host) { if (Response.GetStatusCode() != 200) { if (FailedBenchmarkAttempts.fetch_add(1, std::memory_order_relaxed) + 1 == CountOfBenchmarksToRun) { bAllHostsFailed = true; HostBenchmarkDone.Notify(); } return; } // grab stats and store in dictionary, needs to get the response for this const FHttpResponseStats& Stats = Response.GetStats(); FLatencySortableHost HostLatencyRecord; HostLatencyRecord.Latency = Stats.GetLatency(); HostLatencyRecord.Host = Host; { TUniqueLock Lock(Mutex); SortedHostList.Add(HostLatencyRecord); } HostBenchmarkDone.Notify(); });
268   Вызывает Operation->SendAsync()
269   Вызывает Operations.Emplace(MoveTemp(Operation))
271 Объявляет — bool bValidHostFound = HostBenchmarkDone.WaitFor(FMonotonicTimeSpan::FromSeconds(WarningTimeoutSeconds));
274 Если (bAllHostsFailed)
276   Вызывает UE_LOGF(LogHttpHostBuilder, Display, "No valid host found as all benchmark attempts had errors")
278   Вызывает OutHost.Reset()
279   Вызывает OutHost.Append(InHostCandidates[0])
280   Записывает в OutLatency значение 0.0
282   Возвращает false
286 Операция — ON_SCOPE_EXIT { // cancel any outstanding benchmark request for (const TUniquePtr<FHttpBenchmarkOperation>& Operation : Operations) { Operation->Cancel(); } }
294 Если (!bValidHostFound)
297   Вызывает UE_LOGF(LogHttpHostBuilder, Display, "HTTP Benchmarking is slow, continuing to wait to determine ideal host...")
299   Записывает в bValidHostFound значение HostBenchmarkDone.WaitFor(FMonotonicTimeSpan::FromSeconds(TimeoutSeconds))
300   Если (!bValidHostFound)
302     Вызывает UE_LOGF(LogHttpHostBuilder, Display, "No valid host found while benchmarking after timeout was reached")
304     Вызывает OutHost.Reset()
305     Вызывает OutHost.Append(InHostCandidates[0])
306     Записывает в OutLatency значение 0.0
308     Возвращает false
313 Объявляет — TUniqueLock Lock(Mutex);
315 Объявляет — FLatencySortableHost* MinElement = Algo::MinElementBy(SortedHostList, &FLatencySortableHost::Latency);
317 Если (MinElement != nullptr)
319   Вызывает OutHost.Reset()
320   Вызывает OutHost.Append(MinElement->Host)
321   Записывает в OutLatency значение MinElement->Latency
323 Иначе
326   Вызывает OutHost.Reset()
327   Вызывает OutHost.Append(InHostCandidates[0])
328   Записывает в OutLatency значение 0.0
330   Вызывает UE_LOGF(LogHttpHostBuilder, Display, "Failed to determine fastest host option because we had no valid options")
335 Объявляет — const double EndTime = FPlatformTime::Seconds();
336 Объявляет — const double BenchmarkingDuration = EndTime - StartTime;
338 Вызывает UE_LOGF(LogHttpHostBuilder, Display, "Resolved to using host '%s' based on HTTP benchmark with a estimated latency of '%.0fms'. Spent %.0fms doing benchmarking.", *OutHost, OutLatency * 1000, BenchmarkingDuration * 1000)
339 Возвращает true
```

<a id="sym-945386"></a>

## UE::FHttpHostBuilder::BenchmarkHostList::__anon1171d2c80302

Source/Developer/DevHttp/Private/HttpHostBuilder.cpp, строка 242 · function

```
UE::FHttpHostBuilder::BenchmarkHostList::__anon1171d2c80302(const IHttpResponse& Response, FString& Host)
```

Лямбда AST · строки 242–266

```
241 Захват лямбды — [&SortedHostList, &Mutex, &HostBenchmarkDone, &FailedBenchmarkAttempts, &bAllHostsFailed, &CountOfBenchmarksToRun]
243 Если (Response.GetStatusCode() != 200)
245   Если (FailedBenchmarkAttempts.fetch_add(1, std::memory_order_relaxed) + 1 == CountOfBenchmarksToRun)
247     Записывает в bAllHostsFailed значение true
248     Вызывает HostBenchmarkDone.Notify()
251   Завершает вызов без значения
254 Объявляет — const FHttpResponseStats& Stats = Response.GetStats();
256 Объявляет — FLatencySortableHost HostLatencyRecord;
257 Записывает в HostLatencyRecord.Latency значение Stats.GetLatency()
258 Записывает в HostLatencyRecord.Host значение Host
261 Объявляет — TUniqueLock Lock(Mutex);
262 Вызывает SortedHostList.Add(HostLatencyRecord)
265 Вызывает HostBenchmarkDone.Notify()
```

<a id="sym-945387"></a>

## UCookerSettings::PostInitProperties

Source/Developer/DeveloperToolSettings/Classes/CookerSettings.h, строка 94 · prototype

```
UE_API void UCookerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0946.md#sym-945423)

<a id="sym-945388"></a>

## UCookerSettings::PostEditChangeProperty

Source/Developer/DeveloperToolSettings/Classes/CookerSettings.h, строка 96 · prototype

```
UE_API void UCookerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0946.md#sym-945424)

<a id="sym-945389"></a>

## UCookerSettings::OverrideConfigSection

Source/Developer/DeveloperToolSettings/Classes/CookerSettings.h, строка 104 · function

```
void UCookerSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 104–107

```
106 Записывает в InOutSectionName значение TEXT("/Script/UnrealEd.CookerSettings")
```

<a id="sym-945390"></a>

## UPlatformsMenuSettings::GetLaunchOnTargetInfo

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 61 · prototype

```
UE_API const FTargetInfo * UPlatformsMenuSettings::GetLaunchOnTargetInfo() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945433)

Комментарий исходника

```
Gets the current launch on target, checking that it's valid, and the default build target if it is not
```

<a id="sym-945391"></a>

## UPlatformsMenuSettings::GetTargetFlavorForPlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 63 · prototype

```
UE_API FName UPlatformsMenuSettings::GetTargetFlavorForPlatform(FName IniPlatformName) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945429)

<a id="sym-945392"></a>

## UPlatformsMenuSettings::SetTargetFlavorForPlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 64 · prototype

```
UE_API void UPlatformsMenuSettings::SetTargetFlavorForPlatform(FName IniPlatformName,FName TargetFlavorName)
```

[Разбор связанной реализации](symbols-0946.md#sym-945430)

<a id="sym-945393"></a>

## UPlatformsMenuSettings::GetArchitectureForPlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 66 · prototype

```
UE_API FString UPlatformsMenuSettings::GetArchitectureForPlatform(FName IniPlatformName) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945431)

<a id="sym-945394"></a>

## UPlatformsMenuSettings::SetArchitectureForPlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 67 · prototype

```
UE_API void UPlatformsMenuSettings::SetArchitectureForPlatform(FName IniPlatformName,FString ArchitectureName)
```

[Разбор связанной реализации](symbols-0946.md#sym-945432)

<a id="sym-945395"></a>

## UPlatformsMenuSettings::GetBuildTargetInfo

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 69 · prototype

```
UE_API const FTargetInfo * UPlatformsMenuSettings::GetBuildTargetInfo(const FString & TargetName,bool & bOutIsProjectTarget) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945428)

<a id="sym-945396"></a>

## UPlatformsMenuSettings::GetLaunchOnBuildConfiguration

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 71 · prototype

```
UE_API EProjectPackagingBuildConfigurations UPlatformsMenuSettings::GetLaunchOnBuildConfiguration() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945434)

<a id="sym-945397"></a>

## UPlatformsMenuSettings::SetLaunchOnBuildConfiguration

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 72 · prototype

```
UE_API void UPlatformsMenuSettings::SetLaunchOnBuildConfiguration(EProjectPackagingBuildConfigurations BuildConfiguration)
```

[Разбор связанной реализации](symbols-0946.md#sym-945435)

<a id="sym-945398"></a>

## UPlatformsMenuSettings::GetPackageBuildConfiguration

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 74 · prototype

```
UE_API EProjectPackagingBuildConfigurations UPlatformsMenuSettings::GetPackageBuildConfiguration() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945436)

<a id="sym-945399"></a>

## UPlatformsMenuSettings::SetPackageBuildConfiguration

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 75 · prototype

```
UE_API void UPlatformsMenuSettings::SetPackageBuildConfiguration(EProjectPackagingBuildConfigurations BuildConfiguration)
```

[Разбор связанной реализации](symbols-0946.md#sym-945437)

<a id="sym-945400"></a>

## UPlatformsMenuSettings::GetPlatformForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 78 · prototype

```
UE_API FName UPlatformsMenuSettings::GetPlatformForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945438)

Комментарий исходника

```
Returns the IniPlatformName selected for the custom build
```

<a id="sym-945401"></a>

## UPlatformsMenuSettings::SetPlatformForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 79 · prototype

```
UE_API void UPlatformsMenuSettings::SetPlatformForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,FName IniPlatformName)
```

[Разбор связанной реализации](symbols-0946.md#sym-945439)

<a id="sym-945402"></a>

## UPlatformsMenuSettings::GetDeviceIdForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 81 · prototype

```
UE_API FString UPlatformsMenuSettings::GetDeviceIdForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945440)

<a id="sym-945403"></a>

## UPlatformsMenuSettings::SetDeviceIdForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 82 · prototype

```
UE_API void UPlatformsMenuSettings::SetDeviceIdForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-0946.md#sym-945441)

<a id="sym-945404"></a>

## UPlatformsMenuSettings::GetBuildConfigurationForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 84 · prototype

```
UE_API EProjectPackagingBuildConfigurations UPlatformsMenuSettings::GetBuildConfigurationForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945442)

<a id="sym-945405"></a>

## UPlatformsMenuSettings::SetBuildConfigurationForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 85 · prototype

```
UE_API void UPlatformsMenuSettings::SetBuildConfigurationForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,EProjectPackagingBuildConfigurations BuildConfiguration)
```

[Разбор связанной реализации](symbols-0946.md#sym-945443)

<a id="sym-945406"></a>

## UPlatformsMenuSettings::GetBuildTargetForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 87 · prototype

```
UE_API FString UPlatformsMenuSettings::GetBuildTargetForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945444)

<a id="sym-945407"></a>

## UPlatformsMenuSettings::SetBuildTargetForCustomBuild

Source/Developer/DeveloperToolSettings/Classes/Settings/PlatformsMenuSettings.h, строка 88 · prototype

```
UE_API void UPlatformsMenuSettings::SetBuildTargetForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,const FString & TargetName)
```

[Разбор связанной реализации](symbols-0946.md#sym-945445)

<a id="sym-945408"></a>

## FPakOrderFileSpec::FPakOrderFileSpec

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 129 · function

```
FPakOrderFileSpec::FPakOrderFileSpec()
```

AST · строки 129–132

```
130 Инициализирует — : Priority(0)
131 Пустое тело функции.
```

<a id="sym-945409"></a>

## FPakOrderFileSpec::FPakOrderFileSpec

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 134 · function

```
FPakOrderFileSpec::FPakOrderFileSpec(FString InPattern)
```

AST · строки 134–138

```
135 Инициализирует — : Pattern(MoveTemp(InPattern)) , Priority(0)
137 Пустое тело функции.
```

<a id="sym-945410"></a>

## UProjectPackagingSettings::OverrideConfigSection

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 190 · function

```
void UProjectPackagingSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 190–193

```
192 Записывает в InOutSectionName значение TEXT("/Script/UnrealEd.ProjectPackagingSettings")
```

<a id="sym-945411"></a>

## UProjectPackagingSettings::PostInitProperties

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 648 · prototype

```
UE_API void UProjectPackagingSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0946.md#sym-945448)

<a id="sym-945412"></a>

## UProjectPackagingSettings::PostEditChangeProperty

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 650 · prototype

```
UE_API void UProjectPackagingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0946.md#sym-945450)

<a id="sym-945413"></a>

## UProjectPackagingSettings::CanEditChange

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 651 · prototype

```
UE_API bool UProjectPackagingSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945451)

<a id="sym-945414"></a>

## UProjectPackagingSettings::GetValidPackageConfigurations

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 655 · prototype

```
UE_API TArray<EProjectPackagingBuildConfigurations> UProjectPackagingSettings::GetValidPackageConfigurations()
```

[Разбор связанной реализации](symbols-0946.md#sym-945452)

Комментарий исходника

```
Gets a list of all valid packaging configurations for the current project
```

<a id="sym-945415"></a>

## UProjectPackagingSettings::GetBuildTargetInfo

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 658 · prototype

```
UE_API const FTargetInfo * UProjectPackagingSettings::GetBuildTargetInfo() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945454)

Комментарий исходника

```
Gets the current build target, checking that it's valid, and the default build target if it is not
```

<a id="sym-945416"></a>

## UProjectPackagingSettings::LoadSettingsForPlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 661 · function

```
void UProjectPackagingSettings::LoadSettingsForPlatform(FString PlatformName)
```

AST · строки 661–665

```
663 Записывает в ConfigPlatform значение PlatformName
664 Вызывает LoadConfig()
```

<a id="sym-945417"></a>

## UProjectPackagingSettings::GetUseZenStoreEffective

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 667 · function

```
bool UProjectPackagingSettings::GetUseZenStoreEffective() const
```

AST · строки 667–670

```
669 Возвращает bUseZenStore && bUseIoStore
```

<a id="sym-945418"></a>

## UProjectPackagingSettings::GetConfigPlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 672 · function

```
FString UProjectPackagingSettings::GetConfigPlatform() const
```

AST · строки 672–675

```
674 Возвращает ConfigPlatform
```

<a id="sym-945419"></a>

## UProjectPackagingSettings::GetConfigOverridePlatform

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 677 · function

```
const TCHAR * UProjectPackagingSettings::GetConfigOverridePlatform() const
```

AST · строки 677–680

```
679 Возвращает ConfigPlatform.Len() ? *ConfigPlatform : Super::GetConfigOverridePlatform()
```

<a id="sym-945420"></a>

## UProjectPackagingSettings::FixCookingPaths

Source/Developer/DeveloperToolSettings/Classes/Settings/ProjectPackagingSettings.h, строка 684 · prototype

```
UE_API void UProjectPackagingSettings::FixCookingPaths()
```

[Разбор связанной реализации](symbols-0946.md#sym-945449)

Комментарий исходника

```
Fix up cooking paths after they've been edited or laoded
```

<a id="sym-945421"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DeveloperToolSettings/Private/CookerSettings.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCookerSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-945422"></a>

## UCookerSettings::UCookerSettings

Source/Developer/DeveloperToolSettings/Private/CookerSettings.cpp, строка 11 · function

```
UCookerSettings::UCookerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–30

```
12 Инициализирует — : Super(ObjectInitializer) , bEnableCookOnTheSide(false) , bEnableBuildDDCInBackground(false) , bIterativeCookingForLaunchOn(false) , bCookOnTheFlyForLaunchOn(false) , CookProgressDisplayMode(ECookProgressDisplayMode::RemainingPackages) , bIgnoreIniSettingsOutOfDateForIteration(false) , bIgnoreScriptPackagesOutOfDateForIteration(false) , bCompileBlueprintsInDevelopmentMode(true) , BlueprintComponentDataCookingMethod(EBlueprintComponentDataCookingMethod::EnabledBlueprintsOnly) , bAllowCookedDataInEditorBuilds(false) , bCookBlueprintComponentTemplateData(false)
25 Записывает в SectionName значение TEXT("Cooker")
27 Записывает в DefaultASTCQualityBySpeed значение 2
28 Записывает в DefaultASTCQualityBySize значение 3
29 Записывает в DefaultASTCQualityBySizeHQ значение 4
```

<a id="sym-945423"></a>

## UCookerSettings::PostInitProperties

Source/Developer/DeveloperToolSettings/Private/CookerSettings.cpp, строка 32 · function

```
void UCookerSettings::PostInitProperties()
```

AST · строки 32–43

```
34 Вызывает Super::PostInitProperties()
35 Вызывает UObject::UpdateClassesExcludedFromDedicatedServer(ClassesExcludedOnDedicatedServer, ModulesExcludedOnDedicatedServer)
36 Вызывает UObject::UpdateClassesExcludedFromDedicatedClient(ClassesExcludedOnDedicatedClient, ModulesExcludedOnDedicatedClient)
39 Если (bCookBlueprintComponentTemplateData)
41   Записывает в BlueprintComponentDataCookingMethod значение EBlueprintComponentDataCookingMethod::AllBlueprints
```

<a id="sym-945424"></a>

## UCookerSettings::PostEditChangeProperty

Source/Developer/DeveloperToolSettings/Private/CookerSettings.cpp, строка 47 · function

```
void UCookerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 47–90

```
49 Объявляет — static FName NAME_ClassesExcludedOnDedicatedServer = GET_MEMBER_NAME_CHECKED(UCookerSettings, ClassesExcludedOnDedicatedServer);
50 Объявляет — static FName NAME_ClassesExcludedOnDedicatedClient = GET_MEMBER_NAME_CHECKED(UCookerSettings, ClassesExcludedOnDedicatedClient);
52 Объявляет — static FName NAME_ModulesExcludedOnDedicatedServer(TEXT("ModulesExcludedOnDedicatedServer"));
53 Объявляет — static FName NAME_ModulesExcludedOnDedicatedClient(TEXT("ModulesExcludedOnDedicatedClient"));
55 Объявляет — static FName NAME_bCookBlueprintComponentTemplateData = GET_MEMBER_NAME_CHECKED(UCookerSettings, bCookBlueprintComponentTemplateData);
56 Объявляет — static FName NAME_BlueprintComponentDataCookingMethod = GET_MEMBER_NAME_CHECKED(UCookerSettings, BlueprintComponentDataCookingMethod);
58 Если (PropertyChangedEvent.Property)
60   Если (PropertyChangedEvent.Property->GetFName() == NAME_ClassesExcludedOnDedicatedServer || PropertyChangedEvent.Property->GetFName() == NAME_ModulesExcludedOnDedicatedServer)
63     Вызывает UObject::UpdateClassesExcludedFromDedicatedServer(ClassesExcludedOnDedicatedServer, ModulesExcludedOnDedicatedServer)
65   Иначе
65     Если (PropertyChangedEvent.Property->GetFName() == NAME_ClassesExcludedOnDedicatedClient || PropertyChangedEvent.Property->GetFName() == NAME_ModulesExcludedOnDedicatedClient)
68       Вызывает UObject::UpdateClassesExcludedFromDedicatedClient(ClassesExcludedOnDedicatedClient, ModulesExcludedOnDedicatedClient)
70     Иначе
70       Если (bCookBlueprintComponentTemplateData && PropertyChangedEvent.Property->GetFName() == NAME_BlueprintComponentDataCookingMethod)
73         Вызывает UE_LOGF(LogCookerSettings, Warning, "\'%ls\' has been deprecated in favor of \'%ls\', please remove \'%ls\' from %ls", *NAME_bCookBlueprintComponentTemplateData.ToString(), *NAME_BlueprintComponentDataCookingMethod.ToString(), *NAME_bCookBlueprintComponentTemplateData.ToString(), *GetDefaultConfigFilename())
79         Если (const FBoolProperty* OldProperty = FindFieldChecked<FBoolProperty>(GetClass(), NAME_bCookBlueprintComponentTemplateData))
81           Вызывает OldProperty->SetPropertyValue_InContainer(this, false)
82           Вызывает UpdateSinglePropertyInConfigFile(OldProperty, GetDefaultConfigFilename())
85       Иначе
87         Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-945425"></a>

## IMPLEMENT_MODULE

Source/Developer/DeveloperToolSettings/Private/DeveloperToolSettingsModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DeveloperToolSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-945426"></a>

## FindBestTargetInfo

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 15 · prototype

```
const FTargetInfo * FindBestTargetInfo(const FString & TargetName,bool bContentOnlyUsesEngineTargets,bool * bOutIsProjectTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-945427"></a>

## UPlatformsMenuSettings::UPlatformsMenuSettings

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 18 · function

```
UPlatformsMenuSettings::UPlatformsMenuSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-945428"></a>

## UPlatformsMenuSettings::GetBuildTargetInfo

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 24 · function

```
const FTargetInfo * UPlatformsMenuSettings::GetBuildTargetInfo(const FString & TargetName,bool & bOutIsProjectTarget) const
```

Возвращает результат FindBestTargetInfo с аргументами TargetName, true, &bOutIsProjectTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FindBestTargetInfo(TargetName, true, &bOutIsProjectTarget)
```

<a id="sym-945429"></a>

## UPlatformsMenuSettings::GetTargetFlavorForPlatform

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 29 · function

```
FName UPlatformsMenuSettings::GetTargetFlavorForPlatform(FName IniPlatformName) const
```

AST · строки 29–35

```
31 Объявляет — const FName* Value = PerPlatformTargetFlavorName.Find(IniPlatformName);
34 Возвращает Value == nullptr ? IniPlatformName : *Value
```

<a id="sym-945430"></a>

## UPlatformsMenuSettings::SetTargetFlavorForPlatform

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 37 · function

```
void UPlatformsMenuSettings::SetTargetFlavorForPlatform(FName IniPlatformName,FName TargetFlavorName)
```

Передаёт управление PerPlatformTargetFlavorName.Add с аргументами IniPlatformName, TargetFlavorName. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает PerPlatformTargetFlavorName.Add(IniPlatformName, TargetFlavorName)
```

<a id="sym-945431"></a>

## UPlatformsMenuSettings::GetArchitectureForPlatform

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 42 · function

```
FString UPlatformsMenuSettings::GetArchitectureForPlatform(FName IniPlatformName) const
```

AST · строки 42–46

```
44 Объявляет — const FString* Value = PerPlatformArchitecture.Find(IniPlatformName);
45 Возвращает Value == nullptr ? TEXT("") : *Value
```

<a id="sym-945432"></a>

## UPlatformsMenuSettings::SetArchitectureForPlatform

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 48 · function

```
void UPlatformsMenuSettings::SetArchitectureForPlatform(FName IniPlatformName,FString ArchitectureName)
```

Передаёт управление PerPlatformArchitecture.Add с аргументами IniPlatformName, ArchitectureName. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает PerPlatformArchitecture.Add(IniPlatformName, ArchitectureName)
```

<a id="sym-945433"></a>

## UPlatformsMenuSettings::GetLaunchOnTargetInfo

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 53 · function

```
const FTargetInfo * UPlatformsMenuSettings::GetLaunchOnTargetInfo() const
```

Возвращает результат FindBestTargetInfo с аргументами LaunchOnTarget, true, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FindBestTargetInfo(LaunchOnTarget, true, nullptr)
```

<a id="sym-945434"></a>

## UPlatformsMenuSettings::GetLaunchOnBuildConfiguration

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 58 · function

```
EProjectPackagingBuildConfigurations UPlatformsMenuSettings::GetLaunchOnBuildConfiguration() const
```

AST · строки 58–62

```
61 Возвращает LaunchOnBuildConfiguration.IsSet() ? LaunchOnBuildConfiguration.GetValue() : EProjectPackagingBuildConfigurations::PPBC_MAX
```

<a id="sym-945435"></a>

## UPlatformsMenuSettings::SetLaunchOnBuildConfiguration

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 64 · function

```
void UPlatformsMenuSettings::SetLaunchOnBuildConfiguration(EProjectPackagingBuildConfigurations BuildConfiguration)
```

AST · строки 64–75

```
67 Если (BuildConfiguration == EProjectPackagingBuildConfigurations::PPBC_MAX)
69   Вызывает LaunchOnBuildConfiguration.Reset()
71 Иначе
73   Записывает в LaunchOnBuildConfiguration значение BuildConfiguration
```

<a id="sym-945436"></a>

## UPlatformsMenuSettings::GetPackageBuildConfiguration

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 77 · function

```
EProjectPackagingBuildConfigurations UPlatformsMenuSettings::GetPackageBuildConfiguration() const
```

AST · строки 77–81

```
80 Возвращает PackageBuildConfiguration.IsSet() ? PackageBuildConfiguration.GetValue() : EProjectPackagingBuildConfigurations::PPBC_MAX
```

<a id="sym-945437"></a>

## UPlatformsMenuSettings::SetPackageBuildConfiguration

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 83 · function

```
void UPlatformsMenuSettings::SetPackageBuildConfiguration(EProjectPackagingBuildConfigurations BuildConfiguration)
```

AST · строки 83–94

```
86 Если (BuildConfiguration == EProjectPackagingBuildConfigurations::PPBC_MAX)
88   Вызывает PackageBuildConfiguration.Reset()
90 Иначе
92   Записывает в PackageBuildConfiguration значение BuildConfiguration
```

<a id="sym-945438"></a>

## UPlatformsMenuSettings::GetPlatformForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 96 · function

```
FName UPlatformsMenuSettings::GetPlatformForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

AST · строки 96–114

```
98 Объявляет — const FName* IniPlatformName = nullptr;
100 Если (Type == ECustomBuildType::EngineCustomBuilds)
102   Записывает в IniPlatformName значение PerEngineCustomBuildPlatformName.Find(CustomBuildName)
104 Иначе
104   Если (Type == ECustomBuildType::ProjectCustomBuilds)
106     Записывает в IniPlatformName значение PerProjectCustomBuildPlatformName.Find(CustomBuildName)
108   Иначе
110     Вызывает checkNoEntry()
113 Возвращает IniPlatformName == nullptr ? NAME_None : *IniPlatformName
```

<a id="sym-945439"></a>

## UPlatformsMenuSettings::SetPlatformForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 116 · function

```
void UPlatformsMenuSettings::SetPlatformForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,FName IniPlatformName)
```

AST · строки 116–130

```
118 Если (Type == ECustomBuildType::EngineCustomBuilds)
120   Вызывает PerEngineCustomBuildPlatformName.Add(CustomBuildName, IniPlatformName)
122 Иначе
122   Если (Type == ECustomBuildType::ProjectCustomBuilds)
124     Вызывает PerProjectCustomBuildPlatformName.Add(CustomBuildName, IniPlatformName)
126   Иначе
128     Вызывает checkNoEntry()
```

<a id="sym-945440"></a>

## UPlatformsMenuSettings::GetDeviceIdForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 132 · function

```
FString UPlatformsMenuSettings::GetDeviceIdForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

AST · строки 132–150

```
134 Объявляет — const FString* DeviceId = nullptr;
136 Если (Type == ECustomBuildType::EngineCustomBuilds)
138   Записывает в DeviceId значение PerEngineCustomBuildDeviceId.Find(CustomBuildName)
140 Иначе
140   Если (Type == ECustomBuildType::ProjectCustomBuilds)
142     Записывает в DeviceId значение PerProjectCustomBuildDeviceId.Find(CustomBuildName)
144   Иначе
146     Вызывает checkNoEntry()
149 Возвращает DeviceId == nullptr ? FString() : *DeviceId
```

<a id="sym-945441"></a>

## UPlatformsMenuSettings::SetDeviceIdForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 152 · function

```
void UPlatformsMenuSettings::SetDeviceIdForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,const FString & DeviceId)
```

AST · строки 152–166

```
154 Если (Type == ECustomBuildType::EngineCustomBuilds)
156   Вызывает PerEngineCustomBuildDeviceId.Add(CustomBuildName, DeviceId)
158 Иначе
158   Если (Type == ECustomBuildType::ProjectCustomBuilds)
160     Вызывает PerProjectCustomBuildDeviceId.Add(CustomBuildName, DeviceId)
162   Иначе
164     Вызывает checkNoEntry()
```

<a id="sym-945442"></a>

## UPlatformsMenuSettings::GetBuildConfigurationForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 168 · function

```
EProjectPackagingBuildConfigurations UPlatformsMenuSettings::GetBuildConfigurationForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

AST · строки 168–186

```
170 Объявляет — const EProjectPackagingBuildConfigurations* BuildConfiguration = nullptr;
172 Если (Type == ECustomBuildType::EngineCustomBuilds)
174   Записывает в BuildConfiguration значение PerEngineCustomBuildBuildConfiguration.Find(CustomBuildName)
176 Иначе
176   Если (Type == ECustomBuildType::ProjectCustomBuilds)
178     Записывает в BuildConfiguration значение PerProjectCustomBuildBuildConfiguration.Find(CustomBuildName)
180   Иначе
182     Вызывает checkNoEntry()
185 Возвращает BuildConfiguration == nullptr ? EProjectPackagingBuildConfigurations::PPBC_MAX : *BuildConfiguration
```

<a id="sym-945443"></a>

## UPlatformsMenuSettings::SetBuildConfigurationForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 188 · function

```
void UPlatformsMenuSettings::SetBuildConfigurationForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,EProjectPackagingBuildConfigurations BuildConfiguration)
```

AST · строки 188–202

```
190 Если (Type == ECustomBuildType::EngineCustomBuilds)
192   Вызывает PerEngineCustomBuildBuildConfiguration.Add(CustomBuildName, BuildConfiguration)
194 Иначе
194   Если (Type == ECustomBuildType::ProjectCustomBuilds)
196     Вызывает PerProjectCustomBuildBuildConfiguration.Add(CustomBuildName, BuildConfiguration)
198   Иначе
200     Вызывает checkNoEntry()
```

<a id="sym-945444"></a>

## UPlatformsMenuSettings::GetBuildTargetForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 204 · function

```
FString UPlatformsMenuSettings::GetBuildTargetForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName) const
```

AST · строки 204–222

```
206 Объявляет — const FString* TargetName = nullptr;
208 Если (Type == ECustomBuildType::EngineCustomBuilds)
210   Записывает в TargetName значение PerEngineCustomBuildBuildTargetName.Find(CustomBuildName)
212 Иначе
212   Если (Type == ECustomBuildType::ProjectCustomBuilds)
214     Записывает в TargetName значение PerProjectCustomBuildBuildTargetName.Find(CustomBuildName)
216   Иначе
218     Вызывает checkNoEntry()
221 Возвращает TargetName == nullptr ? FString() : *TargetName
```

<a id="sym-945445"></a>

## UPlatformsMenuSettings::SetBuildTargetForCustomBuild

Source/Developer/DeveloperToolSettings/Private/PlatformsMenuSettings.cpp, строка 224 · function

```
void UPlatformsMenuSettings::SetBuildTargetForCustomBuild(ECustomBuildType Type,const FString & CustomBuildName,const FString & TargetName)
```

AST · строки 224–238

```
226 Если (Type == ECustomBuildType::EngineCustomBuilds)
228   Вызывает PerEngineCustomBuildBuildTargetName.Add(CustomBuildName, TargetName)
230 Иначе
230   Если (Type == ECustomBuildType::ProjectCustomBuilds)
232     Вызывает PerProjectCustomBuildBuildTargetName.Add(CustomBuildName, TargetName)
234   Иначе
236     Вызывает checkNoEntry()
```

<a id="sym-945446"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProjectPackagingSettings,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-945447"></a>

## UProjectPackagingSettings::UProjectPackagingSettings

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 29 · function

```
UProjectPackagingSettings::UProjectPackagingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–32

```
30 Инициализирует — : Super(ObjectInitializer)
31 Пустое тело функции.
```

<a id="sym-945448"></a>

## UProjectPackagingSettings::PostInitProperties

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 35 · function

```
void UProjectPackagingSettings::PostInitProperties()
```

AST · строки 35–48

```
37 Вызывает FixCookingPaths()
39 Вызывает Super::PostInitProperties()
41 Если (bUseZenStore && !bUseIoStore)
43   Вызывает UE_LOGF(LogProjectPackagingSettings, Warning, "bUseZenStore is enabled in your project packaging settings while bUseIoStore is disabled. " "This is not a supported combination.  bUseZenStore is being treated as disabled. " "To prevent this warning, either (preferred) set bUseIoStore=True or set bUseZenStore=False" "in your project packaging settings in your DefaultGame.ini")
```

<a id="sym-945449"></a>

## UProjectPackagingSettings::FixCookingPaths

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 50 · function

```
void UProjectPackagingSettings::FixCookingPaths()
```

AST · строки 50–76

```
53 Перебор — for (FDirectoryPath& PathToFix : DirectoriesToAlwaysCook)
55   Если (!PathToFix.Path.IsEmpty() && !PathToFix.Path.StartsWith(TEXT("/"), ESearchCase::CaseSensitive))
57     Записывает в PathToFix.Path значение FString::Printf(TEXT("/Game/%s"), *PathToFix.Path)
61 Перебор — for (FDirectoryPath& PathToFix : DirectoriesToNeverCook)
63   Если (!PathToFix.Path.IsEmpty() && !PathToFix.Path.StartsWith(TEXT("/"), ESearchCase::CaseSensitive))
65     Записывает в PathToFix.Path значение FString::Printf(TEXT("/Game/%s"), *PathToFix.Path)
69 Перебор — for (FDirectoryPath& PathToFix : TestDirectoriesToNotSearch)
71   Если (!PathToFix.Path.IsEmpty() && !PathToFix.Path.StartsWith(TEXT("/"), ESearchCase::CaseSensitive))
73     Записывает в PathToFix.Path значение FString::Printf(TEXT("/Game/%s"), *PathToFix.Path)
```

<a id="sym-945450"></a>

## UProjectPackagingSettings::PostEditChangeProperty

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 79 · function

```
void UProjectPackagingSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 79–168

```
81 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
83 Объявляет — const FName Name = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
91 Если (Name != NAME_None)
93   Вызывает FConfigCacheIni::ClearOtherPlatformConfigs()
96 Если (Name == FName(TEXT("DirectoriesToAlwaysCook")) || Name == FName(TEXT("DirectoriesToNeverCook")) || Name == FName(TEXT("TestDirectoriesToNotSearch")) || Name == NAME_None)
99   Вызывает FixCookingPaths()
101 Иначе
101   Если (Name == FName(TEXT("ForDistribution")))
103     Если (ForDistribution && BuildConfiguration != EProjectPackagingBuildConfigurations::PPBC_Shipping)
105       Записывает в BuildConfiguration значение EProjectPackagingBuildConfigurations::PPBC_Shipping
107       Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UProjectPackagingSettings, BuildConfiguration)), GetDefaultConfigFilename())
110   Иначе
110     Если (Name == FName(TEXT("bGenerateChunks")))
112       Если (bGenerateChunks)
114         Записывает в UsePakFile значение true
117     Иначе
117       Если (Name == FName(TEXT("UsePakFile")))
119         Если (!UsePakFile)
121           Записывает в bGenerateChunks значение false
122           Записывает в bBuildHttpChunkInstallData значение false
125       Иначе
125         Если (Name == FName(TEXT("bBuildHTTPChunkInstallData")))
127           Если (bBuildHttpChunkInstallData)
129             Записывает в UsePakFile значение true
130             Записывает в bGenerateChunks значение true
132             Если (HttpChunkInstallDataDirectory.Path.IsEmpty())
134               Объявляет — auto CloudInstallDir = FPaths::ConvertRelativePathToFull(FPaths::GetPath(FPaths::GetProjectFilePath())) / TEXT("ChunkInstall");
135               Записывает в HttpChunkInstallDataDirectory.Path значение CloudInstallDir
137             Если (HttpChunkInstallDataVersion.IsEmpty())
139               Записывает в HttpChunkInstallDataVersion значение TEXT("release1")
143         Иначе
143           Если (Name == FName((TEXT("ApplocalPrerequisitesDirectory"))))
146             Если (!ApplocalPrerequisitesDirectory.Path.Contains("$("))
149               Объявляет — FString EngineRootedPath = ApplocalPrerequisitesDirectory.Path;
150               Объявляет — FString EnginePath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(FPaths::EngineDir())) + "/";
151               Вызывает FPaths::MakePathRelativeTo(EngineRootedPath, *EnginePath)
152               Если (FPaths::IsRelative(EngineRootedPath))
154                 Записывает в ApplocalPrerequisitesDirectory.Path значение "$(EngineDir)/" + EngineRootedPath
155                 Завершает вызов без значения
158               Объявляет — FString ProjectRootedPath = ApplocalPrerequisitesDirectory.Path;
159               Объявляет — FString ProjectPath = FPaths::ConvertRelativePathToFull(FPaths::GetPath(FPaths::GetProjectFilePath())) + "/";
160               Вызывает FPaths::MakePathRelativeTo(ProjectRootedPath, *ProjectPath)
161               Если (FPaths::IsRelative(EngineRootedPath))
163                 Записывает в ApplocalPrerequisitesDirectory.Path значение "$(ProjectDir)/" + ProjectRootedPath
164                 Завершает вызов без значения
```

<a id="sym-945451"></a>

## UProjectPackagingSettings::CanEditChange

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 170 · function

```
bool UProjectPackagingSettings::CanEditChange(const FProperty * InProperty) const
```

Возвращает результат Super::CanEditChange с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-945452"></a>

## UProjectPackagingSettings::GetValidPackageConfigurations

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 176 · function

```
TArray<EProjectPackagingBuildConfigurations> UProjectPackagingSettings::GetValidPackageConfigurations()
```

AST · строки 176–204

```
179 Объявляет — FProjectStatus ProjectStatus;
180 Объявляет — bool bHasCode = IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) && ProjectStatus.bCodeBasedProject;
181 Объявляет — EProjectType ProjectType = bHasCode ? EProjectType::Code : EProjectType::Content;
184 Объявляет — const TArray<FTargetInfo>* Targets = nullptr;
185 Если (bHasCode)
187   Записывает в Targets значение &(FDesktopPlatformModule::Get()->GetTargetsForCurrentProject())
191 Объявляет — TArray<EProjectPackagingBuildConfigurations> Configurations;
192 Цикл — for (int32 Idx = 0; Idx < (int)EProjectPackagingBuildConfigurations::PPBC_MAX; Idx++)
194   Объявляет — EProjectPackagingBuildConfigurations PackagingConfiguration = (EProjectPackagingBuildConfigurations)Idx;
197   Объявляет — const UProjectPackagingSettings::FConfigurationInfo& Info = UProjectPackagingSettings::ConfigurationInfo[Idx];
198   Если (FInstalledPlatformInfo::Get().IsValid(TOptional<EBuildTargetType>(), TOptional<FString>(), Info.Configuration, ProjectType, EInstalledPlatformState::Downloaded))
200     Вызывает Configurations.Add(PackagingConfiguration)
203 Возвращает Configurations
```

<a id="sym-945453"></a>

## FindBestTargetInfo

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 207 · function

```
const FTargetInfo * FindBestTargetInfo(const FString & TargetName,bool bContentOnlyUsesEngineTargets,bool * bOutIsProjectTarget=nullptr)
```

AST · строки 207–256

```
209 Объявляет — bool bUseEngineTargets = false;
210 Если (bContentOnlyUsesEngineTargets)
213   Объявляет — FProjectStatus ProjectStatus;
214   Записывает в bUseEngineTargets значение !(IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) && ProjectStatus.bCodeBasedProject)
217 Если (bOutIsProjectTarget != nullptr)
219   Записывает в *bOutIsProjectTarget значение !bUseEngineTargets
222 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
223 Объявляет — const TArray<FTargetInfo>& TargetsRef = bUseEngineTargets ? DesktopPlatform->GetTargetsForProject(FString()) : DesktopPlatform->GetTargetsForCurrentProject();
225 Объявляет — const FTargetInfo* DefaultGameTarget = nullptr;
226 Объявляет — const FTargetInfo* DefaultClientTarget = nullptr;
227 Перебор — for (const FTargetInfo& Target : TargetsRef)
229   Если (Target.Name == TargetName)
231     Возвращает &Target
233   Иначе
233     Если (Target.Type == EBuildTargetType::Game && (DefaultGameTarget == nullptr || Target.Name < DefaultGameTarget->Name))
235       Записывает в DefaultGameTarget значение &Target
237     Иначе
237       Если (Target.Type == EBuildTargetType::Client && (DefaultClientTarget == nullptr || Target.Name < DefaultClientTarget->Name))
239         Записывает в DefaultClientTarget значение &Target
244 Если (DefaultGameTarget == nullptr && DefaultClientTarget == nullptr)
246   Вызывает UE_LOGF(LogProjectPackagingSettings, Log, "UProjectPackagingSettings FindBestTargetInfo for '%ls' resulted in null FTargetInfo*.  Listing targets that were searched:", *TargetName)
247   Перебор — for (const FTargetInfo& Target : TargetsRef)
249     Вызывает UE_LOGF(LogProjectPackagingSettings, Log, "  %i %ls", EnumToUnderlyingType(Target.Type), *Target.Name)
251   Вызывает UE_LOGF(LogProjectPackagingSettings, Log, "  End of target list.")
254 Возвращает (DefaultGameTarget != nullptr) ? DefaultGameTarget : DefaultClientTarget
```

<a id="sym-945454"></a>

## UProjectPackagingSettings::GetBuildTargetInfo

Source/Developer/DeveloperToolSettings/Private/ProjectPackagingSettings.cpp, строка 259 · function

```
const FTargetInfo * UProjectPackagingSettings::GetBuildTargetInfo() const
```

Возвращает результат FindBestTargetInfo с аргументами BuildTarget, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает FindBestTargetInfo(BuildTarget, false)
```

<a id="sym-945455"></a>

## FDeviceManagerModule::StartupModule

Source/Developer/DeviceManager/Private/DeviceManagerModule.cpp, строка 32 · function

```
void FDeviceManagerModule::StartupModule()
```

AST · строки 32–49

```
35 Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>(TEXT("TargetDeviceServices"));
37 Записывает в TargetDeviceServiceManager значение TargetDeviceServicesModule.GetDeviceServiceManager()
39 Объявляет — auto& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DeviceManagerTabName, FOnSpawnTab::CreateRaw(this, &FDeviceManagerModule::SpawnDeviceManagerTab)) .SetDisplayName(NSLOCTEXT("FDeviceManagerModule", "DeviceManagerTabTitle", "Device Manager")) .SetTooltipText(NSLOCTEXT("FDeviceManagerModule", "DeviceManagerTooltipText", "View and manage connected devices.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "DeviceDetails.TabIcon"));
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsPlatformsCategory())
46   Ветка препроцессора — #else
47     Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
```

<a id="sym-945456"></a>

## FDeviceManagerModule::ShutdownModule

Source/Developer/DeviceManager/Private/DeviceManagerModule.cpp, строка 51 · function

```
void FDeviceManagerModule::ShutdownModule()
```

AST · строки 51–54

```
53 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DeviceManagerTabName)
```

<a id="sym-945457"></a>

## FDeviceManagerModule::CreateDeviceManager

Source/Developer/DeviceManager/Private/DeviceManagerModule.cpp, строка 60 · function

```
TSharedRef<SWidget> FDeviceManagerModule::CreateDeviceManager(const TSharedRef<ITargetDeviceServiceManager> & DeviceServiceManager,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

Возвращает результат SNew с аргументами SDeviceManager, DeviceServiceManager, ConstructUnderMajorTab, ConstructUnderWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает SNew(SDeviceManager, DeviceServiceManager, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-945458"></a>

## FDeviceManagerModule::SpawnDeviceManagerTab

Source/Developer/DeviceManager/Private/DeviceManagerModule.cpp, строка 73 · function

```
TSharedRef<SDockTab> FDeviceManagerModule::SpawnDeviceManagerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 73–81

```
75 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab);
78 Вызывает DockTab->SetContent(CreateDeviceManager(TargetDeviceServiceManager.ToSharedRef(), DockTab, SpawnTabArgs.GetOwnerWindow()))
80 Возвращает DockTab
```

<a id="sym-945459"></a>

## IMPLEMENT_MODULE

Source/Developer/DeviceManager/Private/DeviceManagerModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FDeviceManagerModule,DeviceManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-945460"></a>

## FDeviceBrowserFilterEntry::FDeviceBrowserFilterEntry

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 23 · function

```
FDeviceBrowserFilterEntry::FDeviceBrowserFilterEntry(FString InPlatformName,FName InPlatformLookup)
```

AST · строки 23–26

```
24 Инициализирует — : PlatformName(InPlatformName) , PlatformLookup(InPlatformLookup)
26 Пустое тело функции.
```

<a id="sym-945461"></a>

## FDeviceBrowserFilter::FilterDeviceService

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 43 · function

```
bool FDeviceBrowserFilter::FilterDeviceService(const TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe> & DeviceService)
```

AST · строки 43–61

```
45 Если (DeviceService.IsValid())
47   Если (DisabledPlatforms.Contains(DeviceService->GetDevicePlatformDisplayName()))
49     Возвращает false
52   Если (DeviceSearchText.IsEmpty())
54     Возвращает true
57   Возвращает (DeviceService->GetDeviceName().Contains(DeviceSearchText.ToString()))
60 Возвращает false
```

<a id="sym-945462"></a>

## FDeviceBrowserFilter::GetServiceCountPerPlatform

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 69 · function

```
int32 FDeviceBrowserFilter::GetServiceCountPerPlatform(const FString & PlatformName) const
```

Возвращает результат PlatformCounters.FindRef с аргументами PlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает PlatformCounters.FindRef(PlatformName)
```

<a id="sym-945463"></a>

## FDeviceBrowserFilter::GetDeviceSearchText

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 79 · function

```
const FText & FDeviceBrowserFilter::GetDeviceSearchText() const
```

Границы Ctags · строки 79–82

```
81 Возвращает DeviceSearchText
```

<a id="sym-945464"></a>

## FDeviceBrowserFilter::GetFilteredPlatforms

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 89 · function

```
const TArray<TSharedPtr<FDeviceBrowserFilterEntry>> & FDeviceBrowserFilter::GetFilteredPlatforms() const
```

Границы Ctags · строки 89–92

```
91 Возвращает PlatformList
```

<a id="sym-945465"></a>

## FDeviceBrowserFilter::IsPlatformEnabled

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 101 · function

```
bool FDeviceBrowserFilter::IsPlatformEnabled(const FString & PlatformName) const
```

AST · строки 101–104

```
103 Возвращает !DisabledPlatforms.Contains(PlatformName)
```

<a id="sym-945466"></a>

## FDeviceBrowserFilter::ResetFilter

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 111 · function

```
void FDeviceBrowserFilter::ResetFilter(const TArray<ITargetDeviceServicePtr> & DeviceServices)
```

AST · строки 111–133

```
113 Вызывает PlatformList.Reset()
114 Вызывает PlatformCounters.Reset()
116 Цикл — for (int32 DeviceServiceIndex = 0; DeviceServiceIndex < DeviceServices.Num(); ++DeviceServiceIndex)
118   Объявляет — const ITargetDeviceServicePtr& DeviceService = DeviceServices[DeviceServiceIndex];
121   Объявляет — const FString Platform = DeviceService->GetDevicePlatformDisplayName();
122   Объявляет — int32& PlatformCounter = PlatformCounters.FindOrAdd(Platform);
124   Если (PlatformCounter == 0)
126     Вызывает PlatformList.Add(MakeShareable(new FDeviceBrowserFilterEntry(Platform, DeviceService->GetDevicePlatformName())))
129   Операция — ++PlatformCounter
132 Вызывает FilterResetEvent.Broadcast()
```

<a id="sym-945467"></a>

## FDeviceBrowserFilter::SetDeviceSearchString

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 140 · function

```
void FDeviceBrowserFilter::SetDeviceSearchString(const FText & SearchText)
```

AST · строки 140–148

```
142 Если (!DeviceSearchText.EqualTo(SearchText))
144   Записывает в DeviceSearchText значение SearchText
146   Вызывает FilterChangedEvent.Broadcast()
```

<a id="sym-945468"></a>

## FDeviceBrowserFilter::SetPlatformEnabled

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 157 · function

```
void FDeviceBrowserFilter::SetPlatformEnabled(const FString & PlatformName,bool Enabled)
```

AST · строки 157–169

```
159 Если (Enabled)
161   Вызывает DisabledPlatforms.Remove(PlatformName)
163 Иначе
165   Вызывает DisabledPlatforms.AddUnique(PlatformName)
168 Вызывает FilterChangedEvent.Broadcast()
```

<a id="sym-945469"></a>

## FDeviceBrowserFilter::DECLARE_EVENT

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 179 · prototype

```
FDeviceBrowserFilter::DECLARE_EVENT(FDeviceBrowserFilter,FOnDeviceBrowserFilterChanged)
```

Явное объявление · строки 179–179

```
Объявляет событие. Аргументы объявления — (FDeviceBrowserFilter,FOnDeviceBrowserFilterChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-945470"></a>

## FDeviceBrowserFilter::OnFilterChanged

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 180 · function

```
FOnDeviceBrowserFilterChanged & FDeviceBrowserFilter::OnFilterChanged()
```

Границы Ctags · строки 180–183

```
182 Возвращает FilterChangedEvent
```

<a id="sym-945471"></a>

## FDeviceBrowserFilter::DECLARE_EVENT

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 191 · prototype

```
FDeviceBrowserFilter::DECLARE_EVENT(FDeviceBrowserFilter,FOnDeviceBrowserFilterReset)
```

Явное объявление · строки 191–191

```
Объявляет событие. Аргументы объявления — (FDeviceBrowserFilter,FOnDeviceBrowserFilterReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-945472"></a>

## FDeviceBrowserFilter::OnFilterReset

Source/Developer/DeviceManager/Private/Models/DeviceBrowserFilter.h, строка 192 · function

```
FOnDeviceBrowserFilterReset & FDeviceBrowserFilter::OnFilterReset()
```

Границы Ctags · строки 192–195

```
194 Возвращает FilterResetEvent
```

<a id="sym-945473"></a>

## FDeviceDetailsCommands::FDeviceDetailsCommands

Source/Developer/DeviceManager/Private/Models/DeviceDetailsCommands.h, строка 25 · function

```
FDeviceDetailsCommands::FDeviceDetailsCommands()
```

AST · строки 25–31

```
26 Инициализирует — : TCommands<FDeviceDetailsCommands>( "DeviceDetails", NSLOCTEXT("Contexts", "DeviceDetails", "Device Details"), NAME_None, FAppStyle::GetAppStyleSetName() )
31 Пустое тело функции.
```

<a id="sym-945474"></a>

## FDeviceDetailsCommands::RegisterCommands

Source/Developer/DeviceManager/Private/Models/DeviceDetailsCommands.h, строка 37 · function

```
void FDeviceDetailsCommands::RegisterCommands()
```

AST · строки 37–51

```
39 Вызывает UI_COMMAND(Claim, "Claim", "Claim the device", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(Release, "Release", "Release the device", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(Remove, "Remove", "Remove the device", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(Share, "Share", "Share the device with other users", EUserInterfaceActionType::ToggleButton, FInputChord())
44 Вызывает UI_COMMAND(Connect, "Connect", "Connect to the device", EUserInterfaceActionType::Button, FInputChord())
45 Вызывает UI_COMMAND(Disconnect, "Disconnect", "Disconnect from the device", EUserInterfaceActionType::Button, FInputChord())
47 Вызывает UI_COMMAND(PowerOff, "Power Off", "Power off the device", EUserInterfaceActionType::Button, FInputChord())
48 Вызывает UI_COMMAND(PowerOffForce, "Power Off (Force)", "Power off the device (forcefully close any running applications)", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(PowerOn, "Power On", "Power on the device", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(Reboot, "Reboot", "Reboot the device", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-945475"></a>

## FDeviceDetailsFeature::FDeviceDetailsFeature

Source/Developer/DeviceManager/Private/Models/DeviceDetailsFeature.h, строка 26 · function

```
FDeviceDetailsFeature::FDeviceDetailsFeature(const FString & InFeatureName,bool InAvailable)
```

AST · строки 26–29

```
27 Инициализирует — : FeatureName(InFeatureName) , Available(InAvailable)
29 Пустое тело функции.
```

<a id="sym-945476"></a>

## FDeviceManagerModel::GetSelectedDeviceService

Source/Developer/DeviceManager/Private/Models/DeviceManagerModel.h, строка 25 · function

```
TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe> FDeviceManagerModel::GetSelectedDeviceService() const
```

AST · строки 25–28

```
27 Возвращает SelectedDeviceService
```

<a id="sym-945477"></a>

## FDeviceManagerModel::SelectDeviceService

Source/Developer/DeviceManager/Private/Models/DeviceManagerModel.h, строка 35 · function

```
void FDeviceManagerModel::SelectDeviceService(const TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe> & DeviceService)
```

AST · строки 35–42

```
37 Если (SelectedDeviceService != DeviceService)
39   Записывает в SelectedDeviceService значение DeviceService
40   Вызывает SelectedDeviceServiceChangedEvent.Broadcast()
```

<a id="sym-945478"></a>

## FDeviceManagerModel::DECLARE_EVENT

Source/Developer/DeviceManager/Private/Models/DeviceManagerModel.h, строка 51 · prototype

```
FDeviceManagerModel::DECLARE_EVENT(FDeviceManagerModel,FOnSelectedDeviceServiceChanged)
```

Явное объявление · строки 51–51

```
Объявляет событие. Аргументы объявления — (FDeviceManagerModel,FOnSelectedDeviceServiceChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-945479"></a>

## FDeviceManagerModel::OnSelectedDeviceServiceChanged

Source/Developer/DeviceManager/Private/Models/DeviceManagerModel.h, строка 52 · function

```
FOnSelectedDeviceServiceChanged & FDeviceManagerModel::OnSelectedDeviceServiceChanged()
```

Границы Ctags · строки 52–55

```
54 Возвращает SelectedDeviceServiceChangedEvent
```

<a id="sym-945480"></a>

## SDeviceApps::~SDeviceApps

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 20 · function

```
SDeviceApps::~SDeviceApps()
```

AST · строки 20–26

```
22 Если (Model.IsValid())
24   Вызывает Model->OnSelectedDeviceServiceChanged().RemoveAll(this)
```

<a id="sym-945481"></a>

## SDeviceApps::Construct

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 33 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceApps::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel)
```

AST · строки 33–125

```
35 Записывает в Model значение InModel
38 Объявляет — auto AppsBoxIsEnabled = [this]() -> bool { ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService(); return (DeviceService.IsValid() && DeviceService->CanStart()); };
44 Объявляет — auto AppListViewGenerateRow = [this](TSharedPtr<FString> Item, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SDeviceAppsAppListRow, OwnerTable); };
49 Объявляет — auto AppListViewSelectionChanged = [this](TSharedPtr<FString> Selection, ESelectInfo::Type SelectInfo) { // @todo };
54 Объявляет — auto SelectDeviceOverlayVisibility = [this]() -> EVisibility { if (Model->GetSelectedDeviceService().IsValid()) { return EVisibility::Hidden; } return EVisibility::Visible; };
64 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) .IsEnabled_Lambda(AppsBoxIsEnabled) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ // applications list SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(AppListView, SListView<TSharedPtr<FString> >) .ListItemsSource(&AppList) .OnGenerateRow_Lambda(AppListViewGenerateRow) .OnSelectionChanged_Lambda(AppListViewSelectionChanged) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("AppListNameColumnHeader", "Name")) + SHeaderRow::Column("Date") .DefaultLabel(LOCTEXT("AppListDeploymentDateColumnHeader", "Date deployed")) + SHeaderRow::Column("Owner") .DefaultLabel(LOCTEXT("AppListOwnerColumnHeader", "Deployed by")) ) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NotificationList.ItemBackground")) .Padding(8.0f) .Visibility_Lambda(SelectDeviceOverlayVisibility) [ SNew(STextBlock) .Text(LOCTEXT("SelectSessionOverlayText", "Please select a device from the Device Browser")) ] ] ]
120 Объявляет — auto ModelSelectedDeviceServiceChanged = [this]() { // @todo };
124 Вызывает Model->OnSelectedDeviceServiceChanged().AddLambda(ModelSelectedDeviceServiceChanged)
```

<a id="sym-945482"></a>

## SDeviceApps::Construct::__anone619a12f0102

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 38 · function

```
bool SDeviceApps::Construct::__anone619a12f0102()
```

Лямбда AST · строки 38–41

```
38 Захват лямбды — [this]
39 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
40 Возвращает (DeviceService.IsValid() && DeviceService->CanStart())
```

<a id="sym-945483"></a>

## SDeviceApps::Construct::__anone619a12f0202

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 44 · function

```
TSharedRef<ITableRow> SDeviceApps::Construct::__anone619a12f0202(TSharedPtr<FString> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — [this]
45 Возвращает SNew(SDeviceAppsAppListRow, OwnerTable)
```

<a id="sym-945484"></a>

## SDeviceApps::Construct::__anone619a12f0302

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 49 · function

```
SDeviceApps::Construct::__anone619a12f0302(TSharedPtr<FString> Selection, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 49–51

```
49 Захват лямбды — [this]
49 Пустое тело функции.
```

<a id="sym-945485"></a>

## SDeviceApps::Construct::__anone619a12f0402

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 54 · function

```
EVisibility SDeviceApps::Construct::__anone619a12f0402()
```

Лямбда AST · строки 54–61

```
54 Захват лямбды — [this]
55 Если (Model->GetSelectedDeviceService().IsValid())
57   Возвращает EVisibility::Hidden
60 Возвращает EVisibility::Visible
```

<a id="sym-945486"></a>

## SDeviceApps::Construct::__anone619a12f0502

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.cpp, строка 120 · function

```
SDeviceApps::Construct::__anone619a12f0502()
```

Лямбда AST · строки 120–122

```
120 Захват лямбды — [this]
120 Пустое тело функции.
```

<a id="sym-945487"></a>

## SDeviceApps::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.h, строка 23 · function

```
SDeviceApps::SLATE_BEGIN_ARGS(SDeviceApps)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-945488"></a>

## SDeviceApps::~SDeviceApps

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.h, строка 29 · prototype

```
SDeviceApps::~SDeviceApps()
```

[Разбор связанной реализации](symbols-0946.md#sym-945480)

Комментарий исходника

```
Destructor.
```

<a id="sym-945489"></a>

## SDeviceApps::Construct

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceApps.h, строка 39 · prototype

```
void SDeviceApps::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
```

<a id="sym-945490"></a>

## SDeviceAppsAppListRow::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceAppsAppListRow.h, строка 29 · function

```
SDeviceAppsAppListRow::SLATE_BEGIN_ARGS(SDeviceAppsAppListRow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-945491"></a>

## SDeviceAppsAppListRow::Construct

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceAppsAppListRow.h, строка 39 · function

```
void SDeviceAppsAppListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 39–42

```
41 Вызывает SMultiColumnTableRow<TSharedPtr<FString> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-945492"></a>

## SDeviceAppsAppListRow::GenerateWidgetForColumn

Source/Developer/DeviceManager/Private/Widgets/Apps/SDeviceAppsAppListRow.h, строка 52 · function

```
TSharedRef<SWidget> SDeviceAppsAppListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 52–86

```
54 Если (ColumnName == TEXT("Date"))
56   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TempDateColumn", "@todo gmp: implement")) ]
64 Иначе
64   Если (ColumnName == TEXT("Name"))
66     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TempNameColumn", "@todo gmp: implement")) ]
74   Иначе
74     Если (ColumnName == TEXT("Owner"))
76       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TempOwnerColumn", "@todo gmp: implement")) ]
85 Возвращает SNullWidget::NullWidget
```

<a id="sym-945493"></a>

## SDeviceBrowser::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 29 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceBrowser::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel,const TSharedRef<ITargetDeviceServiceManager> & InDeviceServiceManager,const TSharedPtr<FUICommandList> & InUICommandList)
```

AST · строки 29–147

```
31 Записывает в DeviceServiceManager значение InDeviceServiceManager
32 Записывает в Filter значение MakeShareable(new FDeviceBrowserFilter())
33 Записывает в Model значение InModel
34 Записывает в NeedsServiceListRefresh значение true
35 Записывает в UICommandList значение InUICommandList
37 Объявляет — auto DeviceServiceListViewContextMenuOpening = [this]() -> TSharedPtr<SWidget> { TArray<TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe>> SelectedDeviceServices = DeviceServiceListView->GetSelectedItems(); if (SelectedDeviceServices.Num() > 0) { return SNew(SDeviceBrowserContextMenu, UICommandList); } return nullptr; };
48 Объявляет — auto DeviceServiceListViewHighlightText = [this]() -> FText { return Filter->GetDeviceSearchText(); };
52 Объявляет — auto DeviceServiceListViewGenerateRow = [=](TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe> DeviceService, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SDeviceBrowserDeviceListRow, OwnerTable) .DeviceService(DeviceService) .HighlightText_Lambda(DeviceServiceListViewHighlightText) .ToolTip(SNew(SDeviceBrowserTooltip, DeviceService.ToSharedRef())); };
59 Объявляет — auto DeviceServiceListViewSelectionChanged = [this](TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe> Selection, ESelectInfo::Type SelectInfo) { Model->SelectDeviceService(Selection); };
63 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ /* SNew(SExpandableArea) .AreaTitle(LOCTEXT("FilterBarAreaTitle", "Device Filter").ToString()) .InitiallyCollapsed(true) .Padding(FMargin(8.0f, 8.0f, 8.0f, 4.0f)) .BodyContent() [*/ // filter bar SNew(SDeviceBrowserFilterBar, Filter.ToSharedRef()) //] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ // device list SAssignNew(DeviceServiceListView, SListView<ITargetDeviceServicePtr>) .ListItemsSource(&DeviceServiceList) .OnContextMenuOpening_Lambda(DeviceServiceListViewContextMenuOpening) .OnGenerateRow_Lambda(DeviceServiceListViewGenerateRow) .OnSelectionChanged_Lambda(DeviceServiceListViewSelectionChanged) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Icon") .DefaultLabel(FText::FromString(TEXT(" "))) .FixedWidth(32.0f) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("DevicesListNameColumnHeader", "Device")) + SHeaderRow::Column("Platform") .DefaultLabel(LOCTEXT("DevicesListPlatformColumnHeader", "Platform")) + SHeaderRow::Column("Status") .DefaultLabel(LOCTEXT("DevicesListStatusColumnHeader", "Status")) .FixedWidth(128.0f) + SHeaderRow::Column("Claimed") .DefaultLabel(LOCTEXT("DevicesListClaimedColumnHeader", "Claimed By")) + SHeaderRow::Column("Share") .DefaultLabel(LOCTEXT("DevicesListShareColumnHeader", "Share")) .FixedWidth(48.0f) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("DeviceAdderAreaTitle", "Add An Unlisted Device")) .InitiallyCollapsed(true) .Padding(FMargin(8.0f, 8.0f, 8.0f, 4.0f)) .BodyContent() [ // device adder SNew(SDeviceBrowserDeviceAdder, InDeviceServiceManager) ] ] ]
143 Вызывает DeviceServiceManager->OnServiceAdded().AddLambda([this](const TSharedRef<ITargetDeviceService, ESPMode::ThreadSafe>& AddedService) { NeedsServiceListRefresh = true; })
144 Вызывает DeviceServiceManager->OnServiceRemoved().AddLambda([this](const TSharedRef<ITargetDeviceService, ESPMode::ThreadSafe>& RemovedService) { NeedsServiceListRefresh = true; })
146 Вызывает Filter->OnFilterChanged().AddLambda([this]() { ReloadDeviceServiceList(false); })
```

<a id="sym-945494"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0102

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 37 · function

```
TSharedPtr<SWidget> SDeviceBrowser::Construct::__anond5ae6acf0102()
```

Лямбда AST · строки 37–46

```
37 Захват лямбды — [this]
38 Объявляет — TArray<TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe>> SelectedDeviceServices = DeviceServiceListView->GetSelectedItems();
40 Если (SelectedDeviceServices.Num() > 0)
42   Возвращает SNew(SDeviceBrowserContextMenu, UICommandList)
45 Возвращает nullptr
```

<a id="sym-945495"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0202

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 48 · function

```
FText SDeviceBrowser::Construct::__anond5ae6acf0202()
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — [this]
49 Возвращает Filter->GetDeviceSearchText()
```

<a id="sym-945496"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0302

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 52 · function

```
TSharedRef<ITableRow> SDeviceBrowser::Construct::__anond5ae6acf0302(TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe> DeviceService, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 52–57

```
52 Захват лямбды — [=]
53 Возвращает SNew(SDeviceBrowserDeviceListRow, OwnerTable) .DeviceService(DeviceService) .HighlightText_Lambda(DeviceServiceListViewHighlightText) .ToolTip(SNew(SDeviceBrowserTooltip, DeviceService.ToSharedRef()))
```

<a id="sym-945497"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0402

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 59 · function

```
SDeviceBrowser::Construct::__anond5ae6acf0402(TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe> Selection, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [this]
60 Вызывает Model->SelectDeviceService(Selection)
```

<a id="sym-945498"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0502

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 143 · function

```
SDeviceBrowser::Construct::__anond5ae6acf0502(const TSharedRef<ITargetDeviceService, ESPMode::ThreadSafe>& AddedService)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Записывает в NeedsServiceListRefresh значение true
```

<a id="sym-945499"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0602

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 144 · function

```
SDeviceBrowser::Construct::__anond5ae6acf0602(const TSharedRef<ITargetDeviceService, ESPMode::ThreadSafe>& RemovedService)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [this]
144 Записывает в NeedsServiceListRefresh значение true
```

<a id="sym-945500"></a>

## SDeviceBrowser::Construct::__anond5ae6acf0702

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 146 · function

```
SDeviceBrowser::Construct::__anond5ae6acf0702()
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [this]
146 Вызывает ReloadDeviceServiceList(false)
```

<a id="sym-945501"></a>

## SDeviceBrowser::Tick

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 151 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 151–159

```
154 Если (NeedsServiceListRefresh)
156   Вызывает ReloadDeviceServiceList(true)
157   Записывает в NeedsServiceListRefresh значение false
```

<a id="sym-945502"></a>

## SDeviceBrowser::ReloadDeviceServiceList

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.cpp, строка 165 · function

```
void SDeviceBrowser::ReloadDeviceServiceList(bool FullyReload)
```

AST · строки 165–191

```
168 Если (FullyReload)
170   Вызывает AvailableDeviceServices.Reset()
172   Вызывает DeviceServiceManager->GetServices(AvailableDeviceServices)
173   Вызывает Filter->ResetFilter(AvailableDeviceServices)
177 Вызывает DeviceServiceList.Reset()
179 Цикл — for (int32 DeviceServiceIndex = 0; DeviceServiceIndex < AvailableDeviceServices.Num(); ++DeviceServiceIndex)
181   Объявляет — const TSharedPtr<ITargetDeviceService, ESPMode::ThreadSafe>& DeviceService = AvailableDeviceServices[DeviceServiceIndex];
183   Если (Filter->FilterDeviceService(DeviceService.ToSharedRef()))
185     Вызывает DeviceServiceList.Add(DeviceService)
190 Вызывает DeviceServiceListView->RequestListRefresh()
```

<a id="sym-945503"></a>

## SDeviceBrowser::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.h, строка 35 · function

```
SDeviceBrowser::SLATE_BEGIN_ARGS(SDeviceBrowser)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-945504"></a>

## SDeviceBrowser::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.h, строка 48 · prototype

```
void SDeviceBrowser::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel,const TSharedRef<ITargetDeviceServiceManager> & InDeviceServiceManager,const TSharedPtr<FUICommandList> & InUICommandList)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
@param InDeviceServiceManager The target device service manager to use.
@param InUICommandList The UI command list to use.
```

<a id="sym-945505"></a>

## SDeviceBrowser::Tick

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.h, строка 54 · prototype

```
void SDeviceBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-945506"></a>

## SDeviceBrowser::ReloadDeviceServiceList

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowser.h, строка 63 · prototype

```
void SDeviceBrowser::ReloadDeviceServiceList(bool FullyReload)
```

[Разбор связанной реализации](symbols-0946.md#sym-945502)

Комментарий исходника

```
Reloads the list of target device services.

@param FullyReload Whether to fully reload the service entries, or only re-apply filtering.
```

<a id="sym-945507"></a>

## SDeviceBrowserContextMenu::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserContextMenu.h, строка 27 · function

```
SDeviceBrowserContextMenu::SLATE_BEGIN_ARGS(SDeviceBrowserContextMenu)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-945508"></a>

## SDeviceBrowserContextMenu::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserContextMenu.h, строка 38 · function

```
void SDeviceBrowserContextMenu::Construct(const FArguments & InArgs,const TSharedPtr<FUICommandList> & InUICommandList)
```

AST · строки 38–49

```
40 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ MakeContextMenu(InUICommandList) ] ]
```

<a id="sym-945509"></a>

## SDeviceBrowserContextMenu::MakeContextMenu

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserContextMenu.h, строка 58 · function

```
TSharedRef<SWidget> SDeviceBrowserContextMenu::MakeContextMenu(const TSharedPtr<FUICommandList> & CommandList)
```

AST · строки 58–91

```
60 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
63 Вызывает MenuBuilder.BeginSection("Ownership", LOCTEXT("OwnershipMenuHeading", "Ownership"))
65 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Claim)
66 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Release)
67 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Share)
68 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Remove)
70 Вызывает MenuBuilder.EndSection()
73 Вызывает MenuBuilder.BeginSection("Connectivity", LOCTEXT("ConnectivityMenuHeading", "Connectivity"))
75 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Connect)
76 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Disconnect)
78 Вызывает MenuBuilder.EndSection()
81 Вызывает MenuBuilder.BeginSection("RemoteControl", LOCTEXT("RemoteControlMenuHeading", "Remote Control"))
83 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().PowerOn)
84 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().PowerOff)
85 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().PowerOffForce)
86 Вызывает MenuBuilder.AddMenuEntry(FDeviceDetailsCommands::Get().Reboot)
88 Вызывает MenuBuilder.EndSection()
90 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-945510"></a>

## SDeviceBrowserDeviceAdder::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 28 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceBrowserDeviceAdder::Construct(const FArguments & InArgs,const TSharedRef<ITargetDeviceServiceManager> & InDeviceServiceManager)
```

AST · строки 28–170

```
30 Записывает в DeviceServiceManager значение InDeviceServiceManager
33 Объявляет — auto AddButtonClicked = [this]() -> FReply { ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(*PlatformComboBox->GetSelectedItem()); check(TargetPlatform); TargetPlatform->GetCustomWidgetCreator()->AddDevice(TargetPlatform->PlatformName(), CustomPlatformWidget); return FReply::Handled(); };
43 Объявляет — auto AddButtonIsEnabled = [this]() -> bool { TSharedPtr<FString> PlatformName = PlatformComboBox->GetSelectedItem(); if (PlatformName.IsValid()) { ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(*PlatformComboBox->GetSelectedItem()); check(TargetPlatform); return TargetPlatform->GetCustomWidgetCreator()->IsAddDeviceInputValid(*PlatformName, CustomPlatformWidget); } return false; };
57 Объявляет — auto PlatformComboBoxContentText = [this]() -> FText { TSharedPtr<FString> SelectedPlatform = PlatformComboBox->GetSelectedItem(); return SelectedPlatform.IsValid() ? FText::FromString(*SelectedPlatform) : LOCTEXT("SelectAPlatform", "Select a Platform"); };
63 Объявляет — auto PlatformComboBoxGenerateWidget = [this](TSharedPtr<FString> Item) -> TSharedRef<SWidget> { const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(**Item); return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SImage) .Image((PlatformInfo) ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*Item)) ]; };
92 Объявляет — auto PlatformComboBoxSelectionChanged = [this](TSharedPtr<FString> StringItem, ESelectInfo::Type SelectInfo) { FString PlatformName = *StringItem; ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName); check(TargetPlatform); // create custom widget for the platform and place it in the panel CustomPlatformWidget = TargetPlatform->GetCustomWidgetCreator()->CreateAddDeviceWidget(PlatformName); CustomPlatformWidgetPanel->SetContent(CustomPlatformWidget.ToSharedRef()); };
105 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) // platform selector + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("PlatformLabel", "Platform:")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SAssignNew(PlatformComboBox, SComboBox<TSharedPtr<FString>>) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&PlatformList) .OnGenerateWidget_Lambda(PlatformComboBoxGenerateWidget) .OnSelectionChanged_Lambda(PlatformComboBoxSelectionChanged) [ SNew(STextBlock) .Text_Lambda(PlatformComboBoxContentText) ] ] ] // custom platform widget + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(CustomPlatformWidgetPanel, SBox) ] // add button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(AddButton, SButton) .ContentPadding(FMargin(9.0, 2.0)) .IsEnabled_Lambda(AddButtonIsEnabled) .Text(LOCTEXT("AddButtonText", "Add")) .OnClicked_Lambda(AddButtonClicked) ] ] ]
169 Вызывает RefreshPlatformList()
```

<a id="sym-945511"></a>

## SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0102

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 33 · function

```
FReply SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0102()
```

Лямбда AST · строки 33–40

```
33 Захват лямбды — [this]
34 Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(*PlatformComboBox->GetSelectedItem());
35 Вызывает check(TargetPlatform)
37 Вызывает TargetPlatform->GetCustomWidgetCreator()->AddDevice(TargetPlatform->PlatformName(), CustomPlatformWidget)
39 Возвращает FReply::Handled()
```

<a id="sym-945512"></a>

## SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0202

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 43 · function

```
bool SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0202()
```

Лямбда AST · строки 43–54

```
43 Захват лямбды — [this]
44 Объявляет — TSharedPtr<FString> PlatformName = PlatformComboBox->GetSelectedItem();
46 Если (PlatformName.IsValid())
48   Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(*PlatformComboBox->GetSelectedItem());
49   Вызывает check(TargetPlatform)
50   Возвращает TargetPlatform->GetCustomWidgetCreator()->IsAddDeviceInputValid(*PlatformName, CustomPlatformWidget)
53 Возвращает false
```

<a id="sym-945513"></a>

## SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0302

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 57 · function

```
FText SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0302()
```

Лямбда AST · строки 57–60

```
57 Захват лямбды — [this]
58 Объявляет — TSharedPtr<FString> SelectedPlatform = PlatformComboBox->GetSelectedItem();
59 Возвращает SelectedPlatform.IsValid() ? FText::FromString(*SelectedPlatform) : LOCTEXT("SelectAPlatform", "Select a Platform")
```

<a id="sym-945514"></a>

## SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0402

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 63 · function

```
TSharedRef<SWidget> SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0402(TSharedPtr<FString> Item)
```

Лямбда AST · строки 63–89

```
63 Захват лямбды — [this]
64 Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(**Item);
66 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SImage) .Image((PlatformInfo) ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*Item)) ]
```

<a id="sym-945515"></a>

## SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0502

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 92 · function

```
SDeviceBrowserDeviceAdder::Construct::__anon986f05bf0502(TSharedPtr<FString> StringItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 92–102

```
92 Захват лямбды — [this]
94 Объявляет — FString PlatformName = *StringItem;
96 Объявляет — ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName);
97 Вызывает check(TargetPlatform)
100 Записывает в CustomPlatformWidget значение TargetPlatform->GetCustomWidgetCreator()->CreateAddDeviceWidget(PlatformName)
101 Вызывает CustomPlatformWidgetPanel->SetContent(CustomPlatformWidget.ToSharedRef())
```

<a id="sym-945516"></a>

## SDeviceBrowserDeviceAdder::RefreshPlatformList

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.cpp, строка 177 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceBrowserDeviceAdder::RefreshPlatformList()
```

AST · строки 177–189

```
179 Объявляет — TArray<ITargetPlatform*> Platforms = GetTargetPlatformManager()->GetTargetPlatforms();
181 Вызывает PlatformList.Reset()
183 Цикл — for (int32 Index = 0; Index < Platforms.Num(); ++Index)
185   Вызывает PlatformList.Add(MakeShareable(new FString(Platforms[Index]->PlatformName())))
188 Вызывает PlatformComboBox->RefreshOptions()
```

<a id="sym-945517"></a>

## SDeviceBrowserDeviceAdder::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.h, строка 26 · function

```
SDeviceBrowserDeviceAdder::SLATE_BEGIN_ARGS(SDeviceBrowserDeviceAdder)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-945518"></a>

## SDeviceBrowserDeviceAdder::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.h, строка 37 · prototype

```
void SDeviceBrowserDeviceAdder::Construct(const FArguments & InArgs,const TSharedRef<ITargetDeviceServiceManager> & InDeviceServiceManager)
```

Комментарий исходника

```
Construct the widget.

@param InArgs The construction arguments.
@param InDeviceManager The target device manager to use.
```

<a id="sym-945519"></a>

## SDeviceBrowserDeviceAdder::RefreshPlatformList

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceAdder.h, строка 42 · prototype

```
void SDeviceBrowserDeviceAdder::RefreshPlatformList()
```

Комментарий исходника

```
Refreshes the list of known platforms.
```

<a id="sym-945520"></a>

## SDeviceBrowserDeviceListRow::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 42 · function

```
SDeviceBrowserDeviceListRow::SLATE_BEGIN_ARGS(SDeviceBrowserDeviceListRow)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-945521"></a>

## SDeviceBrowserDeviceListRow::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 54 · function

```
void SDeviceBrowserDeviceListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 54–63

```
56 Вызывает check(InArgs._DeviceService.IsValid())
58 Записывает в DeviceService значение InArgs._DeviceService
59 Записывает в HighlightText значение InArgs._HighlightText
62 Вызывает SMultiColumnTableRow<TSharedPtr<ITargetDeviceProxy>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-945522"></a>

## SDeviceBrowserDeviceListRow::GenerateWidgetForColumn

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 70 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SDeviceBrowserDeviceListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 70–145

```
72 Если (ColumnName == TEXT("Claimed"))
74   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SDeviceBrowserDeviceListRow::HandleTextColorAndOpacity) .Text(this, &SDeviceBrowserDeviceListRow::HandleClaimedText) ]
83 Иначе
83   Если (ColumnName == TEXT("Icon"))
85     Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(DeviceService->GetDevicePlatformName());
87     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SImage) .Image((PlatformInfo) ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ]
96   Иначе
96     Если (ColumnName == TEXT("Name"))
98       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SDeviceBrowserDeviceListRow::HandleTextColorAndOpacity) .HighlightText(HighlightText) .Text(this, &SDeviceBrowserDeviceListRow::HandleNameText) ]
108     Иначе
108       Если (ColumnName == TEXT("Platform"))
110         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SDeviceBrowserDeviceListRow::HandleTextColorAndOpacity) .Text(FText::FromString(DeviceService->GetDevicePlatformDisplayName())) ]
119       Иначе
119         Если (ColumnName == TEXT("Share"))
121           Возвращает SNew(SBox) .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SDeviceBrowserDeviceListRow::HandleShareCheckBoxIsChecked) .IsEnabled(this, &SDeviceBrowserDeviceListRow::HandleShareCheckBoxIsEnabled) .OnCheckStateChanged(this, &SDeviceBrowserDeviceListRow::HandleShareCheckBoxStateChanged) .ToolTipText(LOCTEXT("ShareCheckBoxToolTip", "Check this box to share this device with other users on the network")) ]
132         Иначе
132           Если (ColumnName == TEXT("Status"))
134             Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SDeviceBrowserDeviceListRow::HandleTextColorAndOpacity) .Text(this, &SDeviceBrowserDeviceListRow::HandleStatusTextBlockText) ]
144 Возвращает SNullWidget::NullWidget
```

<a id="sym-945523"></a>

## SDeviceBrowserDeviceListRow::HandleClaimedText

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 151 · function

```
FText SDeviceBrowserDeviceListRow::HandleClaimedText() const
```

AST · строки 151–161

```
153 Объявляет — FString ClaimUser = DeviceService->GetClaimUser();
155 Если ((ClaimUser == FPlatformProcess::UserName(false)) && !DeviceService->IsRunning())
157   Обновляет ClaimUser операцией += с LOCTEXT("RemotelyHint", " (remotely)").ToString()
160 Возвращает FText::FromString(ClaimUser)
```

<a id="sym-945524"></a>

## SDeviceBrowserDeviceListRow::HandleNameText

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 164 · function

```
FText SDeviceBrowserDeviceListRow::HandleNameText() const
```

AST · строки 164–167

```
166 Возвращает FText::FromString(DeviceService->GetDeviceName())
```

<a id="sym-945525"></a>

## SDeviceBrowserDeviceListRow::HandleShareCheckBoxStateChanged

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 170 · function

```
void SDeviceBrowserDeviceListRow::HandleShareCheckBoxStateChanged(ECheckBoxState NewState)
```

Передаёт управление DeviceService->SetShared с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает DeviceService->SetShared(NewState == ECheckBoxState::Checked)
```

<a id="sym-945526"></a>

## SDeviceBrowserDeviceListRow::HandleShareCheckBoxIsChecked

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 176 · function

```
ECheckBoxState SDeviceBrowserDeviceListRow::HandleShareCheckBoxIsChecked() const
```

AST · строки 176–184

```
178 Если (DeviceService->IsShared())
180   Возвращает ECheckBoxState::Checked
183 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-945527"></a>

## SDeviceBrowserDeviceListRow::HandleShareCheckBoxIsEnabled

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 187 · function

```
bool SDeviceBrowserDeviceListRow::HandleShareCheckBoxIsEnabled() const
```

Возвращает результат DeviceService->IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает DeviceService->IsRunning()
```

<a id="sym-945528"></a>

## SDeviceBrowserDeviceListRow::HandleStatusTextBlockText

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 193 · function

```
FText SDeviceBrowserDeviceListRow::HandleStatusTextBlockText() const
```

AST · строки 193–208

```
195 Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
197 Если (TargetDevice.IsValid())
199   Если (TargetDevice->IsConnected())
201     Возвращает LOCTEXT("StatusConnected", "Connected")
204   Возвращает LOCTEXT("StatusDisconnected", "Disconnected")
207 Возвращает LOCTEXT("StatusUnavailable", "Unavailable")
```

<a id="sym-945529"></a>

## SDeviceBrowserDeviceListRow::HandleTextColorAndOpacity

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserDeviceListRow.h, строка 211 · function

```
FSlateColor SDeviceBrowserDeviceListRow::HandleTextColorAndOpacity() const
```

AST · строки 211–219

```
213 Если (DeviceService->CanStart())
215   Возвращает FSlateColor::UseForeground()
218 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-945530"></a>

## SDeviceBrowserFilterBar::~SDeviceBrowserFilterBar

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 23 · function

```
SDeviceBrowserFilterBar::~SDeviceBrowserFilterBar()
```

AST · строки 23–29

```
25 Если (Filter.IsValid())
27   Вызывает Filter->OnFilterReset().RemoveAll(this)
```

<a id="sym-945531"></a>

## SDeviceBrowserFilterBar::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 36 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceBrowserFilterBar::Construct(const FArguments & InArgs,TSharedRef<FDeviceBrowserFilter> InFilter)
```

AST · строки 36–144

```
38 Записывает в Filter значение InFilter
41 Объявляет — auto FilterReset = [this]() { FilterStringTextBox->SetText(Filter->GetDeviceSearchText()); PlatformListView->RequestListRefresh(); };
47 Объявляет — auto FilterStringTextChanged = [this](const FText& NewText) { Filter->SetDeviceSearchString(NewText); };
52 Объявляет — auto PlatformListViewGenerateRow = [this](TSharedPtr<FDeviceBrowserFilterEntry> PlatformEntry, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformEntry->PlatformLookup); return SNew(STableRow<TSharedPtr<FString> >, OwnerTable) .Content() [ SNew(SCheckBox) .IsChecked_Lambda( [this, PlatformEntry]() -> ECheckBoxState { return Filter->IsPlatformEnabled(PlatformEntry->PlatformName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .Padding(FMargin(6.0, 2.0)) .OnCheckStateChanged_Lambda( [this, PlatformEntry](ECheckBoxState CheckState) { Filter->SetPlatformEnabled(PlatformEntry->PlatformName, CheckState == ECheckBoxState::Checked); } ) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SImage) .Image((PlatformInfo) ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda( [this, PlatformEntry]() -> FText { return FText::Format(LOCTEXT("PlatformListRowFmt", "{0} ({1})"), FText::FromString(PlatformEntry->PlatformName), FText::AsNumber(Filter->GetServiceCountPerPlatform(PlatformEntry->PlatformName))); } ) ] ] ]; };
105 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(6.0f, 0.0f, 6.0f, 0.0f) [ // platform filter SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalBold")) .Text(LOCTEXT("PlatformFiltersComboButtonText", "Platform Filters")) ] .ContentPadding(0.0f) .MenuContent() [ SAssignNew(PlatformListView, SListView<TSharedPtr<FDeviceBrowserFilterEntry> >) .ListItemsSource(&Filter->GetFilteredPlatforms()) .OnGenerateRow_Lambda(PlatformListViewGenerateRow) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) [ // search box SAssignNew(FilterStringTextBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search devices")) .OnTextChanged_Lambda(FilterStringTextChanged) ] ]
143 Вызывает Filter->OnFilterReset().AddLambda(FilterReset)
```

<a id="sym-945532"></a>

## SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0102

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 41 · function

```
SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0102()
```

Лямбда AST · строки 41–44

```
41 Захват лямбды — [this]
42 Вызывает FilterStringTextBox->SetText(Filter->GetDeviceSearchText())
43 Вызывает PlatformListView->RequestListRefresh()
```

<a id="sym-945533"></a>

## SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0202

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 47 · function

```
SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0202(const FText& NewText)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — [this]
48 Вызывает Filter->SetDeviceSearchString(NewText)
```

<a id="sym-945534"></a>

## SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 52 · function

```
TSharedRef<ITableRow> SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302(TSharedPtr<FDeviceBrowserFilterEntry> PlatformEntry, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 52–102

```
52 Захват лямбды — [this]
53 Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformEntry->PlatformLookup);
55 Возвращает SNew(STableRow<TSharedPtr<FString> >, OwnerTable) .Content() [ SNew(SCheckBox) .IsChecked_Lambda( [this, PlatformEntry]() -> ECheckBoxState { return Filter->IsPlatformEnabled(PlatformEntry->PlatformName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .Padding(FMargin(6.0, 2.0)) .OnCheckStateChanged_Lambda( [this, PlatformEntry](ECheckBoxState CheckState) { Filter->SetPlatformEnabled(PlatformEntry->PlatformName, CheckState == ECheckBoxState::Checked); } ) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SImage) .Image((PlatformInfo) ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda( [this, PlatformEntry]() -> FText { return FText::Format(LOCTEXT("PlatformListRowFmt", "{0} ({1})"), FText::FromString(PlatformEntry->PlatformName), FText::AsNumber(Filter->GetServiceCountPerPlatform(PlatformEntry->PlatformName))); } ) ] ] ]
```

<a id="sym-945535"></a>

## SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302::__anon3cc0ceca0402

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 60 · function

```
ECheckBoxState SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302::__anon3cc0ceca0402()
```

Лямбда AST · строки 60–64

```
60 Захват лямбды — [this, PlatformEntry]
61 Возвращает Filter->IsPlatformEnabled(PlatformEntry->PlatformName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-945536"></a>

## SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302::__anon3cc0ceca0502

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 68 · function

```
SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302::__anon3cc0ceca0502(ECheckBoxState CheckState)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — [this, PlatformEntry]
69 Вызывает Filter->SetPlatformEnabled(PlatformEntry->PlatformName, CheckState == ECheckBoxState::Checked)
```

<a id="sym-945537"></a>

## SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302::__anon3cc0ceca0602

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.cpp, строка 95 · function

```
FText SDeviceBrowserFilterBar::Construct::__anon3cc0ceca0302::__anon3cc0ceca0602()
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — [this, PlatformEntry]
96 Возвращает FText::Format(LOCTEXT("PlatformListRowFmt", "{0} ({1})"), FText::FromString(PlatformEntry->PlatformName), FText::AsNumber(Filter->GetServiceCountPerPlatform(PlatformEntry->PlatformName)))
```

<a id="sym-945538"></a>

## SDeviceBrowserFilterBar::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.h, строка 25 · function

```
SDeviceBrowserFilterBar::SLATE_BEGIN_ARGS(SDeviceBrowserFilterBar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-945539"></a>

## SDeviceBrowserFilterBar::SDeviceBrowserFilterBar

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.h, строка 31 · function

```
SDeviceBrowserFilterBar::SDeviceBrowserFilterBar()
```

AST · строки 31–33

```
32 Инициализирует — : Filter(nullptr)
33 Пустое тело функции.
```

<a id="sym-945540"></a>

## SDeviceBrowserFilterBar::~SDeviceBrowserFilterBar

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.h, строка 36 · prototype

```
SDeviceBrowserFilterBar::~SDeviceBrowserFilterBar()
```

[Разбор связанной реализации](symbols-0946.md#sym-945530)

Комментарий исходника

```
Destructor.
```

<a id="sym-945541"></a>

## SDeviceBrowserFilterBar::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserFilterBar.h, строка 46 · prototype

```
void SDeviceBrowserFilterBar::Construct(const FArguments & InArgs,TSharedRef<FDeviceBrowserFilter> InFilter)
```

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InFilter The filter model to use.
```

<a id="sym-945542"></a>

## SDeviceBrowserTooltip::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserTooltip.h, строка 25 · function

```
SDeviceBrowserTooltip::SLATE_BEGIN_ARGS(SDeviceBrowserTooltip)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-945543"></a>

## SDeviceBrowserTooltip::Construct

Source/Developer/DeviceManager/Private/Widgets/Browser/SDeviceBrowserTooltip.h, строка 37 · function

```
void SDeviceBrowserTooltip::Construct(const FArguments & InArgs,const TSharedRef<ITargetDeviceService,ESPMode::ThreadSafe> & InDeviceService)
```

AST · строки 37–47

```
39 Вызывает SToolTip::Construct( SToolTip::FArguments() .Content() [ SNew(SDeviceQuickInfo) .InitialDeviceService(InDeviceService) ] )
```

<a id="sym-945544"></a>

## SDeviceDetails::~SDeviceDetails

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.cpp, строка 25 · function

```
SDeviceDetails::~SDeviceDetails()
```

AST · строки 25–31

```
27 Если (Model.IsValid())
29   Вызывает Model->OnSelectedDeviceServiceChanged().RemoveAll(this)
```

<a id="sym-945545"></a>

## SDeviceDetails::Construct

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.cpp, строка 38 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceDetails::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel)
```

AST · строки 38–190

```
40 Записывает в Model значение InModel
43 Объявляет — auto DetailsBoxVisibility = [this]() -> EVisibility { return Model->GetSelectedDeviceService().IsValid() ? EVisibility::Visible : EVisibility::Hidden; };
50 Объявляет — auto FeatureListGenerateRow = [](TSharedPtr<FDeviceDetailsFeature> Feature, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SDeviceDetailsFeatureListRow, OwnerTable, Feature.ToSharedRef()); //.Style(Style); };
56 Объявляет — auto HandleSelectDeviceOverlayVisibility = [this]() -> EVisibility { return Model->GetSelectedDeviceService().IsValid() ? EVisibility::Hidden : EVisibility::Visible; };
63 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) .Visibility_Lambda(DetailsBoxVisibility) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ // quick info SAssignNew(QuickInfo, SDeviceQuickInfo) ] // custom platform widget + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(CustomPlatformWidgetPanel, SBox) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ // feature list view SAssignNew(FeatureListView, SListView<TSharedPtr<FDeviceDetailsFeature>>) .ListItemsSource(&FeatureList) .OnGenerateRow_Lambda(FeatureListGenerateRow) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Feature") .DefaultLabel(LOCTEXT("FeatureListFeatureColumnHeader", "Feature")) .FillWidth(0.6f) + SHeaderRow::Column("Available") .DefaultLabel(LOCTEXT("FeatureListAvailableColumnHeader", "Available")) .FillWidth(0.4f) ) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NotificationList.ItemBackground")) .Padding(8.0f) .Visibility_Lambda(HandleSelectDeviceOverlayVisibility) [ SNew(STextBlock) .Text(LOCTEXT("SelectSessionOverlayText", "Please select a device from the Device Browser")) ] ] ]
133 Объявляет — auto ModelSelectedDeviceServiceChanged = [this]() { FeatureList.Empty(); ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService(); if (DeviceService.IsValid()) { ITargetDevicePtr TargetDevice = DeviceService->GetDevice(); if (TargetDevice.IsValid()) { const ITargetPlatformSettings& TargetPlatformSettings = TargetDevice->GetPlatformSettings(); const ITargetPlatformControls& TargetPlatformControls = TargetDevice->GetPlatformControls(); // platform features FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("AudioStreaming"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::AudioStreaming)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("DistanceFieldShadows"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::DistanceFieldShadows)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("DistanceFieldAO"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::DistanceFieldAO)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("GrayscaleSRGB"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::GrayscaleSRGB)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("HighQualityLightmaps"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::HighQualityLightmaps)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("LowQualityLightmaps"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::LowQualityLightmaps)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("MultipleGameInstances"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::MultipleGameInstances)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("Packaging"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::Packaging)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("SdkConnectDisconnect"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::SdkConnectDisconnect)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("TextureStreaming"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::TextureStreaming)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("UserCredentials"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::UserCredentials)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("MobileRendering"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::MobileRendering)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("DeferredRendering"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::DeferredRendering)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("LumenGI"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::LumenGI)))); // device features FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("MultiLaunch"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::MultiLaunch)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("PowerOff"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::PowerOff)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("PowerOn"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::PowerOn)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("ProcessSnapshot"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot)))); FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("Reboot"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::Reboot)))); // create custom widget for the platform and place it in the panel TSharedPtr<SWidget> CustomWidget = TargetPlatformControls.GetCustomWidgetCreator()->CreateDeviceInfoWidget(TargetPlatformControls.PlatformName(), TargetDevice); if (CustomWidget) { CustomPlatformWidgetPanel->SetContent(CustomWidget.ToSharedRef()); } else { CustomPlatformWidgetPanel->SetContent(SNullWidget::NullWidget); } } } FeatureListView->RequestListRefresh(); QuickInfo->SetDeviceService(DeviceService); };
189 Вызывает Model->OnSelectedDeviceServiceChanged().AddLambda(ModelSelectedDeviceServiceChanged)
```

<a id="sym-945546"></a>

## SDeviceDetails::Construct::__anonb30830530102

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.cpp, строка 43 · function

```
EVisibility SDeviceDetails::Construct::__anonb30830530102()
```

Лямбда AST · строки 43–47

```
43 Захват лямбды — [this]
44 Возвращает Model->GetSelectedDeviceService().IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-945547"></a>

## SDeviceDetails::Construct::__anonb30830530202

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.cpp, строка 50 · function

```
TSharedRef<ITableRow> SDeviceDetails::Construct::__anonb30830530202(TSharedPtr<FDeviceDetailsFeature> Feature, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 50–53

```
50 Захват лямбды — []
51 Возвращает SNew(SDeviceDetailsFeatureListRow, OwnerTable, Feature.ToSharedRef())
```

<a id="sym-945548"></a>

## SDeviceDetails::Construct::__anonb30830530302

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.cpp, строка 56 · function

```
EVisibility SDeviceDetails::Construct::__anonb30830530302()
```

Лямбда AST · строки 56–60

```
56 Захват лямбды — [this]
57 Возвращает Model->GetSelectedDeviceService().IsValid() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-945549"></a>

## SDeviceDetails::Construct::__anonb30830530402

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.cpp, строка 133 · function

```
SDeviceDetails::Construct::__anonb30830530402()
```

Лямбда AST · строки 133–186

```
133 Захват лямбды — [this]
134 Вызывает FeatureList.Empty()
136 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
138 Если (DeviceService.IsValid())
140   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
142   Если (TargetDevice.IsValid())
144     Объявляет — const ITargetPlatformSettings& TargetPlatformSettings = TargetDevice->GetPlatformSettings();
145     Объявляет — const ITargetPlatformControls& TargetPlatformControls = TargetDevice->GetPlatformControls();
148     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("AudioStreaming"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::AudioStreaming))))
149     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("DistanceFieldShadows"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::DistanceFieldShadows))))
150     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("DistanceFieldAO"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::DistanceFieldAO))))
151     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("GrayscaleSRGB"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::GrayscaleSRGB))))
152     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("HighQualityLightmaps"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::HighQualityLightmaps))))
153     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("LowQualityLightmaps"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::LowQualityLightmaps))))
154     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("MultipleGameInstances"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::MultipleGameInstances))))
155     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("Packaging"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::Packaging))))
156     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("SdkConnectDisconnect"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::SdkConnectDisconnect))))
157     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("TextureStreaming"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::TextureStreaming))))
158     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("UserCredentials"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::UserCredentials))))
159     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("MobileRendering"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::MobileRendering))))
160     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("DeferredRendering"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::DeferredRendering))))
161     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("LumenGI"), TargetPlatformSettings.SupportsFeature(ETargetPlatformFeatures::LumenGI))))
164     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("MultiLaunch"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::MultiLaunch))))
165     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("PowerOff"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::PowerOff))))
166     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("PowerOn"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::PowerOn))))
167     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("ProcessSnapshot"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot))))
168     Вызывает FeatureList.Add(MakeShareable(new FDeviceDetailsFeature(TEXT("Reboot"), TargetDevice->SupportsFeature(ETargetDeviceFeatures::Reboot))))
171     Объявляет — TSharedPtr<SWidget> CustomWidget = TargetPlatformControls.GetCustomWidgetCreator()->CreateDeviceInfoWidget(TargetPlatformControls.PlatformName(), TargetDevice);
172     Если (CustomWidget)
174       Вызывает CustomPlatformWidgetPanel->SetContent(CustomWidget.ToSharedRef())
176     Иначе
178       Вызывает CustomPlatformWidgetPanel->SetContent(SNullWidget::NullWidget)
184 Вызывает FeatureListView->RequestListRefresh()
185 Вызывает QuickInfo->SetDeviceService(DeviceService)
```

<a id="sym-945550"></a>

## SDeviceDetails::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.h, строка 26 · function

```
SDeviceDetails::SLATE_BEGIN_ARGS(SDeviceDetails)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-945551"></a>

## SDeviceDetails::~SDeviceDetails

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.h, строка 32 · prototype

```
SDeviceDetails::~SDeviceDetails()
```

[Разбор связанной реализации](symbols-0946.md#sym-945544)

Комментарий исходника

```
Destructor.
```

<a id="sym-945552"></a>

## SDeviceDetails::Construct

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetails.h, строка 42 · prototype

```
void SDeviceDetails::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel)
```

Комментарий исходника

```
Construct the widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
```

<a id="sym-945553"></a>

## SDeviceDetailsFeatureListRow::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetailsFeatureListRow.h, строка 29 · function

```
SDeviceDetailsFeatureListRow::SLATE_BEGIN_ARGS(SDeviceDetailsFeatureListRow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-945554"></a>

## SDeviceDetailsFeatureListRow::Construct

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetailsFeatureListRow.h, строка 41 · function

```
void SDeviceDetailsFeatureListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FDeviceDetailsFeature> & InFeature)
```

AST · строки 41–49

```
45 Записывает в Feature значение InFeature
48 Вызывает SMultiColumnTableRow<TSharedPtr<FDeviceDetailsFeature>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-945555"></a>

## SDeviceDetailsFeatureListRow::GenerateWidgetForColumn

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetailsFeatureListRow.h, строка 56 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SDeviceDetailsFeatureListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 56–83

```
58 Если (ColumnName == "Available")
60   Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
61   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SDeviceDetailsFeatureListRow::HandleTextColorAndOpacity) .Text(Feature->Available ? CoreTexts.Yes : CoreTexts.No) ]
70 Иначе
70   Если (ColumnName == "Feature")
72     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SDeviceDetailsFeatureListRow::HandleTextColorAndOpacity) .Text(FText::FromString(Feature->FeatureName)) ]
82 Возвращает SNullWidget::NullWidget
```

<a id="sym-945556"></a>

## SDeviceDetailsFeatureListRow::HandleTextColorAndOpacity

Source/Developer/DeviceManager/Private/Widgets/Details/SDeviceDetailsFeatureListRow.h, строка 89 · function

```
FSlateColor SDeviceDetailsFeatureListRow::HandleTextColorAndOpacity() const
```

AST · строки 89–97

```
91 Если (Feature->Available)
93   Возвращает FSlateColor::UseForeground()
96 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-945557"></a>

## SDeviceProcesses::~SDeviceProcesses

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 27 · function

```
SDeviceProcesses::~SDeviceProcesses()
```

AST · строки 27–33

```
29 Если (Model.IsValid())
31   Вызывает Model->OnSelectedDeviceServiceChanged().RemoveAll(this)
```

<a id="sym-945558"></a>

## SDeviceProcesses::Construct

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 40 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceProcesses::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel)
```

AST · строки 40–223

```
42 Записывает в Model значение InModel
43 Записывает в ShowProcessTree значение true
46 Объявляет — auto MessageOverlayText = [this]() -> FText { ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService(); if (DeviceService.IsValid()) { ITargetDevicePtr Device = DeviceService->GetDevice(); if (Device.IsValid() && Device->IsConnected()) { if (Device->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot)) { return FText::GetEmpty(); } return LOCTEXT("ProcessSnapshotsUnsupportedOverlayText", "The selected device does not support process snapshots"); } return LOCTEXT("DeviceUnavailableOverlayText", "The selected device is currently unavailable"); } return LOCTEXT("SelectDeviceOverlayText", "Please select a device from the Device Browser"); };
70 Объявляет — auto MessageOverlayVisibility = [this]() -> EVisibility { ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService(); if (DeviceService.IsValid()) { ITargetDevicePtr Device = DeviceService->GetDevice(); if (Device.IsValid() && Device->IsConnected() && Device->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot)) { return EVisibility::Hidden; } } return EVisibility::Visible; };
87 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) .IsEnabled(this, &SDeviceProcesses::HandleProcessesBoxIsEnabled) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ // process list SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(ProcessTreeView, STreeView<TSharedPtr<FDeviceProcessesProcessTreeNode>>) .OnGenerateRow_Lambda( [](TSharedPtr<FDeviceProcessesProcessTreeNode> Item, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SDeviceProcessesProcessListRow, OwnerTable) .Node(Item); } ) .OnGetChildren_Lambda( [](TSharedPtr<FDeviceProcessesProcessTreeNode> Item, TArray<TSharedPtr<FDeviceProcessesProcessTreeNode>>& OutChildren) { if (Item.IsValid()) { OutChildren = Item->GetChildren(); } } ) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&ProcessList) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("ProcessListNameColumnHeader", "Process Name")) .FillWidth(0.275f) + SHeaderRow::Column("PID") .DefaultLabel(LOCTEXT("ProcessListPidColumnHeader", "PID")) .FillWidth(0.15f) + SHeaderRow::Column("User") .DefaultLabel(LOCTEXT("ProcessListUserColumnHeader", "User")) .FillWidth(0.275f) + SHeaderRow::Column("Threads") .DefaultLabel(LOCTEXT("ProcessListThreadsColumnHeader", "Threads")) .FillWidth(0.15f) + SHeaderRow::Column("Parent") .DefaultLabel(LOCTEXT("ProcessListParentColumnHeader", "Parent PID")) .FillWidth(0.15f) ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(8.0f, 6.0f, 8.0f, 4.0f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SCheckBox) .IsChecked_Lambda( [this]() -> ECheckBoxState { return ShowProcessTree ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged_Lambda( [this](ECheckBoxState NewState) { ShowProcessTree = (NewState == ECheckBoxState::Checked); ReloadProcessList(false); } ) .Padding(FMargin(4.0f, 0.0f)) .ToolTipText(LOCTEXT("ProcessTreeCheckBoxToolTip", "Check this box to display the list of processes as a tree instead of a flat list")) [ SNew(STextBlock) .Text(LOCTEXT("ProcessTreeCheckBoxText", "Show process tree")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SButton) .IsEnabled_Lambda( [this]() -> bool { return (ProcessTreeView->GetNumItemsSelected() > 0); } ) .OnClicked(this, &SDeviceProcesses::HandleTerminateProcessButtonClicked) .Text(LOCTEXT("TerminateProcessButtonText", "Terminate Process")) ] ] ] ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NotificationList.ItemBackground")) .Padding(8.0f) .Visibility_Lambda(MessageOverlayVisibility) [ SNew(STextBlock) .Text_Lambda(MessageOverlayText) ] ] ]
213 Объявляет — auto ModelSelectedDeviceServiceChanged = [this]() { ReloadProcessList(true); };
218 Вызывает Model->OnSelectedDeviceServiceChanged().AddLambda([this]() { })
221 Вызывает ReloadProcessList(true)
222 Вызывает RegisterActiveTimer(2.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SDeviceProcesses::UpdateProcessList))
```

<a id="sym-945559"></a>

## SDeviceProcesses::Construct::__anon47a1ae950102

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 46 · function

```
FText SDeviceProcesses::Construct::__anon47a1ae950102()
```

Лямбда AST · строки 46–67

```
46 Захват лямбды — [this]
47 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
49 Если (DeviceService.IsValid())
51   Объявляет — ITargetDevicePtr Device = DeviceService->GetDevice();
53   Если (Device.IsValid() && Device->IsConnected())
55     Если (Device->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot))
57       Возвращает FText::GetEmpty()
60     Возвращает LOCTEXT("ProcessSnapshotsUnsupportedOverlayText", "The selected device does not support process snapshots")
63   Возвращает LOCTEXT("DeviceUnavailableOverlayText", "The selected device is currently unavailable")
66 Возвращает LOCTEXT("SelectDeviceOverlayText", "Please select a device from the Device Browser")
```

<a id="sym-945560"></a>

## SDeviceProcesses::Construct::__anon47a1ae950202

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 70 · function

```
EVisibility SDeviceProcesses::Construct::__anon47a1ae950202()
```

Лямбда AST · строки 70–84

```
70 Захват лямбды — [this]
71 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
73 Если (DeviceService.IsValid())
75   Объявляет — ITargetDevicePtr Device = DeviceService->GetDevice();
77   Если (Device.IsValid() && Device->IsConnected() && Device->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot))
79     Возвращает EVisibility::Hidden
83 Возвращает EVisibility::Visible
```

<a id="sym-945561"></a>

## SDeviceProcesses::Construct::__anon47a1ae950302

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 107 · function

```
TSharedRef<ITableRow> SDeviceProcesses::Construct::__anon47a1ae950302(TSharedPtr<FDeviceProcessesProcessTreeNode> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 107–110

```
107 Захват лямбды — []
108 Возвращает SNew(SDeviceProcessesProcessListRow, OwnerTable) .Node(Item)
```

<a id="sym-945562"></a>

## SDeviceProcesses::Construct::__anon47a1ae950402

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 113 · function

```
SDeviceProcesses::Construct::__anon47a1ae950402(TSharedPtr<FDeviceProcessesProcessTreeNode> Item, TArray<TSharedPtr<FDeviceProcessesProcessTreeNode>>& OutChildren)
```

Лямбда AST · строки 113–118

```
113 Захват лямбды — []
114 Если (Item.IsValid())
116   Записывает в OutChildren значение Item->GetChildren()
```

<a id="sym-945563"></a>

## SDeviceProcesses::Construct::__anon47a1ae950502

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 163 · function

```
ECheckBoxState SDeviceProcesses::Construct::__anon47a1ae950502()
```

Лямбда AST · строки 163–165

```
163 Захват лямбды — [this]
164 Возвращает ShowProcessTree ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-945564"></a>

## SDeviceProcesses::Construct::__anon47a1ae950602

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 168 · function

```
SDeviceProcesses::Construct::__anon47a1ae950602(ECheckBoxState NewState)
```

Лямбда AST · строки 168–171

```
168 Захват лямбды — [this]
169 Записывает в ShowProcessTree значение (NewState == ECheckBoxState::Checked)
170 Вызывает ReloadProcessList(false)
```

<a id="sym-945565"></a>

## SDeviceProcesses::Construct::__anon47a1ae950702

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 186 · function

```
bool SDeviceProcesses::Construct::__anon47a1ae950702()
```

Лямбда AST · строки 186–188

```
186 Захват лямбды — [this]
187 Возвращает (ProcessTreeView->GetNumItemsSelected() > 0)
```

<a id="sym-945566"></a>

## SDeviceProcesses::Construct::__anon47a1ae950802

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 213 · function

```
SDeviceProcesses::Construct::__anon47a1ae950802()
```

Лямбда AST · строки 213–215

```
213 Захват лямбды — [this]
214 Вызывает ReloadProcessList(true)
```

<a id="sym-945567"></a>

## SDeviceProcesses::Construct::__anon47a1ae950902

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 218 · function

```
SDeviceProcesses::Construct::__anon47a1ae950902()
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [this]
218 Пустое тело функции.
```

<a id="sym-945568"></a>

## SDeviceProcesses::ReloadProcessList

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 230 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceProcesses::ReloadProcessList(bool FullyReload)
```

AST · строки 230–268

```
232 Объявляет — bool Reloaded = false;
234 Если (FullyReload)
236   Вызывает RunningProcesses.Reset()
238   Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
240   Если (DeviceService.IsValid())
242     Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
244     Если (TargetDevice.IsValid())
246       Объявляет — TWeakPtr<SDeviceProcesses> WeakSelf = SharedThis(this);
248       Записывает в Reloaded значение TargetDevice->GetProcessSnapshotAsync([this, WeakSelf](const TArray<FTargetDeviceProcessInfo>& InProcessInfos) { check(IsInGameThread()); TSharedPtr<SDeviceProcesses> SharedSelf = WeakSelf.Pin(); if (!SharedSelf.IsValid()) { //this pointer isn't valid any more return; } RunningProcesses = InProcessInfos; UpdateProcessTree(); })
264 Если (!Reloaded)
266   Вызывает UpdateProcessTree()
```

<a id="sym-945569"></a>

## SDeviceProcesses::ReloadProcessList::__anon47a1ae950a02

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 249 · function

```
SDeviceProcesses::ReloadProcessList::__anon47a1ae950a02(const TArray<FTargetDeviceProcessInfo>& InProcessInfos)
```

Лямбда AST · строки 249–259

```
248 Захват лямбды — [this, WeakSelf]
250 Вызывает check(IsInGameThread())
251 Объявляет — TSharedPtr<SDeviceProcesses> SharedSelf = WeakSelf.Pin();
252 Если (!SharedSelf.IsValid())
255   Завершает вызов без значения
257 Записывает в RunningProcesses значение InProcessInfos
258 Вызывает UpdateProcessTree()
```

<a id="sym-945570"></a>

## SDeviceProcesses::UpdateProcessTree

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 270 · function

```
void SDeviceProcesses::UpdateProcessTree()
```

AST · строки 270–328

```
273 Объявляет — SDeviceProcesses::ProcessMapType NewProcessMap;
275 Цикл — for (int32 ProcessIndex = 0; ProcessIndex < RunningProcesses.Num(); ++ProcessIndex)
277   Объявляет — const FTargetDeviceProcessInfo& ProcessInfo = RunningProcesses[ProcessIndex];
278   Объявляет — TSharedPtr<FDeviceProcessesProcessTreeNode> Node = ProcessMap.FindRef(ProcessInfo.Id);
280   Если (Node.IsValid())
282     Вызывает Node->ClearChildren()
283     Вызывает Node->SetParent(NULL)
285     Вызывает NewProcessMap.Add(ProcessInfo.Id, Node)
287   Иначе
289     Вызывает NewProcessMap.Add(ProcessInfo.Id, MakeShareable(new FDeviceProcessesProcessTreeNode(ProcessInfo)))
293 Записывает в ProcessMap значение NewProcessMap
296 Если (ShowProcessTree)
298   Цикл — for (SDeviceProcesses::ProcessMapType::TConstIterator It(ProcessMap); It; ++It)
300     Объявляет — TSharedPtr<FDeviceProcessesProcessTreeNode> Node = It.Value();
301     Объявляет — TSharedPtr<FDeviceProcessesProcessTreeNode> Parent = ProcessMap.FindRef((int64)Node->GetProcessInfo().ParentId);
303     Если (Parent.IsValid())
305       Вызывает Node->SetParent(Parent)
306       Вызывает Parent->AddChild(Node)
312 Вызывает ProcessList.Reset()
314 Цикл — for (SDeviceProcesses::ProcessMapType::TConstIterator It(ProcessMap); It; ++It)
316   Объявляет — TSharedPtr<FDeviceProcessesProcessTreeNode> Node = It.Value();
318   Если (!Node->GetParent().IsValid())
320     Вызывает ProcessList.Add(Node)
325 Вызывает ProcessTreeView->RequestTreeRefresh()
327 Записывает в LastProcessListRefreshTime значение FDateTime::UtcNow()
```

<a id="sym-945571"></a>

## SDeviceProcesses::UpdateProcessList

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 331 · function

```
EActiveTimerReturnType SDeviceProcesses::UpdateProcessList(double InCurrentTime,float InDeltaTime)
```

AST · строки 331–336

```
333 Вызывает ReloadProcessList(true)
335 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-945572"></a>

## SDeviceProcesses::HandleProcessesBoxIsEnabled

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 342 · function

```
bool SDeviceProcesses::HandleProcessesBoxIsEnabled() const
```

AST · строки 342–354

```
344 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
346 Если (DeviceService.IsValid())
348   Объявляет — ITargetDevicePtr Device = DeviceService->GetDevice();
350   Возвращает (Device.IsValid() && Device->IsConnected() && Device->SupportsFeature(ETargetDeviceFeatures::ProcessSnapshot))
353 Возвращает false
```

<a id="sym-945573"></a>

## SDeviceProcesses::HandleTerminateProcessButtonClicked

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.cpp, строка 357 · function

```
FReply SDeviceProcesses::HandleTerminateProcessButtonClicked()
```

AST с фрагментами · строки 357–399

```
359 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
361 Если (DeviceService.IsValid())
363   Если (FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("TerminateProcessWarning", "Warning: If you terminate a process that is associated with a game or an application, you willl lose any unsaved data. If you end a system process, it might result in an unstable system.")) == EAppReturnType::Ok)
365     Объявляет — TArray<TSharedPtr<FDeviceProcessesProcessTreeNode>> FailedProcesses;
366     Объявляет — TArray<TSharedPtr<FDeviceProcessesProcessTreeNode>> SelectedProcesses = ProcessTreeView->GetSelectedItems();
368     Цикл — for (int32 ProcessIndex = 0; ProcessIndex < SelectedProcesses.Num(); ++ProcessIndex)
370       Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
372       Если (TargetDevice.IsValid())
374         Объявляет — const TSharedPtr<FDeviceProcessesProcessTreeNode>& Process = SelectedProcesses[ProcessIndex];
376         Если (!TargetDevice->TerminateProcess(Process->GetProcessInfo().Id))
378           Вызывает FailedProcesses.Add(Process)
383     Если (FailedProcesses.Num() > 0)
385       Объявляет — FString ProcessInfo;
386       Цикл — for (int32 FailedProcessIndex = 0; FailedProcessIndex < FailedProcesses.Num(); ++FailedProcessIndex)
388         Объявляет — const FTargetDeviceProcessInfo& FailedProcessInfo = FailedProcesses[FailedProcessIndex]->GetProcessInfo();
389         Обновляет ProcessInfo операцией += с FString::Printf(TEXT("%s (PID: %" INT64_FMT ")\n"), *FailedProcessInfo.Name, FailedProcessInfo.Id)
392       Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("FailedToTerminateProcessesMessage", "The following processes could not be terminated.\nYou may not have the required permissions:\n\n{0}"), FText::FromString(ProcessInfo));
393       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
398 Возвращает FReply::Handled()
```

<a id="sym-945574"></a>

## SDeviceProcesses::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 30 · function

```
SDeviceProcesses::SLATE_BEGIN_ARGS(SDeviceProcesses)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-945575"></a>

## SDeviceProcesses::~SDeviceProcesses

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 36 · prototype

```
SDeviceProcesses::~SDeviceProcesses()
```

[Разбор связанной реализации](symbols-0946.md#sym-945557)

Комментарий исходника

```
Destructor.
```

<a id="sym-945576"></a>

## SDeviceProcesses::Construct

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 46 · prototype

```
void SDeviceProcesses::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel)
```

Комментарий исходника

```
Construct the widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
```

<a id="sym-945577"></a>

## SDeviceProcesses::ReloadProcessList

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 57 · prototype

```
void SDeviceProcesses::ReloadProcessList(bool FullyReload)
```

Комментарий исходника

```
Reload the list of processes.

@param FullyReload true reload all entries, false to refresh the existing entries.
```

<a id="sym-945578"></a>

## SDeviceProcesses::UpdateProcessTree

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 59 · prototype

```
void SDeviceProcesses::UpdateProcessTree()
```

[Разбор связанной реализации](symbols-0946.md#sym-945570)

<a id="sym-945579"></a>

## SDeviceProcesses::UpdateProcessList

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 62 · prototype

```
EActiveTimerReturnType SDeviceProcesses::UpdateProcessList(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0946.md#sym-945571)

Комментарий исходника

```
Periodically refreshes the process list.
```

<a id="sym-945580"></a>

## SDeviceProcesses::HandleProcessesBoxIsEnabled

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 67 · prototype

```
bool SDeviceProcesses::HandleProcessesBoxIsEnabled() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945572)

Комментарий исходника

```
Callback for getting the enabled state of the processes panel.
```

<a id="sym-945581"></a>

## SDeviceProcesses::HandleTerminateProcessButtonClicked

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcesses.h, строка 70 · prototype

```
FReply SDeviceProcesses::HandleTerminateProcessButtonClicked()
```

[Разбор связанной реализации](symbols-0946.md#sym-945573)

Комментарий исходника

```
Callback for clicking the 'Terminate Process' button.
```

<a id="sym-945582"></a>

## SDeviceProcessesProcessListRow::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessListRow.h, строка 34 · function

```
SDeviceProcessesProcessListRow::SLATE_BEGIN_ARGS(SDeviceProcessesProcessListRow)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-945583"></a>

## SDeviceProcessesProcessListRow::Construct

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessListRow.h, строка 45 · function

```
void SDeviceProcessesProcessListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 45–50

```
47 Записывает в Node значение InArgs._Node
49 Вызывает SMultiColumnTableRow<TSharedPtr<FDeviceProcessesProcessTreeNode>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-945584"></a>

## SDeviceProcessesProcessListRow::GenerateWidgetForColumn

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessListRow.h, строка 57 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SDeviceProcessesProcessListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 57–134

```
59 Если (ColumnName == TEXT("Name"))
61   Объявляет — TSharedRef<SWidget> ColumnContent = SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Node->GetProcessInfo().Name)) ];
69   Если (OwnerTablePtr.Pin()->GetTableViewMode() == ETableViewMode::Tree)
71     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .AutoWidth() [ ColumnContent ]
87   Иначе
89     Возвращает ColumnContent
92 Иначе
92   Если (ColumnName == TEXT("Parent"))
94     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(Node->GetProcessInfo().ParentId)) ]
102   Иначе
102     Если (ColumnName == TEXT("PID"))
104       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(Node->GetProcessInfo().Id)) ]
112     Иначе
112       Если (ColumnName == TEXT("Threads"))
114         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::AsNumber(Node->GetProcessInfo().Threads.Num())) ]
122       Иначе
122         Если (ColumnName == TEXT("User"))
124           Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Node->GetProcessInfo().UserName)) ]
133 Возвращает SNullWidget::NullWidget
```

<a id="sym-945585"></a>

## FDeviceProcessesProcessTreeNode::FDeviceProcessesProcessTreeNode

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 25 · function

```
FDeviceProcessesProcessTreeNode::FDeviceProcessesProcessTreeNode(const FTargetDeviceProcessInfo & InProcessInfo)
```

AST · строки 25–27

```
26 Инициализирует — : ProcessInfo(InProcessInfo)
27 Пустое тело функции.
```

<a id="sym-945586"></a>

## FDeviceProcessesProcessTreeNode::AddChild

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 37 · function

```
void FDeviceProcessesProcessTreeNode::AddChild(const TSharedPtr<FDeviceProcessesProcessTreeNode> & Child)
```

Передаёт управление Children.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Children.Add(Child)
```

<a id="sym-945587"></a>

## FDeviceProcessesProcessTreeNode::ClearChildren

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 47 · function

```
void FDeviceProcessesProcessTreeNode::ClearChildren()
```

Передаёт управление Children.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Children.Reset()
```

<a id="sym-945588"></a>

## FDeviceProcessesProcessTreeNode::GetChildren

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 58 · function

```
const TArray<TSharedPtr<FDeviceProcessesProcessTreeNode>> & FDeviceProcessesProcessTreeNode::GetChildren()
```

Границы Ctags · строки 58–61

```
60 Возвращает Children
```

<a id="sym-945589"></a>

## FDeviceProcessesProcessTreeNode::GetParent

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 69 · function

```
const TSharedPtr<FDeviceProcessesProcessTreeNode> & FDeviceProcessesProcessTreeNode::GetParent()
```

Границы Ctags · строки 69–72

```
71 Возвращает Parent
```

<a id="sym-945590"></a>

## FDeviceProcessesProcessTreeNode::GetProcessInfo

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 79 · function

```
const FTargetDeviceProcessInfo & FDeviceProcessesProcessTreeNode::GetProcessInfo() const
```

Границы Ctags · строки 79–82

```
81 Возвращает ProcessInfo
```

<a id="sym-945591"></a>

## FDeviceProcessesProcessTreeNode::SetParent

Source/Developer/DeviceManager/Private/Widgets/Processes/SDeviceProcessesProcessTreeNode.h, строка 90 · function

```
void FDeviceProcessesProcessTreeNode::SetParent(const TSharedPtr<FDeviceProcessesProcessTreeNode> & Node)
```

Выполняет присваивание Parent из Node. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в Parent значение Node
```

<a id="sym-945592"></a>

## SDeviceManager::SDeviceManager

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 41 · function

```
SDeviceManager::SDeviceManager()
```

AST · строки 41–43

```
42 Инициализирует — : Model(MakeShareable(new FDeviceManagerModel()))
43 Пустое тело функции.
```

<a id="sym-945593"></a>

## SDeviceManager::Construct

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 49 · function

```
void SDeviceManager::Construct(const FArguments & InArgs,const TSharedRef<ITargetDeviceServiceManager> & InDeviceServiceManager,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 49–148

```
51 Записывает в DeviceServiceManager значение InDeviceServiceManager
54 Вызывает FDeviceDetailsCommands::Register()
55 Записывает в UICommandList значение MakeShareable(new FUICommandList)
56 Вызывает BindCommands()
59 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
60 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("DeviceManagerMenuGroupName", "Device Manager"));
61 Вызывает TabManager->SetAllowWindowMenuBar(true)
63 Вызывает TabManager->RegisterTabSpawner(DeviceBrowserTabId, FOnSpawnTab::CreateRaw(this, &SDeviceManager::HandleTabManagerSpawnTab, DeviceBrowserTabId)) .SetDisplayName(LOCTEXT("DeviceBrowserTabTitle", "Device Browser")) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings")) .SetGroup(AppMenuGroup)
68 Вызывает TabManager->RegisterTabSpawner(DeviceDetailsTabId, FOnSpawnTab::CreateRaw(this, &SDeviceManager::HandleTabManagerSpawnTab, DeviceDetailsTabId)) .SetDisplayName(LOCTEXT("DeviceDetailsTabTitle", "Device Details")) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings")) .SetGroup(AppMenuGroup)
73 Вызывает TabManager->RegisterTabSpawner(DeviceAppsTabId, FOnSpawnTab::CreateRaw(this, &SDeviceManager::HandleTabManagerSpawnTab, DeviceAppsTabId)) .SetDisplayName(LOCTEXT("DeviceAppsTabTitle", "Deployed Apps")) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings")) .SetGroup(AppMenuGroup)
78 Вызывает TabManager->RegisterTabSpawner(DeviceProcessesTabId, FOnSpawnTab::CreateRaw(this, &SDeviceManager::HandleTabManagerSpawnTab, DeviceProcessesTabId)) .SetDisplayName(LOCTEXT("DeviceProcessesTabTitle", "Running Processes")) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings")) .SetGroup(AppMenuGroup)
83 Вызывает TabManager->RegisterTabSpawner(DeviceToolbarTabId, FOnSpawnTab::CreateRaw(this, &SDeviceManager::HandleTabManagerSpawnTab, DeviceToolbarTabId)) .SetDisplayName(LOCTEXT("DeviceToolbarTabTitle", "Toolbar")) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings")) .SetGroup(AppMenuGroup)
89 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("DeviceManagerLayout_v1.1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(DeviceToolbarTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->AddTab(DeviceBrowserTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.5f) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.5f) ->Split ( FTabManager::NewStack() ->AddTab(DeviceAppsTabId, ETabState::ClosedTab) ->AddTab(DeviceProcessesTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.75f) ) ->Split ( FTabManager::NewStack() ->AddTab(DeviceDetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.25f) ) ) );
129 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
131 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SDeviceManager::FillWindowMenu, TabManager), "Window" )
138 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
141 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ]
147 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
```

<a id="sym-945594"></a>

## SDeviceManager::BindCommands

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 154 · function

```
void SDeviceManager::BindCommands()
```

AST · строки 154–211

```
156 Объявляет — const FDeviceDetailsCommands& Commands = FDeviceDetailsCommands::Get();
159 Вызывает UICommandList->MapAction( Commands.Claim, FExecuteAction::CreateSP(this, &SDeviceManager::HandleClaimActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleClaimActionCanExecute))
164 Вызывает UICommandList->MapAction( Commands.Release, FExecuteAction::CreateSP(this, &SDeviceManager::HandleReleaseActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleReleaseActionCanExecute))
169 Вызывает UICommandList->MapAction( Commands.Remove, FExecuteAction::CreateSP(this, &SDeviceManager::HandleRemoveActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleRemoveActionCanExecute))
174 Вызывает UICommandList->MapAction( Commands.Share, FExecuteAction::CreateSP(this, &SDeviceManager::HandleShareActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleShareActionCanExecute), FIsActionChecked::CreateSP(this, &SDeviceManager::HandleShareActionIsChecked))
181 Вызывает UICommandList->MapAction( Commands.Connect, FExecuteAction::CreateSP(this, &SDeviceManager::HandleConnectActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleConnectActionCanExecute))
186 Вызывает UICommandList->MapAction( Commands.Disconnect, FExecuteAction::CreateSP(this, &SDeviceManager::HandleDisconnectActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleDisconnectActionCanExecute))
192 Вызывает UICommandList->MapAction( Commands.PowerOff, FExecuteAction::CreateSP(this, &SDeviceManager::HandlePowerOffActionExecute, false), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandlePowerOffActionCanExecute))
197 Вызывает UICommandList->MapAction( Commands.PowerOffForce, FExecuteAction::CreateSP(this, &SDeviceManager::HandlePowerOffActionExecute, true), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandlePowerOffActionCanExecute))
202 Вызывает UICommandList->MapAction( Commands.PowerOn, FExecuteAction::CreateSP(this, &SDeviceManager::HandlePowerOnActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandlePowerOnActionCanExecute))
207 Вызывает UICommandList->MapAction( Commands.Reboot, FExecuteAction::CreateSP(this, &SDeviceManager::HandleRebootActionExecute), FCanExecuteAction::CreateSP(this, &SDeviceManager::HandleRebootActionCanExecute))
```

<a id="sym-945595"></a>

## SDeviceManager::FillWindowMenu

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 214 · function

```
void SDeviceManager::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

AST · строки 214–226

```
216 Если (!TabManager.IsValid())
218   Завершает вызов без значения
221 Ветка препроцессора — #if !WITH_EDITOR
222   Вызывает FGlobalTabmanager::Get()->PopulateTabSpawnerMenu(MenuBuilder, WorkspaceMenu::GetMenuStructure().GetStructureRoot())
225 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-945596"></a>

## SDeviceManager::ValidateDeviceAction

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 229 · function

```
bool SDeviceManager::ValidateDeviceAction(const ITargetDeviceRef & Device) const
```

AST · строки 229–240

```
232 Если (Device->GetName() != FPlatformProcess::ComputerName())
234   Возвращает true
237 Объявляет — int32 DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("LocalHostDialogPrompt", "WARNING: This device represents your local computer.\n\nAre you sure you want to proceed?"));
239 Возвращает (DialogResult == EAppReturnType::Yes)
```

<a id="sym-945597"></a>

## SDeviceManager::HandleClaimActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 246 · function

```
bool SDeviceManager::HandleClaimActionCanExecute()
```

AST · строки 246–251

```
248 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
250 Возвращает (DeviceService.IsValid() && !DeviceService->IsRunning() && DeviceService->GetClaimUser().IsEmpty())
```

<a id="sym-945598"></a>

## SDeviceManager::HandleClaimActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 254 · function

```
void SDeviceManager::HandleClaimActionExecute()
```

AST · строки 254–262

```
256 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
258 Если (DeviceService.IsValid())
260   Вызывает DeviceService->Start()
```

<a id="sym-945599"></a>

## SDeviceManager::HandleConnectActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 265 · function

```
bool SDeviceManager::HandleConnectActionCanExecute()
```

AST · строки 265–280

```
267 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
269 Если (DeviceService.IsValid())
271   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
273   Если (TargetDevice.IsValid() && TargetDevice->GetPlatformSettings().SupportsFeature(ETargetPlatformFeatures::SdkConnectDisconnect))
275     Возвращает !TargetDevice->IsConnected()
279 Возвращает false
```

<a id="sym-945600"></a>

## SDeviceManager::HandleConnectActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 283 · function

```
void SDeviceManager::HandleConnectActionExecute()
```

AST · строки 283–299

```
285 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
287 Если (DeviceService.IsValid())
289   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
291   Если (TargetDevice.IsValid())
293     Если (!TargetDevice->Connect())
295       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DeviceConnectFailedMessage", "Unable to connect to the device. Please make sure that it is powered on!"))
```

<a id="sym-945601"></a>

## SDeviceManager::HandleDisconnectActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 302 · function

```
bool SDeviceManager::HandleDisconnectActionCanExecute()
```

AST · строки 302–317

```
304 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
306 Если (DeviceService.IsValid())
308   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
310   Если (TargetDevice.IsValid() && TargetDevice->GetPlatformSettings().SupportsFeature(ETargetPlatformFeatures::SdkConnectDisconnect))
312     Возвращает TargetDevice->IsConnected()
316 Возвращает false
```

<a id="sym-945602"></a>

## SDeviceManager::HandleDisconnectActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 320 · function

```
void SDeviceManager::HandleDisconnectActionExecute()
```

AST · строки 320–333

```
322 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
324 Если (DeviceService.IsValid())
326   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
328   Если (TargetDevice.IsValid())
330     Вызывает TargetDevice->Disconnect()
```

<a id="sym-945603"></a>

## SDeviceManager::HandlePowerOffActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 336 · function

```
bool SDeviceManager::HandlePowerOffActionCanExecute()
```

AST · строки 336–351

```
338 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
340 Если (DeviceService.IsValid())
342   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
344   Если (TargetDevice.IsValid())
346     Возвращает (TargetDevice->IsConnected() && TargetDevice->SupportsFeature(ETargetDeviceFeatures::PowerOff))
350 Возвращает false
```

<a id="sym-945604"></a>

## SDeviceManager::HandlePowerOffActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 354 · function

```
void SDeviceManager::HandlePowerOffActionExecute(bool Force)
```

AST · строки 354–367

```
356 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
358 Если (DeviceService.IsValid())
360   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
362   Если (TargetDevice.IsValid() && ValidateDeviceAction(TargetDevice.ToSharedRef()))
364     Вызывает TargetDevice->PowerOff(Force)
```

<a id="sym-945605"></a>

## SDeviceManager::HandlePowerOnActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 370 · function

```
bool SDeviceManager::HandlePowerOnActionCanExecute()
```

AST · строки 370–385

```
372 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
374 Если (DeviceService.IsValid())
376   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
378   Если (TargetDevice.IsValid())
380     Возвращает (TargetDevice->SupportsFeature(ETargetDeviceFeatures::PowerOn))
384 Возвращает false
```

<a id="sym-945606"></a>

## SDeviceManager::HandlePowerOnActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 388 · function

```
void SDeviceManager::HandlePowerOnActionExecute()
```

AST · строки 388–401

```
390 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
392 Если (DeviceService.IsValid())
394   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
396   Если (TargetDevice.IsValid())
398     Вызывает TargetDevice->PowerOn()
```

<a id="sym-945607"></a>

## SDeviceManager::HandleRebootActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 404 · function

```
bool SDeviceManager::HandleRebootActionCanExecute()
```

AST · строки 404–419

```
406 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
408 Если (DeviceService.IsValid())
410   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
412   Если (TargetDevice.IsValid())
414     Возвращает (TargetDevice->IsConnected() && TargetDevice->SupportsFeature(ETargetDeviceFeatures::Reboot))
418 Возвращает false
```

<a id="sym-945608"></a>

## SDeviceManager::HandleRebootActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 422 · function

```
void SDeviceManager::HandleRebootActionExecute()
```

AST · строки 422–435

```
424 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
426 Если (DeviceService.IsValid())
428   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
430   Если (TargetDevice.IsValid() && ValidateDeviceAction(TargetDevice.ToSharedRef()))
432     Вызывает TargetDevice->Reboot(true)
```

<a id="sym-945609"></a>

## SDeviceManager::HandleReleaseActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 438 · function

```
bool SDeviceManager::HandleReleaseActionCanExecute()
```

AST · строки 438–443

```
440 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
442 Возвращает (DeviceService.IsValid() && DeviceService->IsRunning())
```

<a id="sym-945610"></a>

## SDeviceManager::HandleReleaseActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 446 · function

```
void SDeviceManager::HandleReleaseActionExecute()
```

AST · строки 446–454

```
448 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
450 Если (DeviceService.IsValid())
452   Вызывает DeviceService->Stop()
```

<a id="sym-945611"></a>

## SDeviceManager::HandleRemoveActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 457 · function

```
bool SDeviceManager::HandleRemoveActionCanExecute()
```

AST · строки 457–463

```
459 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
462 Возвращает (DeviceService.IsValid() && !DeviceService->GetDevice().IsValid())
```

<a id="sym-945612"></a>

## SDeviceManager::HandleRemoveActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 466 · function

```
void SDeviceManager::HandleRemoveActionExecute()
```

AST · строки 466–474

```
468 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
470 Если (DeviceService.IsValid())
472   Вызывает DeviceServiceManager->RemoveStartupService(DeviceService->GetDeviceName())
```

<a id="sym-945613"></a>

## SDeviceManager::HandleShareActionIsChecked

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 477 · function

```
bool SDeviceManager::HandleShareActionIsChecked()
```

AST · строки 477–482

```
479 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
481 Возвращает (DeviceService.IsValid() && DeviceService->IsShared())
```

<a id="sym-945614"></a>

## SDeviceManager::HandleShareActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 485 · function

```
void SDeviceManager::HandleShareActionExecute()
```

AST · строки 485–493

```
487 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
489 Если (DeviceService.IsValid() && DeviceService->IsRunning())
491   Вызывает DeviceService->SetShared(!DeviceService->IsShared())
```

<a id="sym-945615"></a>

## SDeviceManager::HandleShareActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 496 · function

```
bool SDeviceManager::HandleShareActionCanExecute()
```

AST · строки 496–501

```
498 Объявляет — ITargetDeviceServicePtr DeviceService = Model->GetSelectedDeviceService();
500 Возвращает (DeviceService.IsValid() && DeviceService->IsRunning())
```

<a id="sym-945616"></a>

## SDeviceManager::HandleTabManagerSpawnTab

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.cpp, строка 504 · function

```
TSharedRef<SDockTab> SDeviceManager::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 504–537

```
506 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
507 Объявляет — bool AutoSizeTab = false;
509 Если (TabIdentifier == DeviceAppsTabId)
511   Записывает в TabWidget значение SNew(SDeviceApps, Model)
513 Иначе
513   Если (TabIdentifier == DeviceBrowserTabId)
515     Записывает в TabWidget значение SNew(SDeviceBrowser, Model, DeviceServiceManager.ToSharedRef(), UICommandList)
517   Иначе
517     Если (TabIdentifier == DeviceDetailsTabId)
519       Записывает в TabWidget значение SNew(SDeviceDetails, Model)
521     Иначе
521       Если (TabIdentifier == DeviceProcessesTabId)
523         Записывает в TabWidget значение SNew(SDeviceProcesses, Model)
525       Иначе
525         Если (TabIdentifier == DeviceToolbarTabId)
527           Записывает в TabWidget значение SNew(SDeviceToolbar, Model, UICommandList)
528           Записывает в AutoSizeTab значение true
531 Возвращает SNew(SDockTab) .ShouldAutosize(AutoSizeTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-945617"></a>

## SDeviceManager::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 27 · function

```
SDeviceManager::SLATE_BEGIN_ARGS(SDeviceManager)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-945618"></a>

## SDeviceManager::SDeviceManager

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 33 · prototype

```
SDeviceManager::SDeviceManager()
```

[Разбор связанной реализации](symbols-0946.md#sym-945592)

Комментарий исходника

```
Default constructor.
```

<a id="sym-945619"></a>

## SDeviceManager::Construct

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 45 · prototype

```
void SDeviceManager::Construct(const FArguments & InArgs,const TSharedRef<ITargetDeviceServiceManager> & InDeviceServiceManager,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0946.md#sym-945593)

Комментарий исходника

```
Construct the widget.

@param InArgs The Slate argument list.
@param InDeviceServiceManager The target device manager to use.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
```

<a id="sym-945620"></a>

## SDeviceManager::BindCommands

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 52 · prototype

```
void SDeviceManager::BindCommands()
```

[Разбор связанной реализации](symbols-0946.md#sym-945594)

Комментарий исходника

```
Bind the device commands on our toolbar.
```

<a id="sym-945621"></a>

## SDeviceManager::FillWindowMenu

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 60 · prototype

```
void SDeviceManager::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0946.md#sym-945595)

Комментарий исходника

```
Fill the Window menu with menu items.

@param MenuBuilder The multi-box builder that should be filled with content for this pull-down menu.
@param TabManager A Tab Manager from which to populate tab spawner menu items.
```

<a id="sym-945622"></a>

## SDeviceManager::ValidateDeviceAction

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 68 · prototype

```
bool SDeviceManager::ValidateDeviceAction(const ITargetDeviceRef & Device) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945596)

Комментарий исходника

```
Validate actions on the specified device.

@param Device The device to perform an action on.
@return true if actions on the device are permitted, false otherwise.
```

<a id="sym-945623"></a>

## SDeviceManager::HandleClaimActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 73 · prototype

```
bool SDeviceManager::HandleClaimActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945597)

Комментарий исходника

```
Callback for determining whether the 'Claim' action can execute.
```

<a id="sym-945624"></a>

## SDeviceManager::HandleClaimActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 76 · prototype

```
void SDeviceManager::HandleClaimActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945598)

Комментарий исходника

```
Callback for executing the 'Claim' action.
```

<a id="sym-945625"></a>

## SDeviceManager::HandleConnectActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 79 · prototype

```
bool SDeviceManager::HandleConnectActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945599)

Комментарий исходника

```
Callback for determining whether the "Connect" action can execute.
```

<a id="sym-945626"></a>

## SDeviceManager::HandleConnectActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 82 · prototype

```
void SDeviceManager::HandleConnectActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945600)

Комментарий исходника

```
Callback for executing the "Connect" action.
```

<a id="sym-945627"></a>

## SDeviceManager::HandleDisconnectActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 85 · prototype

```
bool SDeviceManager::HandleDisconnectActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945601)

Комментарий исходника

```
Callback for determining whether the "Disconnect" action can execute.
```

<a id="sym-945628"></a>

## SDeviceManager::HandleDisconnectActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 88 · prototype

```
void SDeviceManager::HandleDisconnectActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945602)

Комментарий исходника

```
Callback for executing the "Disconnect" action.
```

<a id="sym-945629"></a>

## SDeviceManager::HandlePowerOffActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 91 · prototype

```
bool SDeviceManager::HandlePowerOffActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945603)

Комментарий исходника

```
Callback for determining whether the 'Power Off' action can execute.
```

<a id="sym-945630"></a>

## SDeviceManager::HandlePowerOffActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 94 · prototype

```
void SDeviceManager::HandlePowerOffActionExecute(bool Force)
```

[Разбор связанной реализации](symbols-0946.md#sym-945604)

Комментарий исходника

```
Callback for executing the 'Power Off' action.
```

<a id="sym-945631"></a>

## SDeviceManager::HandlePowerOnActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 97 · prototype

```
bool SDeviceManager::HandlePowerOnActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945605)

Комментарий исходника

```
Callback for determining whether the 'Power On' action can execute.
```

<a id="sym-945632"></a>

## SDeviceManager::HandlePowerOnActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 100 · prototype

```
void SDeviceManager::HandlePowerOnActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945606)

Комментарий исходника

```
Callback for executing the 'Power On' action.
```

<a id="sym-945633"></a>

## SDeviceManager::HandleRebootActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 103 · prototype

```
bool SDeviceManager::HandleRebootActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945607)

Комментарий исходника

```
Callback for determining whether the 'Reboot' action can execute.
```

<a id="sym-945634"></a>

## SDeviceManager::HandleRebootActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 106 · prototype

```
void SDeviceManager::HandleRebootActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945608)

Комментарий исходника

```
Callback for executing the 'Reboot' action.
```

<a id="sym-945635"></a>

## SDeviceManager::HandleReleaseActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 109 · prototype

```
bool SDeviceManager::HandleReleaseActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945609)

Комментарий исходника

```
Callback for determining whether the 'Release' action can execute.
```

<a id="sym-945636"></a>

## SDeviceManager::HandleReleaseActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 112 · prototype

```
void SDeviceManager::HandleReleaseActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945610)

Комментарий исходника

```
Callback for executing the 'Release' action.
```

<a id="sym-945637"></a>

## SDeviceManager::HandleRemoveActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 115 · prototype

```
bool SDeviceManager::HandleRemoveActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945611)

Комментарий исходника

```
Callback for determining whether the 'Remove' action can execute.
```

<a id="sym-945638"></a>

## SDeviceManager::HandleRemoveActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 118 · prototype

```
void SDeviceManager::HandleRemoveActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945612)

Комментарий исходника

```
Callback for executing the 'Remove' action.
```

<a id="sym-945639"></a>

## SDeviceManager::HandleShareActionCanExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 121 · prototype

```
bool SDeviceManager::HandleShareActionCanExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945615)

Комментарий исходника

```
Callback for determining whether the 'Share' action can execute.
```

<a id="sym-945640"></a>

## SDeviceManager::HandleShareActionExecute

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 124 · prototype

```
void SDeviceManager::HandleShareActionExecute()
```

[Разбор связанной реализации](symbols-0946.md#sym-945614)

Комментарий исходника

```
Callback for executing the 'Share' action.
```

<a id="sym-945641"></a>

## SDeviceManager::HandleShareActionIsChecked

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 127 · prototype

```
bool SDeviceManager::HandleShareActionIsChecked()
```

[Разбор связанной реализации](symbols-0946.md#sym-945613)

Комментарий исходника

```
Callback for determining the checked state of the 'Share' action.
```

<a id="sym-945642"></a>

## SDeviceManager::HandleTabManagerSpawnTab

Source/Developer/DeviceManager/Private/Widgets/SDeviceManager.h, строка 130 · prototype

```
TSharedRef<SDockTab> SDeviceManager::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-0946.md#sym-945616)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-945643"></a>

## SDeviceQuickInfo::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 33 · function

```
SDeviceQuickInfo::SLATE_BEGIN_ARGS(SDeviceQuickInfo)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-945644"></a>

## SDeviceQuickInfo::Construct

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 49 · function

```
void SDeviceQuickInfo::Construct(const FArguments & InArgs)
```

AST · строки 49–173

```
51 Записывает в DeviceService значение InArgs._InitialDeviceService.Get()
53 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HeightOverride(96.0f) .WidthOverride(96.0f) [ SNew(SImage) .Image(this, &SDeviceQuickInfo::HandlePlatformIcon) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SGridPanel) .FillColumn(0, 1.0f) // name + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(LOCTEXT("DeviceNameLabel", "Name:")) ] + SGridPanel::Slot(1, 0) .Padding(16.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDeviceQuickInfo::HandleDeviceNameText) ] // platform + SGridPanel::Slot(0, 1) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(LOCTEXT("DevicePlatformLabel", "Platform:")) ] + SGridPanel::Slot(1, 1) .Padding(16.0f, 4.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDeviceQuickInfo::HandlePlatformNameText) ] // operating system + SGridPanel::Slot(0, 2) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(LOCTEXT("DeviceMakeModelLabel", "Operating System:")) ] + SGridPanel::Slot(1, 2) .Padding(16.0f, 4.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDeviceQuickInfo::HandleOperatingSystemText) ] // device identifier + SGridPanel::Slot(0, 3) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(LOCTEXT("DeviceIdLabel", "Device ID:")) ] + SGridPanel::Slot(1, 3) .Padding(16.0f, 4.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDeviceQuickInfo::HandleDeviceIdText) ] // default device + SGridPanel::Slot(0, 4) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(LOCTEXT("DefaultDeviceLabel", "Default device:")) ] + SGridPanel::Slot(1, 4) .Padding(16.0f, 4.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDeviceQuickInfo::HandleIsDefaultText) ] // status + SGridPanel::Slot(0, 5) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(LOCTEXT("StatusLabel", "Status:")) ] + SGridPanel::Slot(1, 5) .Padding(16.0f, 4.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SDeviceQuickInfo::HandleStatusText) ] ] ]
```

<a id="sym-945645"></a>

## SDeviceQuickInfo::SetDeviceService

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 182 · function

```
void SDeviceQuickInfo::SetDeviceService(const TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe> & InDeviceService)
```

Выполняет присваивание DeviceService из InDeviceService. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в DeviceService значение InDeviceService
```

<a id="sym-945646"></a>

## SDeviceQuickInfo::HandleDeviceIdText

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 190 · function

```
FText SDeviceQuickInfo::HandleDeviceIdText() const
```

AST · строки 190–202

```
192 Если (DeviceService.IsValid())
194   Объявляет — ITargetDevicePtr Device = DeviceService->GetDevice();
195   Если (Device.IsValid())
197     Возвращает FText::FromString(Device->GetId().ToString())
201 Возвращает LOCTEXT("UnknownValue", "<unknown>")
```

<a id="sym-945647"></a>

## SDeviceQuickInfo::HandleDeviceNameText

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 205 · function

```
FText SDeviceQuickInfo::HandleDeviceNameText() const
```

AST · строки 205–218

```
207 Если (DeviceService.IsValid())
209   Объявляет — FString DeviceName = DeviceService->GetDeviceName();
211   Если (!DeviceName.IsEmpty())
213     Возвращает FText::FromString(DeviceName)
217 Возвращает LOCTEXT("UnknownValue", "<unknown>")
```

<a id="sym-945648"></a>

## SDeviceQuickInfo::HandleIsDefaultText

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 221 · function

```
FText SDeviceQuickInfo::HandleIsDefaultText() const
```

AST · строки 221–236

```
223 Если (DeviceService.IsValid())
225   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
227   Если (TargetDevice.IsValid() && TargetDevice->IsDefault())
229     Возвращает LOCTEXT("YesText", "yes")
232   Возвращает LOCTEXT("NoText", "no")
235 Возвращает LOCTEXT("UnknownValue", "<unknown>")
```

<a id="sym-945649"></a>

## SDeviceQuickInfo::HandleOperatingSystemText

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 239 · function

```
FText SDeviceQuickInfo::HandleOperatingSystemText() const
```

AST · строки 239–257

```
241 Если (DeviceService.IsValid())
243   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
245   Если (TargetDevice.IsValid())
247     Объявляет — FString OSName = TargetDevice->GetOperatingSystemName();
249     Если (!OSName.IsEmpty())
251       Возвращает FText::FromString(OSName)
256 Возвращает LOCTEXT("UnknownValue", "<unknown>")
```

<a id="sym-945650"></a>

## SDeviceQuickInfo::HandlePlatformIcon

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 260 · function

```
const FSlateBrush * SDeviceQuickInfo::HandlePlatformIcon() const
```

AST · строки 260–272

```
262 Если (DeviceService.IsValid())
264   Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(DeviceService->GetDevicePlatformName());
265   Если (PlatformInfo)
267     Возвращает FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::XLarge))
271 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-945651"></a>

## SDeviceQuickInfo::HandlePlatformNameText

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 275 · function

```
FText SDeviceQuickInfo::HandlePlatformNameText() const
```

AST · строки 275–288

```
277 Если (DeviceService.IsValid())
279   Объявляет — FString PlatformName = DeviceService->GetDevicePlatformDisplayName();
281   Если (!PlatformName.IsEmpty())
283     Возвращает FText::FromString(PlatformName)
287 Возвращает LOCTEXT("UnknownValue", "<unknown>")
```

<a id="sym-945652"></a>

## SDeviceQuickInfo::HandleStatusText

Source/Developer/DeviceManager/Private/Widgets/Shared/SDeviceQuickInfo.h, строка 291 · function

```
FText SDeviceQuickInfo::HandleStatusText() const
```

AST · строки 291–311

```
293 Если (DeviceService.IsValid())
295   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
297   Если (TargetDevice.IsValid())
299     Если (TargetDevice->IsConnected())
301       Возвращает LOCTEXT("StatusConnected", "Connected")
304     Возвращает LOCTEXT("StatusDisconnected", "Disconnected")
307   Возвращает LOCTEXT("StatusUnavailable", "Unavailable")
310 Возвращает FText::GetEmpty()
```

<a id="sym-945653"></a>

## SDeviceToolbar::Construct

Source/Developer/DeviceManager/Private/Widgets/Toolbar/SDeviceToolbar.cpp, строка 22 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceToolbar::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel,const TSharedPtr<FUICommandList> & InUICommandList)
```

AST · строки 22–60

```
24 Записывает в Model значение InModel
27 Объявляет — auto ToolbarIsEnabled = [this]() -> bool { return Model->GetSelectedDeviceService().IsValid(); };
32 Объявляет — FToolBarBuilder Toolbar(InUICommandList, FMultiBoxCustomization::None);
34 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Claim)
35 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Release)
36 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Share)
37 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Remove)
39 Вызывает Toolbar.AddSeparator()
40 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Connect)
41 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Disconnect)
43 Вызывает Toolbar.AddSeparator()
44 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().PowerOn)
45 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().PowerOff)
46 Вызывает Toolbar.AddToolBarButton(FDeviceDetailsCommands::Get().Reboot)
50 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .IsEnabled_Lambda(ToolbarIsEnabled) .Padding(0.0f) [ Toolbar.MakeWidget() ] ]
```

<a id="sym-945654"></a>

## SDeviceToolbar::Construct::__anonad81934d0102

Source/Developer/DeviceManager/Private/Widgets/Toolbar/SDeviceToolbar.cpp, строка 27 · function

```
bool SDeviceToolbar::Construct::__anonad81934d0102()
```

Лямбда AST · строки 27–29

```
27 Захват лямбды — [this]
28 Возвращает Model->GetSelectedDeviceService().IsValid()
```

<a id="sym-945655"></a>

## SDeviceToolbar::SLATE_BEGIN_ARGS

Source/Developer/DeviceManager/Private/Widgets/Toolbar/SDeviceToolbar.h, строка 20 · function

```
SDeviceToolbar::SLATE_BEGIN_ARGS(SDeviceToolbar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-945656"></a>

## SDeviceToolbar::Construct

Source/Developer/DeviceManager/Private/Widgets/Toolbar/SDeviceToolbar.h, строка 32 · prototype

```
void SDeviceToolbar::Construct(const FArguments & InArgs,const TSharedRef<FDeviceManagerModel> & InModel,const TSharedPtr<FUICommandList> & InUICommandList)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param InModel The view model to use.
@param InUICommandList The UI command list to use.
```

<a id="sym-945657"></a>

## IDeviceManagerModule::CreateDeviceManager

Source/Developer/DeviceManager/Public/IDeviceManagerModule.h, строка 28 · prototype

```
TSharedRef<SWidget> IDeviceManagerModule::CreateDeviceManager(const TSharedRef<ITargetDeviceServiceManager> & DeviceServiceManager,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945658"></a>

## IDeviceManagerModule::~IDeviceManagerModule

Source/Developer/DeviceManager/Public/IDeviceManagerModule.h, строка 33 · prototype

```
IDeviceManagerModule::~IDeviceManagerModule()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945659"></a>

## IMPLEMENT_MODULE

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FDirectoryWatcherModule,DirectoryWatcher)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-945660"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDirectoryWatcher)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-945661"></a>

## FDirectoryWatcherModule::StartupModule

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherModule.cpp, строка 11 · function

```
void FDirectoryWatcherModule::StartupModule()
```

AST · строки 11–14

```
13 Записывает в DirectoryWatcher значение new FDirectoryWatcherProxy()
```

<a id="sym-945662"></a>

## FDirectoryWatcherModule::ShutdownModule

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherModule.cpp, строка 17 · function

```
void FDirectoryWatcherModule::ShutdownModule()
```

AST · строки 17–24

```
19 Если (DirectoryWatcher != NULL)
21   Операция — delete DirectoryWatcher
22   Записывает в DirectoryWatcher значение NULL
```

<a id="sym-945663"></a>

## FDirectoryWatcherModule::Get

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherModule.cpp, строка 26 · function

```
IDirectoryWatcher * FDirectoryWatcherModule::Get()
```

AST · строки 26–29

```
28 Возвращает DirectoryWatcher
```

<a id="sym-945664"></a>

## FDirectoryWatcherModule::RegisterExternalChanges

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherModule.cpp, строка 31 · function

```
void FDirectoryWatcherModule::RegisterExternalChanges(TArrayView<const FFileChangeData> FileChanges) const
```

Передаёт управление DirectoryWatcher->RegisterExternalChanges с аргументами FileChanges. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает DirectoryWatcher->RegisterExternalChanges(FileChanges)
```

<a id="sym-945665"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDirectoryWatcher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-945666"></a>

## DirectoryWatcherProxyUtil::GetAbsolutePath

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 10 · function

```
FString DirectoryWatcherProxyUtil::GetAbsolutePath(const FString & InDirectory)
```

AST · строки 10–15

```
12 Объявляет — FString AbsolutePath = FPaths::ConvertRelativePathToFull(InDirectory);
13 Обновляет AbsolutePath операцией /= с FString()
14 Возвращает AbsolutePath
```

<a id="sym-945667"></a>

## FDirectoryWatcherProxy::FDirectoryWatcherProxy

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 19 · function

```
FDirectoryWatcherProxy::FDirectoryWatcherProxy()
```

AST · строки 19–23

```
20 Инициализирует — : Inner(new FDirectoryWatcher()) , bWatchMapPendingSort(false)
22 Пустое тело функции.
```

<a id="sym-945668"></a>

## FDirectoryWatcherProxy::~FDirectoryWatcherProxy

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 25 · function

```
FDirectoryWatcherProxy::~FDirectoryWatcherProxy()
```

AST · строки 25–28

```
27 Операция — delete Inner
```

<a id="sym-945669"></a>

## FDirectoryWatcherProxy::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 30 · function

```
bool FDirectoryWatcherProxy::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & Handle,uint32 Flags)
```

AST · строки 30–41

```
32 Если (Inner->RegisterDirectoryChangedCallback_Handle(Directory, InDelegate, Handle, Flags))
34   Объявляет — TArray<FWatchCallback>& WatchCallbacks = WatchMap.FindOrAdd(DirectoryWatcherProxyUtil::GetAbsolutePath(Directory));
35   Вызывает WatchCallbacks.Add(FWatchCallback{ InDelegate, Handle, Flags })
36   Записывает в bWatchMapPendingSort значение true
37   Возвращает true
40 Возвращает false
```

<a id="sym-945670"></a>

## FDirectoryWatcherProxy::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 43 · function

```
bool FDirectoryWatcherProxy::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

AST · строки 43–61

```
45 Объявляет — const bool bSuccess = Inner->UnregisterDirectoryChangedCallback_Handle(Directory, InHandle);
47 Объявляет — const FString WatchPath = DirectoryWatcherProxyUtil::GetAbsolutePath(Directory);
48 Если (TArray<FWatchCallback>* WatchCallbacks = WatchMap.Find(WatchPath))
50   Вызывает WatchCallbacks->RemoveAll([&InHandle](const FWatchCallback& InWatchCallback) { return InWatchCallback.InnerHandle == InHandle; })
54   Если (WatchCallbacks->Num() == 0)
56     Вызывает WatchMap.Remove(WatchPath)
60 Возвращает bSuccess
```

<a id="sym-945671"></a>

## FDirectoryWatcherProxy::UnregisterDirectoryChangedCallback_Handle::__anonc9d8d88c0102

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 51 · function

```
FDirectoryWatcherProxy::UnregisterDirectoryChangedCallback_Handle::__anonc9d8d88c0102(const FWatchCallback& InWatchCallback)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [&InHandle]
52 Возвращает InWatchCallback.InnerHandle == InHandle
```

<a id="sym-945672"></a>

## FDirectoryWatcherProxy::Tick

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 63 · function

```
void FDirectoryWatcherProxy::Tick(float DeltaSeconds)
```

AST · строки 63–67

```
65 Вызывает Inner->Tick(DeltaSeconds)
66 Вызывает ProcessPendingChanges()
```

<a id="sym-945673"></a>

## FDirectoryWatcherProxy::DumpStats

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 69 · function

```
bool FDirectoryWatcherProxy::DumpStats()
```

Возвращает результат Inner->DumpStats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Inner->DumpStats()
```

<a id="sym-945674"></a>

## FDirectoryWatcherProxy::RegisterExternalChanges

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 74 · function

```
void FDirectoryWatcherProxy::RegisterExternalChanges(TArrayView<const FFileChangeData> FileChanges)
```

AST · строки 74–87

```
76 Если (IsInGameThread())
78   Вызывает RegisterExternalChanges_GameThread(FileChanges)
80 Иначе
82   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this, FileChangesCopy = TArray<FFileChangeData>(FileChanges.GetData(), FileChanges.Num())]() { RegisterExternalChanges_GameThread(FileChangesCopy); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-945675"></a>

## FDirectoryWatcherProxy::RegisterExternalChanges::__anonc9d8d88c0202

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 83 · function

```
FDirectoryWatcherProxy::RegisterExternalChanges::__anonc9d8d88c0202()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this, FileChangesCopy = TArray<FFileChangeData>(FileChanges.GetData(), FileChanges.Num())]
84 Вызывает RegisterExternalChanges_GameThread(FileChangesCopy)
```

<a id="sym-945676"></a>

## FDirectoryWatcherProxy::RegisterExternalChanges_GameThread

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 89 · function

```
void FDirectoryWatcherProxy::RegisterExternalChanges_GameThread(TArrayView<const FFileChangeData> FileChanges)
```

AST · строки 89–92

```
91 Вызывает PendingFileChanges.Append(FileChanges.GetData(), FileChanges.Num())
```

<a id="sym-945677"></a>

## FDirectoryWatcherProxy::ProcessPendingChanges

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 94 · function

```
void FDirectoryWatcherProxy::ProcessPendingChanges()
```

AST · строки 94–164

```
96 Если (PendingFileChanges.Num() == 0)
98   Завершает вызов без значения
102 Если (bWatchMapPendingSort)
104   Вызывает WatchMap.KeySort([](const FString& InPathOne, const FString& InPathTwo) -> bool { return InPathOne.Len() < InPathTwo.Len(); })
108   Записывает в bWatchMapPendingSort значение false
111 Объявляет — TMap<const FWatchCallback*, TArray<FFileChangeData>> PendingNotifies;
114 Перебор — for (const FFileChangeData& FileChange : PendingFileChanges)
118   Объявляет — const bool bIsDirectory = FPaths::GetExtension(FileChange.Filename).IsEmpty();
120   Объявляет — FString FileChangePath = FPaths::ConvertRelativePathToFull(FileChange.Filename);
121   Если (!bIsDirectory)
123     Записывает в FileChangePath значение FPaths::GetPath(MoveTemp(FileChangePath))
125   Обновляет FileChangePath операцией /= с FString()
128   Перебор — for (const auto& WatchMapPair : WatchMap)
130     Объявляет — const FString& WatchPath = WatchMapPair.Key;
133     Если (WatchPath.Len() > FileChangePath.Len())
136       Выходит из ближайшего цикла или switch — break;
140     Если (FileChangePath.StartsWith(WatchPath))
142       Объявляет — const bool bIsParentPath = WatchPath.Len() < FileChangePath.Len();
143       Перебор — for (const FWatchCallback& WatchCallback : WatchMapPair.Value)
146         Если ((!bIsParentPath || (WatchCallback.WatchFlags & IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree) == 0) && (!bIsDirectory || (WatchCallback.WatchFlags & IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges) != 0) )
150           Объявляет — TArray<FFileChangeData>& PendingNotifyFileChanges = PendingNotifies.FindOrAdd(&WatchCallback);
151           Вызывает PendingNotifyFileChanges.Add(FileChange)
157 Вызывает PendingFileChanges.Reset()
160 Перебор — for (const auto& PendingNotifyPair : PendingNotifies)
162   Вызывает PendingNotifyPair.Key->Delegate.ExecuteIfBound(PendingNotifyPair.Value)
```

<a id="sym-945678"></a>

## FDirectoryWatcherProxy::ProcessPendingChanges::__anonc9d8d88c0302

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.cpp, строка 105 · function

```
bool FDirectoryWatcherProxy::ProcessPendingChanges::__anonc9d8d88c0302(const FString& InPathOne, const FString& InPathTwo)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — []
106 Возвращает InPathOne.Len() < InPathTwo.Len()
```

<a id="sym-945679"></a>

## FDirectoryWatcherProxy::FDirectoryWatcherProxy

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 19 · prototype

```
FDirectoryWatcherProxy::FDirectoryWatcherProxy()
```

[Разбор связанной реализации](symbols-0946.md#sym-945667)

<a id="sym-945680"></a>

## FDirectoryWatcherProxy::~FDirectoryWatcherProxy

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 20 · prototype

```
FDirectoryWatcherProxy::~FDirectoryWatcherProxy()
```

[Разбор связанной реализации](symbols-0946.md#sym-945668)

<a id="sym-945681"></a>

## FDirectoryWatcherProxy::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 22 · prototype

```
bool FDirectoryWatcherProxy::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945669)

<a id="sym-945682"></a>

## FDirectoryWatcherProxy::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 23 · prototype

```
bool FDirectoryWatcherProxy::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945670)

<a id="sym-945683"></a>

## FDirectoryWatcherProxy::Tick

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 24 · prototype

```
void FDirectoryWatcherProxy::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0946.md#sym-945672)

<a id="sym-945684"></a>

## FDirectoryWatcherProxy::DumpStats

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 25 · prototype

```
bool FDirectoryWatcherProxy::DumpStats()
```

[Разбор связанной реализации](symbols-0946.md#sym-945673)

<a id="sym-945685"></a>

## FDirectoryWatcherProxy::RegisterExternalChanges

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 28 · prototype

```
void FDirectoryWatcherProxy::RegisterExternalChanges(TArrayView<const FFileChangeData> FileChanges)
```

[Разбор связанной реализации](symbols-0946.md#sym-945674)

Комментарий исходника

```
Register external changes that the OS file watcher couldn't detect (eg, a file changing in a UE sandbox)
```

<a id="sym-945686"></a>

## FDirectoryWatcherProxy::RegisterExternalChanges_GameThread

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 32 · prototype

```
void FDirectoryWatcherProxy::RegisterExternalChanges_GameThread(TArrayView<const FFileChangeData> FileChanges)
```

[Разбор связанной реализации](symbols-0946.md#sym-945676)

Комментарий исходника

```
Register external changes that the OS file watcher couldn't detect (eg, a file changing in a UE sandbox)
```

<a id="sym-945687"></a>

## FDirectoryWatcherProxy::ProcessPendingChanges

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherProxy.h, строка 35 · prototype

```
void FDirectoryWatcherProxy::ProcessPendingChanges()
```

[Разбор связанной реализации](symbols-0946.md#sym-945677)

Комментарий исходника

```
Process pending external changes that the OS file watcher couldn't detect (eg, a file changing in a UE sandbox)
```

<a id="sym-945688"></a>

## FDirectoryWatcherStub::FDirectoryWatcherStub

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherStub.h, строка 12 · prototype

```
FDirectoryWatcherStub::FDirectoryWatcherStub()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945689"></a>

## FDirectoryWatcherStub::~FDirectoryWatcherStub

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherStub.h, строка 13 · prototype

```
FDirectoryWatcherStub::~FDirectoryWatcherStub()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945690"></a>

## FDirectoryWatcherStub::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherStub.h, строка 15 · function

```
bool FDirectoryWatcherStub::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–15

```
15 Возвращает false
```

<a id="sym-945691"></a>

## FDirectoryWatcherStub::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherStub.h, строка 16 · function

```
bool FDirectoryWatcherStub::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-945692"></a>

## FDirectoryWatcherStub::Tick

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherStub.h, строка 17 · function

```
void FDirectoryWatcherStub::Tick(float DeltaSeconds)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-945693"></a>

## FDirectoryWatcherStub::DumpStats

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherStub.h, строка 18 · function

```
bool FDirectoryWatcherStub::DumpStats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-945694"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDirectoryWatcherTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-945695"></a>

## FDirectoryWatcherTestPayload::FDirectoryWatcherTestPayload

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 20 · function

```
FDirectoryWatcherTestPayload::FDirectoryWatcherTestPayload(const FString & InWorkingDir,uint32 Flags=0)
```

AST · строки 20–31

```
21 Инициализирует — : WorkingDir(InWorkingDir)
23 Вызывает IFileManager::Get().MakeDirectory(*WorkingDir, true)
25 Объявляет — FDirectoryWatcherModule& Module = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
26 Если (IDirectoryWatcher* DirectoryWatcher = Module.Get())
28   Объявляет — auto Callback = IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FDirectoryWatcherTestPayload::OnDirectoryChanged);
29   Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(WorkingDir, Callback, WatcherDelegate, Flags)
```

<a id="sym-945696"></a>

## FDirectoryWatcherTestPayload::~FDirectoryWatcherTestPayload

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 32 · function

```
FDirectoryWatcherTestPayload::~FDirectoryWatcherTestPayload()
```

AST · строки 32–41

```
34 Объявляет — FDirectoryWatcherModule& Module = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
35 Если (IDirectoryWatcher* DirectoryWatcher = Module.Get())
37   Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(WorkingDir, WatcherDelegate)
40 Вызывает IFileManager::Get().DeleteDirectory(*WorkingDir, false, true)
```

<a id="sym-945697"></a>

## FDirectoryWatcherTestPayload::OnDirectoryChanged

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 43 · function

```
void FDirectoryWatcherTestPayload::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges)
```

AST · строки 43–74

```
45 Перебор — for (const auto& Change : InFileChanges)
47   Объявляет — FString RelativeFilename = *FPaths::ConvertRelativePathToFull(Change.Filename) + FPaths::ConvertRelativePathToFull(WorkingDir).Len();
49   Вызывает UE_LOGF(LogDirectoryWatcherTests, Log, "File '%ls'. Code: %d.", *Change.Filename, (uint8)Change.Action)
51   Объявляет — FFileChangeData::EFileChangeAction* Existing = ReportedChanges.Find(RelativeFilename);
52   Если (Existing)
54     Выбор ветви — switch (Change.Action)
56       Ветка FFileChangeData::FCA_Added
57         Записывает в *Existing значение FFileChangeData::FCA_Modified
58         Выходит из ближайшего цикла или switch — break;
60       Ветка FFileChangeData::FCA_Modified
62         Выходит из ближайшего цикла или switch — break;
64       Ветка FFileChangeData::FCA_Removed
65         Записывает в *Existing значение FFileChangeData::FCA_Removed
66         Выходит из ближайшего цикла или switch — break;
69   Иначе
71     Вызывает ReportedChanges.Add(RelativeFilename, Change.Action)
```

<a id="sym-945698"></a>

## DirectoryWatcherTests::GetWorkingDirAsRelativePath

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 79 · function

```
FString DirectoryWatcherTests::GetWorkingDirAsRelativePath()
```

AST · строки 79–82

```
81 Возвращает FPaths::AutomationTransientDir() / TEXT("DirectoryWatcher") / TEXT("")
```

<a id="sym-945699"></a>

## DirectoryWatcherTests::GetWorkingDir

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 84 · function

```
FString DirectoryWatcherTests::GetWorkingDir()
```

AST · строки 84–87

```
86 Возвращает FPaths::ConvertRelativePathToFull(GetWorkingDirAsRelativePath()) / TEXT("")
```

<a id="sym-945700"></a>

## FDirectoryWatcherSimpleCreateTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherSimpleCreateTest,"System.Plugins.Directory Watcher.Simple Create",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherSimpleCreateTest::RunTest(const FString & Parameters)
```

AST · строки 92–121

```
94 Объявляет — const FString WorkingDir = DirectoryWatcherTests::GetWorkingDir();
96 Объявляет — static const TCHAR* Filename = TEXT("created.tmp");
99 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir));
102 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ // Create a file and check that it got reported as created FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / Filename)); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added.", Filename); } }, TestTickDelay)); }, TestTickDelay))
120 Возвращает true
```

<a id="sym-945701"></a>

## FDirectoryWatcherSimpleCreateTest::RunTest::__anonc69a8a9d0102

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 102 · function

```
FDirectoryWatcherSimpleCreateTest::RunTest::__anonc69a8a9d0102
```

Лямбда AST · строки 102–118

```
102 Захват лямбды — [this, WorkingDir, Test]
105 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / Filename))
107 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added.", Filename); } }, TestTickDelay))
```

<a id="sym-945702"></a>

## FDirectoryWatcherSimpleCreateTest::RunTest::__anonc69a8a9d0102::__anonc69a8a9d0202

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 107 · function

```
FDirectoryWatcherSimpleCreateTest::RunTest::__anonc69a8a9d0102::__anonc69a8a9d0202
```

Лямбда AST · строки 107–116

```
107 Захват лямбды — [this, Test]
109 Объявляет — FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename);
111 Если (!Action || *Action != FFileChangeData::FCA_Added)
113   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added.", Filename)
```

<a id="sym-945703"></a>

## FDirectoryWatcherSimpleModifyTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 124 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherSimpleModifyTest,"System.Plugins.Directory Watcher.Simple Modify",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherSimpleModifyTest::RunTest(const FString & Parameters)
```

AST · строки 124–159

```
126 Объявляет — const FString WorkingDir = DirectoryWatcherTests::GetWorkingDir();
128 Объявляет — static const TCHAR* Filename = TEXT("modified.tmp");
131 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / Filename))
133 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir]{ // Start watching the directory TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir)); AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ // Manipulate the file FFileHelper::SaveStringToFile(TEXT("Some content"), *(WorkingDir / Filename)); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Modified) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", Filename); } }, TestTickDelay)); }, TestTickDelay)); }, TestTickDelay))
158 Возвращает true
```

<a id="sym-945704"></a>

## FDirectoryWatcherSimpleModifyTest::RunTest::__anonc69a8a9d0302

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 133 · function

```
FDirectoryWatcherSimpleModifyTest::RunTest::__anonc69a8a9d0302
```

Лямбда AST · строки 133–156

```
133 Захват лямбды — [this, WorkingDir]
136 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir));
138 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ // Manipulate the file FFileHelper::SaveStringToFile(TEXT("Some content"), *(WorkingDir / Filename)); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Modified) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", Filename); } }, TestTickDelay)); }, TestTickDelay))
```

<a id="sym-945705"></a>

## FDirectoryWatcherSimpleModifyTest::RunTest::__anonc69a8a9d0302::__anonc69a8a9d0402

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 138 · function

```
FDirectoryWatcherSimpleModifyTest::RunTest::__anonc69a8a9d0302::__anonc69a8a9d0402
```

Лямбда AST · строки 138–154

```
138 Захват лямбды — [this, WorkingDir, Test]
141 Вызывает FFileHelper::SaveStringToFile(TEXT("Some content"), *(WorkingDir / Filename))
143 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Modified) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", Filename); } }, TestTickDelay))
```

<a id="sym-945706"></a>

## FDirectoryWatcherSimpleModifyTest::RunTest::__anonc69a8a9d0302::__anonc69a8a9d0402::__anonc69a8a9d0502

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 143 · function

```
FDirectoryWatcherSimpleModifyTest::RunTest::__anonc69a8a9d0302::__anonc69a8a9d0402::__anonc69a8a9d0502
```

Лямбда AST · строки 143–152

```
143 Захват лямбды — [this, Test]
145 Объявляет — FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename);
147 Если (!Action || *Action != FFileChangeData::FCA_Modified)
149   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", Filename)
```

<a id="sym-945707"></a>

## FDirectoryWatcherSimpleDeleteTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 162 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherSimpleDeleteTest,"System.Plugins.Directory Watcher.Simple Delete",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherSimpleDeleteTest::RunTest(const FString & Parameters)
```

AST · строки 162–194

```
164 Объявляет — const FString WorkingDir = DirectoryWatcherTests::GetWorkingDir();
166 Объявляет — static const TCHAR* Filename = TEXT("removed.tmp");
169 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / Filename))
172 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir));
175 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ // Delete the file IFileManager::Get().Delete(*(WorkingDir / Filename)); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", Filename); } }, TestTickDelay)); }, TestTickDelay))
193 Возвращает true
```

<a id="sym-945708"></a>

## FDirectoryWatcherSimpleDeleteTest::RunTest::__anonc69a8a9d0602

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 175 · function

```
FDirectoryWatcherSimpleDeleteTest::RunTest::__anonc69a8a9d0602
```

Лямбда AST · строки 175–191

```
175 Захват лямбды — [this, WorkingDir, Test]
178 Вызывает IFileManager::Get().Delete(*(WorkingDir / Filename))
180 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", Filename); } }, TestTickDelay))
```

<a id="sym-945709"></a>

## FDirectoryWatcherSimpleDeleteTest::RunTest::__anonc69a8a9d0602::__anonc69a8a9d0702

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 180 · function

```
FDirectoryWatcherSimpleDeleteTest::RunTest::__anonc69a8a9d0602::__anonc69a8a9d0702
```

Лямбда AST · строки 180–189

```
180 Захват лямбды — [this, Test]
182 Объявляет — FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(Filename);
184 Если (!Action || *Action != FFileChangeData::FCA_Removed)
186   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", Filename)
```

<a id="sym-945710"></a>

## FDirectoryWatcherSubFolderTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 197 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherSubFolderTest,"System.Plugins.Directory Watcher.Sub Folder",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherSubFolderTest::RunTest(const FString & Parameters)
```

AST · строки 197–253

```
199 Объявляет — const FString WorkingDir = DirectoryWatcherTests::GetWorkingDir();
201 Объявляет — static const TCHAR* CreatedFilename = TEXT("sub_folder/created.tmp");
202 Объявляет — static const TCHAR* ModifiedFilename = TEXT("sub_folder/modified.tmp");
203 Объявляет — static const TCHAR* RemovedFilename = TEXT("sub_folder/removed.tmp");
206 Вызывает IFileManager::Get().Delete(*( WorkingDir / CreatedFilename ))
207 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / ModifiedFilename))
208 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / RemovedFilename))
211 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir]{ // Start watching the directory TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir)); // Give the stream time to start up before doing the test AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ // Create a new file FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / CreatedFilename)); // Modify another file FFileHelper::SaveStringToFile(TEXT("Some content"), *(WorkingDir / ModifiedFilename)); // Delete a file IFileManager::Get().Delete(*(WorkingDir / RemovedFilename)); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedFilename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being added.", CreatedFilename); } Action = Test->ReportedChanges.Find(ModifiedFilename); if (!Action || *Action != FFileChangeData::FCA_Modified) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", ModifiedFilename); } Action = Test->ReportedChanges.Find(RemovedFilename); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", RemovedFilename); } }, TestTickDelay)); }, TestTickDelay)); }, TestTickDelay))
252 Возвращает true
```

<a id="sym-945711"></a>

## FDirectoryWatcherSubFolderTest::RunTest::__anonc69a8a9d0802

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 211 · function

```
FDirectoryWatcherSubFolderTest::RunTest::__anonc69a8a9d0802
```

Лямбда AST · строки 211–250

```
211 Захват лямбды — [this, WorkingDir]
214 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir));
217 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ // Create a new file FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / CreatedFilename)); // Modify another file FFileHelper::SaveStringToFile(TEXT("Some content"), *(WorkingDir / ModifiedFilename)); // Delete a file IFileManager::Get().Delete(*(WorkingDir / RemovedFilename)); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedFilename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being added.", CreatedFilename); } Action = Test->ReportedChanges.Find(ModifiedFilename); if (!Action || *Action != FFileChangeData::FCA_Modified) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", ModifiedFilename); } Action = Test->ReportedChanges.Find(RemovedFilename); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", RemovedFilename); } }, TestTickDelay)); }, TestTickDelay))
```

<a id="sym-945712"></a>

## FDirectoryWatcherSubFolderTest::RunTest::__anonc69a8a9d0802::__anonc69a8a9d0902

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 217 · function

```
FDirectoryWatcherSubFolderTest::RunTest::__anonc69a8a9d0802::__anonc69a8a9d0902
```

Лямбда AST · строки 217–248

```
217 Захват лямбды — [this, WorkingDir, Test]
220 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *(WorkingDir / CreatedFilename))
222 Вызывает FFileHelper::SaveStringToFile(TEXT("Some content"), *(WorkingDir / ModifiedFilename))
224 Вызывает IFileManager::Get().Delete(*(WorkingDir / RemovedFilename))
226 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedFilename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being added.", CreatedFilename); } Action = Test->ReportedChanges.Find(ModifiedFilename); if (!Action || *Action != FFileChangeData::FCA_Modified) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", ModifiedFilename); } Action = Test->ReportedChanges.Find(RemovedFilename); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", RemovedFilename); } }, TestTickDelay))
```

<a id="sym-945713"></a>

## FDirectoryWatcherSubFolderTest::RunTest::__anonc69a8a9d0802::__anonc69a8a9d0902::__anonc69a8a9d0a02

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 226 · function

```
FDirectoryWatcherSubFolderTest::RunTest::__anonc69a8a9d0802::__anonc69a8a9d0902::__anonc69a8a9d0a02
```

Лямбда AST · строки 226–246

```
226 Захват лямбды — [this, Test]
228 Объявляет — FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedFilename);
229 Если (!Action || *Action != FFileChangeData::FCA_Added)
231   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being added.", CreatedFilename)
234 Записывает в Action значение Test->ReportedChanges.Find(ModifiedFilename)
235 Если (!Action || *Action != FFileChangeData::FCA_Modified)
237   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being modified.", ModifiedFilename)
240 Записывает в Action значение Test->ReportedChanges.Find(RemovedFilename)
241 Если (!Action || *Action != FFileChangeData::FCA_Removed)
243   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "File '%ls' was not correctly reported as being deleted.", RemovedFilename)
```

<a id="sym-945714"></a>

## FDirectoryWatcherNewFolderTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 256 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherNewFolderTest,"System.Plugins.Directory Watcher.New Folder",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherNewFolderTest::RunTest(const FString & Parameters)
```

AST · строки 256–300

```
258 Объявляет — const FString WorkingDir = DirectoryWatcherTests::GetWorkingDir();
260 Объявляет — static const TCHAR* CreatedDirectory = TEXT("created");
261 Объявляет — static const TCHAR* RemovedDirectory = TEXT("removed");
263 Вызывает IFileManager::Get().DeleteDirectory(*( WorkingDir / CreatedDirectory ), true)
266 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir] { IFileManager::Get().MakeDirectory(*(WorkingDir / RemovedDirectory), true); // Start watching the directory TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges)); // Give the stream time to start up before doing the test AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test] { IFileManager::Get().MakeDirectory(*(WorkingDir / CreatedDirectory), true); IFileManager::Get().DeleteDirectory(*(WorkingDir / RemovedDirectory), true); AddCommand(new FDelayedFunctionLatentCommand([this, Test] { FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedDirectory); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", CreatedDirectory); } Action = Test->ReportedChanges.Find(RemovedDirectory); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being removed.", RemovedDirectory); } }, TestTickDelay)); }, TestTickDelay)); }, TestTickDelay))
299 Возвращает true
```

<a id="sym-945715"></a>

## FDirectoryWatcherNewFolderTest::RunTest::__anonc69a8a9d0b02

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 266 · function

```
FDirectoryWatcherNewFolderTest::RunTest::__anonc69a8a9d0b02
```

Лямбда AST · строки 266–297

```
266 Захват лямбды — [this, WorkingDir]
268 Вызывает IFileManager::Get().MakeDirectory(*(WorkingDir / RemovedDirectory), true)
271 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges));
274 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test] { IFileManager::Get().MakeDirectory(*(WorkingDir / CreatedDirectory), true); IFileManager::Get().DeleteDirectory(*(WorkingDir / RemovedDirectory), true); AddCommand(new FDelayedFunctionLatentCommand([this, Test] { FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedDirectory); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", CreatedDirectory); } Action = Test->ReportedChanges.Find(RemovedDirectory); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being removed.", RemovedDirectory); } }, TestTickDelay)); }, TestTickDelay))
```

<a id="sym-945716"></a>

## FDirectoryWatcherNewFolderTest::RunTest::__anonc69a8a9d0b02::__anonc69a8a9d0c02

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 274 · function

```
FDirectoryWatcherNewFolderTest::RunTest::__anonc69a8a9d0b02::__anonc69a8a9d0c02
```

Лямбда AST · строки 274–295

```
274 Захват лямбды — [this, WorkingDir, Test]
276 Вызывает IFileManager::Get().MakeDirectory(*(WorkingDir / CreatedDirectory), true)
277 Вызывает IFileManager::Get().DeleteDirectory(*(WorkingDir / RemovedDirectory), true)
279 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, Test] { FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedDirectory); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", CreatedDirectory); } Action = Test->ReportedChanges.Find(RemovedDirectory); if (!Action || *Action != FFileChangeData::FCA_Removed) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being removed.", RemovedDirectory); } }, TestTickDelay))
```

<a id="sym-945717"></a>

## FDirectoryWatcherNewFolderTest::RunTest::__anonc69a8a9d0b02::__anonc69a8a9d0c02::__anonc69a8a9d0d02

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 279 · function

```
FDirectoryWatcherNewFolderTest::RunTest::__anonc69a8a9d0b02::__anonc69a8a9d0c02::__anonc69a8a9d0d02
```

Лямбда AST · строки 279–293

```
279 Захват лямбды — [this, Test]
281 Объявляет — FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(CreatedDirectory);
282 Если (!Action || *Action != FFileChangeData::FCA_Added)
284   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", CreatedDirectory)
287 Записывает в Action значение Test->ReportedChanges.Find(RemovedDirectory)
288 Если (!Action || *Action != FFileChangeData::FCA_Removed)
290   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being removed.", RemovedDirectory)
```

<a id="sym-945718"></a>

## FDirectoryWatcherIgnoreSubtreeTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 303 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherIgnoreSubtreeTest,"System.Plugins.Directory Watcher.Ignore Subtree",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherIgnoreSubtreeTest::RunTest(const FString & Parameters)
```

AST · строки 303–346

```
305 Объявляет — const FString WorkingDir = DirectoryWatcherTests::GetWorkingDir();
307 Объявляет — static const TCHAR* ChildDirectory = TEXT("child");
308 Объявляет — static const TCHAR* GrandchildDirectory = TEXT("grandchild");
310 Вызывает IFileManager::Get().DeleteDirectory(*( WorkingDir / ChildDirectory ), true)
313 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir]{ // Start watching the directory TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir, IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree | IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges)); // Give the stream time to start up before doing the test AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ IFileManager::Get().MakeDirectory(*(WorkingDir / ChildDirectory), true); IFileManager::Get().MakeDirectory(*(WorkingDir / ChildDirectory / GrandchildDirectory), true); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(ChildDirectory); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", ChildDirectory); } Action = Test->ReportedChanges.Find(GrandchildDirectory); if (Action) { UE_LOGF(LogDirectoryWatcherTests, Error, "Changes to folder '%ls' (creation of subfolder '%ls') was reported in spite of us setting the mode 'ignore changes in subtree'.", ChildDirectory, GrandchildDirectory); } }, TestTickDelay)); }, TestTickDelay)); }, TestTickDelay))
345 Возвращает true
```

<a id="sym-945719"></a>

## FDirectoryWatcherIgnoreSubtreeTest::RunTest::__anonc69a8a9d0e02

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 313 · function

```
FDirectoryWatcherIgnoreSubtreeTest::RunTest::__anonc69a8a9d0e02
```

Лямбда AST · строки 313–343

```
313 Захват лямбды — [this, WorkingDir]
316 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> Test = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDir, IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree | IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges));
319 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WorkingDir, Test]{ IFileManager::Get().MakeDirectory(*(WorkingDir / ChildDirectory), true); IFileManager::Get().MakeDirectory(*(WorkingDir / ChildDirectory / GrandchildDirectory), true); AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(ChildDirectory); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", ChildDirectory); } Action = Test->ReportedChanges.Find(GrandchildDirectory); if (Action) { UE_LOGF(LogDirectoryWatcherTests, Error, "Changes to folder '%ls' (creation of subfolder '%ls') was reported in spite of us setting the mode 'ignore changes in subtree'.", ChildDirectory, GrandchildDirectory); } }, TestTickDelay)); }, TestTickDelay))
```

<a id="sym-945720"></a>

## FDirectoryWatcherIgnoreSubtreeTest::RunTest::__anonc69a8a9d0e02::__anonc69a8a9d0f02

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 319 · function

```
FDirectoryWatcherIgnoreSubtreeTest::RunTest::__anonc69a8a9d0e02::__anonc69a8a9d0f02
```

Лямбда AST · строки 319–341

```
319 Захват лямбды — [this, WorkingDir, Test]
321 Вызывает IFileManager::Get().MakeDirectory(*(WorkingDir / ChildDirectory), true)
322 Вызывает IFileManager::Get().MakeDirectory(*(WorkingDir / ChildDirectory / GrandchildDirectory), true)
324 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, Test]{ FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(ChildDirectory); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", ChildDirectory); } Action = Test->ReportedChanges.Find(GrandchildDirectory); if (Action) { UE_LOGF(LogDirectoryWatcherTests, Error, "Changes to folder '%ls' (creation of subfolder '%ls') was reported in spite of us setting the mode 'ignore changes in subtree'.", ChildDirectory, GrandchildDirectory); } }, TestTickDelay))
```

<a id="sym-945721"></a>

## FDirectoryWatcherIgnoreSubtreeTest::RunTest::__anonc69a8a9d0e02::__anonc69a8a9d0f02::__anonc69a8a9d1002

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 324 · function

```
FDirectoryWatcherIgnoreSubtreeTest::RunTest::__anonc69a8a9d0e02::__anonc69a8a9d0f02::__anonc69a8a9d1002
```

Лямбда AST · строки 324–339

```
324 Захват лямбды — [this, Test]
326 Объявляет — FFileChangeData::EFileChangeAction* Action = Test->ReportedChanges.Find(ChildDirectory);
327 Если (!Action || *Action != FFileChangeData::FCA_Added)
329   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "Folder '%ls' was not correctly reported as being added.", ChildDirectory)
332 Записывает в Action значение Test->ReportedChanges.Find(GrandchildDirectory)
333 Если (Action)
335   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "Changes to folder '%ls' (creation of subfolder '%ls') was reported in spite of us setting the mode 'ignore changes in subtree'.", ChildDirectory, GrandchildDirectory)
```

<a id="sym-945722"></a>

## FDirectoryWatcherCreateDualWatchersTest::RunTest

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 350 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDirectoryWatcherCreateDualWatchersTest,"System.Plugins.Directory Watcher.Create Dual Watchers",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FDirectoryWatcherCreateDualWatchersTest::RunTest(const FString & Parameters)
```

AST · строки 350–391

```
352 Объявляет — static const TCHAR* Filename = TEXT("dual.tmp");
354 Объявляет — const FString WorkingDirRelativePath = DirectoryWatcherTests::GetWorkingDirAsRelativePath();
355 Объявляет — const FString WorkingDirFullPath = DirectoryWatcherTests::GetWorkingDir();
356 Объявляет — const FString FileFullPath = WorkingDirFullPath / Filename;
359 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> WatchRelativePath = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDirRelativePath));
362 Объявляет — TSharedPtr<FDirectoryWatcherTestPayload> WatchFullPath = MakeShareable(new FDirectoryWatcherTestPayload(WorkingDirFullPath));
365 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, FileFullPath, WatchRelativePath, WatchFullPath] { // Create a file and check that it got reported as created by both watchers FFileHelper::SaveStringToFile(TEXT(""), *FileFullPath); AddCommand(new FDelayedFunctionLatentCommand([this, WatchRelativePath, WatchFullPath] { FFileChangeData::EFileChangeAction* Action = WatchRelativePath->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added by relative path watcher.", Filename); } Action = WatchFullPath->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added by full path watcher.", Filename); } }, TestTickDelay)); }, TestTickDelay))
390 Возвращает true
```

<a id="sym-945723"></a>

## FDirectoryWatcherCreateDualWatchersTest::RunTest::__anonc69a8a9d1102

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 365 · function

```
FDirectoryWatcherCreateDualWatchersTest::RunTest::__anonc69a8a9d1102
```

Лямбда AST · строки 365–388

```
365 Захват лямбды — [this, FileFullPath, WatchRelativePath, WatchFullPath]
368 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *FileFullPath)
370 Вызывает AddCommand(new FDelayedFunctionLatentCommand([this, WatchRelativePath, WatchFullPath] { FFileChangeData::EFileChangeAction* Action = WatchRelativePath->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added by relative path watcher.", Filename); } Action = WatchFullPath->ReportedChanges.Find(Filename); if (!Action || *Action != FFileChangeData::FCA_Added) { UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added by full path watcher.", Filename); } }, TestTickDelay))
```

<a id="sym-945724"></a>

## FDirectoryWatcherCreateDualWatchersTest::RunTest::__anonc69a8a9d1102::__anonc69a8a9d1202

Source/Developer/DirectoryWatcher/Private/DirectoryWatcherTests.cpp, строка 370 · function

```
FDirectoryWatcherCreateDualWatchersTest::RunTest::__anonc69a8a9d1102::__anonc69a8a9d1202
```

Лямбда AST · строки 370–386

```
370 Захват лямбды — [this, WatchRelativePath, WatchFullPath]
372 Объявляет — FFileChangeData::EFileChangeAction* Action = WatchRelativePath->ReportedChanges.Find(Filename);
374 Если (!Action || *Action != FFileChangeData::FCA_Added)
376   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added by relative path watcher.", Filename)
379 Записывает в Action значение WatchFullPath->ReportedChanges.Find(Filename)
381 Если (!Action || *Action != FFileChangeData::FCA_Added)
383   Вызывает UE_LOGF(LogDirectoryWatcherTests, Error, "New file '%ls' was not correctly reported as being added by full path watcher.", Filename)
```

<a id="sym-945725"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFileCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-945726"></a>

## DirectoryWatcher::ReadWithCustomVersions

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 20 · function

```
void DirectoryWatcher::ReadWithCustomVersions(FArchive & Ar,T & Data,ECustomVersionSerializationFormat CustomVersionFormat)
```

AST · строки 20–37

```
22 Объявляет — int64 CustomVersionsOffset = 0;
23 Операция — Ar << CustomVersionsOffset
25 Объявляет — const int64 DataStart = Ar.Tell();
27 Вызывает Ar.Seek(CustomVersionsOffset)
30 Объявляет — FCustomVersionContainer Vers = Ar.GetCustomVersions();
31 Вызывает Vers.Serialize(Ar, CustomVersionFormat)
32 Вызывает Ar.SetCustomVersions(Vers)
34 Вызывает Ar.Seek(DataStart)
36 Операция — Ar << Data
```

<a id="sym-945727"></a>

## DirectoryWatcher::WriteWithCustomVersions

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 40 · function

```
void DirectoryWatcher::WriteWithCustomVersions(FArchive & Ar,T & Data)
```

AST · строки 40–59

```
42 Объявляет — const int64 CustomVersionsHeader = Ar.Tell();
43 Объявляет — int64 CustomVersionsOffset = CustomVersionsHeader;
45 Операция — Ar << CustomVersionsOffset
48 Операция — Ar << Data
50 Записывает в CustomVersionsOffset значение Ar.Tell()
53 Объявляет — FCustomVersionContainer Vers = Ar.GetCustomVersions();
54 Вызывает Vers.Serialize(Ar)
57 Вызывает Ar.Seek(CustomVersionsHeader)
58 Операция — Ar << CustomVersionsOffset
```

<a id="sym-945728"></a>

## DirectoryWatcher::ToFileAction

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 62 · function

```
EFileAction DirectoryWatcher::ToFileAction(FFileChangeData::EFileChangeAction InAction)
```

AST · строки 62–71

```
64 Выбор ветви — switch (InAction)
66   Ветка FFileChangeData::FCA_Added
66     Возвращает EFileAction::Added
67   Ветка FFileChangeData::FCA_Modified
67     Возвращает EFileAction::Modified
68   Ветка FFileChangeData::FCA_Removed
68     Возвращает EFileAction::Removed
69   Ветка default
69     Возвращает EFileAction::Modified
```

<a id="sym-945729"></a>

## DirectoryWatcher::GetCustomVersionFormatForFileCache

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 79 · function

```
ECustomVersionSerializationFormat DirectoryWatcher::GetCustomVersionFormatForFileCache(uint32 MagicNumber)
```

AST · строки 79–89

```
81 Если (MagicNumber == CacheFileMagicNumberOldCustomVersionFormat)
83   Возвращает ECustomVersionSerializationFormat::Guids
85 Иначе
87   Возвращает ECustomVersionSerializationFormat::Optimized
```

<a id="sym-945730"></a>

## DirectoryWatcher::FAsyncTaskThread::FAsyncTaskThread

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 96 · function

```
DirectoryWatcher::FAsyncTaskThread::FAsyncTaskThread()
```

AST · строки 96–96

```
96 Инициализирует — : Thread(nullptr)
96 Пустое тело функции.
```

<a id="sym-945731"></a>

## DirectoryWatcher::FAsyncTaskThread::AddTask

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 99 · function

```
void DirectoryWatcher::FAsyncTaskThread::AddTask(TSharedPtr<IAsyncFileCacheTask,ESPMode::ThreadSafe> InTask)
```

AST · строки 99–109

```
101 Объявляет — FScopeLock Lock(&TaskArrayMutex);
102 Вызывает Tasks.Add(InTask)
104 Если (!Thread)
106   Объявляет — static int32 Index = 0;
107   Записывает в Thread значение FRunnableThread::Create(this, *FString::Printf(TEXT("AsyncTaskThread_%d"), ++Index))
```

<a id="sym-945732"></a>

## DirectoryWatcher::FAsyncTaskThread::Run

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 112 · function

```
uint32 DirectoryWatcher::FAsyncTaskThread::Run()
```

AST · строки 112–157

```
114 Цикл — for(;;)
117   Объявляет — FTaskArray Dupl;
119   Объявляет — FScopeLock Lock(&TaskArrayMutex);
120   Записывает в Dupl значение Tasks
124   Перебор — for (auto& Task : Dupl)
126     Объявляет — auto PinnedTask = Task.Pin();
127     Если (PinnedTask.IsValid())
129       Вызывает PinnedTask->Tick(FTimeLimit(1))
134   Объявляет — FScopeLock Lock(&TaskArrayMutex);
135   Цикл — for (int32 Index = 0; Index < Tasks.Num(); )
137     Объявляет — auto Task = Tasks[Index].Pin();
138     Если (!Task.IsValid() || Task->IsComplete())
140       Вызывает Tasks.RemoveAt(Index)
142     Иначе
144       Операция — ++Index
149   Если (Tasks.Num() == 0)
151     Записывает в Thread значение nullptr
152     Выходит из ближайшего цикла или switch — break;
156 Возвращает 0
```

<a id="sym-945733"></a>

## DirectoryWatcher::FAsyncFileHasher::FAsyncFileHasher

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 177 · function

```
DirectoryWatcher::FAsyncFileHasher::FAsyncFileHasher(TArray<FFilenameAndHash> InFilesThatNeedHashing)
```

AST · строки 177–182

```
178 Инициализирует — : Data(MoveTemp(InFilesThatNeedHashing)), NumReturned(0)
181 Вызывает ScratchBuffer.SetNumUninitialized(1024 * 1024)
```

<a id="sym-945734"></a>

## DirectoryWatcher::FAsyncFileHasher::GetCompletedData

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 184 · function

```
TArray<FFilenameAndHash> DirectoryWatcher::FAsyncFileHasher::GetCompletedData()
```

AST · строки 184–203

```
187 Объявляет — TArray<FFilenameAndHash> Local;
188 Объявляет — const int32 CompletedIndex = CurrentIndex.GetValue();
190 Если (NumReturned < CompletedIndex)
192   Вызывает Local.Append(Data.GetData() + NumReturned, CompletedIndex - NumReturned)
193   Записывает в NumReturned значение CompletedIndex
195   Если (CompletedIndex == Data.Num())
197     Вызывает Data.Empty()
198     Вызывает CurrentIndex.Set(0)
202 Возвращает Local
```

<a id="sym-945735"></a>

## DirectoryWatcher::FAsyncFileHasher::IsComplete

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 205 · function

```
bool DirectoryWatcher::FAsyncFileHasher::IsComplete() const
```

AST · строки 205–208

```
207 Возвращает CurrentIndex.GetValue() == Data.Num()
```

<a id="sym-945736"></a>

## DirectoryWatcher::FAsyncFileHasher::Tick

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 210 · function

```
IAsyncFileCacheTask::EProgressResult DirectoryWatcher::FAsyncFileHasher::Tick(const FTimeLimit & Limit)
```

AST · строки 210–226

```
212 Цикл — for (; CurrentIndex.GetValue() < Data.Num(); )
214   Объявляет — const auto Index = CurrentIndex.GetValue();
215   Записывает в Data[Index].FileHash значение FMD5Hash::HashFile(*Data[Index].AbsoluteFilename, &ScratchBuffer)
217   Вызывает CurrentIndex.Increment()
219   Если (Limit.Exceeded())
221     Возвращает EProgressResult::Pending
225 Возвращает EProgressResult::Finished
```

<a id="sym-945737"></a>

## DirectoryWatcher::FAsyncDirectoryReader::FAsyncDirectoryReader

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 234 · function

```
DirectoryWatcher::FAsyncDirectoryReader::FAsyncDirectoryReader(const FString & InDirectory,EPathType InPathType)
```

AST · строки 234–243

```
235 Инициализирует — : RootPath(InDirectory), PathType(InPathType)
237 Вызывает PendingDirectories.Add(InDirectory)
238 Вызывает LiveState.Emplace()
240 Записывает в StandardRootPath значение RootPath
241 Вызывает FPaths::MakeStandardFilename(StandardRootPath)
242 Обновляет StandardRootPath операцией /= с TEXT("")
```

<a id="sym-945738"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetLiveState

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 245 · function

```
TOptional<FDirectoryState> DirectoryWatcher::FAsyncDirectoryReader::GetLiveState()
```

AST · строки 245–255

```
247 Объявляет — TOptional<FDirectoryState> OldState;
249 Если (ensureMsgf(IsComplete(), TEXT("Invalid property access from thread before task completion")))
251   Вызывает Swap(OldState, LiveState)
254 Возвращает OldState
```

<a id="sym-945739"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetCachedState

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 258 · function

```
TOptional<FDirectoryState> DirectoryWatcher::FAsyncDirectoryReader::GetCachedState()
```

AST · строки 258–268

```
260 Объявляет — TOptional<FDirectoryState> OldState;
262 Если (ensureMsgf(IsComplete(), TEXT("Invalid property access from thread before task completion")))
264   Вызывает Swap(OldState, CachedState)
267 Возвращает OldState
```

<a id="sym-945740"></a>

## DirectoryWatcher::FAsyncDirectoryReader::IsComplete

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 270 · function

```
bool DirectoryWatcher::FAsyncDirectoryReader::IsComplete() const
```

AST · строки 270–273

```
272 Возвращает bIsComplete
```

<a id="sym-945741"></a>

## DirectoryWatcher::FAsyncDirectoryReader::Tick

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 275 · function

```
FAsyncDirectoryReader::EProgressResult DirectoryWatcher::FAsyncDirectoryReader::Tick(const FTimeLimit & TimeLimit)
```

AST · строки 275–349

```
277 Если (IsComplete())
279   Возвращает EProgressResult::Finished
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncDirectoryReader::Tick)
283 Объявляет — auto& FileManager = IFileManager::Get();
286 Цикл — for (int32 Index = 0; Index < PendingDirectories.Num(); ++Index)
288   Вызывает ScanDirectory(PendingDirectories[Index])
289   Если (TimeLimit.Exceeded())
292     Вызывает PendingDirectories.RemoveAt(0, Index + 1, EAllowShrinking::No)
293     Возвращает EProgressResult::Pending
295   Если (IsEngineExitRequested())
297     Вызывает UE_LOGF(LogFileCache, Log, "Skipping file cache scan due to exit.")
298     Возвращает EProgressResult::Finished
301 Вызывает PendingDirectories.Empty()
304 Цикл — for (int32 Index = 0; Index < PendingFiles.Num(); ++Index)
306   Объявляет — const auto& File = PendingFiles[Index];
309   Объявляет — FString Filename = GetPathToStore(File);
311   Объявляет — const auto Timestamp = FileManager.GetTimeStamp(*File);
313   Объявляет — FMD5Hash MD5;
314   Если (CachedState.IsSet())
316     Объявляет — const FFileData* CachedData = CachedState->Files.Find(Filename);
317     Если (CachedData && CachedData->Timestamp == Timestamp && CachedData->FileHash.IsValid())
320       Записывает в MD5 значение CachedData->FileHash
324   Если (!MD5.IsValid())
326     Вызывает FilesThatNeedHashing.Emplace(File)
329   Вызывает LiveState->Files.Emplace(MoveTemp(Filename), FFileData(Timestamp, MD5))
331   Если (TimeLimit.Exceeded())
334     Вызывает PendingFiles.RemoveAt(0, Index + 1, EAllowShrinking::No)
335     Возвращает EProgressResult::Pending
337   Если (IsEngineExitRequested())
339     Вызывает UE_LOGF(LogFileCache, Log, "Skipping file cache scan due to exit.")
340     Возвращает EProgressResult::Finished
343 Вызывает PendingFiles.Empty()
345 Записывает в bIsComplete значение true
347 Вызывает UE_LOGF(LogFileCache, Log, "Scanning file cache for directory '%ls' took %.2fs", *RootPath, GetAge())
348 Возвращает EProgressResult::Finished
```

<a id="sym-945742"></a>

## DirectoryWatcher::FAsyncDirectoryReader::ScanDirectory

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 351 · function

```
void DirectoryWatcher::FAsyncDirectoryReader::ScanDirectory(const FString & InDirectory)
```

AST · строки 351–391

```
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncDirectoryReader::ScanDirectory)
355 Операция — struct FVisitor : public IPlatformFile::FDirectoryVisitor { TArray<FString>* PendingFiles; TArray<FString>* PendingDirectories; FMatchRules* Rules; int32 RootPathLength; int32 StandardRootPathLength; virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { FString FileStr(FilenameOrDirectory); if (bIsDirectory) { PendingDirectories->Add(MoveTemp(FileStr)); } else { const int32 Offset = FPaths::IsRelative(FileStr) ? StandardRootPathLength : RootPathLength; check(Offset <= FileStr.Len()); if (Rules->IsFileApplicable(FilenameOrDirectory + Offset)) { PendingFiles->Add(MoveTemp(FileStr)); } } return true; } }
383 Объявляет — FVisitor Visitor;
384 Записывает в Visitor.PendingFiles значение &PendingFiles
385 Записывает в Visitor.PendingDirectories значение &PendingDirectories
386 Записывает в Visitor.Rules значение &LiveState->Rules
387 Записывает в Visitor.RootPathLength значение RootPath.Len()
388 Записывает в Visitor.StandardRootPathLength значение StandardRootPath.Len()
390 Вызывает IFileManager::Get().IterateDirectory(*InDirectory, Visitor)
```

<a id="sym-945743"></a>

## DirectoryWatcher::FAsyncDirectoryReader::ScanDirectory::FVisitor::Visit

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 363 · function

```
bool DirectoryWatcher::FAsyncDirectoryReader::ScanDirectory::FVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 363–380

```
365 Объявляет — FString FileStr(FilenameOrDirectory);
366 Если (bIsDirectory)
368   Вызывает PendingDirectories->Add(MoveTemp(FileStr))
370 Иначе
372   Объявляет — const int32 Offset = FPaths::IsRelative(FileStr) ? StandardRootPathLength : RootPathLength;
373   Вызывает check(Offset <= FileStr.Len())
374   Если (Rules->IsFileApplicable(FilenameOrDirectory + Offset))
376     Вызывает PendingFiles->Add(MoveTemp(FileStr))
379 Возвращает true
```

<a id="sym-945744"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetPathToStore

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 393 · function

```
FString DirectoryWatcher::FAsyncDirectoryReader::GetPathToStore(const FString & InPath) const
```

AST · строки 393–411

```
395 Если (PathType == EPathType::Relative)
397   Если (FPaths::IsRelative(InPath))
399     Возвращает InPath.RightChop(StandardRootPath.Len())
401   Иначе
403     Возвращает InPath.RightChop(RootPath.Len())
406 Иначе
409   Возвращает InPath
```

<a id="sym-945745"></a>

## DirectoryWatcher::FFileCache::FFileCache

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 413 · function

```
DirectoryWatcher::FFileCache::FFileCache(const FFileCacheConfig & InConfig)
```

AST · строки 413–452

```
414 Инициализирует — : Config(InConfig) , bSavedCacheDirty(false) , LastFileHashGetTime(0)
418 Записывает в bPendingTransactionsDirty значение true
421 Обновляет Config.Directory операцией /= с TEXT("")
424 Записывает в ConfigDirectoryStandardized значение Config.Directory
425 Вызывает FPaths::MakeStandardFilename(ConfigDirectoryStandardized)
426 Обновляет ConfigDirectoryStandardized операцией /= с TEXT("")
429 Записывает в Config.bRequireFileHashes значение Config.bRequireFileHashes || Config.bDetectMoves
431 Записывает в DirectoryReader значение MakeShareable(new FAsyncDirectoryReader(Config.Directory, Config.PathType))
432 Вызывает DirectoryReader->SetMatchRules(Config.Rules)
435 Объявляет — auto ExistingCache = ReadCache();
436 Если (ExistingCache.IsSet())
438   Вызывает DirectoryReader->UseCachedState(MoveTemp(ExistingCache.GetValue()))
441 Вызывает AsyncTaskThread.AddTask(DirectoryReader)
443 Объявляет — FDirectoryWatcherModule& Module = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
444 Если (IDirectoryWatcher* DirectoryWatcher = Module.Get())
446   Объявляет — auto Callback = IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FFileCache::OnDirectoryChanged);
447   Если (!DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(Config.Directory, Callback, WatcherDelegate))
449     Вызывает UE_LOGF(LogFileCache, Display, "Failed registering directory watcher for folder '%ls'", *Config.Directory)
```

<a id="sym-945746"></a>

## DirectoryWatcher::FFileCache::~FFileCache

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 454 · function

```
DirectoryWatcher::FFileCache::~FFileCache()
```

AST · строки 454–458

```
456 Вызывает UnbindWatcher()
457 Вызывает WriteCache()
```

<a id="sym-945747"></a>

## DirectoryWatcher::FFileCache::Destroy

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 460 · function

```
void DirectoryWatcher::FFileCache::Destroy()
```

AST · строки 460–477

```
463 Записывает в bSavedCacheDirty значение false
464 Если (!Config.CacheFile.IsEmpty())
466   Вызывает IFileManager::Get().Delete(*Config.CacheFile, false, true, true)
469 Записывает в DirectoryReader значение nullptr
470 Записывает в AsyncFileHasher значение nullptr
471 Записывает в DirtyFileHasher значение nullptr
473 Вызывает DirtyFiles.Empty()
474 Записывает в CachedDirectoryState значение FDirectoryState()
476 Вызывает UnbindWatcher()
```

<a id="sym-945748"></a>

## DirectoryWatcher::FFileCache::HasStartedUp

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 479 · function

```
bool DirectoryWatcher::FFileCache::HasStartedUp() const
```

AST · строки 479–482

```
481 Возвращает !DirectoryReader.IsValid() || DirectoryReader->IsComplete()
```

<a id="sym-945749"></a>

## DirectoryWatcher::FFileCache::MoveDetectionInitialized

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 484 · function

```
bool DirectoryWatcher::FFileCache::MoveDetectionInitialized() const
```

AST · строки 484–499

```
486 Если (!HasStartedUp())
488   Возвращает false
490 Иначе
490   Если (!Config.bDetectMoves)
492     Возвращает true
494   Иначе
497     Возвращает !AsyncFileHasher.IsValid()
```

<a id="sym-945750"></a>

## DirectoryWatcher::FFileCache::FindFileData

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 501 · function

```
const FFileData * DirectoryWatcher::FFileCache::FindFileData(FImmutableString InFilename) const
```

AST · строки 501–510

```
503 Если (!ensure(HasStartedUp()))
506   Возвращает nullptr
509 Возвращает CachedDirectoryState.Files.Find(InFilename)
```

<a id="sym-945751"></a>

## DirectoryWatcher::FFileCache::UnbindWatcher

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 512 · function

```
void DirectoryWatcher::FFileCache::UnbindWatcher()
```

AST · строки 512–528

```
514 Если (!WatcherDelegate.IsValid())
516   Завершает вызов без значения
519 Если (FDirectoryWatcherModule* Module = FModuleManager::GetModulePtr<FDirectoryWatcherModule>(TEXT("DirectoryWatcher")))
521   Если (IDirectoryWatcher* DirectoryWatcher = Module->Get())
523     Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(Config.Directory, WatcherDelegate)
527 Вызывает WatcherDelegate.Reset()
```

<a id="sym-945752"></a>

## DirectoryWatcher::FFileCache::ReadCache

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 530 · function

```
TOptional<FDirectoryState> DirectoryWatcher::FFileCache::ReadCache() const
```

AST · строки 530–556

```
532 Объявляет — TOptional<FDirectoryState> Optional;
533 Если (!Config.CacheFile.IsEmpty())
535   Объявляет — FArchive* Ar = IFileManager::Get().CreateFileReader(*Config.CacheFile);
536   Если (Ar)
539     Объявляет — uint32 MagicNumber = 0;
540     Операция — *Ar << MagicNumber
542     Если (MagicNumber == CacheFileMagicNumber || MagicNumber == CacheFileMagicNumberOldCustomVersionFormat)
544       Объявляет — FDirectoryState Result;
545       Вызывает ReadWithCustomVersions(*Ar, Result, GetCustomVersionFormatForFileCache(MagicNumber))
547       Вызывает Optional.Emplace(MoveTemp(Result))
550     Вызывает Ar->Close()
551     Операция — delete Ar
555 Возвращает Optional
```

<a id="sym-945753"></a>

## DirectoryWatcher::FFileCache::WriteCache

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 558 · function

```
void DirectoryWatcher::FFileCache::WriteCache()
```

AST · строки 558–597

```
560 Если (bSavedCacheDirty && !Config.CacheFile.IsEmpty())
562   Объявляет — const FString ParentFolder = FPaths::GetPath(Config.CacheFile);
563   Если (!IFileManager::Get().DirectoryExists(*ParentFolder))
565     Вызывает IFileManager::Get().MakeDirectory(*ParentFolder, true)
569   Объявляет — FString TempFile = Config.CacheFile + TEXT(".tmp");
571   Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(*TempFile);
572   Если (ensureMsgf(Ar, TEXT("Unable to write file-cache for '%s' to '%s'."), *Config.Directory, *Config.CacheFile))
575     Объявляет — uint32 MagicNumber = CacheFileMagicNumber;
576     Операция — *Ar << MagicNumber
578     Вызывает WriteWithCustomVersions(*Ar, CachedDirectoryState)
580     Вызывает Ar->Close()
581     Операция — delete Ar
583     Вызывает CachedDirectoryState.Files.Shrink()
585     Записывает в bSavedCacheDirty значение false
587     Объявляет — const bool bMoved = IFileManager::Get().Move(*Config.CacheFile, *TempFile, true, true);
588     Если (!bMoved)
590       Объявляет — uint64 TotalDiskSpace = 0;
591       Объявляет — uint64 FreeDiskSpace = 0;
592       Вызывает FPlatformMisc::GetDiskTotalAndFreeSpace(Config.CacheFile, TotalDiskSpace, FreeDiskSpace)
593       Вызывает ensureMsgf(bMoved, TEXT("Unable to move file-cache for '%s' from '%s' to '%s' (free disk space: %llu)"), *Config.Directory, *TempFile, *Config.CacheFile, FreeDiskSpace)
```

<a id="sym-945754"></a>

## DirectoryWatcher::FFileCache::GetAbsolutePath

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 599 · function

```
FString DirectoryWatcher::FFileCache::GetAbsolutePath(const FString & InTransactionPath) const
```

AST · строки 599–609

```
601 Если (Config.PathType == EPathType::Relative)
603   Возвращает Config.Directory / InTransactionPath
605 Иначе
607   Возвращает InTransactionPath
```

<a id="sym-945755"></a>

## DirectoryWatcher::FFileCache::GetTransactionPath

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 611 · function

```
TOptional<FString> DirectoryWatcher::FFileCache::GetTransactionPath(const FString & InAbsolutePath) const
```

AST · строки 611–630

```
613 Объявляет — FString Temp = FPaths::ConvertRelativePathToFull(InAbsolutePath);
614 Объявляет — FString RelativePath(*Temp + Config.Directory.Len());
617 Если (!Temp.StartsWith(Config.Directory) || IFileManager::Get().DirectoryExists(*Temp) || !Config.Rules.IsFileApplicable(*RelativePath))
619   Возвращает TOptional<FString>()
622 Если (Config.PathType == EPathType::Relative)
624   Возвращает MoveTemp(RelativePath)
626 Иначе
628   Возвращает MoveTemp(Temp)
```

<a id="sym-945756"></a>

## DirectoryWatcher::FFileCache::DiffDirtyFiles

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 632 · function

```
void DirectoryWatcher::FFileCache::DiffDirtyFiles(TMap<FImmutableString,FFileData> & InDirtyFiles,TArray<FUpdateCacheTransaction> & OutTransactions,const FDirectoryState * InFileSystemState) const
```

AST · строки 632–793

```
634 Объявляет — TMap<FImmutableString, FFileData> AddedFiles, ModifiedFiles;
635 Объявляет — TSet<FImmutableString> RemovedFiles, InvalidDirtyFiles;
637 Объявляет — auto& FileManager = IFileManager::Get();
638 Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
640 Перебор — for (const auto& Pair : InDirtyFiles)
642   Объявляет — const auto& File = Pair.Key;
643   Объявляет — FString AbsoluteFilename = GetAbsolutePath(File.Get());
645   Объявляет — const auto* CachedState = CachedDirectoryState.Files.Find(File);
649   Объявляет — const FDateTime TimeStamp = InFileSystemState ? FDateTime::MinValue() : FileManager.GetTimeStamp(*AbsoluteFilename);
650   Объявляет — const bool bFileExists = InFileSystemState ? InFileSystemState->Files.Find(File) != nullptr : TimeStamp != FDateTime::MinValue();
651   Если (bFileExists)
653     Объявляет — FFileData FileData;
654     Если (const auto* FoundData = InFileSystemState ? InFileSystemState->Files.Find(File) : nullptr)
656       Записывает в FileData значение *FoundData
658     Иначе
661       Записывает в FileData значение FFileData(TimeStamp, Pair.Value.FileHash)
664     Если (Config.bRequireFileHashes && !FileData.FileHash.IsValid())
667       Переходит к следующей итерации — continue;
671     Если (CachedState)
674       Объявляет — TOptional<bool> CustomResult = Config.CustomChangeLogic ? Config.CustomChangeLogic(File, FileData) : TOptional<bool>();
675       Если (CustomResult.IsSet())
677         Если (CustomResult.GetValue())
679           Вызывает ModifiedFiles.Add(File, FileData)
681         Иначе
683           Вызывает InvalidDirtyFiles.Add(File)
687       Иначе
687         Если (Config.bRequireFileHashes && Config.ChangeDetectionBits[FFileCacheConfig::FileHash] && CachedState->FileHash != FileData.FileHash )
692           Вызывает ModifiedFiles.Add(File, FileData)
695         Иначе
695           Если (Config.ChangeDetectionBits[FFileCacheConfig::Timestamp] && CachedState->Timestamp != FileData.Timestamp)
698             Вызывает ModifiedFiles.Add(File, FileData)
700           Иначе
703             Вызывает InvalidDirtyFiles.Add(File)
706     Иначе
708       Вызывает AddedFiles.Add(File, FileData)
712   Иначе
712     Если (CachedState)
714       Вызывает RemovedFiles.Add(File)
716     Иначе
719       Вызывает InvalidDirtyFiles.Add(File)
724 Перебор — for (auto& Filename : InvalidDirtyFiles)
726   Вызывает InDirtyFiles.Remove(Filename)
730 Если (Config.bDetectMoves)
732   Объявляет — bool bHavePendingHashes = false;
735   Цикл — for (auto AdIt = AddedFiles.CreateIterator(); AdIt; ++AdIt)
737     Если (!AdIt.Value().FileHash.IsValid())
739       Записывает в bHavePendingHashes значение true
740       Вызывает AdIt.RemoveCurrent()
746   Цикл — for (auto RemoveIt = RemovedFiles.CreateIterator(); RemoveIt; ++RemoveIt)
748     Объявляет — const auto* CachedState = CachedDirectoryState.Files.Find(*RemoveIt);
749     Если (CachedState && CachedState->FileHash.IsValid())
751       Цикл — for (auto AdIt = AddedFiles.CreateIterator(); AdIt; ++AdIt)
753         Если (AdIt.Value().FileHash == CachedState->FileHash)
756           Вызывает OutTransactions.Add(FUpdateCacheTransaction(*RemoveIt, AdIt.Key(), AdIt.Value()))
758           Вызывает AdIt.RemoveCurrent()
759           Вызывает RemoveIt.RemoveCurrent()
760           Переходит к метке — goto next;
765       Если (bHavePendingHashes)
767         Вызывает RemoveIt.RemoveCurrent()
771     Операция — next: continue;
776 Перебор — for (auto& RemovedFile : RemovedFiles)
778   Вызывает OutTransactions.Add(FUpdateCacheTransaction(MoveTemp(RemovedFile), EFileAction::Removed))
782 Перебор — for (auto& Pair : AddedFiles)
784   Вызывает OutTransactions.Add(FUpdateCacheTransaction(MoveTemp(Pair.Key), EFileAction::Added, Pair.Value))
788 Перебор — for (auto& Pair : ModifiedFiles)
790   Вызывает OutTransactions.Add(FUpdateCacheTransaction(MoveTemp(Pair.Key), EFileAction::Modified, Pair.Value))
```

<a id="sym-945757"></a>

## DirectoryWatcher::FFileCache::UpdatePendingTransactions

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 795 · function

```
void DirectoryWatcher::FFileCache::UpdatePendingTransactions()
```

AST · строки 795–805

```
797 Если (bPendingTransactionsDirty)
799   Вызывает PendingTransactions.Reset()
801   Вызывает DiffDirtyFiles(DirtyFiles, PendingTransactions)
803   Записывает в bPendingTransactionsDirty значение false
```

<a id="sym-945758"></a>

## DirectoryWatcher::FFileCache::IterateOutstandingChanges

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 807 · function

```
void DirectoryWatcher::FFileCache::IterateOutstandingChanges(TFunctionRef<bool (const FUpdateCacheTransaction &,const FDateTime &)> InIter) const
```

AST · строки 807–817

```
809 Перебор — for (const FUpdateCacheTransaction& Transaction : PendingTransactions)
811   Объявляет — FFileData FileData = DirtyFiles.FindRef(Transaction.Filename);
812   Если (!InIter(Transaction, FileData.Timestamp))
814     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-945759"></a>

## DirectoryWatcher::FFileCache::GetOutstandingChanges

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 819 · function

```
TArray<FUpdateCacheTransaction> DirectoryWatcher::FFileCache::GetOutstandingChanges()
```

AST · строки 819–831

```
822 Вызывает HarvestDirtyFileHashes()
823 Вызывает UpdatePendingTransactions()
826 Вызывает DirtyFiles.Empty()
828 Объявляет — TArray<FUpdateCacheTransaction> ReturnVal = MoveTemp(PendingTransactions);
829 Вызывает PendingTransactions.Empty()
830 Возвращает ReturnVal
```

<a id="sym-945760"></a>

## DirectoryWatcher::FFileCache::FilterOutstandingChanges

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 833 · function

```
TArray<FUpdateCacheTransaction> DirectoryWatcher::FFileCache::FilterOutstandingChanges(TFunctionRef<bool (const FUpdateCacheTransaction &,const FDateTime &)> InPredicate)
```

AST · строки 833–863

```
835 Вызывает HarvestDirtyFileHashes()
837 Объявляет — TArray<FUpdateCacheTransaction> AllTransactions;
838 Вызывает DiffDirtyFiles(DirtyFiles, AllTransactions, nullptr)
841 Объявляет — TArray<FUpdateCacheTransaction> FilteredTransactions;
842 Перебор — for (auto& Transaction : AllTransactions)
844   Объявляет — FFileData FileData = DirtyFiles.FindRef(Transaction.Filename);
847   Если (InPredicate(Transaction, FileData.Timestamp))
849     Вызывает DirtyFiles.Remove(Transaction.Filename)
850     Если (Transaction.Action == EFileAction::Moved)
852       Вызывает DirtyFiles.Remove(Transaction.MovedFromFilename)
855     Вызывает FilteredTransactions.Add(MoveTemp(Transaction))
859 Записывает в bPendingTransactionsDirty значение true
862 Возвращает FilteredTransactions
```

<a id="sym-945761"></a>

## DirectoryWatcher::FFileCache::IgnoreNewFile

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 865 · function

```
void DirectoryWatcher::FFileCache::IgnoreNewFile(const FString & Filename)
```

AST · строки 865–877

```
867 Объявляет — auto TransactionPath = GetTransactionPath(Filename);
868 Если (TransactionPath.IsSet())
870   Вызывает DirtyFiles.Remove(TransactionPath.GetValue())
872   Объявляет — const FFileData FileData(IFileManager::Get().GetTimeStamp(*Filename), FMD5Hash::HashFile(*Filename));
873   Вызывает CompleteTransaction(FUpdateCacheTransaction(MoveTemp(TransactionPath.GetValue()), EFileAction::Added, FileData))
875   Записывает в bPendingTransactionsDirty значение true
```

<a id="sym-945762"></a>

## DirectoryWatcher::FFileCache::IgnoreFileModification

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 879 · function

```
void DirectoryWatcher::FFileCache::IgnoreFileModification(const FString & Filename)
```

AST · строки 879–891

```
881 Объявляет — auto TransactionPath = GetTransactionPath(Filename);
882 Если (TransactionPath.IsSet())
884   Вызывает DirtyFiles.Remove(TransactionPath.GetValue())
886   Объявляет — const FFileData FileData(IFileManager::Get().GetTimeStamp(*Filename), FMD5Hash::HashFile(*Filename));
887   Вызывает CompleteTransaction(FUpdateCacheTransaction(MoveTemp(TransactionPath.GetValue()), EFileAction::Modified, FileData))
889   Записывает в bPendingTransactionsDirty значение true
```

<a id="sym-945763"></a>

## DirectoryWatcher::FFileCache::IgnoreMovedFile

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 893 · function

```
void DirectoryWatcher::FFileCache::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

AST · строки 893–908

```
895 Объявляет — auto SrcTransactionPath = GetTransactionPath(SrcFilename);
896 Объявляет — auto DstTransactionPath = GetTransactionPath(DstFilename);
898 Если (SrcTransactionPath.IsSet() && DstTransactionPath.IsSet())
900   Вызывает DirtyFiles.Remove(SrcTransactionPath.GetValue())
901   Вызывает DirtyFiles.Remove(DstTransactionPath.GetValue())
903   Объявляет — const FFileData FileData(IFileManager::Get().GetTimeStamp(*DstFilename), FMD5Hash::HashFile(*DstFilename));
904   Вызывает CompleteTransaction(FUpdateCacheTransaction(MoveTemp(SrcTransactionPath.GetValue()), MoveTemp(DstTransactionPath.GetValue()), FileData))
906   Записывает в bPendingTransactionsDirty значение true
```

<a id="sym-945764"></a>

## DirectoryWatcher::FFileCache::IgnoreDeletedFile

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 910 · function

```
void DirectoryWatcher::FFileCache::IgnoreDeletedFile(const FString & Filename)
```

AST · строки 910–920

```
912 Объявляет — auto TransactionPath = GetTransactionPath(Filename);
913 Если (TransactionPath.IsSet())
915   Вызывает DirtyFiles.Remove(TransactionPath.GetValue())
916   Вызывает CompleteTransaction(FUpdateCacheTransaction(MoveTemp(TransactionPath.GetValue()), EFileAction::Removed))
918   Записывает в bPendingTransactionsDirty значение true
```

<a id="sym-945765"></a>

## DirectoryWatcher::FFileCache::CompleteTransaction

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 922 · function

```
void DirectoryWatcher::FFileCache::CompleteTransaction(FUpdateCacheTransaction && Transaction)
```

AST · строки 922–974

```
924 Объявляет — auto* CachedData = CachedDirectoryState.Files.Find(Transaction.Filename);
925 Выбор ветви — switch (Transaction.Action)
927   Ветка EFileAction::Moved
929     Вызывает CachedDirectoryState.Files.Remove(Transaction.MovedFromFilename)
930     Если (!CachedData)
932       Вызывает CachedDirectoryState.Files.Add(Transaction.Filename, Transaction.FileData)
934     Иначе
936       Записывает в *CachedData значение Transaction.FileData
939     Записывает в bSavedCacheDirty значение true
941     Выходит из ближайшего цикла или switch — break;
942   Ветка EFileAction::Modified
943     Если (CachedData)
946       Записывает в *CachedData значение Transaction.FileData
948       Записывает в bSavedCacheDirty значение true
950     Выходит из ближайшего цикла или switch — break;
951   Ветка EFileAction::Added
952     Если (!CachedData)
955       Вызывает CachedDirectoryState.Files.Emplace(Transaction.Filename, Transaction.FileData)
957       Записывает в bSavedCacheDirty значение true
959     Выходит из ближайшего цикла или switch — break;
960   Ветка EFileAction::Removed
961     Если (CachedData)
964       Вызывает CachedDirectoryState.Files.Remove(Transaction.Filename)
966       Записывает в bSavedCacheDirty значение true
968     Выходит из ближайшего цикла или switch — break;
970   Ветка default
971     Вызывает checkf(false, TEXT("Invalid file cached transaction"))
972     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-945766"></a>

## DirectoryWatcher::FFileCache::Tick

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 976 · function

```
void DirectoryWatcher::FFileCache::Tick()
```

AST · строки 976–1039

```
978 Вызывает HarvestDirtyFileHashes()
979 Вызывает UpdatePendingTransactions()
982 Если (DirectoryReader.IsValid())
984   Если (!DirectoryReader->IsComplete())
986     Завершает вызов без значения
988   Иначе
990     Вызывает ReadStateFromAsyncReader()
992     Если (Config.bRequireFileHashes)
994       Объявляет — auto FilesThatNeedHashing = DirectoryReader->GetFilesThatNeedHashing();
995       Если (FilesThatNeedHashing.Num() > 0)
997         Записывает в AsyncFileHasher значение MakeShareable(new FAsyncFileHasher(MoveTemp(FilesThatNeedHashing)))
999         Вызывает AsyncTaskThread.AddTask(AsyncFileHasher)
1004     Записывает в DirectoryReader значение nullptr
1009 Иначе
1009   Если (AsyncFileHasher.IsValid())
1011     Объявляет — double Now = FPlatformTime::Seconds();
1013     Если (Now - LastFileHashGetTime > 5.f)
1015       Записывает в LastFileHashGetTime значение Now
1016       Объявляет — auto Hashes = AsyncFileHasher->GetCompletedData();
1017       Если (Hashes.Num() > 0)
1019         Записывает в bSavedCacheDirty значение true
1020         Перебор — for (const auto& Data : Hashes)
1022           Объявляет — FImmutableString CachePath = *GetPathToStore(Data);
1024           Объявляет — auto* FileData = CachedDirectoryState.Files.Find(CachePath);
1025           Если (FileData && !FileData->FileHash.IsValid())
1027             Записывает в FileData->FileHash значение Data.FileHash
1032       Если (AsyncFileHasher->IsComplete())
1034         Вызывает UE_LOGF(LogFileCache, Log, "Retrieving MD5 hashes for directory '%ls' took %.2fs", *Config.Directory, AsyncFileHasher->GetAge())
1035         Записывает в AsyncFileHasher значение nullptr
```

<a id="sym-945767"></a>

## DirectoryWatcher::FFileCache::GetPathToStore

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 1041 · function

```
FString DirectoryWatcher::FFileCache::GetPathToStore(const FFilenameAndHash & InData) const
```

AST · строки 1041–1059

```
1043 Если (Config.PathType == EPathType::Relative)
1045   Если (FPaths::IsRelative(InData.AbsoluteFilename))
1047     Возвращает InData.AbsoluteFilename.RightChop(ConfigDirectoryStandardized.Len())
1049   Иначе
1051     Возвращает InData.AbsoluteFilename.RightChop(Config.Directory.Len())
1054 Иначе
1057   Возвращает InData.AbsoluteFilename
```

<a id="sym-945768"></a>

## DirectoryWatcher::FFileCache::ReadStateFromAsyncReader

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 1061 · function

```
void DirectoryWatcher::FFileCache::ReadStateFromAsyncReader()
```

AST · строки 1061–1121

```
1064 Вызывает check(DirectoryReader->IsComplete())
1066 Объявляет — TOptional<FDirectoryState> LiveState = DirectoryReader->GetLiveState();
1067 Объявляет — TOptional<FDirectoryState> CachedState = DirectoryReader->GetCachedState();
1069 Если (!CachedState.IsSet() || !Config.bDetectChangesSinceLastRun)
1072   Записывает в CachedDirectoryState значение MoveTemp(LiveState.GetValue())
1073   Записывает в bSavedCacheDirty значение true
1074   Завершает вызов без значения
1076 Иначе
1079   Записывает в CachedDirectoryState значение MoveTemp(CachedState.GetValue())
1082 Объявляет — const FDateTime Now = FDateTime::UtcNow();
1085 Перебор — for (const auto& FilenameAndData : LiveState->Files)
1087   Объявляет — const FString& Filename = FilenameAndData.Key.Get();
1090   Если (!CachedDirectoryState.Rules.IsFileApplicable(*Filename))
1092     Вызывает CachedDirectoryState.Files.Add(FilenameAndData.Key, FilenameAndData.Value)
1093     Записывает в bSavedCacheDirty значение true
1095   Иначе
1097     Объявляет — const auto* CachedData = CachedDirectoryState.Files.Find(Filename);
1098     Если (!CachedData || CachedData->Timestamp != FilenameAndData.Value.Timestamp)
1100       Вызывает DirtyFiles.Add(FilenameAndData.Key, FFileData(Now, FMD5Hash()))
1106 Цикл — for (auto It = CachedDirectoryState.Files.CreateIterator(); It; ++It)
1108   Объявляет — const FImmutableString& Filename = It.Key();
1109   Если (LiveState->Rules.IsFileApplicable(*Filename.Get()) && !LiveState->Files.Contains(Filename))
1111     Вызывает DirtyFiles.Add(Filename, FFileData(Now, FMD5Hash()))
1115 Вызывает RescanForDirtyFileHashes()
1117 Записывает в bPendingTransactionsDirty значение true
1120 Записывает в CachedDirectoryState.Rules значение LiveState->Rules
```

<a id="sym-945769"></a>

## DirectoryWatcher::FFileCache::HarvestDirtyFileHashes

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 1123 · function

```
void DirectoryWatcher::FFileCache::HarvestDirtyFileHashes()
```

AST · строки 1123–1144

```
1125 Если (!DirtyFileHasher.IsValid())
1127   Завершает вызов без значения
1129 Иначе
1129   Перебор — for (FFilenameAndHash& Data : DirtyFileHasher->GetCompletedData())
1131     Объявляет — FImmutableString CachePath = *GetPathToStore(Data);
1133     Если (auto* FileData = DirtyFiles.Find(CachePath))
1135       Записывает в FileData->FileHash значение Data.FileHash
1136       Записывает в bPendingTransactionsDirty значение true
1140 Если (DirtyFileHasher->IsComplete())
1142   Записывает в DirtyFileHasher значение nullptr
```

<a id="sym-945770"></a>

## DirectoryWatcher::FFileCache::RescanForDirtyFileHashes

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 1146 · function

```
void DirectoryWatcher::FFileCache::RescanForDirtyFileHashes()
```

AST · строки 1146–1169

```
1148 Если (!Config.bRequireFileHashes)
1150   Завершает вызов без значения
1153 Объявляет — TArray<FFilenameAndHash> FilesThatNeedHashing;
1155 Перебор — for (const auto& Pair : DirtyFiles)
1157   Если (!Pair.Value.FileHash.IsValid())
1159     Вызывает FilesThatNeedHashing.Emplace(GetAbsolutePath(Pair.Key.Get()))
1163 Если (FilesThatNeedHashing.Num() > 0)
1166   Записывает в DirtyFileHasher значение MakeShareable(new FAsyncFileHasher(MoveTemp(FilesThatNeedHashing)))
1167   Вызывает AsyncTaskThread.AddTask(DirtyFileHasher)
```

<a id="sym-945771"></a>

## DirectoryWatcher::FFileCache::OnDirectoryChanged

Source/Developer/DirectoryWatcher/Private/FileCache.cpp, строка 1171 · function

```
void DirectoryWatcher::FFileCache::OnDirectoryChanged(const TArray<FFileChangeData> & FileChanges)
```

AST · строки 1171–1189

```
1174 Вызывает HarvestDirtyFileHashes()
1176 Объявляет — const FDateTime Now = FDateTime::UtcNow();
1177 Перебор — for (const auto& ThisEntry : FileChanges)
1179   Объявляет — auto TransactionPath = GetTransactionPath(ThisEntry.Filename);
1180   Если (TransactionPath.IsSet())
1183     Вызывает DirtyFiles.Add(MoveTemp(TransactionPath.GetValue()), FFileData(Now, FMD5Hash()))
1184     Записывает в bPendingTransactionsDirty значение true
1188 Вызывает RescanForDirtyFileHashes()
```

<a id="sym-945772"></a>

## DirectoryWatcher::MatchExtensionString

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 9 · function

```
bool DirectoryWatcher::MatchExtensionString(const TCHAR * Filename,const TCHAR * Extensions)
```

AST · строки 9–35

```
11 Объявляет — const int32 StrLength = FCString::Strlen(Filename);
12 Объявляет — const TCHAR* Ext = FCString::Strrchr(Filename, '.');
13 Объявляет — const char QueryChar = ';';
15 Если (!Ext || *(++Ext) == '\0')
17   Возвращает false
20 Объявляет — const int32 ExtLength = StrLength - UE_PTRDIFF_TO_INT32(Ext - Filename);
21 Объявляет — const TCHAR* Search = FCString::Strchr(Extensions, QueryChar);
23 Цикл с условием — while (Search && *(++Search) != '\0')
25   Если (FCString::Strnicmp(Search, Ext, ExtLength) == 0 && *(Search + ExtLength) == QueryChar)
28     Возвращает true
31   Записывает в Search значение FCString::Strchr(Search, QueryChar)
34 Возвращает false
```

<a id="sym-945773"></a>

## DirectoryWatcher::FWildcardRule::~FWildcardRule

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 42 · function

```
DirectoryWatcher::FWildcardRule::~FWildcardRule()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-945774"></a>

## DirectoryWatcher::FWildcardRule::IsFileApplicable

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 44 · function

```
TOptional<bool> DirectoryWatcher::FWildcardRule::IsFileApplicable(const TCHAR * Filename) const
```

AST · строки 44–51

```
46 Если (WildcardString.IsMatch(Filename))
48   Возвращает bInclude
50 Возвращает TOptional<bool>()
```

<a id="sym-945775"></a>

## DirectoryWatcher::FWildcardRule::Serialize

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 53 · function

```
void DirectoryWatcher::FWildcardRule::Serialize(FArchive & Ar)
```

AST · строки 53–57

```
55 Операция — Ar << WildcardString
56 Операция — Ar << bInclude
```

<a id="sym-945776"></a>

## DirectoryWatcher::FMatchRules::AddWildcardRule

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 60 · function

```
void DirectoryWatcher::FMatchRules::AddWildcardRule(const FWildcardString & WildcardString,bool bInclude)
```

AST · строки 60–75

```
62 Объявляет — FMatchRule Rule;
63 Записывает в Rule.Type значение FMatchRule::Wildcard
64 Объявляет — auto* Impl = new FWildcardRule;
65 Записывает в Impl->WildcardString значение WildcardString
66 Записывает в Impl->bInclude значение bInclude
67 Записывает в Rule.RuleImpl значение MakeShareable(Impl)
68 Вызывает Impls.Add(Rule)
71 Если (bInclude)
73   Записывает в bDefaultIncludeState значение false
```

<a id="sym-945777"></a>

## DirectoryWatcher::FMatchRules::SetApplicableExtensions

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 77 · function

```
void DirectoryWatcher::FMatchRules::SetApplicableExtensions(const FString & InExtensions)
```

AST · строки 77–91

```
79 Записывает в ApplicableExtensions значение InExtensions
82 Если (ApplicableExtensions[ApplicableExtensions.Len() - 1] != ';')
84   Обновляет ApplicableExtensions операцией += с TEXT(";")
86 Если (ApplicableExtensions[0] != ';')
88   Вызывает ApplicableExtensions.InsertAt(0, ';')
```

<a id="sym-945778"></a>

## DirectoryWatcher::FMatchRules::FMatchRule::Serialize

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 93 · function

```
void DirectoryWatcher::FMatchRules::FMatchRule::Serialize(FArchive & Ar)
```

Границы Ctags · строки 93–109

```
95 Операция — Ar << Type
97 Если (Ar.IsLoading())
99   Если (Type == Wildcard)
101     Записывает в RuleImpl значение MakeShareable(new FWildcardRule)
105 Если (RuleImpl.IsValid())
107   Вызывает RuleImpl->Serialize(Ar)
```

<a id="sym-945779"></a>

## DirectoryWatcher::FMatchRules::IsFileApplicable

Source/Developer/DirectoryWatcher/Private/FileCacheUtilities.cpp, строка 111 · function

```
bool DirectoryWatcher::FMatchRules::IsFileApplicable(const TCHAR * Filename) const
```

AST · строки 111–147

```
113 Если (!ApplicableExtensions.IsEmpty() && !MatchExtensionString(Filename, *ApplicableExtensions))
115   Возвращает false
119 Если (Impls.Num() == 0)
121   Возвращает true
124 Объявляет — bool bApplicable = bDefaultIncludeState;
127 Перебор — for (const auto& Rule : Impls)
129   Если (Rule.RuleImpl.IsValid())
131     Объявляет — auto IsApplicable = Rule.RuleImpl->IsFileApplicable(Filename);
132     Если (IsApplicable.IsSet())
134       Если (!IsApplicable.GetValue())
136         Возвращает false
138       Иначе
140         Записывает в bApplicable значение true
146 Возвращает bApplicable
```

<a id="sym-945780"></a>

## GetPathNameHash

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 26 · function

```
uint32 GetPathNameHash(const FString & Key)
```

AST · строки 26–32

```
28 Объявляет — const TCHAR* Str = &Key[0];
29 Объявляет — uint32 StrLen = sizeof(TCHAR) * Key.Len();
31 Возвращает CityHash64(reinterpret_cast<const char*>(Str), StrLen)
```

<a id="sym-945781"></a>

## FDirectoryWatchRequestLinux::FDirectoryWatchRequestLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 34 · function

```
FDirectoryWatchRequestLinux::FDirectoryWatchRequestLinux()
```

AST · строки 34–38

```
35 Инициализирует — : bWatchSubtree(false) , bEndWatchRequestInvoked(false)
37 Пустое тело функции.
```

<a id="sym-945782"></a>

## FDirectoryWatchRequestLinux::~FDirectoryWatchRequestLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 40 · function

```
FDirectoryWatchRequestLinux::~FDirectoryWatchRequestLinux()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Shutdown()
```

<a id="sym-945783"></a>

## FDirectoryWatchRequestLinux::Shutdown

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 45 · function

```
void FDirectoryWatchRequestLinux::Shutdown()
```

AST · строки 45–75

```
48 Цикл — for (auto MapIt = GWatchDescriptorsToWatchInfo.CreateIterator(); MapIt; ++MapIt)
51   Если (&MapIt->Value.WatchRequest == this)
53     Объявляет — int WatchDescriptor = MapIt->Key;
56     Вызывает MapIt.RemoveCurrent()
59     Если (!GWatchDescriptorsToWatchInfo.Contains(WatchDescriptor))
61       Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "- inotify_rm_watch(%d)", WatchDescriptor)
63       Вызывает inotify_rm_watch(GFileDescriptor, WatchDescriptor)
68 Вызывает PathNameHashSet.Empty()
70 Если (GWatchDescriptorsToWatchInfo.IsEmpty() && (GFileDescriptor != -1))
72   Вызывает close(GFileDescriptor)
73   Записывает в GFileDescriptor значение -1
```

<a id="sym-945784"></a>

## FDirectoryWatchRequestLinux::Init

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 77 · function

```
bool FDirectoryWatchRequestLinux::Init(const FString & InDirectory,uint32 Flags)
```

AST · строки 77–117

```
79 Вызывает checkf(IsInGameThread(), TEXT("INotify operations only support on main thread"))
81 Если (InDirectory.Len() == 0)
84   Возвращает false
87 Вызывает Shutdown()
90 Записывает в WatchDirectory значение FPaths::ConvertRelativePathToFull(InDirectory)
91 Записывает в bWatchSubtree значение (Flags & IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree) == 0
92 Записывает в bEndWatchRequestInvoked значение false
94 Вызывает UE_LOGF(LogDirectoryWatcher, Verbose, "Adding watch for directory tree '%ls'", *WatchDirectory)
96 Если (GFileDescriptor == -1)
98   Записывает в GFileDescriptor значение inotify_init1(IN_NONBLOCK | IN_CLOEXEC)
99   Если (GFileDescriptor == -1)
101     Если (errno == EMFILE)
103       Вызывает SetINotifyErrorMsg(TEXT("Failed to init inotify (ran out of inotify instances)"))
105     Иначе
107       Вызывает UE_LOGF(LogDirectoryWatcher, Error, "Failed to init inotify (errno=%d, %ls)", errno, UTF8_TO_TCHAR(strerror(errno)))
109     Возвращает false
114 Вызывает WatchDirectoryTree(WatchDirectory, nullptr)
116 Возвращает true
```

<a id="sym-945785"></a>

## FDirectoryWatchRequestLinux::AddDelegate

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 119 · function

```
FDelegateHandle FDirectoryWatchRequestLinux::AddDelegate(const IDirectoryWatcher::FDirectoryChanged & InDelegate,uint32 Flags)
```

AST · строки 119–123

```
121 Вызывает Delegates.Emplace(InDelegate, Flags)
122 Возвращает Delegates.Last().Key.GetHandle()
```

<a id="sym-945786"></a>

## FDirectoryWatchRequestLinux::RemoveDelegate

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 125 · function

```
bool FDirectoryWatchRequestLinux::RemoveDelegate(FDelegateHandle InHandle)
```

AST · строки 125–130

```
127 Возвращает Delegates.RemoveAll([=](const FWatchDelegate& Delegate) { return Delegate.Key.GetHandle() == InHandle; }) != 0
```

<a id="sym-945787"></a>

## FDirectoryWatchRequestLinux::RemoveDelegate::__anoneafaa18b0102

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 127 · function

```
FDirectoryWatchRequestLinux::RemoveDelegate::__anoneafaa18b0102(const FWatchDelegate& Delegate)
```

Лямбда AST · строки 127–129

```
127 Захват лямбды — [=]
128 Возвращает Delegate.Key.GetHandle() == InHandle
```

<a id="sym-945788"></a>

## FDirectoryWatchRequestLinux::HasDelegates

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 132 · function

```
bool FDirectoryWatchRequestLinux::HasDelegates() const
```

AST · строки 132–135

```
134 Возвращает Delegates.Num() > 0
```

<a id="sym-945789"></a>

## FDirectoryWatchRequestLinux::EndWatchRequest

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 137 · function

```
void FDirectoryWatchRequestLinux::EndWatchRequest()
```

Выполняет присваивание bEndWatchRequestInvoked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в bEndWatchRequestInvoked значение true
```

<a id="sym-945790"></a>

## FDirectoryWatchRequestLinux::ProcessNotifications

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 142 · function

```
void FDirectoryWatchRequestLinux::ProcessNotifications(TMap<FString,FDirectoryWatchRequestLinux * > & RequestMap)
```

AST · строки 142–164

```
144 Вызывает checkf(IsInGameThread(), TEXT("INotify operations only support on main thread"))
146 Вызывает ProcessAllINotifyChanges()
150 Объявляет — TArray<FDirectoryWatchRequestLinux*> WatchRequestsToProcessThisFrame;
151 Вызывает WatchRequestsToProcessThisFrame.Reserve(RequestMap.Num())
152 Цикл — for (auto MapIt = RequestMap.CreateConstIterator(); MapIt; ++MapIt)
154   Вызывает WatchRequestsToProcessThisFrame.Add(MapIt.Value())
158 Перебор — for (FDirectoryWatchRequestLinux* WatchRequest : WatchRequestsToProcessThisFrame)
160   Вызывает WatchRequest->ProcessPendingNotifications()
163 Вызывает DumpINotifyErrorDetails(RequestMap)
```

<a id="sym-945791"></a>

## FDirectoryWatchRequestLinux::DumpStats

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 166 · function

```
void FDirectoryWatchRequestLinux::DumpStats(TMap<FString,FDirectoryWatchRequestLinux * > & RequestMap)
```

AST · строки 166–170

```
168 Записывает в GDumpStats значение true
169 Вызывает DumpINotifyErrorDetails(RequestMap)
```

<a id="sym-945792"></a>

## FDirectoryWatchRequestLinux::ProcessPendingNotifications

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 172 · function

```
void FDirectoryWatchRequestLinux::ProcessPendingNotifications()
```

AST · строки 172–206

```
175 Если (FileChanges.Num() > 0)
177   Объявляет — TMap<uint32, TArray<FFileChangeData>> FileChangeCache;
179   Перебор — for (const FWatchDelegate& Delegate : Delegates)
182     Объявляет — TArray<FFileChangeData>* CachedChanges = FileChangeCache.Find(Delegate.Value);
184     Если (CachedChanges)
186       Вызывает Delegate.Key.Execute(*CachedChanges)
188     Иначе
190       Объявляет — const bool bIncludeDirs = (Delegate.Value & IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges) != 0;
191       Объявляет — TArray<FFileChangeData>& Changes = FileChangeCache.Add(Delegate.Value);
193       Перебор — for (const TPair<FFileChangeData, bool>& FileChangeData : FileChanges)
195         Если (!FileChangeData.Value || bIncludeDirs)
197           Вызывает Changes.Add(FileChangeData.Key)
200       Вызывает Delegate.Key.Execute(Changes)
204   Вызывает FileChanges.Empty()
```

<a id="sym-945793"></a>

## FDirectoryWatchRequestLinux::WatchDirectoryTree

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 208 · function

```
void FDirectoryWatchRequestLinux::WatchDirectoryTree(const FString & RootAbsolutePath,TArray<TPair<FFileChangeData,bool>> * FileChangesPtr)
```

AST · строки 208–296

```
210 Вызывает checkf(IsInGameThread(), TEXT("INotify operations only support on main thread"))
212 Если (bEndWatchRequestInvoked || (GFileDescriptor == -1))
214   Завершает вызов без значения
218 Если (!RootAbsolutePath.StartsWith(WatchDirectory, ESearchCase::CaseSensitive))
220   Завершает вызов без значения
223 Если (FileChangesPtr)
225   Вызывает FileChangesPtr->Emplace(FFileChangeData(RootAbsolutePath, FFileChangeData::FCA_Added), true)
228 Если (!bWatchSubtree && (RootAbsolutePath != WatchDirectory))
230   Завершает вызов без значения
233 Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "Watching tree '%ls'", *RootAbsolutePath)
235 Объявляет — TArray<FString> AllFiles;
236 Если (bWatchSubtree)
238   Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectoryRecursively(*RootAbsolutePath, [&AllFiles, FileChangesPtr](const TCHAR* Name, bool bIsDirectory) { if (bIsDirectory) { AllFiles.Add(Name); } if (FileChangesPtr) { FileChangesPtr->Emplace(FFileChangeData(Name, FFileChangeData::FCA_Added), bIsDirectory); } return true; })
255 Вызывает AllFiles.Add(RootAbsolutePath)
257 Перебор — for (const FString& FolderName: AllFiles)
259   Объявляет — uint32 PathNameHash = GetPathNameHash(FolderName);
262   Если (!PathNameHashSet.Contains(PathNameHash))
265     Объявляет — int32 NotifyFilter = IN_CREATE | IN_MOVE | IN_MODIFY | IN_DELETE | IN_ONLYDIR;
266     Объявляет — int32 WatchDescriptor = inotify_add_watch(GFileDescriptor, TCHAR_TO_UTF8(*FolderName), NotifyFilter);
268     Если (WatchDescriptor == -1)
271       Если (errno == ENOSPC)
273         Объявляет — FString ErrorMsg = FString::Printf( TEXT("inotify_add_watch cannot watch folder %s (Out of inotify watches)"), *FolderName);
275         Вызывает SetINotifyErrorMsg(ErrorMsg)
277       Иначе
279         Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "inotify_add_watch cannot watch folder %ls (errno = %d, %ls)", *FolderName, errno, UTF8_TO_TCHAR(strerror(errno)))
283     Иначе
285       Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "+ Added WatchDescriptor %d for '%ls'", WatchDescriptor, *FolderName)
288       Объявляет — FWatchInfo WatchInfo{ FolderName, *this };
289       Вызывает GWatchDescriptorsToWatchInfo.Add(WatchDescriptor, WatchInfo)
292       Вызывает PathNameHashSet.Add(PathNameHash)
```

<a id="sym-945794"></a>

## FDirectoryWatchRequestLinux::WatchDirectoryTree::__anoneafaa18b0202

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 240 · function

```
FDirectoryWatchRequestLinux::WatchDirectoryTree::__anoneafaa18b0202(const TCHAR* Name, bool bIsDirectory)
```

Лямбда AST · строки 240–251

```
239 Захват лямбды — [&AllFiles, FileChangesPtr]
241 Если (bIsDirectory)
243   Вызывает AllFiles.Add(Name)
246 Если (FileChangesPtr)
248   Вызывает FileChangesPtr->Emplace(FFileChangeData(Name, FFileChangeData::FCA_Added), bIsDirectory)
250 Возвращает true
```

<a id="sym-945795"></a>

## FDirectoryWatchRequestLinux::UnwatchDirectoryTree

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 298 · function

```
void FDirectoryWatchRequestLinux::UnwatchDirectoryTree(const FString & RootAbsolutePath)
```

AST · строки 298–343

```
300 Вызывает checkf(IsInGameThread(), TEXT("INotify operations only support on main thread"))
302 Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "Unwatching tree '%ls'", *RootAbsolutePath)
304 Цикл — for (auto MapIt = GWatchDescriptorsToWatchInfo.CreateIterator(); MapIt; ++MapIt)
306   Объявляет — int WatchDescriptor = MapIt->Key;
307   Объявляет — const FWatchInfo& WatchInfo = MapIt->Value;
310   Если (&MapIt->Value.WatchRequest != this)
312     Переходит к следующей итерации — continue;
315   Если (WatchInfo.FolderName.StartsWith(RootAbsolutePath, ESearchCase::CaseSensitive))
317     Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "- Removing WatchDescriptor %d for '%ls'", WatchDescriptor, *WatchInfo.FolderName)
319     Вызывает PathNameHashSet.Remove(GetPathNameHash(WatchInfo.FolderName))
323     Вызывает MapIt.RemoveCurrent()
326     Если (!GWatchDescriptorsToWatchInfo.Contains(WatchDescriptor))
329       Объявляет — int RetVal = inotify_rm_watch(GFileDescriptor, WatchDescriptor);
331       Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "- inotify_rm_watch(%d): %d", WatchDescriptor, RetVal ? errno : 0)
335       Если (RetVal == -1 && errno != EINVAL)
337         Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "inotify_rm_watch cannot remove descriptor %d for folder '%ls' (errno = %d, %ls)", WatchDescriptor, *WatchInfo.FolderName, errno, ANSI_TO_TCHAR(strerror(errno)))
```

<a id="sym-945796"></a>

## INotifyFlagsToStr

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 345 · function

```
FString INotifyFlagsToStr(uint32 INotifyFlags)
```

AST · строки 345–374

```
347 Ветка препроцессора — #if UE_BUILD_SHIPPING
348   Возвращает FString()
349   Ветка препроцессора — #else
350     Объявляет — FString Ret = TEXT("[");
352     Операция — #define _XTAG(_x) if (INotifyFlags & _x) Ret += FString(TEXT(" ")) + TEXT(#_x)
353     Вызывает _XTAG(IN_ACCESS)
354     Вызывает _XTAG(IN_MODIFY)
355     Вызывает _XTAG(IN_ATTRIB)
356     Вызывает _XTAG(IN_CLOSE_WRITE)
357     Вызывает _XTAG(IN_CLOSE_NOWRITE)
358     Вызывает _XTAG(IN_OPEN)
359     Вызывает _XTAG(IN_MOVED_FROM)
360     Вызывает _XTAG(IN_MOVED_TO)
361     Вызывает _XTAG(IN_CREATE)
362     Вызывает _XTAG(IN_DELETE)
363     Вызывает _XTAG(IN_DELETE_SELF)
364     Вызывает _XTAG(IN_MOVE_SELF)
365     Вызывает _XTAG(IN_UNMOUNT)
366     Вызывает _XTAG(IN_Q_OVERFLOW)
367     Вызывает _XTAG(IN_IGNORED)
368     Вызывает _XTAG(IN_ISDIR)
369     Операция — #undef _XTAG
371     Обновляет Ret операцией += с TEXT(" ]")
372     Возвращает Ret
```

<a id="sym-945797"></a>

## FDirectoryWatchRequestLinux::ProcessNotifyChanges

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 376 · function

```
void FDirectoryWatchRequestLinux::ProcessNotifyChanges(const FString & FolderName,const struct inotify_event * Event)
```

AST · строки 376–456

```
378 Если (bEndWatchRequestInvoked)
380   Завершает вызов без значения
383 Объявляет — int WatchDescriptor = Event->wd;
384 Объявляет — bool bIsDir = (Event->mask & IN_ISDIR) != 0;
385 Объявляет — FFileChangeData::EFileChangeAction Action = FFileChangeData::FCA_Unknown;
386 Объявляет — FString AffectedFile = FolderName / UTF8_TO_TCHAR(Event->name);
388 Вызывает UE_LOGF(LogDirectoryWatcher, VeryVerbose, "Event: WatchDescriptor %d, mask 0x%08x, EventPath: '%ls' Event Name: '%ls' Len: %u %ls", WatchDescriptor, Event->mask, *FolderName, UTF8_TO_TCHAR(Event->name), Event->len, *INotifyFlagsToStr(Event->mask))
391 Если ((Event->mask & IN_CREATE) || (Event->mask & IN_MOVED_TO))
395   Если (bIsDir)
399     Вызывает WatchDirectoryTree(AffectedFile, &FileChanges)
401   Иначе
403     Записывает в Action значение FFileChangeData::FCA_Added
406 Иначе
406   Если (Event->mask & IN_MODIFY)
410     Записывает в Action значение FFileChangeData::FCA_Modified
413   Иначе
413     Если ((Event->mask & IN_DELETE_SELF) || (Event->mask & IN_UNMOUNT))
423       Вызывает checkf(bIsDir, TEXT("Watched item was file?"))
425       Если (bIsDir)
427         Вызывает UnwatchDirectoryTree(AffectedFile)
428         Записывает в Action значение FFileChangeData::FCA_Removed
431     Иначе
431       Если (Event->mask & IN_IGNORED)
435         Вызывает PathNameHashSet.Remove(GetPathNameHash(FolderName))
436         Вызывает GWatchDescriptorsToWatchInfo.Remove(WatchDescriptor)
438       Иначе
438         Если ((Event->mask & IN_DELETE) || (Event->mask & IN_MOVED_FROM))
444           Если (bIsDir)
446             Вызывает UnwatchDirectoryTree(AffectedFile)
449           Записывает в Action значение FFileChangeData::FCA_Removed
452 Если (Action != FFileChangeData::FCA_Unknown)
454   Вызывает FileChanges.Emplace(FFileChangeData(AffectedFile, Action), bIsDir)
```

<a id="sym-945798"></a>

## FDirectoryWatchRequestLinux::ProcessAllINotifyChanges

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 458 · function

```
void FDirectoryWatchRequestLinux::ProcessAllINotifyChanges()
```

AST с фрагментами · строки 458–508

```
460 Объявляет — uint8_t Buffer[EVENT_BUF_LEN] __attribute__ ((aligned(__alignof__(struct inotify_event))));
462 Если (GFileDescriptor == -1)
464   Завершает вызов без значения
468 Цикл — for (;;)
471   Объявляет — ssize_t Len = read(GFileDescriptor, Buffer, EVENT_BUF_LEN);
474   Если (Len == -1 && errno != EAGAIN)
476     Вызывает UE_LOGF(LogDirectoryWatcher, Error, "FDirectoryWatchRequestLinux::ProcessAllINotifyChanges() read() error (errno = %d, %ls)", errno, ANSI_TO_TCHAR(strerror(errno)))
478     Выходит из ближайшего цикла или switch — break;
481   Если (Len <= 0)
483     Выходит из ближайшего цикла или switch — break;
487   Объявляет — uint8_t* Ptr = Buffer;
488   Цикл с условием — while (Ptr < Buffer + Len)
490     Объявляет — const struct inotify_event* Event;
492     Записывает в Event значение reinterpret_cast<const struct inotify_event *>(Ptr)
493     Обновляет Ptr операцией += с EVENT_SIZE + Event->len
496     Если ((Event->wd != -1) && (Event->mask & IN_Q_OVERFLOW) == 0)
498       Объявляет — TArray<FWatchInfo> WatchInfos;
499       Вызывает GWatchDescriptorsToWatchInfo.MultiFind(Event->wd, WatchInfos)
501       Перебор — for (FWatchInfo& WatchInfo : WatchInfos)
503         Вызывает WatchInfo.WatchRequest.ProcessNotifyChanges(WatchInfo.FolderName, Event)
```

<a id="sym-945799"></a>

## get_inotify_procfs_value

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 510 · function

```
uint32 get_inotify_procfs_value(const char * FileName)
```

AST · строки 510–529

```
512 Объявляет — char Buf[256];
513 Объявляет — uint32 InterfaceVal = 0;
515 Вызывает snprintf(Buf, sizeof(Buf), "/proc/sys/fs/inotify/%s", FileName)
516 Записывает в Buf[sizeof(Buf) - 1] значение 0
518 Объявляет — FILE* FilePtr = fopen(Buf, "r");
519 Если (FilePtr)
521   Если (fscanf(FilePtr, "%u", &InterfaceVal) != 1)
523     Записывает в InterfaceVal значение 0
525   Вызывает fclose(FilePtr)
528 Возвращает InterfaceVal
```

<a id="sym-945800"></a>

## FDirectoryWatchRequestLinux::SetINotifyErrorMsg

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 531 · function

```
void FDirectoryWatchRequestLinux::SetINotifyErrorMsg(const FString & ErrorMsg)
```

AST · строки 531–537

```
533 Если (!GINotifyErrorMsg.Len())
535   Записывает в GINotifyErrorMsg значение ErrorMsg
```

<a id="sym-945801"></a>

## GetLinkName

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 539 · function

```
FString GetLinkName(const char * Pathname)
```

AST · строки 539–551

```
541 Объявляет — FString Result;
542 Объявляет — char Filename[PATH_MAX + 1];
544 Объявляет — ssize_t Ret = readlink(Pathname, Filename, sizeof(Filename));
545 Если ((Ret > 0) && (Ret < sizeof(Filename)))
547   Записывает в Filename[Ret] значение 0
548   Записывает в Result значение Filename
550 Возвращает Result
```

<a id="sym-945802"></a>

## INotifyParseFDInfoFile

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 553 · function

```
uint32 INotifyParseFDInfoFile(const FString & Executable,int Pid,const char * d_name)
```

AST · строки 553–579

```
555 Объявляет — uint32 INotifyCount = 0;
557 Объявляет — FILE* FilePtr = fopen(d_name, "r");
558 Если (FilePtr)
560   Объявляет — char line_buf[256];
562   Цикл — for (;;)
564     Если (!fgets(line_buf, sizeof(line_buf), FilePtr))
566       Выходит из ближайшего цикла или switch — break;
569     Если (!strncmp(line_buf, "inotify ", 8))
571       Операция — INotifyCount++
575   Вызывает fclose(FilePtr)
578 Возвращает INotifyCount
```

<a id="sym-945803"></a>

## INotifyParseFDDir

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 581 · function

```
void INotifyParseFDDir(const FString & Executable,int Pid,uint32 & INotifyCountTotal,uint32 & INotifyInstancesTotal)
```

AST с фрагментами · строки 581–639

```
583 Объявляет — char Buf[256];
584 Объявляет — uint32 INotifyCount = 0;
585 Объявляет — uint32 INotifyInstances = 0;
587 Вызывает snprintf(Buf, sizeof(Buf), "/proc/%d/fd", Pid)
588 Записывает в Buf[sizeof(Buf) - 1] значение 0
590 Объявляет — DIR* dir_fd = opendir(Buf);
591 Если (dir_fd)
593   Цикл — for (;;)
595     Объявляет — struct dirent* dp_fd = readdir(dir_fd);
596     Если (!dp_fd)
598       Выходит из ближайшего цикла или switch — break;
601     Если ((dp_fd->d_type == DT_LNK) && isdigit(dp_fd->d_name[0]))
603       Вызывает snprintf(Buf, sizeof(Buf), "/proc/%d/fd/%s", Pid, dp_fd->d_name)
604       Записывает в Buf[sizeof(Buf) - 1] значение 0
606       Объявляет — FString Filename = GetLinkName(Buf);
607       Если (Filename == TEXT("anon_inode:inotify"))
609         Вызывает snprintf(Buf, sizeof(Buf), "/proc/%d/fdinfo/%s", Pid, dp_fd->d_name)
610         Записывает в Buf[sizeof(Buf) - 1] значение 0
612         Объявляет — uint32 Count = INotifyParseFDInfoFile(Executable, Pid, Buf);
613         Если (Count)
615           Операция — INotifyInstances++
616           Обновляет INotifyCount операцией += с Count
622   Вызывает closedir(dir_fd)
625 Если (INotifyCount)
627   Объявляет — FString ExeName = FPaths::GetCleanFilename(Executable);
629   Ветка препроцессора — #if !VERBOSE_STATS
630     Если (Pid == getpid())
630       Операция — 
633   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "  %ls (pid %d) watches:%u instances:%u", *ExeName, Pid, INotifyCount, INotifyInstances)
636   Обновляет INotifyCountTotal операцией += с INotifyCount
637   Обновляет INotifyInstancesTotal операцией += с INotifyInstances
```

<a id="sym-945804"></a>

## INotifyDumpProcessStats

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 641 · function

```
void INotifyDumpProcessStats()
```

AST · строки 641–677

```
643 Объявляет — uint32 INotifyCountTotal = 0;
644 Объявляет — uint32 INotifyInstancesTotal = 0;
646 Объявляет — DIR* dir_proc = opendir("/proc");
647 Если (dir_proc)
649   Цикл — for (;;)
651     Объявляет — struct dirent* dp_proc = readdir(dir_proc);
652     Если (!dp_proc)
654       Выходит из ближайшего цикла или switch — break;
657     Если ((dp_proc->d_type == DT_DIR) && isdigit(dp_proc->d_name[0]))
659       Объявляет — char Buf[256];
660       Объявляет — int32 Pid = atoi(dp_proc->d_name);
662       Вызывает snprintf(Buf, sizeof(Buf), "/proc/%d/exe", Pid)
663       Записывает в Buf[sizeof(Buf) - 1] значение 0
665       Объявляет — FString Executable = GetLinkName(Buf);
666       Если (Executable.Len())
668         Вызывает INotifyParseFDDir(Executable, Pid, INotifyCountTotal, INotifyInstancesTotal)
673   Вызывает closedir(dir_proc)
676 Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Total inotify Watches:%u Instances:%u", INotifyCountTotal, INotifyInstancesTotal)
```

<a id="sym-945805"></a>

## FDirectoryWatchRequestLinux::DumpINotifyErrorDetails

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 679 · function

```
void FDirectoryWatchRequestLinux::DumpINotifyErrorDetails(TMap<FString,FDirectoryWatchRequestLinux * > & RequestMap)
```

AST · строки 679–742

```
681 Если (!GDumpStats)
683   Если (GDumpedError || !GINotifyErrorMsg.Len())
685     Завершает вызов без значения
687   Записывает в GDumpedError значение true
689   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "inotify error: %ls", *GINotifyErrorMsg)
691 Записывает в GDumpStats значение false
693 Ветка препроцессора — #if VERBOSE_STATS
694   Объявляет — uint32 MaxQueuedEvents = get_inotify_procfs_value("max_queued_events");
695   Объявляет — uint32 MaxUserInstances = get_inotify_procfs_value("max_user_instances");
696   Объявляет — uint32 MaxUserWatches = get_inotify_procfs_value("max_user_watches");
698   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "inotify limits")
699   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "  max_queued_events: %u", MaxQueuedEvents)
700   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "  max_user_instances: %u", MaxUserInstances)
701   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "  max_user_watches: %u", MaxUserWatches)
704 Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "inotify per-process stats")
705 Вызывает INotifyDumpProcessStats()
707 Объявляет — uint32 Count = 0;
708 Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Current watch requests")
710 Цикл — for (auto MapIt = RequestMap.CreateConstIterator(); MapIt; ++MapIt)
712   Объявляет — uint32 DirCount = 1;
713   Объявляет — FDirectoryWatchRequestLinux &WatchRequest = *MapIt.Value();
715   Если (!IPlatformFile::GetPlatformPhysical().DirectoryExists(*WatchRequest.WatchDirectory))
717     Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "  %ls: %u watches (dir does not exist)", *WatchRequest.WatchDirectory, WatchRequest.PathNameHashSet.Num())
720   Иначе
723     Если (WatchRequest.bWatchSubtree)
725       Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectoryRecursively(*WatchRequest.WatchDirectory, [&DirCount](const TCHAR* Name, bool bIsDirectory) { DirCount += bIsDirectory; return true; })
733     Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "  %ls: %u watches (%u total dirs)", *WatchRequest.WatchDirectory, WatchRequest.PathNameHashSet.Num(), DirCount)
736     Обновляет Count операцией += с WatchRequest.PathNameHashSet.Num()
740 Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Total UE inotify Watches:%u WatchDescriptors:%u Instances:%u ", Count, GWatchDescriptorsToWatchInfo.Num(), RequestMap.Num())
```

<a id="sym-945806"></a>

## FDirectoryWatchRequestLinux::DumpINotifyErrorDetails::__anoneafaa18b0302

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 727 · function

```
FDirectoryWatchRequestLinux::DumpINotifyErrorDetails::__anoneafaa18b0302(const TCHAR* Name, bool bIsDirectory)
```

Лямбда AST · строки 727–730

```
726 Захват лямбды — [&DirCount]
728 Обновляет DirCount операцией += с bIsDirectory
729 Возвращает true
```

<a id="sym-945807"></a>

## INotifyCommandHandler

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 746 · function

```
bool INotifyCommandHandler(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 746–756

```
748 Если (FParse::Command(&Cmd, TEXT("DumpINotifyStats")))
750   Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Dumping inotify stats")
751   Записывает в GDumpStats значение true
752   Возвращает true
755 Возвращает false
```

<a id="sym-945808"></a>

## FDirectoryWatchRequestLinuxExecs

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.cpp, строка 758 · prototype

```
FStaticSelfRegisteringExec FDirectoryWatchRequestLinuxExecs(INotifyCommandHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-945809"></a>

## FDirectoryWatchRequestLinux::FDirectoryWatchRequestLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 13 · prototype

```
FDirectoryWatchRequestLinux::FDirectoryWatchRequestLinux()
```

[Разбор связанной реализации](symbols-0946.md#sym-945781)

<a id="sym-945810"></a>

## FDirectoryWatchRequestLinux::~FDirectoryWatchRequestLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 14 · prototype

```
FDirectoryWatchRequestLinux::~FDirectoryWatchRequestLinux()
```

[Разбор связанной реализации](symbols-0946.md#sym-945782)

<a id="sym-945811"></a>

## FDirectoryWatchRequestLinux::Init

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 17 · prototype

```
bool FDirectoryWatchRequestLinux::Init(const FString & InDirectory,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945784)

Комментарий исходника

```
Sets up the directory handle and request information
```

<a id="sym-945812"></a>

## FDirectoryWatchRequestLinux::AddDelegate

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 20 · prototype

```
FDelegateHandle FDirectoryWatchRequestLinux::AddDelegate(const IDirectoryWatcher::FDirectoryChanged & InDelegate,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945785)

Комментарий исходника

```
Adds a delegate to get fired when the directory changes
```

<a id="sym-945813"></a>

## FDirectoryWatchRequestLinux::RemoveDelegate

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 22 · prototype

```
bool FDirectoryWatchRequestLinux::RemoveDelegate(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945786)

Комментарий исходника

```
Removes a delegate to get fired when the directory changes
```

<a id="sym-945814"></a>

## FDirectoryWatchRequestLinux::HasDelegates

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 24 · prototype

```
bool FDirectoryWatchRequestLinux::HasDelegates() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945788)

Комментарий исходника

```
Returns true if this request has any delegates listening to directory changes
```

<a id="sym-945815"></a>

## FDirectoryWatchRequestLinux::EndWatchRequest

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 26 · prototype

```
void FDirectoryWatchRequestLinux::EndWatchRequest()
```

[Разбор связанной реализации](symbols-0946.md#sym-945789)

Комментарий исходника

```
Prepares the request for deletion
```

<a id="sym-945816"></a>

## FDirectoryWatchRequestLinux::ProcessNotifications

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 29 · prototype

```
void FDirectoryWatchRequestLinux::ProcessNotifications(TMap<FString,FDirectoryWatchRequestLinux * > & RequestMap)
```

[Разбор связанной реализации](symbols-0946.md#sym-945790)

Комментарий исходника

```
Call ProcessPendingNotifications on each delegate
```

<a id="sym-945817"></a>

## FDirectoryWatchRequestLinux::DumpStats

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 32 · prototype

```
void FDirectoryWatchRequestLinux::DumpStats(TMap<FString,FDirectoryWatchRequestLinux * > & RequestMap)
```

[Разбор связанной реализации](symbols-0946.md#sym-945791)

Комментарий исходника

```
Dump inotify stats
```

<a id="sym-945818"></a>

## FDirectoryWatchRequestLinux::ProcessPendingNotifications

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 37 · prototype

```
void FDirectoryWatchRequestLinux::ProcessPendingNotifications()
```

[Разбор связанной реализации](symbols-0946.md#sym-945792)

Комментарий исходника

```
Triggers all pending file change notifications
```

<a id="sym-945819"></a>

## FDirectoryWatchRequestLinux::WatchDirectoryTree

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 40 · prototype

```
void FDirectoryWatchRequestLinux::WatchDirectoryTree(const FString & RootAbsolutePath,TArray<TPair<FFileChangeData,bool>> * FileChanges)
```

[Разбор связанной реализации](symbols-0946.md#sym-945793)

Комментарий исходника

```
Adds watches for all files (and subdirectories) in a directory.
```

<a id="sym-945820"></a>

## FDirectoryWatchRequestLinux::UnwatchDirectoryTree

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 43 · prototype

```
void FDirectoryWatchRequestLinux::UnwatchDirectoryTree(const FString & RootAbsolutePath)
```

[Разбор связанной реализации](symbols-0946.md#sym-945795)

Комментарий исходника

```
Removes all watches for path
```

<a id="sym-945821"></a>

## FDirectoryWatchRequestLinux::Shutdown

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 45 · prototype

```
void FDirectoryWatchRequestLinux::Shutdown()
```

[Разбор связанной реализации](symbols-0946.md#sym-945783)

<a id="sym-945822"></a>

## FDirectoryWatchRequestLinux::ProcessNotifyChanges

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 47 · prototype

```
void FDirectoryWatchRequestLinux::ProcessNotifyChanges(const FString & FolderName,const struct inotify_event * Event)
```

[Разбор связанной реализации](symbols-0946.md#sym-945797)

<a id="sym-945823"></a>

## FDirectoryWatchRequestLinux::ProcessAllINotifyChanges

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 49 · prototype

```
void FDirectoryWatchRequestLinux::ProcessAllINotifyChanges()
```

[Разбор связанной реализации](symbols-0946.md#sym-945798)

<a id="sym-945824"></a>

## FDirectoryWatchRequestLinux::SetINotifyErrorMsg

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 51 · prototype

```
void FDirectoryWatchRequestLinux::SetINotifyErrorMsg(const FString & ErrorMsg)
```

[Разбор связанной реализации](symbols-0946.md#sym-945800)

<a id="sym-945825"></a>

## FDirectoryWatchRequestLinux::DumpINotifyErrorDetails

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatchRequestLinux.h, строка 52 · prototype

```
void FDirectoryWatchRequestLinux::DumpINotifyErrorDetails(TMap<FString,FDirectoryWatchRequestLinux * > & RequestMap)
```

[Разбор связанной реализации](symbols-0946.md#sym-945805)

<a id="sym-945826"></a>

## FDirectoryWatcherLinux::FDirectoryWatcherLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.cpp, строка 6 · function

```
FDirectoryWatcherLinux::FDirectoryWatcherLinux()
```

Выполняет присваивание NumRequests из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6–9

```
8 Записывает в NumRequests значение 0
```

<a id="sym-945827"></a>

## FDirectoryWatcherLinux::~FDirectoryWatcherLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.cpp, строка 11 · function

```
FDirectoryWatcherLinux::~FDirectoryWatcherLinux()
```

AST · строки 11–39

```
13 Если (RequestMap.Num() != 0)
16   Цикл — for (TMap<FString, FDirectoryWatchRequestLinux*>::TConstIterator RequestIt(RequestMap); RequestIt; ++RequestIt)
18     Если (ensure(RequestIt.Value()))
20       Операция — delete RequestIt.Value()
21       Операция — NumRequests--
25   Вызывает RequestMap.Empty()
28 Если (RequestsPendingDelete.Num() != 0)
30   Цикл — for (int32 RequestIdx = 0; RequestIdx < RequestsPendingDelete.Num(); ++RequestIdx)
32     Операция — delete RequestsPendingDelete[RequestIdx]
33     Операция — NumRequests--
38 Вызывает ensure(NumRequests == 0)
```

<a id="sym-945828"></a>

## FDirectoryWatcherLinux::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.cpp, строка 41 · function

```
bool FDirectoryWatcherLinux::RegisterDirectoryChangedCallback_Handle(const FString & InDirectory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

AST · строки 41–75

```
44 Объявляет — FString WatchDirectory = FPaths::ConvertRelativePathToFull(InDirectory);
45 Объявляет — FDirectoryWatchRequestLinux** RequestPtr = RequestMap.Find(WatchDirectory);
46 Объявляет — FDirectoryWatchRequestLinux* Request = NULL;
48 Если (RequestPtr)
51   Вызывает check (*RequestPtr)
53   Записывает в Request значение *RequestPtr
55 Иначе
57   Записывает в Request значение new FDirectoryWatchRequestLinux()
58   Операция — NumRequests++
61   Если (!Request->Init(WatchDirectory, Flags))
63     Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Failed to begin reading directory changes for %ls.", *WatchDirectory)
64     Операция — delete Request
65     Операция — NumRequests--
66     Возвращает false
69   Вызывает RequestMap.Add(WatchDirectory, Request)
72 Записывает в OutHandle значение Request->AddDelegate(InDelegate, Flags)
74 Возвращает true
```

<a id="sym-945829"></a>

## FDirectoryWatcherLinux::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.cpp, строка 78 · function

```
bool FDirectoryWatcherLinux::UnregisterDirectoryChangedCallback_Handle(const FString & InDirectory,FDelegateHandle InHandle)
```

AST · строки 78–109

```
81 Объявляет — FString WatchDirectory = FPaths::ConvertRelativePathToFull(InDirectory);
82 Объявляет — FDirectoryWatchRequestLinux** RequestPtr = RequestMap.Find(WatchDirectory);
84 Если (RequestPtr)
87   Вызывает check (*RequestPtr)
89   Объявляет — FDirectoryWatchRequestLinux* Request = *RequestPtr;
91   Если (Request->RemoveDelegate(InHandle))
93     Если (!Request->HasDelegates())
96       Вызывает RequestMap.Remove(WatchDirectory)
97       Вызывает RequestsPendingDelete.AddUnique(Request)
100       Вызывает Request->EndWatchRequest()
103     Возвращает true
108 Возвращает false
```

<a id="sym-945830"></a>

## FDirectoryWatcherLinux::Tick

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.cpp, строка 111 · function

```
void FDirectoryWatcherLinux::Tick(float DeltaSeconds)
```

AST · строки 111–123

```
114 Цикл — for (int32 RequestIdx = RequestsPendingDelete.Num() - 1; RequestIdx >= 0; --RequestIdx)
116   Объявляет — FDirectoryWatchRequestLinux* Request = RequestsPendingDelete[RequestIdx];
117   Операция — delete Request
118   Операция — NumRequests--
119   Вызывает RequestsPendingDelete.RemoveAt(RequestIdx)
122 Вызывает FDirectoryWatchRequestLinux::ProcessNotifications(RequestMap)
```

<a id="sym-945831"></a>

## FDirectoryWatcherLinux::DumpStats

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.cpp, строка 125 · function

```
bool FDirectoryWatcherLinux::DumpStats()
```

AST · строки 125–129

```
127 Вызывает FDirectoryWatchRequestLinux::DumpStats(RequestMap)
128 Возвращает true
```

<a id="sym-945832"></a>

## FDirectoryWatcherLinux::FDirectoryWatcherLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.h, строка 13 · prototype

```
FDirectoryWatcherLinux::FDirectoryWatcherLinux()
```

[Разбор связанной реализации](symbols-0946.md#sym-945826)

<a id="sym-945833"></a>

## FDirectoryWatcherLinux::~FDirectoryWatcherLinux

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.h, строка 14 · prototype

```
FDirectoryWatcherLinux::~FDirectoryWatcherLinux()
```

[Разбор связанной реализации](symbols-0946.md#sym-945827)

<a id="sym-945834"></a>

## FDirectoryWatcherLinux::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.h, строка 16 · prototype

```
bool FDirectoryWatcherLinux::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945828)

<a id="sym-945835"></a>

## FDirectoryWatcherLinux::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.h, строка 17 · prototype

```
bool FDirectoryWatcherLinux::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945829)

<a id="sym-945836"></a>

## FDirectoryWatcherLinux::Tick

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.h, строка 18 · prototype

```
void FDirectoryWatcherLinux::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0946.md#sym-945830)

<a id="sym-945837"></a>

## FDirectoryWatcherLinux::DumpStats

Source/Developer/DirectoryWatcher/Private/Linux/DirectoryWatcherLinux.h, строка 19 · prototype

```
bool FDirectoryWatcherLinux::DumpStats()
```

[Разбор связанной реализации](symbols-0946.md#sym-945831)

<a id="sym-945838"></a>

## DirectoryWatchMacCallback

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 8 · function

```
void DirectoryWatchMacCallback(ConstFSEventStreamRef StreamRef,void * WatchRequestPtr,size_t EventCount,void * EventPaths,const FSEventStreamEventFlags EventFlags[],const FSEventStreamEventId EventIDs[])
```

AST · строки 8–15

```
10 Объявляет — FDirectoryWatchRequestMac* WatchRequest = (FDirectoryWatchRequestMac*)WatchRequestPtr;
11 Вызывает check(WatchRequest)
12 Вызывает check(WatchRequest->EventStream == StreamRef)
14 Вызывает WatchRequest->ProcessChanges( EventCount, EventPaths, EventFlags)
```

<a id="sym-945839"></a>

## FDirectoryWatchRequestMac::FDirectoryWatchRequestMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 19 · function

```
FDirectoryWatchRequestMac::FDirectoryWatchRequestMac()
```

AST · строки 19–23

```
20 Инициализирует — : bRunning(false) , bEndWatchRequestInvoked(false)
22 Пустое тело функции.
```

<a id="sym-945840"></a>

## FDirectoryWatchRequestMac::~FDirectoryWatchRequestMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 25 · function

```
FDirectoryWatchRequestMac::~FDirectoryWatchRequestMac()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Shutdown()
```

<a id="sym-945841"></a>

## FDirectoryWatchRequestMac::Shutdown

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 30 · function

```
void FDirectoryWatchRequestMac::Shutdown(void)
```

AST · строки 30–42

```
32 Если ( bRunning )
34   Вызывает check(EventStream)
36   Вызывает FSEventStreamStop(EventStream)
37   Вызывает FSEventStreamInvalidate(EventStream)
38   Вызывает FSEventStreamRelease(EventStream)
40   Записывает в bRunning значение false
```

<a id="sym-945842"></a>

## FDirectoryWatchRequestMac::Init

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 44 · function

```
bool FDirectoryWatchRequestMac::Init(const FString & InDirectory)
```

AST · строки 44–98

```
46 Если ( InDirectory.Len() == 0 )
49   Возвращает false
52 Если ( bRunning )
54   Вызывает Shutdown()
57 Записывает в bEndWatchRequestInvoked значение false
60 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(InDirectory);
63 Объявляет — CFStringRef FullPathMac = FPlatformString::TCHARToCFString(*FullPath);
64 Объявляет — CFArrayRef PathsToWatch = CFArrayCreate(NULL, (const void**)&FullPathMac, 1, NULL);
66 Объявляет — CFAbsoluteTime Latency = 0.2;
68 Объявляет — FSEventStreamContext Context;
69 Записывает в Context.version значение 0
70 Записывает в Context.info значение this
71 Записывает в Context.retain значение NULL
72 Записывает в Context.release значение NULL
73 Записывает в Context.copyDescription значение NULL
75 Записывает в EventStream значение FSEventStreamCreate( NULL, &DirectoryWatchMacCallback, &Context, PathsToWatch, kFSEventStreamEventIdSinceNow, Latency, kFSEventStreamCreateFlagUseCFTypes | kFSEventStreamCreateFlagNoDefer | kFSEventStreamCreateFlagFileEvents )
84 Вызывает CFRelease(PathsToWatch)
85 Вызывает CFRelease(FullPathMac)
87 Если ( !EventStream )
89   Возвращает false
92 Вызывает FSEventStreamSetDispatchQueue( EventStream, dispatch_get_main_queue() )
93 Вызывает FSEventStreamStart( EventStream )
95 Записывает в bRunning значение true
97 Возвращает true
```

<a id="sym-945843"></a>

## FDirectoryWatchRequestMac::AddDelegate

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 100 · function

```
FDelegateHandle FDirectoryWatchRequestMac::AddDelegate(const IDirectoryWatcher::FDirectoryChanged & InDelegate,uint32 Flags)
```

AST · строки 100–104

```
102 Вызывает Delegates.Emplace(InDelegate, Flags)
103 Возвращает Delegates.Last().Key.GetHandle()
```

<a id="sym-945844"></a>

## FDirectoryWatchRequestMac::RemoveDelegate

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 106 · function

```
bool FDirectoryWatchRequestMac::RemoveDelegate(FDelegateHandle InHandle)
```

AST · строки 106–111

```
108 Возвращает Delegates.RemoveAll([=](const FWatchDelegate& Delegate) { return Delegate.Key.GetHandle() == InHandle; }) != 0
```

<a id="sym-945845"></a>

## FDirectoryWatchRequestMac::RemoveDelegate::__anon7c89876d0102

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 108 · function

```
FDirectoryWatchRequestMac::RemoveDelegate::__anon7c89876d0102(const FWatchDelegate& Delegate)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [=]
109 Возвращает Delegate.Key.GetHandle() == InHandle
```

<a id="sym-945846"></a>

## FDirectoryWatchRequestMac::HasDelegates

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 113 · function

```
bool FDirectoryWatchRequestMac::HasDelegates() const
```

AST · строки 113–116

```
115 Возвращает Delegates.Num() > 0
```

<a id="sym-945847"></a>

## FDirectoryWatchRequestMac::EndWatchRequest

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 118 · function

```
void FDirectoryWatchRequestMac::EndWatchRequest()
```

Выполняет присваивание bEndWatchRequestInvoked из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в bEndWatchRequestInvoked значение true
```

<a id="sym-945848"></a>

## FDirectoryWatchRequestMac::ProcessPendingNotifications

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 123 · function

```
void FDirectoryWatchRequestMac::ProcessPendingNotifications()
```

AST · строки 123–166

```
125 Объявляет — bool bNeedsEmpty = false;
128 Объявляет — FReadScopeLock Lock(FileChangesLock);
131 Если ( FileChanges.Num() > 0 )
133   Объявляет — TMap<uint32, TArray<FFileChangeData>> FileChangeCache;
134   Перебор — for (const FWatchDelegate& Delegate : Delegates)
137     Объявляет — TArray<FFileChangeData>* CachedChanges = FileChangeCache.Find(Delegate.Value);
138     Если (CachedChanges)
140       Вызывает Delegate.Key.Execute(*CachedChanges)
142     Иначе
144       Объявляет — const bool bIncludeDirs = (Delegate.Value & IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges) != 0;
145       Объявляет — TArray<FFileChangeData>& Changes = FileChangeCache.Add(Delegate.Value);
146       Перебор — for (const TPair<FFileChangeData, bool>& FileChangeData : FileChanges)
149         Если (!FileChangeData.Value || bIncludeDirs)
151           Вызывает Changes.Add(FileChangeData.Key)
154       Вызывает Delegate.Key.Execute(Changes)
158   Записывает в bNeedsEmpty значение true
161 Если (bNeedsEmpty)
163   Объявляет — FWriteScopeLock Lock(FileChangesLock);
164   Вызывает FileChanges.Empty()
```

<a id="sym-945849"></a>

## FDirectoryWatchRequestMac::ProcessChanges

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.cpp, строка 168 · function

```
void FDirectoryWatchRequestMac::ProcessChanges(size_t EventCount,void * EventPaths,const FSEventStreamEventFlags EventFlags[])
```

AST с фрагментами · строки 168–251

```
170 Если ( bEndWatchRequestInvoked )
173   Завершает вызов без значения
176 Объявляет — FWriteScopeLock Lock(FileChangesLock);
178 Объявляет — CFArrayRef EventPathArray = (CFArrayRef)EventPaths;
180 Цикл — for( size_t EventIndex = 0; EventIndex < EventCount; ++EventIndex )
182   Объявляет — const FSEventStreamEventFlags Flags = EventFlags[EventIndex];
183   Если ( !(Flags & kFSEventStreamEventFlagItemIsFile) && !(Flags & kFSEventStreamEventFlagItemIsDir) )
186     Переходит к следующей итерации — continue;
191   Объявляет — FFileChangeData::EFileChangeAction Action;
193   Объявляет — const bool bFileAdded = ( Flags & kFSEventStreamEventFlagItemCreated );
194   Объявляет — const bool bFileRenamed = ( Flags & kFSEventStreamEventFlagItemRenamed );
195   Объявляет — const bool bFileModified = ( Flags & kFSEventStreamEventFlagItemModified );
196   Объявляет — const bool bFileRemoved = ( Flags & kFSEventStreamEventFlagItemRemoved );
198   Объявляет — bool bFileNeedsChecking = false;
203   Если ( bFileModified )
205     Записывает в bFileNeedsChecking значение true
206     Записывает в Action значение FFileChangeData::FCA_Modified
208   Иначе
208     Если ( bFileRenamed )
211       Записывает в bFileNeedsChecking значение true
212       Записывает в Action значение FFileChangeData::FCA_Added
214     Иначе
214       Если ( bFileAdded )
216         Если ( bFileRemoved )
220           Записывает в bFileNeedsChecking значение true
222         Записывает в Action значение FFileChangeData::FCA_Added
224       Иначе
224         Если ( bFileRemoved )
226           Записывает в Action значение FFileChangeData::FCA_Removed
228         Иначе
231           Переходит к следующей итерации — continue;
234   Объявляет — const bool bIsDir = ( Flags & kFSEventStreamEventFlagItemIsDir ) != 0;
236   Объявляет — const FString FilePath = UTF8_TO_TCHAR(([[(NSString*)(CFStringRef)CFArrayGetValueAtIndex(EventPathArray,EventIndex) precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding]));
239   Если ( bFileNeedsChecking )
241     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
242     Объявляет — const bool bExists = bIsDir ? PlatformFile.DirectoryExists(*FilePath) : PlatformFile.FileExists(*FilePath);
243     Если ( !bExists )
245       Записывает в Action значение FFileChangeData::FCA_Removed
249   Вызывает FileChanges.Emplace(FFileChangeData(FilePath, Action), bIsDir)
```

<a id="sym-945850"></a>

## FDirectoryWatchRequestMac::FDirectoryWatchRequestMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 17 · prototype

```
FDirectoryWatchRequestMac::FDirectoryWatchRequestMac()
```

[Разбор связанной реализации](symbols-0946.md#sym-945839)

<a id="sym-945851"></a>

## FDirectoryWatchRequestMac::~FDirectoryWatchRequestMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 18 · prototype

```
FDirectoryWatchRequestMac::~FDirectoryWatchRequestMac()
```

[Разбор связанной реализации](symbols-0946.md#sym-945840)

<a id="sym-945852"></a>

## FDirectoryWatchRequestMac::Init

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 21 · prototype

```
bool FDirectoryWatchRequestMac::Init(const FString & InDirectory)
```

[Разбор связанной реализации](symbols-0946.md#sym-945842)

Комментарий исходника

```
Sets up the directory handle and request information
```

<a id="sym-945853"></a>

## FDirectoryWatchRequestMac::AddDelegate

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 24 · prototype

```
FDelegateHandle FDirectoryWatchRequestMac::AddDelegate(const IDirectoryWatcher::FDirectoryChanged & InDelegate,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945843)

Комментарий исходника

```
Adds a delegate to get fired when the directory changes
```

<a id="sym-945854"></a>

## FDirectoryWatchRequestMac::RemoveDelegate

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 26 · prototype

```
bool FDirectoryWatchRequestMac::RemoveDelegate(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945844)

Комментарий исходника

```
Removes a delegate to get fired when the directory changes
```

<a id="sym-945855"></a>

## FDirectoryWatchRequestMac::HasDelegates

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 28 · prototype

```
bool FDirectoryWatchRequestMac::HasDelegates() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945846)

Комментарий исходника

```
Returns true if this request has any delegates listening to directory changes
```

<a id="sym-945856"></a>

## FDirectoryWatchRequestMac::EndWatchRequest

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 30 · prototype

```
void FDirectoryWatchRequestMac::EndWatchRequest()
```

[Разбор связанной реализации](symbols-0946.md#sym-945847)

Комментарий исходника

```
Prepares the request for deletion
```

<a id="sym-945857"></a>

## FDirectoryWatchRequestMac::ProcessPendingNotifications

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 32 · prototype

```
void FDirectoryWatchRequestMac::ProcessPendingNotifications()
```

[Разбор связанной реализации](symbols-0946.md#sym-945848)

Комментарий исходника

```
Triggers all pending file change notifications
```

<a id="sym-945858"></a>

## FDirectoryWatchRequestMac::ProcessChanges

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 49 · prototype

```
void FDirectoryWatchRequestMac::ProcessChanges(size_t EventCount,void * EventPaths,const FSEventStreamEventFlags EventFlags[])
```

[Разбор связанной реализации](symbols-0946.md#sym-945849)

<a id="sym-945859"></a>

## FDirectoryWatchRequestMac::Shutdown

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatchRequestMac.h, строка 50 · prototype

```
void FDirectoryWatchRequestMac::Shutdown(void)
```

[Разбор связанной реализации](symbols-0946.md#sym-945841)

<a id="sym-945860"></a>

## FDirectoryWatcherMac::FDirectoryWatcherMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.cpp, строка 7 · function

```
FDirectoryWatcherMac::FDirectoryWatcherMac()
```

Выполняет присваивание NumRequests из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в NumRequests значение 0
```

<a id="sym-945861"></a>

## FDirectoryWatcherMac::~FDirectoryWatcherMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.cpp, строка 12 · function

```
FDirectoryWatcherMac::~FDirectoryWatcherMac()
```

AST · строки 12–40

```
14 Если ( RequestMap.Num() != 0 )
17   Цикл — for (TMap<FString, FDirectoryWatchRequestMac*>::TConstIterator RequestIt(RequestMap); RequestIt; ++RequestIt)
19     Если ( ensure(RequestIt.Value()) )
21       Операция — delete RequestIt.Value()
22       Операция — NumRequests--
26   Вызывает RequestMap.Empty()
29 Если ( RequestsPendingDelete.Num() != 0 )
31   Цикл — for ( int32 RequestIdx = 0; RequestIdx < RequestsPendingDelete.Num(); ++RequestIdx )
33     Операция — delete RequestsPendingDelete[RequestIdx]
34     Операция — NumRequests--
39 Вызывает ensure(NumRequests == 0)
```

<a id="sym-945862"></a>

## FDirectoryWatcherMac::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.cpp, строка 42 · function

```
bool FDirectoryWatcherMac::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

AST · строки 42–74

```
44 Объявляет — FDirectoryWatchRequestMac** RequestPtr = RequestMap.Find(Directory);
45 Объявляет — FDirectoryWatchRequestMac* Request = NULL;
47 Если ( RequestPtr )
50   Вызывает check (*RequestPtr)
52   Записывает в Request значение *RequestPtr
54 Иначе
56   Записывает в Request значение new FDirectoryWatchRequestMac()
57   Операция — NumRequests++
60   Если ( !Request->Init(Directory) )
62     Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Failed to begin reading directory changes for %ls.", *Directory)
63     Операция — delete Request
64     Операция — NumRequests--
65     Возвращает false
68   Вызывает RequestMap.Add(Directory, Request)
71 Записывает в OutHandle значение Request->AddDelegate(InDelegate, Flags)
73 Возвращает true
```

<a id="sym-945863"></a>

## FDirectoryWatcherMac::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.cpp, строка 76 · function

```
bool FDirectoryWatcherMac::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

AST · строки 76–105

```
78 Объявляет — FDirectoryWatchRequestMac** RequestPtr = RequestMap.Find(Directory);
80 Если ( RequestPtr )
83   Вызывает check (*RequestPtr)
85   Объявляет — FDirectoryWatchRequestMac* Request = *RequestPtr;
87   Если ( Request->RemoveDelegate(InHandle) )
89     Если ( !Request->HasDelegates() )
92       Вызывает RequestMap.Remove(Directory)
93       Вызывает RequestsPendingDelete.AddUnique(Request)
96       Вызывает Request->EndWatchRequest()
99     Возвращает true
104 Возвращает false
```

<a id="sym-945864"></a>

## FDirectoryWatcherMac::Tick

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.cpp, строка 107 · function

```
void FDirectoryWatcherMac::Tick(float DeltaSeconds)
```

AST · строки 107–132

```
110 Цикл — for ( int32 RequestIdx = RequestsPendingDelete.Num() - 1; RequestIdx >= 0; --RequestIdx )
112   Объявляет — FDirectoryWatchRequestMac* Request = RequestsPendingDelete[RequestIdx];
113   Операция — delete Request
114   Операция — NumRequests--
115   Вызывает RequestsPendingDelete.RemoveAt(RequestIdx)
120 Объявляет — TArray<FDirectoryWatchRequestMac*> WatchRequestsToProcessThisFrame;
121 Вызывает WatchRequestsToProcessThisFrame.Reserve(RequestMap.Num())
122 Цикл — for (TMap<FString, FDirectoryWatchRequestMac*>::TConstIterator RequestIt(RequestMap); RequestIt; ++RequestIt)
124   Вызывает WatchRequestsToProcessThisFrame.Add(RequestIt.Value())
128 Перебор — for (FDirectoryWatchRequestMac* WatchRequest : WatchRequestsToProcessThisFrame)
130   Вызывает WatchRequest->ProcessPendingNotifications()
```

<a id="sym-945865"></a>

## FDirectoryWatcherMac::FDirectoryWatcherMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.h, строка 16 · prototype

```
FDirectoryWatcherMac::FDirectoryWatcherMac()
```

[Разбор связанной реализации](symbols-0946.md#sym-945860)

<a id="sym-945866"></a>

## FDirectoryWatcherMac::~FDirectoryWatcherMac

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.h, строка 17 · prototype

```
FDirectoryWatcherMac::~FDirectoryWatcherMac()
```

[Разбор связанной реализации](symbols-0946.md#sym-945861)

<a id="sym-945867"></a>

## FDirectoryWatcherMac::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.h, строка 19 · prototype

```
bool FDirectoryWatcherMac::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945862)

<a id="sym-945868"></a>

## FDirectoryWatcherMac::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.h, строка 20 · prototype

```
bool FDirectoryWatcherMac::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945863)

<a id="sym-945869"></a>

## FDirectoryWatcherMac::Tick

Source/Developer/DirectoryWatcher/Private/Mac/DirectoryWatcherMac.h, строка 21 · prototype

```
void FDirectoryWatcherMac::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0946.md#sym-945864)

<a id="sym-945870"></a>

## MatchExtensionTestHelpers::Test

Source/Developer/DirectoryWatcher/Private/Tests/DirectoryWatchterRunTests.cpp, строка 15 · function

```
bool MatchExtensionTestHelpers::Test(FMatchExtensionStringTest * Test,const TCHAR * Needle,const TCHAR * Haystack,bool bExpected)
```

AST · строки 15–21

```
17 Объявляет — bool bResult = DirectoryWatcher::MatchExtensionString(Needle, Haystack);
18 Вызывает Test->TestEqual(FString::Printf(TEXT("%s '%s' in '%s'"), bExpected ? *ExpectedMessage : *NotExpectedMessage, Needle, Haystack), bExpected, bResult)
20 Возвращает bResult == bExpected
```

<a id="sym-945871"></a>

## FMatchExtensionStringTest::RunTest

Source/Developer/DirectoryWatcher/Private/Tests/DirectoryWatchterRunTests.cpp, строка 24 · function

```
bool FMatchExtensionStringTest::RunTest(const FString & Parameters)
```

AST · строки 24–41

```
26 Объявляет — bool Result = true;
27 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("blatxt"), TEXT(";txt;"), false) && Result
28 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.txt"), TEXT(";;"), false) && Result
29 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.txt"), TEXT(";"), false) && Result
30 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.txt"), TEXT(""), false) && Result
31 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.txt"), TEXT(";txt;"), true) && Result
32 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.text"), TEXT(";txt;"), false) && Result
33 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.txt1"), TEXT(";txt;"), false) && Result
34 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla."), TEXT(";bla;"), false) && Result
35 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.png"), TEXT(";png;txt;"), true) && Result
36 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("bla.txt"), TEXT(";png;txt;"), true) && Result
37 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("/folder.bin/bla.txt"), TEXT(";png;txt;"), true) && Result
38 Записывает в Result значение MatchExtensionTestHelpers::Test(this, TEXT("/folder.bin/bla"), TEXT(";png;bin;"), false) && Result
40 Возвращает Result
```

<a id="sym-945872"></a>

## FDirectoryWatchRequestWindows::FDirectoryWatchRequestWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 8 · function

```
FDirectoryWatchRequestWindows::FDirectoryWatchRequestWindows(uint32 Flags)
```

AST · строки 8–28

```
10 Записывает в bPendingDelete значение false
11 Записывает в bEndWatchRequestInvoked значение false
12 Записывает в WatchStartedTimeStampHistory[0] значение 0
13 Записывает в WatchStartedTimeStampHistory[1] значение 0
15 Записывает в bWatchSubtree значение (Flags & IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree) == 0
16 Объявляет — bool bIncludeDirectoryEvents = (Flags & IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges) != 0;
18 Записывает в NotifyFilter значение FILE_NOTIFY_CHANGE_FILE_NAME | (bIncludeDirectoryEvents? FILE_NOTIFY_CHANGE_DIR_NAME : 0) | FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_CREATION
20 Записывает в DirectoryHandle значение INVALID_HANDLE_VALUE
22 Объявляет — constexpr int32 InitialMaxChanges = 16384;
23 Вызывает SetBufferByChangeCount(InitialMaxChanges)
25 Вызывает FMemory::Memzero(&Overlapped, sizeof(Overlapped))
27 Записывает в Overlapped.hEvent значение this
```

<a id="sym-945873"></a>

## FDirectoryWatchRequestWindows::~FDirectoryWatchRequestWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 30 · function

```
FDirectoryWatchRequestWindows::~FDirectoryWatchRequestWindows()
```

AST · строки 30–38

```
32 Если ( DirectoryHandle != INVALID_HANDLE_VALUE )
34   Вызывает ::CloseHandle(DirectoryHandle)
35   Записывает в DirectoryHandle значение INVALID_HANDLE_VALUE
36   Записывает в bBufferInUse значение false
```

<a id="sym-945874"></a>

## FDirectoryWatchRequestWindows::SetBufferByChangeCount

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 40 · function

```
void FDirectoryWatchRequestWindows::SetBufferByChangeCount(int32 MaxChanges)
```

AST · строки 40–48

```
42 Вызывает checkf(!bBufferInUse, TEXT("Reallocating the buffer while it is referenced in a pending ReadDirectoryChangesW call is invalid and will likely cause a crash."))
43 Записывает в BufferLength значение sizeof(FILE_NOTIFY_INFORMATION) * MaxChanges
44 Вызывает Buffer.Reset(reinterpret_cast<uint8*>(FMemory::Malloc(BufferLength, alignof(DWORD))))
45 Вызывает BackBuffer.Reset(reinterpret_cast<uint8*>(FMemory::Malloc(BufferLength, alignof(DWORD))))
46 Вызывает FMemory::Memzero(Buffer.Get(), BufferLength)
47 Вызывает FMemory::Memzero(BackBuffer.Get(), BufferLength)
```

<a id="sym-945875"></a>

## FDirectoryWatchRequestWindows::SetBufferBySize

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 50 · function

```
void FDirectoryWatchRequestWindows::SetBufferBySize(int32 BufferSize)
```

AST · строки 50–54

```
52 Объявляет — int32 MaxChanges = BufferSize / sizeof(FILE_NOTIFY_INFORMATION);
53 Вызывает SetBufferByChangeCount(MaxChanges)
```

<a id="sym-945876"></a>

## FDirectoryWatchRequestWindows::Init

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 56 · function

```
bool FDirectoryWatchRequestWindows::Init(const FString & InDirectory)
```

AST · строки 56–119

```
58 Вызывает check(Buffer)
60 Если ( InDirectory.Len() == 0 )
63   Возвращает false
66 Записывает в Directory значение InDirectory
68 Если ( DirectoryHandle != INVALID_HANDLE_VALUE )
71   Вызывает ::CloseHandle(DirectoryHandle)
75 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(Directory);
78 Записывает в DirectoryHandle значение ::CreateFile( *FullPath, FILE_LIST_DIRECTORY, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED, NULL )
88 Если ( DirectoryHandle == INVALID_HANDLE_VALUE )
90   Объявляет — const DWORD ErrorCode = ::GetLastError();
92   Вызывает UE_LOGF(LogDirectoryWatcher, Display, "CreateFile failed for '%ls'. GetLastError code [%d]", *FullPath, ErrorCode)
93   Возвращает false
96 Объявляет — const bool bSuccess = !!::ReadDirectoryChangesW( DirectoryHandle, Buffer.Get(), BufferLength, bWatchSubtree, NotifyFilter, NULL, &Overlapped, &FDirectoryWatchRequestWindows::ChangeNotification);
106 Если ( !bSuccess )
108   Объявляет — const DWORD ErrorCode = ::GetLastError();
109   Вызывает UE_LOGF(LogDirectoryWatcher, Display, "Initial ReadDirectoryChangesW failed for '%ls'. GetLastError code [%d]", *Directory, ErrorCode)
110   Вызывает ::CloseHandle(DirectoryHandle)
111   Записывает в DirectoryHandle значение INVALID_HANDLE_VALUE
112   Возвращает false
114 Записывает в WatchStartedTimeStampHistory[0] значение FDateTime::UtcNow().ToUnixTimestamp()
115 Записывает в WatchStartedTimeStampHistory[1] значение WatchStartedTimeStampHistory[0]
116 Записывает в bBufferInUse значение true
118 Возвращает true
```

<a id="sym-945877"></a>

## FDirectoryWatchRequestWindows::AddDelegate

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 121 · function

```
FDelegateHandle FDirectoryWatchRequestWindows::AddDelegate(const IDirectoryWatcher::FDirectoryChanged & InDelegate)
```

AST · строки 121–125

```
123 Вызывает Delegates.Add(InDelegate)
124 Возвращает Delegates.Last().GetHandle()
```

<a id="sym-945878"></a>

## FDirectoryWatchRequestWindows::RemoveDelegate

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 127 · function

```
bool FDirectoryWatchRequestWindows::RemoveDelegate(FDelegateHandle InHandle)
```

AST · строки 127–132

```
129 Возвращает Delegates.RemoveAll([=](const IDirectoryWatcher::FDirectoryChanged& Delegate) { return Delegate.GetHandle() == InHandle; }) != 0
```

<a id="sym-945879"></a>

## FDirectoryWatchRequestWindows::RemoveDelegate::__anonbca075210102

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 129 · function

```
FDirectoryWatchRequestWindows::RemoveDelegate::__anonbca075210102(const IDirectoryWatcher::FDirectoryChanged& Delegate)
```

Лямбда AST · строки 129–131

```
129 Захват лямбды — [=]
130 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-945880"></a>

## FDirectoryWatchRequestWindows::HasDelegates

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 134 · function

```
bool FDirectoryWatchRequestWindows::HasDelegates() const
```

AST · строки 134–137

```
136 Возвращает Delegates.Num() > 0
```

<a id="sym-945881"></a>

## FDirectoryWatchRequestWindows::GetDirectoryHandle

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 139 · function

```
HANDLE FDirectoryWatchRequestWindows::GetDirectoryHandle() const
```

AST · строки 139–142

```
141 Возвращает DirectoryHandle
```

<a id="sym-945882"></a>

## FDirectoryWatchRequestWindows::EndWatchRequest

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 144 · function

```
void FDirectoryWatchRequestWindows::EndWatchRequest()
```

AST · строки 144–168

```
146 Если ( !bEndWatchRequestInvoked && !bPendingDelete )
148   Если ( DirectoryHandle != INVALID_HANDLE_VALUE )
150     Вызывает CancelIoEx(DirectoryHandle, &Overlapped)
151     Записывает в bBufferInUse значение false
153     Объявляет — HANDLE TempDirectoryHandle = DirectoryHandle;
154     Записывает в DirectoryHandle значение INVALID_HANDLE_VALUE
155     Вызывает WaitForSingleObjectEx(TempDirectoryHandle, 1000, true)
157     Вызывает ::CloseHandle(TempDirectoryHandle)
159   Иначе
162     Записывает в bPendingDelete значение true
166   Записывает в bEndWatchRequestInvoked значение true
```

<a id="sym-945883"></a>

## FDirectoryWatchRequestWindows::ProcessPendingNotifications

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 170 · function

```
void FDirectoryWatchRequestWindows::ProcessPendingNotifications()
```

AST · строки 170–189

```
173 Если ( FileChanges.Num() > 0 )
175   Цикл — for (int32 DelegateIdx = 0; DelegateIdx < Delegates.Num(); ++DelegateIdx)
177     Если (Delegates[DelegateIdx].IsBound())
179       Вызывает Delegates[DelegateIdx].Execute(FileChanges)
181     Иначе
183       Вызывает Delegates.RemoveAt(DelegateIdx--)
187   Вызывает FileChanges.Empty()
```

<a id="sym-945884"></a>

## FDirectoryWatchRequestWindows::ProcessChange

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 191 · function

```
void FDirectoryWatchRequestWindows::ProcessChange(uint32 Error,uint32 NumBytes)
```

AST · строки 191–348

```
193 Записывает в bBufferInUse значение false
194 Объявляет — auto CloseHandleAndMarkForDelete = [this]() { ::CloseHandle(DirectoryHandle); DirectoryHandle = INVALID_HANDLE_VALUE; bPendingDelete = true; };
201 Если (Error == 0 && NumBytes == 0)
203   Объявляет — DWORD UnusedNumberOfBytes;
204   Вызывает GetOverlappedResult(DirectoryHandle, &Overlapped, &UnusedNumberOfBytes, 0)
205   Записывает в Error значение ::GetLastError()
208 Если (Error == ERROR_OPERATION_ABORTED)
212   Записывает в bPendingDelete значение true
213   Вызывает UE_CLOGF(!IsEngineExitRequested(), LogDirectoryWatcher, Log, "A directory notification for '%ls' was aborted.", *Directory)
214   Завершает вызов без значения
216 Объявляет — bool bValidNotification = Error != ERROR_IO_INCOMPLETE && NumBytes > 0;
217 Объявляет — bool bIsRescan = false;
218 Объявляет — int64 RescanReportTimestamp = 0;
219 Если (bValidNotification)
222   Вызывает Swap(Buffer, BackBuffer)
223   Вызывает check(Buffer && BackBuffer)
225 Иначе
225   Если (Error == ERROR_INVALID_PARAMETER)
229     Объявляет — constexpr int32 MaxAllowedSize = 64 * 1024;
230     Если (BufferLength > MaxAllowedSize)
233       Вызывает SetBufferBySize(MaxAllowedSize)
235     Иначе
237       Вызывает UE_LOGF(LogDirectoryWatcher, Display, "A directory notification failed for '%ls' with ERROR_INVALID_PARAMETER. Attempting another request...", *Directory)
240   Иначе
240     Если (Error == ERROR_ACCESS_DENIED)
242       Вызывает CloseHandleAndMarkForDelete()
243       Вызывает UE_LOGF(LogDirectoryWatcher, Display, "A directory notification failed for '%ls' because it could not be accessed. Aborting watch request...", *Directory)
244       Завершает вызов без значения
246     Иначе
246       Если (Error == ERROR_NOTIFY_ENUM_DIR)
248         Записывает в bValidNotification значение true
249         Записывает в bIsRescan значение true
250         Записывает в RescanReportTimestamp значение WatchStartedTimeStampHistory[1]
252       Иначе
252         Если (Error != ERROR_SUCCESS)
254           Вызывает UE_LOGF(LogDirectoryWatcher, Display, "A directory notification failed for '%ls' with error code [%d]. Attemping another request...", *Directory, Error)
256         Иначе
258           Вызывает UE_LOGF(LogDirectoryWatcher, Display, "A directory notification failed for '%ls' due to buffer overflow. Attemping another request...", *Directory)
262 Объявляет — const bool bSuccess = !!::ReadDirectoryChangesW( DirectoryHandle, Buffer.Get(), BufferLength, bWatchSubtree, NotifyFilter, NULL, &Overlapped, &FDirectoryWatchRequestWindows::ChangeNotification);
272 Если ( !bSuccess )
274   Объявляет — const DWORD ErrorCode = ::GetLastError();
275   Вызывает UE_LOGF(LogDirectoryWatcher, Display, "Refresh of ReadDirectoryChangesW failed. GetLastError code [%d] Handle [%p], Path [%ls]. Aborting watch request...", ErrorCode, DirectoryHandle, *Directory)
277   Вызывает CloseHandleAndMarkForDelete()
278   Завершает вызов без значения
280 Записывает в WatchStartedTimeStampHistory[1] значение WatchStartedTimeStampHistory[0]
281 Записывает в WatchStartedTimeStampHistory[0] значение FDateTime::UtcNow().ToUnixTimestamp()
282 Записывает в bBufferInUse значение true
285 Если ( !HasDelegates() || !bValidNotification )
287   Завершает вызов без значения
290 Если (!bIsRescan)
293   Объявляет — uint8* InfoBase = BackBuffer.Get();
294   Тело цикла — do
296     Объявляет — FILE_NOTIFY_INFORMATION* NotifyInfo = (FILE_NOTIFY_INFORMATION*)InfoBase;
299     Объявляет — FString LeafFilename;
302     Операция — static_assert(sizeof(WCHAR) == sizeof(TCHAR), "WCHAR is assumed to be the same size as TCHAR on Windows!");
304     Объявляет — const int32 LeafFilenameLen = NotifyInfo->FileNameLength / sizeof(WCHAR);
305     Вызывает LeafFilename.GetCharArray().AddZeroed(LeafFilenameLen + 1)
306     Вызывает FMemory::Memcpy(LeafFilename.GetCharArray().GetData(), NotifyInfo->FileName, NotifyInfo->FileNameLength)
309     Объявляет — FFileChangeData::EFileChangeAction Action;
310     Выбор ветви — switch(NotifyInfo->Action)
312       Ветка FILE_ACTION_ADDED
313       Ветка FILE_ACTION_RENAMED_NEW_NAME
314         Записывает в Action значение FFileChangeData::FCA_Added
315         Выходит из ближайшего цикла или switch — break;
317       Ветка FILE_ACTION_REMOVED
318       Ветка FILE_ACTION_RENAMED_OLD_NAME
319         Записывает в Action значение FFileChangeData::FCA_Removed
320         Выходит из ближайшего цикла или switch — break;
322       Ветка FILE_ACTION_MODIFIED
323         Записывает в Action значение FFileChangeData::FCA_Modified
324         Выходит из ближайшего цикла или switch — break;
326       Ветка default
327         Записывает в Action значение FFileChangeData::FCA_Unknown
328         Выходит из ближайшего цикла или switch — break;
330     Вызывает FileChanges.Emplace(Directory / LeafFilename, Action)
333     Если ( NotifyInfo->NextEntryOffset == 0 )
335       Выходит из ближайшего цикла или switch — break;
339     Записывает в InfoBase значение InfoBase + NotifyInfo->NextEntryOffset
294   Условие продолжения — (true)
343 Иначе
345   Объявляет — FFileChangeData& ChangeData = FileChanges.Emplace_GetRef(Directory, FFileChangeData::FCA_RescanRequired);
346   Записывает в ChangeData.TimeStamp значение RescanReportTimestamp
```

<a id="sym-945885"></a>

## FDirectoryWatchRequestWindows::ProcessChange::__anonbca075210202

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 195 · function

```
FDirectoryWatchRequestWindows::ProcessChange::__anonbca075210202()
```

Лямбда AST · строки 195–199

```
194 Захват лямбды — [this]
196 Вызывает ::CloseHandle(DirectoryHandle)
197 Записывает в DirectoryHandle значение INVALID_HANDLE_VALUE
198 Записывает в bPendingDelete значение true
```

<a id="sym-945886"></a>

## FDirectoryWatchRequestWindows::ChangeNotification

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.cpp, строка 350 · function

```
void FDirectoryWatchRequestWindows::ChangeNotification(::DWORD Error,::DWORD NumBytes,LPOVERLAPPED InOverlapped)
```

AST · строки 350–356

```
352 Объявляет — FDirectoryWatchRequestWindows* Request = (FDirectoryWatchRequestWindows*)InOverlapped->hEvent;
354 Вызывает check(Request)
355 Вызывает Request->ProcessChange((uint32)Error, (uint32)NumBytes)
```

<a id="sym-945887"></a>

## FDirectoryWatchRequestWindows::FDirectoryWatchRequestWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 14 · prototype

```
FDirectoryWatchRequestWindows::FDirectoryWatchRequestWindows(uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945872)

<a id="sym-945888"></a>

## FDirectoryWatchRequestWindows::~FDirectoryWatchRequestWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 15 · prototype

```
FDirectoryWatchRequestWindows::~FDirectoryWatchRequestWindows()
```

[Разбор связанной реализации](symbols-0946.md#sym-945873)

<a id="sym-945889"></a>

## FDirectoryWatchRequestWindows::Init

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 18 · prototype

```
bool FDirectoryWatchRequestWindows::Init(const FString & InDirectory)
```

[Разбор связанной реализации](symbols-0946.md#sym-945876)

Комментарий исходника

```
Sets up the directory handle and request information
```

<a id="sym-945890"></a>

## FDirectoryWatchRequestWindows::AddDelegate

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 21 · prototype

```
FDelegateHandle FDirectoryWatchRequestWindows::AddDelegate(const IDirectoryWatcher::FDirectoryChanged & InDelegate)
```

[Разбор связанной реализации](symbols-0946.md#sym-945877)

Комментарий исходника

```
Adds a delegate to get fired when the directory changes
```

<a id="sym-945891"></a>

## FDirectoryWatchRequestWindows::RemoveDelegate

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 23 · prototype

```
bool FDirectoryWatchRequestWindows::RemoveDelegate(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945878)

Комментарий исходника

```
Removes a delegate to get fired when the directory changes
```

<a id="sym-945892"></a>

## FDirectoryWatchRequestWindows::HasDelegates

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 25 · prototype

```
bool FDirectoryWatchRequestWindows::HasDelegates() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945880)

Комментарий исходника

```
Returns true if this request has any delegates listening to directory changes
```

<a id="sym-945893"></a>

## FDirectoryWatchRequestWindows::GetDirectoryHandle

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 27 · prototype

```
HANDLE FDirectoryWatchRequestWindows::GetDirectoryHandle() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945881)

Комментарий исходника

```
Returns the file handle for the directory that is being watched
```

<a id="sym-945894"></a>

## FDirectoryWatchRequestWindows::EndWatchRequest

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 29 · prototype

```
void FDirectoryWatchRequestWindows::EndWatchRequest()
```

[Разбор связанной реализации](symbols-0946.md#sym-945882)

Комментарий исходника

```
Closes the system resources and prepares the request for deletion
```

<a id="sym-945895"></a>

## FDirectoryWatchRequestWindows::IsPendingDelete

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 31 · function

```
bool FDirectoryWatchRequestWindows::IsPendingDelete() const
```

AST · строки 31–31

```
31 Возвращает bPendingDelete
```

<a id="sym-945896"></a>

## FDirectoryWatchRequestWindows::ProcessPendingNotifications

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 33 · prototype

```
void FDirectoryWatchRequestWindows::ProcessPendingNotifications()
```

[Разбор связанной реализации](symbols-0946.md#sym-945883)

Комментарий исходника

```
Triggers all pending file change notifications
```

<a id="sym-945897"></a>

## FDirectoryWatchRequestWindows::ProcessChange

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 37 · prototype

```
void FDirectoryWatchRequestWindows::ProcessChange(uint32 Error,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-0946.md#sym-945884)

Комментарий исходника

```
Non-static handler for an OS notification of a directory change
```

<a id="sym-945898"></a>

## FDirectoryWatchRequestWindows::SetBufferByChangeCount

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 38 · prototype

```
void FDirectoryWatchRequestWindows::SetBufferByChangeCount(int32 MaxChanges)
```

[Разбор связанной реализации](symbols-0946.md#sym-945874)

<a id="sym-945899"></a>

## FDirectoryWatchRequestWindows::SetBufferBySize

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 39 · prototype

```
void FDirectoryWatchRequestWindows::SetBufferBySize(int32 BufferSize)
```

[Разбор связанной реализации](symbols-0946.md#sym-945875)

<a id="sym-945900"></a>

## FDirectoryWatchRequestWindows::ChangeNotification

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 42 · prototype

```
void CALLBACK FDirectoryWatchRequestWindows::ChangeNotification(::DWORD Error,::DWORD NumBytes,LPOVERLAPPED InOverlapped)
```

Комментарий исходника

```
Static Handler for an OS notification of a directory change
```

<a id="sym-945901"></a>

## FDirectoryWatchRequestWindows::FDeleterFree::operator ()

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatchRequestWindows.h, строка 51 · function

```
void FDirectoryWatchRequestWindows::FDeleterFree::operator ()(uint8 * Ptr) const
```

AST · строки 51–54

```
53 Если (Ptr)
53   Вызывает FMemory::Free(Ptr)
```

<a id="sym-945902"></a>

## FDirectoryWatcherWindows::FDirectoryWatcherWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.cpp, строка 6 · function

```
FDirectoryWatcherWindows::FDirectoryWatcherWindows()
```

Выполняет присваивание NumRequests из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6–9

```
8 Записывает в NumRequests значение 0
```

<a id="sym-945903"></a>

## FDirectoryWatcherWindows::~FDirectoryWatcherWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.cpp, строка 11 · function

```
FDirectoryWatcherWindows::~FDirectoryWatcherWindows()
```

AST · строки 11–41

```
13 Если ( RequestMap.Num() != 0 )
16   Цикл — for (TMap<FDirectoryWithFlags, FDirectoryWatchRequestWindows*>::TConstIterator RequestIt(RequestMap); RequestIt; ++RequestIt)
18     Если ( ensure(RequestIt.Value()) )
21       Вызывает RequestIt.Value()->EndWatchRequest()
22       Операция — delete RequestIt.Value()
23       Операция — NumRequests--
27   Вызывает RequestMap.Empty()
30 Если ( RequestsPendingDelete.Num() != 0 )
32   Цикл — for ( int32 RequestIdx = 0; RequestIdx < RequestsPendingDelete.Num(); ++RequestIdx )
34     Операция — delete RequestsPendingDelete[RequestIdx]
35     Операция — NumRequests--
40 Вызывает ensure(NumRequests == 0)
```

<a id="sym-945904"></a>

## FDirectoryWatcherWindows::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.cpp, строка 43 · function

```
bool FDirectoryWatcherWindows::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & Handle,uint32 Flags)
```

AST · строки 43–81

```
45 Объявляет — const FString DirectoryFullPath = FPaths::ConvertRelativePathToFull(Directory);
46 Объявляет — const FDirectoryWithFlags DirectoryKey(DirectoryFullPath, Flags);
47 Объявляет — FDirectoryWatchRequestWindows** RequestPtr = RequestMap.Find(DirectoryKey);
48 Объявляет — FDirectoryWatchRequestWindows* Request = NULL;
50 Если ( RequestPtr )
53   Вызывает check (*RequestPtr)
55   Записывает в Request значение *RequestPtr
57 Иначе
59   Записывает в Request значение new FDirectoryWatchRequestWindows(Flags)
60   Операция — NumRequests++
63   Если ( !Request->Init(DirectoryFullPath) )
65     Объявляет — uint32 Error = GetLastError();
66     Объявляет — TCHAR ErrorMsg[1024];
67     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, 1024, Error)
68     Вызывает UE_LOGF(LogDirectoryWatcher, Warning, "Failed to begin reading directory changes for %ls. Error: %ls (0x%08x)", *DirectoryFullPath, ErrorMsg, Error)
70     Операция — delete Request
71     Операция — NumRequests--
72     Возвращает false
75   Вызывает RequestMap.Add(DirectoryKey, Request)
78 Записывает в Handle значение Request->AddDelegate(InDelegate)
80 Возвращает true
```

<a id="sym-945905"></a>

## FDirectoryWatcherWindows::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.cpp, строка 83 · function

```
bool FDirectoryWatcherWindows::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

AST · строки 83–113

```
85 Объявляет — const FString DirectoryFullPath = FPaths::ConvertRelativePathToFull(Directory);
87 Цикл — for (TMap<FDirectoryWithFlags, FDirectoryWatchRequestWindows*>::TIterator RequestIt(RequestMap); RequestIt; ++RequestIt)
89   Если (RequestIt->Key.Key == DirectoryFullPath)
92     Объявляет — FDirectoryWatchRequestWindows* Watch = RequestIt->Value;
93     Вызывает check(Watch)
95     Если (Watch->RemoveDelegate(InHandle))
97       Если (!Watch->HasDelegates())
100         Вызывает RequestIt.RemoveCurrent()
101         Вызывает RequestsPendingDelete.AddUnique(Watch)
104         Вызывает Watch->EndWatchRequest()
107       Возвращает true
112 Возвращает false
```

<a id="sym-945906"></a>

## FDirectoryWatcherWindows::Tick

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.cpp, строка 115 · function

```
void FDirectoryWatcherWindows::Tick(float DeltaSeconds)
```

AST · строки 115–169

```
117 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDirectoryWatcherWindows::Tick)
121 Объявляет — bool bHasPolled = false;
125 Объявляет — TArray<FDirectoryWatchRequestWindows*> WatchRequestsToProcessThisFrame;
126 Вызывает WatchRequestsToProcessThisFrame.Reserve(RequestMap.Num())
128 Цикл — for (TMap<FDirectoryWithFlags, FDirectoryWatchRequestWindows*>::TIterator RequestIt(RequestMap); RequestIt; ++RequestIt)
131   Если ( RequestIt.Value()->IsPendingDelete() )
133     Вызывает RequestsPendingDelete.AddUnique(RequestIt.Value())
134     Вызывает RequestIt.RemoveCurrent()
136   Иначе
138     Вызывает WatchRequestsToProcessThisFrame.Add(RequestIt.Value())
142 Перебор — for (FDirectoryWatchRequestWindows* WatchRequest : WatchRequestsToProcessThisFrame)
144   Если (!bHasPolled)
148     Вызывает SleepEx(0 /* TimeoutMs. 0 means poll notifies and yield to waiting threads but otherwise return immediately */, 1 /* bAlertable: the notifications will be processed */)
150     Записывает в bHasPolled значение true
153   Вызывает WatchRequest->ProcessPendingNotifications()
158 Цикл — for (TArray<FDirectoryWatchRequestWindows*>::TIterator Iter(RequestsPendingDelete); Iter; ++Iter)
160   Объявляет — FDirectoryWatchRequestWindows* Request = *Iter;
161   Если (Request->IsPendingDelete())
164     Операция — delete Request
165     Операция — NumRequests--
166     Вызывает Iter.RemoveCurrentSwap()
```

<a id="sym-945907"></a>

## FDirectoryWatcherWindows::FDirectoryWatcherWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.h, строка 19 · prototype

```
FDirectoryWatcherWindows::FDirectoryWatcherWindows()
```

[Разбор связанной реализации](symbols-0946.md#sym-945902)

<a id="sym-945908"></a>

## FDirectoryWatcherWindows::~FDirectoryWatcherWindows

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.h, строка 20 · prototype

```
FDirectoryWatcherWindows::~FDirectoryWatcherWindows()
```

[Разбор связанной реализации](symbols-0946.md#sym-945903)

<a id="sym-945909"></a>

## FDirectoryWatcherWindows::RegisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.h, строка 22 · prototype

```
bool FDirectoryWatcherWindows::RegisterDirectoryChangedCallback_Handle(const FString & Directory,const FDirectoryChanged & InDelegate,FDelegateHandle & OutHandle,uint32 Flags)
```

[Разбор связанной реализации](symbols-0946.md#sym-945904)

<a id="sym-945910"></a>

## FDirectoryWatcherWindows::UnregisterDirectoryChangedCallback_Handle

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.h, строка 23 · prototype

```
bool FDirectoryWatcherWindows::UnregisterDirectoryChangedCallback_Handle(const FString & Directory,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0946.md#sym-945905)

<a id="sym-945911"></a>

## FDirectoryWatcherWindows::Tick

Source/Developer/DirectoryWatcher/Private/Windows/DirectoryWatcherWindows.h, строка 24 · prototype

```
void FDirectoryWatcherWindows::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0946.md#sym-945906)

<a id="sym-945912"></a>

## FDirectoryWatcherModule::StartupModule

Source/Developer/DirectoryWatcher/Public/DirectoryWatcherModule.h, строка 16 · prototype

```
void FDirectoryWatcherModule::StartupModule()
```

[Разбор связанной реализации](symbols-0946.md#sym-945661)

<a id="sym-945913"></a>

## FDirectoryWatcherModule::ShutdownModule

Source/Developer/DirectoryWatcher/Public/DirectoryWatcherModule.h, строка 17 · prototype

```
void FDirectoryWatcherModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0946.md#sym-945662)

<a id="sym-945914"></a>

## FDirectoryWatcherModule::Get

Source/Developer/DirectoryWatcher/Public/DirectoryWatcherModule.h, строка 20 · prototype

```
IDirectoryWatcher * FDirectoryWatcherModule::Get()
```

[Разбор связанной реализации](symbols-0946.md#sym-945663)

Комментарий исходника

```
Gets the directory watcher singleton or returns NULL if the platform does not support directory watching
```

<a id="sym-945915"></a>

## FDirectoryWatcherModule::RegisterExternalChanges

Source/Developer/DirectoryWatcher/Public/DirectoryWatcherModule.h, строка 23 · prototype

```
void FDirectoryWatcherModule::RegisterExternalChanges(TArrayView<const FFileChangeData> FileChanges) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945664)

Комментарий исходника

```
Register external changes that the OS file watcher couldn't detect (eg, a file changing in a UE sandbox)
```

<a id="sym-945916"></a>

## DirectoryWatcher::FFileData::FFileData

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 47 · function

```
DirectoryWatcher::FFileData::FFileData()
```

AST · строки 47–47

```
47 Инициализирует — : Timestamp(0)
47 Пустое тело функции.
```

<a id="sym-945917"></a>

## DirectoryWatcher::FFileData::FFileData

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 48 · function

```
DirectoryWatcher::FFileData::FFileData(const FDateTime & InTimestamp,const FMD5Hash & InFileHash)
```

AST · строки 48–48

```
48 Инициализирует — : Timestamp(InTimestamp), FileHash(InFileHash)
48 Пустое тело функции.
```

<a id="sym-945918"></a>

## DirectoryWatcher::operator ==

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 50 · function

```
bool DirectoryWatcher::operator ==(const FFileData & LHS,const FFileData & RHS)
```

AST · строки 50–53

```
52 Возвращает LHS.Timestamp == RHS.Timestamp && LHS.FileHash == RHS.FileHash
```

<a id="sym-945919"></a>

## DirectoryWatcher::operator !=

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 55 · function

```
bool DirectoryWatcher::operator !=(const FFileData & LHS,const FFileData & RHS)
```

AST · строки 55–58

```
57 Возвращает LHS.Timestamp != RHS.Timestamp || LHS.FileHash != RHS.FileHash
```

<a id="sym-945920"></a>

## DirectoryWatcher::operator <<

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 61 · function

```
FArchive & DirectoryWatcher::operator <<(FArchive & Ar,FFileData & Data)
```

Границы Ctags · строки 61–74

```
63 Если (Ar.CustomVer(FFileCacheCustomVersion::Key) >= FFileCacheCustomVersion::Initial)
65   Операция — Ar << Data.Timestamp
68 Если (Ar.CustomVer(FFileCacheCustomVersion::Key) >= FFileCacheCustomVersion::IncludeFileHash)
70   Операция — Ar << Data.FileHash
73 Возвращает Ar
```

<a id="sym-945921"></a>

## DirectoryWatcher::FDirectoryState::FDirectoryState

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 87 · function

```
DirectoryWatcher::FDirectoryState::FDirectoryState()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-945922"></a>

## DirectoryWatcher::FDirectoryState::FDirectoryState

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 90 · function

```
DirectoryWatcher::FDirectoryState::FDirectoryState(FDirectoryState && In)
```

AST · строки 90–90

```
90 Инициализирует — : Rules(MoveTemp(In.Rules)), Files(MoveTemp(In.Files))
90 Пустое тело функции.
```

<a id="sym-945923"></a>

## DirectoryWatcher::FDirectoryState::operator =

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 91 · function

```
FDirectoryState & DirectoryWatcher::FDirectoryState::operator =(FDirectoryState && In)
```

Границы Ctags · строки 91–91

```
91 Вызывает Swap(Rules, In.Rules)
91 Вызывает Swap(Files, In.Files)
91 Возвращает *this
```

<a id="sym-945924"></a>

## DirectoryWatcher::operator <<

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 100 · function

```
FArchive & DirectoryWatcher::operator <<(FArchive & Ar,FDirectoryState & State)
```

Границы Ctags · строки 100–121

```
102 Вызывает Ar.UsingCustomVersion(FFileCacheCustomVersion::Key)
105 Если (Ar.CustomVer(FFileCacheCustomVersion::Key) >= FFileCacheCustomVersion::IncludeFileHash)
107   Операция — Ar << State.Rules
110   Объявляет — int32 Num = State.Files.Num();
111   Операция — Ar << Num
112   Если (Ar.IsLoading())
114     Вызывает State.Files.Reserve(Num)
117   Операция — Ar << State.Files
120 Возвращает Ar
```

<a id="sym-945925"></a>

## DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 145 · function

```
DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction(FUpdateCacheTransaction && In)
```

AST · строки 145–145

```
145 Инициализирует — : Filename(MoveTemp(In.Filename)), MovedFromFilename(MoveTemp(In.MovedFromFilename)), FileData(MoveTemp(In.FileData)), Action(MoveTemp(In.Action))
145 Пустое тело функции.
```

<a id="sym-945926"></a>

## DirectoryWatcher::FUpdateCacheTransaction::operator =

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 146 · function

```
FUpdateCacheTransaction & DirectoryWatcher::FUpdateCacheTransaction::operator =(FUpdateCacheTransaction && In)
```

Границы Ctags · строки 146–146

```
146 Вызывает Swap(Filename, In.Filename)
146 Вызывает Swap(MovedFromFilename, In.MovedFromFilename)
146 Вызывает Swap(FileData, In.FileData)
146 Вызывает Swap(Action, In.Action)
146 Возвращает *this
```

<a id="sym-945927"></a>

## DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 152 · function

```
DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction(FImmutableString InFilename,EFileAction InAction,const FFileData & InFileData=FFileData ())
```

AST · строки 152–154

```
153 Инициализирует — : Filename(MoveTemp(InFilename)), FileData(InFileData), Action(InAction)
154 Пустое тело функции.
```

<a id="sym-945928"></a>

## DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 157 · function

```
DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction(FImmutableString InMovedFromFilename,FImmutableString InMovedToFilename,const FFileData & InFileData)
```

AST · строки 157–159

```
158 Инициализирует — : Filename(MoveTemp(InMovedToFilename)), MovedFromFilename(MoveTemp(InMovedFromFilename)), FileData(InFileData), Action(EFileAction::Moved)
159 Пустое тело функции.
```

<a id="sym-945929"></a>

## DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 162 · prototype

```
DirectoryWatcher::FUpdateCacheTransaction::FUpdateCacheTransaction(const FUpdateCacheTransaction &)
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945930"></a>

## DirectoryWatcher::FUpdateCacheTransaction::operator =

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 163 · prototype

```
FUpdateCacheTransaction & DirectoryWatcher::FUpdateCacheTransaction::operator =(const FUpdateCacheTransaction &)
```

Явное объявление · строки 163–163

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945931"></a>

## DirectoryWatcher::IAsyncFileCacheTask::IAsyncFileCacheTask

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 183 · function

```
DirectoryWatcher::IAsyncFileCacheTask::IAsyncFileCacheTask()
```

AST · строки 183–183

```
183 Инициализирует — : StartTime(FPlatformTime::Seconds())
183 Пустое тело функции.
```

<a id="sym-945932"></a>

## DirectoryWatcher::IAsyncFileCacheTask::~IAsyncFileCacheTask

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 184 · prototype

```
DirectoryWatcher::IAsyncFileCacheTask::~IAsyncFileCacheTask()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945933"></a>

## DirectoryWatcher::IAsyncFileCacheTask::Tick

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 187 · prototype

```
EProgressResult DirectoryWatcher::IAsyncFileCacheTask::Tick(const FTimeLimit & TimeLimit)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945934"></a>

## DirectoryWatcher::IAsyncFileCacheTask::IsComplete

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 190 · prototype

```
bool DirectoryWatcher::IAsyncFileCacheTask::IsComplete() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-945935"></a>

## DirectoryWatcher::IAsyncFileCacheTask::GetAge

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 193 · function

```
double DirectoryWatcher::IAsyncFileCacheTask::GetAge() const
```

AST · строки 193–193

```
193 Возвращает FPlatformTime::Seconds() - StartTime
```

<a id="sym-945936"></a>

## DirectoryWatcher::FFilenameAndHash::FFilenameAndHash

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 207 · function

```
DirectoryWatcher::FFilenameAndHash::FFilenameAndHash()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-945937"></a>

## DirectoryWatcher::FFilenameAndHash::FFilenameAndHash

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 208 · function

```
DirectoryWatcher::FFilenameAndHash::FFilenameAndHash(const FString & File)
```

AST · строки 208–208

```
208 Инициализирует — : AbsoluteFilename(File)
208 Пустое тело функции.
```

<a id="sym-945938"></a>

## DirectoryWatcher::FAsyncFileHasher::FAsyncFileHasher

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 215 · prototype

```
DirectoryWatcher::FAsyncFileHasher::FAsyncFileHasher(TArray<FFilenameAndHash> InFilesThatNeedHashing)
```

[Разбор связанной реализации](symbols-0946.md#sym-945733)

Комментарий исходника

```
Constructor
```

<a id="sym-945939"></a>

## DirectoryWatcher::FAsyncFileHasher::GetCompletedData

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 218 · prototype

```
TArray<FFilenameAndHash> DirectoryWatcher::FAsyncFileHasher::GetCompletedData()
```

[Разбор связанной реализации](symbols-0946.md#sym-945734)

Комментарий исходника

```
Return any completed filenames and their corresponding hashes
```

<a id="sym-945940"></a>

## DirectoryWatcher::FAsyncFileHasher::IsComplete

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 221 · prototype

```
bool DirectoryWatcher::FAsyncFileHasher::IsComplete() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945735)

Комментарий исходника

```
Returns true when this task has finished hashing all its files
```

<a id="sym-945941"></a>

## DirectoryWatcher::FAsyncFileHasher::Tick

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 226 · prototype

```
EProgressResult DirectoryWatcher::FAsyncFileHasher::Tick(const FTimeLimit & Limit)
```

[Разбор связанной реализации](symbols-0946.md#sym-945736)

Комментарий исходника

```
Tick this reader (hashes as many files as possible in the time allowed). Returns progress state.
```

<a id="sym-945942"></a>

## DirectoryWatcher::FAsyncDirectoryReader::FAsyncDirectoryReader

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 256 · prototype

```
DirectoryWatcher::FAsyncDirectoryReader::FAsyncDirectoryReader(const FString & InDirectory,EPathType InPathType)
```

[Разбор связанной реализации](symbols-0946.md#sym-945737)

Комментарий исходника

```
Constructor that sets up the directory reader to the specified directory
```

<a id="sym-945943"></a>

## DirectoryWatcher::FAsyncDirectoryReader::SetMatchRules

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 259 · function

```
void DirectoryWatcher::FAsyncDirectoryReader::SetMatchRules(const FMatchRules & InRules)
```

AST · строки 259–265

```
261 Если (LiveState.IsSet())
263   Записывает в LiveState->Rules значение InRules
```

<a id="sym-945944"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetLiveState

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 271 · prototype

```
TOptional<FDirectoryState> DirectoryWatcher::FAsyncDirectoryReader::GetLiveState()
```

[Разбор связанной реализации](symbols-0946.md#sym-945738)

Комментарий исходника

```
Get the state of the directory once finished. Relinquishes the currently stored directory state to the client.
Returns nothing if incomplete, or if GetLiveState() has already been called.
```

<a id="sym-945945"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetCachedState

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 274 · prototype

```
TOptional<FDirectoryState> DirectoryWatcher::FAsyncDirectoryReader::GetCachedState()
```

[Разбор связанной реализации](symbols-0946.md#sym-945739)

Комментарий исходника

```
Retrieve the cached state supplied to this class through UseCachedState().
```

<a id="sym-945946"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetFilesThatNeedHashing

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 277 · function

```
TArray<FFilenameAndHash> DirectoryWatcher::FAsyncDirectoryReader::GetFilesThatNeedHashing()
```

AST · строки 277–282

```
279 Объявляет — TArray<FFilenameAndHash> Swapped;
280 Вызывает Swap(FilesThatNeedHashing, Swapped)
281 Возвращает Swapped
```

<a id="sym-945947"></a>

## DirectoryWatcher::FAsyncDirectoryReader::UseCachedState

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 285 · function

```
void DirectoryWatcher::FAsyncDirectoryReader::UseCachedState(FDirectoryState InCachedState)
```

AST · строки 285–288

```
287 Записывает в CachedState значение MoveTemp(InCachedState)
```

<a id="sym-945948"></a>

## DirectoryWatcher::FAsyncDirectoryReader::IsComplete

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 291 · prototype

```
bool DirectoryWatcher::FAsyncDirectoryReader::IsComplete() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945740)

Комментарий исходника

```
Returns true when this directory reader has finished scanning the directory
```

<a id="sym-945949"></a>

## DirectoryWatcher::FAsyncDirectoryReader::Tick

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 294 · prototype

```
EProgressResult DirectoryWatcher::FAsyncDirectoryReader::Tick(const FTimeLimit & Limit)
```

[Разбор связанной реализации](symbols-0946.md#sym-945741)

Комментарий исходника

```
Tick this reader (discover new directories / files). Returns progress state.
```

<a id="sym-945950"></a>

## DirectoryWatcher::FAsyncDirectoryReader::ScanDirectory

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 298 · prototype

```
void DirectoryWatcher::FAsyncDirectoryReader::ScanDirectory(const FString & InDirectory)
```

[Разбор связанной реализации](symbols-0946.md#sym-945742)

Комментарий исходника

```
Non-recursively scan a single directory for its contents. Adds results to Pending arrays.
```

<a id="sym-945951"></a>

## DirectoryWatcher::FAsyncDirectoryReader::GetPathToStore

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 301 · prototype

```
FString DirectoryWatcher::FAsyncDirectoryReader::GetPathToStore(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945744)

Комментарий исходника

```
Returns version of path to store
```

<a id="sym-945952"></a>

## DirectoryWatcher::FFileCacheConfig::FFileCacheConfig

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 343 · function

```
DirectoryWatcher::FFileCacheConfig::FFileCacheConfig(FString InDirectory,FString InCacheFile)
```

AST · строки 343–349

```
344 Инициализирует — : Directory(InDirectory), CacheFile(InCacheFile), PathType(EPathType::Relative), bDetectChangesSinceLastRun(false) , ChangeDetectionBits(false, 2)
347 Вызывает DetectMoves(true)
348 Записывает в ChangeDetectionBits[EChangeDetection::Timestamp] значение true
```

<a id="sym-945953"></a>

## DirectoryWatcher::FFileCacheConfig::DetectMoves

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 370 · function

```
FFileCacheConfig & DirectoryWatcher::FFileCacheConfig::DetectMoves(bool bInDetectMoves)
```

Границы Ctags · строки 370–378

```
372 Записывает в bDetectMoves значение bInDetectMoves
373 Если (bDetectMoves)
375   Записывает в bRequireFileHashes значение true
377 Возвращает *this
```

<a id="sym-945954"></a>

## DirectoryWatcher::FFileCacheConfig::RequireFileHashes

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 381 · function

```
FFileCacheConfig & DirectoryWatcher::FFileCacheConfig::RequireFileHashes(bool bInRequireFileHashes)
```

Границы Ctags · строки 381–388

```
383 Если (ensureMsgf(bInRequireFileHashes || !bDetectMoves, TEXT("Unable to disable file hashing when move detection is enabled")))
385   Записывает в bRequireFileHashes значение bInRequireFileHashes
387 Возвращает *this
```

<a id="sym-945955"></a>

## DirectoryWatcher::FFileCacheConfig::DetectChangesFor

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 391 · function

```
FFileCacheConfig & DirectoryWatcher::FFileCacheConfig::DetectChangesFor(EChangeDetection ChangeType,bool Value)
```

Границы Ctags · строки 391–395

```
393 Записывает в ChangeDetectionBits[ChangeType] значение Value
394 Возвращает *this
```

<a id="sym-945956"></a>

## DirectoryWatcher::FFileCache::FFileCache

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 421 · prototype

```
UE_API DirectoryWatcher::FFileCache::FFileCache(const FFileCacheConfig & InConfig)
```

[Разбор связанной реализации](symbols-0946.md#sym-945745)

Комментарий исходника

```
Construction from a config
```

<a id="sym-945957"></a>

## DirectoryWatcher::FFileCache::FFileCache

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 423 · prototype

```
DirectoryWatcher::FFileCache::FFileCache(const FFileCache &)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-945958"></a>

## DirectoryWatcher::FFileCache::operator =

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 424 · prototype

```
FFileCache & DirectoryWatcher::FFileCache::operator =(const FFileCache &)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-945959"></a>

## DirectoryWatcher::FFileCache::~FFileCache

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 427 · prototype

```
UE_API DirectoryWatcher::FFileCache::~FFileCache()
```

[Разбор связанной реализации](symbols-0946.md#sym-945746)

Комментарий исходника

```
Destructor
```

<a id="sym-945960"></a>

## DirectoryWatcher::FFileCache::Destroy

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 430 · prototype

```
UE_API void DirectoryWatcher::FFileCache::Destroy()
```

[Разбор связанной реализации](symbols-0946.md#sym-945747)

Комментарий исходника

```
Destroy this cache. Cleans out the in-memory state and deletes the cache file, if present.
```

<a id="sym-945961"></a>

## DirectoryWatcher::FFileCache::GetDirectory

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 433 · function

```
const FString & DirectoryWatcher::FFileCache::GetDirectory() const
```

Границы Ctags · строки 433–433

```
433 Возвращает Config.Directory
```

<a id="sym-945962"></a>

## DirectoryWatcher::FFileCache::HasStartedUp

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 436 · prototype

```
UE_API bool DirectoryWatcher::FFileCache::HasStartedUp() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945748)

Комментарий исходника

```
Check whether this file cache has finished starting up yet. Does not imply rename/move detection is fully initialized. (see MoveDetectionInitialized())
```

<a id="sym-945963"></a>

## DirectoryWatcher::FFileCache::MoveDetectionInitialized

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 439 · prototype

```
UE_API bool DirectoryWatcher::FFileCache::MoveDetectionInitialized() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945749)

Комментарий исходника

```
Check whether this move/rename detection has been initiated or not. This can take much longer than startup, so can be checked separately
```

<a id="sym-945964"></a>

## DirectoryWatcher::FFileCache::FindFileData

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 445 · prototype

```
UE_API const FFileData * DirectoryWatcher::FFileCache::FindFileData(FImmutableString InFilename) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945750)

Комментарий исходника

```
Attempt to locate file data pertaining to the specified filename.
@param		InFilename		The filename to find data for - either relative to the directory, or absolute, depending on Config.PathType.
@return		The current cached file data pertaining to the specified filename, or nullptr. May not be completely up to date if there are outstanding transactions.
```

<a id="sym-945965"></a>

## DirectoryWatcher::FFileCache::Tick

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 448 · prototype

```
UE_API void DirectoryWatcher::FFileCache::Tick()
```

[Разбор связанной реализации](symbols-0946.md#sym-945766)

Комментарий исходника

```
Tick this FileCache
```

<a id="sym-945966"></a>

## DirectoryWatcher::FFileCache::WriteCache

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 451 · prototype

```
UE_API void DirectoryWatcher::FFileCache::WriteCache()
```

[Разбор связанной реализации](symbols-0946.md#sym-945753)

Комментарий исходника

```
Write out the cached file, if we have any changes to write
```

<a id="sym-945967"></a>

## DirectoryWatcher::FFileCache::CompleteTransaction

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 457 · prototype

```
UE_API void DirectoryWatcher::FFileCache::CompleteTransaction(FUpdateCacheTransaction && Transaction)
```

[Разбор связанной реализации](symbols-0946.md#sym-945765)

Комментарий исходника

```
Return a transaction to the cache for completion. Will update the cached state with the change
described in the transaction, and mark the cache as needing to be saved.
```

<a id="sym-945968"></a>

## DirectoryWatcher::FFileCache::IgnoreNewFile

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 460 · prototype

```
UE_API void DirectoryWatcher::FFileCache::IgnoreNewFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0946.md#sym-945761)

Комментарий исходника

```
Report an external change to the manager, such that a subsequent equal change reported by the os be ignored
```

<a id="sym-945969"></a>

## DirectoryWatcher::FFileCache::IgnoreFileModification

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 461 · prototype

```
UE_API void DirectoryWatcher::FFileCache::IgnoreFileModification(const FString & Filename)
```

[Разбор связанной реализации](symbols-0946.md#sym-945762)

<a id="sym-945970"></a>

## DirectoryWatcher::FFileCache::IgnoreMovedFile

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 462 · prototype

```
UE_API void DirectoryWatcher::FFileCache::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

[Разбор связанной реализации](symbols-0946.md#sym-945763)

<a id="sym-945971"></a>

## DirectoryWatcher::FFileCache::IgnoreDeletedFile

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 463 · prototype

```
UE_API void DirectoryWatcher::FFileCache::IgnoreDeletedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0946.md#sym-945764)

<a id="sym-945972"></a>

## DirectoryWatcher::FFileCache::GetNumDirtyFiles

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 466 · function

```
int32 DirectoryWatcher::FFileCache::GetNumDirtyFiles() const
```

Возвращает результат DirtyFiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает DirtyFiles.Num()
```

<a id="sym-945973"></a>

## DirectoryWatcher::FFileCache::IterateOutstandingChanges

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 474 · prototype

```
UE_API void DirectoryWatcher::FFileCache::IterateOutstandingChanges(TFunctionRef<bool (const FUpdateCacheTransaction &,const FDateTime &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945758)

Комментарий исходника

```
Iterate the number of pending changes to the cache with the specified predicate. Assumes Tick has been called (and thus, PendingTransactions is up-to-date)
@param InIter		A predicate to match files against (returning true to continue iteration, false to break), based on:
1) the pending transaction
2) the time the change was detected
```

<a id="sym-945974"></a>

## DirectoryWatcher::FFileCache::FilterOutstandingChanges

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 478 · prototype

```
UE_API TArray<FUpdateCacheTransaction> DirectoryWatcher::FFileCache::FilterOutstandingChanges(TFunctionRef<bool (const FUpdateCacheTransaction &,const FDateTime &)> InPredicate)
```

[Разбор связанной реализации](symbols-0946.md#sym-945760)

Комментарий исходника

```
Get pending changes to the cache. Transactions must be returned to CompleteTransaction to update the cache.
 Filter predicate receives a transaction and the time the change was reported.
```

<a id="sym-945975"></a>

## DirectoryWatcher::FFileCache::GetOutstandingChanges

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 479 · prototype

```
UE_API TArray<FUpdateCacheTransaction> DirectoryWatcher::FFileCache::GetOutstandingChanges()
```

[Разбор связанной реализации](symbols-0946.md#sym-945759)

<a id="sym-945976"></a>

## DirectoryWatcher::FFileCache::OnDirectoryChanged

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 484 · prototype

```
UE_API void DirectoryWatcher::FFileCache::OnDirectoryChanged(const TArray<FFileChangeData> & FileChanges)
```

[Разбор связанной реализации](symbols-0946.md#sym-945771)

Комментарий исходника

```
Called when the directory we are monitoring has been changed in some way
```

<a id="sym-945977"></a>

## DirectoryWatcher::FFileCache::DiffDirtyFiles

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 490 · prototype

```
UE_API void DirectoryWatcher::FFileCache::DiffDirtyFiles(TMap<FImmutableString,FFileData> & InDirtyFiles,TArray<FUpdateCacheTransaction> & OutTransactions,const FDirectoryState * InFileSystemState=nullptr) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945756)

Комментарий исходника

```
Diff the specified set of dirty files (absolute paths, or relative to the monitor directory), adding transactions to the specified array if necessary.
Optionally takes a directory state from which we can retrieve current file system state, without having to ask the FS directly.
 Optionally exclude files that have changed since the specified threshold, to ensure that related events get grouped together correctly.
```

<a id="sym-945978"></a>

## DirectoryWatcher::FFileCache::DetectRename

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 493 · prototype

```
UE_API void DirectoryWatcher::FFileCache::DetectRename()
```

Комментарий исходника

```
Detect a rename for the specified file
```

<a id="sym-945979"></a>

## DirectoryWatcher::FFileCache::GetAbsolutePath

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 496 · prototype

```
UE_API FString DirectoryWatcher::FFileCache::GetAbsolutePath(const FString & InTransactionPath) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945754)

Комментарий исходника

```
Get the absolute path from a transaction filename
```

<a id="sym-945980"></a>

## DirectoryWatcher::FFileCache::GetTransactionPath

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 499 · prototype

```
UE_API TOptional<FString> DirectoryWatcher::FFileCache::GetTransactionPath(const FString & InAbsolutePath) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945755)

Комментарий исходника

```
Get the transaction path from an absolute filename. Returns nothing if the absolute path is invalid (not under the correct folder, or not applicable)
```

<a id="sym-945981"></a>

## DirectoryWatcher::FFileCache::UnbindWatcher

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 502 · prototype

```
UE_API void DirectoryWatcher::FFileCache::UnbindWatcher()
```

[Разбор связанной реализации](symbols-0946.md#sym-945751)

Комментарий исходника

```
Unbind the watcher from the directory. Called on destruction.
```

<a id="sym-945982"></a>

## DirectoryWatcher::FFileCache::ReadCache

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 505 · prototype

```
UE_API TOptional<FDirectoryState> DirectoryWatcher::FFileCache::ReadCache() const
```

[Разбор связанной реализации](symbols-0946.md#sym-945752)

Комментарий исходника

```
Read the cache file data and return the contents
```

<a id="sym-945983"></a>

## DirectoryWatcher::FFileCache::ReadStateFromAsyncReader

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 508 · prototype

```
UE_API void DirectoryWatcher::FFileCache::ReadStateFromAsyncReader()
```

[Разбор связанной реализации](symbols-0946.md#sym-945768)

Комментарий исходника

```
Called when the initial async reader has finished harvesting file system timestamps
```

<a id="sym-945984"></a>

## DirectoryWatcher::FFileCache::HarvestDirtyFileHashes

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 511 · prototype

```
UE_API void DirectoryWatcher::FFileCache::HarvestDirtyFileHashes()
```

[Разбор связанной реализации](symbols-0946.md#sym-945769)

Комментарий исходника

```
Called to harvest any file hashes that have been generated by the DirtyFileHasher thread task
```

<a id="sym-945985"></a>

## DirectoryWatcher::FFileCache::RescanForDirtyFileHashes

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 512 · prototype

```
UE_API void DirectoryWatcher::FFileCache::RescanForDirtyFileHashes()
```

[Разбор связанной реализации](symbols-0946.md#sym-945770)

<a id="sym-945986"></a>

## DirectoryWatcher::FFileCache::UpdatePendingTransactions

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 515 · prototype

```
UE_API void DirectoryWatcher::FFileCache::UpdatePendingTransactions()
```

[Разбор связанной реализации](symbols-0946.md#sym-945757)

Комментарий исходника

```
Update our cache of pending transactions (to prevent diffing against the directory unnecessarily)
```

<a id="sym-945987"></a>

## DirectoryWatcher::FFileCache::GetPathToStore

Source/Developer/DirectoryWatcher/Public/FileCache.h, строка 518 · prototype

```
UE_API FString DirectoryWatcher::FFileCache::GetPathToStore(const FFilenameAndHash & InData) const
```

[Разбор связанной реализации](symbols-0946.md#sym-945767)

Комментарий исходника

```
Returns version of path to store
```

<a id="sym-945988"></a>

## DirectoryWatcher::MatchExtensionString

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 22 · prototype

```
bool DirectoryWatcher::MatchExtensionString(const TCHAR * Filename,const TCHAR * Extensions)
```

[Разбор связанной реализации](symbols-0946.md#sym-945772)

Комментарий исходника

```
Helper method to determine whether filename matches expected extensions
```

<a id="sym-945989"></a>

## DirectoryWatcher::FImmutableString::FImmutableString

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 28 · function

```
DirectoryWatcher::FImmutableString::FImmutableString(FString InString=FString ())
```

AST · строки 28–28

```
28 Инициализирует — : String(MoveTemp(InString)), CachedHash(0)
28 Пустое тело функции.
```

<a id="sym-945990"></a>

## DirectoryWatcher::FImmutableString::operator =

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 29 · function

```
FImmutableString & DirectoryWatcher::FImmutableString::operator =(FString InString)
```

Границы Ctags · строки 29–29

```
29 Записывает в String значение MoveTemp(InString)
29 Записывает в CachedHash значение 0
29 Возвращает *this
```

<a id="sym-945991"></a>

## DirectoryWatcher::FImmutableString::FImmutableString

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 31 · function

```
DirectoryWatcher::FImmutableString::FImmutableString(const TCHAR * InString)
```

AST · строки 31–31

```
31 Инициализирует — : String(InString), CachedHash(0)
31 Пустое тело функции.
```

<a id="sym-945992"></a>

## DirectoryWatcher::FImmutableString::operator =

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 32 · function

```
FImmutableString & DirectoryWatcher::FImmutableString::operator =(const TCHAR * InString)
```

Границы Ctags · строки 32–32

```
32 Записывает в String значение InString
32 Записывает в CachedHash значение 0
32 Возвращает *this
```

<a id="sym-945993"></a>

## DirectoryWatcher::FImmutableString::FImmutableString

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 34 · prototype

```
DirectoryWatcher::FImmutableString::FImmutableString(const FImmutableString &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-945994"></a>

## DirectoryWatcher::FImmutableString::operator =

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 35 · prototype

```
FImmutableString & DirectoryWatcher::FImmutableString::operator =(const FImmutableString &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-945995"></a>

## DirectoryWatcher::FImmutableString::FImmutableString

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 38 · function

```
DirectoryWatcher::FImmutableString::FImmutableString(FImmutableString && In)
```

AST · строки 38–38

```
38 Инициализирует — : String(MoveTemp(In.String)), CachedHash(MoveTemp(In.CachedHash))
38 Пустое тело функции.
```

<a id="sym-945996"></a>

## DirectoryWatcher::FImmutableString::operator =

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 39 · function

```
FImmutableString & DirectoryWatcher::FImmutableString::operator =(FImmutableString && In)
```

Границы Ctags · строки 39–39

```
39 Вызывает Swap(String, In.String)
39 Вызывает Swap(CachedHash, In.CachedHash)
39 Возвращает *this
```

<a id="sym-945997"></a>

## DirectoryWatcher::operator ==

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 42 · function

```
bool DirectoryWatcher::operator ==(const FImmutableString & A,const FImmutableString & B)
```

AST · строки 42–45

```
44 Возвращает GetTypeHash(A) == GetTypeHash(B) && A.String == B.String
```

<a id="sym-945998"></a>

## DirectoryWatcher::GetTypeHash

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 48 · function

```
uint32 DirectoryWatcher::GetTypeHash(const FImmutableString & In)
```

AST · строки 48–55

```
50 Если (In.CachedHash == 0 && In.String.Len() != 0)
52   Записывает в In.CachedHash значение GetTypeHash(In.String)
54 Возвращает In.CachedHash
```

<a id="sym-945999"></a>

## DirectoryWatcher::FImmutableString::Get

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 58 · function

```
const FString & DirectoryWatcher::FImmutableString::Get() const
```

Границы Ctags · строки 58–58

```
58 Возвращает String
```

<a id="sym-946000"></a>

## DirectoryWatcher::operator <<

Source/Developer/DirectoryWatcher/Public/FileCacheUtilities.h, строка 61 · function

```
FArchive & DirectoryWatcher::operator <<(FArchive & Ar,FImmutableString & InString)
```

Границы Ctags · строки 61–72

```
63 Операция — Ar << InString.String
64 Если (Ar.IsSaving())
66   Вызывает GetTypeHash(InString)
69 Операция — Ar << InString.CachedHash
71 Возвращает Ar
```

