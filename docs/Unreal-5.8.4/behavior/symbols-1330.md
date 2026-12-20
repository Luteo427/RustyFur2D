# Записи 1329001–1330000

[По модулям](README.md) · [Предыдущий том](symbols-1329.md) · [Следующий том](symbols-1331.md)

<a id="sym-1329001"></a>

## FHighResScreenshotConfig::MergeMaskIntoAlpha

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 202 · function

```
bool FHighResScreenshotConfig::MergeMaskIntoAlpha(TArray<FLinearColor> & InBitmap,const FIntRect & ViewRect)
```

AST · строки 202–205

```
204 Возвращает MergeMaskIntoAlphaInternal<FLinearColor, float>(InBitmap, ViewRect, bMaskEnabled, 1.0f / 255.0f)
```

<a id="sym-1329002"></a>

## FHighResScreenshotConfig::SetHDRCapture

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 207 · function

```
void FHighResScreenshotConfig::SetHDRCapture(bool bCaptureHDRIN)
```

Выполняет присваивание bCaptureHDR из bCaptureHDRIN. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в bCaptureHDR значение bCaptureHDRIN
```

<a id="sym-1329003"></a>

## FHighResScreenshotConfig::SetForce128BitRendering

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 212 · function

```
void FHighResScreenshotConfig::SetForce128BitRendering(bool bForce)
```

Выполняет присваивание bForce128BitRendering из bForce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в bForce128BitRendering значение bForce
```

<a id="sym-1329004"></a>

## FHighResScreenshotConfig::SetResolution

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 217 · function

```
bool FHighResScreenshotConfig::SetResolution(uint32 ResolutionX,uint32 ResolutionY,float ResolutionScale)
```

AST · строки 217–236

```
219 Если ((ResolutionX * ResolutionScale) > GetMax2DTextureDimension() || (ResolutionY * ResolutionScale) > GetMax2DTextureDimension())
223   Возвращает false
226 Записывает в UnscaledCaptureRegion значение FIntRect(0, 0, 0, 0)
227 Записывает в CaptureRegion значение UnscaledCaptureRegion
228 Записывает в bMaskEnabled значение false
230 Записывает в GScreenshotResolutionX значение (ResolutionX * ResolutionScale)
231 Записывает в GScreenshotResolutionY значение (ResolutionY * ResolutionScale)
232 Записывает в GIsHighResScreenshot значение true
233 Вызывает RunHighResScreenshotAdditionalCommands()
235 Возвращает true
```

<a id="sym-1329005"></a>

## FHighResScreenshotConfig::SetFilename

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 238 · function

```
void FHighResScreenshotConfig::SetFilename(FString Filename)
```

Выполняет присваивание FilenameOverride из Filename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в FilenameOverride значение Filename
```

<a id="sym-1329006"></a>

## FHighResScreenshotConfig::SetMaskEnabled

Source/Runtime/Engine/Private/HighResScreenshot.cpp, строка 243 · function

```
void FHighResScreenshotConfig::SetMaskEnabled(bool bShouldMaskBeEnabled)
```

Выполняет присваивание bMaskEnabled из bShouldMaskBeEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в bMaskEnabled значение bShouldMaskBeEnabled
```

<a id="sym-1329007"></a>

## IMPLEMENT_HIT_PROXY_BASE

Source/Runtime/Engine/Private/HitProxies.cpp, строка 15 · prototype

```
IMPLEMENT_HIT_PROXY_BASE(HHitProxy,NULL)
```

[Одноимённые определения макроса](macros.md#macro-651)

<a id="sym-1329008"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/HitProxies.cpp, строка 16 · prototype

```
IMPLEMENT_HIT_PROXY(HObject,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1329009"></a>

## FHitProxyArray::Get

Source/Runtime/Engine/Private/HitProxies.cpp, строка 31 · function

```
FHitProxyArray & FHitProxyArray::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FHitProxyArray Singleton;
34 Возвращает Singleton
```

<a id="sym-1329010"></a>

## FHitProxyArray::Remove

Source/Runtime/Engine/Private/HitProxies.cpp, строка 37 · function

```
void FHitProxyArray::Remove(int32 Index)
```

AST · строки 37–41

```
39 Объявляет — UE::TScopeLock ScopeLock(Lock);
40 Вызывает HitProxies.RemoveAt(Index)
```

<a id="sym-1329011"></a>

## FHitProxyArray::Add

Source/Runtime/Engine/Private/HitProxies.cpp, строка 43 · function

```
int32 FHitProxyArray::Add(HHitProxy * Proxy)
```

AST · строки 43–47

```
45 Объявляет — UE::TScopeLock ScopeLock(Lock);
46 Возвращает HitProxies.Add(Proxy)
```

<a id="sym-1329012"></a>

## FHitProxyArray::GetHitProxyById

Source/Runtime/Engine/Private/HitProxies.cpp, строка 49 · function

```
HHitProxy * FHitProxyArray::GetHitProxyById(int32 Index)
```

AST · строки 49–60

```
51 Объявляет — UE::TScopeLock ScopeLock(Lock);
52 Если (Index >= 0 && Index < HitProxies.GetMaxIndex() && HitProxies.IsAllocated(Index))
54   Возвращает HitProxies[Index]
56 Иначе
58   Возвращает NULL
```

<a id="sym-1329013"></a>

## FHitProxyArray::GetAllHitProxies

Source/Runtime/Engine/Private/HitProxies.cpp, строка 62 · function

```
const TSparseArray<HHitProxy * > & FHitProxyArray::GetAllHitProxies() const
```

Границы Ctags · строки 62–65

```
64 Возвращает HitProxies
```

<a id="sym-1329014"></a>

## FForceInitHitProxyBeforeMain::FForceInitHitProxyBeforeMain

Source/Runtime/Engine/Private/HitProxies.cpp, строка 70 · function

```
FForceInitHitProxyBeforeMain::FForceInitHitProxyBeforeMain()
```

Передаёт управление FHitProxyArray::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–74

```
73 Вызывает FHitProxyArray::Get()
```

<a id="sym-1329015"></a>

## FHitProxyId::FHitProxyId

Source/Runtime/Engine/Private/HitProxies.cpp, строка 77 · function

```
FHitProxyId::FHitProxyId(FColor Color)
```

AST · строки 77–80

```
79 Записывает в Index значение ((int32)Color.R << 16) | ((int32)Color.G << 8) | ((int32)Color.B << 0) | ((int32)Color.A << 24)
```

<a id="sym-1329016"></a>

## FHitProxyId::GetColor

Source/Runtime/Engine/Private/HitProxies.cpp, строка 82 · function

```
FColor FHitProxyId::GetColor() const
```

AST · строки 82–90

```
84 Возвращает FColor( ((Index >> 16) & 0xff), ((Index >> 8) & 0xff), ((Index >> 0) & 0xff), ((Index >> 24) & 0xff) )
```

<a id="sym-1329017"></a>

## HHitProxy::HHitProxy

Source/Runtime/Engine/Private/HitProxies.cpp, строка 92 · function

```
HHitProxy::HHitProxy(EHitProxyPriority InPriority)
```

AST · строки 92–97

```
92 Инициализирует — : Priority(InPriority), OrthoPriority(InPriority)
96 Вызывает InitHitProxy()
```

<a id="sym-1329018"></a>

## HHitProxy::HHitProxy

Source/Runtime/Engine/Private/HitProxies.cpp, строка 99 · function

```
HHitProxy::HHitProxy(EHitProxyPriority InPriority,EHitProxyPriority InOrthoPriority)
```

AST · строки 99–104

```
99 Инициализирует — : Priority(InPriority), OrthoPriority(InOrthoPriority)
103 Вызывает InitHitProxy()
```

<a id="sym-1329019"></a>

## HHitProxy::~HHitProxy

Source/Runtime/Engine/Private/HitProxies.cpp, строка 106 · function

```
HHitProxy::~HHitProxy()
```

AST · строки 106–110

```
109 Вызывает FHitProxyArray::Get().Remove(Id.Index)
```

<a id="sym-1329020"></a>

## HHitProxy::InitHitProxy

Source/Runtime/Engine/Private/HitProxies.cpp, строка 112 · function

```
void HHitProxy::InitHitProxy()
```

AST · строки 112–116

```
115 Записывает в Id значение FHitProxyId(FHitProxyArray::Get().Add(this))
```

<a id="sym-1329021"></a>

## HHitProxy::IsA

Source/Runtime/Engine/Private/HitProxies.cpp, строка 118 · function

```
bool HHitProxy::IsA(HHitProxyType * TestType) const
```

AST · строки 118–130

```
120 Объявляет — bool bIsInstance = false;
121 Цикл — for(HHitProxyType* Type = GetType();Type;Type = Type->GetParent())
123   Если (Type == TestType)
125     Записывает в bIsInstance значение true
126     Выходит из ближайшего цикла или switch — break;
129 Возвращает bIsInstance
```

<a id="sym-1329022"></a>

## HHitProxy::GetMouseCursor

Source/Runtime/Engine/Private/HitProxies.cpp, строка 132 · function

```
EMouseCursor::Type HHitProxy::GetMouseCursor()
```

AST · строки 132–135

```
134 Возвращает EMouseCursor::Default
```

<a id="sym-1329023"></a>

## HHitProxy::GetElementHandle

Source/Runtime/Engine/Private/HitProxies.cpp, строка 137 · function

```
FTypedElementHandle HHitProxy::GetElementHandle() const
```

Возвращает результат FTypedElementHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FTypedElementHandle()
```

<a id="sym-1329024"></a>

## GetHitProxyById

Source/Runtime/Engine/Private/HitProxies.cpp, строка 142 · function

```
HHitProxy * GetHitProxyById(FHitProxyId Id)
```

AST · строки 142–146

```
144 Объявляет — int32 IndexIgnoringAlpha = Id.Index & 0xffffff;
145 Возвращает FHitProxyArray::Get().GetHitProxyById(IndexIgnoringAlpha)
```

<a id="sym-1329025"></a>

## GetAllHitProxies

Source/Runtime/Engine/Private/HitProxies.cpp, строка 148 · function

```
const TSparseArray<HHitProxy * > & GetAllHitProxies()
```

Границы Ctags · строки 148–151

```
150 Возвращает FHitProxyArray::Get().GetAllHitProxies()
```

<a id="sym-1329026"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 10 · function

```
void FISMComponentBatcher::Add(const UActorComponent * InComponent)
```

AST · строки 10–13

```
12 Вызывает AddInternal(InComponent, TOptional<TFunctionRef<FTransform(const FTransform&)>>(), TOptional<TFunctionRef<bool(const FBox&)>>())
```

<a id="sym-1329027"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 15 · function

```
void FISMComponentBatcher::Add(const UActorComponent * InComponent,TFunctionRef<FTransform (const FTransform &)> InTransformFunc)
```

AST · строки 15–18

```
17 Вызывает AddInternal(InComponent, InTransformFunc, TOptional<TFunctionRef<bool(const FBox&)>>())
```

<a id="sym-1329028"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 20 · function

```
void FISMComponentBatcher::Add(const UActorComponent * InComponent,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

AST · строки 20–23

```
22 Вызывает AddInternal(InComponent, TOptional<TFunctionRef<FTransform(const FTransform&)>>(), InFilterFunc)
```

<a id="sym-1329029"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 25 · function

```
void FISMComponentBatcher::Add(const UActorComponent * InComponent,TFunctionRef<FTransform (const FTransform &)> InTransformFunc,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

Передаёт управление AddInternal с аргументами InComponent, InTransformFunc, InFilterFunc. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает AddInternal(InComponent, InTransformFunc, InFilterFunc)
```

<a id="sym-1329030"></a>

## FISMComponentBatcher::AddInternal

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 30 · function

```
void FISMComponentBatcher::AddInternal(const UActorComponent * InComponent,TOptional<TFunctionRef<FTransform (const FTransform &)>> InTransformFunc,TOptional<TFunctionRef<bool (const FBox &)>> InFilterFunc)
```

AST · строки 30–207

```
32 Записывает в Hash значение 0
33 Объявляет — int32 NewNumCustomDataFloats = 0;
34 Объявляет — int32 NewNumInstances = 0;
35 Объявляет — int32 InitialInstanceCount = NumInstances;
38 Если (const UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(InComponent))
40   Записывает в NewNumCustomDataFloats значение ISMC->NumCustomDataFloats
41   Записывает в NewNumInstances значение ISMC->GetInstanceCount()
43 Иначе
43   Если (const UStaticMeshComponent* SMC = Cast<UStaticMeshComponent>(InComponent))
45     Записывает в NewNumCustomDataFloats значение SMC->GetCustomPrimitiveData().Data.Num()
46     Записывает в NewNumInstances значение 1
48   Иначе
48     Если (const UInstancedSkinnedMeshComponent* ISKMC = Cast<UInstancedSkinnedMeshComponent>(InComponent))
50       Записывает в NewNumCustomDataFloats значение ISKMC->GetNumCustomDataFloats()
51       Записывает в NewNumInstances значение ISKMC->GetInstanceCount()
56 Если (NewNumCustomDataFloats > NumCustomDataFloats)
58   Объявляет — TArray<float> NewInstancesCustomData;
59   Вызывает NewInstancesCustomData.AddZeroed(NewNumCustomDataFloats * NumInstances)
61   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumInstances; ++InstanceIdx)
63     Объявляет — int32 SrcCustomDataOffset = NumCustomDataFloats * InstanceIdx;
64     Объявляет — int32 DestCustomDataOffset = NewNumCustomDataFloats * InstanceIdx;
65     Цикл — for (int32 CustomDataIdx = 0; CustomDataIdx < NumCustomDataFloats; ++CustomDataIdx)
67       Записывает в NewInstancesCustomData[DestCustomDataOffset + CustomDataIdx] значение InstancesCustomData[SrcCustomDataOffset + CustomDataIdx]
71   Записывает в InstancesCustomData значение MoveTemp(NewInstancesCustomData)
72   Записывает в NumCustomDataFloats значение NewNumCustomDataFloats
75 Объявляет — int32 ReserveNum = NumInstances + NewNumInstances;
76 Вызывает InstancesTransformsWS.Reserve(ReserveNum)
77 Вызывает InstancesCustomData.Reserve(ReserveNum * NumCustomDataFloats)
80 Если (const UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(InComponent))
82   Объявляет — FBox StaticMeshBox = ISMC->GetStaticMesh() ? ISMC->GetStaticMesh()->GetBounds().GetBox() : FBox();
85   Записывает в InstancingRandomSeed значение ISMC->InstancingRandomSeed
88   Объявляет — int32 NextRandomSeedsIndex = ISMC->AdditionalRandomSeeds.IsValidIndex(0) ? 0 : INDEX_NONE;
89   Объявляет — int32 NextRandomSeedsInstanceStart = NextRandomSeedsIndex != INDEX_NONE ? ISMC->AdditionalRandomSeeds[NextRandomSeedsIndex].StartInstanceIndex : INDEX_NONE;
91   Цикл — for (int32 InstanceIdx = 0, RemappedInstanceIdx=0; InstanceIdx < ISMC->GetInstanceCount(); InstanceIdx++, RemappedInstanceIdx++)
94     Если (InstanceIdx == NextRandomSeedsInstanceStart)
96       Вызывает AdditionalRandomSeeds.Add({ RemappedInstanceIdx, ISMC->AdditionalRandomSeeds[NextRandomSeedsIndex].RandomSeed })
97       Записывает в NextRandomSeedsIndex значение ISMC->AdditionalRandomSeeds.IsValidIndex(NextRandomSeedsIndex+1) ? NextRandomSeedsIndex+1 : INDEX_NONE
98       Записывает в NextRandomSeedsInstanceStart значение NextRandomSeedsIndex != INDEX_NONE ? ISMC->AdditionalRandomSeeds[NextRandomSeedsIndex].StartInstanceIndex : INDEX_NONE
101     Объявляет — FTransform InstanceTransformWS;
102     Если (ISMC->GetInstanceTransform(InstanceIdx, InstanceTransformWS, /*bWorldSpace*/ true))
104       Если (InTransformFunc.IsSet())
106         Записывает в InstanceTransformWS значение InTransformFunc.GetValue()(InstanceTransformWS)
109       Если (InFilterFunc.IsSet())
111         Объявляет — bool bFilterPass = InFilterFunc.GetValue()(StaticMeshBox.TransformBy(InstanceTransformWS));
112         Если (!bFilterPass)
114           Операция — RemappedInstanceIdx--
115           Переходит к следующей итерации — continue;
119       Операция — NumInstances++
122       Вызывает InstancesTransformsWS.Add(InstanceTransformWS)
125       Если (NumCustomDataFloats > 0)
127         Если (ISMC->NumCustomDataFloats > 0)
129           Объявляет — TConstArrayView<float> InstanceCustomData(&ISMC->PerInstanceSMCustomData[InstanceIdx * ISMC->NumCustomDataFloats], ISMC->NumCustomDataFloats);
130           Вызывает InstancesCustomData.Append(InstanceCustomData)
133         Вызывает InstancesCustomData.AddDefaulted(NumCustomDataFloats - ISMC->NumCustomDataFloats)
138 Иначе
138   Если (const UStaticMeshComponent* SMC = Cast<UStaticMeshComponent>(InComponent))
140     Объявляет — FBox StaticMeshBox = SMC->GetStaticMesh() ? SMC->GetStaticMesh()->GetBounds().GetBox() : FBox();
142     Объявляет — FTransform InstanceTransformWS = SMC->GetComponentTransform();
143     Если (InTransformFunc.IsSet())
145       Записывает в InstanceTransformWS значение InTransformFunc.GetValue()(InstanceTransformWS)
148     Если (InFilterFunc.IsSet())
150       Объявляет — bool bFilterPass = InFilterFunc.GetValue()(StaticMeshBox.TransformBy(InstanceTransformWS));
151       Если (!bFilterPass)
153         Завершает вызов без значения
157     Операция — NumInstances++
160     Вызывает InstancesTransformsWS.Add(InstanceTransformWS)
163     Вызывает InstancesCustomData.Append(SMC->GetCustomPrimitiveData().Data)
164     Вызывает InstancesCustomData.AddDefaulted(NumCustomDataFloats - SMC->GetCustomPrimitiveData().Data.Num())
166   Иначе
166     Если (const UInstancedSkinnedMeshComponent* ISKMC = Cast<UInstancedSkinnedMeshComponent>(InComponent))
169       Объявляет — FPrimitiveInstanceId InstanceId;
170       Цикл — for (InstanceId.Id = 0; InstanceId.Id < ISKMC->GetInstanceCount(); InstanceId.Id++)
172         Операция — NumInstances++
175         Объявляет — FTransform InstanceTransformWS;
177         Если (ISKMC->GetInstanceTransform(InstanceId, InstanceTransformWS, /*bWorldSpace*/ true))
179           Если (InTransformFunc.IsSet())
181             Записывает в InstanceTransformWS значение InTransformFunc.GetValue()(InstanceTransformWS)
183           Вызывает InstancesTransformsWS.Add(InstanceTransformWS)
185           Вызывает ISKMC->GetInstanceAnimationIndex(InstanceId, AnimationIndices.AddZeroed_GetRef())
188           Если (NumCustomDataFloats > 0)
190             Объявляет — int32 StartIndex = InstancesCustomData.Num();
191             Вызывает InstancesCustomData.AddDefaulted(NumCustomDataFloats)
193             Если (ISKMC->GetNumCustomDataFloats() > 0)
195               Вызывает ISKMC->GetCustomData(InstanceId, TArrayView<float>(InstancesCustomData.GetData() + StartIndex, NumCustomDataFloats))
202 Объявляет — const uint32 NumInstancesAdded = NumInstances - InitialInstanceCount;
203 Если (bBuildMappingInfo && NumInstancesAdded != 0)
205   Вызывает ComponentsToInstancesMap.Emplace(InComponent, InitialInstanceCount, NumInstancesAdded)
```

<a id="sym-1329031"></a>

## FISMComponentBatcher::InitComponent

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 209 · function

```
void FISMComponentBatcher::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

AST · строки 209–217

```
211 Записывает в ISMComponent->NumCustomDataFloats значение NumCustomDataFloats
212 Вызывает ISMComponent->AddInstances(InstancesTransformsWS, /*bShouldReturnIndices*/false, /*bWorldSpace*/true)
213 Записывает в ISMComponent->PerInstanceSMCustomData значение InstancesCustomData
215 Записывает в ISMComponent->InstancingRandomSeed значение InstancingRandomSeed
216 Записывает в ISMComponent->AdditionalRandomSeeds значение AdditionalRandomSeeds
```

<a id="sym-1329032"></a>

## FISMComponentBatcher::InitComponent

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 219 · function

```
void FISMComponentBatcher::InitComponent(UInstancedSkinnedMeshComponent * ISMComponent) const
```

AST · строки 219–232

```
221 Вызывает ISMComponent->SetNumCustomDataFloats(NumCustomDataFloats)
222 Вызывает ISMComponent->AddInstances(InstancesTransformsWS, AnimationIndices, /*bShouldReturnIndices*/false, /*bWorldSpace*/true)
224 Если (NumCustomDataFloats)
226   Объявляет — FPrimitiveInstanceId InstanceId;
227   Цикл — for (InstanceId.Id = 0; InstanceId.Id < ISMComponent->GetInstanceCount(); InstanceId.Id++)
229     Вызывает ISMComponent->SetCustomData(InstanceId, TArrayView<const float>(&InstancesCustomData[InstanceId.Id], NumCustomDataFloats))
```

<a id="sym-1329033"></a>

## FISMComponentBatcher::ComputeHash

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 234 · function

```
void FISMComponentBatcher::ComputeHash() const
```

AST · строки 234–251

```
236 Объявляет — uint32 CRC = 0;
237 Перебор — for (const FTransform& InstanceTransform : InstancesTransformsWS)
239   Записывает в CRC значение HashCombine(TransformUtilities::GetRoundedTransformCRC32(InstanceTransform), CRC)
242 Объявляет — FArchiveCrc32 Ar(CRC);
243 Объявляет — FISMComponentBatcher& This = *const_cast<FISMComponentBatcher*>(this);
245 Операция — Ar << This.InstancesCustomData
246 Операция — Ar << This.InstancingRandomSeed
247 Операция — Ar << This.AdditionalRandomSeeds
248 Операция — Ar << This.AnimationIndices
250 Записывает в Hash значение Ar.GetCrc()
```

<a id="sym-1329034"></a>

## FISMComponentBatcher::GetComponentsToInstancesMap

Source/Runtime/Engine/Private/ISMPartition/ISMComponentBatcher.cpp, строка 253 · function

```
TArray<FISMComponentBatcher::FComponentToInstancesMapping> FISMComponentBatcher::GetComponentsToInstancesMap()
```

Возвращает результат MoveTemp с аргументами ComponentsToInstancesMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает MoveTemp(ComponentsToInstancesMap)
```

<a id="sym-1329035"></a>

## FISMComponentData::FISMComponentData

Source/Runtime/Engine/Private/ISMPartition/ISMComponentData.cpp, строка 10 · function

```
FISMComponentData::FISMComponentData()
```

Границы Ctags · строки 10–19

```
17 Пустое тело функции.
```

<a id="sym-1329036"></a>

## FISMComponentData::RegisterDelegates

Source/Runtime/Engine/Private/ISMPartition/ISMComponentData.cpp, строка 22 · function

```
void FISMComponentData::RegisterDelegates()
```

AST · строки 22–31

```
24 Если (Component && Component->IsA<UHierarchicalInstancedStaticMeshComponent>())
26   Если (Component->GetStaticMesh())
28     Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().AddRaw(this, &FISMComponentData::HandleComponentMeshBoundsChanged)
```

<a id="sym-1329037"></a>

## FISMComponentData::UnregisterDelegates

Source/Runtime/Engine/Private/ISMPartition/ISMComponentData.cpp, строка 33 · function

```
void FISMComponentData::UnregisterDelegates()
```

AST · строки 33–42

```
35 Если (Component && Component->IsA<UHierarchicalInstancedStaticMeshComponent>())
37   Если (Component->GetStaticMesh())
39     Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().RemoveAll(this)
```

<a id="sym-1329038"></a>

## FISMComponentData::HandleComponentMeshBoundsChanged

Source/Runtime/Engine/Private/ISMPartition/ISMComponentData.cpp, строка 44 · function

```
void FISMComponentData::HandleComponentMeshBoundsChanged(const FBoxSphereBounds & NewBounds)
```

AST · строки 44–51

```
46 Вызывает check(Component)
47 Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(Component))
49   Вызывает HISMComponent->BuildTreeIfOutdated(true, false)
```

<a id="sym-1329039"></a>

## FISMComponentDescriptorBase::FISMComponentDescriptorBase

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 24 · function

```
FISMComponentDescriptorBase::FISMComponentDescriptorBase()
```

AST · строки 24–28

```
27 Вызывает InitFrom(UHierarchicalInstancedStaticMeshComponent::StaticClass()->GetDefaultObject<UHierarchicalInstancedStaticMeshComponent>())
```

<a id="sym-1329040"></a>

## FISMComponentDescriptorBase::FISMComponentDescriptorBase

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 30 · function

```
FISMComponentDescriptorBase::FISMComponentDescriptorBase(ENoInit)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1329041"></a>

## FISMComponentDescriptorBase::FISMComponentDescriptorBase

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 31 · prototype

```
FISMComponentDescriptorBase::FISMComponentDescriptorBase(const FISMComponentDescriptorBase &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1329042"></a>

## FISMComponentDescriptorBase::~FISMComponentDescriptorBase

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 32 · prototype

```
FISMComponentDescriptorBase::~FISMComponentDescriptorBase()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1329043"></a>

## FISMComponentDescriptor::FISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 34 · function

```
FISMComponentDescriptor::FISMComponentDescriptor()
```

AST · строки 34–39

```
35 Инициализирует — : FISMComponentDescriptorBase(NoInit)
38 Вызывает InitFrom(UHierarchicalInstancedStaticMeshComponent::StaticClass()->GetDefaultObject<UHierarchicalInstancedStaticMeshComponent>())
```

<a id="sym-1329044"></a>

## FISMComponentDescriptor::FISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 41 · function

```
FISMComponentDescriptor::FISMComponentDescriptor(const FSoftISMComponentDescriptor & Other)
```

AST · строки 41–49

```
42 Инициализирует — : FISMComponentDescriptorBase(Other)
44 Записывает в StaticMesh значение Other.StaticMesh.LoadSynchronous()
45 Вызывает Algo::Transform(Other.OverrideMaterials, OverrideMaterials, [](TSoftObjectPtr<UMaterialInterface> Material) { return Material.LoadSynchronous(); })
46 Записывает в OverlayMaterial значение Other.OverlayMaterial.LoadSynchronous()
47 Вызывает Algo::Transform(Other.RuntimeVirtualTextures, RuntimeVirtualTextures, [](TSoftObjectPtr<URuntimeVirtualTexture> RVT) { return RVT.LoadSynchronous(); })
48 Записывает в Hash значение Other.Hash
```

<a id="sym-1329045"></a>

## FISMComponentDescriptor::FISMComponentDescriptor::__anonc1a5a6a50102

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 45 · function

```
FISMComponentDescriptor::FISMComponentDescriptor::__anonc1a5a6a50102(TSoftObjectPtr<UMaterialInterface> Material)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает Material.LoadSynchronous()
```

<a id="sym-1329046"></a>

## FISMComponentDescriptor::FISMComponentDescriptor::__anonc1a5a6a50202

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 47 · function

```
FISMComponentDescriptor::FISMComponentDescriptor::__anonc1a5a6a50202(TSoftObjectPtr<URuntimeVirtualTexture> RVT)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает RVT.LoadSynchronous()
```

<a id="sym-1329047"></a>

## FISMComponentDescriptor::FISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 51 · prototype

```
FISMComponentDescriptor::FISMComponentDescriptor(const FISMComponentDescriptor &)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1329048"></a>

## FISMComponentDescriptor::~FISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 52 · prototype

```
FISMComponentDescriptor::~FISMComponentDescriptor()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1329049"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 54 · function

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor()
```

AST · строки 54–59

```
55 Инициализирует — : FISMComponentDescriptorBase(NoInit)
58 Вызывает InitFrom(UHierarchicalInstancedStaticMeshComponent::StaticClass()->GetDefaultObject<UHierarchicalInstancedStaticMeshComponent>())
```

<a id="sym-1329050"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 61 · function

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor(const FISMComponentDescriptor & Other)
```

AST · строки 61–69

```
62 Инициализирует — : FISMComponentDescriptorBase(Other)
64 Записывает в StaticMesh значение Other.StaticMesh
65 Вызывает Algo::Transform(Other.OverrideMaterials, OverrideMaterials, [](TObjectPtr<UMaterialInterface> Material) { return Material; })
66 Записывает в OverlayMaterial значение Other.OverlayMaterial
67 Вызывает Algo::Transform(Other.RuntimeVirtualTextures, RuntimeVirtualTextures, [](TObjectPtr<URuntimeVirtualTexture> RVT) { return RVT; })
68 Записывает в Hash значение Other.Hash
```

<a id="sym-1329051"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor::__anonc1a5a6a50302

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 65 · function

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor::__anonc1a5a6a50302(TObjectPtr<UMaterialInterface> Material)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает Material
```

<a id="sym-1329052"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor::__anonc1a5a6a50402

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 67 · function

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor::__anonc1a5a6a50402(TObjectPtr<URuntimeVirtualTexture> RVT)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает RVT
```

<a id="sym-1329053"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 71 · prototype

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor(const FSoftISMComponentDescriptor & Other)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1329054"></a>

## FSoftISMComponentDescriptor::~FSoftISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 72 · prototype

```
FSoftISMComponentDescriptor::~FSoftISMComponentDescriptor()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1329055"></a>

## FISMComponentDescriptor::CreateFrom

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 74 · function

```
FISMComponentDescriptor FISMComponentDescriptor::CreateFrom(const TSubclassOf<UStaticMeshComponent> & From)
```

AST · строки 74–82

```
76 Объявляет — FISMComponentDescriptor ComponentDescriptor;
78 Вызывает ComponentDescriptor.InitFrom(From->GetDefaultObject<UStaticMeshComponent>())
79 Вызывает ComponentDescriptor.ComputeHash()
81 Возвращает ComponentDescriptor
```

<a id="sym-1329056"></a>

## FISMComponentDescriptorBase::InitFrom

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 84 · function

```
void FISMComponentDescriptorBase::InitFrom(const UStaticMeshComponent * Template,bool bInitBodyInstance)
```

AST · строки 84–188

```
86 Вызывает check(Template)
87 Записывает в bEnableDiscardOnLoad значение false
90 Если (Template->IsA(UInstancedStaticMeshComponent::StaticClass()))
92   Записывает в ComponentClass значение Template->GetClass()
95 Записывает в Mobility значение Template->Mobility
96 Записывает в VirtualTextureRenderPassType значение Template->VirtualTextureRenderPassType
97 Записывает в LightmapType значение Template->GetLightmapType()
98 Записывает в LightingChannels значение Template->LightingChannels
99 Записывает в RayTracingGroupId значение Template->RayTracingGroupId
100 Записывает в RayTracingGroupCullingPriority значение Template->RayTracingGroupCullingPriority
101 Записывает в bHasCustomNavigableGeometry значение Template->bHasCustomNavigableGeometry
102 Записывает в CustomDepthStencilWriteMask значение Template->CustomDepthStencilWriteMask
103 Записывает в VirtualTextureCullMips значение Template->VirtualTextureCullMips
104 Записывает в TranslucencySortPriority значение Template->TranslucencySortPriority
105 Записывает в OverriddenLightMapRes значение Template->OverriddenLightMapRes
106 Записывает в CustomDepthStencilValue значение Template->CustomDepthStencilValue
107 Записывает в bCastShadow значение Template->CastShadow
108 Записывает в bEmissiveLightSource значение Template->bEmissiveLightSource
109 Записывает в bAffectDynamicIndirectLighting значение Template->bAffectDynamicIndirectLighting
110 Записывает в bAffectDynamicIndirectLightingWhileHidden значение Template->bAffectIndirectLightingWhileHidden
111 Записывает в bAffectDistanceFieldLighting значение Template->bAffectDistanceFieldLighting
112 Записывает в bCastDynamicShadow значение Template->bCastDynamicShadow
113 Записывает в bCastStaticShadow значение Template->bCastStaticShadow
114 Записывает в bCastVolumetricTranslucentShadow значение Template->bCastVolumetricTranslucentShadow
115 Записывает в bCastContactShadow значение Template->bCastContactShadow
116 Записывает в bSelfShadowOnly значение Template->bSelfShadowOnly
117 Записывает в bCastFarShadow значение Template->bCastFarShadow
118 Записывает в bCastInsetShadow значение Template->bCastInsetShadow
119 Записывает в bCastCinematicShadow значение Template->bCastCinematicShadow
120 Записывает в bCastHiddenShadow значение Template->bCastHiddenShadow
121 Записывает в bCastShadowAsTwoSided значение Template->bCastShadowAsTwoSided
122 Записывает в bReceivesDecals значение Template->bReceivesDecals
123 Записывает в bOverrideLightMapRes значение Template->bOverrideLightMapRes
124 Записывает в bUseAsOccluder значение Template->bUseAsOccluder
125 Записывает в bRenderCustomDepth значение Template->bRenderCustomDepth
126 Записывает в bHiddenInGame значение Template->bHiddenInGame
127 Записывает в bIsEditorOnly значение Template->bIsEditorOnly
128 Записывает в bVisible значение Template->GetVisibleFlag()
129 Записывает в bSelectable значение Template->bSelectable
130 Записывает в bHasPerInstanceHitProxies значение Template->bHasPerInstanceHitProxies
131 Записывает в bVisibleInRayTracing значение Template->bVisibleInRayTracing
132 Записывает в bVisibleInReflections значение Template->bVisibleInReflections
133 Записывает в bRenderInMainPass значение Template->bRenderInMainPass
134 Записывает в bRenderInDepthPass значение Template->bRenderInDepthPass
135 Записывает в bEvaluateWorldPositionOffset значение Template->bEvaluateWorldPositionOffset
136 Записывает в WorldPositionOffsetDisableDistance значение Template->WorldPositionOffsetDisableDistance
137 Записывает в NanitePixelProgrammableDistance значение Template->NanitePixelProgrammableDistance
138 Записывает в ShadowCacheInvalidationBehavior значение Template->ShadowCacheInvalidationBehavior
139 Записывает в DetailMode значение Template->DetailMode
141 Объявляет — const bool bIsLocalToWorldDeterminantNegative = Template->GetRenderMatrix().Determinant() < 0;
142 Записывает в bReverseCulling значение Template->bReverseCulling != bIsLocalToWorldDeterminantNegative
143 Записывает в bUseDefaultCollision значение Template->bUseDefaultCollision
144 Записывает в bGenerateOverlapEvents значение Template->GetGenerateOverlapEvents()
145 Записывает в bOverrideNavigationExport значение Template->bOverrideNavigationExport
146 Записывает в bForceNavigationObstacle значение Template->bForceNavigationObstacle
147 Записывает в bFillCollisionUnderneathForNavmesh значение Template->bFillCollisionUnderneathForNavmesh
148 Записывает в bRasterizeAsFilledConvexVolume значение Template->bRasterizeAsFilledConvexVolume
150 Если (GISMComponentDescriptorCopiesCanEverAffectNavigation)
152   Записывает в bCanEverAffectNavigation значение Template->CanEverAffectNavigation()
155 Ветка препроцессора — #if WITH_EDITORONLY_DATA
156   Записывает в HLODBatchingPolicy значение Template->HLODBatchingPolicy
157   Записывает в bIncludeInHLOD значение Template->bEnableAutoLODGeneration
158   Записывает в bConsiderForActorPlacementWhenHidden значение Template->bConsiderForActorPlacementWhenHidden
161 Если (const UInstancedStaticMeshComponent* ISMTemplate = Cast<UInstancedStaticMeshComponent>(Template))
163   Записывает в InstanceMinDrawDistance значение ISMTemplate->InstanceMinDrawDistance
164   Записывает в InstanceStartCullDistance значение ISMTemplate->InstanceStartCullDistance
165   Записывает в InstanceEndCullDistance значение ISMTemplate->InstanceEndCullDistance
166   Записывает в bUseGpuLodSelection значение ISMTemplate->bUseGpuLodSelection
169   Если (const UHierarchicalInstancedStaticMeshComponent* HISMTemplate = Cast<UHierarchicalInstancedStaticMeshComponent>(Template))
171     Записывает в bEnableDensityScaling значение HISMTemplate->bEnableDensityScaling
172     Записывает в InstanceLODDistanceScale значение HISMTemplate->InstanceLODDistanceScale
176 Если (bInitBodyInstance)
179   Если (Template->BodyInstance.BodySetup.Get() == nullptr)
181     Вызывает BodyInstance.CopyBodyInstancePropertiesFrom(&Template->BodyInstance)
183   Иначе
185     Вызывает BodyInstance.CopyRuntimeBodyInstancePropertiesFrom(&Template->BodyInstance)
```

<a id="sym-1329057"></a>

## FISMComponentDescriptor::InitFrom

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 190 · function

```
void FISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Template,bool bInitBodyInstance)
```

AST · строки 190–199

```
192 Записывает в StaticMesh значение Template->GetStaticMesh()
193 Записывает в StaticMeshComponent значение Template
194 Записывает в OverrideMaterials значение Template->OverrideMaterials
195 Записывает в OverlayMaterial значение Template->OverlayMaterial
196 Записывает в RuntimeVirtualTextures значение Template->RuntimeVirtualTextures
198 Вызывает Super::InitFrom(Template, bInitBodyInstance)
```

<a id="sym-1329058"></a>

## FSoftISMComponentDescriptor::InitFrom

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 201 · function

```
void FSoftISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Template,bool bInitBodyInstance)
```

AST · строки 201–209

```
203 Записывает в StaticMesh значение Template->GetStaticMesh()
204 Вызывает Algo::Transform(Template->OverrideMaterials, OverrideMaterials, [](TObjectPtr<UMaterialInterface> Material) { return Material; })
205 Записывает в OverlayMaterial значение Template->OverlayMaterial
206 Вызывает Algo::Transform(Template->RuntimeVirtualTextures, RuntimeVirtualTextures, [](TObjectPtr<URuntimeVirtualTexture> RVT) { return RVT; })
208 Вызывает Super::InitFrom(Template, bInitBodyInstance)
```

<a id="sym-1329059"></a>

## FSoftISMComponentDescriptor::InitFrom::__anonc1a5a6a50502

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 204 · function

```
FSoftISMComponentDescriptor::InitFrom::__anonc1a5a6a50502(TObjectPtr<UMaterialInterface> Material)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает Material
```

<a id="sym-1329060"></a>

## FSoftISMComponentDescriptor::InitFrom::__anonc1a5a6a50602

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 206 · function

```
FSoftISMComponentDescriptor::InitFrom::__anonc1a5a6a50602(TObjectPtr<URuntimeVirtualTexture> RVT)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Возвращает RVT
```

<a id="sym-1329061"></a>

## FISMComponentDescriptorBase::PostLoadFixup

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 211 · function

```
void FISMComponentDescriptorBase::PostLoadFixup(UObject * Loader)
```

AST · строки 211–217

```
213 Вызывает check(Loader)
216 Вызывает BodyInstance.FixupData(Loader)
```

<a id="sym-1329062"></a>

## FISMComponentDescriptorBase::DuplicateMaterialInterface

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 219 · function

```
UMaterialInterface * FISMComponentDescriptorBase::DuplicateMaterialInterface(const UMaterialInterface & InMaterialInterface,UObject & NewOuter)
```

AST · строки 219–225

```
222 Объявляет — const FName BaseName = FName(InMaterialInterface.GetFName(), 0);
223 Объявляет — const FName NewName = MakeUniqueObjectName(&NewOuter, UMaterialInterface::StaticClass(), BaseName);
224 Возвращает DuplicateObject<UMaterialInterface>(&InMaterialInterface, &NewOuter, NewName)
```

<a id="sym-1329063"></a>

## FISMComponentDescriptorBase::operator !=

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 227 · function

```
bool FISMComponentDescriptorBase::operator !=(const FISMComponentDescriptorBase & Other) const
```

AST · строки 227–230

```
229 Возвращает !(*this == Other)
```

<a id="sym-1329064"></a>

## FISMComponentDescriptor::operator !=

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 232 · function

```
bool FISMComponentDescriptor::operator !=(const FISMComponentDescriptor & Other) const
```

AST · строки 232–235

```
234 Возвращает !(*this == Other)
```

<a id="sym-1329065"></a>

## FSoftISMComponentDescriptor::operator !=

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 237 · function

```
bool FSoftISMComponentDescriptor::operator !=(const FSoftISMComponentDescriptor & Other) const
```

AST · строки 237–240

```
239 Возвращает !(*this == Other)
```

<a id="sym-1329066"></a>

## FISMComponentDescriptorBase::operator ==

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 242 · function

```
bool FISMComponentDescriptorBase::operator ==(const FISMComponentDescriptorBase & Other) const
```

AST с фрагментами · строки 242–312

```
244 Возвращает ComponentClass == Other.ComponentClass && Mobility == Other.Mobility && VirtualTextureRenderPassType == Other.VirtualTextureRenderPassType && LightmapType == Other.LightmapType && GetLightingChannelMaskForStruct(LightingChannels) == GetLightingChannelMaskForStruct(Other.LightingChannels) && RayTracingGroupId == Other.RayTracingGroupId && RayTracingGroupCullingPriority == Other.RayTracingGroupCullingPriority && bHasCustomNavigableGeometry == Other.bHasCustomNavigableGeometry && CustomDepthStencilWriteMask == Other.CustomDepthStencilWriteMask && InstanceMinDrawDistance == Other.InstanceMinDrawDistance && InstanceStartCullDistance == Other.InstanceStartCullDistance && InstanceEndCullDistance == Other.InstanceEndCullDistance && VirtualTextureCullMips == Other.VirtualTextureCullMips && TranslucencySortPriority == Other.TranslucencySortPriority && OverriddenLightMapRes == Other.OverriddenLightMapRes && CustomDepthStencilValue == Other.CustomDepthStencilValue && bCastShadow == Other.bCastShadow && bEmissiveLightSource == Other.bEmissiveLightSource && bAffectDynamicIndirectLighting == Other.bAffectDynamicIndirectLighting && bAffectDynamicIndirectLightingWhileHidden == Other.bAffectDynamicIndirectLightingWhileHidden && bAffectDistanceFieldLighting == Other.bAffectDistanceFieldLighting && bCastDynamicShadow == Other.bCastDynamicShadow && bCastStaticShadow == Other.bCastStaticShadow && bCastVolumetricTranslucentShadow == Other.bCastVolumetricTranslucentShadow && bCastContactShadow == Other.bCastContactShadow && bSelfShadowOnly == Other.bSelfShadowOnly && bCastFarShadow == Other.bCastFarShadow && bCastInsetShadow == Other.bCastInsetShadow && bCastCinematicShadow == Other.bCastCinematicShadow && bCastHiddenShadow == Other.bCastHiddenShadow && bCastShadowAsTwoSided == Other.bCastShadowAsTwoSided && bReceivesDecals == Other.bReceivesDecals && bOverrideLightMapRes == Other.bOverrideLightMapRes && bUseAsOccluder == Other.bUseAsOccluder && bRenderCustomDepth == Other.bRenderCustomDepth && bEnableDiscardOnLoad == Other.bEnableDiscardOnLoad && bHiddenInGame == Other.bHiddenInGame && bIsEditorOnly == Other.bIsEditorOnly && bVisible == Other.bVisible && bVisibleInRayTracing == Other.bVisibleInRayTracing && bVisibleInReflections == Other.bVisibleInReflections && bRenderInMainPass == Other.bRenderInMainPass && bRenderInDepthPass == Other.bRenderInDepthPass && bSelectable == Other.bSelectable && bHasPerInstanceHitProxies == Other.bHasPerInstanceHitProxies && bEvaluateWorldPositionOffset == Other.bEvaluateWorldPositionOffset && bReverseCulling == Other.bReverseCulling && bUseGpuLodSelection == Other.bUseGpuLodSelection && bUseDefaultCollision == Other.bUseDefaultCollision && bGenerateOverlapEvents == Other.bGenerateOverlapEvents && bOverrideNavigationExport == Other.bOverrideNavigationExport && bForceNavigationObstacle == Other.bForceNavigationObstacle && bCanEverAffectNavigation == Other.bCanEverAffectNavigation && bFillCollisionUnderneathForNavmesh == Other.bFillCollisionUnderneathForNavmesh && bRasterizeAsFilledConvexVolume == Other.bRasterizeAsFilledConvexVolume && WorldPositionOffsetDisableDistance == Other.WorldPositionOffsetDisableDistance && NanitePixelProgrammableDistance == Other.NanitePixelProgrammableDistance && ShadowCacheInvalidationBehavior == Other.ShadowCacheInvalidationBehavior && DetailMode == Other.DetailMode && #if WITH_EDITORONLY_DATA HLODBatchingPolicy == Other.HLODBatchingPolicy && bIncludeInHLOD == Other.bIncludeInHLOD && bConsiderForActorPlacementWhenHidden == Other.bConsiderForActorPlacementWhenHidden && #endif // WITH_EDITORONLY_DATA BodyInstance.GetCollisionEnabled() == Other.BodyInstance.GetCollisionEnabled() && BodyInstance.GetCollisionResponse() == Other.BodyInstance.GetCollisionResponse() && BodyInstance.DoesUseCollisionProfile() == Other.BodyInstance.DoesUseCollisionProfile() && (!BodyInstance.DoesUseCollisionProfile() || (BodyInstance.GetCollisionProfileName() == Other.BodyInstance.GetCollisionProfileName()))
```

<a id="sym-1329067"></a>

## FISMComponentDescriptor::operator ==

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 314 · function

```
bool FISMComponentDescriptor::operator ==(const FISMComponentDescriptor & Other) const
```

AST · строки 314–323

```
316 Возвращает (Hash == 0 || Other.Hash == 0 || Hash == Other.Hash) && // Check hash first, other checks are in case of Hash collision StaticMesh == Other.StaticMesh && OverrideMaterials == Other.OverrideMaterials && OverlayMaterial == Other.OverlayMaterial && RuntimeVirtualTextures == Other.RuntimeVirtualTextures && LocalTransform.Equals(Other.LocalTransform) && Super::operator==(Other)
```

<a id="sym-1329068"></a>

## FSoftISMComponentDescriptor::operator ==

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 325 · function

```
bool FSoftISMComponentDescriptor::operator ==(const FSoftISMComponentDescriptor & Other) const
```

AST · строки 325–333

```
327 Возвращает (Hash == 0 || Other.Hash == 0 || Hash == Other.Hash) && // Check hash first, other checks are in case of Hash collision StaticMesh == Other.StaticMesh && OverrideMaterials == Other.OverrideMaterials && OverlayMaterial == Other.OverlayMaterial && RuntimeVirtualTextures == Other.RuntimeVirtualTextures && Super::operator==(Other)
```

<a id="sym-1329069"></a>

## FISMComponentDescriptorBase::ComputeHash

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 335 · function

```
uint32 FISMComponentDescriptorBase::ComputeHash() const
```

AST · строки 335–344

```
337 Объявляет — FArchiveCrc32 CrcArchive;
339 Записывает в Hash значение 0
340 Операция — CrcArchive << *this
341 Записывает в Hash значение CrcArchive.GetCrc()
343 Возвращает Hash
```

<a id="sym-1329070"></a>

## FISMComponentDescriptor::ComputeHash

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 346 · function

```
uint32 FISMComponentDescriptor::ComputeHash() const
```

AST · строки 346–360

```
348 Вызывает Super::ComputeHash()
350 Объявляет — FISMComponentDescriptor& MutableSelf = *const_cast<FISMComponentDescriptor*>(this);
351 Объявляет — FArchiveCrc32 CrcArchive(Hash);
352 Операция — CrcArchive << MutableSelf.StaticMesh
353 Операция — CrcArchive << MutableSelf.OverrideMaterials
354 Операция — CrcArchive << MutableSelf.OverlayMaterial
355 Операция — CrcArchive << MutableSelf.RuntimeVirtualTextures
356 Операция — CrcArchive << MutableSelf.LocalTransform
357 Записывает в Hash значение CrcArchive.GetCrc()
359 Возвращает Hash
```

<a id="sym-1329071"></a>

## FSoftISMComponentDescriptor::ComputeHash

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 362 · function

```
uint32 FSoftISMComponentDescriptor::ComputeHash() const
```

AST · строки 362–375

```
364 Вызывает Super::ComputeHash()
366 Объявляет — FSoftISMComponentDescriptor& MutableSelf = *const_cast<FSoftISMComponentDescriptor*>(this);
367 Объявляет — FArchiveCrc32 CrcArchive(Hash);
368 Операция — CrcArchive << MutableSelf.StaticMesh
369 Операция — CrcArchive << MutableSelf.OverrideMaterials
370 Операция — CrcArchive << MutableSelf.OverlayMaterial
371 Операция — CrcArchive << MutableSelf.RuntimeVirtualTextures
372 Записывает в Hash значение CrcArchive.GetCrc()
374 Возвращает Hash
```

<a id="sym-1329072"></a>

## FISMComponentDescriptorBase::CreateComponent

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 377 · function

```
UInstancedStaticMeshComponent * FISMComponentDescriptorBase::CreateComponent(UObject * Outer,FName Name,EObjectFlags ObjectFlags) const
```

AST · строки 377–384

```
379 Объявляет — UInstancedStaticMeshComponent* ISMComponent = NewObject<UInstancedStaticMeshComponent>(Outer, ComponentClass, Name, ObjectFlags);
381 Вызывает InitComponent(ISMComponent)
383 Возвращает ISMComponent
```

<a id="sym-1329073"></a>

## FISMComponentDescriptorBase::InitComponent

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 386 · function

```
void FISMComponentDescriptorBase::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

AST · строки 386–463

```
388 Записывает в ISMComponent->Mobility значение Mobility
389 Записывает в ISMComponent->VirtualTextureRenderPassType значение VirtualTextureRenderPassType
390 Вызывает ISMComponent->SetLightmapType(LightmapType)
391 Записывает в ISMComponent->LightingChannels значение LightingChannels
392 Записывает в ISMComponent->RayTracingGroupId значение RayTracingGroupId
393 Записывает в ISMComponent->RayTracingGroupCullingPriority значение RayTracingGroupCullingPriority
394 Записывает в ISMComponent->bHasCustomNavigableGeometry значение bHasCustomNavigableGeometry
395 Записывает в ISMComponent->CustomDepthStencilWriteMask значение CustomDepthStencilWriteMask
396 Вызывает ISMComponent->BodyInstance.CopyBodyInstancePropertiesFrom(&BodyInstance)
397 Записывает в ISMComponent->InstanceMinDrawDistance значение InstanceMinDrawDistance
398 Записывает в ISMComponent->InstanceStartCullDistance значение InstanceStartCullDistance
399 Записывает в ISMComponent->InstanceEndCullDistance значение InstanceEndCullDistance
400 Записывает в ISMComponent->VirtualTextureCullMips значение VirtualTextureCullMips
401 Записывает в ISMComponent->TranslucencySortPriority значение TranslucencySortPriority
402 Записывает в ISMComponent->OverriddenLightMapRes значение OverriddenLightMapRes
403 Записывает в ISMComponent->CustomDepthStencilValue значение CustomDepthStencilValue
404 Записывает в ISMComponent->CastShadow значение bCastShadow
405 Записывает в ISMComponent->bEmissiveLightSource значение bEmissiveLightSource
406 Записывает в ISMComponent->bAffectDynamicIndirectLighting значение bAffectDynamicIndirectLighting
407 Записывает в ISMComponent->bAffectIndirectLightingWhileHidden значение bAffectDynamicIndirectLightingWhileHidden
408 Записывает в ISMComponent->bAffectDistanceFieldLighting значение bAffectDistanceFieldLighting
409 Записывает в ISMComponent->bCastDynamicShadow значение bCastDynamicShadow
410 Записывает в ISMComponent->bCastStaticShadow значение bCastStaticShadow
411 Записывает в ISMComponent->bCastVolumetricTranslucentShadow значение bCastVolumetricTranslucentShadow
412 Записывает в ISMComponent->bCastContactShadow значение bCastContactShadow
413 Записывает в ISMComponent->bSelfShadowOnly значение bSelfShadowOnly
414 Записывает в ISMComponent->bCastFarShadow значение bCastFarShadow
415 Записывает в ISMComponent->bCastInsetShadow значение bCastInsetShadow
416 Записывает в ISMComponent->bCastCinematicShadow значение bCastCinematicShadow
417 Записывает в ISMComponent->bCastHiddenShadow значение bCastHiddenShadow
418 Записывает в ISMComponent->bCastShadowAsTwoSided значение bCastShadowAsTwoSided
419 Записывает в ISMComponent->bReceivesDecals значение bReceivesDecals
420 Записывает в ISMComponent->bOverrideLightMapRes значение bOverrideLightMapRes
421 Записывает в ISMComponent->bUseAsOccluder значение bUseAsOccluder
422 Записывает в ISMComponent->bRenderCustomDepth значение bRenderCustomDepth
423 Записывает в ISMComponent->bHiddenInGame значение bHiddenInGame
424 Записывает в ISMComponent->bIsEditorOnly значение bIsEditorOnly
425 Записывает в ISMComponent->bRenderInMainPass значение bRenderInMainPass
426 Записывает в ISMComponent->bRenderInDepthPass значение bRenderInDepthPass
427 Вызывает ISMComponent->SetVisibleFlag(bVisible)
428 Записывает в ISMComponent->bVisibleInRayTracing значение bVisibleInRayTracing
429 Записывает в ISMComponent->bVisibleInReflections значение bVisibleInReflections
430 Записывает в ISMComponent->bSelectable значение bSelectable
431 Записывает в ISMComponent->bHasPerInstanceHitProxies значение bHasPerInstanceHitProxies
432 Записывает в ISMComponent->bEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
433 Записывает в ISMComponent->bReverseCulling значение bReverseCulling
434 Записывает в ISMComponent->bUseGpuLodSelection значение bUseGpuLodSelection
435 Записывает в ISMComponent->bUseDefaultCollision значение bUseDefaultCollision
436 Вызывает ISMComponent->SetGenerateOverlapEvents(bGenerateOverlapEvents)
437 Записывает в ISMComponent->bOverrideNavigationExport значение bOverrideNavigationExport
438 Записывает в ISMComponent->bForceNavigationObstacle значение bForceNavigationObstacle
439 Записывает в ISMComponent->bFillCollisionUnderneathForNavmesh значение bFillCollisionUnderneathForNavmesh
440 Записывает в ISMComponent->bRasterizeAsFilledConvexVolume значение bRasterizeAsFilledConvexVolume
441 Записывает в ISMComponent->WorldPositionOffsetDisableDistance значение WorldPositionOffsetDisableDistance
442 Записывает в ISMComponent->NanitePixelProgrammableDistance значение NanitePixelProgrammableDistance
443 Записывает в ISMComponent->ShadowCacheInvalidationBehavior значение ShadowCacheInvalidationBehavior
444 Записывает в ISMComponent->DetailMode значение DetailMode
446 Если (GISMComponentDescriptorCopiesCanEverAffectNavigation)
448   Вызывает ISMComponent->SetCanEverAffectNavigation(bCanEverAffectNavigation)
451 Ветка препроцессора — #if WITH_EDITORONLY_DATA
452   Записывает в ISMComponent->HLODBatchingPolicy значение HLODBatchingPolicy
453   Записывает в ISMComponent->bEnableAutoLODGeneration значение bIncludeInHLOD
454   Записывает в ISMComponent->bConsiderForActorPlacementWhenHidden значение bConsiderForActorPlacementWhenHidden
458 Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(ISMComponent))
460   Записывает в HISMComponent->bEnableDensityScaling значение bEnableDensityScaling
461   Записывает в HISMComponent->InstanceLODDistanceScale значение InstanceLODDistanceScale
```

<a id="sym-1329074"></a>

## FISMComponentDescriptor::InitComponent

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 465 · function

```
void FISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

AST · строки 465–506

```
467 Вызывает ISMComponent->SetStaticMesh(StaticMesh)
469 Объявляет — auto GetMaterial = [ISMComponent](UMaterialInterface* MaterialInterface) { if (MaterialInterface && !MaterialInterface->IsAsset()) { // If the material is equivalent to its parent, just take a reference to its parent rather than making another redundant object if (UMaterialInstance* Instance = Cast<UMaterialInstance>(MaterialInterface); Instance && Instance->IsRedundant()) { MaterialInterface = Instance->Parent; } else { // As override materials are normally outered to their owner component, we need to duplicate them here to make sure we don't create
				// references to actors in other levels (for packed level instances or HLOD actors).
				MaterialInterface = DuplicateMaterialInterface(*MaterialInterface, *ISMComponent);

				// If the MID we just duplicated has a nanite override that's also not an asset, duplicate that too UMaterialInstanceDynamic* OverrideMID = Cast<UMaterialInstanceDynamic>(MaterialInterface); UMaterialInterface* NaniteOverride = OverrideMID ? OverrideMID->GetNaniteOverride() : nullptr; if (NaniteOverride && !NaniteOverride->IsAsset()) { OverrideMID->SetNaniteOverride(DuplicateMaterialInterface(*NaniteOverride, *ISMComponent)); } } } return MaterialInterface; };
497 Вызывает ISMComponent->OverrideMaterials.Empty(OverrideMaterials.Num())
498 Перебор — for (UMaterialInterface* OverrideMaterial : OverrideMaterials)
500   Вызывает ISMComponent->OverrideMaterials.Add(GetMaterial(OverrideMaterial))
502 Записывает в ISMComponent->OverlayMaterial значение GetMaterial(OverlayMaterial)
503 Записывает в ISMComponent->RuntimeVirtualTextures значение RuntimeVirtualTextures
505 Вызывает Super::InitComponent(ISMComponent)
```

<a id="sym-1329075"></a>

## FISMComponentDescriptor::InitComponent::__anonc1a5a6a50702

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 470 · function

```
FISMComponentDescriptor::InitComponent::__anonc1a5a6a50702(UMaterialInterface* MaterialInterface)
```

Лямбда AST · строки 470–495

```
469 Захват лямбды — [ISMComponent]
471 Если (MaterialInterface && !MaterialInterface->IsAsset())
474   Если (UMaterialInstance* Instance = Cast<UMaterialInstance>(MaterialInterface); Instance && Instance->IsRedundant())
476     Записывает в MaterialInterface значение Instance->Parent
478   Иначе
482     Записывает в MaterialInterface значение DuplicateMaterialInterface(*MaterialInterface, *ISMComponent)
485     Объявляет — UMaterialInstanceDynamic* OverrideMID = Cast<UMaterialInstanceDynamic>(MaterialInterface);
486     Объявляет — UMaterialInterface* NaniteOverride = OverrideMID ? OverrideMID->GetNaniteOverride() : nullptr;
487     Если (NaniteOverride && !NaniteOverride->IsAsset())
489       Вызывает OverrideMID->SetNaniteOverride(DuplicateMaterialInterface(*NaniteOverride, *ISMComponent))
494 Возвращает MaterialInterface
```

<a id="sym-1329076"></a>

## FSoftISMComponentDescriptor::InitComponent

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 508 · function

```
void FSoftISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

AST · строки 508–558

```
510 Вызывает ISMComponent->SetStaticMesh(StaticMesh.LoadSynchronous())
512 Объявляет — auto GetMaterial = [ISMComponent](const TSoftObjectPtr<UMaterialInterface>& MaterialInterfacePtr) { UMaterialInterface* MaterialInterface = MaterialInterfacePtr.LoadSynchronous(); if (MaterialInterface && !MaterialInterface->IsAsset()) { // If the material is equivalent to its parent, just take a reference to its parent rather than making another redundant object if (UMaterialInstance* Instance = Cast<UMaterialInstance>(MaterialInterface); Instance && Instance->IsRedundant()) { MaterialInterface = Instance->Parent; } else { // As override materials are normally outered to their owner component, we need to duplicate them here to make sure we don't create
				// references to actors in other levels (for packed level instances or HLOD actors).
				MaterialInterface = DuplicateMaterialInterface(*MaterialInterface, *ISMComponent);

				// If the MID we just duplicated has a nanite override that's also not an asset, duplicate that too UMaterialInstanceDynamic* OverrideMID = Cast<UMaterialInstanceDynamic>(MaterialInterface); UMaterialInterface* NaniteOverride = OverrideMID ? OverrideMID->GetNaniteOverride() : nullptr; if (NaniteOverride && !NaniteOverride->IsAsset()) { OverrideMID->SetNaniteOverride(DuplicateMaterialInterface(*NaniteOverride, *ISMComponent)); } } } return MaterialInterface; };
541 Вызывает ISMComponent->OverrideMaterials.Empty(OverrideMaterials.Num())
542 Перебор — for (const TSoftObjectPtr<UMaterialInterface>& OverrideMaterialPtr : OverrideMaterials)
544   Вызывает ISMComponent->OverrideMaterials.Add(GetMaterial(OverrideMaterialPtr))
546 Записывает в ISMComponent->OverlayMaterial значение GetMaterial(OverlayMaterial)
548 Вызывает ISMComponent->RuntimeVirtualTextures.Empty(RuntimeVirtualTextures.Num())
549 Перебор — for (const TSoftObjectPtr<URuntimeVirtualTexture>& RuntimeVirtualTexturePtr : RuntimeVirtualTextures)
551   Если (URuntimeVirtualTexture* RuntimeVirtualTexture = RuntimeVirtualTexturePtr.LoadSynchronous())
553     Вызывает ISMComponent->RuntimeVirtualTextures.Add(RuntimeVirtualTexture)
557 Вызывает Super::InitComponent(ISMComponent)
```

<a id="sym-1329077"></a>

## FSoftISMComponentDescriptor::InitComponent::__anonc1a5a6a50802

Source/Runtime/Engine/Private/ISMPartition/ISMComponentDescriptor.cpp, строка 513 · function

```
FSoftISMComponentDescriptor::InitComponent::__anonc1a5a6a50802(const TSoftObjectPtr<UMaterialInterface>& MaterialInterfacePtr)
```

Лямбда AST · строки 513–539

```
512 Захват лямбды — [ISMComponent]
514 Объявляет — UMaterialInterface* MaterialInterface = MaterialInterfacePtr.LoadSynchronous();
515 Если (MaterialInterface && !MaterialInterface->IsAsset())
518   Если (UMaterialInstance* Instance = Cast<UMaterialInstance>(MaterialInterface); Instance && Instance->IsRedundant())
520     Записывает в MaterialInterface значение Instance->Parent
522   Иначе
526     Записывает в MaterialInterface значение DuplicateMaterialInterface(*MaterialInterface, *ISMComponent)
529     Объявляет — UMaterialInstanceDynamic* OverrideMID = Cast<UMaterialInstanceDynamic>(MaterialInterface);
530     Объявляет — UMaterialInterface* NaniteOverride = OverrideMID ? OverrideMID->GetNaniteOverride() : nullptr;
531     Если (NaniteOverride && !NaniteOverride->IsAsset())
533       Вызывает OverrideMID->SetNaniteOverride(DuplicateMaterialInterface(*NaniteOverride, *ISMComponent))
538 Возвращает MaterialInterface
```

<a id="sym-1329078"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogISMPartition)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1329079"></a>

## AISMPartitionActor::AISMPartitionActor

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 19 · function

```
AISMPartitionActor::AISMPartitionActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–29

```
20 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , UpdateDepth(0) , bWasModifyCalled(false)
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-1329080"></a>

## __anoncba77b260102

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 36 · function

```
__anoncba77b260102(const TArray<FString>& Args)
```

Лямбда AST · строки 36–62

```
35 Захват лямбды — []
37 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
39   Если (!World->IsPlayInEditor())
41     Цикл — for (TActorIterator<AISMPartitionActor> It(World); It; ++It)
43       Объявляет — AISMPartitionActor* ISMPartitionActor = *It;
44       Вызывает ISMPartitionActor->OutputStats()
48     Объявляет — int32 TotalCount = 0;
49     Объявляет — int32 ComponentCount = 0;
50     Цикл — for (TObjectIterator<UInstancedStaticMeshComponent> It(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage); It; ++It)
52       Объявляет — UInstancedStaticMeshComponent* ISMComponent = *It;
53       Если (ISMComponent)
55         Обновляет TotalCount операцией += с ISMComponent->GetInstanceCount()
56         Операция — ComponentCount++
59     Вызывает UE_LOGF(LogISMPartition, Log, "ISM Component Count: %d Instance Count: %d", ComponentCount, TotalCount)
```

<a id="sym-1329081"></a>

## AISMPartitionActor::OutputStats

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 66 · function

```
void AISMPartitionActor::OutputStats() const
```

AST · строки 66–80

```
68 Вызывает UE_LOGF(LogISMPartition, Log, "ISM Partition: %ls (%ls)", *GetActorLabel(), *GetPathName())
69 Объявляет — int32 TotalCount = 0;
70 Цикл — for (int32 DescriptorIndex = 0; DescriptorIndex < Descriptors.Num(); ++DescriptorIndex)
72   Объявляет — int32 Count = DescriptorComponents[DescriptorIndex].Instances.Num();
73   Если (Count > 0)
75     Вызывает UE_LOGF(LogISMPartition, Log, "StaticMesh: %ls Instance Count: %d", *Descriptors[DescriptorIndex].StaticMesh->GetPathName(), Count)
77   Обновляет TotalCount операцией += с Count
79 Вызывает UE_LOGF(LogISMPartition, Log, "Total Instance Count: %d", TotalCount)
```

<a id="sym-1329082"></a>

## AISMPartitionActor::PreEditUndo

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 82 · function

```
void AISMPartitionActor::PreEditUndo()
```

AST · строки 82–90

```
84 Вызывает Super::PreEditUndo()
86 Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
88   Вызывает ComponentData.UnregisterDelegates()
```

<a id="sym-1329083"></a>

## AISMPartitionActor::PostEditUndo

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 92 · function

```
void AISMPartitionActor::PostEditUndo()
```

AST · строки 92–100

```
94 Вызывает Super::PostEditUndo()
96 Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
98   Вызывает ComponentData.RegisterDelegates()
```

<a id="sym-1329084"></a>

## AISMPartitionActor::RegisterClient

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 102 · function

```
FISMClientHandle AISMPartitionActor::RegisterClient(const FGuid & ClientGuid)
```

AST · строки 102–120

```
104 Вызывает ModifyActor()
105 Объявляет — int32 Index = Clients.Find(ClientGuid);
106 Если (Index == INDEX_NONE)
108   Записывает в Index значение Clients.Find(FGuid())
109   Если (Index == INDEX_NONE)
111     Записывает в Index значение Clients.Num()
112     Вызывает Clients.Add(ClientGuid)
114   Иначе
116     Записывает в Clients[Index] значение ClientGuid
119 Возвращает FISMClientHandle(Index, ClientGuid)
```

<a id="sym-1329085"></a>

## AISMPartitionActor::UnregisterClient

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 122 · function

```
void AISMPartitionActor::UnregisterClient(FISMClientHandle & Handle)
```

AST · строки 122–139

```
124 Вызывает ModifyActor()
125 Вызывает check(Handle.Guid == Clients[Handle.Index])
126 Вызывает RemoveISMInstances(Handle)
128 Вызывает ClientInstanceManagers.Remove(Handle.Guid)
130 Объявляет — int32 ClientIndex = Handle.Index;
131 Записывает в Clients[Handle.Index] значение FGuid()
132 Записывает в Handle.Index значение -1
133 Записывает в Handle.Guid значение FGuid()
135 Если (ClientIndex == Clients.Num() - 1)
137   Вызывает Clients.RemoveAt(ClientIndex)
```

<a id="sym-1329086"></a>

## AISMPartitionActor::RegisterClientInstanceManager

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 141 · function

```
void AISMPartitionActor::RegisterClientInstanceManager(const FISMClientHandle & Handle,IISMPartitionInstanceManager * ClientInstanceManager)
```

AST · строки 141–147

```
143 Вызывает check(Handle.Guid == Clients[Handle.Index])
145 Объявляет — FISMClientInstanceManagerData& ClientInstanceManagerData = ClientInstanceManagers.FindOrAdd(Handle.Guid);
146 Вызывает ClientInstanceManagerData.SetInstanceManager(ClientInstanceManager)
```

<a id="sym-1329087"></a>

## AISMPartitionActor::RegisterClientInstanceManagerProvider

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 149 · function

```
void AISMPartitionActor::RegisterClientInstanceManagerProvider(const FISMClientHandle & Handle,IISMPartitionInstanceManagerProvider * ClientInstanceManagerProvider)
```

AST · строки 149–155

```
151 Вызывает check(Handle.Guid == Clients[Handle.Index])
153 Объявляет — FISMClientInstanceManagerData& ClientInstanceManagerData = ClientInstanceManagers.FindOrAdd(Handle.Guid);
154 Вызывает ClientInstanceManagerData.SetInstanceManagerProvider(ClientInstanceManagerProvider)
```

<a id="sym-1329088"></a>

## AISMPartitionActor::RegisterISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 157 · function

```
int32 AISMPartitionActor::RegisterISMComponentDescriptor(const FISMComponentDescriptor & Descriptor)
```

AST · строки 157–179

```
159 Вызывает check(Descriptor.Hash != 0)
160 Вызывает ModifyActor()
161 Объявляет — int32 Index = Descriptors.IndexOfByPredicate([&](const FISMComponentDescriptor& ExistingDescriptor) { return ExistingDescriptor == Descriptor; });
162 Если (Index == INDEX_NONE)
164   Записывает в Index значение Descriptors.IndexOfByPredicate([&](const FISMComponentDescriptor& ExistingDescriptor) { return ExistingDescriptor.Hash == 0; })
165   Если (Index == INDEX_NONE)
167     Вызывает check(Descriptors.Num() == DescriptorComponents.Num())
168     Записывает в Index значение Descriptors.Num()
169     Вызывает Descriptors.Add(Descriptor)
170     Вызывает DescriptorComponents.Add(FISMComponentData())
172   Иначе
174     Записывает в Descriptors[Index] значение Descriptor
175     Вызывает check(DescriptorComponents[Index].Instances.Num() == 0)
178 Возвращает Index
```

<a id="sym-1329089"></a>

## AISMPartitionActor::RegisterISMComponentDescriptor::__anoncba77b260202

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 161 · function

```
AISMPartitionActor::RegisterISMComponentDescriptor::__anoncba77b260202(const FISMComponentDescriptor& ExistingDescriptor)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [&]
161 Возвращает ExistingDescriptor == Descriptor
```

<a id="sym-1329090"></a>

## AISMPartitionActor::RegisterISMComponentDescriptor::__anoncba77b260302

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 164 · function

```
AISMPartitionActor::RegisterISMComponentDescriptor::__anoncba77b260302(const FISMComponentDescriptor& ExistingDescriptor)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&]
164 Возвращает ExistingDescriptor.Hash == 0
```

<a id="sym-1329091"></a>

## AISMPartitionActor::ReserveISMInstances

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 181 · function

```
void AISMPartitionActor::ReserveISMInstances(const FISMClientHandle & Handle,int32 AddedInstanceCount,const TSortedMap<int32,TArray<FTransform>> & InstanceDefinition)
```

AST · строки 181–207

```
183 Вызывает check(Handle.Guid == Clients[Handle.Index])
184 Вызывает BeginUpdate()
185 Вызывает ModifyActor()
186 Перебор — for (const auto& Pair : InstanceDefinition)
188   Объявляет — const int32 DescriptorIndex = Pair.Key;
190   Объявляет — FISMComponentData& ComponentData = DescriptorComponents[DescriptorIndex];
191   Если (!ComponentData.Component)
193     Вызывает CreateComponent(Descriptors[DescriptorIndex], ComponentData)
195   Вызывает ModifyComponent(ComponentData)
196   Вызывает ComponentData.Component->PreAllocateInstancesMemory(AddedInstanceCount)
198   Если (ComponentData.ClientInstances.Num() <= Handle.Index)
200     Вызывает ComponentData.ClientInstances.AddDefaulted(Handle.Index - ComponentData.ClientInstances.Num() + 1)
203   Объявляет — FISMClientData& ISMClientData = ComponentData.ClientInstances[Handle.Index];
204   Вызывает ISMClientData.Instances.Reserve(ISMClientData.Instances.Num() + AddedInstanceCount)
206 Вызывает EndUpdate()
```

<a id="sym-1329092"></a>

## AISMPartitionActor::AddISMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 209 · function

```
TArray<FSMInstanceId> AISMPartitionActor::AddISMInstance(const FISMClientHandle & Handle,const FTransform & InstanceTransform,const TSortedMap<int32,TArray<FTransform>> & InstanceDefinition)
```

AST · строки 209–258

```
211 Вызывает check(Handle.Guid == Clients[Handle.Index])
213 Вызывает BeginUpdate()
214 Вызывает ModifyActor()
216 Объявляет — TArray<FSMInstanceId> AddedInstances;
217 Перебор — for (const auto& Pair : InstanceDefinition)
219   Объявляет — const int32 DescriptorIndex = Pair.Key;
221   Объявляет — FISMComponentData& ComponentData = DescriptorComponents[DescriptorIndex];
222   Если (!ComponentData.Component)
224     Вызывает CreateComponent(Descriptors[DescriptorIndex], ComponentData)
227   Если (ComponentData.ClientInstances.Num() <= Handle.Index)
229     Вызывает ComponentData.ClientInstances.AddDefaulted(Handle.Index - ComponentData.ClientInstances.Num() + 1)
232   Объявляет — FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
233   Объявляет — int32 ClientIndex = ClientData.Instances.Num();
234   Объявляет — FISMClientInstance& ClientInstance = ClientData.Instances.Emplace_GetRef();
235   Вызывает ClientInstance.ComponentIndices.Reserve(Pair.Value.Num())
236   Вызывает ComponentData.Instances.Reserve(ComponentData.Instances.Num() + Pair.Value.Num())
239   Перебор — for (const FTransform& LocalTransform : Pair.Value)
241     Объявляет — int32 ComponentInstanceIndex = ComponentData.Instances.Num();
242     Вызывает ComponentData.Instances.Emplace(Handle.Index, ClientIndex, ClientInstance.ComponentIndices.Num())
243     Вызывает ClientInstance.ComponentIndices.Add(ComponentInstanceIndex)
245     Объявляет — FTransform NewInstanceTransform = LocalTransform * InstanceTransform;
247     Объявляет — int32 NewInstanceIdx = AddInstanceToComponent(ComponentData, NewInstanceTransform);
248     Если (NewInstanceIdx != INDEX_NONE)
250       Вызывает AddedInstances.Emplace(FSMInstanceId{ ComponentData.Component, NewInstanceIdx })
255 Вызывает EndUpdate()
257 Возвращает AddedInstances
```

<a id="sym-1329093"></a>

## AISMPartitionActor::RemoveISMInstances

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 260 · function

```
void AISMPartitionActor::RemoveISMInstances(const FISMClientHandle & Handle)
```

AST · строки 260–288

```
262 Вызывает check(Handle.Guid == Clients[Handle.Index])
263 Вызывает BeginUpdate()
265 Цикл — for (int32 DescriptorIndex = Descriptors.Num()-1; DescriptorIndex >= 0; --DescriptorIndex)
267   Объявляет — FISMComponentData& ComponentData = DescriptorComponents[DescriptorIndex];
268   Если (ComponentData.ClientInstances.IsValidIndex(Handle.Index))
270     Объявляет — FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
271     Цикл — for (int32 InstanceIndex = ClientData.Instances.Num() - 1; InstanceIndex >= 0; --InstanceIndex)
273       Вызывает RemoveISMInstancesInternal(ComponentData, ClientData, InstanceIndex)
275     Вызывает ClientData.Instances.Empty()
278   Объявляет — bool bIsEmpty = DestroyComponentIfEmpty(Descriptors[DescriptorIndex], ComponentData);
280   Если (bIsEmpty && DescriptorIndex == Descriptors.Num() - 1)
282     Вызывает Descriptors.RemoveAt(DescriptorIndex)
283     Вызывает DescriptorComponents.RemoveAt(DescriptorIndex)
287 Вызывает EndUpdate()
```

<a id="sym-1329094"></a>

## AISMPartitionActor::DestroyComponentIfEmpty

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 290 · function

```
bool AISMPartitionActor::DestroyComponentIfEmpty(FISMComponentDescriptor & Descriptor,FISMComponentData & ComponentData)
```

AST · строки 290–305

```
292 Если (ComponentData.Component && !ComponentData.Component->GetInstanceCount())
294   Вызывает ModifyActor()
295   Записывает в Descriptor.Hash значение 0
296   Вызывает ComponentData.Instances.Empty()
297   Вызывает ComponentData.UnregisterDelegates()
298   Вызывает ComponentData.Component->Modify()
299   Вызывает ComponentData.Component->DestroyComponent()
300   Записывает в ComponentData.Component значение nullptr
301   Возвращает true
304 Возвращает false
```

<a id="sym-1329095"></a>

## AISMPartitionActor::InvalidateComponentLightingCache

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 307 · function

```
void AISMPartitionActor::InvalidateComponentLightingCache(FISMComponentData & ComponentData)
```

AST · строки 307–318

```
309 Если (UpdateDepth)
311   Записывает в ComponentData.bInvalidateLightingCache значение true
313 Иначе
315   Вызывает ComponentData.Component->InvalidateLightingCache()
316   Записывает в ComponentData.bInvalidateLightingCache значение false
```

<a id="sym-1329096"></a>

## AISMPartitionActor::RemoveInstanceFromComponent

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 320 · function

```
void AISMPartitionActor::RemoveInstanceFromComponent(FISMComponentData & ComponentData,int32 ComponentInstanceIndex)
```

AST · строки 320–328

```
322 Если (ComponentData.Component)
324   Вызывает ModifyComponent(ComponentData)
325   Вызывает ComponentData.Component->RemoveInstance(ComponentInstanceIndex)
326   Вызывает InvalidateComponentLightingCache(ComponentData)
```

<a id="sym-1329097"></a>

## AISMPartitionActor::AddInstanceToComponent

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 330 · function

```
int32 AISMPartitionActor::AddInstanceToComponent(FISMComponentData & ComponentData,const FTransform & WorldTransform)
```

AST · строки 330–337

```
332 Вызывает check(ComponentData.Component)
333 Вызывает ModifyComponent(ComponentData)
334 Объявляет — int32 NewInstanceIdx = ComponentData.Component->AddInstance(WorldTransform, /*bWorldSpace*/true);
335 Вызывает InvalidateComponentLightingCache(ComponentData)
336 Возвращает NewInstanceIdx
```

<a id="sym-1329098"></a>

## AISMPartitionActor::UpdateInstanceTransform

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 339 · function

```
void AISMPartitionActor::UpdateInstanceTransform(FISMComponentData & ComponentData,int32 ComponentInstanceIndex,const FTransform & WorldTransform,bool bTeleport)
```

AST · строки 339–345

```
341 Вызывает check(ComponentData.Component)
342 Вызывает ModifyComponent(ComponentData)
343 Вызывает ComponentData.Component->UpdateInstanceTransform(ComponentInstanceIndex, WorldTransform, true, true, bTeleport)
344 Вызывает InvalidateComponentLightingCache(ComponentData)
```

<a id="sym-1329099"></a>

## AISMPartitionActor::ModifyComponent

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 347 · function

```
void AISMPartitionActor::ModifyComponent(FISMComponentData & ComponentData)
```

AST · строки 347–356

```
349 Вызывает check(ComponentData.Component)
350 Если (!ComponentData.bWasModifyCalled || UpdateDepth == 0)
353   Записывает в ComponentData.bWasModifyCalled значение UpdateDepth > 0
354   Вызывает ComponentData.Component->Modify()
```

<a id="sym-1329100"></a>

## AISMPartitionActor::CreateComponent

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 358 · function

```
void AISMPartitionActor::CreateComponent(const FISMComponentDescriptor & ComponentDescriptor,FISMComponentData & ComponentData)
```

AST · строки 358–388

```
360 Вызывает ModifyActor()
362 Вызывает check(!ComponentData.Component)
363 Записывает в ComponentData.Component значение ComponentDescriptor.CreateComponent(this, NAME_None, RF_Transactional)
364 Записывает в ComponentData.Component->bSelectable значение true
365 Записывает в ComponentData.Component->bHasPerInstanceHitProxies значение true
366 Вызывает ComponentData.RegisterDelegates()
367 Вызывает AddInstanceComponent(ComponentData.Component)
369 Вызывает ComponentData.Component->SetupAttachment(RootComponent)
371 Если (GetRootComponent()->IsRegistered())
373   Вызывает ComponentData.Component->RegisterComponent()
377 Вызывает ComponentData.Component->SetWorldTransform(RootComponent->GetComponentTransform())
380 Вызывает ComponentData.Component->Modify()
382 Вызывает check(UpdateDepth > 0)
383 Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(ComponentData.Component))
385   Записывает в ComponentData.bAutoRebuildTreeOnInstanceChanges значение HISMComponent->bAutoRebuildTreeOnInstanceChanges
386   Записывает в HISMComponent->bAutoRebuildTreeOnInstanceChanges значение false
```

<a id="sym-1329101"></a>

## AISMPartitionActor::ModifyActor

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 390 · function

```
void AISMPartitionActor::ModifyActor()
```

AST · строки 390–397

```
392 Если (!bWasModifyCalled || UpdateDepth == 0)
394   Записывает в bWasModifyCalled значение UpdateDepth > 0
395   Вызывает Modify()
```

<a id="sym-1329102"></a>

## AISMPartitionActor::RemoveISMInstancesInternal

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 399 · function

```
void AISMPartitionActor::RemoveISMInstancesInternal(FISMComponentData & ComponentData,FISMClientData & ClientData,int32 InstanceIndex)
```

AST · строки 399–457

```
401 Если (!ClientData.Instances.Num())
403   Завершает вызов без значения
406 Вызывает BeginUpdate()
407 Вызывает ModifyActor()
409 Вызывает check(ComponentData.Component)
410 Объявляет — const bool bRemoveSwap = ComponentData.Component->SupportsRemoveSwap();
411 Объявляет — FISMClientInstance& ClientInstance = ClientData.Instances[InstanceIndex];
412 Перебор — for (int32 ComponentInstanceIndex : ClientInstance.ComponentIndices)
414   Объявляет — bool OutIsRemoveAtSwap = false;
415   Вызывает RemoveInstanceFromComponent(ComponentData, ComponentInstanceIndex)
417   Если (bRemoveSwap)
419     Вызывает ComponentData.Instances.RemoveAtSwap(ComponentInstanceIndex, EAllowShrinking::No)
422     Записывает в ComponentInstanceIndex значение FMath::Min(ComponentInstanceIndex, ComponentData.Instances.Num() - 1)
423     Если (ComponentInstanceIndex >= 0)
426       Объявляет — const FISMComponentInstance& ComponentInstance = ComponentData.Instances[ComponentInstanceIndex];
427       Объявляет — FISMClientData& SwapClientData = ComponentData.ClientInstances[ComponentInstance.ClientIndex];
428       Записывает в SwapClientData.Instances[ComponentInstance.InstanceIndex].ComponentIndices[ComponentInstance.InstanceSubIndex] значение ComponentInstanceIndex
431   Иначе
433     Вызывает ComponentData.Instances.RemoveAt(ComponentInstanceIndex)
436     Цикл — for (int32 IndexToUpdate = ComponentInstanceIndex; IndexToUpdate < ComponentData.Instances.Num(); ++IndexToUpdate)
438       Объявляет — const FISMComponentInstance& ComponentInstance = ComponentData.Instances[IndexToUpdate];
439       Объявляет — FISMClientData& SwapClientData = ComponentData.ClientInstances[ComponentInstance.ClientIndex];
440       Записывает в SwapClientData.Instances[ComponentInstance.InstanceIndex].ComponentIndices[ComponentInstance.InstanceSubIndex] значение IndexToUpdate
445 Вызывает ClientData.Instances.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
446 Если (ClientData.Instances.IsValidIndex(InstanceIndex))
448   Объявляет — FISMClientInstance& SwapClientInstance = ClientData.Instances[InstanceIndex];
449   Перебор — for (int32 ComponentInstanceIndex : SwapClientInstance.ComponentIndices)
451     Объявляет — FISMComponentInstance& ComponentInstance = ComponentData.Instances[ComponentInstanceIndex];
452     Записывает в ComponentInstance.InstanceIndex значение InstanceIndex
456 Вызывает EndUpdate()
```

<a id="sym-1329103"></a>

## AISMPartitionActor::RemoveISMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 459 · function

```
void AISMPartitionActor::RemoveISMInstance(const FISMClientHandle & Handle,int32 InstanceIndex,bool * bOutIsEmpty)
```

AST · строки 459–489

```
461 Вызывает check(Handle.Guid == Clients[Handle.Index])
462 Объявляет — TOptional<bool> bIsEmpty;
463 Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
465   Если (ComponentData.ClientInstances.IsValidIndex(Handle.Index))
467     Объявляет — FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
468     Если (ClientData.Instances.Num())
470       Вызывает RemoveISMInstancesInternal(ComponentData, ClientData, InstanceIndex)
472       Если (!bIsEmpty.IsSet())
474         Записывает в bIsEmpty значение ClientData.Instances.IsEmpty()
476       Иначе
479         Вызывает check(bIsEmpty == ClientData.Instances.IsEmpty())
485 Если (bOutIsEmpty)
487   Записывает в *bOutIsEmpty значение !bIsEmpty.IsSet() || bIsEmpty.GetValue()
```

<a id="sym-1329104"></a>

## AISMPartitionActor::SelectISMInstances

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 491 · function

```
void AISMPartitionActor::SelectISMInstances(const FISMClientHandle & Handle,bool bSelect,const TSet<int32> & Indices)
```

AST · строки 491–515

```
493 Вызывает check(Handle.Guid == Clients[Handle.Index])
494 Если (Indices.Num())
496   Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
498     Если (ComponentData.ClientInstances.IsValidIndex(Handle.Index))
500       Объявляет — FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
501       Если (ClientData.Instances.Num())
503         Перебор — for (int32 SelectIndex : Indices)
505           Объявляет — FISMClientInstance& ClientInstance = ClientData.Instances[SelectIndex];
506           Перебор — for (int32 ComponentInstanceIndex : ClientInstance.ComponentIndices)
508             Вызывает ComponentData.Component->SelectInstance(bSelect, ComponentInstanceIndex)
```

<a id="sym-1329105"></a>

## AISMPartitionActor::SetISMInstanceTransform

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 517 · function

```
void AISMPartitionActor::SetISMInstanceTransform(const FISMClientHandle & Handle,int32 InstanceIndex,const FTransform & NewTransform,bool bTeleport,const TSortedMap<int32,TArray<FTransform>> & InstanceDefinition)
```

AST · строки 517–544

```
519 Вызывает check(Handle.Guid == Clients[Handle.Index])
520 Вызывает BeginUpdate()
523 Перебор — for (const auto& Pair : InstanceDefinition)
525   Объявляет — const int32 DescriptorIndex = Pair.Key;
527   Объявляет — FISMComponentData& ComponentData = DescriptorComponents[DescriptorIndex];
528   Объявляет — FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
529   Объявляет — FISMClientInstance& ClientInstance = ClientData.Instances[InstanceIndex];
530   Вызывает check(ClientInstance.ComponentIndices.Num() == Pair.Value.Num())
533   Цикл — for (int32 Index = 0; Index < ClientInstance.ComponentIndices.Num(); ++Index)
535     Объявляет — const FTransform& LocalTransform = Pair.Value[Index];
537     Объявляет — int32 ComponentInstanceIndex = ClientInstance.ComponentIndices[Index];
539     Вызывает UpdateInstanceTransform(ComponentData, ComponentInstanceIndex, LocalTransform * NewTransform, bTeleport)
543 Вызывает EndUpdate()
```

<a id="sym-1329106"></a>

## AISMPartitionActor::IsISMComponent

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 546 · function

```
bool AISMPartitionActor::IsISMComponent(const UPrimitiveComponent * Component) const
```

AST · строки 546–557

```
548 Перебор — for (const FISMComponentData& ComponentData : DescriptorComponents)
550   Если (ComponentData.Component == Component)
552     Возвращает true
556 Возвращает false
```

<a id="sym-1329107"></a>

## AISMPartitionActor::GetISMInstanceIndex

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 559 · function

```
int32 AISMPartitionActor::GetISMInstanceIndex(const FISMClientHandle & Handle,const UInstancedStaticMeshComponent * ISMComponent,int32 ComponentIndex) const
```

AST · строки 559–577

```
561 Вызывает check(Handle.Guid == Clients[Handle.Index])
562 Перебор — for (const FISMComponentData& ComponentData : DescriptorComponents)
564   Если (ComponentData.Component == ISMComponent)
566     Объявляет — const FISMComponentInstance& ComponentInstance = ComponentData.Instances[ComponentIndex];
567     Если (ComponentInstance.ClientIndex == Handle.Index)
569       Возвращает ComponentInstance.InstanceIndex
572     Выходит из ближайшего цикла или switch — break;
576 Возвращает INDEX_NONE
```

<a id="sym-1329108"></a>

## AISMPartitionActor::GetISMInstanceBounds

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 579 · function

```
FBox AISMPartitionActor::GetISMInstanceBounds(const FISMClientHandle & Handle,const TSet<int32> & Indices) const
```

AST · строки 579–606

```
581 Вызывает check(Handle.Guid == Clients[Handle.Index])
582 Объявляет — FBox BoundingBox(EForceInit::ForceInit);
583 Объявляет — FTransform InstanceWorldTransform;
584 Перебор — for (int32 i : Indices)
586   Перебор — for (const FISMComponentData& ComponentData : DescriptorComponents)
588     Если (ComponentData.Component && ComponentData.Component->GetStaticMesh())
590       Объявляет — const FBox StaticMeshBoundingBox = ComponentData.Component->GetStaticMesh()->GetBoundingBox();
591       Объявляет — const FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
592       Перебор — for (const FISMClientInstance& ClientInstance : ClientData.Instances)
594         Перебор — for (int32 ComponentInstanceIndex : ClientInstance.ComponentIndices)
596           Вызывает ComponentData.Component->GetInstanceTransform(ComponentInstanceIndex, InstanceWorldTransform, true)
597           Обновляет BoundingBox операцией += с StaticMeshBoundingBox.TransformBy(InstanceWorldTransform)
605 Возвращает BoundingBox
```

<a id="sym-1329109"></a>

## AISMPartitionActor::BeginUpdate

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 608 · function

```
void AISMPartitionActor::BeginUpdate()
```

AST · строки 608–625

```
610 Если (UpdateDepth == 0)
612   Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
614     Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(ComponentData.Component))
616       Записывает в ComponentData.bAutoRebuildTreeOnInstanceChanges значение HISMComponent->bAutoRebuildTreeOnInstanceChanges
617       Записывает в HISMComponent->bAutoRebuildTreeOnInstanceChanges значение false
620     Вызывает check(!ComponentData.bWasModifyCalled)
621     Вызывает check(!bWasModifyCalled)
624 Операция — ++UpdateDepth
```

<a id="sym-1329110"></a>

## AISMPartitionActor::EndUpdate

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 627 · function

```
void AISMPartitionActor::EndUpdate()
```

AST · строки 627–655

```
629 Операция — --UpdateDepth
630 Вызывает check(UpdateDepth >= 0)
631 Если (UpdateDepth == 0)
633   Записывает в bWasModifyCalled значение false
634   Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
637     Если (ComponentData.Component && ComponentData.bInvalidateLightingCache)
639       Вызывает ComponentData.Component->InvalidateLightingCache()
640       Записывает в ComponentData.bInvalidateLightingCache значение false
642     Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(ComponentData.Component))
644       Записывает в HISMComponent->bAutoRebuildTreeOnInstanceChanges значение ComponentData.bAutoRebuildTreeOnInstanceChanges
646       Если (ComponentData.bWasModifyCalled)
648         Вызывает HISMComponent->BuildTreeIfOutdated(true, false)
652     Записывает в ComponentData.bWasModifyCalled значение false
```

<a id="sym-1329111"></a>

## AISMPartitionActor::UpdateHISMTrees

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 657 · function

```
void AISMPartitionActor::UpdateHISMTrees(bool bAsync,bool bForce)
```

AST · строки 657–666

```
659 Перебор — for (FISMComponentData& ComponentData : DescriptorComponents)
661   Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(ComponentData.Component))
663     Вызывает HISMComponent->BuildTreeIfOutdated(bAsync, bForce)
```

<a id="sym-1329112"></a>

## AISMPartitionActor::ForEachClientComponent

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 668 · function

```
void AISMPartitionActor::ForEachClientComponent(const FISMClientHandle & Handle,TFunctionRef<bool (UInstancedStaticMeshComponent *)> Callback) const
```

AST · строки 668–685

```
670 Вызывает check(Handle.Guid == Clients[Handle.Index])
671 Перебор — for (const FISMComponentData& ComponentData : DescriptorComponents)
673   Если (ComponentData.Component)
675     Объявляет — const FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
676     Если (ClientData.Instances.Num())
678       Если (!Callback(ComponentData.Component))
680         Завершает вызов без значения
```

<a id="sym-1329113"></a>

## AISMPartitionActor::ForEachClientSMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 687 · function

```
void AISMPartitionActor::ForEachClientSMInstance(const FISMClientHandle & Handle,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 687–707

```
689 Вызывает check(Handle.Guid == Clients[Handle.Index])
690 Перебор — for (const FISMComponentData& ComponentData : DescriptorComponents)
692   Если (ComponentData.Component && ComponentData.ClientInstances.IsValidIndex(Handle.Index))
694     Объявляет — const FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
695     Перебор — for (const FISMClientInstance& ClientInstance : ClientData.Instances)
697       Перебор — for (int32 ComponentIndex : ClientInstance.ComponentIndices)
699         Если (!Callback(FSMInstanceId{ ComponentData.Component, ComponentIndex }))
701           Завершает вызов без значения
```

<a id="sym-1329114"></a>

## AISMPartitionActor::ForEachClientSMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 709 · function

```
void AISMPartitionActor::ForEachClientSMInstance(const FISMClientHandle & Handle,int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 709–730

```
711 Вызывает check(Handle.Guid == Clients[Handle.Index])
712 Перебор — for (const FISMComponentData& ComponentData : DescriptorComponents)
714   Если (ComponentData.Component && ComponentData.ClientInstances.IsValidIndex(Handle.Index))
716     Объявляет — const FISMClientData& ClientData = ComponentData.ClientInstances[Handle.Index];
717     Если (ClientData.Instances.IsValidIndex(InstanceIndex))
719       Объявляет — const FISMClientInstance& ClientInstance = ClientData.Instances[InstanceIndex];
720       Перебор — for (int32 ComponentIndex : ClientInstance.ComponentIndices)
722         Если (!Callback(FSMInstanceId{ ComponentData.Component, ComponentIndex }))
724           Завершает вызов без значения
```

<a id="sym-1329115"></a>

## AISMPartitionActor::GetSMInstanceDisplayName

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 733 · function

```
FText AISMPartitionActor::GetSMInstanceDisplayName(const FSMInstanceId & InstanceId) const
```

AST · строки 733–741

```
735 Ветка препроцессора — #if WITH_EDITOR
736   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
737   Возвращает InstanceManager.GetISMPartitionInstanceDisplayName()
738   Ветка препроцессора — #else
739     Возвращает FText()
```

<a id="sym-1329116"></a>

## AISMPartitionActor::GetSMInstanceTooltip

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 743 · function

```
FText AISMPartitionActor::GetSMInstanceTooltip(const FSMInstanceId & InstanceId) const
```

AST · строки 743–751

```
745 Ветка препроцессора — #if WITH_EDITOR
746   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
747   Возвращает InstanceManager.GetISMPartitionInstanceTooltip()
748   Ветка препроцессора — #else
749     Возвращает FText()
```

<a id="sym-1329117"></a>

## AISMPartitionActor::CanEditSMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 753 · function

```
bool AISMPartitionActor::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

AST · строки 753–761

```
755 Ветка препроцессора — #if WITH_EDITOR
756   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
757   Возвращает InstanceManager.CanEditISMPartitionInstance()
758   Ветка препроцессора — #else
759     Возвращает false
```

<a id="sym-1329118"></a>

## AISMPartitionActor::CanMoveSMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 763 · function

```
bool AISMPartitionActor::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

AST · строки 763–771

```
765 Ветка препроцессора — #if WITH_EDITOR
766   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
767   Возвращает InstanceManager.CanMoveISMPartitionInstance(WorldType)
768   Ветка препроцессора — #else
769     Возвращает false
```

<a id="sym-1329119"></a>

## AISMPartitionActor::GetSMInstanceTransform

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 773 · function

```
bool AISMPartitionActor::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 773–781

```
775 Ветка препроцессора — #if WITH_EDITOR
776   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
777   Возвращает InstanceManager.GetISMPartitionInstanceTransform(OutInstanceTransform, bWorldSpace)
778   Ветка препроцессора — #else
779     Возвращает false
```

<a id="sym-1329120"></a>

## AISMPartitionActor::SetSMInstanceTransform

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 783 · function

```
bool AISMPartitionActor::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 783–791

```
785 Ветка препроцессора — #if WITH_EDITOR
786   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
787   Возвращает InstanceManager.SetISMPartitionInstanceTransform(InstanceTransform, bWorldSpace, bTeleport)
788   Ветка препроцессора — #else
789     Возвращает false
```

<a id="sym-1329121"></a>

## AISMPartitionActor::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 793 · function

```
void AISMPartitionActor::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

AST · строки 793–799

```
795 Ветка препроцессора — #if WITH_EDITOR
796   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
797   Вызывает InstanceManager.NotifyISMPartitionInstanceMovementStarted()
```

<a id="sym-1329122"></a>

## AISMPartitionActor::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 801 · function

```
void AISMPartitionActor::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

AST · строки 801–807

```
803 Ветка препроцессора — #if WITH_EDITOR
804   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
805   Вызывает InstanceManager.NotifyISMPartitionInstanceMovementOngoing()
```

<a id="sym-1329123"></a>

## AISMPartitionActor::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 809 · function

```
void AISMPartitionActor::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

AST · строки 809–815

```
811 Ветка препроцессора — #if WITH_EDITOR
812   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
813   Вызывает InstanceManager.NotifyISMPartitionInstanceMovementEnded()
```

<a id="sym-1329124"></a>

## AISMPartitionActor::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 817 · function

```
void AISMPartitionActor::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 817–823

```
819 Ветка препроцессора — #if WITH_EDITOR
820   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
821   Вызывает InstanceManager.NotifyISMPartitionInstanceSelectionChanged(bIsSelected)
```

<a id="sym-1329125"></a>

## AISMPartitionActor::ForEachSMInstanceInSelectionGroup

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 825 · function

```
void AISMPartitionActor::ForEachSMInstanceInSelectionGroup(const FSMInstanceId & InstanceId,TFunctionRef<bool (FSMInstanceId)> Callback)
```

AST · строки 825–833

```
827 Ветка препроцессора — #if WITH_EDITOR
828   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
829   Вызывает ForEachClientSMInstance(InstanceManager.GetInstanceId().Handle, InstanceManager.GetInstanceId().Index, Callback)
830   Ветка препроцессора — #else
831     Вызывает Callback(InstanceId)
```

<a id="sym-1329126"></a>

## AISMPartitionActor::CanDeleteSMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 835 · function

```
bool AISMPartitionActor::CanDeleteSMInstance(const FSMInstanceId & InstanceId) const
```

AST · строки 835–843

```
837 Ветка препроцессора — #if WITH_EDITOR
838   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
839   Возвращает InstanceManager.CanDeleteISMPartitionInstance()
840   Ветка препроцессора — #else
841     Возвращает false
```

<a id="sym-1329127"></a>

## AISMPartitionActor::DeleteSMInstances

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 845 · function

```
bool AISMPartitionActor::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

AST · строки 845–866

```
847 Ветка препроцессора — #if WITH_EDITOR
849   Объявляет — TMap<IISMPartitionInstanceManager*, TArray<FISMClientInstanceId>> BatchedInstancesToDelete;
850   Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
852     Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
853     Объявляет — TArray<FISMClientInstanceId>& ClientInstanceIds = BatchedInstancesToDelete.FindOrAdd(InstanceManager.GetInstanceManager());
854     Вызывает ClientInstanceIds.Add(InstanceManager.GetInstanceId())
857   Объявляет — bool bDidDelete = false;
858   Перебор — for (TTuple<IISMPartitionInstanceManager*, TArray<FISMClientInstanceId>>& BatchedInstancesToDeletePair : BatchedInstancesToDelete)
860     Обновляет bDidDelete операцией |= с BatchedInstancesToDeletePair.Key->DeleteISMPartitionInstances(BatchedInstancesToDeletePair.Value)
862   Возвращает bDidDelete
863   Ветка препроцессора — #else
864     Возвращает false
```

<a id="sym-1329128"></a>

## AISMPartitionActor::CanDuplicateSMInstance

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 868 · function

```
bool AISMPartitionActor::CanDuplicateSMInstance(const FSMInstanceId & InstanceId) const
```

AST · строки 868–876

```
870 Ветка препроцессора — #if WITH_EDITOR
871   Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
872   Возвращает InstanceManager.CanDuplicateISMPartitionInstance()
873   Ветка препроцессора — #else
874     Возвращает false
```

<a id="sym-1329129"></a>

## AISMPartitionActor::DuplicateSMInstances

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 878 · function

```
bool AISMPartitionActor::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

AST · строки 878–921

```
880 Ветка препроцессора — #if WITH_EDITOR
882   Объявляет — TMap<IISMPartitionInstanceManager*, TArray<FISMClientInstanceId>> BatchedInstancesToDuplicate;
883   Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
885     Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManagerChecked(InstanceId);
886     Объявляет — TArray<FISMClientInstanceId>& ClientInstanceIds = BatchedInstancesToDuplicate.FindOrAdd(InstanceManager.GetInstanceManager());
887     Вызывает ClientInstanceIds.Add(InstanceManager.GetInstanceId())
890   Объявляет — bool bDidDuplicate = false;
891   Перебор — for (const TTuple<IISMPartitionInstanceManager*, TArray<FISMClientInstanceId>>& BatchedInstancesToDuplicatePair : BatchedInstancesToDuplicate)
893     Объявляет — TArray<FISMClientInstanceId> NewClientInstanceIds;
894     Если (BatchedInstancesToDuplicatePair.Key->DuplicateISMPartitionInstances(BatchedInstancesToDuplicatePair.Value, NewClientInstanceIds))
896       Записывает в bDidDuplicate значение true
898       Вызывает OutNewInstanceIds.Reserve(OutNewInstanceIds.Num() + NewClientInstanceIds.Num())
899       Перебор — for (const FISMClientInstanceId& NewClientInstanceId : NewClientInstanceIds)
901         Перебор — for (const FISMComponentData& DescriptorComponent : DescriptorComponents)
903           Если (DescriptorComponent.Component)
905             Объявляет — const FISMClientData& ClientData = DescriptorComponent.ClientInstances[NewClientInstanceId.Handle.Index];
906             Если (ClientData.Instances.IsValidIndex(NewClientInstanceId.Index))
909               Вызывает OutNewInstanceIds.Add(FSMInstanceId{ DescriptorComponent.Component, ClientData.Instances[NewClientInstanceId.Index].ComponentIndices[0] })
910               Выходит из ближайшего цикла или switch — break;
917   Возвращает bDidDuplicate
918   Ветка препроцессора — #else
919     Возвращает false
```

<a id="sym-1329130"></a>

## AISMPartitionActor::GetISMPartitionInstanceManager

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 924 · function

```
FISMPartitionInstanceManager AISMPartitionActor::GetISMPartitionInstanceManager(const FSMInstanceId & InstanceId) const
```

AST · строки 924–945

```
926 Если (GIsEditor)
928   Перебор — for (const FISMComponentData& DescriptorComponent : DescriptorComponents)
930     Если (DescriptorComponent.Component == InstanceId.ISMComponent)
932       Объявляет — const FISMComponentInstance& ComponentInstance = DescriptorComponent.Instances[InstanceId.InstanceIndex];
934       Объявляет — const FGuid& ClientGuid = Clients[ComponentInstance.ClientIndex];
935       Если (const FISMClientInstanceManagerData* ClientInstanceManagerData = ClientInstanceManagers.Find(ClientGuid))
937         Объявляет — const FISMClientHandle ClientHandle(ComponentInstance.ClientIndex, ClientGuid);
938         Возвращает FISMPartitionInstanceManager(FISMClientInstanceId{ ClientHandle, ComponentInstance.InstanceIndex }, ClientInstanceManagerData->ResolveInstanceManager(ClientHandle))
944 Возвращает FISMPartitionInstanceManager()
```

<a id="sym-1329131"></a>

## AISMPartitionActor::GetISMPartitionInstanceManagerChecked

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 947 · function

```
FISMPartitionInstanceManager AISMPartitionActor::GetISMPartitionInstanceManagerChecked(const FSMInstanceId & InstanceId) const
```

AST · строки 947–952

```
949 Объявляет — FISMPartitionInstanceManager InstanceManager = GetISMPartitionInstanceManager(InstanceId);
950 Вызывает check(InstanceManager)
951 Возвращает InstanceManager
```

<a id="sym-1329132"></a>

## AISMPartitionActor::GetSMInstanceManager

Source/Runtime/Engine/Private/ISMPartition/ISMPartitionActor.cpp, строка 955 · function

```
ISMInstanceManager * AISMPartitionActor::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

AST · строки 955–965

```
957 Ветка препроцессора — #if WITH_EDITOR
958   Если (GetISMPartitionInstanceManager(InstanceId))
960     Возвращает this
964 Возвращает nullptr
```

<a id="sym-1329133"></a>

## FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 12 · function

```
FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor()
```

AST · строки 12–17

```
13 Инициализирует — : NumInstances(0) , NumCustomFloats(0)
16 Записывает в *this значение FSoftISMComponentDescriptor()
```

<a id="sym-1329134"></a>

## FProceduralISMComponentDescriptor::operator =

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 19 · function

```
FProceduralISMComponentDescriptor & FProceduralISMComponentDescriptor::operator =(const FSoftISMComponentDescriptor & Other)
```

Границы Ctags · строки 19–64

```
21 Записывает в InstanceMinDrawDistance значение Other.InstanceMinDrawDistance
22 Записывает в InstanceStartCullDistance значение Other.InstanceStartCullDistance
23 Записывает в InstanceEndCullDistance значение Other.InstanceEndCullDistance
24 Записывает в OverlayMaterial значение Other.OverlayMaterial.LoadSynchronous()
25 Записывает в StaticMesh значение Other.StaticMesh
26 Записывает в Mobility значение Other.Mobility
27 Записывает в VirtualTextureRenderPassType значение Other.VirtualTextureRenderPassType
28 Записывает в LightingChannels значение Other.LightingChannels
29 Записывает в CustomDepthStencilWriteMask значение Other.CustomDepthStencilWriteMask
30 Записывает в VirtualTextureCullMips значение Other.VirtualTextureCullMips
31 Записывает в TranslucencySortPriority значение Other.TranslucencySortPriority
32 Записывает в CustomDepthStencilValue значение Other.CustomDepthStencilValue
33 Записывает в bCastShadow значение Other.bCastShadow
34 Записывает в bEmissiveLightSource значение Other.bEmissiveLightSource
35 Записывает в bCastDynamicShadow значение Other.bCastDynamicShadow
36 Записывает в bCastStaticShadow значение Other.bCastStaticShadow
37 Записывает в bCastContactShadow значение Other.bCastContactShadow
38 Записывает в bCastShadowAsTwoSided значение Other.bCastShadowAsTwoSided
39 Записывает в bCastHiddenShadow значение Other.bCastHiddenShadow
40 Записывает в bReceivesDecals значение Other.bReceivesDecals
41 Записывает в bUseAsOccluder значение Other.bUseAsOccluder
42 Записывает в bRenderCustomDepth значение Other.bRenderCustomDepth
43 Записывает в bEvaluateWorldPositionOffset значение Other.bEvaluateWorldPositionOffset
44 Записывает в bReverseCulling значение Other.bReverseCulling
45 Записывает в WorldPositionOffsetDisableDistance значение Other.WorldPositionOffsetDisableDistance
46 Записывает в ShadowCacheInvalidationBehavior значение Other.ShadowCacheInvalidationBehavior
47 Записывает в DetailMode значение Other.DetailMode
48 Записывает в bVisibleInRayTracing значение Other.bVisibleInRayTracing
49 Записывает в bVisibleInReflections значение Other.bVisibleInReflections
50 Записывает в RayTracingGroupId значение Other.RayTracingGroupId
51 Записывает в RayTracingGroupCullingPriority значение Other.RayTracingGroupCullingPriority
53 Вызывает Algo::Transform(Other.OverrideMaterials, OverrideMaterials, [](const TSoftObjectPtr<UMaterialInterface>& OverrideMaterial) { return OverrideMaterial.LoadSynchronous(); })
58 Вызывает Algo::Transform(Other.RuntimeVirtualTextures, RuntimeVirtualTextures, [](const TSoftObjectPtr<URuntimeVirtualTexture>& RVT) { return RVT.LoadSynchronous(); })
63 Возвращает *this
```

<a id="sym-1329135"></a>

## FProceduralISMComponentDescriptor::operator =::__anon322af2360102

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 54 · function

```
FProceduralISMComponentDescriptor::operator =::__anon322af2360102(const TSoftObjectPtr<UMaterialInterface>& OverrideMaterial)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает OverrideMaterial.LoadSynchronous()
```

<a id="sym-1329136"></a>

## FProceduralISMComponentDescriptor::operator =::__anon322af2360202

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 59 · function

```
FProceduralISMComponentDescriptor::operator =::__anon322af2360202(const TSoftObjectPtr<URuntimeVirtualTexture>& RVT)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает RVT.LoadSynchronous()
```

<a id="sym-1329137"></a>

## FProceduralISMComponentDescriptor::ComputeHash

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 66 · function

```
uint32 FProceduralISMComponentDescriptor::ComputeHash() const
```

AST · строки 66–75

```
68 Объявляет — FArchiveCrc32 CrcArchive;
70 Записывает в Hash значение 0
71 Операция — CrcArchive << *this
72 Записывает в Hash значение CrcArchive.GetCrc()
74 Возвращает Hash
```

<a id="sym-1329138"></a>

## FProceduralISMComponentDescriptor::operator !=

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 77 · function

```
bool FProceduralISMComponentDescriptor::operator !=(const FProceduralISMComponentDescriptor & Other) const
```

AST · строки 77–80

```
79 Возвращает !(*this == Other)
```

<a id="sym-1329139"></a>

## FProceduralISMComponentDescriptor::operator ==

Source/Runtime/Engine/Private/ISMPartition/ProceduralISMComponentDescriptor.cpp, строка 82 · function

```
bool FProceduralISMComponentDescriptor::operator ==(const FProceduralISMComponentDescriptor & Other) const
```

AST · строки 82–120

```
84 Возвращает StaticMesh == Other.StaticMesh && OverrideMaterials == Other.OverrideMaterials && OverlayMaterial == Other.OverlayMaterial && RuntimeVirtualTextures == Other.RuntimeVirtualTextures && NumInstances == Other.NumInstances && NumCustomFloats == Other.NumCustomFloats && WorldBounds == Other.WorldBounds && InstanceMinDrawDistance == Other.InstanceMinDrawDistance && InstanceStartCullDistance == Other.InstanceStartCullDistance && InstanceEndCullDistance == Other.InstanceEndCullDistance && Mobility == Other.Mobility && VirtualTextureRenderPassType == Other.VirtualTextureRenderPassType && GetLightingChannelMaskForStruct(LightingChannels) == GetLightingChannelMaskForStruct(Other.LightingChannels) && CustomDepthStencilWriteMask == Other.CustomDepthStencilWriteMask && VirtualTextureCullMips == Other.VirtualTextureCullMips && TranslucencySortPriority == Other.TranslucencySortPriority && CustomDepthStencilValue == Other.CustomDepthStencilValue && bCastShadow == Other.bCastShadow && bEmissiveLightSource == Other.bEmissiveLightSource && bCastDynamicShadow == Other.bCastDynamicShadow && bCastStaticShadow == Other.bCastStaticShadow && bCastContactShadow == Other.bCastContactShadow && bCastShadowAsTwoSided == Other.bCastShadowAsTwoSided && bCastHiddenShadow == Other.bCastHiddenShadow && bReceivesDecals == Other.bReceivesDecals && bUseAsOccluder == Other.bUseAsOccluder && bRenderCustomDepth == Other.bRenderCustomDepth && bEvaluateWorldPositionOffset == Other.bEvaluateWorldPositionOffset && bReverseCulling == Other.bReverseCulling && WorldPositionOffsetDisableDistance == Other.WorldPositionOffsetDisableDistance && ShadowCacheInvalidationBehavior == Other.ShadowCacheInvalidationBehavior && DetailMode == Other.DetailMode && bVisibleInRayTracing == Other.bVisibleInRayTracing && bVisibleInReflections == Other.bVisibleInReflections && RayTracingGroupId == Other.RayTracingGroupId && RayTracingGroupCullingPriority == Other.RayTracingGroupCullingPriority
```

<a id="sym-1329140"></a>

## IStereoLayers::GetDebugCanvasLayerDesc

Source/Runtime/Engine/Private/IStereoLayers.cpp, строка 7 · function

```
IStereoLayers::FLayerDesc IStereoLayers::GetDebugCanvasLayerDesc(UTextureRenderTarget2D * Texture)
```

AST · строки 7–18

```
10 Объявляет — IStereoLayers::FLayerDesc StereoLayerDesc;
11 Записывает в StereoLayerDesc.Transform значение FTransform(FVector(100.f, 0, 0))
12 Записывает в StereoLayerDesc.QuadSize значение FVector2D(120.f, 120.f)
13 Записывает в StereoLayerDesc.PositionType значение IStereoLayers::ELayerType::FaceLocked
14 Записывает в StereoLayerDesc.TextureObj значение Texture
15 Записывает в StereoLayerDesc.Flags значение IStereoLayers::ELayerFlags::LAYER_FLAG_TEX_CONTINUOUS_UPDATE
16 Обновляет StereoLayerDesc.Flags операцией |= с IStereoLayers::ELayerFlags::LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO
17 Возвращает StereoLayerDesc
```

<a id="sym-1329141"></a>

## IWorldPartitionEditorModule::Get

Source/Runtime/Engine/Private/IWorldPartitionEditorModule.cpp, строка 12 · function

```
IWorldPartitionEditorModule & IWorldPartitionEditorModule::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked<IWorldPartitionEditorModule>("WorldPartitionEditor")
```

<a id="sym-1329142"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogImageUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1329143"></a>

## GetOrLoadImageWrapperModule

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 36 · function

```
IImageWrapperModule * GetOrLoadImageWrapperModule()
```

AST · строки 36–62

```
38 Объявляет — static FName ImageWrapperName("ImageWrapper");
40 Если ( IsInGameThread() )
42   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(ImageWrapperName);
43   Возвращает &ImageWrapperModule
45 Иначе
47   Объявляет — IImageWrapperModule * ImageWrapperModule = FModuleManager::GetModulePtr<IImageWrapperModule>(ImageWrapperName);
49   Если ( ImageWrapperModule == nullptr )
51     Вызывает UE_LOGF(LogImageUtils,Error,"Not on GameThread, cannot load ImageWrapper.  Do on main thread in startup.")
60   Возвращает ImageWrapperModule
```

<a id="sym-1329144"></a>

## FImageUtils::SaveImageAutoFormat

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 65 · function

```
bool FImageUtils::SaveImageAutoFormat(const TCHAR * FileName,const FImageView & InImage,int32 Quality)
```

AST · строки 65–96

```
67 Объявляет — IImageWrapperModule * ImageWrapperModule = GetOrLoadImageWrapperModule();
68 Если ( ImageWrapperModule == nullptr )
70   Возвращает false
73 Объявляет — EImageFormat ToFormat = ImageWrapperModule->GetDefaultOutputFormat(InImage.Format);
74 Вызывает check( ToFormat != EImageFormat::Invalid )
76 Объявляет — bool bHasExtension = FCString::Strchr(FileName,TEXT('.')) != nullptr;
78 Объявляет — FString Scratch;
79 Если ( !bHasExtension || ImageWrapperModule->GetImageFormatFromExtension(FileName) != ToFormat )
81   Объявляет — const TCHAR * Extension = ImageWrapperModule->GetExtension(ToFormat);
83   Записывает в Scratch значение FPaths::GetBaseFilename(FileName, false)
84   Обновляет Scratch операцией += с TEXT('.')
85   Обновляет Scratch операцией += с Extension
86   Записывает в FileName значение *Scratch
89 Объявляет — TArray64<uint8> Buffer;
90 Если ( ! ImageWrapperModule->CompressImage(Buffer,ToFormat,InImage,Quality) )
92   Возвращает false
95 Возвращает FFileHelper::SaveArrayToFile(Buffer,FileName)
```

<a id="sym-1329145"></a>

## FImageUtils::LoadImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 98 · function

```
bool FImageUtils::LoadImage(const TCHAR * Filename,FImage & OutImage)
```

AST · строки 98–107

```
100 Объявляет — TArray64<uint8> Buffer;
101 Если ( ! FFileHelper::LoadFileToArray(Buffer, Filename, FILEREAD_Silent) )
103   Возвращает false
106 Возвращает DecompressImage(Buffer.GetData(),Buffer.Num(),OutImage)
```

<a id="sym-1329146"></a>

## FImageUtils::SaveImageByExtension

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 109 · function

```
bool FImageUtils::SaveImageByExtension(const TCHAR * Filename,const FImageView & InImage,int32 Quality)
```

AST · строки 109–124

```
112 Если ( FCString::Strchr(Filename,TEXT('.')) == nullptr )
114   Возвращает SaveImageAutoFormat(Filename,InImage,Quality)
117 Объявляет — TArray64<uint8> Buffer;
118 Если ( ! CompressImage(Buffer, Filename, InImage,Quality) )
120   Возвращает false
123 Возвращает FFileHelper::SaveArrayToFile(Buffer,Filename)
```

<a id="sym-1329147"></a>

## FImageUtils::DecompressImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 127 · function

```
bool FImageUtils::DecompressImage(const void * InCompressedData,int64 InCompressedSize,FImage & OutImage)
```

AST · строки 127–136

```
129 Объявляет — IImageWrapperModule * ImageWrapperModule = GetOrLoadImageWrapperModule();
130 Если ( ImageWrapperModule == nullptr )
132   Возвращает false
135 Возвращает ImageWrapperModule->DecompressImage(InCompressedData,InCompressedSize,OutImage)
```

<a id="sym-1329148"></a>

## FImageUtils::CompressImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 140 · function

```
bool FImageUtils::CompressImage(TArray64<uint8> & OutData,const TCHAR * ToFormatExtension,const FImageView & InImage,int32 Quality)
```

AST · строки 140–161

```
142 Объявляет — IImageWrapperModule * ImageWrapperModule = GetOrLoadImageWrapperModule();
143 Если ( ImageWrapperModule == nullptr )
145   Возвращает false
148 Объявляет — EImageFormat ToFormat = EImageFormat::Invalid;
150 Если ( ToFormatExtension != nullptr )
152   Записывает в ToFormat значение ImageWrapperModule->GetImageFormatFromExtension(ToFormatExtension)
155 Если ( ToFormat == EImageFormat::Invalid )
157   Записывает в ToFormat значение ImageWrapperModule->GetDefaultOutputFormat(InImage.Format)
160 Возвращает ImageWrapperModule->CompressImage(OutData,ToFormat,InImage,Quality)
```

<a id="sym-1329149"></a>

## FImageUtils::ExportTextureSourceToDDS

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 163 · function

```
bool FImageUtils::ExportTextureSourceToDDS(TArray64<uint8> & OutData,UTexture * Texture,int BlockIndex,int LayerIndex)
```

AST · строки 163–320

```
165 Ветка препроцессора — #if WITH_EDITORONLY_DATA
167   Объявляет — const FTextureSource & Source = Texture->Source;
169   Если ( ! Source.IsValid() )
171     Вызывает UE_LOGF(LogImageUtils,Warning,"ExportTextureSourceToDDS: Texture does not have source (%ls)",*Texture->GetName())
172     Возвращает false
175   Вызывает check( BlockIndex < Source.GetNumBlocks() )
176   Вызывает check( LayerIndex < Source.GetNumLayers() )
178   Объявляет — FTextureSourceBlock Block;
179   Вызывает Source.GetBlock(BlockIndex, Block)
181   Объявляет — int32 SizeX = Block.SizeX;
182   Объявляет — int32 SizeY = Block.SizeY;
183   Объявляет — int32 NumSlices = Block.NumSlices;
184   Объявляет — int32 NumMips = Block.NumMips;
186   Объявляет — int32 Dimension;
187   Объявляет — int32 SizeZ;
188   Объявляет — int32 ArraySize;
189   Объявляет — uint32 CreateFlags = 0;
190   Объявляет — ETextureClass TextureClass = Texture->GetTextureClass();
191   Если ( TextureClass == ETextureClass::TwoD )
193     Записывает в Dimension значение 2
194     Записывает в SizeZ значение 1
195     Записывает в ArraySize значение NumSlices
197   Иначе
197     Если ( TextureClass == ETextureClass::Cube )
199       Записывает в Dimension значение 2
200       Записывает в SizeZ значение 1
206       Объявляет — bool bIsLongLatCubemap = ( NumSlices == 1 );
208       Если ( bIsLongLatCubemap )
211         Вызывает check( NumSlices == 1 )
212         Записывает в ArraySize значение 1
214       Иначе
216         Вызывает check( NumSlices == 6 )
217         Записывает в ArraySize значение 6
218         Записывает в CreateFlags значение UE::DDS::FDDSFile::CREATE_FLAG_CUBEMAP
221     Иначе
221       Если ( TextureClass == ETextureClass::CubeArray )
223         Записывает в Dimension значение 2
224         Записывает в SizeZ значение 1
227         Объявляет — bool bIsLongLatCubemap = Source.IsLongLatCubemap() || (NumSlices%6) != 0;
229         Если ( bIsLongLatCubemap )
232           Записывает в ArraySize значение NumSlices
234         Иначе
236           Вызывает check( (NumSlices%6) == 0 )
237           Записывает в ArraySize значение NumSlices
238           Записывает в CreateFlags значение UE::DDS::FDDSFile::CREATE_FLAG_CUBEMAP
241       Иначе
241         Если ( TextureClass == ETextureClass::Volume )
243           Записывает в Dimension значение 3
244           Записывает в SizeZ значение NumSlices
245           Записывает в ArraySize значение 1
247         Иначе
249           Вызывает checkf(false, TEXT("unexpected TextureClass"))
250           Возвращает false
253   Объявляет — ERawImageFormat::Type RawFormat = FImageCoreUtils::ConvertToRawImageFormat(Source.GetFormat(LayerIndex));
254   Объявляет — EGammaSpace GammaSpace = Source.GetGammaSpace(LayerIndex);
255   Объявляет — UE::DDS::EDXGIFormat DXGIFormat = UE::DDS::DXGIFormatFromRawFormat(RawFormat,GammaSpace);
257   Если ( RawFormat == ERawImageFormat::BGRE8 )
260     Вызывает UE_LOGF(LogImageUtils,Warning,"DDS export to BGRE8 will write the bytes as they were in BGRA, not converted to float linear")
263   Вызывает UE_LOGF(LogImageUtils,Display,"Exporting DDS Dimension=%d SizeX=%d SizeY=%d SizeZ=%d NumMips=%d ArraySize=%d",Dimension, SizeX,SizeY,SizeZ,NumMips,ArraySize)
265   Объявляет — UE::DDS::EDDSError Error;
266   Объявляет — UE::DDS::FDDSFile * DDS = UE::DDS::FDDSFile::CreateEmpty(Dimension, SizeX,SizeY,SizeZ,NumMips,ArraySize, DXGIFormat,CreateFlags, &Error);
267   Если ( DDS == nullptr || Error != UE::DDS::EDDSError::OK )
269     Вызывает UE_LOGF(LogImageUtils,Warning,"FDDSFile::CreateEmpty (Error=%d)",(int)Error)
270     Возвращает false
274   Объявляет — TUniquePtr<UE::DDS::FDDSFile> DDSPtr(DDS);
276   Вызывает check( DDS->Validate() == UE::DDS::EDDSError::OK )
280   Цикл — for(int MipIndex=0;MipIndex<NumMips;MipIndex++)
282     Объявляет — FTextureSource::FMipLock MipLock(FTextureSource::ELockState::ReadOnly,const_cast<FTextureSource *>(&Source),BlockIndex,LayerIndex,MipIndex);
284     Если ( DDS->Dimension == 3 )
286       Вызывает check( DDS->Mips.Num() == DDS->MipCount )
287       Вызывает check( DDS->Mips[MipIndex].Depth == MipLock.Image.NumSlices )
289       Вызывает DDS->FillMip( MipLock.Image, MipIndex )
291     Иначе
294       Вызывает check( DDS->Mips.Num() == DDS->MipCount * NumSlices )
296       Цикл — for(int SliceIndex=0;SliceIndex<NumSlices;SliceIndex++)
298         Объявляет — FImageView MipSlice = MipLock.Image.GetSlice(SliceIndex);
302         Объявляет — int DDSMipIndex = SliceIndex * DDS->MipCount + MipIndex;
304         Вызывает DDS->FillMip( MipSlice, DDSMipIndex )
309   Записывает в Error значение DDS->WriteDDS(OutData)
310   Если ( Error != UE::DDS::EDDSError::OK )
312     Вызывает UE_LOGF(LogImageUtils,Warning,"FDDSFile::WriteDDS failed (Error=%d)",(int)Error)
313     Возвращает false
316   Возвращает true
317   Ветка препроцессора — #else
318     Возвращает false
```

<a id="sym-1329150"></a>

## FImageUtils::ExportRenderTargetToDDS

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 322 · function

```
bool FImageUtils::ExportRenderTargetToDDS(TArray64<uint8> & OutData,UTextureRenderTarget * TexRT)
```

AST с фрагментами · строки 322–427

```
324 Объявляет — FImage Image;
325 Если ( ! GetRenderTargetImage(TexRT,Image) )
327   Вызывает UE_LOGF(LogImageUtils,Warning,"ExportRenderTargetToDDS : GetRenderTargetImage failed")
328   Возвращает false
332 Объявляет — ETextureClass TexRTClass = TexRT->GetRenderTargetTextureClass();
333 Вызывает check( TexRTClass != ETextureClass::Invalid && TexRTClass != ETextureClass::RenderTarget )
334 Объявляет — bool bIsCube = TexRTClass == ETextureClass::Cube || TexRTClass == ETextureClass::CubeArray;
336 Объявляет — int64 SizeX = FMath::RoundToInt64( TexRT->GetSurfaceWidth() );
337 Объявляет — int64 SizeY = FMath::RoundToInt64( TexRT->GetSurfaceHeight() );
338 Объявляет — int64 TexRT_SizeZ = FMath::RoundToInt64( TexRT->GetSurfaceDepth() );
339 Объявляет — int64 TexRT_ArraySize = TexRT->GetSurfaceArraySize();
342 Объявляет — int32 NumMips = 1;
344 Объявляет — int32 Dimension;
345 Объявляет — int32 SizeZ;
346 Объявляет — int32 ArraySize;
347 Объявляет — uint32 CreateFlags = 0;
348 Если ( TexRT_SizeZ <= 1 && !bIsCube )
350   Записывает в Dimension значение 2
351   Записывает в SizeZ значение 1
352   Записывает в ArraySize значение TexRT_ArraySize ? TexRT_ArraySize : 1
354 Иначе
354   Если ( bIsCube )
356     Записывает в Dimension значение 2
357     Записывает в SizeZ значение 1
359     Вызывает check( TexRT_ArraySize == 6 )
360     Записывает в ArraySize значение 6
361     Записывает в CreateFlags значение UE::DDS::FDDSFile::CREATE_FLAG_CUBEMAP
363   Иначе
363     Если ( TexRT_SizeZ > 1 )
365       Записывает в Dimension значение 3
366       Записывает в SizeZ значение TexRT_SizeZ
367       Записывает в ArraySize значение 1
369     Иначе
371       Вызывает checkf(false, TEXT("unexpected TextureClass"))
372       Возвращает false
375 Объявляет — UE::DDS::EDXGIFormat DXGIFormat = UE::DDS::DXGIFormatFromRawFormat(Image.Format,Image.GammaSpace);
377 Вызывает UE_LOG(LogImageUtils,Display,TEXT("Exporting DDS Dimension=%d SizeX=%" INT64_FMT " SizeY=%" INT64_FMT " SizeZ=%d NumMips=%d ArraySize=%d"),Dimension, SizeX,SizeY,SizeZ,NumMips,ArraySize)
379 Объявляет — UE::DDS::EDDSError Error;
380 Объявляет — UE::DDS::FDDSFile * DDS = UE::DDS::FDDSFile::CreateEmpty(Dimension, SizeX,SizeY,SizeZ,NumMips,ArraySize, DXGIFormat,CreateFlags, &Error);
381 Если ( DDS == nullptr || Error != UE::DDS::EDDSError::OK )
383   Вызывает UE_LOGF(LogImageUtils,Warning,"FDDSFile::CreateEmpty (Error=%d)",(int)Error)
384   Возвращает false
388 Объявляет — TUniquePtr<UE::DDS::FDDSFile> DDSPtr(DDS);
390 Вызывает check( DDS->Validate() == UE::DDS::EDDSError::OK )
393 Объявляет — const int32 MipIndex = 0;
395 Если ( DDS->Dimension == 3 )
397   Вызывает check( DDS->Mips.Num() == DDS->MipCount )
398   Вызывает check( DDS->Mips[MipIndex].Depth == Image.NumSlices )
400   Вызывает DDS->FillMip( Image, MipIndex )
402 Иначе
405   Вызывает check( DDS->Mips.Num() == DDS->MipCount * Image.NumSlices )
407   Цикл — for(int SliceIndex=0;SliceIndex<Image.NumSlices;SliceIndex++)
409     Объявляет — FImageView MipSlice = Image.GetSlice(SliceIndex);
413     Объявляет — int DDSMipIndex = SliceIndex * DDS->MipCount + MipIndex;
415     Вызывает DDS->FillMip( MipSlice, DDSMipIndex )
419 Записывает в Error значение DDS->WriteDDS(OutData)
420 Если ( Error != UE::DDS::EDDSError::OK )
422   Вызывает UE_LOGF(LogImageUtils,Warning,"FDDSFile::WriteDDS failed (Error=%d)",(int)Error)
423   Возвращает false
426 Возвращает true
```

<a id="sym-1329151"></a>

## FImageUtils::GetRawData

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 429 · function

```
bool FImageUtils::GetRawData(UTextureRenderTarget2D * TexRT,TArray64<uint8> & RawData)
```

AST · строки 429–443

```
433 Вызывает RawData.Empty()
435 Объявляет — FImage Image;
436 Если ( ! GetRenderTargetImage(TexRT,Image) )
438   Возвращает false
441 Записывает в RawData значение MoveTemp(Image.RawData)
442 Возвращает true
```

<a id="sym-1329152"></a>

## FImageUtils::GetRenderTargetImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 445 · function

```
bool FImageUtils::GetRenderTargetImage(UTextureRenderTarget * TexRT,FImage & Image)
```

AST · строки 445–448

```
447 Возвращает GetRenderTargetImage(TexRT,Image,FIntRect(0,0,0,0))
```

<a id="sym-1329153"></a>

## FImageUtils::GetRenderTargetImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 450 · function

```
bool FImageUtils::GetRenderTargetImage(UTextureRenderTarget * TexRT,FImage & OutImage,const FIntRect & InRectOrZero)
```

AST · строки 450–603

```
452 Записывает в OutImage значение FImage()
454 Объявляет — FRenderTarget* RenderTarget = TexRT->GameThread_GetRenderTargetResource();
455 Объявляет — EPixelFormat RTFormat = TexRT->GetFormat();
457 Объявляет — ERawImageFormat::Type ReadFormat = UTextureRenderTarget::GetReadPixelsFormat(RTFormat,false);
460 Объявляет — ETextureClass TexRTClass = TexRT->GetRenderTargetTextureClass();
461 Вызывает check( TexRTClass != ETextureClass::Invalid && TexRTClass != ETextureClass::RenderTarget )
462 Объявляет — bool bIsCube = TexRTClass == ETextureClass::Cube || TexRTClass == ETextureClass::CubeArray;
464 Объявляет — int64 TexRT_SizeX = FMath::RoundToInt64( TexRT->GetSurfaceWidth() );
465 Объявляет — int64 TexRT_SizeY = FMath::RoundToInt64( TexRT->GetSurfaceHeight() );
466 Объявляет — int64 TexRT_SizeZ = FMath::RoundToInt64( TexRT->GetSurfaceDepth() );
467 Объявляет — int64 TexRT_ArraySize = TexRT->GetSurfaceArraySize();
469 Если ( TexRT_SizeX <= 0 || TexRT_SizeY <= 0 )
471   Возвращает false
474 Объявляет — int64 NumSlices;
475 Если ( bIsCube )
477   Вызывает check( TexRT_SizeZ == 0 )
478   Вызывает check( TexRT_ArraySize == 6 )
479   Записывает в NumSlices значение 6
481 Иначе
481   Если ( TexRT_SizeZ != 0 )
483     Вызывает check( TexRT_ArraySize == 0 )
484     Записывает в NumSlices значение TexRT_SizeZ
486   Иначе
486     Если ( TexRT_ArraySize != 0 )
488       Вызывает check( TexRT_SizeZ == 0 )
489       Записывает в NumSlices значение TexRT_ArraySize
491     Иначе
494       Записывает в NumSlices значение 1
501 Объявляет — FReadSurfaceDataFlags ReadFlags(RCM_MinMax, CubeFace_MAX);
503 Объявляет — FIntRect Rect = InRectOrZero;
504 Если (InRectOrZero == FIntRect(0, 0, 0, 0))
506   Записывает в Rect значение FIntRect(0, 0, TexRT_SizeX, TexRT_SizeY)
509 Объявляет — int64 RectSizeX = Rect.Width();
510 Объявляет — int64 RectSizeY = Rect.Height();
511 Если ( ! ensure( Rect.Min.X >= 0 && Rect.Min.Y >= 0 && Rect.Max.X <= TexRT_SizeX && Rect.Max.Y <= TexRT_SizeY && RectSizeX >= 0 && RectSizeY >= 0 ) )
515   Возвращает false
517 Если ( RectSizeX == 0 || RectSizeY == 0 )
519   Возвращает false
522 Если ( ReadFormat == ERawImageFormat::RGBA16F )
527   Вызывает OutImage.Init(RectSizeX,RectSizeY,NumSlices,ERawImageFormat::RGBA16F,EGammaSpace::Linear)
529   Объявляет — TArray<FFloat16Color> Colors;
531   Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices; ++SliceIndex)
533     Вызывает ReadFlags.SetCubeFace( bIsCube ? (ECubeFace)(SliceIndex % 6) : CubeFace_MAX)
534     Вызывает ReadFlags.SetArrayIndex(bIsCube ? (SliceIndex/6) : SliceIndex)
536     Если ( ! RenderTarget->ReadFloat16Pixels(Colors,ReadFlags,Rect) )
538       Возвращает false
541     Объявляет — FImageView ImageSlice = OutImage.GetSlice(SliceIndex);
542     Вызывает check( ImageSlice.GetImageSizeBytes() == Colors.Num() * sizeof(Colors[0]) )
543     Вызывает memcpy( ImageSlice.RawData, Colors.GetData(), ImageSlice.GetImageSizeBytes() )
546 Иначе
546   Если ( ReadFormat == ERawImageFormat::BGRA8 )
550     Объявляет — EGammaSpace GammaSpace = TexRT->IsSRGB() ? EGammaSpace::sRGB : EGammaSpace::Linear;
552     Вызывает OutImage.Init(RectSizeX,RectSizeY,NumSlices,ERawImageFormat::BGRA8,GammaSpace)
557     Вызывает ReadFlags.SetLinearToGamma( GammaSpace == EGammaSpace::sRGB )
559     Объявляет — TArray<FColor> Colors;
561     Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices; ++SliceIndex)
563       Вызывает ReadFlags.SetCubeFace( bIsCube ? (ECubeFace)(SliceIndex % 6) : CubeFace_MAX)
564       Вызывает ReadFlags.SetArrayIndex(bIsCube ? (SliceIndex/6) : SliceIndex)
566       Если ( ! RenderTarget->ReadPixels(Colors,ReadFlags,Rect) )
568         Возвращает false
571       Объявляет — FImageView ImageSlice = OutImage.GetSlice(SliceIndex);
572       Вызывает check( ImageSlice.GetImageSizeBytes() == Colors.Num() * sizeof(Colors[0]) )
573       Вызывает memcpy( ImageSlice.RawData, Colors.GetData(), ImageSlice.GetImageSizeBytes() )
576   Иначе
576     Если ( ReadFormat == ERawImageFormat::RGBA32F )
578       Вызывает OutImage.Init(RectSizeX,RectSizeY,NumSlices,ERawImageFormat::RGBA32F,EGammaSpace::Linear)
580       Объявляет — TArray<FLinearColor> Colors;
582       Цикл — for (int32 SliceIndex = 0; SliceIndex < NumSlices; ++SliceIndex)
584         Вызывает ReadFlags.SetCubeFace( bIsCube ? (ECubeFace)(SliceIndex % 6) : CubeFace_MAX)
585         Вызывает ReadFlags.SetArrayIndex(bIsCube ? (SliceIndex/6) : SliceIndex)
587         Если ( ! RenderTarget->ReadLinearColorPixels(Colors,ReadFlags,Rect) )
589           Возвращает false
592         Объявляет — FImageView ImageSlice = OutImage.GetSlice(SliceIndex);
593         Вызывает check( ImageSlice.GetImageSizeBytes() == Colors.Num() * sizeof(Colors[0]) )
594         Вызывает memcpy( ImageSlice.RawData, Colors.GetData(), ImageSlice.GetImageSizeBytes() )
597     Иначе
599       Вызывает check(0)
602 Возвращает true
```

<a id="sym-1329154"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 607 · function

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArray<FColor> & SrcData,int32 DstWidth,int32 DstHeight,TArray<FColor> & DstData,bool bResizeSRGBinLinearSpace,bool bForceOpaqueOutput)
```

AST · строки 607–614

```
609 Объявляет — int64 Num = (int64)DstWidth*DstHeight;
610 Вызывает DstData.Empty(Num)
611 Вызывает DstData.AddZeroed(Num)
613 Вызывает ImageResize(SrcWidth, SrcHeight, TArrayView<const FColor>(SrcData), DstWidth, DstHeight, TArrayView<FColor>(DstData), bResizeSRGBinLinearSpace, bForceOpaqueOutput)
```

<a id="sym-1329155"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 617 · function

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArrayView<const FColor> & SrcData,int32 DstWidth,int32 DstHeight,const TArrayView<FColor> & DstData,bool bResizeSRGBinLinearSpace,bool bForceOpaqueOutput)
```

AST · строки 617–640

```
619 Вызывает check(SrcData.Num() >= (int64)SrcWidth * SrcHeight)
620 Вызывает check(DstData.Num() >= (int64)DstWidth * DstHeight)
622 Если ( SrcData.Num() == 0 || DstData.Num() == 0 )
624   Завершает вызов без значения
629 Объявляет — EGammaSpace Gamma = bResizeSRGBinLinearSpace ? EGammaSpace::sRGB : EGammaSpace::Linear;
631 Объявляет — FImageView SrcImage(&SrcData[0],SrcWidth,SrcHeight,Gamma);
632 Объявляет — FImageView DstImage(&DstData[0],DstWidth,DstHeight,Gamma);
634 Вызывает FImageCore::ResizeImage(SrcImage,DstImage)
636 Если ( bForceOpaqueOutput )
638   Вызывает FImageCore::SetAlphaOpaque(DstImage)
```

<a id="sym-1329156"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 643 · function

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArray64<FLinearColor> & SrcData,int32 DstWidth,int32 DstHeight,TArray64<FLinearColor> & DstData)
```

AST · строки 643–650

```
645 Объявляет — int64 Num = (int64)DstWidth*DstHeight;
646 Вызывает DstData.Empty(Num)
647 Вызывает DstData.AddZeroed(Num)
649 Вызывает ImageResize(SrcWidth, SrcHeight, TArrayView64<const FLinearColor>(SrcData), DstWidth, DstHeight, TArrayView64<FLinearColor>(DstData))
```

<a id="sym-1329157"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 653 · function

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArrayView64<const FLinearColor> & SrcData,int32 DstWidth,int32 DstHeight,const TArrayView64<FLinearColor> & DstData)
```

AST · строки 653–667

```
655 Вызывает check(SrcData.Num() >= (int64)SrcWidth * SrcHeight)
656 Вызывает check(DstData.Num() >= (int64)DstWidth * DstHeight)
658 Если ( SrcData.Num() == 0 || DstData.Num() == 0 )
660   Завершает вызов без значения
663 Объявляет — FImageView SrcImage(&SrcData[0],SrcWidth,SrcHeight);
664 Объявляет — FImageView DstImage(&DstData[0],DstWidth,DstHeight);
666 Вызывает FImageCore::ResizeImage(SrcImage,DstImage)
```

<a id="sym-1329158"></a>

## FImageUtils::CreateTexture2D

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 682 · function

```
UTexture2D * FImageUtils::CreateTexture2D(int32 SrcWidth,int32 SrcHeight,const TArray<FColor> & SrcData,UObject * Outer,const FString & Name,const EObjectFlags & Flags,const FCreateTexture2DParameters & InParams)
```

AST · строки 682–741

```
684 Ветка препроцессора — #if WITH_EDITOR
685   Объявляет — UTexture2D* Tex2D;
687   Записывает в Tex2D значение NewObject<UTexture2D>(Outer, FName(*Name), Flags)
688   Вызывает Tex2D->Source.Init(SrcWidth, SrcHeight, /*NumSlices=*/ 1, /*NumMips=*/ 1, TSF_BGRA8)
691   Объявляет — uint8 AlphaOr = InParams.bUseAlpha ? 0 : 0xFF;
694   Объявляет — uint8* MipData = Tex2D->Source.LockMip(0);
695   Цикл — for( int32 y=0; y<SrcHeight; y++ )
698     Объявляет — uint8* DestPtr = &MipData[(int64) y * SrcWidth * sizeof(FColor)];
699     Объявляет — const FColor* SrcPtr = &SrcData[(int64) y * SrcWidth];
700     Цикл — for( int32 x=0; x<SrcWidth; x++ )
702       Записывает в *DestPtr++ значение SrcPtr->B
703       Записывает в *DestPtr++ значение SrcPtr->G
704       Записывает в *DestPtr++ значение SrcPtr->R
705       Записывает в *DestPtr++ значение SrcPtr->A | AlphaOr
706       Операция — SrcPtr++
709   Вызывает Tex2D->Source.UnlockMip(0)
712   Если (InParams.SourceGuidHash.IsValid())
714     Вызывает Tex2D->Source.SetId(InParams.SourceGuidHash, true)
718   Записывает в Tex2D->SRGB значение InParams.bSRGB
719   Записывает в Tex2D->CompressionSettings значение InParams.CompressionSettings
720   Записывает в Tex2D->MipGenSettings значение InParams.MipGenSettings
721   Если ( !InParams.bUseAlpha )
723     Записывает в Tex2D->CompressionNoAlpha значение true
725   Записывает в Tex2D->DeferCompression значение InParams.bDeferCompression
726   Если (InParams.TextureGroup != TEXTUREGROUP_MAX)
728     Записывает в Tex2D->LODGroup значение InParams.TextureGroup
731   Записывает в Tex2D->VirtualTextureStreaming значение InParams.bVirtualTexture
733   Вызывает Tex2D->SetModernSettingsForNewOrChangedTexture()
735   Вызывает Tex2D->PostEditChange()
736   Возвращает Tex2D
737   Ветка препроцессора — #else
738     Вызывает UE_LOGF(LogImageUtils, Fatal,"CreateTexture2D not supported without WITH_EDITOR.")
739     Возвращает nullptr
```

<a id="sym-1329159"></a>

## FImageUtils::CreateTexture

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 743 · function

```
UTexture * FImageUtils::CreateTexture(ETextureClass TextureClass,const FImageView & Image,UObject * Outer,const FString & Name,EObjectFlags Flags,bool DoPostEditChange)
```

AST · строки 743–788

```
745 Ветка препроцессора — #if WITH_EDITOR
746   Объявляет — UTexture * Tex;
748   Выбор ветви — switch(TextureClass)
750     Ветка ETextureClass::TwoD
751       Записывает в Tex значение NewObject<UTexture2D>(Outer, FName(*Name), Flags)
752       Выходит из ближайшего цикла или switch — break;
753     Ветка ETextureClass::Cube
754       Записывает в Tex значение NewObject<UTextureCube>(Outer, FName(*Name), Flags)
755       Выходит из ближайшего цикла или switch — break;
756     Ветка ETextureClass::Array
757       Записывает в Tex значение NewObject<UTexture2DArray>(Outer, FName(*Name), Flags)
758       Выходит из ближайшего цикла или switch — break;
759     Ветка ETextureClass::CubeArray
760       Записывает в Tex значение NewObject<UTextureCubeArray>(Outer, FName(*Name), Flags)
761       Выходит из ближайшего цикла или switch — break;
762     Ветка ETextureClass::Volume
763       Записывает в Tex значение NewObject<UVolumeTexture>(Outer, FName(*Name), Flags)
764       Выходит из ближайшего цикла или switch — break;
765     Ветка default
766       Вызывает UE_LOGF(LogImageUtils, Fatal,"CreateTexture invalid TextureClass.")
767       Возвращает nullptr
770   Вызывает Tex->Source.Init(Image)
772   Вызывает Tex->SetModernSettingsForNewOrChangedTexture()
774   Если ( DoPostEditChange )
780     Вызывает Tex->PostEditChange()
783   Возвращает Tex
784   Ветка препроцессора — #else
785     Вызывает UE_LOGF(LogImageUtils, Fatal,"CreateTexture not supported without WITH_EDITOR.")
786     Возвращает nullptr
```

<a id="sym-1329160"></a>

## FImageUtils::CropAndScaleImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 790 · function

```
void FImageUtils::CropAndScaleImage(int32 SrcWidth,int32 SrcHeight,int32 DesiredWidth,int32 DesiredHeight,const TArray<FColor> & SrcData,TArray<FColor> & DstData)
```

AST · строки 790–846

```
795 Объявляет — float DesiredAspectRatio = (float)DesiredWidth/(float)DesiredHeight;
797 Объявляет — float MaxHeight = (float)SrcWidth / DesiredAspectRatio;
798 Объявляет — float MaxWidth = (float)SrcWidth;
800 Если ( MaxHeight > (float)SrcHeight)
802   Записывает в MaxHeight значение (float)SrcHeight
803   Записывает в MaxWidth значение MaxHeight * DesiredAspectRatio
807 Объявляет — int32 CropWidth = FMath::FloorToInt(MaxWidth);
808 Объявляет — int32 CropHeight = FMath::FloorToInt(MaxHeight);
811 Объявляет — TArray<FColor> CroppedData;
812 Вызывает CroppedData.AddUninitialized(CropWidth*CropHeight)
814 Объявляет — int32 CroppedSrcTop = 0;
815 Объявляет — int32 CroppedSrcLeft = 0;
818 Если ( CropHeight < SrcHeight )
820   Записывает в CroppedSrcTop значение ( SrcHeight - CropHeight ) / 2
824 Если ( CropWidth < SrcWidth )
826   Записывает в CroppedSrcLeft значение ( SrcWidth - CropWidth ) / 2
829 Объявляет — const int32 DataSize = sizeof(FColor);
832 Цикл — for (int32 Row = 0; Row < CropHeight; Row++)
835   Объявляет — int32 SrcPixelIndex = (CroppedSrcTop+Row)*SrcWidth + CroppedSrcLeft;
836   Объявляет — const void* SrcPtr = &(SrcData[SrcPixelIndex]);
837   Объявляет — void* DstPtr = &(CroppedData[Row*CropWidth]);
838   Вызывает FMemory::Memcpy(DstPtr, SrcPtr, CropWidth*DataSize)
842 Вызывает DstData.AddUninitialized(DesiredWidth*DesiredHeight)
845 Вызывает FImageUtils::ImageResize( MaxWidth, MaxHeight, CroppedData, DesiredWidth, DesiredHeight, DstData, true, true )
```

<a id="sym-1329161"></a>

## FImageUtils::ThumbnailCompressImageArray

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 848 · function

```
void FImageUtils::ThumbnailCompressImageArray(int32 ImageWidth,int32 ImageHeight,const TArray<FColor> & SrcData,TArray<uint8> & DstData)
```

AST · строки 848–873

```
850 Объявляет — FObjectThumbnail TempThumbnail;
851 Вызывает TempThumbnail.SetImageSize( ImageWidth, ImageHeight )
852 Объявляет — TArray<uint8>& ThumbnailByteArray = TempThumbnail.AccessImageData();
855 Объявляет — int32 MemorySize = ImageWidth*ImageHeight*sizeof(FColor);
856 Вызывает ThumbnailByteArray.AddUninitialized(MemorySize)
857 Вызывает FMemory::Memcpy(ThumbnailByteArray.GetData(), SrcData.GetData(), MemorySize)
859 Объявляет — FColor * MutableSrcData = (FColor *)ThumbnailByteArray.GetData();
863 Цикл — for (int32 Index = 0; Index < ImageWidth*ImageHeight; Index++ )
865   Объявляет — uint8 TempRed = MutableSrcData[Index].R;
866   Записывает в MutableSrcData[Index].R значение MutableSrcData[Index].B
867   Записывает в MutableSrcData[Index].B значение TempRed
871 Вызывает TempThumbnail.CompressImageData()
872 Записывает в DstData значение TempThumbnail.AccessCompressedImageData()
```

<a id="sym-1329162"></a>

## FImageUtils::PNGCompressImageArray

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 875 · function

```
void FImageUtils::PNGCompressImageArray(int32 ImageWidth,int32 ImageHeight,const TArrayView64<const FColor> & SrcData,TArray64<uint8> & DstData)
```

AST · строки 875–885

```
877 Вызывает DstData.Reset()
879 Если (SrcData.Num() > 0 && ImageWidth > 0 && ImageHeight > 0)
881   Объявляет — FImageView Image((void *)SrcData.GetData(),ImageWidth,ImageHeight, ERawImageFormat::BGRA8);
883   Вызывает CompressImage(DstData,TEXT("png"),Image)
```

<a id="sym-1329163"></a>

## FImageUtils::CreateCheckerboardTexture

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 887 · function

```
UTexture2D * FImageUtils::CreateCheckerboardTexture(FColor ColorOne,FColor ColorTwo,int32 CheckerSize)
```

AST · строки 887–921

```
889 Записывает в CheckerSize значение FMath::Min<uint32>( FMath::RoundUpToPowerOfTwo(CheckerSize), 4096 )
890 Объявляет — const int32 HalfPixelNum = CheckerSize >> 1;
893 Объявляет — UTexture2D* CheckerboardTexture = UTexture2D::CreateTransient(CheckerSize, CheckerSize, PF_B8G8R8A8);
896 Объявляет — FColor* MipData = reinterpret_cast<FColor*>( CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE) );
899 Цикл — for ( int32 RowNum = 0; RowNum < CheckerSize; ++RowNum )
901   Цикл — for ( int32 ColNum = 0; ColNum < CheckerSize; ++ColNum )
903     Объявляет — FColor& CurColor = MipData[( ColNum + ( RowNum * CheckerSize ) )];
905     Если ( ColNum < HalfPixelNum )
907       Записывает в CurColor значение ( RowNum < HalfPixelNum ) ? ColorOne : ColorTwo
909     Иначе
911       Записывает в CurColor значение ( RowNum < HalfPixelNum ) ? ColorTwo : ColorOne
917 Вызывает CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
918 Вызывает CheckerboardTexture->UpdateResource()
920 Возвращает CheckerboardTexture
```

<a id="sym-1329164"></a>

## FImageUtils::CreateCheckerboardTexture2DArray

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 923 · function

```
UTexture2DArray * FImageUtils::CreateCheckerboardTexture2DArray(FColor ColorOne,FColor ColorTwo,int32 CheckerSize,int32 ArraySize)
```

AST · строки 923–951

```
925 Записывает в CheckerSize значение FMath::Min<uint32>(FMath::RoundUpToPowerOfTwo(CheckerSize), 4096)
926 Объявляет — const int32 HalfCheckerSize = CheckerSize >> 1;
929 Объявляет — UTexture2DArray* CheckerboardTexture = UTexture2DArray::CreateTransient(CheckerSize, CheckerSize, ArraySize, PF_B8G8R8A8);
932 Объявляет — FColor* MipData = reinterpret_cast<FColor*>(CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
935 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArraySize; ArrayIndex++)
937   Цикл — for (int32 RowIndex = 0; RowIndex < CheckerSize; RowIndex++)
939     Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CheckerSize; ColumnIndex++)
941       Записывает в *MipData++ значение ColumnIndex < HalfCheckerSize == RowIndex < HalfCheckerSize ? ColorOne : ColorTwo
947 Вызывает CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
948 Вызывает CheckerboardTexture->UpdateResource()
950 Возвращает CheckerboardTexture
```

<a id="sym-1329165"></a>

## FImageUtils::CreateCheckerboardCubeTexture

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 953 · function

```
UTextureCube * FImageUtils::CreateCheckerboardCubeTexture(FColor ColorOne,FColor ColorTwo,int32 CheckerSize)
```

AST · строки 953–991

```
955 Записывает в CheckerSize значение FMath::Min<uint32>(FMath::RoundUpToPowerOfTwo(CheckerSize), 4096)
956 Объявляет — const int32 HalfPixelNum = CheckerSize >> 1;
959 Объявляет — UTextureCube* CheckerboardTexture = UTextureCube::CreateTransient(CheckerSize, CheckerSize, PF_B8G8R8A8);
962 Объявляет — FColor* MipData = reinterpret_cast<FColor*>(CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
965 Цикл — for (int32 Face = 0; Face < 6; ++Face)
967   Цикл — for (int32 RowNum = 0; RowNum < CheckerSize; ++RowNum)
969     Цикл — for (int32 ColNum = 0; ColNum < CheckerSize; ++ColNum)
971       Объявляет — FColor& CurColor = MipData[(ColNum + (RowNum * CheckerSize))];
973       Если (ColNum < HalfPixelNum)
975         Записывает в CurColor значение (RowNum < HalfPixelNum) ? ColorOne : ColorTwo
977       Иначе
979         Записывает в CurColor значение (RowNum < HalfPixelNum) ? ColorTwo : ColorOne
983   Обновляет MipData операцией += с CheckerSize * CheckerSize
987 Вызывает CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
988 Вызывает CheckerboardTexture->UpdateResource()
990 Возвращает CheckerboardTexture
```

<a id="sym-1329166"></a>

## FImageUtils::CreateCheckerboardTextureCubeArray

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 993 · function

```
UTextureCubeArray * FImageUtils::CreateCheckerboardTextureCubeArray(FColor ColorOne,FColor ColorTwo,int32 CheckerSize,int32 ArraySize)
```

AST · строки 993–1024

```
995 Записывает в CheckerSize значение FMath::Min<uint32>(FMath::RoundUpToPowerOfTwo(CheckerSize), 4096)
996 Объявляет — const int32 HalfCheckerSize = CheckerSize >> 1;
999 Объявляет — UTextureCubeArray* CheckerboardTexture = UTextureCubeArray::CreateTransient(CheckerSize, CheckerSize, ArraySize, PF_B8G8R8A8);
1002 Объявляет — FColor* MipData = reinterpret_cast<FColor*>(CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
1005 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArraySize; ArrayIndex++)
1007   Цикл — for (int32 FaceIndex = 0; FaceIndex < 6; FaceIndex++)
1009     Цикл — for (int32 RowIndex = 0; RowIndex < CheckerSize; RowIndex++)
1011       Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CheckerSize; ColumnIndex++)
1013         Записывает в *MipData++ значение ColumnIndex < HalfCheckerSize == RowIndex < HalfCheckerSize ? ColorOne : ColorTwo
1020 Вызывает CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
1021 Вызывает CheckerboardTexture->UpdateResource()
1023 Возвращает CheckerboardTexture
```

<a id="sym-1329167"></a>

## FImageUtils::CreateCheckerboardVolumeTexture

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1026 · function

```
UVolumeTexture * FImageUtils::CreateCheckerboardVolumeTexture(FColor ColorOne,FColor ColorTwo,int32 CheckerSize)
```

AST · строки 1026–1054

```
1028 Записывает в CheckerSize значение FMath::Min<uint32>(FMath::RoundUpToPowerOfTwo(CheckerSize), 4096)
1029 Объявляет — const int32 HalfCheckerSize = CheckerSize >> 1;
1032 Объявляет — UVolumeTexture* CheckerboardTexture = UVolumeTexture::CreateTransient(CheckerSize, CheckerSize, CheckerSize, PF_B8G8R8A8);
1035 Объявляет — FColor* MipData = reinterpret_cast<FColor*>(CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
1038 Цикл — for (int32 SliceIndex = 0; SliceIndex < CheckerSize; SliceIndex++)
1040   Цикл — for (int32 RowIndex = 0; RowIndex < CheckerSize; RowIndex++)
1042     Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CheckerSize; ColumnIndex++)
1044       Записывает в *MipData++ значение ColumnIndex < HalfCheckerSize == RowIndex < HalfCheckerSize ? ColorOne : ColorTwo
1050 Вызывает CheckerboardTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
1051 Вызывает CheckerboardTexture->UpdateResource()
1053 Возвращает CheckerboardTexture
```

<a id="sym-1329168"></a>

## FHDRExportHelper::ExportHDR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1076 · function

```
bool FHDRExportHelper::ExportHDR(UTextureCube * TexCube,FArchive & Ar)
```

AST · строки 1076–1092

```
1078 Вызывает check(TexCube != nullptr)
1081 Объявляет — TArray64<uint8> RawData;
1082 Объявляет — bool bUnwrapSuccess = CubemapHelpers::GenerateLongLatUnwrap(TexCube, RawData, Size, Format);
1083 Объявляет — bool bAcceptableFormat = (Format == PF_B8G8R8A8 || Format == PF_FloatRGBA);
1084 Если (bUnwrapSuccess == false || bAcceptableFormat == false)
1086   Возвращает false
1089 Вызывает WriteHDRImage(RawData, Ar)
1091 Возвращает true
```

<a id="sym-1329169"></a>

## FHDRExportHelper::ExportHDR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1102 · function

```
bool FHDRExportHelper::ExportHDR(UTextureRenderTargetCube * TexCube,FArchive & Ar)
```

AST · строки 1102–1118

```
1104 Вызывает check(TexCube != nullptr)
1107 Объявляет — TArray64<uint8> RawData;
1108 Объявляет — bool bUnwrapSuccess = CubemapHelpers::GenerateLongLatUnwrap(TexCube, RawData, Size, Format);
1109 Объявляет — bool bAcceptableFormat = (Format == PF_B8G8R8A8 || Format == PF_FloatRGBA);
1110 Если (bUnwrapSuccess == false || bAcceptableFormat == false)
1112   Возвращает false
1115 Вызывает WriteHDRImage(RawData, Ar)
1117 Возвращает true
```

<a id="sym-1329170"></a>

## FHDRExportHelper::WriteScanLine

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1121 · function

```
void FHDRExportHelper::WriteScanLine(FArchive & Ar,const TArray<uint8> & ScanLine)
```

AST · строки 1121–1169

```
1123 Объявляет — const uint8* LineEnd = ScanLine.GetData() + ScanLine.Num();
1124 Объявляет — const uint8* LineSource = ScanLine.GetData();
1125 Объявляет — TArray<uint8> Output;
1126 Вызывает Output.Reserve(ScanLine.Num() * 2)
1127 Цикл с условием — while (LineSource < LineEnd)
1129   Объявляет — int32 CurrentPos = 0;
1130   Объявляет — int32 NextPos = 0;
1131   Объявляет — int32 CurrentRunLength = 0;
1132   Цикл с условием — while (CurrentRunLength <= 4 && NextPos < 128 && LineSource + NextPos < LineEnd)
1134     Записывает в CurrentPos значение NextPos
1135     Записывает в CurrentRunLength значение 0
1136     Цикл с условием — while (CurrentRunLength < 127 && CurrentPos + CurrentRunLength < 128 && LineSource + NextPos < LineEnd && LineSource[CurrentPos] == LineSource[NextPos])
1138       Операция — NextPos++
1139       Операция — CurrentRunLength++
1143   Если (CurrentRunLength > 4)
1146     Если (CurrentPos > 0)
1148       Вызывает Output.Add(CurrentPos)
1149       Цикл — for (int32 i = 0; i < CurrentPos; i++)
1151         Вызывает Output.Add(LineSource[i])
1154     Вызывает Output.Add((uint8)(128 + CurrentRunLength))
1155     Вызывает Output.Add(LineSource[CurrentPos])
1157   Иначе
1160     Вызывает Output.Add((uint8)(NextPos))
1161     Цикл — for (int32 i = 0; i < NextPos; i++)
1163       Вызывает Output.Add((uint8)(LineSource[i]))
1166   Обновляет LineSource операцией += с NextPos
1168 Вызывает Ar.Serialize(Output.GetData(), Output.Num())
```

<a id="sym-1329171"></a>

## FHDRExportHelper::WriteHDRBits

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1172 · function

```
void FHDRExportHelper::WriteHDRBits(FArchive & Ar,TSourceColorType * SourceTexels)
```

AST · строки 1172–1215

```
1174 Объявляет — const int32 NumChannels = 4;
1175 Объявляет — const int32 SizeX = Size.X;
1176 Объявляет — const int32 SizeY = Size.Y;
1177 Объявляет — TArray<uint8> ScanLine[NumChannels];
1178 Цикл — for (int32 Channel = 0; Channel < NumChannels; Channel++)
1180   Вызывает ScanLine[Channel].Reserve(SizeX)
1183 Цикл — for (int32 y = 0; y < SizeY; y++)
1186   Объявляет — uint8 RLEheader[4];
1187   Записывает в RLEheader[0] значение 2
1188   Записывает в RLEheader[1] значение 2
1189   Записывает в RLEheader[2] значение SizeX >> 8
1190   Записывает в RLEheader[3] значение SizeX & 0xFF
1191   Вызывает Ar.Serialize(&RLEheader[0], sizeof(RLEheader))
1193   Цикл — for (int32 Channel = 0; Channel < NumChannels; Channel++)
1195     Вызывает ScanLine[Channel].Reset()
1198   Цикл — for (int32 x = 0; x < SizeX; x++)
1200     Объявляет — FLinearColor LinearColor(*SourceTexels);
1201     Объявляет — FColor RGBEColor = LinearColor.ToRGBE();
1203     Вызывает ScanLine[0].Add(RGBEColor.R)
1204     Вызывает ScanLine[1].Add(RGBEColor.G)
1205     Вызывает ScanLine[2].Add(RGBEColor.B)
1206     Вызывает ScanLine[3].Add(RGBEColor.A)
1207     Операция — SourceTexels++
1210   Цикл — for (int32 Channel = 0; Channel < NumChannels; Channel++)
1212     Вызывает WriteScanLine(Ar, ScanLine[Channel])
```

<a id="sym-1329172"></a>

## FHDRExportHelper::WriteHDRHeader

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1217 · function

```
void FHDRExportHelper::WriteHDRHeader(FArchive & Ar)
```

AST · строки 1217–1225

```
1219 Объявляет — const int32 MaxHeaderSize = 256;
1220 Объявляет — char Header[MAX_SPRINTF];
1221 Вызывает FCStringAnsi::Sprintf(Header, "#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y %d +X %d\n", Size.Y, Size.X)
1222 Записывает в Header[MaxHeaderSize - 1] значение 0
1223 Объявляет — int32 Len = FMath::Min(FCStringAnsi::Strlen(Header), MaxHeaderSize);
1224 Вызывает Ar.Serialize(Header, Len)
```

<a id="sym-1329173"></a>

## FHDRExportHelper::WriteHDRImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1227 · function

```
void FHDRExportHelper::WriteHDRImage(const TArray64<uint8> & RawData,FArchive & Ar)
```

AST · строки 1227–1241

```
1229 Вызывает WriteHDRHeader(Ar)
1230 Если (Format == PF_FloatRGBA)
1232   Вызывает WriteHDRBits(Ar, (FFloat16Color*)RawData.GetData())
1234 Иначе
1236   Вызывает check( Format == PF_B8G8R8A8 )
1237   Вызывает WriteHDRBits(Ar, (FColor*)RawData.GetData())
```

<a id="sym-1329174"></a>

## FImageUtils::ExportRenderTarget2DAsHDR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1247 · function

```
bool FImageUtils::ExportRenderTarget2DAsHDR(UTextureRenderTarget2D * TexRT,FArchive & Ar)
```

AST · строки 1247–1264

```
1249 Объявляет — FImage Image;
1250 Если ( ! GetRenderTargetImage(TexRT,Image) )
1252   Возвращает false
1255 Объявляет — TArray64<uint8> CompressedData;
1256 Если ( ! CompressImage(CompressedData,TEXT("HDR"),Image) )
1258   Возвращает false
1261 Вызывает Ar.Serialize((void*)CompressedData.GetData(), CompressedData.GetAllocatedSize())
1263 Возвращает true
```

<a id="sym-1329175"></a>

## FImageUtils::ExportRenderTarget2DAsPNG

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1266 · function

```
bool FImageUtils::ExportRenderTarget2DAsPNG(UTextureRenderTarget2D * TexRT,FArchive & Ar)
```

AST · строки 1266–1283

```
1268 Объявляет — FImage Image;
1269 Если ( ! GetRenderTargetImage(TexRT,Image) )
1271   Возвращает false
1274 Объявляет — TArray64<uint8> CompressedData;
1275 Если ( ! CompressImage(CompressedData,TEXT("PNG"),Image) )
1277   Возвращает false
1280 Вызывает Ar.Serialize((void*)CompressedData.GetData(), CompressedData.GetAllocatedSize())
1282 Возвращает true
```

<a id="sym-1329176"></a>

## FImageUtils::ExportRenderTarget2DAsEXR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1285 · function

```
bool FImageUtils::ExportRenderTarget2DAsEXR(UTextureRenderTarget2D * TexRT,FArchive & Ar)
```

AST · строки 1285–1302

```
1287 Объявляет — FImage Image;
1288 Если ( ! GetRenderTargetImage(TexRT,Image) )
1290   Возвращает false
1293 Объявляет — TArray64<uint8> CompressedData;
1294 Если ( ! CompressImage(CompressedData,TEXT("EXR"),Image) )
1296   Возвращает false
1299 Вызывает Ar.Serialize((void*)CompressedData.GetData(), CompressedData.GetAllocatedSize())
1301 Возвращает true
```

<a id="sym-1329177"></a>

## FImageUtils::ExportTexture2DAsHDR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1304 · function

```
bool FImageUtils::ExportTexture2DAsHDR(UTexture2D * Tex,FArchive & Ar)
```

AST · строки 1304–1323

```
1306 Вызывает UE_LOGF(LogImageUtils, Warning, "HDR file format is very lossy, use EXR or PNG instead." )
1308 Объявляет — FImage Image;
1309 Если ( ! GetTexture2DSourceImage(Tex,Image) )
1311   Возвращает false
1314 Объявляет — TArray64<uint8> CompressedData;
1315 Если ( ! CompressImage(CompressedData,TEXT("HDR"),Image) )
1317   Возвращает false
1320 Вызывает Ar.Serialize((void*)CompressedData.GetData(), CompressedData.GetAllocatedSize())
1322 Возвращает true
```

<a id="sym-1329178"></a>

## FImageUtils::GetTexture2DSourceImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1326 · function

```
bool FImageUtils::GetTexture2DSourceImage(UTexture2D * Texture,FImage & OutImage)
```

AST · строки 1326–1354

```
1328 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1329   Возвращает Texture->Source.GetMipImage(OutImage,0)
1330   Ветка препроцессора — #else
1332     Вызывает UE_LOGF(LogImageUtils,Warning,"GetTexture2DSourceImage from PlatformData not implemented yet")
1352     Возвращает false
```

<a id="sym-1329179"></a>

## FImageUtils::ImportFileAsTexture2D

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1356 · function

```
UTexture2D * FImageUtils::ImportFileAsTexture2D(const FString & Filename)
```

AST с фрагментами · строки 1356–1376

```
1358 Объявляет — UTexture2D* NewTexture = nullptr;
1359 Объявляет — TArray64<uint8> Buffer;
1360 Если (FFileHelper::LoadFileToArray(Buffer, *Filename, FILEREAD_Silent))
1363   Записывает в NewTexture значение FImageUtils::ImportBufferAsTexture2D(Buffer)
1365   Если (!NewTexture)
1367     Вызывает UE_LOGF(LogImageUtils, Warning, "Error creating texture. %ls is not a supported file format", *Filename)
1370 Иначе
1372   Вызывает UE_LOGF(LogImageUtils, Warning, "Error creating texture. %ls could not be found", *Filename)
1375 Возвращает NewTexture
```

<a id="sym-1329180"></a>

## FImageUtils::ImportBufferAsTexture2D

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1378 · function

```
UTexture2D * FImageUtils::ImportBufferAsTexture2D(TArrayView64<const uint8> Buffer)
```

AST · строки 1378–1389

```
1380 Объявляет — FImage Image;
1381 Если ( ! DecompressImage(Buffer.GetData(),Buffer.Num(), Image) )
1383   Вызывает UE_LOGF(LogImageUtils, Warning, "Error creating texture. Couldn't determine the file format")
1384   Возвращает nullptr
1388 Возвращает CreateTexture2DFromImage(Image)
```

<a id="sym-1329181"></a>

## FImageUtils::CreateTexture2DFromImage

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1391 · function

```
UTexture2D * FImageUtils::CreateTexture2DFromImage(const FImageView & Image)
```

AST · строки 1391–1420

```
1393 Объявляет — ERawImageFormat::Type PixelFormatRawFormat;
1394 Объявляет — EPixelFormat PixelFormat = FImageCoreUtils::GetPixelFormatForRawImageFormat(Image.Format,&PixelFormatRawFormat);
1396 Объявляет — UTexture2D* NewTexture = UTexture2D::CreateTransient(Image.SizeX, Image.SizeY, PixelFormat);
1397 Если (NewTexture == nullptr)
1399   Вызывает UE_LOGF(LogImageUtils, Warning, "Error in CreateTransient")
1400   Возвращает nullptr
1403 Записывает в NewTexture->bNotOfflineProcessed значение true
1405 Объявляет — uint8* MipData = static_cast<uint8*>(NewTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
1406 Вызывает check( MipData != nullptr )
1407 Объявляет — int64 MipDataSize = NewTexture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize();
1409 Объявляет — FImageView MipImage(MipData,Image.SizeX,Image.SizeY,1,PixelFormatRawFormat,Image.GammaSpace);
1410 Вызывает check( MipImage.GetImageSizeBytes() <= MipDataSize )
1413 Вызывает FImageCore::CopyImage(Image,MipImage)
1415 Вызывает NewTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
1417 Вызывает NewTexture->UpdateResource()
1419 Возвращает NewTexture
```

<a id="sym-1329182"></a>

## FImageUtils::ImportBufferAsTexture2D

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1422 · function

```
UTexture2D * FImageUtils::ImportBufferAsTexture2D(const TArray<uint8> & Buffer)
```

AST · строки 1422–1425

```
1424 Возвращает ImportBufferAsTexture2D(TArrayView64<const uint8>(Buffer.GetData(), Buffer.Num()))
```

<a id="sym-1329183"></a>

## FImageUtils::ExportRenderTargetCubeAsHDR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1427 · function

```
bool FImageUtils::ExportRenderTargetCubeAsHDR(UTextureRenderTargetCube * TexRT,FArchive & Ar)
```

AST · строки 1427–1432

```
1430 Объявляет — FHDRExportHelper Exporter;
1431 Возвращает Exporter.ExportHDR(TexRT, Ar)
```

<a id="sym-1329184"></a>

## FImageUtils::ExportTextureCubeAsHDR

Source/Runtime/Engine/Private/ImageUtils.cpp, строка 1434 · function

```
bool FImageUtils::ExportTextureCubeAsHDR(UTextureCube * TexRT,FArchive & Ar)
```

AST · строки 1434–1439

```
1437 Объявляет — FHDRExportHelper Exporter;
1438 Возвращает Exporter.ExportHDR(TexRT, Ar)
```

<a id="sym-1329185"></a>

## UImportantToggleSettingInterface::UImportantToggleSettingInterface

Source/Runtime/Engine/Private/ImportantToggleSettingInterface.cpp, строка 7 · function

```
UImportantToggleSettingInterface::UImportantToggleSettingInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1329186"></a>

## UInGameAdManager::UInGameAdManager

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 12 · function

```
UInGameAdManager::UInGameAdManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bShouldPauseWhileAdOpen значение true
```

<a id="sym-1329187"></a>

## UInGameAdManager::Init

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 19 · function

```
void UInGameAdManager::Init()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1329188"></a>

## UInGameAdManager::ShowBanner

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 22 · function

```
void UInGameAdManager::ShowBanner(bool bShowOnBottomOfScreen)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1329189"></a>

## UInGameAdManager::HideBanner

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 25 · function

```
void UInGameAdManager::HideBanner()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1329190"></a>

## UInGameAdManager::ForceCloseAd

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 28 · function

```
void UInGameAdManager::ForceCloseAd()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1329191"></a>

## UInGameAdManager::OnUserClickedBanner

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 33 · function

```
void UInGameAdManager::OnUserClickedBanner()
```

AST · строки 33–53

```
46 Объявляет — const TArray<FOnUserClickedBanner> Delegates = ClickedBannerDelegates;
48 Цикл — for (int32 Index = 0; Index < Delegates.Num(); Index++)
51   Вызывает Delegates[Index].ExecuteIfBound()
```

<a id="sym-1329192"></a>

## UInGameAdManager::OnUserClosedAd

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 57 · function

```
void UInGameAdManager::OnUserClosedAd()
```

AST · строки 57–76

```
69 Объявляет — const TArray<FOnUserClosedAdvertisement> Delegates = ClosedAdDelegates;
71 Цикл — for (int32 Index = 0; Index < Delegates.Num(); Index++)
74   Вызывает Delegates[Index].ExecuteIfBound()
```

<a id="sym-1329193"></a>

## UInGameAdManager::SetPauseWhileAdOpen

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 78 · function

```
void UInGameAdManager::SetPauseWhileAdOpen(bool bShouldPause)
```

Выполняет присваивание bShouldPauseWhileAdOpen из bShouldPause. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в bShouldPauseWhileAdOpen значение bShouldPause
```

<a id="sym-1329194"></a>

## UInGameAdManager::AddClickedBannerDelegate

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 85 · function

```
void UInGameAdManager::AddClickedBannerDelegate(FOnUserClickedBanner InDelegate)
```

AST · строки 85–92

```
88 Если (ClickedBannerDelegates.Find(InDelegate) == INDEX_NONE)
90   Вызывает ClickedBannerDelegates.Add(InDelegate)
```

<a id="sym-1329195"></a>

## UInGameAdManager::ClearClickedBannerDelegate

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 95 · function

```
void UInGameAdManager::ClearClickedBannerDelegate(FOnUserClickedBanner InDelegate)
```

AST · строки 95–103

```
98 Объявляет — int32 RemoveIndex = ClickedBannerDelegates.Find(InDelegate);
99 Если (RemoveIndex != INDEX_NONE)
101   Вызывает ClickedBannerDelegates.RemoveAt(RemoveIndex,1)
```

<a id="sym-1329196"></a>

## UInGameAdManager::AddClosedAdDelegate

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 107 · function

```
void UInGameAdManager::AddClosedAdDelegate(FOnUserClosedAdvertisement InDelegate)
```

AST · строки 107–114

```
110 Если (ClosedAdDelegates.Find(InDelegate) == INDEX_NONE)
112   Вызывает ClosedAdDelegates.Add(InDelegate)
```

<a id="sym-1329197"></a>

## UInGameAdManager::ClearClosedAdDelegate

Source/Runtime/Engine/Private/InGameAdvertising.cpp, строка 116 · function

```
void UInGameAdManager::ClearClosedAdDelegate(FOnUserClosedAdvertisement InDelegate)
```

AST · строки 116–124

```
119 Объявляет — int32 RemoveIndex = ClosedAdDelegates.Find(InDelegate);
120 Если (RemoveIndex != INDEX_NONE)
122   Вызывает ClosedAdDelegates.RemoveAt(RemoveIndex,1)
```

<a id="sym-1329198"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInGamePerformanceTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1329199"></a>

## FInGameCycleHistory::NextFrame

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 11 · function

```
void FInGameCycleHistory::NextFrame()
```

AST · строки 11–23

```
13 Вызывает check(FrameIdx < FrameCycles.Num())
16 Обновляет TotalCycles операцией += с CurrFrameCycles
17 Обновляет TotalCycles операцией -= с FrameCycles[FrameIdx]
18 Записывает в FrameCycles[FrameIdx] значение CurrFrameCycles
19 Записывает в CurrFrameCycles значение 0
21 Записывает в FrameIdx значение (FrameIdx + 1) % FrameCycles.Num()
22 Записывает в CachedAverageCycles значение TotalCycles / FrameCycles.Num()
```

<a id="sym-1329200"></a>

## FInGamePerformanceTracker::FInGamePerformanceTracker

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 31 · function

```
FInGamePerformanceTracker::FInGamePerformanceTracker()
```

AST · строки 31–37

```
32 Инициализирует — : History(HistorySize->GetInt()) , DirectSectionTime_EntryCount(0) , DirectSectionTime_BeginCycles(0)
35 Пустое тело функции.
```

<a id="sym-1329201"></a>

## FInGamePerformanceTracker::FInGamePerformanceTracker

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 39 · function

```
FInGamePerformanceTracker::FInGamePerformanceTracker(uint32 FrameHistorySize)
```

AST · строки 39–44

```
40 Инициализирует — : History(FrameHistorySize) , DirectSectionTime_EntryCount(0) , DirectSectionTime_BeginCycles(0)
43 Пустое тело функции.
```

<a id="sym-1329202"></a>

## FInGamePerformanceTracker::Tick

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 46 · function

```
void FInGamePerformanceTracker::Tick()
```

AST · строки 46–56

```
48 Вызывает check(DirectSectionTime_EntryCount == 0)
49 Записывает в CachedEnabled значение Enabled->GetInt()
50 Если (CachedEnabled)
52   Вызывает History.NextFrame()
```

<a id="sym-1329203"></a>

## FInGamePerformanceTracker::EnterTimedSection

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 58 · function

```
void FInGamePerformanceTracker::EnterTimedSection()
```

AST · строки 58–65

```
60 Вызывает check(IsInGameThread())
61 Если (DirectSectionTime_EntryCount++ == 0 && CachedEnabled)
63   Записывает в DirectSectionTime_BeginCycles значение FPlatformTime::Cycles()
```

<a id="sym-1329204"></a>

## FInGamePerformanceTracker::ExitTimedSection

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 67 · function

```
void FInGamePerformanceTracker::ExitTimedSection()
```

AST · строки 67–76

```
69 Вызывает check(IsInGameThread())
70 Вызывает check(DirectSectionTime_EntryCount > 0)
71 Если (--DirectSectionTime_EntryCount == 0 && CachedEnabled)
73   Вызывает History.AddCycles(FPlatformTime::Cycles() - DirectSectionTime_BeginCycles)
74   Записывает в DirectSectionTime_BeginCycles значение 0
```

<a id="sym-1329205"></a>

## FInGameScopedCycleCounter::FInGameScopedCycleCounter

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 80 · function

```
FInGameScopedCycleCounter::FInGameScopedCycleCounter(class UWorld * InWorld,EInGamePerfTrackers Tracker,EInGamePerfTrackerThreads TrackerThread,bool bEnabled)
```

AST · строки 80–84

```
81 Инициализирует — : FInGameCycleCounter(InWorld && bEnabled && InWorld->PerfTrackers ? &InWorld->PerfTrackers->GetInGamePerformanceTracker(Tracker, TrackerThread) : nullptr)
83 Вызывает Begin()
```

<a id="sym-1329206"></a>

## FInGameScopedCycleCounter::~FInGameScopedCycleCounter

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 86 · function

```
FInGameScopedCycleCounter::~FInGameScopedCycleCounter()
```

Передаёт управление End без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает End()
```

<a id="sym-1329207"></a>

## FWorldInGamePerformanceTrackers::FWorldInGamePerformanceTrackers

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 94 · function

```
FWorldInGamePerformanceTrackers::FWorldInGamePerformanceTrackers()
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-1329208"></a>

## FWorldInGamePerformanceTrackers::~FWorldInGamePerformanceTrackers

Source/Runtime/Engine/Private/InGamePerformanceTracker.cpp, строка 99 · function

```
FWorldInGamePerformanceTrackers::~FWorldInGamePerformanceTrackers()
```

AST · строки 99–102

```
100 Пустое тело функции.
```

<a id="sym-1329209"></a>

## AInfo::AInfo

Source/Runtime/Engine/Private/Info.cpp, строка 11 · function

```
AInfo::AInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–51

```
12 Инициализирует — : Super(ObjectInitializer)
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
16   Записывает в RootComponent значение SpriteComponent
17   Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
20     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTexture; FName ID_Info; FText NAME_Info; FConstructorStatics() : SpriteTexture(TEXT("/Engine/EditorResources/S_Actor")) , ID_Info(TEXT("Info")) , NAME_Info(NSLOCTEXT("SpriteCategory", "Info", "Info")) { } }
32     Объявляет — static FConstructorStatics ConstructorStatics;
34     Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTexture.Get()
35     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Info
36     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Info
37     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
40   Записывает в bIsSpatiallyLoaded значение false
43 Записывает в PrimaryActorTick.bCanEverTick значение false
44 Записывает в bAllowTickBeforeBeginPlay значение true
45 Записывает в bReplicates значение false
46 Вызывает SetNetUpdateFrequency(10.0f)
47 Вызывает SetHidden(true)
48 Вызывает SetReplicatingMovement(false)
49 Вызывает SetCanBeDamaged(false)
50 Записывает в bEnableAutoLODGeneration значение false
```

<a id="sym-1329210"></a>

## AInfo::AInfo::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Info.cpp, строка 25 · function

```
AInfo::AInfo::FConstructorStatics::FConstructorStatics()
```

AST · строки 25–30

```
26 Инициализирует — : SpriteTexture(TEXT("/Engine/EditorResources/S_Actor")) , ID_Info(TEXT("Info")) , NAME_Info(NSLOCTEXT("SpriteCategory", "Info", "Info"))
29 Пустое тело функции.
```

<a id="sym-1329211"></a>

## AInfo::GetSpriteComponent

Source/Runtime/Engine/Private/Info.cpp, строка 55 · function

```
UBillboardComponent * AInfo::GetSpriteComponent() const
```

AST · строки 55–55

```
55 Возвращает SpriteComponent
```

<a id="sym-1329212"></a>

## AInfo::PostLoad

Source/Runtime/Engine/Private/Info.cpp, строка 59 · function

```
void AInfo::PostLoad()
```

AST · строки 59–76

```
61 Вызывает Super::PostLoad()
65 Если (RootComponent != nullptr && !IsValid(RootComponent))
67   Записывает в RootComponent значение nullptr
70 Ветка препроцессора — #if WITH_EDITORONLY_DATA
71   Если (SpriteComponent != nullptr && !IsValid(SpriteComponent))
73     Записывает в SpriteComponent значение nullptr
```

<a id="sym-1329213"></a>

## UInheritableComponentHandler::Serialize

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 21 · function

```
void UInheritableComponentHandler::Serialize(FArchive & Ar)
```

AST · строки 21–26

```
23 Вызывает Super::Serialize(Ar)
25 Вызывает Ar.UsingCustomVersion(FBlueprintsObjectVersion::GUID)
```

<a id="sym-1329214"></a>

## UInheritableComponentHandler::FixComponentTemplateNames

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 28 · function

```
void UInheritableComponentHandler::FixComponentTemplateNames()
```

AST · строки 28–77

```
30 Ветка препроцессора — #if WITH_EDITOR
31   Если (!GIsDuplicatingClassForReinstancing)
33     Цикл — for (int32 Index = Records.Num() - 1; Index >= 0; --Index)
35       Объявляет — FComponentOverrideRecord& Record = Records[Index];
36       Если (Record.ComponentTemplate)
38         Если (GetLinkerCustomVersion(FBlueprintsObjectVersion::GUID) < FBlueprintsObjectVersion::SCSHasComponentTemplateClass)
41           Если (Record.ComponentClass == nullptr)
43             Записывает в Record.ComponentClass значение Record.ComponentTemplate->GetClass()
50         Если (UActorComponent* OriginalTemplate = Record.ComponentKey.GetOriginalTemplate(Record.ComponentTemplate->GetFName()))
52           Объявляет — FName ExpectedTemplateName = OriginalTemplate->GetFName();
53           Если (USCS_Node* SCSNode = Record.ComponentKey.FindSCSNode())
56             Если (SCSNode == SCSNode->GetSCS()->GetDefaultSceneRootNode())
58               Записывает в ExpectedTemplateName значение FName(SCSDefaultSceneRootOverrideNamePrefix + ExpectedTemplateName.ToString())
62           Если (ExpectedTemplateName != Record.ComponentTemplate->GetFName())
64             Вызывает FixComponentTemplateName(Record.ComponentTemplate, ExpectedTemplateName)
68         Если (!CastChecked<UActorComponent>(Record.ComponentTemplate->GetArchetype())->IsEditableWhenInherited())
70           Вызывает Record.ComponentTemplate->MarkAsGarbage()
71           Вызывает Records.RemoveAtSwap(Index)
```

<a id="sym-1329215"></a>

## UInheritableComponentHandler::IsDataValid

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 80 · function

```
EDataValidationResult UInheritableComponentHandler::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 80–100

```
82 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
85 Если (Result == EDataValidationResult::NotValidated)
87   Записывает в Result значение EDataValidationResult::Valid
90 Перебор — for (const FComponentOverrideRecord& Record : Records)
92   Если (const UActorComponent* ActorComponent = Record.ComponentTemplate)
94     Объявляет — EDataValidationResult OverrideResult = ActorComponent->IsDataValid(Context);
95     Записывает в Result значение CombineDataValidationResults(Result, OverrideResult)
99 Возвращает Result
```

<a id="sym-1329216"></a>

## UInheritableComponentHandler::CreateOverridenComponentTemplate

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 102 · function

```
UActorComponent * UInheritableComponentHandler::CreateOverridenComponentTemplate(const FComponentKey & Key)
```

AST · строки 102–196

```
104 Цикл — for (int32 Index = 0; Index < Records.Num(); ++Index)
106   Объявляет — FComponentOverrideRecord& Record = Records[Index];
107   Если (Record.ComponentKey.Match(Key))
109     Если (Record.ComponentTemplate)
111       Возвращает Record.ComponentTemplate
113     Вызывает Records.RemoveAtSwap(Index)
114     Выходит из ближайшего цикла или switch — break;
118 Объявляет — UActorComponent* BestArchetype = FindBestArchetype(Key);
119 Если (!BestArchetype)
121   Вызывает UE_LOGF(LogBlueprint, Warning, "CreateOverridenComponentTemplate '%ls': cannot find archetype for component '%ls' from '%ls'", *GetPathNameSafe(this), *Key.GetSCSVariableName().ToString(), *GetPathNameSafe(Key.GetComponentOwner()))
123   Возвращает NULL
126 Объявляет — FName NewComponentTemplateName = BestArchetype->GetFName();
127 Если (USCS_Node* SCSNode = Key.FindSCSNode())
129   Объявляет — const USCS_Node* DefaultSceneRootNode = SCSNode->GetSCS()->GetDefaultSceneRootNode();
133   Если (SCSNode == DefaultSceneRootNode && BestArchetype == DefaultSceneRootNode->ComponentTemplate)
135     Записывает в NewComponentTemplateName значение FName(*(SCSDefaultSceneRootOverrideNamePrefix + BestArchetype->GetName()))
139 Вызывает ensure(Cast<UBlueprintGeneratedClass>(GetOuter()))
143 Объявляет — UObject* ExistingObj = FindObjectFast<UObject>(GetOuter(), NewComponentTemplateName);
144 Если (ExistingObj && (!ExistingObj->GetClass()->IsChildOf(BestArchetype->GetClass()) || ExistingObj->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad)))
149   Объявляет — UActorComponent* ExistingComp = Cast<UActorComponent>(ExistingObj);
150   Если (ensure(ExistingComp) && ensure(UnnecessaryComponents.RemoveSwap(ExistingComp) > 0 || GetPackage()->HasAnyPackageFlags(PKG_ForDiffing)))
152     Вызывает ExistingObj->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
153     Вызывает ExistingObj->MarkAsGarbage()
157 Объявляет — UActorComponent* NewComponentTemplate = NewObject<UActorComponent>( GetOuter(), BestArchetype->GetClass(), NewComponentTemplateName, RF_ArchetypeObject | RF_Public | RF_InheritableComponentTemplate, BestArchetype);
162 Если (!::IsValid(NewComponentTemplate))
164   Вызывает NewComponentTemplate->ClearGarbage()
165   Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
166   Записывает в CopyParams.bDoDelta значение false
168   Записывает в CopyParams.bNotifyObjectReplacement значение false
169   Вызывает UEngine::CopyPropertiesForUnrelatedObjects(BestArchetype, NewComponentTemplate, CopyParams)
173 Если (NewComponentTemplate->HasAnyFlags(RF_Transient))
175   Объявляет — const int32 ComponentIndex = UnnecessaryComponents.Find(NewComponentTemplate);
176   Если (ComponentIndex != INDEX_NONE)
178     Вызывает NewComponentTemplate->ClearFlags(RF_Transient)
179     Вызывает UnnecessaryComponents.RemoveAtSwap(ComponentIndex)
181     Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
182     Записывает в CopyParams.bDoDelta значение false
184     Записывает в CopyParams.bNotifyObjectReplacement значение false
185     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(BestArchetype, NewComponentTemplate, CopyParams)
189 Объявляет — FComponentOverrideRecord NewRecord;
190 Записывает в NewRecord.ComponentKey значение Key
191 Записывает в NewRecord.ComponentClass значение NewComponentTemplate->GetClass()
192 Записывает в NewRecord.ComponentTemplate значение NewComponentTemplate
193 Вызывает Records.Emplace(MoveTemp(NewRecord))
195 Возвращает NewComponentTemplate
```

<a id="sym-1329217"></a>

## UInheritableComponentHandler::RemoveOverridenComponentTemplate

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 198 · function

```
void UInheritableComponentHandler::RemoveOverridenComponentTemplate(const FComponentKey & Key)
```

AST · строки 198–210

```
200 Цикл — for (int32 Index = 0; Index < Records.Num(); ++Index)
202   Объявляет — const FComponentOverrideRecord& Record = Records[Index];
203   Если (Record.ComponentKey.Match(Key))
205     Вызывает Record.ComponentTemplate->MarkAsGarbage()
206     Вызывает Records.RemoveAtSwap(Index)
207     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1329218"></a>

## UInheritableComponentHandler::UpdateOwnerClass

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 212 · function

```
void UInheritableComponentHandler::UpdateOwnerClass(UBlueprintGeneratedClass * OwnerClass)
```

AST · строки 212–222

```
214 Перебор — for (FComponentOverrideRecord& Record : Records)
216   Объявляет — UActorComponent* OldComponentTemplate = Record.ComponentTemplate;
217   Если (OldComponentTemplate && (OwnerClass != OldComponentTemplate->GetOuter()))
219     Записывает в Record.ComponentTemplate значение DuplicateObject(OldComponentTemplate, OwnerClass, OldComponentTemplate->GetFName())
```

<a id="sym-1329219"></a>

## UInheritableComponentHandler::ValidateTemplates

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 224 · function

```
void UInheritableComponentHandler::ValidateTemplates()
```

AST · строки 224–292

```
226 Цикл — for (int32 Index = 0; Index < Records.Num();)
228   Объявляет — bool bIsValidAndNecessary = false;
229   Объявляет — FComponentOverrideRecord& Record = Records[Index];
231   Объявляет — FComponentKey& ComponentKey = Record.ComponentKey;
233   Объявляет — FName VarName = ComponentKey.GetSCSVariableName();
234   Если (ComponentKey.RefreshVariableName())
236     Объявляет — FName NewName = ComponentKey.GetSCSVariableName();
237     Вызывает UE_LOGF(LogBlueprint, Log, "ValidateTemplates '%ls': variable old name '%ls' new name '%ls'", *GetPathNameSafe(this), *VarName.ToString(), *NewName.ToString())
239     Записывает в VarName значение NewName
241     Вызывает MarkPackageDirty()
244   Если (IsRecordValid(Record))
246     Если (IsRecordNecessary(Record))
248       Записывает в bIsValidAndNecessary значение true
250     Иначе
253       Если (Record.ComponentTemplate)
255         Вызывает Record.ComponentTemplate->SetFlags(RF_Transient)
256         Вызывает UnnecessaryComponents.AddUnique(Record.ComponentTemplate)
259       Вызывает UE_LOGF(LogBlueprint, Log, "ValidateTemplates '%ls': overridden template is unnecessary and will be removed - component '%ls' from '%ls'", *GetPathNameSafe(this), *VarName.ToString(), *GetPathNameSafe(ComponentKey.GetComponentOwner()))
263   Иначе
265     Вызывает UE_LOGF(LogBlueprint, Log, "ValidateTemplates '%ls': overridden template is invalid and will be removed - component '%ls' from '%ls' (this can happen when a class was recently reparented)", *GetPathNameSafe(this), *VarName.ToString(), *GetPathNameSafe(ComponentKey.GetComponentOwner()))
270   Если (bIsValidAndNecessary)
272     Операция — ++Index
274   Иначе
276     Ветка препроцессора — #if WITH_EDITOR
277       Если (Record.ComponentTemplate)
282         Вызывает FLinkerLoad::InvalidateExport(Record.ComponentTemplate)
284         Вызывает Record.ComponentTemplate->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
285         Вызывает Record.ComponentTemplate->ClearFlags(RF_Standalone)
286         Вызывает Record.ComponentTemplate->RemoveFromRoot()
289     Вызывает Records.RemoveAtSwap(Index)
```

<a id="sym-1329220"></a>

## UInheritableComponentHandler::IsValid

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 294 · function

```
bool UInheritableComponentHandler::IsValid() const
```

AST · строки 294–304

```
296 Перебор — for (const FComponentOverrideRecord& Record : Records)
298   Если (!IsRecordValid(Record))
300     Возвращает false
303 Возвращает true
```

<a id="sym-1329221"></a>

## UInheritableComponentHandler::IsRecordValid

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 306 · function

```
bool UInheritableComponentHandler::IsRecordValid(const FComponentOverrideRecord & Record) const
```

AST · строки 306–344

```
308 Объявляет — UClass* OwnerClass = Cast<UClass>(GetOuter());
309 Если (!ensure(OwnerClass))
311   Возвращает false
314 Если (!Record.ComponentTemplate)
317   Возвращает Record.ComponentClass != nullptr
320 Если (Record.ComponentTemplate->GetOuter() != OwnerClass)
322   Возвращает false
325 Если (!Record.ComponentKey.IsValid())
327   Возвращает false
330 Объявляет — UClass* ComponentOwner = Record.ComponentKey.GetComponentOwner();
331 Если (!ComponentOwner || !OwnerClass->IsChildOf(ComponentOwner))
333   Возвращает false
337 Объявляет — UActorComponent* OriginalTemplate = Record.ComponentKey.GetOriginalTemplate(Record.ComponentTemplate->GetFName());
338 Если (OriginalTemplate != nullptr && OriginalTemplate->GetClass() != Record.ComponentTemplate->GetClass())
340   Возвращает false
343 Возвращает true
```

<a id="sym-1329222"></a>

## FComponentComparisonHelper::AreIdentical

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 348 · function

```
bool FComponentComparisonHelper::AreIdentical(UObject * ObjectA,UObject * ObjectB)
```

AST · строки 348–376

```
350 Если (!ObjectA || !ObjectB || (ObjectA->GetClass() != ObjectB->GetClass()))
352   Возвращает false
355 Объявляет — bool Result = true;
356 Цикл — for (FProperty* Prop = ObjectA->GetClass()->PropertyLink; Prop && Result; Prop = Prop->PropertyLinkNext)
358   Объявляет — bool bConsiderProperty = Prop->ShouldDuplicateValue();
359   Если (bConsiderProperty)
361     Цикл — for (int32 Idx = 0; (Idx < Prop->ArrayDim) && Result; Idx++)
363       Если (!Prop->Identical_InContainer(ObjectA, ObjectB, Idx, PPF_DeepComparison))
365         Записывает в Result значение false
370 Если (Result)
373   Записывает в Result значение ObjectA->AreNativePropertiesIdenticalTo(ObjectB)
375 Возвращает Result
```

<a id="sym-1329223"></a>

## UInheritableComponentHandler::IsRecordNecessary

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 379 · function

```
bool UInheritableComponentHandler::IsRecordNecessary(const FComponentOverrideRecord & Record) const
```

AST · строки 379–413

```
382 Если (Record.ComponentTemplate == nullptr)
384   Если (Record.ComponentClass != nullptr)
386     Объявляет — UObject* ComponentCDO = Record.ComponentClass->GetDefaultObject();
387     Если (ComponentCDO != nullptr)
390       Возвращает !UObject::CanCreateInCurrentContext(ComponentCDO)
395   Возвращает false
397 Иначе
399   Объявляет — const FName TemplateName = Record.ComponentTemplate->GetFName();
402   Объявляет — UActorComponent* OriginalTemplate = Record.ComponentKey.GetOriginalTemplate(TemplateName);
403   Если (OriginalTemplate == nullptr)
405     Возвращает false
408   Объявляет — UActorComponent* ChildComponentTemplate = Record.ComponentTemplate;
409   Объявляет — UActorComponent* ParentComponentTemplate = FindBestArchetype(Record.ComponentKey, TemplateName);
410   Вызывает check(ChildComponentTemplate && ParentComponentTemplate && (ParentComponentTemplate != ChildComponentTemplate))
411   Возвращает !FComponentComparisonHelper::AreIdentical(ChildComponentTemplate, ParentComponentTemplate)
```

<a id="sym-1329224"></a>

## UInheritableComponentHandler::FindBestArchetype

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 415 · function

```
UActorComponent * UInheritableComponentHandler::FindBestArchetype(const FComponentKey & Key,const FName & TemplateName) const
```

AST · строки 415–451

```
417 Объявляет — UActorComponent* ClosestArchetype = nullptr;
419 Объявляет — UBlueprintGeneratedClass* ActualBPGC = Cast<UBlueprintGeneratedClass>(GetOuter());
420 Если (ActualBPGC && Key.GetComponentOwner() && (ActualBPGC != Key.GetComponentOwner()))
422   Если (UBlueprint* ClassGeneratedByBP = Cast<UBlueprint>(ActualBPGC->ClassGeneratedBy))
426     Записывает в ActualBPGC значение Cast<UBlueprintGeneratedClass>(ClassGeneratedByBP->ParentClass)
428   Иначе
432     Записывает в ActualBPGC значение Cast<UBlueprintGeneratedClass>(ActualBPGC->GetSuperClass())
435   Цикл с условием — while (!ClosestArchetype && ActualBPGC)
437     Если (ActualBPGC->InheritableComponentHandler)
439       Записывает в ClosestArchetype значение ActualBPGC->InheritableComponentHandler->GetOverridenComponentTemplate(Key)
441     Записывает в ActualBPGC значение Cast<UBlueprintGeneratedClass>(ActualBPGC->GetSuperClass())
444   Если (!ClosestArchetype)
446     Записывает в ClosestArchetype значение Key.GetOriginalTemplate(TemplateName)
450 Возвращает ClosestArchetype
```

<a id="sym-1329225"></a>

## UInheritableComponentHandler::RefreshTemplateName

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 453 · function

```
bool UInheritableComponentHandler::RefreshTemplateName(const FComponentKey & OldKey)
```

AST · строки 453–464

```
455 Перебор — for (FComponentOverrideRecord& Record : Records)
457   Если (Record.ComponentKey.Match(OldKey))
459     Вызывает Record.ComponentKey.RefreshVariableName()
460     Возвращает true
463 Возвращает false
```

<a id="sym-1329226"></a>

## UInheritableComponentHandler::FindKey

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 466 · function

```
FComponentKey UInheritableComponentHandler::FindKey(UActorComponent * ComponentTemplate) const
```

AST · строки 466–476

```
468 Перебор — for (const FComponentOverrideRecord& Record : Records)
470   Если (Record.ComponentTemplate == ComponentTemplate)
472     Возвращает Record.ComponentKey
475 Возвращает FComponentKey()
```

<a id="sym-1329227"></a>

## UInheritableComponentHandler::PreloadAllTemplates

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 480 · function

```
void UInheritableComponentHandler::PreloadAllTemplates()
```

AST · строки 480–499

```
482 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInheritableComponentHandler::PreloadAllTemplates)
484 Перебор — for (const FComponentOverrideRecord& Record : Records)
486   Если (Record.ComponentTemplate)
488     Вызывает Record.ComponentTemplate->ConditionalPreload()
490     Объявляет — TArray<UObject*> ComponentTemplateSubobjects;
492     Вызывает GetObjectsWithOuter(Record.ComponentTemplate, ComponentTemplateSubobjects)
493     Перебор — for (UObject* SubObj : ComponentTemplateSubobjects)
495       Вызывает SubObj->ConditionalPreload()
```

<a id="sym-1329228"></a>

## UInheritableComponentHandler::PreloadAll

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 501 · function

```
void UInheritableComponentHandler::PreloadAll()
```

AST · строки 501–513

```
503 Вызывает ConditionalPreload()
505 Вызывает PreloadAllTemplates()
512 Вызывает FixComponentTemplateNames()
```

<a id="sym-1329229"></a>

## UInheritableComponentHandler::FindKey

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 515 · function

```
FComponentKey UInheritableComponentHandler::FindKey(const FName VariableName) const
```

AST · строки 515–525

```
517 Перебор — for (const FComponentOverrideRecord& Record : Records)
519   Если (Record.ComponentKey.GetSCSVariableName() == VariableName || (Record.ComponentTemplate && Record.ComponentTemplate->GetFName() == VariableName))
521     Возвращает Record.ComponentKey
524 Возвращает FComponentKey()
```

<a id="sym-1329230"></a>

## UInheritableComponentHandler::GetOverridenComponentTemplate

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 527 · function

```
UActorComponent * UInheritableComponentHandler::GetOverridenComponentTemplate(const FComponentKey & Key) const
```

AST · строки 527–531

```
529 Объявляет — const FComponentOverrideRecord* Record = FindRecord(Key);
530 Возвращает Record ? Record->ComponentTemplate : nullptr
```

<a id="sym-1329231"></a>

## UInheritableComponentHandler::GetOverridenComponentTemplateData

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 533 · function

```
const FBlueprintCookedComponentInstancingData * UInheritableComponentHandler::GetOverridenComponentTemplateData(const FComponentKey & Key) const
```

AST · строки 533–537

```
535 Объявляет — const FComponentOverrideRecord* Record = FindRecord(Key);
536 Возвращает Record ? &Record->CookedComponentInstancingData : nullptr
```

<a id="sym-1329232"></a>

## UInheritableComponentHandler::FindRecord

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 539 · function

```
const FComponentOverrideRecord * UInheritableComponentHandler::FindRecord(const FComponentKey & Key) const
```

AST · строки 539–549

```
541 Перебор — for (const FComponentOverrideRecord& Record : Records)
543   Если (Record.ComponentKey.Match(Key))
545     Возвращает &Record
548 Возвращает nullptr
```

<a id="sym-1329233"></a>

## UInheritableComponentHandler::FixComponentTemplateName

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 551 · function

```
void UInheritableComponentHandler::FixComponentTemplateName(UActorComponent * ComponentTemplate,const FName NewName)
```

AST · строки 551–563

```
556 Если (UObject* ExistingObject = (UObject*)FindObjectWithOuter(ComponentTemplate->GetOuter(), nullptr, NewName))
558   Вызывает ExistingObject->Rename(nullptr, nullptr, REN_AllowPackageLinkerMismatch | REN_DontCreateRedirectors)
562 Вызывает ComponentTemplate->Rename(*NewName.ToString(), nullptr, REN_AllowPackageLinkerMismatch | REN_DontCreateRedirectors)
```

<a id="sym-1329234"></a>

## FComponentKey::FComponentKey

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 567 · function

```
FComponentKey::FComponentKey(const USCS_Node * SCSNode)
```

AST · строки 567–576

```
567 Инициализирует — : OwnerClass(nullptr)
569 Если (SCSNode)
571   Объявляет — const USimpleConstructionScript* ParentSCS = SCSNode->GetSCS();
572   Записывает в OwnerClass значение ParentSCS ? ParentSCS->GetOwnerClass() : nullptr
573   Записывает в AssociatedGuid значение SCSNode->VariableGuid
574   Записывает в SCSVariableName значение SCSNode->GetVariableName()
```

<a id="sym-1329235"></a>

## FComponentKey::FComponentKey

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 579 · function

```
FComponentKey::FComponentKey(UBlueprint * Blueprint,const FUCSComponentId & UCSComponentID)
```

AST · строки 579–583

```
581 Записывает в OwnerClass значение Blueprint->GeneratedClass
582 Записывает в AssociatedGuid значение UCSComponentID.GetAssociatedGuid()
```

<a id="sym-1329236"></a>

## FComponentKey::Match

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 586 · function

```
bool FComponentKey::Match(const FComponentKey & OtherKey) const
```

AST · строки 586–589

```
588 Возвращает (OwnerClass == OtherKey.OwnerClass) && (AssociatedGuid == OtherKey.AssociatedGuid)
```

<a id="sym-1329237"></a>

## FComponentKey::FindSCSNode

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 591 · function

```
USCS_Node * FComponentKey::FindSCSNode() const
```

AST · строки 591–595

```
593 Объявляет — USimpleConstructionScript* ParentSCS = (OwnerClass && IsSCSKey()) ? CastChecked<UBlueprintGeneratedClass>(OwnerClass)->SimpleConstructionScript : nullptr;
594 Возвращает ParentSCS ? ParentSCS->FindSCSNodeByGuid(AssociatedGuid) : nullptr
```

<a id="sym-1329238"></a>

## FComponentKey::GetOriginalTemplate

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 597 · function

```
UActorComponent * FComponentKey::GetOriginalTemplate(const FName & TemplateName) const
```

AST · строки 597–614

```
599 Объявляет — UActorComponent* ComponentTemplate = nullptr;
600 Если (IsSCSKey())
602   Если (USCS_Node* SCSNode = FindSCSNode())
604     Записывает в ComponentTemplate значение SCSNode->ComponentTemplate
607 Ветка препроцессора — #if WITH_EDITOR
608   Вложенное определение — else if (IsUCSKey())
613 Возвращает ComponentTemplate
```

<a id="sym-1329239"></a>

## FComponentKey::RefreshVariableName

Source/Runtime/Engine/Private/InheritableComponentHandler.cpp, строка 616 · function

```
bool FComponentKey::RefreshVariableName()
```

AST · строки 616–630

```
618 Если (IsValid() && IsSCSKey())
620   Объявляет — USCS_Node* SCSNode = FindSCSNode();
621   Объявляет — const FName UpdatedName = SCSNode ? SCSNode->GetVariableName() : NAME_None;
623   Если (UpdatedName != SCSVariableName)
625     Записывает в SCSVariableName значение UpdatedName
626     Возвращает true
629 Возвращает false
```

<a id="sym-1329240"></a>

## UInputActionDelegateBinding::UInputActionDelegateBinding

Source/Runtime/Engine/Private/InputActionDelegateBinding.cpp, строка 8 · function

```
UInputActionDelegateBinding::UInputActionDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1329241"></a>

## UInputActionDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Private/InputActionDelegateBinding.cpp, строка 13 · function

```
void UInputActionDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 13–46

```
15 Объявляет — TArray<FInputActionBinding> BindsToAdd;
17 Цикл — for (int32 BindIndex=0; BindIndex < InputActionDelegateBindings.Num(); ++BindIndex)
19   Объявляет — const FBlueprintInputActionDelegateBinding& Binding = InputActionDelegateBindings[BindIndex];
21   Объявляет — FInputActionBinding AB( Binding.InputActionName, Binding.InputKeyEvent );
22   Записывает в AB.bConsumeInput значение Binding.bConsumeInput
23   Записывает в AB.bExecuteWhenPaused значение Binding.bExecuteWhenPaused
24   Вызывает AB.ActionDelegate.BindDelegate(ObjectToBindTo, Binding.FunctionNameToBind)
26   Если (Binding.bOverrideParentBinding)
28     Цикл — for (int32 ExistingIndex = InputComponent->GetNumActionBindings() - 1; ExistingIndex >= 0; --ExistingIndex)
30       Объявляет — const FInputActionBinding& ExistingBind = InputComponent->GetActionBinding(ExistingIndex);
31       Если (ExistingBind.GetActionName() == AB.GetActionName() && ExistingBind.KeyEvent == AB.KeyEvent)
33         Вызывает InputComponent->RemoveActionBinding(ExistingIndex)
39   Вызывает BindsToAdd.Add(AB)
42 Цикл — for (int32 Index=0; Index < BindsToAdd.Num(); ++Index)
44   Вызывает InputComponent->AddActionBinding(BindsToAdd[Index])
```

<a id="sym-1329242"></a>

## IsFunctionNameNone

Source/Runtime/Engine/Private/InputAxisDelegateBinding.cpp, строка 12 · function

```
bool IsFunctionNameNone(const FInputAxisBinding & Binding)
```

AST · строки 12–20

```
14 Объявляет — const FInputAxisHandlerDynamicSignature& DynamicDelegate = Binding.AxisDelegate.GetDynamicDelegate();
15 Объявляет — const FInputAxisHandlerSignature& NonDynamicDelegate = Binding.AxisDelegate.GetDelegate();
19 Возвращает !NonDynamicDelegate.IsBound() && DynamicDelegate.GetFunctionName().IsNone()
```

<a id="sym-1329243"></a>

## UInputAxisDelegateBinding::UInputAxisDelegateBinding

Source/Runtime/Engine/Private/InputAxisDelegateBinding.cpp, строка 23 · function

```
UInputAxisDelegateBinding::UInputAxisDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-1329244"></a>

## UInputAxisDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Private/InputAxisDelegateBinding.cpp, строка 28 · function

```
void UInputAxisDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 28–78

```
30 Объявляет — TArray<FInputAxisBinding> BindsToAdd;
32 Цикл — for (int32 BindIndex=0; BindIndex<InputAxisDelegateBindings.Num(); ++BindIndex)
34   Объявляет — bool bFoundNameNoneDelegate = false;
35   Объявляет — const FBlueprintInputAxisDelegateBinding& Binding = InputAxisDelegateBindings[BindIndex];
38   Если (Binding.FunctionNameToBind == NAME_None)
40     Перебор — for (const FInputAxisBinding& ExistingBinding : InputComponent->AxisBindings)
42       Если (Binding.InputAxisName == ExistingBinding.AxisName && IsFunctionNameNone(ExistingBinding))
44         Записывает в bFoundNameNoneDelegate значение true
45         Выходит из ближайшего цикла или switch — break;
50   Если (!bFoundNameNoneDelegate)
52     Объявляет — FInputAxisBinding AB( Binding.InputAxisName );
53     Записывает в AB.bConsumeInput значение Binding.bConsumeInput
54     Записывает в AB.bExecuteWhenPaused значение Binding.bExecuteWhenPaused
55     Вызывает AB.AxisDelegate.BindDelegate(ObjectToBindTo, Binding.FunctionNameToBind)
57     Если (Binding.bOverrideParentBinding)
59       Цикл — for (int32 ExistingIndex = InputComponent->AxisBindings.Num() - 1; ExistingIndex >= 0; --ExistingIndex)
61         Объявляет — const FInputAxisBinding& ExistingBind = InputComponent->AxisBindings[ExistingIndex];
62         Если (ExistingBind.AxisName == AB.AxisName && !IsFunctionNameNone(ExistingBind))
64           Вызывает InputComponent->AxisBindings.RemoveAt(ExistingIndex)
70     Вызывает BindsToAdd.Add(AB)
74 Цикл — for (int32 Index=0; Index < BindsToAdd.Num(); ++Index)
76   Вызывает InputComponent->AxisBindings.Add(BindsToAdd[Index])
```

<a id="sym-1329245"></a>

## UInputAxisKeyDelegateBinding::UInputAxisKeyDelegateBinding

Source/Runtime/Engine/Private/InputAxisKeyDelegateBinding.cpp, строка 8 · function

```
UInputAxisKeyDelegateBinding::UInputAxisKeyDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1329246"></a>

## UInputAxisKeyDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Private/InputAxisKeyDelegateBinding.cpp, строка 13 · function

```
void UInputAxisKeyDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 13–46

```
15 Объявляет — TArray<FInputAxisKeyBinding> BindsToAdd;
17 Цикл — for (int32 BindIndex=0; BindIndex<InputAxisKeyDelegateBindings.Num(); ++BindIndex)
19   Объявляет — const FBlueprintInputAxisKeyDelegateBinding& Binding = InputAxisKeyDelegateBindings[BindIndex];
21   Объявляет — FInputAxisKeyBinding AB( Binding.AxisKey );
22   Записывает в AB.bConsumeInput значение Binding.bConsumeInput
23   Записывает в AB.bExecuteWhenPaused значение Binding.bExecuteWhenPaused
24   Вызывает AB.AxisDelegate.BindDelegate(ObjectToBindTo, Binding.FunctionNameToBind)
26   Если (Binding.bOverrideParentBinding)
28     Цикл — for (int32 ExistingIndex = InputComponent->AxisKeyBindings.Num() - 1; ExistingIndex >= 0; --ExistingIndex)
30       Объявляет — const FInputAxisKeyBinding& ExistingBind = InputComponent->AxisKeyBindings[ExistingIndex];
31       Если (ExistingBind.AxisKey == AB.AxisKey)
33         Вызывает InputComponent->AxisKeyBindings.RemoveAt(ExistingIndex)
39   Вызывает BindsToAdd.Add(AB)
42 Цикл — for (int32 Index=0; Index < BindsToAdd.Num(); ++Index)
44   Вызывает InputComponent->AxisKeyBindings.Add(BindsToAdd[Index])
```

<a id="sym-1329247"></a>

## UInputDelegateBinding::UInputDelegateBinding

Source/Runtime/Engine/Private/InputDelegateBinding.cpp, строка 18 · function

```
UInputDelegateBinding::UInputDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–26

```
19 Инициализирует — : Super(ObjectInitializer)
21 Если (IsTemplate())
24   Вызывает InputBindingClasses.Emplace(GetClass())
```

<a id="sym-1329248"></a>

## UInputDelegateBinding::SupportsInputDelegate

Source/Runtime/Engine/Private/InputDelegateBinding.cpp, строка 29 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UInputDelegateBinding::SupportsInputDelegate(const UClass * InClass)
```

AST · строки 29–35

```
34 Возвращает bAlwaysAllowInputDelegateBindings || Cast<UBlueprintGeneratedClass>(InClass)
```

<a id="sym-1329249"></a>

## UInputDelegateBinding::BindInputDelegates

Source/Runtime/Engine/Private/InputDelegateBinding.cpp, строка 38 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UInputDelegateBinding::BindInputDelegates(const UClass * InClass,UInputComponent * InputComponent,UObject * InObjectToBindTo)
```

AST с фрагментами · строки 38–63

```
40 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1329250"></a>

## UInputDelegateBinding::BindInputDelegatesWithSubojects

Source/Runtime/Engine/Private/InputDelegateBinding.cpp, строка 65 · function

```
void UInputDelegateBinding::BindInputDelegatesWithSubojects(AActor * InActor,UInputComponent * InputComponent)
```

AST с фрагментами · строки 65–92

```
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInputDelegateBinding::BindInputDelegatesWithSubojects)
69 Вызывает ensureMsgf(InActor && InputComponent, TEXT("Attempting to bind input delegates to an invalid actor or input component!"))
71 Объявляет — const UClass* ActorClass = InActor ? InActor->GetClass() : nullptr;
73 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1329251"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogInputDevices)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1329252"></a>

## UInputDeviceLibrary::GetPlayerControllerFromPlatformUser

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 13 · function

```
APlayerController * UInputDeviceLibrary::GetPlayerControllerFromPlatformUser(const FPlatformUserId UserId)
```

AST · строки 13–39

```
15 Если (UserId.IsValid())
17   Если (const UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get())
19     Если (const UWorld* World = System->GetTickableGameObjectWorld())
21       Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
23         Объявляет — APlayerController* PlayerController = Iterator->Get();
24         Объявляет — const FPlatformUserId PlayerControllerUserID = PlayerController ? PlayerController->GetPlatformUserId() : PLATFORMUSERID_NONE;
25         Если (PlayerControllerUserID.IsValid() && PlayerControllerUserID == UserId)
27           Возвращает PlayerController
33 Иначе
35   Вызывает UE_LOGF(LogInputDevices, Warning, "Attempting to find the player controller for an invalid Platform User Id")
38 Возвращает nullptr
```

<a id="sym-1329253"></a>

## UInputDeviceLibrary::GetPlayerControllerFromInputDevice

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 41 · function

```
APlayerController * UInputDeviceLibrary::GetPlayerControllerFromInputDevice(const FInputDeviceId DeviceId)
```

AST · строки 41–44

```
43 Возвращает GetPlayerControllerFromPlatformUser(IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceId))
```

<a id="sym-1329254"></a>

## UInputDeviceLibrary::IsDevicePropertyHandleValid

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 46 · function

```
bool UInputDeviceLibrary::IsDevicePropertyHandleValid(const FInputDevicePropertyHandle & InHandle)
```

Возвращает результат InHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает InHandle.IsValid()
```

<a id="sym-1329255"></a>

## UInputDeviceLibrary::GetAllInputDevicesForUser

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 51 · function

```
int32 UInputDeviceLibrary::GetAllInputDevicesForUser(const FPlatformUserId UserId,TArray<FInputDeviceId> & OutInputDevices)
```

AST · строки 51–54

```
53 Возвращает IPlatformInputDeviceMapper::Get().GetAllInputDevicesForUser(UserId, OutInputDevices)
```

<a id="sym-1329256"></a>

## UInputDeviceLibrary::GetAllInputDevices

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 56 · function

```
int32 UInputDeviceLibrary::GetAllInputDevices(TArray<FInputDeviceId> & OutInputDevices)
```

AST · строки 56–59

```
58 Возвращает IPlatformInputDeviceMapper::Get().GetAllInputDevices(OutInputDevices)
```

<a id="sym-1329257"></a>

## UInputDeviceLibrary::GetAllConnectedInputDevices

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 61 · function

```
int32 UInputDeviceLibrary::GetAllConnectedInputDevices(TArray<FInputDeviceId> & OutInputDevices)
```

AST · строки 61–64

```
63 Возвращает IPlatformInputDeviceMapper::Get().GetAllConnectedInputDevices(OutInputDevices)
```

<a id="sym-1329258"></a>

## UInputDeviceLibrary::GetAllActiveUsers

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 66 · function

```
int32 UInputDeviceLibrary::GetAllActiveUsers(TArray<FPlatformUserId> & OutUsers)
```

AST · строки 66–69

```
68 Возвращает IPlatformInputDeviceMapper::Get().GetAllActiveUsers(OutUsers)
```

<a id="sym-1329259"></a>

## UInputDeviceLibrary::GetUserForUnpairedInputDevices

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 71 · function

```
FPlatformUserId UInputDeviceLibrary::GetUserForUnpairedInputDevices()
```

AST · строки 71–74

```
73 Возвращает IPlatformInputDeviceMapper::Get().GetUserForUnpairedInputDevices()
```

<a id="sym-1329260"></a>

## UInputDeviceLibrary::GetPrimaryPlatformUser

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 76 · function

```
FPlatformUserId UInputDeviceLibrary::GetPrimaryPlatformUser()
```

AST · строки 76–79

```
78 Возвращает IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser()
```

<a id="sym-1329261"></a>

## UInputDeviceLibrary::IsUnpairedUserId

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 81 · function

```
bool UInputDeviceLibrary::IsUnpairedUserId(const FPlatformUserId PlatformId)
```

AST · строки 81–84

```
83 Возвращает IPlatformInputDeviceMapper::Get().IsUnpairedUserId(PlatformId)
```

<a id="sym-1329262"></a>

## UInputDeviceLibrary::IsInputDeviceMappedToUnpairedUser

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 86 · function

```
bool UInputDeviceLibrary::IsInputDeviceMappedToUnpairedUser(const FInputDeviceId InputDevice)
```

AST · строки 86–89

```
88 Возвращает IPlatformInputDeviceMapper::Get().IsInputDeviceMappedToUnpairedUser(InputDevice)
```

<a id="sym-1329263"></a>

## UInputDeviceLibrary::GetDefaultInputDevice

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 91 · function

```
FInputDeviceId UInputDeviceLibrary::GetDefaultInputDevice()
```

AST · строки 91–94

```
93 Возвращает IPlatformInputDeviceMapper::Get().GetDefaultInputDevice()
```

<a id="sym-1329264"></a>

## UInputDeviceLibrary::GetUserForInputDevice

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 96 · function

```
FPlatformUserId UInputDeviceLibrary::GetUserForInputDevice(FInputDeviceId DeviceId)
```

AST · строки 96–99

```
98 Возвращает IPlatformInputDeviceMapper::Get().GetUserForInputDevice(DeviceId)
```

<a id="sym-1329265"></a>

## UInputDeviceLibrary::GetPrimaryInputDeviceForUser

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 101 · function

```
FInputDeviceId UInputDeviceLibrary::GetPrimaryInputDeviceForUser(FPlatformUserId UserId)
```

AST · строки 101–104

```
103 Возвращает IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(UserId)
```

<a id="sym-1329266"></a>

## UInputDeviceLibrary::GetInputDeviceConnectionState

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 106 · function

```
EInputDeviceConnectionState UInputDeviceLibrary::GetInputDeviceConnectionState(const FInputDeviceId DeviceId)
```

AST · строки 106–109

```
108 Возвращает IPlatformInputDeviceMapper::Get().GetInputDeviceConnectionState(DeviceId)
```

<a id="sym-1329267"></a>

## UInputDeviceLibrary::IsValidInputDevice

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 111 · function

```
bool UInputDeviceLibrary::IsValidInputDevice(FInputDeviceId DeviceId)
```

Возвращает результат DeviceId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает DeviceId.IsValid()
```

<a id="sym-1329268"></a>

## UInputDeviceLibrary::IsValidPlatformId

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 116 · function

```
bool UInputDeviceLibrary::IsValidPlatformId(FPlatformUserId UserId)
```

Возвращает результат UserId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает UserId.IsValid()
```

<a id="sym-1329269"></a>

## UInputDeviceLibrary::PlatformUserId_None

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 121 · function

```
FPlatformUserId UInputDeviceLibrary::PlatformUserId_None()
```

AST · строки 121–124

```
123 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1329270"></a>

## UInputDeviceLibrary::InputDeviceId_None

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 126 · function

```
FInputDeviceId UInputDeviceLibrary::InputDeviceId_None()
```

AST · строки 126–129

```
128 Возвращает INPUTDEVICEID_NONE
```

<a id="sym-1329271"></a>

## UInputDeviceLibrary::EqualEqual_PlatformUserId

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 131 · function

```
bool UInputDeviceLibrary::EqualEqual_PlatformUserId(FPlatformUserId A,FPlatformUserId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 131–134

```
133 Возвращает A == B
```

<a id="sym-1329272"></a>

## UInputDeviceLibrary::NotEqual_PlatformUserId

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 136 · function

```
bool UInputDeviceLibrary::NotEqual_PlatformUserId(FPlatformUserId A,FPlatformUserId B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 136–139

```
138 Возвращает A != B
```

<a id="sym-1329273"></a>

## UInputDeviceLibrary::EqualEqual_InputDeviceId

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 141 · function

```
bool UInputDeviceLibrary::EqualEqual_InputDeviceId(FInputDeviceId A,FInputDeviceId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 141–144

```
143 Возвращает A == B
```

<a id="sym-1329274"></a>

## UInputDeviceLibrary::NotEqual_InputDeviceId

Source/Runtime/Engine/Private/InputDeviceLibrary.cpp, строка 146 · function

```
bool UInputDeviceLibrary::NotEqual_InputDeviceId(FInputDeviceId A,FInputDeviceId B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 146–149

```
148 Возвращает A != B
```

<a id="sym-1329275"></a>

## UInputKeyDelegateBinding::UInputKeyDelegateBinding

Source/Runtime/Engine/Private/InputKeyDelegateBinding.cpp, строка 8 · function

```
UInputKeyDelegateBinding::UInputKeyDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1329276"></a>

## UInputKeyDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Private/InputKeyDelegateBinding.cpp, строка 13 · function

```
void UInputKeyDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 13–46

```
15 Объявляет — TArray<FInputKeyBinding> BindsToAdd;
17 Цикл — for (int32 BindIndex=0; BindIndex<InputKeyDelegateBindings.Num(); ++BindIndex)
19   Объявляет — const FBlueprintInputKeyDelegateBinding& Binding = InputKeyDelegateBindings[BindIndex];
21   Объявляет — FInputKeyBinding KB( Binding.InputChord, Binding.InputKeyEvent );
22   Записывает в KB.bConsumeInput значение Binding.bConsumeInput
23   Записывает в KB.bExecuteWhenPaused значение Binding.bExecuteWhenPaused
24   Вызывает KB.KeyDelegate.BindDelegate(ObjectToBindTo, Binding.FunctionNameToBind)
26   Если (Binding.bOverrideParentBinding)
28     Цикл — for (int32 ExistingIndex = InputComponent->KeyBindings.Num() - 1; ExistingIndex >= 0; --ExistingIndex)
30       Объявляет — const FInputKeyBinding& ExistingBind = InputComponent->KeyBindings[ExistingIndex];
31       Если (ExistingBind.Chord == KB.Chord && ExistingBind.KeyEvent == KB.KeyEvent)
33         Вызывает InputComponent->KeyBindings.RemoveAt(ExistingIndex)
39   Вызывает BindsToAdd.Add(KB)
42 Цикл — for (int32 Index=0; Index < BindsToAdd.Num(); ++Index)
44   Вызывает InputComponent->KeyBindings.Add(BindsToAdd[Index])
```

<a id="sym-1329277"></a>

## FInputKeyEventArgs::FInputKeyEventArgs

Source/Runtime/Engine/Private/InputKeyEventArgs.cpp, строка 7 · function

```
FInputKeyEventArgs::FInputKeyEventArgs(FViewport * InViewport,const FInputDeviceId InInputDevice,const FKey & InKey,const EInputEvent InEvent,const float InAmountDepressed,const bool bInIsTouchEvent,const uint64 InEventTimestamp)
```

AST · строки 7–28

```
15 Инициализирует — : Viewport(InViewport) , InputDevice(InInputDevice) , Key(InKey) , Event(InEvent) , AmountDepressed(InAmountDepressed) , bIsTouchEvent(bInIsTouchEvent) , EventTimestamp(InEventTimestamp)
26 Объявляет — const FPlatformUserId UserID = IPlatformInputDeviceMapper::Get().GetUserForInputDevice(InInputDevice);
27 Записывает в ControllerId значение FPlatformMisc::GetUserIndexForPlatformUser(UserID)
```

<a id="sym-1329278"></a>

## FInputKeyEventArgs::CreateSimulated

Source/Runtime/Engine/Private/InputKeyEventArgs.cpp, строка 30 · function

```
FInputKeyEventArgs FInputKeyEventArgs::CreateSimulated(const FKey & InKey,const EInputEvent InEvent,const float AmountDepressed,const int32 InNumSamplesOverride,const FInputDeviceId InputDevice,const bool bIsTouchEvent,FViewport * Viewport)
```

AST · строки 30–59

```
40 Объявляет — FInputKeyEventArgs OutArgs = FInputKeyEventArgs( /*InViewport*/ Viewport, /*InInputDevice*/ InputDevice, /*InKey*/ InKey, /*InEvent*/ InEvent, /*InAmountDepressed*/ AmountDepressed, /*bInIsTouchEvent*/ bIsTouchEvent, /*InEventTimestamp*/ FPlatformTime::Cycles64() // Set the timestamp to right now );
50 Записывает в OutArgs.NumSamples значение InNumSamplesOverride == -1 ? (InKey.IsAnalog() ? 1 : 0) : // By default, set the number of samples to 1 for analog keys and 0 for digital keys. InNumSamplesOverride
56 Записывает в OutArgs.bIsSimulatedInput значение true
58 Возвращает OutArgs
```

<a id="sym-1329279"></a>

## FInputKeyEventArgs::GetPlatformUser

Source/Runtime/Engine/Private/InputKeyEventArgs.cpp, строка 62 · function

```
FPlatformUserId FInputKeyEventArgs::GetPlatformUser() const
```

AST · строки 62–65

```
64 Возвращает IPlatformInputDeviceMapper::Get().GetUserForInputDevice(InputDevice)
```

<a id="sym-1329280"></a>

## UInputTouchDelegateBinding::UInputTouchDelegateBinding

Source/Runtime/Engine/Private/InputTouchDelegateBinding.cpp, строка 8 · function

```
UInputTouchDelegateBinding::UInputTouchDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1329281"></a>

## UInputTouchDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Private/InputTouchDelegateBinding.cpp, строка 13 · function

```
void UInputTouchDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 13–45

```
15 Объявляет — TArray<FInputTouchBinding> BindsToAdd;
17 Цикл — for (int32 BindIndex=0; BindIndex<InputTouchDelegateBindings.Num(); ++BindIndex)
19   Объявляет — const FBlueprintInputTouchDelegateBinding& Binding = InputTouchDelegateBindings[BindIndex];
21   Объявляет — FInputTouchBinding TB( Binding.InputKeyEvent );
22   Записывает в TB.bConsumeInput значение Binding.bConsumeInput
23   Записывает в TB.bExecuteWhenPaused значение Binding.bExecuteWhenPaused
24   Вызывает TB.TouchDelegate.BindDelegate(ObjectToBindTo, Binding.FunctionNameToBind)
26   Если (Binding.bOverrideParentBinding)
28     Цикл — for (int32 ExistingIndex = InputComponent->TouchBindings.Num() - 1; ExistingIndex >= 0; --ExistingIndex)
30       Если (InputComponent->TouchBindings[ExistingIndex].KeyEvent != TB.KeyEvent)
32         Вызывает InputComponent->TouchBindings.RemoveAt(ExistingIndex)
38   Вызывает BindsToAdd.Add(TB)
41 Цикл — for (int32 Index=0; Index < BindsToAdd.Num(); ++Index)
43   Вызывает InputComponent->TouchBindings.Add(BindsToAdd[Index])
```

<a id="sym-1329282"></a>

## UInputVectorAxisDelegateBinding::UInputVectorAxisDelegateBinding

Source/Runtime/Engine/Private/InputVectorAxisDelegateBinding.cpp, строка 9 · function

```
UInputVectorAxisDelegateBinding::UInputVectorAxisDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1329283"></a>

## UInputVectorAxisDelegateBinding::BindToInputComponent

Source/Runtime/Engine/Private/InputVectorAxisDelegateBinding.cpp, строка 14 · function

```
void UInputVectorAxisDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 14–47

```
16 Объявляет — TArray<FInputVectorAxisBinding> BindsToAdd;
18 Цикл — for (int32 BindIndex=0; BindIndex<InputAxisKeyDelegateBindings.Num(); ++BindIndex)
20   Объявляет — const FBlueprintInputAxisKeyDelegateBinding& Binding = InputAxisKeyDelegateBindings[BindIndex];
22   Объявляет — FInputVectorAxisBinding VAB( Binding.AxisKey );
23   Записывает в VAB.bConsumeInput значение Binding.bConsumeInput
24   Записывает в VAB.bExecuteWhenPaused значение Binding.bExecuteWhenPaused
25   Вызывает VAB.AxisDelegate.BindDelegate(ObjectToBindTo, Binding.FunctionNameToBind)
27   Если (Binding.bOverrideParentBinding)
29     Цикл — for (int32 ExistingIndex = InputComponent->VectorAxisBindings.Num() - 1; ExistingIndex >= 0; --ExistingIndex)
31       Объявляет — const FInputVectorAxisBinding& ExistingBind = InputComponent->VectorAxisBindings[ExistingIndex];
32       Если (ExistingBind.AxisKey == VAB.AxisKey)
34         Вызывает InputComponent->VectorAxisBindings.RemoveAt(ExistingIndex)
40   Вызывает BindsToAdd.Add(VAB)
43 Цикл — for (int32 Index=0; Index < BindsToAdd.Num(); ++Index)
45   Вызывает InputComponent->VectorAxisBindings.Add(BindsToAdd[Index])
```

<a id="sym-1329284"></a>

## FInstanceDataHelpers::HashPrimitiveLocalToWorld

Source/Runtime/Engine/Private/InstanceData/InstanceDataHelpers.cpp, строка 12 · function

```
uint32 FInstanceDataHelpers::HashPrimitiveLocalToWorld(const FRenderTransform & M,const FVector & PrimitiveWorldSpaceOffset)
```

AST · строки 12–22

```
15 Возвращает HashCombineFast( GetTypeHash(FMath::RoundToInt(M.TransformRows[0][0])), GetTypeHash(FMath::RoundToInt(M.TransformRows[0][1])), GetTypeHash(FMath::RoundToInt(M.TransformRows[0][2])), GetTypeHash(FMath::RoundToInt(M.TransformRows[1][0])), GetTypeHash(FMath::RoundToInt(M.TransformRows[1][1])), GetTypeHash(FMath::RoundToInt(M.TransformRows[1][2])), GetTypeHash(FMath::RoundToInt(M.TransformRows[2][0])), GetTypeHash(FMath::RoundToInt(M.TransformRows[2][1])), GetTypeHash(FMath::RoundToInt(M.TransformRows[2][2])), GetTypeHash(FMath::RoundToInt(M.Origin[0])), GetTypeHash(FMath::RoundToInt(M.Origin[1])), GetTypeHash(FMath::RoundToInt(M.Origin[2])), GetTypeHash(FMath::RoundToInt(PrimitiveWorldSpaceOffset[0])), GetTypeHash(FMath::RoundToInt(PrimitiveWorldSpaceOffset[1])), GetTypeHash(FMath::RoundToInt(PrimitiveWorldSpaceOffset[2])) )
```

<a id="sym-1329285"></a>

## FInstanceDataHelpers::GenerateInstanceRandomIDs

Source/Runtime/Engine/Private/InstanceData/InstanceDataHelpers.cpp, строка 24 · function

```
void FInstanceDataHelpers::GenerateInstanceRandomIDs(int32 InstancingRandomSeed,const TArray<FInstancedStaticMeshRandomSeed> & AdditionalRandomSeeds,TArrayView<float> OutRandomIDs)
```

AST · строки 24–39

```
26 Объявляет — FRandomStream RandomStream(InstancingRandomSeed);
27 Объявляет — TArray<FInstancedStaticMeshRandomSeed>::TConstIterator SeedsIt = AdditionalRandomSeeds.CreateConstIterator();
28 Объявляет — int32 SeedResetIndex = SeedsIt ? SeedsIt->StartInstanceIndex : INDEX_NONE;
29 Цикл — for (int32 Index = 0; Index < OutRandomIDs.Num(); ++Index)
31   Если (Index == SeedResetIndex)
33     Записывает в RandomStream значение FRandomStream(SeedsIt->RandomSeed)
34     Операция — ++SeedsIt
35     Записывает в SeedResetIndex значение SeedsIt ? SeedsIt->StartInstanceIndex : INDEX_NONE
37   Записывает в OutRandomIDs[Index] значение RandomStream.GetFraction()
```

<a id="sym-1329286"></a>

## FInstanceDataHelpers::GenerateInstanceRandomIDs

Source/Runtime/Engine/Private/InstanceData/InstanceDataHelpers.cpp, строка 41 · function

```
TArray<float> FInstanceDataHelpers::GenerateInstanceRandomIDs(int32 InstanceCount,int32 InstancingRandomSeed,const TArray<FInstancedStaticMeshRandomSeed> & AdditionalRandomSeeds)
```

AST · строки 41–47

```
43 Объявляет — TArray<float> RandomIDs;
44 Вызывает RandomIDs.SetNumUninitialized(InstanceCount)
45 Вызывает GenerateInstanceRandomIDs(InstancingRandomSeed, AdditionalRandomSeeds, RandomIDs)
46 Возвращает RandomIDs
```

<a id="sym-1329287"></a>

## FInstanceDataHelpers::BuildSpatialHashData

Source/Runtime/Engine/Private/InstanceData/InstanceDataHelpers.cpp, строка 51 · function

```
FInstanceDataHelpers::FSpatialHashResult FInstanceDataHelpers::BuildSpatialHashData(int32 NumInstances,TFunctionRef<FSphere (int32)> GetWorldSpaceInstanceSphere)
```

AST · строки 51–115

```
53 Объявляет — int32 MinLevel = 0;
54 Объявляет — static const auto CVarInstanceHierarchyMinCellSize = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.SceneCulling.MinCellSize"));
55 Если (CVarInstanceHierarchyMinCellSize)
57   Записывает в MinLevel значение RenderingSpatialHash::CalcLevel(CVarInstanceHierarchyMinCellSize->GetValueOnAnyThread() - 1.0)
60 Объявляет — FSpatialHashSortBuilder SortBuilder;
61 Вызывает SortBuilder.BuildOptimizedSpatialHashOrder(NumInstances, MinLevel, GetWorldSpaceInstanceSphere)
66 Объявляет — FSpatialHashResult Result;
67 Вызывает Result.ReorderTable.SetNumUninitialized(NumInstances)
69 Объявляет — FInstanceSceneDataBuffers::FCompressedSpatialHashItem CurrentItem;
70 Записывает в CurrentItem.NumInstances значение 0
72 Объявляет — bool bIsIdentityIndexMap = true;
74 Цикл — for (int32 Index = 0; Index < SortBuilder.SortedInstances.Num(); ++Index)
77   Объявляет — int32 ComponentInstanceIndex = SortBuilder.SortedInstances[Index].InstanceIndex;
78   Записывает в bIsIdentityIndexMap значение bIsIdentityIndexMap && (Index == ComponentInstanceIndex)
79   Записывает в Result.ReorderTable[Index] значение ComponentInstanceIndex
82   Объявляет — FSphere CellRelInstanceSphere = GetWorldSpaceInstanceSphere(ComponentInstanceIndex);
83   Обновляет CellRelInstanceSphere.Center операцией -= с RenderingSpatialHash::CalcWorldCellCenter(SortBuilder.SortedInstances[Index].InstanceLoc)
86   Объявляет — bool bSameLoc = CurrentItem.NumInstances > 0 && CurrentItem.Location == SortBuilder.SortedInstances[Index].InstanceLoc;
87   Если (bSameLoc)
89     Обновляет CurrentItem.NumInstances операцией += с 1
90     Обновляет CurrentItem.ExplicitBounds операцией += с FRenderBounds(CellRelInstanceSphere)
92   Иначе
94     Если (CurrentItem.NumInstances > 0)
96       Вызывает Result.SpatialHashes.Add(CurrentItem)
98     Записывает в CurrentItem.Location значение SortBuilder.SortedInstances[Index].InstanceLoc
99     Записывает в CurrentItem.NumInstances значение 1
100     Записывает в CurrentItem.ExplicitBounds значение FRenderBounds(CellRelInstanceSphere)
103 Если (CurrentItem.NumInstances > 0)
105   Вызывает Result.SpatialHashes.Add(CurrentItem)
109 Если (bIsIdentityIndexMap)
111   Вызывает Result.ReorderTable.Reset()
114 Возвращает Result
```

<a id="sym-1329288"></a>

## ApplyDataChanges

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 34 · function

```
void ApplyDataChanges(FInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,int32 PostUpdateNumInstances,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

AST · строки 34–73

```
36 Записывает в ProxyData.PrimitiveToRelativeWorld значение ChangeSet.PrimitiveToRelativeWorld
37 Записывает в ProxyData.PrimitiveWorldSpaceOffset значение ChangeSet.PrimitiveWorldSpaceOffset
40 Объявляет — const FVector3f PadExtent = GetLocalBoundsPadExtent(ProxyData.PrimitiveToRelativeWorld, ChangeSet.AbsMaxDisplacement);
41 Если (!ChangeSet.Flags.bHasPerInstanceLocalBounds)
43   Записывает в ProxyData.InstanceLocalBounds значение MoveTemp(ChangeSet.InstanceLocalBounds)
45   Перебор — for (FRenderBounds& Bounds : ProxyData.InstanceLocalBounds)
47     Обновляет Bounds.Min операцией -= с PadExtent
48     Обновляет Bounds.Max операцией += с PadExtent
51 Иначе
53   Вызывает ChangeSet.GetLocalBoundsReader().Scatter(ProxyData.InstanceLocalBounds, [PadExtent](FRenderBounds& Bounds) -> void { Bounds.Min -= PadExtent; Bounds.Max += PadExtent; }, IndexRemap)
61 Вызывает ApplyTransformUpdates(ChangeSet.GetTransformDelta(), IndexRemap, ChangeSet.PrimitiveToRelativeWorld, ChangeSet.Transforms, PostUpdateNumInstances, ProxyData.InstanceToPrimitiveRelative)
62 Если (ChangeSet.Flags.bHasPerInstanceDynamicData)
64   Объявляет — FRenderTransform PrevPrimitiveToRelativeWorld = ChangeSet.PreviousPrimitiveToRelativeWorld.Get(ChangeSet.PrimitiveToRelativeWorld);
65   Вызывает ApplyTransformUpdates(ChangeSet.GetTransformDelta(), IndexRemap, PrevPrimitiveToRelativeWorld, ChangeSet.PrevTransforms, PostUpdateNumInstances, ProxyData.PrevInstanceToPrimitiveRelative)
67 Иначе
69   Вызывает ProxyData.PrevInstanceToPrimitiveRelative.Reset()
72 Вызывает ApplyAttributeChanges(ChangeSet, IndexRemap, ProxyData)
```

<a id="sym-1329289"></a>

## ApplyDataChanges::__anon866d1b200102

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 54 · function

```
void ApplyDataChanges::__anon866d1b200102(FRenderBounds& Bounds)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [PadExtent]
55 Обновляет Bounds.Min операцией -= с PadExtent
56 Обновляет Bounds.Max операцией += с PadExtent
```

<a id="sym-1329290"></a>

## FUpdatableInstanceDataSceneProxy::GetUpdateTaskInfo

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 80 · function

```
FInstanceDataUpdateTaskInfo * FUpdatableInstanceDataSceneProxy::GetUpdateTaskInfo()
```

Применяет унарный оператор & к InstanceDataUpdateTaskInfo и возвращает результат.

AST · строки 80–83

```
82 Возвращает &InstanceDataUpdateTaskInfo
```

<a id="sym-1329291"></a>

## FUpdatableInstanceDataSceneProxy::Update

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 85 · function

```
void FUpdatableInstanceDataSceneProxy::Update(FInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 85–147

```
87 Вызывает SCOPED_NAMED_EVENT(FISMCInstanceDataSceneProxy_Update, FColor::Emerald)
88 Вызывает check(!ChangeSet.IsFullUpdate())
90 Ветка препроцессора — #if WITH_EDITOR
92   Если (ChangeSet.HitProxyContainer)
94     Записывает в HitProxyContainer значение MoveTemp(ChangeSet.HitProxyContainer)
98 Вызывает DecStatCounters()
100 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
101 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
103 Объявляет — int32 PostUpdateNumInstances = ChangeSet.NumSourceInstances;
110 Объявляет — const auto IndexDelta = ChangeSet.GetIndexChangedDelta();
111 Цикл — for (auto It = IndexDelta.GetIterator(); It; ++It)
114   Объявляет — const int32 ToIndex = It.GetIndex();
115   Если (!ChangeSet.InstanceAttributeTracker.TestFlag<FInstanceAttributeTracker::EFlag::Added>(ToIndex))
117     Объявляет — int32 ItemIndex = It.GetItemIndex();
118     Объявляет — FPrimitiveInstanceId InstanceId = ChangeSet.bIdentityIdMap ? FPrimitiveInstanceId{ToIndex} : ChangeSet.IndexToIdMapDeltaData[ItemIndex];
119     Если (InstanceIdIndexMap.IsValidId(InstanceId))
121       Объявляет — const int32 FromIndex = InstanceIdIndexMap.IdToIndex(InstanceId);
123       Записывает в ProxyData.InstanceToPrimitiveRelative[ToIndex] значение ProxyData.InstanceToPrimitiveRelative[FromIndex]
124       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceCustomData, ProxyData.InstanceCustomData, FromIndex, ToIndex, ProxyData.NumCustomDataFloats)
125       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceRandom, ProxyData.InstanceRandomIDs, FromIndex, ToIndex)
126       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceLMSMUVBias, ProxyData.InstanceLightShadowUVBias, FromIndex, ToIndex)
127       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceSkinningData, ProxyData.InstanceSkinningData, FromIndex, ToIndex)
128       Ветка препроцессора — #if WITH_EDITOR
129         Вызывает CondMove(ProxyData.Flags.bHasPerInstanceEditorData, ProxyData.InstanceEditorData, FromIndex, ToIndex)
134 Записывает в ProxyData.Flags значение ChangeSet.Flags
136 Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap(), InstanceIdIndexMap)
137 Вызывает check(ChangeSet.NumSourceInstances == InstanceIdIndexMap.GetMaxInstanceIndex())
139 Объявляет — FIdentityIndexRemap IndexRemap;
140 Вызывает ApplyDataChanges(ChangeSet, IndexRemap, PostUpdateNumInstances, ProxyData)
142 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
144 Вызывает InstanceSceneDataBuffers.ValidateData()
146 Вызывает IncStatCounters()
```

<a id="sym-1329292"></a>

## FUpdatableInstanceDataSceneProxy::Build

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 149 · function

```
void FUpdatableInstanceDataSceneProxy::Build(FInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 149–204

```
151 Вызывает DecStatCounters()
152 Вызывает check(ChangeSet.IsFullUpdate())
156 Ветка препроцессора — #if WITH_EDITOR
159   Если (ChangeSet.HitProxyContainer)
161     Записывает в HitProxyContainer значение MoveTemp(ChangeSet.HitProxyContainer)
165 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
166 Объявляет — FInstanceSceneDataBuffers::FWriteView WriteView = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
168 Записывает в WriteView.Flags значение ChangeSet.Flags
170 Если (ChangeSet.PrecomputedOptimizationData)
175   Вызывает InstanceIdIndexMap.Reset(ChangeSet.NumSourceInstances)
179   Если (ChangeSet.PrecomputedOptimizationData->ProxyIndexToComponentIndexRemap.IsEmpty())
181     Вызывает ApplyDataChanges(ChangeSet, FIdentityIndexRemap(), InstanceIdIndexMap.GetMaxInstanceIndex(), WriteView)
183   Иначе
185     Объявляет — FSrcIndexRemap SortedInstancesRemap(ChangeSet.PrecomputedOptimizationData->ProxyIndexToComponentIndexRemap);
186     Вызывает ApplyDataChanges(ChangeSet, SortedInstancesRemap, InstanceIdIndexMap.GetMaxInstanceIndex(), WriteView)
189   Вызывает InstanceSceneDataBuffers.SetImmutable(FInstanceSceneDataImmutable(ChangeSet.PrecomputedOptimizationData->Hashes), WriteView.AccessTag)
191 Иначе
193   Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap(), InstanceIdIndexMap)
194   Вызывает check(ChangeSet.NumSourceInstances == InstanceIdIndexMap.GetMaxInstanceIndex())
196   Объявляет — FIdentityIndexRemap IndexRemap;
197   Вызывает ApplyDataChanges(ChangeSet, IndexRemap, InstanceIdIndexMap.GetMaxInstanceIndex(), WriteView)
199 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
201 Вызывает InstanceSceneDataBuffers.ValidateData()
203 Вызывает IncStatCounters()
```

<a id="sym-1329293"></a>

## FInstanceDataManager::FInstanceDataManager

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 215 · function

```
FInstanceDataManager::FInstanceDataManager(UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 215–228

```
216 Инициализирует — : bNumCustomDataChanged(false) , bTransformChangedAllInstances(false) , bPrimitiveTransformChanged(false) , bAnyInstanceChange(false) , PrimitiveComponent(InPrimitiveComponent)
223 Если (PrimitiveComponent.IsValid() && PrimitiveComponent->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
225   Записывает в TrackingState значение ETrackingState::Disabled
227 Вызывает LOG_INST_DATA(TEXT("FInstanceDataManager %s, TrackingState=%s"), *PrimitiveComponent->GetFullName(), TrackingState == ETrackingState::Disabled ? TEXT("Disabled") : TEXT("Initial"))
```

<a id="sym-1329294"></a>

## FInstanceDataManager::Add

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 230 · function

```
FPrimitiveInstanceId FInstanceDataManager::Add(int32 InInstanceAddAtIndex)
```

AST · строки 230–304

```
232 Если (GetState() == ETrackingState::Disabled)
234   Возвращает FPrimitiveInstanceId{}
237 Вызывает ValidateMapping()
240 Объявляет — bool bIsInsert = InInstanceAddAtIndex != GetMaxInstanceIndex();
243 Если (bIsInsert && HasIdentityMapping())
245   Вызывает CreateExplicitIdentityMapping()
248 Вызывает MarkComponentRenderInstancesDirty()
250 Если (HasIdentityMapping())
252   Объявляет — int32 InstanceId = NumInstances++;
253   Вызывает MarkChangeHelper<EChangeFlag::Added>(InstanceId)
255   Вызывает LOG_INST_DATA(TEXT("Add(IDX: %d, bInsert: %d) -> Id: %d"), InInstanceAddAtIndex, bInsert ? 1 : 0, InstanceId)
256   Возвращает FPrimitiveInstanceId { InstanceId }
259 Объявляет — FPrimitiveInstanceId InstanceId{ValidInstanceIdMask.FindAndSetFirstZeroBit(IdSearchStartIndex)};
260 Если (!InstanceId.IsValid())
262   Записывает в InstanceId значение FPrimitiveInstanceId{ValidInstanceIdMask.Add(true)}
265 Записывает в IdSearchStartIndex значение InstanceId.Id
266 Вызывает IdToIndexMap.SetNumUninitialized(ValidInstanceIdMask.Num())
269 Если (InInstanceAddAtIndex != IndexToIdMap.Num())
271   Вызывает check(bIsInsert)
272   Записывает в IdToIndexMap[InstanceId.Id] значение InInstanceAddAtIndex
273   Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), InstanceId.Id, InInstanceAddAtIndex)
275   Вызывает IndexToIdMap.Insert(InstanceId, InInstanceAddAtIndex)
277   Цикл — for (int32 Index = InInstanceAddAtIndex + 1; Index < IndexToIdMap.Num(); ++Index)
279     Объявляет — FPrimitiveInstanceId MovedId = IndexToIdMap[Index];
280     Записывает в IdToIndexMap[MovedId.Id] значение Index
281     Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), MovedId.GetAsIndex(), Index)
282     Вызывает InstanceUpdateTracker.MarkIndex<EChangeFlag::IndexChanged>(Index, GetMaxInstanceIndex())
289 Иначе
291   Объявляет — int32 InstanceIndex = IndexToIdMap.Num();
292   Записывает в IdToIndexMap[InstanceId.Id] значение InstanceIndex
293   Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), InstanceId.Id, InstanceIndex)
295   Вызывает IndexToIdMap.Add(InstanceId)
297 Записывает в NumInstances значение IndexToIdMap.Num()
298 Вызывает check(ValidInstanceIdMask.Num() >= NumInstances)
299 Вызывает MarkChangeHelper<EChangeFlag::Added>(InstanceId)
300 Вызывает LOG_INST_DATA(TEXT("Add(IDX: %d, bIsInsert: %d) -> Id: %d"), InInstanceAddAtIndex, bIsInsert, InstanceId.Id)
302 Вызывает ValidateMapping()
303 Возвращает InstanceId
```

<a id="sym-1329295"></a>

## FInstanceDataManager::RemoveAtSwap

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 306 · function

```
void FInstanceDataManager::RemoveAtSwap(int32 InstanceIndex)
```

AST · строки 306–350

```
308 Если (GetState() == ETrackingState::Disabled)
310   Завершает вызов без значения
313 Вызывает ValidateMapping()
315 Объявляет — FPrimitiveInstanceId InstanceId = IndexToId(InstanceIndex);
317 Вызывает InstanceUpdateTracker.RemoveAtSwap(InstanceId, InstanceIndex, GetMaxInstanceIndex())
320 Объявляет — const bool bCausesReordering = InstanceIndex != NumInstances - 1;
321 Если (bCausesReordering && HasIdentityMapping())
323   Вызывает CreateExplicitIdentityMapping()
326 Вызывает MarkComponentRenderInstancesDirty()
327 Вызывает FreeInstanceId(InstanceId)
330 Если (HasIdentityMapping())
332   Вызывает check(!bCausesReordering)
333   Операция — --NumInstances
334   Вызывает LOG_INST_DATA(TEXT("RemoveAtSwap(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
335   Завершает вызов без значения
338 Объявляет — FPrimitiveInstanceId LastInstanceId = IndexToIdMap.Pop();
339 Записывает в NumInstances значение IndexToIdMap.Num()
340 Вызывает check(ValidInstanceIdMask.Num() >= NumInstances)
342 Если (InstanceId != LastInstanceId)
344   Записывает в IdToIndexMap[LastInstanceId.Id] значение InstanceIndex
345   Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), LastInstanceId.Id, InstanceIndex)
346   Записывает в IndexToIdMap[InstanceIndex] значение LastInstanceId
348 Вызывает ValidateMapping()
349 Вызывает LOG_INST_DATA(TEXT("RemoveAtSwap(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
```

<a id="sym-1329296"></a>

## FInstanceDataManager::RemoveAt

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 352 · function

```
void FInstanceDataManager::RemoveAt(int32 InstanceIndex)
```

AST · строки 352–402

```
354 Если (GetState() == ETrackingState::Disabled)
356   Завершает вызов без значения
359 Вызывает ValidateMapping()
361 Объявляет — FPrimitiveInstanceId InstanceId = IndexToId(InstanceIndex);
363 Вызывает InstanceUpdateTracker.RemoveAt(InstanceId, InstanceIndex, GetMaxInstanceIndex())
365 Объявляет — const bool bCausesReordering = InstanceIndex != NumInstances - 1;
366 Если (bCausesReordering && HasIdentityMapping())
368   Вызывает CreateExplicitIdentityMapping()
371 Вызывает MarkComponentRenderInstancesDirty()
372 Вызывает FreeInstanceId(InstanceId)
375 Если (HasIdentityMapping())
377   Вызывает check(!bCausesReordering)
378   Операция — --NumInstances
379   Вызывает LOG_INST_DATA(TEXT("RemoveAt(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
380   Завершает вызов без значения
383 Если (InstanceIndex == IndexToIdMap.Num() - 1)
385   Вызывает IndexToIdMap.SetNum(InstanceIndex)
387 Иначе
389   Вызывает IndexToIdMap.RemoveAt(InstanceIndex)
390   Цикл — for (int32 Index = InstanceIndex; Index < IndexToIdMap.Num(); ++Index)
392     Объявляет — FPrimitiveInstanceId MovedId = IndexToIdMap[Index];
393     Записывает в IdToIndexMap[MovedId.Id] значение Index
394     Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), MovedId.GetAsIndex(), Index)
397 Записывает в NumInstances значение IndexToIdMap.Num()
398 Вызывает check(ValidInstanceIdMask.Num() >= NumInstances)
399 Вызывает LOG_INST_DATA(TEXT("RemoveAt(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
401 Вызывает ValidateMapping()
```

<a id="sym-1329297"></a>

## FInstanceDataManager::TransformChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 404 · function

```
void FInstanceDataManager::TransformChanged(int32 InstanceIndex)
```

AST · строки 404–408

```
406 Вызывает LOG_INST_DATA(TEXT("TransformChanged(IDX: %d)"), InstanceIndex)
407 Вызывает MarkChangeHelper<EChangeFlag::TransformChanged>( InstanceIndex)
```

<a id="sym-1329298"></a>

## FInstanceDataManager::TransformChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 410 · function

```
void FInstanceDataManager::TransformChanged(FPrimitiveInstanceId InstanceId)
```

AST · строки 410–414

```
412 Вызывает LOG_INST_DATA(TEXT("TransformChanged(ID: %d)"), InstanceId.Id)
413 Вызывает MarkChangeHelper<EChangeFlag::TransformChanged>(InstanceId)
```

<a id="sym-1329299"></a>

## FInstanceDataManager::TransformsChangedAll

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 416 · function

```
void FInstanceDataManager::TransformsChangedAll()
```

AST · строки 416–426

```
418 Если (GetState() == ETrackingState::Disabled)
420   Завершает вызов без значения
423 Вызывает LOG_INST_DATA(TEXT("TransformsChangedAll(%s)"), TEXT(""))
424 Записывает в bTransformChangedAllInstances значение true
425 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329300"></a>

## FInstanceDataManager::CustomDataChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 428 · function

```
void FInstanceDataManager::CustomDataChanged(int32 InstanceIndex)
```

AST · строки 428–432

```
430 Вызывает LOG_INST_DATA(TEXT("CustomDataChanged(IDX: %d)"), InstanceIndex)
431 Вызывает MarkChangeHelper<EChangeFlag::CustomDataChanged>(InstanceIndex)
```

<a id="sym-1329301"></a>

## FInstanceDataManager::SkinningDataChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 434 · function

```
void FInstanceDataManager::SkinningDataChanged(int32 InstanceIndex)
```

AST · строки 434–438

```
436 Вызывает LOG_INST_DATA(TEXT("SkinningDataChanged(IDX: %d)"), InstanceIndex)
437 Вызывает MarkChangeHelper<EChangeFlag::SkinningDataChanged>(InstanceIndex)
```

<a id="sym-1329302"></a>

## FInstanceDataManager::BakedLightingDataChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 440 · function

```
void FInstanceDataManager::BakedLightingDataChanged(int32 InstanceIndex)
```

AST · строки 440–445

```
442 Вызывает LOG_INST_DATA(TEXT("BakedLightingDataChanged(IDX: %d)"), InstanceIndex)
443 Записывает в AllChangedFlags.bHasPerInstanceLMSMUVBias значение true
444 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329303"></a>

## FInstanceDataManager::BakedLightingDataChangedAll

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 447 · function

```
void FInstanceDataManager::BakedLightingDataChangedAll()
```

AST · строки 447–457

```
449 Если (GetState() == ETrackingState::Disabled)
451   Завершает вызов без значения
454 Вызывает LOG_INST_DATA(TEXT("BakedLightingDataChangedAll(%s)"), TEXT(""))
455 Записывает в AllChangedFlags.bHasPerInstanceLMSMUVBias значение true
456 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329304"></a>

## FInstanceDataManager::NumCustomDataChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 459 · function

```
void FInstanceDataManager::NumCustomDataChanged()
```

AST · строки 459–469

```
461 Если (GetState() == ETrackingState::Disabled)
463   Завершает вызов без значения
466 Вызывает LOG_INST_DATA(TEXT("NumCustomDataChanged(%s)"), TEXT(""))
467 Записывает в bNumCustomDataChanged значение true
468 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329305"></a>

## FInstanceDataManager::EditorDataChangedAll

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 473 · function

```
void FInstanceDataManager::EditorDataChangedAll()
```

AST · строки 473–483

```
475 Если (GetState() == ETrackingState::Disabled)
477   Завершает вызов без значения
480 Вызывает LOG_INST_DATA(TEXT("EditorDataChangedAll(%s)"), TEXT(""))
481 Записывает в AllChangedFlags.bHasPerInstanceEditorData значение true
482 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329306"></a>

## FInstanceDataManager::PrimitiveTransformChanged

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 487 · function

```
void FInstanceDataManager::PrimitiveTransformChanged()
```

AST · строки 487–497

```
489 Если (GetState() == ETrackingState::Disabled)
491   Завершает вызов без значения
494 Вызывает LOG_INST_DATA(TEXT("PrimitiveTransformChanged(%s)"), TEXT(""))
495 Записывает в bPrimitiveTransformChanged значение true
496 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329307"></a>

## FInstanceDataManager::ClearInstances

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 499 · function

```
void FInstanceDataManager::ClearInstances()
```

AST · строки 499–512

```
501 Если (GetState() == ETrackingState::Disabled)
503   Завершает вызов без значения
506 Вызывает Reset(0)
507 Вызывает ValidInstanceIdMask.Empty()
508 Записывает в IdSearchStartIndex значение 0
510 Вызывает ClearChangeTracking()
511 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329308"></a>

## FInstanceDataManager::HasAnyInstanceChanges

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 514 · function

```
bool FInstanceDataManager::HasAnyInstanceChanges() const
```

AST · строки 514–518

```
516 Возвращает bAnyInstanceChange || bNumCustomDataChanged || AllChangedFlags.Packed != 0u || bTransformChangedAllInstances || InstanceUpdateTracker.HasAnyChanges()
```

<a id="sym-1329309"></a>

## FChangeDesc2::FChangeDesc2

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 540 · function

```
FChangeDesc2::FChangeDesc2(bool bFullChange=false)
```

AST · строки 540–544

```
542 Записывает в Packed значение 0u
543 Записывает в bUntrackedState значение bFullChange
```

<a id="sym-1329310"></a>

## FChangeDesc2::HasAnyChange

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 546 · function

```
bool FChangeDesc2::HasAnyChange() const
```

AST · строки 546–549

```
548 Возвращает Packed != 0u || ChangedFlags.Packed != 0u
```

<a id="sym-1329311"></a>

## ComputeAbsMaxDisplacement

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 552 · function

```
float ComputeAbsMaxDisplacement(const FInstanceDataManagerSourceDataDesc & ComponentData)
```

AST · строки 552–556

```
554 Возвращает FMath::Max(-ComponentData.PrimitiveMaterialDesc.MinMaxMaterialDisplacement.X, ComponentData.PrimitiveMaterialDesc.MinMaxMaterialDisplacement.Y) + ComponentData.PrimitiveMaterialDesc.MaxWorldPositionOffsetDisplacement
```

<a id="sym-1329312"></a>

## FInstanceDataManager::GatherDefaultData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 558 · function

```
void FInstanceDataManager::GatherDefaultData(const FInstanceDataManagerSourceDataDesc & ComponentData,FInstanceUpdateChangeSet & ChangeSet) const
```

AST · строки 558–586

```
561 Записывает в ChangeSet.MaxInstanceId значение GetMaxAllocatedInstanceId()
562 Записывает в ChangeSet.bIdentityIdMap значение IsIdentity()
564 Объявляет — const FVector3f PrimitiveWorldSpacePositionHigh = FDFVector3{ ComponentData.PrimitiveLocalToWorld.GetOrigin() }.High;
565 Записывает в ChangeSet.PrimitiveWorldSpaceOffset значение FVector{ PrimitiveWorldSpacePositionHigh }
566 Записывает в ChangeSet.PrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(PrimitiveWorldSpacePositionHigh, ComponentData.PrimitiveLocalToWorld).M
567 Записывает в ChangeSet.AbsMaxDisplacement значение ComputeAbsMaxDisplacement(ComponentData)
568 Если (ChangeSet.Flags.bHasPerInstanceCustomData)
570   Записывает в ChangeSet.NumCustomDataFloats значение ComponentData.NumCustomDataFloats
574 Если (!ChangeSet.bIdentityIdMap)
576   Вызывает Gather(ChangeSet.GetIndexChangedDelta(), ChangeSet.IndexToIdMapDeltaData, IndexToIdMap)
580 Если (!ChangeSet.Flags.bHasPerInstanceLocalBounds)
582   Вызывает check(ChangeSet.InstanceLocalBounds.IsEmpty())
584   Вызывает ChangeSet.SetSharedLocalBounds(ComponentData.MeshBounds)
```

<a id="sym-1329313"></a>

## FInstanceDataManager::InitChangeSet

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 588 · function

```
void FInstanceDataManager::InitChangeSet(const FInstanceDataManagerSourceDataDesc & ComponentData,FInstanceUpdateChangeSet & ChangeSet) const
```

AST · строки 588–595

```
591 Вызывает check(ChangeSet.bNeedFullUpdate)
592 Вызывает check(ChangeSet.Flags == ChangeSet.ForceFullFlags)
594 Вызывает GatherDefaultData(ComponentData, ChangeSet)
```

<a id="sym-1329314"></a>

## FInstanceDataManager::InitChangeSet

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 597 · function

```
void FInstanceDataManager::InitChangeSet(const FChangeDesc2 & ChangeDesc,const FInstanceDataManagerSourceDataDesc & ComponentData,FInstanceUpdateChangeSet & ChangeSet)
```

AST · строки 597–605

```
599 Записывает в ChangeSet.ForceFullFlags значение ChangeDesc.ChangedFlags
601 Записывает в ChangeSet.ForceFullFlags.bHasPerInstanceCustomData значение ChangeSet.ForceFullFlags.bHasPerInstanceCustomData || bNumCustomDataChanged
602 Записывает в ChangeSet.Flags значение ComponentData.Flags
604 Вызывает GatherDefaultData(ComponentData, ChangeSet)
```

<a id="sym-1329315"></a>

## FInstanceDataManager::FlushChanges

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 607 · function

```
bool FInstanceDataManager::FlushChanges(FInstanceDataManagerSourceDataDesc && ComponentData)
```

AST с фрагментами · строки 607–796

```
609 Если (GetState() == ETrackingState::Disabled)
611   Возвращает false
615 Вызывает check(!ComponentData.Flags.bHasPerInstanceCustomData || ComponentData.NumCustomDataFloats != 0)
618 Объявляет — const bool bIsUnattached = !InstanceDataProxy.IsValid() || InstanceDataProxy.GetSharedReferenceCount() == 1;
619 Если (!InstanceDataProxy.IsValid())
621   Записывает в InstanceDataProxy значение GetOrCreateProxyInternal()
624 Объявляет — float NewAbsMaxDisplacement = ComputeAbsMaxDisplacement(ComponentData);
626 Объявляет — FChangeDesc2 ChangeDesc;
627 Записывает в ChangeDesc.bUntrackedState значение GetState() != ETrackingState::Tracked && GetState() != ETrackingState::Optimized
630 Если (!ChangeDesc.bUntrackedState)
632   Записывает в ChangeDesc.bInstancesChanged значение HasAnyInstanceChanges()
635   Записывает в ChangeDesc.bPrimitiveTransformChanged значение bTransformChangedAllInstances || bPrimitiveTransformChanged
636   Записывает в ChangeDesc.bMaterialUsageFlagsChanged значение Flags != ComponentData.Flags
637   Записывает в ChangeDesc.bMaxDisplacementChanged значение AbsMaxDisplacement != NewAbsMaxDisplacement
638   Записывает в ChangeDesc.bStaticMeshBoundsChanged значение !MeshBounds.Equals(ComponentData.MeshBounds)
639   Записывает в ChangeDesc.ChangedFlags.Packed значение Flags.Packed ^ ComponentData.Flags.Packed
647 Записывает в AbsMaxDisplacement значение NewAbsMaxDisplacement
648 Записывает в MeshBounds значение ComponentData.MeshBounds
649 Записывает в Flags значение ComponentData.Flags
652 Записывает в NumCustomDataFloats значение ComponentData.NumCustomDataFloats
654 Если (!ChangeDesc.HasAnyChange())
656   Возвращает false
661 Если (GetState() == ETrackingState::Optimized)
663   Ветка препроцессора — #if !UE_BUILD_SHIPPING
664     Объявляет — static bool bLoggedOnce = false;
665     Если (!bLoggedOnce)
667       Вызывает UE_LOGF(LogTemp, Log, "Discarded PrecomputedOptimizationData")
668       Записывает в bLoggedOnce значение true
671   Вызывает PrecomputedOptimizationData.Reset()
675 Объявляет — ETrackingState SuccessorTrackingState = ETrackingState::Tracked;
677 Ветка препроцессора — #if WITH_EDITOR
681   Объявляет — bool bRebuildOptimized = CVarInstanceDataManagerBuildOptimizedForTesting.GetValueOnGameThread() && !(ChangeDesc.bUntrackedState && PrecomputedOptimizationData.IsValid());
683   Ветка препроцессора — #else
684     Объявляет — constexpr bool bRebuildOptimized = false;
686 Объявляет — bool bNeedFullUpdate = ChangeDesc.bUntrackedState // Note: this is a bit inefficient and we could resend just the relevant attributes, but happens only when the material changes which is hopefully not something we need to optimize for. || ChangeDesc.bMaterialUsageFlagsChanged // it was optimized so we need to build everything || GetState() == ETrackingState::Optimized || bRebuildOptimized;
694 Объявляет — FInstanceUpdateChangeSet ChangeSet( bNeedFullUpdate, MoveTemp(InstanceUpdateTracker), ComponentData.NumInstances);
699 Записывает в ChangeSet.bUpdateAllInstanceTransforms значение ChangeDesc.bPrimitiveTransformChanged || bTransformChangedAllInstances
701 Вызывает InitChangeSet(ChangeDesc, ComponentData, ChangeSet)
704 Вызывает ComponentData.BuildChangeSet(ChangeSet)
707 Вызывает check(!ChangeSet.Flags.bHasPerInstanceCustomData || NumCustomDataFloats == ChangeSet.NumCustomDataFloats)
711 Вызывает check(ChangeSet.Flags.bHasPerInstanceLocalBounds || ChangeSet.InstanceLocalBounds.Num() == 1)
716 Если (ChangeSet.Flags.bHasPerInstanceDynamicData)
719   Объявляет — TOptional<FTransform> PreviousTransform = FMotionVectorSimulation::Get().GetPreviousTransform(PrimitiveComponent.Get());
720   Если (PreviousTransform.IsSet())
722     Записывает в ChangeSet.PreviousPrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(FVector3f{ ChangeSet.PrimitiveWorldSpaceOffset }, PreviousTransform.GetValue().ToMatrixWithScale()).M
732 Вызывает ClearChangeTracking()
735 Объявляет — FInstanceDataBufferHeader InstanceDataBufferHeader;
737 Записывает в InstanceDataBufferHeader.NumInstances значение ChangeSet.NumSourceInstances
738 Записывает в InstanceDataBufferHeader.PayloadDataStride значение FInstanceSceneDataBuffers::CalcPayloadDataStride(ChangeSet.Flags, ChangeSet.NumCustomDataFloats, 0)
739 Записывает в InstanceDataBufferHeader.Flags значение ChangeSet.Flags
741 Вызывает CSV_CUSTOM_STAT_GLOBAL(NumInstanceTransformUpdates, ChangeSet.Transforms.Num(), ECsvCustomStatOp::Accumulate)
743 Ветка препроцессора — #if WITH_EDITOR
744   Если (bRebuildOptimized)
746     Вызывает check(ChangeSet.IsFullUpdate())
747     Вызывает LOG_INST_DATA(TEXT("Optimized Rebuild"))
749     Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, InstanceDataProxy, InstanceDataBufferHeader, [ChangeSet = MoveTemp(ChangeSet), InstanceDataProxy = InstanceDataProxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances] () mutable { // Build the optimization data on the fly. This path is only for testing purposes as we otherwise want the data to be pre-cooked & passed along. ChangeSet.PrecomputedOptimizationData = MakeShared<FPrecomputedInstanceSpatialHashData>(PrecomputeOptimizationData(ChangeSet)); InstanceDataProxy->Build(MoveTemp(ChangeSet)); check(NumHeaderInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances()); })
756     Записывает в SuccessorTrackingState значение ETrackingState::Optimized
758   Фрагмент с неоднозначным синтаксисом — else
760 Если (bNeedFullUpdate)
762   Вызывает LOG_INST_DATA(TEXT("Full Build %s"), TEXT(""))
763   Если (PrecomputedOptimizationData.IsValid())
765     Если (PrecomputedOptimizationData->PrimitiveLocalToWorldHash == FInstanceDataHelpers::HashPrimitiveLocalToWorld(ChangeSet.PrimitiveToRelativeWorld, ChangeSet.PrimitiveWorldSpaceOffset))
767       Вызывает LOG_INST_DATA(TEXT("  Optimized Build (%s)"), PrecomputedOptimizationData.IsValid() ? TEXT("Precomputed") : TEXT(""))
768       Записывает в ChangeSet.PrecomputedOptimizationData значение PrecomputedOptimizationData
769       Записывает в SuccessorTrackingState значение ETrackingState::Optimized
771     Иначе
773       Вызывает PrecomputedOptimizationData.Reset()
776   Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, InstanceDataProxy, InstanceDataBufferHeader, [ChangeSet = MoveTemp(ChangeSet), InstanceDataProxy = InstanceDataProxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances] () mutable { InstanceDataProxy->Build(MoveTemp(ChangeSet)); check(NumHeaderInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances()); })
782 Иначе
784   Вызывает LOG_INST_DATA(TEXT("Delta Update %s"), TEXT(""))
785   Вызывает check(!ChangeDesc.bUntrackedState)
786   Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, InstanceDataProxy, InstanceDataBufferHeader, [ChangeSet = MoveTemp(ChangeSet), InstanceDataProxy = InstanceDataProxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances] () mutable { InstanceDataProxy->Update(MoveTemp(ChangeSet)); check(NumHeaderInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances()); })
794 Записывает в TrackingState значение SuccessorTrackingState
795 Возвращает true
```

<a id="sym-1329316"></a>

## FInstanceDataManager::FlushChanges::__anon866d1b200402

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 750 · function

```
FInstanceDataManager::FlushChanges::__anon866d1b200402()
```

Лямбда AST · строки 750–755

```
749 Захват лямбды — [ChangeSet = MoveTemp(ChangeSet), InstanceDataProxy = InstanceDataProxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances]
752 Записывает в ChangeSet.PrecomputedOptimizationData значение MakeShared<FPrecomputedInstanceSpatialHashData>(PrecomputeOptimizationData(ChangeSet))
753 Вызывает InstanceDataProxy->Build(MoveTemp(ChangeSet))
754 Вызывает check(NumHeaderInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances())
```

<a id="sym-1329317"></a>

## FInstanceDataManager::FlushChanges::__anon866d1b200502

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 777 · function

```
FInstanceDataManager::FlushChanges::__anon866d1b200502()
```

Лямбда AST · строки 777–780

```
776 Захват лямбды — [ChangeSet = MoveTemp(ChangeSet), InstanceDataProxy = InstanceDataProxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances]
778 Вызывает InstanceDataProxy->Build(MoveTemp(ChangeSet))
779 Вызывает check(NumHeaderInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances())
```

<a id="sym-1329318"></a>

## FInstanceDataManager::FlushChanges::__anon866d1b200602

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 787 · function

```
FInstanceDataManager::FlushChanges::__anon866d1b200602()
```

Лямбда AST · строки 787–790

```
786 Захват лямбды — [ChangeSet = MoveTemp(ChangeSet), InstanceDataProxy = InstanceDataProxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances]
788 Вызывает InstanceDataProxy->Update(MoveTemp(ChangeSet))
789 Вызывает check(NumHeaderInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances())
```

<a id="sym-1329319"></a>

## FInstanceDataManager::ClearChangeTracking

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 798 · function

```
void FInstanceDataManager::ClearChangeTracking()
```

AST · строки 798–814

```
800 Если (GetState() == ETrackingState::Disabled)
802   Завершает вызов без значения
806 Записывает в TrackingState значение ETrackingState::Initial
808 Вызывает InstanceUpdateTracker.Reset()
809 Записывает в bNumCustomDataChanged значение false
810 Записывает в AllChangedFlags.Packed значение 0u
811 Записывает в bTransformChangedAllInstances значение false
812 Записывает в bPrimitiveTransformChanged значение false
813 Записывает в bAnyInstanceChange значение false
```

<a id="sym-1329320"></a>

## FInstanceDataManager::GetMaxAllocatedInstanceId

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 816 · function

```
int32 FInstanceDataManager::GetMaxAllocatedInstanceId() const
```

AST · строки 816–819

```
818 Возвращает HasIdentityMapping() ? NumInstances : ValidInstanceIdMask.Num()
```

<a id="sym-1329321"></a>

## FInstanceDataManager::CreateExplicitIdentityMapping

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 821 · function

```
void FInstanceDataManager::CreateExplicitIdentityMapping()
```

AST · строки 821–834

```
823 Вызывает check(HasIdentityMapping())
824 Вызывает IndexToIdMap.SetNumUninitialized(NumInstances)
825 Вызывает IdToIndexMap.SetNumUninitialized(NumInstances)
826 Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
828   Записывает в IndexToIdMap[Index] значение FPrimitiveInstanceId{Index}
829   Записывает в IdToIndexMap[Index] значение Index
831 Вызывает ValidInstanceIdMask.Reset()
832 Вызывает ValidInstanceIdMask.SetNum(NumInstances, true)
833 Записывает в IdSearchStartIndex значение NumInstances
```

<a id="sym-1329322"></a>

## FInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 837 · function

```
void FInstanceDataManager::MarkChangeHelper(int32 InstanceIndex)
```

AST · строки 837–852

```
839 Если (GetState() == ETrackingState::Disabled)
841   Завершает вызов без значения
844 Если (GetState() != ETrackingState::Tracked)
846   Записывает в bAnyInstanceChange значение true
847   Вызывает MarkComponentRenderInstancesDirty()
848   Завершает вызов без значения
850 Вызывает InstanceUpdateTracker.MarkIndex<Flag>(InstanceIndex, GetMaxInstanceIndex())
851 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329323"></a>

## FInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 855 · function

```
void FInstanceDataManager::MarkChangeHelper(FPrimitiveInstanceId InstanceId)
```

AST · строки 855–864

```
857 Если (GetState() != ETrackingState::Tracked)
859   Записывает в bAnyInstanceChange значение true
860   Вызывает MarkComponentRenderInstancesDirty()
861   Завершает вызов без значения
863 Вызывает MarkChangeHelper<Flag>(IdToIndex(InstanceId))
```

<a id="sym-1329324"></a>

## FInstanceDataManager::MarkComponentRenderInstancesDirty

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 866 · function

```
void FInstanceDataManager::MarkComponentRenderInstancesDirty()
```

AST · строки 866–872

```
868 Если (UPrimitiveComponent *PrimitiveComponentPtr = PrimitiveComponent.Get())
870   Вызывает PrimitiveComponentPtr->MarkRenderInstancesDirty()
```

<a id="sym-1329325"></a>

## FInstanceDataManager::HasIdentityMapping

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 874 · function

```
bool FInstanceDataManager::HasIdentityMapping() const
```

Возвращает результат IndexToIdMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает IndexToIdMap.IsEmpty()
```

<a id="sym-1329326"></a>

## FInstanceDataManager::FreeInstanceId

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 879 · function

```
void FInstanceDataManager::FreeInstanceId(FPrimitiveInstanceId InstanceId)
```

AST · строки 879–892

```
881 Вызывает LOG_INST_DATA(TEXT("FreeInstanceId(Id: %d)"), InstanceId.Id)
883 Если (!HasIdentityMapping())
885   Записывает в IdToIndexMap[InstanceId.Id] значение INDEX_NONE
886   Записывает в ValidInstanceIdMask[InstanceId.Id] значение false
888   Записывает в IdSearchStartIndex значение FMath::Min(IdSearchStartIndex, InstanceId.Id)
891 Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), InstanceId.Id, INDEX_NONE)
```

<a id="sym-1329327"></a>

## FInstanceDataManager::GetOrCreateProxyInternal

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 894 · function

```
TSharedPtr<FUpdatableInstanceDataSceneProxy,ESPMode::ThreadSafe> FInstanceDataManager::GetOrCreateProxyInternal()
```

AST · строки 894–903

```
896 Вызывает LOG_INST_DATA(TEXT("GetOrCreateProxy"))
897 Если (!InstanceDataProxy)
899   Записывает в InstanceDataProxy значение MakeShared<FUpdatableInstanceDataSceneProxy>()
902 Возвращает InstanceDataProxy
```

<a id="sym-1329328"></a>

## FInstanceDataManager::GetOrCreateProxy

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 905 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> FInstanceDataManager::GetOrCreateProxy()
```

Возвращает результат GetOrCreateProxyInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–908

```
907 Возвращает GetOrCreateProxyInternal()
```

<a id="sym-1329329"></a>

## FInstanceDataManager::GetProxy

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 910 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> FInstanceDataManager::GetProxy()
```

AST · строки 910–913

```
912 Возвращает InstanceDataProxy
```

<a id="sym-1329330"></a>

## FInstanceDataManager::ValidateMapping

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 916 · function

```
void FInstanceDataManager::ValidateMapping() const
```

AST · строки 916–940

```
918 Вызывает check(HasIdentityMapping() || IndexToIdMap.Num() == NumInstances)
919 Цикл — for (int32 Index = 0; Index < IndexToIdMap.Num(); ++Index)
921   Объявляет — FPrimitiveInstanceId Id = IndexToIdMap[Index];
922   Вызывает check(ValidInstanceIdMask[Id.GetAsIndex()])
923   Вызывает check(Index == IdToIndexMap[Id.GetAsIndex()])
925 Цикл — for (int32 Id = 0; Id < IdToIndexMap.Num(); ++Id)
927   Объявляет — int32 Index = IdToIndexMap[Id];
928   Если (Index != INDEX_NONE)
930     Вызывает check(ValidInstanceIdMask[Id])
931     Вызывает check(IndexToIdMap[Index].GetAsIndex() == Id)
933   Иначе
935     Вызывает check(!ValidInstanceIdMask[Id])
938 Объявляет — int32 FirstFalse = ValidInstanceIdMask.Find(false);
939 Вызывает check(FirstFalse < 0 || FirstFalse >= IdSearchStartIndex)
```

<a id="sym-1329331"></a>

## FInstanceDataManager::GetAllocatedSize

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 943 · function

```
SIZE_T FInstanceDataManager::GetAllocatedSize() const
```

AST · строки 943–947

```
945 Возвращает ValidInstanceIdMask.GetAllocatedSize() + InstanceUpdateTracker.GetAllocatedSize()
```

<a id="sym-1329332"></a>

## FInstanceDataManager::ShouldUsePrecomputed

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 949 · function

```
bool FInstanceDataManager::ShouldUsePrecomputed()
```

AST · строки 949–954

```
951 Объявляет — static const auto CVarPrecomputed = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SceneCulling.Precomputed"));
953 Возвращает CVarPrecomputed && CVarPrecomputed->GetValueOnAnyThread() != 0
```

<a id="sym-1329333"></a>

## FInstanceDataManager::ShouldWriteCookedData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 959 · function

```
bool FInstanceDataManager::ShouldWriteCookedData(const ITargetPlatform * TargetPlatform,int32 NumInstancesToBuildFor)
```

AST · строки 959–975

```
961 Объявляет — EComponentMobility::Type Mobility = PrimitiveComponent.IsValid() ? PrimitiveComponent->Mobility.GetValue() : EComponentMobility::Type::Movable;
964 Объявляет — bool bValidTypeAndMobility = true;
966 Объявляет — static const auto MinInstanceCountToOptimizeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.InstanceData.MinInstanceCountToOptimize"));
968 Объявляет — const int32 MinInstanceCountToOptimizeFor = MinInstanceCountToOptimizeCVar != nullptr ? MinInstanceCountToOptimizeCVar->GetInt() : 2;
970 Возвращает bValidTypeAndMobility && NumInstancesToBuildFor >= MinInstanceCountToOptimizeFor && ShouldUsePrecomputed() && DoesTargetPlatformSupportNanite(TargetPlatform)
```

<a id="sym-1329334"></a>

## FInstanceDataManager::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 977 · function

```
void FInstanceDataManager::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform,FInstanceDataManagerSourceDataDesc && ComponentData)
```

AST · строки 977–996

```
980 Если (PrecomputedOptimizationData.IsValid())
982   Завершает вызов без значения
985 Объявляет — bool bShouldBuild = ShouldWriteCookedData(TargetPlatform, ComponentData.NumInstances);
988 Если (bShouldBuild && ComponentData.BuildChangeSet)
990   Объявляет — uint32 StartTime = FPlatformTime::Cycles();
991   Записывает в PrecomputedOptimizationData значение MakeShared<FPrecomputedInstanceSpatialHashData>(PrecomputeOptimizationData(MoveTemp(ComponentData)))
992   Объявляет — uint32 EndtTime = FPlatformTime::Cycles();
994   Вызывает UE_LOGF(LogTemp, Log, "Build Instance Spatial Hashes (%.2fms), Instances: %d, Hashes: %d, Remap Size: %d", FPlatformTime::ToMilliseconds( EndtTime - StartTime ), ComponentData.NumInstances, PrecomputedOptimizationData->Hashes.Num(), PrecomputedOptimizationData->ProxyIndexToComponentIndexRemap.Num())
```

<a id="sym-1329335"></a>

## FInstanceDataManager::PrecomputeOptimizationData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 998 · function

```
FPrecomputedInstanceSpatialHashData FInstanceDataManager::PrecomputeOptimizationData(FInstanceDataManagerSourceDataDesc && ComponentData)
```

AST · строки 998–1011

```
1000 Объявляет — FInstanceDataFlags RequestedFlags;
1002 Записывает в RequestedFlags.bHasPerInstanceLocalBounds значение ComponentData.Flags.bHasPerInstanceLocalBounds
1003 Объявляет — FInstanceUpdateChangeSet ChangeSet(ComponentData.NumInstances, RequestedFlags);
1004 Вызывает InitChangeSet(ComponentData, ChangeSet)
1008 Вызывает ComponentData.BuildChangeSet(ChangeSet)
1010 Возвращает PrecomputeOptimizationData(ChangeSet)
```

<a id="sym-1329336"></a>

## FInstanceDataManager::PrecomputeOptimizationData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 1013 · function

```
FPrecomputedInstanceSpatialHashData FInstanceDataManager::PrecomputeOptimizationData(FInstanceUpdateChangeSet & ChangeSet)
```

AST · строки 1013–1033

```
1015 Объявляет — FInstanceDataHelpers::FSpatialHashResult SpatialHashResult = FInstanceDataHelpers::BuildSpatialHashData(ChangeSet.NumSourceInstances, [&](int32 InstanceIndex) -> FSphere { int32 BoundsIndex = FMath::Min(ChangeSet.InstanceLocalBounds.Num() - 1, InstanceIndex); // this can totally be optimized FSphere3f LocalInstanceSphere = FSphere3f(ChangeSet.InstanceLocalBounds[BoundsIndex].GetCenter(), ChangeSet.InstanceLocalBounds[BoundsIndex].GetExtent().Size()); FRenderTransform InstanceLocalToWorld = ChangeSet.Transforms[InstanceIndex] * ChangeSet.PrimitiveToRelativeWorld; FSphere Result = FSphere(LocalInstanceSphere.TransformBy(InstanceLocalToWorld.ToMatrix44f())); Result.Center += ChangeSet.PrimitiveWorldSpaceOffset; return Result; } );
1028 Объявляет — FPrecomputedInstanceSpatialHashData Result;
1029 Записывает в Result.Hashes значение MoveTemp(SpatialHashResult.SpatialHashes)
1030 Записывает в Result.ProxyIndexToComponentIndexRemap значение MoveTemp(SpatialHashResult.ReorderTable)
1031 Записывает в Result.PrimitiveLocalToWorldHash значение FInstanceDataHelpers::HashPrimitiveLocalToWorld(ChangeSet.PrimitiveToRelativeWorld, ChangeSet.PrimitiveWorldSpaceOffset)
1032 Возвращает Result
```

<a id="sym-1329337"></a>

## FInstanceDataManager::PrecomputeOptimizationData::__anon866d1b200702

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 1017 · function

```
FSphere FInstanceDataManager::PrecomputeOptimizationData::__anon866d1b200702(int32 InstanceIndex)
```

Лямбда AST · строки 1017–1025

```
1016 Захват лямбды — [&]
1018 Объявляет — int32 BoundsIndex = FMath::Min(ChangeSet.InstanceLocalBounds.Num() - 1, InstanceIndex);
1020 Объявляет — FSphere3f LocalInstanceSphere = FSphere3f(ChangeSet.InstanceLocalBounds[BoundsIndex].GetCenter(), ChangeSet.InstanceLocalBounds[BoundsIndex].GetExtent().Size());
1021 Объявляет — FRenderTransform InstanceLocalToWorld = ChangeSet.Transforms[InstanceIndex] * ChangeSet.PrimitiveToRelativeWorld;
1022 Объявляет — FSphere Result = FSphere(LocalInstanceSphere.TransformBy(InstanceLocalToWorld.ToMatrix44f()));
1023 Обновляет Result.Center операцией += с ChangeSet.PrimitiveWorldSpaceOffset
1024 Возвращает Result
```

<a id="sym-1329338"></a>

## FInstanceDataManager::WriteCookedRenderData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 1035 · function

```
void FInstanceDataManager::WriteCookedRenderData(FArchive & Ar,FInstanceDataManagerSourceDataDesc && ComponentData)
```

AST · строки 1035–1071

```
1037 Объявляет — bool bHasCookedData = false;
1039 Объявляет — bool bShouldBuild = ShouldWriteCookedData(Ar.CookingTarget(), ComponentData.NumInstances);
1041 Если (bShouldBuild)
1043   Если (!PrecomputedOptimizationData.IsValid())
1045     Если (ComponentData.BuildChangeSet)
1047       Записывает в PrecomputedOptimizationData значение MakeShared<const FPrecomputedInstanceSpatialHashData>(PrecomputeOptimizationData(MoveTemp(ComponentData)))
1051   Если (PrecomputedOptimizationData.IsValid())
1054     Объявляет — FPrecomputedInstanceSpatialHashData OptData = *PrecomputedOptimizationData;
1057     Записывает в bHasCookedData значение true
1058     Операция — Ar << bHasCookedData
1059     Операция — Ar << OptData.PrimitiveLocalToWorldHash
1061     Вызывает OptData.Hashes.BulkSerialize(Ar)
1062     Вызывает OptData.ProxyIndexToComponentIndexRemap.BulkSerialize(Ar)
1066 Если (!bHasCookedData)
1069   Операция — Ar << bHasCookedData
```

<a id="sym-1329339"></a>

## FInstanceDataManager::ReadCookedRenderData

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 1074 · function

```
void FInstanceDataManager::ReadCookedRenderData(FArchive & Ar)
```

AST · строки 1074–1099

```
1076 Объявляет — bool bHasCookedData = false;
1077 Операция — Ar << bHasCookedData
1079 Если (bHasCookedData)
1081   Объявляет — FPrecomputedInstanceSpatialHashData Tmp;
1082   Операция — Ar << Tmp.PrimitiveLocalToWorldHash
1085   Вызывает Tmp.Hashes.BulkSerialize(Ar)
1087   Вызывает Tmp.ProxyIndexToComponentIndexRemap.BulkSerialize(Ar)
1090   Если (ShouldUsePrecomputed())
1092     Записывает в PrecomputedOptimizationData значение MakeShared<const FPrecomputedInstanceSpatialHashData>(Tmp)
1094   Иначе
1096     Вызывает PrecomputedOptimizationData.Reset()
```

<a id="sym-1329340"></a>

## FInstanceDataManager::Serialize

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 1101 · function

```
void FInstanceDataManager::Serialize(FArchive & Ar,bool bCookedOrCooking)
```

AST · строки 1101–1123

```
1103 Вызывает FInstanceIdIndexMap::Serialize(Ar)
1106 Если (Ar.IsLoading())
1108   Вызывает ValidInstanceIdMask.Empty(IdToIndexMap.Num())
1109   Если (!IdToIndexMap.IsEmpty())
1111     Вызывает ValidInstanceIdMask.SetNum(IdToIndexMap.Num(), false)
1113     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < IndexToIdMap.Num(); ++InstanceIndex)
1115       Объявляет — FPrimitiveInstanceId Id = IndexToIdMap[InstanceIndex];
1116       Записывает в ValidInstanceIdMask[Id.GetAsIndex()] значение true
1120   Записывает в IdSearchStartIndex значение 0
1121   Вызывает ClearChangeTracking()
```

<a id="sym-1329341"></a>

## FInstanceDataManager::Optimize

Source/Runtime/Engine/Private/InstanceData/InstanceDataManager.cpp, строка 1125 · function

```
TArray<int32> FInstanceDataManager::Optimize(FInstanceDataManagerSourceDataDesc && ComponentData,bool bShouldRetainIdMap)
```

AST · строки 1125–1163

```
1127 Ветка препроцессора — #if WITH_EDITOR
1128   Объявляет — FPrecomputedInstanceSpatialHashData OptData = PrecomputeOptimizationData(MoveTemp(ComponentData));
1134   Если (bShouldRetainIdMap)
1136     Если (!OptData.ProxyIndexToComponentIndexRemap.IsEmpty())
1138       Если (HasIdentityMapping())
1140         Вызывает CreateExplicitIdentityMapping()
1143       Объявляет — TArray<FPrimitiveInstanceId> OldIndexToIdMap = MoveTemp(IndexToIdMap);
1144       Вызывает IndexToIdMap.SetNumUninitialized(OldIndexToIdMap.Num())
1146       Цикл — for (int32 NewIndex = 0; NewIndex < OptData.ProxyIndexToComponentIndexRemap.Num(); ++NewIndex)
1148         Объявляет — int32 OldIndex = OptData.ProxyIndexToComponentIndexRemap[NewIndex];
1149         Объявляет — FPrimitiveInstanceId InstanceId = OldIndexToIdMap[OldIndex];
1150         Вызывает Update(InstanceId, NewIndex)
1154   Иначе
1157     Вызывает Reset(GetMaxInstanceIndex())
1159   Возвращает OptData.ProxyIndexToComponentIndexRemap
1160   Ветка препроцессора — #else
1161     Возвращает TArray<int32>()
```

<a id="sym-1329342"></a>

## Scatter

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 23 · function

```
void Scatter(const DeltaType & Delta,TArray<ValueType> & OutDest,int32 DestNumElements,TArray<ValueType> && InSource,const IndexRemapType & IndexRemap,int32 ElementStride=1)
```

AST · строки 23–45

```
25 Вызывает check(InSource.Num() == Delta.GetNumItems() * ElementStride)
26 Если (Delta.IsDelta() || !IndexRemap.IsIdentity())
28   Вызывает OutDest.SetNumUninitialized(DestNumElements * ElementStride)
29   Цикл — for (auto It = Delta.GetIterator(); It; ++It)
31     Объявляет — int32 SrcIndex = It.GetItemIndex();
32     Объявляет — int32 DestIndex = It.GetIndex();
34     Если (IndexRemap.Remap(SrcIndex, DestIndex))
36       Вызывает FMemory::Memcpy(&OutDest[DestIndex * ElementStride], &InSource[SrcIndex * ElementStride], ElementStride * sizeof(ValueType))
40 Иначе
42   Вызывает check(InSource.Num() == DestNumElements * ElementStride)
43   Записывает в OutDest значение MoveTemp(InSource)
```

<a id="sym-1329343"></a>

## Scatter

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 51 · function

```
void Scatter(bool bHasData,const DeltaType & Delta,TArray<ValueType> & DestData,int32 NumOutElements,TArray<ValueType> && InData,const IndexRemapType & IndexRemap,int32 ElementStride=1)
```

AST · строки 51–61

```
53 Если (bHasData)
55   Вызывает ::Scatter(Delta, DestData, NumOutElements, MoveTemp(InData), IndexRemap, ElementStride)
57 Иначе
59   Вызывает DestData.Reset()
```

<a id="sym-1329344"></a>

## Gather

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 68 · function

```
void Gather(const DeltaType & Delta,TArray<ValueType> & OutDest,const InValueArrayType & InSource,int32 ElementStride=1)
```

AST · строки 68–88

```
71 Если (InSource.Num() == Delta.GetNumItems() * ElementStride)
73   Записывает в OutDest значение InSource
75 Иначе
75   Если (Delta.IsEmpty())
77     Вызывает OutDest.Reset()
79   Иначе
79     Если (Delta.IsDelta() || ElementStride != 1)
81       Вызывает OutDest.Reset(Delta.GetNumItems() * ElementStride)
82       Цикл — for (auto It = Delta.GetIterator(); It; ++It)
84         Вызывает check(OutDest.Num() < Delta.GetNumItems() * ElementStride)
85         Вызывает OutDest.Append(&InSource[It.GetIndex() * ElementStride], ElementStride)
```

<a id="sym-1329345"></a>

## FIdentityIndexRemap::IsIdentity

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 94 · function

```
bool FIdentityIndexRemap::IsIdentity() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1329346"></a>

## FIdentityIndexRemap::operator []

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 95 · function

```
int32 FIdentityIndexRemap::operator [](int32 InIndex) const
```

AST · строки 95–95

```
95 Возвращает InIndex
```

<a id="sym-1329347"></a>

## FIdentityIndexRemap::RemapDestIndex

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 96 · function

```
bool FIdentityIndexRemap::RemapDestIndex(int32 Index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-1329348"></a>

## FIdentityIndexRemap::Remap

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 97 · function

```
bool FIdentityIndexRemap::Remap(int32 & SrcIndex,int32 & DstIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-1329349"></a>

## FSrcIndexRemap::IsIdentity

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 105 · function

```
bool FSrcIndexRemap::IsIdentity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1329350"></a>

## FSrcIndexRemap::FSrcIndexRemap

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 106 · function

```
FSrcIndexRemap::FSrcIndexRemap(const TArray<int32> & InIndexRemap)
```

Границы Ctags · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1329351"></a>

## FSrcIndexRemap::RemapDestIndex

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 107 · function

```
bool FSrcIndexRemap::RemapDestIndex(int32 & Index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-1329352"></a>

## FSrcIndexRemap::Remap

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 108 · function

```
bool FSrcIndexRemap::Remap(int32 & SrcIndex,int32 & DstIndex) const
```

AST · строки 108–112

```
110 Записывает в SrcIndex значение IndexRemap[SrcIndex]
111 Возвращает true
```

<a id="sym-1329353"></a>

## CondMove

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 120 · function

```
void CondMove(bool bCondition,TArray<ValueType> & Data,int32 FromIndex,int32 ToIndex,int32 NumElements=1)
```

AST · строки 120–126

```
122 Если (bCondition)
124   Вызывает FMemory::Memcpy(&Data[ToIndex * NumElements], &Data[FromIndex * NumElements], NumElements * sizeof(ValueType))
```

<a id="sym-1329354"></a>

## FRenderTransformVectorRegister::FRenderTransformVectorRegister

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 138 · function

```
FRenderTransformVectorRegister::FRenderTransformVectorRegister(const FRenderTransform & RenderTransform)
```

AST · строки 138–146

```
141 Записывает в R0 значение VectorLoad(&RenderTransform.TransformRows[0].X)
142 Записывает в R1 значение VectorLoad(&RenderTransform.TransformRows[1].X)
143 Записывает в R2 значение VectorLoad(&RenderTransform.TransformRows[2].X)
145 Записывает в Origin значение VectorLoadFloat3(&RenderTransform.Origin)
```

<a id="sym-1329355"></a>

## VectorMatrixMultiply

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 149 · function

```
FRenderTransform VectorMatrixMultiply(const FRenderTransform & LocalToPrimitive,const FRenderTransformVectorRegister & PrimitiveToWorld)
```

AST · строки 149–205

```
151 Объявляет — FRenderTransform Result;
156 Объявляет — const VectorRegister4Float ARow = VectorLoad(&LocalToPrimitive.TransformRows[0].X);
157 Объявляет — VectorRegister4Float R0 = VectorMultiply(VectorReplicate(ARow, 0), PrimitiveToWorld.R0);
158 Записывает в R0 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), PrimitiveToWorld.R1, R0)
159 Записывает в R0 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), PrimitiveToWorld.R2, R0)
163 Вызывает VectorStore(R0, &Result.TransformRows[0].X)
169 Объявляет — const VectorRegister4Float ARow = VectorLoad(&LocalToPrimitive.TransformRows[1].X);
170 Объявляет — VectorRegister4Float R1 = VectorMultiply(VectorReplicate(ARow, 0), PrimitiveToWorld.R0);
171 Записывает в R1 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), PrimitiveToWorld.R1, R1)
172 Записывает в R1 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), PrimitiveToWorld.R2, R1)
176 Вызывает VectorStore(R1, &Result.TransformRows[1].X)
182 Объявляет — const VectorRegister4Float ARow = VectorLoad(&LocalToPrimitive.TransformRows[2].X);
183 Объявляет — VectorRegister4Float R2 = VectorMultiply(VectorReplicate(ARow, 0), PrimitiveToWorld.R0);
184 Записывает в R2 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), PrimitiveToWorld.R1, R2)
185 Записывает в R2 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), PrimitiveToWorld.R2, R2)
189 Вызывает VectorStore(R2, &Result.TransformRows[2].X)
195 Объявляет — const VectorRegister4Float ARow = VectorLoadFloat3(&LocalToPrimitive.Origin);
198 Объявляет — VectorRegister4Float R3 = VectorMultiplyAdd(VectorReplicate(ARow, 0), PrimitiveToWorld.R0, PrimitiveToWorld.Origin);
199 Записывает в R3 значение VectorMultiplyAdd(VectorReplicate(ARow, 1), PrimitiveToWorld.R1, R3)
200 Записывает в R3 значение VectorMultiplyAdd(VectorReplicate(ARow, 2), PrimitiveToWorld.R2, R3)
202 Вызывает VectorStoreFloat3(R3, &Result.Origin)
204 Возвращает Result
```

<a id="sym-1329356"></a>

## ApplyTransformUpdates

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 213 · function

```
void ApplyTransformUpdates(const DeltaType & DeltaRange,const IndexRemapType & IndexRemap,const FRenderTransform & PrimitiveToRelativeWorld,const TArray<FRenderTransform> & InstanceTransforms,int32 PostUpdateNumTransforms,TArray<FRenderTransform> & OutInstanceToPrimitiveRelative)
```

AST · строки 213–254

```
215 Вызывает OutInstanceToPrimitiveRelative.SetNumUninitialized(PostUpdateNumTransforms)
217 Если (DeltaRange.IsEmpty())
219   Завершает вызов без значения
222 Если (PrimitiveToRelativeWorld.IsScaleNonUniform())
224   Объявляет — FRenderTransformVectorRegister PrimitiveToRelativeWorldVR(PrimitiveToRelativeWorld);
225   Цикл — for (auto It = DeltaRange.GetIterator(); It; ++It)
227     Объявляет — int32 ItemIndex = It.GetItemIndex();
228     Объявляет — int32 InstanceIndex = It.GetIndex();
230     Если (IndexRemap.Remap(ItemIndex, InstanceIndex))
232       Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = VectorMatrixMultiply(InstanceTransforms[ItemIndex], PrimitiveToRelativeWorldVR);
234       Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
235       Записывает в OutInstanceToPrimitiveRelative[InstanceIndex] значение LocalToPrimitiveRelativeWorld
239 Иначе
241   Объявляет — FRenderTransformVectorRegister PrimitiveToRelativeWorldVR(PrimitiveToRelativeWorld);
242   Цикл — for (auto It = DeltaRange.GetIterator(); It; ++It)
244     Объявляет — int32 ItemIndex = It.GetItemIndex();
245     Объявляет — int32 InstanceIndex = It.GetIndex();
247     Если (IndexRemap.Remap(ItemIndex, InstanceIndex))
249       Записывает в OutInstanceToPrimitiveRelative[InstanceIndex] значение VectorMatrixMultiply(InstanceTransforms[ItemIndex], PrimitiveToRelativeWorldVR)
```

<a id="sym-1329357"></a>

## GetLocalBoundsPadExtent

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 256 · function

```
FVector3f GetLocalBoundsPadExtent(const FRenderTransform & LocalToWorld,float PadAmount)
```

AST · строки 256–268

```
258 Если (FMath::Abs(PadAmount) < UE_SMALL_NUMBER)
260   Возвращает FVector3f::ZeroVector
263 Объявляет — FVector3f Scale = LocalToWorld.GetScale();
264 Возвращает FVector3f( Scale.X > 0.0f ? PadAmount / Scale.X : 0.0f, Scale.Y > 0.0f ? PadAmount / Scale.Y : 0.0f, Scale.Z > 0.0f ? PadAmount / Scale.Z : 0.0f)
```

<a id="sym-1329358"></a>

## UpdateIdMapping

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 272 · function

```
void UpdateIdMapping(FInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,FInstanceIdIndexMap & OutInstanceIdIndexMap)
```

AST · строки 272–319

```
275 Если (ChangeSet.bIdentityIdMap && IndexRemap.IsIdentity())
278   Вызывает OutInstanceIdIndexMap.Reset(ChangeSet.NumSourceInstances)
280 Иначе
282   Объявляет — auto IndexDelta = ChangeSet.GetIndexChangedDelta();
283   Объявляет — bool bIsFull = !IndexDelta.IsDelta() || ChangeSet.NumSourceInstances == ChangeSet.IndexToIdMapDeltaData.Num();
286   Если (bIsFull && IndexRemap.IsIdentity())
288     Вызывает OutInstanceIdIndexMap.RebuildFromIndexToIdMap(MoveTemp(ChangeSet.IndexToIdMapDeltaData), ChangeSet.MaxInstanceId)
290   Иначе
293     Вызывает OutInstanceIdIndexMap.ResizeExplicit(ChangeSet.NumSourceInstances, ChangeSet.MaxInstanceId)
296     Цикл — for (TConstSetBitIterator<> It(ChangeSet.InstanceAttributeTracker.GetRemovedIterator()); It; ++It)
299       Если (It.GetIndex() >= OutInstanceIdIndexMap.GetMaxInstanceId())
301         Выходит из ближайшего цикла или switch — break;
303       Вызывает OutInstanceIdIndexMap.SetInvalid(FPrimitiveInstanceId{It.GetIndex()})
307     Цикл — for (auto It = IndexDelta.GetIterator(); It; ++It)
309       Объявляет — int32 NewInstanceIndex = It.GetIndex();
310       Объявляет — int32 ItemIndex = It.GetItemIndex();
312       Вызывает IndexRemap.Remap(ItemIndex, NewInstanceIndex)
314       Объявляет — FPrimitiveInstanceId InstanceId = ChangeSet.bIdentityIdMap ? FPrimitiveInstanceId{ItemIndex} : ChangeSet.IndexToIdMapDeltaData[ItemIndex];
315       Вызывает OutInstanceIdIndexMap.Update(InstanceId, NewInstanceIndex)
```

<a id="sym-1329359"></a>

## ApplyAttributeChanges

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 322 · function

```
void ApplyAttributeChanges(FInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

AST · строки 322–360

```
324 Вызывает ChangeSet.GetCustomDataReader().Scatter(ProxyData.InstanceCustomData, IndexRemap)
325 Записывает в ProxyData.NumCustomDataFloats значение ChangeSet.NumCustomDataFloats
326 Вызывает check(ProxyData.Flags.bHasPerInstanceCustomData || ProxyData.NumCustomDataFloats == 0)
327 Вызывает ChangeSet.GetSkinningDataReader().Scatter(ProxyData.InstanceSkinningData, IndexRemap)
328 Вызывает ChangeSet.GetLightShadowUVBiasReader().Scatter(ProxyData.InstanceLightShadowUVBias, IndexRemap)
330 Ветка препроцессора — #if WITH_EDITOR
331   Вызывает ChangeSet.GetEditorDataReader().Scatter(ProxyData.InstanceEditorData, IndexRemap)
335 Если (ChangeSet.Flags.bHasPerInstanceRandom)
341   Вызывает ProxyData.InstanceRandomIDs.SetNumZeroed(ChangeSet.NumSourceInstances)
342   Если (ChangeSet.GeneratePerInstanceRandomIds)
345     Объявляет — TArray<float> TmpInstanceRandomIDs;
346     Вызывает TmpInstanceRandomIDs.SetNumZeroed(ChangeSet.NumSourceInstances)
347     Вызывает ChangeSet.GeneratePerInstanceRandomIds(TmpInstanceRandomIDs)
348     Объявляет — FIdentityDeltaRange PerInstanceRandomDelta(TmpInstanceRandomIDs.Num());
349     Вызывает Scatter(PerInstanceRandomDelta, ProxyData.InstanceRandomIDs, ChangeSet.NumSourceInstances, MoveTemp(TmpInstanceRandomIDs), IndexRemap)
356 Иначе
358   Вызывает ProxyData.InstanceRandomIDs.Reset()
```

<a id="sym-1329360"></a>

## BeginInstanceDataUpdateTask

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 363 · function

```
void BeginInstanceDataUpdateTask(FInstanceDataUpdateTaskInfo & InstanceDataUpdateTaskInfo,TaskLambdaType && TaskLambda,const FInstanceDataBufferHeader & InInstanceDataBufferHeader)
```

AST · строки 363–375

```
366 Вызывает InstanceDataUpdateTaskInfo.WaitForUpdateCompletion()
367 Записывает в InstanceDataUpdateTaskInfo.InstanceDataBufferHeader значение InInstanceDataBufferHeader
369 Ветка препроцессора — #if INSTANCE_DATA_UPDATE_ENABLE_ASYNC_TASK
370   Записывает в InstanceDataUpdateTaskInfo.UpdateTaskHandle значение UE::Tasks::Launch(TEXT("FInstanceDataUpdateTaskInfo::BeginUpdateTask"), MoveTemp(TaskLambda))
371   Ветка препроцессора — #else
372     Записывает в InstanceDataUpdateTaskInfo.UpdateTaskHandle значение UE::Tasks::FTask()
373     Вызывает TaskLambda()
```

<a id="sym-1329361"></a>

## DispatchInstanceDataUpdateTask

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 378 · function

```
void DispatchInstanceDataUpdateTask(bool bIsUnattached,const TSharedPtr<ProxyType,ESPMode::ThreadSafe> & InstanceDataProxy,const FInstanceDataBufferHeader & InstanceDataBufferHeader,TaskLambdaType && TaskLambda)
```

AST · строки 378–436

```
380 Объявляет — FInstanceDataUpdateTaskInfo *InstanceDataUpdateTaskInfo = InstanceDataProxy->GetUpdateTaskInfo();
381 Ветка препроцессора — #if DO_CHECK
382   Объявляет — auto OuterTaskLambda = [InnerTaskLambda = MoveTemp(TaskLambda), InstanceDataBufferHeader, InstanceDataProxy = InstanceDataProxy]() mutable { FInstanceDataUpdateTaskInfo *InstanceDataUpdateTaskInfo = InstanceDataProxy->GetUpdateTaskInfo(); check(!InstanceDataUpdateTaskInfo || InstanceDataUpdateTaskInfo->GetHeader() == InstanceDataBufferHeader); InnerTaskLambda(); check(!InstanceDataUpdateTaskInfo || InstanceDataUpdateTaskInfo->GetHeader() == InstanceDataBufferHeader); check(!InstanceDataUpdateTaskInfo || InstanceDataBufferHeader.NumInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances()); // check(InstanceDataBufferHeader.Flags == InstanceDataProxy->GetData().GetFlags()); const FInstanceDataFlags HeaderFlags = InstanceDataBufferHeader.Flags; const bool bHasAnyPayloadData = HeaderFlags.bHasPerInstanceHierarchyOffset || HeaderFlags.bHasPerInstanceLocalBounds || HeaderFlags.bHasPerInstanceDynamicData || HeaderFlags.bHasPerInstanceLMSMUVBias || HeaderFlags.bHasPerInstanceCustomData || HeaderFlags.bHasPerInstancePayloadExtension || HeaderFlags.bHasPerInstanceSkinningData || HeaderFlags.bHasPerInstanceEditorData; check(bHasAnyPayloadData || InstanceDataBufferHeader.PayloadDataStride == 0); check(!bHasAnyPayloadData || InstanceDataBufferHeader.PayloadDataStride != 0); };
402   Ветка препроцессора — #else
403     Объявляет — TaskLambdaType OuterTaskLambda = MoveTemp(TaskLambda);
406 Если (bIsUnattached)
408   Если (InstanceDataUpdateTaskInfo)
410     Вызывает BeginInstanceDataUpdateTask(*InstanceDataUpdateTaskInfo, MoveTemp(OuterTaskLambda), InstanceDataBufferHeader)
412   Иначе
414     Вызывает OuterTaskLambda()
417 Иначе
421   Вызывает ENQUEUE_RENDER_COMMAND(UpdateInstanceProxyData)( [InstanceDataUpdateTaskInfo, InstanceDataBufferHeader, OuterTaskLambda = MoveTemp(OuterTaskLambda)](FRHICommandList& RHICmdList) mutable { if (InstanceDataUpdateTaskInfo) { BeginInstanceDataUpdateTask(*InstanceDataUpdateTaskInfo, MoveTemp(OuterTaskLambda), InstanceDataBufferHeader); } else { OuterTaskLambda(); } })
```

<a id="sym-1329362"></a>

## DispatchInstanceDataUpdateTask::__anoncf687f1e0102

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 383 · function

```
DispatchInstanceDataUpdateTask::__anoncf687f1e0102()
```

Лямбда AST · строки 383–401

```
382 Захват лямбды — [InnerTaskLambda = MoveTemp(TaskLambda), InstanceDataBufferHeader, InstanceDataProxy = InstanceDataProxy]
384 Объявляет — FInstanceDataUpdateTaskInfo *InstanceDataUpdateTaskInfo = InstanceDataProxy->GetUpdateTaskInfo();
385 Вызывает check(!InstanceDataUpdateTaskInfo || InstanceDataUpdateTaskInfo->GetHeader() == InstanceDataBufferHeader)
386 Вызывает InnerTaskLambda()
387 Вызывает check(!InstanceDataUpdateTaskInfo || InstanceDataUpdateTaskInfo->GetHeader() == InstanceDataBufferHeader)
388 Вызывает check(!InstanceDataUpdateTaskInfo || InstanceDataBufferHeader.NumInstances == InstanceDataProxy->GeInstanceSceneDataBuffers()->GetNumInstances())
390 Объявляет — const FInstanceDataFlags HeaderFlags = InstanceDataBufferHeader.Flags;
391 Объявляет — const bool bHasAnyPayloadData = HeaderFlags.bHasPerInstanceHierarchyOffset || HeaderFlags.bHasPerInstanceLocalBounds || HeaderFlags.bHasPerInstanceDynamicData || HeaderFlags.bHasPerInstanceLMSMUVBias || HeaderFlags.bHasPerInstanceCustomData || HeaderFlags.bHasPerInstancePayloadExtension || HeaderFlags.bHasPerInstanceSkinningData || HeaderFlags.bHasPerInstanceEditorData;
399 Вызывает check(bHasAnyPayloadData || InstanceDataBufferHeader.PayloadDataStride == 0)
400 Вызывает check(!bHasAnyPayloadData || InstanceDataBufferHeader.PayloadDataStride != 0)
```

<a id="sym-1329363"></a>

## DispatchInstanceDataUpdateTask::__anoncf687f1e0202

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 425 · function

```
DispatchInstanceDataUpdateTask::__anoncf687f1e0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 425–434

```
422 Захват лямбды — [InstanceDataUpdateTaskInfo, InstanceDataBufferHeader, OuterTaskLambda = MoveTemp(OuterTaskLambda)]
426 Если (InstanceDataUpdateTaskInfo)
428   Вызывает BeginInstanceDataUpdateTask(*InstanceDataUpdateTaskInfo, MoveTemp(OuterTaskLambda), InstanceDataBufferHeader)
430 Иначе
432   Вызывает OuterTaskLambda()
```

<a id="sym-1329364"></a>

## FSpatialHashSortBuilder::BuildOptimizedSpatialHashOrder

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 450 · function

```
void FSpatialHashSortBuilder::BuildOptimizedSpatialHashOrder(int32 NumInstances,int32 MinLevel,GetWorldSpaceInstanceSphereFuncType && GetWorldSpaceInstanceSphere)
```

AST · строки 450–489

```
452 Объявляет — int32 FirstLevel = MinLevel;
454 Вызывает SortedInstances.Reserve(NumInstances)
455 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
457   Объявляет — FSphere InstanceWorldSpaceSphere = GetWorldSpaceInstanceSphere(InstanceIndex);
459   Объявляет — RenderingSpatialHash::FLocation64 InstanceLoc = RenderingSpatialHash::CalcLevelAndLocationClamped(InstanceWorldSpaceSphere.Center, InstanceWorldSpaceSphere.W, FirstLevel);
461   Объявляет — FSortedInstanceItem& Item = SortedInstances.AddDefaulted_GetRef();
462   Записывает в Item.InstanceLoc значение InstanceLoc
463   Записывает в Item.InstanceIndex значение InstanceIndex
467 Вызывает SortedInstances.Sort( [](const FSortedInstanceItem& A, const FSortedInstanceItem& B) -> bool { if (A.InstanceLoc.Level != B.InstanceLoc.Level) { return A.InstanceLoc.Level < B.InstanceLoc.Level; } if (A.InstanceLoc.Coord.X != B.InstanceLoc.Coord.X) { return A.InstanceLoc.Coord.X < B.InstanceLoc.Coord.X; } if (A.InstanceLoc.Coord.Y != B.InstanceLoc.Coord.Y) { return A.InstanceLoc.Coord.Y < B.InstanceLoc.Coord.Y; } if (A.InstanceLoc.Coord.Z != B.InstanceLoc.Coord.Z) { return A.InstanceLoc.Coord.Z < B.InstanceLoc.Coord.Z; } return A.InstanceIndex < B.InstanceIndex; } )
```

<a id="sym-1329365"></a>

## FSpatialHashSortBuilder::BuildOptimizedSpatialHashOrder::__anoncf687f1e0302

Source/Runtime/Engine/Private/InstanceData/InstanceDataUpdateUtils.h, строка 469 · function

```
bool FSpatialHashSortBuilder::BuildOptimizedSpatialHashOrder::__anoncf687f1e0302(const FSortedInstanceItem& A, const FSortedInstanceItem& B)
```

Лямбда AST · строки 469–487

```
468 Захват лямбды — []
470 Если (A.InstanceLoc.Level != B.InstanceLoc.Level)
472   Возвращает A.InstanceLoc.Level < B.InstanceLoc.Level
474 Если (A.InstanceLoc.Coord.X != B.InstanceLoc.Coord.X)
476   Возвращает A.InstanceLoc.Coord.X < B.InstanceLoc.Coord.X
478 Если (A.InstanceLoc.Coord.Y != B.InstanceLoc.Coord.Y)
480   Возвращает A.InstanceLoc.Coord.Y < B.InstanceLoc.Coord.Y
482 Если (A.InstanceLoc.Coord.Z != B.InstanceLoc.Coord.Z)
484   Возвращает A.InstanceLoc.Coord.Z < B.InstanceLoc.Coord.Z
486 Возвращает A.InstanceIndex < B.InstanceIndex
```

<a id="sym-1329366"></a>

## FOpaqueHitProxyContainer::FOpaqueHitProxyContainer

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 21 · function

```
FOpaqueHitProxyContainer::FOpaqueHitProxyContainer(const TArray<TRefCountPtr<HHitProxy>> & InHitProxies)
```

AST · строки 21–21

```
21 Инициализирует — : HitProxies(InHitProxies)
21 Пустое тело функции.
```

<a id="sym-1329367"></a>

## FOpaqueHitProxyContainer::~FOpaqueHitProxyContainer

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 22 · prototype

```
FOpaqueHitProxyContainer::~FOpaqueHitProxyContainer()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329370)

<a id="sym-1329368"></a>

## FOpaqueHitProxyContainer::FOpaqueHitProxyContainer

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 25 · prototype

```
FOpaqueHitProxyContainer::FOpaqueHitProxyContainer(const FOpaqueHitProxyContainer &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1329369"></a>

## FOpaqueHitProxyContainer::operator =

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 26 · prototype

```
void FOpaqueHitProxyContainer::operator =(const FOpaqueHitProxyContainer &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1329370"></a>

## FOpaqueHitProxyContainer::~FOpaqueHitProxyContainer

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 31 · function

```
FOpaqueHitProxyContainer::~FOpaqueHitProxyContainer()
```

AST · строки 31–40

```
33 Операция — struct DeferDeleteHitProxies : FDeferredCleanupInterface { DeferDeleteHitProxies(TArray<TRefCountPtr<HHitProxy>>&& InHitProxies) : HitProxies(MoveTemp(InHitProxies)) {} TArray<TRefCountPtr<HHitProxy>> HitProxies; }
39 Вызывает BeginCleanup(new DeferDeleteHitProxies(MoveTemp(HitProxies)))
```

<a id="sym-1329371"></a>

## FOpaqueHitProxyContainer::~FOpaqueHitProxyContainer::DeferDeleteHitProxies::DeferDeleteHitProxies

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 35 · function

```
FOpaqueHitProxyContainer::~FOpaqueHitProxyContainer::DeferDeleteHitProxies::DeferDeleteHitProxies(TArray<TRefCountPtr<HHitProxy>> && InHitProxies)
```

AST · строки 35–35

```
35 Инициализирует — : HitProxies(MoveTemp(InHitProxies))
35 Пустое тело функции.
```

<a id="sym-1329372"></a>

## FInstanceUpdateChangeSet::SetEditorData

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 43 · function

```
void FInstanceUpdateChangeSet::SetEditorData(const TArray<TRefCountPtr<HHitProxy>> & HitProxies,const TBitArray<> & InSelectedInstances)
```

AST · строки 43–58

```
45 Записывает в HitProxyContainer значение MakeOpaqueHitProxyContainer(HitProxies)
46 Цикл — for (int32 Index = 0; Index < HitProxies.Num(); ++Index)
49   Объявляет — FColor HitProxyColor(ForceInit);
50   Объявляет — bool bSelected = !InSelectedInstances.IsValidIndex(Index) || InSelectedInstances[Index];
51   Если (HitProxies.IsValidIndex(Index))
53     Записывает в HitProxyColor значение HitProxies[Index]->Id.GetColor()
55   Вызывает InstanceEditorData.Add(FInstanceEditorData::Pack(HitProxyColor, bSelected))
57 Записывает в SelectedInstances значение InSelectedInstances
```

<a id="sym-1329373"></a>

## FInstanceUpdateChangeSet::SetSharedLocalBounds

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 62 · function

```
void FInstanceUpdateChangeSet::SetSharedLocalBounds(const FRenderBounds & Bounds)
```

AST · строки 62–67

```
64 Вызывает check(!Flags.bHasPerInstanceLocalBounds)
65 Вызывает InstanceLocalBounds.SetNum(1)
66 Записывает в InstanceLocalBounds[0] значение Bounds
```

<a id="sym-1329374"></a>

## MakeOpaqueHitProxyContainer

Source/Runtime/Engine/Private/InstanceData/InstanceUpdateChangeSet.cpp, строка 71 · function

```
TPimplPtr<FOpaqueHitProxyContainer> MakeOpaqueHitProxyContainer(const TArray<TRefCountPtr<HHitProxy>> & InHitProxies)
```

AST · строки 71–74

```
73 Возвращает MakePimpl<FOpaqueHitProxyContainer>(InHitProxies)
```

<a id="sym-1329375"></a>

## FInstanceIdIndexMap::Reset

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 24 · function

```
void FInstanceIdIndexMap::Reset(int32 InNumInstances)
```

AST · строки 24–29

```
26 Вызывает IndexToIdMap.Reset()
27 Вызывает IdToIndexMap.Reset()
28 Записывает в NumInstances значение InNumInstances
```

<a id="sym-1329376"></a>

## FInstanceIdIndexMap::ResizeExplicit

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 31 · function

```
void FInstanceIdIndexMap::ResizeExplicit(int32 InNumInstances,int32 MaxInstanceId)
```

AST · строки 31–49

```
33 Если (IsIdentity())
36   Вызывает CreateExplicitIdentityMapping()
38 Вызывает IndexToIdMap.SetNumUninitialized(InNumInstances)
39 Записывает в NumInstances значение InNumInstances
40 Если (MaxInstanceId != IdToIndexMap.Num())
42   Объявляет — int32 OldCount = IdToIndexMap.Num();
43   Вызывает IdToIndexMap.SetNumUninitialized(MaxInstanceId)
44   Цикл — for (int32 Index = OldCount; Index < MaxInstanceId; ++Index)
46     Записывает в IdToIndexMap[Index] значение INDEX_NONE
```

<a id="sym-1329377"></a>

## FInstanceIdIndexMap::CreateExplicitIdentityMapping

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 51 · function

```
void FInstanceIdIndexMap::CreateExplicitIdentityMapping()
```

AST · строки 51–61

```
53 Вызывает check(IsIdentity())
54 Вызывает IndexToIdMap.SetNumUninitialized(NumInstances)
55 Вызывает IdToIndexMap.SetNumUninitialized(NumInstances)
56 Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
58   Записывает в IndexToIdMap[Index] значение FPrimitiveInstanceId{Index}
59   Записывает в IdToIndexMap[Index] значение Index
```

<a id="sym-1329378"></a>

## FInstanceIdIndexMap::Serialize

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 63 · function

```
void FInstanceIdIndexMap::Serialize(FArchive & Ar)
```

AST · строки 63–85

```
66 Операция — Ar << IndexToIdMap
67 Операция — Ar << NumInstances
69 Объявляет — int32 MaxInstanceId = GetMaxInstanceId();
70 Операция — Ar << MaxInstanceId
72 Если (Ar.IsLoading())
75   Если (!IndexToIdMap.IsEmpty())
77     Вызывает RebuildFromIndexToIdMap(MaxInstanceId)
79   Иначе
82     Вызывает IdToIndexMap.Reset()
```

<a id="sym-1329379"></a>

## FInstanceIdIndexMap::RebuildFromIndexToIdMap

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 87 · function

```
void FInstanceIdIndexMap::RebuildFromIndexToIdMap(int32 MaxInstanceId)
```

AST · строки 87–99

```
89 Вызывает IdToIndexMap.SetNum(MaxInstanceId)
90 Цикл — for (int32 Index = 0; Index < MaxInstanceId; ++Index)
92   Записывает в IdToIndexMap[Index] значение INDEX_NONE
94 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < IndexToIdMap.Num(); ++InstanceIndex)
96   Объявляет — FPrimitiveInstanceId Id = IndexToIdMap[InstanceIndex];
97   Записывает в IdToIndexMap[Id.Id] значение InstanceIndex
```

<a id="sym-1329380"></a>

## FInstanceIdIndexMap::RebuildFromIndexToIdMap

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 101 · function

```
void FInstanceIdIndexMap::RebuildFromIndexToIdMap(TArray<FPrimitiveInstanceId> && InIndexToIdMap,int32 MaxInstanceId)
```

AST · строки 101–105

```
103 Записывает в IndexToIdMap значение MoveTemp(InIndexToIdMap)
104 Вызывает RebuildFromIndexToIdMap(MaxInstanceId)
```

<a id="sym-1329381"></a>

## FInstanceSceneDataBuffers::FInstanceSceneDataBuffers

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 107 · function

```
FInstanceSceneDataBuffers::FInstanceSceneDataBuffers()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1329382"></a>

## FInstanceSceneDataBuffers::FInstanceSceneDataBuffers

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 111 · function

```
FInstanceSceneDataBuffers::FInstanceSceneDataBuffers(bool InbInstanceDataIsGPUOnly)
```

AST · строки 111–114

```
112 Инициализирует — : bInstanceDataIsGPUOnly(InbInstanceDataIsGPUOnly)
113 Пустое тело функции.
```

<a id="sym-1329383"></a>

## FInstanceSceneDataBuffers::CalcPayloadDataStride

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 116 · function

```
uint32 FInstanceSceneDataBuffers::CalcPayloadDataStride(FInstanceDataFlags Flags,int32 InNumCustomDataFloats,int32 InNumPayloadExtensionFloat4s)
```

AST · строки 116–159

```
118 Операция — static_assert(sizeof(FRenderTransform) == sizeof(float) * 3 * 4);
119 Операция — static_assert(sizeof(FRenderBounds) == sizeof(float) * 3 * 2);
122 Объявляет — uint32 PayloadDataCount = 0;
125 Если (FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(GMaxRHIShaderPlatform))
127   Обновляет PayloadDataCount операцией += с Flags.bHasPerInstanceDynamicData ? 2 : 0
129 Иначе
131   Обновляет PayloadDataCount операцией += с Flags.bHasPerInstanceDynamicData ? 3 : 0
135 Если (Flags.bHasPerInstanceLocalBounds)
137   Обновляет PayloadDataCount операцией += с 2
139 Иначе
139   Если (Flags.bHasPerInstanceHierarchyOffset || Flags.bHasPerInstanceSkinningData)
141     Обновляет PayloadDataCount операцией += с 1
144 Обновляет PayloadDataCount операцией += с Flags.bHasPerInstanceEditorData ? 1 : 0
146 Обновляет PayloadDataCount операцией += с Flags.bHasPerInstanceLMSMUVBias ? 1 : 0
148 Если (Flags.bHasPerInstancePayloadExtension)
150   Обновляет PayloadDataCount операцией += с uint32(InNumPayloadExtensionFloat4s)
153 Если (Flags.bHasPerInstanceCustomData)
155   Обновляет PayloadDataCount операцией += с FMath::DivideAndRoundUp(uint32(InNumCustomDataFloats), 4u)
158 Возвращает PayloadDataCount
```

<a id="sym-1329384"></a>

## FInstanceSceneDataBuffers::GetPayloadDataStride

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 162 · function

```
uint32 FInstanceSceneDataBuffers::GetPayloadDataStride(FAccessTag AccessTag) const
```

AST · строки 162–178

```
164 Вызывает ValidateAccess(AccessTag)
166 Объявляет — int32 NumPayloadExtensionFloat4s = 0;
167 Если (Flags.bHasPerInstancePayloadExtension)
169   Объявляет — const uint32 InstanceCount = GetNumInstances();
170   Объявляет — const uint32 ExtensionCount = InstancePayloadExtension.Num();
171   Если (InstanceCount > 0)
173     Записывает в NumPayloadExtensionFloat4s значение ExtensionCount / InstanceCount
177 Возвращает CalcPayloadDataStride(Flags, NumCustomDataFloats, NumPayloadExtensionFloat4s)
```

<a id="sym-1329385"></a>

## FInstanceSceneDataBuffers::GetInstanceLocalBounds

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 181 · function

```
FRenderBounds FInstanceSceneDataBuffers::GetInstanceLocalBounds(int32 InstanceIndex,FAccessTag AccessTag) const
```

AST · строки 181–186

```
183 Вызывает ValidateAccess(AccessTag)
185 Возвращает InstanceLocalBounds[FMath::Min(InstanceIndex,InstanceLocalBounds.Num() - 1)]
```

<a id="sym-1329386"></a>

## FInstanceSceneDataBuffers::GetInstancePrimitiveRelativeBounds

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 188 · function

```
FRenderBounds FInstanceSceneDataBuffers::GetInstancePrimitiveRelativeBounds(int32 InstanceIndex,FAccessTag AccessTag) const
```

AST · строки 188–192

```
190 Вызывает ValidateAccess(AccessTag)
191 Возвращает GetInstanceLocalBounds(InstanceIndex).TransformBy(InstanceToPrimitiveRelative[InstanceIndex])
```

<a id="sym-1329387"></a>

## FInstanceSceneDataBuffers::GetInstanceWorldBounds

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 194 · function

```
FBoxSphereBounds FInstanceSceneDataBuffers::GetInstanceWorldBounds(int32 InstanceIndex,FAccessTag AccessTag) const
```

AST · строки 194–203

```
196 Вызывает ValidateAccess(AccessTag)
197 Объявляет — FRenderBounds PrimitiveRelativeBoundingBox = GetInstancePrimitiveRelativeBounds(InstanceIndex);
199 Объявляет — FBoxSphereBounds WorldSpaceBounds = PrimitiveRelativeBoundingBox.ToBoxSphereBounds();
200 Обновляет WorldSpaceBounds.Origin операцией += с PrimitiveWorldSpaceOffset
202 Возвращает WorldSpaceBounds
```

<a id="sym-1329388"></a>

## FInstanceSceneDataBuffers::GetInstanceToWorld

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 205 · function

```
FMatrix FInstanceSceneDataBuffers::GetInstanceToWorld(int32 InstanceIndex,FAccessTag AccessTag) const
```

AST · строки 205–210

```
207 Вызывает ValidateAccess(AccessTag)
208 Объявляет — FMatrix InstanceToWorld = InstanceToPrimitiveRelative[InstanceIndex].ToMatrix();
209 Возвращает InstanceToWorld.ConcatTranslation(PrimitiveWorldSpaceOffset)
```

<a id="sym-1329389"></a>

## FInstanceSceneDataBuffers::ComputeInstanceToPrimitiveRelative

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 212 · function

```
FRenderTransform FInstanceSceneDataBuffers::ComputeInstanceToPrimitiveRelative(const FMatrix44f & InstanceToPrimitive,FAccessTag AccessTag)
```

AST · строки 212–220

```
214 Вызывает ValidateAccess(AccessTag)
215 Объявляет — FRenderTransform InstanceToPrimitiveRelativeWorld = FRenderTransform(InstanceToPrimitive) * PrimitiveToRelativeWorld;
217 Вызывает InstanceToPrimitiveRelativeWorld.Orthogonalize()
219 Возвращает InstanceToPrimitiveRelativeWorld
```

<a id="sym-1329390"></a>

## FInstanceSceneDataBuffers::SetPrimitiveLocalToWorld

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 222 · function

```
void FInstanceSceneDataBuffers::SetPrimitiveLocalToWorld(const FMatrix & PrimitiveLocalToWorld,FAccessTag AccessTag)
```

AST · строки 222–228

```
224 Вызывает ValidateAccess(AccessTag)
225 Объявляет — const FVector3f PrimitiveWorldSpacePositionHigh = FDFVector3{ PrimitiveLocalToWorld.GetOrigin() }.High;
226 Записывает в PrimitiveWorldSpaceOffset значение FVector{ PrimitiveWorldSpacePositionHigh }
227 Записывает в PrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(PrimitiveWorldSpacePositionHigh, PrimitiveLocalToWorld).M
```

<a id="sym-1329391"></a>

## FInstanceSceneDataBuffers::GetHeader

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 230 · function

```
FInstanceDataBufferHeader FInstanceSceneDataBuffers::GetHeader(FAccessTag AccessTag) const
```

AST · строки 230–235

```
232 Вызывает ValidateAccess(AccessTag)
234 Возвращает FInstanceDataBufferHeader{ GetNumInstances(), GetPayloadDataStride(), Flags, bInstanceDataIsGPUOnly }
```

<a id="sym-1329392"></a>

## ValidateArray

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 238 · function

```
void ValidateArray(bool bFlag,const ArrayType & Array,int32 NumInstances,bool bInstanceDataIsGPUOnly,int32 ElementStride=1)
```

AST · строки 238–243

```
240 Объявляет — const bool bDataShouldBePresent = bFlag && !bInstanceDataIsGPUOnly;
241 Вызывает check(bDataShouldBePresent || Array.IsEmpty())
242 Вызывает check(!bDataShouldBePresent || Array.Num() == NumInstances * ElementStride)
```

<a id="sym-1329393"></a>

## FInstanceSceneDataBuffers::ValidateData

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 245 · function

```
void FInstanceSceneDataBuffers::ValidateData() const
```

AST · строки 245–259

```
247 Вызывает ValidateArray(Flags.bHasPerInstanceCustomData, InstanceCustomData, GetNumInstances(), bInstanceDataIsGPUOnly, NumCustomDataFloats)
248 Вызывает ValidateArray(Flags.bHasPerInstanceRandom, InstanceRandomIDs, GetNumInstances(), bInstanceDataIsGPUOnly)
249 Вызывает ValidateArray(Flags.bHasPerInstanceLMSMUVBias, InstanceLightShadowUVBias, GetNumInstances(), bInstanceDataIsGPUOnly)
250 Вызывает ValidateArray(Flags.bHasPerInstanceHierarchyOffset, InstanceHierarchyOffset, GetNumInstances(), bInstanceDataIsGPUOnly)
251 Вызывает ValidateArray(Flags.bHasPerInstanceDynamicData, PrevInstanceToPrimitiveRelative, GetNumInstances(), bInstanceDataIsGPUOnly)
252 Вызывает ValidateArray(Flags.bHasPerInstanceSkinningData, InstanceSkinningData, GetNumInstances(), bInstanceDataIsGPUOnly)
253 Ветка препроцессора — #if WITH_EDITOR
254   Вызывает ValidateArray(Flags.bHasPerInstanceEditorData, InstanceEditorData, GetNumInstances(), bInstanceDataIsGPUOnly)
```

<a id="sym-1329394"></a>

## FInstanceSceneDataBuffers::SetImmutable

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 261 · function

```
void FInstanceSceneDataBuffers::SetImmutable(FInstanceSceneDataImmutable && ImmutableData,FAccessTag AccessTag)
```

AST · строки 261–266

```
263 Вызывает ValidateAccess(AccessTag)
264 Записывает в Flags.bHasCompressedSpatialHash значение !ImmutableData.GetCompressedInstanceSpatialHashes().IsEmpty()
265 Записывает в Immutable значение MakeShared<FInstanceSceneDataImmutable>(MoveTemp(ImmutableData))
```

<a id="sym-1329395"></a>

## FSingleInstanceDataBuffers::FSingleInstanceDataBuffers

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 268 · function

```
FSingleInstanceDataBuffers::FSingleInstanceDataBuffers()
```

AST · строки 268–273

```
270 Вызывает PrimitiveToRelativeWorld.SetIdentity()
271 Вызывает InstanceLocalBounds.SetNumZeroed(1)
272 Вызывает InstanceToPrimitiveRelative.Emplace(PrimitiveToRelativeWorld)
```

<a id="sym-1329396"></a>

## FSingleInstanceDataBuffers::UpdateDefaultInstance

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 275 · function

```
void FSingleInstanceDataBuffers::UpdateDefaultInstance(const FMatrix & PrimitiveLocalToWorld,const FRenderBounds LocalBounds)
```

AST · строки 275–281

```
277 Вызывает SetPrimitiveLocalToWorld(PrimitiveLocalToWorld)
278 Вызывает InstanceToPrimitiveRelative.Reset(1)
279 Вызывает InstanceToPrimitiveRelative.Emplace(PrimitiveToRelativeWorld)
280 Записывает в InstanceLocalBounds[0] значение LocalBounds
```

<a id="sym-1329397"></a>

## FInstanceDataUpdateTaskInfo::WaitForUpdateCompletion

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 284 · function

```
void FInstanceDataUpdateTaskInfo::WaitForUpdateCompletion()
```

Передаёт управление UpdateTaskHandle.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает UpdateTaskHandle.Wait()
```

<a id="sym-1329398"></a>

## FInstanceDataSceneProxy::FInstanceDataSceneProxy

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 289 · function

```
FInstanceDataSceneProxy::FInstanceDataSceneProxy()
```

AST · строки 289–291

```
290 Пустое тело функции.
```

<a id="sym-1329399"></a>

## FInstanceDataSceneProxy::FInstanceDataSceneProxy

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 293 · function

```
FInstanceDataSceneProxy::FInstanceDataSceneProxy(FInstanceSceneDataBuffers && InInstanceSceneDataBuffers)
```

AST · строки 293–296

```
294 Инициализирует — : InstanceSceneDataBuffers(MoveTemp(InInstanceSceneDataBuffers))
295 Пустое тело функции.
```

<a id="sym-1329400"></a>

## FInstanceDataSceneProxy::~FInstanceDataSceneProxy

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 298 · function

```
FInstanceDataSceneProxy::~FInstanceDataSceneProxy()
```

Передаёт управление DecStatCounters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает DecStatCounters()
```

<a id="sym-1329401"></a>

## FInstanceDataSceneProxy::IncStatCounters

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 303 · function

```
void FInstanceDataSceneProxy::IncStatCounters()
```

AST · строки 303–329

```
305 Объявляет — FInstanceSceneDataBuffers::FReadView Buffer = InstanceSceneDataBuffers.GetReadView();
307 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceToPrimitiveRelative.GetAllocatedSize())
308 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.PrevInstanceToPrimitiveRelative.GetAllocatedSize())
309 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceCustomData.GetAllocatedSize())
310 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceRandomIDs.GetAllocatedSize())
311 Ветка препроцессора — #if WITH_EDITOR
312   Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceEditorData.GetAllocatedSize())
314 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceLightShadowUVBias.GetAllocatedSize())
315 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceLocalBounds.GetAllocatedSize())
316 Вызывает INC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceHierarchyOffset.GetAllocatedSize())
318 Объявляет — int32 NumIntances = InstanceSceneDataBuffers.GetNumInstances();
320 Вызывает INC_DWORD_STAT_BY(STAT_InstanceDataInstanceCount, NumIntances)
322 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasDynamicCount, Buffer.Flags.bHasPerInstanceDynamicData ? NumIntances : 0)
323 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasSkinningCount, Buffer.Flags.bHasPerInstanceSkinningData ? NumIntances : 0)
324 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasLMSMBiasCount, Buffer.Flags.bHasPerInstanceLMSMUVBias ? NumIntances : 0)
325 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasCustomDataCount, Buffer.Flags.bHasPerInstanceCustomData ? NumIntances : 0)
326 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasRandomCount, Buffer.Flags.bHasPerInstanceRandom ? NumIntances : 0)
327 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasLocalBounds, Buffer.Flags.bHasPerInstanceLocalBounds ? NumIntances : 0)
328 Вызывает INC_DWORD_STAT_BY(STAT_InstanceHasHierarchyOffset, Buffer.Flags.bHasPerInstanceHierarchyOffset ? NumIntances : 0)
```

<a id="sym-1329402"></a>

## FInstanceDataSceneProxy::DecStatCounters

Source/Runtime/Engine/Private/InstanceDataSceneProxy.cpp, строка 331 · function

```
void FInstanceDataSceneProxy::DecStatCounters()
```

AST · строки 331–357

```
333 Объявляет — FInstanceSceneDataBuffers::FReadView Buffer = InstanceSceneDataBuffers.GetReadView();
336 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceToPrimitiveRelative.GetAllocatedSize())
337 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.PrevInstanceToPrimitiveRelative.GetAllocatedSize())
338 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceCustomData.GetAllocatedSize())
339 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceRandomIDs.GetAllocatedSize())
340 Ветка препроцессора — #if WITH_EDITOR
341   Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceEditorData.GetAllocatedSize())
343 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceLightShadowUVBias.GetAllocatedSize())
344 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceLocalBounds.GetAllocatedSize())
345 Вызывает DEC_MEMORY_STAT_BY(STAT_ProxyInstanceMemory, Buffer.InstanceHierarchyOffset.GetAllocatedSize())
347 Объявляет — int32 NumInstances = InstanceSceneDataBuffers.GetNumInstances();
348 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceDataInstanceCount, NumInstances)
350 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasDynamicCount, Buffer.Flags.bHasPerInstanceDynamicData ? NumInstances : 0)
351 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasSkinningCount, Buffer.Flags.bHasPerInstanceSkinningData ? NumInstances : 0)
352 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasLMSMBiasCount, Buffer.Flags.bHasPerInstanceLMSMUVBias ? NumInstances : 0)
353 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasCustomDataCount, Buffer.Flags.bHasPerInstanceCustomData ? NumInstances : 0)
354 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasRandomCount, Buffer.Flags.bHasPerInstanceRandom ? NumInstances : 0)
355 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasLocalBounds, Buffer.Flags.bHasPerInstanceLocalBounds ? NumInstances : 0)
356 Вызывает DEC_DWORD_STAT_BY(STAT_InstanceHasHierarchyOffset, Buffer.Flags.bHasPerInstanceHierarchyOffset ? NumInstances : 0)
```

<a id="sym-1329403"></a>

## FInstanceSceneShaderData::SupportsCompressedTransforms

Source/Runtime/Engine/Private/InstanceUniformShaderParameters.cpp, строка 8 · function

```
bool FInstanceSceneShaderData::SupportsCompressedTransforms()
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms с аргументами GMaxRHIShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(GMaxRHIShaderPlatform)
```

<a id="sym-1329404"></a>

## FInstanceSceneShaderData::GetDataStrideInFloat4s

Source/Runtime/Engine/Private/InstanceUniformShaderParameters.cpp, строка 13 · function

```
uint32 FInstanceSceneShaderData::GetDataStrideInFloat4s()
```

AST · строки 13–23

```
15 Если (FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(GMaxRHIShaderPlatform))
17   Возвращает CompressedTransformDataStrideInFloat4s
19 Иначе
21   Возвращает UnCompressedTransformDataStrideInFloat4s
```

<a id="sym-1329405"></a>

## FInstanceSceneShaderData::Build

Source/Runtime/Engine/Private/InstanceUniformShaderParameters.cpp, строка 25 · function

```
void FInstanceSceneShaderData::Build(uint32 PrimitiveId,uint32 RelativeId,uint32 InstanceFlags,uint32 LastUpdateFrame,uint32 CustomDataCount,float RandomID,bool bIsVisible)
```

AST · строки 25–37

```
36 Вызывает BuildInternal(PrimitiveId, RelativeId, InstanceFlags, LastUpdateFrame, CustomDataCount, RandomID, FRenderTransform::Identity, bIsVisible, SupportsCompressedTransforms())
```

<a id="sym-1329406"></a>

## FInstanceSceneShaderData::Build

Source/Runtime/Engine/Private/InstanceUniformShaderParameters.cpp, строка 39 · function

```
void FInstanceSceneShaderData::Build(uint32 PrimitiveId,uint32 RelativeId,uint32 InstanceFlags,uint32 LastUpdateFrame,uint32 CustomDataCount,float RandomID,const FRenderTransform & LocalToPrimitive,const FRenderTransform & PrimitiveToWorld,bool bIsVisible)
```

AST · строки 39–58

```
52 Объявляет — FRenderTransform LocalToWorld = LocalToPrimitive * PrimitiveToWorld;
55 Вызывает LocalToWorld.Orthogonalize()
57 Вызывает BuildInternal(PrimitiveId, RelativeId, InstanceFlags, LastUpdateFrame, CustomDataCount, RandomID, LocalToWorld, bIsVisible, SupportsCompressedTransforms())
```

<a id="sym-1329407"></a>

## FInstancedMeshComponentBodies::FInstancedMeshComponentBodies

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 11 · function

```
FInstancedMeshComponentBodies::FInstancedMeshComponentBodies(UPrimitiveComponent * InOwner)
```

AST · строки 11–15

```
12 Инициализирует — : Owner(InOwner)
14 Вызывает check(Owner)
```

<a id="sym-1329408"></a>

## FInstancedMeshComponentBodies::~FInstancedMeshComponentBodies

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 17 · function

```
FInstancedMeshComponentBodies::~FInstancedMeshComponentBodies()
```

AST · строки 17–24

```
19 Если (!ensure(!IsAsyncDestroying()))
21   Вызывает AsyncDestroy()
23 Вызывает ClearAll()
```

<a id="sym-1329409"></a>

## FInstancedMeshComponentBodies::InitInstanceBody

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 26 · function

```
void FInstancedMeshComponentBodies::InitInstanceBody(FBodyInstance * Body,int32 Idx,const FTransform & Transform,bool bRuntime)
```

AST с фрагментами · строки 26–31

```
28 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitInstanceBody(Body, &Owner->BodyInstance, Idx, Transform, bRuntime, Owner->GetBodySetup());
30 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1329410"></a>

## FInstancedMeshComponentBodies::InitInstanceBody

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 33 · function

```
void FInstancedMeshComponentBodies::InitInstanceBody(FBodyInstance * Body,FBodyInstance * ReferenceBody,int32 Idx,const FTransform & Transform,bool bRuntime,UBodySetup * BodySetup)
```

AST · строки 33–54

```
37 Вызывает check(Body)
38 Вызывает check(ReferenceBody)
39 Вызывает check(BodySetup)
41 Если (bRuntime)
43   Вызывает Body->CopyRuntimeBodyInstancePropertiesFrom(ReferenceBody)
45 Иначе
47   Вызывает Body->CopyBodyInstancePropertiesFrom(ReferenceBody)
50 Записывает в Body->InstanceBodyIndex значение Idx
51 Записывает в Body->bSimulatePhysics значение false
52 Записывает в Body->bAutoWeld значение false
53 Вызывает Body->InitBody(BodySetup, Transform, Owner, Owner->GetWorld()->GetPhysicsScene(), nullptr)
```

<a id="sym-1329411"></a>

## FInstancedMeshComponentBodies::CreateAll

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 56 · function

```
void FInstancedMeshComponentBodies::CreateAll(TConstArrayView<FTransform> WorldTransforms,bool bSkipWalkableSlopeOverrideFromBodySetup)
```

AST · строки 56–125

```
58 Вызывает check(Bodies.Num() == 0)
60 Объявляет — const int32 NumInstances = WorldTransforms.Num();
62 Объявляет — UBodySetup* BodySetup = Owner->GetBodySetup();
63 Если (!BodySetup)
65   Вызывает Bodies.AddZeroed(NumInstances)
66   Завершает вызов без значения
69 Объявляет — FBodyInstance& ReferenceBody = Owner->BodyInstance;
70 Объявляет — FPhysScene* PhysScene = Owner->GetWorld()->GetPhysicsScene();
71 Объявляет — const EComponentMobility::Type Mobility = Owner->Mobility;
79 Если (!bSkipWalkableSlopeOverrideFromBodySetup && !ReferenceBody.GetOverrideWalkableSlopeOnInstance())
81   Вызывает ReferenceBody.SetWalkableSlopeOverride(BodySetup->WalkableSlopeOverride, false)
84 Вызывает Bodies.SetNumUninitialized(NumInstances)
86 Объявляет — TArray<FBodyInstance*> SanitizedBodies;
87 Вызывает SanitizedBodies.Reserve(NumInstances)
89 Объявляет — TArray<FTransform> StaticTransforms;
90 Вызывает StaticTransforms.Reserve(NumInstances)
92 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
94   Объявляет — const FTransform& InstanceTM = WorldTransforms[InstanceIndex];
95   Если (InstanceTM.GetScale3D().IsNearlyZero())
97     Записывает в Bodies[InstanceIndex] значение nullptr
99   Иначе
101     Объявляет — FBodyInstance* Instance = new FBodyInstance;
103     Вызывает SanitizedBodies.Add(Instance)
104     Записывает в Bodies[InstanceIndex] значение Instance
105     Вызывает Instance->CopyBodyInstancePropertiesFrom(&ReferenceBody)
106     Записывает в Instance->InstanceBodyIndex значение InstanceIndex
107     Записывает в Instance->bAutoWeld значение false
108     Записывает в Instance->bSimulatePhysics значение false
110     Если (Mobility == EComponentMobility::Movable)
112       Вызывает Instance->InitBody(BodySetup, InstanceTM, Owner, PhysScene, nullptr)
114     Иначе
116       Вызывает StaticTransforms.Add(InstanceTM)
121 Если (SanitizedBodies.Num() > 0 && Mobility != EComponentMobility::Movable)
123   Вызывает FBodyInstance::InitStaticBodies(MoveTemp(SanitizedBodies), MoveTemp(StaticTransforms), BodySetup, Owner, PhysScene)
```

<a id="sym-1329412"></a>

## FInstancedMeshComponentBodies::ClearAll

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 127 · function

```
void FInstancedMeshComponentBodies::ClearAll()
```

AST · строки 127–139

```
129 Перебор — for (FBodyInstance*& Instance : Bodies)
131   Если (Instance)
133     Вызывает Instance->TermBody()
134     Операция — delete Instance
138 Вызывает Bodies.Empty()
```

<a id="sym-1329413"></a>

## FInstancedMeshComponentBodies::UpdateTransform

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 141 · function

```
void FInstancedMeshComponentBodies::UpdateTransform(int32 Idx,const FTransform & WorldTransform,bool bTeleport)
```

AST · строки 141–174

```
144 Если (!Bodies.IsValidIndex(Idx))
146   Завершает вызов без значения
149 Объявляет — FBodyInstance*& Body = Bodies[Idx];
150 Объявляет — UBodySetup* BodySetup = Owner->GetBodySetup();
152 Если (BodySetup == nullptr || WorldTransform.GetScale3D().IsNearlyZero())
154   Если (Body)
156     Вызывает Body->TermBody()
157     Операция — delete Body
158     Записывает в Body значение nullptr
161 Иначе
163   Если (Body)
165     Вызывает Body->SetBodyTransform(WorldTransform, TeleportFlagToEnum(bTeleport))
166     Вызывает Body->UpdateBodyScale(WorldTransform.GetScale3D())
168   Иначе
170     Записывает в Body значение new FBodyInstance()
171     Вызывает InitInstanceBody(Body, Idx, WorldTransform, false)
```

<a id="sym-1329414"></a>

## FInstancedMeshComponentBodies::RemoveAt

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 176 · function

```
void FInstancedMeshComponentBodies::RemoveAt(int32 Idx)
```

AST · строки 176–198

```
178 Если (!Bodies.IsValidIndex(Idx))
180   Завершает вызов без значения
183 Если (FBodyInstance* Body = Bodies[Idx])
185   Вызывает Body->TermBody()
186   Операция — delete Body
189 Вызывает Bodies.RemoveAt(Idx)
191 Цикл — for (int32 Index = Idx; Index < Bodies.Num(); ++Index)
193   Если (Bodies[Index])
195     Записывает в Bodies[Index]->InstanceBodyIndex значение Index
```

<a id="sym-1329415"></a>

## FInstancedMeshComponentBodies::RemoveAtSwap

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 200 · function

```
void FInstancedMeshComponentBodies::RemoveAtSwap(int32 Idx)
```

AST · строки 200–219

```
202 Если (!Bodies.IsValidIndex(Idx))
204   Завершает вызов без значения
207 Если (FBodyInstance* Body = Bodies[Idx])
209   Вызывает Body->TermBody()
210   Операция — delete Body
213 Вызывает Bodies.RemoveAtSwap(Idx)
215 Если (Bodies.IsValidIndex(Idx) && Bodies[Idx])
217   Записывает в Bodies[Idx]->InstanceBodyIndex значение Idx
```

<a id="sym-1329416"></a>

## FInstancedMeshComponentBodies::Insert

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 221 · function

```
void FInstancedMeshComponentBodies::Insert(int32 Idx,const FTransform & WorldTransform)
```

AST · строки 221–245

```
224 Объявляет — UBodySetup* BodySetup = Owner->GetBodySetup();
225 Если (BodySetup == nullptr || WorldTransform.GetScale3D().IsNearlyZero())
227   Вызывает Bodies.Insert(nullptr, Idx)
229 Иначе
231   Объявляет — FBodyInstance* NewBody = new FBodyInstance();
232   Объявляет — int32 BodyIndex = Bodies.Insert(NewBody, Idx);
233   Вызывает check(Idx == BodyIndex)
234   Вызывает InitInstanceBody(NewBody, BodyIndex, WorldTransform, false)
238 Цикл — for (int32 Index = Idx + 1; Index < Bodies.Num(); ++Index)
240   Если (Bodies[Index])
242     Записывает в Bodies[Index]->InstanceBodyIndex значение Index
```

<a id="sym-1329417"></a>

## FInstancedMeshComponentBodies::Recreate

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 247 · function

```
void FInstancedMeshComponentBodies::Recreate(int32 Idx,const FTransform & InstanceTransform)
```

AST · строки 247–274

```
249 Если (!Bodies.IsValidIndex(Idx))
251   Завершает вызов без значения
254 Объявляет — FBodyInstance* OldBody = Bodies[Idx];
255 Если (!OldBody)
257   Завершает вызов без значения
260 Объявляет — FBodyInstance* NewBody = nullptr;
261 Если (UBodySetup* BodySetup = OldBody->GetBodySetup())
263   Записывает в NewBody значение new FBodyInstance
264   Вызывает NewBody->CopyRuntimeBodyInstancePropertiesFrom(OldBody)
265   Записывает в NewBody->InstanceBodyIndex значение Idx
266   Записывает в NewBody->bSimulatePhysics значение false
267   Записывает в NewBody->bAutoWeld значение false
268   Вызывает NewBody->InitBody(BodySetup, InstanceTransform, Owner, Owner->GetWorld()->GetPhysicsScene(), nullptr)
270 Записывает в Bodies[Idx] значение NewBody
272 Вызывает OldBody->TermBody()
273 Операция — delete OldBody
```

<a id="sym-1329418"></a>

## FInstancedMeshComponentBodies::GetBodyInstance

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 276 · function

```
FBodyInstance * FInstancedMeshComponentBodies::GetBodyInstance(int32 Index) const
```

AST · строки 276–283

```
278 Если (Index != INDEX_NONE && Bodies.IsValidIndex(Index))
280   Возвращает Bodies[Index]
282 Возвращает &Owner->BodyInstance
```

<a id="sym-1329419"></a>

## FInstancedMeshComponentBodies::GetPhysicsObjectById

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 285 · function

```
Chaos::FPhysicsObject * FInstancedMeshComponentBodies::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 285–292

```
287 Если (!Bodies.IsValidIndex(Id) || !Bodies[Id] || !Bodies[Id]->GetPhysicsActor())
289   Возвращает nullptr
291 Возвращает Bodies[Id]->GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-1329420"></a>

## FInstancedMeshComponentBodies::GetAllPhysicsObjects

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 294 · function

```
TArray<Chaos::FPhysicsObject * > FInstancedMeshComponentBodies::GetAllPhysicsObjects() const
```

AST · строки 294–303

```
296 Объявляет — TArray<Chaos::FPhysicsObject*> Objects;
297 Вызывает Objects.Reserve(Bodies.Num())
298 Цикл — for (int32 Index = 0; Index < Bodies.Num(); ++Index)
300   Вызывает Objects.Add(GetPhysicsObjectById(Index))
302 Возвращает Objects
```

<a id="sym-1329421"></a>

## FInstancedMeshComponentBodies::BeginAsyncDestroy

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 305 · function

```
void FInstancedMeshComponentBodies::BeginAsyncDestroy()
```

AST · строки 305–309

```
307 Вызывает check(AsyncDestroyPayload.IsEmpty())
308 Записывает в AsyncDestroyPayload значение MoveTemp(Bodies)
```

<a id="sym-1329422"></a>

## FInstancedMeshComponentBodies::AsyncDestroy

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 311 · function

```
void FInstancedMeshComponentBodies::AsyncDestroy()
```

AST · строки 311–323

```
313 Вызывает check(Bodies.IsEmpty())
314 Перебор — for (FBodyInstance*& Instance : AsyncDestroyPayload)
316   Если (Instance)
318     Вызывает Instance->TermBody()
319     Операция — delete Instance
322 Вызывает AsyncDestroyPayload.Empty()
```

<a id="sym-1329423"></a>

## FInstancedMeshComponentBodies::IsAsyncDestroying

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 325 · function

```
bool FInstancedMeshComponentBodies::IsAsyncDestroying() const
```

AST · строки 325–328

```
327 Возвращает !AsyncDestroyPayload.IsEmpty()
```

<a id="sym-1329424"></a>

## FInstancedMeshComponentBodies::LineTrace

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 332 · function

```
bool FInstancedMeshComponentBodies::LineTrace(FHitResult & OutHit,const FVector & Start,const FVector & End,bool bTraceComplex,bool bReturnPhysicalMaterial) const
```

AST · строки 332–359

```
336 Объявляет — bool bHaveHit = false;
337 Объявляет — float MinTime = UE_MAX_FLT;
338 Объявляет — FHitResult Hit;
340 Перебор — for (FBodyInstance* Body : Bodies)
342   Если (!Body)
344     Переходит к следующей итерации — continue;
347   Если (Body->LineTrace(Hit, Start, End, bTraceComplex, bReturnPhysicalMaterial))
349     Записывает в bHaveHit значение true
350     Если (MinTime > Hit.Time)
352       Записывает в MinTime значение Hit.Time
353       Записывает в OutHit значение Hit
358 Возвращает bHaveHit
```

<a id="sym-1329425"></a>

## FInstancedMeshComponentBodies::Sweep

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 361 · function

```
bool FInstancedMeshComponentBodies::Sweep(FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionShape & Shape,bool bTraceComplex) const
```

AST · строки 361–386

```
365 Объявляет — bool bHaveHit = false;
366 Объявляет — FHitResult Hit;
368 Перебор — for (FBodyInstance* Body : Bodies)
370   Если (!Body)
372     Переходит к следующей итерации — continue;
375   Если (Body->Sweep(Hit, Start, End, Rot, Shape, bTraceComplex))
377     Если (!bHaveHit || Hit.Time < OutHit.Time)
379       Записывает в OutHit значение Hit
381     Записывает в bHaveHit значение true
385 Возвращает bHaveHit
```

<a id="sym-1329426"></a>

## FInstancedMeshComponentBodies::Overlap

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 388 · function

```
bool FInstancedMeshComponentBodies::Overlap(const FVector & Pos,const FQuat & Rot,const FCollisionShape & Shape) const
```

AST · строки 388–405

```
391 Перебор — for (FBodyInstance* Body : Bodies)
393   Если (!Body)
395     Переходит к следующей итерации — continue;
398   Если (Body->OverlapTest(Pos, Rot, Shape))
400     Возвращает true
404 Возвращает false
```

<a id="sym-1329427"></a>

## FInstancedMeshComponentBodies::OverlapComponent

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 407 · function

```
bool FInstancedMeshComponentBodies::OverlapComponent(FBodyInstance * OtherBody,const FVector & Pos,const FQuat & Quat) const
```

AST · строки 407–416

```
410 Если (!OtherBody)
412   Возвращает false
415 Возвращает OtherBody->OverlapTestForBodies(Pos, Quat, Bodies)
```

<a id="sym-1329428"></a>

## FInstancedMeshComponentBodies::OverlapMulti

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.cpp, строка 418 · function

```
bool FInstancedMeshComponentBodies::OverlapMulti(TArray<FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,ECollisionChannel Channel,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectParams) const
```

AST · строки 418–444

```
423 Объявляет — const FTransform WorldToComponent(Owner->GetComponentTransform().Inverse());
424 Объявляет — const FCollisionResponseParams ResponseParams(Owner->GetCollisionResponseToChannels());
426 Объявляет — FComponentQueryParams ParamsWithSelf = Params;
427 Вызывает ParamsWithSelf.AddIgnoredComponent(Owner)
429 Объявляет — bool bHaveBlockingHit = false;
430 Перебор — for (FBodyInstance* Body : Bodies)
432   Если (!Body)
434     Переходит к следующей итерации — continue;
437   Если (Body->OverlapMulti(OutOverlaps, Owner->GetWorld(), &WorldToComponent, Pos, Rot, Channel, ParamsWithSelf, ResponseParams, ObjectParams))
439     Записывает в bHaveBlockingHit значение true
443 Возвращает bHaveBlockingHit
```

<a id="sym-1329429"></a>

## FInstancedMeshComponentBodies::FInstancedMeshComponentBodies

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 28 · prototype

```
FInstancedMeshComponentBodies::FInstancedMeshComponentBodies(UPrimitiveComponent * InOwner)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329407)

<a id="sym-1329430"></a>

## FInstancedMeshComponentBodies::~FInstancedMeshComponentBodies

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 29 · prototype

```
FInstancedMeshComponentBodies::~FInstancedMeshComponentBodies()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329408)

<a id="sym-1329431"></a>

## FInstancedMeshComponentBodies::InitInstanceBody

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 37 · prototype

```
void FInstancedMeshComponentBodies::InitInstanceBody(FBodyInstance * Body,FBodyInstance * ReferenceBody,int32 Idx,const FTransform & Transform,bool bRuntime,UBodySetup * BodySetup)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329410)

Комментарий исходника

```
Initialize a single body: copies properties from reference, sets index, calls InitBody.
NOTE: Do not call directly. TODO: Move implementation to private overload once external
refs have been deprecated.
```

<a id="sym-1329432"></a>

## FInstancedMeshComponentBodies::CreateAll

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 43 · prototype

```
void FInstancedMeshComponentBodies::CreateAll(TConstArrayView<FTransform> WorldTransforms,bool bSkipWalkableSlopeOverrideFromBodySetup=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329411)

Комментарий исходника

```
Create all instance bodies from world-space transforms.
 @param bSkipWalkableSlopeOverrideFromBodySetup  If true, do not read BodySetup->WalkableSlopeOverride
     (caller has already pre-cached it on GT to avoid an editor-PIE race with a designer mid-edit).
```

<a id="sym-1329433"></a>

## FInstancedMeshComponentBodies::ClearAll

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 46 · prototype

```
void FInstancedMeshComponentBodies::ClearAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329412)

Комментарий исходника

```
Terminate and delete all instance bodies.
```

<a id="sym-1329434"></a>

## FInstancedMeshComponentBodies::UpdateTransform

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 49 · prototype

```
void FInstancedMeshComponentBodies::UpdateTransform(int32 Idx,const FTransform & WorldTransform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329413)

Комментарий исходника

```
Update a single body's transform; handles zero-scale deletion and lazy creation.
```

<a id="sym-1329435"></a>

## FInstancedMeshComponentBodies::RemoveAt

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 52 · prototype

```
void FInstancedMeshComponentBodies::RemoveAt(int32 Idx)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329414)

Комментарий исходника

```
Remove a body at the given index.
```

<a id="sym-1329436"></a>

## FInstancedMeshComponentBodies::RemoveAtSwap

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 55 · prototype

```
void FInstancedMeshComponentBodies::RemoveAtSwap(int32 Idx)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329415)

Комментарий исходника

```
Remove a body at the given index, move the last body into the empty slot.
```

<a id="sym-1329437"></a>

## FInstancedMeshComponentBodies::Insert

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 58 · prototype

```
void FInstancedMeshComponentBodies::Insert(int32 Idx,const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329416)

Комментарий исходника

```
Insert a new body at the given index.
```

<a id="sym-1329438"></a>

## FInstancedMeshComponentBodies::Recreate

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 61 · prototype

```
void FInstancedMeshComponentBodies::Recreate(int32 Idx,const FTransform & InstanceTransform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329417)

Комментарий исходника

```
Recreate a body at the given index, copying runtime properties from the existing body.
```

<a id="sym-1329439"></a>

## FInstancedMeshComponentBodies::GetBodyInstance

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 64 · prototype

```
FBodyInstance * FInstancedMeshComponentBodies::GetBodyInstance(int32 Index) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329418)

Комментарий исходника

```
Get body by index, or owner's default BodyInstance if Index is INDEX_NONE.
```

<a id="sym-1329440"></a>

## FInstancedMeshComponentBodies::GetPhysicsObjectById

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 66 · prototype

```
Chaos::FPhysicsObject * FInstancedMeshComponentBodies::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329419)

<a id="sym-1329441"></a>

## FInstancedMeshComponentBodies::GetAllPhysicsObjects

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 67 · prototype

```
TArray<Chaos::FPhysicsObject * > FInstancedMeshComponentBodies::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329420)

<a id="sym-1329442"></a>

## FInstancedMeshComponentBodies::LineTrace

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 69 · prototype

```
bool FInstancedMeshComponentBodies::LineTrace(FHitResult & OutHit,const FVector & Start,const FVector & End,bool bTraceComplex,bool bReturnPhysicalMaterial) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329424)

<a id="sym-1329443"></a>

## FInstancedMeshComponentBodies::Sweep

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 72 · prototype

```
bool FInstancedMeshComponentBodies::Sweep(FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & Rot,const FCollisionShape & Shape,bool bTraceComplex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329425)

<a id="sym-1329444"></a>

## FInstancedMeshComponentBodies::Overlap

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 75 · prototype

```
bool FInstancedMeshComponentBodies::Overlap(const FVector & Pos,const FQuat & Rot,const FCollisionShape & Shape) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329426)

<a id="sym-1329445"></a>

## FInstancedMeshComponentBodies::OverlapComponent

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 77 · prototype

```
bool FInstancedMeshComponentBodies::OverlapComponent(FBodyInstance * OtherBody,const FVector & Pos,const FQuat & Quat) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329427)

<a id="sym-1329446"></a>

## FInstancedMeshComponentBodies::OverlapMulti

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 80 · prototype

```
bool FInstancedMeshComponentBodies::OverlapMulti(TArray<FOverlapResult> & OutOverlaps,const FVector & Pos,const FQuat & Rot,ECollisionChannel Channel,const FComponentQueryParams & Params,const FCollisionObjectQueryParams & ObjectParams) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329428)

Комментарий исходника

```
Multi-overlap query. Derives World, WorldToComponent, and ResponseParams from owner.
```

<a id="sym-1329447"></a>

## FInstancedMeshComponentBodies::BeginAsyncDestroy

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 85 · prototype

```
void FInstancedMeshComponentBodies::BeginAsyncDestroy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329421)

Комментарий исходника

```
Move bodies to async payload for off-thread destruction.
```

<a id="sym-1329448"></a>

## FInstancedMeshComponentBodies::AsyncDestroy

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 88 · prototype

```
void FInstancedMeshComponentBodies::AsyncDestroy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329422)

Комментарий исходника

```
Destroy bodies in the async payload.
```

<a id="sym-1329449"></a>

## FInstancedMeshComponentBodies::IsAsyncDestroying

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 91 · prototype

```
bool FInstancedMeshComponentBodies::IsAsyncDestroying() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329423)

Комментарий исходника

```
Returns true if an async destroy is in progress.
```

<a id="sym-1329450"></a>

## FInstancedMeshComponentBodies::GetBodies

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 93 · function

```
const TArray<FBodyInstance * > & FInstancedMeshComponentBodies::GetBodies() const
```

Границы Ctags · строки 93–93

```
93 Возвращает Bodies
```

<a id="sym-1329451"></a>

## FInstancedMeshComponentBodies::Num

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 94 · function

```
int32 FInstancedMeshComponentBodies::Num() const
```

Возвращает результат Bodies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Bodies.Num()
```

<a id="sym-1329452"></a>

## FInstancedMeshComponentBodies::IsValidIndex

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 95 · function

```
bool FInstancedMeshComponentBodies::IsValidIndex(int32 Idx) const
```

Возвращает результат Bodies.IsValidIndex с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Bodies.IsValidIndex(Idx)
```

<a id="sym-1329453"></a>

## FInstancedMeshComponentBodies::IsEmpty

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 96 · function

```
bool FInstancedMeshComponentBodies::IsEmpty() const
```

Возвращает результат Bodies.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает Bodies.IsEmpty()
```

<a id="sym-1329454"></a>

## FInstancedMeshComponentBodies::operator []

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 97 · function

```
FBodyInstance * & FInstancedMeshComponentBodies::operator [](int32 Idx)
```

Возвращает результат индексирования Bodies значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Bodies.

Границы Ctags · строки 97–97

```
97 Возвращает Bodies[Idx]
```

<a id="sym-1329455"></a>

## FInstancedMeshComponentBodies::operator []

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 98 · function

```
FBodyInstance * FInstancedMeshComponentBodies::operator [](int32 Idx) const
```

Возвращает результат индексирования Bodies значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Bodies.

AST · строки 98–98

```
98 Возвращает Bodies[Idx]
```

<a id="sym-1329456"></a>

## FInstancedMeshComponentBodies::begin

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 101 · function

```
auto FInstancedMeshComponentBodies::begin()
```

Возвращает результат Bodies.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает Bodies.begin()
```

<a id="sym-1329457"></a>

## FInstancedMeshComponentBodies::end

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 102 · function

```
auto FInstancedMeshComponentBodies::end()
```

Возвращает результат Bodies.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Bodies.end()
```

<a id="sym-1329458"></a>

## FInstancedMeshComponentBodies::begin

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 103 · function

```
auto FInstancedMeshComponentBodies::begin() const
```

Возвращает результат Bodies.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает Bodies.begin()
```

<a id="sym-1329459"></a>

## FInstancedMeshComponentBodies::end

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 104 · function

```
auto FInstancedMeshComponentBodies::end() const
```

Возвращает результат Bodies.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает Bodies.end()
```

<a id="sym-1329460"></a>

## FInstancedMeshComponentBodies::InitInstanceBody

Source/Runtime/Engine/Private/InstancedMeshComponentBodies.h, строка 108 · prototype

```
void FInstancedMeshComponentBodies::InitInstanceBody(FBodyInstance * Body,int32 Idx,const FTransform & Transform,bool bRuntime)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329409)

Комментарий исходника

```
Initialize a single body: copies properties from owner's BodyInstance, sets index, calls InitBody.
```

<a id="sym-1329461"></a>

## InitGPUSkinVertexFactoryComponents

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 9 · prototype

```
void InitGPUSkinVertexFactoryComponents(FGPUSkinDataType * VertexFactoryData,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & VertexBuffers,FGPUBaseSkinVertexFactory * VertexFactory)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2442](symbols-1352.md#sym-1351636)

<a id="sym-1329462"></a>

## FInstancedSkeletalMeshObject::FInstancedSkeletalMeshObject

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 11 · function

```
FInstancedSkeletalMeshObject::FInstancedSkeletalMeshObject(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel,EType InType)
```

AST · строки 11–41

```
16 Инициализирует — : FSkeletalMeshObject(InMeshDesc, InRenderData, InFeatureLevel) , TransformProvider(InMeshDesc.TransformProvider) , Type(InType)
20 Объявляет — const int32 NumLODs = InRenderData->LODRenderData.Num();
21 Объявляет — const bool bIsGPUSkin = Type == EType::GPUSkin;
23 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
25   Вызывает LODs.Emplace(InRenderData, LODIndex, InFeatureLevel)
28 Записывает в bUseGpuLodSelection значение NumLODs > 1 && InMeshDesc.bUseGpuLodSelection && ((bIsGPUSkin && InRenderData->HasUnifiedBoneMap()) || Type == EType::Static)
29 Записывает в bForceAnimateSockets значение InMeshDesc.bForceAnimateSockets
30 Записывает в BoneTransformStorageMode значение (bIsGPUSkin || InRenderData->HasUnifiedBoneMap()) ? EBoneTransformStorageMode::BoneMap : EBoneTransformStorageMode::Direct
32 Вызывает InitResources(InMeshDesc)
34 Записывает в bSupportsStaticRelevance значение true
36 Если (Type == EType::Nanite)
38   Записывает в NaniteMaterials значение MakeUnique<Nanite::FMaterialAudit>()
39   Вызывает AuditMaterials(&InMeshDesc, *NaniteMaterials, true /* Set material usage flags */)
```

<a id="sym-1329463"></a>

## FInstancedSkeletalMeshObject::~FInstancedSkeletalMeshObject

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 43 · function

```
FInstancedSkeletalMeshObject::~FInstancedSkeletalMeshObject()
```

AST · строки 43–47

```
45 Операция — delete DynamicData
46 Записывает в DynamicData значение nullptr
```

<a id="sym-1329464"></a>

## FInstancedSkeletalMeshObject::InitResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 49 · function

```
void FInstancedSkeletalMeshObject::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

AST · строки 49–70

```
51 Вызывает checkf(InMeshDesc.Scene && InMeshDesc.Scene->GetSkeletalMeshUpdater(), TEXT("Scene cannot be null when creating a SkeletalMeshObject."))
52 Записывает в UpdateHandle значение InMeshDesc.Scene->GetSkeletalMeshUpdater()->Create(this)
54 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
56   Объявляет — FLOD& LOD = LODs[LODIndex];
58   Если (LOD.RenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
60     Объявляет — const FSkelMeshComponentLODInfo* InitLODInfo = nullptr;
62     Если (InMeshDesc.LODInfo.IsValidIndex(LODIndex))
64       Записывает в InitLODInfo значение &InMeshDesc.LODInfo[LODIndex]
67     Вызывает LOD.InitResources(InitLODInfo, FeatureLevel, Type, BoneTransformStorageMode)
```

<a id="sym-1329465"></a>

## FInstancedSkeletalMeshObject::ReleaseResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 72 · function

```
void FInstancedSkeletalMeshObject::ReleaseResources()
```

AST · строки 72–80

```
74 Вызывает UpdateHandle.Release()
76 Перебор — for (FLOD& LOD : LODs)
78   Вызывает LOD.ReleaseResources()
```

<a id="sym-1329466"></a>

## FInstancedSkeletalMeshObject::Update

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 82 · function

```
void FInstancedSkeletalMeshObject::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 82–95

```
92 Объявляет — FDynamicData* NewDynamicData = new FDynamicData;
93 Записывает в NewDynamicData->LODIndex значение LODIndex
94 Вызывает UpdateHandle.Update(NewDynamicData)
```

<a id="sym-1329467"></a>

## FInstancedSkeletalMeshObject::CreateSceneExtensionProxy

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 97 · function

```
FSkinningSceneExtensionProxy * FInstancedSkeletalMeshObject::CreateSceneExtensionProxy(const USkinnedAsset * InSkinnedAsset,bool bAllowScaling) const
```

AST · строки 97–105

```
99 Если (Type == EType::Nanite || (Type == EType::GPUSkin && IsGPUSkinSceneExtensionEnabled()))
101   Возвращает new FInstancedSkinningSceneExtensionProxy(TransformProvider, this, InSkinnedAsset, bAllowScaling, bForceAnimateSockets)
104 Возвращает nullptr
```

<a id="sym-1329468"></a>

## FInstancedSkeletalMeshObject::UpdateSceneExtensionHeader

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 107 · function

```
void FInstancedSkeletalMeshObject::UpdateSceneExtensionHeader(FRHICommandListBase & RHICmdList,const FSkinningHeader & SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV) const
```

AST · строки 107–136

```
109 Если (Type == EType::GPUSkin)
111   Вызывает check(DynamicData)
113   Объявляет — const auto UpdateVertexFactory = [&] (int32 LODIndex) { for (const TUniquePtr<FGPUBaseSkinVertexFactory>& VertexFactory : LODs[LODIndex].VertexFactories) { if (VertexFactory) { VertexFactory->UpdateUniformBuffer(RHICmdList, &SkinningHeader, TransformDataBufferSRV); } } };
124   Если (bUseGpuLodSelection)
126     Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
128       Вызывает UpdateVertexFactory(LODIndex)
131   Иначе
133     Вызывает UpdateVertexFactory(DynamicData->LODIndex)
```

<a id="sym-1329469"></a>

## FInstancedSkeletalMeshObject::UpdateSceneExtensionHeader::__anonf1b215ea0102

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 114 · function

```
FInstancedSkeletalMeshObject::UpdateSceneExtensionHeader::__anonf1b215ea0102(int32 LODIndex)
```

Лямбда AST · строки 114–122

```
113 Захват лямбды — [&]
115 Перебор — for (const TUniquePtr<FGPUBaseSkinVertexFactory>& VertexFactory : LODs[LODIndex].VertexFactories)
117   Если (VertexFactory)
119     Вызывает VertexFactory->UpdateUniformBuffer(RHICmdList, &SkinningHeader, TransformDataBufferSRV)
```

<a id="sym-1329470"></a>

## FInstancedSkeletalMeshObject::GetResourceSizeEx

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 138 · function

```
void FInstancedSkeletalMeshObject::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 138–147

```
140 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
141 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(LODs.GetAllocatedSize())
143 Перебор — for (FLOD& LOD : LODs)
145   Вызывает LOD.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1329471"></a>

## FInstancedSkeletalMeshObject::GetSkinVertexFactory

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 149 · function

```
const FVertexFactory * FInstancedSkeletalMeshObject::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 149–171

```
151 Объявляет — const FLOD& LOD = LODs[LODIndex];
153 Если (Type == EType::Static)
155   Возвращает &LOD.LocalVertexFactory
158 Ветка препроцессора — #if RHI_RAYTRACING
159   Если (VFMode == ESkinVertexFactoryMode::RayTracing)
161     Возвращает &LOD.LocalVertexFactory
165 Если (LOD.VertexFactories.IsValidIndex(ChunkIdx))
167   Возвращает LOD.VertexFactories[ChunkIdx].Get()
170 Возвращает nullptr
```

<a id="sym-1329472"></a>

## FInstancedSkeletalMeshObject::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 173 · function

```
const FVertexFactory * FInstancedSkeletalMeshObject::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

Возвращает результат GetSkinVertexFactory с аргументами nullptr, LODIndex, ChunkIdx, VFMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает GetSkinVertexFactory(nullptr, LODIndex, ChunkIdx, VFMode)
```

<a id="sym-1329473"></a>

## FInstancedSkeletalMeshObject::GetStaticRayTracingGeometry

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 179 · function

```
const FRayTracingGeometry * FInstancedSkeletalMeshObject::GetStaticRayTracingGeometry() const
```

AST · строки 179–183

```
181 Объявляет — const int32 RayTracingLODIndex = GetRayTracingLOD();
182 Возвращает &LODs[RayTracingLODIndex].RenderData->LODRenderData[RayTracingLODIndex].StaticRayTracingGeometry
```

<a id="sym-1329474"></a>

## FInstancedSkeletalMeshObject::FLOD::FLOD

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 186 · function

```
FInstancedSkeletalMeshObject::FLOD::FLOD(FSkeletalMeshRenderData * InRenderData,int32 InLOD,ERHIFeatureLevel::Type InFeatureLevel)
```

Границы Ctags · строки 186–190

```
190 Пустое тело функции.
```

<a id="sym-1329475"></a>

## FInstancedSkeletalMeshObject::FLOD::InitResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 192 · function

```
void FInstancedSkeletalMeshObject::FLOD::InitResources(const FSkelMeshComponentLODInfo * InLODInfo,ERHIFeatureLevel::Type InFeatureLevel,EType InType,EBoneTransformStorageMode InBoneTransformStorageMode)
```

Границы Ctags с фрагментами · строки 192–287

```
194 Вызывает check(RenderData)
195 Вызывает check(RenderData->LODRenderData.IsValidIndex(LODIndex))
197 Объявляет — FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
199 Объявляет — FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers VertexBuffers;
200 Записывает в VertexBuffers.StaticVertexBuffers значение &LODData.StaticVertexBuffers
201 Записывает в VertexBuffers.ColorVertexBuffer значение FSkeletalMeshObject::GetColorVertexBuffer(LODData, InLODInfo)
202 Записывает в VertexBuffers.SkinWeightVertexBuffer значение FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, InLODInfo)
203 Записывает в VertexBuffers.NumVertices значение LODData.GetNumVertices()
205 Ветка препроцессора — #if RHI_RAYTRACING
206   Объявляет — const bool bRayTracingEnabled = IsRayTracingEnabled() && RenderData->bSupportRayTracing;
207   Если (bRayTracingEnabled)
209     Вызывает RenderData->InitStaticRayTracingGeometry(LODIndex)
210     Записывает в bStaticRayTracingGeometryInitialized значение true
212   Ветка препроцессора — #else
213     Объявляет — const bool bRayTracingEnabled = false;
216 Вызывает ENQUEUE_RENDER_COMMAND(FInstancedSkeletalMeshObjectLOD_InitResources)(UE::RenderCommandPipe::SkeletalMesh, [this, &LODData, VertexBuffers, bRayTracingEnabled, InFeatureLevel, InType](FRHICommandList& RHICmdList) { if (InType == EType::GPUSkin) { TConstArrayView<FSkelMeshRenderSection> Sections = LODData.RenderSections; VertexFactories.Empty(Sections.Num()); uint32 BoneOffset = 0; const bool bHasUnifiedBoneMap = RenderData->HasUnifiedBoneMap(); for (const FSkelMeshRenderSection& Section : Sections) { FGPUBaseSkinVertexFactory* VertexFactory = nullptr; if (Section.IsValid()) { const uint32 NumBones = Section.BoneMap.Num(); const FGPUBaseSkinVertexFactory::FInitializer Initializer { .FeatureLevel = InFeatureLevel , .NumBones = NumBones , .BoneOffset = BoneOffset , .NumVertices = VertexBuffers.NumVertices , .BaseVertexIndex = Section.BaseVertexIndex }; if (VertexBuffers.SkinWeightVertexBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::DefaultBoneInfluence) { VertexFactory = new TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>(Initializer); } else { VertexFactory = new TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>(Initializer); } VertexFactory->GetShaderData().UpdatedFrameNumber = ~0u; FGPUSkinDataType Data; InitGPUSkinVertexFactoryComponents(&Data, VertexBuffers, VertexFactory); VertexFactory->SetData(RHICmdList, &Data); VertexFactory->InitResource(RHICmdList); BoneOffset += bHasUnifiedBoneMap ? 0 : Section.BoneMap.Num(); } VertexFactories.Emplace(VertexFactory); } } // Initialize LocalVertexFactory for Static mode (all rendering) and for ray tracing in other modes if (InType == EType::Static #if RHI_RAYTRACING || bRayTracingEnabled #endif ) { FPositionVertexBuffer* PositionVertexBufferPtr = &LODData.StaticVertexBuffers.PositionVertexBuffer; FStaticMeshVertexBuffer* StaticMeshVertexBufferPtr = &LODData.StaticVertexBuffers.StaticMeshVertexBuffer; FLocalVertexFactory::FDataType Data; PositionVertexBufferPtr->BindPositionVertexBuffer(&LocalVertexFactory, Data); StaticMeshVertexBufferPtr->BindTangentVertexBuffer(&LocalVertexFactory, Data); StaticMeshVertexBufferPtr->BindPackedTexCoordVertexBuffer(&LocalVertexFactory, Data); StaticMeshVertexBufferPtr->BindLightMapVertexBuffer(&LocalVertexFactory, Data, 0); LocalVertexFactory.SetData(RHICmdList, Data); LocalVertexFactory.InitResource(RHICmdList); } })
```

<a id="sym-1329476"></a>

## FInstancedSkeletalMeshObject::FLOD::InitResources::__anonf1b215ea0202

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 218 · function

```
FInstancedSkeletalMeshObject::FLOD::InitResources::__anonf1b215ea0202(FRHICommandList& RHICmdList)
```

Лямбда AST с фрагментами · строки 218–286

```
217 Захват лямбды — [this, &LODData, VertexBuffers, bRayTracingEnabled, InFeatureLevel, InType]
219 Если (InType == EType::GPUSkin)
221   Объявляет — TConstArrayView<FSkelMeshRenderSection> Sections = LODData.RenderSections;
222   Вызывает VertexFactories.Empty(Sections.Num())
223   Объявляет — uint32 BoneOffset = 0;
225   Объявляет — const bool bHasUnifiedBoneMap = RenderData->HasUnifiedBoneMap();
227   Перебор — for (const FSkelMeshRenderSection& Section : Sections)
229     Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = nullptr;
231     Если (Section.IsValid())
233       Объявляет — const uint32 NumBones = Section.BoneMap.Num();
235       Объявляет — const FGPUBaseSkinVertexFactory::FInitializer Initializer { .FeatureLevel = InFeatureLevel , .NumBones = NumBones , .BoneOffset = BoneOffset , .NumVertices = VertexBuffers.NumVertices , .BaseVertexIndex = Section.BaseVertexIndex };
244       Если (VertexBuffers.SkinWeightVertexBuffer->GetBoneInfluenceType() == GPUSkinBoneInfluenceType::DefaultBoneInfluence)
246         Записывает в VertexFactory значение new TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>(Initializer)
248       Иначе
250         Записывает в VertexFactory значение new TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>(Initializer)
253       Записывает в VertexFactory->GetShaderData().UpdatedFrameNumber значение ~0u
255       Объявляет — FGPUSkinDataType Data;
256       Вызывает InitGPUSkinVertexFactoryComponents(&Data, VertexBuffers, VertexFactory)
257       Вызывает VertexFactory->SetData(RHICmdList, &Data)
258       Вызывает VertexFactory->InitResource(RHICmdList)
260       Обновляет BoneOffset операцией += с bHasUnifiedBoneMap ? 0 : Section.BoneMap.Num()
263     Вызывает VertexFactories.Emplace(VertexFactory)
268 Если (InType == EType::Static #if RHI_RAYTRACING || bRayTracingEnabled #endif )
274   Объявляет — FPositionVertexBuffer* PositionVertexBufferPtr = &LODData.StaticVertexBuffers.PositionVertexBuffer;
275   Объявляет — FStaticMeshVertexBuffer* StaticMeshVertexBufferPtr = &LODData.StaticVertexBuffers.StaticMeshVertexBuffer;
277   Объявляет — FLocalVertexFactory::FDataType Data;
278   Вызывает PositionVertexBufferPtr->BindPositionVertexBuffer(&LocalVertexFactory, Data)
279   Вызывает StaticMeshVertexBufferPtr->BindTangentVertexBuffer(&LocalVertexFactory, Data)
280   Вызывает StaticMeshVertexBufferPtr->BindPackedTexCoordVertexBuffer(&LocalVertexFactory, Data)
281   Вызывает StaticMeshVertexBufferPtr->BindLightMapVertexBuffer(&LocalVertexFactory, Data, 0)
283   Вызывает LocalVertexFactory.SetData(RHICmdList, Data)
284   Вызывает LocalVertexFactory.InitResource(RHICmdList)
```

<a id="sym-1329477"></a>

## FInstancedSkeletalMeshObject::FLOD::ReleaseResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 289 · function

```
void FInstancedSkeletalMeshObject::FLOD::ReleaseResources()
```

Границы Ctags · строки 289–313

```
291 Вызывает check(RenderData)
293 Вызывает ENQUEUE_RENDER_COMMAND(FInstancedSkeletalMeshObjectLOD_ReleaseResources)(UE::RenderCommandPipe::SkeletalMesh, [this](FRHICommandList& RHICmdList) { for (auto& VertexFactory : VertexFactories) { if (VertexFactory) { VertexFactory->ReleaseResource(); } } LocalVertexFactory.ReleaseResource(); })
307 Ветка препроцессора — #if RHI_RAYTRACING
308   Если (bStaticRayTracingGeometryInitialized)
310     Вызывает RenderData->ReleaseStaticRayTracingGeometry(LODIndex)
```

<a id="sym-1329478"></a>

## FInstancedSkeletalMeshObject::FLOD::ReleaseResources::__anonf1b215ea0302

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 295 · function

```
FInstancedSkeletalMeshObject::FLOD::ReleaseResources::__anonf1b215ea0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 295–305

```
294 Захват лямбды — [this]
296 Перебор — for (auto& VertexFactory : VertexFactories)
298   Если (VertexFactory)
300     Вызывает VertexFactory->ReleaseResource()
304 Вызывает LocalVertexFactory.ReleaseResource()
```

<a id="sym-1329479"></a>

## FInstancedSkeletalMeshUpdatePacket::Add

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 320 · function

```
void FInstancedSkeletalMeshUpdatePacket::Add(FInstancedSkeletalMeshObject * MeshObject,FInstancedSkeletalMeshObject::FDynamicData * MeshDynamicData)
```

AST · строки 320–324

```
322 Вызывает FInstancedSkeletalMeshObject::FDynamicData::Release(MeshObject->DynamicData)
323 Записывает в MeshObject->DynamicData значение MeshDynamicData
```

<a id="sym-1329480"></a>

## FInstancedSkeletalMeshUpdatePacket::Free

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 326 · function

```
void FInstancedSkeletalMeshUpdatePacket::Free(FInstancedSkeletalMeshObject::FDynamicData * MeshDynamicData)
```

Передаёт управление FInstancedSkeletalMeshObject::FDynamicData::Release с аргументами MeshDynamicData. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает FInstancedSkeletalMeshObject::FDynamicData::Release(MeshDynamicData)
```

<a id="sym-1329481"></a>

## REGISTER_SKELETAL_MESH_UPDATE_BACKEND

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.cpp, строка 332 · prototype

```
REGISTER_SKELETAL_MESH_UPDATE_BACKEND(FInstancedSkeletalMeshUpdatePacket)
```

[Одноимённые определения макроса](macros.md#macro-1723)

<a id="sym-1329482"></a>

## FInstancedSkeletalMeshObject::FInstancedSkeletalMeshObject

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 23 · prototype

```
FInstancedSkeletalMeshObject::FInstancedSkeletalMeshObject(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel,EType Type)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329462)

<a id="sym-1329483"></a>

## FInstancedSkeletalMeshObject::~FInstancedSkeletalMeshObject

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 29 · prototype

```
FInstancedSkeletalMeshObject::~FInstancedSkeletalMeshObject()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329463)

<a id="sym-1329484"></a>

## FInstancedSkeletalMeshObject::InitResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 31 · prototype

```
void FInstancedSkeletalMeshObject::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329464)

<a id="sym-1329485"></a>

## FInstancedSkeletalMeshObject::ReleaseResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 32 · prototype

```
void FInstancedSkeletalMeshObject::ReleaseResources()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329465)

<a id="sym-1329486"></a>

## FInstancedSkeletalMeshObject::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 33 · function

```
TArray<FTransform> * FInstancedSkeletalMeshObject::GetComponentSpaceTransforms() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-1329487"></a>

## FInstancedSkeletalMeshObject::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 34 · function

```
TConstArrayView<FMatrix44f> FInstancedSkeletalMeshObject::GetReferenceToLocalMatrices() const
```

AST · строки 34–34

```
34 Возвращает {}
```

<a id="sym-1329488"></a>

## FInstancedSkeletalMeshObject::GetPrevReferenceToLocalMatrices

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 35 · function

```
TConstArrayView<FMatrix44f> FInstancedSkeletalMeshObject::GetPrevReferenceToLocalMatrices() const
```

AST · строки 35–35

```
35 Возвращает {}
```

<a id="sym-1329489"></a>

## FInstancedSkeletalMeshObject::CreateSceneExtensionProxy

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 36 · prototype

```
FSkinningSceneExtensionProxy * FInstancedSkeletalMeshObject::CreateSceneExtensionProxy(const USkinnedAsset * InSkinnedAsset,bool bAllowScaling) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329467)

<a id="sym-1329490"></a>

## FInstancedSkeletalMeshObject::UpdateSceneExtensionHeader

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 37 · prototype

```
void FInstancedSkeletalMeshObject::UpdateSceneExtensionHeader(FRHICommandListBase & RHICmdList,const FSkinningHeader & SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329468)

<a id="sym-1329491"></a>

## FInstancedSkeletalMeshObject::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 38 · function

```
void FInstancedSkeletalMeshObject::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1329492"></a>

## FInstancedSkeletalMeshObject::GetSkinVertexFactory

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 40 · prototype

```
const FVertexFactory * FInstancedSkeletalMeshObject::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329471)

<a id="sym-1329493"></a>

## FInstancedSkeletalMeshObject::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 41 · prototype

```
const FVertexFactory * FInstancedSkeletalMeshObject::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329472)

<a id="sym-1329494"></a>

## FInstancedSkeletalMeshObject::GetResourceSizeEx

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 43 · prototype

```
void FInstancedSkeletalMeshObject::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329470)

<a id="sym-1329495"></a>

## FInstancedSkeletalMeshObject::IsNaniteMesh

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 45 · function

```
bool FInstancedSkeletalMeshObject::IsNaniteMesh() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Nanite.

AST · строки 45–45

```
45 Возвращает Type == EType::Nanite
```

<a id="sym-1329496"></a>

## FInstancedSkeletalMeshObject::IsGPUSkinMesh

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 46 · function

```
bool FInstancedSkeletalMeshObject::IsGPUSkinMesh() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::GPUSkin.

AST · строки 46–46

```
46 Возвращает Type == EType::GPUSkin
```

<a id="sym-1329497"></a>

## FInstancedSkeletalMeshObject::GetStaticRayTracingGeometry

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 50 · prototype

```
const FRayTracingGeometry * FInstancedSkeletalMeshObject::GetStaticRayTracingGeometry() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329473)

Комментарий исходника

```
TODO: Support skinning in ray tracing (currently representing with static geometry)
```

<a id="sym-1329498"></a>

## FInstancedSkeletalMeshObject::Update

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 53 · prototype

```
void FInstancedSkeletalMeshObject::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329466)

<a id="sym-1329499"></a>

## FInstancedSkeletalMeshObject::GetLOD

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 63 · function

```
int32 FInstancedSkeletalMeshObject::GetLOD() const
```

Выбирает возвращаемое выражение по условию DynamicData. При истинном условии вычисляется DynamicData->LODIndex, при ложном — 0.

AST · строки 63–66

```
65 Возвращает DynamicData ? DynamicData->LODIndex : 0
```

<a id="sym-1329500"></a>

## FInstancedSkeletalMeshObject::HaveValidDynamicData

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 68 · function

```
bool FInstancedSkeletalMeshObject::HaveValidDynamicData() const
```

Результат определяет оператор != для левого операнда DynamicData и правого операнда nullptr.

AST · строки 68–71

```
70 Возвращает DynamicData != nullptr
```

<a id="sym-1329501"></a>

## FInstancedSkeletalMeshObject::GetNaniteMaterials

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 73 · function

```
const Nanite::FMaterialAudit * FInstancedSkeletalMeshObject::GetNaniteMaterials() const
```

Возвращает результат NaniteMaterials.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает NaniteMaterials.Get()
```

<a id="sym-1329502"></a>

## FInstancedSkeletalMeshObject::GetType

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 75 · function

```
EType FInstancedSkeletalMeshObject::GetType() const
```

AST · строки 75–78

```
77 Возвращает Type
```

<a id="sym-1329503"></a>

## FInstancedSkeletalMeshObject::FLOD::FLOD

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 93 · prototype

```
FInstancedSkeletalMeshObject::FLOD::FLOD(FSkeletalMeshRenderData * InRenderData,int32 InLOD,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329474)

<a id="sym-1329504"></a>

## FInstancedSkeletalMeshObject::FLOD::InitResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 95 · prototype

```
void FInstancedSkeletalMeshObject::FLOD::InitResources(const FSkelMeshComponentLODInfo * InLODInfo,ERHIFeatureLevel::Type InFeatureLevel,EType Type,EBoneTransformStorageMode InBoneTransformStorageMode)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329475)

<a id="sym-1329505"></a>

## FInstancedSkeletalMeshObject::FLOD::ReleaseResources

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 96 · prototype

```
void FInstancedSkeletalMeshObject::FLOD::ReleaseResources()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329477)

<a id="sym-1329506"></a>

## FInstancedSkeletalMeshObject::FLOD::GetResourceSizeEx

Source/Runtime/Engine/Private/InstancedSkeletalMeshObject.h, строка 98 · function

```
void FInstancedSkeletalMeshObject::FLOD::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 98–101

```
100 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(VertexFactories.GetAllocatedSize())
```

<a id="sym-1329507"></a>

## FInstancedSkinnedMeshData::FInstancedSkinnedMeshData

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.cpp, строка 8 · function

```
FInstancedSkinnedMeshData::FInstancedSkinnedMeshData(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc)
```

AST · строки 8–15

```
10 Записывает в InstanceMinDrawDistance значение InMeshDesc.InstanceMinDrawDistance
11 Записывает в InstanceStartCullDistance значение InMeshDesc.InstanceStartCullDistance
12 Записывает в InstanceEndCullDistance значение InMeshDesc.InstanceEndCullDistance
13 Записывает в InstanceDataSceneProxy значение InMeshDesc.InstanceDataSceneProxy
14 Записывает в AnimationMinScreenSize значение InMeshDesc.AnimationMinScreenSize
```

<a id="sym-1329508"></a>

## FInstancedSkinnedMeshData::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.cpp, строка 17 · function

```
bool FInstancedSkinnedMeshData::GetInstanceDrawDistanceMinMax(FVector2f & OutCullRange) const
```

AST · строки 17–29

```
19 Если (InstanceEndCullDistance > 0)
21   Записывает в OutCullRange значение FVector2f(float(InstanceMinDrawDistance), float(InstanceEndCullDistance))
22   Возвращает true
24 Иначе
26   Записывает в OutCullRange значение FVector2f(0.0f)
27   Возвращает false
```

<a id="sym-1329509"></a>

## FInstancedSkinnedMeshData::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.cpp, строка 31 · function

```
void FInstancedSkinnedMeshData::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

AST · строки 31–35

```
33 Записывает в InstanceStartCullDistance значение StartCullDistance
34 Записывает в InstanceEndCullDistance значение EndCullDistance
```

<a id="sym-1329510"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::FNaniteInstancedSkinnedMeshSceneProxy

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.cpp, строка 37 · function

```
FNaniteInstancedSkinnedMeshSceneProxy::FNaniteInstancedSkinnedMeshSceneProxy(const Nanite::FMaterialAudit & MaterialAudit,const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData)
```

AST · строки 37–60

```
38 Инициализирует — : Super(MaterialAudit, InMeshDesc, InRenderData, false /* bAllowScale */) , Data(InMeshDesc)
41 Ветка препроцессора — #if WITH_EDITOR
42   Объявляет — const bool bSupportInstancePicking = HasPerInstanceHitProxies() && SMInstanceElementDataUtil::SMInstanceElementsEnabled();
43   Записывает в HitProxyMode значение bSupportInstancePicking ? EHitProxyMode::PerInstance : EHitProxyMode::MaterialSection
45   Если (HitProxyMode == EHitProxyMode::PerInstance)
47     Если (InMeshDesc.SelectedInstances.Find(true) != INDEX_NONE)
49       Записывает в bHasSelectedInstances значение true
50       Вызывает SetSelection_GameThread(true)
55 Записывает в bAlwaysHasVelocity значение true
56 Записывает в bInstancedSkinnedMesh значение true
57 Записывает в bDynamicRayTracingGeometry значение false
59 Вызывает SetupInstanceSceneDataBuffers(Data.InstanceDataSceneProxy->GeInstanceSceneDataBuffers())
```

<a id="sym-1329511"></a>

## FInstancedSkinnedMeshSceneProxy::FInstancedSkinnedMeshSceneProxy

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.cpp, строка 62 · function

```
FInstancedSkinnedMeshSceneProxy::FInstancedSkinnedMeshSceneProxy(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData)
```

AST · строки 62–79

```
63 Инициализирует — : Super(InMeshDesc, InRenderData) , Data(InMeshDesc)
66 Ветка препроцессора — #if WITH_EDITOR
67   Если (InMeshDesc.SelectedInstances.Find(true) != INDEX_NONE)
69     Записывает в bHasSelectedInstances значение true
70     Вызывает SetSelection_GameThread(true)
74 Записывает в bAlwaysHasVelocity значение true
75 Записывает в bInstancedSkinnedMesh значение true
76 Записывает в bUseGpuLodSelection значение NumLODs > 1 && InMeshDesc.bUseGpuLodSelection && (InMeshDesc.bRenderStatic || InRenderData->HasUnifiedBoneMap())
78 Вызывает SetupInstanceSceneDataBuffers(Data.InstanceDataSceneProxy->GeInstanceSceneDataBuffers())
```

<a id="sym-1329512"></a>

## FInstancedSkinnedMeshData::FInstancedSkinnedMeshData

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 12 · prototype

```
FInstancedSkinnedMeshData::FInstancedSkinnedMeshData(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329507)

<a id="sym-1329513"></a>

## FInstancedSkinnedMeshData::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 14 · prototype

```
bool FInstancedSkinnedMeshData::GetInstanceDrawDistanceMinMax(FVector2f & OutCullRange) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329508)

<a id="sym-1329514"></a>

## FInstancedSkinnedMeshData::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 16 · prototype

```
void FInstancedSkinnedMeshData::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329509)

<a id="sym-1329515"></a>

## FInstancedSkinnedMeshData::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 18 · function

```
FInstanceDataUpdateTaskInfo * FInstancedSkinnedMeshData::GetInstanceDataUpdateTaskInfo() const
```

AST · строки 18–21

```
20 Возвращает InstanceDataSceneProxy ? InstanceDataSceneProxy->GetUpdateTaskInfo() : nullptr
```

<a id="sym-1329516"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::FNaniteInstancedSkinnedMeshSceneProxy

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 35 · function

```
FNaniteInstancedSkinnedMeshSceneProxy::FNaniteInstancedSkinnedMeshSceneProxy(const Nanite::FMaterialAudit & MaterialAudit,UInstancedSkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData)
```

AST · строки 35–37

```
36 Инициализирует — : FNaniteInstancedSkinnedMeshSceneProxy(MaterialAudit, FInstancedSkinnedMeshSceneProxyDesc(InComponent), InRenderData)
37 Пустое тело функции.
```

<a id="sym-1329517"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::FNaniteInstancedSkinnedMeshSceneProxy

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 39 · prototype

```
FNaniteInstancedSkinnedMeshSceneProxy::FNaniteInstancedSkinnedMeshSceneProxy(const Nanite::FMaterialAudit & MaterialAudit,const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329510)

<a id="sym-1329518"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 42 · function

```
ERayTracingPrimitiveFlags FNaniteInstancedSkinnedMeshSceneProxy::GetRayTracingPrimitiveFlags()
```

AST · строки 42–52

```
44 Объявляет — static const auto RayTracingInstancedSkeletalMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.InstancedSkeletalMeshes"));
46 Если (RayTracingInstancedSkeletalMeshesCVar && RayTracingInstancedSkeletalMeshesCVar->GetValueOnRenderThread() <= 0)
48   Возвращает ERayTracingPrimitiveFlags::Exclude
51 Возвращает Super::GetRayTracingPrimitiveFlags()
```

<a id="sym-1329519"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 55 · function

```
bool FNaniteInstancedSkinnedMeshSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutCullRange) const
```

Возвращает результат Data.GetInstanceDrawDistanceMinMax с аргументами OutCullRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Data.GetInstanceDrawDistanceMinMax(OutCullRange)
```

<a id="sym-1329520"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 60 · function

```
void FNaniteInstancedSkinnedMeshSceneProxy::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

Передаёт управление Data.SetInstanceCullDistance_RenderThread с аргументами StartCullDistance, EndCullDistance. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Data.SetInstanceCullDistance_RenderThread(StartCullDistance, EndCullDistance)
```

<a id="sym-1329521"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 65 · function

```
FInstanceDataUpdateTaskInfo * FNaniteInstancedSkinnedMeshSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

Возвращает результат Data.GetInstanceDataUpdateTaskInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Data.GetInstanceDataUpdateTaskInfo()
```

<a id="sym-1329522"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 71 · function

```
SIZE_T FNaniteInstancedSkinnedMeshSceneProxy::GetTypeHash() const
```

AST · строки 71–75

```
73 Объявляет — static size_t UniquePointer;
74 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1329523"></a>

## FNaniteInstancedSkinnedMeshSceneProxy::GetAnimationMinScreenSize

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 77 · function

```
float FNaniteInstancedSkinnedMeshSceneProxy::GetAnimationMinScreenSize() const
```

AST · строки 77–80

```
79 Возвращает Data.AnimationMinScreenSize
```

<a id="sym-1329524"></a>

## FInstancedSkinnedMeshSceneProxy::FInstancedSkinnedMeshSceneProxy

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 91 · prototype

```
FInstancedSkinnedMeshSceneProxy::FInstancedSkinnedMeshSceneProxy(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329511)

<a id="sym-1329525"></a>

## FInstancedSkinnedMeshSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 94 · function

```
ERayTracingPrimitiveFlags FInstancedSkinnedMeshSceneProxy::GetRayTracingPrimitiveFlags()
```

AST · строки 94–104

```
96 Объявляет — static const auto RayTracingInstancedSkeletalMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.InstancedSkeletalMeshes"));
98 Если (RayTracingInstancedSkeletalMeshesCVar && RayTracingInstancedSkeletalMeshesCVar->GetValueOnRenderThread() <= 0)
100   Возвращает ERayTracingPrimitiveFlags::Exclude
103 Возвращает Super::GetRayTracingPrimitiveFlags()
```

<a id="sym-1329526"></a>

## FInstancedSkinnedMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 106 · function

```
void FInstancedSkinnedMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1329527"></a>

## FInstancedSkinnedMeshSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 111 · function

```
bool FInstancedSkinnedMeshSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutCullRange) const
```

Возвращает результат Data.GetInstanceDrawDistanceMinMax с аргументами OutCullRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Data.GetInstanceDrawDistanceMinMax(OutCullRange)
```

<a id="sym-1329528"></a>

## FInstancedSkinnedMeshSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 116 · function

```
void FInstancedSkinnedMeshSceneProxy::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

Передаёт управление Data.SetInstanceCullDistance_RenderThread с аргументами StartCullDistance, EndCullDistance. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Data.SetInstanceCullDistance_RenderThread(StartCullDistance, EndCullDistance)
```

<a id="sym-1329529"></a>

## FInstancedSkinnedMeshSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 121 · function

```
FInstanceDataUpdateTaskInfo * FInstancedSkinnedMeshSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

Возвращает результат Data.GetInstanceDataUpdateTaskInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Data.GetInstanceDataUpdateTaskInfo()
```

<a id="sym-1329530"></a>

## FInstancedSkinnedMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 127 · function

```
SIZE_T FInstancedSkinnedMeshSceneProxy::GetTypeHash() const
```

AST · строки 127–131

```
129 Объявляет — static size_t UniquePointer;
130 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1329531"></a>

## FInstancedSkinnedMeshSceneProxy::GetAnimationMinScreenSize

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 133 · function

```
float FInstancedSkinnedMeshSceneProxy::GetAnimationMinScreenSize() const
```

AST · строки 133–136

```
135 Возвращает Data.AnimationMinScreenSize
```

<a id="sym-1329532"></a>

## FInstancedSkinnedMeshSceneProxy::GetGpuLodInstanceRadius

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 138 · function

```
float FInstancedSkinnedMeshSceneProxy::GetGpuLodInstanceRadius() const
```

AST · строки 138–143

```
142 Возвращает bUseGpuLodSelection ? PreSkinnedLocalBounds.BoxExtent.Length() : 0.0f
```

<a id="sym-1329533"></a>

## FInstancedSkinnedMeshSceneProxy::GetCurrentFirstLODIdx_RenderThread

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 145 · function

```
uint8 FInstancedSkinnedMeshSceneProxy::GetCurrentFirstLODIdx_RenderThread() const
```

Возвращает результат GetCurrentFirstLODIdx_Internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает GetCurrentFirstLODIdx_Internal()
```

<a id="sym-1329534"></a>

## FInstancedSkinnedMeshSceneProxy::GetDesiredLODLevel_RenderThread

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxy.h, строка 150 · function

```
FDesiredLODLevel FInstancedSkinnedMeshSceneProxy::GetDesiredLODLevel_RenderThread(const FSceneView * View) const
```

AST · строки 150–160

```
152 Если (bUseGpuLodSelection)
154   Возвращает FDesiredLODLevel::CreateFirst(GetCurrentFirstLODIdx_Internal())
156 Иначе
158   Возвращает Super::GetDesiredLODLevel_RenderThread(View)
```

<a id="sym-1329535"></a>

## FInstancedSkinnedMeshSceneProxyDesc::CreateMeshObject

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxyDesc.cpp, строка 10 · function

```
FSkeletalMeshObject * FInstancedSkinnedMeshSceneProxyDesc::CreateMeshObject(const FInstancedSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 10–25

```
12 Если (InMeshDesc.ShouldNaniteSkin())
14   Возвращает new FInstancedSkeletalMeshObject(InMeshDesc, InRenderData, InFeatureLevel, FInstancedSkeletalMeshObject::EType::Nanite)
16 Иначе
16   Если (InMeshDesc.bRenderStatic)
18     Возвращает new FInstancedSkeletalMeshObject(InMeshDesc, InRenderData, InFeatureLevel, FInstancedSkeletalMeshObject::EType::Static)
20   Иначе
20     Если (!InMeshDesc.ShouldCPUSkin() && IsGPUSkinSceneExtensionEnabled())
22       Возвращает new FInstancedSkeletalMeshObject(InMeshDesc, InRenderData, InFeatureLevel, FInstancedSkeletalMeshObject::EType::GPUSkin)
24 Возвращает nullptr
```

<a id="sym-1329536"></a>

## FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxyDesc.cpp, строка 27 · function

```
FPrimitiveSceneProxy * FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy(const FInstancedSkinnedMeshSceneProxyDesc & Desc,bool bHideSkin,bool bShouldNaniteSkin,bool bIsEnabled)
```

AST · строки 27–63

```
29 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
30 Объявляет — FPrimitiveSceneProxy* Result = nullptr;
31 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = Desc.GetSkinnedAsset()->GetResourceForRendering();
33 Объявляет — FSkeletalMeshObject* MeshObject = Desc.MeshObject;
36 Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.IsValidIndex(Desc.PredictedLODLevel) && !bHideSkin && MeshObject)
41   Если (bIsEnabled)
43     Если (bShouldNaniteSkin)
45       Объявляет — Nanite::FMaterialAudit NaniteMaterials{};
46       Объявляет — const bool bSetMaterialUsageFlags = true;
47       Вызывает Nanite::FNaniteResourcesHelper::AuditMaterials(&Desc, NaniteMaterials, bSetMaterialUsageFlags)
48       Записывает в Result значение ::new FNaniteInstancedSkinnedMeshSceneProxy(NaniteMaterials, Desc, SkelMeshRenderData)
50     Иначе
50       Если (!MeshObject->IsNaniteMesh())
52         Записывает в Result значение ::new FInstancedSkinnedMeshSceneProxy(Desc, SkelMeshRenderData)
56   Если (Result == nullptr)
58     Записывает в Result значение FSkinnedMeshSceneProxyDesc::CreateSceneProxy(Desc, bHideSkin)
62 Возвращает Result
```

<a id="sym-1329537"></a>

## FInstancedSkinnedMeshSceneProxyDesc::FInstancedSkinnedMeshSceneProxyDesc

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxyDesc.cpp, строка 65 · function

```
FInstancedSkinnedMeshSceneProxyDesc::FInstancedSkinnedMeshSceneProxyDesc(const UInstancedSkinnedMeshComponent * InComponent)
```

Передаёт управление InitializeFromInstancedSkinnedMeshComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает InitializeFromInstancedSkinnedMeshComponent(InComponent)
```

<a id="sym-1329538"></a>

## FInstancedSkinnedMeshSceneProxyDesc::InitializeFromInstancedSkinnedMeshComponent

Source/Runtime/Engine/Private/InstancedSkinnedMeshSceneProxyDesc.cpp, строка 70 · function

```
void FInstancedSkinnedMeshSceneProxyDesc::InitializeFromInstancedSkinnedMeshComponent(const UInstancedSkinnedMeshComponent * InComponent)
```

AST · строки 70–90

```
72 Вызывает InitializeFromSkinnedMeshComponent(InComponent)
74 Записывает в TransformProvider значение InComponent->TransformProvider
76 Записывает в AnimationMinScreenSize значение InComponent->AnimationMinScreenSize
77 Записывает в InstanceMinDrawDistance значение InComponent->InstanceMinDrawDistance
78 Записывает в InstanceStartCullDistance значение InComponent->InstanceStartCullDistance
79 Записывает в InstanceEndCullDistance значение InComponent->InstanceEndCullDistance
80 Ветка препроцессора — #if WITH_EDITOR
81   Записывает в SelectedInstances значение InComponent->SelectedInstances
84 Записывает в bAllowAlwaysVisible значение true
86 Записывает в InstanceDataSceneProxy значение InComponent->GetInstanceDataSceneProxy()
88 Записывает в bUseGpuLodSelection значение InComponent->bUseGpuLodSelection
89 Записывает в bForceAnimateSockets значение InComponent->bForceAnimateSockets
```

<a id="sym-1329539"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 77 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FInstancedStaticMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1329540"></a>

## IMPLEMENT_HIT_PROXY

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 84 · prototype

```
IMPLEMENT_HIT_PROXY(HInstancedStaticMeshInstance,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1329541"></a>

## __anon1719e4660102

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 93 · function

```
__anon1719e4660102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1329542"></a>

## __anon1719e4660202

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 165 · function

```
__anon1719e4660202()
```

Лямбда AST · строки 165–184

```
164 Захват лямбды — []
166 Объявляет — static int32 CachedValue = CVarRayTracingInstancesEvaluateWPO.GetValueOnGameThread();
168 Объявляет — int32 Value = CVarRayTracingInstancesEvaluateWPO.GetValueOnGameThread();
170 Если (CachedValue != Value)
172   Записывает в CachedValue значение Value
176   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { // Easiest way to update all static scene proxies is to recreate them FlushRenderingCommands(); FGlobalComponentReregisterContext ReregisterContext; }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1329543"></a>

## __anon1719e4660202::__anon1719e4660302

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 177 · function

```
__anon1719e4660202::__anon1719e4660302()
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — []
179 Вызывает FlushRenderingCommands()
180 Объявляет — FGlobalComponentReregisterContext ReregisterContext;
```

<a id="sym-1329544"></a>

## FISMExecHelper::Exec_Runtime

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 228 · function

```
bool FISMExecHelper::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 228–330

```
230 Если (FParse::Command(&Cmd, TEXT("LIST ISM PHYSICS")))
232   Вызывает Ar.Logf(TEXT("----- BEGIN ISM PHYSICS LISTING -------------------------"))
233   Вызывает Ar.Logf(TEXT("Component Name, Component Class Name, Mesh Name, Num Bodies, Num Shapes"))
235   Объявляет — int32 BodiesTotal = 0;
236   Объявляет — int32 ShapesTotal = 0;
237   Цикл — for(TObjectIterator<UInstancedStaticMeshComponent> It; It; ++It)
239     Объявляет — UInstancedStaticMeshComponent* ISMComponent = *It;
240     Объявляет — const UWorld* ComponentWorld = ISMComponent->GetWorld();
241     Если (ComponentWorld!=InWorld || !ComponentWorld || !ComponentWorld->IsGameWorld())
243       Переходит к следующей итерации — continue;
246     Объявляет — const FString ComponentName = ISMComponent->GetPathName(ISMComponent->GetOwner()->GetOuter());
248     Если (ISMComponent->ShouldCreatePhysicsState())
250       Объявляет — const TArray<FBodyInstance*>& Bodies = ISMComponent->GetInstanceBodies();
251       Если (Bodies.Num() == 0)
253         Переходит к следующей итерации — continue;
256       Объявляет — int32 NumValidInstanceBodies = 0;
257       Объявляет — int32 NumInstanceShapes = 0;
258       Объявляет — TArray<FPhysicsShapeHandle> Shapes;
259       Перебор — for(const FBodyInstance* Body : Bodies)
261         Если (!Body)
263           Переходит к следующей итерации — continue;
265         Операция — ++NumValidInstanceBodies
267         Вызывает FPhysicsCommand::ExecuteRead(Body->GetPhysicsActor(), [&Body, &Shapes, &NumInstanceShapes](const FPhysicsActorHandle& Actor) { Shapes.Reset(); Body->GetAllShapes_AssumesLocked(Shapes); NumInstanceShapes += Shapes.Num(); })
276       Объявляет — UStaticMesh* Mesh = ISMComponent->GetStaticMesh();
278       Вызывает Ar.Logf(TEXT("%s, %s, %s, %d, %d"), *ComponentName, *ISMComponent->GetClass()->GetName(), Mesh ? *Mesh->GetPathName() : TEXT("None"), NumValidInstanceBodies, NumInstanceShapes)
285       Обновляет BodiesTotal операцией += с NumValidInstanceBodies
286       Обновляет ShapesTotal операцией += с NumInstanceShapes
289   Вызывает Ar.Logf(TEXT("\nTotal Bodies, Total Shapes\n%d, %d"), BodiesTotal, ShapesTotal)
290   Вызывает Ar.Logf(TEXT("----- END ISM PHYSICS LISTING ---------------------------"))
292   Возвращает true
294 Иначе
294   Если (FParse::Command(&Cmd, TEXT("LIST ISM")))
296     Если (InWorld == nullptr)
298       Возвращает true
300     Вызывает Ar.Logf(TEXT("Name, Num Instances, Has Previous Transform, Num Custom Floats, Has Random, Has Custom Data, Has Dynamic Data, Has LMSMUVBias, Has LocalBounds, Has Instance Hiearchy Offset"))
301     Объявляет — ERHIFeatureLevel::Type FeatureLevel = InWorld->GetFeatureLevel();
302     Цикл — for (TObjectIterator<UInstancedStaticMeshComponent> It; It; ++It)
304       Объявляет — UInstancedStaticMeshComponent* ISMComponent = *It;
305       Объявляет — const UWorld* ComponentWorld = ISMComponent->GetWorld();
306       Если (ComponentWorld != InWorld || !ComponentWorld || !ComponentWorld->IsGameWorld())
308         Переходит к следующей итерации — continue;
311       Объявляет — UStaticMesh* Mesh = ISMComponent->GetStaticMesh();
312       Объявляет — FPrimitiveMaterialPropertyDescriptor MatDesc = ISMComponent->GetUsedMaterialPropertyDesc(GetFeatureLevelShaderPlatform_Checked(FeatureLevel));
313       Объявляет — FInstanceDataFlags Flags = ISMComponent->MakeInstanceDataFlags(MatDesc.bAnyMaterialHasPerInstanceRandom, MatDesc.bAnyMaterialHasPerInstanceCustomData);
315       Вызывает Ar.Logf(TEXT("%s, %d, %d, %d, %d, %d, %d, %d, %d, %d"), Mesh ? *Mesh->GetFullName() : TEXT(""), ISMComponent->GetInstanceCount(), ISMComponent->PerInstancePrevTransform.Num() > 0, ISMComponent->NumCustomDataFloats, Flags.bHasPerInstanceRandom, Flags.bHasPerInstanceCustomData, Flags.bHasPerInstanceDynamicData, Flags.bHasPerInstanceLMSMUVBias, Flags.bHasPerInstanceLocalBounds, Flags.bHasPerInstanceHierarchyOffset)
327     Возвращает true
329 Возвращает false
```

<a id="sym-1329545"></a>

## FISMExecHelper::Exec_Runtime::__anon1719e4660402

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 268 · function

```
FISMExecHelper::Exec_Runtime::__anon1719e4660402(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 268–273

```
267 Захват лямбды — [&Body, &Shapes, &NumInstanceShapes]
269 Вызывает Shapes.Reset()
270 Вызывает Body->GetAllShapes_AssumesLocked(Shapes)
272 Обновляет NumInstanceShapes операцией += с Shapes.Num()
```

<a id="sym-1329546"></a>

## FDummyFloatBuffer::InitRHI

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 337 · function

```
void FDummyFloatBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 337–356

```
340 Объявляет — const int32 NumFloats = 4;
342 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("DummyFloatBuffer"), sizeof(float) * NumFloats) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .DetermineInitialState() .SetInitActionZeroData();
348 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
351 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-1329547"></a>

## HInstancedStaticMeshInstance::AddReferencedObjects

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 364 · function

```
void HInstancedStaticMeshInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает Collector.AddReferencedObject(Component)
```

<a id="sym-1329548"></a>

## HInstancedStaticMeshInstance::GetElementHandle

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 369 · function

```
FTypedElementHandle HInstancedStaticMeshInstance::GetElementHandle() const
```

AST · строки 369–389

```
371 Ветка препроцессора — #if WITH_EDITOR
372   Если (Component)
374     Если (CVarEnableViewportSMInstanceSelection.GetValueOnAnyThread() != 0)
378       Если (FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(Component, InstanceIndex))
380         Возвращает ElementHandle
385     Возвращает UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component)
388 Возвращает FTypedElementHandle()
```

<a id="sym-1329549"></a>

## HInstancedStaticMeshInstance::GetMouseCursor

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 391 · function

```
EMouseCursor::Type HInstancedStaticMeshInstance::GetMouseCursor()
```

AST · строки 391–394

```
393 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1329550"></a>

## FStaticMeshInstanceBuffer::FStaticMeshInstanceBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 396 · function

```
FStaticMeshInstanceBuffer::FStaticMeshInstanceBuffer(ERHIFeatureLevel::Type InFeatureLevel,bool InRequireCPUAccess)
```

AST · строки 396–401

```
397 Инициализирует — : FRenderResource(InFeatureLevel) , RequireCPUAccess(InRequireCPUAccess) , bFlushToGPUPending(false)
400 Пустое тело функции.
```

<a id="sym-1329551"></a>

## FStaticMeshInstanceBuffer::~FStaticMeshInstanceBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 403 · function

```
FStaticMeshInstanceBuffer::~FStaticMeshInstanceBuffer()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает CleanUp()
```

<a id="sym-1329552"></a>

## FStaticMeshInstanceBuffer::CleanUp

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 409 · function

```
void FStaticMeshInstanceBuffer::CleanUp()
```

Передаёт управление InstanceData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает InstanceData.Reset()
```

<a id="sym-1329553"></a>

## FStaticMeshInstanceBuffer::InitFromPreallocatedData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 414 · function

```
void FStaticMeshInstanceBuffer::InitFromPreallocatedData(FStaticMeshInstanceData & Other)
```

AST · строки 414–421

```
416 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FStaticMeshInstanceBuffer_InitFromPreallocatedData)
418 Записывает в InstanceData значение MakeShared<FStaticMeshInstanceData, ESPMode::ThreadSafe>()
419 Вызывает Swap(Other, *InstanceData.Get())
420 Вызывает InstanceData->SetAllowCPUAccess(RequireCPUAccess)
```

<a id="sym-1329554"></a>

## FStaticMeshInstanceBuffer::operator =

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 426 · function

```
void FStaticMeshInstanceBuffer::operator =(const FStaticMeshInstanceBuffer & Other)
```

AST · строки 426–429

```
428 Вызывает checkf(0, TEXT("Unexpected assignment call"))
```

<a id="sym-1329555"></a>

## FStaticMeshInstanceBuffer::InitRHI

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 431 · function

```
void FStaticMeshInstanceBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 431–464

```
433 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStaticMeshInstanceBuffer::InitRHI")
435 Вызывает check(InstanceData)
436 Если (InstanceData->GetNumInstances() > 0)
438   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FStaticMeshInstanceBuffer_InitRHI)
439   Вызывает SCOPED_LOADTIMER(FStaticMeshInstanceBuffer_InitRHI)
441   Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
442   Объявляет — auto AccessFlags = BUF_Static;
443   Вызывает CreateVertexBuffer(RHICmdList, InstanceData->GetOriginResourceArray(), AccessFlags | BUF_ShaderResource, 16, PF_A32B32G32R32F, InstanceOriginBuffer.VertexBufferRHI, InstanceOriginSRV)
444   Вызывает CreateVertexBuffer(RHICmdList, InstanceData->GetTransformResourceArray(), AccessFlags | BUF_ShaderResource, InstanceData->GetTranslationUsesHalfs() ? 8 : 16, InstanceData->GetTranslationUsesHalfs() ? PF_FloatRGBA : PF_A32B32G32R32F, InstanceTransformBuffer.VertexBufferRHI, InstanceTransformSRV)
445   Вызывает CreateVertexBuffer(RHICmdList, InstanceData->GetLightMapResourceArray(), AccessFlags | BUF_ShaderResource, 8, PF_R16G16B16A16_SNORM, InstanceLightmapBuffer.VertexBufferRHI, InstanceLightmapSRV)
446   Если (InstanceData->GetNumCustomDataFloats() > 0)
448     Вызывает CreateVertexBuffer(RHICmdList, InstanceData->GetCustomDataResourceArray(), AccessFlags | BUF_ShaderResource, 4, PF_R32_FLOAT, InstanceCustomDataBuffer.VertexBufferRHI, InstanceCustomDataSRV)
450     Если (InstanceCustomDataSRV == nullptr)
452       Записывает в InstanceCustomDataSRV значение RHICmdList.CreateShaderResourceView( InstanceCustomDataBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
459   Иначе
461     Записывает в InstanceCustomDataSRV значение GDummyFloatBuffer.ShaderResourceViewRHI
```

<a id="sym-1329556"></a>

## FStaticMeshInstanceBuffer::ReleaseRHI

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 466 · function

```
void FStaticMeshInstanceBuffer::ReleaseRHI()
```

AST · строки 466–477

```
468 Вызывает InstanceOriginSRV.SafeRelease()
469 Вызывает InstanceTransformSRV.SafeRelease()
470 Вызывает InstanceLightmapSRV.SafeRelease()
471 Вызывает InstanceCustomDataSRV.SafeRelease()
473 Вызывает InstanceOriginBuffer.ReleaseRHI()
474 Вызывает InstanceTransformBuffer.ReleaseRHI()
475 Вызывает InstanceLightmapBuffer.ReleaseRHI()
476 Вызывает InstanceCustomDataBuffer.ReleaseRHI()
```

<a id="sym-1329557"></a>

## FStaticMeshInstanceBuffer::InitResource

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 479 · function

```
void FStaticMeshInstanceBuffer::InitResource(FRHICommandListBase & RHICmdList)
```

AST · строки 479–486

```
481 Вызывает FRenderResource::InitResource(RHICmdList)
482 Вызывает InstanceOriginBuffer.InitResource(RHICmdList)
483 Вызывает InstanceTransformBuffer.InitResource(RHICmdList)
484 Вызывает InstanceLightmapBuffer.InitResource(RHICmdList)
485 Вызывает InstanceCustomDataBuffer.InitResource(RHICmdList)
```

<a id="sym-1329558"></a>

## FStaticMeshInstanceBuffer::ReleaseResource

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 488 · function

```
void FStaticMeshInstanceBuffer::ReleaseResource()
```

AST · строки 488–495

```
490 Вызывает FRenderResource::ReleaseResource()
491 Вызывает InstanceOriginBuffer.ReleaseResource()
492 Вызывает InstanceTransformBuffer.ReleaseResource()
493 Вызывает InstanceLightmapBuffer.ReleaseResource()
494 Вызывает InstanceCustomDataBuffer.ReleaseResource()
```

<a id="sym-1329559"></a>

## FStaticMeshInstanceBuffer::GetResourceSize

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 497 · function

```
SIZE_T FStaticMeshInstanceBuffer::GetResourceSize() const
```

AST · строки 497–504

```
499 Если (InstanceData && InstanceData->GetNumInstances() > 0)
501   Возвращает InstanceData->GetResourceSize()
503 Возвращает 0
```

<a id="sym-1329560"></a>

## FStaticMeshInstanceBuffer::CreateVertexBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 506 · function

```
void FStaticMeshInstanceBuffer::CreateVertexBuffer(FRHICommandListBase & RHICmdList,FResourceArrayInterface * InResourceArray,EBufferUsageFlags InUsage,uint32 InStride,uint8 InFormat,FBufferRHIRef & OutVertexBufferRHI,FShaderResourceViewRHIRef & OutInstanceSRV)
```

AST · строки 506–528

```
508 Вызывает check(InResourceArray)
509 Вызывает check(InResourceArray->GetResourceDataSize() > 0)
511 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FStaticMeshInstanceBuffer"), InResourceArray->GetResourceDataSize()) .AddUsage(InUsage) .SetInitActionResourceArray(InResourceArray) .DetermineInitialState();
518 Записывает в OutVertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
520 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
522   Записывает в OutInstanceSRV значение RHICmdList.CreateShaderResourceView( OutVertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(static_cast<EPixelFormat>(InFormat)))
```

<a id="sym-1329561"></a>

## FStaticMeshInstanceBuffer::BindInstanceVertexBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 530 · function

```
void FStaticMeshInstanceBuffer::BindInstanceVertexBuffer(const class FVertexFactory * VertexFactory,FInstancedStaticMeshDataType & InstancedStaticMeshData) const
```

AST · строки 530–593

```
532 Если (InstanceData->GetNumInstances())
534   Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
536     Вызывает check(InstanceOriginSRV)
537     Вызывает check(InstanceTransformSRV)
538     Вызывает check(InstanceLightmapSRV)
540   Вызывает check(InstanceCustomDataSRV)
544 Записывает в InstancedStaticMeshData.InstanceOriginSRV значение InstanceOriginSRV
545 Записывает в InstancedStaticMeshData.InstanceTransformSRV значение InstanceTransformSRV
546 Записывает в InstancedStaticMeshData.InstanceLightmapSRV значение InstanceLightmapSRV
547 Записывает в InstancedStaticMeshData.InstanceCustomDataSRV значение InstanceCustomDataSRV
548 Записывает в InstancedStaticMeshData.NumCustomDataFloats значение InstanceData->GetNumCustomDataFloats()
552 Записывает в InstancedStaticMeshData.InstanceOriginComponent значение FVertexStreamComponent( &InstanceOriginBuffer, 0, 16, VET_Float4, EVertexStreamUsage::ManualFetch | EVertexStreamUsage::Instancing )
560 Объявляет — EVertexElementType TransformType = InstanceData->GetTranslationUsesHalfs() ? VET_Half4 : VET_Float4;
561 Объявляет — uint32 TransformStride = InstanceData->GetTranslationUsesHalfs() ? 8 : 16;
563 Записывает в InstancedStaticMeshData.InstanceTransformComponent[0] значение FVertexStreamComponent( &InstanceTransformBuffer, 0 * TransformStride, 3 * TransformStride, TransformType, EVertexStreamUsage::ManualFetch | EVertexStreamUsage::Instancing )
570 Записывает в InstancedStaticMeshData.InstanceTransformComponent[1] значение FVertexStreamComponent( &InstanceTransformBuffer, 1 * TransformStride, 3 * TransformStride, TransformType, EVertexStreamUsage::ManualFetch | EVertexStreamUsage::Instancing )
577 Записывает в InstancedStaticMeshData.InstanceTransformComponent[2] значение FVertexStreamComponent( &InstanceTransformBuffer, 2 * TransformStride, 3 * TransformStride, TransformType, EVertexStreamUsage::ManualFetch | EVertexStreamUsage::Instancing )
585 Записывает в InstancedStaticMeshData.InstanceLightmapAndShadowMapUVBiasComponent значение FVertexStreamComponent( &InstanceLightmapBuffer, 0, 8, VET_Short4N, EVertexStreamUsage::ManualFetch | EVertexStreamUsage::Instancing )
```

<a id="sym-1329562"></a>

## FStaticMeshInstanceBuffer::FlushGPUUpload

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 595 · function

```
void FStaticMeshInstanceBuffer::FlushGPUUpload(FRHICommandListBase & RHICmdList)
```

AST · строки 595–609

```
597 Если (bFlushToGPUPending)
599   Если (!IsInitialized())
601     Вызывает InitResource(RHICmdList)
603   Иначе
605     Вызывает UpdateRHI(RHICmdList)
607   Записывает в bFlushToGPUPending значение false
```

<a id="sym-1329563"></a>

## FStaticMeshInstanceData::Serialize

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 612 · function

```
void FStaticMeshInstanceData::Serialize(FArchive & Ar)
```

AST · строки 612–695

```
614 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
616 Объявляет — const bool bCookConvertTransformsToFullFloat = Ar.IsCooking() && bUseHalfFloat && !Ar.CookingTarget()->SupportsFeature(ETargetPlatformFeatures::HalfFloatVertexFormat);
618 Если (bCookConvertTransformsToFullFloat)
620   Объявляет — bool bSaveUseHalfFloat = false;
621   Операция — Ar << bSaveUseHalfFloat
623 Иначе
625   Операция — Ar << bUseHalfFloat
628 Операция — Ar << NumInstances
630 Если (!Ar.IsLoading() || Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::PerInstanceCustomData)
632   Операция — Ar << NumCustomDataFloats
635 Если (Ar.IsLoading())
637   Объявляет — const int64 NumTotalCustomDataFloats = (int64)NumCustomDataFloats * NumInstances;
638   Если (!IntFitsIn<int32>(NumTotalCustomDataFloats))
641     Записывает в NumCustomDataFloats значение 0
642     Вызывает ensureMsgf(false, TEXT("Total Custom Instance Data Floats count is out of range."))
645   Вызывает AllocateBuffers(NumInstances)
648 Вызывает InstanceOriginData->Serialize(Ar)
649 Вызывает InstanceLightmapData->Serialize(Ar)
651 Если (bCookConvertTransformsToFullFloat)
653   Объявляет — TStaticMeshVertexData<FInstanceTransformMatrix<float>> FullInstanceTransformData;
654   Вызывает FullInstanceTransformData.ResizeBuffer(NumInstances)
656   Объявляет — FInstanceTransformMatrix<FFloat16>* Src = (FInstanceTransformMatrix<FFloat16>*)InstanceTransformData->GetDataPointer();
657   Объявляет — FInstanceTransformMatrix<float>* Dest = (FInstanceTransformMatrix<float>*)FullInstanceTransformData.GetDataPointer();
658   Цикл — for (int32 Idx = 0; Idx < NumInstances; Idx++)
660     Записывает в Dest->InstanceTransform1[0] значение Src->InstanceTransform1[0]
661     Записывает в Dest->InstanceTransform1[1] значение Src->InstanceTransform1[1]
662     Записывает в Dest->InstanceTransform1[2] значение Src->InstanceTransform1[2]
663     Записывает в Dest->InstanceTransform1[3] значение Src->InstanceTransform1[3]
664     Записывает в Dest->InstanceTransform2[0] значение Src->InstanceTransform2[0]
665     Записывает в Dest->InstanceTransform2[1] значение Src->InstanceTransform2[1]
666     Записывает в Dest->InstanceTransform2[2] значение Src->InstanceTransform2[2]
667     Записывает в Dest->InstanceTransform2[3] значение Src->InstanceTransform2[3]
668     Записывает в Dest->InstanceTransform3[0] значение Src->InstanceTransform3[0]
669     Записывает в Dest->InstanceTransform3[1] значение Src->InstanceTransform3[1]
670     Записывает в Dest->InstanceTransform3[2] значение Src->InstanceTransform3[2]
671     Записывает в Dest->InstanceTransform3[3] значение Src->InstanceTransform3[3]
672     Операция — Src++
673     Операция — Dest++
676   Вызывает FullInstanceTransformData.Serialize(Ar)
678 Иначе
680   Вызывает InstanceTransformData->Serialize(Ar)
683 Если (!Ar.IsLoading() || Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::PerInstanceCustomData)
685   Вызывает InstanceCustomData->Serialize(Ar)
688 Если (Ar.IsLoading())
690   Записывает в InstanceOriginDataPtr значение InstanceOriginData->GetDataPointer()
691   Записывает в InstanceLightmapDataPtr значение InstanceLightmapData->GetDataPointer()
692   Записывает в InstanceTransformDataPtr значение InstanceTransformData->GetDataPointer()
693   Записывает в InstanceCustomDataPtr значение InstanceCustomData->GetDataPointer()
```

<a id="sym-1329564"></a>

## FInstancedStaticMeshVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 701 · function

```
bool FInstancedStaticMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 701–706

```
703 Возвращает DoesPlatformUseInstancedStaticMeshVertexFactory(Parameters.Platform) && (Parameters.MaterialParameters.bIsUsedWithInstancedStaticMeshes || Parameters.MaterialParameters.bIsSpecialEngineMaterial) && FLocalVertexFactory::ShouldCompilePermutation(Parameters)
```

<a id="sym-1329565"></a>

## FInstancedStaticMeshVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 708 · function

```
void FInstancedStaticMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 708–728

```
710 Вызывает OutEnvironment.SetDefine(TEXT("IS_INSTANCED_STATIC_MESH_VF"), TEXT("1"))
712 Если (RHISupportsManualVertexFetch(Parameters.Platform))
714   Вызывает OutEnvironment.SetDefineIfUnset(TEXT("MANUAL_VERTEX_FETCH"), TEXT("1"))
717 Если (UseGPUScene(Parameters.Platform))
720   Вызывает OutEnvironment.SetDefine(TEXT("USE_INSTANCE_CULLING"), TEXT("1"))
722 Иначе
724   Вызывает OutEnvironment.SetDefine(TEXT("USE_INSTANCING"), TEXT("1"))
727 Вызывает FLocalVertexFactory::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1329566"></a>

## FInstancedStaticMeshVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 733 · function

```
void FInstancedStaticMeshVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

AST · строки 733–756

```
736 Вызывает FLocalVertexFactory::GetPSOPrecacheVertexFetchElements(VertexInputStreamType, Elements)
738 Объявляет — const bool bCanUseGPUScene = UseGPUScene(GMaxRHIShaderPlatform);
739 Объявляет — const bool bMobileUsesGPUScene = MobileSupportsGPUScene();
741 Если (GMaxRHIFeatureLevel > ERHIFeatureLevel::ES3_1 || !bMobileUsesGPUScene)
743   Объявляет — uint8 StreamIndex = Elements.Last().StreamIndex + 1;
746   Вызывает Elements.Add(FVertexElement(StreamIndex++, 0, VET_Float4, 8, 0, false))
749   Вызывает Elements.Add(FVertexElement(StreamIndex, 0, VET_Float4, 9, 0, false))
750   Вызывает Elements.Add(FVertexElement(StreamIndex, 8, VET_Float4, 10, 0, false))
751   Вызывает Elements.Add(FVertexElement(StreamIndex++, 16, VET_Float4, 11, 0, false))
754   Вызывает Elements.Add(FVertexElement(StreamIndex++, 16, VET_Short4N, 12, 0, false))
```

<a id="sym-1329567"></a>

## FInstancedStaticMeshVertexFactory::Copy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 762 · function

```
void FInstancedStaticMeshVertexFactory::Copy(const FInstancedStaticMeshVertexFactory & Other)
```

AST · строки 762–774

```
764 Объявляет — FInstancedStaticMeshVertexFactory* VertexFactory = this;
765 Объявляет — const FLocalVertexFactory::FDataType* DataCopy = &Other.Data;
766 Объявляет — const FInstancedStaticMeshDataType* InstanceDataCopy = &Other.InstanceData;
767 Вызывает ENQUEUE_RENDER_COMMAND(FInstancedStaticMeshVertexFactoryCopyData)( [VertexFactory, DataCopy, InstanceDataCopy] (FRHICommandListBase&) { VertexFactory->Data = *DataCopy; VertexFactory->InstanceData = *InstanceDataCopy; })
773 Вызывает BeginUpdateResourceRHI(this)
```

<a id="sym-1329568"></a>

## FInstancedStaticMeshVertexFactory::Copy::__anon1719e4660502

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 769 · function

```
FInstancedStaticMeshVertexFactory::Copy::__anon1719e4660502(FRHICommandListBase&)
```

Лямбда AST · строки 769–772

```
768 Захват лямбды — [VertexFactory, DataCopy, InstanceDataCopy]
770 Записывает в VertexFactory->Data значение *DataCopy
771 Записывает в VertexFactory->InstanceData значение *InstanceDataCopy
```

<a id="sym-1329569"></a>

## FInstancedStaticMeshVertexFactory::InitRHI

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 776 · function

```
void FInstancedStaticMeshVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 776–806

```
778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FInstancedStaticMeshVertexFactory::InitRHI")
780 Вызывает SCOPED_LOADTIMER(FInstancedStaticMeshVertexFactory_InitRHI)
782 Вызывает check(HasValidFeatureLevel())
784 Объявляет — const ERHIFeatureLevel::Type ThisFeatureLevel = GetFeatureLevel();
785 Объявляет — const bool bCanUseGPUScene = UseGPUScene(GShaderPlatformForFeatureLevel[ThisFeatureLevel]);
786 Объявляет — const bool bUseManualVertexFetch = GetType()->SupportsManualVertexFetch(ThisFeatureLevel);
788 Объявляет — FVertexDeclarationElementList Elements;
789 Вызывает GetVertexElements(ThisFeatureLevel, EVertexInputStreamType::Default, bUseManualVertexFetch, Data, InstanceData, Elements, Streams)
791 Вызывает AddPrimitiveIdStreamElement(EVertexInputStreamType::Default, Elements, 13, 13)
794 Вызывает InitDeclaration(Elements)
796 Если (!bCanUseGPUScene)
798   Объявляет — FInstancedStaticMeshVertexFactoryUniformShaderParameters UniformParameters;
799   Записывает в UniformParameters.VertexFetch_InstanceOriginBuffer значение GetInstanceOriginSRV()
800   Записывает в UniformParameters.VertexFetch_InstanceTransformBuffer значение GetInstanceTransformSRV()
801   Записывает в UniformParameters.VertexFetch_InstanceLightmapBuffer значение GetInstanceLightmapSRV()
802   Записывает в UniformParameters.InstanceCustomDataBuffer значение GetInstanceCustomDataSRV()
803   Записывает в UniformParameters.NumCustomDataFloats значение InstanceData.NumCustomDataFloats
804   Записывает в UniformBuffer значение TUniformBufferRef<FInstancedStaticMeshVertexFactoryUniformShaderParameters>::CreateUniformBufferImmediate(UniformParameters, UniformBuffer_MultiFrame, EUniformBufferValidation::None)
```

<a id="sym-1329570"></a>

## FInstancedStaticMeshVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 808 · function

```
void FInstancedStaticMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FInstancedStaticMeshDataType & InstanceData,FVertexDeclarationElementList & Elements)
```

AST · строки 808–824

```
816 Объявляет — FVertexStreamList VertexStreams;
817 Вызывает GetVertexElements(FeatureLevel, InputStreamType, bSupportsManualVertexFetch, Data, InstanceData, Elements, VertexStreams)
819 Если (UseGPUScene(GMaxRHIShaderPlatform) && !PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
822   Вызывает Elements.Add(FVertexElement(VertexStreams.Num(), 0, VET_UInt, 13, sizeof(uint32), true))
```

<a id="sym-1329571"></a>

## FInstancedStaticMeshVertexFactory::GetVertexElements

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 826 · function

```
void FInstancedStaticMeshVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FInstancedStaticMeshDataType & InstanceData,FVertexDeclarationElementList & Elements,FVertexStreamList & Streams)
```

AST · строки 826–922

```
835 Если (Data.PositionComponent.VertexBuffer != NULL)
837   Вызывает Elements.Add(AccessStreamComponent(Data.PositionComponent, 0, Streams))
840 Если (!bSupportsManualVertexFetch)
843   Объявляет — uint8 TangentBasisAttributes[2] = { 1, 2 };
844   Цикл — for (int32 AxisIndex = 0; AxisIndex < 2; AxisIndex++)
846     Если (Data.TangentBasisComponents[AxisIndex].VertexBuffer != NULL)
848       Вызывает Elements.Add(AccessStreamComponent(Data.TangentBasisComponents[AxisIndex], TangentBasisAttributes[AxisIndex], Streams))
852   Если (Data.ColorComponentsSRV == nullptr)
854     Записывает в Data.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
855     Записывает в Data.ColorIndexMask значение 0
858   Если (Data.ColorComponent.VertexBuffer)
860     Вызывает Elements.Add(AccessStreamComponent(Data.ColorComponent, 3, Streams))
862   Иначе
866     Объявляет — FVertexStreamComponent NullColorComponent(&GNullColorVertexBuffer, 0, 0, VET_Color, EVertexStreamUsage::ManualFetch);
867     Вызывает Elements.Add(AccessStreamComponent(NullColorComponent, 3, Streams))
870   Если (Data.TextureCoordinates.Num())
872     Объявляет — const int32 BaseTexCoordAttribute = 4;
873     Вызывает AddStaticMeshTextureCoordinateElements(BaseTexCoordAttribute, Data.TextureCoordinates, Elements, Streams)
878   Если (IsGPUSkinPassThroughSupported(GMaxRHIShaderPlatform))
880     Объявляет — FVertexStreamComponent NullComponent(&GNullVertexBuffer, 0, 0, VET_Float4);
881     Вызывает Elements.Add(AccessStreamComponent(NullComponent, 14, Streams))
884   Если (IsStaticLightingAllowed())
886     Если (Data.LightMapCoordinateComponent.VertexBuffer)
888       Вызывает Elements.Add(AccessStreamComponent(Data.LightMapCoordinateComponent, 15, Streams))
890     Иначе
890       Если (Data.TextureCoordinates.Num())
892         Вызывает Elements.Add(AccessStreamComponent(Data.TextureCoordinates[0], 15, Streams))
897 Объявляет — const bool bCanUseGPUScene = UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel]);
898 Объявляет — const bool bMobileUsesGPUScene = MobileSupportsGPUScene();
900 Если (FeatureLevel > ERHIFeatureLevel::ES3_1 || !bMobileUsesGPUScene)
903   Вызывает check(bCanUseGPUScene || InstanceData.InstanceOriginComponent.VertexBuffer)
904   Если (InstanceData.InstanceOriginComponent.VertexBuffer)
906     Вызывает Elements.Add(AccessStreamComponent(InstanceData.InstanceOriginComponent, 8, Streams))
909   Вызывает check(bCanUseGPUScene || InstanceData.InstanceTransformComponent[0].VertexBuffer)
910   Если (InstanceData.InstanceTransformComponent[0].VertexBuffer)
912     Вызывает Elements.Add(AccessStreamComponent(InstanceData.InstanceTransformComponent[0], 9, Streams))
913     Вызывает Elements.Add(AccessStreamComponent(InstanceData.InstanceTransformComponent[1], 10, Streams))
914     Вызывает Elements.Add(AccessStreamComponent(InstanceData.InstanceTransformComponent[2], 11, Streams))
917   Если (InstanceData.InstanceLightmapAndShadowMapUVBiasComponent.VertexBuffer)
919     Вызывает Elements.Add(AccessStreamComponent(InstanceData.InstanceLightmapAndShadowMapUVBiasComponent, 12, Streams))
```

<a id="sym-1329572"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 924 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FInstancedStaticMeshVertexFactory,SF_Vertex,FInstancedStaticMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1329573"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 926 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FInstancedStaticMeshVertexFactory,SF_Pixel,FInstancedStaticMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

Комментарий исходника

```
pixel shader may need access to InstanceCustomDataBuffer in non-GPUScene case
```

<a id="sym-1329574"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 928 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FInstancedStaticMeshVertexFactory,SF_RayHitGroup,FInstancedStaticMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1329575"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 929 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FInstancedStaticMeshVertexFactory,SF_Compute,FInstancedStaticMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1329576"></a>

## FInstancedStaticMeshRenderData::FInstancedStaticMeshRenderData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 948 · function

```
FInstancedStaticMeshRenderData::FInstancedStaticMeshRenderData(const FInstancedStaticMeshSceneProxyDesc * InDesc,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 948–962

```
949 Инициализирует — : Component(Cast<UInstancedStaticMeshComponent>(InDesc->Component)) , LightMapCoordinateIndex(InDesc->GetStaticMesh()->GetLightMapCoordinateIndex()) , LODModels(InDesc->GetStaticMesh()->GetRenderData()->LODResources) , FeatureLevel(InFeatureLevel)
954 Если (IsRayTracingAllowed() && InDesc->GetStaticMesh()->bSupportRayTracing && InDesc->GetStaticMesh()->GetRenderData()->RayTracingProxy)
956   Записывает в RayTracingProxyLODs значение &InDesc->GetStaticMesh()->GetRenderData()->RayTracingProxy->LODs
960 Вызывает InitVertexFactories()
961 Вызывает RegisterSpeedTreeWind(InDesc)
```

<a id="sym-1329577"></a>

## FInstancedStaticMeshRenderData::ReleaseResources

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 964 · function

```
void FInstancedStaticMeshRenderData::ReleaseResources(FSceneInterface * Scene,const UStaticMesh * StaticMesh)
```

AST · строки 964–984

```
967 Если (Scene && StaticMesh && StaticMesh->SpeedTreeWind.IsValid())
969   Цикл — for (int32 LODIndex = 0; LODIndex < VertexFactories.Num(); LODIndex++)
971     Вызывает Scene->RemoveSpeedTreeWind_RenderThread(&VertexFactories[LODIndex], StaticMesh)
975 Цикл — for (int32 LODIndex = 0; LODIndex < VertexFactories.Num(); LODIndex++)
977   Вызывает VertexFactories[LODIndex].ReleaseResource()
980 Цикл — for (int32 LODIndex = 0; LODIndex < RayTracingProxyVertexFactories.Num(); LODIndex++)
982   Вызывает RayTracingProxyVertexFactories[LODIndex].ReleaseResource()
```

<a id="sym-1329578"></a>

## FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 986 · function

```
void FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents(const FStaticMeshVertexBuffers & VertexBuffers,const FColorVertexBuffer * ColorVertexBuffer,const FStaticMeshInstanceBuffer * InstanceBuffer,const FInstancedStaticMeshVertexFactory * VertexFactory,int32 LightMapCoordinateIndex,bool bRHISupportsManualVertexFetch,FInstancedStaticMeshVertexFactory::FDataType & OutData,FInstancedStaticMeshDataType & OutInstanceData)
```

AST · строки 986–1019

```
996 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(VertexFactory, OutData)
997 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactory, OutData)
998 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactory, OutData)
1000 Если (LightMapCoordinateIndex < (int32)VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() && LightMapCoordinateIndex >= 0)
1002   Вызывает VertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(VertexFactory, OutData, LightMapCoordinateIndex)
1005 Если (ColorVertexBuffer != nullptr)
1007   Вызывает ColorVertexBuffer->BindColorVertexBuffer(VertexFactory, OutData)
1009 Иначе
1012   Вызывает FColorVertexBuffer::BindDefaultColorVertexBuffer(VertexFactory, OutData, bRHISupportsManualVertexFetch ? FColorVertexBuffer::NullBindStride::FColorSizeForComponentOverride : FColorVertexBuffer::NullBindStride::ZeroForDefaultBufferBind)
1015 Если (InstanceBuffer)
1017   Вызывает InstanceBuffer->BindInstanceVertexBuffer(VertexFactory, OutInstanceData)
```

<a id="sym-1329579"></a>

## FInstancedStaticMeshRenderData::BindBuffersToVertexFactories

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1021 · function

```
void FInstancedStaticMeshRenderData::BindBuffersToVertexFactories(FRHICommandListBase & RHICmdList,FStaticMeshInstanceBuffer * InstanceBuffer)
```

AST · строки 1021–1062

```
1023 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FInstancedStaticMeshRenderData::BindBuffersToVertexFactories")
1025 Если (InstanceBuffer)
1027   Вызывает InstanceBuffer->FlushGPUUpload(RHICmdList)
1030 Объявляет — const bool bRHISupportsManualVertexFetch = RHISupportsManualVertexFetch(GShaderPlatformForFeatureLevel[FeatureLevel]);
1031 Цикл — for (int32 LODIndex = 0; LODIndex < VertexFactories.Num(); LODIndex++)
1033   Объявляет — const FStaticMeshLODResources* RenderData = &LODModels[LODIndex];
1035   Объявляет — FInstancedStaticMeshDataType InstanceData;
1036   Объявляет — FInstancedStaticMeshVertexFactory::FDataType Data;
1038   Объявляет — FInstancedStaticMeshVertexFactory& VertexFactory = VertexFactories[LODIndex];
1039   Объявляет — const FColorVertexBuffer* ColorVertexBuffer = RenderData->bHasColorVertexData ? &(RenderData->VertexBuffers.ColorVertexBuffer) : nullptr;
1041   Если (Component && Component->LODData.IsValidIndex(LODIndex) && Component->LODData[LODIndex].OverrideVertexColors)
1043     Записывает в ColorVertexBuffer значение Component->LODData[LODIndex].OverrideVertexColors
1045   Вызывает FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents(RenderData->VertexBuffers, ColorVertexBuffer, InstanceBuffer, &VertexFactory, LightMapCoordinateIndex, bRHISupportsManualVertexFetch, Data, InstanceData)
1046   Вызывает VertexFactory.SetData(RHICmdList, Data, InstanceBuffer ? &InstanceData : nullptr)
1047   Вызывает VertexFactory.InitResource(RHICmdList)
1050 Цикл — for (int32 LODIndex = 0; LODIndex < RayTracingProxyVertexFactories.Num(); LODIndex++)
1052   Объявляет — const FStaticMeshRayTracingProxyLOD* RenderData = &(*RayTracingProxyLODs)[LODIndex];
1054   Объявляет — FInstancedStaticMeshDataType InstanceData;
1055   Объявляет — FInstancedStaticMeshVertexFactory::FDataType Data;
1057   Объявляет — FInstancedStaticMeshVertexFactory& VertexFactory = RayTracingProxyVertexFactories[LODIndex];
1058   Вызывает FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents(*RenderData->VertexBuffers, /*ColorVertexBuffer*/ nullptr, InstanceBuffer, &VertexFactory, LightMapCoordinateIndex, bRHISupportsManualVertexFetch, Data, InstanceData)
1059   Вызывает VertexFactory.SetData(RHICmdList, Data, InstanceBuffer ? &InstanceData : nullptr)
1060   Вызывает VertexFactory.InitResource(RHICmdList)
```

<a id="sym-1329580"></a>

## FInstancedStaticMeshRenderData::InitVertexFactories

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1064 · function

```
void FInstancedStaticMeshRenderData::InitVertexFactories()
```

AST · строки 1064–1079

```
1067 Цикл — for (int32 LODIndex = 0; LODIndex < LODModels.Num(); LODIndex++)
1069   Вызывает VertexFactories.Add(new FInstancedStaticMeshVertexFactory(FeatureLevel))
1072 Если (RayTracingProxyLODs)
1074   Цикл — for (int32 LODIndex = 0; LODIndex < RayTracingProxyLODs->Num(); LODIndex++)
1076     Вызывает RayTracingProxyVertexFactories.Add(new FInstancedStaticMeshVertexFactory(FeatureLevel))
```

<a id="sym-1329581"></a>

## FInstancedStaticMeshRenderData::RegisterSpeedTreeWind

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1081 · function

```
void FInstancedStaticMeshRenderData::RegisterSpeedTreeWind(const FInstancedStaticMeshSceneProxyDesc * InProxyDesc)
```

AST · строки 1081–1094

```
1084 Если (InProxyDesc->GetStaticMesh()->SpeedTreeWind.IsValid())
1086   Цикл — for (int32 LODIndex = 0; LODIndex < LODModels.Num(); LODIndex++)
1088     Если (InProxyDesc->GetScene())
1090       Вызывает InProxyDesc->GetScene()->AddSpeedTreeWind(&VertexFactories[LODIndex], InProxyDesc->GetStaticMesh())
```

<a id="sym-1329582"></a>

## FInstancedStaticMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1096 · function

```
SIZE_T FInstancedStaticMeshSceneProxy::GetTypeHash() const
```

AST · строки 1096–1100

```
1098 Объявляет — static size_t UniquePointer;
1099 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1329583"></a>

## FInstancedStaticMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1102 · function

```
void FInstancedStaticMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 1102–1194

```
1104 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_InstancedStaticMeshSceneProxy_GetMeshElements)
1106 Объявляет — const bool bSelectionRenderEnabled = GIsEditor && ViewFamily.EngineShowFlags.Selection;
1108 Объявляет — bool bBatchRenderSelection = bSelectionRenderEnabled && IsSelected();
1109 Объявляет — const bool bIsWireframe = ViewFamily.EngineShowFlags.Wireframe;
1111 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1113   Если (VisibilityMap & (1 << ViewIndex))
1115     Объявляет — const FSceneView* View = Views[ViewIndex];
1116     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
1119     Объявляет — const int32 FirstLODIndex = RenderData->GetFirstValidLODIdx(RenderData->CurrentFirstLODIdx);
1120     Объявляет — const int32 LODIndex = FMath::Max(GetLOD(View), FirstLODIndex);
1121     Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
1123     Объявляет — FInstancedStaticMeshVFLooseUniformShaderParametersRef LooseUniformBuffer = CreateLooseUniformBuffer(View, /*InstancedLODRange=*/0, LODIndex, EUniformBufferUsage::UniformBuffer_SingleFrame);
1125     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1127       Объявляет — const int32 NumBatches = GetNumMeshBatches();
1129       Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
1131         Объявляет — FMeshBatch& MeshElement = Collector.AllocateMesh();
1133         Если (GetMeshElement(LODIndex, BatchIndex, SectionIndex, GetDepthPriorityGroup(View), bBatchRenderSelection, true, MeshElement))
1136           Записывает в MeshElement.Elements[0].UserData значение &UserData_AllInstances
1137           Записывает в MeshElement.Elements[0].bUserDataIsColorVertexBuffer значение false
1138           Записывает в MeshElement.Elements[0].LooseParametersUniformBuffer значение LooseUniformBuffer
1139           Записывает в MeshElement.bCanApplyViewModeOverrides значение true
1140           Записывает в MeshElement.bUseSelectionOutline значение bBatchRenderSelection
1141           Записывает в MeshElement.bUseWireframeSelectionColoring значение bBatchRenderSelection
1143           Если (View->bRenderFirstInstanceOnly)
1145             Цикл — for (int32 ElementIndex = 0; ElementIndex < MeshElement.Elements.Num(); ElementIndex++)
1147               Записывает в MeshElement.Elements[ElementIndex].NumInstances значение FMath::Min<uint32>(MeshElement.Elements[ElementIndex].NumInstances, 1)
1151           Вызывает Collector.AddMesh(ViewIndex, MeshElement)
1152           Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, MeshElement.GetNumPrimitives())
1154           Если (OverlayMaterial != nullptr)
1156             Объявляет — FMeshBatch& OverlayMeshBatch = Collector.AllocateMesh();
1157             Записывает в OverlayMeshBatch значение MeshElement
1158             Записывает в OverlayMeshBatch.bOverlayMaterial значение true
1159             Записывает в OverlayMeshBatch.CastShadow значение false
1160             Записывает в OverlayMeshBatch.bSelectable значение false
1161             Записывает в OverlayMeshBatch.MaterialRenderProxy значение OverlayMaterial->GetRenderProxy()
1163             Обновляет OverlayMeshBatch.MeshIdInPrimitive операцией += с LODModel.Sections.Num()
1164             Вызывает Collector.AddMesh(ViewIndex, OverlayMeshBatch)
1166             Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, OverlayMeshBatch.GetNumPrimitives())
1174     Вызывает RenderBounds(PDI, View->Family->EngineShowFlags, GetBounds(), IsSelected())
1176     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1177       Если (View->Family->EngineShowFlags.VisualizeInstanceUpdates && InstanceDataSceneProxy)
1179         Вызывает InstanceDataSceneProxy->DebugDrawInstanceChanges(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags.Game ? SDPG_World : SDPG_Foreground)
1183     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1184       Если (AllowDebugViewmodes())
1186         Если (ViewFamily.EngineShowFlags.InstancedStaticMeshes)
1188           Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-1329584"></a>

## GetTypeHash

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1196 · function

```
uint32 GetTypeHash(const FInstancedStaticMeshVFLooseUniformShaderParameters & Params)
```

AST · строки 1196–1206

```
1198 Объявляет — uint32 HashParameters = 0;
1199 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(Params.InstancingFadeOutParams))
1200 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(Params.InstanceDitherParameters.InstancingTranslatedWorldViewOriginOne))
1201 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(Params.InstanceDitherParameters.InstancingTranslatedWorldViewOriginZero))
1202 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(Params.InstanceDitherParameters.InstancingViewZCompareOne))
1203 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(Params.InstanceDitherParameters.InstancingViewZCompareZero))
1204 Записывает в HashParameters значение HashCombine(HashParameters, GetTypeHash(Params.InstanceDitherParameters.InstancingViewZConstant))
1205 Возвращает HashParameters
```

<a id="sym-1329585"></a>

## operator ==

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1208 · function

```
bool operator ==(const FInstancedStaticMeshVFLooseUniformShaderParameters & A,const FInstancedStaticMeshVFLooseUniformShaderParameters & B)
```

AST · строки 1208–1218

```
1210 Операция — static_assert(sizeof(FInstancedStaticMeshVFLooseUniformShaderParameters) == 96, "FInstancedStaticMeshVFLooseUniformShaderParameters size has changed, make sure operator== is updated");
1212 Возвращает A.InstancingFadeOutParams == B.InstancingFadeOutParams && A.InstanceDitherParameters.InstancingTranslatedWorldViewOriginOne == B.InstanceDitherParameters.InstancingTranslatedWorldViewOriginOne && A.InstanceDitherParameters.InstancingTranslatedWorldViewOriginZero == B.InstanceDitherParameters.InstancingTranslatedWorldViewOriginZero && A.InstanceDitherParameters.InstancingViewZCompareOne == B.InstanceDitherParameters.InstancingViewZCompareOne && A.InstanceDitherParameters.InstancingViewZCompareZero == B.InstanceDitherParameters.InstancingViewZCompareZero && A.InstanceDitherParameters.InstancingViewZConstant == B.InstanceDitherParameters.InstancingViewZConstant
```

<a id="sym-1329586"></a>

## FInstancedStaticMeshVFUniformsCache::FInstancedStaticMeshVFUniformsCache

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1227 · function

```
FInstancedStaticMeshVFUniformsCache::FInstancedStaticMeshVFUniformsCache()
```

AST · строки 1227–1230

```
1228 Инициализирует — : FRenderResource()
1229 Пустое тело функции.
```

<a id="sym-1329587"></a>

## FInstancedStaticMeshVFUniformsCache::ReleaseRHI

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1232 · function

```
void FInstancedStaticMeshVFUniformsCache::ReleaseRHI()
```

Передаёт управление CachedParams.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1232–1235

```
1234 Вызывает CachedParams.Empty()
```

<a id="sym-1329588"></a>

## FInstancedStaticMeshVFUniformsCache::CreateUniformBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1237 · function

```
FInstancedStaticMeshVFLooseUniformShaderParametersRef FInstancedStaticMeshVFUniformsCache::CreateUniformBuffer(const FInstancedStaticMeshVFLooseUniformShaderParameters & Params,EUniformBufferUsage UniformBufferUsage)
```

AST · строки 1237–1256

```
1239 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
1241 Вызывает check(IsInRenderingThread())
1243 Объявляет — FInstancedStaticMeshVFLooseUniformShaderParametersRef* CachedUB = CachedParams.Find(Params);
1244 Если (CachedUB)
1246   Возвращает *CachedUB
1249 Объявляет — FInstancedStaticMeshVFLooseUniformShaderParametersRef UB = CreateUniformBufferImmediate(Params, UniformBufferUsage);
1250 Если (CachedParams.Num() < MAX_CACHE_SIZE && UniformBufferUsage == UniformBuffer_MultiFrame)
1252   Вызывает CachedParams.Add(Params, UB)
1255 Возвращает UB
```

<a id="sym-1329589"></a>

## FInstancedStaticMeshSceneProxy::GetInstanceDitherParameters

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1261 · function

```
FLocalVertexFactoryInstanceDitherParameters FInstancedStaticMeshSceneProxy::GetInstanceDitherParameters(const FSceneView * View,uint32 InstancedLODRange,uint32 InstancedLODIndex) const
```

AST · строки 1261–1370

```
1263 Объявляет — FLocalVertexFactoryInstanceDitherParameters Result = MakeNullLocalVertexFactoryInstanceDitherParameters();
1266 Если (InstancedLODRange)
1268   Объявляет — FVector4f InstancingViewZCompareZero(MIN_flt, MIN_flt, MAX_flt, 1.0f);
1269   Объявляет — FVector4f InstancingViewZCompareOne(MIN_flt, MIN_flt, MAX_flt, 0.0f);
1270   Объявляет — FVector4f InstancingViewZConstant(ForceInit);
1271   Объявляет — FVector4f InstancingTranslatedWorldViewOriginZero(ForceInit);
1272   Объявляет — FVector4f InstancingTranslatedWorldViewOriginOne(ForceInit);
1273   Записывает в InstancingTranslatedWorldViewOriginOne.W значение 1.0f
1275   Вызывает check(View)
1276   Объявляет — int32 FirstLOD = UserData_AllInstances.MinLOD;
1278   Объявляет — int32 DebugMin = FMath::Min(CVarMinLOD.GetValueOnRenderThread(), UserData_AllInstances.MeshRenderData->LODResources.Num() - 1);
1279   Если (DebugMin >= 0)
1281     Записывает в FirstLOD значение FMath::Max(FirstLOD, DebugMin)
1284   Объявляет — FBoxSphereBounds ScaledBounds = UserData_AllInstances.MeshRenderData->Bounds.TransformBy(FTransform(FQuat::Identity, FVector::ZeroVector, UserData_AllInstances.AverageInstancesScale));
1285   Объявляет — float SphereRadius = ScaledBounds.SphereRadius;
1286   Объявляет — float MinSize = View->ViewMatrices.IsPerspectiveProjection() ? CVarFoliageMinimumScreenSize.GetValueOnRenderThread() : 0.0f;
1287   Объявляет — float LODScale = UserData_AllInstances.LODDistanceScale;
1288   Объявляет — float LODRandom = CVarRandomLODRange.GetValueOnRenderThread();
1289   Объявляет — float MaxDrawDistanceScale = GetCachedScalabilityCVars().ViewDistanceScale;
1291   Если (InstancedLODIndex)
1293     Записывает в InstancingViewZConstant.X значение -1.0f
1295   Иначе
1298     Записывает в InstancingViewZConstant.X значение 0.0f
1300   Записывает в InstancingViewZConstant.Y значение 0.0f
1301   Записывает в InstancingViewZConstant.Z значение 1.0f
1304   Обновляет InstancingViewZConstant.Y операцией -= с InstancingViewZConstant.X
1305   Обновляет InstancingViewZConstant.Z операцией -= с InstancingViewZConstant.X + InstancingViewZConstant.Y
1308   Цикл — for (int32 SampleIndex = 0; SampleIndex < 2; SampleIndex++)
1310     Операция — FVector4f& InstancingViewZCompare(SampleIndex ? InstancingViewZCompareOne : InstancingViewZCompareZero)
1312     Объявляет — float FinalCull = MAX_flt;
1313     Если (MinSize > 0.0)
1315       Записывает в FinalCull значение ComputeBoundsDrawDistance(MinSize, SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale
1317     Если (UserData_AllInstances.EndCullDistance > 0.0f)
1319       Записывает в FinalCull значение FMath::Min(FinalCull, UserData_AllInstances.EndCullDistance * MaxDrawDistanceScale)
1322     Записывает в InstancingViewZCompare.Z значение FinalCull
1323     Если (int(InstancedLODIndex) < UserData_AllInstances.MeshRenderData->LODResources.Num() - 1)
1325       Объявляет — float NextCut = ComputeBoundsDrawDistance(UserData_AllInstances.MeshRenderData->ScreenSize[InstancedLODIndex + 1].GetValue(), SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale;
1326       Записывает в InstancingViewZCompare.Z значение FMath::Min(NextCut, FinalCull)
1329     Записывает в InstancingViewZCompare.X значение MIN_flt
1330     Если (int(InstancedLODIndex) > FirstLOD)
1332       Объявляет — float CurCut = ComputeBoundsDrawDistance(UserData_AllInstances.MeshRenderData->ScreenSize[InstancedLODIndex].GetValue(), SphereRadius, View->ViewMatrices.GetViewToClip()) * LODScale;
1333       Если (CurCut < FinalCull)
1335         Записывает в InstancingViewZCompare.Y значение CurCut
1337       Иначе
1340         Записывает в InstancingViewZCompare.Y значение MIN_flt
1341         Записывает в InstancingViewZCompare.Z значение MIN_flt
1344     Иначе
1347       Записывает в InstancingViewZCompare.Y значение MIN_flt
1351   Объявляет — const FVector PreViewTranslation = View->ViewMatrices.GetPreViewTranslation();
1352   Записывает в InstancingTranslatedWorldViewOriginZero значение (FVector3f)(View->GetTemporalLODOrigin(0) + PreViewTranslation)
1353   Записывает в InstancingTranslatedWorldViewOriginOne значение (FVector3f)(View->GetTemporalLODOrigin(1) + PreViewTranslation)
1355   Объявляет — float Alpha = View->GetTemporalLODTransition();
1356   Записывает в InstancingTranslatedWorldViewOriginZero.W значение 1.0f - Alpha
1357   Записывает в InstancingTranslatedWorldViewOriginOne.W значение Alpha
1359   Записывает в InstancingViewZCompareZero.W значение LODRandom
1361   Записывает в Result.InstancingViewZCompareZero значение InstancingViewZCompareZero
1362   Записывает в Result.InstancingViewZCompareOne значение InstancingViewZCompareOne
1363   Записывает в Result.InstancingViewZCompareOne.W значение 1.0f
1364   Записывает в Result.InstancingViewZConstant значение InstancingViewZConstant
1365   Записывает в Result.InstancingTranslatedWorldViewOriginZero значение InstancingTranslatedWorldViewOriginZero
1366   Записывает в Result.InstancingTranslatedWorldViewOriginOne значение InstancingTranslatedWorldViewOriginOne
1369 Возвращает Result
```

<a id="sym-1329590"></a>

## FInstancedStaticMeshSceneProxy::CalcInstancingFadeOutParams

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1372 · function

```
FVector2f FInstancedStaticMeshSceneProxy::CalcInstancingFadeOutParams() const
```

AST · строки 1372–1391

```
1374 Объявляет — const float MaxDrawDistanceScale = GetCachedScalabilityCVars().ViewDistanceScale;
1375 Объявляет — const float StartDistance = UserData_AllInstances.StartCullDistance * MaxDrawDistanceScale;
1376 Объявляет — const float EndDistance = UserData_AllInstances.EndCullDistance * MaxDrawDistanceScale;
1378 Объявляет — FVector2f Result = FVector2f(StartDistance, 0.f);
1379 Если (EndDistance > 0.0f)
1381   Если (EndDistance > StartDistance)
1383     Записывает в Result.Y значение 1.f / (float)(EndDistance - StartDistance)
1385   Иначе
1387     Записывает в Result.Y значение 1.f
1390 Возвращает Result
```

<a id="sym-1329591"></a>

## FInstancedStaticMeshSceneProxy::CreateLooseUniformBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1393 · function

```
FInstancedStaticMeshVFLooseUniformShaderParametersRef FInstancedStaticMeshSceneProxy::CreateLooseUniformBuffer(const FSceneView * View,uint32 InstancedLODRange,uint32 InstancedLODIndex,EUniformBufferUsage UniformBufferUsage) const
```

AST · строки 1393–1409

```
1395 Объявляет — FInstancedStaticMeshVFLooseUniformShaderParameters LooseParameters;
1397 Записывает в LooseParameters.InstanceDitherParameters значение GetInstanceDitherParameters(View, InstancedLODRange, InstancedLODIndex)
1398 Объявляет — const FVector2f InstancingFadeOutParams = CalcInstancingFadeOutParams();
1399 Записывает в LooseParameters.InstancingFadeOutParams значение FVector4f(InstancingFadeOutParams.X, InstancingFadeOutParams.Y, 1.0f, 1.0f)
1401 Если (IsInRenderingThread())
1403   Возвращает GInstancedStaticMeshVFUniformsCache.CreateUniformBuffer(LooseParameters, UniformBufferUsage)
1405 Иначе
1407   Возвращает CreateUniformBufferImmediate(LooseParameters, UniformBufferUsage)
```

<a id="sym-1329592"></a>

## FInstancedStaticMeshSceneProxyDesc::FInstancedStaticMeshSceneProxyDesc

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1411 · function

```
FInstancedStaticMeshSceneProxyDesc::FInstancedStaticMeshSceneProxyDesc(const UInstancedStaticMeshComponent * InComponent)
```

AST · строки 1411–1415

```
1412 Инициализирует — : FInstancedStaticMeshSceneProxyDesc()
1414 Вызывает InitializeFromInstancedStaticMeshComponent(InComponent)
```

<a id="sym-1329593"></a>

## FInstancedStaticMeshSceneProxyDesc::InitializeFromInstancedStaticMeshComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1417 · function

```
void FInstancedStaticMeshSceneProxyDesc::InitializeFromInstancedStaticMeshComponent(const UInstancedStaticMeshComponent * InComponent)
```

AST · строки 1417–1432

```
1419 Вызывает InitializeFromStaticMeshComponent(InComponent)
1421 Записывает в InstanceDataSceneProxy значение InComponent->GetInstanceDataSceneProxy()
1422 Вызывает check(!GetScene() || InstanceDataSceneProxy)
1423 Ветка препроцессора — #if WITH_EDITOR
1424   Записывает в bHasSelectedInstances значение InComponent->SelectedInstances.Find(true) != INDEX_NONE
1427 Записывает в InstanceMinDrawDistance значение InComponent->InstanceMinDrawDistance
1428 Записывает в InstanceStartCullDistance значение InComponent->InstanceStartCullDistance
1429 Записывает в InstanceEndCullDistance значение InComponent->InstanceEndCullDistance
1430 Записывает в InstanceLODDistanceScale значение InComponent->InstanceLODDistanceScale
1431 Записывает в bUseGpuLodSelection значение InComponent->bUseGpuLodSelection
```

<a id="sym-1329594"></a>

## FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1435 · function

```
FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy(UInstancedStaticMeshComponent * InComponent,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1435–1439

```
1436 Инициализирует — : FInstancedStaticMeshSceneProxy(FInstancedStaticMeshSceneProxyDesc(InComponent), InFeatureLevel)
1437 Пустое тело функции.
```

<a id="sym-1329595"></a>

## FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1442 · function

```
FInstancedStaticMeshSceneProxy::FInstancedStaticMeshSceneProxy(const FInstancedStaticMeshSceneProxyDesc & InProxyDesc,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1442–1463

```
1443 Инициализирует — : FStaticMeshSceneProxy(InProxyDesc, true) , StaticMesh(InProxyDesc.GetStaticMesh()) #if WITH_EDITOR , bHasSelectedInstances(false) #endif , InstanceLODDistanceScale(InProxyDesc.InstanceLODDistanceScale) #if RHI_RAYTRACING , CachedRayTracingLODIndex(-1) #endif , StaticMeshBounds(StaticMesh->GetBounds()) , InstanceDataSceneProxy(InProxyDesc.InstanceDataSceneProxy)
1455 Ветка препроцессора — #if WITH_EDITOR
1456   Записывает в bHasSelectedInstances значение InProxyDesc.bHasSelectedInstances
1458 Если (DoesPlatformUseInstancedStaticMeshVertexFactory(GetScene().GetShaderPlatform()))
1460   Записывает в InstancedRenderData значение MakeUnique<FInstancedStaticMeshRenderData>(&InProxyDesc, InFeatureLevel)
1462 Вызывает SetupProxy(InProxyDesc)
```

<a id="sym-1329596"></a>

## FInstancedStaticMeshSceneProxy::SetupProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1465 · function

```
void FInstancedStaticMeshSceneProxy::SetupProxy(const FInstancedStaticMeshSceneProxyDesc & InProxyDesc)
```

AST · строки 1465–1562

```
1467 Ветка препроцессора — #if WITH_EDITOR
1468   Если (bHasSelectedInstances)
1471     Вызывает SetSelection_GameThread(true)
1475 Записывает в bDoesMeshBatchesUseSceneInstanceCount значение CVarISMFetchInstanceCountFromScene.GetValueOnAnyThread() != 0
1477 Вызывает SetupInstanceSceneDataBuffers(InstanceDataSceneProxy->GeInstanceSceneDataBuffers())
1479 Записывает в bAnySegmentUsesWorldPositionOffset значение false
1482 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); LODIndex++)
1484   Объявляет — FStaticMeshSceneProxy::FLODInfo& LODInfo = LODs[LODIndex];
1485   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODInfo.Sections.Num(); SectionIndex++)
1487     Объявляет — FStaticMeshSceneProxy::FLODInfo::FSectionInfo& Section = LODInfo.Sections[SectionIndex];
1488     Если (!Section.Material->CheckMaterialUsage_Concurrent(MATUSAGE_InstancedStaticMeshes))
1490       Записывает в Section.Material значение UMaterial::GetDefaultMaterial(MD_Surface)
1492     Обновляет bAnySegmentUsesWorldPositionOffset операцией |= с Section.Material->IsUsingWorldPositionOffset_Concurrent(GMaxRHIShaderPlatform)
1496 Ветка препроцессора — #if RHI_RAYTRACING
1497   Если (bSupportRayTracing)
1499     Объявляет — const bool bWantsRayTracingWPO = bEvaluateWorldPositionOffset && bAnySegmentUsesWorldPositionOffset && InProxyDesc.bEvaluateWorldPositionOffsetInRayTracing;
1501     Если (bWantsRayTracingWPO)
1504       Объявляет — bool bHasRayTracingRepresentationTmp;
1505       Объявляет — bool bDynamicRayTracingGeometryTmp;
1506       Вызывает GetRayTracingWPOConfig(bHasRayTracingRepresentationTmp, bDynamicRayTracingGeometryTmp)
1508       Записывает в bHasRayTracingRepresentation значение bHasRayTracingRepresentationTmp
1509       Записывает в bDynamicRayTracingGeometry значение bDynamicRayTracingGeometryTmp
1511     Иначе
1513       Записывает в bHasRayTracingRepresentation значение true
1520   Записывает в bCreateDynamicRayTracingGeometries значение false
1523 Если (OverlayMaterial != nullptr)
1525   Если (!OverlayMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_InstancedStaticMeshes))
1527     Записывает в OverlayMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
1528     Вызывает UE_LOGF(LogStaticMesh, Error, "Overlay material with missing usage flag was applied to instanced static mesh %ls", *InProxyDesc.GetStaticMesh()->GetPathName())
1533 Записывает в UserData_AllInstances.MeshRenderData значение InProxyDesc.GetStaticMesh()->GetRenderData()
1534 Записывает в UserData_AllInstances.MinDrawDistance значение InProxyDesc.InstanceMinDrawDistance
1535 Записывает в UserData_AllInstances.StartCullDistance значение InProxyDesc.InstanceStartCullDistance
1536 Записывает в UserData_AllInstances.EndCullDistance значение InProxyDesc.InstanceEndCullDistance
1537 Записывает в UserData_AllInstances.LODDistanceScale значение 1.0f
1538 Записывает в UserData_AllInstances.InstancingOffset значение InProxyDesc.GetStaticMesh()->GetBoundingBox().GetCenter()
1539 Записывает в UserData_AllInstances.MinLOD значение ClampedMinLOD
1540 Записывает в UserData_AllInstances.RenderData значение nullptr
1543 Записывает в UserData_AllInstances.AverageInstancesScale значение FVector::Zero()
1545 Объявляет — const bool bUseGPUScene = UseGPUScene(GetScene().GetShaderPlatform());
1547 Объявляет — const bool bEnableGpuLodSelection = CVarGpuLodSelection.GetValueOnAnyThread() != 0;
1548 Записывает в bUseGpuLodSelection значение InProxyDesc.bUseGpuLodSelection && bUseGPUScene && bEnableGpuLodSelection
1550 Если (bUseGPUScene)
1552   Если (PlatformGPUSceneUsesUniformBufferView(GetScene().GetShaderPlatform()))
1555     Записывает в bVFRequiresPrimitiveUniformBuffer значение true
1556     Цикл — for (int32 LODIdx = 0; LODIdx < LODs.Num(); ++LODIdx)
1558       Записывает в LODs[LODIdx].bCanUsePrecomputedLightingParametersFromGPUScene значение false
```

<a id="sym-1329597"></a>

## FInstancedStaticMeshSceneProxy::CanSetupInstancedMeshBatch

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1564 · function

```
bool FInstancedStaticMeshSceneProxy::CanSetupInstancedMeshBatch(int32 LODIndex) const
```

AST · строки 1564–1573

```
1566 Если (InstancedRenderData)
1569   Вызывает check(LODLooseUniformBuffers.Num() == GetNumRenderDataVertexFactories())
1570   Возвращает LODLooseUniformBuffers.Contains(LODIndex) && LODIndex < GetNumRenderDataVertexFactories()
1572 Возвращает LODIndex < GetNumRenderDataVertexFactories()
```

<a id="sym-1329598"></a>

## FInstancedStaticMeshSceneProxy::CanSetupRayTracingInstancedMeshBatch

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1575 · function

```
bool FInstancedStaticMeshSceneProxy::CanSetupRayTracingInstancedMeshBatch(int32 LODIndex) const
```

AST · строки 1575–1585

```
1577 Если (InstancedRenderData)
1579   Возвращает LODIndex < InstancedRenderData->RayTracingProxyVertexFactories.Num()
1581 Иначе
1583   Возвращает LODIndex < RenderData->RayTracingProxy->LODVertexFactories->Num()
```

<a id="sym-1329599"></a>

## FInstancedStaticMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1587 · function

```
void FInstancedStaticMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 1587–1604

```
1589 Вызывает check(InstanceDataSceneProxy)
1590 Вызывает FStaticMeshSceneProxy::CreateRenderThreadResources(RHICmdList)
1592 Если (InstancedRenderData)
1594   Вызывает InstancedRenderData->BindBuffersToVertexFactories(RHICmdList, InstanceDataSceneProxy->GetLegacyInstanceBuffer())
1595   Цикл — for (int32 i = 0; i < LODs.Num(); ++i)
1597     Объявляет — FInstancedStaticMeshVFLooseUniformShaderParametersRef LooseUniformBuffer = CreateLooseUniformBuffer(nullptr, 0, i, EUniformBufferUsage::UniformBuffer_MultiFrame);
1598     Вызывает LODLooseUniformBuffers.Add(i, LooseUniformBuffer)
1603 Записывает в RayTracingLooseUniformBuffer значение CreateLooseUniformBuffer(nullptr, /*InstancedLODRange*/ 0, /*InstancedLODIndex*/ 0, EUniformBufferUsage::UniformBuffer_MultiFrame)
```

<a id="sym-1329600"></a>

## FInstancedStaticMeshSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1606 · function

```
void FInstancedStaticMeshSceneProxy::DestroyRenderThreadResources()
```

AST · строки 1606–1617

```
1608 Если (InstancedRenderData)
1610   Вызывает InstancedRenderData->ReleaseResources(&GetScene(), StaticMesh)
1612 Вызывает FStaticMeshSceneProxy::DestroyRenderThreadResources()
1614 Ветка препроцессора — #if RHI_RAYTRACING
1615   Вызывает ReleaseRayTracingDynamicInstances()
```

<a id="sym-1329601"></a>

## FInstancedStaticMeshSceneProxy::UpdateInstances_RenderThread

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1619 · function

```
void FInstancedStaticMeshSceneProxy::UpdateInstances_RenderThread(FRHICommandListBase & RHICmdList,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds)
```

AST · строки 1619–1629

```
1621 Если (InstancedRenderData)
1623   Если (FStaticMeshInstanceBuffer *LegacyInstanceBuffer = InstanceDataSceneProxy->GetLegacyInstanceBuffer())
1625     Вызывает InstancedRenderData->BindBuffersToVertexFactories(RHICmdList, LegacyInstanceBuffer)
1628 Возвращает FPrimitiveSceneProxy::UpdateInstances_RenderThread(RHICmdList, InBounds, InLocalBounds)
```

<a id="sym-1329602"></a>

## FInstancedStaticMeshSceneProxy::SetupInstancedMeshBatch

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1631 · function

```
void FInstancedStaticMeshSceneProxy::SetupInstancedMeshBatch(int32 LODIndex,int32 BatchIndex,FMeshBatch & OutMeshBatch) const
```

AST · строки 1631–1661

```
1633 Объявляет — FMeshBatchElement& BatchElement0 = OutMeshBatch.Elements[0];
1634 Если (InstancedRenderData)
1636   Записывает в OutMeshBatch.VertexFactory значение &InstancedRenderData->VertexFactories[LODIndex]
1637   Записывает в BatchElement0.LooseParametersUniformBuffer значение LODLooseUniformBuffers[LODIndex]
1639 Записывает в BatchElement0.UserData значение (void*)&UserData_AllInstances
1640 Записывает в BatchElement0.bUserDataIsColorVertexBuffer значение false
1641 Записывает в BatchElement0.InstancedLODIndex значение LODIndex
1642 Записывает в BatchElement0.UserIndex значение 0
1643 Записывает в BatchElement0.PrimitiveUniformBuffer значение GetUniformBuffer()
1644 Записывает в BatchElement0.bForceInstanceCulling значение true
1646 Если (OutMeshBatch.MaterialRenderProxy)
1650   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
1653   Если (FeatureLevel > ERHIFeatureLevel::ES3_1)
1655     Объявляет — const FMaterial& Material = OutMeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
1656     Записывает в BatchElement0.bPreserveInstanceOrder значение IsTranslucentBlendMode(Material)
1659 Записывает в BatchElement0.bFetchInstanceCountFromScene значение CVarISMFetchInstanceCountFromScene.GetValueOnRenderThread() != 0
1660 Записывает в BatchElement0.NumInstances значение GetInstanceDataHeader().NumInstances
```

<a id="sym-1329603"></a>

## FInstancedStaticMeshSceneProxy::SetupRayTracingInstancedMeshBatch

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1663 · function

```
void FInstancedStaticMeshSceneProxy::SetupRayTracingInstancedMeshBatch(int32 LODIndex,int32 BatchIndex,FMeshBatch & OutMeshBatch) const
```

AST · строки 1663–1693

```
1665 Если (InstancedRenderData)
1667   Записывает в OutMeshBatch.VertexFactory значение &InstancedRenderData->RayTracingProxyVertexFactories[LODIndex]
1669 Объявляет — FMeshBatchElement& BatchElement0 = OutMeshBatch.Elements[0];
1670 Записывает в BatchElement0.UserData значение (void*)&UserData_AllInstances
1671 Записывает в BatchElement0.bUserDataIsColorVertexBuffer значение false
1672 Записывает в BatchElement0.InstancedLODIndex значение LODIndex
1673 Записывает в BatchElement0.UserIndex значение 0
1674 Записывает в BatchElement0.PrimitiveUniformBuffer значение GetUniformBuffer()
1675 Записывает в BatchElement0.LooseParametersUniformBuffer значение RayTracingLooseUniformBuffer
1676 Записывает в BatchElement0.bForceInstanceCulling значение true
1678 Если (OutMeshBatch.MaterialRenderProxy)
1682   Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
1685   Если (FeatureLevel > ERHIFeatureLevel::ES3_1)
1687     Объявляет — const FMaterial& Material = OutMeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
1688     Записывает в BatchElement0.bPreserveInstanceOrder значение IsTranslucentBlendMode(Material)
1691 Записывает в BatchElement0.bFetchInstanceCountFromScene значение CVarISMFetchInstanceCountFromScene.GetValueOnRenderThread() != 0
1692 Записывает в BatchElement0.NumInstances значение GetInstanceDataHeader().NumInstances
```

<a id="sym-1329604"></a>

## FInstancedStaticMeshSceneProxy::GetLightRelevance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1695 · function

```
void FInstancedStaticMeshSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 1695–1703

```
1697 Вызывает FStaticMeshSceneProxy::GetLightRelevance(LightSceneProxy, bDynamic, bRelevant, bLightMapped, bShadowMapped)
1699 Если (GetInstanceDataHeader().NumInstances == 0)
1701   Записывает в bRelevant значение false
```

<a id="sym-1329605"></a>

## FInstancedStaticMeshSceneProxy::GetShadowMeshElement

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1705 · function

```
bool FInstancedStaticMeshSceneProxy::GetShadowMeshElement(int32 LODIndex,int32 BatchIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch,bool bDitheredLODTransition) const
```

AST · строки 1705–1713

```
1707 Если (CanSetupInstancedMeshBatch(LODIndex) && FStaticMeshSceneProxy::GetShadowMeshElement(LODIndex, BatchIndex, InDepthPriorityGroup, OutMeshBatch, bDitheredLODTransition))
1709   Вызывает SetupInstancedMeshBatch(LODIndex, BatchIndex, OutMeshBatch)
1710   Возвращает true
1712 Возвращает false
```

<a id="sym-1329606"></a>

## FInstancedStaticMeshSceneProxy::GetMeshElement

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1716 · function

```
bool FInstancedStaticMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 1716–1724

```
1718 Если (CanSetupInstancedMeshBatch(LODIndex) && FStaticMeshSceneProxy::GetMeshElement(LODIndex, BatchIndex, ElementIndex, InDepthPriorityGroup, bUseSelectionOutline, bAllowPreCulledIndices, OutMeshBatch))
1720   Вызывает SetupInstancedMeshBatch(LODIndex, BatchIndex, OutMeshBatch)
1721   Возвращает true
1723 Возвращает false
```

<a id="sym-1329607"></a>

## FInstancedStaticMeshSceneProxy::GetWireframeMeshElement

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1727 · function

```
bool FInstancedStaticMeshSceneProxy::GetWireframeMeshElement(int32 LODIndex,int32 BatchIndex,const FMaterialRenderProxy * WireframeRenderProxy,uint8 InDepthPriorityGroup,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 1727–1735

```
1729 Если (CanSetupInstancedMeshBatch(LODIndex) && FStaticMeshSceneProxy::GetWireframeMeshElement(LODIndex, BatchIndex, WireframeRenderProxy, InDepthPriorityGroup, bAllowPreCulledIndices, OutMeshBatch))
1731   Вызывает SetupInstancedMeshBatch(LODIndex, BatchIndex, OutMeshBatch)
1732   Возвращает true
1734 Возвращает false
```

<a id="sym-1329608"></a>

## FInstancedStaticMeshSceneProxy::GetRayTracingMeshElement

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1737 · function

```
bool FInstancedStaticMeshSceneProxy::GetRayTracingMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch) const
```

AST · строки 1737–1745

```
1739 Если (CanSetupRayTracingInstancedMeshBatch(LODIndex) && FStaticMeshSceneProxy::GetRayTracingMeshElement(LODIndex, BatchIndex, SectionIndex, InDepthPriorityGroup, OutMeshBatch))
1741   Вызывает SetupRayTracingInstancedMeshBatch(LODIndex, BatchIndex, OutMeshBatch)
1742   Возвращает true
1744 Возвращает false
```

<a id="sym-1329609"></a>

## FInstancedStaticMeshSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1747 · function

```
void FInstancedStaticMeshSceneProxy::GetDistanceFieldAtlasData(const FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

Передаёт управление FStaticMeshSceneProxy::GetDistanceFieldAtlasData с аргументами OutDistanceFieldData, SelfShadowBias. Сам вызов записан как отдельная инструкция.

AST · строки 1747–1750

```
1749 Вызывает FStaticMeshSceneProxy::GetDistanceFieldAtlasData(OutDistanceFieldData, SelfShadowBias)
```

<a id="sym-1329610"></a>

## FInstancedStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1752 · function

```
HHitProxy * FInstancedStaticMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1752–1755

```
1754 Возвращает FInstancedStaticMeshSceneProxy::CreateHitProxies(Component->GetPrimitiveComponentInterface(), OutHitProxies)
```

<a id="sym-1329611"></a>

## FInstancedStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1757 · function

```
HHitProxy * FInstancedStaticMeshSceneProxy::CreateHitProxies(IPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1757–1765

```
1759 Если (HasPerInstanceHitProxies())
1762   Возвращает nullptr
1764 Возвращает FStaticMeshSceneProxy::CreateHitProxies(Component, OutHitProxies)
```

<a id="sym-1329612"></a>

## FInstancedStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1767 · function

```
bool FInstancedStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutDistanceMinMax) const
```

AST · строки 1767–1779

```
1769 Если (UserData_AllInstances.EndCullDistance > 0)
1771   Записывает в OutDistanceMinMax значение FVector2f(float(UserData_AllInstances.MinDrawDistance), float(UserData_AllInstances.EndCullDistance))
1772   Возвращает true
1774 Иначе
1776   Записывает в OutDistanceMinMax значение FVector2f(0.0f)
1777   Возвращает false
```

<a id="sym-1329613"></a>

## FInstancedStaticMeshSceneProxy::GetInstancingFadeOutParams

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1781 · function

```
bool FInstancedStaticMeshSceneProxy::GetInstancingFadeOutParams(FVector2f & OutInstancingFadeOutParams) const
```

AST · строки 1781–1789

```
1783 Если (UserData_AllInstances.StartCullDistance > 0)
1785   Записывает в OutInstancingFadeOutParams значение CalcInstancingFadeOutParams()
1785   Операция — ;
1786   Возвращает true
1788 Возвращает false
```

<a id="sym-1329614"></a>

## FInstancedStaticMeshSceneProxy::GetLodScreenSizeScale

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1791 · function

```
float FInstancedStaticMeshSceneProxy::GetLodScreenSizeScale() const
```

AST · строки 1791–1794

```
1793 Возвращает InstanceLODDistanceScale > 0.f ? 1.f / InstanceLODDistanceScale : 1.f
```

<a id="sym-1329615"></a>

## FInstancedStaticMeshSceneProxy::GetGpuLodInstanceRadius

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1796 · function

```
float FInstancedStaticMeshSceneProxy::GetGpuLodInstanceRadius() const
```

AST · строки 1796–1801

```
1800 Возвращает bUseGpuLodSelection ? StaticMeshBounds.BoxExtent.Length() : 0.f
```

<a id="sym-1329616"></a>

## FInstancedStaticMeshSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1803 · function

```
FInstanceDataUpdateTaskInfo * FInstancedStaticMeshSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

Возвращает результат InstanceDataSceneProxy->GetUpdateTaskInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1803–1806

```
1805 Возвращает InstanceDataSceneProxy->GetUpdateTaskInfo()
```

<a id="sym-1329617"></a>

## FInstancedStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1808 · function

```
void FInstancedStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(FRHICommandListBase & RHICmdList,bool bEvaluate)
```

AST · строки 1808–1827

```
1810 Ветка препроцессора — #if RHI_RAYTRACING
1811   Если (!bSupportRayTracing)
1813     Завершает вызов без значения
1816   Объявляет — bool bPrevDynamicRayTracingGeometry = bDynamicRayTracingGeometry;
1818   Вызывает FStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(RHICmdList, bEvaluate)
1820   Если (bPrevDynamicRayTracingGeometry && !bDynamicRayTracingGeometry)
1822     Вызывает ReleaseRayTracingDynamicInstances()
1825   Вызывает GetScene().UpdateCachedRayTracingState(this)
```

<a id="sym-1329618"></a>

## FInstancedStaticMeshSceneProxy::GetNumRenderDataVertexFactories

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1829 · function

```
int32 FInstancedStaticMeshSceneProxy::GetNumRenderDataVertexFactories() const
```

AST · строки 1829–1839

```
1831 Если (InstancedRenderData)
1833   Возвращает InstancedRenderData->VertexFactories.Num()
1835 Иначе
1837   Возвращает RenderData->LODVertexFactories.Num()
```

<a id="sym-1329619"></a>

## FInstancedStaticMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 1842 · function

```
void FInstancedStaticMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 1842–2246

```
1847 Если (!bDynamicRayTracingInstances && !bDynamicRayTracingGeometry)
1849   Завершает вызов без значения
1852 Если (!CVarRayTracingRenderInstances.GetValueOnRenderThread())
1855   Завершает вызов без значения
1858 Ветка препроцессора — #if DO_CHECK
1859   Если (!ensureMsgf(bSupportRayTracing, TEXT("If proxy doesn't support ray tracing it should've been excluded earlier.")))
1861     Завершает вызов без значения
1865 Объявляет — const FInstanceSceneDataBuffers* InstanceSceneDataBuffers = GetInstanceSceneDataBuffers();
1867 Вызывает checkf(!InstanceSceneDataBuffers->IsInstanceDataGPUOnly(), TEXT("FInstancedStaticMeshSceneProxy does not support dynamic ray tracing geometry when IsInstanceDataGPUOnly()."))
1869 Объявляет — const uint32 InstanceCount = GetInstanceDataHeader().NumInstances;
1871 Если (InstanceCount == 0u)
1873   Завершает вызов без значения
1876 Вызывает check(InstanceSceneDataBuffers && InstanceSceneDataBuffers->GetNumInstances() == InstanceCount)
1879 Вызывает Collector.AddReferencedGeometryGroup(RenderData->RayTracingGeometryGroupHandle)
1881 Объявляет — const int32 MinAllowedLODIndex = FMath::Clamp<int32>(CVarRayTracingInstancedStaticMeshesMinLOD.GetValueOnRenderThread(), 0, RenderData->LODResources.Num() - 1);
1883 Объявляет — const int32 RayTracingMinLOD = RenderData->RayTracingProxy->bUsingRenderingLODs ? FMath::Max(MinAllowedLODIndex, (int32)GetCurrentFirstLODIdx_RenderThread()) : 0;
1885 Объявляет — int32 LODIndex = RayTracingMinLOD;
1887 Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
1889 Объявляет — FRayTracingGeometry* RayTracingGeometry = nullptr;
1893 Цикл — for (; LODIndex < RayTracingLODs.Num(); ++LODIndex)
1895   Объявляет — FRayTracingGeometry& CurrentRayTracingGeometry = *RayTracingLODs[LODIndex].RayTracingGeometry;
1897   Если (CurrentRayTracingGeometry.HasPendingBuildRequest())
1899     Вызывает CurrentRayTracingGeometry.BoostBuildPriority()
1901   Иначе
1901     Если (CurrentRayTracingGeometry.IsValid() && !CurrentRayTracingGeometry.IsEvicted())
1903       Записывает в RayTracingGeometry значение &CurrentRayTracingGeometry
1904       Выходит из ближайшего цикла или switch — break;
1908 Если (RayTracingGeometry == nullptr)
1911   Завершает вызов без значения
1914 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
1915 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
1919 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
1920 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
1922 Операция — struct FVisibleInstance { uint32 InstanceIndex = 0; float DistanceToView = 0; }
1928 Объявляет — TArray<FMeshBatch>& RayTracingMeshBatches = Collector.AllocateMeshBatchArray();
1931 Объявляет — int32 SectionCount = 0;
1932 Если (InstancedRenderData)
1934   Записывает в SectionCount значение (*InstancedRenderData->RayTracingProxyLODs)[LODIndex].Sections->Num()
1936 Иначе
1938   Записывает в SectionCount значение RenderData->RayTracingProxy->LODs[LODIndex].Sections->Num()
1941 Цикл — for (int32 SectionIdx = 0; SectionIdx < SectionCount; ++SectionIdx)
1943   Объявляет — FMeshBatch MeshBatch;
1945   Объявляет — bool bResult;
1946   Если (RenderData->RayTracingProxy->bUsingRenderingLODs)
1949     Записывает в bResult значение GetMeshElement(LODIndex, 0, SectionIdx, 0, false, false, MeshBatch)
1951   Иначе
1954     Записывает в bResult значение GetRayTracingMeshElement(LODIndex, 0, SectionIdx, 0, MeshBatch)
1957   Если (bResult)
1959     Если (InstancedRenderData)
1961       Объявляет — auto VF = RenderData->RayTracingProxy->bUsingRenderingLODs ? &InstancedRenderData->VertexFactories[LODIndex] : &InstancedRenderData->RayTracingProxyVertexFactories[LODIndex];
1962       Вызывает ensure(MeshBatch.VertexFactory == VF)
1964     Иначе
1966       Если (RenderData->RayTracingProxy->bUsingRenderingLODs)
1968         Объявляет — const FStaticMeshVertexFactories& VFs = RenderData->LODVertexFactories[LODIndex];
1969         Вызывает ensure(MeshBatch.VertexFactory == &VFs.VertexFactory || MeshBatch.VertexFactory == &VFs.VertexFactoryOverrideColorVertexBuffer)
1971       Иначе
1973         Вызывает ensure(MeshBatch.VertexFactory == &(*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex].VertexFactory)
1977     Записывает в MeshBatch.ReverseCulling значение bReverseCulling
1979     Вызывает RayTracingMeshBatches.Add(MeshBatch)
1985 Объявляет — TArray<uint32> ActiveInstances;
1988 Объявляет — TArray<FVisibleInstance> VisibleInstances;
1989 Объявляет — TArray<FRayTracingInstance> RayTracingInstances;
1991 Объявляет — const uint32 RequestedSimulatedInstances = CVarRayTracingSimulatedInstanceCount.GetValueOnRenderThread();
1992 Объявляет — const uint32 SimulatedInstances = FMath::Min(RequestedSimulatedInstances == -1 ? InstanceCount : FMath::Clamp(RequestedSimulatedInstances, 1u, InstanceCount), MaxSimulatedInstances);
1994 Если (bDynamicRayTracingGeometry)
1996   Вызывает SetupRayTracingDynamicInstances(Collector.GetRHICommandList(), SimulatedInstances, LODIndex)
1998   Вызывает ActiveInstances.AddZeroed(SimulatedInstances)
2000   Перебор — for (auto& Instance : ActiveInstances)
2002     Записывает в Instance значение INDEX_NONE
2005   Вызывает RayTracingInstances.Reserve(SimulatedInstances)
2008 Вызывает VisibleInstances.Reserve(InstanceCount)
2010 Объявляет — const FBox CurrentBounds = StaticMeshBounds.GetBox();
2012 Объявляет — constexpr float LocalToWorldScale = 1.0f;
2014 Объявляет — TArray<FVector, TInlineAllocator<2, SceneRenderingAllocator>> ViewPositions;
2015 Вызывает ViewPositions.Reserve(Views.Num())
2017 Перебор — for (const FSceneView* View : Views)
2019   Вызывает ViewPositions.Add(View->ViewLocation)
2022 Объявляет — auto GetDistanceToInstance = [&ViewPositions, InstanceSceneDataBuffers](int32 InstanceIndex, float& OutInstanceRadius, float& OutDistanceToInstanceCenter, float& OutDistanceToInstanceStart) { const FBoxSphereBounds& InstanceWorldBounds = InstanceSceneDataBuffers->GetInstanceWorldBounds(InstanceIndex); OutDistanceToInstanceCenter = std::numeric_limits<float>::infinity(); for (const FVector& ViewPosition : ViewPositions) { const FVector VToInstanceCenter = ViewPosition - InstanceWorldBounds.Origin; OutDistanceToInstanceCenter = FMath::Min(OutDistanceToInstanceCenter, float(VToInstanceCenter.Size())); } OutInstanceRadius = float(InstanceWorldBounds.SphereRadius); OutDistanceToInstanceStart = FMath::Abs(OutDistanceToInstanceCenter - OutInstanceRadius); };
2039 Если (CVarRayTracingRenderInstancesCulling.GetValueOnRenderThread() > 0)
2042   Объявляет — const float CullAngle = FMath::Min(CVarRayTracingInstancesCullAngle.GetValueOnRenderThread(), 179.9f) * 0.5f;
2043   Объявляет — const float MaxDrawDistanceScale = GetCachedScalabilityCVars().ViewDistanceScale;
2045   Объявляет — const float UserNearCullDistance = UserData_AllInstances.MinDrawDistance * MaxDrawDistanceScale;
2046   Объявляет — const float UserFarCullDistance = UserData_AllInstances.EndCullDistance * MaxDrawDistanceScale;
2047   Если (CullAngle < 0.0f || UserFarCullDistance > 0.0f)
2053     Объявляет — const float Inf = std::numeric_limits<float>::infinity();
2055     Объявляет — const float BVHFarCullRadius = FMath::Min(UserFarCullDistance > 0 ? UserFarCullDistance : Inf, CVarRayTracingInstancesCullClusterRadius.GetValueOnRenderThread());
2056     Объявляет — const float BVHLowScaleThreshold = CVarRayTracingInstancesLowScaleThreshold.GetValueOnRenderThread();
2057     Объявляет — const float BVHLowScaleRadius = CVarRayTracingInstancesLowScaleCullRadius.GetValueOnRenderThread();
2058     Объявляет — const bool ApplyGeneralCulling = BVHFarCullRadius > 0.0f;
2059     Объявляет — const bool ApplyLowScaleCulling = BVHLowScaleThreshold > 0.0f && BVHLowScaleRadius > 0.0f;
2061     Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < InstanceCount; InstanceIndex++)
2063       Объявляет — float InstanceRadius, DistanceToInstanceCenter, DistanceToInstanceStart;
2064       Вызывает GetDistanceToInstance(InstanceIndex, InstanceRadius, DistanceToInstanceCenter, DistanceToInstanceStart)
2067       Если (((DistanceToInstanceCenter < UserNearCullDistance) || (DistanceToInstanceCenter > BVHFarCullRadius)) && ApplyGeneralCulling)
2068         Переходит к следующей итерации — continue;
2071       Если (InstanceRadius < BVHLowScaleThreshold && ApplyLowScaleCulling)
2073         Если (DistanceToInstanceStart > BVHLowScaleRadius)
2074           Переходит к следующей итерации — continue;
2077       Вызывает VisibleInstances.Add(FVisibleInstance{ InstanceIndex, DistanceToInstanceStart })
2080   Иначе
2088     Объявляет — float Ratio = FMath::Tan(CullAngle / 360.0f * 2.0f * UE_PI);
2090     Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < InstanceCount; InstanceIndex++)
2092       Объявляет — float InstanceRadius, DistanceToInstanceCenter, DistanceToInstanceStart;
2093       Вызывает GetDistanceToInstance(InstanceIndex, InstanceRadius, DistanceToInstanceCenter, DistanceToInstanceStart)
2095       Если (DistanceToInstanceCenter * Ratio <= InstanceRadius * LocalToWorldScale)
2097         Вызывает VisibleInstances.Add(FVisibleInstance{ InstanceIndex, DistanceToInstanceStart })
2102 Иначе
2105   Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < InstanceCount; ++InstanceIndex)
2107     Вызывает VisibleInstances.Add(FVisibleInstance{ InstanceIndex, -1.0f })
2112 Если (bDynamicRayTracingGeometry && VisibleInstances.Num() > 0)
2114   Объявляет — float SimulationClusterRadius = CVarRayTracingInstancesSimulationClusterRadius.GetValueOnRenderThread();
2116   Если (SimulationClusterRadius > 0.0)
2118     Если (SimulatedInstances < (uint32)VisibleInstances.Num())
2121       Если (CVarRayTracingRenderInstancesCulling.GetValueOnRenderThread() == 0)
2123         Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < (uint32)VisibleInstances.Num(); InstanceIndex++)
2125           Объявляет — float InstanceRadius, DistanceToInstanceCenter, DistanceToInstanceStart;
2126           Вызывает GetDistanceToInstance(InstanceIndex, InstanceRadius, DistanceToInstanceCenter, DistanceToInstanceStart)
2128           Записывает в VisibleInstances[InstanceIndex].DistanceToView значение DistanceToInstanceStart
2132       Объявляет — uint32 PartitionIndex = 0;
2135       Цикл — for (uint32 InstanceIndex = (uint32)VisibleInstances.Num() - 1; PartitionIndex < InstanceIndex; )
2137         Если (VisibleInstances[InstanceIndex].DistanceToView > SimulationClusterRadius)
2139           Операция — InstanceIndex--
2141         Иначе
2143           Вызывает Swap(VisibleInstances[PartitionIndex], VisibleInstances[InstanceIndex])
2145           Операция — PartitionIndex++
2150       Вызывает Algo::SortBy(MakeArrayView(VisibleInstances.GetData(), PartitionIndex), &FVisibleInstance::DistanceToView)
2155 Объявляет — FRayTracingInstance StaticRayTracingInstance;
2156 Записывает в StaticRayTracingInstance.Geometry значение RayTracingGeometry
2157 Записывает в StaticRayTracingInstance.MaterialsView значение RayTracingMeshBatches
2160 Вызывает StaticRayTracingInstance.PrimitiveInstanceIndices.Reserve(InstanceCount)
2163 Перебор — for (FVisibleInstance VisibleInstance : VisibleInstances)
2165   Объявляет — const uint32 InstanceIndex = VisibleInstance.InstanceIndex;
2167   Объявляет — FMatrix InstanceToWorld = InstanceSceneDataBuffers->GetInstanceToWorld(InstanceIndex);
2168   Объявляет — const uint32 DynamicInstanceIdx = InstanceIndex % SimulatedInstances;
2170   Объявляет — const bool bSupportsRayTracingDynamicGeometry = InstancedRenderData ? InstancedRenderData->RayTracingProxyVertexFactories[LODIndex].GetType()->SupportsRayTracingDynamicGeometry() : (*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex].VertexFactory.GetType()->SupportsRayTracingDynamicGeometry();
2173   Если (bDynamicRayTracingGeometry && bSupportsRayTracingDynamicGeometry)
2175     Объявляет — FRayTracingInstance* DynamicInstance = nullptr;
2177     Если (ActiveInstances[DynamicInstanceIdx] == INDEX_NONE)
2180       Объявляет — const FStaticMeshRayTracingProxyLOD& RayTracingLOD = RenderData->RayTracingProxy->LODs[LODIndex];
2181       Объявляет — const uint32 NumVertices = RayTracingLOD.VertexBuffers->PositionVertexBuffer.GetNumVertices();
2183       Объявляет — FRayTracingDynamicInstanceData& DynamicData = RayTracingDynamicInstanceData[DynamicInstanceIdx];
2185       Записывает в ActiveInstances[DynamicInstanceIdx] значение RayTracingInstances.Num()
2186       Объявляет — FRayTracingInstance& RayTracingInstance = RayTracingInstances.AddDefaulted_GetRef();
2187       Записывает в RayTracingInstance.Geometry значение &DynamicData.Geometry
2188       Записывает в RayTracingInstance.MaterialsView значение RayTracingMeshBatches
2189       Вызывает RayTracingInstance.PrimitiveInstanceIndices.Reserve(InstanceCount)
2191       Записывает в DynamicInstance значение &RayTracingInstance
2193       Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
2194       Записывает в UpdateParams.MeshBatchesView значение RayTracingMeshBatches
2195       Записывает в UpdateParams.bUsingIndirectDraw значение false
2196       Записывает в UpdateParams.NumVertices значение NumVertices
2197       Записывает в UpdateParams.VertexBufferSize значение uint32((SIZE_T)NumVertices * sizeof(FVector3f))
2198       Записывает в UpdateParams.NumTriangles значение DynamicData.Geometry.GetInitializer().TotalPrimitiveCount
2199       Записывает в UpdateParams.Geometry значение &DynamicData.Geometry
2200       Записывает в UpdateParams.Buffer значение nullptr
2201       Записывает в UpdateParams.bApplyWorldPositionOffset значение true
2202       Записывает в UpdateParams.InstanceId значение InstanceIndex
2203       Записывает в UpdateParams.WorldToInstance значение (FMatrix44f) InstanceToWorld.Inverse()
2205       Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
2207     Иначе
2209       Записывает в DynamicInstance значение &RayTracingInstances[ActiveInstances[DynamicInstanceIdx]]
2212     Вызывает DynamicInstance->PrimitiveInstanceIndices.Add(InstanceIndex)
2215   Иначе
2217     Вызывает StaticRayTracingInstance.PrimitiveInstanceIndices.Add(InstanceIndex)
2221 Если (StaticRayTracingInstance.PrimitiveInstanceIndices.Num() > 0)
2223   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2225     Если ((VisibilityMap & (1 << ViewIndex)) == 0)
2227       Переходит к следующей итерации — continue;
2230     Вызывает Collector.AddRayTracingInstance(ViewIndex, StaticRayTracingInstance)
2234 Перебор — for (const FRayTracingInstance& Instance : RayTracingInstances)
2236   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2238     Если ((VisibilityMap & (1 << ViewIndex)) == 0)
2240       Переходит к следующей итерации — continue;
2243     Вызывает Collector.AddRayTracingInstance(ViewIndex, Instance)
```

<a id="sym-1329620"></a>

## FInstancedStaticMeshSceneProxy::GetDynamicRayTracingInstances::__anon1719e4660602

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2023 · function

```
FInstancedStaticMeshSceneProxy::GetDynamicRayTracingInstances::__anon1719e4660602(int32 InstanceIndex, float& OutInstanceRadius, float& OutDistanceToInstanceCenter, float& OutDistanceToInstanceStart)
```

Лямбда AST · строки 2023–2037

```
2022 Захват лямбды — [&ViewPositions, InstanceSceneDataBuffers]
2024 Объявляет — const FBoxSphereBounds& InstanceWorldBounds = InstanceSceneDataBuffers->GetInstanceWorldBounds(InstanceIndex);
2026 Записывает в OutDistanceToInstanceCenter значение std::numeric_limits<float>::infinity()
2028 Перебор — for (const FVector& ViewPosition : ViewPositions)
2030   Объявляет — const FVector VToInstanceCenter = ViewPosition - InstanceWorldBounds.Origin;
2032   Записывает в OutDistanceToInstanceCenter значение FMath::Min(OutDistanceToInstanceCenter, float(VToInstanceCenter.Size()))
2035 Записывает в OutInstanceRadius значение float(InstanceWorldBounds.SphereRadius)
2036 Записывает в OutDistanceToInstanceStart значение FMath::Abs(OutDistanceToInstanceCenter - OutInstanceRadius)
```

<a id="sym-1329621"></a>

## FInstancedStaticMeshSceneProxy::SetupRayTracingDynamicInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2248 · function

```
void FInstancedStaticMeshSceneProxy::SetupRayTracingDynamicInstances(FRHICommandListBase & RHICmdList,int32 NumDynamicInstances,int32 LODIndex)
```

AST · строки 2248–2292

```
2250 Если (NumDynamicInstances == RayTracingDynamicInstanceData.Num() && LODIndex == CachedRayTracingLODIndex)
2252   Завершает вызов без значения
2255 Записывает в CachedRayTracingLODIndex значение LODIndex
2264 Перебор — for (FRayTracingDynamicInstanceData& DynamicData : RayTracingDynamicInstanceData)
2266   Вызывает DynamicData.Geometry.ReleaseResource()
2267   Вызывает DynamicData.VertexBuffer.Release()
2271 Вызывает RayTracingDynamicInstanceData.Empty(NumDynamicInstances)
2275 Объявляет — FStaticMeshRayTracingProxyLOD& RayTracingLOD = RenderData->RayTracingProxy->LODs[LODIndex];
2277 Цикл — for (int32 Item = 0; Item < NumDynamicInstances; Item++)
2279   Объявляет — FRayTracingDynamicInstanceData& DynamicData = RayTracingDynamicInstanceData.AddDefaulted_GetRef();
2281   Объявляет — FRayTracingGeometryInitializer Initializer = RayTracingLOD.RayTracingGeometry->GetInitializer();
2282   Перебор — for (FRayTracingGeometrySegment& Segment : Initializer.Segments)
2284     Записывает в Segment.VertexBuffer значение nullptr
2286   Записывает в Initializer.bAllowUpdate значение true
2287   Записывает в Initializer.bFastBuild значение true
2289   Вызывает DynamicData.Geometry.SetInitializer(MoveTemp(Initializer))
2290   Вызывает DynamicData.Geometry.InitResource(RHICmdList)
```

<a id="sym-1329622"></a>

## FInstancedStaticMeshSceneProxy::ReleaseRayTracingDynamicInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2294 · function

```
void FInstancedStaticMeshSceneProxy::ReleaseRayTracingDynamicInstances()
```

AST · строки 2294–2303

```
2296 Перебор — for (auto& DynamicRayTracingItem : RayTracingDynamicInstanceData)
2298   Вызывает DynamicRayTracingItem.Geometry.ReleaseResource()
2299   Вызывает DynamicRayTracingItem.VertexBuffer.Release()
2302 Вызывает RayTracingDynamicInstanceData.Empty()
```

<a id="sym-1329623"></a>

## FInstancedStaticMeshSceneProxy::GetRayTracingWPOConfig

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2305 · function

```
void FInstancedStaticMeshSceneProxy::GetRayTracingWPOConfig(bool & bOutHasRayTracingRepresentation,bool & bOutDynamicRayTracingGeometry) const
```

AST · строки 2305–2323

```
2307 Вызывает FStaticMeshSceneProxy::GetRayTracingWPOConfig(bOutHasRayTracingRepresentation, bOutDynamicRayTracingGeometry)
2309 Объявляет — const int32 WPOEvalMode = CVarRayTracingInstancesEvaluateWPO.GetValueOnAnyThread();
2311 Записывает в bOutDynamicRayTracingGeometry значение WPOEvalMode < 0 ? bOutDynamicRayTracingGeometry : WPOEvalMode != 0
2312 Обновляет bOutDynamicRayTracingGeometry операцией &= с bAnySegmentUsesWorldPositionOffset
2314 Объявляет — const FInstanceSceneDataBuffers* InstanceSceneDataBuffers = GetInstanceSceneDataBuffers();
2316 Если (InstanceSceneDataBuffers->IsInstanceDataGPUOnly())
2318   Вызывает UE_LOGF(LogStaticMesh, Warning, "Dynamic ray tracing geometry not currently supported for GPU instanced static meshes (%ls). Falling back to static ray tracing geometry.", *StaticMesh->GetPathName())
2321   Записывает в bOutDynamicRayTracingGeometry значение false
```

<a id="sym-1329624"></a>

## FInstancedStaticMeshSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2327 · function

```
void FInstancedStaticMeshSceneProxy::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

AST · строки 2327–2343

```
2329 Записывает в UserData_AllInstances.StartCullDistance значение StartCullDistance
2330 Записывает в UserData_AllInstances.EndCullDistance значение EndCullDistance
2332 Если (InstancedRenderData)
2334   Цикл — for (int32 i = 0; i < LODs.Num(); ++i)
2336     Объявляет — FInstancedStaticMeshVFLooseUniformShaderParametersRef LooseUniformBuffer = CreateLooseUniformBuffer(nullptr, 0, i, EUniformBufferUsage::UniformBuffer_MultiFrame);
2337     Вызывает LODLooseUniformBuffers.Add(i, LooseUniformBuffer)
2342 Записывает в RayTracingLooseUniformBuffer значение CreateLooseUniformBuffer(nullptr, /*InstancedLODRange*/ 0, /*InstancedLODIndex*/ 0, EUniformBufferUsage::UniformBuffer_MultiFrame)
```

<a id="sym-1329625"></a>

## FInstancedStaticMeshSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2345 · function

```
void FInstancedStaticMeshSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

Выполняет присваивание OutBounds из StaticMeshBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2345–2348

```
2347 Записывает в OutBounds значение StaticMeshBounds
```

<a id="sym-1329626"></a>

## UInstancedStaticMeshComponent::UInstancedStaticMeshComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2354 · function

```
UInstancedStaticMeshComponent::UInstancedStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2354–2387

```
2355 Инициализирует — : Super(ObjectInitializer) , bIsInstanceDataApplyCompleted(true) , PrimitiveInstanceDataManager(this) , InstancePhysicsBodies(MakeUnique<FInstancedMeshComponentBodies>(this))
2360 Записывает в Mobility значение EComponentMobility::Movable
2361 Записывает в BodyInstance.bSimulatePhysics значение false
2364 Записывает в bSupportMeshPainting значение false
2365 Записывает в bEnableVertexColorMeshPainting значение false
2366 Записывает в bEnableTextureColorMeshPainting значение false
2368 Записывает в bMultiBodyOverlap значение true
2370 Записывает в bUseGpuLodSelection значение true
2371 Записывает в bInheritPerInstanceData значение false
2372 Записывает в bIsUpdatingBounds значение false
2373 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2374   Записывает в bWalkableSlopeOverrideCachedGT значение false
2377 Ветка препроцессора — #if STATS
2379   Объявляет — UObject const* StatObject = this->AdditionalStatObject();
2380   Если (!StatObject)
2382     Записывает в StatObject значение this
2384   Записывает в StatId значение StatObject->GetStatID(true)
```

<a id="sym-1329627"></a>

## UInstancedStaticMeshComponent::UInstancedStaticMeshComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2389 · function

```
UInstancedStaticMeshComponent::UInstancedStaticMeshComponent(FVTableHelper & Helper)
```

AST · строки 2389–2395

```
2390 Инициализирует — : Super(Helper) , bIsInstanceDataApplyCompleted(true) , PrimitiveInstanceDataManager(this) , InstancePhysicsBodies(MakeUnique<FInstancedMeshComponentBodies>(this))
2394 Пустое тело функции.
```

<a id="sym-1329628"></a>

## UInstancedStaticMeshComponent::~UInstancedStaticMeshComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2398 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UInstancedStaticMeshComponent::~UInstancedStaticMeshComponent()
```

AST · строки 2398–2400

```
2399 Пустое тело функции.
```

<a id="sym-1329629"></a>

## UInstancedStaticMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2403 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TStructOnScope<FActorComponentInstanceData> UInstancedStaticMeshComponent::GetComponentInstanceData() const
```

AST · строки 2403–2434

```
2405 Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData;
2406 Ветка препроцессора — #if WITH_EDITOR
2407   Вызывает InstanceData.InitializeAs<FInstancedStaticMeshComponentInstanceData>(this)
2408   Объявляет — FInstancedStaticMeshComponentInstanceData* StaticMeshInstanceData = InstanceData.Cast<FInstancedStaticMeshComponentInstanceData>();
2411   Записывает в StaticMeshInstanceData->CachedStaticLighting.Transform значение GetComponentTransform()
2413   Перебор — for (const FStaticMeshComponentLODInfo& LODDataEntry : LODData)
2415     Вызывает StaticMeshInstanceData->CachedStaticLighting.MapBuildDataIds.Add(LODDataEntry.OriginalMapBuildDataId)
2416     Вызывает StaticMeshInstanceData->CachedStaticLighting.MapBuildDataIds.Add(LODDataEntry.MapBuildDataId)
2421   Записывает в StaticMeshInstanceData->PerInstanceSMData значение PerInstanceSMData
2424   Записывает в StaticMeshInstanceData->SelectedInstances значение SelectedInstances
2427   Записывает в StaticMeshInstanceData->InstancingRandomSeed значение InstancingRandomSeed
2428   Записывает в StaticMeshInstanceData->AdditionalRandomSeeds значение AdditionalRandomSeeds
2431   Записывает в StaticMeshInstanceData->bHasPerInstanceHitProxies значение bHasPerInstanceHitProxies
2433 Возвращает InstanceData
```

<a id="sym-1329630"></a>

## UInstancedStaticMeshComponent::GetComponentChildElements

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2436 · function

```
void UInstancedStaticMeshComponent::GetComponentChildElements(TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate)
```

AST · строки 2436–2447

```
2438 Ветка препроцессора — #if WITH_EDITOR
2439   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PerInstanceSMData.Num(); ++InstanceIndex)
2441     Если (FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(this, InstanceIndex, bAllowCreate))
2443       Вызывает OutElementHandles.Add(MoveTemp(ElementHandle))
```

<a id="sym-1329631"></a>

## UInstancedStaticMeshComponent::PreApplyComponentInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2449 · function

```
void UInstancedStaticMeshComponent::PreApplyComponentInstanceData(struct FInstancedStaticMeshComponentInstanceData * InstancedMeshData)
```

AST · строки 2449–2455

```
2451 Ветка препроцессора — #if WITH_EDITOR
2453   Записывает в bIsInstanceDataApplyCompleted значение false
```

<a id="sym-1329632"></a>

## UInstancedStaticMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2457 · function

```
void UInstancedStaticMeshComponent::ApplyComponentInstanceData(FInstancedStaticMeshComponentInstanceData * InstancedMeshData)
```

AST с фрагментами · строки 2457–2520

```
2459 Ветка препроцессора — #if WITH_EDITOR
2460   Вызывает check(InstancedMeshData)
2462   Операция — ON_SCOPE_EXIT { bIsInstanceDataApplyCompleted = true; }
2467   Если (GetStaticMesh() != InstancedMeshData->StaticMesh)
2469     Завершает вызов без значения
2472   Объявляет — bool bMatch = false;
2475   Объявляет — const UInstancedStaticMeshComponent* Archetype = Cast<UInstancedStaticMeshComponent>(GetArchetype());
2476   Если (ShouldInheritPerInstanceData(Archetype))
2478     Вызывает ApplyInheritedPerInstanceData(Archetype)
2482   Если (PerInstanceSMData.Num() == InstancedMeshData->PerInstanceSMData.Num() && InstancedMeshData->CachedStaticLighting.Transform.Equals(GetComponentTransform()))
2485     Записывает в bMatch значение true
2487     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PerInstanceSMData.Num(); ++InstanceIndex)
2489       Если (!PerInstanceSMData[InstanceIndex].Transform.Equals(InstancedMeshData->PerInstanceSMData[InstanceIndex].Transform))
2491         Записывает в bMatch значение false
2492         Выходит из ближайшего цикла или switch — break;
2498   Если (bMatch)
2500     Объявляет — const int32 NumLODLightMaps = InstancedMeshData->CachedStaticLighting.MapBuildDataIds.Num()/2;
2501     Вызывает SetLODDataCount(NumLODLightMaps, NumLODLightMaps)
2503     Цикл — for (int32 i = 0; i < NumLODLightMaps; ++i)
2505       Записывает в LODData[i].OriginalMapBuildDataId значение InstancedMeshData->CachedStaticLighting.MapBuildDataIds[(i*2)]
2506       Записывает в LODData[i].MapBuildDataId значение InstancedMeshData->CachedStaticLighting.MapBuildDataIds[(i*2)+1]
2510   Записывает в SelectedInstances значение InstancedMeshData->SelectedInstances
2512   Записывает в InstancingRandomSeed значение InstancedMeshData->InstancingRandomSeed
2513   Записывает в AdditionalRandomSeeds значение InstancedMeshData->AdditionalRandomSeeds
2515   Записывает в bHasPerInstanceHitProxies значение InstancedMeshData->bHasPerInstanceHitProxies
2518   Вызывает PrimitiveInstanceDataManager.Invalidate(PerInstanceSMData.Num())
```

<a id="sym-1329633"></a>

## UInstancedStaticMeshComponent::IsHLODRelevant

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2522 · function

```
bool UInstancedStaticMeshComponent::IsHLODRelevant() const
```

AST · строки 2522–2530

```
2524 Если (GetInstanceCount() == 0)
2526   Возвращает false
2529 Возвращает Super::IsHLODRelevant()
```

<a id="sym-1329634"></a>

## UInstancedStaticMeshComponent::ComputeHLODHash

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2533 · function

```
void UInstancedStaticMeshComponent::ComputeHLODHash(FHLODHashBuilder & HashBuilder) const
```

AST · строки 2533–2541

```
2535 Вызывает Super::ComputeHLODHash(HashBuilder)
2537 Вызывает HashBuilder.HashField(PerInstanceSMData, GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMData))
2538 Вызывает HashBuilder.HashField(PerInstanceSMCustomData, GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMCustomData))
2539 Вызывает HashBuilder.HashField(InstancingRandomSeed, GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, InstancingRandomSeed))
2540 Вызывает HashBuilder.HashField(AdditionalRandomSeeds, GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, AdditionalRandomSeeds))
```

<a id="sym-1329635"></a>

## UInstancedStaticMeshComponent::SendRenderInstanceData_Concurrent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2544 · function

```
void UInstancedStaticMeshComponent::SendRenderInstanceData_Concurrent()
```

AST · строки 2544–2576

```
2546 Вызывает Super::SendRenderInstanceData_Concurrent()
2548 Вызывает PrimitiveInstanceDataManager.ResetComponentDirtyTracking()
2551 Объявляет — const bool bDetailModeAllowsRendering = DetailMode <= GetCachedScalabilityCVars().DetailMode;
2553 Если (bDetailModeAllowsRendering && (ShouldRender() || bCastHiddenShadow || bAffectIndirectLightingWhileHidden || bRayTracingFarField))
2555   Если (SceneProxy != nullptr)
2558     Объявляет — FInstanceUpdateComponentDesc ComponentData;
2559     Вызывает BuildComponentInstanceData(SceneProxy->GetScene().GetShaderPlatform(), ComponentData)
2560     Если (PrimitiveInstanceDataManager.FlushChanges(MoveTemp(ComponentData), false))
2562       Вызывает UpdateBounds()
2563       Вызывает GetWorld()->Scene->UpdatePrimitiveInstances(this)
2566   Иначе
2568     Вызывает UpdateBounds()
2569     Вызывает GetWorld()->Scene->AddPrimitive(this)
2573     Вызывает ConditionalNotifyStreamingPrimitiveUpdated_Concurrent()
```

<a id="sym-1329636"></a>

## UInstancedStaticMeshComponent::GetInstanceBodies

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2578 · function

```
const TArray<FBodyInstance * > & UInstancedStaticMeshComponent::GetInstanceBodies() const
```

Возвращает результат InstancePhysicsBodies->GetBodies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2578–2581

```
2580 Возвращает InstancePhysicsBodies->GetBodies()
```

<a id="sym-1329637"></a>

## UInstancedStaticMeshComponent::GetBodyInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2583 · function

```
FBodyInstance * UInstancedStaticMeshComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

Возвращает результат InstancePhysicsBodies->GetBodyInstance с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2583–2586

```
2585 Возвращает InstancePhysicsBodies->GetBodyInstance(Index)
```

<a id="sym-1329638"></a>

## UInstancedStaticMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2588 · function

```
FPrimitiveSceneProxy * UInstancedStaticMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 2588–2608

```
2592 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2594 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
2596   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for UInstancedStaticMeshComponent %ls (UInstancedStaticMeshComponent PSOs are still compiling)", *GetFullName())
2597   Возвращает nullptr
2600 Вызывает GetOrCreateInstanceDataSceneProxy()
2602 Если (bCreateNanite)
2604   Возвращает ::new Nanite::FSceneProxy(NaniteMaterials, this)
2607 Возвращает ::new FInstancedStaticMeshSceneProxy(this, GetWorld()->GetFeatureLevel())
```

<a id="sym-1329639"></a>

## UInstancedStaticMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2610 · function

```
FPrimitiveSceneProxy * UInstancedStaticMeshComponent::CreateSceneProxy()
```

AST с фрагментами · строки 2610–2641

```
2612 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2614 Записывает в ProxySize значение 0
2616 Вызывает PrimitiveInstanceDataManager.ResetComponentDirtyTracking()
2619 Фрагмент с неоднозначным синтаксисом — const bool bIsInstanceDataValid =
2620 Ветка препроцессора — #if WITH_EDITOR
2621   Операция — bIsInstanceDataApplyCompleted && #endif // make sure we have instances - or have explicitly permitted creating empty ISMs (PerInstanceSMData.Num() > 0 || CVarAllowCreateEmptyISMs.GetValueOnGameThread())
2626   Если (!bIsInstanceDataValid)
2628     Возвращает nullptr
2631   Вызывает check(InstancingRandomSeed != 0)
2633   Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = Super::CreateSceneProxy();
2634   Если (PrimitiveSceneProxy != nullptr)
2636     Объявляет — FInstanceUpdateComponentDesc ComponentData;
2637     Вызывает BuildComponentInstanceData(PrimitiveSceneProxy->GetScene().GetShaderPlatform(), ComponentData)
2638     Вызывает PrimitiveInstanceDataManager.FlushChanges(MoveTemp(ComponentData), true)
2640   Возвращает PrimitiveSceneProxy
```

<a id="sym-1329640"></a>

## UInstancedStaticMeshComponent::GetRenderMatrix

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2643 · function

```
FMatrix UInstancedStaticMeshComponent::GetRenderMatrix() const
```

AST · строки 2643–2647

```
2646 Возвращает (FTransform(GetTranslatedInstanceSpaceOrigin()) * GetComponentTransform()).ToMatrixWithScale()
```

<a id="sym-1329641"></a>

## UInstancedStaticMeshComponent::CreateHitProxyData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2649 · function

```
void UInstancedStaticMeshComponent::CreateHitProxyData(TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

AST · строки 2649–2667

```
2651 Если (GIsEditor && bHasPerInstanceHitProxies)
2653   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UInstancedStaticMeshComponent_CreateHitProxyData)
2655   Объявляет — int32 NumProxies = PerInstanceSMData.Num();
2656   Вызывает HitProxies.Empty(NumProxies)
2658   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumProxies; ++InstanceIdx)
2660     Вызывает HitProxies.Add(new HInstancedStaticMeshInstance(this, InstanceIdx))
2663 Иначе
2665   Вызывает HitProxies.Empty()
```

<a id="sym-1329642"></a>

## UInstancedStaticMeshComponent::BuildLegacyRenderData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2669 · function

```
void UInstancedStaticMeshComponent::BuildLegacyRenderData(FStaticMeshInstanceData & OutData)
```

AST · строки 2669–2736

```
2671 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2672 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UInstancedStaticMeshComponent_BuildRenderData)
2674 Объявляет — int32 NumInstances = PerInstanceSMData.Num();
2675 Если (NumInstances == 0)
2677   Завершает вызов без значения
2680 Вызывает OutData.AllocateInstances(NumInstances, NumCustomDataFloats, EResizeBufferFlags::None, true)
2682 Объявляет — const FMeshMapBuildData* MeshMapBuildData = nullptr;
2684 Ветка препроцессора — #if WITH_EDITOR
2685   Записывает в MeshMapBuildData значение FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(this, 0)
2688 Если (MeshMapBuildData == nullptr && LODData.Num() > 0)
2690   Записывает в MeshMapBuildData значение GetMeshMapBuildData(LODData[0], false)
2693 Вызывает check(InstancingRandomSeed != 0)
2694 Объявляет — FRandomStream RandomStream = FRandomStream(InstancingRandomSeed);
2696 Объявляет — auto AdditionalRandomSeedsIt = AdditionalRandomSeeds.CreateIterator();
2697 Объявляет — int32 SeedResetIndex = AdditionalRandomSeedsIt ? AdditionalRandomSeedsIt->StartInstanceIndex : INDEX_NONE;
2699 Объявляет — const FVector TranslatedInstanceSpaceOffset = -GetTranslatedInstanceSpaceOrigin();
2701 Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
2703   Объявляет — const int32 RenderIndex = GetRenderIndex(Index);
2704   Если (RenderIndex == INDEX_NONE)
2707     Переходит к следующей итерации — continue;
2711   Если (Index == SeedResetIndex)
2713     Записывает в RandomStream значение FRandomStream(AdditionalRandomSeedsIt->RandomSeed)
2714     Операция — AdditionalRandomSeedsIt++
2715     Записывает в SeedResetIndex значение AdditionalRandomSeedsIt ? AdditionalRandomSeedsIt->StartInstanceIndex : INDEX_NONE
2718   Объявляет — const FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[Index];
2719   Объявляет — FVector2D LightmapUVBias = FVector2D(-1.0f, -1.0f);
2720   Объявляет — FVector2D ShadowmapUVBias = FVector2D(-1.0f, -1.0f);
2722   Если (MeshMapBuildData != nullptr && MeshMapBuildData->PerInstanceLightmapData.IsValidIndex(Index))
2724     Записывает в LightmapUVBias значение FVector2D(MeshMapBuildData->PerInstanceLightmapData[Index].LightmapUVBias)
2725     Записывает в ShadowmapUVBias значение FVector2D(MeshMapBuildData->PerInstanceLightmapData[Index].ShadowmapUVBias)
2729   Вызывает OutData.SetInstance(RenderIndex, FMatrix44f(InstanceData.Transform.ConcatTranslation(TranslatedInstanceSpaceOffset)), RandomStream.GetFraction(), LightmapUVBias, ShadowmapUVBias)
2731   Цикл — for (int32 CustomDataIndex = 0; CustomDataIndex < NumCustomDataFloats; ++CustomDataIndex)
2733     Вызывает OutData.SetInstanceCustomData(RenderIndex, CustomDataIndex, PerInstanceSMCustomData[Index * NumCustomDataFloats + CustomDataIndex])
```

<a id="sym-1329643"></a>

## UInstancedStaticMeshComponent::BuildInstanceDataDeltaChangeSetCommon

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2738 · function

```
void UInstancedStaticMeshComponent::BuildInstanceDataDeltaChangeSetCommon(FISMInstanceUpdateChangeSet & ChangeSet)
```

AST · строки 2738–2792

```
2740 Ветка препроцессора — #if WITH_EDITOR
2741   Если (ChangeSet.Flags.bHasPerInstanceEditorData)
2745     Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
2746     Вызывает CreateHitProxyData(HitProxies)
2747     Вызывает ChangeSet.SetEditorData(HitProxies, SelectedInstances)
2750 Если (ChangeSet.Flags.bHasPerInstanceRandom)
2756   Вызывает check(InstancingRandomSeed != 0)
2757   Записывает в ChangeSet.GeneratePerInstanceRandomIds значение [InstancingRandomSeed = InstancingRandomSeed, AdditionalRandomSeeds = AdditionalRandomSeeds](TArray<float> &InstanceRandomIDs) { FInstanceDataHelpers::GenerateInstanceRandomIDs(InstancingRandomSeed, AdditionalRandomSeeds, InstanceRandomIDs); }
2765 Если (ChangeSet.Flags.bHasPerInstanceLMSMUVBias)
2767   Объявляет — const FMeshMapBuildData* MeshMapBuildData = nullptr;
2769   Ветка препроцессора — #if WITH_EDITOR
2770     Записывает в MeshMapBuildData значение FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(this, 0)
2773   Если (MeshMapBuildData == nullptr && LODData.Num() > 0)
2775     Записывает в MeshMapBuildData значение GetMeshMapBuildData(LODData[0], false)
2778   Цикл — for (int32 Index = 0; Index < ChangeSet.PostUpdateNumInstances; ++Index)
2780     Объявляет — FVector2D LightmapUVBias = FVector2D(-1.0f, -1.0f);
2781     Объявляет — FVector2D ShadowmapUVBias = FVector2D(-1.0f, -1.0f);
2783     Если (MeshMapBuildData != nullptr && MeshMapBuildData->PerInstanceLightmapData.IsValidIndex(Index))
2785       Записывает в LightmapUVBias значение FVector2D(MeshMapBuildData->PerInstanceLightmapData[Index].LightmapUVBias)
2786       Записывает в ShadowmapUVBias значение FVector2D(MeshMapBuildData->PerInstanceLightmapData[Index].ShadowmapUVBias)
2788     Вызывает ChangeSet.AddInstanceLightShadowUVBias(FVector4f(LightmapUVBias.X, LightmapUVBias.Y, ShadowmapUVBias.X, ShadowmapUVBias.Y))
2791 Вызывает ChangeSet.SetCustomData(MakeArrayView(PerInstanceSMCustomData), NumCustomDataFloats)
```

<a id="sym-1329644"></a>

## UInstancedStaticMeshComponent::BuildInstanceDataDeltaChangeSetCommon::__anon1719e4660702

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2760 · function

```
UInstancedStaticMeshComponent::BuildInstanceDataDeltaChangeSetCommon::__anon1719e4660702(TArray<float> &InstanceRandomIDs)
```

Лямбда AST · строки 2760–2762

```
2758 Захват лямбды — [InstancingRandomSeed = InstancingRandomSeed, AdditionalRandomSeeds = AdditionalRandomSeeds]
2761 Вызывает FInstanceDataHelpers::GenerateInstanceRandomIDs(InstancingRandomSeed, AdditionalRandomSeeds, InstanceRandomIDs)
```

<a id="sym-1329645"></a>

## UInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2795 · function

```
void UInstancedStaticMeshComponent::BuildComponentInstanceData(ERHIFeatureLevel::Type FeatureLevel,FInstanceUpdateComponentDesc & OutData)
```

AST · строки 2795–2798

```
2797 Вызывает BuildComponentInstanceData(GetFeatureLevelShaderPlatform_Checked(FeatureLevel), OutData)
```

<a id="sym-1329646"></a>

## UInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2800 · function

```
void UInstancedStaticMeshComponent::BuildComponentInstanceData(EShaderPlatform InShaderPlatform,FInstanceUpdateComponentDesc & OutData)
```

AST · строки 2800–2845

```
2802 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
2803 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UInstancedStaticMeshComponent_BuildRenderData)
2805 Записывает в OutData.PrimitiveMaterialDesc значение GetUsedMaterialPropertyDesc(InShaderPlatform)
2806 Записывает в OutData.Flags значение MakeInstanceDataFlags(OutData.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom, OutData.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceCustomData)
2807 Записывает в OutData.ComponentMobility значение Mobility
2808 Записывает в OutData.PrimitiveLocalToWorld значение GetRenderMatrix()
2809 Записывает в OutData.StaticMeshBounds значение GetStaticMesh()->GetBounds()
2810 Записывает в OutData.NumProxyInstances значение PerInstanceSMData.Num()
2811 Записывает в OutData.NumSourceInstances значение PerInstanceSMData.Num()
2812 Записывает в OutData.NumCustomDataFloats значение NumCustomDataFloats
2815 Записывает в OutData.BuildChangeSet значение [this](FISMInstanceUpdateChangeSet &ChangeSet) { BuildInstanceDataDeltaChangeSetCommon(ChangeSet); const bool bUpdateConservativeBounds = bUseConservativeBounds && GConservativeBoundsThreshold >= 0 && PerInstanceSMData.Num() > GConservativeBoundsThreshold; if (bUpdateConservativeBounds) { if (ChangeSet.IsFullUpdate()) { CachedConservativeInstanceBounds.Init(); } else if (!CachedConservativeInstanceBounds.IsValid && !Bounds.GetBox().GetSize().IsZero()) { // Initialize to current bounds in local space. CachedConservativeInstanceBounds = Bounds.GetBox().TransformBy(GetComponentTransform().Inverse()); } // Use the variation of SetInstanceTransforms() that updates the conservative bounds. // Do this here, rather than in a separate loop, to take advantage of the fact that we are already iterating over the transform data. ChangeSet.SetInstanceTransforms(MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform), GetStaticMesh()->GetBounds().GetBox(), CachedConservativeInstanceBounds); } else { CachedConservativeInstanceBounds.Init(); ChangeSet.SetInstanceTransforms(MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform)); } ChangeSet.SetInstancePrevTransforms(MakeArrayView(PerInstancePrevTransform)); }
```

<a id="sym-1329647"></a>

## UInstancedStaticMeshComponent::BuildComponentInstanceData::__anon1719e4660802

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2816 · function

```
UInstancedStaticMeshComponent::BuildComponentInstanceData::__anon1719e4660802(FISMInstanceUpdateChangeSet &ChangeSet)
```

Лямбда AST · строки 2816–2844

```
2815 Захват лямбды — [this]
2817 Вызывает BuildInstanceDataDeltaChangeSetCommon(ChangeSet)
2819 Объявляет — const bool bUpdateConservativeBounds = bUseConservativeBounds && GConservativeBoundsThreshold >= 0 && PerInstanceSMData.Num() > GConservativeBoundsThreshold;
2820 Если (bUpdateConservativeBounds)
2822   Если (ChangeSet.IsFullUpdate())
2824     Вызывает CachedConservativeInstanceBounds.Init()
2826   Иначе
2826     Если (!CachedConservativeInstanceBounds.IsValid && !Bounds.GetBox().GetSize().IsZero())
2829       Записывает в CachedConservativeInstanceBounds значение Bounds.GetBox().TransformBy(GetComponentTransform().Inverse())
2834   Вызывает ChangeSet.SetInstanceTransforms(MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform), GetStaticMesh()->GetBounds().GetBox(), CachedConservativeInstanceBounds)
2836 Иначе
2838   Вызывает CachedConservativeInstanceBounds.Init()
2840   Вызывает ChangeSet.SetInstanceTransforms(MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform))
2843 Вызывает ChangeSet.SetInstancePrevTransforms(MakeArrayView(PerInstancePrevTransform))
```

<a id="sym-1329648"></a>

## UInstancedStaticMeshComponent::InitInstanceBody

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2847 · function

```
void UInstancedStaticMeshComponent::InitInstanceBody(int32 InstanceIdx,FBodyInstance * InstanceBodyInstance,FBodyInstance * ReferenceBodyInstance,bool bRuntimeBodyInstance,UBodySetup * BodySetup)
```

AST с фрагментами · строки 2847–2866

```
2849 Если (!GetStaticMesh())
2851   Вызывает UE_LOGF(LogStaticMesh, Warning, "Unable to create a body instance for %ls in Actor %ls. No StaticMesh set.", *GetName(), GetOwner() ? *GetOwner()->GetName() : TEXT("?"))
2852   Завершает вызов без значения
2855 Вызывает check(InstanceIdx < PerInstanceSMData.Num())
2856 Вызывает check(InstanceIdx < InstancePhysicsBodies->Num())
2857 Вызывает check(InstanceBodyInstance)
2858 Вызывает check(ReferenceBodyInstance)
2859 Вызывает check(BodySetup)
2861 Объявляет — const FTransform InstanceTransform = FTransform(PerInstanceSMData[InstanceIdx].Transform) * GetComponentTransform();
2862 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InstancePhysicsBodies->InitInstanceBody(InstanceBodyInstance, ReferenceBodyInstance, InstanceIdx, InstanceTransform, bRuntimeBodyInstance, BodySetup);
2865 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1329649"></a>

## UInstancedStaticMeshComponent::InitInstanceBody

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2868 · function

```
void UInstancedStaticMeshComponent::InitInstanceBody(int32 InstanceIdx,FBodyInstance * InstanceBodyInstance)
```

AST с фрагментами · строки 2868–2873

```
2870 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitInstanceBody(InstanceIdx, InstanceBodyInstance, &BodyInstance, false, GetBodySetup());
2872 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1329650"></a>

## UInstancedStaticMeshComponent::CreateAllInstanceBodies

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2875 · function

```
void UInstancedStaticMeshComponent::CreateAllInstanceBodies()
```

AST с фрагментами · строки 2875–2904

```
2877 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::CreateAllInstanceBodies)
2878 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UInstancedStaticMeshComponent_CreateAllInstanceBodies)
2879 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UInstancedStaticMeshComponent_CreateAllInstanceBodies)
2880 Фрагмент с неоднозначным синтаксисом — STAT(FScopeCycleCounter Context(StatId);) const
2882 Объявляет — int32 NumBodies = PerInstanceSMData.Num();
2884 Объявляет — UBodySetup* BodySetup = GetBodySetup();
2885 Если (!BodySetup)
2887   Вызывает UE_LOGF(LogStaticMesh, Warning, "Instance Static Mesh Component unable to create InstanceBodies!")
2888   Завершает вызов без значения
2891 Объявляет — TArray<FTransform> WorldTransforms;
2892 Вызывает WorldTransforms.SetNumUninitialized(NumBodies)
2893 Цикл — for (int32 i = 0; i < NumBodies; ++i)
2895   Записывает в WorldTransforms[i] значение FTransform(PerInstanceSMData[i].Transform) * GetComponentTransform()
2898 Ветка препроцессора — #if WITH_EDITOR
2899   Объявляет — const bool bSkipWalkableSlopeOverride = bWalkableSlopeOverrideCachedGT;
2900   Ветка препроцессора — #else
2901     Объявляет — constexpr bool bSkipWalkableSlopeOverride = false;
2903 Вызывает InstancePhysicsBodies->CreateAll(WorldTransforms, bSkipWalkableSlopeOverride)
```

<a id="sym-1329651"></a>

## UInstancedStaticMeshComponent::ClearAllInstanceBodies

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2906 · function

```
void UInstancedStaticMeshComponent::ClearAllInstanceBodies()
```

AST с фрагментами · строки 2906–2913

```
2908 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::ClearAllInstanceBodies)
2909 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UInstancedStaticMeshComponent_ClearAllInstanceBodies)
2910 Фрагмент с неоднозначным синтаксисом — STAT(FScopeCycleCounter Context(StatId);)
2912 Вызывает InstancePhysicsBodies->ClearAll()
```

<a id="sym-1329652"></a>

## UInstancedStaticMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2916 · function

```
void UInstancedStaticMeshComponent::OnCreatePhysicsState()
```

AST с фрагментами · строки 2916–2936

```
2918 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::OnCreatePhysicsState)
2919 Вызывает check(InstancePhysicsBodies->Num() == 0)
2921 Объявляет — FPhysScene* PhysScene = GetWorld()->GetPhysicsScene();
2923 Если (!PhysScene)
2925   Завершает вызов без значения
2929 Вызывает CreateAllInstanceBodies()
2931 Вызывает USceneComponent::OnCreatePhysicsState()
2935 Записывает в bNavigationRelevant значение IsNavigationRelevant()
```

<a id="sym-1329653"></a>

## UInstancedStaticMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2938 · function

```
void UInstancedStaticMeshComponent::OnDestroyPhysicsState()
```

AST · строки 2938–2949

```
2940 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::OnDestroyPhysicsState)
2941 Вызывает USceneComponent::OnDestroyPhysicsState()
2944 Вызывает ClearAllInstanceBodies()
2948 Записывает в bNavigationRelevant значение IsNavigationRelevant()
```

<a id="sym-1329654"></a>

## UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2951 · function

```
void UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 2951–2968

```
2953 Вызывает USceneComponent::OnAsyncDestroyPhysicsStateBegin_GameThread(OutRootedObjects)
2957 Если (BodyInstance.bNotifyRigidBodyCollision)
2959   Если (FPhysScene* PhysScene = GetWorld()->GetPhysicsScene())
2961     Вызывает PhysScene->UnRegisterForCollisionEvents(this)
2965 Вызывает InstancePhysicsBodies->BeginAsyncDestroy()
2967 Записывает в bNavigationRelevant значение IsNavigationRelevant()
```

<a id="sym-1329655"></a>

## UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2971 · function

```
void UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 2971–2987

```
2977 Если (UBodySetup* BodySetup = GetBodySetup())
2979   Если (!BodyInstance.GetOverrideWalkableSlopeOnInstance())
2981     Вызывает BodyInstance.SetWalkableSlopeOverride(BodySetup->WalkableSlopeOverride, false)
2984 Записывает в bWalkableSlopeOverrideCachedGT значение true
2986 Вызывает Super::OnAsyncCreatePhysicsStateBegin_GameThread(OutRootedObjects)
```

<a id="sym-1329656"></a>

## UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 2990 · function

```
void UInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 2990–3005

```
2992 Вызывает Super::OnAsyncCreatePhysicsStateEnd_GameThread()
2994 Ветка препроцессора — #if WITH_EDITOR
2995   Записывает в bWalkableSlopeOverrideCachedGT значение false
2998 Перебор — for (FBodyInstance* Body : *InstancePhysicsBodies)
3000   Если (Body)
3002     Вызывает Body->ClearCachedPhysicsCreationInputs()
```

<a id="sym-1329657"></a>

## UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3007 · function

```
bool UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

AST · строки 3007–3014

```
3009 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState)
3010 Вызывает USceneComponent::OnAsyncDestroyPhysicsState(Timeout)
3012 Вызывает InstancePhysicsBodies->AsyncDestroy()
3013 Возвращает true
```

<a id="sym-1329658"></a>

## UInstancedStaticMeshComponent::GetPhysicsObjectById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3016 · function

```
Chaos::FPhysicsObject * UInstancedStaticMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

Возвращает результат InstancePhysicsBodies->GetPhysicsObjectById с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3016–3019

```
3018 Возвращает InstancePhysicsBodies->GetPhysicsObjectById(Id)
```

<a id="sym-1329659"></a>

## UInstancedStaticMeshComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3021 · function

```
TArray<Chaos::FPhysicsObject * > UInstancedStaticMeshComponent::GetAllPhysicsObjects() const
```

Возвращает результат InstancePhysicsBodies->GetAllPhysicsObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3021–3024

```
3023 Возвращает InstancePhysicsBodies->GetAllPhysicsObjects()
```

<a id="sym-1329660"></a>

## UInstancedStaticMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3026 · function

```
bool UInstancedStaticMeshComponent::CanEditSimulatePhysics()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3026–3030

```
3029 Возвращает false
```

<a id="sym-1329661"></a>

## FBoundsCacheElement::GetHash

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3032 · function

```
uint32 FBoundsCacheElement::GetHash(const FTransform & InBoundTransform,const FBox & InInstanceBounds)
```

AST · строки 3032–3046

```
3035 Объявляет — FVector Translation = InBoundTransform.GetTranslation();
3036 Объявляет — FQuat Rotation = InBoundTransform.GetRotation();
3037 Объявляет — FVector Scale3D = InBoundTransform.GetScale3D();
3039 Объявляет — uint64 Hash = 0;
3040 Записывает в Hash значение CityHash64WithSeed((const char*)&Translation, sizeof(Translation), Hash)
3041 Записывает в Hash значение CityHash64WithSeed((const char*)&Rotation, sizeof(Rotation), Hash)
3042 Записывает в Hash значение CityHash64WithSeed((const char*)&Scale3D, sizeof(Scale3D), Hash)
3043 Записывает в Hash значение CityHash64WithSeed((const char*)&InInstanceBounds.Min, sizeof(InInstanceBounds.Min), Hash)
3044 Записывает в Hash значение CityHash64WithSeed((const char*)&InInstanceBounds.Max, sizeof(InInstanceBounds.Max), Hash)
3045 Возвращает static_cast<uint32>(Hash) ^ static_cast<uint32>(Hash >> 32)
```

<a id="sym-1329662"></a>

## UInstancedStaticMeshComponent::InvalidateCachedBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3048 · function

```
void UInstancedStaticMeshComponent::InvalidateCachedBounds()
```

AST · строки 3048–3055

```
3050 Операция — static_assert(UE_ARRAY_COUNT(CachedBounds) == int32(EBoundsCacheType::Count));
3051 Цикл — for (int i = 0; i < (int)EBoundsCacheType::Count; ++i)
3053   Вызывает CachedBounds[i].Invalidate()
```

<a id="sym-1329663"></a>

## UInstancedStaticMeshComponent::CalcBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3057 · function

```
FBoxSphereBounds UInstancedStaticMeshComponent::CalcBounds(const FTransform & InBoundTransform) const
```

AST · строки 3057–3064

```
3059 Объявляет — EBoundsCacheType Type = bIsUpdatingBounds ? EBoundsCacheType::Component : InBoundTransform.Equals(FTransform::Identity) ? EBoundsCacheType::Local : EBoundsCacheType::Other;
3060 Объявляет — FBoxSphereBounds NewBounds = GetOrCalcBounds(InBoundTransform, Type);
3061 Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
3062 Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
3063 Возвращает NewBounds
```

<a id="sym-1329664"></a>

## UInstancedStaticMeshComponent::CalcAndCacheNavigationBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3066 · function

```
void UInstancedStaticMeshComponent::CalcAndCacheNavigationBounds()
```

AST · строки 3066–3069

```
3068 Вызывает GetOrCalcBounds(GetComponentTransform(), EBoundsCacheType::Navigation)
```

<a id="sym-1329665"></a>

## UInstancedStaticMeshComponent::GetOrCalcBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3071 · function

```
FBoxSphereBounds UInstancedStaticMeshComponent::GetOrCalcBounds(const FTransform & InBoundTransform,EBoundsCacheType InType) const
```

AST · строки 3071–3117

```
3073 Если (GetStaticMesh() && PerInstanceSMData.Num() > 0)
3075   Объявляет — const FBox InstanceBounds = (InType == EBoundsCacheType::Navigation) ? GetInstanceNavigationBounds() : GetStaticMesh()->GetBounds().GetBox();
3076   Если (InstanceBounds.IsValid)
3078     Объявляет — const UWorld* const World = GetWorld();
3079     Объявляет — const bool bIsGameWorld = World && World->IsGameWorld();
3080     Объявляет — const bool bShouldCache = InType != EBoundsCacheType::Other && (IsRegistered() || bIsGameWorld);
3081     Если (!bShouldCache)
3083       Объявляет — FBoxSphereBounds Value = CalcBoundsImpl(InBoundTransform, InstanceBounds);
3084       Если (InType == EBoundsCacheType::Navigation)
3087         Вызывает CachedBounds[(int32)EBoundsCacheType::Navigation].CacheValue(Value)
3089       Возвращает Value
3092     Объявляет — const uint32 Hash = FBoundsCacheElement::GetHash(InBoundTransform, InstanceBounds);
3093     Объявляет — int32 TypeAsInt = (int32)InType;
3094     Объявляет — FBoundsCacheElement& TargetBounds = CachedBounds[TypeAsInt];
3095     Если (TargetBounds != Hash)
3097       Цикл — for (int32 TypeIndex = 0; TypeIndex < (int32)EBoundsCacheType::Count; ++TypeIndex)
3099         Если ((TypeIndex != TypeAsInt) && CachedBounds[TypeIndex] == Hash)
3101           Записывает в TargetBounds значение CachedBounds[TypeIndex]
3102           Возвращает TargetBounds.GetValue()
3105       Вызывает TargetBounds.CacheValue(CalcBoundsImpl(InBoundTransform, InstanceBounds), Hash)
3107     Возвращает TargetBounds.GetValue()
3110 Объявляет — FBoxSphereBounds Value(InBoundTransform.GetLocation(), FVector::ZeroVector, 0.f);
3111 Если (InType == EBoundsCacheType::Navigation)
3114   Вызывает CachedBounds[(int32)EBoundsCacheType::Navigation].CacheValue(Value)
3116 Возвращает Value
```

<a id="sym-1329666"></a>

## UInstancedStaticMeshComponent::CalcBoundsImpl

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3120 · function

```
FBoxSphereBounds UInstancedStaticMeshComponent::CalcBoundsImpl(const FTransform & BoundTransform,bool bForNavigation) const
```

AST · строки 3120–3131

```
3122 Если (GetStaticMesh() && PerInstanceSMData.Num() > 0)
3124   Объявляет — const FBox InstanceBounds = bForNavigation ? GetInstanceNavigationBounds() : GetStaticMesh()->GetBounds().GetBox();
3125   Если (InstanceBounds.IsValid)
3127     Возвращает CalcBoundsImpl(BoundTransform, InstanceBounds)
3130 Возвращает FBoxSphereBounds(BoundTransform.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-1329667"></a>

## UInstancedStaticMeshComponent::CalcBoundsImpl

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3133 · function

```
FBoxSphereBounds UInstancedStaticMeshComponent::CalcBoundsImpl(const FTransform & BoundTransform,const FBox & InstanceBounds) const
```

AST · строки 3133–3144

```
3135 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::CalcBoundsImpl)
3136 Вызывает check(PerInstanceSMData.Num() > 0)
3137 Объявляет — const FMatrix BoundTransformMatrix = BoundTransform.ToMatrixWithScale();
3138 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
3139 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PerInstanceSMData.Num(); InstanceIndex++)
3141   Обновляет BoundsBuilder операцией += с InstanceBounds.TransformBy(PerInstanceSMData[InstanceIndex].Transform * BoundTransformMatrix)
3143 Возвращает BoundsBuilder
```

<a id="sym-1329668"></a>

## UInstancedStaticMeshComponent::UpdateBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3146 · function

```
void UInstancedStaticMeshComponent::UpdateBounds()
```

AST · строки 3146–3178

```
3148 Ветка препроцессора — #if WITH_EDITOR
3153   Если (IsCompiling())
3156     Завершает вызов без значения
3159 Вызывает FGuardValue_Bitfield(bIsUpdatingBounds, true)
3161 Если (GetNumRenderInstances() == 0)
3163   Записывает в Bounds значение FBoxSphereBounds(GetComponentTransform().GetLocation(), FVector::ZeroVector, 0.f)
3165 Иначе
3165   Если (bUseConservativeBounds && CachedConservativeInstanceBounds.IsValid)
3167     Записывает в Bounds значение CachedConservativeInstanceBounds.TransformBy(GetComponentTransform())
3169   Иначе
3171     Вызывает Super::UpdateBounds()
3174 Если (bCanEverAffectNavigation && (IsRegistered() || IsPreRegistering()))
3176   Вызывает GetOrCalcBounds(GetComponentTransform(), EBoundsCacheType::Navigation)
```

<a id="sym-1329669"></a>

## UInstancedStaticMeshComponent::GetStaticLightingInfo

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3181 · function

```
void UInstancedStaticMeshComponent::GetStaticLightingInfo(FStaticLightingPrimitiveInfo & OutPrimitiveInfo,const TArray<ULightComponent * > & InRelevantLights,const FLightingBuildOptions & Options)
```

AST · строки 3181–3280

```
3183 Если (HasValidSettingsForStaticLighting(false))
3186   Вызывает UpdateStaticLightingData()
3187   Вызывает UpdateMapBuildDataId()
3190   Объявляет — int32 LightMapWidth = 0;
3191   Объявляет — int32 LightMapHeight = 0;
3192   Вызывает GetLightMapResolution(LightMapWidth, LightMapHeight)
3194   Объявляет — bool bFit = false;
3195   Объявляет — bool bReduced = false;
3196   Цикл с условием — while (1)
3198     Объявляет — const int32 OneLessThanMaximumSupportedResolution = 1 << (GMaxTextureMipCount - 2);
3200     Объявляет — const int32 MaxInstancesInMaxSizeLightmap = (OneLessThanMaximumSupportedResolution / LightMapWidth) * ((OneLessThanMaximumSupportedResolution / 2) / LightMapHeight);
3201     Если (PerInstanceSMData.Num() > MaxInstancesInMaxSizeLightmap)
3203       Если (LightMapWidth < 4 || LightMapHeight < 4)
3205         Выходит из ближайшего цикла или switch — break;
3207       Обновляет LightMapWidth операцией /= с 2
3208       Обновляет LightMapHeight операцией /= с 2
3209       Записывает в bReduced значение true
3211     Иначе
3213       Записывает в bFit значение true
3214       Выходит из ближайшего цикла или switch — break;
3218   Если (!bFit)
3220     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "FailedStaticLightingWarning", "The total lightmap size for this InstancedStaticMeshComponent is too big no matter how much we reduce the per-instance size, the number of mesh instances in this component must be reduced")))
3223     Завершает вызов без значения
3225   Если (bReduced)
3227     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "ReducedStaticLightingWarning", "The total lightmap size for this InstancedStaticMeshComponent was too big and it was automatically reduced. Consider reducing the component's lightmap resolution or number of mesh instances in this component")))
3232   Объявляет — const int32 LightMapSize = GetWorld()->GetWorldSettings()->PackedLightAndShadowMapTextureSize;
3233   Объявляет — const int32 MaxInstancesInDefaultSizeLightmap = (LightMapSize / LightMapWidth) * ((LightMapSize / 2) / LightMapHeight);
3234   Если (PerInstanceSMData.Num() > MaxInstancesInDefaultSizeLightmap)
3236     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "LargeStaticLightingWarning", "The total lightmap size for this InstancedStaticMeshComponent is large, consider reducing the component's lightmap resolution or number of mesh instances in this component")))
3243   Если (!GetStaticMesh()->CanLODsShareStaticLighting())
3246     Вызывает FMessageLog("LightingResults").Message(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedStaticMesh", "UniqueStaticLightingForLODWarning", "Instanced meshes don't yet support unique static lighting for each LOD. Lighting on LOD 1+ may be incorrect unless lightmap UVs are the same for all LODs.")))
3252   Объявляет — int32 NumLODs = 1;
3254   Вызывает CachedMappings.Reset(PerInstanceSMData.Num() * NumLODs)
3255   Вызывает CachedMappings.AddZeroed(PerInstanceSMData.Num() * NumLODs)
3257   Записывает в NumPendingLightmaps значение 0
3259   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; LODIndex++)
3261     Объявляет — const FStaticMeshLODResources& LODRenderData = GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
3263     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PerInstanceSMData.Num(); InstanceIndex++)
3265       Объявляет — auto* StaticLightingMesh = new FStaticLightingMesh_InstancedStaticMesh(this, LODIndex, InstanceIndex, InRelevantLights);
3266       Вызывает OutPrimitiveInfo.Meshes.Add(StaticLightingMesh)
3268       Объявляет — auto* InstancedMapping = new FStaticLightingTextureMapping_InstancedStaticMesh(this, LODIndex, InstanceIndex, StaticLightingMesh, LightMapWidth, LightMapHeight, GetStaticMesh()->GetLightMapCoordinateIndex(), true);
3269       Вызывает OutPrimitiveInfo.Mappings.Add(InstancedMapping)
3271       Записывает в CachedMappings[LODIndex * PerInstanceSMData.Num() + InstanceIndex].Mapping значение InstancedMapping
3272       Операция — NumPendingLightmaps++
3276     Записывает в LightMapWidth значение FMath::Max(LightMapWidth / 2, 4)
3277     Записывает в LightMapHeight значение FMath::Max(LightMapHeight / 2, 4)
```

<a id="sym-1329670"></a>

## FStaticLightingTextureMapping_InstancedStaticMesh::Serialize

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3282 · function

```
void FStaticLightingTextureMapping_InstancedStaticMesh::Serialize(FArchive & Ar)
```

AST · строки 3282–3298

```
3284 Вызывает FStaticMeshStaticLightingTextureMapping::Serialize(Ar)
3286 Операция — Ar << InstanceIndex
3287 Объявляет — bool bHasQuantizedData = QuantizedData != nullptr;
3288 Операция — Ar << bHasQuantizedData
3289 Если (bHasQuantizedData)
3291   Если (Ar.IsLoading())
3293     Записывает в QuantizedData значение TUniquePtr<FQuantizedLightmapData>(new FQuantizedLightmapData)
3296   Вызывает QuantizedData->Serialize(Ar)
```

<a id="sym-1329671"></a>

## UInstancedStaticMeshComponent::ApplyLightMapping

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3301 · function

```
void UInstancedStaticMeshComponent::ApplyLightMapping(FStaticLightingTextureMapping_InstancedStaticMesh * InMapping,const FStaticLightingBuildContext * LightingContext)
```

AST · строки 3301–3407

```
3303 Объявляет — const bool bUseVirtualTextures = UseVirtualTextureLightmap(GMaxRHIShaderPlatform);
3306 Объявляет — uint32 Index = (InMapping->GetLODIndex() * PerInstanceSMData.Num()) + InMapping->InstanceIndex;
3307 Записывает в CachedMappings[Index].Mapping значение InMapping
3309 Операция — NumPendingLightmaps--
3311 Если (NumPendingLightmaps == 0)
3317   Объявляет — TArray<TUniquePtr<FQuantizedLightmapData>> AllQuantizedData;
3318   Перебор — for (auto& MappingInfo : CachedMappings)
3320     Объявляет — FStaticLightingTextureMapping_InstancedStaticMesh* Mapping = MappingInfo.Mapping;
3321     Вызывает AllQuantizedData.Add(MoveTemp(Mapping->QuantizedData))
3324   Объявляет — bool bNeedsShadowMap = false;
3325   Объявляет — TArray<TMap<ULightComponent*, TUniquePtr<FShadowMapData2D>>> AllShadowMapData;
3326   Перебор — for (auto& MappingInfo : CachedMappings)
3328     Объявляет — FStaticLightingTextureMapping_InstancedStaticMesh* Mapping = MappingInfo.Mapping;
3329     Записывает в bNeedsShadowMap значение bNeedsShadowMap || (Mapping->ShadowMapData.Num() > 0)
3330     Вызывает AllShadowMapData.Add(MoveTemp(Mapping->ShadowMapData))
3333   Объявляет — UStaticMesh* ResolvedMesh = GetStaticMesh();
3334   Если (LODData.Num() != ResolvedMesh->GetNumLODs())
3336     Вызывает MarkPackageDirty()
3340   Вызывает SetLODDataCount(ResolvedMesh->GetNumLODs(), ResolvedMesh->GetNumLODs())
3341   Объявляет — FStaticMeshComponentLODInfo& LODInfo = LODData[0];
3344   Если (LODInfo.CreateMapBuildDataId(0))
3346     Вызывает MarkPackageDirty()
3349   Объявляет — UMapBuildDataRegistry* Registry = LightingContext->GetOrCreateRegistryForActor(GetOwner());
3350   Объявляет — FMeshMapBuildData& MeshBuildData = Registry->AllocateMeshBuildData(LODInfo.MapBuildDataId, true);
3352   Вызывает MeshBuildData.PerInstanceLightmapData.Empty(AllQuantizedData.Num())
3353   Вызывает MeshBuildData.PerInstanceLightmapData.AddZeroed(AllQuantizedData.Num())
3357   Объявляет — const ELightMapPaddingType PaddingType = GAllowLightmapPadding ? LMPT_NormalPadding : LMPT_NoPadding;
3358   Объявляет — TArray<TMap<ULightComponent*, TUniquePtr<FShadowMapData2D>>> EmptyShadowMapData;
3359   Объявляет — TRefCountPtr<FLightMap2D> NewLightMap = FLightMap2D::AllocateInstancedLightMap(Registry, this, MoveTemp(AllQuantizedData), bUseVirtualTextures ? MoveTemp(AllShadowMapData) : MoveTemp(EmptyShadowMapData), Registry, LODInfo.MapBuildDataId, Bounds, PaddingType, LMF_Streamed);
3365   Объявляет — TRefCountPtr<FShadowMap2D> NewShadowMap = (bNeedsShadowMap && !bUseVirtualTextures) ? FShadowMap2D::AllocateInstancedShadowMap(Registry, this, MoveTemp(AllShadowMapData), Registry, LODInfo.MapBuildDataId, Bounds, PaddingType, SMF_Streamed) : nullptr;
3369   Записывает в MeshBuildData.LightMap значение NewLightMap
3370   Записывает в MeshBuildData.ShadowMap значение NewShadowMap
3374   Объявляет — TSet<FGuid> RelevantLights;
3375   Объявляет — TSet<FGuid> PossiblyIrrelevantLights;
3376   Перебор — for (auto& MappingInfo : CachedMappings)
3378     Перебор — for (FGuid LightGuid : MappingInfo.Mapping->Mesh->RelevantLightsGuid)
3381       Объявляет — const bool bIsInLightMap = MeshBuildData.LightMap && MeshBuildData.LightMap->LightGuids.Contains(LightGuid);
3384       Объявляет — const bool bIsInShadowMap = MeshBuildData.ShadowMap && MeshBuildData.ShadowMap->LightGuids.Contains(LightGuid);
3387       Если (!bIsInLightMap && !bIsInShadowMap && !RelevantLights.Contains(LightGuid))
3389         Вызывает PossiblyIrrelevantLights.Add(LightGuid)
3393       Если (bIsInLightMap || bIsInShadowMap)
3395         Вызывает RelevantLights.Add(LightGuid)
3396         Вызывает PossiblyIrrelevantLights.Remove(LightGuid)
3401   Записывает в MeshBuildData.IrrelevantLights значение PossiblyIrrelevantLights.Array()
3403   Вызывает PrimitiveInstanceDataManager.BakedLightingDataChangedAll()
3405   Вызывает MarkRenderStateDirty()
```

<a id="sym-1329672"></a>

## UInstancedStaticMeshComponent::GetStreamingBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3409 · function

```
FBox UInstancedStaticMeshComponent::GetStreamingBounds() const
```

AST · строки 3409–3412

```
3411 Возвращает (GetStaticMesh() && PerInstanceSMData.Num()) ? Super::GetStreamingBounds() : FBox(ForceInit)
```

<a id="sym-1329673"></a>

## UInstancedStaticMeshComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3415 · function

```
void UInstancedStaticMeshComponent::PropagateLightingScenarioChange()
```

AST · строки 3415–3420

```
3417 Объявляет — FComponentRecreateRenderStateContext Context(this);
3419 Вызывает PrimitiveInstanceDataManager.BakedLightingDataChangedAll()
```

<a id="sym-1329674"></a>

## UInstancedStaticMeshComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3422 · function

```
void UInstancedStaticMeshComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

AST · строки 3422–3431

```
3424 Вызывает Super::GetLightAndShadowMapMemoryUsage(LightMapMemoryUsage, ShadowMapMemoryUsage)
3426 Объявляет — int32 NumInstances = PerInstanceSMData.Num();
3429 Обновляет LightMapMemoryUsage операцией *= с NumInstances
3430 Обновляет ShadowMapMemoryUsage операцией *= с NumInstances
```

<a id="sym-1329675"></a>

## operator <<

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3440 · function

```
FArchive & operator <<(FArchive & Ar,FInstancedStaticMeshInstanceData_DEPRECATED & InstanceData)
```

Границы Ctags · строки 3440–3445

```
3443 Операция — Ar << InstanceData.Transform << InstanceData.LightmapUVBias << InstanceData.ShadowmapUVBias
3444 Возвращает Ar
```

<a id="sym-1329676"></a>

## NeedRenderDataForTargetPlatform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3448 · function

```
bool NeedRenderDataForTargetPlatform(const ITargetPlatform * TargetPlatform)
```

AST · строки 3448–3462

```
3450 Ветка препроцессора — #if WITH_EDITOR
3451   Объявляет — const UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(TargetPlatform->IniPlatformName());
3452   Если (DeviceProfile)
3454     Объявляет — int32 CVarFoliageSaveRenderData = 1;
3455     Если (DeviceProfile->GetConsolidatedCVarValue(TEXT("foliage.SaveRenderData"), CVarFoliageSaveRenderData))
3457       Возвращает CVarFoliageSaveRenderData != 0
3461 Возвращает true
```

<a id="sym-1329677"></a>

## UInstancedStaticMeshComponent::SerializeRenderData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3464 · function

```
void UInstancedStaticMeshComponent::SerializeRenderData(FArchive & Ar)
```

AST · строки 3464–3482

```
3466 Если (Ar.IsLoading())
3468   Вызывает PrimitiveInstanceDataManager.ReadCookedRenderData(Ar)
3470 Иначе
3470   Если (Ar.IsSaving())
3472     Ветка препроцессора — #if WITH_EDITOR
3473       Объявляет — FInstanceUpdateComponentDesc ComponentData;
3474       Если (GetStaticMesh() != nullptr)
3476         Вызывает UpdateComponentToWorld()
3477         Вызывает BuildComponentInstanceData(GMaxRHIShaderPlatform, ComponentData)
3479       Вызывает PrimitiveInstanceDataManager.WriteCookedRenderData(Ar, MoveTemp(ComponentData), MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform))
```

<a id="sym-1329678"></a>

## UInstancedStaticMeshComponent::ApplyInheritedPerInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3484 · function

```
void UInstancedStaticMeshComponent::ApplyInheritedPerInstanceData(const UInstancedStaticMeshComponent * InArchetype)
```

AST · строки 3484–3490

```
3486 Вызывает check(InArchetype)
3487 Записывает в PerInstanceSMData значение InArchetype->PerInstanceSMData
3488 Записывает в PerInstanceSMCustomData значение InArchetype->PerInstanceSMCustomData
3489 Записывает в NumCustomDataFloats значение InArchetype->NumCustomDataFloats
```

<a id="sym-1329679"></a>

## UInstancedStaticMeshComponent::ShouldInheritPerInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3492 · function

```
bool UInstancedStaticMeshComponent::ShouldInheritPerInstanceData() const
```

AST · строки 3492–3495

```
3494 Возвращает ShouldInheritPerInstanceData(Cast<UInstancedStaticMeshComponent>(GetArchetype()))
```

<a id="sym-1329680"></a>

## UInstancedStaticMeshComponent::ShouldInheritPerInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3497 · function

```
bool UInstancedStaticMeshComponent::ShouldInheritPerInstanceData(const UInstancedStaticMeshComponent * InArchetype) const
```

AST · строки 3497–3500

```
3499 Возвращает (bInheritPerInstanceData || !bEditableWhenInherited) && InArchetype && InArchetype->IsInBlueprint() && !IsTemplate()
```

<a id="sym-1329681"></a>

## UInstancedStaticMeshComponent::PreSave

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3502 · function

```
void UInstancedStaticMeshComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 3502–3522

```
3504 Вызывает Super::PreSave(ObjectSaveContext)
3506 Если (!IsTemplate() && IsRegistered())
3508   Вызывает GetOrCalcBounds(FTransform::Identity, EBoundsCacheType::Local)
3509   Вызывает GetOrCalcBounds(GetComponentTransform(), EBoundsCacheType::Component)
3510   Вызывает GetOrCalcBounds(GetComponentTransform(), EBoundsCacheType::Navigation)
3512 Иначе
3514   Вызывает InvalidateCachedBounds()
3517 Если (!IsTemplate())
3519   Объявляет — const bool bUseRandomSeedValue = !ObjectSaveContext.IsCooking();
3520   Вызывает InitializeInstancingRandomSeed(bUseRandomSeedValue)
```

<a id="sym-1329682"></a>

## UInstancedStaticMeshComponent::Serialize

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3524 · function

```
void UInstancedStaticMeshComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 3524–3619

```
3526 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
3527 Вызывает Super::Serialize(Ar)
3529 Вызывает Ar.UsingCustomVersion(FMobileObjectVersion::GUID)
3530 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
3531 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
3532 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
3534 Объявляет — bool bCooked = Ar.IsCooking();
3535 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SerializeInstancedStaticMeshRenderData || Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::SerializeInstancedStaticMeshRenderData)
3537   Операция — Ar << bCooked
3541 Объявляет — const UInstancedStaticMeshComponent* Archetype = Cast<UInstancedStaticMeshComponent>(GetArchetype());
3542 Объявляет — const bool bInheritSkipSerializationProperties = ShouldInheritPerInstanceData(Archetype) && Ar.IsPersistent();
3545 Объявляет — bool bHasSkipSerializationPropertiesData = !bInheritSkipSerializationProperties;
3546 Если (Ar.IsLoading())
3548   Ветка препроцессора — #if WITH_EDITOR
3549     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ISMComponentEditableWhenInheritedSkipSerialization)
3551       Записывает в bHasSkipSerializationPropertiesData значение true
3553     Фрагмент с неоднозначным синтаксисом — else
3556   Операция — Ar << bHasSkipSerializationPropertiesData
3559 Иначе
3561   Операция — Ar << bHasSkipSerializationPropertiesData
3564 Ветка препроцессора — #if WITH_EDITOR
3565   Если (Ar.IsLoading() && Ar.CustomVer(FMobileObjectVersion::GUID) < FMobileObjectVersion::InstancedStaticMeshLightmapSerialization)
3567     Объявляет — TArray<FInstancedStaticMeshInstanceData_DEPRECATED> DeprecatedData;
3568     Вызывает DeprecatedData.BulkSerialize(Ar)
3569     Вызывает PerInstanceSMData.Reset(DeprecatedData.Num())
3570     Вызывает Algo::Transform(DeprecatedData, PerInstanceSMData, [](const FInstancedStaticMeshInstanceData_DEPRECATED& OldData){ return FInstancedStaticMeshInstanceData(FMatrix(OldData.Transform)); })
3574   Фрагмент с неоднозначным синтаксисом — else
3576 Если (Ar.IsLoading())
3579   Объявляет — TArray<FInstancedStaticMeshInstanceData> TempPerInstanceSMData;
3580   Объявляет — TArray<float> TempPerInstanceSMCustomData;
3581   Если (bHasSkipSerializationPropertiesData)
3583     Вызывает TempPerInstanceSMData.BulkSerialize(Ar, Ar.UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
3584     Если (Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::PerInstanceCustomData)
3586       Вызывает TempPerInstanceSMCustomData.BulkSerialize(Ar)
3591   Если (bInheritSkipSerializationProperties)
3593     Вызывает ApplyInheritedPerInstanceData(Archetype)
3596   Иначе
3596     Если (bHasSkipSerializationPropertiesData)
3598       Записывает в PerInstanceSMData значение MoveTemp(TempPerInstanceSMData)
3599       Записывает в PerInstanceSMCustomData значение MoveTemp(TempPerInstanceSMCustomData)
3602 Иначе
3602   Если (bHasSkipSerializationPropertiesData)
3604     Вызывает PerInstanceSMData.BulkSerialize(Ar, Ar.UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
3605     Вызывает PerInstanceSMCustomData.BulkSerialize(Ar)
3608 Если (bCooked && (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SerializeInstancedStaticMeshRenderData || Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::SerializeInstancedStaticMeshRenderData))
3610   Вызывает SerializeRenderData(Ar)
3613 Ветка препроцессора — #if WITH_EDITOR
3614   Если ( Ar.IsTransacting() )
3616     Операция — Ar << SelectedInstances
```

<a id="sym-1329683"></a>

## UInstancedStaticMeshComponent::Serialize::__anon1719e4660902

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3570 · function

```
UInstancedStaticMeshComponent::Serialize::__anon1719e4660902(const FInstancedStaticMeshInstanceData_DEPRECATED& OldData)
```

Лямбда AST · строки 3570–3572

```
3570 Захват лямбды — []
3571 Возвращает FInstancedStaticMeshInstanceData(FMatrix(OldData.Transform))
```

<a id="sym-1329684"></a>

## UInstancedStaticMeshComponent::PreAllocateInstancesMemory

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3621 · function

```
void UInstancedStaticMeshComponent::PreAllocateInstancesMemory(int32 AddedInstanceCount)
```

AST · строки 3621–3625

```
3623 Вызывает PerInstanceSMData.Reserve(PerInstanceSMData.Num() + AddedInstanceCount)
3624 Вызывает PerInstanceSMCustomData.Reserve(PerInstanceSMCustomData.Num() + AddedInstanceCount * NumCustomDataFloats)
```

<a id="sym-1329685"></a>

## UInstancedStaticMeshComponent::AddInstanceInternal

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3627 · function

```
int32 UInstancedStaticMeshComponent::AddInstanceInternal(int32 InstanceIndex,FInstancedStaticMeshInstanceData * InNewInstanceData,const FTransform & InstanceTransform,bool bWorldSpace)
```

AST · строки 3627–3690

```
3629 Вызывает InvalidateCachedBounds()
3631 Объявляет — FInstancedStaticMeshInstanceData* NewInstanceData = InNewInstanceData;
3633 Вызывает PrimitiveInstanceDataManager.Add(InstanceIndex, NewInstanceData != nullptr)
3635 Если (NewInstanceData == nullptr)
3637   Записывает в NewInstanceData значение &PerInstanceSMData.AddDefaulted_GetRef()
3640 Объявляет — const FTransform LocalTransform = bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform;
3641 Вызывает SetupNewInstanceData(*NewInstanceData, InstanceIndex, LocalTransform)
3644 Вызывает PerInstanceSMCustomData.AddZeroed(NumCustomDataFloats)
3645 Если (bHasPreviousTransforms)
3649   Вызывает PerInstancePrevTransform.Add(NewInstanceData->Transform)
3652 Ветка препроцессора — #if WITH_EDITOR
3653   Если (SelectedInstances.Num())
3655     Вызывает SelectedInstances.Add(false)
3660 Записывает в bNavigationRelevant значение IsNavigationRelevant()
3664 Если (bNavigationRelevant && IsRegistered())
3668   Если (GetInstanceCount() == 1)
3670     Вызывает FNavigationSystem::RegisterComponent(*this)
3673   Если (SupportsPartialNavigationUpdate())
3675     Вызывает PartialNavigationUpdate(InstanceIndex)
3677   Иначе
3679     Вызывает FullNavigationUpdate()
3683 Если (FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.IsBound())
3685   Объявляет — FInstancedStaticMeshDelegates::FInstanceIndexUpdateData IndexUpdate{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Added, InstanceIndex };
3686   Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Broadcast(this, MakeArrayView(&IndexUpdate, 1))
3689 Возвращает InstanceIndex
```

<a id="sym-1329686"></a>

## UInstancedStaticMeshComponent::AddInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3692 · function

```
int32 UInstancedStaticMeshComponent::AddInstance(const FTransform & InstanceTransform,bool bWorldSpace)
```

AST · строки 3692–3695

```
3694 Возвращает AddInstanceInternal(PerInstanceSMData.Num(), nullptr, InstanceTransform, bWorldSpace)
```

<a id="sym-1329687"></a>

## UInstancedStaticMeshComponent::AddInstancesInternal

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3697 · function

```
TArray<int32> UInstancedStaticMeshComponent::AddInstancesInternal(TConstArrayView<FTransform> InstanceTransforms,bool bShouldReturnIndices,bool bWorldSpace,bool bUpdateNavigation)
```

AST · строки 3697–3808

```
3699 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::AddInstancesInternal)
3700 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UInstancedStaticMeshComponent_AddInstancesInternal)
3702 Вызывает InvalidateCachedBounds()
3704 Объявляет — const int32 Count = InstanceTransforms.Num();
3706 Объявляет — TArray<int32> NewInstanceIndices;
3708 Если (bShouldReturnIndices)
3710   Вызывает NewInstanceIndices.Reserve(Count)
3713 Объявляет — int32 InstanceIndex = PerInstanceSMData.Num();
3715 Вызывает PerInstanceSMCustomData.AddZeroed(NumCustomDataFloats * Count)
3717 Ветка препроцессора — #if WITH_EDITOR
3718   Вызывает SelectedInstances.Add(false, Count)
3721 Объявляет — const int32 NumInstances = InstanceIndex + Count;
3722 Вызывает PerInstanceSMData.Reserve(NumInstances)
3724 Если (bHasPreviousTransforms)
3726   Вызывает PerInstancePrevTransform.Reserve(NumInstances)
3731 Записывает в bNavigationRelevant значение NumInstances > 0 && Super::IsNavigationRelevant()
3735 Объявляет — const bool bNavigationUpdateRequired = bUpdateNavigation && bNavigationRelevant && IsRegistered();
3736 Объявляет — const bool bPartialNavigationUpdateRequired = bNavigationUpdateRequired && SupportsPartialNavigationUpdate();
3738 Объявляет — TArray<FTransform> NavigationUpdateTransforms;
3739 Если (bPartialNavigationUpdateRequired)
3741   Вызывает NavigationUpdateTransforms.Reserve(InstanceTransforms.Num())
3744 Объявляет — bool bNeedsNavigationRegistration = false;
3746 Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
3748   Объявляет — FInstancedStaticMeshInstanceData& NewInstanceData = PerInstanceSMData.AddDefaulted_GetRef();
3749   Вызывает PrimitiveInstanceDataManager.Add(PerInstanceSMData.Num() - 1, false)
3751   Объявляет — const FTransform LocalTransform = bWorldSpace ? InstanceTransform.GetRelativeTransform(GetComponentTransform()) : InstanceTransform;
3752   Вызывает SetupNewInstanceData(NewInstanceData, InstanceIndex, LocalTransform)
3754   Если (bHasPreviousTransforms)
3758     Вызывает PerInstancePrevTransform.Emplace(NewInstanceData.Transform)
3761   Если (bShouldReturnIndices)
3763     Вызывает NewInstanceIndices.Add(InstanceIndex)
3766   Если (bNavigationUpdateRequired)
3770     Если (GetInstanceCount() == 1)
3772       Записывает в bNeedsNavigationRegistration значение true
3775     Если (bPartialNavigationUpdateRequired)
3777       Вызывает NavigationUpdateTransforms.Emplace(InstanceTransform)
3781   Если (FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.IsBound())
3783     Объявляет — FInstancedStaticMeshDelegates::FInstanceIndexUpdateData IndexUpdate{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Added, InstanceIndex };
3784     Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Broadcast(this, MakeArrayView(&IndexUpdate, 1))
3787   Операция — ++InstanceIndex
3790 Если (bNavigationUpdateRequired)
3792   Если (bNeedsNavigationRegistration)
3794     Вызывает FNavigationSystem::RegisterComponent(*this)
3797   Если (bPartialNavigationUpdateRequired)
3799     Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
3801   Иначе
3803     Вызывает FullNavigationUpdate()
3807 Возвращает NewInstanceIndices
```

<a id="sym-1329688"></a>

## UInstancedStaticMeshComponent::AddInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3810 · function

```
TArray<int32> UInstancedStaticMeshComponent::AddInstances(const TArray<FTransform> & InstanceTransforms,bool bShouldReturnIndices,bool bWorldSpace,bool bUpdateNavigation)
```

Возвращает результат AddInstancesInternal с аргументами InstanceTransforms, bShouldReturnIndices, bWorldSpace, bUpdateNavigation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3810–3813

```
3812 Возвращает AddInstancesInternal(InstanceTransforms, bShouldReturnIndices, bWorldSpace, bUpdateNavigation)
```

<a id="sym-1329689"></a>

## UInstancedStaticMeshComponent::AddInstancesById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3815 · function

```
TArray<FPrimitiveInstanceId> UInstancedStaticMeshComponent::AddInstancesById(const TArrayView<const FTransform> & InstanceTransforms,bool bWorldSpace,const bool bUpdateNavigation)
```

AST · строки 3815–3822

```
3817 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3818 Объявляет — TArray<FPrimitiveInstanceId> Ids;
3819 Объявляет — TArray<int32> Indices = AddInstancesInternal(InstanceTransforms, true, bWorldSpace, bUpdateNavigation);
3820 Вызывает Algo::Transform(Indices, Ids, [&](int32 Index) { return FPrimitiveInstanceId{PrimitiveInstanceDataManager.IndexToId(Index) }; } )
3821 Возвращает Ids
```

<a id="sym-1329690"></a>

## UInstancedStaticMeshComponent::AddInstancesById::__anon1719e4660a02

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3820 · function

```
UInstancedStaticMeshComponent::AddInstancesById::__anon1719e4660a02(int32 Index)
```

Лямбда AST · строки 3820–3820

```
3820 Захват лямбды — [&]
3820 Возвращает FPrimitiveInstanceId{PrimitiveInstanceDataManager.IndexToId(Index) }
```

<a id="sym-1329691"></a>

## UInstancedStaticMeshComponent::AddInstanceById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3824 · function

```
FPrimitiveInstanceId UInstancedStaticMeshComponent::AddInstanceById(const FTransform & InstanceTransform,bool bWorldSpace)
```

AST · строки 3824–3829

```
3826 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3827 Объявляет — int32 Index = AddInstanceInternal(PerInstanceSMData.Num(), nullptr, InstanceTransform, bWorldSpace);
3828 Возвращает FPrimitiveInstanceId{PrimitiveInstanceDataManager.IndexToId(Index) }
```

<a id="sym-1329692"></a>

## UInstancedStaticMeshComponent::SetCustomDataById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3831 · function

```
void UInstancedStaticMeshComponent::SetCustomDataById(const TArrayView<const FPrimitiveInstanceId> & InstanceIds,TArrayView<const float> CustomDataFloats)
```

AST · строки 3831–3840

```
3833 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3834 Вызывает check(InstanceIds.Num() * NumCustomDataFloats == CustomDataFloats.Num())
3835 Цикл — for (int32 DataIndex = 0; DataIndex < InstanceIds.Num(); ++DataIndex)
3837   Объявляет — FPrimitiveInstanceId Id = InstanceIds[DataIndex];
3838   Вызывает SetCustomData(PrimitiveInstanceDataManager.IdToIndex(Id), MakeArrayView(CustomDataFloats.GetData() + DataIndex * NumCustomDataFloats, NumCustomDataFloats))
```

<a id="sym-1329693"></a>

## UInstancedStaticMeshComponent::SetCustomDataValueById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3842 · function

```
void UInstancedStaticMeshComponent::SetCustomDataValueById(FPrimitiveInstanceId InstanceId,int32 CustomDataIndex,float CustomDataValue)
```

AST · строки 3842–3846

```
3844 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3845 Вызывает SetCustomDataValue(PrimitiveInstanceDataManager.IdToIndex(InstanceId), CustomDataIndex, CustomDataValue)
```

<a id="sym-1329694"></a>

## UInstancedStaticMeshComponent::RemoveInstancesById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3848 · function

```
void UInstancedStaticMeshComponent::RemoveInstancesById(const TArrayView<const FPrimitiveInstanceId> & InstanceIds,const bool bUpdateNavigation)
```

AST · строки 3848–3855

```
3850 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3851 Перебор — for (FPrimitiveInstanceId Id : InstanceIds)
3853   Вызывает RemoveInstanceInternal(PrimitiveInstanceDataManager.IdToIndex(Id), false, true, bUpdateNavigation)
```

<a id="sym-1329695"></a>

## UInstancedStaticMeshComponent::UpdateInstanceTransformById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3857 · function

```
void UInstancedStaticMeshComponent::UpdateInstanceTransformById(FPrimitiveInstanceId InstanceId,const FTransform & NewInstanceTransform,bool bWorldSpace,bool bTeleport)
```

AST · строки 3857–3861

```
3859 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3860 Вызывает UpdateInstanceTransform(PrimitiveInstanceDataManager.IdToIndex(InstanceId), NewInstanceTransform, bWorldSpace, false, bTeleport)
```

<a id="sym-1329696"></a>

## UInstancedStaticMeshComponent::SetPreviousTransformById

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3863 · function

```
void UInstancedStaticMeshComponent::SetPreviousTransformById(FPrimitiveInstanceId InstanceId,const FTransform & NewPrevInstanceTransform,bool bWorldSpace)
```

AST · строки 3863–3876

```
3865 Вызывает check(PrimitiveInstanceDataManager.GetMode() != FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
3866 Вызывает check(bHasPreviousTransforms)
3868 Объявляет — int32 InstanceIndex = PrimitiveInstanceDataManager.IdToIndex(InstanceId);
3872 Объявляет — FTransform LocalPrevTransform = bWorldSpace ? NewPrevInstanceTransform.GetRelativeTransform(GetComponentTransform()) : NewPrevInstanceTransform;
3873 Записывает в PerInstancePrevTransform[InstanceIndex] значение LocalPrevTransform.ToMatrixWithScale()
3875 Вызывает PrimitiveInstanceDataManager.TransformChanged(InstanceId)
```

<a id="sym-1329697"></a>

## UInstancedStaticMeshComponent::IsValidId

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3878 · function

```
bool UInstancedStaticMeshComponent::IsValidId(FPrimitiveInstanceId InstanceId)
```

Возвращает результат PrimitiveInstanceDataManager.IsValidId с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3878–3881

```
3880 Возвращает PrimitiveInstanceDataManager.IsValidId(InstanceId)
```

<a id="sym-1329698"></a>

## UInstancedStaticMeshComponent::SetHasPerInstancePrevTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3883 · function

```
void UInstancedStaticMeshComponent::SetHasPerInstancePrevTransforms(bool bInHasPreviousTransforms)
```

AST · строки 3883–3899

```
3885 Если (bInHasPreviousTransforms != bHasPreviousTransforms)
3887   Записывает в bHasPreviousTransforms значение bInHasPreviousTransforms
3889   Если (!bHasPreviousTransforms)
3891     Вызывает PerInstancePrevTransform.Empty()
3893   Иначе
3893     Если (PerInstancePrevTransform.Num() != PerInstanceSMData.Num())
3895       Вызывает PerInstancePrevTransform.Empty(PerInstanceSMData.Num())
3896       Вызывает Algo::Transform(PerInstanceSMData, PerInstancePrevTransform, [](const FInstancedStaticMeshInstanceData &Tfm) { return Tfm.Transform;})
```

<a id="sym-1329699"></a>

## UInstancedStaticMeshComponent::SetHasPerInstancePrevTransforms::__anon1719e4660b02

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3896 · function

```
UInstancedStaticMeshComponent::SetHasPerInstancePrevTransforms::__anon1719e4660b02(const FInstancedStaticMeshInstanceData &Tfm)
```

Лямбда AST · строки 3896–3896

```
3896 Захват лямбды — []
3896 Возвращает Tfm.Transform
```

<a id="sym-1329700"></a>

## UInstancedStaticMeshComponent::SetCustomDataValue

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3902 · function

```
bool UInstancedStaticMeshComponent::SetCustomDataValue(int32 InstanceIndex,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty)
```

AST · строки 3902–3920

```
3904 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex) || CustomDataIndex < 0 || CustomDataIndex >= NumCustomDataFloats)
3906   Возвращает false
3909 Вызывает PrimitiveInstanceDataManager.CustomDataChanged(InstanceIndex)
3910 Вызывает Modify()
3912 Записывает в PerInstanceSMCustomData[InstanceIndex * NumCustomDataFloats + CustomDataIndex] значение CustomDataValue
3914 Если (bMarkRenderStateDirty)
3916   Вызывает MarkRenderStateDirty()
3919 Возвращает true
```

<a id="sym-1329701"></a>

## UInstancedStaticMeshComponent::SetCustomData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3922 · function

```
bool UInstancedStaticMeshComponent::SetCustomData(int32 InstanceIndex,TArrayView<const float> InCustomData,bool bMarkRenderStateDirty)
```

AST · строки 3922–3945

```
3924 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex) || InCustomData.Num() == 0)
3926   Возвращает false
3929 Если (bMarkRenderStateDirty)
3931   Вызывает Modify()
3934 Объявляет — const int32 NumToCopy = FMath::Min(InCustomData.Num(), NumCustomDataFloats);
3935 Вызывает FMemory::Memcpy(&PerInstanceSMCustomData[InstanceIndex * NumCustomDataFloats], InCustomData.GetData(), NumToCopy * InCustomData.GetTypeSize())
3937 Вызывает PrimitiveInstanceDataManager.CustomDataChanged(InstanceIndex)
3939 Если (bMarkRenderStateDirty)
3941   Вызывает MarkRenderStateDirty()
3944 Возвращает true
```

<a id="sym-1329702"></a>

## UInstancedStaticMeshComponent::SetCustomData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3947 · function

```
bool UInstancedStaticMeshComponent::SetCustomData(int32 InstanceIndexStart,int32 InstanceIndexEnd,TConstArrayView<float> CustomDataFloats,bool bMarkRenderStateDirty)
```

AST · строки 3947–3985

```
3949 Объявляет — const int32 CustomDataIndexStart = InstanceIndexStart * NumCustomDataFloats;
3950 Вызывает checkf(PerInstanceSMCustomData.Num() >= (CustomDataIndexStart + CustomDataFloats.Num()) && CustomDataFloats.GetTypeSize() == PerInstanceSMCustomData.GetTypeSize(), TEXT("CustomDataFloats and offset must fit within PerInstanceSMCustomData"))
3952 Если (CustomDataFloats.IsEmpty())
3954   Возвращает false
3957 Если (!ensureMsgf(InstanceIndexStart <= InstanceIndexEnd && InstanceIndexStart >= 0 && InstanceIndexEnd < PerInstanceSMData.Num(), TEXT("InstanceIndexStart and InstanceIndexEnd need to be valid indices for PerInstanceSMData")))
3959   Возвращает false
3962 Если (!ensureMsgf((InstanceIndexEnd - InstanceIndexStart + 1) * NumCustomDataFloats == CustomDataFloats.Num(), TEXT("CustomDataFloats ArrayNum must match the number of Instances * NumCustomDataFloats")))
3964   Возвращает false
3967 Если (bMarkRenderStateDirty)
3969   Вызывает Modify()
3972 Вызывает FMemory::Memcpy(&PerInstanceSMCustomData[CustomDataIndexStart], CustomDataFloats.GetData(), CustomDataFloats.Num() * CustomDataFloats.GetTypeSize())
3974 Цикл — for (int32 InstanceIndex = InstanceIndexStart; InstanceIndex <= InstanceIndexEnd; ++InstanceIndex)
3976   Вызывает PrimitiveInstanceDataManager.CustomDataChanged(InstanceIndex)
3979 Если (bMarkRenderStateDirty)
3981   Вызывает MarkRenderStateDirty()
3984 Возвращает true
```

<a id="sym-1329703"></a>

## UInstancedStaticMeshComponent::SetNumCustomDataFloats

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 3987 · function

```
void UInstancedStaticMeshComponent::SetNumCustomDataFloats(int32 InNumCustomDataFloats)
```

AST · строки 3987–3999

```
3989 Если (FMath::Max(InNumCustomDataFloats, 0) != NumCustomDataFloats)
3991   Записывает в NumCustomDataFloats значение FMath::Max(InNumCustomDataFloats, 0)
3994   Вызывает PerInstanceSMCustomData.Empty(PerInstanceSMData.Num() * NumCustomDataFloats)
3995   Вызывает PerInstanceSMCustomData.SetNumZeroed(PerInstanceSMData.Num() * NumCustomDataFloats)
3997   Вызывает PrimitiveInstanceDataManager.NumCustomDataChanged()
```

<a id="sym-1329704"></a>

## UInstancedStaticMeshComponent::SupportsRemoveSwap

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4001 · function

```
bool UInstancedStaticMeshComponent::SupportsRemoveSwap() const
```

AST · строки 4001–4004

```
4003 Возвращает bSupportRemoveAtSwap || CVarISMForceRemoveAtSwap.GetValueOnGameThread() != 0
```

<a id="sym-1329705"></a>

## UInstancedStaticMeshComponent::RemoveInstanceInternal

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4006 · function

```
bool UInstancedStaticMeshComponent::RemoveInstanceInternal(int32 InstanceIndex,bool InstanceAlreadyRemoved,bool bForceRemoveAtSwap,const bool bUpdateNavigation)
```

AST · строки 4006–4160

```
4008 Ветка препроцессора — #if WITH_EDITOR
4009   Записывает в DeletionState значение InstanceAlreadyRemoved ? EInstanceDeletionReason::EntryAlreadyRemoved : EInstanceDeletionReason::EntryRemoval
4014 Объявляет — const bool bUseRemoveAtSwap = bForceRemoveAtSwap || bSupportRemoveAtSwap || CVarISMForceRemoveAtSwap.GetValueOnGameThread() != 0;
4019 Объявляет — const bool bValidInstance = InstanceAlreadyRemoved ? (InstanceIndex >= 0 && InstanceIndex <= PerInstanceSMData.Num()) : PerInstanceSMData.IsValidIndex(InstanceIndex);
4023 Если (bValidInstance)
4025   Если (bUseRemoveAtSwap)
4027     Вызывает PrimitiveInstanceDataManager.RemoveAtSwap(InstanceIndex)
4029   Иначе
4031     Вызывает PrimitiveInstanceDataManager.RemoveAt(InstanceIndex)
4035   Если (!InstanceAlreadyRemoved)
4038     Объявляет — const bool bNavigationUpdateRequired = bUpdateNavigation && bNavigationRelevant && IsRegistered();
4042     Если (bNavigationUpdateRequired && SupportsPartialNavigationUpdate())
4044       Вызывает PartialNavigationUpdate(InstanceIndex)
4047     Если (bUseRemoveAtSwap)
4049       Вызывает PerInstanceSMData.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
4050       Вызывает PerInstanceSMCustomData.RemoveAtSwap(InstanceIndex * NumCustomDataFloats, NumCustomDataFloats, EAllowShrinking::No)
4052     Иначе
4054       Вызывает PerInstanceSMData.RemoveAt(InstanceIndex)
4055       Вызывает PerInstanceSMCustomData.RemoveAt(InstanceIndex * NumCustomDataFloats, NumCustomDataFloats)
4058     Если (bNavigationUpdateRequired)
4062       Если (GetInstanceCount() == 0)
4064         Записывает в bNavigationRelevant значение false
4065         Вызывает FNavigationSystem::UnregisterComponent(*this)
4067       Иначе
4067         Если (!SupportsPartialNavigationUpdate())
4069           Вызывает FullNavigationUpdate()
4073   Иначе
4073     Если (NumCustomDataFloats > 0)
4078       Вызывает PerInstanceSMCustomData.RemoveAt(InstanceIndex * NumCustomDataFloats, NumCustomDataFloats)
4082 Если (bHasPreviousTransforms && PerInstancePrevTransform.IsValidIndex(InstanceIndex))
4084   Если (bUseRemoveAtSwap)
4086     Вызывает PerInstancePrevTransform.RemoveAtSwap(InstanceIndex)
4088   Иначе
4090     Вызывает PerInstancePrevTransform.RemoveAt(InstanceIndex)
4093 Ветка препроцессора — #if WITH_EDITOR
4095   Если (SelectedInstances.IsValidIndex(InstanceIndex))
4097     Если (bUseRemoveAtSwap)
4099       Вызывает SelectedInstances.RemoveAtSwap(InstanceIndex)
4101     Иначе
4103       Вызывает SelectedInstances.RemoveAt(InstanceIndex)
4108 Объявляет — const int32 LastInstanceIndex = PerInstanceSMData.Num();
4111 Если (bPhysicsStateCreated && InstancePhysicsBodies->IsValidIndex(InstanceIndex))
4113   Если (bUseRemoveAtSwap)
4115     Вызывает InstancePhysicsBodies->RemoveAtSwap(InstanceIndex)
4117   Иначе
4119     Вызывает InstancePhysicsBodies->RemoveAt(InstanceIndex)
4124 Если (FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.IsBound())
4126   Если (bUseRemoveAtSwap)
4128     Объявляет — TArray<FInstancedStaticMeshDelegates::FInstanceIndexUpdateData, TInlineAllocator<2>> IndexUpdates;
4129     Вызывает IndexUpdates.Add(FInstancedStaticMeshDelegates::FInstanceIndexUpdateData{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Removed, InstanceIndex })
4130     Если (InstanceIndex != LastInstanceIndex)
4133       Вызывает IndexUpdates.Add(FInstancedStaticMeshDelegates::FInstanceIndexUpdateData{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Relocated, InstanceIndex, LastInstanceIndex })
4136     Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Broadcast(this, IndexUpdates)
4138   Иначе
4140     Объявляет — TArray<FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> IndexUpdates;
4141     Вызывает IndexUpdates.Reserve(IndexUpdates.Num() + 1 + (PerInstanceSMData.Num() - InstanceIndex))
4143     Вызывает IndexUpdates.Add(FInstancedStaticMeshDelegates::FInstanceIndexUpdateData{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Removed, InstanceIndex })
4144     Цикл — for (int32 MovedInstanceIndex = InstanceIndex; MovedInstanceIndex < PerInstanceSMData.Num(); ++MovedInstanceIndex)
4147       Вызывает IndexUpdates.Add(FInstancedStaticMeshDelegates::FInstanceIndexUpdateData{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Relocated, MovedInstanceIndex, MovedInstanceIndex + 1 })
4150     Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Broadcast(this, IndexUpdates)
4154 Ветка препроцессора — #if WITH_EDITOR
4155   Записывает в DeletionState значение EInstanceDeletionReason::NotDeleting
4158 Вызывает InvalidateCachedBounds()
4159 Возвращает true
```

<a id="sym-1329706"></a>

## UInstancedStaticMeshComponent::RemoveInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4162 · function

```
bool UInstancedStaticMeshComponent::RemoveInstance(int32 InstanceIndex)
```

Возвращает результат RemoveInstanceInternal с аргументами InstanceIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4162–4165

```
4164 Возвращает RemoveInstanceInternal(InstanceIndex, false)
```

<a id="sym-1329707"></a>

## UInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4167 · function

```
bool UInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove)
```

Возвращает результат RemoveInstances с аргументами InstancesToRemove, false /*bInstanceArrayAlreadySortedInReverseOrder*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4167–4170

```
4169 Возвращает RemoveInstances(InstancesToRemove, false /*bInstanceArrayAlreadySortedInReverseOrder*/)
```

<a id="sym-1329708"></a>

## UInstancedStaticMeshComponent::RemoveInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4172 · function

```
bool UInstancedStaticMeshComponent::RemoveInstances(const TArray<int32> & InstancesToRemove,bool bInstanceArrayAlreadySortedInReverseOrder)
```

AST · строки 4172–4207

```
4174 Если (InstancesToRemove.IsEmpty())
4176   Возвращает false
4179 Объявляет — auto RemoveInstancedWithSortedArray = [this](const TArray<int32>& SortedInstancesToRemove) -> bool { if (!PerInstanceSMData.IsValidIndex(SortedInstancesToRemove[0]) || !PerInstanceSMData.IsValidIndex(SortedInstancesToRemove.Last())) { return false; } for (const int32 InstanceIndex : SortedInstancesToRemove) { RemoveInstanceInternal(InstanceIndex, false); } return true; };
4193 Объявляет — bool bSuccess = false;
4194 Если (bInstanceArrayAlreadySortedInReverseOrder)
4196   Записывает в bSuccess значение RemoveInstancedWithSortedArray(InstancesToRemove)
4198 Иначе
4201   Объявляет — TArray<int32> SortedInstancesToRemove = InstancesToRemove;
4202   Вызывает SortedInstancesToRemove.Sort(TGreater<int32>())
4203   Записывает в bSuccess значение RemoveInstancedWithSortedArray(SortedInstancesToRemove)
4206 Возвращает bSuccess
```

<a id="sym-1329709"></a>

## UInstancedStaticMeshComponent::RemoveInstances::__anon1719e4660c02

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4180 · function

```
bool UInstancedStaticMeshComponent::RemoveInstances::__anon1719e4660c02(const TArray<int32>& SortedInstancesToRemove)
```

Лямбда AST · строки 4180–4191

```
4179 Захват лямбды — [this]
4181 Если (!PerInstanceSMData.IsValidIndex(SortedInstancesToRemove[0]) || !PerInstanceSMData.IsValidIndex(SortedInstancesToRemove.Last()))
4183   Возвращает false
4186 Перебор — for (const int32 InstanceIndex : SortedInstancesToRemove)
4188   Вызывает RemoveInstanceInternal(InstanceIndex, false)
4190 Возвращает true
```

<a id="sym-1329710"></a>

## UInstancedStaticMeshComponent::GetInstanceTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4209 · function

```
bool UInstancedStaticMeshComponent::GetInstanceTransform(int32 InstanceIndex,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 4209–4225

```
4211 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex))
4213   Возвращает false
4216 Объявляет — const FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[InstanceIndex];
4218 Записывает в OutInstanceTransform значение FTransform(InstanceData.Transform)
4219 Если (bWorldSpace)
4221   Записывает в OutInstanceTransform значение OutInstanceTransform * GetComponentTransform()
4224 Возвращает true
```

<a id="sym-1329711"></a>

## UInstancedStaticMeshComponent::GetInstancePrevTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4227 · function

```
bool UInstancedStaticMeshComponent::GetInstancePrevTransform(int32 InstanceIndex,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 4227–4243

```
4229 Если (!PerInstancePrevTransform.IsValidIndex(InstanceIndex))
4231   Возвращает false
4234 Объявляет — const FMatrix& InstanceData = PerInstancePrevTransform[InstanceIndex];
4236 Записывает в OutInstanceTransform значение FTransform(InstanceData)
4237 Если (bWorldSpace)
4239   Записывает в OutInstanceTransform значение OutInstanceTransform * GetComponentTransform()
4242 Возвращает true
```

<a id="sym-1329712"></a>

## UInstancedStaticMeshComponent::OnUpdateTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4246 · function

```
void UInstancedStaticMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 4246–4251

```
4249 Вызывает Super::OnUpdateTransform(UpdateTransformFlags | EUpdateTransformFlags::SkipPhysicsUpdate, Teleport)
4250 Вызывает UpdateComponentTransform(UpdateTransformFlags, Teleport)
```

<a id="sym-1329713"></a>

## UInstancedStaticMeshComponent::UpdateComponentTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4253 · function

```
void UInstancedStaticMeshComponent::UpdateComponentTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 4253–4299

```
4255 Объявляет — const bool bTeleport = TeleportEnumToFlag(Teleport);
4256 Объявляет — const bool bDoPartialNavigationUpdate = IsNavigationRelevant() && SupportsPartialNavigationUpdate();
4257 Объявляет — const bool bUpdateBodies = bPhysicsStateCreated && !(EUpdateTransformFlags::SkipPhysicsUpdate & UpdateTransformFlags);
4259 Если (bDoPartialNavigationUpdate || bUpdateBodies)
4261   Объявляет — TArray<FTransform> NavigationUpdateTransforms;
4262   Если (bDoPartialNavigationUpdate)
4264     Вызывает NavigationUpdateTransforms.Reserve(PerInstanceSMData.Num())
4267   Цикл — for (int32 i = 0; i < PerInstanceSMData.Num(); i++)
4269     Объявляет — const FTransform NewInstanceTransform(FTransform(PerInstanceSMData[i].Transform) * GetComponentTransform());
4272     Если (bDoPartialNavigationUpdate)
4274       Вызывает NavigationUpdateTransforms.Append( { FTransform(PerInstanceSMData[i].Transform) * PreviousComponentTransform, NewInstanceTransform })
4282     Если (bUpdateBodies)
4284       Вызывает UpdateInstanceBodyTransform(i, NewInstanceTransform, bTeleport)
4289   Если (bDoPartialNavigationUpdate)
4291     Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
4296 Вызывает PrimitiveInstanceDataManager.PrimitiveTransformChanged()
4298 Записывает в PreviousComponentTransform значение GetComponentTransform()
```

<a id="sym-1329714"></a>

## UInstancedStaticMeshComponent::RecreateInstanceBody

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4301 · function

```
void UInstancedStaticMeshComponent::RecreateInstanceBody(int32 InstanceBodyIndex)
```

AST · строки 4301–4308

```
4303 Если (PerInstanceSMData.IsValidIndex(InstanceBodyIndex))
4305   Объявляет — const FTransform InstanceTM = FTransform(PerInstanceSMData[InstanceBodyIndex].Transform) * GetComponentTransform();
4306   Вызывает InstancePhysicsBodies->Recreate(InstanceBodyIndex, InstanceTM)
```

<a id="sym-1329715"></a>

## UInstancedStaticMeshComponent::UpdateInstanceBodyTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4310 · function

```
void UInstancedStaticMeshComponent::UpdateInstanceBodyTransform(int32 InstanceIndex,const FTransform & WorldSpaceInstanceTransform,bool bTeleport)
```

AST · строки 4310–4315

```
4312 Вызывает check(bPhysicsStateCreated)
4314 Вызывает InstancePhysicsBodies->UpdateTransform(InstanceIndex, WorldSpaceInstanceTransform, bTeleport)
```

<a id="sym-1329716"></a>

## UInstancedStaticMeshComponent::UpdateInstanceTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4317 · function

```
bool UInstancedStaticMeshComponent::UpdateInstanceTransform(const int32 InstanceIndex,const FTransform & NewInstanceTransform,const bool bWorldSpace,const bool bMarkRenderStateDirty,const bool bTeleport)
```

AST · строки 4317–4371

```
4319 Если (!PerInstanceSMData.IsValidIndex(InstanceIndex))
4321   Возвращает false
4324 Вызывает Modify()
4325 Вызывает InvalidateCachedBounds()
4327 Объявляет — FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[InstanceIndex];
4329 Объявляет — const FTransform PreviousTransform(InstanceData.Transform);
4335 Объявляет — const FTransform LocalTransform = bWorldSpace ? NewInstanceTransform.GetRelativeTransform(GetComponentTransform()) : NewInstanceTransform;
4336 Записывает в InstanceData.Transform значение LocalTransform.ToMatrixWithScale()
4337 Вызывает PrimitiveInstanceDataManager.TransformChanged(InstanceIndex)
4339 Если (bPhysicsStateCreated)
4342   Объявляет — const FTransform WorldTransform = bWorldSpace ? NewInstanceTransform : (LocalTransform * GetComponentTransform());
4343   Вызывает UpdateInstanceBodyTransform(InstanceIndex, WorldTransform, bTeleport)
4347 Если (bNavigationRelevant && IsRegistered())
4349   Если (SupportsPartialNavigationUpdate())
4353     Вызывает PartialNavigationUpdates( { PreviousTransform * GetComponentTransform(), (bWorldSpace ? NewInstanceTransform : NewInstanceTransform * GetComponentTransform()) } )
4359   Иначе
4361     Вызывает FullNavigationUpdate()
4365 Если (bMarkRenderStateDirty)
4367   Вызывает MarkRenderStateDirty()
4370 Возвращает true
```

<a id="sym-1329717"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4373 · function

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,const TArray<FTransform> & NewInstancesPrevTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 4373–4457

```
4376 Вызывает check(NewInstancesTransforms.Num() == NewInstancesPrevTransforms.Num())
4379 Если (!PerInstanceSMData.IsValidIndex(StartInstanceIndex) || !PerInstanceSMData.IsValidIndex(StartInstanceIndex + NewInstancesTransforms.Num() - 1))
4381   Возвращает false
4385 Вызывает check(PerInstancePrevTransform.IsValidIndex(StartInstanceIndex) && PerInstancePrevTransform.IsValidIndex(StartInstanceIndex + NewInstancesPrevTransforms.Num() - 1))
4387 Вызывает Modify()
4388 Вызывает InvalidateCachedBounds()
4391 Объявляет — const bool bNavigationUpdateRequired = bNavigationRelevant && IsRegistered();
4392 Объявляет — const bool bPartialNavigationUpdateRequired = bNavigationUpdateRequired && SupportsPartialNavigationUpdate();
4394 Объявляет — TArray<FTransform> NavigationUpdateTransforms;
4395 Если (bPartialNavigationUpdateRequired)
4397   Вызывает NavigationUpdateTransforms.Reserve(NewInstancesTransforms.Num())
4400 Цикл — for (int32 Index = 0; Index < NewInstancesTransforms.Num(); Index++)
4402   Объявляет — const int32 InstanceIndex = StartInstanceIndex + Index;
4404   Объявляет — const FTransform& NewInstanceTransform = NewInstancesTransforms[Index];
4405   Объявляет — const FTransform& NewInstancePrevTransform = NewInstancesPrevTransforms[Index];
4407   Объявляет — FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[InstanceIndex];
4408   Объявляет — FMatrix& PrevInstanceData = PerInstancePrevTransform[InstanceIndex];
4411   Если (bPartialNavigationUpdateRequired)
4413     Вызывает NavigationUpdateTransforms.Append( { FTransform(InstanceData.Transform) * GetComponentTransform(), (bWorldSpace ? NewInstanceTransform : NewInstanceTransform * GetComponentTransform()) })
4424   Объявляет — FTransform LocalTransform = bWorldSpace ? NewInstanceTransform.GetRelativeTransform(GetComponentTransform()) : NewInstanceTransform;
4425   Записывает в InstanceData.Transform значение LocalTransform.ToMatrixWithScale()
4426   Вызывает PrimitiveInstanceDataManager.TransformChanged(InstanceIndex)
4428   Объявляет — FTransform LocalPrevTransform = bWorldSpace ? NewInstancePrevTransform.GetRelativeTransform(GetComponentTransform()) : NewInstancePrevTransform;
4429   Записывает в PrevInstanceData значение LocalPrevTransform.ToMatrixWithScale()
4431   Если (bPhysicsStateCreated)
4434     Объявляет — FTransform WorldTransform = bWorldSpace ? NewInstanceTransform : (LocalTransform * GetComponentTransform());
4435     Вызывает UpdateInstanceBodyTransform(InstanceIndex, WorldTransform, bTeleport)
4439 Если (bNavigationUpdateRequired)
4441   Если (bPartialNavigationUpdateRequired)
4443     Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
4445   Иначе
4447     Вызывает FullNavigationUpdate()
4451 Если (bMarkRenderStateDirty)
4453   Вызывает MarkRenderStateDirty()
4456 Возвращает true
```

<a id="sym-1329718"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4459 · function

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,const TArray<FTransform> & NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 4459–4462

```
4461 Возвращает BatchUpdateInstancesTransformsInternal(StartInstanceIndex, MakeArrayView(NewInstancesTransforms), bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1329719"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4464 · function

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

Возвращает результат BatchUpdateInstancesTransformsInternal с аргументами StartInstanceIndex, NewInstancesTransforms, bWorldSpace, bMarkRenderStateDirty, bTeleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4464–4467

```
4466 Возвращает BatchUpdateInstancesTransformsInternal(StartInstanceIndex, NewInstancesTransforms, bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1329720"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4469 · function

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransformsInternal(int32 StartInstanceIndex,TArrayView<const FTransform> NewInstancesTransforms,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 4469–4544

```
4471 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UInstancedStaticMeshComponent_BatchUpdateInstancesTransforms)
4472 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UInstancedStaticMeshComponent::BatchUpdateInstancesTransforms")
4474 Если (!PerInstanceSMData.IsValidIndex(StartInstanceIndex) || !PerInstanceSMData.IsValidIndex(StartInstanceIndex + NewInstancesTransforms.Num() - 1))
4476   Возвращает false
4479 Вызывает Modify()
4480 Вызывает InvalidateCachedBounds()
4483 Объявляет — const bool bNavigationUpdateRequired = bNavigationRelevant && IsRegistered();
4484 Объявляет — const bool bPartialNavigationUpdateRequired = bNavigationUpdateRequired && SupportsPartialNavigationUpdate();
4486 Объявляет — TArray<FTransform> NavigationUpdateTransforms;
4487 Если (bPartialNavigationUpdateRequired)
4490   Вызывает NavigationUpdateTransforms.Reserve(NewInstancesTransforms.Num() * 2)
4493 Объявляет — int32 InstanceIndex = StartInstanceIndex;
4494 Перебор — for (const FTransform& NewInstanceTransform : NewInstancesTransforms)
4496   Объявляет — FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[InstanceIndex];
4499   Если (bPartialNavigationUpdateRequired)
4501     Вызывает NavigationUpdateTransforms.Append( { FTransform(InstanceData.Transform) * GetComponentTransform(), (bWorldSpace ? NewInstanceTransform : NewInstanceTransform * GetComponentTransform()) })
4512   Объявляет — FTransform LocalTransform = bWorldSpace ? NewInstanceTransform.GetRelativeTransform(GetComponentTransform()) : NewInstanceTransform;
4513   Записывает в InstanceData.Transform значение LocalTransform.ToMatrixWithScale()
4514   Вызывает PrimitiveInstanceDataManager.TransformChanged(InstanceIndex)
4516   Если (bPhysicsStateCreated)
4519     Объявляет — FTransform WorldTransform = bWorldSpace ? NewInstanceTransform : (LocalTransform * GetComponentTransform());
4520     Вызывает UpdateInstanceBodyTransform(InstanceIndex, WorldTransform, bTeleport)
4523   Операция — InstanceIndex++
4526 Если (bNavigationUpdateRequired)
4528   Если (bPartialNavigationUpdateRequired)
4530     Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
4532   Иначе
4534     Вызывает FullNavigationUpdate()
4538 Если (bMarkRenderStateDirty)
4540   Вызывает MarkRenderStateDirty()
4543 Возвращает true
```

<a id="sym-1329721"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4546 · function

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesTransform(int32 StartInstanceIndex,int32 NumInstances,const FTransform & NewInstancesTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 4546–4615

```
4548 Если (!PerInstanceSMData.IsValidIndex(StartInstanceIndex) || !PerInstanceSMData.IsValidIndex(StartInstanceIndex + NumInstances - 1))
4550   Возвращает false
4553 Вызывает Modify()
4554 Вызывает InvalidateCachedBounds()
4557 Объявляет — const bool bNavigationUpdateRequired = bNavigationRelevant && IsRegistered();
4558 Объявляет — const bool bPartialNavigationUpdateRequired = bNavigationUpdateRequired && SupportsPartialNavigationUpdate();
4560 Объявляет — TArray<FTransform> NavigationUpdateTransforms;
4561 Если (bPartialNavigationUpdateRequired)
4563   Вызывает NavigationUpdateTransforms.Reserve(NumInstances)
4566 Объявляет — int32 EndInstanceIndex = StartInstanceIndex + NumInstances;
4567 Цикл — for(int32 InstanceIndex = StartInstanceIndex; InstanceIndex < EndInstanceIndex; ++InstanceIndex)
4569   Объявляет — FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[InstanceIndex];
4572   Если (bPartialNavigationUpdateRequired)
4574     Вызывает NavigationUpdateTransforms.Append( { FTransform(InstanceData.Transform) * GetComponentTransform(), (bWorldSpace ? NewInstancesTransform : NewInstancesTransform * GetComponentTransform()) })
4585   Объявляет — FTransform LocalTransform = bWorldSpace ? NewInstancesTransform.GetRelativeTransform(GetComponentTransform()) : NewInstancesTransform;
4586   Записывает в InstanceData.Transform значение LocalTransform.ToMatrixWithScale()
4587   Вызывает PrimitiveInstanceDataManager.TransformChanged(InstanceIndex)
4589   Если (bPhysicsStateCreated)
4592     Объявляет — FTransform WorldTransform = bWorldSpace ? NewInstancesTransform : (LocalTransform * GetComponentTransform());
4593     Вызывает UpdateInstanceBodyTransform(InstanceIndex, WorldTransform, bTeleport)
4597 Если (bNavigationUpdateRequired)
4599   Если (bPartialNavigationUpdateRequired)
4601     Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
4603   Иначе
4605     Вызывает FullNavigationUpdate()
4609 Если (bMarkRenderStateDirty)
4611   Вызывает MarkRenderStateDirty()
4614 Возвращает true
```

<a id="sym-1329722"></a>

## UInstancedStaticMeshComponent::BatchUpdateInstancesData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4617 · function

```
bool UInstancedStaticMeshComponent::BatchUpdateInstancesData(int32 StartInstanceIndex,int32 NumInstances,FInstancedStaticMeshInstanceData * StartInstanceData,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 4617–4681

```
4619 Если (!PerInstanceSMData.IsValidIndex(StartInstanceIndex) || !PerInstanceSMData.IsValidIndex(StartInstanceIndex + NumInstances - 1))
4621   Возвращает false
4624 Вызывает Modify()
4625 Вызывает InvalidateCachedBounds()
4628 Объявляет — const bool bNavigationUpdateRequired = bNavigationRelevant && IsRegistered();
4629 Объявляет — const bool bPartialNavigationUpdateRequired = bNavigationUpdateRequired && SupportsPartialNavigationUpdate();
4631 Объявляет — TArray<FTransform> NavigationUpdateTransforms;
4632 Если (bPartialNavigationUpdateRequired)
4634   Вызывает NavigationUpdateTransforms.Reserve(NumInstances)
4637 Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
4639   Объявляет — int32 InstanceIndex = StartInstanceIndex + Index;
4640   Объявляет — FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[InstanceIndex];
4643   Если (bPartialNavigationUpdateRequired)
4645     Вызывает NavigationUpdateTransforms.Append( { FTransform(InstanceData.Transform) * GetComponentTransform(), FTransform(StartInstanceData[Index].Transform) * GetComponentTransform() })
4652   Записывает в InstanceData значение StartInstanceData[Index]
4653   Вызывает PrimitiveInstanceDataManager.TransformChanged(InstanceIndex)
4655   Если (bPhysicsStateCreated)
4658     Объявляет — FTransform WorldTransform = FTransform(InstanceData.Transform) * GetComponentTransform();
4659     Вызывает UpdateInstanceBodyTransform(InstanceIndex, WorldTransform, bTeleport)
4663 Если (bNavigationUpdateRequired)
4665   Если (bPartialNavigationUpdateRequired)
4667     Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
4669   Иначе
4671     Вызывает FullNavigationUpdate()
4675 Если (bMarkRenderStateDirty)
4677   Вызывает MarkRenderStateDirty()
4680 Возвращает true
```

<a id="sym-1329723"></a>

## UInstancedStaticMeshComponent::GetInstancesOverlappingSphere

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4683 · function

```
TArray<int32> UInstancedStaticMeshComponent::GetInstancesOverlappingSphere(const FVector & Center,float Radius,bool bSphereInWorldSpace) const
```

AST · строки 4683–4707

```
4685 Объявляет — TArray<int32> Result;
4687 Если (UStaticMesh* Mesh = GetStaticMesh())
4689   Объявляет — FSphere Sphere(Center, Radius);
4690   Если (bSphereInWorldSpace)
4692     Записывает в Sphere значение Sphere.TransformBy(GetComponentTransform().Inverse())
4695   Объявляет — FSphere StaticMeshSphere = Mesh->GetBounds().GetSphere();
4697   Цикл — for (int32 Index = 0; Index < PerInstanceSMData.Num(); Index++)
4699     Если (Sphere.Intersects(StaticMeshSphere.TransformBy(PerInstanceSMData[Index].Transform)))
4701       Вызывает Result.Add(Index)
4706 Возвращает Result
```

<a id="sym-1329724"></a>

## UInstancedStaticMeshComponent::GetInstancesOverlappingBox

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4709 · function

```
TArray<int32> UInstancedStaticMeshComponent::GetInstancesOverlappingBox(const FBox & InBox,bool bBoxInWorldSpace) const
```

AST · строки 4709–4731

```
4711 Объявляет — TArray<int32> Result;
4713 Если (UStaticMesh* Mesh = GetStaticMesh())
4715   Объявляет — FBox Box(InBox);
4716   Если (bBoxInWorldSpace)
4718     Записывает в Box значение Box.TransformBy(GetComponentTransform().Inverse())
4721   Объявляет — FBox StaticMeshBox = Mesh->GetBounds().GetBox();
4722   Цикл — for (int32 Index = 0; Index < PerInstanceSMData.Num(); Index++)
4724     Если (Box.Intersect(StaticMeshBox.TransformBy(PerInstanceSMData[Index].Transform)))
4726       Вызывает Result.Add(Index)
4730 Возвращает Result
```

<a id="sym-1329725"></a>

## UInstancedStaticMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4733 · function

```
bool UInstancedStaticMeshComponent::ShouldCreatePhysicsState() const
```

AST · строки 4733–4736

```
4735 Возвращает !bDisableCollision && (IsRegistered() || (IsPreRegistering() && AllowsAsyncPhysicsStateCreation())) && !IsBeingDestroyed() && GetStaticMesh() && !GetStaticMesh()->IsCompiling() && (bAlwaysCreatePhysicsState || IsCollisionEnabled())
```

<a id="sym-1329726"></a>

## UInstancedStaticMeshComponent::GetTextureStreamingTransformScale

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4738 · function

```
float UInstancedStaticMeshComponent::GetTextureStreamingTransformScale() const
```

AST · строки 4738–4766

```
4743 Объявляет — float TransformScale = 1.f;
4745 Если (PerInstanceSMData.Num() > 0)
4747   Записывает в TransformScale значение Super::GetTextureStreamingTransformScale()
4749   Объявляет — float WeightedAxisScaleSum = 0;
4750   Объявляет — float WeightSum = 0;
4752   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PerInstanceSMData.Num(); InstanceIndex++)
4754     Объявляет — const float AxisScale = PerInstanceSMData[InstanceIndex].Transform.GetMaximumAxisScale();
4755     Объявляет — const float Weight = AxisScale;
4756     Обновляет WeightedAxisScaleSum операцией += с AxisScale * Weight
4757     Обновляет WeightSum операцией += с Weight
4760   Если (WeightSum > UE_SMALL_NUMBER)
4762     Обновляет TransformScale операцией *= с WeightedAxisScaleSum / WeightSum
4765 Возвращает TransformScale
```

<a id="sym-1329727"></a>

## UInstancedStaticMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4768 · function

```
bool UInstancedStaticMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

AST · строки 4768–4778

```
4771 Если (GetStaticMesh())
4773   Записывает в MaterialData.Material значение GetMaterial(MaterialIndex)
4774   Записывает в MaterialData.UVChannelData значение GetStaticMesh()->GetUVChannelData(MaterialIndex)
4775   Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
4777 Возвращает MaterialData.IsValid()
```

<a id="sym-1329728"></a>

## UInstancedStaticMeshComponent::BuildTextureStreamingDataImpl

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4780 · function

```
bool UInstancedStaticMeshComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

AST · строки 4780–4789

```
4782 Ветка препроцессора — #if WITH_EDITORONLY_DATA // Only rebuild the data in editor
4783   Если (GetInstanceCount() > 0)
4785     Возвращает Super::BuildTextureStreamingDataImpl(BuildType, QualityLevel, FeatureLevel, DependentResources, bOutSupportsBuildTextureStreamingData)
4788 Возвращает true
```

<a id="sym-1329729"></a>

## UInstancedStaticMeshComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4791 · function

```
void UInstancedStaticMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 4791–4798

```
4794 Если (GetInstanceCount() > 0 || Bounds.SphereRadius > 0)
4796   Возвращает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-1329730"></a>

## UInstancedStaticMeshComponent::ClearInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4800 · function

```
void UInstancedStaticMeshComponent::ClearInstances()
```

AST · строки 4800–4849

```
4802 Вызывает InvalidateCachedBounds()
4804 Ветка препроцессора — #if WITH_EDITOR
4805   Записывает в DeletionState значение EInstanceDeletionReason::Clearing
4808 Объявляет — const int32 PrevNumInstances = GetInstanceCount();
4813 Объявляет — const bool bNavigationUpdateRequired = bNavigationRelevant && IsRegistered();
4814 Если (bNavigationUpdateRequired && SupportsPartialNavigationUpdate())
4816   Вызывает PartialNavigateUpdateForCurrentInstances()
4820 Вызывает PerInstanceSMData.Empty()
4821 Вызывает PerInstanceSMCustomData.Empty()
4822 Вызывает InstanceReorderTable.Empty()
4824 Записывает в ProxySize значение 0
4827 Вызывает ClearAllInstanceBodies()
4830 Вызывает PrimitiveInstanceDataManager.Invalidate(PerInstanceSMData.Num())
4833 Если (FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.IsBound())
4835   Объявляет — FInstancedStaticMeshDelegates::FInstanceIndexUpdateData IndexUpdate{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Cleared, PrevNumInstances - 1 };
4836   Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Broadcast(this, MakeArrayView(&IndexUpdate, 1))
4839 Если (bNavigationUpdateRequired)
4842   Вызывает FNavigationSystem::UnregisterComponent(*this)
4843   Записывает в bNavigationRelevant значение false
4846 Ветка препроцессора — #if WITH_EDITOR
4847   Записывает в DeletionState значение EInstanceDeletionReason::NotDeleting
```

<a id="sym-1329731"></a>

## UInstancedStaticMeshComponent::GetInstanceCount

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4851 · function

```
int32 UInstancedStaticMeshComponent::GetInstanceCount() const
```

Возвращает результат PerInstanceSMData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4851–4854

```
4853 Возвращает PerInstanceSMData.Num()
```

<a id="sym-1329732"></a>

## UInstancedStaticMeshComponent::IsValidInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4856 · function

```
bool UInstancedStaticMeshComponent::IsValidInstance(int32 InstanceIndex) const
```

Возвращает результат PerInstanceSMData.IsValidIndex с аргументами InstanceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4856–4859

```
4858 Возвращает PerInstanceSMData.IsValidIndex(InstanceIndex)
```

<a id="sym-1329733"></a>

## UInstancedStaticMeshComponent::ForEachInstanceMatrix

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4861 · function

```
void UInstancedStaticMeshComponent::ForEachInstanceMatrix(TFunctionRef<void (const FMatrix &)> Func) const
```

AST · строки 4861–4867

```
4863 Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : PerInstanceSMData)
4865   Вызывает Func(InstanceData.Transform)
```

<a id="sym-1329734"></a>

## UInstancedStaticMeshComponent::SetCullDistances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4869 · function

```
void UInstancedStaticMeshComponent::SetCullDistances(int32 StartCullDistance,int32 EndCullDistance)
```

AST · строки 4869–4881

```
4871 Если (InstanceStartCullDistance != StartCullDistance || InstanceEndCullDistance != EndCullDistance)
4873   Записывает в InstanceStartCullDistance значение StartCullDistance
4874   Записывает в InstanceEndCullDistance значение EndCullDistance
4876   Если (GetScene() && SceneProxy)
4878     Вызывает GetScene()->UpdateInstanceCullDistance(this, StartCullDistance, EndCullDistance)
```

<a id="sym-1329735"></a>

## UInstancedStaticMeshComponent::GetOrCreateInstanceDataSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4883 · function

```
TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> UInstancedStaticMeshComponent::GetOrCreateInstanceDataSceneProxy()
```

AST · строки 4883–4890

```
4885 Если (FSceneInterface *Scene = GetScene())
4887   Возвращает PrimitiveInstanceDataManager.GetOrCreateProxy(Scene->GetFeatureLevel())
4889 Возвращает nullptr
```

<a id="sym-1329736"></a>

## UInstancedStaticMeshComponent::GetInstanceDataSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4892 · function

```
const TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> & UInstancedStaticMeshComponent::GetInstanceDataSceneProxy() const
```

Возвращает результат PrimitiveInstanceDataManager.GetProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4892–4895

```
4894 Возвращает PrimitiveInstanceDataManager.GetProxy()
```

<a id="sym-1329737"></a>

## UInstancedStaticMeshComponent::SetBakedLightingDataChanged

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4897 · function

```
void UInstancedStaticMeshComponent::SetBakedLightingDataChanged(int32 InInstanceIndex)
```

Передаёт управление PrimitiveInstanceDataManager.BakedLightingDataChanged с аргументами InInstanceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 4897–4900

```
4899 Вызывает PrimitiveInstanceDataManager.BakedLightingDataChanged(InInstanceIndex)
```

<a id="sym-1329738"></a>

## UInstancedStaticMeshComponent::SetBakedLightingDataChangedAll

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4902 · function

```
void UInstancedStaticMeshComponent::SetBakedLightingDataChangedAll()
```

Передаёт управление PrimitiveInstanceDataManager.BakedLightingDataChangedAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4902–4905

```
4904 Вызывает PrimitiveInstanceDataManager.BakedLightingDataChangedAll()
```

<a id="sym-1329739"></a>

## UInstancedStaticMeshComponent::InvalidateInstanceDataTracking

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4907 · function

```
void UInstancedStaticMeshComponent::InvalidateInstanceDataTracking()
```

AST · строки 4907–4910

```
4909 Вызывает PrimitiveInstanceDataManager.Invalidate(GetNumInstances())
```

<a id="sym-1329740"></a>

## UInstancedStaticMeshComponent::SetupNewInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4912 · function

```
void UInstancedStaticMeshComponent::SetupNewInstanceData(FInstancedStaticMeshInstanceData & InOutNewInstanceData,int32 InInstanceIndex,const FTransform & InInstanceTransform)
```

AST · строки 4912–4922

```
4914 Записывает в InOutNewInstanceData.Transform значение InInstanceTransform.ToMatrixWithScale()
4915 Вызывает PrimitiveInstanceDataManager.TransformChanged(InInstanceIndex)
4917 Если (bPhysicsStateCreated && !IsAsyncDestroyPhysicsStateRunning())
4919   Объявляет — const FTransform WorldTransform = InInstanceTransform * GetComponentTransform();
4920   Вызывает InstancePhysicsBodies->Insert(InInstanceIndex, WorldTransform)
```

<a id="sym-1329741"></a>

## ComponentRequestsCPUAccess

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4924 · function

```
bool ComponentRequestsCPUAccess(UInstancedStaticMeshComponent * InComponent,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 4924–4970

```
4926 Объявляет — bool bNeedsCPUAccess = false;
4929 Обновляет bNeedsCPUAccess операцией |= с IsRayTracingEnabled()
4931 Объявляет — const UStaticMesh* StaticMesh = InComponent->GetStaticMesh();
4934 Если (StaticMesh)
4936   Если ((FeatureLevel > ERHIFeatureLevel::ES3_1) || IsMobileDistanceFieldEnabled(GMaxRHIShaderPlatform))
4940     Объявляет — auto ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
4941     Обновляет bNeedsCPUAccess операцией |= с PrimitiveNeedsDistanceFieldSceneData( ShouldAllPrimitivesHaveDistanceField(ShaderPlatform), /* bCastsDynamicIndirectShadow */ InComponent->bCastDynamicShadow && InComponent->CastShadow && InComponent->bCastDistanceFieldIndirectShadow && InComponent->Mobility != EComponentMobility::Static && InComponent->FirstPersonPrimitiveType != EFirstPersonPrimitiveType::FirstPerson, InComponent->bAffectDistanceFieldLighting, true, /* conservatively overestimate DrawInGame - it has complex logic in the Proxy. */ InComponent->bCastHiddenShadow, /* bCastsDynamicShadow */ InComponent->bCastDynamicShadow && InComponent->CastShadow && !InComponent->GetShadowIndirectOnly(), InComponent->bAffectDynamicIndirectLighting, InComponent->bAffectIndirectLightingWhileHidden)
4953   Если (FeatureLevel >= ERHIFeatureLevel::SM5)
4958     Ветка препроцессора — #if WITH_EDITOR
4959       Объявляет — const bool bHasNaniteData = StaticMesh->IsNaniteEnabled();
4960       Ветка препроцессора — #else
4961         Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
4962         Объявляет — const bool bHasNaniteData = RenderData->HasValidNaniteData();
4965     Обновляет bNeedsCPUAccess операцией |= с bHasNaniteData
4969 Возвращает bNeedsCPUAccess
```

<a id="sym-1329742"></a>

## UInstancedStaticMeshComponent::GetInstancesMinMaxScale

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4972 · function

```
void UInstancedStaticMeshComponent::GetInstancesMinMaxScale(FVector & MinScale,FVector & MaxScale) const
```

AST · строки 4972–4993

```
4974 Если (PerInstanceSMData.Num() > 0)
4976   Записывает в MinScale значение FVector(MAX_flt)
4977   Записывает в MaxScale значение FVector(-MAX_flt)
4979   Цикл — for (int32 i = 0; i < PerInstanceSMData.Num(); ++i)
4981     Объявляет — const FInstancedStaticMeshInstanceData& InstanceData = PerInstanceSMData[i];
4982     Объявляет — FVector ScaleVector = InstanceData.Transform.GetScaleVector();
4984     Записывает в MinScale значение MinScale.ComponentMin(ScaleVector)
4985     Записывает в MaxScale значение MaxScale.ComponentMax(ScaleVector)
4988 Иначе
4990   Записывает в MinScale значение FVector(1.0f)
4991   Записывает в MaxScale значение FVector(1.0f)
```

<a id="sym-1329743"></a>

## UInstancedStaticMeshComponent::OnRegister

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 4995 · function

```
void UInstancedStaticMeshComponent::OnRegister()
```

AST с фрагментами · строки 4995–5016

```
4997 Объявляет — TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::OnRegister())
4998 Вызывает Super::OnRegister()
5000 Записывает в PreviousComponentTransform значение GetComponentTransform()
5002 Если (FApp::CanEverRender() && !HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
5004   Вызывает InitializeInstancingRandomSeed()
5007   Вызывает PrimitiveInstanceDataManager.OnRegister(PerInstanceSMData.Num())
5012 Если (bNavigationRelevant && SupportsPartialNavigationUpdate())
5014   Вызывает PartialNavigateUpdateForCurrentInstances()
```

<a id="sym-1329744"></a>

## UInstancedStaticMeshComponent::OnUnregister

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5018 · function

```
void UInstancedStaticMeshComponent::OnUnregister()
```

AST · строки 5018–5028

```
5022 Если (bNavigationRelevant && SupportsPartialNavigationUpdate())
5024   Вызывает PartialNavigateUpdateForCurrentInstances()
5027 Вызывает Super::OnUnregister()
```

<a id="sym-1329745"></a>

## UInstancedStaticMeshComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5030 · function

```
void UInstancedStaticMeshComponent::OnActorEnableCollisionChanged()
```

AST · строки 5030–5041

```
5032 Вызывает Super::OnActorEnableCollisionChanged()
5034 Перебор — for (FBodyInstance* InstanceBody : *InstancePhysicsBodies)
5036   Если (InstanceBody)
5038     Вызывает InstanceBody->UpdatePhysicsFilterData()
```

<a id="sym-1329746"></a>

## UInstancedStaticMeshComponent::CanEditChange

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5045 · function

```
bool UInstancedStaticMeshComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 5045–5063

```
5047 Если (!Super::CanEditChange(InProperty))
5049   Возвращает false
5052 Если (InProperty)
5054   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMData) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMCustomData) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, NumCustomDataFloats))
5058     Возвращает !ShouldInheritPerInstanceData()
5062 Возвращает true
```

<a id="sym-1329747"></a>

## UInstancedStaticMeshComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5065 · function

```
bool UInstancedStaticMeshComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST · строки 5065–5090

```
5067 Если (bConsiderOnlyBSP)
5069   Возвращает false
5072 Цикл — for (int32 Index = 0; Index < PerInstanceSMData.Num(); ++Index)
5074   Если (IsInstanceTouchingSelectionBox(Index, InSelBBox, bMustEncompassEntireComponent) && !bMustEncompassEntireComponent)
5076     Возвращает true
5078   Иначе
5078     Если (bMustEncompassEntireComponent)
5080       Возвращает false
5084 Если (PerInstanceSMData.Num() == 0)
5086   Возвращает Super::ComponentIsTouchingSelectionBox(InSelBBox, bConsiderOnlyBSP, bMustEncompassEntireComponent)
5089 Возвращает bMustEncompassEntireComponent
```

<a id="sym-1329748"></a>

## UInstancedStaticMeshComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5092 · function

```
bool UInstancedStaticMeshComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST · строки 5092–5117

```
5094 Если (bConsiderOnlyBSP)
5096   Возвращает false
5099 Цикл — for (int32 Index = 0; Index < PerInstanceSMData.Num(); ++Index)
5101   Если (IsInstanceTouchingSelectionFrustum(Index, InFrustum, bMustEncompassEntireComponent) && !bMustEncompassEntireComponent)
5103     Возвращает true
5105   Иначе
5105     Если (bMustEncompassEntireComponent)
5107       Возвращает false
5111 Если (PerInstanceSMData.Num() == 0)
5113   Возвращает Super::ComponentIsTouchingSelectionFrustum(InFrustum, bConsiderOnlyBSP, bMustEncompassEntireComponent)
5116 Возвращает bMustEncompassEntireComponent
```

<a id="sym-1329749"></a>

## UInstancedStaticMeshComponent::IsInstanceTouchingSelectionBox

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5119 · function

```
bool UInstancedStaticMeshComponent::IsInstanceTouchingSelectionBox(int32 InstanceIndex,const FBox & InBox,const bool bMustEncompassEntireInstance) const
```

AST · строки 5119–5194

```
5121 Если (PerInstanceSMData.IsValidIndex(InstanceIndex))
5123   Объявляет — const UStaticMesh* Mesh = GetStaticMesh();
5124   Если (Mesh && Mesh->HasValidRenderData())
5126     Объявляет — const FBoxSphereBounds& MeshBoundingBox = Mesh->GetBounds();
5128     Объявляет — FTransform InstanceTransfrom;
5129     Объявляет — const bool bWorldSpace = true;
5130     Вызывает GetInstanceTransform(InstanceIndex, InstanceTransfrom, bWorldSpace)
5132     Объявляет — const FBox& InstanceBoundingBox = MeshBoundingBox.TransformBy(InstanceTransfrom).GetBox();
5135     Если (InstanceBoundingBox.IsInside(InBox))
5137       Возвращает true
5141     Если (InBox.Intersect(InstanceBoundingBox))
5143       Объявляет — TArray<FVector> Vertex;
5145       Объявляет — const int32 MinLODIdx = GetStaticMesh()->GetMinLODIdx();
5146       Объявляет — const FStaticMeshLODResources* LODModel = GetStaticMesh()->GetRenderData()->GetCurrentFirstLOD(MinLODIdx);
5147       Если (!LODModel)
5149         Возвращает false
5152       Объявляет — const FIndexArrayView Indices = LODModel->IndexBuffer.GetArrayView();
5153       Объявляет — const FPositionVertexBuffer& Vertices = LODModel->VertexBuffers.PositionVertexBuffer;
5155       Перебор — for (const FStaticMeshSection& Section : LODModel->Sections)
5158         Цикл — for (int32 TriangleIndex = 0; TriangleIndex < (int32)Section.NumTriangles; TriangleIndex++)
5160           Вызывает Vertex.Empty(3)
5162           Объявляет — int32 FirstIndex = TriangleIndex * 3 + Section.FirstIndex;
5163           Цикл — for (int32 i = 0; i < 3; i++)
5165             Объявляет — int32 VertexIndex = Indices[FirstIndex + i];
5166             Объявляет — FVector LocalPosition(Vertices.VertexPosition(VertexIndex));
5167             Вызывает Vertex.Emplace(InstanceTransfrom.TransformPosition(LocalPosition))
5171           Объявляет — FSeparatingAxisPointCheck ThePointCheck(Vertex, InBox.GetCenter(), InBox.GetExtent(), false);
5172           Если (!bMustEncompassEntireInstance && ThePointCheck.bHit)
5175             Возвращает true
5177           Иначе
5177             Если (bMustEncompassEntireInstance && !ThePointCheck.bHit)
5180               Возвращает false
5188       Возвращает bMustEncompassEntireInstance
5193 Возвращает false
```

<a id="sym-1329750"></a>

## UInstancedStaticMeshComponent::IsInstanceTouchingSelectionFrustum

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5196 · function

```
bool UInstancedStaticMeshComponent::IsInstanceTouchingSelectionFrustum(int32 InstanceIndex,const FConvexVolume & InFrustum,const bool bMustEncompassEntireInstance) const
```

AST · строки 5196–5271

```
5198 Если (PerInstanceSMData.IsValidIndex(InstanceIndex))
5200   Объявляет — const UStaticMesh* Mesh = GetStaticMesh();
5201   Если (Mesh && Mesh->HasValidRenderData())
5203     Объявляет — const FBoxSphereBounds& MeshBoundingBox = Mesh->GetBounds();
5205     Объявляет — FTransform InstanceTransfrom;
5206     Объявляет — const bool bWorldSpace = true;
5207     Вызывает GetInstanceTransform(InstanceIndex, InstanceTransfrom, bWorldSpace)
5209     Объявляет — const FBoxSphereBounds& InstanceBoundingBox = MeshBoundingBox.TransformBy(InstanceTransfrom);
5212     Объявляет — bool bIsFullyInside = false;
5213     Если (InFrustum.IntersectBox(InstanceBoundingBox.Origin, InstanceBoundingBox.BoxExtent, bIsFullyInside))
5216       Если (bIsFullyInside)
5218         Возвращает true
5221       Объявляет — const int32 MinLODIdx = GetStaticMesh()->GetMinLODIdx();
5222       Объявляет — const FStaticMeshLODResources* LODModel = GetStaticMesh()->GetRenderData()->GetCurrentFirstLOD(MinLODIdx);
5223       Если (!LODModel)
5225         Возвращает false
5228       Объявляет — const FIndexArrayView Indices = LODModel->IndexBuffer.GetArrayView();
5229       Объявляет — const FPositionVertexBuffer& Vertices = LODModel->VertexBuffers.PositionVertexBuffer;
5231       Перебор — for (const FStaticMeshSection& Section : LODModel->Sections)
5234         Цикл — for (int32 TriangleIndex = 0; TriangleIndex < (int32)Section.NumTriangles; TriangleIndex++)
5236           Объявляет — int32 Index = TriangleIndex * 3 + Section.FirstIndex;
5238           Объявляет — FVector PointA(Vertices.VertexPosition(Indices[Index]));
5239           Объявляет — FVector PointB(Vertices.VertexPosition(Indices[Index + 1]));
5240           Объявляет — FVector PointC(Vertices.VertexPosition(Indices[Index + 2]));
5242           Записывает в PointA значение InstanceTransfrom.TransformPosition(PointA)
5243           Записывает в PointB значение InstanceTransfrom.TransformPosition(PointB)
5244           Записывает в PointC значение InstanceTransfrom.TransformPosition(PointC)
5246           Объявляет — bool bFullyContained = false;
5247           Объявляет — bool bIntersect = InFrustum.IntersectTriangle(PointA, PointB, PointC, bFullyContained);
5249           Если (!bMustEncompassEntireInstance && bIntersect)
5252             Возвращает true
5254           Иначе
5254             Если (bMustEncompassEntireInstance && !bFullyContained)
5257               Возвращает false
5265       Возвращает bMustEncompassEntireInstance
5270 Возвращает false
```

<a id="sym-1329751"></a>

## UInstancedStaticMeshComponent::MakeInstanceDataFlags

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5275 · function

```
FInstanceDataFlags UInstancedStaticMeshComponent::MakeInstanceDataFlags(bool bAnyMaterialHasPerInstanceRandom,bool bAnyMaterialHasPerInstanceCustomData) const
```

AST · строки 5275–5290

```
5277 Объявляет — FInstanceDataFlags Flags;
5278 Записывает в Flags.bHasPerInstanceRandom значение bAnyMaterialHasPerInstanceRandom
5279 Записывает в Flags.bHasPerInstanceCustomData значение bAnyMaterialHasPerInstanceCustomData && NumCustomDataFloats != 0
5280 Ветка препроцессора — #if WITH_EDITOR
5281   Записывает в Flags.bHasPerInstanceEditorData значение GIsEditor != 0 && bHasPerInstanceHitProxies
5284 Записывает в Flags.bHasPerInstanceLMSMUVBias значение IsStaticLightingAllowed()
5286 Записывает в Flags.bHasPerInstanceDynamicData значение PerInstancePrevTransform.Num() > 0 && PerInstancePrevTransform.Num() == GetInstanceCount()
5287 Вызывает check(!Flags.bHasPerInstanceDynamicData || Mobility != EComponentMobility::Static)
5289 Возвращает Flags
```

<a id="sym-1329752"></a>

## UInstancedStaticMeshComponent::PostLoad

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5292 · function

```
void UInstancedStaticMeshComponent::PostLoad()
```

AST · строки 5292–5348

```
5294 Вызывает Super::PostLoad()
5297 Если (ULevel* Level = GetComponentLevel())
5299   Если (Level->IsInstancedLevel())
5301     Вызывает InvalidateCachedBounds()
5307 Если ((PerInstanceSMData.Num() * NumCustomDataFloats) != PerInstanceSMCustomData.Num() && PerInstanceSMData.Num() > 0)
5310   Если (PerInstanceSMCustomData.Num() == 0)
5312     Вызывает UE_LOGF(LogStaticMesh, Warning, "%ls has %d instances, and %d NumCustomDataFloats, but no PerInstanceSMCustomData.  Allocating %d custom floats.", *GetFullName(), PerInstanceSMData.Num(), NumCustomDataFloats, PerInstanceSMData.Num() * NumCustomDataFloats)
5313     Вызывает PerInstanceSMCustomData.AddZeroed(PerInstanceSMData.Num() * NumCustomDataFloats)
5315   Иначе
5318     Вызывает UE_LOGF(LogStaticMesh, Warning, "%ls has %d instances, and %d NumCustomDataFloats, but has %d PerInstanceSMCustomData.  Allocating %d custom floats to match.", *GetFullName(), PerInstanceSMData.Num(), NumCustomDataFloats, PerInstanceSMCustomData.Num(), PerInstanceSMData.Num() * NumCustomDataFloats)
5320     Объявляет — const int32 NumCustomDataFloatsPrev = PerInstanceSMCustomData.Num() / PerInstanceSMData.Num();
5322     Объявляет — TArray<float> OldPerInstanceSMCustomData;
5323     Вызывает Exchange(OldPerInstanceSMCustomData, PerInstanceSMCustomData)
5326     Вызывает PerInstanceSMCustomData.AddZeroed(PerInstanceSMData.Num() * NumCustomDataFloats)
5328     Объявляет — const int32 NumFloatsToCopy = FMath::Min(NumCustomDataFloatsPrev, NumCustomDataFloats);
5331     Цикл — for (int32 InstanceID = 0; InstanceID < PerInstanceSMData.Num(); InstanceID++)
5333       Цикл — for (int32 CopyID = 0; CopyID < NumFloatsToCopy; CopyID++)
5335         Записывает в PerInstanceSMCustomData[InstanceID * NumCustomDataFloats + CopyID] значение OldPerInstanceSMCustomData[InstanceID * NumCustomDataFloatsPrev + CopyID]
5341 Если (!HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
5343   Вызывает PrimitiveInstanceDataManager.PostLoad(PerInstanceSMData.Num())
5347 Вызывает OnPostLoadPerInstanceData()
```

<a id="sym-1329753"></a>

## UInstancedStaticMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5350 · function

```
void UInstancedStaticMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

Передаёт управление FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData с аргументами *this, BasePrecachePSOParams, OutParams. Сам вызов записан как отдельная инструкция.

AST · строки 5350–5353

```
5352 Вызывает FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData(*this, BasePrecachePSOParams, OutParams)
```

<a id="sym-1329754"></a>

## UInstancedStaticMeshComponent::OnPostLoadPerInstanceData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5355 · function

```
void UInstancedStaticMeshComponent::OnPostLoadPerInstanceData()
```

AST · строки 5355–5376

```
5357 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::OnPostLoadPerInstanceData)
5359 Если (!HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
5361   Вызывает InitializeInstancingRandomSeed()
5364 Если (AActor* Owner = GetOwner())
5366   Объявляет — ULevel* OwnerLevel = Owner->GetLevel();
5367   Объявляет — UWorld* OwnerWorld = OwnerLevel ? OwnerLevel->OwningWorld.Get() : nullptr;
5368   Объявляет — ULevel* ActiveLightingScenario = OwnerWorld ? OwnerWorld->GetActiveLightingScenario() : nullptr;
5370   Если (ActiveLightingScenario && ActiveLightingScenario != OwnerLevel)
5373     Вызывает PrimitiveInstanceDataManager.BakedLightingDataChangedAll()
```

<a id="sym-1329755"></a>

## UInstancedStaticMeshComponent::FullNavigationUpdate

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5378 · function

```
void UInstancedStaticMeshComponent::FullNavigationUpdate()
```

Передаёт управление FNavigationSystem::UpdateComponentData с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 5378–5381

```
5380 Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1329756"></a>

## UInstancedStaticMeshComponent::PartialNavigateUpdateForCurrentInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5383 · function

```
void UInstancedStaticMeshComponent::PartialNavigateUpdateForCurrentInstances()
```

AST · строки 5383–5398

```
5385 Если (!IsNavigationRelevant() || PerInstanceSMData.IsEmpty())
5387   Завершает вызов без значения
5390 Объявляет — TArray<FTransform> NavigationUpdateTransforms;
5391 Вызывает NavigationUpdateTransforms.Reserve(PerInstanceSMData.Num())
5392 Цикл — for (int32 i = 0; i < PerInstanceSMData.Num(); i++)
5394   Вызывает NavigationUpdateTransforms.Add(FTransform(PerInstanceSMData[i].Transform) * GetComponentTransform())
5397 Вызывает PartialNavigationUpdates(NavigationUpdateTransforms)
```

<a id="sym-1329757"></a>

## UInstancedStaticMeshComponent::PartialNavigationUpdate

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5400 · function

```
void UInstancedStaticMeshComponent::PartialNavigationUpdate(int32 InstanceIdx)
```

AST · строки 5400–5413

```
5402 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedStaticMeshComponent::PartialNavigationUpdate)
5403 Если (!IsNavigationRelevant())
5405   Завершает вызов без значения
5408 Объявляет — FTransform InstanceTransform;
5409 Если (GetInstanceTransform(InstanceIdx, InstanceTransform, /*bWorldSpace*/true))
5411   Вызывает PartialNavigationUpdates({InstanceTransform})
```

<a id="sym-1329758"></a>

## UInstancedStaticMeshComponent::PartialNavigationUpdates

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5415 · function

```
void UInstancedStaticMeshComponent::PartialNavigationUpdates(const TConstArrayView<FTransform> InstanceTransforms)
```

AST · строки 5415–5440

```
5417 Если (!IsNavigationRelevant() || InstanceTransforms.IsEmpty())
5419   Завершает вызов без значения
5422 Объявляет — const FBox InstanceBounds = GetInstanceNavigationBounds();
5423 Если (InstanceBounds.IsValid)
5425   Если (CVarISMInvalidateCachedNavigationBoundsOnPartialNavigationUpdates.GetValueOnAnyThread() != 0)
5428     Вызывает CachedBounds[static_cast<int32>(EBoundsCacheType::Navigation)].Invalidate()
5432   Объявляет — TArray<FBox> DirtyAreas;
5433   Вызывает DirtyAreas.Reserve(InstanceTransforms.Num())
5434   Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
5436     Вызывает DirtyAreas.Emplace(InstanceBounds.TransformBy(InstanceTransform))
5438   Вызывает FNavigationSystem::OnObjectBoundsChanged(*this, GetNavigationBounds(), DirtyAreas)
```

<a id="sym-1329759"></a>

## UInstancedStaticMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5442 · function

```
bool UInstancedStaticMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 5442–5445

```
5444 Возвращает FInstancedStaticMeshComponentHelper::DoCustomNavigableGeometryExport(*this, GeomExport, FNavDataPerInstanceTransformDelegate::CreateUObject(this, &UInstancedStaticMeshComponent::GetNavigationPerInstanceTransforms))
```

<a id="sym-1329760"></a>

## UInstancedStaticMeshComponent::LineTraceComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5449 · function

```
bool UInstancedStaticMeshComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 5449–5467

```
5451 Объявляет — bool bHaveHit = InstancePhysicsBodies->LineTrace(OutHit, Start, End, Params.bTraceComplex, Params.bReturnPhysicalMaterial);
5453 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5454   Объявляет — UWorld* const World = GetWorld();
5455   Если (World && World->DebugDrawSceneQueries(Params.TraceTag))
5457     Объявляет — TArray<FHitResult> Hits;
5458     Если (bHaveHit)
5460       Вызывает Hits.Add(OutHit)
5462     Вызывает DrawLineTraces(GetWorld(), Start, End, Hits, DebugLineLifetime)
5466 Возвращает bHaveHit
```

<a id="sym-1329761"></a>

## UInstancedStaticMeshComponent::SweepComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5469 · function

```
bool UInstancedStaticMeshComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex)
```

Возвращает результат InstancePhysicsBodies->Sweep с аргументами OutHit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5469–5472

```
5471 Возвращает InstancePhysicsBodies->Sweep(OutHit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex)
```

<a id="sym-1329762"></a>

## UInstancedStaticMeshComponent::OverlapComponent

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5474 · function

```
bool UInstancedStaticMeshComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

Возвращает результат InstancePhysicsBodies->Overlap с аргументами Pos, Rot, CollisionShape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5474–5477

```
5476 Возвращает InstancePhysicsBodies->Overlap(Pos, Rot, CollisionShape)
```

<a id="sym-1329763"></a>

## UInstancedStaticMeshComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5479 · function

```
bool UInstancedStaticMeshComponent::ComponentOverlapComponentImpl(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const FCollisionQueryParams & Params)
```

AST · строки 5479–5489

```
5482 Если (PrimComp->IsA<UInstancedStaticMeshComponent>())
5484   Вызывает UE_LOGF(LogCollision, Warning, "ComponentOverlapComponent : (%ls) Does not support InstancedStaticMesh with Physics Asset", *PrimComp->GetPathName())
5485   Возвращает false
5488 Возвращает InstancePhysicsBodies->OverlapComponent(PrimComp->GetBodyInstance(), Pos, Quat)
```

<a id="sym-1329764"></a>

## UInstancedStaticMeshComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5491 · function

```
bool UInstancedStaticMeshComponent::ComponentOverlapMultiImpl(TArray<struct FOverlapResult> & OutOverlaps,const class UWorld * InWorld,const FVector & Pos,const FQuat & Rot,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 5491–5496

```
5493 Вызывает OutOverlaps.Reset()
5495 Возвращает InstancePhysicsBodies->OverlapMulti(OutOverlaps, Pos, Rot, TestChannel, Params, ObjectQueryParams)
```

<a id="sym-1329765"></a>

## UInstancedStaticMeshComponent::GetNavigationData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5498 · function

```
void UInstancedStaticMeshComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 5498–5501

```
5500 Вызывает FInstancedStaticMeshComponentHelper::GetNavigationData(*this, Data, FNavDataPerInstanceTransformDelegate::CreateUObject(this, &UInstancedStaticMeshComponent::GetNavigationPerInstanceTransforms))
```

<a id="sym-1329766"></a>

## UInstancedStaticMeshComponent::GetNavigationBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5503 · function

```
FBox UInstancedStaticMeshComponent::GetNavigationBounds() const
```

AST · строки 5503–5506

```
5505 Возвращает GetOrCalcBounds(GetComponentTransform(), EBoundsCacheType::Navigation).GetBox()
```

<a id="sym-1329767"></a>

## UInstancedStaticMeshComponent::IsNavigationRelevant

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5508 · function

```
bool UInstancedStaticMeshComponent::IsNavigationRelevant() const
```

AST · строки 5508–5511

```
5510 Возвращает GetInstanceCount() > 0 && Super::IsNavigationRelevant()
```

<a id="sym-1329768"></a>

## UInstancedStaticMeshComponent::ShouldSkipDirtyAreaOnAddOrRemove

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5513 · function

```
bool UInstancedStaticMeshComponent::ShouldSkipDirtyAreaOnAddOrRemove() const
```

Возвращает результат SupportsPartialNavigationUpdate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5513–5519

```
5518 Возвращает SupportsPartialNavigationUpdate()
```

<a id="sym-1329769"></a>

## UInstancedStaticMeshComponent::GetInstanceNavigationBounds

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5521 · function

```
FBox UInstancedStaticMeshComponent::GetInstanceNavigationBounds() const
```

Возвращает результат FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5521–5524

```
5523 Возвращает FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds(*this)
```

<a id="sym-1329770"></a>

## UInstancedStaticMeshComponent::GetNavigationPerInstanceTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5526 · function

```
void UInstancedStaticMeshComponent::GetNavigationPerInstanceTransforms(const FBox & AreaBox,TArray<FTransform> & InstanceData) const
```

Передаёт управление FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms с аргументами *this, AreaBox, InstanceData. Сам вызов записан как отдельная инструкция.

AST · строки 5526–5529

```
5528 Вызывает FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(*this, AreaBox, InstanceData)
```

<a id="sym-1329771"></a>

## UInstancedStaticMeshComponent::GetResourceSizeEx

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5531 · function

```
void UInstancedStaticMeshComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 5531–5548

```
5533 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
5536 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(InstancePhysicsBodies->GetBodies().GetAllocatedSize())
5537 Перебор — for (FBodyInstance* Body : *InstancePhysicsBodies)
5539   Если (Body != nullptr && Body->IsValidBodyInstance())
5541     Вызывает Body->GetBodyInstanceResourceSizeEx(CumulativeResourceSize)
5544 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PerInstanceSMData.GetAllocatedSize())
5545 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PerInstanceSMCustomData.GetAllocatedSize())
5546 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(InstanceReorderTable.GetAllocatedSize())
5547 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PrimitiveInstanceDataManager.GetAllocatedSize())
```

<a id="sym-1329772"></a>

## UInstancedStaticMeshComponent::BeginDestroy

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5550 · function

```
void UInstancedStaticMeshComponent::BeginDestroy()
```

AST · строки 5550–5560

```
5553 Если (FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.IsBound())
5555   Объявляет — FInstancedStaticMeshDelegates::FInstanceIndexUpdateData IndexUpdate{ FInstancedStaticMeshDelegates::EInstanceIndexUpdateType::Destroyed, GetInstanceCount() - 1 };
5556   Вызывает FInstancedStaticMeshDelegates::OnInstanceIndexUpdated.Broadcast(this, MakeArrayView(&IndexUpdate, 1))
5559 Вызывает Super::BeginDestroy()
```

<a id="sym-1329773"></a>

## UInstancedStaticMeshComponent::SetLODDistanceScale

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5562 · function

```
void UInstancedStaticMeshComponent::SetLODDistanceScale(float InLODDistanceScale)
```

AST · строки 5562–5569

```
5564 Если (InstanceLODDistanceScale != InLODDistanceScale)
5566   Записывает в InstanceLODDistanceScale значение InLODDistanceScale
5567   Вызывает MarkRenderStateDirty()
```

<a id="sym-1329774"></a>

## UInstancedStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5572 · function

```
void UInstancedStaticMeshComponent::PostStaticMeshCompilation()
```

AST · строки 5572–5582

```
5579 Вызывает UpdateBounds()
5581 Вызывает Super::PostStaticMeshCompilation()
```

<a id="sym-1329775"></a>

## UInstancedStaticMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5584 · function

```
void UInstancedStaticMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 5584–5656

```
5586 Если (PropertyChangedEvent.Property != NULL)
5588   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedStaticMeshComponent, PerInstanceSMData))
5590     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd || PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
5593       Объявляет — int32 AddedAtIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
5594       Вызывает check(AddedAtIndex != INDEX_NONE)
5596       Вызывает AddInstanceInternal(AddedAtIndex, &PerInstanceSMData[AddedAtIndex], PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd ? FTransform::Identity : FTransform(PerInstanceSMData[AddedAtIndex].Transform), /*bWorldSpace*/false)
5599       Записывает в bHasPerInstanceHitProxies значение true
5602       Вызывает PrimitiveInstanceDataManager.ClearChangeTracking()
5604     Иначе
5604       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
5606         Объявляет — int32 RemovedAtIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
5607         Вызывает check(RemovedAtIndex != INDEX_NONE)
5609         Вызывает RemoveInstanceInternal(RemovedAtIndex, true)
5611       Иначе
5611         Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
5613           Вызывает ClearInstances()
5615         Иначе
5615           Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
5618             Вызывает PrimitiveInstanceDataManager.Invalidate(PerInstanceSMData.Num())
5621     Вызывает MarkRenderStateDirty()
5623   Иначе
5623     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FInstancedStaticMeshInstanceData, Transform))
5625       Вызывает InvalidateCachedBounds()
5627       Если (!SupportsPartialNavigationUpdate())
5629         Вызывает FullNavigationUpdate()
5633       Вызывает PrimitiveInstanceDataManager.TransformsChangedAll()
5635     Иначе
5635       Если (PropertyChangedEvent.Property->GetFName() == "NumCustomDataFloats")
5638         Записывает в NumCustomDataFloats значение FMath::Max(NumCustomDataFloats, 0)
5641         Вызывает PerInstanceSMCustomData.Empty(PerInstanceSMData.Num() * NumCustomDataFloats)
5642         Вызывает PerInstanceSMCustomData.SetNumZeroed(PerInstanceSMData.Num() * NumCustomDataFloats)
5643         Вызывает PrimitiveInstanceDataManager.NumCustomDataChanged()
5645       Иначе
5645         Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName() == "PerInstanceSMCustomData")
5647           Объявляет — int32 ChangedCustomValueIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
5648           Если (ensure(NumCustomDataFloats > 0))
5650             Объявляет — int InstanceIndex = ChangedCustomValueIndex / NumCustomDataFloats;
5651             Вызывает PrimitiveInstanceDataManager.CustomDataChanged(InstanceIndex)
5655 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1329776"></a>

## UInstancedStaticMeshComponent::PostEditUndo

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5658 · function

```
void UInstancedStaticMeshComponent::PostEditUndo()
```

AST · строки 5658–5669

```
5660 Вызывает InvalidateCachedBounds()
5663 Вызывает PrimitiveInstanceDataManager.Invalidate(PerInstanceSMData.Num())
5664 Вызывает Super::PostEditUndo()
5666 Вызывает FNavigationSystem::UpdateComponentData(*this)
5668 Вызывает MarkRenderStateDirty()
```

<a id="sym-1329777"></a>

## UInstancedStaticMeshComponent::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5671 · function

```
void UInstancedStaticMeshComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 5671–5701

```
5673 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
5676 Объявляет — bool bNeedPrimitiveInstanceDataManagerCookedData = PrimitiveInstanceDataManager.ShouldWriteCookedData(TargetPlatform, PerInstanceSMData.Num());
5678 Объявляет — FInstanceUpdateComponentDesc ComponentData;
5679 Если (GetStaticMesh() != nullptr)
5681   Вызывает UpdateComponentToWorld()
5683   Если (bNeedPrimitiveInstanceDataManagerCookedData)
5693     Вызывает BuildComponentInstanceData(GMaxRHIShaderPlatform, ComponentData)
5697 Если (bNeedPrimitiveInstanceDataManagerCookedData)
5699   Вызывает PrimitiveInstanceDataManager.BeginCacheForCookedPlatformData(TargetPlatform, MoveTemp(ComponentData), MakeStridedView(PerInstanceSMData, &FInstancedStaticMeshInstanceData::Transform))
```

<a id="sym-1329778"></a>

## UInstancedStaticMeshComponent::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5703 · function

```
bool UInstancedStaticMeshComponent::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

Возвращает результат Super::IsCachedCookedPlatformDataLoaded с аргументами TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5703–5706

```
5705 Возвращает Super::IsCachedCookedPlatformDataLoaded(TargetPlatform)
```

<a id="sym-1329779"></a>

## UInstancedStaticMeshComponent::IsInstanceSelected

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5710 · function

```
bool UInstancedStaticMeshComponent::IsInstanceSelected(int32 InInstanceIndex) const
```

AST · строки 5710–5720

```
5712 Ветка препроцессора — #if WITH_EDITOR
5713   Если (SelectedInstances.IsValidIndex(InInstanceIndex))
5715     Возвращает SelectedInstances[InInstanceIndex]
5719 Возвращает false
```

<a id="sym-1329780"></a>

## UInstancedStaticMeshComponent::SelectInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5722 · function

```
void UInstancedStaticMeshComponent::SelectInstance(bool bInSelected,int32 InInstanceIndex,int32 InInstanceCount)
```

AST · строки 5722–5754

```
5724 Ветка препроцессора — #if WITH_EDITOR
5725   Если (InInstanceCount > 0 && DeletionState == EInstanceDeletionReason::NotDeleting)
5727     Если (PerInstanceSMData.Num() != SelectedInstances.Num())
5729       Вызывает SelectedInstances.Init(false, PerInstanceSMData.Num())
5732     Вызывает check(InInstanceIndex >= 0 && InInstanceCount > 0)
5733     Вызывает check(InInstanceIndex + InInstanceCount - 1 < SelectedInstances.Num())
5735     Вызывает PrimitiveInstanceDataManager.EditorDataChangedAll()
5736     Цикл — for (int32 InstanceIndex = InInstanceIndex; InstanceIndex < InInstanceIndex + InInstanceCount; InstanceIndex++)
5738       Если (SelectedInstances.IsValidIndex(InInstanceIndex))
5740         Записывает в SelectedInstances[InstanceIndex] значение bInSelected
5745     Если (SelectedInstances.Find(true) == INDEX_NONE)
5747       Вызывает SelectedInstances.Empty()
5751     Вызывает MarkRenderStateDirty()
```

<a id="sym-1329781"></a>

## UInstancedStaticMeshComponent::ClearInstanceSelection

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5756 · function

```
void UInstancedStaticMeshComponent::ClearInstanceSelection()
```

AST · строки 5756–5762

```
5758 Ветка препроцессора — #if WITH_EDITOR
5759   Вызывает SelectedInstances.Empty()
5760   Вызывает PrimitiveInstanceDataManager.EditorDataChangedAll()
```

<a id="sym-1329782"></a>

## UInstancedStaticMeshComponent::CanEditSMInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5764 · function

```
bool UInstancedStaticMeshComponent::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

AST · строки 5764–5768

```
5766 Вызывает check(InstanceId.ISMComponent == this)
5767 Возвращает IsEditableWhenInherited()
```

<a id="sym-1329783"></a>

## UInstancedStaticMeshComponent::CanMoveSMInstance

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5770 · function

```
bool UInstancedStaticMeshComponent::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

AST · строки 5770–5774

```
5772 Вызывает check(InstanceId.ISMComponent == this)
5773 Возвращает InWorldType == ETypedElementWorldType::Editor || InstanceId.ISMComponent->Mobility == EComponentMobility::Movable
```

<a id="sym-1329784"></a>

## UInstancedStaticMeshComponent::GetSMInstanceTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5776 · function

```
bool UInstancedStaticMeshComponent::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 5776–5780

```
5778 Вызывает check(InstanceId.ISMComponent == this)
5779 Возвращает GetInstanceTransform(InstanceId.InstanceIndex, OutInstanceTransform, bWorldSpace)
```

<a id="sym-1329785"></a>

## UInstancedStaticMeshComponent::SetSMInstanceTransform

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5782 · function

```
bool UInstancedStaticMeshComponent::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 5782–5786

```
5784 Вызывает check(InstanceId.ISMComponent == this)
5785 Возвращает UpdateInstanceTransform(InstanceId.InstanceIndex, InstanceTransform, bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1329786"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5788 · function

```
void UInstancedStaticMeshComponent::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

Передаёт управление check с аргументами InstanceId.ISMComponent == this. Сам вызов записан как отдельная инструкция.

AST · строки 5788–5791

```
5790 Вызывает check(InstanceId.ISMComponent == this)
```

<a id="sym-1329787"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5793 · function

```
void UInstancedStaticMeshComponent::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

Передаёт управление check с аргументами InstanceId.ISMComponent == this. Сам вызов записан как отдельная инструкция.

AST · строки 5793–5796

```
5795 Вызывает check(InstanceId.ISMComponent == this)
```

<a id="sym-1329788"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5798 · function

```
void UInstancedStaticMeshComponent::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

Передаёт управление check с аргументами InstanceId.ISMComponent == this. Сам вызов записан как отдельная инструкция.

AST · строки 5798–5801

```
5800 Вызывает check(InstanceId.ISMComponent == this)
```

<a id="sym-1329789"></a>

## UInstancedStaticMeshComponent::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5803 · function

```
void UInstancedStaticMeshComponent::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 5803–5807

```
5805 Вызывает check(InstanceId.ISMComponent == this)
5806 Вызывает SelectInstance(bIsSelected, InstanceId.InstanceIndex)
```

<a id="sym-1329790"></a>

## UInstancedStaticMeshComponent::DeleteSMInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5809 · function

```
bool UInstancedStaticMeshComponent::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

AST · строки 5809–5821

```
5811 Объявляет — TArray<int32> InstanceIndices;
5812 Вызывает InstanceIndices.Reserve(InstanceIds.Num())
5813 Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
5815   Вызывает check(InstanceId.ISMComponent == this)
5816   Вызывает InstanceIndices.Add(InstanceId.InstanceIndex)
5819 Вызывает Modify()
5820 Возвращает RemoveInstances(InstanceIndices)
```

<a id="sym-1329791"></a>

## UInstancedStaticMeshComponent::DuplicateSMInstances

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5823 · function

```
bool UInstancedStaticMeshComponent::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

AST · строки 5823–5844

```
5825 Объявляет — TArray<FTransform> NewInstanceTransforms;
5826 Вызывает NewInstanceTransforms.Reserve(InstanceIds.Num())
5827 Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
5829   Вызывает check(InstanceId.ISMComponent == this)
5830   Объявляет — FTransform& NewInstanceTransform = NewInstanceTransforms.Add_GetRef(FTransform::Identity);
5831   Вызывает GetInstanceTransform(InstanceId.InstanceIndex, NewInstanceTransform)
5834 Вызывает Modify()
5835 Объявляет — const TArray<int32> NewInstanceIndices = AddInstances(NewInstanceTransforms, /*bShouldReturnIndices*/true);
5837 Вызывает OutNewInstanceIds.Reset(NewInstanceIndices.Num())
5838 Перебор — for (int32 NewInstanceIndex : NewInstanceIndices)
5840   Вызывает OutNewInstanceIds.Add(FSMInstanceId{ this, NewInstanceIndex })
5843 Возвращает true
```

<a id="sym-1329792"></a>

## UInstancedStaticMeshComponent::InitializeInstancingRandomSeed

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5846 · function

```
void UInstancedStaticMeshComponent::InitializeInstancingRandomSeed(const bool bAllowRandomSeedValue)
```

AST · строки 5846–5883

```
5848 Объявляет — auto GenerateSeedFromObjectPath = [this]() -> int32 { TStringBuilder<256> ResultBuilder; GetPathName(nullptr, ResultBuilder); int32 RandomSeed = (int32)CityHash32((const char*)ResultBuilder.GetData(), ResultBuilder.Len() * sizeof(decltype(ResultBuilder)::ElementType)); if (RandomSeed == 0) { // If the resulting hash is still zero (unlikely, but possible), we fall back to a fixed default value. RandomSeed = 42; } return RandomSeed; };
5865 Если (bAllowRandomSeedValue)
5869   Объявляет — int32 SeedFromPath = GenerateSeedFromObjectPath();
5870   Цикл с условием — while (InstancingRandomSeed == 0 || InstancingRandomSeed == SeedFromPath)
5872     Записывает в InstancingRandomSeed значение FMath::Rand()
5875 Иначе
5878   Если (InstancingRandomSeed == 0)
5880     Записывает в InstancingRandomSeed значение GenerateSeedFromObjectPath()
```

<a id="sym-1329793"></a>

## UInstancedStaticMeshComponent::InitializeInstancingRandomSeed::__anon1719e4660d02

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5849 · function

```
int32 UInstancedStaticMeshComponent::InitializeInstancingRandomSeed::__anon1719e4660d02()
```

Лямбда AST · строки 5849–5860

```
5848 Захват лямбды — [this]
5850 Объявляет — TStringBuilder<256> ResultBuilder;
5851 Вызывает GetPathName(nullptr, ResultBuilder)
5852 Объявляет — int32 RandomSeed = (int32)CityHash32((const char*)ResultBuilder.GetData(), ResultBuilder.Len() * sizeof(decltype(ResultBuilder)::ElementType));
5853 Если (RandomSeed == 0)
5856   Записывает в RandomSeed значение 42
5859 Возвращает RandomSeed
```

<a id="sym-1329794"></a>

## FInstancedStaticMeshVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/InstancedStaticMesh.cpp, строка 5885 · function

```
void FInstancedStaticMeshVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 5885–5934

```
5898 Объявляет — FRHIUniformBuffer* VertexFactoryUniformBuffer = static_cast<FRHIUniformBuffer*>(BatchElement.VertexFactoryUserData);
5899 Вызывает FLocalVertexFactoryShaderParametersBase::GetElementShaderBindingsBase(Scene, View, Shader, InputStreamType, FeatureLevel, VertexFactory, BatchElement, VertexFactoryUniformBuffer, ShaderBindings, VertexStreams)
5901 Объявляет — const FInstancingUserData* InstancingUserData = (const FInstancingUserData*)BatchElement.UserData;
5902 Объявляет — const auto* InstancedVertexFactory = static_cast<const FInstancedStaticMeshVertexFactory*>(VertexFactory);
5903 Объявляет — const int32 InstanceOffsetValue = BatchElement.UserIndex;
5905 Вызывает ShaderBindings.Add(InstanceOffset, InstanceOffsetValue)
5907 Если (!UseGPUScene(Scene ? Scene->GetShaderPlatform() : GMaxRHIShaderPlatform))
5909   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FInstancedStaticMeshVertexFactoryUniformShaderParameters>(), InstancedVertexFactory->GetUniformBuffer())
5910   Если (InstancedVertexFactory->SupportsManualVertexFetch(FeatureLevel))
5912     Вызывает ShaderBindings.Add(VertexFetch_InstanceOriginBufferParameter, InstancedVertexFactory->GetInstanceOriginSRV())
5913     Вызывает ShaderBindings.Add(VertexFetch_InstanceTransformBufferParameter, InstancedVertexFactory->GetInstanceTransformSRV())
5914     Вызывает ShaderBindings.Add(VertexFetch_InstanceLightmapBufferParameter, InstancedVertexFactory->GetInstanceLightmapSRV())
5916   Если (InstanceOffsetValue > 0 && VertexStreams.Num() > 0)
5921     Вызывает VertexFactory->OffsetInstanceStreams(InstanceOffsetValue, InputStreamType, VertexStreams)
5925 Объявляет — FVector4f InstancingOffset(ForceInit);
5927 Если (InstancingUserData && BatchElement.InstancedLODRange)
5929   Записывает в InstancingOffset значение (FVector3f)InstancingUserData->InstancingOffset
5931 Вызывает ShaderBindings.Add(InstancingOffsetParameter, InstancingOffset)
5933 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FInstancedStaticMeshVFLooseUniformShaderParameters>(), BatchElement.LooseParametersUniformBuffer)
```

<a id="sym-1329795"></a>

## HashLocalToWorld

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 50 · function

```
uint32 HashLocalToWorld(const FMatrix & M)
```

AST · строки 50–61

```
53 Объявляет — uint32 Hash = HashCombineFast( GetTypeHash(FMath::RoundToInt64(M.M[0][0])), GetTypeHash(FMath::RoundToInt64(M.M[0][1])), GetTypeHash(FMath::RoundToInt64(M.M[0][2])), GetTypeHash(FMath::RoundToInt64(M.M[1][0])), GetTypeHash(FMath::RoundToInt64(M.M[1][1])), GetTypeHash(FMath::RoundToInt64(M.M[1][2])), GetTypeHash(FMath::RoundToInt64(M.M[2][0])), GetTypeHash(FMath::RoundToInt64(M.M[2][1])), GetTypeHash(FMath::RoundToInt64(M.M[2][2])), GetTypeHash(FMath::RoundToInt64(M.M[3][0])), GetTypeHash(FMath::RoundToInt64(M.M[3][1])), GetTypeHash(FMath::RoundToInt64(M.M[3][2])) );
60 Возвращает Hash
```

<a id="sym-1329796"></a>

## FPrimitiveInstanceDataManager::FPrimitiveInstanceDataManager

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 63 · function

```
FPrimitiveInstanceDataManager::FPrimitiveInstanceDataManager(UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 63–83

```
64 Инициализирует — : bNumCustomDataChanged(false) , bBakedLightingDataChanged(false) , bTransformChangedAllInstances(false) #if WITH_EDITOR , bAnyEditorDataChanged(false) #endif , bPrimitiveTransformChanged(false) , bAnyInstanceChange(false) , bComponentMarkedDirty(false) , bEnableTracking(false) , bFirstFlush(true) , PrimitiveComponent(InPrimitiveComponent)
78 Если (PrimitiveComponent.IsValid() && PrimitiveComponent->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
80   Записывает в TrackingState значение ETrackingState::Disabled
82 Вызывает LOG_INST_DATA(TEXT("FPrimitiveInstanceDataManager %s, TrackingState=%s"), *PrimitiveComponent->GetFullName(), TrackingState == ETrackingState::Disabled ? TEXT("Disabled") : TEXT("Initial"))
```

<a id="sym-1329797"></a>

## FPrimitiveInstanceDataManager::SetMode

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 85 · function

```
void FPrimitiveInstanceDataManager::SetMode(EMode InMode)
```

AST · строки 85–94

```
87 Если (InMode != Mode)
90   Вызывает check(GetMaxInstanceIndex() == 0)
91   Вызывает Invalidate(0)
93 Записывает в Mode значение InMode
```

<a id="sym-1329798"></a>

## FPrimitiveInstanceDataManager::Add

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 96 · function

```
void FPrimitiveInstanceDataManager::Add(int32 InInstanceAddAtIndex,bool bInsert)
```

AST · строки 96–170

```
98 Если (GetState() == ETrackingState::Disabled)
100   Завершает вызов без значения
103 Вызывает ValidateMapping()
106 Вызывает check(Mode != EMode::ExternalLegacyData)
109 Объявляет — bool bIsActualInsert = bInsert && InInstanceAddAtIndex != GetMaxInstanceIndex();
112 Если (bIsActualInsert && HasIdentityMapping())
114   Вызывает CreateExplicitIdentityMapping()
117 Вызывает check(bInsert || InInstanceAddAtIndex == GetMaxInstanceIndex())
119 Вызывает MarkComponentRenderInstancesDirty()
121 Если (HasIdentityMapping())
123   Объявляет — int32 InstanceId = NumInstances++;
124   Вызывает MarkChangeHelper<EChangeFlag::Added>(InstanceId)
126   Вызывает LOG_INST_DATA(TEXT("Add(IDX: %d, bInsert: %d) -> Id: %d"), InInstanceAddAtIndex, bInsert ? 1 : 0, InstanceId)
127   Завершает вызов без значения
130 Объявляет — FPrimitiveInstanceId InstanceId{ValidInstanceIdMask.FindAndSetFirstZeroBit(IdSearchStartIndex)};
131 Если (!InstanceId.IsValid())
133   Записывает в InstanceId значение FPrimitiveInstanceId{ValidInstanceIdMask.Add(true)}
136 Записывает в IdSearchStartIndex значение InstanceId.Id
137 Вызывает IdToIndexMap.SetNumUninitialized(ValidInstanceIdMask.Num())
140 Если (InInstanceAddAtIndex != IndexToIdMap.Num())
142   Вызывает check(bInsert)
143   Записывает в IdToIndexMap[InstanceId.Id] значение InInstanceAddAtIndex
144   Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), InstanceId.Id, InInstanceAddAtIndex)
146   Вызывает IndexToIdMap.Insert(InstanceId, InInstanceAddAtIndex)
148   Цикл — for (int32 Index = InInstanceAddAtIndex + 1; Index < IndexToIdMap.Num(); ++Index)
150     Объявляет — FPrimitiveInstanceId MovedId = IndexToIdMap[Index];
151     Записывает в IdToIndexMap[MovedId.Id] значение Index
152     Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), MovedId.GetAsIndex(), Index)
153     Вызывает InstanceUpdateTracker.MarkIndex<EChangeFlag::IndexChanged>(Index, GetMaxInstanceIndex())
156 Иначе
158   Объявляет — int32 InstanceIndex = IndexToIdMap.Num();
159   Записывает в IdToIndexMap[InstanceId.Id] значение InstanceIndex
160   Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), InstanceId.Id, InstanceIndex)
162   Вызывает IndexToIdMap.Add(InstanceId)
164 Записывает в NumInstances значение IndexToIdMap.Num()
165 Вызывает check(ValidInstanceIdMask.Num() >= NumInstances)
166 Вызывает MarkChangeHelper<EChangeFlag::Added>(InstanceId)
167 Вызывает LOG_INST_DATA(TEXT("Add(IDX: %d, bInsert: %d) -> Id: %d"), InInstanceAddAtIndex, bInsert, InstanceId.Id)
169 Вызывает ValidateMapping()
```

<a id="sym-1329799"></a>

## FPrimitiveInstanceDataManager::RemoveAtSwap

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 172 · function

```
void FPrimitiveInstanceDataManager::RemoveAtSwap(int32 InstanceIndex)
```

AST · строки 172–219

```
174 Если (GetState() == ETrackingState::Disabled)
176   Завершает вызов без значения
179 Вызывает ValidateMapping()
181 Вызывает check(Mode != EMode::ExternalLegacyData)
183 Объявляет — FPrimitiveInstanceId InstanceId = IndexToId(InstanceIndex);
185 Вызывает InstanceUpdateTracker.RemoveAtSwap(InstanceId, InstanceIndex, GetMaxInstanceIndex())
188 Объявляет — const bool bCausesReordering = InstanceIndex != NumInstances - 1;
189 Если (bCausesReordering && HasIdentityMapping())
191   Вызывает CreateExplicitIdentityMapping()
194 Вызывает MarkComponentRenderInstancesDirty()
196 Вызывает FreeInstanceId(InstanceId)
199 Если (HasIdentityMapping())
201   Вызывает check(!bCausesReordering)
202   Операция — --NumInstances
203   Вызывает LOG_INST_DATA(TEXT("RemoveAtSwap(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
204   Завершает вызов без значения
207 Объявляет — FPrimitiveInstanceId LastInstanceId = IndexToIdMap.Pop();
208 Записывает в NumInstances значение IndexToIdMap.Num()
209 Вызывает check(ValidInstanceIdMask.Num() >= NumInstances)
211 Если (InstanceId != LastInstanceId)
213   Записывает в IdToIndexMap[LastInstanceId.Id] значение InstanceIndex
214   Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), LastInstanceId.Id, InstanceIndex)
215   Записывает в IndexToIdMap[InstanceIndex] значение LastInstanceId
217 Вызывает ValidateMapping()
218 Вызывает LOG_INST_DATA(TEXT("RemoveAtSwap(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
```

<a id="sym-1329800"></a>

## FPrimitiveInstanceDataManager::RemoveAt

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 221 · function

```
void FPrimitiveInstanceDataManager::RemoveAt(int32 InstanceIndex)
```

AST · строки 221–272

```
223 Если (GetState() == ETrackingState::Disabled)
225   Завершает вызов без значения
228 Вызывает ValidateMapping()
230 Вызывает check(Mode != EMode::ExternalLegacyData)
231 Объявляет — FPrimitiveInstanceId InstanceId = IndexToId(InstanceIndex);
233 Вызывает InstanceUpdateTracker.RemoveAt(InstanceId, InstanceIndex, GetMaxInstanceIndex())
235 Объявляет — const bool bCausesReordering = InstanceIndex != NumInstances - 1;
236 Если (bCausesReordering && HasIdentityMapping())
238   Вызывает CreateExplicitIdentityMapping()
241 Вызывает MarkComponentRenderInstancesDirty()
242 Вызывает FreeInstanceId(InstanceId)
245 Если (HasIdentityMapping())
247   Вызывает check(!bCausesReordering)
248   Операция — --NumInstances
249   Вызывает LOG_INST_DATA(TEXT("RemoveAt(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
250   Завершает вызов без значения
253 Если (InstanceIndex == IndexToIdMap.Num() - 1)
255   Вызывает IndexToIdMap.SetNum(InstanceIndex)
257 Иначе
259   Вызывает IndexToIdMap.RemoveAt(InstanceIndex)
260   Цикл — for (int32 Index = InstanceIndex; Index < IndexToIdMap.Num(); ++Index)
262     Объявляет — FPrimitiveInstanceId MovedId = IndexToIdMap[Index];
263     Записывает в IdToIndexMap[MovedId.Id] значение Index
264     Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), MovedId.GetAsIndex(), Index)
267 Записывает в NumInstances значение IndexToIdMap.Num()
268 Вызывает check(ValidInstanceIdMask.Num() >= NumInstances)
269 Вызывает LOG_INST_DATA(TEXT("RemoveAt(IDX: %d) -> Id: %d"), InstanceIndex, InstanceId.Id)
271 Вызывает ValidateMapping()
```

<a id="sym-1329801"></a>

## FPrimitiveInstanceDataManager::TransformChanged

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 274 · function

```
void FPrimitiveInstanceDataManager::TransformChanged(int32 InstanceIndex)
```

AST · строки 274–278

```
276 Вызывает LOG_INST_DATA(TEXT("TransformChanged(IDX: %d)"), InstanceIndex)
277 Вызывает MarkChangeHelper<EChangeFlag::TransformChanged>( InstanceIndex)
```

<a id="sym-1329802"></a>

## FPrimitiveInstanceDataManager::TransformChanged

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 280 · function

```
void FPrimitiveInstanceDataManager::TransformChanged(FPrimitiveInstanceId InstanceId)
```

AST · строки 280–284

```
282 Вызывает LOG_INST_DATA(TEXT("TransformChanged(ID: %d)"), InstanceId.Id)
283 Вызывает MarkChangeHelper<EChangeFlag::TransformChanged>(InstanceId)
```

<a id="sym-1329803"></a>

## FPrimitiveInstanceDataManager::TransformsChangedAll

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 286 · function

```
void FPrimitiveInstanceDataManager::TransformsChangedAll()
```

AST · строки 286–296

```
288 Если (GetState() == ETrackingState::Disabled)
290   Завершает вызов без значения
293 Вызывает LOG_INST_DATA(TEXT("TransformsChangedAll(%s)"), TEXT(""))
294 Записывает в bTransformChangedAllInstances значение true
295 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329804"></a>

## FPrimitiveInstanceDataManager::CustomDataChanged

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 298 · function

```
void FPrimitiveInstanceDataManager::CustomDataChanged(int32 InstanceIndex)
```

AST · строки 298–302

```
300 Вызывает LOG_INST_DATA(TEXT("CustomDataChanged(IDX: %d)"), InstanceIndex)
301 Вызывает MarkChangeHelper<EChangeFlag::CustomDataChanged>(InstanceIndex)
```

<a id="sym-1329805"></a>

## FPrimitiveInstanceDataManager::BakedLightingDataChanged

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 304 · function

```
void FPrimitiveInstanceDataManager::BakedLightingDataChanged(int32 InstanceIndex)
```

AST · строки 304–309

```
306 Вызывает LOG_INST_DATA(TEXT("BakedLightingDataChanged(IDX: %d)"), InstanceIndex)
307 Записывает в bBakedLightingDataChanged значение true
308 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329806"></a>

## FPrimitiveInstanceDataManager::BakedLightingDataChangedAll

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 311 · function

```
void FPrimitiveInstanceDataManager::BakedLightingDataChangedAll()
```

AST · строки 311–321

```
313 Если (GetState() == ETrackingState::Disabled)
315   Завершает вызов без значения
318 Вызывает LOG_INST_DATA(TEXT("BakedLightingDataChangedAll(%s)"), TEXT(""))
319 Записывает в bBakedLightingDataChanged значение true
320 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329807"></a>

## FPrimitiveInstanceDataManager::NumCustomDataChanged

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 323 · function

```
void FPrimitiveInstanceDataManager::NumCustomDataChanged()
```

AST · строки 323–333

```
325 Если (GetState() == ETrackingState::Disabled)
327   Завершает вызов без значения
330 Вызывает LOG_INST_DATA(TEXT("NumCustomDataChanged(%s)"), TEXT(""))
331 Записывает в bNumCustomDataChanged значение true
332 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329808"></a>

## FPrimitiveInstanceDataManager::EditorDataChangedAll

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 337 · function

```
void FPrimitiveInstanceDataManager::EditorDataChangedAll()
```

AST · строки 337–347

```
339 Если (GetState() == ETrackingState::Disabled)
341   Завершает вызов без значения
344 Вызывает LOG_INST_DATA(TEXT("EditorDataChangedAll(%s)"), TEXT(""))
345 Записывает в bAnyEditorDataChanged значение true
346 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329809"></a>

## FPrimitiveInstanceDataManager::PrimitiveTransformChanged

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 351 · function

```
void FPrimitiveInstanceDataManager::PrimitiveTransformChanged()
```

AST · строки 351–361

```
353 Если (GetState() == ETrackingState::Disabled)
355   Завершает вызов без значения
358 Вызывает LOG_INST_DATA(TEXT("PrimitiveTransformChanged(%s)"), TEXT(""))
359 Записывает в bPrimitiveTransformChanged значение true
360 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329810"></a>

## FPrimitiveInstanceDataManager::HasAnyInstanceChanges

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 363 · function

```
bool FPrimitiveInstanceDataManager::HasAnyInstanceChanges() const
```

AST с фрагментами · строки 363–370

```
365 Возвращает bAnyInstanceChange || bNumCustomDataChanged || bBakedLightingDataChanged || bTransformChangedAllInstances #if WITH_EDITOR || bAnyEditorDataChanged #endif || InstanceUpdateTracker.HasAnyChanges()
```

<a id="sym-1329811"></a>

## FChangeDesc::FChangeDesc

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 388 · function

```
FChangeDesc::FChangeDesc()
```

Выполняет присваивание Packed из 0u. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–391

```
390 Записывает в Packed значение 0u
```

<a id="sym-1329812"></a>

## FPrimitiveInstanceDataManager::InitChangeSet

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 426 · function

```
void FPrimitiveInstanceDataManager::InitChangeSet(const FChangeDesc & ChangeDesc,const FInstanceUpdateComponentDesc & ComponentData,FISMInstanceUpdateChangeSet & ChangeSet)
```

AST · строки 426–457

```
429 Записывает в ChangeSet.MaxInstanceId значение GetMaxInstanceId()
430 Записывает в ChangeSet.bIdentityIdMap значение IsIdentity()
431 Если (!IsIdentity())
433   Вызывает Gather(ChangeSet.GetIndexChangedDelta(), ChangeSet.IndexToIdMapDeltaData, IndexToIdMap)
436 Ветка препроцессора — #if WITH_EDITOR
437   Записывает в bAnyEditorDataChanged значение false
441 Записывает в ChangeSet.ForceFullFlags.bHasPerInstanceCustomData значение ChangeSet.ForceFullFlags.bHasPerInstanceCustomData || bNumCustomDataChanged
443 Записывает в bAnyInstanceChange значение false
444 Записывает в bTransformChangedAllInstances значение false
445 Записывает в bNumCustomDataChanged значение false
446 Записывает в bBakedLightingDataChanged значение false
448 Объявляет — const FVector3f PrimitiveWorldSpacePositionHigh = FDFVector3{ PrimitiveLocalToWorld.GetOrigin() }.High;
449 Записывает в ChangeSet.PrimitiveWorldSpaceOffset значение FVector{ PrimitiveWorldSpacePositionHigh }
450 Записывает в ChangeSet.PrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(PrimitiveWorldSpacePositionHigh, PrimitiveLocalToWorld).M
451 Записывает в ChangeSet.Flags значение Flags
452 Записывает в ChangeSet.AbsMaxDisplacement значение AbsMaxDisplacement
453 Записывает в ChangeSet.NumCustomDataFloats значение NumCustomDataFloats
456 Вызывает ChangeSet.SetSharedLocalBounds(ComponentData.StaticMeshBounds)
```

<a id="sym-1329813"></a>

## FPrimitiveInstanceDataManager::FlushChanges

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 459 · function

```
bool FPrimitiveInstanceDataManager::FlushChanges(FInstanceUpdateComponentDesc && ComponentData,bool bNewPrimitiveProxy)
```

AST · строки 459–742

```
461 Если (GetState() == ETrackingState::Disabled)
463   Возвращает false
467 Записывает в bComponentMarkedDirty значение false
470 Если (!Proxy)
472   Возвращает false
477 Объявляет — const bool bIsUnattached = bNewPrimitiveProxy && Proxy->bIsNew;
478 Записывает в Proxy->bIsNew значение false
481 Если (bFirstFlush && GetMaxInstanceIndex() == 0 && ComponentData.NumSourceInstances != 0)
483   Вызывает IdToIndexMap.Reset()
484   Вызывает IndexToIdMap.Reset()
485   Записывает в NumInstances значение ComponentData.NumSourceInstances
487 Записывает в bFirstFlush значение false
489 Объявляет — float NewAbsMaxDisplacement = FMath::Max(-ComponentData.PrimitiveMaterialDesc.MinMaxMaterialDisplacement.X, ComponentData.PrimitiveMaterialDesc.MinMaxMaterialDisplacement.Y) + ComponentData.PrimitiveMaterialDesc.MaxWorldPositionOffsetDisplacement;
492 Объявляет — bool bWasUpdateQueued = false;
494 Если (LegacyBuildData)
496   Вызывает LOG_INST_DATA(TEXT("Rebuild with EState::External %s"), TEXT(""))
498   Если (Mode == EMode::ExternalLegacyData)
500     Вызывает check(LegacyBuildData->LegacyInstanceReorderTable.IsEmpty())
501     Вызывает check(LegacyBuildData->InstanceIdIndexMap.GetMaxInstanceIndex() == LegacyBuildData->LegacyStaticMeshInstanceData->GetNumInstances())
503   Иначе
505     Вызывает check(LegacyBuildData->InstanceIdIndexMap.GetMaxInstanceIndex() == LegacyBuildData->LegacyInstanceReorderTable.Num())
509   Записывает в bPrimitiveTransformChanged значение false
510   Записывает в PrimitiveLocalToWorld значение ComponentData.PrimitiveLocalToWorld
511   Записывает в Flags значение ComponentData.Flags
512   Записывает в StaticMeshBounds значение ComponentData.StaticMeshBounds
513   Записывает в NumCustomDataFloats значение ComponentData.NumCustomDataFloats
515   Объявляет — FLegacyRebuildChangeSet ExternalChangeSet;
516   Объявляет — const FVector3f PrimitiveWorldSpacePositionHigh = FDFVector3{ PrimitiveLocalToWorld.GetOrigin() }.High;
517   Записывает в ExternalChangeSet.PrimitiveWorldSpaceOffset значение FVector{ PrimitiveWorldSpacePositionHigh }
518   Записывает в ExternalChangeSet.PrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(PrimitiveWorldSpacePositionHigh, PrimitiveLocalToWorld).M
519   Записывает в ExternalChangeSet.InstanceLocalBounds значение ComponentData.StaticMeshBounds
520   Записывает в ExternalChangeSet.Flags значение Flags
522   Записывает в ExternalChangeSet.LegacyStaticMeshInstanceData значение MoveTemp(LegacyBuildData->LegacyStaticMeshInstanceData)
523   Записывает в ExternalChangeSet.LegacyInstanceReorderTable значение MoveTemp(LegacyBuildData->LegacyInstanceReorderTable)
524   Записывает в ExternalChangeSet.InstanceIdIndexMap значение MoveTemp(LegacyBuildData->InstanceIdIndexMap)
525   Ветка препроцессора — #if WITH_EDITOR
526     Записывает в ExternalChangeSet.HitProxyContainer значение MakeOpaqueHitProxyContainer(LegacyBuildData->HitProxies)
529   Записывает в ExternalChangeSet.AbsMaxDisplacement значение NewAbsMaxDisplacement
532   Объявляет — FInstanceDataBufferHeader InstanceDataBufferHeader;
534   Записывает в InstanceDataBufferHeader.NumInstances значение ExternalChangeSet.LegacyStaticMeshInstanceData->GetNumInstances()
535   Записывает в InstanceDataBufferHeader.PayloadDataStride значение FInstanceSceneDataBuffers::CalcPayloadDataStride(ExternalChangeSet.Flags, NumCustomDataFloats, 0)
536   Записывает в InstanceDataBufferHeader.Flags значение ExternalChangeSet.Flags
538   Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, Proxy, InstanceDataBufferHeader, [ExternalChangeSet = MoveTemp(ExternalChangeSet), Proxy = Proxy] () mutable { FISMCInstanceDataSceneProxy &ProxyRef = *Proxy; // Forcibly destroy any tracking state ProxyRef.InstanceIdIndexMap = MoveTemp(ExternalChangeSet.InstanceIdIndexMap); #if WITH_EDITOR ProxyRef.HitProxyContainer = MoveTemp(ExternalChangeSet.HitProxyContainer); #endif FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(&ProxyRef)); FInstanceSceneDataBuffers::FWriteView WriteView = ProxyRef.InstanceSceneDataBuffers.BeginWriteAccess(AccessTag); WriteView.Flags = ExternalChangeSet.Flags; WriteView.PrimitiveToRelativeWorld = ExternalChangeSet.PrimitiveToRelativeWorld; WriteView.PrimitiveWorldSpaceOffset = ExternalChangeSet.PrimitiveWorldSpaceOffset; ProxyRef.InstanceSceneDataBuffers.EndWriteAccess(AccessTag); // TODO: DISP - Fix me (this comment came along from FPrimitiveSceneProxy::SetInstanceLocalBounds and is probably still true...) const FVector3f PadExtent = FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(ExternalChangeSet.PrimitiveToRelativeWorld, ExternalChangeSet.AbsMaxDisplacement); ExternalChangeSet.InstanceLocalBounds.Min -= PadExtent; ExternalChangeSet.InstanceLocalBounds.Max += PadExtent; ProxyRef.BuildFromLegacyData(MoveTemp(ExternalChangeSet.LegacyStaticMeshInstanceData), ExternalChangeSet.InstanceLocalBounds, MoveTemp(ExternalChangeSet.LegacyInstanceReorderTable)); check(ProxyRef.GetData().GetNumInstances() == ProxyRef.GetUpdateTaskInfo()->GetHeader().NumInstances); // Some instances may not be represented in the data due to density scaling, this should only be true if there is a reorder table that has the same size as the check(ProxyRef.GetData().GetNumInstances() <= ProxyRef.InstanceIdIndexMap.GetMaxInstanceIndex()); check(ProxyRef.GetUpdateTaskInfo()->GetHeader().Flags == ProxyRef.InstanceSceneDataBuffers.GetFlags()); })
567   Вызывает LegacyBuildData.Reset()
568   Записывает в bWasUpdateQueued значение true
571 Объявляет — FChangeDesc ChangeDesc;
575 Записывает в ChangeDesc.bUntrackedState значение GetState() != ETrackingState::Tracked && GetState() != ETrackingState::Optimized
578 Если (!ChangeDesc.bUntrackedState)
580   Записывает в ChangeDesc.bInstancesChanged значение HasAnyInstanceChanges()
582   Записывает в ChangeDesc.bPrimitiveTransformChanged значение !ComponentData.PrimitiveLocalToWorld.Equals(PrimitiveLocalToWorld, UE_SMALL_NUMBER)
583   Записывает в ChangeDesc.bMaterialUsageFlagsChanged значение Flags != ComponentData.Flags
584   Записывает в ChangeDesc.bMaxDisplacementChanged значение AbsMaxDisplacement != NewAbsMaxDisplacement
585   Записывает в ChangeDesc.bStaticMeshBoundsChanged значение !StaticMeshBounds.Equals(ComponentData.StaticMeshBounds)
589 Если (Mode == EMode::ExternalLegacyData && (!ComponentData.PrimitiveLocalToWorld.Equals(PrimitiveLocalToWorld, UE_SMALL_NUMBER)))
591   Записывает в ChangeDesc.bPrimitiveTransformChanged значение true
595 Объявляет — FMatrix PrevPrimitiveLocalToWorld = GetState() == ETrackingState::Initial ? ComponentData.PrimitiveLocalToWorld : PrimitiveLocalToWorld;
597 Записывает в PrimitiveLocalToWorld значение ComponentData.PrimitiveLocalToWorld
598 Записывает в AbsMaxDisplacement значение NewAbsMaxDisplacement
599 Записывает в StaticMeshBounds значение ComponentData.StaticMeshBounds
600 Записывает в Flags значение ComponentData.Flags
601 Записывает в NumCustomDataFloats значение ComponentData.NumCustomDataFloats
603 Объявляет — const bool bAnyChange = ChangeDesc.Packed != 0;
605 Если (!bAnyChange)
607   Возвращает bWasUpdateQueued
612 Если (ComponentData.NumSourceInstances == 0 && !ChangeDesc.bInstancesChanged && !(ChangeDesc.bPrimitiveTransformChanged && ComponentData.NumProxyInstances != 0))
615   Вызывает ClearChangeTracking()
616   Возвращает bWasUpdateQueued
620 Если (GetState() == ETrackingState::Optimized)
622   Ветка препроцессора — #if !UE_BUILD_SHIPPING
623     Объявляет — static bool bLoggedOnce = false;
624     Если (!bLoggedOnce)
626       Вызывает UE_LOGF(LogInstanceProxy, Log, "Discarded PrecomputedOptimizationData")
627       Записывает в bLoggedOnce значение true
630   Вызывает PrecomputedOptimizationData.Reset()
633 Объявляет — ETrackingState SuccessorTrackingState = ETrackingState::Tracked;
638 Объявляет — bool bNeedFullUpdate = ChangeDesc.bUntrackedState || ChangeDesc.bMaterialUsageFlagsChanged || GetState() == ETrackingState::Optimized;
641 Объявляет — FISMInstanceUpdateChangeSet ChangeSet(bNeedFullUpdate, MoveTemp(InstanceUpdateTracker), ComponentData.NumProxyInstances);
642 Записывает в ChangeSet.bUpdateAllInstanceTransforms значение ChangeDesc.bPrimitiveTransformChanged || bTransformChangedAllInstances
643 Записывает в ChangeSet.PostUpdateNumInstances значение ComponentData.NumProxyInstances
644 Записывает в ChangeSet.NumSourceInstances значение ComponentData.NumSourceInstances
647 Вызывает InitChangeSet(ChangeDesc, ComponentData, ChangeSet)
650 Если (Mode == EMode::Default)
652   Вызывает check(ChangeSet.LegacyInstanceReorderTable.IsEmpty())
653   Вызывает check(ComponentData.NumSourceInstances == GetMaxInstanceIndex())
654   Вызывает check(ComponentData.NumProxyInstances == GetMaxInstanceIndex())
658 Вызывает ComponentData.BuildChangeSet(ChangeSet)
661 Вызывает check(!ChangeSet.Flags.bHasPerInstanceCustomData || NumCustomDataFloats == ChangeSet.NumCustomDataFloats)
662 Вызывает checkSlow(ChangeSet.Flags.bHasPerInstanceCustomData || ChangeSet.GetCustomDataDelta().IsEmpty() && ChangeSet.PerInstanceCustomData.IsEmpty())
665 Если (ChangeSet.Flags.bHasPerInstanceDynamicData)
667   Объявляет — TOptional<FTransform> PreviousTransform = FMotionVectorSimulation::Get().GetPreviousTransform(PrimitiveComponent.Get());
668   Если (PreviousTransform.IsSet())
670     Записывает в ChangeSet.PreviousPrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(FVector3f{ ChangeSet.PrimitiveWorldSpaceOffset }, PreviousTransform.GetValue().ToMatrixWithScale()).M
672   Иначе
674     Записывает в ChangeSet.PreviousPrimitiveToRelativeWorld значение FDFMatrix::MakeToRelativeWorldMatrix(FVector3f{ ChangeSet.PrimitiveWorldSpaceOffset }, PrevPrimitiveLocalToWorld).M
679 Объявляет — FInstanceDataBufferHeader InstanceDataBufferHeader;
681 Записывает в InstanceDataBufferHeader.NumInstances значение ChangeSet.PostUpdateNumInstances
682 Записывает в InstanceDataBufferHeader.PayloadDataStride значение FInstanceSceneDataBuffers::CalcPayloadDataStride(ChangeSet.Flags, ChangeSet.NumCustomDataFloats, 0)
683 Записывает в InstanceDataBufferHeader.Flags значение ChangeSet.Flags
685 Вызывает CSV_CUSTOM_STAT_GLOBAL(NumInstanceTransformUpdates, ChangeSet.Transforms.Num(), ECsvCustomStatOp::Accumulate)
688 Если (Mode == EMode::ExternalLegacyData && ChangeDesc.bPrimitiveTransformChanged)
690   Вызывает LOG_INST_DATA(TEXT("Primitive Transform Update %s"), TEXT(""))
691   Записывает в SuccessorTrackingState значение ETrackingState::Initial
692   Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, Proxy, InstanceDataBufferHeader, [ChangeSet = MoveTemp(ChangeSet), Proxy = Proxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances] () mutable { Proxy->UpdatePrimitiveTransform(MoveTemp(ChangeSet)); check(NumHeaderInstances == Proxy->GeInstanceSceneDataBuffers()->GetNumInstances()); })
698 Иначе
698   Если (bNeedFullUpdate)
700     Вызывает LOG_INST_DATA(TEXT("Full Build %s"), TEXT(""))
701     Если (PrecomputedOptimizationData.IsValid())
703       Вызывает check(Mode == EMode::Default)
704       Вызывает check(ComponentData.ComponentMobility == EComponentMobility::Static || ComponentData.ComponentMobility == EComponentMobility::Stationary)
706       Вызывает LOG_INST_DATA(TEXT("  Optimized Build (%s)"), PrecomputedOptimizationData.IsValid() ? TEXT("Precomputed") : TEXT(""))
708       Если (PrecomputedOptimizationData->PrimitiveLocalToWorldHash == HashLocalToWorld(ComponentData.PrimitiveLocalToWorld))
710         Записывает в Proxy->bBuildOptimized значение true
711         Записывает в Proxy->PrecomputedOptimizationData значение PrecomputedOptimizationData
712         Записывает в SuccessorTrackingState значение ETrackingState::Optimized
714       Иначе
716         Вызывает PrecomputedOptimizationData.Reset()
720     Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, Proxy, InstanceDataBufferHeader, [ChangeSet = MoveTemp(ChangeSet), Proxy = Proxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances] () mutable { Proxy->Build(MoveTemp(ChangeSet)); check(NumHeaderInstances == Proxy->GeInstanceSceneDataBuffers()->GetNumInstances()); })
726   Иначе
728     Вызывает LOG_INST_DATA(TEXT("Delta Update %s"), TEXT(""))
729     Вызывает check(!ChangeDesc.bUntrackedState)
730     Вызывает DispatchInstanceDataUpdateTask(bIsUnattached, Proxy, InstanceDataBufferHeader, [ChangeSet = MoveTemp(ChangeSet), Proxy = Proxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances] () mutable { Proxy->Update(MoveTemp(ChangeSet)); check(NumHeaderInstances == Proxy->GeInstanceSceneDataBuffers()->GetNumInstances()); })
739 Записывает в TrackingState значение SuccessorTrackingState
741 Возвращает true
```

<a id="sym-1329814"></a>

## FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080202

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 539 · function

```
FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080202()
```

Лямбда AST · строки 539–565

```
538 Захват лямбды — [ExternalChangeSet = MoveTemp(ExternalChangeSet), Proxy = Proxy]
540 Объявляет — FISMCInstanceDataSceneProxy &ProxyRef = *Proxy;
543 Записывает в ProxyRef.InstanceIdIndexMap значение MoveTemp(ExternalChangeSet.InstanceIdIndexMap)
544 Ветка препроцессора — #if WITH_EDITOR
545   Записывает в ProxyRef.HitProxyContainer значение MoveTemp(ExternalChangeSet.HitProxyContainer)
547 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(&ProxyRef));
548 Объявляет — FInstanceSceneDataBuffers::FWriteView WriteView = ProxyRef.InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
549 Записывает в WriteView.Flags значение ExternalChangeSet.Flags
550 Записывает в WriteView.PrimitiveToRelativeWorld значение ExternalChangeSet.PrimitiveToRelativeWorld
551 Записывает в WriteView.PrimitiveWorldSpaceOffset значение ExternalChangeSet.PrimitiveWorldSpaceOffset
552 Вызывает ProxyRef.InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
555 Объявляет — const FVector3f PadExtent = FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(ExternalChangeSet.PrimitiveToRelativeWorld, ExternalChangeSet.AbsMaxDisplacement);
556 Обновляет ExternalChangeSet.InstanceLocalBounds.Min операцией -= с PadExtent
557 Обновляет ExternalChangeSet.InstanceLocalBounds.Max операцией += с PadExtent
559 Вызывает ProxyRef.BuildFromLegacyData(MoveTemp(ExternalChangeSet.LegacyStaticMeshInstanceData), ExternalChangeSet.InstanceLocalBounds, MoveTemp(ExternalChangeSet.LegacyInstanceReorderTable))
561 Вызывает check(ProxyRef.GetData().GetNumInstances() == ProxyRef.GetUpdateTaskInfo()->GetHeader().NumInstances)
563 Вызывает check(ProxyRef.GetData().GetNumInstances() <= ProxyRef.InstanceIdIndexMap.GetMaxInstanceIndex())
564 Вызывает check(ProxyRef.GetUpdateTaskInfo()->GetHeader().Flags == ProxyRef.InstanceSceneDataBuffers.GetFlags())
```

<a id="sym-1329815"></a>

## FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080302

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 693 · function

```
FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080302()
```

Лямбда AST · строки 693–696

```
692 Захват лямбды — [ChangeSet = MoveTemp(ChangeSet), Proxy = Proxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances]
694 Вызывает Proxy->UpdatePrimitiveTransform(MoveTemp(ChangeSet))
695 Вызывает check(NumHeaderInstances == Proxy->GeInstanceSceneDataBuffers()->GetNumInstances())
```

<a id="sym-1329816"></a>

## FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080402

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 721 · function

```
FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080402()
```

Лямбда AST · строки 721–724

```
720 Захват лямбды — [ChangeSet = MoveTemp(ChangeSet), Proxy = Proxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances]
722 Вызывает Proxy->Build(MoveTemp(ChangeSet))
723 Вызывает check(NumHeaderInstances == Proxy->GeInstanceSceneDataBuffers()->GetNumInstances())
```

<a id="sym-1329817"></a>

## FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080502

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 731 · function

```
FPrimitiveInstanceDataManager::FlushChanges::__anon5fdf5a080502()
```

Лямбда AST · строки 731–734

```
730 Захват лямбды — [ChangeSet = MoveTemp(ChangeSet), Proxy = Proxy, NumHeaderInstances = InstanceDataBufferHeader.NumInstances]
732 Вызывает Proxy->Update(MoveTemp(ChangeSet))
733 Вызывает check(NumHeaderInstances == Proxy->GeInstanceSceneDataBuffers()->GetNumInstances())
```

<a id="sym-1329818"></a>

## FPrimitiveInstanceDataManager::PostLoad

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 744 · function

```
void FPrimitiveInstanceDataManager::PostLoad(int32 InNumInstances)
```

AST · строки 744–752

```
746 Если (GetState() == ETrackingState::Disabled)
748   Завершает вызов без значения
751 Записывает в NumInstances значение InNumInstances
```

<a id="sym-1329819"></a>

## FPrimitiveInstanceDataManager::ClearIdTracking

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 754 · function

```
void FPrimitiveInstanceDataManager::ClearIdTracking(int32 InNumInstances)
```

AST · строки 754–770

```
756 Если (GetState() == ETrackingState::Disabled)
758   Завершает вызов без значения
762 Вызывает IndexToIdMap.Empty()
763 Вызывает IdToIndexMap.Empty()
764 Записывает в NumInstances значение InNumInstances
765 Вызывает ValidInstanceIdMask.Empty()
766 Записывает в IdSearchStartIndex значение 0
769 Вызывает ClearChangeTracking()
```

<a id="sym-1329820"></a>

## FPrimitiveInstanceDataManager::ClearChangeTracking

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 772 · function

```
void FPrimitiveInstanceDataManager::ClearChangeTracking()
```

AST · строки 772–792

```
774 Если (GetState() == ETrackingState::Disabled)
776   Завершает вызов без значения
780 Записывает в TrackingState значение ETrackingState::Initial
782 Вызывает LegacyBuildData.Reset()
783 Вызывает InstanceUpdateTracker.Reset()
784 Записывает в bNumCustomDataChanged значение false
785 Записывает в bBakedLightingDataChanged значение false
786 Записывает в bTransformChangedAllInstances значение false
788 Ветка препроцессора — #if WITH_EDITOR
789   Записывает в bAnyEditorDataChanged значение false
791 Записывает в bPrimitiveTransformChanged значение false
```

<a id="sym-1329821"></a>

## FPrimitiveInstanceDataManager::GetMaxInstanceId

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 794 · function

```
int32 FPrimitiveInstanceDataManager::GetMaxInstanceId() const
```

AST · строки 794–797

```
796 Возвращает HasIdentityMapping() ? NumInstances : ValidInstanceIdMask.Num()
```

<a id="sym-1329822"></a>

## FPrimitiveInstanceDataManager::GetMaxInstanceIndex

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 799 · function

```
int32 FPrimitiveInstanceDataManager::GetMaxInstanceIndex() const
```

AST · строки 799–802

```
801 Возвращает HasIdentityMapping() ? NumInstances : IndexToIdMap.Num()
```

<a id="sym-1329823"></a>

## FPrimitiveInstanceDataManager::CreateExplicitIdentityMapping

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 804 · function

```
void FPrimitiveInstanceDataManager::CreateExplicitIdentityMapping()
```

AST · строки 804–817

```
806 Вызывает check(HasIdentityMapping())
807 Вызывает IndexToIdMap.SetNumUninitialized(NumInstances)
808 Вызывает IdToIndexMap.SetNumUninitialized(NumInstances)
809 Цикл — for (int32 Index = 0; Index < NumInstances; ++Index)
811   Записывает в IndexToIdMap[Index] значение FPrimitiveInstanceId{Index}
812   Записывает в IdToIndexMap[Index] значение Index
814 Вызывает ValidInstanceIdMask.Reset()
815 Вызывает ValidInstanceIdMask.SetNum(NumInstances, true)
816 Записывает в IdSearchStartIndex значение NumInstances
```

<a id="sym-1329824"></a>

## FPrimitiveInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 820 · function

```
void FPrimitiveInstanceDataManager::MarkChangeHelper(int32 InstanceIndex)
```

AST · строки 820–837

```
822 Если (GetState() == ETrackingState::Disabled)
824   Завершает вызов без значения
827 Вызывает check(Mode != EMode::ExternalLegacyData)
829 Если (GetState() != ETrackingState::Tracked)
831   Записывает в bAnyInstanceChange значение true
832   Вызывает MarkComponentRenderInstancesDirty()
833   Завершает вызов без значения
835 Вызывает InstanceUpdateTracker.MarkIndex<Flag>(InstanceIndex, GetMaxInstanceIndex())
836 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329825"></a>

## FPrimitiveInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 840 · function

```
void FPrimitiveInstanceDataManager::MarkChangeHelper(FPrimitiveInstanceId InstanceId)
```

AST · строки 840–851

```
842 Вызывает check(Mode != EMode::ExternalLegacyData)
844 Если (GetState() != ETrackingState::Tracked)
846   Записывает в bAnyInstanceChange значение true
847   Вызывает MarkComponentRenderInstancesDirty()
848   Завершает вызов без значения
850 Вызывает MarkChangeHelper<Flag>(IdToIndex(InstanceId))
```

<a id="sym-1329826"></a>

## FPrimitiveInstanceDataManager::MarkComponentRenderInstancesDirty

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 853 · function

```
void FPrimitiveInstanceDataManager::MarkComponentRenderInstancesDirty()
```

AST · строки 853–863

```
855 Если (!bComponentMarkedDirty)
857   Если (UPrimitiveComponent *PrimitiveComponentPtr = PrimitiveComponent.Get())
859     Вызывает PrimitiveComponentPtr->MarkRenderInstancesDirty()
860     Записывает в bComponentMarkedDirty значение true
```

<a id="sym-1329827"></a>

## FPrimitiveInstanceDataManager::HasIdentityMapping

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 865 · function

```
bool FPrimitiveInstanceDataManager::HasIdentityMapping() const
```

Возвращает результат IndexToIdMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–868

```
867 Возвращает IndexToIdMap.IsEmpty()
```

<a id="sym-1329828"></a>

## FPrimitiveInstanceDataManager::FreeInstanceId

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 870 · function

```
void FPrimitiveInstanceDataManager::FreeInstanceId(FPrimitiveInstanceId InstanceId)
```

AST · строки 870–883

```
872 Вызывает LOG_INST_DATA(TEXT("FreeInstanceId(Id: %d)"), InstanceId.Id)
874 Если (!HasIdentityMapping())
876   Записывает в IdToIndexMap[InstanceId.Id] значение INDEX_NONE
877   Записывает в ValidInstanceIdMask[InstanceId.Id] значение false
879   Записывает в IdSearchStartIndex значение FMath::Min(IdSearchStartIndex, InstanceId.Id)
882 Вызывает LOG_INST_DATA(TEXT("IdToIndexMap[%d] = %d"), InstanceId.Id, INDEX_NONE)
```

<a id="sym-1329829"></a>

## FPrimitiveInstanceDataManager::GetOrCreateProxy

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 885 · function

```
TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> FPrimitiveInstanceDataManager::GetOrCreateProxy(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 885–914

```
887 Вызывает LOG_INST_DATA(TEXT("GetOrCreateProxy"))
888 Объявляет — FStaticShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
889 Если (Proxy && !Proxy->CheckPlatformFeatureLevel(ShaderPlatform, InFeatureLevel))
892   Вызывает Proxy.Reset()
893   Вызывает ClearChangeTracking()
896 Если (!Proxy)
898   Если (!UseGPUScene(ShaderPlatform))
901     Записывает в Proxy значение MakeShared<FISMCInstanceDataSceneProxyNoGPUScene>(ShaderPlatform, InFeatureLevel, Mode == EMode::Legacy)
903   Иначе
903     Если (Mode == EMode::Legacy || Mode == EMode::ExternalLegacyData)
905       Записывает в Proxy значение MakeShared<FISMCInstanceDataSceneProxyLegacyReordered>(ShaderPlatform, InFeatureLevel, Mode != EMode::ExternalLegacyData)
907     Иначе
909       Записывает в Proxy значение MakeShared<FISMCInstanceDataSceneProxy>(ShaderPlatform, InFeatureLevel)
913 Возвращает Proxy
```

<a id="sym-1329830"></a>

## FPrimitiveInstanceDataManager::Invalidate

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 916 · function

```
void FPrimitiveInstanceDataManager::Invalidate(int32 InNumInstances)
```

AST · строки 916–927

```
918 Вызывает LOG_INST_DATA(TEXT("Invalidate"))
919 Вызывает Proxy.Reset()
920 Вызывает ClearIdTracking(InNumInstances)
922 Если (UPrimitiveComponent *PrimitiveComponentPtr = PrimitiveComponent.Get())
924   Вызывает PrimitiveComponentPtr->MarkRenderStateDirty()
925   Записывает в bComponentMarkedDirty значение true
```

<a id="sym-1329831"></a>

## FPrimitiveInstanceDataManager::ValidateMapping

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 930 · function

```
void FPrimitiveInstanceDataManager::ValidateMapping() const
```

AST · строки 930–954

```
932 Вызывает check(HasIdentityMapping() || IndexToIdMap.Num() == NumInstances)
933 Цикл — for (int32 Index = 0; Index < IndexToIdMap.Num(); ++Index)
935   Объявляет — FPrimitiveInstanceId Id = IndexToIdMap[Index];
936   Вызывает check(ValidInstanceIdMask[Id.GetAsIndex()])
937   Вызывает check(Index == IdToIndexMap[Id.GetAsIndex()])
939 Цикл — for (int32 Id = 0; Id < IdToIndexMap.Num(); ++Id)
941   Объявляет — int32 Index = IdToIndexMap[Id];
942   Если (Index != INDEX_NONE)
944     Вызывает check(ValidInstanceIdMask[Id])
945     Вызывает check(IndexToIdMap[Index].GetAsIndex() == Id)
947   Иначе
949     Вызывает check(!ValidInstanceIdMask[Id])
952 Объявляет — int32 FirstFalse = ValidInstanceIdMask.Find(false);
953 Вызывает check(FirstFalse < 0 || FirstFalse >= IdSearchStartIndex)
```

<a id="sym-1329832"></a>

## FPrimitiveInstanceDataManager::MarkForRebuildFromLegacy

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 957 · function

```
void FPrimitiveInstanceDataManager::MarkForRebuildFromLegacy(TUniquePtr<FStaticMeshInstanceData> && InLegacyInstanceData,const TArray<int32> & InstanceReorderTable,const TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

AST · строки 957–994

```
959 Если (GetState() == ETrackingState::Disabled)
961   Завершает вызов без значения
964 Вызывает check(InLegacyInstanceData)
965 Если (Mode == EMode::ExternalLegacyData)
967   Вызывает check(InstanceReorderTable.IsEmpty())
968   Вызывает ClearIdTracking(InLegacyInstanceData->GetNumInstances())
969   Вызывает check(GetMaxInstanceIndex() == InLegacyInstanceData->GetNumInstances())
971 Иначе
974   Вызывает ClearIdTracking(InstanceReorderTable.Num())
978 Записывает в LegacyBuildData значение MakePimpl<FLegacyBuildData>()
981 Записывает в LegacyBuildData->LegacyStaticMeshInstanceData значение MoveTemp(InLegacyInstanceData)
982 Записывает в LegacyBuildData->LegacyInstanceReorderTable значение InstanceReorderTable
983 Записывает в LegacyBuildData->InstanceIdIndexMap значение FInstanceIdIndexMap(*this)
984 Ветка препроцессора — #if WITH_EDITOR
985   Записывает в LegacyBuildData->HitProxies значение HitProxies
988 Если (Mode != EMode::ExternalLegacyData)
991   Записывает в TrackingState значение ETrackingState::Tracked
993 Вызывает MarkComponentRenderInstancesDirty()
```

<a id="sym-1329833"></a>

## FPrimitiveInstanceDataManager::GetAllocatedSize

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 996 · function

```
SIZE_T FPrimitiveInstanceDataManager::GetAllocatedSize() const
```

AST · строки 996–1000

```
998 Возвращает ValidInstanceIdMask.GetAllocatedSize() + InstanceUpdateTracker.GetAllocatedSize()
```

<a id="sym-1329834"></a>

## FPrimitiveInstanceDataManager::OnRegister

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1002 · function

```
void FPrimitiveInstanceDataManager::OnRegister(int32 InNumInstances)
```

AST · строки 1002–1014

```
1004 Вызывает LOG_INST_DATA(TEXT("OnRegister(InNumInstances : %d) NumInstances: %d"), InNumInstances, NumInstances)
1006 Если (CVarInstanceDataResetTrackingOnRegister.GetValueOnGameThread())
1009   Если (Mode != EMode::ExternalLegacyData && InNumInstances != NumInstances)
1011     Вызывает ClearIdTracking(InNumInstances)
```

<a id="sym-1329835"></a>

## FPrimitiveInstanceDataManager::ShouldUsePrecomputed

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1016 · function

```
bool FPrimitiveInstanceDataManager::ShouldUsePrecomputed()
```

AST · строки 1016–1021

```
1018 Объявляет — static const auto CVarPrecomputed = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SceneCulling.Precomputed"));
1020 Возвращает CVarPrecomputed && CVarPrecomputed->GetValueOnAnyThread() != 0
```

<a id="sym-1329836"></a>

## FPrimitiveInstanceDataManager::ShouldWriteCookedData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1032 · function

```
bool FPrimitiveInstanceDataManager::ShouldWriteCookedData(const ITargetPlatform * TargetPlatform,int32 NumInstancesToBuildFor)
```

AST · строки 1032–1044

```
1034 Объявляет — EComponentMobility::Type Mobility = PrimitiveComponent.IsValid() ? PrimitiveComponent->Mobility.GetValue() : EComponentMobility::Type::Movable;
1037 Объявляет — bool bValidTypeAndMobility = Mode == EMode::Default && (Mobility == EComponentMobility::Static || Mobility == EComponentMobility::Stationary);
1039 Возвращает bValidTypeAndMobility && NumInstancesToBuildFor >= CVarInstanceDataMinInstanceCountToOptimize.GetValueOnAnyThread() && ShouldUsePrecomputed() && DoesTargetPlatformSupportNanite(TargetPlatform)
```

<a id="sym-1329837"></a>

## FPrimitiveInstanceDataManager::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1046 · function

```
void FPrimitiveInstanceDataManager::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform,FInstanceUpdateComponentDesc && ComponentData,TStridedView<FMatrix> InstanceTransforms)
```

AST · строки 1046–1065

```
1049 Если (PrecomputedOptimizationData.IsValid())
1051   Завершает вызов без значения
1054 Объявляет — bool bShouldBuild = ShouldWriteCookedData(TargetPlatform, InstanceTransforms.Num());
1057 Если (bShouldBuild && ComponentData.BuildChangeSet)
1059   Объявляет — uint32 StartTime = FPlatformTime::Cycles();
1060   Записывает в PrecomputedOptimizationData значение MakeShared<FISMPrecomputedSpatialHashData>(PrecomputeOptimizationData(MoveTemp(ComponentData), InstanceTransforms))
1061   Объявляет — uint32 EndtTime = FPlatformTime::Cycles();
1063   Вызывает UE_LOGF(LogInstanceProxy, Verbose, "Build Instance Spatial Hashes (%.2fms), Instances: %d, Hashes: %d, Remap Size: %d", FPlatformTime::ToMilliseconds( EndtTime - StartTime ), InstanceTransforms.Num(), PrecomputedOptimizationData->Hashes.Num(), PrecomputedOptimizationData->ProxyIndexToComponentIndexRemap.Num())
```

<a id="sym-1329838"></a>

## FPrimitiveInstanceDataManager::PrecomputeOptimizationData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1068 · function

```
FISMPrecomputedSpatialHashData FPrimitiveInstanceDataManager::PrecomputeOptimizationData(FInstanceUpdateComponentDesc && ComponentData,TStridedView<FMatrix> InstanceTransforms)
```

AST · строки 1068–1093

```
1070 Объявляет — const float LocalAbsMaxDisplacement = FMath::Max(-ComponentData.PrimitiveMaterialDesc.MinMaxMaterialDisplacement.X, ComponentData.PrimitiveMaterialDesc.MinMaxMaterialDisplacement.Y) + ComponentData.PrimitiveMaterialDesc.MaxWorldPositionOffsetDisplacement;
1073 Объявляет — const FVector3f PadExtent = FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(ComponentData.PrimitiveLocalToWorld, LocalAbsMaxDisplacement);
1074 Объявляет — FRenderBounds InstanceLocalBounds = ComponentData.StaticMeshBounds;
1075 Обновляет InstanceLocalBounds.Min операцией -= с PadExtent
1076 Обновляет InstanceLocalBounds.Max операцией += с PadExtent
1078 Объявляет — FSphere LocalInstanceSphere = InstanceLocalBounds.ToBoxSphereBounds().GetSphere();
1080 Объявляет — FInstanceDataHelpers::FSpatialHashResult SpatialHashResult = FInstanceDataHelpers::BuildSpatialHashData(InstanceTransforms.Num(), [&](int32 InstanceIndex) -> FSphere { FMatrix InstanceLocalToWorld = InstanceTransforms[InstanceIndex] * ComponentData.PrimitiveLocalToWorld; return LocalInstanceSphere.TransformBy(InstanceLocalToWorld); } );
1088 Объявляет — FISMPrecomputedSpatialHashData Result;
1089 Записывает в Result.Hashes значение MoveTemp(SpatialHashResult.SpatialHashes)
1090 Записывает в Result.ProxyIndexToComponentIndexRemap значение MoveTemp(SpatialHashResult.ReorderTable)
1091 Записывает в Result.PrimitiveLocalToWorldHash значение HashLocalToWorld(ComponentData.PrimitiveLocalToWorld)
1092 Возвращает Result
```

<a id="sym-1329839"></a>

## FPrimitiveInstanceDataManager::PrecomputeOptimizationData::__anon5fdf5a080602

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1082 · function

```
FSphere FPrimitiveInstanceDataManager::PrecomputeOptimizationData::__anon5fdf5a080602(int32 InstanceIndex)
```

Лямбда AST · строки 1082–1085

```
1081 Захват лямбды — [&]
1083 Объявляет — FMatrix InstanceLocalToWorld = InstanceTransforms[InstanceIndex] * ComponentData.PrimitiveLocalToWorld;
1084 Возвращает LocalInstanceSphere.TransformBy(InstanceLocalToWorld)
```

<a id="sym-1329840"></a>

## FPrimitiveInstanceDataManager::WriteCookedRenderData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1095 · function

```
void FPrimitiveInstanceDataManager::WriteCookedRenderData(FArchive & Ar,FInstanceUpdateComponentDesc && ComponentData,TStridedView<FMatrix> InstanceTransforms)
```

AST · строки 1095–1131

```
1097 Объявляет — bool bHasCookedData = false;
1099 Объявляет — bool bShouldBuild = ShouldWriteCookedData(Ar.CookingTarget(), InstanceTransforms.Num());
1101 Если (bShouldBuild)
1103   Если (!PrecomputedOptimizationData.IsValid())
1105     Если (ComponentData.BuildChangeSet)
1107       Записывает в PrecomputedOptimizationData значение MakeShared<const FISMPrecomputedSpatialHashData>(PrecomputeOptimizationData(MoveTemp(ComponentData), InstanceTransforms))
1111   Если (PrecomputedOptimizationData.IsValid())
1114     Объявляет — FISMPrecomputedSpatialHashData OptData = *PrecomputedOptimizationData;
1117     Записывает в bHasCookedData значение true
1118     Операция — Ar << bHasCookedData
1119     Операция — Ar << OptData.PrimitiveLocalToWorldHash
1121     Вызывает OptData.Hashes.BulkSerialize(Ar)
1122     Вызывает OptData.ProxyIndexToComponentIndexRemap.BulkSerialize(Ar)
1126 Если (!bHasCookedData)
1129   Операция — Ar << bHasCookedData
```

<a id="sym-1329841"></a>

## FPrimitiveInstanceDataManager::ReadCookedRenderData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataManager.cpp, строка 1134 · function

```
void FPrimitiveInstanceDataManager::ReadCookedRenderData(FArchive & Ar)
```

AST · строки 1134–1159

```
1136 Объявляет — bool bHasCookedData = false;
1137 Операция — Ar << bHasCookedData
1138 Если (bHasCookedData)
1140   Объявляет — FISMPrecomputedSpatialHashData Tmp;
1142   Операция — Ar << Tmp.PrimitiveLocalToWorldHash
1145   Вызывает Tmp.Hashes.BulkSerialize(Ar)
1147   Вызывает Tmp.ProxyIndexToComponentIndexRemap.BulkSerialize(Ar)
1150   Если (ShouldUsePrecomputed())
1152     Записывает в PrecomputedOptimizationData значение MakeShared<const FISMPrecomputedSpatialHashData>(Tmp)
1154   Иначе
1156     Вызывает PrecomputedOptimizationData.Reset()
```

<a id="sym-1329842"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogInstanceProxy)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1329843"></a>

## FISMCInstanceDataSceneProxy::FISMCInstanceDataSceneProxy

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 21 · function

```
FISMCInstanceDataSceneProxy::FISMCInstanceDataSceneProxy(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 21–26

```
22 Инициализирует — : ShaderPlatform(InShaderPlatform) , FeatureLevel(InFeatureLevel)
25 Записывает в bUseLegacyRenderingPath значение !UseGPUScene(ShaderPlatform)
```

<a id="sym-1329844"></a>

## FReorderTableIndexRemap::IsIdentity

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 30 · function

```
bool FReorderTableIndexRemap::IsIdentity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1329845"></a>

## FReorderTableIndexRemap::FReorderTableIndexRemap

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 32 · function

```
FReorderTableIndexRemap::FReorderTableIndexRemap(const TArray<int32> & InReorderTable,int32 InMaxValidIndex)
```

AST · строки 32–32

```
32 Инициализирует — : ReorderTable(InReorderTable), MaxValidIndex(InMaxValidIndex)
32 Пустое тело функции.
```

<a id="sym-1329846"></a>

## FReorderTableIndexRemap::ClampValidIndex

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 34 · function

```
int32 FReorderTableIndexRemap::ClampValidIndex(int32 Index) const
```

AST · строки 34–41

```
36 Если (Index < MaxValidIndex)
38   Возвращает Index
40 Возвращает INDEX_NONE
```

<a id="sym-1329847"></a>

## FReorderTableIndexRemap::operator []

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 43 · function

```
int32 FReorderTableIndexRemap::operator [](int32 InIndex) const
```

AST · строки 43–50

```
45 Если (ReorderTable.IsValidIndex(InIndex))
47   Возвращает ClampValidIndex(ReorderTable[InIndex])
49 Возвращает ClampValidIndex(InIndex)
```

<a id="sym-1329848"></a>

## FReorderTableIndexRemap::RemapDestIndex

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 52 · function

```
bool FReorderTableIndexRemap::RemapDestIndex(int32 & Index) const
```

AST · строки 52–56

```
54 Записывает в Index значение operator[](Index)
55 Возвращает Index != INDEX_NONE
```

<a id="sym-1329849"></a>

## FReorderTableIndexRemap::Remap

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 58 · function

```
bool FReorderTableIndexRemap::Remap(int32 & SrcIndex,int32 & DstIndex) const
```

AST · строки 58–62

```
60 Вызывает RemapDestIndex(DstIndex)
61 Возвращает DstIndex != INDEX_NONE
```

<a id="sym-1329850"></a>

## FReorderTableIndexRemap::Scatter

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 65 · function

```
void FReorderTableIndexRemap::Scatter(bool bHasData,const DeltaType & Delta,TArray<ValueType> & DestData,int32 NumOutElements,TArray<ValueType> && InData,int32 ElementStride=1) const
```

AST · строки 65–75

```
67 Если (bHasData)
69   Вызывает ::Scatter(Delta, DestData, NumOutElements, MoveTemp(InData), *this, ElementStride)
71 Иначе
73   Вызывает DestData.Reset()
```

<a id="sym-1329851"></a>

## FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 81 · function

```
FVector3f FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(const FRenderTransform & LocalToWorld,float PadAmount)
```

AST · строки 81–93

```
83 Если (FMath::Abs(PadAmount) < UE_SMALL_NUMBER)
85   Возвращает FVector3f::ZeroVector
88 Объявляет — FVector3f Scale = LocalToWorld.GetScale();
89 Возвращает FVector3f( Scale.X > 0.0f ? PadAmount / Scale.X : 0.0f, Scale.Y > 0.0f ? PadAmount / Scale.Y : 0.0f, Scale.Z > 0.0f ? PadAmount / Scale.Z : 0.0f)
```

<a id="sym-1329852"></a>

## FISMCInstanceDataSceneProxy::ApplyAttributeChanges

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 96 · function

```
void FISMCInstanceDataSceneProxy::ApplyAttributeChanges(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

AST · строки 96–146

```
98 Если (ChangeSet.Flags.bHasPerInstanceCustomData)
100   Записывает в ProxyData.NumCustomDataFloats значение ChangeSet.NumCustomDataFloats
101   Вызывает Scatter(ChangeSet.GetCustomDataDelta(), ProxyData.InstanceCustomData, ChangeSet.PostUpdateNumInstances, MoveTemp(ChangeSet.PerInstanceCustomData), IndexRemap, ProxyData.NumCustomDataFloats)
103 Иначе
105   Записывает в ProxyData.NumCustomDataFloats значение 0
106   Вызывает ProxyData.InstanceCustomData.Reset()
109 Вызывает Scatter(ChangeSet.Flags.bHasPerInstanceLMSMUVBias, ChangeSet.GetInstanceLightShadowUVBiasDelta(), ProxyData.InstanceLightShadowUVBias, ChangeSet.PostUpdateNumInstances, MoveTemp(ChangeSet.InstanceLightShadowUVBias), IndexRemap)
110 Ветка препроцессора — #if WITH_EDITOR
111   Вызывает Scatter(ChangeSet.Flags.bHasPerInstanceEditorData, ChangeSet.GetInstanceEditorDataDelta(), ProxyData.InstanceEditorData, ChangeSet.PostUpdateNumInstances, MoveTemp(ChangeSet.InstanceEditorData), IndexRemap)
114   Если (ChangeSet.HitProxyContainer)
116     Записывает в HitProxyContainer значение MoveTemp(ChangeSet.HitProxyContainer)
122 Если (ChangeSet.Flags.bHasPerInstanceRandom)
127   Вызывает ProxyData.InstanceRandomIDs.SetNumZeroed(ChangeSet.PostUpdateNumInstances)
128   Если (ChangeSet.GeneratePerInstanceRandomIds)
131     Объявляет — TArray<float> TmpInstanceRandomIDs;
132     Вызывает TmpInstanceRandomIDs.SetNumZeroed(ChangeSet.PostUpdateNumInstances)
133     Вызывает ChangeSet.GeneratePerInstanceRandomIds(TmpInstanceRandomIDs)
134     Объявляет — FIdentityDeltaRange PerInstanceRandomDelta(TmpInstanceRandomIDs.Num());
135     Вызывает Scatter(PerInstanceRandomDelta, ProxyData.InstanceRandomIDs, ChangeSet.PostUpdateNumInstances, MoveTemp(TmpInstanceRandomIDs), IndexRemap)
142 Иначе
144   Вызывает ProxyData.InstanceRandomIDs.Reset()
```

<a id="sym-1329853"></a>

## FISMCInstanceDataSceneProxy::ApplyDataChanges

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 149 · function

```
void FISMCInstanceDataSceneProxy::ApplyDataChanges(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,int32 PostUpdateNumInstances,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

AST · строки 149–179

```
151 Записывает в ProxyData.PrimitiveToRelativeWorld значение ChangeSet.PrimitiveToRelativeWorld
152 Записывает в ProxyData.PrimitiveWorldSpaceOffset значение ChangeSet.PrimitiveWorldSpaceOffset
154 Вызывает check(!ChangeSet.Flags.bHasPerInstanceLocalBounds)
156 Записывает в ProxyData.InstanceLocalBounds значение MoveTemp(ChangeSet.InstanceLocalBounds)
159 Объявляет — const FVector3f PadExtent = GetLocalBoundsPadExtent(ProxyData.PrimitiveToRelativeWorld, ChangeSet.AbsMaxDisplacement);
160 Перебор — for (FRenderBounds& Bounds : ProxyData.InstanceLocalBounds)
162   Обновляет Bounds.Min операцией -= с PadExtent
163   Обновляет Bounds.Max операцией += с PadExtent
167 Вызывает ApplyTransformUpdates(ChangeSet.GetTransformDelta(), IndexRemap, ChangeSet.PrimitiveToRelativeWorld, ChangeSet.Transforms, PostUpdateNumInstances, ProxyData.InstanceToPrimitiveRelative)
168 Если (ChangeSet.Flags.bHasPerInstanceDynamicData)
170   Объявляет — FRenderTransform PrevPrimitiveToRelativeWorld = ChangeSet.PreviousPrimitiveToRelativeWorld.Get(ChangeSet.PrimitiveToRelativeWorld);
171   Вызывает ApplyTransformUpdates(ChangeSet.GetTransformDelta(), IndexRemap, PrevPrimitiveToRelativeWorld, ChangeSet.PrevTransforms, PostUpdateNumInstances, ProxyData.PrevInstanceToPrimitiveRelative)
173 Иначе
175   Вызывает ProxyData.PrevInstanceToPrimitiveRelative.Reset()
178 Вызывает ApplyAttributeChanges(ChangeSet, IndexRemap, ProxyData)
```

<a id="sym-1329854"></a>

## FISMCInstanceDataSceneProxy::BuildFromOptimizedDataBuffers

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 181 · function

```
void FISMCInstanceDataSceneProxy::BuildFromOptimizedDataBuffers(FISMInstanceUpdateChangeSet & ChangeSet,FInstanceIdIndexMap & OutInstanceIdIndexMap,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

AST · строки 181–225

```
183 Вызывает SCOPED_NAMED_EVENT(FISMCInstanceDataSceneProxy_BuildFromOptimizedDataBuffers, FColor::Emerald)
185 Записывает в ProxyData.PrimitiveToRelativeWorld значение ChangeSet.PrimitiveToRelativeWorld
186 Записывает в ProxyData.PrimitiveWorldSpaceOffset значение ChangeSet.PrimitiveWorldSpaceOffset
188 Вызывает check(!ChangeSet.Flags.bHasPerInstanceLocalBounds)
191 Записывает в ProxyData.InstanceLocalBounds значение MoveTemp(ChangeSet.InstanceLocalBounds)
194 Объявляет — const FVector3f PadExtent = GetLocalBoundsPadExtent(ProxyData.PrimitiveToRelativeWorld, ChangeSet.AbsMaxDisplacement);
195 Перебор — for (FRenderBounds& Bounds : ProxyData.InstanceLocalBounds)
197   Обновляет Bounds.Min операцией -= с PadExtent
198   Обновляет Bounds.Max операцией += с PadExtent
202 Если (PrecomputedOptimizationData.IsValid())
204   Если (PrecomputedOptimizationData->ProxyIndexToComponentIndexRemap.IsEmpty())
206     Вызывает ApplyTransformUpdates(ChangeSet.GetTransformDelta(), FIdentityIndexRemap(), ChangeSet.PrimitiveToRelativeWorld, ChangeSet.Transforms, ChangeSet.PostUpdateNumInstances, ProxyData.InstanceToPrimitiveRelative)
207     Вызывает ApplyAttributeChanges(ChangeSet, FIdentityIndexRemap(), ProxyData)
209   Иначе
211     Объявляет — FSrcIndexRemap SortedInstancesRemap(PrecomputedOptimizationData->ProxyIndexToComponentIndexRemap);
212     Вызывает ApplyTransformUpdates(ChangeSet.GetTransformDelta(), SortedInstancesRemap, ChangeSet.PrimitiveToRelativeWorld, ChangeSet.Transforms, ChangeSet.PostUpdateNumInstances, ProxyData.InstanceToPrimitiveRelative)
213     Вызывает ApplyAttributeChanges(ChangeSet, SortedInstancesRemap, ProxyData)
217   Вызывает InstanceIdIndexMap.Reset(ChangeSet.PostUpdateNumInstances)
219   Вызывает InstanceSceneDataBuffers.SetImmutable(FInstanceSceneDataImmutable(PrecomputedOptimizationData->Hashes), ProxyData.AccessTag)
222   Вызывает PrecomputedOptimizationData.Reset()
223   Завершает вызов без значения
```

<a id="sym-1329855"></a>

## PadArrayWithZeroData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 228 · function

```
void PadArrayWithZeroData(bool bUsed,int32 DesiredSize,ValueArrayType & Array)
```

AST · строки 228–234

```
230 Если (bUsed)
232   Вызывает Array.SetNumZeroed(DesiredSize)
```

<a id="sym-1329856"></a>

## FISMCInstanceDataSceneProxy::TestAndApplyInstanceBufferSizeFixup

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 236 · function

```
void FISMCInstanceDataSceneProxy::TestAndApplyInstanceBufferSizeFixup(int32 PostUpdateNumInstances)
```

AST · строки 236–284

```
240 Если (!ensureMsgf(PostUpdateNumInstances == InstanceSceneDataBuffers.GetNumInstances(), TEXT("The number of instances does not match what was promised in the update dispatch! Padding with dummy transforms to prevent crashes!")))
242   Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
243   Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
244   Если (PostUpdateNumInstances != 0 && ProxyData.InstanceLocalBounds.IsEmpty())
246     Объявляет — static const FRenderBounds ZeroRenderBounds(FVector3f::ZeroVector, FVector3f::ZeroVector);
247     Вызывает ProxyData.InstanceLocalBounds.Add(ZeroRenderBounds)
251   Если (ProxyData.Flags.bHasPerInstancePayloadExtension && (ProxyData.InstancePayloadExtension.IsEmpty() || ProxyData.InstanceToPrimitiveRelative.IsEmpty() // or it is not divisible, then it is likely messed up somehow. || (ProxyData.InstancePayloadExtension.Num() % ProxyData.InstanceToPrimitiveRelative.Num()) != 0))
256     Записывает в ProxyData.Flags.bHasPerInstancePayloadExtension значение false
258   Иначе
260     Объявляет — int32 StrideInFloat4s = ProxyData.InstancePayloadExtension.Num() / ProxyData.InstanceToPrimitiveRelative.Num();
261     Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstancePayloadExtension, PostUpdateNumInstances * StrideInFloat4s, ProxyData.InstancePayloadExtension)
265   Вызывает ProxyData.InstanceToPrimitiveRelative.SetNumZeroed(PostUpdateNumInstances)
267   Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceCustomData, PostUpdateNumInstances * ProxyData.NumCustomDataFloats, ProxyData.InstanceCustomData)
268   Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceDynamicData, PostUpdateNumInstances, ProxyData.PrevInstanceToPrimitiveRelative)
269   Ветка препроцессора — #if WITH_EDITOR
270     Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceEditorData, PostUpdateNumInstances, ProxyData.InstanceEditorData)
272   Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceHierarchyOffset, PostUpdateNumInstances, ProxyData.InstanceHierarchyOffset)
273   Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceLMSMUVBias, PostUpdateNumInstances, ProxyData.InstanceLightShadowUVBias)
274   Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceLocalBounds, PostUpdateNumInstances, ProxyData.InstanceLocalBounds)
275   Вызывает PadArrayWithZeroData(ProxyData.Flags.bHasPerInstanceRandom, PostUpdateNumInstances, ProxyData.InstanceRandomIDs)
276   Если (ProxyData.Flags.bHasPerInstanceVisible)
278     Вызывает ProxyData.VisibleInstances.SetNum(PostUpdateNumInstances, false)
281   Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
```

<a id="sym-1329857"></a>

## FISMCInstanceDataSceneProxy::Build

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 286 · function

```
void FISMCInstanceDataSceneProxy::Build(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 286–324

```
288 Вызывает SCOPED_NAMED_EVENT(FISMCInstanceDataSceneProxy_Build, FColor::Emerald)
290 Вызывает DecStatCounters()
291 Вызывает check(ChangeSet.IsFullUpdate())
292 Вызывает checkSlow(!ChangeSet.GetTransformDelta().IsDelta())
293 Вызывает checkSlow(!ChangeSet.GetCustomDataDelta().IsDelta() || (!ChangeSet.Flags.bHasPerInstanceCustomData && ChangeSet.GetCustomDataDelta().IsEmpty()))
294 Вызывает checkSlow(!ChangeSet.GetInstanceLightShadowUVBiasDelta().IsDelta() || ChangeSet.GetInstanceLightShadowUVBiasDelta().IsEmpty())
295 Ветка препроцессора — #if WITH_EDITOR
296   Вызывает checkSlow(!ChangeSet.GetInstanceEditorDataDelta().IsDelta() || ChangeSet.GetInstanceEditorDataDelta().IsEmpty())
299 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
300 Объявляет — FInstanceSceneDataBuffers::FWriteView WriteView = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
302 Записывает в WriteView.Flags значение ChangeSet.Flags
304 Если (bBuildOptimized && ChangeSet.PostUpdateNumInstances)
306   Вызывает BuildFromOptimizedDataBuffers(ChangeSet, InstanceIdIndexMap, WriteView)
308 Иначе
310   Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap())
311   Вызывает check(ChangeSet.PostUpdateNumInstances == InstanceIdIndexMap.GetMaxInstanceIndex())
313   Объявляет — FIdentityIndexRemap IndexRemap;
314   Вызывает ApplyDataChanges(ChangeSet, IndexRemap, InstanceIdIndexMap.GetMaxInstanceIndex(), WriteView)
316 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
318 Вызывает InstanceSceneDataBuffers.ValidateData()
320 Вызывает IncStatCounters()
323 Записывает в bBuildOptimized значение false
```

<a id="sym-1329858"></a>

## FISMCInstanceDataSceneProxy::UpdateIdMapping

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 327 · function

```
void FISMCInstanceDataSceneProxy::UpdateIdMapping(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap)
```

AST · строки 327–330

```
329 Вызывает ::UpdateIdMapping(ChangeSet, IndexRemap, InstanceIdIndexMap)
```

<a id="sym-1329859"></a>

## FISMCInstanceDataSceneProxy::Update

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 332 · function

```
void FISMCInstanceDataSceneProxy::Update(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 332–386

```
334 Вызывает SCOPED_NAMED_EVENT(FISMCInstanceDataSceneProxy_Update, FColor::Emerald)
335 Вызывает check(!ChangeSet.IsFullUpdate())
337 Вызывает DecStatCounters()
339 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
340 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
343 Объявляет — int32 PostUpdateNumInstances = ChangeSet.PostUpdateNumInstances;
350 Объявляет — const auto IndexDelta = ChangeSet.GetIndexChangedDelta();
351 Цикл — for (auto It = IndexDelta.GetIterator(); It; ++It)
354   Объявляет — const int32 ToIndex = It.GetIndex();
355   Если (!ChangeSet.InstanceAttributeTracker.TestFlag<FInstanceAttributeTracker::EFlag::Added>(ToIndex))
357     Объявляет — int32 ItemIndex = It.GetItemIndex();
358     Объявляет — FPrimitiveInstanceId InstanceId = ChangeSet.bIdentityIdMap ? FPrimitiveInstanceId{ToIndex} : ChangeSet.IndexToIdMapDeltaData[ItemIndex];
359     Если (InstanceIdIndexMap.IsValidId(InstanceId))
361       Объявляет — const int32 FromIndex = InstanceIdIndexMap.IdToIndex(InstanceId);
363       Записывает в ProxyData.InstanceToPrimitiveRelative[ToIndex] значение ProxyData.InstanceToPrimitiveRelative[FromIndex]
364       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceCustomData, ProxyData.InstanceCustomData, FromIndex, ToIndex, ProxyData.NumCustomDataFloats)
365       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceRandom, ProxyData.InstanceRandomIDs, FromIndex, ToIndex)
366       Вызывает CondMove(ProxyData.Flags.bHasPerInstanceLMSMUVBias, ProxyData.InstanceLightShadowUVBias, FromIndex, ToIndex)
367       Ветка препроцессора — #if WITH_EDITOR
368         Вызывает CondMove(ProxyData.Flags.bHasPerInstanceEditorData, ProxyData.InstanceEditorData, FromIndex, ToIndex)
373 Записывает в ProxyData.Flags значение ChangeSet.Flags
375 Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap())
376 Вызывает check(ChangeSet.PostUpdateNumInstances == InstanceIdIndexMap.GetMaxInstanceIndex())
378 Объявляет — FIdentityIndexRemap IndexRemap;
379 Вызывает ApplyDataChanges(ChangeSet, IndexRemap, PostUpdateNumInstances, ProxyData)
381 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
383 Вызывает InstanceSceneDataBuffers.ValidateData()
385 Вызывает IncStatCounters()
```

<a id="sym-1329860"></a>

## FISMCInstanceDataSceneProxy::DebugDrawInstanceChanges

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 388 · function

```
void FISMCInstanceDataSceneProxy::DebugDrawInstanceChanges(FPrimitiveDrawInterface * DebugPDI,ESceneDepthPriorityGroup SceneDepthPriorityGroup)
```

AST · строки 388–406

```
390 Вызывает InstanceDataUpdateTaskInfo.WaitForUpdateCompletion()
391 Ветка препроцессора — #if 0
393   Цикл — for (int Index = 0; Index < InstanceSceneDataBuffers.GetNumInstances(); ++Index)
395     Объявляет — FPrimitiveInstanceId InstanceId = InstanceIdIndexMap.IndexToId(Index);
397     Объявляет — FMatrix InstanceToWorld = InstanceSceneDataBuffers.GetInstanceToWorld(Index);
398     Вызывает DrawWireStar(DebugPDI, InstanceToWorld.GetOrigin(), 40.0f, ChangeMask.TransformChangedInstances.WasChanged(InstanceId) ? FColor::Red : FColor::Green, SceneDepthPriorityGroup)
400     Если (ChangeMask.CustomDataChangedInstances.WasChanged(InstanceId))
402       Вызывает DrawCircle(DebugPDI, InstanceToWorld.GetOrigin(), FVector(1, 0, 0), FVector(0, 1, 0), FColor::Orange, 40.0f, 32, SceneDepthPriorityGroup)
```

<a id="sym-1329861"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::FISMCInstanceDataSceneProxyLegacyReordered

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 408 · function

```
FISMCInstanceDataSceneProxyLegacyReordered::FISMCInstanceDataSceneProxyLegacyReordered(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,bool bInLegacyReordered)
```

AST · строки 408–412

```
409 Инициализирует — : FISMCInstanceDataSceneProxy(InShaderPlatform, InFeatureLevel) , bLegacyReordered(bInLegacyReordered)
411 Пустое тело функции.
```

<a id="sym-1329862"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::Update

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 414 · function

```
void FISMCInstanceDataSceneProxyLegacyReordered::Update(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 414–456

```
416 Вызывает check(!ChangeSet.IsFullUpdate())
417 Вызывает check(bLegacyReordered || ChangeSet.LegacyInstanceReorderTable.IsEmpty())
418 Вызывает DecStatCounters()
420 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
421 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
423 Записывает в ProxyData.Flags значение ChangeSet.Flags
424 Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap())
426 Записывает в LegacyInstanceReorderTable значение MoveTemp(ChangeSet.LegacyInstanceReorderTable)
427 Объявляет — FReorderTableIndexRemap IndexRemap(LegacyInstanceReorderTable, ChangeSet.PostUpdateNumInstances);
430 Вызывает ApplyDataChanges(ChangeSet, IndexRemap, ChangeSet.PostUpdateNumInstances, ProxyData)
432 Если (bLegacyReordered && !LegacyInstanceReorderTable.IsEmpty())
435   Вызывает ProxyData.VisibleInstances.Init(false, ChangeSet.PostUpdateNumInstances)
436   Перебор — for (int32 InstanceIndex : LegacyInstanceReorderTable)
438     Если (ProxyData.VisibleInstances.IsValidIndex(InstanceIndex))
440       Записывает в ProxyData.VisibleInstances[InstanceIndex] значение true
443   Записывает в ProxyData.Flags.bHasPerInstanceVisible значение true
445 Иначе
448   Вызывает ProxyData.VisibleInstances.Reset()
449   Записывает в ProxyData.Flags.bHasPerInstanceVisible значение false
452 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
454 Вызывает InstanceSceneDataBuffers.ValidateData()
455 Вызывает IncStatCounters()
```

<a id="sym-1329863"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::Build

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 459 · function

```
void FISMCInstanceDataSceneProxyLegacyReordered::Build(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 459–505

```
461 Вызывает DecStatCounters()
462 Вызывает check(ChangeSet.IsFullUpdate())
463 Вызывает checkSlow(!ChangeSet.GetTransformDelta().IsDelta())
464 Вызывает checkSlow(!ChangeSet.GetCustomDataDelta().IsDelta() || (!ChangeSet.Flags.bHasPerInstanceCustomData && ChangeSet.GetCustomDataDelta().IsEmpty()))
465 Вызывает checkSlow(!ChangeSet.GetInstanceLightShadowUVBiasDelta().IsDelta() || ChangeSet.GetInstanceLightShadowUVBiasDelta().IsEmpty())
466 Вызывает check(bLegacyReordered || ChangeSet.LegacyInstanceReorderTable.IsEmpty())
467 Ветка препроцессора — #if WITH_EDITOR
468   Вызывает checkSlow(!ChangeSet.GetInstanceEditorDataDelta().IsDelta() || ChangeSet.GetInstanceEditorDataDelta().IsEmpty())
471 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
472 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
474 Записывает в LegacyInstanceReorderTable значение MoveTemp(ChangeSet.LegacyInstanceReorderTable)
475 Записывает в ProxyData.Flags значение ChangeSet.Flags
477 Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap())
479 Объявляет — FReorderTableIndexRemap IndexRemap(LegacyInstanceReorderTable, ChangeSet.PostUpdateNumInstances);
480 Вызывает ApplyDataChanges(ChangeSet, IndexRemap, ChangeSet.PostUpdateNumInstances, ProxyData)
483 Если (bLegacyReordered && ChangeSet.PostUpdateNumInstances != LegacyInstanceReorderTable.Num())
485   Вызывает ProxyData.VisibleInstances.Init(false, ChangeSet.PostUpdateNumInstances)
486   Перебор — for (int32 InstanceIndex : LegacyInstanceReorderTable)
488     Если (IndexRemap.RemapDestIndex(InstanceIndex))
490       Записывает в ProxyData.VisibleInstances[InstanceIndex] значение true
493   Записывает в ProxyData.Flags.bHasPerInstanceVisible значение true
495 Иначе
498   Вызывает ProxyData.VisibleInstances.Reset()
499   Записывает в ProxyData.Flags.bHasPerInstanceVisible значение false
501 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
503 Вызывает InstanceSceneDataBuffers.ValidateData()
504 Вызывает IncStatCounters()
```

<a id="sym-1329864"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::BuildFromLegacyData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 508 · function

```
void FISMCInstanceDataSceneProxyLegacyReordered::BuildFromLegacyData(TUniquePtr<FStaticMeshInstanceData> && InExternalLegacyData,const FRenderBounds & InstanceLocalBounds,TArray<int32> && InLegacyInstanceReorderTable)
```

AST · строки 508–585

```
510 Вызывает DecStatCounters()
512 Записывает в ExternalLegacyData значение MoveTemp(InExternalLegacyData)
513 Вызывает check(bLegacyReordered || InLegacyInstanceReorderTable.IsEmpty())
514 Записывает в LegacyInstanceReorderTable значение MoveTemp(InLegacyInstanceReorderTable)
516 Вызывает check(!bUseLegacyRenderingPath)
517 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
518 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
521 Записывает в ProxyData.Flags.bHasPerInstanceDynamicData значение false
522 Вызывает ProxyData.PrevInstanceToPrimitiveRelative.Empty()
523 Вызывает check(!ProxyData.Flags.bHasPerInstancePayloadExtension)
525 Объявляет — int32 NumInstances = ExternalLegacyData->GetNumInstances();
526 Вызывает ProxyData.VisibleInstances.Reset()
527 Вызывает ProxyData.VisibleInstances.SetNum(NumInstances, true)
529 Вызывает ProxyData.InstanceToPrimitiveRelative.Reset(NumInstances)
531 Вызывает ProxyData.InstanceLightShadowUVBias.SetNumZeroed(ProxyData.Flags.bHasPerInstanceLMSMUVBias ? NumInstances : 0)
532 Записывает в ProxyData.InstanceLocalBounds значение MakeArrayView(&InstanceLocalBounds, 1)
533 Записывает в ProxyData.NumCustomDataFloats значение ExternalLegacyData->GetNumCustomDataFloats()
534 Вызывает ProxyData.InstanceCustomData.SetNumZeroed(ProxyData.Flags.bHasPerInstanceCustomData ? NumInstances * ProxyData.NumCustomDataFloats : 0)
536 Вызывает ProxyData.InstanceRandomIDs.SetNumZeroed(ProxyData.Flags.bHasPerInstanceRandom ? NumInstances : 0)
538 Ветка препроцессора — #if WITH_EDITOR
539   Вызывает ProxyData.InstanceEditorData.SetNumZeroed(ProxyData.Flags.bHasPerInstanceEditorData ? NumInstances : 0)
541 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
543   Объявляет — FRenderTransform InstanceToPrimitive;
544   Вызывает ExternalLegacyData->GetInstanceTransform(InstanceIndex, InstanceToPrimitive)
545   Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = InstanceToPrimitive * ProxyData.PrimitiveToRelativeWorld;
547   Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
548   Вызывает ProxyData.InstanceToPrimitiveRelative.Add(LocalToPrimitiveRelativeWorld)
550   Если (ProxyData.Flags.bHasPerInstanceDynamicData)
555   Если (ProxyData.Flags.bHasPerInstanceCustomData)
557     Вызывает ExternalLegacyData->GetInstanceCustomDataValues(InstanceIndex, MakeArrayView(ProxyData.InstanceCustomData.GetData() + InstanceIndex * ProxyData.NumCustomDataFloats, ProxyData.NumCustomDataFloats))
560   Если (ProxyData.Flags.bHasPerInstanceRandom)
562     Вызывает ExternalLegacyData->GetInstanceRandomID(InstanceIndex, ProxyData.InstanceRandomIDs[InstanceIndex])
565   Если (ProxyData.Flags.bHasPerInstanceLMSMUVBias)
567     Вызывает ExternalLegacyData->GetInstanceLightMapData(InstanceIndex, ProxyData.InstanceLightShadowUVBias[InstanceIndex])
570   Ветка препроцессора — #if WITH_EDITOR
572     Если (ProxyData.Flags.bHasPerInstanceEditorData)
574       Объявляет — FColor HitProxyColor;
575       Объявляет — bool bSelected;
576       Вызывает ExternalLegacyData->GetInstanceEditorData(InstanceIndex, HitProxyColor, bSelected)
577       Записывает в ProxyData.InstanceEditorData[InstanceIndex] значение FInstanceEditorData::Pack(HitProxyColor, bSelected)
581 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
583 Вызывает InstanceSceneDataBuffers.ValidateData()
584 Вызывает IncStatCounters()
```

<a id="sym-1329865"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::UpdateInstancesTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 587 · function

```
void FISMCInstanceDataSceneProxyLegacyReordered::UpdateInstancesTransforms(FInstanceSceneDataBuffers::FWriteView & ProxyData,const FStaticMeshInstanceData & LegacyInstanceData)
```

AST · строки 587–602

```
589 Вызывает ProxyData.PrevInstanceToPrimitiveRelative.Empty()
590 Вызывает check(!ProxyData.Flags.bHasPerInstancePayloadExtension)
591 Объявляет — int32 NumInstances = LegacyInstanceData.GetNumInstances();
592 Вызывает ProxyData.InstanceToPrimitiveRelative.Reset(NumInstances)
593 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
595   Объявляет — FRenderTransform InstanceToPrimitive;
596   Вызывает LegacyInstanceData.GetInstanceTransform(InstanceIndex, InstanceToPrimitive)
597   Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = InstanceToPrimitive * ProxyData.PrimitiveToRelativeWorld;
599   Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
600   Вызывает ProxyData.InstanceToPrimitiveRelative.Add(LocalToPrimitiveRelativeWorld)
```

<a id="sym-1329866"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::UpdatePrimitiveTransform

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 604 · function

```
void FISMCInstanceDataSceneProxyLegacyReordered::UpdatePrimitiveTransform(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 604–621

```
606 Вызывает check(ExternalLegacyData && InstanceSceneDataBuffers.GetNumInstances() == ExternalLegacyData->GetNumInstances() || InstanceSceneDataBuffers.GetNumInstances() == 0)
608 Если (ExternalLegacyData)
610   Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
611   Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
612   Записывает в ProxyData.PrimitiveToRelativeWorld значение ChangeSet.PrimitiveToRelativeWorld
613   Записывает в ProxyData.PrimitiveWorldSpaceOffset значение ChangeSet.PrimitiveWorldSpaceOffset
614   Вызывает UpdateInstancesTransforms(ProxyData, *ExternalLegacyData)
615   Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
617   Вызывает InstanceSceneDataBuffers.ValidateData()
620 Вызывает TestAndApplyInstanceBufferSizeFixup(ChangeSet.PostUpdateNumInstances)
```

<a id="sym-1329867"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::FISMCInstanceDataSceneProxyNoGPUScene

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 623 · function

```
FISMCInstanceDataSceneProxyNoGPUScene::FISMCInstanceDataSceneProxyNoGPUScene(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,bool bInLegacyReordered)
```

AST · строки 623–626

```
624 Инициализирует — : FISMCInstanceDataSceneProxyLegacyReordered(InShaderPlatform, InFeatureLevel, bInLegacyReordered)
625 Пустое тело функции.
```

<a id="sym-1329868"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::~FISMCInstanceDataSceneProxyNoGPUScene

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 628 · function

```
FISMCInstanceDataSceneProxyNoGPUScene::~FISMCInstanceDataSceneProxyNoGPUScene()
```

Передаёт управление ReleaseStaticMeshInstanceBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает ReleaseStaticMeshInstanceBuffer()
```

<a id="sym-1329869"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::ApplyDataChanges

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 634 · function

```
void FISMCInstanceDataSceneProxyNoGPUScene::ApplyDataChanges(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,int32 PostUpdateNumInstances,FInstanceSceneDataBuffers::FWriteView & ProxyData,FStaticMeshInstanceData & LegacyInstanceData)
```

AST · строки 634–748

```
636 Записывает в ProxyData.NumCustomDataFloats значение ChangeSet.Flags.bHasPerInstanceCustomData ? ChangeSet.NumCustomDataFloats : 0
637 Вызывает LegacyInstanceData.AllocateInstances(PostUpdateNumInstances, ProxyData.NumCustomDataFloats, GIsEditor ? EResizeBufferFlags::AllowSlackOnGrow|EResizeBufferFlags::AllowSlackOnReduce : EResizeBufferFlags::None, false)
639 Записывает в ProxyData.PrimitiveToRelativeWorld значение ChangeSet.PrimitiveToRelativeWorld
640 Записывает в ProxyData.PrimitiveWorldSpaceOffset значение ChangeSet.PrimitiveWorldSpaceOffset
642 Вызывает check(!ChangeSet.Flags.bHasPerInstanceLocalBounds)
644 Записывает в ProxyData.InstanceLocalBounds значение MoveTemp(ChangeSet.InstanceLocalBounds)
647 Объявляет — const FVector3f PadExtent = GetLocalBoundsPadExtent(ProxyData.PrimitiveToRelativeWorld, ChangeSet.AbsMaxDisplacement);
648 Перебор — for (FRenderBounds& Bounds : ProxyData.InstanceLocalBounds)
650   Обновляет Bounds.Min операцией -= с PadExtent
651   Обновляет Bounds.Max операцией += с PadExtent
655 Объявляет — TArray<float> InstanceRandomIDs;
657 Если (ChangeSet.Flags.bHasPerInstanceRandom)
661   Вызывает InstanceRandomIDs.SetNumZeroed(PostUpdateNumInstances)
662   Если (ChangeSet.GeneratePerInstanceRandomIds)
664     Вызывает ChangeSet.GeneratePerInstanceRandomIds(InstanceRandomIDs)
670 Вызывает ProxyData.InstanceToPrimitiveRelative.SetNumUninitialized(PostUpdateNumInstances)
671 Объявляет — auto TransformDelta = ChangeSet.GetTransformDelta();
672 Цикл — for (auto It = TransformDelta.GetIterator(); It; ++It)
674   Объявляет — int32 PackedIndex = It.GetItemIndex();
675   Объявляет — int32 InstanceIndex = It.GetIndex();
677   Если (IndexRemap.RemapDestIndex(InstanceIndex))
679     Вызывает LegacyInstanceData.SetInstance(InstanceIndex, ChangeSet.Transforms[PackedIndex].ToMatrix44f(), ChangeSet.Flags.bHasPerInstanceRandom ? InstanceRandomIDs[InstanceIndex] : 0.0f)
682     Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = ChangeSet.Transforms[PackedIndex] * ChangeSet.PrimitiveToRelativeWorld;
684     Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
685     Записывает в ProxyData.InstanceToPrimitiveRelative[InstanceIndex] значение LocalToPrimitiveRelativeWorld
689 Если (ChangeSet.Flags.bHasPerInstanceCustomData)
691   Объявляет — auto CustomDataDelta = ChangeSet.GetCustomDataDelta();
692   Цикл — for (auto It = CustomDataDelta.GetIterator(); It; ++It)
694     Объявляет — int32 PackedIndex = It.GetItemIndex();
695     Объявляет — int32 InstanceIndex = It.GetIndex();
696     Если (IndexRemap.RemapDestIndex(InstanceIndex))
698       Цикл — for (int32 j = 0; j < ProxyData.NumCustomDataFloats; ++j)
700         Вызывает LegacyInstanceData.SetInstanceCustomData(InstanceIndex, j, ChangeSet.PerInstanceCustomData[PackedIndex * ProxyData.NumCustomDataFloats + j])
705 Если (ChangeSet.Flags.bHasPerInstanceLMSMUVBias)
707   Объявляет — auto InstanceLightShadowUVBiasDelta = ChangeSet.GetInstanceLightShadowUVBiasDelta();
708   Цикл — for (auto It = InstanceLightShadowUVBiasDelta.GetIterator(); It; ++It)
710     Объявляет — int32 PackedIndex = It.GetItemIndex();
711     Объявляет — int32 InstanceIndex = It.GetIndex();
712     Если (IndexRemap.RemapDestIndex(InstanceIndex))
714       Объявляет — FVector4f Packed = ChangeSet.InstanceLightShadowUVBias[PackedIndex];
715       Объявляет — FVector2D LightmapUVBias = FVector2D(Packed.X, Packed.Y);
716       Объявляет — FVector2D ShadowmapUVBias = FVector2D(Packed.Z, Packed.W);
718       Вызывает LegacyInstanceData.SetInstanceLightMapData(InstanceIndex, LightmapUVBias, ShadowmapUVBias)
723 Ветка препроцессора — #if WITH_EDITOR
724   Если (ChangeSet.Flags.bHasPerInstanceEditorData)
726     Объявляет — auto InstanceEditorDataDelta = ChangeSet.GetInstanceEditorDataDelta();
727     Цикл — for (auto It = InstanceEditorDataDelta.GetIterator(); It; ++It)
729       Объявляет — int32 PackedIndex = It.GetItemIndex();
730       Объявляет — int32 InstanceIndex = It.GetIndex();
731       Если (IndexRemap.RemapDestIndex(InstanceIndex))
733         Объявляет — FColor HitProxyColor;
734         Объявляет — bool bSelected;
735         Вызывает FInstanceEditorData::Unpack(ChangeSet.InstanceEditorData[PackedIndex], HitProxyColor, bSelected)
737         Вызывает LegacyInstanceData.SetInstanceEditorData(InstanceIndex, HitProxyColor, bSelected)
743   Если (ChangeSet.HitProxyContainer)
745     Записывает в HitProxyContainer значение MoveTemp(ChangeSet.HitProxyContainer)
```

<a id="sym-1329870"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::GetLegacyInstanceBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 750 · function

```
FStaticMeshInstanceBuffer * FISMCInstanceDataSceneProxyNoGPUScene::GetLegacyInstanceBuffer()
```

AST · строки 750–759

```
752 Если (bUseLegacyRenderingPath)
755   Вызывает InstanceDataUpdateTaskInfo.WaitForUpdateCompletion()
756   Возвращает LegacyInstanceBuffer.Get()
758 Возвращает nullptr
```

<a id="sym-1329871"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::Update

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 761 · function

```
void FISMCInstanceDataSceneProxyNoGPUScene::Update(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 761–805

```
763 Вызывает check(!ChangeSet.IsFullUpdate())
765 Вызывает check(bLegacyReordered || ChangeSet.LegacyInstanceReorderTable.IsEmpty())
767 Вызывает DecStatCounters()
769 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
770 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
772 Записывает в ProxyData.Flags значение ChangeSet.Flags
775 Объявляет — FReorderTableIndexRemap IndexRemapOld(LegacyInstanceReorderTable, LegacyInstanceBuffer->GetNumInstances());
778 Вызывает ProxyData.VisibleInstances.SetNum(ChangeSet.PostUpdateNumInstances, true)
779 Записывает в ProxyData.Flags.bHasPerInstanceVisible значение true
780 Цикл — for (auto It = ChangeSet.InstanceAttributeTracker.GetRemovedIterator(); It; ++It)
783   Объявляет — int32 InstanceIndex = InstanceIdIndexMap.IdToIndex(FPrimitiveInstanceId{It.GetIndex()});
784   Если (IndexRemapOld.RemapDestIndex(InstanceIndex))
786     Вызывает LOG_INST_DATA(TEXT("Update/HideInstance, ID: %d, IDX: %d"), It.GetIndex(), InstanceIndex)
787     Вызывает LegacyInstanceBuffer->InstanceData->NullifyInstance(InstanceIndex)
792 Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap())
793 Вызывает check(bLegacyReordered || ChangeSet.PostUpdateNumInstances == InstanceIdIndexMap.GetMaxInstanceIndex())
795 Записывает в LegacyInstanceReorderTable значение MoveTemp(ChangeSet.LegacyInstanceReorderTable)
796 Объявляет — FReorderTableIndexRemap IndexRemap(LegacyInstanceReorderTable, ChangeSet.PostUpdateNumInstances);
798 Вызывает ApplyDataChanges(ChangeSet, IndexRemap, ChangeSet.PostUpdateNumInstances, ProxyData, *LegacyInstanceBuffer->InstanceData.Get())
800 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
802 Вызывает LegacyInstanceBuffer->SetFlushToGPUPending()
804 Вызывает IncStatCounters()
```

<a id="sym-1329872"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::Build

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 807 · function

```
void FISMCInstanceDataSceneProxyNoGPUScene::Build(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 807–862

```
809 Вызывает DecStatCounters()
810 Вызывает check(ChangeSet.IsFullUpdate())
811 Вызывает checkSlow(!ChangeSet.GetTransformDelta().IsDelta())
812 Вызывает checkSlow(!ChangeSet.GetCustomDataDelta().IsDelta() || (!ChangeSet.Flags.bHasPerInstanceCustomData && ChangeSet.GetCustomDataDelta().IsEmpty()))
813 Вызывает checkSlow(!ChangeSet.GetInstanceLightShadowUVBiasDelta().IsDelta() || ChangeSet.GetInstanceLightShadowUVBiasDelta().IsEmpty())
814 Ветка препроцессора — #if WITH_EDITOR
815   Вызывает checkSlow(!ChangeSet.GetInstanceEditorDataDelta().IsDelta() || ChangeSet.GetInstanceEditorDataDelta().IsEmpty())
818 Вызывает check(bLegacyReordered || ChangeSet.LegacyInstanceReorderTable.IsEmpty())
820 Вызывает UpdateIdMapping(ChangeSet, FIdentityIndexRemap())
821 Вызывает check(bLegacyReordered || ChangeSet.PostUpdateNumInstances == InstanceIdIndexMap.GetMaxInstanceIndex())
823 Записывает в LegacyInstanceReorderTable значение MoveTemp(ChangeSet.LegacyInstanceReorderTable)
825 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
826 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
827 Записывает в ProxyData.Flags значение ChangeSet.Flags
829 Объявляет — FStaticMeshInstanceData LegacyInstanceData(/*bInUseHalfFloat = */true);
830 Объявляет — FReorderTableIndexRemap IndexRemap(LegacyInstanceReorderTable, ChangeSet.PostUpdateNumInstances);
831 Вызывает ApplyDataChanges(ChangeSet, IndexRemap, ChangeSet.PostUpdateNumInstances, ProxyData, LegacyInstanceData)
832 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
835 Если (bLegacyReordered && !LegacyInstanceReorderTable.IsEmpty())
837   Объявляет — TBitArray<> HiddenInstances;
838   Вызывает HiddenInstances.SetNum(ChangeSet.PostUpdateNumInstances, true)
839   Перебор — for (int32 InstanceIndex : LegacyInstanceReorderTable)
841     Если (InstanceIndex != INDEX_NONE)
843       Записывает в HiddenInstances[InstanceIndex] значение false
846   Цикл — for (TConstSetBitIterator<> BitIt(HiddenInstances); BitIt; ++BitIt)
848     Вызывает LegacyInstanceData.NullifyInstance(BitIt.GetIndex())
854 Если (!LegacyInstanceBuffer)
856   Записывает в LegacyInstanceBuffer значение MakeUnique<FStaticMeshInstanceBuffer>(FeatureLevel, false)
858 Вызывает LegacyInstanceBuffer->InitFromPreallocatedData(LegacyInstanceData)
859 Вызывает LegacyInstanceBuffer->SetFlushToGPUPending()
861 Вызывает IncStatCounters()
```

<a id="sym-1329873"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::BuildFromLegacyData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 864 · function

```
void FISMCInstanceDataSceneProxyNoGPUScene::BuildFromLegacyData(TUniquePtr<FStaticMeshInstanceData> && InExternalLegacyData,const FRenderBounds & InstanceLocalBounds,TArray<int32> && InLegacyInstanceReorderTable)
```

AST · строки 864–885

```
866 Записывает в ExternalLegacyData значение MoveTemp(InExternalLegacyData)
867 Записывает в LegacyInstanceReorderTable значение MoveTemp(InLegacyInstanceReorderTable)
871 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
872 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
873 Записывает в ProxyData.InstanceLocalBounds значение MakeArrayView(&InstanceLocalBounds, 1)
874 Вызывает UpdateInstancesTransforms(ProxyData, *ExternalLegacyData)
875 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
878 Если (!LegacyInstanceBuffer)
880   Записывает в LegacyInstanceBuffer значение MakeUnique<FStaticMeshInstanceBuffer>(FeatureLevel, false)
883 Вызывает LegacyInstanceBuffer->InitFromPreallocatedData(*ExternalLegacyData)
884 Вызывает LegacyInstanceBuffer->SetFlushToGPUPending()
```

<a id="sym-1329874"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::UpdatePrimitiveTransform

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 887 · function

```
void FISMCInstanceDataSceneProxyNoGPUScene::UpdatePrimitiveTransform(FISMInstanceUpdateChangeSet && ChangeSet)
```

AST · строки 887–900

```
889 Вызывает check(LegacyInstanceBuffer && LegacyInstanceBuffer->GetNumInstances() == LegacyInstanceBuffer->GetNumInstances() || InstanceSceneDataBuffers.GetNumInstances() == 0)
891 Если (LegacyInstanceBuffer)
893   Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
894   Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
895   Записывает в ProxyData.PrimitiveToRelativeWorld значение ChangeSet.PrimitiveToRelativeWorld
896   Записывает в ProxyData.PrimitiveWorldSpaceOffset значение ChangeSet.PrimitiveWorldSpaceOffset
897   Вызывает UpdateInstancesTransforms(ProxyData, *LegacyInstanceBuffer->InstanceData.Get())
898   Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
```

<a id="sym-1329875"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::ReleaseStaticMeshInstanceBuffer

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 902 · function

```
void FISMCInstanceDataSceneProxyNoGPUScene::ReleaseStaticMeshInstanceBuffer()
```

AST · строки 902–913

```
904 Если (LegacyInstanceBuffer)
906   Вызывает ENQUEUE_RENDER_COMMAND(FReleasePerInstanceRenderData)( [LegacyInstanceBufferRt = MoveTemp(LegacyInstanceBuffer)](FRHICommandList& RHICmdList) mutable { LegacyInstanceBufferRt->ReleaseResource(); LegacyInstanceBufferRt.Reset(); })
```

<a id="sym-1329876"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::ReleaseStaticMeshInstanceBuffer::__anonaeff901d0102

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceDataSceneProxy.cpp, строка 908 · function

```
FISMCInstanceDataSceneProxyNoGPUScene::ReleaseStaticMeshInstanceBuffer::__anonaeff901d0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 908–911

```
907 Захват лямбды — [LegacyInstanceBufferRt = MoveTemp(LegacyInstanceBuffer)]
909 Вызывает LegacyInstanceBufferRt->ReleaseResource()
910 Вызывает LegacyInstanceBufferRt.Reset()
```

<a id="sym-1329877"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 11 · function

```
void FISMInstanceUpdateChangeSet::SetInstanceTransforms(TStridedView<FMatrix> InInstanceTransforms,const FVector Offset)
```

AST · строки 11–18

```
13 Вызывает GetTransformWriter().Gather( [&, Offset](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InInstanceTransforms[InstanceIndex].ConcatTranslation(Offset)); })
```

<a id="sym-1329878"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms::__anonc364dc880102

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 15 · function

```
FRenderTransform FISMInstanceUpdateChangeSet::SetInstanceTransforms::__anonc364dc880102(int32 InstanceIndex)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [&, Offset]
16 Возвращает FRenderTransform(InInstanceTransforms[InstanceIndex].ConcatTranslation(Offset))
```

<a id="sym-1329879"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 20 · function

```
void FISMInstanceUpdateChangeSet::SetInstanceTransforms(TStridedView<FMatrix> InInstanceTransforms)
```

AST · строки 20–27

```
22 Вызывает GetTransformWriter().Gather( [&](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InInstanceTransforms[InstanceIndex]); })
```

<a id="sym-1329880"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms::__anonc364dc880202

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 24 · function

```
FRenderTransform FISMInstanceUpdateChangeSet::SetInstanceTransforms::__anonc364dc880202(int32 InstanceIndex)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [&]
25 Возвращает FRenderTransform(InInstanceTransforms[InstanceIndex])
```

<a id="sym-1329881"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 29 · function

```
void FISMInstanceUpdateChangeSet::SetInstanceTransforms(TStridedView<FMatrix> InInstanceTransforms,FBox const & InInstanceBounds,FBox & OutGatheredBounds)
```

AST · строки 29–39

```
31 Вызывает GetTransformWriter().Gather( [&](int32 InstanceIndex) -> FRenderTransform { const FMatrix& M = InInstanceTransforms[InstanceIndex]; FRenderTransform Transform(M); OutGatheredBounds += InInstanceBounds.TransformBy(Transform.ToMatrix()); return Transform; })
```

<a id="sym-1329882"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms::__anonc364dc880302

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 33 · function

```
FRenderTransform FISMInstanceUpdateChangeSet::SetInstanceTransforms::__anonc364dc880302(int32 InstanceIndex)
```

Лямбда AST · строки 33–38

```
32 Захват лямбды — [&]
34 Объявляет — const FMatrix& M = InInstanceTransforms[InstanceIndex];
35 Объявляет — FRenderTransform Transform(M);
36 Обновляет OutGatheredBounds операцией += с InInstanceBounds.TransformBy(Transform.ToMatrix())
37 Возвращает Transform
```

<a id="sym-1329883"></a>

## FISMInstanceUpdateChangeSet::SetInstancePrevTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 41 · function

```
void FISMInstanceUpdateChangeSet::SetInstancePrevTransforms(TArrayView<FMatrix> InPrevInstanceTransforms,const FVector & Offset)
```

AST · строки 41–48

```
43 Вызывает GetPrevTransformWriter().Gather( [&, Offset](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InPrevInstanceTransforms[InstanceIndex].ConcatTranslation(Offset)); })
```

<a id="sym-1329884"></a>

## FISMInstanceUpdateChangeSet::SetInstancePrevTransforms::__anonc364dc880402

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 45 · function

```
FRenderTransform FISMInstanceUpdateChangeSet::SetInstancePrevTransforms::__anonc364dc880402(int32 InstanceIndex)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&, Offset]
46 Возвращает FRenderTransform(InPrevInstanceTransforms[InstanceIndex].ConcatTranslation(Offset))
```

<a id="sym-1329885"></a>

## FISMInstanceUpdateChangeSet::SetInstancePrevTransforms

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 50 · function

```
void FISMInstanceUpdateChangeSet::SetInstancePrevTransforms(TArrayView<FMatrix> InPrevInstanceTransforms)
```

AST · строки 50–57

```
52 Вызывает GetPrevTransformWriter().Gather( [&](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InPrevInstanceTransforms[InstanceIndex]); })
```

<a id="sym-1329886"></a>

## FISMInstanceUpdateChangeSet::SetInstancePrevTransforms::__anonc364dc880502

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 54 · function

```
FRenderTransform FISMInstanceUpdateChangeSet::SetInstancePrevTransforms::__anonc364dc880502(int32 InstanceIndex)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [&]
55 Возвращает FRenderTransform(InPrevInstanceTransforms[InstanceIndex])
```

<a id="sym-1329887"></a>

## FISMInstanceUpdateChangeSet::SetCustomData

Source/Runtime/Engine/Private/InstancedStaticMesh/ISMInstanceUpdateChangeSet.cpp, строка 59 · function

```
void FISMInstanceUpdateChangeSet::SetCustomData(const TArrayView<const float> & InPerInstanceCustomData,int32 InNumCustomDataFloats)
```

AST · строки 59–62

```
61 Вызывает GetCustomDataWriter().Gather(InPerInstanceCustomData, InNumCustomDataFloats)
```

<a id="sym-1329888"></a>

## FInstanceAttributeTracker::FInstanceAttributeTracker

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 5 · function

```
FInstanceAttributeTracker::FInstanceAttributeTracker()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает Reset()
```

<a id="sym-1329889"></a>

## FInstanceAttributeTracker::FInstanceAttributeTracker

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 10 · function

```
FInstanceAttributeTracker::FInstanceAttributeTracker(FInstanceAttributeTracker && Other)
```

Передаёт управление Move с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Move(*this, Other)
```

<a id="sym-1329890"></a>

## FInstanceAttributeTracker::operator =

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 15 · function

```
void FInstanceAttributeTracker::operator =(FInstanceAttributeTracker && Other)
```

Передаёт управление Move с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Move(*this, Other)
```

<a id="sym-1329891"></a>

## FInstanceAttributeTracker::Reset

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 20 · function

```
void FInstanceAttributeTracker::Reset()
```

AST · строки 20–29

```
22 Вызывает Removed.Reset()
23 Вызывает Data.Reset()
24 Записывает в MaxIndex значение 0
25 Записывает в FirstChangedIndex значение MAX_int32
26 Записывает в LastChangedIndex значение 0
27 Записывает в FirstRemovedIdIndex значение INT32_MAX
28 Вызывает FMemory::Memset(NumChanged, 0, sizeof(NumChanged))
```

<a id="sym-1329892"></a>

## FInstanceAttributeTracker::Move

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 31 · function

```
void FInstanceAttributeTracker::Move(FInstanceAttributeTracker & Dest,FInstanceAttributeTracker & Source)
```

AST · строки 31–42

```
33 Записывает в Dest.Removed значение MoveTemp(Source.Removed)
34 Записывает в Dest.Data значение MoveTemp(Source.Data)
35 Записывает в Dest.FirstRemovedIdIndex значение Source.FirstRemovedIdIndex
36 Записывает в Dest.MaxIndex значение Source.MaxIndex
37 Записывает в Dest.FirstChangedIndex значение Source.FirstChangedIndex
38 Записывает в Dest.LastChangedIndex значение Source.LastChangedIndex
39 Вызывает FMemory::Memcpy(Dest.NumChanged, Source.NumChanged, sizeof(Dest.NumChanged))
41 Вызывает Source.Reset()
```

<a id="sym-1329893"></a>

## FInstanceAttributeTracker::GetRemovedIterator

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 44 · function

```
TConstSetBitIterator<> FInstanceAttributeTracker::GetRemovedIterator() const
```

AST · строки 44–47

```
46 Возвращает TConstSetBitIterator<>(Removed, FMath::Min(Removed.Num(), FirstRemovedIdIndex))
```

<a id="sym-1329894"></a>

## FInstanceAttributeTracker::Validate

Source/Runtime/Engine/Private/InstancedStaticMesh/InstanceAttributeTracker.cpp, строка 51 · function

```
void FInstanceAttributeTracker::Validate() const
```

AST · строки 51–93

```
53 Объявляет — int32 NumChangedCounts[uint32(EFlag::Num)];
54 Вызывает FMemory::Memset(NumChangedCounts, 0, sizeof(NumChangedCounts))
56 Цикл — for (int32 Index = 0; Index < MaxIndex; ++Index)
58   Объявляет — uint32 Flags = GetFlags(Index);
59   Если (Flags & FToBit<EFlag::Added>::Bit)
61     Обновляет NumChangedCounts[uint32(EFlag::Added)] операцией += с 1
63   Иначе
65     Цикл — for (uint32 Flag = uint32(EFlag::TransformChanged); Flag < uint32(EFlag::Num); ++Flag)
68       Если (Flags & (1u << Flag))
70         Обновляет NumChangedCounts[Flag] операцией += с 1
75 Цикл — for (uint32 Flag = 0u; Flag < uint32(EFlag::Num); ++Flag)
77   Вызывает check(NumChangedCounts[Flag] == NumChanged[Flag])
80 Если (MaxIndex > 0)
82   Объявляет — int32 LastIndex = MaxIndex - 1;
83   Объявляет — const int32 ElementIndex = LastIndex / MasksPerElement;
84   Объявляет — const uint32 SubIndex = (LastIndex % MasksPerElement) + 1u;
85   Если (SubIndex < MasksPerElement)
87     Объявляет — const uint32 ElementSubShift = SubIndex * uint32(EFlag::Num);
89     Объявляет — ElementType LastElement = Data[ElementIndex];
90     Вызывает check((LastElement >> ElementSubShift) == 0u)
```

<a id="sym-1329895"></a>

## operator <<

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 14 · function

```
FArchive & operator <<(FArchive & Ar,FPlacementInstance & Instance)
```

Границы Ctags · строки 14–22

```
16 Операция — Ar << Instance.ZOffset
17 Операция — Ar << Instance.Flags
18 Операция — Ar << Instance.WorldTransform
19 Операция — Ar << Instance.PreAlignRotation
21 Возвращает Ar
```

<a id="sym-1329896"></a>

## FPlacementInstance::GetInstanceWorldTransform

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 24 · function

```
FTransform FPlacementInstance::GetInstanceWorldTransform() const
```

AST · строки 24–27

```
26 Возвращает WorldTransform
```

<a id="sym-1329897"></a>

## FPlacementInstance::SetInstanceWorldTransform

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 29 · function

```
void FPlacementInstance::SetInstanceWorldTransform(const FTransform & Transform)
```

Выполняет присваивание WorldTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в WorldTransform значение Transform
```

<a id="sym-1329898"></a>

## FPlacementInstance::AlignToNormal

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 34 · function

```
void FPlacementInstance::AlignToNormal(const FVector & InNormal,int32 AlignMaxAngle)
```

AST · строки 34–60

```
36 Обновляет Flags операцией |= с (uint32)EPlacementInstanceFlags::AlignToNormal
38 Объявляет — FRotator AlignRotation = InNormal.Rotation();
40 Обновляет AlignRotation.Pitch операцией -= с 90.f
42 Записывает в AlignRotation.Pitch значение FRotator::NormalizeAxis(AlignRotation.Pitch)
45 Если (AlignMaxAngle > 0)
47   Объявляет — int32 MaxPitch = AlignMaxAngle;
48   Если (AlignRotation.Pitch > MaxPitch)
50     Записывает в AlignRotation.Pitch значение MaxPitch
52   Иначе
52     Если (AlignRotation.Pitch < -MaxPitch)
54       Записывает в AlignRotation.Pitch значение -MaxPitch
58 Записывает в PreAlignRotation значение WorldTransform.GetRotation()
59 Вызывает WorldTransform.SetRotation(FQuat(AlignRotation) * PreAlignRotation)
```

<a id="sym-1329899"></a>

## UInstancedPlacemenClientSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 63 · function

```
void UInstancedPlacemenClientSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 63–79

```
65 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
67 Записывает в UpdateGuid значение FGuid::NewGuid()
69 Объявляет — bool bSourceChanged = false;
70 Если (const FProperty* Property = PropertyChangedEvent.Property)
72   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UInstancedPlacemenClientSettings, ObjectPath))
74     Записывает в bSourceChanged значение true
77 Объявляет — uint32 OriginalHash = InstancedComponentSettings.Hash;
78 Вызывает InstancedComponentSettings.ComputeHash()
```

<a id="sym-1329900"></a>

## UInstancedPlacemenClientSettings::RegisterISMDescriptors

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 81 · function

```
void UInstancedPlacemenClientSettings::RegisterISMDescriptors(AInstancedPlacementPartitionActor * ParentPartitionActor,TSortedMap<int32,TArray<FTransform>> & ISMDefinition) const
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1329901"></a>

## FClientPlacementInfo::FClientPlacementInfo

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 86 · function

```
FClientPlacementInfo::FClientPlacementInfo()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1329902"></a>

## operator <<

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 90 · function

```
FArchive & operator <<(FArchive & Ar,FClientPlacementInfo & PlacementInfo)
```

Границы Ctags · строки 90–107

```
92 Если (Ar.IsTransacting())
94   Вызывает PlacementInfo.Instances.BulkSerialize(Ar, true)
96 Иначе
98   Операция — Ar << PlacementInfo.Instances
101 Операция — Ar << PlacementInfo.ClientGuid
102 Операция — Ar << PlacementInfo.UpdateGuid
103 Операция — Ar << PlacementInfo.ISMDefinition
104 Вызывает PlacementInfo.ClientHandle.Serialize(Ar)
106 Возвращает Ar
```

<a id="sym-1329903"></a>

## FClientPlacementInfo::Initialize

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 109 · function

```
bool FClientPlacementInfo::Initialize(const FGuid & InClientGuid,const FString & InClientDisplayName,AInstancedPlacementPartitionActor * InParentPartitionActor,FClientDescriptorFunc RegisterDescriptorFunc)
```

AST · строки 109–139

```
111 Вызывает check(!IsInitialized())
113 Если (!InParentPartitionActor || !InClientGuid.IsValid())
115   Возвращает false
119 Вызывает RegisterDescriptorFunc(InParentPartitionActor, ISMDefinition)
120 Если (ISMDefinition.IsEmpty())
122   Возвращает false
125 Записывает в ParentPartitionActor значение InParentPartitionActor
126 Записывает в ClientGuid значение InClientGuid
128 Записывает в ClientDisplayName значение InClientDisplayName
129 Если (ClientDisplayName.IsEmpty())
131   Записывает в ClientDisplayName значение ParentPartitionActor->GetName()
134 Записывает в ClientHandle значение ParentPartitionActor->RegisterClient(InClientGuid)
135 Вызывает ParentPartitionActor->RegisterClientInstanceManager(ClientHandle, this)
138 Возвращает true
```

<a id="sym-1329904"></a>

## FClientPlacementInfo::Uninitialize

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 141 · function

```
void FClientPlacementInfo::Uninitialize()
```

AST · строки 141–147

```
143 Вызывает check(IsInitialized())
145 Вызывает ParentPartitionActor->UnregisterClient(ClientHandle)
146 Вызывает ISMDefinition.Empty()
```

<a id="sym-1329905"></a>

## FClientPlacementInfo::PostLoad

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 149 · function

```
void FClientPlacementInfo::PostLoad(AInstancedPlacementPartitionActor * InParentPartitionActor)
```

AST · строки 149–166

```
151 Ветка препроцессора — #if WITH_EDITORONLY_DATA
152   Записывает в ParentPartitionActor значение InParentPartitionActor
154   Цикл — for (int32 Index = 0; Index < Instances.Num(); ++Index)
156     Вызывает InstanceHash.InsertInstance(Instances[Index].GetInstanceWorldTransform().GetLocation(), Index)
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (GIsEditor && IsInitialized())
```

<a id="sym-1329906"></a>

## FClientPlacementInfo::PostSerialize

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 167 · function

```
void FClientPlacementInfo::PostSerialize(FArchive & Ar,AInstancedPlacementPartitionActor * InParentPartitionActor)
```

AST · строки 167–179

```
169 Ветка препроцессора — #if WITH_EDITORONLY_DATA
170   Записывает в ParentPartitionActor значение InParentPartitionActor
173 Ветка препроцессора — #if WITH_EDITOR
174   Если (GIsEditor && IsInitialized() && Ar.IsLoading())
176     Вызывает ParentPartitionActor->RegisterClientInstanceManager(ClientHandle, this)
```

<a id="sym-1329907"></a>

## FClientPlacementInfo::IsInitialized

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 180 · function

```
bool FClientPlacementInfo::IsInitialized() const
```

Возвращает результат ClientHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает ClientHandle.IsValid()
```

<a id="sym-1329908"></a>

## FClientPlacementInfo::PreEditUndo

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 185 · function

```
void FClientPlacementInfo::PreEditUndo()
```

AST · строки 185–188

```
187 Вызывает InstanceHash.CheckInstanceCount(Instances.Num())
```

<a id="sym-1329909"></a>

## FClientPlacementInfo::PostEditUndo

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 190 · function

```
void FClientPlacementInfo::PostEditUndo()
```

AST · строки 190–202

```
195 Вызывает InstanceHash.Empty()
196 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Instances.Num(); InstanceIdx++)
198   Вызывает InstanceHash.InsertInstance(Instances[InstanceIdx].GetInstanceWorldTransform().GetLocation(), InstanceIdx)
201 Вызывает InstanceHash.CheckInstanceCount(Instances.Num())
```

<a id="sym-1329910"></a>

## FClientPlacementInfo::AddInstances

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 204 · function

```
TArray<FSMInstanceId> FClientPlacementInfo::AddInstances(TArrayView<const FPlacementInstance> InstancesToAdd)
```

AST · строки 204–225

```
206 Вызывает check(IsInitialized())
208 Вызывает ParentPartitionActor->Modify()
209 Вызывает ParentPartitionActor->BeginUpdate()
211 Вызывает Instances.Reserve(Instances.Num() + InstancesToAdd.Num())
213 Объявляет — TArray<FSMInstanceId> PlacedInstances;
214 Вызывает PlacedInstances.Reserve(InstancesToAdd.Num())
215 Перебор — for (const FPlacementInstance& Instance : InstancesToAdd)
217   Вызывает PlacedInstances.Append(ParentPartitionActor->AddISMInstance(ClientHandle, Instance.GetInstanceWorldTransform(), ISMDefinition))
218   Объявляет — int32 InstanceIndex = Instances.Add(Instance);
219   Вызывает InstanceHash.InsertInstance(Instance.GetInstanceWorldTransform().GetLocation(), InstanceIndex)
222 Вызывает ParentPartitionActor->EndUpdate()
224 Возвращает PlacedInstances
```

<a id="sym-1329911"></a>

## FClientPlacementInfo::RemoveInstancesFromPartitionActor

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 227 · function

```
void FClientPlacementInfo::RemoveInstancesFromPartitionActor(TArrayView<const FISMClientInstanceId> InstanceIds,bool bUpdateHISMTrees,TFunctionRef<void (int32)> RemoveFn)
```

AST · строки 227–291

```
229 Если (InstanceIds.IsEmpty())
231   Завершает вызов без значения
234 Вызывает check(IsInitialized())
236 Объявляет — TSet<int32> InstancesToRemove;
237 Вызывает InstancesToRemove.Reserve(InstanceIds.Num())
238 Перебор — for (const FISMClientInstanceId& InstanceId : InstanceIds)
240   Вызывает InstancesToRemove.Add(InstanceId.Index)
243 Вызывает ParentPartitionActor->Modify()
244 Вызывает ParentPartitionActor->BeginUpdate()
246 Цикл с условием — while (InstancesToRemove.Num() > 0)
249   Объявляет — auto It = InstancesToRemove.CreateConstIterator();
250   Объявляет — int32 InstanceIndex = *It;
251   Объявляет — int32 InstanceIndexToRemove = InstanceIndex;
253   Объявляет — FPlacementInstance& Instance = Instances[InstanceIndex];
256   Вызывает InstanceHash.RemoveInstance(Instance.GetInstanceWorldTransform().GetLocation(), InstanceIndex)
259   Вызывает RemoveFn(InstanceIndex)
262   Вызывает Instances.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
265   Если (InstanceIndex != Instances.Num() && Instances.Num() > 0)
268     Объявляет — FPlacementInstance& SwappedInstance = Instances[InstanceIndex];
269     Вызывает InstanceHash.SwapInstance(SwappedInstance.GetInstanceWorldTransform().GetLocation(), Instances.Num(), InstanceIndex)
272     Если (InstancesToRemove.Contains(Instances.Num()))
276       Записывает в InstanceIndexToRemove значение Instances.Num()
281   Вызывает InstancesToRemove.Remove(InstanceIndexToRemove)
284 Вызывает ParentPartitionActor->EndUpdate()
286 Вызывает Instances.Shrink()
287 Если (bUpdateHISMTrees)
289   Вызывает ParentPartitionActor->UpdateHISMTrees(true, true)
```

<a id="sym-1329912"></a>

## FClientPlacementInfo::GetISMPartitionInstanceDisplayName

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 293 · function

```
FText FClientPlacementInfo::GetISMPartitionInstanceDisplayName(const FISMClientInstanceId & InstanceId) const
```

AST · строки 293–300

```
295 Ветка препроцессора — #if WITH_EDITOR
296   Возвращает FText::Format(NSLOCTEXT("PlacementClientInfo", "DisplayNameFmt", "{0} - Instance {1}"), FText::FromString(ClientDisplayName), InstanceId.Index)
297   Ветка препроцессора — #else
298     Возвращает FText()
```

<a id="sym-1329913"></a>

## FClientPlacementInfo::GetISMPartitionInstanceTooltip

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 302 · function

```
FText FClientPlacementInfo::GetISMPartitionInstanceTooltip(const FISMClientInstanceId & InstanceId) const
```

AST · строки 302–310

```
304 Ветка препроцессора — #if WITH_EDITOR
305   Объявляет — const FText OwnerDisplayPath = FText::FromString(ParentPartitionActor->GetPathName(ParentPartitionActor->GetWorld()));
306   Возвращает FText::Format(NSLOCTEXT("PlacementClientInfo", "TooltipFmt", "Instance {0} on {1}"), InstanceId.Index, OwnerDisplayPath)
307   Ветка препроцессора — #else
308     Возвращает FText()
```

<a id="sym-1329914"></a>

## FClientPlacementInfo::CanEditISMPartitionInstance

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 312 · function

```
bool FClientPlacementInfo::CanEditISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

AST · строки 312–319

```
314 Ветка препроцессора — #if WITH_EDITOR
315   Возвращает true
316   Ветка препроцессора — #else
317     Возвращает false
```

<a id="sym-1329915"></a>

## FClientPlacementInfo::CanMoveISMPartitionInstance

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 321 · function

```
bool FClientPlacementInfo::CanMoveISMPartitionInstance(const FISMClientInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

AST · строки 321–328

```
323 Ветка препроцессора — #if WITH_EDITOR
324   Возвращает true
325   Ветка препроцессора — #else
326     Возвращает false
```

<a id="sym-1329916"></a>

## FClientPlacementInfo::GetISMPartitionInstanceTransform

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 330 · function

```
bool FClientPlacementInfo::GetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 330–343

```
332 Ветка препроцессора — #if WITH_EDITOR
333   Вызывает check(InstanceId.Handle == ClientHandle)
334   Записывает в OutInstanceTransform значение Instances[InstanceId.Index].GetInstanceWorldTransform()
335   Если (!bWorldSpace)
337     Записывает в OutInstanceTransform значение OutInstanceTransform.GetRelativeTransform(ParentPartitionActor->GetActorTransform())
339   Возвращает true
340   Ветка препроцессора — #else
341     Возвращает false
```

<a id="sym-1329917"></a>

## FClientPlacementInfo::SetISMPartitionInstanceTransform

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 345 · function

```
bool FClientPlacementInfo::SetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bTeleport)
```

AST · строки 345–370

```
347 Ветка препроцессора — #if WITH_EDITOR
348   Вызывает ParentPartitionActor->Modify()
350   Вызывает check(InstanceId.Handle == ClientHandle)
351   Объявляет — bool bWasMoving = MovingInstances.Contains(InstanceId);
352   Если (!bWasMoving)
354     Вызывает NotifyISMPartitionInstanceMovementStarted(InstanceId)
357   Объявляет — FTransform WorldTransform = bWorldSpace ? InstanceTransform : InstanceTransform * ParentPartitionActor->GetActorTransform();
358   Вызывает Instances[InstanceId.Index].SetInstanceWorldTransform(WorldTransform)
359   Вызывает ParentPartitionActor->SetISMInstanceTransform(ClientHandle, InstanceId.Index, WorldTransform, bTeleport, ISMDefinition)
361   Если (!bWasMoving)
363     Вызывает NotifyISMPartitionInstanceMovementEnded(InstanceId)
366   Возвращает true
367   Ветка препроцессора — #else
368     Возвращает false
```

<a id="sym-1329918"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceMovementStarted

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 372 · function

```
void FClientPlacementInfo::NotifyISMPartitionInstanceMovementStarted(const FISMClientInstanceId & InstanceId)
```

AST · строки 372–379

```
374 Ветка препроцессора — #if WITH_EDITOR
375   Вызывает check(InstanceId.Handle == ClientHandle)
376   Вызывает MovingInstances.Add(InstanceId)
377   Вызывает InstanceHash.RemoveInstance(Instances[InstanceId.Index].GetInstanceWorldTransform().GetLocation(), InstanceId.Index)
```

<a id="sym-1329919"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceMovementOngoing

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 381 · function

```
void FClientPlacementInfo::NotifyISMPartitionInstanceMovementOngoing(const FISMClientInstanceId & InstanceId)
```

AST · строки 381–388

```
383 Ветка препроцессора — #if WITH_EDITOR
384   Вызывает check(InstanceId.Handle == ClientHandle)
385   Вызывает NotifyISMPartitionInstanceMovementEnded(InstanceId)
386   Вызывает NotifyISMPartitionInstanceMovementStarted(InstanceId)
```

<a id="sym-1329920"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceMovementEnded

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 390 · function

```
void FClientPlacementInfo::NotifyISMPartitionInstanceMovementEnded(const FISMClientInstanceId & InstanceId)
```

AST · строки 390–400

```
392 Ветка препроцессора — #if WITH_EDITOR
393   Вызывает check(InstanceId.Handle == ClientHandle)
394   Объявляет — FTransform InstanceWorldTransform = Instances[InstanceId.Index].GetInstanceWorldTransform();
395   Объявляет — constexpr bool bTeleport = true;
396   Вызывает ParentPartitionActor->SetISMInstanceTransform(ClientHandle, InstanceId.Index, InstanceWorldTransform, bTeleport, ISMDefinition)
397   Вызывает InstanceHash.InsertInstance(Instances[InstanceId.Index].GetInstanceWorldTransform().GetLocation(), InstanceId.Index)
398   Вызывает MovingInstances.Remove(InstanceId)
```

<a id="sym-1329921"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceSelectionChanged

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 402 · function

```
void FClientPlacementInfo::NotifyISMPartitionInstanceSelectionChanged(const FISMClientInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 402–419

```
404 Ветка препроцессора — #if WITH_EDITOR
405   Вызывает check(IsInitialized())
406   Вызывает check(InstanceId.Handle == ClientHandle)
408   Если (AInstancedPlacementPartitionActor* ParentPartitionActorPtr = ParentPartitionActor.Get())
410     Если (!GUndo || !GUndo->ContainsObject(ParentPartitionActorPtr))
413       Вызывает ParentPartitionActorPtr->Modify(false)
416     Вызывает ParentPartitionActorPtr->SelectISMInstances(ClientHandle, bIsSelected, { InstanceId.Index })
```

<a id="sym-1329922"></a>

## FClientPlacementInfo::DeleteISMPartitionInstances

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 421 · function

```
bool FClientPlacementInfo::DeleteISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds)
```

AST · строки 421–440

```
423 Ветка препроцессора — #if WITH_EDITOR
424   Объявляет — auto RemoveFn = [this](int32 Index) { bool bOutIsEmpty = false; ParentPartitionActor->RemoveISMInstance(ClientHandle, Index, &bOutIsEmpty); if (bOutIsEmpty) { Uninitialize(); } };
434   Объявляет — constexpr bool bUpdateHISMTrees = true;
435   Вызывает RemoveInstancesFromPartitionActor(InstanceIds, bUpdateHISMTrees, RemoveFn)
436   Возвращает true
437   Ветка препроцессора — #else
438     Возвращает false
```

<a id="sym-1329923"></a>

## FClientPlacementInfo::DeleteISMPartitionInstances::__anon3bc6fb6c0102

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 425 · function

```
FClientPlacementInfo::DeleteISMPartitionInstances::__anon3bc6fb6c0102(int32 Index)
```

Лямбда AST · строки 425–432

```
424 Захват лямбды — [this]
426 Объявляет — bool bOutIsEmpty = false;
427 Вызывает ParentPartitionActor->RemoveISMInstance(ClientHandle, Index, &bOutIsEmpty)
428 Если (bOutIsEmpty)
430   Вызывает Uninitialize()
```

<a id="sym-1329924"></a>

## FClientPlacementInfo::DuplicateISMPartitionInstances

Source/Runtime/Engine/Private/Instances/InstancedPlacementClientInfo.cpp, строка 442 · function

```
bool FClientPlacementInfo::DuplicateISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds,TArray<FISMClientInstanceId> & OutNewInstanceIds)
```

AST · строки 442–470

```
444 Ветка препроцессора — #if WITH_EDITOR
445   Если (InstanceIds.Num() == 0)
447     Возвращает false
450   Объявляет — TArray<FPlacementInstance> InstancesToDuplicate;
451   Вызывает InstancesToDuplicate.Reserve(InstanceIds.Num())
452   Перебор — for (const FISMClientInstanceId& InstanceId : InstanceIds)
454     Вызывает InstancesToDuplicate.Add(Instances[InstanceId.Index])
457   Объявляет — TArray<FSMInstanceId> AddedInstances = AddInstances(InstancesToDuplicate);
458   Вызывает ParentPartitionActor->UpdateHISMTrees(true, true)
460   Вызывает OutNewInstanceIds.Reset(InstanceIds.Num())
461   Перебор — for (const FSMInstanceId& NewInstanceIds : AddedInstances)
463     Вызывает OutNewInstanceIds.Emplace(FISMClientInstanceId{ ClientHandle, NewInstanceIds.InstanceIndex })
466   Возвращает OutNewInstanceIds.Num() > 0
467   Ветка препроцессора — #else
468     Возвращает false
```

<a id="sym-1329925"></a>

## AInstancedPlacementPartitionActor::AInstancedPlacementPartitionActor

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 10 · function

```
AInstancedPlacementPartitionActor::AInstancedPlacementPartitionActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в PrimaryActorTick.bCanEverTick значение false
14 Вызывает SetActorEnableCollision(true)
```

<a id="sym-1329926"></a>

## AInstancedPlacementPartitionActor::PostLoad

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 17 · function

```
void AInstancedPlacementPartitionActor::PostLoad()
```

AST · строки 17–28

```
19 Вызывает Super::PostLoad()
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Перебор — for (auto& Pair : PlacedClientInfo)
24     Объявляет — FClientPlacementInfo& ClientInfo = *Pair.Value;
25     Вызывает ClientInfo.PostLoad(this)
```

<a id="sym-1329927"></a>

## AInstancedPlacementPartitionActor::PreEditUndo

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 31 · function

```
void AInstancedPlacementPartitionActor::PreEditUndo()
```

AST · строки 31–40

```
33 Вызывает Super::PreEditUndo()
35 Перебор — for (auto& Pair : PlacedClientInfo)
37   Объявляет — FClientPlacementInfo& ClientInfo = *Pair.Value;
38   Вызывает ClientInfo.PreEditUndo()
```

<a id="sym-1329928"></a>

## AInstancedPlacementPartitionActor::PostEditUndo

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 42 · function

```
void AInstancedPlacementPartitionActor::PostEditUndo()
```

AST · строки 42–51

```
44 Вызывает Super::PostEditUndo()
46 Перебор — for (auto& Pair : PlacedClientInfo)
48   Объявляет — FClientPlacementInfo& ClientInfo = *Pair.Value;
49   Вызывает ClientInfo.PostEditUndo()
```

<a id="sym-1329929"></a>

## AInstancedPlacementPartitionActor::Serialize

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 54 · function

```
void AInstancedPlacementPartitionActor::Serialize(FArchive & Ar)
```

AST · строки 54–70

```
56 Вызывает Super::Serialize(Ar)
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Если (!Ar.IsFilterEditorOnly())
61     Операция — Ar << PlacedClientInfo
63     Перебор — for (auto& Pair : PlacedClientInfo)
65       Объявляет — FClientPlacementInfo& ClientInfo = *Pair.Value;
66       Вызывает ClientInfo.PostSerialize(Ar, this)
```

<a id="sym-1329930"></a>

## AInstancedPlacementPartitionActor::GetDefaultGridSize

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 73 · function

```
uint32 AInstancedPlacementPartitionActor::GetDefaultGridSize(UWorld * InWorld) const
```

AST · строки 73–76

```
75 Возвращает InWorld->GetWorldSettings()->DefaultPlacementGridSize
```

<a id="sym-1329931"></a>

## AInstancedPlacementPartitionActor::GetGridGuid

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 78 · function

```
FGuid AInstancedPlacementPartitionActor::GetGridGuid() const
```

AST · строки 78–81

```
80 Возвращает PlacementGridGuid
```

<a id="sym-1329932"></a>

## AInstancedPlacementPartitionActor::SetGridGuid

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 83 · function

```
void AInstancedPlacementPartitionActor::SetGridGuid(const FGuid & InGuid)
```

Выполняет присваивание PlacementGridGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в PlacementGridGuid значение InGuid
```

<a id="sym-1329933"></a>

## AInstancedPlacementPartitionActor::PreAddClientInstances

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 88 · function

```
FClientPlacementInfo * AInstancedPlacementPartitionActor::PreAddClientInstances(const FGuid & ClientGuid,const FString & InClientDisplayString,FClientDescriptorFunc RegisterDefinitionFunc)
```

AST · строки 88–113

```
90 Вызывает BeginUpdate()
92 Если (TUniqueObj<FClientPlacementInfo>* FoundClientInfo = PlacedClientInfo.Find(ClientGuid))
94   Если (!(*FoundClientInfo)->IsInitialized())
96     Если (!(*FoundClientInfo)->Initialize(ClientGuid, InClientDisplayString, this, RegisterDefinitionFunc))
98       Возвращает nullptr
102   Возвращает &FoundClientInfo->Get()
105 Объявляет — TUniqueObj<FClientPlacementInfo>& CreatedInfo = PlacedClientInfo.Add(ClientGuid);
106 Если (CreatedInfo->Initialize(ClientGuid, InClientDisplayString, this, RegisterDefinitionFunc))
108   Возвращает &(*CreatedInfo)
111 Вызывает PlacedClientInfo.Remove(ClientGuid)
112 Возвращает nullptr
```

<a id="sym-1329934"></a>

## AInstancedPlacementPartitionActor::PostAddClientInstances

Source/Runtime/Engine/Private/Instances/InstancedPlacementPartitionActor.cpp, строка 115 · function

```
void AInstancedPlacementPartitionActor::PostAddClientInstances()
```

Передаёт управление EndUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает EndUpdate()
```

<a id="sym-1329935"></a>

## UIntSerialization::UIntSerialization

Source/Runtime/Engine/Private/IntSerialization.cpp, строка 11 · function

```
UIntSerialization::UIntSerialization(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : UObject(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1329936"></a>

## UInterface_CollisionDataProvider::UInterface_CollisionDataProvider

Source/Runtime/Engine/Private/Interface.cpp, строка 10 · function

```
UInterface_CollisionDataProvider::UInterface_CollisionDataProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1329937"></a>

## UInterface_PostProcessVolume::UInterface_PostProcessVolume

Source/Runtime/Engine/Private/Interface.cpp, строка 15 · function

```
UInterface_PostProcessVolume::UInterface_PostProcessVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1329938"></a>

## UInterface_PreviewMeshProvider::UInterface_PreviewMeshProvider

Source/Runtime/Engine/Private/Interface.cpp, строка 20 · function

```
UInterface_PreviewMeshProvider::UInterface_PreviewMeshProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-1329939"></a>

## UInterface_AsyncCompilation::UInterface_AsyncCompilation

Source/Runtime/Engine/Private/Interface.cpp, строка 25 · function

```
UInterface_AsyncCompilation::UInterface_AsyncCompilation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1329940"></a>

## UInterface_ActorSubobject::UInterface_ActorSubobject

Source/Runtime/Engine/Private/Interface.cpp, строка 31 · function

```
UInterface_ActorSubobject::UInterface_ActorSubobject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–34

```
32 Инициализирует — : Super(ObjectInitializer)
33 Пустое тело функции.
```

<a id="sym-1329941"></a>

## IInterface_AssetUserData::AddAssetUserData

Source/Runtime/Engine/Private/Interfaces/Interface_AssetUserData.cpp, строка 10 · function

```
void IInterface_AssetUserData::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1329942"></a>

## IInterface_AssetUserData::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/Interfaces/Interface_AssetUserData.cpp, строка 14 · function

```
UAssetUserData * IInterface_AssetUserData::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 14–17

```
16 Возвращает nullptr
```

<a id="sym-1329943"></a>

## IInterface_AssetUserData::HasAssetUserDataOfClass

Source/Runtime/Engine/Private/Interfaces/Interface_AssetUserData.cpp, строка 19 · function

```
bool IInterface_AssetUserData::HasAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 19–22

```
21 Возвращает GetAssetUserDataOfClass(InUserDataClass) != nullptr
```

<a id="sym-1329944"></a>

## IInterface_AssetUserData::AddAssetUserDataOfClass

Source/Runtime/Engine/Private/Interfaces/Interface_AssetUserData.cpp, строка 24 · function

```
bool IInterface_AssetUserData::AddAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 24–32

```
26 Объявляет — const UClass* DataClass = InUserDataClass.Get();
27 Если (DataClass != nullptr)
29   Вызывает AddAssetUserData(NewObject<UAssetUserData>(Cast<UObject>(this), DataClass))
31 Возвращает GetAssetUserDataOfClass(InUserDataClass) != nullptr
```

<a id="sym-1329945"></a>

## IInterface_AssetUserData::GetAssetUserDataArray

Source/Runtime/Engine/Private/Interfaces/Interface_AssetUserData.cpp, строка 34 · function

```
const TArray<UAssetUserData * > * IInterface_AssetUserData::GetAssetUserDataArray() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-1329946"></a>

## IInterface_AssetUserData::RemoveUserDataOfClass

Source/Runtime/Engine/Private/Interfaces/Interface_AssetUserData.cpp, строка 39 · function

```
void IInterface_AssetUserData::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1329947"></a>

## FEnginePackageLocalizationCache::FEnginePackageLocalizationCache

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 10 · function

```
FEnginePackageLocalizationCache::FEnginePackageLocalizationCache()
```

AST · строки 10–19

```
11 Инициализирует — : bIsScanningPath(false)
13 Вызывает FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"))
14 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
16 Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &FEnginePackageLocalizationCache::HandleAssetAdded)
17 Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &FEnginePackageLocalizationCache::HandleAssetRemoved)
18 Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FEnginePackageLocalizationCache::HandleAssetRenamed)
```

<a id="sym-1329948"></a>

## FEnginePackageLocalizationCache::~FEnginePackageLocalizationCache

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 21 · function

```
FEnginePackageLocalizationCache::~FEnginePackageLocalizationCache()
```

AST · строки 21–29

```
23 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
25   Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
26   Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
27   Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
```

<a id="sym-1329949"></a>

## FEnginePackageLocalizationCache::FindLocalizedPackages

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 31 · function

```
void FEnginePackageLocalizationCache::FindLocalizedPackages(const TMap<FString,TArray<FString>> & NewSourceToLocalizedPaths,TMap<FName,TArray<FName>> & InOutSourcePackagesToLocalizedPackages)
```

AST · строки 31–82

```
33 Если (NewSourceToLocalizedPaths.Num() == 0)
35   Завершает вызов без значения
38 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
40 Объявляет — int32 NumElementsPerKeyGuess = NewSourceToLocalizedPaths.CreateConstIterator()->Value.Num();
41 Объявляет — int32 SizeGuess = NewSourceToLocalizedPaths.Num() * NumElementsPerKeyGuess;
42 Ветка препроцессора — #if WITH_EDITOR
43   Объявляет — TArray<FString> LocalizedPackagePaths;
44   Вызывает LocalizedPackagePaths.Reserve(SizeGuess)
46 Объявляет — TArray<FName> LocalizedPackagePathFNames;
47 Вызывает LocalizedPackagePathFNames.Reserve(SizeGuess)
48 Перебор — for (const TPair<FString, TArray<FString>>& Pair : NewSourceToLocalizedPaths)
50   Перебор — for (const FString& LocalizedRoot : Pair.Value)
52     Ветка препроцессора — #if WITH_EDITOR
53       Вызывает LocalizedPackagePaths.Add(LocalizedRoot)
55     Вызывает LocalizedPackagePathFNames.Add(*LocalizedRoot)
59 Ветка препроцессора — #if WITH_EDITOR
63   Объявляет — TGuardValue<bool> SetIsScanningPath(bIsScanningPath, true);
64   Вызывает AssetRegistry.ScanPathsSynchronous(LocalizedPackagePaths)
68 Объявляет — TArray<FAssetData> LocalizedAssetDataArray;
69 Объявляет — bool bIncludeOnlyOnDiskAssets = !GIsEditor;
70 Объявляет — bool bRecursive = true;
71 Вызывает AssetRegistry.GetAssetsByPaths(MoveTemp(LocalizedPackagePathFNames), LocalizedAssetDataArray, bRecursive, bIncludeOnlyOnDiskAssets)
73 Перебор — for (const FAssetData& LocalizedAssetData : LocalizedAssetDataArray)
75   Объявляет — const FName SourcePackageName = *FPackageName::GetSourcePackagePath(LocalizedAssetData.PackageName.ToString());
77   Объявляет — TArray<FName>& PrioritizedLocalizedPackageNames = InOutSourcePackagesToLocalizedPackages.FindOrAdd(SourcePackageName);
78   Вызывает PrioritizedLocalizedPackageNames.AddUnique(LocalizedAssetData.PackageName)
80   Вызывает UE_LOGF(LogPackageLocalizationCache, Verbose, "Discovered localized package '%ls' for source package '%ls'", *LocalizedAssetData.PackageName.ToString(), *SourcePackageName.ToString())
```

<a id="sym-1329950"></a>

## FEnginePackageLocalizationCache::FindAssetGroupPackages

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 84 · function

```
void FEnginePackageLocalizationCache::FindAssetGroupPackages(const FName InAssetGroupName,const FTopLevelAssetPath & InAssetClassName)
```

AST · строки 84–123

```
86 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
89 Объявляет — TArray<FString> LocalizedRootPaths;
91 Объявляет — TArray<FString> RootPaths;
92 Вызывает FPackageName::QueryRootContentPaths(RootPaths)
93 Перебор — for (const FString& RootPath : RootPaths)
95   Вызывает LocalizedRootPaths.Add(RootPath / TEXT("L10N"))
99 Ветка препроцессора — #if WITH_EDITOR
101   Вызывает AssetRegistry.ScanPathsSynchronous(LocalizedRootPaths)
105 Объявляет — FARFilter Filter;
106 Записывает в Filter.bRecursivePaths значение true
107 Перебор — for (const FString& LocalizedRootPath : LocalizedRootPaths)
109   Вызывает Filter.PackagePaths.Add(*LocalizedRootPath)
111 Записывает в Filter.bIncludeOnlyOnDiskAssets значение !GIsEditor
112 Вызывает Filter.ClassPaths.Add(InAssetClassName)
113 Записывает в Filter.bRecursiveClasses значение false
115 Объявляет — TArray<FAssetData> LocalizedAssetsOfClass;
116 Вызывает AssetRegistry.GetAssets(Filter, LocalizedAssetsOfClass)
118 Перебор — for (const FAssetData& LocalizedAssetOfClass : LocalizedAssetsOfClass)
120   Объявляет — const FName SourcePackageName = *FPackageName::GetSourcePackagePath(LocalizedAssetOfClass.PackageName.ToString());
121   Вызывает PackageNameToAssetGroup.Add(SourcePackageName, InAssetGroupName)
```

<a id="sym-1329951"></a>

## FEnginePackageLocalizationCache::HandleAssetAdded

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 125 · function

```
void FEnginePackageLocalizationCache::HandleAssetAdded(const FAssetData & InAssetData)
```

AST · строки 125–142

```
127 Если (bIsScanningPath)
130   Завершает вызов без значения
134 Объявляет — const FString PackagePath = InAssetData.PackageName.ToString();
136 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
138 Перебор — for (auto& CultureCachePair : AllCultureCaches)
140   Обновляет bPackageNameToAssetGroupDirty операцией |= с CultureCachePair.Value->AddPackage(PackagePath)
```

<a id="sym-1329952"></a>

## FEnginePackageLocalizationCache::HandleAssetRemoved

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 144 · function

```
void FEnginePackageLocalizationCache::HandleAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 144–154

```
146 Объявляет — const FString PackagePath = InAssetData.PackageName.ToString();
148 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
150 Перебор — for (auto& CultureCachePair : AllCultureCaches)
152   Обновляет bPackageNameToAssetGroupDirty операцией |= с CultureCachePair.Value->RemovePackage(PackagePath)
```

<a id="sym-1329953"></a>

## FEnginePackageLocalizationCache::HandleAssetRenamed

Source/Runtime/Engine/Private/Internationalization/EnginePackageLocalizationCache.cpp, строка 156 · function

```
void FEnginePackageLocalizationCache::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 156–168

```
158 Объявляет — const FString PackagePath = InAssetData.PackageName.ToString();
159 Объявляет — const FString OldPackagePath = FPackageName::ObjectPathToPackageName(InOldObjectPath);
161 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
163 Перебор — for (auto& CultureCachePair : AllCultureCaches)
165   Обновляет bPackageNameToAssetGroupDirty операцией |= с CultureCachePair.Value->RemovePackage(OldPackagePath)
166   Обновляет bPackageNameToAssetGroupDirty операцией |= с CultureCachePair.Value->AddPackage(PackagePath)
```

<a id="sym-1329954"></a>

## UE::StringTable::GatherForLocalization

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 20 · function

```
void UE::StringTable::GatherForLocalization(const FString & SourceLocation,const FStringTableConstRef & StringTable,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 20–68

```
22 Объявляет — auto FindOrAddTextData = [&StringTable, &PropertyLocalizationDataGatherer](const FString& InText) -> FGatherableTextData& { check(!InText.IsEmpty()); FTextSourceData SourceData; SourceData.SourceString = InText; auto& GatherableTextDataArray = PropertyLocalizationDataGatherer.GetGatherableTextDataArray(); FGatherableTextData* GatherableTextData = GatherableTextDataArray.FindByPredicate([&](const FGatherableTextData& Candidate) { return Candidate.NamespaceName.Equals(StringTable->GetNamespace(), ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(SourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == SourceData.SourceStringMetaData; }); if (!GatherableTextData) { GatherableTextData = &GatherableTextDataArray[GatherableTextDataArray.AddDefaulted()]; GatherableTextData->NamespaceName = StringTable->GetNamespace(); GatherableTextData->SourceData = SourceData; } return *GatherableTextData; };
46 Вызывает StringTable->EnumerateSourceStrings([&SourceLocation, &StringTable, &FindOrAddTextData](const FString& InKey, const FString& InSourceString, const FString& InDevNotes) -> bool { if (!InSourceString.IsEmpty()) { FGatherableTextData& GatherableTextData = FindOrAddTextData(InSourceString); FTextSourceSiteContext& SourceSiteContext = GatherableTextData.SourceSiteContexts[GatherableTextData.SourceSiteContexts.AddDefaulted()]; SourceSiteContext.KeyName = InKey; SourceSiteContext.SiteDescription = SourceLocation; SourceSiteContext.IsEditorOnly = false; SourceSiteContext.IsOptional = false; SourceSiteContext.DevNotes = InDevNotes; StringTable->EnumerateMetaData(InKey, [&](const FName InMetaDataId, const FString& InMetaData) { SourceSiteContext.InfoMetaData.SetStringField(InMetaDataId.ToString(), InMetaData); return true; // continue enumeration }); } return true; // continue enumeration })
```

<a id="sym-1329955"></a>

## UE::StringTable::GatherForLocalization::__anonbbe3da9c0102

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 23 · function

```
FGatherableTextData & UE::StringTable::GatherForLocalization::__anonbbe3da9c0102(const FString& InText)
```

Лямбда AST · строки 23–44

```
22 Захват лямбды — [&StringTable, &PropertyLocalizationDataGatherer]
24 Вызывает check(!InText.IsEmpty())
26 Объявляет — FTextSourceData SourceData;
27 Записывает в SourceData.SourceString значение InText
29 Объявляет — auto& GatherableTextDataArray = PropertyLocalizationDataGatherer.GetGatherableTextDataArray();
30 Объявляет — FGatherableTextData* GatherableTextData = GatherableTextDataArray.FindByPredicate([&](const FGatherableTextData& Candidate) { return Candidate.NamespaceName.Equals(StringTable->GetNamespace(), ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(SourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == SourceData.SourceStringMetaData; });
36 Если (!GatherableTextData)
38   Записывает в GatherableTextData значение &GatherableTextDataArray[GatherableTextDataArray.AddDefaulted()]
39   Записывает в GatherableTextData->NamespaceName значение StringTable->GetNamespace()
40   Записывает в GatherableTextData->SourceData значение SourceData
43 Возвращает *GatherableTextData
```

<a id="sym-1329956"></a>

## UE::StringTable::GatherForLocalization::__anonbbe3da9c0102::__anonbbe3da9c0202

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 31 · function

```
UE::StringTable::GatherForLocalization::__anonbbe3da9c0102::__anonbbe3da9c0202(const FGatherableTextData& Candidate)
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — [&]
32 Возвращает Candidate.NamespaceName.Equals(StringTable->GetNamespace(), ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(SourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == SourceData.SourceStringMetaData
```

<a id="sym-1329957"></a>

## UE::StringTable::GatherForLocalization::__anonbbe3da9c0302

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 47 · function

```
bool UE::StringTable::GatherForLocalization::__anonbbe3da9c0302(const FString& InKey, const FString& InSourceString, const FString& InDevNotes)
```

Лямбда AST · строки 47–67

```
46 Захват лямбды — [&SourceLocation, &StringTable, &FindOrAddTextData]
48 Если (!InSourceString.IsEmpty())
50   Объявляет — FGatherableTextData& GatherableTextData = FindOrAddTextData(InSourceString);
52   Объявляет — FTextSourceSiteContext& SourceSiteContext = GatherableTextData.SourceSiteContexts[GatherableTextData.SourceSiteContexts.AddDefaulted()];
53   Записывает в SourceSiteContext.KeyName значение InKey
54   Записывает в SourceSiteContext.SiteDescription значение SourceLocation
55   Записывает в SourceSiteContext.IsEditorOnly значение false
56   Записывает в SourceSiteContext.IsOptional значение false
57   Записывает в SourceSiteContext.DevNotes значение InDevNotes
59   Вызывает StringTable->EnumerateMetaData(InKey, [&](const FName InMetaDataId, const FString& InMetaData) { SourceSiteContext.InfoMetaData.SetStringField(InMetaDataId.ToString(), InMetaData); return true; // continue enumeration })
66 Возвращает true
```

<a id="sym-1329958"></a>

## UE::StringTable::GatherForLocalization::__anonbbe3da9c0302::__anonbbe3da9c0402

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 60 · function

```
UE::StringTable::GatherForLocalization::__anonbbe3da9c0302::__anonbbe3da9c0402(const FName InMetaDataId, const FString& InMetaData)
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [&]
61 Вызывает SourceSiteContext.InfoMetaData.SetStringField(InMetaDataId.ToString(), InMetaData)
62 Возвращает true
```

<a id="sym-1329959"></a>

## UE::StringTable::Private::GatherAssetForLocalization

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 72 · function

```
void UE::StringTable::Private::GatherAssetForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 72–77

```
74 Объявляет — FStringTableConstRef StringTable = CastChecked<UStringTable>(Object)->GetStringTable();
75 Объявляет — const FString SourceLocation = Object->GetPathName();
76 Вызывает GatherForLocalization(SourceLocation, StringTable, PropertyLocalizationDataGatherer, GatherTextFlags)
```

<a id="sym-1329960"></a>

## UE::StringTable::Private::ShouldAutoRegister

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 83 · function

```
bool UE::StringTable::Private::ShouldAutoRegister(const FName InTableId)
```

AST · строки 83–86

```
85 Возвращает !FPackageName::IsTempPackage(FNameBuilder(InTableId).ToView())
```

<a id="sym-1329961"></a>

## FStringTableEngineBridge::Initialize

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 93 · function

```
void FStringTableEngineBridge::Initialize()
```

AST · строки 93–96

```
95 Записывает в InstancePtr значение &Get()
```

<a id="sym-1329962"></a>

## FStringTableEngineBridge::Get

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 98 · function

```
FStringTableEngineBridge & FStringTableEngineBridge::Get()
```

Границы Ctags · строки 98–102

```
100 Объявляет — static FStringTableEngineBridge Instance;
101 Возвращает Instance
```

<a id="sym-1329963"></a>

## FStringTableEngineBridge::RegisterForGC

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 104 · function

```
void FStringTableEngineBridge::RegisterForGC(UStringTable * InStringTableAsset)
```

AST · строки 104–108

```
106 Объявляет — FScopeLock KeepAliveStringTablesLock(&KeepAliveStringTablesCS);
107 Вызывает KeepAliveStringTables.Add(InStringTableAsset)
```

<a id="sym-1329964"></a>

## FStringTableEngineBridge::UnregisterForGC

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 110 · function

```
void FStringTableEngineBridge::UnregisterForGC(UStringTable * InStringTableAsset)
```

AST · строки 110–114

```
112 Объявляет — FScopeLock KeepAliveStringTablesLock(&KeepAliveStringTablesCS);
113 Вызывает KeepAliveStringTables.RemoveSwap(InStringTableAsset)
```

<a id="sym-1329965"></a>

## FStringTableEngineBridge::UnregisterForGCUnderPath

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 116 · function

```
void FStringTableEngineBridge::UnregisterForGCUnderPath(FStringView PluginPackageRoot)
```

AST · строки 116–135

```
118 Вызывает KeepAliveStringTables.RemoveAllSwap( [&PluginPackageRoot](const TObjectPtr<UStringTable>& InStringTableAsset) { if (!InStringTableAsset || InStringTableAsset->HasAnyFlags(RF_MirroredGarbage | RF_NewerVersionExists)) { return true; } const FNameBuilder PackageName(InStringTableAsset->GetPackage()->GetFName()); if (PackageName.ToView().StartsWith(PluginPackageRoot)) { UE_LOGF(LogStringTable, Log, "Removing string table '%ls' from keep-alive list", *InStringTableAsset->GetName()); return true; } return false; })
```

<a id="sym-1329966"></a>

## FStringTableEngineBridge::UnregisterForGCUnderPath::__anonbbe3da9c0502

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 120 · function

```
FStringTableEngineBridge::UnregisterForGCUnderPath::__anonbbe3da9c0502(const TObjectPtr<UStringTable>& InStringTableAsset)
```

Лямбда AST · строки 120–134

```
119 Захват лямбды — [&PluginPackageRoot]
121 Если (!InStringTableAsset || InStringTableAsset->HasAnyFlags(RF_MirroredGarbage | RF_NewerVersionExists))
123   Возвращает true
126 Объявляет — const FNameBuilder PackageName(InStringTableAsset->GetPackage()->GetFName());
127 Если (PackageName.ToView().StartsWith(PluginPackageRoot))
129   Вызывает UE_LOGF(LogStringTable, Log, "Removing string table '%ls' from keep-alive list", *InStringTableAsset->GetName())
130   Возвращает true
133 Возвращает false
```

<a id="sym-1329967"></a>

## FStringTableEngineBridge::HandleStringTableAssetAsyncLoadCompleted

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 138 · function

```
void FStringTableEngineBridge::HandleStringTableAssetAsyncLoadCompleted(const FName & InLoadedPackageName,UPackage * InLoadedPackage,EAsyncLoadingResult::Type InLoadingResult)
```

AST · строки 138–162

```
141 Объявляет — FAsyncLoadingStringTable AsyncLoadingState;
143 Объявляет — FScopeLock AsyncLoadingStringTablesLock(&AsyncLoadingStringTablesCS);
144 Вызывает AsyncLoadingStringTables.RemoveAndCopyValue(InLoadedPackageName, AsyncLoadingState)
148 Объявляет — FName LoadedStringTableId;
149 Если (InLoadingResult == EAsyncLoadingResult::Succeeded)
151   Вызывает check(InLoadedPackage)
152   Объявляет — const FString LoadedPackageNameStr = InLoadedPackage->GetName();
153   Записывает в LoadedStringTableId значение *FString::Printf(TEXT("%s.%s"), *LoadedPackageNameStr, *FPackageName::GetLongPackageAssetName(LoadedPackageNameStr))
157 Перебор — for (const FLoadStringTableAssetCallback& LoadedCallback : AsyncLoadingState.LoadedCallbacks)
159   Вызывает check(LoadedCallback)
160   Вызывает LoadedCallback(AsyncLoadingState.RequestedTableId, LoadedStringTableId)
```

<a id="sym-1329968"></a>

## FStringTableEngineBridge::CanFindOrLoadStringTableAssetImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 165 · function

```
bool FStringTableEngineBridge::CanFindOrLoadStringTableAssetImpl()
```

AST · строки 165–168

```
167 Возвращает IsInGameThread() && !IsGarbageCollecting() && !UE::IsSavingPackage()
```

<a id="sym-1329969"></a>

## FStringTableEngineBridge::LoadStringTableAssetImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 170 · function

```
int32 FStringTableEngineBridge::LoadStringTableAssetImpl(const FName InTableId,FLoadStringTableAssetCallback InLoadedCallback)
```

AST · строки 170–254

```
172 Объявляет — const FSoftObjectPath StringTableAssetReference = GetAssetReference(InTableId);
173 Если (StringTableAssetReference.IsValid())
175   Объявляет — UStringTable* StringTableAsset = Cast<UStringTable>(StringTableAssetReference.ResolveObject());
176   Если (StringTableAsset)
179     Если (InLoadedCallback)
181       Вызывает InLoadedCallback(InTableId, StringTableAsset->GetStringTableId())
183     Возвращает INDEX_NONE
187   Если (IsAsyncLoading())
189     Объявляет — const FString StringTableAssetPackageNameStr = StringTableAssetReference.GetLongPackageName();
190     Объявляет — const FName StringTableAssetPackageName = *StringTableAssetPackageNameStr;
193     Объявляет — FScopeLock AsyncLoadingStringTablesLock(&AsyncLoadingStringTablesCS);
196     Если (FAsyncLoadingStringTable* AsyncLoadingState = AsyncLoadingStringTables.Find(StringTableAssetPackageName))
198       Если (InLoadedCallback)
200         Вызывает AsyncLoadingState->LoadedCallbacks.Add(InLoadedCallback)
202       Возвращает AsyncLoadingState->AsyncLoadingId
206     Объявляет — FAsyncLoadingStringTable& NewAsyncLoadingState = AsyncLoadingStringTables.Add(StringTableAssetPackageName);
207     Записывает в NewAsyncLoadingState.RequestedTableId значение InTableId
208     Если (InLoadedCallback)
210       Вызывает NewAsyncLoadingState.LoadedCallbacks.Add(InLoadedCallback)
216     Объявляет — const int32 AsyncLoadingId = LoadPackageAsync(StringTableAssetPackageNameStr, FLoadPackageAsyncDelegate::CreateRaw(this, &FStringTableEngineBridge::HandleStringTableAssetAsyncLoadCompleted));
218     Если (AsyncLoadingId != INDEX_NONE)
221       Объявляет — FScopeLock AsyncLoadingStringTablesLock(&AsyncLoadingStringTablesCS);
222       Если (FAsyncLoadingStringTable* AsyncLoadingState = AsyncLoadingStringTables.Find(StringTableAssetPackageName))
224         Записывает в AsyncLoadingState->AsyncLoadingId значение AsyncLoadingId
226       Возвращает AsyncLoadingId
230     Если (InLoadedCallback)
232       Вызывает InLoadedCallback(InTableId, FName())
234     Возвращает INDEX_NONE
236   Иначе
239     Записывает в StringTableAsset значение Cast<UStringTable>(StringTableAssetReference.TryLoad())
240     Если (InLoadedCallback)
242       Вызывает InLoadedCallback(InTableId, StringTableAsset ? StringTableAsset->GetStringTableId() : FName())
244     Возвращает INDEX_NONE
249 Если (InLoadedCallback)
251   Вызывает InLoadedCallback(InTableId, InTableId)
253 Возвращает INDEX_NONE
```

<a id="sym-1329970"></a>

## FStringTableEngineBridge::FullyLoadStringTableAssetImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 256 · function

```
void FStringTableEngineBridge::FullyLoadStringTableAssetImpl(FName & InOutTableId)
```

AST · строки 256–271

```
258 Объявляет — const FSoftObjectPath StringTableAssetReference = GetAssetReference(InOutTableId);
259 Если (StringTableAssetReference.IsValid())
261   Объявляет — UStringTable* StringTableAsset = Cast<UStringTable>(StringTableAssetReference.ResolveObject());
262   Если (!StringTableAsset || StringTableAsset->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
264     Записывает в StringTableAsset значение Cast<UStringTable>(StringTableAssetReference.TryLoad())
266   Если (StringTableAsset)
268     Записывает в InOutTableId значение StringTableAsset->GetStringTableId()
```

<a id="sym-1329971"></a>

## FStringTableEngineBridge::RedirectStringTableAssetImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 273 · function

```
void FStringTableEngineBridge::RedirectStringTableAssetImpl(FName & InOutTableId)
```

AST · строки 273–284

```
275 Объявляет — const FSoftObjectPath StringTableAssetReference = GetAssetReference(InOutTableId);
276 Если (StringTableAssetReference.IsValid())
278   Объявляет — UStringTable* StringTableAsset = Cast<UStringTable>(StringTableAssetReference.ResolveObject());
279   Если (StringTableAsset)
281     Записывает в InOutTableId значение StringTableAsset->GetStringTableId()
```

<a id="sym-1329972"></a>

## FStringTableEngineBridge::CollectStringTableAssetReferencesImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 286 · function

```
void FStringTableEngineBridge::CollectStringTableAssetReferencesImpl(FName & InOutTableId,FStructuredArchive::FSlot Slot)
```

AST · строки 286–311

```
288 Вызывает check(Slot.GetUnderlyingArchive().IsObjectReferenceCollector())
290 Объявляет — UObject* StringTableAsset = FStringTableRegistry::Get().FindStringTableAsset(InOutTableId);
292 Объявляет — FSoftObjectPath StringTableAssetReference = GetAssetReference(InOutTableId);
293 Если (StringTableAssetReference.IsValid())
295   Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
298   Операция — Record << SA_VALUE(TEXT("Ptr"), StringTableAsset)
301   Операция — Record << SA_VALUE(TEXT("Ref"), StringTableAssetReference)
304   Записывает в InOutTableId значение *StringTableAssetReference.ToString()
306 Иначе
309   Операция — Slot << StringTableAsset
```

<a id="sym-1329973"></a>

## FStringTableEngineBridge::CollectStringTableAssetSearchableNameImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 313 · function

```
void FStringTableEngineBridge::CollectStringTableAssetSearchableNameImpl(const FName InTableId,const FTextKey InKey,const FArchive & Ar)
```

AST · строки 313–325

```
315 Если (Ar.IsSaving() && !InTableId.IsNone() && !InKey.IsEmpty())
317   Если (UStringTable* StringTableAsset = FStringTableRegistry::Get().FindStringTableAsset(InTableId))
320     Объявляет — FNameBuilder KeyStr;
321     Вызывает InKey.ToString(KeyStr)
322     Вызывает Ar.MarkSearchableName(StringTableAsset, FName(KeyStr))
```

<a id="sym-1329974"></a>

## FStringTableEngineBridge::IsStringTableFromAssetImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 327 · function

```
bool FStringTableEngineBridge::IsStringTableFromAssetImpl(const FName InTableId)
```

AST · строки 327–331

```
329 Объявляет — const FSoftObjectPath StringTableAssetReference = GetAssetReference(InTableId);
330 Возвращает StringTableAssetReference.IsValid()
```

<a id="sym-1329975"></a>

## FStringTableEngineBridge::IsStringTableAssetBeingReplacedImpl

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 333 · function

```
bool FStringTableEngineBridge::IsStringTableAssetBeingReplacedImpl(const UStringTable * InStringTableAsset)
```

AST · строки 333–336

```
335 Возвращает InStringTableAsset && InStringTableAsset->HasAnyFlags(RF_NewerVersionExists)
```

<a id="sym-1329976"></a>

## FStringTableEngineBridge::GetAssetReference

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 338 · function

```
FSoftObjectPath FStringTableEngineBridge::GetAssetReference(const FName InTableId)
```

AST · строки 338–358

```
340 Объявляет — const FString StringTableAssetName = InTableId.ToString();
342 Объявляет — FString StringTablePackageName = StringTableAssetName;
344 Объявляет — int32 DotIndex = INDEX_NONE;
345 Если (StringTablePackageName.FindChar(TEXT('.'), DotIndex))
347   Вызывает StringTablePackageName.LeftInline(DotIndex, EAllowShrinking::No)
351 Объявляет — FSoftObjectPath StringTableAssetReference;
352 Если (FPackageName::IsValidLongPackageName(StringTablePackageName, /*bIncludeReadOnlyRoots*/true) && FPackageName::DoesPackageExist(StringTablePackageName))
354   Вызывает StringTableAssetReference.SetPath(StringTableAssetName)
357 Возвращает StringTableAssetReference
```

<a id="sym-1329977"></a>

## FStringTableEngineBridge::AddReferencedObjects

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 361 · function

```
void FStringTableEngineBridge::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 361–366

```
363 Объявляет — FScopeLock KeepAliveStringTablesLock(&KeepAliveStringTablesCS);
364 Вызывает KeepAliveStringTables.RemoveAllSwap([](const TObjectPtr<UStringTable>& InStringTableAsset) { return !InStringTableAsset || InStringTableAsset->HasAnyFlags(RF_MirroredGarbage | RF_NewerVersionExists); })
365 Вызывает Collector.AddReferencedObjects(KeepAliveStringTables)
```

<a id="sym-1329978"></a>

## FStringTableEngineBridge::AddReferencedObjects::__anonbbe3da9c0602

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 364 · function

```
FStringTableEngineBridge::AddReferencedObjects::__anonbbe3da9c0602(const TObjectPtr<UStringTable>& InStringTableAsset)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — []
364 Возвращает !InStringTableAsset || InStringTableAsset->HasAnyFlags(RF_MirroredGarbage | RF_NewerVersionExists)
```

<a id="sym-1329979"></a>

## FStringTableEngineBridge::GetReferencerName

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 368 · function

```
FString FStringTableEngineBridge::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FStringTableEngineBridge". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает TEXT("FStringTableEngineBridge")
```

<a id="sym-1329980"></a>

## UStringTable::UStringTable

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 392 · function

```
UStringTable::UStringTable()
```

AST · строки 392–410

```
393 Инициализирует — : StringTable(FStringTable::NewStringTable()) , StringTableId(*GetPathName())
396 Вызывает StringTable->SetOwnerAsset(this)
397 Вызывает StringTable->IsLoaded(!HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
399 Вызывает StringTable->SetNamespace(GetName())
401 Если (IsAsset() && UE::StringTable::Private::ShouldAutoRegister(GetStringTableId()))
403   Вызывает FStringTableEngineBridge::Get().RegisterForGC(this)
404   Вызывает FStringTableRegistry::Get().RegisterStringTable(GetStringTableId(), StringTable.ToSharedRef())
407 Ветка препроцессора — #if WITH_EDITORONLY_DATA
408   Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback AutomaticRegistrationOfLocalizationGatherer(UStringTable::StaticClass(), &UE::StringTable::Private::GatherAssetForLocalization);
```

<a id="sym-1329981"></a>

## UStringTable::InitializeEngineBridge

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 412 · function

```
void UStringTable::InitializeEngineBridge()
```

Передаёт управление FStringTableEngineBridge::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает FStringTableEngineBridge::Initialize()
```

<a id="sym-1329982"></a>

## UStringTable::FinishDestroy

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 417 · function

```
void UStringTable::FinishDestroy()
```

AST · строки 417–431

```
419 Если (!HasAnyFlags(RF_ClassDefaultObject))
421   Вызывает FStringTableEngineBridge::Get().UnregisterForGC(this)
422   Если (!HasAnyFlags(RF_NewerVersionExists))
424     Вызывает FStringTableRegistry::Get().UnregisterStringTable(GetStringTableId())
428 Вызывает StringTable.Reset()
430 Вызывает Super::FinishDestroy()
```

<a id="sym-1329983"></a>

## UStringTable::Serialize

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 433 · function

```
void UStringTable::Serialize(FArchive & Ar)
```

AST · строки 433–438

```
435 Вызывает Super::Serialize(Ar)
437 Вызывает StringTable->Serialize(Ar)
```

<a id="sym-1329984"></a>

## UStringTable::PostLoad

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 440 · function

```
void UStringTable::PostLoad()
```

AST · строки 440–451

```
442 Вызывает Super::PostLoad()
444 Вызывает StringTable->IsLoaded(true)
446 Если (FSlateApplicationBase::IsInitialized())
449   Вызывает FSlateApplicationBase::Get().InvalidateAllWidgets(false)
```

<a id="sym-1329985"></a>

## UStringTable::Rename

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 453 · function

```
bool UStringTable::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 453–469

```
455 Объявляет — const bool bRenamed = Super::Rename(NewName, NewOuter, Flags);
456 Если (bRenamed)
458   Объявляет — const bool bWasRegistered = FStringTableRegistry::Get().UnregisterStringTable(GetStringTableId());
459   Объявляет — const bool bWasManuallyRegistered = bWasRegistered && !UE::StringTable::Private::ShouldAutoRegister(GetStringTableId());
461   Записывает в StringTableId значение *GetPathName()
463   Если (bWasRegistered && (bWasManuallyRegistered || UE::StringTable::Private::ShouldAutoRegister(GetStringTableId())))
465     Вызывает FStringTableRegistry::Get().RegisterStringTable(GetStringTableId(), StringTable.ToSharedRef())
468 Возвращает bRenamed
```

<a id="sym-1329986"></a>

## UStringTable::OnPluginUnloaded

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 471 · function

```
void UStringTable::OnPluginUnloaded(FStringView PluginName)
```

AST · строки 471–475

```
473 Объявляет — auto PackageNameBasis = WriteToString<256>(TEXT("/"), PluginName, TEXT("/"));
474 Вызывает FStringTableEngineBridge::Get().UnregisterForGCUnderPath(PackageNameBasis)
```

<a id="sym-1329987"></a>

## UStringTable::GetStringTableId

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 477 · function

```
FName UStringTable::GetStringTableId() const
```

AST · строки 477–480

```
479 Возвращает StringTableId
```

<a id="sym-1329988"></a>

## UStringTable::GetStringTable

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 482 · function

```
FStringTableConstRef UStringTable::GetStringTable() const
```

Возвращает результат StringTable.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает StringTable.ToSharedRef()
```

<a id="sym-1329989"></a>

## UStringTable::GetMutableStringTable

Source/Runtime/Engine/Private/Internationalization/StringTable.cpp, строка 487 · function

```
FStringTableRef UStringTable::GetMutableStringTable() const
```

Возвращает результат StringTable.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает StringTable.ToSharedRef()
```

<a id="sym-1329990"></a>

## UInterpCurveEdSetup::PostLoad

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 15 · function

```
void UInterpCurveEdSetup::PostLoad()
```

AST · строки 15–32

```
17 Вызывает Super::PostLoad()
20 Цикл — for(int32 i=0; i<Tabs.Num(); i++)
22   Объявляет — FCurveEdTab& Tab = Tabs[i];
23   Цикл — for(int32 j=Tab.Curves.Num()-1; j>=0; j--)
25     Объявляет — FCurveEdInterface* EdInterface = GetCurveEdInterfacePointer( Tab.Curves[j] );
26     Если (!EdInterface)
28       Вызывает Tab.Curves.RemoveAt(j)
```

<a id="sym-1329991"></a>

## UInterpCurveEdSetup::UInterpCurveEdSetup

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 34 · function

```
UInterpCurveEdSetup::UInterpCurveEdSetup(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–39

```
35 Инициализирует — : Super(ObjectInitializer)
38 Вызывает Tabs.Add(FCurveEdTab(TEXT("Default"), 0.0f, 1.0f, -1.0f, 1.0f))
```

<a id="sym-1329992"></a>

## UInterpCurveEdSetup::GetCurveEdInterfacePointer

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 41 · function

```
FCurveEdInterface * UInterpCurveEdSetup::GetCurveEdInterfacePointer(const FCurveEdEntry & Entry)
```

AST · строки 41–56

```
43 Объявляет — UDistributionFloat* FloatDist = Cast<UDistributionFloat>(Entry.CurveObject);
44 Если (FloatDist)
46   Возвращает FloatDist
49 Объявляет — UDistributionVector* VectorDist = Cast<UDistributionVector>(Entry.CurveObject);
50 Если (VectorDist)
52   Возвращает VectorDist
55 Возвращает NULL
```

<a id="sym-1329993"></a>

## UInterpCurveEdSetup::AddCurveToCurrentTab

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 58 · function

```
bool UInterpCurveEdSetup::AddCurveToCurrentTab(UObject * InCurve,const FString & CurveName,const FColor & CurveColor,FCurveEdEntry ** OutCurveEntry,bool bInColorCurve,bool bInFloatingPointColor,bool bInClamp,float InClampLow,float InClampHigh)
```

AST · строки 58–97

```
63 Объявляет — FCurveEdTab& Tab = Tabs[ActiveTab];
66 Цикл — for( int32 i=0; i<Tab.Curves.Num(); i++ )
68   Объявляет — FCurveEdEntry& Curve = Tab.Curves[i];
69   Если ( Curve.CurveObject == InCurve )
71     Если ( OutCurveEntry )
73       Записывает в *OutCurveEntry значение &Curve
75     Возвращает false
80 Объявляет — FCurveEdEntry* NewCurve = new(Tab.Curves) FCurveEdEntry();
81 Вызывает FMemory::Memzero(NewCurve, sizeof(FCurveEdEntry))
83 Записывает в NewCurve->CurveObject значение InCurve
84 Записывает в NewCurve->CurveName значение CurveName
85 Записывает в NewCurve->CurveColor значение CurveColor
86 Записывает в NewCurve->bColorCurve значение bInColorCurve
87 Записывает в NewCurve->bFloatingPointColorCurve значение bInFloatingPointColor
88 Записывает в NewCurve->bClamp значение bInClamp
89 Записывает в NewCurve->ClampLow значение InClampLow
90 Записывает в NewCurve->ClampHigh значение InClampHigh
92 Если ( OutCurveEntry )
94   Записывает в *OutCurveEntry значение NewCurve
96 Возвращает true
```

<a id="sym-1329994"></a>

## UInterpCurveEdSetup::RemoveCurve

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 99 · function

```
void UInterpCurveEdSetup::RemoveCurve(UObject * InCurve)
```

AST · строки 99–112

```
101 Цикл — for(int32 i=0; i<Tabs.Num(); i++)
103   Объявляет — FCurveEdTab& Tab = Tabs[i];
104   Цикл — for(int32 j=Tab.Curves.Num()-1; j>=0; j--)
106     Если (Tab.Curves[j].CurveObject == InCurve)
108       Вызывает Tab.Curves.RemoveAt(j)
```

<a id="sym-1329995"></a>

## UInterpCurveEdSetup::ReplaceCurve

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 114 · function

```
void UInterpCurveEdSetup::ReplaceCurve(UObject * RemoveCurve,UObject * AddCurve)
```

AST · строки 114–130

```
116 Вызывает check(RemoveCurve)
117 Вызывает check(AddCurve)
119 Цикл — for(int32 i=0; i<Tabs.Num(); i++)
121   Объявляет — FCurveEdTab& Tab = Tabs[i];
122   Цикл — for(int32 j=0; j<Tab.Curves.Num(); j++)
124     Если (Tab.Curves[j].CurveObject == RemoveCurve)
126       Записывает в Tab.Curves[j].CurveObject значение AddCurve
```

<a id="sym-1329996"></a>

## UInterpCurveEdSetup::CreateNewTab

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 133 · function

```
void UInterpCurveEdSetup::CreateNewTab(const FString & InTabName)
```

AST · строки 133–146

```
135 Объявляет — FCurveEdTab Tab;
137 Вызывает FMemory::Memzero(&Tab, sizeof(Tab))
139 Записывает в Tab.TabName значение InTabName
140 Записывает в Tab.ViewStartInput значение 0.0f
141 Записывает в Tab.ViewEndInput значение 1.0f
142 Записывает в Tab.ViewStartOutput значение -1.0
143 Записывает в Tab.ViewEndOutput значение 1.0
145 Вызывает Tabs.Add(Tab)
```

<a id="sym-1329997"></a>

## UInterpCurveEdSetup::RemoveTab

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 149 · function

```
void UInterpCurveEdSetup::RemoveTab(const FString & InTabName)
```

AST · строки 149–160

```
151 Цикл — for (int32 i = 0; i < Tabs.Num(); i++)
153   Объявляет — FCurveEdTab& Tab = Tabs[i];
154   Если (Tab.TabName == InTabName)
156     Вызывает Tabs.RemoveAt(i)
157     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1329998"></a>

## UInterpCurveEdSetup::ShowingCurve

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 162 · function

```
bool UInterpCurveEdSetup::ShowingCurve(UObject * InCurve)
```

AST · строки 162–176

```
164 Цикл — for(int32 i=0; i<Tabs.Num(); i++)
166   Объявляет — FCurveEdTab& Tab = Tabs[i];
168   Цикл — for(int32 j=0; j<Tab.Curves.Num(); j++)
170     Если (Tab.Curves[j].CurveObject == InCurve)
171       Возвращает true
175 Возвращает false
```

<a id="sym-1329999"></a>

## UInterpCurveEdSetup::ChangeCurveColor

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 178 · function

```
void UInterpCurveEdSetup::ChangeCurveColor(UObject * InCurve,const FColor & CurveColor)
```

AST · строки 178–191

```
180 Цикл — for (int32 i=0; i<Tabs.Num(); i++)
182   Объявляет — FCurveEdTab& Tab = Tabs[i];
183   Цикл — for (int32 j=0; j<Tab.Curves.Num(); j++)
185     Если (Tab.Curves[j].CurveObject == InCurve)
187       Записывает в Tab.Curves[j].CurveColor значение CurveColor
```

<a id="sym-1330000"></a>

## UInterpCurveEdSetup::ChangeCurveName

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 193 · function

```
void UInterpCurveEdSetup::ChangeCurveName(UObject * InCurve,const FString & NewCurveName)
```

AST · строки 193–206

```
195 Цикл — for (int32 i=0; i<Tabs.Num(); i++)
197   Объявляет — FCurveEdTab& Tab = Tabs[i];
198   Цикл — for (int32 j=0; j<Tab.Curves.Num(); j++)
200     Если (Tab.Curves[j].CurveObject == InCurve)
202       Записывает в Tab.Curves[j].CurveName значение NewCurveName
```

