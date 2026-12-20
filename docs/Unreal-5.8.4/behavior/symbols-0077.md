# Записи 76001–77000

[По модулям](README.md) · [Предыдущий том](symbols-0076.md) · [Следующий том](symbols-0078.md)

<a id="sym-76001"></a>

## FLiveLinkDeviceStyle::Initialize

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.cpp, строка 13 · function

```
void FLiveLinkDeviceStyle::Initialize()
```

AST · строки 13–42

```
15 Если (!ensureMsgf(!StyleSet, TEXT("FLiveLinkDeviceStyle already initialized")))
17   Завершает вызов без значения
20 Объявляет — static const FVector2D Icon16x16(16.0f, 16.0f);
21 Объявляет — static const FVector2D Icon20x20(20.0f, 20.0f);
23 Объявляет — const FString PluginContentRoot = IPluginManager::Get().FindPlugin("LiveLinkDevice")->GetBaseDir() / TEXT("Resources");
26 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
28 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
29 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
31 Вызывает StyleSet->Set("Record", new FSlateVectorImageBrush(PluginContentRoot / "PlayControlsRecord.svg", Icon16x16))
32 Вызывает StyleSet->Set("Record.Monochrome", new FSlateVectorImageBrush(PluginContentRoot / "PlayControlsRecord_Monochrome.svg", Icon16x16))
34 Вызывает StyleSet->Set("LiveLinkHub.Devices.Icon", new FSlateVectorImageBrush(PluginContentRoot / "Devices.svg", Icon16x16))
36 Вызывает StyleSet->Set("LiveLinkHub.Devices.Status.Good", new FSlateVectorImageBrush(StyleSet->RootToCoreContentDir("Starship/Common/check-circle-solid.svg"), Icon16x16, FStyleColors::Success))
37 Вызывает StyleSet->Set("LiveLinkHub.Devices.Status.Info", new FSlateVectorImageBrush(StyleSet->RootToCoreContentDir("Starship/Common/info-circle-solid.svg"), Icon16x16))
38 Вызывает StyleSet->Set("LiveLinkHub.Devices.Status.Warning", new FSlateVectorImageBrush(StyleSet->RootToContentDir("Starship/Common/AlertTriangleSolid.svg"), Icon16x16, FStyleColors::Warning))
39 Вызывает StyleSet->Set("LiveLinkHub.Devices.Status.Error", new FSlateVectorImageBrush(StyleSet->RootToContentDir("Starship/Common/AlertTriangleSolid.svg"), Icon16x16, FStyleColors::Error))
41 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet)
```

<a id="sym-76002"></a>

## FLiveLinkDeviceStyle::Shutdown

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.cpp, строка 45 · function

```
void FLiveLinkDeviceStyle::Shutdown()
```

AST · строки 45–49

```
47 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet)
48 Вызывает StyleSet.Reset()
```

<a id="sym-76003"></a>

## FLiveLinkDeviceStyle::Get

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.cpp, строка 52 · function

```
TSharedPtr<ISlateStyle> FLiveLinkDeviceStyle::Get()
```

AST · строки 52–55

```
54 Возвращает StyleSet
```

<a id="sym-76004"></a>

## FLiveLinkDeviceStyle::Initialize

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.h, строка 14 · prototype

```
void FLiveLinkDeviceStyle::Initialize()
```

[Разбор связанной реализации](symbols-0077.md#sym-76001)

<a id="sym-76005"></a>

## FLiveLinkDeviceStyle::Shutdown

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.h, строка 15 · prototype

```
void FLiveLinkDeviceStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0077.md#sym-76002)

<a id="sym-76006"></a>

## FLiveLinkDeviceStyle::Get

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.h, строка 17 · prototype

```
TSharedPtr<ISlateStyle> FLiveLinkDeviceStyle::Get()
```

[Разбор связанной реализации](symbols-0077.md#sym-76003)

<a id="sym-76007"></a>

## FLiveLinkDeviceStyle::GetStyleSetName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceStyle.h, строка 19 · function

```
FName FLiveLinkDeviceStyle::GetStyleSetName()
```

AST · строки 19–23

```
21 Объявляет — static const FName StyleSetName("LiveLinkDeviceStyle");
22 Возвращает StyleSetName
```

<a id="sym-76008"></a>

## ULiveLinkDeviceSubsystem::Initialize

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 11 · function

```
void ULiveLinkDeviceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 11–47

```
13 Вызывает Super::Initialize(Collection)
15 Вызывает RegisterExtraDataHandler()
19 Объявляет — TArray<UClass*> Capabilities;
20 Вызывает GetDerivedClasses(ULiveLinkDeviceCapability::StaticClass(), Capabilities)
22 Перебор — for (UClass* Capability : Capabilities)
24   Вызывает UE_LOGFMT(LogLiveLinkDevice, Verbose, "Discovered device capability {Name}", Capability->GetFName())
25   Вызывает RegisterCapabilityClass(Capability)
31 Объявляет — TArray<UClass*> DeviceClasses;
32 Вызывает GetDerivedClasses(ULiveLinkDevice::StaticClass(), DeviceClasses)
34 Перебор — for (UClass* DeviceClass : DeviceClasses)
36   Вызывает UE_LOGFMT(LogLiveLinkDevice, Verbose, "Discovered device class {Name}", DeviceClass->GetFName())
37   Вызывает RegisterDeviceClass(DeviceClass)
42 Перебор — for (TSubclassOf<ULiveLinkDeviceCapability>& Capability : KnownCapabilities)
44   Объявляет — ULiveLinkDeviceCapability* CapabilityCDO = Capability.GetDefaultObject();
45   Вызывает CapabilityCDO->OnDeviceSubsystemInitialized()
```

<a id="sym-76009"></a>

## ULiveLinkDeviceSubsystem::Deinitialize

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 50 · function

```
void ULiveLinkDeviceSubsystem::Deinitialize()
```

AST · строки 50–70

```
52 Вызывает UnregisterExtraDataHandler()
55 Перебор — for (TSubclassOf<ULiveLinkDeviceCapability>& Capability : KnownCapabilities)
57   Объявляет — ULiveLinkDeviceCapability* CapabilityCDO = Capability.GetDefaultObject();
58   Вызывает CapabilityCDO->OnDeviceSubsystemDeinitializing()
62 Объявляет — TArray<FGuid> DeviceIds;
63 Вызывает Devices.GetKeys(DeviceIds)
64 Перебор — for (const FGuid& DeviceId : DeviceIds)
66   Вызывает RemoveDevice(DeviceId)
69 Вызывает Super::Deinitialize()
```

<a id="sym-76010"></a>

## ULiveLinkDeviceSubsystem::GetExtraDataClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 73 · function

```
TSubclassOf<ULiveLinkHubSessionExtraData> ULiveLinkDeviceSubsystem::GetExtraDataClass() const
```

Возвращает результат ULiveLinkHubSessionExtraData_Device::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ULiveLinkHubSessionExtraData_Device::StaticClass()
```

<a id="sym-76011"></a>

## ULiveLinkDeviceSubsystem::OnExtraDataSessionSaving

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 79 · function

```
void ULiveLinkDeviceSubsystem::OnExtraDataSessionSaving(ULiveLinkHubSessionExtraData * InExtraData)
```

AST · строки 79–94

```
81 Объявляет — ULiveLinkHubSessionExtraData_Device* DeviceData = CastChecked<ULiveLinkHubSessionExtraData_Device>(InExtraData);
83 Вызывает DeviceData->Devices.Empty()
85 Перебор — for (const TPair<FGuid, TObjectPtr<ULiveLinkDevice>>& DevicePair : Devices)
87   Вызывает DeviceData->Devices.Emplace(FLiveLinkDevicePreset{ .DeviceGuid = DevicePair.Key, .DeviceClass = DevicePair.Value->GetClass(), .DeviceSettings = DevicePair.Value->GetDeviceSettings(), .DeviceCapabilityData = DevicePair.Value->OnSaveDeviceCapabilityData() })
```

<a id="sym-76012"></a>

## ULiveLinkDeviceSubsystem::OnExtraDataSessionLoaded

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 97 · function

```
void ULiveLinkDeviceSubsystem::OnExtraDataSessionLoaded(const ULiveLinkHubSessionExtraData * InExtraData)
```

AST · строки 97–151

```
101 Объявляет — TArray<FGuid> AllDeviceGuids;
102 Вызывает AllDeviceGuids.Reserve(Devices.Num())
103 Вызывает Devices.GetKeys(AllDeviceGuids)
105 Перебор — for (const FGuid& DeviceGuid : AllDeviceGuids)
107   Вызывает RemoveDevice(DeviceGuid)
111 Если (InExtraData == nullptr)
114   Завершает вызов без значения
117 Объявляет — const ULiveLinkHubSessionExtraData_Device* DeviceData = CastChecked<ULiveLinkHubSessionExtraData_Device>(InExtraData);
119 Перебор — for (const FLiveLinkDevicePreset& DevicePreset : DeviceData->Devices)
121   Вызывает UE_LOGFMT(LogLiveLinkDevice, Log, "Restoring saved Live Link device with ID {Guid}", DevicePreset.DeviceGuid)
123   Если (!DevicePreset.DeviceClass)
125     Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "Device class missing")
126     Переходит к следующей итерации — continue;
129   Если (!DevicePreset.DeviceSettings)
131     Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "Device settings missing")
132     Переходит к следующей итерации — continue;
135   Объявляет — FCreateResult CreateResult = InternalCreateDeviceOfClass( DevicePreset.DeviceClass, DevicePreset.DeviceSettings, DevicePreset.DeviceGuid );
141   Если (CreateResult.HasValue())
143     Объявляет — FLiveLinkDeviceCreateResult Result = CreateResult.StealValue();
144     Вызывает Result.Device->OnLoadDeviceCapabilityData(DevicePreset.DeviceCapabilityData)
146   Иначе
148     Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "Failed to restore device")
```

<a id="sym-76013"></a>

## ULiveLinkDeviceSubsystem::CreateDeviceOfClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 154 · function

```
ULiveLinkDeviceSubsystem::FCreateResult ULiveLinkDeviceSubsystem::CreateDeviceOfClass(TSubclassOf<ULiveLinkDevice> InDeviceClass,ULiveLinkDeviceSettings * InDeviceSettingsTemplate)
```

Возвращает результат InternalCreateDeviceOfClass с аргументами InDeviceClass, InDeviceSettingsTemplate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–160

```
159 Возвращает InternalCreateDeviceOfClass(InDeviceClass, InDeviceSettingsTemplate)
```

<a id="sym-76014"></a>

## ULiveLinkDeviceSubsystem::InternalCreateDeviceOfClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 163 · function

```
ULiveLinkDeviceSubsystem::FCreateResult ULiveLinkDeviceSubsystem::InternalCreateDeviceOfClass(TSubclassOf<ULiveLinkDevice> InDeviceClass,ULiveLinkDeviceSettings * InDeviceSettingsTemplate,TOptional<FGuid> InDeviceGuid)
```

AST · строки 163–223

```
169 Вызывает UE_LOGFMT(LogLiveLinkDevice, Log, "Creating new Live Link device of class {DeviceClass}", InDeviceClass->GetName())
171 Если (!InDeviceGuid)
173   Записывает в InDeviceGuid значение FGuid::NewGuid()
175 Иначе
175   Если (InDeviceGuid == FGuid())
177     Записывает в InDeviceGuid значение FGuid::NewGuid()
178     Вызывает UE_LOGFMT(LogLiveLinkDevice, Warning, "Tried to create device with unset GUID; assigning new GUID {DeviceGuid}", InDeviceGuid)
181 Объявляет — const FGuid& DeviceGuid = InDeviceGuid.GetValue();
183 Объявляет — ULiveLinkDevice* NewDevice = NewObject<ULiveLinkDevice>(this, InDeviceClass);
184 Если (!ensure(NewDevice))
186   Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "Failed to create ULiveLinkDevice")
187   Возвращает MakeError()
190 Объявляет — TSubclassOf<ULiveLinkDeviceSettings> SettingsClass = NewDevice->GetSettingsClass();
191 Объявляет — ULiveLinkDeviceSettings* NewSettings = nullptr;
192 Если (InDeviceSettingsTemplate)
194   Объявляет — TSubclassOf<ULiveLinkDeviceSettings> TemplateClass = InDeviceSettingsTemplate->GetClass();
195   Если (TemplateClass != SettingsClass)
197     Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "Settings template is of wrong class (got {TemplateClass}, expected {DeviceClass})", TemplateClass->GetName(), SettingsClass->GetName())
202     Возвращает MakeError()
205   Записывает в NewSettings значение DuplicateObject(InDeviceSettingsTemplate, NewDevice)
207 Иначе
209   Записывает в NewSettings значение NewObject<ULiveLinkDeviceSettings>(NewDevice, SettingsClass)
212 Если (!ensure(NewSettings))
214   Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "Failed to create ULiveLinkDeviceSettings")
215   Возвращает MakeError()
218 Записывает в NewSettings->DisplayName значение GenerateUniqueDisplayName(NewSettings->DisplayName)
220 Вызывает InternalAddDevice(DeviceGuid, NewDevice, NewSettings)
222 Возвращает MakeValue(DeviceGuid, NewDevice)
```

<a id="sym-76015"></a>

## ULiveLinkDeviceSubsystem::InternalAddDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 226 · function

```
void ULiveLinkDeviceSubsystem::InternalAddDevice(FGuid InGuid,ULiveLinkDevice * InDevice,ULiveLinkDeviceSettings * InSettings)
```

AST · строки 226–245

```
232 Вызывает check(InDevice)
233 Вызывает check(!Devices.Find(InGuid))
235 Вызывает UE_LOGFMT(LogLiveLinkDevice, Log, "ULiveLinkDeviceSubsystem: Adding device {DeviceName} with ID {InGuid}.", InDevice->GetFName(), InGuid)
239 Вызывает Devices.Add(InGuid, InDevice)
240 Вызывает DevicesByClass.Add(InDevice->GetClass(), InDevice)
242 Вызывает InDevice->InternalDeviceAdded(InGuid, InSettings)
244 Вызывает OnDeviceAddedDelegate.Broadcast(InGuid, InDevice)
```

<a id="sym-76016"></a>

## ULiveLinkDeviceSubsystem::InternalRemoveDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 247 · function

```
void ULiveLinkDeviceSubsystem::InternalRemoveDevice(FGuid InDeviceId,ULiveLinkDevice * InDevice)
```

AST · строки 247–263

```
249 Вызывает check(InDevice)
250 Вызывает check(Devices.Find(InDeviceId))
251 Вызывает check(*Devices.Find(InDeviceId) == InDevice)
253 Вызывает UE_LOGFMT(LogLiveLinkDevice, Log, "ULiveLinkDeviceSubsystem: Removing device {DeviceName} with ID {DeviceGuid}.", InDevice->GetFName(), InDeviceId)
257 Вызывает Devices.Remove(InDeviceId)
258 Вызывает DevicesByClass.Remove(InDevice->GetClass(), InDevice)
260 Вызывает InDevice->OnDeviceRemoved()
262 Вызывает OnDeviceRemovedDelegate.Broadcast(InDeviceId, InDevice)
```

<a id="sym-76017"></a>

## ULiveLinkDeviceSubsystem::RemoveDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 266 · function

```
void ULiveLinkDeviceSubsystem::RemoveDevice(FGuid InDeviceId)
```

AST · строки 266–279

```
268 Если (TObjectPtr<ULiveLinkDevice>* MaybeDevice = Devices.Find(InDeviceId); ensure(MaybeDevice))
270   Объявляет — TObjectPtr<ULiveLinkDevice> Device = *MaybeDevice;
271   Вызывает InternalRemoveDevice(InDeviceId, Device)
273 Иначе
275   Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "ULiveLinkDeviceSubsystem: Failed to remove device with ID {DeviceGuid}.", InDeviceId)
```

<a id="sym-76018"></a>

## ULiveLinkDeviceSubsystem::RemoveDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 282 · function

```
void ULiveLinkDeviceSubsystem::RemoveDevice(ULiveLinkDevice * InDevice)
```

AST · строки 282–297

```
284 Вызывает check(InDevice)
286 Если (const FGuid* MaybeId = Devices.FindKey(InDevice); ensure(MaybeId))
288   Объявляет — const FGuid DeviceId = *MaybeId;
289   Вызывает InternalRemoveDevice(DeviceId, InDevice)
291 Иначе
293   Вызывает UE_LOGFMT(LogLiveLinkDevice, Error, "ULiveLinkDeviceSubsystem: Failed to remove device {DeviceName}.", InDevice->GetFName())
```

<a id="sym-76019"></a>

## ULiveLinkDeviceSubsystem::GetDevicesByClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 300 · function

```
void ULiveLinkDeviceSubsystem::GetDevicesByClass(TSubclassOf<ULiveLinkDevice> DeviceClass,TArray<ULiveLinkDevice * > & OutDevices) const
```

Передаёт управление DevicesByClass.MultiFind с аргументами DeviceClass, OutDevices. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает DevicesByClass.MultiFind(DeviceClass, OutDevices)
```

<a id="sym-76020"></a>

## ULiveLinkDeviceSubsystem::GetDevicesByCapability

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 306 · function

```
void ULiveLinkDeviceSubsystem::GetDevicesByCapability(TSubclassOf<ULiveLinkDeviceCapability> Capability,TArray<ULiveLinkDevice * > & OutDevices) const
```

AST · строки 306–314

```
308 Объявляет — TArray<TSubclassOf<ULiveLinkDevice>> ClassesImplementingCapability;
309 Вызывает DeviceClassesByCapability.MultiFind(Capability, ClassesImplementingCapability)
310 Перебор — for (TSubclassOf<ULiveLinkDevice> Class : ClassesImplementingCapability)
312   Вызывает GetDevicesByClass(Class, OutDevices)
```

<a id="sym-76021"></a>

## ULiveLinkDeviceSubsystem::IsDisplayNameInUse

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 316 · function

```
bool ULiveLinkDeviceSubsystem::IsDisplayNameInUse(const FString & InDisplayName) const
```

AST · строки 316–327

```
318 Перебор — for (const TPair<FGuid, TObjectPtr<ULiveLinkDevice>>& DevicePair : Devices)
320   Если (DevicePair.Value->GetDisplayName().ToString() == InDisplayName)
322     Возвращает true
326 Возвращает false
```

<a id="sym-76022"></a>

## ULiveLinkDeviceSubsystem::GenerateUniqueDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 329 · function

```
FString ULiveLinkDeviceSubsystem::GenerateUniqueDisplayName(const FString & InBaseName) const
```

AST · строки 329–346

```
331 Если (!IsDisplayNameInUse(InBaseName))
333   Возвращает InBaseName
336 Объявляет — int32 Suffix = 1;
337 Объявляет — FString Candidate = FString::Printf(TEXT("%s %d"), *InBaseName, Suffix);
339 Цикл с условием — while (IsDisplayNameInUse(Candidate))
341   Операция — ++Suffix
342   Записывает в Candidate значение FString::Printf(TEXT("%s %d"), *InBaseName, Suffix)
345 Возвращает Candidate
```

<a id="sym-76023"></a>

## ULiveLinkDeviceSubsystem::RegisterCapabilityClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 348 · function

```
void ULiveLinkDeviceSubsystem::RegisterCapabilityClass(TSubclassOf<ULiveLinkDeviceCapability> InCapability)
```

AST · строки 348–380

```
350 Если (!ensure(InCapability))
352   Завершает вызов без значения
355 Если (KnownCapabilities.Find(InCapability))
357   Вызывает ensureMsgf(false, TEXT("Tried to register duplicate capability"))
358   Завершает вызов без значения
361 Вызывает KnownCapabilities.Add(InCapability)
364 Если (InCapability->GetSuperClass() != ULiveLinkDeviceCapability::StaticClass())
366   Вызывает UE_LOGFMT( LogLiveLinkDevice, Warning, "Device capability {Name} inherits from another capability; this is strongly discouraged.", InCapability->GetFName() )
374 Объявляет — ULiveLinkDeviceCapability* CapabilityCDO = InCapability->GetDefaultObject<ULiveLinkDeviceCapability>();
376 Перебор — for (const TPair<FName, ULiveLinkDeviceCapability::FDeviceTableColumnDesc>& ColumnDesc : CapabilityCDO->GetTableColumns())
378   Вызывает TableColumnIdToCapability.Add(ColumnDesc.Key, InCapability)
```

<a id="sym-76024"></a>

## ULiveLinkDeviceSubsystem::RegisterDeviceClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSubsystem.cpp, строка 383 · function

```
void ULiveLinkDeviceSubsystem::RegisterDeviceClass(TSubclassOf<ULiveLinkDevice> InDeviceClass)
```

AST · строки 383–417

```
385 Если (!ensure(InDeviceClass))
387   Завершает вызов без значения
390 Если (KnownDeviceClasses.Find(InDeviceClass))
392   Вызывает ensureMsgf(false, TEXT("Tried to register duplicate device class"))
393   Завершает вызов без значения
396 Вызывает KnownDeviceClasses.Add(InDeviceClass)
398 Цикл — for (UClass* TempClass = InDeviceClass; TempClass; TempClass = TempClass->GetSuperClass())
400   Цикл — for (TArray<FImplementedInterface>::TConstIterator It(TempClass->Interfaces); It; ++It)
402     Объявляет — UClass* InterfaceClass = It->Class;
403     Если (!InterfaceClass || !InterfaceClass->IsChildOf(ULiveLinkDeviceCapability::StaticClass()))
405       Переходит к следующей итерации — continue;
408     Объявляет — TSubclassOf<ULiveLinkDeviceCapability> Capability = InterfaceClass;
411     Вызывает ensure(KnownCapabilities.Find(Capability))
413     Вызывает CapabilitiesByDeviceClass.AddUnique(InDeviceClass, Capability)
414     Вызывает DeviceClassesByCapability.AddUnique(Capability, InDeviceClass)
```

<a id="sym-76025"></a>

## END_DEFINE_SPEC

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 16 · prototype

```
END_DEFINE_SPEC(FLiveLinkDeviceSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-76026"></a>

## FLiveLinkDeviceSpec::Define

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 19 · function

```
void FLiveLinkDeviceSpec::Define()
```

AST · строки 19–85

```
21 Вызывает Describe("ULiveLinkDevice_BasicTest", [this] { BeforeEach([this] { ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>(); ULiveLinkDeviceSubsystem::FCreateResult CreateResult = Subsystem->CreateDeviceOfClass(ULiveLinkDevice_BasicTest::StaticClass()); TestDevice = CastChecked<ULiveLinkDevice_BasicTest>(CreateResult.GetValue().Device); }); AfterEach([this] { ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>(); Subsystem->RemoveDevice(TestDevice); TestDevice = nullptr; }); It("can be queried for capabilities via base class pointer", [this] { ULiveLinkDevice* UnknownDevice = TestDevice; // Can still query and retrieve the implemented capabilities. TestTrueExpr(UnknownDevice->Implements<ULiveLinkDeviceCapability_BasicTest>()); TScriptInterface<ILiveLinkDeviceCapability_BasicTest> TestCapability = TScriptInterface<ILiveLinkDeviceCapability_BasicTest>(UnknownDevice); TestNotNull( TEXT("TScriptInterface<ILiveLinkDeviceCapability_BasicTest>::GetInterface()"), TestCapability.GetInterface() ); }); It("can handle capability method invocations via base class pointer", [this] { ULiveLinkDevice* UnknownDevice = TestDevice; const int32 RandomValue = FMath::Rand32(); ILiveLinkDeviceCapability_BasicTest::Execute_SetValue(UnknownDevice, RandomValue); TestEqual( TEXT("Randomly generated value set through interface"), ILiveLinkDeviceCapability_BasicTest::Execute_GetValue(UnknownDevice), RandomValue ); }); })
68 Вызывает Describe("ULiveLinkDeviceSubsystem", [this] { It("cannot create a device with a settings template of the wrong type", [this] { ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>(); // Try to create a device with the wrong settings subclass. This should fail. AddExpectedMessage(TEXT("Settings template is of wrong class"), ELogVerbosity::Error); ULiveLinkDeviceSettings_Invalid* InvalidSettings = NewObject<ULiveLinkDeviceSettings_Invalid>(); ULiveLinkDeviceSubsystem::FCreateResult InvalidSettingsCreateResult = Subsystem->CreateDeviceOfClass(ULiveLinkDevice_BasicTest::StaticClass(), InvalidSettings); TestTrueExpr(InvalidSettingsCreateResult.HasError()); }); })
```

<a id="sym-76027"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230102

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 22 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230102
```

Лямбда AST · строки 22–66

```
21 Захват лямбды — [this]
23 Вызывает BeforeEach([this] { ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>(); ULiveLinkDeviceSubsystem::FCreateResult CreateResult = Subsystem->CreateDeviceOfClass(ULiveLinkDevice_BasicTest::StaticClass()); TestDevice = CastChecked<ULiveLinkDevice_BasicTest>(CreateResult.GetValue().Device); })
31 Вызывает AfterEach([this] { ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>(); Subsystem->RemoveDevice(TestDevice); TestDevice = nullptr; })
38 Вызывает It("can be queried for capabilities via base class pointer", [this] { ULiveLinkDevice* UnknownDevice = TestDevice; // Can still query and retrieve the implemented capabilities. TestTrueExpr(UnknownDevice->Implements<ULiveLinkDeviceCapability_BasicTest>()); TScriptInterface<ILiveLinkDeviceCapability_BasicTest> TestCapability = TScriptInterface<ILiveLinkDeviceCapability_BasicTest>(UnknownDevice); TestNotNull( TEXT("TScriptInterface<ILiveLinkDeviceCapability_BasicTest>::GetInterface()"), TestCapability.GetInterface() ); })
54 Вызывает It("can handle capability method invocations via base class pointer", [this] { ULiveLinkDevice* UnknownDevice = TestDevice; const int32 RandomValue = FMath::Rand32(); ILiveLinkDeviceCapability_BasicTest::Execute_SetValue(UnknownDevice, RandomValue); TestEqual( TEXT("Randomly generated value set through interface"), ILiveLinkDeviceCapability_BasicTest::Execute_GetValue(UnknownDevice), RandomValue ); })
```

<a id="sym-76028"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230202

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 24 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230202
```

Лямбда AST · строки 24–29

```
23 Захват лямбды — [this]
25 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
26 Объявляет — ULiveLinkDeviceSubsystem::FCreateResult CreateResult = Subsystem->CreateDeviceOfClass(ULiveLinkDevice_BasicTest::StaticClass());
28 Записывает в TestDevice значение CastChecked<ULiveLinkDevice_BasicTest>(CreateResult.GetValue().Device)
```

<a id="sym-76029"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230302

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 32 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230302
```

Лямбда AST · строки 32–36

```
31 Захват лямбды — [this]
33 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
34 Вызывает Subsystem->RemoveDevice(TestDevice)
35 Записывает в TestDevice значение nullptr
```

<a id="sym-76030"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230402

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 39 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230402
```

Лямбда AST · строки 39–52

```
38 Захват лямбды — [this]
40 Объявляет — ULiveLinkDevice* UnknownDevice = TestDevice;
43 Вызывает TestTrueExpr(UnknownDevice->Implements<ULiveLinkDeviceCapability_BasicTest>())
45 Объявляет — TScriptInterface<ILiveLinkDeviceCapability_BasicTest> TestCapability = TScriptInterface<ILiveLinkDeviceCapability_BasicTest>(UnknownDevice);
48 Вызывает TestNotNull( TEXT("TScriptInterface<ILiveLinkDeviceCapability_BasicTest>::GetInterface()"), TestCapability.GetInterface() )
```

<a id="sym-76031"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230502

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 55 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230102::__anonaa621f230502
```

Лямбда AST · строки 55–65

```
54 Захват лямбды — [this]
56 Объявляет — ULiveLinkDevice* UnknownDevice = TestDevice;
58 Объявляет — const int32 RandomValue = FMath::Rand32();
59 Вызывает ILiveLinkDeviceCapability_BasicTest::Execute_SetValue(UnknownDevice, RandomValue)
60 Вызывает TestEqual( TEXT("Randomly generated value set through interface"), ILiveLinkDeviceCapability_BasicTest::Execute_GetValue(UnknownDevice), RandomValue )
```

<a id="sym-76032"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230602

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 69 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230602
```

Лямбда AST · строки 69–84

```
68 Захват лямбды — [this]
70 Вызывает It("cannot create a device with a settings template of the wrong type", [this] { ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>(); // Try to create a device with the wrong settings subclass. This should fail. AddExpectedMessage(TEXT("Settings template is of wrong class"), ELogVerbosity::Error); ULiveLinkDeviceSettings_Invalid* InvalidSettings = NewObject<ULiveLinkDeviceSettings_Invalid>(); ULiveLinkDeviceSubsystem::FCreateResult InvalidSettingsCreateResult = Subsystem->CreateDeviceOfClass(ULiveLinkDevice_BasicTest::StaticClass(), InvalidSettings); TestTrueExpr(InvalidSettingsCreateResult.HasError()); })
```

<a id="sym-76033"></a>

## FLiveLinkDeviceSpec::Define::__anonaa621f230602::__anonaa621f230702

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice.spec.cpp, строка 71 · function

```
FLiveLinkDeviceSpec::Define::__anonaa621f230602::__anonaa621f230702
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [this]
72 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
75 Вызывает AddExpectedMessage(TEXT("Settings template is of wrong class"), ELogVerbosity::Error)
77 Объявляет — ULiveLinkDeviceSettings_Invalid* InvalidSettings = NewObject<ULiveLinkDeviceSettings_Invalid>();
79 Объявляет — ULiveLinkDeviceSubsystem::FCreateResult InvalidSettingsCreateResult = Subsystem->CreateDeviceOfClass(ULiveLinkDevice_BasicTest::StaticClass(), InvalidSettings);
82 Вызывает TestTrueExpr(InvalidSettingsCreateResult.HasError())
```

<a id="sym-76034"></a>

## ILiveLinkDeviceCapability_BasicTest::GetValue

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 23 · prototype

```
int32 ILiveLinkDeviceCapability_BasicTest::GetValue() const
```

Явное объявление · строки 23–23

```
23 Событие ILiveLinkDeviceCapability_BasicTest::GetValue допускает переопределение в Blueprint. Нативная точка реализации — GetValue_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76035"></a>

## ILiveLinkDeviceCapability_BasicTest::GetValue_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 24 · prototype

```
int32 ILiveLinkDeviceCapability_BasicTest::GetValue_Implementation() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76036"></a>

## ILiveLinkDeviceCapability_BasicTest::SetValue

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 27 · prototype

```
void ILiveLinkDeviceCapability_BasicTest::SetValue(int32 InValue)
```

Явное объявление · строки 27–27

```
27 Событие ILiveLinkDeviceCapability_BasicTest::SetValue допускает переопределение в Blueprint. Нативная точка реализации — SetValue_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76037"></a>

## ILiveLinkDeviceCapability_BasicTest::SetValue_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 28 · prototype

```
void ILiveLinkDeviceCapability_BasicTest::SetValue_Implementation(int32 InValue)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76038"></a>

## ULiveLinkDeviceSettings_BasicTest::ULiveLinkDeviceSettings_BasicTest

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 39 · function

```
ULiveLinkDeviceSettings_BasicTest::ULiveLinkDeviceSettings_BasicTest()
```

AST · строки 39–42

```
41 Записывает в DisplayName значение TEXT("Test Device")
```

<a id="sym-76039"></a>

## ULiveLinkDevice_BasicTest::GetSettingsClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 53 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkDevice_BasicTest::GetSettingsClass() const
```

Возвращает результат ULiveLinkDeviceSettings_BasicTest::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает ULiveLinkDeviceSettings_BasicTest::StaticClass()
```

<a id="sym-76040"></a>

## ULiveLinkDevice_BasicTest::GetDeviceHealth

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 54 · function

```
EDeviceHealth ULiveLinkDevice_BasicTest::GetDeviceHealth() const
```

AST · строки 54–54

```
54 Возвращает EDeviceHealth::Nominal
```

<a id="sym-76041"></a>

## ULiveLinkDevice_BasicTest::GetHealthText

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 55 · function

```
FText ULiveLinkDevice_BasicTest::GetHealthText() const
```

Возвращает результат FText::FromString с аргументами "Test Health". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FText::FromString("Test Health")
```

<a id="sym-76042"></a>

## ULiveLinkDevice_BasicTest::GetValue_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 59 · function

```
int32 ULiveLinkDevice_BasicTest::GetValue_Implementation() const
```

AST · строки 59–59

```
59 Возвращает TestValue
```

<a id="sym-76043"></a>

## ULiveLinkDevice_BasicTest::SetValue_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/Tests/LiveLinkDevice_BasicTest.h, строка 60 · function

```
void ULiveLinkDevice_BasicTest::SetValue_Implementation(int32 InValue)
```

Выполняет присваивание TestValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в TestValue значение InValue
```

<a id="sym-76044"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/ILiveLinkDeviceModule.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDeviceSelectionChangedDelegate,ULiveLinkDevice *)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeviceSelectionChangedDelegate,ULiveLinkDevice *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-76045"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/ILiveLinkDeviceModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-76046"></a>

## ILiveLinkDeviceModule::Get

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/ILiveLinkDeviceModule.h, строка 30 · function

```
ILiveLinkDeviceModule & ILiveLinkDeviceModule::Get()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static const FName ModuleName = "LiveLinkDevice";
33 Возвращает FModuleManager::LoadModuleChecked<ILiveLinkDeviceModule>(ModuleName)
```

<a id="sym-76047"></a>

## ILiveLinkDeviceModule::OnSelectionChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/ILiveLinkDeviceModule.h, строка 40 · prototype

```
FOnDeviceSelectionChangedDelegate & ILiveLinkDeviceModule::OnSelectionChanged()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76048"></a>

## ILiveLinkDeviceModule::CreateDeviceMenuEntries

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/ILiveLinkDeviceModule.h, строка 43 · prototype

```
void ILiveLinkDeviceModule::CreateDeviceMenuEntries(FMenuBuilder & Builder)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76049"></a>

## ULiveLinkDevice::GetSettingsClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 49 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkDevice::GetSettingsClass() const
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-76050"></a>

## ULiveLinkDevice::GetDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 53 · prototype

```
FText ULiveLinkDevice::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75948)

Комментарий исходника

```
Human-readable display name for this device.
```

<a id="sym-76051"></a>

## ULiveLinkDevice::GetDeviceHealth

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 57 · prototype

```
EDeviceHealth ULiveLinkDevice::GetDeviceHealth() const
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-76052"></a>

## ULiveLinkDevice::GetHealthText

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 61 · prototype

```
FText ULiveLinkDevice::GetHealthText() const
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-76053"></a>

## ULiveLinkDevice::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 67 · prototype

```
TSharedRef<SWidget> ULiveLinkDevice::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs)
```

[Разбор связанной реализации](symbols-0076.md#sym-75949)

Комментарий исходника

```
Generate the Slate content, for this device's row, for the specified column.
The default implementation will delegate to the capability CDO where appropriate.
```

<a id="sym-76054"></a>

## ULiveLinkDevice::OnDeviceAdded

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 74 · function

```
void ULiveLinkDevice::OnDeviceAdded()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-76055"></a>

## ULiveLinkDevice::OnDeviceRemoved

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 77 · function

```
void ULiveLinkDevice::OnDeviceRemoved()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-76056"></a>

## ULiveLinkDevice::OnSettingChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 80 · function

```
void ULiveLinkDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-76057"></a>

## ULiveLinkDevice::OnSaveDeviceCapabilityData

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 83 · function

```
TMap<TSubclassOf<class ULiveLinkDeviceCapability>,TObjectPtr<UObject>> ULiveLinkDevice::OnSaveDeviceCapabilityData() const
```

AST · строки 83–83

```
83 Возвращает {}
```

<a id="sym-76058"></a>

## ULiveLinkDevice::OnLoadDeviceCapabilityData

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 86 · function

```
void ULiveLinkDevice::OnLoadDeviceCapabilityData(TMap<TSubclassOf<class ULiveLinkDeviceCapability>,TObjectPtr<UObject>> InCapabilityDataMap)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-76059"></a>

## ULiveLinkDevice::GetDeviceSettings

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 90 · function

```
const T * ULiveLinkDevice::GetDeviceSettings() const
```

AST · строки 90–90

```
90 Возвращает CastChecked<T>(Settings)
```

<a id="sym-76060"></a>

## ULiveLinkDevice::GetDeviceSettings

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 94 · function

```
T * ULiveLinkDevice::GetDeviceSettings()
```

AST · строки 94–94

```
94 Возвращает CastChecked<T>(Settings)
```

<a id="sym-76061"></a>

## ULiveLinkDevice::GetDeviceId

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 97 · function

```
FGuid ULiveLinkDevice::GetDeviceId() const
```

AST · строки 97–97

```
97 Возвращает DeviceGuid
```

<a id="sym-76062"></a>

## ULiveLinkDevice::InternalDeviceAdded

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 101 · prototype

```
void ULiveLinkDevice::InternalDeviceAdded(const FGuid InDeviceGuid,ULiveLinkDeviceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0076.md#sym-75951)

<a id="sym-76063"></a>

## ULiveLinkDevice::GetHealthImage

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDevice.h, строка 103 · prototype

```
const struct FSlateBrush * ULiveLinkDevice::GetHealthImage() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75950)

Комментарий исходника

```
Provides an image for the status column in the combined list view.
```

<a id="sym-76064"></a>

## ULiveLinkDeviceCapability::ULiveLinkDeviceCapability

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 44 · function

```
ULiveLinkDeviceCapability::ULiveLinkDeviceCapability()
```

AST · строки 44–47

```
46 Вызывает ensure(HasAllFlags(RF_ClassDefaultObject))
```

<a id="sym-76065"></a>

## ULiveLinkDeviceCapability::OnDeviceSubsystemInitialized

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 50 · function

```
void ULiveLinkDeviceCapability::OnDeviceSubsystemInitialized()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-76066"></a>

## ULiveLinkDeviceCapability::OnDeviceSubsystemDeinitializing

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 53 · function

```
void ULiveLinkDeviceCapability::OnDeviceSubsystemDeinitializing()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-76067"></a>

## ULiveLinkDeviceCapability::GetTableColumns

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 56 · function

```
const TMap<FName,FDeviceTableColumnDesc> & ULiveLinkDeviceCapability::GetTableColumns() const
```

Границы Ctags · строки 56–59

```
58 Возвращает TableColumns
```

<a id="sym-76068"></a>

## ULiveLinkDeviceCapability::GenerateHeaderForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 62 · function

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

Границы Ctags · строки 62–71

```
69 Вызывает ensure(false)
70 Возвращает InArgs
```

<a id="sym-76069"></a>

## ULiveLinkDeviceCapability::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 74 · function

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–81

```
80 Возвращает nullptr
```

<a id="sym-76070"></a>

## ULiveLinkDeviceCapability::RegisterTableColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 89 · function

```
FName ULiveLinkDeviceCapability::RegisterTableColumn(const FName InColumnShortName)
```

AST · строки 89–94

```
91 Объявляет — const FName ColumnId = ExpandColumnShortName(InColumnShortName);
92 Вызывает TableColumns.Emplace(ColumnId, {})
93 Возвращает ColumnId
```

<a id="sym-76071"></a>

## ULiveLinkDeviceCapability::RegisterGlobalTableColumnHandler

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 100 · function

```
void ULiveLinkDeviceCapability::RegisterGlobalTableColumnHandler(const FName InGlobalColumnName)
```

AST · строки 100–106

```
102 Объявляет — FDeviceTableColumnDesc ColumnDesc;
103 Записывает в ColumnDesc.bGlobal значение true
105 Вызывает TableColumns.Emplace(InGlobalColumnName, ColumnDesc)
```

<a id="sym-76072"></a>

## ULiveLinkDeviceCapability::ExpandColumnShortName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability.h, строка 108 · function

```
FName ULiveLinkDeviceCapability::ExpandColumnShortName(FName InShortName) const
```

AST · строки 108–115

```
110 Объявляет — FNameBuilder NameBuilder;
111 Вызывает GetClass()->GetFName().AppendString(NameBuilder)
112 Вызывает NameBuilder.AppendChar('.')
113 Вызывает InShortName.AppendString(NameBuilder)
114 Возвращает FName(NameBuilder.ToView())
```

<a id="sym-76073"></a>

## ULiveLinkDeviceCapability_Connection::ULiveLinkDeviceCapability_Connection

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 29 · prototype

```
ULiveLinkDeviceCapability_Connection::ULiveLinkDeviceCapability_Connection()
```

[Разбор связанной реализации](symbols-0076.md#sym-75954)

<a id="sym-76074"></a>

## ULiveLinkDeviceCapability_Connection::GenerateHeaderForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 32 · prototype

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Connection::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0076.md#sym-75955)

Комментарий исходника

```
~ Begin ULiveLinkDeviceCapability interface
```

<a id="sym-76075"></a>

## ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 37 · prototype

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0076.md#sym-75956)

<a id="sym-76076"></a>

## ULiveLinkDeviceCapability_Connection::Header_GetMenuContent

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 47 · prototype

```
TSharedRef<SWidget> ULiveLinkDeviceCapability_Connection::Header_GetMenuContent()
```

[Разбор связанной реализации](symbols-0076.md#sym-75960)

Комментарий исходника

```
Builds the menu for the column header.
```

<a id="sym-76077"></a>

## ULiveLinkDeviceCapability_Connection::ConnectAllDevices

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 50 · prototype

```
void ULiveLinkDeviceCapability_Connection::ConnectAllDevices()
```

[Разбор связанной реализации](symbols-0076.md#sym-75961)

Комментарий исходника

```
Invokes the `Connect` method on all registered devices implementing this interface.
```

<a id="sym-76078"></a>

## ULiveLinkDeviceCapability_Connection::DisconnectAllDevices

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 53 · prototype

```
void ULiveLinkDeviceCapability_Connection::DisconnectAllDevices()
```

[Разбор связанной реализации](symbols-0076.md#sym-75962)

Комментарий исходника

```
Invokes the `Disconnect` method on all registered devices implementing this interface.
```

<a id="sym-76079"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 57 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FDeviceConnectionStatusChanged,ELiveLinkDeviceConnectionStatus)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-76080"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 59 · prototype

```
UDELEGATE () DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FDeviceConnectionStatusChangedDynamic,ELiveLinkDeviceConnectionStatus,InNewStatus)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FDeviceConnectionStatusChangedDynamic,ELiveLinkDeviceConnectionStatus,InNewStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-76081"></a>

## ILiveLinkDeviceCapability_Connection::ILiveLinkDeviceCapability_Connection

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 86 · prototype

```
ILiveLinkDeviceCapability_Connection::ILiveLinkDeviceCapability_Connection()
```

[Разбор связанной реализации](symbols-0076.md#sym-75963)

<a id="sym-76082"></a>

## ILiveLinkDeviceCapability_Connection::GetConnectionStatus

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 90 · prototype

```
ELiveLinkDeviceConnectionStatus ILiveLinkDeviceCapability_Connection::GetConnectionStatus() const
```

Явное объявление · строки 90–90

```
90 Событие ILiveLinkDeviceCapability_Connection::GetConnectionStatus допускает переопределение в Blueprint. Нативная точка реализации — GetConnectionStatus_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76083"></a>

## ILiveLinkDeviceCapability_Connection::GetConnectionStatus_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 91 · prototype

```
ELiveLinkDeviceConnectionStatus ILiveLinkDeviceCapability_Connection::GetConnectionStatus_Implementation() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76084"></a>

## ILiveLinkDeviceCapability_Connection::GetHardwareId

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 95 · prototype

```
FString ILiveLinkDeviceCapability_Connection::GetHardwareId() const
```

Явное объявление · строки 95–95

```
95 Событие ILiveLinkDeviceCapability_Connection::GetHardwareId допускает переопределение в Blueprint. Нативная точка реализации — GetHardwareId_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76085"></a>

## ILiveLinkDeviceCapability_Connection::GetHardwareId_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 96 · prototype

```
FString ILiveLinkDeviceCapability_Connection::GetHardwareId_Implementation() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76086"></a>

## ILiveLinkDeviceCapability_Connection::CanSetHardwareId

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 100 · prototype

```
bool ILiveLinkDeviceCapability_Connection::CanSetHardwareId()
```

Явное объявление · строки 100–100

```
100 Событие ILiveLinkDeviceCapability_Connection::CanSetHardwareId допускает переопределение в Blueprint. Нативная точка реализации — CanSetHardwareId_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0077.md#sym-76087)

<a id="sym-76087"></a>

## ILiveLinkDeviceCapability_Connection::CanSetHardwareId_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 101 · function

```
bool ILiveLinkDeviceCapability_Connection::CanSetHardwareId_Implementation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-76088"></a>

## ILiveLinkDeviceCapability_Connection::SetHardwareId

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 105 · prototype

```
bool ILiveLinkDeviceCapability_Connection::SetHardwareId(const FString & HardwareID)
```

Явное объявление · строки 105–105

```
105 Событие ILiveLinkDeviceCapability_Connection::SetHardwareId допускает переопределение в Blueprint. Нативная точка реализации — SetHardwareId_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0077.md#sym-76089)

<a id="sym-76089"></a>

## ILiveLinkDeviceCapability_Connection::SetHardwareId_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 106 · function

```
bool ILiveLinkDeviceCapability_Connection::SetHardwareId_Implementation(const FString & HardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-76090"></a>

## ILiveLinkDeviceCapability_Connection::Connect

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 110 · prototype

```
bool ILiveLinkDeviceCapability_Connection::Connect()
```

Явное объявление · строки 110–110

```
110 Событие ILiveLinkDeviceCapability_Connection::Connect допускает переопределение в Blueprint. Нативная точка реализации — Connect_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76091"></a>

## ILiveLinkDeviceCapability_Connection::Connect_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 111 · prototype

```
bool ILiveLinkDeviceCapability_Connection::Connect_Implementation()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76092"></a>

## ILiveLinkDeviceCapability_Connection::Disconnect

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 115 · prototype

```
bool ILiveLinkDeviceCapability_Connection::Disconnect()
```

Явное объявление · строки 115–115

```
115 Событие ILiveLinkDeviceCapability_Connection::Disconnect допускает переопределение в Blueprint. Нативная точка реализации — Disconnect_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76093"></a>

## ILiveLinkDeviceCapability_Connection::Disconnect_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 116 · prototype

```
bool ILiveLinkDeviceCapability_Connection::Disconnect_Implementation()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76094"></a>

## ILiveLinkDeviceCapability_Connection::GetConnectionDelegate

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 119 · prototype

```
UConnectionDelegate * ILiveLinkDeviceCapability_Connection::GetConnectionDelegate()
```

Явное объявление · строки 119–119

```
119 Событие ILiveLinkDeviceCapability_Connection::GetConnectionDelegate допускает переопределение в Blueprint. Нативная точка реализации — GetConnectionDelegate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0076.md#sym-75964)

<a id="sym-76095"></a>

## ILiveLinkDeviceCapability_Connection::GetConnectionDelegate_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 120 · prototype

```
UConnectionDelegate * ILiveLinkDeviceCapability_Connection::GetConnectionDelegate_Implementation()
```

[Разбор связанной реализации](symbols-0076.md#sym-75964)

<a id="sym-76096"></a>

## ILiveLinkDeviceCapability_Connection::SetConnectionStatus

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Connection.h, строка 123 · prototype

```
void ILiveLinkDeviceCapability_Connection::SetConnectionStatus(ELiveLinkDeviceConnectionStatus InStatus)
```

[Разбор связанной реализации](symbols-0076.md#sym-75965)

<a id="sym-76097"></a>

## ULiveLinkDeviceCapability_Recording::ULiveLinkDeviceCapability_Recording

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 17 · prototype

```
ULiveLinkDeviceCapability_Recording::ULiveLinkDeviceCapability_Recording()
```

[Разбор связанной реализации](symbols-0076.md#sym-75967)

<a id="sym-76098"></a>

## ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemInitialized

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 19 · prototype

```
void ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemInitialized()
```

[Разбор связанной реализации](symbols-0076.md#sym-75972)

<a id="sym-76099"></a>

## ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemDeinitializing

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 20 · prototype

```
void ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemDeinitializing()
```

[Разбор связанной реализации](symbols-0076.md#sym-75973)

<a id="sym-76100"></a>

## ULiveLinkDeviceCapability_Recording::GenerateHeaderForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Recording::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0076.md#sym-75974)

<a id="sym-76101"></a>

## ULiveLinkDeviceCapability_Recording::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 26 · prototype

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Recording::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0076.md#sym-75975)

<a id="sym-76102"></a>

## ULiveLinkDeviceCapability_Recording::HandleRecordingStarted

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 33 · prototype

```
void ULiveLinkDeviceCapability_Recording::HandleRecordingStarted()
```

[Разбор связанной реализации](symbols-0076.md#sym-75977)

<a id="sym-76103"></a>

## ULiveLinkDeviceCapability_Recording::HandleRecordingStopped

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 34 · prototype

```
void ULiveLinkDeviceCapability_Recording::HandleRecordingStopped()
```

[Разбор связанной реализации](symbols-0076.md#sym-75978)

<a id="sym-76104"></a>

## ILiveLinkDeviceCapability_Recording::StartRecording

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 44 · prototype

```
bool ILiveLinkDeviceCapability_Recording::StartRecording()
```

Явное объявление · строки 44–44

```
44 Событие ILiveLinkDeviceCapability_Recording::StartRecording допускает переопределение в Blueprint. Нативная точка реализации — StartRecording_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76105"></a>

## ILiveLinkDeviceCapability_Recording::StartRecording_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 45 · prototype

```
bool ILiveLinkDeviceCapability_Recording::StartRecording_Implementation()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76106"></a>

## ILiveLinkDeviceCapability_Recording::StopRecording

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 48 · prototype

```
bool ILiveLinkDeviceCapability_Recording::StopRecording()
```

Явное объявление · строки 48–48

```
48 Событие ILiveLinkDeviceCapability_Recording::StopRecording допускает переопределение в Blueprint. Нативная точка реализации — StopRecording_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76107"></a>

## ILiveLinkDeviceCapability_Recording::StopRecording_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 49 · prototype

```
bool ILiveLinkDeviceCapability_Recording::StopRecording_Implementation()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76108"></a>

## ILiveLinkDeviceCapability_Recording::IsRecording

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 52 · prototype

```
bool ILiveLinkDeviceCapability_Recording::IsRecording() const
```

Явное объявление · строки 52–52

```
52 Событие ILiveLinkDeviceCapability_Recording::IsRecording допускает переопределение в Blueprint. Нативная точка реализации — IsRecording_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-76109"></a>

## ILiveLinkDeviceCapability_Recording::IsRecording_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceCapability_Recording.h, строка 53 · prototype

```
bool ILiveLinkDeviceCapability_Recording::IsRecording_Implementation() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76110"></a>

## ULiveLinkDeviceSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 51 · prototype

```
ULiveLinkDeviceSubsystem::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLiveLinkDeviceChangedDelegate,FGuid,ULiveLinkDevice *)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLiveLinkDeviceChangedDelegate,FGuid,ULiveLinkDevice *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-76111"></a>

## ULiveLinkDeviceSubsystem::Initialize

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 56 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0077.md#sym-76008)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-76112"></a>

## ULiveLinkDeviceSubsystem::Deinitialize

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 57 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0077.md#sym-76009)

<a id="sym-76113"></a>

## ULiveLinkDeviceSubsystem::GetExtraDataClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 61 · prototype

```
UE_API TSubclassOf<ULiveLinkHubSessionExtraData> ULiveLinkDeviceSubsystem::GetExtraDataClass() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76010)

Комментарий исходника

```
~ Begin ILiveLinkHubSessionExtraDataHandler interface
```

<a id="sym-76114"></a>

## ULiveLinkDeviceSubsystem::OnExtraDataSessionSaving

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 62 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::OnExtraDataSessionSaving(ULiveLinkHubSessionExtraData * InExtraData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76011)

<a id="sym-76115"></a>

## ULiveLinkDeviceSubsystem::OnExtraDataSessionLoaded

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 63 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::OnExtraDataSessionLoaded(const ULiveLinkHubSessionExtraData * InExtraData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76012)

<a id="sym-76116"></a>

## ULiveLinkDeviceSubsystem::CreateDeviceOfClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 70 · prototype

```
UE_API FCreateResult ULiveLinkDeviceSubsystem::CreateDeviceOfClass(TSubclassOf<ULiveLinkDevice> InDeviceClass,ULiveLinkDeviceSettings * InDeviceSettingsTemplate=nullptr)
```

[Разбор связанной реализации](symbols-0077.md#sym-76013)

Комментарий исходника

```
Register a newly created \c ULiveLinkDevice.
@return A new GUID serving as a handle to this device.
```

<a id="sym-76117"></a>

## ULiveLinkDeviceSubsystem::RemoveDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 76 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::RemoveDevice(ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0077.md#sym-76018)

Комментарий исходника

```
Remove a previously registered device.
```

<a id="sym-76118"></a>

## ULiveLinkDeviceSubsystem::RemoveDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 79 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::RemoveDevice(FGuid InDeviceId)
```

[Разбор связанной реализации](symbols-0077.md#sym-76017)

Комментарий исходника

```
Remove a previously registered device by its GUID.
```

<a id="sym-76119"></a>

## ULiveLinkDeviceSubsystem::OnDeviceAdded

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 81 · function

```
FOnLiveLinkDeviceChangedDelegate & ULiveLinkDeviceSubsystem::OnDeviceAdded()
```

Границы Ctags · строки 81–81

```
81 Возвращает OnDeviceAddedDelegate
```

<a id="sym-76120"></a>

## ULiveLinkDeviceSubsystem::OnDeviceRemoved

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 82 · function

```
FOnLiveLinkDeviceChangedDelegate & ULiveLinkDeviceSubsystem::OnDeviceRemoved()
```

Границы Ctags · строки 82–82

```
82 Возвращает OnDeviceRemovedDelegate
```

<a id="sym-76121"></a>

## ULiveLinkDeviceSubsystem::GetDeviceMap

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 85 · function

```
const TMap<FGuid,TObjectPtr<ULiveLinkDevice>> & ULiveLinkDeviceSubsystem::GetDeviceMap() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Devices
```

<a id="sym-76122"></a>

## ULiveLinkDeviceSubsystem::GetKnownCapabilities

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 88 · function

```
const TSet<TSubclassOf<ULiveLinkDeviceCapability>> & ULiveLinkDeviceSubsystem::GetKnownCapabilities() const
```

Границы Ctags · строки 88–88

```
88 Возвращает KnownCapabilities
```

<a id="sym-76123"></a>

## ULiveLinkDeviceSubsystem::GetKnownDeviceClasses

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 91 · function

```
const TSet<TSubclassOf<ULiveLinkDevice>> & ULiveLinkDeviceSubsystem::GetKnownDeviceClasses() const
```

Границы Ctags · строки 91–91

```
91 Возвращает KnownDeviceClasses
```

<a id="sym-76124"></a>

## ULiveLinkDeviceSubsystem::GetCapabilitiesByDeviceClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 94 · function

```
const TMultiMap<TSubclassOf<ULiveLinkDevice>,TSubclassOf<ULiveLinkDeviceCapability>> & ULiveLinkDeviceSubsystem::GetCapabilitiesByDeviceClass()
```

Границы Ctags · строки 94–94

```
94 Возвращает CapabilitiesByDeviceClass
```

<a id="sym-76125"></a>

## ULiveLinkDeviceSubsystem::GetDeviceClassesByCapability

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 97 · function

```
const TMultiMap<TSubclassOf<ULiveLinkDeviceCapability>,TSubclassOf<ULiveLinkDevice>> & ULiveLinkDeviceSubsystem::GetDeviceClassesByCapability()
```

Границы Ctags · строки 97–97

```
97 Возвращает DeviceClassesByCapability
```

<a id="sym-76126"></a>

## ULiveLinkDeviceSubsystem::GetTableColumnIdToCapability

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 100 · function

```
const TMap<FName,TSubclassOf<ULiveLinkDeviceCapability>> & ULiveLinkDeviceSubsystem::GetTableColumnIdToCapability()
```

Границы Ctags · строки 100–100

```
100 Возвращает TableColumnIdToCapability
```

<a id="sym-76127"></a>

## ULiveLinkDeviceSubsystem::GetDevicesByClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 103 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::GetDevicesByClass(TSubclassOf<ULiveLinkDevice> DeviceClass,TArray<ULiveLinkDevice * > & OutDevices) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76019)

<a id="sym-76128"></a>

## ULiveLinkDeviceSubsystem::GetDevicesByCapability

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 106 · prototype

```
UE_API void ULiveLinkDeviceSubsystem::GetDevicesByCapability(TSubclassOf<ULiveLinkDeviceCapability> Capability,TArray<ULiveLinkDevice * > & OutDevices) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76020)

<a id="sym-76129"></a>

## ULiveLinkDeviceSubsystem::IsDisplayNameInUse

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 109 · prototype

```
UE_API bool ULiveLinkDeviceSubsystem::IsDisplayNameInUse(const FString & InDisplayName) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76021)

Комментарий исходника

```
Check whether a display name is already in use by any device.
```

<a id="sym-76130"></a>

## ULiveLinkDeviceSubsystem::GenerateUniqueDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 112 · prototype

```
UE_API FString ULiveLinkDeviceSubsystem::GenerateUniqueDisplayName(const FString & InBaseName) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76022)

Комментарий исходника

```
Generate a unique display name by appending a numeric suffix if needed.
```

<a id="sym-76131"></a>

## ULiveLinkDeviceSubsystem::InternalCreateDeviceOfClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 115 · prototype

```
FCreateResult ULiveLinkDeviceSubsystem::InternalCreateDeviceOfClass(TSubclassOf<ULiveLinkDevice> InDeviceClass,ULiveLinkDeviceSettings * InDeviceSettingsTemplate=nullptr,TOptional<FGuid> InDeviceGuid={} )
```

[Разбор связанной реализации](symbols-0077.md#sym-76014)

<a id="sym-76132"></a>

## ULiveLinkDeviceSubsystem::InternalAddDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 121 · prototype

```
void ULiveLinkDeviceSubsystem::InternalAddDevice(FGuid InDeviceId,ULiveLinkDevice * InDevice,ULiveLinkDeviceSettings * InSettings)
```

[Разбор связанной реализации](symbols-0077.md#sym-76015)

<a id="sym-76133"></a>

## ULiveLinkDeviceSubsystem::InternalRemoveDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 122 · prototype

```
void ULiveLinkDeviceSubsystem::InternalRemoveDevice(FGuid InDeviceId,ULiveLinkDevice * InDevice)
```

[Разбор связанной реализации](symbols-0077.md#sym-76016)

<a id="sym-76134"></a>

## ULiveLinkDeviceSubsystem::RegisterCapabilityClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 124 · prototype

```
void ULiveLinkDeviceSubsystem::RegisterCapabilityClass(TSubclassOf<ULiveLinkDeviceCapability> InCapability)
```

[Разбор связанной реализации](symbols-0077.md#sym-76023)

<a id="sym-76135"></a>

## ULiveLinkDeviceSubsystem::RegisterDeviceClass

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Public/LiveLinkDeviceSubsystem.h, строка 125 · prototype

```
void ULiveLinkDeviceSubsystem::RegisterDeviceClass(TSubclassOf<ULiveLinkDevice> InDeviceClass)
```

[Разбор связанной реализации](symbols-0077.md#sym-76024)

<a id="sym-76136"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LiveLinkExampleDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-76137"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkExampleDevice,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-76138"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkExampleDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-76139"></a>

## ULiveLinkExampleDevice::OnDeviceAdded

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 23 · function

```
void ULiveLinkExampleDevice::OnDeviceAdded()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-76140"></a>

## ULiveLinkExampleDevice::OnDeviceRemoved

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 28 · function

```
void ULiveLinkExampleDevice::OnDeviceRemoved()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-76141"></a>

## ULiveLinkExampleDevice::GetDeviceHealth

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 33 · function

```
EDeviceHealth ULiveLinkExampleDevice::GetDeviceHealth() const
```

AST · строки 33–36

```
35 Возвращает EDeviceHealth::Nominal
```

<a id="sym-76142"></a>

## ULiveLinkExampleDevice::GetHealthText

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 38 · function

```
FText ULiveLinkExampleDevice::GetHealthText() const
```

Возвращает результат FText::FromString с аргументами "Example Health". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FText::FromString("Example Health")
```

<a id="sym-76143"></a>

## ULiveLinkExampleDevice::OnSettingChanged

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 44 · function

```
void ULiveLinkExampleDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 44–74

```
46 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
48 Объявляет — const ULiveLinkExampleDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkExampleDeviceSettings>();
50 Объявляет — static const FName AddressName = GET_MEMBER_NAME_CHECKED(ULiveLinkExampleDeviceSettings, IpAddress);
51 Объявляет — static const FName PortName = GET_MEMBER_NAME_CHECKED(ULiveLinkExampleDeviceSettings, Port);
53 Объявляет — const FName ChangedPropertyName = InPropertyChangedEvent.GetPropertyName();
54 Если (ChangedPropertyName == AddressName)
56   Объявляет — FIPv4Address Address;
57   Если (FIPv4Address::Parse(DeviceSettings->IpAddress, Address))
59     Вызывает UE_LOGFMT(LogLiveLinkExampleDevice, Verbose, "Device '{Name}': Changing address to {Address}", DeviceSettings->DisplayName, Address.ToString())
62   Иначе
64     Вызывает UE_LOGFMT(LogLiveLinkExampleDevice, Warning, "Device '{Name}': Failed to parse address {Address}", DeviceSettings->DisplayName, DeviceSettings->IpAddress)
68 Иначе
68   Если (ChangedPropertyName == PortName)
70     Вызывает UE_LOGFMT(LogLiveLinkExampleDevice, Verbose, "Device '{Name}': Changing port to {Port}", DeviceSettings->DisplayName, DeviceSettings->Port)
```

<a id="sym-76144"></a>

## ULiveLinkExampleDevice::GetConnectionStatus_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 77 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkExampleDevice::GetConnectionStatus_Implementation() const
```

AST · строки 77–80

```
79 Возвращает ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-76145"></a>

## ULiveLinkExampleDevice::GetHardwareId_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 83 · function

```
FString ULiveLinkExampleDevice::GetHardwareId_Implementation() const
```

AST · строки 83–86

```
85 Возвращает GetDeviceSettings<ULiveLinkExampleDeviceSettings>()->IpAddress
```

<a id="sym-76146"></a>

## ULiveLinkExampleDevice::SetHardwareId_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 89 · function

```
bool ULiveLinkExampleDevice::SetHardwareId_Implementation(const FString & InHardwareID)
```

AST · строки 89–128

```
91 Объявляет — ULiveLinkExampleDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkExampleDeviceSettings>();
93 Объявляет — bool bParsedEndpoint = false;
94 Объявляет — FIPv4Endpoint Endpoint;
95 Если (FIPv4Endpoint::Parse(InHardwareID, Endpoint))
97   Записывает в bParsedEndpoint значение true
99 Иначе
99   Если (FIPv4Address::Parse(InHardwareID, Endpoint.Address))
101     Объявляет — const UClass* SettingsClass = ULiveLinkExampleDeviceSettings::StaticClass();
102     Объявляет — const ULiveLinkExampleDeviceSettings* SettingsCDO = SettingsClass->GetDefaultObject<ULiveLinkExampleDeviceSettings>();
104     Объявляет — const uint16 DefaultPort = SettingsCDO->Port;
106     Записывает в Endpoint.Port значение DefaultPort
108     Записывает в bParsedEndpoint значение true
111 Если (bParsedEndpoint)
113   Вызывает UE_LOGFMT(LogLiveLinkExampleDevice, Verbose, "Device '{Name}': Changing endpoint to {Endpoint}", DeviceSettings->DisplayName, Endpoint.ToString())
116   Записывает в DeviceSettings->IpAddress значение Endpoint.Address.ToString()
117   Записывает в DeviceSettings->Port значение Endpoint.Port
119   Возвращает true
121 Иначе
123   Вызывает UE_LOGFMT(LogLiveLinkExampleDevice, Warning, "Device '{Name}': Failed to parse endpoint {HardwareID}", DeviceSettings->DisplayName, InHardwareID)
126   Возвращает false
```

<a id="sym-76147"></a>

## ULiveLinkExampleDevice::Connect_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 131 · function

```
bool ULiveLinkExampleDevice::Connect_Implementation()
```

AST · строки 131–152

```
133 Если (!ensure(ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected))
135   Возвращает false
138 Объявляет — const ULiveLinkExampleDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkExampleDeviceSettings>();
140 Объявляет — FIPv4Endpoint Endpoint;
141 Если (!FIPv4Address::Parse(DeviceSettings->IpAddress, Endpoint.Address))
143   Возвращает false
146 Записывает в Endpoint.Port значение DeviceSettings->Port
148 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Connecting
149 Вызывает SetConnectionStatus(ConnectionStatus)
151 Возвращает true
```

<a id="sym-76148"></a>

## ULiveLinkExampleDevice::Disconnect_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 155 · function

```
bool ULiveLinkExampleDevice::Disconnect_Implementation()
```

AST · строки 155–169

```
157 Объявляет — const bool bCanDisconnect = ( ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected || ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connecting);
161 Если (!ensure(bCanDisconnect))
163   Возвращает false
166 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnected
168 Возвращает false
```

<a id="sym-76149"></a>

## ULiveLinkExampleDevice::StartRecording_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 172 · function

```
bool ULiveLinkExampleDevice::StartRecording_Implementation()
```

AST · строки 172–188

```
174 Объявляет — const ULiveLinkExampleDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkExampleDeviceSettings>();
175 Объявляет — ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
177 Вызывает UE_LOGFMT(LogLiveLinkExampleDevice, Verbose, "Device '{Name}': Started recording ({Session} / {Slate} / {Take})", DeviceSettings->DisplayName, SessionInfo.GetSlateName(), SessionInfo.GetTakeNumber(), SessionInfo.GetSessionName() )
185 Записывает в bIsRecording значение true
187 Возвращает true
```

<a id="sym-76150"></a>

## ULiveLinkExampleDevice::StopRecording_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 191 · function

```
bool ULiveLinkExampleDevice::StopRecording_Implementation()
```

AST · строки 191–196

```
193 Записывает в bIsRecording значение false
195 Возвращает true
```

<a id="sym-76151"></a>

## ULiveLinkExampleDevice::IsRecording_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.cpp, строка 199 · function

```
bool ULiveLinkExampleDevice::IsRecording_Implementation() const
```

AST · строки 199–202

```
201 Возвращает bIsRecording
```

<a id="sym-76152"></a>

## ULiveLinkExampleDeviceSettings::ULiveLinkExampleDeviceSettings

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 18 · function

```
ULiveLinkExampleDeviceSettings::ULiveLinkExampleDeviceSettings()
```

AST · строки 18–21

```
20 Записывает в DisplayName значение TEXT("Example Device")
```

<a id="sym-76153"></a>

## ULiveLinkExampleDevice::GetSettingsClass

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 40 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkExampleDevice::GetSettingsClass() const
```

Возвращает результат ULiveLinkExampleDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает ULiveLinkExampleDeviceSettings::StaticClass()
```

<a id="sym-76154"></a>

## ULiveLinkExampleDevice::GetDeviceHealth

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 45 · prototype

```
EDeviceHealth ULiveLinkExampleDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76141)

<a id="sym-76155"></a>

## ULiveLinkExampleDevice::GetHealthText

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 46 · prototype

```
FText ULiveLinkExampleDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76142)

<a id="sym-76156"></a>

## ULiveLinkExampleDevice::OnDeviceAdded

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 48 · prototype

```
void ULiveLinkExampleDevice::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0077.md#sym-76139)

<a id="sym-76157"></a>

## ULiveLinkExampleDevice::OnDeviceRemoved

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 49 · prototype

```
void ULiveLinkExampleDevice::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0077.md#sym-76140)

<a id="sym-76158"></a>

## ULiveLinkExampleDevice::OnSettingChanged

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 50 · prototype

```
void ULiveLinkExampleDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0077.md#sym-76143)

<a id="sym-76159"></a>

## ULiveLinkExampleDevice::GetConnectionStatus_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 54 · prototype

```
ELiveLinkDeviceConnectionStatus ULiveLinkExampleDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76144)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-76160"></a>

## ULiveLinkExampleDevice::GetHardwareId_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 55 · prototype

```
FString ULiveLinkExampleDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76145)

<a id="sym-76161"></a>

## ULiveLinkExampleDevice::SetHardwareId_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 56 · prototype

```
bool ULiveLinkExampleDevice::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0077.md#sym-76146)

<a id="sym-76162"></a>

## ULiveLinkExampleDevice::Connect_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 57 · prototype

```
bool ULiveLinkExampleDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76147)

<a id="sym-76163"></a>

## ULiveLinkExampleDevice::Disconnect_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 58 · prototype

```
bool ULiveLinkExampleDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76148)

<a id="sym-76164"></a>

## ULiveLinkExampleDevice::StartRecording_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 62 · prototype

```
bool ULiveLinkExampleDevice::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76149)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
```

<a id="sym-76165"></a>

## ULiveLinkExampleDevice::StopRecording_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 63 · prototype

```
bool ULiveLinkExampleDevice::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76150)

<a id="sym-76166"></a>

## ULiveLinkExampleDevice::IsRecording_Implementation

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Devices/LiveLinkExampleDevice.h, строка 64 · prototype

```
bool ULiveLinkExampleDevice::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76151)

<a id="sym-76167"></a>

## FExampleDeviceTest::RunTest

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/Private/Tests/LiveLinkExampleDeviceTests.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FExampleDeviceTest,"LiveLinkHub.ExampleDevice",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FExampleDeviceTest::RunTest(const FString & Parameters)
```

AST · строки 12–32

```
14 Объявляет — ULiveLinkDeviceSubsystem* DeviceSubsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
16 Объявляет — ULiveLinkExampleDeviceSettings* DeviceSettingsTemplate = NewObject<ULiveLinkExampleDeviceSettings>();
17 Записывает в DeviceSettingsTemplate->IpAddress значение FString(TEXT("127.1.2.3"))
18 Записывает в DeviceSettingsTemplate->DisplayName значение FString(TEXT("Test Device"))
20 Объявляет — ULiveLinkDeviceSubsystem::FCreateResult CreateResult = DeviceSubsystem->CreateDeviceOfClass(ULiveLinkExampleDevice::StaticClass(), DeviceSettingsTemplate);
23 Если (!TestTrueExpr(CreateResult.HasValue()))
25   Возвращает false
28 Объявляет — const FGuid DeviceId = CreateResult.GetValue().DeviceId;
29 Объявляет — ULiveLinkDevice* NewDevice = CreateResult.GetValue().Device;
31 Возвращает true
```

<a id="sym-76168"></a>

## ULiveLinkGenericRecordingDevice::GetSettingsClass

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 5 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkGenericRecordingDevice::GetSettingsClass() const
```

AST · строки 5–8

```
7 Возвращает SettingsClass ? SettingsClass : TSubclassOf<ULiveLinkDeviceSettings>(ULiveLinkGenericRecordingDeviceSettings::StaticClass())
```

<a id="sym-76169"></a>

## ULiveLinkGenericRecordingDevice::GetDisplayName

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 10 · function

```
FText ULiveLinkGenericRecordingDevice::GetDisplayName() const
```

Возвращает результат GetDisplayNameHelper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–14

```
13 Возвращает GetDisplayNameHelper()
```

<a id="sym-76170"></a>

## ULiveLinkGenericRecordingDevice::GetDeviceHealth

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 16 · function

```
EDeviceHealth ULiveLinkGenericRecordingDevice::GetDeviceHealth() const
```

Возвращает результат GetDeviceHealthHelper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–20

```
19 Возвращает GetDeviceHealthHelper()
```

<a id="sym-76171"></a>

## ULiveLinkGenericRecordingDevice::GetHealthText

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 22 · function

```
FText ULiveLinkGenericRecordingDevice::GetHealthText() const
```

Возвращает результат GetHealthTextHelper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–26

```
25 Возвращает GetHealthTextHelper()
```

<a id="sym-76172"></a>

## ULiveLinkGenericRecordingDevice::GetDisplayNameHelper_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 28 · function

```
FText ULiveLinkGenericRecordingDevice::GetDisplayNameHelper_Implementation() const
```

AST · строки 28–31

```
30 Возвращает FText::FromString(GetDeviceSettings()->DisplayName)
```

<a id="sym-76173"></a>

## ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 33 · function

```
EDeviceHealth ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper_Implementation() const
```

AST · строки 33–36

```
35 Возвращает EDeviceHealth::Nominal
```

<a id="sym-76174"></a>

## ULiveLinkGenericRecordingDevice::GetHealthTextHelper_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 38 · function

```
FText ULiveLinkGenericRecordingDevice::GetHealthTextHelper_Implementation() const
```

AST · строки 38–41

```
40 Возвращает FText::FromString(TEXT("OK"))
```

<a id="sym-76175"></a>

## ULiveLinkGenericRecordingDevice::StartRecording_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 43 · function

```
bool ULiveLinkGenericRecordingDevice::StartRecording_Implementation()
```

AST · строки 43–47

```
45 Записывает в bIsRecording значение true
46 Возвращает true
```

<a id="sym-76176"></a>

## ULiveLinkGenericRecordingDevice::StopRecording_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 49 · function

```
bool ULiveLinkGenericRecordingDevice::StopRecording_Implementation()
```

AST · строки 49–53

```
51 Записывает в bIsRecording значение false
52 Возвращает true
```

<a id="sym-76177"></a>

## ULiveLinkGenericRecordingDevice::IsRecording_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.cpp, строка 55 · function

```
bool ULiveLinkGenericRecordingDevice::IsRecording_Implementation() const
```

AST · строки 55–58

```
57 Возвращает bIsRecording
```

<a id="sym-76178"></a>

## ULiveLinkGenericRecordingDeviceSettings::ULiveLinkGenericRecordingDeviceSettings

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 17 · function

```
ULiveLinkGenericRecordingDeviceSettings::ULiveLinkGenericRecordingDeviceSettings()
```

AST · строки 17–20

```
19 Записывает в DisplayName значение TEXT("Python Recording Device")
```

<a id="sym-76179"></a>

## ULiveLinkGenericRecordingDevice::GetSettingsClass

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 32 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkGenericRecordingDevice::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76168)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface (pure virtuals)
These delegate to BlueprintNativeEvent versions that Python can override
```

<a id="sym-76180"></a>

## ULiveLinkGenericRecordingDevice::GetDisplayName

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 33 · prototype

```
FText ULiveLinkGenericRecordingDevice::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76169)

<a id="sym-76181"></a>

## ULiveLinkGenericRecordingDevice::GetDeviceHealth

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 34 · prototype

```
EDeviceHealth ULiveLinkGenericRecordingDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76170)

<a id="sym-76182"></a>

## ULiveLinkGenericRecordingDevice::GetHealthText

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 35 · prototype

```
FText ULiveLinkGenericRecordingDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76171)

<a id="sym-76183"></a>

## ULiveLinkGenericRecordingDevice::GetDisplayNameHelper

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 40 · prototype

```
FText ULiveLinkGenericRecordingDevice::GetDisplayNameHelper() const
```

Явное объявление · строки 40–40

```
40 Событие ULiveLinkGenericRecordingDevice::GetDisplayNameHelper допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayNameHelper_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0077.md#sym-76172)

<a id="sym-76184"></a>

## ULiveLinkGenericRecordingDevice::GetDisplayNameHelper_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 41 · prototype

```
FText ULiveLinkGenericRecordingDevice::GetDisplayNameHelper_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76172)

<a id="sym-76185"></a>

## ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 44 · prototype

```
EDeviceHealth ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper() const
```

Явное объявление · строки 44–44

```
44 Событие ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper допускает переопределение в Blueprint. Нативная точка реализации — GetDeviceHealthHelper_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0077.md#sym-76173)

<a id="sym-76186"></a>

## ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 45 · prototype

```
EDeviceHealth ULiveLinkGenericRecordingDevice::GetDeviceHealthHelper_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76173)

<a id="sym-76187"></a>

## ULiveLinkGenericRecordingDevice::GetHealthTextHelper

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 48 · prototype

```
FText ULiveLinkGenericRecordingDevice::GetHealthTextHelper() const
```

Явное объявление · строки 48–48

```
48 Событие ULiveLinkGenericRecordingDevice::GetHealthTextHelper допускает переопределение в Blueprint. Нативная точка реализации — GetHealthTextHelper_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0077.md#sym-76174)

<a id="sym-76188"></a>

## ULiveLinkGenericRecordingDevice::GetHealthTextHelper_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 49 · prototype

```
FText ULiveLinkGenericRecordingDevice::GetHealthTextHelper_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76174)

<a id="sym-76189"></a>

## ULiveLinkGenericRecordingDevice::StartRecording_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 53 · prototype

```
bool ULiveLinkGenericRecordingDevice::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76175)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
These are already BlueprintNativeEvent so they can be overridden in Python
```

<a id="sym-76190"></a>

## ULiveLinkGenericRecordingDevice::StopRecording_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 54 · prototype

```
bool ULiveLinkGenericRecordingDevice::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76176)

<a id="sym-76191"></a>

## ULiveLinkGenericRecordingDevice::IsRecording_Implementation

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDevice.h, строка 55 · prototype

```
bool ULiveLinkGenericRecordingDevice::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76177)

<a id="sym-76192"></a>

## FLiveLinkGenericRecordingDeviceModule::StartupModule

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDeviceModule.cpp, строка 6 · function

```
void FLiveLinkGenericRecordingDeviceModule::StartupModule()
```

Передаёт управление UE_LOGF с аргументами LogTemp, Verbose, "LiveLinkGenericRecordingDevice module started". Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает UE_LOGF(LogTemp, Verbose, "LiveLinkGenericRecordingDevice module started")
```

<a id="sym-76193"></a>

## FLiveLinkGenericRecordingDeviceModule::ShutdownModule

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDeviceModule.cpp, строка 11 · function

```
void FLiveLinkGenericRecordingDeviceModule::ShutdownModule()
```

Передаёт управление UE_LOGF с аргументами LogTemp, Verbose, "LiveLinkGenericRecordingDevice module shutdown". Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает UE_LOGF(LogTemp, Verbose, "LiveLinkGenericRecordingDevice module shutdown")
```

<a id="sym-76194"></a>

## FLiveLinkGenericRecordingDeviceModule::StartupModule

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDeviceModule.h, строка 11 · prototype

```
void FLiveLinkGenericRecordingDeviceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0077.md#sym-76192)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-76195"></a>

## FLiveLinkGenericRecordingDeviceModule::ShutdownModule

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/Private/LiveLinkGenericRecordingDeviceModule.h, строка 12 · prototype

```
void FLiveLinkGenericRecordingDeviceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0077.md#sym-76193)

<a id="sym-76196"></a>

## TGameThreadMessageHandler::TGameThreadMessageHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/GameThreadMessageHandler.h, строка 33 · function

```
TGameThreadMessageHandler::TGameThreadMessageHandler(HandlerType * InHandler,FuncType InFunc)
```

AST · строки 33–38

```
34 Инициализирует — : Handler(InHandler) , Func(InFunc)
37 Вызывает check(InHandler != nullptr)
```

<a id="sym-76197"></a>

## TGameThreadMessageHandler::~TGameThreadMessageHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/GameThreadMessageHandler.h, строка 41 · prototype

```
TGameThreadMessageHandler::~TGameThreadMessageHandler()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76198"></a>

## TGameThreadMessageHandler::HandleMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/GameThreadMessageHandler.h, строка 47 · function

```
void TGameThreadMessageHandler::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 47–64

```
49 Объявляет — TWeakPtr<HandlerType> WeakHandler = Handler->AsShared();
51 Объявляет — auto DelegatedMethod = [WeakHandler, Context, FuncPtr = Func]() { if (TSharedPtr<HandlerType> HandlerPin = WeakHandler.Pin()) { ((HandlerPin.Get())->*FuncPtr)(*static_cast<const MessageType*>(Context->GetMessage()), Context); } };
59 Объявляет — UStruct* Struct = MessageType::StaticStruct();
60 Если (Struct && Context->GetMessageTypePathName() == Struct->GetStructPathName())
62   Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(DelegatedMethod))
```

<a id="sym-76199"></a>

## TGameThreadMessageHandler::HandleMessage::__anonc12d47730102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/GameThreadMessageHandler.h, строка 52 · function

```
TGameThreadMessageHandler::HandleMessage::__anonc12d47730102()
```

Лямбда AST с фрагментами · строки 52–57

```
51 Захват лямбды — [WeakHandler, Context, FuncPtr = Func]
53 Если (TSharedPtr<HandlerType> HandlerPin = WeakHandler.Pin())
55   Вызывает ((HandlerPin.Get())->*FuncPtr)(*static_cast<const MessageType*>(Context->GetMessage()), Context)
```

<a id="sym-76200"></a>

## FLiveLinkHubClientsController::FLiveLinkHubClientsController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 27 · function

```
FLiveLinkHubClientsController::FLiveLinkHubClientsController(const TSharedRef<ILiveLinkHubClientsModel> & InClientsModel)
```

AST · строки 27–36

```
28 Инициализирует — : ClientsModel(InClientsModel)
30 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
31 Вызывает LiveLinkHubModule.GetSessionManager()->OnActiveSessionChanged().AddRaw(this, &FLiveLinkHubClientsController::OnActiveSessionChanged)
33 Вызывает ClientsModel->OnClientEvent().AddRaw(this, &FLiveLinkHubClientsController::OnClientEvent)
35 Записывает в UEClientInfo значение MakeShared<TStructOnScope<FLiveLinkHubUEClientInfo>>()
```

<a id="sym-76201"></a>

## FLiveLinkHubClientsController::~FLiveLinkHubClientsController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 38 · function

```
FLiveLinkHubClientsController::~FLiveLinkHubClientsController()
```

AST · строки 38–49

```
40 Если (const FLiveLinkHubModule* LiveLinkHubModule = FModuleManager::Get().GetModulePtr<FLiveLinkHubModule>("LiveLinkHub"))
42   Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = LiveLinkHubModule->GetSessionManager())
44     Вызывает SessionManager->OnActiveSessionChanged().RemoveAll(this)
48 Вызывает ClientsModel->OnClientEvent().RemoveAll(this)
```

<a id="sym-76202"></a>

## FLiveLinkHubClientsController::MakeClientsView

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 52 · function

```
TSharedRef<SWidget> FLiveLinkHubClientsController::MakeClientsView()
```

AST · строки 52–58

```
54 Возвращает SAssignNew(ClientsView, SLiveLinkHubClientsView, ClientsModel.ToSharedRef()) .OnClientSelected_Raw(this, &FLiveLinkHubClientsController::UpdateClientDetails) .OnDiscoveredClientPicked_Raw(this, &FLiveLinkHubClientsController::OnDiscoveredClientPicked) .OnRemoveClientFromSession_Raw(this, &FLiveLinkHubClientsController::OnRemoveClientFromSession)
```

<a id="sym-76203"></a>

## FLiveLinkHubClientsController::MakeClientDetailsView

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 61 · function

```
TSharedRef<SWidget> FLiveLinkHubClientsController::MakeClientDetailsView()
```

AST · строки 61–79

```
63 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
65 Объявляет — FDetailsViewArgs DetailsViewArgs;
66 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
67 Записывает в DetailsViewArgs.bLockable значение false
68 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
69 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
70 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
71 Записывает в DetailsViewArgs.bShowOptions значение false
72 Записывает в DetailsViewArgs.bAllowSearch значение true
74 Объявляет — FStructureDetailsViewArgs StructDetailsArgs;
75 Записывает в StructDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructDetailsArgs, UEClientInfo)
76 Вызывает StructDetailsView->GetDetailsView()->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateLambda([](const FPropertyAndParent&){ return true ;}))
78 Возвращает StructDetailsView->GetWidget().ToSharedRef()
```

<a id="sym-76204"></a>

## FLiveLinkHubClientsController::MakeClientDetailsView::__anon73e577910102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 76 · function

```
FLiveLinkHubClientsController::MakeClientDetailsView::__anon73e577910102(const FPropertyAndParent&)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает true
```

<a id="sym-76205"></a>

## FLiveLinkHubClientsController::OnClientEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 83 · function

```
void FLiveLinkHubClientsController::OnClientEvent(FLiveLinkHubClientId ClientIdentifier,ILiveLinkHubClientsModel::EClientEventType EventType)
```

AST · строки 83–113

```
85 Если (!ClientsView)
87   Завершает вызов без значения
89 Выбор ветви — switch (EventType)
91   Ветка ILiveLinkHubClientsModel::EClientEventType::Connected
94     Вызывает ClientsView->Reinitialize()
95     Выходит из ближайшего цикла или switch — break;
97   Ветка ILiveLinkHubClientsModel::EClientEventType::Reestablished
99   Ветка ILiveLinkHubClientsModel::EClientEventType::Modified
101     Объявляет — TArray<FLiveLinkHubClientId> ClientIds = ClientsView->GetSelectedClients();
103     Объявляет — FLiveLinkHubClientId ClientId;
104     Если (ClientIds.Num() > 0)
106       Записывает в ClientId значение ClientIds[ClientIds.Num() - 1]
109     Вызывает UpdateClientDetails(ClientId)
110     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-76206"></a>

## FLiveLinkHubClientsController::OnActiveSessionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 115 · function

```
void FLiveLinkHubClientsController::OnActiveSessionChanged(const TSharedRef<ILiveLinkHubSession> & ActiveSession)
```

AST · строки 115–123

```
117 Если (ClientsView)
119   Вызывает ClientsView->Reinitialize()
122 Вызывает StructDetailsView->SetStructureData(nullptr)
```

<a id="sym-76207"></a>

## FLiveLinkHubClientsController::UpdateClientDetails

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 126 · function

```
void FLiveLinkHubClientsController::UpdateClientDetails(FLiveLinkHubClientId Client)
```

AST · строки 126–148

```
128 Если (!Client.IsValid())
130   Записывает в Client значение DisplayedClientId
133 Если (TOptional<FLiveLinkHubUEClientInfo> ClientInfo = ClientsModel->GetClientInfo(Client))
135   Записывает в DisplayedClientId значение Client
137   Вызывает UEClientInfo->InitializeAs<FLiveLinkHubUEClientInfo>(*ClientInfo)
138   Если (StructDetailsView)
140     Вызывает StructDetailsView->SetStructureData(UEClientInfo)
143 Иначе
```

<a id="sym-76208"></a>

## FLiveLinkHubClientsController::OnDiscoveredClientPicked

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 150 · function

```
void FLiveLinkHubClientsController::OnDiscoveredClientPicked(FLiveLinkHubClientId Client)
```

Передаёт управление ClientsModel->ConnectTo с аргументами Client. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает ClientsModel->ConnectTo(Client)
```

<a id="sym-76209"></a>

## FLiveLinkHubClientsController::OnRemoveClientFromSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubClientsController.h, строка 155 · function

```
void FLiveLinkHubClientsController::OnRemoveClientFromSession(FLiveLinkHubClientId Client)
```

AST · строки 155–174

```
157 Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkHub()->GetSessionManager())
159   Если (TSharedPtr<ILiveLinkHubSession> CurrentSession = SessionManager->GetCurrentSession())
161     Если (Client == DisplayedClientId)
163       Если (UEClientInfo)
166         Вызывает UEClientInfo->Reset()
167         Вызывает StructDetailsView->SetStructureData(nullptr)
171     Вызывает CurrentSession->RemoveClient(Client)
```

<a id="sym-76210"></a>

## LiveLinkHubProviderUtils::GetMessagingStatistics

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 34 · function

```
INetworkMessagingExtension * LiveLinkHubProviderUtils::GetMessagingStatistics()
```

AST · строки 34–57

```
36 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
38 Если (IsInGameThread())
40   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
42     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
45 Иначе
47   Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
49   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
51     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
55 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
56 Возвращает nullptr
```

<a id="sym-76211"></a>

## LiveLinkHubProviderUtils::GetIPAddress

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 59 · function

```
FString LiveLinkHubProviderUtils::GetIPAddress(const FMessageAddress & ClientAddress)
```

AST · строки 59–77

```
61 Объявляет — FString IPAddress;
62 Если (INetworkMessagingExtension* Statistics = GetMessagingStatistics())
64   Объявляет — const FGuid NodeId = Statistics->GetNodeIdFromAddress(ClientAddress);
65   Записывает в IPAddress значение NodeId.IsValid() ? Statistics->GetLatestNetworkStatistics(NodeId).IPv4AsString : FString()
67   Объявляет — int32 PortIndex = INDEX_NONE;
68   Вызывает IPAddress.FindChar(TEXT(':'), PortIndex)
71   Если (PortIndex != INDEX_NONE)
73     Вызывает IPAddress.LeftInline(PortIndex)
76 Возвращает IPAddress
```

<a id="sym-76212"></a>

## FLiveLinkHubProvider::FLiveLinkHubProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 81 · function

```
FLiveLinkHubProvider::FLiveLinkHubProvider(const TSharedRef<ILiveLinkHubSessionManager> & InSessionManager,const FString & InProviderName)
```

AST · строки 81–107

```
82 Инициализирует — : FLiveLinkProvider(InProviderName, false) , SessionManager(InSessionManager)
85 Вызывает Annotations.Add(FLiveLinkHubMessageAnnotation::ProviderTypeAnnotation, UE::LiveLinkHub::Private::LiveLinkHubProviderType.ToString())
87 Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpoint::Builder(*GetProviderName());
88 Вызывает EndpointBuilder.WithHandler(MakeHandler<FLiveLinkClientInfoMessage>(&FLiveLinkHubProvider::HandleClientInfoMessage))
89 Вызывает EndpointBuilder.WithHandler(MakeHandler<FLiveLinkHubConnectMessage>(&FLiveLinkHubProvider::HandleHubConnectMessage))
90 Вызывает EndpointBuilder.WithHandler(MakeHandler<FLiveLinkHubDisconnectMessage>(&FLiveLinkHubProvider::HandleHubDisconnectMessage))
91 Вызывает EndpointBuilder.WithHandler(MakeHandler<FLiveLinkHubBeaconMessage>(&FLiveLinkHubProvider::HandleBeaconMessage))
93 Вызывает CreateMessageEndpoint(EndpointBuilder)
95 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { const double ValidateConnectionsRate = GetDefault<ULiveLinkSettings>()->MessageBusPingRequestFrequency; if (GEditor) { GEditor->GetTimerManager()->SetTimer(ValidateConnectionsTimer, FTimerDelegate::CreateRaw(this, &FLiveLinkHubProvider::ValidateHubConnections), ValidateConnectionsRate, true); } GetMutableDefault<ULiveLinkHubUserSettings>()->OnFiltersModifiedDelegate.AddRaw(this, &FLiveLinkHubProvider::OnFiltersModified); })
106 Вызывает IModularFeatures::Get().RegisterModularFeature(ILiveLinkHubClientsModel::GetModularFeatureName(), this)
```

<a id="sym-76213"></a>

## FLiveLinkHubProvider::FLiveLinkHubProvider::__anonf1106e610102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 96 · function

```
FLiveLinkHubProvider::FLiveLinkHubProvider::__anonf1106e610102()
```

Лямбда AST · строки 96–104

```
95 Захват лямбды — [this]
97 Объявляет — const double ValidateConnectionsRate = GetDefault<ULiveLinkSettings>()->MessageBusPingRequestFrequency;
98 Если (GEditor)
100   Вызывает GEditor->GetTimerManager()->SetTimer(ValidateConnectionsTimer, FTimerDelegate::CreateRaw(this, &FLiveLinkHubProvider::ValidateHubConnections), ValidateConnectionsRate, true)
103 Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->OnFiltersModifiedDelegate.AddRaw(this, &FLiveLinkHubProvider::OnFiltersModified)
```

<a id="sym-76214"></a>

## FLiveLinkHubProvider::~FLiveLinkHubProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 109 · function

```
FLiveLinkHubProvider::~FLiveLinkHubProvider()
```

AST · строки 109–122

```
111 Если (UObjectInitialized() && !IsEngineExitRequested())
113   Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->OnFiltersModifiedDelegate.RemoveAll(this)
116 Если (GEditor)
118   Вызывает GEditor->GetTimerManager()->ClearTimer(ValidateConnectionsTimer)
121 Вызывает IModularFeatures::Get().UnregisterModularFeature(ILiveLinkHubClientsModel::GetModularFeatureName(), this)
```

<a id="sym-76215"></a>

## FLiveLinkHubProvider::ShouldTransmitToSubject_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 124 · function

```
bool FLiveLinkHubProvider::ShouldTransmitToSubject_AnyThread(FName SubjectName,FMessageAddress Address) const
```

AST · строки 124–138

```
126 Если (!Address.IsValid())
128   Возвращает false
131 Объявляет — FLiveLinkHubClientId ClientId;
133 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
134 Записывает в ClientId значение AddressToIdCache.FindRef(Address)
137 Возвращает ShouldTransmitToClient_AnyThread(ClientId, SubjectName)
```

<a id="sym-76216"></a>

## FLiveLinkHubProvider::UpdateTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 140 · function

```
void FLiveLinkHubProvider::UpdateTimecodeSettings(const FLiveLinkHubTimecodeSettings & InSettings,const FLiveLinkHubClientId & ClientId)
```

Передаёт управление SendTimecodeSettings с аргументами InSettings, ClientId. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает SendTimecodeSettings(InSettings, ClientId)
```

<a id="sym-76217"></a>

## FLiveLinkHubProvider::ResetTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 145 · function

```
void FLiveLinkHubProvider::ResetTimecodeSettings(const FLiveLinkHubClientId & ClientId)
```

Передаёт управление SendTimecodeSettings с аргументами FLiveLinkHubTimecodeSettings{}, ClientId. Сам вызов записан как отдельная инструкция.

AST · строки 145–149

```
148 Вызывает SendTimecodeSettings(FLiveLinkHubTimecodeSettings{}, ClientId)
```

<a id="sym-76218"></a>

## FLiveLinkHubProvider::UpdateCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 151 · function

```
void FLiveLinkHubProvider::UpdateCustomTimeStepSettings(const FLiveLinkHubCustomTimeStepSettings & InSettings,const FLiveLinkHubClientId & ClientId)
```

Передаёт управление SendCustomTimeStepSettings с аргументами InSettings, ClientId. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает SendCustomTimeStepSettings(InSettings, ClientId)
```

<a id="sym-76219"></a>

## FLiveLinkHubProvider::UpdateSourceEvaluationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 156 · function

```
void FLiveLinkHubProvider::UpdateSourceEvaluationMode(ELiveLinkSourceMode Mode,const FLiveLinkHubClientId & ClientId)
```

Передаёт управление SendSourceEvaluationMode с аргументами Mode, ClientId. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает SendSourceEvaluationMode(Mode, ClientId)
```

<a id="sym-76220"></a>

## FLiveLinkHubProvider::ResetCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 161 · function

```
void FLiveLinkHubProvider::ResetCustomTimeStepSettings(const FLiveLinkHubClientId & ClientId)
```

AST · строки 161–168

```
164 Объявляет — FLiveLinkHubCustomTimeStepSettings ResetCustomTimeStepSettings;
165 Записывает в ResetCustomTimeStepSettings.bResetCustomTimeStep значение true
167 Вызывает SendCustomTimeStepSettings(ResetCustomTimeStepSettings, ClientId)
```

<a id="sym-76221"></a>

## FLiveLinkHubProvider::DisconnectAll

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 170 · function

```
void FLiveLinkHubProvider::DisconnectAll()
```

AST · строки 170–184

```
172 Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Provider (%ls): Sending a disconnect message to all DiscoveryV1 clients", *GetEndpointAddress().ToString())
174 Объявляет — TArray<FLiveLinkHubAddressBookEntry> ClientsToDisconnect;
176 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
177 Записывает в ClientsToDisconnect значение AddressBook.FilterByPredicate([](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.bConnected; })
180 Перебор — for (const FLiveLinkHubAddressBookEntry& EntryToDisconnect : ClientsToDisconnect)
182   Вызывает DisconnectClient(EntryToDisconnect)
```

<a id="sym-76222"></a>

## FLiveLinkHubProvider::DisconnectAll::__anonf1106e610202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 177 · function

```
FLiveLinkHubProvider::DisconnectAll::__anonf1106e610202(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Возвращает Entry.bConnected
```

<a id="sym-76223"></a>

## FLiveLinkHubProvider::DisconnectClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 186 · function

```
void FLiveLinkHubProvider::DisconnectClient(const FLiveLinkHubClientId & Client)
```

AST · строки 186–221

```
188 Если (ClientBeingDisconnected == Client)
191   Завершает вызов без значения
194 Объявляет — TOptional<FLiveLinkHubAddressBookEntry> EntryToDisconnect;
196 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
197 Если (FLiveLinkHubAddressBookEntry* FoundEntry = Algo::FindBy(AddressBook, Client, &FLiveLinkHubAddressBookEntry::ClientId))
199   Записывает в EntryToDisconnect значение *FoundEntry
203 Если (EntryToDisconnect)
205   Вызывает DisconnectClient(*EntryToDisconnect)
207 Иначе
210   Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
211   Вызывает ClientsMap.Remove(Client)
213   Цикл — for (auto It = AddressToIdCache.CreateIterator(); It; ++It)
215     Если (It->Value == Client)
217       Вызывает It.RemoveCurrent()
```

<a id="sym-76224"></a>

## FLiveLinkHubProvider::DisconnectClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 223 · function

```
void FLiveLinkHubProvider::DisconnectClient(const FLiveLinkHubAddressBookEntry & EntryToDisconnect)
```

AST · строки 223–251

```
225 Объявляет — FLiveLinkHubDisconnectMessage DisconnectMessage;
226 Записывает в DisconnectMessage.ProviderName значение GetProviderName()
227 Записывает в DisconnectMessage.MachineName значение GetMachineName()
228 Записывает в DisconnectMessage.SourceGuid значение EntryToDisconnect.SourceGuid
231 Объявляет — TOptional<FLiveLinkHubAddressBookEntry> AddressBookEntry;
233 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
234 Если (FLiveLinkHubAddressBookEntry* EntryPtr = AddressBook.FindByPredicate([&EntryToDisconnect](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ClientId == EntryToDisconnect.ClientId; }))
236   Записывает в EntryPtr->bConnected значение false
237   Записывает в EntryPtr->bDisableAutoconnect значение true
238   Записывает в AddressBookEntry значение *EntryPtr
244 Если (AddressBookEntry && AddressBookEntry->DiscoveryProtocolVersion > 1)
247   Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Provider: Sending Disconnect message from %ls to %ls", *GetEndpointAddress().ToString(), *EntryToDisconnect.ControlEndpoint.ToString())
248   Вызывает SendMessage(FMessageEndpoint::MakeMessage<FLiveLinkHubDisconnectMessage>(MoveTemp(DisconnectMessage)), EntryToDisconnect.ControlEndpoint, EMessageFlags::Reliable)
249   Вызывает CloseConnection(EntryToDisconnect.DataEndpoint)
```

<a id="sym-76225"></a>

## FLiveLinkHubProvider::DisconnectClient::__anonf1106e610302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 234 · function

```
FLiveLinkHubProvider::DisconnectClient::__anonf1106e610302(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [&EntryToDisconnect]
234 Возвращает Entry.ClientId == EntryToDisconnect.ClientId
```

<a id="sym-76226"></a>

## FLiveLinkHubProvider::SendTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 253 · function

```
void FLiveLinkHubProvider::SendTimecodeSettings(const FLiveLinkHubTimecodeSettings & InSettings,const FLiveLinkHubClientId & ClientId)
```

AST · строки 253–285

```
255 Если (ClientId.IsValid())
257   Объявляет — FMessageAddress RelevantControlEndpoint;
260   Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
261   Если (const FLiveLinkHubAddressBookEntry* Entry = Algo::FindBy(AddressBook, ClientId, &FLiveLinkHubAddressBookEntry::ClientId))
263     Если (Entry->bConnected)
265       Записывает в RelevantControlEndpoint значение Entry->ControlEndpoint
271   Если (RelevantControlEndpoint.IsValid())
273     Вызывает SendMessage(FMessageEndpoint::MakeMessage<FLiveLinkHubTimecodeSettings>(InSettings), RelevantControlEndpoint, EMessageFlags::Reliable)
275   Иначе
277     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not find address for client %ls.", *ClientId.ToString())
280 Иначе
283   Вызывает SendControlMessageToEnabledClients(FMessageEndpoint::MakeMessage<FLiveLinkHubTimecodeSettings>(InSettings))
```

<a id="sym-76227"></a>

## FLiveLinkHubProvider::SendCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 287 · function

```
void FLiveLinkHubProvider::SendCustomTimeStepSettings(const FLiveLinkHubCustomTimeStepSettings & InSettings,const FLiveLinkHubClientId & ClientId)
```

AST · строки 287–318

```
289 Если (ClientId.IsValid())
291   Объявляет — FMessageAddress RelevantControlEndpoint;
294   Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
295   Если (const FLiveLinkHubAddressBookEntry* Entry = Algo::FindBy(AddressBook, ClientId, &FLiveLinkHubAddressBookEntry::ClientId))
297     Если (Entry->bConnected)
299       Записывает в RelevantControlEndpoint значение Entry->ControlEndpoint
304   Если (RelevantControlEndpoint.IsValid())
306     Вызывает SendMessage(FMessageEndpoint::MakeMessage<FLiveLinkHubCustomTimeStepSettings>(InSettings), RelevantControlEndpoint, EMessageFlags::Reliable)
308   Иначе
310     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not find address for client %ls.", *ClientId.ToString())
313 Иначе
316   Вызывает SendControlMessageToEnabledClients(FMessageEndpoint::MakeMessage<FLiveLinkHubCustomTimeStepSettings>(InSettings), EMessageFlags::Reliable)
```

<a id="sym-76228"></a>

## FLiveLinkHubProvider::SendSourceEvaluationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 320 · function

```
void FLiveLinkHubProvider::SendSourceEvaluationMode(ELiveLinkSourceMode Mode,const FLiveLinkHubClientId & ClientId)
```

AST · строки 320–358

```
322 Если (ClientId.IsValid())
324   Объявляет — FMessageAddress RelevantControlEndpoint;
325   Объявляет — FGuid RelevantSourceGuid;
328   Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
329   Если (const FLiveLinkHubAddressBookEntry* Entry = Algo::FindBy(AddressBook, ClientId, &FLiveLinkHubAddressBookEntry::ClientId))
331     Если (Entry->bConnected)
333       Записывает в RelevantControlEndpoint значение Entry->ControlEndpoint
334       Записывает в RelevantSourceGuid значение Entry->SourceGuid
339   Если (RelevantControlEndpoint.IsValid())
341     Объявляет — FLiveLinkHubSourceEvaluationModeMessage* Payload = FMessageEndpoint::MakeMessage<FLiveLinkHubSourceEvaluationModeMessage>();
342     Записывает в Payload->Mode значение Mode
343     Записывает в Payload->SourceGuid значение RelevantSourceGuid
344     Вызывает SendMessage(Payload, RelevantControlEndpoint, EMessageFlags::Reliable)
346   Иначе
348     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not find address for client %ls.", *ClientId.ToString())
351 Иначе
354   Объявляет — FLiveLinkHubSourceEvaluationModeMessage* Payload = FMessageEndpoint::MakeMessage<FLiveLinkHubSourceEvaluationModeMessage>();
355   Записывает в Payload->Mode значение Mode
356   Вызывает SendControlMessageToEnabledClients(Payload, EMessageFlags::Reliable)
```

<a id="sym-76229"></a>

## FLiveLinkHubProvider::AddRestoredClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 360 · function

```
void FLiveLinkHubProvider::AddRestoredClient(FLiveLinkHubUEClientInfo & RestoredClientInfo)
```

AST · строки 360–422

```
363 Объявляет — bool bMatchedExistingConnection = false;
365 Если (const TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
367   Если (const TSharedPtr<ILiveLinkHubSession> ActiveSession = Manager->GetCurrentSession())
369     Объявляет — TOptional<FLiveLinkHubAddressBookEntry> FoundClient;
372     Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
373     Перебор — for (FLiveLinkHubAddressBookEntry& Entry : AddressBook)
376       Если (Entry.DiscoveryProtocolVersion > 1 && Entry.Hostname == RestoredClientInfo.Hostname && !Entry.bConnected)
378         Записывает в Entry.ClientId значение RestoredClientInfo.Id
379         Записывает в FoundClient значение Entry
380         Выходит из ближайшего цикла или switch — break;
385     Если (FoundClient)
387       Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
388       Записывает в ClientsMap.FindOrAdd(RestoredClientInfo.Id) значение RestoredClientInfo
390       Вызывает SendMessage(MakeLiveLinkHubDiscoveryMessage(), FoundClient->ControlEndpoint, EMessageFlags::Reliable, GetAnnotations())
391       Вызывает UE_LOGF(LogLiveLinkHub, Log, "Restoring connection to client %ls (%ls %ls)", *FoundClient->ClientId.ToString(), *FoundClient->Hostname, *FoundClient->IP)
393     Иначе
396       Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
398       Цикл — for (auto It = ClientsMap.CreateIterator(); It; ++It)
400         Объявляет — FLiveLinkHubUEClientInfo& IteratedClient = It->Value;
401         Если (IteratedClient.Hostname == RestoredClientInfo.Hostname && !ActiveSession->IsClientInSession(It->Key))
403           Записывает в bMatchedExistingConnection значение true
407           Записывает в RestoredClientInfo значение It->Value
408           Выходит из ближайшего цикла или switch — break;
415 Если (!bMatchedExistingConnection)
417   Записывает в ClientsMap.FindOrAdd(RestoredClientInfo.Id) значение RestoredClientInfo
```

<a id="sym-76230"></a>

## FLiveLinkHubProvider::GetClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 424 · function

```
TOptional<FLiveLinkHubUEClientInfo> FLiveLinkHubProvider::GetClientInfo(FLiveLinkHubClientId InClient) const
```

AST · строки 424–434

```
426 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
427 Объявляет — TOptional<FLiveLinkHubUEClientInfo> ClientInfo;
428 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(InClient))
430   Записывает в ClientInfo значение *ClientInfoPtr
433 Возвращает ClientInfo
```

<a id="sym-76231"></a>

## FLiveLinkHubProvider::HandleHubConnectMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 436 · function

```
void FLiveLinkHubProvider::HandleHubConnectMessage(const FLiveLinkHubConnectMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 436–602

```
438 Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Provider: Received connect message from %ls", *Context->GetSender().ToString())
440 Объявляет — const ELiveLinkTopologyMode Mode = FLiveLinkHub::Get()->GetTopologyMode();
441 Если (!GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(Mode, Message.ClientInfo.TopologyMode))
443   Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Provider: Denying connection from %ls since its mode is incompatible with this provider's.", *Context->GetSender().ToString())
444   Объявляет — FLiveLinkHubDisconnectMessage DisconnectMessage{ GetProviderName(), GetMachineName() };
445   Вызывает SendMessage(FMessageEndpoint::MakeMessage<FLiveLinkHubDisconnectMessage>(MoveTemp(DisconnectMessage)), Context->GetSender(), EMessageFlags::Reliable)
446   Вызывает CloseConnection(Context->GetSender())
447   Завершает вызов без значения
450 Объявляет — const FMessageAddress DataEndpoint = Context->GetSender();
452 Объявляет — FLiveLinkConnectMessage ConnectMessage;
453 Записывает в ConnectMessage.LiveLinkVersion значение Message.ClientInfo.LiveLinkVersion
456 Объявляет — FMessageAddress ControlEndpoint;
457 Вызывает FMessageAddress::Parse(Message.ControlEndpoint, ControlEndpoint)
458 Если (!ControlEndpoint.IsValid())
461   Записывает в ControlEndpoint значение DataEndpoint
464 Объявляет — const int32 DiscoveryProtocolVersion = ControlEndpoint != DataEndpoint ? 2 : 1;
466 Вызывает FLiveLinkProvider::HandleConnectMessage(ConnectMessage, Context)
468 Объявляет — TOptional<FLiveLinkHubClientId> UpdatedClient;
470 Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
473 Объявляет — uint8 NumClientsForHost = 0;
474 Цикл — for (auto It = ClientsMap.CreateIterator(); It; ++It)
476   Объявляет — FLiveLinkHubUEClientInfo& IteratedClient = It->Value;
477   Если (IteratedClient.Hostname == Message.ClientInfo.Hostname && IteratedClient.Status == ELiveLinkClientStatus::Disconnected)
479     Операция — NumClientsForHost++
480     Если (NumClientsForHost > 1)
482       Выходит из ближайшего цикла или switch — break;
488 Цикл — for (auto It = ClientsMap.CreateIterator(); It; ++It)
490   Объявляет — FLiveLinkHubUEClientInfo& IteratedClient = It->Value;
492   Объявляет — bool bFindWithMatchingProject = NumClientsForHost > 1;
495   Если (IteratedClient.Status == ELiveLinkClientStatus::Disconnected && IteratedClient.Hostname == Message.ClientInfo.Hostname)
497     Если (!bFindWithMatchingProject || IteratedClient.ProjectName == Message.ClientInfo.ProjectName)
499       Вызывает IteratedClient.UpdateFromInfoMessage(Message.ClientInfo)
500       Записывает в IteratedClient.Id значение It->Key
501       Записывает в IteratedClient.Status значение ELiveLinkClientStatus::Connected
503       Записывает в AddressToIdCache.FindOrAdd(DataEndpoint) значение IteratedClient.Id
505       Записывает в UpdatedClient значение IteratedClient.Id
506       Выходит из ближайшего цикла или switch — break;
512 Если (UpdatedClient)
516   Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
517   Если (FLiveLinkHubAddressBookEntry* Entry = Algo::FindBy(AddressBook, ControlEndpoint, &FLiveLinkHubAddressBookEntry::ControlEndpoint))
519     Записывает в Entry->bConnected значение true
520     Записывает в Entry->ClientId значение *UpdatedClient
524   Вызывает OnClientEventDelegate.Broadcast(*UpdatedClient, EClientEventType::Reestablished)
526 Иначе
531   Объявляет — FLiveLinkHubClientId ClientId;
534   Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
536   Если (FLiveLinkHubAddressBookEntry* Entry = Algo::FindBy(AddressBook, ControlEndpoint, &FLiveLinkHubAddressBookEntry::ControlEndpoint))
538     Записывает в Entry->bConnected значение true
539     Записывает в Entry->SourceGuid значение Message.SourceGuid
540     Записывает в Entry->DataEndpoint значение DataEndpoint
541     Записывает в ClientId значение Entry->ClientId
545   Если (!ClientId.IsValid())
547     Записывает в ClientId значение UpdateAddressBookEntry(ControlEndpoint, DiscoveryProtocolVersion, Message.ClientInfo.TopologyMode, Message.ClientInfo.Hostname, Message.ClientInfo.ProjectName)
549     Если (DiscoveryProtocolVersion > 1)
551       Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Connecting to client %ls with DiscoveryProtocolV2 that wasn't previously discovered.", *ControlEndpoint.ToString())
555   Объявляет — FLiveLinkHubUEClientInfo NewClient{Message.ClientInfo, ClientId };
556   Записывает в NewClient.IPAddress значение LiveLinkHubProviderUtils::GetIPAddress(ControlEndpoint)
558   Записывает в UpdatedClient значение ClientId
561   Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
562   Записывает в AddressToIdCache.FindOrAdd(DataEndpoint) значение ClientId
563   Вызывает ClientsMap.Add(NewClient.Id, MoveTemp(NewClient))
566   Объявляет — const bool bSameHost = Message.ClientInfo.Hostname == GetMachineName();
568   Если (ShouldAutoConnectTo(Message.ClientInfo.Hostname) || DiscoveryProtocolVersion > 1)
571     Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSessionManager = SessionManager, ClientId]() { if (const TSharedPtr<ILiveLinkHubSessionManager> Manager = WeakSessionManager.Pin()) { if (const TSharedPtr<ILiveLinkHubSession> CurrentSession = Manager->GetCurrentSession()) { CurrentSession->AddClient(ClientId); } } })
582   Иначе
585     Вызывает OnClientEventDelegate.Broadcast(ClientId, EClientEventType::Discovered)
590 Если (GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsTimecodeSource)
592   Вызывает SendTimecodeSettings(UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile(), *UpdatedClient)
595 Если (GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsCustomTimeStepSource)
597   Вызывает SendCustomTimeStepSettings(UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile(), *UpdatedClient)
601 Вызывает SendSourceEvaluationMode(GetDefault<ULiveLinkHubTimeAndSyncSettings>()->PreferredClientEvaluationMode, *UpdatedClient)
```

<a id="sym-76232"></a>

## FLiveLinkHubProvider::HandleHubConnectMessage::__anonf1106e610402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 572 · function

```
FLiveLinkHubProvider::HandleHubConnectMessage::__anonf1106e610402()
```

Лямбда AST · строки 572–580

```
571 Захват лямбды — [WeakSessionManager = SessionManager, ClientId]
573 Если (const TSharedPtr<ILiveLinkHubSessionManager> Manager = WeakSessionManager.Pin())
575   Если (const TSharedPtr<ILiveLinkHubSession> CurrentSession = Manager->GetCurrentSession())
577     Вызывает CurrentSession->AddClient(ClientId)
```

<a id="sym-76233"></a>

## FLiveLinkHubProvider::HandleClientInfoMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 604 · function

```
void FLiveLinkHubProvider::HandleClientInfoMessage(const FLiveLinkClientInfoMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 604–644

```
606 Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Provider: Received ClientInfo message from %ls", *Context->GetSender().ToString())
608 Объявляет — FMessageAddress Address = Context->GetSender();
610 Объявляет — FLiveLinkHubClientId ClientId;
612 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
614 Если (const FLiveLinkHubAddressBookEntry* Entry = Algo::FindBy(AddressBook, Context->GetSender(), &FLiveLinkHubAddressBookEntry::ControlEndpoint))
616   Записывает в ClientId значение Entry->ClientId
621 Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
622 Если (FLiveLinkHubUEClientInfo* ClientInfo = ClientsMap.Find(ClientId))
624   Вызывает ClientInfo->UpdateFromInfoMessage(Message)
628 Если (ClientId.IsValid())
630   Если (GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsTimecodeSource)
632     Вызывает SendTimecodeSettings(UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile(), ClientId)
635   Если (GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsCustomTimeStepSource)
637     Вызывает SendCustomTimeStepSettings(UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile(), ClientId)
640   Вызывает SendSourceEvaluationMode(GetDefault<ULiveLinkHubTimeAndSyncSettings>()->PreferredClientEvaluationMode, ClientId)
642   Вызывает OnClientEventDelegate.Broadcast(ClientId, EClientEventType::Modified)
```

<a id="sym-76234"></a>

## FLiveLinkHubProvider::HandleHubDisconnectMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 646 · function

```
void FLiveLinkHubProvider::HandleHubDisconnectMessage(const FLiveLinkHubDisconnectMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 646–681

```
648 Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Provider: Received disconnect message from %ls", *Context->GetSender().ToString())
651 Объявляет — const FMessageAddress Address = Context->GetSender();
653 Объявляет — FLiveLinkHubClientId ClientId;
655 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
656 Если (FLiveLinkHubAddressBookEntry* AddressBookEntry = AddressBook.FindByPredicate([&Address](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ControlEndpoint == Address; }))
658   Записывает в AddressBookEntry->bConnected значение false
662   Записывает в AddressBookEntry->bDisableAutoconnect значение true
663   Записывает в ClientId значение AddressBookEntry->ClientId
667 Если (!ClientId.IsValid())
669   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Attempting to disconnect client %ls with empty client id.", *Address.ToString())
670   Завершает вызов без значения
674 Если (TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
678   Объявляет — TGuardValue<TOptional<FLiveLinkHubClientId>> DisconnectingClient(ClientBeingDisconnected, ClientId);
679   Вызывает Manager->GetCurrentSession()->RemoveClient(ClientId)
```

<a id="sym-76235"></a>

## FLiveLinkHubProvider::HandleHubDisconnectMessage::__anonf1106e610502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 656 · function

```
FLiveLinkHubProvider::HandleHubDisconnectMessage::__anonf1106e610502(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 656–656

```
656 Захват лямбды — [&Address]
656 Возвращает Entry.ControlEndpoint == Address
```

<a id="sym-76236"></a>

## FLiveLinkHubProvider::ShouldTransmitToClient_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 683 · function

```
bool FLiveLinkHubProvider::ShouldTransmitToClient_AnyThread(const FLiveLinkHubClientId & ClientId,FLiveLinkSubjectName SubjectName) const
```

AST · строки 683–708

```
685 Если (!IsSubjectEnabled(ClientId, SubjectName))
687   Возвращает false
690 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
691 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(ClientId))
693   Если (const TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
695     Если (!ClientInfoPtr->bEnabled)
697       Возвращает false
700     Если (const TSharedPtr<ILiveLinkHubSession> CurrentSession = Manager->GetCurrentSession())
702       Возвращает CurrentSession->IsClientInSession(ClientInfoPtr->Id)
707 Возвращает false
```

<a id="sym-76237"></a>

## FLiveLinkHubProvider::ConnectToAllDiscoveredClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 710 · function

```
void FLiveLinkHubProvider::ConnectToAllDiscoveredClients()
```

AST · строки 710–725

```
712 Объявляет — TArray<FMessageAddress> CompatibleClients;
715 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
716 Вызывает Algo::TransformIf(AddressBook, CompatibleClients, [](const FLiveLinkHubAddressBookEntry& Entry) { return GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(FLiveLinkHub::Get()->GetTopologyMode(), Entry.TopologyMode); }, [](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ControlEndpoint; })
722 Вызывает Publish(MakeLiveLinkHubDiscoveryMessage(), GetAnnotations())
724 Вызывает SendMessage(MakeLiveLinkHubDiscoveryMessage(), CompatibleClients, EMessageFlags::Reliable, GetAnnotations())
```

<a id="sym-76238"></a>

## FLiveLinkHubProvider::ConnectToAllDiscoveredClients::__anonf1106e610602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 717 · function

```
FLiveLinkHubProvider::ConnectToAllDiscoveredClients::__anonf1106e610602(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — []
717 Возвращает GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(FLiveLinkHub::Get()->GetTopologyMode(), Entry.TopologyMode)
```

<a id="sym-76239"></a>

## FLiveLinkHubProvider::ConnectToAllDiscoveredClients::__anonf1106e610702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 718 · function

```
FLiveLinkHubProvider::ConnectToAllDiscoveredClients::__anonf1106e610702(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — []
718 Возвращает Entry.ControlEndpoint
```

<a id="sym-76240"></a>

## FLiveLinkHubProvider::OnConnectionsClosed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 727 · function

```
void FLiveLinkHubProvider::OnConnectionsClosed(const TArray<FMessageAddress> & ClosedAddresses)
```

AST · строки 727–743

```
729 Вызывает CloseConnections(ClosedAddresses)
731 Перебор — for (FMessageAddress TrackedAddress : ClosedAddresses)
733   Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
734   Если (FLiveLinkHubClientId* ClientId = AddressToIdCache.Find(TrackedAddress))
738     Вызывает ClientsMap.Remove(*ClientId)
741   Вызывает AddressToIdCache.Remove(TrackedAddress)
```

<a id="sym-76241"></a>

## FLiveLinkHubProvider::CloseConnections

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 745 · function

```
void FLiveLinkHubProvider::CloseConnections(const TArray<FMessageAddress> & ClosedAddresses)
```

AST · строки 745–784

```
748 Объявляет — TArray<FLiveLinkHubClientId> Notifications;
749 Объявляет — TArray<FMessageAddress> AddressesToRemove;
751 Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
753 Перебор — for (FMessageAddress TrackedAddress : ClosedAddresses)
755   Объявляет — FLiveLinkHubClientId ClientId = AddressToIdCache.FindRef(TrackedAddress);
756   Если (FLiveLinkHubUEClientInfo* FoundInfo = ClientsMap.Find(ClientId))
758     Записывает в FoundInfo->Status значение ELiveLinkClientStatus::Disconnected
759     Вызывает AddressesToRemove.Add(TrackedAddress)
760     Вызывает Notifications.Add(ClientId)
766 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
767 Перебор — for (const FMessageAddress& Address : AddressesToRemove)
769   Цикл — for (auto It = AddressBook.CreateIterator(); It; ++It)
771     Если (It->DiscoveryProtocolVersion < 2 && It->ControlEndpoint == Address)
774       Вызывает It.RemoveCurrent()
780 Перебор — for (const FLiveLinkHubClientId& Client : Notifications)
782   Вызывает OnClientEventDelegate.Broadcast(Client, EClientEventType::Disconnected)
```

<a id="sym-76242"></a>

## FLiveLinkHubProvider::ValidateHubConnections

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 786 · function

```
void FLiveLinkHubProvider::ValidateHubConnections()
```

AST · строки 786–826

```
788 Вызывает ValidateConnections()
790 Объявляет — const double MessageBusTimeout = GetDefault<ULiveLinkSettings>()->GetMessageBusTimeBeforeRemovingDeadSource();
793 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
794 Цикл — for (auto It = AddressBook.CreateIterator(); It; ++It)
796   Если (!It->bConnected)
798     Если (FPlatformTime::Seconds() - It->LastBeaconTimestamp > MessageBusTimeout)
800       Если (It->DiscoveryProtocolVersion > 1)
803         Вызывает It.RemoveCurrent()
806     Иначе
808       Если (!It->bDisableAutoconnect && (!It->bSentDiscoveryRequest || FPlatformTime::Seconds() - It->LastDiscoveryRequestTimestamp > 1))
811         Записывает в It->LastDiscoveryRequestTimestamp значение FPlatformTime::Seconds()
813         Если (ShouldAutoConnectTo(It->Hostname, It->IP, It->ProjectName) && (GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(FLiveLinkHub::Get()->GetTopologyMode(), It->TopologyMode)))
816           Записывает в It->bSentDiscoveryRequest значение true
818           Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Sending Hub Connection request to %ls", *It->Hostname)
819           Вызывает SendMessage(MakeLiveLinkHubDiscoveryMessage(), It->ControlEndpoint, EMessageFlags::Reliable, GetAnnotations())
```

<a id="sym-76243"></a>

## FLiveLinkHubProvider::AddressToClientId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 828 · function

```
FLiveLinkHubClientId FLiveLinkHubProvider::AddressToClientId(const FMessageAddress & Address) const
```

AST · строки 828–841

```
830 Объявляет — FLiveLinkHubClientId ClientId;
831 Если (const FLiveLinkHubClientId* FoundId = AddressToIdCache.Find(Address))
833   Записывает в ClientId значение *FoundId
835 Иначе
837   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not find a client for address %ls.", *Address.ToString())
840 Возвращает ClientId
```

<a id="sym-76244"></a>

## FLiveLinkHubProvider::GetSessionClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 843 · function

```
TArray<FLiveLinkHubClientId> FLiveLinkHubProvider::GetSessionClients() const
```

AST · строки 843–856

```
845 Объявляет — TArray<FLiveLinkHubClientId> SessionClients;
847 Если (const TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
849   Если (const TSharedPtr<ILiveLinkHubSession> CurrentSession = Manager->GetCurrentSession())
851     Записывает в SessionClients значение CurrentSession->GetSessionClients()
855 Возвращает SessionClients
```

<a id="sym-76245"></a>

## FLiveLinkHubProvider::GetAnnotations

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 858 · function

```
TMap<FName,FString> FLiveLinkHubProvider::GetAnnotations() const
```

AST · строки 858–878

```
860 Объявляет — TMap<FName, FString> AnnotationsCopy = Annotations;
863 Объявляет — const FString AutoConnectValue = StaticEnum<ELiveLinkHubAutoConnectMode>()->GetNameStringByValue(static_cast<int64>(GetDefault<ULiveLinkHubUserSettings>()->GetAutoConnectMode()));
864 Вызывает AnnotationsCopy.Add(FLiveLinkHubMessageAnnotation::AutoConnectModeAnnotation, AutoConnectValue)
867 Вызывает AnnotationsCopy.Add(FLiveLinkHubMessageAnnotation::IdAnnotation, FLiveLinkHub::Get()->GetId().ToString())
870 Объявляет — const ELiveLinkTopologyMode Mode = FLiveLinkHub::Get()->GetTopologyMode();
871 Объявляет — FString TopopologyMode = StaticEnum<ELiveLinkTopologyMode>()->GetNameStringByValue(static_cast<int64>(Mode));
872 Вызывает AnnotationsCopy.Add(FLiveLinkMessageAnnotation::TopologyModeAnnotation, MoveTemp(TopopologyMode))
874 Объявляет — TMap<FName, FString> BaseAnnotations = FLiveLinkProvider::GetAnnotations();
875 Вызывает BaseAnnotations.Append(AnnotationsCopy)
877 Возвращает BaseAnnotations
```

<a id="sym-76246"></a>

## FLiveLinkHubProvider::GetDiscoveredClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 880 · function

```
TArray<FLiveLinkHubClientId> FLiveLinkHubProvider::GetDiscoveredClients() const
```

AST · строки 880–910

```
882 Объявляет — TArray<FLiveLinkHubClientId> DiscoveredClients;
885 Объявляет — auto CanTransmitTo = [](const FLiveLinkHubAddressBookEntry& Entry) { if (Entry.bConnected) { return false; } if (Entry.DiscoveryProtocolVersion > 1) { return GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(FLiveLinkHub::Get()->GetTopologyMode(), Entry.TopologyMode); } else { // Previous version of the protocol was relying on the client to greenlight the connection. return true; } };
903 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
904 Вызывает Algo::TransformIf(AddressBook, DiscoveredClients, CanTransmitTo, [](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ClientId; })
909 Возвращает DiscoveredClients
```

<a id="sym-76247"></a>

## FLiveLinkHubProvider::GetDiscoveredClients::__anonf1106e610802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 886 · function

```
FLiveLinkHubProvider::GetDiscoveredClients::__anonf1106e610802(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 886–901

```
885 Захват лямбды — []
887 Если (Entry.bConnected)
889   Возвращает false
892 Если (Entry.DiscoveryProtocolVersion > 1)
894   Возвращает GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(FLiveLinkHub::Get()->GetTopologyMode(), Entry.TopologyMode)
896 Иначе
899   Возвращает true
```

<a id="sym-76248"></a>

## FLiveLinkHubProvider::GetDiscoveredClients::__anonf1106e610902

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 906 · function

```
FLiveLinkHubProvider::GetDiscoveredClients::__anonf1106e610902(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 906–906

```
906 Захват лямбды — []
906 Возвращает Entry.ClientId
```

<a id="sym-76249"></a>

## FLiveLinkHubProvider::GetDiscoveredClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 912 · function

```
TOptional<FLiveLinkHubDiscoveredClientInfo> FLiveLinkHubProvider::GetDiscoveredClientInfo(FLiveLinkHubClientId InClientId) const
```

AST · строки 912–935

```
914 Объявляет — UE::TReadScopeLock Locker(AddressBookLock);
916 Объявляет — TOptional<FLiveLinkHubDiscoveredClientInfo> ClientInfo;
918 Перебор — for (const FLiveLinkHubAddressBookEntry& Entry : AddressBook)
920   Если (Entry.ClientId == InClientId)
922     Записывает в ClientInfo значение FLiveLinkHubDiscoveredClientInfo{}
924     Записывает в ClientInfo->Hostname значение Entry.Hostname
925     Записывает в ClientInfo->IP значение Entry.IP
926     Записывает в ClientInfo->LevelName значение Entry.LevelName
927     Записывает в ClientInfo->ProjectName значение Entry.ProjectName
928     Записывает в ClientInfo->TopologyMode значение Entry.TopologyMode
930     Выходит из ближайшего цикла или switch — break;
934 Возвращает ClientInfo
```

<a id="sym-76250"></a>

## FLiveLinkHubProvider::GetClientDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 937 · function

```
FText FLiveLinkHubProvider::GetClientDisplayName(FLiveLinkHubClientId InId) const
```

AST · строки 937–967

```
939 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
940 Объявляет — FText DisplayName;
942 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(InId))
944   Если (ClientInfoPtr->TopologyMode == ELiveLinkTopologyMode::Hub)
946     Записывает в DisplayName значение FText::FromString(ClientInfoPtr->LiveLinkInstanceName)
948   Иначе
950     Записывает в DisplayName значение FText::FromString(FString::Format(TEXT("{0}"), { *ClientInfoPtr->Hostname }))
953 Иначе
955   Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
956   Если (const FLiveLinkHubAddressBookEntry* Entry = AddressBook.FindByPredicate([InId](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ClientId == InId; }))
958     Записывает в DisplayName значение FText::FromString(FString::Format(TEXT("{0}"), { *Entry->Hostname }))
960   Иначе
962     Записывает в DisplayName значение LOCTEXT("InvalidClientLabel", "Invalid Client")
966 Возвращает DisplayName
```

<a id="sym-76251"></a>

## FLiveLinkHubProvider::GetClientDisplayName::__anonf1106e610a02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 956 · function

```
FLiveLinkHubProvider::GetClientDisplayName::__anonf1106e610a02(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 956–956

```
956 Захват лямбды — [InId]
956 Возвращает Entry.ClientId == InId
```

<a id="sym-76252"></a>

## FLiveLinkHubProvider::GetClientStatus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 969 · function

```
FText FLiveLinkHubProvider::GetClientStatus(FLiveLinkHubClientId Client) const
```

AST · строки 969–978

```
971 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
972 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(Client))
974   Возвращает StaticEnum<ELiveLinkClientStatus>()->GetDisplayNameTextByValue(static_cast<int64>(ClientInfoPtr->Status))
977 Возвращает LOCTEXT("InvalidStatus", "Disconnected")
```

<a id="sym-76253"></a>

## FLiveLinkHubProvider::IsClientEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 980 · function

```
bool FLiveLinkHubProvider::IsClientEnabled(FLiveLinkHubClientId Client) const
```

AST · строки 980–988

```
982 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
983 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(Client))
985   Возвращает ClientInfoPtr->bEnabled
987 Возвращает false
```

<a id="sym-76254"></a>

## FLiveLinkHubProvider::IsClientConnected

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 990 · function

```
bool FLiveLinkHubProvider::IsClientConnected(FLiveLinkHubClientId Client) const
```

AST · строки 990–998

```
992 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
993 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(Client))
995   Возвращает ClientInfoPtr->Status == ELiveLinkClientStatus::Connected
997 Возвращает false
```

<a id="sym-76255"></a>

## FLiveLinkHubProvider::ConnectTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1000 · function

```
void FLiveLinkHubProvider::ConnectTo(FLiveLinkHubClientId Client)
```

AST · строки 1000–1039

```
1002 Объявляет — FLiveLinkHubAddressBookEntry Entry;
1005 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
1007 Объявляет — int32 EntryIndex = AddressBook.IndexOfByPredicate([Client](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ClientId == Client; });
1008 Если (EntryIndex == INDEX_NONE)
1010   Завершает вызов без значения
1013 Записывает в Entry значение AddressBook[EntryIndex]
1015 Если (Entry.DiscoveryProtocolVersion < 2)
1018   Записывает в AddressBook[EntryIndex].bConnected значение true
1022 Если (Entry.DiscoveryProtocolVersion < 2)
1024   Если (TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
1026     Если (TSharedPtr<ILiveLinkHubSession> CurrentSession = Manager->GetCurrentSession())
1028       Вызывает CurrentSession->AddClient(Client)
1032 Иначе
1035   Объявляет — TMap<FName, FString> ExplicitAnnotations = GetAnnotations();
1036   Вызывает ExplicitAnnotations.Add(FLiveLinkHubMessageAnnotation::ExplicitConnectAnnotation, TEXT("true"))
1037   Вызывает SendMessage(MakeLiveLinkHubDiscoveryMessage(), Entry.ControlEndpoint, EMessageFlags::Reliable, MoveTemp(ExplicitAnnotations))
```

<a id="sym-76256"></a>

## FLiveLinkHubProvider::ConnectTo::__anonf1106e610b02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1007 · function

```
FLiveLinkHubProvider::ConnectTo::__anonf1106e610b02(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 1007–1007

```
1007 Захват лямбды — [Client]
1007 Возвращает Entry.ClientId == Client
```

<a id="sym-76257"></a>

## FLiveLinkHubProvider::SetClientEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1041 · function

```
void FLiveLinkHubProvider::SetClientEnabled(FLiveLinkHubClientId Client,bool bInEnable)
```

AST · строки 1041–1084

```
1044 Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
1045 Если (FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(Client))
1047   Записывает в ClientInfoPtr->bEnabled значение bInEnable
1051 Если (const TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
1053   Если (GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsTimecodeSource)
1055     Если (bInEnable)
1058       Вызывает SendTimecodeSettings(UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile(), Client)
1060     Иначе
1063       Вызывает ResetTimecodeSettings(Client)
1067   Если (GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsCustomTimeStepSource)
1069     Если (bInEnable)
1071       Вызывает SendCustomTimeStepSettings(UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile(), Client)
1073     Иначе
1075       Вызывает ResetCustomTimeStepSettings(Client)
1079   Если (bInEnable)
1081     Вызывает SendSourceEvaluationMode(GetDefault<ULiveLinkHubTimeAndSyncSettings>()->PreferredClientEvaluationMode, Client)
```

<a id="sym-76258"></a>

## FLiveLinkHubProvider::IsSubjectEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1086 · function

```
bool FLiveLinkHubProvider::IsSubjectEnabled(FLiveLinkHubClientId Client,FName SubjectName) const
```

AST · строки 1086–1094

```
1088 Объявляет — UE::TReadScopeLock Locker(ClientsMapLock);
1089 Если (const FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(Client))
1091   Возвращает !ClientInfoPtr->DisabledSubjects.Contains(SubjectName)
1093 Возвращает false
```

<a id="sym-76259"></a>

## FLiveLinkHubProvider::SetSubjectEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1096 · function

```
void FLiveLinkHubProvider::SetSubjectEnabled(FLiveLinkHubClientId Client,FName SubjectName,bool bInEnable)
```

AST · строки 1096–1110

```
1098 Объявляет — UE::TWriteScopeLock Locker(ClientsMapLock);
1099 Если (FLiveLinkHubUEClientInfo* ClientInfoPtr = ClientsMap.Find(Client))
1101   Если (bInEnable)
1103     Вызывает ClientInfoPtr->DisabledSubjects.Remove(SubjectName)
1105   Иначе
1107     Вызывает ClientInfoPtr->DisabledSubjects.Add(SubjectName)
```

<a id="sym-76260"></a>

## FLiveLinkHubProvider::RequestAuxiliaryChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1112 · function

```
void FLiveLinkHubProvider::RequestAuxiliaryChannel(FLiveLinkHubClientId InClientId,FMessageEndpoint & InAuxEndpoint,UScriptStruct * InRequestTypeInfo,FLiveLinkHubAuxChannelRequestMessage & InRequest)
```

AST · строки 1112–1147

```
1119 Если (!InClientId.IsValid())
1121   Вызывает UE_LOGFMT(LogLiveLinkHub, Warning, "RequestAuxiliaryChannel: Invalid client ID.")
1122   Завершает вызов без значения
1125 Объявляет — FMessageAddress RelevantControlEndpoint;
1128 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
1129 Перебор — for (const FLiveLinkHubAddressBookEntry& Entry : AddressBook)
1131   Если (Entry.bConnected && Entry.ClientId == InClientId)
1133     Записывает в RelevantControlEndpoint значение Entry.ControlEndpoint
1134     Выходит из ближайшего цикла или switch — break;
1139 Если (RelevantControlEndpoint.IsValid())
1141   Вызывает InAuxEndpoint.Send(&InRequest, InRequestTypeInfo, EMessageFlags::Reliable, {}, nullptr, { RelevantControlEndpoint }, FTimespan::Zero(), FDateTime::MaxValue())
1143 Иначе
1145   Вызывает UE_LOGFMT(LogLiveLinkHub, Warning, "Could not find address for client {ClientId}.", InClientId.ToString())
```

<a id="sym-76261"></a>

## FLiveLinkHubProvider::UpdateAddressBookEntry

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1149 · function

```
FLiveLinkHubClientId FLiveLinkHubProvider::UpdateAddressBookEntry(const FMessageAddress & ControlEndpointAddress,int32 DiscoveryProtocolVersion,ELiveLinkTopologyMode TopologyMode,const FString & Hostname,const FString & ProjectName,const FString & LevelName)
```

AST · строки 1149–1247

```
1151 Объявляет — TOptional<FLiveLinkHubAddressBookEntry> ReadOnlyEntry;
1153 Объявляет — FLiveLinkHubClientId ClientId;
1156 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
1158 Если (FLiveLinkHubAddressBookEntry* Entry = AddressBook.FindByPredicate([Address = ControlEndpointAddress](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ControlEndpoint == Address; }))
1160   Записывает в ClientId значение Entry->ClientId
1161   Записывает в Entry->LastBeaconTimestamp значение FPlatformTime::Seconds()
1162   Записывает в Entry->TopologyMode значение TopologyMode
1165   Если (Entry->IP.IsEmpty())
1167     Объявляет — FString IP = LiveLinkHubProviderUtils::GetIPAddress(ControlEndpointAddress);
1168     Если (!IP.IsEmpty())
1170       Записывает в Entry->IP значение MoveTemp(IP)
1174   Если (!ProjectName.IsEmpty() && Entry->ProjectName != ProjectName)
1176     Записывает в Entry->ProjectName значение ProjectName
1179   Если (!LevelName.IsEmpty() && Entry->LevelName != LevelName)
1181     Записывает в Entry->LevelName значение LevelName
1184   Записывает в ReadOnlyEntry значение *Entry
1188 Если (ReadOnlyEntry)
1190   Объявляет — bool bModifiedClientsMap = false;
1192   Объявляет — UE::TWriteScopeLock Lock(ClientsMapLock);
1195   Если (FLiveLinkHubUEClientInfo* Info = ClientsMap.Find(ReadOnlyEntry->ClientId); Info && Info->IPAddress != ReadOnlyEntry->IP)
1197     Если (Info->IPAddress != ReadOnlyEntry->IP)
1199       Записывает в Info->IPAddress значение ReadOnlyEntry->IP
1200       Записывает в bModifiedClientsMap значение true
1202     Если (Info->ProjectName != ReadOnlyEntry->ProjectName && !ReadOnlyEntry->ProjectName.IsEmpty())
1204       Записывает в Info->ProjectName значение ReadOnlyEntry->ProjectName
1205       Записывает в bModifiedClientsMap значение true
1210   Если (bModifiedClientsMap)
1213     Вызывает OnClientEventDelegate.Broadcast(ReadOnlyEntry->ClientId, EClientEventType::Modified)
1216 Иначе
1218   Объявляет — FLiveLinkHubAddressBookEntry NewEntry = { .ControlEndpoint = ControlEndpointAddress, .DataEndpoint = DiscoveryProtocolVersion < 2 ? ControlEndpointAddress : FMessageAddress{}, .SourceGuid = FGuid{}, .TopologyMode = TopologyMode, .IP = LiveLinkHubProviderUtils::GetIPAddress(ControlEndpointAddress), .Hostname = Hostname, .ProjectName = ProjectName, .LevelName = LevelName, .LastBeaconTimestamp = FPlatformTime::Seconds(), .DiscoveryProtocolVersion = DiscoveryProtocolVersion };
1233   Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
1234   Вызывает AddressBook.Add(NewEntry)
1237   Записывает в ClientId значение NewEntry.ClientId
1239   Если (DiscoveryProtocolVersion > 1)
1242     Вызывает OnClientEventDelegate.Broadcast(NewEntry.ClientId, EClientEventType::Discovered)
1246 Возвращает ClientId
```

<a id="sym-76262"></a>

## FLiveLinkHubProvider::UpdateAddressBookEntry::__anonf1106e610c02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1158 · function

```
FLiveLinkHubProvider::UpdateAddressBookEntry::__anonf1106e610c02(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 1158–1158

```
1158 Захват лямбды — [Address = ControlEndpointAddress]
1158 Возвращает Entry.ControlEndpoint == Address
```

<a id="sym-76263"></a>

## FLiveLinkHubProvider::MakeLiveLinkHubDiscoveryMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1249 · function

```
FLiveLinkHubDiscoveryMessage * FLiveLinkHubProvider::MakeLiveLinkHubDiscoveryMessage() const
```

AST · строки 1249–1252

```
1251 Возвращает FMessageEndpoint::MakeMessage<FLiveLinkHubDiscoveryMessage>(GetProviderName(), FLiveLinkHub::Get()->GetTopologyMode(), FLiveLinkHub::Get()->GetId())
```

<a id="sym-76264"></a>

## FLiveLinkHubProvider::HandleBeaconMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1254 · function

```
void FLiveLinkHubProvider::HandleBeaconMessage(const FLiveLinkHubBeaconMessage & Message,const TSharedRef<class IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1254–1263

```
1257 Если (Message.InstanceId != FApp::GetInstanceId())
1260   Объявляет — constexpr int32 DiscoveryProtocolVersion = 2;
1261   Вызывает UpdateAddressBookEntry(Context->GetSender(), DiscoveryProtocolVersion, Message.TopologyMode, Message.Hostname, Message.ProjectName, Message.LevelName)
```

<a id="sym-76265"></a>

## FLiveLinkHubProvider::ShouldAutoConnectTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1265 · function

```
bool FLiveLinkHubProvider::ShouldAutoConnectTo(const FString & RemoteHostname,const FString & IP,const FString & ProjectName) const
```

AST · строки 1265–1318

```
1267 Объявляет — const ELiveLinkHubAutoConnectMode AutoConnectClients = GetDefault<ULiveLinkHubUserSettings>()->GetAutoConnectMode();
1268 Если (AutoConnectClients == ELiveLinkHubAutoConnectMode::Disabled)
1270   Возвращает false
1273 Если (AutoConnectClients == ELiveLinkHubAutoConnectMode::LocalOnly)
1276   Возвращает RemoteHostname == GetMachineName()
1279 Объявляет — FLiveLinkHubClientFilterPreset Preset = GetMutableDefault<ULiveLinkHubUserSettings>()->GetClientFiltersData_AnyThread();
1281 Объявляет — bool bIncluded = false;
1282 Объявляет — bool bHasAtLeastOneIncludeFilter = false;
1284 Перебор — for (const FLiveLinkHubClientTextFilter& Filter : Preset.Filters)
1286   Обновляет bHasAtLeastOneIncludeFilter операцией |= с Filter.Behavior == ELiveLinkHubClientFilterBehavior::Include && (!Filter.Text.IsEmpty() || !Filter.Project.IsEmpty())
1288   Объявляет — const FString* StringToCompare = Filter.Type == ELiveLinkHubClientFilterType::IP ? &IP : &RemoteHostname;
1290   Если (StringToCompare->MatchesWildcard(Filter.Text) || (Filter.Text.IsEmpty() && !Filter.Project.IsEmpty()))
1292     Объявляет — const bool MatchesProject = Filter.Project.IsEmpty() || Filter.Project == TEXT("*") || ProjectName.MatchesWildcard(Filter.Project);
1294     Если (MatchesProject)
1296       Если (Filter.Behavior == ELiveLinkHubClientFilterBehavior::Include)
1299         Записывает в bIncluded значение true
1301       Иначе
1304         Возвращает false
1311 Если (bIncluded)
1313   Возвращает true
1317 Возвращает !bHasAtLeastOneIncludeFilter
```

<a id="sym-76266"></a>

## FLiveLinkHubProvider::OnMessageBusNotification

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1320 · function

```
void FLiveLinkHubProvider::OnMessageBusNotification(const FMessageBusNotification & Notification)
```

AST · строки 1320–1342

```
1322 Если (Notification.NotificationType == EMessageBusNotification::Unregistered)
1324   Объявляет — TArray<FLiveLinkHubClientId> RemovedClients;
1326   Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
1328   Цикл — for (auto EntryIt = AddressBook.CreateIterator(); EntryIt; ++EntryIt)
1330     Если (EntryIt->ControlEndpoint == Notification.RegistrationAddress)
1332       Вызывает RemovedClients.Add(EntryIt->ClientId)
1333       Вызывает EntryIt.RemoveCurrent()
1337   Перебор — for (const FLiveLinkHubClientId& ClientId : RemovedClients)
1339     Вызывает OnClientEventDelegate.Broadcast(ClientId, EClientEventType::Disconnected)
```

<a id="sym-76267"></a>

## FLiveLinkHubProvider::OnFiltersModified

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.cpp, строка 1344 · function

```
void FLiveLinkHubProvider::OnFiltersModified()
```

AST · строки 1344–1390

```
1346 Объявляет — TSet<FLiveLinkHubClientId> ClientsToConnect;
1347 Объявляет — TSet<FLiveLinkHubClientId> ClientsToDisconnect;
1350 Объявляет — UE::TWriteScopeLock Lock(AddressBookLock);
1351 Цикл — for (auto EntryIt = AddressBook.CreateIterator(); EntryIt; ++EntryIt)
1353   Объявляет — const bool bShouldConnectResult = ShouldAutoConnectTo(EntryIt->Hostname, EntryIt->IP, EntryIt->ProjectName) && GetDefault<ULiveLinkHubMessagingSettings>()->CanTransmitTo(FLiveLinkHub::Get()->GetTopologyMode(), EntryIt->TopologyMode);
1356   Если (EntryIt->bConnected)
1358     Если (!bShouldConnectResult)
1360       Вызывает ClientsToDisconnect.Add(EntryIt->ClientId)
1363   Иначе
1363     Если (bShouldConnectResult)
1365       Вызывает ClientsToConnect.Add(EntryIt->ClientId)
1370 Цикл — for (auto EntryIt = AddressBook.CreateIterator(); EntryIt; ++EntryIt)
1372   Если (ClientsToConnect.Contains(EntryIt->ClientId))
1374     Записывает в EntryIt->bSentDiscoveryRequest значение true
1375     Записывает в EntryIt->bDisableAutoconnect значение false
1377     Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Sending Hub Connection request to %ls", *EntryIt->Hostname)
1378     Вызывает SendMessage(MakeLiveLinkHubDiscoveryMessage(), EntryIt->ControlEndpoint, EMessageFlags::Reliable, GetAnnotations())
1383 Если (TSharedPtr<ILiveLinkHubSessionManager> Manager = SessionManager.Pin())
1385   Перебор — for (const FLiveLinkHubClientId& ClientId : ClientsToDisconnect)
1387     Вызывает Manager->GetCurrentSession()->RemoveClient(ClientId)
```

<a id="sym-76268"></a>

## FLiveLinkHubProvider::MakeHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 74 · function

```
TSharedRef<TGameThreadMessageHandler<MessageType,FLiveLinkHubProvider>> FLiveLinkHubProvider::MakeHandler(typename TGameThreadMessageHandler<MessageType,FLiveLinkHubProvider>::FuncType Func)
```

AST · строки 74–77

```
76 Возвращает MakeShared<TGameThreadMessageHandler<MessageType, FLiveLinkHubProvider>>(this, Func)
```

<a id="sym-76269"></a>

## FLiveLinkHubProvider::FLiveLinkHubProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 79 · prototype

```
FLiveLinkHubProvider::FLiveLinkHubProvider(const TSharedRef<ILiveLinkHubSessionManager> & InSessionManager,const FString & ProviderName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76212)

<a id="sym-76270"></a>

## FLiveLinkHubProvider::ShouldTransmitToSubject_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 84 · prototype

```
bool FLiveLinkHubProvider::ShouldTransmitToSubject_AnyThread(FName SubjectName,FMessageAddress Address) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76215)

Комментарий исходника

```
~ Begin LiveLinkProvider interface
```

<a id="sym-76271"></a>

## FLiveLinkHubProvider::GetClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 85 · prototype

```
TOptional<FLiveLinkHubUEClientInfo> FLiveLinkHubProvider::GetClientInfo(FLiveLinkHubClientId InClient) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76230)

<a id="sym-76272"></a>

## FLiveLinkHubProvider::OnMessageBusNotification

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 86 · prototype

```
void FLiveLinkHubProvider::OnMessageBusNotification(const FMessageBusNotification & Notification)
```

[Разбор связанной реализации](symbols-0077.md#sym-76266)

<a id="sym-76273"></a>

## FLiveLinkHubProvider::AddRestoredClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 92 · prototype

```
void FLiveLinkHubProvider::AddRestoredClient(FLiveLinkHubUEClientInfo & InOutRestoredClientInfo)
```

[Разбор связанной реализации](symbols-0077.md#sym-76229)

Комментарий исходника

```
Restore a client, calling this will modify the client ID if it matches an existing connection.
```

<a id="sym-76274"></a>

## FLiveLinkHubProvider::GetClientsMap

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 95 · function

```
const TMap<FLiveLinkHubClientId,FLiveLinkHubUEClientInfo> & FLiveLinkHubProvider::GetClientsMap() const
```

Границы Ctags · строки 95–95

```
95 Возвращает ClientsMap
```

<a id="sym-76275"></a>

## FLiveLinkHubProvider::UpdateTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 101 · prototype

```
void FLiveLinkHubProvider::UpdateTimecodeSettings(const FLiveLinkHubTimecodeSettings & InSettings,const FLiveLinkHubClientId & ClientId=FLiveLinkHubClientId{})
```

[Разбор связанной реализации](symbols-0077.md#sym-76216)

Комментарий исходника

```
Timecode settings that should be shared to connected editors. 
@Note If ClientId is not provided or invalid, the message will be broadcast to all connected clients.
```

<a id="sym-76276"></a>

## FLiveLinkHubProvider::ResetTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 107 · prototype

```
void FLiveLinkHubProvider::ResetTimecodeSettings(const FLiveLinkHubClientId & ClientId=FLiveLinkHubClientId{})
```

[Разбор связанной реализации](symbols-0077.md#sym-76217)

Комментарий исходника

```
Reset timecode settings for all connected clients. 
@Note If ClientId is not provided or invalid, the message will be broadcast to all connected clients.
```

<a id="sym-76277"></a>

## FLiveLinkHubProvider::UpdateCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 110 · prototype

```
void FLiveLinkHubProvider::UpdateCustomTimeStepSettings(const FLiveLinkHubCustomTimeStepSettings & InSettings,const FLiveLinkHubClientId & ClientId=FLiveLinkHubClientId{})
```

[Разбор связанной реализации](symbols-0077.md#sym-76218)

Комментарий исходника

```
Frame Lock settings that should be shared to connected editors.
```

<a id="sym-76278"></a>

## FLiveLinkHubProvider::ResetCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 116 · prototype

```
void FLiveLinkHubProvider::ResetCustomTimeStepSettings(const FLiveLinkHubClientId & ClientId=FLiveLinkHubClientId{})
```

[Разбор связанной реализации](symbols-0077.md#sym-76220)

Комментарий исходника

```
Reset Frame Lock settings on connected editors.
@Note If ClientId is not provided or invalid, the message will be broadcast to all connected clients.
```

<a id="sym-76279"></a>

## FLiveLinkHubProvider::UpdateSourceEvaluationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 122 · prototype

```
void FLiveLinkHubProvider::UpdateSourceEvaluationMode(ELiveLinkSourceMode Mode,const FLiveLinkHubClientId & ClientId=FLiveLinkHubClientId{})
```

[Разбор связанной реализации](symbols-0077.md#sym-76219)

Комментарий исходника

```
Push the hub's preferred evaluation mode to connected Editor clients, overwriting their hub source's local Mode.
@Note If ClientId is not provided or invalid, the message will be broadcast to all connected clients.
```

<a id="sym-76280"></a>

## FLiveLinkHubProvider::ConnectToAllDiscoveredClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 125 · prototype

```
void FLiveLinkHubProvider::ConnectToAllDiscoveredClients()
```

[Разбор связанной реализации](symbols-0077.md#sym-76237)

Комментарий исходника

```
Connect to all instances in the address book that are compatible with the host's topology mode.
```

<a id="sym-76281"></a>

## FLiveLinkHubProvider::DisconnectAll

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 130 · prototype

```
void FLiveLinkHubProvider::DisconnectAll()
```

[Разбор связанной реализации](symbols-0077.md#sym-76221)

Комментарий исходника

```
Send a disconnect message to all connected clients.
```

<a id="sym-76282"></a>

## FLiveLinkHubProvider::DisconnectClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 135 · prototype

```
void FLiveLinkHubProvider::DisconnectClient(const FLiveLinkHubClientId & ClientId)
```

[Разбор связанной реализации](symbols-0077.md#sym-76223)

Комментарий исходника

```
Send a disconnect message to a single client.
```

<a id="sym-76283"></a>

## FLiveLinkHubProvider::HandleHubConnectMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 139 · prototype

```
void FLiveLinkHubProvider::HandleHubConnectMessage(const FLiveLinkHubConnectMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0077.md#sym-76231)

Комментарий исходника

```
Handle a connection message resulting from a livelink hub message bus source connecting to this provider.
```

<a id="sym-76284"></a>

## FLiveLinkHubProvider::HandleClientInfoMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 142 · prototype

```
void FLiveLinkHubProvider::HandleClientInfoMessage(const FLiveLinkClientInfoMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0077.md#sym-76233)

Комментарий исходника

```
Handle a client info message being received. Happens when new information about a client is received (ie. Client has changed map)
```

<a id="sym-76285"></a>

## FLiveLinkHubProvider::HandleHubDisconnectMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 145 · prototype

```
void FLiveLinkHubProvider::HandleHubDisconnectMessage(const FLiveLinkHubDisconnectMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0077.md#sym-76234)

Комментарий исходника

```
Handle a client (UE or Hub) sending a disconnect request.
```

<a id="sym-76286"></a>

## FLiveLinkHubProvider::SendTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 148 · prototype

```
void FLiveLinkHubProvider::SendTimecodeSettings(const FLiveLinkHubTimecodeSettings & InSettings,const FLiveLinkHubClientId & ClientId)
```

[Разбор связанной реализации](symbols-0077.md#sym-76226)

Комментарий исходника

```
Send timecode settings to connected UE Clients.
```

<a id="sym-76287"></a>

## FLiveLinkHubProvider::SendCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 151 · prototype

```
void FLiveLinkHubProvider::SendCustomTimeStepSettings(const FLiveLinkHubCustomTimeStepSettings & InSettings,const FLiveLinkHubClientId & ClientId)
```

[Разбор связанной реализации](symbols-0077.md#sym-76227)

Комментарий исходника

```
Send CustomTimeStep settings to connected UE Clients.
```

<a id="sym-76288"></a>

## FLiveLinkHubProvider::SendSourceEvaluationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 154 · prototype

```
void FLiveLinkHubProvider::SendSourceEvaluationMode(ELiveLinkSourceMode Mode,const FLiveLinkHubClientId & ClientId)
```

[Разбор связанной реализации](symbols-0077.md#sym-76228)

Комментарий исходника

```
Send a source evaluation mode override to connected UE Clients.
```

<a id="sym-76289"></a>

## FLiveLinkHubProvider::SendControlMessageToEnabledClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 158 · function

```
void FLiveLinkHubProvider::SendControlMessageToEnabledClients(MessageType * Message,EMessageFlags Flags=EMessageFlags::None)
```

AST · строки 158–170

```
160 Объявляет — TArray<FMessageAddress> ValidClientAddresses;
163 Объявляет — UE::TReadScopeLock Lock(AddressBookLock);
164 Вызывает Algo::TransformIf(AddressBook, ValidClientAddresses, [this](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.bConnected && ShouldTransmitToClient_AnyThread(Entry.ClientId); }, [](const FLiveLinkHubAddressBookEntry& Entry) { return Entry.ControlEndpoint; })
169 Вызывает SendMessage(Message, ValidClientAddresses, Flags)
```

<a id="sym-76290"></a>

## FLiveLinkHubProvider::SendControlMessageToEnabledClients::__anon3ec08b460102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 165 · function

```
FLiveLinkHubProvider::SendControlMessageToEnabledClients::__anon3ec08b460102(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [this]
165 Возвращает Entry.bConnected && ShouldTransmitToClient_AnyThread(Entry.ClientId)
```

<a id="sym-76291"></a>

## FLiveLinkHubProvider::SendControlMessageToEnabledClients::__anon3ec08b460202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 166 · function

```
FLiveLinkHubProvider::SendControlMessageToEnabledClients::__anon3ec08b460202(const FLiveLinkHubAddressBookEntry& Entry)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает Entry.ControlEndpoint
```

<a id="sym-76292"></a>

## FLiveLinkHubProvider::ShouldTransmitToClient_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 176 · prototype

```
bool FLiveLinkHubProvider::ShouldTransmitToClient_AnyThread(const FLiveLinkHubClientId & ClientId,FLiveLinkSubjectName SubjectName=FLiveLinkSubjectName{}) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76236)

Комментарий исходника

```
Whether a message should be transmitted to a particular client.
You can specify a SubjectName if you want to know if the session allows transmitting to that subject as well.
```

<a id="sym-76293"></a>

## FLiveLinkHubProvider::CloseConnections

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 178 · prototype

```
void FLiveLinkHubProvider::CloseConnections(const TArray<FMessageAddress> & ClosedAddresses)
```

[Разбор связанной реализации](symbols-0077.md#sym-76241)

<a id="sym-76294"></a>

## FLiveLinkHubProvider::ValidateHubConnections

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 181 · prototype

```
void FLiveLinkHubProvider::ValidateHubConnections()
```

[Разбор связанной реализации](symbols-0077.md#sym-76242)

Комментарий исходника

```
Validate connections and entries in the address book.
```

<a id="sym-76295"></a>

## FLiveLinkHubProvider::AddressToClientId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 187 · prototype

```
FLiveLinkHubClientId FLiveLinkHubProvider::AddressToClientId(const FMessageAddress & Address) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76243)

Комментарий исходника

```
Get the client id that corresponds to this address from our cache. 
May return an invalid ID if the address is not in the cache (ie. If client is disconnecting))
```

<a id="sym-76296"></a>

## FLiveLinkHubProvider::DisconnectClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 190 · prototype

```
void FLiveLinkHubProvider::DisconnectClient(const FLiveLinkHubAddressBookEntry & EntryToDisconnect)
```

[Разбор связанной реализации](symbols-0077.md#sym-76224)

Комментарий исходника

```
Disconnect client based on its entry in the address book.
```

<a id="sym-76297"></a>

## FLiveLinkHubProvider::HandleBeaconMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 193 · prototype

```
void FLiveLinkHubProvider::HandleBeaconMessage(const FLiveLinkHubBeaconMessage & Message,const TSharedRef<class IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0077.md#sym-76264)

Комментарий исходника

```
Handle beacon message to add this entry to our discovered clients. Beacons are sent after a pong message with the discovery request annotation is sent.
```

<a id="sym-76298"></a>

## FLiveLinkHubProvider::ShouldAutoConnectTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 196 · prototype

```
bool FLiveLinkHubProvider::ShouldAutoConnectTo(const FString & RemoteHostname,const FString & IP=FString (),const FString & ProjectName=FString ()) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76265)

Комментарий исходника

```
Returns whether we should automatically connect to this client based on our settings.
```

<a id="sym-76299"></a>

## FLiveLinkHubProvider::UpdateAddressBookEntry

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 202 · prototype

```
FLiveLinkHubClientId FLiveLinkHubProvider::UpdateAddressBookEntry(const FMessageAddress & ControlEndpointAddress,int32 DiscoveryProtocolVersion,ELiveLinkTopologyMode TopologyMode=ELiveLinkTopologyMode::UnrealClient,const FString & Hostname=FString (),const FString & ProjectName=FString (),const FString & LevelName=FString ())
```

[Разбор связанной реализации](symbols-0077.md#sym-76261)

Комментарий исходника

```
Update (or creates if needed) an entry for this address.
@return the client ID.
```

<a id="sym-76300"></a>

## FLiveLinkHubProvider::MakeLiveLinkHubDiscoveryMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 205 · prototype

```
FLiveLinkHubDiscoveryMessage * FLiveLinkHubProvider::MakeLiveLinkHubDiscoveryMessage() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76263)

Комментарий исходника

```
Utility method that constructs a discovery message.
```

<a id="sym-76301"></a>

## FLiveLinkHubProvider::OnFiltersModified

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 208 · prototype

```
void FLiveLinkHubProvider::OnFiltersModified()
```

[Разбор связанной реализации](symbols-0077.md#sym-76267)

Комментарий исходника

```
Invoked when the user modifies the auto-connect filtering options.
```

<a id="sym-76302"></a>

## FLiveLinkHubProvider::ConnectToClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 214 · prototype

```
void FLiveLinkHubProvider::ConnectToClients(const TArray<FLiveLinkHubClientId> & DiscoveredClientIds)
```

Комментарий исходника

```
Connect to a set of clients.
@Note The clients must have been discovered before invoking this for the connection message to be sent.
```

<a id="sym-76303"></a>

## FLiveLinkHubProvider::OnConnectionsClosed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 218 · prototype

```
void FLiveLinkHubProvider::OnConnectionsClosed(const TArray<FMessageAddress> & ClosedAddresses)
```

[Разбор связанной реализации](symbols-0077.md#sym-76240)

Комментарий исходника

```
~ Begin ILiveLinkHubClientsModel interface
```

<a id="sym-76304"></a>

## FLiveLinkHubProvider::GetSessionClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 219 · prototype

```
TArray<FLiveLinkHubClientId> FLiveLinkHubProvider::GetSessionClients() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76244)

<a id="sym-76305"></a>

## FLiveLinkHubProvider::GetAnnotations

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 220 · prototype

```
TMap<FName,FString> FLiveLinkHubProvider::GetAnnotations() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76245)

<a id="sym-76306"></a>

## FLiveLinkHubProvider::GetDiscoveredClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 221 · prototype

```
TArray<FLiveLinkHubClientId> FLiveLinkHubProvider::GetDiscoveredClients() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76246)

<a id="sym-76307"></a>

## FLiveLinkHubProvider::GetDiscoveredClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 222 · prototype

```
TOptional<FLiveLinkHubDiscoveredClientInfo> FLiveLinkHubProvider::GetDiscoveredClientInfo(FLiveLinkHubClientId InClientId) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76249)

<a id="sym-76308"></a>

## FLiveLinkHubProvider::GetClientDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 223 · prototype

```
FText FLiveLinkHubProvider::GetClientDisplayName(FLiveLinkHubClientId InAddress) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76250)

<a id="sym-76309"></a>

## FLiveLinkHubProvider::OnClientEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 224 · function

```
FOnClientEvent & FLiveLinkHubProvider::OnClientEvent()
```

Границы Ctags · строки 224–227

```
226 Возвращает OnClientEventDelegate
```

<a id="sym-76310"></a>

## FLiveLinkHubProvider::GetClientStatus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 228 · prototype

```
FText FLiveLinkHubProvider::GetClientStatus(FLiveLinkHubClientId Client) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76252)

<a id="sym-76311"></a>

## FLiveLinkHubProvider::IsClientEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 229 · prototype

```
bool FLiveLinkHubProvider::IsClientEnabled(FLiveLinkHubClientId Client) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76253)

<a id="sym-76312"></a>

## FLiveLinkHubProvider::IsClientConnected

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 230 · prototype

```
bool FLiveLinkHubProvider::IsClientConnected(FLiveLinkHubClientId Client) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76254)

<a id="sym-76313"></a>

## FLiveLinkHubProvider::ConnectTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 231 · prototype

```
void FLiveLinkHubProvider::ConnectTo(FLiveLinkHubClientId Client)
```

[Разбор связанной реализации](symbols-0077.md#sym-76255)

<a id="sym-76314"></a>

## FLiveLinkHubProvider::SetClientEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 232 · prototype

```
void FLiveLinkHubProvider::SetClientEnabled(FLiveLinkHubClientId Client,bool bInEnable)
```

[Разбор связанной реализации](symbols-0077.md#sym-76257)

<a id="sym-76315"></a>

## FLiveLinkHubProvider::IsSubjectEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 233 · prototype

```
bool FLiveLinkHubProvider::IsSubjectEnabled(FLiveLinkHubClientId Client,FName SubjectName) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76258)

<a id="sym-76316"></a>

## FLiveLinkHubProvider::SetSubjectEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 234 · prototype

```
void FLiveLinkHubProvider::SetSubjectEnabled(FLiveLinkHubClientId Client,FName SubjectName,bool bInEnable)
```

[Разбор связанной реализации](symbols-0077.md#sym-76259)

<a id="sym-76317"></a>

## FLiveLinkHubProvider::RequestAuxiliaryChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubProvider.h, строка 235 · prototype

```
void FLiveLinkHubProvider::RequestAuxiliaryChannel(FLiveLinkHubClientId InClientId,FMessageEndpoint & InAuxEndpoint,UScriptStruct * InRequestTypeInfo,FLiveLinkHubAuxChannelRequestMessage & InRequest)
```

[Разбор связанной реализации](symbols-0077.md#sym-76260)

<a id="sym-76318"></a>

## FLiveLinkHubUEClientInfo::FLiveLinkHubUEClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubUEClientInfo.h, строка 17 · prototype

```
FLiveLinkHubUEClientInfo::FLiveLinkHubUEClientInfo()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76319"></a>

## FLiveLinkHubUEClientInfo::FLiveLinkHubUEClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubUEClientInfo.h, строка 19 · function

```
FLiveLinkHubUEClientInfo::FLiveLinkHubUEClientInfo(const FLiveLinkClientInfoMessage & InClientInfo,FLiveLinkHubClientId InClientId=FLiveLinkHubClientId::NewId ())
```

AST · строки 19–30

```
20 Инициализирует — : Id(InClientId) , LongName(InClientInfo.LongName) , Status(InClientInfo.Status) , IPAddress(TEXT("192.168.0.1 (Placeholder)")) , Hostname(InClientInfo.Hostname) , ProjectName(InClientInfo.ProjectName) , CurrentLevel(InClientInfo.CurrentLevel) , LiveLinkInstanceName(InClientInfo.LiveLinkInstanceName) , TopologyMode(InClientInfo.TopologyMode)
29 Пустое тело функции.
```

<a id="sym-76320"></a>

## FLiveLinkHubUEClientInfo::UpdateFromInfoMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/LiveLinkHubUEClientInfo.h, строка 32 · function

```
void FLiveLinkHubUEClientInfo::UpdateFromInfoMessage(const FLiveLinkClientInfoMessage & InClientInfo)
```

AST · строки 32–40

```
34 Записывает в LongName значение InClientInfo.LongName
35 Записывает в Status значение InClientInfo.Status
36 Записывает в IPAddress значение TEXT("192.168.0.1 (Placeholder)")
37 Записывает в Hostname значение InClientInfo.Hostname
38 Записывает в ProjectName значение InClientInfo.ProjectName
39 Записывает в CurrentLevel значение InClientInfo.CurrentLevel
```

<a id="sym-76321"></a>

## SLiveLinkHubClientFilters::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientFilters.h, строка 14 · function

```
SLiveLinkHubClientFilters::SLATE_BEGIN_ARGS(SLiveLinkHubClientFilters)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-76322"></a>

## SLiveLinkHubClientFilters::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientFilters.h, строка 15 · function

```
SLiveLinkHubClientFilters::SLATE_END_ARGS()
```

Границы Ctags · строки 15–23

```
19 Операция — ChildSlot [ CreatePropertyEditor() ]
```

<a id="sym-76323"></a>

## SLiveLinkHubClientFilters::CreatePropertyEditor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientFilters.h, строка 26 · function

```
TSharedRef<SWidget> SLiveLinkHubClientFilters::CreatePropertyEditor()
```

AST · строки 26–46

```
28 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
30 Объявляет — FDetailsViewArgs DetailsViewArgs;
31 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
32 Записывает в DetailsViewArgs.bLockable значение false
33 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
34 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
35 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
36 Записывает в DetailsViewArgs.bShowOptions значение false
37 Записывает в DetailsViewArgs.bAllowSearch значение false
38 Записывает в DetailsViewArgs.ColumnWidth значение 0.8f
40 Объявляет — TSharedRef<IDetailsView> DetailView = PropertyEditorModule.CreateDetailView( DetailsViewArgs );
41 Вызывает DetailView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SLiveLinkHubClientFilters::ShouldDisplayProperty))
42 Вызывает DetailView->SetObject(GetMutableDefault<ULiveLinkHubUserSettings>())
43 Вызывает DetailView->SetRootExpansionStates(true, true)
45 Возвращает DetailView
```

<a id="sym-76324"></a>

## SLiveLinkHubClientFilters::ShouldDisplayProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientFilters.h, строка 49 · function

```
bool SLiveLinkHubClientFilters::ShouldDisplayProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 49–65

```
51 Объявляет — static const FLazyName CategoryName = TEXT("Category");
52 Объявляет — static const FString FiltersCategory = TEXT("Filters");
53 Если (InPropertyAndParent.Property.GetMetaData(CategoryName) == FiltersCategory)
55   Возвращает true
57 Если (!InPropertyAndParent.ParentProperties.IsEmpty())
59   Если (InPropertyAndParent.ParentProperties.Last()->GetMetaData(CategoryName) == FiltersCategory)
61     Возвращает true
64 Возвращает false
```

<a id="sym-76325"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 46 · prototype

```
DECLARE_DELEGATE_OneParam(FOnClientSelected,FLiveLinkHubClientId)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClientSelected,FLiveLinkHubClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-76326"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 47 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDiscoveredClientPicked,FLiveLinkHubClientId)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDiscoveredClientPicked,FLiveLinkHubClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-76327"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRemoveClientFromSession,FLiveLinkHubClientId)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRemoveClientFromSession,FLiveLinkHubClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-76328"></a>

## LiveLinkHubClientsViewUtils::GetAutoConnectIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 69 · function

```
FSlateIcon LiveLinkHubClientsViewUtils::GetAutoConnectIcon(ELiveLinkHubAutoConnectMode Mode)
```

AST · строки 69–91

```
71 Объявляет — FName IconName;
73 Выбор ветви — switch (Mode)
75   Ветка ELiveLinkHubAutoConnectMode::Disabled
76     Записывает в IconName значение ClientsView::DisabledIconName
77     Выходит из ближайшего цикла или switch — break;
79   Ветка ELiveLinkHubAutoConnectMode::All
80     Записывает в IconName значение ClientsView::GlobalIconName
81     Выходит из ближайшего цикла или switch — break;
83   Ветка ELiveLinkHubAutoConnectMode::LocalOnly
84     Записывает в IconName значение ClientsView::LocalOnlyIconName
85     Выходит из ближайшего цикла или switch — break;
86   Ветка default
87     Вызывает checkNoEntry()
90 Возвращает FSlateIcon("LiveLinkStyle", IconName)
```

<a id="sym-76329"></a>

## FClientTreeViewItem::FClientTreeViewItem

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 97 · function

```
FClientTreeViewItem::FClientTreeViewItem(FLiveLinkHubClientId InClientId,TSharedRef<ILiveLinkHubClientsModel> InClientsModel)
```

AST · строки 97–101

```
98 Инициализирует — : ClientId(MoveTemp(InClientId)) , ClientsModel(MoveTemp(InClientsModel))
100 Пустое тело функции.
```

<a id="sym-76330"></a>

## FClientTreeViewItem::~FClientTreeViewItem

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 103 · prototype

```
FClientTreeViewItem::~FClientTreeViewItem()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76331"></a>

## FClientTreeViewItem::GetSubjectKey

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 106 · function

```
const FLiveLinkSubjectKey & FClientTreeViewItem::GetSubjectKey() const
```

Границы Ctags · строки 106–110

```
108 Объявляет — static const FLiveLinkSubjectKey InvalidSubjectKey;
109 Возвращает InvalidSubjectKey
```

<a id="sym-76332"></a>

## FClientTreeViewItem::IsEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 116 · prototype

```
bool FClientTreeViewItem::IsEnabled() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76333"></a>

## FClientTreeViewItem::IsReadOnly

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 119 · prototype

```
bool FClientTreeViewItem::IsReadOnly() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76334"></a>

## FClientTreeViewItem::SetEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 125 · prototype

```
void FClientTreeViewItem::SetEnabled(bool bInEnabled)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76335"></a>

## FClientTreeViewItem::GetStatusText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 128 · prototype

```
FText FClientTreeViewItem::GetStatusText() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76336"></a>

## FClientTreeViewItem::GetFilterText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 131 · function

```
void FClientTreeViewItem::GetFilterText(TArray<FString> & OutStrings) const
```

AST · строки 131–134

```
133 Вызывает OutStrings.Add(Name.ToString())
```

<a id="sym-76337"></a>

## FClientTreeViewItem::GetLevelName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 137 · function

```
FText FClientTreeViewItem::GetLevelName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FText::GetEmpty()
```

<a id="sym-76338"></a>

## FClientTreeViewClientItem::FClientTreeViewClientItem

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 158 · function

```
FClientTreeViewClientItem::FClientTreeViewClientItem(FLiveLinkHubClientId InClientId,TSharedRef<ILiveLinkHubClientsModel> InClientsModel)
```

AST · строки 158–165

```
159 Инициализирует — : FClientTreeViewItem(MoveTemp(InClientId), MoveTemp(InClientsModel))
161 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientModelPtr = ClientsModel.Pin())
163   Записывает в Name значение ClientModelPtr->GetClientDisplayName(ClientId)
```

<a id="sym-76339"></a>

## FClientTreeViewClientItem::IsEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 167 · function

```
bool FClientTreeViewClientItem::IsEnabled() const
```

AST · строки 167–174

```
169 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
171   Возвращает ClientsModelPtr->IsClientEnabled(ClientId)
173 Возвращает false
```

<a id="sym-76340"></a>

## FClientTreeViewClientItem::IsReadOnly

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 176 · function

```
bool FClientTreeViewClientItem::IsReadOnly() const
```

AST · строки 176–184

```
178 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
180   Возвращает !ClientsModelPtr->IsClientConnected(ClientId)
183 Возвращает true
```

<a id="sym-76341"></a>

## FClientTreeViewClientItem::SetEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 186 · function

```
void FClientTreeViewClientItem::SetEnabled(bool bInEnabled)
```

AST · строки 186–192

```
188 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
190   Вызывает ClientsModelPtr->SetClientEnabled(ClientId, bInEnabled)
```

<a id="sym-76342"></a>

## FClientTreeViewClientItem::GetStatusText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 194 · function

```
FText FClientTreeViewClientItem::GetStatusText() const
```

AST · строки 194–202

```
196 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
198   Возвращает ClientsModelPtr->GetClientStatus(ClientId)
201 Возвращает LOCTEXT("InvalidStatus", "Disconnected")
```

<a id="sym-76343"></a>

## FClientTreeViewClientItem::GetLevelName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 204 · function

```
FText FClientTreeViewClientItem::GetLevelName() const
```

AST · строки 204–214

```
206 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
208   Если (TOptional<FLiveLinkHubUEClientInfo> Info = ClientsModelPtr->GetClientInfo(ClientId))
210     Возвращает FText::FromString(Info->CurrentLevel)
213 Возвращает FText::GetEmpty()
```

<a id="sym-76344"></a>

## FClientTreeViewSubjectItem::FClientTreeViewSubjectItem

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 221 · function

```
FClientTreeViewSubjectItem::FClientTreeViewSubjectItem(FLiveLinkHubClientId InClientId,FLiveLinkSubjectKey InLiveLinkSubjectKey,TSharedRef<ILiveLinkHubClientsModel> InClientsModel)
```

AST · строки 221–227

```
222 Инициализирует — : FClientTreeViewItem(MoveTemp(InClientId), MoveTemp(InClientsModel)) , LiveLinkSubjectKey(MoveTemp(InLiveLinkSubjectKey))
225 Объявляет — const FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
226 Записывает в Name значение FText::Format(LOCTEXT("SubjectName", "{0} - {1}"), FText::FromName(LiveLinkSubjectKey.SubjectName), LiveLinkClient.GetSourceType(LiveLinkSubjectKey.Source))
```

<a id="sym-76345"></a>

## FClientTreeViewSubjectItem::GetSubjectKey

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 230 · function

```
const FLiveLinkSubjectKey & FClientTreeViewSubjectItem::GetSubjectKey() const
```

Границы Ctags · строки 230–233

```
232 Возвращает LiveLinkSubjectKey
```

<a id="sym-76346"></a>

## FClientTreeViewSubjectItem::IsEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 235 · function

```
bool FClientTreeViewSubjectItem::IsEnabled() const
```

AST · строки 235–243

```
237 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
239   Объявляет — FLiveLinkClient& LiveLinkClient = static_cast<FLiveLinkClient&>(IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
240   Возвращает ClientsModelPtr->IsSubjectEnabled(ClientId, LiveLinkClient.GetRebroadcastName(LiveLinkSubjectKey))
242 Возвращает false
```

<a id="sym-76347"></a>

## FClientTreeViewSubjectItem::IsReadOnly

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 245 · function

```
bool FClientTreeViewSubjectItem::IsReadOnly() const
```

AST · строки 245–253

```
247 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
249   Возвращает !ClientsModelPtr->IsClientEnabled(ClientId) || !ClientsModelPtr->IsClientConnected(ClientId)
252 Возвращает false
```

<a id="sym-76348"></a>

## FClientTreeViewSubjectItem::SetEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 255 · function

```
void FClientTreeViewSubjectItem::SetEnabled(bool bInEnabled)
```

AST · строки 255–262

```
257 Если (const TSharedPtr<ILiveLinkHubClientsModel> ClientsModelPtr = ClientsModel.Pin())
259   Объявляет — FLiveLinkClient& LiveLinkClient = static_cast<FLiveLinkClient&>(IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
260   Вызывает ClientsModelPtr->SetSubjectEnabled(ClientId, LiveLinkClient.GetRebroadcastName(LiveLinkSubjectKey), bInEnabled)
```

<a id="sym-76349"></a>

## FClientTreeViewSubjectItem::GetStatusText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 264 · function

```
FText FClientTreeViewSubjectItem::GetStatusText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FText::GetEmpty()
```

<a id="sym-76350"></a>

## SLiveLinkHubDiscoveredClientRow::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 279 · function

```
SLiveLinkHubDiscoveredClientRow::SLATE_BEGIN_ARGS(SLiveLinkHubDiscoveredClientRow)
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-76351"></a>

## SLiveLinkHubDiscoveredClientRow::SLATE_ARGUMENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 281 · function

```
SLiveLinkHubDiscoveredClientRow::SLATE_ARGUMENT(TSharedPtr<FLiveLinkHubClientId>,Item)
```

Границы Ctags · строки 281–301

```
286 Если (InArgs._Item)
288   Объявляет — TOptional<FLiveLinkHubDiscoveredClientInfo> Info = InClientsModel->GetDiscoveredClientInfo(*InArgs._Item);
289   Если (ensure(Info))
291     Записывает в DiscoveredClientInfo значение *Info
295 Вызывает SMultiColumnTableRow<TSharedPtr<FLiveLinkHubClientId>>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .Padding(FMargin(5.0f, 7.0f)), InOwnerTableView )
```

<a id="sym-76352"></a>

## SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 304 · function

```
TSharedRef<SWidget> SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 304–333

```
306 Если (ColumnName == ClientsView::TopologyModeColumnId)
309   Возвращает SNullWidget::NullWidget
311 Иначе
311   Если (ColumnName == ClientsView::HostnameColumnId)
313     Возвращает SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(DiscoveredClientInfo.Hostname); })
316   Иначе
316     Если (ColumnName == ClientsView::IPColumnId)
318       Возвращает SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(DiscoveredClientInfo.IP); })
321     Иначе
321       Если (ColumnName == ClientsView::ProjectNameColumnId)
323         Возвращает SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(DiscoveredClientInfo.ProjectName); })
326       Иначе
326         Если (ColumnName == ClientsView::LevelNameColumnId)
328           Возвращает SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(DiscoveredClientInfo.LevelName); })
332 Возвращает SNullWidget::NullWidget
```

<a id="sym-76353"></a>

## SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 314 · function

```
SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0102()
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [this]
314 Возвращает FText::FromString(DiscoveredClientInfo.Hostname)
```

<a id="sym-76354"></a>

## SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 319 · function

```
SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0202()
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [this]
319 Возвращает FText::FromString(DiscoveredClientInfo.IP)
```

<a id="sym-76355"></a>

## SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 324 · function

```
SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0302()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — [this]
324 Возвращает FText::FromString(DiscoveredClientInfo.ProjectName)
```

<a id="sym-76356"></a>

## SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 329 · function

```
SLiveLinkHubDiscoveredClientRow::GenerateWidgetForColumn::__anon9926227b0402()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [this]
329 Возвращает FText::FromString(DiscoveredClientInfo.LevelName)
```

<a id="sym-76357"></a>

## SLiveLinkHubClientsRow::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 345 · function

```
SLiveLinkHubClientsRow::SLATE_BEGIN_ARGS(SLiveLinkHubClientsRow)
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-76358"></a>

## SLiveLinkHubClientsRow::SLATE_ARGUMENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 347 · function

```
SLiveLinkHubClientsRow::SLATE_ARGUMENT(TSharedPtr<FClientTreeViewItem>,Item)
```

Границы Ctags · строки 347–360

```
352 Записывает в TreeItem значение InArgs._Item
354 Вызывает SMultiColumnTableRow<TSharedPtr<FClientTreeViewItem>>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .Padding(1.0f), InOwnerTableView )
```

<a id="sym-76359"></a>

## SLiveLinkHubClientsRow::GenerateWidgetForColumn

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 363 · function

```
TSharedRef<SWidget> SLiveLinkHubClientsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 363–401

```
365 Если (ColumnName == ClientsView::NameColumnId)
367   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .ToolTipText(TreeItem->Name) .Text(TreeItem->Name) ]
382 Иначе
382   Если (ColumnName == ClientsView::LevelNameColumnId)
384     Возвращает SNew(STextBlock) .Text(this, &SLiveLinkHubClientsRow::GetLevelName)
387   Иначе
387     Если (ColumnName == ClientsView::StatusColumnId)
389       Возвращает SNew(STextBlock) .Text(this, &SLiveLinkHubClientsRow::GetStatusText)
392     Иначе
392       Если (ColumnName == ClientsView::EnabledIconColumnId)
394         Возвращает SNew(SCheckBox) .IsChecked(MakeAttributeSP(this, &SLiveLinkHubClientsRow::IsItemEnabled)) .IsEnabled(this, &SLiveLinkHubClientsRow::IsCheckboxEnabled) .OnCheckStateChanged(this, &SLiveLinkHubClientsRow::OnEnabledCheckboxChange)
400 Возвращает SNullWidget::NullWidget
```

<a id="sym-76360"></a>

## SLiveLinkHubClientsRow::IsCheckboxEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 406 · function

```
bool SLiveLinkHubClientsRow::IsCheckboxEnabled() const
```

AST · строки 406–409

```
408 Возвращает !TreeItem->IsReadOnly()
```

<a id="sym-76361"></a>

## SLiveLinkHubClientsRow::IsItemEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 412 · function

```
ECheckBoxState SLiveLinkHubClientsRow::IsItemEnabled() const
```

AST · строки 412–415

```
414 Возвращает TreeItem->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-76362"></a>

## SLiveLinkHubClientsRow::OnEnabledCheckboxChange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 418 · function

```
void SLiveLinkHubClientsRow::OnEnabledCheckboxChange(ECheckBoxState State) const
```

Передаёт управление TreeItem->SetEnabled с аргументами State == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает TreeItem->SetEnabled(State == ECheckBoxState::Checked)
```

<a id="sym-76363"></a>

## SLiveLinkHubClientsRow::GetStatusText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 424 · function

```
FText SLiveLinkHubClientsRow::GetStatusText() const
```

Возвращает результат TreeItem->GetStatusText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает TreeItem->GetStatusText()
```

<a id="sym-76364"></a>

## SLiveLinkHubClientsRow::GetLevelName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 429 · function

```
FText SLiveLinkHubClientsRow::GetLevelName() const
```

Возвращает результат TreeItem->GetLevelName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает TreeItem->GetLevelName()
```

<a id="sym-76365"></a>

## SLiveLinkHubClientsView::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 445 · function

```
SLiveLinkHubClientsView::SLATE_BEGIN_ARGS(SLiveLinkHubClientsView)
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-76366"></a>

## SLiveLinkHubClientsView::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 454 · function

```
void SLiveLinkHubClientsView::Construct(const FArguments & InArgs,TSharedRef<ILiveLinkHubClientsModel> InClientsModel)
```

AST · строки 454–555

```
456 Записывает в OnClientSelectedDelegate значение InArgs._OnClientSelected
457 Записывает в OnDiscoveredClientPickedDelegate значение InArgs._OnDiscoveredClientPicked
458 Записывает в OnRemoveClientFromSessionDelegate значение InArgs._OnRemoveClientFromSession
460 Записывает в ClientsModel значение MoveTemp(InClientsModel)
462 Вызывает ClientsModel->OnClientEvent().AddSP(this, &SLiveLinkHubClientsView::OnClientEvent)
464 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
465 Вызывает LiveLinkHubModule.GetSessionManager()->OnClientAddedToSession().AddSP(this, &SLiveLinkHubClientsView::OnClientAddedToSession)
466 Вызывает LiveLinkHubModule.GetSessionManager()->OnClientRemovedFromSession().AddSP(this, &SLiveLinkHubClientsView::OnClientRemovedFromSession)
467 Вызывает LiveLinkHubModule.GetSessionManager()->OnActiveSessionChanged().AddSP(this, &SLiveLinkHubClientsView::OnActiveSessionChanged)
469 Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
470 Вызывает LiveLinkClient.OnLiveLinkSubjectAdded().AddSP(this, &SLiveLinkHubClientsView::OnSubjectAdded_AnyThread)
471 Вызывает LiveLinkClient.OnLiveLinkSubjectRemoved().AddSP(this, &SLiveLinkHubClientsView::OnSubjectRemoved_AnyThread)
473 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(7.0, 10.0, 7.0, 7.0)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(FilterSearchBox, SLiveLinkFilterSearchBox<FClientTreeItemPtr>) .ItemSource(&Clients) .OnUpdateFilteredList_Lambda([this](const TArray<FClientTreeItemPtr>& FilteredItems) { FilteredList = FilteredItems; TreeView->RequestListRefresh(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(4.0, 2.0)) [ SNew(SComboButton) .ComboButtonStyle( FAppStyle::Get(), "SimpleComboButton" ) .ContentPadding(0.0f) .ForegroundColor( FSlateColor::UseForeground() ) .ToolTipText_Lambda([]() { const UEnum* Enum = StaticEnum<ELiveLinkHubAutoConnectMode>(); const int32 Index = Enum->GetIndexByValue(static_cast<int64>(GetDefault<ULiveLinkHubUserSettings>()->GetAutoConnectMode())); return Enum->GetToolTipTextByIndex(Index); }) .OnGetMenuContent_Raw(this, &SLiveLinkHubClientsView::GetAutoConnectMenuContent) .ButtonContent() [ CreateAutoConnectModeSwitcher() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddClientLabel", "Add Client")) .ToolTipText(LOCTEXT("AddClient_Tooltip", "Connect to an unreal editor instance.")) .OnGetMenuContent(this, &SLiveLinkHubClientsView::OnGetDiscoveredClientsContent) ] ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<FClientTreeItemPtr>) .TreeItemsSource(&FilteredList) .OnSelectionChanged(this, &SLiveLinkHubClientsView::OnSelectionChanged) .OnGenerateRow(this, &SLiveLinkHubClientsView::OnGenerateClientRow) .OnContextMenuOpening(this, &SLiveLinkHubClientsView::OnContextMenuOpening) .OnGetChildren(this, &SLiveLinkHubClientsView::OnGetChildren) .OnKeyDownHandler(this, &SLiveLinkHubClientsView::OnKeyDownHandler) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ClientsView::NameColumnId) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("ItemName", "Name")) + SHeaderRow::Column(ClientsView::LevelNameColumnId) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("LevelName", "Level")) + SHeaderRow::Column(ClientsView::StatusColumnId) .DefaultLabel(LOCTEXT("Status", "Status")) .FillWidth(0.25f) + SHeaderRow::Column(ClientsView::EnabledIconColumnId) .ManualWidth(20.f) .DefaultLabel(FText()) ) ] ]
554 Вызывает Reinitialize()
```

<a id="sym-76367"></a>

## SLiveLinkHubClientsView::Construct::__anon9926227b0502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 487 · function

```
SLiveLinkHubClientsView::Construct::__anon9926227b0502(const TArray<FClientTreeItemPtr>& FilteredItems)
```

Лямбда AST · строки 487–490

```
486 Захват лямбды — [this]
488 Записывает в FilteredList значение FilteredItems
489 Вызывает TreeView->RequestListRefresh()
```

<a id="sym-76368"></a>

## SLiveLinkHubClientsView::Construct::__anon9926227b0602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 502 · function

```
SLiveLinkHubClientsView::Construct::__anon9926227b0602()
```

Лямбда AST · строки 502–506

```
501 Захват лямбды — []
503 Объявляет — const UEnum* Enum = StaticEnum<ELiveLinkHubAutoConnectMode>();
504 Объявляет — const int32 Index = Enum->GetIndexByValue(static_cast<int64>(GetDefault<ULiveLinkHubUserSettings>()->GetAutoConnectMode()));
505 Возвращает Enum->GetToolTipTextByIndex(Index)
```

<a id="sym-76369"></a>

## SLiveLinkHubClientsView::~SLiveLinkHubClientsView

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 558 · function

```
SLiveLinkHubClientsView::~SLiveLinkHubClientsView()
```

AST · строки 558–581

```
560 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
562   Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
563   Вызывает LiveLinkClient.OnLiveLinkSubjectRemoved().RemoveAll(this)
564   Вызывает LiveLinkClient.OnLiveLinkSubjectAdded().RemoveAll(this)
567 Если (FLiveLinkHubModule* LiveLinkHubModule = FModuleManager::Get().GetModulePtr<FLiveLinkHubModule>("LiveLinkHub"))
569   Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = LiveLinkHubModule->GetSessionManager())
571     Вызывает SessionManager->OnActiveSessionChanged().RemoveAll(this)
572     Вызывает SessionManager->OnClientRemovedFromSession().RemoveAll(this)
573     Вызывает SessionManager->OnClientAddedToSession().RemoveAll(this)
577 Если (ClientsModel)
579   Вызывает ClientsModel->OnClientEvent().RemoveAll(this)
```

<a id="sym-76370"></a>

## SLiveLinkHubClientsView::Reinitialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 584 · function

```
void SLiveLinkHubClientsView::Reinitialize()
```

AST · строки 584–588

```
586 Вызывает PopulateClients()
587 Вызывает FilterSearchBox->Update()
```

<a id="sym-76371"></a>

## SLiveLinkHubClientsView::GetSelectedClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 591 · function

```
TArray<FLiveLinkHubClientId> SLiveLinkHubClientsView::GetSelectedClients() const
```

AST · строки 591–601

```
593 Объявляет — TArray<FLiveLinkHubClientId> ClientIds;
595 Объявляет — TArray<FClientTreeItemPtr> SelectedClients = TreeView->GetSelectedItems();
596 Вызывает Algo::TransformIf(SelectedClients, ClientIds, [](const FClientTreeItemPtr& ClientPtr) { return ClientPtr.IsValid(); }, [](const FClientTreeItemPtr& ClientPtr) { return ClientPtr->ClientId; })
600 Возвращает ClientIds
```

<a id="sym-76372"></a>

## SLiveLinkHubClientsView::GetSelectedClients::__anon9926227b0702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 597 · function

```
SLiveLinkHubClientsView::GetSelectedClients::__anon9926227b0702(const FClientTreeItemPtr& ClientPtr)
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — []
597 Возвращает ClientPtr.IsValid()
```

<a id="sym-76373"></a>

## SLiveLinkHubClientsView::GetSelectedClients::__anon9926227b0802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 598 · function

```
SLiveLinkHubClientsView::GetSelectedClients::__anon9926227b0802(const FClientTreeItemPtr& ClientPtr)
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — []
598 Возвращает ClientPtr->ClientId
```

<a id="sym-76374"></a>

## SLiveLinkHubClientsView::OnGetDiscoveredClientsContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 605 · function

```
TSharedRef<SWidget> SLiveLinkHubClientsView::OnGetDiscoveredClientsContent()
```

AST · строки 605–639

```
607 Объявляет — TArray<FLiveLinkHubClientId> DiscoveredClientList = ClientsModel->GetDiscoveredClients();
608 Вызывает DiscoveredClients.Reset(DiscoveredClientList.Num())
610 Вызывает Algo::Transform(DiscoveredClientList, DiscoveredClients, [](const FLiveLinkHubClientId& Client) { return MakeShared<FLiveLinkHubClientId>(Client); })
612 Возвращает SNew(SBox) .MinDesiredHeight(200.0) .MinDesiredWidth(500.0) [ SNew(SListView<TSharedPtr<FLiveLinkHubClientId>>) .ListItemsSource(&DiscoveredClients) .OnSelectionChanged(this, &SLiveLinkHubClientsView::OnDiscoveredClientPicked) .OnGenerateRow(this, &SLiveLinkHubClientsView::OnGenerateDiscoveredClientsRow) .HeaderRow ( SNew(SHeaderRow) /* todo: Implement topology mode column to show UE, LLH, UEFN icon + SHeaderRow::Column(ClientsView::TopologyModeColumnId) .FixedWidth(32.f) .DefaultLabel(FText::GetEmpty()) */ + SHeaderRow::Column(ClientsView::HostnameColumnId) .DefaultLabel(LOCTEXT("Hostname", "Hostname")) //.ManualWidth(40.f) + SHeaderRow::Column(ClientsView::IPColumnId) .DefaultLabel(LOCTEXT("IP", "IP")) + SHeaderRow::Column(ClientsView::ProjectNameColumnId) .DefaultLabel(LOCTEXT("ProjectName", "Project")) + SHeaderRow::Column(ClientsView::LevelNameColumnId) .DefaultLabel(LOCTEXT("LevelName", "Level")) ) ]
```

<a id="sym-76375"></a>

## SLiveLinkHubClientsView::OnGetDiscoveredClientsContent::__anon9926227b0902

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 610 · function

```
SLiveLinkHubClientsView::OnGetDiscoveredClientsContent::__anon9926227b0902(const FLiveLinkHubClientId& Client)
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — []
610 Возвращает MakeShared<FLiveLinkHubClientId>(Client)
```

<a id="sym-76376"></a>

## SLiveLinkHubClientsView::OnGenerateDiscoveredClientsRow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 642 · function

```
TSharedRef<ITableRow> SLiveLinkHubClientsView::OnGenerateDiscoveredClientsRow(TSharedPtr<FLiveLinkHubClientId> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 642–646

```
644 Возвращает SNew(SLiveLinkHubDiscoveredClientRow, OwnerTable, ClientsModel.ToSharedRef()) .Item(Item)
```

<a id="sym-76377"></a>

## SLiveLinkHubClientsView::OnGenerateClientRow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 649 · function

```
TSharedRef<ITableRow> SLiveLinkHubClientsView::OnGenerateClientRow(FClientTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 649–653

```
651 Возвращает SNew(SLiveLinkHubClientsRow, OwnerTable) .Item(Item)
```

<a id="sym-76378"></a>

## SLiveLinkHubClientsView::OnContextMenuOpening

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 656 · function

```
TSharedPtr<SWidget> SLiveLinkHubClientsView::OnContextMenuOpening() const
```

AST · строки 656–682

```
658 Объявляет — constexpr bool CloseAfterSelection = true;
659 Объявляет — FMenuBuilder MenuBuilder( CloseAfterSelection, nullptr);
660 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Remove", "Remove selected client"), LOCTEXT("RemoveClientTooltip", "Stop transmitting Live Link data to this client."), FSlateIcon("LiveLinkStyle", "LiveLinkClient.Common.RemoveSource"), FUIAction( FExecuteAction::CreateRaw(this, &SLiveLinkHubClientsView::RemoveSelectedClient), FCanExecuteAction::CreateStatic( [](){ return true; } ) ) )
670 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAll", "Remove all clients"), LOCTEXT("RemoveAllClientTooltip", "Stop transmitting Live Link data to all discovered clients."), FSlateIcon("LiveLinkStyle", "LiveLinkClient.Common.RemoveSource"), FUIAction( FExecuteAction::CreateRaw(this, &SLiveLinkHubClientsView::RemoveAllClients), FCanExecuteAction::CreateStatic([]() { return true; }) ) )
681 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-76379"></a>

## SLiveLinkHubClientsView::OnContextMenuOpening::__anon9926227b0a02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 666 · function

```
SLiveLinkHubClientsView::OnContextMenuOpening::__anon9926227b0a02()
```

Лямбда AST · строки 666–666

```
666 Захват лямбды — []
666 Возвращает true
```

<a id="sym-76380"></a>

## SLiveLinkHubClientsView::OnContextMenuOpening::__anon9926227b0b02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 676 · function

```
SLiveLinkHubClientsView::OnContextMenuOpening::__anon9926227b0b02()
```

Лямбда AST · строки 676–676

```
676 Захват лямбды — []
676 Возвращает true
```

<a id="sym-76381"></a>

## SLiveLinkHubClientsView::OnSelectionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 685 · function

```
void SLiveLinkHubClientsView::OnSelectionChanged(FClientTreeItemPtr InItem,const ESelectInfo::Type InSelectInfoType) const
```

AST · строки 685–691

```
687 Если (InItem)
689   Вызывает OnClientSelectedDelegate.ExecuteIfBound(InItem->ClientId)
```

<a id="sym-76382"></a>

## SLiveLinkHubClientsView::OnGetChildren

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 694 · function

```
void SLiveLinkHubClientsView::OnGetChildren(FClientTreeItemPtr Item,TArray<FClientTreeItemPtr> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами Item->Children. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает OutChildren.Append(Item->Children)
```

<a id="sym-76383"></a>

## SLiveLinkHubClientsView::OnKeyDownHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 700 · function

```
FReply SLiveLinkHubClientsView::OnKeyDownHandler(const FGeometry &,const FKeyEvent & InKeyEvent) const
```

AST · строки 700–712

```
702 Если (InKeyEvent.GetKey() == EKeys::Delete || InKeyEvent.GetKey() == EKeys::BackSpace)
704   Перебор — for (const FLiveLinkHubClientId& ClientId : GetSelectedClients())
706     Вызывает OnRemoveClientFromSessionDelegate.ExecuteIfBound(ClientId)
708   Возвращает FReply::Handled()
711 Возвращает FReply::Unhandled()
```

<a id="sym-76384"></a>

## SLiveLinkHubClientsView::RemoveSelectedClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 715 · function

```
void SLiveLinkHubClientsView::RemoveSelectedClient() const
```

AST · строки 715–721

```
717 Перебор — for (const FLiveLinkHubClientId& ClientId : GetSelectedClients())
719   Вызывает OnRemoveClientFromSessionDelegate.ExecuteIfBound(ClientId)
```

<a id="sym-76385"></a>

## SLiveLinkHubClientsView::RemoveAllClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 724 · function

```
void SLiveLinkHubClientsView::RemoveAllClients() const
```

AST · строки 724–735

```
726 Объявляет — TArray<FLiveLinkHubClientId> ClientIds;
727 Вызывает ClientIds.Reserve(Clients.Num())
729 Вызывает Algo::TransformIf(Clients, ClientIds, [](FClientTreeItemPtr ClientPtr) { return !!ClientPtr; }, [](FClientTreeItemPtr ClientPtr) { return ClientPtr->ClientId; })
731 Вызывает Algo::ForEach(ClientIds, [this](const FLiveLinkHubClientId& ClientId) { OnRemoveClientFromSessionDelegate.ExecuteIfBound(ClientId); })
```

<a id="sym-76386"></a>

## SLiveLinkHubClientsView::RemoveAllClients::__anon9926227b0c02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 729 · function

```
SLiveLinkHubClientsView::RemoveAllClients::__anon9926227b0c02(FClientTreeItemPtr ClientPtr)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-76386)

<a id="sym-76387"></a>

## SLiveLinkHubClientsView::RemoveAllClients::__anon9926227b0d02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 729 · function

```
SLiveLinkHubClientsView::RemoveAllClients::__anon9926227b0d02(FClientTreeItemPtr ClientPtr)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-76387)

<a id="sym-76388"></a>

## SLiveLinkHubClientsView::RemoveAllClients::__anon9926227b0e02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 732 · function

```
SLiveLinkHubClientsView::RemoveAllClients::__anon9926227b0e02(const FLiveLinkHubClientId& ClientId)
```

Лямбда AST · строки 732–734

```
731 Захват лямбды — [this]
733 Вызывает OnRemoveClientFromSessionDelegate.ExecuteIfBound(ClientId)
```

<a id="sym-76389"></a>

## SLiveLinkHubClientsView::OnDiscoveredClientPicked

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 739 · function

```
void SLiveLinkHubClientsView::OnDiscoveredClientPicked(TSharedPtr<FLiveLinkHubClientId> InItem,const ESelectInfo::Type InSelectInfoType)
```

AST · строки 739–746

```
741 Если (InItem && TreeView)
743   Вызывает OnDiscoveredClientPickedDelegate.ExecuteIfBound(*InItem)
744   Вызывает FSlateApplication::Get().SetUserFocus(0, TreeView)
```

<a id="sym-76390"></a>

## SLiveLinkHubClientsView::OnClientEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 749 · function

```
void SLiveLinkHubClientsView::OnClientEvent(FLiveLinkHubClientId ClientId,ILiveLinkHubClientsModel::EClientEventType EventType)
```

AST · строки 749–781

```
751 Выбор ветви — switch (EventType)
753   Ветка ILiveLinkHubClientsModel::EClientEventType::Reestablished
755     Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = FLiveLinkHub::Get()->GetSessionManager())
757       Если (SessionManager->GetCurrentSession()->IsClientInSession(ClientId))
759         Объявляет — int32 ClientIndex = Clients.IndexOfByPredicate([ClientId](const FClientTreeItemPtr& InClient) { return InClient->ClientId == ClientId; });
760         Если (ClientIndex == INDEX_NONE)
762           Объявляет — TSharedPtr<FClientTreeViewClientItem> ClientItem = MakeShared<FClientTreeViewClientItem>(ClientId, ClientsModel.ToSharedRef());
763           Записывает в ClientItem->ClientId значение ClientId
764           Вызывает InitializeClientItem(*ClientItem)
765           Вызывает Clients.Add(ClientItem)
770     Объявляет — TWeakPtr<STreeView<FClientTreeItemPtr>> WeakClients = TreeView;
771     Вызывает AsyncTask(ENamedThreads::GameThread, [WeakClients]() { if (TSharedPtr<STreeView<FClientTreeItemPtr>> ClientsList = WeakClients.Pin()) { ClientsList->RequestTreeRefresh(); } })
778     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-76391"></a>

## SLiveLinkHubClientsView::OnClientEvent::__anon9926227b0f02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 759 · function

```
SLiveLinkHubClientsView::OnClientEvent::__anon9926227b0f02(const FClientTreeItemPtr& InClient)
```

Лямбда AST · строки 759–759

```
759 Захват лямбды — [ClientId]
759 Возвращает InClient->ClientId == ClientId
```

<a id="sym-76392"></a>

## SLiveLinkHubClientsView::OnClientEvent::__anon9926227b1002

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 772 · function

```
SLiveLinkHubClientsView::OnClientEvent::__anon9926227b1002()
```

Лямбда AST · строки 772–777

```
771 Захват лямбды — [WeakClients]
773 Если (TSharedPtr<STreeView<FClientTreeItemPtr>> ClientsList = WeakClients.Pin())
775   Вызывает ClientsList->RequestTreeRefresh()
```

<a id="sym-76393"></a>

## SLiveLinkHubClientsView::OnClientAddedToSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 784 · function

```
void SLiveLinkHubClientsView::OnClientAddedToSession(FLiveLinkHubClientId ClientId)
```

AST · строки 784–801

```
786 Объявляет — int32 ClientIndex = DiscoveredClients.IndexOfByPredicate([ClientId](const TSharedPtr<FLiveLinkHubClientId>& InClient) { return *InClient == ClientId; });
787 Если (ClientIndex != INDEX_NONE)
789   Вызывает DiscoveredClients.RemoveAt(ClientIndex)
792 Если (!Clients.ContainsByPredicate([ClientId](const FClientTreeItemPtr& Item) { return Item && Item->ClientId == ClientId; }))
794   Объявляет — TSharedPtr<FClientTreeViewClientItem> ClientItem = MakeShared<FClientTreeViewClientItem>(ClientId, ClientsModel.ToSharedRef());
795   Записывает в ClientItem->ClientId значение ClientId
796   Вызывает InitializeClientItem(*ClientItem)
797   Вызывает Clients.Add(ClientItem)
800 Вызывает FilterSearchBox->Update()
```

<a id="sym-76394"></a>

## SLiveLinkHubClientsView::OnClientAddedToSession::__anon9926227b1102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 786 · function

```
SLiveLinkHubClientsView::OnClientAddedToSession::__anon9926227b1102(const TSharedPtr<FLiveLinkHubClientId>& InClient)
```

Лямбда AST · строки 786–786

```
786 Захват лямбды — [ClientId]
786 Возвращает *InClient == ClientId
```

<a id="sym-76395"></a>

## SLiveLinkHubClientsView::OnClientAddedToSession::__anon9926227b1202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 792 · function

```
SLiveLinkHubClientsView::OnClientAddedToSession::__anon9926227b1202(const FClientTreeItemPtr& Item)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — [ClientId]
792 Возвращает Item && Item->ClientId == ClientId
```

<a id="sym-76396"></a>

## SLiveLinkHubClientsView::OnClientRemovedFromSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 804 · function

```
void SLiveLinkHubClientsView::OnClientRemovedFromSession(FLiveLinkHubClientId ClientId)
```

AST · строки 804–822

```
806 Объявляет — int32 ClientIndex = Clients.IndexOfByPredicate([ClientId](const FClientTreeItemPtr& InClient) { return InClient->ClientId == ClientId; });
807 Если (ClientIndex != INDEX_NONE)
809   Вызывает Clients.RemoveAt(ClientIndex)
812 Если (ClientsModel->IsClientConnected(ClientId))
814   Вызывает DiscoveredClients.Add(MakeShared<FLiveLinkHubClientId>(ClientId))
817 Вызывает FilterSearchBox->Update()
818 Если (TreeView)
820   Вызывает TreeView->RequestListRefresh()
```

<a id="sym-76397"></a>

## SLiveLinkHubClientsView::OnClientRemovedFromSession::__anon9926227b1302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 806 · function

```
SLiveLinkHubClientsView::OnClientRemovedFromSession::__anon9926227b1302(const FClientTreeItemPtr& InClient)
```

Лямбда AST · строки 806–806

```
806 Захват лямбды — [ClientId]
806 Возвращает InClient->ClientId == ClientId
```

<a id="sym-76398"></a>

## SLiveLinkHubClientsView::OnActiveSessionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 825 · function

```
void SLiveLinkHubClientsView::OnActiveSessionChanged(const TSharedRef<ILiveLinkHubSession> & ActiveSession)
```

Передаёт управление Reinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 825–828

```
827 Вызывает Reinitialize()
```

<a id="sym-76399"></a>

## SLiveLinkHubClientsView::InitializeClientItem

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 831 · function

```
void SLiveLinkHubClientsView::InitializeClientItem(FClientTreeViewClientItem & ClientItem)
```

AST · строки 831–845

```
833 Объявляет — const FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
834 Объявляет — constexpr bool bIncludeDisabledSubject = true;
835 Объявляет — constexpr bool bIncludeVirtualSubject = true;
837 Объявляет — TArray<FLiveLinkSubjectKey> LiveLinkSubjects = LiveLinkClient.GetSubjects(bIncludeDisabledSubject, bIncludeVirtualSubject);
838 Вызывает ClientItem.Children.Reserve(LiveLinkSubjects.Num())
840 Перебор — for (const FLiveLinkSubjectKey& SubjectKey : LiveLinkSubjects)
842   Объявляет — TSharedPtr<FClientTreeViewSubjectItem> SubjectItem = MakeShared<FClientTreeViewSubjectItem>(ClientItem.ClientId, SubjectKey, ClientsModel.ToSharedRef());
843   Вызывает ClientItem.Children.Add(SubjectItem)
```

<a id="sym-76400"></a>

## SLiveLinkHubClientsView::OnSubjectAdded_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 848 · function

```
void SLiveLinkHubClientsView::OnSubjectAdded_AnyThread(FLiveLinkSubjectKey SubjectKey)
```

AST · строки 848–858

```
850 Объявляет — TWeakPtr<SLiveLinkHubClientsView> Self = StaticCastSharedRef<SLiveLinkHubClientsView>(AsShared());
851 Вызывает AsyncTask(ENamedThreads::GameThread, [Self, Key = MoveTemp(SubjectKey)] { if (TSharedPtr<SLiveLinkHubClientsView> View = Self.Pin()) { View->OnSubjectAdded(Key); } })
```

<a id="sym-76401"></a>

## SLiveLinkHubClientsView::OnSubjectAdded_AnyThread::__anon9926227b1402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 852 · function

```
SLiveLinkHubClientsView::OnSubjectAdded_AnyThread::__anon9926227b1402
```

Лямбда AST · строки 852–857

```
851 Захват лямбды — [Self, Key = MoveTemp(SubjectKey)]
853 Если (TSharedPtr<SLiveLinkHubClientsView> View = Self.Pin())
855   Вызывает View->OnSubjectAdded(Key)
```

<a id="sym-76402"></a>

## SLiveLinkHubClientsView::OnSubjectAdded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 861 · function

```
void SLiveLinkHubClientsView::OnSubjectAdded(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 861–878

```
863 Перебор — for (const FClientTreeItemPtr& Client : Clients)
865   Объявляет — TSharedPtr<FClientTreeViewSubjectItem> SubjectItem = MakeShared<FClientTreeViewSubjectItem>(Client->ClientId, SubjectKey, ClientsModel.ToSharedRef());
866   Записывает в SubjectItem->LiveLinkSubjectKey значение SubjectKey
868   Если (!Client->Children.ContainsByPredicate([&](const TSharedPtr<FClientTreeViewItem>& Child) { return Child->GetSubjectKey() == SubjectKey; }))
873     Вызывает Client->Children.Add(SubjectItem)
877 Вызывает FilterSearchBox->Update()
```

<a id="sym-76403"></a>

## SLiveLinkHubClientsView::OnSubjectAdded::__anon9926227b1502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 869 · function

```
SLiveLinkHubClientsView::OnSubjectAdded::__anon9926227b1502(const TSharedPtr<FClientTreeViewItem>& Child)
```

Лямбда AST · строки 869–871

```
868 Захват лямбды — [&]
870 Возвращает Child->GetSubjectKey() == SubjectKey
```

<a id="sym-76404"></a>

## SLiveLinkHubClientsView::OnSubjectRemoved_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 881 · function

```
void SLiveLinkHubClientsView::OnSubjectRemoved_AnyThread(FLiveLinkSubjectKey SubjectKey)
```

AST · строки 881–891

```
883 Объявляет — TWeakPtr<SLiveLinkHubClientsView> Self = StaticCastSharedRef<SLiveLinkHubClientsView>(AsShared());
884 Вызывает AsyncTask(ENamedThreads::GameThread, [Self, Key = MoveTemp(SubjectKey)] { if (TSharedPtr<SLiveLinkHubClientsView> View = Self.Pin()) { View->OnSubjectRemoved(Key); } })
```

<a id="sym-76405"></a>

## SLiveLinkHubClientsView::OnSubjectRemoved_AnyThread::__anon9926227b1602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 885 · function

```
SLiveLinkHubClientsView::OnSubjectRemoved_AnyThread::__anon9926227b1602
```

Лямбда AST · строки 885–890

```
884 Захват лямбды — [Self, Key = MoveTemp(SubjectKey)]
886 Если (TSharedPtr<SLiveLinkHubClientsView> View = Self.Pin())
888   Вызывает View->OnSubjectRemoved(Key)
```

<a id="sym-76406"></a>

## SLiveLinkHubClientsView::OnSubjectRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 894 · function

```
void SLiveLinkHubClientsView::OnSubjectRemoved(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 894–906

```
896 Перебор — for (const FClientTreeItemPtr& Client : Clients)
898   Объявляет — int32 Index = Client->Children.IndexOfByPredicate([SubjectKey](const TSharedPtr<FClientTreeViewItem>& Item) { return Item->GetSubjectKey() == SubjectKey; });
899   Если (Index != INDEX_NONE)
901     Вызывает Client->Children.RemoveAt(Index)
905 Вызывает FilterSearchBox->Update()
```

<a id="sym-76407"></a>

## SLiveLinkHubClientsView::OnSubjectRemoved::__anon9926227b1702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 898 · function

```
SLiveLinkHubClientsView::OnSubjectRemoved::__anon9926227b1702(const TSharedPtr<FClientTreeViewItem>& Item)
```

Лямбда AST · строки 898–898

```
898 Захват лямбды — [SubjectKey]
898 Возвращает Item->GetSubjectKey() == SubjectKey
```

<a id="sym-76408"></a>

## SLiveLinkHubClientsView::PopulateClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 909 · function

```
void SLiveLinkHubClientsView::PopulateClients()
```

AST · строки 909–921

```
911 Объявляет — TArray<FLiveLinkHubClientId> ClientList = ClientsModel->GetSessionClients();
912 Вызывает Clients.Reset(ClientList.Num())
914 Перебор — for (const FLiveLinkHubClientId& Client : ClientList)
916   Объявляет — TSharedPtr<FClientTreeViewClientItem> ClientItem = MakeShared<FClientTreeViewClientItem>(Client, ClientsModel.ToSharedRef());
917   Записывает в ClientItem->ClientId значение Client
918   Вызывает InitializeClientItem(*ClientItem)
919   Вызывает Clients.Add(ClientItem)
```

<a id="sym-76409"></a>

## SLiveLinkHubClientsView::GetAutoConnectMenuContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 924 · function

```
TSharedRef<SWidget> SLiveLinkHubClientsView::GetAutoConnectMenuContent()
```

AST · строки 924–979

```
926 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
927 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
929   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AutoConnectLabel", "Auto Connect Mode"))
930   Объявляет — UEnum* Enum = StaticEnum<ELiveLinkHubAutoConnectMode>();
932   Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; Index++)
934     Объявляет — const ELiveLinkHubAutoConnectMode Mode = (ELiveLinkHubAutoConnectMode)Enum->GetValueByIndex(Index);
936     Объявляет — const FSlateIcon Icon = LiveLinkHubClientsViewUtils::GetAutoConnectIcon(Mode);
937     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(Index), Enum->GetToolTipTextByIndex(Index), Icon, FExecuteAction::CreateRaw(this, &SLiveLinkHubClientsView::SetAutoConnectMode, Mode))
940   Вызывает MenuBuilder.EndSection()
942   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FiltersLabel", "Filters"))
944   Объявляет — FString CurrentPresetName = GetDefault<ULiveLinkHubUserSettings>()->CurrentPreset.PresetName;
946   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FiltersLabel", "Filters"), LOCTEXT("FiltersToolTip", "Open the filters menu."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Filter"), FExecuteAction::CreateRaw(this, &SLiveLinkHubClientsView::OpenFiltersMenu))
948   Объявляет — FUIAction UIAction( FExecuteAction::CreateLambda([]() {}), FCanExecuteAction::CreateStatic([]() { return GetDefault<ULiveLinkHubUserSettings>()->GetFilterPresets().Num() > 0; }) );
956   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("LoadPresetLabel", "Load Preset"), LOCTEXT("LoadPresetToolTip", "Load a set of filters from a saved preset."), FNewMenuDelegate::CreateRaw(this, &SLiveLinkHubClientsView::CreateLoadPresetSubMenu), UIAction, NAME_None, EUserInterfaceActionType::Button)
958   Если (!CurrentPresetName.IsEmpty())
960     Объявляет — FUIAction CurrentPresetUIAction( FExecuteAction::CreateLambda([]() {}), FCanExecuteAction::CreateLambda([]() { return false; }) );
967     Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("CurrentPresetLabel", "Current Preset: {0}"), FText::FromString(CurrentPresetName)), LOCTEXT("CurrentFilterPresetToolTip", "What filter preset is currently in use."), FSlateIcon(), CurrentPresetUIAction)
968     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SaveCurrentPresetLabel", "Save Current Preset"), LOCTEXT("SaveCurrentPreset", "Save the connected clients as filters to the current preset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FExecuteAction::CreateRaw(this, &SLiveLinkHubClientsView::HandleSaveCurrentPreset))
971   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SaveNewPresetLabel", "Save Preset As"), LOCTEXT("SavePresetToolTip", "Save connected clients as a new preset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FExecuteAction::CreateRaw(this, &SLiveLinkHubClientsView::HandleSavePreset))
973   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("DeletePresetLabel", "Delete Preset"), LOCTEXT("DeletePresetToolTip", "Delete a saved filter preset."), FNewMenuDelegate::CreateRaw(this, &SLiveLinkHubClientsView::CreateDeletePresetSubMenu), UIAction, NAME_None, EUserInterfaceActionType::Button)
975   Вызывает MenuBuilder.EndSection()
978 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-76410"></a>

## SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 949 · function

```
SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1802()
```

Лямбда AST · строки 949–949

```
949 Захват лямбды — []
949 Пустое тело функции.
```

<a id="sym-76411"></a>

## SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1902

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 951 · function

```
SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1902()
```

Лямбда AST · строки 951–953

```
950 Захват лямбды — []
952 Возвращает GetDefault<ULiveLinkHubUserSettings>()->GetFilterPresets().Num() > 0
```

<a id="sym-76412"></a>

## SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1a02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 961 · function

```
SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1a02()
```

Лямбда AST · строки 961–961

```
961 Захват лямбды — []
961 Пустое тело функции.
```

<a id="sym-76413"></a>

## SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1b02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 963 · function

```
SLiveLinkHubClientsView::GetAutoConnectMenuContent::__anon9926227b1b02()
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — []
964 Возвращает false
```

<a id="sym-76414"></a>

## SLiveLinkHubClientsView::SetAutoConnectMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 982 · function

```
void SLiveLinkHubClientsView::SetAutoConnectMode(ELiveLinkHubAutoConnectMode AutoConnectMode)
```

AST · строки 982–985

```
984 Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->SetAutoConnectMode(AutoConnectMode)
```

<a id="sym-76415"></a>

## SLiveLinkHubClientsView::CreateAutoConnectModeSwitcher

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 988 · function

```
TSharedRef<SWidget> SLiveLinkHubClientsView::CreateAutoConnectModeSwitcher()
```

AST · строки 988–1012

```
990 Объявляет — TSharedRef<SWidgetSwitcher> Switcher = SNew(SWidgetSwitcher) .WidgetIndex_Lambda([]() { return StaticEnum<ELiveLinkHubAutoConnectMode>()->GetIndexByValue(static_cast<int64>(GetDefault<ULiveLinkHubUserSettings>()->GetAutoConnectMode())); });
997 Объявляет — const UEnum* Enum = StaticEnum<ELiveLinkHubAutoConnectMode>();
999 Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; Index++)
1001   Объявляет — const int32 Value = Enum->GetValueByIndex(Index);
1003   Объявляет — const FSlateIcon Icon = LiveLinkHubClientsViewUtils::GetAutoConnectIcon((ELiveLinkHubAutoConnectMode)Value);
1005   Операция — Switcher->AddSlot() [ SNew(SImage) .Image(Icon.GetIcon()) ]
1011 Возвращает Switcher
```

<a id="sym-76416"></a>

## SLiveLinkHubClientsView::CreateAutoConnectModeSwitcher::__anon9926227b1c02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 993 · function

```
SLiveLinkHubClientsView::CreateAutoConnectModeSwitcher::__anon9926227b1c02()
```

Лямбда AST · строки 993–995

```
992 Захват лямбды — []
994 Возвращает StaticEnum<ELiveLinkHubAutoConnectMode>()->GetIndexByValue(static_cast<int64>(GetDefault<ULiveLinkHubUserSettings>()->GetAutoConnectMode()))
```

<a id="sym-76417"></a>

## SLiveLinkHubClientsView::OpenFiltersMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1015 · function

```
void SLiveLinkHubClientsView::OpenFiltersMenu()
```

AST · строки 1015–1027

```
1017 Операция — SAssignNew(FiltersMenuWindow, SWindow) .Title(LOCTEXT("EditAutoConnect", "Edit AutoConnect Filters")) .ClientSize(FVector2D(600, 300)) .SizingRule(ESizingRule::UserSized) [ SNew(SLiveLinkHubClientFilters) ]
1026 Вызывает FSlateApplication::Get().AddWindow(FiltersMenuWindow.ToSharedRef())
```

<a id="sym-76418"></a>

## SLiveLinkHubClientsView::HandleSaveCurrentPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1030 · function

```
void SLiveLinkHubClientsView::HandleSaveCurrentPreset()
```

AST · строки 1030–1034

```
1032 Объявляет — ULiveLinkHubUserSettings* Settings = GetMutableDefault<ULiveLinkHubUserSettings>();
1033 Вызывает Settings->SaveCurrentPreset()
```

<a id="sym-76419"></a>

## SLiveLinkHubClientsView::HandleSavePreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1037 · function

```
void SLiveLinkHubClientsView::HandleSavePreset()
```

AST · строки 1037–1109

```
1039 Объявляет — FString PresetName;
1041 Объявляет — TSharedPtr<SWidget> TextBoxWidget;
1042 Объявляет — FText CurrentText;
1044 Объявляет — TSharedPtr<SCustomDialog> SaveFilterDialog;
1046 Объявляет — bool bConfirmedPresetName = false;
1048 Записывает в SaveFilterDialog значение SNew(SCustomDialog) .Title(FText(LOCTEXT("SaveFilters", "Save Filter Preset"))) .RootPadding(FMargin(2.0)) .ButtonAreaPadding(FMargin(2.0, 5.0)) .AutoCloseOnButtonPress(true) .GetWidgetToFocusOnActivate(FGetFocusWidget::CreateLambda([&TextBoxWidget]() { return TextBoxWidget; })) .Content() [ SNew(SBox) .MinDesiredWidth(150) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) [ SAssignNew(TextBoxWidget, SEditableTextBox) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Justification(ETextJustify::Left) .MinDesiredWidth(60.f) .SelectAllTextWhenFocused(true) .OnTextChanged_Lambda([&CurrentText](const FText& NewText) { CurrentText = NewText; }) .HintText(LOCTEXT("PresetNameHint", "Preset Name")) .OnTextCommitted_Lambda([&PresetName, &SaveFilterDialog, &bConfirmedPresetName](const FText& NewText, ETextCommit::Type InTextCommit) { PresetName = NewText.ToString(); // Make sure hitting escape is not considered 'confirming'. bConfirmedPresetName |= InTextCommit == ETextCommit::OnEnter; bool bDestroyWindow = InTextCommit == ETextCommit::OnCleared && !bConfirmedPresetName; if (bConfirmedPresetName) { // Prevent destroying window if text is empty when confirming. bDestroyWindow = !PresetName.IsEmpty(); } if (bDestroyWindow) { SaveFilterDialog->RequestDestroyWindow(); } }) ] ] ] .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK"), FSimpleDelegate(), SCustomDialog::EButtonRole::Confirm) .SetIsEnabled(TAttribute<bool>::CreateLambda([&CurrentText]() { return !CurrentText.IsEmpty(); })), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel"), FSimpleDelegate(), SCustomDialog::EButtonRole::Cancel) }) .HAlignButtonBox(HAlign_Center)
1103 Объявляет — const int NamePickerResult = SaveFilterDialog->ShowModal();
1105 Если ((NamePickerResult == 0 || bConfirmedPresetName) && !PresetName.IsEmpty())
1107   Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->SavePresetAs(PresetName)
```

<a id="sym-76420"></a>

## SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b1d02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1053 · function

```
SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b1d02()
```

Лямбда AST · строки 1053–1053

```
1053 Захват лямбды — [&TextBoxWidget]
1053 Возвращает TextBoxWidget
```

<a id="sym-76421"></a>

## SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b1e02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1068 · function

```
SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b1e02(const FText& NewText)
```

Лямбда AST · строки 1068–1068

```
1068 Захват лямбды — [&CurrentText]
1068 Записывает в CurrentText значение NewText
```

<a id="sym-76422"></a>

## SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b1f02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1071 · function

```
SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b1f02(const FText& NewText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 1071–1089

```
1070 Захват лямбды — [&PresetName, &SaveFilterDialog, &bConfirmedPresetName]
1072 Записывает в PresetName значение NewText.ToString()
1075 Обновляет bConfirmedPresetName операцией |= с InTextCommit == ETextCommit::OnEnter
1077 Объявляет — bool bDestroyWindow = InTextCommit == ETextCommit::OnCleared && !bConfirmedPresetName;
1079 Если (bConfirmedPresetName)
1082   Записывает в bDestroyWindow значение !PresetName.IsEmpty()
1085 Если (bDestroyWindow)
1087   Вызывает SaveFilterDialog->RequestDestroyWindow()
```

<a id="sym-76423"></a>

## SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b2002

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1095 · function

```
SLiveLinkHubClientsView::HandleSavePreset::__anon9926227b2002()
```

Лямбда AST · строки 1095–1095

```
1095 Захват лямбды — [&CurrentText]
1095 Возвращает !CurrentText.IsEmpty()
```

<a id="sym-76424"></a>

## SLiveLinkHubClientsView::CreateLoadPresetSubMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1111 · function

```
void SLiveLinkHubClientsView::CreateLoadPresetSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1111–1117

```
1113 Перебор — for (const FLiveLinkHubClientFilterPreset& Preset : GetDefault<ULiveLinkHubUserSettings>()->GetFilterPresets())
1115   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Preset.PresetName), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Load"), FExecuteAction::CreateLambda([PresetName = Preset.PresetName]() { GetMutableDefault<ULiveLinkHubUserSettings>()->LoadFilterPreset(PresetName); }))
```

<a id="sym-76425"></a>

## SLiveLinkHubClientsView::CreateLoadPresetSubMenu::__anon9926227b2102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1115 · function

```
SLiveLinkHubClientsView::CreateLoadPresetSubMenu::__anon9926227b2102()
```

Лямбда AST · строки 1115–1115

```
1115 Захват лямбды — [PresetName = Preset.PresetName]
1115 Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->LoadFilterPreset(PresetName)
```

<a id="sym-76426"></a>

## SLiveLinkHubClientsView::CreateDeletePresetSubMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1119 · function

```
void SLiveLinkHubClientsView::CreateDeletePresetSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1119–1125

```
1121 Перебор — for (const FLiveLinkHubClientFilterPreset& Preset : GetDefault<ULiveLinkHubUserSettings>()->GetFilterPresets())
1123   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Preset.PresetName), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Load"), FExecuteAction::CreateLambda([PresetName = Preset.PresetName]() { GetMutableDefault<ULiveLinkHubUserSettings>()->DeleteFilterPreset(PresetName); }))
```

<a id="sym-76427"></a>

## SLiveLinkHubClientsView::CreateDeletePresetSubMenu::__anon9926227b2202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Clients/SLiveLinkHubClientsView.h, строка 1123 · function

```
SLiveLinkHubClientsView::CreateDeletePresetSubMenu::__anon9926227b2202()
```

Лямбда AST · строки 1123–1123

```
1123 Захват лямбды — [PresetName = Preset.PresetName]
1123 Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->DeleteFilterPreset(PresetName)
```

<a id="sym-76428"></a>

## UE::LiveLinkHub::FileUtilities::Private::SaveConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.cpp, строка 15 · function

```
void UE::LiveLinkHub::FileUtilities::Private::SaveConfig(const ULiveLinkHubSessionData * InConfigData,const FString & InFilePath)
```

Границы Ctags · строки 15–27

```
17 Если (ensure(!InFilePath.IsEmpty()))
19   Объявляет — FString JsonString;
21   Объявляет — const TSharedPtr<FJsonObject> JsonObject = ToJson(InConfigData);
22   Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString, 0);
23   Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
25   Вызывает FFileHelper::SaveStringToFile(JsonString, *InFilePath, FFileHelper::EEncodingOptions::ForceUTF8)
```

<a id="sym-76429"></a>

## UE::LiveLinkHub::FileUtilities::Private::LoadConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.cpp, строка 29 · function

```
ULiveLinkHubSessionData * UE::LiveLinkHub::FileUtilities::Private::LoadConfig(const FString & InFilePath)
```

Границы Ctags · строки 29–69

```
31 Если (IFileManager::Get().FileExists(*InFilePath))
33   Объявляет — FString JsonConfig;
34   Если (!FFileHelper::LoadFileToString(JsonConfig, *InFilePath))
36     Возвращает nullptr
39   Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonConfig);
41   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
42   Объявляет — bool bDeserializeResult = FJsonSerializer::Deserialize(JsonReader, JsonObject);
43   Если (!bDeserializeResult || !JsonObject.IsValid())
47     Если (TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*InFilePath)))
49       Объявляет — const TSharedRef<TJsonReader<>> FileReaderJsonReader = TJsonReaderFactory<>::Create(Ar.Get());
50       Записывает в bDeserializeResult значение FJsonSerializer::Deserialize(FileReaderJsonReader, JsonObject) && JsonObject.IsValid()
54   Если (bDeserializeResult)
56     Объявляет — int32 Version = 0;
57     Если (JsonObject->TryGetNumberField(JsonVersionKey, Version) && Version <= LiveLinkHubVersion)
60       Возвращает FromJson(JsonObject)
63     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Could not load config %ls because the version field %ls was missing or invalid.", *InFilePath, *JsonVersionKey)
68 Возвращает nullptr
```

<a id="sym-76430"></a>

## UE::LiveLinkHub::FileUtilities::Private::ToJson

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.cpp, строка 71 · function

```
TSharedPtr<FJsonObject> UE::LiveLinkHub::FileUtilities::Private::ToJson(const ULiveLinkHubSessionData * InConfigData)
```

Границы Ctags · строки 71–80

```
73 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
74 Объявляет — const TSharedPtr<FJsonValueNumber> NumberValue = MakeShared<FJsonValueNumber>(LiveLinkHubVersion);
75 Вызывает JsonObject->SetField(JsonVersionKey, NumberValue)
77 Вызывает FJsonObjectConverter::UStructToJsonObject(ULiveLinkHubSessionData::StaticClass(), InConfigData, JsonObject)
79 Возвращает JsonObject
```

<a id="sym-76431"></a>

## UE::LiveLinkHub::FileUtilities::Private::FromJson

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.cpp, строка 82 · function

```
ULiveLinkHubSessionData * UE::LiveLinkHub::FileUtilities::Private::FromJson(const TSharedPtr<FJsonObject> & InJsonObject)
```

Границы Ctags с фрагментами · строки 82–100

```
84 Если (InJsonObject.IsValid())
86   Объявляет — ULiveLinkHubSessionData* OutConfigData = NewObject<ULiveLinkHubSessionData>(GetTransientPackage());
87   Объявляет — const bool bResult = FJsonObjectConverter::JsonObjectToUStruct(InJsonObject.ToSharedRef(), ULiveLinkHubSessionData::StaticClass(), OutConfigData);
91   Если (!bResult)
93     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Could not convert from json to LiveLinkHubSessionData.")
96   Возвращает OutConfigData
99 Возвращает nullptr
```

<a id="sym-76432"></a>

## UE::LiveLinkHub::FileUtilities::Private::SaveConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.h, строка 26 · prototype

```
void UE::LiveLinkHub::FileUtilities::Private::SaveConfig(const ULiveLinkHubSessionData * InConfigData,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0077.md#sym-76428)

Комментарий исходника

```
Save config data to disk.
```

<a id="sym-76433"></a>

## UE::LiveLinkHub::FileUtilities::Private::LoadConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.h, строка 29 · prototype

```
ULiveLinkHubSessionData * UE::LiveLinkHub::FileUtilities::Private::LoadConfig(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0077.md#sym-76429)

Комментарий исходника

```
Load config data from disk.
```

<a id="sym-76434"></a>

## UE::LiveLinkHub::FileUtilities::Private::ToJson

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.h, строка 32 · prototype

```
TSharedPtr<FJsonObject> UE::LiveLinkHub::FileUtilities::Private::ToJson(const ULiveLinkHubSessionData * InConfigData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76430)

Комментарий исходника

```
Convert config data to json.
```

<a id="sym-76435"></a>

## UE::LiveLinkHub::FileUtilities::Private::FromJson

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubFileUtilities.h, строка 35 · prototype

```
ULiveLinkHubSessionData * UE::LiveLinkHub::FileUtilities::Private::FromJson(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0077.md#sym-76431)

Комментарий исходника

```
Convert config data from json.
```

<a id="sym-76436"></a>

## ULiveLinkHubNamingTokens::ULiveLinkHubNamingTokens

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 13 · function

```
ULiveLinkHubNamingTokens::ULiveLinkHubNamingTokens()
```

AST · строки 13–17

```
15 Записывает в Namespace значение ILiveLinkHubModule::GetLiveLinkHubNamingTokensNamespace()
16 Записывает в NamespaceDisplayName значение LOCTEXT("NamespaceDisplayName", "Live Link Hub")
```

<a id="sym-76437"></a>

## ULiveLinkHubNamingTokens::OnCreateDefaultTokens

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 19 · function

```
void ULiveLinkHubNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

AST · строки 19–57

```
21 Вызывает Super::OnCreateDefaultTokens(Tokens)
23 Вызывает Tokens.Add({ TEXT("session"), LOCTEXT("SessionName", "Session Name from the Session Entry Widget"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%s"), *SessionName)); }) })
31 Вызывает Tokens.Add({ TEXT("slate"), LOCTEXT("SlateName", "Slate Name from the Session Entry Widget"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%s"), *SlateName)); }) })
39 Вызывает Tokens.Add({ TEXT("take"), LOCTEXT("TakeNumber", "Take Number from the Session Entry Widget"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { FNumberFormattingOptions NumberFormatOptions; NumberFormatOptions.MinimumIntegralDigits = 2; return FText::AsNumber(TakeNumber, &NumberFormatOptions); }) })
50 Вызывает Tokens.Add({ TEXT("config"), LOCTEXT("ConfigName", "Loaded Live Link Hub Config Name"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this]() { return FText::FromString(FString::Printf(TEXT("%s"), *ConfigName)); }) })
```

<a id="sym-76438"></a>

## ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 26 · function

```
ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0102()
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — [this]
27 Возвращает FText::FromString(FString::Printf(TEXT("%s"), *SessionName))
```

<a id="sym-76439"></a>

## ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 34 · function

```
ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0202()
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — [this]
35 Возвращает FText::FromString(FString::Printf(TEXT("%s"), *SlateName))
```

<a id="sym-76440"></a>

## ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 42 · function

```
ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0302()
```

Лямбда AST · строки 42–47

```
42 Захват лямбды — [this]
43 Объявляет — FNumberFormattingOptions NumberFormatOptions;
44 Записывает в NumberFormatOptions.MinimumIntegralDigits значение 2
46 Возвращает FText::AsNumber(TakeNumber, &NumberFormatOptions)
```

<a id="sym-76441"></a>

## ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 53 · function

```
ULiveLinkHubNamingTokens::OnCreateDefaultTokens::__anonf79503aa0402()
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — [this]
54 Возвращает FText::FromString(FString::Printf(TEXT("%s"), *ConfigName))
```

<a id="sym-76442"></a>

## ULiveLinkHubNamingTokens::OnPreEvaluate_Implementation

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 59 · function

```
void ULiveLinkHubNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 59–77

```
61 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
62 Если (const FLiveLinkHubModule* LiveLinkHubModule = FModuleManager::Get().GetModulePtr<FLiveLinkHubModule>("LiveLinkHub"))
64   Если (const TSharedPtr<FLiveLinkHub> LiveLinkHub = LiveLinkHubModule->GetLiveLinkHub())
66     Если (const TSharedPtr<ILiveLinkHubSessionManager> SessionManager = LiveLinkHub->GetSessionManager())
68       Записывает в ConfigName значение FPaths::GetBaseFilename(SessionManager->GetLastConfigPath())
70       Объявляет — const ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
71       Записывает в SessionName значение SessionInfo.GetSessionName()
72       Записывает в TakeNumber значение SessionInfo.GetTakeNumber()
73       Записывает в SlateName значение SessionInfo.GetSlateName()
```

<a id="sym-76443"></a>

## ULiveLinkHubNamingTokens::OnPostEvaluate_Implementation

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.cpp, строка 79 · function

```
void ULiveLinkHubNamingTokens::OnPostEvaluate_Implementation()
```

AST · строки 79–86

```
81 Вызывает Super::OnPostEvaluate_Implementation()
82 Вызывает ConfigName.Empty()
83 Вызывает SessionName.Empty()
84 Вызывает SlateName.Empty()
85 Записывает в TakeNumber значение 0
```

<a id="sym-76444"></a>

## ULiveLinkHubNamingTokens::ULiveLinkHubNamingTokens

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.h, строка 15 · prototype

```
ULiveLinkHubNamingTokens::ULiveLinkHubNamingTokens()
```

[Разбор связанной реализации](symbols-0077.md#sym-76436)

<a id="sym-76445"></a>

## ULiveLinkHubNamingTokens::OnCreateDefaultTokens

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.h, строка 19 · prototype

```
void ULiveLinkHubNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0077.md#sym-76437)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-76446"></a>

## ULiveLinkHubNamingTokens::OnPreEvaluate_Implementation

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.h, строка 20 · prototype

```
void ULiveLinkHubNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76442)

<a id="sym-76447"></a>

## ULiveLinkHubNamingTokens::OnPostEvaluate_Implementation

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Config/LiveLinkHubTemplateTokens.h, строка 21 · prototype

```
void ULiveLinkHubNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0077.md#sym-76443)

<a id="sym-76448"></a>

## FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::FScopedBulkDataMemoryReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 9 · function

```
FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::FScopedBulkDataMemoryReader(const int64 InOffset,const int64 InBytesToRead,FLiveLinkHubBulkData * InBulkData)
```

Границы Ctags · строки 9–15

```
11 Вызывает Memory.SetNumUninitialized(InBytesToRead)
13 Записывает в LocalBulkDataOffset значение InBulkData->ReadBulkDataImpl(InOffset, InBytesToRead, Memory.GetData())
14 Записывает в MemoryReader значение MakeUnique<FLargeMemoryReader>(Memory.GetData(), InBytesToRead)
```

<a id="sym-76449"></a>

## FLiveLinkHubBulkData::~FLiveLinkHubBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 17 · function

```
FLiveLinkHubBulkData::~FLiveLinkHubBulkData()
```

Передаёт управление UnloadBulkData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UnloadBulkData()
```

<a id="sym-76450"></a>

## FLiveLinkHubBulkData::CloseFileReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 22 · function

```
void FLiveLinkHubBulkData::CloseFileReader()
```

Передаёт управление RecordingFileReader.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает RecordingFileReader.Reset()
```

<a id="sym-76451"></a>

## FLiveLinkHubBulkData::UnloadBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 27 · function

```
void FLiveLinkHubBulkData::UnloadBulkData()
```

AST · строки 27–31

```
29 Вызывает CloseFileReader()
30 Вызывает BulkData.UnloadBulkData()
```

<a id="sym-76452"></a>

## FLiveLinkHubBulkData::ReadBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 33 · function

```
void FLiveLinkHubBulkData::ReadBulkData(const int64 InBytesToRead,uint8 * InMemory)
```

AST · строки 33–36

```
35 Записывает в BulkDataOffset значение ReadBulkDataImpl(BulkDataOffset, InBytesToRead, InMemory)
```

<a id="sym-76453"></a>

## FLiveLinkHubBulkData::CreateBulkDataMemoryReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 38 · function

```
TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> FLiveLinkHubBulkData::CreateBulkDataMemoryReader(const int64 InBytesToRead)
```

AST · строки 38–46

```
40 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FLiveLinkHubBulkData::CreateBulkDataMemoryReader"), STAT_FLiveLinkHubBulkData_CreateBulkDataMemoryReader, STATGROUP_LiveLinkHub)
42 Объявляет — TSharedPtr<FScopedBulkDataMemoryReader> Reader = MakeShared<FScopedBulkDataMemoryReader>(BulkDataOffset, InBytesToRead, this);
43 Записывает в BulkDataOffset значение Reader->GetBulkDataOffset()
45 Возвращает Reader
```

<a id="sym-76454"></a>

## FLiveLinkHubBulkData::ResetBulkDataOffset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 48 · function

```
void FLiveLinkHubBulkData::ResetBulkDataOffset()
```

AST · строки 48–51

```
50 Записывает в BulkDataOffset значение BulkData.GetBulkDataOffsetInFile()
```

<a id="sym-76455"></a>

## FLiveLinkHubBulkData::SetBulkDataOffset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 53 · function

```
void FLiveLinkHubBulkData::SetBulkDataOffset(const int64 InNewOffset)
```

Выполняет присваивание BulkDataOffset из InNewOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в BulkDataOffset значение InNewOffset
```

<a id="sym-76456"></a>

## FLiveLinkHubBulkData::Serialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 58 · function

```
void FLiveLinkHubBulkData::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 58–62

```
60 Вызывает BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
61 Вызывает BulkData.Serialize(Ar, Owner)
```

<a id="sym-76457"></a>

## FLiveLinkHubBulkData::WriteBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 64 · function

```
void FLiveLinkHubBulkData::WriteBulkData(TArray64<uint8> & Data)
```

AST · строки 64–71

```
66 Вызывает BulkData.Lock(LOCK_READ_WRITE)
67 Вызывает BulkData.Realloc(Data.Num())
68 Объявляет — unsigned char* BulkDataPtr = BulkData.Realloc(Data.Num());
69 Вызывает FMemory::Memmove(BulkDataPtr, Data.GetData(), Data.Num())
70 Вызывает BulkData.Unlock()
```

<a id="sym-76458"></a>

## FLiveLinkHubBulkData::ReadBulkDataImpl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.cpp, строка 73 · function

```
int64 FLiveLinkHubBulkData::ReadBulkDataImpl(int64 InOffset,int64 InBytesToRead,uint8 * InMemory)
```

AST · строки 73–100

```
75 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FLiveLinkHubBulkData::ReadBulkDataImpl"), STAT_FLiveLinkHubBulkData_ReadBulkDataImpl, STATGROUP_LiveLinkHub)
77 Если (!RecordingFileReader.IsValid())
79   Вызывает check(BulkData.DoesExist())
80   Вызывает check(BulkData.CanLoadFromDisk())
81   Вызывает check(!BulkData.IsInlined())
82   Вызывает check(!BulkData.IsInSeparateFile())
83   Вызывает check(!BulkData.IsBulkDataLoaded())
85   Записывает в RecordingFileReader значение TUniquePtr<IAsyncReadFileHandle>(BulkData.OpenAsyncReadHandle())
88 Вызывает check(RecordingFileReader)
90 Объявляет — const TUniquePtr<IAsyncReadRequest> ReadRequest(RecordingFileReader->ReadRequest( InOffset, InBytesToRead, AIOP_High, nullptr, InMemory ));
97 Вызывает ReadRequest->WaitCompletion()
99 Возвращает InOffset + InBytesToRead
```

<a id="sym-76459"></a>

## FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::FScopedBulkDataMemoryReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 22 · prototype

```
FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::FScopedBulkDataMemoryReader(const int64 InOffset,const int64 InBytesToRead,FLiveLinkHubBulkData * InBulkData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76448)

<a id="sym-76460"></a>

## FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::GetMemoryReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 25 · function

```
FLargeMemoryReader & FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::GetMemoryReader() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *MemoryReader
```

<a id="sym-76461"></a>

## FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::GetBulkDataOffset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 28 · function

```
int64 FLiveLinkHubBulkData::FScopedBulkDataMemoryReader::GetBulkDataOffset() const
```

AST · строки 28–28

```
28 Возвращает LocalBulkDataOffset
```

<a id="sym-76462"></a>

## FLiveLinkHubBulkData::~FLiveLinkHubBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 39 · prototype

```
FLiveLinkHubBulkData::~FLiveLinkHubBulkData()
```

[Разбор связанной реализации](symbols-0077.md#sym-76449)

<a id="sym-76463"></a>

## FLiveLinkHubBulkData::CloseFileReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 42 · prototype

```
void FLiveLinkHubBulkData::CloseFileReader()
```

[Разбор связанной реализации](symbols-0077.md#sym-76450)

Комментарий исходника

```
Close the file reader if it is open.
```

<a id="sym-76464"></a>

## FLiveLinkHubBulkData::UnloadBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 45 · prototype

```
void FLiveLinkHubBulkData::UnloadBulkData()
```

[Разбор связанной реализации](symbols-0077.md#sym-76451)

Комментарий исходника

```
Unloads the bulk data.
```

<a id="sym-76465"></a>

## FLiveLinkHubBulkData::ReadBulkDataPrimitive

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 49 · function

```
void FLiveLinkHubBulkData::ReadBulkDataPrimitive(T & InMemory)
```

AST · строки 49–52

```
51 Вызывает ReadBulkData(sizeof(T), reinterpret_cast<uint8*>(&InMemory))
```

<a id="sym-76466"></a>

## FLiveLinkHubBulkData::ReadBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 55 · prototype

```
void FLiveLinkHubBulkData::ReadBulkData(const int64 InBytesToRead,uint8 * InMemory)
```

[Разбор связанной реализации](symbols-0077.md#sym-76452)

Комментарий исходника

```
Read bulk data at the current offset of the specified byte size and increment the file offset.
```

<a id="sym-76467"></a>

## FLiveLinkHubBulkData::CreateBulkDataMemoryReader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 58 · prototype

```
TSharedPtr<FScopedBulkDataMemoryReader> FLiveLinkHubBulkData::CreateBulkDataMemoryReader(const int64 InBytesToRead)
```

Комментарий исходника

```
Create a scoped memory reader consisting of the bulk data bytes read. Increments file offset.
```

<a id="sym-76468"></a>

## FLiveLinkHubBulkData::ResetBulkDataOffset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 61 · prototype

```
void FLiveLinkHubBulkData::ResetBulkDataOffset()
```

[Разбор связанной реализации](symbols-0077.md#sym-76454)

Комментарий исходника

```
Reset to the initial offset in the file.
```

<a id="sym-76469"></a>

## FLiveLinkHubBulkData::SetBulkDataOffset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 64 · prototype

```
void FLiveLinkHubBulkData::SetBulkDataOffset(const int64 InNewOffset)
```

[Разбор связанной реализации](symbols-0077.md#sym-76455)

Комментарий исходника

```
Manually set the bulk data offset.
```

<a id="sym-76470"></a>

## FLiveLinkHubBulkData::GetBulkDataOffset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 67 · function

```
int64 FLiveLinkHubBulkData::GetBulkDataOffset() const
```

AST · строки 67–67

```
67 Возвращает BulkDataOffset
```

<a id="sym-76471"></a>

## FLiveLinkHubBulkData::Serialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 70 · prototype

```
void FLiveLinkHubBulkData::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-0077.md#sym-76456)

Комментарий исходника

```
Call the serialize method of the bulk data, should be called when serializing the owning asset.
```

<a id="sym-76472"></a>

## FLiveLinkHubBulkData::WriteBulkData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 73 · prototype

```
void FLiveLinkHubBulkData::WriteBulkData(TArray64<uint8> & Data)
```

[Разбор связанной реализации](symbols-0077.md#sym-76457)

Комментарий исходника

```
Write to the bulk data file.
```

<a id="sym-76473"></a>

## FLiveLinkHubBulkData::ReadBulkDataImpl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Data/LiveLinkHubBulkData.h, строка 80 · prototype

```
int64 FLiveLinkHubBulkData::ReadBulkDataImpl(int64 InOffset,int64 InBytesToRead,uint8 * InMemory)
```

[Разбор связанной реализации](symbols-0077.md#sym-76458)

Комментарий исходника

```
Read bulk data at an offset of the specified byte size.
@return The new offset after reading in the bytes.
```

<a id="sym-76474"></a>

## LiveLinkHubInternalUtils::IsDistributedBuild

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 56 · function

```
bool LiveLinkHubInternalUtils::IsDistributedBuild()
```

AST · строки 56–59

```
58 Возвращает FPaths::FileExists(TEXT("../../../LiveLinkHub/LiveLinkHub.uproject"))
```

<a id="sym-76475"></a>

## LiveLinkHubInternalUtils::GetInstanceCount

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 62 · function

```
uint32 LiveLinkHubInternalUtils::GetInstanceCount()
```

AST · строки 62–81

```
64 Объявляет — FPlatformProcess::FProcEnumerator ProcIter;
66 Объявляет — const FString ExePath = FPlatformProcess::ExecutablePath();
67 Объявляет — const FString ExeFileName = FPaths::GetCleanFilename(ExePath);
69 Объявляет — uint32 InstanceCount = 0;
70 Цикл с условием — while (ProcIter.MoveNext())
72   Объявляет — FPlatformProcess::FProcEnumInfo ProcInfo = ProcIter.GetCurrent();
74   Если (ProcInfo.GetName() == ExeFileName)
76     Операция — InstanceCount++
80 Возвращает InstanceCount
```

<a id="sym-76476"></a>

## LiveLinkHubInternalUtils::GetProviderName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 84 · function

```
FString LiveLinkHubInternalUtils::GetProviderName(const FLiveLinkHubInstanceId & Id)
```

AST · строки 84–93

```
86 Объявляет — uint32 InstanceCount = GetInstanceCount();
87 Если (InstanceCount > 1)
89   Возвращает Id.ToString()
92 Возвращает TEXT("Live Link Hub")
92 Операция — ;
```

<a id="sym-76477"></a>

## FLiveLinkHub::Get

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 96 · function

```
TSharedPtr<FLiveLinkHub> FLiveLinkHub::Get()
```

AST · строки 96–105

```
98 Объявляет — TSharedPtr<FLiveLinkHub> Hub;
99 Если (FLiveLinkHubModule* LiveLinkHubModule = FModuleManager::Get().GetModulePtr<FLiveLinkHubModule>("LiveLinkHub"))
101   Записывает в Hub значение LiveLinkHubModule->GetLiveLinkHub()
104 Возвращает Hub
```

<a id="sym-76478"></a>

## FLiveLinkHub::Initialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 107 · function

```
void FLiveLinkHub::Initialize(FLiveLinkHubTicker & Ticker)
```

AST · строки 107–160

```
109 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHub::Initialize)
111 Объявляет — TSharedRef<FLiveLinkHub> LiveLinkHub = SharedThis<FLiveLinkHub>(this);
114 Если (GetDefault<ULiveLinkHubSettings>()->bTickOnGameThread)
116   Записывает в LiveLinkHubClient значение MakeShared<FLiveLinkHubClient>(LiveLinkHub)
118 Иначе
120   Записывает в LiveLinkHubClient значение MakeShared<FLiveLinkHubClient>(LiveLinkHub, Ticker.OnTick())
123 Вызывает IModularFeatures::Get().RegisterModularFeature(ILiveLinkClient::ModularFeatureName, LiveLinkHubClient.Get())
125 Записывает в SessionManager значение MakeShared<FLiveLinkHubSessionManager>()
127 Записывает в LiveLinkProvider значение MakeShared<FLiveLinkHubProvider>(SessionManager.ToSharedRef(), LiveLinkHubInternalUtils::GetProviderName(InstanceId))
128 Записывает в AutosaveHandler значение MakeShared<FLiveLinkHubAutosaveHandler>()
130 Вызывает FModuleManager::Get().LoadModule("Settings")
131 Вызывает FModuleManager::Get().LoadModule("StatusBar")
133 Записывает в CommandExecutor значение MakeUnique<FConsoleCommandExecutor>()
134 Вызывает IModularFeatures::Get().RegisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), CommandExecutor.Get())
137 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHub::InitializeControllers)
138 Записывает в RecordingController значение MakeShared<FLiveLinkHubRecordingController>()
139 Записывает в PlaybackController значение MakeShared<FLiveLinkHubPlaybackController>()
140 Записывает в RecordingListController значение MakeShared<FLiveLinkHubRecordingListController>(LiveLinkHub)
141 Записывает в ClientsController значение MakeShared<FLiveLinkHubClientsController>(LiveLinkProvider.ToSharedRef())
142 Записывает в SubjectController значение MakeShared<FLiveLinkHubSubjectController>()
145 Если (FParse::Param(FCommandLine::Get(), TEXT("Hub")))
147   Записывает в OverrideTopologyMode значение ELiveLinkTopologyMode::Hub
149 Иначе
149   Если (FParse::Param(FCommandLine::Get(), TEXT("Spoke")))
151     Записывает в OverrideTopologyMode значение ELiveLinkTopologyMode::Spoke
155 Объявляет — ILiveLinkHubMessagingModule* MessagingModule = static_cast<ILiveLinkHubMessagingModule*>(FModuleManager::Get().LoadModule("LiveLinkHubMessaging"));
156 Вызывает MessagingModule->SetHostTopologyMode(GetTopologyMode())
158 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FLiveLinkHub::InitializePostEngineInit)
159 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FLiveLinkHub::OnEnginePreExit)
```

<a id="sym-76479"></a>

## FLiveLinkHub::InitializePostEngineInit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 162 · function

```
void FLiveLinkHub::InitializePostEngineInit()
```

AST · строки 162–255

```
164 Вызывает FLiveLinkHubCommands::Register()
166 Записывает в TabManager значение FGlobalTabmanager::Get()
168 Объявляет — ILiveLinkHubMessagingModule& MessagingModule = FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
171 Вызывает MessagingModule.SetInstanceId(InstanceId)
173 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddSP(this, &FLiveLinkHub::OnModularFeatureRegistered)
175 Записывает в WindowController значение MakeShared<FLiveLinkHubWindowController>()
177 Вызывает WindowController->RestoreLayout(AsShared())
181 Вызывает AddLiveLinkHubApplicationMode("CreatorMode", MakeShared<FLiveLinkHubCreatorAppMode>(SharedThis<FLiveLinkHubApplicationBase>(this)))
182 Вызывает AddLiveLinkHubApplicationMode("PlaybackMode", MakeShared<FLiveLinkHubPlaybackAppMode>(SharedThis<FLiveLinkHubApplicationBase>(this)))
184 Перебор — for (ILiveLinkHubApplicationModeFactory* Factory : IModularFeatures::Get().GetModularFeatureImplementations<ILiveLinkHubApplicationModeFactory>(ILiveLinkHubApplicationModeFactory::ModularFeatureName))
186   Объявляет — TSharedRef<FLiveLinkHubApplicationMode> AppMode = Factory->CreateLiveLinkHubAppMode(SharedThis<FLiveLinkHubApplicationBase>(this));
187   Вызывает AddLiveLinkHubApplicationMode(AppMode->GetModeName(), MoveTemp(AppMode))
190 Вызывает SetCurrentMode("CreatorMode")
192 Вызывает DiscoverLayouts()
194 Вызывает LiveLinkHubClient->OnStaticDataReceived_AnyThread().AddSP(this, &FLiveLinkHub::OnStaticDataReceived_AnyThread)
195 Вызывает LiveLinkHubClient->OnFrameDataReceived_AnyThread().AddSP(this, &FLiveLinkHub::OnFrameDataReceived_AnyThread)
196 Вызывает LiveLinkHubClient->OnSubjectMarkedPendingKill_AnyThread().AddSP(this, &FLiveLinkHub::OnSubjectMarkedPendingKill_AnyThread)
198 Объявляет — FDelegateHandle Handle1;
199 Объявляет — FDelegateHandle Handle2;
200 Объявляет — FLiveLinkSubjectKey GlobalKey = FLiveLinkSubjectKey{ FGuid(), FLiveLinkSubjectName{ UE::LiveLink::Private::ALL_SUBJECTS_DELEGATE_TOKEN }};
201 Вызывает LiveLinkHubClient->RegisterForFrameDataReceived(GlobalKey, FOnLiveLinkSubjectStaticDataReceived::FDelegate(), FOnLiveLinkSubjectFrameDataReceived::FDelegate::CreateSP(this, &FLiveLinkHub::OnLiveLinkFrameDataReceived), Handle1, Handle2)
203 Вызывает RegisterLiveLinkHubSettings()
205 Вызывает PlaybackController->Start()
208 Записывает в MediaProfileHandler значение MakePimpl<FLiveLinkHubMediaProfileHandler>()
212 Записывает в MediaProfileChangedHandle значение IMediaProfileManager::Get().OnMediaProfileChanged().AddSP(this, &FLiveLinkHub::OnMediaProfileChanged)
215 Записывает в ObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FLiveLinkHub::OnObjectPropertyChanged)
221 Если (GEngine)
223   Записывает в CustomTimeStepChangedHandle значение GEngine->OnCustomTimeStepChanged().AddSP(this, &FLiveLinkHub::OnEngineCustomTimeStepChanged)
227   Вызывает UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine()
230 Объявляет — ILiveLinkModule& LiveLinkModule = FModuleManager::Get().GetModuleChecked<ILiveLinkModule>("LiveLink");
231 Вызывает LiveLinkModule.OnSubjectOutboundNameModified().AddSP(this, &FLiveLinkHub::OnSubjectOutboundNameModified)
233 Записывает в GIsRunning значение true
235 Если (GetDefault<ULiveLinkHubSettings>()->bEnableCrashRecovery)
237   Записывает в CrashRecoveryHandler значение MakePimpl<FLiveLinkHubCrashRecovery>()
240 Объявляет — FString SessionPath;
241 Если (FParse::Value(FCommandLine::Get(), TEXT("SessionPath="), SessionPath) && SessionPath.Len())
243   Вызывает SessionManager->RestoreSession(SessionPath)
245 Иначе
245   Если (!GetDefault<ULiveLinkHubSettings>()->StartupConfig.FilePath.IsEmpty())
247     Вызывает SessionManager->RestoreSession(GetDefault<ULiveLinkHubSettings>()->StartupConfig.FilePath)
251 Если (TSharedPtr<SDockTab> PlaybackTab = FLiveLinkHub::Get()->GetTabManager()->FindExistingLiveTab(UE::LiveLinkHub::PlaybackTabId))
253   Вызывает PlaybackTab->RequestCloseTab()
```

<a id="sym-76480"></a>

## FLiveLinkHub::OnEnginePreExit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 257 · function

```
void FLiveLinkHub::OnEnginePreExit()
```

AST · строки 257–275

```
259 Если (PlaybackController)
261   Если (ULiveLinkUAssetRecording* Recording = Cast<ULiveLinkUAssetRecording>(PlaybackController->GetRecording().Get()))
263     Вызывает Recording->UnloadRecordingData()
268 Если (CurrentAppModePtr.IsValid())
270   Вызывает CurrentAppModePtr->PreDeactivateMode()
273 Вызывает RemoveAllApplicationModes()
274 Вызывает CurrentAppModePtr.Reset()
```

<a id="sym-76481"></a>

## FLiveLinkHub::~FLiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 277 · function

```
FLiveLinkHub::~FLiveLinkHub()
```

AST · строки 277–313

```
279 Если (MediaProfileChangedHandle.IsValid() && FModuleManager::Get().IsModuleLoaded(TEXT("MediaProfile")))
282   Вызывает IMediaProfileManager::Get().OnMediaProfileChanged().Remove(MediaProfileChangedHandle)
285 Если (ObjectPropertyChangedHandle.IsValid())
287   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(ObjectPropertyChangedHandle)
290 Если (CustomTimeStepChangedHandle.IsValid() && GEngine)
292   Вызывает GEngine->OnCustomTimeStepChanged().Remove(CustomTimeStepChangedHandle)
296 Вызывает MediaProfileHandler.Reset()
298 Вызывает IModularFeatures::Get().UnregisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), CommandExecutor.Get())
299 Вызывает CommandExecutor.Reset()
301 Вызывает UnregisterLiveLinkHubSettings()
303 Вызывает RecordingController.Reset()
304 Вызывает PlaybackController.Reset()
306 Вызывает LiveLinkHubClient->OnSubjectMarkedPendingKill_AnyThread().RemoveAll(this)
307 Вызывает LiveLinkHubClient->OnFrameDataReceived_AnyThread().RemoveAll(this)
308 Вызывает LiveLinkHubClient->OnStaticDataReceived_AnyThread().RemoveAll(this)
310 Вызывает IModularFeatures::Get().UnregisterModularFeature(ILiveLinkClient::ModularFeatureName, LiveLinkHubClient.Get())
312 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-76482"></a>

## FLiveLinkHub::OnMediaProfileChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 315 · function

```
void FLiveLinkHub::OnMediaProfileChanged(UMediaProfile * PreviousProfile,UMediaProfile * NewProfile)
```

Передаёт управление UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 315–319

```
318 Вызывает UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings()
```

<a id="sym-76483"></a>

## FLiveLinkHub::OnEngineCustomTimeStepChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 321 · function

```
void FLiveLinkHub::OnEngineCustomTimeStepChanged()
```

Передаёт управление UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 321–326

```
325 Вызывает UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine()
```

<a id="sym-76484"></a>

## FLiveLinkHub::OnObjectPropertyChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 328 · function

```
void FLiveLinkHub::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 328–350

```
330 Если (!Object || PropertyChangedEvent.ChangeType == EPropertyChangeType::Unspecified)
332   Завершает вызов без значения
335 Объявляет — const UMediaProfile* ActiveProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
336 Если (!ActiveProfile)
338   Завершает вызов без значения
342 Объявляет — const bool bIsActiveProfile = (Object == ActiveProfile);
343 Объявляет — const bool bIsTimecodeProvider = (ActiveProfile->GetTimecodeProvider() && Object == ActiveProfile->GetTimecodeProvider());
344 Объявляет — const bool bIsCustomTimeStep = (ActiveProfile->GetCustomTimeStep() && Object == ActiveProfile->GetCustomTimeStep());
346 Если (bIsActiveProfile || bIsTimecodeProvider || bIsCustomTimeStep)
348   Вызывает UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings()
```

<a id="sym-76485"></a>

## FLiveLinkHub::IsInPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 352 · function

```
bool FLiveLinkHub::IsInPlayback() const
```

Возвращает результат PlaybackController->IsInPlayback без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает PlaybackController->IsInPlayback()
```

<a id="sym-76486"></a>

## FLiveLinkHub::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 357 · function

```
bool FLiveLinkHub::IsRecording() const
```

Возвращает результат RecordingController->IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает RecordingController->IsRecording()
```

<a id="sym-76487"></a>

## FLiveLinkHub::GetRootWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 362 · function

```
TSharedRef<SWindow> FLiveLinkHub::GetRootWindow() const
```

AST · строки 362–365

```
364 Возвращает WindowController->GetRootWindow().ToSharedRef()
```

<a id="sym-76488"></a>

## FLiveLinkHub::GetLiveLinkProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 367 · function

```
TSharedPtr<FLiveLinkHubProvider> FLiveLinkHub::GetLiveLinkProvider() const
```

AST · строки 367–370

```
369 Возвращает LiveLinkProvider
```

<a id="sym-76489"></a>

## FLiveLinkHub::GetClientsController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 372 · function

```
TSharedPtr<FLiveLinkHubClientsController> FLiveLinkHub::GetClientsController() const
```

AST · строки 372–375

```
374 Возвращает ClientsController
```

<a id="sym-76490"></a>

## FLiveLinkHub::GetSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 377 · function

```
TSharedPtr<ILiveLinkHubSessionManager> FLiveLinkHub::GetSessionManager() const
```

AST · строки 377–380

```
379 Возвращает SessionManager
```

<a id="sym-76491"></a>

## FLiveLinkHub::GetAutosaveHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 382 · function

```
TSharedPtr<FLiveLinkHubAutosaveHandler> FLiveLinkHub::GetAutosaveHandler() const
```

AST · строки 382–385

```
384 Возвращает AutosaveHandler
```

<a id="sym-76492"></a>

## FLiveLinkHub::GetRecordingController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 387 · function

```
TSharedPtr<FLiveLinkHubRecordingController> FLiveLinkHub::GetRecordingController() const
```

AST · строки 387–390

```
389 Возвращает RecordingController
```

<a id="sym-76493"></a>

## FLiveLinkHub::GetRecordingListController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 392 · function

```
TSharedPtr<FLiveLinkHubRecordingListController> FLiveLinkHub::GetRecordingListController() const
```

AST · строки 392–395

```
394 Возвращает RecordingListController
```

<a id="sym-76494"></a>

## FLiveLinkHub::GetPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 397 · function

```
TSharedPtr<FLiveLinkHubPlaybackController> FLiveLinkHub::GetPlaybackController() const
```

AST · строки 397–400

```
399 Возвращает PlaybackController
```

<a id="sym-76495"></a>

## FLiveLinkHub::GetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 402 · function

```
ELiveLinkTopologyMode FLiveLinkHub::GetTopologyMode() const
```

AST · строки 402–418

```
404 Если (OverrideTopologyMode)
406   Возвращает *OverrideTopologyMode
409 Если (SessionManager)
411   Если (TSharedPtr<ILiveLinkHubSession> CurrentSession = SessionManager->GetCurrentSession())
413     Возвращает CurrentSession->GetTopologyMode()
417 Возвращает ELiveLinkTopologyMode::Hub
```

<a id="sym-76496"></a>

## FLiveLinkHub::SetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 420 · function

```
void FLiveLinkHub::SetTopologyMode(ELiveLinkTopologyMode Mode)
```

AST · строки 420–457

```
422 Вызывает checkf(!OverrideTopologyMode, TEXT("Can't set topology mode at runtime if it was set through the command line."))
424 Если (Mode != GetTopologyMode())
426   Объявляет — ILiveLinkHubMessagingModule& MessagingModule = FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
429   Вызывает MessagingModule.SetHostTopologyMode(Mode)
431   Если (SessionManager)
433     Если (TSharedPtr<ILiveLinkHubSession> CurrentSession = SessionManager->GetCurrentSession())
435       Вызывает CurrentSession->SetTopologyMode(Mode)
439   Если (Mode == ELiveLinkTopologyMode::Spoke)
442     Объявляет — constexpr bool bEvenIfPendingKill = true;
443     Перебор — for (const FGuid& Source : LiveLinkHubClient->GetSources(bEvenIfPendingKill))
445       Если (ULiveLinkSourceSettings* Settings = LiveLinkHubClient->GetSourceSettings(Source))
447         Если (Settings->IsA<ULiveLinkHubMessageBusSourceSettings>())
449           Вызывает LiveLinkHubClient->RemoveSource(Source)
455   Вызывает TopologyModeChangedDelegate.Broadcast(Mode)
```

<a id="sym-76497"></a>

## FLiveLinkHub::ToggleTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 459 · function

```
void FLiveLinkHub::ToggleTopologyMode()
```

AST · строки 459–470

```
461 Объявляет — ELiveLinkTopologyMode CurrentMode = GetTopologyMode();
462 Если (CurrentMode == ELiveLinkTopologyMode::Hub)
464   Вызывает SetTopologyMode(ELiveLinkTopologyMode::Spoke)
466 Иначе
468   Вызывает SetTopologyMode(ELiveLinkTopologyMode::Hub)
```

<a id="sym-76498"></a>

## FLiveLinkHub::CanSetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 472 · function

```
bool FLiveLinkHub::CanSetTopologyMode() const
```

AST · строки 472–476

```
475 Возвращает !OverrideTopologyMode.IsSet()
```

<a id="sym-76499"></a>

## FLiveLinkHub::UpgradeAndSaveRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 478 · function

```
void FLiveLinkHub::UpgradeAndSaveRecording(ULiveLinkUAssetRecording * InRecording,bool bUpgradeInPlace)
```

AST · строки 478–482

```
480 Вызывает GetPlaybackController()->OnPlaybackReady().AddSP(this, &FLiveLinkHub::OnPlaybackReadyForUpgrade, bUpgradeInPlace)
481 Вызывает GetPlaybackController()->PreparePlayback(InRecording)
```

<a id="sym-76500"></a>

## FLiveLinkHub::MapToolkitCommands

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 484 · function

```
void FLiveLinkHub::MapToolkitCommands()
```

AST · строки 484–500

```
486 Объявляет — const FLiveLinkHubCommands& Commands = FLiveLinkHubCommands::Get();
487 Объявляет — TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
489 Вызывает CommandList->MapAction(Commands.NewConfig, FExecuteAction::CreateSP(this, &FLiveLinkHub::NewConfig), FCanExecuteAction::CreateSP(this, &FLiveLinkHub::CanCreateOrOpenConfig))
491 Вызывает CommandList->MapAction(Commands.OpenConfig, FExecuteAction::CreateSP(this, &FLiveLinkHub::OpenConfig), FCanExecuteAction::CreateSP(this, &FLiveLinkHub::CanCreateOrOpenConfig))
493 Вызывает CommandList->MapAction(Commands.SaveConfigAs, FExecuteAction::CreateSP(this, &FLiveLinkHub::SaveConfigAs))
494 Вызывает CommandList->MapAction(Commands.SaveConfig, FExecuteAction::CreateSP(this, &FLiveLinkHub::SaveConfig), FCanExecuteAction::CreateSP(this, &FLiveLinkHub::CanSaveConfig))
496 Вызывает CommandList->MapAction(Commands.OpenLogsFolder, FExecuteAction::CreateSP(this, &FLiveLinkHub::OpenLogsFolder))
497 Вызывает CommandList->MapAction(Commands.OpenAboutMenu, FExecuteAction::CreateSP(this, &FLiveLinkHub::OpenAboutMenu))
499 Вызывает FLiveLinkHubApplication::MapToolkitCommands()
```

<a id="sym-76501"></a>

## FLiveLinkHub::OnClose

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 502 · function

```
void FLiveLinkHub::OnClose()
```

AST · строки 502–512

```
505 Если (TSharedPtr<ILiveLinkHubSession> CurrentSession = SessionManager->GetCurrentSession())
508   Вызывает CurrentSession->RemoveAllClients()
511 Вызывает FWorkflowCentricApplication::OnClose()
```

<a id="sym-76502"></a>

## FLiveLinkHub::OnStaticDataReceived_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 514 · function

```
void FLiveLinkHub::OnStaticDataReceived_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,const FLiveLinkStaticDataStruct & InStaticDataStruct) const
```

AST · строки 514–520

```
516 Если (RecordingController->IsRecording())
518   Вызывает RecordingController->RecordStaticData(InSubjectKey, InRole, InStaticDataStruct)
```

<a id="sym-76503"></a>

## FLiveLinkHub::OnLiveLinkFrameDataReceived

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 522 · function

```
void FLiveLinkHub::OnLiveLinkFrameDataReceived(const FLiveLinkFrameDataStruct &) const
```

AST · строки 522–528

```
524 Если (CVarLiveLinkHubEnableTriggeredTick.GetValueOnAnyThread())
526   Вызывает OnFrameReceivedDelegate.ExecuteIfBound()
```

<a id="sym-76504"></a>

## FLiveLinkHub::OnFrameDataReceived_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 531 · function

```
void FLiveLinkHub::OnFrameDataReceived_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,const FLiveLinkFrameDataStruct & InFrameDataStruct) const
```

AST · строки 531–537

```
533 Если (RecordingController->IsRecording())
535   Вызывает RecordingController->RecordFrameData(InSubjectKey, InFrameDataStruct)
```

<a id="sym-76505"></a>

## FLiveLinkHub::OnSubjectMarkedPendingKill_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 539 · function

```
void FLiveLinkHub::OnSubjectMarkedPendingKill_AnyThread(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 539–549

```
541 Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Removed subject %ls", *InSubjectKey.SubjectName.ToString())
544 Объявляет — const FName OverridenName = LiveLinkHubClient->GetRebroadcastName(InSubjectKey);
548 Вызывает LiveLinkProvider->RemoveSubject(OverridenName)
```

<a id="sym-76506"></a>

## FLiveLinkHub::NewConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 551 · function

```
void FLiveLinkHub::NewConfig()
```

Передаёт управление SessionManager->NewSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает SessionManager->NewSession()
```

<a id="sym-76507"></a>

## FLiveLinkHub::SaveConfigAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 556 · function

```
void FLiveLinkHub::SaveConfigAs()
```

Передаёт управление SessionManager->SaveSessionAs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает SessionManager->SaveSessionAs()
```

<a id="sym-76508"></a>

## FLiveLinkHub::CanSaveConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 561 · function

```
bool FLiveLinkHub::CanSaveConfig() const
```

Возвращает результат SessionManager->CanSaveCurrentSession без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает SessionManager->CanSaveCurrentSession()
```

<a id="sym-76509"></a>

## FLiveLinkHub::SaveConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 566 · function

```
void FLiveLinkHub::SaveConfig()
```

Передаёт управление SessionManager->SaveCurrentSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает SessionManager->SaveCurrentSession()
```

<a id="sym-76510"></a>

## FLiveLinkHub::OpenConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 571 · function

```
void FLiveLinkHub::OpenConfig()
```

Передаёт управление SessionManager->RestoreSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает SessionManager->RestoreSession()
```

<a id="sym-76511"></a>

## FLiveLinkHub::CanCreateOrOpenConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 576 · function

```
bool FLiveLinkHub::CanCreateOrOpenConfig() const
```

AST · строки 576–579

```
578 Возвращает !PlaybackController->IsInPlayback()
```

<a id="sym-76512"></a>

## FLiveLinkHub::OpenLogsFolder

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 581 · function

```
void FLiveLinkHub::OpenLogsFolder()
```

AST · строки 581–586

```
583 Объявляет — const FString AbsoluteFilePath = FPaths::ConvertRelativePathToFull(FGenericPlatformOutputDevices::GetAbsoluteLogFilename());
584 Объявляет — const FString FileDirectory = FPaths::GetPath(AbsoluteFilePath);
585 Вызывает FPlatformProcess::ExploreFolder(*FileDirectory)
```

<a id="sym-76513"></a>

## FLiveLinkHub::OpenAboutMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 588 · function

```
void FLiveLinkHub::OpenAboutMenu()
```

AST · строки 588–603

```
590 Объявляет — const FText AboutWindowTitle = LOCTEXT("AboutLiveLinkHub", "About Live Link Hub");
592 Объявляет — TSharedPtr<SWindow> AboutWindow = SNew(SWindow) .Title(AboutWindowTitle) .ClientSize(FVector2D(720.f, 538.f)) .SupportsMaximize(false).SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) [ SNew(SAboutScreen) ];
602 Вызывает FSlateApplication::Get().AddWindow(AboutWindow.ToSharedRef())
```

<a id="sym-76514"></a>

## FLiveLinkHub::OnModularFeatureRegistered

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 605 · function

```
void FLiveLinkHub::OnModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 605–614

```
607 Если (Type == ILiveLinkHubApplicationModeFactory::ModularFeatureName)
609   Объявляет — ILiveLinkHubApplicationModeFactory* Factory = static_cast<ILiveLinkHubApplicationModeFactory*>(ModularFeature);
611   Объявляет — TSharedRef<FLiveLinkHubApplicationMode> AppMode = Factory->CreateLiveLinkHubAppMode(SharedThis<FLiveLinkHubApplicationBase>(this));
612   Вызывает AddLiveLinkHubApplicationMode(AppMode->GetModeName(), MoveTemp(AppMode))
```

<a id="sym-76515"></a>

## FLiveLinkHub::OnSubjectOutboundNameModified

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 616 · function

```
void FLiveLinkHub::OnSubjectOutboundNameModified(const FLiveLinkSubjectKey & SubjectKey,const FString & PreviousOutboundName,const FString & NewOutboundName) const
```

AST · строки 616–638

```
618 Вызывает LiveLinkProvider->SendClearSubjectToConnections(*PreviousOutboundName)
620 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
623 Объявляет — TPair<UClass*, FLiveLinkStaticDataStruct*> StaticData = LiveLinkProvider->GetLastSubjectStaticDataStruct(*PreviousOutboundName);
624 Если (StaticData.Key && StaticData.Value)
626   Объявляет — FLiveLinkStaticDataStruct StaticDataCopy;
627   Вызывает StaticDataCopy.InitializeWith(*StaticData.Value)
629   Объявляет — TMap<FName, FString> ExtraAnnotations;
631   Объявляет — const FText OriginalSourceType = LiveLinkHubClient->GetSourceType(SubjectKey.Source);
632   Вызывает ExtraAnnotations.Add(FLiveLinkMessageAnnotation::OriginalSourceAnnotation, OriginalSourceType.ToString())
633   Вызывает LiveLinkProvider->UpdateSubjectStaticData(*NewOutboundName, StaticData.Key, MoveTemp(StaticDataCopy), ExtraAnnotations)
637 Вызывает LiveLinkProvider->RemoveSubject(*PreviousOutboundName)
```

<a id="sym-76516"></a>

## FLiveLinkHub::OnPlaybackReadyForUpgrade

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 640 · function

```
void FLiveLinkHub::OnPlaybackReadyForUpgrade(bool bUpgradeInPlace)
```

AST · строки 640–674

```
642 Если (!PlaybackController || !RecordingController || !PlaybackController->GetRecording())
644   Завершает вызов без значения
647 Вызывает PlaybackController->OnPlaybackReady().RemoveAll(this)
649 Объявляет — FString RecordingPath = PlaybackController->GetRecording()->GetPackage()->GetPathName();
650 Если (!bUpgradeInPlace)
653   Объявляет — const FString DefaultName = PlaybackController->GetRecording()->GetName() + TEXT("_copy");
654   Если (!RecordingController->OpenSaveAsPrompt(RecordingPath, DefaultName))
656     Вызывает PlaybackController->EjectAndUnload()
657     Завершает вызов без значения
661 Объявляет — ULiveLinkUAssetRecording* CurrentRecording = CastChecked<ULiveLinkUAssetRecording>(PlaybackController->GetRecording().Get());
663 Объявляет — TWeakObjectPtr<ULiveLinkUAssetRecording> CurrentRecordingWeakPtr(CurrentRecording);
664 Вызывает CurrentRecording->GetOnRecordingFullyLoaded().BindLambda([this, CurrentRecordingWeakPtr, RecordingPath, bUpgradeInPlace]() { const TStrongObjectPtr<ULiveLinkUAssetRecording> CurrentRecordingPin = CurrentRecordingWeakPtr.Pin(); if (CurrentRecordingPin.IsValid() && RecordingController) { RecordingController->RecordFromExistingAndSave(CurrentRecordingPin.Get(), RecordingPath, bUpgradeInPlace); } })
673 Вызывает CurrentRecording->LoadEntireRecordingForUpgrade()
```

<a id="sym-76517"></a>

## FLiveLinkHub::OnPlaybackReadyForUpgrade::__anonb32ca7750102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 665 · function

```
FLiveLinkHub::OnPlaybackReadyForUpgrade::__anonb32ca7750102()
```

Лямбда AST · строки 665–671

```
664 Захват лямбды — [this, CurrentRecordingWeakPtr, RecordingPath, bUpgradeInPlace]
666 Объявляет — const TStrongObjectPtr<ULiveLinkUAssetRecording> CurrentRecordingPin = CurrentRecordingWeakPtr.Pin();
667 Если (CurrentRecordingPin.IsValid() && RecordingController)
669   Вызывает RecordingController->RecordFromExistingAndSave(CurrentRecordingPin.Get(), RecordingPath, bUpgradeInPlace)
```

<a id="sym-76518"></a>

## FLiveLinkHub::RegisterLiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 676 · function

```
void FLiveLinkHub::RegisterLiveLinkHubSettings()
```

AST · строки 676–704

```
678 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
680   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "Live Link", LOCTEXT("EditorSettingsName", "Live Link"), LOCTEXT("EditorSettingsDescription", "Configure Live Link."), GetMutableDefault<ULiveLinkEditorSettings>() )
686   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Live Link", LOCTEXT("LiveLinkSettingsName", "Live Link"), LOCTEXT("LiveLinkDescription", "Configure Live Link."), GetMutableDefault<ULiveLinkSettings>() )
692   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Live Link Hub", LOCTEXT("LiveLinkHubSettingsName", "Live Link Hub"), LOCTEXT("LiveLinkHubDescription", "Configure Live Link Hub."), GetMutableDefault<ULiveLinkHubSettings>() )
698   Вызывает SettingsModule->RegisterSettings("Project", "Application", "Timing & Sync", LOCTEXT("LiveLinkHubTimeAndSyncName", "Timing & Sync"), LOCTEXT("LiveLinkHubTimeAndSyncNameDescription", "Configure Live Link Hub timecode and genlock settings."), GetMutableDefault<ULiveLinkHubTimeAndSyncSettings>() )
```

<a id="sym-76519"></a>

## FLiveLinkHub::UnregisterLiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.cpp, строка 706 · function

```
void FLiveLinkHub::UnregisterLiveLinkHubSettings()
```

AST · строки 706–715

```
708 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
710   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Live Link")
711   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Live Link")
712   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Live Link Hub")
713   Вызывает SettingsModule->UnregisterSettings("Project", "Application", "Timing & Sync")
```

<a id="sym-76520"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 32 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnTopologyModeChanged,ELiveLinkTopologyMode)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-76521"></a>

## ILiveLinkHub::~ILiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 40 · prototype

```
ILiveLinkHub::~ILiveLinkHub()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76522"></a>

## ILiveLinkHub::IsInPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 43 · prototype

```
bool ILiveLinkHub::IsInPlayback() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76523"></a>

## ILiveLinkHub::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 45 · prototype

```
bool ILiveLinkHub::IsRecording() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76524"></a>

## FLiveLinkHub::Get

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 56 · prototype

```
TSharedPtr<FLiveLinkHub> FLiveLinkHub::Get()
```

[Разбор связанной реализации](symbols-0077.md#sym-76477)

Комментарий исходника

```
Get the livelinkhub instance that's held by LiveLinkHubModule. May return a nullptr when the module is shutting down.
```

<a id="sym-76525"></a>

## FLiveLinkHub::IsInPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 61 · prototype

```
bool FLiveLinkHub::IsInPlayback() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76485)

Комментарий исходника

```
~ Begin ILiveLinkHub interface
```

<a id="sym-76526"></a>

## FLiveLinkHub::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 62 · prototype

```
bool FLiveLinkHub::IsRecording() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76486)

<a id="sym-76527"></a>

## FLiveLinkHub::Initialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 69 · prototype

```
void FLiveLinkHub::Initialize(class FLiveLinkHubTicker & Ticker)
```

[Разбор связанной реализации](symbols-0077.md#sym-76478)

Комментарий исходника

```
Initialize LiveLinkHub.
```

<a id="sym-76528"></a>

## FLiveLinkHub::GetId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 70 · function

```
const FLiveLinkHubInstanceId & FLiveLinkHub::GetId() const
```

Границы Ctags · строки 70–70

```
70 Возвращает InstanceId
```

<a id="sym-76529"></a>

## FLiveLinkHub::GetRootWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 72 · prototype

```
TSharedRef<SWindow> FLiveLinkHub::GetRootWindow() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76487)

Комментарий исходника

```
Get the root window that hosts the hub's slate application.
```

<a id="sym-76530"></a>

## FLiveLinkHub::GetLiveLinkProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 74 · prototype

```
TSharedPtr<FLiveLinkHubProvider> FLiveLinkHub::GetLiveLinkProvider() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76488)

Комментарий исходника

```
Get the livelink provider used to rebroadcast livelink data to connected UE clients.
```

<a id="sym-76531"></a>

## FLiveLinkHub::GetRecordingController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 76 · prototype

```
TSharedPtr<FLiveLinkHubRecordingController> FLiveLinkHub::GetRecordingController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76492)

Комментарий исходника

```
Get the controller that manages recording livelink data.
```

<a id="sym-76532"></a>

## FLiveLinkHub::GetRecordingListController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 78 · prototype

```
TSharedPtr<FLiveLinkHubRecordingListController> FLiveLinkHub::GetRecordingListController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76493)

Комментарий исходника

```
Get the recording list controller, that handles displaying livelink recording assets.
```

<a id="sym-76533"></a>

## FLiveLinkHub::GetPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 80 · prototype

```
TSharedPtr<FLiveLinkHubPlaybackController> FLiveLinkHub::GetPlaybackController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76494)

Комментарий исходника

```
Get the controller that manages playing back livelink data.
```

<a id="sym-76534"></a>

## FLiveLinkHub::GetClientsController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 82 · prototype

```
TSharedPtr<FLiveLinkHubClientsController> FLiveLinkHub::GetClientsController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76489)

Комментарий исходника

```
Get the controller that manages clients.
```

<a id="sym-76535"></a>

## FLiveLinkHub::GetCommandList

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 84 · function

```
TSharedPtr<FUICommandList> FLiveLinkHub::GetCommandList() const
```

Возвращает результат GetToolkitCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает GetToolkitCommands()
```

<a id="sym-76536"></a>

## FLiveLinkHub::GetSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 86 · prototype

```
TSharedPtr<ILiveLinkHubSessionManager> FLiveLinkHub::GetSessionManager() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76490)

Комментарий исходника

```
Get the session manager.
```

<a id="sym-76537"></a>

## FLiveLinkHub::GetAutosaveHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 88 · prototype

```
TSharedPtr<FLiveLinkHubAutosaveHandler> FLiveLinkHub::GetAutosaveHandler() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76491)

Комментарий исходника

```
Get the autosave handler.
```

<a id="sym-76538"></a>

## FLiveLinkHub::GetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 94 · prototype

```
ELiveLinkTopologyMode FLiveLinkHub::GetTopologyMode() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76495)

Комментарий исходника

```
Get whether the hub should act as a hub or as a spoke. 
Hubs can receive data from spokes, and transmit it to UE clients.
Spokes can only transmit data to Hubs.
```

<a id="sym-76539"></a>

## FLiveLinkHub::SetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 96 · prototype

```
void FLiveLinkHub::SetTopologyMode(ELiveLinkTopologyMode Mode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76496)

Комментарий исходника

```
Set the topology mode for this instance.
```

<a id="sym-76540"></a>

## FLiveLinkHub::ToggleTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 98 · prototype

```
void FLiveLinkHub::ToggleTopologyMode()
```

[Разбор связанной реализации](symbols-0077.md#sym-76497)

Комментарий исходника

```
Toggle the topology mode between Hub and Spoke.
```

<a id="sym-76541"></a>

## FLiveLinkHub::CanSetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 100 · prototype

```
bool FLiveLinkHub::CanSetTopologyMode() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76498)

Комментарий исходника

```
Returns whether the topology mode can change for this instance.
```

<a id="sym-76542"></a>

## FLiveLinkHub::OnTopologyModeChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 102 · function

```
FOnTopologyModeChanged & FLiveLinkHub::OnTopologyModeChanged()
```

Границы Ctags · строки 102–102

```
102 Возвращает TopologyModeChangedDelegate
```

<a id="sym-76543"></a>

## FLiveLinkHub::UpgradeAndSaveRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 107 · prototype

```
void FLiveLinkHub::UpgradeAndSaveRecording(ULiveLinkUAssetRecording * InRecording,bool bUpgradeInPlace=false)
```

[Разбор связанной реализации](symbols-0077.md#sym-76499)

Комментарий исходника

```
Upgrade a recording and save to a new file or over the existing file.
```

<a id="sym-76544"></a>

## FLiveLinkHub::OnFrameReceived

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 110 · function

```
FSimpleDelegate & FLiveLinkHub::OnFrameReceived()
```

Границы Ctags · строки 110–110

```
110 Возвращает OnFrameReceivedDelegate
```

<a id="sym-76545"></a>

## FLiveLinkHub::MapToolkitCommands

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 113 · prototype

```
void FLiveLinkHub::MapToolkitCommands()
```

[Разбор связанной реализации](symbols-0077.md#sym-76500)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-76546"></a>

## FLiveLinkHub::OnClose

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 114 · prototype

```
void FLiveLinkHub::OnClose()
```

[Разбор связанной реализации](symbols-0077.md#sym-76501)

<a id="sym-76547"></a>

## FLiveLinkHub::InitializePostEngineInit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 118 · prototype

```
void FLiveLinkHub::InitializePostEngineInit()
```

[Разбор связанной реализации](symbols-0077.md#sym-76479)

Комментарий исходника

```
Complete the initialization after core engine systems have been initialized.
```

<a id="sym-76548"></a>

## FLiveLinkHub::OnEnginePreExit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 121 · prototype

```
void FLiveLinkHub::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0077.md#sym-76480)

Комментарий исходника

```
When the engine is about to exit.
```

<a id="sym-76549"></a>

## FLiveLinkHub::OnStaticDataReceived_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 124 · prototype

```
void FLiveLinkHub::OnStaticDataReceived_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,const FLiveLinkStaticDataStruct & InStaticDataStruct) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76502)

Комментарий исходника

```
~ LiveLink Client delegates
```

<a id="sym-76550"></a>

## FLiveLinkHub::OnFrameDataReceived_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 125 · prototype

```
void FLiveLinkHub::OnFrameDataReceived_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,const FLiveLinkFrameDataStruct & InFrameDataStruct) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76504)

<a id="sym-76551"></a>

## FLiveLinkHub::OnSubjectMarkedPendingKill_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 126 · prototype

```
void FLiveLinkHub::OnSubjectMarkedPendingKill_AnyThread(const FLiveLinkSubjectKey & InSubjectKey) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76505)

<a id="sym-76552"></a>

## FLiveLinkHub::OnLiveLinkFrameDataReceived

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 129 · prototype

```
void FLiveLinkHub::OnLiveLinkFrameDataReceived(const FLiveLinkFrameDataStruct &) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76503)

Комментарий исходника

```
Called whenever LiveLinkClient receives data to wake up the LiveLink Ticker if LiveLinkHub.EnableTriggeredTick is enabled.
```

<a id="sym-76553"></a>

## FLiveLinkHub::RegisterLiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 133 · prototype

```
void FLiveLinkHub::RegisterLiveLinkHubSettings()
```

[Разбор связанной реализации](symbols-0077.md#sym-76518)

Комментарий исходника

```
Register settings relevant to the livelink hub.
```

<a id="sym-76554"></a>

## FLiveLinkHub::UnregisterLiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 135 · prototype

```
void FLiveLinkHub::UnregisterLiveLinkHubSettings()
```

[Разбор связанной реализации](symbols-0077.md#sym-76519)

Комментарий исходника

```
Unregister settings relevant to the livelink hub.
```

<a id="sym-76555"></a>

## FLiveLinkHub::NewConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 138 · prototype

```
void FLiveLinkHub::NewConfig()
```

[Разбор связанной реализации](symbols-0077.md#sym-76506)

Комментарий исходника

```
Create a new config.
```

<a id="sym-76556"></a>

## FLiveLinkHub::SaveConfigAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 141 · prototype

```
void FLiveLinkHub::SaveConfigAs()
```

[Разбор связанной реализации](symbols-0077.md#sym-76507)

Комментарий исходника

```
Save an existing config to a new file.
```

<a id="sym-76557"></a>

## FLiveLinkHub::CanSaveConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 144 · prototype

```
bool FLiveLinkHub::CanSaveConfig() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76508)

Комментарий исходника

```
Whether the Save command can be used.
```

<a id="sym-76558"></a>

## FLiveLinkHub::SaveConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 147 · prototype

```
void FLiveLinkHub::SaveConfig()
```

[Разбор связанной реализации](symbols-0077.md#sym-76509)

Комментарий исходника

```
Save the config to the current file.
```

<a id="sym-76559"></a>

## FLiveLinkHub::OpenConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 150 · prototype

```
void FLiveLinkHub::OpenConfig()
```

[Разбор связанной реализации](symbols-0077.md#sym-76510)

Комментарий исходника

```
Open an existing config.
```

<a id="sym-76560"></a>

## FLiveLinkHub::CanCreateOrOpenConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 153 · prototype

```
bool FLiveLinkHub::CanCreateOrOpenConfig() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76511)

Комментарий исходника

```
If a config can be created or loaded.
```

<a id="sym-76561"></a>

## FLiveLinkHub::OpenLogsFolder

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 156 · prototype

```
void FLiveLinkHub::OpenLogsFolder()
```

[Разбор связанной реализации](symbols-0077.md#sym-76512)

Комментарий исходника

```
Open the folder containing logs for the app.
```

<a id="sym-76562"></a>

## FLiveLinkHub::OpenAboutMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 159 · prototype

```
void FLiveLinkHub::OpenAboutMenu()
```

[Разбор связанной реализации](symbols-0077.md#sym-76513)

Комментарий исходника

```
Open the help menu.
```

<a id="sym-76563"></a>

## FLiveLinkHub::OnModularFeatureRegistered

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 162 · prototype

```
void FLiveLinkHub::OnModularFeatureRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0077.md#sym-76514)

Комментарий исходника

```
Handles adding application modes that are registered after LLH has finished initialization.
```

<a id="sym-76564"></a>

## FLiveLinkHub::OnSubjectOutboundNameModified

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 165 · prototype

```
void FLiveLinkHub::OnSubjectOutboundNameModified(const FLiveLinkSubjectKey & SubjectKey,const FString & PreviousOutboundName,const FString & NewOutboundName) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76515)

Комментарий исходника

```
Delegate called when a LiveLinkHubSubjectSettings modifies an outbound name. We need to notify connected clients of this change.
```

<a id="sym-76565"></a>

## FLiveLinkHub::OnPlaybackReadyForUpgrade

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 168 · prototype

```
void FLiveLinkHub::OnPlaybackReadyForUpgrade(bool bUpgradeInPlace)
```

[Разбор связанной реализации](symbols-0077.md#sym-76516)

Комментарий исходника

```
Callback when playback is ready because we are performing an upgrade.
```

<a id="sym-76566"></a>

## FLiveLinkHub::OnMediaProfileChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 216 · prototype

```
void FLiveLinkHub::OnMediaProfileChanged(UMediaProfile * PreviousProfile,UMediaProfile * NewProfile)
```

[Разбор связанной реализации](symbols-0077.md#sym-76482)

Комментарий исходника

```
Called when the active MediaProfile changes. Re-broadcasts timecode/genlock settings to connected clients.
```

<a id="sym-76567"></a>

## FLiveLinkHub::OnObjectPropertyChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 219 · prototype

```
void FLiveLinkHub::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0077.md#sym-76484)

Комментарий исходника

```
Called when any UObject property changes. Filters for the active MediaProfile and its timecode/genlock subobjects.
```

<a id="sym-76568"></a>

## FLiveLinkHub::OnEngineCustomTimeStepChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHub.h, строка 225 · prototype

```
void FLiveLinkHub::OnEngineCustomTimeStepChanged()
```

[Разбор связанной реализации](symbols-0077.md#sym-76483)

Комментарий исходника

```
Called when GEngine's custom time step changes. Hub shouldn't ever run with a custom timestep,
so when the MediaProfile installs its custom time step we synchronously clear it.
```

<a id="sym-76569"></a>

## ULiveLinkHubAnimationVirtualSubject::Initialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 26 · function

```
void ULiveLinkHubAnimationVirtualSubject::Initialize(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,ILiveLinkClient * InLiveLinkClient)
```

AST · строки 26–37

```
28 Вызывает ULiveLinkAnimationVirtualSubject::Initialize(InSubjectKey, InRole, InLiveLinkClient)
30 Если (OutboundName.IsEmpty())
32   Записывает в OutboundName значение InSubjectKey.SubjectName.ToString()
35 Объявляет — FLiveLinkClient* Client = &IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(FLiveLinkClient::ModularFeatureName);
36 Записывает в Source значение Client->GetSourceType(InSubjectKey.Source).ToString()
```

<a id="sym-76570"></a>

## ULiveLinkHubAnimationVirtualSubject::GetDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 39 · function

```
FText ULiveLinkHubAnimationVirtualSubject::GetDisplayName() const
```

Возвращает результат FText::FromString с аргументами OutboundName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–43

```
42 Возвращает FText::FromString(OutboundName)
```

<a id="sym-76571"></a>

## ULiveLinkHubAnimationVirtualSubject::GetRebroadcastName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 45 · function

```
FName ULiveLinkHubAnimationVirtualSubject::GetRebroadcastName() const
```

AST · строки 45–48

```
47 Возвращает *OutboundName
```

<a id="sym-76572"></a>

## ULiveLinkHubAnimationVirtualSubject::IsRebroadcasted

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 51 · function

```
bool ULiveLinkHubAnimationVirtualSubject::IsRebroadcasted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–55

```
54 Возвращает true
```

<a id="sym-76573"></a>

## ULiveLinkHubAnimationVirtualSubject::PostSkeletonRebuild

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 57 · function

```
void ULiveLinkHubAnimationVirtualSubject::PostSkeletonRebuild()
```

AST · строки 57–72

```
59 Если (HasValidStaticData())
61   Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkProvider())
64     Объявляет — const FLiveLinkSubjectFrameData& CurrentSnapshot = GetFrameSnapshot();
66     Объявляет — FLiveLinkStaticDataStruct StaticDataCopy;
67     Вызывает StaticDataCopy.InitializeWith(CurrentSnapshot.StaticData)
69     Вызывает LiveLinkProvider->UpdateSubjectStaticData(GetRebroadcastName(), Role, MoveTemp(StaticDataCopy))
```

<a id="sym-76574"></a>

## ULiveLinkHubAnimationVirtualSubject::PreEditChange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 75 · function

```
void ULiveLinkHubAnimationVirtualSubject::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 75–83

```
77 Вызывает Super::PreEditChange(PropertyAboutToChange)
79 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubAnimationVirtualSubject, OutboundName))
81   Записывает в PreviousOutboundName значение *OutboundName
```

<a id="sym-76575"></a>

## ULiveLinkHubAnimationVirtualSubject::PostEditChangeProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubAnimationVirtualSubject.h, строка 85 · function

```
void ULiveLinkHubAnimationVirtualSubject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 85–109

```
87 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
89 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubAnimationVirtualSubject, OutboundName))
91   Если (PreviousOutboundName != *OutboundName)
93     Если (FLiveLinkHubSubjectSettingsUtils::ValidateOutboundName(OutboundName, PreviousOutboundName, OutboundName))
95       Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
96       Если (TSharedPtr<FLiveLinkHubProvider> Provider = LiveLinkHubModule.GetLiveLinkProvider())
98         Вызывает Provider->SendClearSubjectToConnections(PreviousOutboundName)
101       Вызывает FLiveLinkHubSubjectSettingsUtils::NotifyRename(PreviousOutboundName, OutboundName, SubjectKey)
103     Иначе
105       Записывает в OutboundName значение PreviousOutboundName.ToString()
```

<a id="sym-76576"></a>

## FLiveLinkHubApplication::FLiveLinkHubApplication

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 48 · function

```
FLiveLinkHubApplication::FLiveLinkHubApplication()
```

AST · строки 48–65

```
49 Инициализирует — : FLiveLinkHubApplicationBase()
51 Записывает в LayoutIni значение TEXT("LiveLinkHubLayout")
53 Вызывает FEditorDirectories::Get().LoadLastDirectories()
56 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
57 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::Before, GetToolkitCommands(), FToolBarExtensionDelegate::CreateRaw(this, &FLiveLinkHubApplication::AddToolbarExtenders) )
64 Вызывает AddToolbarExtender(Extender)
```

<a id="sym-76577"></a>

## FLiveLinkHubApplication::AddToolbarExtenders

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 67 · function

```
void FLiveLinkHubApplication::AddToolbarExtenders(FToolBarBuilder &)
```

AST · строки 67–78

```
69 Если (TSharedPtr<FApplicationMode> Mode = GetCurrentModePtr())
71   Объявляет — TArray<TSharedRef<SWidget>> Widgets = StaticCastSharedPtr<FLiveLinkHubApplicationMode>(GetCurrentModePtr())->GetToolbarWidgets();
73   Перебор — for (const TSharedRef<SWidget>& Widget : Widgets)
75     Вызывает AddToolbarWidget(Widget)
```

<a id="sym-76578"></a>

## FLiveLinkHubApplication::AddLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 80 · function

```
void FLiveLinkHubApplication::AddLiveLinkHubApplicationMode(FName ModeName,TSharedRef<FLiveLinkHubApplicationMode> Mode)
```

AST · строки 80–100

```
82 Вызывает CachedModeInfo.Add(ModeName, FLiveLinkHubAppModeInfo{ Mode->GetModeIcon(), Mode->GetDisplayName(), Mode->IsUserLayout()})
87 Объявляет — TSharedPtr<FWorkspaceItem> ModeCategory = Mode->GetCustomWindowMenuCategory();
88 Вызывает CachedModeWorkspaceCategories.Add(ModeName, ModeCategory)
89 Если (ModeCategory.IsValid())
91   Вызывает TabManager->AddLocalWorkspaceMenuItem(ModeCategory.ToSharedRef())
93 Иначе
93   Если (!DataViewsWorkspaceCategory.IsValid())
95     Записывает в DataViewsWorkspaceCategory значение FWorkspaceItem::NewGroup(LOCTEXT("LiveLinkHubCategoryLabel", "Live Link Hub"))
96     Вызывает TabManager->AddLocalWorkspaceMenuItem(DataViewsWorkspaceCategory.ToSharedRef())
99 Вызывает AddApplicationMode(ModeName, MoveTemp(Mode))
```

<a id="sym-76579"></a>

## FLiveLinkHubApplication::RemoveLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 102 · function

```
void FLiveLinkHubApplication::RemoveLiveLinkHubApplicationMode(FName ModeName)
```

AST · строки 102–107

```
104 Вызывает CachedModeInfo.Remove(ModeName)
105 Вызывает CachedModeWorkspaceCategories.Remove(ModeName)
106 Вызывает RemoveApplicationMode(ModeName)
```

<a id="sym-76580"></a>

## FLiveLinkHubApplication::PushTabFactories

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 109 · function

```
void FLiveLinkHubApplication::PushTabFactories(const FWorkflowAllowedTabSet & FactorySetToPush,TSharedPtr<FLiveLinkHubApplicationMode> ApplicationMode)
```

AST · строки 109–128

```
111 Вызывает check(TabManager.IsValid())
116 Объявляет — const TSharedPtr<FWorkspaceItem>* Cached = CachedModeWorkspaceCategories.Find(ApplicationMode->GetModeName());
117 Объявляет — TSharedPtr<FWorkspaceItem> Category = (Cached && Cached->IsValid()) ? *Cached : DataViewsWorkspaceCategory;
118 Вызывает ensureMsgf(Category.IsValid(), TEXT("PushTabFactories called before any mode was registered. Tabs will have no workspace group in the Window menu"))
120 Цикл — for (auto FactoryIt = FactorySetToPush.CreateConstIterator(); FactoryIt; ++FactoryIt)
122   Объявляет — FTabSpawnerEntry& SpawnerEntry = FactoryIt.Value()->RegisterTabSpawner(TabManager.ToSharedRef(), ApplicationMode.Get());
123   Если (Category.IsValid())
125     Вызывает SpawnerEntry.SetGroup(Category.ToSharedRef())
```

<a id="sym-76581"></a>

## FLiveLinkHubApplication::AddApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 130 · function

```
void FLiveLinkHubApplication::AddApplicationMode(FName ModeName,TSharedRef<FApplicationMode> Mode)
```

AST · строки 130–135

```
133 Вызывает Mode->RegisterTabFactoriesWithManager(TabManager)
134 Вызывает FWorkflowCentricApplication::AddApplicationMode(ModeName, MoveTemp(Mode))
```

<a id="sym-76582"></a>

## FLiveLinkHubApplication::SetCurrentMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 137 · function

```
void FLiveLinkHubApplication::SetCurrentMode(FName NewMode)
```

AST · строки 137–181

```
140 Объявляет — const bool bModeAlreadyActive = CurrentAppModePtr.IsValid() && (NewMode == CurrentAppModePtr->GetModeName());
142 Если (!bModeAlreadyActive)
144   Вызывает check(TabManager.IsValid())
146   Объявляет — const TSharedPtr<FApplicationMode> NewModePtr = GetApplicationModeList().FindRef(NewMode);
148   Вызывает LayoutExtenders.Reset()
150   Если (NewModePtr.IsValid())
152     Если (NewModePtr->LayoutExtender.IsValid())
154       Вызывает LayoutExtenders.Add(NewModePtr->LayoutExtender)
158     Если (CurrentAppModePtr.IsValid())
160       Вызывает CurrentAppModePtr->PreDeactivateMode()
161       Вызывает CurrentAppModePtr->DeactivateMode()
162       Вызывает RemoveToolbarExtender(CurrentAppModePtr->GetToolbarExtender())
163       Вызывает RemoveAllToolbarWidgets()
166     Записывает в CurrentAppModePtr значение NewModePtr
169     Объявляет — const TSharedRef<FTabManager::FLayout> NewLayout = CurrentAppModePtr->ActivateMode();
170     Вызывает RestoreFromLayout(NewLayout)
173     Вызывает CurrentAppModePtr->PostActivateMode()
175     Вызывает AddToolbarExtender(NewModePtr->GetToolbarExtender())
176     Вызывает RegenerateMenusAndToolbars()
180 Вызывает AppModeChangedDelegate.Broadcast(NewMode)
```

<a id="sym-76583"></a>

## FLiveLinkHubApplication::PersistUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 183 · function

```
void FLiveLinkHubApplication::PersistUserLayout(const FString & LayoutName,const TSharedPtr<FJsonObject> & JsonLayout)
```

AST · строки 183–189

```
185 Если (FString* LayoutPath = CachedLayouts.Find(LayoutName))
187   Вызывает SaveLayoutToFile(*LayoutPath, JsonLayout)
```

<a id="sym-76584"></a>

## FLiveLinkHubApplication::SaveLayoutAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 191 · function

```
void FLiveLinkHubApplication::SaveLayoutAs()
```

AST · строки 191–233

```
193 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
195   Объявляет — const FString DefaultFile = LiveLinkHubLayoutFileUtils::LayoutDefaultFileName;
197   Объявляет — TArray<FString> SaveFileNames;
199   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
200   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
202   Объявляет — const FString DefaultSaveDir = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_SAVE);
204   Объявляет — const bool bFileSelected = DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("LiveLinkHubSaveAsTitle", "Save As").ToString(), DefaultSaveDir, DefaultFile, LiveLinkHubLayoutFileUtils::FileTypes, EFileDialogFlags::None, SaveFileNames);
213   Если (bFileSelected && SaveFileNames.Num() > 0)
215     Объявляет — const FString& SavePath = SaveFileNames[0];
218     Объявляет — FString LayoutName = FPaths::GetBaseFilename(SavePath);
219     Вызывает SaveLayoutToFile(SaveFileNames[0])
221     Вызывает CachedLayouts.Add(LayoutName, SavePath)
224     Вызывает RegisterUserLayout(LayoutName, SavePath)
226     Объявляет — ULiveLinkHubUserSettings* Settings = GetMutableDefault<ULiveLinkHubUserSettings>();
227     Вызывает Settings->LayoutDirectories.AddUnique(FPaths::GetPath(SavePath))
228     Вызывает Settings->SaveConfig()
230     Вызывает SetCurrentMode(*LayoutName)
```

<a id="sym-76585"></a>

## FLiveLinkHubApplication::LoadLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 235 · function

```
void FLiveLinkHubApplication::LoadLayout()
```

AST · строки 235–274

```
237 Объявляет — const FString DefaultFile = LiveLinkHubLayoutFileUtils::LayoutDefaultFileName;
239 Объявляет — TArray<FString> OpenFileNames;
241 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
242 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
244 Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("LiveLinkHubOpenTitle", "Open").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN), DefaultFile, LiveLinkHubLayoutFileUtils::LayoutDefaultFileName, EFileDialogFlags::None, OpenFileNames);
253 Если (bFileSelected && OpenFileNames.Num() > 0)
255   Объявляет — const FString LayoutPath = OpenFileNames[0];
256   Объявляет — ULiveLinkHubUserSettings* Settings = GetMutableDefault<ULiveLinkHubUserSettings>();
257   Вызывает Settings->LayoutDirectories.AddUnique(FPaths::GetPath(LayoutPath))
258   Вызывает Settings->SaveConfig()
260   Объявляет — FString LayoutName = FPaths::GetBaseFilename(LayoutPath);
262   Если (!CachedLayouts.Contains(LayoutName))
264     Если (RegisterUserLayout(LayoutName, LayoutPath))
266       Вызывает SetCurrentMode(*LayoutName)
269   Иначе
271     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not load layout %ls since it already exists.", *LayoutName)
```

<a id="sym-76586"></a>

## FLiveLinkHubApplication::ResetLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 276 · function

```
void FLiveLinkHubApplication::ResetLayout()
```

AST · строки 276–285

```
278 Если (TSharedPtr<FLiveLinkHubApplicationMode> CurrentMode = StaticCastSharedPtr<FLiveLinkHubApplicationMode>(GetCurrentModePtr()))
280   Объявляет — constexpr bool bLoadUserLayout = false;
281   Вызывает RestoreFromLayout(CurrentMode->GetTabLayout().ToSharedRef(), bLoadUserLayout)
282   Вызывает AddToolbarExtender(CurrentMode->GetToolbarExtender())
283   Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-76587"></a>

## FLiveLinkHubApplication::GetUserLayouts

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 287 · function

```
TArray<FString> FLiveLinkHubApplication::GetUserLayouts()
```

AST · строки 287–293

```
289 Объявляет — TArray<FString> Keys;
290 Вызывает CachedLayouts.GenerateKeyArray(Keys)
291 Вызывает Keys.Sort()
292 Возвращает Keys
```

<a id="sym-76588"></a>

## FLiveLinkHubApplication::DeleteUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 295 · function

```
void FLiveLinkHubApplication::DeleteUserLayout(const FString & LayoutName)
```

AST · строки 295–304

```
297 Если (FString* LayoutPath = CachedLayouts.Find(LayoutName))
299   Вызывает IFileManager::Get().Delete(**LayoutPath)
301   Вызывает CachedLayouts.Remove(LayoutName)
302   Вызывает RemoveLiveLinkHubApplicationMode(*LayoutName)
```

<a id="sym-76589"></a>

## FLiveLinkHubApplication::ParseUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 306 · function

```
TOptional<FLiveLinkHubUserLayout> FLiveLinkHubApplication::ParseUserLayout(const FString & LayoutPath)
```

AST · строки 306–334

```
308 Объявляет — TOptional<FLiveLinkHubUserLayout> UserLayout;
310 Объявляет — FString Result;
311 Вызывает FFileHelper::LoadFileToString(Result, *LayoutPath)
313 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(Result);
315 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShared<FJsonObject>();
316 Если (FJsonSerializer::Deserialize(Reader, RootObject))
318   Если (RootObject->HasField(TEXT("ParentMode")) && RootObject->HasField(TEXT("Layout")))
320     Объявляет — FLiveLinkHubUserLayout Layout = FLiveLinkHubUserLayout{ RootObject->GetField(TEXT("ParentMode"), EJson::String)->AsString(), RootObject->GetObjectField(TEXT("Layout")) };
321     Записывает в UserLayout значение MoveTemp(Layout)
323   Иначе
325     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Live Link Hub Layout missing ParentNode field.")
328 Иначе
330   Вызывает UE_LOGF(LogLiveLinkHub, Error, "Failed to parse livelinkhub layout.")
333 Возвращает UserLayout
```

<a id="sym-76590"></a>

## FLiveLinkHubApplication::FindApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 336 · function

```
TSharedPtr<FLiveLinkHubApplicationMode> FLiveLinkHubApplication::FindApplicationMode(const FString & ModeName)
```

AST · строки 336–346

```
338 Объявляет — const TMap<FName, TSharedPtr<FApplicationMode>>& ModeList = GetApplicationModeList();
339 Вызывает ensureMsgf(CachedModeInfo.Contains(*ModeName), TEXT("Mode was not registered with LiveLinkHubApplication."))
340 Если (TSharedPtr<FApplicationMode> AppMode = ModeList.FindRef(*ModeName))
342   Возвращает StaticCastSharedPtr<FLiveLinkHubApplicationMode>(AppMode)
345 Возвращает nullptr
```

<a id="sym-76591"></a>

## FLiveLinkHubApplication::SaveLayoutToFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 348 · function

```
void FLiveLinkHubApplication::SaveLayoutToFile(const FString & SavePath,TSharedPtr<FJsonObject> JsonLayout)
```

AST · строки 348–394

```
350 Если (SavePath.IsEmpty() && LastLayoutPath.IsEmpty())
352   Завершает вызов без значения
355 Если (!SavePath.IsEmpty())
357   Записывает в LastLayoutPath значение SavePath
360 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_SAVE, FPaths::GetPath(LastLayoutPath))
361 Вызывает FEditorDirectories::Get().SaveLastDirectories()
363 Если (!JsonLayout)
365   Объявляет — TSharedRef<FTabManager::FLayout> PersistentLayout = FLiveLinkHub::Get()->GetTabManager()->PersistLayout();
366   Записывает в JsonLayout значение PersistentLayout->ToJson()
369 Если (ensure(!LastLayoutPath.IsEmpty()))
371   Объявляет — TSharedRef<FJsonObject> LayoutJson = MakeShared<FJsonObject>();
373   Объявляет — FString ParentModeName = GetCurrentMode().ToString();
374   Если (TSharedPtr<FLiveLinkHubApplicationMode> ParentMode = FindApplicationMode(ParentModeName))
376     Если (ParentMode->IsUserLayout())
378       Записывает в ParentModeName значение StaticCastSharedPtr<FLiveLinkHubUserLayoutMode>(ParentMode)->GetParentMode()->GetModeName().ToString()
381   Вызывает LayoutJson->SetStringField(TEXT("ParentMode"), ParentModeName)
382   Вызывает LayoutJson->SetObjectField(TEXT("Layout"), JsonLayout)
384   Объявляет — FString LayoutAsString;
385   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create( &LayoutAsString );
386   Если (!FJsonSerializer::Serialize(LayoutJson, Writer))
388     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Failed save layout as Json string")
389     Завершает вызов без значения
392   Вызывает FFileHelper::SaveStringToFile(LayoutAsString, *LastLayoutPath)
```

<a id="sym-76592"></a>

## FLiveLinkHubApplication::GetModeInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 396 · function

```
TOptional<FLiveLinkHubAppModeInfo> FLiveLinkHubApplication::GetModeInfo(FName Mode) const
```

AST · строки 396–406

```
398 Объявляет — TOptional<FLiveLinkHubAppModeInfo> ModeInfo;
400 Если (const FLiveLinkHubAppModeInfo* InfoPtr = CachedModeInfo.Find(Mode))
402   Записывает в ModeInfo значение *InfoPtr
405 Возвращает ModeInfo
```

<a id="sym-76593"></a>

## FLiveLinkHubApplication::GetLayoutName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 408 · function

```
FName FLiveLinkHubApplication::GetLayoutName(FName ModeName)
```

AST · строки 408–417

```
410 Объявляет — FName Name = NAME_None;
411 Если (TSharedPtr<FApplicationMode> AppMode = GetApplicationModeList().FindRef(ModeName))
413   Записывает в Name значение StaticCastSharedPtr<FLiveLinkHubApplicationMode>(AppMode)->GetLayoutName()
416 Возвращает Name
```

<a id="sym-76594"></a>

## FLiveLinkHubApplication::GetApplicationModes

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 419 · function

```
TArray<FName> FLiveLinkHubApplication::GetApplicationModes() const
```

AST · строки 419–425

```
421 Объявляет — TArray<FName> ApplicationModeNames;
422 Вызывает CachedModeInfo.GenerateKeyArray(ApplicationModeNames)
423 Вызывает ApplicationModeNames.SetNum(Algo::RemoveIf(ApplicationModeNames, [this](FName Name) { return CachedLayouts.Contains(Name.ToString()); }))
424 Возвращает ApplicationModeNames
```

<a id="sym-76595"></a>

## FLiveLinkHubApplication::GetApplicationModes::__anon6f1b4de90102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 423 · function

```
FLiveLinkHubApplication::GetApplicationModes::__anon6f1b4de90102(FName Name)
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Возвращает CachedLayouts.Contains(Name.ToString())
```

<a id="sym-76596"></a>

## FLiveLinkHubApplication::GenerateCommonActionsToolbar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 427 · function

```
UToolMenu * FLiveLinkHubApplication::GenerateCommonActionsToolbar(FToolMenuContext & MenuContext)
```

AST · строки 427–446

```
429 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
430 Объявляет — FName ToolBarName = "AssetEditorToolbar.LiveLinkHub.CommonActions";
432 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
434 Если (!FoundMenu || !FoundMenu->IsRegistered())
436   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
437   Записывает в FoundMenu->StyleName значение "AssetEditorToolbar"
439   Объявляет — FToolMenuSection& Section = FoundMenu->AddSection("CommonActions");
441   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("AppModeSwitcher", SNew(SApplicationModeSwitcher), LOCTEXT("AppModeSwitcherLabel", "ApplicationMode Switcher")))
442   Вызывает Section.AddSeparator(NAME_None)
445 Возвращает ToolMenus->GenerateMenu(ToolBarName, MenuContext)
```

<a id="sym-76597"></a>

## FLiveLinkHubApplication::RegisterFileMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 448 · function

```
void FLiveLinkHubApplication::RegisterFileMenu(UToolMenu * Menu)
```

AST · строки 448–528

```
450 Объявляет — UToolMenu* FileMenu = Menu->AddSubMenu( "MainMenu", NAME_None, FLiveLinkHubApplicationMode::FileMenuExtensionPoint, // Prevents showing other submenus that would've been registered to File, which we don't care about. LOCTEXT("FileMenu", "File"), FText::GetEmpty() );
460 Объявляет — const TSharedPtr<const FUICommandList> HubCommands = FLiveLinkHub::Get()->GetCommandList();
462 Объявляет — FToolMenuSection& FileAssetSection = FileMenu->AddSection("FileOpen", LOCTEXT("FileOpenHeading", "Open"), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
465 Вызывает FileAssetSection.AddMenuEntryWithCommandList(FLiveLinkHubCommands::Get().NewConfig, HubCommands)
466 Вызывает FileAssetSection.AddMenuEntryWithCommandList(FLiveLinkHubCommands::Get().OpenConfig, HubCommands)
467 Вызывает FileAssetSection.AddSubMenu("RecentConfigs", LOCTEXT("RecentConfigsSubmenu", "Open Recent Configs"), LOCTEXT("RestoreConfigToolTip", "Restore a config that was auto-saved."), FNewToolMenuChoice ( FNewToolMenuDelegate::CreateLambda([](UToolMenu* ToolMenu) { auto CreateMenuEntry = [](const FLiveLinkHubSessionFile& SessionFile) { TSharedPtr<ILiveLinkHubSessionManager> SessionManager = FLiveLinkHub::Get()->GetSessionManager(); FToolUIAction ToolUIAction( FToolMenuExecuteAction::CreateLambda([SessionFile](const FToolMenuContext&) { FLiveLinkHub::Get()->GetSessionManager()->RestoreSession(SessionFile.FilePath); })); ToolUIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return !FLiveLinkHub::Get()->GetPlaybackController()->IsInPlayback(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( *SessionFile.FileName, FText::FromString(SessionFile.FileName), FText::FromString(SessionFile.LastModificationDate.ToString()), FSlateIcon(), ToolUIAction, EUserInterfaceActionType::None ); return Entry; }; // Recent config files that were saved/loaded. FToolMenuSection& RecentConfigsSection = ToolMenu->AddSection("RecentConfigs", LOCTEXT("RecentConfigsLabel", "Recent Configs")); TArray<FLiveLinkHubSessionFile> RecentFiles = GetMutableDefault<ULiveLinkHubUserSettings>()->GetRecentConfigFiles(); for (const FLiveLinkHubSessionFile& File : RecentFiles) { RecentConfigsSection.AddEntry(CreateMenuEntry(File)); } // Config files that originated from an autosave. FToolMenuSection& AutosavesSection = ToolMenu->AddSection("Autosaves", LOCTEXT("AutosaveLabel", "Autosaves")); TArray<FLiveLinkHubSessionFile> AutosaveFiles = FLiveLinkHub::Get()->GetAutosaveHandler()->GetAutosaveFiles(); for (const FLiveLinkHubSessionFile& Autosave : AutosaveFiles) { AutosavesSection.AddEntry(CreateMenuEntry(Autosave)); } }) ) )
523 Объявляет — FToolMenuSection& OpenAssetSection = FileMenu->AddSection("FileSave", LOCTEXT("FileSaveHeading", "Save"), FToolMenuInsert("FileOpen", EToolMenuInsertType::After));
525 Вызывает OpenAssetSection.AddMenuEntryWithCommandList(FLiveLinkHubCommands::Get().SaveConfig, HubCommands)
526 Вызывает OpenAssetSection.AddMenuEntryWithCommandList(FLiveLinkHubCommands::Get().SaveConfigAs, HubCommands)
```

<a id="sym-76598"></a>

## FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 471 · function

```
FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202(UToolMenu* ToolMenu)
```

Лямбда AST · строки 471–518

```
470 Захват лямбды — []
472 Объявляет — auto CreateMenuEntry = [](const FLiveLinkHubSessionFile& SessionFile) { TSharedPtr<ILiveLinkHubSessionManager> SessionManager = FLiveLinkHub::Get()->GetSessionManager(); FToolUIAction ToolUIAction( FToolMenuExecuteAction::CreateLambda([SessionFile](const FToolMenuContext&) { FLiveLinkHub::Get()->GetSessionManager()->RestoreSession(SessionFile.FilePath); })); ToolUIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return !FLiveLinkHub::Get()->GetPlaybackController()->IsInPlayback(); }); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( *SessionFile.FileName, FText::FromString(SessionFile.FileName), FText::FromString(SessionFile.LastModificationDate.ToString()), FSlateIcon(), ToolUIAction, EUserInterfaceActionType::None ); return Entry; };
500 Объявляет — FToolMenuSection& RecentConfigsSection = ToolMenu->AddSection("RecentConfigs", LOCTEXT("RecentConfigsLabel", "Recent Configs"));
502 Объявляет — TArray<FLiveLinkHubSessionFile> RecentFiles = GetMutableDefault<ULiveLinkHubUserSettings>()->GetRecentConfigFiles();
504 Перебор — for (const FLiveLinkHubSessionFile& File : RecentFiles)
506   Вызывает RecentConfigsSection.AddEntry(CreateMenuEntry(File))
510 Объявляет — FToolMenuSection& AutosavesSection = ToolMenu->AddSection("Autosaves", LOCTEXT("AutosaveLabel", "Autosaves"));
512 Объявляет — TArray<FLiveLinkHubSessionFile> AutosaveFiles = FLiveLinkHub::Get()->GetAutosaveHandler()->GetAutosaveFiles();
514 Перебор — for (const FLiveLinkHubSessionFile& Autosave : AutosaveFiles)
516   Вызывает AutosavesSection.AddEntry(CreateMenuEntry(Autosave))
```

<a id="sym-76599"></a>

## FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202::__anon6f1b4de90302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 473 · function

```
FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202::__anon6f1b4de90302(const FLiveLinkHubSessionFile& SessionFile)
```

Лямбда AST · строки 473–497

```
472 Захват лямбды — []
474 Объявляет — TSharedPtr<ILiveLinkHubSessionManager> SessionManager = FLiveLinkHub::Get()->GetSessionManager();
476 Объявляет — FToolUIAction ToolUIAction( FToolMenuExecuteAction::CreateLambda([SessionFile](const FToolMenuContext&) { FLiveLinkHub::Get()->GetSessionManager()->RestoreSession(SessionFile.FilePath); }));
482 Записывает в ToolUIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return !FLiveLinkHub::Get()->GetPlaybackController()->IsInPlayback(); })
487 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( *SessionFile.FileName, FText::FromString(SessionFile.FileName), FText::FromString(SessionFile.LastModificationDate.ToString()), FSlateIcon(), ToolUIAction, EUserInterfaceActionType::None );
496 Возвращает Entry
```

<a id="sym-76600"></a>

## FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202::__anon6f1b4de90302::__anon6f1b4de90402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 478 · function

```
FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202::__anon6f1b4de90302::__anon6f1b4de90402(const FToolMenuContext&)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [SessionFile]
479 Вызывает FLiveLinkHub::Get()->GetSessionManager()->RestoreSession(SessionFile.FilePath)
```

<a id="sym-76601"></a>

## FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202::__anon6f1b4de90302::__anon6f1b4de90502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 483 · function

```
FLiveLinkHubApplication::RegisterFileMenu::__anon6f1b4de90202::__anon6f1b4de90302::__anon6f1b4de90502(const FToolMenuContext&)
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — []
484 Возвращает !FLiveLinkHub::Get()->GetPlaybackController()->IsInPlayback()
```

<a id="sym-76602"></a>

## FLiveLinkHubApplication::RegisterMainMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 530 · function

```
void FLiveLinkHubApplication::RegisterMainMenu()
```

AST · строки 530–583

```
532 Объявляет — static const FName MainMenuName("MainFrame.MainMenu");
533 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
535 Если (ToolMenus->IsMenuRegistered(MainMenuName))
537   Завершает вызов без значения
540 Объявляет — UToolMenu* MenuBar = ToolMenus->RegisterMenu(MainMenuName, NAME_None, EMultiBoxType::MenuBar);
541 Записывает в MenuBar->StyleName значение FName("WindowMenuBar")
543 Вызывает RegisterFileMenu(MenuBar)
545 Объявляет — const bool bShowDevTools = FParse::Param(FCommandLine::Get(), TEXT("Development")) || FEngineBuildSettings::IsInternalBuild();
548 Если (bShowDevTools)
550   Объявляет — UToolMenu* ToolsEntry = MenuBar->AddSubMenu( "MainMenu", NAME_None, "Tools", LOCTEXT("ToolsMenu", "Tools"), FText::GetEmpty() );
558   Вызывает ToolsEntry->AddDynamicSection(NAME_None, FNewSectionConstructChoice{FNewToolMenuDelegateLegacy::CreateRaw(this, &FLiveLinkHubApplication::CreateToolsMenu)})
561 Объявляет — UToolMenu* WindowEntry = MenuBar->AddSubMenu( "MainMenu", NAME_None, "Window", LOCTEXT("WindowMenu", "Window"), FText::GetEmpty() );
569 Объявляет — UToolMenu* HelpEntry = MenuBar->AddSubMenu( "MainMenu", NAME_None, "Help", LOCTEXT("HelpMenu", "Help"), FText::GetEmpty() );
577 Объявляет — FToolMenuEntry OpenLogsFolderEntry = FToolMenuEntry::InitMenuEntry(FLiveLinkHubCommands::Get().OpenLogsFolder, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderOpen"));
578 Вызывает HelpEntry->AddMenuEntry(NAME_None, OpenLogsFolderEntry)
579 Объявляет — FToolMenuEntry AboutMenuEntry = FToolMenuEntry::InitMenuEntry(FLiveLinkHubCommands::Get().OpenAboutMenu, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Help"));
580 Вызывает HelpEntry->AddMenuEntry(NAME_None, AboutMenuEntry)
582 Вызывает WindowEntry->AddDynamicSection(NAME_None, FNewSectionConstructChoice{FNewToolMenuDelegateLegacy::CreateRaw(this, &FLiveLinkHubApplication::FillWindowMenu)})
```

<a id="sym-76603"></a>

## FLiveLinkHubApplication::CreateToolsMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 585 · function

```
void FLiveLinkHubApplication::CreateToolsMenu(FMenuBuilder & MenuBuilder,UToolMenu *) const
```

AST · строки 585–629

```
587 Ветка препроцессора — #if !UE_BUILD_SHIPPING
588   Вызывает MenuBuilder.BeginSection("Development", LOCTEXT("DevelopmentHeader", "Development"))
590   Ветка препроцессора — #if WITH_UNREAL_TARGET_DEVELOPER_TOOLS
591     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToolsMenu_Development_AutomationTools", "Automation Tools"), FText(), FSlateIcon(), FExecuteAction::CreateStatic([]() { ISessionFrontendModule& SessionFrontend = FModuleManager::LoadModuleChecked<ISessionFrontendModule>("SessionFrontend"); SessionFrontend.InvokeSessionFrontend(FName("AutomationPanel")); }) )
603   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToolsMenu_Development_WidgetReflector", "Widget Reflector"), FText(), FSlateIcon(), FExecuteAction::CreateStatic([]() { ISlateReflectorModule& SlateReflector = FModuleManager::LoadModuleChecked<ISlateReflectorModule>("SlateReflector"); SlateReflector.DisplayWidgetReflector(); }) )
614   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToolsMenu_Development_MesageBusTester", "Message Bus Tester"), FText(), FSlateIcon(), FExecuteAction::CreateStatic([]() { IMessageBusTesterEditorModule& Module = FModuleManager::LoadModuleChecked<IMessageBusTesterEditorModule>("MessageBusTesterEditor"); Module.DisplayMessageBusTester(); }) )
625   Вызывает MenuBuilder.EndSection()
```

<a id="sym-76604"></a>

## FLiveLinkHubApplication::CreateToolsMenu::__anon6f1b4de90602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 596 · function

```
FLiveLinkHubApplication::CreateToolsMenu::__anon6f1b4de90602()
```

Лямбда AST · строки 596–600

```
595 Захват лямбды — []
597 Объявляет — ISessionFrontendModule& SessionFrontend = FModuleManager::LoadModuleChecked<ISessionFrontendModule>("SessionFrontend");
599 Вызывает SessionFrontend.InvokeSessionFrontend(FName("AutomationPanel"))
```

<a id="sym-76605"></a>

## FLiveLinkHubApplication::CreateToolsMenu::__anon6f1b4de90702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 608 · function

```
FLiveLinkHubApplication::CreateToolsMenu::__anon6f1b4de90702()
```

Лямбда AST · строки 608–612

```
607 Захват лямбды — []
609 Объявляет — ISlateReflectorModule& SlateReflector = FModuleManager::LoadModuleChecked<ISlateReflectorModule>("SlateReflector");
611 Вызывает SlateReflector.DisplayWidgetReflector()
```

<a id="sym-76606"></a>

## FLiveLinkHubApplication::CreateToolsMenu::__anon6f1b4de90802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 619 · function

```
FLiveLinkHubApplication::CreateToolsMenu::__anon6f1b4de90802()
```

Лямбда AST · строки 619–622

```
618 Захват лямбды — []
620 Объявляет — IMessageBusTesterEditorModule& Module = FModuleManager::LoadModuleChecked<IMessageBusTesterEditorModule>("MessageBusTesterEditor");
621 Вызывает Module.DisplayMessageBusTester()
```

<a id="sym-76607"></a>

## FLiveLinkHubApplication::FillWindowMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 631 · function

```
void FLiveLinkHubApplication::FillWindowMenu(FMenuBuilder & MenuBuilder,UToolMenu *)
```

AST · строки 631–634

```
633 Вызывает GetTabManager()->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-76608"></a>

## FLiveLinkHubApplication::GetStatusBarCreationOptions

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 636 · function

```
UE::Editor::Toolbars::ECreateStatusBarOptions FLiveLinkHubApplication::GetStatusBarCreationOptions() const
```

AST · строки 636–639

```
638 Возвращает UE::Editor::Toolbars::ECreateStatusBarOptions::HideContentBrowser | UE::Editor::Toolbars::ECreateStatusBarOptions::HideSourceControl
```

<a id="sym-76609"></a>

## FLiveLinkHubApplication::CreateMenuBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 641 · function

```
TSharedPtr<SWidget> FLiveLinkHubApplication::CreateMenuBar(const TSharedPtr<FTabManager> & InTabManager,const FName InMenuName,FToolMenuContext & InToolMenuContext)
```

AST · строки 641–661

```
643 Вызывает RegisterMainMenu()
645 Вызывает InToolMenuContext.AppendCommandList(GetToolkitCommands())
647 Объявляет — USlateTabManagerContext* ContextObject = NewObject<USlateTabManagerContext>();
648 Записывает в ContextObject->TabManager значение TabManager
649 Вызывает InToolMenuContext.AddObject(ContextObject)
652 Объявляет — TSharedRef<SWidget> MenuBarWidget = UToolMenus::Get()->GenerateWidget(InMenuName, InToolMenuContext);
653 Если (MenuBarWidget != SNullWidget::NullWidget)
656   Объявляет — TSharedRef<SMultiBoxWidget> MultiBoxWidget = StaticCastSharedRef<SMultiBoxWidget>(MenuBarWidget);
657   Вызывает TabManager->SetMenuMultiBox(ConstCastSharedRef<FMultiBox>(MultiBoxWidget->GetMultiBox()), MultiBoxWidget)
660 Возвращает SNullWidget::NullWidget
```

<a id="sym-76610"></a>

## FLiveLinkHubApplication::GetToolkitName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 663 · function

```
FText FLiveLinkHubApplication::GetToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "LiveLinkHubLabel", "Live Link Hub". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает LOCTEXT("LiveLinkHubLabel", "Live Link Hub")
```

<a id="sym-76611"></a>

## FLiveLinkHubApplication::GetToolkitToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 668 · function

```
FText FLiveLinkHubApplication::GetToolkitToolTipText() const
```

Возвращает результат GetToolkitName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает GetToolkitName()
```

<a id="sym-76612"></a>

## FLiveLinkHubApplication::DiscoverLayouts

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 673 · function

```
void FLiveLinkHubApplication::DiscoverLayouts()
```

AST · строки 673–692

```
675 Объявляет — TArray<FString> Files;
677 Перебор — for (const FString& Directory : GetLayoutDirectories())
679   Вызывает IFileManager::Get().FindFiles(Files, *Directory, *LiveLinkHubLayoutFileUtils::LayoutFileExtension)
681   Перебор — for (const FString& File : Files)
683     Объявляет — FString LayoutName = File.LeftChop(LiveLinkHubLayoutFileUtils::LayoutFileExtension.Len() + 1);
685     Если (!CachedLayouts.Contains(LayoutName))
687       Объявляет — const FString LayoutFile = Directory / File;
688       Вызывает RegisterUserLayout(LayoutName, LayoutFile)
```

<a id="sym-76613"></a>

## FLiveLinkHubApplication::RegisterUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 694 · function

```
bool FLiveLinkHubApplication::RegisterUserLayout(const FString & LayoutName,const FString & LayoutPath)
```

AST · строки 694–708

```
696 Если (TOptional<FLiveLinkHubUserLayout> UserLayout = ParseUserLayout(LayoutPath))
698   Вызывает CachedLayouts.Add(LayoutName, LayoutPath)
699   Если (TSharedPtr<FLiveLinkHubApplicationMode> ParentMode = FindApplicationMode(UserLayout->ParentModeName))
701     Объявляет — TSharedRef<FLiveLinkHubUserLayoutMode> UserLayoutMode = MakeShared<FLiveLinkHubUserLayoutMode>(*LayoutName, UserLayout->JsonLayout.ToSharedRef(), ParentMode);
702     Вызывает AddLiveLinkHubApplicationMode(*LayoutName, UserLayoutMode)
704   Возвращает true
707 Возвращает false
```

<a id="sym-76614"></a>

## FLiveLinkHubApplication::GetLayoutDirectories

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.cpp, строка 710 · function

```
TArray<FString> FLiveLinkHubApplication::GetLayoutDirectories() const
```

AST · строки 710–719

```
712 Объявляет — FString UserSettingsDir = FLiveLinkHubApplication::UserSettingsDir() / TEXT("Layouts");
713 Объявляет — FString LastSaveDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_SAVE);
715 Объявляет — TArray<FString> AllPaths = { MoveTemp(UserSettingsDir), MoveTemp(LastSaveDirectory) };
716 Вызывает AllPaths.Append(GetDefault<ULiveLinkHubUserSettings>()->LayoutDirectories)
718 Возвращает AllPaths
```

<a id="sym-76615"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnApplicationModeChanged,FName)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnApplicationModeChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-76616"></a>

## FLiveLinkHubApplication::FLiveLinkHubApplication

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 28 · prototype

```
FLiveLinkHubApplication::FLiveLinkHubApplication()
```

[Разбор связанной реализации](symbols-0077.md#sym-76576)

<a id="sym-76617"></a>

## FLiveLinkHubApplication::OnApplicationModeChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 31 · function

```
FOnApplicationModeChanged & FLiveLinkHubApplication::OnApplicationModeChanged()
```

Границы Ctags · строки 31–31

```
31 Возвращает AppModeChangedDelegate
```

<a id="sym-76618"></a>

## FLiveLinkHubApplication::GetModeInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 34 · prototype

```
TOptional<FLiveLinkHubAppModeInfo> FLiveLinkHubApplication::GetModeInfo(FName ModeName) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76592)

Комментарий исходника

```
Get information about a given mode. Returns an empty optional if the mode wasn't found or if it wasn't added to the app using AddLiveLinkHubApplicationMode.
```

<a id="sym-76619"></a>

## FLiveLinkHubApplication::GetLayoutName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 37 · prototype

```
FName FLiveLinkHubApplication::GetLayoutName(FName ModeName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76593)

Комментарий исходника

```
Get the name of the TabLayout for a given mode.
```

<a id="sym-76620"></a>

## FLiveLinkHubApplication::GetApplicationModes

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 40 · prototype

```
TArray<FName> FLiveLinkHubApplication::GetApplicationModes() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76594)

Комментарий исходника

```
Get the list of modes that were registered with the app.
```

<a id="sym-76621"></a>

## FLiveLinkHubApplication::AddLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 43 · prototype

```
void FLiveLinkHubApplication::AddLiveLinkHubApplicationMode(FName ModeName,TSharedRef<FLiveLinkHubApplicationMode> Mode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76578)

Комментарий исходника

```
Add a LiveLinkHub application mode.
```

<a id="sym-76622"></a>

## FLiveLinkHubApplication::PushTabFactories

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 46 · prototype

```
void FLiveLinkHubApplication::PushTabFactories(const FWorkflowAllowedTabSet & FactorySetToPush,TSharedPtr<FLiveLinkHubApplicationMode> ApplicationMode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76580)

Комментарий исходника

```
Push tab factories for the given mode.
```

<a id="sym-76623"></a>

## FLiveLinkHubApplication::PersistUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 49 · prototype

```
void FLiveLinkHubApplication::PersistUserLayout(const FString & LayoutName,const TSharedPtr<FJsonObject> & JsonLayout)
```

[Разбор связанной реализации](symbols-0077.md#sym-76583)

Комментарий исходника

```
Save a user layout to disk.
```

<a id="sym-76624"></a>

## FLiveLinkHubApplication::SaveLayoutAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 52 · prototype

```
void FLiveLinkHubApplication::SaveLayoutAs()
```

[Разбор связанной реализации](symbols-0077.md#sym-76584)

Комментарий исходника

```
Prompt the user to save the current layout file to disk.
```

<a id="sym-76625"></a>

## FLiveLinkHubApplication::LoadLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 55 · prototype

```
void FLiveLinkHubApplication::LoadLayout()
```

[Разбор связанной реализации](symbols-0077.md#sym-76585)

Комментарий исходника

```
Prompt the user to load a layout file from disk.
```

<a id="sym-76626"></a>

## FLiveLinkHubApplication::ResetLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 58 · prototype

```
void FLiveLinkHubApplication::ResetLayout()
```

[Разбор связанной реализации](symbols-0077.md#sym-76586)

Комментарий исходника

```
Reset the current layout to its code-defined version. (Only available for non-user layouts)
```

<a id="sym-76627"></a>

## FLiveLinkHubApplication::GetUserLayouts

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 61 · prototype

```
TArray<FString> FLiveLinkHubApplication::GetUserLayouts()
```

[Разбор связанной реализации](symbols-0077.md#sym-76587)

Комментарий исходника

```
Get the list of user layouts.
```

<a id="sym-76628"></a>

## FLiveLinkHubApplication::DeleteUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 64 · prototype

```
void FLiveLinkHubApplication::DeleteUserLayout(const FString & LayoutName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76588)

Комментарий исходника

```
Delete a user layout. This will also delete the file on disk.
```

<a id="sym-76629"></a>

## FLiveLinkHubApplication::SetCurrentMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 67 · prototype

```
void FLiveLinkHubApplication::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76582)

Комментарий исходника

```
~ Begin FWorkflowCentricApplication interface
```

<a id="sym-76630"></a>

## FLiveLinkHubApplication::UserSettingsDir

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 72 · function

```
FString FLiveLinkHubApplication::UserSettingsDir()
```

AST · строки 72–76

```
74 Объявляет — static const FString UserDir = FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("LiveLinkHub"));
75 Возвращает UserDir
```

<a id="sym-76631"></a>

## FLiveLinkHubApplication::GetToolkitFName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 79 · function

```
FName FLiveLinkHubApplication::GetToolkitFName() const
```

AST · строки 79–79

```
79 Возвращает "LiveLinkHub"
```

<a id="sym-76632"></a>

## FLiveLinkHubApplication::GetBaseToolkitName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 80 · function

```
FText FLiveLinkHubApplication::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "LiveLinkHub Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает INVTEXT("LiveLinkHub Editor")
```

<a id="sym-76633"></a>

## FLiveLinkHubApplication::GetWorldCentricTabPrefix

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 81 · function

```
FString FLiveLinkHubApplication::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "LiveLinkHub". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает TEXT("LiveLinkHub")
```

<a id="sym-76634"></a>

## FLiveLinkHubApplication::GetWorldCentricTabColorScale

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 82 · function

```
FLinearColor FLiveLinkHubApplication::GetWorldCentricTabColorScale() const
```

AST · строки 82–85

```
84 Возвращает FLinearColor::White
```

<a id="sym-76635"></a>

## FLiveLinkHubApplication::GenerateCommonActionsToolbar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 89 · prototype

```
UToolMenu * FLiveLinkHubApplication::GenerateCommonActionsToolbar(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0077.md#sym-76596)

Комментарий исходника

```
~ Begin AssetEditorToolkit interface
```

<a id="sym-76636"></a>

## FLiveLinkHubApplication::GetStatusBarCreationOptions

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 90 · prototype

```
UE::Editor::Toolbars::ECreateStatusBarOptions FLiveLinkHubApplication::GetStatusBarCreationOptions() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76608)

<a id="sym-76637"></a>

## FLiveLinkHubApplication::CreateMenuBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 91 · prototype

```
TSharedPtr<SWidget> FLiveLinkHubApplication::CreateMenuBar(const TSharedPtr<FTabManager> & InTabManager,const FName InMenuName,FToolMenuContext & InToolMenuContext)
```

[Разбор связанной реализации](symbols-0077.md#sym-76609)

<a id="sym-76638"></a>

## FLiveLinkHubApplication::MapToolkitCommands

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 92 · function

```
void FLiveLinkHubApplication::MapToolkitCommands()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-76639"></a>

## FLiveLinkHubApplication::GetToolkitName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 93 · prototype

```
FText FLiveLinkHubApplication::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76610)

<a id="sym-76640"></a>

## FLiveLinkHubApplication::GetToolkitToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 94 · prototype

```
FText FLiveLinkHubApplication::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76611)

<a id="sym-76641"></a>

## FLiveLinkHubApplication::GetOverrideTabId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 95 · function

```
FName FLiveLinkHubApplication::GetOverrideTabId() const
```

AST · строки 95–95

```
95 Возвращает "LiveLinkHub"
```

<a id="sym-76642"></a>

## FLiveLinkHubApplication::DiscoverLayouts

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 99 · prototype

```
void FLiveLinkHubApplication::DiscoverLayouts()
```

[Разбор связанной реализации](symbols-0077.md#sym-76612)

Комментарий исходника

```
Iterate through layout directories to find .llhlayout files.
```

<a id="sym-76643"></a>

## FLiveLinkHubApplication::RegisterUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 102 · prototype

```
bool FLiveLinkHubApplication::RegisterUserLayout(const FString & LayoutName,const FString & LayoutFile)
```

[Разбор связанной реализации](symbols-0077.md#sym-76613)

Комментарий исходника

```
Creates a user layout app mode from a layout file.
```

<a id="sym-76644"></a>

## FLiveLinkHubApplication::AddApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 106 · prototype

```
void FLiveLinkHubApplication::AddApplicationMode(FName ModeName,TSharedRef<FApplicationMode> Mode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76581)

Комментарий исходника

```
Don't allow LiveLinkHub to call this directly since it wouldn't register the cached mode info.
```

<a id="sym-76645"></a>

## FLiveLinkHubApplication::RegisterFileMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 109 · prototype

```
void FLiveLinkHubApplication::RegisterFileMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0077.md#sym-76597)

Комментарий исходника

```
Register and populate the file menu with the config commands.
```

<a id="sym-76646"></a>

## FLiveLinkHubApplication::RegisterMainMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 111 · prototype

```
void FLiveLinkHubApplication::RegisterMainMenu()
```

[Разбор связанной реализации](symbols-0077.md#sym-76602)

Комментарий исходника

```
Create the main menu bar.
```

<a id="sym-76647"></a>

## FLiveLinkHubApplication::CreateToolsMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 113 · prototype

```
void FLiveLinkHubApplication::CreateToolsMenu(FMenuBuilder & MenuBuilder,UToolMenu *) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76603)

Комментарий исходника

```
When in dev mode, creates the tool menu that contains the widget reflector and automation window.
```

<a id="sym-76648"></a>

## FLiveLinkHubApplication::FillWindowMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 114 · prototype

```
void FLiveLinkHubApplication::FillWindowMenu(FMenuBuilder & MenuBuilder,UToolMenu *)
```

[Разбор связанной реализации](symbols-0077.md#sym-76607)

<a id="sym-76649"></a>

## FLiveLinkHubApplication::AddToolbarExtenders

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 117 · prototype

```
void FLiveLinkHubApplication::AddToolbarExtenders(FToolBarBuilder &)
```

[Разбор связанной реализации](symbols-0077.md#sym-76577)

Комментарий исходника

```
Used to populate the status toolbar with widgets of the current mode.
```

<a id="sym-76650"></a>

## FLiveLinkHubApplication::SaveLayoutToFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 120 · prototype

```
void FLiveLinkHubApplication::SaveLayoutToFile(const FString & SavePath=TEXT (""),TSharedPtr<FJsonObject> JsonLayout=TSharedPtr<FJsonObject>{})
```

[Разбор связанной реализации](symbols-0077.md#sym-76591)

Комментарий исходника

```
Persist layout and save it to the specified path.
```

<a id="sym-76651"></a>

## FLiveLinkHubApplication::GetLayoutDirectories

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 122 · prototype

```
TArray<FString> FLiveLinkHubApplication::GetLayoutDirectories() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76614)

<a id="sym-76652"></a>

## FLiveLinkHubApplication::ParseUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 125 · prototype

```
TOptional<struct FLiveLinkHubUserLayout> FLiveLinkHubApplication::ParseUserLayout(const FString & LayoutName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76589)

Комментарий исходника

```
Read the layout file and convert it to a JsonObject.
```

<a id="sym-76653"></a>

## FLiveLinkHubApplication::FindApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 128 · prototype

```
TSharedPtr<FLiveLinkHubApplicationMode> FLiveLinkHubApplication::FindApplicationMode(const FString & ModeName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76590)

Комментарий исходника

```
Get an application mode from
```

<a id="sym-76654"></a>

## FLiveLinkHubApplication::RemoveLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplication.h, строка 130 · prototype

```
void FLiveLinkHubApplication::RemoveLiveLinkHubApplicationMode(FName ModeName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76579)

<a id="sym-76655"></a>

## FLiveLinkHubApplicationMode::FLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplicationMode.cpp, строка 19 · function

```
FLiveLinkHubApplicationMode::FLiveLinkHubApplicationMode(FName InApplicationMode,FText InDisplayName,TSharedPtr<FLiveLinkHubApplicationBase> InApp)
```

AST · строки 19–27

```
20 Инициализирует — : FApplicationMode(InApplicationMode)
22 Записывает в LayoutIni значение TEXT("LiveLinkHubLayout")
23 Записывает в WeakApp значение InApp
24 Записывает в DisplayName значение InDisplayName
26 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(InDisplayName)
```

<a id="sym-76656"></a>

## FLiveLinkHubApplicationMode::GetToolbarWidgets

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplicationMode.cpp, строка 29 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubApplicationMode::GetToolbarWidgets()
```

AST · строки 29–37

```
31 Объявляет — TArray<TSharedRef<SWidget>> Widgets = GetToolbarWidgets_Impl();
34 Вызывает Widgets.Add(SNew(SLiveLinkHubSettings))
36 Возвращает Widgets
```

<a id="sym-76657"></a>

## FLiveLinkHubApplicationMode::PostActivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplicationMode.cpp, строка 39 · function

```
void FLiveLinkHubApplicationMode::PostActivateMode()
```

AST · строки 39–105

```
41 Объявляет — FToolMenuOwnerScoped OwnerScoped(GetModeName());
43 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(TEXT("LiveLinkHub.ToolBar"));
45 Объявляет — FToolMenuSection& GlobalWidgetsSection = Menu->AddSection(TEXT("GlobalWidgets"), FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
47 Объявляет — TSharedRef<SWidget> GlobalWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0, 0.0) .VAlign(VAlign_Center) [ SNew(SLiveLinkHubTopologyModeSwitcher) ];
57 Вызывает GlobalWidgetsSection.AddEntry( FToolMenuEntry::InitWidget(TEXT("TestWidget"), GlobalWidget, FText::GetEmpty(), true, false) )
61 Вызывает GlobalWidgetsSection.AddSeparator(NAME_None)
63 Объявляет — FToolMenuSection& SessionConfigSection = Menu->AddSection(TEXT("ModeWidgets"), FText::GetEmpty(), FToolMenuInsert(TEXT("GlobalWidgets"), EToolMenuInsertType::After));
65 Объявляет — TSharedRef<SHorizontalBox> ModeWidgets = SNew(SHorizontalBox);
67 Объявляет — TArray<TSharedRef<SWidget>> Widgets = GetStatusBarWidgets_Impl();
68 Перебор — for (const TSharedRef<SWidget>& Widget : Widgets)
70   Операция — ModeWidgets->AddSlot() .AutoWidth() .Padding(FMargin(0.0, 0.0, 0.0, 1.0)) .VAlign(VAlign_Center) [ Widget ]
79 Вызывает SessionConfigSection.AddEntry( FToolMenuEntry::InitWidget(TEXT("ModeWidget"), ModeWidgets, FText::GetEmpty(), true, false) )
84 Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->ExtendMenu(TEXT("AssetEditor.LiveLinkHub.ToolBar"));
86 Объявляет — FToolMenuSection& RecordingSessionSection = Toolbar->AddSection("SlateWidgets");
87 Вызывает RecordingSessionSection.AddEntry( FToolMenuEntry::InitWidget("SlateWidget", SNew(SLiveLinkRecordingSessionInfo), FText::GetEmpty(), true, false) )
90 Записывает в RecordingSessionSection.Alignment значение EToolMenuSectionAlign::Last
92 Объявляет — FToolMenuSection& TimecodeSection = Toolbar->AddSection("TimecodeWidgets", FText::GetEmpty(), FToolMenuInsert{ "SlateWidgets", EToolMenuInsertType::After });
93 Записывает в TimecodeSection.Alignment значение EToolMenuSectionAlign::Last
95 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
96 Вызывает TimecodeSection.AddEntry( FToolMenuEntry::InitWidget("RecordButton", LiveLinkHubModule.GetRecordingController()->MakeRecordToolbarEntry(), FText::GetEmpty(), true, false) )
100 Вызывает TimecodeSection.AddEntry( FToolMenuEntry::InitWidget("Timecode", SNew(SLiveLinkTimecode), FText::GetEmpty(), true, false) )
104 Вызывает Toolbar->AddSection("MediaProfile", FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::Last))
```

<a id="sym-76658"></a>

## FLiveLinkHubApplicationMode::PreDeactivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubApplicationMode.cpp, строка 107 · function

```
void FLiveLinkHubApplicationMode::PreDeactivateMode()
```

AST · строки 107–110

```
109 Вызывает UToolMenus::Get()->UnregisterOwner(GetModeName())
```

<a id="sym-76659"></a>

## FLiveLinkHubClient::~FLiveLinkHubClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 26 · function

```
FLiveLinkHubClient::~FLiveLinkHubClient()
```

AST · строки 26–30

```
28 Объявляет — constexpr bool bUseUnmappedData = true;
29 Вызывает UnregisterGlobalSubjectFramesDelegate(StaticDataAddedHandle, FrameDataAddedHandle, bUseUnmappedData)
```

<a id="sym-76660"></a>

## FLiveLinkHubClient::CacheSubjectSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 32 · function

```
void FLiveLinkHubClient::CacheSubjectSettings(const FLiveLinkSubjectKey & SubjectKey,ULiveLinkSubjectSettings * Settings) const
```

AST · строки 32–43

```
34 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(SubjectKey))
36   Объявляет — ULiveLinkSourceSettings* SourceSettings = GetSourceSettings(SubjectKey.Source);
37   Объявляет — ULiveLinkSubjectSettings* SubjectSettings = Settings;
39   Вызывает SubjectItem->GetLiveSubject()->CacheSettings(SourceSettings, SubjectSettings)
40   Вызывает SubjectItem->GetLiveSubject()->SetStaticDataAsRebroadcasted(false)
41   Вызывает BroadcastStaticDataUpdate(SubjectItem->GetLiveSubject(), SubjectItem->GetSubject()->GetRole(), SubjectItem->GetLiveSubject()->GetStaticData())
```

<a id="sym-76661"></a>

## FLiveLinkHubClient::CreateSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 45 · function

```
bool FLiveLinkHubClient::CreateSource(const FLiveLinkSourcePreset & InSourcePreset)
```

AST · строки 45–67

```
48 Если (LiveLinkHub.Pin()->IsInPlayback())
50   Объявляет — TStrongObjectPtr<ULiveLinkSourceSettings> PlaybackSourceSettings = TStrongObjectPtr<ULiveLinkSourceSettings>(NewObject<ULiveLinkSourceSettings>(GetTransientPackage(), ULiveLinkHubPlaybackSourceSettings::StaticClass()));
52   Объявляет — FLiveLinkSourcePreset ModifiedPreset = InSourcePreset;
53   Записывает в ModifiedPreset.Settings значение PlaybackSourceSettings.Get()
56   Если (InSourcePreset.Settings && InSourcePreset.Settings->Factory)
58     Записывает в PlaybackSourceSettings->ConnectionString значение InSourcePreset.Settings->Factory.GetDefaultObject()->GetSourceDisplayName().ToString()
61   Возвращает FLiveLinkClient::CreateSource(ModifiedPreset)
63 Иначе
65   Возвращает FLiveLinkClient::CreateSource(InSourcePreset)
```

<a id="sym-76662"></a>

## FLiveLinkHubClient::GetSourceStatus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 69 · function

```
FText FLiveLinkHubClient::GetSourceStatus(FGuid InEntryGuid) const
```

AST · строки 69–77

```
71 Если (LiveLinkHub.Pin()->IsInPlayback())
73   Возвращает LOCTEXT("PlaybackText", "Playback")
76 Возвращает FLiveLinkClient::GetSourceStatus(InEntryGuid)
```

<a id="sym-76663"></a>

## FLiveLinkHubClient::RemoveSubject_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 79 · function

```
void FLiveLinkHubClient::RemoveSubject_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

AST · строки 79–84

```
81 Вызывает OnSubjectMarkedPendingKill_AnyThread().Broadcast(InSubjectKey)
83 Вызывает FLiveLinkClient::RemoveSubject_AnyThread(InSubjectKey)
```

<a id="sym-76664"></a>

## FLiveLinkHubClient::AddVirtualSubject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 86 · function

```
bool FLiveLinkHubClient::AddVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey,TSubclassOf<ULiveLinkVirtualSubject> VirtualSubjectClass)
```

AST · строки 86–95

```
88 Объявляет — bool bResult = FLiveLinkClient::AddVirtualSubject(VirtualSubjectKey, VirtualSubjectClass);
89 Если (bResult)
91   Записывает в bVirtualSubjectsPresent значение true
94 Возвращает bResult
```

<a id="sym-76665"></a>

## FLiveLinkHubClient::RemoveVirtualSubject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 97 · function

```
void FLiveLinkHubClient::RemoveVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey)
```

AST · строки 97–108

```
99 Вызывает FLiveLinkClient::RemoveVirtualSubject(VirtualSubjectKey)
101 Объявляет — bool bAnyVirtualSubject = false;
102 Вызывает Collection->ForEachSubject([&bAnyVirtualSubject](const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem) { bAnyVirtualSubject = bAnyVirtualSubject || !!SubjectItem.GetVirtualSubject();; })
107 Записывает в bVirtualSubjectsPresent значение bAnyVirtualSubject
```

<a id="sym-76666"></a>

## FLiveLinkHubClient::RemoveVirtualSubject::__anon81c19a940102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 103 · function

```
FLiveLinkHubClient::RemoveVirtualSubject::__anon81c19a940102(const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&bAnyVirtualSubject]
104 Записывает в bAnyVirtualSubject значение bAnyVirtualSubject || !!SubjectItem.GetVirtualSubject()
104 Операция — ;
```

<a id="sym-76667"></a>

## FLiveLinkHubClient::GetRebroadcastLiveLinkProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 110 · function

```
TSharedPtr<ILiveLinkProvider> FLiveLinkHubClient::GetRebroadcastLiveLinkProvider() const
```

AST · строки 110–113

```
112 Возвращает FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkProvider()
```

<a id="sym-76668"></a>

## FLiveLinkHubClient::BroadcastStaticDataUpdate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 115 · function

```
void FLiveLinkHubClient::BroadcastStaticDataUpdate(FLiveLinkSubject * InLiveSubject,TSubclassOf<ULiveLinkRole> InRole,const FLiveLinkStaticDataStruct & InStaticData) const
```

AST · строки 115–118

```
117 Вызывает OnStaticDataReceivedDelegate_AnyThread.Broadcast(InLiveSubject->GetSubjectKey(), InRole, InStaticData)
```

<a id="sym-76669"></a>

## FLiveLinkHubClient::OnStaticDataAdded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 120 · function

```
void FLiveLinkHubClient::OnStaticDataAdded(FLiveLinkSubjectKey SubjectKey,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkStaticDataStruct & InStaticData)
```

Передаёт управление OnStaticDataReceivedDelegate_AnyThread.Broadcast с аргументами SubjectKey, SubjectRole, InStaticData. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает OnStaticDataReceivedDelegate_AnyThread.Broadcast(SubjectKey, SubjectRole, InStaticData)
```

<a id="sym-76670"></a>

## FLiveLinkHubClient::OnFrameDataAdded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.cpp, строка 125 · function

```
void FLiveLinkHubClient::OnFrameDataAdded(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkFrameDataStruct & InFrameData)
```

Передаёт управление OnFrameDataReceivedDelegate_AnyThread.Broadcast с аргументами InSubjectKey, InFrameData. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает OnFrameDataReceivedDelegate_AnyThread.Broadcast(InSubjectKey, InFrameData)
```

<a id="sym-76671"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 17 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnFrameDataReceived_AnyThread,const FLiveLinkSubjectKey &,const FLiveLinkFrameDataStruct &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-76672"></a>

## DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 18 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnStaticDataReceived_AnyThread,const FLiveLinkSubjectKey &,TSubclassOf<ULiveLinkRole>,const FLiveLinkStaticDataStruct &)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-76673"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 19 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnSubjectMarkedPendingKill_AnyThread,const FLiveLinkSubjectKey &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-76674"></a>

## FLiveLinkHubClient::FLiveLinkHubClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 25 · function

```
FLiveLinkHubClient::FLiveLinkHubClient(TSharedPtr<ILiveLinkHub> InLiveLinkHub,FTSSimpleMulticastDelegate & InTickingDelegate)
```

AST · строки 25–33

```
26 Инициализирует — : FLiveLinkClient(InTickingDelegate) , LiveLinkHub(MoveTemp(InLiveLinkHub))
29 Объявляет — constexpr bool bUseUnmappedData = true;
30 Вызывает RegisterGlobalSubjectFramesDelegate(FOnLiveLinkSubjectStaticDataAdded::FDelegate::CreateRaw(this, &FLiveLinkHubClient::OnStaticDataAdded), FOnLiveLinkSubjectFrameDataAdded::FDelegate::CreateRaw(this, &FLiveLinkHubClient::OnFrameDataAdded), StaticDataAddedHandle, FrameDataAddedHandle, bUseUnmappedData)
```

<a id="sym-76675"></a>

## FLiveLinkHubClient::FLiveLinkHubClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 35 · function

```
FLiveLinkHubClient::FLiveLinkHubClient(TSharedPtr<ILiveLinkHub> InLiveLinkHub)
```

AST · строки 35–43

```
36 Инициализирует — : FLiveLinkClient() , LiveLinkHub(MoveTemp(InLiveLinkHub))
39 Объявляет — constexpr bool bUseUnmappedData = true;
40 Вызывает RegisterGlobalSubjectFramesDelegate(FOnLiveLinkSubjectStaticDataAdded::FDelegate::CreateRaw(this, &FLiveLinkHubClient::OnStaticDataAdded), FOnLiveLinkSubjectFrameDataAdded::FDelegate::CreateRaw(this, &FLiveLinkHubClient::OnFrameDataAdded), StaticDataAddedHandle, FrameDataAddedHandle, bUseUnmappedData)
```

<a id="sym-76676"></a>

## FLiveLinkHubClient::~FLiveLinkHubClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 45 · prototype

```
FLiveLinkHubClient::~FLiveLinkHubClient()
```

[Разбор связанной реализации](symbols-0077.md#sym-76659)

<a id="sym-76677"></a>

## FLiveLinkHubClient::OnFrameDataReceived_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 48 · function

```
FOnFrameDataReceived_AnyThread & FLiveLinkHubClient::OnFrameDataReceived_AnyThread()
```

Границы Ctags · строки 48–51

```
50 Возвращает OnFrameDataReceivedDelegate_AnyThread
```

<a id="sym-76678"></a>

## FLiveLinkHubClient::OnStaticDataReceived_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 54 · function

```
FOnStaticDataReceived_AnyThread & FLiveLinkHubClient::OnStaticDataReceived_AnyThread()
```

Границы Ctags · строки 54–57

```
56 Возвращает OnStaticDataReceivedDelegate_AnyThread
```

<a id="sym-76679"></a>

## FLiveLinkHubClient::OnSubjectMarkedPendingKill_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 63 · function

```
FOnSubjectMarkedPendingKill_AnyThread & FLiveLinkHubClient::OnSubjectMarkedPendingKill_AnyThread()
```

Границы Ctags · строки 63–66

```
65 Возвращает OnSubjectMarkedPendingKillDelegate_AnyThread
```

<a id="sym-76680"></a>

## FLiveLinkHubClient::CacheSubjectSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 69 · prototype

```
void FLiveLinkHubClient::CacheSubjectSettings(const FLiveLinkSubjectKey & SubjectKey,ULiveLinkSubjectSettings * Settings) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76660)

Комментарий исходника

```
Cache subject settings for the subject specified by the subject key.
```

<a id="sym-76681"></a>

## FLiveLinkHubClient::CreateSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 73 · prototype

```
bool FLiveLinkHubClient::CreateSource(const FLiveLinkSourcePreset & InSourcePreset)
```

[Разбор связанной реализации](symbols-0077.md#sym-76661)

Комментарий исходника

```
~ Begin ILiveLinkClient interface
```

<a id="sym-76682"></a>

## FLiveLinkHubClient::GetSourceStatus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 74 · prototype

```
FText FLiveLinkHubClient::GetSourceStatus(FGuid InEntryGuid) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76662)

<a id="sym-76683"></a>

## FLiveLinkHubClient::RemoveSubject_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 75 · prototype

```
void FLiveLinkHubClient::RemoveSubject_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

[Разбор связанной реализации](symbols-0077.md#sym-76663)

<a id="sym-76684"></a>

## FLiveLinkHubClient::AddVirtualSubject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 76 · prototype

```
bool FLiveLinkHubClient::AddVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey,TSubclassOf<ULiveLinkVirtualSubject> VirtualSubjectClass)
```

[Разбор связанной реализации](symbols-0077.md#sym-76664)

<a id="sym-76685"></a>

## FLiveLinkHubClient::RemoveVirtualSubject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 77 · prototype

```
void FLiveLinkHubClient::RemoveVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey)
```

[Разбор связанной реализации](symbols-0077.md#sym-76665)

<a id="sym-76686"></a>

## FLiveLinkHubClient::GetRebroadcastLiveLinkProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 81 · prototype

```
TSharedPtr<ILiveLinkProvider> FLiveLinkHubClient::GetRebroadcastLiveLinkProvider() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76667)

Комментарий исходника

```
~ Begin FLiveLinkClient interface
```

<a id="sym-76687"></a>

## FLiveLinkHubClient::BroadcastStaticDataUpdate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 86 · prototype

```
void FLiveLinkHubClient::BroadcastStaticDataUpdate(FLiveLinkSubject * InLiveSubject,TSubclassOf<ULiveLinkRole> InRole,const FLiveLinkStaticDataStruct & InStaticData) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76668)

Комментарий исходника

```
Broadcast a static data update to this client's listeners.
```

<a id="sym-76688"></a>

## FLiveLinkHubClient::OnStaticDataAdded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 89 · prototype

```
void FLiveLinkHubClient::OnStaticDataAdded(FLiveLinkSubjectKey SubjectKey,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkStaticDataStruct & InStaticData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76669)

Комментарий исходника

```
~ Delegates called by LiveLinkClient
```

<a id="sym-76689"></a>

## FLiveLinkHubClient::OnFrameDataAdded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubClient.h, строка 90 · prototype

```
void FLiveLinkHubClient::OnFrameDataAdded(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76670)

<a id="sym-76690"></a>

## FLiveLinkHubCommands::FLiveLinkHubCommands

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCommands.h, строка 23 · function

```
FLiveLinkHubCommands::FLiveLinkHubCommands()
```

AST · строки 23–29

```
24 Инициализирует — : TCommands<FLiveLinkHubCommands>( "LiveLinkHub", NSLOCTEXT("Contexts", "LiveLinkHub", "Live Link Hub"), NAME_None, FAppStyle::GetAppStyleSetName() )
29 Пустое тело функции.
```

<a id="sym-76691"></a>

## FLiveLinkHubCommands::RegisterCommands

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCommands.h, строка 35 · function

```
void FLiveLinkHubCommands::RegisterCommands()
```

AST · строки 35–43

```
37 Вызывает UI_COMMAND(NewConfig, "New Config", "Create a new config", EUserInterfaceActionType::Button, FInputChord(EKeys::N, EModifierKey::Control))
38 Вызывает UI_COMMAND(OpenConfig, "Open Config...", "Open an existing config", EUserInterfaceActionType::Button, FInputChord(EKeys::O, EModifierKey::Control))
39 Вызывает UI_COMMAND(SaveConfigAs, "Save Config As...", "Save a config to a new file", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::S))
40 Вызывает UI_COMMAND(SaveConfig, "Save Config", "Save the current config", EUserInterfaceActionType::Button, FInputChord(EKeys::S, EModifierKey::Control))
41 Вызывает UI_COMMAND(OpenLogsFolder, "Open Logs Folder", "Open the folder containing the logs.", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(OpenAboutMenu, "About", "Open the About Live Link Hub window.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-76692"></a>

## FLiveLinkHubCrashRecovery::FLiveLinkHubCrashRecovery

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 20 · function

```
FLiveLinkHubCrashRecovery::FLiveLinkHubCrashRecovery()
```

AST · строки 20–33

```
23 Если (IFileManager::Get().FileExists(*CanaryFilePath))
25   Вызывает UE_LOGF(LogLiveLinkHub, Display, "Detected LiveLinkHub canary file.")
26   Вызывает ReadCanaryFile()
28 Иначе
31   Вызывает CreateCanaryFile()
```

<a id="sym-76693"></a>

## FLiveLinkHubCrashRecovery::~FLiveLinkHubCrashRecovery

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 35 · function

```
FLiveLinkHubCrashRecovery::~FLiveLinkHubCrashRecovery()
```

AST · строки 35–41

```
37 Если (bCreatedCanaryFile)
39   Вызывает DeleteCanaryFile()
```

<a id="sym-76694"></a>

## FLiveLinkHubCrashRecovery::ReadCanaryFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 45 · function

```
void FLiveLinkHubCrashRecovery::ReadCanaryFile()
```

AST с фрагментами · строки 45–82

```
47 Объявляет — TArray<uint8> FileMemory;
48 Вызывает FFileHelper::LoadFileToArray(FileMemory, *CanaryFilePath)
50 Объявляет — FMemoryReader Reader{ FileMemory };
51 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(&Reader);
52 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
53 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
55   Объявляет — uint32 PID = 0;
56   Объявляет — FString AppName;
57   Если (JsonObject->TryGetNumberField(TEXT("PID"), PID) && JsonObject->TryGetStringField(TEXT("ApplicationName"), AppName))
61     Объявляет — FProcHandle Handle = FPlatformProcess::OpenProcess(PID);
62     Операция — ON_SCOPE_EXIT{ FPlatformProcess::CloseProc(Handle); }
64     Объявляет — bool bIsProcRunning = FPlatformProcess::IsProcRunning(Handle);
65     Объявляет — bool bHandleRecycled = bIsProcRunning && AppName != FPlatformProcess::GetApplicationName(PID);
67     Если (!bIsProcRunning || bHandleRecycled)
69       Объявляет — const bool bRecoverInDev = GConfig->GetBoolOrDefault(TEXT("LiveLinkHub"), TEXT("bRecoverCrashInDev"), false, GEngineIni);
70       Если (!FPlatformMisc::IsDebuggerPresent() || bRecoverInDev)
72         Вызывает PromptRecoverLastSave(PID)
75       Вызывает DeleteCanaryFile()
78       Вызывает CreateCanaryFile()
```

<a id="sym-76695"></a>

## FLiveLinkHubCrashRecovery::CreateCanaryFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 85 · function

```
void FLiveLinkHubCrashRecovery::CreateCanaryFile()
```

AST · строки 85–109

```
87 Объявляет — const TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*CanaryFilePath));
88 Если (Ar)
90   Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
91   Объявляет — uint32 CurrentProcessId = FPlatformProcess::GetCurrentProcessId();
93   Вызывает JsonObject->SetNumberField(TEXT("PID"), FPlatformProcess::GetCurrentProcessId())
94   Объявляет — const FString ApplicationName = FPlatformProcess::GetApplicationName(CurrentProcessId);
96   Вызывает JsonObject->SetStringField(TEXT("ApplicationName"), ApplicationName)
98   Объявляет — const TSharedRef<TJsonWriter<UTF8CHAR>> JsonWriter = TJsonWriterFactory<UTF8CHAR>::Create(Ar.Get(), 0);
99   Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
101   Вызывает ensure(Ar->Close())
103   Записывает в bCreatedCanaryFile значение true
105 Иначе
107   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not read canary file (%ls) when attempting to recover from a crash.", *CanaryFilePath)
```

<a id="sym-76696"></a>

## FLiveLinkHubCrashRecovery::DeleteCanaryFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 112 · function

```
void FLiveLinkHubCrashRecovery::DeleteCanaryFile()
```

AST · строки 112–115

```
114 Вызывает IFileManager::Get().Delete(*CanaryFilePath)
```

<a id="sym-76697"></a>

## FLiveLinkHubCrashRecovery::PromptRecoverLastSave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 118 · function

```
void FLiveLinkHubCrashRecovery::PromptRecoverLastSave(uint32 ProcessId)
```

AST · строки 118–150

```
120 Если (TSharedPtr<SWindow> ParentWindow = FGlobalTabmanager::Get()->GetRootWindow())
131   Объявляет — const bool bForceBringToFront = (false || (PLATFORM_MAC));
133   Вызывает ParentWindow->HACK_ForceToFront()
134   Вызывает ParentWindow->BringToFront(bForceBringToFront)
137 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, LOCTEXT("RecoverSave", "The last instance of Live Link Hub did not close correctly.\nDo you want to recover the last save file?"), LOCTEXT("RecoverSaveTitle", "Live Link Hub closed unexpectedly.") );
144 Объявляет — const bool bRecoverLastSave = (Response == EAppReturnType::Yes);
145 Если (bRecoverLastSave)
147   Вызывает RestoreLastAutosave(ProcessId)
148   Вызывает UE_LOGF(LogLiveLinkHub, Display, "Recovering last autosave.")
```

<a id="sym-76698"></a>

## FLiveLinkHubCrashRecovery::RestoreLastAutosave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCrashRecovery.h, строка 153 · function

```
void FLiveLinkHubCrashRecovery::RestoreLastAutosave(uint32 CompatibleProcessId)
```

AST · строки 153–173

```
155 Объявляет — TArray<FLiveLinkHubSessionFile> SaveFiles = FLiveLinkHub::Get()->GetAutosaveHandler()->GetAutosaveFiles();
157 Перебор — for (const FLiveLinkHubSessionFile& File : SaveFiles)
159   Если (TStrongObjectPtr<ULiveLinkHubSessionData> SessionDataPtr = FLiveLinkHub::Get()->GetSessionManager()->ReadSessionFile(File.FilePath))
163     Если (SessionDataPtr->ProcessId == CompatibleProcessId)
165       Вызывает UE_LOGF(LogLiveLinkHub, Display, "Restoring session from save %ls", *File.FileName)
166       Вызывает FLiveLinkHub::Get()->GetSessionManager()->RestoreSession(SessionDataPtr.Get())
167       Завершает вызов без значения
172 Вызывает UE_LOGF(LogLiveLinkHub, Display, "Could not find a valid autosave file to recover from crash.")
```

<a id="sym-76699"></a>

## FLiveLinkHubDetailsTabSummoner::FLiveLinkHubDetailsTabSummoner

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 41 · function

```
FLiveLinkHubDetailsTabSummoner::FLiveLinkHubDetailsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedPtr<FLiveLinkPanelController> & InPanelController)
```

AST · строки 41–49

```
42 Инициализирует — : FWorkflowTabFactory(UE::LiveLinkHub::SourceDetailsTabId, MoveTemp(InHostingApp)) , WeakPanelController(InPanelController)
45 Записывает в TabLabel значение LOCTEXT("DetailsTabLabel", "Details")
46 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
48 Записывает в bIsSingleton значение true
```

<a id="sym-76700"></a>

## FLiveLinkHubDetailsTabSummoner::CreateTabBody

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 51 · function

```
TSharedRef<SWidget> FLiveLinkHubDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 51–60

```
53 Объявляет — TSharedRef<SWidget> DetailsWidget = SNullWidget::NullWidget;
54 Если (TSharedPtr<FLiveLinkPanelController> PanelController = WeakPanelController.Pin())
56   Записывает в DetailsWidget значение PanelController->GetCombinedDetailsWidget()
59 Возвращает DetailsWidget
```

<a id="sym-76701"></a>

## FLiveLinkHubDetailsTabSummoner::GetTabToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 62 · function

```
FText FLiveLinkHubDetailsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "SourceDetailisTabToolTip", "Displays details for the selected LiveLink source.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает LOCTEXT("SourceDetailisTabToolTip", "Displays details for the selected LiveLink source.")
```

<a id="sym-76702"></a>

## FLiveLinkHubDataDevicesTabSummoner::FLiveLinkHubDataDevicesTabSummoner

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 74 · function

```
FLiveLinkHubDataDevicesTabSummoner::FLiveLinkHubDataDevicesTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedPtr<FLiveLinkPanelController> & InPanelController)
```

AST · строки 74–82

```
75 Инициализирует — : FWorkflowTabFactory(UE::LiveLinkHub::SubjectsTabId, MoveTemp(InHostingApp)) , WeakPanelController(InPanelController)
78 Записывает в TabLabel значение LOCTEXT("DataDevicesLabel", "Data Devices")
79 Записывает в TabIcon значение FSlateIcon("LiveLinkStyle", "LiveLinkHub.Subjects.Icon")
81 Записывает в bIsSingleton значение true
```

<a id="sym-76703"></a>

## FLiveLinkHubDataDevicesTabSummoner::CreateTabBody

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 84 · function

```
TSharedRef<SWidget> FLiveLinkHubDataDevicesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 84–94

```
86 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
87 Объявляет — TSharedRef<SWidget> SubjectsView = SNullWidget::NullWidget;
88 Если (TSharedPtr<FLiveLinkPanelController> PanelController = WeakPanelController.Pin())
90   Записывает в SubjectsView значение PanelController->SubjectsView->GetWidget()
91   Возвращает SubjectsView
93 Возвращает SNullWidget::NullWidget
```

<a id="sym-76704"></a>

## FLiveLinkHubDataDevicesTabSummoner::GetTabToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 96 · function

```
FText FLiveLinkHubDataDevicesTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "DataDevicesTabToolTip", "View the list of Live Link subjects, sources, and devices.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LOCTEXT("DataDevicesTabToolTip", "View the list of Live Link subjects, sources, and devices.")
```

<a id="sym-76705"></a>

## FLiveLinkHubRecordingListTabSummoner::FLiveLinkHubRecordingListTabSummoner

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 109 · function

```
FLiveLinkHubRecordingListTabSummoner::FLiveLinkHubRecordingListTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 109–116

```
110 Инициализирует — : FWorkflowTabFactory(UE::LiveLinkHub::RecordingListTabId, MoveTemp(InHostingApp))
112 Записывает в TabLabel значение LOCTEXT("RecordingListTabLabel", "Recordings List")
113 Записывает в TabIcon значение FSlateIcon(UE::LiveLinkHub::LiveLinkStyleName, TEXT("LiveLinkHub.Playback.Icon"))
115 Записывает в bIsSingleton значение true
```

<a id="sym-76706"></a>

## FLiveLinkHubRecordingListTabSummoner::CreateTabBody

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 118 · function

```
TSharedRef<SWidget> FLiveLinkHubRecordingListTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 118–121

```
120 Возвращает FLiveLinkHub::Get()->GetRecordingListController()->MakeRecordingList()
```

<a id="sym-76707"></a>

## FLiveLinkHubRecordingListTabSummoner::GetTabToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 123 · function

```
FText FLiveLinkHubRecordingListTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "RecordingListTabToolTip", "Hosts the LiveLink recordings list.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает LOCTEXT("RecordingListTabToolTip", "Hosts the LiveLink recordings list.")
```

<a id="sym-76708"></a>

## FLiveLinkHubPlaybackTabSummoner::FLiveLinkHubPlaybackTabSummoner

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 132 · function

```
FLiveLinkHubPlaybackTabSummoner::FLiveLinkHubPlaybackTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 132–140

```
133 Инициализирует — : FWorkflowTabFactory(UE::LiveLinkHub::PlaybackTabId, MoveTemp(InHostingApp))
135 Записывает в TabLabel значение LOCTEXT("PlaybackTabLabel", "Playback")
136 Записывает в TabIcon значение FSlateIcon(UE::LiveLinkHub::LiveLinkStyleName, TEXT("LiveLinkHub.Playback.Icon"))
137 Записывает в bShouldAutosize значение true
139 Записывает в bIsSingleton значение true
```

<a id="sym-76709"></a>

## FLiveLinkHubPlaybackTabSummoner::CreateTabBody

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 142 · function

```
TSharedRef<SWidget> FLiveLinkHubPlaybackTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 142–145

```
144 Возвращает FLiveLinkHub::Get()->GetPlaybackController()->GetPlaybackWidget()
```

<a id="sym-76710"></a>

## FLiveLinkHubPlaybackTabSummoner::GetTabToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 147 · function

```
FText FLiveLinkHubPlaybackTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "PlaybackTabToolTip", "Hosts the LiveLink recording playback functionality.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает LOCTEXT("PlaybackTabToolTip", "Hosts the LiveLink recording playback functionality.")
```

<a id="sym-76711"></a>

## FLiveLinkHubClientsTabSummoner::FLiveLinkHubClientsTabSummoner

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 156 · function

```
FLiveLinkHubClientsTabSummoner::FLiveLinkHubClientsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 156–163

```
157 Инициализирует — : FWorkflowTabFactory(UE::LiveLinkHub::ClientsTabId, MoveTemp(InHostingApp))
159 Записывает в TabLabel значение LOCTEXT("ClientsTabLabel", "Clients")
160 Записывает в TabIcon значение FSlateIcon("LiveLinkStyle", "LiveLinkHub.Clients.Icon")
162 Записывает в bIsSingleton значение true
```

<a id="sym-76712"></a>

## FLiveLinkHubClientsTabSummoner::CreateTabBody

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 165 · function

```
TSharedRef<SWidget> FLiveLinkHubClientsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 165–171

```
167 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
168 Объявляет — TSharedPtr<FLiveLinkHubClientsController> ClientsController = LiveLinkHubModule.GetLiveLinkHub()->GetClientsController();
170 Возвращает ClientsController->MakeClientsView()
```

<a id="sym-76713"></a>

## FLiveLinkHubClientsTabSummoner::GetTabToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 173 · function

```
FText FLiveLinkHubClientsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ClientsTabToolTip", "Displays the list of connected Unreal Editor instances.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает LOCTEXT("ClientsTabToolTip", "Displays the list of connected Unreal Editor instances.")
```

<a id="sym-76714"></a>

## FLiveLinkHubClientDetailsTabSummoner::FLiveLinkHubClientDetailsTabSummoner

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 182 · function

```
FLiveLinkHubClientDetailsTabSummoner::FLiveLinkHubClientDetailsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 182–189

```
183 Инициализирует — : FWorkflowTabFactory(UE::LiveLinkHub::ClientDetailsTabId, MoveTemp(InHostingApp))
185 Записывает в TabLabel значение LOCTEXT("ClientDetailsTabLabel", "Client Details")
186 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
188 Записывает в bIsSingleton значение true
```

<a id="sym-76715"></a>

## FLiveLinkHubClientDetailsTabSummoner::CreateTabBody

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 191 · function

```
TSharedRef<SWidget> FLiveLinkHubClientDetailsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 191–197

```
193 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
194 Объявляет — TSharedPtr<FLiveLinkHubClientsController> ClientsController = LiveLinkHubModule.GetLiveLinkHub()->GetClientsController();
196 Возвращает ClientsController->MakeClientDetailsView()
```

<a id="sym-76716"></a>

## FLiveLinkHubClientDetailsTabSummoner::GetTabToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 199 · function

```
FText FLiveLinkHubClientDetailsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "ClientDetailsTabToolTip", "Displays details for the selected client.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LOCTEXT("ClientDetailsTabToolTip", "Displays details for the selected client.")
```

<a id="sym-76717"></a>

## FLiveLinkHubCreatorAppMode::FLiveLinkHubCreatorAppMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 209 · function

```
FLiveLinkHubCreatorAppMode::FLiveLinkHubCreatorAppMode(TSharedPtr<FLiveLinkHubApplicationBase> App)
```

AST · строки 209–295

```
210 Инициализирует — : FLiveLinkHubApplicationMode("CreatorMode", LOCTEXT("CreatorModeLabel", "Live Data"), App)
212 Записывает в TabLayout значение FTabManager::NewLayout("LiveLinkHubCreatorMode_v1.5")
213 Объявляет — const TSharedRef<FTabManager::FArea> MainWindowArea = FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal);
215 Записывает в PanelController значение MakeShared<FLiveLinkPanelController>(TAttribute<bool>::CreateRaw(this, &FLiveLinkHubCreatorAppMode::IsSourcePanelReadOnly))
216 Вызывает PanelController->OnSubjectSelectionChanged().AddRaw(this, &FLiveLinkHubCreatorAppMode::OnSubjectSelectionChanged)
218 Вызывает TabLayout->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(1.f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(UE::LiveLinkHub::SubjectsTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(UE::LiveLinkHub::SourceDetailsTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(UE::LiveLinkHub::SubjectsTabId, ETabState::OpenedTab) ->AddTab(UE::LiveLinkHub::RecordingListTabId, ETabState::OpenedTab) ->SetForegroundTab(UE::LiveLinkHub::SubjectsTabId) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(UE::LiveLinkHub::ClientsTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(UE::LiveLinkHub::ClientDetailsTabId, ETabState::OpenedTab) ) ) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(UE::LiveLinkHub::PlaybackTabId, ETabState::ClosedTab) ) )
289 Вызывает TabFactories.RegisterFactory(MakeShared<FLiveLinkHubDetailsTabSummoner>(App, PanelController))
290 Вызывает TabFactories.RegisterFactory(MakeShared<FLiveLinkHubDataDevicesTabSummoner>(App, PanelController))
291 Вызывает TabFactories.RegisterFactory(MakeShared<FLiveLinkHubPlaybackTabSummoner>(App))
292 Вызывает TabFactories.RegisterFactory(MakeShared<FLiveLinkHubRecordingListTabSummoner>(App))
293 Вызывает TabFactories.RegisterFactory(MakeShared<FLiveLinkHubClientsTabSummoner>(App))
294 Вызывает TabFactories.RegisterFactory(MakeShared<FLiveLinkHubClientDetailsTabSummoner>(App))
```

<a id="sym-76718"></a>

## FLiveLinkHubCreatorAppMode::~FLiveLinkHubCreatorAppMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 297 · function

```
FLiveLinkHubCreatorAppMode::~FLiveLinkHubCreatorAppMode()
```

AST · строки 297–305

```
299 Если (PanelController)
301   Вызывает PanelController->OnSubjectSelectionChanged().RemoveAll(this)
304 Вызывает PanelController.Reset()
```

<a id="sym-76719"></a>

## FLiveLinkHubCreatorAppMode::GetModeIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 308 · function

```
FSlateIcon FLiveLinkHubCreatorAppMode::GetModeIcon() const
```

AST · строки 308–311

```
310 Возвращает FSlateIcon("LiveLinkStyle", TEXT("LiveLinkHub.Subjects.Icon"))
```

<a id="sym-76720"></a>

## FLiveLinkHubCreatorAppMode::GetStatusBarWidgets_Impl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 313 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubCreatorAppMode::GetStatusBarWidgets_Impl()
```

AST · строки 313–320

```
315 Возвращает { SNew(STextBlock) .Margin(FMargin(0.0, 0.0, 4.0, 0.0)) .Text_Raw(this, &FLiveLinkHubCreatorAppMode::GetLoadedConfigText) }
```

<a id="sym-76721"></a>

## FLiveLinkHubCreatorAppMode::OnSubjectSelectionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 325 · function

```
void FLiveLinkHubCreatorAppMode::OnSubjectSelectionChanged(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 325–329

```
327 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
328 Вызывает LiveLinkHubModule.GetSubjectController()->SetSubject(SubjectKey)
```

<a id="sym-76722"></a>

## FLiveLinkHubCreatorAppMode::IsSourcePanelReadOnly

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 332 · function

```
bool FLiveLinkHubCreatorAppMode::IsSourcePanelReadOnly() const
```

AST · строки 332–336

```
334 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
335 Возвращает (LiveLinkHubModule.GetPlaybackController()->IsInPlayback() && !GetDefault<ULiveLinkHubSettings>()->bAllowModifyingSourceSettingsInPlayback) || LiveLinkHubModule.GetRecordingController()->IsRecording()
```

<a id="sym-76723"></a>

## FLiveLinkHubCreatorAppMode::GetLoadedConfigText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubCreatorAppMode.h, строка 339 · function

```
FText FLiveLinkHubCreatorAppMode::GetLoadedConfigText() const
```

AST · строки 339–348

```
341 Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkHub()->GetSessionManager())
343   Объявляет — const FString FileName = FPaths::GetBaseFilename(SessionManager->GetLastConfigPath());
344   Возвращает FileName.IsEmpty() ? LOCTEXT("UntitledConfig", "Untitled") : FText::FromString(FileName)
347 Возвращает FText::GetEmpty()
```

<a id="sym-76724"></a>

## UE::LiveLinkHub::Private::IsControllerButton

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.cpp, строка 10 · function

```
bool UE::LiveLinkHub::Private::IsControllerButton(FName Name)
```

AST · строки 10–57

```
12 Объявляет — static FGamepadKeyNames::Type GamepadTypes[] = { FGamepadKeyNames::LeftAnalogX, FGamepadKeyNames::LeftAnalogY, FGamepadKeyNames::RightAnalogX, FGamepadKeyNames::RightAnalogY, FGamepadKeyNames::LeftTriggerAnalog, FGamepadKeyNames::RightTriggerAnalog, FGamepadKeyNames::LeftThumb, FGamepadKeyNames::RightThumb, FGamepadKeyNames::SpecialLeft, FGamepadKeyNames::SpecialLeft_X, FGamepadKeyNames::SpecialLeft_Y, FGamepadKeyNames::SpecialRight, FGamepadKeyNames::FaceButtonBottom, FGamepadKeyNames::FaceButtonRight, FGamepadKeyNames::FaceButtonLeft, FGamepadKeyNames::FaceButtonTop, FGamepadKeyNames::LeftShoulder, FGamepadKeyNames::RightShoulder, FGamepadKeyNames::LeftTriggerThreshold, FGamepadKeyNames::RightTriggerThreshold, FGamepadKeyNames::DPadUp, FGamepadKeyNames::DPadDown, FGamepadKeyNames::DPadRight, FGamepadKeyNames::DPadLeft, FGamepadKeyNames::LeftStickUp, FGamepadKeyNames::LeftStickDown, FGamepadKeyNames::LeftStickRight, FGamepadKeyNames::LeftStickLeft, FGamepadKeyNames::RightStickUp, FGamepadKeyNames::RightStickDown, FGamepadKeyNames::RightStickRight, FGamepadKeyNames::RightStickLeft };
47 Объявляет — int32 Index = 0;
48 Объявляет — const int32 NumberOfTypes = sizeof(GamepadTypes)/sizeof(FGamepadKeyNames::Type);
49 Объявляет — bool bIsGamepadType = false;
50 Цикл с условием — while (Index < NumberOfTypes && !bIsGamepadType)
52   Записывает в bIsGamepadType значение GamepadTypes[Index] == Name
53   Операция — Index++
56 Возвращает bIsGamepadType
```

<a id="sym-76725"></a>

## FLiveLinkHubInputProcessor::HandleKeyDownEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.cpp, строка 60 · function

```
bool FLiveLinkHubInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 60–63

```
62 Возвращает UE::LiveLinkHub::Private::IsControllerButton(InKeyEvent.GetKey().GetFName())
```

<a id="sym-76726"></a>

## FLiveLinkHubInputProcessor::HandleKeyUpEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.cpp, строка 65 · function

```
bool FLiveLinkHubInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 65–68

```
67 Возвращает UE::LiveLinkHub::Private::IsControllerButton(InKeyEvent.GetKey().GetFName())
```

<a id="sym-76727"></a>

## FLiveLinkHubInputProcessor::HandleAnalogInputEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.cpp, строка 70 · function

```
bool FLiveLinkHubInputProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-76728"></a>

## FLiveLinkHubInputProcessor::FLiveLinkHubInputProcessor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 17 · prototype

```
FLiveLinkHubInputProcessor::FLiveLinkHubInputProcessor()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76729"></a>

## FLiveLinkHubInputProcessor::~FLiveLinkHubInputProcessor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 18 · prototype

```
FLiveLinkHubInputProcessor::~FLiveLinkHubInputProcessor()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76730"></a>

## FLiveLinkHubInputProcessor::HandleKeyDownEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 21 · prototype

```
bool FLiveLinkHubInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0077.md#sym-76725)

Комментарий исходника

```
~ IInputProcess overrides
```

<a id="sym-76731"></a>

## FLiveLinkHubInputProcessor::HandleKeyUpEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 22 · prototype

```
bool FLiveLinkHubInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0077.md#sym-76726)

<a id="sym-76732"></a>

## FLiveLinkHubInputProcessor::HandleAnalogInputEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 23 · prototype

```
bool FLiveLinkHubInputProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0077.md#sym-76727)

<a id="sym-76733"></a>

## FLiveLinkHubInputProcessor::Tick

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 25 · function

```
void FLiveLinkHubInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-76734"></a>

## FLiveLinkHubInputProcessor::GetDebugName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubInputProcessor.h, строка 27 · function

```
const TCHAR * FLiveLinkHubInputProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "LiveLinkHubInputProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("LiveLinkHubInputProcessor")
```

<a id="sym-76735"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkHub)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-76736"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkHub,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-76737"></a>

## FLiveLinkHubModule::StartupModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 29 · function

```
void FLiveLinkHubModule::StartupModule()
```

AST · строки 29–67

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StartLiveLinkHub)
33 Объявляет — const bool bConfigValue = bCreateLiveLinkHubInstance = GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni);
35 Записывает в bCreateLiveLinkHubInstance значение bCreateLiveLinkHubInstance && !IsRunningCommandlet() && FApp::CanEverRender()
36 Вызывает UE_LOGF(LogLiveLinkHub, Display, "LiveLinkHubModule::StartupModule - LiveLinkHub instance %ls (Config: %d)", bCreateLiveLinkHubInstance ? TEXT("will be created.") : TEXT("will not be created."), (int32) bConfigValue)
38 Если (bCreateLiveLinkHubInstance)
41   Вызывает FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor")
43   Если (!GetDefault<ULiveLinkHubSettings>()->bTickOnGameThread)
45     Вызывает Ticker.StartTick()
48   Записывает в LiveLinkHub значение MakeShared<FLiveLinkHub>()
49   Вызывает LiveLinkHub->Initialize(Ticker)
50   Вызывает LiveLinkHub->OnFrameReceived().BindRaw(&Ticker, &FLiveLinkHubTicker::TriggerUpdate)
52   Записывает в RecordingMountManager значение MakeUnique<FLiveLinkHubRecordingMountManager>()
55 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
57 Вызывает PropertyModule.RegisterCustomClassLayout(ULiveLinkHubSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkHubSettingsCustomization::MakeInstance))
58 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FLiveLinkHubClientTextFilter::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLiveLinkHubClientTextFilterCustomization::MakeInstance))
61 Записывает в bUseSettingsDetailCustomization значение GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bUseLiveLinkHubSettingsDetailCustomization"), false, GEngineIni)
63 Если (bUseSettingsDetailCustomization)
65   Вызывает PropertyModule.RegisterCustomClassLayout(ULiveLinkSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkSettingsCustomization::MakeInstance))
```

<a id="sym-76738"></a>

## FLiveLinkHubModule::ShutdownModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 69 · function

```
void FLiveLinkHubModule::ShutdownModule()
```

AST · строки 69–94

```
71 Если (UObjectInitialized())
73   Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
75     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(FLiveLinkHubClientTextFilter::StaticStruct()->GetFName())
76     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkHubSettings::StaticClass()->GetFName())
77     Если (bUseSettingsDetailCustomization)
79       Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkSettings::StaticClass()->GetFName())
84 Если (bCreateLiveLinkHubInstance)
86   Вызывает LiveLinkHub->OnFrameReceived().Unbind()
88   Вызывает Ticker.Stop()
89   Вызывает Ticker.Exit()
91   Вызывает RecordingMountManager.Reset()
92   Вызывает LiveLinkHub.Reset()
```

<a id="sym-76739"></a>

## FLiveLinkHubModule::GetLiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 96 · function

```
TSharedPtr<FLiveLinkHub> FLiveLinkHubModule::GetLiveLinkHub() const
```

AST · строки 96–99

```
98 Возвращает LiveLinkHub
```

<a id="sym-76740"></a>

## FLiveLinkHubModule::GetLiveLinkProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 101 · function

```
TSharedPtr<FLiveLinkHubProvider> FLiveLinkHubModule::GetLiveLinkProvider() const
```

Выбирает возвращаемое выражение по условию LiveLinkHub. При истинном условии вычисляется LiveLinkHub->LiveLinkProvider, при ложном — nullptr.

AST · строки 101–104

```
103 Возвращает LiveLinkHub ? LiveLinkHub->LiveLinkProvider : nullptr
```

<a id="sym-76741"></a>

## FLiveLinkHubModule::GetRecordingController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 106 · function

```
TSharedPtr<FLiveLinkHubRecordingController> FLiveLinkHubModule::GetRecordingController() const
```

Выбирает возвращаемое выражение по условию LiveLinkHub. При истинном условии вычисляется LiveLinkHub->RecordingController, при ложном — nullptr.

AST · строки 106–109

```
108 Возвращает LiveLinkHub ? LiveLinkHub->RecordingController : nullptr
```

<a id="sym-76742"></a>

## FLiveLinkHubModule::GetRecordingListController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 111 · function

```
TSharedPtr<FLiveLinkHubRecordingListController> FLiveLinkHubModule::GetRecordingListController() const
```

Выбирает возвращаемое выражение по условию LiveLinkHub. При истинном условии вычисляется LiveLinkHub->RecordingListController, при ложном — nullptr.

AST · строки 111–114

```
113 Возвращает LiveLinkHub ? LiveLinkHub->RecordingListController : nullptr
```

<a id="sym-76743"></a>

## FLiveLinkHubModule::GetPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 116 · function

```
TSharedPtr<FLiveLinkHubPlaybackController> FLiveLinkHubModule::GetPlaybackController() const
```

Выбирает возвращаемое выражение по условию LiveLinkHub. При истинном условии вычисляется LiveLinkHub->PlaybackController, при ложном — nullptr.

AST · строки 116–119

```
118 Возвращает LiveLinkHub ? LiveLinkHub->PlaybackController : nullptr
```

<a id="sym-76744"></a>

## FLiveLinkHubModule::GetSubjectController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 121 · function

```
TSharedPtr<FLiveLinkHubSubjectController> FLiveLinkHubModule::GetSubjectController() const
```

Выбирает возвращаемое выражение по условию LiveLinkHub. При истинном условии вычисляется LiveLinkHub->SubjectController, при ложном — nullptr.

AST · строки 121–124

```
123 Возвращает LiveLinkHub ? LiveLinkHub->SubjectController : nullptr
```

<a id="sym-76745"></a>

## FLiveLinkHubModule::GetSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 126 · function

```
TSharedPtr<ILiveLinkHubSessionManager> FLiveLinkHubModule::GetSessionManager() const
```

Выбирает возвращаемое выражение по условию LiveLinkHub. При истинном условии вычисляется LiveLinkHub->SessionManager, при ложном — nullptr.

AST · строки 126–129

```
128 Возвращает LiveLinkHub ? LiveLinkHub->SessionManager : nullptr
```

<a id="sym-76746"></a>

## FLiveLinkHubModule::GetRecordingMountManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 131 · function

```
FLiveLinkHubRecordingMountManager * FLiveLinkHubModule::GetRecordingMountManager() const
```

Возвращает результат RecordingMountManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает RecordingMountManager.Get()
```

<a id="sym-76747"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.cpp, строка 136 · prototype

```
IMPLEMENT_MODULE(FLiveLinkHubModule,LiveLinkHub)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-76748"></a>

## FLiveLinkHubModule::StartupModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 23 · prototype

```
void FLiveLinkHubModule::StartupModule()
```

[Разбор связанной реализации](symbols-0077.md#sym-76737)

Комментарий исходника

```
~ Begin ILiveLinkHubModule interface
```

<a id="sym-76749"></a>

## FLiveLinkHubModule::ShutdownModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 24 · prototype

```
void FLiveLinkHubModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0077.md#sym-76738)

<a id="sym-76750"></a>

## FLiveLinkHubModule::GetLiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 28 · prototype

```
TSharedPtr<FLiveLinkHub> FLiveLinkHubModule::GetLiveLinkHub() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76739)

Комментарий исходника

```
Get the livelink hub object.
```

<a id="sym-76751"></a>

## FLiveLinkHubModule::GetLiveLinkProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 30 · prototype

```
TSharedPtr<FLiveLinkHubProvider> FLiveLinkHubModule::GetLiveLinkProvider() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76740)

Комментарий исходника

```
Get the livelink provider responsible for forwarding livelink data to connected UE clients.
```

<a id="sym-76752"></a>

## FLiveLinkHubModule::GetRecordingController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 32 · prototype

```
TSharedPtr<FLiveLinkHubRecordingController> FLiveLinkHubModule::GetRecordingController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76741)

Комментарий исходника

```
Get the recording controller.
```

<a id="sym-76753"></a>

## FLiveLinkHubModule::GetRecordingListController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 34 · prototype

```
TSharedPtr<FLiveLinkHubRecordingListController> FLiveLinkHubModule::GetRecordingListController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76742)

Комментарий исходника

```
Get the recording list controller.
```

<a id="sym-76754"></a>

## FLiveLinkHubModule::GetPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 36 · prototype

```
TSharedPtr<FLiveLinkHubPlaybackController> FLiveLinkHubModule::GetPlaybackController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76743)

Комментарий исходника

```
Get the playback controller.
```

<a id="sym-76755"></a>

## FLiveLinkHubModule::GetSubjectController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 38 · prototype

```
TSharedPtr<FLiveLinkHubSubjectController> FLiveLinkHubModule::GetSubjectController() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76744)

Комментарий исходника

```
Get the subject controller.
```

<a id="sym-76756"></a>

## FLiveLinkHubModule::GetSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 40 · prototype

```
TSharedPtr<ILiveLinkHubSessionManager> FLiveLinkHubModule::GetSessionManager() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76745)

Комментарий исходника

```
Get the subject controller.
```

<a id="sym-76757"></a>

## FLiveLinkHubModule::GetRecordingMountManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubModule.h, строка 42 · prototype

```
FLiveLinkHubRecordingMountManager * FLiveLinkHubModule::GetRecordingMountManager() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76746)

Комментарий исходника

```
Get the recording mount manager.
```

<a id="sym-76758"></a>

## FLiveLinkHubPlaybackAppMode::FLiveLinkHubPlaybackAppMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubPlaybackAppMode.h, строка 23 · function

```
FLiveLinkHubPlaybackAppMode::FLiveLinkHubPlaybackAppMode(TSharedPtr<FLiveLinkHubApplicationBase> App)
```

AST · строки 23–39

```
24 Инициализирует — : FLiveLinkHubApplicationMode("PlaybackMode", LOCTEXT("PlaybackModeLabel", "Playback"), App)
26 Записывает в TabLayout значение FTabManager::NewLayout("LiveLinkHubPlaybackMode_v1.0")
27 Вызывает TabLayout->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(1.f) ->AddTab(UE::LiveLinkHub::PlaybackTabId, ETabState::OpenedTab) ) )
```

<a id="sym-76759"></a>

## FLiveLinkHubPlaybackAppMode::PostActivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubPlaybackAppMode.h, строка 42 · function

```
void FLiveLinkHubPlaybackAppMode::PostActivateMode()
```

AST · строки 42–56

```
44 Если (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = FLiveLinkHub::Get()->GetPlaybackController())
46   Вызывает PlaybackController->SetClosePlaybackTabOnEject(false)
48   Объявляет — TSharedRef<SWindow> RootWindow = FLiveLinkHub::Get()->GetRootWindow();
50   Записывает в PreviousWindowSize значение RootWindow->GetSizeInScreen()
51   Объявляет — FVector2D WindowPosition = RootWindow->GetPositionInScreen();
52   Объявляет — FVector2D TargetSize = FVector2D{ 800.0, 220.0 } * FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowPosition.X, WindowPosition.Y);
54   Вызывает RootWindow->Resize(TargetSize)
```

<a id="sym-76760"></a>

## FLiveLinkHubPlaybackAppMode::PreDeactivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubPlaybackAppMode.h, строка 58 · function

```
void FLiveLinkHubPlaybackAppMode::PreDeactivateMode()
```

AST · строки 58–69

```
60 Если (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = FLiveLinkHub::Get()->GetPlaybackController())
62   Вызывает PlaybackController->SetClosePlaybackTabOnEject(true)
64   Если (PreviousWindowSize.Size() != 0)
66     Вызывает FLiveLinkHub::Get()->GetRootWindow()->Resize({ PreviousWindowSize.X, PreviousWindowSize.Y })
```

<a id="sym-76761"></a>

## FLiveLinkHubPlaybackAppMode::GetModeIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubPlaybackAppMode.h, строка 71 · function

```
FSlateIcon FLiveLinkHubPlaybackAppMode::GetModeIcon() const
```

AST · строки 71–74

```
73 Возвращает FSlateIcon(UE::LiveLinkHub::LiveLinkStyleName, TEXT("LiveLinkHub.Playback.Icon"))
```

<a id="sym-76762"></a>

## FLiveLinkHubSubjectSettingsUtils::ValidateOutboundName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubSubjectSettingsUtils.h, строка 15 · function

```
bool FLiveLinkHubSubjectSettingsUtils::ValidateOutboundName(const FString & SubjectName,FName PreviousOutboundName,const FString & InOutboundNameCandidate)
```

AST · строки 15–31

```
17 Если (InOutboundNameCandidate.IsEmpty() || FName(InOutboundNameCandidate) == NAME_None)
19   Возвращает false
22 Если (InOutboundNameCandidate == SubjectName)
24   Возвращает true
27 Объявляет — FLiveLinkHubClient* LiveLinkClient = static_cast<FLiveLinkHubClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
30 Возвращает LiveLinkClient->GetSubjectRole_AnyThread(FLiveLinkSubjectName(*InOutboundNameCandidate)).Get() == nullptr
```

<a id="sym-76763"></a>

## FLiveLinkHubSubjectSettingsUtils::NotifyRename

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubSubjectSettingsUtils.h, строка 34 · function

```
void FLiveLinkHubSubjectSettingsUtils::NotifyRename(FName PreviousOutboundName,const FString & OutboundName,const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 34–59

```
36 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
38 Если (TSharedPtr<FLiveLinkHubProvider> Provider = LiveLinkHubModule.GetLiveLinkProvider())
41   Объявляет — TPair<UClass*, FLiveLinkStaticDataStruct*> StaticData = Provider->GetLastSubjectStaticDataStruct(PreviousOutboundName);
42   Если (StaticData.Key && StaticData.Value)
44     Объявляет — FLiveLinkStaticDataStruct StaticDataCopy;
45     Вызывает StaticDataCopy.InitializeWith(*StaticData.Value)
48     Объявляет — TMap<FName, FString> ExtraAnnotations;
50     Объявляет — FLiveLinkHubClient* LiveLinkClient = static_cast<FLiveLinkHubClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
51     Объявляет — const FText OriginalSourceType = LiveLinkClient->GetSourceType(SubjectKey.Source);
52     Вызывает ExtraAnnotations.Add(FLiveLinkMessageAnnotation::OriginalSourceAnnotation, OriginalSourceType.ToString())
53     Вызывает Provider->UpdateSubjectStaticData(*OutboundName, StaticData.Key, MoveTemp(StaticDataCopy), ExtraAnnotations)
57   Вызывает Provider->RemoveSubject(PreviousOutboundName)
```

<a id="sym-76764"></a>

## FLiveLinkHubTicker::StartTick

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubTicker.h, строка 15 · function

```
void FLiveLinkHubTicker::StartTick()
```

AST · строки 15–24

```
17 Если (!bIsRunning)
19   Записывает в bIsRunning значение true
20   Записывает в TickEvent значение FGenericPlatformProcess::GetSynchEventFromPool()
21   Вызывает check(TickEvent)
22   Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("LiveLinkHubTicker")))
```

<a id="sym-76765"></a>

## FLiveLinkHubTicker::Run

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubTicker.h, строка 27 · function

```
uint32 FLiveLinkHubTicker::Run()
```

AST · строки 27–47

```
29 Объявляет — float TickFrequency = 1 / GetDefault<ULiveLinkHubSettings>()->TargetFrameRate;
30 Объявляет — FTimespan TickTimeSpan = FTimespan::FromSeconds(TickFrequency);
32 Цикл с условием — while (bIsRunning)
34   Вызывает check(TickEvent)
36   Объявляет — bool bWasTriggeredTick = TickEvent->Wait(TickTimeSpan);
37   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_CONDITIONAL(FLiveLinkHubTicker::TriggeredTick, bWasTriggeredTick)
38   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_CONDITIONAL(FLiveLinkHubTicker::ScheduledTick, !bWasTriggeredTick)
40   Если (bIsRunning)
42     Вызывает OnTickDelegate.Broadcast()
46 Возвращает 0
```

<a id="sym-76766"></a>

## FLiveLinkHubTicker::Exit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubTicker.h, строка 48 · function

```
void FLiveLinkHubTicker::Exit()
```

AST · строки 48–69

```
50 Если (!bIsRunning)
52   Завершает вызов без значения
55 Записывает в bIsRunning значение false
57 Если (TickEvent)
59   Вызывает TickEvent->Trigger()
62 Вызывает Thread->WaitForCompletion()
64 Если (TickEvent)
66   Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(TickEvent)
67   Записывает в TickEvent значение nullptr
```

<a id="sym-76767"></a>

## FLiveLinkHubTicker::TriggerUpdate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubTicker.h, строка 72 · function

```
void FLiveLinkHubTicker::TriggerUpdate()
```

AST · строки 72–79

```
74 Если (TickEvent)
76   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHubTicker::TriggerUpdate)
77   Вызывает TickEvent->Trigger()
```

<a id="sym-76768"></a>

## FLiveLinkHubTicker::OnTick

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubTicker.h, строка 84 · function

```
FTSSimpleMulticastDelegate & FLiveLinkHubTicker::OnTick()
```

Границы Ctags · строки 84–84

```
84 Возвращает OnTickDelegate
```

<a id="sym-76769"></a>

## FLiveLinkHubUserLayoutMode::FLiveLinkHubUserLayoutMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.cpp, строка 8 · function

```
FLiveLinkHubUserLayoutMode::FLiveLinkHubUserLayoutMode(FName InLayoutName,TSharedRef<FJsonObject> UserLayout,TSharedPtr<FLiveLinkHubApplicationMode> InParentMode)
```

AST · строки 8–22

```
9 Инициализирует — : FLiveLinkHubApplicationMode(InLayoutName, FText::FromName(InLayoutName), FLiveLinkHub::Get()) , ParentMode(MoveTemp(InParentMode))
12 Записывает в LayoutExtender значение ParentMode->LayoutExtender
13 Записывает в ToolbarExtender значение ParentMode->GetToolbarExtender()
15 Записывает в ParentLayoutName значение UserLayout->GetStringField(TEXT("Name"))
19 Вызывает UserLayout->SetStringField(TEXT("Name"), GetModeName().ToString())
21 Записывает в TabLayout значение FTabManager::FLayout::NewFromJson(UserLayout)
```

<a id="sym-76770"></a>

## FLiveLinkHubUserLayoutMode::PreDeactivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.cpp, строка 24 · function

```
void FLiveLinkHubUserLayoutMode::PreDeactivateMode()
```

AST · строки 24–34

```
26 Вызывает FLiveLinkHubApplicationMode::PreDeactivateMode()
28 Объявляет — TSharedPtr<FTabManager::FLayout> PersistentLayout = FLiveLinkHub::Get()->GetTabManager()->PersistLayout();
29 Объявляет — TSharedPtr<FJsonObject> JsonLayout = PersistentLayout->ToJson();
32 Вызывает JsonLayout->SetStringField(TEXT("Name"), ParentLayoutName)
33 Вызывает FLiveLinkHub::Get()->PersistUserLayout(ModeName.ToString(), JsonLayout)
```

<a id="sym-76771"></a>

## FLiveLinkHubUserLayoutMode::FLiveLinkHubUserLayoutMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 13 · prototype

```
FLiveLinkHubUserLayoutMode::FLiveLinkHubUserLayoutMode(FName InLayoutName,TSharedRef<FJsonObject> UserLayout,TSharedPtr<FLiveLinkHubApplicationMode> InParentMode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76769)

<a id="sym-76772"></a>

## FLiveLinkHubUserLayoutMode::GetParentMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 16 · function

```
const TSharedPtr<FLiveLinkHubApplicationMode> & FLiveLinkHubUserLayoutMode::GetParentMode() const
```

Границы Ctags · строки 16–19

```
18 Возвращает ParentMode
```

<a id="sym-76773"></a>

## FLiveLinkHubUserLayoutMode::GetModeIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 22 · function

```
FSlateIcon FLiveLinkHubUserLayoutMode::GetModeIcon() const
```

Возвращает результат ParentMode->GetModeIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ParentMode->GetModeIcon()
```

<a id="sym-76774"></a>

## FLiveLinkHubUserLayoutMode::IsUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 27 · function

```
bool FLiveLinkHubUserLayoutMode::IsUserLayout() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-76775"></a>

## FLiveLinkHubUserLayoutMode::GetStatusBarWidgets_Impl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 32 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubUserLayoutMode::GetStatusBarWidgets_Impl()
```

Возвращает результат ParentMode->GetStatusBarWidgets_Impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ParentMode->GetStatusBarWidgets_Impl()
```

<a id="sym-76776"></a>

## FLiveLinkHubUserLayoutMode::GetToolbarWidgets_Impl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 37 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubUserLayoutMode::GetToolbarWidgets_Impl()
```

Возвращает результат ParentMode->GetToolbarWidgets_Impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ParentMode->GetToolbarWidgets_Impl()
```

<a id="sym-76777"></a>

## FLiveLinkHubUserLayoutMode::PreDeactivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/LiveLinkHubUserLayoutMode.h, строка 42 · prototype

```
void FLiveLinkHubUserLayoutMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0077.md#sym-76770)

<a id="sym-76778"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TrimCache

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.cpp, строка 9 · function

```
void UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TrimCache()
```

AST · строки 9–17

```
11 Объявляет — const int32 MaxHistory = GetDefault<ULiveLinkHubSettings>()->PlaybackMaxBufferRangeHistory;
12 Объявляет — const int32 AmountToTrim = FrameData.Num() - MaxHistory;
13 Если (AmountToTrim > 0)
15   Вызывает FrameData.RemoveAt(0, AmountToTrim)
```

<a id="sym-76779"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::CleanCache

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.cpp, строка 19 · function

```
void UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::CleanCache(const TRange<int32> & InActiveRange)
```

AST · строки 19–48

```
21 Перебор — for (FLiveLinkRecordingBaseDataContainer& Container : FrameData)
23   Объявляет — const TRange<int32> BufferedRange = Container.GetBufferedFrames();
26   Если (BufferedRange.GetUpperBoundValue() < InActiveRange.GetLowerBoundValue() || BufferedRange.GetLowerBoundValue() > InActiveRange.GetUpperBoundValue())
29     Вызывает Container.ClearData()
31   Иначе
35     Объявляет — TRange<int32> Intersection = TRange<int32>::Intersection(InActiveRange, BufferedRange);
36     Вызывает Container.RemoveFramesAfter(Intersection.GetUpperBoundValue())
37     Вызывает Container.RemoveFramesBefore(Intersection.GetLowerBoundValue())
42 Вызывает FrameData.RemoveAll([](const FLiveLinkRecordingBaseDataContainer& Container) { return Container.IsEmpty(); })
47 Вызывает TrimCache()
```

<a id="sym-76780"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::CleanCache::__anon2aefb3ef0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.cpp, строка 43 · function

```
UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::CleanCache::__anon2aefb3ef0102(const FLiveLinkRecordingBaseDataContainer& Container)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает Container.IsEmpty()
```

<a id="sym-76781"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::GetCacheBufferRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.cpp, строка 50 · function

```
RangeHelpers::Private::TRangeArray<int32> UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::GetCacheBufferRanges(bool bIncludeOffset) const
```

AST · строки 50–59

```
52 Объявляет — RangeHelpers::Private::TRangeArray<int32> Results;
53 Перебор — for (const FLiveLinkRecordingBaseDataContainer& Container : FrameData)
55   Вызывает Results.Add(Container.GetBufferedFrames(bIncludeOffset))
58 Возвращает Results
```

<a id="sym-76782"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TryGetCachedFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.cpp, строка 61 · function

```
TSharedPtr<FInstancedStruct> UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TryGetCachedFrame(const int32 InFrame,double & OutTimestamp)
```

AST · строки 61–72

```
63 Перебор — for (FLiveLinkRecordingBaseDataContainer& Data : FrameData)
65   Если (TSharedPtr<FInstancedStruct> Result = Data.TryGetFrame(InFrame, OutTimestamp))
67     Возвращает Result
71 Возвращает nullptr
```

<a id="sym-76783"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::ContainsFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.cpp, строка 74 · function

```
bool UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::ContainsFrame(const int32 InFrame) const
```

AST · строки 74–85

```
76 Перебор — for (const FLiveLinkRecordingBaseDataContainer& Data : FrameData)
78   Если (Data.IsFrameLoaded(InFrame))
80     Возвращает true
84 Возвращает false
```

<a id="sym-76784"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TrimCache

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 18 · prototype

```
void UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TrimCache()
```

[Разбор связанной реализации](symbols-0077.md#sym-76778)

Комментарий исходника

```
Ensure the size of the cache is limited, removing older entries.
```

<a id="sym-76785"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::CleanCache

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 21 · prototype

```
void UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::CleanCache(const TRange<int32> & InActiveRange)
```

[Разбор связанной реализации](symbols-0077.md#sym-76779)

Комментарий исходника

```
Remove data from the cache that is no longer needed.
```

<a id="sym-76786"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::GetCacheBufferRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 27 · prototype

```
RangeHelpers::Private::TRangeArray<int32> UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::GetCacheBufferRanges(bool bIncludeOffset=false) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76781)

Комментарий исходника

```
Return all ranges contained within the cache.
@param bIncludeOffset If the local frame time-to-frame index offset used should be added to the ranges.
```

<a id="sym-76787"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TryGetCachedFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 30 · prototype

```
TSharedPtr<FInstancedStruct> UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::TryGetCachedFrame(const int32 InFrame,double & OutTimestamp)
```

[Разбор связанной реализации](symbols-0077.md#sym-76782)

Комментарий исходника

```
Look through the cache for a loaded frame.
```

<a id="sym-76788"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::ContainsFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 33 · prototype

```
bool UE::LiveLinkHub::FrameData::Private::FFrameBufferCache::ContainsFrame(const int32 InFrame) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76783)

Комментарий исходника

```
Checks if a frame is contained within the cache.
```

<a id="sym-76789"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferIterationData::FTemporaryData::Reset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 58 · function

```
void UE::LiveLinkHub::FrameData::Private::FFrameBufferIterationData::FTemporaryData::Reset()
```

AST · строки 58–62

```
60 Вызывает RecordedData.Empty()
61 Вызывает Timestamps.Empty()
```

<a id="sym-76790"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferIterationData::FFrameBufferIterationData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 79 · function

```
UE::LiveLinkHub::FrameData::Private::FFrameBufferIterationData::FFrameBufferIterationData()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Reset()
```

<a id="sym-76791"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameBufferIterationData::Reset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 85 · function

```
void UE::LiveLinkHub::FrameData::Private::FFrameBufferIterationData::Reset()
```

AST · строки 85–93

```
87 Записывает в Status значение New
88 Записывает в LastLoadedLeftFrame значение INDEX_NONE
89 Записывает в LastLoadedRightFrame значение INDEX_NONE
90 Записывает в bLoadRight значение true
91 Вызывает ForwardData.Reset()
92 Вызывает ReverseData.Reset()
```

<a id="sym-76792"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameMetaData::FindFrameFromTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 129 · function

```
int32 UE::LiveLinkHub::FrameData::Private::FFrameMetaData::FindFrameFromTimestamp(const double InTimestamp,const int32 InIndexHint) const
```

AST · строки 129–197

```
131 Объявляет — const int32 Num = Timestamps.Num();
132 Если (Num == 0)
134   Вызывает ensure(false)
135   Возвращает INDEX_NONE
139 Если (InTimestamp <= Timestamps[0])
141   Возвращает 0
143 Если (InTimestamp >= Timestamps[Num - 1])
145   Возвращает Num - 1
148 Объявляет — const int32 Hint = FMath::Clamp(InIndexHint, 0, Num - 1);
151 Объявляет — const double HintTime = Timestamps[Hint];
152 Объявляет — const bool bIsLast = (Hint == Num - 1);
153 Если (HintTime <= InTimestamp && (bIsLast || Timestamps[Hint + 1] > InTimestamp))
156   Возвращает Hint
159 Объявляет — int32 Low, High;
160 Объявляет — int32 Best = 0;
161 Если (HintTime < InTimestamp)
164   Записывает в Low значение Hint + 1
165   Записывает в High значение Num - 1
166   Записывает в Best значение Hint
168 Иначе
171   Записывает в Low значение 0
172   Записывает в High значение Hint - 1
173   Записывает в Best значение 0
176 Цикл с условием — while (Low <= High)
178   Объявляет — const int32 Mid = (Low + High) / 2;
179   Объявляет — const double MidTime = Timestamps[Mid];
181   Если (MidTime == InTimestamp)
183     Возвращает Mid
185   Если (MidTime < InTimestamp)
187     Записывает в Best значение Mid
188     Записывает в Low значение Mid + 1
190   Иначе
192     Записывает в High значение Mid - 1
196 Возвращает Best
```

<a id="sym-76793"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameMetaData::GetFrameDiskSize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 200 · function

```
int32 UE::LiveLinkHub::FrameData::Private::FFrameMetaData::GetFrameDiskSize(const int32 InFrameIdx) const
```

AST · строки 200–204

```
202 Вызывает check(InFrameIdx >= 0 && InFrameIdx < FrameDiskSizes.Num())
203 Возвращает FrameDiskSizes[InFrameIdx].Value
```

<a id="sym-76794"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameMetaData::GetFrameFilePosition

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 207 · function

```
int64 UE::LiveLinkHub::FrameData::Private::FFrameMetaData::GetFrameFilePosition(const int32 InFrameIdx) const
```

AST · строки 207–210

```
209 Возвращает RecordingStartFrameFilePosition + GetRelativeFrameFilePosition(InFrameIdx)
```

<a id="sym-76795"></a>

## UE::LiveLinkHub::FrameData::Private::FFrameMetaData::GetRelativeFrameFilePosition

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkFrameData.h, строка 213 · function

```
int64 UE::LiveLinkHub::FrameData::Private::FFrameMetaData::GetRelativeFrameFilePosition(const int32 InFrameIdx) const
```

AST · строки 213–217

```
215 Вызывает check(InFrameIdx >= 0 && InFrameIdx < FrameDiskSizes.Num())
216 Возвращает bHasConsistentFrameSize ? static_cast<int64>(FrameDiskSizes[InFrameIdx].Value) * static_cast<int64>(InFrameIdx) : FrameDiskSizes[InFrameIdx].Key
```

<a id="sym-76796"></a>

## FLiveLinkRecordingBaseDataContainer::IsEmpty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 9 · function

```
bool FLiveLinkRecordingBaseDataContainer::IsEmpty() const
```

AST · строки 9–13

```
11 Вызывает check(Timestamps.Num() == RecordedData.Num())
12 Возвращает Timestamps.Num() == 0
```

<a id="sym-76797"></a>

## FLiveLinkRecordingBaseDataContainer::ClearData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 15 · function

```
void FLiveLinkRecordingBaseDataContainer::ClearData()
```

AST · строки 15–20

```
17 Вызывает Timestamps.Empty()
18 Вызывает RecordedData.Empty()
19 Записывает в RecordedDataStartFrame значение 0
```

<a id="sym-76798"></a>

## FLiveLinkRecordingBaseDataContainer::GetBufferedFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 22 · function

```
TRange<int32> FLiveLinkRecordingBaseDataContainer::GetBufferedFrames(bool bIncludeOffset) const
```

AST · строки 22–42

```
24 Если (Timestamps.Num() == 0)
26   Возвращает TRange<int32>::Empty()
28 Объявляет — int32 StartFrame = RecordedDataStartFrame;
29 Объявляет — int32 EndFrame = FMath::Max(0, RecordedDataStartFrame + Timestamps.Num() - 1);
30 Если (bIncludeOffset && LocalFrameOffset > 0)
38   Обновляет StartFrame операцией += с LocalFrameOffset
39   Обновляет EndFrame операцией += с LocalFrameOffset
41 Возвращает UE::LiveLinkHub::RangeHelpers::Private::MakeInclusiveRange(StartFrame, EndFrame)
```

<a id="sym-76799"></a>

## FLiveLinkRecordingBaseDataContainer::TryGetFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 44 · function

```
TSharedPtr<FInstancedStruct> FLiveLinkRecordingBaseDataContainer::TryGetFrame(const int32 InFrame) const
```

AST · строки 44–52

```
46 Если (IsFrameLoaded(InFrame))
48   Объявляет — const int32 RelativeFrameIdx = GetRelativeFrameIndex(InFrame);
49   Возвращает RecordedData[RelativeFrameIdx]
51 Возвращает nullptr
```

<a id="sym-76800"></a>

## FLiveLinkRecordingBaseDataContainer::TryGetFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 54 · function

```
TSharedPtr<FInstancedStruct> FLiveLinkRecordingBaseDataContainer::TryGetFrame(const int32 InFrame,double & OutTimestamp) const
```

AST · строки 54–63

```
56 Если (TSharedPtr<FInstancedStruct> OutFrame = TryGetFrame(InFrame))
58   Объявляет — const int32 RelativeFrameIdx = GetRelativeFrameIndex(InFrame);
59   Записывает в OutTimestamp значение Timestamps[RelativeFrameIdx]
60   Возвращает OutFrame
62 Возвращает nullptr
```

<a id="sym-76801"></a>

## FLiveLinkRecordingBaseDataContainer::RemoveFramesBefore

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 65 · function

```
void FLiveLinkRecordingBaseDataContainer::RemoveFramesBefore(const int32 InEndFrame)
```

AST · строки 65–77

```
67 Объявляет — const int32 RelativeFrameIdx = FMath::Min(GetRelativeFrameIndex(InEndFrame), RecordedData.Num() - 1);
68 Если (!IsEmpty() && RelativeFrameIdx >= 0)
70   Объявляет — const int32 AmountToRemove = RelativeFrameIdx + 1;
72   Вызывает RecordedData.RemoveAt(0, AmountToRemove)
73   Вызывает Timestamps.RemoveAt(0, AmountToRemove)
75   Обновляет RecordedDataStartFrame операцией += с AmountToRemove
```

<a id="sym-76802"></a>

## FLiveLinkRecordingBaseDataContainer::RemoveFramesAfter

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 79 · function

```
void FLiveLinkRecordingBaseDataContainer::RemoveFramesAfter(const int32 InStartFrame)
```

AST · строки 79–89

```
81 Объявляет — const int32 RelativeFrameIdx = GetRelativeFrameIndex(InStartFrame);
82 Если (!IsEmpty() && RelativeFrameIdx >= 0 && RelativeFrameIdx < RecordedData.Num())
84   Объявляет — const int32 AmountToRemove = RecordedData.Num() - RelativeFrameIdx;
86   Вызывает RecordedData.RemoveAt(RelativeFrameIdx, AmountToRemove)
87   Вызывает Timestamps.RemoveAt(RelativeFrameIdx, AmountToRemove)
```

<a id="sym-76803"></a>

## FLiveLinkRecordingBaseDataContainer::ValidateData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.cpp, строка 91 · function

```
void FLiveLinkRecordingBaseDataContainer::ValidateData() const
```

AST · строки 91–98

```
93 Вызывает check(Timestamps.Num() == RecordedData.Num())
94 Перебор — for (const TSharedPtr<FInstancedStruct>& InstancedStruct : RecordedData)
96   Вызывает check(InstancedStruct.IsValid() && InstancedStruct->IsValid())
```

<a id="sym-76804"></a>

## FLiveLinkRecordingBaseDataContainer::IsEmpty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 34 · prototype

```
bool FLiveLinkRecordingBaseDataContainer::IsEmpty() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76796)

Комментарий исходника

```
If this container contains no data.
```

<a id="sym-76805"></a>

## FLiveLinkRecordingBaseDataContainer::ClearData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 37 · prototype

```
void FLiveLinkRecordingBaseDataContainer::ClearData()
```

[Разбор связанной реализации](symbols-0077.md#sym-76797)

Комментарий исходника

```
Empty all data.
```

<a id="sym-76806"></a>

## FLiveLinkRecordingBaseDataContainer::GetBufferedFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 43 · prototype

```
TRange<int32> FLiveLinkRecordingBaseDataContainer::GetBufferedFrames(bool bIncludeOffset=false) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76798)

Комментарий исходника

```
Retrieve the total buffered frames.
@param bIncludeOffset If the local frame time-to-frame index offset used should be added to the ranges.
```

<a id="sym-76807"></a>

## FLiveLinkRecordingBaseDataContainer::TryGetFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 52 · prototype

```
TSharedPtr<FInstancedStruct> FLiveLinkRecordingBaseDataContainer::TryGetFrame(const int32 InFrame) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76799)

Комментарий исходника

```
Retrieve a loaded frame.

@param InFrame The absolute frame index to load.

@return The frame if it exists.
```

<a id="sym-76808"></a>

## FLiveLinkRecordingBaseDataContainer::TryGetFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 62 · prototype

```
TSharedPtr<FInstancedStruct> FLiveLinkRecordingBaseDataContainer::TryGetFrame(const int32 InFrame,double & OutTimestamp) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76800)

Комментарий исходника

```
Retrieve a loaded frame.

@param InFrame The absolute frame index to load.
@param OutTimestamp Return the timestamp, if it exists.

@return The frame if it exists.
```

<a id="sym-76809"></a>

## FLiveLinkRecordingBaseDataContainer::RemoveFramesBefore

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 68 · prototype

```
void FLiveLinkRecordingBaseDataContainer::RemoveFramesBefore(const int32 InEndFrame)
```

[Разбор связанной реализации](symbols-0077.md#sym-76801)

Комментарий исходника

```
Remove all frames before, and including, the input frame.
@param InEndFrame The final frame to remove, inclusive.
```

<a id="sym-76810"></a>

## FLiveLinkRecordingBaseDataContainer::RemoveFramesAfter

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 74 · prototype

```
void FLiveLinkRecordingBaseDataContainer::RemoveFramesAfter(const int32 InStartFrame)
```

[Разбор связанной реализации](symbols-0077.md#sym-76802)

Комментарий исходника

```
Remove all frames including and after the input frame.
@param InStartFrame The first frame to remove, inclusive.
```

<a id="sym-76811"></a>

## FLiveLinkRecordingBaseDataContainer::GetRelativeFrameIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 77 · function

```
int32 FLiveLinkRecordingBaseDataContainer::GetRelativeFrameIndex(const int32 InFrame) const
```

AST · строки 77–80

```
79 Возвращает InFrame - RecordedDataStartFrame
```

<a id="sym-76812"></a>

## FLiveLinkRecordingBaseDataContainer::IsFrameLoaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 89 · function

```
bool FLiveLinkRecordingBaseDataContainer::IsFrameLoaded(const int32 InFrame) const
```

AST · строки 89–92

```
91 Возвращает InFrame >= RecordedDataStartFrame && InFrame < RecordedDataStartFrame + RecordedData.Num()
```

<a id="sym-76813"></a>

## FLiveLinkRecordingBaseDataContainer::ValidateData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkRecordingDataContainer.h, строка 95 · prototype

```
void FLiveLinkRecordingBaseDataContainer::ValidateData() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76803)

Комментарий исходника

```
Check data memory is valid and expected.
```

<a id="sym-76814"></a>

## UE::AssetRecorderUtils::Private::GetRecordingMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 49 · function

```
FString UE::AssetRecorderUtils::Private::GetRecordingMountPoint()
```

AST · строки 49–67

```
51 Объявляет — FString RecordingMountPoint = TEXT("/Game");
52 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
53 Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = HubModule.GetSessionManager())
55   Если (TSharedPtr<ILiveLinkHubSession> Session = SessionManager->GetCurrentSession())
57     Если (ULiveLinkHubSessionData* SessionData = Session->GetSessionData())
59       Если (SessionData->bUseCustomRecordingDirectory && !SessionData->CustomRecordingMountPoint.IsEmpty())
61         Записывает в RecordingMountPoint значение SessionData->CustomRecordingMountPoint
66 Возвращает RecordingMountPoint
```

<a id="sym-76815"></a>

## UE::AssetRecorderUtils::Private::CreateStaticDataContainerFromFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 69 · function

```
TOptional<FLiveLinkRecordingStaticDataContainer> UE::AssetRecorderUtils::Private::CreateStaticDataContainerFromFrameData(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 69–90

```
71 Объявляет — TOptional<FLiveLinkRecordingStaticDataContainer> StaticDataContainer;
72 Объявляет — FLiveLinkHubClient* LiveLinkClient = static_cast<FLiveLinkHubClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
73 Объявляет — TSubclassOf<ULiveLinkRole> LiveLinkRole = LiveLinkClient->GetSubjectRole_AnyThread(SubjectKey);
75 Если (const FLiveLinkStaticDataStruct* StaticData = LiveLinkClient->GetSubjectStaticData_AnyThread(SubjectKey, /* bGetOverrideData */ false))
77   Если (StaticData->IsValid())
79     Объявляет — TSharedPtr<FInstancedStruct> StaticDataInstancedStruct = MakeShared<FInstancedStruct>();
80     Вызывает StaticDataInstancedStruct->InitializeAs(StaticData->GetStruct(), (uint8*)StaticData->GetBaseData())
82     Записывает в StaticDataContainer значение FLiveLinkRecordingStaticDataContainer()
83     Записывает в StaticDataContainer->Role значение LiveLinkRole
84     Вызывает StaticDataContainer->RecordedData.Insert(MoveTemp(StaticDataInstancedStruct), 0)
85     Вызывает StaticDataContainer->Timestamps.Add(0.0)
89 Возвращает StaticDataContainer
```

<a id="sym-76816"></a>

## FLiveLinkUAssetRecorder::StartRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 93 · function

```
void FLiveLinkUAssetRecorder::StartRecording()
```

AST · строки 93–101

```
95 Вызывает check(!CurrentRecording.IsValid())
96 Записывает в CurrentRecording значение MakePimpl<FLiveLinkUAssetRecordingData>()
97 Вызывает RecordInitialStaticData()
99 Записывает в bIsRecording значение true
100 Записывает в TimeRecordingStarted значение FPlatformTime::Seconds()
```

<a id="sym-76817"></a>

## FLiveLinkUAssetRecorder::StopRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 103 · function

```
void FLiveLinkUAssetRecorder::StopRecording()
```

AST · строки 103–115

```
105 Если (CurrentRecording)
107   Записывает в bIsRecording значение false
109   Записывает в TimeRecordingEnded значение FPlatformTime::Seconds()
111   Объявляет — const double RecordingLength = TimeRecordingEnded - TimeRecordingStarted;
112   Вызывает SaveRecording(MoveTemp(*CurrentRecording), RecordingLength, false)
113   Вызывает CurrentRecording.Reset()
```

<a id="sym-76818"></a>

## FLiveLinkUAssetRecorder::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 117 · function

```
bool FLiveLinkUAssetRecorder::IsRecording() const
```

AST · строки 117–120

```
119 Возвращает bIsRecording
```

<a id="sym-76819"></a>

## FLiveLinkUAssetRecorder::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 122 · function

```
bool FLiveLinkUAssetRecorder::CanRecord(FText * OutErrorMessage) const
```

AST с фрагментами · строки 122–167

```
124 Объявляет — FText ErrorText;
126 Операция — ON_SCOPE_EXIT { if (OutErrorMessage) { *OutErrorMessage = MoveTemp(ErrorText); }
134 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
135 Если (LiveLinkHubModule.GetPlaybackController()->IsInPlayback())
137   Возвращает false
140 Объявляет — const ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
141 Если (SessionInfo.GetSessionName().IsEmpty())
143   Записывает в ErrorText значение LOCTEXT("SessionEmptyTooltip", "Session cannot be empty")
144   Возвращает false
147 Если (!FPaths::ValidatePath(SessionInfo.GetSessionName(), &ErrorText))
149   Записывает в ErrorText значение FText::Format(LOCTEXT("SessionErrorTooltip", "Session error: {0}"), ErrorText)
150   Возвращает false
153 Если (SessionInfo.GetSlateName().IsEmpty())
155   Записывает в ErrorText значение LOCTEXT("SlateEmptyTooltip", "Slate cannot be empty")
156   Возвращает false
159 Если (!FPaths::ValidatePath(SessionInfo.GetSlateName(), &ErrorText))
161   Записывает в ErrorText значение FText::Format(LOCTEXT("SlateErrorTooltip", "Slate error: {0}"), ErrorText)
162   Возвращает false
166 Возвращает true
```

<a id="sym-76820"></a>

## FLiveLinkUAssetRecorder::SaveFromExistingRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 169 · function

```
void FLiveLinkUAssetRecorder::SaveFromExistingRecording(ULiveLinkRecording * InRecording,const FString & InFilePath,bool bUpgradeInPlace)
```

AST · строки 169–184

```
171 Объявляет — ULiveLinkUAssetRecording* UAssetRecording = CastChecked<ULiveLinkUAssetRecording>(InRecording);
173 Если (bUpgradeInPlace)
175   Вызывает SaveRecordingInPlace(UAssetRecording)
177 Иначе
179   Вызывает SaveRecording(MoveTemp(UAssetRecording->RecordingData), InRecording->LengthInSeconds, /*bIncrementTake*/ false, InRecording->RecordingPreset, &InRecording->FrameRate, InFilePath)
183 Вызывает CurrentRecording.Reset()
```

<a id="sym-76821"></a>

## FLiveLinkUAssetRecorder::GetSavePresetPackageName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 186 · function

```
bool FLiveLinkUAssetRecorder::GetSavePresetPackageName(FString & OutName,const FString & InDefaultName,bool bAlwaysOpenSaveAsDialog) const
```

AST · строки 186–288

```
189 Объявляет — const FString RecordingMountPoint = UE::AssetRecorderUtils::Private::GetRecordingMountPoint();
191 Объявляет — const FDateTime Today = FDateTime::Now();
193 Объявляет — TMap<FString, FStringFormatArg> FormatArgs;
194 Вызывает FormatArgs.Add(TEXT("date"), Today.ToString())
196 Объявляет — const TObjectPtr<ULiveLinkHubNamingTokens> Tokens = GetDefault<ULiveLinkHubSettings>()->GetNamingTokens();
197 Объявляет — FNamingTokenFilterArgs Filter;
198 Вызывает Filter.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
199 Вызывает check(GEditor)
200 Объявляет — FNamingTokenResultData TemplateData = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->EvaluateTokenString(GetDefault<ULiveLinkHubSettings>()->FilenameTemplate, Filter);
203 Объявляет — FString DefaultName = InDefaultName;
204 Объявляет — FString DefaultFolder;
206 Если (DefaultName.IsEmpty())
208   Объявляет — FString FormattedString = TemplateData.EvaluatedText.ToString();
209   Объявляет — int32 LastSlashIndex;
210   Если (FormattedString.FindLastChar('/', LastSlashIndex))
212     Записывает в DefaultFolder значение FormattedString.Left(LastSlashIndex)
213     Если (DefaultFolder.StartsWith("/"))
215       Вызывает DefaultFolder.RemoveFromStart("/")
217     Записывает в DefaultName значение FormattedString.Mid(LastSlashIndex + 1)
219   Иначе
221     Записывает в DefaultName значение FormattedString
225 Объявляет — FString ContentDir;
227 Вызывает ensure(FPackageName::TryConvertLongPackageNameToFilename(RecordingMountPoint, ContentDir))
228 Объявляет — const FString DialogStartPath = FPaths::Combine(RecordingMountPoint, DefaultFolder);
229 Объявляет — const FString AbsoluteFolderPath = FPaths::Combine(ContentDir, DefaultFolder);
231 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
234 Если (!PlatformFile.DirectoryExists(*AbsoluteFolderPath))
236   Если (!PlatformFile.CreateDirectoryTree(*AbsoluteFolderPath))
238     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Failed to create directory %ls.", *AbsoluteFolderPath)
239     Возвращает false
242   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
243   Вызывает AssetRegistryModule.Get().ScanPathsSynchronous({ RecordingMountPoint }, true)
245 Объявляет — FString UniquePackageName;
246 Объявляет — FString UniqueAssetName;
248 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
249 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DefaultFolder / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
251 Объявляет — const FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
253 Объявляет — FString UserPackageName;
254 Объявляет — FString NewPackageName;
256 Объявляет — bool bPromptSaveAs = bAlwaysOpenSaveAsDialog || GetDefault<ULiveLinkHubSettings>()->bPromptSaveAsOnRecord;
258 Если (bPromptSaveAs || FPaths::FileExists(AbsoluteFolderPath / UniqueAssetName + TEXT(".uasset")))
261   Объявляет — bool bFilenameValid = false;
262   Цикл с условием — while (!bFilenameValid)
264     Если (!OpenSaveDialog(DialogStartPath, DialogStartName, UserPackageName))
266       Возвращает false
269     Записывает в NewPackageName значение FString::Format(*UserPackageName, FormatArgs)
274     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewPackageName, TEXT(""), NewPackageName, UniqueAssetName)
277     Объявляет — FText OutError;
278     Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
281 Иначе
283   Записывает в NewPackageName значение RecordingMountPoint / UniqueAssetName
286 Записывает в OutName значение MoveTemp(NewPackageName)
287 Возвращает true
```

<a id="sym-76822"></a>

## FLiveLinkUAssetRecorder::RecordBaseData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 290 · function

```
void FLiveLinkUAssetRecorder::RecordBaseData(FLiveLinkRecordingBaseDataContainer & StaticDataContainer,TSharedPtr<FInstancedStruct> && DataToRecord)
```

AST · строки 290–295

```
292 Объявляет — const double TimeNowInSeconds = FPlatformTime::Seconds();
293 Вызывает StaticDataContainer.RecordedData.Add(MoveTemp(DataToRecord))
294 Вызывает StaticDataContainer.Timestamps.Add(TimeNowInSeconds - TimeRecordingStarted)
```

<a id="sym-76823"></a>

## FLiveLinkUAssetRecorder::RecordStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 297 · function

```
void FLiveLinkUAssetRecorder::RecordStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

AST · строки 297–308

```
299 Если (bIsRecording && CurrentRecording)
301   Объявляет — FLiveLinkRecordingStaticDataContainer& StaticDataContainer = CurrentRecording->StaticData.FindOrAdd(SubjectKey);
302   Объявляет — TSharedPtr<FInstancedStruct> NewData = MakeShared<FInstancedStruct>();
303   Вызывает NewData->InitializeAs(StaticData.GetStruct(), (uint8*)StaticData.GetBaseData())
304   Записывает в StaticDataContainer.Role значение Role
306   Вызывает RecordBaseData(StaticDataContainer, MoveTemp(NewData))
```

<a id="sym-76824"></a>

## FLiveLinkUAssetRecorder::RecordFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 310 · function

```
void FLiveLinkUAssetRecorder::RecordFrameData(const FLiveLinkSubjectKey & SubjectKey,const FLiveLinkFrameDataStruct & FrameData)
```

AST · строки 310–320

```
312 Если (bIsRecording && CurrentRecording)
314   Объявляет — FLiveLinkRecordingBaseDataContainer& FrameDataContainer = CurrentRecording->FrameData.FindOrAdd(SubjectKey);
315   Объявляет — TSharedPtr<FInstancedStruct> NewData = MakeShared<FInstancedStruct>();
316   Вызывает NewData->InitializeAs(FrameData.GetStruct(), (uint8*)FrameData.GetBaseData())
318   Вызывает RecordBaseData(FrameDataContainer, MoveTemp(NewData))
```

<a id="sym-76825"></a>

## FLiveLinkUAssetRecorder::OpenSaveDialog

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 322 · function

```
bool FLiveLinkUAssetRecorder::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName) const
```

AST · строки 322–346

```
324 Объявляет — TSharedRef<SWindow> RootWindow = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkHub()->GetRootWindow();
326 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
328 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
329 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
330 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(ULiveLinkRecording::StaticClass()->GetClassPathName())
331 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
332 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveLiveLinkRecordingDialogTitle", "Save Live Link Recording")
333 Записывает в SaveAssetDialogConfig.WindowOverride значение RootWindow
336 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
337 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
339 Если (!SaveObjectPath.IsEmpty())
341   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
342   Возвращает true
345 Возвращает false
```

<a id="sym-76826"></a>

## FLiveLinkUAssetRecorder::SaveRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 348 · function

```
void FLiveLinkUAssetRecorder::SaveRecording(FLiveLinkUAssetRecordingData && InRecordingData,double InRecordingLength,bool bIncrementTake,const TObjectPtr<ULiveLinkPreset> & InPreset,const FFrameRate * InFrameRate,const FString & InFilePath)
```

AST · строки 348–400

```
352 Объявляет — FString PackageName = InFilePath;
353 Если (PackageName.IsEmpty() && !GetSavePresetPackageName(PackageName))
355   Завершает вызов без значения
359 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
360 Объявляет — UPackage* Package = FindPackage(NULL, *PackageName);
361 Объявляет — ULiveLinkUAssetRecording* Recording = nullptr;
363 Записывает в Package значение CreatePackage(*PackageName)
364 Записывает в Recording значение NewObject<ULiveLinkUAssetRecording>(Package, *NewAssetName, RF_Public | RF_Standalone)
366 Если (Recording)
368   Вызывает Recording->InitializeNewRecordingData(MoveTemp(InRecordingData), InRecordingLength)
370   Если (InPreset)
374     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(InPreset, Recording->RecordingPreset)
377   Если (InFrameRate)
379     Записывает в Recording->FrameRate значение *InFrameRate
382   Вызывает Recording->MarkPackageDirty()
383   Вызывает FAssetRegistryModule::AssetCreated(Recording)
385   Объявляет — const TStrongObjectPtr<ULiveLinkUAssetRecording> NewRecordingStrongPtr(Recording);
389   Объявляет — FAsyncTask<FLiveLinkSaveRecordingAsyncTask>& AsyncTask = *AsyncSaveTasks.Add(NewRecordingStrongPtr, MakeUnique<FAsyncTask<FLiveLinkSaveRecordingAsyncTask>>(Recording, this));
391   Вызывает AsyncTask.StartBackgroundTask()
395 Если (bIncrementTake)
397   Объявляет — ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
398   Вызывает SessionInfo.SetTakeNumber(SessionInfo.GetTakeNumber() + 1)
```

<a id="sym-76827"></a>

## FLiveLinkUAssetRecorder::SaveRecordingInPlace

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 402 · function

```
void FLiveLinkUAssetRecorder::SaveRecordingInPlace(ULiveLinkUAssetRecording * InRecording)
```

AST · строки 402–419

```
404 Если (!InRecording)
406   Завершает вызов без значения
409 Записывает в InRecording->SavedRecordingVersion значение UE::LiveLinkHub::Private::RecordingVersions::Latest
410 Вызывает InRecording->MarkPackageDirty()
412 Объявляет — const TStrongObjectPtr<ULiveLinkUAssetRecording> NewRecordingStrongPtr(InRecording);
416 Объявляет — FAsyncTask<FLiveLinkSaveRecordingAsyncTask>& AsyncTask = *AsyncSaveTasks.Add(NewRecordingStrongPtr, MakeUnique<FAsyncTask<FLiveLinkSaveRecordingAsyncTask>>(InRecording, this));
418 Вызывает AsyncTask.StartBackgroundTask()
```

<a id="sym-76828"></a>

## FLiveLinkUAssetRecorder::RecordInitialStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 421 · function

```
void FLiveLinkUAssetRecorder::RecordInitialStaticData()
```

AST · строки 421–434

```
423 Объявляет — FLiveLinkHubClient* LiveLinkClient = static_cast<FLiveLinkHubClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
424 Объявляет — TArray<FLiveLinkSubjectKey> Subjects = LiveLinkClient->GetSubjects(true, true);
426 Перебор — for (const FLiveLinkSubjectKey& Subject : Subjects)
428   Объявляет — TOptional<FLiveLinkRecordingStaticDataContainer> StaticDataContainer = UE::AssetRecorderUtils::Private::CreateStaticDataContainerFromFrameData(Subject);
429   Если (StaticDataContainer)
431     Вызывает CurrentRecording->StaticData.Add(Subject, MoveTemp(*StaticDataContainer))
```

<a id="sym-76829"></a>

## FLiveLinkUAssetRecorder::OnRecordingDataSaved_GameThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 436 · function

```
void FLiveLinkUAssetRecorder::OnRecordingDataSaved_GameThread(FLiveLinkSaveRecordingAsyncTask * InTask)
```

AST · строки 436–454

```
438 Объявляет — const TStrongObjectPtr<ULiveLinkUAssetRecording> Recording = InTask->GetRecording().Pin();
439 Если (ensure(Recording.IsValid()))
441   Объявляет — FSavePackageArgs SavePackageArgs;
442   Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
443   Записывает в SavePackageArgs.Error значение GLog
444   Записывает в SavePackageArgs.SaveFlags значение SAVE_Async
446   Объявляет — const FString PackageFileName = FPackageName::LongPackageNameToFilename(Recording->GetPackage()->GetName(), FPackageName::GetAssetPackageExtension());
447   Если (!UPackage::SavePackage(Recording->GetPackage(), Recording.Get(), *PackageFileName, MoveTemp(SavePackageArgs)))
449     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Package '%ls' was not saved", *PackageFileName)
453 Вызывает InTask->NotifyPackageSaveStarted()
```

<a id="sym-76830"></a>

## FLiveLinkUAssetRecorder::OnRecordingSaveThreadFinished_GameThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 456 · function

```
void FLiveLinkUAssetRecorder::OnRecordingSaveThreadFinished_GameThread(FLiveLinkSaveRecordingAsyncTask * InTask)
```

AST · строки 456–491

```
459 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
460 Объявляет — const FString RecordingMountPoint = UE::AssetRecorderUtils::Private::GetRecordingMountPoint();
461 Вызывает AssetRegistryModule.Get().ScanPathsSynchronous({ RecordingMountPoint }, true)
463 Объявляет — TStrongObjectPtr<ULiveLinkUAssetRecording> Recording = InTask->GetRecording().Pin();
464 Если (ensure(Recording.IsValid()))
467   Если (const TUniquePtr<FAsyncTask<FLiveLinkSaveRecordingAsyncTask>>* AsyncTask = AsyncSaveTasks.Find(Recording))
469     Вызывает AsyncTask->Get()->EnsureCompletion()
470     Вызывает ensure(AsyncSaveTasks.Remove(Recording) > 0)
472   Иначе
474     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Could not find save task for recording: '%ls'", *Recording->GetName())
477   Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
478   Объявляет — const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = LiveLinkHubModule.GetPlaybackController()->GetRecording();
480   Объявляет — UPackage* PackageToUnload = Recording->GetPackage();
481   Объявляет — const bool bIsPlayingThisRecording = PlaybackRecording.Get() == Recording.Get();
483   Если (!bIsPlayingThisRecording)
486     Вызывает Recording.Reset()
487     Объявляет — constexpr bool bUnloadNextTick = true;
488     Вызывает LiveLinkHubModule.GetPlaybackController()->UnloadRecordingPackage(PackageToUnload, bUnloadNextTick)
```

<a id="sym-76831"></a>

## FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::DoWork

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.cpp, строка 493 · function

```
void FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::DoWork()
```

Границы Ctags · строки 493–524

```
495 Вызывает check(LiveLinkRecording.IsValid())
498 Вызывает LiveLinkRecording->SaveRecordingData()
501 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateRaw(Recorder, &FLiveLinkUAssetRecorder::OnRecordingDataSaved_GameThread, this), TStatId(), nullptr, ENamedThreads::GameThread)
508 Объявляет — constexpr uint32 TimeoutMillis = 5000;
509 Если (!PackageSaveStartedEvent->Wait(TimeoutMillis))
511   Вызывает UE_LOGF(LogLiveLinkHub, Error, "Timed out waiting for package save.")
516 Вызывает UPackage::WaitForAsyncFileWrites()
519 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateRaw(Recorder, &FLiveLinkUAssetRecorder::OnRecordingSaveThreadFinished_GameThread, this), TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-76832"></a>

## FLiveLinkUAssetRecorder::StartRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 22 · prototype

```
void FLiveLinkUAssetRecorder::StartRecording()
```

[Разбор связанной реализации](symbols-0077.md#sym-76816)

Комментарий исходника

```
~ Begin ILiveLinkRecorder
```

<a id="sym-76833"></a>

## FLiveLinkUAssetRecorder::StopRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 23 · prototype

```
void FLiveLinkUAssetRecorder::StopRecording()
```

[Разбор связанной реализации](symbols-0077.md#sym-76817)

<a id="sym-76834"></a>

## FLiveLinkUAssetRecorder::RecordStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 24 · prototype

```
void FLiveLinkUAssetRecorder::RecordStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76823)

<a id="sym-76835"></a>

## FLiveLinkUAssetRecorder::RecordFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 25 · prototype

```
void FLiveLinkUAssetRecorder::RecordFrameData(const FLiveLinkSubjectKey & SubjectKey,const FLiveLinkFrameDataStruct & FrameData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76824)

<a id="sym-76836"></a>

## FLiveLinkUAssetRecorder::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 26 · prototype

```
bool FLiveLinkUAssetRecorder::IsRecording() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76818)

<a id="sym-76837"></a>

## FLiveLinkUAssetRecorder::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 27 · prototype

```
bool FLiveLinkUAssetRecorder::CanRecord(FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76819)

<a id="sym-76838"></a>

## FLiveLinkUAssetRecorder::SaveFromExistingRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 28 · prototype

```
void FLiveLinkUAssetRecorder::SaveFromExistingRecording(ULiveLinkRecording * InRecording,const FString & InFilePath,bool bUpgradeInPlace)
```

[Разбор связанной реализации](symbols-0077.md#sym-76820)

<a id="sym-76839"></a>

## FLiveLinkUAssetRecorder::GetSavePresetPackageName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 29 · prototype

```
bool FLiveLinkUAssetRecorder::GetSavePresetPackageName(FString & OutName,const FString & InDefaultName=FString (),bool bAlwaysOpenSaveAsDialog=false) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76821)

<a id="sym-76840"></a>

## FLiveLinkUAssetRecorder::OpenSaveDialog

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 34 · prototype

```
bool FLiveLinkUAssetRecorder::OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76825)

Комментарий исходника

```
Prompt the user for a destination path for the recording.
```

<a id="sym-76841"></a>

## FLiveLinkUAssetRecorder::SaveRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 36 · prototype

```
void FLiveLinkUAssetRecorder::SaveRecording(FLiveLinkUAssetRecordingData && InRecordingData,double InRecordingLength,bool bIncrementTake,const TObjectPtr<ULiveLinkPreset> & InPreset=nullptr,const FFrameRate * InFrameRate=nullptr,const FString & InFilePath=FString ())
```

[Разбор связанной реализации](symbols-0077.md#sym-76826)

Комментарий исходника

```
Create a recording package and save it.
```

<a id="sym-76842"></a>

## FLiveLinkUAssetRecorder::SaveRecordingInPlace

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 39 · prototype

```
void FLiveLinkUAssetRecorder::SaveRecordingInPlace(ULiveLinkUAssetRecording * InRecording)
```

[Разбор связанной реализации](symbols-0077.md#sym-76827)

<a id="sym-76843"></a>

## FLiveLinkUAssetRecorder::RecordBaseData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 41 · prototype

```
void FLiveLinkUAssetRecorder::RecordBaseData(FLiveLinkRecordingBaseDataContainer & StaticDataContainer,TSharedPtr<FInstancedStruct> && DataToRecord)
```

[Разбор связанной реализации](symbols-0077.md#sym-76822)

Комментарий исходника

```
Record data to a ULiveLinkRecording object.
```

<a id="sym-76844"></a>

## FLiveLinkUAssetRecorder::RecordInitialStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 43 · prototype

```
void FLiveLinkUAssetRecorder::RecordInitialStaticData()
```

[Разбор связанной реализации](symbols-0077.md#sym-76828)

Комментарий исходника

```
Record initial data for all livelink subjects. (Useful when static data was sent before the recording started).
```

<a id="sym-76845"></a>

## FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::FLiveLinkSaveRecordingAsyncTask

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 49 · function

```
FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::FLiveLinkSaveRecordingAsyncTask(ULiveLinkUAssetRecording * InLiveLinkRecording,FLiveLinkUAssetRecorder * InRecorder)
```

AST · строки 49–53

```
51 Записывает в LiveLinkRecording значение InLiveLinkRecording
52 Записывает в Recorder значение InRecorder
```

<a id="sym-76846"></a>

## FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::GetStatId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 55 · function

```
TStatId FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами LiveLinkSaveRecordingAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(LiveLinkSaveRecordingAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-76847"></a>

## FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::DoWork

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 60 · prototype

```
void FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0077.md#sym-76831)

<a id="sym-76848"></a>

## FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::NotifyPackageSaveStarted

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 63 · function

```
void FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::NotifyPackageSaveStarted()
```

Передаёт управление PackageSaveStartedEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает PackageSaveStartedEvent->Trigger()
```

<a id="sym-76849"></a>

## FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::GetRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 65 · function

```
TWeakObjectPtr<ULiveLinkUAssetRecording> FLiveLinkUAssetRecorder::FLiveLinkSaveRecordingAsyncTask::GetRecording() const
```

AST · строки 65–65

```
65 Возвращает LiveLinkRecording
```

<a id="sym-76850"></a>

## FLiveLinkUAssetRecorder::OnRecordingDataSaved_GameThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 77 · prototype

```
void FLiveLinkUAssetRecorder::OnRecordingDataSaved_GameThread(FLiveLinkSaveRecordingAsyncTask * InTask)
```

[Разбор связанной реализации](symbols-0077.md#sym-76829)

Комментарий исходника

```
Called on the game thread after the recording data has been saved.
```

<a id="sym-76851"></a>

## FLiveLinkUAssetRecorder::OnRecordingSaveThreadFinished_GameThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecorder.h, строка 79 · prototype

```
void FLiveLinkUAssetRecorder::OnRecordingSaveThreadFinished_GameThread(FLiveLinkSaveRecordingAsyncTask * InTask)
```

[Разбор связанной реализации](symbols-0077.md#sym-76830)

Комментарий исходника

```
Called when the async save thread has finished.
```

<a id="sym-76852"></a>

## UE::LiveLinkHub::Compression::Compress

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 31 · function

```
void UE::LiveLinkHub::Compression::Compress(TArray<uint8> & InBytes)
```

AST · строки 31–49

```
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkUAssetRecording::Compress)
35 Объявляет — TArray<uint8> OutCompressedData;
36 Объявляет — ECompressionFlags CompressFlags = COMPRESS_BiasMemory;
37 Объявляет — int32 CompressedSize = FCompression::CompressMemoryBound(CompressionAlgo, InBytes.Num(), CompressFlags);
38 Вызывает OutCompressedData.SetNumUninitialized(CompressedSize)
40 Если (FCompression::CompressMemory(CompressionAlgo, OutCompressedData.GetData(), CompressedSize, InBytes.GetData(), InBytes.Num(), CompressFlags))
42   Вызывает OutCompressedData.SetNum(CompressedSize, EAllowShrinking::No)
43   Записывает в InBytes значение MoveTemp(OutCompressedData)
45 Иначе
47   Вызывает ensureAlways(false)
```

<a id="sym-76853"></a>

## UE::LiveLinkHub::Compression::Decompress

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 52 · function

```
TArray<uint8> UE::LiveLinkHub::Compression::Decompress(FName InCompressionMethod,TArray<uint8> & InBytes,int32 UncompressedSize)
```

AST · строки 52–61

```
54 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkUAssetRecording::Decompress)
56 Объявляет — TArray<uint8> UncompressedData;
57 Вызывает UncompressedData.SetNumUninitialized(UncompressedSize)
59 Вызывает ensure(FCompression::UncompressMemory(InCompressionMethod, UncompressedData.GetData(), UncompressedData.Num(), InBytes.GetData(), InBytes.Num(), COMPRESS_BiasMemory))
60 Возвращает UncompressedData
```

<a id="sym-76854"></a>

## ULiveLinkUAssetRecording::~ULiveLinkUAssetRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 64 · function

```
ULiveLinkUAssetRecording::~ULiveLinkUAssetRecording()
```

AST · строки 64–85

```
66 Если (!IsTemplate())
68   Если (!IsEngineExitRequested())
70     Вызывает UnloadRecordingData()
72   Иначе
74     Записывает в bCancelStream значение true
75     Если (AsyncStreamTask.IsValid())
77       Если (!AsyncStreamTask->Cancel())
79         Вызывает AsyncStreamTask->EnsureCompletion()
81       Вызывает AsyncStreamTask.Reset()
```

<a id="sym-76855"></a>

## ULiveLinkUAssetRecording::Serialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 87 · function

```
void ULiveLinkUAssetRecording::Serialize(FArchive & Ar)
```

AST · строки 87–91

```
89 Вызывает Super::Serialize(Ar)
90 Вызывает AnimationData.Serialize(Ar, this)
```

<a id="sym-76856"></a>

## ULiveLinkUAssetRecording::PostDuplicate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 93 · function

```
void ULiveLinkUAssetRecording::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 93–101

```
95 Вызывает Super::PostDuplicate(DuplicateMode)
97 Если (DuplicateMode == EDuplicateMode::Normal)
99   Вызывает EjectAndUnload()
```

<a id="sym-76857"></a>

## ULiveLinkUAssetRecording::PostRename

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 103 · function

```
void ULiveLinkUAssetRecording::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 103–108

```
105 Вызывает Super::PostRename(OldOuter, OldName)
107 Вызывает EjectAndUnload()
```

<a id="sym-76858"></a>

## ULiveLinkUAssetRecording::GetLastFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 110 · function

```
FQualifiedFrameTime ULiveLinkUAssetRecording::GetLastFrameTime() const
```

AST · строки 110–116

```
112 Объявляет — const FFrameRate Rate = GetGlobalFrameRate();
113 Объявляет — const FFrameTime FrameTime = Rate.AsFrameTime(GetLastTimestamp());
114 Объявляет — const FQualifiedFrameTime QFrameTime(FrameTime, Rate);
115 Возвращает QFrameTime
```

<a id="sym-76859"></a>

## ULiveLinkUAssetRecording::GetGlobalFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 118 · function

```
FFrameRate ULiveLinkUAssetRecording::GetGlobalFrameRate() const
```

AST · строки 118–121

```
120 Возвращает RecordingLastTimestampFramerate.IsValid() ? RecordingLastTimestampFramerate : FFrameRate(60, 1)
```

<a id="sym-76860"></a>

## ULiveLinkUAssetRecording::LoadEntireRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 123 · function

```
void ULiveLinkUAssetRecording::LoadEntireRecording()
```

AST · строки 123–152

```
125 Объявляет — auto LoadEntireRecordingLambda = [this]() { const int32 SavedMaxFrames = GetMaxFrames(); if (SavedMaxFrames <= 0) { UE_LOGF(LogLiveLinkHub, Warning, "Could not load the recording because the max frame size is 0."); return; } // Start from a clean state. UnloadRecordingData(); bIsPerformingFullLoad = true; LoadRecordingData(0, SavedMaxFrames); };
141 Если (!bPerformedInitialLoad)
143   Вызывает GetOnRecordingInitialLoad().BindLambda(LoadEntireRecordingLambda)
146   Вызывает LoadRecordingData(0, 1)
148 Иначе
150   Вызывает LoadEntireRecordingLambda()
```

<a id="sym-76861"></a>

## ULiveLinkUAssetRecording::LoadEntireRecording::__anonf55f2c9c0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 126 · function

```
ULiveLinkUAssetRecording::LoadEntireRecording::__anonf55f2c9c0102()
```

Лямбда AST · строки 126–139

```
125 Захват лямбды — [this]
127 Объявляет — const int32 SavedMaxFrames = GetMaxFrames();
128 Если (SavedMaxFrames <= 0)
130   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not load the recording because the max frame size is 0.")
131   Завершает вызов без значения
134 Вызывает UnloadRecordingData()
136 Записывает в bIsPerformingFullLoad значение true
138 Вызывает LoadRecordingData(0, SavedMaxFrames)
```

<a id="sym-76862"></a>

## ULiveLinkUAssetRecording::SaveRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 154 · function

```
void ULiveLinkUAssetRecording::SaveRecordingData()
```

AST · строки 154–185

```
156 Записывает в bIsSavingRecordingData значение true
158 Объявляет — TArray64<uint8> Memory;
159 Объявляет — FMemoryWriter64 Archive(Memory);
161 Объявляет — int32 RecordingVersionToSave = CurrentRecordingVersion;
162 Операция — Archive << RecordingVersionToSave
165 Объявляет — int32 NumStaticData = RecordingData.StaticData.Num();
166 Операция — Archive << NumStaticData
168 Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkRecordingStaticDataContainer>& StaticData : RecordingData.StaticData)
170   Вызывает SaveFrameData(&Archive, StaticData.Key, StaticData.Value)
174 Объявляет — int32 NumFrameData = RecordingData.FrameData.Num();
175 Операция — Archive << NumFrameData
177 Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkRecordingBaseDataContainer>& FrameData : RecordingData.FrameData)
179   Вызывает SaveFrameData(&Archive, FrameData.Key, FrameData.Value)
182 Вызывает AnimationData.WriteBulkData(Memory)
184 Записывает в bIsSavingRecordingData значение false
```

<a id="sym-76863"></a>

## ULiveLinkUAssetRecording::LoadRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 187 · function

```
void ULiveLinkUAssetRecording::LoadRecordingData(int32 InInitialFrame,int32 InNumFramesToLoad)
```

AST · строки 187–244

```
189 Если (bIsFullyLoaded)
191   Завершает вызов без значения
194 Записывает в bCancelStream значение false
195 Записывает в bPauseStream значение false
196 Вызывает OnStreamPausedEvent->Reset()
197 Вызывает OnStreamUnpausedEvent->Reset()
199 Объявляет — int32 StartFrame = InInitialFrame - InNumFramesToLoad;
200 Если (StartFrame < 0)
202   Записывает в StartFrame значение 0
206 Записывает в InNumFramesToLoad значение (InNumFramesToLoad * 2) + 1
209 Если (!AsyncStreamTask.IsValid())
211   Вызывает FrameFileData.Empty()
215 Объявляет — const int32 FramesPastLimit = FMath::Max(0, (StartFrame + InNumFramesToLoad) - GetMaxFrames());
216 Записывает в EarliestFrameToStream значение StartFrame - FramesPastLimit
218 Если (InitialFrameToStream != InInitialFrame)
222   Записывает в StreamingFrameChangeFromFrame значение InitialFrameToStream
223   Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Stream initial frame changed from: %d to %d ", InInitialFrame, InitialFrameToStream)
226 Записывает в InitialFrameToStream значение InInitialFrame
227 Записывает в TotalFramesToStream значение InNumFramesToLoad
229 Если (!OnPreGarbageCollectHandle.IsValid())
231   Записывает в OnPreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &ULiveLinkUAssetRecording::OnPreGarbageCollect)
234 Если (!OnPostGarbageCollectHandle.IsValid())
236   Записывает в OnPostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &ULiveLinkUAssetRecording::OnPostGarbageCollect)
239 Если (!AsyncStreamTask.IsValid())
241   Записывает в AsyncStreamTask значение MakeUnique<FAsyncTask<FLiveLinkStreamAsyncTask>>(this)
242   Вызывает AsyncStreamTask->StartBackgroundTask()
```

<a id="sym-76864"></a>

## ULiveLinkUAssetRecording::LoadEntireRecordingForUpgrade

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 246 · function

```
void ULiveLinkUAssetRecording::LoadEntireRecordingForUpgrade()
```

AST · строки 246–250

```
248 Записывает в bIsUpgrading значение true
249 Вызывает LoadEntireRecording()
```

<a id="sym-76865"></a>

## ULiveLinkUAssetRecording::UnloadRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 252 · function

```
void ULiveLinkUAssetRecording::UnloadRecordingData()
```

AST · строки 252–314

```
257 Объявляет — const UPackage* Package = (GetOuter() == nullptr) ? nullptr : GetPackage();
258 Если (IsSavingRecordingData() || (Package && Package->HasAnyPackageFlags(PKG_IsSaving)))
260   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Attempted to unload %ls while the package was still being saved", *GetName())
261   Завершает вызов без значения
264 Записывает в bIsPerformingFullLoad значение false
266 Записывает в bCancelStream значение true
267 Вызывает UnpauseStream()
268 Записывает в bIsFullyLoaded значение false
270 Если (AsyncStreamTask.IsValid())
272   Если (!AsyncStreamTask->Cancel())
274     Вызывает AsyncStreamTask->EnsureCompletion()
276   Вызывает AsyncStreamTask.Reset()
279 Если (OnPreGarbageCollectHandle.IsValid())
281   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(OnPreGarbageCollectHandle)
282   Вызывает OnPreGarbageCollectHandle.Reset()
285 Если (OnPostGarbageCollectHandle.IsValid())
287   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(OnPostGarbageCollectHandle)
288   Вызывает OnPostGarbageCollectHandle.Reset()
291 Записывает в bPerformedInitialLoad значение false
293 Вызывает AnimationData.UnloadBulkData()
295 Вызывает FrameFileData.Empty()
296 Записывает в RecordingMaxFrames значение 0
297 Записывает в RecordingLastTimestamp значение 0.0
298 Записывает в MaxFrameDiskSize значение 0
299 Записывает в EarliestFrameToStream значение 0
300 Записывает в InitialFrameToStream значение 0
301 Записывает в TotalFramesToStream значение 0
303 Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkRecordingStaticDataContainer>& StaticData : RecordingData.StaticData)
305   Вызывает StaticData.Value.Timestamps.Empty()
306   Вызывает StaticData.Value.RecordedData.Empty()
309 Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkRecordingBaseDataContainer>& FrameData : RecordingData.FrameData)
311   Вызывает FrameData.Value.Timestamps.Empty()
312   Вызывает FrameData.Value.RecordedData.Empty()
```

<a id="sym-76866"></a>

## ULiveLinkUAssetRecording::WaitForBufferedFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 316 · function

```
bool ULiveLinkUAssetRecording::WaitForBufferedFrames(int32 InMinFrame,int32 InMaxFrame)
```

AST · строки 316–365

```
318 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::WaitForBufferedFrames"), STAT_ULiveLinkUAssetRecording_WaitForBufferedFrames, STATGROUP_LiveLinkHub)
320 Если (AsyncStreamTask.IsValid())
323   Цикл с условием — while (!bPerformedInitialLoad)
325     Если (bCancelStream)
328       Вызывает UnloadRecordingData()
329       Возвращает false
331     Вызывает FPlatformProcess::Sleep(0.002f)
334   Объявляет — const int32 EndFrame = FMath::Clamp(GetLastFrameTime().Time.RoundToFrame().Value, 0, RecordingMaxFrames - 1);
335   Если (EndFrame <= 0)
337     Возвращает true
342   Записывает в InMinFrame значение FMath::Clamp(InMinFrame, 0, EndFrame)
343   Записывает в InMaxFrame значение FMath::Clamp(InMaxFrame, 0, EndFrame)
345   Объявляет — const int32 InTotalFrames = InMaxFrame - InMinFrame + 1;
346   Объявляет — const TRange<int32> InRange = UE::LiveLinkHub::RangeHelpers::Private::MakeInclusiveRange(InMinFrame, InMaxFrame);
348   Цикл с условием — while (true)
350     Если (InTotalFrames > TotalFramesToStream || IsFrameRangeBuffered(InRange) || AsyncStreamTask->IsDone())
354       Выходит из ближайшего цикла или switch — break;
360     Вызывает FPlatformProcess::Sleep(0.002f)
364 Возвращает true
```

<a id="sym-76867"></a>

## ULiveLinkUAssetRecording::GetBufferedFrameRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 367 · function

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> ULiveLinkUAssetRecording::GetBufferedFrameRanges(bool bIncludeInactive) const
```

AST · строки 367–383

```
369 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::GetBufferedFrameRanges"), STAT_ULiveLinkUAssetRecording_GetBufferedFrameRanges, STATGROUP_LiveLinkHub)
371 Если (bIsFullyLoaded)
373   Возвращает { UE::LiveLinkHub::RangeHelpers::Private::MakeInclusiveRange(0, RecordingMaxFrames - 1) }
376 Объявляет — FScopeLock Lock(&BufferedFrameMutex);
377 Объявляет — UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> Result = BufferedFrameRanges;
378 Если (bIncludeInactive)
380   Вызывает Result.Append(InactiveBufferedFrameRanges)
382 Возвращает Result
```

<a id="sym-76868"></a>

## ULiveLinkUAssetRecording::IsFrameRangeBuffered

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 385 · function

```
bool ULiveLinkUAssetRecording::IsFrameRangeBuffered(const TRange<int32> & InRange) const
```

AST · строки 385–452

```
387 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::IsFrameRangeBuffered"), STAT_ULiveLinkUAssetRecording_IsFrameRangeBuffered, STATGROUP_LiveLinkHub)
389 Объявляет — TRangeSet<int32> Union;
391 Объявляет — const UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> Ranges = GetBufferedFrameRanges(/*bIncludeInactive*/ false);
392 Перебор — for (const TRange<int32>& Range : Ranges)
394   Если (!Range.IsEmpty())
396     Вызывает Union.Add(Range)
401 Если (Union.Contains(InRange))
418   Объявляет — const FQualifiedFrameTime TargetFrame(FFrameTime(InRange.GetLowerBoundValue()), GetGlobalFrameRate());
419   Объявляет — const double TargetFrameTime = TargetFrame.AsSeconds();
420   Объявляет — const int32 FrameIdx = TargetFrame.Time.GetFrame().Value;
422   Объявляет — using namespace UE::LiveLinkHub::FrameData::Private;
425   Перебор — for (const TPair<FLiveLinkSubjectKey, FLiveLinkRecordingBaseDataContainer>& Pair : RecordingData.FrameData)
428     Если (!Pair.Value.IsFrameLoaded(FrameIdx))
434       Объявляет — const FFrameMetaData& MetaData = FrameFileData.FindChecked(Pair.Key);
439       Объявляет — const int32 LocalTargetFrameHint = TargetFrame.ConvertTo(MetaData.LocalFrameRate).FrameNumber.Value;
440       Объявляет — const int32 ClosestFrameIdx = MetaData.FindFrameFromTimestamp(TargetFrameTime, LocalTargetFrameHint);
441       Если (!Pair.Value.IsFrameLoaded(ClosestFrameIdx))
443         Возвращает false
448   Возвращает true
451 Возвращает false
```

<a id="sym-76869"></a>

## ULiveLinkUAssetRecording::CopyRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 454 · function

```
void ULiveLinkUAssetRecording::CopyRecordingData(FLiveLinkPlaybackTracks & InOutLiveLinkPlaybackTracks) const
```

AST · строки 454–489

```
456 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::CopyRecordingData"), STAT_ULiveLinkUAssetRecording_CopyRecordingData, STATGROUP_LiveLinkHub)
458 Объявляет — FScopeLock Lock(&DataContainerMutex);
460 Перебор — for (const TPair<FLiveLinkSubjectKey, FLiveLinkRecordingStaticDataContainer>& Pair : RecordingData.StaticData)
464   Объявляет — FLiveLinkSubjectKey StaticSubjectKey = Pair.Key;
465   Записывает в StaticSubjectKey.SubjectName.Name значение *(StaticSubjectKey.SubjectName.ToString() + "_STATIC")
466   Объявляет — FLiveLinkPlaybackTrack& PlaybackTrack = InOutLiveLinkPlaybackTracks.Tracks.FindOrAdd(StaticSubjectKey);
468   Записывает в PlaybackTrack.FrameData значение Pair.Value.RecordedData
469   Записывает в PlaybackTrack.Timestamps значение TConstArrayView<double>(Pair.Value.Timestamps)
470   Записывает в PlaybackTrack.LiveLinkRole значение Pair.Value.Role
471   Записывает в PlaybackTrack.SubjectKey значение Pair.Key
472   Записывает в PlaybackTrack.StartIndexOffset значение Pair.Value.RecordedDataStartFrame
477 Перебор — for (const TPair<FLiveLinkSubjectKey, FLiveLinkRecordingBaseDataContainer>& Pair : RecordingData.FrameData)
479   Объявляет — FLiveLinkPlaybackTrack& PlaybackTrack = InOutLiveLinkPlaybackTracks.Tracks.FindOrAdd(Pair.Key);
481   Объявляет — const UE::LiveLinkHub::FrameData::Private::FFrameMetaData& MetaData = FrameFileData.FindChecked(Pair.Key);
483   Записывает в PlaybackTrack.FrameData значение Pair.Value.RecordedData
484   Записывает в PlaybackTrack.Timestamps значение TConstArrayView<double>(Pair.Value.Timestamps)
485   Записывает в PlaybackTrack.SubjectKey значение Pair.Key
486   Записывает в PlaybackTrack.StartIndexOffset значение Pair.Value.RecordedDataStartFrame
487   Записывает в PlaybackTrack.LocalFrameRate значение MetaData.LocalFrameRate
```

<a id="sym-76870"></a>

## ULiveLinkUAssetRecording::InitializeNewRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 491 · function

```
void ULiveLinkUAssetRecording::InitializeNewRecordingData(FLiveLinkUAssetRecordingData && InRecordingData,double InRecordingLengthSeconds)
```

AST · строки 491–533

```
493 Записывает в RecordingData значение MoveTemp(InRecordingData)
494 Записывает в LengthInSeconds значение InRecordingLengthSeconds
495 Записывает в SavedRecordingVersion значение CurrentRecordingVersion
496 Записывает в FrameRate значение FApp::GetTimecodeFrameRate()
497 Вызывает RecordingPreset->BuildFromClient()
499 Объявляет — int32 MaxFrames = 0;
500 Объявляет — double MaxLastTimestamp = 0.0;
501 Перебор — for (const TTuple<FLiveLinkSubjectKey, FLiveLinkRecordingBaseDataContainer>& FrameData : RecordingData.FrameData)
503   Объявляет — const int32 LocalMaxFrames = FrameData.Value.Timestamps.Num();
504   Если (LocalMaxFrames > MaxFrames)
506     Записывает в MaxFrames значение LocalMaxFrames
509   Объявляет — double LocalLastTimestamp = 0.0;
510   Если (FrameData.Value.Timestamps.Num() > 0)
512     Записывает в LocalLastTimestamp значение FrameData.Value.Timestamps.Last()
513     Если (LocalLastTimestamp > MaxLastTimestamp)
515       Записывает в MaxLastTimestamp значение LocalLastTimestamp
520   Объявляет — UE::LiveLinkHub::FrameData::Private::FFrameMetaData MetaData;
522   Записывает в MetaData.LastTimestamp значение LocalLastTimestamp
523   Записывает в MetaData.MaxFrames значение LocalMaxFrames
524   Записывает в MetaData.LocalFrameRate значение CalculateFrameRate(LocalMaxFrames, LocalLastTimestamp)
526   Вызывает FrameFileData.Add(FrameData.Key, MoveTemp(MetaData))
529 Записывает в RecordingMaxFrames значение MaxFrames
530 Записывает в RecordingLastTimestamp значение MaxLastTimestamp
532 Записывает в bIsFullyLoaded значение true
```

<a id="sym-76871"></a>

## ULiveLinkUAssetRecording::CalculateFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 535 · function

```
FFrameRate ULiveLinkUAssetRecording::CalculateFrameRate(const int32 InMaxFrames,const double InTime)
```

AST · строки 535–549

```
537 Объявляет — const double FramesPerSecond = InTime > 0.0 ? InMaxFrames / InTime : 0.0;
539 Объявляет — const double IntegralPart = FMath::FloorToDouble(FramesPerSecond);
540 Объявляет — const double FractionalPart = FramesPerSecond - IntegralPart;
542 Объявляет — constexpr uint32 Precision = 100000;
543 Объявляет — const uint32 Divisor = FMath::GreatestCommonDivisor(FMath::RoundToDouble(FractionalPart * Precision), Precision);
545 Объявляет — const uint32 Denominator = Precision / Divisor;
546 Объявляет — const uint32 Numerator = IntegralPart * Denominator + FMath::RoundToDouble(FractionalPart * Precision) / Divisor;
548 Возвращает FFrameRate(Numerator, Denominator)
```

<a id="sym-76872"></a>

## ULiveLinkUAssetRecording::SaveFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 551 · function

```
void ULiveLinkUAssetRecording::SaveFrameData(FArchive * InFileWriter,const FLiveLinkSubjectKey & InSubjectKey,FLiveLinkRecordingBaseDataContainer & InBaseDataContainer)
```

AST · строки 551–666

```
554 Вызывает InBaseDataContainer.ValidateData()
557 Объявляет — FGuid Source = InSubjectKey.Source;
558 Объявляет — FString SubjectName = InSubjectKey.SubjectName.ToString();
559 Объявляет — int32 NumFrames = InBaseDataContainer.RecordedData.Num();
562 Объявляет — const uint64 FrameHeaderSizePosition = InFileWriter->Tell();
563 Объявляет — int32 FrameHeaderSize = 0;
564 Операция — *InFileWriter << FrameHeaderSize
565 Объявляет — const int64 FrameHeaderSizeStart = InFileWriter->Tell();
567 Операция — *InFileWriter << Source
568 Операция — *InFileWriter << SubjectName
569 Операция — *InFileWriter << NumFrames
571 Если (NumFrames == 0)
573   Вызывает UE_LOGF(LogLiveLinkHub, Error, "No frames recorded.")
574   Завершает вызов без значения
577 Объявляет — const UScriptStruct* ScriptStruct = InBaseDataContainer.RecordedData[0]->GetScriptStruct();
578 Объявляет — FString StructTypeName = ScriptStruct->GetPathName();
581 Операция — *InFileWriter << StructTypeName
584 Объявляет — TArray<TTuple<int64, int32>> SerializedFrameSizes;
585 Вызывает SerializedFrameSizes.AddDefaulted(NumFrames)
588 Объявляет — const uint64 SerializedFrameSizePosition = InFileWriter->Tell();
589 Операция — *InFileWriter << SerializedFrameSizes
591 Вызывает SerializedFrameSizes.Reset()
594 Операция — *InFileWriter << InBaseDataContainer.Timestamps
596 Объявляет — FString CompressionMethod = UE::LiveLinkHub::Compression::CompressionAlgo.ToString();
597 Операция — *InFileWriter << CompressionMethod
601 Объявляет — const uint64 CurrentPosition = InFileWriter->Tell();
602 Записывает в FrameHeaderSize значение CurrentPosition - FrameHeaderSizeStart
604 Вызывает InFileWriter->Seek(FrameHeaderSizePosition)
605 Операция — *InFileWriter << FrameHeaderSize
606 Вызывает InFileWriter->Seek(CurrentPosition)
609 Объявляет — int64 RelativeStartPosition = 0;
612 Объявляет — TArray<uint8> Backing;
614 Цикл — for (int32 FrameIdx = 0; FrameIdx < NumFrames; ++FrameIdx)
616   Объявляет — TSharedPtr<FInstancedStruct>& Frame = InBaseDataContainer.RecordedData[FrameIdx];
617   Вызывает check(Frame.IsValid() && Frame->IsValid())
620   Объявляет — const int64 StartFramePosition = InFileWriter->Tell();
623   Операция — *InFileWriter << FrameIdx
626   Объявляет — FMemoryWriter MemoryWriter{ Backing, true };
627   Объявляет — FObjectAndNameAsStringProxyArchive StructAr(MemoryWriter, false);
629   Вызывает Frame->Serialize(StructAr)
631   Объявляет — int32 UncompressedSize = Backing.Num();
632   Операция — *InFileWriter << UncompressedSize
636   Вызывает UE::LiveLinkHub::Compression::Compress(Backing)
637   Вызывает InFileWriter->Serialize(Backing.GetData(), Backing.Num())
639   Вызывает Backing.Reset()
643   Объявляет — const int64 EndFramePosition = InFileWriter->Tell();
644   Объявляет — const int64 CurrentSerializedFrameSize64 = EndFramePosition - StartFramePosition;
647   Вызывает checkf(CurrentSerializedFrameSize64 >= INT32_MIN && CurrentSerializedFrameSize64 <= INT32_MAX, TEXT("Frame size overflow or underflow during save. Frame size: %lld (StartFramePosition: %lld, EndFramePosition: %lld)"), CurrentSerializedFrameSize64, StartFramePosition, EndFramePosition)
651   Объявляет — const int32 CurrentSerializedFrameSize = static_cast<int32>(CurrentSerializedFrameSize64);
653   Вызывает SerializedFrameSizes.Add({ RelativeStartPosition, CurrentSerializedFrameSize })
654   Обновляет RelativeStartPosition операцией += с CurrentSerializedFrameSize
658 Если (SerializedFrameSizes.Num() > 0)
661   Объявляет — const uint64 FinalOffset = InFileWriter->Tell();
662   Вызывает InFileWriter->Seek(SerializedFrameSizePosition)
663   Операция — *InFileWriter << SerializedFrameSizes
664   Вызывает InFileWriter->Seek(FinalOffset)
```

<a id="sym-76873"></a>

## ULiveLinkUAssetRecording::LoadRecordingAsync

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 674 · function

```
void ULiveLinkUAssetRecording::LoadRecordingAsync(int32 InStartFrame,int32 InCurrentFrame,int32 InNumFramesToLoad)
```

AST с фрагментами · строки 674–847

```
676 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadRecordingAsync"), STAT_ULiveLinkUAssetRecording_LoadRecordingAsync, STATGROUP_LiveLinkHub)
678 Объявляет — using namespace UE::LiveLinkHub;
680 Записывает в StreamingFrameChangeFromFrame значение INDEX_NONE
682 Объявляет — const int32 MaxPossibleFrame = RecordingMaxFrames - 1;
683 Записывает в InStartFrame значение FMath::Clamp(InStartFrame, 0, MaxPossibleFrame)
684 Записывает в InCurrentFrame значение FMath::Clamp(InCurrentFrame, 0, MaxPossibleFrame)
685 Объявляет — const int32 EndFrame = InStartFrame + InNumFramesToLoad;
687 Вызывает UE_LOGF(LogLiveLinkHub, Verbose, "Loading recording StartFrame: %d, CurrentFrame: %d, EndFrame: %d ", InStartFrame, InCurrentFrame, EndFrame)
689 Операция — ON_SCOPE_EXIT { const bool bHasPerformedInitialLoad = bPerformedInitialLoad
694 Записывает в bPerformedInitialLoad значение !bCancelStream
696 Если (!bHasPerformedInitialLoad && bPerformedInitialLoad)
698   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([WeakRecording = MakeWeakObjectPtr(this)] () { if (WeakRecording.IsValid()) { WeakRecording->GetOnRecordingInitialLoad().ExecuteIfBound(); } }), TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-76874"></a>

## ULiveLinkUAssetRecording::LoadRecordingAsync::__anonf55f2c9c0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 700 · function

```
ULiveLinkUAssetRecording::LoadRecordingAsync::__anonf55f2c9c0202()
```

Лямбда AST · строки 700–705

```
699 Захват лямбды — [WeakRecording = MakeWeakObjectPtr(this)]
701 Если (WeakRecording.IsValid())
703   Вызывает WeakRecording->GetOnRecordingInitialLoad().ExecuteIfBound()
```

<a id="sym-76875"></a>

## ULiveLinkUAssetRecording::LoadInitialFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 849 · function

```
bool ULiveLinkUAssetRecording::LoadInitialFrameData(UE::LiveLinkHub::FrameData::Private::FFrameMetaData & OutFrameData)
```

AST · строки 849–992

```
851 Объявляет — int32 FrameHeaderSize = 0;
852 Вызывает AnimationData.ReadBulkDataPrimitive(FrameHeaderSize)
855 Объявляет — const TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> Reader = AnimationData.CreateBulkDataMemoryReader(FrameHeaderSize);
857 Объявляет — FGuid KeySource = FGuid();
858 Объявляет — FString KeyName;
860 Операция — Reader->GetMemoryReader() << KeySource
861 Операция — Reader->GetMemoryReader() << KeyName
863 Записывает в OutFrameData.FrameDataSubjectKey значение MakeShared<FLiveLinkSubjectKey>(KeySource, *KeyName)
865 Объявляет — int32 MaxFrames = 0;
866 Операция — Reader->GetMemoryReader() << MaxFrames
868 Если (MaxFrames > RecordingMaxFrames)
870   Записывает в RecordingMaxFrames значение MaxFrames
873 Записывает в OutFrameData.MaxFrames значение MaxFrames
875 Если (MaxFrames > 0)
877   Объявляет — FString StructTypeName;
878   Объявляет — TArray<TTuple<int64, int32>> SerializedFrameSizes;
880   Операция — Reader->GetMemoryReader() << StructTypeName
882   Если (RecordingVersionBeingLoaded < UE::LiveLinkHub::Private::RecordingVersions::DynamicFrameSizes)
885     Объявляет — int32 SerializedFrameSize = 0;
886     Вызывает AnimationData.ReadBulkDataPrimitive(SerializedFrameSize)
888     Вызывает SerializedFrameSizes.Init({ 0, sizeof(int32) + sizeof(double) + SerializedFrameSize }, MaxFrames)
890   Иначе
892     Операция — Reader->GetMemoryReader() << SerializedFrameSizes
895   Записывает в OutFrameData.FrameDiskSizes значение MoveTemp(SerializedFrameSizes)
896   Записывает в OutFrameData.RecordingStartFrameFilePosition значение AnimationData.GetBulkDataOffset()
898   Записывает в OutFrameData.LoadedStruct значение FindObject<UScriptStruct>(nullptr, *StructTypeName, EFindObjectFlags::ExactClass)
899   Если (!OutFrameData.LoadedStruct.IsValid())
901     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Script struct type '%ls' not found.", *StructTypeName)
902     Возвращает false
906   Если (OutFrameData.FrameDiskSizes.Num() > 0)
908     Объявляет — bool bIsConsistentSize = true;
909     Объявляет — int32 MaxValue = TNumericLimits<int32>::Lowest();
910     Объявляет — int32 LastValue = OutFrameData.FrameDiskSizes[0].Value;
911     Перебор — for (const TTuple<int64, int32>& Tuple : OutFrameData.FrameDiskSizes)
913       Если (LastValue != Tuple.Value)
915         Записывает в bIsConsistentSize значение false
918       Записывает в LastValue значение Tuple.Value
920       Если (Tuple.Value > MaxValue)
922         Записывает в MaxValue значение Tuple.Value
926     Записывает в OutFrameData.bHasConsistentFrameSize значение bIsConsistentSize
928     Записывает в MaxFrameDiskSize значение MaxValue
932 Объявляет — const bool bUsesOldTimestamps = RecordingVersionBeingLoaded < UE::LiveLinkHub::Private::RecordingVersions::BulkTimestamps;
934 Если (bUsesOldTimestamps)
936   Вызывает OutFrameData.Timestamps.Reserve(OutFrameData.MaxFrames)
938   Цикл — for (int32 Idx = 0; Idx < OutFrameData.MaxFrames; ++Idx)
940     Объявляет — double Timestamp = 0.0;
941     Если (!LoadTimestampFromDisk(Idx, OutFrameData, Timestamp))
943       Возвращает false
946     Вызывает OutFrameData.Timestamps.Add(Timestamp)
949 Иначе
951   Операция — Reader->GetMemoryReader() << OutFrameData.Timestamps
954 Если (RecordingVersionBeingLoaded >= UE::LiveLinkHub::Private::RecordingVersions::CompressionSupport)
956   Объявляет — FString CompressionMethodName;
957   Операция — Reader->GetMemoryReader() << CompressionMethodName
959   Записывает в OutFrameData.CompressionMethodName значение *CompressionMethodName
963 Записывает в OutFrameData.LastTimestamp значение OutFrameData.Timestamps.Num () > 0 ? OutFrameData.Timestamps.Last() : 0.0
966 Записывает в OutFrameData.LocalFrameRate значение CalculateFrameRate(OutFrameData.MaxFrames, OutFrameData.LastTimestamp)
968 Если (OutFrameData.LastTimestamp > RecordingLastTimestamp)
970   Записывает в RecordingLastTimestamp значение OutFrameData.LastTimestamp
971   Записывает в RecordingLastTimestampFramerate значение OutFrameData.LocalFrameRate
973   Ветка препроцессора — #if LIVELINKHUB_FRAME_DEBUG
980     Объявляет — const FFrameTime FrameTime = RecordingLastTimestampFramerate.AsFrameTime(RecordingLastTimestamp);
981     Объявляет — const FQualifiedFrameTime QFrameTime(FrameTime, RecordingLastTimestampFramerate);
983     Объявляет — const int32 CalculatedMaxFrames = QFrameTime.Time.RoundToFrame().Value;
984     Объявляет — const double CalculatedTimestamp = QFrameTime.AsSeconds();
985     Вызывает ensureAlways(CalculatedMaxFrames == OutFrameData.MaxFrames)
986     Вызывает ensureAlways(FMath::IsNearlyEqual(CalculatedTimestamp, OutFrameData.LastTimestamp, 0.0001))
991 Возвращает true
```

<a id="sym-76876"></a>

## ULiveLinkUAssetRecording::LoadFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 994 · function

```
void ULiveLinkUAssetRecording::LoadFrameData(UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData,FLiveLinkRecordingBaseDataContainer & InDataContainer,int32 RequestedStartFrame,int32 RequestedInitialFrame,int32 RequestedFramesToLoad,bool bForceSequential)
```

AST с фрагментами · строки 994–1425

```
997 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadFrameData"), STAT_ULiveLinkUAssetRecording_LoadFrameData, STATGROUP_LiveLinkHub)
999 Объявляет — using namespace UE::LiveLinkHub;
1001 Объявляет — FrameData::Private::FFrameBufferIterationData& IterationData = InFrameData.BufferIterationData;
1003 Объявляет — const FFrameRate RecordingFrameRate = GetGlobalFrameRate();
1004 Объявляет — const FQualifiedFrameTime StartFrameTime(FFrameTime(RequestedStartFrame), RecordingFrameRate);
1005 Объявляет — const FQualifiedFrameTime StartInitialFrameTime(FFrameTime(RequestedInitialFrame), RecordingFrameRate);
1007 Объявляет — double RequestedStartTimestamp = StartFrameTime.AsSeconds();
1008 Объявляет — double RequestedInitialTimestamp = StartInitialFrameTime.AsSeconds();
1009 Если (FMath::IsNaN(RequestedStartTimestamp))
1011   Записывает в RequestedStartTimestamp значение 0.0
1013 Если (FMath::IsNaN(RequestedInitialTimestamp))
1015   Записывает в RequestedInitialTimestamp значение 0.0
1019 Если (InFrameData.LocalFrameRate.IsValid())
1021   Записывает в RequestedStartFrame значение StartFrameTime.ConvertTo(InFrameData.LocalFrameRate).RoundToFrame().Value
1022   Записывает в RequestedInitialFrame значение StartInitialFrameTime.ConvertTo(InFrameData.LocalFrameRate).RoundToFrame().Value
1029 Объявляет — int32 InitialFrameLocalOffset = 0;
1030 Объявляет — int32 StartFrameLocalOffset = 0;
1032 Объявляет — const int32 GlobalRequestedStartFrame = RequestedStartFrame;
1033 Объявляет — const int32 GlobalRequestedInitialFrame = RequestedInitialFrame;
1035 Записывает в RequestedStartFrame значение InFrameData.FindFrameFromTimestamp(RequestedStartTimestamp, RequestedStartFrame)
1036 Записывает в RequestedInitialFrame значение InFrameData.FindFrameFromTimestamp(RequestedInitialTimestamp, RequestedInitialFrame)
1041 Записывает в StartFrameLocalOffset значение GlobalRequestedStartFrame - RequestedStartFrame
1042 Записывает в InitialFrameLocalOffset значение GlobalRequestedInitialFrame - RequestedInitialFrame
1045 Объявляет — int32 MaxFrames = InFrameData.MaxFrames;
1046 Если (MaxFrames > 0)
1048   Если (RequestedFramesToLoad > 0)
1053     Записывает в MaxFrames значение FMath::Min(MaxFrames, RequestedStartFrame + RequestedFramesToLoad + StartFrameLocalOffset + 1)
1056     Записывает в MaxFrames значение FMath::Max(MaxFrames, RequestedInitialFrame + 1)
1059   Объявляет — const int32 LastFrame = MaxFrames - 1;
1060   Вызывает check(LastFrame >= 0)
1062   Вызывает IterationData.ForwardData.Reset()
1063   Вызывает IterationData.ReverseData.Reset()
1065   Объявляет — const bool bIsNewIteration = IterationData.Status == FrameData::Private::FFrameBufferIterationData::New;
1070   Объявляет — int32 LastLoadedRightFrame, LastLoadedLeftFrame;
1072   Если (bIsNewIteration)
1074     Записывает в LastLoadedRightFrame значение RequestedInitialFrame
1075     Записывает в LastLoadedLeftFrame значение RequestedInitialFrame
1076     Записывает в IterationData.Status значение FrameData::Private::FFrameBufferIterationData::Active
1078   Иначе
1081     Записывает в LastLoadedLeftFrame значение IterationData.LastLoadedLeftFrame
1082     Записывает в LastLoadedRightFrame значение IterationData.LastLoadedRightFrame + 1
1085   Объявляет — int32 RightFrameIdx = LastLoadedRightFrame;
1086   Объявляет — int32 LeftFrameIdx = LastLoadedLeftFrame - 1;
1088   Объявляет — bool bLoadRight = IterationData.bLoadRight;
1094   Если (bIsNewIteration)
1096     Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadFrameData::NewIteration"), STAT_ULiveLinkUAssetRecording_LoadFrameData_NewIteration, STATGROUP_LiveLinkHub)
1098     Объявляет — FScopeLock DataContainerLock(&DataContainerMutex);
1100     Объявляет — TRange<int32> RangeToLoad = RangeHelpers::Private::MakeInclusiveRange(RequestedStartFrame, LastFrame);
1101     Объявляет — TRange<int32> LoadedRange = InDataContainer.GetBufferedFrames();
1103     Объявляет — RangeHelpers::Private::TRangeArray<int32> FramesToUnload;
1105     Если (LoadedRange.GetLowerBoundValue() < RangeToLoad.GetLowerBoundValue())
1107       Объявляет — TRange<int32> BeforeRange = RangeHelpers::Private::MakeInclusiveRange(LoadedRange.GetLowerBoundValue(), FMath::Min(RangeToLoad.GetLowerBoundValue(),LoadedRange.GetUpperBoundValue()));
1108       Вызывает FramesToUnload.Add(BeforeRange)
1111     Если (LoadedRange.GetUpperBoundValue() > RangeToLoad.GetUpperBoundValue())
1113       Объявляет — TRange<int32> AfterRange = RangeHelpers::Private::MakeInclusiveRange(FMath::Max(RangeToLoad.GetUpperBoundValue(), LoadedRange.GetLowerBoundValue()), LoadedRange.GetUpperBoundValue());
1114       Вызывает FramesToUnload.Add(AfterRange)
1118     Перебор — for (const TRange<int32>& Range : FramesToUnload)
1120       Вызывает MoveRangeToCache(Range, InDataContainer, InFrameData)
1123     Записывает в LoadedRange значение InDataContainer.GetBufferedFrames()
1124     Если (!LoadedRange.Contains(RequestedInitialFrame))
1127       Объявляет — TRange<int32> Intersection = TRange<int32>::Intersection(RangeToLoad, LoadedRange);
1128       Вызывает MoveRangeToCache(Intersection, InDataContainer, InFrameData)
1130       Записывает в LoadedRange значение InDataContainer.GetBufferedFrames()
1134     Если (!LoadedRange.IsEmpty())
1136       Записывает в LastLoadedLeftFrame значение LoadedRange.GetLowerBoundValue()
1137       Записывает в LastLoadedRightFrame значение LoadedRange.GetUpperBoundValue()
1138       Записывает в LeftFrameIdx значение LastLoadedLeftFrame
1139       Записывает в RightFrameIdx значение LastLoadedRightFrame
1145   Записывает в RightFrameIdx значение FMath::Min(RightFrameIdx, LastFrame)
1146   Записывает в LastLoadedRightFrame значение FMath::Min(LastLoadedRightFrame, LastFrame)
1148   Записывает в LeftFrameIdx значение FMath::Min(LeftFrameIdx, LastFrame)
1149   Записывает в LastLoadedLeftFrame значение FMath::Min(LastLoadedLeftFrame, LastFrame)
1152   Если (LeftFrameIdx == RightFrameIdx)
1155     Операция — RightFrameIdx++
1158   Объявляет — auto AlternateLoadDirection = [&bLoadRight](const bool bRightOnly) { bLoadRight = bRightOnly ? true : !bLoadRight; };
1163   Объявляет — const int32 BufferBatchSize = bForceSequential ? MaxFrames : GetDefault<ULiveLinkHubSettings>()->PlaybackBufferBatchSize;
1165   Операция — struct FBulkDataBatch { /** Reader containing unprocessed bulk data segment in memory. */ TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> Reader; /** Minimum frame of the batch. */ int32 MinFrame = 0; /** Maximum frame of the batch. */ int32 MaxFrame = 0; /** Total frame count of the batch. Mainly to help if a batch is empty or not. */ int32 Count = 0; /** If a frame number is included in this batch. */ bool ContainsFrame(const int32 InFrame) const { return InFrame >= MinFrame && InFrame <= MaxFrame && Count != 0; } }
1186   Объявляет — FBulkDataBatch RawFramesLeftBatch, RawFramesRightBatch;
1188   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadFrameData::CreateBatches"), STAT_ULiveLinkUAssetRecording_LoadFrameData_CreateBatches, STATGROUP_LiveLinkHub)
1191   Объявляет — int32 HalfBatchSize = BufferBatchSize / 2;
1192   Объявляет — int32 LeftBatchSize = HalfBatchSize;
1193   Объявляет — int32 RightBatchSize = BufferBatchSize - HalfBatchSize;
1195   Объявляет — const int32 AvailableLeftFrames = FMath::Max(LeftFrameIdx - RequestedStartFrame, 0);
1196   Объявляет — const int32 AvailableRightFrames = FMath::Max(MaxFrames - RightFrameIdx, 0);
1198   Если (AvailableLeftFrames < LeftBatchSize)
1200     Обновляет RightBatchSize операцией += с (LeftBatchSize - AvailableLeftFrames)
1201     Записывает в LeftBatchSize значение AvailableLeftFrames
1204   Если (AvailableRightFrames < RightBatchSize)
1206     Обновляет LeftBatchSize операцией += с (RightBatchSize - AvailableRightFrames)
1207     Записывает в RightBatchSize значение AvailableRightFrames
1211   Записывает в LeftBatchSize значение FMath::Clamp(LeftBatchSize, 0, InFrameData.bHasConsistentFrameSize ? AvailableLeftFrames : 1)
1212   Записывает в RightBatchSize значение FMath::Clamp(RightBatchSize, 0, InFrameData.bHasConsistentFrameSize ? AvailableRightFrames : 1)
1215   Если (LeftBatchSize > 0)
1217     Записывает в RawFramesLeftBatch.MinFrame значение LeftFrameIdx - LeftBatchSize + 1
1218     Записывает в RawFramesLeftBatch.MaxFrame значение LeftFrameIdx
1220     Если (RawFramesLeftBatch.MinFrame < 0)
1222       Записывает в RawFramesLeftBatch.MinFrame значение 0
1227     Цикл — for (int32 Idx = RawFramesLeftBatch.MinFrame; Idx < RawFramesLeftBatch.MaxFrame; ++Idx)
1229       Если (InDataContainer.IsFrameLoaded(Idx) || InFrameData.BufferedCache.ContainsFrame(Idx))
1231         Объявляет — const int32 Remaining = (RawFramesLeftBatch.MaxFrame - Idx);
1232         Обновляет LeftBatchSize операцией -= с Remaining
1233         Записывает в RawFramesLeftBatch.MaxFrame значение Idx - 1
1234         Выходит из ближайшего цикла или switch — break;
1237     Если (LeftBatchSize > 0)
1239       Записывает в RawFramesLeftBatch.Reader значение LoadRawFramesFromDisk(RawFramesLeftBatch.MinFrame, LeftBatchSize, InFrameData)
1242   Записывает в RawFramesLeftBatch.Count значение FMath::Max(LeftBatchSize, 0)
1244   Если (RightBatchSize > 0)
1246     Записывает в RawFramesRightBatch.MinFrame значение RightFrameIdx
1247     Записывает в RawFramesRightBatch.MaxFrame значение RightFrameIdx + RightBatchSize - 1
1249     Если (RawFramesRightBatch.MinFrame < 0)
1251       Записывает в RawFramesRightBatch.MinFrame значение 0
1256     Цикл — for (int32 Idx = RawFramesRightBatch.MaxFrame; Idx >= RawFramesRightBatch.MinFrame; --Idx)
1258       Если (InDataContainer.IsFrameLoaded(Idx) || InFrameData.BufferedCache.ContainsFrame(Idx))
1260         Объявляет — const int32 Remaining = (Idx - RawFramesRightBatch.MinFrame) + 1;
1261         Обновляет RightBatchSize операцией -= с Remaining
1262         Записывает в RawFramesRightBatch.MinFrame значение Idx + 1
1264         Выходит из ближайшего цикла или switch — break;
1267     Если (RightBatchSize > 0)
1269       Записывает в RawFramesRightBatch.Reader значение LoadRawFramesFromDisk(RawFramesRightBatch.MinFrame, RightBatchSize, InFrameData)
1272   Записывает в RawFramesRightBatch.Count значение FMath::Max(RightBatchSize, 0)
1275   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkUAssetRecording::LoadFrames)
1278   Объявляет — int32 FramesLoaded = 0;
1279   Цикл с условием — while (RightFrameIdx < MaxFrames || (!bForceSequential && LeftFrameIdx >= RequestedStartFrame))
1281     Если (bCancelStream)
1283       Выходит из ближайшего цикла или switch — break;
1286     Объявляет — int32 FrameToLoad;
1288     Если (bLoadRight)
1290       Если (RightFrameIdx >= MaxFrames)
1292         Записывает в bLoadRight значение false
1293         Переходит к следующей итерации — continue;
1295       Записывает в FrameToLoad значение RightFrameIdx++
1296       Записывает в LastLoadedRightFrame значение FrameToLoad
1298     Иначе
1300       Если (LeftFrameIdx < RequestedStartFrame)
1302         Записывает в bLoadRight значение true
1303         Переходит к следующей итерации — continue;
1305       Записывает в FrameToLoad значение LeftFrameIdx--
1306       Записывает в LastLoadedLeftFrame значение FrameToLoad
1309     Объявляет — auto InsertFrame = [&](const TSharedPtr<FInstancedStruct>& InFrame, double InTimestamp) { #if LIVELINKHUB_FRAME_DEBUG ensureAlways(!InFrameData.BufferIterationData.ForwardData.Timestamps.Contains(InTimestamp)); ensureAlways(!InFrameData.BufferIterationData.ReverseData.Timestamps.Contains(InTimestamp)); ensureAlways(!InDataContainer.Timestamps.Contains(InTimestamp)); // Additional validation to ensure timestamps / frames are loaded in the correct order. for (int32 Idx = 1; Idx < InFrameData.BufferIterationData.ForwardData.Timestamps.Num(); ++Idx) { double LastTimestamp = InFrameData.BufferIterationData.ForwardData.Timestamps[Idx - 1]; double CurrentTimestamp = InFrameData.BufferIterationData.ForwardData.Timestamps[Idx]; ensureAlways(LastTimestamp < CurrentTimestamp); } for (int32 Idx = 1; Idx < InFrameData.BufferIterationData.ReverseData.Timestamps.Num(); ++Idx) { double LastTimestamp = InFrameData.BufferIterationData.ReverseData.Timestamps[Idx - 1]; double CurrentTimestamp = InFrameData.BufferIterationData.ReverseData.Timestamps[Idx]; ensureAlways(LastTimestamp < CurrentTimestamp); } #endif if (bLoadRight) { InFrameData.BufferIterationData.ForwardData.Timestamps.Add(InTimestamp); InFrameData.BufferIterationData.ForwardData.RecordedData.Add(InFrame); } else { InFrameData.BufferIterationData.ReverseData.Timestamps.Insert(InTimestamp, 0); InFrameData.BufferIterationData.ReverseData.RecordedData.Insert(InFrame, 0); } };
1343     Объявляет — bool bIsFrameFullyLoaded = false;
1345     Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadFrameData::FindCachedFrame"), STAT_ULiveLinkUAssetRecording_LoadFrameData_FindCachedFrame, STATGROUP_LiveLinkHub)
1347     Объявляет — double ExistingTimestamp = 0.f;
1348     Если (InDataContainer.IsFrameLoaded(FrameToLoad))
1351       Записывает в bIsFrameFullyLoaded значение true
1353     Иначе
1353       Если (TSharedPtr<FInstancedStruct> ExistingFrame = InFrameData.BufferedCache.TryGetCachedFrame(FrameToLoad, ExistingTimestamp))
1356         Вызывает InsertFrame(ExistingFrame, ExistingTimestamp)
1357         Записывает в bIsFrameFullyLoaded значение true
1361     Если (!bIsFrameFullyLoaded)
1365       Объявляет — double Timestamp = 0.0;
1366       Объявляет — TSharedPtr<FInstancedStruct> DataInstancedStruct;
1367       Объявляет — TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> MemoryToUse;
1370       Объявляет — int64 FramePosition = 0;
1371       Если (RawFramesRightBatch.ContainsFrame(FrameToLoad))
1373         Записывает в MemoryToUse значение RawFramesRightBatch.Reader
1374         Вызывает check(!RawFramesLeftBatch.ContainsFrame(FrameToLoad))
1375         Записывает в FramePosition значение InFrameData.GetRelativeFrameFilePosition(FrameToLoad - RawFramesRightBatch.MinFrame)
1377       Иначе
1377         Если (RawFramesLeftBatch.ContainsFrame(FrameToLoad))
1379           Записывает в MemoryToUse значение RawFramesLeftBatch.Reader
1380           Записывает в FramePosition значение InFrameData.GetRelativeFrameFilePosition(FrameToLoad - RawFramesLeftBatch.MinFrame)
1383       Если (MemoryToUse.IsValid())
1386         Вызывает MemoryToUse->GetMemoryReader().Seek(FramePosition)
1390       Если (!ensure(LoadFrameFromDisk(FrameToLoad, InFrameData, DataInstancedStruct, Timestamp, MemoryToUse)))
1392         Переходит к следующей итерации — continue;
1395       Вызывает InsertFrame(DataInstancedStruct, Timestamp)
1397     Вызывает ensure(InDataContainer.Timestamps.Num() == InDataContainer.RecordedData.Num())
1399     Операция — FramesLoaded++
1400     Вызывает AlternateLoadDirection(bForceSequential)
1403     Если (FramesLoaded > 0 && FramesLoaded % BufferBatchSize == 0)
1405       Выходит из ближайшего цикла или switch — break;
1409   Записывает в IterationData.bLoadRight значение bLoadRight
1410   Записывает в IterationData.LastLoadedLeftFrame значение LastLoadedLeftFrame
1411   Записывает в IterationData.LastLoadedRightFrame значение LastLoadedRightFrame
1413   Записывает в InDataContainer.LocalFrameOffset значение InitialFrameLocalOffset
1416   Если (RightFrameIdx >= MaxFrames && LeftFrameIdx <= RequestedStartFrame)
1418     Записывает в IterationData.Status значение FrameData::Private::FFrameBufferIterationData::Complete
1420   Иначе
1420     Если (bCancelStream || StreamingFrameChangedRequested())
1422       Записывает в IterationData.Status значение FrameData::Private::FFrameBufferIterationData::Canceled
```

<a id="sym-76877"></a>

## ULiveLinkUAssetRecording::LoadFrameData::__anonf55f2c9c0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1159 · function

```
ULiveLinkUAssetRecording::LoadFrameData::__anonf55f2c9c0302(const bool bRightOnly)
```

Лямбда AST · строки 1159–1161

```
1158 Захват лямбды — [&bLoadRight]
1160 Записывает в bLoadRight значение bRightOnly ? true : !bLoadRight
```

<a id="sym-76878"></a>

## ULiveLinkUAssetRecording::LoadFrameData::FBulkDataBatch::ContainsFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1176 · function

```
bool ULiveLinkUAssetRecording::LoadFrameData::FBulkDataBatch::ContainsFrame(const int32 InFrame) const
```

AST · строки 1176–1179

```
1178 Возвращает InFrame >= MinFrame && InFrame <= MaxFrame && Count != 0
```

<a id="sym-76879"></a>

## ULiveLinkUAssetRecording::LoadFrameData::__anonf55f2c9c0402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1310 · function

```
ULiveLinkUAssetRecording::LoadFrameData::__anonf55f2c9c0402(const TSharedPtr<FInstancedStruct>& InFrame, double InTimestamp)
```

Лямбда AST · строки 1310–1341

```
1309 Захват лямбды — [&]
1311 Ветка препроцессора — #if LIVELINKHUB_FRAME_DEBUG
1312   Вызывает ensureAlways(!InFrameData.BufferIterationData.ForwardData.Timestamps.Contains(InTimestamp))
1313   Вызывает ensureAlways(!InFrameData.BufferIterationData.ReverseData.Timestamps.Contains(InTimestamp))
1315   Вызывает ensureAlways(!InDataContainer.Timestamps.Contains(InTimestamp))
1318   Цикл — for (int32 Idx = 1; Idx < InFrameData.BufferIterationData.ForwardData.Timestamps.Num(); ++Idx)
1320     Объявляет — double LastTimestamp = InFrameData.BufferIterationData.ForwardData.Timestamps[Idx - 1];
1321     Объявляет — double CurrentTimestamp = InFrameData.BufferIterationData.ForwardData.Timestamps[Idx];
1322     Вызывает ensureAlways(LastTimestamp < CurrentTimestamp)
1324   Цикл — for (int32 Idx = 1; Idx < InFrameData.BufferIterationData.ReverseData.Timestamps.Num(); ++Idx)
1326     Объявляет — double LastTimestamp = InFrameData.BufferIterationData.ReverseData.Timestamps[Idx - 1];
1327     Объявляет — double CurrentTimestamp = InFrameData.BufferIterationData.ReverseData.Timestamps[Idx];
1328     Вызывает ensureAlways(LastTimestamp < CurrentTimestamp)
1331 Если (bLoadRight)
1333   Вызывает InFrameData.BufferIterationData.ForwardData.Timestamps.Add(InTimestamp)
1334   Вызывает InFrameData.BufferIterationData.ForwardData.RecordedData.Add(InFrame)
1336 Иначе
1338   Вызывает InFrameData.BufferIterationData.ReverseData.Timestamps.Insert(InTimestamp, 0)
1339   Вызывает InFrameData.BufferIterationData.ReverseData.RecordedData.Insert(InFrame, 0)
```

<a id="sym-76880"></a>

## ULiveLinkUAssetRecording::LoadFrameFromDisk

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1427 · function

```
bool ULiveLinkUAssetRecording::LoadFrameFromDisk(const int32 InFrame,const UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData,TSharedPtr<FInstancedStruct> & OutFrame,double & OutTimestamp,const TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> & InMemory)
```

AST · строки 1427–1526

```
1432 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkUAssetRecording::LoadFrameFromDisk)
1433 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadFrameFromDisk"), STAT_ULiveLinkUAssetRecording_LoadFrameFromDisk, STATGROUP_LiveLinkHub)
1434 Записывает в OutTimestamp значение 0.0
1436 Объявляет — TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> Reader;
1439 Если (InMemory.IsValid())
1441   Записывает в Reader значение InMemory
1443 Иначе
1445   Объявляет — const int64 FramePosition = InFrameData.GetFrameFilePosition(InFrame);
1446   Вызывает AnimationData.SetBulkDataOffset(FramePosition)
1447   Записывает в Reader значение AnimationData.CreateBulkDataMemoryReader(InFrameData.GetFrameDiskSize(InFrame))
1450 Объявляет — int32 ParsedFrameIdx = 0;
1451 Операция — Reader->GetMemoryReader() << ParsedFrameIdx
1454 Если (!ensure(ParsedFrameIdx == InFrame))
1456   Вызывает UE_LOGF(LogLiveLinkHub, Error, "Frame index mismatch: expected %d, got %d", InFrame, ParsedFrameIdx)
1457   Возвращает false
1460 Объявляет — double Timestamp = 0.0;
1461 Если (RecordingVersionBeingLoaded < UE::LiveLinkHub::Private::RecordingVersions::BulkTimestamps)
1463   Операция — Reader->GetMemoryReader() << Timestamp
1465 Иначе
1467   Вызывает check(InFrameData.Timestamps.IsValidIndex(InFrame))
1468   Записывает в Timestamp значение InFrameData.Timestamps[InFrame]
1472 Объявляет — UScriptStruct* LoadedStruct = InFrameData.LoadedStruct.Get();
1473 Если (LoadedStruct == nullptr)
1475   Вызывает UE_LOGF(LogLiveLinkHub, Error, "Script struct type not found.")
1476   Возвращает false
1480 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadFrameFromDisk::SerializeFrame"), STAT_ULiveLinkUAssetRecording_LoadFrameFromDisk_SerializeFrame, STATGROUP_LiveLinkHub)
1484 Если (RecordingVersionBeingLoaded < UE::LiveLinkHub::Private::RecordingVersions::CompressionSupport)
1486   Объявляет — FObjectAndNameAsStringProxyArchive StructAr(Reader->GetMemoryReader(), true);
1487   Записывает в OutFrame значение MakeShared<FInstancedStruct>(LoadedStruct)
1488   Вызывает OutFrame->Serialize(StructAr)
1490 Иначе
1492   Объявляет — int32 FrameSize = InFrameData.FrameDiskSizes[InFrame].Get<1>();
1493   Объявляет — int32 UncompressedSize = 0;
1495   Операция — Reader->GetMemoryReader() << UncompressedSize
1497   Объявляет — const int32 HeaderSize = sizeof(FrameSize) + sizeof(UncompressedSize);
1500   Обновляет FrameSize операцией -= с HeaderSize
1501   Вызывает check(FrameSize > 0)
1503   Объявляет — TArray<uint8> CompressedData;
1504   Вызывает CompressedData.AddZeroed(FrameSize)
1507   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkUAssetRecording::ReadCompressedData)
1508   Вызывает Reader->GetMemoryReader().Serialize(CompressedData.GetData(), FrameSize)
1511   Объявляет — TArray<uint8> UncompressedData = UE::LiveLinkHub::Compression::Decompress(InFrameData.CompressionMethodName, CompressedData, UncompressedSize);
1513   Объявляет — FMemoryReader UncompressedReader{ UncompressedData };
1515   Объявляет — FObjectAndNameAsStringProxyArchive StructAr(UncompressedReader, true);
1516   Записывает в OutFrame значение MakeShared<FInstancedStruct>(LoadedStruct)
1518   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkUAssetRecording::DeserializeFrame)
1519   Вызывает OutFrame->Serialize(StructAr)
1523 Записывает в OutTimestamp значение Timestamp
1525 Возвращает true
```

<a id="sym-76881"></a>

## ULiveLinkUAssetRecording::LoadTimestampFromDisk

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1528 · function

```
bool ULiveLinkUAssetRecording::LoadTimestampFromDisk(const int32 InFrame,const UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData,double & OutTimestamp)
```

AST · строки 1528–1550

```
1530 Вызывает check(RecordingVersionBeingLoaded < UE::LiveLinkHub::Private::RecordingVersions::BulkTimestamps)
1532 Объявляет — const int64 FramePosition = InFrameData.GetFrameFilePosition(InFrame);
1533 Вызывает AnimationData.SetBulkDataOffset(FramePosition)
1535 Объявляет — const TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> Reader = AnimationData.CreateBulkDataMemoryReader(InFrameData.GetFrameDiskSize(InFrame));
1537 Объявляет — int32 ParsedFrameIdx = 0;
1538 Операция — Reader->GetMemoryReader() << ParsedFrameIdx
1541 Если (ParsedFrameIdx != InFrame)
1543   Вызывает UE_LOGF(LogLiveLinkHub, Error, "Frame index mismatch: expected %d, got %d", InFrame, ParsedFrameIdx)
1544   Возвращает false
1547 Операция — Reader->GetMemoryReader() << OutTimestamp
1549 Возвращает true
```

<a id="sym-76882"></a>

## ULiveLinkUAssetRecording::LoadRawFramesFromDisk

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1552 · function

```
TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> ULiveLinkUAssetRecording::LoadRawFramesFromDisk(const int32 InFrame,const int32 InNumFrames,const UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData)
```

AST · строки 1552–1571

```
1555 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::LoadRawFramesFromDisk"), STAT_ULiveLinkUAssetRecording_LoadRawFramesFromDisk, STATGROUP_LiveLinkHub)
1558 Вызывает check(InFrameData.bHasConsistentFrameSize || InNumFrames <= 1)
1561 Объявляет — const int64 FramePosition = InFrameData.GetFrameFilePosition(InFrame);
1562 Вызывает AnimationData.SetBulkDataOffset(FramePosition)
1565 Объявляет — const int32 MaxFrames = FMath::Min(InNumFrames, InFrameData.MaxFrames - InFrame);
1566 Вызывает check(MaxFrames >= 1)
1569 Объявляет — const int64 MaxByteSize = static_cast<int64>(MaxFrames) * static_cast<int64>(InFrameData.GetFrameDiskSize(InFrame));
1570 Возвращает AnimationData.CreateBulkDataMemoryReader(MaxByteSize)
```

<a id="sym-76883"></a>

## ULiveLinkUAssetRecording::EjectAndUnload

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1573 · function

```
void ULiveLinkUAssetRecording::EjectAndUnload()
```

AST · строки 1573–1580

```
1575 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
1576 Если (const TSharedPtr<FLiveLinkHubPlaybackController> Controller = LiveLinkHubModule.GetPlaybackController())
1578   Вызывает Controller->EjectAndUnload(nullptr, this)
```

<a id="sym-76884"></a>

## ULiveLinkUAssetRecording::MoveFrameDataToContainer

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1582 · function

```
void ULiveLinkUAssetRecording::MoveFrameDataToContainer(FLiveLinkRecordingBaseDataContainer & InDataContainer,UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData) const
```

AST · строки 1582–1614

```
1585 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::MoveFrameDataToContainer"), STAT_ULiveLinkUAssetRecording_MoveFrameDataToContainer, STATGROUP_LiveLinkHub)
1589 Ветка препроцессора — #if LIVELINKHUB_FRAME_DEBUG
1591   Цикл — for (int32 Idx = 0; Idx < InFrameData.BufferIterationData.ForwardData.Timestamps.Num(); ++Idx)
1593     Вызывает ensureAlways(!InDataContainer.Timestamps.Contains(InFrameData.BufferIterationData.ForwardData.Timestamps[Idx]))
1597 Записывает в InDataContainer.RecordedDataStartFrame значение InFrameData.BufferIterationData.LastLoadedLeftFrame
1599 Вызывает InDataContainer.Timestamps.Insert(MoveTemp(InFrameData.BufferIterationData.ReverseData.Timestamps), 0)
1600 Вызывает InDataContainer.RecordedData.Insert(MoveTemp(InFrameData.BufferIterationData.ReverseData.RecordedData), 0)
1602 Вызывает InDataContainer.Timestamps.Append(MoveTemp(InFrameData.BufferIterationData.ForwardData.Timestamps))
1603 Вызывает InDataContainer.RecordedData.Append(MoveTemp(InFrameData.BufferIterationData.ForwardData.RecordedData))
1605 Ветка препроцессора — #if LIVELINKHUB_FRAME_DEBUG
1607   Цикл — for (int32 Idx = 1; Idx < InDataContainer.Timestamps.Num(); ++Idx)
1609     Объявляет — double LastTimestamp = InDataContainer.Timestamps[Idx - 1];
1610     Объявляет — double CurrentTimestamp = InDataContainer.Timestamps[Idx];
1611     Вызывает ensureAlways(LastTimestamp < CurrentTimestamp)
```

<a id="sym-76885"></a>

## ULiveLinkUAssetRecording::MoveRangeToCache

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1616 · function

```
void ULiveLinkUAssetRecording::MoveRangeToCache(const TRange<int32> & InRange,FLiveLinkRecordingBaseDataContainer & InDataContainer,UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData) const
```

AST · строки 1616–1664

```
1619 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::MoveRangeToCache"), STAT_ULiveLinkUAssetRecording_MoveRangeToCache, STATGROUP_LiveLinkHub)
1620 Если (!InRange.IsEmpty())
1622   Объявляет — const int32 StartIndex = InRange.GetLowerBoundValue() - InDataContainer.RecordedDataStartFrame;
1623   Объявляет — const int32 CountToRemove = UE::LiveLinkHub::RangeHelpers::Private::GetRangeLength(InRange);
1625   Если (StartIndex >= InDataContainer.Timestamps.Num() || (StartIndex + CountToRemove > InDataContainer.Timestamps.Num()) || StartIndex < 0 || InDataContainer.Timestamps.IsEmpty())
1630     Завершает вызов без значения
1635   Объявляет — FLiveLinkRecordingBaseDataContainer HistoryContainer;
1636   Вызывает HistoryContainer.Timestamps.Reserve(CountToRemove)
1637   Вызывает HistoryContainer.RecordedData.Reserve(CountToRemove)
1639   Вызывает HistoryContainer.Timestamps.Append(&InDataContainer.Timestamps[StartIndex], CountToRemove)
1640   Вызывает HistoryContainer.RecordedData.Append(&InDataContainer.RecordedData[StartIndex], CountToRemove)
1641   Записывает в HistoryContainer.RecordedDataStartFrame значение InDataContainer.RecordedDataStartFrame + StartIndex
1642   Записывает в HistoryContainer.LocalFrameOffset значение InDataContainer.LocalFrameOffset
1644   Вызывает InFrameData.BufferedCache.FrameData.Add(MoveTemp(HistoryContainer))
1646   Вызывает InFrameData.BufferedCache.TrimCache()
1649   Вызывает InDataContainer.Timestamps.RemoveAt(StartIndex, CountToRemove)
1650   Вызывает InDataContainer.RecordedData.RemoveAt(StartIndex, CountToRemove)
1652   Если (StartIndex == 0)
1654     Если (InDataContainer.Timestamps.Num() == 0)
1656       Записывает в InDataContainer.RecordedDataStartFrame значение 0
1658     Иначе
1660       Обновляет InDataContainer.RecordedDataStartFrame операцией += с CountToRemove
```

<a id="sym-76886"></a>

## ULiveLinkUAssetRecording::UpdateBufferedFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1666 · function

```
void ULiveLinkUAssetRecording::UpdateBufferedFrames()
```

AST · строки 1666–1708

```
1668 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::UpdateBufferedFrames"), STAT_ULiveLinkUAssetRecording_UpdateBufferedFrames, STATGROUP_LiveLinkHub)
1670 Объявляет — using namespace UE::LiveLinkHub;
1672 Объявляет — const FFrameRate GlobalFrameRate = GetGlobalFrameRate();
1674 Объявляет — FScopeLock Lock(&BufferedFrameMutex);
1678 Вызывает BufferedFrameRanges.Reset()
1679 Вызывает InactiveBufferedFrameRanges.Reset()
1681 Объявляет — const FQualifiedFrameTime LastFrameTime = GetLastFrameTime();
1682 Объявляет — const int32 LastFrameValue = LastFrameTime.Time.RoundToFrame().Value;
1684 Перебор — for (TTuple<FLiveLinkSubjectKey, FrameData::Private::FFrameMetaData>& FrameDataKeyVal : FrameFileData)
1686   Объявляет — FrameData::Private::FFrameMetaData& FrameData = FrameDataKeyVal.Value;
1687   Объявляет — RangeHelpers::Private::TRangeArray<int32> CacheBufferRanges = FrameData.BufferedCache.GetCacheBufferRanges(/*bIncludeOffset*/ true);
1688   Перебор — for (TRange<int32>& Range : CacheBufferRanges)
1690     Записывает в Range значение RangeHelpers::Private::ConvertRangeFrameRate(Range,FrameData.LocalFrameRate, GlobalFrameRate)
1691     Если (Range.GetUpperBoundValue() > LastFrameValue)
1693       Вызывает Range.SetUpperBoundValue(LastFrameValue)
1697   Объявляет — TRange<int32> ActiveBufferFrames = RecordingData.FrameData.FindChecked(*FrameData.FrameDataSubjectKey.Get()).GetBufferedFrames(/*bIncludeOffset*/ true);
1698   Записывает в ActiveBufferFrames значение RangeHelpers::Private::ConvertRangeFrameRate(ActiveBufferFrames, FrameData.LocalFrameRate, GlobalFrameRate)
1700   Если (ActiveBufferFrames.GetUpperBoundValue() > LastFrameValue)
1702     Вызывает ActiveBufferFrames.SetUpperBoundValue(LastFrameValue)
1705   Вызывает InactiveBufferedFrameRanges.Append(MoveTemp(CacheBufferRanges))
1706   Вызывает BufferedFrameRanges.Add(MoveTemp(ActiveBufferFrames))
```

<a id="sym-76887"></a>

## ULiveLinkUAssetRecording::WaitIfPaused_AsyncThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1710 · function

```
void ULiveLinkUAssetRecording::WaitIfPaused_AsyncThread()
```

AST · строки 1710–1721

```
1712 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ULiveLinkUAssetRecording::WaitIfPaused_AsyncThread"), STAT_ULiveLinkUAssetRecording_WaitIfPaused_AsyncThread, STATGROUP_LiveLinkHub)
1714 Вызывает check(!IsInGameThread())
1716 Если (bPauseStream)
1718   Вызывает OnStreamPausedEvent->Trigger()
1719   Вызывает OnStreamUnpausedEvent->Wait()
```

<a id="sym-76888"></a>

## ULiveLinkUAssetRecording::PauseStream

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1723 · function

```
void ULiveLinkUAssetRecording::PauseStream()
```

AST · строки 1723–1731

```
1725 Если (AsyncStreamTask.IsValid() && !AsyncStreamTask->IsDone())
1727   Вызывает OnStreamUnpausedEvent->Reset()
1728   Записывает в bPauseStream значение true
1729   Вызывает OnStreamPausedEvent->Wait()
```

<a id="sym-76889"></a>

## ULiveLinkUAssetRecording::UnpauseStream

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1733 · function

```
void ULiveLinkUAssetRecording::UnpauseStream()
```

AST · строки 1733–1738

```
1735 Записывает в bPauseStream значение false
1736 Вызывает OnStreamPausedEvent->Reset()
1737 Вызывает OnStreamUnpausedEvent->Trigger()
```

<a id="sym-76890"></a>

## ULiveLinkUAssetRecording::OnPreGarbageCollect

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1740 · function

```
void ULiveLinkUAssetRecording::OnPreGarbageCollect()
```

Передаёт управление PauseStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1740–1743

```
1742 Вызывает PauseStream()
```

<a id="sym-76891"></a>

## ULiveLinkUAssetRecording::OnPostGarbageCollect

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1745 · function

```
void ULiveLinkUAssetRecording::OnPostGarbageCollect()
```

Передаёт управление UnpauseStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1745–1748

```
1747 Вызывает UnpauseStream()
```

<a id="sym-76892"></a>

## ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::DoWork

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1750 · function

```
void ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::DoWork()
```

Границы Ctags · строки 1750–1792

```
1752 Объявляет — int32 LastStartFrame = -1;
1753 Объявляет — int32 LastTotalFrames = -1;
1754 Объявляет — int32 LastInitialFrame = -1;
1755 Цикл с условием — while (LiveLinkRecording && !LiveLinkRecording->bCancelStream)
1757   Если (LastStartFrame != LiveLinkRecording->EarliestFrameToStream || LastTotalFrames != LiveLinkRecording->TotalFramesToStream || LastInitialFrame != LiveLinkRecording->InitialFrameToStream)
1761     Записывает в LastStartFrame значение LiveLinkRecording->EarliestFrameToStream
1762     Записывает в LastTotalFrames значение LiveLinkRecording->TotalFramesToStream
1763     Записывает в LastInitialFrame значение LiveLinkRecording->InitialFrameToStream
1764     Вызывает LiveLinkRecording->LoadRecordingAsync(LiveLinkRecording->EarliestFrameToStream, LiveLinkRecording->InitialFrameToStream, LiveLinkRecording->TotalFramesToStream)
1767     Если (LiveLinkRecording->bIsPerformingFullLoad)
1770       Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([WeakRecording = MakeWeakObjectPtr(LiveLinkRecording)] () { if (WeakRecording.IsValid()) { WeakRecording->bIsFullyLoaded = true; WeakRecording->bIsPerformingFullLoad = false; WeakRecording->bIsUpgrading = false; WeakRecording->GetOnRecordingFullyLoaded().ExecuteIfBound(); } }), TStatId(), nullptr, ENamedThreads::GameThread)
1786   Иначе
1788     Вызывает LiveLinkRecording->WaitIfPaused_AsyncThread()
1789     Вызывает FPlatformProcess::Sleep(0.002f)
```

<a id="sym-76893"></a>

## ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::DoWork::__anonf55f2c9c0502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.cpp, строка 1772 · function

```
ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::DoWork::__anonf55f2c9c0502()
```

Лямбда AST · строки 1772–1780

```
1771 Захват лямбды — [WeakRecording = MakeWeakObjectPtr(LiveLinkRecording)]
1773 Если (WeakRecording.IsValid())
1775   Записывает в WeakRecording->bIsFullyLoaded значение true
1776   Записывает в WeakRecording->bIsPerformingFullLoad значение false
1777   Записывает в WeakRecording->bIsUpgrading значение false
1778   Вызывает WeakRecording->GetOnRecordingFullyLoaded().ExecuteIfBound()
```

<a id="sym-76894"></a>

## ULiveLinkUAssetRecording::Serialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 32 · prototype

```
void ULiveLinkUAssetRecording::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0077.md#sym-76855)

<a id="sym-76895"></a>

## ULiveLinkUAssetRecording::PostDuplicate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 34 · prototype

```
void ULiveLinkUAssetRecording::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0077.md#sym-76856)

<a id="sym-76896"></a>

## ULiveLinkUAssetRecording::PostRename

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 35 · prototype

```
void ULiveLinkUAssetRecording::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0077.md#sym-76857)

<a id="sym-76897"></a>

## ULiveLinkUAssetRecording::IsFullyLoaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 37 · function

```
bool ULiveLinkUAssetRecording::IsFullyLoaded() const
```

AST · строки 37–37

```
37 Возвращает bIsFullyLoaded
```

<a id="sym-76898"></a>

## ULiveLinkUAssetRecording::IsSavingRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 38 · function

```
bool ULiveLinkUAssetRecording::IsSavingRecordingData() const
```

AST · строки 38–38

```
38 Возвращает bIsSavingRecordingData
```

<a id="sym-76899"></a>

## ULiveLinkUAssetRecording::GetMaxFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 39 · function

```
int32 ULiveLinkUAssetRecording::GetMaxFrames() const
```

AST · строки 39–39

```
39 Возвращает RecordingMaxFrames
```

<a id="sym-76900"></a>

## ULiveLinkUAssetRecording::GetLastTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 40 · function

```
double ULiveLinkUAssetRecording::GetLastTimestamp() const
```

AST · строки 40–40

```
40 Возвращает RecordingLastTimestamp
```

<a id="sym-76901"></a>

## ULiveLinkUAssetRecording::GetLastFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 41 · prototype

```
FQualifiedFrameTime ULiveLinkUAssetRecording::GetLastFrameTime() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76858)

<a id="sym-76902"></a>

## ULiveLinkUAssetRecording::GetGlobalFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 42 · prototype

```
FFrameRate ULiveLinkUAssetRecording::GetGlobalFrameRate() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76859)

<a id="sym-76903"></a>

## ULiveLinkUAssetRecording::LoadEntireRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 43 · prototype

```
void ULiveLinkUAssetRecording::LoadEntireRecording()
```

[Разбор связанной реализации](symbols-0077.md#sym-76860)

<a id="sym-76904"></a>

## ULiveLinkUAssetRecording::IsLoadingEntireRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 44 · function

```
bool ULiveLinkUAssetRecording::IsLoadingEntireRecording() const
```

AST · строки 44–44

```
44 Возвращает bIsPerformingFullLoad
```

<a id="sym-76905"></a>

## ULiveLinkUAssetRecording::SaveRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 47 · prototype

```
void ULiveLinkUAssetRecording::SaveRecordingData()
```

[Разбор связанной реализации](symbols-0077.md#sym-76862)

Комментарий исходника

```
Save recording data to disk.
```

<a id="sym-76906"></a>

## ULiveLinkUAssetRecording::LoadRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 50 · prototype

```
void ULiveLinkUAssetRecording::LoadRecordingData(int32 InInitialFrame,int32 InNumFramesToLoad)
```

[Разбор связанной реализации](symbols-0077.md#sym-76863)

Комментарий исходника

```
Load recording data from disk.
```

<a id="sym-76907"></a>

## ULiveLinkUAssetRecording::LoadEntireRecordingForUpgrade

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 53 · prototype

```
void ULiveLinkUAssetRecording::LoadEntireRecordingForUpgrade()
```

[Разбор связанной реализации](symbols-0077.md#sym-76864)

Комментарий исходника

```
Load the entire recording and notify this is for an upgrade.
```

<a id="sym-76908"></a>

## ULiveLinkUAssetRecording::UnloadRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 56 · prototype

```
void ULiveLinkUAssetRecording::UnloadRecordingData()
```

[Разбор связанной реализации](symbols-0077.md#sym-76865)

Комментарий исходника

```
Free memory and close file reader.
```

<a id="sym-76909"></a>

## ULiveLinkUAssetRecording::WaitForBufferedFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 59 · prototype

```
bool ULiveLinkUAssetRecording::WaitForBufferedFrames(int32 InMinFrame,int32 InMaxFrame)
```

[Разбор связанной реализации](symbols-0077.md#sym-76866)

Комментарий исходника

```
Block until frames are loaded.
```

<a id="sym-76910"></a>

## ULiveLinkUAssetRecording::GetFrameDiskSize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 62 · function

```
int32 ULiveLinkUAssetRecording::GetFrameDiskSize() const
```

AST · строки 62–62

```
62 Возвращает MaxFrameDiskSize
```

<a id="sym-76911"></a>

## ULiveLinkUAssetRecording::GetBufferedFrameRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 68 · prototype

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> ULiveLinkUAssetRecording::GetBufferedFrameRanges(bool bIncludeInactive=true) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76867)

Комментарий исходника

```
Return all buffered frame ranges.
@param bIncludeInactive If buffer ranges that are considered inactive should be included in the result.
```

<a id="sym-76912"></a>

## ULiveLinkUAssetRecording::IsFrameRangeBuffered

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 71 · prototype

```
bool ULiveLinkUAssetRecording::IsFrameRangeBuffered(const TRange<int32> & InRange) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76868)

Комментарий исходника

```
Checks if a specific frame range is buffered.
```

<a id="sym-76913"></a>

## ULiveLinkUAssetRecording::IsUpgrading

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 74 · function

```
bool ULiveLinkUAssetRecording::IsUpgrading() const
```

AST · строки 74–74

```
74 Возвращает bIsUpgrading
```

<a id="sym-76914"></a>

## ULiveLinkUAssetRecording::CopyRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 77 · prototype

```
void ULiveLinkUAssetRecording::CopyRecordingData(FLiveLinkPlaybackTracks & InOutLiveLinkPlaybackTracks) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76869)

Комментарий исходника

```
Copy the asset's loaded recording data to a format suitable for playback in live link.
```

<a id="sym-76915"></a>

## ULiveLinkUAssetRecording::InitializeNewRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 80 · prototype

```
void ULiveLinkUAssetRecording::InitializeNewRecordingData(FLiveLinkUAssetRecordingData && InRecordingData,double InRecordingLengthSeconds)
```

[Разбор связанной реализации](symbols-0077.md#sym-76870)

Комментарий исходника

```
Initial setup of new recording data.
```

<a id="sym-76916"></a>

## ULiveLinkUAssetRecording::HasPerformedInitialLoad

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 83 · function

```
bool ULiveLinkUAssetRecording::HasPerformedInitialLoad() const
```

AST · строки 83–83

```
83 Возвращает bPerformedInitialLoad
```

<a id="sym-76917"></a>

## ULiveLinkUAssetRecording::CalculateFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 86 · prototype

```
FFrameRate ULiveLinkUAssetRecording::CalculateFrameRate(const int32 InMaxFrames,const double InTime)
```

[Разбор связанной реализации](symbols-0077.md#sym-76871)

Комментарий исходника

```
Calculate the framerate.
```

<a id="sym-76918"></a>

## ULiveLinkUAssetRecording::DECLARE_DELEGATE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 88 · prototype

```
ULiveLinkUAssetRecording::DECLARE_DELEGATE(FOnRecordingInitialLoad)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRecordingInitialLoad). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-76919"></a>

## ULiveLinkUAssetRecording::GetOnRecordingInitialLoad

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 90 · function

```
FOnRecordingInitialLoad & ULiveLinkUAssetRecording::GetOnRecordingInitialLoad()
```

Границы Ctags · строки 90–90

```
90 Возвращает OnRecordingInitialLoadEvent
```

<a id="sym-76920"></a>

## ULiveLinkUAssetRecording::DECLARE_DELEGATE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 92 · prototype

```
ULiveLinkUAssetRecording::DECLARE_DELEGATE(FOnRecordingFullyLoaded)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRecordingFullyLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-76921"></a>

## ULiveLinkUAssetRecording::GetOnRecordingFullyLoaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 94 · function

```
FOnRecordingFullyLoaded & ULiveLinkUAssetRecording::GetOnRecordingFullyLoaded()
```

Границы Ctags · строки 94–94

```
94 Возвращает OnRecordingFullyLoadedEvent
```

<a id="sym-76922"></a>

## ULiveLinkUAssetRecording::SaveFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 98 · prototype

```
void ULiveLinkUAssetRecording::SaveFrameData(FArchive * InFileWriter,const FLiveLinkSubjectKey & InSubjectKey,FLiveLinkRecordingBaseDataContainer & InBaseDataContainer)
```

[Разбор связанной реализации](symbols-0077.md#sym-76872)

Комментарий исходника

```
Serialize the number of frames (array size) of the BaseDataContainer to the archive.
```

<a id="sym-76923"></a>

## ULiveLinkUAssetRecording::LoadRecordingAsync

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 101 · prototype

```
void ULiveLinkUAssetRecording::LoadRecordingAsync(int32 InStartFrame,int32 InCurrentFrame,int32 InNumFramesToLoad)
```

[Разбор связанной реализации](symbols-0077.md#sym-76873)

Комментарий исходника

```
Initialize or update an async load.
```

<a id="sym-76924"></a>

## ULiveLinkUAssetRecording::LoadInitialFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 104 · prototype

```
bool ULiveLinkUAssetRecording::LoadInitialFrameData(UE::LiveLinkHub::FrameData::Private::FFrameMetaData & OutFrameData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76875)

Комментарий исходника

```
Initial processing on a frame, finding the correct struct and offsets. The RecordingFileReader is assumed to be at the correct position.
```

<a id="sym-76925"></a>

## ULiveLinkUAssetRecording::LoadFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 117 · prototype

```
void ULiveLinkUAssetRecording::LoadFrameData(UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData,FLiveLinkRecordingBaseDataContainer & InDataContainer,int32 RequestedStartFrame,int32 RequestedInitialFrame,int32 RequestedFramesToLoad,bool bForceSequential=false)
```

[Разбор связанной реализации](symbols-0077.md#sym-76876)

Комментарий исходника

```
Load frame data to a data container. By default, it loads frames from the initial frame and then alternates in batches right then left.

@param InFrameData The meta frame data being read and updated.
@param InDataContainer The data container for loaded frames to be stored.
@param RequestedStartFrame The farthest left start frame to load.
@param RequestedInitialFrame The first frame to be loaded, such as the midpoint, or the start frame.
@param RequestedFramesToLoad The total frames to try to load.
@param bForceSequential Whether to force a sequential load, left to right, rather than alternating.
In this case all frames from RequestedStartFrame to RequestedFramesToLoad are loaded.
```

<a id="sym-76926"></a>

## ULiveLinkUAssetRecording::LoadFrameFromDisk

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 128 · prototype

```
bool ULiveLinkUAssetRecording::LoadFrameFromDisk(const int32 InFrame,const UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData,TSharedPtr<FInstancedStruct> & OutFrame,double & OutTimestamp,const TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> & InMemory=nullptr)
```

[Разбор связанной реализации](symbols-0077.md#sym-76880)

Комментарий исходника

```
Attempt to load a frame from bulk data.
@param InFrame The frame number to process.
@param InFrameData The frame data containing relevant information about this frame.
@param OutFrame The deserialized frame.
@param OutTimestamp The deserialized timestamp.
@param InMemory [Optional] If we are reading from memory rather than bulk data directly.
```

<a id="sym-76927"></a>

## ULiveLinkUAssetRecording::LoadTimestampFromDisk

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 134 · prototype

```
bool ULiveLinkUAssetRecording::LoadTimestampFromDisk(const int32 InFrame,const UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData,double & OutTimestamp)
```

[Разбор связанной реализации](symbols-0077.md#sym-76881)

Комментарий исходника

```
Only load the timestamp from disk.
```

<a id="sym-76928"></a>

## ULiveLinkUAssetRecording::LoadRawFramesFromDisk

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 137 · prototype

```
TSharedPtr<FLiveLinkHubBulkData::FScopedBulkDataMemoryReader> ULiveLinkUAssetRecording::LoadRawFramesFromDisk(const int32 InFrame,const int32 InNumFrames,const UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData)
```

[Разбор связанной реализации](symbols-0077.md#sym-76882)

Комментарий исходника

```
Load multiple frames as raw data from bulk data. They still need to be passed to LoadFrameFromDisk, so they can be deserialized.
```

<a id="sym-76929"></a>

## ULiveLinkUAssetRecording::EjectAndUnload

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 141 · prototype

```
void ULiveLinkUAssetRecording::EjectAndUnload()
```

[Разбор связанной реализации](symbols-0077.md#sym-76883)

Комментарий исходника

```
Eject this recording and make sure it is unloaded.
```

<a id="sym-76930"></a>

## ULiveLinkUAssetRecording::MoveFrameDataToContainer

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 144 · prototype

```
void ULiveLinkUAssetRecording::MoveFrameDataToContainer(FLiveLinkRecordingBaseDataContainer & InDataContainer,UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76884)

Комментарий исходника

```
Move frame iteration data to the data container.
```

<a id="sym-76931"></a>

## ULiveLinkUAssetRecording::MoveRangeToCache

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 148 · prototype

```
void ULiveLinkUAssetRecording::MoveRangeToCache(const TRange<int32> & InRange,FLiveLinkRecordingBaseDataContainer & InDataContainer,UE::LiveLinkHub::FrameData::Private::FFrameMetaData & InFrameData) const
```

[Разбор связанной реализации](symbols-0077.md#sym-76885)

Комментарий исходника

```
Moves a range of frames from the container to the frame data cache.
```

<a id="sym-76932"></a>

## ULiveLinkUAssetRecording::UpdateBufferedFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 152 · prototype

```
void ULiveLinkUAssetRecording::UpdateBufferedFrames()
```

[Разбор связанной реализации](symbols-0077.md#sym-76886)

Комментарий исходника

```
Update the buffered frame range.
```

<a id="sym-76933"></a>

## ULiveLinkUAssetRecording::WaitIfPaused_AsyncThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 155 · prototype

```
void ULiveLinkUAssetRecording::WaitIfPaused_AsyncThread()
```

[Разбор связанной реализации](symbols-0077.md#sym-76887)

Комментарий исходника

```
Make the thread wait if we are paused.
```

<a id="sym-76934"></a>

## ULiveLinkUAssetRecording::StreamingFrameChangedRequested

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 158 · function

```
bool ULiveLinkUAssetRecording::StreamingFrameChangedRequested() const
```

Результат определяет оператор != для левого операнда StreamingFrameChangeFromFrame и правого операнда INDEX_NONE.

AST · строки 158–158

```
158 Возвращает StreamingFrameChangeFromFrame != INDEX_NONE
```

<a id="sym-76935"></a>

## ULiveLinkUAssetRecording::PauseStream

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 161 · prototype

```
void ULiveLinkUAssetRecording::PauseStream()
```

[Разбор связанной реализации](symbols-0077.md#sym-76888)

Комментарий исходника

```
Signal and wait for the stream to be paused.
```

<a id="sym-76936"></a>

## ULiveLinkUAssetRecording::UnpauseStream

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 164 · prototype

```
void ULiveLinkUAssetRecording::UnpauseStream()
```

[Разбор связанной реализации](symbols-0077.md#sym-76889)

Комментарий исходника

```
Signal the stream can be resumed.
```

<a id="sym-76937"></a>

## ULiveLinkUAssetRecording::OnPreGarbageCollect

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 167 · prototype

```
void ULiveLinkUAssetRecording::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-0077.md#sym-76890)

Комментарий исходника

```
Called before garbage collection.
```

<a id="sym-76938"></a>

## ULiveLinkUAssetRecording::OnPostGarbageCollect

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 170 · prototype

```
void ULiveLinkUAssetRecording::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-0077.md#sym-76891)

Комментарий исходника

```
Called after garbage collection.
```

<a id="sym-76939"></a>

## ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::FLiveLinkStreamAsyncTask

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 180 · function

```
ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::FLiveLinkStreamAsyncTask(ULiveLinkUAssetRecording * InLiveLinkRecording)
```

Выполняет присваивание LiveLinkRecording из InLiveLinkRecording. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в LiveLinkRecording значение InLiveLinkRecording
```

<a id="sym-76940"></a>

## ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::~FLiveLinkStreamAsyncTask

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 185 · function

```
ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::~FLiveLinkStreamAsyncTask()
```

AST · строки 185–192

```
187 Если (LiveLinkRecording)
190   Вызывает LiveLinkRecording->OnStreamPausedEvent->Trigger()
```

<a id="sym-76941"></a>

## ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::GetStatId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 194 · function

```
TStatId ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами LiveLinkStreamAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(LiveLinkStreamAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-76942"></a>

## ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::DoWork

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecording.h, строка 199 · prototype

```
void ULiveLinkUAssetRecording::FLiveLinkStreamAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0077.md#sym-76892)

<a id="sym-76943"></a>

## FLiveLinkPlaybackTrackIterator::~FLiveLinkPlaybackTrackIterator

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 14 · prototype

```
FLiveLinkPlaybackTrackIterator::~FLiveLinkPlaybackTrackIterator()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-76944"></a>

## FLiveLinkPlaybackTrackIterator::FLiveLinkPlaybackTrackIterator

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 16 · function

```
FLiveLinkPlaybackTrackIterator::FLiveLinkPlaybackTrackIterator(FLiveLinkPlaybackTrack & InTrack,int32 InInitialIndex)
```

AST · строки 16–20

```
17 Инициализирует — : Track(InTrack) , FrameIndex(InInitialIndex)
19 Пустое тело функции.
```

<a id="sym-76945"></a>

## FLiveLinkPlaybackTrackIterator::operator ++

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 23 · function

```
void FLiveLinkPlaybackTrackIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Advance()
```

<a id="sym-76946"></a>

## FLiveLinkPlaybackTrackIterator::operator bool

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 29 · function

```
FLiveLinkPlaybackTrackIterator::operator bool() const
```

Возвращает результат HasMoreFrames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–32

```
31 Возвращает HasMoreFrames()
```

<a id="sym-76947"></a>

## FLiveLinkPlaybackTrackIterator::FrameTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 34 · function

```
double FLiveLinkPlaybackTrackIterator::FrameTimestamp() const
```

AST · строки 34–37

```
36 Возвращает FrameIndex >= 0 && FrameIndex < Track.Timestamps.Num() ? Track.Timestamps[FrameIndex] : 0.f
```

<a id="sym-76948"></a>

## FLiveLinkPlaybackTrackIterator::FrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 39 · function

```
const FInstancedStruct & FLiveLinkPlaybackTrackIterator::FrameData() const
```

Границы Ctags · строки 39–43

```
41 Вызывает check(FrameIndex >= 0 && FrameIndex < Track.FrameData.Num())
42 Возвращает *Track.FrameData[FrameIndex]
```

<a id="sym-76949"></a>

## FLiveLinkPlaybackTrackIterator::CurrentIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 45 · function

```
int32 FLiveLinkPlaybackTrackIterator::CurrentIndex() const
```

AST · строки 45–48

```
47 Возвращает FrameIndex
```

<a id="sym-76950"></a>

## FLiveLinkPlaybackTrackIterator::HasMoreFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 52 · prototype

```
bool FLiveLinkPlaybackTrackIterator::HasMoreFrames() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76951"></a>

## FLiveLinkPlaybackTrackIterator::Advance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 55 · prototype

```
void FLiveLinkPlaybackTrackIterator::Advance()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-76952"></a>

## FLiveLinkPlaybackTrackForwardIterator::FLiveLinkPlaybackTrackForwardIterator

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 67 · function

```
FLiveLinkPlaybackTrackForwardIterator::FLiveLinkPlaybackTrackForwardIterator(FLiveLinkPlaybackTrack & InTrack,int32 InInitialIndex)
```

AST · строки 67–70

```
68 Инициализирует — : FLiveLinkPlaybackTrackIterator(InTrack, InInitialIndex)
69 Пустое тело функции.
```

<a id="sym-76953"></a>

## FLiveLinkPlaybackTrackForwardIterator::HasMoreFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 74 · function

```
bool FLiveLinkPlaybackTrackForwardIterator::HasMoreFrames() const
```

AST · строки 74–77

```
76 Возвращает FrameIndex < Track.Timestamps.Num() && FrameIndex < Track.FrameData.Num()
```

<a id="sym-76954"></a>

## FLiveLinkPlaybackTrackForwardIterator::Advance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 80 · function

```
void FLiveLinkPlaybackTrackForwardIterator::Advance()
```

AST · строки 80–83

```
82 Операция — ++FrameIndex
```

<a id="sym-76955"></a>

## FLiveLinkPlaybackTrackReverseIterator::FLiveLinkPlaybackTrackReverseIterator

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 89 · function

```
FLiveLinkPlaybackTrackReverseIterator::FLiveLinkPlaybackTrackReverseIterator(FLiveLinkPlaybackTrack & InTrack,int32 InInitialIndex)
```

AST · строки 89–92

```
90 Инициализирует — : FLiveLinkPlaybackTrackIterator(InTrack, InInitialIndex)
91 Пустое тело функции.
```

<a id="sym-76956"></a>

## FLiveLinkPlaybackTrackReverseIterator::HasMoreFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 96 · function

```
bool FLiveLinkPlaybackTrackReverseIterator::HasMoreFrames() const
```

Результат определяет оператор >= для левого операнда FrameIndex и правого операнда 0.

AST · строки 96–99

```
98 Возвращает FrameIndex >= 0
```

<a id="sym-76957"></a>

## FLiveLinkPlaybackTrackReverseIterator::Advance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 102 · function

```
void FLiveLinkPlaybackTrackReverseIterator::Advance()
```

AST · строки 102–105

```
104 Операция — --FrameIndex
```

<a id="sym-76958"></a>

## FLiveLinkPlaybackTrack::GetFramesUntil

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 108 · function

```
void FLiveLinkPlaybackTrack::GetFramesUntil(const FQualifiedFrameTime & InFrameTime,TArray<FLiveLinkRecordedFrame> & OutFrames)
```

AST · строки 108–139

```
110 Объявляет — const double InTimeSeconds = InFrameTime.AsSeconds();
111 Цикл — for (FLiveLinkPlaybackTrackForwardIterator It = FLiveLinkPlaybackTrackForwardIterator(*this, GetRelativeIndex(LastReadAbsoluteIndex)); It; ++It)
113   Объявляет — const double FrameTimestamp = It.FrameTimestamp();
114   Если (FrameTimestamp == LastTimeStamp)
119     Переходит к следующей итерации — continue;
122   Если (FrameTimestamp > InTimeSeconds)
124     Выходит из ближайшего цикла или switch — break;
127   Записывает в LastReadRelativeIndex значение It.CurrentIndex()
128   Записывает в LastReadAbsoluteIndex значение LastReadRelativeIndex + StartIndexOffset
129   Записывает в LastTimeStamp значение FrameTimestamp
131   Объявляет — FLiveLinkRecordedFrame FrameToPlay;
132   Записывает в FrameToPlay.Data значение It.FrameData()
133   Записывает в FrameToPlay.SubjectKey значение SubjectKey
134   Записывает в FrameToPlay.LiveLinkRole значение LiveLinkRole
135   Записывает в FrameToPlay.FrameIndex значение LastReadAbsoluteIndex
137   Вызывает OutFrames.Add(MoveTemp(FrameToPlay))
```

<a id="sym-76959"></a>

## FLiveLinkPlaybackTrack::GetFramesUntilReverse

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 141 · function

```
void FLiveLinkPlaybackTrack::GetFramesUntilReverse(const FQualifiedFrameTime & InFrameTime,TArray<FLiveLinkRecordedFrame> & OutFrames)
```

AST · строки 141–184

```
143 Если (LastReadRelativeIndex == INDEX_NONE)
145   Записывает в LastReadRelativeIndex значение FrameData.Num()
146   Записывает в LastReadAbsoluteIndex значение LastReadRelativeIndex + StartIndexOffset
152 Объявляет — const int32 FinalFrameIndex = ConvertFrameTimeToFrameIndex(InFrameTime);
154 Объявляет — const double InTimeSeconds = InFrameTime.AsSeconds();
156 Цикл — for (FLiveLinkPlaybackTrackReverseIterator It = FLiveLinkPlaybackTrackReverseIterator(*this, GetRelativeIndex(LastReadAbsoluteIndex)); It; ++It)
158   Объявляет — const double FrameTimestamp = It.FrameTimestamp();
159   Если (FrameTimestamp == LastTimeStamp)
164     Переходит к следующей итерации — continue;
167   Если (FrameTimestamp < InTimeSeconds || FinalFrameIndex == LastReadRelativeIndex + StartIndexOffset)
169     Выходит из ближайшего цикла или switch — break;
172   Записывает в LastReadRelativeIndex значение It.CurrentIndex()
173   Записывает в LastReadAbsoluteIndex значение LastReadRelativeIndex + StartIndexOffset
174   Записывает в LastTimeStamp значение FrameTimestamp
176   Объявляет — FLiveLinkRecordedFrame FrameToPlay;
177   Записывает в FrameToPlay.Data значение It.FrameData()
178   Записывает в FrameToPlay.SubjectKey значение SubjectKey
179   Записывает в FrameToPlay.LiveLinkRole значение LiveLinkRole
180   Записывает в FrameToPlay.FrameIndex значение LastReadAbsoluteIndex
182   Вызывает OutFrames.Add(MoveTemp(FrameToPlay))
```

<a id="sym-76960"></a>

## FLiveLinkPlaybackTrack::TryGetFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 186 · function

```
bool FLiveLinkPlaybackTrack::TryGetFrame(const FQualifiedFrameTime & InFrameTime,FLiveLinkRecordedFrame & OutFrame)
```

AST · строки 186–207

```
188 Объявляет — const int32 RelativeIndex = ConvertFrameTimeToFrameIndex(InFrameTime);
189 Если (RelativeIndex >= 0 && RelativeIndex < FrameData.Num())
191   Записывает в LastReadRelativeIndex значение RelativeIndex
192   Записывает в LastReadAbsoluteIndex значение LastReadRelativeIndex + StartIndexOffset
194   Объявляет — FLiveLinkRecordedFrame FrameToPlay;
195   Записывает в FrameToPlay.Data значение *FrameData[RelativeIndex]
196   Вызывает check(FrameToPlay.Data.IsValid())
198   Записывает в FrameToPlay.SubjectKey значение SubjectKey
199   Записывает в FrameToPlay.LiveLinkRole значение LiveLinkRole
200   Записывает в FrameToPlay.FrameIndex значение LastReadAbsoluteIndex
202   Записывает в OutFrame значение MoveTemp(FrameToPlay)
203   Возвращает true
206 Возвращает false
```

<a id="sym-76961"></a>

## FLiveLinkPlaybackTrack::ConvertFrameTimeToFrameIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 209 · function

```
int32 FLiveLinkPlaybackTrack::ConvertFrameTimeToFrameIndex(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 209–255

```
211 Объявляет — const double InTimeSeconds = InFrameTime.AsSeconds();
214 Объявляет — int32 LocalizedIndex;
215 Если (LocalFrameRate.IsValid())
218   Объявляет — const FFrameTime LocalizedFrameTime = InFrameTime.ConvertTo(LocalFrameRate);
219   Записывает в LocalizedIndex значение LocalizedFrameTime.RoundToFrame().Value
221 Иначе
223   Записывает в LocalizedIndex значение InFrameTime.Time.RoundToFrame().Value
226 Объявляет — int32 CurrentIndex = GetRelativeIndex(LocalizedIndex);
229 Если (Timestamps.IsValidIndex(CurrentIndex))
232   Цикл с условием — while (CurrentIndex > 0 && Timestamps[CurrentIndex] > InTimeSeconds)
234     Операция — --CurrentIndex
237 Иначе
240   Записывает в CurrentIndex значение 0
244 Цикл — for (int32 Idx = CurrentIndex; Idx < Timestamps.Num(); ++Idx)
246   Если (Timestamps[Idx] > InTimeSeconds)
248     Выходит из ближайшего цикла или switch — break;
251   Записывает в CurrentIndex значение Idx
254 Возвращает CurrentIndex
```

<a id="sym-76962"></a>

## FLiveLinkPlaybackTracks::FetchNextFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 257 · function

```
TArray<FLiveLinkRecordedFrame> FLiveLinkPlaybackTracks::FetchNextFrames(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 257–272

```
259 Объявляет — TArray<FLiveLinkRecordedFrame> NextFrames;
261 Если (Tracks.Num())
264   Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkPlaybackTrack>& TrackKeyVal : Tracks)
266     Объявляет — FLiveLinkPlaybackTrack& Track = TrackKeyVal.Value;
267     Вызывает Track.GetFramesUntil(InFrameTime, NextFrames)
271 Возвращает NextFrames
```

<a id="sym-76963"></a>

## FLiveLinkPlaybackTracks::FetchPreviousFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 274 · function

```
TArray<FLiveLinkRecordedFrame> FLiveLinkPlaybackTracks::FetchPreviousFrames(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 274–289

```
276 Объявляет — TArray<FLiveLinkRecordedFrame> PreviousFrames;
278 Если (Tracks.Num())
281   Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkPlaybackTrack>& TrackKeyVal : Tracks)
283     Объявляет — FLiveLinkPlaybackTrack& Track = TrackKeyVal.Value;
284     Вызывает Track.GetFramesUntilReverse(InFrameTime, PreviousFrames)
288 Возвращает PreviousFrames
```

<a id="sym-76964"></a>

## FLiveLinkPlaybackTracks::FetchNextFramesAtIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 291 · function

```
TArray<FLiveLinkRecordedFrame> FLiveLinkPlaybackTracks::FetchNextFramesAtIndex(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 291–306

```
293 Объявляет — TArray<FLiveLinkRecordedFrame> NextFrames;
295 Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkPlaybackTrack>& TrackKeyVal : Tracks)
297   Объявляет — FLiveLinkPlaybackTrack& Track = TrackKeyVal.Value;
298   Объявляет — FLiveLinkRecordedFrame Frame;
299   Если (Track.TryGetFrame(InFrameTime, Frame))
301     Вызывает NextFrames.Add(MoveTemp(Frame))
305 Возвращает NextFrames
```

<a id="sym-76965"></a>

## FLiveLinkPlaybackTracks::Restart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 308 · function

```
void FLiveLinkPlaybackTracks::Restart(int32 InIndex)
```

AST · строки 308–315

```
310 Перебор — for (TTuple<FLiveLinkSubjectKey, FLiveLinkPlaybackTrack>& TrackKeyVal : Tracks)
312   Объявляет — FLiveLinkPlaybackTrack& Track = TrackKeyVal.Value;
313   Вызывает Track.Restart(InIndex)
```

<a id="sym-76966"></a>

## FLiveLinkPlaybackTracks::GetInitialFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 317 · function

```
FFrameRate FLiveLinkPlaybackTracks::GetInitialFrameRate() const
```

AST · строки 317–334

```
319 Перебор — for (const TTuple<FLiveLinkSubjectKey, FLiveLinkPlaybackTrack>& TrackKeyVal : Tracks)
321   Объявляет — const FLiveLinkPlaybackTrack& Track = TrackKeyVal.Value;
322   Если (Track.LiveLinkRole == nullptr && Track.FrameData.Num() > 0)
324     Объявляет — FLiveLinkFrameDataStruct FrameDataStruct;
325     Вызывает FrameDataStruct.InitializeWith(Track.FrameData[0]->GetScriptStruct(), (FLiveLinkBaseFrameData*)Track.FrameData[0]->GetMemory())
327     Возвращает FrameDataStruct.GetBaseData()->MetaData.SceneTime.Rate
331 Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not find an initial framerate for the recording. Using the default value.")
333 Возвращает FFrameRate(30, 1)
```

<a id="sym-76967"></a>

## FLiveLinkUAssetRecordingPlayer::PreparePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 336 · function

```
bool FLiveLinkUAssetRecordingPlayer::PreparePlayback(ULiveLinkRecording * CurrentRecording)
```

AST · строки 336–348

```
340 Вызывает ShutdownPlayback()
342 Объявляет — ULiveLinkUAssetRecording* UAssetRecording = CastChecked<ULiveLinkUAssetRecording>(CurrentRecording);
343 Записывает в LoadedRecording значение UAssetRecording
345 Записывает в CurrentRecordingPlayback значение FLiveLinkPlaybackTracks()
347 Возвращает StreamPlayback(0)
```

<a id="sym-76968"></a>

## FLiveLinkUAssetRecordingPlayer::ShutdownPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 350 · function

```
void FLiveLinkUAssetRecordingPlayer::ShutdownPlayback()
```

AST · строки 350–356

```
352 Если (LoadedRecording.IsValid())
354   Вызывает LoadedRecording->UnloadRecordingData()
```

<a id="sym-76969"></a>

## FLiveLinkUAssetRecordingPlayer::StreamPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 358 · function

```
bool FLiveLinkUAssetRecordingPlayer::StreamPlayback(int32 InFromFrame)
```

AST · строки 358–382

```
360 Если (LoadedRecording.IsValid())
362   Объявляет — const int32 InitialFramesToBuffer = GetNumFramesToBuffer();
363   Вызывает LoadedRecording->LoadRecordingData(InFromFrame, InitialFramesToBuffer)
366   Если (LoadedRecording->WaitForBufferedFrames(InFromFrame, InFromFrame + 2))
370     Объявляет — const int32 CurrentFramesToBuffer = GetNumFramesToBuffer();
371     Если (CurrentFramesToBuffer != InitialFramesToBuffer)
373       Вызывает LoadedRecording->LoadRecordingData(InFromFrame, CurrentFramesToBuffer)
377     Вызывает LoadedRecording->CopyRecordingData(CurrentRecordingPlayback)
378     Возвращает true
381 Возвращает false
```

<a id="sym-76970"></a>

## FLiveLinkUAssetRecordingPlayer::GetNumFramesToBuffer

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.cpp, строка 384 · function

```
int32 FLiveLinkUAssetRecordingPlayer::GetNumFramesToBuffer() const
```

AST · строки 384–402

```
386 Объявляет — int32 TotalFramesToBuffer = 0;
387 Если (LoadedRecording.IsValid())
389   Объявляет — const int32 FrameSize = LoadedRecording->GetFrameDiskSize();
390   Объявляет — const int32 MaxFrameBufferSizeMB = GetDefault<ULiveLinkHubSettings>()->PlaybackFrameBufferSizeMB;
391   Объявляет — const int32 MaxFrameBufferSizeBytes = MaxFrameBufferSizeMB * 1024 * 1024;
394   Записывает в TotalFramesToBuffer значение FrameSize > 0 ? MaxFrameBufferSizeBytes / FrameSize / 2 : 0
397   Объявляет — constexpr int32 MinFrames = 3;
398   Записывает в TotalFramesToBuffer значение FMath::Max(TotalFramesToBuffer, MinFrames)
401 Возвращает TotalFramesToBuffer
```

<a id="sym-76971"></a>

## FLiveLinkPlaybackTrack::GetFramesUntil

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 13 · prototype

```
void FLiveLinkPlaybackTrack::GetFramesUntil(const FQualifiedFrameTime & InFrameTime,TArray<FLiveLinkRecordedFrame> & OutFrames)
```

[Разбор связанной реализации](symbols-0077.md#sym-76958)

Комментарий исходника

```
Retrieve all frames from the last read index to the new frame time, forward-looking.
```

<a id="sym-76972"></a>

## FLiveLinkPlaybackTrack::GetFramesUntilReverse

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 16 · prototype

```
void FLiveLinkPlaybackTrack::GetFramesUntilReverse(const FQualifiedFrameTime & InFrameTime,TArray<FLiveLinkRecordedFrame> & OutFrames)
```

[Разбор связанной реализации](symbols-0077.md#sym-76959)

Комментарий исходника

```
Retrieve all frames from the last read index to the new frame time, reverse-looking.
```

<a id="sym-76973"></a>

## FLiveLinkPlaybackTrack::TryGetFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 19 · prototype

```
bool FLiveLinkPlaybackTrack::TryGetFrame(const FQualifiedFrameTime & InFrameTime,FLiveLinkRecordedFrame & OutFrame)
```

[Разбор связанной реализации](symbols-0077.md#sym-76960)

Комментарий исходника

```
Retrieve the frame at the read index.
```

<a id="sym-76974"></a>

## FLiveLinkPlaybackTrack::ConvertFrameTimeToFrameIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 26 · prototype

```
int32 FLiveLinkPlaybackTrack::ConvertFrameTimeToFrameIndex(const FQualifiedFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-0077.md#sym-76961)

Комментарий исходника

```
Given a frame time, find the closest index with a matching timestamp without going over.
@param InFrameTime The frame time to convert to a frame index.
@return The frame index or INDEX_NONE
```

<a id="sym-76975"></a>

## FLiveLinkPlaybackTrack::Restart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 29 · function

```
void FLiveLinkPlaybackTrack::Restart(int32 NewIndex=INDEX_NONE)
```

AST · строки 29–33

```
31 Записывает в LastReadRelativeIndex значение NewIndex < FrameData.Num() && NewIndex < Timestamps.Num() ? NewIndex : INDEX_NONE
32 Записывает в LastReadAbsoluteIndex значение LastReadRelativeIndex
```

<a id="sym-76976"></a>

## FLiveLinkPlaybackTrack::GetRelativeIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 36 · function

```
int32 FLiveLinkPlaybackTrack::GetRelativeIndex(int32 InAbsoluteIndex) const
```

AST · строки 36–41

```
38 Объявляет — int32 RelativeIndex = InAbsoluteIndex - StartIndexOffset;
39 Записывает в RelativeIndex значение FMath::Clamp(RelativeIndex, 0, FrameData.Num() - 1)
40 Возвращает RelativeIndex
```

<a id="sym-76977"></a>

## FLiveLinkPlaybackTracks::FetchNextFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 71 · prototype

```
TArray<FLiveLinkRecordedFrame> FLiveLinkPlaybackTracks::FetchNextFrames(const FQualifiedFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-0077.md#sym-76962)

Комментарий исходника

```
Get the next frames
```

<a id="sym-76978"></a>

## FLiveLinkPlaybackTracks::FetchPreviousFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 74 · prototype

```
TArray<FLiveLinkRecordedFrame> FLiveLinkPlaybackTracks::FetchPreviousFrames(const FQualifiedFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-0077.md#sym-76963)

Комментарий исходника

```
Get the previous frames as if going in reverse
```

<a id="sym-76979"></a>

## FLiveLinkPlaybackTracks::FetchNextFramesAtIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 77 · prototype

```
TArray<FLiveLinkRecordedFrame> FLiveLinkPlaybackTracks::FetchNextFramesAtIndex(const FQualifiedFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-0077.md#sym-76964)

Комментарий исходника

```
Get the next frame(s) at the index
```

<a id="sym-76980"></a>

## FLiveLinkPlaybackTracks::Restart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 80 · prototype

```
void FLiveLinkPlaybackTracks::Restart(int32 InIndex)
```

[Разбор связанной реализации](symbols-0077.md#sym-76965)

Комментарий исходника

```
Restart all tracks.
```

<a id="sym-76981"></a>

## FLiveLinkPlaybackTracks::GetInitialFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 83 · prototype

```
FFrameRate FLiveLinkPlaybackTracks::GetInitialFrameRate() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76966)

Комментарий исходника

```
Retrieve the framerate of the first frame
```

<a id="sym-76982"></a>

## FLiveLinkUAssetRecordingPlayer::PreparePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 93 · prototype

```
bool FLiveLinkUAssetRecordingPlayer::PreparePlayback(class ULiveLinkRecording * CurrentRecording)
```

[Разбор связанной реализации](symbols-0077.md#sym-76967)

<a id="sym-76983"></a>

## FLiveLinkUAssetRecordingPlayer::ShutdownPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 95 · prototype

```
void FLiveLinkUAssetRecordingPlayer::ShutdownPlayback()
```

[Разбор связанной реализации](symbols-0077.md#sym-76968)

<a id="sym-76984"></a>

## FLiveLinkUAssetRecordingPlayer::FetchNextFramesAtTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 97 · function

```
TArray<FLiveLinkRecordedFrame> FLiveLinkUAssetRecordingPlayer::FetchNextFramesAtTimestamp(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 97–104

```
99 Если (StreamPlayback(InFrameTime.Time.RoundToFrame().Value))
101   Возвращает CurrentRecordingPlayback.FetchNextFrames(InFrameTime)
103 Возвращает TArray<FLiveLinkRecordedFrame>()
```

<a id="sym-76985"></a>

## FLiveLinkUAssetRecordingPlayer::FetchPreviousFramesAtTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 106 · function

```
TArray<FLiveLinkRecordedFrame> FLiveLinkUAssetRecordingPlayer::FetchPreviousFramesAtTimestamp(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 106–113

```
108 Если (StreamPlayback(InFrameTime.Time.RoundToFrame().Value))
110   Возвращает CurrentRecordingPlayback.FetchPreviousFrames(InFrameTime)
112 Возвращает TArray<FLiveLinkRecordedFrame>()
```

<a id="sym-76986"></a>

## FLiveLinkUAssetRecordingPlayer::FetchNextFramesAtIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 115 · function

```
TArray<FLiveLinkRecordedFrame> FLiveLinkUAssetRecordingPlayer::FetchNextFramesAtIndex(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 115–122

```
117 Если (StreamPlayback(InFrameTime.Time.RoundToFrame().Value))
119   Возвращает CurrentRecordingPlayback.FetchNextFramesAtIndex(InFrameTime)
121 Возвращает TArray<FLiveLinkRecordedFrame>()
```

<a id="sym-76987"></a>

## FLiveLinkUAssetRecordingPlayer::RestartPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 124 · function

```
void FLiveLinkUAssetRecordingPlayer::RestartPlayback(int32 InIndex)
```

Передаёт управление CurrentRecordingPlayback.Restart с аргументами InIndex. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает CurrentRecordingPlayback.Restart(InIndex)
```

<a id="sym-76988"></a>

## FLiveLinkUAssetRecordingPlayer::GetInitialFramerate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 129 · function

```
FFrameRate FLiveLinkUAssetRecordingPlayer::GetInitialFramerate()
```

Возвращает результат CurrentRecordingPlayback.GetInitialFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает CurrentRecordingPlayback.GetInitialFrameRate()
```

<a id="sym-76989"></a>

## FLiveLinkUAssetRecordingPlayer::GetBufferedFrameRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 134 · function

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> FLiveLinkUAssetRecordingPlayer::GetBufferedFrameRanges()
```

AST · строки 134–137

```
136 Возвращает LoadedRecording.IsValid() ? LoadedRecording->GetBufferedFrameRanges() : UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32>()
```

<a id="sym-76990"></a>

## FLiveLinkUAssetRecordingPlayer::StreamPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 141 · prototype

```
bool FLiveLinkUAssetRecordingPlayer::StreamPlayback(int32 InFromFrame)
```

[Разбор связанной реализации](symbols-0077.md#sym-76969)

Комментарий исходника

```
Buffer playback around a given frame.
```

<a id="sym-76991"></a>

## FLiveLinkUAssetRecordingPlayer::GetNumFramesToBuffer

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/Implementations/LiveLinkUAssetRecordingPlayer.h, строка 144 · prototype

```
int32 FLiveLinkUAssetRecordingPlayer::GetNumFramesToBuffer() const
```

[Разбор связанной реализации](symbols-0077.md#sym-76970)

Комментарий исходника

```
Retrieve the total frames to buffer, based on the size the user specified in the config file.
```

<a id="sym-76992"></a>

## UE::LiveLinkHub::ClearTimecodeProviderFrameHistory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 33 · function

```
void UE::LiveLinkHub::ClearTimecodeProviderFrameHistory()
```

AST · строки 33–42

```
35 Если (GEngine)
37   Если (ULiveLinkTimecodeProvider* Provider = Cast< ULiveLinkTimecodeProvider>(GEngine->GetTimecodeProvider()))
39     Вызывает Provider->ClearFrameHistory()
```

<a id="sym-76993"></a>

## UE::LiveLinkHub::OverrideTimecodeEvaluationType

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 44 · function

```
void UE::LiveLinkHub::OverrideTimecodeEvaluationType()
```

AST · строки 44–48

```
46 Записывает в UE::LiveLinkHubTimingUtils::Private::PlaybackEvaluationOverride значение ELiveLinkTimecodeProviderEvaluationType::Latest
47 Вызывает GetMutableDefault<ULiveLinkHubTimeAndSyncSettings>()->OnToggleTimecodeSettings()
```

<a id="sym-76994"></a>

## UE::LiveLinkHub::ResetTimecodeEvaluationType

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 50 · function

```
void UE::LiveLinkHub::ResetTimecodeEvaluationType()
```

AST · строки 50–54

```
52 Вызывает UE::LiveLinkHubTimingUtils::Private::PlaybackEvaluationOverride.Reset()
53 Вызывает GetMutableDefault<ULiveLinkHubTimeAndSyncSettings>()->OnToggleTimecodeSettings()
```

<a id="sym-76995"></a>

## FLiveLinkHubAtomicQualifiedFrameTime::FLiveLinkHubAtomicQualifiedFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 63 · function

```
FLiveLinkHubAtomicQualifiedFrameTime::FLiveLinkHubAtomicQualifiedFrameTime()
```

AST · строки 63–64

```
64 Инициализирует — : Value(FQualifiedFrameTime())
64 Пустое тело функции.
```

<a id="sym-76996"></a>

## FLiveLinkHubAtomicQualifiedFrameTime::FLiveLinkHubAtomicQualifiedFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 66 · function

```
FLiveLinkHubAtomicQualifiedFrameTime::FLiveLinkHubAtomicQualifiedFrameTime(const FLiveLinkHubAtomicQualifiedFrameTime & Other)
```

AST · строки 66–69

```
67 Объявляет — FScopeLock Lock(&Other.Mutex);
68 Записывает в Value значение Other.Value
```

<a id="sym-76997"></a>

## FLiveLinkHubAtomicQualifiedFrameTime::operator =

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 71 · function

```
FLiveLinkHubAtomicQualifiedFrameTime & FLiveLinkHubAtomicQualifiedFrameTime::operator =(const FLiveLinkHubAtomicQualifiedFrameTime & Other)
```

Границы Ctags · строки 71–77

```
72 Если (this != &Other)
73   Объявляет — FScopeLock Lock(&Other.Mutex);
74   Записывает в Value значение Other.Value
76 Возвращает *this
```

<a id="sym-76998"></a>

## FLiveLinkHubAtomicQualifiedFrameTime::SetValue

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 80 · function

```
void FLiveLinkHubAtomicQualifiedFrameTime::SetValue(const FQualifiedFrameTime & NewPlayhead)
```

AST · строки 80–83

```
81 Объявляет — FScopeLock Lock(&Mutex);
82 Записывает в Value значение NewPlayhead
```

<a id="sym-76999"></a>

## FLiveLinkHubAtomicQualifiedFrameTime::GetValue

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 86 · function

```
FQualifiedFrameTime FLiveLinkHubAtomicQualifiedFrameTime::GetValue() const
```

AST · строки 86–89

```
87 Объявляет — FScopeLock Lock(&Mutex);
88 Возвращает Value
```

<a id="sym-77000"></a>

## FLiveLinkHubPlaybackController::FLiveLinkHubPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 98 · function

```
FLiveLinkHubPlaybackController::FLiveLinkHubPlaybackController()
```

AST · строки 98–104

```
100 Записывает в Client значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
102 Записывает в RecordingPlayer значение MakeUnique<FLiveLinkUAssetRecordingPlayer>()
103 Записывает в Playhead значение MakeShared<FLiveLinkHubAtomicQualifiedFrameTime, ESPMode::ThreadSafe>()
```

