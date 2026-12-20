# Записи 1197001–1198000

[По модулям](README.md) · [Предыдущий том](symbols-1197.md) · [Следующий том](symbols-1199.md)

<a id="sym-1197001"></a>

## MacPlatformGetOSProductVersion

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 177 · function

```
void MacPlatformGetOSProductVersion(FString & OutOSVersion)
```

AST · строки 177–194

```
179 Объявляет — static FString OSVersion;
180 Если (OSVersion.IsEmpty())
182   Объявляет — SIZE_T OSProductVersionStringSize = 0;
183   Если (0 == (sysctlbyname("kern.osproductversion", NULL, &OSProductVersionStringSize, NULL, 0)))
185     Объявляет — ANSICHAR *OSProductVersionCString = new ANSICHAR[OSProductVersionStringSize];
186     Если (0 == (sysctlbyname("kern.osproductversion", OSProductVersionCString, &OSProductVersionStringSize, NULL, 0)))
188       Записывает в OSVersion значение ANSI_TO_TCHAR(OSProductVersionCString)
190     Операция — delete [] OSProductVersionCString
193 Записывает в OutOSVersion значение OSVersion
```

<a id="sym-1197002"></a>

## MacPlatformGetOSVersion

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 197 · function

```
void MacPlatformGetOSVersion(FString & OutOSBuild)
```

AST · строки 197–214

```
199 Объявляет — static FString OSBuild;
200 Если (OSBuild.IsEmpty())
202   Объявляет — SIZE_T OSVersionStringSize = 0;
203   Если (0 == (sysctlbyname("kern.osversion", NULL, &OSVersionStringSize, NULL, 0)))
205     Объявляет — ANSICHAR *OSVersionCString = new ANSICHAR[OSVersionStringSize];
206     Если (0 == (sysctlbyname("kern.osversion", OSVersionCString, &OSVersionStringSize, NULL, 0)))
208       Записывает в OSBuild значение ANSI_TO_TCHAR(OSVersionCString)
210     Операция — delete [] OSVersionCString
213 Записывает в OutOSBuild значение OSBuild
```

<a id="sym-1197003"></a>

## FMacApplicationInfo::Init

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 222 · function

```
void FMacApplicationInfo::Init()
```

AST с фрагментами · строки 222–438

```
224 Операция — SCOPED_AUTORELEASE_POOL
229 Объявляет — std::nothrow_t t;
230 Объявляет — char* d = (char*)(operator new(8, t));
231 Операция — delete d
233 Записывает в d значение (char*)operator new[]( 8, t )
234 Операция — delete [] d
237 Записывает в AppName значение FApp::GetProjectName()
238 Вызывает FCStringAnsi::Strncpy(AppNameUTF8, TCHAR_TO_UTF8(*AppName), PATH_MAX + 1)
240 Записывает в ExecutableName значение FPlatformProcess::ExecutableName()
242 Записывает в AppPath значение FString([[NSBundle mainBundle] executablePath])
244 Записывает в AppBundleID значение FString([[NSBundle mainBundle] bundleIdentifier])
246 Записывает в bIsUnattended значение FApp::IsUnattended()
248 Записывает в bIsSandboxed значение FPlatformProcess::IsSandboxedApplication()
250 Записывает в NumCores значение FPlatformMisc::NumberOfCores()
252 Записывает в LCID значение FString::Printf(TEXT("%d"), FInternationalization::Get().GetCurrentCulture()->GetLCID())
254 Записывает в PrimaryGPU значение FPlatformMisc::GetPrimaryGPUBrand()
256 Записывает в RunUUID значение RunGUID()
258 Вызывает MacPlatformGetOSProductVersion(OSVersion)
259 Вызывает FCStringAnsi::Strncpy(OSVersionUTF8, TCHAR_TO_UTF8(*OSVersion), PATH_MAX + 1)
261 Вызывает MacPlatformGetOSVersion(OSBuild)
263 Записывает в OSXVersion значение FMacPlatformMiscEx::GetNSOperatingSystemVersion()
265 Записывает в XcodeVersion.majorVersion значение XcodeVersion.minorVersion = XcodeVersion.patchVersion = 0
267 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/xcode-select"), TEXT("--print-path"), nullptr, &XcodePath, nullptr)
268 Если (XcodePath.Len() > 0)
270   Вызывает XcodePath.RemoveAt(XcodePath.Len() - 1)
271   Если (IFileManager::Get().DirectoryExists(*XcodePath))
273     Объявляет — FString XcodeAppPath = XcodePath.Left(XcodePath.Find(TEXT(".app/")) + 4);
274     Объявляет — NSBundle* XcodeBundle = [NSBundle bundleWithPath:XcodeAppPath.GetNSString()]; if (XcodeBundle) { NSString* XcodeVersionString = (NSString*)[XcodeBundle objectForInfoDictionaryKey:@"CFBundleShortVersionString"]; if (XcodeVersionString) { NSArray<NSString*>* VersionComponents = [XcodeVersionString componentsSeparatedByString:@"."]; XcodeVersion.majorVersion = [[VersionComponents objectAtIndex:0] integerValue]; XcodeVersion.minorVersion = VersionComponents.count > 1 ? [[VersionComponents objectAtIndex:1] integerValue] : 0; XcodeVersion.patchVersion = VersionComponents.count > 2 ? [[VersionComponents objectAtIndex:2] integerValue] : 0; } }
288   Если (XcodeVersion.majorVersion == 0)
290     Вызывает XcodePath.Empty()
294 Объявляет — char TempSysCtlBuffer[PATH_MAX] = {};
295 Объявляет — size_t TempSysCtlBufferSize = PATH_MAX;
297 Объявляет — pid_t ParentPID = getppid();
298 Вызывает proc_pidpath(ParentPID, TempSysCtlBuffer, PATH_MAX)
299 Записывает в ParentProcess значение TempSysCtlBuffer
301 Записывает в MachineUUID значение TEXT("00000000-0000-0000-0000-000000000000")
302 Объявляет — io_service_t PlatformExpert = IOServiceGetMatchingService(kIOMainPortDefault,IOServiceMatching("IOPlatformExpertDevice"));
303 Если (PlatformExpert)
305   Объявляет — CFTypeRef SerialNumberAsCFString = IORegistryEntryCreateCFProperty(PlatformExpert,CFSTR(kIOPlatformUUIDKey),kCFAllocatorDefault, 0);
306   Если (SerialNumberAsCFString)
308     Записывает в MachineUUID значение FString((NSString*)SerialNumberAsCFString)
309     Вызывает CFRelease(SerialNumberAsCFString)
311   Вызывает IOObjectRelease(PlatformExpert)
314 Вызывает sysctlbyname("kern.osrelease", TempSysCtlBuffer, &TempSysCtlBufferSize, NULL, 0)
315 Записывает в BiosRelease значение TempSysCtlBuffer
316 Объявляет — uint32 KernelRevision = 0;
317 Записывает в TempSysCtlBufferSize значение 4
318 Вызывает sysctlbyname("kern.osrevision", &KernelRevision, &TempSysCtlBufferSize, NULL, 0)
319 Записывает в BiosRevision значение FString::Printf(TEXT("%d"), KernelRevision)
320 Записывает в TempSysCtlBufferSize значение PATH_MAX
321 Вызывает sysctlbyname("kern.uuid", TempSysCtlBuffer, &TempSysCtlBufferSize, NULL, 0)
322 Записывает в BiosUUID значение TempSysCtlBuffer
323 Записывает в TempSysCtlBufferSize значение PATH_MAX
324 Вызывает sysctlbyname("hw.model", TempSysCtlBuffer, &TempSysCtlBufferSize, NULL, 0)
325 Записывает в MachineModel значение TempSysCtlBuffer
326 Записывает в TempSysCtlBufferSize значение PATH_MAX+1
327 Вызывает sysctlbyname("machdep.cpu.brand_string", MachineCPUString, &TempSysCtlBufferSize, NULL, 0)
329 Вызывает gethostname(MachineName, UE_ARRAY_COUNT(MachineName))
331 Объявляет — FString CrashVideoPath = FPaths::ProjectLogDir() + TEXT("CrashVideo.avi");
335 Записывает в BranchBaseDir значение FString::Printf( TEXT( "%s!%s!%s!%d" ), *FApp::GetBranchName(), FPlatformProcess::BaseDir(), FPlatformMisc::GetEngineMode(), FEngineVersion::Current().GetChangelist() )
338 Объявляет — FString LogDirectory = FPaths::ProjectLogDir();
339 Объявляет — TCHAR CommandlineLogFile[MAX_SPRINTF]=TEXT("");
342 Записывает в CommandLine значение FCommandLine::Get()
343 Объявляет — FString LogPath = FGenericPlatformOutputDevices::GetAbsoluteLogFilename();
344 Вызывает FCStringAnsi::Strncpy(AppLogPath, TCHAR_TO_UTF8(*LogPath), PATH_MAX + 1)
346 Объявляет — FString UserCrashVideoPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*CrashVideoPath);
347 Вызывает FCStringAnsi::Strncpy(CrashReportVideo, TCHAR_TO_UTF8(*UserCrashVideoPath), PATH_MAX + 1)
350 Объявляет — FString ReportPath = FPaths::ConvertRelativePathToFull(FString::Printf(TEXT("%s"), *(FPaths::GameAgnosticSavedDir() / TEXT("Crashes"))));
351 Вызывает FCStringAnsi::Strncpy(CrashReportPath, TCHAR_TO_UTF8(*ReportPath), PATH_MAX + 1)
352 Ветка препроцессора — #if WITH_EDITOR
353   Объявляет — FString ReportClient = FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("CrashReportClientEditor"), EBuildConfiguration::Development));
354   Ветка препроцессора — #else
355     Объявляет — FString ReportClient = FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("CrashReportClient"), EBuildConfiguration::Development));
357 Вызывает FCStringAnsi::Strncpy(CrashReportClient, TCHAR_TO_UTF8(*ReportClient), PATH_MAX + 1)
358 Вызывает IFileManager::Get().MakeDirectory(*ReportPath, true)
361 Объявляет — notify_handler_t PowerSourceNotifyHandler = ^(int32 Token){ RunningOnBattery = false;
363 Объявляет — CFTypeRef PowerSourcesInfo = IOPSCopyPowerSourcesInfo();
364 Если (PowerSourcesInfo)
366   Объявляет — CFArrayRef PowerSourcesArray = IOPSCopyPowerSourcesList(PowerSourcesInfo);
367   Цикл — for (CFIndex Index = 0; Index < CFArrayGetCount(PowerSourcesArray); Index++)
369     Объявляет — CFTypeRef PowerSource = CFArrayGetValueAtIndex(PowerSourcesArray, Index);
370     Объявляет — NSDictionary* Description = (NSDictionary*)IOPSGetPowerSourceDescription(PowerSourcesInfo, PowerSource);
371     Если ([(NSString*)[Description objectForKey: @kIOPSPowerSourceStateKey] isEqualToString: @kIOPSBatteryPowerValue]) { RunningOnBattery = true; break; } } CFRelease(PowerSourcesArray)
377       Операция — ;
378     Вызывает CFRelease(PowerSourcesInfo)
380 Операция — ;
383 Вызывает PowerSourceNotifyHandler(0)
385 Объявляет — uint32 Status = notify_register_dispatch(kIOPSNotifyPowerSource, &PowerSourceNotification, dispatch_get_main_queue(), PowerSourceNotifyHandler);
386 Вызывает check(Status == NOTIFY_STATUS_OK)
388 Записывает в NumCores значение FPlatformMisc::NumberOfCores()
390 Объявляет — NSString* PLCrashReportFile = [TemporaryCrashReportFolder().GetNSString()
390 Операция — stringByAppendingPathComponent:TemporaryCrashReportName().GetNSString()];
391 Фрагмент с неоднозначным синтаксисом — [PLCrashReportFile getCString:PLCrashReportPath maxLength:PATH_MAX encoding:NSUTF8StringEncoding]
391 Операция — ;
393 Записывает в SystemLogSize значение 0
394 Записывает в KernelErrorDir значение nullptr
395 Если (!bIsSandboxed)
397   Записывает в SystemLogSize значение IFileManager::Get().FileSize(TEXT("/var/log/system.log"))
399   Записывает в KernelErrorDir значение opendir("/Library/Logs/DiagnosticReports")
402 Если (!FPlatformMisc::IsDebuggerPresent() && FParse::Param(FCommandLine::Get(), TEXT("RedirectNSLog")))
404   Вызывает fflush(stderr)
405   Операция — StdErrPipe
406   Объявляет — int StdErr = dup2([StdErrPipe fileHandleForWriting].fileDescriptor, STDERR_FILENO);
407   Если (StdErr > 0)
409     Фрагмент с неоднозначным синтаксисом — @
409     Защищённый блок — try
411       Объявляет — NSFileHandle* StdErrFile = [StdErrPipe fileHandleForReading];
412       Если (StdErrFile)
414         Операция — StdErrFile.readabilityHandler = ^(NSFileHandle* Handle)
415         Объявляет — NSData* FileData = Handle.availableData;
416         Если (FileData.length > 0)
418           Объявляет — NSString* NewString = (NSString*)[[[NSString alloc] initWithData:FileData encoding:NSUTF8StringEncoding] autorelease];
419           Вызывает UE_LOGF(LogMac, Error, "NSLog: %ls", *FString(NewString))
421         Операция — ;
424       Обработчик исключения — catch (NSException* Exc)
426         Вызывает UE_LOGF(LogMac, Warning, "Exception redirecting stderr to capture NSLog messages: %ls", *FString([Exc description]))
427         Фрагмент с неоднозначным синтаксисом — [StdErrPipe release]
427         Операция — ;
428         Записывает в StdErrPipe значение nil
431   Иначе
433     Вызывает UE_LOGF(LogMac, Warning, "Failed to redirect stderr in order to capture NSLog messages.")
434     Фрагмент с неоднозначным синтаксисом — [StdErrPipe release]
434     Операция — ;
435     Записывает в StdErrPipe значение nil
```

<a id="sym-1197004"></a>

## FMacApplicationInfo::~FMacApplicationInfo

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 440 · function

```
FMacApplicationInfo::~FMacApplicationInfo()
```

AST с фрагментами · строки 440–461

```
442 Если (UE::Private::GMalloc != GCrashMalloc)
444   Операция — delete GCrashMalloc
446 Если (CrashReporter)
448   Записывает в CrashReporter значение nil
449   Фрагмент с неоднозначным синтаксисом — [CrashReporter release]
449   Операция — ;
451 Если (PowerSourceNotification)
453   Вызывает notify_cancel(PowerSourceNotification)
454   Записывает в PowerSourceNotification значение 0
456 Если (KernelErrorDir)
458   Вызывает closedir(KernelErrorDir)
459   Записывает в KernelErrorDir значение nullptr
```

<a id="sym-1197005"></a>

## FMacApplicationInfo::RunGUID

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 463 · function

```
FGuid FMacApplicationInfo::RunGUID()
```

AST · строки 463–471

```
465 Объявляет — static FGuid Guid;
466 Если (!Guid.IsValid())
468   Вызывает FPlatformMisc::CreateGuid(Guid)
470 Возвращает Guid
```

<a id="sym-1197006"></a>

## FMacApplicationInfo::TemporaryCrashReportFolder

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 473 · function

```
FString FMacApplicationInfo::TemporaryCrashReportFolder()
```

AST с фрагментами · строки 473–494

```
475 Объявляет — static FString PLCrashReportFolder;
476 Если (PLCrashReportFolder.IsEmpty())
478   Операция — SCOPED_AUTORELEASE_POOL
480   Объявляет — NSArray* Paths = NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES);
481   Объявляет — NSString* CacheDir = [Paths objectAtIndex: 0]; NSString* BundleID = [[NSBundle mainBundle] bundleIdentifier];
484   Если (!BundleID)
486     Операция — BundleID
486     Фрагмент с неоднозначным синтаксисом — = [[NSProcessInfo processInfo] processName]
488   Вызывает check(BundleID)
490   Объявляет — NSString* PLCrashReportFolderPath = [CacheDir stringByAppendingPathComponent: BundleID]; PLCrashReportFolder = FString(PLCrashReportFolderPath);
493 Возвращает PLCrashReportFolder
```

<a id="sym-1197007"></a>

## FMacApplicationInfo::TemporaryCrashReportName

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 496 · function

```
FString FMacApplicationInfo::TemporaryCrashReportName()
```

AST · строки 496–500

```
498 Объявляет — static FString PLCrashReportFileName(RunGUID().ToString() + TEXT(".plcrash"));
499 Возвращает PLCrashReportFileName
```

<a id="sym-1197008"></a>

## FMacPlatformMisc::PlatformPreInit

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 544 · function

```
void FMacPlatformMisc::PlatformPreInit()
```

AST · строки 544–592

```
546 Вызывает FGenericPlatformMisc::PlatformPreInit()
548 Вызывает GMacAppInfo.Init()
551 Вызывает signal(SIGPIPE, SIG_IGN)
554 Если (FPlatformMisc::IsDebuggerPresent() && !GAlwaysReportCrash)
556   Объявляет — IConsoleVariable* CVarApplePlatformThreadStackWalkEnable = IConsoleManager::Get().FindConsoleVariable(TEXT("ApplePlatformThreadStackWalk.Enable"));
557   Если (CVarApplePlatformThreadStackWalkEnable)
559     Вызывает CVarApplePlatformThreadStackWalkEnable->Set(0)
564 Объявляет — uint32 MaxFilesPerProc = OPEN_MAX;
565 Объявляет — size_t UInt32Size = sizeof(uint32);
566 Вызывает sysctlbyname("kern.maxfilesperproc", &MaxFilesPerProc, &UInt32Size, NULL, 0)
568 Объявляет — struct rlimit Limit = {MaxFilesPerProc, RLIM_INFINITY};
569 Объявляет — int32 Result = getrlimit(RLIMIT_NOFILE, &Limit);
570 Если (Result == 0)
572   Если (Limit.rlim_max == RLIM_INFINITY)
574     Записывает в Limit.rlim_cur значение MaxFilesPerProc
576   Иначе
578     Записывает в Limit.rlim_cur значение FMath::Min(Limit.rlim_max, (rlim_t)MaxFilesPerProc)
581 Если (Limit.rlim_cur < OPEN_MAX)
583   Вызывает UE_LOGF(LogInit, Warning, "Open files limit too small: %llu, should be at least OPEN_MAX (%u). rlim_max is %llu, kern.maxfilesperproc is %u. UE may be unstable.", Limit.rlim_cur, OPEN_MAX, Limit.rlim_max, MaxFilesPerProc)
585 Записывает в Result значение setrlimit(RLIMIT_NOFILE, &Limit)
586 Если (Result != 0)
588   Вызывает UE_LOGF(LogInit, Warning, "Failed to change open file limit, UE may be unstable.")
591 Вызывает FApplePlatformSymbolication::EnableCoreSymbolication(!FPlatformProcess::IsSandboxedApplication() && IS_PROGRAM)
```

<a id="sym-1197009"></a>

## FMacPlatformMisc::PlatformInit

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 594 · function

```
void FMacPlatformMisc::PlatformInit()
```

AST · строки 594–628

```
596 Вызывает UE_LOGF(LogInit, Log, "macOS %ls (%ls)", *GMacAppInfo.OSVersion, *GMacAppInfo.OSBuild)
597 Вызывает UE_LOGF(LogInit, Log, "Model: %ls", *GMacAppInfo.MachineModel)
598 Вызывает UE_LOGF(LogInit, Log, "CPU: %ls", UTF8_TO_TCHAR(GMacAppInfo.MachineCPUString))
601 Объявляет — FString LogPath = FGenericPlatformOutputDevices::GetAbsoluteLogFilename();
602 Вызывает FCStringAnsi::Strncpy(GMacAppInfo.AppLogPath, TCHAR_TO_UTF8(*LogPath), PATH_MAX + 1)
604 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
605 Вызывает UE_LOGF(LogInit, Log, "CPU Page size=%zu, Cores=%i, HT=%i", MemoryConstants.PageSize, FPlatformMisc::NumberOfCores(), FPlatformMisc::NumberOfCoresIncludingHyperthreads() )
608 Вызывает UE_LOGF(LogInit, Log, "Computer: %ls", FPlatformProcess::ComputerName() )
609 Вызывает UE_LOGF(LogInit, Log, "User: %ls", FPlatformProcess::UserName() )
612 Вызывает UE_LOGF(LogInit, Log, "High frequency timer resolution =%f MHz", 0.000001 / FPlatformTime::GetSecondsPerCycle() )
614 Вызывает UE_LOGF(LogInit, Log, "Power Source: %ls", GMacAppInfo.RunningOnBattery ? TEXT(kIOPSBatteryPowerValue) : TEXT(kIOPSACPowerValue) )
616 Ветка препроцессора — #if WITH_EDITOR
617   Если (GMacAppInfo.XcodePath.Len())
619     Вызывает UE_LOGF(LogInit, Log, "Xcode developer folder path: %ls, version %lld.%lld.%lld", *GMacAppInfo.XcodePath, GMacAppInfo.XcodeVersion.majorVersion, GMacAppInfo.XcodeVersion.minorVersion, GMacAppInfo.XcodeVersion.patchVersion)
621   Иначе
623     Вызывает UE_LOGF(LogInit, Log, "No Xcode installed")
627 Вызывает FApplePlatformMisc::PlatformInit()
```

<a id="sym-1197010"></a>

## FMacPlatformMisc::PostInitMacAppInfoUpdate

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 630 · function

```
void FMacPlatformMisc::PostInitMacAppInfoUpdate()
```

AST · строки 630–633

```
632 Записывает в GMacAppInfo.BranchBaseDir значение FString::Printf(TEXT("%s!%s!%s!%d"), *FApp::GetBranchName(), FPlatformProcess::BaseDir(), FPlatformMisc::GetEngineMode(), FEngineVersion::Current().GetChangelist())
```

<a id="sym-1197011"></a>

## FMacPlatformMisc::PlatformTearDown

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 635 · function

```
void FMacPlatformMisc::PlatformTearDown()
```

AST с фрагментами · строки 635–651

```
637 Вызывает FApplePlatformSymbolication::EnableCoreSymbolication(false)
639 Если (GMacAppInfo.StdErrPipe)
641   Объявляет — NSFileHandle* StdErrFile = [GMacAppInfo.StdErrPipe fileHandleForReading]; if (StdErrFile) { StdErrFile.readabilityHandler = nil; } [GMacAppInfo.StdErrPipe release];
649 Вызывает FPlatformProcess::CeaseBeingFirstInstance()
650 Вызывает FApplePlatformMisc::PlatformTearDown()
```

<a id="sym-1197012"></a>

## FMacPlatformMisc::GetMacAddress

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 653 · function

```
TArray<uint8> FMacPlatformMisc::GetMacAddress()
```

AST · строки 653–710

```
655 Объявляет — TArray<uint8> Result;
657 Объявляет — io_iterator_t InterfaceIterator;
659 Объявляет — CFMutableDictionaryRef MatchingDict = IOServiceMatching(kIOEthernetInterfaceClass);
661 Если (!MatchingDict)
663   Вызывает UE_LOGF(LogMac, Warning, "GetMacAddress failed - no Ethernet interfaces")
664   Возвращает Result
667 Объявляет — CFMutableDictionaryRef PropertyMatchDict = CFDictionaryCreateMutable(kCFAllocatorDefault, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
671 Если (!PropertyMatchDict)
673   Вызывает UE_LOGF(LogMac, Warning, "GetMacAddress failed - can't create CoreFoundation mutable dictionary!")
674   Возвращает Result
677 Вызывает CFDictionarySetValue(PropertyMatchDict, CFSTR(kIOPrimaryInterface), kCFBooleanTrue)
678 Вызывает CFDictionarySetValue(MatchingDict, CFSTR(kIOPropertyMatchKey), PropertyMatchDict)
679 Вызывает CFRelease(PropertyMatchDict)
681 Если (IOServiceGetMatchingServices(kIOMainPortDefault, MatchingDict, &InterfaceIterator) != KERN_SUCCESS)
683   Вызывает UE_LOGF(LogMac, Warning, "GetMacAddress failed - error getting matching services")
684   Возвращает Result
688 Объявляет — io_object_t InterfaceService;
689 Цикл с условием — while ( (InterfaceService = IOIteratorNext(InterfaceIterator)) != 0)
691   Объявляет — io_object_t ControllerService;
692   Если (IORegistryEntryGetParentEntry(InterfaceService, kIOServicePlane, &ControllerService) == KERN_SUCCESS)
694     Объявляет — CFTypeRef MACAddressAsCFData = IORegistryEntryCreateCFProperty( ControllerService, CFSTR(kIOMACAddress), kCFAllocatorDefault, 0);
696     Если (MACAddressAsCFData)
698       Вызывает Result.AddZeroed(kIOEthernetAddressSize)
699       Вызывает CFDataGetBytes((CFDataRef)MACAddressAsCFData, CFRangeMake(0, kIOEthernetAddressSize), Result.GetData())
700       Вызывает CFRelease(MACAddressAsCFData)
701       Выходит из ближайшего цикла или switch — break;
703     Вызывает IOObjectRelease(ControllerService)
705   Вызывает IOObjectRelease(InterfaceService)
707 Вызывает IOObjectRelease(InterfaceIterator)
709 Возвращает Result
```

<a id="sym-1197013"></a>

## FMacPlatformMisc::RequestExit

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 712 · function

```
void FMacPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite)
```

AST · строки 712–742

```
714 Вызывает UE_LOGF(LogMac, Log, "FPlatformMisc::RequestExit(%i, %ls)", Force, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
717 Если (!UE::IsGCLocked())
719   Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().Broadcast()
722 Вызывает notify_cancel(GMacAppInfo.PowerSourceNotification)
723 Записывает в GMacAppInfo.PowerSourceNotification значение 0
725 Если ( Force )
728   Если (GLog)
730     Вызывает GLog->Flush()
735   Вызывает _Exit(GIsCriticalError ? 3 : 0)
737 Иначе
740   Вызывает RequestEngineExit(TEXT("Mac RequestExit"))
```

<a id="sym-1197014"></a>

## FMacPlatformMisc::MessageBoxExt

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 746 · function

```
EAppReturnType::Type FMacPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 746–756

```
748 Если (MessageBoxExtCallback)
750   Возвращает MessageBoxExtCallback(MsgType, Text, Caption)
752 Иначе
754   Возвращает FGenericPlatformMisc::MessageBoxExt(MsgType, Text, Caption)
```

<a id="sym-1197015"></a>

## HandleFirstInstall

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 758 · function

```
bool HandleFirstInstall()
```

AST · строки 758–770

```
760 Если (FParse::Param( FCommandLine::Get(), TEXT("firstinstall")))
762   Вызывает GLog->Flush()
765   Вызывает GConfig->Flush(false)
767   Возвращает false
769 Возвращает true
```

<a id="sym-1197016"></a>

## FMacPlatformMisc::CommandLineCommands

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 772 · function

```
bool FMacPlatformMisc::CommandLineCommands()
```

Возвращает результат HandleFirstInstall без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает HandleFirstInstall()
```

<a id="sym-1197017"></a>

## FMacPlatformMisc::GetNullRHIShaderFormat

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 777 · function

```
const TCHAR * FMacPlatformMisc::GetNullRHIShaderFormat()
```

AST · строки 777–787

```
779 Если (FParse::Param(FCommandLine::Get(), TEXT("sm5")))
781   Возвращает TEXT("SF_METAL_SM5")
783 Иначе
785   Возвращает TEXT("SF_METAL_SM6")
```

<a id="sym-1197018"></a>

## FMacPlatformMisc::NumberOfCores

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 789 · function

```
int32 FMacPlatformMisc::NumberOfCores()
```

AST · строки 789–811

```
791 Объявляет — static int32 NumberOfCores = -1;
792 Если (NumberOfCores == -1)
794   Если (FParse::Param(FCommandLine::Get(), TEXT("usehyperthreading")))
796     Записывает в NumberOfCores значение NumberOfCoresIncludingHyperthreads()
798   Иначе
800     Объявляет — SIZE_T Size = sizeof(int32);
801     Объявляет — int Result = sysctlbyname("hw.physicalcpu", &NumberOfCores, &Size, NULL, 0);
803     Если (Result != 0)
805       Вызывает UE_LOGF(LogMac, Error, "sysctlbyname(hw.physicalcpu...) failed with error %d. Defaulting to one core", Result)
806       Записывает в NumberOfCores значение 1
810 Возвращает NumberOfCores
```

<a id="sym-1197019"></a>

## FMacPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 813 · function

```
int32 FMacPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

AST · строки 813–828

```
815 Объявляет — static int32 NumberOfCores = -1;
816 Если (NumberOfCores == -1)
818   Объявляет — SIZE_T Size = sizeof(int32);
819   Объявляет — int Result = sysctlbyname("hw.logicalcpu", &NumberOfCores, &Size, NULL, 0);
821   Если (Result != 0)
823     Вызывает UE_LOGF(LogMac, Error, "sysctlbyname(hw.logicalcpu...) failed with error %d. Defaulting to one core", Result)
824     Записывает в NumberOfCores значение 1
827 Возвращает NumberOfCores
```

<a id="sym-1197020"></a>

## FMacPlatformMisc::NormalizePath

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 830 · function

```
void FMacPlatformMisc::NormalizePath(FString & InPath)
```

AST · строки 830–837

```
833 Если (InPath.StartsWith(TEXT("~"), ESearchCase::CaseSensitive))
835   Записывает в InPath значение InPath.Replace(TEXT("~"), FPlatformProcess::UserHomeDir(), ESearchCase::CaseSensitive)
```

<a id="sym-1197021"></a>

## FMacPlatformMisc::NormalizePath

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 839 · function

```
void FMacPlatformMisc::NormalizePath(FStringBuilderBase & InPath)
```

AST · строки 839–846

```
842 Если (FStringView(InPath).StartsWith('~'))
844   Вызывает InPath.ReplaceAt(0, 1, FPlatformProcess::UserHomeDir())
```

<a id="sym-1197022"></a>

## FMacGPUDescriptorCommon::~FMacGPUDescriptorCommon

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 849 · function

```
FMacGPUDescriptorCommon::~FMacGPUDescriptorCommon()
```

AST с фрагментами · строки 849–855

```
851 Фрагмент с неоднозначным синтаксисом — [GPUName release]; [GPUMetalBundle release]; [GPUOpenGLBundle release]; [GPUBundleID release]
854 Операция — ;
```

<a id="sym-1197023"></a>

## FMacGPUDescriptorCommon::CopyFrom

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 858 · function

```
void FMacGPUDescriptorCommon::CopyFrom(FMacGPUDescriptorCommon<T> const & Other)
```

AST с фрагментами · строки 858–885

```
860 Если (this != &Other)
862   Фрагмент с неоднозначным синтаксисом — [Other.GPUName retain]; [Other.GPUMetalBundle retain]; [Other.GPUOpenGLBundle retain]; [Other.GPUBundleID retain]; [GPUName release]; [GPUMetalBundle release]; [GPUOpenGLBundle release]; [GPUBundleID release]
870   Операция — ;
872   Записывает в GPUName значение Other.GPUName
873   Записывает в GPUMetalBundle значение Other.GPUMetalBundle
874   Записывает в GPUOpenGLBundle значение Other.GPUOpenGLBundle
875   Записывает в GPUBundleID значение Other.GPUBundleID
877   Записывает в GPUVendorId значение Other.GPUVendorId
878   Записывает в GPUDeviceId значение Other.GPUDeviceId
879   Записывает в GPUMemoryMB значение Other.GPUMemoryMB
880   Записывает в GPUIndex значение Other.GPUIndex
881   Записывает в GPUHeadless значение Other.GPUHeadless
883   Вызывает static_cast<T*>(this)->CopyFromImpl(Other)
```

<a id="sym-1197024"></a>

## FMacGPUDescriptorCommon::operator =

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 888 · function

```
FMacGPUDescriptorCommon<T> & FMacGPUDescriptorCommon::operator =(FMacGPUDescriptorCommon<T> const & Other)
```

Границы Ctags · строки 888–892

```
890 Вызывает CopyFrom(Other)
891 Возвращает *this
```

<a id="sym-1197025"></a>

## FMacGPUDescriptorCommon::GetPerformanceStatistics

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 895 · function

```
TMap<FString,float> FMacGPUDescriptorCommon::GetPerformanceStatistics() const
```

AST · строки 895–898

```
897 Возвращает static_cast<T const*>(this)->GetPerformanceStatisticsImpl()
```

<a id="sym-1197026"></a>

## FMacGPUDescriptor::FMacGPUDescriptor

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 901 · function

```
FMacGPUDescriptor::FMacGPUDescriptor(FMacGPUDescriptor const & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC_X86
```

Передаёт управление CopyFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 901–904

```
903 Вызывает CopyFrom(Other)
```

<a id="sym-1197027"></a>

## FMacGPUDescriptor::~FMacGPUDescriptor

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 906 · function

```
FMacGPUDescriptor::~FMacGPUDescriptor()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC_X86
```

AST · строки 906–912

```
908 Если (PCIDevice)
910   Вызывает IOObjectRelease((io_registry_entry_t)PCIDevice)
```

<a id="sym-1197028"></a>

## FMacGPUDescriptor::CopyFromImpl

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 914 · function

```
void FMacGPUDescriptor::CopyFromImpl(FMacGPUDescriptorCommon<FMacGPUDescriptor> const & Other)
```

AST · строки 914–929

```
916 Объявляет — FMacGPUDescriptor const& ConcreteOther = static_cast<FMacGPUDescriptor const&>(Other);
918 Записывает в RegistryID значение ConcreteOther.RegistryID
920 Если (ConcreteOther.PCIDevice)
922   Вызывает IOObjectRetain((io_registry_entry_t)ConcreteOther.PCIDevice)
924 Если (PCIDevice)
926   Вызывает IOObjectRelease((io_registry_entry_t)PCIDevice)
928 Записывает в PCIDevice значение ConcreteOther.PCIDevice
```

<a id="sym-1197029"></a>

## FMacGPUDescriptor::GetPerformanceStatisticsImpl

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 931 · function

```
TMap<FString,float> FMacGPUDescriptor::GetPerformanceStatisticsImpl() const
```

Текст тела в диапазоне Ctags · строки 931–954

```
933 Строка реализации — SCOPED_AUTORELEASE_POOL;
935 Строка реализации — static CFStringRef PerformanceStatisticsRef = CFSTR("PerformanceStatistics");
936 Строка реализации — TMap<FString, float> Data;
938 Строка реализации — const CFDictionaryRef PerformanceStats = (const CFDictionaryRef)IORegistryEntrySearchCFProperty(PCIDevice, kIOServicePlane, PerformanceStatisticsRef, kCFAllocatorDefault, kIORegistryIterateRecursively);
939 Условие в исходнике — if(PerformanceStats)
941 Условие в исходнике — if(CFGetTypeID(PerformanceStats) == CFDictionaryGetTypeID())
943 Строка реализации — NSDictionary* PerformanceStatistics = (NSDictionary*)PerformanceStats;
944 Цикл — for(NSString* Key in PerformanceStatistics)
946 Строка реализации — NSNumber* Value = [PerformanceStatistics objectForKey:Key];
947 Строка реализации — Data.Add(FString(Key), [Value floatValue]);
950 Строка реализации — CFRelease(PerformanceStats);
953 Возвращает — return Data;
```

<a id="sym-1197030"></a>

## FMacGPUDescriptor::FMacGPUDescriptor

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 957 · function

```
FMacGPUDescriptor::FMacGPUDescriptor(FMacGPUDescriptor const & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC_X86 → #elif PLATFORM_MAC_ARM64
```

Передаёт управление CopyFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает CopyFrom(Other)
```

<a id="sym-1197031"></a>

## FMacGPUDescriptor::~FMacGPUDescriptor

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 962 · function

```
FMacGPUDescriptor::~FMacGPUDescriptor()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC_X86 → #elif PLATFORM_MAC_ARM64
```

AST · строки 962–964

```
963 Пустое тело функции.
```

<a id="sym-1197032"></a>

## FMacGPUDescriptor::CopyFromImpl

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 966 · function

```
void FMacGPUDescriptor::CopyFromImpl(FMacGPUDescriptorCommon<FMacGPUDescriptor> const & Other)
```

AST · строки 966–971

```
968 Объявляет — FMacGPUDescriptor const& ConcreteOther = static_cast<FMacGPUDescriptor const&>(Other);
970 Записывает в RegistryID значение ConcreteOther.RegistryID
```

<a id="sym-1197033"></a>

## FMacGPUDescriptor::GetPerformanceStatisticsImpl

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 973 · function

```
TMap<FString,float> FMacGPUDescriptor::GetPerformanceStatisticsImpl() const
```

AST · строки 973–976

```
975 Возвращает TMap<FString, float>()
```

<a id="sym-1197034"></a>

## FMacPlatformGPUManager::InitializeDescriptorFromDeviceEntryM

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 990 · function

```
void FMacPlatformGPUManager::InitializeDescriptorFromDeviceEntryM(FMacGPUDescriptor & Desc,io_registry_entry_t ServiceEntry,CFMutableDictionaryRef ServiceInfo)
```

AST файла с фрагментами · строки 990–2221

```
992 Объявляет — static CFStringRef IOMatchCategoryRef = CFSTR("IOMatchCategory");
993 Объявляет — static CFStringRef IOAcceleratorRef = CFSTR("IOAccelerator");
994 Объявляет — static CFStringRef CFBundleIdentifier = CFSTR("CFBundleIdentifier");
995 Объявляет — static CFStringRef VendorIDRef = CFSTR("vendor-id");
996 Объявляет — static CFStringRef MetalPluginNameRef = CFSTR("MetalPluginName");
997 Объявляет — static CFStringRef GLBundleNameRef = CFSTR("IOGLBundleName");
998 Объявляет — static CFStringRef ModelRef = CFSTR("model");
1000 Объявляет — io_iterator_t ChildIterator;
1001 Если (IORegistryEntryGetChildIterator(ServiceEntry, kIOServicePlane, &ChildIterator) == kIOReturnSuccess)
1003   Объявляет — io_registry_entry_t ChildEntry;
1004   Цикл с условием — while ((Desc.RegistryID == 0) && (ChildEntry = IOIteratorNext(ChildIterator)))
1006     Объявляет — CFStringRef IOMatchCategory = (CFStringRef)IORegistryEntrySearchCFProperty(ChildEntry, kIOServicePlane, IOMatchCategoryRef, kCFAllocatorDefault, 0);
1007     Если (IOMatchCategory && (CFGetTypeID(IOMatchCategory) == CFStringGetTypeID()) && (CFStringCompare(IOMatchCategory, IOAcceleratorRef, 0) == kCFCompareEqualTo))
1009       Объявляет — CFMutableDictionaryRef Properties = nullptr;
1010       Если (kIOReturnSuccess == IORegistryEntryCreateCFProperties(ChildEntry, &Properties, kCFAllocatorDefault, kIORegistryIterateRecursively))
1012         Объявляет — kern_return_t Result = IORegistryEntryGetRegistryEntryID(ChildEntry, &Desc.RegistryID);
1013         Вызывает check(Result == kIOReturnSuccess)
1015         Объявляет — CFStringRef BundleID = (CFStringRef)CFDictionaryGetValue(Properties, CFBundleIdentifier);
1016         Если (BundleID && (CFGetTypeID(BundleID) == CFStringGetTypeID()))
1018           Записывает в Desc.GPUBundleID значение [[NSString alloc] initWithString:(__bridge NSString*)BundleID]; } { char Buffer[0x40] = { 0 }; size_t BufferSize = sizeof(Buffer) / sizeof(Buffer[0]); if (0 == sysctlbyname("hw.targettype", &Buffer, &BufferSize, NULL, 0)) { uint32_t Value = PLATFORM_MAC_MAKE_FOURCC(Buffer[0], Buffer[1], Buffer[2], Buffer[3]); Desc.GPUDeviceId = Value; } }
1031           Объявляет — CFDataRef VendorID = (CFDataRef)CFDictionaryGetValue(Properties, VendorIDRef);
1032           Если (VendorID && (CFGetTypeID(VendorID) == CFDataGetTypeID()))
1034             Объявляет — const uint32_t* Value = reinterpret_cast<const uint32_t*>(CFDataGetBytePtr(VendorID));
1035             Записывает в Desc.GPUVendorId значение *Value
1038           Объявляет — CFStringRef MetalPluginName = (CFStringRef)CFDictionaryGetValue(Properties, MetalPluginNameRef);
1039           Если (MetalPluginName && (CFGetTypeID(MetalPluginName) == CFStringGetTypeID()))
1041             Операция — Desc.GPUMetalBundle
1044           Объявляет — CFStringRef GLBundleName = (CFStringRef)CFDictionaryGetValue(Properties, GLBundleNameRef);
1045           Если (GLBundleName && (CFGetTypeID(GLBundleName) == CFStringGetTypeID()))
1047             Операция — Desc.GPUOpenGLBundle
1050           Объявляет — CFStringRef ModelName = (CFStringRef)CFDictionaryGetValue(Properties, ModelRef);
1051           Если (ModelName && (CFGetTypeID(ModelName) == CFStringGetTypeID()))
1053             Записывает в Desc.GPUName значение [[NSString alloc] initWithString:(__bridge NSString*)ModelName]; } { uint64_t Value = 0; size_t ValueSize = sizeof(Value); if (0 == sysctlbyname("hw.memsize", &Value, &ValueSize, NULL, 0)) { Desc.GPUMemoryMB = uint64(float(Value) * 0.75f) / 1024 / 1024; } }
1066           Если (Properties)
1068             Вызывает CFRelease(Properties)
1072         Если (IOMatchCategory)
1074           Вызывает CFRelease(IOMatchCategory)
1077         Вызывает IOObjectRelease(ChildEntry)
1080       Вызывает IOObjectRelease(ChildIterator)
1084   Ветка препроцессора — #if PLATFORM_MAC_X86
1085     Вложенное определение — void InitializeDescriptorFromDeviceEntry(FMacGPUDescriptor& Desc, io_registry_entry_t ServiceEntry, CFMutableDictionaryRef ServiceInfo)
1208   Операция — public: static FMacPlatformGPUManager& Get() { static FMacPlatformGPUManager sSelf; return sSelf; }
1215   Вложенное определение — FMacPlatformGPUManager()
1290   Вложенное определение — TArray<FMacGPUDescriptor> const& GetCurrentGPUs()
1301   Вложенное определение — void Notify(uint64_t DeviceRegistryID, FMacPlatformMisc::EMacGPUNotification Notification)
1391 Операция — ;
1393 Вложенное определение — void FMacPlatformMisc::GPUChangeNotification(uint64_t DeviceRegistryID, EMacGPUNotification Notification)
1398 Вложенное определение — TArray<FMacGPUDescriptor> const& FMacPlatformMisc::GetGPUDescriptors()
1403 Вложенное определение — int32 FMacPlatformMisc::GetExplicitRendererIndex()
1420 Вложенное определение — FString FMacPlatformMisc::GetPrimaryGPUBrand()
1452 Вложенное определение — FGPUDriverInfo FMacPlatformMisc::GetGPUDriverInfo(const FString& DeviceDescription, bool bVerbose)
1660 Вложенное определение — void FMacPlatformMisc::GetOSVersions( FString& out_OSVersionLabel, FString& out_OSSubVersionLabel )
1667 Вложенное определение — FString FMacPlatformMisc::GetOSVersion()
1674 Вложенное определение — NSOperatingSystemVersion FMacPlatformMiscEx::GetNSOperatingSystemVersion()
1689 Вложенное определение — bool FMacPlatformMisc::GetDiskTotalAndFreeSpace(const FString& InPath, uint64& TotalNumberOfBytes, uint64& NumberOfFreeBytes)
1707 Вложенное определение — bool FMacPlatformMisc::HasSeparateChannelForDebugOutput()
1712 Вложенное определение — FString FMacPlatformMisc::GetBonjourName()
1732 Вложенное определение — FString FMacPlatformMisc::GetCPUVendor()
1761 Вложенное определение — FString FMacPlatformMisc::GetCPUBrand()
1806 Вложенное определение — uint32 FMacPlatformMisc::GetCPUInfo()
1819 Вложенное определение — FText FMacPlatformMisc::GetFileManagerName()
1824 Вложенное определение — bool FMacPlatformMisc::IsRunningOnBattery()
1829 Вложенное определение — int32 FMacPlatformMiscEx::VersionCompare(const NSOperatingSystemVersion& VersionA, const NSOperatingSystemVersion& VersionB)
1849 Вложенное определение — int32 FMacPlatformMisc::MacOSXVersionCompare(uint8 Major, uint8 Minor, uint8 Revision)
1854 Вложенное определение — FString FMacPlatformMisc::GetOperatingSystemId()
1872 Вложенное определение — FString FMacPlatformMisc::GetXcodePath()
1877 Вложенное определение — int32 FMacPlatformMisc::XCodeVersionCompare(uint8 Major, uint8 Minor, uint8 Revision)
1882 Вложенное определение — bool FMacPlatformMisc::IsSupportedXcodeVersionInstalled()
1888 Ветка препроцессора — #if WITH_EDITOR
1889   Операция — struct FMacModel { NSString* Name; uint32 Major; uint32 Minor; bool bIsLowPower; }
1897   Вложенное определение — bool FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware()
1968 Вложенное определение — CGDisplayModeRef FMacPlatformMiscEx::GetSupportedDisplayMode(CGDirectDisplayID DisplayID, uint32 Width, uint32 Height)
2001 Объявляет — void (* GCrashHandlerPointer)(const FGenericCrashContext& Context) = NULL;
2006 Вложенное определение — static void DefaultCrashHandler(FMacCrashContext const& Context)
2027 Объявляет — thread_local const TCHAR* GCrashErrorMessage = nullptr;
2028 Объявляет — thread_local void* GCrashErrorProgramCounter = nullptr;
2029 Объявляет — thread_local ECrashContextType GCrashErrorType = ECrashContextType::Crash;
2030 Объявляет — thread_local uint8* GCrashContextMemory[sizeof(FMacCrashContext)];
2033 Вложенное определение — static void PlatformCrashHandler(int32 Signal, siginfo_t* Info, void* Context)
2074 Вложенное определение — static void PLCrashReporterHandler(siginfo_t* Info, ucontext_t* Uap, void* Context)
2110 Вложенное определение — static void GracefulTerminationHandler(int32 Signal, siginfo_t* Info, void* Context)
2136 Вложенное определение — void FMacPlatformMisc::SetGracefulTerminationHandler()
2148 Вложенное определение — void FMacPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext& Context))
```

<a id="sym-1197035"></a>

## FMacPlatformGPUManager::InitializeDescriptorFromDeviceEntry

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1085 · function

```
void FMacPlatformGPUManager::InitializeDescriptorFromDeviceEntry(FMacGPUDescriptor & Desc,io_registry_entry_t ServiceEntry,CFMutableDictionaryRef ServiceInfo)
```

AST · строки 1085–1205

```
1087 Вызывает IOObjectRetain(ServiceEntry)
1088 Записывает в Desc.PCIDevice значение (uint32)ServiceEntry
1090 Объявляет — static CFStringRef ModelRef = CFSTR("model");
1091 Объявляет — const CFDataRef Model = (const CFDataRef)CFDictionaryGetValue(ServiceInfo, ModelRef);
1092 Если (Model)
1094   Если (CFGetTypeID(Model) == CFDataGetTypeID())
1096     Объявляет — CFStringRef ModelName = CFStringCreateFromExternalRepresentation(kCFAllocatorDefault, Model, kCFStringEncodingASCII);
1098     Записывает в Desc.GPUName значение (NSString*)ModelName
1100   Иначе
1102     Вызывает CFRelease(Model)
1106 Объявляет — static CFStringRef DeviceIDRef = CFSTR("device-id");
1107 Объявляет — const CFDataRef DeviceID = (const CFDataRef)CFDictionaryGetValue(ServiceInfo, DeviceIDRef);
1108 Если (DeviceID && CFGetTypeID(DeviceID) == CFDataGetTypeID())
1110   Объявляет — const uint32* Value = reinterpret_cast<const uint32*>(CFDataGetBytePtr(DeviceID));
1111   Записывает в Desc.GPUDeviceId значение *Value
1114 Объявляет — static CFStringRef VendorIDRef = CFSTR("vendor-id");
1115 Объявляет — const CFDataRef VendorID = (const CFDataRef)CFDictionaryGetValue(ServiceInfo, VendorIDRef);
1116 Если (DeviceID && CFGetTypeID(DeviceID) == CFDataGetTypeID())
1118   Объявляет — const uint32* Value = reinterpret_cast<const uint32*>(CFDataGetBytePtr(VendorID));
1119   Записывает в Desc.GPUVendorId значение *Value
1122 Объявляет — static CFStringRef HeadlessRef = CFSTR("headless");
1123 Объявляет — const CFBooleanRef Headless = (const CFBooleanRef)CFDictionaryGetValue(ServiceInfo, HeadlessRef);
1124 Если (Headless && CFGetTypeID(Headless) == CFBooleanGetTypeID())
1126   Записывает в Desc.GPUHeadless значение (bool)CFBooleanGetValue(Headless)
1129 Объявляет — static CFStringRef VRAMTotal = CFSTR("VRAM,totalMB");
1130 Объявляет — CFTypeRef VRAM = IORegistryEntrySearchCFProperty(ServiceEntry, kIOServicePlane, VRAMTotal, kCFAllocatorDefault, kIORegistryIterateRecursively);
1131 Если (VRAM)
1133   Если (CFGetTypeID(VRAM) == CFDataGetTypeID())
1135     Объявляет — const uint32* Value = reinterpret_cast<const uint32*>(CFDataGetBytePtr((CFDataRef)VRAM));
1136     Записывает в Desc.GPUMemoryMB значение *Value
1138   Иначе
1138     Если (CFGetTypeID(VRAM) == CFNumberGetTypeID())
1140       Вызывает CFNumberGetValue((CFNumberRef)VRAM, kCFNumberSInt32Type, &Desc.GPUMemoryMB)
1142   Вызывает CFRelease(VRAM)
1145 Объявляет — static CFStringRef MetalPluginName = CFSTR("MetalPluginName");
1146 Объявляет — const CFStringRef MetalLibName = (const CFStringRef)IORegistryEntrySearchCFProperty(ServiceEntry, kIOServicePlane, MetalPluginName, kCFAllocatorDefault, kIORegistryIterateRecursively);
1147 Если (MetalLibName)
1149   Если (CFGetTypeID(MetalLibName) == CFStringGetTypeID())
1151     Записывает в Desc.GPUMetalBundle значение (NSString*)MetalLibName
1153   Иначе
1155     Вызывает CFRelease(MetalLibName)
1159 Объявляет — CFStringRef BundleID = nullptr;
1161 Объявляет — static CFStringRef CFBundleIdentifier = CFSTR("CFBundleIdentifier");
1163 Объявляет — io_iterator_t ChildIterator;
1164 Если (IORegistryEntryGetChildIterator(ServiceEntry, kIOServicePlane, &ChildIterator) == kIOReturnSuccess)
1166   Объявляет — io_registry_entry_t ChildEntry;
1167   Цикл с условием — while((BundleID == nullptr) && (ChildEntry = IOIteratorNext(ChildIterator)))
1169     Объявляет — static CFStringRef IOMatchCategoryRef = CFSTR("IOMatchCategory");
1170     Объявляет — CFStringRef IOMatchCategory = (CFStringRef)IORegistryEntrySearchCFProperty(ChildEntry, kIOServicePlane, IOMatchCategoryRef, kCFAllocatorDefault, 0);
1171     Объявляет — static CFStringRef IOAcceleratorRef = CFSTR("IOAccelerator");
1172     Если (IOMatchCategory && CFGetTypeID(IOMatchCategory) == CFStringGetTypeID() && CFStringCompare(IOMatchCategory, IOAcceleratorRef, 0) == kCFCompareEqualTo)
1174       Записывает в BundleID значение (CFStringRef)IORegistryEntrySearchCFProperty(ChildEntry, kIOServicePlane, CFBundleIdentifier, kCFAllocatorDefault, 0)
1176       Объявляет — kern_return_t Result = IORegistryEntryGetRegistryEntryID(ChildEntry, &Desc.RegistryID);
1177       Вызывает check(Result == kIOReturnSuccess)
1179     Если (IOMatchCategory)
1181       Вызывает CFRelease(IOMatchCategory)
1183     Вызывает IOObjectRelease(ChildEntry)
1186   Вызывает IOObjectRelease(ChildIterator)
1189 Если (BundleID == nullptr)
1191   Записывает в BundleID значение (CFStringRef)IORegistryEntrySearchCFProperty(ServiceEntry, kIOServicePlane, CFBundleIdentifier, kCFAllocatorDefault, kIORegistryIterateRecursively)
1194 Если (BundleID)
1196   Если (CFGetTypeID(BundleID) == CFStringGetTypeID())
1198     Записывает в Desc.GPUBundleID значение (NSString*)BundleID
1200   Иначе
1202     Вызывает CFRelease(BundleID)
```

<a id="sym-1197036"></a>

## FMacPlatformGPUManager::Get

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1209 · function

```
FMacPlatformGPUManager & FMacPlatformGPUManager::Get()
```

Границы Ctags · строки 1209–1213

```
1211 Объявляет — static FMacPlatformGPUManager sSelf;
1212 Возвращает sSelf
```

<a id="sym-1197037"></a>

## FMacPlatformGPUManager::FMacPlatformGPUManager

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1215 · function

```
FMacPlatformGPUManager::FMacPlatformGPUManager()
```

AST с фрагментами · строки 1215–1288

```
1217 Объявляет — FScopeLock Lock(&Mutex);
1219 Объявляет — CFStringRef ClassCodeRef = CFStringCreateWithCString(kCFAllocatorDefault, GetClassCode(), kCFStringEncodingUTF8);
1220 Вызывает check(ClassCodeRef)
1223 Объявляет — io_iterator_t Iterator;
1224 Объявляет — CFMutableDictionaryRef MatchDictionary = IOServiceMatching(GetIOServiceMatchingName());
1225 Если (IOServiceGetMatchingServices(kIOMainPortDefault, MatchDictionary, &Iterator) == kIOReturnSuccess)
1227   Объявляет — uint32 Index = 0;
1228   Объявляет — io_registry_entry_t ServiceEntry;
1229   Цикл с условием — while((ServiceEntry = IOIteratorNext(Iterator)))
1231     Объявляет — CFMutableDictionaryRef ServiceInfo;
1232     Если (IORegistryEntryCreateCFProperties(ServiceEntry, &ServiceInfo, kCFAllocatorDefault, kNilOptions) == kIOReturnSuccess)
1234       Объявляет — const CFDataRef ClassCode = (const CFDataRef)CFDictionaryGetValue(ServiceInfo, ClassCodeRef);
1235       Если (ClassCode && CFGetTypeID(ClassCode) == CFDataGetTypeID())
1237         Если (IsRunningOnAppleSilicon())
1239           Объявляет — const char* ClassCodeValue = reinterpret_cast<const char*>(CFDataGetBytePtr(ClassCode));
1240           Если (!strncasecmp(ClassCodeValue, "sgx", 3))
1242             Объявляет — FMacGPUDescriptor Desc;
1243             Ветка препроцессора — #if PLATFORM_MAC_X86
1246               Записывает в Desc.RegistryID значение 0
1248             Вызывает InitializeDescriptorFromDeviceEntryM(Desc, ServiceEntry, ServiceInfo)
1249             Если (Desc.GPUMetalBundle)
1251               Записывает в Desc.GPUIndex значение Index++
1252               Вызывает CurrentGPUs.Add(Desc)
1256         Ветка препроцессора — #if PLATFORM_MAC_X86
1257           Операция — else { const uint32* ClassCodeValue = reinterpret_cast<const uint32*>(CFDataGetBytePtr(ClassCode))
1262           Если (ClassCodeValue && (*ClassCodeValue == 0x30000 || *ClassCodeValue == 0x38000))
1264             Объявляет — FMacGPUDescriptor Desc;
1266             Вызывает InitializeDescriptorFromDeviceEntry(Desc, ServiceEntry, ServiceInfo)
1268             Если (Desc.GPUMetalBundle)
1270               Записывает в Desc.GPUIndex значение Index++
1272               Вызывает CurrentGPUs.Add(Desc)
1275           Фрагмент с неоднозначным синтаксисом — }
1278       Вызывает CFRelease(ServiceInfo)
1280     Вызывает IOObjectRelease(ServiceEntry)
1282   Вызывает IOObjectRelease(Iterator)
1285 Вызывает CFRelease(ClassCodeRef)
1287 Записывает в UpdatedGPUs значение CurrentGPUs
```

<a id="sym-1197038"></a>

## FMacPlatformGPUManager::GetCurrentGPUs

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1290 · function

```
TArray<FMacGPUDescriptor> const & FMacPlatformGPUManager::GetCurrentGPUs()
```

Границы Ctags · строки 1290–1299

```
1292 Если (bRequiresUpdate)
1294   Объявляет — FScopeLock Lock(&Mutex);
1295   Записывает в CurrentGPUs значение UpdatedGPUs
1296   Записывает в bRequiresUpdate значение false
1298 Возвращает CurrentGPUs
```

<a id="sym-1197039"></a>

## FMacPlatformGPUManager::Notify

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1301 · function

```
void FMacPlatformGPUManager::Notify(uint64_t DeviceRegistryID,FMacPlatformMisc::EMacGPUNotification Notification)
```

AST · строки 1301–1390

```
1303 Ветка препроцессора — #if PLATFORM_MAC_X86
1304   Выбор ветви — switch (Notification)
1306     Ветка FMacPlatformMisc::EMacGPUNotification::Added
1308       Объявляет — CFMutableDictionaryRef MatchDictionary = IORegistryEntryIDMatching(DeviceRegistryID);
1309       Если (MatchDictionary)
1311         Объявляет — io_registry_entry_t ServiceEntry = IOServiceGetMatchingService(kIOMainPortDefault, MatchDictionary);
1312         Если (ServiceEntry)
1314           Объявляет — io_iterator_t ParentIterator;
1315           Если (IORegistryEntryGetParentIterator(ServiceEntry, kIOServicePlane, &ParentIterator) == kIOReturnSuccess)
1317             Объявляет — io_registry_entry_t ParentEntry;
1318             Цикл с условием — while((ParentEntry = IOIteratorNext(ParentIterator)))
1320               Объявляет — CFMutableDictionaryRef ServiceInfo;
1321               Если (IORegistryEntryCreateCFProperties(ParentEntry, &ServiceInfo, kCFAllocatorDefault, kNilOptions) == kIOReturnSuccess)
1324                 Объявляет — static CFStringRef ClassCodeRef = CFSTR("class-code");
1325                 Объявляет — const CFDataRef ClassCode = (const CFDataRef)CFDictionaryGetValue(ServiceInfo, ClassCodeRef);
1326                 Если (ClassCode && CFGetTypeID(ClassCode) == CFDataGetTypeID())
1328                   Объявляет — const uint32* ClassCodeValue = reinterpret_cast<const uint32*>(CFDataGetBytePtr(ClassCode));
1329                   Если (ClassCodeValue && (*ClassCodeValue == 0x30000 || *ClassCodeValue == 0x38000))
1331                     Объявляет — FScopeLock Lock(&Mutex);
1333                     Объявляет — FMacGPUDescriptor Desc;
1335                     Вызывает InitializeDescriptorFromDeviceEntry(Desc, ServiceEntry, ServiceInfo)
1337                     Если (Desc.GPUMetalBundle)
1339                       Записывает в Desc.GPUIndex значение UpdatedGPUs.Num()
1341                       Вызывает UpdatedGPUs.Add(Desc)
1344                     Записывает в bRequiresUpdate значение true
1345                     Выходит из ближайшего цикла или switch — break;
1348                 Вызывает CFRelease(ServiceInfo)
1350               Вызывает IOObjectRelease(ParentEntry)
1352             Вызывает IOObjectRelease(ParentIterator)
1354           Вызывает IOObjectRelease(ServiceEntry)
1357       Выходит из ближайшего цикла или switch — break;
1359     Ветка FMacPlatformMisc::EMacGPUNotification::RemovalRequested
1360     Ветка FMacPlatformMisc::EMacGPUNotification::Removed
1362       Объявляет — FScopeLock Lock(&Mutex);
1363       Цикл — for (int32 i = 0; i < UpdatedGPUs.Num(); i++)
1365         Объявляет — FMacGPUDescriptor& Desc = UpdatedGPUs[i];
1366         Если (Desc.RegistryID == DeviceRegistryID)
1368           Если (Desc.GPUIndex == GMacExplicitRendererID)
1370             Записывает в GMacExplicitRendererID значение -1
1372           Вызывает UpdatedGPUs.RemoveAt(i)
1373           Выходит из ближайшего цикла или switch — break;
1376       Цикл — for (int32 i = 0; i < UpdatedGPUs.Num(); i++)
1378         Объявляет — FMacGPUDescriptor& Desc = UpdatedGPUs[i];
1379         Записывает в Desc.GPUIndex значение (uint32)i
1381       Записывает в bRequiresUpdate значение true
1382       Выходит из ближайшего цикла или switch — break;
1384     Ветка default
1386       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1197040"></a>

## FMacPlatformMisc::GPUChangeNotification

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1393 · function

```
void FMacPlatformMisc::GPUChangeNotification(uint64_t DeviceRegistryID,EMacGPUNotification Notification)
```

AST · строки 1393–1396

```
1395 Вызывает FMacPlatformGPUManager::Get().Notify(DeviceRegistryID, Notification)
```

<a id="sym-1197041"></a>

## FMacPlatformMisc::GetGPUDescriptors

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1398 · function

```
TArray<FMacGPUDescriptor> const & FMacPlatformMisc::GetGPUDescriptors()
```

Границы Ctags · строки 1398–1401

```
1400 Возвращает FMacPlatformGPUManager::Get().GetCurrentGPUs()
```

<a id="sym-1197042"></a>

## FMacPlatformMisc::GetExplicitRendererIndex

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1403 · function

```
int32 FMacPlatformMisc::GetExplicitRendererIndex()
```

AST · строки 1403–1418

```
1405 Вызывает check(GConfig && GConfig->IsReadyForUse())
1407 Объявляет — int32 ExplicitRenderer = -1;
1408 Если (GMacExplicitRendererID == -1 && (FParse::Value(FCommandLine::Get(),TEXT("MacExplicitRenderer="), ExplicitRenderer) && ExplicitRenderer >= 0))
1410   Записывает в GMacExplicitRendererID значение ExplicitRenderer
1412 Иначе
1412   Если (GMacExplicitRendererID == -1 && (GConfig->GetInt(MAC_GRAPHICS_SETTINGS, TEXT("RendererID"), ExplicitRenderer, MAC_GRAPHICS_INI) && ExplicitRenderer >= 0))
1414     Записывает в GMacExplicitRendererID значение ExplicitRenderer
1417 Возвращает GMacExplicitRendererID
```

<a id="sym-1197043"></a>

## FMacPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1420 · function

```
FString FMacPlatformMisc::GetPrimaryGPUBrand()
```

AST · строки 1420–1450

```
1422 Объявляет — static FString PrimaryGPU;
1423 Если (PrimaryGPU.IsEmpty())
1425   Объявляет — TArray<FMacGPUDescriptor> const& GPUs = GetGPUDescriptors();
1427   Если (GPUs.Num() > 1)
1429     Перебор — for(FMacGPUDescriptor const& GPU : GPUs)
1431       Если (!GPU.GPUHeadless && GPU.GPUVendorId != 0x8086)
1433         Записывает в PrimaryGPU значение GPU.GPUName
1434         Выходит из ближайшего цикла или switch — break;
1439   Если ( PrimaryGPU.IsEmpty() && GPUs.Num() > 0 )
1441     Записывает в PrimaryGPU значение GPUs[0].GPUName
1444   Если ( PrimaryGPU.IsEmpty() )
1446     Записывает в PrimaryGPU значение FGenericPlatformMisc::GetPrimaryGPUBrand()
1449 Возвращает PrimaryGPU
```

<a id="sym-1197044"></a>

## FMacPlatformMisc::GetGPUDriverInfo

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1452 · function

```
FGPUDriverInfo FMacPlatformMisc::GetGPUDriverInfo(const FString & DeviceDescription,bool bVerbose)
```

AST с фрагментами · строки 1452–1658

```
1454 Операция — SCOPED_AUTORELEASE_POOL
1456 Если (bVerbose)
1459   Вызывает UE_LOGF(LogMac, Log, "Attached monitors:")
1460   Объявляет — int NumMonitors = 0;
1462   Фрагмент с неоднозначным синтаксисом — for (NSScreen* Screen in NSScreen.screens)
1464   Объявляет — NSDictionary* ScreenDescription = Screen.deviceDescription;
1465   Объявляет — CGSize PointSize = Screen.frame.size;
1466   Объявляет — NSSize PixelSize = [[ScreenDescription objectForKey:NSDeviceSize] sizeValue];
1467   Объявляет — NSRect WorkArea = Screen.visibleFrame;
1468   Объявляет — NSNumber* Scale = ScreenDescription[NSDeviceResolution];
1470   Вызывает UE_LOGF(LogMac, Log, "Screen: %ls, Resolution: %.0fx%.0f, Points: %.0fx%.0f, WorkArea: (%.0f, %.0f) -> (%.0f, %.0f), Scale: %.2f" , Screen.localizedName ? *FString((__bridge CFStringRef)Screen.localizedName) : TEXT("(Unnamed)") , PixelSize.width, PixelSize.height , PointSize.width, PointSize.height , WorkArea.origin.x, WorkArea.origin.y, WorkArea.origin.x + WorkArea.size.width, WorkArea.origin.y + WorkArea.size.height , Screen.backingScaleFactor)
1476   Операция — NumMonitors++
1479   Вызывает UE_LOGF(LogMac, Log, "Found %d attached monitors.", NumMonitors)
1482 Объявляет — FGPUDriverInfo Info;
1483 Объявляет — TArray<FString> NameComponents;
1484 Объявляет — TArray<FMacGPUDescriptor> const& GPUs = GetGPUDescriptors();
1486 Перебор — for(FMacGPUDescriptor const& GPU : GPUs)
1488   Вызывает NameComponents.Empty()
1489   Объявляет — bool bMatchesName = FString(GPU.GPUName).TrimStart().ParseIntoArray(NameComponents, TEXT(" ")) > 0;
1490   Перебор — for (FString& Component : NameComponents)
1492     Обновляет bMatchesName операцией &= с DeviceDescription.Contains(Component)
1495   Если (bMatchesName)
1497     Записывает в Info.VendorId значение GPU.GPUVendorId
1498     Записывает в Info.DeviceDescription значение FString(GPU.GPUName)
1500     Если (Info.IsAMD())
1502       Записывает в Info.ProviderName значение TEXT("AMD")
1504     Иначе
1504       Если (Info.IsIntel())
1506         Записывает в Info.ProviderName значение TEXT("Intel")
1508       Иначе
1510         Записывает в Info.ProviderName значение TEXT("Apple")
1513     Объявляет — bool bGotInternalVersionInfo = false;
1514     Объявляет — bool bGotUserVersionInfo = false;
1515     Объявляет — bool bGotDate = false;
1517     Цикл — for(uint32 Index = 0; Index < _dyld_image_count(); Index++)
1519       Объявляет — char const* IndexName = _dyld_get_image_name(Index);
1520       Объявляет — FString FullModulePath(IndexName);
1521       Объявляет — FString Name = FPaths::GetBaseFilename(FullModulePath);
1522       Если (Name == FString(GPU.GPUMetalBundle) || Name == FString(GPU.GPUOpenGLBundle))
1524         Объявляет — struct mach_header_64 const* IndexModule64 = NULL;
1525         Объявляет — struct load_command const* LoadCommands = NULL;
1527         Объявляет — struct mach_header const* IndexModule32 = _dyld_get_image_header(Index);
1528         Вызывает check(IndexModule32->magic == MH_MAGIC_64)
1530         Записывает в IndexModule64 значение (struct mach_header_64 const*)IndexModule32
1531         Записывает в LoadCommands значение (struct load_command const*)(IndexModule64 + 1)
1532         Объявляет — struct load_command const* Command = LoadCommands;
1533         Объявляет — struct dylib_command const* DylibID = nullptr;
1534         Объявляет — struct source_version_command const* SourceVersion = nullptr;
1535         Цикл — for(uint32 CommandIndex = 0; CommandIndex < IndexModule64->ncmds; CommandIndex++)
1537           Если (Command && Command->cmd == LC_ID_DYLIB)
1539             Записывает в DylibID значение (struct dylib_command const*)Command
1540             Выходит из ближайшего цикла или switch — break;
1542           Иначе
1542             Если (Command && Command->cmd == LC_SOURCE_VERSION)
1544               Записывает в SourceVersion значение (struct source_version_command const*)Command
1546           Записывает в Command значение (struct load_command const*)(((char const*)Command) + Command->cmdsize)
1548         Если (DylibID)
1550           Объявляет — uint32 Major = ((DylibID->dylib.current_version >> 16) & 0xffff);
1551           Объявляет — uint32 Minor = ((DylibID->dylib.current_version >> 8) & 0xff);
1552           Объявляет — uint32 Patch = ((DylibID->dylib.current_version & 0xff));
1553           Записывает в Info.InternalDriverVersion значение FString::Printf(TEXT("%d.%d.%d"), Major, Minor, Patch)
1555           Объявляет — time_t DylibTime = (time_t)DylibID->dylib.timestamp;
1556           Объявляет — struct tm Time;
1557           Вызывает gmtime_r(&DylibTime, &Time)
1558           Записывает в Info.DriverDate значение FString::Printf(TEXT("%d-%d-%d"), Time.tm_mon + 1, Time.tm_mday, 1900 + Time.tm_year)
1560           Записывает в bGotInternalVersionInfo значение Major != 0 || Minor != 0 || Patch != 0
1561           Записывает в bGotDate значение (1900 + Time.tm_year) >= 2014
1562           Выходит из ближайшего цикла или switch — break;
1564         Иначе
1564           Если (SourceVersion)
1566             Объявляет — uint32 A = ((SourceVersion->version >> 40) & 0xffffff);
1567             Объявляет — uint32 B = ((SourceVersion->version >> 30) & 0x3ff);
1568             Объявляет — uint32 C = ((SourceVersion->version >> 20) & 0x3ff);
1569             Объявляет — uint32 D = ((SourceVersion->version >> 10) & 0x3ff);
1570             Объявляет — uint32 E = (SourceVersion->version & 0x3ff);
1571             Записывает в Info.InternalDriverVersion значение FString::Printf(TEXT("%d.%d.%d.%d.%d"), A, B, C, D, E)
1573             Объявляет — struct stat Stat;
1574             Вызывает stat(IndexName, &Stat)
1576             Объявляет — struct tm Time;
1577             Вызывает gmtime_r(&Stat.st_mtime, &Time)
1578             Записывает в Info.DriverDate значение FString::Printf(TEXT("%d-%d-%d"), Time.tm_mon + 1, Time.tm_mday, 1900 + Time.tm_year)
1580             Записывает в bGotInternalVersionInfo значение A != 0 || B != 0 || C != 0 || D != 0
1581             Записывает в bGotDate значение (1900 + Time.tm_year) >= 2014
1586     Объявляет — bool bCanPullDriverInfo = !GMacAppInfo.bIsSandboxed;
1588     Если (bCanPullDriverInfo)
1590       Если (!bGotDate || !bGotInternalVersionInfo || !bGotUserVersionInfo)
1592         Объявляет — NSURL* URL = (NSURL*)KextManagerCreateURLForBundleIdentifier(kCFAllocatorDefault, (CFStringRef)GPU.GPUBundleID);
1593         Если (URL)
1595           Объявляет — NSBundle* ControllerBundle = [NSBundle bundleWithURL:URL];
1596           Если (ControllerBundle)
1598             Объявляет — NSDictionary* Dict = ControllerBundle.infoDictionary;
1599             Объявляет — NSString* BundleVersion = [Dict objectForKey:@"CFBundleVersion"];
1600             Объявляет — NSString* BundleShortVersion = [Dict objectForKey:@"CFBundleShortVersionString"];
1601             Объявляет — NSString* BundleInfoVersion = [Dict objectForKey:@"CFBundleGetInfoString"];
1602             Если (!bGotInternalVersionInfo && (BundleVersion || BundleShortVersion))
1604               Записывает в Info.InternalDriverVersion значение FString(BundleShortVersion ? BundleShortVersion : BundleVersion)
1605               Записывает в bGotInternalVersionInfo значение true
1607             Если (!bGotUserVersionInfo && BundleInfoVersion)
1609               Записывает в Info.UserDriverVersion значение FString(BundleInfoVersion)
1610               Записывает в bGotUserVersionInfo значение true
1613             Если (!bGotDate)
1615               Объявляет — NSURL* Exe = ControllerBundle.executableURL;
1616               Если (Exe)
1618                 Объявляет — id Value = nil;
1619                 Если ([Exe getResourceValue:&Value forKey:NSURLContentModificationDateKey error:nil] && Value)
1621                   Объявляет — NSDate* Date = (NSDate*)Value;
1622                   Обновляет Info.DriverDate операцией = [Date descriptionWithLocale:nil]; с bGotDate = true
1628           Фрагмент с неоднозначным синтаксисом — [URL release]
1628           Операция — ;
1632       Если (!bGotInternalVersionInfo)
1634         Объявляет — NSArray* Array = [NSArray arrayWithObject: GPU.GPUBundleID]; NSDictionary* Dict = (NSDictionary*)KextManagerCopyLoadedKextInfo((CFArrayRef)Array, nil);
1636         Если (Dict)
1638           Объявляет — NSDictionary* ControllerDict = [Dict objectForKey:GPU.GPUBundleID];
1639           Если (ControllerDict)
1641             Объявляет — NSString* BundleVersion = [ControllerDict objectForKey:@"CFBundleVersion"];
1642             Записывает в Info.InternalDriverVersion значение FString(BundleVersion)
1644           Фрагмент с неоднозначным синтаксисом — [Dict release]
1644           Операция — ;
1648     Иначе
1648       Если (bGotInternalVersionInfo && !bGotUserVersionInfo)
1650         Записывает в Info.UserDriverVersion значение Info.InternalDriverVersion
1653     Выходит из ближайшего цикла или switch — break;
1657 Возвращает Info
```

<a id="sym-1197045"></a>

## FMacPlatformMisc::GetOSVersions

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1660 · function

```
void FMacPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

AST · строки 1660–1665

```
1662 Вызывает MacPlatformGetOSProductVersion(out_OSVersionLabel)
1663 Записывает в out_OSVersionLabel значение FString("macOS ") + out_OSVersionLabel
1664 Вызывает MacPlatformGetOSVersion(out_OSSubVersionLabel)
```

<a id="sym-1197046"></a>

## FMacPlatformMisc::GetOSVersion

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1667 · function

```
FString FMacPlatformMisc::GetOSVersion()
```

AST · строки 1667–1672

```
1669 Объявляет — FString OSVersion;
1670 Вызывает MacPlatformGetOSProductVersion(OSVersion)
1671 Возвращает OSVersion
```

<a id="sym-1197047"></a>

## FMacPlatformMiscEx::GetNSOperatingSystemVersion

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1674 · function

```
NSOperatingSystemVersion FMacPlatformMiscEx::GetNSOperatingSystemVersion()
```

AST · строки 1674–1687

```
1676 Объявляет — FString OSVersionString;
1677 Объявляет — NSOperatingSystemVersion SystemVersion = {};
1678 Вызывает MacPlatformGetOSProductVersion(OSVersionString)
1679 Если (sscanf(TCHAR_TO_ANSI(*OSVersionString), "%ld.%ld.%ld", &SystemVersion.majorVersion, &SystemVersion.minorVersion, &SystemVersion.patchVersion))
1681   Возвращает SystemVersion
1683 Иначе
1685   Возвращает {0,0,0}
```

<a id="sym-1197048"></a>

## FMacPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1689 · function

```
bool FMacPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

AST · строки 1689–1705

```
1691 Объявляет — struct statfs FSStat = { 0 };
1692 Объявляет — FTCHARToUTF8 Converter(*InPath);
1693 Объявляет — int Err = statfs((ANSICHAR*)Converter.Get(), &FSStat);
1694 Если (Err == 0)
1696   Записывает в TotalNumberOfBytes значение FSStat.f_blocks * FSStat.f_bsize
1697   Записывает в NumberOfFreeBytes значение FSStat.f_bavail * FSStat.f_bsize
1699 Иначе
1701   Объявляет — int ErrNo = errno;
1702   Вызывает UE_LOGF(LogMac, Warning, "Unable to statfs('%ls'): errno=%d (%ls)", *InPath, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1704 Возвращает (Err == 0)
```

<a id="sym-1197049"></a>

## FMacPlatformMisc::HasSeparateChannelForDebugOutput

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1707 · function

```
bool FMacPlatformMisc::HasSeparateChannelForDebugOutput()
```

AST · строки 1707–1710

```
1709 Возвращает FPlatformMisc::IsDebuggerPresent() || isatty(STDOUT_FILENO) || isatty(STDERR_FILENO)
```

<a id="sym-1197050"></a>

## FMacPlatformMisc::GetBonjourName

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1712 · function

```
FString FMacPlatformMisc::GetBonjourName()
```

AST · строки 1712–1730

```
1714 Объявляет — static FString BonjourName;
1715 Если (BonjourName.IsEmpty())
1717   Объявляет — CFStringRef LocalHostNameRef = SCDynamicStoreCopyLocalHostName(NULL);
1718   Если (LocalHostNameRef != nullptr)
1722     Объявляет — TCHAR Result[256] = TEXT("");
1723     Вызывает FPlatformString::CFStringToTCHAR(LocalHostNameRef, Result)
1724     Записывает в BonjourName значение FString(Result)
1725     Вызывает CFRelease(LocalHostNameRef)
1729 Возвращает BonjourName
```

<a id="sym-1197051"></a>

## FMacPlatformMisc::GetCPUVendor

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1732 · function

```
FString FMacPlatformMisc::GetCPUVendor()
```

AST · строки 1732–1759

```
1734 Ветка препроцессора — #if PLATFORM_MAC_ARM64
1735   Возвращает TEXT("Apple")
1736   Ветка препроцессора — #else
1737     Объявляет — union { char Buffer[12+1]; struct { int dw0; int dw1; int dw2; } Dw; } VendorResult;
1749     Объявляет — int32 Args[4];
1750     Операция — asm( "cpuid" : "=a" (Args[0]), "=b" (Args[1]), "=c" (Args[2]), "=d" (Args[3]) : "a" (0))
1752     Записывает в VendorResult.Dw.dw0 значение Args[1]
1753     Записывает в VendorResult.Dw.dw1 значение Args[3]
1754     Записывает в VendorResult.Dw.dw2 значение Args[2]
1755     Записывает в VendorResult.Buffer[12] значение 0
1757     Возвращает ANSI_TO_TCHAR(VendorResult.Buffer)
```

<a id="sym-1197052"></a>

## FMacPlatformMisc::GetCPUBrand

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1761 · function

```
FString FMacPlatformMisc::GetCPUBrand()
```

AST с фрагментами · строки 1761–1804

```
1763 Объявляет — static FString Result = FGenericPlatformMisc::GetCPUBrand();
1764 Объявляет — static bool bHaveResult = false;
1766 Если (!bHaveResult)
1769   Объявляет — ANSICHAR BrandString[0x40] = { 0 };
1771   Если (IsRunningOnAppleSilicon())
1773     Объявляет — size_t BrandStringLength = sizeof(BrandString) / sizeof(BrandString[0]);
1774     Вызывает sysctlbyname("machdep.cpu.brand_string", &BrandString, &BrandStringLength, NULL, 0)
1776   Ветка препроцессора — #if PLATFORM_MAC_X86
1777     Операция — else { int32 CPUInfo[4] = { -1 }
1780     Объявляет — const SIZE_T CPUInfoSize = sizeof(CPUInfo);
1782     Операция — asm( "cpuid" : "=a" (CPUInfo[0]), "=b" (CPUInfo[1]), "=c" (CPUInfo[2]), "=d" (CPUInfo[3]) : "a" (0x80000000))
1783     Объявляет — const uint32 MaxExtIDs = CPUInfo[0];
1785     Если (MaxExtIDs >= 0x80000004)
1787       Объявляет — const uint32 FirstBrandString = 0x80000002;
1788       Объявляет — const uint32 NumBrandStrings = 3;
1789       Цикл — for (uint32 Index = 0; Index < NumBrandStrings; ++Index)
1791         Операция — asm( "cpuid" : "=a" (CPUInfo[0]), "=b" (CPUInfo[1]), "=c" (CPUInfo[2]), "=d" (CPUInfo[3]) : "a" (FirstBrandString + Index))
1792         Вызывает FPlatformMemory::Memcpy(BrandString + CPUInfoSize * Index, CPUInfo, CPUInfoSize)
1795     Фрагмент с неоднозначным синтаксисом — }
1798   Записывает в Result значение BrandString
1800   Записывает в bHaveResult значение true
1803 Возвращает FString(Result)
```

<a id="sym-1197053"></a>

## FMacPlatformMisc::GetCPUInfo

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1806 · function

```
uint32 FMacPlatformMisc::GetCPUInfo()
```

AST · строки 1806–1817

```
1808 Ветка препроцессора — #if PLATFORM_MAC_ARM64
1810   Возвращает FGenericPlatformMisc::GetCPUInfo()
1811   Ветка препроцессора — #else
1812     Объявляет — uint32 Args[4];
1813     Операция — asm( "cpuid" : "=a" (Args[0]), "=b" (Args[1]), "=c" (Args[2]), "=d" (Args[3]) : "a" (1))
1815     Возвращает Args[0]
```

<a id="sym-1197054"></a>

## FMacPlatformMisc::GetFileManagerName

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1819 · function

```
FText FMacPlatformMisc::GetFileManagerName()
```

Возвращает результат NSLOCTEXT с аргументами "MacPlatform", "FileManagerName", "Finder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает NSLOCTEXT("MacPlatform", "FileManagerName", "Finder")
```

<a id="sym-1197055"></a>

## FMacPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1824 · function

```
bool FMacPlatformMisc::IsRunningOnBattery()
```

AST · строки 1824–1827

```
1826 Возвращает GMacAppInfo.RunningOnBattery
```

<a id="sym-1197056"></a>

## FMacPlatformMiscEx::VersionCompare

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1829 · function

```
int32 FMacPlatformMiscEx::VersionCompare(const NSOperatingSystemVersion & VersionA,const NSOperatingSystemVersion & VersionB)
```

AST · строки 1829–1847

```
1831 Объявляет — NSInteger ValuesA[3] = { VersionA.majorVersion, VersionA.minorVersion, VersionA.patchVersion };
1832 Объявляет — NSInteger ValuesB[3] = { VersionB.majorVersion, VersionB.minorVersion, VersionB.patchVersion };
1834 Цикл — for (uint32 i = 0; i < 3; i++)
1836   Если (ValuesA[i] < ValuesB[i])
1838     Возвращает -1
1840   Иначе
1840     Если (ValuesA[i] > ValuesB[i])
1842       Возвращает 1
1846 Возвращает 0
```

<a id="sym-1197057"></a>

## FMacPlatformMisc::MacOSXVersionCompare

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1849 · function

```
int32 FMacPlatformMisc::MacOSXVersionCompare(uint8 Major,uint8 Minor,uint8 Revision)
```

Возвращает результат FMacPlatformMiscEx::VersionCompare с аргументами GMacAppInfo.OSXVersion, {Major, Minor, Revision}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1849–1852

```
1851 Возвращает FMacPlatformMiscEx::VersionCompare(GMacAppInfo.OSXVersion, {Major, Minor, Revision})
```

<a id="sym-1197058"></a>

## FMacPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1854 · function

```
FString FMacPlatformMisc::GetOperatingSystemId()
```

AST с фрагментами · строки 1854–1870

```
1856 Объявляет — FString Result;
1857 Объявляет — io_service_t Entry = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("IOPlatformExpertDevice"));
1858 Если (Entry)
1860   Объявляет — CFTypeRef UUID = IORegistryEntryCreateCFProperty(Entry, CFSTR(kIOPlatformUUIDKey), kCFAllocatorDefault, 0);
1861   Записывает в Result значение FString((__bridge NSString*)UUID)
1862   Вызывает IOObjectRelease(Entry)
1863   Вызывает CFRelease(UUID)
1865 Иначе
1867   Вызывает UE_LOGF(LogMac, Warning, "GetOperatingSystemId() failed")
1869 Возвращает Result
```

<a id="sym-1197059"></a>

## FMacPlatformMisc::GetXcodePath

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1872 · function

```
FString FMacPlatformMisc::GetXcodePath()
```

AST · строки 1872–1875

```
1874 Возвращает GMacAppInfo.XcodePath
```

<a id="sym-1197060"></a>

## FMacPlatformMisc::XCodeVersionCompare

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1877 · function

```
int32 FMacPlatformMisc::XCodeVersionCompare(uint8 Major,uint8 Minor,uint8 Revision)
```

Возвращает результат FMacPlatformMiscEx::VersionCompare с аргументами GMacAppInfo.XcodeVersion, {Major, Minor, Revision}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1877–1880

```
1879 Возвращает FMacPlatformMiscEx::VersionCompare(GMacAppInfo.XcodeVersion, {Major, Minor, Revision})
```

<a id="sym-1197061"></a>

## FMacPlatformMisc::IsSupportedXcodeVersionInstalled

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1882 · function

```
bool FMacPlatformMisc::IsSupportedXcodeVersionInstalled()
```

AST · строки 1882–1886

```
1885 Возвращает GMacAppInfo.XcodeVersion.majorVersion > 9 || (GMacAppInfo.XcodeVersion.majorVersion == 9 && GMacAppInfo.XcodeVersion.minorVersion >= 4)
```

<a id="sym-1197062"></a>

## FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1897 · function

```
bool FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware()
```

AST с фрагментами · строки 1897–1965

```
1899 Объявляет — const TArray<FMacModel> MinSupportedMacModels( { { @"MacPro", 6, 1, false }, // Mac Pro (Late 2013) [AMD FirePro D300] { Pitcairn XT GL (GFX6) } { @"Macmini", 7, 1, false }, // Mac mini (Late 2014) [Intel HD Graphics 5000] { Haswell GT3 } { @"MacBookPro", 11, 4, false }, // MacBook Pro (Retina, 15-inch, Mid 2015) [Intel Iris Pro 5200] { Haswell GT3e } { @"MacBookAir", 6, 1, true }, // MacBook Air (11-inch, Mid 2013) [Intel HD Graphics 5000] { Haswell GT3 } { @"MacBook", 8, 1, true }, // MacBook (Retina, 12-inch, Early 2015) [Intel HD Graphics 5300] { Broadwell GT2 } { @"iMacPro", 1, 1, false }, // iMac Pro (Retina 5K, 27-inch, 2017) [AMD Radeon Pro Vega 56/64/64X] { GFX9 } { @"iMac", 14, 4, false }, // iMac (21.5-inch, Mid 2014) [Intel HD Graphics 5000] { Haswell GT3 } });
1910 Объявляет — constexpr int64 MinSupportedMemsize = 8ll * (1024 * 1024 * 1024);
1912 Объявляет — int64 SystemMemsize = 0;
1913 Объявляет — SIZE_T SystemMemsizeLen = sizeof(SystemMemsize);
1916 Вызывает sysctlbyname("hw.memsize", &SystemMemsize, &SystemMemsizeLen, NULL, 0)
1919 Объявляет — bool bSupported = (SystemMemsize >= MinSupportedMemsize);
1920 Если (bSupported)
1923   Объявляет — ANSICHAR SystemModel[20] = { '\0' };
1924   Объявляет — SIZE_T SystemModelLen = sizeof(SystemModel);
1925   Объявляет — ANSICHAR SystemModelName[20] = { '\0' };
1926   Объявляет — uint32 SystemModelMajor = 0;
1927   Объявляет — uint32 SystemModelMinor = 0;
1929   Вызывает sysctlbyname("hw.model", SystemModel, &SystemModelLen, NULL, 0)
1930   Вызывает sscanf(SystemModel, "%[^0-9]%u,%u", SystemModelName, &SystemModelMajor, &SystemModelMinor)
1932   Объявляет — NSString* ModelName = [[NSString alloc] initWithBytesNoCopy:(void*)SystemModelName length:strlen(SystemModelName)
1934   Операция — encoding:NSUTF8StringEncoding freeWhenDone:NO];
1938   Объявляет — int32 Index = MinSupportedMacModels.IndexOfByPredicate([ModelName](const FMacModel& Other){ return (NSOrderedSame == [ModelName caseInsensitiveCompare:Other.Name]); });
1939   Если (INDEX_NONE != Index)
1941     Объявляет — const FMacModel& Model = MinSupportedMacModels[Index];
1943     Если ( (SystemModelMajor < Model.Major) || ((SystemModelMajor == Model.Major) && (SystemModelMinor < Model.Minor)))
1946       Записывает в bSupported значение false
1951     Если (bSupported && Model.bIsLowPower)
1953       Объявляет — int32 SystemArm64 = 0;
1954       Объявляет — SIZE_T SystemArm64Len = sizeof(SystemArm64);
1955       Вызывает sysctlbyname("hw.optional.arm64", &SystemArm64, &SystemArm64Len, NULL, 0)
1957       Записывает в bSupported значение (SystemArm64 != 0)
1961   Фрагмент с неоднозначным синтаксисом — [ModelName release]
1961   Операция — ;
1964 Возвращает bSupported
```

<a id="sym-1197063"></a>

## FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware::__anon1b388a8d0102

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1938 · function

```
FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware::__anon1b388a8d0102(const FMacModel& Other)
```

Лямбда AST с фрагментами · строки 1938–1938

```
1938 Захват лямбды — [ModelName]
1938 Возвращает (NSOrderedSame == [ModelName caseInsensitiveCompare:Other.Name])
```

<a id="sym-1197064"></a>

## FMacPlatformMiscEx::GetSupportedDisplayMode

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 1968 · function

```
CGDisplayModeRef FMacPlatformMiscEx::GetSupportedDisplayMode(CGDirectDisplayID DisplayID,uint32 Width,uint32 Height)
```

AST · строки 1968–1998

```
1970 Объявляет — CGDisplayModeRef BestMatchingMode = nullptr;
1971 Объявляет — uint32 BestWidth = 0;
1972 Объявляет — uint32 BestHeight = 0;
1974 Объявляет — CFArrayRef AllModes = CGDisplayCopyAllDisplayModes(DisplayID, nullptr);
1975 Если (AllModes)
1977   Объявляет — const int32 NumModes = CFArrayGetCount(AllModes);
1978   Цикл — for (int32 Index = 0; Index < NumModes; Index++)
1980     Объявляет — CGDisplayModeRef Mode = (CGDisplayModeRef)CFArrayGetValueAtIndex(AllModes, Index);
1981     Объявляет — const int32 ModeWidth = (int32)CGDisplayModeGetWidth(Mode);
1982     Объявляет — const int32 ModeHeight = (int32)CGDisplayModeGetHeight(Mode);
1984     Объявляет — const bool bIsEqualOrBetterWidth = FMath::Abs((int32)ModeWidth - (int32)Width) <= FMath::Abs((int32)BestWidth - (int32)Width);
1985     Объявляет — const bool bIsEqualOrBetterHeight = FMath::Abs((int32)ModeHeight - (int32)Height) <= FMath::Abs((int32)BestHeight - (int32)Height);
1986     Если (!BestMatchingMode || (bIsEqualOrBetterWidth && bIsEqualOrBetterHeight))
1988       Записывает в BestWidth значение ModeWidth
1989       Записывает в BestHeight значение ModeHeight
1990       Записывает в BestMatchingMode значение Mode
1993   Записывает в BestMatchingMode значение CGDisplayModeRetain(BestMatchingMode)
1994   Вызывает CFRelease(AllModes)
1997 Возвращает BestMatchingMode
```

<a id="sym-1197065"></a>

## DefaultCrashHandler

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2006 · function

```
void DefaultCrashHandler(FMacCrashContext const & Context)
```

AST · строки 2006–2024

```
2008 Вызывает Context.ReportCrash()
2009 Если (GLog)
2011   Вызывает GLog->Panic()
2013 Если (GWarn)
2015   Вызывает GWarn->Flush()
2017 Если (GError)
2019   Вызывает GError->Flush()
2020   Вызывает GError->HandleError()
2023 Возвращает Context.GenerateCrashInfoAndLaunchReporter()
```

<a id="sym-1197066"></a>

## PlatformCrashHandler

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2033 · function

```
void PlatformCrashHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 2033–2072

```
2036 Вызывает FApplePlatformSymbolication::EnableCoreSymbolication( false )
2038 Объявляет — ECrashContextType Type;
2039 Объявляет — const TCHAR* ErrorMessage;
2040 Объявляет — void* ErrorProgramCounter;
2042 Если (GCrashErrorMessage == nullptr)
2044   Записывает в Type значение ECrashContextType::Crash
2045   Записывает в ErrorMessage значение TEXT("Caught signal")
2046   Записывает в ErrorProgramCounter значение Info->si_addr
2048 Иначе
2050   Записывает в Type значение GCrashErrorType
2051   Записывает в ErrorMessage значение GCrashErrorMessage
2052   Записывает в ErrorProgramCounter значение GCrashErrorProgramCounter
2055 Объявляет — FMacCrashContext* CrashContext = new (GCrashContextMemory) FMacCrashContext(Type, ErrorMessage);
2056 Вызывает CrashContext->InitFromSignal(Signal, Info, Context)
2057 Записывает в CrashContext->ErrorFrame значение ErrorProgramCounter
2060 Вызывает check(GCrashMalloc)
2061 Вызывает GCrashMalloc->Enable(CrashContext, FPlatformTLS::GetCurrentThreadId())
2063 Если (GCrashHandlerPointer)
2065   Вызывает GCrashHandlerPointer(*CrashContext)
2067 Иначе
2070   Вызывает DefaultCrashHandler(*CrashContext)
```

<a id="sym-1197067"></a>

## PLCrashReporterHandler

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2074 · function

```
void PLCrashReporterHandler(siginfo_t * Info,ucontext_t * Uap,void * Context)
```

AST · строки 2074–2105

```
2076 Если (Info->si_signo == SIGUSR2)
2079   Объявляет — extern ANSICHAR* GThreadCallStack;
2080   Объявляет — extern uint64* GThreadBackTrace;
2081   Объявляет — extern SIZE_T GThreadCallStackSize;
2082   Объявляет — extern bool GThreadCallStackInUse;
2083   Объявляет — extern uint32 GThreadBackTraceCount;
2087   Если (FMacApplicationInfo::CrashReporter)
2089     Если (GThreadCallStack)
2091       Вызывает FPlatformStackWalk::StackWalkAndDump(GThreadCallStack, GThreadCallStackSize, 0, FMacApplicationInfo::CrashReporter)
2093     Иначе
2093       Если (GThreadBackTrace)
2095         Записывает в GThreadBackTraceCount значение FPlatformStackWalk::CaptureStackBackTrace(GThreadBackTrace, GThreadCallStackSize, FMacApplicationInfo::CrashReporter)
2099   Записывает в GThreadCallStackInUse значение false
2101 Иначе
2103   Вызывает PlatformCrashHandler((int32)Info->si_signo, Info, Uap)
```

<a id="sym-1197068"></a>

## GracefulTerminationHandler

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2110 · function

```
void GracefulTerminationHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 2110–2134

```
2113 Если (GLog)
2115   Вызывает GLog->Panic()
2117 Если (GWarn)
2119   Вызывает GWarn->Flush()
2121 Если (GError)
2123   Вызывает GError->Flush()
2126 Если ( !IsEngineExitRequested() )
2128   Вызывает RequestEngineExit(TEXT("Mac GracefulTerminationHandler"))
2130 Иначе
2132   Вызывает _Exit(1)
```

<a id="sym-1197069"></a>

## FMacPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2136 · function

```
void FMacPlatformMisc::SetGracefulTerminationHandler()
```

AST · строки 2136–2146

```
2138 Объявляет — struct sigaction Action;
2139 Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
2140 Записывает в Action.sa_sigaction значение GracefulTerminationHandler
2141 Вызывает sigemptyset(&Action.sa_mask)
2142 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
2143 Вызывает sigaction(SIGINT, &Action, NULL)
2144 Вызывает sigaction(SIGTERM, &Action, NULL)
2145 Вызывает sigaction(SIGHUP, &Action, NULL)
```

<a id="sym-1197070"></a>

## FMacPlatformMisc::SetCrashHandler

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2148 · function

```
void FMacPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

AST с фрагментами · строки 2148–2221

```
2150 Операция — SCOPED_AUTORELEASE_POOL
2152 Записывает в GCrashHandlerPointer значение CrashHandler
2154 Объявляет — bool bEnableCustomSignalHandling = true;
2156 Ветка препроцессора — #if !WITH_EDITOR
2157   Объявляет — FString ReportClient = FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("CrashReportClient"), EBuildConfiguration::Development));
2158   Объявляет — char CrashReportClient[PATH_MAX+1];
2159   Вызывает FCStringAnsi::Strncpy(CrashReportClient, TCHAR_TO_UTF8(*ReportClient), PATH_MAX + 1)
2160   Объявляет — struct stat Stat;
2161   Вызывает stat(CrashReportClient, &Stat)
2162   Записывает в bEnableCustomSignalHandling значение (S_ISREG(Stat.st_mode)) && ((Stat.st_mode & S_IXUSR) != 0)
2165 Если (bEnableCustomSignalHandling && !FMacApplicationInfo::CrashReporter && !GCrashMalloc)
2167   Вызывает FPlatformProcess::UserHomeDir()
2171   Записывает в GCrashMalloc значение new FMacMallocCrashHandler( 128 * 1024 * 1024 )
2173   Ветка препроцессора — #if defined(USE_UNTESTED_PL_CRASHREPORTER)
2175     Объявляет — PLCrashReporterConfig* Config = [[[PLCrashReporterConfig alloc] initWithSignalHandlerType: PLCrashReporterSignalHandlerTypeBSD symbolicationStrategy: PLCrashReporterSymbolicationStrategyNone ] autorelease];
2178     Ветка препроцессора — #else
2179       Объявляет — PLCrashReporterConfig* Config = [[[PLCrashReporterConfig alloc] initWithSignalHandlerType: PLCrashReporterSignalHandlerTypeBSD symbolicationStrategy: PLCrashReporterSymbolicationStrategyNone crashReportFolder:FMacApplicationInfo::TemporaryCrashReportFolder().GetNSString()
2182       Операция — crashReportName:FMacApplicationInfo::TemporaryCrashReportName().GetNSString()] autorelease];
2185   Операция — FMacApplicationInfo::CrashReporter
2187   Объявляет — PLCrashReporterCallbacks CrashReportCallback = { .version = 0, .context = nullptr, .handleSignal = PLCrashReporterHandler };
2193   Фрагмент с неоднозначным синтаксисом — [FMacApplicationInfo::CrashReporter setCrashCallbacks: &CrashReportCallback]
2193   Операция — ;
2195   Объявляет — NSError* Error = nil;
2196   Если ([FMacApplicationInfo::CrashReporter enableCrashReporterAndReturnError: &Error]) { /* GMacStackIgnoreDepth = 0; */ }
2200     Операция — else { UE_LOGF(LogMac, Log, "Failed to enable PLCrashReporter: %ls", *FString([Error localizedDescription]) )
2204   Вызывает UE_LOGF(LogMac, Log, "Falling back to native signal handlers.")
2206   Объявляет — struct sigaction Action;
2207   Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
2208   Записывает в Action.sa_sigaction значение PlatformCrashHandler
2209   Вызывает sigemptyset(&Action.sa_mask)
2210   Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
2211   Вызывает sigaction(SIGQUIT, &Action, NULL)
2212   Вызывает sigaction(SIGILL, &Action, NULL)
2213   Вызывает sigaction(SIGEMT, &Action, NULL)
2214   Вызывает sigaction(SIGFPE, &Action, NULL)
2215   Вызывает sigaction(SIGBUS, &Action, NULL)
2216   Вызывает sigaction(SIGSEGV, &Action, NULL)
2217   Вызывает sigaction(SIGSYS, &Action, NULL)
2218   Вызывает sigaction(SIGABRT, &Action, NULL)
```

<a id="sym-1197071"></a>

## FMacCrashContext::FMacCrashContext

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2223 · function

```
FMacCrashContext::FMacCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 2223–2226

```
2224 Инициализирует — : FApplePlatformCrashContext(InType, InErrorMessage)
2225 Пустое тело функции.
```

<a id="sym-1197072"></a>

## FMacCrashContext::CopyMinidump

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2228 · function

```
void FMacCrashContext::CopyMinidump(char const * OutputPath,char const * InputPath) const
```

AST · строки 2228–2247

```
2230 Объявляет — int ReportFile = open(OutputPath, O_CREAT|O_WRONLY, 0766);
2231 Объявляет — int DumpFile = open(InputPath, O_RDONLY, 0766);
2232 Если (ReportFile != -1 && DumpFile != -1)
2234   Объявляет — char Data[PATH_MAX];
2236   Объявляет — int Bytes = 0;
2237   Цикл с условием — while((Bytes = read(DumpFile, Data, PATH_MAX)) > 0)
2239     Вызывает write(ReportFile, Data, Bytes)
2242   Вызывает close(DumpFile)
2243   Вызывает close(ReportFile)
2245   Вызывает unlink(InputPath)
```

<a id="sym-1197073"></a>

## FMacCrashContext::GenerateInfoInFolder

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2249 · function

```
void FMacCrashContext::GenerateInfoInFolder(char const * const InfoFolder) const
```

AST · строки 2249–2405

```
2252 Объявляет — char CrashInfoFolder[PATH_MAX] = {};
2253 Вызывает FCStringAnsi::Strncpy(CrashInfoFolder, InfoFolder, PATH_MAX)
2255 Если (!mkdir(CrashInfoFolder, 0766))
2257   Объявляет — char FilePath[PATH_MAX] = {};
2260   Объявляет — FAdditionalCrashContextParams Params = { .CrashedThreadId = GetCrashedThreadId() };
2264   Вызывает DumpAdditionalContext(*FString(CrashInfoFolder), Params)
2267   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
2268   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/minidump.dmp")
2269   Вызывает ConvertMinidump(FilePath, GMacAppInfo.PLCrashReportPath)
2272   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
2273   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/info.txt")
2274   Объявляет — int ReportFile = open(FilePath, O_CREAT|O_WRONLY, 0766);
2275   Если (ReportFile != -1)
2277     Вызывает WriteUTF16String(ReportFile, TEXT("GameName UE-"))
2278     Вызывает WriteLine(ReportFile, *GMacAppInfo.AppName)
2280     Вызывает WriteUTF16String(ReportFile, TEXT("BuildVersion 1.0."))
2281     Вызывает WriteUTF16String(ReportFile, ItoTCHAR(FEngineVersion::Current().GetChangelist() >> 16, 10))
2282     Вызывает WriteUTF16String(ReportFile, TEXT("."))
2283     Вызывает WriteLine(ReportFile, ItoTCHAR(FEngineVersion::Current().GetChangelist() & 0xffff, 10))
2285     Вызывает WriteUTF16String(ReportFile, TEXT("CommandLine "))
2286     Вызывает WriteLine(ReportFile, *GMacAppInfo.CommandLine)
2288     Вызывает WriteUTF16String(ReportFile, TEXT("BaseDir "))
2289     Вызывает WriteLine(ReportFile, *GMacAppInfo.BranchBaseDir)
2291     Вызывает WriteUTF16String(ReportFile, TEXT("MachineGuid "))
2292     Вызывает WriteLine(ReportFile, *GMacAppInfo.MachineUUID)
2294     Вызывает close(ReportFile)
2298   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
2299   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/" )
2300   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, FGenericCrashContext::CrashContextRuntimeXMLNameA )
2301   Вызывает SerializeAsXML( *FString(FilePath) )
2304   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
2305   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/")
2306   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, (!GMacAppInfo.AppName.IsEmpty() ? GMacAppInfo.AppNameUTF8 : "Unreal"))
2307   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, ".log")
2308   Объявляет — int LogSrc = open(GMacAppInfo.AppLogPath, O_RDONLY);
2309   Объявляет — int LogDst = open(FilePath, O_CREAT|O_WRONLY, 0766);
2311   Объявляет — char Data[PATH_MAX] = {};
2312   Объявляет — int Bytes = 0;
2313   Цикл с условием — while((Bytes = read(LogSrc, Data, PATH_MAX)) > 0)
2315     Вызывает write(LogDst, Data, Bytes)
2319   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
2320   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/")
2321   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, FGenericCrashContext::CrashConfigFileNameA)
2322   Объявляет — int ConfigSrc = open(TCHAR_TO_ANSI(GetCrashConfigFilePath()), O_RDONLY);
2323   Объявляет — int ConfigDst = open(FilePath, O_CREAT | O_WRONLY, 0766);
2325   Цикл с условием — while ((Bytes = read(ConfigSrc, Data, PATH_MAX)) > 0)
2327     Вызывает write(ConfigDst, Data, Bytes)
2330   Вызывает close(ConfigDst)
2331   Вызывает close(ConfigSrc)
2334   Если ( !GMacAppInfo.bIsSandboxed && GIsGPUCrashed && GMacAppInfo.KernelErrorDir )
2336     Объявляет — struct dirent* DirEntry;
2337     Цикл с условием — while((DirEntry = readdir(GMacAppInfo.KernelErrorDir)) != nullptr)
2339       Если (strstr(DirEntry->d_name, ".gpuRestart"))
2341         Вызывает FCStringAnsi::Strncpy(FilePath, "/Library/Logs/DiagnosticReports/", PATH_MAX)
2342         Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, DirEntry->d_name)
2343         Если (access(FilePath, R_OK|F_OK) == 0)
2345           Объявляет — char const* SysLogHeader = "\nAppending GPU Restart Log: ";
2346           Вызывает write(LogDst, SysLogHeader, strlen(SysLogHeader))
2348           Вызывает write(LogDst, FilePath, strlen(FilePath))
2349           Вызывает write(LogDst, "\n", strlen("\n"))
2351           Объявляет — int SysLogSrc = open(FilePath, O_RDONLY);
2352           Цикл с условием — while((Bytes = read(SysLogSrc, Data, PATH_MAX)) > 0)
2354             Вызывает write(LogDst, Data, Bytes)
2356           Вызывает close(SysLogSrc)
2363   Если ( !GMacAppInfo.bIsSandboxed && GMacAppInfo.SystemLogSize >= 0 && access("/var/log/system.log", R_OK|F_OK) == 0 )
2365     Объявляет — char const* SysLogHeader = "\nAppending System Log:\n";
2366     Вызывает write(LogDst, SysLogHeader, strlen(SysLogHeader))
2368     Объявляет — int SysLogSrc = open("/var/log/system.log", O_RDONLY);
2371     Если (lseek(SysLogSrc, GMacAppInfo.SystemLogSize, SEEK_SET) != GMacAppInfo.SystemLogSize)
2373       Вызывает close(SysLogSrc)
2374       Записывает в SysLogSrc значение open("/var/log/system.log", O_RDONLY)
2377     Цикл с условием — while((Bytes = read(SysLogSrc, Data, PATH_MAX)) > 0)
2379       Вызывает write(LogDst, Data, Bytes)
2381     Вызывает close(SysLogSrc)
2384   Вызывает close(LogDst)
2385   Вызывает close(LogSrc)
2389   Если ( access(GMacAppInfo.CrashReportVideo, R_OK|F_OK) == 0 )
2391     Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
2392     Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/")
2393     Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "CrashVideo.avi")
2394     Объявляет — int VideoSrc = open(GMacAppInfo.CrashReportVideo, O_RDONLY);
2395     Объявляет — int VideoDst = open(FilePath, O_CREAT|O_WRONLY, 0766);
2397     Цикл с условием — while((Bytes = read(VideoSrc, Data, PATH_MAX)) > 0)
2399       Вызывает write(VideoDst, Data, Bytes)
2401     Вызывает close(VideoDst)
2402     Вызывает close(VideoSrc)
```

<a id="sym-1197074"></a>

## FMacCrashContext::GenerateInfoAndLaunchCrashReporter

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2407 · function

```
void FMacCrashContext::GenerateInfoAndLaunchCrashReporter(bool IsCrash) const
```

AST · строки 2407–2565

```
2410 Объявляет — bool bCanRunCrashReportClient = FCString::Stristr( *(GMacAppInfo.ExecutableName), TEXT( "CrashReportClient" ) ) == nullptr;
2412 Объявляет — bool bImplicitSend = false;
2413 Если (!UE_EDITOR && GConfig)
2416   Вызывает GConfig->GetBool(TEXT("CrashReportClient"), TEXT("bImplicitSend"), bImplicitSend, GEngineIni)
2419 Объявляет — bool bSendUnattendedBugReports = true;
2420 Если (GConfig)
2422   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), bSendUnattendedBugReports, GEditorSettingsIni)
2425 Объявляет — bool bSendUsageData = true;
2426 Если (GConfig)
2428   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.AnalyticsPrivacySettings"), TEXT("bSendUsageData"), bSendUsageData, GEditorSettingsIni)
2433 Если (BuildSettings::IsLicenseeVersion() && !UE_EDITOR)
2436   Записывает в bSendUnattendedBugReports значение false
2437   Записывает в bSendUsageData значение false
2441 Объявляет — const bool bUnattended = GMacAppInfo.bIsUnattended || (!IsCrash && !IsInteractiveEnsureMode()) || IsRunningDedicatedServer();
2442 Если (bUnattended && !bSendUnattendedBugReports)
2444   Записывает в bCanRunCrashReportClient значение false
2447 Если (bCanRunCrashReportClient)
2450   Объявляет — FString CrashInfoFolder = FString::Printf(TEXT("%s/%s-UE-%s-pid-%d-%s"), UTF8_TO_TCHAR(GMacAppInfo.CrashReportPath), IsCrash ? TEXT("CrashReport") : TEXT("EnsureReport"), UTF8_TO_TCHAR(GMacAppInfo.AppNameUTF8), (int32)getpid(), *GMacAppInfo.RunUUID.ToString());
2453   Объявляет — auto CrashInfoFolderUTF8 = TStringConversion<FTCHARToUTF8_Convert>(*CrashInfoFolder);
2455   Вызывает CaptureAllThreadContext(0)
2456   Вызывает GenerateInfoInFolder(CrashInfoFolderUTF8.Get())
2458   Обновляет CrashInfoFolder операцией += с TEXT("/")
2460   Объявляет — pid_t CrcPID;
2461   Объявляет — int32 Status = -1;
2462   Объявляет — const char *Argv[16] = { NULL };
2463   Объявляет — int32 Argc = 0;
2465   Записывает в Argv[Argc++] значение "CrashReportClient"
2466   Записывает в Argv[Argc++] значение CrashInfoFolderUTF8.Get()
2468   Если (IsCrash)
2470     Если (bImplicitSend)
2472       Записывает в Argv[Argc++] значение "-Unattended"
2473       Записывает в Argv[Argc++] значение "-ImplicitSend"
2475     Иначе
2475       Если (GMacAppInfo.bIsUnattended)
2477         Записывает в Argv[Argc++] значение "-Unattended"
2479       Иначе
2481         Если (!bSendUsageData)
2483           Записывает в Argv[Argc++] значение "-NoAnalytics"
2487   Иначе
2489     Если (!IsInteractiveEnsureMode())
2491       Записывает в Argv[Argc++] значение "-Unattended"
2493     Если (!bSendUsageData)
2495       Записывает в Argv[Argc++] значение "-NoAnalytics"
2502   Объявляет — struct stat Stat;
2503   Вызывает stat(GMacAppInfo.CrashReportClient, &Stat)
2504   Если (!S_ISREG(Stat.st_mode))
2506     Вызывает UE_LOGF(LogMac, Error, "Unable to locate CrashReporterClient: %ls", UTF8_TO_TCHAR(GMacAppInfo.CrashReportClient))
2508   Иначе
2508     Если ((Stat.st_mode & S_IXUSR) == 0)
2510       Вызывает UE_LOGF(LogMac, Error, "Unable to execute CrashReporterClient, please run: chmod u+x %ls", UTF8_TO_TCHAR(GMacAppInfo.CrashReportClient))
2512     Иначе
2514       Объявляет — posix_spawn_file_actions_t FileActions;
2515       Вызывает posix_spawn_file_actions_init(&FileActions)
2517       Объявляет — posix_spawnattr_t SpawnAttr;
2518       Вызывает posix_spawnattr_init(&SpawnAttr)
2521       Объявляет — uint16 SpawnFlags = POSIX_SPAWN_SETPGROUP;
2522       Вызывает posix_spawnattr_setflags(&SpawnAttr, SpawnFlags)
2525       Объявляет — extern char **environ;
2528       Записывает в Status значение posix_spawn(&CrcPID, GMacAppInfo.CrashReportClient, &FileActions, &SpawnAttr, (char *const *)Argv, environ)
2530       Вызывает posix_spawn_file_actions_destroy(&FileActions)
2531       Вызывает posix_spawnattr_destroy(&SpawnAttr)
2533       Если (Status != 0)
2535         Вызывает UE_LOGF(LogMac, Error, "FMacPlatformMisc::GenerateCrashInfoAndLaunchReporter: posix_spawn() failed (%d, %ls)", Status, UTF8_TO_TCHAR(strerror(Status)))
2540 Если (IsCrash)
2544   Если (GMacAppInfo.bIsSandboxed)
2546     Объявляет — struct sigaction Action;
2547     Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
2548     Записывает в Action.sa_handler значение SIG_DFL
2549     Вызывает sigemptyset(&Action.sa_mask)
2550     Вызывает sigaction(SIGQUIT, &Action, NULL)
2551     Вызывает sigaction(SIGILL, &Action, NULL)
2552     Вызывает sigaction(SIGEMT, &Action, NULL)
2553     Вызывает sigaction(SIGFPE, &Action, NULL)
2554     Вызывает sigaction(SIGBUS, &Action, NULL)
2555     Вызывает sigaction(SIGSEGV, &Action, NULL)
2556     Вызывает sigaction(SIGSYS, &Action, NULL)
2557     Вызывает sigaction(SIGABRT, &Action, NULL)
2558     Вызывает sigaction(SIGTRAP, &Action, NULL)
2560     Вызывает raise(Signal)
2563   Вызывает _Exit(1)
```

<a id="sym-1197075"></a>

## FMacCrashContext::GenerateCrashInfoAndLaunchReporter

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2567 · function

```
void FMacCrashContext::GenerateCrashInfoAndLaunchReporter() const
```

Передаёт управление GenerateInfoAndLaunchCrashReporter с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 2567–2570

```
2569 Вызывает GenerateInfoAndLaunchCrashReporter(true)
```

<a id="sym-1197076"></a>

## FMacCrashContext::GenerateEnsureInfoAndLaunchReporter

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2572 · function

```
void FMacCrashContext::GenerateEnsureInfoAndLaunchReporter() const
```

Передаёт управление GenerateInfoAndLaunchCrashReporter с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2572–2575

```
2574 Вызывает GenerateInfoAndLaunchCrashReporter(false)
```

<a id="sym-1197077"></a>

## FMacCrashContext::AddThreadContext

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2579 · function

```
void FMacCrashContext::AddThreadContext(uint32 ThreadIdEnteredOn,uint32 ThreadId,const FString & ThreadName,const TArray<FCrashStackFrame> & PortableCallStack) const
```

AST с фрагментами · строки 2579–2612

```
2585 Обновляет AllThreadContexts операцией += с TEXT("<Thread>")
2587 Обновляет AllThreadContexts операцией += с TEXT("<CallStack>")
2589 Объявляет — int32 MaxModuleNameLen = 0;
2590 Перебор — for (const FCrashStackFrame& StFrame : PortableCallStack)
2592   Записывает в MaxModuleNameLen значение FMath::Max(MaxModuleNameLen, StFrame.ModuleName.Len())
2595 Объявляет — FString CallstackStr;
2596 Перебор — for (const FCrashStackFrame& StFrame : PortableCallStack)
2598   Обновляет CallstackStr операцией += с FString::Printf(TEXT("%-*s 0x%016llx + %-16llx"), MaxModuleNameLen + 1, *StFrame.ModuleName, StFrame.BaseAddress, StFrame.Offset)
2599   Обновляет CallstackStr операцией += с LINE_TERMINATOR
2601 Вызывает AppendEscapedXMLString(AllThreadContexts, *CallstackStr)
2602 Обновляет AllThreadContexts операцией += с TEXT("</CallStack>")
2602 Операция — LINE_TERMINATOR
2605 Обновляет AllThreadContexts операцией += с FString::Printf(TEXT("<IsCrashed>%s</IsCrashed>") LINE_TERMINATOR, (ThreadId == ThreadIdEnteredOn) ? TEXT("true") : TEXT("false"))
2607 Обновляет AllThreadContexts операцией += с TEXT("<Registers></Registers>")
2607 Операция — LINE_TERMINATOR
2608 Обновляет AllThreadContexts операцией += с FString::Printf(TEXT("<ThreadID>%d</ThreadID>") LINE_TERMINATOR, ThreadId)
2609 Обновляет AllThreadContexts операцией += с FString::Printf(TEXT("<ThreadName>%s</ThreadName>") LINE_TERMINATOR, *ThreadName)
2610 Обновляет AllThreadContexts операцией += с TEXT("</Thread>")
2611 Обновляет AllThreadContexts операцией += с LINE_TERMINATOR
```

<a id="sym-1197078"></a>

## FMacCrashContext::CaptureAllThreadContext

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2614 · function

```
void FMacCrashContext::CaptureAllThreadContext(uint32 ThreadIdEnteredOn) const
```

AST · строки 2614–2638

```
2616 Объявляет — TArray<typename FThreadManager::FThreadStackBackTrace> StackTraces;
2617 Вызывает FThreadManager::Get().GetAllThreadStackBackTraces(StackTraces)
2619 Цикл — for (int32 Idx = 0; Idx < StackTraces.Num(); ++Idx)
2621   Объявляет — const FThreadManager::FThreadStackBackTrace& ThreadStTrace = StackTraces[Idx];
2622   Объявляет — const uint32 ThreadId = ThreadStTrace.ThreadId;
2623   Объявляет — const FString& ThreadName = ThreadStTrace.ThreadName;
2625   Если (Idx == 0)
2628     Вызывает AddThreadContext(ThreadId, ThreadId, ThreadName, CallStack)
2630   Иначе
2632     Объявляет — TArray<FCrashStackFrame> PortableStack;
2633     Вызывает GetPortableCallStack(ThreadStTrace.ProgramCounters.GetData(), ThreadStTrace.ProgramCounters.Num(), PortableStack)
2635     Вызывает AddThreadContext(ThreadIdEnteredOn, ThreadId, ThreadName, PortableStack)
```

<a id="sym-1197079"></a>

## FMacCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2640 · function

```
bool FMacCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

AST · строки 2640–2645

```
2642 Записывает в OutStr значение AllThreadContexts
2643 Записывает в AllThreadContexts значение TEXT("")
2644 Возвращает !OutStr.IsEmpty()
```

<a id="sym-1197080"></a>

## ReportAssert

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2647 · function

```
void ReportAssert(const TCHAR * ErrorMessage,void * ErrorProgramCounter)
```

AST · строки 2647–2653

```
2649 Записывает в GCrashErrorMessage значение ErrorMessage
2650 Записывает в GCrashErrorProgramCounter значение ErrorProgramCounter
2651 Записывает в GCrashErrorType значение ECrashContextType::Assert
2652 Вызывает FPlatformMisc::RaiseException(1)
```

<a id="sym-1197081"></a>

## ReportGPUCrash

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2655 · function

```
void ReportGPUCrash(const TCHAR * ErrorMessage,void * ErrorProgramCounter)
```

AST · строки 2655–2666

```
2657 Если (ErrorProgramCounter == nullptr)
2659   Записывает в ErrorProgramCounter значение PLATFORM_RETURN_ADDRESS()
2662 Записывает в GCrashErrorMessage значение ErrorMessage
2663 Записывает в GCrashErrorProgramCounter значение ErrorProgramCounter
2664 Записывает в GCrashErrorType значение ECrashContextType::GPUCrash
2665 Вызывает FPlatformMisc::RaiseException(1)
```

<a id="sym-1197082"></a>

## ReportEnsure

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2671 · function

```
void ReportEnsure(const TCHAR * ErrorMessage,void * ErrorProgramCounter)
```

AST · строки 2671–2699

```
2674 Вызывает EnsureLock.Lock()
2676 Если ( bReentranceGuard )
2678   Вызывает EnsureLock.Unlock()
2679   Завершает вызов без значения
2682 Записывает в bReentranceGuard значение true
2684 Если (FMacApplicationInfo::CrashReporter != nil)
2686   Объявляет — siginfo_t Signal;
2687   Записывает в Signal.si_signo значение SIGTRAP
2688   Записывает в Signal.si_code значение TRAP_TRACE
2689   Записывает в Signal.si_addr значение ErrorProgramCounter
2691   Объявляет — FMacCrashContext EnsureContext(ECrashContextType::Ensure, ErrorMessage);
2692   Вызывает EnsureContext.InitFromSignal(SIGTRAP, &Signal, nullptr)
2693   Записывает в EnsureContext.ErrorFrame значение ErrorProgramCounter
2694   Вызывает EnsureContext.GenerateEnsureInfoAndLaunchReporter()
2697 Записывает в bReentranceGuard значение false
2698 Вызывает EnsureLock.Unlock()
```

<a id="sym-1197083"></a>

## ReportHang

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2701 · function

```
void ReportHang(const TCHAR * ErrorMessage,const uint64 * StackFrames,int32 NumStackFrames,uint32 HungThreadId)
```

AST · строки 2701–2721

```
2703 Вызывает EnsureLock.Lock()
2704 Если (!bReentranceGuard && FMacApplicationInfo::CrashReporter != nil)
2706   Записывает в bReentranceGuard значение true
2708   Объявляет — FMacCrashContext EnsureContext(ECrashContextType::Hang, ErrorMessage);
2709   Вызывает EnsureContext.SetPortableCallStack(StackFrames, NumStackFrames)
2711   Если (CVarMacPlatformDumpAllThreadsOnHang.AsVariable()->GetInt())
2713     Вызывает EnsureContext.CaptureAllThreadContext(HungThreadId)
2716   Вызывает EnsureContext.GenerateEnsureInfoAndLaunchReporter()
2718   Записывает в bReentranceGuard значение false
2720 Вызывает EnsureLock.Unlock()
```

<a id="sym-1197084"></a>

## FMacPlatformMisc::HasPlatformFeature

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2725 · function

```
bool FMacPlatformMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

AST с фрагментами · строки 2725–2785

```
2727 Если (FCString::Stricmp(FeatureName, TEXT("Metal")) == 0)
2729   Ветка препроцессора — #if PLATFORM_MAC_ARM64
2730     Возвращает true
2731     Ветка препроцессора — #else
2732       Объявляет — static bool bHasCheckedForMetal = false;
2733       Объявляет — static bool bHasMetal = false;
2735       Если (!bHasCheckedForMetal)
2737         Записывает в bHasCheckedForMetal значение true
2738         Если (FModuleManager::Get().ModuleExists(TEXT("MetalRHI")))
2741           Объявляет — void* DLLHandle = FPlatformProcess::GetDllHandle(TEXT("/System/Library/Frameworks/Metal.framework/Metal"));
2742           Если (DLLHandle)
2744             Объявляет — TArray<FMacGPUDescriptor> const& GPUs = FPlatformMisc::GetGPUDescriptors();
2746             Если (GPUs.Num() > 0)
2748               Перебор — for (FMacGPUDescriptor const& GPU : GPUs)
2750                 Объявляет — NSString* GPUName = [GPU.GPUName length] > 0 ? GPU.GPUName : @"Unnamed GPU";
2751                 Объявляет — NSString* GPUMetalBundle = [GPU.GPUMetalBundle length] > 0 ? GPU.GPUMetalBundle : @"null";
2753                 Вызывает UE_LOGF(LogMac, Display, "Checking GPU: %ls (MetalBundle: %ls)", *FString(GPUName), *FString(GPUMetalBundle))
2755                 Если ([GPU.GPUMetalBundle length] > 0)
2757                   Записывает в bHasMetal значение true
2758                   Выходит из ближайшего цикла или switch — break;
2762             Иначе
2764               Вызывает UE_LOGF(LogMac, Error, "No GPUs found!")
2767             Вызывает FPlatformProcess::FreeDllHandle(DLLHandle)
2769           Иначе
2771             Вызывает UE_LOGF(LogMac, Error, "Could not get handle to Metal.Framework")
2774         Иначе
2776           Вызывает UE_LOGF(LogMac, Error, "No MetalRHI Module")
2780       Возвращает bHasMetal
2784 Возвращает FGenericPlatformMisc::HasPlatformFeature(FeatureName)
```

<a id="sym-1197085"></a>

## GetMacGPUStat

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2898 · function

```
T GetMacGPUStat(TMap<FString,float> const & Stats,FString StatName)
```

AST · строки 2898–2906

```
2900 Объявляет — T Result = (T)0;
2901 Если (Stats.Contains(StatName))
2903   Записывает в Result значение (T)Stats.FindRef(StatName)
2905 Возвращает Result
```

<a id="sym-1197086"></a>

## FMacPlatformMisc::UpdateDriverMonitorStatistics

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 2908 · function

```
void FMacPlatformMisc::UpdateDriverMonitorStatistics(int32 DeviceIndex)
```

AST · строки 2908–3187

```
2910 Если (DeviceIndex >= 0)
2912   Объявляет — TArray<FMacGPUDescriptor> const& GPUs = FPlatformMisc::GetGPUDescriptors();
2913   Если (DeviceIndex < GPUs.Num())
2915     Объявляет — FMacGPUDescriptor const& GPU = GPUs[DeviceIndex];
2916     Объявляет — TMap<FString, float> Stats = GPU.GetPerformanceStatistics();
2918     Объявляет — float DeviceUtil = GetMacGPUStat<float>(Stats, TEXT("Device Utilization %"));
2919     Вызывает SET_FLOAT_STAT(STAT_DriverMonitorDeviceUtilisation, DeviceUtil)
2921     Записывает в DeviceUtil значение GetMacGPUStat<float>(Stats, TEXT("Device Utilization % at cur p-state"))
2922     Вызывает SET_FLOAT_STAT(STAT_DM_I_DeviceUtilisationAtPState, DeviceUtil)
2924     Записывает в DeviceUtil значение GetMacGPUStat<float>(Stats, TEXT("Device Unit 0 Utilization %"))
2925     Вызывает SET_FLOAT_STAT(STAT_DM_I_Device0Utilisation, DeviceUtil)
2927     Записывает в DeviceUtil значение GetMacGPUStat<float>(Stats, TEXT("Device Unit 1 Utilization %"))
2928     Вызывает SET_FLOAT_STAT(STAT_DM_I_Device1Utilisation, DeviceUtil)
2930     Записывает в DeviceUtil значение GetMacGPUStat<float>(Stats, TEXT("Device Unit 2 Utilization %"))
2931     Вызывает SET_FLOAT_STAT(STAT_DM_I_Device2Utilisation, DeviceUtil)
2933     Записывает в DeviceUtil значение GetMacGPUStat<float>(Stats, TEXT("Device Unit 3 Utilization %"))
2934     Вызывает SET_FLOAT_STAT(STAT_DM_I_Device3Utilisation, DeviceUtil)
2936     Объявляет — int64 Memory = GetMacGPUStat<int64>(Stats, TEXT("vramUsedBytes"));
2937     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorVRAMUsedBytes, Memory)
2939     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("vramFreeBytes"))
2940     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorVRAMFreeBytes, Memory)
2942     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("vramLargestFreeBytes"))
2943     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorVRAMLargestFreeBytes, Memory)
2945     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("inUseVidMemoryBytes"))
2946     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorInUseVidMemBytes, Memory)
2948     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("inUseSysMemoryBytes"))
2949     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorInUseSysMemBytes, Memory)
2951     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("gartSizeBytes"))
2952     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorgartSizeBytes, Memory)
2954     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("gartFreeBytes"))
2955     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorgartFreeBytes, Memory)
2957     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("gartUsedBytes"))
2958     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorgartUsedBytes, Memory)
2960     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("gartMapInBytesPerSample"))
2961     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorgartMapInBytesPerSample, Memory)
2963     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("gartMapOutBytesPerSample"))
2964     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorgartMapOutBytesPerSample, Memory)
2966     Объявляет — int64 Cycles = GetMacGPUStat<int64>(Stats, TEXT("hardwareWaitTime"));
2967     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitForGPU, Cycles)
2969     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("hardwareSubmitWaitTime"))
2970     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToSubmit, Cycles)
2972     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("surfaceReadLockIdleWaitTime"))
2973     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToSurfaceRead, Cycles)
2975     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("surfaceCopyOutWaitTime"))
2976     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToSurfacePageOff, Cycles)
2978     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("surfaceCopyInWaitTime"))
2979     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToSurfacePageOn, Cycles)
2981     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("freeSurfaceBackingWaitTime"))
2982     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToReclaimSurfaceGART, Cycles)
2984     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("vramEvictionWaitTime"))
2985     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToVRAMEvict, Cycles)
2987     Записывает в Cycles значение GetMacGPUStat<int64>(Stats, TEXT("freeDataBufferWaitTime"))
2988     Вызывает SET_CYCLE_COUNTER(STAT_DriverMonitorCPUWaitToFreeDataBuffer, Cycles)
2990     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("texturePageOutBytes"))
2991     Вызывает SET_MEMORY_STAT(STAT_DriverMonitortexturePageOutBytes, Memory)
2993     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("textureReadOutBytes"))
2994     Вызывает SET_MEMORY_STAT(STAT_DriverMonitortextureReadOutBytes, Memory)
2996     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("textureVolunteerUnloadBytes"))
2997     Вызывает SET_MEMORY_STAT(STAT_DriverMonitortextureVolunteerUnloadBytes, Memory)
2999     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("agpTextureCreationBytes"))
3000     Вызывает SET_MEMORY_STAT(STAT_DriverMonitoragpTextureCreationBytes, Memory)
3002     Объявляет — uint32 Dword = GetMacGPUStat<int32>(Stats, TEXT("agpTextureCreationCount"));
3003     Вызывает SET_DWORD_STAT(STAT_DriverMonitoragpTextureCreationCount, Dword)
3005     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("agprefTextureCreationBytes"))
3006     Вызывает SET_MEMORY_STAT(STAT_DriverMonitoragprefTextureCreationBytes, Memory)
3008     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("agprefTextureCreationCount"))
3009     Вызывает SET_DWORD_STAT(STAT_DriverMonitoragprefTextureCreationCount, Dword)
3011     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("ioSurfacePageInBytes"))
3012     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorioSurfacePageInBytes, Memory)
3014     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("ioSurfacePageOutBytes"))
3015     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorioSurfacePageOutBytes, Memory)
3017     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("ioSurfaceReadOutBytes"))
3018     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorioSurfaceReadOutBytes, Memory)
3020     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("iosurfaceTextureCreationBytes"))
3021     Вызывает SET_MEMORY_STAT(STAT_DriverMonitoriosurfaceTextureCreationBytes, Memory)
3023     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("iosurfaceTextureCreationCount"))
3024     Вызывает SET_DWORD_STAT(STAT_DriverMonitoriosurfaceTextureCreationCount, Dword)
3026     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("oolTextureCreationBytes"))
3027     Вызывает SET_MEMORY_STAT(STAT_DriverMonitoroolTextureCreationBytes, Memory)
3029     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("oolTexturePageInBytes"))
3030     Вызывает SET_MEMORY_STAT(STAT_DriverMonitoroolTexturePageInBytes, Memory)
3032     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("oolTextureCreationCount"))
3033     Вызывает SET_DWORD_STAT(STAT_DriverMonitoroolTextureCreationCount, Dword)
3035     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("orphanedNonReusableSysMemoryBytes"))
3036     Вызывает SET_MEMORY_STAT(STAT_DriverMonitororphanedNonReusableSysMemoryBytes, Memory)
3038     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("orphanedNonReusableSysMemoryCount"))
3039     Вызывает SET_DWORD_STAT(STAT_DriverMonitororphanedNonReusableSysMemoryCount, Dword)
3041     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("orphanedReusableSysMemoryBytes"))
3042     Вызывает SET_MEMORY_STAT(STAT_DriverMonitororphanedReusableSysMemoryBytes, Memory)
3044     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("orphanedReusableSysMemoryCount"))
3045     Вызывает SET_DWORD_STAT(STAT_DriverMonitororphanedReusableSysMemoryCount, Dword)
3047     Объявляет — float HitRate = GetMacGPUStat<float>(Stats, TEXT("orphanedReusableSysMemoryHitRate"));
3048     Вызывает SET_FLOAT_STAT(STAT_DriverMonitororphanedReusableSysMemoryHitRate, HitRate)
3050     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("orphanedNonReusableVidMemoryBytes"))
3051     Вызывает SET_MEMORY_STAT(STAT_DriverMonitororphanedNonReusableVidMemoryBytes, Memory)
3053     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("orphanedNonReusableVidMemoryCount"))
3054     Вызывает SET_DWORD_STAT(STAT_DriverMonitororphanedNonReusableVidMemoryCount, Dword)
3056     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("orphanedReusableVidMemoryBytes"))
3057     Вызывает SET_MEMORY_STAT(STAT_DriverMonitororphanedReusableVidMemoryBytes, Memory)
3059     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("orphanedReusableVidMemoryCount"))
3060     Вызывает SET_DWORD_STAT(STAT_DriverMonitororphanedReusableVidMemoryCount, Dword)
3062     Записывает в HitRate значение GetMacGPUStat<float>(Stats, TEXT("orphanedReusableVidMemoryHitRate"))
3063     Вызывает SET_FLOAT_STAT(STAT_DriverMonitororphanedReusableVidMemoryHitRate, HitRate)
3065     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("stdTextureCreationBytes"))
3066     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorstdTextureCreationBytes, Memory)
3068     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("stdTextureCreationCount"))
3069     Вызывает SET_DWORD_STAT(STAT_DriverMonitorstdTextureCreationCount, Dword)
3071     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("stdTexturePageInBytes"))
3072     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorstdTexturePageInBytes, Memory)
3074     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("surfaceBufferPageInBytes"))
3075     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorsurfaceBufferPageInBytes, Memory)
3077     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("surfaceBufferPageOutBytes"))
3078     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorsurfaceBufferPageOutBytes, Memory)
3080     Записывает в Memory значение GetMacGPUStat<int64>(Stats, TEXT("surfaceBufferReadOutBytes"))
3081     Вызывает SET_MEMORY_STAT(STAT_DriverMonitorsurfaceBufferReadOutBytes, Memory)
3083     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("surfaceTextureCreationCount"))
3084     Вызывает SET_DWORD_STAT(STAT_DriverMonitorsurfaceTextureCreationCount, Dword)
3086     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("surfaceCount"))
3087     Вызывает SET_DWORD_STAT(STAT_DriverMonitorSurfaceCount, Dword)
3089     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("textureCount"))
3090     Вызывает SET_DWORD_STAT(STAT_DriverMonitorTextureCount, Dword)
3092     Записывает в HitRate значение GetMacGPUStat<float>(Stats, TEXT("GPU Core Utilization"))
3093     Вызывает SET_FLOAT_STAT(STAT_DM_NV_GPUCoreUtilization, HitRate)
3095     Записывает в HitRate значение GetMacGPUStat<float>(Stats, TEXT("GPU Memory Utilization"))
3096     Вызывает SET_FLOAT_STAT(STAT_DM_NV_GPUMemoryUtilization, HitRate)
3098     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel C0 | Commands Completed"))
3099     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelC0Complete, Dword)
3101     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel C0 | Commands Submitted"))
3102     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelC0Submit, Dword)
3104     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel C1 | Commands Completed"))
3105     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelC1Complete, Dword)
3107     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel C1 | Commands Submitted"))
3108     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelC1Submit, Dword)
3110     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel DMA0 | Commands Completed"))
3111     Если (!Dword)
3113       Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel sDMA0 | Commands Completed"))
3115     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelDMA0Complete, Dword)
3117     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel DMA0 | Commands Submitted"))
3118     Если (!Dword)
3120       Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel sDMA0 | Commands Submitted"))
3122     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelDMA0Submit, Dword)
3124     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel DMA1 | Commands Completed"))
3125     Если (!Dword)
3127       Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel sDMA1 | Commands Completed"))
3129     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelDMA1Complete, Dword)
3131     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel DMA1 | Commands Submitted"))
3132     Если (!Dword)
3134       Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel sDMA1 | Commands Submitted"))
3136     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelDMA1Submit, Dword)
3138     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel GFX | Commands Completed"))
3139     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelGFXComplete, Dword)
3141     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel GFX | Commands Submitted"))
3142     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelGFXSubmit, Dword)
3144     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel SPU | Commands Completed"))
3145     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelSPUComplete, Dword)
3147     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel SPU | Commands Submitted"))
3148     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelSPUSubmit, Dword)
3150     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel UVD | Commands Completed"))
3151     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelUVDComplete, Dword)
3153     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel UVD | Commands Submitted"))
3154     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelUVDSubmit, Dword)
3156     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel VCE | Commands Completed"))
3157     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelVCEComplete, Dword)
3159     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel VCE | Commands Submitted"))
3160     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelVCESubmit, Dword)
3162     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel VCELLQ | Commands Completed"))
3163     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelVCELLQComplete, Dword)
3165     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel VCELLQ | Commands Submitted"))
3166     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelVCELLQSubmit, Dword)
3168     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel KIQ | Commands Completed"))
3169     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelKIQComplete, Dword)
3171     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel KIQ | Commands Submitted"))
3172     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelKIQSubmit, Dword)
3174     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel SAMU GPCOM | Commands Completed"))
3175     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelSAMUGPUCOMComplete, Dword)
3177     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel SAMU GPCOM | Commands Submitted"))
3178     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelSAMUGPUCOMSubmit, Dword)
3180     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel SAMU RBI | Commands Completed"))
3181     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelSAMURBIComplete, Dword)
3183     Записывает в Dword значение GetMacGPUStat<int32>(Stats, TEXT("HWChannel SAMU RBI | Commands Submitted"))
3184     Вызывает SET_DWORD_STAT(STAT_DM_AMD_HWChannelSAMURBISubmit, Dword)
```

<a id="sym-1197087"></a>

## FMacPlatformMisc::GetDefaultStackSize

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 3189 · function

```
int FMacPlatformMisc::GetDefaultStackSize()
```

AST · строки 3189–3197

```
3192 Ветка препроцессора — #if __has_feature(thread_sanitizer)
3193   Возвращает 20 * 1024 * 1024
3194   Ветка препроцессора — #else
3195     Возвращает 4 * 1024 * 1024
```

<a id="sym-1197088"></a>

## FMacPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 3199 · function

```
IPlatformChunkInstall * FMacPlatformMisc::GetPlatformChunkInstall()
```

AST · строки 3199–3231

```
3201 Объявляет — static IPlatformChunkInstall* ChunkInstall = nullptr;
3202 Объявляет — static bool bIniChecked = false;
3203 Если (!ChunkInstall || !bIniChecked)
3205   Объявляет — IPlatformChunkInstallModule* PlatformChunkInstallModule = nullptr;
3206   Если (!GEngineIni.IsEmpty())
3208     Объявляет — FString InstallModule;
3209     Вызывает GConfig->GetString(TEXT("StreamingInstall"), TEXT("DefaultProviderName"), InstallModule, GEngineIni)
3210     Объявляет — FModuleStatus Status;
3211     Если (FModuleManager::Get().QueryModule(*InstallModule, Status))
3213       Записывает в PlatformChunkInstallModule значение FModuleManager::LoadModulePtr<IPlatformChunkInstallModule>(*InstallModule)
3214       Если (PlatformChunkInstallModule != nullptr)
3217         Записывает в ChunkInstall значение PlatformChunkInstallModule->GetPlatformChunkInstall()
3220     Записывает в bIniChecked значение true
3223   Если (PlatformChunkInstallModule == nullptr)
3226     Записывает в ChunkInstall значение FGenericPlatformMisc::GetPlatformChunkInstall()
3230 Возвращает ChunkInstall
```

<a id="sym-1197089"></a>

## UE::FMacSystemWideMutex::FMacSystemWideMutex

Source/Runtime/Core/Private/Mac/MacPlatformMutex.cpp, строка 18 · function

```
UE::FMacSystemWideMutex::FMacSystemWideMutex(const FString & InName,FTimespan InTimeout)
```

AST · строки 18–59

```
20 Вызывает check(InName.Len() > 0)
21 Вызывает check(InTimeout >= FTimespan::Zero())
22 Вызывает check(InTimeout.GetTotalSeconds() < (double)FLT_MAX)
24 Объявляет — FString SanitizedName(InName);
25 Вызывает FGenericPlatformMisc::SanitizeSystemWideMutexName(SanitizedName)
26 Объявляет — const FString LockPath = FString(FPlatformProcess::ApplicationSettingsDir()) / SanitizedName;
27 Записывает в FileHandle значение -1
29 Объявляет — double ExpireTimeSecs = FPlatformTime::Seconds() + InTimeout.GetTotalSeconds();
30 Цикл с условием — while (true)
32   Если (FileHandle == -1)
35     Записывает в FileHandle значение open(TCHAR_TO_UTF8(*LockPath), O_CREAT | O_WRONLY | O_NONBLOCK, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP | S_IROTH | S_IWOTH)
39   Если (FileHandle != -1 && flock(FileHandle, LOCK_EX | LOCK_NB) == 0)
41     Завершает вызов без значения
45   Если (InTimeout == FTimespan::Zero() || FPlatformTime::Seconds() > ExpireTimeSecs)
47     Если (FileHandle != -1)
49       Вызывает close(FileHandle)
50       Записывает в FileHandle значение -1
52     Завершает вызов без значения
56   Объявляет — const float RetrySeconds = FMath::Min((float)InTimeout.GetTotalSeconds(), 0.25f);
57   Вызывает FPlatformProcess::Sleep(RetrySeconds)
```

<a id="sym-1197090"></a>

## UE::FMacSystemWideMutex::~FMacSystemWideMutex

Source/Runtime/Core/Private/Mac/MacPlatformMutex.cpp, строка 61 · function

```
UE::FMacSystemWideMutex::~FMacSystemWideMutex()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Release()
```

<a id="sym-1197091"></a>

## UE::FMacSystemWideMutex::IsValid

Source/Runtime/Core/Private/Mac/MacPlatformMutex.cpp, строка 66 · function

```
bool UE::FMacSystemWideMutex::IsValid() const
```

Результат определяет оператор != для левого операнда FileHandle и правого операнда -1.

AST · строки 66–69

```
68 Возвращает FileHandle != -1
```

<a id="sym-1197092"></a>

## UE::FMacSystemWideMutex::Release

Source/Runtime/Core/Private/Mac/MacPlatformMutex.cpp, строка 71 · function

```
void UE::FMacSystemWideMutex::Release()
```

AST · строки 71–79

```
73 Если (IsValid())
75   Вызывает flock(FileHandle, LOCK_UN)
76   Вызывает close(FileHandle)
77   Записывает в FileHandle значение -1
```

<a id="sym-1197093"></a>

## FMacPlatformOutputDevices::GetEventLog

Source/Runtime/Core/Private/Mac/MacPlatformOutputDevices.cpp, строка 6 · function

```
class:FOutputDevice * FMacPlatformOutputDevices::GetEventLog()
```

AST · строки 6–9

```
8 Возвращает NULL
```

<a id="sym-1197094"></a>

## FMacPlatformOutputDevices::GetError

Source/Runtime/Core/Private/Mac/MacPlatformOutputDevices.cpp, строка 11 · function

```
FOutputDeviceError * FMacPlatformOutputDevices::GetError()
```

AST · строки 11–15

```
13 Объявляет — static FMacErrorOutputDevice Singleton;
14 Возвращает &Singleton
```

<a id="sym-1197095"></a>

## GetDllHandleImpl

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 39 · function

```
void * GetDllHandleImpl(NSString * DylibPath,NSString * ExecutableFolder)
```

AST с фрагментами · строки 39–72

```
41 Операция — SCOPED_AUTORELEASE_POOL
44 Объявляет — void* Handle = dlopen([DylibPath fileSystemRepresentation], RTLD_NOLOAD | RTLD_LAZY | RTLD_LOCAL);
45 Если (!Handle)
48   Объявляет — NSString* DylibName;
49   Если ([DylibPath hasPrefix:ExecutableFolder]) { DylibName = [DylibPath substringFromIndex:[ExecutableFolder length] + 1]; }
53     Операция — else { DylibName = [DylibPath lastPathComponent]; } Handle = dlopen([[@"@rpath" stringByAppendingPathComponent:DylibName] fileSystemRepresentation], RTLD_NOLOAD | RTLD_LAZY | RTLD_GLOBAL)
60 Если (!Handle)
63   Записывает в Handle значение dlopen([DylibPath fileSystemRepresentation], RTLD_LAZY | RTLD_GLOBAL)
66 Если (!Handle && FParse::Param(FCommandLine::Get(), TEXT("dllerrors")))
68   Вызывает UE_LOGF(LogMac, Warning, "dlopen failed: %ls", ANSI_TO_TCHAR(dlerror()))
71 Возвращает Handle
```

<a id="sym-1197096"></a>

## FMacPlatformProcess::GetDllHandle

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 74 · function

```
void * FMacPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

AST с фрагментами · строки 74–92

```
76 Операция — SCOPED_AUTORELEASE_POOL
78 Вызывает check(Filename)
80 Объявляет — NSString* DylibPath = FString(Filename).GetNSString();
81 Объявляет — NSString* ExecutableFolder = [[[NSBundle mainBundle] executablePath] stringByDeletingLastPathComponent];
82 Объявляет — void* Handle = nullptr;
84 Записывает в Handle значение GetDllHandleImpl(DylibPath, ExecutableFolder)
85 Если (!Handle)
88   Обновляет DylibPath операцией = [ExecutableFolder stringByAppendingPathComponent:DylibPath]; с Handle = GetDllHandleImpl(DylibPath, ExecutableFolder)
91 Возвращает Handle
```

<a id="sym-1197097"></a>

## FMacPlatformProcess::FreeDllHandle

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 94 · function

```
void FMacPlatformProcess::FreeDllHandle(void * DllHandle)
```

AST · строки 94–98

```
96 Вызывает check( DllHandle )
97 Вызывает dlclose( DllHandle )
```

<a id="sym-1197098"></a>

## FMacPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 100 · function

```
FString FMacPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

AST с фрагментами · строки 100–144

```
102 Операция — SCOPED_AUTORELEASE_POOL
104 Объявляет — FString PlatformName = "Mac";
105 Объявляет — FString ExecutableName = AppName;
106 Если (BuildConfiguration != EBuildConfiguration::Development)
108   Обновляет ExecutableName операцией += с FString::Printf(TEXT("-%s-%s"), *PlatformName, LexToString(BuildConfiguration))
111 Объявляет — NSURL* CurrentBundleURL = [[NSBundle mainBundle] bundleURL]; NSString* CurrentBundleName = [[CurrentBundleURL lastPathComponent] stringByDeletingPathExtension];
113 Если (FString(CurrentBundleName) == ExecutableName)
115   Объявляет — CFStringRef FilePath = CFURLCopyFileSystemPath((CFURLRef)CurrentBundleURL, kCFURLPOSIXPathStyle);
116   Объявляет — FString ExecutablePath = FString::Printf(TEXT("%s/Contents/MacOS/%s"), *FString((NSString*)FilePath), *ExecutableName);
117   Вызывает CFRelease(FilePath)
118   Возвращает ExecutablePath
120 Иначе
123   Объявляет — FString ExecutablePath = FPaths::EngineDir() / FString::Printf(TEXT("Binaries/%s/%s.app/Contents/MacOS/%s"), *PlatformName, *ExecutableName, *ExecutableName);
125   Объявляет — NSString* LaunchPath = ExecutablePath.GetNSString();
127   Фрагмент с неоднозначным синтаксисом — if ([[NSFileManager defaultManager] fileExistsAtPath: LaunchPath]) { return ExecutablePath;
131 Операция — else { // Try the path of a simple executable file in Engine Binaries ExecutablePath = FPaths::EngineDir() / FString::Printf(TEXT("Binaries/%s/%s"), *PlatformName, *ExecutableName)
135 Записывает в LaunchPath значение ExecutablePath.GetNSString()
137 Фрагмент с неоднозначным синтаксисом — if ([[NSFileManager defaultManager] fileExistsAtPath:LaunchPath]) { return ExecutablePath; } } return FString(); // Not found. }
```

<a id="sym-1197099"></a>

## FMacPlatformProcess::GetDllExport

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 146 · function

```
void * FMacPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

AST · строки 146–151

```
148 Вызывает check(DllHandle)
149 Вызывает check(ProcName)
150 Возвращает dlsym( DllHandle, TCHAR_TO_ANSI(ProcName) )
```

<a id="sym-1197100"></a>

## FMacPlatformProcess::CanLaunchURL

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 153 · function

```
bool FMacPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

Результат определяет оператор != для левого операнда URL и правого операнда nullptr.

AST · строки 153–156

```
155 Возвращает URL != nullptr
```

<a id="sym-1197101"></a>

## FMacPlatformProcess::LaunchURL

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 158 · function

```
void FMacPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

AST с фрагментами · строки 158–185

```
160 Операция — SCOPED_AUTORELEASE_POOL
162 Вызывает UE_LOGF(LogMac, Log, "LaunchURL %ls %ls", URL, Parms?Parms:TEXT("") )
164 Если (FCoreDelegates::ShouldLaunchUrl.IsBound() && !FCoreDelegates::ShouldLaunchUrl.Execute(URL))
166   Если (Error)
168     Записывает в *Error значение TEXT("LaunchURL cancelled by delegate")
170   Завершает вызов без значения
173 Объявляет — NSString* Url = (NSString*)FPlatformString::TCHARToCFString( URL );
175 Объявляет — FString SchemeName;
176 Объявляет — bool bHasSchemeName = FParse::SchemeNameFromURI(URL, SchemeName);
178 Операция — NSURL* UrlToOpen = [NSURL URLWithString: bHasSchemeName ? Url : [NSString stringWithFormat: @"http://%@", Url
179 Фрагмент с неоднозначным синтаксисом — [[NSWorkspace sharedWorkspace] openURL: UrlToOpen]
179 Операция — ;
180 Вызывает CFRelease( (CFStringRef)Url )
181 Если ( Error )
183   Записывает в *Error значение TEXT("")
```

<a id="sym-1197102"></a>

## FMacPlatformProcess::GetGameBundleId

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 187 · function

```
FString FMacPlatformProcess::GetGameBundleId()
```

Возвращает результат FString с аргументами [[NSBundle mainBundle] bundleIdentifier]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 187–190

```
189 Возвращает FString([[NSBundle mainBundle] bundleIdentifier])
```

<a id="sym-1197103"></a>

## FMacPlatformProcess::ExecProcess

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 192 · function

```
bool FMacPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory,bool bShouldEndWithParentProcess)
```

AST · строки 192–306

```
194 Объявляет — FString CmdLineParams = Params;
195 Объявляет — FString ExecutableFileName = URL;
196 Объявляет — int32 ReturnCode = -1;
198 Объявляет — void* PipeStdOutRead = nullptr;
199 Объявляет — void* PipeStdOutWrite = nullptr;
200 Вызывает verify(FPlatformProcess::CreatePipe(PipeStdOutRead, PipeStdOutWrite))
202 Объявляет — void* PipeStdErrRead = nullptr;
203 Объявляет — void* PipeStdErrWrite = nullptr;
204 Вызывает verify(FPlatformProcess::CreatePipe(PipeStdErrRead, PipeStdErrWrite))
206 Объявляет — bool bInvoked = false;
208 Объявляет — const bool bLaunchDetached = true;
209 Объявляет — const bool bLaunchHidden = false;
210 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
212 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProcInternal(*ExecutableFileName, *CmdLineParams, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, NULL, 0, OptionalWorkingDirectory, PipeStdOutWrite, nullptr, PipeStdErrWrite, false);
213 Если (ProcHandle.IsValid())
215   Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcHandle))
217     Объявляет — FString NewLineStdOut = FPlatformProcess::ReadPipe(PipeStdOutRead);
218     Если (NewLineStdOut.Len() > 0)
220       Если (OutStdOut != nullptr)
222         Обновляет *OutStdOut операцией += с NewLineStdOut
225     Объявляет — FString NewLineStdErr = FPlatformProcess::ReadPipe(PipeStdErrRead);
226     Если (NewLineStdErr.Len() > 0)
228       Если (OutStdErr != nullptr)
230         Обновляет *OutStdErr операцией += с NewLineStdErr
233     Вызывает FPlatformProcess::Sleep(0.0)
237   Цикл — for(;;)
239     Объявляет — FString NewLineStdOut = FPlatformProcess::ReadPipe(PipeStdOutRead);
240     Если (NewLineStdOut.Len() <= 0)
242       Выходит из ближайшего цикла или switch — break;
245     Если (OutStdOut != nullptr)
247       Обновляет *OutStdOut операцией += с NewLineStdOut
251   Цикл — for(;;)
253     Объявляет — FString NewLineStdErr = FPlatformProcess::ReadPipe(PipeStdErrRead);
254     Если (NewLineStdErr.Len() <= 0)
256       Выходит из ближайшего цикла или switch — break;
259     Если (OutStdErr != nullptr)
261       Обновляет *OutStdErr операцией += с NewLineStdErr
265   Вызывает FPlatformProcess::Sleep(0.0)
267   Записывает в bInvoked значение true
268   Если (FPlatformProcess::GetProcReturnCode(ProcHandle, &ReturnCode))
270     Если (OutReturnCode != nullptr)
272       Записывает в *OutReturnCode значение ReturnCode
275   Иначе
280     Записывает в bInvoked значение false
281     Если (OutReturnCode != nullptr)
283       Записывает в *OutReturnCode значение -1
285     Вызывает UE_LOGF(LogHAL, Warning, "Process '%ls' terminated abnormally with no return code (killed by a signal).", *ExecutableFileName)
288   Вызывает FPlatformProcess::CloseProc(ProcHandle)
290 Иначе
292   Записывает в bInvoked значение false
293   Если (OutReturnCode != nullptr)
295     Записывает в *OutReturnCode значение -1
297   Если (OutStdOut != nullptr)
299     Записывает в *OutStdOut значение ""
301   Вызывает UE_LOGF(LogHAL, Warning, "Failed to launch Tool. (%ls)", *ExecutableFileName)
303 Вызывает FPlatformProcess::ClosePipe(PipeStdOutRead, PipeStdOutWrite)
304 Вызывает FPlatformProcess::ClosePipe(PipeStdErrRead, PipeStdErrWrite)
305 Возвращает bInvoked
```

<a id="sym-1197104"></a>

## FMacPlatformProcess::CreateProc

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 308 · function

```
FProcHandle FMacPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild)
```

Возвращает результат CreateProcInternal с аргументами URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeWriteChild, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает CreateProcInternal(URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeWriteChild, false)
```

<a id="sym-1197105"></a>

## FMacPlatformProcess::CreateProc

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 313 · function

```
FProcHandle FMacPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

Возвращает результат CreateProcInternal с аргументами URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeStdErrChild, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает CreateProcInternal(URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeStdErrChild, false)
```

<a id="sym-1197106"></a>

## FMacPlatformProcess::CreateProc

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 318 · function

```
TTuple<FProcHandle,UE::HAL::EProcessId> FMacPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

AST · строки 318–323

```
320 Объявляет — uint32 Id;
321 Объявляет — FProcHandle Handle = CreateProcInternal(StartInfo.Uri, StartInfo.Arguments, StartInfo.bDetached, false, StartInfo.bHidden, &Id, StartInfo.PriorityModifier, StartInfo.WorkingDirectory, StartInfo.StdOut, StartInfo.StdIn, StartInfo.StdErr, StartInfo.bInheritHandles);
322 Возвращает {Handle, UE::HAL::EProcessId{Id}}
```

<a id="sym-1197107"></a>

## FMacPlatformProcess::CreateProcInternal

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 325 · function

```
FProcHandle FMacPlatformProcess::CreateProcInternal(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeStdOutChild,void * PipeStdInChild,void * PipeStdErrChild,bool bInheritHandles)
```

AST с фрагментами · строки 325–625

```
327 Вызывает check(URL)
328 Вызывает check(URL[0] != '\"')
329 Вызывает check(Parms)
331 Операция — SCOPED_AUTORELEASE_POOL
335 Объявляет — FString ProcessPath = URL;
336 Если (*URL != TEXT('/'))
338   Записывает в ProcessPath значение FPaths::ConvertRelativePathToFull(ProcessPath)
343 Объявляет — NSString* nsProcessPath = ProcessPath.GetNSString();
344 Если (![[NSFileManager defaultManager] fileExistsAtPath: nsProcessPath]) { NSString* AppName = [[nsProcessPath lastPathComponent] stringByDeletingPathExtension]; nsProcessPath = [[[NSWorkspace sharedWorkspace] URLForApplicationWithBundleIdentifier:AppName] path]; }
352   Если ([[NSWorkspace sharedWorkspace] isFilePackageAtPath: nsProcessPath]) { NSBundle* Bundle = [NSBundle bundleWithPath:nsProcessPath]; if(Bundle != nil)
357     Операция — nsProcessPath
357     Фрагмент с неоднозначным синтаксисом — = [Bundle executablePath]
358     Если (nsProcessPath != nil)
360       Записывает в ProcessPath значение nsProcessPath
```

<a id="sym-1197108"></a>

## FMacPlatformProcess::CreateProcInternal::CleanupArgvOnExit::CleanupArgvOnExit

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 386 · function

```
FMacPlatformProcess::CreateProcInternal::CleanupArgvOnExit::CleanupArgvOnExit(int InArgc,char * InArgv[])
```

AST · строки 386–389

```
387 Инициализирует — : Argc(InArgc) , Argv(InArgv)
389 Пустое тело функции.
```

<a id="sym-1197109"></a>

## FMacPlatformProcess::CreateProcInternal::CleanupArgvOnExit::~CleanupArgvOnExit

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 391 · function

```
FMacPlatformProcess::CreateProcInternal::CleanupArgvOnExit::~CleanupArgvOnExit()
```

AST · строки 391–397

```
393 Цикл — for (int Idx = 0; Idx < Argc; ++Idx)
395   Вызывает FMemory::Free(Argv[Idx])
```

<a id="sym-1197110"></a>

## FMacPlatformProcess::OpenProcess

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 635 · function

```
FProcHandle FMacPlatformProcess::OpenProcess(uint32 ProcessID)
```

AST · строки 635–647

```
637 Объявляет — pid_t Pid = static_cast< pid_t >(ProcessID);
640 Объявляет — int KillResult = kill(Pid, 0);
641 Вызывает check(KillResult != -1 || errno != EINVAL)
645 Объявляет — bool bIsRunning = (KillResult == 0);
646 Возвращает FProcHandle(bIsRunning ? Pid : -1)
```

<a id="sym-1197111"></a>

## UE::Mac::__anoncdde75600211::ReleaseProcessReaper

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 662 · function

```
void UE::Mac::__anoncdde75600211::ReleaseProcessReaper()
```

AST · строки 662–668

```
664 Если (!bProcessReaperSignaled.exchange(true, std::memory_order_seq_cst))
666   Вызывает verify(semaphore_signal(ProcessReaperSemaphore) == KERN_SUCCESS)
```

<a id="sym-1197112"></a>

## UE::Mac::__anoncdde75600211::AcquireProcessReaper

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 670 · function

```
void UE::Mac::__anoncdde75600211::AcquireProcessReaper()
```

AST · строки 670–674

```
672 Вызывает verify(semaphore_wait(ProcessReaperSemaphore) == KERN_SUCCESS)
673 Вызывает bProcessReaperSignaled.store(false, std::memory_order_seq_cst)
```

<a id="sym-1197113"></a>

## UE::Mac::StartProcessReaper

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 677 · function

```
void UE::Mac::StartProcessReaper()
```

AST с фрагментами · строки 677–750

```
679 Если (bProcessReaperStarted)
681   Завершает вызов без значения
684 Записывает в bProcessReaperStarted значение true
686 Вызывает verify(semaphore_create(mach_task_self(), &ProcessReaperSemaphore, SYNC_POLICY_FIFO, 0) == KERN_SUCCESS)
689 Объявляет — pthread_t Thread;
690 Вызывает verify(pthread_create(&Thread, nullptr, [](void*) -> void* { auto Get = []() -> pid_t { siginfo_t SigInfo; SigInfo.si_pid = 0; while (waitid(P_ALL, 0, &SigInfo, WEXITED | WNOHANG | WNOWAIT) && errno == EINTR); return SigInfo.si_pid; }; auto Reap = [](pid_t PId) -> bool { do { if (pid_t Result = waitpid(PId, nullptr, WNOHANG); Result >= 0) { return Result; } } while (errno == EINTR); return false; }; for (;;) { AcquireProcessReaper(); while (pid_t PId = Get()) { verify(pthread_mutex_lock(&ProcessesToReapMutex) == 0); ON_SCOPE_EXIT { verify(pthread_mutex_unlock(&ProcessesToReapMutex) == 0); }; if (!ProcessesToReap.Remove(PId)) { for (TSet<pid_t>::TIterator Iterator = ProcessesToReap.CreateIterator(); Iterator; ++Iterator) { if (Reap(*Iterator)) { Iterator.RemoveCurrent(); } } break; } verify(Reap(PId)); } } }, nullptr) == 0)
742 Объявляет — struct sigaction Action;
743 Записывает в Action.sa_handler значение [](int) { ReleaseProcessReaper(); }
747 Вызывает sigemptyset(&Action.sa_mask)
748 Записывает в Action.sa_flags значение SA_NOCLDSTOP | SA_RESTART
749 Вызывает verify(sigaction(SIGCHLD, &Action, nullptr) == 0)
```

<a id="sym-1197114"></a>

## UE::Mac::StartProcessReaper::__anoncdde75600302

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 691 · function

```
void * UE::Mac::StartProcessReaper::__anoncdde75600302(void*)
```

Лямбда AST с фрагментами · строки 691–740

```
690 Захват лямбды — []
692 Объявляет — auto Get = []() -> pid_t { siginfo_t SigInfo; SigInfo.si_pid = 0; while (waitid(P_ALL, 0, &SigInfo, WEXITED | WNOHANG | WNOWAIT) && errno == EINTR); return SigInfo.si_pid; };
700 Объявляет — auto Reap = [](pid_t PId) -> bool { do { if (pid_t Result = waitpid(PId, nullptr, WNOHANG); Result >= 0) { return Result; } } while (errno == EINTR); return false; };
713 Цикл — for (;;)
715   Вызывает AcquireProcessReaper()
717   Цикл с условием — while (pid_t PId = Get())
719     Вызывает verify(pthread_mutex_lock(&ProcessesToReapMutex) == 0)
720     Операция — ON_SCOPE_EXIT { verify(pthread_mutex_unlock(&ProcessesToReapMutex) == 0); }
725     Если (!ProcessesToReap.Remove(PId))
727       Цикл — for (TSet<pid_t>::TIterator Iterator = ProcessesToReap.CreateIterator(); Iterator; ++Iterator)
729         Если (Reap(*Iterator))
731           Вызывает Iterator.RemoveCurrent()
734       Выходит из ближайшего цикла или switch — break;
737     Вызывает verify(Reap(PId))
```

<a id="sym-1197115"></a>

## UE::Mac::StartProcessReaper::__anoncdde75600302::__anoncdde75600402

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 693 · function

```
pid_t UE::Mac::StartProcessReaper::__anoncdde75600302::__anoncdde75600402()
```

Лямбда AST · строки 693–698

```
692 Захват лямбды — []
694 Объявляет — siginfo_t SigInfo;
695 Записывает в SigInfo.si_pid значение 0
696 Цикл с условием — while (waitid(P_ALL, 0, &SigInfo, WEXITED | WNOHANG | WNOWAIT) && errno == EINTR)
696   Операция — ;
697 Возвращает SigInfo.si_pid
```

<a id="sym-1197116"></a>

## UE::Mac::StartProcessReaper::__anoncdde75600302::__anoncdde75600502

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 701 · function

```
bool UE::Mac::StartProcessReaper::__anoncdde75600302::__anoncdde75600502(pid_t PId)
```

Лямбда AST · строки 701–711

```
700 Захват лямбды — []
702 Тело цикла — do
704   Если (pid_t Result = waitpid(PId, nullptr, WNOHANG); Result >= 0)
706     Возвращает Result
702 Условие продолжения — (errno == EINTR)
710 Возвращает false
```

<a id="sym-1197117"></a>

## UE::Mac::StartProcessReaper::__anoncdde75600602

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 744 · function

```
UE::Mac::StartProcessReaper::__anoncdde75600602(int)
```

Лямбда AST · строки 744–746

```
743 Захват лямбды — []
745 Вызывает ReleaseProcessReaper()
```

<a id="sym-1197118"></a>

## UE::Mac::AddToProcessReaper

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 752 · function

```
void UE::Mac::AddToProcessReaper(pid_t PId)
```

AST с фрагментами · строки 752–764

```
754 Вызывает verify(pthread_mutex_lock(&ProcessesToReapMutex) == 0)
755 Операция — ON_SCOPE_EXIT { verify(pthread_mutex_unlock(&ProcessesToReapMutex) == 0); }
760 Вызывает StartProcessReaper()
762 Вызывает ProcessesToReap.Add(PId)
763 Вызывает ReleaseProcessReaper()
```

<a id="sym-1197119"></a>

## FProcState::FProcState

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 768 · function

```
FProcState::FProcState(pid_t InProcessId)
```

AST · строки 768–772

```
769 Инициализирует — : ProcessId{InProcessId}
771 Вызывает check(InProcessId)
```

<a id="sym-1197120"></a>

## FProcState::~FProcState

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 774 · function

```
FProcState::~FProcState()
```

AST · строки 774–780

```
776 Если (IsRunning())
778   Вызывает UE::Mac::AddToProcessReaper(ProcessId)
```

<a id="sym-1197121"></a>

## FProcState::IsRunning

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 782 · function

```
bool FProcState::IsRunning()
```

AST · строки 782–830

```
784 Если (bIsRunning)
786   Вызывает check(!bHasBeenWaitedFor)
789   Объявляет — int KillResult = kill(GetProcessId(), 0);
790   Вызывает check(KillResult != -1 || errno != EINVAL)
792   Записывает в bIsRunning значение (KillResult == 0 || (KillResult == -1 && errno == EPERM))
795   Если (bIsRunning)
797     Цикл — for(;;) // infinite loop in case we get EINTR and have to repeat
799       Объявляет — siginfo_t SignalInfo;
800       Записывает в SignalInfo.si_pid значение 0
801       Если (waitid(P_PID, GetProcessId(), &SignalInfo, WEXITED | WNOHANG | WNOWAIT))
803         Если (errno != EINTR)
805           Объявляет — int ErrNo = errno;
806           Вызывает UE_LOGF(LogHAL, Fatal, "FMacPlatformProcess::WaitForProc: waitid for pid %d failed (errno=%d, %ls)", static_cast< int32 >(GetProcessId()), ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
808           Выходит из ближайшего цикла или switch — break;
811       Иначе
813         Записывает в bIsRunning значение ( SignalInfo.si_pid != GetProcessId() )
814         Выходит из ближайшего цикла или switch — break;
822   Если (!bIsRunning)
824     Вызывает UE_LOGF(LogHAL, Verbose, "Child %d is no longer running (zombie), Wait()ing immediately.", GetProcessId() )
825     Вызывает Wait()
829 Возвращает bIsRunning
```

<a id="sym-1197122"></a>

## FProcState::GetReturnCode

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 832 · function

```
bool FProcState::GetReturnCode(int32 * ReturnCodePtr)
```

AST · строки 832–850

```
834 Вызывает check(!bIsRunning || !"You cannot get a return code of a running process")
835 Если (!bHasBeenWaitedFor)
837   Вызывает Wait()
840 Если (ReturnCode != -1)
842   Если (ReturnCodePtr != NULL)
844     Записывает в *ReturnCodePtr значение ReturnCode
846   Возвращает true
849 Возвращает false
```

<a id="sym-1197123"></a>

## FProcState::Wait

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 852 · function

```
void FProcState::Wait()
```

AST · строки 852–884

```
854 Если (bHasBeenWaitedFor)
856   Завершает вызов без значения
859 Цикл — for(;;) // infinite loop in case we get EINTR and have to repeat
861   Объявляет — siginfo_t SignalInfo;
862   Если (waitid(P_PID, GetProcessId(), &SignalInfo, WEXITED | WNOWAIT))
864     Если (errno != EINTR)
866       Объявляет — int ErrNo = errno;
867       Вызывает UE_LOGF(LogHAL, Fatal, "FMacPlatformProcess::WaitForProc: waitid for pid %d failed (errno=%d, %ls)", static_cast< int32 >(GetProcessId()), ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
869       Выходит из ближайшего цикла или switch — break;
872   Иначе
874     Вызывает check(SignalInfo.si_pid == GetProcessId())
875     Вызывает UE::Mac::AddToProcessReaper(ProcessId)
877     Записывает в ReturnCode значение (SignalInfo.si_code == CLD_EXITED) ? SignalInfo.si_status : -1
878     Записывает в bHasBeenWaitedFor значение true
879     Записывает в bIsRunning значение false
880     Вызывает UE_LOGF(LogHAL, Verbose, "Child %d's return code is %d.", GetProcessId(), ReturnCode)
881     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1197124"></a>

## FMacPlatformProcess::IsProcRunning

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 886 · function

```
bool FMacPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

AST · строки 886–907

```
888 Объявляет — bool bIsRunning = false;
889 Объявляет — FProcState * ProcInfo = ProcessHandle.GetProcessInfo();
891 Если (ProcInfo)
893   Записывает в bIsRunning значение ProcInfo->IsRunning()
895 Иначе
895   Если (ProcessHandle.Get() != -1)
898     Объявляет — int KillResult = kill(ProcessHandle.Get(), 0);
899     Вызывает check(KillResult != -1 || errno != EINVAL)
903     Записывает в bIsRunning значение (KillResult == 0)
906 Возвращает bIsRunning
```

<a id="sym-1197125"></a>

## FMacPlatformProcess::WaitForProc

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 909 · function

```
void FMacPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

AST · строки 909–920

```
911 Объявляет — FProcState* ProcInfo = ProcessHandle.GetProcessInfo();
912 Если (ProcInfo)
914   Вызывает ProcInfo->Wait()
916 Иначе
916   Если (ProcessHandle.Get() != -1)
918     Вызывает STUBBED("FMacPlatformProcess::WaitForProc() : Waiting on OpenProcess() handle not implemented yet")
```

<a id="sym-1197126"></a>

## FMacPlatformProcess::CloseProc

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 922 · function

```
void FMacPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

AST · строки 922–929

```
925 Объявляет — FProcState* ProcInfo = ProcessHandle.GetProcessInfo();
926 Вызывает ProcessHandle.Reset()
928 Операция — delete ProcInfo
```

<a id="sym-1197127"></a>

## FMacPlatformProcess::TerminateProc

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 931 · function

```
void FMacPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree)
```

AST · строки 931–1016

```
933 Объявляет — FProcState* ProcInfo = ProcessHandle.GetProcessInfo();
934 Если (ProcInfo)
936   Объявляет — const int32 ProcessID = ProcInfo->GetProcessId();
938   Если (KillTree)
942     Объявляет — TArray<pid_t> ToKill;
943     Вызывает ToKill.Add(ProcessID)
944     Если (kill(ProcessID, SIGSTOP) == -1 && errno != ESRCH)
946       Объявляет — const int ErrNo = errno;
947       Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGSTOP to root pid %d failed (%d, %ls)", ProcessID, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
953     Цикл — for (int32 Pass = 0; Pass < 2; ++Pass)
955       Объявляет — TArray<TPair<pid_t, pid_t>> AllProcs;
957       Объявляет — FProcEnumerator ProcEnumerator;
958       Цикл с условием — while (ProcEnumerator.MoveNext())
960         Объявляет — FProcEnumInfo Current = ProcEnumerator.GetCurrent();
961         Вызывает AllProcs.Emplace(static_cast<pid_t>(Current.GetPID()), static_cast<pid_t>(Current.GetParentPID()))
967       Цикл — for (int32 QueueIdx = 0; QueueIdx < ToKill.Num(); ++QueueIdx)
969         Объявляет — const pid_t CurrentPid = ToKill[QueueIdx];
970         Перебор — for (const TPair<pid_t, pid_t>& Proc : AllProcs)
972           Если (Proc.Value == CurrentPid && !ToKill.Contains(Proc.Key))
974             Вызывает ToKill.Add(Proc.Key)
975             Если (kill(Proc.Key, SIGSTOP) == -1 && errno != ESRCH)
977               Объявляет — const int ErrNo = errno;
978               Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGSTOP to pid %d failed (%d, %ls)", Proc.Key, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
986     Цикл — for (int32 Index = ToKill.Num() - 1; Index >= 0; --Index)
988       Если (kill(ToKill[Index], SIGTERM) == -1 && errno != ESRCH)
990         Объявляет — const int ErrNo = errno;
991         Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGTERM to pid %d failed (%d, %ls)", ToKill[Index], ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
996     Цикл — for (int32 Index = ToKill.Num() - 1; Index >= 0; --Index)
998       Если (kill(ToKill[Index], SIGCONT) == -1 && errno != ESRCH)
1000         Объявляет — const int ErrNo = errno;
1001         Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGCONT to pid %d failed (%d, %ls)", ToKill[Index], ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1005     Вызывает UE_LOGF(LogHAL, Verbose, "TerminateProc KillTree: signalled %d process(es) under pid %d", ToKill.Num(), ProcessID)
1006     Завершает вызов без значения
1009   Объявляет — int KillResult = kill(ProcessID, SIGTERM);
1010   Вызывает check(KillResult != -1 || errno != EINVAL)
1012 Иначе
1012   Если (ProcessHandle.Get() != -1)
1014     Вызывает STUBBED("FMacPlatformProcess::TerminateProc() : Terminating OpenProcess() handle not implemented")
```

<a id="sym-1197128"></a>

## FMacPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1018 · function

```
uint32 FMacPlatformProcess::GetCurrentProcessId()
```

Возвращает результат getpid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает getpid()
```

<a id="sym-1197129"></a>

## FMacPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1023 · function

```
uint32 FMacPlatformProcess::GetCurrentCoreNumber()
```

AST · строки 1023–1033

```
1025 Ветка препроцессора — #if PLATFORM_MAC_X86
1026   Объявляет — int CPUInfo[4];
1027   Вызывает __cpuid(1, CPUInfo[0], CPUInfo[1], CPUInfo[2], CPUInfo[3])
1028   Возвращает (CPUInfo[1] >> 24) & 0xff
1029   Ветка препроцессора — #else
1031     Возвращает 0
```

<a id="sym-1197130"></a>

## FMacPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1035 · function

```
bool FMacPlatformProcess::GetProcReturnCode(FProcHandle & ProcessHandle,int32 * ReturnCode)
```

AST · строки 1035–1053

```
1037 Если (IsProcRunning(ProcessHandle))
1039   Возвращает false
1042 Объявляет — FProcState* ProcInfo = ProcessHandle.GetProcessInfo();
1043 Если (ProcInfo)
1045   Возвращает ProcInfo->GetReturnCode(ReturnCode)
1047 Иначе
1047   Если (ProcessHandle.Get() != -1)
1049     Вызывает STUBBED("FMacPlatformProcess::GetProcReturnCode() : Return code of OpenProcess() handle not implemented yet")
1052 Возвращает false
```

<a id="sym-1197131"></a>

## FMacPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1055 · function

```
bool FMacPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

AST · строки 1055–1066

```
1058 Если (ProcessId == 0)
1060   Возвращает false
1063 Записывает в errno значение 0
1064 Вызывает getpriority(PRIO_PROCESS, ProcessId)
1065 Возвращает errno == 0
```

<a id="sym-1197132"></a>

## FMacPlatformProcess::GetApplicationName

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1068 · function

```
FString FMacPlatformProcess::GetApplicationName(uint32 ProcessId)
```

AST · строки 1068–1079

```
1070 Объявляет — FString Output;
1072 Объявляет — char Buffer[MAC_MAX_PATH];
1073 Объявляет — int32 Ret = proc_pidpath(ProcessId, Buffer, sizeof(Buffer));
1074 Если (Ret > 0)
1076   Записывает в Output значение ANSI_TO_TCHAR(Buffer)
1078 Возвращает Output
```

<a id="sym-1197133"></a>

## FMacPlatformProcess::IsSandboxedApplication

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1081 · function

```
bool FMacPlatformProcess::IsSandboxedApplication()
```

AST с фрагментами · строки 1081–1113

```
1083 Объявляет — static const bool bIsSandboxedApplication = [] { SCOPED_AUTORELEASE_POOL; SecStaticCodeRef SecCodeObj = nullptr; NSURL* BundleURL = [[NSBundle mainBundle] bundleURL]; OSStatus Err = SecStaticCodeCreateWithPath((CFURLRef)BundleURL, kSecCSDefaultFlags, &SecCodeObj); if (SecCodeObj == nullptr) { return false; } check(Err == errSecSuccess); SecRequirementRef SandboxRequirement = nullptr; Err = SecRequirementCreateWithString(CFSTR("entitlement[\"com.apple.security.app-sandbox\"] exists"), kSecCSDefaultFlags, &SandboxRequirement); check(Err == errSecSuccess && SandboxRequirement); Err = SecStaticCodeCheckValidityWithErrors(SecCodeObj, kSecCSBasicValidateOnly, SandboxRequirement, nullptr); if (SandboxRequirement) { CFRelease(SandboxRequirement); } CFRelease(SecCodeObj); return (Err == errSecSuccess); }();
1112 Возвращает bIsSandboxedApplication
```

<a id="sym-1197134"></a>

## FMacPlatformProcess::IsSandboxedApplication::__anoncdde75600702

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1084 · function

```
FMacPlatformProcess::IsSandboxedApplication::__anoncdde75600702
```

Лямбда AST с фрагментами · строки 1084–1110

```
1083 Захват лямбды — []
1085 Операция — SCOPED_AUTORELEASE_POOL
1087 Объявляет — SecStaticCodeRef SecCodeObj = nullptr;
1088 Объявляет — NSURL* BundleURL = [[NSBundle mainBundle] bundleURL];
1089 Объявляет — OSStatus Err = SecStaticCodeCreateWithPath((CFURLRef)BundleURL, kSecCSDefaultFlags, &SecCodeObj);
1090 Если (SecCodeObj == nullptr)
1092   Возвращает false
1095 Вызывает check(Err == errSecSuccess)
1097 Объявляет — SecRequirementRef SandboxRequirement = nullptr;
1098 Записывает в Err значение SecRequirementCreateWithString(CFSTR("entitlement[\"com.apple.security.app-sandbox\"] exists"), kSecCSDefaultFlags, &SandboxRequirement)
1099 Вызывает check(Err == errSecSuccess && SandboxRequirement)
1101 Записывает в Err значение SecStaticCodeCheckValidityWithErrors(SecCodeObj, kSecCSBasicValidateOnly, SandboxRequirement, nullptr)
1103 Если (SandboxRequirement)
1105   Вызывает CFRelease(SandboxRequirement)
1107 Вызывает CFRelease(SecCodeObj)
1109 Возвращает (Err == errSecSuccess)
```

<a id="sym-1197135"></a>

## FMacPlatformProcess::BaseDir

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1115 · function

```
const TCHAR * FMacPlatformProcess::BaseDir()
```

AST с фрагментами · строки 1115–1185

```
1117 Объявляет — static TCHAR Result[MAC_MAX_PATH] = TEXT("");
1118 Если (!Result[0])
1120   Операция — SCOPED_AUTORELEASE_POOL
1122   Объявляет — FString CommandLine = [[[NSProcessInfo processInfo] arguments] componentsJoinedByString:@" "];
1124   Объявляет — FString BaseArg;
1125   Вызывает FParse::Value(*CommandLine, TEXT("-basedir="), BaseArg)
1127   Если (BaseArg.Len())
1129     Записывает в BaseArg значение BaseArg.Replace(TEXT("\\"), TEXT("/"))
1130     Обновляет BaseArg операцией += с TEXT('/')
1131     Вызывает FCString::Strcpy(Result, *BaseArg)
1133     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("BaseDir set to %s"), Result)
1135   Иначе
1137     Объявляет — NSFileManager* FileManager = [NSFileManager defaultManager]; NSString *BasePath = [[NSBundle mainBundle] bundlePath];
1140     Если ([[BasePath pathExtension] isEqual: @"app"])
1142       Объявляет — NSString* BundledBinariesPath = NULL;
1143       Если (!FApp::IsProjectNameEmpty())
1145         Операция — BundledBinariesPath = [BasePath stringByAppendingPathComponent : [NSString stringWithFormat : @"Contents/UE/%s/Binaries/Mac", TCHAR_TO_UTF8(FApp::GetProjectName())
1147       Если (!BundledBinariesPath || ![FileManager fileExistsAtPath:BundledBinariesPath]) { BundledBinariesPath = [BasePath stringByAppendingPathComponent: @"Contents/UE/Engine/Binaries/Mac"]; } if ([FileManager fileExistsAtPath: BundledBinariesPath]) { BasePath = BundledBinariesPath; } else { BasePath = [BasePath stringByDeletingLastPathComponent]; } } #ifdef UE_RELATIVE_BASE_DIR else { // Get executable path NSString* ExecutablePath = [[NSBundle mainBundle] executablePath]; // When building an extra console app i.e. a commandlet, the Mac executable can be placed in a distinct folder, usually 3 directories up compared to the packaged app if ([[ExecutablePath lowercaseString] hasSuffix : @"-cmd"] ) { #ifdef UE_CMDLET_RELATIVE_BASE_DIR BasePath = [BasePath stringByAppendingPathComponent : @UE_CMDLET_RELATIVE_BASE_DIR]; #endif } else { BasePath = [BasePath stringByAppendingPathComponent : @UE_RELATIVE_BASE_DIR]; } } #endif FCString::Strncpy(Result, *FString(BasePath), MAC_MAX_PATH); FCString::StrncatTruncateDest(Result, MAC_MAX_PATH, TEXT("/"))
1181         Операция — ;
1184   Возвращает Result
```

<a id="sym-1197136"></a>

## UserLibrarySubDirectory

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1187 · function

```
TCHAR * UserLibrarySubDirectory()
```

AST · строки 1187–1207

```
1189 Объявляет — static TCHAR Result[MAC_MAX_PATH] = TEXT("");
1190 Если (!Result[0])
1192   Объявляет — FString SubDirectory = IsRunningGame() ? FString(FApp::GetProjectName()) : FString("Unreal Engine") / FApp::GetProjectName();
1193   Если (IsRunningDedicatedServer())
1195     Обновляет SubDirectory операцией += с TEXT("Server")
1197   Иначе
1197     Если (!IsRunningGame())
1199       Ветка препроцессора — #if WITH_EDITOR
1200         Обновляет SubDirectory операцией += с TEXT("Editor")
1203   Обновляет SubDirectory операцией += с TEXT("/")
1204   Вызывает FCString::Strcpy(Result, *SubDirectory)
1206 Возвращает Result
```

<a id="sym-1197137"></a>

## FMacPlatformProcess::UserPreferencesDir

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1209 · function

```
const TCHAR * FMacPlatformProcess::UserPreferencesDir()
```

AST с фрагментами · строки 1209–1221

```
1211 Объявляет — static TCHAR Result[MAC_MAX_PATH] = TEXT("");
1212 Если (!Result[0])
1214   Операция — SCOPED_AUTORELEASE_POOL
1215   Объявляет — NSString *UserLibraryDirectory = [NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex: 0]; FPlatformString::CFStringToTCHAR((CFStringRef)UserLibraryDirectory, Result);
1217   Вызывает FCString::Strcat(Result, TEXT("/Preferences/"))
1218   Вызывает FCString::Strcat(Result, UserLibrarySubDirectory())
1220 Возвращает Result
```

<a id="sym-1197138"></a>

## FMacPlatformProcess::UserLogsDir

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1223 · function

```
const TCHAR * FMacPlatformProcess::UserLogsDir()
```

AST с фрагментами · строки 1223–1235

```
1225 Объявляет — static TCHAR Result[MAC_MAX_PATH] = TEXT("");
1226 Если (!Result[0])
1228   Операция — SCOPED_AUTORELEASE_POOL
1229   Объявляет — NSString *UserLibraryDirectory = [NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex: 0]; FPlatformString::CFStringToTCHAR((CFStringRef)UserLibraryDirectory, Result);
1231   Вызывает FCString::Strcat(Result, TEXT("/Logs/"))
1232   Вызывает FCString::Strcat(Result, UserLibrarySubDirectory())
1234 Возвращает Result
```

<a id="sym-1197139"></a>

## FMacPlatformProcess::ComputerName

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1237 · function

```
const TCHAR * FMacPlatformProcess::ComputerName()
```

AST · строки 1237–1248

```
1239 Объявляет — static TCHAR Result[256]=TEXT("");
1241 Если ( !Result[0] )
1243   Объявляет — ANSICHAR AnsiResult[UE_ARRAY_COUNT(Result)];
1244   Вызывает gethostname(AnsiResult, UE_ARRAY_COUNT(Result))
1245   Вызывает FCString::Strcpy(Result, ANSI_TO_TCHAR(AnsiResult))
1247 Возвращает Result
```

<a id="sym-1197140"></a>

## FMacPlatformProcess::UserName

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1250 · function

```
const TCHAR * FMacPlatformProcess::UserName(bool bOnlyAlphaNumeric)
```

AST · строки 1250–1277

```
1252 Объявляет — static TCHAR Result[256]=TEXT("");
1253 Объявляет — static TCHAR ResultAlpha[256]=TEXT("");
1254 Если ( bOnlyAlphaNumeric )
1256   Если ( !ResultAlpha[0] )
1258     Операция — SCOPED_AUTORELEASE_POOL
1259     Вызывает FPlatformString::CFStringToTCHAR( ( CFStringRef )NSUserName(), ResultAlpha )
1260     Объявляет — TCHAR *c, *d;
1261     Цикл — for( c=ResultAlpha, d=ResultAlpha; *c!=0; c++ )
1262       Если ( FChar::IsAlnum(*c) )
1263         Записывает в *d++ значение *c
1264     Записывает в *d++ значение 0
1266   Возвращает ResultAlpha
1268 Иначе
1270   Если ( !Result[0] )
1272     Операция — SCOPED_AUTORELEASE_POOL
1273     Вызывает FPlatformString::CFStringToTCHAR( ( CFStringRef )NSUserName(), Result )
1275   Возвращает Result
```

<a id="sym-1197141"></a>

## FMacPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1279 · function

```
void FMacPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

AST с фрагментами · строки 1279–1287

```
1281 Ветка препроцессора — #if defined(DISABLE_CWD_CHANGES) && DISABLE_CWD_CHANGES != 0
1282   Вызывает check(false)
1283   Ветка препроцессора — #else
1284     Вызывает FPlatformMisc::CacheLaunchDir()
1285     Вызывает chdir([FString(BaseDir()).GetNSString() fileSystemRepresentation])
```

<a id="sym-1197142"></a>

## FMacPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1289 · function

```
FString FMacPlatformProcess::GetCurrentWorkingDirectory()
```

AST · строки 1289–1295

```
1292 Объявляет — ANSICHAR CurrentDir[MAC_MAX_PATH] = { 0 };
1293 Вызывает getcwd(CurrentDir, sizeof(CurrentDir))
1294 Возвращает UTF8_TO_TCHAR(CurrentDir)
```

<a id="sym-1197143"></a>

## FMacPlatformProcess::ExecutablePath

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1297 · function

```
const TCHAR * FMacPlatformProcess::ExecutablePath()
```

AST с фрагментами · строки 1297–1307

```
1299 Объявляет — static TCHAR Result[512]=TEXT("");
1300 Если ( !Result[0] )
1302   Операция — SCOPED_AUTORELEASE_POOL
1303   Объявляет — NSString *NSExeName = [[NSBundle mainBundle] executablePath]; FPlatformString::CFStringToTCHAR( ( CFStringRef )NSExeName, Result );
1306 Возвращает Result
```

<a id="sym-1197144"></a>

## FMacPlatformProcess::ExecutableName

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1309 · function

```
const TCHAR * FMacPlatformProcess::ExecutableName(bool bRemoveExtension)
```

AST с фрагментами · строки 1309–1319

```
1311 Объявляет — static TCHAR Result[512]=TEXT("");
1312 Если ( !Result[0] )
1314   Операция — SCOPED_AUTORELEASE_POOL
1315   Объявляет — NSString *NSExeName = [[[NSBundle mainBundle] executablePath] lastPathComponent]; FPlatformString::CFStringToTCHAR( ( CFStringRef )NSExeName, Result );
1318 Возвращает Result
```

<a id="sym-1197145"></a>

## FMacPlatformProcess::GetModuleExtension

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1321 · function

```
const TCHAR * FMacPlatformProcess::GetModuleExtension()
```

Возвращает результат TEXT с аргументами "dylib". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1324

```
1323 Возвращает TEXT("dylib")
```

<a id="sym-1197146"></a>

## FMacPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1326 · function

```
const TCHAR * FMacPlatformProcess::GetBinariesSubdirectory()
```

Возвращает результат TEXT с аргументами "Mac". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1326–1329

```
1328 Возвращает TEXT("Mac")
```

<a id="sym-1197147"></a>

## FMacPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1331 · function

```
const FString FMacPlatformProcess::GetModulesDirectory()
```

AST · строки 1331–1334

```
1333 Возвращает FString(BaseDir())
```

<a id="sym-1197148"></a>

## FMacPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1336 · function

```
bool FMacPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms,ELaunchVerb::Type Verb,bool bPromptToOpenOnFailure)
```

AST с фрагментами · строки 1336–1352

```
1338 Операция — SCOPED_AUTORELEASE_POOL
1340 Вызывает UE_LOGF(LogMac, Log, "LaunchFileInExternalEditor %ls %ls", FileName, Parms ? Parms : TEXT("") )
1341 Объявляет — CFStringRef CFFileName = FPlatformString::TCHARToCFString( FileName );
1342 Объявляет — NSString* FileToOpen = ( NSString* )CFFileName;
1343 Фрагмент с неоднозначным синтаксисом — if( [[FileToOpen lastPathComponent] isEqualToString: @"project.pbxproj"] || [[FileToOpen lastPathComponent] isEqualToString: @"contents.xcworkspacedata"] ) { // Xcode project is a special case where we don't open the project file itself, but the .xcodeproj folder containing it FileToOpen = [FileToOpen stringByDeletingLastPathComponent]; } bool Result = [[NSWorkspace sharedWorkspace] openURL: [NSURL fileURLWithPath:FileToOpen]]; CFRelease( CFFileName ); return Result;
```

<a id="sym-1197149"></a>

## FMacPlatformProcess::ExploreFolder

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1354 · function

```
void FMacPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

AST с фрагментами · строки 1354–1377

```
1356 Объявляет — extern void MainThreadCall(dispatch_block_t Block, bool const bWait, NSString* WaitMode);
1358 Операция — SCOPED_AUTORELEASE_POOL
1359 Объявляет — __block CFStringRef CFFilePath = FPlatformString::TCHARToCFString( FilePath );
1361 Фрагмент с неоднозначным синтаксисом — MainThreadCall(^
1362 Объявляет — BOOL IsDirectory = NO;
1363 Фрагмент с неоднозначным синтаксисом — if([[NSFileManager defaultManager] fileExistsAtPath:(NSString *)CFFilePath isDirectory:&IsDirectory]) { if(IsDirectory) { [[NSWorkspace sharedWorkspace] selectFile:nil inFileViewerRootedAtPath:(NSString *)CFFilePath]; } else { NSString* Directory = [(NSString *)CFFilePath stringByDeletingLastPathComponent]; [[NSWorkspace sharedWorkspace] selectFile:(NSString *)CFFilePath inFileViewerRootedAtPath:Directory]; } } CFRelease( CFFilePath ); }, false, nullptr);
```

<a id="sym-1197150"></a>

## FMacPlatformProcess::ClosePipe

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1379 · function

```
void FMacPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

AST с фрагментами · строки 1379–1392

```
1381 Операция — SCOPED_AUTORELEASE_POOL
1382 Если (ReadPipe)
1384   Вызывает close([(NSFileHandle*)ReadPipe fileDescriptor])
1385   Фрагмент с неоднозначным синтаксисом — [(NSFileHandle*)ReadPipe release]
1385   Операция — ;
1387 Если (WritePipe)
1389   Вызывает close([(NSFileHandle*)WritePipe fileDescriptor])
1390   Фрагмент с неоднозначным синтаксисом — [(NSFileHandle*)WritePipe release]
1390   Операция — ;
```

<a id="sym-1197151"></a>

## FMacPlatformProcess::CreatePipe

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1394 · function

```
bool FMacPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal)
```

AST с фрагментами · строки 1394–1415

```
1396 Операция — SCOPED_AUTORELEASE_POOL
1397 Объявляет — int pipefd[2];
1398 Вызывает pipe(pipefd)
1400 Если (bWritePipeLocal)
1402   Вызывает fcntl(pipefd[1], F_SETFL, O_CLOEXEC)
1404 Иначе
1407   Вызывает fcntl(pipefd[0], F_SETFL, O_CLOEXEC | O_NONBLOCK)
1411 Обновляет ReadPipe операцией = [[NSFileHandle alloc] initWithFileDescriptor: pipefd[0]]; с WritePipe
1414 Возвращает true
```

<a id="sym-1197152"></a>

## FMacPlatformProcess::ReadPipe

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1417 · function

```
FString FMacPlatformProcess::ReadPipe(void * ReadPipe)
```

AST с фрагментами · строки 1417–1443

```
1419 Операция — SCOPED_AUTORELEASE_POOL
1421 Объявляет — const int32 READ_SIZE = 8192;
1422 Объявляет — ANSICHAR Buffer[READ_SIZE+1];
1423 Объявляет — int32 BytesRead = 0;
1427 Объявляет — TAnsiStringBuilder<0> StringBuilder;
1429 Если (ReadPipe)
1431   Тело цикла — do
1433     Записывает в BytesRead значение read([(NSFileHandle*)ReadPipe fileDescriptor], Buffer, READ_SIZE)
1434     Если (BytesRead > 0)
1436       Записывает в Buffer[BytesRead] значение '\0'
1437       Вызывает StringBuilder.Append(Buffer, BytesRead)
1431   Условие продолжения — (BytesRead > 0)
1442 Возвращает FString((const UTF8CHAR*)*StringBuilder)
```

<a id="sym-1197153"></a>

## FMacPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1445 · function

```
bool FMacPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

AST с фрагментами · строки 1445–1472

```
1447 Операция — SCOPED_AUTORELEASE_POOL
1449 Объявляет — const int32 READ_SIZE = 32768;
1451 Если (ReadPipe)
1453   Вызывает Output.SetNumUninitialized(READ_SIZE)
1454   Объявляет — int32 BytesRead = 0;
1455   Записывает в BytesRead значение read([(NSFileHandle*)ReadPipe fileDescriptor], Output.GetData(), READ_SIZE)
1456   Если (BytesRead > 0)
1458     Если (BytesRead < READ_SIZE)
1460       Вызывает Output.SetNum(BytesRead)
1463     Возвращает true
1465   Иначе
1467     Вызывает Output.Empty()
1471 Возвращает false
```

<a id="sym-1197154"></a>

## FMacPlatformProcess::WritePipe

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1474 · function

```
bool FMacPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten)
```

AST с фрагментами · строки 1474–1500

```
1477 Объявляет — int32 MessageLen = Message.Len();
1478 Если ((MessageLen == 0) || (WritePipe == nullptr))
1480   Возвращает false
1484 Объявляет — const TCHAR* MessagePtr = *Message;
1485 Объявляет — int32 BytesAvailable = FPlatformString::ConvertedLength<UTF8CHAR>(MessagePtr, MessageLen);
1486 Объявляет — UTF8CHAR* Buffer = new UTF8CHAR[BytesAvailable + 2];
1487 Записывает в *FPlatformString::Convert(Buffer, BytesAvailable, MessagePtr, MessageLen) значение (UTF8CHAR)'\n'
1490 Объявляет — uint32 BytesWritten = write([(NSFileHandle*)WritePipe fileDescriptor], Buffer, BytesAvailable + 1);
1493 Если (OutWritten)
1495   Записывает в *OutWritten значение StringCast<TCHAR>(Buffer, BytesWritten).Get()
1498 Операция — delete[] Buffer
1499 Возвращает (BytesWritten == BytesAvailable)
```

<a id="sym-1197155"></a>

## FMacPlatformProcess::WritePipe

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1502 · function

```
bool FMacPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength)
```

AST с фрагментами · строки 1502–1520

```
1505 Если ((DataLength == 0) || (WritePipe == nullptr))
1507   Возвращает false
1511 Объявляет — uint32 BytesWritten = write([(NSFileHandle*)WritePipe fileDescriptor], Data, DataLength);
1514 Если (OutDataLength)
1516   Записывает в *OutDataLength значение (int32)BytesWritten
1519 Возвращает (BytesWritten == DataLength)
```

<a id="sym-1197156"></a>

## FMacPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1522 · function

```
bool FMacPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

AST · строки 1522–1539

```
1524 Объявляет — const FString ProcString = FPaths::GetCleanFilename(ProcName);
1525 Объявляет — uint32 ThisProcessID = getpid();
1527 Объявляет — FProcEnumerator ProcEnumerator;
1529 Цикл с условием — while (ProcEnumerator.MoveNext())
1531   Объявляет — auto Current = ProcEnumerator.GetCurrent();
1532   Если (Current.GetPID() != ThisProcessID && Current.GetName() == ProcString)
1534     Возвращает true
1538 Возвращает false
```

<a id="sym-1197157"></a>

## FMacPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1541 · function

```
FMacPlatformProcess::FProcEnumerator::FProcEnumerator()
```

Границы Ctags · строки 1541–1559

```
1543 Объявляет — int32 Mib[4] = { CTL_KERN, KERN_PROC, KERN_PROC_ALL, 0 };
1544 Объявляет — size_t BufferSize = 0;
1546 Записывает в Processes значение nullptr
1547 Записывает в ProcCount значение 0
1548 Записывает в CurrentProcIndex значение -1
1550 Если (sysctl(Mib, 4, NULL, &BufferSize, NULL, 0) != -1 && BufferSize > 0)
1552   Объявляет — char Buffer[MAC_MAX_PATH];
1553   Записывает в Processes значение (struct kinfo_proc*)FMemory::Malloc(BufferSize)
1554   Если (sysctl(Mib, 4, Processes, &BufferSize, NULL, 0) != -1)
1556     Записывает в ProcCount значение (uint32)(BufferSize / sizeof(struct kinfo_proc))
```

<a id="sym-1197158"></a>

## FMacPlatformProcess::FProcEnumerator::~FProcEnumerator

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1561 · function

```
FMacPlatformProcess::FProcEnumerator::~FProcEnumerator()
```

Границы Ctags · строки 1561–1567

```
1563 Если (Processes != nullptr)
1565   Вызывает FMemory::Free(Processes)
```

<a id="sym-1197159"></a>

## FMacPlatformProcess::FProcEnumInfo::FProcEnumInfo

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1569 · function

```
FMacPlatformProcess::FProcEnumInfo::FProcEnumInfo(struct kinfo_proc InProcInfo)
```

Границы Ctags · строки 1569–1573

```
1571 Пустое тело функции.
```

<a id="sym-1197160"></a>

## FMacPlatformProcess::FProcEnumerator::MoveNext

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1575 · function

```
bool FMacPlatformProcess::FProcEnumerator::MoveNext()
```

Границы Ctags · строки 1575–1584

```
1577 Если (CurrentProcIndex == ProcCount)
1579   Возвращает false
1582 Операция — ++CurrentProcIndex
1583 Возвращает true
```

<a id="sym-1197161"></a>

## FMacPlatformProcess::FProcEnumerator::GetCurrent

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1586 · function

```
FMacPlatformProcess::FProcEnumInfo FMacPlatformProcess::FProcEnumerator::GetCurrent() const
```

Возвращает результат FProcEnumInfo с аргументами Processes[CurrentProcIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1586–1589

```
1588 Возвращает FProcEnumInfo(Processes[CurrentProcIndex])
```

<a id="sym-1197162"></a>

## FMacPlatformProcess::FProcEnumInfo::GetPID

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1591 · function

```
uint32 FMacPlatformProcess::FProcEnumInfo::GetPID() const
```

Границы Ctags · строки 1591–1594

```
1593 Возвращает ProcInfo.kp_proc.p_pid
```

<a id="sym-1197163"></a>

## FMacPlatformProcess::FProcEnumInfo::GetParentPID

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1596 · function

```
uint32 FMacPlatformProcess::FProcEnumInfo::GetParentPID() const
```

Границы Ctags · строки 1596–1599

```
1598 Возвращает ProcInfo.kp_eproc.e_ppid
```

<a id="sym-1197164"></a>

## FMacPlatformProcess::FProcEnumInfo::GetFullPath

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1601 · function

```
FString FMacPlatformProcess::FProcEnumInfo::GetFullPath() const
```

Границы Ctags · строки 1601–1607

```
1603 Объявляет — char Buffer[MAC_MAX_PATH];
1604 Вызывает proc_pidpath(GetPID(), Buffer, sizeof(Buffer))
1606 Возвращает Buffer
```

<a id="sym-1197165"></a>

## FMacPlatformProcess::FProcEnumInfo::GetName

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1609 · function

```
FString FMacPlatformProcess::FProcEnumInfo::GetName() const
```

Границы Ctags · строки 1609–1612

```
1611 Возвращает FPaths::GetCleanFilename(GetFullPath())
```

<a id="sym-1197166"></a>

## FMacPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1614 · function

```
FRunnableThread * FMacPlatformProcess::CreateRunnableThread()
```

AST · строки 1614–1617

```
1616 Возвращает new FRunnableThreadApple()
```

<a id="sym-1197167"></a>

## FMacPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Private/Mac/MacPlatformProcess.cpp, строка 1619 · function

```
void FMacPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

AST · строки 1619–1627

```
1621 Если ( AffinityMask != FPlatformAffinity::GetNoAffinityMask() )
1623   Объявляет — thread_affinity_policy AP;
1624   Записывает в AP.affinity_tag значение AffinityMask
1625   Вызывает thread_policy_set(pthread_mach_thread_np(pthread_self()), THREAD_AFFINITY_POLICY, (integer_t*)&AP, THREAD_AFFINITY_POLICY_COUNT)
```

<a id="sym-1197168"></a>

## FMacSemaphore::FMacSemaphore

Source/Runtime/Core/Private/Mac/MacSemaphore.cpp, строка 7 · function

```
FMacSemaphore::FMacSemaphore(int32 InitialCount,int32)
```

AST · строки 7–11

```
8 Инициализирует — : Semaphore((dispatch_semaphore_t)dispatch_semaphore_create(InitialCount))
10 Вызывает checkfSlow(InitialCount >= 0, TEXT("Semaphore's initial count must be non negative value: %d"), InitialCount)
```

<a id="sym-1197169"></a>

## FMacSemaphore::~FMacSemaphore

Source/Runtime/Core/Private/Mac/MacSemaphore.cpp, строка 13 · function

```
FMacSemaphore::~FMacSemaphore()
```

AST · строки 13–16

```
15 Вызывает dispatch_release((dispatch_semaphore_t)Semaphore)
```

<a id="sym-1197170"></a>

## FMacSemaphore::Acquire

Source/Runtime/Core/Private/Mac/MacSemaphore.cpp, строка 18 · function

```
void FMacSemaphore::Acquire()
```

AST · строки 18–22

```
20 Объявляет — intptr_t Res = dispatch_semaphore_wait((dispatch_semaphore_t)Semaphore, DISPATCH_TIME_FOREVER);
21 Вызывает checkfSlow(Res == 0, TEXT("Acquiring semaphore failed"))
```

<a id="sym-1197171"></a>

## FMacSemaphore::TryAcquire

Source/Runtime/Core/Private/Mac/MacSemaphore.cpp, строка 24 · function

```
bool FMacSemaphore::TryAcquire(FTimespan Timeout)
```

AST · строки 24–29

```
26 Объявляет — dispatch_time_t TS = dispatch_time(DISPATCH_TIME_NOW, (int64)Timeout.GetTotalMicroseconds() * 1000);
27 Объявляет — intptr_t Res = dispatch_semaphore_wait((dispatch_semaphore_t)Semaphore, TS);
28 Возвращает Res == 0
```

<a id="sym-1197172"></a>

## FMacSemaphore::Release

Source/Runtime/Core/Private/Mac/MacSemaphore.cpp, строка 31 · function

```
void FMacSemaphore::Release(int32 Count)
```

AST · строки 31–38

```
33 Вызывает checkfSlow(Count > 0, TEXT("Releasing semaphore with Count = %d, that should be greater than 0"), Count)
34 Цикл — for (int i = 0; i != Count; ++i)
36   Вызывает dispatch_semaphore_signal((dispatch_semaphore_t)Semaphore)
```

<a id="sym-1197173"></a>

## ExpressionParser::GetLocalizedNumberFormattingRules

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 28 · function

```
const FDecimalNumberFormattingRules & ExpressionParser::GetLocalizedNumberFormattingRules()
```

Границы Ctags · строки 28–35

```
30 Объявляет — bool bShouldUseLocalizedNumericInput = false;
31 Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedNumericInput"), bShouldUseLocalizedNumericInput, GIsEditor ? GEditorSettingsIni : GGameUserSettingsIni)
32 Возвращает bShouldUseLocalizedNumericInput ? FInternationalization::Get().GetCurrentLocale()->GetDecimalNumberFormattingRules() : FastDecimalFormat::GetCultureAgnosticFormattingRules()
```

<a id="sym-1197174"></a>

## ExpressionParser::ParseNumberWithFallback

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 37 · function

```
TOptional<FStringToken> ExpressionParser::ParseNumberWithFallback(const FTokenStream & InStream,const FDecimalNumberFormattingRules & InPrimaryFormattingRules,const FDecimalNumberFormattingRules & InFallbackFormattingRules,FStringToken * Accumulate,double * OutValue)
```

AST · строки 37–68

```
41 Объявляет — double PrimaryValue = 0.0;
42 Объявляет — int32 PrimaryParsedLen = 0;
43 Вызывает FastDecimalFormat::StringToNumber(InStream.GetRead(), UE_PTRDIFF_TO_INT32(InStream.GetEnd() - InStream.GetRead()), InPrimaryFormattingRules, FNumberParsingOptions::DefaultNoGrouping(), PrimaryValue, &PrimaryParsedLen)
45 Объявляет — double FallbackValue = 0.0;
46 Объявляет — int32 FallbackParsedLen = 0;
47 Вызывает FastDecimalFormat::StringToNumber(InStream.GetRead(), UE_PTRDIFF_TO_INT32(InStream.GetEnd() - InStream.GetRead()), InFallbackFormattingRules, FNumberParsingOptions::DefaultNoGrouping(), FallbackValue, &FallbackParsedLen)
50 Если (FallbackParsedLen <= PrimaryParsedLen)
52   Если (OutValue)
54     Записывает в *OutValue значение PrimaryValue
57   Возвращает PrimaryParsedLen > 0 ? InStream.GenerateToken(PrimaryParsedLen) : TOptional<FStringToken>()
59 Иначе
61   Если (OutValue)
63     Записывает в *OutValue значение FallbackValue
66   Возвращает FallbackParsedLen > 0 ? InStream.GenerateToken(FallbackParsedLen) : TOptional<FStringToken>()
```

<a id="sym-1197175"></a>

## ExpressionParser::ParseNumberWithRules

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 70 · function

```
TOptional<FStringToken> ExpressionParser::ParseNumberWithRules(const FTokenStream & InStream,const FDecimalNumberFormattingRules & InFormattingRules,FStringToken * Accumulate,double * OutValue)
```

AST · строки 70–84

```
74 Объявляет — double Value = 0.0;
75 Объявляет — int32 ParsedLen = 0;
76 Вызывает FastDecimalFormat::StringToNumber(InStream.GetRead(), UE_PTRDIFF_TO_INT32(InStream.GetEnd() - InStream.GetRead()), InFormattingRules, FNumberParsingOptions::DefaultNoGrouping(), Value, &ParsedLen)
78 Если (OutValue)
80   Записывает в *OutValue значение Value
83 Возвращает ParsedLen > 0 ? InStream.GenerateToken(ParsedLen) : TOptional<FStringToken>()
```

<a id="sym-1197176"></a>

## ExpressionParser::ParseLocalizedNumberWithAgnosticFallback

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 86 · function

```
TOptional<FStringToken> ExpressionParser::ParseLocalizedNumberWithAgnosticFallback(const FTokenStream & InStream,FStringToken * Accumulate,double * OutValue)
```

AST · строки 86–89

```
88 Возвращает ParseNumberWithFallback(InStream, GetLocalizedNumberFormattingRules(), FastDecimalFormat::GetCultureAgnosticFormattingRules(), Accumulate, OutValue)
```

<a id="sym-1197177"></a>

## ExpressionParser::ParseLocalizedNumber

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 91 · function

```
TOptional<FStringToken> ExpressionParser::ParseLocalizedNumber(const FTokenStream & InStream,FStringToken * Accumulate,double * OutValue)
```

AST · строки 91–94

```
93 Возвращает ParseNumberWithRules(InStream, GetLocalizedNumberFormattingRules(), Accumulate, OutValue)
```

<a id="sym-1197178"></a>

## ExpressionParser::ParseNumber

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 96 · function

```
TOptional<FStringToken> ExpressionParser::ParseNumber(const FTokenStream & InStream,FStringToken * Accumulate,double * OutValue)
```

AST · строки 96–99

```
98 Возвращает ParseNumberWithRules(InStream, FastDecimalFormat::GetCultureAgnosticFormattingRules(), Accumulate, OutValue)
```

<a id="sym-1197179"></a>

## ExpressionParser::ConsumeNumberWithRules

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 101 · function

```
TOptional<FExpressionError> ExpressionParser::ConsumeNumberWithRules(FExpressionTokenConsumer & Consumer,const FDecimalNumberFormattingRules & InFormattingRules)
```

AST · строки 101–114

```
103 Объявляет — auto& Stream = Consumer.GetStream();
105 Объявляет — double Value = 0.0;
106 Объявляет — TOptional<FStringToken> Token = ParseNumberWithRules(Stream, InFormattingRules, nullptr, &Value);
108 Если (Token.IsSet())
110   Вызывает Consumer.Add(Token.GetValue(), FExpressionNode(Value))
113 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1197180"></a>

## ExpressionParser::ConsumeLocalizedNumberWithAgnosticFallback

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 116 · function

```
TOptional<FExpressionError> ExpressionParser::ConsumeLocalizedNumberWithAgnosticFallback(FExpressionTokenConsumer & Consumer)
```

AST · строки 116–129

```
118 Объявляет — auto& Stream = Consumer.GetStream();
120 Объявляет — double Value = 0.0;
121 Объявляет — TOptional<FStringToken> Token = ParseLocalizedNumberWithAgnosticFallback(Stream, nullptr, &Value);
123 Если (Token.IsSet())
125   Вызывает Consumer.Add(Token.GetValue(), FExpressionNode(Value))
128 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1197181"></a>

## ExpressionParser::ConsumeLocalizedNumber

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 131 · function

```
TOptional<FExpressionError> ExpressionParser::ConsumeLocalizedNumber(FExpressionTokenConsumer & Consumer)
```

AST · строки 131–134

```
133 Возвращает ConsumeNumberWithRules(Consumer, GetLocalizedNumberFormattingRules())
```

<a id="sym-1197182"></a>

## ExpressionParser::ConsumeNumber

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 136 · function

```
TOptional<FExpressionError> ExpressionParser::ConsumeNumber(FExpressionTokenConsumer & Consumer)
```

AST · строки 136–139

```
138 Возвращает ConsumeNumberWithRules(Consumer, FastDecimalFormat::GetCultureAgnosticFormattingRules())
```

<a id="sym-1197183"></a>

## FBasicMathExpressionEvaluator::DefineArithmeticTokens

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 142 · function

```
void FBasicMathExpressionEvaluator::DefineArithmeticTokens(FTokenDefinitions & TokenDefinitions)
```

AST · строки 142–157

```
144 Объявляет — using namespace ExpressionParser;
146 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FPlusEquals>)
147 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FMinusEquals>)
148 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FStarEquals>)
149 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FForwardSlashEquals>)
150 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FPlus>)
151 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FMinus>)
152 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FStar>)
153 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FForwardSlash>)
154 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FPercent>)
155 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSquareRoot>)
156 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FPower>)
```

<a id="sym-1197184"></a>

## FBasicMathExpressionEvaluator::DefineArithmeticOperators

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 159 · function

```
void FBasicMathExpressionEvaluator::DefineArithmeticOperators(FExpressionGrammar & Grammar)
```

AST · строки 159–175

```
161 Объявляет — using namespace ExpressionParser;
163 Вызывает Grammar.DefinePreUnaryOperator<FPlus>()
164 Вызывает Grammar.DefinePreUnaryOperator<FMinus>()
165 Вызывает Grammar.DefinePreUnaryOperator<FSquareRoot>()
168 Вызывает Grammar.DefineBinaryOperator<FPlus>(5, EAssociativity::LeftToRight)
169 Вызывает Grammar.DefineBinaryOperator<FMinus>(5, EAssociativity::LeftToRight)
170 Вызывает Grammar.DefineBinaryOperator<FStar>(4, EAssociativity::LeftToRight)
171 Вызывает Grammar.DefineBinaryOperator<FForwardSlash>(4, EAssociativity::LeftToRight)
172 Вызывает Grammar.DefineBinaryOperator<FPercent>(4, EAssociativity::LeftToRight)
173 Вызывает Grammar.DefineBinaryOperator<FPower>(3)
```

<a id="sym-1197185"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 177 · function

```
void FBasicMathExpressionEvaluator::MapArithmeticOperators(FOperatorJumpTable & JumpTable)
```

AST · строки 177–206

```
179 Объявляет — using namespace ExpressionParser;
181 Вызывает JumpTable.MapPreUnary<FPlus>([](double N) { return N; })
182 Вызывает JumpTable.MapPreUnary<FMinus>([](double N) { return -N; })
183 Вызывает JumpTable.MapPreUnary<FSquareRoot>([](double A) { return double(FMath::Sqrt((float)A)); })
185 Вызывает JumpTable.MapBinary<FPlus>([](double A, double B) { return A + B; })
186 Вызывает JumpTable.MapBinary<FMinus>([](double A, double B) { return A - B; })
187 Вызывает JumpTable.MapBinary<FStar>([](double A, double B) { return A * B; })
188 Вызывает JumpTable.MapBinary<FPower>([](double A, double B) { return double(FMath::Pow((float)A, (float)B)); })
190 Вызывает JumpTable.MapBinary<FForwardSlash>([](double A, double B) -> FExpressionResult { if (B == 0) { return MakeError(LOCTEXT("DivisionByZero", "Division by zero")); } return MakeValue(A / B); })
198 Вызывает JumpTable.MapBinary<FPercent>([](double A, double B) -> FExpressionResult { if (B == 0) { return MakeError(LOCTEXT("ModZero", "Modulo zero")); } return MakeValue(double(FMath::Fmod((float)A, (float)B))); //@TODO: FLOATPRECISION: Needs a double version of FMod })
```

<a id="sym-1197186"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30102

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 181 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30102(double N)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — []
181 Возвращает N
```

<a id="sym-1197187"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30202

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 182 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30202(double N)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — []
182 Возвращает -N
```

<a id="sym-1197188"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30302

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 183 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30302(double A)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Возвращает double(FMath::Sqrt((float)A))
```

<a id="sym-1197189"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30402

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 185 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30402(double A, double B)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Возвращает A + B
```

<a id="sym-1197190"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30502

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 186 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30502(double A, double B)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Возвращает A - B
```

<a id="sym-1197191"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30602

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 187 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30602(double A, double B)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — []
187 Возвращает A * B
```

<a id="sym-1197192"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30702

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 188 · function

```
FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30702(double A, double B)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает double(FMath::Pow((float)A, (float)B))
```

<a id="sym-1197193"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30802

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 190 · function

```
FExpressionResult FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30802(double A, double B)
```

Лямбда AST · строки 190–197

```
190 Захват лямбды — []
191 Если (B == 0)
193   Возвращает MakeError(LOCTEXT("DivisionByZero", "Division by zero"))
196 Возвращает MakeValue(A / B)
```

<a id="sym-1197194"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30902

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 198 · function

```
FExpressionResult FBasicMathExpressionEvaluator::MapArithmeticOperators::__anonf15e7ab30902(double A, double B)
```

Лямбда AST · строки 198–205

```
198 Захват лямбды — []
199 Если (B == 0)
201   Возвращает MakeError(LOCTEXT("ModZero", "Modulo zero"))
204 Возвращает MakeValue(double(FMath::Fmod((float)A, (float)B)))
```

<a id="sym-1197195"></a>

## FBasicMathExpressionEvaluator::FBasicMathExpressionEvaluator

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 208 · function

```
FBasicMathExpressionEvaluator::FBasicMathExpressionEvaluator()
```

AST · строки 208–222

```
210 Объявляет — using namespace ExpressionParser;
212 Вызывает TokenDefinitions.IgnoreWhitespace()
213 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSubExpressionStart>)
214 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSubExpressionEnd>)
215 Вызывает DefineArithmeticTokens(TokenDefinitions)
216 Вызывает TokenDefinitions.DefineToken(&ConsumeLocalizedNumberWithAgnosticFallback)
218 Вызывает Grammar.DefineGrouping<FSubExpressionStart, FSubExpressionEnd>()
219 Вызывает DefineArithmeticOperators(Grammar)
221 Вызывает MapArithmeticOperators(JumpTable)
```

<a id="sym-1197196"></a>

## FBasicMathExpressionEvaluator::Evaluate

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 224 · function

```
TValueOrError<double,FExpressionError> FBasicMathExpressionEvaluator::Evaluate(const TCHAR * InExpression,double InExistingValue) const
```

AST · строки 224–291

```
226 Объявляет — using namespace ExpressionParser;
228 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TokenDefinitions);
229 Если (!LexResult.IsValid())
231   Возвращает MakeError(LexResult.StealError())
235 Объявляет — TArray<FExpressionToken> Tokens = LexResult.StealValue();
236 Если (Tokens.Num())
238   Объявляет — FStringToken Context = Tokens[0].Context;
239   Объявляет — const FExpressionNode& FirstNode = Tokens[0].Node;
240   Объявляет — bool WasOpAssign = true;
242   Если (FirstNode.Cast<FPlusEquals>())
244     Вызывает Tokens.Insert(FExpressionToken(Context, FPlus()), 0)
246   Иначе
246     Если (FirstNode.Cast<FMinusEquals>())
248       Вызывает Tokens.Insert(FExpressionToken(Context, FMinus()), 0)
250     Иначе
250       Если (FirstNode.Cast<FStarEquals>())
252         Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), 0)
254       Иначе
254         Если (FirstNode.Cast<FForwardSlashEquals>())
256           Вызывает Tokens.Insert(FExpressionToken(Context, FForwardSlash()), 0)
258         Иначе
260           Записывает в WasOpAssign значение false
263   Если (WasOpAssign)
265     Вызывает Tokens.Insert(FExpressionToken(Context, InExistingValue), 0)
266     Вызывает Tokens.RemoveAt(2, EAllowShrinking::No)
270 Объявляет — TValueOrError<TArray<FCompiledToken>, FExpressionError> CompilationResult = ExpressionParser::Compile(MoveTemp(Tokens), Grammar);
271 Если (!CompilationResult.IsValid())
273   Возвращает MakeError(CompilationResult.StealError())
276 Объявляет — TOperatorEvaluationEnvironment<> Env(JumpTable, nullptr);
277 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(CompilationResult.GetValue(), Env);
278 Если (!Result.IsValid())
280   Возвращает MakeError(Result.GetError())
283 Объявляет — auto& Node = Result.GetValue();
285 Если (const auto* Numeric = Node.Cast<double>())
287   Возвращает MakeValue(*Numeric)
290 Возвращает MakeError(LOCTEXT("UnrecognizedResult", "Unrecognized result returned from expression"))
```

<a id="sym-1197197"></a>

## TestExpression

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 295 · function

```
bool TestExpression(FAutomationTestBase * Test,const TCHAR * Expression,double Expected)
```

AST · строки 295–313

```
297 Объявляет — FBasicMathExpressionEvaluator Parser;
299 Объявляет — TValueOrError<double, FExpressionError> Result = Parser.Evaluate(Expression);
300 Если (!Result.IsValid())
302   Вызывает Test->AddError(Result.GetError().Text.ToString())
303   Возвращает false
306 Если (Result.GetValue() != Expected)
308   Вызывает Test->AddError(FString::Printf(TEXT("'%s' evaluation results: %.f != %.f"), Expression, Result.GetValue(), Expected))
309   Возвращает false
312 Возвращает true
```

<a id="sym-1197198"></a>

## TestInvalidExpression

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 315 · function

```
bool TestInvalidExpression(FAutomationTestBase * Test,const TCHAR * Expression)
```

AST · строки 315–326

```
317 Объявляет — FBasicMathExpressionEvaluator Parser;
319 Объявляет — TValueOrError<double, FExpressionError> Result = Parser.Evaluate(Expression);
320 Если (Result.IsValid())
322   Возвращает false
325 Возвращает true
```

<a id="sym-1197199"></a>

## FBasicMathExpressionEvaluatorTest::RunTest

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 331 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBasicMathExpressionEvaluatorTest,"System.Core.Math.Evaluate.Valid Expressions",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBasicMathExpressionEvaluatorTest::RunTest(const FString & Parameters)
```

AST · строки 331–355

```
333 Вызывает TestTrue(TEXT("Valid expression, '+1', evaluated incorrectly."), TestExpression(this, TEXT("+1"), 1))
334 Вызывает TestTrue(TEXT("Valid expression, '-20', evaluated incorrectly."), TestExpression(this, TEXT("-20"), -20))
335 Вызывает TestTrue(TEXT("Valid expression, '-+-2', evaluated incorrectly."), TestExpression(this, TEXT("-+-2"), 2))
336 Вызывает TestTrue(TEXT("Valid expression, '1 + 2', evaluated incorrectly."), TestExpression(this, TEXT("1 + 2"), 3))
337 Вызывает TestTrue(TEXT("Valid expression, '1+2*3', evaluated incorrectly."), TestExpression(this, TEXT("1+2*3"), 7))
338 Вызывает TestTrue(TEXT("Valid expression, '1+2*3*4+1', evaluated incorrectly."), TestExpression(this, TEXT("1+2*3*4+1"), 1 + 2 * 3 * 4 + 1))
339 Вызывает TestTrue(TEXT("Valid expression, '1*2+3', evaluated incorrectly."), TestExpression(this, TEXT("1*2+3"), 1 * 2 + 3))
340 Вызывает TestTrue(TEXT("Valid expression, '1+2*3*4+1', evaluated incorrectly."), TestExpression(this, TEXT("1+2*3*4+1"), 1 + 2 * 3 * 4 + 1))
341 Вызывает TestTrue(TEXT("Valid expression, '8-4+3', evaluated incorrectly."), TestExpression(this, TEXT("8-4+3"), 8 - 4 + 3))
343 Вызывает TestTrue(TEXT("Valid expression, '2^2', evaluated incorrectly."), TestExpression(this, TEXT("2^2"), 4))
344 Вызывает TestTrue(TEXT("Valid expression, '2^(2*3)', evaluated incorrectly."), TestExpression(this, TEXT("2^(2*3)"), 64))
345 Вызывает TestTrue(TEXT("Valid expression, '2^2*3', evaluated incorrectly."), TestExpression(this, TEXT("2^2*3"), 12))
346 Вызывает TestTrue(TEXT("Valid expression, 'sqrt(4)', evaluated incorrectly."), TestExpression(this, TEXT("sqrt(4)"), 2))
347 Вызывает TestTrue(TEXT("Valid expression, '4*sqrt(4)+10', evaluated incorrectly."), TestExpression(this, TEXT("4*sqrt(4)+10"), 18))
348 Вызывает TestTrue(TEXT("Valid expression, '8%6', evaluated incorrectly."), TestExpression(this, TEXT("8%6"), 2))
350 Вызывает TestTrue(TEXT("Valid expression, '100-20-10-10', evaluated incorrectly."), TestExpression(this, TEXT("100-20-10-10"), 100 - 20 - 10 - 10))
351 Вызывает TestTrue(TEXT("Valid expression, '100-(20-10)-10', evaluated incorrectly."), TestExpression(this, TEXT("100-(20-10)-10"), 100 - (20 - 10) - 10))
352 Вызывает TestTrue(TEXT("Valid expression, '100/2/5', evaluated incorrectly."), TestExpression(this, TEXT("100/2/5"), 100 / 2 / 5))
354 Возвращает true
```

<a id="sym-1197200"></a>

## FBasicMathExpressionEvaluatorWhitespaceExpressionsTest::RunTest

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 359 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBasicMathExpressionEvaluatorWhitespaceExpressionsTest,"System.Core.Math.Evaluate.Valid Expressions With Whitespaces",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBasicMathExpressionEvaluatorWhitespaceExpressionsTest::RunTest(const FString & Parameters)
```

AST · строки 359–364

```
361 Вызывает TestTrue(TEXT("Expression with leading and trailing whitespaces was not evaluated correctly."), TestExpression(this, TEXT(" 1+2 "), 1 + 2))
363 Возвращает true
```

<a id="sym-1197201"></a>

## FBasicMathExpressionEvaluatorGroupedExpressionsTest::RunTest

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 368 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBasicMathExpressionEvaluatorGroupedExpressionsTest,"System.Core.Math.Evaluate.Valid Grouped Expressions",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBasicMathExpressionEvaluatorGroupedExpressionsTest::RunTest(const FString & Parameters)
```

AST · строки 368–376

```
370 Вызывает TestTrue(TEXT("Valid grouped expression, '(1+2)*3*4+1', evaluated incorrectly."), TestExpression(this, TEXT("(1+2)*3*4+1"), (1 + 2) * 3 * 4 + 1))
371 Вызывает TestTrue(TEXT("Valid grouped expression, '(1+2)*3*(4+1)', evaluated incorrectly."), TestExpression(this, TEXT("(1+2)*3*(4+1)"), (1 + 2) * 3 * (4 + 1)))
372 Вызывает TestTrue(TEXT("Valid grouped expression, '((1+2) / (3+1) + 2) * 3', evaluated incorrectly."), TestExpression(this, TEXT("((1+2) / (3+1) + 2) * 3"), ((1.0 + 2) / (3 + 1) + 2) * 3))
373 Вызывает TestTrue(TEXT("Valid grouped expression, '8 / 2 * (2 + 2)', evaluated incorrectly."), TestExpression(this, TEXT("8 / 2 * (2 + 2)"), 8 / 2 * (2 + 2)))
375 Возвращает true
```

<a id="sym-1197202"></a>

## FBasicMathExpressionEvaluatorInvalidExpressionTest::RunTest

Source/Runtime/Core/Private/Math/BasicMathExpressionEvaluator.cpp, строка 382 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBasicMathExpressionEvaluatorInvalidExpressionTest,"System.Core.Math.Evaluate.Invalid Expressions",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBasicMathExpressionEvaluatorInvalidExpressionTest::RunTest(const FString & Parameters)
```

AST · строки 382–391

```
384 Вызывает TestTrue(TEXT("The invalid math expression, 'gobbledegook', did not report an error."), TestInvalidExpression(this, TEXT("gobbledegook")))
385 Вызывает TestTrue(TEXT("The invalid math expression, '50**10', did not report an error."), TestInvalidExpression(this, TEXT("50**10")))
386 Вызывает TestTrue(TEXT("The invalid math expression, '*1', did not report an error."), TestInvalidExpression(this, TEXT("*1")))
387 Вызывает TestTrue(TEXT("The invalid math expression, '+', did not report an error."), TestInvalidExpression(this, TEXT("+")))
388 Вызывает TestTrue(TEXT("The invalid math expression, '{+}', did not report an error."), TestInvalidExpression(this, TEXT("+")))
390 Возвращает true
```

<a id="sym-1197203"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 41 · function

```
FLinearColor::FLinearColor(const FVector3f & Vector)
```

AST · строки 41–46

```
41 Инициализирует — : R(Vector.X), G(Vector.Y), B(Vector.Z), A(1.0f)
46 Пустое тело функции.
```

<a id="sym-1197204"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 48 · function

```
FLinearColor::FLinearColor(const FVector3d & Vector)
```

AST · строки 48–53

```
48 Инициализирует — : R((float)Vector.X), G((float)Vector.Y), B((float)Vector.Z), A(1.0f)
53 Пустое тело функции.
```

<a id="sym-1197205"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 55 · function

```
FLinearColor::FLinearColor(const FVector4f & Vector)
```

AST · строки 55–60

```
55 Инициализирует — : R(Vector.X), G(Vector.Y), B(Vector.Z), A(Vector.W)
60 Пустое тело функции.
```

<a id="sym-1197206"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 62 · function

```
FLinearColor::FLinearColor(const FVector4d & Vector)
```

AST · строки 62–67

```
62 Инициализирует — : R((float)Vector.X), G((float)Vector.Y), B((float)Vector.Z), A((float)Vector.W)
67 Пустое тело функции.
```

<a id="sym-1197207"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 69 · function

```
FLinearColor::FLinearColor(const FFloat16Color & C)
```

AST · строки 69–72

```
71 Записывает в *this значение C.GetFloats()
```

<a id="sym-1197208"></a>

## FLinearColor::FromPow22Color

Source/Runtime/Core/Private/Math/Color.cpp, строка 74 · function

```
FLinearColor FLinearColor::FromPow22Color(const FColor & Color)
```

AST · строки 74–83

```
76 Объявляет — FLinearColor LinearColor;
77 Записывает в LinearColor.R значение Pow22OneOver255Table[Color.R]
78 Записывает в LinearColor.G значение Pow22OneOver255Table[Color.G]
79 Записывает в LinearColor.B значение Pow22OneOver255Table[Color.B]
80 Записывает в LinearColor.A значение float(Color.A) * (1.0f / 255.0f)
82 Возвращает LinearColor
```

<a id="sym-1197209"></a>

## FLinearColor::ToRGBE

Source/Runtime/Core/Private/Math/Color.cpp, строка 89 · function

```
FColor FLinearColor::ToRGBE() const
```

AST · строки 89–119

```
91 Объявляет — const float Primary = FMath::Max3( R, G, B );
93 Если ( Primary < 1E-32f )
95   Возвращает FColor(0,0,0,0)
97 Иначе
102   Объявляет — const float NonNegativeR = FMath::Max(R,0.f);
103   Объявляет — const float NonNegativeG = FMath::Max(G,0.f);
104   Объявляет — const float NonNegativeB = FMath::Max(B,0.f);
108   Объявляет — int32 Exponent = 1 + (int32)logbf(Primary);
109   Объявляет — const float Scale = ldexpf(1.f, -Exponent + 8);
111   Объявляет — FColor Color;
113   Записывает в Color.R значение IntCastChecked<uint8>( (int)(NonNegativeR * Scale) )
114   Записывает в Color.G значение IntCastChecked<uint8>( (int)(NonNegativeG * Scale) )
115   Записывает в Color.B значение IntCastChecked<uint8>( (int)(NonNegativeB * Scale) )
116   Записывает в Color.A значение IntCastChecked<uint8>( Exponent + 128 )
117   Возвращает Color
```

<a id="sym-1197210"></a>

## stbir__linear_to_srgb_uchar_fast

Source/Runtime/Core/Private/Math/Color.cpp, строка 153 · function

```
uint8 stbir__linear_to_srgb_uchar_fast(float in)
```

AST · строки 153–177

```
155 Объявляет — static const stbir__FP32 almostone = { 0x3f7fffff };
156 Объявляет — static const stbir__FP32 minval = { (127-13) << 23 };
157 Объявляет — uint32 tab,bias,scale,t;
158 Объявляет — stbir__FP32 f;
163 Если (!(in > minval.f))
164   Записывает в in значение minval.f
165 Если (in > almostone.f)
166   Записывает в in значение almostone.f
169 Записывает в f.f значение in
170 Записывает в tab значение stb_fp32_to_srgb8_tab4[(f.u - minval.u) >> 20]
171 Записывает в bias значение (tab >> 16) << 9
172 Записывает в scale значение tab & 0xffff
175 Записывает в t значение (f.u >> 12) & 0xff
176 Возвращает (uint8) ((bias + scale*t) >> 16)
```

<a id="sym-1197211"></a>

## ConvertLinearToSRGBSSE2

Source/Runtime/Core/Private/Math/Color.cpp, строка 181 · function

```
FColor ConvertLinearToSRGBSSE2(const FLinearColor & InColor)
```

AST · строки 181–246

```
183 Объявляет — const VectorRegister4Float InRGBA = VectorLoad(&InColor.Component(0));
191 Объявляет — const VectorRegister4Float AlmostOne = VectorCastIntToFloat(VectorIntSet1(0x3f7fffff));
192 Объявляет — const VectorRegister4Int MinValInt = VectorIntSet1((127 - 13) << 23);
193 Объявляет — const VectorRegister4Float MinValFlt = VectorCastIntToFloat(MinValInt);
195 Объявляет — const VectorRegister4Float InClamped = VectorMin(VectorMax(InRGBA, MinValFlt), AlmostOne);
200 Объявляет — const VectorRegister4Int TabIndexVec = _mm_srli_epi32(_mm_sub_epi32(_mm_castps_si128(InClamped), MinValInt), 20);
206 Объявляет — const VectorRegister4Int TabValR = _mm_cvtsi32_si128(stb_fp32_to_srgb8_tab4[(uint32)_mm_cvtsi128_si32(TabIndexVec)]);
207 Объявляет — const VectorRegister4Int TabValG = _mm_cvtsi32_si128(stb_fp32_to_srgb8_tab4[(uint32)_mm_extract_epi16(TabIndexVec, 2)]);
208 Объявляет — const VectorRegister4Int TabValB = _mm_cvtsi32_si128(stb_fp32_to_srgb8_tab4[(uint32)_mm_extract_epi16(TabIndexVec, 4)]);
211 Объявляет — const VectorRegister4Int TabValRG = _mm_unpacklo_epi32(TabValR, TabValG);
212 Объявляет — const VectorRegister4Int TabValsRGB = _mm_unpacklo_epi64(TabValRG, TabValB);
218 Объявляет — const VectorRegister4Int MantissaLerpFactor = _mm_and_si128(_mm_srli_epi32(_mm_castps_si128(InClamped), 12), _mm_set1_epi32(0xff));
219 Объявляет — const VectorRegister4Int FinalMultiplier = _mm_or_si128(MantissaLerpFactor, _mm_set1_epi32(512 << 16));
228 Объявляет — const VectorRegister4Int InterpolatedRGB = _mm_srli_epi32(_mm_madd_epi16(TabValsRGB, FinalMultiplier), 16);
233 Объявляет — const VectorRegister4Float ScaledBiasedA = _mm_add_ps(_mm_mul_ps(InClamped, _mm_setr_ps(0.f, 0.f, 0.f, 255.f)), _mm_set1_ps(0.5f));
234 Объявляет — const VectorRegister4Int FinalA = _mm_cvttps_epi32(ScaledBiasedA);
239 Объявляет — const VectorRegister4Int FinalRGBA = _mm_or_si128(InterpolatedRGB, FinalA);
240 Объявляет — const VectorRegister4Int FinalBGRA = _mm_shuffle_epi32(FinalRGBA, _MM_SHUFFLE(3, 0, 1, 2));
242 Объявляет — const VectorRegister4Int Packed16 = _mm_packs_epi32(FinalBGRA, FinalBGRA);
243 Объявляет — const VectorRegister4Int Packed8 = _mm_packus_epi16(Packed16, Packed16);
245 Возвращает FColor((uint32)_mm_cvtsi128_si32(Packed8))
```

<a id="sym-1197212"></a>

## FLinearColor::ToFColorSRGB

Source/Runtime/Core/Private/Math/Color.cpp, строка 251 · function

```
FColor FLinearColor::ToFColorSRGB() const
```

AST · строки 251–267

```
257 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY && PLATFORM_ENABLE_VECTORINTRINSICS
258   Возвращает ConvertLinearToSRGBSSE2(*this)
259   Ветка препроцессора — #else
260     Возвращает FColor( stbir__linear_to_srgb_uchar_fast(R), stbir__linear_to_srgb_uchar_fast(G), stbir__linear_to_srgb_uchar_fast(B), (uint8)(0.5f + Clamp01NansTo0(A)*255.f) )
```

<a id="sym-1197213"></a>

## ConvertFLinearColorsToFColorSRGB

Source/Runtime/Core/Private/Math/Color.cpp, строка 276 · function

```
void ConvertFLinearColorsToFColorSRGB(const FLinearColor * InLinearColors,FColor * OutColorsSRGB,int64 InCount)
```

AST · строки 276–286

```
282 Цикл — for (int64 Index = 0; Index < InCount; ++Index)
284   Записывает в OutColorsSRGB[Index] значение InLinearColors[Index].ToFColorSRGB()
```

<a id="sym-1197214"></a>

## FLinearColor::Desaturate

Source/Runtime/Core/Private/Math/Color.cpp, строка 294 · function

```
FLinearColor FLinearColor::Desaturate(float Desaturation) const
```

AST · строки 294–298

```
296 Объявляет — float Lum = GetLuminance();
297 Возвращает FMath::Lerp( *this, FLinearColor( Lum, Lum, Lum, 0 ), Desaturation )
```

<a id="sym-1197215"></a>

## FLinearColor::GetLuminance

Source/Runtime/Core/Private/Math/Color.cpp, строка 301 · function

```
float FLinearColor::GetLuminance() const
```

AST · строки 301–307

```
303 Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LegacyLuminanceFactors"));
304 Объявляет — static const FLinearColor LuminanceFactors = CVar->GetInt() != 0 ? FLinearColor(0.3f, 0.59f, 0.11f) : UE::Color::FColorSpace::GetWorking().GetLuminanceFactors();
306 Возвращает R * LuminanceFactors.R + G * LuminanceFactors.G + B * LuminanceFactors.B
```

<a id="sym-1197216"></a>

## FColor::FromHex

Source/Runtime/Core/Private/Math/Color.cpp, строка 309 · function

```
FColor FColor::FromHex(const FString & HexString)
```

AST · строки 309–347

```
311 Объявляет — int32 StartIndex = (!HexString.IsEmpty() && HexString[0] == TCHAR('#')) ? 1 : 0;
313 Если (HexString.Len() == 3 + StartIndex)
315   Объявляет — const int32 R = FParse::HexDigit(HexString[StartIndex++]);
316   Объявляет — const int32 G = FParse::HexDigit(HexString[StartIndex++]);
317   Объявляет — const int32 B = FParse::HexDigit(HexString[StartIndex]);
319   Возвращает FColor((uint8)((R << 4) + R), (uint8)((G << 4) + G), (uint8)((B << 4) + B), 255)
322 Если (HexString.Len() == 6 + StartIndex)
324   Объявляет — FColor Result;
326   Записывает в Result.R значение (uint8)((FParse::HexDigit(HexString[StartIndex+0]) << 4) + FParse::HexDigit(HexString[StartIndex+1]))
327   Записывает в Result.G значение (uint8)((FParse::HexDigit(HexString[StartIndex+2]) << 4) + FParse::HexDigit(HexString[StartIndex+3]))
328   Записывает в Result.B значение (uint8)((FParse::HexDigit(HexString[StartIndex+4]) << 4) + FParse::HexDigit(HexString[StartIndex+5]))
329   Записывает в Result.A значение 255
331   Возвращает Result
334 Если (HexString.Len() == 8 + StartIndex)
336   Объявляет — FColor Result;
338   Записывает в Result.R значение (uint8)((FParse::HexDigit(HexString[StartIndex+0]) << 4) + FParse::HexDigit(HexString[StartIndex+1]))
339   Записывает в Result.G значение (uint8)((FParse::HexDigit(HexString[StartIndex+2]) << 4) + FParse::HexDigit(HexString[StartIndex+3]))
340   Записывает в Result.B значение (uint8)((FParse::HexDigit(HexString[StartIndex+4]) << 4) + FParse::HexDigit(HexString[StartIndex+5]))
341   Записывает в Result.A значение (uint8)((FParse::HexDigit(HexString[StartIndex+6]) << 4) + FParse::HexDigit(HexString[StartIndex+7]))
343   Возвращает Result
346 Возвращает FColor(ForceInitToZero)
```

<a id="sym-1197217"></a>

## FColor::FromRGBE

Source/Runtime/Core/Private/Math/Color.cpp, строка 353 · function

```
FLinearColor FColor::FromRGBE() const
```

AST · строки 353–370

```
355 Если (A == 0)
357   Возвращает FLinearColor::Black
359 Иначе
362   Объявляет — const float Scale = ldexpf(1.f, A - (128 + 8));
364   Возвращает FLinearColor( (R + 0.5f) * Scale, (G + 0.5f) * Scale, (B + 0.5f) * Scale, 1.0f )
```

<a id="sym-1197218"></a>

## FLinearColor::MakeFromHSV8

Source/Runtime/Core/Private/Math/Color.cpp, строка 375 · function

```
FLinearColor FLinearColor::MakeFromHSV8(uint8 H,uint8 S,uint8 V)
```

AST · строки 375–380

```
378 Объявляет — const FLinearColor HSVColor((float)H * (360.0f / 256.0f), (float)S / 255.0f, (float)V / 255.0f);
379 Возвращает HSVColor.HSVToLinearRGB()
```

<a id="sym-1197219"></a>

## FLinearColor::LinearRGBToHSV

Source/Runtime/Core/Private/Math/Color.cpp, строка 383 · function

```
FLinearColor FLinearColor::LinearRGBToHSV() const
```

AST · строки 383–406

```
385 Объявляет — const float RGBMin = FMath::Min3(R, G, B);
386 Объявляет — const float RGBMax = FMath::Max3(R, G, B);
387 Объявляет — const float RGBRange = RGBMax - RGBMin;
389 Если ( RGBMax <= 0.f )
391   Возвращает FLinearColor(0.f,0.f,0.f,A)
395 Объявляет — const float Hue = (RGBMax == RGBMin ? 0.0f : RGBMax == R ? FMath::Fmod((((G - B) / RGBRange) * 60.0f) + 360.0f, 360.0f) : RGBMax == G ? (((B - R) / RGBRange) * 60.0f) + 120.0f : RGBMax == B ? (((R - G) / RGBRange) * 60.0f) + 240.0f : 0.0f);
401 Объявляет — const float Saturation = (RGBMax == 0.0f ? 0.0f : RGBRange / RGBMax);
402 Объявляет — const float Value = RGBMax;
405 Возвращает FLinearColor(Hue, Saturation, Value, A)
```

<a id="sym-1197220"></a>

## FLinearColor::HSVToLinearRGB

Source/Runtime/Core/Private/Math/Color.cpp, строка 411 · function

```
FLinearColor FLinearColor::HSVToLinearRGB() const
```

AST · строки 411–443

```
414 Объявляет — float Hue = fmodf(R,360.f);
415 Если ( Hue < 0.f )
415   Обновляет Hue операцией += с 360.f
416 Объявляет — const float Saturation = FMath::Clamp(G,0.f,1.f);
417 Объявляет — const float Value = B;
419 Объявляет — const float HDiv60 = Hue / 60.0f;
420 Объявляет — const uint32 HDiv60_Floor = (uint32)(HDiv60);
421 Объявляет — const float HDiv60_Fraction = HDiv60 - (float)HDiv60_Floor;
423 Объявляет — const float RGBValues[4] = { Value, Value * (1.0f - Saturation), Value * (1.0f - (HDiv60_Fraction * Saturation)), Value * (1.0f - ((1.0f - HDiv60_Fraction) * Saturation)), };
429 Объявляет — const uint32 RGBSwizzle[6][3] = { {0, 3, 1}, {2, 0, 1}, {1, 0, 3}, {1, 2, 0}, {3, 1, 0}, {0, 1, 2}, };
437 Объявляет — const uint32 SwizzleIndex = HDiv60_Floor % 6;
439 Возвращает FLinearColor(RGBValues[RGBSwizzle[SwizzleIndex][0]], RGBValues[RGBSwizzle[SwizzleIndex][1]], RGBValues[RGBSwizzle[SwizzleIndex][2]], A)
```

<a id="sym-1197221"></a>

## FLinearColor::LerpUsingHSV

Source/Runtime/Core/Private/Math/Color.cpp, строка 445 · function

```
FLinearColor FLinearColor::LerpUsingHSV(const FLinearColor & From,const FLinearColor & To,const float Progress)
```

AST · строки 445–482

```
447 Объявляет — const FLinearColor FromHSV = From.LinearRGBToHSV();
448 Объявляет — const FLinearColor ToHSV = To.LinearRGBToHSV();
450 Объявляет — float FromHue = FromHSV.R;
451 Объявляет — float ToHue = ToHSV.R;
454 Если ( FMath::Abs( FromHue - ToHue ) > 180.0f )
456   Если ( ToHue > FromHue )
458     Обновляет FromHue операцией += с 360.0f
460   Иначе
462     Обновляет ToHue операцией += с 360.0f
466 Объявляет — float NewHue = FMath::Lerp( FromHue, ToHue, Progress );
468 Записывает в NewHue значение FMath::Fmod( NewHue, 360.0f )
469 Если ( NewHue < 0.0f )
471   Обновляет NewHue операцией += с 360.0f
474 Объявляет — const float NewSaturation = FMath::Lerp( FromHSV.G, ToHSV.G, Progress );
475 Объявляет — const float NewValue = FMath::Lerp( FromHSV.B, ToHSV.B, Progress );
476 Объявляет — FLinearColor Interpolated = FLinearColor( NewHue, NewSaturation, NewValue ).HSVToLinearRGB();
478 Объявляет — const float NewAlpha = FMath::Lerp( From.A, To.A, Progress );
479 Записывает в Interpolated.A значение NewAlpha
481 Возвращает Interpolated
```

<a id="sym-1197222"></a>

## FLinearColor::MakeRandomColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 488 · function

```
FLinearColor FLinearColor::MakeRandomColor()
```

AST · строки 488–497

```
492 Объявляет — static std::atomic<uint32> s_hue(0);
493 Объявляет — uint32 Hue = s_hue.fetch_add(157,std::memory_order_relaxed);
496 Возвращает FLinearColor::MakeFromHSV8((uint8)Hue, 255, 255)
```

<a id="sym-1197223"></a>

## FColor::MakeRandomColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 499 · function

```
FColor FColor::MakeRandomColor()
```

AST · строки 499–502

```
501 Возвращает FLinearColor::MakeRandomColor().ToFColor(true)
```

<a id="sym-1197224"></a>

## FLinearColor::MakeFromColorTemperature

Source/Runtime/Core/Private/Math/Color.cpp, строка 504 · function

```
FLinearColor FLinearColor::MakeFromColorTemperature(float Temp)
```

AST · строки 504–527

```
506 Записывает в Temp значение FMath::Clamp( Temp, 1000.0f, 15000.0f )
509 Объявляет — float u = ( 0.860117757f + 1.54118254e-4f * Temp + 1.28641212e-7f * Temp*Temp ) / ( 1.0f + 8.42420235e-4f * Temp + 7.08145163e-7f * Temp*Temp );
510 Объявляет — float v = ( 0.317398726f + 4.22806245e-5f * Temp + 4.20481691e-8f * Temp*Temp ) / ( 1.0f - 2.89741816e-5f * Temp + 1.61456053e-7f * Temp*Temp );
512 Объявляет — float x = 3.0f * u / ( 2.0f * u - 8.0f * v + 4.0f );
513 Объявляет — float y = 2.0f * v / ( 2.0f * u - 8.0f * v + 4.0f );
514 Объявляет — float z = 1.0f - x - y;
516 Объявляет — float Y = 1.0f;
517 Объявляет — float X = Y/y * x;
518 Объявляет — float Z = Y/y * z;
521 Объявляет — float R = 3.2404542f * X + -1.5371385f * Y + -0.4985314f * Z;
522 Объявляет — float G = -0.9692660f * X + 1.8760108f * Y + 0.0415560f * Z;
523 Объявляет — float B = 0.0556434f * X + -0.2040259f * Y + 1.0572252f * Z;
526 Возвращает FLinearColor(FMath::Max(0.0f, R), FMath::Max(0.0f, G), FMath::Max(0.0f, B))
```

<a id="sym-1197225"></a>

## FLinearColor::MakeRandomSeededColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 529 · function

```
FLinearColor FLinearColor::MakeRandomSeededColor(int32 Seed)
```

AST · строки 529–538

```
531 Объявляет — FRandomStream RandomStream(Seed);
533 Объявляет — float R = RandomStream.GetFraction();
534 Объявляет — float G = RandomStream.GetFraction();
535 Объявляет — float B = RandomStream.GetFraction();
537 Возвращает FLinearColor(R,G,B)
```

<a id="sym-1197226"></a>

## FLinearColor::ToString

Source/Runtime/Core/Private/Math/Color.cpp, строка 540 · function

```
FString FLinearColor::ToString() const
```

AST · строки 540–543

```
542 Возвращает FString::Printf(TEXT("(R=%f,G=%f,B=%f,A=%f)"), R, G, B, A)
```

<a id="sym-1197227"></a>

## FLinearColor::InitFromString

Source/Runtime/Core/Private/Math/Color.cpp, строка 545 · function

```
bool FLinearColor::InitFromString(const FString & InSourceString)
```

AST · строки 545–557

```
547 Записывает в R значение G = B = 0.f
548 Записывает в A значение 1.f
551 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("R="), R) && FParse::Value(*InSourceString, TEXT("G="), G) && FParse::Value(*InSourceString, TEXT("B="), B);
554 Вызывает FParse::Value(*InSourceString, TEXT("A="), A)
556 Возвращает bSuccessful
```

<a id="sym-1197228"></a>

## FColor::MakeRandomSeededColor

Source/Runtime/Core/Private/Math/Color.cpp, строка 559 · function

```
FColor FColor::MakeRandomSeededColor(int32 Seed)
```

AST · строки 559–562

```
561 Возвращает FLinearColor::MakeRandomSeededColor( Seed ).ToFColor( true )
```

<a id="sym-1197229"></a>

## FColor::MakeFromColorTemperature

Source/Runtime/Core/Private/Math/Color.cpp, строка 564 · function

```
FColor FColor::MakeFromColorTemperature(float Temp)
```

AST · строки 564–567

```
566 Возвращает FLinearColor::MakeFromColorTemperature( Temp ).ToFColor( true )
```

<a id="sym-1197230"></a>

## FColor::MakeRedToGreenColorFromScalar

Source/Runtime/Core/Private/Math/Color.cpp, строка 569 · function

```
FColor FColor::MakeRedToGreenColorFromScalar(float Scalar)
```

AST · строки 569–577

```
571 Объявляет — const float RedSclr = FMath::Clamp<float>((1.0f - Scalar)/0.5f,0.f,1.f);
572 Объявляет — const float GreenSclr = FMath::Clamp<float>((Scalar/0.5f),0.f,1.f);
573 Объявляет — const uint8 R = (uint8)FMath::TruncToInt(255 * RedSclr);
574 Объявляет — const uint8 G = (uint8)FMath::TruncToInt(255 * GreenSclr);
575 Объявляет — const uint8 B = 0;
576 Возвращает FColor(R, G, B)
```

<a id="sym-1197231"></a>

## FColor::ToHex

Source/Runtime/Core/Private/Math/Color.cpp, строка 579 · function

```
FString FColor::ToHex() const
```

AST · строки 579–582

```
581 Возвращает FString::Printf(TEXT("%02X%02X%02X%02X"), R, G, B, A)
```

<a id="sym-1197232"></a>

## FColor::ToString

Source/Runtime/Core/Private/Math/Color.cpp, строка 584 · function

```
FString FColor::ToString() const
```

AST · строки 584–587

```
586 Возвращает FString::Printf(TEXT("(R=%i,G=%i,B=%i,A=%i)"), R, G, B, A)
```

<a id="sym-1197233"></a>

## FColor::InitFromString

Source/Runtime/Core/Private/Math/Color.cpp, строка 589 · function

```
bool FColor::InitFromString(const FString & InSourceString)
```

AST · строки 589–601

```
591 Записывает в R значение G = B = 0
592 Записывает в A значение 255
595 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("R="), R) && FParse::Value(*InSourceString, TEXT("G="), G) && FParse::Value(*InSourceString, TEXT("B="), B);
598 Вызывает FParse::Value(*InSourceString, TEXT("A="), A)
600 Возвращает bSuccessful
```

<a id="sym-1197234"></a>

## ComputeAndFixedColorAndIntensity

Source/Runtime/Core/Private/Math/Color.cpp, строка 603 · function

```
void ComputeAndFixedColorAndIntensity(const FLinearColor & InLinearColor,FColor & OutColor,float & OutIntensity)
```

AST · строки 603–608

```
605 Объявляет — float MaxComponent = FMath::Max(UE_DELTA,FMath::Max(InLinearColor.R,FMath::Max(InLinearColor.G,InLinearColor.B)));
606 Записывает в OutColor значение ( InLinearColor / MaxComponent ).ToFColor(true)
607 Записывает в OutIntensity значение MaxComponent
```

<a id="sym-1197235"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogColorList,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1197236"></a>

## FColorList::GetFColorByName

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 19 · function

```
const FColor & FColorList::GetFColorByName(const TCHAR * ColorName) const
```

Границы Ctags · строки 19–29

```
21 Объявляет — const FColor* Color = ColorsMap.FindRef( ColorName );
23 Если ( Color != NULL )
25   Возвращает *Color
28 Возвращает White
```

<a id="sym-1197237"></a>

## FColorList::GetFColorByIndex

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 31 · function

```
const FColor & FColorList::GetFColorByIndex(int32 ColorIndex) const
```

Границы Ctags · строки 31–39

```
33 Если ( ColorsLookup.IsValidIndex( ColorIndex ) == true )
35   Возвращает *ColorsLookup[ ColorIndex ]
38 Возвращает White
```

<a id="sym-1197238"></a>

## FColorList::GetFLinearColorByName

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 41 · function

```
const FLinearColor FColorList::GetFLinearColorByName(const TCHAR * ColorName) const
```

AST · строки 41–51

```
43 Объявляет — const FColor* Color = ColorsMap.FindRef( ColorName );
45 Если ( Color != NULL )
47   Возвращает FLinearColor( *Color )
50 Возвращает FLinearColor::White
```

<a id="sym-1197239"></a>

## FColorList::IsValidColorName

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 53 · function

```
bool FColorList::IsValidColorName(const TCHAR * ColorName) const
```

AST · строки 53–57

```
55 Объявляет — const FColor* Color = ColorsMap.FindRef( ColorName );
56 Возвращает Color != NULL ? true : false
```

<a id="sym-1197240"></a>

## FColorList::GetColorIndex

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 60 · function

```
int32 FColorList::GetColorIndex(const TCHAR * ColorName) const
```

AST · строки 60–66

```
62 Объявляет — const FColor& Color = GetFColorByName( ColorName );
63 Объявляет — int32 ColorIndex = 0;
64 Вызывает ColorsLookup.Find( &Color, ColorIndex )
65 Возвращает ColorIndex
```

<a id="sym-1197241"></a>

## FColorList::GetColorNameByIndex

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 68 · function

```
const FString & FColorList::GetColorNameByIndex(int32 ColorIndex) const
```

Границы Ctags · строки 68–80

```
70 Объявляет — static const FString BadIndex( TEXT( "BadIndex" ) );
72 Если ( ColorsLookup.IsValidIndex( ColorIndex ) == true )
74   Объявляет — const FColor& Color = *ColorsLookup[ ColorIndex ];
75   Объявляет — const FString& ColorName = *ColorsMap.FindKey( &Color );
76   Возвращает ColorName
79 Возвращает BadIndex
```

<a id="sym-1197242"></a>

## FColorList::CreateColorMap

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 82 · function

```
void FColorList::CreateColorMap()
```

AST · строки 82–187

```
84 Объявляет — int32 Index = 0;
86 Вызывает InitializeColor( TEXT("black"), &FColorList::Black, Index )
87 Вызывает InitializeColor( TEXT("aquamarine"), &FColorList::Aquamarine, Index )
88 Вызывает InitializeColor( TEXT("bakerchocolate"), &FColorList::BakerChocolate, Index )
89 Вызывает InitializeColor( TEXT("blue"), &FColorList::Blue, Index )
90 Вызывает InitializeColor( TEXT("blueviolet"), &FColorList::BlueViolet, Index )
91 Вызывает InitializeColor( TEXT("brass"), &FColorList::Brass, Index )
92 Вызывает InitializeColor( TEXT("brightgold"), &FColorList::BrightGold, Index )
93 Вызывает InitializeColor( TEXT("brown"), &FColorList::Brown, Index )
94 Вызывает InitializeColor( TEXT("bronze"), &FColorList::Bronze, Index )
95 Вызывает InitializeColor( TEXT("bronzeii"), &FColorList::BronzeII, Index )
96 Вызывает InitializeColor( TEXT("cadetblue"), &FColorList::CadetBlue, Index )
97 Вызывает InitializeColor( TEXT("coolcopper"), &FColorList::CoolCopper, Index )
98 Вызывает InitializeColor( TEXT("copper"), &FColorList::Copper, Index )
99 Вызывает InitializeColor( TEXT("coral"), &FColorList::Coral, Index )
100 Вызывает InitializeColor( TEXT("cornflowerblue"), &FColorList::CornFlowerBlue, Index )
101 Вызывает InitializeColor( TEXT("cyan"), &FColorList::Cyan, Index )
102 Вызывает InitializeColor( TEXT("darkbrown"), &FColorList::DarkBrown, Index )
103 Вызывает InitializeColor( TEXT("darkgreen"), &FColorList::DarkGreen, Index )
104 Вызывает InitializeColor( TEXT("darkgreencopper"), &FColorList::DarkGreenCopper, Index )
105 Вызывает InitializeColor( TEXT("darkolivegreen"), &FColorList::DarkOliveGreen, Index )
106 Вызывает InitializeColor( TEXT("darkorchid"), &FColorList::DarkOrchid, Index )
107 Вызывает InitializeColor( TEXT("darkpurple"), &FColorList::DarkPurple, Index )
108 Вызывает InitializeColor( TEXT("darkslateblue"), &FColorList::DarkSlateBlue, Index )
109 Вызывает InitializeColor( TEXT("darkslategrey"), &FColorList::DarkSlateGrey, Index )
110 Вызывает InitializeColor( TEXT("darktan"), &FColorList::DarkTan, Index )
111 Вызывает InitializeColor( TEXT("darkturquoise"), &FColorList::DarkTurquoise, Index )
112 Вызывает InitializeColor( TEXT("darkwood"), &FColorList::DarkWood, Index )
113 Вызывает InitializeColor( TEXT("dimgrey"), &FColorList::DimGrey, Index )
114 Вызывает InitializeColor( TEXT("dustyrose"), &FColorList::DustyRose, Index )
115 Вызывает InitializeColor( TEXT("feldspar"), &FColorList::Feldspar, Index )
116 Вызывает InitializeColor( TEXT("firebrick"), &FColorList::Firebrick, Index )
117 Вызывает InitializeColor( TEXT("forestgreen"), &FColorList::ForestGreen, Index )
118 Вызывает InitializeColor( TEXT("gold"), &FColorList::Gold, Index )
119 Вызывает InitializeColor( TEXT("goldenrod"), &FColorList::Goldenrod, Index )
120 Вызывает InitializeColor( TEXT("green"), &FColorList::Green, Index )
121 Вызывает InitializeColor( TEXT("greencopper"), &FColorList::GreenCopper, Index )
122 Вызывает InitializeColor( TEXT("greenyellow"), &FColorList::GreenYellow, Index )
123 Вызывает InitializeColor( TEXT("grey"), &FColorList::Grey, Index )
124 Вызывает InitializeColor( TEXT("huntergreen"), &FColorList::HunterGreen, Index )
125 Вызывает InitializeColor( TEXT("indianred"), &FColorList::IndianRed, Index )
126 Вызывает InitializeColor( TEXT("khaki"), &FColorList::Khaki, Index )
127 Вызывает InitializeColor( TEXT("lightblue"), &FColorList::LightBlue, Index )
128 Вызывает InitializeColor( TEXT("lightgrey"), &FColorList::LightGrey, Index )
129 Вызывает InitializeColor( TEXT("lightsteelblue"), &FColorList::LightSteelBlue, Index )
130 Вызывает InitializeColor( TEXT("lightwood"), &FColorList::LightWood, Index )
131 Вызывает InitializeColor( TEXT("limegreen"), &FColorList::LimeGreen, Index )
132 Вызывает InitializeColor( TEXT("magenta"), &FColorList::Magenta, Index )
133 Вызывает InitializeColor( TEXT("mandarianorange"), &FColorList::MandarianOrange, Index )
134 Вызывает InitializeColor( TEXT("maroon"), &FColorList::Maroon, Index )
135 Вызывает InitializeColor( TEXT("mediumaquamarine"), &FColorList::MediumAquamarine, Index )
136 Вызывает InitializeColor( TEXT("mediumblue"), &FColorList::MediumBlue, Index )
137 Вызывает InitializeColor( TEXT("mediumforestgreen"), &FColorList::MediumForestGreen, Index )
138 Вызывает InitializeColor( TEXT("mediumgoldenrod"), &FColorList::MediumGoldenrod, Index )
139 Вызывает InitializeColor( TEXT("mediumorchid"), &FColorList::MediumOrchid, Index )
140 Вызывает InitializeColor( TEXT("mediumseagreen"), &FColorList::MediumSeaGreen, Index )
141 Вызывает InitializeColor( TEXT("mediumslateblue"), &FColorList::MediumSlateBlue, Index )
142 Вызывает InitializeColor( TEXT("mediumspringgreen"), &FColorList::MediumSpringGreen, Index )
143 Вызывает InitializeColor( TEXT("mediumturquoise"), &FColorList::MediumTurquoise, Index )
144 Вызывает InitializeColor( TEXT("mediumvioletred"), &FColorList::MediumVioletRed, Index )
145 Вызывает InitializeColor( TEXT("mediumwood"), &FColorList::MediumWood, Index )
146 Вызывает InitializeColor( TEXT("midnightblue"), &FColorList::MidnightBlue, Index )
147 Вызывает InitializeColor( TEXT("navyblue"), &FColorList::NavyBlue, Index )
148 Вызывает InitializeColor( TEXT("neonblue"), &FColorList::NeonBlue, Index )
149 Вызывает InitializeColor( TEXT("neonpink"), &FColorList::NeonPink, Index )
150 Вызывает InitializeColor( TEXT("newmidnightblue"), &FColorList::NewMidnightBlue, Index )
151 Вызывает InitializeColor( TEXT("newtan"), &FColorList::NewTan, Index )
152 Вызывает InitializeColor( TEXT("oldgold"), &FColorList::OldGold, Index )
153 Вызывает InitializeColor( TEXT("orange"), &FColorList::Orange, Index )
154 Вызывает InitializeColor( TEXT("orangered"), &FColorList::OrangeRed, Index )
155 Вызывает InitializeColor( TEXT("orchid"), &FColorList::Orchid, Index )
156 Вызывает InitializeColor( TEXT("palegreen"), &FColorList::PaleGreen, Index )
157 Вызывает InitializeColor( TEXT("pink"), &FColorList::Pink, Index )
158 Вызывает InitializeColor( TEXT("plum"), &FColorList::Plum, Index )
159 Вызывает InitializeColor( TEXT("quartz"), &FColorList::Quartz, Index )
160 Вызывает InitializeColor( TEXT("red"), &FColorList::Red, Index )
161 Вызывает InitializeColor( TEXT("richblue"), &FColorList::RichBlue, Index )
162 Вызывает InitializeColor( TEXT("salmon"), &FColorList::Salmon, Index )
163 Вызывает InitializeColor( TEXT("scarlet"), &FColorList::Scarlet, Index )
164 Вызывает InitializeColor( TEXT("seagreen"), &FColorList::SeaGreen, Index )
165 Вызывает InitializeColor( TEXT("semisweetchocolate"), &FColorList::SemiSweetChocolate, Index )
166 Вызывает InitializeColor( TEXT("sienna"), &FColorList::Sienna, Index )
167 Вызывает InitializeColor( TEXT("silver"), &FColorList::Silver, Index )
168 Вызывает InitializeColor( TEXT("skyblue"), &FColorList::SkyBlue, Index )
169 Вызывает InitializeColor( TEXT("slateblue"), &FColorList::SlateBlue, Index )
170 Вызывает InitializeColor( TEXT("spicypink"), &FColorList::SpicyPink, Index )
171 Вызывает InitializeColor( TEXT("springgreen"), &FColorList::SpringGreen, Index )
172 Вызывает InitializeColor( TEXT("steelblue"), &FColorList::SteelBlue, Index )
173 Вызывает InitializeColor( TEXT("summersky"), &FColorList::SummerSky, Index )
174 Вызывает InitializeColor( TEXT("tan"), &FColorList::Tan, Index )
175 Вызывает InitializeColor( TEXT("thistle"), &FColorList::Thistle, Index )
176 Вызывает InitializeColor( TEXT("turquoise"), &FColorList::Turquoise, Index )
177 Вызывает InitializeColor( TEXT("verydarkbrown"), &FColorList::VeryDarkBrown, Index )
178 Вызывает InitializeColor( TEXT("verylightgrey"), &FColorList::VeryLightGrey, Index )
179 Вызывает InitializeColor( TEXT("violet"), &FColorList::Violet, Index )
180 Вызывает InitializeColor( TEXT("violetred"), &FColorList::VioletRed, Index )
181 Вызывает InitializeColor( TEXT("wheat"), &FColorList::Wheat, Index )
182 Вызывает InitializeColor( TEXT("white"), &FColorList::White, Index )
183 Вызывает InitializeColor( TEXT("yellow"), &FColorList::Yellow, Index )
184 Вызывает InitializeColor( TEXT("yellowgreen"), &FColorList::YellowGreen, Index )
186 Вызывает ColorsLookup.Shrink()
```

<a id="sym-1197243"></a>

## FColorList::InitializeColor

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 189 · function

```
void FColorList::InitializeColor(const TCHAR * ColorName,const FColor * ColorPtr,int32 & CurrentIndex)
```

AST · строки 189–195

```
191 Вызывает ColorsMap.Add( ColorName, ColorPtr )
192 Вызывает ColorsLookup.Add( ColorPtr )
194 Операция — CurrentIndex ++
```

<a id="sym-1197244"></a>

## FColorList::LogColors

Source/Runtime/Core/Private/Math/ColorList.cpp, строка 197 · function

```
void FColorList::LogColors()
```

AST · строки 197–209

```
199 Цикл — for( TColorsMap::TIterator It(ColorsMap); It; ++It )
201   Объявляет — const FColor* ColorPtr = It.Value();
202   Объявляет — const FString& ColorName = It.Key();
204   Объявляет — int32 ColorIndex = 0;
205   Вызывает ColorsLookup.Find( ColorPtr, ColorIndex )
207   Вызывает UE_LOGF(LogColorList, Log, "%3i - %32ls -> %ls", ColorIndex, *ColorName, *ColorPtr->ToString() )
```

<a id="sym-1197245"></a>

## CheckMatrixPrecision

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 10 · function

```
FMatrix CheckMatrixPrecision(const FMatrix & Matrix)
```

AST с фрагментами · строки 10–25

```
12 Ветка препроцессора — #if !UE_BUILD_SHIPPING
13   Объявляет — const double OriginMax = UE_DF_FLOAT_MAX_VALUE;
15   Объявляет — const FVector Origin = Matrix.GetOrigin();
16   Объявляет — const double OriginX = FMath::Abs(Origin.X);
17   Объявляет — const double OriginY = FMath::Abs(Origin.Y);
18   Объявляет — const double OriginZ = FMath::Abs(Origin.Z);
19   Вызывает ensureMsgf(OriginX <= OriginMax && OriginY <= OriginMax && OriginZ <= OriginMax, TEXT("Found precision loss while converting matrix to GPU format, verify the input transforms. ") TEXT("This error usually indicates the view transform is invalid, or the PreViewTranslation/ViewOrigin was not set up correctly."))
24 Возвращает Matrix
```

<a id="sym-1197246"></a>

## FDFMatrix::SafeCastMatrix

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 27 · function

```
FMatrix44f FDFMatrix::SafeCastMatrix(const FMatrix & Matrix)
```

AST · строки 27–30

```
29 Возвращает FMatrix44f(CheckMatrixPrecision(Matrix))
```

<a id="sym-1197247"></a>

## FDFMatrix::MakeToRelativeWorldMatrixDouble

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 32 · function

```
FMatrix FDFMatrix::MakeToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

AST · строки 32–35

```
34 Возвращает CheckMatrixPrecision(ToWorld * FTranslationMatrix(-Origin))
```

<a id="sym-1197248"></a>

## FDFMatrix::MakeToRelativeWorldMatrix

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 37 · function

```
FDFMatrix FDFMatrix::MakeToRelativeWorldMatrix(const FVector3f Origin,const FMatrix & ToWorld)
```

AST · строки 37–40

```
39 Возвращает FDFMatrix(FMatrix44f(MakeToRelativeWorldMatrixDouble(FVector(Origin), ToWorld)), Origin)
```

<a id="sym-1197249"></a>

## FDFMatrix::MakeClampedToRelativeWorldMatrixDouble

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 42 · function

```
FMatrix FDFMatrix::MakeClampedToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

AST · строки 42–56

```
44 Объявляет — const double OriginMax = UE_DF_FLOAT_MAX_VALUE;
47 Объявляет — const FVector RelativeOrigin = ToWorld.GetOrigin() - Origin;
48 Объявляет — FVector ClampedRelativeOrigin = RelativeOrigin;
49 Записывает в ClampedRelativeOrigin.X значение FMath::Clamp(ClampedRelativeOrigin.X, -OriginMax, OriginMax)
50 Записывает в ClampedRelativeOrigin.Y значение FMath::Clamp(ClampedRelativeOrigin.Y, -OriginMax, OriginMax)
51 Записывает в ClampedRelativeOrigin.Z значение FMath::Clamp(ClampedRelativeOrigin.Z, -OriginMax, OriginMax)
53 Объявляет — FMatrix ClampedToRelativeWorld(ToWorld);
54 Вызывает ClampedToRelativeWorld.SetOrigin(ClampedRelativeOrigin)
55 Возвращает ClampedToRelativeWorld
```

<a id="sym-1197250"></a>

## FDFMatrix::MakeClampedToRelativeWorldMatrix

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 58 · function

```
FDFMatrix FDFMatrix::MakeClampedToRelativeWorldMatrix(const FVector3f Origin,const FMatrix & ToWorld)
```

AST · строки 58–61

```
60 Возвращает FDFMatrix(FMatrix44f(MakeClampedToRelativeWorldMatrixDouble(FVector(Origin), ToWorld)), Origin)
```

<a id="sym-1197251"></a>

## FDFInverseMatrix::MakeFromRelativeWorldMatrix

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 63 · function

```
FDFInverseMatrix FDFInverseMatrix::MakeFromRelativeWorldMatrix(const FVector3f Origin,const FMatrix & FromWorld)
```

AST · строки 63–66

```
65 Возвращает FDFInverseMatrix(FMatrix44f(MakeFromRelativeWorldMatrixDouble(FVector(Origin), FromWorld)), Origin)
```

<a id="sym-1197252"></a>

## FDFInverseMatrix::MakeFromRelativeWorldMatrixDouble

Source/Runtime/Core/Private/Math/DoubleFloat.cpp, строка 68 · function

```
FMatrix FDFInverseMatrix::MakeFromRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & FromWorld)
```

AST · строки 68–71

```
70 Возвращает CheckMatrixPrecision(FTranslationMatrix(Origin) * FromWorld)
```

<a id="sym-1197253"></a>

## FFloat16::SetTruncate

Source/Runtime/Core/Private/Math/Float16.cpp, строка 5 · function

```
void FFloat16::SetTruncate(float FP32Value)
```

AST · строки 5–68

```
8 Объявляет — union { struct { #if PLATFORM_LITTLE_ENDIAN uint16 Mantissa : 10; uint16 Exponent : 5; uint16 Sign : 1; #else uint16 Sign : 1; uint16 Exponent : 5; uint16 Mantissa : 10; #endif } Components; uint16 Encoded; } FP16;
27 Объявляет — FFloat32 FP32(FP32Value);
30 Записывает в FP16.Components.Sign значение FP32.Components.Sign
33 Если (FP32.Components.Exponent <= 112)
36   Записывает в FP16.Components.Exponent значение 0
37   Записывает в FP16.Components.Mantissa значение 0
40   Объявляет — const int32 NewExp = FP32.Components.Exponent - 127 + 15;
42   Если ( (14 - NewExp) <= 24 )
44     Объявляет — uint32 Mantissa = FP32.Components.Mantissa | 0x800000;
45     Записывает в FP16.Components.Mantissa значение (uint16)(Mantissa >> (14 - NewExp))
47     Если ( (Mantissa >> (13 - NewExp)) & 1 )
49       Операция — FP16.Encoded++
54 Иначе
54   Если (FP32.Components.Exponent >= 143)
57     Записывает в FP16.Components.Exponent значение 30
58     Записывает в FP16.Components.Mantissa значение 1023
61   Иначе
63     Записывает в FP16.Components.Exponent значение uint16(int32(FP32.Components.Exponent) - 127 + 15)
64     Записывает в FP16.Components.Mantissa значение uint16(FP32.Components.Mantissa >> 13)
67 Записывает в Encoded значение FP16.Encoded
```

<a id="sym-1197254"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Math/FloatPacker.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogFloatPacker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1197255"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Math/GenericOctree.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogGenericOctree)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1197256"></a>

## FFloat3Packed::FFloat3Packed

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 5 · function

```
FFloat3Packed::FFloat3Packed(const FLinearColor & Src)
```

AST · строки 5–114

```
7 Объявляет — uint32 IValue[4];
8 Записывает в IValue[0] значение *(uint32*)&Src.R
9 Записывает в IValue[1] значение *(uint32*)&Src.G
10 Записывает в IValue[2] значение *(uint32*)&Src.B
11 Записывает в IValue[3] значение *(uint32*)&Src.A
13 Объявляет — uint32 Result[3];
16 Цикл — for (uint32 j=0; j < 2; ++j)
18   Объявляет — uint32 Sign = IValue[j] & 0x80000000;
19   Объявляет — uint32 I = IValue[j] & 0x7FFFFFFF;
21   Если ((I & 0x7F800000) == 0x7F800000)
24     Записывает в Result[j] значение 0x7c0
25     Если (( I & 0x7FFFFF ) != 0)
27       Записывает в Result[j] значение 0x7c0 | (((I>>17)|(I>>11)|(I>>6)|(I))&0x3f)
29     Иначе
29       Если ( Sign )
32         Записывает в Result[j] значение 0
35   Иначе
35     Если ( Sign )
38       Записывает в Result[j] значение 0
40     Иначе
40       Если (I > 0x477E0000U)
43         Записывает в Result[j] значение 0x7BF
45       Иначе
47         Если (I < 0x38800000U)
51           Объявляет — uint32 Shift = 113U - (I >> 23U);
52           Записывает в I значение (0x800000U | (I & 0x7FFFFFU)) >> Shift
54         Иначе
57           Обновляет I операцией += с 0xC8000000U
60         Записывает в Result[j] значение ((I + 0xFFFFU + ((I >> 17U) & 1U)) >> 17U)&0x7ffU
65 Объявляет — uint32 Sign = IValue[2] & 0x80000000;
66 Объявляет — uint32 I = IValue[2] & 0x7FFFFFFF;
68 Если ((I & 0x7F800000) == 0x7F800000)
71   Записывает в Result[2] значение 0x3e0
72   Если ( I & 0x7FFFFF )
74     Записывает в Result[2] значение 0x3e0 | (((I>>18)|(I>>13)|(I>>3)|(I))&0x1f)
76   Иначе
76     Если ( Sign )
79       Записывает в Result[2] значение 0
82 Иначе
82   Если ( Sign )
85     Записывает в Result[2] значение 0
87   Иначе
87     Если (I > 0x477C0000U)
90       Записывает в Result[2] значение 0x3df
92     Иначе
94       Если (I < 0x38800000U)
98         Объявляет — uint32 Shift = 113U - (I >> 23U);
99         Записывает в I значение (0x800000U | (I & 0x7FFFFFU)) >> Shift
101       Иначе
104         Обновляет I операцией += с 0xC8000000U
107       Записывает в Result[2] значение ((I + 0x1FFFFU + ((I >> 18U) & 1U)) >> 18U)&0x3ffU
111 Записывает в v значение (Result[0] & 0x7ff) | ( (Result[1] & 0x7ff) << 11 ) | ( (Result[2] & 0x3ff) << 22 )
```

<a id="sym-1197257"></a>

## FFloat3Packed::ToLinearColor

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 116 · function

```
FLinearColor FFloat3Packed::ToLinearColor() const
```

AST · строки 116–232

```
118 Объявляет — uint32 Result[4];
119 Объявляет — uint32 Mantissa;
120 Объявляет — uint32 Exponent;
122 Объявляет — const FFloat3Packed* pSource = this;
125 Записывает в Mantissa значение pSource->xm
127 Если ( pSource->xe == 0x1f )
129   Записывает в Result[0] значение 0x7f800000 | (pSource->xm << 17)
131 Иначе
133   Если ( pSource->xe != 0 )
135     Записывает в Exponent значение pSource->xe
137   Иначе
137     Если (Mantissa != 0)
140       Записывает в Exponent значение 1
142       Тело цикла — do
144         Операция — Exponent--
145         Обновляет Mantissa операцией <<= с 1
142       Условие продолжения — ((Mantissa & 0x40) == 0)
148       Обновляет Mantissa операцией &= с 0x3F
150     Иначе
152       Записывает в Exponent значение (uint32)-112
155   Записывает в Result[0] значение ((Exponent + 112) << 23) | (Mantissa << 17)
159 Записывает в Mantissa значение pSource->ym
161 Если ( pSource->ye == 0x1f )
163   Записывает в Result[1] значение 0x7f800000 | (pSource->ym << 17)
165 Иначе
167   Если ( pSource->ye != 0 )
169     Записывает в Exponent значение pSource->ye
171   Иначе
171     Если (Mantissa != 0)
174       Записывает в Exponent значение 1
176       Тело цикла — do
178         Операция — Exponent--
179         Обновляет Mantissa операцией <<= с 1
176       Условие продолжения — ((Mantissa & 0x40) == 0)
182       Обновляет Mantissa операцией &= с 0x3F
184     Иначе
186       Записывает в Exponent значение (uint32)-112
189   Записывает в Result[1] значение ((Exponent + 112) << 23) | (Mantissa << 17)
193 Записывает в Mantissa значение pSource->zm
195 Если ( pSource->ze == 0x1f )
197   Записывает в Result[2] значение 0x7f800000 | (pSource->zm << 17)
199 Иначе
201   Если ( pSource->ze != 0 )
203     Записывает в Exponent значение pSource->ze
205   Иначе
205     Если (Mantissa != 0)
208       Записывает в Exponent значение 1
210       Тело цикла — do
212         Операция — Exponent--
213         Обновляет Mantissa операцией <<= с 1
210       Условие продолжения — ((Mantissa & 0x20) == 0)
216       Обновляет Mantissa операцией &= с 0x1F
218     Иначе
220       Записывает в Exponent значение (uint32)-112
223   Записывает в Result[2] значение ((Exponent + 112) << 23) | (Mantissa << 18)
226 Объявляет — FLinearColor ResultColor;
227 Записывает в ResultColor.R значение *(float*)&Result[0]
228 Записывает в ResultColor.G значение *(float*)&Result[1]
229 Записывает в ResultColor.B значение *(float*)&Result[2]
230 Записывает в ResultColor.A значение 0
231 Возвращает ResultColor
```

<a id="sym-1197258"></a>

## FFixedRGBASigned8::FFixedRGBASigned8

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 234 · function

```
FFixedRGBASigned8::FFixedRGBASigned8(const FLinearColor & Src)
```

AST · строки 234–241

```
236 Объявляет — const float Scale = MAX_int8;
237 Записывает в R значение (int8)FMath::Clamp<int32>(FMath::RoundToInt(Src.R * Scale), MIN_int8, MAX_int8)
238 Записывает в G значение (int8)FMath::Clamp<int32>(FMath::RoundToInt(Src.G * Scale), MIN_int8, MAX_int8)
239 Записывает в B значение (int8)FMath::Clamp<int32>(FMath::RoundToInt(Src.B * Scale), MIN_int8, MAX_int8)
240 Записывает в A значение (int8)FMath::Clamp<int32>(FMath::RoundToInt(Src.A * Scale), MIN_int8, MAX_int8)
```

<a id="sym-1197259"></a>

## FFixedRGBASigned8::ToLinearColor

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 243 · function

```
FLinearColor FFixedRGBASigned8::ToLinearColor() const
```

AST · строки 243–247

```
245 Объявляет — const float Scale = 1.0f / MAX_int8;
246 Возвращает FLinearColor(R * Scale, G * Scale, B * Scale, A * Scale)
```

<a id="sym-1197260"></a>

## FFloat3PackedSE::FFloat3PackedSE

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 249 · function

```
FFloat3PackedSE::FFloat3PackedSE(const FLinearColor & Src)
```

AST · строки 249–329

```
260 Операция — struct PackedFloat { union { struct { uint32_t m : 23; uint32_t e : 8; uint32_t s : 1; }; float v; }; bool IsSubnormal() { return (e == 0 && m != 0 ); } uint32 Mantissa() { return m + (IsSubnormal() ? 0 : (1 << 23) ); } int32 Exponent() { return e - 127; } bool IsInfinity() { return (e == 0xff) && (m == 0); } bool IsNaN() { return (e == 0xff) && (m != 0); } }
279 Объявляет — PackedFloat RGBPacked[3];
280 Записывает в RGBPacked[0] значение BitCast<PackedFloat, float>(Src.R)
281 Записывает в RGBPacked[1] значение BitCast<PackedFloat, float>(Src.G)
282 Записывает в RGBPacked[2] значение BitCast<PackedFloat, float>(Src.B)
284 Объявляет — uint32 Mantissas[3];
285 Объявляет — int32 Exponents[3];
287 Цикл — for (uint32 i = 0; i < 3; ++i)
289   Записывает в Mantissas[i] значение RGBPacked[i].Mantissa()
290   Записывает в Exponents[i] значение RGBPacked[i].Exponent()
293   Если (!RGBPacked[i].IsSubnormal())
296     Операция — Exponents[i]++
297     Обновляет Mantissas[i] операцией /= с 2
299   Если ( (Exponents[i] < -15 && RGBPacked[i].v != 0.0f) || (RGBPacked[i].v < 0.0f) || RGBPacked[i].IsNaN())
302     Записывает в Exponents[i] значение -15
303     Записывает в Mantissas[i] значение 0
305   Иначе
305     Если (Exponents[i] > 15)
307       Записывает в Exponents[i] значение 16
308       Записывает в Mantissas[i] значение 0x7fffff
313 Объявляет — int32 NewExponent = FMath::Max<int32>(Exponents[0], FMath::Max<int32>(Exponents[1], Exponents[2]));
315 Цикл — for (uint32 i = 0; i < 3; ++i)
317   Записывает в Mantissas[i] значение (Mantissas[i] >> ((uint32)(NewExponent - Exponents[i])))
319   Записывает в Mantissas[i] значение Mantissas[i] >> (23 - 9)
322 Вызывает check( Mantissas[0] < (1 << 23) && Mantissas[1] < (1 << 23) && Mantissas[2] < (1 << 23) )
324 Записывает в EncodedValue значение (((NewExponent + 15) & 0x01f) << (9 + 9 + 9)) | ((Mantissas[2] & 0x1ff) << (0 + 9 + 9)) | ((Mantissas[1] & 0x1ff) << (0 + 0 + 9)) | ((Mantissas[0] & 0x1ff) << (0 + 0 + 0))
```

<a id="sym-1197261"></a>

## FFloat3PackedSE::FFloat3PackedSE::PackedFloat::IsSubnormal

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 272 · function

```
bool FFloat3PackedSE::FFloat3PackedSE::PackedFloat::IsSubnormal()
```

AST · строки 272–272

```
272 Возвращает (e == 0 && m != 0 )
```

<a id="sym-1197262"></a>

## FFloat3PackedSE::FFloat3PackedSE::PackedFloat::Mantissa

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 273 · function

```
uint32 FFloat3PackedSE::FFloat3PackedSE::PackedFloat::Mantissa()
```

AST · строки 273–273

```
273 Возвращает m + (IsSubnormal() ? 0 : (1 << 23) )
```

<a id="sym-1197263"></a>

## FFloat3PackedSE::FFloat3PackedSE::PackedFloat::Exponent

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 274 · function

```
int32 FFloat3PackedSE::FFloat3PackedSE::PackedFloat::Exponent()
```

AST · строки 274–274

```
274 Возвращает e - 127
```

<a id="sym-1197264"></a>

## FFloat3PackedSE::FFloat3PackedSE::PackedFloat::IsInfinity

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 275 · function

```
bool FFloat3PackedSE::FFloat3PackedSE::PackedFloat::IsInfinity()
```

AST · строки 275–275

```
275 Возвращает (e == 0xff) && (m == 0)
```

<a id="sym-1197265"></a>

## FFloat3PackedSE::FFloat3PackedSE::PackedFloat::IsNaN

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 276 · function

```
bool FFloat3PackedSE::FFloat3PackedSE::PackedFloat::IsNaN()
```

AST · строки 276–276

```
276 Возвращает (e == 0xff) && (m != 0)
```

<a id="sym-1197266"></a>

## FFloat3PackedSE::ToLinearColor

Source/Runtime/Core/Private/Math/PackedVector.cpp, строка 331 · function

```
FLinearColor FFloat3PackedSE::ToLinearColor() const
```

AST · строки 331–337

```
333 Объявляет — int32 SharedExponent8Bits = 0x33800000 + (SharedExponent << 23);
334 Объявляет — float Scale = BitCast<float, int32>(SharedExponent8Bits);
336 Возвращает FLinearColor( Scale * float(RMantissa), Scale * float(GMantissa), Scale * float(BMantissa),1.0f )
```

<a id="sym-1197267"></a>

## Factorial

Source/Runtime/Core/Private/Math/SHMath.cpp, строка 17 · function

```
int32 Factorial(int32 A)
```

AST · строки 17–27

```
19 Если (A == 0)
21   Возвращает 1
23 Иначе
25   Возвращает A * Factorial(A - 1)
```

<a id="sym-1197268"></a>

## InitSHTables

Source/Runtime/Core/Private/Math/SHMath.cpp, строка 30 · function

```
int32 InitSHTables()
```

AST · строки 30–57

```
32 Объявляет — int32 L = 0, M = 0;
35 Цикл — for(int32 BasisIndex = 0;BasisIndex < 9;BasisIndex++)
37   Записывает в BasisL[BasisIndex] значение L
38   Записывает в BasisM[BasisIndex] значение M
40   Записывает в NormalizationConstants[BasisIndex] значение FMath::Sqrt( (float(2 * L + 1) / float(4 * UE_PI)) * (float(Factorial(L - FMath::Abs(M))) / float(Factorial(L + FMath::Abs(M)))) )
45   Если (M != 0)
46     Обновляет NormalizationConstants[BasisIndex] операцией *= с FMath::Sqrt(2.f)
48   Операция — M++
49   Если (M > L)
51     Операция — L++
52     Записывает в M значение -L
56 Возвращает 0
```

<a id="sym-1197269"></a>

## SafeSqrt

Source/Runtime/Core/Private/Math/SHMath.cpp, строка 61 · function

```
float SafeSqrt(float F)
```

AST · строки 61–64

```
63 Возвращает FMath::Abs(F) > UE_KINDA_SMALL_NUMBER ? FMath::Sqrt(F) : 0.f
```

<a id="sym-1197270"></a>

## LegendrePolynomial

Source/Runtime/Core/Private/Math/SHMath.cpp, строка 67 · function

```
float LegendrePolynomial(int32 L,int32 M,float X)
```

AST · строки 67–126

```
69 Выбор ветви — switch(L)
71   Ветка 0
72     Возвращает 1
73   Ветка 1
74     Если (M == 0)
75       Возвращает X
76     Иначе
76       Если (M == 1)
77         Возвращает -SafeSqrt(1 - X * X)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка 2
80     Если (M == 0)
81       Возвращает -0.5f + (3 * X * X) / 2
82     Иначе
82       Если (M == 1)
83         Возвращает -3 * X * SafeSqrt(1 - X * X)
84       Иначе
84         Если (M == 2)
85           Возвращает -3 * (-1 + X * X)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка 3
88     Если (M == 0)
89       Возвращает -(3 * X) / 2 + (5 * X * X * X) / 2
90     Иначе
90       Если (M == 1)
91         Возвращает -3 * SafeSqrt(1 - X * X) / 2 * (-1 + 5 * X * X)
92       Иначе
92         Если (M == 2)
93           Возвращает -15 * (-X + X * X * X)
94         Иначе
94           Если (M == 3)
95             Возвращает -15 * FMath::Pow(1 - X * X,1.5f)
96     Выходит из ближайшего цикла или switch — break;
97   Ветка 4
98     Если (M == 0)
99       Возвращает 0.125f * (3.0f - 30.0f * X * X + 35.0f * X * X * X * X)
100     Иначе
100       Если (M == 1)
101         Возвращает -2.5f * X * SafeSqrt(1.0f - X * X) * (7.0f * X * X - 3.0f)
102       Иначе
102         Если (M == 2)
103           Возвращает -7.5f * (1.0f - 8.0f * X * X + 7.0f * X * X * X * X)
104         Иначе
104           Если (M == 3)
105             Возвращает -105.0f * X * FMath::Pow(1 - X * X,1.5f)
106           Иначе
106             Если (M == 4)
107               Возвращает 105.0f * FMath::Square(X * X - 1.0f)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка 5
110     Если (M == 0)
111       Возвращает 0.125f * X * (15.0f - 70.0f * X * X + 63.0f * X * X * X * X)
112     Иначе
112       Если (M == 1)
113         Возвращает -1.875f * SafeSqrt(1.0f - X * X) * (1.0f - 14.0f * X * X + 21.0f * X * X * X * X)
114       Иначе
114         Если (M == 2)
115           Возвращает -52.5f * (X - 4.0f * X * X * X + 3.0f * X * X * X * X * X)
116         Иначе
116           Если (M == 3)
117             Возвращает -52.5f * FMath::Pow(1.0f - X * X,1.5f) * (9.0f * X * X - 1.0f)
118           Иначе
118             Если (M == 4)
119               Возвращает 945.0f * X * FMath::Square(X * X - 1)
120             Иначе
120               Если (M == 5)
121                 Возвращает -945.0f * FMath::Pow(1.0f - X * X,2.5f)
122     Выходит из ближайшего цикла или switch — break;
123 Операция — ;
125 Возвращает 0.0f
```

<a id="sym-1197271"></a>

## SHGetLuminanceFactors

Source/Runtime/Core/Private/Math/SHMath.cpp, строка 128 · function

```
FLinearColor SHGetLuminanceFactors()
```

AST · строки 128–140

```
130 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.LegacyLuminanceFactors"));
132 Если (CVar && CVar->GetInt() != 0)
134   Возвращает FLinearColor(0.3f, 0.59f, 0.11f)
136 Иначе
138   Возвращает UE::Color::FColorSpace::GetWorking().GetLuminanceFactors()
```

<a id="sym-1197272"></a>

## FSobol::Evaluate

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 12 · function

```
float FSobol::Evaluate(int32 Index,int32 Dim,int32 Seed)
```

AST · строки 12–20

```
14 Вызывает check(Dim >= 0 && Dim <= MaxDimension)
15 Объявляет — int32 Result = Seed & 0xffffff;
16 Цикл — for (int i = 0; i < 32; ++i, Index >>= 1)
17   Обновляет Result операцией ^= с (Index & 1) * DirectionNumbers[Dim][i]
19 Возвращает float(Result) * 5.96046448e-08f
```

<a id="sym-1197273"></a>

## FSobol::Next

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 22 · function

```
float FSobol::Next(int32 Index,int32 Dim,float Value)
```

AST · строки 22–34

```
24 Если (Index == 0)
26   Возвращает Value
29 Вызывает check(Dim >= 0 && Dim <= MaxDimension)
30 Объявляет — int32 Result = FMath::FloorToInt(Value * 0x1000000) & 0xffffff;
31 Объявляет — int32 ChangedBit = FMath::CountTrailingZeros(Index) & 31;
32 Обновляет Result операцией ^= с GrayNumbers[Dim][ChangedBit]
33 Возвращает float(Result) * 5.96046448e-08f
```

<a id="sym-1197274"></a>

## FSobol::Evaluate

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 36 · function

```
FVector2D FSobol::Evaluate(int32 Index,int32 CellBits,FIntPoint Cell,FIntPoint Seed)
```

AST · строки 36–61

```
38 Вызывает check(CellBits >= 0 && CellBits <= MaxCell2DBits)
39 Объявляет — int32 CellMask = (1 << CellBits) - 1;
40 Записывает в Cell значение FIntPoint(Cell.X & CellMask, Cell.Y & CellMask)
41 Объявляет — FIntPoint Result = FIntPoint((Seed.X & 0xffffff) >> CellBits, (Seed.Y & 0xffffff) >> CellBits);
43 Цикл — for (int i = 0; (i < CellBits) && (Cell.X != 0); ++i, Cell.X >>= 1)
45   Обновляет Result.X операцией ^= с (Cell.X & 1) * Cell2DDirectionNumbers[CellBits][i][0]
46   Обновляет Result.Y операцией ^= с (Cell.X & 1) * Cell2DDirectionNumbers[CellBits][i][1]
48 Цикл — for (int i = CellBits; (i < 2*CellBits) && (Cell.Y != 0); ++i, Cell.Y >>= 1)
50   Обновляет Result.X операцией ^= с (Cell.Y & 1) * Cell2DDirectionNumbers[CellBits][i][0]
51   Обновляет Result.Y операцией ^= с (Cell.Y & 1) * Cell2DDirectionNumbers[CellBits][i][1]
53 Цикл — for (int i = 2*CellBits; (i < 32) && (Index != 0); ++i, Index >>= 1)
55   Обновляет Result.X операцией ^= с (Index & 1) * Cell2DDirectionNumbers[CellBits][i][0]
56   Обновляет Result.Y операцией ^= с (Index & 1) * Cell2DDirectionNumbers[CellBits][i][1]
59 Объявляет — const float CellScale = float(1 << (24 - CellBits));
60 Возвращает FVector2D(Result) / CellScale
```

<a id="sym-1197275"></a>

## FSobol::Next

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 63 · function

```
FVector2D FSobol::Next(int32 Index,int32 CellBits,FVector2D Value)
```

AST · строки 63–78

```
65 Если (Index == 0)
67   Возвращает Value
70 Вызывает check(CellBits >= 0 && CellBits <= MaxCell2DBits)
71 Объявляет — int32 ChangedBit = FMath::CountTrailingZeros(Index) & 31;
72 Объявляет — float CellScale = float(1 << (24 - CellBits));
74 Объявляет — FIntPoint Result = FIntPoint(int32(Value.X * CellScale) & 0xffffff, int32(Value.Y * CellScale) & 0xffffff);
75 Обновляет Result.X операцией ^= с Cell2DGrayNumbers[CellBits][ChangedBit][0]
76 Обновляет Result.Y операцией ^= с Cell2DGrayNumbers[CellBits][ChangedBit][1]
77 Возвращает FVector2D(Result) / CellScale
```

<a id="sym-1197276"></a>

## FSobol::Evaluate

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 81 · function

```
FVector FSobol::Evaluate(int32 Index,int32 CellBits,FIntVector Cell,FIntVector Seed)
```

AST · строки 81–115

```
83 Вызывает check(CellBits >= 0 && CellBits <= MaxCell2DBits)
84 Объявляет — int32 CellMask = (1 << CellBits) - 1;
85 Записывает в Cell значение FIntVector(Cell.X & CellMask, Cell.Y & CellMask, Cell.Z & CellMask)
86 Объявляет — FIntVector Result = FIntVector((Seed.X & 0xffffff) >> CellBits, (Seed.Y & 0xffffff) >> CellBits, (Seed.Z & 0xffffff) >> CellBits);
88 Цикл — for (int i = 0; (i < CellBits) && (Cell.X != 0); ++i, Cell.X >>= 1)
90   Обновляет Result.X операцией ^= с (Cell.X & 1) * Cell3DDirectionNumbers[CellBits][i][0]
91   Обновляет Result.Y операцией ^= с (Cell.X & 1) * Cell3DDirectionNumbers[CellBits][i][1]
92   Обновляет Result.Z операцией ^= с (Cell.X & 1) * Cell3DDirectionNumbers[CellBits][i][2]
94 Цикл — for (int i = CellBits; (i < 2*CellBits) && (Cell.Y != 0); ++i, Cell.Y >>= 1)
96   Обновляет Result.X операцией ^= с (Cell.Y & 1) * Cell3DDirectionNumbers[CellBits][i][0]
97   Обновляет Result.Y операцией ^= с (Cell.Y & 1) * Cell3DDirectionNumbers[CellBits][i][1]
98   Обновляет Result.Z операцией ^= с (Cell.Y & 1) * Cell3DDirectionNumbers[CellBits][i][2]
100 Цикл — for (int i = 2*CellBits; (i < 3*CellBits) && (Cell.Z != 0); ++i, Cell.Z >>= 1)
102   Обновляет Result.X операцией ^= с (Cell.Z & 1) * Cell3DDirectionNumbers[CellBits][i][0]
103   Обновляет Result.Y операцией ^= с (Cell.Z & 1) * Cell3DDirectionNumbers[CellBits][i][1]
104   Обновляет Result.Z операцией ^= с (Cell.Z & 1) * Cell3DDirectionNumbers[CellBits][i][2]
106 Цикл — for (int i = 3*CellBits; (i < 32) && (Index != 0); ++i, Index >>= 1)
108   Обновляет Result.X операцией ^= с (Index & 1) * Cell3DDirectionNumbers[CellBits][i][0]
109   Обновляет Result.Y операцией ^= с (Index & 1) * Cell3DDirectionNumbers[CellBits][i][1]
110   Обновляет Result.Z операцией ^= с (Index & 1) * Cell3DDirectionNumbers[CellBits][i][2]
113 Объявляет — const float CellScale = float(1 << (24 - CellBits));
114 Возвращает FVector(Result) / CellScale
```

<a id="sym-1197277"></a>

## FSobol::Next

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 117 · function

```
FVector FSobol::Next(int32 Index,int32 CellBits,FVector Value)
```

AST · строки 117–133

```
119 Если (Index == 0)
121   Возвращает Value
124 Вызывает check(CellBits >= 0 && CellBits <= MaxCell2DBits)
125 Объявляет — int32 ChangedBit = FMath::CountTrailingZeros(Index) & 31;
126 Объявляет — float CellScale = float(1 << (24 - CellBits));
128 Объявляет — FIntVector Result = FIntVector(int32(Value.X * CellScale) & 0xffffff, int32(Value.Y * CellScale) & 0xffffff, int32(Value.Z * CellScale) & 0xffffff);
129 Обновляет Result.X операцией ^= с Cell3DGrayNumbers[CellBits][ChangedBit][0]
130 Обновляет Result.Y операцией ^= с Cell3DGrayNumbers[CellBits][ChangedBit][1]
131 Обновляет Result.Z операцией ^= с Cell3DGrayNumbers[CellBits][ChangedBit][2]
132 Возвращает FVector(Result) / CellScale
```

<a id="sym-1197278"></a>

## FSobol::ComputeGPUSpatialSeed

Source/Runtime/Core/Private/Math/Sobol.cpp, строка 241 · function

```
uint16 FSobol::ComputeGPUSpatialSeed(int32 x,int32 y,int32 Index)
```

AST · строки 241–275

```
243 Вызывает check(x >= 0 && x < 16)
244 Вызывает check(y >= 0 && y < 16)
246 Объявляет — uint16 Result = 0;
247 Если (Index == 0)
249   Записывает в Result значение (x & 0x001) ? 0xf68e : 0
250   Обновляет Result операцией ^= с (x & 0x002) ? 0x8e56 : 0
251   Обновляет Result операцией ^= с (x & 0x004) ? 0x1135 : 0
252   Обновляет Result операцией ^= с (x & 0x008) ? 0x220a : 0
253   Обновляет Result операцией ^= с (y & 0x001) ? 0x94c4 : 0
254   Обновляет Result операцией ^= с (y & 0x002) ? 0x4ac2 : 0
255   Обновляет Result операцией ^= с (y & 0x004) ? 0xfb57 : 0
256   Обновляет Result операцией ^= с (y & 0x008) ? 0x0454 : 0
258 Иначе
258   Если (Index == 1)
260     Записывает в Result значение (x & 0x001) ? 0x4414 : 0
261     Обновляет Result операцией ^= с (x & 0x002) ? 0x8828 : 0
262     Обновляет Result операцией ^= с (x & 0x004) ? 0xe69e : 0
263     Обновляет Result операцией ^= с (x & 0x008) ? 0xae76 : 0
264     Обновляет Result операцией ^= с (y & 0x001) ? 0xa28a : 0
265     Обновляет Result операцией ^= с (y & 0x002) ? 0x265e : 0
266     Обновляет Result операцией ^= с (y & 0x004) ? 0xe69e : 0
267     Обновляет Result операцией ^= с (y & 0x008) ? 0xae76 : 0
269   Иначе
271     Вызывает check(0)
274 Возвращает Result
```

<a id="sym-1197279"></a>

## UE::Math::ConstructFromPoints

Source/Runtime/Core/Private/Math/Sphere.cpp, строка 14 · function

```
void UE::Math::ConstructFromPoints(TSphere<T> & ThisSphere,const TVector<T> * Points,int32 Count)
```

AST · строки 14–67

```
16 Вызывает check(Count > 0)
19 Объявляет — int32 MinIndex[3] = { 0, 0, 0 };
20 Объявляет — int32 MaxIndex[3] = { 0, 0, 0 };
22 Цикл — for (int i = 0; i < Count; i++)
24   Цикл — for (int k = 0; k < 3; k++)
26     Записывает в MinIndex[k] значение Points[i][k] < Points[MinIndex[k]][k] ? i : MinIndex[k]
27     Записывает в MaxIndex[k] значение Points[i][k] > Points[MaxIndex[k]][k] ? i : MaxIndex[k]
31 Объявляет — T LargestDistSqr = 0.0f;
32 Объявляет — int32 LargestAxis = 0;
33 Цикл — for (int k = 0; k < 3; k++)
35   Объявляет — TVector<T> PointMin = Points[MinIndex[k]];
36   Объявляет — TVector<T> PointMax = Points[MaxIndex[k]];
38   Объявляет — T DistSqr = (PointMax - PointMin).SizeSquared();
39   Если (DistSqr > LargestDistSqr)
41     Записывает в LargestDistSqr значение DistSqr
42     Записывает в LargestAxis значение k
46 Объявляет — TVector<T> PointMin = Points[MinIndex[LargestAxis]];
47 Объявляет — TVector<T> PointMax = Points[MaxIndex[LargestAxis]];
49 Записывает в ThisSphere.Center значение 0.5f * (PointMin + PointMax)
50 Записывает в ThisSphere.W значение 0.5f * FMath::Sqrt(LargestDistSqr)
51 Объявляет — T WSqr = ThisSphere.W * ThisSphere.W;
54 Цикл — for (int i = 0; i < Count; i++)
56   Объявляет — T DistSqr = (Points[i] - ThisSphere.Center).SizeSquared();
58   Если (DistSqr > WSqr)
60     Объявляет — T Dist = FMath::Sqrt(DistSqr);
61     Объявляет — T t = 0.5f + 0.5f * (ThisSphere.W / Dist);
63     Записывает в ThisSphere.Center значение FMath::LerpStable(Points[i], ThisSphere.Center, t)
64     Записывает в ThisSphere.W значение 0.5f * (ThisSphere.W + Dist)
```

<a id="sym-1197280"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Private/Math/Sphere.cpp, строка 69 · function

```
UE::Math::TSphere::TSphere(const TVector<float> * Points,int32 Count)
```

Передаёт управление ConstructFromPoints с аргументами *this, Points, Count. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ConstructFromPoints(*this, Points, Count)
```

<a id="sym-1197281"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Private/Math/Sphere.cpp, строка 74 · function

```
UE::Math::TSphere::TSphere(const TVector<double> * Points,int32 Count)
```

Передаёт управление ConstructFromPoints с аргументами *this, Points, Count. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ConstructFromPoints(*this, Points, Count)
```

<a id="sym-1197282"></a>

## UE::Math::ConstructFromSpheres

Source/Runtime/Core/Private/Math/Sphere.cpp, строка 81 · function

```
void UE::Math::ConstructFromSpheres(TSphere<T> & ThisSphere,const TSphere<T> * Spheres,int32 Count)
```

AST · строки 81–121

```
83 Вызывает check(Count > 0)
86 Объявляет — int32 MinIndex[3] = { 0, 0, 0 };
87 Объявляет — int32 MaxIndex[3] = { 0, 0, 0 };
89 Цикл — for (int i = 0; i < Count; i++)
91   Цикл — for (int k = 0; k < 3; k++)
93     Записывает в MinIndex[k] значение Spheres[i].Center[k] - Spheres[i].W < Spheres[MinIndex[k]].Center[k] - Spheres[MinIndex[k]].W ? i : MinIndex[k]
94     Записывает в MaxIndex[k] значение Spheres[i].Center[k] + Spheres[i].W > Spheres[MaxIndex[k]].Center[k] + Spheres[MaxIndex[k]].W ? i : MaxIndex[k]
98 Объявляет — T LargestDist = 0.0f;
99 Объявляет — int32 LargestAxis = 0;
100 Цикл — for (int k = 0; k < 3; k++)
102   Объявляет — TSphere<T> SphereMin = Spheres[MinIndex[k]];
103   Объявляет — TSphere<T> SphereMax = Spheres[MaxIndex[k]];
105   Объявляет — T Dist = (SphereMax.Center - SphereMin.Center).Size() + SphereMin.W + SphereMax.W;
106   Если (Dist > LargestDist)
108     Записывает в LargestDist значение Dist
109     Записывает в LargestAxis значение k
113 Записывает в ThisSphere значение Spheres[MinIndex[LargestAxis]]
114 Обновляет ThisSphere операцией += с Spheres[MaxIndex[LargestAxis]]
117 Цикл — for (int i = 0; i < Count; i++)
119   Обновляет ThisSphere операцией += с Spheres[i]
```

<a id="sym-1197283"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Private/Math/Sphere.cpp, строка 123 · function

```
UE::Math::TSphere::TSphere(const TSphere<float> * Spheres,int32 Count)
```

Передаёт управление ConstructFromSpheres с аргументами *this, Spheres, Count. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ConstructFromSpheres(*this, Spheres, Count)
```

<a id="sym-1197284"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Private/Math/Sphere.cpp, строка 128 · function

```
UE::Math::TSphere::TSphere(const TSphere<double> * Spheres,int32 Count)
```

Передаёт управление ConstructFromSpheres с аргументами *this, Spheres, Count. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает ConstructFromSpheres(*this, Spheres, Count)
```

<a id="sym-1197285"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Math/Transform.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTransform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1197286"></a>

## UE::Math::TTransform::DebugPrint

Source/Runtime/Core/Private/Math/Transform.cpp, строка 29 · function

```
void UE::Math::TTransform::DebugPrint() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogTransform, Log, "%ls", *ToHumanReadableString())
```

<a id="sym-1197287"></a>

## UE::Math::TTransform::ToHumanReadableString

Source/Runtime/Core/Private/Math/Transform.cpp, строка 35 · function

```
FString UE::Math::TTransform::ToHumanReadableString() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 35–46

```
37 Объявляет — TRotator<T> R(GetRotation());
38 Объявляет — TVector<T> TT(GetTranslation());
39 Объявляет — TVector<T> S(GetScale3D());
41 Объявляет — FString Output = FString::Printf(TEXT("Rotation: Pitch %f Yaw %f Roll %f\r\n"), R.Pitch, R.Yaw, R.Roll);
42 Обновляет Output операцией += с FString::Printf(TEXT("Translation: %f %f %f\r\n"), TT.X, TT.Y, TT.Z)
43 Обновляет Output операцией += с FString::Printf(TEXT("Scale3D: %f %f %f\r\n"), S.X, S.Y, S.Z)
45 Возвращает Output
```

<a id="sym-1197288"></a>

## UE::Math::TTransform::ToString

Source/Runtime/Core/Private/Math/Transform.cpp, строка 50 · function

```
FString UE::Math::TTransform::ToString() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 50–57

```
52 Объявляет — const TRotator<T> R(Rotator());
53 Объявляет — const TVector<T> TT(GetTranslation());
54 Объявляет — const TVector<T> S(GetScale3D());
56 Возвращает FString::Printf(TEXT("%f,%f,%f|%f,%f,%f|%f,%f,%f"), TT.X, TT.Y, TT.Z, R.Pitch, R.Yaw, R.Roll, S.X, S.Y, S.Z)
```

<a id="sym-1197289"></a>

## UE::Math::TTransform::InitFromString

Source/Runtime/Core/Private/Math/Transform.cpp, строка 60 · function

```
bool UE::Math::TTransform::InitFromString(const FString & Source)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 60–94

```
62 Объявляет — TArray<FString> ComponentStrings;
63 Вызывает Source.ParseIntoArray(ComponentStrings, TEXT("|"), true)
64 Объявляет — const int32 NumComponents = ComponentStrings.Num();
65 Если (3 != NumComponents)
67   Возвращает false
71 Объявляет — TVector<T> ParsedTranslation = TVector<T>::ZeroVector;
72 Если ( !FDefaultValueHelper::ParseVector(ComponentStrings[0], ParsedTranslation) )
74   Возвращает false
78 Объявляет — TRotator<T> ParsedRotation = TRotator<T>::ZeroRotator;
79 Если ( !FDefaultValueHelper::ParseRotator(ComponentStrings[1], ParsedRotation) )
81   Возвращает false
85 Объявляет — TVector<T> ParsedScale = TVector<T>::OneVector;
86 Если ( !FDefaultValueHelper::ParseVector(ComponentStrings[2], ParsedScale) )
88   Возвращает false
91 Вызывает SetComponents(TQuat<T>(ParsedRotation), ParsedTranslation, ParsedScale)
93 Возвращает true
```

<a id="sym-1197290"></a>

## UE::Math::TTransform::GetRelativeTransformReverse

Source/Runtime/Core/Private/Math/Transform.cpp, строка 98 · function

```
TTransform<T> UE::Math::TTransform::GetRelativeTransformReverse(const TTransform<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 98–123

```
106 Объявляет — TTransform<T> Result;
108 Объявляет — TVector<T> SafeRecipScale3D = GetSafeScaleReciprocal(Scale3D);
109 Записывает в Result.Scale3D значение Other.Scale3D * SafeRecipScale3D
111 Записывает в Result.Rotation значение Other.Rotation * Rotation.Inverse()
113 Записывает в Result.Translation значение Other.Translation - (Result.Rotation * (Result.Scale3D * Translation))
115 Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
116   Объявляет — TMatrix<T> AM = ToMatrixWithScale();
117   Объявляет — TMatrix<T> BM = Other.ToMatrixWithScale();
119   Вызывает Result.DebugEqualMatrix(AM.InverseFast() * BM)
122 Возвращает Result
```

<a id="sym-1197291"></a>

## UE::Math::TTransform::SetToRelativeTransform

Source/Runtime/Core/Private/Math/Transform.cpp, строка 130 · function

```
void UE::Math::TTransform::SetToRelativeTransform(const TTransform<T> & ParentTransform)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 130–153

```
138 Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
139   Объявляет — TMatrix<T> AM = ToMatrixWithScale();
140   Объявляет — TMatrix<T> BM = ParentTransform.ToMatrixWithScale();
143 Объявляет — const TVector<T> SafeRecipScale3D = GetSafeScaleReciprocal(ParentTransform.Scale3D, UE_SMALL_NUMBER);
144 Объявляет — const TQuat<T> InverseRot = ParentTransform.Rotation.Inverse();
146 Обновляет Scale3D операцией *= с SafeRecipScale3D
147 Записывает в Translation значение (InverseRot * (Translation - ParentTransform.Translation)) * SafeRecipScale3D
148 Записывает в Rotation значение InverseRot * Rotation
150 Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
151   Вызывает DebugEqualMatrix(AM * BM.InverseFast())
```

<a id="sym-1197292"></a>

## UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale

Source/Runtime/Core/Private/Math/Transform.cpp, строка 156 · function

```
void UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * Base,const TTransform<T> * Relative)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 156–166

```
160 Объявляет — TMatrix<T> AM = Base->ToMatrixWithScale();
161 Объявляет — TMatrix<T> BM = Relative->ToMatrixWithScale();
163 Объявляет — TVector<T> SafeRecipScale3D = GetSafeScaleReciprocal(Relative->Scale3D, UE_SMALL_NUMBER);
164 Объявляет — TVector<T> DesiredScale3D = Base->Scale3D*SafeRecipScale3D;
165 Вызывает ConstructTransformFromMatrixWithDesiredScale(AM, BM.Inverse(), DesiredScale3D, *OutTransform)
```

<a id="sym-1197293"></a>

## UE::Math::TTransform::GetRelativeTransform

Source/Runtime/Core/Private/Math/Transform.cpp, строка 169 · function

```
TTransform<T> UE::Math::TTransform::GetRelativeTransform(const TTransform<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 169–209

```
177 Объявляет — TTransform<T> Result;
179 Если (AnyHasNegativeScale(Scale3D, Other.GetScale3D()))
182   Вызывает GetRelativeTransformUsingMatrixWithScale(&Result, this, &Other)
184 Иначе
186   Объявляет — TVector<T> SafeRecipScale3D = GetSafeScaleReciprocal(Other.Scale3D, UE_SMALL_NUMBER);
187   Записывает в Result.Scale3D значение Scale3D*SafeRecipScale3D
189   Если (Other.Rotation.IsNormalized() == false)
191     Возвращает TTransform<T>::Identity
194   Объявляет — TQuat<T> Inverse = Other.Rotation.Inverse();
195   Записывает в Result.Rotation значение Inverse*Rotation
197   Записывает в Result.Translation значение (Inverse*(Translation - Other.Translation))*(SafeRecipScale3D)
199   Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
200     Объявляет — TMatrix<T> AM = ToMatrixWithScale();
201     Объявляет — TMatrix<T> BM = Other.ToMatrixWithScale();
203     Вызывает Result.DebugEqualMatrix(AM * BM.InverseFast())
208 Возвращает Result
```

<a id="sym-1197294"></a>

## UE::Math::TTransform::DebugEqualMatrix

Source/Runtime/Core/Private/Math/Transform.cpp, строка 212 · function

```
bool UE::Math::TTransform::DebugEqualMatrix(const TMatrix<T> & Matrix) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 212–241

```
214 Объявляет — TTransform<T> TestResult(Matrix);
215 Если (!Equals(TestResult))
218   Если (!Scale3D.Equals(TestResult.Scale3D, 0.01f))
220     Вызывает UE_LOGF(LogTransform, Log, "Matrix(S)\t%ls", *TestResult.Scale3D.ToString())
221     Вызывает UE_LOGF(LogTransform, Log, "VQS(S)\t%ls", *Scale3D.ToString())
225   Если (!Rotation.Equals(TestResult.Rotation))
227     Вызывает UE_LOGF(LogTransform, Log, "Matrix(R)\t%ls", *TestResult.Rotation.ToString())
228     Вызывает UE_LOGF(LogTransform, Log, "VQS(R)\t%ls", *Rotation.ToString())
232   Если (!Translation.Equals(TestResult.Translation, 0.01f))
234     Вызывает UE_LOGF(LogTransform, Log, "Matrix(T)\t%ls", *TestResult.Translation.ToString())
235     Вызывает UE_LOGF(LogTransform, Log, "VQS(T)\t%ls", *Translation.ToString())
237   Возвращает false
240 Возвращает true
```

<a id="sym-1197295"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTransform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1197296"></a>

## UE::Math::TTransform::DebugPrint

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 36 · function

```
void UE::Math::TTransform::DebugPrint() const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 36–39

```
38 Вызывает UE_LOGF(LogTransform, Log, "%ls", *ToHumanReadableString())
```

<a id="sym-1197297"></a>

## UE::Math::TTransform::ToHumanReadableString

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 42 · function

```
FString UE::Math::TTransform::ToHumanReadableString() const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 42–53

```
44 Объявляет — TRotator<T> R(GetRotation());
45 Объявляет — TVector<T> Tr(GetTranslation());
46 Объявляет — TVector<T> S(GetScale3D());
48 Объявляет — FString Output= FString::Printf(TEXT("Rotation: Pitch %f Yaw %f Roll %f\r\n"), R.Pitch, R.Yaw, R.Roll);
49 Обновляет Output операцией += с FString::Printf(TEXT("Translation: %f %f %f\r\n"), Tr.X, Tr.Y, Tr.Z)
50 Обновляет Output операцией += с FString::Printf(TEXT("Scale3D: %f %f %f\r\n"), S.X, S.Y, S.Z)
52 Возвращает Output
```

<a id="sym-1197298"></a>

## UE::Math::TTransform::ToString

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 57 · function

```
FString UE::Math::TTransform::ToString() const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 57–64

```
59 Объявляет — const TRotator<T> R(Rotator());
60 Объявляет — const TVector<T> Tr(GetTranslation());
61 Объявляет — const TVector<T> S(GetScale3D());
63 Возвращает FString::Printf(TEXT("%f,%f,%f|%f,%f,%f|%f,%f,%f"), Tr.X, Tr.Y, Tr.Z, R.Pitch, R.Yaw, R.Roll, S.X, S.Y, S.Z)
```

<a id="sym-1197299"></a>

## UE::Math::TTransform::InitFromString

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 67 · function

```
bool UE::Math::TTransform::InitFromString(const FString & Source)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 67–101

```
69 Объявляет — TArray<FString> ComponentStrings;
70 Вызывает Source.ParseIntoArray(ComponentStrings, TEXT("|"), true)
71 Объявляет — const int32 NumComponents = ComponentStrings.Num();
72 Если (3 != NumComponents)
74   Возвращает false
78 Объявляет — TVector<T> ParsedTranslation = TVector<T>::ZeroVector;
79 Если ( !FDefaultValueHelper::ParseVector(ComponentStrings[0], ParsedTranslation) )
81   Возвращает false
85 Объявляет — TRotator<T> ParsedRotation = TRotator<T>::ZeroRotator;
86 Если ( !FDefaultValueHelper::ParseRotator(ComponentStrings[1], ParsedRotation) )
88   Возвращает false
92 Объявляет — TVector<T> Scale = TVector<T>::OneVector;
93 Если ( !FDefaultValueHelper::ParseVector(ComponentStrings[2], Scale) )
95   Возвращает false
98 Вызывает SetComponents(TQuat<T>::MakeFromRotator(ParsedRotation), ParsedTranslation, Scale)
100 Возвращает true
```

<a id="sym-1197300"></a>

## UE::Math::TTransform::GetRelativeTransformReverse

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 105 · function

```
TTransform<T> UE::Math::TTransform::GetRelativeTransformReverse(const TTransform<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 105–143

```
113 Объявляет — TTransform<T> Result;
116 Объявляет — TransformVectorRegister VSafeScale3D = VectorSet_W0(GetSafeScaleReciprocal(Scale3D));
117 Объявляет — TransformVectorRegister VScale3D = VectorMultiply(Other.Scale3D, VSafeScale3D);
120 Объявляет — TransformVectorRegister VInverseRot = VectorQuaternionInverse(Rotation);
121 Объявляет — TransformVectorRegister VRotation = VectorQuaternionMultiply2(Other.Rotation, VInverseRot);
124 Объявляет — TransformVectorRegister VRS = VectorQuaternionRotateVector(VRotation, VectorMultiply(VScale3D, Translation));
127 Объявляет — TransformVectorRegister VTranslation = VectorSet_W0(VectorSubtract(Other.Translation, VRS));
129 Записывает в Result.Scale3D значение VScale3D
130 Записывает в Result.Translation значение VTranslation
131 Записывает в Result.Rotation значение VRotation
133 Вызывает Result.DiagnosticCheckNaN_All()
135 Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
136   Объявляет — TMatrix<T> AM = ToMatrixWithScale();
137   Объявляет — TMatrix<T> BM = Other.ToMatrixWithScale();
139   Вызывает Result.DebugEqualMatrix(AM.InverseFast() * BM)
142 Возвращает Result
```

<a id="sym-1197301"></a>

## UE::Math::TTransform::SetToRelativeTransform

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 150 · function

```
void UE::Math::TTransform::SetToRelativeTransform(const TTransform<T> & ParentTransform)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 150–187

```
158 Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
159   Объявляет — TMatrix<T> AM = ToMatrixWithScale();
160   Объявляет — TMatrix<T> BM = ParentTransform.ToMatrixWithScale();
163 Вызывает checkSlow(ParentTransform.IsRotationNormalized())
166 Объявляет — TransformVectorRegister VSafeScale3D = VectorSet_W0(GetSafeScaleReciprocal(ParentTransform.Scale3D, ScalarRegister(UE_SMALL_NUMBER)));
167 Записывает в Scale3D значение VectorMultiply(Scale3D, VSafeScale3D)
170 Объявляет — TransformVectorRegister VQTranslation = VectorSet_W0(VectorSubtract(Translation, ParentTransform.Translation));
173 Объявляет — TransformVectorRegister VInverseParentRot = VectorQuaternionInverse(ParentTransform.Rotation);
174 Объявляет — TransformVectorRegister VR = VectorQuaternionRotateVector(VInverseParentRot, VQTranslation);
177 Записывает в Translation значение VectorMultiply(VR, VSafeScale3D)
180 Записывает в Rotation значение VectorQuaternionMultiply2(VInverseParentRot, Rotation)
182 Вызывает DiagnosticCheckNaN_All()
184 Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
185   Вызывает DebugEqualMatrix(AM * BM.InverseFast())
```

<a id="sym-1197302"></a>

## UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 190 · function

```
void UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * Base,const TTransform<T> * Relative)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 190–202

```
194 Объявляет — TMatrix<T> AM = Base->ToMatrixWithScale();
195 Объявляет — TMatrix<T> BM = Relative->ToMatrixWithScale();
198 Объявляет — static ScalarRegister STolerance(UE_SMALL_NUMBER);
199 Объявляет — TransformVectorRegister VSafeScale3D = VectorSet_W0(GetSafeScaleReciprocal(Relative->Scale3D, STolerance));
200 Объявляет — TransformVectorRegister VScale3D = VectorMultiply(Base->Scale3D, VSafeScale3D);
201 Вызывает ConstructTransformFromMatrixWithDesiredScale(AM, BM.Inverse(), VScale3D, *OutTransform)
```

<a id="sym-1197303"></a>

## UE::Math::TTransform::GetRelativeTransform

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 205 · function

```
TTransform<T> UE::Math::TTransform::GetRelativeTransform(const TTransform<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 205–260

```
213 Объявляет — TTransform<T> Result;
215 Если (Other.IsRotationNormalized() == false)
217   Возвращает TTransform<T>::Identity
220 Если (Private_AnyHasNegativeScale(this->Scale3D, Other.Scale3D))
223   Вызывает GetRelativeTransformUsingMatrixWithScale(&Result, this, &Other)
225 Иначе
228   Объявляет — static ScalarRegister STolerance(UE_SMALL_NUMBER);
229   Объявляет — TransformVectorRegister VSafeScale3D = VectorSet_W0(GetSafeScaleReciprocal(Other.Scale3D, STolerance));
231   Объявляет — TransformVectorRegister VScale3D = VectorMultiply(Scale3D, VSafeScale3D);
234   Объявляет — TransformVectorRegister VQTranslation = VectorSet_W0(VectorSubtract(Translation, Other.Translation));
237   Объявляет — TransformVectorRegister VInverseRot = VectorQuaternionInverse(Other.Rotation);
238   Объявляет — TransformVectorRegister VR = VectorQuaternionRotateVector(VInverseRot, VQTranslation);
241   Объявляет — TransformVectorRegister VTranslation = VectorMultiply(VR, VSafeScale3D);
244   Объявляет — TransformVectorRegister VRotation = VectorQuaternionMultiply2(VInverseRot, Rotation);
246   Записывает в Result.Scale3D значение VScale3D
247   Записывает в Result.Translation значение VTranslation
248   Записывает в Result.Rotation значение VRotation
250   Вызывает Result.DiagnosticCheckNaN_All()
251   Ветка препроцессора — #if DEBUG_INVERSE_TRANSFORM
252     Объявляет — TMatrix<T> AM = ToMatrixWithScale();
253     Объявляет — TMatrix<T> BM = Other.ToMatrixWithScale();
255     Вызывает Result.DebugEqualMatrix(AM * BM.InverseFast())
259 Возвращает Result
```

<a id="sym-1197304"></a>

## UE::Math::TTransform::DebugEqualMatrix

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 263 · function

```
bool UE::Math::TTransform::DebugEqualMatrix(const TMatrix<T> & Matrix) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 263–292

```
265 Объявляет — TTransform<T> TestResult(Matrix);
266 Если (!Equals(TestResult))
269   Если (!Scale3DEquals(TestResult, 0.01f))
271     Вызывает UE_LOGF(LogTransform, Log, "Matrix(S)\t%ls", *TestResult.GetScale3D().ToString())
272     Вызывает UE_LOGF(LogTransform, Log, "VQS(S)\t%ls", *GetScale3D().ToString())
276   Если (!RotationEquals(TestResult))
278     Вызывает UE_LOGF(LogTransform, Log, "Matrix(R)\t%ls", *TestResult.GetRotation().ToString())
279     Вызывает UE_LOGF(LogTransform, Log, "VQS(R)\t%ls", *GetRotation().ToString())
283   Если (!TranslationEquals(TestResult, 0.01f))
285     Вызывает UE_LOGF(LogTransform, Log, "Matrix(T)\t%ls", *TestResult.GetTranslation().ToString())
286     Вызывает UE_LOGF(LogTransform, Log, "VQS(T)\t%ls", *GetTranslation().ToString())
288   Возвращает false
291 Возвращает true
```

<a id="sym-1197305"></a>

## UE::Math::TTransform::Multiply

Source/Runtime/Core/Private/Math/TransformVectorized.cpp, строка 295 · function

```
void UE::Math::TTransform::Multiply(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

AST · строки 295–345

```
297 Вызывает A->DiagnosticCheckNaN_All()
298 Вызывает B->DiagnosticCheckNaN_All()
300 Вызывает checkSlow(A->IsRotationNormalized())
301 Вызывает checkSlow(B->IsRotationNormalized())
317 Вызывает checkSlow(VectorGetComponent(A->Scale3D, 3) == 0.f)
318 Вызывает checkSlow(VectorGetComponent(B->Scale3D, 3) == 0.f)
320 Если (Private_AnyHasNegativeScale(A->Scale3D, B->Scale3D))
323   Вызывает MultiplyUsingMatrixWithScale(OutTransform, A, B)
325 Иначе
327   Объявляет — const TransformVectorRegister QuatA = A->Rotation;
328   Объявляет — const TransformVectorRegister QuatB = B->Rotation;
329   Объявляет — const TransformVectorRegister TranslateA = A->Translation;
330   Объявляет — const TransformVectorRegister TranslateB = B->Translation;
331   Объявляет — const TransformVectorRegister ScaleA = A->Scale3D;
332   Объявляет — const TransformVectorRegister ScaleB = B->Scale3D;
335   Записывает в OutTransform->Rotation значение VectorQuaternionMultiply2(QuatB, QuatA)
338   Объявляет — const TransformVectorRegister ScaledTransA = VectorMultiply(TranslateA, ScaleB);
339   Объявляет — const TransformVectorRegister RotatedTranslate = VectorQuaternionRotateVector(QuatB, ScaledTransA);
340   Записывает в OutTransform->Translation значение VectorAdd(RotatedTranslate, TranslateB)
343   Записывает в OutTransform->Scale3D значение VectorMultiply(ScaleA, ScaleB)
```

<a id="sym-1197306"></a>

## UE_ARRAY_COUNT

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 275 · prototype

```
static_assert (==UE_ARRAY_COUNT (SupportedUnitsStrings)) UE_ARRAY_COUNT(DisplayStrings)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1197307"></a>

## UE_ARRAY_COUNT

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 276 · prototype

```
static_assert (==(uint32)EUnit::Unspecified) UE_ARRAY_COUNT(DisplayStrings)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1197308"></a>

## FUnitExpressionParser::FUnitExpressionParser

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 325 · function

```
FUnitExpressionParser::FUnitExpressionParser(EUnit InDefaultUnit)
```

AST · строки 325–448

```
327 Объявляет — using namespace ExpressionParser;
329 Вызывает TokenDefinitions.IgnoreWhitespace()
332 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FPlusEquals>)
333 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FMinusEquals>)
334 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FStarEquals>)
335 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FForwardSlashEquals>)
336 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FPlus>)
337 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FMinus>)
338 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FStar>)
339 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FForwardSlash>)
340 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSubExpressionStart>)
341 Вызывает TokenDefinitions.DefineToken(&ConsumeSymbol<FSubExpressionEnd>)
343 Вызывает TokenDefinitions.DefineToken([&](FExpressionTokenConsumer& Consumer){ return ConsumeNumberWithUnits(Consumer); })
345 Вызывает Grammar.DefineGrouping<FSubExpressionStart, FSubExpressionEnd>()
347 Вызывает Grammar.DefinePreUnaryOperator<FPlus>()
348 Вызывает Grammar.DefinePreUnaryOperator<FMinus>()
350 Вызывает Grammar.DefineBinaryOperator<FPlus>(5)
351 Вызывает Grammar.DefineBinaryOperator<FMinus>(5)
352 Вызывает Grammar.DefineBinaryOperator<FStar>(4)
353 Вызывает Grammar.DefineBinaryOperator<FForwardSlash>(4)
356 Вызывает JumpTable.MapPreUnary<FPlus>( [](const FNumericUnit<double>& N) { return FNumericUnit<double>(N.Value, N.Units); })
357 Вызывает JumpTable.MapPreUnary<FMinus>( [](const FNumericUnit<double>& N) { return FNumericUnit<double>(-N.Value, N.Units); })
360 Вызывает JumpTable.MapBinary<FPlus>([InDefaultUnit](const FNumericUnit<double>& A, const FNumericUnit<double>& B) -> FExpressionResult { // Have to ensure we're adding the correct units here EUnit UnitsLHS = A.Units, UnitsRHS = B.Units; if (UnitsLHS == EUnit::Unspecified && UnitsRHS != EUnit::Unspecified) { UnitsLHS = InDefaultUnit; } else if (UnitsLHS != EUnit::Unspecified && UnitsRHS == EUnit::Unspecified) { UnitsRHS = InDefaultUnit; } if (FUnitConversion::AreUnitsCompatible(UnitsLHS, UnitsRHS)) { if (UnitsLHS != EUnit::Unspecified) { return MakeValue(FNumericUnit<double>(A.Value + FUnitConversion::Convert(B.Value, UnitsRHS, UnitsLHS), UnitsLHS)); } else { return MakeValue(FNumericUnit<double>(FUnitConversion::Convert(A.Value, UnitsLHS, UnitsRHS) + B.Value, UnitsRHS)); } } FFormatOrderedArguments Args; Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(B.Units))); Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(A.Units))); return MakeError(FText::Format(LOCTEXT("CannotAddErr", "Cannot add {0} to {1}"), Args)); })
394 Вызывает JumpTable.MapBinary<FMinus>([InDefaultUnit](const FNumericUnit<double>& A, const FNumericUnit<double>& B) -> FExpressionResult { // Have to ensure we're adding the correct units here EUnit UnitsLHS = A.Units, UnitsRHS = B.Units; if (UnitsLHS == EUnit::Unspecified && UnitsRHS != EUnit::Unspecified) { UnitsLHS = InDefaultUnit; } else if (UnitsLHS != EUnit::Unspecified && UnitsRHS == EUnit::Unspecified) { UnitsRHS = InDefaultUnit; } if (FUnitConversion::AreUnitsCompatible(UnitsLHS, UnitsRHS)) { if (UnitsLHS != EUnit::Unspecified) { return MakeValue(FNumericUnit<double>(A.Value - FUnitConversion::Convert(B.Value, UnitsRHS, UnitsLHS), UnitsLHS)); } else { return MakeValue(FNumericUnit<double>(FUnitConversion::Convert(A.Value, UnitsLHS, UnitsRHS) - B.Value, UnitsRHS)); } } FFormatOrderedArguments Args; Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(B.Units))); Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(A.Units))); return MakeError(FText::Format(LOCTEXT("CannotSubtractErr", "Cannot subtract {1} from {0}"), Args)); })
428 Вызывает JumpTable.MapBinary<FStar>([](const FNumericUnit<double>& A, const FNumericUnit<double>& B) -> FExpressionResult { if (A.Units != EUnit::Unspecified && B.Units != EUnit::Unspecified) { return MakeError(LOCTEXT("InvalidMultiplication", "Cannot multiply by numbers with units")); } return MakeValue(FNumericUnit<double>(B.Value*A.Value, A.Units == EUnit::Unspecified ? B.Units : A.Units)); })
437 Вызывает JumpTable.MapBinary<FForwardSlash>([](const FNumericUnit<double>& A, const FNumericUnit<double>& B) -> FExpressionResult { if (B.Units != EUnit::Unspecified) { return MakeError(LOCTEXT("InvalidDivision", "Cannot divide by numbers with units")); } else if (B.Value == 0) { return MakeError(LOCTEXT("DivideByZero", "DivideByZero")); } return MakeValue(FNumericUnit<double>(A.Value/B.Value, A.Units)); })
```

<a id="sym-1197309"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0102

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 343 · function

```
FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0102(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [&]
343 Возвращает ConsumeNumberWithUnits(Consumer)
```

<a id="sym-1197310"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0202

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 356 · function

```
FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0202(const FNumericUnit<double>& N)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — []
356 Возвращает FNumericUnit<double>(N.Value, N.Units)
```

<a id="sym-1197311"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0302

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 357 · function

```
FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0302(const FNumericUnit<double>& N)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — []
357 Возвращает FNumericUnit<double>(-N.Value, N.Units)
```

<a id="sym-1197312"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0402

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 360 · function

```
FExpressionResult FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0402(const FNumericUnit<double>& A, const FNumericUnit<double>& B)
```

Лямбда AST · строки 360–391

```
360 Захват лямбды — [InDefaultUnit]
364 Объявляет — EUnit UnitsLHS = A.Units, UnitsRHS = B.Units;
366 Если (UnitsLHS == EUnit::Unspecified && UnitsRHS != EUnit::Unspecified)
368   Записывает в UnitsLHS значение InDefaultUnit
370 Иначе
370   Если (UnitsLHS != EUnit::Unspecified && UnitsRHS == EUnit::Unspecified)
372     Записывает в UnitsRHS значение InDefaultUnit
375 Если (FUnitConversion::AreUnitsCompatible(UnitsLHS, UnitsRHS))
377   Если (UnitsLHS != EUnit::Unspecified)
379     Возвращает MakeValue(FNumericUnit<double>(A.Value + FUnitConversion::Convert(B.Value, UnitsRHS, UnitsLHS), UnitsLHS))
381   Иначе
383     Возвращает MakeValue(FNumericUnit<double>(FUnitConversion::Convert(A.Value, UnitsLHS, UnitsRHS) + B.Value, UnitsRHS))
387 Объявляет — FFormatOrderedArguments Args;
388 Вызывает Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(B.Units)))
389 Вызывает Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(A.Units)))
390 Возвращает MakeError(FText::Format(LOCTEXT("CannotAddErr", "Cannot add {0} to {1}"), Args))
```

<a id="sym-1197313"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0502

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 394 · function

```
FExpressionResult FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0502(const FNumericUnit<double>& A, const FNumericUnit<double>& B)
```

Лямбда AST · строки 394–425

```
394 Захват лямбды — [InDefaultUnit]
398 Объявляет — EUnit UnitsLHS = A.Units, UnitsRHS = B.Units;
400 Если (UnitsLHS == EUnit::Unspecified && UnitsRHS != EUnit::Unspecified)
402   Записывает в UnitsLHS значение InDefaultUnit
404 Иначе
404   Если (UnitsLHS != EUnit::Unspecified && UnitsRHS == EUnit::Unspecified)
406     Записывает в UnitsRHS значение InDefaultUnit
409 Если (FUnitConversion::AreUnitsCompatible(UnitsLHS, UnitsRHS))
411   Если (UnitsLHS != EUnit::Unspecified)
413     Возвращает MakeValue(FNumericUnit<double>(A.Value - FUnitConversion::Convert(B.Value, UnitsRHS, UnitsLHS), UnitsLHS))
415   Иначе
417     Возвращает MakeValue(FNumericUnit<double>(FUnitConversion::Convert(A.Value, UnitsLHS, UnitsRHS) - B.Value, UnitsRHS))
421 Объявляет — FFormatOrderedArguments Args;
422 Вызывает Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(B.Units)))
423 Вызывает Args.Add(FText::FromString(FUnitConversion::GetUnitDisplayString(A.Units)))
424 Возвращает MakeError(FText::Format(LOCTEXT("CannotSubtractErr", "Cannot subtract {1} from {0}"), Args))
```

<a id="sym-1197314"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0602

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 428 · function

```
FExpressionResult FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0602(const FNumericUnit<double>& A, const FNumericUnit<double>& B)
```

Лямбда AST · строки 428–434

```
428 Захват лямбды — []
429 Если (A.Units != EUnit::Unspecified && B.Units != EUnit::Unspecified)
431   Возвращает MakeError(LOCTEXT("InvalidMultiplication", "Cannot multiply by numbers with units"))
433 Возвращает MakeValue(FNumericUnit<double>(B.Value*A.Value, A.Units == EUnit::Unspecified ? B.Units : A.Units))
```

<a id="sym-1197315"></a>

## FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0702

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 437 · function

```
FExpressionResult FUnitExpressionParser::FUnitExpressionParser::__anon73d48cca0702(const FNumericUnit<double>& A, const FNumericUnit<double>& B)
```

Лямбда AST · строки 437–447

```
437 Захват лямбды — []
438 Если (B.Units != EUnit::Unspecified)
440   Возвращает MakeError(LOCTEXT("InvalidDivision", "Cannot divide by numbers with units"))
442 Иначе
442   Если (B.Value == 0)
444     Возвращает MakeError(LOCTEXT("DivideByZero", "DivideByZero"))
446 Возвращает MakeValue(FNumericUnit<double>(A.Value/B.Value, A.Units))
```

<a id="sym-1197316"></a>

## FUnitExpressionParser::ConsumeNumberWithUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 451 · function

```
TOptional<FExpressionError> FUnitExpressionParser::ConsumeNumberWithUnits(FExpressionTokenConsumer & Consumer)
```

AST · строки 451–495

```
453 Объявляет — auto& Stream = Consumer.GetStream();
455 Объявляет — double Value = 0.0;
456 Объявляет — TOptional<FStringToken> NumberToken = ExpressionParser::ParseLocalizedNumberWithAgnosticFallback(Stream, nullptr, &Value);
458 Если (NumberToken.IsSet())
461   Объявляет — const TOptional<FStringToken> WhiteSpaceToken = Stream.ParseWhitespace(&NumberToken.GetValue());
463   Объявляет — size_t LongestMatch = 0;
464   Объявляет — TOptional<EUnit> Unit;
465   Объявляет — FStringToken UnitToken;
466   Объявляет — const FStringToken StartingToken = NumberToken.GetValue();
468   Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(ParseCandidates); ++Index)
470     Объявляет — TOptional<FStringToken> CandidateUnitToken = Stream.ParseTokenIgnoreCase(ParseCandidates[Index].String, &NumberToken.GetValue());
471     Объявляет — const size_t MatchedCharCount = NumberToken.GetValue().GetTokenEndPos() - StartingToken.GetTokenEndPos();
472     Если (CandidateUnitToken.IsSet() && MatchedCharCount > LongestMatch)
474       Записывает в Unit значение ParseCandidates[Index].Unit
475       Записывает в UnitToken значение CandidateUnitToken.GetValue()
476       Записывает в LongestMatch значение MatchedCharCount
478     Иначе
480       Записывает в NumberToken значение StartingToken
484   Если (Unit.IsSet())
486     Вызывает Consumer.Add(UnitToken, FNumericUnit<double>(Value, Unit.GetValue()))
488   Иначе
490     Вызывает Consumer.Add(NumberToken.GetValue(), FNumericUnit<double>(Value))
494 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1197317"></a>

## FUnitExpressionParser::Evaluate

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 497 · function

```
TValueOrError<FNumericUnit<double>,FExpressionError> FUnitExpressionParser::Evaluate(const TCHAR * InExpression,const FNumericUnit<double> & InExistingValue) const
```

AST · строки 497–569

```
499 Объявляет — using namespace ExpressionParser;
501 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TokenDefinitions);
502 Если (!LexResult.IsValid())
504   Возвращает MakeError(LexResult.StealError())
508 Объявляет — TArray<FExpressionToken> Tokens = LexResult.StealValue();
509 Если (Tokens.Num())
511   Объявляет — FStringToken Context = Tokens[0].Context;
512   Объявляет — const FExpressionNode& FirstNode = Tokens[0].Node;
513   Объявляет — bool WasOpAssign = true;
515   Если (FirstNode.Cast<FPlusEquals>())
517     Вызывает Tokens.Insert(FExpressionToken(Context, FPlus()), 0)
519   Иначе
519     Если (FirstNode.Cast<FMinusEquals>())
521       Вызывает Tokens.Insert(FExpressionToken(Context, FMinus()), 0)
523     Иначе
523       Если (FirstNode.Cast<FStarEquals>())
525         Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), 0)
527       Иначе
527         Если (FirstNode.Cast<FForwardSlashEquals>())
529           Вызывает Tokens.Insert(FExpressionToken(Context, FForwardSlash()), 0)
531         Иначе
533           Записывает в WasOpAssign значение false
536   Если (WasOpAssign)
538     Вызывает Tokens.Insert(FExpressionToken(Context, InExistingValue), 0)
539     Вызывает Tokens.RemoveAt(2, EAllowShrinking::No)
543 Объявляет — TValueOrError<TArray<FCompiledToken>, FExpressionError> CompilationResult = ExpressionParser::Compile(MoveTemp(Tokens), Grammar);
544 Если (!CompilationResult.IsValid())
546   Возвращает MakeError(CompilationResult.StealError())
549 Объявляет — TOperatorEvaluationEnvironment<> Env(JumpTable, nullptr);
550 Объявляет — TValueOrError<FExpressionNode, FExpressionError> Result = ExpressionParser::Evaluate(CompilationResult.GetValue(), Env);
551 Если (!Result.IsValid())
553   Возвращает MakeError(Result.GetError())
556 Объявляет — auto& Node = Result.GetValue();
557 Если (const auto* Numeric = Node.Cast<double>())
559   Возвращает MakeValue(FNumericUnit<double>(*Numeric, EUnit::Unspecified))
561 Иначе
561   Если (const auto* NumericUnit = Node.Cast<FNumericUnit<double>>())
563     Возвращает MakeValue(*NumericUnit)
565   Иначе
567     Возвращает MakeError(LOCTEXT("UnrecognizedResult", "Unrecognized result returned from expression"))
```

<a id="sym-1197318"></a>

## FUnitSettings::FUnitSettings

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 577 · function

```
FUnitSettings::FUnitSettings()
```

AST · строки 577–598

```
578 Инициализирует — : bGlobalUnitDisplay(true)
580 Вызывает DisplayUnits[(uint8)EUnitType::Distance].Add(EUnit::Centimeters)
581 Вызывает DisplayUnits[(uint8)EUnitType::Angle].Add(EUnit::Degrees)
582 Вызывает DisplayUnits[(uint8)EUnitType::Speed].Add(EUnit::MetersPerSecond)
583 Вызывает DisplayUnits[(uint8)EUnitType::AngularSpeed].Add(EUnit::DegreesPerSecond)
584 Вызывает DisplayUnits[(uint8)EUnitType::Acceleration].Add(EUnit::CentimetersPerSecondSquared)
585 Вызывает DisplayUnits[(uint8)EUnitType::Temperature].Add(EUnit::Celsius)
586 Вызывает DisplayUnits[(uint8)EUnitType::Mass].Add(EUnit::Kilograms)
587 Вызывает DisplayUnits[(uint8)EUnitType::Density].Add(EUnit::GramsPerCubicCentimeter)
588 Вызывает DisplayUnits[(uint8)EUnitType::Force].Add(EUnit::Newtons)
589 Вызывает DisplayUnits[(uint8)EUnitType::Torque].Add(EUnit::NewtonMeters)
590 Вызывает DisplayUnits[(uint8)EUnitType::Impulse].Add(EUnit::NewtonSeconds)
591 Вызывает DisplayUnits[(uint8)EUnitType::PositionalImpulse].Add(EUnit::KilogramCentimeters)
592 Вызывает DisplayUnits[(uint8)EUnitType::Frequency].Add(EUnit::Hertz)
593 Вызывает DisplayUnits[(uint8)EUnitType::DataSize].Add(EUnit::Megabytes)
594 Вызывает DisplayUnits[(uint8)EUnitType::LuminousFlux].Add(EUnit::Lumens)
595 Вызывает DisplayUnits[(uint8)EUnitType::ExposureValue].Add(EUnit::ExposureValue)
596 Вызывает DisplayUnits[(uint8)EUnitType::Time].Add(EUnit::Seconds)
597 Вызывает DisplayUnits[(uint8)EUnitType::Stress].Add(EUnit::MegaPascals)
```

<a id="sym-1197319"></a>

## FUnitSettings::ShouldDisplayUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 600 · function

```
bool FUnitSettings::ShouldDisplayUnits() const
```

AST · строки 600–603

```
602 Возвращает bGlobalUnitDisplay
```

<a id="sym-1197320"></a>

## FUnitSettings::SetShouldDisplayUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 605 · function

```
void FUnitSettings::SetShouldDisplayUnits(bool bInGlobalUnitDisplay)
```

AST · строки 605–609

```
607 Записывает в bGlobalUnitDisplay значение bInGlobalUnitDisplay
608 Вызывает SettingChangedEvent.Broadcast()
```

<a id="sym-1197321"></a>

## FUnitSettings::GetDisplayUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 611 · function

```
const TArray<EUnit> & FUnitSettings::GetDisplayUnits(EUnitType InType) const
```

Границы Ctags · строки 611–614

```
613 Возвращает DisplayUnits[(uint8)InType]
```

<a id="sym-1197322"></a>

## FUnitSettings::SetDisplayUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 616 · function

```
void FUnitSettings::SetDisplayUnits(EUnitType InType,EUnit Unit)
```

AST · строки 616–628

```
618 Если (InType != EUnitType::NumberOf)
620   Вызывает DisplayUnits[(uint8)InType].Empty()
621   Если (FUnitConversion::IsUnitOfType(Unit, InType))
623     Вызывает DisplayUnits[(uint8)InType].Add(Unit)
626   Вызывает SettingChangedEvent.Broadcast()
```

<a id="sym-1197323"></a>

## FUnitSettings::SetDisplayUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 630 · function

```
void FUnitSettings::SetDisplayUnits(EUnitType InType,const TArray<EUnit> & Units)
```

AST · строки 630–645

```
632 Если (InType != EUnitType::NumberOf)
634   Вызывает DisplayUnits[(uint8)InType].Reset()
635   Перебор — for (EUnit Unit : Units)
637     Если (FUnitConversion::IsUnitOfType(Unit, InType))
639       Вызывает DisplayUnits[(uint8)InType].Add(Unit)
643   Вызывает SettingChangedEvent.Broadcast()
```

<a id="sym-1197324"></a>

## FUnitConversion::Settings

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 648 · function

```
FUnitSettings & FUnitConversion::Settings()
```

Границы Ctags · строки 648–652

```
650 Объявляет — static TUniquePtr<FUnitSettings> Settings(new FUnitSettings);
651 Возвращает *Settings
```

<a id="sym-1197325"></a>

## FUnitConversion::AreUnitsCompatible

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 655 · function

```
bool FUnitConversion::AreUnitsCompatible(EUnit From,EUnit To)
```

AST · строки 655–658

```
657 Возвращает From == EUnit::Unspecified || To == EUnit::Unspecified || GetUnitType(From) == GetUnitType(To)
```

<a id="sym-1197326"></a>

## FUnitConversion::IsUnitOfType

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 661 · function

```
bool FUnitConversion::IsUnitOfType(EUnit Unit,EUnitType Type)
```

AST · строки 661–664

```
663 Возвращает Unit != EUnit::Unspecified && GetUnitType(Unit) == Type
```

<a id="sym-1197327"></a>

## FUnitConversion::GetUnitType

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 667 · function

```
EUnitType FUnitConversion::GetUnitType(EUnit InUnit)
```

AST · строки 667–674

```
669 Если (ensure(InUnit != EUnit::Unspecified))
671   Возвращает UnitTypes[(uint8)InUnit]
673 Возвращает EUnitType::NumberOf
```

<a id="sym-1197328"></a>

## FUnitConversion::GetUnitDisplayString

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 677 · function

```
const TCHAR * FUnitConversion::GetUnitDisplayString(EUnit Unit)
```

AST · строки 677–687

```
679 Операция — static_assert(UE_ARRAY_COUNT(UnitTypes) == (uint8)EUnit::Unspecified, "Type array does not match size of unit enum");
680 Операция — static_assert(UE_ARRAY_COUNT(DisplayStrings) == (uint8)EUnit::Unspecified, "Display String array does not match size of unit enum");
682 Если (Unit != EUnit::Unspecified)
684   Возвращает DisplayStrings[(uint8)Unit]
686 Возвращает nullptr
```

<a id="sym-1197329"></a>

## FUnitConversion::UnitFromString

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 690 · function

```
TOptional<EUnit> FUnitConversion::UnitFromString(const TCHAR * UnitString)
```

AST · строки 690–706

```
692 Если (!UnitString || *UnitString == '\0')
694   Возвращает TOptional<EUnit>()
697 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(ParseCandidates); ++Index)
699   Если (FCString::Stricmp(UnitString, ParseCandidates[Index].String) == 0)
701     Возвращает ParseCandidates[Index].Unit
705 Возвращает TOptional<EUnit>()
```

<a id="sym-1197330"></a>

## FUnitConversion::GetSupportedUnits

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 708 · function

```
TConstArrayView<const TCHAR * > FUnitConversion::GetSupportedUnits()
```

AST · строки 708–711

```
710 Возвращает TConstArrayView<const TCHAR*>(SupportedUnitsStrings, UE_ARRAY_COUNT(SupportedUnitsStrings))
```

<a id="sym-1197331"></a>

## UnitConversion::DistanceUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 716 · function

```
double UnitConversion::DistanceUnificationFactor(EUnit From)
```

AST · строки 716–735

```
719 Объявляет — double Factor = 1;
720 Выбор ветви — switch (From)
722   Ветка EUnit::Micrometers
722     Возвращает 0.000001
723   Ветка EUnit::Millimeters
723     Возвращает 0.001
724   Ветка EUnit::Centimeters
724     Возвращает 0.01
725   Ветка EUnit::Kilometers
725     Возвращает 1000
727   Ветка EUnit::Lightyears
727     Возвращает 9.4605284e15
729   Ветка EUnit::Miles
729     Обновляет Factor операцией *= с 1760
730   Ветка EUnit::Yards
730     Обновляет Factor операцией *= с 3
731   Ветка EUnit::Feet
731     Обновляет Factor операцией *= с 12
732   Ветка EUnit::Inches
732     Обновляет Factor операцией /= с 39.3700787
733   Ветка default
733     Возвращает Factor
```

<a id="sym-1197332"></a>

## UnitConversion::AngleUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 737 · function

```
double UnitConversion::AngleUnificationFactor(EUnit From)
```

AST · строки 737–745

```
740 Выбор ветви — switch (From)
742   Ветка EUnit::Radians
742     Возвращает (180 / UE_PI)
743   Ветка default
743     Возвращает 1
```

<a id="sym-1197333"></a>

## UnitConversion::SpeedUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 747 · function

```
double UnitConversion::SpeedUnificationFactor(EUnit From)
```

AST · строки 747–757

```
750 Выбор ветви — switch (From)
752   Ветка EUnit::CentimetersPerSecond
752     Возвращает 0.036
753   Ветка EUnit::MetersPerSecond
753     Возвращает 3.6
754   Ветка EUnit::MilesPerHour
754     Возвращает DistanceUnificationFactor(EUnit::Miles) / 1000
755   Ветка default
755     Возвращает 1
```

<a id="sym-1197334"></a>

## UnitConversion::AngularSpeedUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 760 · function

```
double UnitConversion::AngularSpeedUnificationFactor(EUnit From)
```

AST · строки 760–768

```
763 Выбор ветви — switch (From)
765   Ветка EUnit::RadiansPerSecond
765     Возвращает (180.0 / UE_DOUBLE_PI)
766   Ветка default
766     Возвращает 1.0
```

<a id="sym-1197335"></a>

## UnitConversion::AccelerationUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 770 · function

```
double UnitConversion::AccelerationUnificationFactor(EUnit From)
```

AST · строки 770–778

```
773 Выбор ветви — switch (From)
775   Ветка EUnit::CentimetersPerSecondSquared
775     Возвращает 0.01f
776   Ветка default
776     Возвращает 1.0
```

<a id="sym-1197336"></a>

## UnitConversion::MassUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 780 · function

```
double UnitConversion::MassUnificationFactor(EUnit From)
```

AST · строки 780–796

```
782 Объявляет — double Factor = 1;
784 Выбор ветви — switch (From)
786   Ветка EUnit::Micrograms
786     Возвращает 0.000001
787   Ветка EUnit::Milligrams
787     Возвращает 0.001
788   Ветка EUnit::Kilograms
788     Возвращает 1000
789   Ветка EUnit::MetricTons
789     Возвращает 1000000
791   Ветка EUnit::Stones
791     Обновляет Factor операцией *= с 14
792   Ветка EUnit::Pounds
792     Обновляет Factor операцией *= с 16
793   Ветка EUnit::Ounces
793     Обновляет Factor операцией *= с 28.3495
794   Ветка default
794     Возвращает Factor
```

<a id="sym-1197337"></a>

## UnitConversion::DensityUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 798 · function

```
double UnitConversion::DensityUnificationFactor(EUnit From)
```

AST · строки 798–809

```
801 Выбор ветви — switch (From)
803   Ветка EUnit::GramsPerCubicCentimeter
803     Возвращает 1
804   Ветка EUnit::GramsPerCubicMeter
804     Возвращает 0.000001
805   Ветка EUnit::KilogramsPerCubicCentimeter
805     Возвращает 1000
806   Ветка EUnit::KilogramsPerCubicMeter
806     Возвращает 0.001
807   Ветка default
807     Возвращает 1
```

<a id="sym-1197338"></a>

## UnitConversion::ForceUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 811 · function

```
double UnitConversion::ForceUnificationFactor(EUnit From)
```

AST · строки 811–821

```
814 Выбор ветви — switch (From)
816   Ветка EUnit::PoundsForce
816     Возвращает 4.44822162
817   Ветка EUnit::KilogramsForce
817     Возвращает 9.80665
818   Ветка EUnit::KilogramCentimetersPerSecondSquared
818     Возвращает 0.01
819   Ветка default
819     Возвращает 1
```

<a id="sym-1197339"></a>

## UnitConversion::TorqueUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 823 · function

```
double UnitConversion::TorqueUnificationFactor(EUnit From)
```

AST · строки 823–831

```
826 Выбор ветви — switch (From)
828   Ветка EUnit::KilogramCentimetersSquaredPerSecondSquared
828     Возвращает 0.0001
829   Ветка default
829     Возвращает 1
```

<a id="sym-1197340"></a>

## UnitConversion::PositionalImpulseUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 833 · function

```
double UnitConversion::PositionalImpulseUnificationFactor(EUnit From)
```

AST · строки 833–841

```
836 Выбор ветви — switch (From)
838   Ветка EUnit::KilogramCentimeters
838     Возвращает 0.01
839   Ветка default
839     Возвращает 1
```

<a id="sym-1197341"></a>

## UnitConversion::FrequencyUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 843 · function

```
double UnitConversion::FrequencyUnificationFactor(EUnit From)
```

AST · строки 843–856

```
846 Выбор ветви — switch (From)
848   Ветка EUnit::Hertz
848     Возвращает 0.001
849   Ветка EUnit::Megahertz
849     Возвращает 1000
850   Ветка EUnit::Gigahertz
850     Возвращает 1000000
852   Ветка EUnit::RevolutionsPerMinute
852     Возвращает 0.001/60
854   Ветка default
854     Возвращает 1
```

<a id="sym-1197342"></a>

## UnitConversion::DataSizeUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 858 · function

```
double UnitConversion::DataSizeUnificationFactor(EUnit From)
```

AST · строки 858–870

```
861 Выбор ветви — switch (From)
863   Ветка EUnit::Bytes
863     Возвращает 1.0/(1024*1024)
864   Ветка EUnit::Kilobytes
864     Возвращает 1.0/1024
865   Ветка EUnit::Gigabytes
865     Возвращает 1024
866   Ветка EUnit::Terabytes
866     Возвращает 1024*1024
868   Ветка default
868     Возвращает 1
```

<a id="sym-1197343"></a>

## UnitConversion::TimeUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 872 · function

```
double UnitConversion::TimeUnificationFactor(EUnit From)
```

AST · строки 872–893

```
875 Объявляет — double Factor = 1;
876 Выбор ветви — switch (From)
878   Ветка EUnit::Months
878     Возвращает (365.242 * 24) / 12
880   Ветка EUnit::Years
880     Обновляет Factor операцией *= с 365.242
881   Ветка EUnit::Days
881     Обновляет Factor операцией *= с 24
882     Возвращает Factor
884   Ветка EUnit::Nanoseconds
884     Обновляет Factor операцией /= с 1000
885   Ветка EUnit::Microseconds
885     Обновляет Factor операцией /= с 1000
886   Ветка EUnit::Milliseconds
886     Обновляет Factor операцией /= с 1000
887   Ветка EUnit::Seconds
887     Обновляет Factor операцией /= с 60
888   Ветка EUnit::Minutes
888     Обновляет Factor операцией /= с 60
889     Возвращает Factor
891   Ветка default
891     Возвращает 1
```

<a id="sym-1197344"></a>

## UnitConversion::MultiplierUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 895 · function

```
double UnitConversion::MultiplierUnificationFactor(EUnit From)
```

AST · строки 895–903

```
897 Выбор ветви — switch (From)
899   Ветка EUnit::Percentage
899     Возвращает 0.01
900   Ветка EUnit::Multiplier
901   Ветка default
901     Возвращает 1.0
```

<a id="sym-1197345"></a>

## UnitConversion::StressUnificationFactor

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 905 · function

```
double UnitConversion::StressUnificationFactor(EUnit From)
```

AST · строки 905–916

```
908 Выбор ветви — switch (From)
910   Ветка EUnit::GigaPascals
910     Возвращает 1000000000.0
911   Ветка EUnit::MegaPascals
911     Возвращает 1000000.0
912   Ветка EUnit::KiloPascals
912     Возвращает 1000.0
913   Ветка EUnit::Pascals
914   Ветка default
914     Возвращает 1.0
```

<a id="sym-1197346"></a>

## UnitConversion::TryParseExpression

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 918 · function

```
TValueOrError<FNumericUnit<double>,FText> UnitConversion::TryParseExpression(const TCHAR * InExpression,EUnit From,const FNumericUnit<double> & InExistingValue)
```

AST · строки 918–937

```
920 Объявляет — const FUnitExpressionParser Parser(From);
921 Объявляет — auto Result = Parser.Evaluate(InExpression, InExistingValue);
922 Если (Result.IsValid())
924   Если (Result.GetValue().Units == EUnit::Unspecified)
926     Возвращает MakeValue(FNumericUnit<double>(Result.GetValue().Value, From))
928   Иначе
930     Возвращает MakeValue(Result.GetValue())
933 Иначе
935   Возвращает MakeError(Result.GetError().Text)
```

<a id="sym-1197347"></a>

## UnitConversion::GetQuantizationBounds

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 939 · function

```
TOptional<const TArray<FQuantizationInfo> * > UnitConversion::GetQuantizationBounds(EUnit Unit)
```

AST · строки 939–1050

```
941 Операция — struct FStaticBounds { TArray<FQuantizationInfo> MetricDistance; TArray<FQuantizationInfo> ImperialDistance; TArray<FQuantizationInfo> MetricMass; TArray<FQuantizationInfo> ImperialMass; TArray<FQuantizationInfo> MetricDensity; TArray<FQuantizationInfo> Frequency; TArray<FQuantizationInfo> DataSize; TArray<FQuantizationInfo> Time; TArray<FQuantizationInfo> Stress; FStaticBounds() { MetricDistance.Emplace(EUnit::Micrometers, 1000.0f); MetricDistance.Emplace(EUnit::Millimeters, 10.0f); MetricDistance.Emplace(EUnit::Centimeters, 100.0f); MetricDistance.Emplace(EUnit::Meters, 1000.0f); MetricDistance.Emplace(EUnit::Kilometers, 0.0f); ImperialDistance.Emplace(EUnit::Inches, 12.0f); ImperialDistance.Emplace(EUnit::Feet, 3.0f); ImperialDistance.Emplace(EUnit::Yards, 1760.0f); ImperialDistance.Emplace(EUnit::Miles, 0.0f); MetricMass.Emplace(EUnit::Micrograms, 1000.0f); MetricMass.Emplace(EUnit::Milligrams, 1000.0f); MetricMass.Emplace(EUnit::Grams, 1000.0f); MetricMass.Emplace(EUnit::Kilograms, 1000.0f); MetricMass.Emplace(EUnit::MetricTons, 0.0f); ImperialMass.Emplace(EUnit::Ounces, 16.0f); ImperialMass.Emplace(EUnit::Pounds, 14.0f); ImperialMass.Emplace(EUnit::Stones, 0.0f); MetricDensity.Emplace(EUnit::GramsPerCubicCentimeter, 0.000001f); MetricDensity.Emplace(EUnit::GramsPerCubicMeter, 1000.0f); MetricDensity.Emplace(EUnit::KilogramsPerCubicCentimeter, 0.000001f); MetricDensity.Emplace(EUnit::KilogramsPerCubicMeter, 0.0f); Frequency.Emplace(EUnit::Hertz, 1000.0f); Frequency.Emplace(EUnit::Kilohertz, 1000.0f); Frequency.Emplace(EUnit::Megahertz, 1000.0f); Frequency.Emplace(EUnit::Gigahertz, 0.0f); DataSize.Emplace(EUnit::Bytes, 1024.0f); DataSize.Emplace(EUnit::Kilobytes, 1024.0f); DataSize.Emplace(EUnit::Megabytes, 1024.0f); DataSize.Emplace(EUnit::Gigabytes, 1024.0f); DataSize.Emplace(EUnit::Terabytes, 0.0f); Time.Emplace(EUnit::Microseconds, 1000.0f); Time.Emplace(EUnit::Milliseconds, 1000.0f); Time.Emplace(EUnit::Seconds, 60.0f); Time.Emplace(EUnit::Minutes, 60.0f); Time.Emplace(EUnit::Hours, 24.0f); Time.Emplace(EUnit::Days, 365.242f / 12.0f); Time.Emplace(EUnit::Months, 12.0f); Time.Emplace(EUnit::Years, 0.0f); Stress.Emplace(EUnit::Pascals, 1000.0f); Stress.Emplace(EUnit::KiloPascals, 1000.0f); Stress.Emplace(EUnit::MegaPascals, 1000.0f); Stress.Emplace(EUnit::GigaPascals, 0.0f); } }
1013 Объявляет — static FStaticBounds Bounds;
1015 Выбор ветви — switch (Unit)
1017   Ветка EUnit::Micrometers
1017   Ветка EUnit::Millimeters
1017   Ветка EUnit::Centimeters
1017   Ветка EUnit::Meters
1017   Ветка EUnit::Kilometers
1018     Возвращает &Bounds.MetricDistance
1020   Ветка EUnit::Inches
1020   Ветка EUnit::Feet
1020   Ветка EUnit::Yards
1020   Ветка EUnit::Miles
1021     Возвращает &Bounds.ImperialDistance
1023   Ветка EUnit::Micrograms
1023   Ветка EUnit::Milligrams
1023   Ветка EUnit::Grams
1023   Ветка EUnit::Kilograms
1023   Ветка EUnit::MetricTons
1024     Возвращает &Bounds.MetricMass
1026   Ветка EUnit::Ounces
1026   Ветка EUnit::Pounds
1026   Ветка EUnit::Stones
1027     Возвращает &Bounds.ImperialMass
1029   Ветка EUnit::GramsPerCubicCentimeter
1030   Ветка EUnit::GramsPerCubicMeter
1031   Ветка EUnit::KilogramsPerCubicCentimeter
1032   Ветка EUnit::KilogramsPerCubicMeter
1033     Возвращает &Bounds.MetricDensity
1035   Ветка EUnit::Hertz
1035   Ветка EUnit::Kilohertz
1035   Ветка EUnit::Megahertz
1035   Ветка EUnit::Gigahertz
1035   Ветка EUnit::RevolutionsPerMinute
1036     Возвращает &Bounds.Frequency
1038   Ветка EUnit::Bytes
1038   Ветка EUnit::Kilobytes
1038   Ветка EUnit::Megabytes
1038   Ветка EUnit::Gigabytes
1038   Ветка EUnit::Terabytes
1039     Возвращает &Bounds.DataSize
1041   Ветка EUnit::Microseconds
1041   Ветка EUnit::Milliseconds
1041   Ветка EUnit::Seconds
1041   Ветка EUnit::Minutes
1041   Ветка EUnit::Hours
1041   Ветка EUnit::Days
1041   Ветка EUnit::Months
1041   Ветка EUnit::Years
1042     Возвращает &Bounds.Time
1044   Ветка EUnit::Pascals
1044   Ветка EUnit::KiloPascals
1044   Ветка EUnit::MegaPascals
1044   Ветка EUnit::GigaPascals
1045     Возвращает &Bounds.Stress
1047   Ветка default
1048     Возвращает TOptional<const TArray<FQuantizationInfo>*>()
```

<a id="sym-1197348"></a>

## UnitConversion::GetQuantizationBounds::FStaticBounds::FStaticBounds

Source/Runtime/Core/Private/Math/UnitConversion.cpp, строка 958 · function

```
UnitConversion::GetQuantizationBounds::FStaticBounds::FStaticBounds()
```

AST · строки 958–1010

```
960 Вызывает MetricDistance.Emplace(EUnit::Micrometers, 1000.0f)
961 Вызывает MetricDistance.Emplace(EUnit::Millimeters, 10.0f)
962 Вызывает MetricDistance.Emplace(EUnit::Centimeters, 100.0f)
963 Вызывает MetricDistance.Emplace(EUnit::Meters, 1000.0f)
964 Вызывает MetricDistance.Emplace(EUnit::Kilometers, 0.0f)
966 Вызывает ImperialDistance.Emplace(EUnit::Inches, 12.0f)
967 Вызывает ImperialDistance.Emplace(EUnit::Feet, 3.0f)
968 Вызывает ImperialDistance.Emplace(EUnit::Yards, 1760.0f)
969 Вызывает ImperialDistance.Emplace(EUnit::Miles, 0.0f)
971 Вызывает MetricMass.Emplace(EUnit::Micrograms, 1000.0f)
972 Вызывает MetricMass.Emplace(EUnit::Milligrams, 1000.0f)
973 Вызывает MetricMass.Emplace(EUnit::Grams, 1000.0f)
974 Вызывает MetricMass.Emplace(EUnit::Kilograms, 1000.0f)
975 Вызывает MetricMass.Emplace(EUnit::MetricTons, 0.0f)
977 Вызывает ImperialMass.Emplace(EUnit::Ounces, 16.0f)
978 Вызывает ImperialMass.Emplace(EUnit::Pounds, 14.0f)
979 Вызывает ImperialMass.Emplace(EUnit::Stones, 0.0f)
981 Вызывает MetricDensity.Emplace(EUnit::GramsPerCubicCentimeter, 0.000001f)
982 Вызывает MetricDensity.Emplace(EUnit::GramsPerCubicMeter, 1000.0f)
983 Вызывает MetricDensity.Emplace(EUnit::KilogramsPerCubicCentimeter, 0.000001f)
984 Вызывает MetricDensity.Emplace(EUnit::KilogramsPerCubicMeter, 0.0f)
986 Вызывает Frequency.Emplace(EUnit::Hertz, 1000.0f)
987 Вызывает Frequency.Emplace(EUnit::Kilohertz, 1000.0f)
988 Вызывает Frequency.Emplace(EUnit::Megahertz, 1000.0f)
989 Вызывает Frequency.Emplace(EUnit::Gigahertz, 0.0f)
991 Вызывает DataSize.Emplace(EUnit::Bytes, 1024.0f)
992 Вызывает DataSize.Emplace(EUnit::Kilobytes, 1024.0f)
993 Вызывает DataSize.Emplace(EUnit::Megabytes, 1024.0f)
994 Вызывает DataSize.Emplace(EUnit::Gigabytes, 1024.0f)
995 Вызывает DataSize.Emplace(EUnit::Terabytes, 0.0f)
997 Вызывает Time.Emplace(EUnit::Microseconds, 1000.0f)
998 Вызывает Time.Emplace(EUnit::Milliseconds, 1000.0f)
999 Вызывает Time.Emplace(EUnit::Seconds, 60.0f)
1000 Вызывает Time.Emplace(EUnit::Minutes, 60.0f)
1001 Вызывает Time.Emplace(EUnit::Hours, 24.0f)
1002 Вызывает Time.Emplace(EUnit::Days, 365.242f / 12.0f)
1003 Вызывает Time.Emplace(EUnit::Months, 12.0f)
1004 Вызывает Time.Emplace(EUnit::Years, 0.0f)
1006 Вызывает Stress.Emplace(EUnit::Pascals, 1000.0f)
1007 Вызывает Stress.Emplace(EUnit::KiloPascals, 1000.0f)
1008 Вызывает Stress.Emplace(EUnit::MegaPascals, 1000.0f)
1009 Вызывает Stress.Emplace(EUnit::GigaPascals, 0.0f)
```

<a id="sym-1197349"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogUnrealMath)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1197350"></a>

## FVector2f::Unit45Deg

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 58 · prototype

```
const FVector2f FVector2f::Unit45Deg(UE_INV_SQRT_2,UE_INV_SQRT_2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197351"></a>

## FVector2d::Unit45Deg

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 61 · prototype

```
const FVector2d FVector2d::Unit45Deg(UE_INV_SQRT_2,UE_INV_SQRT_2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197352"></a>

## UE::Math::TRotator::NetSerialize

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 76 · function

```
bool UE::Math::TRotator::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

Границы Ctags · строки 76–81

```
78 Вызывает SerializeCompressedShort( Ar )
79 Записывает в bOutSuccess значение true
80 Возвращает true
```

<a id="sym-1197353"></a>

## UE::Math::TRotator::SerializeCompressed

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 84 · function

```
void UE::Math::TRotator::SerializeCompressed(FArchive & Ar)
```

Границы Ctags · строки 84–139

```
86 Объявляет — const bool bArLoading = Ar.IsLoading();
88 Объявляет — uint8 BytePitch = 0;
89 Объявляет — uint8 ByteYaw = 0;
90 Объявляет — uint8 ByteRoll = 0;
93 Если ( !bArLoading )
95   Записывает в BytePitch значение TRotator<T>::CompressAxisToByte(Pitch)
96   Записывает в ByteYaw значение TRotator<T>::CompressAxisToByte(Yaw)
97   Записывает в ByteRoll значение TRotator<T>::CompressAxisToByte(Roll)
100 Объявляет — uint8 B = (BytePitch!=0);
101 Вызывает Ar.SerializeBits( &B, 1 )
102 Если ( B )
104   Операция — Ar << BytePitch
106 Иначе
108   Записывает в BytePitch значение 0
111 Записывает в B значение (ByteYaw!=0)
112 Вызывает Ar.SerializeBits( &B, 1 )
113 Если ( B )
115   Операция — Ar << ByteYaw
117 Иначе
119   Записывает в ByteYaw значение 0
122 Записывает в B значение (ByteRoll!=0)
123 Вызывает Ar.SerializeBits( &B, 1 )
124 Если ( B )
126   Операция — Ar << ByteRoll
128 Иначе
130   Записывает в ByteRoll значение 0
133 Если ( bArLoading )
135   Записывает в Pitch значение TRotator<T>::DecompressAxisFromByte(BytePitch)
136   Записывает в Yaw значение TRotator<T>::DecompressAxisFromByte(ByteYaw)
137   Записывает в Roll значение TRotator<T>::DecompressAxisFromByte(ByteRoll)
```

<a id="sym-1197354"></a>

## UE::Math::TRotator::SerializeCompressedShort

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 142 · function

```
void UE::Math::TRotator::SerializeCompressedShort(FArchive & Ar)
```

Границы Ctags · строки 142–197

```
144 Объявляет — const bool bArLoading = Ar.IsLoading();
146 Объявляет — uint16 ShortPitch = 0;
147 Объявляет — uint16 ShortYaw = 0;
148 Объявляет — uint16 ShortRoll = 0;
151 Если ( !bArLoading )
153   Записывает в ShortPitch значение TRotator<T>::CompressAxisToShort(Pitch)
154   Записывает в ShortYaw значение TRotator<T>::CompressAxisToShort(Yaw)
155   Записывает в ShortRoll значение TRotator<T>::CompressAxisToShort(Roll)
158 Объявляет — uint8 B = (ShortPitch!=0);
159 Вызывает Ar.SerializeBits( &B, 1 )
160 Если ( B )
162   Операция — Ar << ShortPitch
164 Иначе
166   Записывает в ShortPitch значение 0
169 Записывает в B значение (ShortYaw!=0)
170 Вызывает Ar.SerializeBits( &B, 1 )
171 Если ( B )
173   Операция — Ar << ShortYaw
175 Иначе
177   Записывает в ShortYaw значение 0
180 Записывает в B значение (ShortRoll!=0)
181 Вызывает Ar.SerializeBits( &B, 1 )
182 Если ( B )
184   Операция — Ar << ShortRoll
186 Иначе
188   Записывает в ShortRoll значение 0
191 Если ( bArLoading )
193   Записывает в Pitch значение TRotator<T>::DecompressAxisFromShort(ShortPitch)
194   Записывает в Yaw значение TRotator<T>::DecompressAxisFromShort(ShortYaw)
195   Записывает в Roll значение TRotator<T>::DecompressAxisFromShort(ShortRoll)
```

<a id="sym-1197355"></a>

## UE::Math::TVector::ToOrientationRotator

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 200 · function

```
UE::Math::TRotator<T> UE::Math::TVector::ToOrientationRotator() const
```

Границы Ctags · строки 200–222

```
202 Объявляет — UE::Math::TRotator<T> R;
205 Записывает в R.Yaw значение FMath::RadiansToDegrees(FMath::Atan2(Y, X))
208 Записывает в R.Pitch значение FMath::RadiansToDegrees(FMath::Atan2(Z, FMath::Sqrt(X*X + Y*Y)))
211 Записывает в R.Roll значение 0
213 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC || (DO_CHECK && !UE_BUILD_SHIPPING)
214   Если (R.ContainsNaN())
216     Вызывает logOrEnsureNanError(TEXT("TVector::Rotation(): Rotator result %s contains NaN! Input FVector = %s"), *R.ToString(), *this->ToString())
217     Записывает в R значение UE::Math::TRotator<T>::ZeroRotator
221 Возвращает R
```

<a id="sym-1197356"></a>

## UE::Math::TVector::SlerpVectorToDirection

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 225 · function

```
UE::Math::TVector<T> UE::Math::TVector::SlerpVectorToDirection(const UE::Math::TVector<T> & V,const UE::Math::TVector<T> & Direction,T Alpha)
```

Границы Ctags · строки 225–239

```
227 Операция — using TVector = UE::Math::TVector<T>;
228 Операция — using TQuat = UE::Math::TQuat<T>;
231 Объявляет — const TQuat RotationQuat = TQuat::FindBetweenVectors(V, Direction);
232 Объявляет — const TVector Axis = RotationQuat.GetRotationAxis();
233 Объявляет — const T AngleRads = RotationQuat.GetAngle();
236 Объявляет — const TQuat DeltaQuat(Axis, AngleRads * Alpha);
237 Объявляет — TVector Result = DeltaQuat.RotateVector(V);
238 Возвращает Result
```

<a id="sym-1197357"></a>

## UE::Math::TVector::SlerpNormals

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 242 · function

```
UE::Math::TVector<T> UE::Math::TVector::SlerpNormals(const UE::Math::TVector<T> & NormalA,const UE::Math::TVector<T> & NormalB,T Alpha)
```

Границы Ctags · строки 242–256

```
244 Операция — using TVector = UE::Math::TVector<T>;
245 Операция — using TQuat = UE::Math::TQuat<T>;
248 Объявляет — const TQuat RotationQuat = TQuat::FindBetweenNormals(NormalA, NormalB);
249 Объявляет — const TVector Axis = RotationQuat.GetRotationAxis();
250 Объявляет — const T AngleRads = RotationQuat.GetAngle();
253 Объявляет — const TQuat DeltaQuat(Axis, AngleRads * Alpha);
254 Объявляет — TVector Result = DeltaQuat.RotateVector(NormalA);
255 Возвращает Result
```

<a id="sym-1197358"></a>

## UE::Math::TVector4::ToOrientationRotator

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 259 · function

```
UE::Math::TRotator<T> UE::Math::TVector4::ToOrientationRotator() const
```

Границы Ctags · строки 259–281

```
261 Объявляет — UE::Math::TRotator<T> R;
264 Записывает в R.Yaw значение FMath::RadiansToDegrees(FMath::Atan2(Y, X))
267 Записывает в R.Pitch значение FMath::RadiansToDegrees(FMath::Atan2(Z, FMath::Sqrt(X*X + Y*Y)))
270 Записывает в R.Roll значение 0
272 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC || (DO_CHECK && !UE_BUILD_SHIPPING)
273   Если (R.ContainsNaN())
275     Вызывает logOrEnsureNanError(TEXT("TVector4::Rotation(): Rotator result %s contains NaN! Input FVector4 = %s"), *R.ToString(), *this->ToString())
276     Записывает в R значение UE::Math::TRotator<T>::ZeroRotator
280 Возвращает R
```

<a id="sym-1197359"></a>

## UE::Math::TVector::ToOrientationQuat

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 285 · function

```
UE::Math::TQuat<T> UE::Math::TVector::ToOrientationQuat() const
```

Границы Ctags · строки 285–305

```
289 Объявляет — const T YawRad = FMath::Atan2(Y, X);
290 Объявляет — const T PitchRad = FMath::Atan2(Z, FMath::Sqrt(X*X + Y*Y));
292 Объявляет — const T DIVIDE_BY_2 = 0.5;
293 Объявляет — T SP, SY;
294 Объявляет — T CP, CY;
296 Вызывает FMath::SinCos(&SP, &CP, PitchRad * DIVIDE_BY_2)
297 Вызывает FMath::SinCos(&SY, &CY, YawRad * DIVIDE_BY_2)
299 Объявляет — UE::Math::TQuat<T> RotationQuat;
300 Записывает в RotationQuat.X значение SP*SY
301 Записывает в RotationQuat.Y значение -SP*CY
302 Записывает в RotationQuat.Z значение CP*SY
303 Записывает в RotationQuat.W значение CP*CY
304 Возвращает RotationQuat
```

<a id="sym-1197360"></a>

## UE::Math::TVector4::ToOrientationQuat

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 308 · function

```
UE::Math::TQuat<T> UE::Math::TVector4::ToOrientationQuat() const
```

Границы Ctags · строки 308–328

```
312 Объявляет — const T YawRad = FMath::Atan2(Y, X);
313 Объявляет — const T PitchRad = FMath::Atan2(Z, FMath::Sqrt(X * X + Y * Y));
315 Объявляет — const T DIVIDE_BY_2 = 0.5;
316 Объявляет — T SP, SY;
317 Объявляет — T CP, CY;
319 Вызывает FMath::SinCos(&SP, &CP, PitchRad * DIVIDE_BY_2)
320 Вызывает FMath::SinCos(&SY, &CY, YawRad * DIVIDE_BY_2)
322 Объявляет — UE::Math::TQuat<T> RotationQuat;
323 Записывает в RotationQuat.X значение SP * SY
324 Записывает в RotationQuat.Y значение -SP * CY
325 Записывает в RotationQuat.Z значение CP * SY
326 Записывает в RotationQuat.W значение CP * CY
327 Возвращает RotationQuat
```

<a id="sym-1197361"></a>

## FMath::ClosestPointOnLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 331 · function

```
UE::Math::TVector<T> FMath::ClosestPointOnLine(const UE::Math::TVector<T> & LineStart,const UE::Math::TVector<T> & LineEnd,const UE::Math::TVector<T> & Point)
```

AST · строки 331–344

```
335 Объявляет — const T A = (LineStart - Point) | (LineEnd - LineStart);
336 Объявляет — const T B = (LineEnd - LineStart).SizeSquared();
338 Объявляет — const T Time = FMath::Clamp<T>(-A/B, 0.f, 1.f);
341 Объявляет — UE::Math::TVector<T> ClosestPoint = LineStart + (Time * (LineEnd - LineStart));
343 Возвращает ClosestPoint
```

<a id="sym-1197362"></a>

## FMath::ClosestPointOnInfiniteLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 346 · function

```
FVector FMath::ClosestPointOnInfiniteLine(const FVector & LineStart,const FVector & LineEnd,const FVector & Point)
```

AST · строки 346–359

```
348 Объявляет — const FVector::FReal A = (LineStart - Point) | (LineEnd - LineStart);
349 Объявляет — const FVector::FReal B = (LineEnd - LineStart).SizeSquared();
350 Если (B < UE_SMALL_NUMBER)
352   Возвращает LineStart
354 Объявляет — const FVector::FReal T = -A/B;
357 Объявляет — const FVector ClosestPoint = LineStart + (T * (LineEnd - LineStart));
358 Возвращает ClosestPoint
```

<a id="sym-1197363"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 363 · function

```
UE::Math::TRotator::TRotator(const UE::Math::TQuat<T> & Quat)
```

Границы Ctags · строки 363–367

```
365 Записывает в *this значение Quat.Rotator()
366 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1197364"></a>

## UE::Math::TRotator::Vector

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 371 · function

```
UE::Math::TVector<T> UE::Math::TRotator::Vector() const
```

Границы Ctags · строки 371–402

```
374 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC || (DO_CHECK && !UE_BUILD_SHIPPING)
375   Если (FMath::Abs(Pitch) > UE_FLOAT_NON_FRACTIONAL || FMath::Abs(Yaw ) > UE_FLOAT_NON_FRACTIONAL || FMath::Abs(Roll ) > UE_FLOAT_NON_FRACTIONAL)
379     Вызывает logOrEnsureNanError(TEXT("FRotator::Vector() provided with unreasonably large input values (%s), possible use of uninitialized variable?"), *ToString())
384 Объявляет — const T PitchNoWinding = FMath::Fmod(Pitch, (T)360.0);
385 Объявляет — const T YawNoWinding = FMath::Fmod(Yaw, (T)360.0);
387 Объявляет — T CP, SP, CY, SY;
388 Вызывает FMath::SinCos( &SP, &CP, FMath::DegreesToRadians(PitchNoWinding) )
389 Вызывает FMath::SinCos( &SY, &CY, FMath::DegreesToRadians(YawNoWinding) )
390 Объявляет — UE::Math::TVector<T> V = UE::Math::TVector<T>( CP*CY, CP*SY, SP );
393 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC || (DO_CHECK && !UE_BUILD_SHIPPING)
394   Если (V.ContainsNaN())
396     Вызывает logOrEnsureNanError(TEXT("FRotator::Vector() resulted in NaN/Inf with input: %s output: %s"), *ToString(), *V.ToString())
397     Записывает в V значение UE::Math::TVector<T>::ForwardVector
401 Возвращает V
```

<a id="sym-1197365"></a>

## UE::Math::TRotator::GetInverse

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 406 · function

```
UE::Math::TRotator<T> UE::Math::TRotator::GetInverse() const
```

Границы Ctags · строки 406–409

```
408 Возвращает Quaternion().Inverse().Rotator()
```

<a id="sym-1197366"></a>

## FRotator3f::Quaternion

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 413 · function

```
FQuat4f FRotator3f::Quaternion() const
```

AST · строки 413–479

```
415 Вызывает DiagnosticCheckNaN()
417 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
418   Объявляет — const VectorRegister4Float Angles = MakeVectorRegisterFloat(Pitch, Yaw, Roll, 0.0f);
419   Объявляет — const VectorRegister4Float AnglesNoWinding = VectorMod360(Angles);
420   Объявляет — const VectorRegister4Float HalfAngles = VectorMultiply(AnglesNoWinding, GlobalVectorConstants::DEG_TO_RAD_HALF);
422   Объявляет — VectorRegister4Float SinAngles, CosAngles;
423   Вызывает VectorSinCos(&SinAngles, &CosAngles, &HalfAngles)
427   Объявляет — const VectorRegister4Float SR = VectorReplicate(SinAngles, 2);
428   Объявляет — const VectorRegister4Float CR = VectorReplicate(CosAngles, 2);
430   Объявляет — const VectorRegister4Float SY_SY_CY_CY_Temp = VectorShuffle(SinAngles, CosAngles, 1, 1, 1, 1);
432   Объявляет — const VectorRegister4Float SP_SP_CP_CP = VectorShuffle(SinAngles, CosAngles, 0, 0, 0, 0);
433   Объявляет — const VectorRegister4Float SY_CY_SY_CY = VectorShuffle(SY_SY_CY_CY_Temp, SY_SY_CY_CY_Temp, 0, 2, 0, 2);
435   Объявляет — const VectorRegister4Float CP_CP_SP_SP = VectorShuffle(CosAngles, SinAngles, 0, 0, 0, 0);
436   Объявляет — const VectorRegister4Float CY_SY_CY_SY = VectorShuffle(SY_SY_CY_CY_Temp, SY_SY_CY_CY_Temp, 2, 0, 2, 0);
438   Объявляет — const uint32 Neg = uint32(1 << 31);
439   Объявляет — const uint32 Pos = uint32(0);
440   Объявляет — const VectorRegister4Float SignBitsLeft = MakeVectorRegister(Pos, Neg, Pos, Pos);
441   Объявляет — const VectorRegister4Float SignBitsRight = MakeVectorRegister(Neg, Neg, Neg, Pos);
442   Объявляет — const VectorRegister4Float LeftTerm = VectorBitwiseXor(SignBitsLeft , VectorMultiply(CR, VectorMultiply(SP_SP_CP_CP, SY_CY_SY_CY)));
443   Объявляет — const VectorRegister4Float RightTerm = VectorBitwiseXor(SignBitsRight, VectorMultiply(SR, VectorMultiply(CP_CP_SP_SP, CY_SY_CY_SY)));
445   Объявляет — const VectorRegister4Float Result = VectorAdd(LeftTerm, RightTerm);
446   Объявляет — FQuat4f RotationQuat = FQuat4f::MakeFromVectorRegister(Result);
447   Ветка препроцессора — #else
448     Объявляет — const float DEG_TO_RAD = UE_PI/(180.f);
449     Объявляет — const float RADS_DIVIDED_BY_2 = DEG_TO_RAD/2.f;
450     Объявляет — float SP, SY, SR;
451     Объявляет — float CP, CY, CR;
453     Объявляет — const float PitchNoWinding = FMath::Fmod(Pitch, 360.0f);
454     Объявляет — const float YawNoWinding = FMath::Fmod(Yaw, 360.0f);
455     Объявляет — const float RollNoWinding = FMath::Fmod(Roll, 360.0f);
457     Вызывает FMath::SinCos(&SP, &CP, PitchNoWinding * RADS_DIVIDED_BY_2)
458     Вызывает FMath::SinCos(&SY, &CY, YawNoWinding * RADS_DIVIDED_BY_2)
459     Вызывает FMath::SinCos(&SR, &CR, RollNoWinding * RADS_DIVIDED_BY_2)
461     Объявляет — FQuat4f RotationQuat;
462     Записывает в RotationQuat.X значение CR*SP*SY - SR*CP*CY
463     Записывает в RotationQuat.Y значение -CR*SP*CY - SR*CP*SY
464     Записывает в RotationQuat.Z значение CR*CP*SY - SR*SP*CY
465     Записывает в RotationQuat.W значение CR*CP*CY + SR*SP*SY
468 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC || DO_CHECK
470   Если (RotationQuat.ContainsNaN())
472     Вызывает logOrEnsureNanError(TEXT("Invalid input %s to FRotator::Quaternion - generated NaN output: %s"), *ToString(), *RotationQuat.ToString())
473     Записывает в RotationQuat значение FQuat4f::Identity
474     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
478 Возвращает RotationQuat
```

<a id="sym-1197367"></a>

## FRotator3d::Quaternion

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 483 · function

```
FQuat4d FRotator3d::Quaternion() const
```

AST · строки 483–549

```
485 Вызывает DiagnosticCheckNaN()
487 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
488   Объявляет — const VectorRegister4Double Angles = MakeVectorRegisterDouble(Pitch, Yaw, Roll, 0.0);
489   Объявляет — const VectorRegister4Double AnglesNoWinding = VectorMod360(Angles);
490   Объявляет — const VectorRegister4Double HalfAngles = VectorMultiply(AnglesNoWinding, GlobalVectorConstants::DOUBLE_DEG_TO_RAD_HALF);
492   Объявляет — VectorRegister4Double SinAngles, CosAngles;
493   Вызывает VectorSinCos(&SinAngles, &CosAngles, &HalfAngles)
497   Объявляет — const VectorRegister4Double SR = VectorReplicate(SinAngles, 2);
498   Объявляет — const VectorRegister4Double CR = VectorReplicate(CosAngles, 2);
500   Объявляет — const VectorRegister4Double SY_SY_CY_CY_Temp = VectorShuffle(SinAngles, CosAngles, 1, 1, 1, 1);
502   Объявляет — const VectorRegister4Double SP_SP_CP_CP = VectorShuffle(SinAngles, CosAngles, 0, 0, 0, 0);
503   Объявляет — const VectorRegister4Double SY_CY_SY_CY = VectorShuffle(SY_SY_CY_CY_Temp, SY_SY_CY_CY_Temp, 0, 2, 0, 2);
505   Объявляет — const VectorRegister4Double CP_CP_SP_SP = VectorShuffle(CosAngles, SinAngles, 0, 0, 0, 0);
506   Объявляет — const VectorRegister4Double CY_SY_CY_SY = VectorShuffle(SY_SY_CY_CY_Temp, SY_SY_CY_CY_Temp, 2, 0, 2, 0);
508   Объявляет — const uint64 Neg = uint64(1) << 63;
509   Объявляет — const uint64 Pos = uint64(0);
510   Объявляет — const VectorRegister4Double SignBitsLeft = MakeVectorRegisterDoubleMask(Pos, Neg, Pos, Pos);
511   Объявляет — const VectorRegister4Double SignBitsRight = MakeVectorRegisterDoubleMask(Neg, Neg, Neg, Pos);
512   Объявляет — const VectorRegister4Double LeftTerm = VectorBitwiseXor(SignBitsLeft, VectorMultiply(CR, VectorMultiply(SP_SP_CP_CP, SY_CY_SY_CY)));
513   Объявляет — const VectorRegister4Double RightTerm = VectorBitwiseXor(SignBitsRight, VectorMultiply(SR, VectorMultiply(CP_CP_SP_SP, CY_SY_CY_SY)));
515   Объявляет — const VectorRegister4Double Result = VectorAdd(LeftTerm, RightTerm);
516   Объявляет — FQuat4d RotationQuat = FQuat4d::MakeFromVectorRegister(Result);
517   Ветка препроцессора — #else
518     Объявляет — const double DEG_TO_RAD = UE_DOUBLE_PI / (180.0);
519     Объявляет — const double RADS_DIVIDED_BY_2 = DEG_TO_RAD / 2.0;
520     Объявляет — double SP, SY, SR;
521     Объявляет — double CP, CY, CR;
523     Объявляет — const double PitchNoWinding = FMath::Fmod(Pitch, 360.0);
524     Объявляет — const double YawNoWinding = FMath::Fmod(Yaw, 360.0);
525     Объявляет — const double RollNoWinding = FMath::Fmod(Roll, 360.0);
527     Вызывает FMath::SinCos(&SP, &CP, PitchNoWinding * RADS_DIVIDED_BY_2)
528     Вызывает FMath::SinCos(&SY, &CY, YawNoWinding * RADS_DIVIDED_BY_2)
529     Вызывает FMath::SinCos(&SR, &CR, RollNoWinding * RADS_DIVIDED_BY_2)
531     Объявляет — FQuat4d RotationQuat;
532     Записывает в RotationQuat.X значение CR * SP * SY - SR * CP * CY
533     Записывает в RotationQuat.Y значение -CR * SP * CY - SR * CP * SY
534     Записывает в RotationQuat.Z значение CR * CP * SY - SR * SP * CY
535     Записывает в RotationQuat.W значение CR * CP * CY + SR * SP * SY
538 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC || DO_CHECK
540   Если (RotationQuat.ContainsNaN())
542     Вызывает logOrEnsureNanError(TEXT("Invalid input %s to FRotator::Quaternion - generated NaN output: %s"), *ToString(), *RotationQuat.ToString())
543     Записывает в RotationQuat значение FQuat4d::Identity
544     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
548 Возвращает RotationQuat
```

<a id="sym-1197368"></a>

## UE::Math::TRotator::Euler

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 553 · function

```
UE::Math::TVector<T> UE::Math::TRotator::Euler() const
```

Границы Ctags · строки 553–556

```
555 Возвращает UE::Math::TVector<T>( Roll, Pitch, Yaw )
```

<a id="sym-1197369"></a>

## UE::Math::TRotator::MakeFromEuler

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 559 · function

```
UE::Math::TRotator<T> UE::Math::TRotator::MakeFromEuler(const UE::Math::TVector<T> & Euler)
```

Границы Ctags · строки 559–562

```
561 Возвращает UE::Math::TRotator<T>(Euler.Y, Euler.Z, Euler.X)
```

<a id="sym-1197370"></a>

## UE::Math::TRotator::UnrotateVector

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 565 · function

```
UE::Math::TVector<T> UE::Math::TRotator::UnrotateVector(const UE::Math::TVector<T> & V) const
```

Границы Ctags · строки 565–568

```
567 Возвращает UE::Math::TRotationMatrix<T>(*this).GetTransposed().TransformVector( V )
```

<a id="sym-1197371"></a>

## UE::Math::TRotator::RotateVector

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 571 · function

```
UE::Math::TVector<T> UE::Math::TRotator::RotateVector(const UE::Math::TVector<T> & V) const
```

Границы Ctags · строки 571–574

```
573 Возвращает UE::Math::TRotationMatrix<T>(*this).TransformVector( V )
```

<a id="sym-1197372"></a>

## UE::Math::TRotator::GetWindingAndRemainder

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 577 · function

```
void UE::Math::TRotator::GetWindingAndRemainder(UE::Math::TRotator<T> & Winding,UE::Math::TRotator<T> & Remainder) const
```

Границы Ctags · строки 577–593

```
580 Записывает в Remainder.Yaw значение NormalizeAxis(Yaw)
582 Записывает в Winding.Yaw значение Yaw - Remainder.Yaw
585 Записывает в Remainder.Pitch значение NormalizeAxis(Pitch)
587 Записывает в Winding.Pitch значение Pitch - Remainder.Pitch
590 Записывает в Remainder.Roll значение NormalizeAxis(Roll)
592 Записывает в Winding.Roll значение Roll - Remainder.Roll
```

<a id="sym-1197373"></a>

## UE::Math::TMatrix::Rotator

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 597 · function

```
UE::Math::TRotator<T> UE::Math::TMatrix::Rotator() const
```

Границы Ctags · строки 597–617

```
599 Операция — using TRotator = UE::Math::TRotator<T>;
600 Операция — using TVector = UE::Math::TVector<T>;
601 Объявляет — const TVector XAxis = GetScaledAxis( EAxis::X );
602 Объявляет — const TVector YAxis = GetScaledAxis( EAxis::Y );
603 Объявляет — const TVector ZAxis = GetScaledAxis( EAxis::Z );
604 Объявляет — const T RadToDeg = T(180.0 / UE_DOUBLE_PI);
606 Объявляет — TRotator Rotator = TRotator( FMath::Atan2( XAxis.Z, FMath::Sqrt(FMath::Square(XAxis.X)+FMath::Square(XAxis.Y)) ) * RadToDeg, FMath::Atan2( XAxis.Y, XAxis.X ) * RadToDeg, 0 );
612 Объявляет — const TVector SYAxis = (TVector)UE::Math::TRotationMatrix<T>( Rotator ).GetScaledAxis( EAxis::Y );
613 Записывает в Rotator.Roll значение FMath::Atan2( ZAxis | SYAxis, YAxis | SYAxis ) * RadToDeg
615 Вызывает Rotator.DiagnosticCheckNaN()
616 Возвращает Rotator
```

<a id="sym-1197374"></a>

## FMatrix44f::ToQuat

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 620 · function

```
FQuat4f FMatrix44f::ToQuat() const
```

Возвращает результат FQuat4f с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает FQuat4f(*this)
```

<a id="sym-1197375"></a>

## FMatrix44d::ToQuat

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 626 · function

```
FQuat4d FMatrix44d::ToQuat() const
```

Возвращает результат FQuat4d с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает FQuat4d(*this)
```

<a id="sym-1197376"></a>

## UE::Math::FQuat4f::Rotator

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 640 · function

```
FRotator3f UE::Math::FQuat4f::Rotator() const
```

AST · строки 640–688

```
642 Вызывает DiagnosticCheckNaN()
643 Объявляет — const float SingularityTest = Z * X - W * Y;
644 Объявляет — const float YawY = 2.f * (W * Z + X * Y);
645 Объявляет — const float YawX = (1.f - 2.f * (FMath::Square(Y) + FMath::Square(Z)));
654 Объявляет — const float SINGULARITY_THRESHOLD = 0.4999995f;
655 Объявляет — const float RAD_TO_DEG = (180.f / UE_PI);
656 Объявляет — float Pitch, Yaw, Roll;
658 Если (SingularityTest < -SINGULARITY_THRESHOLD)
660   Записывает в Pitch значение -90.f
661   Записывает в Yaw значение FRotator3f::NormalizeAxis(-2.0f * FMath::Atan2(X, W) * RAD_TO_DEG)
662   Записывает в Roll значение 0.f
664 Иначе
664   Если (SingularityTest > SINGULARITY_THRESHOLD)
666     Записывает в Pitch значение 90.f
667     Записывает в Yaw значение FRotator3f::NormalizeAxis(2.0f * FMath::Atan2(X, W) * RAD_TO_DEG)
668     Записывает в Roll значение 0.f
670   Иначе
672     Записывает в Pitch значение (FMath::FastAsin(2.f * SingularityTest) * RAD_TO_DEG)
673     Записывает в Yaw значение (FMath::Atan2(YawY, YawX) * RAD_TO_DEG)
674     Записывает в Roll значение (FMath::Atan2(-2.f * (W*X + Y*Z), (1.f - 2.f * (FMath::Square(X) + FMath::Square(Y)))) * RAD_TO_DEG)
677 Объявляет — FRotator3f RotatorFromQuat = FRotator3f(Pitch, Yaw, Roll);
679 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
680   Если (RotatorFromQuat.ContainsNaN())
682     Вызывает logOrEnsureNanError(TEXT("TQuat<T>::Rotator(): Rotator result %s contains NaN! Quat = %s, YawY = %.9f, YawX = %.9f"), *RotatorFromQuat.ToString(), *this->ToString(), YawY, YawX)
683     Записывает в RotatorFromQuat значение FRotator3f::ZeroRotator
687 Возвращает RotatorFromQuat
```

<a id="sym-1197377"></a>

## UE::Math::FQuat4d::Rotator

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 691 · function

```
FRotator3d UE::Math::FQuat4d::Rotator() const
```

AST · строки 691–732

```
693 Вызывает DiagnosticCheckNaN()
694 Объявляет — const double SingularityTest = Z * X - W * Y;
695 Объявляет — const double YawY = 2.0 * (W * Z + X * Y);
696 Объявляет — const double YawX = (1.0 - 2.0 * (FMath::Square(Y) + FMath::Square(Z)));
698 Объявляет — const double SINGULARITY_THRESHOLD = 0.4999995;
699 Объявляет — const double RAD_TO_DEG = (180.0 / UE_DOUBLE_PI);
700 Объявляет — double Pitch, Yaw, Roll;
702 Если (SingularityTest < -SINGULARITY_THRESHOLD)
704   Записывает в Pitch значение -90.0
705   Записывает в Yaw значение FRotator3d::NormalizeAxis(-2.0 * FMath::Atan2(X, W) * RAD_TO_DEG)
706   Записывает в Roll значение 0.0
708 Иначе
708   Если (SingularityTest > SINGULARITY_THRESHOLD)
710     Записывает в Pitch значение 90.0
711     Записывает в Yaw значение FRotator3d::NormalizeAxis(2.0 * FMath::Atan2(X, W) * RAD_TO_DEG)
712     Записывает в Roll значение 0.0
714   Иначе
716     Записывает в Pitch значение (FMath::Asin(2.0 * SingularityTest) * RAD_TO_DEG)
717     Записывает в Yaw значение (FMath::Atan2(YawY, YawX) * RAD_TO_DEG)
718     Записывает в Roll значение (FMath::Atan2(-2.0 * (W * X + Y * Z), (1.0 - 2.0 * (FMath::Square(X) + FMath::Square(Y)))) * RAD_TO_DEG)
721 Объявляет — FRotator3d RotatorFromQuat = FRotator3d(Pitch, Yaw, Roll);
723 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
724   Если (RotatorFromQuat.ContainsNaN())
726     Вызывает logOrEnsureNanError(TEXT("TQuat<T>::Rotator(): Rotator result %s contains NaN! Quat = %s, YawY = %.9f, YawX = %.9f"), *RotatorFromQuat.ToString(), *this->ToString(), YawY, YawX)
727     Записывает в RotatorFromQuat значение FRotator3d::ZeroRotator
731 Возвращает RotatorFromQuat
```

<a id="sym-1197378"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 735 · function

```
TMatrix<T> UE::Math::TQuat::operator *(const TMatrix<T> & M) const
```

AST · строки 735–765

```
737 Объявляет — TMatrix<T> Result;
738 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
739   Объявляет — const TQuat<T>::QuatVectorRegister This = VectorLoadAligned(this);
740   Объявляет — const TQuat<T>::QuatVectorRegister Inv = VectorQuaternionInverse(This);
741   Цикл — for (int32 I = 0; I < 4; ++I)
743     Объявляет — TQuat<T>::QuatVectorRegister VT, VR;
744     Объявляет — const TQuat<T>::QuatVectorRegister VQ = VectorLoad(M.M[I]);
745     Записывает в VT значение VectorQuaternionMultiply2(This, VQ)
746     Записывает в VR значение VectorQuaternionMultiply2(VT, Inv)
747     Вызывает VectorStore(VR, Result.M[I])
749   Ветка препроцессора — #else
750     Объявляет — const TQuat<T> Inv = Inverse();
751     Цикл — for (int32 I = 0; I < 4; ++I)
753       Объявляет — TQuat<T> VT, VR;
754       Объявляет — const TQuat<T> VQ(M.M[I][0], M.M[I][1], M.M[I][2], M.M[I][3]);
755       Вызывает VectorQuaternionMultiply(&VT, this, &VQ)
756       Вызывает VectorQuaternionMultiply(&VR, &VT, &Inv)
757       Записывает в Result.M[I][0] значение VR.X
758       Записывает в Result.M[I][1] значение VR.Y
759       Записывает в Result.M[I][2] значение VR.Z
760       Записывает в Result.M[I][3] значение VR.W
764 Возвращает Result
```

<a id="sym-1197379"></a>

## UE::Math::TQuat::ToMatrix

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 768 · function

```
void UE::Math::TQuat::ToMatrix(TMatrix<T> & R) const
```

AST · строки 768–784

```
771 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
773   Вызывает ensure(IsNormalized())
775 Объявляет — const T x2 = X + X;
775 Объявляет — const T y2 = Y + Y;
775 Объявляет — const T z2 = Z + Z;
776 Объявляет — const T xx = X * x2;
776 Объявляет — const T xy = X * y2;
776 Объявляет — const T xz = X * z2;
777 Объявляет — const T yy = Y * y2;
777 Объявляет — const T yz = Y * z2;
777 Объявляет — const T zz = Z * z2;
778 Объявляет — const T wx = W * x2;
778 Объявляет — const T wy = W * y2;
778 Объявляет — const T wz = W * z2;
780 Записывает в R.M[0][0] значение 1.0f - (yy + zz)
780 Записывает в R.M[1][0] значение xy - wz
780 Записывает в R.M[2][0] значение xz + wy
780 Записывает в R.M[3][0] значение 0.0f
781 Записывает в R.M[0][1] значение xy + wz
781 Записывает в R.M[1][1] значение 1.0f - (xx + zz)
781 Записывает в R.M[2][1] значение yz - wx
781 Записывает в R.M[3][1] значение 0.0f
782 Записывает в R.M[0][2] значение xz - wy
782 Записывает в R.M[1][2] значение yz + wx
782 Записывает в R.M[2][2] значение 1.0f - (xx + yy)
782 Записывает в R.M[3][2] значение 0.0f
783 Записывает в R.M[0][3] значение 0.0f
783 Записывает в R.M[1][3] значение 0.0f
783 Записывает в R.M[2][3] значение 0.0f
783 Записывает в R.M[3][3] значение 1.0f
```

<a id="sym-1197380"></a>

## UE::Math::TQuat::MakeFromEuler

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 787 · function

```
TQuat<T> UE::Math::TQuat::MakeFromEuler(const TVector<T> & Euler)
```

AST · строки 787–790

```
789 Возвращает TQuat<T>(TRotator<T>::MakeFromEuler(Euler))
```

<a id="sym-1197381"></a>

## UE::Math::TQuat::ToSwingTwist

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 793 · function

```
void UE::Math::TQuat::ToSwingTwist(const TVector<T> & InTwistAxis,TQuat<T> & OutSwing,TQuat<T> & OutTwist) const
```

AST · строки 793–813

```
796 Объявляет — TVector<T> Projection = TVector<T>::DotProduct(InTwistAxis, TVector<T>(X, Y, Z)) * InTwistAxis;
799 Записывает в OutTwist значение TQuat<T>((FReal)Projection.X, (FReal)Projection.Y, (FReal)Projection.Z, W)
802 Если (OutTwist.SizeSquared() == 0.0f)
804   Записывает в OutTwist значение TQuat<T>::Identity
806 Иначе
808   Вызывает OutTwist.Normalize()
812 Записывает в OutSwing значение *this * OutTwist.Inverse()
```

<a id="sym-1197382"></a>

## UE::Math::TQuat::GetTwistAngle

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 816 · function

```
T UE::Math::TQuat::GetTwistAngle(const TVector<T> & TwistAxis) const
```

AST · строки 816–820

```
818 Объявляет — T XYZ = (T)TVector<T>::DotProduct(TwistAxis, TVector<T>(X, Y, Z));
819 Возвращает FMath::UnwindRadians((T)2.0f * FMath::Atan2(XYZ, W))
```

<a id="sym-1197383"></a>

## FMath::MatrixInverse

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 836 · function

```
bool FMath::MatrixInverse(FMatrix44d * DstMatrix,const FMatrix44d * SrcMatrix)
```

AST · строки 836–926

```
838 Операция — typedef double Double4x4[4][4];
839 Объявляет — const Double4x4& M = *((const Double4x4*)SrcMatrix);
840 Объявляет — Double4x4 Result;
841 Объявляет — double Det[4];
842 Объявляет — Double4x4 Tmp;
844 Записывает в Tmp[0][0] значение M[2][2] * M[3][3] - M[2][3] * M[3][2]
845 Записывает в Tmp[0][1] значение M[1][2] * M[3][3] - M[1][3] * M[3][2]
846 Записывает в Tmp[0][2] значение M[1][2] * M[2][3] - M[1][3] * M[2][2]
848 Записывает в Tmp[1][0] значение M[2][2] * M[3][3] - M[2][3] * M[3][2]
849 Записывает в Tmp[1][1] значение M[0][2] * M[3][3] - M[0][3] * M[3][2]
850 Записывает в Tmp[1][2] значение M[0][2] * M[2][3] - M[0][3] * M[2][2]
852 Записывает в Tmp[2][0] значение M[1][2] * M[3][3] - M[1][3] * M[3][2]
853 Записывает в Tmp[2][1] значение M[0][2] * M[3][3] - M[0][3] * M[3][2]
854 Записывает в Tmp[2][2] значение M[0][2] * M[1][3] - M[0][3] * M[1][2]
856 Записывает в Tmp[3][0] значение M[1][2] * M[2][3] - M[1][3] * M[2][2]
857 Записывает в Tmp[3][1] значение M[0][2] * M[2][3] - M[0][3] * M[2][2]
858 Записывает в Tmp[3][2] значение M[0][2] * M[1][3] - M[0][3] * M[1][2]
860 Записывает в Det[0] значение M[1][1] * Tmp[0][0] - M[2][1] * Tmp[0][1] + M[3][1] * Tmp[0][2]
861 Записывает в Det[1] значение M[0][1] * Tmp[1][0] - M[2][1] * Tmp[1][1] + M[3][1] * Tmp[1][2]
862 Записывает в Det[2] значение M[0][1] * Tmp[2][0] - M[1][1] * Tmp[2][1] + M[3][1] * Tmp[2][2]
863 Записывает в Det[3] значение M[0][1] * Tmp[3][0] - M[1][1] * Tmp[3][1] + M[2][1] * Tmp[3][2]
865 Объявляет — const double Determinant = M[0][0] * Det[0] - M[1][0] * Det[1] + M[2][0] * Det[2] - M[3][0] * Det[3];
867 Если ( Determinant == 0.0 || !FMath::IsFinite(Determinant) )
869   Записывает в *DstMatrix значение FMatrix44d::Identity
870   Возвращает false
873 Объявляет — const double RDet = 1.0 / Determinant;
875 Записывает в Result[0][0] значение RDet * Det[0]
876 Записывает в Result[0][1] значение -RDet * Det[1]
877 Записывает в Result[0][2] значение RDet * Det[2]
878 Записывает в Result[0][3] значение -RDet * Det[3]
879 Записывает в Result[1][0] значение -RDet * (M[1][0] * Tmp[0][0] - M[2][0] * Tmp[0][1] + M[3][0] * Tmp[0][2])
880 Записывает в Result[1][1] значение RDet * (M[0][0] * Tmp[1][0] - M[2][0] * Tmp[1][1] + M[3][0] * Tmp[1][2])
881 Записывает в Result[1][2] значение -RDet * (M[0][0] * Tmp[2][0] - M[1][0] * Tmp[2][1] + M[3][0] * Tmp[2][2])
882 Записывает в Result[1][3] значение RDet * (M[0][0] * Tmp[3][0] - M[1][0] * Tmp[3][1] + M[2][0] * Tmp[3][2])
883 Записывает в Result[2][0] значение RDet * ( M[1][0] * (M[2][1] * M[3][3] - M[2][3] * M[3][1]) - M[2][0] * (M[1][1] * M[3][3] - M[1][3] * M[3][1]) + M[3][0] * (M[1][1] * M[2][3] - M[1][3] * M[2][1]) )
888 Записывает в Result[2][1] значение -RDet * ( M[0][0] * (M[2][1] * M[3][3] - M[2][3] * M[3][1]) - M[2][0] * (M[0][1] * M[3][3] - M[0][3] * M[3][1]) + M[3][0] * (M[0][1] * M[2][3] - M[0][3] * M[2][1]) )
893 Записывает в Result[2][2] значение RDet * ( M[0][0] * (M[1][1] * M[3][3] - M[1][3] * M[3][1]) - M[1][0] * (M[0][1] * M[3][3] - M[0][3] * M[3][1]) + M[3][0] * (M[0][1] * M[1][3] - M[0][3] * M[1][1]) )
898 Записывает в Result[2][3] значение -RDet * ( M[0][0] * (M[1][1] * M[2][3] - M[1][3] * M[2][1]) - M[1][0] * (M[0][1] * M[2][3] - M[0][3] * M[2][1]) + M[2][0] * (M[0][1] * M[1][3] - M[0][3] * M[1][1]) )
903 Записывает в Result[3][0] значение -RDet * ( M[1][0] * (M[2][1] * M[3][2] - M[2][2] * M[3][1]) - M[2][0] * (M[1][1] * M[3][2] - M[1][2] * M[3][1]) + M[3][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) )
908 Записывает в Result[3][1] значение RDet * ( M[0][0] * (M[2][1] * M[3][2] - M[2][2] * M[3][1]) - M[2][0] * (M[0][1] * M[3][2] - M[0][2] * M[3][1]) + M[3][0] * (M[0][1] * M[2][2] - M[0][2] * M[2][1]) )
913 Записывает в Result[3][2] значение -RDet * ( M[0][0] * (M[1][1] * M[3][2] - M[1][2] * M[3][1]) - M[1][0] * (M[0][1] * M[3][2] - M[0][2] * M[3][1]) + M[3][0] * (M[0][1] * M[1][2] - M[0][2] * M[1][1]) )
918 Записывает в Result[3][3] значение RDet * ( M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) - M[1][0] * (M[0][1] * M[2][2] - M[0][2] * M[2][1]) + M[2][0] * (M[0][1] * M[1][2] - M[0][2] * M[1][1]) )
924 Вызывает memcpy(DstMatrix, &Result, 16 * sizeof(double))
925 Возвращает true
```

<a id="sym-1197384"></a>

## FMath::MatrixInverse

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 928 · function

```
bool FMath::MatrixInverse(FMatrix44f * DstMatrix,const FMatrix44f * SrcMatrix)
```

AST · строки 928–1018

```
930 Операция — typedef float Float4x4[4][4];
931 Объявляет — const Float4x4& M = *((const Float4x4*)SrcMatrix);
932 Объявляет — Float4x4 Result;
933 Объявляет — float Det[4];
934 Объявляет — Float4x4 Tmp;
936 Записывает в Tmp[0][0] значение M[2][2] * M[3][3] - M[2][3] * M[3][2]
937 Записывает в Tmp[0][1] значение M[1][2] * M[3][3] - M[1][3] * M[3][2]
938 Записывает в Tmp[0][2] значение M[1][2] * M[2][3] - M[1][3] * M[2][2]
940 Записывает в Tmp[1][0] значение M[2][2] * M[3][3] - M[2][3] * M[3][2]
941 Записывает в Tmp[1][1] значение M[0][2] * M[3][3] - M[0][3] * M[3][2]
942 Записывает в Tmp[1][2] значение M[0][2] * M[2][3] - M[0][3] * M[2][2]
944 Записывает в Tmp[2][0] значение M[1][2] * M[3][3] - M[1][3] * M[3][2]
945 Записывает в Tmp[2][1] значение M[0][2] * M[3][3] - M[0][3] * M[3][2]
946 Записывает в Tmp[2][2] значение M[0][2] * M[1][3] - M[0][3] * M[1][2]
948 Записывает в Tmp[3][0] значение M[1][2] * M[2][3] - M[1][3] * M[2][2]
949 Записывает в Tmp[3][1] значение M[0][2] * M[2][3] - M[0][3] * M[2][2]
950 Записывает в Tmp[3][2] значение M[0][2] * M[1][3] - M[0][3] * M[1][2]
952 Записывает в Det[0] значение M[1][1] * Tmp[0][0] - M[2][1] * Tmp[0][1] + M[3][1] * Tmp[0][2]
953 Записывает в Det[1] значение M[0][1] * Tmp[1][0] - M[2][1] * Tmp[1][1] + M[3][1] * Tmp[1][2]
954 Записывает в Det[2] значение M[0][1] * Tmp[2][0] - M[1][1] * Tmp[2][1] + M[3][1] * Tmp[2][2]
955 Записывает в Det[3] значение M[0][1] * Tmp[3][0] - M[1][1] * Tmp[3][1] + M[2][1] * Tmp[3][2]
957 Объявляет — const float Determinant = M[0][0] * Det[0] - M[1][0] * Det[1] + M[2][0] * Det[2] - M[3][0] * Det[3];
959 Если ( Determinant == 0.0f || !FMath::IsFinite(Determinant) )
961   Записывает в *DstMatrix значение FMatrix44f::Identity
962   Возвращает false
965 Объявляет — const float RDet = 1.0f / Determinant;
967 Записывает в Result[0][0] значение RDet * Det[0]
968 Записывает в Result[0][1] значение -RDet * Det[1]
969 Записывает в Result[0][2] значение RDet * Det[2]
970 Записывает в Result[0][3] значение -RDet * Det[3]
971 Записывает в Result[1][0] значение -RDet * (M[1][0] * Tmp[0][0] - M[2][0] * Tmp[0][1] + M[3][0] * Tmp[0][2])
972 Записывает в Result[1][1] значение RDet * (M[0][0] * Tmp[1][0] - M[2][0] * Tmp[1][1] + M[3][0] * Tmp[1][2])
973 Записывает в Result[1][2] значение -RDet * (M[0][0] * Tmp[2][0] - M[1][0] * Tmp[2][1] + M[3][0] * Tmp[2][2])
974 Записывает в Result[1][3] значение RDet * (M[0][0] * Tmp[3][0] - M[1][0] * Tmp[3][1] + M[2][0] * Tmp[3][2])
975 Записывает в Result[2][0] значение RDet * ( M[1][0] * (M[2][1] * M[3][3] - M[2][3] * M[3][1]) - M[2][0] * (M[1][1] * M[3][3] - M[1][3] * M[3][1]) + M[3][0] * (M[1][1] * M[2][3] - M[1][3] * M[2][1]) )
980 Записывает в Result[2][1] значение -RDet * ( M[0][0] * (M[2][1] * M[3][3] - M[2][3] * M[3][1]) - M[2][0] * (M[0][1] * M[3][3] - M[0][3] * M[3][1]) + M[3][0] * (M[0][1] * M[2][3] - M[0][3] * M[2][1]) )
985 Записывает в Result[2][2] значение RDet * ( M[0][0] * (M[1][1] * M[3][3] - M[1][3] * M[3][1]) - M[1][0] * (M[0][1] * M[3][3] - M[0][3] * M[3][1]) + M[3][0] * (M[0][1] * M[1][3] - M[0][3] * M[1][1]) )
990 Записывает в Result[2][3] значение -RDet * ( M[0][0] * (M[1][1] * M[2][3] - M[1][3] * M[2][1]) - M[1][0] * (M[0][1] * M[2][3] - M[0][3] * M[2][1]) + M[2][0] * (M[0][1] * M[1][3] - M[0][3] * M[1][1]) )
995 Записывает в Result[3][0] значение -RDet * ( M[1][0] * (M[2][1] * M[3][2] - M[2][2] * M[3][1]) - M[2][0] * (M[1][1] * M[3][2] - M[1][2] * M[3][1]) + M[3][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) )
1000 Записывает в Result[3][1] значение RDet * ( M[0][0] * (M[2][1] * M[3][2] - M[2][2] * M[3][1]) - M[2][0] * (M[0][1] * M[3][2] - M[0][2] * M[3][1]) + M[3][0] * (M[0][1] * M[2][2] - M[0][2] * M[2][1]) )
1005 Записывает в Result[3][2] значение -RDet * ( M[0][0] * (M[1][1] * M[3][2] - M[1][2] * M[3][1]) - M[1][0] * (M[0][1] * M[3][2] - M[0][2] * M[3][1]) + M[3][0] * (M[0][1] * M[1][2] - M[0][2] * M[1][1]) )
1010 Записывает в Result[3][3] значение RDet * ( M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) - M[1][0] * (M[0][1] * M[2][2] - M[0][2] * M[2][1]) + M[2][0] * (M[0][1] * M[1][2] - M[0][2] * M[1][1]) )
1016 Вызывает memcpy(DstMatrix, &Result, 16 * sizeof(float))
1017 Возвращает true
```

<a id="sym-1197385"></a>

## FMath::LineExtentBoxIntersection

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1028 · function

```
bool FMath::LineExtentBoxIntersection(const FBox & inBox,const FVector & Start,const FVector & End,const FVector & Extent,FVector & HitLocation,FVector & HitNormal,float & HitTime)
```

AST · строки 1028–1168

```
1036 Объявляет — FBox box = inBox;
1037 Обновляет box.Max.X операцией += с Extent.X
1038 Обновляет box.Max.Y операцией += с Extent.Y
1039 Обновляет box.Max.Z операцией += с Extent.Z
1041 Обновляет box.Min.X операцией -= с Extent.X
1042 Обновляет box.Min.Y операцией -= с Extent.Y
1043 Обновляет box.Min.Z операцией -= с Extent.Z
1045 Объявляет — const FVector Dir = (End - Start);
1047 Объявляет — FVector Time;
1048 Объявляет — bool Inside = 1;
1049 Объявляет — float faceDir[3] = {1, 1, 1};
1052 Если (Start.X < box.Min.X)
1054   Если (Dir.X <= 0.0f)
1055     Возвращает 0
1056   Иначе
1058     Записывает в Inside значение 0
1059     Записывает в faceDir[0] значение -1
1060     Записывает в Time.X значение (box.Min.X - Start.X) / Dir.X
1063 Иначе
1063   Если (Start.X > box.Max.X)
1065     Если (Dir.X >= 0.0f)
1066       Возвращает 0
1067     Иначе
1069       Записывает в Inside значение 0
1070       Записывает в Time.X значение (box.Max.X - Start.X) / Dir.X
1073   Иначе
1074     Записывает в Time.X значение 0.0f
1077 Если (Start.Y < box.Min.Y)
1079   Если (Dir.Y <= 0.0f)
1080     Возвращает 0
1081   Иначе
1083     Записывает в Inside значение 0
1084     Записывает в faceDir[1] значение -1
1085     Записывает в Time.Y значение (box.Min.Y - Start.Y) / Dir.Y
1088 Иначе
1088   Если (Start.Y > box.Max.Y)
1090     Если (Dir.Y >= 0.0f)
1091       Возвращает 0
1092     Иначе
1094       Записывает в Inside значение 0
1095       Записывает в Time.Y значение (box.Max.Y - Start.Y) / Dir.Y
1098   Иначе
1099     Записывает в Time.Y значение 0.0f
1102 Если (Start.Z < box.Min.Z)
1104   Если (Dir.Z <= 0.0f)
1105     Возвращает 0
1106   Иначе
1108     Записывает в Inside значение 0
1109     Записывает в faceDir[2] значение -1
1110     Записывает в Time.Z значение (box.Min.Z - Start.Z) / Dir.Z
1113 Иначе
1113   Если (Start.Z > box.Max.Z)
1115     Если (Dir.Z >= 0.0f)
1116       Возвращает 0
1117     Иначе
1119       Записывает в Inside значение 0
1120       Записывает в Time.Z значение (box.Max.Z - Start.Z) / Dir.Z
1123   Иначе
1124     Записывает в Time.Z значение 0.0f
1127 Если (Inside)
1129   Записывает в HitLocation значение Start
1130   Записывает в HitNormal значение FVector(0, 0, 1)
1131   Записывает в HitTime значение 0
1132   Возвращает 1
1135 Иначе
1137   Если (Time.Y > Time.Z)
1139     Записывает в HitTime значение static_cast<std::remove_reference_t<decltype(HitTime)>>(Time.Y)
1140     Записывает в HitNormal значение FVector(0, faceDir[1], 0)
1142   Иначе
1144     Записывает в HitTime значение static_cast<std::remove_reference_t<decltype(HitTime)>>(Time.Z)
1145     Записывает в HitNormal значение FVector(0, 0, faceDir[2])
1148   Если (Time.X > HitTime)
1150     Записывает в HitTime значение static_cast<std::remove_reference_t<decltype(HitTime)>>(Time.X)
1151     Записывает в HitNormal значение FVector(faceDir[0], 0, 0)
1154   Если (HitTime >= 0.0f && HitTime <= 1.0f)
1156     Записывает в HitLocation значение Start + Dir * HitTime
1157     Объявляет — const float BOX_SIDE_THRESHOLD = 0.1f;
1158     Если ( HitLocation.X > box.Min.X - BOX_SIDE_THRESHOLD && HitLocation.X < box.Max.X + BOX_SIDE_THRESHOLD && HitLocation.Y > box.Min.Y - BOX_SIDE_THRESHOLD && HitLocation.Y < box.Max.Y + BOX_SIDE_THRESHOLD && HitLocation.Z > box.Min.Z - BOX_SIDE_THRESHOLD && HitLocation.Z < box.Max.Z + BOX_SIDE_THRESHOLD)
1162       Возвращает 1
1166   Возвращает 0
```

<a id="sym-1197386"></a>

## FLinearColor::EvaluateBezier

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1170 · function

```
float FLinearColor::EvaluateBezier(const FLinearColor * ControlPoints,int32 NumPoints,TArray<FLinearColor> & OutPoints)
```

AST · строки 1170–1219

```
1172 Вызывает check( ControlPoints )
1173 Вызывает check( NumPoints >= 2 )
1176 Объявляет — const float q = 1.f/(float)(NumPoints-1);
1179 Объявляет — const FLinearColor& P0 = ControlPoints[0];
1180 Объявляет — const FLinearColor& P1 = ControlPoints[1];
1181 Объявляет — const FLinearColor& P2 = ControlPoints[2];
1182 Объявляет — const FLinearColor& P3 = ControlPoints[3];
1185 Объявляет — const FLinearColor a = P0;
1186 Объявляет — const FLinearColor b = 3*(P1-P0);
1187 Объявляет — const FLinearColor c = 3*(P2-2*P1+P0);
1188 Объявляет — const FLinearColor d = P3-3*P2+3*P1-P0;
1191 Объявляет — FLinearColor S = a;
1192 Объявляет — FLinearColor U = b*q + c*q*q + d*q*q*q;
1193 Объявляет — FLinearColor V = 2*c*q*q + 6*d*q*q*q;
1194 Объявляет — FLinearColor W = 6*d*q*q*q;
1197 Объявляет — float Length = 0.f;
1199 Объявляет — FLinearColor OldPos = P0;
1200 Вызывает OutPoints.Add( P0 )
1202 Цикл — for( int32 i = 1 ; i < NumPoints ; ++i )
1205   Обновляет S операцией += с U
1206   Обновляет U операцией += с V
1207   Обновляет V операцией += с W
1211   Обновляет Length операцией += с FLinearColor::Dist( S, OldPos )
1212   Записывает в OldPos значение S
1214   Вызывает OutPoints.Add( S )
1218 Возвращает Length
```

<a id="sym-1197387"></a>

## UE::Math::TQuat::Slerp_NotNormalized

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1226 · function

```
TQuat<T> UE::Math::TQuat::Slerp_NotNormalized(const TQuat<T> & Quat1,const TQuat<T> & Quat2,T Slerp)
```

AST · строки 1226–1255

```
1229 Объявляет — T RawCosom = Quat1.X * Quat2.X + Quat1.Y * Quat2.Y + Quat1.Z * Quat2.Z + Quat1.W * Quat2.W;
1236 Объявляет — const T Sign = FMath::FloatSelect(RawCosom, static_cast<T>(1.0), static_cast<T>(-1.0));
1237 Обновляет RawCosom операцией *= с Sign
1239 Объявляет — T Scale0 = static_cast<T>(1.0) - Slerp;
1240 Объявляет — T Scale1 = Slerp * Sign;
1242 Если (RawCosom < static_cast<T>(0.9999))
1244   Объявляет — const T Omega = FMath::Acos(RawCosom);
1245   Объявляет — const T InvSin = static_cast<T>(1.0) / FMath::Sin(Omega);
1246   Записывает в Scale0 значение FMath::Sin(Scale0 * Omega) * InvSin
1247   Записывает в Scale1 значение FMath::Sin(Scale1 * Omega) * InvSin
1250 Возвращает TQuat<T>( Scale0 * Quat1.X + Scale1 * Quat2.X, Scale0 * Quat1.Y + Scale1 * Quat2.Y, Scale0 * Quat1.Z + Scale1 * Quat2.Z, Scale0 * Quat1.W + Scale1 * Quat2.W)
```

<a id="sym-1197388"></a>

## UE::Math::TQuat::SlerpFullPath_NotNormalized

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1258 · function

```
TQuat<T> UE::Math::TQuat::SlerpFullPath_NotNormalized(const TQuat<T> & quat1,const TQuat<T> & quat2,T Alpha)
```

AST · строки 1258–1277

```
1260 Объявляет — const T CosAngle = FMath::Clamp(quat1 | quat2, T(-1.f), T(1.f));
1261 Объявляет — const T Angle = FMath::Acos(CosAngle);
1265 Если ( FMath::Abs(Angle) < T(UE_KINDA_SMALL_NUMBER))
1267   Возвращает quat1
1270 Объявляет — const T SinAngle = FMath::Sin(Angle);
1271 Объявляет — const T InvSinAngle = T(1.f)/SinAngle;
1273 Объявляет — const T Scale0 = FMath::Sin((1.0f-Alpha)*Angle)*InvSinAngle;
1274 Объявляет — const T Scale1 = FMath::Sin(Alpha*Angle)*InvSinAngle;
1276 Возвращает quat1*Scale0 + quat2*Scale1
```

<a id="sym-1197389"></a>

## UE::Math::TQuat::Squad

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1280 · function

```
TQuat<T> UE::Math::TQuat::Squad(const TQuat<T> & quat1,const TQuat<T> & tang1,const TQuat<T> & quat2,const TQuat<T> & tang2,T Alpha)
```

AST · строки 1280–1289

```
1284 Объявляет — const TQuat<T> Q1 = TQuat::Slerp_NotNormalized(quat1, quat2, Alpha);
1285 Объявляет — const TQuat<T> Q2 = TQuat::SlerpFullPath_NotNormalized(tang1, tang2, Alpha);
1286 Объявляет — const TQuat<T> Result = TQuat::SlerpFullPath(Q1, Q2, 2.f * Alpha * (1.f - Alpha));
1288 Возвращает Result
```

<a id="sym-1197390"></a>

## UE::Math::TQuat::SquadFullPath

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1292 · function

```
TQuat<T> UE::Math::TQuat::SquadFullPath(const TQuat<T> & quat1,const TQuat<T> & tang1,const TQuat<T> & quat2,const TQuat<T> & tang2,T Alpha)
```

AST · строки 1292–1299

```
1294 Объявляет — const TQuat<T> Q1 = TQuat::SlerpFullPath_NotNormalized(quat1, quat2, Alpha);
1295 Объявляет — const TQuat<T> Q2 = TQuat::SlerpFullPath_NotNormalized(tang1, tang2, Alpha);
1296 Объявляет — const TQuat<T> Result = TQuat::SlerpFullPath(Q1, Q2, 2.f * Alpha * (1.f - Alpha));
1298 Возвращает Result
```

<a id="sym-1197391"></a>

## UE::Math::TQuat::CalcTangents

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1302 · function

```
void UE::Math::TQuat::CalcTangents(const TQuat<T> & PrevP,const TQuat<T> & P,const TQuat<T> & NextP,T Tension,TQuat<T> & OutTan)
```

AST · строки 1302–1311

```
1304 Объявляет — const TQuat<T> InvP = P.Inverse();
1305 Объявляет — const TQuat<T> Part1 = (InvP * PrevP).Log();
1306 Объявляет — const TQuat<T> Part2 = (InvP * NextP).Log();
1308 Объявляет — const TQuat<T> PreExp = (Part1 + Part2) * -0.5f;
1310 Записывает в OutTan значение P * PreExp.Exp()
```

<a id="sym-1197392"></a>

## UE::Math::TQuat::Euler

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1314 · function

```
TVector<T> UE::Math::TQuat::Euler() const
```

AST · строки 1314–1317

```
1316 Возвращает Rotator().Euler()
```

<a id="sym-1197393"></a>

## UE::Math::TQuat::NetSerialize

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1320 · function

```
bool UE::Math::TQuat::NetSerialize(FArchive & Ar,class UPackageMap *,bool & bOutSuccess)
```

AST · строки 1320–1393

```
1322 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
1324 Объявляет — TQuat<T> Q;
1326 Если (Ar.IsSaving())
1328   Записывает в Q значение *this
1331   Если (Q.SizeSquared() <= (T)UE_SMALL_NUMBER)
1333     Записывает в Q значение TQuat<T>::Identity
1335   Иначе
1338     Если (!ensure(Q.IsNormalized()))
1340       Вызывает Q.Normalize()
1343     Если (Q.W < 0.f)
1345       Обновляет Q.X операцией *= с -1.f
1346       Обновляет Q.Y операцией *= с -1.f
1347       Обновляет Q.Z операцией *= с -1.f
1348       Обновляет Q.W операцией *= с -1.f
1353 Если (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::SerializeDoubleVectorsAsDoubles && Ar.EngineNetVer() != FEngineNetworkCustomVersion::Ver21AndViewPitchOnly_DONOTUSE)
1355   Операция — Ar << Q.X << Q.Y << Q.Z
1357 Иначе
1359   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
1361   Объявляет — float SX, SY, SZ;
1362   Операция — Ar << SX << SY << SZ
1363   Записывает в Q.X значение SX
1364   Записывает в Q.Y значение SY
1365   Записывает в Q.Z значение SZ
1368 Если (Ar.IsLoading())
1370   Объявляет — const T XYZMagSquared = (Q.X * Q.X + Q.Y * Q.Y + Q.Z * Q.Z);
1371   Объявляет — const T WSquared = (T)1.0f - XYZMagSquared;
1373   Если (WSquared >= 0.f)
1375     Записывает в Q.W значение FMath::Sqrt(WSquared)
1378   Иначе
1380     Записывает в Q.W значение 0.f
1382     Объявляет — const T XYZInvMag = FMath::InvSqrt(XYZMagSquared);
1383     Обновляет Q.X операцией *= с XYZInvMag
1384     Обновляет Q.Y операцией *= с XYZInvMag
1385     Обновляет Q.Z операцией *= с XYZInvMag
1388   Записывает в *this значение Q
1391 Записывает в bOutSuccess значение true
1392 Возвращает true
```

<a id="sym-1197394"></a>

## UE::Math::FindBetween_Helper

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1402 · function

```
TQuat<T> UE::Math::FindBetween_Helper(const TVector<T> & A,const TVector<T> & B,T NormAB)
```

AST · строки 1402–1437

```
1404 Объявляет — T W = NormAB + TVector<T>::DotProduct(A, B);
1405 Объявляет — TQuat<T> Result;
1407 Если (W >= 1e-6f * NormAB)
1410   Записывает в Result значение TQuat<T>( A.Y * B.Z - A.Z * B.Y, A.Z * B.X - A.X * B.Z, A.X * B.Y - A.Y * B.X, W)
1416 Иначе
1419   Записывает в W значение 0.f
1420   Объявляет — const T X = FMath::Abs(A.X);
1421   Объявляет — const T Y = FMath::Abs(A.Y);
1422   Объявляет — const T Z = FMath::Abs(A.Z);
1425   Объявляет — const TVector<T> Basis = (X > Y && X > Z) ? TVector<T>::YAxisVector : -TVector<T>::XAxisVector;
1428   Записывает в Result значение TQuat<T>( A.Y * Basis.Z - A.Z * Basis.Y, A.Z * Basis.X - A.X * Basis.Z, A.X * Basis.Y - A.Y * Basis.X, W)
1435 Вызывает Result.Normalize()
1436 Возвращает Result
```

<a id="sym-1197395"></a>

## UE::Math::TQuat::FindBetweenNormals

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1440 · function

```
TQuat<T> UE::Math::TQuat::FindBetweenNormals(const TVector<T> & A,const TVector<T> & B)
```

AST · строки 1440–1444

```
1442 Объявляет — const T NormAB = 1.f;
1443 Возвращает UE::Math::FindBetween_Helper(A, B, NormAB)
```

<a id="sym-1197396"></a>

## UE::Math::TQuat::FindBetweenVectors

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1447 · function

```
TQuat<T> UE::Math::TQuat::FindBetweenVectors(const TVector<T> & A,const TVector<T> & B)
```

AST · строки 1447–1451

```
1449 Объявляет — const T NormAB = FMath::Sqrt(A.SizeSquared() * B.SizeSquared());
1450 Возвращает UE::Math::FindBetween_Helper(A, B, NormAB)
```

<a id="sym-1197397"></a>

## UE::Math::TQuat::Log

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1454 · function

```
TQuat<T> UE::Math::TQuat::Log() const
```

AST · строки 1454–1480

```
1456 Объявляет — TQuat<T> Result;
1457 Записывает в Result.W значение 0.f
1459 Если (FMath::Abs(W) < 1.f)
1461   Объявляет — const T Angle = FMath::Acos(W);
1462   Объявляет — const T SinAngle = FMath::Sin(Angle);
1464   Если (FMath::Abs(SinAngle) >= T(UE_SMALL_NUMBER))
1466     Объявляет — const T Scale = Angle / SinAngle;
1467     Записывает в Result.X значение Scale * X
1468     Записывает в Result.Y значение Scale * Y
1469     Записывает в Result.Z значение Scale * Z
1471     Возвращает Result
1475 Записывает в Result.X значение X
1476 Записывает в Result.Y значение Y
1477 Записывает в Result.Z значение Z
1479 Возвращает Result
```

<a id="sym-1197398"></a>

## UE::Math::TQuat::Exp

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1483 · function

```
TQuat<T> UE::Math::TQuat::Exp() const
```

AST · строки 1483–1506

```
1485 Объявляет — const T Angle = FMath::Sqrt(X * X + Y * Y + Z * Z);
1486 Объявляет — const T SinAngle = FMath::Sin(Angle);
1488 Объявляет — TQuat<T> Result;
1489 Записывает в Result.W значение FMath::Cos(Angle)
1491 Если (FMath::Abs(SinAngle) >= T(UE_SMALL_NUMBER))
1493   Объявляет — const T Scale = SinAngle / Angle;
1494   Записывает в Result.X значение Scale * X
1495   Записывает в Result.Y значение Scale * Y
1496   Записывает в Result.Z значение Scale * Z
1498 Иначе
1500   Записывает в Result.X значение X
1501   Записывает в Result.Y значение Y
1502   Записывает в Result.Z значение Z
1505 Возвращает Result
```

<a id="sym-1197399"></a>

## FindBounds

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1513 · function

```
void FindBounds(T & OutMin,T & OutMax,T Start,T StartLeaveTan,float StartT,T End,T EndArriveTan,float EndT,bool bCurve)
```

AST · строки 1513–1575

```
1515 Записывает в OutMin значение FMath::Min( Start, End )
1516 Записывает в OutMax значение FMath::Max( Start, End )
1519 Если (bCurve)
1522   Объявляет — T Diff = EndT - StartT;
1523   Обновляет StartLeaveTan операцией *= с Diff
1524   Обновляет EndArriveTan операцией *= с Diff
1526   Объявляет — const T a = 6.f*Start + 3.f*StartLeaveTan + 3.f*EndArriveTan - 6.f*End;
1527   Объявляет — const T b = -6.f*Start - 4.f*StartLeaveTan - 2.f*EndArriveTan + 6.f*End;
1528   Объявляет — const T c = StartLeaveTan;
1530   Если (FMath::IsNearlyZero(a))
1533     Если (!FMath::IsNearlyZero(b))
1535       Объявляет — const T x = -c / b;
1536       Объявляет — const T t = StartT + x * (EndT - StartT);
1537       Если (t > StartT && t < EndT)
1539         Объявляет — const T Val = FMath::CubicInterp(Start, StartLeaveTan, End, EndArriveTan, x);
1540         Записывает в OutMin значение FMath::Min(OutMin, Val)
1541         Записывает в OutMax значение FMath::Max(OutMax, Val)
1545   Иначе
1548     Объявляет — const T Discriminant = (b * b) - (4.f * a * c);
1549     Если (Discriminant >= 0.f)
1551       Объявляет — const T SqrtDisc = FMath::Sqrt(Discriminant);
1553       Объявляет — const T x0 = (-b + SqrtDisc) / (2.f * a);
1554       Объявляет — const T t0 = StartT + x0 * (EndT - StartT);
1555       Если (t0 > StartT && t0 < EndT)
1557         Объявляет — const T Val = FMath::CubicInterp(Start, StartLeaveTan, End, EndArriveTan, x0);
1559         Записывает в OutMin значение FMath::Min(OutMin, Val)
1560         Записывает в OutMax значение FMath::Max(OutMax, Val)
1563       Объявляет — const T x1 = (-b - SqrtDisc) / (2.f * a);
1564       Объявляет — const T t1 = StartT + x1 * (EndT - StartT);
1565       Если (t1 > StartT && t1 < EndT)
1567         Объявляет — const T Val = FMath::CubicInterp(Start, StartLeaveTan, End, EndArriveTan, x1);
1569         Записывает в OutMin значение FMath::Min(OutMin, Val)
1570         Записывает в OutMax значение FMath::Max(OutMax, Val)
```

<a id="sym-1197400"></a>

## CurveFloatFindIntervalBounds

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1577 · function

```
void CurveFloatFindIntervalBounds(const FInterpCurvePoint<float> & Start,const FInterpCurvePoint<float> & End,float & CurrentMin,float & CurrentMax)
```

AST · строки 1577–1587

```
1579 Объявляет — const bool bIsCurve = Start.IsCurveKey();
1581 Объявляет — float OutMin, OutMax;
1583 Вызывает FindBounds(OutMin, OutMax, Start.OutVal, Start.LeaveTangent, Start.InVal, End.OutVal, End.ArriveTangent, End.InVal, bIsCurve)
1585 Записывает в CurrentMin значение FMath::Min( CurrentMin, OutMin )
1586 Записывает в CurrentMax значение FMath::Max( CurrentMax, OutMax )
```

<a id="sym-1197401"></a>

## CurveVector2DFindIntervalBounds

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1589 · function

```
void CurveVector2DFindIntervalBounds(const FInterpCurvePoint<FVector2D> & Start,const FInterpCurvePoint<FVector2D> & End,FVector2D & CurrentMin,FVector2D & CurrentMax)
```

AST · строки 1589–1602

```
1591 Объявляет — const bool bIsCurve = Start.IsCurveKey();
1593 Объявляет — FVector2D::FReal OutMin, OutMax;
1595 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.X, Start.LeaveTangent.X, Start.InVal, End.OutVal.X, End.ArriveTangent.X, End.InVal, bIsCurve)
1596 Записывает в CurrentMin.X значение FMath::Min( CurrentMin.X, OutMin )
1597 Записывает в CurrentMax.X значение FMath::Max( CurrentMax.X, OutMax )
1599 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.Y, Start.LeaveTangent.Y, Start.InVal, End.OutVal.Y, End.ArriveTangent.Y, End.InVal, bIsCurve)
1600 Записывает в CurrentMin.Y значение FMath::Min( CurrentMin.Y, OutMin )
1601 Записывает в CurrentMax.Y значение FMath::Max( CurrentMax.Y, OutMax )
```

<a id="sym-1197402"></a>

## CurveVectorFindIntervalBounds

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1604 · function

```
void CurveVectorFindIntervalBounds(const FInterpCurvePoint<FVector> & Start,const FInterpCurvePoint<FVector> & End,FVector & CurrentMin,FVector & CurrentMax)
```

AST · строки 1604–1621

```
1606 Объявляет — const bool bIsCurve = Start.IsCurveKey();
1608 Объявляет — FVector::FReal OutMin, OutMax;
1610 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.X, Start.LeaveTangent.X, Start.InVal, End.OutVal.X, End.ArriveTangent.X, End.InVal, bIsCurve)
1611 Записывает в CurrentMin.X значение FMath::Min( CurrentMin.X, OutMin )
1612 Записывает в CurrentMax.X значение FMath::Max( CurrentMax.X, OutMax )
1614 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.Y, Start.LeaveTangent.Y, Start.InVal, End.OutVal.Y, End.ArriveTangent.Y, End.InVal, bIsCurve)
1615 Записывает в CurrentMin.Y значение FMath::Min( CurrentMin.Y, OutMin )
1616 Записывает в CurrentMax.Y значение FMath::Max( CurrentMax.Y, OutMax )
1618 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.Z, Start.LeaveTangent.Z, Start.InVal, End.OutVal.Z, End.ArriveTangent.Z, End.InVal, bIsCurve)
1619 Записывает в CurrentMin.Z значение FMath::Min( CurrentMin.Z, OutMin )
1620 Записывает в CurrentMax.Z значение FMath::Max( CurrentMax.Z, OutMax )
```

<a id="sym-1197403"></a>

## CurveTwoVectorsFindIntervalBounds

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1623 · function

```
void CurveTwoVectorsFindIntervalBounds(const FInterpCurvePoint<FTwoVectors> & Start,const FInterpCurvePoint<FTwoVectors> & End,FTwoVectors & CurrentMin,FTwoVectors & CurrentMax)
```

AST · строки 1623–1654

```
1625 Объявляет — const bool bIsCurve = Start.IsCurveKey();
1627 Объявляет — FVector::FReal OutMin, OutMax;
1630 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.v1.X, Start.LeaveTangent.v1.X, Start.InVal, End.OutVal.v1.X, End.ArriveTangent.v1.X, End.InVal, bIsCurve)
1631 Записывает в CurrentMin.v1.X значение FMath::Min( CurrentMin.v1.X, OutMin )
1632 Записывает в CurrentMax.v1.X значение FMath::Max( CurrentMax.v1.X, OutMax )
1634 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.v1.Y, Start.LeaveTangent.v1.Y, Start.InVal, End.OutVal.v1.Y, End.ArriveTangent.v1.Y, End.InVal, bIsCurve)
1635 Записывает в CurrentMin.v1.Y значение FMath::Min( CurrentMin.v1.Y, OutMin )
1636 Записывает в CurrentMax.v1.Y значение FMath::Max( CurrentMax.v1.Y, OutMax )
1638 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.v1.Z, Start.LeaveTangent.v1.Z, Start.InVal, End.OutVal.v1.Z, End.ArriveTangent.v1.Z, End.InVal, bIsCurve)
1639 Записывает в CurrentMin.v1.Z значение FMath::Min( CurrentMin.v1.Z, OutMin )
1640 Записывает в CurrentMax.v1.Z значение FMath::Max( CurrentMax.v1.Z, OutMax )
1643 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.v2.X, Start.LeaveTangent.v2.X, Start.InVal, End.OutVal.v2.X, End.ArriveTangent.v2.X, End.InVal, bIsCurve)
1644 Записывает в CurrentMin.v2.X значение FMath::Min( CurrentMin.v2.X, OutMin )
1645 Записывает в CurrentMax.v2.X значение FMath::Max( CurrentMax.v2.X, OutMax )
1647 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.v2.Y, Start.LeaveTangent.v2.Y, Start.InVal, End.OutVal.v2.Y, End.ArriveTangent.v2.Y, End.InVal, bIsCurve)
1648 Записывает в CurrentMin.v2.Y значение FMath::Min( CurrentMin.v2.Y, OutMin )
1649 Записывает в CurrentMax.v2.Y значение FMath::Max( CurrentMax.v2.Y, OutMax )
1651 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.v2.Z, Start.LeaveTangent.v2.Z, Start.InVal, End.OutVal.v2.Z, End.ArriveTangent.v2.Z, End.InVal, bIsCurve)
1652 Записывает в CurrentMin.v2.Z значение FMath::Min( CurrentMin.v2.Z, OutMin )
1653 Записывает в CurrentMax.v2.Z значение FMath::Max( CurrentMax.v2.Z, OutMax )
```

<a id="sym-1197404"></a>

## CurveLinearColorFindIntervalBounds

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1656 · function

```
void CurveLinearColorFindIntervalBounds(const FInterpCurvePoint<FLinearColor> & Start,const FInterpCurvePoint<FLinearColor> & End,FLinearColor & CurrentMin,FLinearColor & CurrentMax)
```

AST · строки 1656–1677

```
1658 Объявляет — const bool bIsCurve = Start.IsCurveKey();
1660 Объявляет — float OutMin, OutMax;
1662 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.R, Start.LeaveTangent.R, Start.InVal, End.OutVal.R, End.ArriveTangent.R, End.InVal, bIsCurve)
1663 Записывает в CurrentMin.R значение FMath::Min( CurrentMin.R, OutMin )
1664 Записывает в CurrentMax.R значение FMath::Max( CurrentMax.R, OutMax )
1666 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.G, Start.LeaveTangent.G, Start.InVal, End.OutVal.G, End.ArriveTangent.G, End.InVal, bIsCurve)
1667 Записывает в CurrentMin.G значение FMath::Min( CurrentMin.G, OutMin )
1668 Записывает в CurrentMax.G значение FMath::Max( CurrentMax.G, OutMax )
1670 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.B, Start.LeaveTangent.B, Start.InVal, End.OutVal.B, End.ArriveTangent.B, End.InVal, bIsCurve)
1671 Записывает в CurrentMin.B значение FMath::Min( CurrentMin.B, OutMin )
1672 Записывает в CurrentMax.B значение FMath::Max( CurrentMax.B, OutMax )
1674 Вызывает FindBounds(OutMin, OutMax, Start.OutVal.A, Start.LeaveTangent.A, Start.InVal, End.OutVal.A, End.ArriveTangent.A, End.InVal, bIsCurve)
1675 Записывает в CurrentMin.A значение FMath::Min( CurrentMin.A, OutMin )
1676 Записывает в CurrentMax.A значение FMath::Max( CurrentMax.A, OutMax )
```

<a id="sym-1197405"></a>

## FMath::PointDistToLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1679 · function

```
float FMath::PointDistToLine(const FVector & Point,const FVector & Direction,const FVector & Origin,FVector & OutClosestPoint)
```

AST · строки 1679–1684

```
1681 Объявляет — const FVector SafeDir = Direction.GetSafeNormal();
1682 Записывает в OutClosestPoint значение Origin + (SafeDir * ((Point-Origin) | SafeDir))
1683 Возвращает (float)(OutClosestPoint-Point).Size()
```

<a id="sym-1197406"></a>

## FMath::PointDistToLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1686 · function

```
float FMath::PointDistToLine(const FVector & Point,const FVector & Direction,const FVector & Origin)
```

AST · строки 1686–1691

```
1688 Объявляет — const FVector SafeDir = Direction.GetSafeNormal();
1689 Объявляет — const FVector OutClosestPoint = Origin + (SafeDir * ((Point-Origin) | SafeDir));
1690 Возвращает (float)(OutClosestPoint-Point).Size()
```

<a id="sym-1197407"></a>

## FMath::ClosestPointOnSegment

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1694 · function

```
UE::Math::TVector<T> FMath::ClosestPointOnSegment(const UE::Math::TVector<T> & Point,const UE::Math::TVector<T> & StartPoint,const UE::Math::TVector<T> & EndPoint)
```

AST · строки 1694–1717

```
1696 Операция — using VectorType = UE::Math::TVector<T>;
1698 Объявляет — const VectorType Segment = EndPoint - StartPoint;
1699 Объявляет — const VectorType VectToPoint = Point - StartPoint;
1702 Объявляет — const T Dot1 = VectToPoint | Segment;
1703 Если ( Dot1 <= 0 )
1705   Возвращает StartPoint
1709 Объявляет — const T Dot2 = Segment | Segment;
1710 Если ( Dot2 <= Dot1 )
1712   Возвращает EndPoint
1716 Возвращает StartPoint + Segment * (Dot1 / Dot2)
```

<a id="sym-1197408"></a>

## FMath::ClosestPointOnSegment2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1720 · function

```
UE::Math::TVector2<T> FMath::ClosestPointOnSegment2D(const UE::Math::TVector2<T> & Point,const UE::Math::TVector2<T> & StartPoint,const UE::Math::TVector2<T> & EndPoint)
```

AST · строки 1720–1743

```
1722 Операция — using VectorType = UE::Math::TVector2<T>;
1724 Объявляет — const VectorType Segment = EndPoint - StartPoint;
1725 Объявляет — const VectorType VectToPoint = Point - StartPoint;
1728 Объявляет — const T Dot1 = VectToPoint | Segment;
1729 Если (Dot1 <= 0)
1731   Возвращает StartPoint
1735 Объявляет — const T Dot2 = Segment | Segment;
1736 Если (Dot2 <= Dot1)
1738   Возвращает EndPoint
1742 Возвращает StartPoint + Segment * (Dot1 / Dot2)
```

<a id="sym-1197409"></a>

## FMath::PointDistToSegment

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1745 · function

```
float FMath::PointDistToSegment(const FVector & Point,const FVector & StartPoint,const FVector & EndPoint)
```

AST · строки 1745–1749

```
1747 Объявляет — const FVector ClosestPoint = ClosestPointOnSegment(Point, StartPoint, EndPoint);
1748 Возвращает float((Point - ClosestPoint).Size())
```

<a id="sym-1197410"></a>

## FMath::PointDistToSegmentSquared

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1751 · function

```
float FMath::PointDistToSegmentSquared(const FVector & Point,const FVector & StartPoint,const FVector & EndPoint)
```

AST · строки 1751–1755

```
1753 Объявляет — const FVector ClosestPoint = ClosestPointOnSegment(Point, StartPoint, EndPoint);
1754 Возвращает float((Point - ClosestPoint).SizeSquared())
```

<a id="sym-1197411"></a>

## SegmentDistToSegment_Solver::SegmentDistToSegment_Solver

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1762 · function

```
SegmentDistToSegment_Solver::SegmentDistToSegment_Solver(const VectorType & InA1,const VectorType & InB1,const VectorType & InA2,const VectorType & InB2)
```

AST · строки 1762–1770

```
1762 Инициализирует — : bLinesAreNearlyParallel(false), A1(InA1), A2(InA2), S1(InB1 - InA1), S2(InB2 - InA2), S3(InA1 - InA2)
1769 Пустое тело функции.
```

<a id="sym-1197412"></a>

## SegmentDistToSegment_Solver::Solve

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1780 · function

```
void SegmentDistToSegment_Solver::Solve(VectorType & OutP1,VectorType & OutP2)
```

AST · строки 1780–1874

```
1782 Объявляет — const T Dot11 = S1 | S1;
1783 Объявляет — const T Dot12 = S1 | S2;
1784 Объявляет — const T Dot13 = S1 | S3;
1785 Объявляет — const T Dot22 = S2 | S2;
1786 Объявляет — const T Dot23 = S2 | S3;
1788 Объявляет — const T D = Dot11*Dot22 - Dot12*Dot12;
1790 Объявляет — T D1 = D;
1791 Объявляет — T D2 = D;
1793 Объявляет — T N1;
1794 Объявляет — T N2;
1796 Если (bLinesAreNearlyParallel || D < UE_KINDA_SMALL_NUMBER)
1799   Записывает в N1 значение 0.f
1800   Записывает в D1 значение 1.f
1801   Записывает в N2 значение Dot23
1802   Записывает в D2 значение Dot22
1804 Иначе
1807   Записывает в N1 значение (Dot12*Dot23 - Dot22*Dot13)
1808   Записывает в N2 значение (Dot11*Dot23 - Dot12*Dot13)
1810   Если (N1 < 0.f)
1813     Записывает в N1 значение 0.f
1814     Записывает в N2 значение Dot23
1815     Записывает в D2 значение Dot22
1817   Иначе
1817     Если (N1 > D1)
1820       Записывает в N1 значение D1
1821       Записывает в N2 значение Dot23 + Dot12
1822       Записывает в D2 значение Dot22
1826 Если (N2 < 0.f)
1829   Записывает в N2 значение 0.f
1832   Если (-Dot13 < 0.f)
1834     Записывает в N1 значение 0.f
1836   Иначе
1836     Если (-Dot13 > Dot11)
1838       Записывает в N1 значение D1
1840     Иначе
1842       Записывает в N1 значение -Dot13
1843       Записывает в D1 значение Dot11
1846 Иначе
1846   Если (N2 > D2)
1849     Записывает в N2 значение D2
1852     Если ((-Dot13 + Dot12) < 0.f)
1854       Записывает в N1 значение 0.f
1856     Иначе
1856       Если ((-Dot13 + Dot12) > Dot11)
1858         Записывает в N1 значение D1
1860       Иначе
1862         Записывает в N1 значение (-Dot13 + Dot12)
1863         Записывает в D1 значение Dot11
1868 Объявляет — const T T1 = (FMath::Abs(N1) < UE_KINDA_SMALL_NUMBER ? 0.f : N1 / D1);
1869 Объявляет — const T T2 = (FMath::Abs(N2) < UE_KINDA_SMALL_NUMBER ? 0.f : N2 / D2);
1872 Записывает в OutP1 значение A1 + T1 * S1
1873 Записывает в OutP2 значение A2 + T2 * S2
```

<a id="sym-1197413"></a>

## FMath::SegmentDistToSegmentSafe

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1878 · function

```
void FMath::SegmentDistToSegmentSafe(UE::Math::TVector<T> A1,UE::Math::TVector<T> B1,UE::Math::TVector<T> A2,UE::Math::TVector<T> B2,UE::Math::TVector<T> & OutP1,UE::Math::TVector<T> & OutP2)
```

AST · строки 1878–1915

```
1880 Операция — using VectorType = UE::Math::TVector<T>;
1882 Объявляет — SegmentDistToSegment_Solver<T> Solver(A1, B1, A2, B2);
1884 Объявляет — const VectorType S1_norm = Solver.S1.GetSafeNormal();
1885 Объявляет — const VectorType S2_norm = Solver.S2.GetSafeNormal();
1887 Объявляет — const bool bS1IsPoint = S1_norm.IsZero();
1888 Объявляет — const bool bS2IsPoint = S2_norm.IsZero();
1890 Если (bS1IsPoint && bS2IsPoint)
1892   Записывает в OutP1 значение A1
1893   Записывает в OutP2 значение A2
1895 Иначе
1895   Если (bS2IsPoint)
1897     Записывает в OutP1 значение ClosestPointOnSegment(A2, A1, B1)
1898     Записывает в OutP2 значение A2
1900   Иначе
1900     Если (bS1IsPoint)
1902       Записывает в OutP1 значение A1
1903       Записывает в OutP2 значение ClosestPointOnSegment(A1, A2, B2)
1905     Иначе
1907       Объявляет — const T Dot11_norm = S1_norm | S1_norm;
1908       Объявляет — const T Dot22_norm = S2_norm | S2_norm;
1909       Объявляет — const T Dot12_norm = S1_norm | S2_norm;
1910       Объявляет — const T D_norm = Dot11_norm * Dot22_norm - Dot12_norm * Dot12_norm;
1912       Записывает в Solver.bLinesAreNearlyParallel значение D_norm < UE_KINDA_SMALL_NUMBER
1913       Вызывает Solver.Solve(OutP1, OutP2)
```

<a id="sym-1197414"></a>

## FMath::SegmentDistToSegment

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1917 · function

```
void FMath::SegmentDistToSegment(FVector A1,FVector B1,FVector A2,FVector B2,FVector & OutP1,FVector & OutP2)
```

AST · строки 1917–1920

```
1919 Вызывает SegmentDistToSegment_Solver(A1, B1, A2, B2).Solve(OutP1, OutP2)
```

<a id="sym-1197415"></a>

## FMath::GetTForSegmentPlaneIntersect

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1922 · function

```
float FMath::GetTForSegmentPlaneIntersect(const FVector & StartPoint,const FVector & EndPoint,const FPlane & Plane)
```

AST · строки 1922–1925

```
1924 Возвращает float(( Plane.W - (StartPoint|Plane) ) / ( (EndPoint - StartPoint)|Plane))
```

<a id="sym-1197416"></a>

## FMath::SegmentPlaneIntersection

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1927 · function

```
bool FMath::SegmentPlaneIntersection(const FVector & StartPoint,const FVector & EndPoint,const FPlane & Plane,FVector & out_IntersectionPoint)
```

AST · строки 1927–1937

```
1929 Объявляет — FVector::FReal T = FMath::GetTForSegmentPlaneIntersect(StartPoint, EndPoint, Plane);
1931 Если (T > -UE_KINDA_SMALL_NUMBER && T < 1.f + UE_KINDA_SMALL_NUMBER)
1933   Записывает в out_IntersectionPoint значение StartPoint + T * (EndPoint - StartPoint)
1934   Возвращает true
1936 Возвращает false
```

<a id="sym-1197417"></a>

## FMath::SegmentTriangleIntersection

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1939 · function

```
bool FMath::SegmentTriangleIntersection(const FVector & StartPoint,const FVector & EndPoint,const FVector & A,const FVector & B,const FVector & C,FVector & OutIntersectPoint,FVector & OutTriangleNormal)
```

AST · строки 1939–1970

```
1941 Объявляет — FVector Edge1(B - A);
1942 Вызывает Edge1.Normalize()
1943 Объявляет — FVector Edge2(C - A);
1944 Вызывает Edge2.Normalize()
1945 Объявляет — FVector TriNormal = Edge2 ^ Edge1;
1946 Если (!TriNormal.Normalize())
1948   Возвращает false
1951 Объявляет — bool bCollide = FMath::SegmentPlaneIntersection(StartPoint, EndPoint, FPlane(A, TriNormal), OutIntersectPoint);
1952 Если (!bCollide)
1954   Возвращает false
1958 Объявляет — FVector BaryCentric;
1959 Если (!FMath::ComputeBarycentricTri(OutIntersectPoint, A, B, C, BaryCentric))
1961   Возвращает false
1964 Если (BaryCentric.X >= 0.0f && BaryCentric.Y >= 0.0f && BaryCentric.Z >= 0.0f)
1966   Записывает в OutTriangleNormal значение TriNormal
1967   Возвращает true
1969 Возвращает false
```

<a id="sym-1197418"></a>

## FMath::SegmentIntersection2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1972 · function

```
bool FMath::SegmentIntersection2D(const FVector & SegmentStartA,const FVector & SegmentEndA,const FVector & SegmentStartB,const FVector & SegmentEndB,FVector & out_IntersectionPoint)
```

AST · строки 1972–1990

```
1974 Объявляет — const FVector VectorA = SegmentEndA - SegmentStartA;
1975 Объявляет — const FVector VectorB = SegmentEndB - SegmentStartB;
1977 Объявляет — const FVector::FReal S = (-VectorA.Y * (SegmentStartA.X - SegmentStartB.X) + VectorA.X * (SegmentStartA.Y - SegmentStartB.Y)) / (-VectorB.X * VectorA.Y + VectorA.X * VectorB.Y);
1978 Объявляет — const FVector::FReal T = (VectorB.X * (SegmentStartA.Y - SegmentStartB.Y) - VectorB.Y * (SegmentStartA.X - SegmentStartB.X)) / (-VectorB.X * VectorA.Y + VectorA.X * VectorB.Y);
1980 Объявляет — const bool bIntersects = (S >= 0 && S <= 1 && T >= 0 && T <= 1);
1982 Если (bIntersects)
1984   Записывает в out_IntersectionPoint.X значение SegmentStartA.X + (T * VectorA.X)
1985   Записывает в out_IntersectionPoint.Y значение SegmentStartA.Y + (T * VectorA.Y)
1986   Записывает в out_IntersectionPoint.Z значение SegmentStartA.Z + (T * VectorA.Z)
1989 Возвращает bIntersects
```

<a id="sym-1197419"></a>

## ComputeProjectedSphereShaft

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 1997 · function

```
bool ComputeProjectedSphereShaft(FVector::FReal LightX,FVector::FReal LightZ,FVector::FReal Radius,const FMatrix & ProjMatrix,const FVector & Axis,FVector::FReal AxisSign,int32 & InOutMinX,int32 & InOutMaxX)
```

AST · строки 1997–2061

```
2008 Объявляет — FVector::FReal ViewX = (FVector::FReal)InOutMinX;
2009 Объявляет — FVector::FReal ViewSizeX = (FVector::FReal)(InOutMaxX - InOutMinX);
2012 Объявляет — FVector::FReal Discriminant = (FMath::Square(LightX) - FMath::Square(Radius) + FMath::Square(LightZ)) * FMath::Square(LightZ);
2013 Если (Discriminant >= 0)
2015   Объявляет — FVector::FReal SqrtDiscriminant = FMath::Sqrt(Discriminant);
2016   Объявляет — FVector::FReal InvLightSquare = 1.0f / (FMath::Square(LightX) + FMath::Square(LightZ));
2018   Объявляет — FVector::FReal Nxa = (Radius * LightX - SqrtDiscriminant) * InvLightSquare;
2019   Объявляет — FVector::FReal Nxb = (Radius * LightX + SqrtDiscriminant) * InvLightSquare;
2020   Объявляет — FVector::FReal Nza = (Radius - Nxa * LightX) / LightZ;
2021   Объявляет — FVector::FReal Nzb = (Radius - Nxb * LightX) / LightZ;
2022   Объявляет — FVector::FReal Pza = LightZ - Radius * Nza;
2023   Объявляет — FVector::FReal Pzb = LightZ - Radius * Nzb;
2025   Операция — using FVec4Real = decltype(FVector4::X);
2028   Если (Pza > 0)
2030     Объявляет — FVector::FReal Pxa = -Pza * Nza / Nxa;
2031     Объявляет — FVector4 P = ProjMatrix.TransformFVector4(FVector4(FVec4Real(Axis.X * Pxa),FVec4Real(Axis.Y * Pxa),FVec4Real(Pza),1));
2032     Объявляет — FVector::FReal X = (Dot3(P,Axis) / P.W + 1.0f * AxisSign) / 2.0f * AxisSign;
2033     Если ((Nxa < FVector::FReal{0}) ^ (AxisSign < FVector::FReal{0}))
2035       Записывает в InOutMaxX значение FMath::Min(FMath::CeilToInt32(ViewSizeX * X + ViewX),InOutMaxX)
2037     Иначе
2039       Записывает в InOutMinX значение FMath::Max(FMath::FloorToInt32(ViewSizeX * X + ViewX),InOutMinX)
2044   Если (Pzb > 0)
2046     Объявляет — FVector::FReal Pxb = -Pzb * Nzb / Nxb;
2047     Объявляет — FVector4 P = ProjMatrix.TransformFVector4(FVector4(FVec4Real(Axis.X * Pxb), FVec4Real(Axis.Y * Pxb),FVec4Real(Pzb),1));
2048     Объявляет — FVector::FReal X = (Dot3(P,Axis) / P.W + 1.0f * AxisSign) / 2.0f * AxisSign;
2049     Если ((Nxb < FVector::FReal{0}) ^ (AxisSign < FVector::FReal{0}))
2051       Записывает в InOutMaxX значение FMath::Min(FMath::CeilToInt32(ViewSizeX * X + ViewX),InOutMaxX)
2053     Иначе
2055       Записывает в InOutMinX значение FMath::Max(FMath::FloorToInt32(ViewSizeX * X + ViewX),InOutMinX)
2060 Возвращает InOutMinX < InOutMaxX
```

<a id="sym-1197420"></a>

## FMath::ComputeProjectedSphereScissorRect

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2063 · function

```
uint32 FMath::ComputeProjectedSphereScissorRect(FIntRect & InOutScissorRect,FVector SphereOrigin,float Radius,FVector ViewOrigin,const FMatrix & ViewMatrix,const FMatrix & ProjMatrix)
```

AST · строки 2063–2102

```
2066 Если ((SphereOrigin - ViewOrigin).SizeSquared() > FMath::Square(Radius))
2068   Объявляет — FVector LightVector = ViewMatrix.TransformPosition(SphereOrigin);
2070   Если (!ComputeProjectedSphereShaft( LightVector.X, LightVector.Z, Radius, ProjMatrix, FVector(+1,0,0), +1, InOutScissorRect.Min.X, InOutScissorRect.Max.X))
2080     Возвращает 0
2083   Если (!ComputeProjectedSphereShaft( LightVector.Y, LightVector.Z, Radius, ProjMatrix, FVector(0,+1,0), -1, InOutScissorRect.Min.Y, InOutScissorRect.Max.Y))
2093     Возвращает 0
2096   Возвращает 1
2098 Иначе
2100   Возвращает 2
```

<a id="sym-1197421"></a>

## FMath::PlaneAABBRelativePosition

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2104 · function

```
int32 FMath::PlaneAABBRelativePosition(const FPlane & P,const FBox & AABB)
```

AST с фрагментами · строки 2104–2146

```
2107 Объявляет — FVector Vmin, Vmax;
2110 Объявляет — FVector::FReal* VminPtr = (FVector::FReal*)&Vmin;
2111 Объявляет — FVector::FReal* VmaxPtr = (FVector::FReal*)&Vmax;
2114 Объявляет — const FVector::FReal* RESTRICT AABBMinPtr = (const FVector::FReal*)&AABB.Min;
2115 Объявляет — const FVector::FReal* RESTRICT AABBMaxPtr = (const FVector::FReal*)&AABB.Max;
2116 Объявляет — const FPlane::FReal* RESTRICT PlanePtr = (const FPlane::FReal*)&P;
2118 Цикл — for(int32 Idx=0;Idx<3;++Idx)
2120   Если (PlanePtr[Idx] >= 0.f)
2122     Записывает в VminPtr[Idx] значение AABBMinPtr[Idx]
2123     Записывает в VmaxPtr[Idx] значение AABBMaxPtr[Idx]
2125   Иначе
2127     Записывает в VminPtr[Idx] значение AABBMaxPtr[Idx]
2128     Записывает в VmaxPtr[Idx] значение AABBMinPtr[Idx]
2133 Объявляет — FPlane::FReal dMax = P.PlaneDot(Vmax);
2134 Объявляет — FPlane::FReal dMin = P.PlaneDot(Vmin);
2137 Если (dMax < 0.f)
2139   Возвращает -1
2141 Иначе
2141   Если (dMin > 0.f)
2143     Возвращает 1
2145 Возвращает 0
```

<a id="sym-1197422"></a>

## FMath::PlaneAABBIntersection

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2148 · function

```
bool FMath::PlaneAABBIntersection(const FPlane & P,const FBox & AABB)
```

AST · строки 2148–2151

```
2150 Возвращает PlaneAABBRelativePosition(P, AABB) == 0
```

<a id="sym-1197423"></a>

## FMath::SphereConeIntersection

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2153 · function

```
bool FMath::SphereConeIntersection(const FVector & SphereCenter,float SphereRadius,const FVector & ConeAxis,float ConeAngleSin,float ConeAngleCos)
```

AST · строки 2153–2181

```
2162 Объявляет — FVector U = ConeAxis * (-SphereRadius / ConeAngleSin);
2163 Объявляет — FVector D = SphereCenter - U;
2164 Объявляет — FVector::FReal dsqr = D | D;
2165 Объявляет — FVector::FReal e = ConeAxis | D;
2167 Если (e > 0 && e * e >= dsqr * FMath::Square(ConeAngleCos))
2169   Записывает в dsqr значение SphereCenter |SphereCenter
2170   Записывает в e значение -ConeAxis | SphereCenter
2171   Если (e > 0 && e*e >= dsqr * FMath::Square(ConeAngleSin))
2173     Возвращает dsqr <= FMath::Square(SphereRadius)
2175   Иначе
2177     Возвращает true
2180 Возвращает false
```

<a id="sym-1197424"></a>

## FMath::ClosestPointOnTriangleToPoint

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2183 · function

```
FVector FMath::ClosestPointOnTriangleToPoint(const FVector & Point,const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 2183–2231

```
2186 Объявляет — const FVector BA = A - B;
2187 Объявляет — const FVector AC = C - A;
2188 Объявляет — const FVector CB = B - C;
2189 Объявляет — const FVector TriNormal = BA ^ CB;
2193 Объявляет — const FPlane Planes[3] = { FPlane(B, TriNormal ^ BA), FPlane(A, TriNormal ^ AC), FPlane(C, TriNormal ^ CB) };
2194 Объявляет — int32 PlaneHalfspaceBitmask = 0;
2197 Цикл — for (int32 i=0; i<3; i++)
2199   Если (Planes[i].PlaneDot(Point) > 0.0f)
2201     Обновляет PlaneHalfspaceBitmask операцией |= с (1 << i)
2205 Объявляет — FVector Result(Point.X, Point.Y, Point.Z);
2206 Выбор ветви — switch (PlaneHalfspaceBitmask)
2208   Ветка 0
2209     Возвращает FVector::PointPlaneProject(Point, A, B, C)
2210   Ветка 1
2211     Записывает в Result значение FMath::ClosestPointOnSegment(Point, B, A)
2212     Выходит из ближайшего цикла или switch — break;
2213   Ветка 2
2214     Записывает в Result значение FMath::ClosestPointOnSegment(Point, A, C)
2215     Выходит из ближайшего цикла или switch — break;
2216   Ветка 3
2217     Возвращает A
2218   Ветка 4
2219     Записывает в Result значение FMath::ClosestPointOnSegment(Point, B, C)
2220     Выходит из ближайшего цикла или switch — break;
2221   Ветка 5
2222     Возвращает B
2223   Ветка 6
2224     Возвращает C
2225   Ветка default
2226     Вызывает UE_LOGF(LogUnrealMath, Log, "Impossible result in FMath::ClosestPointOnTriangleToPoint")
2227     Выходит из ближайшего цикла или switch — break;
2230 Возвращает Result
```

<a id="sym-1197425"></a>

## FMath::GetBaryCentric2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2233 · function

```
FVector FMath::GetBaryCentric2D(const FVector & Point,const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 2233–2239

```
2235 Объявляет — FVector::FReal a = ((B.Y-C.Y)*(Point.X-C.X) + (C.X-B.X)*(Point.Y-C.Y)) / ((B.Y-C.Y)*(A.X-C.X) + (C.X-B.X)*(A.Y-C.Y));
2236 Объявляет — FVector::FReal b = ((C.Y-A.Y)*(Point.X-C.X) + (A.X-C.X)*(Point.Y-C.Y)) / ((B.Y-C.Y)*(A.X-C.X) + (C.X-B.X)*(A.Y-C.Y));
2238 Возвращает FVector(a, b, 1.0f - a - b)
```

<a id="sym-1197426"></a>

## FMath::GetBaryCentric2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2241 · function

```
FVector FMath::GetBaryCentric2D(const FVector2D & Point,const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 2241–2247

```
2243 Объявляет — FVector2D::FReal a = ((B.Y - C.Y) * (Point.X - C.X) + (C.X - B.X) * (Point.Y - C.Y)) / ((B.Y - C.Y) * (A.X - C.X) + (C.X - B.X) * (A.Y - C.Y));
2244 Объявляет — FVector2D::FReal b = ((C.Y - A.Y) * (Point.X - C.X) + (A.X - C.X) * (Point.Y - C.Y)) / ((B.Y - C.Y) * (A.X - C.X) + (C.X - B.X) * (A.Y - C.Y));
2246 Возвращает FVector(a, b, 1.0f - a - b)
```

<a id="sym-1197427"></a>

## FMath::ComputeBarycentricTri

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2249 · function

```
bool FMath::ComputeBarycentricTri(const FVector & Point,const FVector & A,const FVector & B,const FVector & C,FVector & OutBarycentric,double Tolerance)
```

AST · строки 2249–2281

```
2252 Вызывает checkSlow(Tolerance >= 0)
2255 Объявляет — const FVector TriNorm = (B-A) ^ (C-A);
2258 Объявляет — const FVector::FReal TriNormSizeSquared = TriNorm.SizeSquared();
2259 Если (TriNormSizeSquared <= Tolerance)
2261   Возвращает false
2265 Объявляет — const FVector::FReal AreaABCInv = FMath::InvSqrt(TriNormSizeSquared);
2268 Объявляет — const FVector N = TriNorm * AreaABCInv;
2271 Объявляет — const FVector::FReal AreaPBC = N | ((B-Point) ^ (C-Point));
2272 Записывает в OutBarycentric.X значение AreaPBC * AreaABCInv
2275 Объявляет — const FVector::FReal AreaPCA = N | ((C-Point) ^ (A-Point));
2276 Записывает в OutBarycentric.Y значение AreaPCA * AreaABCInv
2279 Записывает в OutBarycentric.Z значение 1.0 - OutBarycentric.X - OutBarycentric.Y
2280 Возвращает true
```

<a id="sym-1197428"></a>

## FMath::ComputeBaryCentric2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2283 · function

```
FVector FMath::ComputeBaryCentric2D(const FVector & Point,const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 2283–2291

```
2285 Объявляет — FVector ToRet(0, 0, 0);
2286 Если (!ComputeBarycentricTri(Point, A, B, C, ToRet, UE_DOUBLE_SMALL_NUMBER))
2288   Вызывает UE_LOGF(LogUnrealMath, Warning, "Small triangle detected in FMath::ComputeBaryCentric2D(); can't compute valid barycentric coordinate.")
2290 Возвращает ToRet
```

<a id="sym-1197429"></a>

## FMath::ComputeBaryCentric3D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2293 · function

```
FVector4 FMath::ComputeBaryCentric3D(const FVector & Point,const FVector & A,const FVector & B,const FVector & C,const FVector & D)
```

AST · строки 2293–2318

```
2298 Объявляет — const FVector B1 = (B-A);
2299 Объявляет — const FVector B2 = (C-A);
2300 Объявляет — const FVector B3 = (D-A);
2303 Вызывает check( FMath::Abs(B1 | (B2 ^ B3)) > UE_SMALL_NUMBER && "Coplanar points in FMath::ComputeBaryCentric3D()")
2306 Объявляет — const FVector V = (Point - A);
2309 Объявляет — const FMatrix SolvMat(B1, B2, B3, FVector::ZeroVector);
2313 Объявляет — const FMatrix InvSolvMat = SolvMat.Inverse();
2314 Объявляет — const FPlane BaryCoords = (FPlane)InvSolvMat.TransformVector(V);
2317 Возвращает FVector4(1.0f - BaryCoords.X - BaryCoords.Y - BaryCoords.Z, BaryCoords.X, BaryCoords.Y, BaryCoords.Z)
```

<a id="sym-1197430"></a>

## FMath::ClosestPointOnTetrahedronToPoint

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2320 · function

```
FVector FMath::ClosestPointOnTetrahedronToPoint(const FVector & Point,const FVector & A,const FVector & B,const FVector & C,const FVector & D)
```

AST · строки 2320–2405

```
2323 Вызывает check(FMath::Abs((C-A) | ((B-A)^(D-C))) > 0.0001f && "Coplanar points in FMath::ComputeBaryCentric3D()")
2336 Объявляет — FVector Pt1(A),Pt2(B),Pt3(C),Pt4(D);
2337 Объявляет — const FPlane ABC(A,B,C);
2338 Если (ABC.PlaneDot(D) < 0.0f)
2341   Записывает в Pt3 значение D
2342   Записывает в Pt4 значение C
2346 Объявляет — const FPlane Planes[4] = {FPlane(Pt4,Pt3,Pt1), FPlane(Pt4,Pt2,Pt3), FPlane(Pt4,Pt1,Pt2), FPlane(Pt1,Pt3,Pt2)};
2349 Объявляет — int32 PlaneHalfspaceBitmask = 0;
2350 Цикл — for (int32 i=0; i<4; i++)
2352   Если (Planes[i].PlaneDot(Point) > 0.0f)
2354     Обновляет PlaneHalfspaceBitmask операцией |= с (1 << i)
2359 Объявляет — FVector Result(Point.X, Point.Y, Point.Z);
2360 Выбор ветви — switch (PlaneHalfspaceBitmask)
2362   Ветка 0
2364     Выходит из ближайшего цикла или switch — break;
2365   Ветка 1
2366     Возвращает FMath::ClosestPointOnTriangleToPoint(Point, Pt4, Pt3, Pt1)
2367   Ветка 2
2368     Возвращает FMath::ClosestPointOnTriangleToPoint(Point, Pt4, Pt2, Pt3)
2369   Ветка 3
2370     Записывает в Result значение FMath::ClosestPointOnSegment(Point, Pt4, Pt3)
2371     Выходит из ближайшего цикла или switch — break;
2372   Ветка 4
2373     Возвращает FMath::ClosestPointOnTriangleToPoint(Point, Pt4, Pt1, Pt2)
2374   Ветка 5
2375     Записывает в Result значение FMath::ClosestPointOnSegment(Point, Pt4, Pt1)
2376     Выходит из ближайшего цикла или switch — break;
2377   Ветка 6
2378     Записывает в Result значение FMath::ClosestPointOnSegment(Point, Pt4, Pt2)
2379     Выходит из ближайшего цикла или switch — break;
2380   Ветка 7
2381     Возвращает Pt4
2382   Ветка 8
2383     Возвращает FMath::ClosestPointOnTriangleToPoint(Point, Pt1, Pt3, Pt2)
2384   Ветка 9
2385     Записывает в Result значение FMath::ClosestPointOnSegment(Point, Pt1, Pt3)
2386     Выходит из ближайшего цикла или switch — break;
2387   Ветка 10
2388     Записывает в Result значение FMath::ClosestPointOnSegment(Point, Pt2, Pt3)
2389     Выходит из ближайшего цикла или switch — break;
2390   Ветка 11
2391     Возвращает Pt3
2392   Ветка 12
2393     Записывает в Result значение FMath::ClosestPointOnSegment(Point, Pt2, Pt1)
2394     Выходит из ближайшего цикла или switch — break;
2395   Ветка 13
2396     Возвращает Pt1
2397   Ветка 14
2398     Возвращает Pt2
2399   Ветка default
2400     Вызывает UE_LOGF(LogUnrealMath, Log, "FMath::ClosestPointOnTetrahedronToPoint() : impossible result")
2401     Выходит из ближайшего цикла или switch — break;
2404 Возвращает Result
```

<a id="sym-1197431"></a>

## FMath::SphereDistToLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2407 · function

```
void FMath::SphereDistToLine(FVector SphereOrigin,float SphereRadius,FVector LineOrigin,FVector NormalizedLineDir,FVector & OutClosestPoint)
```

AST · строки 2407–2432

```
2411 Объявляет — const FVector LineOriginToSphereOrigin = SphereOrigin - LineOrigin;
2412 Объявляет — const FVector::FReal B = -2.f * (NormalizedLineDir | LineOriginToSphereOrigin);
2413 Объявляет — const FVector::FReal C = LineOriginToSphereOrigin.SizeSquared() - FMath::Square(SphereRadius);
2414 Объявляет — const FVector::FReal D = FMath::Square(B) - 4.f * C;
2416 Если ( D <= UE_KINDA_SMALL_NUMBER )
2419   Объявляет — const FVector PointOnLine = LineOrigin + ( -B * 0.5f ) * NormalizedLineDir;
2420   Записывает в OutClosestPoint значение SphereOrigin + (PointOnLine - SphereOrigin).GetSafeNormal() * SphereRadius
2422 Иначе
2425   Объявляет — const FVector::FReal E = FMath::Sqrt(D);
2426   Объявляет — const FVector::FReal T1 = (-B + E) * 0.5f;
2427   Объявляет — const FVector::FReal T2 = (-B - E) * 0.5f;
2428   Объявляет — const FVector::FReal T = FMath::Abs( T1 ) == FMath::Abs( T2 ) ? FMath::Abs( T1 ) : FMath::Abs( T1 ) < FMath::Abs( T2 ) ? T1 : T2;
2430   Записывает в OutClosestPoint значение LineOrigin + T * NormalizedLineDir
```

<a id="sym-1197432"></a>

## FMath::GetDistanceWithinConeSegment

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2434 · function

```
bool FMath::GetDistanceWithinConeSegment(FVector Point,FVector ConeStartPoint,FVector ConeLine,float RadiusAtStart,float RadiusAtEnd,float & PercentageOut)
```

AST · строки 2434–2468

```
2436 Вызывает check(RadiusAtStart >= 0.0f && RadiusAtEnd >= 0.0f && ConeLine.SizeSquared() > 0)
2440 Объявляет — FVector PointOnCone;
2442 Объявляет — const FVector::FReal Distance = FMath::PointDistToLine(Point, ConeLine, ConeStartPoint, PointOnCone);
2444 Записывает в PercentageOut значение 0.0
2446 Объявляет — const FVector VectToStart = ConeStartPoint - PointOnCone;
2447 Объявляет — const FVector VectToEnd = (ConeStartPoint + ConeLine) - PointOnCone;
2449 Объявляет — const FVector::FReal ConeLengthSqr = ConeLine.SizeSquared();
2450 Объявляет — const FVector::FReal DistToStartSqr = VectToStart.SizeSquared();
2451 Объявляет — const FVector::FReal DistToEndSqr = VectToEnd.SizeSquared();
2453 Если (DistToStartSqr > ConeLengthSqr || DistToEndSqr > ConeLengthSqr)
2456   Возвращает false
2459 Объявляет — const FVector::FReal PercentAlongCone = FMath::Sqrt(DistToStartSqr) / FMath::Sqrt(ConeLengthSqr);
2460 Объявляет — const FVector::FReal RadiusAtPoint = RadiusAtStart + ((RadiusAtEnd - RadiusAtStart) * PercentAlongCone);
2462 Если (Distance > RadiusAtPoint)
2463   Возвращает false
2465 Записывает в PercentageOut значение RadiusAtPoint > 0.0f ? float((RadiusAtPoint - Distance) / RadiusAtPoint) : 1.0f
2467 Возвращает true
```

<a id="sym-1197433"></a>

## FMath::PointsAreCoplanar

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2470 · function

```
bool FMath::PointsAreCoplanar(const TArray<FVector> & Points,const float Tolerance)
```

AST · строки 2470–2492

```
2473 Если (Points.Num() < 4)
2475   Возвращает true
2479 Объявляет — const FVector Normal = FVector::CrossProduct(Points[2] - Points[0], Points[1] - Points[0]).GetSafeNormal();
2481 Объявляет — const int32 Total = Points.Num();
2482 Цикл — for (int32 v = 3; v < Total; v++)
2485   Если (FMath::Abs(FVector::PointPlaneDist(Points[v], Points[0], Normal)) > Tolerance)
2487     Возвращает false
2491 Возвращает true
```

<a id="sym-1197434"></a>

## FMath::GetDotDistance

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2494 · function

```
bool FMath::GetDotDistance(FVector2D & OutDotDist,const FVector & Direction,const FVector & AxisX,const FVector & AxisY,const FVector & AxisZ)
```

AST · строки 2494–2517

```
2503 Объявляет — const FVector NormalDir = Direction.GetSafeNormal();
2506 Объявляет — const FVector NoZProjDir = (NormalDir - (NormalDir | AxisZ) * AxisZ).GetSafeNormal();
2509 Объявляет — const FVector::FReal AzimuthSign = ( (NoZProjDir | AxisY) < 0.f ) ? -1.f : 1.f;
2511 Операция — using FVec2Real = decltype(FVector2D::X);
2512 Записывает в OutDotDist.Y значение FVec2Real(NormalDir | AxisZ)
2513 Объявляет — const FVector::FReal DirDotX = NoZProjDir | AxisX;
2514 Записывает в OutDotDist.X значение FVec2Real(AzimuthSign * FMath::Abs(DirDotX))
2516 Возвращает (DirDotX >= 0.f )
```

<a id="sym-1197435"></a>

## FMath::GetAzimuthAndElevation

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2519 · function

```
FVector2D FMath::GetAzimuthAndElevation(const FVector & Direction,const FVector & AxisX,const FVector & AxisY,const FVector & AxisZ)
```

AST · строки 2519–2538

```
2527 Объявляет — const FVector NormalDir = Direction.GetSafeNormal();
2529 Объявляет — const FVector NoZProjDir = (NormalDir - (NormalDir | AxisZ) * AxisZ).GetSafeNormal();
2531 Объявляет — const FVector::FReal AzimuthSign = ((NoZProjDir | AxisY) < 0.f) ? -1.f : 1.f;
2532 Объявляет — const FVector::FReal ElevationSin = NormalDir | AxisZ;
2533 Объявляет — const FVector::FReal AzimuthCos = NoZProjDir | AxisX;
2536 Операция — using FVec2Real = decltype(FVector2D::X);
2537 Возвращает FVector2D(FVec2Real(FMath::Acos(AzimuthCos) * AzimuthSign), (FVec2Real)FMath::Asin(ElevationSin))
```

<a id="sym-1197436"></a>

## FMath::VInterpNormalRotationTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2540 · function

```
FVector FMath::VInterpNormalRotationTo(const FVector & Current,const FVector & Target,float DeltaTime,float RotationSpeedDegrees)
```

AST · строки 2540–2560

```
2543 Объявляет — FQuat DeltaQuat = FQuat::FindBetween(Current, Target);
2546 Объявляет — FVector DeltaAxis(0.f);
2547 Объявляет — FQuat::FReal DeltaAngle = 0.f;
2548 Вызывает DeltaQuat.ToAxisAndAngle(DeltaAxis, DeltaAngle)
2551 Объявляет — const float RotationStepRadians = RotationSpeedDegrees * (UE_PI / 180) * DeltaTime;
2553 Если ( FMath::Abs(DeltaAngle) > RotationStepRadians )
2555   Записывает в DeltaAngle значение FMath::Clamp<FQuat::FReal>(DeltaAngle, -RotationStepRadians, RotationStepRadians)
2556   Записывает в DeltaQuat значение FQuat(DeltaAxis, DeltaAngle)
2557   Возвращает DeltaQuat.RotateVector(Current)
2559 Возвращает Target
```

<a id="sym-1197437"></a>

## FMath::VInterpConstantTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2562 · function

```
FVector FMath::VInterpConstantTo(const FVector & Current,const FVector & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 2562–2582

```
2564 Объявляет — const FVector Delta = Target - Current;
2565 Объявляет — const FVector::FReal DeltaM = Delta.Size();
2566 Объявляет — const FVector::FReal MaxStep = InterpSpeed * DeltaTime;
2568 Если ( DeltaM > MaxStep )
2570   Если ( MaxStep > 0.f )
2572     Объявляет — const FVector DeltaN = Delta / DeltaM;
2573     Возвращает Current + DeltaN * MaxStep
2575   Иначе
2577     Возвращает Current
2581 Возвращает Target
```

<a id="sym-1197438"></a>

## FMath::VInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2584 · function

```
FVector FMath::VInterpTo(const FVector & Current,const FVector & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 2584–2605

```
2587 Если ( InterpSpeed <= 0.f )
2589   Возвращает Target
2593 Объявляет — const FVector Dist = Target - Current;
2596 Если ( Dist.SizeSquared() < UE_KINDA_SMALL_NUMBER )
2598   Возвращает Target
2602 Объявляет — const FVector DeltaMove = Dist * FMath::Clamp<float>(DeltaTime * InterpSpeed, 0.f, 1.f);
2604 Возвращает Current + DeltaMove
```

<a id="sym-1197439"></a>

## FMath::Vector2DInterpConstantTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2607 · function

```
FVector2D FMath::Vector2DInterpConstantTo(const FVector2D & Current,const FVector2D & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 2607–2627

```
2609 Объявляет — const FVector2D Delta = Target - Current;
2610 Объявляет — const FVector2D::FReal DeltaM = Delta.Size();
2611 Объявляет — const float MaxStep = InterpSpeed * DeltaTime;
2613 Если ( DeltaM > MaxStep )
2615   Если ( MaxStep > 0.f )
2617     Объявляет — const FVector2D DeltaN = Delta / DeltaM;
2618     Возвращает Current + DeltaN * MaxStep
2620   Иначе
2622     Возвращает Current
2626 Возвращает Target
```

<a id="sym-1197440"></a>

## FMath::Vector2DInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2630 · function

```
UE::Math::TVector2<T> FMath::Vector2DInterpTo(const UE::Math::TVector2<T> & Current,const UE::Math::TVector2<T> & Target,float DeltaTime,float InterpSpeed)
```

Границы Ctags · строки 2630–2645

```
2632 Если ( InterpSpeed <= 0.f )
2634   Возвращает Target
2637 Объявляет — const UE::Math::TVector2<T> Dist = Target - Current;
2638 Если ( Dist.SizeSquared() < static_cast<typename UE::Math::TVector2<T>::FReal>(UE_KINDA_SMALL_NUMBER) )
2640   Возвращает Target
2643 Объявляет — const UE::Math::TVector2<T> DeltaMove = Dist * static_cast<typename UE::Math::TVector2<T>::FReal>(FMath::Clamp(DeltaTime * InterpSpeed, 0.f, 1.f));
2644 Возвращает Current + DeltaMove
```

<a id="sym-1197441"></a>

## FMath::RInterpConstantTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2647 · function

```
FRotator FMath::RInterpConstantTo(const FRotator & Current,const FRotator & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 2647–2669

```
2650 Если ( DeltaTime == 0.f || Current == Target )
2652   Возвращает Current
2656 Если ( InterpSpeed <= 0.f )
2658   Возвращает Target
2661 Объявляет — const float DeltaInterpSpeed = InterpSpeed * DeltaTime;
2663 Объявляет — const FRotator DeltaMove = (Target - Current).GetNormalized();
2664 Объявляет — FRotator Result = Current;
2665 Обновляет Result.Pitch операцией += с FMath::Clamp(DeltaMove.Pitch, -DeltaInterpSpeed, DeltaInterpSpeed)
2666 Обновляет Result.Yaw операцией += с FMath::Clamp(DeltaMove.Yaw, -DeltaInterpSpeed, DeltaInterpSpeed)
2667 Обновляет Result.Roll операцией += с FMath::Clamp(DeltaMove.Roll, -DeltaInterpSpeed, DeltaInterpSpeed)
2668 Возвращает Result.GetNormalized()
```

<a id="sym-1197442"></a>

## FMath::RInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2671 · function

```
FRotator FMath::RInterpTo(const FRotator & Current,const FRotator & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 2671–2698

```
2674 Если ( DeltaTime == 0.f || Current == Target )
2676   Возвращает Current
2680 Если ( InterpSpeed <= 0.f )
2682   Возвращает Target
2685 Объявляет — const float DeltaInterpSpeed = InterpSpeed * DeltaTime;
2687 Объявляет — const FRotator Delta = (Target - Current).GetNormalized();
2690 Если (Delta.IsNearlyZero())
2692   Возвращает Target
2696 Объявляет — const FRotator DeltaMove = Delta * FMath::Clamp<float>(DeltaInterpSpeed, 0.f, 1.f);
2697 Возвращает (Current + DeltaMove).GetNormalized()
```

<a id="sym-1197443"></a>

## FMath::CInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2701 · function

```
FLinearColor FMath::CInterpTo(const FLinearColor & Current,const FLinearColor & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 2701–2722

```
2704 Если (InterpSpeed <= 0.f)
2706   Возвращает Target
2710 Объявляет — const float Dist = FLinearColor::Dist(Target, Current);
2713 Если (Dist < UE_KINDA_SMALL_NUMBER)
2715   Возвращает Target
2719 Объявляет — const FLinearColor DeltaMove = (Target - Current) * FMath::Clamp<float>(DeltaTime * InterpSpeed, 0.f, 1.f);
2721 Возвращает Current + DeltaMove
```

<a id="sym-1197444"></a>

## FMath::QInterpConstantTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2725 · function

```
UE::Math::TQuat<T> FMath::QInterpConstantTo(const UE::Math::TQuat<T> & Current,const UE::Math::TQuat<T> & Target,float DeltaTime,float InterpSpeed)
```

Границы Ctags · строки 2725–2744

```
2728 Если (InterpSpeed <= 0.f)
2730   Возвращает Target
2734 Если (Current.Equals(Target))
2736   Возвращает Target
2739 Объявляет — float DeltaInterpSpeed = FMath::Clamp<float>(DeltaTime * InterpSpeed, 0.f, 1.f);
2740 Объявляет — float AngularDistance = FMath::Max<float>(UE_SMALL_NUMBER, (float)(Target.AngularDistance(Current)));
2741 Объявляет — float Alpha = FMath::Clamp<float>(DeltaInterpSpeed / AngularDistance, 0.f, 1.f);
2743 Возвращает UE::Math::TQuat<T>::Slerp(Current, Target, Alpha)
```

<a id="sym-1197445"></a>

## FMath::QInterpConstantTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2747 · prototype

```
UE::Math::TQuat FMath::QInterpConstantTo(const UE::Math::TQuat<float> & Current,const UE::Math::TQuat<float> & Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Instantiate for linker
```

<a id="sym-1197446"></a>

## FMath::QInterpConstantTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2748 · prototype

```
UE::Math::TQuat FMath::QInterpConstantTo(const UE::Math::TQuat<double> & Current,const UE::Math::TQuat<double> & Target,float DeltaTime,float InterpSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197447"></a>

## FMath::QInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2752 · function

```
UE::Math::TQuat<T> FMath::QInterpTo(const UE::Math::TQuat<T> & Current,const UE::Math::TQuat<T> & Target,float DeltaTime,float InterpSpeed)
```

Границы Ctags · строки 2752–2767

```
2755 Если (InterpSpeed <= 0.f)
2757   Возвращает Target
2761 Если (Current.Equals(Target))
2763   Возвращает Target
2766 Возвращает UE::Math::TQuat<T>::Slerp(Current, Target, FMath::Clamp<float>(InterpSpeed * DeltaTime, 0.f, 1.f))
```

<a id="sym-1197448"></a>

## FMath::QInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2770 · prototype

```
UE::Math::TQuat FMath::QInterpTo(const UE::Math::TQuat<float> & Current,const UE::Math::TQuat<float> & Target,float DeltaTime,float InterpSpeed)
```

Комментарий исходника

```
Instantiate for linker
```

<a id="sym-1197449"></a>

## FMath::QInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2771 · prototype

```
UE::Math::TQuat FMath::QInterpTo(const UE::Math::TQuat<double> & Current,const UE::Math::TQuat<double> & Target,float DeltaTime,float InterpSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197450"></a>

## ClampFloatTangent

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2774 · function

```
float ClampFloatTangent(float PrevPointVal,float PrevTime,float CurPointVal,float CurTime,float NextPointVal,float NextTime)
```

AST · строки 2774–2857

```
2776 Объявляет — const float PrevToNextTimeDiff = FMath::Max< float >( UE_KINDA_SMALL_NUMBER, NextTime - PrevTime );
2777 Объявляет — const float PrevToCurTimeDiff = FMath::Max< float >( UE_KINDA_SMALL_NUMBER, CurTime - PrevTime );
2778 Объявляет — const float CurToNextTimeDiff = FMath::Max< float >( UE_KINDA_SMALL_NUMBER, NextTime - CurTime );
2780 Объявляет — float OutTangentVal = 0.0f;
2782 Объявляет — const float PrevToNextHeightDiff = NextPointVal - PrevPointVal;
2783 Объявляет — const float PrevToCurHeightDiff = CurPointVal - PrevPointVal;
2784 Объявляет — const float CurToNextHeightDiff = NextPointVal - CurPointVal;
2787 Если ( ( PrevToCurHeightDiff >= 0.0f && CurToNextHeightDiff <= 0.0f ) || ( PrevToCurHeightDiff <= 0.0f && CurToNextHeightDiff >= 0.0f ) )
2791   Записывает в OutTangentVal значение 0.0f
2793 Иначе
2798   Объявляет — const float ClampThreshold = 0.333f;
2801   Объявляет — const float CurToNextTangent = CurToNextHeightDiff / CurToNextTimeDiff;
2802   Объявляет — const float PrevToCurTangent = PrevToCurHeightDiff / PrevToCurTimeDiff;
2803   Объявляет — const float PrevToNextTangent = PrevToNextHeightDiff / PrevToNextTimeDiff;
2806   Объявляет — const float UnclampedTangent = PrevToNextTangent;
2807   Объявляет — float ClampedTangent = UnclampedTangent;
2809   Объявляет — const float LowerClampThreshold = ClampThreshold;
2810   Объявляет — const float UpperClampThreshold = 1.0f - ClampThreshold;
2813   Объявляет — const float CurHeightAlpha = PrevToCurHeightDiff / PrevToNextHeightDiff;
2815   Если ( PrevToNextHeightDiff > 0.0f )
2817     Если ( CurHeightAlpha < LowerClampThreshold )
2820       Объявляет — const float ClampAlpha = 1.0f - CurHeightAlpha / ClampThreshold;
2821       Объявляет — const float LowerClamp = FMath::Lerp( PrevToNextTangent, PrevToCurTangent, ClampAlpha );
2822       Записывает в ClampedTangent значение FMath::Min( ClampedTangent, LowerClamp )
2825     Если ( CurHeightAlpha > UpperClampThreshold )
2828       Объявляет — const float ClampAlpha = ( CurHeightAlpha - UpperClampThreshold ) / ClampThreshold;
2829       Объявляет — const float UpperClamp = FMath::Lerp( PrevToNextTangent, CurToNextTangent, ClampAlpha );
2830       Записывает в ClampedTangent значение FMath::Min( ClampedTangent, UpperClamp )
2833   Иначе
2836     Если ( CurHeightAlpha < LowerClampThreshold )
2839       Объявляет — const float ClampAlpha = 1.0f - CurHeightAlpha / ClampThreshold;
2840       Объявляет — const float LowerClamp = FMath::Lerp( PrevToNextTangent, PrevToCurTangent, ClampAlpha );
2841       Записывает в ClampedTangent значение FMath::Max( ClampedTangent, LowerClamp )
2844     Если ( CurHeightAlpha > UpperClampThreshold )
2847       Объявляет — const float ClampAlpha = ( CurHeightAlpha - UpperClampThreshold ) / ClampThreshold;
2848       Объявляет — const float UpperClamp = FMath::Lerp( PrevToNextTangent, CurToNextTangent, ClampAlpha );
2849       Записывает в ClampedTangent значение FMath::Max( ClampedTangent, UpperClamp )
2853   Записывает в OutTangentVal значение ClampedTangent
2856 Возвращает OutTangentVal
```

<a id="sym-1197451"></a>

## FMath::VRandCone

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2859 · function

```
FVector FMath::VRandCone(FVector const & Dir,float ConeHalfAngleRad)
```

AST · строки 2859–2894

```
2861 Если (ConeHalfAngleRad > 0.f)
2863   Объявляет — float const RandU = FMath::FRand();
2864   Объявляет — float const RandV = FMath::FRand();
2868   Объявляет — float Theta = 2.f * UE_PI * RandU;
2869   Объявляет — float Phi = FMath::Acos((2.f * RandV) - 1.f);
2874   Записывает в Phi значение FMath::Fmod(Phi, ConeHalfAngleRad)
2877   Объявляет — FMatrix const DirMat = FRotationMatrix(Dir.Rotation());
2879   Объявляет — FVector const DirZ = DirMat.GetScaledAxis( EAxis::X );
2880   Объявляет — FVector const DirY = DirMat.GetScaledAxis( EAxis::Y );
2882   Объявляет — FVector Result = Dir.RotateAngleAxis(Phi * 180.f / UE_PI, DirY);
2883   Записывает в Result значение Result.RotateAngleAxis(Theta * 180.f / UE_PI, DirZ)
2886   Записывает в Result значение Result.GetSafeNormal()
2888   Возвращает Result
2890 Иначе
2892   Возвращает Dir.GetSafeNormal()
```

<a id="sym-1197452"></a>

## FMath::VRandCone

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2896 · function

```
FVector FMath::VRandCone(FVector const & Dir,float HorizontalConeHalfAngleRad,float VerticalConeHalfAngleRad)
```

AST · строки 2896–2936

```
2898 Если ( (VerticalConeHalfAngleRad > 0.f) && (HorizontalConeHalfAngleRad > 0.f) )
2900   Объявляет — float const RandU = FMath::FRand();
2901   Объявляет — float const RandV = FMath::FRand();
2905   Объявляет — float Theta = 2.f * UE_PI * RandU;
2906   Объявляет — float Phi = FMath::Acos((2.f * RandV) - 1.f);
2912   Объявляет — float ConeHalfAngleRad = FMath::Square(FMath::Cos(Theta) / VerticalConeHalfAngleRad) + FMath::Square(FMath::Sin(Theta) / HorizontalConeHalfAngleRad);
2913   Записывает в ConeHalfAngleRad значение FMath::Sqrt(1.f / ConeHalfAngleRad)
2916   Записывает в Phi значение FMath::Fmod(Phi, ConeHalfAngleRad)
2919   Объявляет — FMatrix const DirMat = FRotationMatrix(Dir.Rotation());
2921   Объявляет — FVector const DirZ = DirMat.GetScaledAxis( EAxis::X );
2922   Объявляет — FVector const DirY = DirMat.GetScaledAxis( EAxis::Y );
2924   Объявляет — FVector Result = Dir.RotateAngleAxis(Phi * 180.f / UE_PI, DirY);
2925   Записывает в Result значение Result.RotateAngleAxis(Theta * 180.f / UE_PI, DirZ)
2928   Записывает в Result значение Result.GetSafeNormal()
2930   Возвращает Result
2932 Иначе
2934   Возвращает Dir.GetSafeNormal()
```

<a id="sym-1197453"></a>

## FMath::RandPointInCircle

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2938 · function

```
FVector2D FMath::RandPointInCircle(float CircleRadius)
```

AST · строки 2938–2953

```
2940 Объявляет — FVector2D Point;
2941 Объявляет — FVector2D::FReal L;
2943 Тело цикла — do
2946   Записывает в Point.X значение FRand() * 2.f - 1.f
2947   Записывает в Point.Y значение FRand() * 2.f - 1.f
2948   Записывает в L значение Point.SizeSquared()
2943 Условие продолжения — (L > 1.0f)
2952 Возвращает Point * CircleRadius
```

<a id="sym-1197454"></a>

## FMath::RandPointInBox

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2955 · function

```
FVector FMath::RandPointInBox(const FBox & Box)
```

AST · строки 2955–2960

```
2957 Возвращает FVector( FRandRange(Box.Min.X, Box.Max.X), FRandRange(Box.Min.Y, Box.Max.Y), FRandRange(Box.Min.Z, Box.Max.Z) )
```

<a id="sym-1197455"></a>

## FMath::GetReflectionVector

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2962 · function

```
FVector FMath::GetReflectionVector(const FVector & Direction,const FVector & SurfaceNormal)
```

AST · строки 2962–2967

```
2964 Объявляет — FVector SafeNormal(SurfaceNormal.GetSafeNormal());
2966 Возвращает Direction - 2 * (Direction | SafeNormal) * SafeNormal
```

<a id="sym-1197456"></a>

## FMath::TruncateToHalfIfClose

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2969 · function

```
float FMath::TruncateToHalfIfClose(float F,float Tolerance)
```

AST · строки 2969–2981

```
2971 Объявляет — float ValueToFudgeIntegralPart = 0.0f;
2972 Объявляет — float ValueToFudgeFractionalPart = FMath::Modf(F, &ValueToFudgeIntegralPart);
2973 Если (F < 0.0f)
2975   Возвращает ValueToFudgeIntegralPart + (FMath::IsNearlyEqual(ValueToFudgeFractionalPart, -0.5f, Tolerance) ? -0.5f : ValueToFudgeFractionalPart)
2977 Иначе
2979   Возвращает ValueToFudgeIntegralPart + (FMath::IsNearlyEqual(ValueToFudgeFractionalPart, 0.5f, Tolerance) ? 0.5f : ValueToFudgeFractionalPart)
```

<a id="sym-1197457"></a>

## FMath::TruncateToHalfIfClose

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2983 · function

```
double FMath::TruncateToHalfIfClose(double F,double Tolerance)
```

AST · строки 2983–2995

```
2985 Объявляет — double ValueToFudgeIntegralPart = 0.0;
2986 Объявляет — double ValueToFudgeFractionalPart = FMath::Modf(F, &ValueToFudgeIntegralPart);
2987 Если (F < 0.0)
2989   Возвращает ValueToFudgeIntegralPart + (FMath::IsNearlyEqual(ValueToFudgeFractionalPart, -0.5, Tolerance) ? -0.5 : ValueToFudgeFractionalPart)
2991 Иначе
2993   Возвращает ValueToFudgeIntegralPart + (FMath::IsNearlyEqual(ValueToFudgeFractionalPart, 0.5, Tolerance) ? 0.5 : ValueToFudgeFractionalPart)
```

<a id="sym-1197458"></a>

## FMath::RoundHalfToEven

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 2997 · function

```
float FMath::RoundHalfToEven(float F)
```

AST · строки 2997–3013

```
2999 Записывает в F значение FMath::TruncateToHalfIfClose(F)
3001 Объявляет — const bool bIsNegative = F < 0.0f;
3002 Объявляет — const bool bValueIsEven = static_cast<uint32>(FloorToFloat(((bIsNegative) ? -F : F))) % 2 == 0;
3003 Если (bValueIsEven)
3006   Возвращает (bIsNegative) ? FloorToFloat(F + 0.5f) : CeilToFloat(F - 0.5f)
3008 Иначе
3011   Возвращает (bIsNegative) ? CeilToFloat(F - 0.5f) : FloorToFloat(F + 0.5f)
```

<a id="sym-1197459"></a>

## FMath::RoundHalfToEven

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3015 · function

```
double FMath::RoundHalfToEven(double F)
```

AST · строки 3015–3031

```
3017 Записывает в F значение FMath::TruncateToHalfIfClose(F)
3019 Объявляет — const bool bIsNegative = F < 0.0;
3020 Объявляет — const bool bValueIsEven = static_cast<uint64>(FMath::FloorToDouble(((bIsNegative) ? -F : F))) % 2 == 0;
3021 Если (bValueIsEven)
3024   Возвращает (bIsNegative) ? FloorToDouble(F + 0.5) : CeilToDouble(F - 0.5)
3026 Иначе
3029   Возвращает (bIsNegative) ? CeilToDouble(F - 0.5) : FloorToDouble(F + 0.5)
```

<a id="sym-1197460"></a>

## FMath::RoundHalfFromZero

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3033 · function

```
float FMath::RoundHalfFromZero(float F)
```

AST · строки 3033–3046

```
3035 Объявляет — float ValueToFudgeIntegralPart = 0.0f;
3036 Объявляет — float ValueToFudgeFractionalPart = FMath::Modf(F, &ValueToFudgeIntegralPart);
3038 Если (F < 0.0f)
3040   Возвращает ValueToFudgeFractionalPart > -0.5f ? ValueToFudgeIntegralPart : ValueToFudgeIntegralPart - 1.0f
3042 Иначе
3044   Возвращает ValueToFudgeFractionalPart < 0.5f ? ValueToFudgeIntegralPart : ValueToFudgeIntegralPart + 1.0f
```

<a id="sym-1197461"></a>

## FMath::RoundHalfFromZero

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3048 · function

```
double FMath::RoundHalfFromZero(double F)
```

AST · строки 3048–3061

```
3050 Объявляет — double ValueToFudgeIntegralPart = 0.0;
3051 Объявляет — double ValueToFudgeFractionalPart = FMath::Modf(F, &ValueToFudgeIntegralPart);
3053 Если (F < 0.0)
3055   Возвращает ValueToFudgeFractionalPart > -0.5 ? ValueToFudgeIntegralPart : ValueToFudgeIntegralPart - 1.0
3057 Иначе
3059   Возвращает ValueToFudgeFractionalPart < 0.5 ? ValueToFudgeIntegralPart : ValueToFudgeIntegralPart + 1.0f
```

<a id="sym-1197462"></a>

## FMath::RoundHalfToZero

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3063 · function

```
float FMath::RoundHalfToZero(float F)
```

AST · строки 3063–3076

```
3065 Объявляет — float ValueToFudgeIntegralPart = 0.0f;
3066 Объявляет — float ValueToFudgeFractionalPart = FMath::Modf(F, &ValueToFudgeIntegralPart);
3068 Если (F < 0.0f)
3070   Возвращает ValueToFudgeFractionalPart < -0.5f ? ValueToFudgeIntegralPart - 1.0f : ValueToFudgeIntegralPart
3072 Иначе
3074   Возвращает ValueToFudgeFractionalPart > 0.5f ? ValueToFudgeIntegralPart + 1.0f : ValueToFudgeIntegralPart
```

<a id="sym-1197463"></a>

## FMath::RoundHalfToZero

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3078 · function

```
double FMath::RoundHalfToZero(double F)
```

AST · строки 3078–3091

```
3080 Объявляет — double ValueToFudgeIntegralPart = 0.0;
3081 Объявляет — double ValueToFudgeFractionalPart = FMath::Modf(F, &ValueToFudgeIntegralPart);
3083 Если (F < 0.0)
3085   Возвращает ValueToFudgeFractionalPart < -0.5 ? ValueToFudgeIntegralPart - 1.0 : ValueToFudgeIntegralPart
3087 Иначе
3089   Возвращает ValueToFudgeFractionalPart > 0.5 ? ValueToFudgeIntegralPart + 1.0 : ValueToFudgeIntegralPart
```

<a id="sym-1197464"></a>

## FMath::FormatIntToHumanReadable

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3093 · function

```
FString FMath::FormatIntToHumanReadable(int32 Val)
```

AST · строки 3093–3107

```
3095 Объявляет — FString Src = *FString::Printf(TEXT("%i"), Val);
3096 Объявляет — FString Dst;
3098 Цикл с условием — while (Src.Len() > 3 && Src[Src.Len() - 4] != TEXT('-'))
3100   Записывает в Dst значение FString::Printf(TEXT(",%s%s"), *Src.Right(3), *Dst)
3101   Вызывает Src.LeftInline(Src.Len() - 3, EAllowShrinking::No)
3104 Записывает в Dst значение Src + Dst
3106 Возвращает Dst
```

<a id="sym-1197465"></a>

## FMath::MemoryTest

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3109 · function

```
bool FMath::MemoryTest(void * BaseAddress,uint32 NumBytes)
```

AST · строки 3109–3154

```
3111 Объявляет — volatile uint32* Ptr;
3112 Объявляет — uint32 NumDwords = NumBytes / 4;
3113 Объявляет — uint32 TestWords[2] = { 0xdeadbeef, 0x1337c0de };
3114 Объявляет — bool bSucceeded = true;
3116 Цикл — for ( int32 TestIndex=0; TestIndex < 2; ++TestIndex )
3119   Записывает в Ptr значение (uint32*) BaseAddress
3120   Цикл — for ( uint32 Index=0; Index < NumDwords; ++Index )
3122     Записывает в *Ptr значение TestWords[TestIndex]
3123     Операция — Ptr++
3127   Записывает в Ptr значение (uint32*) BaseAddress
3128   Цикл — for ( uint32 Index=0; Index < NumDwords; ++Index )
3130     Если ( *Ptr != TestWords[TestIndex] )
3132       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed memory test at 0x%08x, wrote: 0x%08x, read: 0x%08x\n"), Ptr, TestWords[TestIndex], *Ptr )
3133       Записывает в bSucceeded значение false
3135     Записывает в *Ptr значение ~TestWords[TestIndex]
3136     Операция — Ptr++
3140   Записывает в Ptr значение ((uint32*) BaseAddress) + NumDwords
3141   Цикл — for ( uint32 Index=0; Index < NumDwords; ++Index )
3143     Операция — Ptr--
3144     Если ( *Ptr != ~TestWords[TestIndex] )
3146       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed memory test at 0x%08x, wrote: 0x%08x, read: 0x%08x\n"), Ptr, ~TestWords[TestIndex], *Ptr )
3147       Записывает в bSucceeded значение false
3149     Записывает в *Ptr значение TestWords[TestIndex]
3153 Возвращает bSucceeded
```

<a id="sym-1197466"></a>

## Val

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3163 · function

```
float Val(const FString & Value)
```

AST · строки 3163–3186

```
3165 Объявляет — float RetValue = 0;
3167 Цикл — for( int32 x = 0 ; x < Value.Len() ; x++ )
3169   Объявляет — FString Char = Value.Mid(x, 1);
3171   Если ( Char >= TEXT("0") && Char <= TEXT("9") )
3173     Обновляет RetValue операцией *= с 10
3174     Обновляет RetValue операцией += с (float)FCString::Atoi( *Char )
3176   Иначе
3178     Если ( Char != TEXT(" ") )
3180       Выходит из ближайшего цикла или switch — break;
3185 Возвращает RetValue
```

<a id="sym-1197467"></a>

## GrabChar

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3188 · function

```
FString GrabChar(FString * pStr)
```

AST · строки 3188–3205

```
3190 Объявляет — FString GrabChar;
3191 Если ( pStr->Len() )
3193   Тело цикла — do
3195     Записывает в GrabChar значение pStr->Left(1)
3196     Записывает в *pStr значение pStr->Mid(1)
3193   Условие продолжения — ( GrabChar == TEXT(" ") )
3199 Иначе
3201   Записывает в GrabChar значение TEXT("")
3204 Возвращает GrabChar
```

<a id="sym-1197468"></a>

## SubEval

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3207 · function

```
bool SubEval(FString * pStr,float * pResult,int32 Prec)
```

AST · строки 3207–3430

```
3209 Объявляет — FString c;
3210 Объявляет — float V, W, N;
3212 Записывает в V значение W = N = 0.0f
3214 Записывает в c значение GrabChar(pStr)
3216 Если ( (c >= TEXT("0") && c <= TEXT("9")) || c == TEXT(".") )
3218   Записывает в V значение 0
3219   Цикл с условием — while(c >= TEXT("0") && c <= TEXT("9"))
3221     Записывает в V значение V * 10 + Val(c)
3222     Записывает в c значение GrabChar(pStr)
3225   Если ( c == TEXT(".") )
3227     Записывает в N значение 0.1f
3228     Записывает в c значение GrabChar(pStr)
3230     Цикл с условием — while(c >= TEXT("0") && c <= TEXT("9"))
3232       Записывает в V значение V + N * Val(c)
3233       Записывает в N значение N / 10.0f
3234       Записывает в c значение GrabChar(pStr)
3238 Иначе
3238   Если ( c == TEXT("("))
3240     Если ( !SubEval(pStr, &V, 0) )
3242       Возвращает 0
3244     Записывает в c значение GrabChar(pStr)
3246   Иначе
3246     Если ( c == TEXT("-") )
3248       Если ( !SubEval(pStr, &V, 1000) )
3250         Возвращает 0
3252       Записывает в V значение -V
3253       Записывает в c значение GrabChar(pStr)
3255     Иначе
3255       Если ( c == TEXT("+"))
3257         Если ( !SubEval(pStr, &V, 1000) )
3259           Возвращает 0
3261         Записывает в c значение GrabChar(pStr)
3263       Иначе
3263         Если ( c == TEXT("@") )
3265           Если ( !SubEval(pStr, &V, 1000) )
3267             Возвращает 0
3270           Если ( V < 0 )
3272             Вызывает UE_LOGF(LogUnrealMath, Log, "Expression Error : Can't take square root of negative number")
3273             Возвращает 0
3275           Иначе
3277             Записывает в V значение FMath::Sqrt(V)
3280           Записывает в c значение GrabChar(pStr)
3282         Иначе
3284           Вызывает UE_LOGF(LogUnrealMath, Log, "Expression Error : No value recognized")
3285           Возвращает 0
3287 Операция — PrecLoop: if( c == TEXT("") ) { *pResult = V; return 1; } else if( c == TEXT(")") ) { *pStr = FString(")") + *pStr; *pResult = V; return 1; } else if( c == TEXT("+") ) { if( Prec > 1 ) { *pResult = V; *pStr = c + *pStr; return 1; } else { if( SubEval(pStr, &W, 2) ) { V = V + W; c = GrabChar(pStr); goto PrecLoop; } else { return 0; } } } else if( c == TEXT("-") ) { if( Prec > 1 ) { *pResult = V; *pStr = c + *pStr; return 1; } else { if( SubEval(pStr, &W, 2) ) { V = V - W; c = GrabChar(pStr); goto PrecLoop; } else { return 0; } } } else if( c == TEXT("/") ) { if( Prec > 2 ) { *pResult = V; *pStr = c + *pStr; return 1; } else { if( SubEval(pStr, &W, 3) ) { if( W == 0 ) { UE_LOGF(LogUnrealMath, Log, "Expression Error : Division by zero isn't allowed"); return 0; } else { V = V / W; c = GrabChar(pStr); goto PrecLoop; } } else { return 0; } } } else if( c == TEXT("%") ) { if( Prec > 2 ) { *pResult = V; *pStr = c + *pStr; return 1; } else { if( SubEval(pStr, &W, 3) ) { if( W == 0 ) { UE_LOGF(LogUnrealMath, Log, "Expression Error : Modulo zero isn't allowed"); return 0; } else { V = (float)((int32)V % (int32)W); c = GrabChar(pStr); goto PrecLoop; } } else { return 0; } } } else if( c == TEXT("*") ) { if( Prec > 3 ) { *pResult = V; *pStr = c + *pStr; return 1; } else { if( SubEval(pStr, &W, 4) ) { V = V * W; c = GrabChar(pStr); goto PrecLoop; } else { return 0; } } } else { UE_LOGF(LogUnrealMath, Log, "Expression Error : Unrecognized Operator"); return 0; }
```

<a id="sym-1197469"></a>

## FMath::Eval

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3432 · function

```
bool FMath::Eval(FString Str,float & OutValue)
```

AST · строки 3432–3466

```
3434 Объявляет — bool bResult = true;
3437 Объявляет — int32 Brackets = 0;
3438 Цикл — for( int32 x = 0 ; x < Str.Len() ; x++ )
3440   Если ( Str.Mid(x,1) == TEXT("(") )
3442     Операция — Brackets++
3444   Если ( Str.Mid(x,1) == TEXT(")") )
3446     Операция — Brackets--
3450 Если ( Brackets != 0 )
3452   Вызывает UE_LOGF(LogUnrealMath, Log, "Expression Error : Mismatched brackets")
3453   Записывает в bResult значение false
3456 Иначе
3458   Если ( !SubEval( &Str, &OutValue, 0 ) )
3460     Вызывает UE_LOGF(LogUnrealMath, Log, "Expression Error : Error in expression")
3461     Записывает в bResult значение false
3465 Возвращает bResult
```

<a id="sym-1197470"></a>

## FMath::WindRelativeAnglesDegrees

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3468 · function

```
void FMath::WindRelativeAnglesDegrees(float InAngle0,float & InOutAngle1)
```

AST · строки 3468–3476

```
3470 Объявляет — const float Diff = InAngle0 - InOutAngle1;
3471 Объявляет — const float AbsDiff = Abs(Diff);
3472 Если (AbsDiff > 180.0f)
3474   Обновляет InOutAngle1 операцией += с 360.0f * Sign(Diff) * FloorToFloat((AbsDiff / 360.0f) + 0.5f)
```

<a id="sym-1197471"></a>

## FMath::WindRelativeAnglesDegrees

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3478 · function

```
void FMath::WindRelativeAnglesDegrees(double InAngle0,double & InOutAngle1)
```

AST · строки 3478–3486

```
3480 Объявляет — const double Diff = InAngle0 - InOutAngle1;
3481 Объявляет — const double AbsDiff = Abs(Diff);
3482 Если (AbsDiff > 180.0)
3484   Обновляет InOutAngle1 операцией += с 360.0 * Sign(Diff) * FloorToDouble((AbsDiff / 360.0) + 0.5)
```

<a id="sym-1197472"></a>

## FMath::FixedTurn

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3488 · function

```
float FMath::FixedTurn(float InCurrent,float InDesired,float InDeltaRate)
```

AST · строки 3488–3519

```
3490 Если (InDeltaRate == 0.f)
3492   Возвращает FRotator3f::ClampAxis(InCurrent)
3495 Если (InDeltaRate >= 360.f)
3497   Возвращает FRotator3f::ClampAxis(InDesired)
3500 Объявляет — float result = FRotator3f::ClampAxis(InCurrent);
3501 Записывает в InCurrent значение result
3502 Записывает в InDesired значение FRotator3f::ClampAxis(InDesired)
3504 Если (InCurrent > InDesired)
3506   Если (InCurrent - InDesired < 180.f)
3507     Обновляет result операцией -= с FMath::Min((InCurrent - InDesired), FMath::Abs(InDeltaRate))
3508   Иначе
3509     Обновляет result операцией += с FMath::Min((InDesired + 360.f - InCurrent), FMath::Abs(InDeltaRate))
3511 Иначе
3513   Если (InDesired - InCurrent < 180.f)
3514     Обновляет result операцией += с FMath::Min((InDesired - InCurrent), FMath::Abs(InDeltaRate))
3515   Иначе
3516     Обновляет result операцией -= с FMath::Min((InCurrent + 360.f - InDesired), FMath::Abs(InDeltaRate))
3518 Возвращает FRotator3f::ClampAxis(result)
```

<a id="sym-1197473"></a>

## FMath::ApplyScaleToFloat

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3521 · function

```
void FMath::ApplyScaleToFloat(float & Dst,const FVector & DeltaScale,float Magnitude)
```

AST · строки 3521–3526

```
3523 Объявляет — const float Multiplier = ( DeltaScale.X > 0.0f || DeltaScale.Y > 0.0f || DeltaScale.Z > 0.0f ) ? Magnitude : -Magnitude;
3524 Обновляет Dst операцией += с Multiplier * (float)DeltaScale.Size()
3525 Записывает в Dst значение FMath::Max( 0.0f, Dst )
```

<a id="sym-1197474"></a>

## FMathPerlinHelpers::Grad1

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3551 · function

```
float FMathPerlinHelpers::Grad1(int32 Hash,float X)
```

AST · строки 3551–3556

```
3554 Объявляет — static const float Grad1Scales[16] = {-8/8, -7/8., -6/8., -5/8., -4/8., -3/8., -2/8., -1/8., 1/8., 2/8., 3/8., 4/8., 5/8., 6/8., 7/8., 8/8};
3555 Возвращает Grad1Scales[Hash & 15] * X
```

<a id="sym-1197475"></a>

## FMathPerlinHelpers::Grad2

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3559 · function

```
float FMathPerlinHelpers::Grad2(int32 Hash,float X,float Y)
```

AST · строки 3559–3575

```
3562 Выбор ветви — switch (Hash & 7)
3564   Ветка 0
3564     Возвращает X
3565   Ветка 1
3565     Возвращает X + Y
3566   Ветка 2
3566     Возвращает Y
3567   Ветка 3
3567     Возвращает -X + Y
3568   Ветка 4
3568     Возвращает -X
3569   Ветка 5
3569     Возвращает -X - Y
3570   Ветка 6
3570     Возвращает -Y
3571   Ветка 7
3571     Возвращает X - Y
3573   Ветка default
3573     Возвращает 0
```

<a id="sym-1197476"></a>

## FMathPerlinHelpers::Grad3

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3577 · function

```
float FMathPerlinHelpers::Grad3(int32 Hash,float X,float Y,float Z)
```

AST · строки 3577–3602

```
3579 Выбор ветви — switch (Hash & 15)
3582   Ветка 0
3582     Возвращает X + Z
3583   Ветка 1
3583     Возвращает X + Y
3584   Ветка 2
3584     Возвращает Y + Z
3585   Ветка 3
3585     Возвращает -X + Y
3586   Ветка 4
3586     Возвращает -X + Z
3587   Ветка 5
3587     Возвращает -X - Y
3588   Ветка 6
3588     Возвращает -Y + Z
3589   Ветка 7
3589     Возвращает X - Y
3590   Ветка 8
3590     Возвращает X - Z
3591   Ветка 9
3591     Возвращает Y - Z
3592   Ветка 10
3592     Возвращает -X - Z
3593   Ветка 11
3593     Возвращает -Y - Z
3595   Ветка 12
3595     Возвращает X + Y
3596   Ветка 13
3596     Возвращает -X + Y
3597   Ветка 14
3597     Возвращает -Y + Z
3598   Ветка 15
3598     Возвращает -Y - Z
3600   Ветка default
3600     Возвращает 0
```

<a id="sym-1197477"></a>

## FMathPerlinHelpers::SmoothCurve

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3605 · function

```
float FMathPerlinHelpers::SmoothCurve(float X)
```

AST · строки 3605–3608

```
3607 Возвращает X * X * X * (X * (X * 6.0f - 15.0f) + 10.0f)
```

<a id="sym-1197478"></a>

## FMath::PerlinNoise1D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3611 · function

```
float FMath::PerlinNoise1D(float X)
```

AST · строки 3611–3627

```
3613 Объявляет — using namespace FMathPerlinHelpers;
3615 Объявляет — const float Xfl = FMath::FloorToFloat(X);
3616 Объявляет — const int32 Xi = (int32)(Xfl) & 255;
3617 Обновляет X операцией -= с Xfl
3618 Объявляет — const float Xm1 = X - 1.0f;
3620 Объявляет — const int32 A = Permutation[Xi];
3621 Объявляет — const int32 B = Permutation[Xi + 1];
3623 Объявляет — const float U = SmoothCurve(X);
3626 Возвращает 2.0f * Lerp(Grad1(A, X), Grad1(B, Xm1), U)
```

<a id="sym-1197479"></a>

## FMath::PerlinNoise2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3629 · function

```
float FMath::PerlinNoise2D(const FVector2D & Location)
```

AST · строки 3629–3656

```
3631 Объявляет — using namespace FMathPerlinHelpers;
3633 Объявляет — float Xfl = FMath::FloorToFloat((float)Location.X);
3634 Объявляет — float Yfl = FMath::FloorToFloat((float)Location.Y);
3635 Объявляет — int32 Xi = (int32)(Xfl) & 255;
3636 Объявляет — int32 Yi = (int32)(Yfl) & 255;
3637 Объявляет — float X = (float)Location.X - Xfl;
3638 Объявляет — float Y = (float)Location.Y - Yfl;
3639 Объявляет — float Xm1 = X - 1.0f;
3640 Объявляет — float Ym1 = Y - 1.0f;
3642 Объявляет — const int32 *P = Permutation;
3643 Объявляет — int32 AA = P[Xi] + Yi;
3644 Объявляет — int32 AB = AA + 1;
3645 Объявляет — int32 BA = P[Xi + 1] + Yi;
3646 Объявляет — int32 BB = BA + 1;
3648 Объявляет — float U = SmoothCurve(X);
3649 Объявляет — float V = SmoothCurve(Y);
3652 Возвращает Lerp( Lerp(Grad2(P[AA], X, Y), Grad2(P[BA], Xm1, Y), U), Lerp(Grad2(P[AB], X, Ym1), Grad2(P[BB], Xm1, Ym1), U), V)
```

<a id="sym-1197480"></a>

## FMath::PerlinNoise3D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3658 · function

```
float FMath::PerlinNoise3D(const FVector & Location)
```

AST · строки 3658–3699

```
3660 Объявляет — using namespace FMathPerlinHelpers;
3662 Объявляет — float Xfl = FMath::FloorToFloat((float)Location.X);
3663 Объявляет — float Yfl = FMath::FloorToFloat((float)Location.Y);
3664 Объявляет — float Zfl = FMath::FloorToFloat((float)Location.Z);
3665 Объявляет — int32 Xi = (int32)(Xfl) & 255;
3666 Объявляет — int32 Yi = (int32)(Yfl) & 255;
3667 Объявляет — int32 Zi = (int32)(Zfl) & 255;
3668 Объявляет — float X = (float)Location.X - Xfl;
3669 Объявляет — float Y = (float)Location.Y - Yfl;
3670 Объявляет — float Z = (float)Location.Z - Zfl;
3671 Объявляет — float Xm1 = X - 1.0f;
3672 Объявляет — float Ym1 = Y - 1.0f;
3673 Объявляет — float Zm1 = Z - 1.0f;
3675 Объявляет — const int32 *P = Permutation;
3676 Объявляет — int32 A = P[Xi] + Yi;
3677 Объявляет — int32 AA = P[A] + Zi;
3677 Объявляет — int32 AB = P[A + 1] + Zi;
3679 Объявляет — int32 B = P[Xi + 1] + Yi;
3680 Объявляет — int32 BA = P[B] + Zi;
3680 Объявляет — int32 BB = P[B + 1] + Zi;
3682 Объявляет — float U = SmoothCurve(X);
3683 Объявляет — float V = SmoothCurve(Y);
3684 Объявляет — float W = SmoothCurve(Z);
3689 Возвращает Clamp(0.97f * Lerp(Lerp(Lerp(Grad3(P[AA], X, Y, Z), Grad3(P[BA], Xm1, Y, Z), U), Lerp(Grad3(P[AB], X, Ym1, Z), Grad3(P[BB], Xm1, Ym1, Z), U), V), Lerp(Lerp(Grad3(P[AA + 1], X, Y, Zm1), Grad3(P[BA + 1], Xm1, Y, Zm1), U), Lerp(Grad3(P[AB + 1], X, Ym1, Zm1), Grad3(P[BB + 1], Xm1, Ym1, Zm1), U), V), W ), -1.0f, 1.0f)
```

<a id="sym-1197481"></a>

## FMath::SegmentDistToSegmentSafe

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3715 · prototype

```
void FMath::SegmentDistToSegmentSafe(UE::Math::TVector<float> A1,UE::Math::TVector<float> B1,UE::Math::TVector<float> A2,UE::Math::TVector<float> B2,UE::Math::TVector<float> & OutP1,UE::Math::TVector<float> & OutP2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197482"></a>

## FMath::SegmentDistToSegmentSafe

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3716 · prototype

```
void FMath::SegmentDistToSegmentSafe(UE::Math::TVector<double> A1,UE::Math::TVector<double> B1,UE::Math::TVector<double> A2,UE::Math::TVector<double> B2,UE::Math::TVector<double> & OutP1,UE::Math::TVector<double> & OutP2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197483"></a>

## FMath::ClosestPointOnLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3717 · prototype

```
UE::Math::TVector FMath::ClosestPointOnLine(const UE::Math::TVector<float> & LineStart,const UE::Math::TVector<float> & LineEnd,const UE::Math::TVector<float> & Point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197484"></a>

## FMath::ClosestPointOnLine

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3718 · prototype

```
UE::Math::TVector FMath::ClosestPointOnLine(const UE::Math::TVector<double> & LineStart,const UE::Math::TVector<double> & LineEnd,const UE::Math::TVector<double> & Point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197485"></a>

## FMath::ClosestPointOnSegment

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3719 · prototype

```
UE::Math::TVector FMath::ClosestPointOnSegment(const UE::Math::TVector<float> & Point,const UE::Math::TVector<float> & StartPoint,const UE::Math::TVector<float> & EndPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197486"></a>

## FMath::ClosestPointOnSegment

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3720 · prototype

```
UE::Math::TVector FMath::ClosestPointOnSegment(const UE::Math::TVector<double> & Point,const UE::Math::TVector<double> & StartPoint,const UE::Math::TVector<double> & EndPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197487"></a>

## FMath::ClosestPointOnSegment2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3721 · prototype

```
UE::Math::TVector2 FMath::ClosestPointOnSegment2D(const UE::Math::TVector2<float> & Point,const UE::Math::TVector2<float> & StartPoint,const UE::Math::TVector2<float> & EndPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197488"></a>

## FMath::ClosestPointOnSegment2D

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3722 · prototype

```
UE::Math::TVector2 FMath::ClosestPointOnSegment2D(const UE::Math::TVector2<double> & Point,const UE::Math::TVector2<double> & StartPoint,const UE::Math::TVector2<double> & EndPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197489"></a>

## FMath::Vector2DInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3723 · prototype

```
UE::Math::TVector2 FMath::Vector2DInterpTo(const UE::Math::TVector2<float> & Current,const UE::Math::TVector2<float> & Target,float DeltaTime,float InterpSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197490"></a>

## FMath::Vector2DInterpTo

Source/Runtime/Core/Private/Math/UnrealMath.cpp, строка 3724 · prototype

```
UE::Math::TVector2 FMath::Vector2DInterpTo(const UE::Math::TVector2<double> & Current,const UE::Math::TVector2<double> & Target,float DeltaTime,float InterpSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197491"></a>

## SSE::log_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 15 · function

```
__m128 SSE::log_ps(__m128 x)
```

AST · строки 15–18

```
17 Возвращает ::log_ps(x)
```

<a id="sym-1197492"></a>

## SSE::exp_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 20 · function

```
__m128 SSE::exp_ps(__m128 x)
```

AST · строки 20–23

```
22 Возвращает ::exp_ps(x)
```

<a id="sym-1197493"></a>

## SSE::sin_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 25 · function

```
__m128 SSE::sin_ps(__m128 x)
```

AST · строки 25–28

```
27 Возвращает ::sin_ps(x)
```

<a id="sym-1197494"></a>

## SSE::cos_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 30 · function

```
__m128 SSE::cos_ps(__m128 x)
```

AST · строки 30–33

```
32 Возвращает ::cos_ps(x)
```

<a id="sym-1197495"></a>

## SSE::sincos_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 35 · function

```
void SSE::sincos_ps(__m128 x,__m128 * s,__m128 * c)
```

AST · строки 35–38

```
37 Возвращает ::sincos_ps(x, s, c)
```

<a id="sym-1197496"></a>

## SSE::tan_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 40 · function

```
__m128 SSE::tan_ps(__m128 x)
```

AST · строки 40–43

```
42 Возвращает ::tancot_ps( x, 0 )
```

<a id="sym-1197497"></a>

## SSE::cot_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 45 · function

```
__m128 SSE::cot_ps(__m128 x)
```

AST · строки 45–48

```
47 Возвращает ::tancot_ps( x, 1 )
```

<a id="sym-1197498"></a>

## SSE::atan_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 50 · function

```
__m128 SSE::atan_ps(__m128 x)
```

AST · строки 50–53

```
52 Возвращает ::atan_ps(x)
```

<a id="sym-1197499"></a>

## SSE::atan2_ps

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 55 · function

```
__m128 SSE::atan2_ps(__m128 y,__m128 x)
```

AST · строки 55–58

```
57 Возвращает ::atan2_ps(y, x)
```

<a id="sym-1197500"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 62 · function

```
void VectorMatrixMultiply(FMatrix44f * Result,const FMatrix44f * Matrix1,const FMatrix44f * Matrix2)
```

AST · строки 62–98

```
64 Объявляет — const VectorRegister4Float* A = (const VectorRegister4Float*)Matrix1;
65 Объявляет — const VectorRegister4Float* B = (const VectorRegister4Float*)Matrix2;
66 Объявляет — VectorRegister4Float* R = (VectorRegister4Float*)Result;
67 Объявляет — VectorRegister4Float Temp, R0, R1, R2;
70 Записывает в Temp значение VectorMultiply(VectorReplicate(A[0], 0), B[0])
71 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[0], 1), B[1], Temp)
72 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[0], 2), B[2], Temp)
73 Записывает в R0 значение VectorMultiplyAdd(VectorReplicate(A[0], 3), B[3], Temp)
76 Записывает в Temp значение VectorMultiply(VectorReplicate(A[1], 0), B[0])
77 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[1], 1), B[1], Temp)
78 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[1], 2), B[2], Temp)
79 Записывает в R1 значение VectorMultiplyAdd(VectorReplicate(A[1], 3), B[3], Temp)
82 Записывает в Temp значение VectorMultiply(VectorReplicate(A[2], 0), B[0])
83 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[2], 1), B[1], Temp)
84 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[2], 2), B[2], Temp)
85 Записывает в R2 значение VectorMultiplyAdd(VectorReplicate(A[2], 3), B[3], Temp)
88 Записывает в Temp значение VectorMultiply(VectorReplicate(A[3], 0), B[0])
89 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[3], 1), B[1], Temp)
90 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[3], 2), B[2], Temp)
91 Записывает в Temp значение VectorMultiplyAdd(VectorReplicate(A[3], 3), B[3], Temp)
94 Записывает в R[0] значение R0
95 Записывает в R[1] значение R1
96 Записывает в R[2] значение R2
97 Записывает в R[3] значение Temp
```

<a id="sym-1197501"></a>

## VectorMatrixMultiply

Source/Runtime/Core/Private/Math/UnrealMathSSE.cpp, строка 101 · function

```
void VectorMatrixMultiply(FMatrix44d * Result,const FMatrix44d * Matrix1,const FMatrix44d * Matrix2)
```

AST · строки 101–157

```
104 Операция — typedef double Double4x4[4][4];
105 Объявляет — const Double4x4& AMRows = *((const Double4x4*)Matrix1->M);
106 Объявляет — const Double4x4& BMRows = *((const Double4x4*)Matrix2->M);
107 Объявляет — VectorRegister4Double R0, R1, R2, R3;
109 Объявляет — VectorRegister4Double B[4];
110 Записывает в B[0] значение VectorLoad(BMRows[0])
111 Записывает в B[1] значение VectorLoad(BMRows[1])
112 Записывает в B[2] значение VectorLoad(BMRows[2])
113 Записывает в B[3] значение VectorLoad(BMRows[3])
117 Объявляет — const VectorRegister4Double ARow = VectorLoad(AMRows[0]);
118 Записывает в R0 значение VectorMultiply(VectorReplicate(ARow, 0), B[0])
119 Записывает в R0 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), B[1], R0)
120 Записывает в R0 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), B[2], R0)
121 Записывает в R0 значение VectorMultiplyAdd(VectorReplicate(ARow, 3), B[3], R0)
126 Объявляет — const VectorRegister4Double ARow = VectorLoad(AMRows[1]);
127 Записывает в R1 значение VectorMultiply(VectorReplicate(ARow, 0), B[0])
128 Записывает в R1 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), B[1], R1)
129 Записывает в R1 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), B[2], R1)
130 Записывает в R1 значение VectorMultiplyAdd(VectorReplicate(ARow, 3), B[3], R1)
135 Объявляет — const VectorRegister4Double ARow = VectorLoad(AMRows[2]);
136 Записывает в R2 значение VectorMultiply(VectorReplicate(ARow, 0), B[0])
137 Записывает в R2 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), B[1], R2)
138 Записывает в R2 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), B[2], R2)
139 Записывает в R2 значение VectorMultiplyAdd(VectorReplicate(ARow, 3), B[3], R2)
144 Объявляет — const VectorRegister4Double ARow = VectorLoad(AMRows[3]);
145 Записывает в R3 значение VectorMultiply(VectorReplicate(ARow, 0), B[0])
146 Записывает в R3 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), B[1], R3)
147 Записывает в R3 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), B[2], R3)
148 Записывает в R3 значение VectorMultiplyAdd(VectorReplicate(ARow, 3), B[3], R3)
152 Объявляет — Double4x4& ResultDst = *((Double4x4*)Result->M);
153 Вызывает VectorStore(R0, ResultDst[0])
154 Вызывает VectorStore(R1, ResultDst[1])
155 Вызывает VectorStore(R2, ResultDst[2])
156 Вызывает VectorStore(R3, ResultDst[3])
```

<a id="sym-1197502"></a>

## MemPro::Platform::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 51 · prototype

```
void * MemPro::Platform::Alloc(int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197847) · [вариант 2](symbols-1198.md#sym-1197899) · [вариант 3](symbols-1198.md#sym-1197950)

<a id="sym-1197503"></a>

## MemPro::Platform::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 52 · prototype

```
void MemPro::Platform::Free(void * p,int size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197848) · [вариант 2](symbols-1198.md#sym-1197900) · [вариант 3](symbols-1198.md#sym-1197951)

<a id="sym-1197504"></a>

## MemPro::Allocator::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 59 · function

```
void * MemPro::Allocator::Alloc(int size)
```

Возвращает результат Platform::Alloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Platform::Alloc(size)
```

<a id="sym-1197505"></a>

## MemPro::Allocator::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 64 · function

```
void MemPro::Allocator::Free(void * p,int size)
```

Передаёт управление Platform::Free с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Platform::Free(p, size)
```

<a id="sym-1197506"></a>

## MemPro::CallstackSet::CallstackSet

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 101 · prototype

```
MemPro::CallstackSet::CallstackSet()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197520)

<a id="sym-1197507"></a>

## MemPro::CallstackSet::~CallstackSet

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 103 · prototype

```
MemPro::CallstackSet::~CallstackSet()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197521)

<a id="sym-1197508"></a>

## MemPro::CallstackSet::Get

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 105 · prototype

```
Callstack * MemPro::CallstackSet::Get(uint64 * p_stack,int stack_size,unsigned int hash)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197523)

<a id="sym-1197509"></a>

## MemPro::CallstackSet::Add

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 107 · prototype

```
Callstack * MemPro::CallstackSet::Add(uint64 * p_stack,int stack_size,unsigned int hash)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197524)

<a id="sym-1197510"></a>

## MemPro::CallstackSet::Clear

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 109 · prototype

```
void MemPro::CallstackSet::Clear()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197526)

<a id="sym-1197511"></a>

## MemPro::CallstackSet::Grow

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 112 · prototype

```
void MemPro::CallstackSet::Grow()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197522)

<a id="sym-1197512"></a>

## MemPro::CallstackSet::Add

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 114 · prototype

```
void MemPro::CallstackSet::Add(Callstack * p_callstack)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197525)

<a id="sym-1197513"></a>

## MemPro::BlockAllocator::BlockAllocator

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 153 · prototype

```
MemPro::BlockAllocator::BlockAllocator()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197516)

<a id="sym-1197514"></a>

## MemPro::BlockAllocator::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 155 · prototype

```
void * MemPro::BlockAllocator::Alloc(int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197517)

<a id="sym-1197515"></a>

## MemPro::BlockAllocator::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 157 · prototype

```
void MemPro::BlockAllocator::Free(void * p)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197518)

<a id="sym-1197516"></a>

## MemPro::BlockAllocator::BlockAllocator

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 169 · function

```
MemPro::BlockAllocator::BlockAllocator()
```

AST · строки 169–173

```
170 Инициализирует — : mp_CurBlock(NULL), m_CurBlockUsage(0)
172 Пустое тело функции.
```

<a id="sym-1197517"></a>

## MemPro::BlockAllocator::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 177 · function

```
void * MemPro::BlockAllocator::Alloc(int size)
```

AST · строки 177–192

```
179 Вызывает MEMPRO_ASSERT(size < m_BlockSize)
181 Если (!mp_CurBlock || size > m_BlockSize - m_CurBlockUsage)
183   Записывает в mp_CurBlock значение TAllocator::Alloc(m_BlockSize)
184   Вызывает MEMPRO_ASSERT(mp_CurBlock)
185   Записывает в m_CurBlockUsage значение 0
188 Объявляет — void* p = (char*)mp_CurBlock + m_CurBlockUsage;
189 Обновляет m_CurBlockUsage операцией += с size
191 Возвращает p
```

<a id="sym-1197518"></a>

## MemPro::BlockAllocator::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 196 · function

```
void MemPro::BlockAllocator::Free(void * p)
```

AST · строки 196–199

```
197 Пустое тело функции.
```

<a id="sym-1197519"></a>

## MemPro::StacksMatch

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 226 · function

```
bool MemPro::StacksMatch(MemPro::Callstack * p_callstack,uint64 * p_stack,int stack_size,unsigned int hash)
```

AST · строки 226–239

```
228 Если (p_callstack->m_Size != stack_size)
229   Возвращает false
231 Если (p_callstack->m_Hash != hash)
232   Возвращает false
234 Цикл — for(int i=0; i<stack_size; ++i)
235   Если (p_callstack->mp_Stack[i] != p_stack[i])
236     Возвращает false
238 Возвращает true
```

<a id="sym-1197520"></a>

## MemPro::CallstackSet::CallstackSet

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 243 · function

```
MemPro::CallstackSet::CallstackSet()
```

Границы Ctags · строки 243–250

```
249 Вызывает memset(mp_Data, 0, g_InitialCapacity*sizeof(Callstack*))
```

<a id="sym-1197521"></a>

## MemPro::CallstackSet::~CallstackSet

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 253 · function

```
MemPro::CallstackSet::~CallstackSet()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 253–256

```
255 Вызывает Clear()
```

<a id="sym-1197522"></a>

## MemPro::CallstackSet::Grow

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 259 · function

```
void MemPro::CallstackSet::Grow()
```

Границы Ctags · строки 259–282

```
261 Объявляет — int old_capacity = m_Capacity;
262 Объявляет — Callstack** p_old_data = mp_Data;
265 Обновляет m_Capacity операцией *= с 2
266 Записывает в m_CapacityMask значение m_Capacity - 1
267 Объявляет — int size = m_Capacity * sizeof(Callstack*);
268 Записывает в mp_Data значение (Callstack**)Allocator::Alloc(size)
269 Вызывает memset(mp_Data, 0, size)
272 Записывает в m_Count значение 0
273 Цикл — for(int i=0; i<old_capacity; ++i)
275   Объявляет — Callstack* p_callstack = p_old_data[i];
276   Если (p_callstack)
277     Вызывает Add(p_callstack)
281 Вызывает Allocator::Free(p_old_data, old_capacity*sizeof(Callstack*))
```

<a id="sym-1197523"></a>

## MemPro::CallstackSet::Get

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 285 · function

```
MemPro::Callstack * MemPro::CallstackSet::Get(uint64 * p_stack,int stack_size,unsigned int hash)
```

Границы Ctags · строки 285–293

```
287 Объявляет — int index = hash & m_CapacityMask;
289 Цикл с условием — while(mp_Data[index] && !StacksMatch(mp_Data[index], p_stack, stack_size, hash))
290   Записывает в index значение (index + 1) & m_CapacityMask
292 Возвращает mp_Data[index]
```

<a id="sym-1197524"></a>

## MemPro::CallstackSet::Add

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 296 · function

```
MemPro::Callstack * MemPro::CallstackSet::Add(uint64 * p_stack,int stack_size,unsigned int hash)
```

Границы Ctags · строки 296–313

```
299 Если (m_Count > m_Capacity/4)
300   Вызывает Grow()
303 Объявляет — Callstack* p_callstack = (Callstack*)g_BlockAllocator.Alloc(sizeof(Callstack));
304 Записывает в p_callstack->m_ID значение m_Count
305 Записывает в p_callstack->m_Size значение stack_size
306 Записывает в p_callstack->mp_Stack значение (uint64*)g_BlockAllocator.Alloc(stack_size*sizeof(uint64))
307 Записывает в p_callstack->m_Hash значение hash
308 Вызывает Platform::MemCpy(p_callstack->mp_Stack, stack_size*sizeof(uint64), p_stack, stack_size*sizeof(uint64))
310 Вызывает Add(p_callstack)
312 Возвращает p_callstack
```

<a id="sym-1197525"></a>

## MemPro::CallstackSet::Add

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 316 · function

```
void MemPro::CallstackSet::Add(Callstack * p_callstack)
```

Границы Ctags · строки 316–326

```
319 Объявляет — int index = p_callstack->m_Hash & m_CapacityMask;
320 Цикл с условием — while(mp_Data[index])
321   Записывает в index значение (index + 1) & m_CapacityMask
323 Записывает в mp_Data[index] значение p_callstack
325 Операция — ++m_Count
```

<a id="sym-1197526"></a>

## MemPro::CallstackSet::Clear

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 329 · function

```
void MemPro::CallstackSet::Clear()
```

Границы Ctags · строки 329–345

```
331 Цикл — for(int i=0; i<m_Capacity; ++i)
333   Если (mp_Data[i])
334     Вызывает g_BlockAllocator.Free(mp_Data[i])
337 Вызывает Allocator::Free(mp_Data, m_Capacity*sizeof(Callstack*))
339 Объявляет — size_t size = g_InitialCapacity*sizeof(Callstack*);
340 Записывает в mp_Data значение (Callstack**)Allocator::Alloc((int)size)
341 Вызывает memset(mp_Data, 0, size)
342 Записывает в m_CapacityMask значение g_InitialCapacity-1
343 Записывает в m_Count значение 0
344 Записывает в m_Capacity значение g_InitialCapacity
```

<a id="sym-1197527"></a>

## MemPro::CriticalSection::CriticalSection

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 364 · function

```
MemPro::CriticalSection::CriticalSection()
```

AST · строки 364–367

```
366 Вызывает Platform::CreateLock(m_OSLockMem, sizeof(m_OSLockMem))
```

<a id="sym-1197528"></a>

## MemPro::CriticalSection::~CriticalSection

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 369 · function

```
MemPro::CriticalSection::~CriticalSection()
```

Передаёт управление Platform::DestroyLock с аргументами m_OSLockMem. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает Platform::DestroyLock(m_OSLockMem)
```

<a id="sym-1197529"></a>

## MemPro::CriticalSection::Enter

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 374 · function

```
void MemPro::CriticalSection::Enter()
```

Передаёт управление Platform::TakeLock с аргументами m_OSLockMem. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает Platform::TakeLock(m_OSLockMem)
```

<a id="sym-1197530"></a>

## MemPro::CriticalSection::Leave

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 379 · function

```
void MemPro::CriticalSection::Leave()
```

Передаёт управление Platform::ReleaseLock с аргументами m_OSLockMem. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает Platform::ReleaseLock(m_OSLockMem)
```

<a id="sym-1197531"></a>

## MemPro::CriticalSectionScope::CriticalSectionScope

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 396 · function

```
MemPro::CriticalSectionScope::CriticalSectionScope(CriticalSection & in_cs)
```

AST · строки 396–396

```
396 Инициализирует — : cs(in_cs)
396 Вызывает cs.Enter()
```

<a id="sym-1197532"></a>

## MemPro::CriticalSectionScope::~CriticalSectionScope

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 397 · function

```
MemPro::CriticalSectionScope::~CriticalSectionScope()
```

Передаёт управление cs.Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 397–397

```
397 Вызывает cs.Leave()
```

<a id="sym-1197533"></a>

## MemPro::CriticalSectionScope::CriticalSectionScope

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 399 · prototype

```
MemPro::CriticalSectionScope::CriticalSectionScope(const CriticalSectionScope &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197534"></a>

## MemPro::CriticalSectionScope::operator =

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 400 · prototype

```
CriticalSectionScope & MemPro::CriticalSectionScope::operator =(const CriticalSectionScope &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1197535"></a>

## MemPro::Event::Event

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 432 · function

```
MemPro::Event::Event(bool initial_state,bool auto_reset)
```

Передаёт управление Platform::MemProCreateEvent с аргументами  m_OSEventMem, m_OSEventMemMaxSize, initial_state, auto_reset. Сам вызов записан как отдельная инструкция.

AST · строки 432–439

```
434 Вызывает Platform::MemProCreateEvent( m_OSEventMem, m_OSEventMemMaxSize, initial_state, auto_reset)
```

<a id="sym-1197536"></a>

## MemPro::Event::~Event

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 442 · function

```
MemPro::Event::~Event()
```

Передаёт управление Platform::DestroyEvent с аргументами m_OSEventMem. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает Platform::DestroyEvent(m_OSEventMem)
```

<a id="sym-1197537"></a>

## MemPro::Event::Set

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 448 · function

```
void MemPro::Event::Set() const
```

Передаёт управление Platform::SetEvent с аргументами m_OSEventMem. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает Platform::SetEvent(m_OSEventMem)
```

<a id="sym-1197538"></a>

## MemPro::Event::Reset

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 454 · function

```
void MemPro::Event::Reset()
```

Передаёт управление Platform::SetEvent с аргументами m_OSEventMem. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает Platform::SetEvent(m_OSEventMem)
```

<a id="sym-1197539"></a>

## MemPro::Event::Wait

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 460 · function

```
int MemPro::Event::Wait(int timeout=-1) const
```

Возвращает результат Platform::WaitEvent с аргументами m_OSEventMem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает Platform::WaitEvent(m_OSEventMem, timeout)
```

<a id="sym-1197540"></a>

## MemPro::RingBuffer::Range::Range

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 494 · function

```
MemPro::RingBuffer::Range::Range()
```

AST · строки 494–494

```
494 Пустое тело функции.
```

<a id="sym-1197541"></a>

## MemPro::RingBuffer::Range::Range

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 495 · function

```
MemPro::RingBuffer::Range::Range(void * p,int s)
```

AST · строки 495–495

```
495 Инициализирует — : mp_Buffer(p), m_Size(s)
495 Пустое тело функции.
```

<a id="sym-1197542"></a>

## MemPro::RingBuffer::RingBuffer

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 502 · function

```
MemPro::RingBuffer::RingBuffer(char * p_buffer,int size)
```

AST · строки 502–514

```
503 Инициализирует — : m_Size(size), mp_Buffer(p_buffer), m_UsedRange(0), m_BytesRemovedEvent(false, true), m_BytesAddedEvent(false, true)
509 Вызывает MEMPRO_ASSERT(IsPow2(size))
511 Ветка препроцессора — #ifdef USE_CRITICAL_SECTIONS
512   Вызывает InitializeCriticalSection(&m_CriticalSection)
```

<a id="sym-1197543"></a>

## MemPro::RingBuffer::IsPow2

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 517 · function

```
bool MemPro::RingBuffer::IsPow2(int value)
```

AST · строки 517–520

```
519 Возвращает (value & (value-1)) == 0
```

<a id="sym-1197544"></a>

## MemPro::RingBuffer::GetSize

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 523 · function

```
int MemPro::RingBuffer::GetSize() const
```

AST · строки 523–526

```
525 Возвращает m_Size
```

<a id="sym-1197545"></a>

## MemPro::RingBuffer::Lock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 529 · function

```
void MemPro::RingBuffer::Lock() const
```

AST · строки 529–534

```
531 Ветка препроцессора — #ifdef USE_CRITICAL_SECTIONS
532   Вызывает EnterCriticalSection(&m_CriticalSection)
```

<a id="sym-1197546"></a>

## MemPro::RingBuffer::Release

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 537 · function

```
void MemPro::RingBuffer::Release() const
```

AST · строки 537–542

```
539 Ветка препроцессора — #ifdef USE_CRITICAL_SECTIONS
540   Вызывает LeaveCriticalSection(&m_CriticalSection)
```

<a id="sym-1197547"></a>

## MemPro::RingBuffer::GetRangeAtomic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 545 · function

```
int64 MemPro::RingBuffer::GetRangeAtomic() const
```

AST · строки 545–556

```
547 Ветка препроцессора — #ifdef USE_CRITICAL_SECTIONS
548   Вызывает Lock()
549   Объявляет — int64 range = m_UsedRange;
550   Вызывает Release()
551   Ветка препроцессора — #else
553     Объявляет — int64 range = Platform::MemProInterlockedExchangeAdd(const_cast<int64*>(&m_UsedRange), 0);
555 Возвращает range
```

<a id="sym-1197548"></a>

## MemPro::RingBuffer::GetFreeRange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 560 · function

```
Range MemPro::RingBuffer::GetFreeRange(int timeout=-1) const
```

AST · строки 560–582

```
562 Объявляет — int64 range = GetRangeAtomic();
563 Объявляет — int size = (int)(range & 0xffffffff);
566 Цикл с условием — while(size == m_Size)
568   Если (!m_BytesRemovedEvent.Wait(timeout))
569     Возвращает Range(NULL, 0)
571   Записывает в range значение GetRangeAtomic()
572   Записывает в size значение (int)(range & 0xffffffff)
575 Объявляет — int start = (int)((range >> 32) & 0xffffffff);
578 Объявляет — int free_start = (start + size) & (m_Size-1);
579 Объявляет — int free_size = free_start < start ? start - free_start : m_Size - free_start;
581 Возвращает Range(mp_Buffer + free_start, free_size)
```

<a id="sym-1197549"></a>

## MemPro::RingBuffer::GetAllocatedRange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 586 · function

```
Range MemPro::RingBuffer::GetAllocatedRange(int timeout=-1) const
```

AST · строки 586–612

```
588 Объявляет — int64 range = GetRangeAtomic();
590 Операция — MEMPRO_INSTRUCTION_BARRIER
592 Объявляет — int size = (int)(range & 0xffffffff);
595 Цикл с условием — while(!size)
597   Если (!m_BytesAddedEvent.Wait(timeout))
598     Возвращает Range(NULL, 0)
600   Записывает в range значение GetRangeAtomic()
601   Записывает в size значение (int)(range & 0xffffffff)
604 Объявляет — int start = (int)((range >> 32) & 0xffffffff);
607 Объявляет — int max_size = m_Size - start;
608 Если (size > max_size)
609   Записывает в size значение max_size
611 Возвращает Range(mp_Buffer + start, size)
```

<a id="sym-1197550"></a>

## MemPro::RingBuffer::Add

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 616 · function

```
void MemPro::RingBuffer::Add(int size)
```

AST · строки 616–638

```
618 Вызывает Lock()
620 Вызывает MEMPRO_ASSERT(size >= 0)
622 Объявляет — volatile int64 old_range;
623 Объявляет — int64 new_range;
625 Тело цикла — do
627   Записывает в old_range значение GetRangeAtomic()
629   Объявляет — int64 used_size = (old_range) & 0xffffffff;
630   Обновляет used_size операцией += с size
631   Записывает в new_range значение (old_range & 0xffffffff00000000LL) | used_size
625 Условие продолжения — (Platform::MemProInterlockedCompareExchange(&m_UsedRange, new_range, old_range) != old_range)
635 Вызывает m_BytesAddedEvent.Set()
637 Вызывает Release()
```

<a id="sym-1197551"></a>

## MemPro::RingBuffer::Remove

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 642 · function

```
void MemPro::RingBuffer::Remove(int size)
```

AST · строки 642–667

```
644 Вызывает Lock()
646 Вызывает MEMPRO_ASSERT(size >= 0)
648 Объявляет — volatile int64 old_range;
649 Объявляет — int64 new_range;
650 Объявляет — int mask = m_Size - 1;
652 Тело цикла — do
654   Записывает в old_range значение GetRangeAtomic()
656   Объявляет — int64 used_start = (old_range >> 32) & 0xffffffff;
657   Объявляет — int64 used_size = (old_range) & 0xffffffff;
658   Записывает в used_start значение (used_start + size) & mask
659   Обновляет used_size операцией -= с size
660   Записывает в new_range значение (used_start << 32) | used_size
652 Условие продолжения — (Platform::MemProInterlockedCompareExchange(&m_UsedRange, new_range, old_range) != old_range)
664 Вызывает m_BytesRemovedEvent.Set()
666 Вызывает Release()
```

<a id="sym-1197552"></a>

## MemPro::RingBuffer::GetUsedBytes

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 670 · function

```
int MemPro::RingBuffer::GetUsedBytes() const
```

AST · строки 670–673

```
672 Возвращает (int)(m_UsedRange & 0xffffffff)
```

<a id="sym-1197553"></a>

## MemPro::RingBuffer::Clear

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 676 · function

```
void MemPro::RingBuffer::Clear()
```

AST · строки 676–681

```
678 Записывает в m_UsedRange значение 0
679 Вызывает m_BytesRemovedEvent.Reset()
680 Вызывает m_BytesAddedEvent.Reset()
```

<a id="sym-1197554"></a>

## MemPro::Min

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 729 · function

```
int MemPro::Min(int a,int b)
```

AST · строки 729–729

```
729 Возвращает a < b ? a : b
```

<a id="sym-1197555"></a>

## MemPro::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 732 · function

```
void MemPro::SwapEndian(unsigned int & value)
```

Передаёт управление Platform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 732–735

```
734 Вызывает Platform::SwapEndian(value)
```

<a id="sym-1197556"></a>

## MemPro::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 738 · function

```
void MemPro::SwapEndian(uint64 & value)
```

Передаёт управление Platform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает Platform::SwapEndian(value)
```

<a id="sym-1197557"></a>

## MemPro::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 744 · function

```
void MemPro::SwapEndian(int64 & value)
```

AST · строки 744–747

```
746 Вызывает SwapEndian((uint64&)value)
```

<a id="sym-1197558"></a>

## MemPro::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 751 · function

```
void MemPro::SwapEndian(T & value)
```

AST · строки 751–755

```
753 Вызывает MEMPRO_ASSERT(sizeof(T) == sizeof(unsigned int))
754 Вызывает SwapEndian((unsigned int&)value)
```

<a id="sym-1197559"></a>

## MemPro::SwapEndianUInt64Array

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 758 · function

```
void MemPro::SwapEndianUInt64Array(void * p,int size)
```

AST · строки 758–765

```
760 Вызывает MEMPRO_ASSERT(size % 8 == 0)
761 Объявляет — uint64* p_uint64 = (uint64*)p;
762 Объявляет — uint64* p_end = p_uint64 + size/8;
763 Цикл с условием — while(p_uint64 != p_end)
764   Вызывает SwapEndian(*p_uint64++)
```

<a id="sym-1197560"></a>

## MemPro::GetTime

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 768 · function

```
int64 MemPro::GetTime()
```

Возвращает результат Platform::GetHiResTimer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает Platform::GetHiResTimer()
```

<a id="sym-1197561"></a>

## MemPro::GetTickFrequency

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 774 · function

```
int64 MemPro::GetTickFrequency()
```

Возвращает результат Platform::GetHiResTimerFrequency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает Platform::GetHiResTimerFrequency()
```

<a id="sym-1197562"></a>

## MemPro::SetThreadName

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 780 · function

```
void MemPro::SetThreadName(unsigned int thread_id,const char * p_name)
```

Передаёт управление Platform::SetThreadName с аргументами thread_id, p_name. Сам вызов записан как отдельная инструкция.

AST · строки 780–783

```
782 Вызывает Platform::SetThreadName(thread_id, p_name)
```

<a id="sym-1197563"></a>

## MemPro::SmallFastMemCpy

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 786 · function

```
void MemPro::SmallFastMemCpy(void * p_dst,void * p_src,int size)
```

AST · строки 786–797

```
788 Вызывает MEMPRO_ASSERT((((size_t)p_dst) & 3) == 0)
789 Вызывает MEMPRO_ASSERT((((size_t)p_src) & 3) == 0)
790 Вызывает MEMPRO_ASSERT((size & 3) == 0)
792 Объявляет — unsigned int uint_count = size / sizeof(unsigned int);
793 Объявляет — unsigned int* p_uint_dst = (unsigned int*)p_dst;
794 Объявляет — unsigned int* p_uint_src = (unsigned int*)p_src;
795 Цикл — for(unsigned int i=0; i<uint_count; ++i)
796   Записывает в *p_uint_dst++ значение *p_uint_src++
```

<a id="sym-1197564"></a>

## MemPro::ObfuscateAddress

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 862 · function

```
uint64 MemPro::ObfuscateAddress(uint64 addr)
```

AST · строки 862–867

```
864 Объявляет — const uint64 mask = 0x12345678abcdef12LL;
866 Возвращает addr ^ mask
```

<a id="sym-1197565"></a>

## MemPro::UnobfuscateAddress

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 870 · function

```
uint64 MemPro::UnobfuscateAddress(uint64 addr)
```

Возвращает результат ObfuscateAddress с аргументами addr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает ObfuscateAddress(addr)
```

<a id="sym-1197566"></a>

## MemPro::PacketHeader::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 882 · function

```
void MemPro::PacketHeader::SwapEndian()
```

AST · строки 882–886

```
884 Вызывает MemPro::SwapEndian(m_PacketType)
885 Вызывает MemPro::SwapEndian(m_Time)
```

<a id="sym-1197567"></a>

## MemPro::ConnectPacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 903 · function

```
void MemPro::ConnectPacket::SwapEndian()
```

AST · строки 903–909

```
905 Вызывает MemPro::SwapEndian(m_Version)
906 Вызывает MemPro::SwapEndian(m_ConnectTime)
907 Вызывает MemPro::SwapEndian(m_TickFrequency)
908 Вызывает MemPro::SwapEndian(m_PtrSize)
```

<a id="sym-1197568"></a>

## MemPro::AllocPacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 920 · function

```
void MemPro::AllocPacket::SwapEndian()
```

AST · строки 920–925

```
922 Вызывает MemPro::SwapEndian(m_Addr)
923 Вызывает MemPro::SwapEndian(m_Size)
924 Вызывает MemPro::SwapEndian(m_CallstackID)
```

<a id="sym-1197569"></a>

## MemPro::FreePacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 933 · function

```
void MemPro::FreePacket::SwapEndian()
```

Передаёт управление MemPro::SwapEndian с аргументами m_Addr. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает MemPro::SwapEndian(m_Addr)
```

<a id="sym-1197570"></a>

## MemPro::PageStatePacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 949 · function

```
void MemPro::PageStatePacket::SwapEndian()
```

AST · строки 949–957

```
951 Вызывает MemPro::SwapEndian(m_Addr)
952 Вызывает MemPro::SwapEndian(m_Size)
953 Вызывает MemPro::SwapEndian(m_State)
954 Вызывает MemPro::SwapEndian(m_Type)
955 Вызывает MemPro::SwapEndian(m_Protection)
956 Вызывает MemPro::SwapEndian(m_SendingMemory)
```

<a id="sym-1197571"></a>

## MemPro::VirtualMemStatsPacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 966 · function

```
void MemPro::VirtualMemStatsPacket::SwapEndian()
```

AST · строки 966–970

```
968 Вызывает MemPro::SwapEndian(m_Reserved)
969 Вызывает MemPro::SwapEndian(m_Committed)
```

<a id="sym-1197572"></a>

## MemPro::IgnoreMemRangePacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 979 · function

```
void MemPro::IgnoreMemRangePacket::SwapEndian()
```

AST · строки 979–983

```
981 Вызывает MemPro::SwapEndian(m_Addr)
982 Вызывает MemPro::SwapEndian(m_Size)
```

<a id="sym-1197573"></a>

## MemPro::TakeSnapshotPacket::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 991 · function

```
void MemPro::TakeSnapshotPacket::SwapEndian()
```

Передаёт управление MemPro::SwapEndian с аргументами m_IsMemorySnapshot. Сам вызов записан как отдельная инструкция.

AST · строки 991–994

```
993 Вызывает MemPro::SwapEndian(m_IsMemorySnapshot)
```

<a id="sym-1197574"></a>

## MemPro::Socket::Socket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1018 · prototype

```
MemPro::Socket::Socket()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197582)

<a id="sym-1197575"></a>

## MemPro::Socket::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1020 · prototype

```
void MemPro::Socket::Disconnect()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197974)

<a id="sym-1197576"></a>

## MemPro::Socket::Bind

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1022 · prototype

```
bool MemPro::Socket::Bind(const char * p_port)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197976)

<a id="sym-1197577"></a>

## MemPro::Socket::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1024 · prototype

```
bool MemPro::Socket::StartListening()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197975)

<a id="sym-1197578"></a>

## MemPro::Socket::Accept

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1026 · prototype

```
bool MemPro::Socket::Accept(Socket & client_socket)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197977)

<a id="sym-1197579"></a>

## MemPro::Socket::Receive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1028 · prototype

```
int MemPro::Socket::Receive(void * p_buffer,int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197979)

<a id="sym-1197580"></a>

## MemPro::Socket::Send

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1030 · prototype

```
bool MemPro::Socket::Send(void * p_buffer,int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197978)

<a id="sym-1197581"></a>

## MemPro::Socket::IsValid

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1032 · function

```
bool MemPro::Socket::IsValid() const
```

Возвращает результат Platform::IsValidSocket с аргументами m_OSSocketMem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1032–1032

```
1032 Возвращает Platform::IsValidSocket(m_OSSocketMem)
```

<a id="sym-1197582"></a>

## MemPro::Socket::Socket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1041 · function

```
MemPro::Socket::Socket()
```

AST · строки 1041–1044

```
1043 Вызывает Platform::CreateSocket(m_OSSocketMem, sizeof(m_OSSocketMem))
```

<a id="sym-1197583"></a>

## MemPro::Thread::Thread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1065 · prototype

```
MemPro::Thread::Thread()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197980)

<a id="sym-1197584"></a>

## MemPro::Thread::~Thread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1067 · prototype

```
MemPro::Thread::~Thread()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197981)

<a id="sym-1197585"></a>

## MemPro::Thread::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1069 · prototype

```
int MemPro::Thread::CreateThread(ThreadMain p_thread_main,void * p_param=NULL)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197982)

<a id="sym-1197586"></a>

## MemPro::Thread::IsAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1071 · function

```
bool MemPro::Thread::IsAlive() const
```

Возвращает результат Platform::IsThreadAlive с аргументами m_OSThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1071

```
1071 Возвращает Platform::IsThreadAlive(m_OSThread)
```

<a id="sym-1197587"></a>

## MemPro::File::File

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1099 · function

```
MemPro::File::File()
```

AST · строки 1099–1103

```
1100 Инициализирует — : m_Opened(false)
1102 Вызывает Platform::MemProCreateFile(m_OSFileMem, m_OSFileMemMaxSize)
```

<a id="sym-1197588"></a>

## MemPro::File::~File

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1106 · function

```
MemPro::File::~File()
```

Передаёт управление Platform::DestroyFile с аргументами m_OSFileMem. Сам вызов записан как отдельная инструкция.

AST · строки 1106–1109

```
1108 Вызывает Platform::DestroyFile(m_OSFileMem)
```

<a id="sym-1197589"></a>

## MemPro::File::OpenForWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1112 · function

```
bool MemPro::File::OpenForWrite(const char * p_filename)
```

AST · строки 1112–1119

```
1114 Вызывает MEMPRO_ASSERT(!m_Opened)
1116 Записывает в m_Opened значение Platform::OpenFileForWrite(m_OSFileMem, p_filename)
1118 Возвращает m_Opened
```

<a id="sym-1197590"></a>

## MemPro::File::Close

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1122 · function

```
void MemPro::File::Close()
```

AST · строки 1122–1129

```
1124 Вызывает MEMPRO_ASSERT(m_Opened)
1126 Вызывает Platform::CloseFile(m_OSFileMem)
1128 Записывает в m_Opened значение false
```

<a id="sym-1197591"></a>

## MemPro::File::Flush

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1132 · function

```
void MemPro::File::Flush()
```

AST · строки 1132–1137

```
1134 Вызывает MEMPRO_ASSERT(m_Opened)
1136 Вызывает Platform::FlushFile(m_OSFileMem)
```

<a id="sym-1197592"></a>

## MemPro::File::Write

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1140 · function

```
bool MemPro::File::Write(const void * p_data,int size)
```

AST · строки 1140–1145

```
1142 Вызывает MEMPRO_ASSERT(m_Opened)
1144 Возвращает Platform::WriteFile(m_OSFileMem, p_data, size)
```

<a id="sym-1197593"></a>

## VMem::SendStatsToMemPro

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1183 · prototype

```
void VMem::SendStatsToMemPro(void (* send_fn)(void *,int,void *),void * p_context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1771](symbols-1198.md#sym-1197670)

<a id="sym-1197594"></a>

## MemPro::InitialiseInternal

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1210 · prototype

```
void MemPro::InitialiseInternal()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197704)

Комментарий исходника

```
------------------------------------------------------------------------
```

<a id="sym-1197595"></a>

## MemPro::ToUInt64

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1244 · function

```
uint64 MemPro::ToUInt64(void * p)
```

AST · строки 1244–1252

```
1246 Ветка препроцессора — #ifdef MEMPRO64
1247   Возвращает (uint64)p
1248   Ветка препроцессора — #else
1249     Объявляет — unsigned int u = (unsigned int)p;
1250     Возвращает (uint64)u
```

<a id="sym-1197596"></a>

## MemPro::BaseAddressLookupFunction

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1270 · function

```
void MemPro::BaseAddressLookupFunction()
```

AST · строки 1270–1272

```
1271 Пустое тело функции.
```

<a id="sym-1197597"></a>

## MemPro::CMemPro::CMemPro

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1278 · prototype

```
MemPro::CMemPro::CMemPro()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197653)

<a id="sym-1197598"></a>

## MemPro::CMemPro::Initialise

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1280 · prototype

```
bool MemPro::CMemPro::Initialise()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197692)

<a id="sym-1197599"></a>

## MemPro::CMemPro::Shutdown

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1282 · prototype

```
void MemPro::CMemPro::Shutdown()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197693)

<a id="sym-1197600"></a>

## MemPro::CMemPro::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1284 · prototype

```
void MemPro::CMemPro::Disconnect(bool listen_for_new_connection)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197694)

<a id="sym-1197601"></a>

## MemPro::CMemPro::TrackAlloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1286 · prototype

```
void MemPro::CMemPro::TrackAlloc(void * p,size_t size,bool wait_for_connect)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197697)

<a id="sym-1197602"></a>

## MemPro::CMemPro::TrackFree

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1288 · prototype

```
void MemPro::CMemPro::TrackFree(void * p,bool wait_for_connect)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197698)

<a id="sym-1197603"></a>

## MemPro::CMemPro::StaticSendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1290 · prototype

```
void MemPro::CMemPro::StaticSendPageState(void * p,size_t size,PageState page_state,PageType page_type,unsigned int page_protection,bool send_page_mem,int page_size,void * p_context)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197701)

<a id="sym-1197604"></a>

## MemPro::CMemPro::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1292 · prototype

```
void MemPro::CMemPro::SendPageState(void * p,size_t size,PageState page_state,PageType page_type,unsigned int page_protection,bool send_page_mem,int page_size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197702)

<a id="sym-1197605"></a>

## MemPro::CMemPro::TakeSnapshot

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1294 · prototype

```
void MemPro::CMemPro::TakeSnapshot(bool send_memory)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197675)

<a id="sym-1197606"></a>

## MemPro::CMemPro::FlushDumpFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1296 · prototype

```
void MemPro::CMemPro::FlushDumpFile()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197676)

<a id="sym-1197607"></a>

## MemPro::CMemPro::SendThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1298 · prototype

```
int MemPro::CMemPro::SendThreadMain(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197679)

<a id="sym-1197608"></a>

## MemPro::CMemPro::ReceiveThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1301 · prototype

```
int MemPro::CMemPro::ReceiveThreadMain(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197681)

<a id="sym-1197609"></a>

## MemPro::CMemPro::WaitForConnectionThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1304 · prototype

```
int MemPro::CMemPro::WaitForConnectionThreadMain(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197691)

<a id="sym-1197610"></a>

## MemPro::CMemPro::Lock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1306 · function

```
void MemPro::CMemPro::Lock()
```

Передаёт управление m_CriticalSection.Enter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1306

```
1306 Вызывает m_CriticalSection.Enter()
```

<a id="sym-1197611"></a>

## MemPro::CMemPro::Release

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1308 · function

```
void MemPro::CMemPro::Release()
```

Передаёт управление m_CriticalSection.Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1308

```
1308 Вызывает m_CriticalSection.Leave()
```

<a id="sym-1197612"></a>

## MemPro::CMemPro::WaitForConnectionOnInitialise

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1310 · prototype

```
void MemPro::CMemPro::WaitForConnectionOnInitialise()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197703)

<a id="sym-1197613"></a>

## MemPro::CMemPro::IsPaused

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1312 · prototype

```
bool MemPro::CMemPro::IsPaused()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197699)

<a id="sym-1197614"></a>

## MemPro::CMemPro::SetPaused

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1314 · prototype

```
void MemPro::CMemPro::SetPaused(bool paused)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197700)

<a id="sym-1197615"></a>

## MemPro::CMemPro::GetStackTrace

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1317 · prototype

```
void MemPro::CMemPro::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197654)

<a id="sym-1197616"></a>

## MemPro::CMemPro::SendModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1319 · prototype

```
void MemPro::CMemPro::SendModuleInfo()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197686)

<a id="sym-1197617"></a>

## MemPro::CMemPro::SendExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1321 · prototype

```
void MemPro::CMemPro::SendExtraModuleInfo(int64 ModuleBase)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197682)

<a id="sym-1197618"></a>

## MemPro::CMemPro::SendString

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1323 · prototype

```
void MemPro::CMemPro::SendString(const char * p_str)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197683)

<a id="sym-1197619"></a>

## MemPro::CMemPro::StaticEnumerateLoadedModulesCallback

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1325 · prototype

```
void MemPro::CMemPro::StaticEnumerateLoadedModulesCallback(int64 module_base,const char * p_module_name,void * p_context)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197684)

<a id="sym-1197620"></a>

## MemPro::CMemPro::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1327 · prototype

```
void MemPro::CMemPro::EnumerateLoadedModulesCallback(int64 module_base,const char * p_module_name)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197685)

<a id="sym-1197621"></a>

## MemPro::CMemPro::StoreData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1329 · prototype

```
void MemPro::CMemPro::StoreData(const void * p_data,int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197657)

<a id="sym-1197622"></a>

## MemPro::CMemPro::BlockUntilSendThreadEmpty

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1331 · prototype

```
void MemPro::CMemPro::BlockUntilSendThreadEmpty()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197658)

<a id="sym-1197623"></a>

## MemPro::CMemPro::SendStoredData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1333 · prototype

```
void MemPro::CMemPro::SendStoredData()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197659)

<a id="sym-1197624"></a>

## MemPro::CMemPro::ClearStoreData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1335 · prototype

```
void MemPro::CMemPro::ClearStoreData()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197660)

<a id="sym-1197625"></a>

## MemPro::CMemPro::SendThreadStillAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1337 · prototype

```
bool MemPro::CMemPro::SendThreadStillAlive() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197662)

<a id="sym-1197626"></a>

## MemPro::CMemPro::FlushRingBufferForShutdown

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1339 · prototype

```
void MemPro::CMemPro::FlushRingBufferForShutdown()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197663)

<a id="sym-1197627"></a>

## MemPro::CMemPro::SendData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1341 · prototype

```
void MemPro::CMemPro::SendData(const void * p_data,int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197664)

<a id="sym-1197628"></a>

## MemPro::CMemPro::SocketSendData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1343 · prototype

```
bool MemPro::CMemPro::SocketSendData(const void * p_data,int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197678)

<a id="sym-1197629"></a>

## MemPro::CMemPro::StaticSendVMemStatsData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1345 · prototype

```
void MemPro::CMemPro::StaticSendVMemStatsData(void * p_data,int size,void * p_context)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197655)

<a id="sym-1197630"></a>

## MemPro::CMemPro::SendVMemStatsData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1347 · prototype

```
void MemPro::CMemPro::SendVMemStatsData(void * p_data,int size)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197656)

<a id="sym-1197631"></a>

## MemPro::CMemPro::SendData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1349 · prototype

```
void MemPro::CMemPro::SendData(unsigned int value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197665)

<a id="sym-1197632"></a>

## MemPro::CMemPro::SendPacketHeader

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1351 · prototype

```
void MemPro::CMemPro::SendPacketHeader(PacketType value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197666)

<a id="sym-1197633"></a>

## MemPro::CMemPro::SendStartMarker

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1353 · prototype

```
void MemPro::CMemPro::SendStartMarker()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197667)

<a id="sym-1197634"></a>

## MemPro::CMemPro::SendEndMarker

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1355 · prototype

```
void MemPro::CMemPro::SendEndMarker()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197668)

<a id="sym-1197635"></a>

## MemPro::CMemPro::Send

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1357 · prototype

```
void MemPro::CMemPro::Send(bool value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197661)

<a id="sym-1197636"></a>

## MemPro::CMemPro::Send

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1359 · function

```
void MemPro::CMemPro::Send(T & value)
```

AST · строки 1359–1359

```
1359 Вызывает SendData(&value, sizeof(value))
```

<a id="sym-1197637"></a>

## MemPro::CMemPro::Send

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1361 · function

```
void MemPro::CMemPro::Send(unsigned int value)
```

Передаёт управление SendData с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1361–1361

```
1361 Вызывает SendData(value)
```

<a id="sym-1197638"></a>

## MemPro::CMemPro::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1363 · prototype

```
void MemPro::CMemPro::SendPageState(bool send_memory)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197669)

<a id="sym-1197639"></a>

## MemPro::CMemPro::SendVMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1365 · prototype

```
void MemPro::CMemPro::SendVMemStats()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197670)

<a id="sym-1197640"></a>

## MemPro::CMemPro::SendVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1367 · prototype

```
void MemPro::CMemPro::SendVirtualMemStats()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197671)

<a id="sym-1197641"></a>

## MemPro::CMemPro::AllocateStackTraceData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1369 · prototype

```
void ** MemPro::CMemPro::AllocateStackTraceData()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197672)

<a id="sym-1197642"></a>

## MemPro::CMemPro::CaptureCallstack

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1371 · prototype

```
CallstackCapture MemPro::CMemPro::CaptureCallstack()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197673)

<a id="sym-1197643"></a>

## MemPro::CMemPro::SendCallstack

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1373 · prototype

```
int MemPro::CMemPro::SendCallstack(const CallstackCapture & callstack_capture)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197674)

<a id="sym-1197644"></a>

## MemPro::CMemPro::WaitForConnection

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1375 · prototype

```
bool MemPro::CMemPro::WaitForConnection()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197687)

<a id="sym-1197645"></a>

## MemPro::CMemPro::WaitForConnectionIfListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1377 · prototype

```
bool MemPro::CMemPro::WaitForConnectionIfListening()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197696)

<a id="sym-1197646"></a>

## MemPro::CMemPro::SendThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1379 · prototype

```
int MemPro::CMemPro::SendThreadMainStatic(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197677)

<a id="sym-1197647"></a>

## MemPro::CMemPro::ReceiveThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1381 · prototype

```
int MemPro::CMemPro::ReceiveThreadMainStatic(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197680)

<a id="sym-1197648"></a>

## MemPro::CMemPro::WaitForConnectionThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1383 · prototype

```
int MemPro::CMemPro::WaitForConnectionThreadMainStatic(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197688)

<a id="sym-1197649"></a>

## MemPro::CMemPro::PulseThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1385 · prototype

```
int MemPro::CMemPro::PulseThreadMainStatic(void * p_param)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197689)

<a id="sym-1197650"></a>

## MemPro::CMemPro::PulseThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1387 · prototype

```
void MemPro::CMemPro::PulseThreadMain()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197690)

<a id="sym-1197651"></a>

## MemPro::CMemPro::BlockUntilReadyToSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1389 · prototype

```
void MemPro::CMemPro::BlockUntilReadyToSend()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197695)

<a id="sym-1197652"></a>

## MemPro::GetMemPro

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1455 · function

```
CMemPro * MemPro::GetMemPro()
```

AST · строки 1455–1461

```
1457 Если (!gp_MemPro)
1458   Вызывает InitialiseInternal()
1460 Возвращает gp_MemPro
```

<a id="sym-1197653"></a>

## MemPro::CMemPro::CMemPro

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1464 · function

```
MemPro::CMemPro::CMemPro()
```

AST · строки 1464–1489

```
1465 Инициализирует — : m_RingBuffer(m_RingBufferMem, g_RingBufferSize), //-V670 m_Connected(false), m_ReadyToSend(false), m_InEvent(false), m_Paused(false), m_StartedListeningEvent(false, false), m_WaitForConnectThreadFinishedEvent(false, false), m_SendThreadFinishedEvent(true, false), m_ReceiveThreadFinishedEvent(true, false), m_MemProReadyToShutdownEvent(false, false), m_PulseThreadFinished(true, false), m_StartedListening(false), m_InitialConnectionTimedOut(false), m_LastPageStateSend(0), m_PageStateInterval(1000), m_LastVMemStatsSend(0), m_VMemStatsSendInterval(5000), m_WaitForConnect(false), mp_DataStoreHead(NULL), mp_DataStoreTail(NULL), m_FlushedRingBufferForShutdown(false), m_ModulesSent(0), m_ShuttingDown(false)
1488 Пустое тело функции.
```

<a id="sym-1197654"></a>

## MemPro::CMemPro::GetStackTrace

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1492 · function

```
void MemPro::CMemPro::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Передаёт управление Platform::GetStackTrace с аргументами stack, stack_size, hash. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1495

```
1494 Вызывает Platform::GetStackTrace(stack, stack_size, hash)
```

<a id="sym-1197655"></a>

## MemPro::CMemPro::StaticSendVMemStatsData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1498 · function

```
void MemPro::CMemPro::StaticSendVMemStatsData(void * p_data,int size,void * p_context)
```

AST · строки 1498–1502

```
1500 Объявляет — CMemPro* p_this = (CMemPro*)p_context;
1501 Вызывает p_this->SendVMemStatsData(p_data, size)
```

<a id="sym-1197656"></a>

## MemPro::CMemPro::SendVMemStatsData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1505 · function

```
void MemPro::CMemPro::SendVMemStatsData(void * p_data,int size)
```

AST · строки 1505–1512

```
1507 Объявляет — static char buffer[256];
1508 Вызывает MEMPRO_ASSERT(size <= (int)sizeof(buffer))
1509 Вызывает Platform::MemCpy(buffer, sizeof(buffer), p_data, size)
1510 Вызывает ENDIAN_TEST(SwapEndianUInt64Array(buffer, size))
1511 Вызывает SendData(buffer, size)
```

<a id="sym-1197657"></a>

## MemPro::CMemPro::StoreData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1515 · function

```
void MemPro::CMemPro::StoreData(const void * p_data,int size)
```

AST · строки 1515–1535

```
1517 Вызывает MEMPRO_ASSERT(size < m_DataStorePageSize - (int)sizeof(DataStorePageHeader))
1519 Если (!mp_DataStoreTail || mp_DataStoreTail->m_Size + size > m_DataStorePageSize)
1521   Объявляет — DataStorePageHeader* p_new_page = (DataStorePageHeader*)Allocator::Alloc(m_DataStorePageSize);
1522   Записывает в p_new_page->m_Size значение sizeof(DataStorePageHeader)
1523   Записывает в p_new_page->mp_Next значение NULL
1525   Если (mp_DataStoreTail)
1526     Записывает в mp_DataStoreTail->mp_Next значение p_new_page
1527   Иначе
1528     Записывает в mp_DataStoreHead значение p_new_page
1530   Записывает в mp_DataStoreTail значение p_new_page
1533 Вызывает memcpy((char*)mp_DataStoreTail + mp_DataStoreTail->m_Size, p_data, size)
1534 Обновляет mp_DataStoreTail->m_Size операцией += с size
```

<a id="sym-1197658"></a>

## MemPro::CMemPro::BlockUntilSendThreadEmpty

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1538 · function

```
void MemPro::CMemPro::BlockUntilSendThreadEmpty()
```

AST · строки 1538–1543

```
1541 Цикл с условием — while(m_Connected && m_RingBuffer.GetAllocatedRange(100).m_Size)
1542   Вызывает Platform::Sleep(100)
```

<a id="sym-1197659"></a>

## MemPro::CMemPro::SendStoredData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1546 · function

```
void MemPro::CMemPro::SendStoredData()
```

AST · строки 1546–1574

```
1548 Если (!m_Connected)
1549   Завершает вызов без значения
1551 Объявляет — DataStorePageHeader* p_page = mp_DataStoreHead;
1553 Если (p_page)
1555   Цикл с условием — while(p_page)
1557     Объявляет — DataStorePageHeader* p_next = p_page->mp_Next;
1559     Вызывает SendData((char*)p_page + sizeof(DataStorePageHeader), p_page->m_Size - sizeof(DataStorePageHeader))
1560     Вызывает Allocator::Free(p_page, m_DataStorePageSize)
1562     Записывает в p_page значение p_next
1565   Вызывает SendPacketHeader(EDataStoreEndPacket)
1566   Вызывает SendEndMarker()
1569 Ветка препроцессора — #ifndef MEMPRO_WRITE_DUMP
1570   Вызывает BlockUntilSendThreadEmpty()
1573 Записывает в mp_DataStoreHead значение mp_DataStoreTail = NULL
```

<a id="sym-1197660"></a>

## MemPro::CMemPro::ClearStoreData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1577 · function

```
void MemPro::CMemPro::ClearStoreData()
```

AST · строки 1577–1590

```
1579 Объявляет — DataStorePageHeader* p_page = mp_DataStoreHead;
1580 Цикл с условием — while(p_page)
1582   Объявляет — DataStorePageHeader* p_next = p_page->mp_Next;
1583   Вызывает Allocator::Free(p_page, m_DataStorePageSize)
1584   Записывает в p_page значение p_next
1587 Записывает в mp_DataStoreHead значение mp_DataStoreTail = NULL
1589 Вызывает m_CallstackSet.Clear()
```

<a id="sym-1197661"></a>

## MemPro::CMemPro::Send

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1593 · function

```
void MemPro::CMemPro::Send(bool value)
```

AST · строки 1593–1597

```
1595 Объявляет — unsigned int uint_value = value ? 1 : 0;
1596 Вызывает Send(uint_value)
```

<a id="sym-1197662"></a>

## MemPro::CMemPro::SendThreadStillAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1600 · function

```
bool MemPro::CMemPro::SendThreadStillAlive() const
```

Возвращает результат m_SendThread.IsAlive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1600–1603

```
1602 Возвращает m_SendThread.IsAlive()
```

<a id="sym-1197663"></a>

## MemPro::CMemPro::FlushRingBufferForShutdown

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1606 · function

```
void MemPro::CMemPro::FlushRingBufferForShutdown()
```

AST · строки 1606–1618

```
1608 Если (m_FlushedRingBufferForShutdown)
1609   Завершает вызов без значения
1610 Записывает в m_FlushedRingBufferForShutdown значение true
1612 Объявляет — RingBuffer::Range range = m_RingBuffer.GetAllocatedRange(100);
1613 Цикл с условием — while(range.m_Size)
1615   Вызывает SocketSendData(range.mp_Buffer, range.m_Size)
1616   Записывает в range значение m_RingBuffer.GetAllocatedRange(100)
```

<a id="sym-1197664"></a>

## MemPro::CMemPro::SendData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1621 · function

```
void MemPro::CMemPro::SendData(const void * p_data,int size)
```

AST · строки 1621–1659

```
1623 Вызывает MEMPRO_ASSERT((size & 3) == 0)
1625 Если (!m_Connected)
1627   Вызывает StoreData(p_data, size)
1628   Завершает вызов без значения
1631 Если (!SendThreadStillAlive())
1633   Вызывает FlushRingBufferForShutdown()
1634   Вызывает SocketSendData(p_data, size)
1636 Иначе
1638   Объявляет — int bytes_to_copy = size;
1639   Объявляет — char* p_src = (char*)p_data;
1640   Цикл с условием — while(bytes_to_copy)
1642     Объявляет — RingBuffer::Range range;
1643     Тело цикла — do
1644       Записывает в range значение m_RingBuffer.GetFreeRange(100)
1645       Если (!m_Connected)
1646         Завершает вызов без значения
1643     Условие продолжения — (!range.m_Size)
1648     Если (!m_Connected)
1649       Завершает вызов без значения
1651     Объявляет — int copy_size = Min(range.m_Size, bytes_to_copy);
1652     Вызывает SmallFastMemCpy(range.mp_Buffer, p_src, copy_size)
1653     Обновляет p_src операцией += с copy_size
1654     Обновляет bytes_to_copy операцией -= с copy_size
1656     Вызывает m_RingBuffer.Add(copy_size)
```

<a id="sym-1197665"></a>

## MemPro::CMemPro::SendData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1665 · function

```
void MemPro::CMemPro::SendData(unsigned int value)
```

AST · строки 1665–1698

```
1667 Если (!m_Connected)
1669   Вызывает StoreData(&value, sizeof(value))
1670   Завершает вызов без значения
1673 Если (!SendThreadStillAlive())
1675   Вызывает FlushRingBufferForShutdown()
1676   Вызывает SocketSendData(&value, sizeof(value))
1677   Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
1678     Вызывает g_DumpFile.Flush()
1681 Иначе
1683   Объявляет — RingBuffer::Range range;
1684   Тело цикла — do
1685     Записывает в range значение m_RingBuffer.GetFreeRange(100)
1686     Если (!m_Connected)
1687       Завершает вызов без значения
1684   Условие продолжения — (!range.m_Size)
1689   Если (!m_Connected)
1690     Завершает вызов без значения
1692   Вызывает MEMPRO_ASSERT(range.m_Size >= (int)sizeof(unsigned int))
1693   Вызывает MEMPRO_ASSERT((((size_t)range.mp_Buffer) & 3) == 0)
1694   Записывает в *(unsigned int*)range.mp_Buffer значение value
1696   Вызывает m_RingBuffer.Add(sizeof(value))
```

<a id="sym-1197666"></a>

## MemPro::CMemPro::SendPacketHeader

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1701 · function

```
void MemPro::CMemPro::SendPacketHeader(PacketType value)
```

AST · строки 1701–1710

```
1703 Вызывает SendStartMarker()
1705 Объявляет — PacketHeader header;
1706 Записывает в header.m_PacketType значение value
1707 Записывает в header.m_Time значение GetTime()
1709 Вызывает Send(header)
```

<a id="sym-1197667"></a>

## MemPro::CMemPro::SendStartMarker

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1713 · function

```
void MemPro::CMemPro::SendStartMarker()
```

AST · строки 1713–1720

```
1715 Ветка препроцессора — #ifdef PACKET_START_END_MARKERS
1716   Объявляет — unsigned int start_marker = 0xabcdef01;
1717   Вызывает ENDIAN_TEST(Platform::SwapEndian(start_marker))
1718   Вызывает Send(start_marker)
```

<a id="sym-1197668"></a>

## MemPro::CMemPro::SendEndMarker

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1723 · function

```
void MemPro::CMemPro::SendEndMarker()
```

AST · строки 1723–1730

```
1725 Ветка препроцессора — #ifdef PACKET_START_END_MARKERS
1726   Объявляет — unsigned int end_marker = 0xaabbccdd;
1727   Вызывает ENDIAN_TEST(Platform::SwapEndian(end_marker))
1728   Вызывает Send(end_marker)
```

<a id="sym-1197669"></a>

## MemPro::CMemPro::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1733 · function

```
void MemPro::CMemPro::SendPageState(bool send_memory)
```

AST · строки 1733–1750

```
1735 Объявляет — CriticalSectionScope lock(m_CriticalSection);
1737 Вызывает SendPacketHeader(EPageStateStartPacket)
1738 Вызывает SendEndMarker()
1740 Вызывает Platform::SendPageState(send_memory, StaticSendPageState, this)
1742 Вызывает SendPacketHeader(EPageStateEndPacket)
1744 Объявляет — IgnoreMemRangePacket range_packet;
1745 Записывает в range_packet.m_Addr значение ToUInt64(m_RingBufferMem)
1746 Записывает в range_packet.m_Size значение sizeof(m_RingBufferMem)
1747 Вызывает Send(range_packet)
1749 Вызывает SendEndMarker()
```

<a id="sym-1197670"></a>

## MemPro::CMemPro::SendVMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1753 · function

```
void MemPro::CMemPro::SendVMemStats()
```

AST · строки 1753–1773

```
1755 Ветка препроцессора — #ifdef VMEM_ENABLE_STATS
1756   Операция — struct MemProPacketHeader { PacketType m_PacketType; int m_Padding; int64 m_Time; }
1762   Объявляет — MemProPacketHeader header;
1763   Записывает в header.m_PacketType значение EVMemStats
1764   Записывает в header.m_Padding значение 0
1765   Записывает в header.m_Time значение GetTime()
1767   Вызывает Send(header)
1769   Вызывает Send(header.m_Time)
1771   Вызывает VMem::SendStatsToMemPro(StaticSendVMemStatsData, this)
```

<a id="sym-1197671"></a>

## MemPro::CMemPro::SendVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1776 · function

```
void MemPro::CMemPro::SendVirtualMemStats()
```

AST · строки 1776–1792

```
1778 Объявляет — size_t reserved = 0;
1779 Объявляет — size_t committed = 0;
1781 Вызывает Platform::GetVirtualMemStats(reserved, committed)
1783 Вызывает SendPacketHeader(EVirtualMemStats)
1785 Объявляет — VirtualMemStatsPacket packet;
1786 Записывает в packet.m_Reserved значение reserved
1787 Записывает в packet.m_Committed значение committed
1788 Вызывает ENDIAN_TEST(packet.SwapEndian())
1789 Вызывает Send(packet)
1791 Вызывает SendEndMarker()
```

<a id="sym-1197672"></a>

## MemPro::CMemPro::AllocateStackTraceData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1795 · function

```
void ** MemPro::CMemPro::AllocateStackTraceData()
```

AST · строки 1795–1799

```
1797 Объявляет — CriticalSectionScope lock(m_CriticalSection);
1798 Возвращает (void**)m_BlockAllocator.Alloc(Platform::GetStackTraceSize()*sizeof(void*))
```

<a id="sym-1197673"></a>

## MemPro::CMemPro::CaptureCallstack

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1802 · function

```
CallstackCapture MemPro::CMemPro::CaptureCallstack()
```

AST · строки 1802–1827

```
1804 Объявляет — CallstackCapture callstack;
1806 Записывает в callstack.mp_Stack значение g_CallstackDataTLS
1807 Если (!callstack.mp_Stack)
1809   Записывает в callstack.mp_Stack значение AllocateStackTraceData()
1810   Записывает в g_CallstackDataTLS значение callstack.mp_Stack
1813 Записывает в callstack.m_Hash значение 0
1814 Записывает в callstack.m_Size значение 0
1815 Вызывает GetStackTrace(callstack.mp_Stack, callstack.m_Size, callstack.m_Hash)
1817 Объявляет — const int ignore_count = 2;
1819 Обновляет callstack.m_Size операцией -= с ignore_count
1820 Если (callstack.m_Size <= 0)
1822   Записывает в callstack.mp_Stack[0] значение (void*)-1
1823   Записывает в callstack.m_Size значение 1
1826 Возвращает callstack
```

<a id="sym-1197674"></a>

## MemPro::CMemPro::SendCallstack

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1830 · function

```
int MemPro::CMemPro::SendCallstack(const CallstackCapture & callstack_capture)
```

AST · строки 1830–1871

```
1832 Объявляет — void** p_stack = callstack_capture.mp_Stack;
1833 Объявляет — int stack_size = callstack_capture.m_Size;
1834 Объявляет — int hash = callstack_capture.m_Hash;
1836 Ветка препроцессора — #ifdef MEMPRO64
1837   Объявляет — uint64* stack64 = (uint64*)p_stack;
1838   Ветка препроцессора — #else
1839     Объявляет — static uint64 stack64_static[STACK_TRACE_SIZE];
1840     Цикл — for(int i=0; i<stack_size; ++i)
1841       Записывает в stack64_static[i] значение ToUInt64(p_stack[i])
1842     Объявляет — uint64* stack64 = stack64_static;
1845 Объявляет — Callstack* p_callstack = m_CallstackSet.Get(stack64, stack_size, hash);
1847 Если (!p_callstack)
1849   Записывает в p_callstack значение m_CallstackSet.Add(stack64, stack_size, hash)
1851   Вызывает SendPacketHeader(ECallstackPacket)
1853   Объявляет — int callstack_id = p_callstack->m_ID;
1854   Ветка препроцессора — #ifdef TEST_ENDIAN
1855     Вызывает Platform::SwapEndian(callstack_id)
1857   Вызывает Send(callstack_id)
1859   Объявляет — int send_stack_size = stack_size;
1860   Ветка препроцессора — #ifdef TEST_ENDIAN
1861     Цикл — for(int i=0; i<stack_size; ++i)
1861       Вызывает Platform::SwapEndian(stack64[i])
1862     Вызывает Platform::SwapEndian(send_stack_size)
1864   Вызывает Send(send_stack_size)
1865   Вызывает SendData(stack64, stack_size*sizeof(uint64))
1867   Вызывает SendEndMarker()
1870 Возвращает p_callstack->m_ID
```

<a id="sym-1197675"></a>

## MemPro::CMemPro::TakeSnapshot

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1874 · function

```
void MemPro::CMemPro::TakeSnapshot(bool send_memory)
```

AST · строки 1874–1888

```
1876 Вызывает SendPageState(send_memory)
1879 Объявляет — CriticalSectionScope lock(m_CriticalSection);
1881 Вызывает SendPacketHeader(ETakeSnapshot)
1883 Объявляет — TakeSnapshotPacket packet;
1884 Записывает в packet.m_IsMemorySnapshot значение send_memory
1885 Вызывает ENDIAN_TEST(packet.SwapEndian())
1886 Вызывает Send(packet)
```

<a id="sym-1197676"></a>

## MemPro::CMemPro::FlushDumpFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1891 · function

```
void MemPro::CMemPro::FlushDumpFile()
```

AST · строки 1891–1898

```
1893 Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
1894   Объявляет — CriticalSectionScope lock(m_CriticalSection);
1896   Вызывает g_DumpFile.Flush()
```

<a id="sym-1197677"></a>

## MemPro::CMemPro::SendThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1901 · function

```
int MemPro::CMemPro::SendThreadMainStatic(void * p_param)
```

Возвращает результат gp_MemPro->SendThreadMain с аргументами p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1901–1904

```
1903 Возвращает gp_MemPro->SendThreadMain(p_param)
```

<a id="sym-1197678"></a>

## MemPro::CMemPro::SocketSendData

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1907 · function

```
bool MemPro::CMemPro::SocketSendData(const void * p_data,int size)
```

AST · строки 1907–1916

```
1909 Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
1910   Объявляет — bool result = g_DumpFile.Write(p_data, size);
1911   Вызывает MEMPRO_ASSERT(result)
1912   Возвращает true
1913   Ветка препроцессора — #else
1914     Возвращает m_ClientSocket.Send((void*)p_data, size)
```

<a id="sym-1197679"></a>

## MemPro::CMemPro::SendThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1919 · function

```
int MemPro::CMemPro::SendThreadMain(void * p_param)
```

AST · строки 1919–1945

```
1921 Цикл с условием — while(m_Connected)
1923   Объявляет — RingBuffer::Range range;
1924   Тело цикла — do
1925     Записывает в range значение m_RingBuffer.GetAllocatedRange(100)
1926     Если (!m_Connected)
1928       Вызывает m_SendThreadFinishedEvent.Set()
1929       Возвращает 0
1924   Условие продолжения — (!range.m_Size)
1933   Если (!SocketSendData(range.mp_Buffer, range.m_Size))
1935     Вызывает m_SendThreadFinishedEvent.Set()
1936     Вызывает Disconnect(true)
1937     Возвращает 0
1940   Вызывает m_RingBuffer.Remove(range.m_Size)
1943 Вызывает m_SendThreadFinishedEvent.Set()
1944 Возвращает 0
```

<a id="sym-1197680"></a>

## MemPro::CMemPro::ReceiveThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1949 · function

```
int MemPro::CMemPro::ReceiveThreadMainStatic(void * p_param)
```

Возвращает результат gp_MemPro->ReceiveThreadMain с аргументами p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1949–1952

```
1951 Возвращает gp_MemPro->ReceiveThreadMain(p_param)
```

<a id="sym-1197681"></a>

## MemPro::CMemPro::ReceiveThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1957 · function

```
int MemPro::CMemPro::ReceiveThreadMain(void * p_param)
```

AST · строки 1957–1980

```
1959 Цикл с условием — while(m_Connected)
1961   Объявляет — unsigned int flag = 0;
1963   Если (m_ClientSocket.Receive(&flag, sizeof(flag)) != sizeof(flag))
1965     Вызывает m_ReceiveThreadFinishedEvent.Set()
1966     Вызывает Disconnect(true)
1967     Возвращает 0
1970   Выбор ветви — switch(flag)
1972     Ветка SendPageData
1972       Вызывает SendPageState(false/*send_memory*/)
1972       Выходит из ближайшего цикла или switch — break;
1973     Ветка SendPageDataWithMemory
1973       Вызывает SendPageState(true/*send memory*/)
1973       Выходит из ближайшего цикла или switch — break;
1974     Ветка EShutdownComplete
1974       Вызывает m_MemProReadyToShutdownEvent.Set()
1974       Выходит из ближайшего цикла или switch — break;
1978 Вызывает m_ReceiveThreadFinishedEvent.Set()
1979 Возвращает 0
```

<a id="sym-1197682"></a>

## MemPro::CMemPro::SendExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 1993 · function

```
void MemPro::CMemPro::SendExtraModuleInfo(int64 ModuleBase)
```

AST · строки 1993–2019

```
1995 Объявляет — int age = 0;
1996 Объявляет — MemProGUID signature;
1997 Объявляет — char pdb_filename[512] = { 0 };
1999 Объявляет — bool get_extra_modules_result = Platform::GetExtraModuleInfo( ModuleBase, age, &signature, sizeof(signature), pdb_filename, sizeof(pdb_filename));
2007 Если (get_extra_modules_result)
2009   Вызывает Send(true)
2010   Вызывает Send(age)
2011   Вызывает Send(signature)
2012   Вызывает SendString(pdb_filename)
2014 Иначе
2017   Вызывает Send(false)
```

<a id="sym-1197683"></a>

## MemPro::CMemPro::SendString

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2022 · function

```
void MemPro::CMemPro::SendString(const char * p_str)
```

AST с фрагментами · строки 2022–2037

```
2024 Объявляет — const int max_path_len = 1024;
2025 Объявляет — int len = (int)strlen(p_str) + 1;
2026 Вызывает MEMPRO_ASSERT(len <= max_path_len)
2029 Объявляет — static char temp[max_path_len+1]
2029 Вызывает MEMPRO_ALIGN_SUFFIX(16)
2030 Вызывает memset(temp, 0, sizeof(temp))
2031 Вызывает memcpy(temp, p_str, len)
2033 Объявляет — int rounded_len = ((int)len + 3) & ~3;
2034 Вызывает Send(rounded_len)
2036 Вызывает SendData(temp, rounded_len)
```

<a id="sym-1197684"></a>

## MemPro::CMemPro::StaticEnumerateLoadedModulesCallback

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2040 · function

```
void MemPro::CMemPro::StaticEnumerateLoadedModulesCallback(int64 module_base,const char * p_module_name,void * p_context)
```

AST · строки 2040–2044

```
2042 Объявляет — CMemPro* p_this = (CMemPro*)p_context;
2043 Вызывает p_this->EnumerateLoadedModulesCallback(module_base, p_module_name)
```

<a id="sym-1197685"></a>

## MemPro::CMemPro::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2047 · function

```
void MemPro::CMemPro::EnumerateLoadedModulesCallback(int64 module_base,const char * p_module_name)
```

AST · строки 2047–2064

```
2049 Вызывает Send(module_base)
2053 Если (module_base == 0xabcdefabcdef1LL)
2055   Объявляет — int64 function_lookup_address = (int64)BaseAddressLookupFunction;
2056   Вызывает Send(function_lookup_address)
2059 Вызывает SendString(p_module_name)
2061 Вызывает SendExtraModuleInfo(module_base)
2063 Операция — ++m_ModulesSent
```

<a id="sym-1197686"></a>

## MemPro::CMemPro::SendModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2067 · function

```
void MemPro::CMemPro::SendModuleInfo()
```

AST · строки 2067–2082

```
2069 Вызывает Send(true)
2072 Объявляет — uint64 extra_module_info = 0xabcdef;
2073 Вызывает Send(extra_module_info)
2075 Записывает в m_ModulesSent значение 0
2078 Вызывает Platform::MemProEnumerateLoadedModules(StaticEnumerateLoadedModulesCallback, this)
2080 Объявляет — uint64 terminator = 0xffffffffffffffffULL;
2081 Вызывает Send(terminator)
```

<a id="sym-1197687"></a>

## MemPro::CMemPro::WaitForConnection

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2085 · function

```
bool MemPro::CMemPro::WaitForConnection()
```

AST · строки 2085–2196

```
2087 Вызывает m_CriticalSection.Enter()
2089 Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
2090   Объявляет — char dump_filename[256];
2091   Вызывает Platform::GetDumpFilename(dump_filename, 256)
2093   Объявляет — char log_message[256];
2094   Вызывает Platform::SPrintF(log_message, (int)sizeof(log_message), "MemPro writing to dump file %s\n", dump_filename)
2095   Вызывает Platform::DebugWrite(log_message)
2097   Объявляет — bool open_result = g_DumpFile.OpenForWrite(dump_filename);
2098   Вызывает MEMPRO_ASSERT(open_result)
2100   Записывает в m_Connected значение true
2102   Вызывает m_SendThreadFinishedEvent.Reset()
2105   Объявляет — int thread_id = m_SendThread.CreateThread(SendThreadMainStatic);
2106   Вызывает SetThreadName(thread_id, "MemPro write thread")
2107   Ветка препроцессора — #else
2108     Объявляет — char log_message[256];
2109     Вызывает Platform::SPrintF(log_message, sizeof(log_message), "MemPro listening on port %s\n", g_DefaultPort)
2110     Вызывает Platform::DebugWrite(log_message)
2113     Если (m_ListenSocket.IsValid() && !m_ListenSocket.StartListening())
2115       Вызывает m_WaitForConnectThreadFinishedEvent.Set()
2116       Вызывает Shutdown()
2117       Вызывает m_CriticalSection.Leave()
2118       Возвращает false
2121     Записывает в m_StartedListening значение true
2122     Вызывает m_StartedListeningEvent.Set()
2125     Объявляет — bool accepted = false;
2126     Если (m_ListenSocket.IsValid())
2128       Вызывает m_CriticalSection.Leave()
2129       Записывает в accepted значение m_ListenSocket.Accept(m_ClientSocket)
2131       Если (!accepted)
2133         Объявляет — bool shutting_down = m_ShuttingDown;
2134         Вызывает m_WaitForConnectThreadFinishedEvent.Set()
2135         Если (!shutting_down)
2137           Вызывает m_CriticalSection.Enter()
2138           Вызывает Shutdown()
2139           Вызывает m_CriticalSection.Leave()
2141         Возвращает false
2145     Вызывает m_CriticalSection.Enter()
2147     Записывает в m_Connected значение true
2149     Вызывает m_SendThreadFinishedEvent.Reset()
2150     Вызывает m_ReceiveThreadFinishedEvent.Reset()
2153     Объявляет — int send_thread_id = m_SendThread.CreateThread(SendThreadMainStatic);
2154     Вызывает SetThreadName(send_thread_id, "MemPro send thread")
2157     Объявляет — int receive_thread_id = m_ReceiveThread.CreateThread(ReceiveThreadMainStatic);
2158     Вызывает SetThreadName(receive_thread_id, "MemPro receive thread")
2161 Объявляет — unsigned int endian_key = (unsigned int)EndianKey;
2162 Вызывает ENDIAN_TEST(Platform::SwapEndian(endian_key))
2163 Вызывает Send(endian_key)
2166 Объявляет — ConnectPacket connect_packet;
2167 Записывает в connect_packet.m_Padding значение 0xabcdabcd
2168 Записывает в connect_packet.m_Version значение MemPro::Version
2169 Записывает в connect_packet.m_TickFrequency значение GetTickFrequency()
2170 Записывает в connect_packet.m_ConnectTime значение GetTime()
2172 Записывает в connect_packet.m_PtrSize значение sizeof(void*)
2174 Записывает в connect_packet.m_Platform значение Platform::GetPlatform()
2176 Вызывает ENDIAN_TEST(connect_packet.SwapEndian())
2177 Вызывает Send(connect_packet)
2179 Вызывает SendModuleInfo()
2181 Вызывает Platform::MemProMemoryBarrier()
2183 Вызывает SendStoredData()
2185 Записывает в m_ReadyToSend значение true
2187 Вызывает m_WaitForConnectThreadFinishedEvent.Set()
2188 Вызывает m_CriticalSection.Leave()
2191 Вызывает m_PulseThreadFinished.Reset()
2192 Объявляет — int pulse_thread_id = m_PulseThread.CreateThread(PulseThreadMainStatic);
2193 Вызывает SetThreadName(pulse_thread_id, "MemPro pulse thread")
2195 Возвращает true
```

<a id="sym-1197688"></a>

## MemPro::CMemPro::WaitForConnectionThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2199 · function

```
int MemPro::CMemPro::WaitForConnectionThreadMainStatic(void * p_param)
```

Возвращает результат gp_MemPro->WaitForConnectionThreadMain с аргументами p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2199–2202

```
2201 Возвращает gp_MemPro->WaitForConnectionThreadMain(p_param)
```

<a id="sym-1197689"></a>

## MemPro::CMemPro::PulseThreadMainStatic

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2205 · function

```
int MemPro::CMemPro::PulseThreadMainStatic(void * p_param)
```

AST · строки 2205–2209

```
2207 Вызывает gp_MemPro->PulseThreadMain()
2208 Возвращает 0
```

<a id="sym-1197690"></a>

## MemPro::CMemPro::PulseThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2212 · function

```
void MemPro::CMemPro::PulseThreadMain()
```

AST · строки 2212–2229

```
2214 Цикл с условием — while(m_Connected)
2217   Объявляет — CriticalSectionScope lock(m_CriticalSection);
2218   Если (!m_Connected)
2219     Выходит из ближайшего цикла или switch — break;
2221   Вызывает SendPacketHeader(EPulsePacket)
2222   Вызывает SendEndMarker()
2225   Вызывает Platform::Sleep(1000)
2228 Вызывает m_PulseThreadFinished.Set()
```

<a id="sym-1197691"></a>

## MemPro::CMemPro::WaitForConnectionThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2232 · function

```
int MemPro::CMemPro::WaitForConnectionThreadMain(void * p_param)
```

AST · строки 2232–2253

```
2234 Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
2235   Вызывает Platform::Sleep(MEMPRO_INIT_DELAY)
2236   Ветка препроцессора — #else
2237     Если (!m_ListenSocket.IsValid())
2239       Вызывает Platform::Sleep(MEMPRO_INIT_DELAY)
2241       Объявляет — bool bind_result = m_ListenSocket.Bind(g_DefaultPort);
2243       Если (!bind_result)
2244         Вызывает Platform::DebugWrite("MemPro ERROR: Failed to bind port. This usually means that another process is already running with MemPro enabled.\n")
2245       Вызывает MEMPRO_ASSERT(bind_result)
2246       Если (!bind_result)
2247         Возвращает 0
2250 Вызывает WaitForConnection()
2252 Возвращает 0
```

<a id="sym-1197692"></a>

## MemPro::CMemPro::Initialise

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2256 · function

```
bool MemPro::CMemPro::Initialise()
```

AST · строки 2256–2261

```
2258 Вызывает m_WaitForConnectionThread.CreateThread(WaitForConnectionThreadMainStatic)
2260 Возвращает true
```

<a id="sym-1197693"></a>

## MemPro::CMemPro::Shutdown

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2264 · function

```
void MemPro::CMemPro::Shutdown()
```

AST · строки 2264–2301

```
2266 Записывает в m_ShuttingDown значение true
2269 Если (m_SendThread.IsAlive())
2271   Вызывает SendPacketHeader(ERequestShutdown)
2272   Вызывает SendEndMarker()
2273   Вызывает m_MemProReadyToShutdownEvent.Wait(10 * 1000)
2276   Вызывает m_CriticalSection.Leave()
2277   Вызывает m_StartedListeningEvent.Wait()
2278   Вызывает m_CriticalSection.Enter()
2280   Если (m_WaitForConnect)
2282     Вызывает BlockUntilReadyToSend()
2283     Вызывает BlockUntilSendThreadEmpty()
2287 Вызывает Disconnect(false/*listen_for_new_connection*/)
2289 Вызывает m_CriticalSection.Leave()
2290 Вызывает m_PulseThreadFinished.Wait()
2291 Вызывает m_CriticalSection.Enter()
2293 Ветка препроцессора — #ifndef MEMPRO_WRITE_DUMP
2294   Вызывает m_ListenSocket.Disconnect()
2296   Если (m_WaitForConnectionThread.IsAlive())
2297     Вызывает m_WaitForConnectThreadFinishedEvent.Wait(1000)
2299   Вызывает Platform::UninitialiseSockets()
```

<a id="sym-1197694"></a>

## MemPro::CMemPro::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2304 · function

```
void MemPro::CMemPro::Disconnect(bool listen_for_new_connection)
```

AST · строки 2304–2346

```
2306 Объявляет — CriticalSectionScope lock(m_DisconnectCriticalSection);
2308 Если (m_Connected)
2310   Записывает в m_ReadyToSend значение false
2311   Записывает в m_Connected значение false
2314   Вызывает m_SendThreadFinishedEvent.Wait()
2315   Вызывает m_SendThreadFinishedEvent.Reset()
2317   Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
2318     Вызывает g_DumpFile.Close()
2319     Ветка препроцессора — #else
2321       Вызывает m_ClientSocket.Disconnect()
2324       Вызывает m_ReceiveThreadFinishedEvent.Wait()
2325       Вызывает m_ReceiveThreadFinishedEvent.Reset()
2328   Вызывает m_CallstackSet.Clear()
2330   Вызывает m_RingBuffer.Clear()
2332   Ветка препроцессора — #ifndef MEMPRO_WRITE_DUMP
2333     Если (listen_for_new_connection)
2335       Объявляет — CriticalSectionScope lock2(m_CriticalSection);
2338       Вызывает m_ListenSocket.Disconnect()
2339       Вызывает m_StartedListeningEvent.Reset()
2340       Записывает в m_StartedListening значение false
2341       Записывает в m_InitialConnectionTimedOut значение false
2342       Вызывает m_WaitForConnectionThread.CreateThread(WaitForConnectionThreadMainStatic)
```

<a id="sym-1197695"></a>

## MemPro::CMemPro::BlockUntilReadyToSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2349 · function

```
void MemPro::CMemPro::BlockUntilReadyToSend()
```

AST · строки 2349–2377

```
2351 Ветка препроцессора — #ifndef MEMPRO_WRITE_DUMP
2352   Если (m_ListenSocket.IsValid())
2354     Вызывает Platform::DebugWrite("Waiting for connection to MemPro...\n")
2356     Объявляет — int64 start_time = GetTime();
2357     Цикл с условием — while(!m_ReadyToSend && m_ListenSocket.IsValid() && (m_WaitForConnect || ((GetTime() - start_time) / (double)GetTickFrequency()) * 1000 < MEMPRO_CONNECT_TIMEOUT))
2360       Вызывает m_CriticalSection.Leave()
2361       Вызывает Platform::Sleep(100)
2362       Вызывает m_CriticalSection.Enter()
2365     Если (m_ReadyToSend)
2367       Вызывает Platform::DebugWrite("Connected to MemPro!\n")
2369     Иначе
2371       Записывает в m_InitialConnectionTimedOut значение true
2372       Вызывает ClearStoreData()
2373       Вызывает Platform::DebugWrite("Failed to connect to MemPro\n")
```

<a id="sym-1197696"></a>

## MemPro::CMemPro::WaitForConnectionIfListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2381 · function

```
bool MemPro::CMemPro::WaitForConnectionIfListening()
```

AST · строки 2381–2399

```
2383 Ветка препроцессора — #ifdef MEMPRO_WRITE_DUMP
2384   Возвращает true
2385   Ветка препроцессора — #else
2386     Если (!m_ReadyToSend && !m_InitialConnectionTimedOut)
2388       Объявляет — CriticalSectionScope lock(m_CriticalSection);
2391       Если (!m_StartedListening)
2392         Возвращает true
2394       Вызывает BlockUntilReadyToSend()
2397     Возвращает m_ReadyToSend
```

<a id="sym-1197697"></a>

## MemPro::CMemPro::TrackAlloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2402 · function

```
void MemPro::CMemPro::TrackAlloc(void * p,size_t size,bool wait_for_connect)
```

AST с фрагментами · строки 2402–2453

```
2404 Если (m_Paused)
2405   Завершает вызов без значения
2407 Записывает в m_WaitForConnect значение wait_for_connect
2409 Если (!WaitForConnectionIfListening())
2410   Завершает вызов без значения
2412 Объявляет — CallstackCapture callstack_capture = CaptureCallstack();
2414 Объявляет — CriticalSectionScope lock(m_CriticalSection);
2416 Ветка препроцессора — #ifndef MEMPRO_WRITE_DUMP
2417   Если (m_ListenSocket.IsValid())
2417     Операция — 
2420 Объявляет — int now = (int)((Platform::GetHiResTimer() * 1000) / Platform::GetHiResTimerFrequency());
2421 Если (now - m_LastPageStateSend > m_PageStateInterval)
2423   Вызывает SendVirtualMemStats()
2424   Записывает в m_LastPageStateSend значение now
2427 Если (now - m_LastVMemStatsSend > m_VMemStatsSendInterval)
2429   Вызывает SendVMemStats()
2430   Записывает в m_LastVMemStatsSend значение now
2434 Если (m_InEvent)
2435   Завершает вызов без значения
2436 Записывает в m_InEvent значение true
2438 Объявляет — int callstack_id = SendCallstack(callstack_capture);
2440 Вызывает SendPacketHeader(EAllocPacket)
2442 Объявляет — AllocPacket packet;
2443 Записывает в packet.m_Addr значение ObfuscateAddress(ToUInt64(p))
2444 Записывает в packet.m_Size значение size
2445 Записывает в packet.m_CallstackID значение callstack_id
2446 Записывает в packet.m_Padding значение 0xef12ef12
2447 Вызывает ENDIAN_TEST(packet.SwapEndian())
2448 Вызывает Send(packet)
2450 Вызывает SendEndMarker()
2452 Записывает в m_InEvent значение false
```

<a id="sym-1197698"></a>

## MemPro::CMemPro::TrackFree

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2456 · function

```
void MemPro::CMemPro::TrackFree(void * p,bool wait_for_connect)
```

AST · строки 2456–2482

```
2458 Если (m_Paused)
2459   Завершает вызов без значения
2461 Записывает в m_WaitForConnect значение wait_for_connect
2463 Если (!WaitForConnectionIfListening())
2464   Завершает вызов без значения
2466 Объявляет — CriticalSectionScope lock(m_CriticalSection);
2468 Если (m_InEvent)
2469   Завершает вызов без значения
2470 Записывает в m_InEvent значение true
2472 Вызывает SendPacketHeader(EFreePacket)
2474 Объявляет — FreePacket packet;
2475 Записывает в packet.m_Addr значение ObfuscateAddress(ToUInt64(p))
2476 Вызывает ENDIAN_TEST(packet.SwapEndian())
2477 Вызывает Send(packet)
2479 Вызывает SendEndMarker()
2481 Записывает в m_InEvent значение false
```

<a id="sym-1197699"></a>

## MemPro::CMemPro::IsPaused

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2485 · function

```
bool MemPro::CMemPro::IsPaused()
```

AST · строки 2485–2488

```
2487 Возвращает m_Paused
```

<a id="sym-1197700"></a>

## MemPro::CMemPro::SetPaused

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2491 · function

```
void MemPro::CMemPro::SetPaused(bool paused)
```

Выполняет присваивание m_Paused из paused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2491–2494

```
2493 Записывает в m_Paused значение paused
```

<a id="sym-1197701"></a>

## MemPro::CMemPro::StaticSendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2497 · function

```
void MemPro::CMemPro::StaticSendPageState(void * p,size_t size,PageState page_state,PageType page_type,unsigned int page_protection,bool send_page_mem,int page_size,void * p_context)
```

AST · строки 2497–2501

```
2499 Объявляет — CMemPro* p_this = (CMemPro*)p_context;
2500 Вызывает p_this->SendPageState(p, size, page_state, page_type, page_protection, send_page_mem, page_size)
```

<a id="sym-1197702"></a>

## MemPro::CMemPro::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2504 · function

```
void MemPro::CMemPro::SendPageState(void * p,size_t size,PageState page_state,PageType page_type,unsigned int page_protection,bool send_page_mem,int page_size)
```

AST · строки 2504–2534

```
2506 Если (!WaitForConnectionIfListening())
2507   Завершает вызов без значения
2509 Вызывает SendPacketHeader(EPageStatePacket)
2511 Объявляет — PageStatePacket packet;
2512 Записывает в packet.m_Addr значение ToUInt64(p)
2513 Записывает в packet.m_Size значение size
2514 Записывает в packet.m_State значение page_state
2515 Записывает в packet.m_Type значение page_type
2516 Записывает в packet.m_Protection значение page_protection
2517 Записывает в packet.m_SendingMemory значение send_page_mem
2518 Вызывает ENDIAN_TEST(packet.SwapEndian())
2519 Вызывает Send(packet)
2521 Если (send_page_mem)
2523   Вызывает MEMPRO_ASSERT(!(size % page_size))
2524   Объявляет — char* p_page = (char*)p;
2525   Объявляет — char* p_end_page = p_page + size;
2526   Цикл с условием — while(p_page != p_end_page)
2528     Вызывает SendData(p_page, page_size)
2529     Обновляет p_page операцией += с page_size
2533 Вызывает SendEndMarker()
```

<a id="sym-1197703"></a>

## MemPro::CMemPro::WaitForConnectionOnInitialise

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2537 · function

```
void MemPro::CMemPro::WaitForConnectionOnInitialise()
```

AST · строки 2537–2545

```
2539 Записывает в m_WaitForConnect значение true
2541 Вызывает m_StartedListeningEvent.Wait()
2543 Объявляет — CriticalSectionScope lock(m_CriticalSection);
2544 Вызывает BlockUntilReadyToSend()
```

<a id="sym-1197704"></a>

## MemPro::InitialiseInternal

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2549 · function

```
void MemPro::InitialiseInternal()
```

AST с фрагментами · строки 2549–2562

```
2551 Объявляет — static CriticalSection lock;
2552 Объявляет — CriticalSectionScope scope_lock(lock);
2554 Если (!gp_MemPro && !g_ShuttingDown)
2556   Объявляет — CMemPro* p_mempro = (CMemPro*)g_MemProMem;
2557   Объявляет — UE_CLANG_SUPPRESS //warning: Storage type is aligned to 1 bytes but allocated type is aligned to 8 bytes [cplusplus.PlacementNew] new (p_mempro)
2558   Вызывает CMemPro()
2559   Записывает в gp_MemPro значение p_mempro
2560   Вызывает p_mempro->Initialise()
```

<a id="sym-1197705"></a>

## MemPro::IncRef

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2565 · function

```
void MemPro::IncRef()
```

AST · строки 2565–2568

```
2567 Операция — ++g_MemProRefs
```

<a id="sym-1197706"></a>

## MemPro::DecRef

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2571 · function

```
void MemPro::DecRef()
```

AST · строки 2571–2575

```
2573 Если (--g_MemProRefs == 0)
2574   Вызывает Shutdown()
```

<a id="sym-1197707"></a>

## MemPro::Initialise

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2579 · function

```
void MemPro::Initialise(bool wait_for_connect)
```

AST · строки 2579–2585

```
2581 Вызывает InitialiseInternal()
2583 Если (wait_for_connect)
2584   Вызывает gp_MemPro->WaitForConnectionOnInitialise()
```

<a id="sym-1197708"></a>

## MemPro::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2588 · function

```
void MemPro::Disconnect()
```

AST · строки 2588–2596

```
2590 Если (gp_MemPro)
2592   Вызывает gp_MemPro->Lock()
2593   Вызывает gp_MemPro->Disconnect(true)
2594   Вызывает gp_MemPro->Release()
```

<a id="sym-1197709"></a>

## MemPro::Shutdown

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2599 · function

```
void MemPro::Shutdown()
```

AST · строки 2599–2614

```
2601 Если (!g_ShuttingDown)
2603   Записывает в g_ShuttingDown значение true
2604   Если (gp_MemPro)
2606     Вызывает gp_MemPro->Lock()
2607     Вызывает gp_MemPro->Shutdown()
2608     Вызывает gp_MemPro->Release()
2609     Вызывает gp_MemPro->~CMemPro()
2610     Вызывает memset((void*)gp_MemPro, 0, sizeof(CMemPro))
2611     Записывает в gp_MemPro значение NULL
```

<a id="sym-1197710"></a>

## MemPro::TrackAlloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2617 · function

```
void MemPro::TrackAlloc(void * p,size_t size,bool wait_for_connect)
```

AST · строки 2617–2622

```
2619 Объявляет — CMemPro* p_mempro = GetMemPro();
2620 Если (p_mempro)
2621   Вызывает p_mempro->TrackAlloc(p, size, wait_for_connect)
```

<a id="sym-1197711"></a>

## MemPro::TrackFree

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2625 · function

```
void MemPro::TrackFree(void * p,bool wait_for_connect)
```

AST · строки 2625–2630

```
2627 Объявляет — CMemPro* p_mempro = GetMemPro();
2628 Если (p_mempro)
2629   Вызывает p_mempro->TrackFree(p, wait_for_connect)
```

<a id="sym-1197712"></a>

## MemPro::SetPaused

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2633 · function

```
void MemPro::SetPaused(bool paused)
```

AST · строки 2633–2638

```
2635 Объявляет — CMemPro* p_mempro = GetMemPro();
2636 Если (p_mempro)
2637   Вызывает p_mempro->SetPaused(paused)
```

<a id="sym-1197713"></a>

## MemPro::IsPaused

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2641 · function

```
bool MemPro::IsPaused()
```

AST · строки 2641–2645

```
2643 Объявляет — CMemPro* p_mempro = GetMemPro();
2644 Возвращает p_mempro ? p_mempro->IsPaused() : false
```

<a id="sym-1197714"></a>

## MemPro::TakeSnapshot

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2648 · function

```
void MemPro::TakeSnapshot(bool send_memory)
```

AST · строки 2648–2651

```
2650 Если (gp_MemPro)
2650   Вызывает gp_MemPro->TakeSnapshot(send_memory)
```

<a id="sym-1197715"></a>

## MemPro::FlushDumpFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2654 · function

```
void MemPro::FlushDumpFile()
```

AST · строки 2654–2657

```
2656 Если (gp_MemPro)
2656   Вызывает gp_MemPro->FlushDumpFile()
```

<a id="sym-1197716"></a>

## MemPro::GetHash

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2681 · function

```
unsigned int MemPro::GetHash(void ** p_stack,int stack_size)
```

AST · строки 2681–2708

```
2683 Ветка препроцессора — #ifdef MEMPRO64
2684   Объявляет — const unsigned int prime = 0x01000193;
2685   Объявляет — unsigned int hash = prime;
2686   Объявляет — void** p = p_stack;
2687   Цикл — for(int i=0; i<stack_size; ++i)
2689     Объявляет — uint64 key = (uint64)(*p++);
2690     Записывает в key значение (~key) + (key << 18)
2691     Записывает в key значение key ^ (key >> 31)
2692     Записывает в key значение key * 21
2693     Записывает в key значение key ^ (key >> 11)
2694     Записывает в key значение key + (key << 6)
2695     Записывает в key значение key ^ (key >> 22)
2696     Записывает в hash значение hash ^ (unsigned int)key
2699   Возвращает hash
2700   Ветка препроцессора — #else
2701     Объявляет — const unsigned int prime = 0x01000193;
2702     Объявляет — unsigned int hash = prime;
2703     Цикл — for(int i=0; i<stack_size; ++i)
2704       Записывает в hash значение (hash * prime) ^ (unsigned int)p_stack[i]
2706     Возвращает hash
```

<a id="sym-1197717"></a>

## MemPro::GetHashAndStackSize

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2711 · function

```
unsigned int MemPro::GetHashAndStackSize(void ** p_stack,int & stack_size)
```

AST · строки 2711–2744

```
2713 Ветка препроцессора — #ifdef MEMPRO64
2714   Объявляет — const unsigned int prime = 0x01000193;
2715   Объявляет — unsigned int hash = prime;
2716   Записывает в stack_size значение 0
2717   Объявляет — void** p = p_stack;
2718   Цикл с условием — while (*p)
2720     Объявляет — uint64 key = (uint64)(*p++);
2721     Записывает в key значение (~key) + (key << 18)
2722     Записывает в key значение key ^ (key >> 31)
2723     Записывает в key значение key * 21
2724     Записывает в key значение key ^ (key >> 11)
2725     Записывает в key значение key + (key << 6)
2726     Записывает в key значение key ^ (key >> 22)
2727     Записывает в hash значение hash ^ (unsigned int)key
2728     Операция — ++stack_size
2731   Возвращает hash
2732   Ветка препроцессора — #else
2733     Объявляет — const unsigned int prime = 0x01000193;
2734     Объявляет — unsigned int hash = prime;
2735     Записывает в stack_size значение 0
2736     Цикл с условием — while (p_stack[stack_size])
2738       Записывает в hash значение (hash * prime) ^ (unsigned int)p_stack[stack_size]
2739       Операция — ++stack_size
2742     Возвращает hash
```

<a id="sym-1197718"></a>

## MemPro::RTLCaptureStackBackTrace

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2802 · function

```
void MemPro::RTLCaptureStackBackTrace(void ** stack,int max_stack_size,unsigned int & hash,int & stack_size)
```

AST · строки 2802–2807

```
2804 Вызывает memset(stack, 0, max_stack_size* sizeof(void*))
2805 Записывает в stack_size значение ::RtlCaptureStackBackTrace(1,max_stack_size-1, stack, (PDWORD)&hash)
2806 Записывает в stack[stack_size] значение 0
```

<a id="sym-1197719"></a>

## MemPro::GenericPlatform::GetOSLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2843 · function

```
CRITICAL_SECTION & MemPro::GenericPlatform::GetOSLock(void * p_os_lock_mem)
```

Границы Ctags · строки 2843–2846

```
2845 Возвращает *(CRITICAL_SECTION*)p_os_lock_mem
```

<a id="sym-1197720"></a>

## MemPro::GenericPlatform::CreateLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2849 · function

```
void MemPro::GenericPlatform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 2849–2853

```
2851 Вызывает MEMPRO_ASSERT(os_lock_mem_size >= sizeof(CRITICAL_SECTION))
2852 Вызывает InitializeCriticalSection(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1197721"></a>

## MemPro::GenericPlatform::DestroyLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2856 · function

```
void MemPro::GenericPlatform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 2856–2859

```
2858 Вызывает DeleteCriticalSection(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1197722"></a>

## MemPro::GenericPlatform::TakeLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2862 · function

```
void MemPro::GenericPlatform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 2862–2865

```
2864 Вызывает EnterCriticalSection(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1197723"></a>

## MemPro::GenericPlatform::ReleaseLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2868 · function

```
void MemPro::GenericPlatform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 2868–2871

```
2870 Вызывает LeaveCriticalSection(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1197724"></a>

## MemPro::GenericPlatform::HandleError

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2875 · function

```
void MemPro::GenericPlatform::HandleError()
```

AST · строки 2875–2900

```
2877 Если (WSAGetLastError() == WSAEADDRINUSE)
2879   Вызывает OutputDebugString(_T("MemPro: Network connection conflict. Please make sure that other MemPro enabled applications are shut down, or change the port in the the MemPro lib and MemPro settings.\n"))
2880   Завершает вызов без значения
2883 Объявляет — int buffer_size = 1024;
2884 Объявляет — TCHAR* p_buffer = (TCHAR*)HeapAlloc(GetProcessHeap(), 0, buffer_size * sizeof(TCHAR));
2885 Вызывает memset(p_buffer, 0, buffer_size * sizeof(TCHAR))
2887 Объявляет — va_list args;
2888 Объявляет — DWORD result = FormatMessage( FORMAT_MESSAGE_FROM_SYSTEM, NULL, WSAGetLastError(), 0, p_buffer, 4 * 1024, &args);
2897 Вызывает OutputDebugString(p_buffer)
2899 Вызывает HeapFree(GetProcessHeap(), 0, p_buffer)
```

<a id="sym-1197725"></a>

## MemPro::GenericPlatform::InitialiseSockets

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2910 · function

```
bool MemPro::GenericPlatform::InitialiseSockets()
```

AST · строки 2910–2926

```
2912 Если (!g_SocketsInitialised)
2914   Записывает в g_SocketsInitialised значение true
2917   Объявляет — WSADATA wsaData;
2918   Если (WSAStartup(MAKEWORD(2, 2), &wsaData) != 0)
2920     Вызывает HandleError()
2921     Возвращает false
2925 Возвращает true
```

<a id="sym-1197726"></a>

## MemPro::GenericPlatform::UninitialiseSockets

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2931 · function

```
void MemPro::GenericPlatform::UninitialiseSockets()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 2931–2940

```
2933 Если (g_SocketsInitialised)
2935   Записывает в g_SocketsInitialised значение false
2937   Если (WSACleanup() == SOCKET_ERROR)
2938     Вызывает HandleError()
```

<a id="sym-1197727"></a>

## MemPro::GenericPlatform::CreateSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2945 · function

```
void MemPro::GenericPlatform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 2945–2949

```
2947 Вызывает MEMPRO_ASSERT(os_socket_mem_size >= sizeof(SOCKET))
2948 Записывает в *(SOCKET*)p_os_socket_mem значение INVALID_SOCKET
```

<a id="sym-1197728"></a>

## MemPro::GenericPlatform::IsValidSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2954 · function

```
bool MemPro::GenericPlatform::IsValidSocket(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 2954–2957

```
2956 Возвращает *(const SOCKET*)p_os_socket_mem != INVALID_SOCKET
```

<a id="sym-1197729"></a>

## MemPro::GenericPlatform::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2962 · function

```
void MemPro::GenericPlatform::Disconnect(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 2962–2981

```
2964 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
2966 Если (socket != INVALID_SOCKET)
2968   Если (shutdown(socket, SD_BOTH) == SOCKET_ERROR)
2969     Вызывает HandleError()
2972   Объявляет — unsigned int buffer = 0;
2973   Объявляет — size_t ret = 0;
2974   Тело цикла — do
2974     Записывает в ret значение recv(socket, (char*)&buffer, sizeof(buffer), 0)
2974   Условие продолжения — (ret != 0 && ret != (size_t)SOCKET_ERROR)
2976   Если (closesocket(socket) == SOCKET_ERROR)
2977     Вызывает HandleError()
2979   Записывает в socket значение INVALID_SOCKET
```

<a id="sym-1197730"></a>

## MemPro::GenericPlatform::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 2986 · function

```
bool MemPro::GenericPlatform::StartListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 2986–2998

```
2988 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
2990 Вызывает MEMPRO_ASSERT(socket != INVALID_SOCKET)
2992 Если (listen(socket, SOMAXCONN) == SOCKET_ERROR)
2994   Вызывает HandleError()
2995   Возвращает false
2997 Возвращает true
```

<a id="sym-1197731"></a>

## MemPro::GenericPlatform::BindSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3003 · function

```
bool MemPro::GenericPlatform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3003–3053

```
3005 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3007 Вызывает MEMPRO_ASSERT(socket == INVALID_SOCKET)
3009 Если (!InitialiseSockets())
3010   Возвращает false
3013 Объявляет — addrinfo info;
3014 Вызывает ZeroMemory(&info, sizeof(info))
3015 Записывает в info.ai_family значение AF_INET
3016 Записывает в info.ai_socktype значение SOCK_STREAM
3017 Записывает в info.ai_protocol значение IPPROTO_TCP
3018 Записывает в info.ai_flags значение AI_PASSIVE
3021 Объявляет — addrinfo* p_result_info;
3022 Объявляет — HRESULT result = getaddrinfo(NULL, p_port, &info, &p_result_info);
3023 Если (result != 0)
3025   Вызывает HandleError()
3026   Возвращает false
3029 Записывает в socket значение ::socket( p_result_info->ai_family, p_result_info->ai_socktype, p_result_info->ai_protocol)
3034 Если (socket == INVALID_SOCKET)
3036   Вызывает freeaddrinfo(p_result_info)
3037   Вызывает HandleError()
3038   Возвращает false
3042 Записывает в result значение ::bind(socket, p_result_info->ai_addr, (int)p_result_info->ai_addrlen)
3043 Вызывает freeaddrinfo(p_result_info)
3045 Если (result == SOCKET_ERROR)
3047   Вызывает HandleError()
3048   Вызывает Disconnect(p_os_socket_mem)
3049   Возвращает false
3052 Возвращает true
```

<a id="sym-1197732"></a>

## MemPro::GenericPlatform::AcceptSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3058 · function

```
bool MemPro::GenericPlatform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3058–3067

```
3060 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3061 Объявляет — SOCKET& client_socket = *(SOCKET*)p_client_os_socket_mem;
3063 Вызывает MEMPRO_ASSERT(client_socket == INVALID_SOCKET)
3064 Записывает в client_socket значение accept(socket, NULL, NULL)
3066 Возвращает client_socket != INVALID_SOCKET
```

<a id="sym-1197733"></a>

## MemPro::GenericPlatform::SocketSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3072 · function

```
bool MemPro::GenericPlatform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3072–3092

```
3074 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3076 Объявляет — int bytes_to_send = size;
3077 Цикл с условием — while (bytes_to_send != 0)
3079   Объявляет — int bytes_sent = (int)send(socket, (char*)p_buffer, bytes_to_send, 0);
3081   Если (bytes_sent == SOCKET_ERROR)
3083     Вызывает HandleError()
3084     Вызывает Disconnect(p_os_socket_mem)
3085     Возвращает false
3087   Записывает в p_buffer значение (char*)p_buffer + bytes_sent
3088   Обновляет bytes_to_send операцией -= с bytes_sent
3091 Возвращает true
```

<a id="sym-1197734"></a>

## MemPro::GenericPlatform::SocketReceive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3097 · function

```
int MemPro::GenericPlatform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3097–3125

```
3099 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3101 Объявляет — int total_bytes_received = 0;
3102 Цикл с условием — while (size)
3104   Объявляет — int bytes_received = (int)recv(socket, (char*)p_buffer, size, 0);
3106   Обновляет total_bytes_received операцией += с bytes_received
3108   Если (bytes_received == 0)
3110     Вызывает Disconnect(p_os_socket_mem)
3111     Возвращает bytes_received
3113   Иначе
3113     Если (bytes_received == SOCKET_ERROR)
3115       Вызывает HandleError()
3116       Вызывает Disconnect(p_os_socket_mem)
3117       Возвращает bytes_received
3120   Обновляет size операцией -= с bytes_received
3121   Записывает в p_buffer значение (char*)p_buffer + bytes_received
3124 Возвращает total_bytes_received
```

<a id="sym-1197735"></a>

## MemPro::GenericPlatform::MemProCreateEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3129 · function

```
void MemPro::GenericPlatform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3129–3138

```
3135 Вызывает MEMPRO_ASSERT(os_event_mem_size >= sizeof(HANDLE))
3136 Объявляет — HANDLE& handle = *(HANDLE*)p_os_event_mem;
3137 Записывает в handle значение CreateEvent(NULL, !auto_reset, initial_state, NULL)
```

<a id="sym-1197736"></a>

## MemPro::GenericPlatform::DestroyEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3141 · function

```
void MemPro::GenericPlatform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3141–3146

```
3143 Объявляет — HANDLE& handle = *(HANDLE*)p_os_event_mem;
3145 Вызывает CloseHandle(handle)
```

<a id="sym-1197737"></a>

## MemPro::GenericPlatform::SetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3149 · function

```
void MemPro::GenericPlatform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3149–3154

```
3151 Объявляет — HANDLE& handle = *(HANDLE*)p_os_event_mem;
3153 Вызывает ::SetEvent(handle)
```

<a id="sym-1197738"></a>

## MemPro::GenericPlatform::ResetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3157 · function

```
void MemPro::GenericPlatform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3157–3162

```
3159 Объявляет — HANDLE& handle = *(HANDLE*)p_os_event_mem;
3161 Вызывает ::ResetEvent(handle)
```

<a id="sym-1197739"></a>

## MemPro::GenericPlatform::WaitEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3165 · function

```
int MemPro::GenericPlatform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3165–3171

```
3167 Объявляет — HANDLE& handle = *(HANDLE*)p_os_event_mem;
3169 Вызывает MEMPRO_STATIC_ASSERT(INFINITE == -1)
3170 Возвращает WaitForSingleObject(handle, timeout) == 0/*WAIT_OBJECT_0*/
```

<a id="sym-1197740"></a>

## MemPro::GenericPlatform::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3183 · function

```
void MemPro::GenericPlatform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3183–3191

```
3185 Вызывает MEMPRO_ASSERT(os_thread_mem_size >= sizeof(PlatformThread))
3186 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
3187 Записывает в platform_thread.m_Handle значение 0
3188 Записывает в platform_thread.m_Alive значение false
3189 Записывает в platform_thread.mp_ThreadMain значение NULL
3190 Записывает в platform_thread.mp_Param значение NULL
```

<a id="sym-1197741"></a>

## MemPro::GenericPlatform::DestroyThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3194 · function

```
void MemPro::GenericPlatform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3194–3198

```
3196 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
3197 Вызывает platform_thread.~PlatformThread()
```

<a id="sym-1197742"></a>

## MemPro::GenericPlatform::PlatformThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3201 · function

```
unsigned long WINAPI MemPro::GenericPlatform::PlatformThreadMain(void * p_param)
```

AST · строки 3201–3210

```
3203 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_param;
3205 Записывает в platform_thread.m_Alive значение true
3206 Объявляет — unsigned long ret = (unsigned long)platform_thread.mp_ThreadMain(platform_thread.mp_Param);
3207 Записывает в platform_thread.m_Alive значение false
3209 Возвращает ret
```

<a id="sym-1197743"></a>

## MemPro::GenericPlatform::StartThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3213 · function

```
int MemPro::GenericPlatform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3213–3222

```
3215 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
3216 Записывает в platform_thread.mp_ThreadMain значение p_thread_main
3217 Записывает в platform_thread.mp_Param значение p_param
3219 Записывает в platform_thread.m_Handle значение ::CreateThread(NULL, 0, PlatformThreadMain, p_os_thread_mem, 0, NULL)
3221 Возвращает platform_thread.m_Handle ? GetThreadId(platform_thread.m_Handle) : 0
```

<a id="sym-1197744"></a>

## MemPro::GenericPlatform::IsThreadAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3225 · function

```
bool MemPro::GenericPlatform::IsThreadAlive(const void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3225–3229

```
3227 Объявляет — const PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
3228 Возвращает platform_thread.m_Alive
```

<a id="sym-1197745"></a>

## MemPro::GenericPlatform::ssInterlockedCompareExchange64

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3233 · function

```
MEMPRO_FORCEINLINE int64 MemPro::GenericPlatform::ssInterlockedCompareExchange64(int64 volatile * dest,int64 exchange,int64 comperand)
```

AST с фрагментами · строки 3233–3246

```
3235 Фрагмент с неоднозначным синтаксисом — __asm
3237 Объявляет — lea esi, comperand;
3238 Объявляет — lea edi, exchange;
3239 Объявляет — mov eax, [esi];
3240 Объявляет — mov edx, 4[esi];
3241 Объявляет — mov ebx, [edi];
3242 Объявляет — mov ecx, 4[edi];
3243 Объявляет — mov esi, dest;
3244 Объявляет — lock CMPXCHG8B[esi];
```

<a id="sym-1197746"></a>

## MemPro::GenericPlatform::ssInterlockedExchangeAdd64

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3251 · function

```
MEMPRO_FORCEINLINE int64 MemPro::GenericPlatform::ssInterlockedExchangeAdd64(__inout int64 volatile * Addend,__in int64 Value)
```

AST · строки 3251–3259

```
3253 Объявляет — int64 Old;
3254 Тело цикла — do
3256   Записывает в Old значение *Addend
3254 Условие продолжения — (ssInterlockedCompareExchange64(Addend, Old + Value, Old) != Old)
3258 Возвращает Old
```

<a id="sym-1197747"></a>

## MemPro::GenericPlatform::MemProInterlockedCompareExchange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3263 · function

```
int64 MemPro::GenericPlatform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3263–3272

```
3265 Вызывает MEMPRO_ASSERT((((int64)dest) & 7) == 0)
3267 Ветка препроцессора — #ifdef USE_INTRINSIC
3268   Возвращает _InterlockedCompareExchange64(dest, exchange, comperand)
3269   Ветка препроцессора — #else
3270     Возвращает ssInterlockedCompareExchange64(dest, exchange, comperand)
```

<a id="sym-1197748"></a>

## MemPro::GenericPlatform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3275 · function

```
int64 MemPro::GenericPlatform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3275–3284

```
3277 Вызывает MEMPRO_ASSERT((((int64)Addend) & 7) == 0)
3279 Ветка препроцессора — #ifdef USE_INTRINSIC
3280   Возвращает _InterlockedExchangeAdd64(Addend, Value)
3281   Ветка препроцессора — #else
3282     Возвращает ssInterlockedExchangeAdd64(Addend, Value)
```

<a id="sym-1197749"></a>

## MemPro::GenericPlatform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3287 · function

```
void MemPro::GenericPlatform::SwapEndian(unsigned int & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3287–3290

```
3289 Записывает в value значение _byteswap_ulong(value)
```

<a id="sym-1197750"></a>

## MemPro::GenericPlatform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3293 · function

```
void MemPro::GenericPlatform::SwapEndian(uint64 & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3293–3296

```
3295 Записывает в value значение _byteswap_uint64(value)
```

<a id="sym-1197751"></a>

## MemPro::GenericPlatform::DebugBreak

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3299 · function

```
void MemPro::GenericPlatform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3299–3302

```
3301 Вызывает ::DebugBreak()
```

<a id="sym-1197752"></a>

## MemPro::GenericPlatform::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3305 · function

```
void * MemPro::GenericPlatform::Alloc(int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3305–3312

```
3307 Ветка препроцессора — #ifdef __UNREAL__
3308   Вызывает LLM_SCOPED_PAUSE_TRACKING(ELLMAllocType::System)
3311 Возвращает VirtualAlloc(NULL, size, MEM_COMMIT, PAGE_READWRITE)
```

<a id="sym-1197753"></a>

## MemPro::GenericPlatform::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3315 · function

```
void MemPro::GenericPlatform::Free(void * p,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3315–3322

```
3317 Ветка препроцессора — #ifdef __UNREAL__
3318   Вызывает LLM_SCOPED_PAUSE_TRACKING(ELLMAllocType::System)
3321 Вызывает VirtualFree(p, 0, MEM_RELEASE)
```

<a id="sym-1197754"></a>

## MemPro::GenericPlatform::SetThreadName

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3327 · function

```
void MemPro::GenericPlatform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3327–3356

```
3330 Объявляет — const unsigned int MS_VC_EXCEPTION=0x406D1388;
3332 Операция — struct THREADNAME_INFO { unsigned int dwType; // Must be 0x1000. LPCSTR szName; // Pointer to name (in user addr space). unsigned int dwThreadID; // Thread ID (-1=caller thread). unsigned int dwFlags; // Reserved for future use, must be zero. }
3342 Вызывает Sleep(10)
3343 Объявляет — THREADNAME_INFO ThreadNameInfo;
3344 Записывает в ThreadNameInfo.dwType значение 0x1000
3345 Записывает в ThreadNameInfo.szName значение p_name
3346 Записывает в ThreadNameInfo.dwThreadID значение thread_id
3347 Записывает в ThreadNameInfo.dwFlags значение 0
3349 Операция — __try { RaiseException( MS_VC_EXCEPTION, 0, sizeof(ThreadNameInfo)/sizeof(ULONG_PTR), (ULONG_PTR*)&ThreadNameInfo ); } __except(EXCEPTION_EXECUTE_HANDLER) { }
```

<a id="sym-1197755"></a>

## MemPro::GenericPlatform::Sleep

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3360 · function

```
void MemPro::GenericPlatform::Sleep(int ms)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3360–3363

```
3362 Вызывает ::Sleep(ms)
```

<a id="sym-1197756"></a>

## MemPro::GenericPlatform::GetVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3366 · function

```
void MemPro::GenericPlatform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3366–3408

```
3368 Объявляет — MEMORY_BASIC_INFORMATION info;
3369 Вызывает memset(&info, 0, sizeof(info))
3371 Объявляет — uint64 addr = 0;
3372 Записывает в reserved значение 0
3373 Записывает в committed значение 0
3375 Объявляет — HANDLE process = GetCurrentProcess();
3377 Объявляет — bool started = false;
3379 Цикл с условием — while(addr < MEMPRO_MAX_ADDRESS)
3381   Объявляет — uint64 last_addr = addr;
3383   Если (VirtualQueryEx(process, (void*)addr, &info, sizeof(info)) != 0)
3385     Выбор ветви — switch(info.State)
3387       Ветка MEM_RESERVE
3387         Обновляет reserved операцией += с info.RegionSize
3387         Выходит из ближайшего цикла или switch — break;
3388       Ветка MEM_COMMIT
3388         Обновляет committed операцией += с info.RegionSize
3388         Выходит из ближайшего цикла или switch — break;
3391     Обновляет addr операцией += с info.RegionSize
3393     Записывает в started значение true
3395   Иначе
3397     Если (started)
3398       Выходит из ближайшего цикла или switch — break;
3400     Записывает в addr значение (addr & (~((size_t)MEMPRO_PAGE_SIZE -1))) + MEMPRO_PAGE_SIZE
3403   Если (addr < last_addr)
3404     Выходит из ближайшего цикла или switch — break;
3407 Обновляет reserved операцией += с committed
```

<a id="sym-1197757"></a>

## MemPro::GenericPlatform::GetExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3411 · function

```
bool MemPro::GenericPlatform::GetExtraModuleInfo(int64 ModuleBase,int & age,void * p_guid,int guid_size,char * p_pdb_filename,int pdb_filename_size)
```

AST · строки 3411–3454

```
3419 Объявляет — IMAGE_DOS_HEADER* p_dos_header = (IMAGE_DOS_HEADER*)ModuleBase;
3420 Объявляет — IMAGE_NT_HEADERS* p_nt_header = (IMAGE_NT_HEADERS*)((char*)ModuleBase + p_dos_header->e_lfanew);
3421 Объявляет — IMAGE_OPTIONAL_HEADER& optional_header = p_nt_header->OptionalHeader;
3422 Объявляет — IMAGE_DATA_DIRECTORY& image_data_directory = optional_header.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG];
3423 Объявляет — IMAGE_DEBUG_DIRECTORY* p_debug_info_array = (IMAGE_DEBUG_DIRECTORY*)(ModuleBase + image_data_directory.VirtualAddress);
3424 Объявляет — int count = image_data_directory.Size / sizeof(IMAGE_DEBUG_DIRECTORY);
3425 Цикл — for(int i=0; i<count; ++i)
3427   Если (p_debug_info_array[i].Type == IMAGE_DEBUG_TYPE_CODEVIEW)
3429     Объявляет — char* p_cv_data = (char*)(ModuleBase + p_debug_info_array[i].AddressOfRawData);
3430     Если (strncmp(p_cv_data, "RSDS", 4) == 0)
3432       Объявляет — CV_INFO_PDB70* p_cv_info = (CV_INFO_PDB70*)p_cv_data;
3433       Записывает в age значение p_cv_info->Age
3434       Вызывает MEMPRO_ASSERT(guid_size >= sizeof(p_cv_info->Signature))
3435       Вызывает memcpy(p_guid, &p_cv_info->Signature, sizeof(p_cv_info->Signature))
3436       Вызывает MEMPRO_ASSERT(pdb_filename_size >= sizeof(p_cv_info->PdbFileName))
3437       Вызывает memcpy(p_pdb_filename, p_cv_info->PdbFileName, sizeof(p_cv_info->PdbFileName))
3438       Возвращает true
3440     Иначе
3440       Если (strncmp(p_cv_data, "NB10", 4) == 0)
3442         Объявляет — CV_INFO_PDB20* p_cv_info = (CV_INFO_PDB20*)p_cv_data;
3443         Записывает в age значение p_cv_info->Age
3444         Вызывает MEMPRO_ASSERT(guid_size >= sizeof(p_cv_info->Signature))
3445         Вызывает memcpy(p_guid, &p_cv_info->Signature, sizeof(p_cv_info->Signature))
3446         Вызывает MEMPRO_ASSERT(pdb_filename_size >= sizeof(p_cv_info->PdbFileName))
3447         Вызывает memcpy(p_pdb_filename, p_cv_info->PdbFileName, sizeof(p_cv_info->PdbFileName))
3448         Возвращает true
3453 Возвращает false
```

<a id="sym-1197758"></a>

## MemPro::GenericPlatform::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3468 · function

```
BOOL CALLBACK MemPro::GenericPlatform::EnumerateLoadedModulesCallback(__in PCSTR ModuleName,__in DWORD64 ModuleBase,__in ULONG ModuleSize,__in_opt PVOID UserContext)
```

AST · строки 3468–3483

```
3473 Если (!UserContext)
3474   Возвращает false
3476 Объявляет — EnumModulesContext* p_context = (EnumModulesContext*)UserContext;
3478 Вызывает p_context->mp_CallbackFunction(ModuleBase, ModuleName, p_context->mp_Context)
3480 Операция — ++p_context->m_ModuleCount
3482 Возвращает true
```

<a id="sym-1197759"></a>

## MemPro::GenericPlatform::MemProEnumerateLoadedModules

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3487 · function

```
void MemPro::GenericPlatform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3487–3526

```
3489 Объявляет — EnumModulesContext context;
3490 Записывает в context.mp_CallbackFunction значение p_callback_function
3491 Записывает в context.mp_Context значение p_context
3492 Записывает в context.m_ModuleCount значение 0
3494 Ветка препроцессора — #ifdef ENUMERATE_ALL_MODULES
3495   Ветка препроцессора — #ifdef MEMPRO64
3496     Вызывает EnumerateLoadedModules64(GetCurrentProcess(), EnumerateLoadedModulesCallback, &context)
3497     Ветка препроцессора — #else
3498       Вызывает EnumerateLoadedModules(GetCurrentProcess(), EnumerateLoadedModulesCallback, &context)
3504 Если (context.m_ModuleCount == 0)
3506   Объявляет — static int module = 0;
3507   Объявляет — HMODULE module_handle = 0;
3508   Вызывает GetModuleHandleEx(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, (LPCTSTR)&module, &module_handle)
3510   Объявляет — int64 module_base = (int64)module_handle;
3512   Объявляет — TCHAR tchar_filename[MAX_PATH] = { 0 };
3513   Вызывает GetModuleFileName(NULL, tchar_filename, MAX_PATH)
3515   Объявляет — char char_filename[MAX_PATH];
3517   Ветка препроцессора — #ifdef UNICODE
3518     Объявляет — size_t chars_converted = 0;
3519     Вызывает wcstombs_s(&chars_converted, char_filename, tchar_filename, MAX_PATH)
3520     Ветка препроцессора — #else
3521       Вызывает strcpy_s(char_filename, tchar_filename)
3524   Вызывает p_callback_function(module_base, char_filename, p_context)
```

<a id="sym-1197760"></a>

## MemPro::GenericPlatform::DebugWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3529 · function

```
void MemPro::GenericPlatform::DebugWrite(const char * p_message)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

Передаёт управление OutputDebugStringA с аргументами p_message. Сам вызов записан как отдельная инструкция.

AST · строки 3529–3532

```
3531 Вызывает OutputDebugStringA(p_message)
```

<a id="sym-1197761"></a>

## MemPro::GenericPlatform::MemCpy

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3535 · function

```
void MemPro::GenericPlatform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

Передаёт управление memcpy_s с аргументами p_dest, dest_size, p_source, source_size. Сам вызов записан как отдельная инструкция.

AST · строки 3535–3538

```
3537 Вызывает memcpy_s(p_dest, dest_size, p_source, source_size)
```

<a id="sym-1197762"></a>

## MemPro::GenericPlatform::SPrintF

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3541 · function

```
void MemPro::GenericPlatform::SPrintF(char * p_dest,int dest_size,const char * p_format,const char * p_str)
```

Передаёт управление sprintf_s с аргументами p_dest, dest_size, p_format, p_str. Сам вызов записан как отдельная инструкция.

AST · строки 3541–3544

```
3543 Вызывает sprintf_s(p_dest, dest_size, p_format, p_str)
```

<a id="sym-1197763"></a>

## MemPro::GenericPlatform::MemProCreateFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3547 · function

```
void MemPro::GenericPlatform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3547–3552

```
3549 Вызывает MEMPRO_ASSERT(os_file_mem_size >= sizeof(FILE*))
3550 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
3551 Записывает в p_file значение NULL
```

<a id="sym-1197764"></a>

## MemPro::GenericPlatform::DestroyFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3555 · function

```
void MemPro::GenericPlatform::DestroyFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3555–3559

```
3557 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
3558 Записывает в p_file значение NULL
```

<a id="sym-1197765"></a>

## MemPro::GenericPlatform::OpenFileForWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3562 · function

```
bool MemPro::GenericPlatform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3562–3568

```
3564 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
3565 Вызывает fopen_s(&p_file, p_filename, "wb")
3566 Вызывает MEMPRO_ASSERT(p_file)
3567 Возвращает p_file != NULL
```

<a id="sym-1197766"></a>

## MemPro::GenericPlatform::CloseFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3571 · function

```
void MemPro::GenericPlatform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3571–3576

```
3573 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
3574 Вызывает fclose(p_file)
3575 Записывает в p_file значение NULL
```

<a id="sym-1197767"></a>

## MemPro::GenericPlatform::FlushFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3579 · function

```
void MemPro::GenericPlatform::FlushFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3579–3583

```
3581 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
3582 Вызывает fflush(p_file)
```

<a id="sym-1197768"></a>

## MemPro::GenericPlatform::WriteFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3586 · function

```
bool MemPro::GenericPlatform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
```

AST · строки 3586–3590

```
3588 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
3589 Возвращает fwrite(p_data, size, 1, p_file) == 1
```

<a id="sym-1197769"></a>

## MemPro::GenericPlatform::GetDumpFilename

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3594 · function

```
void MemPro::GenericPlatform::GetDumpFilename(char * p_filename,int max_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM)
#ifdef MEMPRO_WRITE_DUMP
```

AST · строки 3594–3610

```
3596 Ветка препроцессора — #ifdef __UNREAL__
3597   Объявляет — const FString Directory = FPaths::ProfilingDir() / "MemPro";
3598   Вызывает IFileManager::Get().MakeDirectory(*Directory, true)
3600   Объявляет — const FDateTime FileDate = FDateTime::Now();
3601   Объявляет — FString Filename = FString::Printf(TEXT("%s/MemPro_%s.mempro_dump"), *Directory, *FileDate.ToString());
3602   Вызывает FPaths::NormalizeFilename(Filename)
3604   Записывает в Filename значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*Filename)
3606   Вызывает Platform::MemCpy(p_filename, max_length, TCHAR_TO_ANSI(*Filename), (int)(strlen(TCHAR_TO_ANSI(*Filename)) + 1))
3607   Ветка препроцессора — #else
3608     Вызывает Platform::MemCpy(p_filename, max_length, MEMPRO_WRITE_DUMP, (int)(strlen(MEMPRO_WRITE_DUMP) + 1))
```

<a id="sym-1197770"></a>

## MemPro::GenericPlatform::GetOSLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3663 · function

```
pthread_mutex_t & MemPro::GenericPlatform::GetOSLock(void * p_os_lock_mem)
```

Границы Ctags · строки 3663–3666

```
3665 Возвращает *(pthread_mutex_t*)p_os_lock_mem
```

<a id="sym-1197771"></a>

## MemPro::GenericPlatform::CreateLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3669 · function

```
void MemPro::GenericPlatform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3669–3679

```
3671 Вызывает MEMPRO_ASSERT((size_t)os_lock_mem_size >= sizeof(pthread_mutex_t))
3673 Операция — new (p_os_lock_mem)pthread_mutex_t()
3675 Объявляет — pthread_mutexattr_t attr;
3676 Вызывает pthread_mutexattr_init(&attr)
3677 Вызывает pthread_mutexattr_settype(&attr, PTHREAD_MUTEX_RECURSIVE)
3678 Вызывает pthread_mutex_init(&GetOSLock(p_os_lock_mem), &attr)
```

<a id="sym-1197772"></a>

## MemPro::GenericPlatform::DestroyLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3682 · function

```
void MemPro::GenericPlatform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3682–3687

```
3684 Объявляет — pthread_mutex_t& mutex = GetOSLock(p_os_lock_mem);
3685 Вызывает pthread_mutex_destroy(&mutex)
3686 Вызывает mutex.~pthread_mutex_t()
```

<a id="sym-1197773"></a>

## MemPro::GenericPlatform::TakeLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3690 · function

```
void MemPro::GenericPlatform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3690–3693

```
3692 Вызывает pthread_mutex_lock(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1197774"></a>

## MemPro::GenericPlatform::ReleaseLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3696 · function

```
void MemPro::GenericPlatform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3696–3699

```
3698 Вызывает pthread_mutex_unlock(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1197775"></a>

## MemPro::GenericPlatform::UninitialiseSockets

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3703 · function

```
void MemPro::GenericPlatform::UninitialiseSockets()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3703–3706

```
3704 Пустое тело функции.
```

<a id="sym-1197776"></a>

## MemPro::GenericPlatform::CreateSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3711 · function

```
void MemPro::GenericPlatform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3711–3715

```
3713 Вызывает MEMPRO_ASSERT(os_socket_mem_size >= sizeof(SOCKET))
3714 Записывает в *(SOCKET*)p_os_socket_mem значение INVALID_SOCKET
```

<a id="sym-1197777"></a>

## MemPro::GenericPlatform::IsValidSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3720 · function

```
bool MemPro::GenericPlatform::IsValidSocket(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3720–3723

```
3722 Возвращает *(const SOCKET*)p_os_socket_mem != INVALID_SOCKET
```

<a id="sym-1197778"></a>

## MemPro::GenericPlatform::HandleError

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3728 · function

```
void MemPro::GenericPlatform::HandleError()
```

Передаёт управление MEMPRO_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3728–3731

```
3730 Вызывает MEMPRO_ASSERT(false)
```

<a id="sym-1197779"></a>

## MemPro::GenericPlatform::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3736 · function

```
void MemPro::GenericPlatform::Disconnect(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3736–3754

```
3738 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3740 Если (socket != INVALID_SOCKET)
3742   Если (shutdown(socket, SHUT_RDWR) == SOCKET_ERROR)
3743     Вызывает HandleError()
3746   Объявляет — unsigned int buffer = 0;
3747   Объявляет — size_t ret = 0;
3748   Тело цикла — do
3748     Записывает в ret значение recv(socket, (char*)&buffer, sizeof(buffer), 0)
3748   Условие продолжения — (ret != 0 && ret != (size_t)SOCKET_ERROR)
3750   Вызывает close(socket)
3752   Записывает в socket значение INVALID_SOCKET
```

<a id="sym-1197780"></a>

## MemPro::GenericPlatform::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3759 · function

```
bool MemPro::GenericPlatform::StartListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3759–3771

```
3761 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3763 Вызывает MEMPRO_ASSERT(socket != INVALID_SOCKET)
3765 Если (listen(socket, SOMAXCONN) == SOCKET_ERROR)
3767   Вызывает HandleError()
3768   Возвращает false
3770 Возвращает true
```

<a id="sym-1197781"></a>

## MemPro::GenericPlatform::BindSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3776 · function

```
bool MemPro::GenericPlatform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3776–3810

```
3778 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3780 Вызывает MEMPRO_ASSERT(socket == INVALID_SOCKET)
3782 Записывает в socket значение ::socket( AF_INET, SOCK_STREAM, IPPROTO_TCP)
3787 Если (socket == INVALID_SOCKET)
3789   Вызывает HandleError()
3790   Возвращает false
3795 Объявляет — SOCKADDR_IN sa;
3796 Записывает в sa.sin_family значение AF_INET
3797 Записывает в sa.sin_addr.s_addr значение INADDR_ANY
3798 Объявляет — int iport = atoi(p_port);
3799 Записывает в sa.sin_port значение htons(iport)
3800 Объявляет — int result = ::bind(socket, (const sockaddr*)(&sa), sizeof(SOCKADDR_IN));
3802 Если (result == SOCKET_ERROR)
3804   Вызывает HandleError()
3805   Вызывает Disconnect(p_os_socket_mem)
3806   Возвращает false
3809 Возвращает true
```

<a id="sym-1197782"></a>

## MemPro::GenericPlatform::AcceptSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3815 · function

```
bool MemPro::GenericPlatform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3815–3824

```
3817 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3818 Объявляет — SOCKET& client_socket = *(SOCKET*)p_client_os_socket_mem;
3820 Вызывает MEMPRO_ASSERT(client_socket == INVALID_SOCKET)
3821 Записывает в client_socket значение accept(socket, NULL, NULL)
3823 Возвращает client_socket != INVALID_SOCKET
```

<a id="sym-1197783"></a>

## MemPro::GenericPlatform::SocketSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3829 · function

```
bool MemPro::GenericPlatform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3829–3849

```
3831 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3833 Объявляет — int bytes_to_send = size;
3834 Цикл с условием — while (bytes_to_send != 0)
3836   Объявляет — int bytes_sent = (int)send(socket, (char*)p_buffer, bytes_to_send, 0);
3838   Если (bytes_sent == SOCKET_ERROR)
3840     Вызывает HandleError()
3841     Вызывает Disconnect(p_os_socket_mem)
3842     Возвращает false
3844   Записывает в p_buffer значение (char*)p_buffer + bytes_sent
3845   Обновляет bytes_to_send операцией -= с bytes_sent
3848 Возвращает true
```

<a id="sym-1197784"></a>

## MemPro::GenericPlatform::SocketReceive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3854 · function

```
int MemPro::GenericPlatform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifndef MEMPRO_WRITE_DUMP
```

AST · строки 3854–3882

```
3856 Объявляет — SOCKET& socket = *(SOCKET*)p_os_socket_mem;
3858 Объявляет — int total_bytes_received = 0;
3859 Цикл с условием — while (size)
3861   Объявляет — int bytes_received = (int)recv(socket, (char*)p_buffer, size, 0);
3863   Обновляет total_bytes_received операцией += с bytes_received
3865   Если (bytes_received == 0)
3867     Вызывает Disconnect(p_os_socket_mem)
3868     Возвращает bytes_received
3870   Иначе
3870     Если (bytes_received == SOCKET_ERROR)
3872       Вызывает HandleError()
3873       Вызывает Disconnect(p_os_socket_mem)
3874       Возвращает bytes_received
3877   Обновляет size операцией -= с bytes_received
3878   Записывает в p_buffer значение (char*)p_buffer + bytes_received
3881 Возвращает total_bytes_received
```

<a id="sym-1197785"></a>

## MemPro::GenericPlatform::SetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3895 · prototype

```
void MemPro::GenericPlatform::SetEvent(void * p_os_event_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197737) · [вариант 2](symbols-1198.md#sym-1197788)

Употребления имени в той же области · [строка 3914](symbols-1198.md#sym-1197786)

Комментарий исходника

```
------------------------------------------------------------------------
```

<a id="sym-1197786"></a>

## MemPro::GenericPlatform::MemProCreateEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3898 · function

```
void MemPro::GenericPlatform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3898–3915

```
3904 Вызывает MEMPRO_ASSERT(os_event_mem_size >= sizeof(PlatformEvent))
3906 Объявляет — PlatformEvent& platform_event = *(PlatformEvent*)p_os_event_mem;
3908 Вызывает pthread_cond_init(&platform_event.m_Cond, NULL)
3909 Вызывает pthread_mutex_init(&platform_event.m_Mutex, NULL)
3910 Записывает в platform_event.m_Signalled значение false
3911 Записывает в platform_event.m_AutoReset значение auto_reset
3913 Если (initial_state)
3914   Вызывает SetEvent(p_os_event_mem)
```

<a id="sym-1197787"></a>

## MemPro::GenericPlatform::DestroyEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3918 · function

```
void MemPro::GenericPlatform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3918–3924

```
3920 Объявляет — PlatformEvent& platform_event = *(PlatformEvent*)p_os_event_mem;
3922 Вызывает pthread_mutex_destroy(&platform_event.m_Mutex)
3923 Вызывает pthread_cond_destroy(&platform_event.m_Cond)
```

<a id="sym-1197788"></a>

## MemPro::GenericPlatform::SetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3927 · function

```
void MemPro::GenericPlatform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3927–3935

```
3929 Объявляет — PlatformEvent& platform_event = *(PlatformEvent*)p_os_event_mem;
3931 Вызывает pthread_mutex_lock(&platform_event.m_Mutex)
3932 Записывает в platform_event.m_Signalled значение true
3933 Вызывает pthread_mutex_unlock(&platform_event.m_Mutex)
3934 Вызывает pthread_cond_signal(&platform_event.m_Cond)
```

<a id="sym-1197789"></a>

## MemPro::GenericPlatform::ResetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3938 · function

```
void MemPro::GenericPlatform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3938–3945

```
3940 Объявляет — PlatformEvent& platform_event = *(PlatformEvent*)p_os_event_mem;
3942 Вызывает pthread_mutex_lock(&platform_event.m_Mutex)
3943 Записывает в platform_event.m_Signalled значение false
3944 Вызывает pthread_mutex_unlock(&platform_event.m_Mutex)
```

<a id="sym-1197790"></a>

## MemPro::GenericPlatform::WaitEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 3948 · function

```
int MemPro::GenericPlatform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 3948–3996

```
3950 Объявляет — PlatformEvent& platform_event = *(PlatformEvent*)p_os_event_mem;
3952 Вызывает pthread_mutex_lock(&platform_event.m_Mutex)
3954 Если (platform_event.m_Signalled)
3956   Записывает в platform_event.m_Signalled значение false
3957   Вызывает pthread_mutex_unlock(&platform_event.m_Mutex)
3958   Возвращает true
3961 Если (timeout == -1)
3963   Цикл с условием — while (!platform_event.m_Signalled)
3964     Вызывает pthread_cond_wait(&platform_event.m_Cond, &platform_event.m_Mutex)
3966   Если (!platform_event.m_AutoReset)
3967     Записывает в platform_event.m_Signalled значение false
3969   Вызывает pthread_mutex_unlock(&platform_event.m_Mutex)
3971   Возвращает true
3973 Иначе
3975   Объявляет — timeval curr;
3976   Вызывает gettimeofday(&curr, NULL)
3978   Объявляет — timespec time;
3979   Записывает в time.tv_sec значение curr.tv_sec + timeout / 1000
3980   Записывает в time.tv_nsec значение (curr.tv_usec * 1000) + ((timeout % 1000) * 1000000)
3982   Вызывает pthread_cond_timedwait(&platform_event.m_Cond, &platform_event.m_Mutex, &time)
3984   Если (platform_event.m_Signalled)
3986     Если (!platform_event.m_AutoReset)
3987       Записывает в platform_event.m_Signalled значение false
3989     Вызывает pthread_mutex_unlock(&platform_event.m_Mutex)
3990     Возвращает true
3993   Вызывает pthread_mutex_unlock(&platform_event.m_Mutex)
3994   Возвращает false
```

<a id="sym-1197791"></a>

## MemPro::GenericPlatform::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4008 · function

```
void MemPro::GenericPlatform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4008–4016

```
4010 Вызывает MEMPRO_ASSERT(os_thread_mem_size >= sizeof(PlatformThread))
4011 Операция — new (p_os_thread_mem)PlatformThread()
4012 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
4013 Записывает в platform_thread.m_Alive значение false
4014 Записывает в platform_thread.mp_ThreadMain значение NULL
4015 Записывает в platform_thread.mp_Param значение NULL
```

<a id="sym-1197792"></a>

## MemPro::GenericPlatform::DestroyThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4019 · function

```
void MemPro::GenericPlatform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4019–4023

```
4021 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
4022 Вызывает platform_thread.~PlatformThread()
```

<a id="sym-1197793"></a>

## MemPro::GenericPlatform::PlatformThreadMain

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4026 · function

```
void * MemPro::GenericPlatform::PlatformThreadMain(void * p_param)
```

AST · строки 4026–4035

```
4028 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_param;
4030 Записывает в platform_thread.m_Alive значение true
4031 Объявляет — unsigned long ret = (unsigned long)platform_thread.mp_ThreadMain(platform_thread.mp_Param);
4032 Записывает в platform_thread.m_Alive значение false
4034 Возвращает NULL
```

<a id="sym-1197794"></a>

## MemPro::GenericPlatform::StartThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4038 · function

```
int MemPro::GenericPlatform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4038–4047

```
4040 Объявляет — PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
4041 Записывает в platform_thread.mp_ThreadMain значение p_thread_main
4042 Записывает в platform_thread.mp_Param значение p_param
4044 Вызывает pthread_create(&platform_thread.m_Handle, NULL, PlatformThreadMain, p_os_thread_mem)
4046 Возвращает 0
```

<a id="sym-1197795"></a>

## MemPro::GenericPlatform::IsThreadAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4050 · function

```
bool MemPro::GenericPlatform::IsThreadAlive(const void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4050–4054

```
4052 Объявляет — const PlatformThread& platform_thread = *(PlatformThread*)p_os_thread_mem;
4053 Возвращает platform_thread.m_Alive
```

<a id="sym-1197796"></a>

## MemPro::GenericPlatform::MemProInterlockedCompareExchange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4061 · function

```
int64 MemPro::GenericPlatform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4061–4069

```
4063 Вызывает g_CASCritSec.Enter()
4064 Объявляет — int64 old_value = *dest;
4065 Если (*dest == comperand)
4066   Записывает в *dest значение exchange
4067 Вызывает g_CASCritSec.Leave()
4068 Возвращает old_value
```

<a id="sym-1197797"></a>

## MemPro::GenericPlatform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4072 · function

```
int64 MemPro::GenericPlatform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4072–4079

```
4074 Вызывает g_CASCritSec.Enter()
4075 Объявляет — int64 old_value = *Addend;
4076 Обновляет *Addend операцией += с Value
4077 Вызывает g_CASCritSec.Leave()
4078 Возвращает old_value
```

<a id="sym-1197798"></a>

## MemPro::GenericPlatform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4082 · function

```
void MemPro::GenericPlatform::SwapEndian(unsigned int & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4082–4089

```
4084 Ветка препроцессора — #ifdef MEMPRO_PLATFORM_APPLE
4085   Записывает в value значение __builtin_bswap32(value)
4086   Ветка препроцессора — #else
4087     Записывает в value значение __bswap_32(value)
```

<a id="sym-1197799"></a>

## MemPro::GenericPlatform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4092 · function

```
void MemPro::GenericPlatform::SwapEndian(uint64 & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4092–4099

```
4094 Ветка препроцессора — #ifdef MEMPRO_PLATFORM_APPLE
4095   Записывает в value значение __builtin_bswap64(value)
4096   Ветка препроцессора — #else
4097     Записывает в value значение __bswap_64(value)
```

<a id="sym-1197800"></a>

## MemPro::GenericPlatform::DebugBreak

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4102 · function

```
void MemPro::GenericPlatform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

Передаёт управление __builtin_trap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4102–4105

```
4104 Вызывает __builtin_trap()
```

<a id="sym-1197801"></a>

## MemPro::GenericPlatform::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4108 · function

```
void * MemPro::GenericPlatform::Alloc(int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4108–4115

```
4110 Ветка препроцессора — #ifdef __UNREAL__
4111   Вызывает LLM_SCOPED_PAUSE_TRACKING(ELLMAllocType::System)
4114 Возвращает malloc(size)
```

<a id="sym-1197802"></a>

## MemPro::GenericPlatform::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4118 · function

```
void MemPro::GenericPlatform::Free(void * p,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4118–4125

```
4120 Ветка препроцессора — #ifdef __UNREAL__
4121   Вызывает LLM_SCOPED_PAUSE_TRACKING(ELLMAllocType::System)
4124 Вызывает free(p)
```

<a id="sym-1197803"></a>

## MemPro::GenericPlatform::SetThreadName

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4128 · function

```
void MemPro::GenericPlatform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4128–4131

```
4129 Пустое тело функции.
```

<a id="sym-1197804"></a>

## MemPro::GenericPlatform::Sleep

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4134 · function

```
void MemPro::GenericPlatform::Sleep(int ms)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

Передаёт управление usleep с аргументами ms * 1000. Сам вызов записан как отдельная инструкция.

AST · строки 4134–4137

```
4136 Вызывает usleep(ms * 1000)
```

<a id="sym-1197805"></a>

## MemPro::GenericPlatform::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4140 · function

```
void MemPro::GenericPlatform::SendPageState(bool,SendPageStateFunction,void *)
```

AST · строки 4140–4143

```
4141 Пустое тело функции.
```

<a id="sym-1197806"></a>

## MemPro::GenericPlatform::GetVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4146 · function

```
void MemPro::GenericPlatform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4146–4151

```
4149 Записывает в reserved значение 0
4150 Записывает в committed значение 0
```

<a id="sym-1197807"></a>

## MemPro::GenericPlatform::GetExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4154 · function

```
bool MemPro::GenericPlatform::GetExtraModuleInfo(int64,int &,void *,int,char *,int)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4154–4158

```
4157 Возвращает false
```

<a id="sym-1197808"></a>

## MemPro::GenericPlatform::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4170 · function

```
int MemPro::GenericPlatform::EnumerateLoadedModulesCallback(struct dl_phdr_info * info,size_t size,void * data)
```

AST · строки 4170–4205

```
4172 Объявляет — EnumModulesContext* p_context = (EnumModulesContext*)data;
4174 Объявляет — int64 module_base = 0;
4175 Цикл — for (int j = 0; j < info->dlpi_phnum; j++)
4177   Если (info->dlpi_phdr[j].p_type == PT_LOAD)
4179     Записывает в module_base значение info->dlpi_addr + info->dlpi_phdr[j].p_vaddr
4180     Выходит из ближайшего цикла или switch — break;
4184 Если (!p_context->m_ModuleCount)
4186   Объявляет — int64 base_address = 0xabcdefabcdef1LL;
4189   Объявляет — char arg1[20];
4190   Объявляет — char char_filename[MAX_PATH];
4191   Вызывает sprintf(arg1, "/proc/%d/exe", getpid())
4192   Вызывает memset(char_filename, 0, MAX_PATH)
4193   Вызывает readlink(arg1, char_filename, MAX_PATH-1)
4195   Вызывает p_context->mp_CallbackFunction(base_address, char_filename, p_context->mp_Context)
4197 Иначе
4199   Вызывает p_context->mp_CallbackFunction(module_base, info->dlpi_name, p_context->mp_Context)
4202 Операция — ++p_context->m_ModuleCount
4204 Возвращает 0
```

<a id="sym-1197809"></a>

## MemPro::GenericPlatform::MemProEnumerateLoadedModules

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4209 · function

```
void MemPro::GenericPlatform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4209–4240

```
4213 Объявляет — EnumModulesContext context;
4214 Записывает в context.mp_CallbackFunction значение p_callback_function
4215 Записывает в context.mp_Context значение p_context
4216 Записывает в context.m_ModuleCount значение 0
4218 Ветка препроцессора — #ifdef ENUMERATE_ALL_MODULES
4219   Вызывает dl_iterate_phdr(EnumerateLoadedModulesCallback, &context)
4224 Если (!context.m_ModuleCount)
4227   Объявляет — int64 module_base = (int64)0xabcdefabcdef1LL;
4230   Объявляет — char char_filename[MAX_PATH];
4233   Объявляет — char arg1[20];
4234   Вызывает sprintf(arg1, "/proc/%d/exe", getpid())
4235   Вызывает memset(char_filename, 0, MAX_PATH)
4236   Вызывает readlink(arg1, char_filename, MAX_PATH-1)
4238   Вызывает p_callback_function(module_base, char_filename, p_context)
```

<a id="sym-1197810"></a>

## MemPro::GenericPlatform::DebugWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4243 · function

```
void MemPro::GenericPlatform::DebugWrite(const char * p_message)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

Передаёт управление printf с аргументами "%s", p_message. Сам вызов записан как отдельная инструкция.

AST · строки 4243–4246

```
4245 Вызывает printf("%s", p_message)
```

<a id="sym-1197811"></a>

## MemPro::GenericPlatform::MemCpy

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4249 · function

```
void MemPro::GenericPlatform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4249–4253

```
4251 Вызывает MEMPRO_ASSERT(dest_size >= source_size)
4252 Вызывает memcpy(p_dest, p_source, source_size)
```

<a id="sym-1197812"></a>

## MemPro::GenericPlatform::SPrintF

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4256 · function

```
void MemPro::GenericPlatform::SPrintF(char * p_dest,int,const char * p_format,const char * p_str)
```

Передаёт управление sprintf с аргументами p_dest, p_format, p_str. Сам вызов записан как отдельная инструкция.

AST · строки 4256–4259

```
4258 Вызывает sprintf(p_dest, p_format, p_str)
```

<a id="sym-1197813"></a>

## MemPro::GenericPlatform::MemProCreateFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4262 · function

```
void MemPro::GenericPlatform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4262–4267

```
4264 Вызывает MEMPRO_ASSERT(os_file_mem_size >= sizeof(FILE*))
4265 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
4266 Записывает в p_file значение NULL
```

<a id="sym-1197814"></a>

## MemPro::GenericPlatform::DestroyFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4270 · function

```
void MemPro::GenericPlatform::DestroyFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4270–4274

```
4272 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
4273 Записывает в p_file значение NULL
```

<a id="sym-1197815"></a>

## MemPro::GenericPlatform::OpenFileForWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4277 · function

```
bool MemPro::GenericPlatform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4277–4283

```
4279 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
4280 Записывает в p_file значение fopen(p_filename, "wb")
4281 Вызывает MEMPRO_ASSERT(p_file)
4282 Возвращает p_file != NULL
```

<a id="sym-1197816"></a>

## MemPro::GenericPlatform::CloseFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4286 · function

```
void MemPro::GenericPlatform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4286–4291

```
4288 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
4289 Вызывает fclose(p_file)
4290 Записывает в p_file значение NULL
```

<a id="sym-1197817"></a>

## MemPro::GenericPlatform::FlushFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4294 · function

```
void MemPro::GenericPlatform::FlushFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4294–4298

```
4296 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
4297 Вызывает fflush(p_file)
```

<a id="sym-1197818"></a>

## MemPro::GenericPlatform::WriteFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4301 · function

```
bool MemPro::GenericPlatform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
```

AST · строки 4301–4305

```
4303 Объявляет — FILE*& p_file = *(FILE**)p_os_file_mem;
4304 Возвращает fwrite(p_data, size, 1, p_file) == 1
```

<a id="sym-1197819"></a>

## MemPro::GenericPlatform::GetDumpFilename

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4309 · function

```
void MemPro::GenericPlatform::GetDumpFilename(char * p_filename,int max_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_WIN_BASED_PLATFORM) → #elif defined(MEMPRO_UNIX_BASED_PLATFORM)
#ifdef MEMPRO_WRITE_DUMP
```

AST · строки 4309–4323

```
4311 Ветка препроцессора — #ifdef __UNREAL__
4312   Объявляет — const FString Directory = FPaths::ProfilingDir() / "MemPro";
4313   Вызывает IFileManager::Get().MakeDirectory(*Directory, true)
4315   Объявляет — const FDateTime FileDate = FDateTime::Now();
4316   Объявляет — FString Filename = FString::Printf(TEXT("%s/MemPro_%s.mempro_dump"), *Directory, *FileDate.ToString());
4317   Вызывает FPaths::NormalizeFilename(Filename)
4319   Вызывает Platform::MemCpy(p_filename, max_length, TCHAR_TO_ANSI(*Filename), (int)(strlen(TCHAR_TO_ANSI(*Filename)) + 1))
4320   Ветка препроцессора — #else
4321     Вызывает Platform::MemCpy(p_filename, max_length, MEMPRO_WRITE_DUMP, strlen(MEMPRO_WRITE_DUMP) + 1)
```

<a id="sym-1197820"></a>

## MemPro::Platform::CreateLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4344 · function

```
void MemPro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 4344–4347

```
4346 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1197821"></a>

## MemPro::Platform::DestroyLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4350 · function

```
void MemPro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4350–4353

```
4352 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1197822"></a>

## MemPro::Platform::TakeLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4356 · function

```
void MemPro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4356–4359

```
4358 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1197823"></a>

## MemPro::Platform::ReleaseLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4362 · function

```
void MemPro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4362–4365

```
4364 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1197824"></a>

## MemPro::Platform::UninitialiseSockets

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4369 · function

```
void MemPro::Platform::UninitialiseSockets()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::UninitialiseSockets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4369–4372

```
4371 Вызывает GenericPlatform::UninitialiseSockets()
```

<a id="sym-1197825"></a>

## MemPro::Platform::CreateSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4377 · function

```
void MemPro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 4377–4380

```
4379 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1197826"></a>

## MemPro::Platform::IsValidSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4385 · function

```
bool MemPro::Platform::IsValidSocket(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::IsValidSocket с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4385–4388

```
4387 Возвращает GenericPlatform::IsValidSocket(p_os_socket_mem)
```

<a id="sym-1197827"></a>

## MemPro::Platform::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4393 · function

```
void MemPro::Platform::Disconnect(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::Disconnect с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4393–4396

```
4395 Вызывает GenericPlatform::Disconnect(p_os_socket_mem)
```

<a id="sym-1197828"></a>

## MemPro::Platform::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4401 · function

```
bool MemPro::Platform::StartListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::StartListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4401–4404

```
4403 Возвращает GenericPlatform::StartListening(p_os_socket_mem)
```

<a id="sym-1197829"></a>

## MemPro::Platform::BindSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4409 · function

```
bool MemPro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4409–4412

```
4411 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1197830"></a>

## MemPro::Platform::AcceptSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4417 · function

```
bool MemPro::Platform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_os_socket_mem, p_client_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4417–4420

```
4419 Возвращает GenericPlatform::AcceptSocket(p_os_socket_mem, p_client_os_socket_mem)
```

<a id="sym-1197831"></a>

## MemPro::Platform::SocketSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4425 · function

```
bool MemPro::Platform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4425–4428

```
4427 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size)
```

<a id="sym-1197832"></a>

## MemPro::Platform::SocketReceive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4433 · function

```
int MemPro::Platform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4433–4436

```
4435 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size)
```

<a id="sym-1197833"></a>

## MemPro::Platform::MemProCreateEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4440 · function

```
void MemPro::Platform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::MemProCreateEvent с аргументами  p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Сам вызов записан как отдельная инструкция.

AST · строки 4440–4451

```
4446 Вызывает GenericPlatform::MemProCreateEvent( p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1197834"></a>

## MemPro::Platform::DestroyEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4454 · function

```
void MemPro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4454–4457

```
4456 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1197835"></a>

## MemPro::Platform::SetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4460 · function

```
void MemPro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4460–4463

```
4462 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1197836"></a>

## MemPro::Platform::ResetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4466 · function

```
void MemPro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4466–4469

```
4468 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1197837"></a>

## MemPro::Platform::WaitEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4472 · function

```
int MemPro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4472–4475

```
4474 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1197838"></a>

## MemPro::Platform::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4478 · function

```
void MemPro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::CreateThread с аргументами p_os_thread_mem, os_thread_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 4478–4481

```
4480 Вызывает GenericPlatform::CreateThread(p_os_thread_mem, os_thread_mem_size)
```

<a id="sym-1197839"></a>

## MemPro::Platform::DestroyThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4484 · function

```
void MemPro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4484–4487

```
4486 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1197840"></a>

## MemPro::Platform::StartThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4490 · function

```
int MemPro::Platform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::StartThread с аргументами p_os_thread_mem, p_thread_main, p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4490–4493

```
4492 Возвращает GenericPlatform::StartThread(p_os_thread_mem, p_thread_main, p_param)
```

<a id="sym-1197841"></a>

## MemPro::Platform::IsThreadAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4496 · function

```
bool MemPro::Platform::IsThreadAlive(const void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::IsThreadAlive с аргументами p_os_thread_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4496–4499

```
4498 Возвращает GenericPlatform::IsThreadAlive(p_os_thread_mem)
```

<a id="sym-1197842"></a>

## MemPro::Platform::MemProInterlockedCompareExchange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4502 · function

```
int64 MemPro::Platform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::MemProInterlockedCompareExchange с аргументами dest, exchange, comperand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4502–4505

```
4504 Возвращает GenericPlatform::MemProInterlockedCompareExchange(dest, exchange, comperand)
```

<a id="sym-1197843"></a>

## MemPro::Platform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4508 · function

```
int64 MemPro::Platform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::MemProInterlockedExchangeAdd с аргументами Addend, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4508–4511

```
4510 Возвращает GenericPlatform::MemProInterlockedExchangeAdd(Addend, Value)
```

<a id="sym-1197844"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4514 · function

```
void MemPro::Platform::SwapEndian(unsigned int & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 4514–4517

```
4516 Вызывает GenericPlatform::SwapEndian(value)
```

<a id="sym-1197845"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4520 · function

```
void MemPro::Platform::SwapEndian(uint64 & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 4520–4523

```
4522 Вызывает GenericPlatform::SwapEndian(value)
```

<a id="sym-1197846"></a>

## MemPro::Platform::DebugBreak

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4526 · function

```
void MemPro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::DebugBreak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4526–4529

```
4528 Вызывает GenericPlatform::DebugBreak()
```

<a id="sym-1197847"></a>

## MemPro::Platform::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4532 · function

```
void * MemPro::Platform::Alloc(int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::Alloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4532–4535

```
4534 Возвращает GenericPlatform::Alloc(size)
```

<a id="sym-1197848"></a>

## MemPro::Platform::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4538 · function

```
void MemPro::Platform::Free(void * p,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::Free с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 4538–4541

```
4540 Вызывает GenericPlatform::Free(p, size)
```

<a id="sym-1197849"></a>

## MemPro::Platform::GetHiResTimer

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4544 · function

```
int64 MemPro::Platform::GetHiResTimer()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST с фрагментами · строки 4544–4563

```
4546 Ветка препроцессора — #ifdef MEMPRO64
4547   Ветка препроцессора — #ifdef _M_ARM64
4549     Возвращает (int)_ReadStatusReg(ARM64_CNTVCT)
4550     Ветка препроцессора — #else
4551       Возвращает (int64)__rdtsc()
4553   Ветка препроцессора — #else
4554     Фрагмент с неоднозначным синтаксисом — __asm
4556     Операция — ;
4556     Объявляет — Flush the pipeline XOR eax, eax CPUID ;
4559     Объявляет — Get RDTSC counter in edx : eax RDTSC
```

<a id="sym-1197850"></a>

## MemPro::Platform::GetHiResTimerFrequency

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4567 · function

```
int64 MemPro::Platform::GetHiResTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST · строки 4567–4582

```
4569 Объявляет — static bool calculated_frequency = false;
4570 Объявляет — static int64 frequency = 1;
4571 Если (!calculated_frequency)
4573   Записывает в calculated_frequency значение true
4574   Вызывает Platform::Sleep(100)
4575   Объявляет — int64 start = GetHiResTimer();
4576   Вызывает Platform::Sleep(1000)
4577   Объявляет — int64 end = GetHiResTimer();
4578   Записывает в frequency значение end - start
4581 Возвращает frequency
```

<a id="sym-1197851"></a>

## MemPro::Platform::SetThreadName

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4585 · function

```
void MemPro::Platform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::SetThreadName с аргументами thread_id, p_name. Сам вызов записан как отдельная инструкция.

AST · строки 4585–4588

```
4587 Вызывает GenericPlatform::SetThreadName(thread_id, p_name)
```

<a id="sym-1197852"></a>

## MemPro::Platform::Sleep

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4591 · function

```
void MemPro::Platform::Sleep(int ms)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::Sleep с аргументами ms. Сам вызов записан как отдельная инструкция.

AST · строки 4591–4594

```
4593 Вызывает GenericPlatform::Sleep(ms)
```

<a id="sym-1197853"></a>

## MemPro::VirtualUnwindStackWalk

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4598 · function

```
VOID MemPro::VirtualUnwindStackWalk(void ** stack,int max_stack_size)
```

AST · строки 4598–4653

```
4600 Ветка препроцессора — #ifndef MEMPRO64
4601   Операция — #error USE_RTLVIRTUALUNWIND only available on x64 builds. Please use a different stack walk function.
4604 Объявляет — CONTEXT context;
4605 Вызывает memset(&context, 0, sizeof(context))
4606 Вызывает RtlCaptureContext(&context)
4608 Объявляет — UNWIND_HISTORY_TABLE unwind_history_table;
4609 Вызывает RtlZeroMemory(&unwind_history_table, sizeof(UNWIND_HISTORY_TABLE))
4611 Объявляет — int frame = 0;
4612 Цикл — for (; frame < max_stack_size-1; ++frame)
4614   Записывает в stack[frame] значение (void*)context.Rip
4616   Объявляет — ULONG64 image_base;
4617   Объявляет — PRUNTIME_FUNCTION runtime_function = RtlLookupFunctionEntry(context.Rip, &image_base, &unwind_history_table);
4619   Если (!runtime_function)
4623     Записывает в context.Rip значение (ULONG64)(*(PULONG64)context.Rsp)
4624     Обновляет context.Rsp операцией += с 8
4626   Иначе
4629     Объявляет — KNONVOLATILE_CONTEXT_POINTERS nv_context;
4630     Вызывает RtlZeroMemory(&nv_context, sizeof(KNONVOLATILE_CONTEXT_POINTERS))
4632     Объявляет — PVOID handler_data;
4633     Объявляет — ULONG64 establisher_frame;
4635     Вызывает RtlVirtualUnwind( 0/*UNW_FLAG_NHANDLER*/, image_base, context.Rip, runtime_function, &context, &handler_data, &establisher_frame, &nv_context)
4648   Если (!context.Rip)
4649     Выходит из ближайшего цикла или switch — break;
4652 Записывает в stack[frame] значение 0
```

<a id="sym-1197854"></a>

## MemPro::Platform::GetStackTrace

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4657 · function

```
void MemPro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST · строки 4657–4723

```
4659 Ветка препроцессора — #if defined(__UNREAL__)
4660   Записывает в stack_size значение FPlatformStackWalk::CaptureStackBackTrace( (uint64*)stack, g_StackTraceSize )
4661   Ветка препроцессора — #else
4662     Ветка препроцессора — #if defined(USE_STACKWALK64)
4664       Ветка препроцессора — #ifdef MEMPRO64
4665         Операция — #error USE_STACKWALK64 only works in x86 builds. Please use a different stack walk funtion.
4669       Объявляет — CONTEXT context;
4670       Вызывает memset(&context, 0, sizeof(context))
4671       Вызывает RtlCaptureContext(&context)
4674       Объявляет — STACKFRAME64 stack_frame;
4675       Вызывает memset(&stack_frame, 0, sizeof(stack_frame))
4676       Записывает в stack_frame.AddrPC.Mode значение AddrModeFlat
4677       Записывает в stack_frame.AddrFrame.Mode значение AddrModeFlat
4678       Записывает в stack_frame.AddrStack.Mode значение AddrModeFlat
4679       Ветка препроцессора — #ifdef MEMPRO64
4680         Объявляет — DWORD machine = IMAGE_FILE_MACHINE_IA64;
4681         Записывает в stack_frame.AddrPC.Offset значение context.Rip
4682         Записывает в stack_frame.AddrFrame.Offset значение context.Rsp
4683         Записывает в stack_frame.AddrStack.Offset значение context.Rbp
4684         Ветка препроцессора — #else
4685           Объявляет — DWORD machine = IMAGE_FILE_MACHINE_I386;
4686           Записывает в stack_frame.AddrPC.Offset значение context.Eip
4687           Записывает в stack_frame.AddrFrame.Offset значение context.Ebp
4688           Записывает в stack_frame.AddrStack.Offset значение context.Esp
4690       Объявляет — HANDLE thread = GetCurrentThread();
4692       Объявляет — static HANDLE process = GetCurrentProcess();
4694       Записывает в stack_size значение 0
4695       Цикл с условием — while(StackWalk64( machine, process, thread, &stack_frame, &context, NULL, SymFunctionTableAccess64, SymGetModuleBase64, NULL) && stack_size < g_StackTraceSize)
4706         Объявляет — void* p = (void*)(stack_frame.AddrPC.Offset);
4707         Записывает в stack[stack_size++] значение p
4709       Записывает в hash значение GetHash(stack, stack_size)
4710       Ветка препроцессора — #elif defined(USE_RTLVIRTUALUNWIND)
4711         Вызывает MemPro::VirtualUnwindStackWalk(stack, g_StackTraceSize)
4712         Записывает в hash значение GetHashAndStackSize(stack, stack_size)
4713         Ветка препроцессора — #elif defined(USE_RTLCAPTURESTACKBACKTRACE)
4714           Вызывает MemPro::RTLCaptureStackBackTrace(stack, g_StackTraceSize, hash, stack_size)
4715           Ветка препроцессора — #else
4716             Вызывает memset(stack, 0, g_StackTraceSize * sizeof(void*))
4717             Вызывает CaptureStackBackTrace(0, g_StackTraceSize, stack, (PDWORD)&hash)
4718             Цикл — for(stack_size = 0; stack_size<g_StackTraceSize; ++stack_size)
4719               Если (!stack[stack_size])
4720                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1197855"></a>

## MemPro::Platform::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4726 · function

```
void MemPro::Platform::SendPageState(bool send_memory,SendPageStateFunction send_page_state_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST · строки 4726–4792

```
4731 Объявляет — MEMORY_BASIC_INFORMATION info;
4732 Вызывает memset(&info, 0, sizeof(info))
4734 Объявляет — uint64 addr = 0;
4736 Объявляет — HANDLE process = GetCurrentProcess();
4738 Объявляет — bool found_page = false;
4740 Цикл с условием — while(addr < MEMPRO_MAX_ADDRESS)
4742   Объявляет — uint64 last_addr = addr;
4744   Если (VirtualQueryEx(process, (void*)addr, &info, sizeof(info)) != 0)
4746     Если ((info.State == MEM_RESERVE || info.State == MEM_COMMIT) && info.Protect != PAGE_NOACCESS)
4748       Объявляет — PageState page_state;
4749       Выбор ветви — switch(info.State)
4751         Ветка MEM_RESERVE
4751           Записывает в page_state значение MemPro::Reserved
4751           Выходит из ближайшего цикла или switch — break;
4752         Ветка MEM_COMMIT
4752           Записывает в page_state значение MemPro::Committed
4752           Выходит из ближайшего цикла или switch — break;
4753         Ветка default
4753           Записывает в page_state значение MemPro::Committed
4753           Вызывает Platform::DebugBreak()
4753           Выходит из ближайшего цикла или switch — break;
4756       Объявляет — PageType page_type;
4757       Выбор ветви — switch(info.Type)
4759         Ветка MEM_IMAGE
4759           Записывает в page_type значение page_Image
4759           Выходит из ближайшего цикла или switch — break;
4760         Ветка MEM_MAPPED
4760           Записывает в page_type значение page_Mapped
4760           Выходит из ближайшего цикла или switch — break;
4761         Ветка MEM_PRIVATE
4761           Записывает в page_type значение page_Private
4761           Выходит из ближайшего цикла или switch — break;
4762         Ветка default
4762           Записывает в page_type значение page_Unknown
4762           Выходит из ближайшего цикла или switch — break;
4765       Объявляет — bool send_page_mem = send_memory && page_state == Committed && (info.Protect & (PAGE_NOACCESS | PAGE_EXECUTE | PAGE_GUARD)) == 0;
4767       Вызывает send_page_state_function( info.BaseAddress, info.RegionSize, page_state, page_type, info.Protect, send_page_mem, MEMPRO_PAGE_SIZE, p_context)
4778     Обновляет addr операцией += с info.RegionSize
4779     Записывает в found_page значение true
4781   Иначе
4783     Если (!found_page)
4784       Обновляет addr операцией += с MEMPRO_PAGE_SIZE
4785     Иначе
4786       Выходит из ближайшего цикла или switch — break;
4789   Если (addr < last_addr)
4790     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1197856"></a>

## MemPro::Platform::GetVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4795 · function

```
void MemPro::Platform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::GetVirtualMemStats с аргументами reserved, committed. Сам вызов записан как отдельная инструкция.

AST · строки 4795–4798

```
4797 Вызывает GenericPlatform::GetVirtualMemStats(reserved, committed)
```

<a id="sym-1197857"></a>

## MemPro::Platform::GetExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4801 · function

```
bool MemPro::Platform::GetExtraModuleInfo(int64 ModuleBase,int & age,void * p_guid,int guid_size,char * p_pdb_filename,int pdb_filename_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::GetExtraModuleInfo с аргументами  ModuleBase, age, p_guid, guid_size, p_pdb_filename, pdb_filename_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4801–4816

```
4809 Возвращает GenericPlatform::GetExtraModuleInfo( ModuleBase, age, p_guid, guid_size, p_pdb_filename, pdb_filename_size)
```

<a id="sym-1197858"></a>

## MemPro::Platform::MemProEnumerateLoadedModules

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4819 · function

```
void MemPro::Platform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::MemProEnumerateLoadedModules с аргументами p_callback_function, p_context. Сам вызов записан как отдельная инструкция.

AST · строки 4819–4824

```
4823 Вызывает GenericPlatform::MemProEnumerateLoadedModules(p_callback_function, p_context)
```

<a id="sym-1197859"></a>

## MemPro::Platform::DebugWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4827 · function

```
void MemPro::Platform::DebugWrite(const char * p_message)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_message. Сам вызов записан как отдельная инструкция.

AST · строки 4827–4830

```
4829 Вызывает GenericPlatform::DebugWrite(p_message)
```

<a id="sym-1197860"></a>

## MemPro::Platform::MemProMemoryBarrier

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4833 · function

```
void MemPro::Platform::MemProMemoryBarrier()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST · строки 4833–4840

```
4835 Ветка препроцессора — #if (!defined(MIDL_PASS) && defined(_M_IX86) && !defined(_M_CEE_PURE)) || defined(MemoryBarrier)
4836   Вызывает MemoryBarrier()
4837   Ветка препроцессора — #else
4838     Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-1197861"></a>

## MemPro::Platform::GetPlatform

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4843 · function

```
EPlatform MemPro::Platform::GetPlatform()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST · строки 4843–4846

```
4845 Возвращает Platform_Windows
```

<a id="sym-1197862"></a>

## MemPro::Platform::GetStackTraceSize

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4849 · function

```
int MemPro::Platform::GetStackTraceSize()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

AST · строки 4849–4852

```
4851 Возвращает g_StackTraceSize
```

<a id="sym-1197863"></a>

## MemPro::Platform::MemCpy

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4855 · function

```
void MemPro::Platform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::MemCpy с аргументами p_dest, dest_size, p_source, source_size. Сам вызов записан как отдельная инструкция.

AST · строки 4855–4858

```
4857 Вызывает GenericPlatform::MemCpy(p_dest, dest_size, p_source, source_size)
```

<a id="sym-1197864"></a>

## MemPro::Platform::SPrintF

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4861 · function

```
void MemPro::Platform::SPrintF(char * p_dest,int dest_size,const char * p_format,const char * p_str)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::SPrintF с аргументами p_dest, dest_size, p_format, p_str. Сам вызов записан как отдельная инструкция.

AST · строки 4861–4864

```
4863 Вызывает GenericPlatform::SPrintF(p_dest, dest_size, p_format, p_str)
```

<a id="sym-1197865"></a>

## MemPro::Platform::MemProCreateFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4867 · function

```
void MemPro::Platform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::MemProCreateFile с аргументами p_os_file_mem, os_file_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 4867–4870

```
4869 Вызывает GenericPlatform::MemProCreateFile(p_os_file_mem, os_file_mem_size)
```

<a id="sym-1197866"></a>

## MemPro::Platform::DestroyFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4873 · function

```
void MemPro::Platform::DestroyFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::DestroyFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4873–4876

```
4875 Вызывает GenericPlatform::DestroyFile(p_os_file_mem)
```

<a id="sym-1197867"></a>

## MemPro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4879 · function

```
bool MemPro::Platform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::OpenFileForWrite с аргументами p_os_file_mem, p_filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4879–4882

```
4881 Возвращает GenericPlatform::OpenFileForWrite(p_os_file_mem, p_filename)
```

<a id="sym-1197868"></a>

## MemPro::Platform::CloseFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4885 · function

```
void MemPro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::CloseFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4885–4888

```
4887 Вызывает GenericPlatform::CloseFile(p_os_file_mem)
```

<a id="sym-1197869"></a>

## MemPro::Platform::FlushFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4891 · function

```
void MemPro::Platform::FlushFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Передаёт управление GenericPlatform::FlushFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4891–4894

```
4893 Вызывает GenericPlatform::FlushFile(p_os_file_mem)
```

<a id="sym-1197870"></a>

## MemPro::Platform::WriteFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4897 · function

```
bool MemPro::Platform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
```

Возвращает результат GenericPlatform::WriteFile с аргументами p_os_file_mem, p_data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4897–4900

```
4899 Возвращает GenericPlatform::WriteFile(p_os_file_mem, p_data, size)
```

<a id="sym-1197871"></a>

## MemPro::Platform::GetDumpFilename

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4904 · function

```
void MemPro::Platform::GetDumpFilename(char * p_filename,int max_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN)
#ifdef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::GetDumpFilename с аргументами p_filename, max_length. Сам вызов записан как отдельная инструкция.

AST · строки 4904–4907

```
4906 Вызывает GenericPlatform::GetDumpFilename(p_filename, max_length)
```

<a id="sym-1197872"></a>

## MemPro::Platform::CreateLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4938 · function

```
void MemPro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 4938–4941

```
4940 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1197873"></a>

## MemPro::Platform::DestroyLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4944 · function

```
void MemPro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4944–4947

```
4946 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1197874"></a>

## MemPro::Platform::TakeLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4950 · function

```
void MemPro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4950–4953

```
4952 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1197875"></a>

## MemPro::Platform::ReleaseLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4956 · function

```
void MemPro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4956–4959

```
4958 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1197876"></a>

## MemPro::Platform::UninitialiseSockets

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4963 · function

```
void MemPro::Platform::UninitialiseSockets()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::UninitialiseSockets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4963–4966

```
4965 Вызывает GenericPlatform::UninitialiseSockets()
```

<a id="sym-1197877"></a>

## MemPro::Platform::CreateSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4971 · function

```
void MemPro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 4971–4974

```
4973 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1197878"></a>

## MemPro::Platform::IsValidSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4979 · function

```
bool MemPro::Platform::IsValidSocket(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::IsValidSocket с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4979–4982

```
4981 Возвращает GenericPlatform::IsValidSocket(p_os_socket_mem)
```

<a id="sym-1197879"></a>

## MemPro::Platform::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4987 · function

```
void MemPro::Platform::Disconnect(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::Disconnect с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 4987–4990

```
4989 Вызывает GenericPlatform::Disconnect(p_os_socket_mem)
```

<a id="sym-1197880"></a>

## MemPro::Platform::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 4995 · function

```
bool MemPro::Platform::StartListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::StartListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4995–4998

```
4997 Возвращает GenericPlatform::StartListening(p_os_socket_mem)
```

<a id="sym-1197881"></a>

## MemPro::Platform::BindSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5003 · function

```
bool MemPro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5003–5006

```
5005 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1197882"></a>

## MemPro::Platform::AcceptSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5011 · function

```
bool MemPro::Platform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_os_socket_mem, p_client_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5011–5014

```
5013 Возвращает GenericPlatform::AcceptSocket(p_os_socket_mem, p_client_os_socket_mem)
```

<a id="sym-1197883"></a>

## MemPro::Platform::SocketSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5019 · function

```
bool MemPro::Platform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5019–5022

```
5021 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size)
```

<a id="sym-1197884"></a>

## MemPro::Platform::SocketReceive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5027 · function

```
int MemPro::Platform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5027–5030

```
5029 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size)
```

<a id="sym-1197885"></a>

## MemPro::Platform::MemProCreateEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5034 · function

```
void MemPro::Platform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::MemProCreateEvent с аргументами  p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Сам вызов записан как отдельная инструкция.

AST · строки 5034–5045

```
5040 Вызывает GenericPlatform::MemProCreateEvent( p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1197886"></a>

## MemPro::Platform::DestroyEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5048 · function

```
void MemPro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5048–5051

```
5050 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1197887"></a>

## MemPro::Platform::SetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5054 · function

```
void MemPro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5054–5057

```
5056 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1197888"></a>

## MemPro::Platform::ResetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5060 · function

```
void MemPro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5060–5063

```
5062 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1197889"></a>

## MemPro::Platform::WaitEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5066 · function

```
int MemPro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5066–5069

```
5068 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1197890"></a>

## MemPro::Platform::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5072 · function

```
void MemPro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::CreateThread с аргументами p_os_thread_mem, os_thread_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 5072–5075

```
5074 Вызывает GenericPlatform::CreateThread(p_os_thread_mem, os_thread_mem_size)
```

<a id="sym-1197891"></a>

## MemPro::Platform::DestroyThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5078 · function

```
void MemPro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5078–5081

```
5080 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1197892"></a>

## MemPro::Platform::StartThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5084 · function

```
int MemPro::Platform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::StartThread с аргументами p_os_thread_mem, p_thread_main, p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5084–5087

```
5086 Возвращает GenericPlatform::StartThread(p_os_thread_mem, p_thread_main, p_param)
```

<a id="sym-1197893"></a>

## MemPro::Platform::IsThreadAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5090 · function

```
bool MemPro::Platform::IsThreadAlive(const void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::IsThreadAlive с аргументами p_os_thread_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5090–5093

```
5092 Возвращает GenericPlatform::IsThreadAlive(p_os_thread_mem)
```

<a id="sym-1197894"></a>

## MemPro::Platform::MemProInterlockedCompareExchange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5096 · function

```
int64 MemPro::Platform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::MemProInterlockedCompareExchange с аргументами dest, exchange, comperand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5096–5099

```
5098 Возвращает GenericPlatform::MemProInterlockedCompareExchange(dest, exchange, comperand)
```

<a id="sym-1197895"></a>

## MemPro::Platform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5102 · function

```
int64 MemPro::Platform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::MemProInterlockedExchangeAdd с аргументами Addend, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5102–5105

```
5104 Возвращает GenericPlatform::MemProInterlockedExchangeAdd(Addend, Value)
```

<a id="sym-1197896"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5108 · function

```
void MemPro::Platform::SwapEndian(unsigned int & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 5108–5111

```
5110 Вызывает GenericPlatform::SwapEndian(value)
```

<a id="sym-1197897"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5114 · function

```
void MemPro::Platform::SwapEndian(uint64 & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 5114–5117

```
5116 Вызывает GenericPlatform::SwapEndian(value)
```

<a id="sym-1197898"></a>

## MemPro::Platform::DebugBreak

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5120 · function

```
void MemPro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::DebugBreak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5120–5123

```
5122 Вызывает GenericPlatform::DebugBreak()
```

<a id="sym-1197899"></a>

## MemPro::Platform::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5126 · function

```
void * MemPro::Platform::Alloc(int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::Alloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5126–5129

```
5128 Возвращает GenericPlatform::Alloc(size)
```

<a id="sym-1197900"></a>

## MemPro::Platform::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5132 · function

```
void MemPro::Platform::Free(void * p,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::Free с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 5132–5135

```
5134 Вызывает GenericPlatform::Free(p, size)
```

<a id="sym-1197901"></a>

## MemPro::Platform::GetHiResTimer

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5138 · function

```
int64 MemPro::Platform::GetHiResTimer()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

AST · строки 5138–5143

```
5140 Объявляет — timeval curr;
5141 Вызывает gettimeofday(&curr, NULL)
5142 Возвращает ((int64)curr.tv_sec) * 1000000 + curr.tv_usec
```

<a id="sym-1197902"></a>

## MemPro::Platform::GetHiResTimerFrequency

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5147 · function

```
int64 MemPro::Platform::GetHiResTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

AST · строки 5147–5162

```
5149 Объявляет — static bool calculated_frequency = false;
5150 Объявляет — static int64 frequency = 1;
5151 Если (!calculated_frequency)
5153   Записывает в calculated_frequency значение true
5154   Вызывает Platform::Sleep(100)
5155   Объявляет — int64 start = GetHiResTimer();
5156   Вызывает Platform::Sleep(1000)
5157   Объявляет — int64 end = GetHiResTimer();
5158   Записывает в frequency значение end - start
5161 Возвращает frequency
```

<a id="sym-1197903"></a>

## MemPro::Platform::SetThreadName

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5165 · function

```
void MemPro::Platform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::SetThreadName с аргументами thread_id, p_name. Сам вызов записан как отдельная инструкция.

AST · строки 5165–5168

```
5167 Вызывает GenericPlatform::SetThreadName(thread_id, p_name)
```

<a id="sym-1197904"></a>

## MemPro::Platform::Sleep

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5171 · function

```
void MemPro::Platform::Sleep(int ms)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::Sleep с аргументами ms. Сам вызов записан как отдельная инструкция.

AST · строки 5171–5174

```
5173 Вызывает GenericPlatform::Sleep(ms)
```

<a id="sym-1197905"></a>

## MemPro::Platform::GetStackTrace

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5177 · function

```
void MemPro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

AST · строки 5177–5181

```
5179 Записывает в stack_size значение backtrace(stack, g_StackTraceSize)
5180 Записывает в hash значение GetHashAndStackSize(stack, stack_size)
```

<a id="sym-1197906"></a>

## MemPro::Platform::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5184 · function

```
void MemPro::Platform::SendPageState(bool send_memory,SendPageStateFunction send_page_state_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::SendPageState с аргументами  send_memory, send_page_state_function, p_context. Сам вызов записан как отдельная инструкция.

AST · строки 5184–5193

```
5189 Вызывает GenericPlatform::SendPageState( send_memory, send_page_state_function, p_context)
```

<a id="sym-1197907"></a>

## MemPro::Platform::GetVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5196 · function

```
void MemPro::Platform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::GetVirtualMemStats с аргументами reserved, committed. Сам вызов записан как отдельная инструкция.

AST · строки 5196–5199

```
5198 Вызывает GenericPlatform::GetVirtualMemStats(reserved, committed)
```

<a id="sym-1197908"></a>

## MemPro::Platform::GetExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5202 · function

```
bool MemPro::Platform::GetExtraModuleInfo(int64 ModuleBase,int & age,void * p_guid,int guid_size,char * p_pdb_filename,int pdb_filename_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::GetExtraModuleInfo с аргументами  ModuleBase, age, p_guid, guid_size, p_pdb_filename, pdb_filename_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5202–5217

```
5210 Возвращает GenericPlatform::GetExtraModuleInfo( ModuleBase, age, p_guid, guid_size, p_pdb_filename, pdb_filename_size)
```

<a id="sym-1197909"></a>

## MemPro::Platform::MemProEnumerateLoadedModules

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5220 · function

```
void MemPro::Platform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::MemProEnumerateLoadedModules с аргументами p_callback_function, p_context. Сам вызов записан как отдельная инструкция.

AST · строки 5220–5225

```
5224 Вызывает GenericPlatform::MemProEnumerateLoadedModules(p_callback_function, p_context)
```

<a id="sym-1197910"></a>

## MemPro::Platform::DebugWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5228 · function

```
void MemPro::Platform::DebugWrite(const char * p_message)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_message. Сам вызов записан как отдельная инструкция.

AST · строки 5228–5231

```
5230 Вызывает GenericPlatform::DebugWrite(p_message)
```

<a id="sym-1197911"></a>

## MemPro::Platform::MemProMemoryBarrier

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5234 · function

```
void MemPro::Platform::MemProMemoryBarrier()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление __sync_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5234–5237

```
5236 Вызывает __sync_synchronize()
```

<a id="sym-1197912"></a>

## MemPro::Platform::GetPlatform

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5240 · function

```
EPlatform MemPro::Platform::GetPlatform()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

AST · строки 5240–5243

```
5242 Возвращает Platform_Unix
```

<a id="sym-1197913"></a>

## MemPro::Platform::GetStackTraceSize

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5246 · function

```
int MemPro::Platform::GetStackTraceSize()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

AST · строки 5246–5249

```
5248 Возвращает g_StackTraceSize
```

<a id="sym-1197914"></a>

## MemPro::Platform::MemCpy

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5252 · function

```
void MemPro::Platform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::MemCpy с аргументами p_dest, dest_size, p_source, source_size. Сам вызов записан как отдельная инструкция.

AST · строки 5252–5255

```
5254 Вызывает GenericPlatform::MemCpy(p_dest, dest_size, p_source, source_size)
```

<a id="sym-1197915"></a>

## MemPro::Platform::SPrintF

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5258 · function

```
void MemPro::Platform::SPrintF(char * p_dest,int dest_size,const char * p_format,const char * p_str)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::SPrintF с аргументами p_dest, dest_size, p_format, p_str. Сам вызов записан как отдельная инструкция.

AST · строки 5258–5261

```
5260 Вызывает GenericPlatform::SPrintF(p_dest, dest_size, p_format, p_str)
```

<a id="sym-1197916"></a>

## MemPro::Platform::MemProCreateFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5264 · function

```
void MemPro::Platform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::MemProCreateFile с аргументами p_os_file_mem, os_file_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 5264–5267

```
5266 Вызывает GenericPlatform::MemProCreateFile(p_os_file_mem, os_file_mem_size)
```

<a id="sym-1197917"></a>

## MemPro::Platform::DestroyFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5270 · function

```
void MemPro::Platform::DestroyFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::DestroyFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5270–5273

```
5272 Вызывает GenericPlatform::DestroyFile(p_os_file_mem)
```

<a id="sym-1197918"></a>

## MemPro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5276 · function

```
bool MemPro::Platform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::OpenFileForWrite с аргументами p_os_file_mem, p_filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5276–5279

```
5278 Возвращает GenericPlatform::OpenFileForWrite(p_os_file_mem, p_filename)
```

<a id="sym-1197919"></a>

## MemPro::Platform::CloseFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5282 · function

```
void MemPro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::CloseFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5282–5285

```
5284 Вызывает GenericPlatform::CloseFile(p_os_file_mem)
```

<a id="sym-1197920"></a>

## MemPro::Platform::FlushFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5288 · function

```
void MemPro::Platform::FlushFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Передаёт управление GenericPlatform::FlushFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5288–5291

```
5290 Вызывает GenericPlatform::FlushFile(p_os_file_mem)
```

<a id="sym-1197921"></a>

## MemPro::Platform::WriteFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5294 · function

```
bool MemPro::Platform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
```

Возвращает результат GenericPlatform::WriteFile с аргументами p_os_file_mem, p_data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5294–5297

```
5296 Возвращает GenericPlatform::WriteFile(p_os_file_mem, p_data, size)
```

<a id="sym-1197922"></a>

## MemPro::Platform::GetDumpFilename

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5301 · function

```
void MemPro::Platform::GetDumpFilename(char * p_filename,int max_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX)
#ifdef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::GetDumpFilename с аргументами p_filename, max_length. Сам вызов записан как отдельная инструкция.

AST · строки 5301–5304

```
5303 Вызывает GenericPlatform::GetDumpFilename(p_filename, max_length)
```

<a id="sym-1197923"></a>

## MemPro::Platform::CreateLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5315 · function

```
void MemPro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 5315–5318

```
5317 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1197924"></a>

## MemPro::Platform::DestroyLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5321 · function

```
void MemPro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5321–5324

```
5323 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1197925"></a>

## MemPro::Platform::TakeLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5327 · function

```
void MemPro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5327–5330

```
5329 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1197926"></a>

## MemPro::Platform::ReleaseLock

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5333 · function

```
void MemPro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5333–5336

```
5335 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1197927"></a>

## MemPro::Platform::UninitialiseSockets

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5340 · function

```
void MemPro::Platform::UninitialiseSockets()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::UninitialiseSockets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5340–5343

```
5342 Вызывает GenericPlatform::UninitialiseSockets()
```

<a id="sym-1197928"></a>

## MemPro::Platform::CreateSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5348 · function

```
void MemPro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 5348–5351

```
5350 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1197929"></a>

## MemPro::Platform::IsValidSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5356 · function

```
bool MemPro::Platform::IsValidSocket(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::IsValidSocket с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5356–5359

```
5358 Возвращает GenericPlatform::IsValidSocket(p_os_socket_mem)
```

<a id="sym-1197930"></a>

## MemPro::Platform::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5364 · function

```
void MemPro::Platform::Disconnect(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::Disconnect с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5364–5367

```
5366 Вызывает GenericPlatform::Disconnect(p_os_socket_mem)
```

<a id="sym-1197931"></a>

## MemPro::Platform::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5372 · function

```
bool MemPro::Platform::StartListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::StartListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5372–5375

```
5374 Возвращает GenericPlatform::StartListening(p_os_socket_mem)
```

<a id="sym-1197932"></a>

## MemPro::Platform::BindSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5380 · function

```
bool MemPro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5380–5383

```
5382 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1197933"></a>

## MemPro::Platform::AcceptSocket

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5388 · function

```
bool MemPro::Platform::AcceptSocket(void * p_os_socket_mem,void * p_client_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_os_socket_mem, p_client_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5388–5391

```
5390 Возвращает GenericPlatform::AcceptSocket(p_os_socket_mem, p_client_os_socket_mem)
```

<a id="sym-1197934"></a>

## MemPro::Platform::SocketSend

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5396 · function

```
bool MemPro::Platform::SocketSend(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5396–5399

```
5398 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size)
```

<a id="sym-1197935"></a>

## MemPro::Platform::SocketReceive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5404 · function

```
int MemPro::Platform::SocketReceive(void * p_os_socket_mem,void * p_buffer,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifndef MEMPRO_WRITE_DUMP
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5404–5407

```
5406 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size)
```

<a id="sym-1197936"></a>

## MemPro::Platform::MemProCreateEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5411 · function

```
void MemPro::Platform::MemProCreateEvent(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::MemProCreateEvent с аргументами  p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Сам вызов записан как отдельная инструкция.

AST · строки 5411–5422

```
5417 Вызывает GenericPlatform::MemProCreateEvent( p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1197937"></a>

## MemPro::Platform::DestroyEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5425 · function

```
void MemPro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5425–5428

```
5427 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1197938"></a>

## MemPro::Platform::SetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5431 · function

```
void MemPro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5431–5434

```
5433 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1197939"></a>

## MemPro::Platform::ResetEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5437 · function

```
void MemPro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5437–5440

```
5439 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1197940"></a>

## MemPro::Platform::WaitEvent

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5443 · function

```
int MemPro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5443–5446

```
5445 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1197941"></a>

## MemPro::Platform::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5449 · function

```
void MemPro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::CreateThread с аргументами p_os_thread_mem, os_thread_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 5449–5452

```
5451 Вызывает GenericPlatform::CreateThread(p_os_thread_mem, os_thread_mem_size)
```

<a id="sym-1197942"></a>

## MemPro::Platform::DestroyThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5455 · function

```
void MemPro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5455–5458

```
5457 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1197943"></a>

## MemPro::Platform::StartThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5461 · function

```
int MemPro::Platform::StartThread(void * p_os_thread_mem,ThreadMain p_thread_main,void * p_param)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::StartThread с аргументами p_os_thread_mem, p_thread_main, p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5461–5464

```
5463 Возвращает GenericPlatform::StartThread(p_os_thread_mem, p_thread_main, p_param)
```

<a id="sym-1197944"></a>

## MemPro::Platform::IsThreadAlive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5467 · function

```
bool MemPro::Platform::IsThreadAlive(const void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::IsThreadAlive с аргументами p_os_thread_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5467–5470

```
5469 Возвращает GenericPlatform::IsThreadAlive(p_os_thread_mem)
```

<a id="sym-1197945"></a>

## MemPro::Platform::MemProInterlockedCompareExchange

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5473 · function

```
int64 MemPro::Platform::MemProInterlockedCompareExchange(int64 volatile * dest,int64 exchange,int64 comperand)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::MemProInterlockedCompareExchange с аргументами dest, exchange, comperand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5473–5476

```
5475 Возвращает GenericPlatform::MemProInterlockedCompareExchange(dest, exchange, comperand)
```

<a id="sym-1197946"></a>

## MemPro::Platform::MemProInterlockedExchangeAdd

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5479 · function

```
int64 MemPro::Platform::MemProInterlockedExchangeAdd(int64 volatile * Addend,int64 Value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::MemProInterlockedExchangeAdd с аргументами Addend, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5479–5482

```
5481 Возвращает GenericPlatform::MemProInterlockedExchangeAdd(Addend, Value)
```

<a id="sym-1197947"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5485 · function

```
void MemPro::Platform::SwapEndian(unsigned int & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 5485–5488

```
5487 Вызывает GenericPlatform::SwapEndian(value)
```

<a id="sym-1197948"></a>

## MemPro::Platform::SwapEndian

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5491 · function

```
void MemPro::Platform::SwapEndian(uint64 & value)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::SwapEndian с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 5491–5494

```
5493 Вызывает GenericPlatform::SwapEndian(value)
```

<a id="sym-1197949"></a>

## MemPro::Platform::DebugBreak

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5497 · function

```
void MemPro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::DebugBreak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5497–5500

```
5499 Вызывает GenericPlatform::DebugBreak()
```

<a id="sym-1197950"></a>

## MemPro::Platform::Alloc

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5503 · function

```
void * MemPro::Platform::Alloc(int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::Alloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5503–5506

```
5505 Возвращает GenericPlatform::Alloc(size)
```

<a id="sym-1197951"></a>

## MemPro::Platform::Free

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5509 · function

```
void MemPro::Platform::Free(void * p,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::Free с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 5509–5512

```
5511 Вызывает GenericPlatform::Free(p, size)
```

<a id="sym-1197952"></a>

## MemPro::Platform::GetHiResTimer

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5515 · function

```
int64 MemPro::Platform::GetHiResTimer()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

AST · строки 5515–5520

```
5517 Объявляет — timeval curr;
5518 Вызывает gettimeofday(&curr, NULL)
5519 Возвращает ((int64)curr.tv_sec) * 1000000 + curr.tv_usec
```

<a id="sym-1197953"></a>

## MemPro::Platform::GetHiResTimerFrequency

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5524 · function

```
int64 MemPro::Platform::GetHiResTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

AST · строки 5524–5539

```
5526 Объявляет — static bool calculated_frequency = false;
5527 Объявляет — static int64 frequency = 1;
5528 Если (!calculated_frequency)
5530   Записывает в calculated_frequency значение true
5531   Вызывает Platform::Sleep(100)
5532   Объявляет — int64 start = GetHiResTimer();
5533   Вызывает Platform::Sleep(1000)
5534   Объявляет — int64 end = GetHiResTimer();
5535   Записывает в frequency значение end - start
5538 Возвращает frequency
```

<a id="sym-1197954"></a>

## MemPro::Platform::SetThreadName

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5542 · function

```
void MemPro::Platform::SetThreadName(unsigned int thread_id,const char * p_name)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::SetThreadName с аргументами thread_id, p_name. Сам вызов записан как отдельная инструкция.

AST · строки 5542–5545

```
5544 Вызывает GenericPlatform::SetThreadName(thread_id, p_name)
```

<a id="sym-1197955"></a>

## MemPro::Platform::Sleep

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5548 · function

```
void MemPro::Platform::Sleep(int ms)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::Sleep с аргументами ms. Сам вызов записан как отдельная инструкция.

AST · строки 5548–5551

```
5550 Вызывает GenericPlatform::Sleep(ms)
```

<a id="sym-1197956"></a>

## MemPro::Platform::GetStackTrace

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5554 · function

```
void MemPro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

AST · строки 5554–5558

```
5556 Записывает в stack_size значение backtrace(stack, g_StackTraceSize)
5557 Записывает в hash значение GetHashAndStackSize(stack, stack_size)
```

<a id="sym-1197957"></a>

## MemPro::Platform::SendPageState

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5561 · function

```
void MemPro::Platform::SendPageState(bool send_memory,SendPageStateFunction send_page_state_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::SendPageState с аргументами  send_memory, send_page_state_function, p_context. Сам вызов записан как отдельная инструкция.

AST · строки 5561–5570

```
5566 Вызывает GenericPlatform::SendPageState( send_memory, send_page_state_function, p_context)
```

<a id="sym-1197958"></a>

## MemPro::Platform::GetVirtualMemStats

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5573 · function

```
void MemPro::Platform::GetVirtualMemStats(size_t & reserved,size_t & committed)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::GetVirtualMemStats с аргументами reserved, committed. Сам вызов записан как отдельная инструкция.

AST · строки 5573–5576

```
5575 Вызывает GenericPlatform::GetVirtualMemStats(reserved, committed)
```

<a id="sym-1197959"></a>

## MemPro::Platform::GetExtraModuleInfo

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5579 · function

```
bool MemPro::Platform::GetExtraModuleInfo(int64 ModuleBase,int & age,void * p_guid,int guid_size,char * p_pdb_filename,int pdb_filename_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::GetExtraModuleInfo с аргументами  ModuleBase, age, p_guid, guid_size, p_pdb_filename, pdb_filename_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5579–5594

```
5587 Возвращает GenericPlatform::GetExtraModuleInfo( ModuleBase, age, p_guid, guid_size, p_pdb_filename, pdb_filename_size)
```

<a id="sym-1197960"></a>

## MemPro::Platform::MemProEnumerateLoadedModules

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5597 · function

```
void MemPro::Platform::MemProEnumerateLoadedModules(EnumerateLoadedModulesCallbackFunction p_callback_function,void * p_context)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::MemProEnumerateLoadedModules с аргументами p_callback_function, p_context. Сам вызов записан как отдельная инструкция.

AST · строки 5597–5602

```
5601 Вызывает GenericPlatform::MemProEnumerateLoadedModules(p_callback_function, p_context)
```

<a id="sym-1197961"></a>

## MemPro::Platform::DebugWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5605 · function

```
void MemPro::Platform::DebugWrite(const char * p_message)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_message. Сам вызов записан как отдельная инструкция.

AST · строки 5605–5608

```
5607 Вызывает GenericPlatform::DebugWrite(p_message)
```

<a id="sym-1197962"></a>

## MemPro::Platform::MemProMemoryBarrier

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5611 · function

```
void MemPro::Platform::MemProMemoryBarrier()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление __sync_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5611–5614

```
5613 Вызывает __sync_synchronize()
```

<a id="sym-1197963"></a>

## MemPro::Platform::GetPlatform

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5617 · function

```
EPlatform MemPro::Platform::GetPlatform()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

AST · строки 5617–5620

```
5619 Возвращает Platform_Unix
```

<a id="sym-1197964"></a>

## MemPro::Platform::GetStackTraceSize

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5623 · function

```
int MemPro::Platform::GetStackTraceSize()
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

AST · строки 5623–5626

```
5625 Возвращает g_StackTraceSize
```

<a id="sym-1197965"></a>

## MemPro::Platform::MemCpy

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5629 · function

```
void MemPro::Platform::MemCpy(void * p_dest,int dest_size,const void * p_source,int source_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::MemCpy с аргументами p_dest, dest_size, p_source, source_size. Сам вызов записан как отдельная инструкция.

AST · строки 5629–5632

```
5631 Вызывает GenericPlatform::MemCpy(p_dest, dest_size, p_source, source_size)
```

<a id="sym-1197966"></a>

## MemPro::Platform::SPrintF

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5635 · function

```
void MemPro::Platform::SPrintF(char * p_dest,int dest_size,const char * p_format,const char * p_str)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::SPrintF с аргументами p_dest, dest_size, p_format, p_str. Сам вызов записан как отдельная инструкция.

AST · строки 5635–5638

```
5637 Вызывает GenericPlatform::SPrintF(p_dest, dest_size, p_format, p_str)
```

<a id="sym-1197967"></a>

## MemPro::Platform::MemProCreateFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5641 · function

```
void MemPro::Platform::MemProCreateFile(void * p_os_file_mem,int os_file_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::MemProCreateFile с аргументами p_os_file_mem, os_file_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 5641–5644

```
5643 Вызывает GenericPlatform::MemProCreateFile(p_os_file_mem, os_file_mem_size)
```

<a id="sym-1197968"></a>

## MemPro::Platform::DestroyFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5647 · function

```
void MemPro::Platform::DestroyFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::DestroyFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5647–5650

```
5649 Вызывает GenericPlatform::DestroyFile(p_os_file_mem)
```

<a id="sym-1197969"></a>

## MemPro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5653 · function

```
bool MemPro::Platform::OpenFileForWrite(void * p_os_file_mem,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::OpenFileForWrite с аргументами p_os_file_mem, p_filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5653–5656

```
5655 Возвращает GenericPlatform::OpenFileForWrite(p_os_file_mem, p_filename)
```

<a id="sym-1197970"></a>

## MemPro::Platform::CloseFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5659 · function

```
void MemPro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::CloseFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5659–5662

```
5661 Вызывает GenericPlatform::CloseFile(p_os_file_mem)
```

<a id="sym-1197971"></a>

## MemPro::Platform::FlushFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5665 · function

```
void MemPro::Platform::FlushFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Передаёт управление GenericPlatform::FlushFile с аргументами p_os_file_mem. Сам вызов записан как отдельная инструкция.

AST · строки 5665–5668

```
5667 Вызывает GenericPlatform::FlushFile(p_os_file_mem)
```

<a id="sym-1197972"></a>

## MemPro::Platform::WriteFile

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5671 · function

```
bool MemPro::Platform::WriteFile(void * p_os_file_mem,const void * p_data,int size)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
```

Возвращает результат GenericPlatform::WriteFile с аргументами p_os_file_mem, p_data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5671–5674

```
5673 Возвращает GenericPlatform::WriteFile(p_os_file_mem, p_data, size)
```

<a id="sym-1197973"></a>

## MemPro::Platform::GetDumpFilename

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5678 · function

```
void MemPro::Platform::GetDumpFilename(char * p_filename,int max_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if MEMPRO_ENABLED
#if defined(MEMPRO_PLATFORM_WIN) → #elif defined(MEMPRO_PLATFORM_XBOXONE) → #elif defined(MEMPRO_PLATFORM_XBOX360) → #elif defined(MEMPRO_PLATFORM_PS4) → #elif defined(MEMPRO_PLATFORM_PS5) → #elif defined(MEMPRO_PLATFORM_UNIX) → #elif defined(MEMPRO_PLATFORM_APPLE)
#ifdef MEMPRO_WRITE_DUMP
```

Передаёт управление GenericPlatform::GetDumpFilename с аргументами p_filename, max_length. Сам вызов записан как отдельная инструкция.

AST · строки 5678–5681

```
5680 Вызывает GenericPlatform::GetDumpFilename(p_filename, max_length)
```

<a id="sym-1197974"></a>

## MemPro::Socket::Disconnect

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5701 · function

```
void MemPro::Socket::Disconnect()
```

Передаёт управление Platform::Disconnect с аргументами m_OSSocketMem. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 5701–5704

```
5703 Вызывает Platform::Disconnect(m_OSSocketMem)
```

<a id="sym-1197975"></a>

## MemPro::Socket::StartListening

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5707 · function

```
bool MemPro::Socket::StartListening()
```

Возвращает результат Platform::StartListening с аргументами m_OSSocketMem. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5707–5710

```
5709 Возвращает Platform::StartListening(m_OSSocketMem)
```

<a id="sym-1197976"></a>

## MemPro::Socket::Bind

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5713 · function

```
bool MemPro::Socket::Bind(const char * p_port)
```

Возвращает результат Platform::BindSocket с аргументами m_OSSocketMem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5713–5716

```
5715 Возвращает Platform::BindSocket(m_OSSocketMem, p_port)
```

<a id="sym-1197977"></a>

## MemPro::Socket::Accept

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5719 · function

```
bool MemPro::Socket::Accept(Socket & client_socket)
```

Возвращает результат Platform::AcceptSocket с аргументами m_OSSocketMem, client_socket.m_OSSocketMem. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5719–5722

```
5721 Возвращает Platform::AcceptSocket(m_OSSocketMem, client_socket.m_OSSocketMem)
```

<a id="sym-1197978"></a>

## MemPro::Socket::Send

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5725 · function

```
bool MemPro::Socket::Send(void * p_buffer,int size)
```

Возвращает результат Platform::SocketSend с аргументами m_OSSocketMem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5725–5728

```
5727 Возвращает Platform::SocketSend(m_OSSocketMem, p_buffer, size)
```

<a id="sym-1197979"></a>

## MemPro::Socket::Receive

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5731 · function

```
int MemPro::Socket::Receive(void * p_buffer,int size)
```

Возвращает результат Platform::SocketReceive с аргументами m_OSSocketMem, p_buffer, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5731–5734

```
5733 Возвращает Platform::SocketReceive(m_OSSocketMem, p_buffer, size)
```

<a id="sym-1197980"></a>

## MemPro::Thread::Thread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5747 · function

```
MemPro::Thread::Thread()
```

Границы Ctags · строки 5747–5750

```
5749 Вызывает Platform::CreateThread(m_OSThread, sizeof(m_OSThread))
```

<a id="sym-1197981"></a>

## MemPro::Thread::~Thread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5753 · function

```
MemPro::Thread::~Thread()
```

Передаёт управление Platform::DestroyThread с аргументами m_OSThread. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 5753–5756

```
5755 Вызывает Platform::DestroyThread(m_OSThread)
```

<a id="sym-1197982"></a>

## MemPro::Thread::CreateThread

Source/Runtime/Core/Private/MemPro/MemPro.cpp, строка 5759 · function

```
int MemPro::Thread::CreateThread(ThreadMain p_thread_main,void * p_param)
```

Возвращает результат Platform::StartThread с аргументами m_OSThread, p_thread_main, p_param. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5759–5762

```
5761 Возвращает Platform::StartThread(m_OSThread, p_thread_main, p_param)
```

<a id="sym-1197983"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMemPro,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1197984"></a>

## FMemProProfiler::TrackTag

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 42 · function

```
void FMemProProfiler::TrackTag(ELLMTag Tag)
```

AST · строки 42–45

```
44 Записывает в MemProLLMTagsEnabled[(int32)Tag] значение true
```

<a id="sym-1197985"></a>

## ResetLLMTagArray

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 47 · function

```
void ResetLLMTagArray(bool bValue)
```

AST · строки 47–53

```
49 Цикл — for (int i = 0; i < MemProLLMTagsEnabled.Num(); i++)
51   Записывает в MemProLLMTagsEnabled[i] значение bValue
```

<a id="sym-1197986"></a>

## FMemProProfiler::TrackTagsByName

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 61 · function

```
void FMemProProfiler::TrackTagsByName(const TCHAR * TagNamesStr)
```

AST · строки 61–116

```
64 Если (TagNamesStr == nullptr || FCString::Strlen(TagNamesStr) == 0 )
66   Вызывает UE_LOGF( LogMemPro, Display, "please specify an LLM tag or * to track all" )
67   Завершает вызов без значения
71 Если ( FCString::Stricmp(TagNamesStr, TEXT("none")) == 0 )
74   Вызывает ResetLLMTagArray(false)
76 Иначе
76   Если ( FCString::Strcmp(TagNamesStr, TEXT("*") ) == 0 )
79     Вызывает ResetLLMTagArray(true)
80     Вызывает UE_LOGF( LogMemPro, Display, "tracking all LLM tags" )
82   Иначе
84     Объявляет — FString TagNamesString = TagNamesStr;
86     Объявляет — int32 Len = TagNamesString.Len();
87     Если (Len>1 && TagNamesString[Len-1] == '\"')
89       Записывает в TagNamesString значение TagNamesString.Mid(0,Len-1)
91     Если (TagNamesString[0] == '\"')
93       Записывает в TagNamesString значение TagNamesString.Mid(1)
95     Вызывает ResetLLMTagArray(false)
96     Объявляет — TArray<FString> TagNames;
97     Объявляет — const TCHAR* Delimiters[] = { TEXT(","), TEXT(" ") };
98     Если (TagNamesString.ParseIntoArray(TagNames, Delimiters, UE_ARRAY_COUNT(Delimiters), true) > 0)
100       Перебор — for (const FString& TagName : TagNames)
103         Объявляет — uint64 TagIndex = (uint64)ELLMTag::Paused;
104         Если (FLowLevelMemTracker::Get().FindTagByName(*TagName, TagIndex) && TagIndex < LLM_TAG_COUNT)
106           Вызывает TrackTag((ELLMTag)TagIndex)
107           Вызывает UE_LOGF(LogMemPro, Display, "tracking LLM tag \'%ls\'", *TagName)
109         Иначе
111           Вызывает UE_LOGF(LogMemPro, Display, "Unknown LLM tag \'%ls\'", *TagName)
```

<a id="sym-1197987"></a>

## __anon6d3e385d0102

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 128 · function

```
__anon6d3e385d0102(const TArray<FString>& Args )
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Вызывает FMemProProfiler::TrackTagsByName( (Args.Num() == 0) ? nullptr : *Args[0] )
```

<a id="sym-1197988"></a>

## FMemProProfiler::IsUsingPort

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 138 · function

```
bool FMemProProfiler::IsUsingPort(uint32 Port)
```

AST · строки 138–145

```
140 Ветка препроцессора — #if defined(MEMPRO_WRITE_DUMP)
141   Возвращает false
142   Ветка препроцессора — #else
143     Возвращает Port == FCStringAnsi::Atoi(MEMPRO_PORT)
```

<a id="sym-1197989"></a>

## FMemProProfiler::Init

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 151 · function

```
void FMemProProfiler::Init(const TCHAR * CmdLine)
```

AST · строки 151–174

```
153 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
154   Объявляет — FString LLMTagsStr;
155   Если (FParse::Value(CmdLine, TEXT("MemProTags="), LLMTagsStr))
157     Вызывает FMemProProfiler::TrackTagsByName(*LLMTagsStr)
160 Если (FParse::Param(CmdLine, TEXT("MemPro")))
162   Вызывает UE_LOGF(LogMemPro, Display, "MemPro enabled")
163   Записывает в GMemProEnabled значение 1
167 Вызывает FCoreDelegates::OnPreExit.AddLambda( []() { GMemProEnabled = 0; MemPro::Disconnect(); //MemPro::Shutdown(); ...disabled for now as I was getting hangs on shutdown. })
```

<a id="sym-1197990"></a>

## FMemProProfiler::Init::__anon6d3e385d0202

Source/Runtime/Core/Private/MemPro/MemProProfiler.cpp, строка 168 · function

```
FMemProProfiler::Init::__anon6d3e385d0202()
```

Лямбда AST · строки 168–172

```
167 Захват лямбды — []
169 Записывает в GMemProEnabled значение 0
170 Вызывает MemPro::Disconnect()
```

<a id="sym-1197991"></a>

## FCompositeBuffer::~FCompositeBuffer

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 16 · prototype

```
FCompositeBuffer::~FCompositeBuffer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1197992"></a>

## FCompositeBuffer::Reset

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 18 · function

```
void FCompositeBuffer::Reset()
```

Передаёт управление Segments.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Segments.Empty()
```

<a id="sym-1197993"></a>

## FCompositeBuffer::GetSize

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 23 · function

```
uint64 FCompositeBuffer::GetSize() const
```

AST · строки 23–26

```
25 Возвращает Algo::TransformAccumulate(Segments, &FSharedBuffer::GetSize, uint64(0))
```

<a id="sym-1197994"></a>

## FCompositeBuffer::IsOwned

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 28 · function

```
bool FCompositeBuffer::IsOwned() const
```

Возвращает результат Algo::AllOf с аргументами Segments, &FSharedBuffer::IsOwned. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Algo::AllOf(Segments, &FSharedBuffer::IsOwned)
```

<a id="sym-1197995"></a>

## FCompositeBuffer::MakeOwned

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 33 · function

```
FCompositeBuffer FCompositeBuffer::MakeOwned() const
```

AST · строки 33–36

```
35 Возвращает FCompositeBuffer(*this).MakeOwned()
```

<a id="sym-1197996"></a>

## FCompositeBuffer::MakeOwned

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 38 · function

```
FCompositeBuffer FCompositeBuffer::MakeOwned()
```

AST · строки 38–45

```
40 Перебор — for (FSharedBuffer& Segment : Segments)
42   Записывает в Segment значение MoveTemp(Segment).MakeOwned()
44 Возвращает MoveTemp(*this)
```

<a id="sym-1197997"></a>

## FCompositeBuffer::ToShared

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 47 · function

```
FSharedBuffer FCompositeBuffer::ToShared() const
```

AST · строки 47–64

```
49 Выбор ветви — switch (Segments.Num())
51   Ветка 0
52     Возвращает FSharedBuffer()
53   Ветка 1
54     Возвращает Segments[0]
55   Ветка default
56     Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(GetSize());
57     Объявляет — FMutableMemoryView BufferView = Buffer.GetView();
58     Перебор — for (const FSharedBuffer& SegmentBuffer : Segments)
60       Записывает в BufferView значение BufferView.CopyFrom(SegmentBuffer.GetView())
62     Возвращает Buffer.MoveToShared()
```

<a id="sym-1197998"></a>

## FCompositeBuffer::ToShared

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 66 · function

```
FSharedBuffer FCompositeBuffer::ToShared()
```

AST · строки 66–69

```
68 Возвращает Segments.Num() == 1 ? MoveTemp(Segments[0]) : AsConst(*this).ToShared()
```

<a id="sym-1197999"></a>

## FCompositeBuffer::Mid

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 71 · function

```
FCompositeBuffer FCompositeBuffer::Mid(uint64 Offset,uint64 Size) const
```

AST · строки 71–82

```
73 Объявляет — const uint64 BufferSize = GetSize();
74 Записывает в Offset значение FMath::Min(Offset, BufferSize)
75 Записывает в Size значение FMath::Min(Size, BufferSize - Offset)
76 Объявляет — FCompositeBuffer Buffer;
77 Вызывает IterateRange(Offset, Size, [&Buffer](FMemoryView View, const FSharedBuffer& ViewOuter) { Buffer.Segments.Add(FSharedBuffer::MakeView(View, ViewOuter)); })
81 Возвращает Buffer
```

<a id="sym-1198000"></a>

## FCompositeBuffer::Mid::__anone6dfd8600102

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 78 · function

```
FCompositeBuffer::Mid::__anone6dfd8600102(FMemoryView View, const FSharedBuffer& ViewOuter)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&Buffer]
79 Вызывает Buffer.Segments.Add(FSharedBuffer::MakeView(View, ViewOuter))
```

