# Записи 951001–952000

[По модулям](README.md) · [Предыдущий том](symbols-0951.md) · [Следующий том](symbols-0953.md)

<a id="sym-951001"></a>

## FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70502

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1573 · function

```
FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70502( const ILauncherProfileBuildCookRunPtr& BuildCookRun, EBuildTargetType BuildTarget )
```

Лямбда AST · строки 1573–1582

```
1572 Захват лямбды — []
1574 Если (BuildTarget == EBuildTargetType::Unknown)
1576   Возвращает BuildCookRun->GetAdditionalCommandLineParameters()
1578 Иначе
1580   Возвращает BuildCookRun->GetAdditionalTargetCommandLineParameters(BuildTarget)
```

<a id="sym-951002"></a>

## FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70602

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1585 · function

```
FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70602( const ILauncherProfileBuildCookRunPtr& BuildCookRun, EBuildTargetType BuildTarget, const FString& CommandLine )
```

Лямбда AST · строки 1585–1594

```
1584 Захват лямбды — []
1586 Если (BuildTarget == EBuildTargetType::Unknown)
1588   Вызывает BuildCookRun->SetAdditionalCommandLineParameters(CommandLine)
1590 Иначе
1592   Вызывает BuildCookRun->SetAdditionalTargetCommandLineParameters(CommandLine, BuildTarget)
```

<a id="sym-951003"></a>

## FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70702

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1597 · function

```
FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70702( EBuildTargetType BuildTarget, const FString& OtherCommandLine)
```

Лямбда AST · строки 1597–1600

```
1596 Захват лямбды — [this, UnifiedRunCommand, CombineCommandLine, GetCommandLine, SetCommandLine]
1598 Объявляет — FString CombinedCommandLine = FinalizeCommandLine(CombineCommandLine( GetCommandLine(UnifiedRunCommand, BuildTarget), OtherCommandLine ));
1599 Вызывает SetCommandLine( UnifiedRunCommand, BuildTarget, CombinedCommandLine)
```

<a id="sym-951004"></a>

## FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70802

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1603 · function

```
FLauncherWorker::MakeTemporaryUnifiedRunCommand::__anon907a3dc70802( const FString& BuildTargetName )
```

Лямбда AST · строки 1603–1613

```
1602 Захват лямбды — [BuildTargets]
1604 Перебор — for (const FTargetInfo& BuildTarget : BuildTargets)
1606   Если (BuildTarget.Name == BuildTargetName)
1608     Возвращает BuildTarget.Type
1612 Возвращает EBuildTargetType::Unknown
```

<a id="sym-951005"></a>

## FLauncherWorker::FinalizePlatforms

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1716 · function

```
TArray<FString> FLauncherWorker::FinalizePlatforms(const TArray<FString> & CookPlatforms,const ILauncherDeviceGroupPtr & DeviceGroup,bool bPreferCookedPlatforms) const
```

AST · строки 1716–1753

```
1718 Объявляет — TArray<FString> Platforms;
1719 Если (bPreferCookedPlatforms)
1721   Записывает в Platforms значение CookPlatforms
1725 Объявляет — FName Variant = NAME_None;
1727 Если (DeviceGroup.IsValid() && Platforms.Num() < 1)
1729   Объявляет — const TArray<FString>& Devices = DeviceGroup->GetDeviceIDs();
1731   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
1733     Объявляет — const FString& DeviceId = Devices[DeviceIndex];
1735     Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DeviceId);
1737     Если (DeviceProxy.IsValid())
1740       Записывает в Variant значение DeviceProxy->GetTargetDeviceVariant(DeviceId)
1741       Вызывает Platforms.AddUnique(DeviceProxy->GetTargetPlatformName(Variant))
1747 Если (Platforms.Num() == 0)
1749   Записывает в Platforms значение CookPlatforms
1752 Возвращает MoveTemp(Platforms)
```

<a id="sym-951006"></a>

## FLauncherWorker::FinalizeCommandLine

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1755 · function

```
FString FLauncherWorker::FinalizeCommandLine(const FString & CommandLine) const
```

AST · строки 1755–1768

```
1757 Объявляет — const TCHAR* CommandLinePtr = CommandLine.GetCharArray().GetData();
1759 Объявляет — TArray<FString> Result;
1761 Объявляет — FString Token;
1762 Цикл с условием — while( CommandLinePtr != nullptr && FParse::Token(CommandLinePtr, Token, false) )
1764   Вызывает Result.AddUnique(Token)
1767 Возвращает FString::Join(Result, TEXT(" "))
```

<a id="sym-951007"></a>

## FLauncherWorker::CreateAndExecuteTasks

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1775 · function

```
void FLauncherWorker::CreateAndExecuteTasks(const ILauncherProfileRef & InProfile)
```

AST · строки 1775–1979

```
1777 Записывает в InputPipe значение UE::HAL::NewPipe
1779 Объявляет — TArray<FString> Platforms;
1780 Объявляет — TArray<FString> DeviceIDs;
1781 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : InProfile->GetBuildCookRunCommands())
1783   Объявляет — bool bPreferCookedPlatforms = BuildCookRun->GetCookMode() == ELauncherProfileCookModes::ByTheBook || BuildCookRun->ShouldBuild();
1784   Объявляет — TArray<FString> FinalPlatforms = FinalizePlatforms(BuildCookRun->GetCookedPlatforms(), BuildCookRun->GetDeployedDeviceGroup(), bPreferCookedPlatforms);
1785   Перебор — for (const FString& Platform : FinalPlatforms)
1787     Вызывает Platforms.AddUnique(Platform)
1790   Перебор — for (const FString& DeviceID : BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs())
1792     Вызывает DeviceIDs.AddUnique(DeviceID)
1795   Ветка препроцессора — #if !WITH_EDITOR
1797     Вызывает check( BuildCookRun->GetCookMode() != ELauncherProfileCookModes::ByTheBookInEditor )
1798     Вызывает check( BuildCookRun->GetCookMode() != ELauncherProfileCookModes::OnTheFlyInEditor )
1803 Объявляет — TSharedPtr<FLauncherTask> NextTask;
1804 Объявляет — auto AddTask = [this, &NextTask](TSharedPtr<FLauncherTask> NewTask, ILauncherProfileUATCommandPtr UnifiedUATCommand = nullptr) { NewTask->OnStarted().AddRaw(this, &FLauncherWorker::OnTaskStarted, UnifiedUATCommand); NewTask->OnCompleted().AddRaw(this, &FLauncherWorker::OnTaskCompleted); if (NextTask.IsValid()) { NextTask->AddContinuation(NewTask); NextTask = NewTask; } else { NextTask = TaskChain = NewTask; } };
1820 Если (InProfile->GetFirstBuildCookRun().IsValid() && InProfile->GetFirstBuildCookRun()->GetCookMode() == ELauncherProfileCookModes::ByTheBookInEditor)
1823   Операция — struct FWaitForCookInEditorToFinish: FLauncherTask { FWaitForCookInEditorToFinish() : FLauncherTask{TEXT("Cooking in the editor"), TEXT("Preparing content to run on device")} { } protected: virtual bool PerformTask(const FLauncherTaskChainState& InChainState) override { while ( !InChainState.Profile->OnIsCookFinished().Execute() ) { if (IsCancelling()) { InChainState.Profile->OnCookCanceled().Execute(); return false; } FPlatformProcess::Sleep( 0.1f ); } return true; } }
1845   Вызывает AddTask(MakeShared<FWaitForCookInEditorToFinish>())
1849 Объявляет — TArray<ILauncherProfileUATCommandRef> UATCommands = InProfile->GetUATCommands();
1850 Вызывает UATCommands.Sort( []( const ILauncherProfileUATCommandRef& A, const ILauncherProfileUATCommandRef& B) { return A->GetOrder() < B->GetOrder(); })
1854 Объявляет — int UATCommandIndex = 0;
1857 Объявляет — FCommandAdjustments CommandAdjustments;
1858 Объявляет — TArray<FCommandDesc> Commands;
1859 Объявляет — FString StartString;
1860 Объявляет — FString UATCommandString;
1863 Если (Profile->ShouldUpdateDeviceFlash() && DeviceIDs.Num() > 0)
1865   Обновляет UATCommandString операцией += с FString::Printf(TEXT("Turnkey -command=VerifySdk -type=Flash -device=%s -UpdateIfNeeded -WaitForUATMutex %s "), *FString::Join(DeviceIDs, TEXT("+")), *ITurnkeyIOModule::Get().GetUATParams())
1869 Объявляет — ILauncherProfileUATCommandPtr UnifiedRunUATCommand;
1870 Если (InProfile->GetAutomatedTests().Num() > 0)
1873   Записывает в CommandAdjustments.bDisableRun значение true
1875 Иначе
1878   Записывает в UnifiedRunUATCommand значение MakeTemporaryUnifiedRunCommand(InProfile)
1879   Если (UnifiedRunUATCommand.IsValid())
1881     Вызывает UATCommands.Add(UnifiedRunUATCommand.ToSharedRef())
1882     Записывает в CommandAdjustments.bDisableRun значение true
1888 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
1890   Объявляет — FCommandAdjustments Adjustments = CommandAdjustments;
1891   Если (UATCommand == UnifiedRunUATCommand)
1893     Записывает в Adjustments.bDisableRun значение false
1894     Записывает в Adjustments.bPreferCookedPlatforms значение true
1897   Обновляет UATCommandString операцией += с CreateUATCommand(UATCommand, InProfile, Platforms, Commands, StartString, Adjustments)
1898   Обновляет UATCommandString операцией += с TEXT(" ")
1903 Если (Profile->GetAutomatedTests().Num() > 0)
1905   Объявляет — FCommandDesc Desc;
1906   Объявляет — FText Command = LOCTEXT("LauncherAutoTestDesc", "Automated Testing");
1907   Записывает в Desc.Name значение "Automated Testing Task"
1908   Записывает в Desc.Desc значение Command.ToString()
1909   Записывает в Desc.EndText значение TEXT("********** AUTOMATED TESTS COMPLETED **********")
1910   Вызывает Commands.Add(Desc)
1916 Объявляет — FCommandDesc Desc;
1917 Объявляет — FText Command = LOCTEXT("LauncherCompletionDesc", "UAT post launch cleanup");
1918 Записывает в Desc.Name значение "Post Launch Task"
1919 Записывает в Desc.Desc значение Command.ToString()
1920 Записывает в Desc.EndText значение TEXT("********** LAUNCH COMPLETED **********")
1921 Вызывает Commands.Add(Desc)
1924 Объявляет — TSharedPtr<FLauncherTask> LaunchTask = MakeShareable(new FLauncherUATTask(UATCommandString, TEXT("Launch Task"), TEXT("Launching UAT..."), InputPipe, Process, this, StartString));
1925 Вызывает AddTask(LaunchTask, UnifiedRunUATCommand)
1926 Цикл — for (int32 Index = 0; Index < Commands.Num(); ++Index)
1928   Операция — struct FLauncherWaitTask: FLauncherTask { FLauncherWaitTask(FString InCommandEnd, FString InName, FString InDesc, UE::HAL::FProcess& InProcess, ILauncherWorker* InWorker) : FLauncherTask{MoveTemp(InName), MoveTemp(InDesc)} , CommandText{MoveTemp(InCommandEnd)} , Process{InProcess} , LauncherWorker{InWorker} { InWorker->OnOutputReceived().AddRaw(this, &FLauncherWaitTask::HandleOutputReceived); } virtual void Exit() { LauncherWorker->OnOutputReceived().RemoveAll(this); } protected: virtual bool PerformTask(const FLauncherTaskChainState& InChainState) override { while (!EndTextFound.load(std::memory_order_relaxed)) { if (!Process.IsRunning()) { Result = *Process.GetExitCode(); break; } FPlatformProcess::Sleep(0.25); } return Result == 0; } void HandleOutputReceived(const FString& InMessage) { EndTextFound.store(EndTextFound.load(std::memory_order_relaxed) || InMessage.Contains(CommandText), std::memory_order_relaxed); } private: FString CommandText; UE::HAL::FProcess& Process; ILauncherWorker* LauncherWorker = nullptr; std::atomic_bool EndTextFound = false; }
1972   Вызывает AddTask(MakeShared<FLauncherWaitTask>(Commands[Index].EndText, Commands[Index].Name, Commands[Index].Desc, Process, this))
1976 Записывает в ChainState.Profile значение InProfile
1977 Записывает в ChainState.SessionId значение FGuid::NewGuid()
1978 Вызывает TaskChain->Execute(&ChainState)
```

<a id="sym-951008"></a>

## FLauncherWorker::CreateAndExecuteTasks::__anon907a3dc70902

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1805 · function

```
FLauncherWorker::CreateAndExecuteTasks::__anon907a3dc70902(TSharedPtr<FLauncherTask> NewTask, ILauncherProfileUATCommandPtr UnifiedUATCommand = nullptr)
```

Лямбда AST · строки 1805–1818

```
1804 Захват лямбды — [this, &NextTask]
1806 Вызывает NewTask->OnStarted().AddRaw(this, &FLauncherWorker::OnTaskStarted, UnifiedUATCommand)
1807 Вызывает NewTask->OnCompleted().AddRaw(this, &FLauncherWorker::OnTaskCompleted)
1809 Если (NextTask.IsValid())
1811   Вызывает NextTask->AddContinuation(NewTask)
1812   Записывает в NextTask значение NewTask
1814 Иначе
1816   Записывает в NextTask значение TaskChain = NewTask
```

<a id="sym-951009"></a>

## FLauncherWorker::CreateAndExecuteTasks::FWaitForCookInEditorToFinish::FWaitForCookInEditorToFinish

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1825 · function

```
FLauncherWorker::CreateAndExecuteTasks::FWaitForCookInEditorToFinish::FWaitForCookInEditorToFinish()
```

AST · строки 1825–1828

```
1826 Инициализирует — : FLauncherTask{TEXT("Cooking in the editor"), TEXT("Preparing content to run on device")}
1827 Пустое тело функции.
```

<a id="sym-951010"></a>

## FLauncherWorker::CreateAndExecuteTasks::FWaitForCookInEditorToFinish::PerformTask

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1831 · function

```
bool FLauncherWorker::CreateAndExecuteTasks::FWaitForCookInEditorToFinish::PerformTask(const FLauncherTaskChainState & InChainState)
```

AST · строки 1831–1843

```
1833 Цикл с условием — while ( !InChainState.Profile->OnIsCookFinished().Execute() )
1835   Если (IsCancelling())
1837     Вызывает InChainState.Profile->OnCookCanceled().Execute()
1838     Возвращает false
1840   Вызывает FPlatformProcess::Sleep( 0.1f )
1842 Возвращает true
```

<a id="sym-951011"></a>

## FLauncherWorker::CreateAndExecuteTasks::__anon907a3dc70a02

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1851 · function

```
FLauncherWorker::CreateAndExecuteTasks::__anon907a3dc70a02( const ILauncherProfileUATCommandRef& A, const ILauncherProfileUATCommandRef& B)
```

Лямбда AST · строки 1851–1853

```
1850 Захват лямбды — []
1852 Возвращает A->GetOrder() < B->GetOrder()
```

<a id="sym-951012"></a>

## FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::FLauncherWaitTask

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1930 · function

```
FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::FLauncherWaitTask(FString InCommandEnd,FString InName,FString InDesc,UE::HAL::FProcess & InProcess,ILauncherWorker * InWorker)
```

AST · строки 1930–1937

```
1931 Инициализирует — : FLauncherTask{MoveTemp(InName), MoveTemp(InDesc)} , CommandText{MoveTemp(InCommandEnd)} , Process{InProcess} , LauncherWorker{InWorker}
1936 Вызывает InWorker->OnOutputReceived().AddRaw(this, &FLauncherWaitTask::HandleOutputReceived)
```

<a id="sym-951013"></a>

## FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::Exit

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1939 · function

```
void FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::Exit()
```

AST · строки 1939–1942

```
1941 Вызывает LauncherWorker->OnOutputReceived().RemoveAll(this)
```

<a id="sym-951014"></a>

## FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::PerformTask

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1945 · function

```
bool FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::PerformTask(const FLauncherTaskChainState & InChainState)
```

AST · строки 1945–1959

```
1947 Цикл с условием — while (!EndTextFound.load(std::memory_order_relaxed))
1949   Если (!Process.IsRunning())
1951     Записывает в Result значение *Process.GetExitCode()
1952     Выходит из ближайшего цикла или switch — break;
1955   Вызывает FPlatformProcess::Sleep(0.25)
1958 Возвращает Result == 0
```

<a id="sym-951015"></a>

## FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::HandleOutputReceived

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1961 · function

```
void FLauncherWorker::CreateAndExecuteTasks::FLauncherWaitTask::HandleOutputReceived(const FString & InMessage)
```

AST · строки 1961–1964

```
1963 Вызывает EndTextFound.store(EndTextFound.load(std::memory_order_relaxed) || InMessage.Contains(CommandText), std::memory_order_relaxed)
```

<a id="sym-951016"></a>

## FLauncherWorker::HandleDeviceProxyManagerProxyRemoved

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 1982 · function

```
void FLauncherWorker::HandleDeviceProxyManagerProxyRemoved(const TSharedRef<ITargetDeviceProxy> & RemovedProxy,ILauncherProfileUATCommandPtr UnifiedUATCommand)
```

AST · строки 1982–2029

```
1984 Объявляет — TArray<FName> Variants;
1985 Вызывает RemovedProxy->GetVariants(Variants)
1987 Объявляет — TSet<FString> TargetDeviceIds;
1988 Перебор — for (FName Variant : Variants)
1990   Вызывает TargetDeviceIds.Append( RemovedProxy->GetTargetDeviceIds(Variant) )
1993 Объявляет — TArray<ILauncherProfileUATCommandRef> UATCommands = Profile->GetUATCommands();
1994 Если (UnifiedUATCommand.IsValid())
1996   Вызывает UATCommands.Add(UnifiedUATCommand.ToSharedRef())
1999 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
2001   Если (!UATCommand->IsEnabled())
2003     Переходит к следующей итерации — continue;
2006   Если (ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun())
2008     Если (BuildCookRun->GetLaunchMode() != ELauncherProfileLaunchModes::DoNotLaunch && (!UnifiedUATCommand.IsValid() || UnifiedUATCommand == UATCommand))
2010       Объявляет — ILauncherDeviceGroupPtr DeviceGroup = BuildCookRun->GetDeployedDeviceGroup();
2012       Если (DeviceGroup.IsValid() && DeviceGroup->GetNumDevices() > 0)
2015         Перебор — for (const FString& TargetDeviceId : TargetDeviceIds)
2017           Вызывает DeviceGroup->RemoveDevice(TargetDeviceId)
2018           Если (DeviceGroup->GetNumDevices() == 0)
2021             Вызывает Stop()
2022             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-951017"></a>

## FLauncherWorker::EnableDeviceDiscoveryListener

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 2032 · function

```
void FLauncherWorker::EnableDeviceDiscoveryListener(ILauncherProfileUATCommandPtr UnifiedUATCommand)
```

AST · строки 2032–2038

```
2034 Если (!OnProxyRemovedDelegateHandle.IsValid())
2036   Записывает в OnProxyRemovedDelegateHandle значение DeviceProxyManager->OnProxyRemoved().AddRaw(this, &FLauncherWorker::HandleDeviceProxyManagerProxyRemoved, UnifiedUATCommand)
```

<a id="sym-951018"></a>

## FLauncherWorker::DisableDeviceDiscoveryListener

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 2041 · function

```
void FLauncherWorker::DisableDeviceDiscoveryListener()
```

AST · строки 2041–2049

```
2043 Если (OnProxyRemovedDelegateHandle.IsValid())
2045   Вызывает DeviceProxyManager->OnProxyRemoved().Remove(OnProxyRemovedDelegateHandle)
2046   Вызывает OnProxyRemovedDelegateHandle.Reset()
```

<a id="sym-951019"></a>

## FLauncherWorker::TerminateLaunchedProcess

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.cpp, строка 2052 · function

```
bool FLauncherWorker::TerminateLaunchedProcess()
```

AST · строки 2052–2101

```
2054 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : Profile->GetUATCommands())
2056   Объявляет — TArray<FString> Devices;
2057   Если (const ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun())
2060     Объявляет — ILauncherDeviceGroupPtr DeviceGroup = BuildCookRun->GetDeployedDeviceGroup();
2061     Объявляет — FName Variant = NAME_None;
2064     Объявляет — FString DeviceNamesParam = TEXT("");
2065     Если (DeviceGroup.IsValid())
2067       Записывает в Devices значение DeviceGroup->GetDeviceIDs()
2072   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
2074     Объявляет — const FString& DeviceId = Devices[DeviceIndex];
2076     Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DeviceId);
2077     Если (DeviceProxy.IsValid())
2079       Объявляет — FName TargetDeviceVariant = DeviceProxy->GetTargetDeviceVariant(DeviceId);
2081       Объявляет — FString TargetDeviceId = DeviceId;
2084       Объявляет — int32 InPos = TargetDeviceId.Find("@", ESearchCase::CaseSensitive);
2085       Если (InPos > 0)
2087         Вызывает TargetDeviceId.RightInline(TargetDeviceId.Len() - InPos - 1, EAllowShrinking::No)
2092       Если (CachedDevicePackagePair.Contains(TargetDeviceId))
2094         Вызывает DeviceProxy->TerminateLaunchedProcess(TargetDeviceVariant, CachedDevicePackagePair[TargetDeviceId])
2100 Возвращает true
```

<a id="sym-951020"></a>

## FLauncherWorker::FLauncherWorker

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 32 · prototype

```
FLauncherWorker::FLauncherWorker(const TSharedRef<ITargetDeviceProxyManager> & InDeviceProxyManager,const ILauncherProfileRef & InProfile,const TCHAR * InWorkerName)
```

[Разбор связанной реализации](symbols-0951.md#sym-950981)

Комментарий исходника

```
Creates and initializes a new instance.

@param InDeviceProxyManager The target device proxy manager to use.
@param InProfile The profile to process.
@param InWorkerName The name of the worker thread.
```

<a id="sym-951021"></a>

## FLauncherWorker::~FLauncherWorker

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 34 · function

```
FLauncherWorker::~FLauncherWorker()
```

AST · строки 34–43

```
36 Если (Thread)
38   Вызывает Thread->WaitForCompletion()
41 Вызывает TaskChain.Reset()
42 Вызывает DisableDeviceDiscoveryListener()
```

<a id="sym-951022"></a>

## FLauncherWorker::IsValid

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 46 · function

```
bool FLauncherWorker::IsValid() const
```

Возвращает результат bool с аргументами Thread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает bool(Thread)
```

<a id="sym-951023"></a>

## FLauncherWorker::Init

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 53 · prototype

```
bool FLauncherWorker::Init()
```

[Разбор связанной реализации](symbols-0951.md#sym-950982)

<a id="sym-951024"></a>

## FLauncherWorker::Run

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 55 · prototype

```
uint32 FLauncherWorker::Run()
```

[Разбор связанной реализации](symbols-0951.md#sym-950983)

<a id="sym-951025"></a>

## FLauncherWorker::Stop

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 57 · prototype

```
void FLauncherWorker::Stop()
```

[Разбор связанной реализации](symbols-0951.md#sym-950986)

<a id="sym-951026"></a>

## FLauncherWorker::Exit

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 59 · function

```
void FLauncherWorker::Exit()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-951027"></a>

## FLauncherWorker::Cancel

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 63 · prototype

```
void FLauncherWorker::Cancel()
```

[Разбор связанной реализации](symbols-0951.md#sym-950987)

<a id="sym-951028"></a>

## FLauncherWorker::CancelAndWait

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 65 · prototype

```
void FLauncherWorker::CancelAndWait()
```

[Разбор связанной реализации](symbols-0951.md#sym-950988)

<a id="sym-951029"></a>

## FLauncherWorker::GetStatus

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 67 · function

```
ELauncherWorkerStatus::Type FLauncherWorker::GetStatus() const
```

Возвращает результат Status.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Status.load(std::memory_order_relaxed)
```

<a id="sym-951030"></a>

## FLauncherWorker::GetTasks

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 72 · prototype

```
int32 FLauncherWorker::GetTasks(TArray<ILauncherTaskPtr> & OutTasks) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950989)

<a id="sym-951031"></a>

## FLauncherWorker::OnOutputReceived

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 74 · function

```
FOutputMessageReceivedDelegate & FLauncherWorker::OnOutputReceived()
```

Границы Ctags · строки 74–77

```
76 Возвращает OutputMessageReceived
```

<a id="sym-951032"></a>

## FLauncherWorker::OnStageStarted

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 79 · function

```
FOnStageStartedDelegate & FLauncherWorker::OnStageStarted()
```

Границы Ctags · строки 79–82

```
81 Возвращает StageStarted
```

<a id="sym-951033"></a>

## FLauncherWorker::OnStageCompleted

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 84 · function

```
FOnStageCompletedDelegate & FLauncherWorker::OnStageCompleted()
```

Границы Ctags · строки 84–87

```
86 Возвращает StageCompleted
```

<a id="sym-951034"></a>

## FLauncherWorker::OnCompleted

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 89 · function

```
FOnLaunchCompletedDelegate & FLauncherWorker::OnCompleted()
```

Границы Ctags · строки 89–92

```
91 Возвращает LaunchCompleted
```

<a id="sym-951035"></a>

## FLauncherWorker::OnCanceled

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 94 · function

```
FOnLaunchCanceledDelegate & FLauncherWorker::OnCanceled()
```

Границы Ctags · строки 94–97

```
96 Возвращает LaunchCanceled
```

<a id="sym-951036"></a>

## FLauncherWorker::GetLauncherProfile

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 99 · function

```
ILauncherProfilePtr FLauncherWorker::GetLauncherProfile() const
```

AST · строки 99–102

```
101 Возвращает Profile
```

<a id="sym-951037"></a>

## FLauncherWorker::HandleDeviceProxyManagerProxyRemoved

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 105 · prototype

```
void FLauncherWorker::HandleDeviceProxyManagerProxyRemoved(const TSharedRef<ITargetDeviceProxy> & RemovedProxy,ILauncherProfileUATCommandPtr UnifiedUATCommand)
```

[Разбор связанной реализации](symbols-0952.md#sym-951016)

Комментарий исходника

```
Callback for when a device proxy has been removed from the device proxy manager.
```

<a id="sym-951038"></a>

## FLauncherWorker::AddDevicePackagePair

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 110 · function

```
void FLauncherWorker::AddDevicePackagePair(const FString & Device,const FString & Package)
```

Передаёт управление CachedDevicePackagePair.Add с аргументами Device, Package. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает CachedDevicePackagePair.Add(Device, Package)
```

<a id="sym-951039"></a>

## FLauncherWorker::MakeBuildCookRunParamsForProjectCustomBuild

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 119 · prototype

```
FString FLauncherWorker::MakeBuildCookRunParamsForProjectCustomBuild(const ILauncherProfileRef & InProfile,const TArray<FString> & InPlatforms)
```

[Разбор связанной реализации](symbols-0951.md#sym-950998)

Комментарий исходника

```
Returns best-guess BuildCookRun parameters for the given profile in the format expected by FProjectBuidSettings::BuildCookRunParams
 Used by the Project custom Build's "import from Project Launcher" menu
```

<a id="sym-951040"></a>

## FLauncherWorker::CreateAndExecuteTasks

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 128 · prototype

```
void FLauncherWorker::CreateAndExecuteTasks(const ILauncherProfileRef & InProfile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951007)

Комментарий исходника

```
Creates the tasks for the specified profile.

@param InProfile - The profile to create tasks for.
```

<a id="sym-951041"></a>

## FLauncherWorker::OnTaskStarted

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 130 · prototype

```
void FLauncherWorker::OnTaskStarted(const FString & TaskName,ILauncherProfileUATCommandPtr UnifiedUATCommand)
```

[Разбор связанной реализации](symbols-0951.md#sym-950990)

<a id="sym-951042"></a>

## FLauncherWorker::OnTaskCompleted

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 131 · prototype

```
void FLauncherWorker::OnTaskCompleted(const FString & TaskName)
```

[Разбор связанной реализации](symbols-0951.md#sym-950991)

<a id="sym-951043"></a>

## FLauncherWorker::CreateUATCommandForBuildCookRun

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 138 · prototype

```
FString FLauncherWorker::CreateUATCommandForBuildCookRun(const ILauncherProfileBuildCookRunRef & InBuildCookRun,const ILauncherProfileRef & InProfile,TArray<FCommandDesc> & OutCommands,FString & OutCommandStart,const FCommandAdjustments & Adjustments,bool bForTurnkeyCustomBuild=false)
```

[Разбор связанной реализации](symbols-0951.md#sym-950994)

<a id="sym-951044"></a>

## FLauncherWorker::CreateUATCommand

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 140 · prototype

```
FString FLauncherWorker::CreateUATCommand(const ILauncherProfileUATCommandRef & InUATCommand,const ILauncherProfileRef & InProfile,const TArray<FString> & InPlatforms,TArray<FCommandDesc> & OutCommands,FString & OutCommandStart,const FCommandAdjustments & Adjustments)
```

[Разбор связанной реализации](symbols-0951.md#sym-950997)

<a id="sym-951045"></a>

## FLauncherWorker::CreateUATCommandForAutomatedTest

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 142 · prototype

```
FString FLauncherWorker::CreateUATCommandForAutomatedTest(const ILauncherProfileAutomatedTestRef & InAutomatedTest,const ILauncherProfileRef & InProfile,const TArray<FString> & InPlatforms,TArray<FCommandDesc> & OutCommands,FString & OutCommandStart,const FCommandAdjustments & Adjustments)
```

[Разбор связанной реализации](symbols-0951.md#sym-950995)

<a id="sym-951046"></a>

## FLauncherWorker::MakeTemporaryUnifiedRunCommand

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 144 · prototype

```
ILauncherProfileUATCommandPtr FLauncherWorker::MakeTemporaryUnifiedRunCommand(const ILauncherProfileRef & InProfile)
```

[Разбор связанной реализации](symbols-0951.md#sym-950999)

<a id="sym-951047"></a>

## FLauncherWorker::FinalizePlatforms

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 145 · prototype

```
TArray<FString> FLauncherWorker::FinalizePlatforms(const TArray<FString> & CookPlatforms,const ILauncherDeviceGroupPtr & DeviceGroup,bool bPreferCookedPlatforms) const
```

[Разбор связанной реализации](symbols-0952.md#sym-951005)

<a id="sym-951048"></a>

## FLauncherWorker::FinalizeCommandLine

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 146 · prototype

```
FString FLauncherWorker::FinalizeCommandLine(const FString & CommandLine) const
```

[Разбор связанной реализации](symbols-0952.md#sym-951006)

<a id="sym-951049"></a>

## FLauncherWorker::EnableDeviceDiscoveryListener

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 149 · prototype

```
void FLauncherWorker::EnableDeviceDiscoveryListener(ILauncherProfileUATCommandPtr UnifiedUATCommand)
```

[Разбор связанной реализации](symbols-0952.md#sym-951017)

Комментарий исходника

```
start listening to the device discovery routine
```

<a id="sym-951050"></a>

## FLauncherWorker::DisableDeviceDiscoveryListener

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 152 · prototype

```
void FLauncherWorker::DisableDeviceDiscoveryListener()
```

[Разбор связанной реализации](symbols-0952.md#sym-951018)

Комментарий исходника

```
stop listening to the device discovery routine
```

<a id="sym-951051"></a>

## FLauncherWorker::TerminateLaunchedProcess

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 155 · prototype

```
bool FLauncherWorker::TerminateLaunchedProcess()
```

[Разбор связанной реализации](symbols-0952.md#sym-951019)

Комментарий исходника

```
Cancel the currently running application on all devices
```

<a id="sym-951052"></a>

## FLauncherWorker::FLauncherWorker

Source/Developer/LauncherServices/Private/Launcher/LauncherWorker.h, строка 158 · function

```
FLauncherWorker::FLauncherWorker(ENoInit)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-951053"></a>

## FLauncherServicesModule::CreateDeviceGroup

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 23 · function

```
ILauncherDeviceGroupRef FLauncherServicesModule::CreateDeviceGroup()
```

AST · строки 23–26

```
25 Возвращает MakeShareable(new FLauncherDeviceGroup())
```

<a id="sym-951054"></a>

## FLauncherServicesModule::CreateDeviceGroup

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 28 · function

```
ILauncherDeviceGroupRef FLauncherServicesModule::CreateDeviceGroup(const FGuid & Guid,const FString & Name)
```

AST · строки 28–31

```
30 Возвращает MakeShareable(new FLauncherDeviceGroup(Guid, Name))
```

<a id="sym-951055"></a>

## FLauncherServicesModule::CreateLauncher

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 33 · function

```
ILauncherRef FLauncherServicesModule::CreateLauncher()
```

AST · строки 33–38

```
35 Объявляет — ILauncherRef Launcher = MakeShareable(new FLauncher());
36 Вызывает OnCreateLauncherDelegate.Broadcast(Launcher)
37 Возвращает Launcher
```

<a id="sym-951056"></a>

## FLauncherServicesModule::CreateProfile

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 40 · function

```
ILauncherProfileRef FLauncherServicesModule::CreateProfile(const FString & ProfileName)
```

AST · строки 40–47

```
42 Объявляет — ILauncherProfileManagerRef ProfileManager = GetProfileManager();
43 Объявляет — TSharedRef<FLauncherProfile> NewProfile = MakeShared<FLauncherProfile>(ProfileManager, FGuid(), ProfileName);
44 Вызывает NewProfile->SetDefaults()
46 Возвращает NewProfile
```

<a id="sym-951057"></a>

## FLauncherServicesModule::GetProfileManager

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 49 · function

```
ILauncherProfileManagerRef FLauncherServicesModule::GetProfileManager()
```

AST · строки 49–60

```
51 Если (!ProfileManagerSingleton.IsValid())
53   Объявляет — TSharedPtr<FLauncherProfileManager> ProfileManager = MakeShareable(new FLauncherProfileManager());
54   Вызывает ProfileManager->Load()
55   Записывает в ProfileManagerSingleton значение ProfileManager
56   Вызывает ProfileManagerInitializedDelegate.Broadcast(*ProfileManager)
59 Возвращает ProfileManagerSingleton.ToSharedRef()
```

<a id="sym-951058"></a>

## FLauncherServicesModule::DECLARE_DERIVED_EVENT

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 62 · prototype

```
FLauncherServicesModule::DECLARE_DERIVED_EVENT(FLauncherServicesModule,ILauncherServicesModule::FLauncherServicesSDKNotInstalled,FLauncherServicesSDKNotInstalled)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-951059"></a>

## FLauncherServicesModule::OnLauncherServicesSDKNotInstalled

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 63 · function

```
FLauncherServicesSDKNotInstalled & FLauncherServicesModule::OnLauncherServicesSDKNotInstalled()
```

Границы Ctags · строки 63–66

```
65 Возвращает LauncherServicesSDKNotInstalled
```

<a id="sym-951060"></a>

## FLauncherServicesModule::BroadcastLauncherServicesSDKNotInstalled

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 67 · function

```
void FLauncherServicesModule::BroadcastLauncherServicesSDKNotInstalled(const FString & PlatformName,const FString & DocLink)
```

Возвращает результат LauncherServicesSDKNotInstalled.Broadcast с аргументами PlatformName, DocLink. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LauncherServicesSDKNotInstalled.Broadcast(PlatformName, DocLink)
```

<a id="sym-951061"></a>

## FLauncherServicesModule::GetExecutableForCommandlets

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 72 · function

```
FString FLauncherServicesModule::GetExecutableForCommandlets() const
```

AST · строки 72–101

```
74 Объявляет — FString ExecutableName;
75 Ветка препроцессора — #if WITH_EDITOR
76   Записывает в ExecutableName значение FString(FPlatformProcess::ExecutablePath())
77   Ветка препроцессора — #if PLATFORM_WINDOWS
79     Если (ExecutableName.EndsWith(".exe", ESearchCase::IgnoreCase) && !FPaths::GetBaseFilename(ExecutableName).EndsWith("-cmd", ESearchCase::IgnoreCase))
81       Объявляет — FString NewExeName = ExecutableName.Left(ExecutableName.Len() - 4) + "-Cmd.exe";
82       Если (FPaths::FileExists(NewExeName))
84         Записывает в ExecutableName значение NewExeName
87     Ветка препроцессора — #elif PLATFORM_MAC
89       Если (!FPaths::GetBaseFilename(ExecutableName).EndsWith("-cmd", ESearchCase::IgnoreCase))
91         Объявляет — FString NewExeName = ExecutableName + "-Cmd";
92         Если (FPaths::FileExists(NewExeName))
94           Записывает в ExecutableName значение NewExeName
99 Возвращает ExecutableName
```

<a id="sym-951062"></a>

## IMPLEMENT_MODULE

Source/Developer/LauncherServices/Private/LauncherServicesModule.cpp, строка 120 · prototype

```
IMPLEMENT_MODULE(FLauncherServicesModule,LauncherServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-951063"></a>

## FLauncherDeviceGroup::FLauncherDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 21 · function

```
FLauncherDeviceGroup::FLauncherDeviceGroup()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-951064"></a>

## FLauncherDeviceGroup::FLauncherDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 29 · function

```
FLauncherDeviceGroup::FLauncherDeviceGroup(const FGuid & InId,const FString & InName)
```

AST · строки 29–32

```
30 Инициализирует — : Id(InId) , Name(InName)
32 Пустое тело функции.
```

<a id="sym-951065"></a>

## FLauncherDeviceGroup::AddDevice

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 38 · function

```
void FLauncherDeviceGroup::AddDevice(const FString & DeviceID)
```

AST · строки 38–43

```
40 Вызывает Devices.AddUnique(DeviceID)
42 Вызывает DeviceAddedDelegate.Broadcast(AsShared(), DeviceID)
```

<a id="sym-951066"></a>

## FLauncherDeviceGroup::GetDeviceIDs

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 45 · function

```
const TArray<FString> & FLauncherDeviceGroup::GetDeviceIDs()
```

Границы Ctags · строки 45–48

```
47 Возвращает Devices
```

<a id="sym-951067"></a>

## FLauncherDeviceGroup::GetId

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 50 · function

```
FGuid FLauncherDeviceGroup::GetId() const
```

AST · строки 50–53

```
52 Возвращает Id
```

<a id="sym-951068"></a>

## FLauncherDeviceGroup::GetName

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 55 · function

```
const FString & FLauncherDeviceGroup::GetName() const
```

Границы Ctags · строки 55–58

```
57 Возвращает Name
```

<a id="sym-951069"></a>

## FLauncherDeviceGroup::GetNumDevices

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 60 · function

```
int32 FLauncherDeviceGroup::GetNumDevices() const
```

Возвращает результат Devices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Devices.Num()
```

<a id="sym-951070"></a>

## FLauncherDeviceGroup::OnDeviceAdded

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 65 · function

```
FOnLauncherDeviceGroupDeviceAdded & FLauncherDeviceGroup::OnDeviceAdded()
```

Границы Ctags · строки 65–68

```
67 Возвращает DeviceAddedDelegate
```

<a id="sym-951071"></a>

## FLauncherDeviceGroup::OnDeviceRemoved

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 70 · function

```
FOnLauncherDeviceGroupDeviceRemoved & FLauncherDeviceGroup::OnDeviceRemoved()
```

Границы Ctags · строки 70–73

```
72 Возвращает DeviceRemovedDelegate
```

<a id="sym-951072"></a>

## FLauncherDeviceGroup::RemoveDevice

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 75 · function

```
void FLauncherDeviceGroup::RemoveDevice(const FString & DeviceID)
```

AST · строки 75–80

```
77 Вызывает Devices.Remove(DeviceID)
79 Вызывает DeviceRemovedDelegate.Broadcast(AsShared(), DeviceID)
```

<a id="sym-951073"></a>

## FLauncherDeviceGroup::RemoveAllDevices

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 82 · function

```
void FLauncherDeviceGroup::RemoveAllDevices()
```

AST · строки 82–91

```
84 Цикл — for (int32 i = Devices.Num() - 1; i >= 0; --i)
86   Объявляет — FString DeviceId = Devices[i];
87   Вызывает Devices.RemoveAt(i, EAllowShrinking::No)
89   Вызывает DeviceRemovedDelegate.Broadcast(AsShared(), DeviceId)
```

<a id="sym-951074"></a>

## FLauncherDeviceGroup::SetName

Source/Developer/LauncherServices/Private/Profiles/LauncherDeviceGroup.h, строка 93 · function

```
void FLauncherDeviceGroup::SetName(const FString & NewName)
```

Выполняет присваивание Name из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в Name значение NewName
```

<a id="sym-951075"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogLauncherProfile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-951076"></a>

## FLauncherProfile::CreateUATCommandInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 17 · function

```
ILauncherProfileUATCommandRef FLauncherProfile::CreateUATCommandInternal(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

AST · строки 17–21

```
19 Объявляет — ILauncherProfileUATCommandRef UATCommand = MakeShared<FLauncherProfileUATCommand>(AsShared(), InternalName, UserTypeName);
20 Возвращает UATCommand
```

<a id="sym-951077"></a>

## FLauncherProfile::CreateAutomatedTestInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 23 · function

```
ILauncherProfileAutomatedTestRef FLauncherProfile::CreateAutomatedTestInternal(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

AST · строки 23–27

```
25 Объявляет — ILauncherProfileAutomatedTestRef AutomatedTest = MakeShared<FLauncherProfileAutomatedTest>(AsShared(), InternalName, UserTypeName);
26 Возвращает AutomatedTest
```

<a id="sym-951078"></a>

## FLauncherProfile::CreateBuildCookRunInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 29 · function

```
ILauncherProfileBuildCookRunRef FLauncherProfile::CreateBuildCookRunInternal(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

AST · строки 29–34

```
31 Объявляет — ILauncherProfileBuildCookRunRef BuildCookRun = MakeShared<FLauncherProfileBuildCookRun>(LauncherProfileManager, AsShared(), InternalName, UserTypeName);
32 Возвращает BuildCookRun
```

<a id="sym-951079"></a>

## FLauncherProfile::CreateUATCommandByTypeNameInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 36 · function

```
ILauncherProfileUATCommandPtr FLauncherProfile::CreateUATCommandByTypeNameInternal(const TCHAR * TypeName,const TCHAR * InternalName)
```

AST · строки 36–55

```
38 Объявляет — const TCHAR* UserTypeName = TEXT("");
39 Если (FCString::Stricmp(TypeName, FLauncherProfileUATCommand::TypeName) == 0)
41   Возвращает CreateUATCommandInternal(InternalName, UserTypeName)
43 Иначе
43   Если (FCString::Stricmp(TypeName, FLauncherProfileAutomatedTest::TypeName) == 0)
45     Возвращает CreateAutomatedTestInternal(InternalName, UserTypeName)
47   Иначе
47     Если (FCString::Stricmp(TypeName, FLauncherProfileBuildCookRun::TypeName) == 0)
49       Возвращает CreateBuildCookRunInternal(InternalName, UserTypeName)
51     Иначе
53       Возвращает nullptr
```

<a id="sym-951080"></a>

## FLauncherProfile::LoadBuildCookRunInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 58 · function

```
ILauncherProfileBuildCookRunPtr FLauncherProfile::LoadBuildCookRunInternal(const FJsonObject & Object,int32 Version)
```

AST · строки 58–71

```
60 Объявляет — TSharedRef<FLauncherProfileBuildCookRun> BuildCookRun = MakeShared<FLauncherProfileBuildCookRun>(LauncherProfileManager, AsShared(), TEXT("OriginalBuildCookRun"));
61 Если (!BuildCookRun->Load(Object, Version))
63   Возвращает nullptr
67 Объявляет — ILauncherDeviceGroupRef DeployDeviceGroup = LauncherProfileManager->AddNewDeviceGroup();
68 Вызывает BuildCookRun->SetDeployedDeviceGroup(DeployDeviceGroup)
70 Возвращает BuildCookRun
```

<a id="sym-951081"></a>

## LexToStringLocalized

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 76 · function

```
FString LexToStringLocalized(ELauncherProfileValidationErrors::Type Value)
```

AST · строки 76–146

```
78 Операция — static_assert(ELauncherProfileValidationErrors::Count == 31, "GetLocalizedValidationErrorMessage() needs to be updated to account for modified enum values.");
79 Выбор ветви — switch (Value)
81   Ветка ELauncherProfileValidationErrors::CopyToDeviceRequiresCookByTheBook
82     Возвращает LOCTEXT("CopyToDeviceRequiresCookByTheBookError", "Deployment by copying to device requires cooking, zen streaming or a pre-staged build.").ToString()
83   Ветка ELauncherProfileValidationErrors::CustomRolesNotSupportedYet
84     Возвращает LOCTEXT("CustomRolesNotSupportedYet", "Custom launch roles are not supported yet.").ToString()
85   Ветка ELauncherProfileValidationErrors::DeployedDeviceGroupRequired
86     Возвращает LOCTEXT("DeployedDeviceGroupRequired", "A device group must be selected when deploying builds.").ToString()
87   Ветка ELauncherProfileValidationErrors::InitialCultureNotAvailable
88     Возвращает LOCTEXT("InitialCultureNotAvailable", "The Initial Culture selected for launch is not in the build.").ToString()
89   Ветка ELauncherProfileValidationErrors::InitialMapNotAvailable
90     Возвращает LOCTEXT("InitialMapNotAvailable", "The Initial Map selected for launch is not in the build.").ToString()
91   Ветка ELauncherProfileValidationErrors::MalformedLaunchCommandLine
92     Возвращает LOCTEXT("MalformedLaunchCommandLine", "The specified launch command line is not formatted correctly.").ToString()
93   Ветка ELauncherProfileValidationErrors::NoBuildConfigurationSelected
94     Возвращает LOCTEXT("NoBuildConfigurationSelectedError", "A Build Configuration must be selected.").ToString()
95   Ветка ELauncherProfileValidationErrors::NoCookedCulturesSelected
96     Возвращает LOCTEXT("NoCookedCulturesSelectedError", "At least one Culture must be selected when cooking.").ToString()
97   Ветка ELauncherProfileValidationErrors::NoLaunchRoleDeviceAssigned
98     Возвращает LOCTEXT("NoLaunchRoleDeviceAssigned", "One or more launch roles do not have a device assigned.").ToString()
99   Ветка ELauncherProfileValidationErrors::NoPlatformSelected
100     Возвращает LOCTEXT("NoCookedPlatformSelectedError", "At least one Platform must be selected.").ToString()
101   Ветка ELauncherProfileValidationErrors::NoProjectSelected
102     Возвращает LOCTEXT("NoBuildGameSelectedError", "A Project must be selected.").ToString()
103   Ветка ELauncherProfileValidationErrors::NoPackageDirectorySpecified
104     Возвращает LOCTEXT("NoPackageDirectorySpecified", "The deployment requires a package directory to be specified.").ToString()
105   Ветка ELauncherProfileValidationErrors::NoPlatformSDKInstalled
106     Возвращает LOCTEXT("NoPlatformSDKInstalled", "A required platform SDK is missing.").ToString()
107   Ветка ELauncherProfileValidationErrors::UnversionedAndIncremental
108     Возвращает LOCTEXT("UnversionedAndIncremental", "Unversioned build cannot be incremental when using LegacyIterative cook setting.").ToString()
109   Ветка ELauncherProfileValidationErrors::GeneratingPatchesCanOnlyRunFromByTheBookCookMode
110     Возвращает LOCTEXT("GeneratingPatchesCanOnlyRunFromByTheBookCookMode", "Generating patch requires cooking or zen snapshot import.").ToString()
111   Ветка ELauncherProfileValidationErrors::GeneratingMultiLevelPatchesRequiresGeneratePatch
112     Возвращает LOCTEXT("GeneratingMultiLevelPatchesRequiresGeneratePatch", "Generating multilevel patch requires generating patch.").ToString()
113   Ветка ELauncherProfileValidationErrors::StagingBaseReleasePaksWithoutABaseReleaseVersion
114     Возвращает LOCTEXT("StagingBaseReleasePaksWithoutABaseReleaseVersion", "Staging base release pak files requires a base release version to be specified").ToString()
115   Ветка ELauncherProfileValidationErrors::GeneratingChunksRequiresCookByTheBook
116     Возвращает LOCTEXT("GeneratingChunksRequiresCookByTheBook", "Generating Chunks requires cooking or zen snapshot import.").ToString()
117   Ветка ELauncherProfileValidationErrors::GeneratingChunksRequiresUnrealPak
118     Возвращает LOCTEXT("GeneratingChunksRequiresUnrealPak", "UnrealPak must be selected to Generate Chunks.").ToString()
119   Ветка ELauncherProfileValidationErrors::GeneratingHttpChunkDataRequiresGeneratingChunks
120     Возвращает LOCTEXT("GeneratingHttpChunkDataRequiresGeneratingChunks", "Generate Chunks must be selected to Generate Http Chunk Install Data.").ToString()
121   Ветка ELauncherProfileValidationErrors::GeneratingHttpChunkDataRequiresValidDirectoryAndName
122     Возвращает LOCTEXT("GeneratingHttpChunkDataRequiresValidDirectoryAndName", "Generating Http Chunk Install Data requires a valid directory and release name.").ToString()
123   Ветка ELauncherProfileValidationErrors::ShippingDoesntSupportCommandlineOptionsCantUseCookOnTheFly
124     Возвращает LOCTEXT("ShippingDoesntSupportCommandlineOptionsCantUseCookOnTheFly", "Shipping doesn't support commandline options and can't use cook on the fly").ToString()
125   Ветка ELauncherProfileValidationErrors::CookOnTheFlyDoesntSupportServer
126     Возвращает LOCTEXT("CookOnTheFlyDoesntSupportServer", "Cook on the fly doesn't support server target configurations").ToString()
127   Ветка ELauncherProfileValidationErrors::LaunchDeviceIsUnauthorized
128     Возвращает LOCTEXT("LaunchDeviceIsUnauthorized", "Device is unauthorized or locked.").ToString()
129   Ветка ELauncherProfileValidationErrors::NoArchiveDirectorySpecified
130     Возвращает LOCTEXT("NoArchiveDirectorySpecifiedError", "The archive step requires a valid directory.").ToString()
131   Ветка ELauncherProfileValidationErrors::IoStoreRequiresPakFiles
132     Возвращает LOCTEXT("IoStoreRequiresPakFilesError", "UnrealPak must be selected when using I/O store container file(s)").ToString()
133   Ветка ELauncherProfileValidationErrors::BuildTargetCookVariantMismatch
134     Возвращает LOCTEXT("BuildTargetCookVariantMismatch", "Build Target and Platform Variant mismatch.").ToString()
135   Ветка ELauncherProfileValidationErrors::BuildTargetIsRequired
136     Возвращает LOCTEXT("BuildTargetIsRequired", "This profile requires an explicit Build Target set.").ToString()
137   Ветка ELauncherProfileValidationErrors::FallbackBuildTargetIsRequired
138     Возвращает LOCTEXT("FallbackBuildTargetIsRequired", "An explicit Default Build Target is required for the selected Variant.").ToString()
139   Ветка ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch
140     Возвращает LOCTEXT("ZenPakStreamingRequiresDeployAndLaunch", "Zen Pak Streaming requires deployment to a device and launching.").ToString()
141   Ветка ELauncherProfileValidationErrors::AutomatedTestRequiredBuildCookRun
142     Возвращает LOCTEXT("AutomatedTestRequiredBuildCookRun", "Automated Tests currently require at least one active BuildCookRun.").ToString()
143   Ветка default
144     Возвращает TEXT("Unknown")
145 Операция — ;
```

<a id="sym-951082"></a>

## FLauncherProfile::QueryZenSnapshotsForProject

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 151 · function

```
void FLauncherProfile::QueryZenSnapshotsForProject()
```

AST · строки 151–187

```
153 Объявляет — FString BuildType = TEXT("oplog");
154 Объявляет — FString Branch = FEngineVersion::Current().GetBranch();
155 Записывает в Branch значение Branch.Replace(TEXT("//"), TEXT("")).Replace(TEXT("/"), TEXT("-")).ToLower()
157 Объявляет — TSharedPtr<UE::Zen::Build::FBuildListRetriever> BuildRetriever = FLauncherProfile::GetBuildListRetriever();
158 Вызывает BuildRetriever->QueryBuilds(GetProjectName(), BuildType, Branch, [this](const TMap<FString, TArray<int32>>& PerPlatformBuilds) mutable { check(IsInGameThread()); FPlatformToBuildsMap& PlatformConfigToBuildMap = PerProjectBuilds.FindOrAdd(GetProjectName().ToLower()); PlatformConfigToBuildMap.Reset(); for (auto& Pair : PerPlatformBuilds) { // Find the closest changelist that is before the synced changelist int32 ClosestBuild = -1; const int32 ChangeListToMatch = FEngineVersion::Current().GetChangelist(); for (int32 Build : Pair.Value) { if (Build <= ChangeListToMatch) { ClosestBuild = Build; } else { break; } } PlatformConfigToBuildMap.Add(Pair.Key.ToLower(), ClosestBuild); } } )
```

<a id="sym-951083"></a>

## FLauncherProfile::QueryZenSnapshotsForProject::__anon5a8e32b00102

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 160 · function

```
FLauncherProfile::QueryZenSnapshotsForProject::__anon5a8e32b00102(const TMap<FString, TArray<int32>>& PerPlatformBuilds)
```

Лямбда AST · строки 160–185

```
159 Захват лямбды — [this]
161 Вызывает check(IsInGameThread())
163 Объявляет — FPlatformToBuildsMap& PlatformConfigToBuildMap = PerProjectBuilds.FindOrAdd(GetProjectName().ToLower());
164 Вызывает PlatformConfigToBuildMap.Reset()
166 Перебор — for (auto& Pair : PerPlatformBuilds)
169   Объявляет — int32 ClosestBuild = -1;
170   Объявляет — const int32 ChangeListToMatch = FEngineVersion::Current().GetChangelist();
171   Перебор — for (int32 Build : Pair.Value)
173     Если (Build <= ChangeListToMatch)
175       Записывает в ClosestBuild значение Build
177     Иначе
179       Выходит из ближайшего цикла или switch — break;
183   Вызывает PlatformConfigToBuildMap.Add(Pair.Key.ToLower(), ClosestBuild)
```

<a id="sym-951084"></a>

## FLauncherProfile::GetZenSnapshot

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 189 · function

```
int32 FLauncherProfile::GetZenSnapshot()
```

AST · строки 189–220

```
191 Объявляет — FString ProjectName = GetProjectName().ToLower();
192 Если (PerProjectBuilds.Contains(ProjectName))
194   Объявляет — TArray<FString> Platforms;
195   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : GetBuildCookRunCommands())
197     Объявляет — TArray<FString> ThisPlatforms = BuildCookRun->GetCookedPlatforms();
198     Перебор — for (const FString& Platform : ThisPlatforms)
200       Вызывает Platforms.AddUnique(Platform)
204   Перебор — for (const FString& Platform : Platforms)
206     Объявляет — FString LowerPlatform = Platform.ToLower();
207     Объявляет — FPlatformToBuildsMap& Builds = PerProjectBuilds[ProjectName];
208     Если (Builds.Contains(LowerPlatform))
210       Возвращает Builds[LowerPlatform]
214 Иначе
216   Вызывает QueryZenSnapshotsForProject()
219 Возвращает 0
```

<a id="sym-951085"></a>

## FLauncherProfile::GetBuildListRetriever

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 222 · function

```
TSharedPtr<UE::Zen::Build::FBuildListRetriever> FLauncherProfile::GetBuildListRetriever()
```

AST · строки 222–230

```
224 Если (!BuildListRetriever)
226   Записывает в BuildListRetriever значение MakeShared<UE::Zen::Build::FBuildListRetriever>()
227   Вызывает BuildListRetriever->ConnectToBuildService()
229 Возвращает BuildListRetriever
```

<a id="sym-951086"></a>

## FLauncherProfile::Serialize

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.cpp, строка 235 · function

```
bool FLauncherProfile::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 235–552

```
238 Объявляет — TSharedPtr<FLauncherProfileBuildCookRun> PrivateInner = StaticCastSharedPtr<FLauncherProfileBuildCookRun>(FirstBuildCookRun);
239 Если (!PrivateInner.IsValid())
241   Возвращает false
244 Объявляет — int32 Version = LAUNCHERSERVICES_FINAL;
246 Операция — Archive << Version
248 Если (Version < LAUNCHERSERVICES_MINPROFILEVERSION)
250   Возвращает false
253 Если (Version > LAUNCHERSERVICES_FINAL)
255   Возвращает false
258 Если (Archive.IsSaving())
260   Если (PrivateInner->DeployedDeviceGroup.IsValid())
262     Записывает в PrivateInner->DeployedDeviceGroupId значение PrivateInner->DeployedDeviceGroup->GetId()
264   Иначе
266     Записывает в PrivateInner->DeployedDeviceGroupId значение FGuid()
271 Объявляет — bool BuildGame = false;
272 Операция — Archive << Id << Name << Description << PrivateInner->BuildConfiguration << ProjectSpecified << ShareableProjectPath << PrivateInner->CookConfiguration << PrivateInner->CookIncremental << PrivateInner->CookOptions << PrivateInner->CookMode << PrivateInner->CookUnversioned << PrivateInner->CookedCultures << PrivateInner->CookedMaps << PrivateInner->CookedPlatforms << PrivateInner->DeployStreamingServer << PrivateInner->DeployWithUnrealPak << PrivateInner->DeployedDeviceGroupId << PrivateInner->DeploymentMode << PrivateInner->HideFileServerWindow << PrivateInner->LaunchMode << PrivateInner->PackagingMode << PrivateInner->PackageDir << BuildGame << PrivateInner->ForceClose << PrivateInner->Timeout
298 Если (Version >= LAUNCHERSERVICES_SHAREABLEPROJECTPATHS)
300   Записывает в FullProjectPath значение FPaths::ConvertRelativePathToFull(FPaths::RootDir(), ShareableProjectPath)
303 Объявляет — FString DeployPlatformString = PrivateInner->DefaultDeployPlatform.ToString();
304 Если (Version >= LAUNCHERSERVICES_FIXCOMPRESSIONSERIALIZE)
306   Операция — Archive << PrivateInner->Compressed
308 Если ( Version>= LAUNCHERSERVICES_ADDEDENCRYPTINIFILES)
310   Операция — Archive << PrivateInner->EncryptIniFiles
311   Операция — Archive << PrivateInner->ForDistribution
313 Если (Version >= LAUNCHERSERVICES_ADDEDDEFAULTDEPLOYPLATFORM)
315   Операция — Archive << DeployPlatformString
317 Если (Version >= LAUNCHERSERVICES_ADDEDNUMCOOKERSTOSPAWN && Version < LAUNCHERSERVICES_REMOVEDNUMCOOKERSTOSPAWN)
319   Объявляет — int32 OldNumCookersToSpawn;
320   Операция — Archive << OldNumCookersToSpawn
322 Если (Version >= LAUNCHERSERVICES_ADDEDSKIPCOOKINGEDITORCONTENT)
324   Операция — Archive << PrivateInner->bSkipCookingEditorContent
326 Если (Version >= LAUNCHERSERVICES_ADDEDINCREMENTALDEPLOYVERSION)
328   Операция — Archive << PrivateInner->DeployIncremental
330 Если ( Version >= LAUNCHERSERVICES_REMOVEDPATCHSOURCECONTENTPATH )
332   Операция — Archive << PrivateInner->GeneratePatch
334 Если ( Version >= LAUNCHERSERVICES_ADDEDMULTILEVELPATCHING )
336   Операция — Archive << PrivateInner->AddPatchLevel
337   Операция — Archive << StageBaseReleasePaks
339 Иначе
339   Если ( Version >= LAUNCHERSERVICES_ADDEDPATCHSOURCECONTENTPATH)
341     Объявляет — FString Temp;
342     Операция — Archive << Temp
343     Операция — Archive << PrivateInner->GeneratePatch
345 Если (Version >= LAUNCHERSERVICES_ADDEDDLCINCLUDEENGINECONTENT)
347   Операция — Archive << PrivateInner->DLCIncludeEngineContent
350 Если ( Version >= LAUNCHERSERVICES_ADDEDRELEASEVERSION )
352   Операция — Archive << PrivateInner->CreateReleaseVersion
353   Операция — Archive << PrivateInner->CreateReleaseVersionName
354   Операция — Archive << PrivateInner->BasedOnReleaseVersionName
356   Операция — Archive << PrivateInner->CreateDLC
357   Операция — Archive << PrivateInner->DLCName
359 Если (Version >= LAUNCHERSERVICES_ADDEDGENERATECHUNKS)
361   Операция — Archive << PrivateInner->bGenerateChunks
362   Операция — Archive << PrivateInner->bGenerateHttpChunkData
363   Операция — Archive << PrivateInner->HttpChunkDataDirectory
364   Операция — Archive << PrivateInner->HttpChunkDataReleaseName
366 Если (Version >= LAUNCHERSERVICES_ADDARCHIVE)
368   Операция — Archive << PrivateInner->bArchive
369   Операция — Archive << PrivateInner->ArchiveDir
371 Если (Version >= LAUNCHERSERVICES_ADDEDADDITIONALCOMMANDLINE)
373   Операция — Archive << PrivateInner->AdditionalCommandLineParameters
375 Если (Version >= LAUNCHERSERVICES_ADDEDINCLUDEPREREQUISITES)
377   Операция — Archive << PrivateInner->IncludePrerequisites
380 Если (Version >= LAUNCHERSERVICES_ADDEDBUILDMODE)
382   Операция — Archive << PrivateInner->BuildMode
384 Иначе
384   Если (Archive.IsLoading())
386     Записывает в PrivateInner->BuildMode значение BuildGame ? ELauncherProfileBuildModes::Build : ELauncherProfileBuildModes::DoNotBuild
389 Если (Version >= LAUNCHERSERVICES_ADDEDUSEIOSTORE)
391   Операция — Archive << PrivateInner->bUseIoStore
394 Если (Version >= LAUNCHERSERVICES_ADDEDMAKEBINARYCONFIG)
396   Операция — Archive << PrivateInner->bMakeBinaryConfig
399 Если (Version >= LAUNCHERSERVICES_ADDEDREFERENCECONTAINERS)
401   Операция — Archive << PrivateInner->ReferenceContainerGlobalFileName
402   Операция — Archive << PrivateInner->ReferenceContainerCryptoKeysFileName
404 Если (Version >= LAUNCHERSERVICES_ADDEDORIGINALRELEASEVERSION)
406   Операция — Archive << PrivateInner->OriginalReleaseVersionName
409 Объявляет — FString BuildTargetName;
410 Если (Version >= LAUNCHERSERVICES_ADDBUILDTARGETNAME)
412   Операция — Archive << PrivateInner->BuildTargetSpecified
413   Операция — Archive << BuildTargetName
416 Если (Version >= LAUNCHERSERVICES_ADDEDRETAINSTAGEDDIRECTORY && Version < LAUNCHERSERVICES_REMOVEDRETAINSTAGEDDIRECTORY)
418   Объявляет — bool bRetainStagedDirectory = false;
419   Операция — Archive << bRetainStagedDirectory
422 Если (Version >= LAUNCHERSERVICES_ADDZENOPTIONS)
424   Операция — Archive << PrivateInner->bUseZenStore
425   Операция — Archive << PrivateInner->bImportingZenSnapshot
426   Операция — Archive << PrivateInner->bUseZenPakStreaming
427   Операция — Archive << PrivateInner->ZenPakStreamingPath
430 Если (Version >= LAUNCHERSERVICES_ADDBUILDARCHITECTURE)
432   Операция — Archive << PrivateInner->ClientArchitectures
433   Операция — Archive << PrivateInner->ServerArchitectures
434   Операция — Archive << PrivateInner->EditorArchitectures
437 Если (Version >= LAUNCHERSERVICES_ADDCUSTOMPROPERTIES)
439   Операция — Archive << CustomStringProperties
440   Операция — Archive << CustomBoolProperties
443 Если (Version >= LAUNCHERSERVICES_INCREMENTALCOOKMODE && Version < LAUNCHERSERVICES_REMOVEDINCREMENTALCOOKMODE)
445   Объявляет — TEnumAsByte<ELauncherProfileIncrementalCookMode::Type> IncrementalCookMode = (PrivateInner->CookIncremental ? ELauncherProfileIncrementalCookMode::ModifiedOnly : ELauncherProfileIncrementalCookMode::None);
446   Операция — Archive << IncrementalCookMode
449 Если (Version >= LAUNCHERSERVICES_AUTOMATEDTESTS)
451   Объявляет — TArray<TSharedPtr<ILauncherProfileAutomatedTest>> AutomatedTests;
452   Если (Archive.IsSaving())
454     Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
456       Объявляет — ILauncherProfileAutomatedTestPtr AutomatedTest = UATCommand->AsAutomatedTest();
457       Если (AutomatedTest)
459         Вызывает AutomatedTests.Add(AutomatedTest)
465   Объявляет — int NumAutomatedTests = AutomatedTests.Num();
466   Операция — Archive << NumAutomatedTests
467   Цикл — for( int32 TestIndex = 0; TestIndex < NumAutomatedTests; TestIndex++)
469     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Archive.IsLoading())
472     Объявляет — ILauncherProfileAutomatedTestRef AutomatedTest = CreateAutomatedTestInternal(TEXT(""), TEXT(""));
473     Вызывает AutomatedTest->Serialize(Archive)
474     Вызывает AutomatedTests.Add(AutomatedTest)
476     Операция — else { AutomatedTests[TestIndex]->Serialize(Archive)
481 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Archive.IsLoading())
485 Перебор — for (TSharedPtr<ILauncherProfileAutomatedTest> AutomatedTest : AutomatedTests)
487   Вызывает UATCommands.Add(AutomatedTest.ToSharedRef())
491 Операция — Archive << AutomatedTestBuildPath
492 Операция — Archive << bWantAutomatedTestBuild
```

<a id="sym-951087"></a>

## FLauncherSimpleProfile::FLauncherSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 45 · function

```
FLauncherSimpleProfile::FLauncherSimpleProfile(const FString & InDeviceName)
```

AST · строки 45–49

```
46 Инициализирует — : DeviceName(InDeviceName)
48 Вызывает SetDefaults()
```

<a id="sym-951088"></a>

## FLauncherSimpleProfile::GetDeviceName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 53 · function

```
const FString & FLauncherSimpleProfile::GetDeviceName() const
```

Границы Ctags · строки 53–56

```
55 Возвращает DeviceName
```

<a id="sym-951089"></a>

## FLauncherSimpleProfile::GetDeviceVariant

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 58 · function

```
FName FLauncherSimpleProfile::GetDeviceVariant() const
```

AST · строки 58–61

```
60 Возвращает Variant
```

<a id="sym-951090"></a>

## FLauncherSimpleProfile::GetBuildConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 63 · function

```
EBuildConfiguration FLauncherSimpleProfile::GetBuildConfiguration() const
```

AST · строки 63–66

```
65 Возвращает BuildConfiguration
```

<a id="sym-951091"></a>

## FLauncherSimpleProfile::GetCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 68 · function

```
ELauncherProfileCookModes::Type FLauncherSimpleProfile::GetCookMode() const
```

AST · строки 68–71

```
70 Возвращает CookMode
```

<a id="sym-951092"></a>

## FLauncherSimpleProfile::SetDeviceName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 73 · function

```
void FLauncherSimpleProfile::SetDeviceName(const FString & InDeviceName)
```

AST · строки 73–79

```
75 Если (DeviceName != InDeviceName)
77   Записывает в DeviceName значение InDeviceName
```

<a id="sym-951093"></a>

## FLauncherSimpleProfile::SetDeviceVariant

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 81 · function

```
void FLauncherSimpleProfile::SetDeviceVariant(FName InVariant)
```

Выполняет присваивание Variant из InVariant. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Variant значение InVariant
```

<a id="sym-951094"></a>

## FLauncherSimpleProfile::SetBuildConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 86 · function

```
void FLauncherSimpleProfile::SetBuildConfiguration(EBuildConfiguration InConfiguration)
```

Выполняет присваивание BuildConfiguration из InConfiguration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в BuildConfiguration значение InConfiguration
```

<a id="sym-951095"></a>

## FLauncherSimpleProfile::SetCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 91 · function

```
void FLauncherSimpleProfile::SetCookMode(ELauncherProfileCookModes::Type InMode)
```

Выполняет присваивание CookMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в CookMode значение InMode
```

<a id="sym-951096"></a>

## FLauncherSimpleProfile::Serialize

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 97 · function

```
bool FLauncherSimpleProfile::Serialize(FArchive & Archive)
```

AST · строки 97–115

```
99 Объявляет — int32 Version = LAUNCHERSERVICES_SIMPLEPROFILEVERSION;
101 Операция — Archive << Version
103 Если (Version != LAUNCHERSERVICES_SIMPLEPROFILEVERSION)
105   Возвращает false
109 Операция — Archive << DeviceName << Variant << BuildConfiguration << CookMode
114 Возвращает true
```

<a id="sym-951097"></a>

## FLauncherSimpleProfile::Save

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 117 · function

```
void FLauncherSimpleProfile::Save(TJsonWriter<> & Writer)
```

AST · строки 117–128

```
119 Объявляет — int32 Version = LAUNCHERSERVICES_SIMPLEFILEFORMATCHANGE;
121 Вызывает Writer.WriteObjectStart()
122 Вызывает Writer.WriteValue(TEXT("Version"), Version)
123 Вызывает Writer.WriteValue(TEXT("DeviceName"), DeviceName)
124 Вызывает Writer.WriteValue(TEXT("Variant"), Variant.ToString())
125 Вызывает Writer.WriteValue(TEXT("BuildConfiguration"), (int32)BuildConfiguration)
126 Вызывает Writer.WriteValue(TEXT("CookMode"), CookMode)
127 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-951098"></a>

## FLauncherSimpleProfile::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 130 · function

```
bool FLauncherSimpleProfile::Load(const FJsonObject & Object)
```

AST · строки 130–144

```
132 Объявляет — int32 Version = (int32)Object.GetNumberField(TEXT("Version"));
133 Если (Version < LAUNCHERSERVICES_SIMPLEFILEFORMATCHANGE)
135   Возвращает false
138 Записывает в DeviceName значение Object.GetStringField(TEXT("DeviceName"))
139 Записывает в Variant значение *(Object.GetStringField(TEXT("Variant")))
140 Записывает в BuildConfiguration значение (EBuildConfiguration)((int32)Object.GetNumberField(TEXT("BuildConfiguration")))
141 Записывает в CookMode значение (TEnumAsByte<ELauncherProfileCookModes::Type>)((int32)Object.GetNumberField(TEXT("CookMode")))
143 Возвращает true
```

<a id="sym-951099"></a>

## FLauncherSimpleProfile::SetDefaults

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 146 · function

```
void FLauncherSimpleProfile::SetDefaults()
```

AST · строки 146–156

```
149 Записывает в Variant значение NAME_None
153 Записывает в BuildConfiguration значение EBuildConfiguration::Development
155 Записывает в CookMode значение ELauncherProfileCookModes::OnTheFly
```

<a id="sym-951100"></a>

## FLauncherProfile::GetProfileFolder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 188 · function

```
FString FLauncherProfile::GetProfileFolder(bool bNotForLicensees)
```

AST · строки 188–195

```
190 Если (bNotForLicensees)
192   Возвращает FPaths::EngineDir() / TEXT("Restricted/NotForLicensees/Programs/UnrealFrontend/Profiles")
194 Возвращает FPaths::EngineDir() / TEXT("Programs/UnrealFrontend/Profiles")
```

<a id="sym-951101"></a>

## FLauncherProfile::FLauncherProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 200 · function

```
FLauncherProfile::FLauncherProfile(ILauncherProfileManagerRef ProfileManager)
```

AST · строки 200–204

```
201 Инициализирует — : LauncherProfileManager(ProfileManager)
203 Вызывает ProjectChangedDelegate.AddRaw(this, &FLauncherProfile::OnSelectedProjectChanged)
```

<a id="sym-951102"></a>

## FLauncherProfile::FLauncherProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 211 · function

```
FLauncherProfile::FLauncherProfile(ILauncherProfileManagerRef ProfileManager,FGuid InId,const FString & InProfileName)
```

AST · строки 211–217

```
212 Инициализирует — : LauncherProfileManager(ProfileManager) , Id(InId) , Name(InProfileName)
216 Вызывает ProjectChangedDelegate.AddRaw(this, &FLauncherProfile::OnSelectedProjectChanged)
```

<a id="sym-951103"></a>

## FLauncherProfile::~FLauncherProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 222 · function

```
FLauncherProfile::~FLauncherProfile()
```

AST · строки 222–224

```
223 Пустое тело функции.
```

<a id="sym-951104"></a>

## FLauncherProfile::FValidationData::Reset

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 229 · function

```
void FLauncherProfile::FValidationData::Reset()
```

AST · строки 229–235

```
231 Вызывает Errors.Reset()
232 Вызывает CustomErrors.Reset()
233 Вызывает CustomWarnings.Reset()
234 Вызывает InvalidPlatform.Reset()
```

<a id="sym-951105"></a>

## FLauncherProfile::AddCookedCulture

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 250 · function

```
void FLauncherProfile::AddCookedCulture(const FString & CultureName)
```

AST · строки 250–254

```
252 Вызывает check(FirstBuildCookRun.IsValid())
253 Вызывает FirstBuildCookRun->AddCookedCulture(CultureName)
```

<a id="sym-951106"></a>

## FLauncherProfile::AddCookedMap

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 256 · function

```
void FLauncherProfile::AddCookedMap(const FString & MapName)
```

AST · строки 256–260

```
258 Вызывает check(FirstBuildCookRun.IsValid())
259 Вызывает FirstBuildCookRun->AddCookedMap(MapName)
```

<a id="sym-951107"></a>

## FLauncherProfile::AddCookedPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 262 · function

```
void FLauncherProfile::AddCookedPlatform(const FString & PlatformName)
```

AST · строки 262–268

```
264 Вызывает check(FirstBuildCookRun.IsValid())
265 Вызывает FirstBuildCookRun->AddCookedPlatform(PlatformName)
266 Вызывает RefreshValidBuildTargets()
267 Вызывает Validate()
```

<a id="sym-951108"></a>

## FLauncherProfile::SetDefaultDeployPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 270 · function

```
void FLauncherProfile::SetDefaultDeployPlatform(const FName PlatformName)
```

AST · строки 270–274

```
272 Вызывает check(FirstBuildCookRun.IsValid())
273 Вызывает FirstBuildCookRun->SetDefaultDeployPlatform(PlatformName)
```

<a id="sym-951109"></a>

## FLauncherProfile::ClearCookedCultures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 276 · function

```
void FLauncherProfile::ClearCookedCultures()
```

AST · строки 276–280

```
278 Вызывает check(FirstBuildCookRun.IsValid())
279 Вызывает FirstBuildCookRun->ClearCookedCultures()
```

<a id="sym-951110"></a>

## FLauncherProfile::ClearCookedMaps

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 282 · function

```
void FLauncherProfile::ClearCookedMaps()
```

AST · строки 282–286

```
284 Вызывает check(FirstBuildCookRun.IsValid())
285 Вызывает FirstBuildCookRun->ClearCookedMaps()
```

<a id="sym-951111"></a>

## FLauncherProfile::ClearCookedPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 288 · function

```
void FLauncherProfile::ClearCookedPlatforms()
```

AST · строки 288–294

```
290 Вызывает check(FirstBuildCookRun.IsValid())
291 Вызывает FirstBuildCookRun->ClearCookedPlatforms()
292 Вызывает RefreshValidBuildTargets()
293 Вызывает Validate()
```

<a id="sym-951112"></a>

## FLauncherProfile::CreateLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 296 · function

```
ILauncherProfileLaunchRolePtr FLauncherProfile::CreateLaunchRole()
```

AST · строки 296–300

```
298 Вызывает check(FirstBuildCookRun.IsValid())
299 Возвращает FirstBuildCookRun->CreateLaunchRole()
```

<a id="sym-951113"></a>

## FLauncherProfile::GetBuildConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 302 · function

```
EBuildConfiguration FLauncherProfile::GetBuildConfiguration() const
```

AST · строки 302–306

```
304 Вызывает check(FirstBuildCookRun.IsValid())
305 Возвращает FirstBuildCookRun->GetBuildConfiguration()
305 Операция — ;
```

<a id="sym-951114"></a>

## FLauncherProfile::HasBuildTargetSpecified

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 308 · function

```
bool FLauncherProfile::HasBuildTargetSpecified() const
```

AST · строки 308–312

```
310 Вызывает check(FirstBuildCookRun.IsValid())
311 Возвращает FirstBuildCookRun->HasBuildTargetSpecified()
```

<a id="sym-951115"></a>

## FLauncherProfile::GetBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 314 · function

```
FString FLauncherProfile::GetBuildTarget() const
```

AST · строки 314–328

```
316 Если (HasBuildTargetSpecified())
318   Вызывает check(FirstBuildCookRun.IsValid())
319   Объявляет — TArray<FString> BuildTargets = FirstBuildCookRun->GetBuildTargets();
320   Вызывает UE_CLOGF(BuildTargets.Num() > 0, LogTemp, Warning, "GetBuildTargets is only returning the first build target - legacy project launcher?")
322   Возвращает (BuildTargets.Num() > 0) ? BuildTargets[0] : FString()
324 Иначе
326   Возвращает LauncherProfileManager->GetBuildTarget()
```

<a id="sym-951116"></a>

## FLauncherProfile::GetCookConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 330 · function

```
EBuildConfiguration FLauncherProfile::GetCookConfiguration() const
```

AST · строки 330–334

```
332 Вызывает check(FirstBuildCookRun.IsValid())
333 Возвращает FirstBuildCookRun->GetCookConfiguration()
```

<a id="sym-951117"></a>

## FLauncherProfile::GetCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 336 · function

```
ELauncherProfileCookModes::Type FLauncherProfile::GetCookMode() const
```

AST · строки 336–340

```
338 Вызывает check(FirstBuildCookRun.IsValid())
339 Возвращает FirstBuildCookRun->GetCookMode()
```

<a id="sym-951118"></a>

## FLauncherProfile::GetCookOptions

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 342 · function

```
const FString & FLauncherProfile::GetCookOptions() const
```

Границы Ctags · строки 342–346

```
344 Вызывает check(FirstBuildCookRun.IsValid())
345 Возвращает FirstBuildCookRun->GetCookOptions()
```

<a id="sym-951119"></a>

## FLauncherProfile::GetCookedCultures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 348 · function

```
const TArray<FString> & FLauncherProfile::GetCookedCultures() const
```

Границы Ctags · строки 348–352

```
350 Вызывает check(FirstBuildCookRun.IsValid())
351 Возвращает FirstBuildCookRun->GetCookedCultures()
```

<a id="sym-951120"></a>

## FLauncherProfile::GetSkipCookingEditorContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 354 · function

```
const bool FLauncherProfile::GetSkipCookingEditorContent() const
```

AST · строки 354–358

```
356 Вызывает check(FirstBuildCookRun.IsValid())
357 Возвращает FirstBuildCookRun->GetSkipCookingEditorContent()
```

<a id="sym-951121"></a>

## FLauncherProfile::GetCookedMaps

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 360 · function

```
const TArray<FString> & FLauncherProfile::GetCookedMaps() const
```

Границы Ctags · строки 360–364

```
362 Вызывает check(FirstBuildCookRun.IsValid())
363 Возвращает FirstBuildCookRun->GetCookedMaps()
```

<a id="sym-951122"></a>

## FLauncherProfile::GetCookedPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 366 · function

```
const TArray<FString> & FLauncherProfile::GetCookedPlatforms() const
```

Границы Ctags · строки 366–370

```
368 Вызывает check(FirstBuildCookRun.IsValid())
369 Возвращает FirstBuildCookRun->GetCookedPlatforms()
```

<a id="sym-951123"></a>

## FLauncherProfile::GetDefaultLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 372 · function

```
const ILauncherProfileLaunchRoleRef & FLauncherProfile::GetDefaultLaunchRole() const
```

Границы Ctags · строки 372–376

```
374 Вызывает check(FirstBuildCookRun.IsValid())
375 Возвращает FirstBuildCookRun->GetDefaultLaunchRole()
```

<a id="sym-951124"></a>

## FLauncherProfile::GetDeployedDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 378 · function

```
ILauncherDeviceGroupPtr FLauncherProfile::GetDeployedDeviceGroup()
```

AST · строки 378–382

```
380 Вызывает check(FirstBuildCookRun.IsValid())
381 Возвращает FirstBuildCookRun->GetDeployedDeviceGroup()
```

<a id="sym-951125"></a>

## FLauncherProfile::GetDefaultDeployPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 384 · function

```
const FName FLauncherProfile::GetDefaultDeployPlatform() const
```

AST · строки 384–388

```
386 Вызывает check(FirstBuildCookRun.IsValid())
387 Возвращает FirstBuildCookRun->GetDefaultDeployPlatform()
```

<a id="sym-951126"></a>

## FLauncherProfile::IsGeneratingPatch

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 390 · function

```
bool FLauncherProfile::IsGeneratingPatch() const
```

AST · строки 390–394

```
392 Вызывает check(FirstBuildCookRun.IsValid())
393 Возвращает FirstBuildCookRun->IsGeneratingPatch()
```

<a id="sym-951127"></a>

## FLauncherProfile::ShouldAddPatchLevel

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 396 · function

```
bool FLauncherProfile::ShouldAddPatchLevel() const
```

AST · строки 396–400

```
398 Вызывает check(FirstBuildCookRun.IsValid())
399 Возвращает FirstBuildCookRun->ShouldAddPatchLevel()
```

<a id="sym-951128"></a>

## FLauncherProfile::ShouldStageBaseReleasePaks

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 402 · function

```
bool FLauncherProfile::ShouldStageBaseReleasePaks() const
```

AST · строки 402–405

```
404 Возвращает StageBaseReleasePaks
```

<a id="sym-951129"></a>

## FLauncherProfile::IsCreatingDLC

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 407 · function

```
bool FLauncherProfile::IsCreatingDLC() const
```

AST · строки 407–411

```
409 Вызывает check(FirstBuildCookRun.IsValid())
410 Возвращает FirstBuildCookRun->IsCreatingDLC()
```

<a id="sym-951130"></a>

## FLauncherProfile::SetCreateDLC

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 412 · function

```
void FLauncherProfile::SetCreateDLC(bool InBuildDLC)
```

AST · строки 412–416

```
414 Вызывает check(FirstBuildCookRun.IsValid())
415 Вызывает FirstBuildCookRun->SetCreateDLC(InBuildDLC)
```

<a id="sym-951131"></a>

## FLauncherProfile::GetDLCName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 418 · function

```
FString FLauncherProfile::GetDLCName() const
```

AST · строки 418–422

```
420 Вызывает check(FirstBuildCookRun.IsValid())
421 Возвращает FirstBuildCookRun->GetDLCName()
```

<a id="sym-951132"></a>

## FLauncherProfile::SetDLCName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 423 · function

```
void FLauncherProfile::SetDLCName(const FString & InDLCName)
```

AST · строки 423–427

```
425 Вызывает check(FirstBuildCookRun.IsValid())
426 Вызывает FirstBuildCookRun->SetDLCName(InDLCName)
```

<a id="sym-951133"></a>

## FLauncherProfile::IsDLCIncludingEngineContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 429 · function

```
bool FLauncherProfile::IsDLCIncludingEngineContent() const
```

AST · строки 429–433

```
431 Вызывает check(FirstBuildCookRun.IsValid())
432 Возвращает FirstBuildCookRun->IsDLCIncludingEngineContent()
```

<a id="sym-951134"></a>

## FLauncherProfile::SetDLCIncludeEngineContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 434 · function

```
void FLauncherProfile::SetDLCIncludeEngineContent(bool InDLCIncludeEngineContent)
```

AST · строки 434–438

```
436 Вызывает check(FirstBuildCookRun.IsValid())
437 Вызывает FirstBuildCookRun->SetDLCIncludeEngineContent(InDLCIncludeEngineContent)
```

<a id="sym-951135"></a>

## FLauncherProfile::IsCreatingReleaseVersion

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 442 · function

```
bool FLauncherProfile::IsCreatingReleaseVersion() const
```

AST · строки 442–446

```
444 Вызывает check(FirstBuildCookRun.IsValid())
445 Возвращает FirstBuildCookRun->IsCreatingReleaseVersion()
```

<a id="sym-951136"></a>

## FLauncherProfile::SetCreateReleaseVersion

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 448 · function

```
void FLauncherProfile::SetCreateReleaseVersion(bool InCreateReleaseVersion)
```

AST · строки 448–452

```
450 Вызывает check(FirstBuildCookRun.IsValid())
451 Вызывает FirstBuildCookRun->SetCreateReleaseVersion(InCreateReleaseVersion)
```

<a id="sym-951137"></a>

## FLauncherProfile::GetCreateReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 454 · function

```
FString FLauncherProfile::GetCreateReleaseVersionName() const
```

AST · строки 454–458

```
456 Вызывает check(FirstBuildCookRun.IsValid())
457 Возвращает FirstBuildCookRun->GetCreateReleaseVersionName()
```

<a id="sym-951138"></a>

## FLauncherProfile::SetCreateReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 460 · function

```
void FLauncherProfile::SetCreateReleaseVersionName(const FString & InCreateReleaseVersionName)
```

AST · строки 460–464

```
462 Вызывает check(FirstBuildCookRun.IsValid())
463 Вызывает FirstBuildCookRun->SetCreateReleaseVersionName(InCreateReleaseVersionName)
```

<a id="sym-951139"></a>

## FLauncherProfile::GetBasedOnReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 467 · function

```
FString FLauncherProfile::GetBasedOnReleaseVersionName() const
```

AST · строки 467–471

```
469 Вызывает check(FirstBuildCookRun.IsValid())
470 Возвращает FirstBuildCookRun->GetBasedOnReleaseVersionName()
```

<a id="sym-951140"></a>

## FLauncherProfile::SetBasedOnReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 473 · function

```
void FLauncherProfile::SetBasedOnReleaseVersionName(const FString & InBasedOnReleaseVersionName)
```

AST · строки 473–477

```
475 Вызывает check(FirstBuildCookRun.IsValid())
476 Вызывает FirstBuildCookRun->SetBasedOnReleaseVersionName(InBasedOnReleaseVersionName)
```

<a id="sym-951141"></a>

## FLauncherProfile::GetOriginalReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 479 · function

```
FString FLauncherProfile::GetOriginalReleaseVersionName() const
```

AST · строки 479–483

```
481 Вызывает check(FirstBuildCookRun.IsValid())
482 Возвращает FirstBuildCookRun->GetOriginalReleaseVersionName()
```

<a id="sym-951142"></a>

## FLauncherProfile::SetOriginalReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 485 · function

```
void FLauncherProfile::SetOriginalReleaseVersionName(const FString & InOriginalReleaseVersionName)
```

AST · строки 485–489

```
487 Вызывает check(FirstBuildCookRun.IsValid())
488 Вызывает FirstBuildCookRun->SetOriginalReleaseVersionName(InOriginalReleaseVersionName)
```

<a id="sym-951143"></a>

## FLauncherProfile::GetReferenceContainerGlobalFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 491 · function

```
FString FLauncherProfile::GetReferenceContainerGlobalFileName() const
```

AST · строки 491–495

```
493 Вызывает check(FirstBuildCookRun.IsValid())
494 Возвращает FirstBuildCookRun->GetReferenceContainerGlobalFileName()
```

<a id="sym-951144"></a>

## FLauncherProfile::SetReferenceContainerGlobalFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 496 · function

```
void FLauncherProfile::SetReferenceContainerGlobalFileName(const FString & InReferenceContainerGlobalFileName)
```

AST · строки 496–500

```
498 Вызывает check(FirstBuildCookRun.IsValid())
499 Вызывает FirstBuildCookRun->SetReferenceContainerGlobalFileName(InReferenceContainerGlobalFileName)
```

<a id="sym-951145"></a>

## FLauncherProfile::GetReferenceContainerCryptoKeysFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 501 · function

```
FString FLauncherProfile::GetReferenceContainerCryptoKeysFileName() const
```

AST · строки 501–505

```
503 Вызывает check(FirstBuildCookRun.IsValid())
504 Возвращает FirstBuildCookRun->GetReferenceContainerCryptoKeysFileName()
```

<a id="sym-951146"></a>

## FLauncherProfile::SetReferenceContainerCryptoKeysFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 506 · function

```
void FLauncherProfile::SetReferenceContainerCryptoKeysFileName(const FString & InReferenceContainerCryptoKeysFileName)
```

AST · строки 506–510

```
508 Вызывает check(FirstBuildCookRun.IsValid())
509 Вызывает FirstBuildCookRun->SetReferenceContainerCryptoKeysFileName(InReferenceContainerCryptoKeysFileName)
```

<a id="sym-951147"></a>

## FLauncherProfile::GetDeploymentMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 512 · function

```
ELauncherProfileDeploymentModes::Type FLauncherProfile::GetDeploymentMode() const
```

AST · строки 512–516

```
514 Вызывает check(FirstBuildCookRun.IsValid())
515 Возвращает FirstBuildCookRun->GetDeploymentMode()
```

<a id="sym-951148"></a>

## FLauncherProfile::GetForceClose

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 518 · function

```
bool FLauncherProfile::GetForceClose() const
```

AST · строки 518–522

```
520 Вызывает check(FirstBuildCookRun.IsValid())
521 Возвращает FirstBuildCookRun->GetForceClose()
```

<a id="sym-951149"></a>

## FLauncherProfile::GetId

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 524 · function

```
FGuid FLauncherProfile::GetId() const
```

AST · строки 524–527

```
526 Возвращает Id
```

<a id="sym-951150"></a>

## FLauncherProfile::AssignId

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 529 · function

```
void FLauncherProfile::AssignId(bool bOverrideExisting)
```

AST · строки 529–535

```
531 Если (bOverrideExisting || !Id.IsValid())
533   Записывает в Id значение FGuid::NewGuid()
```

<a id="sym-951151"></a>

## FLauncherProfile::GetFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 538 · function

```
FString FLauncherProfile::GetFileName() const
```

AST · строки 538–542

```
541 Возвращает GetName().ToUpper() + TEXT("_") + GetId().ToString() + TEXT(".ulp2")
```

<a id="sym-951152"></a>

## FLauncherProfile::GetFilePath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 544 · function

```
FString FLauncherProfile::GetFilePath() const
```

AST · строки 544–547

```
546 Возвращает GetProfileFolder(bNotForLicensees) / GetFileName()
```

<a id="sym-951153"></a>

## FLauncherProfile::GetLaunchMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 549 · function

```
ELauncherProfileLaunchModes::Type FLauncherProfile::GetLaunchMode() const
```

AST · строки 549–553

```
551 Вызывает check(FirstBuildCookRun.IsValid())
552 Возвращает FirstBuildCookRun->GetLaunchMode()
```

<a id="sym-951154"></a>

## FLauncherProfile::GetLaunchRoles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 555 · function

```
const TArray<ILauncherProfileLaunchRolePtr> & FLauncherProfile::GetLaunchRoles() const
```

Границы Ctags · строки 555–559

```
557 Вызывает check(FirstBuildCookRun.IsValid())
558 Возвращает FirstBuildCookRun->GetLaunchRoles()
```

<a id="sym-951155"></a>

## FLauncherProfile::GetLaunchRolesFor

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 561 · function

```
const int32 FLauncherProfile::GetLaunchRolesFor(const FString & DeviceId,TArray<ILauncherProfileLaunchRolePtr> & OutRoles)
```

AST · строки 561–565

```
563 Вызывает check(FirstBuildCookRun.IsValid())
564 Возвращает FirstBuildCookRun->GetLaunchRolesFor( DeviceId, OutRoles )
```

<a id="sym-951156"></a>

## FLauncherProfile::GetName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 567 · function

```
FString FLauncherProfile::GetName() const
```

AST · строки 567–570

```
569 Возвращает Name
```

<a id="sym-951157"></a>

## FLauncherProfile::GetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 572 · function

```
FString FLauncherProfile::GetDescription() const
```

AST · строки 572–575

```
574 Возвращает Description
```

<a id="sym-951158"></a>

## FLauncherProfile::GetPackagingMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 577 · function

```
ELauncherProfilePackagingModes::Type FLauncherProfile::GetPackagingMode() const
```

AST · строки 577–581

```
579 Вызывает check(FirstBuildCookRun.IsValid())
580 Возвращает FirstBuildCookRun->GetPackagingMode()
```

<a id="sym-951159"></a>

## FLauncherProfile::GetPackageDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 583 · function

```
FString FLauncherProfile::GetPackageDirectory() const
```

AST · строки 583–587

```
585 Вызывает check(FirstBuildCookRun.IsValid())
586 Возвращает FirstBuildCookRun->GetPackageDirectory()
```

<a id="sym-951160"></a>

## FLauncherProfile::IsArchiving

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 589 · function

```
bool FLauncherProfile::IsArchiving() const
```

AST · строки 589–593

```
591 Вызывает check(FirstBuildCookRun.IsValid())
592 Возвращает FirstBuildCookRun->IsArchiving()
```

<a id="sym-951161"></a>

## FLauncherProfile::GetArchiveDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 595 · function

```
FString FLauncherProfile::GetArchiveDirectory() const
```

AST · строки 595–599

```
597 Вызывает check(FirstBuildCookRun.IsValid())
598 Возвращает FirstBuildCookRun->GetArchiveDirectory()
```

<a id="sym-951162"></a>

## FLauncherProfile::HasProjectSpecified

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 601 · function

```
bool FLauncherProfile::HasProjectSpecified() const
```

AST · строки 601–604

```
603 Возвращает ProjectSpecified
```

<a id="sym-951163"></a>

## FLauncherProfile::GetProjectName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 606 · function

```
FString FLauncherProfile::GetProjectName() const
```

AST · строки 606–614

```
608 Если (ProjectSpecified)
610   Объявляет — FString Path = FLauncherProjectPath::GetProjectName(FullProjectPath);
611   Возвращает Path
613 Возвращает LauncherProfileManager->GetProjectName()
```

<a id="sym-951164"></a>

## FLauncherProfile::GetProjectBasePath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 616 · function

```
FString FLauncherProfile::GetProjectBasePath() const
```

AST · строки 616–623

```
618 Если (ProjectSpecified)
620   Возвращает FLauncherProjectPath::GetProjectBasePath(FullProjectPath)
622 Возвращает LauncherProfileManager->GetProjectBasePath()
```

<a id="sym-951165"></a>

## FLauncherProfile::GetProjectPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 625 · function

```
FString FLauncherProfile::GetProjectPath() const
```

AST · строки 625–632

```
627 Если (ProjectSpecified)
629   Возвращает FullProjectPath
631 Возвращает LauncherProfileManager->GetProjectPath()
```

<a id="sym-951166"></a>

## FLauncherProfile::GetTimeout

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 634 · function

```
uint32 FLauncherProfile::GetTimeout() const
```

AST · строки 634–638

```
636 Вызывает check(FirstBuildCookRun.IsValid())
637 Возвращает FirstBuildCookRun->GetTimeout()
```

<a id="sym-951167"></a>

## FLauncherProfile::HasValidationError

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 640 · function

```
bool FLauncherProfile::HasValidationError(ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 640–644

```
642 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
643 Возвращает ValidationData && ValidationData->Errors.Num() > 0
```

<a id="sym-951168"></a>

## FLauncherProfile::HasValidationError

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 646 · function

```
bool FLauncherProfile::HasValidationError(ELauncherProfileValidationErrors::Type Error,ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 646–650

```
648 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
649 Возвращает ValidationData && ValidationData->Errors.Contains(Error)
```

<a id="sym-951169"></a>

## FLauncherProfile::AddCustomError

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 652 · function

```
void FLauncherProfile::AddCustomError(const FString & UniqueId,const FText & Text,ILauncherProfileUATCommandPtr UATCommand)
```

AST · строки 652–659

```
654 Объявляет — FValidationData* ValidationData = GetValidationData(UATCommand);
655 Если (ValidationData)
657   Вызывает ValidationData->CustomErrors.Add(UniqueId, Text)
```

<a id="sym-951170"></a>

## FLauncherProfile::HasCustomError

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 661 · function

```
bool FLauncherProfile::HasCustomError(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 661–665

```
663 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
664 Возвращает ValidationData && ValidationData->CustomErrors.Contains(UniqueId)
```

<a id="sym-951171"></a>

## FLauncherProfile::GetCustomErrorText

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 667 · function

```
FText FLauncherProfile::GetCustomErrorText(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 667–672

```
669 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
670 Объявляет — const FText* TextPtr = ValidationData ? ValidationData->CustomErrors.Find(UniqueId) : nullptr;
671 Возвращает TextPtr ? (*TextPtr) : FText::GetEmpty()
```

<a id="sym-951172"></a>

## FLauncherProfile::GetAllCustomErrors

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 674 · function

```
TArray<FString> FLauncherProfile::GetAllCustomErrors(ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 674–685

```
676 Объявляет — TArray<FString> Keys;
678 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
679 Если (ValidationData)
681   Вызывает ValidationData->CustomErrors.GetKeys(Keys)
684 Возвращает MoveTemp(Keys)
```

<a id="sym-951173"></a>

## FLauncherProfile::AddCustomWarning

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 687 · function

```
void FLauncherProfile::AddCustomWarning(const FString & UniqueId,const FText & Text,ILauncherProfileUATCommandPtr UATCommand)
```

AST · строки 687–694

```
689 Объявляет — FValidationData* ValidationData = GetValidationData(UATCommand);
690 Если (ValidationData)
692   Вызывает ValidationData->CustomWarnings.Add(UniqueId, Text)
```

<a id="sym-951174"></a>

## FLauncherProfile::HasCustomWarning

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 696 · function

```
bool FLauncherProfile::HasCustomWarning(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 696–700

```
698 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
699 Возвращает ValidationData && ValidationData->CustomWarnings.Contains(UniqueId)
```

<a id="sym-951175"></a>

## FLauncherProfile::GetCustomWarningText

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 702 · function

```
FText FLauncherProfile::GetCustomWarningText(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 702–707

```
704 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
705 Объявляет — const FText* TextPtr = ValidationData ? ValidationData->CustomWarnings.Find(UniqueId) : nullptr;
706 Возвращает TextPtr ? (*TextPtr) : FText::GetEmpty()
```

<a id="sym-951176"></a>

## FLauncherProfile::GetAllCustomWarnings

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 709 · function

```
TArray<FString> FLauncherProfile::GetAllCustomWarnings(ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 709–718

```
711 Объявляет — TArray<FString> Keys;
712 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
713 Если (ValidationData)
715   Вызывает ValidationData->CustomWarnings.GetKeys(Keys)
717 Возвращает MoveTemp(Keys)
```

<a id="sym-951177"></a>

## FLauncherProfile::RefreshCustomWarningsAndErrors

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 720 · function

```
void FLauncherProfile::RefreshCustomWarningsAndErrors(ILauncherProfileUATCommandPtr UATCommand)
```

AST · строки 720–737

```
722 Объявляет — FValidationData* ValidationData = GetValidationData(UATCommand);
723 Если (ValidationData)
725   Вызывает ValidationData->CustomWarnings.Reset()
726   Вызывает ValidationData->CustomErrors.Reset()
729 Если (UATCommand == nullptr)
731   Вызывает CustomValidationDelegate.Broadcast()
733 Иначе
735   Вызывает CustomUATCommandValidationDelegate.Broadcast(UATCommand.ToSharedRef())
```

<a id="sym-951178"></a>

## FLauncherProfile::GetInvalidPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 741 · function

```
FString FLauncherProfile::GetInvalidPlatform(ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 741–745

```
743 Объявляет — const FValidationData* ValidationData = GetValidationData(UATCommand);
744 Возвращает ValidationData ? ValidationData->InvalidPlatform : FString()
```

<a id="sym-951179"></a>

## FLauncherProfile::GetBuildMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 747 · function

```
ELauncherProfileBuildModes::Type FLauncherProfile::GetBuildMode() const
```

AST · строки 747–751

```
749 Вызывает check(FirstBuildCookRun.IsValid())
750 Возвращает FirstBuildCookRun->GetBuildMode()
```

<a id="sym-951180"></a>

## FLauncherProfile::ShouldBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 753 · function

```
bool FLauncherProfile::ShouldBuild()
```

AST · строки 753–757

```
755 Вызывает check(FirstBuildCookRun.IsValid())
756 Возвращает FirstBuildCookRun->ShouldBuild()
```

<a id="sym-951181"></a>

## FLauncherProfile::IsFastIterate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 759 · function

```
bool FLauncherProfile::IsFastIterate() const
```

AST · строки 759–763

```
761 Вызывает check(FirstBuildCookRun.IsValid())
762 Возвращает FirstBuildCookRun->IsFastIterate()
```

<a id="sym-951182"></a>

## FLauncherProfile::IsBuildingUAT

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 765 · function

```
bool FLauncherProfile::IsBuildingUAT() const
```

AST · строки 765–768

```
767 Возвращает BuildUAT
```

<a id="sym-951183"></a>

## FLauncherProfile::GetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 770 · function

```
FString FLauncherProfile::GetAdditionalCommandLineParameters() const
```

AST · строки 770–774

```
772 Вызывает check(FirstBuildCookRun.IsValid())
773 Возвращает FirstBuildCookRun->GetAdditionalCommandLineParameters()
```

<a id="sym-951184"></a>

## FLauncherProfile::GetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 776 · function

```
FString FLauncherProfile::GetAdditionalTargetCommandLineParameters(EBuildTargetType BuildTargetType) const
```

AST · строки 776–780

```
778 Вызывает check(FirstBuildCookRun.IsValid())
779 Возвращает FirstBuildCookRun->GetAdditionalTargetCommandLineParameters(BuildTargetType)
```

<a id="sym-951185"></a>

## FLauncherProfile::IsCookingIncrementally

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 782 · function

```
bool FLauncherProfile::IsCookingIncrementally() const
```

AST · строки 782–786

```
784 Вызывает check(FirstBuildCookRun.IsValid())
785 Возвращает FirstBuildCookRun->IsCookingIncrementally()
```

<a id="sym-951186"></a>

## FLauncherProfile::GetIncrementalCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 788 · function

```
ELauncherProfileIncrementalCookMode::Type FLauncherProfile::GetIncrementalCookMode() const
```

AST · строки 788–792

```
791 Возвращает IsCookingIncrementally() ? ELauncherProfileIncrementalCookMode::ModifiedAndDependencies : ELauncherProfileIncrementalCookMode::None
```

<a id="sym-951187"></a>

## FLauncherProfile::IsIterateSharedCookedBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 795 · function

```
bool FLauncherProfile::IsIterateSharedCookedBuild() const
```

AST · строки 795–799

```
797 Вызывает check(FirstBuildCookRun.IsValid())
798 Возвращает FirstBuildCookRun->IsIterateSharedCookedBuild()
```

<a id="sym-951188"></a>

## FLauncherProfile::IsCompressed

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 801 · function

```
bool FLauncherProfile::IsCompressed() const
```

AST · строки 801–805

```
803 Вызывает check(FirstBuildCookRun.IsValid())
804 Возвращает FirstBuildCookRun->IsCompressed()
```

<a id="sym-951189"></a>

## FLauncherProfile::IsEncryptingIniFiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 807 · function

```
bool FLauncherProfile::IsEncryptingIniFiles() const
```

AST · строки 807–811

```
809 Вызывает check(FirstBuildCookRun.IsValid())
810 Возвращает FirstBuildCookRun->IsEncryptingIniFiles()
```

<a id="sym-951190"></a>

## FLauncherProfile::IsForDistribution

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 813 · function

```
bool FLauncherProfile::IsForDistribution() const
```

AST · строки 813–817

```
815 Вызывает check(FirstBuildCookRun.IsValid())
816 Возвращает FirstBuildCookRun->IsForDistribution()
```

<a id="sym-951191"></a>

## FLauncherProfile::IsCookingUnversioned

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 819 · function

```
bool FLauncherProfile::IsCookingUnversioned() const
```

AST · строки 819–823

```
821 Вызывает check(FirstBuildCookRun.IsValid())
822 Возвращает FirstBuildCookRun->IsCookingUnversioned()
```

<a id="sym-951192"></a>

## FLauncherProfile::IsDeployablePlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 825 · function

```
bool FLauncherProfile::IsDeployablePlatform(const FString & PlatformName)
```

AST · строки 825–829

```
827 Вызывает check(FirstBuildCookRun.IsValid())
828 Возвращает FirstBuildCookRun->IsDeployablePlatform(PlatformName)
```

<a id="sym-951193"></a>

## FLauncherProfile::IsDeployingIncrementally

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 831 · function

```
bool FLauncherProfile::IsDeployingIncrementally() const
```

AST · строки 831–835

```
833 Вызывает check(FirstBuildCookRun.IsValid())
834 Возвращает FirstBuildCookRun->IsDeployingIncrementally()
```

<a id="sym-951194"></a>

## FLauncherProfile::IsFileServerHidden

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 837 · function

```
bool FLauncherProfile::IsFileServerHidden() const
```

AST · строки 837–841

```
839 Вызывает check(FirstBuildCookRun.IsValid())
840 Возвращает FirstBuildCookRun->IsFileServerHidden()
```

<a id="sym-951195"></a>

## FLauncherProfile::IsFileServerStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 843 · function

```
bool FLauncherProfile::IsFileServerStreaming() const
```

AST · строки 843–847

```
845 Вызывает check(FirstBuildCookRun.IsValid())
846 Возвращает FirstBuildCookRun->IsFileServerStreaming()
```

<a id="sym-951196"></a>

## FLauncherProfile::IsPackingWithUnrealPak

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 849 · function

```
bool FLauncherProfile::IsPackingWithUnrealPak() const
```

AST · строки 849–853

```
851 Вызывает check(FirstBuildCookRun.IsValid())
852 Возвращает FirstBuildCookRun->IsPackingWithUnrealPak()
```

<a id="sym-951197"></a>

## FLauncherProfile::IsIncludingPrerequisites

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 855 · function

```
bool FLauncherProfile::IsIncludingPrerequisites() const
```

AST · строки 855–859

```
857 Вызывает check(FirstBuildCookRun.IsValid())
858 Возвращает FirstBuildCookRun->IsIncludingPrerequisites()
```

<a id="sym-951198"></a>

## FLauncherProfile::IsGeneratingChunks

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 861 · function

```
bool FLauncherProfile::IsGeneratingChunks() const
```

AST · строки 861–865

```
863 Вызывает check(FirstBuildCookRun.IsValid())
864 Возвращает FirstBuildCookRun->IsGeneratingChunks()
```

<a id="sym-951199"></a>

## FLauncherProfile::IsGenerateHttpChunkData

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 867 · function

```
bool FLauncherProfile::IsGenerateHttpChunkData() const
```

AST · строки 867–871

```
869 Вызывает check(FirstBuildCookRun.IsValid())
870 Возвращает FirstBuildCookRun->IsGenerateHttpChunkData()
```

<a id="sym-951200"></a>

## FLauncherProfile::GetHttpChunkDataDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 873 · function

```
FString FLauncherProfile::GetHttpChunkDataDirectory() const
```

AST · строки 873–877

```
875 Вызывает check(FirstBuildCookRun.IsValid())
876 Возвращает FirstBuildCookRun->GetHttpChunkDataDirectory()
```

<a id="sym-951201"></a>

## FLauncherProfile::GetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 879 · function

```
FString FLauncherProfile::GetHttpChunkDataReleaseName() const
```

AST · строки 879–883

```
881 Вызывает check(FirstBuildCookRun.IsValid())
882 Возвращает FirstBuildCookRun->GetHttpChunkDataReleaseName()
```

<a id="sym-951202"></a>

## FLauncherProfile::IsValidForLaunch

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 885 · function

```
bool FLauncherProfile::IsValidForLaunch()
```

AST · строки 885–901

```
887 Если (ProfileValidation.Errors.Num() != 0 || ProfileValidation.CustomErrors.Num() != 0)
889   Возвращает false
892 Перебор — for (const TPair<ILauncherProfileUATCommandPtr,FValidationData>& Pair : UATCommandValidation)
894   Если (Pair.Value.Errors.Num() != 0 || Pair.Value.CustomErrors.Num() != 0)
896     Возвращает false
900 Возвращает true
```

<a id="sym-951203"></a>

## FLauncherProfile::RemoveCookedCulture

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 903 · function

```
void FLauncherProfile::RemoveCookedCulture(const FString & CultureName)
```

AST · строки 903–909

```
905 Вызывает check(FirstBuildCookRun.IsValid())
906 Вызывает FirstBuildCookRun->RemoveCookedCulture(CultureName)
908 Вызывает Validate()
```

<a id="sym-951204"></a>

## FLauncherProfile::RemoveCookedMap

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 911 · function

```
void FLauncherProfile::RemoveCookedMap(const FString & MapName)
```

AST · строки 911–917

```
913 Вызывает check(FirstBuildCookRun.IsValid())
914 Вызывает FirstBuildCookRun->RemoveCookedMap(MapName)
916 Вызывает Validate()
```

<a id="sym-951205"></a>

## FLauncherProfile::RemoveCookedPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 919 · function

```
void FLauncherProfile::RemoveCookedPlatform(const FString & PlatformName)
```

AST · строки 919–926

```
921 Вызывает check(FirstBuildCookRun.IsValid())
922 Вызывает FirstBuildCookRun->RemoveCookedPlatform(PlatformName)
924 Вызывает RefreshValidBuildTargets()
925 Вызывает Validate()
```

<a id="sym-951206"></a>

## FLauncherProfile::RemoveLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 928 · function

```
void FLauncherProfile::RemoveLaunchRole(const ILauncherProfileLaunchRoleRef & Role)
```

AST · строки 928–934

```
930 Вызывает check(FirstBuildCookRun.IsValid())
931 Вызывает FirstBuildCookRun->RemoveLaunchRole(Role)
933 Вызывает Validate()
```

<a id="sym-951207"></a>

## FLauncherProfile::Serialize

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 937 · prototype

```
bool FLauncherProfile::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0952.md#sym-951086)

<a id="sym-951208"></a>

## FLauncherProfile::Save

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 939 · function

```
void FLauncherProfile::Save(TJsonWriter<> & Writer)
```

AST · строки 939–972

```
941 Объявляет — int32 Version = LAUNCHERSERVICES_FINAL;
943 Вызывает Writer.WriteObjectStart()
944 Вызывает Writer.WriteValue("Version", Version)
945 Вызывает Writer.WriteValue("Id", Id.ToString())
946 Вызывает Writer.WriteValue("Name", Name)
947 Вызывает Writer.WriteValue("Description", Description)
948 Вызывает Writer.WriteValue("ProjectSpecified", ProjectSpecified)
949 Вызывает Writer.WriteValue("ShareableProjectPath", ShareableProjectPath)
950 Вызывает Writer.WriteValue("StageBaseReleasePaks", StageBaseReleasePaks)
951 Вызывает Writer.WriteValue("CustomStringProperties", CustomStringProperties)
952 Вызывает Writer.WriteValue("CustomBoolProperties", CustomBoolProperties)
955 Вызывает Writer.WriteValue("AutomatedTestBuildPath", AutomatedTestBuildPath)
956 Вызывает Writer.WriteValue("WantAutomatedTestBuild", bWantAutomatedTestBuild)
959 Вызывает Writer.WriteArrayStart("UATCommands")
960 Перебор — for ( const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
962   Вызывает UATCommand->Save(Writer)
964 Вызывает Writer.WriteArrayEnd()
967 Если (FirstBuildCookRun.IsValid())
969   Вызывает SaveUATParams(Writer)
971 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-951209"></a>

## FLauncherProfile::SaveUATParams

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 974 · function

```
void FLauncherProfile::SaveUATParams(TJsonWriter<> & Writer)
```

AST · строки 974–1388

```
976 Вызывает Writer.WriteArrayStart("scripts")
977 Вызывает Writer.WriteObjectStart()
979 Объявляет — TArray<FString> Platforms = FindPlatforms();
982 Вызывает Writer.WriteValue("script", TEXT("BuildCookRun"))
985 Вызывает Writer.WriteValue("project", ProjectSpecified ? ShareableProjectPath : "")
988 Вызывает Writer.WriteValue("noP4", true)
989 Вызывает Writer.WriteValue("nocompile", !IsBuildingUAT())
990 Вызывает Writer.WriteValue("nocompileeditor", FApp::IsEngineInstalled())
991 Вызывает Writer.WriteValue("unrealexe", GetEditorExe())
992 Вызывает Writer.WriteValue("utf8output", true)
995 Вызывает Writer.WriteArrayStart("clientconfig")
996 Вызывает Writer.WriteValue(LexToString(GetBuildConfiguration()))
997 Вызывает Writer.WriteArrayEnd()
1000 Вызывает Writer.WriteArrayStart("serverconfig")
1001 Вызывает Writer.WriteValue(LexToString(GetBuildConfiguration()))
1002 Вызывает Writer.WriteArrayEnd()
1005 Объявляет — TArray<FString> ServerPlatforms;
1006 Объявляет — TArray<FString> ClientPlatforms;
1007 Объявляет — FString OptionalParams;
1008 Объявляет — bool ClosesAfterLaunch = FindAllPlatforms(ServerPlatforms, ClientPlatforms, OptionalParams);
1009 Если (ServerPlatforms.Num() > 0)
1011   Вызывает Writer.WriteValue("server", true)
1012   Вызывает Writer.WriteArrayStart("serverplatform")
1013   Цикл — for (int32 Idx = 0; Idx < ServerPlatforms.Num(); Idx++)
1015     Вызывает Writer.WriteValue(ServerPlatforms[Idx])
1017   Вызывает Writer.WriteArrayEnd()
1020 Если (ClientPlatforms.Num() > 0)
1022   Вызывает Writer.WriteArrayStart("platform")
1023   Цикл — for (int32 Idx = 0; Idx < ClientPlatforms.Num(); Idx++)
1025     Вызывает Writer.WriteValue(ClientPlatforms[Idx])
1027   Вызывает Writer.WriteArrayEnd()
1031 Объявляет — TMap<FString, FString> OptionalCommands = ParseCommands(OptionalParams);
1032 Цикл — for (TMap<FString, FString>::TIterator Iter = OptionalCommands.CreateIterator(); Iter; ++Iter)
1034   Вызывает Writer.WriteValue(Iter.Key(), Iter.Value())
1038 Объявляет — FString InitialMap = GetDefaultLaunchRole()->GetInitialMap();
1039 Если (InitialMap.IsEmpty() && GetCookedMaps().Num() == 1)
1041   Записывает в InitialMap значение GetCookedMaps()[0]
1043 Вызывает Writer.WriteObjectStart("cmdline")
1044 Вызывает Writer.WriteValue("", InitialMap)
1045 Вызывает Writer.WriteValue("messaging", true)
1046 Вызывает Writer.WriteObjectEnd()
1049 Объявляет — ITargetDeviceServicesModule& DeviceServiceModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>(TEXT("TargetDeviceServices"));
1050 Объявляет — TSharedRef<ITargetDeviceProxyManager> DeviceProxyManager = DeviceServiceModule.GetDeviceProxyManager();
1051 Объявляет — ILauncherDeviceGroupPtr DeviceGroup = GetDeployedDeviceGroup();
1052 Объявляет — TMap<FString, FString> RoleCommands;
1053 Объявляет — FString CommandLine = GetDefaultLaunchRole()->GetUATCommandLine();
1054 Если (CommandLine.Len() > 0)
1057   Объявляет — TMap<FString, FString> Commands = ParseCommands(CommandLine);
1058   Вызывает RoleCommands.Append(Commands)
1060 Если (DeviceGroup.IsValid())
1062   Объявляет — const TArray<FString>& Devices = DeviceGroup->GetDeviceIDs();
1063   Объявляет — bool bUseVsync = false;
1065   Вызывает Writer.WriteArrayStart("device")
1068   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
1070     Объявляет — const FString& DeviceId = Devices[DeviceIndex];
1071     Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DeviceId);
1072     Вызывает Writer.WriteValue(DeviceId)
1073     Если (DeviceProxy.IsValid())
1075       Объявляет — TArray<ILauncherProfileLaunchRolePtr> Roles;
1076       Если (GetLaunchRolesFor(DeviceId, Roles) > 0)
1078         Цикл — for (int32 RoleIndex = 0; RoleIndex < Roles.Num(); RoleIndex++)
1080           Если (!bUseVsync && Roles[RoleIndex]->IsVsyncEnabled())
1082             Записывает в bUseVsync значение true
1084           Записывает в CommandLine значение Roles[RoleIndex]->GetUATCommandLine()
1085           Объявляет — TMap<FString, FString> Commands = ParseCommands(CommandLine);
1086           Вызывает RoleCommands.Append(Commands)
1091   Вызывает Writer.WriteArrayEnd()
1095 Объявляет — static FGuid SessionId(FGuid::NewGuid());
1096 Вызывает Writer.WriteObjectStart("addcmdline")
1097 Вызывает Writer.WriteValue("sessionid", SessionId.ToString())
1098 Вызывает Writer.WriteValue("sessionowner", FPlatformProcess::UserName(true))
1099 Вызывает Writer.WriteValue("sessionname", GetName())
1100 Цикл — for (TMap<FString, FString>::TIterator Iter = RoleCommands.CreateIterator(); Iter; ++Iter)
1102   Вызывает Writer.WriteValue(Iter.Key(), Iter.Value())
1104 Вызывает Writer.WriteObjectEnd()
1107 Вызывает Writer.WriteArrayStart("map")
1108 Объявляет — const TArray<FString>& CookedMapsArray = GetCookedMaps();
1109 Если (CookedMapsArray.Num() > 0 && (GetCookMode() == ELauncherProfileCookModes::ByTheBook || GetCookMode() == ELauncherProfileCookModes::ByTheBookInEditor))
1111   Цикл — for (int32 MapIndex = 0; MapIndex < CookedMapsArray.Num(); ++MapIndex)
1113     Вызывает Writer.WriteValue(CookedMapsArray[MapIndex])
1116 Иначе
1118   Вызывает Writer.WriteValue(InitialMap)
1120 Вызывает Writer.WriteArrayEnd()
1123 Объявляет — auto PackageDirectory = GetPackageDirectory();
1124 Если (PackageDirectory.Len() > 0)
1126   Вызывает Writer.WriteValue("stagingdirectory", PackageDirectory)
1130 Вызывает Writer.WriteValue("build", ShouldBuild())
1133 Выбор ветви — switch (GetCookMode())
1135   Ветка ELauncherProfileCookModes::ByTheBook
1137     Вызывает Writer.WriteValue("cook", true)
1138     Вызывает Writer.WriteValue("unversionedcookedcontent", IsCookingUnversioned())
1139     Вызывает Writer.WriteValue("pak", IsPackingWithUnrealPak())
1141     Если (IsCreatingReleaseVersion())
1143       Вызывает Writer.WriteValue("createreleaseversion", GetCreateReleaseVersionName())
1146     Если (IsCreatingDLC())
1148       Вызывает Writer.WriteValue("dlcname", GetDLCName())
1151     Вызывает Writer.WriteValue("generatepatch", IsGeneratingPatch())
1153     Если (IsGeneratingPatch() || IsCreatingReleaseVersion() || IsCreatingDLC())
1155       Если (GetBasedOnReleaseVersionName().IsEmpty() == false)
1157         Вызывает Writer.WriteValue("basedonreleaseversion", GetBasedOnReleaseVersionName())
1158         Вызывает Writer.WriteValue("stagebasereleasepaks", ShouldStageBaseReleasePaks())
1161       Если (GetOriginalReleaseVersionName().IsEmpty() == false)
1163         Вызывает Writer.WriteValue("originalreleaseversion", GetOriginalReleaseVersionName())
1167     Если (IsGeneratingPatch())
1169       Вызывает Writer.WriteValue("addpatchlevel", ShouldAddPatchLevel())
1172     Вызывает Writer.WriteValue("manifests", IsGeneratingChunks())
1174     Если (IsGenerateHttpChunkData())
1176       Вызывает Writer.WriteValue("createchunkinstall", true)
1177       Вызывает Writer.WriteValue("chunkinstalldirectory", GetHttpChunkDataDirectory())
1178       Вызывает Writer.WriteValue("chunkinstallversion", GetHttpChunkDataReleaseName())
1181     Если (IsArchiving())
1183       Вызывает Writer.WriteValue("archive", true)
1184       Вызывает Writer.WriteValue("archivedirectory", GetArchiveDirectory())
1187     Объявляет — TMap<FString, FString> CookCommands = ParseCommands(GetCookOptions());
1188     Цикл — for (TMap<FString, FString>::TIterator Iter = CookCommands.CreateIterator(); Iter; ++Iter)
1190       Вызывает Writer.WriteValue(Iter.Key(), Iter.Value())
1193     Выходит из ближайшего цикла или switch — break;
1194   Ветка ELauncherProfileCookModes::OnTheFly
1196     Вызывает Writer.WriteValue("cookonthefly", true)
1201     Если (ClosesAfterLaunch)
1203       Вызывает Writer.WriteValue("nokill", true)
1206     Выходит из ближайшего цикла или switch — break;
1207   Ветка ELauncherProfileCookModes::OnTheFlyInEditor
1208     Вызывает Writer.WriteValue("skipcook", true)
1209     Вызывает Writer.WriteValue("cookonthefly", true)
1210     Выходит из ближайшего цикла или switch — break;
1211   Ветка ELauncherProfileCookModes::ByTheBookInEditor
1212     Вызывает Writer.WriteValue("skipcook", true)
1213     Выходит из ближайшего цикла или switch — break;
1214   Ветка ELauncherProfileCookModes::DoNotCook
1215     Вызывает Writer.WriteValue("skipcook", true)
1216     Выходит из ближайшего цикла или switch — break;
1219 Вызывает Writer.WriteValue("iterativecooking", IsCookingIncrementally())
1220 Вызывает Writer.WriteValue("iteratesharedcookedbuild", IsIterateSharedCookedBuild() )
1221 Вызывает Writer.WriteValue("skipcookingeditorcontent", GetSkipCookingEditorContent())
1222 Вызывает Writer.WriteValue("compressed", IsCompressed())
1223 Вызывает Writer.WriteValue("EncryptIniFiles", IsEncryptingIniFiles())
1224 Вызывает Writer.WriteValue("ForDistribution", IsForDistribution())
1227 Объявляет — bool bIsStaging = false;
1228 Если (GetDeploymentMode() != ELauncherProfileDeploymentModes::DoNotDeploy)
1230   Выбор ветви — switch (GetDeploymentMode())
1232     Ветка ELauncherProfileDeploymentModes::CopyRepository
1234       Вызывает Writer.WriteValue("skipstage", true)
1235       Вызывает Writer.WriteValue("deploy", true)
1237       Выходит из ближайшего цикла или switch — break;
1239     Ветка ELauncherProfileDeploymentModes::CopyToDevice
1241       Вызывает Writer.WriteValue("iterativedeploy", IsDeployingIncrementally())
1243     Ветка ELauncherProfileDeploymentModes::FileServer
1245       Вызывает Writer.WriteValue("stage", true)
1246       Записывает в bIsStaging значение true
1247       Вызывает Writer.WriteValue("deploy", true)
1249       Выходит из ближайшего цикла или switch — break;
1253   Если (GetLaunchMode() != ELauncherProfileLaunchModes::DoNotLaunch)
1255     Вызывает Writer.WriteValue("run", true)
1258 Иначе
1260   Если (GetPackagingMode() == ELauncherProfilePackagingModes::Locally)
1262     Вызывает Writer.WriteValue("stage", true)
1263     Записывает в bIsStaging значение true
1264     Вызывает Writer.WriteValue("package", true)
1268 Если (bIsStaging && GetReferenceContainerGlobalFileName().Len())
1272   Вызывает Writer.WriteValue("ReferenceContainerGlobalFileName", GetReferenceContainerGlobalFileName())
1273   Если (GetReferenceContainerCryptoKeysFileName().Len())
1275     Вызывает Writer.WriteValue("ReferenceContainerCryptoKeys", GetReferenceContainerCryptoKeysFileName())
1279 Если (GetClientArchitectures().Num() > 0)
1281   Вызывает Writer.WriteValue("clientarchitecture", FString::Join(GetClientArchitectures(), TEXT("+")))
1283 Если (GetServerArchitectures().Num() > 0)
1285   Вызывает Writer.WriteValue("serverarchitecture", FString::Join(GetServerArchitectures(), TEXT("+")))
1287 Если (GetEditorArchitectures().Num() > 0)
1289   Вызывает Writer.WriteValue("editorarchitecture", FString::Join(GetEditorArchitectures(), TEXT("+")))
1386 Вызывает Writer.WriteObjectEnd()
1387 Вызывает Writer.WriteArrayEnd()
```

<a id="sym-951210"></a>

## FLauncherProfile::ParseCommands

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1390 · function

```
TMap<FString,FString> FLauncherProfile::ParseCommands(FString CommandLine)
```

AST · строки 1390–1422

```
1392 Объявляет — TMap<FString, FString> RoleCommands;
1393 Объявляет — FString Left;
1394 Объявляет — FString Right;
1395 Цикл с условием — while (CommandLine.Split(TEXT(" "), &Left, &Right))
1397   Если (Left.Len() > 0)
1399     Объявляет — FString Key;
1400     Объявляет — FString Value;
1401     Если (!Left.Split(TEXT("="), &Key, &Value))
1403       Записывает в Key значение Left
1404       Записывает в Value значение TEXT("true")
1406     Вызывает Key.RemoveFromStart(TEXT("-"))
1407     Вызывает RoleCommands.Add(Key, Value)
1409   Записывает в CommandLine значение Right
1411 Если (CommandLine.Len() > 0)
1413   Если (!CommandLine.Split(TEXT("="), &Left, &Right))
1415     Записывает в Right значение TEXT("true")
1417   Вызывает Left.RemoveFromStart(TEXT("-"))
1418   Вызывает RoleCommands.Add(Left, Right)
1421 Возвращает RoleCommands
```

<a id="sym-951211"></a>

## FLauncherProfile::FindPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1424 · function

```
TArray<FString> FLauncherProfile::FindPlatforms()
```

AST · строки 1424–1464

```
1426 Объявляет — TArray<FString> Platforms;
1427 Если (GetCookMode() == ELauncherProfileCookModes::ByTheBook)
1429   Записывает в Platforms значение GetCookedPlatforms()
1433 Объявляет — ILauncherDeviceGroupPtr DeviceGroup = GetDeployedDeviceGroup();
1434 Объявляет — FName Variant = NAME_None;
1437 Объявляет — ITargetDeviceServicesModule* DeviceServiceModule = FModuleManager::LoadModulePtr<ITargetDeviceServicesModule>(TEXT("TargetDeviceServices"));
1438 Если (DeviceServiceModule == nullptr)
1440   Возвращает Platforms
1442 Объявляет — TSharedRef<ITargetDeviceProxyManager> DeviceProxyManager = DeviceServiceModule->GetDeviceProxyManager();
1444 Если (DeviceGroup.IsValid() && Platforms.Num() < 1)
1446   Объявляет — const TArray<FString>& Devices = DeviceGroup->GetDeviceIDs();
1448   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
1450     Объявляет — const FString& DeviceId = Devices[DeviceIndex];
1452     Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DeviceId);
1454     Если (DeviceProxy.IsValid())
1457       Записывает в Variant значение DeviceProxy->GetTargetDeviceVariant(DeviceId)
1458       Вызывает Platforms.AddUnique(DeviceProxy->GetTargetPlatformName(Variant))
1463 Возвращает Platforms
```

<a id="sym-951212"></a>

## FLauncherProfile::FindAllPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1466 · function

```
bool FLauncherProfile::FindAllPlatforms(TArray<FString> & ServerPlatforms,TArray<FString> & ClientPlatforms,FString & OptionalParams)
```

AST · строки 1466–1499

```
1468 Объявляет — bool bUATClosesAfterLaunch = false;
1469 Объявляет — TArray<FString> InPlatforms = FindPlatforms();
1470 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < InPlatforms.Num(); ++PlatformIndex)
1473   Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(*InPlatforms[PlatformIndex]));
1474   Если (PlatformInfo == nullptr)
1476     Возвращает false
1480   Объявляет — TArray<FString>& Platforms = PlatformInfo->PlatformType == EBuildTargetType::Server ? ServerPlatforms : ClientPlatforms;
1481   Вызывает Platforms.Add(PlatformInfo->DataDrivenPlatformInfo->UBTPlatformName.ToString())
1484   Если (!PlatformInfo->UATCommandLine.IsEmpty())
1486     Обновляет OptionalParams операцией += с PlatformInfo->UATCommandLine
1489   Обновляет bUATClosesAfterLaunch операцией |= с PlatformInfo->DataDrivenPlatformInfo->bUATClosesAfterLaunch
1493 Если (OptionalParams.Contains(TEXT("-client")) && OptionalParams.Contains(TEXT("-noclient")))
1495   Записывает в OptionalParams значение OptionalParams.Replace(TEXT("-noclient"), TEXT(""))
1498 Возвращает bUATClosesAfterLaunch
```

<a id="sym-951213"></a>

## FLauncherProfile::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1501 · function

```
bool FLauncherProfile::Load(const FJsonObject & Object)
```

AST · строки 1501–1625

```
1503 Объявляет — int32 Version = (int32)Object.GetNumberField(TEXT("Version"));
1504 Если (Version < LAUNCHERSERVICES_FILEFORMATCHANGE || Version > LAUNCHERSERVICES_FINAL)
1506   Возвращает false
1508 Вызывает UATCommands.Reset()
1509 Вызывает UATCommandValidation.Reset()
1510 Вызывает FirstBuildCookRun.Reset()
1512 Если (Version < LAUNCHERSERVICES_INNERBUILDCOOKRUN)
1514   Объявляет — ILauncherProfileBuildCookRunPtr NewInner = LoadBuildCookRunInternal(Object, Version);
1515   Если (!NewInner.IsValid())
1517     Возвращает false
1520   Записывает в FirstBuildCookRun значение NewInner
1521   Вызывает AddUATCommandInternal(NewInner.ToSharedRef())
1524 Вызывает FGuid::Parse(Object.GetStringField(TEXT("Id")), Id)
1525 Записывает в Name значение Object.GetStringField(TEXT("Name"))
1526 Записывает в Description значение Object.GetStringField(TEXT("Description"))
1527 Записывает в ProjectSpecified значение Object.GetBoolField(TEXT("ProjectSpecified"))
1528 Записывает в ShareableProjectPath значение Object.GetStringField(TEXT("ShareableProjectPath"))
1530 Если (Version >= LAUNCHERSERVICES_ADDCUSTOMPROPERTIES)
1532   Объявляет — const TSharedPtr<FJsonObject>* CustomPropertiesObject;
1534   Вызывает CustomStringProperties.Reset()
1535   Если (Object.TryGetObjectField(TEXT("CustomStringProperties"), CustomPropertiesObject))
1537     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& KeyPairs : (*CustomPropertiesObject)->Values)
1539       Вызывает CustomStringProperties.Add(FString(KeyPairs.Key), KeyPairs.Value->AsString())
1543   Вызывает CustomBoolProperties.Reset()
1544   Если (Object.TryGetObjectField(TEXT("CustomBoolProperties"), CustomPropertiesObject))
1546     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& KeyPairs : (*CustomPropertiesObject)->Values)
1548       Вызывает CustomBoolProperties.Add(FString(KeyPairs.Key), KeyPairs.Value->AsBool())
1553 Если (Version >= LAUNCHERSERVICES_AUTOMATEDTESTS)
1555   Если (Version < LAUNCHERSERVICES_ADDUATCOMMANDS)
1557     Объявляет — const TArray<TSharedPtr<FJsonValue>>* Values = nullptr;
1558     Если (Object.TryGetArrayField(TEXT("AutomatedTests"), Values))
1560       Перебор — for (TSharedPtr<FJsonValue> Value : *Values)
1562         Объявляет — ILauncherProfileUATCommandRef UATCommand = CreateAutomatedTestInternal(TEXT(""), TEXT(""));
1563         Если (UATCommand->Load((*Value->AsObject().Get())))
1565           Вызывает AddUATCommandInternal(UATCommand)
1567         Иначе
1569           Вызывает UE_LOGF(LogLauncherProfile, Error, "cannot parse automated test")
1570           Возвращает false
1576   Записывает в AutomatedTestBuildPath значение Object.GetStringField(TEXT("AutomatedTestBuildPath"))
1577   Записывает в bWantAutomatedTestBuild значение Object.GetBoolField(TEXT("WantAutomatedTestBuild"))
1581 Если (Version >= LAUNCHERSERVICES_ADDUATCOMMANDS)
1583   Объявляет — const TArray<TSharedPtr<FJsonValue>>* Values = nullptr;
1584   Если (Object.TryGetArrayField(TEXT("UATCommands"), Values))
1586     Перебор — for (TSharedPtr<FJsonValue> Value : *Values)
1588       Объявляет — const FJsonObject& JsonObject = *Value->AsObject().Get();
1589       Объявляет — FString UATCommandType = JsonObject.GetStringField(TEXT("Type"));
1591       Объявляет — ILauncherProfileUATCommandPtr UATCommand = CreateUATCommandByTypeNameInternal(*UATCommandType, TEXT(""));
1592       Если (!UATCommand.IsValid())
1594         Вызывает UE_LOGF(LogLauncherProfile, Error, "unknown UAT command type: %ls", *UATCommandType)
1595         Возвращает false
1597       Иначе
1597         Если (UATCommand->Load(JsonObject))
1599           Вызывает AddUATCommandInternal(UATCommand.ToSharedRef())
1601         Иначе
1603           Вызывает UE_LOGF(LogLauncherProfile, Error, "cannot parse UAT command type: %ls", *UATCommandType)
1604           Возвращает false
1609   Если (Version >= LAUNCHERSERVICES_INNERBUILDCOOKRUN)
1611     Объявляет — TArray<ILauncherProfileBuildCookRunRef> BuildCookRunCommands = GetBuildCookRunCommands();
1612     Записывает в FirstBuildCookRun значение (BuildCookRunCommands.Num() > 0) ? BuildCookRunCommands[0].ToSharedPtr() : nullptr
1618 Записывает в FullProjectPath значение FPaths::ConvertRelativePathToFull(FPaths::RootDir(), ShareableProjectPath)
1621 Вызывает RefreshValidBuildTargets()
1622 Вызывает Validate()
1624 Возвращает true
```

<a id="sym-951214"></a>

## FLauncherProfile::SetDefaults

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1627 · function

```
void FLauncherProfile::SetDefaults()
```

AST · строки 1627–1684

```
1629 Записывает в ProjectSpecified значение false
1632 Если (FPaths::IsProjectFilePathSet())
1634   Записывает в FullProjectPath значение FPaths::GetProjectFilePath()
1636 Иначе
1636   Если (FGameProjectHelper::IsGameAvailable(FApp::GetProjectName()))
1638     Записывает в FullProjectPath значение FPaths::RootDir() / FApp::GetProjectName() / FApp::GetProjectName() + TEXT(".uproject")
1640   Иначе
1642     Записывает в FullProjectPath значение FString()
1645 Объявляет — FString RelativeProjectPath = FullProjectPath;
1646 Объявляет — bool bRelative = FPaths::MakePathRelativeTo(RelativeProjectPath, *FPaths::RootDir());
1648 Объявляет — bool bIsUnderUERoot = bRelative && !(RelativeProjectPath.StartsWith(FString("../"), ESearchCase::CaseSensitive));
1649 Если (bIsUnderUERoot)
1651   Записывает в ShareableProjectPath значение RelativeProjectPath
1653 Иначе
1655   Записывает в ShareableProjectPath значение FullProjectPath
1659 Записывает в ProjectSpecified значение !FullProjectPath.IsEmpty()
1662 Записывает в BuildUAT значение !FApp::GetEngineIsPromotedBuild() && !FApp::IsEngineInstalled()
1666 Записывает в StageBaseReleasePaks значение false
1668 Объявляет — ILauncherServicesModule& LauncherServicesModule = FModuleManager::GetModuleChecked<ILauncherServicesModule>(TEXT("LauncherServices"));
1669 Записывает в EditorExe значение LauncherServicesModule.GetExecutableForCommandlets()
1671 Записывает в bNotForLicensees значение false
1672 Записывает в bShouldUpdateFlash значение false
1674 Вызывает AutomatedTestBuildPath.Reset()
1675 Записывает в bWantAutomatedTestBuild значение false
1677 Вызывает UATCommands.Reset()
1678 Вызывает UATCommandValidation.Reset()
1679 Записывает в FirstBuildCookRun значение CreateBuildCookRunInternal(TEXT("FirstBuildCookRun"), TEXT(""))
1680 Вызывает AddUATCommandInternal(FirstBuildCookRun.ToSharedRef())
1682 Вызывает RefreshValidBuildTargets()
1683 Вызывает Validate()
```

<a id="sym-951215"></a>

## FLauncherProfile::SetBuildMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1686 · function

```
void FLauncherProfile::SetBuildMode(ELauncherProfileBuildModes::Type Mode)
```

AST с фрагментами · строки 1686–1690

```
1688 Вызывает check(FirstBuildCookRun.IsValid())
1689 Вызывает FirstBuildCookRun->SetBuildMode(Mode)
```

<a id="sym-951216"></a>

## FLauncherProfile::SetFastIterate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1692 · function

```
void FLauncherProfile::SetFastIterate(bool Enable)
```

AST с фрагментами · строки 1692–1696

```
1694 Вызывает check(FirstBuildCookRun.IsValid())
1695 Вызывает FirstBuildCookRun->SetFastIterate(Enable)
```

<a id="sym-951217"></a>

## FLauncherProfile::SetBuildUAT

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1698 · function

```
void FLauncherProfile::SetBuildUAT(bool Build)
```

AST · строки 1698–1706

```
1700 Если (BuildUAT != Build)
1702   Записывает в BuildUAT значение Build
1704   Вызывает Validate()
```

<a id="sym-951218"></a>

## FLauncherProfile::SetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1708 · function

```
void FLauncherProfile::SetAdditionalCommandLineParameters(const FString & Params)
```

AST с фрагментами · строки 1708–1712

```
1710 Вызывает check(FirstBuildCookRun.IsValid())
1711 Вызывает FirstBuildCookRun->SetAdditionalCommandLineParameters(Params)
```

<a id="sym-951219"></a>

## FLauncherProfile::SetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1714 · function

```
void FLauncherProfile::SetAdditionalTargetCommandLineParameters(const FString & Params,EBuildTargetType BuildTargetType)
```

AST с фрагментами · строки 1714–1718

```
1716 Вызывает check(FirstBuildCookRun.IsValid())
1717 Вызывает FirstBuildCookRun->SetAdditionalTargetCommandLineParameters(Params, BuildTargetType)
```

<a id="sym-951220"></a>

## FLauncherProfile::SetBuildConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1722 · function

```
void FLauncherProfile::SetBuildConfiguration(EBuildConfiguration Configuration)
```

AST с фрагментами · строки 1722–1726

```
1724 Вызывает check(FirstBuildCookRun.IsValid())
1725 Вызывает FirstBuildCookRun->SetBuildConfiguration(Configuration)
```

<a id="sym-951221"></a>

## FLauncherProfile::SetBuildTargetSpecified

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1728 · function

```
void FLauncherProfile::SetBuildTargetSpecified(bool Specified)
```

AST с фрагментами · строки 1728–1732

```
1730 Вызывает check(FirstBuildCookRun.IsValid())
1731 Вызывает FirstBuildCookRun->SetBuildTargetSpecified(Specified)
```

<a id="sym-951222"></a>

## FLauncherProfile::FallbackBuildTargetUpdated

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1734 · function

```
void FLauncherProfile::FallbackBuildTargetUpdated()
```

AST · строки 1734–1740

```
1736 Если (!HasBuildTargetSpecified())
1738   Вызывает Validate()
```

<a id="sym-951223"></a>

## FLauncherProfile::SetBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1743 · function

```
void FLauncherProfile::SetBuildTarget(const FString & TargetName)
```

AST с фрагментами · строки 1743–1758

```
1745 Операция — check(FirstBuildCookRun.IsValid()) TArray<FString> BuildTargets = FirstBuildCookRun->GetBuildTargets()
1748 Объявляет — FString BuildTargetName = (BuildTargets.Num() > 0) ? BuildTargets[0] : FString();
1749 Если (BuildTargetName != TargetName || BuildTargets.Num() > 1)
1751   Вызывает UE_CLOGF(BuildTargets.Num() > 0, LogTemp, Warning, "SetBuildTarget removed multiple targets - legacy project launcher?")
1753   Вызывает FirstBuildCookRun->ClearBuildTargets()
1754   Вызывает FirstBuildCookRun->AddBuildTarget(TargetName)
1756   Вызывает Validate()
```

<a id="sym-951224"></a>

## FLauncherProfile::SetCookConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1760 · function

```
void FLauncherProfile::SetCookConfiguration(EBuildConfiguration Configuration)
```

AST с фрагментами · строки 1760–1764

```
1762 Вызывает check(FirstBuildCookRun.IsValid())
1763 Вызывает FirstBuildCookRun->SetCookConfiguration(Configuration)
```

<a id="sym-951225"></a>

## FLauncherProfile::SetCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1766 · function

```
void FLauncherProfile::SetCookMode(ELauncherProfileCookModes::Type Mode)
```

AST с фрагментами · строки 1766–1770

```
1768 Вызывает check(FirstBuildCookRun.IsValid())
1769 Вызывает FirstBuildCookRun->SetCookMode(Mode)
```

<a id="sym-951226"></a>

## FLauncherProfile::SetCookOptions

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1772 · function

```
void FLauncherProfile::SetCookOptions(const FString & Options)
```

AST с фрагментами · строки 1772–1776

```
1774 Вызывает check(FirstBuildCookRun.IsValid())
1775 Вызывает FirstBuildCookRun->SetCookOptions(Options)
```

<a id="sym-951227"></a>

## FLauncherProfile::SetSkipCookingEditorContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1778 · function

```
void FLauncherProfile::SetSkipCookingEditorContent(const bool InSkipCookingEditorContent)
```

AST с фрагментами · строки 1778–1782

```
1780 Вызывает check(FirstBuildCookRun.IsValid())
1781 Вызывает FirstBuildCookRun->SetSkipCookingEditorContent(InSkipCookingEditorContent)
```

<a id="sym-951228"></a>

## FLauncherProfile::SetDeployWithUnrealPak

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1784 · function

```
void FLauncherProfile::SetDeployWithUnrealPak(bool UseUnrealPak)
```

AST с фрагментами · строки 1784–1788

```
1786 Вызывает check(FirstBuildCookRun.IsValid())
1787 Вызывает FirstBuildCookRun->SetDeployWithUnrealPak(UseUnrealPak)
```

<a id="sym-951229"></a>

## FLauncherProfile::SetGenerateChunks

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1790 · function

```
void FLauncherProfile::SetGenerateChunks(bool bInGenerateChunks)
```

AST с фрагментами · строки 1790–1794

```
1792 Вызывает check(FirstBuildCookRun.IsValid())
1793 Вызывает FirstBuildCookRun->SetGenerateChunks(bInGenerateChunks)
```

<a id="sym-951230"></a>

## FLauncherProfile::SetGenerateHttpChunkData

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1796 · function

```
void FLauncherProfile::SetGenerateHttpChunkData(bool bInGenerateHttpChunkData)
```

AST с фрагментами · строки 1796–1800

```
1798 Вызывает check(FirstBuildCookRun.IsValid())
1799 Вызывает FirstBuildCookRun->SetGenerateHttpChunkData(bInGenerateHttpChunkData)
```

<a id="sym-951231"></a>

## FLauncherProfile::SetHttpChunkDataDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1802 · function

```
void FLauncherProfile::SetHttpChunkDataDirectory(const FString & InHttpChunkDataDirectory)
```

AST с фрагментами · строки 1802–1806

```
1804 Вызывает check(FirstBuildCookRun.IsValid())
1805 Вызывает FirstBuildCookRun->SetHttpChunkDataDirectory(InHttpChunkDataDirectory)
```

<a id="sym-951232"></a>

## FLauncherProfile::SetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1808 · function

```
void FLauncherProfile::SetHttpChunkDataReleaseName(const FString & InHttpChunkDataReleaseName)
```

AST с фрагментами · строки 1808–1812

```
1810 Вызывает check(FirstBuildCookRun.IsValid())
1811 Вызывает FirstBuildCookRun->SetHttpChunkDataReleaseName(InHttpChunkDataReleaseName)
```

<a id="sym-951233"></a>

## FLauncherProfile::SetDeployedDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1814 · function

```
void FLauncherProfile::SetDeployedDeviceGroup(const ILauncherDeviceGroupPtr & DeviceGroup)
```

AST с фрагментами · строки 1814–1818

```
1816 Вызывает check(FirstBuildCookRun.IsValid())
1817 Вызывает FirstBuildCookRun->SetDeployedDeviceGroup(DeviceGroup)
```

<a id="sym-951234"></a>

## FLauncherProfile::OnIsCookFinished

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1820 · function

```
FIsCookFinishedDelegate & FLauncherProfile::OnIsCookFinished()
```

Границы Ctags · строки 1820–1823

```
1822 Возвращает IsCookFinishedDelegate
```

<a id="sym-951235"></a>

## FLauncherProfile::OnCookCanceled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1825 · function

```
FCookCanceledDelegate & FLauncherProfile::OnCookCanceled()
```

Границы Ctags · строки 1825–1828

```
1827 Возвращает CookCanceledDelegate
```

<a id="sym-951236"></a>

## FLauncherProfile::SetDeploymentMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1830 · function

```
void FLauncherProfile::SetDeploymentMode(ELauncherProfileDeploymentModes::Type Mode)
```

AST с фрагментами · строки 1830–1834

```
1832 Вызывает check(FirstBuildCookRun.IsValid())
1833 Вызывает FirstBuildCookRun->SetDeploymentMode(Mode)
```

<a id="sym-951237"></a>

## FLauncherProfile::SetForceClose

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1836 · function

```
void FLauncherProfile::SetForceClose(bool Close)
```

AST с фрагментами · строки 1836–1840

```
1838 Вызывает check(FirstBuildCookRun.IsValid())
1839 Вызывает FirstBuildCookRun->SetForceClose(Close)
```

<a id="sym-951238"></a>

## FLauncherProfile::SetHideFileServerWindow

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1842 · function

```
void FLauncherProfile::SetHideFileServerWindow(bool Hide)
```

AST с фрагментами · строки 1842–1846

```
1844 Вызывает check(FirstBuildCookRun.IsValid())
1845 Вызывает FirstBuildCookRun->SetHideFileServerWindow(Hide)
```

<a id="sym-951239"></a>

## FLauncherProfile::SetIncrementalCooking

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1848 · function

```
void FLauncherProfile::SetIncrementalCooking(bool Incremental)
```

AST с фрагментами · строки 1848–1852

```
1850 Вызывает check(FirstBuildCookRun.IsValid())
1851 Вызывает FirstBuildCookRun->SetIncrementalCooking(Incremental)
```

<a id="sym-951240"></a>

## FLauncherProfile::SetIncrementalCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1854 · function

```
void FLauncherProfile::SetIncrementalCookMode(ELauncherProfileIncrementalCookMode::Type Mode)
```

AST с фрагментами · строки 1854–1859

```
1856 Вызывает check(FirstBuildCookRun.IsValid())
1857 Объявляет — bool Incremental = (Mode != ELauncherProfileIncrementalCookMode::None);
1858 Вызывает FirstBuildCookRun->SetIncrementalCooking(Incremental)
```

<a id="sym-951241"></a>

## FLauncherProfile::SetIterateSharedCookedBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1862 · function

```
void FLauncherProfile::SetIterateSharedCookedBuild(bool SharedCookedBuild)
```

AST с фрагментами · строки 1862–1866

```
1864 Вызывает check(FirstBuildCookRun.IsValid())
1865 Вызывает FirstBuildCookRun->SetIterateSharedCookedBuild(SharedCookedBuild)
```

<a id="sym-951242"></a>

## FLauncherProfile::SetCompressed

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1868 · function

```
void FLauncherProfile::SetCompressed(bool Enabled)
```

AST с фрагментами · строки 1868–1872

```
1870 Вызывает check(FirstBuildCookRun.IsValid())
1871 Вызывает FirstBuildCookRun->SetCompressed(Enabled)
```

<a id="sym-951243"></a>

## FLauncherProfile::SetForDistribution

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1874 · function

```
void FLauncherProfile::SetForDistribution(bool Enabled)
```

AST с фрагментами · строки 1874–1878

```
1876 Вызывает check(FirstBuildCookRun.IsValid())
1877 Вызывает FirstBuildCookRun->SetForDistribution(Enabled)
```

<a id="sym-951244"></a>

## FLauncherProfile::SetEncryptingIniFiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1880 · function

```
void FLauncherProfile::SetEncryptingIniFiles(bool Enabled)
```

AST с фрагментами · строки 1880–1884

```
1882 Вызывает check(FirstBuildCookRun.IsValid())
1883 Вызывает FirstBuildCookRun->SetEncryptingIniFiles(Enabled)
```

<a id="sym-951245"></a>

## FLauncherProfile::SetIncrementalDeploying

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1886 · function

```
void FLauncherProfile::SetIncrementalDeploying(bool Incremental)
```

AST с фрагментами · строки 1886–1890

```
1888 Вызывает check(FirstBuildCookRun.IsValid())
1889 Вызывает FirstBuildCookRun->SetIncrementalDeploying(Incremental)
```

<a id="sym-951246"></a>

## FLauncherProfile::SetLaunchMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1892 · function

```
void FLauncherProfile::SetLaunchMode(ELauncherProfileLaunchModes::Type Mode)
```

AST с фрагментами · строки 1892–1896

```
1894 Вызывает check(FirstBuildCookRun.IsValid())
1895 Вызывает FirstBuildCookRun->SetLaunchMode(Mode)
```

<a id="sym-951247"></a>

## FLauncherProfile::SetName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1898 · function

```
void FLauncherProfile::SetName(const FString & NewName)
```

AST · строки 1898–1906

```
1900 Если (Name != NewName)
1902   Записывает в Name значение NewName
1904   Вызывает Validate()
```

<a id="sym-951248"></a>

## FLauncherProfile::SetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1908 · function

```
void FLauncherProfile::SetDescription(const FString & NewDescription)
```

AST · строки 1908–1916

```
1910 Если (Description != NewDescription)
1912   Записывает в Description значение NewDescription
1914   Вызывает Validate()
```

<a id="sym-951249"></a>

## FLauncherProfile::SetNotForLicensees

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1918 · function

```
void FLauncherProfile::SetNotForLicensees()
```

Выполняет присваивание bNotForLicensees из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1918–1921

```
1920 Записывает в bNotForLicensees значение true
```

<a id="sym-951250"></a>

## FLauncherProfile::SetPackagingMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1923 · function

```
void FLauncherProfile::SetPackagingMode(ELauncherProfilePackagingModes::Type Mode)
```

AST с фрагментами · строки 1923–1927

```
1925 Вызывает check(FirstBuildCookRun.IsValid())
1926 Вызывает FirstBuildCookRun->SetPackagingMode(Mode)
```

<a id="sym-951251"></a>

## FLauncherProfile::SetPackageDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1929 · function

```
void FLauncherProfile::SetPackageDirectory(const FString & Dir)
```

AST с фрагментами · строки 1929–1933

```
1931 Вызывает check(FirstBuildCookRun.IsValid())
1932 Вызывает FirstBuildCookRun->SetPackageDirectory(Dir)
```

<a id="sym-951252"></a>

## FLauncherProfile::SetArchive

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1935 · function

```
void FLauncherProfile::SetArchive(bool bInArchive)
```

AST с фрагментами · строки 1935–1939

```
1937 Вызывает check(FirstBuildCookRun.IsValid())
1938 Вызывает FirstBuildCookRun->SetArchive(bInArchive)
```

<a id="sym-951253"></a>

## FLauncherProfile::SetArchiveDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1941 · function

```
void FLauncherProfile::SetArchiveDirectory(const FString & Dir)
```

AST с фрагментами · строки 1941–1945

```
1943 Вызывает check(FirstBuildCookRun.IsValid())
1944 Вызывает FirstBuildCookRun->SetArchiveDirectory(Dir)
```

<a id="sym-951254"></a>

## FLauncherProfile::SetProjectSpecified

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1947 · function

```
void FLauncherProfile::SetProjectSpecified(bool Specified)
```

AST · строки 1947–1958

```
1949 Если (ProjectSpecified != Specified)
1951   Записывает в ProjectSpecified значение Specified
1953   Вызывает RefreshValidBuildTargets()
1954   Вызывает Validate()
1956   Вызывает ProjectChangedDelegate.Broadcast()
```

<a id="sym-951255"></a>

## FLauncherProfile::FallbackProjectUpdated

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1960 · function

```
void FLauncherProfile::FallbackProjectUpdated()
```

AST · строки 1960–1969

```
1962 Если (!HasProjectSpecified())
1964   Вызывает RefreshValidBuildTargets()
1965   Вызывает Validate()
1967   Вызывает ProjectChangedDelegate.Broadcast()
```

<a id="sym-951256"></a>

## FLauncherProfile::SetProjectPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 1971 · function

```
void FLauncherProfile::SetProjectPath(const FString & Path)
```

AST · строки 1971–2007

```
1973 Если (FullProjectPath != Path)
1975   Если (Path.IsEmpty())
1977     Записывает в FullProjectPath значение Path
1979   Иначе
1981     Записывает в FullProjectPath значение FPaths::ConvertRelativePathToFull(Path)
1983     Объявляет — FString RelativeProjectPath = Path;
1984     Объявляет — bool bRelative = FPaths::MakePathRelativeTo(RelativeProjectPath, *FPaths::RootDir());
1986     Объявляет — bool bIsUnderUERoot = bRelative && !(RelativeProjectPath.StartsWith(FString("../"), ESearchCase::CaseSensitive));
1987     Если (bIsUnderUERoot)
1989       Записывает в ShareableProjectPath значение RelativeProjectPath
1991     Иначе
1993       Записывает в ShareableProjectPath значение FullProjectPath
1997   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : GetBuildCookRunCommands())
1999     Вызывает BuildCookRun->ClearCookedMaps()
2002   Вызывает RefreshValidBuildTargets()
2003   Вызывает Validate()
2005   Вызывает ProjectChangedDelegate.Broadcast()
```

<a id="sym-951257"></a>

## FLauncherProfile::SetStreamingFileServer

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2009 · function

```
void FLauncherProfile::SetStreamingFileServer(bool Streaming)
```

AST с фрагментами · строки 2009–2013

```
2011 Вызывает check(FirstBuildCookRun.IsValid())
2012 Вызывает FirstBuildCookRun->SetStreamingFileServer(Streaming)
```

<a id="sym-951258"></a>

## FLauncherProfile::SetIncludePrerequisites

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2015 · function

```
void FLauncherProfile::SetIncludePrerequisites(bool InValue)
```

AST с фрагментами · строки 2015–2019

```
2017 Вызывает check(FirstBuildCookRun.IsValid())
2018 Вызывает FirstBuildCookRun->SetIncludePrerequisites(InValue)
```

<a id="sym-951259"></a>

## FLauncherProfile::SetTimeout

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2021 · function

```
void FLauncherProfile::SetTimeout(uint32 InTime)
```

AST с фрагментами · строки 2021–2025

```
2023 Вызывает check(FirstBuildCookRun.IsValid())
2024 Вызывает FirstBuildCookRun->SetTimeout(InTime)
```

<a id="sym-951260"></a>

## FLauncherProfile::SetUnversionedCooking

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2027 · function

```
void FLauncherProfile::SetUnversionedCooking(bool Unversioned)
```

AST с фрагментами · строки 2027–2031

```
2029 Вызывает check(FirstBuildCookRun.IsValid())
2030 Вызывает FirstBuildCookRun->SetUnversionedCooking(Unversioned)
```

<a id="sym-951261"></a>

## FLauncherProfile::SetGeneratePatch

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2033 · function

```
void FLauncherProfile::SetGeneratePatch(bool InGeneratePatch)
```

AST с фрагментами · строки 2033–2037

```
2035 Вызывает check(FirstBuildCookRun.IsValid())
2036 Вызывает FirstBuildCookRun->SetGeneratePatch(InGeneratePatch)
```

<a id="sym-951262"></a>

## FLauncherProfile::SetAddPatchLevel

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2039 · function

```
void FLauncherProfile::SetAddPatchLevel(bool InAddPatchLevel)
```

AST с фрагментами · строки 2039–2043

```
2041 Вызывает check(FirstBuildCookRun.IsValid())
2042 Вызывает FirstBuildCookRun->SetAddPatchLevel(InAddPatchLevel)
```

<a id="sym-951263"></a>

## FLauncherProfile::SetStageBaseReleasePaks

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2045 · function

```
void FLauncherProfile::SetStageBaseReleasePaks(bool InStageBaseReleasePaks)
```

Выполняет присваивание StageBaseReleasePaks из InStageBaseReleasePaks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2045–2048

```
2047 Записывает в StageBaseReleasePaks значение InStageBaseReleasePaks
```

<a id="sym-951264"></a>

## FLauncherProfile::SupportsEngineMaps

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2050 · function

```
bool FLauncherProfile::SupportsEngineMaps() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2050–2053

```
2052 Возвращает false
```

<a id="sym-951265"></a>

## FLauncherProfile::OnProjectChanged

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2055 · function

```
FOnProfileProjectChanged & FLauncherProfile::OnProjectChanged()
```

Границы Ctags · строки 2055–2058

```
2057 Возвращает ProjectChangedDelegate
```

<a id="sym-951266"></a>

## FLauncherProfile::OnBuildTargetOptionsChanged

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2060 · function

```
FOnProfileBuildTargetOptionsChanged & FLauncherProfile::OnBuildTargetOptionsChanged()
```

Границы Ctags · строки 2060–2063

```
2062 Возвращает BuildTargetOptionsChangedDelegate
```

<a id="sym-951267"></a>

## FLauncherProfile::OnCustomValidation

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2065 · function

```
FOnProfileCustomValidation & FLauncherProfile::OnCustomValidation()
```

Границы Ctags · строки 2065–2068

```
2067 Возвращает CustomValidationDelegate
```

<a id="sym-951268"></a>

## FLauncherProfile::OnCustomUATCommandValidation

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2070 · function

```
FOnProfileCustomUATCommandValidation & FLauncherProfile::OnCustomUATCommandValidation()
```

Границы Ctags · строки 2070–2073

```
2072 Возвращает CustomUATCommandValidationDelegate
```

<a id="sym-951269"></a>

## FLauncherProfile::SetEditorExe

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2075 · function

```
void FLauncherProfile::SetEditorExe(const FString & InEditorExe)
```

Выполняет присваивание EditorExe из InEditorExe. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2075–2078

```
2077 Записывает в EditorExe значение InEditorExe
```

<a id="sym-951270"></a>

## FLauncherProfile::GetEditorExe

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2080 · function

```
FString FLauncherProfile::GetEditorExe() const
```

AST · строки 2080–2083

```
2082 Возвращает EditorExe
```

<a id="sym-951271"></a>

## FLauncherProfile::SetUseIoStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2085 · function

```
void FLauncherProfile::SetUseIoStore(bool bInUseIoStore)
```

AST с фрагментами · строки 2085–2089

```
2087 Вызывает check(FirstBuildCookRun.IsValid())
2088 Вызывает FirstBuildCookRun->SetUseIoStore(bInUseIoStore)
```

<a id="sym-951272"></a>

## FLauncherProfile::IsUsingIoStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2091 · function

```
bool FLauncherProfile::IsUsingIoStore() const
```

AST с фрагментами · строки 2091–2095

```
2093 Вызывает check(FirstBuildCookRun.IsValid())
2094 Возвращает FirstBuildCookRun->IsUsingIoStore()
```

<a id="sym-951273"></a>

## FLauncherProfile::SetUseZenStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2097 · function

```
void FLauncherProfile::SetUseZenStore(bool bInUseZenStore)
```

AST с фрагментами · строки 2097–2101

```
2099 Вызывает check(FirstBuildCookRun.IsValid())
2100 Вызывает FirstBuildCookRun->SetUseZenStore(bInUseZenStore)
```

<a id="sym-951274"></a>

## FLauncherProfile::IsUsingZenStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2103 · function

```
bool FLauncherProfile::IsUsingZenStore() const
```

AST с фрагментами · строки 2103–2107

```
2105 Вызывает check(FirstBuildCookRun.IsValid())
2106 Возвращает FirstBuildCookRun->IsUsingZenStore()
```

<a id="sym-951275"></a>

## FLauncherProfile::GetZenSnapshot

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2109 · prototype

```
int32 FLauncherProfile::GetZenSnapshot()
```

[Разбор связанной реализации](symbols-0952.md#sym-951084)

<a id="sym-951276"></a>

## FLauncherProfile::SetImportingZenSnapshot

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2111 · function

```
void FLauncherProfile::SetImportingZenSnapshot(bool Import)
```

AST с фрагментами · строки 2111–2115

```
2113 Вызывает check(FirstBuildCookRun.IsValid())
2114 Вызывает FirstBuildCookRun->SetImportingZenSnapshot(Import)
```

<a id="sym-951277"></a>

## FLauncherProfile::IsImportingZenSnapshot

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2117 · function

```
bool FLauncherProfile::IsImportingZenSnapshot() const
```

AST с фрагментами · строки 2117–2121

```
2119 Вызывает check(FirstBuildCookRun.IsValid())
2120 Возвращает FirstBuildCookRun->IsImportingZenSnapshot()
```

<a id="sym-951278"></a>

## FLauncherProfile::SetUseZenPakStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2123 · function

```
void FLauncherProfile::SetUseZenPakStreaming(bool UseZenPakStreaming)
```

AST с фрагментами · строки 2123–2127

```
2125 Вызывает check(FirstBuildCookRun.IsValid())
2126 Вызывает FirstBuildCookRun->SetUseZenPakStreaming(UseZenPakStreaming)
```

<a id="sym-951279"></a>

## FLauncherProfile::IsUsingZenPakStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2129 · function

```
bool FLauncherProfile::IsUsingZenPakStreaming() const
```

AST с фрагментами · строки 2129–2133

```
2131 Вызывает check(FirstBuildCookRun.IsValid())
2132 Возвращает FirstBuildCookRun->IsUsingZenPakStreaming()
```

<a id="sym-951280"></a>

## FLauncherProfile::SetZenPakStreamingPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2135 · function

```
void FLauncherProfile::SetZenPakStreamingPath(const FString & Path)
```

AST с фрагментами · строки 2135–2139

```
2137 Вызывает check(FirstBuildCookRun.IsValid())
2138 Вызывает FirstBuildCookRun->SetZenPakStreamingPath(Path)
```

<a id="sym-951281"></a>

## FLauncherProfile::GetZenPakStreamingPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2141 · function

```
FString FLauncherProfile::GetZenPakStreamingPath() const
```

AST с фрагментами · строки 2141–2145

```
2143 Вызывает check(FirstBuildCookRun.IsValid())
2144 Возвращает FirstBuildCookRun->GetZenPakStreamingPath()
```

<a id="sym-951282"></a>

## FLauncherProfile::SetShouldUpdateDeviceFlash

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2147 · function

```
void FLauncherProfile::SetShouldUpdateDeviceFlash(bool bInShouldUpdateFlash)
```

Выполняет присваивание bShouldUpdateFlash из bInShouldUpdateFlash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2147–2150

```
2149 Записывает в bShouldUpdateFlash значение bInShouldUpdateFlash
```

<a id="sym-951283"></a>

## FLauncherProfile::ShouldUpdateDeviceFlash

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2155 · function

```
bool FLauncherProfile::ShouldUpdateDeviceFlash() const
```

AST · строки 2155–2158

```
2157 Возвращает bShouldUpdateFlash
```

<a id="sym-951284"></a>

## FLauncherProfile::SetDeviceIsASimulator

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2160 · function

```
void FLauncherProfile::SetDeviceIsASimulator(bool bInIsDeviceASimualtor)
```

AST с фрагментами · строки 2160–2164

```
2162 Вызывает check(FirstBuildCookRun.IsValid())
2163 Вызывает FirstBuildCookRun->SetDeviceIsASimulator(bInIsDeviceASimualtor)
```

<a id="sym-951285"></a>

## FLauncherProfile::IsDeviceASimulator

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2169 · function

```
bool FLauncherProfile::IsDeviceASimulator() const
```

AST с фрагментами · строки 2169–2173

```
2171 Вызывает check(FirstBuildCookRun.IsValid())
2172 Возвращает FirstBuildCookRun->IsDeviceASimulator()
```

<a id="sym-951286"></a>

## FLauncherProfile::SetMakeBinaryConfig

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2175 · function

```
void FLauncherProfile::SetMakeBinaryConfig(bool bInMakeBinaryConfig)
```

AST с фрагментами · строки 2175–2179

```
2177 Вызывает check(FirstBuildCookRun.IsValid())
2178 Вызывает FirstBuildCookRun->SetMakeBinaryConfig(bInMakeBinaryConfig)
```

<a id="sym-951287"></a>

## FLauncherProfile::MakeBinaryConfig

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2181 · function

```
bool FLauncherProfile::MakeBinaryConfig() const
```

AST с фрагментами · строки 2181–2185

```
2183 Вызывает check(FirstBuildCookRun.IsValid())
2184 Возвращает FirstBuildCookRun->MakeBinaryConfig()
```

<a id="sym-951288"></a>

## FLauncherProfile::GetExplicitBuildTargetNames

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2187 · function

```
TArray<FString> FLauncherProfile::GetExplicitBuildTargetNames() const
```

AST · строки 2187–2190

```
2189 Возвращает ExplictBuildTargetNames
```

<a id="sym-951289"></a>

## FLauncherProfile::RequiresExplicitBuildTargetName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2192 · function

```
bool FLauncherProfile::RequiresExplicitBuildTargetName() const
```

AST · строки 2192–2195

```
2194 Возвращает ExplictBuildTargetNames.Num() > 0
```

<a id="sym-951290"></a>

## FLauncherProfile::SetClientArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2197 · function

```
void FLauncherProfile::SetClientArchitectures(const TArray<FString> & InArchitectures)
```

AST с фрагментами · строки 2197–2201

```
2199 Вызывает check(FirstBuildCookRun.IsValid())
2200 Вызывает FirstBuildCookRun->SetClientArchitectures(InArchitectures)
```

<a id="sym-951291"></a>

## FLauncherProfile::GetClientArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2203 · function

```
const TArray<FString> & FLauncherProfile::GetClientArchitectures() const
```

Границы Ctags с фрагментами · строки 2203–2207

```
2205 Вызывает check(FirstBuildCookRun.IsValid())
2206 Возвращает FirstBuildCookRun->GetClientArchitectures()
```

<a id="sym-951292"></a>

## FLauncherProfile::SetServerArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2209 · function

```
void FLauncherProfile::SetServerArchitectures(const TArray<FString> & InArchitectures)
```

AST с фрагментами · строки 2209–2213

```
2211 Вызывает check(FirstBuildCookRun.IsValid())
2212 Вызывает FirstBuildCookRun->SetServerArchitectures(InArchitectures)
```

<a id="sym-951293"></a>

## FLauncherProfile::GetServerArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2215 · function

```
const TArray<FString> & FLauncherProfile::GetServerArchitectures() const
```

Границы Ctags с фрагментами · строки 2215–2219

```
2217 Вызывает check(FirstBuildCookRun.IsValid())
2218 Возвращает FirstBuildCookRun->GetServerArchitectures()
```

<a id="sym-951294"></a>

## FLauncherProfile::SetEditorArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2221 · function

```
void FLauncherProfile::SetEditorArchitectures(const TArray<FString> & InArchitectures)
```

AST с фрагментами · строки 2221–2225

```
2223 Вызывает check(FirstBuildCookRun.IsValid())
2224 Вызывает FirstBuildCookRun->SetEditorArchitectures(InArchitectures)
```

<a id="sym-951295"></a>

## FLauncherProfile::GetEditorArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2227 · function

```
const TArray<FString> & FLauncherProfile::GetEditorArchitectures() const
```

Границы Ctags с фрагментами · строки 2227–2231

```
2229 Вызывает check(FirstBuildCookRun.IsValid())
2230 Возвращает FirstBuildCookRun->GetEditorArchitectures()
```

<a id="sym-951296"></a>

## FLauncherProfile::GetCustomStringProperties

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2233 · function

```
TMap<FString,FString> & FLauncherProfile::GetCustomStringProperties()
```

Границы Ctags · строки 2233–2236

```
2235 Возвращает CustomStringProperties
```

<a id="sym-951297"></a>

## FLauncherProfile::GetCustomBoolProperties

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2238 · function

```
TMap<FString,bool> & FLauncherProfile::GetCustomBoolProperties()
```

Границы Ctags · строки 2238–2241

```
2240 Возвращает CustomBoolProperties
```

<a id="sym-951298"></a>

## FLauncherProfile::GetAutomatedTests

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2243 · function

```
const TArray<ILauncherProfileAutomatedTestRef> FLauncherProfile::GetAutomatedTests() const
```

AST · строки 2243–2256

```
2245 Объявляет — TArray<ILauncherProfileAutomatedTestRef> AutomatedTests;
2246 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
2248   Объявляет — ILauncherProfileAutomatedTestPtr AutomatedTest = UATCommand->AsAutomatedTest();
2249   Если (AutomatedTest)
2251     Вызывает AutomatedTests.Add(AutomatedTest.ToSharedRef())
2255 Возвращает MoveTemp(AutomatedTests)
```

<a id="sym-951299"></a>

## FLauncherProfile::GetAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2258 · function

```
ILauncherProfileAutomatedTestPtr FLauncherProfile::GetAutomatedTest(const TCHAR * InternalName) const
```

AST · строки 2258–2262

```
2260 Объявляет — ILauncherProfileUATCommandPtr UATCommand = GetUATCommand(InternalName);
2261 Возвращает UATCommand ? UATCommand->AsAutomatedTest() : nullptr
```

<a id="sym-951300"></a>

## FLauncherProfile::FindOrAddAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2264 · function

```
ILauncherProfileAutomatedTestRef FLauncherProfile::FindOrAddAutomatedTest(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

AST · строки 2264–2283

```
2267 Объявляет — FString UniqueName;
2268 Если (InternalName == nullptr)
2270   Записывает в UniqueName значение GetUniqueUATCommandName( UserTypeName ? UserTypeName : TEXT("CustomAutomatedTest"))
2271   Записывает в InternalName значение UniqueName.GetCharArray().GetData()
2274 Объявляет — ILauncherProfileAutomatedTestPtr AutomatedTest = GetAutomatedTest(InternalName);
2275 Если (AutomatedTest == nullptr)
2277   Записывает в AutomatedTest значение CreateAutomatedTestInternal(InternalName, UserTypeName)
2278   Вызывает AddUATCommandInternal(AutomatedTest.ToSharedRef())
2279   Вызывает UATCommandAdded.Broadcast(AutomatedTest.ToSharedRef())
2282 Возвращает AutomatedTest.ToSharedRef()
```

<a id="sym-951301"></a>

## FLauncherProfile::RemoveAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2285 · function

```
void FLauncherProfile::RemoveAutomatedTest(const TCHAR * InternalName)
```

Передаёт управление RemoveUATCommand с аргументами InternalName. Сам вызов записан как отдельная инструкция.

AST · строки 2285–2288

```
2287 Вызывает RemoveUATCommand(InternalName)
```

<a id="sym-951302"></a>

## FLauncherProfile::SetAutomatedTestBuildPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2290 · function

```
void FLauncherProfile::SetAutomatedTestBuildPath(const FString & InAutomatedTestBuildPath)
```

Выполняет присваивание AutomatedTestBuildPath из InAutomatedTestBuildPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2290–2293

```
2292 Записывает в AutomatedTestBuildPath значение InAutomatedTestBuildPath
```

<a id="sym-951303"></a>

## FLauncherProfile::GetAutomatedTestBuildPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2294 · function

```
const FString & FLauncherProfile::GetAutomatedTestBuildPath() const
```

Границы Ctags · строки 2294–2297

```
2296 Возвращает AutomatedTestBuildPath
```

<a id="sym-951304"></a>

## FLauncherProfile::SetIsUsingAutomatedTestBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2299 · function

```
void FLauncherProfile::SetIsUsingAutomatedTestBuild(bool bInWantAutomatedTestBuild)
```

Выполняет присваивание bWantAutomatedTestBuild из bInWantAutomatedTestBuild. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2299–2302

```
2301 Записывает в bWantAutomatedTestBuild значение bInWantAutomatedTestBuild
```

<a id="sym-951305"></a>

## FLauncherProfile::IsUsingAutomatedTestBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2303 · function

```
bool FLauncherProfile::IsUsingAutomatedTestBuild() const
```

AST · строки 2303–2306

```
2305 Возвращает bWantAutomatedTestBuild
```

<a id="sym-951306"></a>

## FLauncherProfile::GetBuildCookRunCommands

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2312 · function

```
const TArray<ILauncherProfileBuildCookRunRef> FLauncherProfile::GetBuildCookRunCommands() const
```

AST · строки 2312–2326

```
2314 Объявляет — TArray<ILauncherProfileBuildCookRunRef> BuildCookRuns;
2315 Перебор — for (const ILauncherProfileUATCommandRef& UATCommand : UATCommands)
2317   Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun();
2318   Если (BuildCookRun)
2320     Вызывает BuildCookRuns.Add(BuildCookRun.ToSharedRef())
2324 Возвращает MoveTemp(BuildCookRuns)
```

<a id="sym-951307"></a>

## FLauncherProfile::GetBuildCookRunCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2328 · function

```
ILauncherProfileBuildCookRunPtr FLauncherProfile::GetBuildCookRunCommand(const TCHAR * InternalName) const
```

AST · строки 2328–2332

```
2330 Объявляет — ILauncherProfileUATCommandPtr UATCommand = GetUATCommand(InternalName);
2331 Возвращает UATCommand ? UATCommand->AsBuildCookRun() : nullptr
```

<a id="sym-951308"></a>

## FLauncherProfile::FindOrAddBuildCookRunCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2334 · function

```
ILauncherProfileBuildCookRunRef FLauncherProfile::FindOrAddBuildCookRunCommand(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

AST · строки 2334–2361

```
2337 Объявляет — FString UniqueName;
2338 Если (InternalName == nullptr)
2340   Записывает в UniqueName значение GetUniqueUATCommandName(UserTypeName ? UserTypeName : TEXT("CustomBuildCookRun"))
2341   Записывает в InternalName значение UniqueName.GetCharArray().GetData()
2345 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = GetBuildCookRunCommand(InternalName);
2346 Если (BuildCookRun == nullptr)
2348   Записывает в BuildCookRun значение CreateBuildCookRunInternal(InternalName, UserTypeName)
2349   Вызывает BuildCookRun->SetDeployedDeviceGroup(LauncherProfileManager->AddNewDeviceGroup())
2351   Если (!FirstBuildCookRun.IsValid())
2353     Записывает в FirstBuildCookRun значение BuildCookRun
2356   Вызывает AddUATCommandInternal(BuildCookRun.ToSharedRef())
2357   Вызывает UATCommandAdded.Broadcast(BuildCookRun.ToSharedRef())
2360 Возвращает BuildCookRun.ToSharedRef()
```

<a id="sym-951309"></a>

## FLauncherProfile::GetUATCommands

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2365 · function

```
const TArray<ILauncherProfileUATCommandRef> & FLauncherProfile::GetUATCommands() const
```

Границы Ctags · строки 2365–2368

```
2367 Возвращает UATCommands
```

<a id="sym-951310"></a>

## FLauncherProfile::GetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2370 · function

```
ILauncherProfileUATCommandPtr FLauncherProfile::GetUATCommand(const TCHAR * InternalName) const
```

AST · строки 2370–2379

```
2372 Объявляет — const ILauncherProfileUATCommandRef* CommandPtr = UATCommands.FindByPredicate([InternalName]( const ILauncherProfileUATCommandRef& Test ) { return FCString::Stricmp( InternalName, Test->GetInternalName()) == 0; });
2377 Возвращает CommandPtr ? CommandPtr->ToSharedPtr() : nullptr
```

<a id="sym-951311"></a>

## FLauncherProfile::GetUATCommand::__anon8a12efd50102

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2373 · function

```
FLauncherProfile::GetUATCommand::__anon8a12efd50102( const ILauncherProfileUATCommandRef& Test )
```

Лямбда AST · строки 2373–2375

```
2372 Захват лямбды — [InternalName]
2374 Возвращает FCString::Stricmp( InternalName, Test->GetInternalName()) == 0
```

<a id="sym-951312"></a>

## FLauncherProfile::FindOrAddUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2381 · function

```
ILauncherProfileUATCommandRef FLauncherProfile::FindOrAddUATCommand(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

AST · строки 2381–2402

```
2384 Объявляет — FString UniqueName;
2385 Если (InternalName == nullptr)
2387   Записывает в UniqueName значение GetUniqueUATCommandName( UserTypeName ? UserTypeName : TEXT("CustomUATCommand"))
2388   Записывает в InternalName значение UniqueName.GetCharArray().GetData()
2391 Объявляет — ILauncherProfileUATCommandPtr UATCommand = GetUATCommand(InternalName);
2392 Если (UATCommand == nullptr)
2394   Записывает в UATCommand значение CreateUATCommandInternal(InternalName, UserTypeName)
2396   Вызывает AddUATCommandInternal(UATCommand.ToSharedRef())
2397   Вызывает UATCommandAdded.Broadcast(UATCommand.ToSharedRef())
2401 Возвращает UATCommand.ToSharedRef()
```

<a id="sym-951313"></a>

## FLauncherProfile::RemoveUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2404 · function

```
void FLauncherProfile::RemoveUATCommand(const TCHAR * InternalName)
```

AST · строки 2404–2420

```
2406 Объявляет — ILauncherProfileUATCommandPtr UATCommand = GetUATCommand(InternalName);
2407 Если (UATCommand != nullptr)
2409   Вызывает UATCommandRemoved.Broadcast(UATCommand.ToSharedRef())
2410   Вызывает UATCommandValidation.Remove(UATCommand)
2411   Вызывает UATCommands.Remove(UATCommand.ToSharedRef())
2414   Если (UATCommand == FirstBuildCookRun)
2416     Объявляет — TArray<ILauncherProfileBuildCookRunRef> BuildCookRunCommands = GetBuildCookRunCommands();
2417     Записывает в FirstBuildCookRun значение (BuildCookRunCommands.Num() > 0) ? BuildCookRunCommands[0].ToSharedPtr() : nullptr
```

<a id="sym-951314"></a>

## FLauncherProfile::OnUATCommandAdded

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2422 · function

```
FOnLauncherProfileUATCommandChanged & FLauncherProfile::OnUATCommandAdded()
```

Границы Ctags · строки 2422–2425

```
2424 Возвращает UATCommandAdded
```

<a id="sym-951315"></a>

## FLauncherProfile::OnUATCommandRemoved

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2427 · function

```
FOnLauncherProfileUATCommandChanged & FLauncherProfile::OnUATCommandRemoved()
```

Границы Ctags · строки 2427–2430

```
2429 Возвращает UATCommandRemoved
```

<a id="sym-951316"></a>

## FLauncherProfile::GetBuildTargets

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2437 · function

```
TArray<FString> FLauncherProfile::GetBuildTargets() const
```

AST с фрагментами · строки 2437–2441

```
2439 Вызывает check(FirstBuildCookRun.IsValid())
2440 Возвращает FirstBuildCookRun->GetBuildTargets()
```

<a id="sym-951317"></a>

## FLauncherProfile::AddBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2443 · function

```
void FLauncherProfile::AddBuildTarget(const FString & InBuildTarget)
```

AST с фрагментами · строки 2443–2448

```
2445 Вызывает check(FirstBuildCookRun.IsValid())
2446 Вызывает FirstBuildCookRun->AddBuildTarget(InBuildTarget)
2447 Вызывает Validate()
```

<a id="sym-951318"></a>

## FLauncherProfile::RemoveBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2450 · function

```
void FLauncherProfile::RemoveBuildTarget(const FString & InBuildTarget)
```

AST с фрагментами · строки 2450–2455

```
2452 Вызывает check(FirstBuildCookRun.IsValid())
2453 Вызывает FirstBuildCookRun->RemoveBuildTarget(InBuildTarget)
2454 Вызывает Validate()
```

<a id="sym-951319"></a>

## FLauncherProfile::ClearBuildTargets

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2457 · function

```
void FLauncherProfile::ClearBuildTargets()
```

AST с фрагментами · строки 2457–2462

```
2459 Вызывает check(FirstBuildCookRun.IsValid())
2460 Вызывает FirstBuildCookRun->ClearBuildTargets()
2461 Вызывает Validate()
```

<a id="sym-951320"></a>

## FLauncherProfile::SupportsLegacyProjectLauncher

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2465 · function

```
bool FLauncherProfile::SupportsLegacyProjectLauncher() const
```

AST · строки 2465–2468

```
2467 Возвращает FirstBuildCookRun.IsValid() && UATCommands.Num() == 1
```

<a id="sym-951321"></a>

## FLauncherProfile::GetFirstBuildCookRun

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2470 · function

```
ILauncherProfileBuildCookRunPtr FLauncherProfile::GetFirstBuildCookRun() const
```

AST · строки 2470–2473

```
2472 Возвращает FirstBuildCookRun
```

<a id="sym-951322"></a>

## FLauncherProfile::Validate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2487 · function

```
void FLauncherProfile::Validate()
```

AST · строки 2487–2520

```
2489 Вызывает ProfileValidation.Reset()
2490 Вызывает RefreshCustomWarningsAndErrors(nullptr)
2492 Объявляет — TArray<ILauncherProfileBuildCookRunRef> BuildCookRuns = GetBuildCookRunCommands();
2495 Если (GetProjectPath().IsEmpty())
2497   Вызывает ProfileValidation.Errors.Add(ELauncherProfileValidationErrors::NoProjectSelected)
2501 Объявляет — bool bHasActiveBuildCookRun = false;
2502 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : BuildCookRuns)
2504   Обновляет bHasActiveBuildCookRun операцией |= с BuildCookRun->IsEnabled()
2506 Перебор — for (const ILauncherProfileAutomatedTestRef& AutomatedTest : GetAutomatedTests())
2508   Если (!bHasActiveBuildCookRun && AutomatedTest->IsEnabled())
2510     Вызывает ProfileValidation.Errors.Add(ELauncherProfileValidationErrors::AutomatedTestRequiredBuildCookRun)
2511     Выходит из ближайшего цикла или switch — break;
2516 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : BuildCookRuns)
2518   Вызывает Validate(BuildCookRun)
```

<a id="sym-951323"></a>

## FLauncherProfile::Validate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2522 · function

```
void FLauncherProfile::Validate(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 2522–2695

```
2524 Если (!UATCommandValidation.Contains(BuildCookRun.ToSharedPtr()))
2526   Завершает вызов без значения
2529 Объявляет — FValidationData& ValidationData = UATCommandValidation.FindChecked(BuildCookRun.ToSharedPtr());
2530 Вызывает ValidationData.Reset()
2533 Если (BuildCookRun == FirstBuildCookRun)
2535   Записывает в ValidationData.Errors значение ProfileValidation.Errors
2539 Если (!BuildCookRun->IsEnabled())
2541   Завершает вызов без значения
2545 Если (BuildCookRun->GetBuildConfiguration() == EBuildConfiguration::Unknown)
2547   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoBuildConfigurationSelected)
2551 Если ((BuildCookRun->GetCookMode() == ELauncherProfileCookModes::ByTheBook) && (BuildCookRun->GetCookedPlatforms().Num() == 0))
2553   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoPlatformSelected)
2557 Если ((BuildCookRun->GetCookMode() == ELauncherProfileCookModes::ByTheBook) && (BuildCookRun->GetCookedCultures().Num() == 0))
2559   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoCookedCulturesSelected)
2563 Если ((BuildCookRun->GetDeploymentMode() == ELauncherProfileDeploymentModes::CopyToDevice) && !BuildCookRun->GetDeployedDeviceGroup(false).IsValid())
2565   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::DeployedDeviceGroupRequired)
2569 Если ((BuildCookRun->GetDeploymentMode() == ELauncherProfileDeploymentModes::CopyToDevice) && ((BuildCookRun->GetCookMode() != ELauncherProfileCookModes::ByTheBook)&&(BuildCookRun->GetCookMode()!=ELauncherProfileCookModes::ByTheBookInEditor)) && !BuildCookRun->IsUsingZenPakStreaming() && !BuildCookRun->IsUsingZenStreaming() && !BuildCookRun->IsUsingPreStagedBuild())
2571   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::CopyToDeviceRequiresCookByTheBook)
2575 Если ((BuildCookRun->GetDeploymentMode() == ELauncherProfileDeploymentModes::CopyRepository) && (BuildCookRun->GetPackageDirectory() == TEXT("")))
2577   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoPackageDirectorySpecified)
2581 Если (BuildCookRun->GetLaunchMode() == ELauncherProfileLaunchModes::CustomRoles)
2583   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::CustomRolesNotSupportedYet)
2587 Если (BuildCookRun->GetLaunchMode() == ELauncherProfileLaunchModes::CustomRoles)
2589   Цикл — for (int32 RoleIndex = 0; RoleIndex < BuildCookRun->GetLaunchRoles().Num(); ++RoleIndex)
2591     Если (BuildCookRun->GetLaunchRoles()[RoleIndex]->GetAssignedDevice().IsEmpty())
2593       Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoLaunchRoleDeviceAssigned)
2595       Выходит из ближайшего цикла или switch — break;
2601 Если (BuildCookRun->IsUsingZenPakStreaming() && (BuildCookRun->GetLaunchMode() == ELauncherProfileLaunchModes::DoNotLaunch || BuildCookRun->GetDeploymentMode() != ELauncherProfileDeploymentModes::CopyToDevice))
2603   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch)
2606 Объявляет — bool bLegacyIterative = false;
2607 Вызывает GConfig->GetBool(TEXT("CookSettings"), TEXT("LegacyIterative"), bLegacyIterative, GEditorIni)
2609 Если (BuildCookRun->IsCookingUnversioned() && bLegacyIterative && BuildCookRun->IsCookingIncrementally() && ((BuildCookRun->GetCookMode() == ELauncherProfileCookModes::ByTheBook) || (BuildCookRun->GetCookMode() == ELauncherProfileCookModes::ByTheBookInEditor)))
2611   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::UnversionedAndIncremental)
2615 Если ( (BuildCookRun->IsGeneratingPatch() || BuildCookRun->ShouldAddPatchLevel()) && (BuildCookRun->GetCookMode() != ELauncherProfileCookModes::ByTheBook) )
2617   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::GeneratingPatchesCanOnlyRunFromByTheBookCookMode)
2620 Если (BuildCookRun->ShouldAddPatchLevel() && !BuildCookRun->IsGeneratingPatch() )
2622   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::GeneratingMultiLevelPatchesRequiresGeneratePatch)
2625 Если (ShouldStageBaseReleasePaks() && BuildCookRun->GetBasedOnReleaseVersionName().IsEmpty())
2627   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::StagingBaseReleasePaksWithoutABaseReleaseVersion)
2630 Если ( BuildCookRun->IsGeneratingChunks() && (BuildCookRun->GetCookMode() != ELauncherProfileCookModes::ByTheBook) )
2632   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::GeneratingChunksRequiresCookByTheBook)
2635 Если (BuildCookRun->IsGeneratingChunks() && !BuildCookRun->IsPackingWithUnrealPak())
2637   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::GeneratingChunksRequiresUnrealPak)
2640 Если (BuildCookRun->IsGenerateHttpChunkData() && !BuildCookRun->IsGeneratingChunks() && !BuildCookRun->IsCreatingDLC())
2642   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::GeneratingHttpChunkDataRequiresGeneratingChunks)
2645 Если (BuildCookRun->IsGenerateHttpChunkData() && (BuildCookRun->GetHttpChunkDataReleaseName().IsEmpty() || !FPaths::DirectoryExists(*BuildCookRun->GetHttpChunkDataDirectory())))
2647   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::GeneratingHttpChunkDataRequiresValidDirectoryAndName)
2651 Если (BuildCookRun->GetLaunchMode() != ELauncherProfileLaunchModes::DoNotLaunch && BuildCookRun->GetCookMode() != ELauncherProfileCookModes::OnTheFly && BuildCookRun->GetCookMode() != ELauncherProfileCookModes::OnTheFlyInEditor)
2656 Если ((BuildCookRun->GetCookMode() == ELauncherProfileCookModes::OnTheFly) || (BuildCookRun->GetCookMode() == ELauncherProfileCookModes::OnTheFlyInEditor))
2658   Если (BuildCookRun->GetBuildConfiguration() == EBuildConfiguration::Shipping)
2661     Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::ShippingDoesntSupportCommandlineOptionsCantUseCookOnTheFly)
2666 Если (BuildCookRun->GetCookMode() == ELauncherProfileCookModes::OnTheFly)
2669   Перебор — for (auto const& CookedPlatform : BuildCookRun->GetCookedPlatforms())
2671     Если (CookedPlatform.Contains("Server"))
2673       Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::CookOnTheFlyDoesntSupportServer)
2680 Если (BuildCookRun->IsArchiving() && BuildCookRun->GetArchiveDirectory().IsEmpty())
2682   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoArchiveDirectorySpecified)
2685 Если (BuildCookRun->IsUsingIoStore() && !BuildCookRun->IsPackingWithUnrealPak())
2687   Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::IoStoreRequiresPakFiles)
2690 Вызывает ValidateBuildTarget(BuildCookRun)
2691 Вызывает ValidatePlatformSDKs(BuildCookRun)
2692 Вызывает ValidateDeviceStatus(BuildCookRun)
2694 Вызывает RefreshCustomWarningsAndErrors(BuildCookRun.ToSharedPtr())
```

<a id="sym-951324"></a>

## FLauncherProfile::ValidatePlatformSDKs

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2698 · function

```
void FLauncherProfile::ValidatePlatformSDKs(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 2698–2766

```
2700 Если (!UATCommandValidation.Contains(BuildCookRun.ToSharedPtr()))
2702   Завершает вызов без значения
2706 Объявляет — FValidationData& ValidationData = UATCommandValidation.FindChecked(BuildCookRun.ToSharedPtr());
2708 Вызывает ValidationData.Errors.Remove(ELauncherProfileValidationErrors::NoPlatformSDKInstalled)
2711 Если (BuildCookRun->GetCookedPlatforms().Num() > 0)
2713   Объявляет — bool bProjectHasCode = false;
2714   Объявляет — FString NotInstalledDocLink;
2715   Перебор — for (auto PlatformName : BuildCookRun->GetCookedPlatforms())
2717     Объявляет — const ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName);
2718     Если (!Platform || !Platform->IsSdkInstalled(bProjectHasCode, NotInstalledDocLink))
2720       Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoPlatformSDKInstalled)
2721       Объявляет — ILauncherServicesModule& LauncherServicesModule = FModuleManager::GetModuleChecked<ILauncherServicesModule>(TEXT("LauncherServices"));
2722       Вызывает LauncherServicesModule.BroadcastLauncherServicesSDKNotInstalled(PlatformName, NotInstalledDocLink)
2723       Если (!Platform)
2725         Вызывает BuildCookRun->RemoveCookedPlatform(PlatformName)
2727       Иначе
2729         Записывает в ValidationData.InvalidPlatform значение PlatformName
2731       Завершает вызов без значения
2737 Если ((BuildCookRun->GetDeploymentMode() != ELauncherProfileDeploymentModes::DoNotDeploy) && BuildCookRun->GetDeployedDeviceGroup(false).IsValid())
2739   Объявляет — const TArray<FString>& Devices = BuildCookRun->GetDeployedDeviceGroup(false)->GetDeviceIDs();
2740   Перебор — for(auto DeviceId : Devices)
2742     Объявляет — ITargetDeviceServicesModule* TargetDeviceServicesModule = static_cast<ITargetDeviceServicesModule*>(FModuleManager::Get().LoadModule(TEXT("TargetDeviceServices")));
2744     Если (TargetDeviceServicesModule)
2746       Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = TargetDeviceServicesModule->GetDeviceProxyManager()->FindProxy(DeviceId);
2748       Если (DeviceProxy.IsValid())
2750         Объявляет — FString const& PlatformName = DeviceProxy->GetTargetPlatformName(DeviceProxy->GetTargetDeviceVariant(DeviceId));
2751         Объявляет — bool bProjectHasCode = false;
2752         Объявляет — FString NotInstalledDocLink;
2753         Объявляет — const ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(PlatformName);
2754         Если (!Platform || !Platform->IsSdkInstalled(bProjectHasCode, NotInstalledDocLink))
2756           Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::NoPlatformSDKInstalled)
2757           Объявляет — ILauncherServicesModule& LauncherServicesModule = FModuleManager::GetModuleChecked<ILauncherServicesModule>(TEXT("LauncherServices"));
2758           Вызывает LauncherServicesModule.BroadcastLauncherServicesSDKNotInstalled(PlatformName, NotInstalledDocLink)
2759           Вызывает BuildCookRun->GetDeployedDeviceGroup(false)->RemoveDevice(DeviceId)
2760           Завершает вызов без значения
```

<a id="sym-951325"></a>

## FLauncherProfile::ValidateDeviceStatus

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2768 · function

```
void FLauncherProfile::ValidateDeviceStatus(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST · строки 2768–2794

```
2770 Объявляет — FValidationData& ValidationData = UATCommandValidation.FindChecked(BuildCookRun.ToSharedPtr());
2772 Вызывает ValidationData.Errors.Remove(ELauncherProfileValidationErrors::LaunchDeviceIsUnauthorized)
2774 Если (BuildCookRun->GetDeployedDeviceGroup(false).IsValid())
2776   Объявляет — const TArray<FString>& Devices = BuildCookRun->GetDeployedDeviceGroup(false)->GetDeviceIDs();
2777   Перебор — for (auto DeviceId : Devices)
2779     Объявляет — ITargetDeviceServicesModule* TargetDeviceServicesModule = static_cast<ITargetDeviceServicesModule*>(FModuleManager::Get().LoadModule(TEXT("TargetDeviceServices")));
2780     Если (TargetDeviceServicesModule)
2782       Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = TargetDeviceServicesModule->GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(DeviceId);
2783       Если (DeviceProxy.IsValid())
2785         Если (!DeviceProxy->IsAuthorized())
2787           Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::LaunchDeviceIsUnauthorized)
2788           Завершает вызов без значения
```

<a id="sym-951326"></a>

## FLauncherProfile::ValidateBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2796 · function

```
void FLauncherProfile::ValidateBuildTarget(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

AST с фрагментами · строки 2796–2885

```
2800 Если (BuildCookRun->GetCookedPlatforms().Num() <= 1 && BuildCookRun->GetBuildTargets().Num() <= 1 && !BuildTargetOptionsChangedDelegate.IsBound() )
2802   Завершает вызов без значения
2805 Объявляет — FValidationData& ValidationData = UATCommandValidation.FindChecked(BuildCookRun.ToSharedPtr());
2807 Объявляет — bool bBuildTargetIsRequired = false;
2808 Объявляет — bool bBuildTargetIsSelected = false;
2810 Объявляет — TArray<FString> CurrentBuildTargets;
2811 Если (BuildCookRun->HasBuildTargetSpecified())
2813   Записывает в CurrentBuildTargets значение BuildCookRun->GetBuildTargets()
2814   Если (CurrentBuildTargets.IsEmpty())
2816     Вызывает CurrentBuildTargets.Add(FString())
2819 Иначе
2821   Вызывает CurrentBuildTargets.Add(LauncherProfileManager->GetBuildTarget())
2825 Объявляет — TSet<EBuildTargetType> CookTargetTypes = GetCookTargetTypes(BuildCookRun);
2826 Если (CookTargetTypes.Num() == 0)
2828   Вызывает CookTargetTypes.Add(EBuildTargetType::Game)
2832 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FString>& BuildTargetNames = HasProjectSpecified() ? ExplictBuildTargetNames : LauncherProfileManager->GetAllExplicitBuildTargetNames();
2834 Объявляет — const TArray<FTargetInfo>& Targets = FDesktopPlatformModule::Get()->GetTargetsForProject(GetProjectPath());
2835 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2865 Перебор — for (const FString& BuildTarget : CurrentBuildTargets)
2867   Если (!BuildTarget.IsEmpty() && !bBuildTargetIsSelected)
2869     Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::BuildTargetCookVariantMismatch)
2870     Выходит из ближайшего цикла или switch — break;
2874 Если (bBuildTargetIsRequired)
2876   Если (BuildCookRun->HasBuildTargetSpecified())
2878     Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::BuildTargetIsRequired)
2880   Иначе
2882     Вызывает ValidationData.Errors.Add(ELauncherProfileValidationErrors::FallbackBuildTargetIsRequired)
```

<a id="sym-951327"></a>

## FLauncherProfile::RefreshValidBuildTargets

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2888 · function

```
void FLauncherProfile::RefreshValidBuildTargets()
```

AST · строки 2888–2921

```
2892 Объявляет — bool bHasComplexBuildTargets = false;
2893 Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : GetBuildCookRunCommands())
2895   Если (BuildCookRun->GetCookedPlatforms().Num() > 1 || BuildCookRun->GetBuildTargets().Num() > 1)
2897     Записывает в bHasComplexBuildTargets значение true
2898     Выходит из ближайшего цикла или switch — break;
2901 Если (!bHasComplexBuildTargets && !BuildTargetOptionsChangedDelegate.IsBound())
2903   Завершает вызов без значения
2906 Объявляет — TArray<FString> LatestExplicitBuildTargetNames;
2909 Если (HasProjectSpecified())
2912   Записывает в LatestExplicitBuildTargetNames значение FGameProjectHelper::GetExplicitBuildTargetsForProject( GetProjectPath()/*, &CookTargetTypes*/ )
2916 Если (ExplictBuildTargetNames != LatestExplicitBuildTargetNames)
2918   Записывает в ExplictBuildTargetNames значение LatestExplicitBuildTargetNames
2919   Вызывает BuildTargetOptionsChangedDelegate.Broadcast()
```

<a id="sym-951328"></a>

## FLauncherProfile::GetCookTargetTypes

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2924 · function

```
TSet<EBuildTargetType> FLauncherProfile::GetCookTargetTypes(const ILauncherProfileBuildCookRunRef & BuildCookRun) const
```

AST · строки 2924–2948

```
2926 Объявляет — TSet<EBuildTargetType> CookTargetTypes;
2927 Перебор — for ( const FString& Variant : BuildCookRun->GetCookedPlatforms() )
2929   Если (Variant.EndsWith(TEXT("Client")))
2931     Вызывает CookTargetTypes.Add(EBuildTargetType::Client)
2933   Иначе
2933     Если (Variant.EndsWith(TEXT("Server")))
2935       Вызывает CookTargetTypes.Add(EBuildTargetType::Server)
2937     Иначе
2937       Если (Variant.EndsWith(TEXT("Editor")))
2939         Вызывает CookTargetTypes.Add(EBuildTargetType::Editor)
2941       Иначе
2943         Вызывает CookTargetTypes.Add(EBuildTargetType::Game)
2947 Возвращает MoveTemp(CookTargetTypes)
```

<a id="sym-951329"></a>

## FLauncherProfile::OnSelectedProjectChanged

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2950 · function

```
void FLauncherProfile::OnSelectedProjectChanged()
```

Передаёт управление RefreshValidBuildTargets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2950–2953

```
2952 Вызывает RefreshValidBuildTargets()
```

<a id="sym-951330"></a>

## FLauncherProfile::GetValidationData

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2958 · function

```
FValidationData * FLauncherProfile::GetValidationData(ILauncherProfileUATCommandPtr UATCommand)
```

AST · строки 2958–2974

```
2961 Если (!UATCommand.IsValid() && FirstBuildCookRun.IsValid())
2963   Записывает в UATCommand значение FirstBuildCookRun
2966 Если (UATCommand.IsValid())
2968   Возвращает UATCommandValidation.Find(UATCommand)
2970 Иначе
2972   Возвращает &ProfileValidation
```

<a id="sym-951331"></a>

## FLauncherProfile::GetValidationData

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2976 · function

```
const FValidationData * FLauncherProfile::GetValidationData(ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 2976–2992

```
2979 Если (!UATCommand.IsValid() && FirstBuildCookRun.IsValid())
2981   Записывает в UATCommand значение FirstBuildCookRun
2984 Если (UATCommand.IsValid())
2986   Возвращает UATCommandValidation.Find(UATCommand)
2988 Иначе
2990   Возвращает &ProfileValidation
```

<a id="sym-951332"></a>

## FLauncherProfile::GetUniqueUATCommandName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 2995 · function

```
FString FLauncherProfile::GetUniqueUATCommandName(const TCHAR * Base) const
```

AST · строки 2995–3005

```
2997 Объявляет — int32 UniqueIndex = 2;
2998 Объявляет — FString UniqueName = Base;
2999 Цикл с условием — while (GetUATCommand(*UniqueName) != nullptr)
3001   Записывает в UniqueName значение FString::Printf(TEXT("%s-%d"), Base, UniqueIndex++)
3004 Возвращает UniqueName
```

<a id="sym-951333"></a>

## FLauncherProfile::CreateUATCommandInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3008 · prototype

```
ILauncherProfileUATCommandRef FLauncherProfile::CreateUATCommandInternal(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951076)

<a id="sym-951334"></a>

## FLauncherProfile::CreateAutomatedTestInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3009 · prototype

```
ILauncherProfileAutomatedTestRef FLauncherProfile::CreateAutomatedTestInternal(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951077)

<a id="sym-951335"></a>

## FLauncherProfile::CreateBuildCookRunInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3010 · prototype

```
ILauncherProfileBuildCookRunRef FLauncherProfile::CreateBuildCookRunInternal(const TCHAR * InternalName,const TCHAR * UserTypeName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951078)

<a id="sym-951336"></a>

## FLauncherProfile::CreateUATCommandByTypeNameInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3011 · prototype

```
ILauncherProfileUATCommandPtr FLauncherProfile::CreateUATCommandByTypeNameInternal(const TCHAR * TypeName,const TCHAR * InternalName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951079)

<a id="sym-951337"></a>

## FLauncherProfile::LoadBuildCookRunInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3012 · prototype

```
ILauncherProfileBuildCookRunPtr FLauncherProfile::LoadBuildCookRunInternal(const FJsonObject & Object,int32 Version)
```

[Разбор связанной реализации](symbols-0952.md#sym-951080)

<a id="sym-951338"></a>

## FLauncherProfile::AddUATCommandInternal

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3014 · function

```
void FLauncherProfile::AddUATCommandInternal(const ILauncherProfileUATCommandRef & UATCommand)
```

AST · строки 3014–3018

```
3016 Вызывает UATCommands.Add(UATCommand)
3017 Вызывает UATCommandValidation.Add(UATCommand.ToSharedPtr())
```

<a id="sym-951339"></a>

## FLauncherProfile::QueryZenSnapshotsForProject

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3021 · prototype

```
void FLauncherProfile::QueryZenSnapshotsForProject()
```

[Разбор связанной реализации](symbols-0952.md#sym-951082)

<a id="sym-951340"></a>

## FLauncherProfile::GetBuildListRetriever

Source/Developer/LauncherServices/Private/Profiles/LauncherProfile.h, строка 3022 · prototype

```
TSharedPtr<UE::Zen::Build::FBuildListRetriever> FLauncherProfile::GetBuildListRetriever()
```

[Разбор связанной реализации](symbols-0952.md#sym-951085)

<a id="sym-951341"></a>

## FLauncherProfileAutomatedTest::FLauncherProfileAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 17 · function

```
FLauncherProfileAutomatedTest::FLauncherProfileAutomatedTest(TSharedPtr<FLauncherProfile> InProfile,const TCHAR * InInternalName=TEXT (""),const TCHAR * InUserTypeName=TEXT (""))
```

AST · строки 17–22

```
18 Инициализирует — : Profile(InProfile) , InternalName(InInternalName) , UserTypeName(InUserTypeName)
21 Пустое тело функции.
```

<a id="sym-951342"></a>

## FLauncherProfileAutomatedTest::FLauncherProfileAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 25 · function

```
FLauncherProfileAutomatedTest::FLauncherProfileAutomatedTest(FArchive & Archive)
```

AST с фрагментами · строки 25–30

```
27 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Serialize(Archive);
29 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-951343"></a>

## FLauncherProfileAutomatedTest::SetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 32 · function

```
void FLauncherProfileAutomatedTest::SetUATCommand(const TCHAR * InUATCommand)
```

AST · строки 32–39

```
34 Записывает в UATCommand значение InUATCommand
35 Если (Profile)
37   Вызывает Profile->Validate()
```

<a id="sym-951344"></a>

## FLauncherProfileAutomatedTest::GetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 41 · function

```
const FString & FLauncherProfileAutomatedTest::GetUATCommand() const
```

Границы Ctags · строки 41–44

```
43 Возвращает UATCommand
```

<a id="sym-951345"></a>

## FLauncherProfileAutomatedTest::SetTests

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 46 · function

```
void FLauncherProfileAutomatedTest::SetTests(const TCHAR * InTests)
```

AST · строки 46–53

```
48 Записывает в Tests значение InTests
49 Если (Profile)
51   Вызывает Profile->Validate()
```

<a id="sym-951346"></a>

## FLauncherProfileAutomatedTest::GetTests

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 54 · function

```
const FString & FLauncherProfileAutomatedTest::GetTests() const
```

Границы Ctags · строки 54–57

```
56 Возвращает Tests
```

<a id="sym-951347"></a>

## FLauncherProfileAutomatedTest::SetAdditionalUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 59 · function

```
void FLauncherProfileAutomatedTest::SetAdditionalUATCommandLine(const TCHAR * InAdditionalCommandLine)
```

AST · строки 59–66

```
61 Записывает в UATCommandLine значение InAdditionalCommandLine
62 Если (Profile)
64   Вызывает Profile->Validate()
```

<a id="sym-951348"></a>

## FLauncherProfileAutomatedTest::GetAdditionalUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 67 · function

```
const FString & FLauncherProfileAutomatedTest::GetAdditionalUATCommandLine() const
```

Границы Ctags · строки 67–70

```
69 Возвращает UATCommandLine
```

<a id="sym-951349"></a>

## FLauncherProfileAutomatedTest::SetEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 72 · function

```
void FLauncherProfileAutomatedTest::SetEnabled(bool bInEnabled)
```

AST · строки 72–79

```
74 Записывает в bEnabled значение bInEnabled
75 Если (Profile)
77   Вызывает Profile->Validate()
```

<a id="sym-951350"></a>

## FLauncherProfileAutomatedTest::IsEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 80 · function

```
bool FLauncherProfileAutomatedTest::IsEnabled() const
```

AST · строки 80–83

```
82 Возвращает bEnabled
```

<a id="sym-951351"></a>

## FLauncherProfileAutomatedTest::SetOrder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 85 · function

```
void FLauncherProfileAutomatedTest::SetOrder(int32 InOrder)
```

AST · строки 85–92

```
87 Записывает в Order значение InOrder
88 Если (Profile)
90   Вызывает Profile->Validate()
```

<a id="sym-951352"></a>

## FLauncherProfileAutomatedTest::GetOrder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 93 · function

```
int32 FLauncherProfileAutomatedTest::GetOrder() const
```

AST · строки 93–96

```
95 Возвращает Order
```

<a id="sym-951353"></a>

## FLauncherProfileAutomatedTest::GetInternalName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 98 · function

```
const TCHAR * FLauncherProfileAutomatedTest::GetInternalName() const
```

AST · строки 98–101

```
100 Возвращает *InternalName
```

<a id="sym-951354"></a>

## FLauncherProfileAutomatedTest::SetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 103 · function

```
void FLauncherProfileAutomatedTest::SetDescription(const FString & NewDescription)
```

AST · строки 103–110

```
105 Записывает в Description значение NewDescription
106 Если (Profile)
108   Вызывает Profile->Validate()
```

<a id="sym-951355"></a>

## FLauncherProfileAutomatedTest::GetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 112 · function

```
FString FLauncherProfileAutomatedTest::GetDescription() const
```

AST · строки 112–115

```
114 Возвращает Description
```

<a id="sym-951356"></a>

## FLauncherProfileAutomatedTest::SetUserTypeName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 117 · function

```
void FLauncherProfileAutomatedTest::SetUserTypeName(const FString & NewUserTypeName)
```

AST · строки 117–124

```
119 Записывает в UserTypeName значение NewUserTypeName
120 Если (Profile)
122   Вызывает Profile->Validate()
```

<a id="sym-951357"></a>

## FLauncherProfileAutomatedTest::GetUserTypeName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 126 · function

```
FString FLauncherProfileAutomatedTest::GetUserTypeName() const
```

AST · строки 126–129

```
128 Возвращает UserTypeName
```

<a id="sym-951358"></a>

## FLauncherProfileAutomatedTest::AsAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 131 · function

```
ILauncherProfileAutomatedTestPtr FLauncherProfileAutomatedTest::AsAutomatedTest()
```

AST · строки 131–134

```
133 Возвращает AsShared().ToSharedPtr()
```

<a id="sym-951359"></a>

## FLauncherProfileAutomatedTest::AsBuildCookRun

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 136 · function

```
ILauncherProfileBuildCookRunPtr FLauncherProfileAutomatedTest::AsBuildCookRun()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 136–139

```
138 Возвращает nullptr
```

<a id="sym-951360"></a>

## FLauncherProfileAutomatedTest::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 153 · function

```
bool FLauncherProfileAutomatedTest::Load(const FJsonObject & Object)
```

AST · строки 153–189

```
155 Объявляет — EVersion Version = EVersion::Original;
156 Если (!Object.TryGetNumberField(TEXT("Version"), (uint32&)Version))
158   Записывает в Version значение EVersion::Original
160 Если (Version > EVersion::Latest)
162   Возвращает false
165 Записывает в InternalName значение Object.GetStringField(TEXT("InternalName"))
166 Записывает в UATCommand значение Object.GetStringField(TEXT("UATCommand"))
167 Записывает в Tests значение Object.GetStringField(TEXT("Tests"))
168 Записывает в UATCommandLine значение Object.GetStringField(TEXT("AdditionalCommandLine"))
169 Записывает в bEnabled значение Object.GetBoolField(TEXT("Enabled"))
171 Если (Version >= EVersion::FirstVersioned)
173   Записывает в Description значение Object.GetStringField(TEXT("Description"))
174   Записывает в Order значение Object.GetIntegerField(TEXT("Order"))
176 Иначе
178   Вызывает Object.TryGetNumberField(TEXT("Order"), Order)
180 Записывает в Order значение FMath::Max(1, Order)
182 Записывает в UserTypeName значение InternalName
183 Если (Version >= EVersion::AddUserTypeName)
185   Записывает в UserTypeName значение Object.GetStringField(TEXT("UserTypeName"))
188 Возвращает true
```

<a id="sym-951361"></a>

## FLauncherProfileAutomatedTest::Save

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 191 · function

```
void FLauncherProfileAutomatedTest::Save(TJsonWriter<> & Writer)
```

AST · строки 191–205

```
193 Вызывает Writer.WriteObjectStart()
194 Вызывает Writer.WriteValue(TEXT("Type"), TypeName)
195 Вызывает Writer.WriteValue(TEXT("Version"), (uint32)EVersion::Latest)
196 Вызывает Writer.WriteValue(TEXT("InternalName"), InternalName)
197 Вызывает Writer.WriteValue(TEXT("UATCommand"), UATCommand)
198 Вызывает Writer.WriteValue(TEXT("Tests"), Tests)
199 Вызывает Writer.WriteValue(TEXT("AdditionalCommandLine"), UATCommandLine)
200 Вызывает Writer.WriteValue(TEXT("Enabled"), bEnabled)
201 Вызывает Writer.WriteValue(TEXT("Order"), Order)
202 Вызывает Writer.WriteValue(TEXT("Description"), Description)
203 Вызывает Writer.WriteValue(TEXT("UserTypeName"), UserTypeName)
204 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-951362"></a>

## FLauncherProfileAutomatedTest::Serialize

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileAutomatedTest.h, строка 208 · function

```
void FLauncherProfileAutomatedTest::Serialize(FArchive & Archive)
```

AST · строки 208–217

```
210 Операция — Archive << InternalName << UATCommand << Tests << UATCommandLine << bEnabled << Order
```

<a id="sym-951363"></a>

## HasPromotedTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 31 · prototype

```
bool HasPromotedTarget(const TCHAR * BaseDir,const TCHAR * TargetName,const TCHAR * Platform,EBuildConfiguration Configuration,const TCHAR * Architecture)
```

Реализация для этой записи пока не установлена.

<a id="sym-951364"></a>

## TryGetDefaultTargetName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 33 · function

```
bool TryGetDefaultTargetName(const FString & ProjectFile,EBuildTargetType TargetType,FString & OutTargetName)
```

AST · строки 33–45

```
35 Объявляет — const TArray<FTargetInfo>& Targets = FDesktopPlatformModule::Get()->GetTargetsForProject(ProjectFile);
36 Перебор — for (const FTargetInfo& Target : Targets)
38   Если (Target.Type == TargetType && Target.DefaultTarget.Get(true))
40     Записывает в OutTargetName значение Target.Name
41     Возвращает true
44 Возвращает false
```

<a id="sym-951365"></a>

## FLauncherProfileBuildCookRun::GetProfileFolder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 63 · function

```
FString FLauncherProfileBuildCookRun::GetProfileFolder(bool bNotForLicensees)
```

AST · строки 63–70

```
65 Если (bNotForLicensees)
67   Возвращает FPaths::EngineDir() / TEXT("Restricted/NotForLicensees/Programs/UnrealFrontend/Profiles")
69 Возвращает FPaths::EngineDir() / TEXT("Programs/UnrealFrontend/Profiles")
```

<a id="sym-951366"></a>

## FLauncherProfileBuildCookRun::FLauncherProfileBuildCookRun

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 75 · function

```
FLauncherProfileBuildCookRun::FLauncherProfileBuildCookRun(ILauncherProfileManagerRef InProfileManager,TSharedPtr<FLauncherProfile> InProfile,const TCHAR * InInternalName=TEXT (""),const TCHAR * InUserTypeName=TEXT (""))
```

AST · строки 75–87

```
76 Инициализирует — : LauncherProfileManager(InProfileManager) , DefaultLaunchRole(MakeShareable(new FLauncherProfileLaunchRole())) , Profile(InProfile) , InternalName(InInternalName) , UserTypeName(InUserTypeName)
82 Вызывает SetDefaults()
83 Если (Profile)
85   Вызывает Profile->ProjectChangedDelegate.AddRaw(this, &FLauncherProfileBuildCookRun::OnSelectedProjectChanged)
```

<a id="sym-951367"></a>

## FLauncherProfileBuildCookRun::~FLauncherProfileBuildCookRun

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 94 · function

```
FLauncherProfileBuildCookRun::~FLauncherProfileBuildCookRun()
```

AST · строки 94–106

```
96 Если (DeployedDeviceGroup.IsValid())
98   Вызывает DeployedDeviceGroup->OnDeviceAdded().Remove(OnLauncherDeviceGroupDeviceAddedDelegateHandle)
99   Вызывает DeployedDeviceGroup->OnDeviceRemoved().Remove(OnLauncherDeviceGroupDeviceRemoveDelegateHandle)
101 Если (Profile)
103   Вызывает Profile->ProjectChangedDelegate.RemoveAll(this)
```

<a id="sym-951368"></a>

## FLauncherProfileBuildCookRun::GetDeployedDeviceGroupId

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 117 · function

```
const FGuid & FLauncherProfileBuildCookRun::GetDeployedDeviceGroupId() const
```

Границы Ctags · строки 117–120

```
119 Возвращает DeployedDeviceGroupId
```

<a id="sym-951369"></a>

## FLauncherProfileBuildCookRun::AddCookedCulture

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 124 · function

```
void FLauncherProfileBuildCookRun::AddCookedCulture(const FString & CultureName)
```

AST · строки 124–129

```
126 Вызывает CookedCultures.AddUnique(CultureName)
128 Вызывает Validate()
```

<a id="sym-951370"></a>

## FLauncherProfileBuildCookRun::AddCookedMap

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 131 · function

```
void FLauncherProfileBuildCookRun::AddCookedMap(const FString & MapName)
```

AST · строки 131–136

```
133 Вызывает CookedMaps.AddUnique(MapName)
135 Вызывает Validate()
```

<a id="sym-951371"></a>

## FLauncherProfileBuildCookRun::AddCookedPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 138 · function

```
void FLauncherProfileBuildCookRun::AddCookedPlatform(const FString & PlatformName)
```

AST · строки 138–143

```
140 Вызывает CookedPlatforms.AddUnique(PlatformName)
142 Вызывает Validate()
```

<a id="sym-951372"></a>

## FLauncherProfileBuildCookRun::SetDefaultDeployPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 145 · function

```
void FLauncherProfileBuildCookRun::SetDefaultDeployPlatform(const FName PlatformName)
```

AST · строки 145–182

```
148 Записывает в DefaultDeployPlatform значение PlatformName
150 Если (DeployedDeviceGroup.IsValid())
152   Вызывает DeployedDeviceGroup->RemoveAllDevices()
154   Если (DefaultDeployPlatform != NAME_None)
156     Объявляет — TArray<TSharedPtr<ITargetDeviceProxy>> PlatformDeviceProxies;
157     Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>("TargetDeviceServices");
158     Объявляет — const TSharedRef<ITargetDeviceProxyManager>& InDeviceProxyManager = TargetDeviceServicesModule.GetDeviceProxyManager();
160     Вызывает InDeviceProxyManager->GetProxies(NAME_None, true, PlatformDeviceProxies)
162     Объявляет — TSharedPtr<ITargetDeviceProxy> DefaultPlatformDevice;
163     Цикл — for (int32 ProxyIndex = 0; ProxyIndex < PlatformDeviceProxies.Num(); ++ProxyIndex)
165       Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = PlatformDeviceProxies[ProxyIndex];
167       Если (DeviceProxy->GetVanillaPlatformId(NAME_None) == DefaultDeployPlatform)
169         Записывает в DefaultPlatformDevice значение DeviceProxy
170         Выходит из ближайшего цикла или switch — break;
174     Если (DefaultPlatformDevice.IsValid())
176       Вызывает DeployedDeviceGroup->AddDevice(DefaultPlatformDevice->GetTargetDeviceId(NAME_None))
181 Вызывает Validate()
```

<a id="sym-951373"></a>

## FLauncherProfileBuildCookRun::ClearCookedCultures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 184 · function

```
void FLauncherProfileBuildCookRun::ClearCookedCultures()
```

AST · строки 184–192

```
186 Если (CookedCultures.Num() > 0)
188   Вызывает CookedCultures.Reset()
190   Вызывает Validate()
```

<a id="sym-951374"></a>

## FLauncherProfileBuildCookRun::ClearCookedMaps

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 194 · function

```
void FLauncherProfileBuildCookRun::ClearCookedMaps()
```

AST · строки 194–202

```
196 Если (CookedMaps.Num() > 0)
198   Вызывает CookedMaps.Reset()
200   Вызывает Validate()
```

<a id="sym-951375"></a>

## FLauncherProfileBuildCookRun::ClearCookedPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 204 · function

```
void FLauncherProfileBuildCookRun::ClearCookedPlatforms()
```

AST · строки 204–212

```
206 Если (CookedPlatforms.Num() > 0)
208   Вызывает CookedPlatforms.Reset()
210   Вызывает Validate()
```

<a id="sym-951376"></a>

## FLauncherProfileBuildCookRun::CreateLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 214 · function

```
ILauncherProfileLaunchRolePtr FLauncherProfileBuildCookRun::CreateLaunchRole()
```

AST · строки 214–223

```
216 Объявляет — ILauncherProfileLaunchRolePtr Role = MakeShareable(new FLauncherProfileLaunchRole());
218 Вызывает LaunchRoles.Add(Role)
220 Вызывает Validate()
222 Возвращает Role
```

<a id="sym-951377"></a>

## FLauncherProfileBuildCookRun::GetBuildConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 225 · function

```
EBuildConfiguration FLauncherProfileBuildCookRun::GetBuildConfiguration() const
```

AST · строки 225–228

```
227 Возвращает BuildConfiguration
```

<a id="sym-951378"></a>

## FLauncherProfileBuildCookRun::HasBuildTargetSpecified

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 230 · function

```
bool FLauncherProfileBuildCookRun::HasBuildTargetSpecified() const
```

AST · строки 230–233

```
232 Возвращает BuildTargetSpecified
```

<a id="sym-951379"></a>

## FLauncherProfileBuildCookRun::GetCookConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 235 · function

```
EBuildConfiguration FLauncherProfileBuildCookRun::GetCookConfiguration() const
```

AST · строки 235–238

```
237 Возвращает CookConfiguration
```

<a id="sym-951380"></a>

## FLauncherProfileBuildCookRun::GetCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 240 · function

```
ELauncherProfileCookModes::Type FLauncherProfileBuildCookRun::GetCookMode() const
```

AST · строки 240–243

```
242 Возвращает CookMode
```

<a id="sym-951381"></a>

## FLauncherProfileBuildCookRun::GetCookOptions

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 245 · function

```
const FString & FLauncherProfileBuildCookRun::GetCookOptions() const
```

Границы Ctags · строки 245–248

```
247 Возвращает CookOptions
```

<a id="sym-951382"></a>

## FLauncherProfileBuildCookRun::GetCookedCultures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 250 · function

```
const TArray<FString> & FLauncherProfileBuildCookRun::GetCookedCultures() const
```

Границы Ctags · строки 250–253

```
252 Возвращает CookedCultures
```

<a id="sym-951383"></a>

## FLauncherProfileBuildCookRun::GetSkipCookingEditorContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 255 · function

```
const bool FLauncherProfileBuildCookRun::GetSkipCookingEditorContent() const
```

AST · строки 255–258

```
257 Возвращает bSkipCookingEditorContent
```

<a id="sym-951384"></a>

## FLauncherProfileBuildCookRun::GetCookedMaps

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 260 · function

```
const TArray<FString> & FLauncherProfileBuildCookRun::GetCookedMaps() const
```

Границы Ctags · строки 260–263

```
262 Возвращает CookedMaps
```

<a id="sym-951385"></a>

## FLauncherProfileBuildCookRun::GetCookedPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 265 · function

```
const TArray<FString> & FLauncherProfileBuildCookRun::GetCookedPlatforms() const
```

Границы Ctags · строки 265–268

```
267 Возвращает CookedPlatforms
```

<a id="sym-951386"></a>

## FLauncherProfileBuildCookRun::GetDefaultLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 270 · function

```
const ILauncherProfileLaunchRoleRef & FLauncherProfileBuildCookRun::GetDefaultLaunchRole() const
```

Границы Ctags · строки 270–273

```
272 Возвращает DefaultLaunchRole
```

<a id="sym-951387"></a>

## FLauncherProfileBuildCookRun::GetDeployedDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 275 · function

```
ILauncherDeviceGroupPtr FLauncherProfileBuildCookRun::GetDeployedDeviceGroup(bool bRefreshDevices=true)
```

AST · строки 275–284

```
279 Если (DefaultDeployPlatform != NAME_None && bRefreshDevices)
281   Вызывает SetDefaultDeployPlatform(DefaultDeployPlatform)
283 Возвращает DeployedDeviceGroup
```

<a id="sym-951388"></a>

## FLauncherProfileBuildCookRun::GetDefaultDeployPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 286 · function

```
const FName FLauncherProfileBuildCookRun::GetDefaultDeployPlatform() const
```

AST · строки 286–289

```
288 Возвращает DefaultDeployPlatform
```

<a id="sym-951389"></a>

## FLauncherProfileBuildCookRun::IsGeneratingPatch

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 291 · function

```
bool FLauncherProfileBuildCookRun::IsGeneratingPatch() const
```

AST · строки 291–294

```
293 Возвращает GeneratePatch
```

<a id="sym-951390"></a>

## FLauncherProfileBuildCookRun::ShouldAddPatchLevel

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 296 · function

```
bool FLauncherProfileBuildCookRun::ShouldAddPatchLevel() const
```

AST · строки 296–299

```
298 Возвращает AddPatchLevel
```

<a id="sym-951391"></a>

## FLauncherProfileBuildCookRun::IsCreatingDLC

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 301 · function

```
bool FLauncherProfileBuildCookRun::IsCreatingDLC() const
```

AST · строки 301–304

```
303 Возвращает CreateDLC
```

<a id="sym-951392"></a>

## FLauncherProfileBuildCookRun::SetCreateDLC

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 305 · function

```
void FLauncherProfileBuildCookRun::SetCreateDLC(bool InBuildDLC)
```

Выполняет присваивание CreateDLC из InBuildDLC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в CreateDLC значение InBuildDLC
```

<a id="sym-951393"></a>

## FLauncherProfileBuildCookRun::GetDLCName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 310 · function

```
FString FLauncherProfileBuildCookRun::GetDLCName() const
```

AST · строки 310–313

```
312 Возвращает DLCName
```

<a id="sym-951394"></a>

## FLauncherProfileBuildCookRun::SetDLCName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 314 · function

```
void FLauncherProfileBuildCookRun::SetDLCName(const FString & InDLCName)
```

Выполняет присваивание DLCName из InDLCName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в DLCName значение InDLCName
```

<a id="sym-951395"></a>

## FLauncherProfileBuildCookRun::IsDLCIncludingEngineContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 319 · function

```
bool FLauncherProfileBuildCookRun::IsDLCIncludingEngineContent() const
```

AST · строки 319–322

```
321 Возвращает DLCIncludeEngineContent
```

<a id="sym-951396"></a>

## FLauncherProfileBuildCookRun::SetDLCIncludeEngineContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 323 · function

```
void FLauncherProfileBuildCookRun::SetDLCIncludeEngineContent(bool InDLCIncludeEngineContent)
```

Выполняет присваивание DLCIncludeEngineContent из InDLCIncludeEngineContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 323–326

```
325 Записывает в DLCIncludeEngineContent значение InDLCIncludeEngineContent
```

<a id="sym-951397"></a>

## FLauncherProfileBuildCookRun::IsCreatingReleaseVersion

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 330 · function

```
bool FLauncherProfileBuildCookRun::IsCreatingReleaseVersion() const
```

AST · строки 330–333

```
332 Возвращает CreateReleaseVersion
```

<a id="sym-951398"></a>

## FLauncherProfileBuildCookRun::SetCreateReleaseVersion

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 335 · function

```
void FLauncherProfileBuildCookRun::SetCreateReleaseVersion(bool InCreateReleaseVersion)
```

Выполняет присваивание CreateReleaseVersion из InCreateReleaseVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в CreateReleaseVersion значение InCreateReleaseVersion
```

<a id="sym-951399"></a>

## FLauncherProfileBuildCookRun::GetCreateReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 340 · function

```
FString FLauncherProfileBuildCookRun::GetCreateReleaseVersionName() const
```

AST · строки 340–343

```
342 Возвращает CreateReleaseVersionName
```

<a id="sym-951400"></a>

## FLauncherProfileBuildCookRun::SetCreateReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 345 · function

```
void FLauncherProfileBuildCookRun::SetCreateReleaseVersionName(const FString & InCreateReleaseVersionName)
```

Выполняет присваивание CreateReleaseVersionName из InCreateReleaseVersionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в CreateReleaseVersionName значение InCreateReleaseVersionName
```

<a id="sym-951401"></a>

## FLauncherProfileBuildCookRun::GetBasedOnReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 351 · function

```
FString FLauncherProfileBuildCookRun::GetBasedOnReleaseVersionName() const
```

AST · строки 351–354

```
353 Возвращает BasedOnReleaseVersionName
```

<a id="sym-951402"></a>

## FLauncherProfileBuildCookRun::SetBasedOnReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 356 · function

```
void FLauncherProfileBuildCookRun::SetBasedOnReleaseVersionName(const FString & InBasedOnReleaseVersionName)
```

Выполняет присваивание BasedOnReleaseVersionName из InBasedOnReleaseVersionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в BasedOnReleaseVersionName значение InBasedOnReleaseVersionName
```

<a id="sym-951403"></a>

## FLauncherProfileBuildCookRun::GetOriginalReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 361 · function

```
FString FLauncherProfileBuildCookRun::GetOriginalReleaseVersionName() const
```

AST · строки 361–364

```
363 Возвращает OriginalReleaseVersionName
```

<a id="sym-951404"></a>

## FLauncherProfileBuildCookRun::SetOriginalReleaseVersionName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 366 · function

```
void FLauncherProfileBuildCookRun::SetOriginalReleaseVersionName(const FString & InOriginalReleaseVersionName)
```

Выполняет присваивание OriginalReleaseVersionName из InOriginalReleaseVersionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–369

```
368 Записывает в OriginalReleaseVersionName значение InOriginalReleaseVersionName
```

<a id="sym-951405"></a>

## FLauncherProfileBuildCookRun::GetReferenceContainerGlobalFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 371 · function

```
FString FLauncherProfileBuildCookRun::GetReferenceContainerGlobalFileName() const
```

AST · строки 371–374

```
373 Возвращает ReferenceContainerGlobalFileName
```

<a id="sym-951406"></a>

## FLauncherProfileBuildCookRun::SetReferenceContainerGlobalFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 375 · function

```
void FLauncherProfileBuildCookRun::SetReferenceContainerGlobalFileName(const FString & InReferenceContainerGlobalFileName)
```

Выполняет присваивание ReferenceContainerGlobalFileName из InReferenceContainerGlobalFileName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–378

```
377 Записывает в ReferenceContainerGlobalFileName значение InReferenceContainerGlobalFileName
```

<a id="sym-951407"></a>

## FLauncherProfileBuildCookRun::GetReferenceContainerCryptoKeysFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 379 · function

```
FString FLauncherProfileBuildCookRun::GetReferenceContainerCryptoKeysFileName() const
```

AST · строки 379–382

```
381 Возвращает ReferenceContainerCryptoKeysFileName
```

<a id="sym-951408"></a>

## FLauncherProfileBuildCookRun::SetReferenceContainerCryptoKeysFileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 383 · function

```
void FLauncherProfileBuildCookRun::SetReferenceContainerCryptoKeysFileName(const FString & InReferenceContainerCryptoKeysFileName)
```

Выполняет присваивание ReferenceContainerCryptoKeysFileName из InReferenceContainerCryptoKeysFileName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–386

```
385 Записывает в ReferenceContainerCryptoKeysFileName значение InReferenceContainerCryptoKeysFileName
```

<a id="sym-951409"></a>

## FLauncherProfileBuildCookRun::GetDeploymentMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 388 · function

```
ELauncherProfileDeploymentModes::Type FLauncherProfileBuildCookRun::GetDeploymentMode() const
```

AST · строки 388–391

```
390 Возвращает DeploymentMode
```

<a id="sym-951410"></a>

## FLauncherProfileBuildCookRun::GetForceClose

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 393 · function

```
bool FLauncherProfileBuildCookRun::GetForceClose() const
```

AST · строки 393–396

```
395 Возвращает ForceClose
```

<a id="sym-951411"></a>

## FLauncherProfileBuildCookRun::GetLaunchMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 398 · function

```
ELauncherProfileLaunchModes::Type FLauncherProfileBuildCookRun::GetLaunchMode() const
```

AST · строки 398–401

```
400 Возвращает LaunchMode
```

<a id="sym-951412"></a>

## FLauncherProfileBuildCookRun::GetLaunchRoles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 403 · function

```
const TArray<ILauncherProfileLaunchRolePtr> & FLauncherProfileBuildCookRun::GetLaunchRoles() const
```

Границы Ctags · строки 403–406

```
405 Возвращает LaunchRoles
```

<a id="sym-951413"></a>

## FLauncherProfileBuildCookRun::GetLaunchRolesFor

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 408 · function

```
const int32 FLauncherProfileBuildCookRun::GetLaunchRolesFor(const FString & DeviceId,TArray<ILauncherProfileLaunchRolePtr> & OutRoles)
```

AST · строки 408–430

```
410 Вызывает OutRoles.Empty()
412 Если (LaunchMode == ELauncherProfileLaunchModes::CustomRoles)
414   Цикл — for (TArray<ILauncherProfileLaunchRolePtr>::TConstIterator It(LaunchRoles); It; ++It)
416     Объявляет — ILauncherProfileLaunchRolePtr Role = *It;
418     Если (Role->GetAssignedDevice() == DeviceId)
420       Вызывает OutRoles.Add(Role)
424 Иначе
424   Если (LaunchMode == ELauncherProfileLaunchModes::DefaultRole)
426     Вызывает OutRoles.Add(DefaultLaunchRole)
429 Возвращает OutRoles.Num()
```

<a id="sym-951414"></a>

## FLauncherProfileBuildCookRun::GetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 432 · function

```
FString FLauncherProfileBuildCookRun::GetDescription() const
```

AST · строки 432–435

```
434 Возвращает Description
```

<a id="sym-951415"></a>

## FLauncherProfileBuildCookRun::GetPackagingMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 437 · function

```
ELauncherProfilePackagingModes::Type FLauncherProfileBuildCookRun::GetPackagingMode() const
```

AST · строки 437–440

```
439 Возвращает PackagingMode
```

<a id="sym-951416"></a>

## FLauncherProfileBuildCookRun::GetPackageDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 442 · function

```
FString FLauncherProfileBuildCookRun::GetPackageDirectory() const
```

AST · строки 442–445

```
444 Возвращает PackageDir
```

<a id="sym-951417"></a>

## FLauncherProfileBuildCookRun::IsArchiving

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 447 · function

```
bool FLauncherProfileBuildCookRun::IsArchiving() const
```

AST · строки 447–450

```
449 Возвращает bArchive
```

<a id="sym-951418"></a>

## FLauncherProfileBuildCookRun::GetArchiveDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 452 · function

```
FString FLauncherProfileBuildCookRun::GetArchiveDirectory() const
```

AST · строки 452–455

```
454 Возвращает ArchiveDir
```

<a id="sym-951419"></a>

## FLauncherProfileBuildCookRun::GetTimeout

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 457 · function

```
uint32 FLauncherProfileBuildCookRun::GetTimeout() const
```

AST · строки 457–460

```
459 Возвращает Timeout
```

<a id="sym-951420"></a>

## FLauncherProfileBuildCookRun::GetBuildMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 462 · function

```
ELauncherProfileBuildModes::Type FLauncherProfileBuildCookRun::GetBuildMode() const
```

AST · строки 462–465

```
464 Возвращает BuildMode
```

<a id="sym-951421"></a>

## FLauncherProfileBuildCookRun::ShouldBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 467 · function

```
bool FLauncherProfileBuildCookRun::ShouldBuild()
```

AST · строки 467–526

```
469 Объявляет — bool bBuild = true;
470 Если (BuildMode == ELauncherProfileBuildModes::DoNotBuild)
472   Записывает в bBuild значение false
474 Иначе
474   Если (BuildMode == ELauncherProfileBuildModes::Auto)
476     Если (FApp::GetEngineIsPromotedBuild())
478       Записывает в bBuild значение false
480       Объявляет — TArray<FString> TargetPlatformNames = FindPlatforms();
481       Перебор — for (const FString& TargetPlatformName : TargetPlatformNames)
484         Объявляет — const ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatform(TargetPlatformName);
485         Объявляет — const PlatformInfo::FTargetPlatformInfo& PlatformInfo = TargetPlatform->GetTargetPlatformInfo();
488         Объявляет — FString ReceiptDir;
489         Объявляет — FString TargetName;
490         Если (TryGetDefaultTargetName(FPaths::GetProjectFilePath(), PlatformInfo.PlatformType, TargetName))
492           Записывает в ReceiptDir значение FPaths::GetPath(FPaths::GetProjectFilePath())
494         Иначе
494           Если (TryGetDefaultTargetName(FString(), PlatformInfo.PlatformType, TargetName))
496             Объявляет — FText Reason;
497             Если (TargetPlatform->RequiresTempTarget(false, BuildConfiguration, false, Reason))
499               Вызывает UE_LOGF(LogLauncherProfile, Log, "Project requires temp target (%ls)", *Reason.ToString())
500               Записывает в ReceiptDir значение FPaths::GetPath(FPaths::GetProjectFilePath())
502             Иначе
504               Вызывает UE_LOGF(LogLauncherProfile, Log, "Project does not require temp target")
505               Записывает в ReceiptDir значение FPaths::EngineDir()
508           Иначе
510             Вызывает UE_LOGF(LogLauncherProfile, Log, "Unable to find any targets for platform %ls - forcing build", *TargetPlatformName)
511             Записывает в bBuild значение true
512             Выходит из ближайшего цикла или switch — break;
516         Объявляет — FString BuildPlatform = PlatformInfo.DataDrivenPlatformInfo->UBTPlatformString;
517         Если (!HasPromotedTarget(*ReceiptDir, *TargetName, *BuildPlatform, BuildConfiguration, nullptr))
519           Записывает в bBuild значение true
520           Выходит из ближайшего цикла или switch — break;
525 Возвращает bBuild
```

<a id="sym-951422"></a>

## FLauncherProfileBuildCookRun::IsFastIterate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 528 · function

```
bool FLauncherProfileBuildCookRun::IsFastIterate() const
```

AST · строки 528–531

```
530 Возвращает bFastIterate
```

<a id="sym-951423"></a>

## FLauncherProfileBuildCookRun::GetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 533 · function

```
FString FLauncherProfileBuildCookRun::GetAdditionalCommandLineParameters() const
```

AST · строки 533–536

```
535 Возвращает AdditionalCommandLineParameters
```

<a id="sym-951424"></a>

## FLauncherProfileBuildCookRun::GetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 538 · function

```
FString FLauncherProfileBuildCookRun::GetAdditionalTargetCommandLineParameters(EBuildTargetType BuildTargetType) const
```

AST · строки 538–544

```
540 Вызывает check( BuildTargetType != EBuildTargetType::Unknown)
542 Объявляет — const FString* CommandLinePtr = AdditionalTargetCommandLineParameters.Find(BuildTargetType);
543 Возвращает CommandLinePtr ? *CommandLinePtr : FString()
```

<a id="sym-951425"></a>

## FLauncherProfileBuildCookRun::IsCookingIncrementally

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 546 · function

```
bool FLauncherProfileBuildCookRun::IsCookingIncrementally() const
```

AST · строки 546–553

```
548 Если ( CookMode != ELauncherProfileCookModes::DoNotCook )
550   Возвращает CookIncremental
552 Возвращает false
```

<a id="sym-951426"></a>

## FLauncherProfileBuildCookRun::IsIterateSharedCookedBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 555 · function

```
bool FLauncherProfileBuildCookRun::IsIterateSharedCookedBuild() const
```

AST · строки 555–562

```
557 Если ( CookMode != ELauncherProfileCookModes::DoNotCook )
559   Возвращает IterateSharedCookedBuild
561 Возвращает false
```

<a id="sym-951427"></a>

## FLauncherProfileBuildCookRun::IsCompressed

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 564 · function

```
bool FLauncherProfileBuildCookRun::IsCompressed() const
```

AST · строки 564–567

```
566 Возвращает Compressed
```

<a id="sym-951428"></a>

## FLauncherProfileBuildCookRun::IsEncryptingIniFiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 569 · function

```
bool FLauncherProfileBuildCookRun::IsEncryptingIniFiles() const
```

AST · строки 569–572

```
571 Возвращает EncryptIniFiles
```

<a id="sym-951429"></a>

## FLauncherProfileBuildCookRun::IsForDistribution

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 574 · function

```
bool FLauncherProfileBuildCookRun::IsForDistribution() const
```

AST · строки 574–577

```
576 Возвращает ForDistribution
```

<a id="sym-951430"></a>

## FLauncherProfileBuildCookRun::IsCookingUnversioned

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 579 · function

```
bool FLauncherProfileBuildCookRun::IsCookingUnversioned() const
```

AST · строки 579–582

```
581 Возвращает CookUnversioned
```

<a id="sym-951431"></a>

## FLauncherProfileBuildCookRun::IsDeployablePlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 584 · function

```
bool FLauncherProfileBuildCookRun::IsDeployablePlatform(const FString & PlatformName)
```

AST · строки 584–592

```
586 Если (CookMode == ELauncherProfileCookModes::ByTheBook || CookMode == ELauncherProfileCookModes::ByTheBookInEditor)
588   Возвращает CookedPlatforms.Contains(PlatformName)
591 Возвращает true
```

<a id="sym-951432"></a>

## FLauncherProfileBuildCookRun::IsDeployingIncrementally

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 594 · function

```
bool FLauncherProfileBuildCookRun::IsDeployingIncrementally() const
```

AST · строки 594–597

```
596 Возвращает DeployIncremental
```

<a id="sym-951433"></a>

## FLauncherProfileBuildCookRun::IsFileServerHidden

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 599 · function

```
bool FLauncherProfileBuildCookRun::IsFileServerHidden() const
```

AST · строки 599–602

```
601 Возвращает HideFileServerWindow
```

<a id="sym-951434"></a>

## FLauncherProfileBuildCookRun::IsFileServerStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 604 · function

```
bool FLauncherProfileBuildCookRun::IsFileServerStreaming() const
```

AST · строки 604–607

```
606 Возвращает DeployStreamingServer
```

<a id="sym-951435"></a>

## FLauncherProfileBuildCookRun::IsPackingWithUnrealPak

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 609 · function

```
bool FLauncherProfileBuildCookRun::IsPackingWithUnrealPak() const
```

AST · строки 609–612

```
611 Возвращает DeployWithUnrealPak
```

<a id="sym-951436"></a>

## FLauncherProfileBuildCookRun::IsIncludingPrerequisites

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 614 · function

```
bool FLauncherProfileBuildCookRun::IsIncludingPrerequisites() const
```

AST · строки 614–617

```
616 Возвращает IncludePrerequisites
```

<a id="sym-951437"></a>

## FLauncherProfileBuildCookRun::IsGeneratingChunks

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 619 · function

```
bool FLauncherProfileBuildCookRun::IsGeneratingChunks() const
```

AST · строки 619–622

```
621 Возвращает bGenerateChunks
```

<a id="sym-951438"></a>

## FLauncherProfileBuildCookRun::IsGenerateHttpChunkData

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 624 · function

```
bool FLauncherProfileBuildCookRun::IsGenerateHttpChunkData() const
```

AST · строки 624–627

```
626 Возвращает bGenerateHttpChunkData
```

<a id="sym-951439"></a>

## FLauncherProfileBuildCookRun::GetHttpChunkDataDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 629 · function

```
FString FLauncherProfileBuildCookRun::GetHttpChunkDataDirectory() const
```

AST · строки 629–632

```
631 Возвращает HttpChunkDataDirectory
```

<a id="sym-951440"></a>

## FLauncherProfileBuildCookRun::GetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 634 · function

```
FString FLauncherProfileBuildCookRun::GetHttpChunkDataReleaseName() const
```

AST · строки 634–637

```
636 Возвращает HttpChunkDataReleaseName
```

<a id="sym-951441"></a>

## FLauncherProfileBuildCookRun::RemoveCookedCulture

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 639 · function

```
void FLauncherProfileBuildCookRun::RemoveCookedCulture(const FString & CultureName)
```

AST · строки 639–644

```
641 Вызывает CookedCultures.Remove(CultureName)
643 Вызывает Validate()
```

<a id="sym-951442"></a>

## FLauncherProfileBuildCookRun::RemoveCookedMap

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 646 · function

```
void FLauncherProfileBuildCookRun::RemoveCookedMap(const FString & MapName)
```

AST · строки 646–651

```
648 Вызывает CookedMaps.Remove(MapName)
650 Вызывает Validate()
```

<a id="sym-951443"></a>

## FLauncherProfileBuildCookRun::RemoveCookedPlatform

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 653 · function

```
void FLauncherProfileBuildCookRun::RemoveCookedPlatform(const FString & PlatformName)
```

AST · строки 653–658

```
655 Вызывает CookedPlatforms.Remove(PlatformName)
657 Вызывает Validate()
```

<a id="sym-951444"></a>

## FLauncherProfileBuildCookRun::RemoveLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 660 · function

```
void FLauncherProfileBuildCookRun::RemoveLaunchRole(const ILauncherProfileLaunchRoleRef & Role)
```

AST · строки 660–665

```
662 Вызывает LaunchRoles.Remove(Role)
664 Вызывает Validate()
```

<a id="sym-951445"></a>

## FLauncherProfileBuildCookRun::Save

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 667 · function

```
void FLauncherProfileBuildCookRun::Save(TJsonWriter<> & Writer)
```

AST · строки 667–817

```
669 Если (DeployedDeviceGroup.IsValid())
671   Записывает в DeployedDeviceGroupId значение DeployedDeviceGroup->GetId()
673 Иначе
675   Записывает в DeployedDeviceGroupId значение FGuid()
678 Вызывает Writer.WriteObjectStart()
681 Вызывает Writer.WriteValue("Type", TypeName)
682 Вызывает Writer.WriteValue("InternalName", InternalName)
683 Вызывает Writer.WriteValue("UserTypeName", UserTypeName)
684 Вызывает Writer.WriteValue("UATCommand", UATCommand)
685 Вызывает Writer.WriteValue("UATCommandLine", UATCommandLine)
686 Вызывает Writer.WriteValue("Enabled", bEnabled)
687 Вызывает Writer.WriteValue("Order", Order)
688 Вызывает Writer.WriteValue("Description", Description)
690 Вызывает Writer.WriteValue("Version", (uint32)EVersion::Latest)
691 Вызывает Writer.WriteValue("BuildConfiguration", (int32)BuildConfiguration)
692 Вызывает Writer.WriteValue("CookConfiguration", (int32)CookConfiguration)
693 Вызывает Writer.WriteValue("CookIncremental", CookIncremental)
694 Вызывает Writer.WriteValue("CookOptions", CookOptions)
695 Вызывает Writer.WriteValue("CookMode", CookMode)
696 Вызывает Writer.WriteValue("CookUnversioned", CookUnversioned)
699 Если (CookedCultures.Num() > 0)
701   Вызывает Writer.WriteArrayStart("CookedCultures")
702   Перебор — for (auto Value : CookedCultures)
704     Вызывает Writer.WriteValue(Value)
706   Вызывает Writer.WriteArrayEnd()
710 Если (CookedMaps.Num() > 0)
712   Вызывает Writer.WriteArrayStart("CookedMaps")
713   Перебор — for (auto Value : CookedMaps)
715     Вызывает Writer.WriteValue(Value)
717   Вызывает Writer.WriteArrayEnd()
721 Если (CookedPlatforms.Num() > 0)
723   Вызывает Writer.WriteArrayStart("CookedPlatforms")
724   Перебор — for (auto Value : CookedPlatforms)
726     Вызывает Writer.WriteValue(Value)
728   Вызывает Writer.WriteArrayEnd()
732 Если (BuildTargets.Num() > 0)
734   Вызывает Writer.WriteArrayStart("BuildTargets")
735   Перебор — for (auto Value : BuildTargets)
737     Вызывает Writer.WriteValue(Value)
739   Вызывает Writer.WriteArrayEnd()
742 Вызывает Writer.WriteValue("DeployStreamingServer", DeployStreamingServer)
743 Вызывает Writer.WriteValue("DeployWithUnrealPak", DeployWithUnrealPak)
744 Вызывает Writer.WriteValue("DeployedDeviceGroupId", DeployedDeviceGroupId.ToString())
745 Вызывает Writer.WriteValue("DeploymentMode", DeploymentMode)
746 Вызывает Writer.WriteValue("HideFileServerWindow", HideFileServerWindow)
747 Вызывает Writer.WriteValue("LaunchMode", LaunchMode)
748 Вызывает Writer.WriteValue("PackagingMode", PackagingMode)
749 Вызывает Writer.WriteValue("PackageDir", PackageDir)
750 Вызывает Writer.WriteValue("BuildMode", BuildMode)
751 Вызывает Writer.WriteValue("ForceClose", ForceClose)
752 Вызывает Writer.WriteValue("Timeout", (int32)Timeout)
753 Вызывает Writer.WriteValue("Compressed", Compressed)
754 Вызывает Writer.WriteValue("EncryptIniFiles", EncryptIniFiles)
755 Вызывает Writer.WriteValue("ForDistribution", ForDistribution)
756 Вызывает Writer.WriteValue("DeployPlatform", DefaultDeployPlatform.ToString())
757 Вызывает Writer.WriteValue("SkipCookingEditorContent", bSkipCookingEditorContent)
758 Вызывает Writer.WriteValue("DeployIncremental", DeployIncremental)
759 Вызывает Writer.WriteValue("GeneratePatch", GeneratePatch)
760 Вызывает Writer.WriteValue("AddPatchLevel", AddPatchLevel)
761 Вызывает Writer.WriteValue("DLCIncludeEngineContent", DLCIncludeEngineContent)
762 Вызывает Writer.WriteValue("CreateReleaseVersion", CreateReleaseVersion)
763 Вызывает Writer.WriteValue("CreateReleaseVersionName", CreateReleaseVersionName)
764 Вызывает Writer.WriteValue("BasedOnReleaseVersionName", BasedOnReleaseVersionName)
765 Вызывает Writer.WriteValue("ReferenceContainerGlobalFileName", ReferenceContainerGlobalFileName)
766 Вызывает Writer.WriteValue("ReferenceContainerCryptoKeysFileName", ReferenceContainerCryptoKeysFileName)
767 Вызывает Writer.WriteValue("OriginalReleaseVersionName", OriginalReleaseVersionName)
768 Вызывает Writer.WriteValue("CreateDLC", CreateDLC)
769 Вызывает Writer.WriteValue("DLCName", DLCName)
770 Вызывает Writer.WriteValue("GenerateChunks", bGenerateChunks)
771 Вызывает Writer.WriteValue("GenerateHttpChunkData", bGenerateHttpChunkData)
772 Вызывает Writer.WriteValue("HttpChunkDataDirectory", HttpChunkDataDirectory)
773 Вызывает Writer.WriteValue("HttpChunkDataReleaseName", HttpChunkDataReleaseName)
774 Вызывает Writer.WriteValue("Archive", bArchive)
775 Вызывает Writer.WriteValue("ArchiveDirectory", ArchiveDir)
776 Вызывает Writer.WriteValue("AdditionalCommandLineParameters", AdditionalCommandLineParameters)
777 Вызывает Writer.WriteValue("IncludePrerequisites", IncludePrerequisites)
778 Вызывает Writer.WriteValue("UseIoStore", bUseIoStore)
779 Вызывает Writer.WriteValue("MakeBinaryConfig", bMakeBinaryConfig)
780 Вызывает Writer.WriteValue("BuildTargetSpecified", BuildTargetSpecified)
781 Вызывает Writer.WriteValue("UseZenStore", bUseZenStore)
782 Вызывает Writer.WriteValue("ImportingZenSnapshot", bImportingZenSnapshot)
783 Вызывает Writer.WriteValue("UseZenStreaming", bUseZenStreaming)
784 Вызывает Writer.WriteValue("UseZenPakStreaming", bUseZenPakStreaming)
785 Вызывает Writer.WriteValue("ZenPakStreamingPath", ZenPakStreamingPath)
786 Вызывает Writer.WriteValue("PreStaged", bUsePreStagedBuild)
787 Вызывает Writer.WriteValue("ClientArchitectures", ClientArchitectures)
788 Вызывает Writer.WriteValue("ServerArchitectures", ServerArchitectures)
789 Вызывает Writer.WriteValue("EditorArchitectures", EditorArchitectures)
790 Вызывает Writer.WriteValue("FastIterate", bFastIterate)
792 Если (AdditionalTargetCommandLineParameters.Num() > 0)
794   Вызывает Writer.WriteObjectStart("AdditionalTargetCommandLineParameters")
795   Перебор — for (const TTuple<EBuildTargetType,FString>& Itr : AdditionalTargetCommandLineParameters)
797     Вызывает Writer.WriteValue(LexToString(Itr.Key), Itr.Value)
799   Вызывает Writer.WriteObjectEnd()
803 Вызывает DefaultLaunchRole->Save(Writer, TEXT("DefaultRole"))
806 Если (LaunchRoles.Num())
808   Вызывает Writer.WriteArrayStart("LaunchRoles")
809   Перебор — for (auto Value : LaunchRoles)
811     Вызывает Value->Save(Writer)
813   Вызывает Writer.WriteArrayEnd()
816 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-951446"></a>

## FLauncherProfileBuildCookRun::FindPlatforms

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 820 · function

```
TArray<FString> FLauncherProfileBuildCookRun::FindPlatforms()
```

AST · строки 820–856

```
822 Объявляет — TArray<FString> Platforms;
823 Если (GetCookMode() == ELauncherProfileCookModes::ByTheBook)
825   Записывает в Platforms значение GetCookedPlatforms()
829 Объявляет — ILauncherDeviceGroupPtr DeviceGroup = GetDeployedDeviceGroup();
830 Объявляет — FName Variant = NAME_None;
833 Объявляет — ITargetDeviceServicesModule& DeviceServiceModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>(TEXT("TargetDeviceServices"));
834 Объявляет — TSharedRef<ITargetDeviceProxyManager> DeviceProxyManager = DeviceServiceModule.GetDeviceProxyManager();
836 Если (DeviceGroup.IsValid() && Platforms.Num() < 1)
838   Объявляет — const TArray<FString>& Devices = DeviceGroup->GetDeviceIDs();
840   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
842     Объявляет — const FString& DeviceId = Devices[DeviceIndex];
844     Объявляет — TSharedPtr<ITargetDeviceProxy> DeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DeviceId);
846     Если (DeviceProxy.IsValid())
849       Записывает в Variant значение DeviceProxy->GetTargetDeviceVariant(DeviceId)
850       Вызывает Platforms.AddUnique(DeviceProxy->GetTargetPlatformName(Variant))
855 Возвращает Platforms
```

<a id="sym-951447"></a>

## FLauncherProfileBuildCookRun::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 871 · function

```
bool FLauncherProfileBuildCookRun::Load(const FJsonObject & Object)
```

Возвращает результат Load с аргументами Object, LAUNCHERSERVICES_FINAL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает Load(Object, LAUNCHERSERVICES_FINAL)
```

<a id="sym-951448"></a>

## FLauncherProfileBuildCookRun::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 876 · function

```
bool FLauncherProfileBuildCookRun::Load(const FJsonObject & Object,int32 ProfileVersion)
```

AST · строки 876–1179

```
881 Объявляет — EVersion Version = EVersion::PreInnerBuildCookRun;
882 Если (ProfileVersion >= LAUNCHERSERVICES_INNERBUILDCOOKRUN)
884   Записывает в Version значение (EVersion)Object.GetNumberField(TEXT("Version"))
885   Если (Version > EVersion::Latest)
887     Возвращает false
891 Если (Version >= EVersion::Original)
894   Записывает в InternalName значение Object.GetStringField(TEXT("InternalName"))
895   Записывает в UATCommand значение Object.GetStringField(TEXT("UATCommand"))
896   Записывает в UATCommandLine значение Object.GetStringField(TEXT("UATCommandLine"))
897   Записывает в bEnabled значение Object.GetBoolField(TEXT("Enabled"))
898   Записывает в Order значение Object.GetIntegerField(TEXT("Order"))
899   Записывает в Description значение Object.GetStringField(TEXT("Description"))
901 Записывает в UserTypeName значение InternalName
902 Если (Version >= EVersion::AddUserTypeName)
904   Записывает в UserTypeName значение Object.GetStringField(TEXT("UserTypeName"))
907 Записывает в BuildConfiguration значение (EBuildConfiguration)((int32)Object.GetNumberField(TEXT("BuildConfiguration")))
908 Записывает в CookConfiguration значение (EBuildConfiguration)((int32)Object.GetNumberField(TEXT("CookConfiguration")))
909 Записывает в CookOptions значение Object.GetStringField(TEXT("CookOptions"))
910 Записывает в CookMode значение (TEnumAsByte<ELauncherProfileCookModes::Type>)((int32)Object.GetNumberField(TEXT("CookMode")))
911 Записывает в CookUnversioned значение Object.GetBoolField(TEXT("CookUnversioned"))
913 Вызывает CookedCultures.Reset()
914 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Cultures = NULL;
915 Если (Object.TryGetArrayField(TEXT("CookedCultures"), Cultures))
917   Перебор — for (auto Value : *Cultures)
919     Вызывает CookedCultures.Add(Value->AsString())
923 Вызывает CookedMaps.Reset()
924 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Maps = NULL;
925 Если (Object.TryGetArrayField(TEXT("CookedMaps"), Maps))
927   Перебор — for (auto Value : *Maps)
929     Вызывает CookedMaps.Add(Value->AsString())
933 Вызывает CookedPlatforms.Reset()
934 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Platforms = NULL;
935 Если (Object.TryGetArrayField(TEXT("CookedPlatforms"), Platforms))
937   Перебор — for (auto Value : *Platforms)
939     Вызывает CookedPlatforms.Add(Value->AsString())
943 Записывает в DeployStreamingServer значение Object.GetBoolField(TEXT("DeployStreamingServer"))
944 Записывает в DeployWithUnrealPak значение Object.GetBoolField(TEXT("DeployWithUnrealPak"))
945 Вызывает FGuid::Parse(Object.GetStringField(TEXT("DeployedDeviceGroupId")), DeployedDeviceGroupId)
946 Записывает в DeploymentMode значение (TEnumAsByte<ELauncherProfileDeploymentModes::Type>)((int32)Object.GetNumberField(TEXT("DeploymentMode")))
947 Записывает в HideFileServerWindow значение Object.GetBoolField(TEXT("HideFileServerWindow"))
948 Записывает в LaunchMode значение (TEnumAsByte<ELauncherProfileLaunchModes::Type>)((int32)Object.GetNumberField(TEXT("LaunchMode")))
949 Записывает в PackagingMode значение (TEnumAsByte<ELauncherProfilePackagingModes::Type>)((int32)Object.GetNumberField(TEXT("PackagingMode")))
950 Записывает в PackageDir значение Object.GetStringField(TEXT("PackageDir"))
952 Объявляет — int64 BuildModeValue;
953 Если (Object.TryGetNumberField(TEXT("BuildMode"), BuildModeValue))
955   Записывает в BuildMode значение (TEnumAsByte<ELauncherProfileBuildModes::Type>)(int32)BuildModeValue
957 Иначе
959   Записывает в BuildMode значение Object.GetBoolField(TEXT("BuildGame")) ? ELauncherProfileBuildModes::Build : ELauncherProfileBuildModes::DoNotBuild
962 Записывает в ForceClose значение Object.GetBoolField(TEXT("ForceClose"))
963 Записывает в Timeout значение (uint32)Object.GetNumberField(TEXT("Timeout"))
964 Записывает в Compressed значение Object.GetBoolField(TEXT("Compressed"))
966 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDENCRYPTINIFILES)
968   Записывает в EncryptIniFiles значение Object.GetBoolField(TEXT("EncryptIniFiles"))
969   Записывает в ForDistribution значение Object.GetBoolField(TEXT("ForDistribution"))
971 Иначе
973   Записывает в EncryptIniFiles значение false
974   Записывает в ForDistribution значение false
977 Записывает в DefaultDeployPlatform значение *(Object.GetStringField(TEXT("DeployPlatform")))
978 Записывает в bSkipCookingEditorContent значение Object.GetBoolField(TEXT("SkipCookingEditorContent"))
979 Записывает в DeployIncremental значение Object.GetBoolField(TEXT("DeployIncremental"))
980 Записывает в GeneratePatch значение Object.GetBoolField(TEXT("GeneratePatch"))
982 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDMULTILEVELPATCHING)
984   Записывает в AddPatchLevel значение Object.GetBoolField(TEXT("AddPatchLevel"))
986 Иначе
988   Записывает в AddPatchLevel значение false
991 Записывает в DLCIncludeEngineContent значение Object.GetBoolField(TEXT("DLCIncludeEngineContent"))
992 Записывает в CreateReleaseVersion значение Object.GetBoolField(TEXT("CreateReleaseVersion"))
993 Записывает в CreateReleaseVersionName значение Object.GetStringField(TEXT("CreateReleaseVersionName"))
994 Записывает в BasedOnReleaseVersionName значение Object.GetStringField(TEXT("BasedOnReleaseVersionName"))
996 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDREFERENCECONTAINERS)
998   Записывает в ReferenceContainerCryptoKeysFileName значение Object.GetStringField(TEXT("ReferenceContainerCryptoKeysFileName"))
999   Записывает в ReferenceContainerGlobalFileName значение Object.GetStringField(TEXT("ReferenceContainerGlobalFileName"))
1001 Иначе
1003   Вызывает ReferenceContainerCryptoKeysFileName.Empty()
1004   Вызывает ReferenceContainerGlobalFileName.Empty()
1007 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDORIGINALRELEASEVERSION)
1009   Записывает в OriginalReleaseVersionName значение Object.GetStringField(TEXT("OriginalReleaseVersionName"))
1011 Иначе
1013   Вызывает OriginalReleaseVersionName.Empty()
1016 Записывает в CreateDLC значение Object.GetBoolField(TEXT("CreateDLC"))
1017 Записывает в DLCName значение Object.GetStringField(TEXT("DLCName"))
1018 Записывает в bGenerateChunks значение Object.GetBoolField(TEXT("GenerateChunks"))
1019 Записывает в bGenerateHttpChunkData значение Object.GetBoolField(TEXT("GenerateHttpChunkData"))
1020 Записывает в HttpChunkDataDirectory значение Object.GetStringField(TEXT("HttpChunkDataDirectory"))
1021 Записывает в HttpChunkDataReleaseName значение Object.GetStringField(TEXT("HttpChunkDataReleaseName"))
1023 Если (ProfileVersion >= LAUNCHERSERVICES_ADDARCHIVE)
1025   Записывает в bArchive значение Object.GetBoolField(TEXT("Archive"))
1026   Записывает в ArchiveDir значение Object.GetStringField(TEXT("ArchiveDirectory"))
1028 Иначе
1030   Записывает в bArchive значение false
1031   Записывает в ArchiveDir значение TEXT("")
1034 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDADDITIONALCOMMANDLINE)
1036   Записывает в AdditionalCommandLineParameters значение Object.GetStringField(TEXT("AdditionalCommandLineParameters"))
1038 Иначе
1040   Записывает в AdditionalCommandLineParameters значение TEXT("")
1043 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDINCLUDEPREREQUISITES)
1045   Записывает в IncludePrerequisites значение Object.GetBoolField(TEXT("IncludePrerequisites"))
1048 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDUSEIOSTORE)
1050   Записывает в bUseIoStore значение Object.GetBoolField(TEXT("UseIoStore"))
1053 Если (ProfileVersion >= LAUNCHERSERVICES_ADDEDMAKEBINARYCONFIG)
1055   Записывает в bMakeBinaryConfig значение Object.GetBoolField(TEXT("MakeBinaryConfig"))
1058 Объявляет — FString BuildTargetName;
1059 Если (ProfileVersion >= LAUNCHERSERVICES_ADDBUILDTARGETNAME)
1061   Записывает в BuildTargetSpecified значение Object.GetBoolField(TEXT("BuildTargetSpecified"))
1062   Если (ProfileVersion < LAUNCHERSERVICES_ADDMULTIPLEBUILDTARGETS)
1064     Записывает в BuildTargetName значение Object.GetStringField(TEXT("BuildTargetName"))
1065     Если (!BuildTargetName.IsEmpty())
1067       Вызывает BuildTargets.Add(BuildTargetName)
1072 Если (ProfileVersion >= LAUNCHERSERVICES_ADDZENOPTIONS)
1074   Записывает в bUseZenStore значение Object.GetBoolField(TEXT("UseZenStore"))
1075   Записывает в bImportingZenSnapshot значение Object.GetBoolField(TEXT("ImportingZenSnapshot"))
1076   Записывает в bUseZenPakStreaming значение Object.GetBoolField(TEXT("UseZenPakStreaming"))
1077   Записывает в ZenPakStreamingPath значение Object.GetStringField(TEXT("ZenPakStreamingPath"))
1080 Если (ProfileVersion >= LAUNCHERSERVICES_ADDZENSTREAMINGOPTIONS)
1082   Записывает в bUseZenStreaming значение Object.GetBoolField(TEXT("UseZenStreaming"))
1085 Если (ProfileVersion >= LAUNCHERSERVICES_ADDBUILDARCHITECTURE)
1087   Вызывает ClientArchitectures.Reset()
1088   Вызывает ServerArchitectures.Reset()
1089   Вызывает EditorArchitectures.Reset()
1090   Вызывает Object.TryGetStringArrayField(TEXT("ClientArchitectures"), ClientArchitectures)
1091   Вызывает Object.TryGetStringArrayField(TEXT("ServerArchitectures"), ServerArchitectures)
1092   Вызывает Object.TryGetStringArrayField(TEXT("EditorArchitectures"), EditorArchitectures)
1095 Если (ProfileVersion >= LAUNCHERSERVICES_INCREMENTALCOOKMODE && ProfileVersion < LAUNCHERSERVICES_REMOVEDINCREMENTALCOOKMODE)
1097   Объявляет — ELauncherProfileIncrementalCookMode::Type IncrementalCookMode = (TEnumAsByte<ELauncherProfileIncrementalCookMode::Type>)((int32)Object.GetNumberField(TEXT("IncrementalCookMode")));
1098   Записывает в CookIncremental значение (IncrementalCookMode != ELauncherProfileIncrementalCookMode::None)
1100 Иначе
1100   Если (ProfileVersion < LAUNCHERSERVICES_INCREMENTALCOOKMODE || ProfileVersion >= LAUNCHERSERVICES_REMOVEDINCREMENTALCOOKMODE)
1102     Записывает в CookIncremental значение Object.GetBoolField(TEXT("CookIncremental"))
1105 Если (ProfileVersion >= LAUNCHERSERVICES_FASTITERATE)
1107   Записывает в bFastIterate значение Object.GetBoolField(TEXT("FastIterate"))
1110 Если (ProfileVersion >= LAUNCHERSERVICES_ADDMULTIPLEBUILDTARGETS)
1112   Вызывает BuildTargets.Reset()
1113   Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonValues = NULL;
1114   Если (Object.TryGetArrayField(TEXT("BuildTargets"), JsonValues))
1116     Перебор — for (auto Value : *JsonValues)
1118       Вызывает BuildTargets.Add(Value->AsString())
1122   Если (BuildTargets.Num() == 0 && !BuildTargetName.IsEmpty())
1124     Вызывает BuildTargets.Add(BuildTargetName)
1128   Вызывает AdditionalTargetCommandLineParameters.Reset()
1129   Объявляет — const TSharedPtr<FJsonObject>* AdditionalTargetCommandLineParametersObject;
1130   Если (Object.TryGetObjectField(TEXT("AdditionalTargetCommandLineParameters"), AdditionalTargetCommandLineParametersObject))
1132     Перебор — for (const auto& KeyPairs : (*AdditionalTargetCommandLineParametersObject)->Values)
1134       Объявляет — EBuildTargetType BuildTarget;
1135       Если (LexTryParseString(BuildTarget, *KeyPairs.Key))
1137         Вызывает AdditionalTargetCommandLineParameters.Add(BuildTarget, KeyPairs.Value->AsString())
1143 Если (ProfileVersion >= LAUNCHERSERVICES_ADDPRESTAGED)
1145   Записывает в bUsePreStagedBuild значение Object.GetBoolField(TEXT("PreStaged"))
1149 Объявляет — TSharedPtr<FJsonObject> Role = Object.GetObjectField(TEXT("DefaultRole"));
1150 Вызывает DefaultLaunchRole->Load(*(Role.Get()))
1153 Вызывает DeployedDeviceGroup.Reset()
1154 Вызывает LaunchRoles.Reset()
1155 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Roles = NULL;
1156 Если (Object.TryGetArrayField(TEXT("LaunchRoles"), Roles))
1158   Перебор — for (auto Value : *Roles)
1160     Вызывает LaunchRoles.Add(MakeShareable(new FLauncherProfileLaunchRole(*(Value->AsObject().Get()))))
1164 Если (DefaultDeployPlatform != NAME_None)
1166   Вызывает SetDefaultDeployPlatform(DefaultDeployPlatform)
1169 Объявляет — ILauncherDeviceGroupPtr DeviceGroup = LauncherProfileManager->GetDeviceGroup(DeployedDeviceGroupId);
1170 Если (!DeviceGroup.IsValid())
1172   Записывает в DeviceGroup значение LauncherProfileManager->AddNewDeviceGroup()
1174 Вызывает SetDeployedDeviceGroup(DeviceGroup)
1176 Вызывает Validate()
1178 Возвращает true
```

<a id="sym-951449"></a>

## FLauncherProfileBuildCookRun::SetDefaults

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1181 · function

```
void FLauncherProfileBuildCookRun::SetDefaults()
```

AST · строки 1181–1263

```
1183 Записывает в AdditionalCommandLineParameters значение FString()
1187 Записывает в BuildConfiguration значение EBuildConfiguration::Development
1189 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1192 Записывает в BuildMode значение ELauncherProfileBuildModes::Auto
1193 Записывает в bFastIterate значение false
1194 Записывает в BuildTargetSpecified значение false
1197 Записывает в CookConfiguration значение FApp::GetBuildConfiguration()
1198 Записывает в CookMode значение ELauncherProfileCookModes::OnTheFly
1199 Записывает в CookOptions значение FString()
1200 Записывает в CookIncremental значение false
1201 Записывает в IterateSharedCookedBuild значение false
1202 Записывает в CookUnversioned значение true
1203 Записывает в Compressed значение true
1204 Записывает в EncryptIniFiles значение false
1205 Записывает в ForDistribution значение false
1206 Вызывает CookedCultures.Reset()
1207 Вызывает CookedCultures.Add(I18N.GetCurrentCulture()->GetName())
1208 Вызывает CookedMaps.Reset()
1209 Вызывает CookedPlatforms.Reset()
1210 Вызывает BuildTargets.Reset()
1211 Записывает в bSkipCookingEditorContent значение false
1212 Записывает в ForceClose значение true
1213 Записывает в Timeout значение 60
1215 Записывает в bArchive значение false
1216 Записывает в ArchiveDir значение TEXT("")
1219 Вызывает DeployedDeviceGroup.Reset()
1220 Записывает в DeploymentMode значение ELauncherProfileDeploymentModes::CopyToDevice
1221 Записывает в DeployStreamingServer значение false
1222 Записывает в IncludePrerequisites значение false
1223 Записывает в DeployWithUnrealPak значение false
1224 Записывает в DeployedDeviceGroupId значение FGuid()
1225 Записывает в HideFileServerWindow значение false
1226 Записывает в DeployIncremental значение false
1228 Записывает в CreateReleaseVersion значение false
1229 Записывает в GeneratePatch значение false
1230 Записывает в AddPatchLevel значение false
1231 Записывает в CreateDLC значение false
1232 Записывает в DLCIncludeEngineContent значение false
1234 Записывает в bGenerateChunks значение false
1235 Записывает в bGenerateHttpChunkData значение false
1236 Записывает в HttpChunkDataDirectory значение TEXT("")
1237 Записывает в HttpChunkDataReleaseName значение TEXT("")
1240 Записывает в DefaultDeployPlatform значение NAME_None
1241 Записывает в LaunchMode значение ELauncherProfileLaunchModes::DefaultRole
1242 Вызывает DefaultLaunchRole->SetCommandLine(FString())
1243 Вызывает DefaultLaunchRole->SetInitialCulture(I18N.GetCurrentCulture()->GetName())
1244 Вызывает DefaultLaunchRole->SetInitialMap(FString())
1245 Вызывает DefaultLaunchRole->SetName(TEXT("Default Role"))
1246 Вызывает DefaultLaunchRole->SetInstanceType(ELauncherProfileRoleInstanceTypes::StandaloneClient)
1247 Вызывает DefaultLaunchRole->SetVsyncEnabled(false)
1248 Вызывает LaunchRoles.Reset()
1251 Записывает в PackagingMode значение ELauncherProfilePackagingModes::DoNotPackage
1253 Записывает в bUseIoStore значение false
1254 Записывает в bUseZenStore значение false
1255 Записывает в bImportingZenSnapshot значение false
1256 Записывает в bUseZenStreaming значение false
1257 Записывает в bUseZenPakStreaming значение false
1258 Записывает в bUsePreStagedBuild значение false
1259 Записывает в bIsDeviceASimulator значение false
1260 Записывает в bMakeBinaryConfig значение false
1262 Записывает в Description значение NSLOCTEXT("FLauncherProfileBuildCookRun", "DefaultDescripton", "Build, Cook & Run").ToString()
```

<a id="sym-951450"></a>

## FLauncherProfileBuildCookRun::SetBuildMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1265 · function

```
void FLauncherProfileBuildCookRun::SetBuildMode(ELauncherProfileBuildModes::Type Mode)
```

AST · строки 1265–1273

```
1267 Если (BuildMode != Mode)
1269   Записывает в BuildMode значение Mode
1271   Вызывает Validate()
```

<a id="sym-951451"></a>

## FLauncherProfileBuildCookRun::SetFastIterate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1275 · function

```
void FLauncherProfileBuildCookRun::SetFastIterate(bool Enable)
```

Выполняет присваивание bFastIterate из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1275–1278

```
1277 Записывает в bFastIterate значение Enable
```

<a id="sym-951452"></a>

## FLauncherProfileBuildCookRun::SetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1280 · function

```
void FLauncherProfileBuildCookRun::SetAdditionalCommandLineParameters(const FString & Params)
```

AST · строки 1280–1288

```
1282 Если (AdditionalCommandLineParameters != Params)
1284   Записывает в AdditionalCommandLineParameters значение Params
1286   Вызывает Validate()
```

<a id="sym-951453"></a>

## FLauncherProfileBuildCookRun::SetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1290 · function

```
void FLauncherProfileBuildCookRun::SetAdditionalTargetCommandLineParameters(const FString & Params,EBuildTargetType BuildTargetType)
```

AST · строки 1290–1308

```
1292 Вызывает check( BuildTargetType != EBuildTargetType::Unknown)
1294 Объявляет — FString CurrentParams = GetAdditionalTargetCommandLineParameters(BuildTargetType);
1295 Если (CurrentParams != Params)
1297   Если (Params.IsEmpty())
1299     Вызывает AdditionalTargetCommandLineParameters.Remove(BuildTargetType)
1301   Иначе
1303     Вызывает AdditionalTargetCommandLineParameters.Add(BuildTargetType, Params)
1306   Вызывает Validate()
```

<a id="sym-951454"></a>

## FLauncherProfileBuildCookRun::SetBuildConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1312 · function

```
void FLauncherProfileBuildCookRun::SetBuildConfiguration(EBuildConfiguration Configuration)
```

AST · строки 1312–1320

```
1314 Если (BuildConfiguration != Configuration)
1316   Записывает в BuildConfiguration значение Configuration
1318   Вызывает Validate()
```

<a id="sym-951455"></a>

## FLauncherProfileBuildCookRun::SetBuildTargetSpecified

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1322 · function

```
void FLauncherProfileBuildCookRun::SetBuildTargetSpecified(bool Specified)
```

AST · строки 1322–1329

```
1324 Если (BuildTargetSpecified != Specified)
1326   Записывает в BuildTargetSpecified значение Specified
1327   Вызывает Validate()
```

<a id="sym-951456"></a>

## FLauncherProfileBuildCookRun::SetCookConfiguration

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1331 · function

```
void FLauncherProfileBuildCookRun::SetCookConfiguration(EBuildConfiguration Configuration)
```

AST · строки 1331–1339

```
1333 Если (CookConfiguration != Configuration)
1335   Записывает в CookConfiguration значение Configuration
1337   Вызывает Validate()
```

<a id="sym-951457"></a>

## FLauncherProfileBuildCookRun::SetCookMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1341 · function

```
void FLauncherProfileBuildCookRun::SetCookMode(ELauncherProfileCookModes::Type Mode)
```

AST · строки 1341–1349

```
1343 Если (CookMode != Mode)
1345   Записывает в CookMode значение Mode
1347   Вызывает Validate()
```

<a id="sym-951458"></a>

## FLauncherProfileBuildCookRun::SetCookOptions

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1351 · function

```
void FLauncherProfileBuildCookRun::SetCookOptions(const FString & Options)
```

AST · строки 1351–1359

```
1353 Если (CookOptions != Options)
1355   Записывает в CookOptions значение Options
1357   Вызывает Validate()
```

<a id="sym-951459"></a>

## FLauncherProfileBuildCookRun::SetSkipCookingEditorContent

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1361 · function

```
void FLauncherProfileBuildCookRun::SetSkipCookingEditorContent(const bool InSkipCookingEditorContent)
```

AST · строки 1361–1368

```
1363 Если (bSkipCookingEditorContent != InSkipCookingEditorContent)
1365   Записывает в bSkipCookingEditorContent значение InSkipCookingEditorContent
1366   Вызывает Validate()
```

<a id="sym-951460"></a>

## FLauncherProfileBuildCookRun::SetDeployWithUnrealPak

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1370 · function

```
void FLauncherProfileBuildCookRun::SetDeployWithUnrealPak(bool UseUnrealPak)
```

AST · строки 1370–1378

```
1372 Если (DeployWithUnrealPak != UseUnrealPak)
1374   Записывает в DeployWithUnrealPak значение UseUnrealPak
1376   Вызывает Validate()
```

<a id="sym-951461"></a>

## FLauncherProfileBuildCookRun::SetGenerateChunks

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1380 · function

```
void FLauncherProfileBuildCookRun::SetGenerateChunks(bool bInGenerateChunks)
```

AST · строки 1380–1387

```
1382 Если (bGenerateChunks != bInGenerateChunks)
1384   Записывает в bGenerateChunks значение bInGenerateChunks
1385   Вызывает Validate()
```

<a id="sym-951462"></a>

## FLauncherProfileBuildCookRun::SetGenerateHttpChunkData

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1389 · function

```
void FLauncherProfileBuildCookRun::SetGenerateHttpChunkData(bool bInGenerateHttpChunkData)
```

AST · строки 1389–1396

```
1391 Если (bGenerateHttpChunkData != bInGenerateHttpChunkData)
1393   Записывает в bGenerateHttpChunkData значение bInGenerateHttpChunkData
1394   Вызывает Validate()
```

<a id="sym-951463"></a>

## FLauncherProfileBuildCookRun::SetHttpChunkDataDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1398 · function

```
void FLauncherProfileBuildCookRun::SetHttpChunkDataDirectory(const FString & InHttpChunkDataDirectory)
```

AST · строки 1398–1405

```
1400 Если (HttpChunkDataDirectory != InHttpChunkDataDirectory)
1402   Записывает в HttpChunkDataDirectory значение InHttpChunkDataDirectory
1403   Вызывает Validate()
```

<a id="sym-951464"></a>

## FLauncherProfileBuildCookRun::SetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1407 · function

```
void FLauncherProfileBuildCookRun::SetHttpChunkDataReleaseName(const FString & InHttpChunkDataReleaseName)
```

AST · строки 1407–1414

```
1409 Если (HttpChunkDataReleaseName != InHttpChunkDataReleaseName)
1411   Записывает в HttpChunkDataReleaseName значение InHttpChunkDataReleaseName
1412   Вызывает Validate()
```

<a id="sym-951465"></a>

## FLauncherProfileBuildCookRun::SetDeployedDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1416 · function

```
void FLauncherProfileBuildCookRun::SetDeployedDeviceGroup(const ILauncherDeviceGroupPtr & DeviceGroup)
```

AST · строки 1416–1441

```
1418 Если (DeployedDeviceGroup.IsValid())
1420   Вызывает DeployedDeviceGroup->OnDeviceAdded().Remove(OnLauncherDeviceGroupDeviceAddedDelegateHandle)
1421   Вызывает DeployedDeviceGroup->OnDeviceRemoved().Remove(OnLauncherDeviceGroupDeviceRemoveDelegateHandle)
1423 Записывает в DeployedDeviceGroup значение DeviceGroup
1424 Если (DeployedDeviceGroup.IsValid())
1426   Записывает в OnLauncherDeviceGroupDeviceAddedDelegateHandle значение DeployedDeviceGroup->OnDeviceAdded().AddRaw(this, &FLauncherProfileBuildCookRun::OnLauncherDeviceGroupDeviceAdded)
1427   Записывает в OnLauncherDeviceGroupDeviceRemoveDelegateHandle значение DeployedDeviceGroup->OnDeviceRemoved().AddRaw(this, &FLauncherProfileBuildCookRun::OnLauncherDeviceGroupDeviceRemove)
1428   Записывает в DeployedDeviceGroupId значение DeployedDeviceGroup->GetId()
1430 Иначе
1432   Записывает в DeployedDeviceGroupId значение FGuid()
1435 Если (DefaultDeployPlatform != NAME_None)
1437   Вызывает SetDefaultDeployPlatform(DefaultDeployPlatform)
1440 Вызывает Validate()
```

<a id="sym-951466"></a>

## FLauncherProfileBuildCookRun::SetDeploymentMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1443 · function

```
void FLauncherProfileBuildCookRun::SetDeploymentMode(ELauncherProfileDeploymentModes::Type Mode)
```

AST · строки 1443–1451

```
1445 Если (DeploymentMode != Mode)
1447   Записывает в DeploymentMode значение Mode
1449   Вызывает Validate()
```

<a id="sym-951467"></a>

## FLauncherProfileBuildCookRun::SetForceClose

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1453 · function

```
void FLauncherProfileBuildCookRun::SetForceClose(bool Close)
```

AST · строки 1453–1460

```
1455 Если (ForceClose != Close)
1457   Записывает в ForceClose значение Close
1458   Вызывает Validate()
```

<a id="sym-951468"></a>

## FLauncherProfileBuildCookRun::SetHideFileServerWindow

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1462 · function

```
void FLauncherProfileBuildCookRun::SetHideFileServerWindow(bool Hide)
```

Выполняет присваивание HideFileServerWindow из Hide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1462–1465

```
1464 Записывает в HideFileServerWindow значение Hide
```

<a id="sym-951469"></a>

## FLauncherProfileBuildCookRun::SetIncrementalCooking

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1467 · function

```
void FLauncherProfileBuildCookRun::SetIncrementalCooking(bool Incremental)
```

AST · строки 1467–1474

```
1469 Если (Incremental != CookIncremental)
1471   Записывает в CookIncremental значение Incremental
1472   Вызывает Validate()
```

<a id="sym-951470"></a>

## FLauncherProfileBuildCookRun::SetIterateSharedCookedBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1476 · function

```
void FLauncherProfileBuildCookRun::SetIterateSharedCookedBuild(bool SharedCookedBuild)
```

AST · строки 1476–1484

```
1478 Если (IterateSharedCookedBuild != SharedCookedBuild)
1480   Записывает в IterateSharedCookedBuild значение SharedCookedBuild
1482   Вызывает Validate()
```

<a id="sym-951471"></a>

## FLauncherProfileBuildCookRun::SetCompressed

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1486 · function

```
void FLauncherProfileBuildCookRun::SetCompressed(bool Enabled)
```

AST · строки 1486–1494

```
1488 Если (Compressed != Enabled)
1490   Записывает в Compressed значение Enabled
1492   Вызывает Validate()
```

<a id="sym-951472"></a>

## FLauncherProfileBuildCookRun::SetForDistribution

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1496 · function

```
void FLauncherProfileBuildCookRun::SetForDistribution(bool Enabled)
```

AST · строки 1496–1504

```
1498 Если (ForDistribution != Enabled)
1500   Записывает в ForDistribution значение Enabled
1502   Вызывает Validate()
```

<a id="sym-951473"></a>

## FLauncherProfileBuildCookRun::SetEncryptingIniFiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1506 · function

```
void FLauncherProfileBuildCookRun::SetEncryptingIniFiles(bool Enabled)
```

AST · строки 1506–1514

```
1508 Если (EncryptIniFiles != Enabled)
1510   Записывает в EncryptIniFiles значение Enabled
1512   Вызывает Validate()
```

<a id="sym-951474"></a>

## FLauncherProfileBuildCookRun::SetIncrementalDeploying

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1516 · function

```
void FLauncherProfileBuildCookRun::SetIncrementalDeploying(bool Incremental)
```

AST · строки 1516–1524

```
1518 Если (DeployIncremental != Incremental)
1520   Записывает в DeployIncremental значение Incremental
1522   Вызывает Validate()
```

<a id="sym-951475"></a>

## FLauncherProfileBuildCookRun::SetLaunchMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1526 · function

```
void FLauncherProfileBuildCookRun::SetLaunchMode(ELauncherProfileLaunchModes::Type Mode)
```

AST · строки 1526–1534

```
1528 Если (LaunchMode != Mode)
1530   Записывает в LaunchMode значение Mode
1532   Вызывает Validate()
```

<a id="sym-951476"></a>

## FLauncherProfileBuildCookRun::SetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1536 · function

```
void FLauncherProfileBuildCookRun::SetDescription(const FString & NewDescription)
```

Выполняет присваивание Description из NewDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1536–1539

```
1538 Записывает в Description значение NewDescription
```

<a id="sym-951477"></a>

## FLauncherProfileBuildCookRun::SetPackagingMode

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1541 · function

```
void FLauncherProfileBuildCookRun::SetPackagingMode(ELauncherProfilePackagingModes::Type Mode)
```

AST · строки 1541–1549

```
1543 Если (PackagingMode != Mode)
1545   Записывает в PackagingMode значение Mode
1547   Вызывает Validate()
```

<a id="sym-951478"></a>

## FLauncherProfileBuildCookRun::SetPackageDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1551 · function

```
void FLauncherProfileBuildCookRun::SetPackageDirectory(const FString & Dir)
```

AST · строки 1551–1559

```
1553 Если (PackageDir != Dir)
1555   Записывает в PackageDir значение Dir
1557   Вызывает Validate()
```

<a id="sym-951479"></a>

## FLauncherProfileBuildCookRun::SetArchive

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1561 · function

```
void FLauncherProfileBuildCookRun::SetArchive(bool bInArchive)
```

AST · строки 1561–1569

```
1563 Если (bInArchive != bArchive)
1565   Записывает в bArchive значение bInArchive
1567   Вызывает Validate()
```

<a id="sym-951480"></a>

## FLauncherProfileBuildCookRun::SetArchiveDirectory

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1571 · function

```
void FLauncherProfileBuildCookRun::SetArchiveDirectory(const FString & Dir)
```

AST · строки 1571–1579

```
1573 Если (ArchiveDir != Dir)
1575   Записывает в ArchiveDir значение Dir
1577   Вызывает Validate()
```

<a id="sym-951481"></a>

## FLauncherProfileBuildCookRun::SetStreamingFileServer

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1581 · function

```
void FLauncherProfileBuildCookRun::SetStreamingFileServer(bool Streaming)
```

AST · строки 1581–1589

```
1583 Если (DeployStreamingServer != Streaming)
1585   Записывает в DeployStreamingServer значение Streaming
1587   Вызывает Validate()
```

<a id="sym-951482"></a>

## FLauncherProfileBuildCookRun::SetIncludePrerequisites

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1591 · function

```
void FLauncherProfileBuildCookRun::SetIncludePrerequisites(bool InValue)
```

AST · строки 1591–1599

```
1593 Если (IncludePrerequisites != InValue)
1595   Записывает в IncludePrerequisites значение InValue
1597   Вызывает Validate()
```

<a id="sym-951483"></a>

## FLauncherProfileBuildCookRun::SetTimeout

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1601 · function

```
void FLauncherProfileBuildCookRun::SetTimeout(uint32 InTime)
```

AST · строки 1601–1609

```
1603 Если (Timeout != InTime)
1605   Записывает в Timeout значение InTime
1607   Вызывает Validate()
```

<a id="sym-951484"></a>

## FLauncherProfileBuildCookRun::SetUnversionedCooking

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1611 · function

```
void FLauncherProfileBuildCookRun::SetUnversionedCooking(bool Unversioned)
```

AST · строки 1611–1619

```
1613 Если (CookUnversioned != Unversioned)
1615   Записывает в CookUnversioned значение Unversioned
1617   Вызывает Validate()
```

<a id="sym-951485"></a>

## FLauncherProfileBuildCookRun::SetGeneratePatch

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1621 · function

```
void FLauncherProfileBuildCookRun::SetGeneratePatch(bool InGeneratePatch)
```

Выполняет присваивание GeneratePatch из InGeneratePatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1621–1624

```
1623 Записывает в GeneratePatch значение InGeneratePatch
```

<a id="sym-951486"></a>

## FLauncherProfileBuildCookRun::SetAddPatchLevel

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1626 · function

```
void FLauncherProfileBuildCookRun::SetAddPatchLevel(bool InAddPatchLevel)
```

Выполняет присваивание AddPatchLevel из InAddPatchLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1626–1629

```
1628 Записывает в AddPatchLevel значение InAddPatchLevel
```

<a id="sym-951487"></a>

## FLauncherProfileBuildCookRun::SetUseIoStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1631 · function

```
void FLauncherProfileBuildCookRun::SetUseIoStore(bool bInUseIoStore)
```

AST · строки 1631–1641

```
1633 Записывает в bUseIoStore значение bInUseIoStore
1635 Если (bUseIoStore)
1637   Вызывает SetDeployWithUnrealPak(true)
1640 Вызывает Validate()
```

<a id="sym-951488"></a>

## FLauncherProfileBuildCookRun::IsUsingIoStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1643 · function

```
bool FLauncherProfileBuildCookRun::IsUsingIoStore() const
```

AST · строки 1643–1646

```
1645 Возвращает bUseIoStore
```

<a id="sym-951489"></a>

## FLauncherProfileBuildCookRun::SetUseZenStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1648 · function

```
void FLauncherProfileBuildCookRun::SetUseZenStore(bool bInUseZenStore)
```

AST · строки 1648–1653

```
1650 Записывает в bUseZenStore значение bInUseZenStore
1652 Вызывает Validate()
```

<a id="sym-951490"></a>

## FLauncherProfileBuildCookRun::IsUsingZenStore

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1655 · function

```
bool FLauncherProfileBuildCookRun::IsUsingZenStore() const
```

AST · строки 1655–1658

```
1657 Возвращает bUseZenStore
```

<a id="sym-951491"></a>

## FLauncherProfileBuildCookRun::SetImportingZenSnapshot

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1660 · function

```
void FLauncherProfileBuildCookRun::SetImportingZenSnapshot(bool Import)
```

AST · строки 1660–1668

```
1662 Если (bImportingZenSnapshot != Import)
1664   Записывает в bImportingZenSnapshot значение Import
1666   Вызывает Validate()
```

<a id="sym-951492"></a>

## FLauncherProfileBuildCookRun::IsImportingZenSnapshot

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1670 · function

```
bool FLauncherProfileBuildCookRun::IsImportingZenSnapshot() const
```

AST · строки 1670–1673

```
1672 Возвращает bImportingZenSnapshot
```

<a id="sym-951493"></a>

## FLauncherProfileBuildCookRun::IsUsingZenStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1675 · function

```
bool FLauncherProfileBuildCookRun::IsUsingZenStreaming() const
```

AST · строки 1675–1678

```
1677 Возвращает bUseZenStreaming
```

<a id="sym-951494"></a>

## FLauncherProfileBuildCookRun::SetUseZenStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1680 · function

```
void FLauncherProfileBuildCookRun::SetUseZenStreaming(bool UseZenStreaming)
```

AST · строки 1680–1688

```
1682 Если (bUseZenStreaming != UseZenStreaming)
1684   Записывает в bUseZenStreaming значение UseZenStreaming
1686   Вызывает Validate()
```

<a id="sym-951495"></a>

## FLauncherProfileBuildCookRun::SetUseZenPakStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1690 · function

```
void FLauncherProfileBuildCookRun::SetUseZenPakStreaming(bool UseZenPakStreaming)
```

AST · строки 1690–1698

```
1692 Если (bUseZenPakStreaming != UseZenPakStreaming)
1694   Записывает в bUseZenPakStreaming значение UseZenPakStreaming
1696   Вызывает Validate()
```

<a id="sym-951496"></a>

## FLauncherProfileBuildCookRun::IsUsingZenPakStreaming

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1700 · function

```
bool FLauncherProfileBuildCookRun::IsUsingZenPakStreaming() const
```

AST · строки 1700–1707

```
1702 Если (CookMode == ELauncherProfileCookModes::DoNotCook)
1704   Возвращает bUseZenPakStreaming
1706 Возвращает false
```

<a id="sym-951497"></a>

## FLauncherProfileBuildCookRun::SetZenPakStreamingPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1709 · function

```
void FLauncherProfileBuildCookRun::SetZenPakStreamingPath(const FString & Path)
```

AST · строки 1709–1717

```
1711 Если (ZenPakStreamingPath != Path)
1713   Записывает в ZenPakStreamingPath значение Path
1715   Вызывает Validate()
```

<a id="sym-951498"></a>

## FLauncherProfileBuildCookRun::GetZenPakStreamingPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1719 · function

```
FString FLauncherProfileBuildCookRun::GetZenPakStreamingPath() const
```

AST · строки 1719–1722

```
1721 Возвращает ZenPakStreamingPath
```

<a id="sym-951499"></a>

## FLauncherProfileBuildCookRun::SetUsePreStagedBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1724 · function

```
void FLauncherProfileBuildCookRun::SetUsePreStagedBuild(bool UsePreStagedBuild)
```

AST · строки 1724–1731

```
1726 Если (bUsePreStagedBuild != UsePreStagedBuild)
1728   Записывает в bUsePreStagedBuild значение UsePreStagedBuild
1729   Вызывает Validate()
```

<a id="sym-951500"></a>

## FLauncherProfileBuildCookRun::IsUsingPreStagedBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1733 · function

```
bool FLauncherProfileBuildCookRun::IsUsingPreStagedBuild() const
```

AST · строки 1733–1736

```
1735 Возвращает bUsePreStagedBuild
```

<a id="sym-951501"></a>

## FLauncherProfileBuildCookRun::SetDeviceIsASimulator

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1739 · function

```
void FLauncherProfileBuildCookRun::SetDeviceIsASimulator(bool bInIsDeviceASimualtor)
```

Выполняет присваивание bIsDeviceASimulator из bInIsDeviceASimualtor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1739–1742

```
1741 Записывает в bIsDeviceASimulator значение bInIsDeviceASimualtor
```

<a id="sym-951502"></a>

## FLauncherProfileBuildCookRun::IsDeviceASimulator

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1747 · function

```
bool FLauncherProfileBuildCookRun::IsDeviceASimulator() const
```

AST · строки 1747–1750

```
1749 Возвращает bIsDeviceASimulator
```

<a id="sym-951503"></a>

## FLauncherProfileBuildCookRun::SetMakeBinaryConfig

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1752 · function

```
void FLauncherProfileBuildCookRun::SetMakeBinaryConfig(bool bInMakeBinaryConfig)
```

Выполняет присваивание bMakeBinaryConfig из bInMakeBinaryConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1752–1755

```
1754 Записывает в bMakeBinaryConfig значение bInMakeBinaryConfig
```

<a id="sym-951504"></a>

## FLauncherProfileBuildCookRun::MakeBinaryConfig

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1757 · function

```
bool FLauncherProfileBuildCookRun::MakeBinaryConfig() const
```

AST · строки 1757–1760

```
1759 Возвращает bMakeBinaryConfig
```

<a id="sym-951505"></a>

## FLauncherProfileBuildCookRun::SetClientArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1762 · function

```
void FLauncherProfileBuildCookRun::SetClientArchitectures(const TArray<FString> & InArchitectures)
```

Выполняет присваивание ClientArchitectures из InArchitectures. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1762–1765

```
1764 Записывает в ClientArchitectures значение InArchitectures
```

<a id="sym-951506"></a>

## FLauncherProfileBuildCookRun::GetClientArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1767 · function

```
const TArray<FString> & FLauncherProfileBuildCookRun::GetClientArchitectures() const
```

Границы Ctags · строки 1767–1770

```
1769 Возвращает ClientArchitectures
```

<a id="sym-951507"></a>

## FLauncherProfileBuildCookRun::SetServerArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1772 · function

```
void FLauncherProfileBuildCookRun::SetServerArchitectures(const TArray<FString> & InArchitectures)
```

Выполняет присваивание ServerArchitectures из InArchitectures. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1772–1775

```
1774 Записывает в ServerArchitectures значение InArchitectures
```

<a id="sym-951508"></a>

## FLauncherProfileBuildCookRun::GetServerArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1777 · function

```
const TArray<FString> & FLauncherProfileBuildCookRun::GetServerArchitectures() const
```

Границы Ctags · строки 1777–1780

```
1779 Возвращает ServerArchitectures
```

<a id="sym-951509"></a>

## FLauncherProfileBuildCookRun::SetEditorArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1782 · function

```
void FLauncherProfileBuildCookRun::SetEditorArchitectures(const TArray<FString> & InArchitectures)
```

Выполняет присваивание EditorArchitectures из InArchitectures. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1782–1785

```
1784 Записывает в EditorArchitectures значение InArchitectures
```

<a id="sym-951510"></a>

## FLauncherProfileBuildCookRun::GetEditorArchitectures

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1787 · function

```
const TArray<FString> & FLauncherProfileBuildCookRun::GetEditorArchitectures() const
```

Границы Ctags · строки 1787–1790

```
1789 Возвращает EditorArchitectures
```

<a id="sym-951511"></a>

## FLauncherProfileBuildCookRun::GetBuildTargets

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1798 · function

```
TArray<FString> FLauncherProfileBuildCookRun::GetBuildTargets() const
```

AST · строки 1798–1808

```
1800 Если (BuildTargetSpecified)
1802   Возвращает BuildTargets
1804 Иначе
1806   Возвращает TArray<FString>{LauncherProfileManager->GetBuildTarget()}
```

<a id="sym-951512"></a>

## FLauncherProfileBuildCookRun::AddBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1810 · function

```
void FLauncherProfileBuildCookRun::AddBuildTarget(const FString & InBuildTarget)
```

AST · строки 1810–1814

```
1812 Вызывает BuildTargets.AddUnique(InBuildTarget)
1813 Вызывает Validate()
```

<a id="sym-951513"></a>

## FLauncherProfileBuildCookRun::RemoveBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1816 · function

```
void FLauncherProfileBuildCookRun::RemoveBuildTarget(const FString & InBuildTarget)
```

AST · строки 1816–1820

```
1818 Вызывает BuildTargets.Remove(InBuildTarget)
1819 Вызывает Validate()
```

<a id="sym-951514"></a>

## FLauncherProfileBuildCookRun::ClearBuildTargets

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1822 · function

```
void FLauncherProfileBuildCookRun::ClearBuildTargets()
```

AST · строки 1822–1826

```
1824 Вызывает BuildTargets.Reset()
1825 Вызывает Validate()
```

<a id="sym-951515"></a>

## FLauncherProfileBuildCookRun::SetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1833 · function

```
void FLauncherProfileBuildCookRun::SetUATCommand(const TCHAR * InUATCommand)
```

AST · строки 1833–1840

```
1835 Записывает в UATCommand значение InUATCommand
1836 Если (Profile)
1838   Вызывает Profile->Validate()
```

<a id="sym-951516"></a>

## FLauncherProfileBuildCookRun::GetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1842 · function

```
const FString & FLauncherProfileBuildCookRun::GetUATCommand() const
```

Границы Ctags · строки 1842–1845

```
1844 Возвращает UATCommand
```

<a id="sym-951517"></a>

## FLauncherProfileBuildCookRun::SetAdditionalUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1847 · function

```
void FLauncherProfileBuildCookRun::SetAdditionalUATCommandLine(const TCHAR * InAdditionalCommandLine)
```

AST · строки 1847–1854

```
1849 Записывает в UATCommandLine значение InAdditionalCommandLine
1850 Если (Profile)
1852   Вызывает Profile->Validate()
```

<a id="sym-951518"></a>

## FLauncherProfileBuildCookRun::GetAdditionalUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1855 · function

```
const FString & FLauncherProfileBuildCookRun::GetAdditionalUATCommandLine() const
```

Границы Ctags · строки 1855–1858

```
1857 Возвращает UATCommandLine
```

<a id="sym-951519"></a>

## FLauncherProfileBuildCookRun::SetEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1860 · function

```
void FLauncherProfileBuildCookRun::SetEnabled(bool bInEnabled)
```

AST · строки 1860–1867

```
1862 Записывает в bEnabled значение bInEnabled
1863 Если (Profile)
1865   Вызывает Profile->Validate()
```

<a id="sym-951520"></a>

## FLauncherProfileBuildCookRun::IsEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1868 · function

```
bool FLauncherProfileBuildCookRun::IsEnabled() const
```

AST · строки 1868–1871

```
1870 Возвращает bEnabled
```

<a id="sym-951521"></a>

## FLauncherProfileBuildCookRun::SetOrder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1873 · function

```
void FLauncherProfileBuildCookRun::SetOrder(int32 InOrder)
```

AST · строки 1873–1880

```
1875 Записывает в Order значение InOrder
1876 Если (Profile)
1878   Вызывает Profile->Validate()
```

<a id="sym-951522"></a>

## FLauncherProfileBuildCookRun::GetOrder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1881 · function

```
int32 FLauncherProfileBuildCookRun::GetOrder() const
```

AST · строки 1881–1884

```
1883 Возвращает Order
```

<a id="sym-951523"></a>

## FLauncherProfileBuildCookRun::GetInternalName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1886 · function

```
const TCHAR * FLauncherProfileBuildCookRun::GetInternalName() const
```

AST · строки 1886–1889

```
1888 Возвращает *InternalName
```

<a id="sym-951524"></a>

## FLauncherProfileBuildCookRun::SetUserTypeName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1891 · function

```
void FLauncherProfileBuildCookRun::SetUserTypeName(const FString & NewUserTypeName)
```

AST · строки 1891–1898

```
1893 Записывает в UserTypeName значение NewUserTypeName
1894 Если (Profile)
1896   Вызывает Profile->Validate()
```

<a id="sym-951525"></a>

## FLauncherProfileBuildCookRun::GetUserTypeName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1900 · function

```
FString FLauncherProfileBuildCookRun::GetUserTypeName() const
```

AST · строки 1900–1903

```
1902 Возвращает UserTypeName
```

<a id="sym-951526"></a>

## FLauncherProfileBuildCookRun::AsAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1905 · function

```
ILauncherProfileAutomatedTestPtr FLauncherProfileBuildCookRun::AsAutomatedTest()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1905–1908

```
1907 Возвращает nullptr
```

<a id="sym-951527"></a>

## FLauncherProfileBuildCookRun::AsBuildCookRun

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1910 · function

```
ILauncherProfileBuildCookRunPtr FLauncherProfileBuildCookRun::AsBuildCookRun()
```

AST · строки 1910–1913

```
1912 Возвращает AsShared().ToSharedPtr()
```

<a id="sym-951528"></a>

## FLauncherProfileBuildCookRun::Validate

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1917 · function

```
void FLauncherProfileBuildCookRun::Validate()
```

AST · строки 1917–1923

```
1919 Если (Profile)
1921   Вызывает Profile->Validate(AsShared())
```

<a id="sym-951529"></a>

## FLauncherProfileBuildCookRun::OnLauncherDeviceGroupDeviceAdded

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1925 · function

```
void FLauncherProfileBuildCookRun::OnLauncherDeviceGroupDeviceAdded(const ILauncherDeviceGroupRef & DeviceGroup,const FString & DeviceId)
```

AST · строки 1925–1931

```
1927 Если ( Profile && DeviceGroup == DeployedDeviceGroup )
1929   Вызывает Profile->ValidatePlatformSDKs(AsShared())
```

<a id="sym-951530"></a>

## FLauncherProfileBuildCookRun::OnLauncherDeviceGroupDeviceRemove

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1933 · function

```
void FLauncherProfileBuildCookRun::OnLauncherDeviceGroupDeviceRemove(const ILauncherDeviceGroupRef & DeviceGroup,const FString & DeviceId)
```

AST · строки 1933–1939

```
1935 Если ( Profile && DeviceGroup == DeployedDeviceGroup )
1937   Вызывает Profile->ValidatePlatformSDKs(AsShared())
```

<a id="sym-951531"></a>

## FLauncherProfileBuildCookRun::OnSelectedProjectChanged

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileBuildCookRun.h, строка 1941 · function

```
void FLauncherProfileBuildCookRun::OnSelectedProjectChanged()
```

AST · строки 1941–1946

```
1943 Вызывает check(Profile)
1944 Вызывает BuildTargets.Reset()
1945 Записывает в BuildTargetSpecified значение Profile->HasProjectSpecified()
```

<a id="sym-951532"></a>

## FLauncherProfileLaunchRole::FLauncherProfileLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 15 · function

```
FLauncherProfileLaunchRole::FLauncherProfileLaunchRole()
```

AST · строки 15–18

```
16 Инициализирует — : InstanceType(ELauncherProfileRoleInstanceTypes::StandaloneClient) , Name(TEXT("Unnamed Role"))
18 Пустое тело функции.
```

<a id="sym-951533"></a>

## FLauncherProfileLaunchRole::FLauncherProfileLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 26 · function

```
FLauncherProfileLaunchRole::FLauncherProfileLaunchRole(FArchive & Archive)
```

AST с фрагментами · строки 26–31

```
28 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Serialize(Archive);
30 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-951534"></a>

## FLauncherProfileLaunchRole::FLauncherProfileLaunchRole

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 33 · function

```
FLauncherProfileLaunchRole::FLauncherProfileLaunchRole(const FJsonObject & Object)
```

Передаёт управление Load с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Load(Object)
```

<a id="sym-951535"></a>

## FLauncherProfileLaunchRole::GetAssignedDevice

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 42 · function

```
const FString & FLauncherProfileLaunchRole::GetAssignedDevice() const
```

Границы Ctags · строки 42–45

```
44 Возвращает AssignedDevice
```

<a id="sym-951536"></a>

## FLauncherProfileLaunchRole::GetUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 47 · function

```
const FString & FLauncherProfileLaunchRole::GetUATCommandLine() const
```

Границы Ctags · строки 47–50

```
49 Возвращает CommandLine
```

<a id="sym-951537"></a>

## FLauncherProfileLaunchRole::GetInitialCulture

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 52 · function

```
const FString & FLauncherProfileLaunchRole::GetInitialCulture() const
```

Границы Ctags · строки 52–55

```
54 Возвращает InitialCulture
```

<a id="sym-951538"></a>

## FLauncherProfileLaunchRole::GetInitialMap

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 57 · function

```
const FString & FLauncherProfileLaunchRole::GetInitialMap() const
```

Границы Ctags · строки 57–60

```
59 Возвращает InitialMapName
```

<a id="sym-951539"></a>

## FLauncherProfileLaunchRole::GetInstanceType

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 62 · function

```
ELauncherProfileRoleInstanceTypes::Type FLauncherProfileLaunchRole::GetInstanceType() const
```

AST · строки 62–65

```
64 Возвращает InstanceType
```

<a id="sym-951540"></a>

## FLauncherProfileLaunchRole::GetName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 67 · function

```
const FString & FLauncherProfileLaunchRole::GetName() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Name
```

<a id="sym-951541"></a>

## FLauncherProfileLaunchRole::IsVsyncEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 72 · function

```
bool FLauncherProfileLaunchRole::IsVsyncEnabled() const
```

AST · строки 72–75

```
74 Возвращает VsyncEnabled
```

<a id="sym-951542"></a>

## FLauncherProfileLaunchRole::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 77 · function

```
void FLauncherProfileLaunchRole::Load(const FJsonObject & Object)
```

AST · строки 77–87

```
79 Записывает в AssignedDevice значение Object.GetStringField(TEXT("AssignedDevice"))
80 Записывает в CommandLine значение Object.GetStringField(TEXT("CommandLine"))
81 Записывает в DeviceId значение Object.GetStringField(TEXT("DeviceId"))
82 Записывает в InitialCulture значение Object.GetStringField(TEXT("InitialCulture"))
83 Записывает в InitialMapName значение Object.GetStringField(TEXT("InitialMapName"))
84 Записывает в Name значение Object.GetStringField(TEXT("Name"))
85 Записывает в InstanceType значение (TEnumAsByte<ELauncherProfileRoleInstanceTypes::Type>)((int32)Object.GetNumberField(TEXT("InstanceType")))
86 Записывает в VsyncEnabled значение Object.GetBoolField(TEXT("VsyncEnabled"))
```

<a id="sym-951543"></a>

## FLauncherProfileLaunchRole::Save

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 89 · function

```
void FLauncherProfileLaunchRole::Save(TJsonWriter<> & Writer,const TCHAR * InName=TEXT (""))
```

AST · строки 89–101

```
91 Вызывает Writer.WriteObjectStart(InName)
92 Вызывает Writer.WriteValue(TEXT("AssignedDevice"), AssignedDevice)
93 Вызывает Writer.WriteValue(TEXT("CommandLine"), CommandLine)
94 Вызывает Writer.WriteValue(TEXT("DeviceId"), DeviceId)
95 Вызывает Writer.WriteValue(TEXT("InitialCulture"), InitialCulture)
96 Вызывает Writer.WriteValue(TEXT("InitialMapName"), InitialMapName)
97 Вызывает Writer.WriteValue(TEXT("Name"), InName)
98 Вызывает Writer.WriteValue(TEXT("InstanceType"), InstanceType)
99 Вызывает Writer.WriteValue(TEXT("VsyncEnabled"), VsyncEnabled)
100 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-951544"></a>

## FLauncherProfileLaunchRole::Serialize

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 104 · function

```
void FLauncherProfileLaunchRole::Serialize(FArchive & Archive)
```

AST · строки 104–114

```
106 Операция — Archive << AssignedDevice << CommandLine << DeviceId << InitialCulture << InitialMapName << Name << InstanceType << VsyncEnabled
```

<a id="sym-951545"></a>

## FLauncherProfileLaunchRole::SetCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 116 · function

```
void FLauncherProfileLaunchRole::SetCommandLine(const FString & NewCommandLine)
```

Выполняет присваивание CommandLine из NewCommandLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в CommandLine значение NewCommandLine
```

<a id="sym-951546"></a>

## FLauncherProfileLaunchRole::SetInitialCulture

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 121 · function

```
void FLauncherProfileLaunchRole::SetInitialCulture(const FString & CultureName)
```

Выполняет присваивание InitialCulture из CultureName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в InitialCulture значение CultureName
```

<a id="sym-951547"></a>

## FLauncherProfileLaunchRole::SetInitialMap

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 126 · function

```
void FLauncherProfileLaunchRole::SetInitialMap(const FString & MapName)
```

Выполняет присваивание InitialMapName из MapName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в InitialMapName значение MapName
```

<a id="sym-951548"></a>

## FLauncherProfileLaunchRole::SetInstanceType

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 131 · function

```
void FLauncherProfileLaunchRole::SetInstanceType(ELauncherProfileRoleInstanceTypes::Type InInstanceType)
```

Выполняет присваивание InstanceType из InInstanceType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в InstanceType значение InInstanceType
```

<a id="sym-951549"></a>

## FLauncherProfileLaunchRole::SetName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 136 · function

```
void FLauncherProfileLaunchRole::SetName(const FString & NewName)
```

Выполняет присваивание Name из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в Name значение NewName
```

<a id="sym-951550"></a>

## FLauncherProfileLaunchRole::SetVsyncEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileLaunchRole.h, строка 141 · function

```
void FLauncherProfileLaunchRole::SetVsyncEnabled(bool Enabled)
```

Выполняет присваивание VsyncEnabled из Enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в VsyncEnabled значение Enabled
```

<a id="sym-951551"></a>

## HasPromotedTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 16 · function

```
bool HasPromotedTarget(const TCHAR * BaseDir,const TCHAR * TargetName,const TCHAR * Platform,EBuildConfiguration Configuration,const TCHAR * Architecture)
```

AST · строки 16–53

```
19 Объявляет — const FString ReceiptPath = FTargetReceipt::GetDefaultPath(BaseDir, TargetName, Platform, Configuration, Architecture);
20 Если (!FPaths::FileExists(ReceiptPath))
22   Вызывает UE_LOGF(LogLauncherProfile, Log, "Unable to use promoted target - %ls does not exist.", *ReceiptPath)
23   Возвращает false
27 Объявляет — FTargetReceipt Receipt;
28 Если (!Receipt.Read(ReceiptPath))
30   Вызывает UE_LOGF(LogLauncherProfile, Log, "Unable to use promoted target - cannot read %ls", *ReceiptPath)
31   Возвращает false
35 Если (!Receipt.Version.IsPromotedBuild)
37   Вызывает UE_LOGF(LogLauncherProfile, Log, "Unable to use promoted target - receipt %ls is not for a promoted target", *ReceiptPath)
38   Возвращает false
42 Объявляет — FEngineVersion ReceiptVersion = Receipt.Version.GetEngineVersion();
43 Объявляет — FEngineVersion CurrentVersion = FEngineVersion::Current();
44 Если (!ReceiptVersion.ExactMatch(CurrentVersion))
46   Вызывает UE_LOGF(LogLauncherProfile, Log, "Unable to use promoted target - receipt version (%ls) is not exact match with current engine version (%ls)", *ReceiptVersion.ToString(), *CurrentVersion.ToString())
47   Возвращает false
51 Вызывает UE_LOGF(LogLauncherProfile, Log, "Found promoted target with matching version at %ls", *ReceiptPath)
52 Возвращает true
```

<a id="sym-951552"></a>

## FLauncherProfileManager::FLauncherProfileManager

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 58 · function

```
FLauncherProfileManager::FLauncherProfileManager()
```

AST · строки 58–62

```
60 Записывает в ConfigFileName значение FPaths::EngineSavedDir() / TEXT("Config") / TEXT("ProjectLauncher") / TEXT("UserSettings.ini")
61 Вызывает FConfigContext::ReadSingleIntoGConfig().Load(*ConfigFileName)
```

<a id="sym-951553"></a>

## FLauncherProfileManager::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 67 · function

```
void FLauncherProfileManager::Load()
```

AST · строки 67–71

```
69 Вызывает LoadDeviceGroups()
70 Вызывает LoadProfiles()
```

<a id="sym-951554"></a>

## FLauncherProfileManager::AddDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 73 · function

```
void FLauncherProfileManager::AddDeviceGroup(const ILauncherDeviceGroupRef & DeviceGroup)
```

AST · строки 73–91

```
75 Если (!DeviceGroups.Contains(DeviceGroup))
78   Объявляет — ILauncherDeviceGroupPtr ExistingGroup = GetDeviceGroup(DeviceGroup->GetId());
80   Если (ExistingGroup.IsValid())
82     Вызывает RemoveDeviceGroup(ExistingGroup.ToSharedRef())
86   Вызывает DeviceGroups.Add(DeviceGroup)
87   Вызывает SaveDeviceGroups()
89   Вызывает DeviceGroupAddedDelegate.Broadcast(DeviceGroup)
```

<a id="sym-951555"></a>

## FLauncherProfileManager::AddNewDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 94 · function

```
ILauncherDeviceGroupRef FLauncherProfileManager::AddNewDeviceGroup()
```

AST · строки 94–101

```
96 Объявляет — ILauncherDeviceGroupRef NewGroup = MakeShareable(new FLauncherDeviceGroup(FGuid::NewGuid(), FString::Printf(TEXT("New Group %d"), DeviceGroups.Num())));
98 Вызывает AddDeviceGroup(NewGroup)
100 Возвращает NewGroup
```

<a id="sym-951556"></a>

## FLauncherProfileManager::CreateUnmanagedDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 104 · function

```
ILauncherDeviceGroupRef FLauncherProfileManager::CreateUnmanagedDeviceGroup()
```

AST · строки 104–108

```
106 Объявляет — ILauncherDeviceGroupRef NewGroup = MakeShareable(new FLauncherDeviceGroup(FGuid::NewGuid(), TEXT("Simple Group")));
107 Возвращает NewGroup
```

<a id="sym-951557"></a>

## FLauncherProfileManager::FindOrAddSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 111 · function

```
ILauncherSimpleProfilePtr FLauncherProfileManager::FindOrAddSimpleProfile(const FString & DeviceName)
```

AST · строки 111–122

```
114 Объявляет — ILauncherSimpleProfilePtr SimpleProfile = FindSimpleProfile(DeviceName);
115 Если (!SimpleProfile.IsValid())
117   Записывает в SimpleProfile значение MakeShareable(new FLauncherSimpleProfile(DeviceName))
118   Вызывает SimpleProfiles.Add(SimpleProfile)
121 Возвращает SimpleProfile
```

<a id="sym-951558"></a>

## FLauncherProfileManager::FindSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 125 · function

```
ILauncherSimpleProfilePtr FLauncherProfileManager::FindSimpleProfile(const FString & DeviceName)
```

AST · строки 125–138

```
127 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < SimpleProfiles.Num(); ++ProfileIndex)
129   Объявляет — ILauncherSimpleProfilePtr SimpleProfile = SimpleProfiles[ProfileIndex];
131   Если (SimpleProfile->GetDeviceName() == DeviceName)
133     Возвращает SimpleProfile
137 Возвращает nullptr
```

<a id="sym-951559"></a>

## FLauncherProfileManager::AddNewProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 140 · function

```
ILauncherProfileRef FLauncherProfileManager::AddNewProfile()
```

AST · строки 140–166

```
143 Объявляет — int32 ProfileIndex = SavedProfiles.Num();
144 Объявляет — FString ProfileName = FString::Printf(TEXT("New Profile %d"), ProfileIndex);
146 Цикл — for (int32 Index = 0; Index < SavedProfiles.Num(); ++Index)
148   Если (SavedProfiles[Index]->GetName() == ProfileName)
150     Записывает в ProfileName значение FString::Printf(TEXT("New Profile %d"), ++ProfileIndex)
151     Записывает в Index значение -1
153     Переходит к следующей итерации — continue;
158 Объявляет — TSharedRef<FLauncherProfile> NewProfile = MakeShared<FLauncherProfile>(AsShared(), FGuid::NewGuid(), ProfileName);
159 Вызывает NewProfile->SetDefaults()
161 Вызывает AddProfile(NewProfile)
163 Вызывает SaveJSONProfile(NewProfile)
165 Возвращает NewProfile
```

<a id="sym-951560"></a>

## FLauncherProfileManager::CreateUnsavedProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 168 · function

```
ILauncherProfileRef FLauncherProfileManager::CreateUnsavedProfile(FString ProfileName)
```

AST · строки 168–177

```
171 Объявляет — TSharedRef<FLauncherProfile> NewProfile = MakeShared<FLauncherProfile>(AsShared(), FGuid(), ProfileName);
172 Вызывает NewProfile->SetDefaults()
174 Вызывает AllProfiles.Add(NewProfile)
176 Возвращает NewProfile
```

<a id="sym-951561"></a>

## FLauncherProfileManager::AddProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 180 · function

```
void FLauncherProfileManager::AddProfile(const ILauncherProfileRef & Profile)
```

AST · строки 180–206

```
182 Если (!SavedProfiles.Contains(Profile))
185   Объявляет — ILauncherProfilePtr ExistingProfile = GetProfile(Profile->GetId());
187   Если (ExistingProfile.IsValid())
189     Вызывает RemoveProfile(ExistingProfile.ToSharedRef())
192   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
194     Если (!BuildCookRun->GetDeployedDeviceGroup().IsValid())
196       Вызывает BuildCookRun->SetDeployedDeviceGroup(AddNewDeviceGroup())
201   Вызывает SavedProfiles.Add(Profile)
202   Вызывает AllProfiles.Add(Profile)
204   Вызывает ProfileAddedDelegate.Broadcast(Profile)
```

<a id="sym-951562"></a>

## FLauncherProfileManager::FindProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 209 · function

```
ILauncherProfilePtr FLauncherProfileManager::FindProfile(const FString & ProfileName)
```

AST · строки 209–222

```
211 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < SavedProfiles.Num(); ++ProfileIndex)
213   Объявляет — ILauncherProfilePtr Profile = SavedProfiles[ProfileIndex];
215   Если (Profile->GetName() == ProfileName)
217     Возвращает Profile
221 Возвращает nullptr
```

<a id="sym-951563"></a>

## FLauncherProfileManager::GetAllDeviceGroups

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 225 · function

```
const TArray<ILauncherDeviceGroupPtr> & FLauncherProfileManager::GetAllDeviceGroups() const
```

Границы Ctags · строки 225–228

```
227 Возвращает DeviceGroups
```

<a id="sym-951564"></a>

## FLauncherProfileManager::GetAllProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 231 · function

```
const TArray<ILauncherProfilePtr> & FLauncherProfileManager::GetAllProfiles() const
```

Границы Ctags · строки 231–234

```
233 Возвращает SavedProfiles
```

<a id="sym-951565"></a>

## FLauncherProfileManager::GetDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 237 · function

```
ILauncherDeviceGroupPtr FLauncherProfileManager::GetDeviceGroup(const FGuid & GroupId) const
```

AST · строки 237–250

```
239 Цикл — for (int32 GroupIndex = 0; GroupIndex < DeviceGroups.Num(); ++GroupIndex)
241   Объявляет — const ILauncherDeviceGroupPtr& Group = DeviceGroups[GroupIndex];
243   Если (Group->GetId() == GroupId)
245     Возвращает Group
249 Возвращает nullptr
```

<a id="sym-951566"></a>

## FLauncherProfileManager::GetProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 253 · function

```
ILauncherProfilePtr FLauncherProfileManager::GetProfile(const FGuid & ProfileId) const
```

AST · строки 253–266

```
255 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < SavedProfiles.Num(); ++ProfileIndex)
257   Объявляет — ILauncherProfilePtr Profile = SavedProfiles[ProfileIndex];
259   Если (Profile->GetId() == ProfileId)
261     Возвращает Profile
265 Возвращает nullptr
```

<a id="sym-951567"></a>

## FLauncherProfileManager::LoadProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 269 · function

```
ILauncherProfilePtr FLauncherProfileManager::LoadProfile(FArchive & Archive)
```

AST с фрагментами · строки 269–292

```
271 Объявляет — TSharedRef<FLauncherProfile> Profile = MakeShared<FLauncherProfile>(AsShared());
272 Вызывает Profile->SetDefaults()
274 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
291 Возвращает nullptr
```

<a id="sym-951568"></a>

## FLauncherProfileManager::LoadJSONProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 294 · function

```
ILauncherProfilePtr FLauncherProfileManager::LoadJSONProfile(FString ProfileFile)
```

AST · строки 294–328

```
296 Объявляет — FString FileContents;
297 Если (!FFileHelper::LoadFileToString(FileContents, *ProfileFile))
299   Возвращает nullptr
302 Объявляет — TSharedPtr<FJsonObject> Object;
303 Объявляет — TSharedRef<TJsonReader<> > Reader = TJsonReaderFactory<>::Create(FileContents);
304 Если (!FJsonSerializer::Deserialize(Reader, Object) || !Object.IsValid())
306   Возвращает nullptr
309 Объявляет — TSharedRef<FLauncherProfile> Profile = MakeShared<FLauncherProfile>(AsShared());
310 Вызывает Profile->SetDefaults()
312 Если (Profile->Load(*(Object.Get())))
314   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Profile->GetBuildCookRunCommands())
316     Объявляет — ILauncherDeviceGroupPtr DeviceGroup = GetDeviceGroup(BuildCookRun->GetDeployedDeviceGroupId());
317     Если (!DeviceGroup.IsValid())
319       Записывает в DeviceGroup значение AddNewDeviceGroup()
321     Вызывает BuildCookRun->SetDeployedDeviceGroup(DeviceGroup)
324   Возвращает Profile
327 Возвращает nullptr
```

<a id="sym-951569"></a>

## FLauncherProfileManager::LoadSettings

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 332 · function

```
void FLauncherProfileManager::LoadSettings()
```

AST · строки 332–336

```
334 Вызывает LoadDeviceGroups()
335 Вызывает LoadProfiles()
```

<a id="sym-951570"></a>

## FLauncherProfileManager::RemoveDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 339 · function

```
void FLauncherProfileManager::RemoveDeviceGroup(const ILauncherDeviceGroupRef & DeviceGroup)
```

AST · строки 339–347

```
341 Если (DeviceGroups.Remove(DeviceGroup) > 0)
343   Вызывает SaveDeviceGroups()
345   Вызывает DeviceGroupRemovedDelegate.Broadcast(DeviceGroup)
```

<a id="sym-951571"></a>

## FLauncherProfileManager::RemoveSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 350 · function

```
void FLauncherProfileManager::RemoveSimpleProfile(const ILauncherSimpleProfileRef & SimpleProfile)
```

AST · строки 350–358

```
352 Если (SimpleProfiles.Remove(SimpleProfile) > 0)
355   Объявляет — FString SimpleProfileFileName = FLauncherProfile::GetProfileFolder(false) / SimpleProfile->GetDeviceName() + TEXT(".uslp");
356   Вызывает IFileManager::Get().Delete(*SimpleProfileFileName)
```

<a id="sym-951572"></a>

## FLauncherProfileManager::RemoveProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 361 · function

```
void FLauncherProfileManager::RemoveProfile(const ILauncherProfileRef & Profile)
```

AST · строки 361–377

```
363 Вызывает AllProfiles.Remove(Profile)
364 Если (SavedProfiles.Remove(Profile) > 0)
366   Если (Profile->GetId().IsValid())
369     Объявляет — FString ProfileFileName = Profile->GetFilePath();
372     Вызывает IFileManager::Get().Delete(*ProfileFileName)
374     Вызывает ProfileRemovedDelegate.Broadcast(Profile)
```

<a id="sym-951573"></a>

## FLauncherProfileManager::SaveProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 380 · function

```
bool FLauncherProfileManager::SaveProfile(const ILauncherProfileRef & Profile)
```

AST с фрагментами · строки 380–399

```
382 Если (Profile->GetId().IsValid())
384   Объявляет — FString ProfileFileName = Profile->GetFilePath();
385   Объявляет — FArchive* ProfileFileWriter = IFileManager::Get().CreateFileWriter(*ProfileFileName);
387   Если (ProfileFileWriter != nullptr)
389     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Profile->Serialize(*ProfileFileWriter);
391     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS delete ProfileFileWriter;
395     Возвращает true
398 Возвращает false
```

<a id="sym-951574"></a>

## FLauncherProfileManager::SaveJSONProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 402 · function

```
bool FLauncherProfileManager::SaveJSONProfile(const ILauncherProfileRef & Profile)
```

AST · строки 402–413

```
404 Если (Profile->GetId().IsValid())
406   Объявляет — FString Text;
407   Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&Text);
408   Вызывает Profile->Save(Writer.Get())
409   Вызывает Writer->Close()
410   Возвращает FFileHelper::SaveStringToFile(Text, *Profile->GetFilePath())
412 Возвращает false
```

<a id="sym-951575"></a>

## FLauncherProfileManager::ChangeProfileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 415 · function

```
void FLauncherProfileManager::ChangeProfileName(const ILauncherProfileRef & Profile,FString Name)
```

AST · строки 415–436

```
417 Объявляет — FString OldName = Profile->GetName();
418 Объявляет — FString OldProfileFileName = Profile->GetFilePath();
421 Вызывает Profile->SetName(Name)
422 Если (SaveJSONProfile(Profile))
425   Если (OldProfileFileName.Compare(Profile->GetFilePath()) != 0)
428     Вызывает IFileManager::Get().Delete(*OldProfileFileName)
431 Иначе
434   Вызывает Profile->SetName(OldName)
```

<a id="sym-951576"></a>

## FLauncherProfileManager::RegisterProfileWizard

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 438 · function

```
void FLauncherProfileManager::RegisterProfileWizard(const ILauncherProfileWizardPtr & InProfileWizard)
```

Передаёт управление ProfileWizards.Add с аргументами InProfileWizard. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает ProfileWizards.Add(InProfileWizard)
```

<a id="sym-951577"></a>

## FLauncherProfileManager::UnregisterProfileWizard

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 443 · function

```
void FLauncherProfileManager::UnregisterProfileWizard(const ILauncherProfileWizardPtr & InProfileWizard)
```

Передаёт управление ProfileWizards.Remove с аргументами InProfileWizard. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает ProfileWizards.Remove(InProfileWizard)
```

<a id="sym-951578"></a>

## FLauncherProfileManager::GetProfileWizards

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 448 · function

```
const TArray<ILauncherProfileWizardPtr> & FLauncherProfileManager::GetProfileWizards() const
```

Границы Ctags · строки 448–451

```
450 Возвращает ProfileWizards
```

<a id="sym-951579"></a>

## FLauncherProfileManager::SaveSettings

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 453 · function

```
void FLauncherProfileManager::SaveSettings()
```

AST · строки 453–458

```
455 Вызывает SaveDeviceGroups(true)
456 Вызывает SaveSimpleProfiles()
457 Вызывает SaveProfiles()
```

<a id="sym-951580"></a>

## FLauncherProfileManager::GetProjectName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 460 · function

```
FString FLauncherProfileManager::GetProjectName() const
```

Возвращает результат FLauncherProjectPath::GetProjectName с аргументами ProjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает FLauncherProjectPath::GetProjectName(ProjectPath)
```

<a id="sym-951581"></a>

## FLauncherProfileManager::GetProjectBasePath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 465 · function

```
FString FLauncherProfileManager::GetProjectBasePath() const
```

Возвращает результат FLauncherProjectPath::GetProjectBasePath с аргументами ProjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает FLauncherProjectPath::GetProjectBasePath(ProjectPath)
```

<a id="sym-951582"></a>

## FLauncherProfileManager::GetProjectPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 470 · function

```
FString FLauncherProfileManager::GetProjectPath() const
```

AST · строки 470–473

```
472 Возвращает ProjectPath
```

<a id="sym-951583"></a>

## FLauncherProfileManager::SetProjectPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 475 · function

```
void FLauncherProfileManager::SetProjectPath(const FString & InProjectPath)
```

AST · строки 475–493

```
477 Если (ProjectPath != InProjectPath)
479   Записывает в ProjectPath значение InProjectPath
481   Вызывает SetBuildTarget(FString())
483   Перебор — for (ILauncherProfilePtr Profile : AllProfiles)
485     Если (Profile.IsValid())
487       Вызывает Profile->FallbackProjectUpdated()
491   Вызывает ProjectChangedDelegate.Broadcast()
```

<a id="sym-951584"></a>

## FLauncherProfileManager::GetBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 495 · function

```
FString FLauncherProfileManager::GetBuildTarget() const
```

AST · строки 495–498

```
497 Возвращает BuildTarget
```

<a id="sym-951585"></a>

## FLauncherProfileManager::SetBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 500 · function

```
void FLauncherProfileManager::SetBuildTarget(const FString & InBuildTarget)
```

AST · строки 500–513

```
502 Если (BuildTarget != InBuildTarget)
504   Записывает в BuildTarget значение InBuildTarget
505   Перебор — for (ILauncherProfilePtr Profile : AllProfiles)
507     Если (Profile.IsValid())
509       Вызывает Profile->FallbackBuildTargetUpdated()
```

<a id="sym-951586"></a>

## FLauncherProfileManager::GetAllExplicitBuildTargetNames

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 515 · function

```
const TArray<FString> FLauncherProfileManager::GetAllExplicitBuildTargetNames() const
```

Возвращает результат FGameProjectHelper::GetExplicitBuildTargetsForProject с аргументами ProjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает FGameProjectHelper::GetExplicitBuildTargetsForProject(ProjectPath)
```

<a id="sym-951587"></a>

## FLauncherProfileManager::LoadDeviceGroups

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 521 · function

```
void FLauncherProfileManager::LoadDeviceGroups()
```

AST · строки 521–549

```
523 Если (GConfig != nullptr)
525   Цикл — for (int Pass = 0; Pass < 2; Pass++)
527     Объявляет — const FConfigSection* LoadedDeviceGroups = (Pass == 0) ? GConfig->GetSection(TEXT("Launcher.DeviceGroups"), false, GEngineIni) // legacy location (differs per-project & per-program) : GConfig->GetSection(TEXT("Launcher.DeviceGroups"), false, ConfigFileName) // new location (common) ;
532     Если (LoadedDeviceGroups != nullptr)
535       Цикл — for (FConfigSection::TConstIterator It(*LoadedDeviceGroups); It; ++It)
537         Если (It.Key() == TEXT("DeviceGroup"))
539           Объявляет — ILauncherDeviceGroupPtr DeviceGroup = ParseDeviceGroup(It.Value().GetValue());
540           Если (DeviceGroup.IsValid())
542             Вызывает DeviceGroups.Add(DeviceGroup)
```

<a id="sym-951588"></a>

## FLauncherProfileManager::LoadProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 552 · function

```
void FLauncherProfileManager::LoadProfiles()
```

AST с фрагментами · строки 552–641

```
554 Объявляет — TArray<FString> ProfileFileNames;
558 Вызывает IFileManager::Get().FindFilesRecursive(ProfileFileNames, *GetLegacyProfileFolder(), TEXT("*.ulp"), true, false)
559 Цикл — for (TArray<FString>::TConstIterator It(ProfileFileNames); It; ++It)
561   Объявляет — FString ProfileFilePath = *It;
562   Объявляет — FArchive* ProfileFileReader = IFileManager::Get().CreateFileReader(*ProfileFilePath);
564   Если (ProfileFileReader != nullptr)
566     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ILauncherProfilePtr LoadedProfile = LoadProfile(*ProfileFileReader);
568     Операция — delete ProfileFileReader
571     Если (LoadedProfile.IsValid())
573       Вызывает SaveProfile(LoadedProfile.ToSharedRef())
575     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS //delete legacy profile. IFileManager::Get().Delete(*ProfileFilePath);
584 Цикл — for (int32 Pass = 0; Pass < 2; Pass++)
587   Вызывает IFileManager::Get().FindFilesRecursive(ProfileFileNames, *FLauncherProfile::GetProfileFolder(Pass == 1), TEXT("*.ulp"), true, false)
588   Цикл — for (TArray<FString>::TConstIterator It(ProfileFileNames); It; ++It)
590     Объявляет — FString ProfileFilePath = *It;
591     Объявляет — FArchive* ProfileFileReader = IFileManager::Get().CreateFileReader(*ProfileFilePath);
593     Если (ProfileFileReader != nullptr)
595       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ILauncherProfilePtr LoadedProfile = LoadProfile(*ProfileFileReader);
597       Операция — delete ProfileFileReader
598       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS //re-save profile to the new format if (LoadedProfile.IsValid())
603       Если (Pass == 1)
605         Вызывает LoadedProfile->SetNotForLicensees()
607       Вызывает SaveJSONProfile(LoadedProfile.ToSharedRef())
611       Вызывает IFileManager::Get().Delete(*ProfileFilePath)
617 Цикл — for (int32 Pass = 0; Pass < 2; Pass++)
619   Вызывает ProfileFileNames.Reset()
620   Вызывает IFileManager::Get().FindFilesRecursive(ProfileFileNames, *FLauncherProfile::GetProfileFolder(Pass == 1), TEXT("*.ulp2"), true, false)
622   Цикл — for (TArray<FString>::TConstIterator It(ProfileFileNames); It; ++It)
624     Объявляет — FString ProfileFilePath = *It;
625     Объявляет — ILauncherProfilePtr LoadedProfile = LoadJSONProfile(*ProfileFilePath);
627     Если (LoadedProfile.IsValid())
629       Если (Pass == 1)
631         Вызывает LoadedProfile->SetNotForLicensees()
633       Вызывает AddProfile(LoadedProfile.ToSharedRef())
635     Иначе
637       Вызывает UE_LOGF(LogLauncherProfile, Warning, "could not load %ls - ignoring", *ProfileFilePath)
```

<a id="sym-951589"></a>

## FLauncherProfileManager::ParseDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 644 · function

```
ILauncherDeviceGroupPtr FLauncherProfileManager::ParseDeviceGroup(const FString & GroupString)
```

AST · строки 644–677

```
646 Объявляет — TSharedPtr<FLauncherDeviceGroup> Result;
648 Объявляет — FString GroupIdString;
650 Если (FParse::Value(*GroupString, TEXT("Id="), GroupIdString))
652   Объявляет — FGuid GroupId;
654   Если (!FGuid::Parse(GroupIdString, GroupId))
656     Записывает в GroupId значение FGuid::NewGuid()
659   Объявляет — FString GroupName;
660   Вызывает FParse::Value(*GroupString, TEXT("Name="), GroupName)
662   Объявляет — FString DevicesString;
663   Вызывает FParse::Value(*GroupString, TEXT("Devices="), DevicesString)
665   Записывает в Result значение MakeShareable(new FLauncherDeviceGroup(GroupId, GroupName))
667   Объявляет — TArray<FString> DeviceList;
668   Вызывает DevicesString.ParseIntoArray(DeviceList, TEXT(", "), true)
670   Цикл — for (int32 Index = 0; Index < DeviceList.Num(); ++Index)
672     Вызывает Result->AddDevice(DeviceList[Index])
676 Возвращает Result
```

<a id="sym-951590"></a>

## FLauncherProfileManager::SaveDeviceGroups

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 680 · function

```
void FLauncherProfileManager::SaveDeviceGroups(bool bTrimUnused)
```

AST · строки 680–735

```
682 Если (GConfig != nullptr)
684   Объявляет — TSet<FGuid> ActiveDeviceGroupIds;
685   Перебор — for ( const ILauncherProfilePtr& LauncherProfile : SavedProfiles )
687     Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : LauncherProfile->GetBuildCookRunCommands())
689       Объявляет — const ILauncherDeviceGroupPtr& Group = BuildCookRun->GetDeployedDeviceGroup(false);
690       Если (Group.IsValid())
692         Вызывает ActiveDeviceGroupIds.Add( Group->GetId() )
698   Вызывает GConfig->EmptySection(TEXT("Launcher.DeviceGroups"), ConfigFileName)
700   Объявляет — TArray<FString> DeviceGroupStrings;
704   Цикл — for (int32 GroupIndex = 0; GroupIndex < DeviceGroups.Num(); ++GroupIndex)
706     Объявляет — const ILauncherDeviceGroupPtr& Group = DeviceGroups[GroupIndex];
707     Если (bTrimUnused && !ActiveDeviceGroupIds.Contains(Group->GetId()))
709       Переходит к следующей итерации — continue;
712     Объявляет — const TArray<FString>& Devices = Group->GetDeviceIDs();
714     Объявляет — FString DeviceListString;
716     Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
718       Если (DeviceIndex > 0)
720         Обновляет DeviceListString операцией += с ", "
723       Обновляет DeviceListString операцией += с Devices[DeviceIndex]
726     Объявляет — FString DeviceGroupString = FString::Printf(TEXT("(Id=\"%s\", Name=\"%s\", Devices=\"%s\")" ), *Group->GetId().ToString(), *Group->GetName(), *DeviceListString);
728     Вызывает DeviceGroupStrings.Add(DeviceGroupString)
732   Вызывает GConfig->SetArray(TEXT("Launcher.DeviceGroups"), TEXT("DeviceGroup"), DeviceGroupStrings, ConfigFileName)
733   Вызывает GConfig->Flush(false, ConfigFileName)
```

<a id="sym-951591"></a>

## FLauncherProfileManager::SaveSimpleProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 738 · function

```
void FLauncherProfileManager::SaveSimpleProfiles()
```

AST · строки 738–749

```
740 Цикл — for (TArray<ILauncherSimpleProfilePtr>::TIterator It(SimpleProfiles); It; ++It)
742   Объявляет — FString SimpleProfileFileName = FLauncherProfile::GetProfileFolder(false) / (*It)->GetDeviceName() + TEXT(".uslp");
743   Объявляет — FString Text;
744   Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&Text);
745   Вызывает (*It)->Save(Writer.Get())
746   Вызывает Writer->Close()
747   Вызывает FFileHelper::SaveStringToFile(Text, *SimpleProfileFileName)
```

<a id="sym-951592"></a>

## FLauncherProfileManager::SaveProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 752 · function

```
void FLauncherProfileManager::SaveProfiles()
```

AST · строки 752–758

```
754 Цикл — for (TArray<ILauncherProfilePtr>::TIterator It(SavedProfiles); It; ++It)
756   Вызывает SaveJSONProfile((*It).ToSharedRef())
```

<a id="sym-951593"></a>

## FLauncherProfileManager::MakeBuildCookRunParamsForProjectCustomBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.cpp, строка 760 · function

```
FString FLauncherProfileManager::MakeBuildCookRunParamsForProjectCustomBuild(const ILauncherProfileRef & InProfile,const TArray<FString> & InPlatforms) const
```

AST · строки 760–764

```
762 Объявляет — FString Result = FLauncherWorker::MakeBuildCookRunParamsForProjectCustomBuild(InProfile, InPlatforms);
763 Возвращает Result
```

<a id="sym-951594"></a>

## FLauncherProfileManager::FLauncherProfileManager

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 19 · prototype

```
FLauncherProfileManager::FLauncherProfileManager()
```

[Разбор связанной реализации](symbols-0952.md#sym-951552)

Комментарий исходника

```
Default constructor.
```

<a id="sym-951595"></a>

## FLauncherProfileManager::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 27 · prototype

```
void FLauncherProfileManager::Load()
```

[Разбор связанной реализации](symbols-0952.md#sym-951553)

Комментарий исходника

```
Loads the profiles and device groups.
```

<a id="sym-951596"></a>

## FLauncherProfileManager::AddDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 31 · prototype

```
void FLauncherProfileManager::AddDeviceGroup(const ILauncherDeviceGroupRef & DeviceGroup)
```

[Разбор связанной реализации](symbols-0952.md#sym-951554)

<a id="sym-951597"></a>

## FLauncherProfileManager::AddNewDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 33 · prototype

```
ILauncherDeviceGroupRef FLauncherProfileManager::AddNewDeviceGroup()
```

[Разбор связанной реализации](symbols-0952.md#sym-951555)

<a id="sym-951598"></a>

## FLauncherProfileManager::CreateUnmanagedDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 35 · prototype

```
ILauncherDeviceGroupRef FLauncherProfileManager::CreateUnmanagedDeviceGroup()
```

[Разбор связанной реализации](symbols-0952.md#sym-951556)

<a id="sym-951599"></a>

## FLauncherProfileManager::FindOrAddSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 37 · prototype

```
ILauncherSimpleProfilePtr FLauncherProfileManager::FindOrAddSimpleProfile(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951557)

<a id="sym-951600"></a>

## FLauncherProfileManager::FindSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 39 · prototype

```
ILauncherSimpleProfilePtr FLauncherProfileManager::FindSimpleProfile(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951558)

<a id="sym-951601"></a>

## FLauncherProfileManager::AddNewProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 41 · prototype

```
ILauncherProfileRef FLauncherProfileManager::AddNewProfile()
```

[Разбор связанной реализации](symbols-0952.md#sym-951559)

<a id="sym-951602"></a>

## FLauncherProfileManager::CreateUnsavedProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 43 · prototype

```
ILauncherProfileRef FLauncherProfileManager::CreateUnsavedProfile(FString ProfileName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951560)

<a id="sym-951603"></a>

## FLauncherProfileManager::AddProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 45 · prototype

```
void FLauncherProfileManager::AddProfile(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951561)

<a id="sym-951604"></a>

## FLauncherProfileManager::FindProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 47 · prototype

```
ILauncherProfilePtr FLauncherProfileManager::FindProfile(const FString & ProfileName)
```

[Разбор связанной реализации](symbols-0952.md#sym-951562)

<a id="sym-951605"></a>

## FLauncherProfileManager::GetAllDeviceGroups

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 49 · prototype

```
const TArray<ILauncherDeviceGroupPtr> & FLauncherProfileManager::GetAllDeviceGroups() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951563)

<a id="sym-951606"></a>

## FLauncherProfileManager::GetAllProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 51 · prototype

```
const TArray<ILauncherProfilePtr> & FLauncherProfileManager::GetAllProfiles() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951564)

<a id="sym-951607"></a>

## FLauncherProfileManager::GetDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 53 · prototype

```
ILauncherDeviceGroupPtr FLauncherProfileManager::GetDeviceGroup(const FGuid & GroupId) const
```

[Разбор связанной реализации](symbols-0952.md#sym-951565)

<a id="sym-951608"></a>

## FLauncherProfileManager::GetProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 55 · prototype

```
ILauncherProfilePtr FLauncherProfileManager::GetProfile(const FGuid & ProfileId) const
```

[Разбор связанной реализации](symbols-0952.md#sym-951566)

<a id="sym-951609"></a>

## FLauncherProfileManager::LoadProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 58 · prototype

```
ILauncherProfilePtr FLauncherProfileManager::LoadProfile(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0952.md#sym-951567)

<a id="sym-951610"></a>

## FLauncherProfileManager::LoadJSONProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 60 · prototype

```
ILauncherProfilePtr FLauncherProfileManager::LoadJSONProfile(FString ProfileFile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951568)

<a id="sym-951611"></a>

## FLauncherProfileManager::LoadSettings

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 62 · prototype

```
void FLauncherProfileManager::LoadSettings()
```

[Разбор связанной реализации](symbols-0952.md#sym-951569)

<a id="sym-951612"></a>

## FLauncherProfileManager::OnDeviceGroupAdded

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 64 · function

```
FOnLauncherProfileManagerDeviceGroupAdded & FLauncherProfileManager::OnDeviceGroupAdded()
```

Границы Ctags · строки 64–67

```
66 Возвращает DeviceGroupAddedDelegate
```

<a id="sym-951613"></a>

## FLauncherProfileManager::OnDeviceGroupRemoved

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 69 · function

```
FOnLauncherProfileManagerDeviceGroupRemoved & FLauncherProfileManager::OnDeviceGroupRemoved()
```

Границы Ctags · строки 69–72

```
71 Возвращает DeviceGroupRemovedDelegate
```

<a id="sym-951614"></a>

## FLauncherProfileManager::OnProfileAdded

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 74 · function

```
FOnLauncherProfileManagerProfileAdded & FLauncherProfileManager::OnProfileAdded()
```

Границы Ctags · строки 74–77

```
76 Возвращает ProfileAddedDelegate
```

<a id="sym-951615"></a>

## FLauncherProfileManager::OnProfileRemoved

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 79 · function

```
FOnLauncherProfileManagerProfileRemoved & FLauncherProfileManager::OnProfileRemoved()
```

Границы Ctags · строки 79–82

```
81 Возвращает ProfileRemovedDelegate
```

<a id="sym-951616"></a>

## FLauncherProfileManager::OnProjectChanged

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 84 · function

```
FOnLauncherProfileManagerProjectChanged & FLauncherProfileManager::OnProjectChanged()
```

Границы Ctags · строки 84–87

```
86 Возвращает ProjectChangedDelegate
```

<a id="sym-951617"></a>

## FLauncherProfileManager::OnPostProcessLaunchCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 89 · function

```
FOnLauncherProfilePostProcessCommandLine & FLauncherProfileManager::OnPostProcessLaunchCommandLine()
```

Границы Ctags · строки 89–92

```
91 Возвращает ProcessProcessLaunchCommandLine
```

<a id="sym-951618"></a>

## FLauncherProfileManager::OnPostProcessAutomatedTestCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 95 · function

```
FOnLauncherProfilePostProcessAutomatedTestCommandLine & FLauncherProfileManager::OnPostProcessAutomatedTestCommandLine()
```

Границы Ctags · строки 95–98

```
97 Возвращает PostProcessAutomatedTestCommandLine
```

<a id="sym-951619"></a>

## FLauncherProfileManager::OnPostProcessUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 100 · function

```
FOnLauncherProfilePostProcessUATCommandLine & FLauncherProfileManager::OnPostProcessUATCommandLine()
```

Границы Ctags · строки 100–103

```
102 Возвращает PostProcessUATCommandLine
```

<a id="sym-951620"></a>

## FLauncherProfileManager::RemoveDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 105 · prototype

```
void FLauncherProfileManager::RemoveDeviceGroup(const ILauncherDeviceGroupRef & DeviceGroup)
```

[Разбор связанной реализации](symbols-0952.md#sym-951570)

<a id="sym-951621"></a>

## FLauncherProfileManager::SaveDeviceGroups

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 107 · prototype

```
void FLauncherProfileManager::SaveDeviceGroups(bool bTrimUnused=false)
```

[Разбор связанной реализации](symbols-0952.md#sym-951590)

<a id="sym-951622"></a>

## FLauncherProfileManager::RemoveSimpleProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 109 · prototype

```
void FLauncherProfileManager::RemoveSimpleProfile(const ILauncherSimpleProfileRef & SimpleProfile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951571)

<a id="sym-951623"></a>

## FLauncherProfileManager::RemoveProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 111 · prototype

```
void FLauncherProfileManager::RemoveProfile(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951572)

<a id="sym-951624"></a>

## FLauncherProfileManager::SaveProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 114 · prototype

```
bool FLauncherProfileManager::SaveProfile(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951573)

<a id="sym-951625"></a>

## FLauncherProfileManager::SaveJSONProfile

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 116 · prototype

```
bool FLauncherProfileManager::SaveJSONProfile(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0952.md#sym-951574)

<a id="sym-951626"></a>

## FLauncherProfileManager::ChangeProfileName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 118 · prototype

```
void FLauncherProfileManager::ChangeProfileName(const ILauncherProfileRef & Profile,FString Name)
```

[Разбор связанной реализации](symbols-0952.md#sym-951575)

<a id="sym-951627"></a>

## FLauncherProfileManager::RegisterProfileWizard

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 120 · prototype

```
void FLauncherProfileManager::RegisterProfileWizard(const ILauncherProfileWizardPtr & ProfileWizard)
```

[Разбор связанной реализации](symbols-0952.md#sym-951576)

<a id="sym-951628"></a>

## FLauncherProfileManager::UnregisterProfileWizard

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 122 · prototype

```
void FLauncherProfileManager::UnregisterProfileWizard(const ILauncherProfileWizardPtr & ProfileWizard)
```

[Разбор связанной реализации](symbols-0952.md#sym-951577)

<a id="sym-951629"></a>

## FLauncherProfileManager::GetProfileWizards

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 124 · prototype

```
const TArray<ILauncherProfileWizardPtr> & FLauncherProfileManager::GetProfileWizards() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951578)

<a id="sym-951630"></a>

## FLauncherProfileManager::SaveSettings

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 126 · prototype

```
void FLauncherProfileManager::SaveSettings()
```

[Разбор связанной реализации](symbols-0952.md#sym-951579)

<a id="sym-951631"></a>

## FLauncherProfileManager::GetProjectName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 128 · prototype

```
FString FLauncherProfileManager::GetProjectName() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951580)

<a id="sym-951632"></a>

## FLauncherProfileManager::GetProjectBasePath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 130 · prototype

```
FString FLauncherProfileManager::GetProjectBasePath() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951581)

<a id="sym-951633"></a>

## FLauncherProfileManager::GetProjectPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 132 · prototype

```
FString FLauncherProfileManager::GetProjectPath() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951582)

<a id="sym-951634"></a>

## FLauncherProfileManager::SetProjectPath

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 134 · prototype

```
void FLauncherProfileManager::SetProjectPath(const FString & InProjectPath)
```

[Разбор связанной реализации](symbols-0952.md#sym-951583)

<a id="sym-951635"></a>

## FLauncherProfileManager::GetBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 136 · prototype

```
FString FLauncherProfileManager::GetBuildTarget() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951584)

<a id="sym-951636"></a>

## FLauncherProfileManager::SetBuildTarget

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 138 · prototype

```
void FLauncherProfileManager::SetBuildTarget(const FString & InBuildTarget)
```

[Разбор связанной реализации](symbols-0952.md#sym-951585)

<a id="sym-951637"></a>

## FLauncherProfileManager::GetAllExplicitBuildTargetNames

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 141 · prototype

```
const TArray<FString> FLauncherProfileManager::GetAllExplicitBuildTargetNames() const
```

[Разбор связанной реализации](symbols-0952.md#sym-951586)

<a id="sym-951638"></a>

## FLauncherProfileManager::MakeBuildCookRunParamsForProjectCustomBuild

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 143 · prototype

```
FString FLauncherProfileManager::MakeBuildCookRunParamsForProjectCustomBuild(const ILauncherProfileRef & InProfile,const TArray<FString> & InPlatforms) const
```

[Разбор связанной реализации](symbols-0952.md#sym-951593)

<a id="sym-951639"></a>

## FLauncherProfileManager::LoadDeviceGroups

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 152 · prototype

```
void FLauncherProfileManager::LoadDeviceGroups()
```

[Разбор связанной реализации](symbols-0952.md#sym-951587)

Комментарий исходника

```
Loads all the device groups from a config file
```

<a id="sym-951640"></a>

## FLauncherProfileManager::LoadProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 157 · prototype

```
void FLauncherProfileManager::LoadProfiles()
```

[Разбор связанной реализации](symbols-0952.md#sym-951588)

Комментарий исходника

```
Load all profiles from disk.
```

<a id="sym-951641"></a>

## FLauncherProfileManager::ParseDeviceGroup

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 166 · prototype

```
ILauncherDeviceGroupPtr FLauncherProfileManager::ParseDeviceGroup(const FString & GroupString)
```

[Разбор связанной реализации](symbols-0952.md#sym-951589)

Комментарий исходника

```
Create a new device group from the specified string value.

@param GroupString - The string to parse.

@return The new device group object.
```

<a id="sym-951642"></a>

## FLauncherProfileManager::SaveSimpleProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 171 · prototype

```
void FLauncherProfileManager::SaveSimpleProfiles()
```

[Разбор связанной реализации](symbols-0952.md#sym-951591)

Комментарий исходника

```
Saves all simple profiles to disk.
```

<a id="sym-951643"></a>

## FLauncherProfileManager::SaveProfiles

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 176 · prototype

```
void FLauncherProfileManager::SaveProfiles()
```

[Разбор связанной реализации](symbols-0952.md#sym-951592)

Комментарий исходника

```
Saves all profiles to disk.
```

<a id="sym-951644"></a>

## FLauncherProfileManager::GetLegacyProfileFolder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileManager.h, строка 185 · function

```
FString FLauncherProfileManager::GetLegacyProfileFolder()
```

AST · строки 185–188

```
187 Возвращает FPaths::EngineSavedDir() / TEXT("Launcher")
```

<a id="sym-951645"></a>

## FLauncherProfileUATCommand::FLauncherProfileUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 18 · function

```
FLauncherProfileUATCommand::FLauncherProfileUATCommand(TSharedPtr<FLauncherProfile> InProfile,const TCHAR * InInternalName=TEXT (""),const TCHAR * InUserTypeName=TEXT (""))
```

AST · строки 18–23

```
19 Инициализирует — : Profile(InProfile) , InternalName(InInternalName) , UserTypeName(InUserTypeName)
22 Пустое тело функции.
```

<a id="sym-951646"></a>

## FLauncherProfileUATCommand::SetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 25 · function

```
void FLauncherProfileUATCommand::SetUATCommand(const TCHAR * InUATCommand)
```

AST · строки 25–32

```
27 Записывает в UATCommand значение InUATCommand
28 Если (Profile)
30   Вызывает Profile->Validate()
```

<a id="sym-951647"></a>

## FLauncherProfileUATCommand::GetUATCommand

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 34 · function

```
const FString & FLauncherProfileUATCommand::GetUATCommand() const
```

Границы Ctags · строки 34–37

```
36 Возвращает UATCommand
```

<a id="sym-951648"></a>

## FLauncherProfileUATCommand::SetAdditionalUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 39 · function

```
void FLauncherProfileUATCommand::SetAdditionalUATCommandLine(const TCHAR * InAdditionalCommandLine)
```

AST · строки 39–46

```
41 Записывает в UATCommandLine значение InAdditionalCommandLine
42 Если (Profile)
44   Вызывает Profile->Validate()
```

<a id="sym-951649"></a>

## FLauncherProfileUATCommand::GetAdditionalUATCommandLine

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 47 · function

```
const FString & FLauncherProfileUATCommand::GetAdditionalUATCommandLine() const
```

Границы Ctags · строки 47–50

```
49 Возвращает UATCommandLine
```

<a id="sym-951650"></a>

## FLauncherProfileUATCommand::SetEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 52 · function

```
void FLauncherProfileUATCommand::SetEnabled(bool bInEnabled)
```

AST · строки 52–59

```
54 Записывает в bEnabled значение bInEnabled
55 Если (Profile)
57   Вызывает Profile->Validate()
```

<a id="sym-951651"></a>

## FLauncherProfileUATCommand::IsEnabled

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 60 · function

```
bool FLauncherProfileUATCommand::IsEnabled() const
```

AST · строки 60–63

```
62 Возвращает bEnabled
```

<a id="sym-951652"></a>

## FLauncherProfileUATCommand::SetOrder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 65 · function

```
void FLauncherProfileUATCommand::SetOrder(int32 InOrder)
```

AST · строки 65–72

```
67 Записывает в Order значение InOrder
68 Если (Profile)
70   Вызывает Profile->Validate()
```

<a id="sym-951653"></a>

## FLauncherProfileUATCommand::GetOrder

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 73 · function

```
int32 FLauncherProfileUATCommand::GetOrder() const
```

AST · строки 73–76

```
75 Возвращает Order
```

<a id="sym-951654"></a>

## FLauncherProfileUATCommand::GetInternalName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 78 · function

```
const TCHAR * FLauncherProfileUATCommand::GetInternalName() const
```

AST · строки 78–81

```
80 Возвращает *InternalName
```

<a id="sym-951655"></a>

## FLauncherProfileUATCommand::SetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 83 · function

```
void FLauncherProfileUATCommand::SetDescription(const FString & NewDescription)
```

AST · строки 83–90

```
85 Записывает в Description значение NewDescription
86 Если (Profile)
88   Вызывает Profile->Validate()
```

<a id="sym-951656"></a>

## FLauncherProfileUATCommand::GetDescription

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 92 · function

```
FString FLauncherProfileUATCommand::GetDescription() const
```

AST · строки 92–95

```
94 Возвращает Description
```

<a id="sym-951657"></a>

## FLauncherProfileUATCommand::SetUserTypeName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 97 · function

```
void FLauncherProfileUATCommand::SetUserTypeName(const FString & NewUserTypeName)
```

AST · строки 97–104

```
99 Записывает в UserTypeName значение NewUserTypeName
100 Если (Profile)
102   Вызывает Profile->Validate()
```

<a id="sym-951658"></a>

## FLauncherProfileUATCommand::GetUserTypeName

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 106 · function

```
FString FLauncherProfileUATCommand::GetUserTypeName() const
```

AST · строки 106–109

```
108 Возвращает UserTypeName
```

<a id="sym-951659"></a>

## FLauncherProfileUATCommand::AsAutomatedTest

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 111 · function

```
ILauncherProfileAutomatedTestPtr FLauncherProfileUATCommand::AsAutomatedTest()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 111–114

```
113 Возвращает nullptr
```

<a id="sym-951660"></a>

## FLauncherProfileUATCommand::AsBuildCookRun

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 116 · function

```
ILauncherProfileBuildCookRunPtr FLauncherProfileUATCommand::AsBuildCookRun()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–119

```
118 Возвращает nullptr
```

<a id="sym-951661"></a>

## FLauncherProfileUATCommand::Load

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 132 · function

```
bool FLauncherProfileUATCommand::Load(const FJsonObject & Object)
```

AST · строки 132–161

```
134 Объявляет — EVersion Version = EVersion::Original;
135 Если (!Object.TryGetNumberField(TEXT("Version"), (uint32&)Version))
137   Записывает в Version значение EVersion::Original
139 Если (Version > EVersion::Latest)
141   Возвращает false
144 Записывает в InternalName значение Object.GetStringField(TEXT("InternalName"))
145 Записывает в UATCommand значение Object.GetStringField(TEXT("UATCommand"))
146 Записывает в UATCommandLine значение Object.GetStringField(TEXT("AdditionalCommandLine"))
147 Записывает в bEnabled значение Object.GetBoolField(TEXT("Enabled"))
148 Записывает в Order значение Object.GetIntegerField(TEXT("Order"))
150 Если (Version >= EVersion::FirstVersioned)
152   Записывает в Description значение Object.GetStringField(TEXT("Description"))
155 Записывает в UserTypeName значение InternalName
156 Если (Version >= EVersion::AddUserTypeName)
158   Записывает в UserTypeName значение Object.GetStringField(TEXT("UserTypeName"))
160 Возвращает true
```

<a id="sym-951662"></a>

## FLauncherProfileUATCommand::Save

Source/Developer/LauncherServices/Private/Profiles/LauncherProfileUATCommand.h, строка 163 · function

```
void FLauncherProfileUATCommand::Save(TJsonWriter<> & Writer)
```

AST · строки 163–176

```
165 Вызывает Writer.WriteObjectStart()
166 Вызывает Writer.WriteValue(TEXT("Type"), TypeName)
167 Вызывает Writer.WriteValue(TEXT("Version"), (uint32)EVersion::Latest)
168 Вызывает Writer.WriteValue(TEXT("InternalName"), InternalName)
169 Вызывает Writer.WriteValue(TEXT("UATCommand"), UATCommand)
170 Вызывает Writer.WriteValue(TEXT("AdditionalCommandLine"), UATCommandLine)
171 Вызывает Writer.WriteValue(TEXT("Enabled"), bEnabled)
172 Вызывает Writer.WriteValue(TEXT("Order"), Order)
173 Вызывает Writer.WriteValue(TEXT("Description"), Description)
174 Вызывает Writer.WriteValue(TEXT("UserTypeName"), UserTypeName)
175 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-951663"></a>

## FGameProjectHelper::GetAvailableConfigurations

Source/Developer/LauncherServices/Public/GameProjectHelper.h, строка 25 · function

```
TArray<FString> FGameProjectHelper::GetAvailableConfigurations(const FString & GameName)
```

AST · строки 25–36

```
27 Объявляет — TArray<FString> Result;
30 Вызывает Result.Add(TEXT("Debug"))
31 Вызывает Result.Add(TEXT("Development"))
32 Вызывает Result.Add(TEXT("Shipping"))
33 Вызывает Result.Add(TEXT("Test"))
35 Возвращает Result
```

<a id="sym-951664"></a>

## FGameProjectHelper::GetAvailableGames

Source/Developer/LauncherServices/Public/GameProjectHelper.h, строка 43 · function

```
TArray<FString> FGameProjectHelper::GetAvailableGames()
```

AST · строки 43–65

```
47 Объявляет — TArray<FString> Result;
48 Объявляет — TArray<FString> DirectoryNames;
50 Объявляет — FString SearchPath = FPaths::RootDir() / FString(TEXT("*"));
52 Вызывает IFileManager::Get().FindFiles(DirectoryNames, *SearchPath, false, true)
54 Цикл — for (int32 FileIndex = 0; FileIndex < DirectoryNames.Num(); ++FileIndex)
56   Объявляет — FString GameName = DirectoryNames[FileIndex];
58   Если (IsGameAvailable(GameName))
60     Вызывает Result.AddUnique(GameName)
64 Возвращает Result
```

<a id="sym-951665"></a>

## FGameProjectHelper::GetAvailableMaps

Source/Developer/LauncherServices/Public/GameProjectHelper.h, строка 76 · function

```
TArray<FString> FGameProjectHelper::GetAvailableMaps(FString GameName,bool IncludeEngineMaps,bool Sorted)
```

AST · строки 76–114

```
78 Объявляет — TArray<FString> Result;
79 Объявляет — TArray<FString> EnginemapNames;
80 Объявляет — TArray<FString> ProjectMapNames;
82 Объявляет — const FString WildCard = FString::Printf(TEXT("*%s"), *FPackageName::GetMapPackageExtension());
85 Вызывает IFileManager::Get().FindFilesRecursive(ProjectMapNames, *FPaths::Combine(*FPaths::RootDir(), *GameName, TEXT("Content")), *WildCard, true, false)
88 Если (ProjectMapNames.Num() == 0)
90   Вызывает IFileManager::Get().FindFilesRecursive(ProjectMapNames, *FPaths::Combine(*GameName, TEXT("Content")), *WildCard, true, false)
93 Цикл — for (int32 i = 0; i < ProjectMapNames.Num(); i++)
95   Вызывает Result.Add(FPaths::GetBaseFilename(ProjectMapNames[i]))
98 Если (IncludeEngineMaps)
100   Вызывает IFileManager::Get().FindFilesRecursive( EnginemapNames, *FPaths::Combine(*FPaths::RootDir(), TEXT("Engine"), TEXT("Content"), TEXT("Maps")), *WildCard, true, false)
102   Цикл — for (int32 i = 0; i < EnginemapNames.Num(); i++)
104     Вызывает Result.Add(FPaths::GetBaseFilename(EnginemapNames[i]))
108 Если (Sorted)
110   Вызывает Result.Sort()
113 Возвращает Result
```

<a id="sym-951666"></a>

## FGameProjectHelper::IsGameAvailable

Source/Developer/LauncherServices/Public/GameProjectHelper.h, строка 123 · function

```
bool FGameProjectHelper::IsGameAvailable(FString GameName)
```

AST · строки 123–132

```
125 Объявляет — const bool bIsEngineDirectory = (GameName == TEXT("Engine"));
126 Если (!bIsEngineDirectory && IFileManager::Get().DirectoryExists(*(FPaths::RootDir() / GameName / TEXT("Config"))))
128   Возвращает true
131 Возвращает false
```

<a id="sym-951667"></a>

## FGameProjectHelper::GetExplicitBuildTargetsForProject

Source/Developer/LauncherServices/Public/GameProjectHelper.h, строка 139 · function

```
TArray<FString> FGameProjectHelper::GetExplicitBuildTargetsForProject(const FString & InProjectFilePath,const TSet<EBuildTargetType> * InFilterTargetTypes=nullptr)
```

AST · строки 139–180

```
141 Объявляет — TArray<FString> ExplicitBuildTargetNames;
143 Если (!InProjectFilePath.IsEmpty())
146   Если (InFilterTargetTypes != nullptr && InFilterTargetTypes->Num() == 0)
148     Записывает в InFilterTargetTypes значение nullptr
152   Объявляет — TMap<EBuildTargetType,TArray<FString>> BuildTargetNamesByType;
153   Объявляет — const TArray<FTargetInfo>& Targets = FDesktopPlatformModule::Get()->GetTargetsForProject(InProjectFilePath);
154   Перебор — for (const FTargetInfo& Target : Targets)
156     Если (Target.Type != EBuildTargetType::Game && Target.Type != EBuildTargetType::Client && Target.Type != EBuildTargetType::Server)
158       Переходит к следующей итерации — continue;
161     Если (InFilterTargetTypes != nullptr && !InFilterTargetTypes->Contains(Target.Type) )
163       Переходит к следующей итерации — continue;
166     Вызывает BuildTargetNamesByType.FindOrAdd(Target.Type).Add(Target.Name)
170   Перебор — for (auto& Itr : BuildTargetNamesByType)
172     Если (Itr.Value.Num() > 1)
174       Вызывает ExplicitBuildTargetNames.Append(Itr.Value)
179 Возвращает MoveTemp(ExplicitBuildTargetNames)
```

<a id="sym-951668"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/LauncherServices/Public/ILauncher.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLauncherWorkerStarted,ILauncherWorkerPtr,ILauncherProfileRef)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLauncherWorkerStarted,ILauncherWorkerPtr,ILauncherProfileRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-951669"></a>

## ILauncher::Launch

Source/Developer/LauncherServices/Public/ILauncher.h, строка 35 · prototype

```
ILauncherWorkerPtr ILauncher::Launch(const TSharedRef<ITargetDeviceProxyManager> & DeviceProxyManager,const ILauncherProfileRef & Profile)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951670"></a>

## ILauncher::~ILauncher

Source/Developer/LauncherServices/Public/ILauncher.h, строка 40 · prototype

```
ILauncher::~ILauncher()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-951671"></a>

## ILauncherDeviceGroup::AddDevice

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 46 · prototype

```
void ILauncherDeviceGroup::AddDevice(const FString & DeviceID)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951672"></a>

## ILauncherDeviceGroup::GetDeviceIDs

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 53 · prototype

```
const TArray<FString> & ILauncherDeviceGroup::GetDeviceIDs()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951673"></a>

## ILauncherDeviceGroup::GetId

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 60 · prototype

```
FGuid ILauncherDeviceGroup::GetId() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951674"></a>

## ILauncherDeviceGroup::GetName

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 67 · prototype

```
const FString & ILauncherDeviceGroup::GetName() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951675"></a>

## ILauncherDeviceGroup::GetNumDevices

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 74 · prototype

```
int32 ILauncherDeviceGroup::GetNumDevices() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951676"></a>

## ILauncherDeviceGroup::RemoveDevice

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 81 · prototype

```
void ILauncherDeviceGroup::RemoveDevice(const FString & DeviceID)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951677"></a>

## ILauncherDeviceGroup::RemoveAllDevices

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 87 · prototype

```
void ILauncherDeviceGroup::RemoveAllDevices()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951678"></a>

## ILauncherDeviceGroup::SetName

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 94 · prototype

```
void ILauncherDeviceGroup::SetName(const FString & NewName)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951679"></a>

## ILauncherDeviceGroup::OnDeviceAdded

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 103 · prototype

```
FOnLauncherDeviceGroupDeviceAdded & ILauncherDeviceGroup::OnDeviceAdded()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951680"></a>

## ILauncherDeviceGroup::OnDeviceRemoved

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 110 · prototype

```
FOnLauncherDeviceGroupDeviceRemoved & ILauncherDeviceGroup::OnDeviceRemoved()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951681"></a>

## ILauncherDeviceGroup::~ILauncherDeviceGroup

Source/Developer/LauncherServices/Public/ILauncherDeviceGroup.h, строка 115 · prototype

```
ILauncherDeviceGroup::~ILauncherDeviceGroup()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-951682"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLauncherProfile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-951683"></a>

## ILauncherSimpleProfile::GetDeviceName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 39 · prototype

```
const FString & ILauncherSimpleProfile::GetDeviceName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951684"></a>

## ILauncherSimpleProfile::GetDeviceVariant

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 47 · prototype

```
FName ILauncherSimpleProfile::GetDeviceVariant() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951685"></a>

## ILauncherSimpleProfile::GetBuildConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 55 · prototype

```
EBuildConfiguration ILauncherSimpleProfile::GetBuildConfiguration() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951686"></a>

## ILauncherSimpleProfile::GetCookMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 62 · prototype

```
ELauncherProfileCookModes::Type ILauncherSimpleProfile::GetCookMode() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951687"></a>

## ILauncherSimpleProfile::Load

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 69 · prototype

```
bool ILauncherSimpleProfile::Load(const FJsonObject & Object)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951688"></a>

## ILauncherSimpleProfile::Save

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 76 · prototype

```
void ILauncherSimpleProfile::Save(TJsonWriter<> & Writer)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951689"></a>

## ILauncherSimpleProfile::SetDeviceName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 83 · prototype

```
void ILauncherSimpleProfile::SetDeviceName(const FString & InDeviceName)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951690"></a>

## ILauncherSimpleProfile::SetDeviceVariant

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 91 · prototype

```
void ILauncherSimpleProfile::SetDeviceVariant(FName InVariant)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951691"></a>

## ILauncherSimpleProfile::SetBuildConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 99 · prototype

```
void ILauncherSimpleProfile::SetBuildConfiguration(EBuildConfiguration InConfiguration)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951692"></a>

## ILauncherSimpleProfile::SetCookMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 107 · prototype

```
void ILauncherSimpleProfile::SetCookMode(ELauncherProfileCookModes::Type InMode)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951693"></a>

## ILauncherSimpleProfile::Serialize

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 116 · prototype

```
bool ILauncherSimpleProfile::Serialize(FArchive & Archive)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951694"></a>

## ILauncherSimpleProfile::SetDefaults

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 119 · prototype

```
void ILauncherSimpleProfile::SetDefaults()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951695"></a>

## ILauncherSimpleProfile::~ILauncherSimpleProfile

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 126 · prototype

```
ILauncherSimpleProfile::~ILauncherSimpleProfile()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-951696"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 142 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLauncherProfileDeployedDeviceGroupChanged,const ILauncherDeviceGroupPtr &)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLauncherProfileDeployedDeviceGroupChanged,const ILauncherDeviceGroupPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-951697"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 148 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnProfileBuildTargetOptionsChanged)
```

Явное объявление · строки 148–148

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProfileBuildTargetOptionsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-951698"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 152 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLauncherProfileUATCommandChanged,const ILauncherProfileUATCommandRef &)
```

Явное объявление · строки 152–152

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLauncherProfileUATCommandChanged,const ILauncherProfileUATCommandRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-951699"></a>

## DECLARE_DELEGATE

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 165 · prototype

```
DECLARE_DELEGATE(FCookCanceledDelegate)
```

Явное объявление · строки 165–165

```
Объявляет одноадресный делегат. Аргументы объявления — (FCookCanceledDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-951700"></a>

## ILauncherProfile::GetId

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 179 · prototype

```
FGuid ILauncherProfile::GetId() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951701"></a>

## ILauncherProfile::GetFileName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 186 · prototype

```
FString ILauncherProfile::GetFileName() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951702"></a>

## ILauncherProfile::GetFilePath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 193 · prototype

```
FString ILauncherProfile::GetFilePath() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951703"></a>

## ILauncherProfile::GetName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 200 · prototype

```
FString ILauncherProfile::GetName() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951704"></a>

## ILauncherProfile::GetDescription

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 207 · prototype

```
FString ILauncherProfile::GetDescription() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951705"></a>

## ILauncherProfile::HasValidationError

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 215 · prototype

```
bool ILauncherProfile::HasValidationError(ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951706"></a>

## ILauncherProfile::HasValidationError

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 224 · prototype

```
bool ILauncherProfile::HasValidationError(ELauncherProfileValidationErrors::Type Error,ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951707"></a>

## ILauncherProfile::AddCustomError

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 236 · prototype

```
void ILauncherProfile::AddCustomError(const FString & UniqueId,const FText & Text,ILauncherProfileUATCommandPtr UATCommand=nullptr)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951708"></a>

## ILauncherProfile::HasCustomError

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 244 · prototype

```
bool ILauncherProfile::HasCustomError(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951709"></a>

## ILauncherProfile::GetCustomErrorText

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 252 · prototype

```
FText ILauncherProfile::GetCustomErrorText(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951710"></a>

## ILauncherProfile::GetAllCustomErrors

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 259 · prototype

```
TArray<FString> ILauncherProfile::GetAllCustomErrors(ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951711"></a>

## ILauncherProfile::AddCustomWarning

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 270 · prototype

```
void ILauncherProfile::AddCustomWarning(const FString & UniqueId,const FText & Text,ILauncherProfileUATCommandPtr UATCommand=nullptr)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951712"></a>

## ILauncherProfile::HasCustomWarning

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 277 · prototype

```
bool ILauncherProfile::HasCustomWarning(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951713"></a>

## ILauncherProfile::GetCustomWarningText

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 285 · prototype

```
FText ILauncherProfile::GetCustomWarningText(const FString & UniqueId,ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951714"></a>

## ILauncherProfile::GetAllCustomWarnings

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 292 · prototype

```
TArray<FString> ILauncherProfile::GetAllCustomWarnings(ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951715"></a>

## ILauncherProfile::RefreshCustomWarningsAndErrors

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 298 · prototype

```
void ILauncherProfile::RefreshCustomWarningsAndErrors(ILauncherProfileUATCommandPtr UATCommand=nullptr)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951716"></a>

## ILauncherProfile::GetInvalidPlatform

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 307 · prototype

```
FString ILauncherProfile::GetInvalidPlatform(ILauncherProfileUATCommandPtr UATCommand=nullptr) const
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951717"></a>

## ILauncherProfile::IsDeployablePlatform

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 319 · prototype

```
bool ILauncherProfile::IsDeployablePlatform(const FString & PlatformName)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951718"></a>

## ILauncherProfile::IsValidForLaunch

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 326 · prototype

```
bool ILauncherProfile::IsValidForLaunch()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951719"></a>

## ILauncherProfile::Load

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 331 · prototype

```
bool ILauncherProfile::Load(const FJsonObject & Object)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951720"></a>

## ILauncherProfile::Serialize

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 340 · prototype

```
bool ILauncherProfile::Serialize(FArchive & Archive)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951721"></a>

## ILauncherProfile::Save

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 345 · prototype

```
void ILauncherProfile::Save(TJsonWriter<> & Writer)
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951722"></a>

## ILauncherProfile::SetDefaults

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 348 · prototype

```
void ILauncherProfile::SetDefaults()
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951723"></a>

## ILauncherProfile::AssignId

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 353 · prototype

```
void ILauncherProfile::AssignId(bool bOverrideExisting=false)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951724"></a>

## ILauncherProfile::SetName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 360 · prototype

```
void ILauncherProfile::SetName(const FString & NewName)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951725"></a>

## ILauncherProfile::SetDescription

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 367 · prototype

```
void ILauncherProfile::SetDescription(const FString & NewDescription)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951726"></a>

## ILauncherProfile::SetNotForLicensees

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 373 · prototype

```
void ILauncherProfile::SetNotForLicensees()
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951727"></a>

## ILauncherProfile::OnIsCookFinished

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 380 · prototype

```
FIsCookFinishedDelegate & ILauncherProfile::OnIsCookFinished()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951728"></a>

## ILauncherProfile::OnCookCanceled

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 386 · prototype

```
FCookCanceledDelegate & ILauncherProfile::OnCookCanceled()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951729"></a>

## ILauncherProfile::GetBuildConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 397 · prototype

```
EBuildConfiguration ILauncherProfile::GetBuildConfiguration() const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951730"></a>

## ILauncherProfile::HasBuildTargetSpecified

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 405 · prototype

```
bool ILauncherProfile::HasBuildTargetSpecified() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951731"></a>

## ILauncherProfile::GetBuildTarget

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 414 · prototype

```
FString ILauncherProfile::GetBuildTarget() const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951732"></a>

## ILauncherProfile::GetCookConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 423 · prototype

```
EBuildConfiguration ILauncherProfile::GetCookConfiguration() const
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951733"></a>

## ILauncherProfile::GetCookMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 431 · prototype

```
ELauncherProfileCookModes::Type ILauncherProfile::GetCookMode() const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951734"></a>

## ILauncherProfile::GetCookOptions

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 439 · prototype

```
const FString & ILauncherProfile::GetCookOptions() const
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951735"></a>

## ILauncherProfile::GetSkipCookingEditorContent

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 443 · prototype

```
const bool ILauncherProfile::GetSkipCookingEditorContent() const
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951736"></a>

## ILauncherProfile::SetSkipCookingEditorContent

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 452 · prototype

```
void ILauncherProfile::SetSkipCookingEditorContent(const bool InSkipCookingEditorContent)
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951737"></a>

## ILauncherProfile::GetCookedCultures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 462 · prototype

```
const TArray<FString> & ILauncherProfile::GetCookedCultures() const
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951738"></a>

## ILauncherProfile::GetCookedMaps

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 472 · prototype

```
const TArray<FString> & ILauncherProfile::GetCookedMaps() const
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951739"></a>

## ILauncherProfile::GetCookedPlatforms

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 482 · prototype

```
const TArray<FString> & ILauncherProfile::GetCookedPlatforms() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951740"></a>

## ILauncherProfile::GetDefaultLaunchRole

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 490 · prototype

```
const ILauncherProfileLaunchRoleRef & ILauncherProfile::GetDefaultLaunchRole() const
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951741"></a>

## ILauncherProfile::GetDeployedDeviceGroup

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 499 · prototype

```
ILauncherDeviceGroupPtr ILauncherProfile::GetDeployedDeviceGroup()
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951742"></a>

## ILauncherProfile::GetDefaultDeployPlatform

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 506 · prototype

```
const FName ILauncherProfile::GetDefaultDeployPlatform() const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951743"></a>

## ILauncherProfile::GetDeploymentMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 515 · prototype

```
ELauncherProfileDeploymentModes::Type ILauncherProfile::GetDeploymentMode() const
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951744"></a>

## ILauncherProfile::GetForceClose

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 524 · prototype

```
bool ILauncherProfile::GetForceClose() const
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951745"></a>

## ILauncherProfile::GetLaunchMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 533 · prototype

```
ELauncherProfileLaunchModes::Type ILauncherProfile::GetLaunchMode() const
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951746"></a>

## ILauncherProfile::GetLaunchRoles

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 542 · prototype

```
const TArray<ILauncherProfileLaunchRolePtr> & ILauncherProfile::GetLaunchRoles() const
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951747"></a>

## ILauncherProfile::GetLaunchRolesFor

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 551 · prototype

```
const int32 ILauncherProfile::GetLaunchRolesFor(const FString & DeviceId,TArray<ILauncherProfileLaunchRolePtr> & OutRoles)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951748"></a>

## ILauncherProfile::GetPackagingMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 560 · prototype

```
ELauncherProfilePackagingModes::Type ILauncherProfile::GetPackagingMode() const
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951749"></a>

## ILauncherProfile::GetPackageDirectory

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 569 · prototype

```
FString ILauncherProfile::GetPackageDirectory() const
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951750"></a>

## ILauncherProfile::IsArchiving

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 577 · prototype

```
bool ILauncherProfile::IsArchiving() const
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951751"></a>

## ILauncherProfile::GetArchiveDirectory

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 586 · prototype

```
FString ILauncherProfile::GetArchiveDirectory() const
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951752"></a>

## ILauncherProfile::HasProjectSpecified

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 594 · prototype

```
bool ILauncherProfile::HasProjectSpecified() const
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951753"></a>

## ILauncherProfile::GetProjectName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 599 · prototype

```
FString ILauncherProfile::GetProjectName() const
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951754"></a>

## ILauncherProfile::GetProjectBasePath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 604 · prototype

```
FString ILauncherProfile::GetProjectBasePath() const
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951755"></a>

## ILauncherProfile::GetProjectPath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 612 · prototype

```
FString ILauncherProfile::GetProjectPath() const
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951756"></a>

## ILauncherProfile::GetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 622 · prototype

```
FString ILauncherProfile::GetAdditionalCommandLineParameters() const
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951757"></a>

## ILauncherProfile::GetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 632 · prototype

```
FString ILauncherProfile::GetAdditionalTargetCommandLineParameters(EBuildTargetType BuildTargetType) const
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951758"></a>

## ILauncherProfile::GetTimeout

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 641 · prototype

```
uint32 ILauncherProfile::GetTimeout() const
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951759"></a>

## ILauncherProfile::IsGeneratingPatch

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 648 · prototype

```
bool ILauncherProfile::IsGeneratingPatch() const
```

Явное объявление · строки 648–648

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951760"></a>

## ILauncherProfile::ShouldAddPatchLevel

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 653 · prototype

```
bool ILauncherProfile::ShouldAddPatchLevel() const
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951761"></a>

## ILauncherProfile::ShouldStageBaseReleasePaks

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 659 · prototype

```
bool ILauncherProfile::ShouldStageBaseReleasePaks() const
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951762"></a>

## ILauncherProfile::GetBuildMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 668 · prototype

```
ELauncherProfileBuildModes::Type ILauncherProfile::GetBuildMode() const
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951763"></a>

## ILauncherProfile::ShouldBuild

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 677 · prototype

```
bool ILauncherProfile::ShouldBuild()
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951764"></a>

## ILauncherProfile::IsFastIterate

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 686 · prototype

```
bool ILauncherProfile::IsFastIterate() const
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951765"></a>

## ILauncherProfile::IsBuildingUAT

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 694 · prototype

```
bool ILauncherProfile::IsBuildingUAT() const
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951766"></a>

## ILauncherProfile::IsCookingIncrementally

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 703 · prototype

```
bool ILauncherProfile::IsCookingIncrementally() const
```

Явное объявление · строки 703–703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951767"></a>

## ILauncherProfile::GetIncrementalCookMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 712 · prototype

```
ELauncherProfileIncrementalCookMode::Type ILauncherProfile::GetIncrementalCookMode() const
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951768"></a>

## ILauncherProfile::IsIterateSharedCookedBuild

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 715 · prototype

```
bool ILauncherProfile::IsIterateSharedCookedBuild() const
```

Явное объявление · строки 715–715

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951769"></a>

## ILauncherProfile::IsCompressed

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 724 · prototype

```
bool ILauncherProfile::IsCompressed() const
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951770"></a>

## ILauncherProfile::IsEncryptingIniFiles

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 732 · prototype

```
bool ILauncherProfile::IsEncryptingIniFiles() const
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951771"></a>

## ILauncherProfile::IsForDistribution

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 740 · prototype

```
bool ILauncherProfile::IsForDistribution() const
```

Явное объявление · строки 740–740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951772"></a>

## ILauncherProfile::IsCookingUnversioned

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 749 · prototype

```
bool ILauncherProfile::IsCookingUnversioned() const
```

Явное объявление · строки 749–749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951773"></a>

## ILauncherProfile::IsDeployingIncrementally

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 758 · prototype

```
bool ILauncherProfile::IsDeployingIncrementally() const
```

Явное объявление · строки 758–758

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951774"></a>

## ILauncherProfile::IsFileServerHidden

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 767 · prototype

```
bool ILauncherProfile::IsFileServerHidden() const
```

Явное объявление · строки 767–767

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951775"></a>

## ILauncherProfile::IsFileServerStreaming

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 776 · prototype

```
bool ILauncherProfile::IsFileServerStreaming() const
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951776"></a>

## ILauncherProfile::IsPackingWithUnrealPak

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 785 · prototype

```
bool ILauncherProfile::IsPackingWithUnrealPak() const
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951777"></a>

## ILauncherProfile::IsIncludingPrerequisites

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 794 · prototype

```
bool ILauncherProfile::IsIncludingPrerequisites() const
```

Явное объявление · строки 794–794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951778"></a>

## ILauncherProfile::IsGeneratingChunks

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 802 · prototype

```
bool ILauncherProfile::IsGeneratingChunks() const
```

Явное объявление · строки 802–802

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951779"></a>

## ILauncherProfile::IsGenerateHttpChunkData

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 810 · prototype

```
bool ILauncherProfile::IsGenerateHttpChunkData() const
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951780"></a>

## ILauncherProfile::GetHttpChunkDataDirectory

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 818 · prototype

```
FString ILauncherProfile::GetHttpChunkDataDirectory() const
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951781"></a>

## ILauncherProfile::GetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 826 · prototype

```
FString ILauncherProfile::GetHttpChunkDataReleaseName() const
```

Явное объявление · строки 826–826

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951782"></a>

## ILauncherProfile::SupportsEngineMaps

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 833 · prototype

```
bool ILauncherProfile::SupportsEngineMaps() const
```

Явное объявление · строки 833–833

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951783"></a>

## ILauncherProfile::SetEditorExe

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 840 · prototype

```
void ILauncherProfile::SetEditorExe(const FString & EditorExe)
```

Явное объявление · строки 840–840

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951784"></a>

## ILauncherProfile::GetEditorExe

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 847 · prototype

```
FString ILauncherProfile::GetEditorExe() const
```

Явное объявление · строки 847–847

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951785"></a>

## ILauncherProfile::AddCookedCulture

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 859 · prototype

```
void ILauncherProfile::AddCookedCulture(const FString & CultureName)
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951786"></a>

## ILauncherProfile::AddCookedMap

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 869 · prototype

```
void ILauncherProfile::AddCookedMap(const FString & MapName)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951787"></a>

## ILauncherProfile::AddCookedPlatform

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 879 · prototype

```
void ILauncherProfile::AddCookedPlatform(const FString & PlatformName)
```

Явное объявление · строки 879–879

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951788"></a>

## ILauncherProfile::SetDefaultDeployPlatform

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 889 · prototype

```
void ILauncherProfile::SetDefaultDeployPlatform(const FName PlatformName)
```

Явное объявление · строки 889–889

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951789"></a>

## ILauncherProfile::ClearCookedCultures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 897 · prototype

```
void ILauncherProfile::ClearCookedCultures()
```

Явное объявление · строки 897–897

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951790"></a>

## ILauncherProfile::ClearCookedMaps

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 905 · prototype

```
void ILauncherProfile::ClearCookedMaps()
```

Явное объявление · строки 905–905

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951791"></a>

## ILauncherProfile::ClearCookedPlatforms

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 913 · prototype

```
void ILauncherProfile::ClearCookedPlatforms()
```

Явное объявление · строки 913–913

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951792"></a>

## ILauncherProfile::CreateLaunchRole

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 922 · prototype

```
ILauncherProfileLaunchRolePtr ILauncherProfile::CreateLaunchRole()
```

Явное объявление · строки 922–922

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951793"></a>

## ILauncherProfile::RemoveCookedCulture

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 931 · prototype

```
void ILauncherProfile::RemoveCookedCulture(const FString & CultureName)
```

Явное объявление · строки 931–931

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951794"></a>

## ILauncherProfile::RemoveCookedMap

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 940 · prototype

```
void ILauncherProfile::RemoveCookedMap(const FString & MapName)
```

Явное объявление · строки 940–940

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951795"></a>

## ILauncherProfile::RemoveCookedPlatform

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 949 · prototype

```
void ILauncherProfile::RemoveCookedPlatform(const FString & PlatformName)
```

Явное объявление · строки 949–949

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951796"></a>

## ILauncherProfile::RemoveLaunchRole

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 958 · prototype

```
void ILauncherProfile::RemoveLaunchRole(const ILauncherProfileLaunchRoleRef & Role)
```

Явное объявление · строки 958–958

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951797"></a>

## ILauncherProfile::SetBuildMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 967 · prototype

```
void ILauncherProfile::SetBuildMode(ELauncherProfileBuildModes::Type Mode)
```

Явное объявление · строки 967–967

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951798"></a>

## ILauncherProfile::SetFastIterate

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 976 · prototype

```
void ILauncherProfile::SetFastIterate(bool Enable)
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951799"></a>

## ILauncherProfile::SetBuildUAT

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 984 · prototype

```
void ILauncherProfile::SetBuildUAT(bool Build)
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951800"></a>

## ILauncherProfile::SetBuildConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 993 · prototype

```
void ILauncherProfile::SetBuildConfiguration(EBuildConfiguration Configuration)
```

Явное объявление · строки 993–993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951801"></a>

## ILauncherProfile::SetBuildTargetSpecified

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1001 · prototype

```
void ILauncherProfile::SetBuildTargetSpecified(bool Specified)
```

Явное объявление · строки 1001–1001

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951802"></a>

## ILauncherProfile::FallbackBuildTargetUpdated

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1004 · prototype

```
void ILauncherProfile::FallbackBuildTargetUpdated()
```

Явное объявление · строки 1004–1004

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951803"></a>

## ILauncherProfile::SetBuildTarget

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1013 · prototype

```
void ILauncherProfile::SetBuildTarget(const FString & TargetName)
```

Явное объявление · строки 1013–1013

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951804"></a>

## ILauncherProfile::SetCookConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1022 · prototype

```
void ILauncherProfile::SetCookConfiguration(EBuildConfiguration Configuration)
```

Явное объявление · строки 1022–1022

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951805"></a>

## ILauncherProfile::SetCookMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1031 · prototype

```
void ILauncherProfile::SetCookMode(ELauncherProfileCookModes::Type Mode)
```

Явное объявление · строки 1031–1031

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951806"></a>

## ILauncherProfile::SetCookOptions

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1040 · prototype

```
void ILauncherProfile::SetCookOptions(const FString & Options)
```

Явное объявление · строки 1040–1040

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951807"></a>

## ILauncherProfile::SetDeployWithUnrealPak

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1049 · prototype

```
void ILauncherProfile::SetDeployWithUnrealPak(bool UseUnrealPak)
```

Явное объявление · строки 1049–1049

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951808"></a>

## ILauncherProfile::SetGenerateChunks

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1057 · prototype

```
void ILauncherProfile::SetGenerateChunks(bool bGenerateChunks)
```

Явное объявление · строки 1057–1057

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951809"></a>

## ILauncherProfile::SetGenerateHttpChunkData

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1064 · prototype

```
void ILauncherProfile::SetGenerateHttpChunkData(bool bGenerateHttpChunkData)
```

Явное объявление · строки 1064–1064

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951810"></a>

## ILauncherProfile::SetHttpChunkDataDirectory

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1071 · prototype

```
void ILauncherProfile::SetHttpChunkDataDirectory(const FString & InHttpChunkDataDirectory)
```

Явное объявление · строки 1071–1071

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951811"></a>

## ILauncherProfile::SetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1078 · prototype

```
void ILauncherProfile::SetHttpChunkDataReleaseName(const FString & InHttpChunkDataReleaseName)
```

Явное объявление · строки 1078–1078

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951812"></a>

## ILauncherProfile::SetDeployedDeviceGroup

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1087 · prototype

```
void ILauncherProfile::SetDeployedDeviceGroup(const ILauncherDeviceGroupPtr & DeviceGroup)
```

Явное объявление · строки 1087–1087

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951813"></a>

## ILauncherProfile::SetDeploymentMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1096 · prototype

```
void ILauncherProfile::SetDeploymentMode(ELauncherProfileDeploymentModes::Type Mode)
```

Явное объявление · строки 1096–1096

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951814"></a>

## ILauncherProfile::IsCreatingReleaseVersion

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1102 · prototype

```
bool ILauncherProfile::IsCreatingReleaseVersion() const
```

Явное объявление · строки 1102–1102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951815"></a>

## ILauncherProfile::SetCreateReleaseVersion

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1105 · prototype

```
void ILauncherProfile::SetCreateReleaseVersion(bool InCreateReleaseVersion)
```

Явное объявление · строки 1105–1105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951816"></a>

## ILauncherProfile::GetCreateReleaseVersionName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1108 · prototype

```
FString ILauncherProfile::GetCreateReleaseVersionName() const
```

Явное объявление · строки 1108–1108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951817"></a>

## ILauncherProfile::SetCreateReleaseVersionName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1111 · prototype

```
void ILauncherProfile::SetCreateReleaseVersionName(const FString & InCreateReleaseVersionName)
```

Явное объявление · строки 1111–1111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951818"></a>

## ILauncherProfile::GetBasedOnReleaseVersionName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1114 · prototype

```
FString ILauncherProfile::GetBasedOnReleaseVersionName() const
```

Явное объявление · строки 1114–1114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951819"></a>

## ILauncherProfile::SetBasedOnReleaseVersionName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1117 · prototype

```
void ILauncherProfile::SetBasedOnReleaseVersionName(const FString & InBasedOnReleaseVersion)
```

Явное объявление · строки 1117–1117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951820"></a>

## ILauncherProfile::GetOriginalReleaseVersionName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1120 · prototype

```
FString ILauncherProfile::GetOriginalReleaseVersionName() const
```

Явное объявление · строки 1120–1120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951821"></a>

## ILauncherProfile::SetOriginalReleaseVersionName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1123 · prototype

```
void ILauncherProfile::SetOriginalReleaseVersionName(const FString & InOriginalReleaseVersion)
```

Явное объявление · строки 1123–1123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951822"></a>

## ILauncherProfile::GetReferenceContainerGlobalFileName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1130 · prototype

```
FString ILauncherProfile::GetReferenceContainerGlobalFileName() const
```

Явное объявление · строки 1130–1130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951823"></a>

## ILauncherProfile::SetReferenceContainerGlobalFileName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1132 · prototype

```
void ILauncherProfile::SetReferenceContainerGlobalFileName(const FString & InReferenceContainerGlobalFileName)
```

Явное объявление · строки 1132–1132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951824"></a>

## ILauncherProfile::GetReferenceContainerCryptoKeysFileName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1134 · prototype

```
FString ILauncherProfile::GetReferenceContainerCryptoKeysFileName() const
```

Явное объявление · строки 1134–1134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951825"></a>

## ILauncherProfile::SetReferenceContainerCryptoKeysFileName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1136 · prototype

```
void ILauncherProfile::SetReferenceContainerCryptoKeysFileName(const FString & InReferenceContainerCryptoKeysFileName)
```

Явное объявление · строки 1136–1136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951826"></a>

## ILauncherProfile::SetGeneratePatch

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1145 · prototype

```
void ILauncherProfile::SetGeneratePatch(bool InShouldGeneratePatch)
```

Явное объявление · строки 1145–1145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951827"></a>

## ILauncherProfile::SetAddPatchLevel

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1147 · prototype

```
void ILauncherProfile::SetAddPatchLevel(bool InAddPatchLevel)
```

Явное объявление · строки 1147–1147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951828"></a>

## ILauncherProfile::SetStageBaseReleasePaks

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1149 · prototype

```
void ILauncherProfile::SetStageBaseReleasePaks(bool InStageBaseReleasePaks)
```

Явное объявление · строки 1149–1149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951829"></a>

## ILauncherProfile::IsCreatingDLC

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1152 · prototype

```
bool ILauncherProfile::IsCreatingDLC() const
```

Явное объявление · строки 1152–1152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951830"></a>

## ILauncherProfile::SetCreateDLC

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1154 · prototype

```
void ILauncherProfile::SetCreateDLC(bool InBuildDLC)
```

Явное объявление · строки 1154–1154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951831"></a>

## ILauncherProfile::GetDLCName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1157 · prototype

```
FString ILauncherProfile::GetDLCName() const
```

Явное объявление · строки 1157–1157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951832"></a>

## ILauncherProfile::SetDLCName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1159 · prototype

```
void ILauncherProfile::SetDLCName(const FString & InDLCName)
```

Явное объявление · строки 1159–1159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951833"></a>

## ILauncherProfile::IsDLCIncludingEngineContent

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1162 · prototype

```
bool ILauncherProfile::IsDLCIncludingEngineContent() const
```

Явное объявление · строки 1162–1162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951834"></a>

## ILauncherProfile::SetDLCIncludeEngineContent

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1164 · prototype

```
void ILauncherProfile::SetDLCIncludeEngineContent(bool InDLCIncludeEngineContent)
```

Явное объявление · строки 1164–1164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951835"></a>

## ILauncherProfile::SetForceClose

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1174 · prototype

```
void ILauncherProfile::SetForceClose(bool Close)
```

Явное объявление · строки 1174–1174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951836"></a>

## ILauncherProfile::SetHideFileServerWindow

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1183 · prototype

```
void ILauncherProfile::SetHideFileServerWindow(bool Hide)
```

Явное объявление · строки 1183–1183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951837"></a>

## ILauncherProfile::SetIncrementalCooking

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1192 · prototype

```
void ILauncherProfile::SetIncrementalCooking(bool Incremental)
```

Явное объявление · строки 1192–1192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951838"></a>

## ILauncherProfile::SetIncrementalCookMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1201 · prototype

```
void ILauncherProfile::SetIncrementalCookMode(ELauncherProfileIncrementalCookMode::Type Mode)
```

Явное объявление · строки 1201–1201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951839"></a>

## ILauncherProfile::SetIterateSharedCookedBuild

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1204 · prototype

```
void ILauncherProfile::SetIterateSharedCookedBuild(bool IterateSharedCookedBuild)
```

Явное объявление · строки 1204–1204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951840"></a>

## ILauncherProfile::SetCompressed

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1213 · prototype

```
void ILauncherProfile::SetCompressed(bool Enable)
```

Явное объявление · строки 1213–1213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951841"></a>

## ILauncherProfile::SetEncryptingIniFiles

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1223 · prototype

```
void ILauncherProfile::SetEncryptingIniFiles(bool Enabled)
```

Явное объявление · строки 1223–1223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951842"></a>

## ILauncherProfile::SetForDistribution

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1232 · prototype

```
void ILauncherProfile::SetForDistribution(bool Enabled)
```

Явное объявление · строки 1232–1232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951843"></a>

## ILauncherProfile::SetIncrementalDeploying

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1242 · prototype

```
void ILauncherProfile::SetIncrementalDeploying(bool Incremental)
```

Явное объявление · строки 1242–1242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951844"></a>

## ILauncherProfile::SetLaunchMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1251 · prototype

```
void ILauncherProfile::SetLaunchMode(ELauncherProfileLaunchModes::Type Mode)
```

Явное объявление · строки 1251–1251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951845"></a>

## ILauncherProfile::SetPackagingMode

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1260 · prototype

```
void ILauncherProfile::SetPackagingMode(ELauncherProfilePackagingModes::Type Mode)
```

Явное объявление · строки 1260–1260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951846"></a>

## ILauncherProfile::SetPackageDirectory

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1269 · prototype

```
void ILauncherProfile::SetPackageDirectory(const FString & Dir)
```

Явное объявление · строки 1269–1269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951847"></a>

## ILauncherProfile::SetArchive

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1277 · prototype

```
void ILauncherProfile::SetArchive(bool bArchive)
```

Явное объявление · строки 1277–1277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951848"></a>

## ILauncherProfile::SetArchiveDirectory

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1286 · prototype

```
void ILauncherProfile::SetArchiveDirectory(const FString & Dir)
```

Явное объявление · строки 1286–1286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951849"></a>

## ILauncherProfile::SetProjectSpecified

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1293 · prototype

```
void ILauncherProfile::SetProjectSpecified(bool Specified)
```

Явное объявление · строки 1293–1293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951850"></a>

## ILauncherProfile::FallbackProjectUpdated

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1296 · prototype

```
void ILauncherProfile::FallbackProjectUpdated()
```

Явное объявление · строки 1296–1296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951851"></a>

## ILauncherProfile::SetProjectPath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1304 · prototype

```
void ILauncherProfile::SetProjectPath(const FString & Path)
```

Явное объявление · строки 1304–1304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951852"></a>

## ILauncherProfile::SetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1314 · prototype

```
void ILauncherProfile::SetAdditionalCommandLineParameters(const FString & Params)
```

Явное объявление · строки 1314–1314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951853"></a>

## ILauncherProfile::SetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1324 · prototype

```
void ILauncherProfile::SetAdditionalTargetCommandLineParameters(const FString & Params,EBuildTargetType BuildTargetType)
```

Явное объявление · строки 1324–1324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951854"></a>

## ILauncherProfile::SetStreamingFileServer

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1334 · prototype

```
void ILauncherProfile::SetStreamingFileServer(bool Streaming)
```

Явное объявление · строки 1334–1334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951855"></a>

## ILauncherProfile::SetIncludePrerequisites

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1343 · prototype

```
void ILauncherProfile::SetIncludePrerequisites(bool InValue)
```

Явное объявление · строки 1343–1343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951856"></a>

## ILauncherProfile::SetTimeout

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1352 · prototype

```
void ILauncherProfile::SetTimeout(uint32 InTime)
```

Явное объявление · строки 1352–1352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951857"></a>

## ILauncherProfile::SetUnversionedCooking

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1361 · prototype

```
void ILauncherProfile::SetUnversionedCooking(bool Unversioned)
```

Явное объявление · строки 1361–1361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951858"></a>

## ILauncherProfile::OnProjectChanged

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1368 · prototype

```
FOnProfileProjectChanged & ILauncherProfile::OnProjectChanged()
```

Явное объявление · строки 1368–1368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951859"></a>

## ILauncherProfile::OnBuildTargetOptionsChanged

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1376 · prototype

```
FOnProfileBuildTargetOptionsChanged & ILauncherProfile::OnBuildTargetOptionsChanged()
```

Явное объявление · строки 1376–1376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951860"></a>

## ILauncherProfile::OnCustomValidation

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1383 · prototype

```
FOnProfileCustomValidation & ILauncherProfile::OnCustomValidation()
```

Явное объявление · строки 1383–1383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951861"></a>

## ILauncherProfile::OnCustomUATCommandValidation

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1390 · prototype

```
FOnProfileCustomUATCommandValidation & ILauncherProfile::OnCustomUATCommandValidation()
```

Явное объявление · строки 1390–1390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951862"></a>

## ILauncherProfile::SetUseIoStore

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1397 · prototype

```
void ILauncherProfile::SetUseIoStore(bool bUseIoStore)
```

Явное объявление · строки 1397–1397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951863"></a>

## ILauncherProfile::IsUsingIoStore

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1405 · prototype

```
bool ILauncherProfile::IsUsingIoStore() const
```

Явное объявление · строки 1405–1405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951864"></a>

## ILauncherProfile::SetUseZenStore

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1412 · prototype

```
void ILauncherProfile::SetUseZenStore(bool bUseZenStore)
```

Явное объявление · строки 1412–1412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951865"></a>

## ILauncherProfile::IsUsingZenStore

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1420 · prototype

```
bool ILauncherProfile::IsUsingZenStore() const
```

Явное объявление · строки 1420–1420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951866"></a>

## ILauncherProfile::GetZenSnapshot

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1427 · prototype

```
int32 ILauncherProfile::GetZenSnapshot()
```

Явное объявление · строки 1427–1427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951867"></a>

## ILauncherProfile::SetImportingZenSnapshot

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1435 · prototype

```
void ILauncherProfile::SetImportingZenSnapshot(bool Import)
```

Явное объявление · строки 1435–1435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951868"></a>

## ILauncherProfile::IsImportingZenSnapshot

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1443 · prototype

```
bool ILauncherProfile::IsImportingZenSnapshot() const
```

Явное объявление · строки 1443–1443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951869"></a>

## ILauncherProfile::SetUseZenPakStreaming

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1451 · prototype

```
void ILauncherProfile::SetUseZenPakStreaming(bool UseZenPakStreaming)
```

Явное объявление · строки 1451–1451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951870"></a>

## ILauncherProfile::IsUsingZenPakStreaming

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1459 · prototype

```
bool ILauncherProfile::IsUsingZenPakStreaming() const
```

Явное объявление · строки 1459–1459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951871"></a>

## ILauncherProfile::SetZenPakStreamingPath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1468 · prototype

```
void ILauncherProfile::SetZenPakStreamingPath(const FString & Path)
```

Явное объявление · строки 1468–1468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951872"></a>

## ILauncherProfile::GetZenPakStreamingPath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1476 · prototype

```
FString ILauncherProfile::GetZenPakStreamingPath() const
```

Явное объявление · строки 1476–1476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951873"></a>

## ILauncherProfile::SetMakeBinaryConfig

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1483 · prototype

```
void ILauncherProfile::SetMakeBinaryConfig(bool bMakeBinaryConfig)
```

Явное объявление · строки 1483–1483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951874"></a>

## ILauncherProfile::MakeBinaryConfig

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1490 · prototype

```
bool ILauncherProfile::MakeBinaryConfig() const
```

Явное объявление · строки 1490–1490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951875"></a>

## ILauncherProfile::SetShouldUpdateDeviceFlash

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1495 · prototype

```
void ILauncherProfile::SetShouldUpdateDeviceFlash(bool bInShouldUpdateFlash)
```

Явное объявление · строки 1495–1495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951876"></a>

## ILauncherProfile::ShouldUpdateDeviceFlash

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1500 · prototype

```
bool ILauncherProfile::ShouldUpdateDeviceFlash() const
```

Явное объявление · строки 1500–1500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951877"></a>

## ILauncherProfile::SetDeviceIsASimulator

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1506 · prototype

```
void ILauncherProfile::SetDeviceIsASimulator(bool bInIsDeviceASimualtor)
```

Явное объявление · строки 1506–1506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951878"></a>

## ILauncherProfile::IsDeviceASimulator

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1512 · prototype

```
bool ILauncherProfile::IsDeviceASimulator() const
```

Явное объявление · строки 1512–1512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951879"></a>

## ILauncherProfile::SetClientArchitectures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1518 · prototype

```
void ILauncherProfile::SetClientArchitectures(const TArray<FString> & InArchitectures)
```

Явное объявление · строки 1518–1518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951880"></a>

## ILauncherProfile::GetClientArchitectures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1524 · prototype

```
const TArray<FString> & ILauncherProfile::GetClientArchitectures() const
```

Явное объявление · строки 1524–1524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951881"></a>

## ILauncherProfile::SetServerArchitectures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1530 · prototype

```
void ILauncherProfile::SetServerArchitectures(const TArray<FString> & InArchitectures)
```

Явное объявление · строки 1530–1530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951882"></a>

## ILauncherProfile::GetServerArchitectures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1536 · prototype

```
const TArray<FString> & ILauncherProfile::GetServerArchitectures() const
```

Явное объявление · строки 1536–1536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951883"></a>

## ILauncherProfile::SetEditorArchitectures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1542 · prototype

```
void ILauncherProfile::SetEditorArchitectures(const TArray<FString> & InArchitectures)
```

Явное объявление · строки 1542–1542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951884"></a>

## ILauncherProfile::GetEditorArchitectures

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1548 · prototype

```
const TArray<FString> & ILauncherProfile::GetEditorArchitectures() const
```

Явное объявление · строки 1548–1548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951885"></a>

## ILauncherProfile::GetUATCommands

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1558 · prototype

```
const TArray<ILauncherProfileUATCommandRef> & ILauncherProfile::GetUATCommands() const
```

Явное объявление · строки 1558–1558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951886"></a>

## ILauncherProfile::GetUATCommand

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1563 · prototype

```
ILauncherProfileUATCommandPtr ILauncherProfile::GetUATCommand(const TCHAR * InternalName) const
```

Явное объявление · строки 1563–1563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951887"></a>

## ILauncherProfile::FindOrAddUATCommand

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1569 · prototype

```
ILauncherProfileUATCommandRef ILauncherProfile::FindOrAddUATCommand(const TCHAR * InternalName,const TCHAR * UserTypeName=nullptr)
```

Явное объявление · строки 1569–1569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951888"></a>

## ILauncherProfile::RemoveUATCommand

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1574 · prototype

```
void ILauncherProfile::RemoveUATCommand(const TCHAR * InternalName)
```

Явное объявление · строки 1574–1574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951889"></a>

## ILauncherProfile::OnUATCommandAdded

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1580 · prototype

```
FOnLauncherProfileUATCommandChanged & ILauncherProfile::OnUATCommandAdded()
```

Явное объявление · строки 1580–1580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951890"></a>

## ILauncherProfile::OnUATCommandRemoved

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1585 · prototype

```
FOnLauncherProfileUATCommandChanged & ILauncherProfile::OnUATCommandRemoved()
```

Явное объявление · строки 1585–1585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951891"></a>

## ILauncherProfile::GetBuildCookRunCommands

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1596 · prototype

```
const TArray<ILauncherProfileBuildCookRunRef> ILauncherProfile::GetBuildCookRunCommands() const
```

Явное объявление · строки 1596–1596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951892"></a>

## ILauncherProfile::GetBuildCookRunCommand

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1601 · prototype

```
ILauncherProfileBuildCookRunPtr ILauncherProfile::GetBuildCookRunCommand(const TCHAR * InternalName) const
```

Явное объявление · строки 1601–1601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951893"></a>

## ILauncherProfile::FindOrAddBuildCookRunCommand

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1607 · prototype

```
ILauncherProfileBuildCookRunRef ILauncherProfile::FindOrAddBuildCookRunCommand(const TCHAR * InternalName,const TCHAR * UserTypeName=nullptr)
```

Явное объявление · строки 1607–1607

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951894"></a>

## ILauncherProfile::GetAutomatedTests

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1615 · prototype

```
const TArray<ILauncherProfileAutomatedTestRef> ILauncherProfile::GetAutomatedTests() const
```

Явное объявление · строки 1615–1615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951895"></a>

## ILauncherProfile::GetAutomatedTest

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1620 · prototype

```
ILauncherProfileAutomatedTestPtr ILauncherProfile::GetAutomatedTest(const TCHAR * InternalName) const
```

Явное объявление · строки 1620–1620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951896"></a>

## ILauncherProfile::FindOrAddAutomatedTest

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1626 · prototype

```
ILauncherProfileAutomatedTestRef ILauncherProfile::FindOrAddAutomatedTest(const TCHAR * InternalName,const TCHAR * UserTypeName=nullptr)
```

Явное объявление · строки 1626–1626

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951897"></a>

## ILauncherProfile::RemoveAutomatedTest

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1631 · prototype

```
void ILauncherProfile::RemoveAutomatedTest(const TCHAR * InternalName)
```

Явное объявление · строки 1631–1631

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951898"></a>

## ILauncherProfile::SetAutomatedTestBuildPath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1637 · prototype

```
void ILauncherProfile::SetAutomatedTestBuildPath(const FString & AutomatedTestBuildPath)
```

Явное объявление · строки 1637–1637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951899"></a>

## ILauncherProfile::GetAutomatedTestBuildPath

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1642 · prototype

```
const FString & ILauncherProfile::GetAutomatedTestBuildPath() const
```

Явное объявление · строки 1642–1642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951900"></a>

## ILauncherProfile::SetIsUsingAutomatedTestBuild

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1647 · prototype

```
void ILauncherProfile::SetIsUsingAutomatedTestBuild(bool bWantAutomatedTestBuild)
```

Явное объявление · строки 1647–1647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951901"></a>

## ILauncherProfile::IsUsingAutomatedTestBuild

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1652 · prototype

```
bool ILauncherProfile::IsUsingAutomatedTestBuild() const
```

Явное объявление · строки 1652–1652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951902"></a>

## ILauncherProfile::GetBuildTargets

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1662 · prototype

```
TArray<FString> ILauncherProfile::GetBuildTargets() const
```

Явное объявление · строки 1662–1662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951903"></a>

## ILauncherProfile::AddBuildTarget

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1669 · prototype

```
void ILauncherProfile::AddBuildTarget(const FString & InBuildTarget)
```

Явное объявление · строки 1669–1669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951904"></a>

## ILauncherProfile::RemoveBuildTarget

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1676 · prototype

```
void ILauncherProfile::RemoveBuildTarget(const FString & InBuildTarget)
```

Явное объявление · строки 1676–1676

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951905"></a>

## ILauncherProfile::ClearBuildTargets

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1683 · prototype

```
void ILauncherProfile::ClearBuildTargets()
```

Явное объявление · строки 1683–1683

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951906"></a>

## ILauncherProfile::GetExplicitBuildTargetNames

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1692 · prototype

```
TArray<FString> ILauncherProfile::GetExplicitBuildTargetNames() const
```

Явное объявление · строки 1692–1692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951907"></a>

## ILauncherProfile::RequiresExplicitBuildTargetName

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1698 · prototype

```
bool ILauncherProfile::RequiresExplicitBuildTargetName() const
```

Явное объявление · строки 1698–1698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951908"></a>

## ILauncherProfile::GetCustomStringProperties

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1703 · prototype

```
TMap<FString,FString> & ILauncherProfile::GetCustomStringProperties()
```

Явное объявление · строки 1703–1703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951909"></a>

## ILauncherProfile::GetCustomBoolProperties

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1708 · prototype

```
TMap<FString,bool> & ILauncherProfile::GetCustomBoolProperties()
```

Явное объявление · строки 1708–1708

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951910"></a>

## ILauncherProfile::SupportsLegacyProjectLauncher

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1713 · prototype

```
bool ILauncherProfile::SupportsLegacyProjectLauncher() const
```

Явное объявление · строки 1713–1713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951911"></a>

## ILauncherProfile::GetFirstBuildCookRun

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1716 · prototype

```
ILauncherProfileBuildCookRunPtr ILauncherProfile::GetFirstBuildCookRun() const
```

Явное объявление · строки 1716–1716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951912"></a>

## ILauncherProfile::~ILauncherProfile

Source/Developer/LauncherServices/Public/ILauncherProfile.h, строка 1719 · prototype

```
ILauncherProfile::~ILauncherProfile()
```

Явное объявление · строки 1719–1719

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-951913"></a>

## ILauncherProfileAutomatedTest::SetTests

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 18 · prototype

```
void ILauncherProfileAutomatedTest::SetTests(const TCHAR * Tests)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951914"></a>

## ILauncherProfileAutomatedTest::GetTests

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 19 · prototype

```
const FString & ILauncherProfileAutomatedTest::GetTests() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951915"></a>

## ILauncherProfileAutomatedTest::Load

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 21 · prototype

```
bool ILauncherProfileAutomatedTest::Load(const FJsonObject & Object)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951916"></a>

## ILauncherProfileAutomatedTest::Save

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 22 · prototype

```
void ILauncherProfileAutomatedTest::Save(TJsonWriter<> & Writer)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951917"></a>

## ILauncherProfileAutomatedTest::Serialize

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 25 · prototype

```
void ILauncherProfileAutomatedTest::Serialize(FArchive & Archive)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951918"></a>

## ILauncherProfileAutomatedTest::SetPriority

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 28 · function

```
void ILauncherProfileAutomatedTest::SetPriority(int32 Priority)
```

Передаёт управление SetOrder с аргументами INT32_MAX-Priority. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает SetOrder(INT32_MAX-Priority)
```

<a id="sym-951919"></a>

## ILauncherProfileAutomatedTest::~ILauncherProfileAutomatedTest

Source/Developer/LauncherServices/Public/ILauncherProfileAutomatedTest.h, строка 30 · prototype

```
ILauncherProfileAutomatedTest::~ILauncherProfileAutomatedTest()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-951920"></a>

## LexToStringLocalized

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 269 · prototype

```
FString LexToStringLocalized(ELauncherProfileValidationErrors::Type Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-951921"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 281 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnProfileCustomValidation)
```

Явное объявление · строки 281–281

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProfileCustomValidation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-951922"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 284 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnProfileCustomUATCommandValidation,ILauncherProfileUATCommandRef)
```

Явное объявление · строки 284–284

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProfileCustomUATCommandValidation,ILauncherProfileUATCommandRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-951923"></a>

## ILauncherProfileBuildCookRun::IsDeployablePlatform

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 303 · prototype

```
bool ILauncherProfileBuildCookRun::IsDeployablePlatform(const FString & PlatformName)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951924"></a>

## ILauncherProfileBuildCookRun::Load

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 308 · prototype

```
bool ILauncherProfileBuildCookRun::Load(const FJsonObject & Object)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951925"></a>

## ILauncherProfileBuildCookRun::Save

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 313 · prototype

```
void ILauncherProfileBuildCookRun::Save(TJsonWriter<> & Writer)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951926"></a>

## ILauncherProfileBuildCookRun::SetDefaults

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 316 · prototype

```
void ILauncherProfileBuildCookRun::SetDefaults()
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951927"></a>

## ILauncherProfileBuildCookRun::GetDeployedDeviceGroupId

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 327 · prototype

```
const FGuid & ILauncherProfileBuildCookRun::GetDeployedDeviceGroupId() const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951928"></a>

## ILauncherProfileBuildCookRun::GetBuildConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 337 · prototype

```
EBuildConfiguration ILauncherProfileBuildCookRun::GetBuildConfiguration() const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951929"></a>

## ILauncherProfileBuildCookRun::HasBuildTargetSpecified

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 344 · prototype

```
bool ILauncherProfileBuildCookRun::HasBuildTargetSpecified() const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951930"></a>

## ILauncherProfileBuildCookRun::GetCookConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 352 · prototype

```
EBuildConfiguration ILauncherProfileBuildCookRun::GetCookConfiguration() const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951931"></a>

## ILauncherProfileBuildCookRun::GetCookMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 359 · prototype

```
ELauncherProfileCookModes::Type ILauncherProfileBuildCookRun::GetCookMode() const
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951932"></a>

## ILauncherProfileBuildCookRun::GetCookOptions

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 366 · prototype

```
const FString & ILauncherProfileBuildCookRun::GetCookOptions() const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951933"></a>

## ILauncherProfileBuildCookRun::GetSkipCookingEditorContent

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 369 · prototype

```
const bool ILauncherProfileBuildCookRun::GetSkipCookingEditorContent() const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951934"></a>

## ILauncherProfileBuildCookRun::SetSkipCookingEditorContent

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 377 · prototype

```
void ILauncherProfileBuildCookRun::SetSkipCookingEditorContent(const bool InSkipCookingEditorContent)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951935"></a>

## ILauncherProfileBuildCookRun::GetCookedCultures

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 386 · prototype

```
const TArray<FString> & ILauncherProfileBuildCookRun::GetCookedCultures() const
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951936"></a>

## ILauncherProfileBuildCookRun::GetCookedMaps

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 395 · prototype

```
const TArray<FString> & ILauncherProfileBuildCookRun::GetCookedMaps() const
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951937"></a>

## ILauncherProfileBuildCookRun::GetCookedPlatforms

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 404 · prototype

```
const TArray<FString> & ILauncherProfileBuildCookRun::GetCookedPlatforms() const
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951938"></a>

## ILauncherProfileBuildCookRun::GetDefaultLaunchRole

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 411 · prototype

```
const ILauncherProfileLaunchRoleRef & ILauncherProfileBuildCookRun::GetDefaultLaunchRole() const
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951939"></a>

## ILauncherProfileBuildCookRun::GetDeployedDeviceGroup

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 420 · prototype

```
ILauncherDeviceGroupPtr ILauncherProfileBuildCookRun::GetDeployedDeviceGroup(bool bRefreshDevices=true)
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951940"></a>

## ILauncherProfileBuildCookRun::GetDefaultDeployPlatform

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 426 · prototype

```
const FName ILauncherProfileBuildCookRun::GetDefaultDeployPlatform() const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951941"></a>

## ILauncherProfileBuildCookRun::GetDeploymentMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 434 · prototype

```
ELauncherProfileDeploymentModes::Type ILauncherProfileBuildCookRun::GetDeploymentMode() const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951942"></a>

## ILauncherProfileBuildCookRun::GetForceClose

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 442 · prototype

```
bool ILauncherProfileBuildCookRun::GetForceClose() const
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951943"></a>

## ILauncherProfileBuildCookRun::GetLaunchMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 450 · prototype

```
ELauncherProfileLaunchModes::Type ILauncherProfileBuildCookRun::GetLaunchMode() const
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951944"></a>

## ILauncherProfileBuildCookRun::GetLaunchRoles

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 458 · prototype

```
const TArray<ILauncherProfileLaunchRolePtr> & ILauncherProfileBuildCookRun::GetLaunchRoles() const
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951945"></a>

## ILauncherProfileBuildCookRun::GetLaunchRolesFor

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 466 · prototype

```
const int32 ILauncherProfileBuildCookRun::GetLaunchRolesFor(const FString & DeviceId,TArray<ILauncherProfileLaunchRolePtr> & OutRoles)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951946"></a>

## ILauncherProfileBuildCookRun::GetPackagingMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 474 · prototype

```
ELauncherProfilePackagingModes::Type ILauncherProfileBuildCookRun::GetPackagingMode() const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951947"></a>

## ILauncherProfileBuildCookRun::GetPackageDirectory

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 482 · prototype

```
FString ILauncherProfileBuildCookRun::GetPackageDirectory() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951948"></a>

## ILauncherProfileBuildCookRun::IsArchiving

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 489 · prototype

```
bool ILauncherProfileBuildCookRun::IsArchiving() const
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951949"></a>

## ILauncherProfileBuildCookRun::GetArchiveDirectory

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 497 · prototype

```
FString ILauncherProfileBuildCookRun::GetArchiveDirectory() const
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951950"></a>

## ILauncherProfileBuildCookRun::GetAdditionalCommandLineParameters

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 506 · prototype

```
FString ILauncherProfileBuildCookRun::GetAdditionalCommandLineParameters() const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951951"></a>

## ILauncherProfileBuildCookRun::GetAdditionalTargetCommandLineParameters

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 515 · prototype

```
FString ILauncherProfileBuildCookRun::GetAdditionalTargetCommandLineParameters(EBuildTargetType BuildTargetType) const
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951952"></a>

## ILauncherProfileBuildCookRun::GetTimeout

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 523 · prototype

```
uint32 ILauncherProfileBuildCookRun::GetTimeout() const
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951953"></a>

## ILauncherProfileBuildCookRun::IsGeneratingPatch

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 529 · prototype

```
bool ILauncherProfileBuildCookRun::IsGeneratingPatch() const
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951954"></a>

## ILauncherProfileBuildCookRun::ShouldAddPatchLevel

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 534 · prototype

```
bool ILauncherProfileBuildCookRun::ShouldAddPatchLevel() const
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951955"></a>

## ILauncherProfileBuildCookRun::GetBuildMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 542 · prototype

```
ELauncherProfileBuildModes::Type ILauncherProfileBuildCookRun::GetBuildMode() const
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951956"></a>

## ILauncherProfileBuildCookRun::ShouldBuild

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 550 · prototype

```
bool ILauncherProfileBuildCookRun::ShouldBuild()
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951957"></a>

## ILauncherProfileBuildCookRun::IsFastIterate

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 558 · prototype

```
bool ILauncherProfileBuildCookRun::IsFastIterate() const
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951958"></a>

## ILauncherProfileBuildCookRun::IsCookingIncrementally

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 566 · prototype

```
bool ILauncherProfileBuildCookRun::IsCookingIncrementally() const
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951959"></a>

## ILauncherProfileBuildCookRun::IsIterateSharedCookedBuild

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 568 · prototype

```
bool ILauncherProfileBuildCookRun::IsIterateSharedCookedBuild() const
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951960"></a>

## ILauncherProfileBuildCookRun::IsCompressed

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 576 · prototype

```
bool ILauncherProfileBuildCookRun::IsCompressed() const
```

Явное объявление · строки 576–576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951961"></a>

## ILauncherProfileBuildCookRun::IsEncryptingIniFiles

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 583 · prototype

```
bool ILauncherProfileBuildCookRun::IsEncryptingIniFiles() const
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951962"></a>

## ILauncherProfileBuildCookRun::IsForDistribution

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 590 · prototype

```
bool ILauncherProfileBuildCookRun::IsForDistribution() const
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951963"></a>

## ILauncherProfileBuildCookRun::IsCookingUnversioned

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 598 · prototype

```
bool ILauncherProfileBuildCookRun::IsCookingUnversioned() const
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951964"></a>

## ILauncherProfileBuildCookRun::IsDeployingIncrementally

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 606 · prototype

```
bool ILauncherProfileBuildCookRun::IsDeployingIncrementally() const
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951965"></a>

## ILauncherProfileBuildCookRun::IsFileServerHidden

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 614 · prototype

```
bool ILauncherProfileBuildCookRun::IsFileServerHidden() const
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951966"></a>

## ILauncherProfileBuildCookRun::IsFileServerStreaming

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 622 · prototype

```
bool ILauncherProfileBuildCookRun::IsFileServerStreaming() const
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951967"></a>

## ILauncherProfileBuildCookRun::IsPackingWithUnrealPak

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 630 · prototype

```
bool ILauncherProfileBuildCookRun::IsPackingWithUnrealPak() const
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951968"></a>

## ILauncherProfileBuildCookRun::IsIncludingPrerequisites

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 638 · prototype

```
bool ILauncherProfileBuildCookRun::IsIncludingPrerequisites() const
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951969"></a>

## ILauncherProfileBuildCookRun::IsGeneratingChunks

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 645 · prototype

```
bool ILauncherProfileBuildCookRun::IsGeneratingChunks() const
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951970"></a>

## ILauncherProfileBuildCookRun::IsGenerateHttpChunkData

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 652 · prototype

```
bool ILauncherProfileBuildCookRun::IsGenerateHttpChunkData() const
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951971"></a>

## ILauncherProfileBuildCookRun::GetHttpChunkDataDirectory

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 659 · prototype

```
FString ILauncherProfileBuildCookRun::GetHttpChunkDataDirectory() const
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951972"></a>

## ILauncherProfileBuildCookRun::GetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 666 · prototype

```
FString ILauncherProfileBuildCookRun::GetHttpChunkDataReleaseName() const
```

Явное объявление · строки 666–666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951973"></a>

## ILauncherProfileBuildCookRun::AddCookedCulture

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 677 · prototype

```
void ILauncherProfileBuildCookRun::AddCookedCulture(const FString & CultureName)
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951974"></a>

## ILauncherProfileBuildCookRun::AddCookedMap

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 686 · prototype

```
void ILauncherProfileBuildCookRun::AddCookedMap(const FString & MapName)
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951975"></a>

## ILauncherProfileBuildCookRun::AddCookedPlatform

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 695 · prototype

```
void ILauncherProfileBuildCookRun::AddCookedPlatform(const FString & PlatformName)
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951976"></a>

## ILauncherProfileBuildCookRun::SetDefaultDeployPlatform

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 704 · prototype

```
void ILauncherProfileBuildCookRun::SetDefaultDeployPlatform(const FName PlatformName)
```

Явное объявление · строки 704–704

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951977"></a>

## ILauncherProfileBuildCookRun::ClearCookedCultures

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 711 · prototype

```
void ILauncherProfileBuildCookRun::ClearCookedCultures()
```

Явное объявление · строки 711–711

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951978"></a>

## ILauncherProfileBuildCookRun::ClearCookedMaps

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 718 · prototype

```
void ILauncherProfileBuildCookRun::ClearCookedMaps()
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951979"></a>

## ILauncherProfileBuildCookRun::ClearCookedPlatforms

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 725 · prototype

```
void ILauncherProfileBuildCookRun::ClearCookedPlatforms()
```

Явное объявление · строки 725–725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951980"></a>

## ILauncherProfileBuildCookRun::CreateLaunchRole

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 733 · prototype

```
ILauncherProfileLaunchRolePtr ILauncherProfileBuildCookRun::CreateLaunchRole()
```

Явное объявление · строки 733–733

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951981"></a>

## ILauncherProfileBuildCookRun::RemoveCookedCulture

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 741 · prototype

```
void ILauncherProfileBuildCookRun::RemoveCookedCulture(const FString & CultureName)
```

Явное объявление · строки 741–741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951982"></a>

## ILauncherProfileBuildCookRun::RemoveCookedMap

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 749 · prototype

```
void ILauncherProfileBuildCookRun::RemoveCookedMap(const FString & MapName)
```

Явное объявление · строки 749–749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951983"></a>

## ILauncherProfileBuildCookRun::RemoveCookedPlatform

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 757 · prototype

```
void ILauncherProfileBuildCookRun::RemoveCookedPlatform(const FString & PlatformName)
```

Явное объявление · строки 757–757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951984"></a>

## ILauncherProfileBuildCookRun::RemoveLaunchRole

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 765 · prototype

```
void ILauncherProfileBuildCookRun::RemoveLaunchRole(const ILauncherProfileLaunchRoleRef & Role)
```

Явное объявление · строки 765–765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951985"></a>

## ILauncherProfileBuildCookRun::SetBuildMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 773 · prototype

```
void ILauncherProfileBuildCookRun::SetBuildMode(ELauncherProfileBuildModes::Type Mode)
```

Явное объявление · строки 773–773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951986"></a>

## ILauncherProfileBuildCookRun::SetFastIterate

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 781 · prototype

```
void ILauncherProfileBuildCookRun::SetFastIterate(bool Enable)
```

Явное объявление · строки 781–781

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951987"></a>

## ILauncherProfileBuildCookRun::SetBuildConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 789 · prototype

```
void ILauncherProfileBuildCookRun::SetBuildConfiguration(EBuildConfiguration Configuration)
```

Явное объявление · строки 789–789

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951988"></a>

## ILauncherProfileBuildCookRun::SetBuildTargetSpecified

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 796 · prototype

```
void ILauncherProfileBuildCookRun::SetBuildTargetSpecified(bool Specified)
```

Явное объявление · строки 796–796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951989"></a>

## ILauncherProfileBuildCookRun::SetCookConfiguration

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 804 · prototype

```
void ILauncherProfileBuildCookRun::SetCookConfiguration(EBuildConfiguration Configuration)
```

Явное объявление · строки 804–804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951990"></a>

## ILauncherProfileBuildCookRun::SetCookMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 812 · prototype

```
void ILauncherProfileBuildCookRun::SetCookMode(ELauncherProfileCookModes::Type Mode)
```

Явное объявление · строки 812–812

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951991"></a>

## ILauncherProfileBuildCookRun::SetCookOptions

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 820 · prototype

```
void ILauncherProfileBuildCookRun::SetCookOptions(const FString & Options)
```

Явное объявление · строки 820–820

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951992"></a>

## ILauncherProfileBuildCookRun::SetDeployWithUnrealPak

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 828 · prototype

```
void ILauncherProfileBuildCookRun::SetDeployWithUnrealPak(bool UseUnrealPak)
```

Явное объявление · строки 828–828

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951993"></a>

## ILauncherProfileBuildCookRun::SetGenerateChunks

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 835 · prototype

```
void ILauncherProfileBuildCookRun::SetGenerateChunks(bool bGenerateChunks)
```

Явное объявление · строки 835–835

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951994"></a>

## ILauncherProfileBuildCookRun::SetGenerateHttpChunkData

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 841 · prototype

```
void ILauncherProfileBuildCookRun::SetGenerateHttpChunkData(bool bGenerateHttpChunkData)
```

Явное объявление · строки 841–841

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951995"></a>

## ILauncherProfileBuildCookRun::SetHttpChunkDataDirectory

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 847 · prototype

```
void ILauncherProfileBuildCookRun::SetHttpChunkDataDirectory(const FString & InHttpChunkDataDirectory)
```

Явное объявление · строки 847–847

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951996"></a>

## ILauncherProfileBuildCookRun::SetHttpChunkDataReleaseName

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 853 · prototype

```
void ILauncherProfileBuildCookRun::SetHttpChunkDataReleaseName(const FString & InHttpChunkDataReleaseName)
```

Явное объявление · строки 853–853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951997"></a>

## ILauncherProfileBuildCookRun::SetDeployedDeviceGroup

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 861 · prototype

```
void ILauncherProfileBuildCookRun::SetDeployedDeviceGroup(const ILauncherDeviceGroupPtr & DeviceGroup)
```

Явное объявление · строки 861–861

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951998"></a>

## ILauncherProfileBuildCookRun::SetDeploymentMode

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 869 · prototype

```
void ILauncherProfileBuildCookRun::SetDeploymentMode(ELauncherProfileDeploymentModes::Type Mode)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-951999"></a>

## ILauncherProfileBuildCookRun::IsCreatingReleaseVersion

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 874 · prototype

```
bool ILauncherProfileBuildCookRun::IsCreatingReleaseVersion() const
```

Явное объявление · строки 874–874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-952000"></a>

## ILauncherProfileBuildCookRun::SetCreateReleaseVersion

Source/Developer/LauncherServices/Public/ILauncherProfileBuildCookRun.h, строка 876 · prototype

```
void ILauncherProfileBuildCookRun::SetCreateReleaseVersion(bool InCreateReleaseVersion)
```

Явное объявление · строки 876–876

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

