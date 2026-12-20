# Записи 407001–408000

[По модулям](README.md) · [Предыдущий том](symbols-0407.md) · [Следующий том](symbols-0409.md)

<a id="sym-407001"></a>

## FUsdLevelSequenceHelperImpl::FindOrAddLayerTimeInfo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5256 · function

```
FUsdLevelSequenceHelperImpl::FLayerTimeInfo & FUsdLevelSequenceHelperImpl::FindOrAddLayerTimeInfo(const UE::FSdfLayer & Layer)
```

Границы Ctags · строки 5256–5267

```
5258 Если (FLayerTimeInfo* LayerTimeInfo = FindLayerTimeInfo(Layer))
5260   Возвращает *LayerTimeInfo
5263 Объявляет — FLayerTimeInfo LayerTimeInfo;
5264 Вызывает UpdateLayerTimeInfoFromLayer(LayerTimeInfo, Layer)
5266 Возвращает LayerTimeInfosByLayerIdentifier.Add(Layer.GetIdentifier(), LayerTimeInfo)
```

<a id="sym-407002"></a>

## FUsdLevelSequenceHelperImpl::FindLayerTimeInfo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5269 · function

```
FUsdLevelSequenceHelperImpl::FLayerTimeInfo * FUsdLevelSequenceHelperImpl::FindLayerTimeInfo(const UE::FSdfLayer & Layer)
```

AST · строки 5269–5273

```
5271 Объявляет — const FString Identifier = Layer.GetIdentifier();
5272 Возвращает LayerTimeInfosByLayerIdentifier.Find(Identifier)
```

<a id="sym-407003"></a>

## FUsdLevelSequenceHelperImpl::UpdateLayerTimeInfoFromLayer

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5275 · function

```
void FUsdLevelSequenceHelperImpl::UpdateLayerTimeInfoFromLayer(FLayerTimeInfo & LayerTimeInfo,const UE::FSdfLayer & Layer)
```

AST · строки 5275–5320

```
5277 Если (!Layer)
5279   Завершает вызов без значения
5282 Записывает в LayerTimeInfo.Identifier значение Layer.GetIdentifier()
5283 Записывает в LayerTimeInfo.FilePath значение Layer.GetRealPath()
5284 Записывает в LayerTimeInfo.StartTimeCode значение Layer.HasStartTimeCode() ? Layer.GetStartTimeCode() : TOptional<double>()
5285 Записывает в LayerTimeInfo.EndTimeCode значение Layer.HasEndTimeCode() ? Layer.GetEndTimeCode() : TOptional<double>()
5287 Если (LayerTimeInfo.StartTimeCode.IsSet() && LayerTimeInfo.EndTimeCode.IsSet() && LayerTimeInfo.EndTimeCode.GetValue() < LayerTimeInfo.StartTimeCode.GetValue())
5290   Вызывает USD_LOG_WARNING( TEXT("Sublayer '%s' has end time code (%f) before start time code (%f)! These values will be automatically swapped"), *Layer.GetIdentifier(), LayerTimeInfo.EndTimeCode.GetValue(), LayerTimeInfo.StartTimeCode.GetValue() )
5297   Объявляет — TOptional<double> Temp = LayerTimeInfo.StartTimeCode;
5298   Записывает в LayerTimeInfo.StartTimeCode значение LayerTimeInfo.EndTimeCode
5299   Записывает в LayerTimeInfo.EndTimeCode значение Temp
5302 Объявляет — const TArray<FString>& SubLayerPaths = Layer.GetSubLayerPaths();
5303 Объявляет — const TArray<UE::FSdfLayerOffset>& SubLayerOffsets = Layer.GetSubLayerOffsets();
5304 Если (SubLayerPaths.Num() != SubLayerOffsets.Num())
5306   Завершает вызов без значения
5309 Вызывает LayerTimeInfo.SublayerIdentifierToOffsets.Empty(SubLayerPaths.Num())
5310 Цикл — for (int32 Index = 0; Index < SubLayerPaths.Num(); ++Index)
5312   Объявляет — const FString& SubLayerPath = SubLayerPaths[Index];
5313   Объявляет — const UE::FSdfLayerOffset& SubLayerOffset = SubLayerOffsets[Index];
5315   Если (UE::FSdfLayer SubLayer = UsdUtils::FindLayerForSubLayerPath(Layer, SubLayerPath))
5317     Вызывает LayerTimeInfo.SublayerIdentifierToOffsets.Add(SubLayer.GetIdentifier(), SubLayerOffset)
```

<a id="sym-407004"></a>

## FUsdLevelSequenceHelperImpl::FindSequenceForIdentifier

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5322 · function

```
ULevelSequence * FUsdLevelSequenceHelperImpl::FindSequenceForIdentifier(const FString & SequenceIdentitifer) const
```

AST · строки 5322–5331

```
5324 Объявляет — ULevelSequence* Sequence = nullptr;
5325 Если (auto* FoundSequence = LevelSequencesByIdentifier.Find(SequenceIdentitifer))
5327   Записывает в Sequence значение *FoundSequence
5330 Возвращает Sequence
```

<a id="sym-407005"></a>

## FUsdLevelSequenceHelperImpl::FUsdLevelSequenceHelperImpl

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5336 · function

```
FUsdLevelSequenceHelperImpl::FUsdLevelSequenceHelperImpl()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5336–5338

```
5337 Пустое тело функции.
```

<a id="sym-407006"></a>

## FUsdLevelSequenceHelperImpl::~FUsdLevelSequenceHelperImpl

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5339 · function

```
FUsdLevelSequenceHelperImpl::~FUsdLevelSequenceHelperImpl()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5339–5341

```
5340 Пустое тело функции.
```

<a id="sym-407007"></a>

## FUsdLevelSequenceHelperImpl::Init

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5343 · function

```
ULevelSequence * FUsdLevelSequenceHelperImpl::Init(const UE::FUsdStage & InUsdStage)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 5343–5346

```
5345 Возвращает nullptr
```

<a id="sym-407008"></a>

## FUsdLevelSequenceHelperImpl::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5347 · function

```
bool FUsdLevelSequenceHelperImpl::Serialize(FArchive & Ar)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5347–5350

```
5349 Возвращает false
```

<a id="sym-407009"></a>

## FUsdLevelSequenceHelperImpl::SetPrimLinkCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5351 · function

```
void FUsdLevelSequenceHelperImpl::SetPrimLinkCache(UUsdPrimLinkCache * PrimLinkCache)
```

Границы Ctags · строки 5351–5351

```
5351 Пустое тело функции.
```

<a id="sym-407010"></a>

## FUsdLevelSequenceHelperImpl::SetBBoxCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5352 · function

```
void FUsdLevelSequenceHelperImpl::SetBBoxCache(TSharedPtr<UE::FUsdGeomBBoxCache> InBBoxCache)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Границы Ctags · строки 5352–5352

```
5352 Пустое тело функции.
```

<a id="sym-407011"></a>

## FUsdLevelSequenceHelperImpl::HasData

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5353 · function

```
bool FUsdLevelSequenceHelperImpl::HasData() const
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5353–5356

```
5355 Возвращает false
```

<a id="sym-407012"></a>

## FUsdLevelSequenceHelperImpl::Clear

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5357 · function

```
void FUsdLevelSequenceHelperImpl::Clear()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Границы Ctags · строки 5357–5357

```
5357 Пустое тело функции.
```

<a id="sym-407013"></a>

## FUsdLevelSequenceHelperImpl::CreateLocalLayersSequences

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5359 · function

```
void FUsdLevelSequenceHelperImpl::CreateLocalLayersSequences()
```

AST · строки 5359–5361

```
5360 Пустое тело функции.
```

<a id="sym-407014"></a>

## FUsdLevelSequenceHelperImpl::BindToUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5363 · function

```
void FUsdLevelSequenceHelperImpl::BindToUsdStageActor(AUsdStageActor * InStageActor)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5363–5365

```
5364 Пустое тело функции.
```

<a id="sym-407015"></a>

## FUsdLevelSequenceHelperImpl::UnbindFromUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5366 · function

```
void FUsdLevelSequenceHelperImpl::UnbindFromUsdStageActor()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5366–5368

```
5367 Пустое тело функции.
```

<a id="sym-407016"></a>

## FUsdLevelSequenceHelperImpl::GetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5369 · function

```
EUsdRootMotionHandling FUsdLevelSequenceHelperImpl::GetRootMotionHandling() const
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5369–5372

```
5371 Возвращает EUsdRootMotionHandling::NoAdditionalRootMotion
```

<a id="sym-407017"></a>

## FUsdLevelSequenceHelperImpl::SetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5373 · function

```
void FUsdLevelSequenceHelperImpl::SetRootMotionHandling(EUsdRootMotionHandling NewValue)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Границы Ctags · строки 5373–5373

```
5373 Пустое тело функции.
```

<a id="sym-407018"></a>

## FUsdLevelSequenceHelperImpl::OnStageActorRenamed

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5374 · function

```
void FUsdLevelSequenceHelperImpl::OnStageActorRenamed()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

Границы Ctags · строки 5374–5374

```
5374 Пустое тело функции.
```

<a id="sym-407019"></a>

## FUsdLevelSequenceHelperImpl::AddPrim

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5376 · function

```
void FUsdLevelSequenceHelperImpl::AddPrim(UUsdPrimTwin & PrimTwin,bool bForceVisibilityTracks,TOptional<bool> HasAnimatedBounds)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5376–5378

```
5377 Пустое тело функции.
```

<a id="sym-407020"></a>

## FUsdLevelSequenceHelperImpl::RemovePrim

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5379 · function

```
void FUsdLevelSequenceHelperImpl::RemovePrim(const UUsdPrimTwin & PrimTwin)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5379–5381

```
5380 Пустое тело функции.
```

<a id="sym-407021"></a>

## FUsdLevelSequenceHelperImpl::UpdateControlRigTracks

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5383 · function

```
void FUsdLevelSequenceHelperImpl::UpdateControlRigTracks(UUsdPrimTwin & PrimTwin)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5383–5385

```
5384 Пустое тело функции.
```

<a id="sym-407022"></a>

## FUsdLevelSequenceHelperImpl::StartMonitoringChanges

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5387 · function

```
void FUsdLevelSequenceHelperImpl::StartMonitoringChanges()
```

AST · строки 5387–5389

```
5388 Пустое тело функции.
```

<a id="sym-407023"></a>

## FUsdLevelSequenceHelperImpl::StopMonitoringChanges

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5390 · function

```
void FUsdLevelSequenceHelperImpl::StopMonitoringChanges()
```

AST · строки 5390–5392

```
5391 Пустое тело функции.
```

<a id="sym-407024"></a>

## FUsdLevelSequenceHelperImpl::BlockMonitoringChangesForThisTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5393 · function

```
void FUsdLevelSequenceHelperImpl::BlockMonitoringChangesForThisTransaction()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_USD_SDK → #else
```

AST · строки 5393–5395

```
5394 Пустое тело функции.
```

<a id="sym-407025"></a>

## FUsdLevelSequenceHelperImpl::GetMainLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5397 · function

```
ULevelSequence * FUsdLevelSequenceHelperImpl::GetMainLevelSequence() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 5397–5400

```
5399 Возвращает nullptr
```

<a id="sym-407026"></a>

## FUsdLevelSequenceHelperImpl::GetSubSequences

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5401 · function

```
TArray<ULevelSequence * > FUsdLevelSequenceHelperImpl::GetSubSequences() const
```

AST · строки 5401–5404

```
5403 Возвращает {}
```

<a id="sym-407027"></a>

## FUsdLevelSequenceHelper::FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5408 · function

```
FUsdLevelSequenceHelper::FUsdLevelSequenceHelper()
```

AST · строки 5408–5411

```
5410 Записывает в UsdSequencerImpl значение MakeUnique<FUsdLevelSequenceHelperImpl>()
```

<a id="sym-407028"></a>

## FUsdLevelSequenceHelper::~FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5413 · prototype

```
FUsdLevelSequenceHelper::~FUsdLevelSequenceHelper()
```

Явное объявление · строки 5413–5413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-407029"></a>

## FUsdLevelSequenceHelper::FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5415 · function

```
FUsdLevelSequenceHelper::FUsdLevelSequenceHelper(const FUsdLevelSequenceHelper & Other)
```

AST · строки 5415–5418

```
5416 Инициализирует — : FUsdLevelSequenceHelper()
5417 Пустое тело функции.
```

<a id="sym-407030"></a>

## FUsdLevelSequenceHelper::operator =

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5420 · function

```
FUsdLevelSequenceHelper & FUsdLevelSequenceHelper::operator =(const FUsdLevelSequenceHelper & Other)
```

Границы Ctags · строки 5420–5425

```
5423 Записывает в UsdSequencerImpl значение MakeUnique<FUsdLevelSequenceHelperImpl>()
5424 Возвращает *this
```

<a id="sym-407031"></a>

## FUsdLevelSequenceHelper::FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5427 · prototype

```
FUsdLevelSequenceHelper::FUsdLevelSequenceHelper(FUsdLevelSequenceHelper && Other)
```

Явное объявление · строки 5427–5427

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-407032"></a>

## FUsdLevelSequenceHelper::operator =

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5428 · prototype

```
FUsdLevelSequenceHelper & FUsdLevelSequenceHelper::operator =(FUsdLevelSequenceHelper && Other)
```

Явное объявление · строки 5428–5428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-407033"></a>

## FUsdLevelSequenceHelper::Init

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5430 · function

```
ULevelSequence * FUsdLevelSequenceHelper::Init(const UE::FUsdStage & UsdStage)
```

AST · строки 5430–5440

```
5432 Если (UsdSequencerImpl.IsValid())
5434   Возвращает UsdSequencerImpl->Init(UsdStage)
5436 Иначе
5438   Возвращает nullptr
```

<a id="sym-407034"></a>

## FUsdLevelSequenceHelper::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5442 · function

```
bool FUsdLevelSequenceHelper::Serialize(FArchive & Ar)
```

AST · строки 5442–5450

```
5444 Если (UsdSequencerImpl.IsValid())
5446   Возвращает UsdSequencerImpl->Serialize(Ar)
5449 Возвращает false
```

<a id="sym-407035"></a>

## FUsdLevelSequenceHelper::OnStageActorRenamed

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5452 · function

```
void FUsdLevelSequenceHelper::OnStageActorRenamed()
```

AST · строки 5452–5458

```
5454 Если (UsdSequencerImpl.IsValid())
5456   Вызывает UsdSequencerImpl->OnStageActorRenamed()
```

<a id="sym-407036"></a>

## FUsdLevelSequenceHelper::SetPrimLinkCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5460 · function

```
void FUsdLevelSequenceHelper::SetPrimLinkCache(UUsdPrimLinkCache * PrimLinkCache)
```

AST · строки 5460–5466

```
5462 Если (UsdSequencerImpl.IsValid())
5464   Вызывает UsdSequencerImpl->SetPrimLinkCache(PrimLinkCache)
```

<a id="sym-407037"></a>

## FUsdLevelSequenceHelper::SetBBoxCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5468 · function

```
void FUsdLevelSequenceHelper::SetBBoxCache(TSharedPtr<UE::FUsdGeomBBoxCache> InBBoxCache)
```

AST · строки 5468–5474

```
5470 Если (UsdSequencerImpl.IsValid())
5472   Вызывает UsdSequencerImpl->SetBBoxCache(InBBoxCache)
```

<a id="sym-407038"></a>

## FUsdLevelSequenceHelper::HasData

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5476 · function

```
bool FUsdLevelSequenceHelper::HasData() const
```

AST · строки 5476–5484

```
5478 Если (UsdSequencerImpl.IsValid())
5480   Возвращает UsdSequencerImpl->HasData()
5483 Возвращает false
```

<a id="sym-407039"></a>

## FUsdLevelSequenceHelper::Clear

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5486 · function

```
void FUsdLevelSequenceHelper::Clear()
```

AST · строки 5486–5492

```
5488 Если (UsdSequencerImpl.IsValid())
5490   Вызывает UsdSequencerImpl->Clear()
```

<a id="sym-407040"></a>

## FUsdLevelSequenceHelper::BindToUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5494 · function

```
void FUsdLevelSequenceHelper::BindToUsdStageActor(AUsdStageActor * StageActor)
```

AST · строки 5494–5500

```
5496 Если (UsdSequencerImpl.IsValid())
5498   Вызывает UsdSequencerImpl->BindToUsdStageActor(StageActor)
```

<a id="sym-407041"></a>

## FUsdLevelSequenceHelper::UnbindFromUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5502 · function

```
void FUsdLevelSequenceHelper::UnbindFromUsdStageActor()
```

AST · строки 5502–5508

```
5504 Если (UsdSequencerImpl.IsValid())
5506   Вызывает UsdSequencerImpl->UnbindFromUsdStageActor()
```

<a id="sym-407042"></a>

## FUsdLevelSequenceHelper::GetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5510 · function

```
EUsdRootMotionHandling FUsdLevelSequenceHelper::GetRootMotionHandling() const
```

AST · строки 5510–5518

```
5512 Если (UsdSequencerImpl.IsValid())
5514   Возвращает UsdSequencerImpl->GetRootMotionHandling()
5517 Возвращает EUsdRootMotionHandling::NoAdditionalRootMotion
```

<a id="sym-407043"></a>

## FUsdLevelSequenceHelper::SetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5520 · function

```
void FUsdLevelSequenceHelper::SetRootMotionHandling(EUsdRootMotionHandling NewValue)
```

AST · строки 5520–5526

```
5522 Если (UsdSequencerImpl.IsValid())
5524   Возвращает UsdSequencerImpl->SetRootMotionHandling(NewValue)
```

<a id="sym-407044"></a>

## FUsdLevelSequenceHelper::AddPrim

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5528 · function

```
void FUsdLevelSequenceHelper::AddPrim(UUsdPrimTwin & PrimTwin,bool bForceVisibilityTracks,TOptional<bool> HasAnimatedBounds)
```

AST · строки 5528–5534

```
5530 Если (UsdSequencerImpl.IsValid())
5532   Вызывает UsdSequencerImpl->AddPrim(PrimTwin, bForceVisibilityTracks, HasAnimatedBounds)
```

<a id="sym-407045"></a>

## FUsdLevelSequenceHelper::RemovePrim

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5536 · function

```
void FUsdLevelSequenceHelper::RemovePrim(const UUsdPrimTwin & PrimTwin)
```

AST · строки 5536–5542

```
5538 Если (UsdSequencerImpl.IsValid())
5540   Вызывает UsdSequencerImpl->RemovePrim(PrimTwin)
```

<a id="sym-407046"></a>

## FUsdLevelSequenceHelper::UpdateControlRigTracks

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5544 · function

```
void FUsdLevelSequenceHelper::UpdateControlRigTracks(UUsdPrimTwin & PrimTwin)
```

AST · строки 5544–5550

```
5546 Если (UsdSequencerImpl.IsValid())
5548   Вызывает UsdSequencerImpl->UpdateControlRigTracks(PrimTwin)
```

<a id="sym-407047"></a>

## FUsdLevelSequenceHelper::StartMonitoringChanges

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5552 · function

```
void FUsdLevelSequenceHelper::StartMonitoringChanges()
```

AST · строки 5552–5558

```
5554 Если (UsdSequencerImpl.IsValid())
5556   Вызывает UsdSequencerImpl->StartMonitoringChanges()
```

<a id="sym-407048"></a>

## FUsdLevelSequenceHelper::StopMonitoringChanges

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5560 · function

```
void FUsdLevelSequenceHelper::StopMonitoringChanges()
```

AST · строки 5560–5566

```
5562 Если (UsdSequencerImpl.IsValid())
5564   Вызывает UsdSequencerImpl->StopMonitoringChanges()
```

<a id="sym-407049"></a>

## FUsdLevelSequenceHelper::BlockMonitoringChangesForThisTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5568 · function

```
void FUsdLevelSequenceHelper::BlockMonitoringChangesForThisTransaction()
```

AST · строки 5568–5574

```
5570 Если (UsdSequencerImpl.IsValid())
5572   Вызывает UsdSequencerImpl->BlockMonitoringChangesForThisTransaction()
```

<a id="sym-407050"></a>

## FUsdLevelSequenceHelper::GetMainLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5576 · function

```
ULevelSequence * FUsdLevelSequenceHelper::GetMainLevelSequence() const
```

AST · строки 5576–5586

```
5578 Если (UsdSequencerImpl.IsValid())
5580   Возвращает UsdSequencerImpl->GetMainLevelSequence()
5582 Иначе
5584   Возвращает nullptr
```

<a id="sym-407051"></a>

## FUsdLevelSequenceHelper::GetSubSequences

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5588 · function

```
TArray<ULevelSequence * > FUsdLevelSequenceHelper::GetSubSequences() const
```

AST · строки 5588–5598

```
5590 Если (UsdSequencerImpl.IsValid())
5592   Возвращает UsdSequencerImpl->GetSubSequences()
5594 Иначе
5596   Возвращает {}
```

<a id="sym-407052"></a>

## FUsdLevelSequenceHelper::GetOnSkelAnimationBaked

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5600 · function

```
FUsdLevelSequenceHelper::FOnSkelAnimationBaked & FUsdLevelSequenceHelper::GetOnSkelAnimationBaked()
```

Границы Ctags с фрагментами · строки 5600–5613

```
5602 Ветка препроцессора — #if USE_USD_SDK
5603   Если (UsdSequencerImpl.IsValid())
5605     Возвращает UsdSequencerImpl->GetOnSkelAnimationBaked()
5607   Фрагмент с неоднозначным синтаксисом — else
5610 Объявляет — static FOnSkelAnimationBaked DefaultHandler;
5611 Возвращает DefaultHandler
```

<a id="sym-407053"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5615 · function

```
FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction(FUsdLevelSequenceHelper & InHelper)
```

AST · строки 5615–5618

```
5616 Инициализирует — : FScopedBlockMonitoringChangesForTransaction(*InHelper.UsdSequencerImpl.Get())
5617 Пустое тело функции.
```

<a id="sym-407054"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5620 · function

```
FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction(FUsdLevelSequenceHelperImpl & InHelperImpl)
```

AST · строки 5620–5637

```
5621 Инициализирует — : HelperImpl(InHelperImpl)
5625 Если (GUndo)
5627   Вызывает HelperImpl.BlockMonitoringChangesForThisTransaction()
5632 Иначе
5634   Записывает в bStoppedMonitoringChanges значение true
5635   Вызывает HelperImpl.StopMonitoringChanges()
```

<a id="sym-407055"></a>

## FScopedBlockMonitoringChangesForTransaction::~FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLevelSequenceHelper.cpp, строка 5639 · function

```
FScopedBlockMonitoringChangesForTransaction::~FScopedBlockMonitoringChangesForTransaction()
```

AST · строки 5639–5645

```
5641 Если (bStoppedMonitoringChanges)
5643   Вызывает HelperImpl.StartMonitoringChanges()
```

<a id="sym-407056"></a>

## UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 25 · function

```
UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_BEGIN_ARGS(SUsdPrimLocatorEditorUI)
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-407057"></a>

## UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_END_ARGS

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 28 · function

```
UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_END_ARGS()
```

Границы Ctags · строки 28–90

```
32 Записывает в WeakHandle значение InHandle
35 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(8.0f, 4.0f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("PrimPathLabel", "Prim path:")) ] +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SEditableTextBox) .MinDesiredWidth(300.0f) .Text_Lambda([this]() -> FText { if (TSharedPtr<IFragmentEditorHandle> Handle = WeakHandle.Pin()) { const FUniversalObjectLocatorFragment& Fragment = Handle->GetFragment(); if (const FUsdPrimLocatorFragment* CastFragment = Fragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType)) { return FText::FromString(CastFragment->PrimPath); } } return FText::GetEmpty(); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType) { if (TSharedPtr<IFragmentEditorHandle> Handle = WeakHandle.Pin()) { const FUniversalObjectLocatorFragment& OldFragment = Handle->GetFragment(); const FUsdPrimLocatorFragment* OldCastFragment = OldFragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType); if (!OldCastFragment) { return; } FUniversalObjectLocatorFragment NewFragment{FUsdPrimLocatorFragment::FragmentType}; FUsdPrimLocatorFragment* NewCastFragment = NewFragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType); NewCastFragment->PrimPath = NewText.ToString(); NewCastFragment->bPreferComponent = OldCastFragment->bPreferComponent; Handle->SetValue(NewFragment); } }) ] ]
```

<a id="sym-407058"></a>

## UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_END_ARGS::__anonbb5ed8fb0102

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 54 · function

```
FText UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_END_ARGS::__anonbb5ed8fb0102()
```

Лямбда AST · строки 54–65

```
53 Захват лямбды — [this]
55 Если (TSharedPtr<IFragmentEditorHandle> Handle = WeakHandle.Pin())
57   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Handle->GetFragment();
58   Если (const FUsdPrimLocatorFragment* CastFragment = Fragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType))
60     Возвращает FText::FromString(CastFragment->PrimPath)
64 Возвращает FText::GetEmpty()
```

<a id="sym-407059"></a>

## UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_END_ARGS::__anonbb5ed8fb0202

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 68 · function

```
UE::UniversalObjectLocator::SUsdPrimLocatorEditorUI::SLATE_END_ARGS::__anonbb5ed8fb0202(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 68–86

```
67 Захват лямбды — [this]
69 Если (TSharedPtr<IFragmentEditorHandle> Handle = WeakHandle.Pin())
71   Объявляет — const FUniversalObjectLocatorFragment& OldFragment = Handle->GetFragment();
72   Объявляет — const FUsdPrimLocatorFragment* OldCastFragment = OldFragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType);
73   Если (!OldCastFragment)
75     Завершает вызов без значения
78   Объявляет — FUniversalObjectLocatorFragment NewFragment{FUsdPrimLocatorFragment::FragmentType};
79   Объявляет — FUsdPrimLocatorFragment* NewCastFragment = NewFragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType);
81   Записывает в NewCastFragment->PrimPath значение NewText.ToString()
82   Записывает в NewCastFragment->bPreferComponent значение OldCastFragment->bPreferComponent
84   Вызывает Handle->SetValue(NewFragment)
```

<a id="sym-407060"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetLocatorFragmentEditorType

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 95 · function

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetLocatorFragmentEditorType() const
```

AST · строки 95–98

```
97 Возвращает ELocatorFragmentEditorType::Relative
```

<a id="sym-407061"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsAllowedInContext

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 100 · function

```
bool UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsAllowedInContext(FName InContextName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-407062"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsDragSupported

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 107 · function

```
bool UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 107–111

```
109 Объявляет — UObject* Result = ResolveDragOperation(DragOperation, Context);
110 Возвращает Result != nullptr
```

<a id="sym-407063"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveDragOperation

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 113 · function

```
UObject * UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

AST · строки 113–139

```
115 Объявляет — TSharedPtr<FActorDragDropOp> ActorDrag;
117 Если (DragOperation->IsOfType<FSceneOutlinerDragDropOp>())
119   Объявляет — FSceneOutlinerDragDropOp* SceneOutlinerOp = static_cast<FSceneOutlinerDragDropOp*>(DragOperation.Get());
120   Записывает в ActorDrag значение SceneOutlinerOp->GetSubOp<FActorDragDropOp>()
122 Иначе
122   Если (DragOperation->IsOfType<FActorDragDropOp>())
124     Записывает в ActorDrag значение StaticCastSharedPtr<FActorDragDropOp>(DragOperation)
127 Если (ActorDrag)
129   Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : ActorDrag->Actors)
131     Если (AActor* Actor = WeakActor.Get())
133       Возвращает FUsdPrimLocatorFragment::GetAttachParentStageActor(Actor)
138 Возвращает nullptr
```

<a id="sym-407064"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeEditUI

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 141 · function

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

Возвращает результат SNew с аргументами SUsdPrimLocatorEditorUI, InParameters.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает SNew(SUsdPrimLocatorEditorUI, InParameters.Handle)
```

<a id="sym-407065"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayText

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 146 · function

```
FText UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 146–159

```
148 Если (InFragment != nullptr)
150   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FUsdPrimLocatorFragment::FragmentType)
152   Если (const FUsdPrimLocatorFragment* CastFragment = InFragment->GetPayloadAs(FUsdPrimLocatorFragment::FragmentType))
154     Возвращает FText::FromString(FPaths::GetBaseFilename(CastFragment->PrimPath))
158 Возвращает LOCTEXT("UsdPrimLocatorEditorDisplayText", "USD Prim")
```

<a id="sym-407066"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayTooltip

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 161 · function

```
FText UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 161–174

```
163 Если (InFragment != nullptr)
165   Вызывает ensure(InFragment->GetFragmentTypeHandle() == FUsdPrimLocatorFragment::FragmentType)
167   Если (const FUsdPrimLocatorFragment* CastFragment = InFragment->GetPayloadAs(FUsdPrimLocatorFragment::FragmentType))
169     Возвращает FText::Format(LOCTEXT("UsdPrimLocatorEditorTooltip", "A path to prim '{0}'"), FText::FromString(CastFragment->PrimPath))
173 Возвращает LOCTEXT("UsdPrimLocatorEditorTooltipInvalid", "A path to a prim on a USD stage")
```

<a id="sym-407067"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayIcon

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 176 · function

```
FSlateIcon UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

AST · строки 176–179

```
178 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.USDStage")
```

<a id="sym-407068"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveClass

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 181 · function

```
UClass * UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

AST · строки 181–197

```
183 Если (UClass* Class = ILocatorFragmentEditor::ResolveClass(InFragment, InContext))
185   Возвращает Class
188 Если (const FUsdPrimLocatorFragment* CastFragment = InFragment.GetPayloadAs(FUsdPrimLocatorFragment::FragmentType))
190   Если (!CastFragment->bPreferComponent)
192     Возвращает AActor::StaticClass()
196 Возвращает USceneComponent::StaticClass()
```

<a id="sym-407069"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeDefaultLocatorFragment

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.cpp, строка 199 · function

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeDefaultLocatorFragment() const
```

AST · строки 199–203

```
201 Объявляет — FUniversalObjectLocatorFragment NewFragment(FUsdPrimLocatorFragment::FragmentType);
202 Возвращает NewFragment
```

<a id="sym-407070"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetLocatorFragmentEditorType

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 16 · prototype

```
ELocatorFragmentEditorType UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetLocatorFragmentEditorType() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407060)

Комментарий исходника

```
Begin ILocatorFragmentEditor interface
```

<a id="sym-407071"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsAllowedInContext

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 17 · prototype

```
bool UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsAllowedInContext(FName InContextName) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407061)

<a id="sym-407072"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsDragSupported

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 18 · prototype

```
bool UE::UniversalObjectLocator::FUsdPrimLocatorEditor::IsDragSupported(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407062)

<a id="sym-407073"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveDragOperation

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 19 · prototype

```
UObject * UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveDragOperation(TSharedPtr<FDragDropOperation> DragOperation,UObject * Context) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407063)

<a id="sym-407074"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeEditUI

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 20 · prototype

```
TSharedPtr<SWidget> UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeEditUI(const FEditUIParameters & InParameters)
```

[Разбор связанной реализации](symbols-0408.md#sym-407064)

<a id="sym-407075"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayText

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 21 · prototype

```
FText UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayText(const FUniversalObjectLocatorFragment * InFragment) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407065)

<a id="sym-407076"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayTooltip

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 22 · prototype

```
FText UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayTooltip(const FUniversalObjectLocatorFragment * InFragment) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407066)

<a id="sym-407077"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayIcon

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 23 · prototype

```
FSlateIcon UE::UniversalObjectLocator::FUsdPrimLocatorEditor::GetDisplayIcon(const FUniversalObjectLocatorFragment * InFragment) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407067)

<a id="sym-407078"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveClass

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 24 · prototype

```
UClass * UE::UniversalObjectLocator::FUsdPrimLocatorEditor::ResolveClass(const FUniversalObjectLocatorFragment & InFragment,UObject * InContext) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407068)

<a id="sym-407079"></a>

## UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeDefaultLocatorFragment

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorEditors.h, строка 25 · prototype

```
FUniversalObjectLocatorFragment UE::UniversalObjectLocator::FUsdPrimLocatorEditor::MakeDefaultLocatorFragment() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407069)

<a id="sym-407080"></a>

## FUsdPrimLocatorFragment::Resolve

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 22 · function

```
UE::UniversalObjectLocator::FResolveResult FUsdPrimLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 22–49

```
24 Объявляет — using namespace UE::UniversalObjectLocator;
26 Объявляет — UObject* Result = nullptr;
28 Если (AUsdStageActor* StageActorContext = Cast<AUsdStageActor>(Params.Context))
30   Записывает в Result значение StageActorContext->GetGeneratedComponent(PrimPath)
33   Если (!bPreferComponent)
35     Если (USceneComponent* Component = Cast<USceneComponent>(Result))
37       Если (AActor* OwnerActor = Component->GetOwner())
39         Если (Component == OwnerActor->GetRootComponent())
41           Записывает в Result значение OwnerActor
48 Возвращает FResolveResultData(Result)
```

<a id="sym-407081"></a>

## FUsdPrimLocatorFragment::ToString

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 51 · function

```
void FUsdPrimLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

AST · строки 51–58

```
53 Если (!bPreferComponent)
55   Вызывает OutStringBuilder.Append(UE::USDLocatorFragments::Private::ActorLocatorPrefix)
57 Вызывает OutStringBuilder.Append(PrimPath)
```

<a id="sym-407082"></a>

## FUsdPrimLocatorFragment::TryParseString

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 60 · function

```
UE::UniversalObjectLocator::FParseStringResult FUsdPrimLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 60–76

```
65 Объявляет — using namespace UE::USDLocatorFragments::Private;
67 Записывает в bPreferComponent значение true
68 Если (InString.StartsWith(ActorLocatorPrefix))
70   Записывает в bPreferComponent значение false
71   Вызывает InString.RemovePrefix(ActorLocatorPrefix.Len())
74 Записывает в PrimPath значение InString
75 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-407083"></a>

## FUsdPrimLocatorFragment::Initialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 78 · function

```
UE::UniversalObjectLocator::FInitializeResult FUsdPrimLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 78–99

```
80 Объявляет — using namespace UE::UniversalObjectLocator;
81 Объявляет — using namespace UE::USDLocatorFragments::Private;
83 Объявляет — const UObject* Object = InParams.Object;
84 Объявляет — const AUsdStageActor* StageActor = GetAttachParentStageActor(Object);
86 Если (StageActor)
88   Объявляет — FString FoundPrimPath = StageActor->GetSourcePrimPath(Object);
89   Если (FoundPrimPath.IsEmpty())
91     Возвращает FInitializeResult::Failure()
94   Записывает в PrimPath значение FoundPrimPath
95   Записывает в bPreferComponent значение Object->IsA<USceneComponent>()
98 Возвращает FInitializeResult::Relative(StageActor)
```

<a id="sym-407084"></a>

## FUsdPrimLocatorFragment::ComputePriority

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 101 · function

```
uint32 FUsdPrimLocatorFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 101–118

```
103 Объявляет — using namespace UE::USDLocatorFragments::Private;
106 Если (!ObjectToReference->HasAnyFlags(RF_Transient))
108   Возвращает 0
112 Если (GetAttachParentStageActor(ObjectToReference))
114   Возвращает 3000
117 Возвращает 0
```

<a id="sym-407085"></a>

## FUsdPrimLocatorFragment::GetAttachParentStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 120 · function

```
const AUsdStageActor * FUsdPrimLocatorFragment::GetAttachParentStageActor(const UObject * Object)
```

AST · строки 120–142

```
122 Объявляет — const AActor* Actor = Cast<const AActor>(Object);
123 Если (!Actor)
125   Если (const USceneComponent* Component = Cast<const USceneComponent>(Object))
127     Записывает в Actor значение Component->GetOwner()
131 Цикл с условием — while (Actor)
133   Если (const AUsdStageActor* StageActor = Cast<AUsdStageActor>(Actor))
135     Возвращает StageActor
138   Записывает в Actor значение Actor->GetAttachParentActor()
141 Возвращает nullptr
```

<a id="sym-407086"></a>

## FUsdPrimLocatorFragment::GetAttachParentStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDLocatorFragments.cpp, строка 144 · function

```
AUsdStageActor * FUsdPrimLocatorFragment::GetAttachParentStageActor(UObject * Object)
```

AST · строки 144–147

```
146 Возвращает const_cast<AUsdStageActor*>(GetAttachParentStageActor(const_cast<const UObject*>(Object)))
```

<a id="sym-407087"></a>

## UUsdPrimLinkCache::UUsdPrimLinkCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimLinkCacheObject.cpp, строка 9 · function

```
UUsdPrimLinkCache::UUsdPrimLinkCache()
```

AST · строки 9–12

```
11 Записывает в Impl значение MakePimpl<FUsdPrimLinkCache>()
```

<a id="sym-407088"></a>

## UUsdPrimLinkCache::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimLinkCacheObject.cpp, строка 14 · function

```
void UUsdPrimLinkCache::Serialize(FArchive & Ar)
```

AST · строки 14–22

```
16 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUsdPrimLinkCache::Serialize)
18 Если (FUsdPrimLinkCache* ImplPtr = Impl.Get())
20   Вызывает ImplPtr->Serialize(Ar)
```

<a id="sym-407089"></a>

## UUsdPrimLinkCache::GetInner

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimLinkCacheObject.cpp, строка 24 · function

```
FUsdPrimLinkCache & UUsdPrimLinkCache::GetInner()
```

Границы Ctags · строки 24–27

```
26 Возвращает *Impl
```

<a id="sym-407090"></a>

## UUsdPrimLinkCache::GetInner

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimLinkCacheObject.cpp, строка 29 · function

```
const FUsdPrimLinkCache & UUsdPrimLinkCache::GetInner() const
```

Границы Ctags · строки 29–32

```
31 Возвращает *Impl
```

<a id="sym-407091"></a>

## UUsdPrimTwin::AddChild

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 14 · function

```
UUsdPrimTwin & UUsdPrimTwin::AddChild(const FString & InPrimPath)
```

Границы Ctags · строки 14–35

```
16 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUsdPrimTwin::AddChild)
18 Объявляет — FScopedUnrealAllocs UnrealAllocs;
20 Объявляет — FString Dummy;
21 Объявляет — FString ChildPrimName;
22 Вызывает InPrimPath.Split(TEXT("/"), &Dummy, &ChildPrimName, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
24 Вызывает Modify()
26 Объявляет — TObjectPtr<UUsdPrimTwin>& ChildPrim = Children.Add(UsdUtils::AddHashToPrimPath(ChildPrimName));
29 Записывает в ChildPrim значение NewObject<UUsdPrimTwin>(this, NAME_None, GetFlags() | RF_Public)
30 Записывает в ChildPrim->PrimPath значение InPrimPath
32 Записывает в ChildPrim->Parent значение this
34 Возвращает *ChildPrim
```

<a id="sym-407092"></a>

## UUsdPrimTwin::RemoveChild

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 37 · function

```
void UUsdPrimTwin::RemoveChild(const TCHAR * InPrimPath)
```

AST · строки 37–52

```
39 Объявляет — FScopedUnrealAllocs UnrealAllocs;
41 Вызывает Modify()
43 Цикл — for (TMap<FString, TObjectPtr<UUsdPrimTwin>>::TIterator ChildIt = Children.CreateIterator(); ChildIt; ++ChildIt)
45   Если (ChildIt->Value->PrimPath == InPrimPath)
47     Вызывает ChildIt->Value->Parent.Reset()
48     Вызывает ChildIt.RemoveCurrent()
49     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-407093"></a>

## UUsdPrimTwin::Clear

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 54 · function

```
void UUsdPrimTwin::Clear()
```

AST · строки 54–132

```
56 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUsdPrimTwin::Clear)
58 Объявляет — FScopedUnrealAllocs UnrealAllocs;
60 Вызывает Modify()
62 Перебор — for (const TPair<FString, TObjectPtr<UUsdPrimTwin>>& Pair : Children)
66   Если (Pair.Value)
68     Вызывает Pair.Value->Clear()
71 Вызывает Children.Empty()
73 Если (!PrimPath.IsEmpty())
75   Вызывает OnDestroyed.Broadcast(*this)
78 Объявляет — AActor* ActorToDestroy = nullptr;
79 Если (SceneComponent.IsValid() && SceneComponent->GetOwner()->GetRootComponent() == SceneComponent.Get())
81   Записывает в ActorToDestroy значение SceneComponent->GetOwner()
84 Если (ActorToDestroy && !ActorToDestroy->IsA<AUsdStageActor>() && !ActorToDestroy->IsActorBeingDestroyed() && ActorToDestroy->GetWorld())
89   Объявляет — TArray<USceneComponent*> ChildComponents;
90   Вызывает ActorToDestroy->GetComponents(ChildComponents)
91   Перебор — for (USceneComponent* Component : ChildComponents)
93     Вызывает Component->Modify()
96   Вызывает ActorToDestroy->Modify()
97   Вызывает ActorToDestroy->GetWorld()->DestroyActor(ActorToDestroy)
99 Иначе
99   Если (SceneComponent.IsValid() && !SceneComponent->IsBeingDestroyed())
103     Если (USceneComponent* AttachParent = SceneComponent->GetAttachParent())
105       Вызывает AttachParent->Modify()
107     Перебор — for (USceneComponent* AttachChild : SceneComponent->GetAttachChildren())
109       Вызывает AttachChild->Modify()
114     Если (SceneComponent->ComponentTags.Contains(UnrealIdentifiers::PointInstancerTag))
117       Объявляет — TArray<TObjectPtr<USceneComponent>> AttachChildren = SceneComponent->GetAttachChildren();
118       Перебор — for (USceneComponent* AttachChild : AttachChildren)
120         Если (UInstancedStaticMeshComponent* ISM = Cast<UInstancedStaticMeshComponent>(AttachChild))
122           Вызывает ISM->Modify()
123           Вызывает ISM->DestroyComponent()
128     Вызывает SceneComponent->Modify()
129     Вызывает SceneComponent->DestroyComponent()
130     Записывает в SceneComponent значение nullptr
```

<a id="sym-407094"></a>

## UUsdPrimTwin::Find

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 134 · function

```
UUsdPrimTwin * UUsdPrimTwin::Find(const FString & InPrimPath)
```

AST · строки 134–172

```
136 Если (PrimPath == InPrimPath)
138   Возвращает this
141 Объявляет — FString RestOfPrimPathToFind;
142 Объявляет — FString ChildPrimName;
144 Объявляет — FString PrimPathToFind = InPrimPath;
145 Вызывает PrimPathToFind.RemoveFromStart(TEXT("/"))
147 Если (!PrimPathToFind.Split(TEXT("/"), &ChildPrimName, &RestOfPrimPathToFind))
149   Записывает в ChildPrimName значение PrimPathToFind
152 Если (ChildPrimName.IsEmpty())
154   Записывает в ChildPrimName значение RestOfPrimPathToFind
155   Вызывает RestOfPrimPathToFind.Empty()
158 Объявляет — const FString& HashedChildName = UsdUtils::AddHashToPrimPath(ChildPrimName);
159 Если (Children.Contains(HashedChildName))
161   Если (RestOfPrimPathToFind.IsEmpty())
163     Возвращает Children[HashedChildName]
165   Иначе
167     Возвращает Children[HashedChildName]->Find(RestOfPrimPathToFind)
171 Возвращает nullptr
```

<a id="sym-407095"></a>

## UUsdPrimTwin::Find

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 174 · function

```
UUsdPrimTwin * UUsdPrimTwin::Find(const USceneComponent * InSceneComponent)
```

AST · строки 174–191

```
176 Если (SceneComponent == InSceneComponent)
178   Возвращает this
181 Перебор — for (const TPair<FString, TObjectPtr<UUsdPrimTwin>>& Child : Children)
183   Объявляет — UUsdPrimTwin* FoundPrimTwin = Child.Value->Find(InSceneComponent);
184   Если (FoundPrimTwin)
186     Возвращает FoundPrimTwin
190 Возвращает nullptr
```

<a id="sym-407096"></a>

## UUsdPrimTwin::GetSceneComponent

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 193 · function

```
USceneComponent * UUsdPrimTwin::GetSceneComponent() const
```

AST · строки 193–201

```
195 Если (SceneComponent.IsValid())
197   Возвращает SceneComponent.Get()
200 Возвращает nullptr
```

<a id="sym-407097"></a>

## UUsdPrimTwin::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDPrimTwin.cpp, строка 203 · function

```
void UUsdPrimTwin::Serialize(FArchive & Ar)
```

AST · строки 203–216

```
205 Вызывает Super::Serialize(Ar)
211 Если (Ar.GetPortFlags() & PPF_Duplicate)
213   Операция — Ar << Children
214   Операция — Ar << Parent
```

<a id="sym-407098"></a>

## FUsdStageActorImpl::CreateUsdSchemaTranslationContext

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 155 · function

```
TSharedRef<FUsdSchemaTranslationContext> FUsdStageActorImpl::CreateUsdSchemaTranslationContext(AUsdStageActor * StageActor,const FString & PrimPath)
```

AST · строки 155–207

```
157 Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = MakeShared<FUsdSchemaTranslationContext>( StageActor->GetOrOpenUsdStage(), *StageActor->AssetCache );
162 Записывает в TranslationContext->Level значение StageActor->GetLevel()
163 Записывает в TranslationContext->ObjectFlags значение DefaultObjFlag
164 Записывает в TranslationContext->Time значение StageActor->GetTime()
165 Записывает в TranslationContext->PurposesToLoad значение (EUsdPurpose)StageActor->PurposesToLoad
166 Записывает в TranslationContext->NaniteTriangleThreshold значение StageActor->NaniteTriangleThreshold
167 Записывает в TranslationContext->RenderContext значение StageActor->RenderContext
168 Записывает в TranslationContext->MaterialPurpose значение StageActor->MaterialPurpose
169 Записывает в TranslationContext->RootMotionHandling значение StageActor->RootMotionHandling
170 Записывает в TranslationContext->FallbackCollisionType значение StageActor->FallbackCollisionType
171 Записывает в TranslationContext->GeometryCacheImport значение StageActor->GeometryCacheImport
172 Записывает в TranslationContext->SubdivisionLevel значение StageActor->SubdivisionLevel
173 Записывает в TranslationContext->MetadataOptions значение StageActor->MetadataOptions
174 Записывает в TranslationContext->BlendShapesByPath значение &StageActor->BlendShapesByPath
175 Записывает в TranslationContext->UsdInfoCache значение StageActor->UsdInfoCache ? &StageActor->UsdInfoCache->GetInner() : nullptr
176 Записывает в TranslationContext->PrimLinkCache значение StageActor->PrimLinkCache ? &StageActor->PrimLinkCache->GetInner() : nullptr
177 Записывает в TranslationContext->BBoxCache значение StageActor->BBoxCache
178 Записывает в TranslationContext->bTranslateOnlyUsedMaterials значение GTranslateOnlyUsedMaterialsWhenOpeningStage
181 Записывает в TranslationContext->bAllowInterpretingLODs значение false
184 Записывает в TranslationContext->bAllowParsingSkeletalAnimations значение true
186 Записывает в TranslationContext->KindsToCollapse значение (EUsdDefaultKind)StageActor->KindsToCollapse
187 Записывает в TranslationContext->bUsePrimKindsForCollapsing значение StageActor->bUsePrimKindsForCollapsing
188 Записывает в TranslationContext->bMergeIdenticalMaterialSlots значение StageActor->bMergeIdenticalMaterialSlots
189 Записывает в TranslationContext->bShareAssetsForIdenticalPrims значение StageActor->bShareAssetsForIdenticalPrims
191 Объявляет — UE::FSdfPath UsdPrimPath(*PrimPath);
192 Объявляет — UUsdPrimTwin* ParentUsdPrimTwin = StageActor->GetRootPrimTwin()->Find(UsdPrimPath.GetParentPath().GetString());
194 Если (!ParentUsdPrimTwin)
196   Записывает в ParentUsdPrimTwin значение StageActor->RootUsdTwin
199 Записывает в TranslationContext->ParentComponent значение ParentUsdPrimTwin ? ParentUsdPrimTwin->SceneComponent.Get() : nullptr
201 Если (!TranslationContext->ParentComponent)
203   Записывает в TranslationContext->ParentComponent значение StageActor->RootComponent
206 Возвращает TranslationContext
```

<a id="sym-407099"></a>

## FUsdStageActorImpl::DeselectActorsAndComponents

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 210 · function

```
void FUsdStageActorImpl::DeselectActorsAndComponents(AUsdStageActor * StageActor)
```

AST · строки 210–277

```
212 Ветка препроцессора — #if WITH_EDITOR
215   Если (!StageActor || StageActor->HasAnyFlags(RF_BeginDestroyed))
217     Завершает вызов без значения
223   Объявляет — bool bDeselected = false;
224   Если (GEditor && !IsGarbageCollecting() && StageActor->RootUsdTwin && !StageActor->RootUsdTwin->HasAnyFlags(RF_BeginDestroyed))
226     Объявляет — TArray<UObject*> ActorsToDeselect;
227     Объявляет — TArray<UObject*> ComponentsToDeselect;
229     Объявляет — const bool bRecursive = true;
230     Вызывает StageActor->GetRootPrimTwin()->Iterate( [&ActorsToDeselect, &ComponentsToDeselect](UUsdPrimTwin& PrimTwin) { if (USceneComponent* ReferencedComponent = PrimTwin.SceneComponent.Get()) { ComponentsToDeselect.Add(ReferencedComponent); AActor* Owner = ReferencedComponent->GetOwner(); if (Owner && Owner->GetRootComponent() == ReferencedComponent) { ActorsToDeselect.Add(Owner); } } }, bRecursive )
247     Если (USelection* SelectedComponents = GEditor->GetSelectedComponents())
249       Перебор — for (UObject* Component : ComponentsToDeselect)
251         Если (SelectedComponents->IsSelected(Component))
253           Вызывает SelectedComponents->Deselect(Component)
254           Записывает в bDeselected значение true
259     Если (USelection* SelectedActors = GEditor->GetSelectedActors())
261       Перебор — for (UObject* Actor : ActorsToDeselect)
263         Если (SelectedActors->IsSelected(Actor))
265           Вызывает SelectedActors->Deselect(Actor)
266           Записывает в bDeselected значение true
271     Если (bDeselected && GIsEditor)
273       Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-407100"></a>

## FUsdStageActorImpl::DeselectActorsAndComponents::__anon83b9e2fa0102

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 232 · function

```
FUsdStageActorImpl::DeselectActorsAndComponents::__anon83b9e2fa0102(UUsdPrimTwin& PrimTwin)
```

Лямбда AST · строки 232–243

```
231 Захват лямбды — [&ActorsToDeselect, &ComponentsToDeselect]
233 Если (USceneComponent* ReferencedComponent = PrimTwin.SceneComponent.Get())
235   Вызывает ComponentsToDeselect.Add(ReferencedComponent)
237   Объявляет — AActor* Owner = ReferencedComponent->GetOwner();
238   Если (Owner && Owner->GetRootComponent() == ReferencedComponent)
240     Вызывает ActorsToDeselect.Add(Owner)
```

<a id="sym-407101"></a>

## FUsdStageActorImpl::DiscardStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 279 · function

```
void FUsdStageActorImpl::DiscardStage(const UE::FUsdStage & Stage,AUsdStageActor * DiscardingActor)
```

AST · строки 279–319

```
281 Если (!Stage || !DiscardingActor)
283   Завершает вызов без значения
286 Объявляет — UE::FSdfLayer RootLayer = Stage.GetRootLayer();
287 Если (RootLayer && RootLayer.IsAnonymous())
294   Завершает вызов без значения
297 Объявляет — TArray<UObject*> Instances;
298 Вызывает AUsdStageActor::StaticClass()->GetDefaultObject()->GetArchetypeInstances(Instances)
299 Перебор — for (UObject* Instance : Instances)
301   Если (Instance == DiscardingActor || !Instance || !IsValidChecked(Instance) || Instance->IsTemplate())
303     Переходит к следующей итерации — continue;
307   Если (const AUsdStageActor* Actor = Cast<const AUsdStageActor>(Instance))
309     Объявляет — const UE::FUsdStage& OtherStage = Actor->GetUsdStage();
310     Если (OtherStage && Stage == OtherStage)
313       Завершает вызов без значения
318 Вызывает UnrealUSDWrapper::EraseStageFromCache(Stage)
```

<a id="sym-407102"></a>

## FUsdStageActorImpl::ObjectNeedsMultiUserTag

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 321 · function

```
bool FUsdStageActorImpl::ObjectNeedsMultiUserTag(UObject * Object,AUsdStageActor * StageActor)
```

AST · строки 321–371

```
324 Если (!Object->HasAnyFlags(RF_Transient))
326   Возвращает false
330 Если (AActor* Actor = Cast<AActor>(Object))
332   Если (Actor->Tags.Contains(UE::UsdTransactor::ConcertSyncEnableTag))
334     Возвращает false
337 Иначе
337   Если (USceneComponent* Component = Cast<USceneComponent>(Object))
339     Если (Component->ComponentTags.Contains(UE::UsdTransactor::ConcertSyncEnableTag))
341       Возвращает false
346 Объявляет — bool bOwnedByStageActor = false;
347 Если (StageActor->ObjectsToWatch.Contains(Object))
349   Записывает в bOwnedByStageActor значение true
351 Если (AActor* Actor = Cast<AActor>(Object))
353   Если (StageActor->ObjectsToWatch.Contains(Actor->GetRootComponent()))
355     Записывает в bOwnedByStageActor значение true
358 Иначе
358   Если (AActor* Outer = Object->GetTypedOuter<AActor>())
360     Если (StageActor->ObjectsToWatch.Contains(Outer->GetRootComponent()))
362       Записывает в bOwnedByStageActor значение true
365 Если (!bOwnedByStageActor)
367   Возвращает false
370 Возвращает bOwnedByStageActor
```

<a id="sym-407103"></a>

## FUsdStageActorImpl::AllowListComponentHierarchy

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 373 · function

```
void FUsdStageActorImpl::AllowListComponentHierarchy(USceneComponent * Component,TSet<UObject * > & VisitedObjects)
```

AST · строки 373–403

```
375 Если (!Component || VisitedObjects.Contains(Component))
377   Завершает вызов без значения
380 Вызывает VisitedObjects.Add(Component)
382 Если (Component->HasAnyFlags(RF_Transient))
384   Вызывает Component->ComponentTags.AddUnique(UE::UsdTransactor::ConcertSyncEnableTag)
387 Если (AActor* Owner = Component->GetOwner())
389   Если (!VisitedObjects.Contains(Owner) && Owner->HasAnyFlags(RF_Transient))
391     Вызывает Owner->Tags.AddUnique(UE::UsdTransactor::ConcertSyncEnableTag)
394   Вызывает VisitedObjects.Add(Owner)
399 Перебор — for (USceneComponent* Child : Component->GetAttachChildren())
401   Вызывает AllowListComponentHierarchy(Child, VisitedObjects)
```

<a id="sym-407104"></a>

## FUsdStageActorImpl::DoesPathPointToLayer

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 407 · function

```
bool FUsdStageActorImpl::DoesPathPointToLayer(FString FilePath,const UE::FSdfLayer & Layer)
```

AST · строки 407–448

```
409 Ветка препроцессора — #if USE_USD_SDK
410   Если (!Layer)
412     Возвращает false
415   Если (!FilePath.IsEmpty() && !FPaths::IsRelative(FilePath) && !FilePath.StartsWith(UnrealIdentifiers::IdentifierPrefix))
417     Записывает в FilePath значение UsdUtils::MakePathRelativeToProjectDir(FilePath)
421   Если (Layer.IsAnonymous())
424     Объявляет — const FString LayerIdentifier = Layer.GetIdentifier();
427     Если (FilePath.RemoveFromStart(UnrealIdentifiers::IdentifierPrefix))
430       Если (FilePath == LayerIdentifier)
432         Возвращает true
436     Иначе
438       Возвращает false
441   Иначе
443     Возвращает FPaths::IsSamePath(UsdUtils::MakePathRelativeToProjectDir(Layer.GetRealPath()), FilePath)
447 Возвращает false
```

<a id="sym-407105"></a>

## FUsdStageActorImpl::MakeVisible

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 456 · function

```
void FUsdStageActorImpl::MakeVisible(UUsdPrimTwin & UsdPrimTwin,const UE::FUsdStage & Stage)
```

AST · строки 456–549

```
459 Объявляет — UUsdPrimTwin* Iter = &UsdPrimTwin;
460 Объявляет — UUsdPrimTwin* HighestInvisibleParent = nullptr;
461 Цикл с условием — while (Iter)
463   Если (USceneComponent* Component = Iter->GetSceneComponent())
465     Если (Component->ComponentTags.Contains(UnrealIdentifiers::Invisible))
467       Записывает в HighestInvisibleParent значение Iter
471   Записывает в Iter значение Iter->GetParent()
475 Если (!HighestInvisibleParent)
477   Завершает вызов без значения
480 Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(UE::FSdfPath(*UsdPrimTwin.PrimPath));
481 Если (!Prim)
483   Завершает вызов без значения
485 Вызывает UsdUtils::MakeVisible(Prim)
487 Объявляет — TFunction<void(UUsdPrimTwin&, bool)> RecursiveResyncVisibility;
488 Записывает в RecursiveResyncVisibility значение [&Stage, &RecursiveResyncVisibility](UUsdPrimTwin& PrimTwin, bool bPrimHasInvisibleParent) { USceneComponent* Component = PrimTwin.GetSceneComponent(); if (!Component) { return; } UE::FUsdPrim CurrentPrim = Stage.GetPrimAtPath(UE::FSdfPath(*PrimTwin.PrimPath)); if (!CurrentPrim) { return; } const bool bPrimHasInheritedVisibility = UsdUtils::HasInheritedVisibility(CurrentPrim); const bool bPrimIsVisible = bPrimHasInheritedVisibility && !bPrimHasInvisibleParent; const bool bComponentHasInvisibleTag = Component->ComponentTags.Contains(UnrealIdentifiers::Invisible); const bool bComponentIsVisible = !Component->bHiddenInGame; const bool bTagIsCorrect = bComponentHasInvisibleTag == !bPrimHasInheritedVisibility; const bool bComputedVisibilityIsCorrect = bPrimIsVisible == bComponentIsVisible; // Stop recursing as this prim's or its children couldn't possibly need to be updated if (bTagIsCorrect && bComputedVisibilityIsCorrect) { return; } if (!bTagIsCorrect) { if (bPrimHasInheritedVisibility) { Component->ComponentTags.Remove(UnrealIdentifiers::Invisible); Component->ComponentTags.AddUnique(UnrealIdentifiers::Inherited); } else { Component->ComponentTags.AddUnique(UnrealIdentifiers::Invisible); Component->ComponentTags.Remove(UnrealIdentifiers::Inherited); } } if (!bComputedVisibilityIsCorrect) { const bool bPropagateToChildren = false; Component->Modify(); Component->SetHiddenInGame(!bPrimIsVisible, bPropagateToChildren); } for (const TPair<FString, TObjectPtr<UUsdPrimTwin>>& ChildPair : PrimTwin.GetChildren()) { if (UUsdPrimTwin* ChildTwin = ChildPair.Value) { RecursiveResyncVisibility(*ChildTwin, !bPrimIsVisible); } } }
547 Объявляет — const bool bHasInvisibleParent = false;
548 Вызывает RecursiveResyncVisibility(*HighestInvisibleParent, bHasInvisibleParent)
```

<a id="sym-407106"></a>

## FUsdStageActorImpl::MakeVisible::__anon83b9e2fa0202

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 489 · function

```
FUsdStageActorImpl::MakeVisible::__anon83b9e2fa0202(UUsdPrimTwin& PrimTwin, bool bPrimHasInvisibleParent)
```

Лямбда AST · строки 489–545

```
488 Захват лямбды — [&Stage, &RecursiveResyncVisibility]
490 Объявляет — USceneComponent* Component = PrimTwin.GetSceneComponent();
491 Если (!Component)
493   Завершает вызов без значения
496 Объявляет — UE::FUsdPrim CurrentPrim = Stage.GetPrimAtPath(UE::FSdfPath(*PrimTwin.PrimPath));
497 Если (!CurrentPrim)
499   Завершает вызов без значения
502 Объявляет — const bool bPrimHasInheritedVisibility = UsdUtils::HasInheritedVisibility(CurrentPrim);
503 Объявляет — const bool bPrimIsVisible = bPrimHasInheritedVisibility && !bPrimHasInvisibleParent;
505 Объявляет — const bool bComponentHasInvisibleTag = Component->ComponentTags.Contains(UnrealIdentifiers::Invisible);
506 Объявляет — const bool bComponentIsVisible = !Component->bHiddenInGame;
508 Объявляет — const bool bTagIsCorrect = bComponentHasInvisibleTag == !bPrimHasInheritedVisibility;
509 Объявляет — const bool bComputedVisibilityIsCorrect = bPrimIsVisible == bComponentIsVisible;
512 Если (bTagIsCorrect && bComputedVisibilityIsCorrect)
514   Завершает вызов без значения
517 Если (!bTagIsCorrect)
519   Если (bPrimHasInheritedVisibility)
521     Вызывает Component->ComponentTags.Remove(UnrealIdentifiers::Invisible)
522     Вызывает Component->ComponentTags.AddUnique(UnrealIdentifiers::Inherited)
524   Иначе
526     Вызывает Component->ComponentTags.AddUnique(UnrealIdentifiers::Invisible)
527     Вызывает Component->ComponentTags.Remove(UnrealIdentifiers::Inherited)
531 Если (!bComputedVisibilityIsCorrect)
533   Объявляет — const bool bPropagateToChildren = false;
534   Вызывает Component->Modify()
535   Вызывает Component->SetHiddenInGame(!bPrimIsVisible, bPropagateToChildren)
538 Перебор — for (const TPair<FString, TObjectPtr<UUsdPrimTwin>>& ChildPair : PrimTwin.GetChildren())
540   Если (UUsdPrimTwin* ChildTwin = ChildPair.Value)
542     Вызывает RecursiveResyncVisibility(*ChildTwin, !bPrimIsVisible)
```

<a id="sym-407107"></a>

## FUsdStageActorImpl::MakeInvisible

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 556 · function

```
void FUsdStageActorImpl::MakeInvisible(UUsdPrimTwin & UsdPrimTwin)
```

AST · строки 556–570

```
558 Объявляет — USceneComponent* PrimSceneComponent = UsdPrimTwin.GetSceneComponent();
559 Если (!PrimSceneComponent)
561   Завершает вызов без значения
564 Вызывает PrimSceneComponent->ComponentTags.AddUnique(UnrealIdentifiers::Invisible)
565 Вызывает PrimSceneComponent->ComponentTags.Remove(UnrealIdentifiers::Inherited)
567 Объявляет — const bool bPropagateToChildren = true;
568 Объявляет — const bool bNewHidden = true;
569 Вызывает PrimSceneComponent->SetHiddenInGame(bNewHidden, bPropagateToChildren)
```

<a id="sym-407108"></a>

## FUsdStageActorImpl::SendAnalytics

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 572 · function

```
void FUsdStageActorImpl::SendAnalytics(AUsdStageActor * StageActor,double ElapsedSeconds,double NumberOfFrames,const FString & Extension,const TSet<FSoftObjectPath> & ActiveAssetPaths)
```

AST · строки 572–618

```
580 Если (!StageActor)
582   Завершает вызов без значения
585 Если (FEngineAnalytics::IsAvailable())
587   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
589   Вызывает EventAttributes.Emplace(TEXT("InitialLoadSet"), LexToString((uint8)StageActor->InitialLoadSet))
590   Вызывает EventAttributes.Emplace(TEXT("InterpolationType"), LexToString((uint8)StageActor->InterpolationType))
591   Вызывает EventAttributes.Emplace(TEXT("KindsToCollapse"), LexToString(StageActor->KindsToCollapse))
592   Вызывает EventAttributes.Emplace(TEXT("bUsePrimKindsForCollapsing"), StageActor->bUsePrimKindsForCollapsing)
593   Вызывает EventAttributes.Emplace(TEXT("MergeIdenticalMaterialSlots"), LexToString(StageActor->bMergeIdenticalMaterialSlots))
594   Вызывает EventAttributes.Emplace(TEXT("bShareAssetsForIdenticalPrims"), StageActor->bShareAssetsForIdenticalPrims)
595   Вызывает EventAttributes.Emplace(TEXT("PurposesToLoad"), LexToString(StageActor->PurposesToLoad))
596   Вызывает EventAttributes.Emplace(TEXT("NaniteTriangleThreshold"), LexToString(StageActor->NaniteTriangleThreshold))
597   Вызывает EventAttributes.Emplace(TEXT("RenderContext"), StageActor->RenderContext.ToString())
598   Вызывает EventAttributes.Emplace(TEXT("MaterialPurpose"), StageActor->MaterialPurpose.ToString())
599   Вызывает EventAttributes.Emplace(TEXT("RootMotionHandling"), LexToString((uint8)StageActor->RootMotionHandling))
600   Вызывает EventAttributes.Emplace(TEXT("FallbackCollisionType"), (uint8)StageActor->FallbackCollisionType)
601   Вызывает EventAttributes.Emplace(TEXT("GeometryCacheImport"), LexToString((uint8)StageActor->GeometryCacheImport))
602   Вызывает EventAttributes.Emplace(TEXT("SubdivisionLevel"), LexToString(StageActor->SubdivisionLevel))
604   Вызывает UsdUtils::AddAnalyticsAttributes(StageActor->MetadataOptions, EventAttributes)
606   Объявляет — TSet<UObject*> ActiveAssets;
607   Вызывает ActiveAssets.Reserve(ActiveAssetPaths.Num())
608   Перебор — for (const FSoftObjectPath& ActivePath : ActiveAssetPaths)
610     Вызывает ActiveAssets.Add(ActivePath.TryLoad())
612   Вызывает ActiveAssets.Remove(nullptr)
613   Вызывает IUsdClassesModule::AddAssetCountAttributes(ActiveAssets, EventAttributes)
615   Объявляет — const bool bAutomated = false;
616   Вызывает IUsdClassesModule::SendAnalytics(MoveTemp(EventAttributes), TEXT("Open"), bAutomated, ElapsedSeconds, NumberOfFrames, Extension)
```

<a id="sym-407109"></a>

## FUsdStageActorImpl::RepairExternalSequencerBindings

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 622 · function

```
void FUsdStageActorImpl::RepairExternalSequencerBindings()
```

AST · строки 622–637

```
624 Ветка препроцессора — #if WITH_EDITOR
625   Объявляет — IUsdStageModule& UsdStageModule = FModuleManager::Get().LoadModuleChecked<IUsdStageModule>(TEXT("UsdStage"));
626   Перебор — for (const TWeakPtr<ISequencer>& ExistingSequencer : UsdStageModule.GetExistingSequencers())
628     Если (TSharedPtr<ISequencer> PinnedSequencer = ExistingSequencer.Pin())
630       Если (UMovieSceneSequence* FocusedSequence = PinnedSequencer->GetFocusedMovieSceneSequence())
632         Вызывает PinnedSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-407110"></a>

## FUsdStageActorImpl::GetDescendantMovieSceneSequences

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 639 · function

```
void FUsdStageActorImpl::GetDescendantMovieSceneSequences(UMovieSceneSequence * InSequence,TSet<UMovieSceneSequence * > & OutAllSequences)
```

AST · строки 639–666

```
641 Если (InSequence == nullptr || OutAllSequences.Contains(InSequence))
643   Завершает вызов без значения
646 Вызывает OutAllSequences.Add(InSequence)
648 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
649 Если (!MovieScene)
651   Завершает вызов без значения
654 Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
656   Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
657   Если (SubSection != nullptr)
659     Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
660     Если (SubSequence != nullptr)
662       Вызывает GetDescendantMovieSceneSequences(SubSequence, OutAllSequences)
```

<a id="sym-407111"></a>

## FUsdStageActorImpl::ShowTransformOnCameraComponentWarning

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 668 · function

```
void FUsdStageActorImpl::ShowTransformOnCameraComponentWarning(const UActorComponent * Component)
```

AST · строки 668–757

```
670 Объявляет — const UCineCameraComponent* CameraComponent = Cast<const UCineCameraComponent>(Component);
671 Если (!CameraComponent)
673   Завершает вызов без значения
675 Объявляет — const AActor* OwnerActor = CameraComponent->GetOwner();
676 Если (!OwnerActor)
678   Завершает вызов без значения
681 Объявляет — FObjectKey NewComponentKey{Component};
682 Объявляет — static TSet<FObjectKey> WarnedComponents;
683 Если (WarnedComponents.Contains(NewComponentKey))
685   Завершает вызов без значения
687 Вызывает WarnedComponents.Add(NewComponentKey)
689 Объявляет — const FText Text = LOCTEXT("TransformOnCameraComponentText", "USD: Transform on camera component");
691 Объявляет — const FText SubText = FText::Format( LOCTEXT( "TransformOnCameraComponentSubText", "The transform of camera component '{0}' was modified, but the new value will not be written out to the USD stage.\n\nIn order to " "write to the Camera prim " "transform, please modify the transform of the Cine Camera Actor (or its root Scene Component) instead." ), FText::FromString(Component->GetName()) );
701 Вызывает USD_LOG_USERWARNING(FText::FromString(SubText.ToString().Replace(TEXT("\n\n"), TEXT(" "))))
703 Объявляет — const UUsdProjectSettings* Settings = GetDefault<UUsdProjectSettings>();
704 Если (Settings && Settings->bShowTransformOnCameraComponentWarning)
706   Объявляет — static TWeakPtr<SNotificationItem> Notification;
708   Объявляет — FNotificationInfo Toast(Text);
709   Записывает в Toast.SubText значение SubText
710   Записывает в Toast.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
711   Записывает в Toast.CheckBoxText значение LOCTEXT("DontAskAgain", "Don't prompt again")
712   Записывает в Toast.bUseLargeFont значение false
713   Записывает в Toast.bFireAndForget значение false
714   Записывает в Toast.FadeOutDuration значение 0.0f
715   Записывает в Toast.ExpireDuration значение 0.0f
716   Записывает в Toast.bUseThrobber значение false
717   Записывает в Toast.bUseSuccessFailIcons значение false
718   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("OverridenOpinionMessageOk", "Ok"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( []() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); } } ) )
733   Записывает в Toast.CheckBoxState значение Settings->bShowTransformOnCameraComponentWarning ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
734   Записывает в Toast.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic( [](ECheckBoxState NewState) { if (UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>()) { // This is flipped because the default checkbox message is "Don't prompt again" Settings->bShowTransformOnCameraComponentWarning = NewState == ECheckBoxState::Unchecked; Settings->SaveConfig(); } } )
747   Если (!Notification.IsValid())
749     Записывает в Notification значение FSlateNotificationManager::Get().AddNotification(Toast)
752   Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
754     Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-407112"></a>

## FUsdStageActorImpl::ShowTransformOnCameraComponentWarning::__anon83b9e2fa0302

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 723 · function

```
FUsdStageActorImpl::ShowTransformOnCameraComponentWarning::__anon83b9e2fa0302()
```

Лямбда AST · строки 723–729

```
722 Захват лямбды — []
724 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
726   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
727   Вызывает PinnedNotification->ExpireAndFadeout()
```

<a id="sym-407113"></a>

## FUsdStageActorImpl::ShowTransformOnCameraComponentWarning::__anon83b9e2fa0402

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 736 · function

```
FUsdStageActorImpl::ShowTransformOnCameraComponentWarning::__anon83b9e2fa0402(ECheckBoxState NewState)
```

Лямбда AST · строки 736–743

```
735 Захват лямбды — []
737 Если (UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>())
740   Записывает в Settings->bShowTransformOnCameraComponentWarning значение NewState == ECheckBoxState::Unchecked
741   Вызывает Settings->SaveConfig()
```

<a id="sym-407114"></a>

## FUsdStageActorImpl::WriteOutAssetMetadataChange

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 761 · function

```
void FUsdStageActorImpl::WriteOutAssetMetadataChange(const AUsdStageActor * StageActor,const UUsdAssetUserData * ChangedUserData,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 761–844

```
767 Ветка препроцессора — #if USE_USD_SDK
768   Если (!StageActor || !ChangedUserData)
770     Завершает вызов без значения
773   Объявляет — UE::FUsdStage Stage = StageActor->GetUsdStage();
774   Если (!Stage)
776     Завершает вызов без значения
779   Объявляет — const bool bChangeWasRemoval = PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove || PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear;
782   Объявляет — const bool bHasMetadataFilters = StageActor->MetadataOptions.BlockedPrefixFilters.Num() > 0;
787   Объявляет — FString StageIdentifier = Stage.GetRootLayer().GetIdentifier();
788   Объявляет — const FUsdCombinedPrimMetadata* StageMetadata = ChangedUserData->StageIdentifierToMetadata.Find(StageIdentifier);
791   Если (!StageMetadata)
793     Завершает вызов без значения
796   Перебор — for (const TPair<FString, FUsdPrimMetadata>& PrimPathToMetadata : StageMetadata->PrimPathToMetadata)
798     Объявляет — const FString& PrimPath = PrimPathToMetadata.Key;
799     Объявляет — const FUsdPrimMetadata& PrimMetadata = PrimPathToMetadata.Value;
801     Объявляет — const UE::FUsdPrim& Prim = Stage.GetPrimAtPath(UE::FSdfPath{*PrimPath});
805     Если (bChangeWasRemoval)
812       Если (bHasMetadataFilters)
815         Объявляет — const bool bCollectFromEntireSubtrees = false;
816         Объявляет — FUsdCombinedPrimMetadata TempInvertedMetadata;
818         Объявляет — const bool bSuccess = UsdToUnreal::ConvertMetadata( Prim, TempInvertedMetadata, StageActor->MetadataOptions.BlockedPrefixFilters, !StageActor->MetadataOptions.bInvertFilters, bCollectFromEntireSubtrees );
827         Если (bSuccess)
829           Вызывает UsdUtils::ClearNonEssentialPrimMetadata(Prim)
830           Вызывает UnrealToUsd::ConvertMetadata(TempInvertedMetadata, Prim)
835       Иначе
837         Вызывает UsdUtils::ClearNonEssentialPrimMetadata(Prim)
841     Вызывает UnrealToUsd::ConvertMetadata(PrimMetadata, Prim)
```

<a id="sym-407115"></a>

## FUsdStageActorImpl::GetPointInstancerPrototypes

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 846 · function

```
UsdUtils::FCaseSensitiveStringSet FUsdStageActorImpl::GetPointInstancerPrototypes(const UE::FUsdPrim & Prim)
```

AST · строки 846–867

```
848 Объявляет — UsdUtils::FCaseSensitiveStringSet PrototypePaths;
850 Ветка препроцессора — #if USE_USD_SDK
851   Объявляет — static FString PrototypesStr = UsdToUnreal::ConvertToken(pxr::UsdGeomTokens->prototypes);
852   Если (UE::FUsdRelationship Relationship = Prim.GetRelationship(*PrototypesStr))
854     Объявляет — TArray<UE::FSdfPath> Targets;
855     Если (Relationship.GetTargets(Targets))
857       Вызывает PrototypePaths.Reserve(Targets.Num())
858       Перебор — for (const UE::FSdfPath& Path : Targets)
860         Вызывает PrototypePaths.Add(Path.GetString())
866 Возвращает PrototypePaths
```

<a id="sym-407116"></a>

## FRecompilationTracker::SetupEvents

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 885 · function

```
void FRecompilationTracker::SetupEvents()
```

AST · строки 885–894

```
887 Если (bEventIsSetup || !GIsEditor || !GEditor)
889   Завершает вызов без значения
892 Вызывает GEditor->OnBlueprintPreCompile().AddStatic(&FRecompilationTracker::OnCompilationStarted)
893 Записывает в bEventIsSetup значение true
```

<a id="sym-407117"></a>

## FRecompilationTracker::IsBeingCompiled

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 896 · function

```
bool FRecompilationTracker::IsBeingCompiled(UBlueprint * BP)
```

Возвращает результат FRecompilationTracker::RecompilingBlueprints.Contains с аргументами BP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–899

```
898 Возвращает FRecompilationTracker::RecompilingBlueprints.Contains(BP)
```

<a id="sym-407118"></a>

## FRecompilationTracker::OnCompilationStarted

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 901 · function

```
void FRecompilationTracker::OnCompilationStarted(UBlueprint * BP)
```

AST · строки 901–913

```
905 Если (!BP || BP->bIsRegeneratingOnLoad || !BP->GeneratedClass || !BP->GeneratedClass->IsChildOf(AUsdStageActor::StaticClass()) || RecompilingBlueprints.Contains(BP))
908   Завершает вызов без значения
911 Объявляет — FDelegateHandle Handle = BP->OnCompiled().AddStatic(&FRecompilationTracker::OnCompilationEnded);
912 Вызывает FRecompilationTracker::RecompilingBlueprints.Add(BP, Handle)
```

<a id="sym-407119"></a>

## FRecompilationTracker::OnCompilationEnded

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 915 · function

```
void FRecompilationTracker::OnCompilationEnded(UBlueprint * BP)
```

AST · строки 915–927

```
917 Если (!BP)
919   Завершает вызов без значения
922 Объявляет — FDelegateHandle RemovedHandle;
923 Если (FRecompilationTracker::RecompilingBlueprints.RemoveAndCopyValue(BP, RemovedHandle))
925   Вызывает BP->OnCompiled().Remove(RemovedHandle)
```

<a id="sym-407120"></a>

## AUsdStageActor::AUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 937 · function

```
AUsdStageActor::AUsdStageActor()
```

AST · строки 937–1119

```
938 Инициализирует — : StageState(EUsdStageState::OpenedAndLoaded) , InitialLoadSet(EUsdInitialLoadSet::LoadAll) , InterpolationType(EUsdInterpolationType::Linear) , GeometryCacheImport(EGeometryCacheImport::Never) , bUsePrimKindsForCollapsing(true) , KindsToCollapse((int32)(EUsdDefaultKind::Component | EUsdDefaultKind::Subcomponent)) , bMergeIdenticalMaterialSlots(true) , bShareAssetsForIdenticalPrims(true) , PurposesToLoad((int32)EUsdPurpose::Proxy) , NaniteTriangleThreshold((uint64)1000000) , RenderContext(UnrealIdentifiers::UnrealRenderContext) , MaterialPurpose(*UnrealIdentifiers::MaterialPreviewPurpose) , RootMotionHandling(EUsdRootMotionHandling::NoAdditionalRootMotion) , FallbackCollisionType(EUsdCollisionType::ConvexHull) , SubdivisionLevel(0) , MetadataOptions(FUsdMetadataImportOptions{ false, /* bCollectMetadata */ false, /* bCollectFromEntireSubtrees */ false, /* bCollectOnComponents */ {}, /* BlockedPrefixFilters */ false /* bInvertFilters */ }) , Time(0.0f) , bIsTransitioningIntoPIE(false) , bIsModifyingAProperty(false) , bIsUndoRedoing(false)
965 Записывает в SceneComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent0"))
966 Записывает в SceneComponent->Mobility значение EComponentMobility::Static
968 Записывает в RootComponent значение SceneComponent
970 Объявляет — const FName RootTwinName = MakeUniqueObjectName(this, UUsdPrimTwin::StaticClass(), TEXT("RootUsdTwin"));
971 Объявляет — const FName InfoCacheName = MakeUniqueObjectName(this, UUsdInfoCache::StaticClass(), TEXT("InfoCache"));
972 Объявляет — const FName PrimLinkCacheName = MakeUniqueObjectName(this, UUsdPrimLinkCache::StaticClass(), TEXT("LinkCache"));
973 Объявляет — const FName TransactorName = MakeUniqueObjectName(this, UUsdTransactor::StaticClass(), TEXT("Transactor"));
974 Объявляет — const bool bTransient = true;
976 Записывает в RootUsdTwin значение CreateDefaultSubobject<UUsdPrimTwin>(RootTwinName, bTransient)
977 Записывает в UsdInfoCache значение CreateDefaultSubobject<UUsdInfoCache>(InfoCacheName, bTransient)
978 Записывает в PrimLinkCache значение CreateDefaultSubobject<UUsdPrimLinkCache>(PrimLinkCacheName, bTransient)
979 Записывает в Transactor значение CreateDefaultSubobject<UUsdTransactor>(TransactorName, bTransient)
980 Вызывает Transactor->Initialize(this)
984 Вызывает SetupBBoxCacheIfNeeded()
986 Если (!IsTemplate())
988   Ветка препроцессора — #if WITH_EDITOR
990     Цикл — for (TFieldIterator<FProperty> PropertyIterator(AUsdStageActor::StaticClass()); PropertyIterator; ++PropertyIterator)
992       Объявляет — FProperty* Property = *PropertyIterator;
993       Если (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(AUsdStageActor, RootLayer))
995         Объявляет — TArray<FString> SupportedExtensions = UnrealUSDWrapper::GetNativeFileFormats();
996         Если (SupportedExtensions.Num() > 0)
999           Объявляет — FString JoinedWithSemicolon = FString::Join(SupportedExtensions, TEXT(";*."));
1000           Объявляет — FString JoinedWithComma = FString::Join(SupportedExtensions, TEXT(", *."));
1002           Вызывает Property->SetMetaData( TEXT("FilePathFilter"), FString::Printf(TEXT("Universal Scene Description files (*.%s)|*.%s"), *JoinedWithComma, *JoinedWithSemicolon) )
1007         Выходит из ближайшего цикла или switch — break;
1011     Вызывает FEditorDelegates::BeginPIE.AddUObject(this, &AUsdStageActor::OnBeginPIE)
1012     Вызывает FEditorDelegates::PostPIEStarted.AddUObject(this, &AUsdStageActor::OnPostPIEStarted)
1014     Вызывает FUsdDelegates::OnPostUsdImport.AddUObject(this, &AUsdStageActor::OnPostUsdImport)
1015     Вызывает FUsdDelegates::OnPreUsdImport.AddUObject(this, &AUsdStageActor::OnPreUsdImport)
1017     Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &AUsdStageActor::OnLevelActorDeleted)
1022     Если (UTransBuffer* TransBuffer = GUnrealEd ? Cast<UTransBuffer>(GUnrealEd->Trans) : nullptr)
1024       Вызывает TransBuffer->OnTransactionStateChanged().AddUObject(this, &AUsdStageActor::HandleTransactionStateChanged)
1027       Записывает в OnRedoHandle значение TransBuffer->OnRedo().AddLambda( [this](const FTransactionContext& TransactionContext, bool bSucceeded) { // This text should match the one in ConcertClientTransactionBridge.cpp if (this && HasAuthorityOverStage() && TransactionContext.Title.EqualTo(LOCTEXT("ConcertTransactionEvent", "Concert Transaction Event")) && !RootLayer.FilePath.IsEmpty()) { // Other user deleted us if (!IsValidChecked(this)) { Reset(); } // We have a valid filepath but no objects/assets spawned, so it's likely we were just spawned on the // other client, and were replicated here with our RootLayer path already filled out, meaning we should just load that stage // Note that now our UUsdTransactor may have already caused the stage itself to be loaded, but we may still need to call // LoadUsdStage on our end. else if (ObjectsToWatch.Num() == 0 && (!AssetCache || AssetCache->GetNumAssets() == 0)) { this->LoadUsdStage(); AUsdStageActor::OnActorLoaded.Broadcast(this); } } } )
1056     Вызывает LevelSequenceHelper.GetOnSkelAnimationBaked().AddUObject(this, &AUsdStageActor::OnSkelAnimationBaked)
1060   Вызывает OnTimeChanged.AddUObject(this, &AUsdStageActor::AnimatePrims)
1062   Вызывает UsdListener.GetOnObjectsChanged().AddUObject(this, &AUsdStageActor::OnUsdObjectsChanged)
1064   Вызывает UsdListener.GetOnSdfLayersChanged().AddLambda( [&, this](const UsdUtils::FLayerToSdfChangeList& LayersToChangeList) { TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::OnSdfLayersChanged); if (!IsListeningToUsdNotices() || LayersToChangeList.Num() == 0) { return; } const UE::FUsdStage& Stage = GetUsdStage(); if (!Stage) { return; } TSet<FString> ChangedLayers; // Check to see if any of the stage's layers reloaded, or if we added/removed any layer
				TSet<UE::FSdfLayer> UsedLayers{Stage.GetUsedLayers()};
				for (const TPair<UE::FSdfLayerWeak, UsdUtils::FSdfChangeList>& LayerToChangeList : LayersToChangeList)
				{
					if (!UsedLayers.Contains(LayerToChangeList.Key))
					{
						continue;
					}

					const FString ChangedLayerIdentifier = LayerToChangeList.Key.GetIdentifier();

					for (const TPair<UE::FSdfPath, UsdUtils::FSdfChangeListEntry>& Change : LayerToChangeList.Value)
					{
						if (Change.Value.Flags.bDidReloadContent)
						{
							// Luckily whenever USD emits a one of these events for a layer reload or sublayer being added/removed,
							// we also get an object changed notice right after it. This means that we really don't need to do anything // here except to flag that on the next HandleAccumulatedNotices call we really should make sure our // LevelSequence is reloaded, so that we generate subsections for these layers that were added/removed. bLayerReloaded = true; return; } for (const TPair<FString, UsdUtils::ESubLayerChangeType>& SubLayerChange : Change.Value.SubLayerChanges) { if (SubLayerChange.Value == UsdUtils::ESubLayerChangeType::SubLayerAdded || SubLayerChange.Value == UsdUtils::ESubLayerChangeType::SubLayerRemoved) { bLayerReloaded = true; return; } } } } } )
```

<a id="sym-407121"></a>

## AUsdStageActor::AUsdStageActor::__anon83b9e2fa0502

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1029 · function

```
AUsdStageActor::AUsdStageActor::__anon83b9e2fa0502(const FTransactionContext& TransactionContext, bool bSucceeded)
```

Лямбда AST · строки 1029–1050

```
1028 Захват лямбды — [this]
1031 Если (this && HasAuthorityOverStage() && TransactionContext.Title.EqualTo(LOCTEXT("ConcertTransactionEvent", "Concert Transaction Event")) && !RootLayer.FilePath.IsEmpty())
1036   Если (!IsValidChecked(this))
1038     Вызывает Reset()
1044   Иначе
1044     Если (ObjectsToWatch.Num() == 0 && (!AssetCache || AssetCache->GetNumAssets() == 0))
1046       Вызывает this->LoadUsdStage()
1047       Вызывает AUsdStageActor::OnActorLoaded.Broadcast(this)
```

<a id="sym-407122"></a>

## AUsdStageActor::AUsdStageActor::__anon83b9e2fa0602

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1066 · function

```
AUsdStageActor::AUsdStageActor::__anon83b9e2fa0602(const UsdUtils::FLayerToSdfChangeList& LayersToChangeList)
```

Лямбда AST · строки 1066–1116

```
1065 Захват лямбды — [&, this]
1067 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::OnSdfLayersChanged)
1069 Если (!IsListeningToUsdNotices() || LayersToChangeList.Num() == 0)
1071   Завершает вызов без значения
1074 Объявляет — const UE::FUsdStage& Stage = GetUsdStage();
1075 Если (!Stage)
1077   Завершает вызов без значения
1080 Объявляет — TSet<FString> ChangedLayers;
1083 Объявляет — TSet<UE::FSdfLayer> UsedLayers{Stage.GetUsedLayers()};
1084 Перебор — for (const TPair<UE::FSdfLayerWeak, UsdUtils::FSdfChangeList>& LayerToChangeList : LayersToChangeList)
1086   Если (!UsedLayers.Contains(LayerToChangeList.Key))
1088     Переходит к следующей итерации — continue;
1091   Объявляет — const FString ChangedLayerIdentifier = LayerToChangeList.Key.GetIdentifier();
1093   Перебор — for (const TPair<UE::FSdfPath, UsdUtils::FSdfChangeListEntry>& Change : LayerToChangeList.Value)
1095     Если (Change.Value.Flags.bDidReloadContent)
1101       Записывает в bLayerReloaded значение true
1102       Завершает вызов без значения
1105     Перебор — for (const TPair<FString, UsdUtils::ESubLayerChangeType>& SubLayerChange : Change.Value.SubLayerChanges)
1107       Если (SubLayerChange.Value == UsdUtils::ESubLayerChangeType::SubLayerAdded || SubLayerChange.Value == UsdUtils::ESubLayerChangeType::SubLayerRemoved)
1110         Записывает в bLayerReloaded значение true
1111         Завершает вызов без значения
```

<a id="sym-407123"></a>

## AUsdStageActor::NewStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1121 · function

```
void AUsdStageActor::NewStage()
```

AST · строки 1121–1164

```
1123 Ветка препроцессора — #if USE_USD_SDK
1124   Объявляет — UE::FUsdStage NewStage = UnrealUSDWrapper::NewStage();
1125   Если (!NewStage)
1127     Завершает вызов без значения
1132   Объявляет — UE::FSdfLayer Layer = NewStage.GetRootLayer();
1133   Если (!Layer)
1135     Завершает вызов без значения
1137   Объявляет — FString StagePath = FString(UnrealIdentifiers::IdentifierPrefix) + Layer.GetIdentifier();
1139   Объявляет — UE::FUsdPrim RootPrim = NewStage.DefinePrim(UE::FSdfPath{TEXT("/Root")}, TEXT("Xform"));
1140   Вызывает ensure(UsdUtils::SetDefaultKind(RootPrim, EUsdDefaultKind::Assembly))
1142   Вызывает NewStage.SetDefaultPrim(RootPrim)
1157   Если (StageState == EUsdStageState::Closed)
1159     Вызывает UnrealUSDWrapper::OpenStage(*StagePath, InitialLoadSet)
1162   Вызывает SetRootLayer(StagePath)
```

<a id="sym-407124"></a>

## AUsdStageActor::SetIsolatedRootLayer

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1166 · function

```
void AUsdStageActor::SetIsolatedRootLayer(const FString & IsolatedStageRootLayer)
```

AST · строки 1166–1187

```
1169 Если (IsolatedStageRootLayer.IsEmpty())
1171   Вызывает IsolateLayer(UE::FSdfLayer{})
1173 Иначе
1175   Если (UE::FSdfLayer LayerToIsolate = UE::FSdfLayer::FindOrOpen(*IsolatedStageRootLayer))
1177     Вызывает IsolateLayer(LayerToIsolate)
1179   Иначе
1181     Вызывает USD_LOG_USERWARNING(FText::Format( LOCTEXT("FailIsolateMissingFile", "Failed to isolate layer '{0}': File does not exist or is not a valid USD layer"), FText::FromString(IsolatedStageRootLayer) ))
```

<a id="sym-407125"></a>

## AUsdStageActor::GetIsolatedRootLayer

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1189 · function

```
FString AUsdStageActor::GetIsolatedRootLayer() const
```

AST · строки 1189–1192

```
1191 Возвращает IsolatedStage ? IsolatedStage.GetRootLayer().GetIdentifier() : FString{}
```

<a id="sym-407126"></a>

## AUsdStageActor::IsolateLayer

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1194 · function

```
void AUsdStageActor::IsolateLayer(const UE::FSdfLayer & Layer,bool bLoadUsdStage)
```

AST · строки 1194–1302

```
1196 Если (IsolatedStage && IsolatedStage.GetRootLayer() == Layer)
1198   Завершает вызов без значения
1205 Объявляет — UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>();
1206 Если (!Settings)
1208   Завершает вызов без значения
1210 Объявляет — TGuardValue<EUsdSaveDialogBehavior> DisableDialogGuard{Settings->ShowSaveLayersDialogWhenClosing, EUsdSaveDialogBehavior::NeverSave};
1212 Вызывает OnPreStageChanged.Broadcast()
1214 Объявляет — UE::FUsdStage NewIsolatedStage;
1215 Объявляет — UE::FUsdStage StageToListenTo;
1218 Если (!Layer || Layer == UsdStage.GetRootLayer())
1220   Записывает в NewIsolatedStage значение UE::FUsdStage{}
1222   Записывает в StageToListenTo значение UsdStage
1224 Иначе
1224   Если (UsdStage)
1229     Объявляет — const bool bIncludeSessionLayers = true;
1230     Объявляет — TSet<UE::FSdfLayer> ValidLayers{UsdStage.GetLayerStack(bIncludeSessionLayers)};
1232     Объявляет — UE::FUsdStage FreshCurrentStage;
1233     Если (!Layer.IsAnonymous() && !ValidLayers.Contains(Layer))
1242       Записывает в FreshCurrentStage значение UnrealUSDWrapper::OpenMaskedStage(*UsdStage.GetRootLayer().GetIdentifier(), EUsdInitialLoadSet::LoadNone, {})
1243       Вызывает ensure(FreshCurrentStage)
1245       Вызывает ValidLayers.Append(FreshCurrentStage.GetLayerStack(bIncludeSessionLayers))
1248     Если (!ValidLayers.Contains(Layer))
1250       Вызывает USD_LOG_USERWARNING(FText::Format( LOCTEXT( "FailIsolateNonLocal", "Failed to isolate layer '{0}' as it is not part of the currently opened USD Stage's local layer stack" ), FText::FromString(Layer.GetIdentifier()) ))
1257       Завершает вызов без значения
1262     Объявляет — const bool bUseStageCache = false;
1263     Записывает в NewIsolatedStage значение UnrealUSDWrapper::OpenStage(Layer, {}, EUsdInitialLoadSet::LoadAll, bUseStageCache)
1264     Вызывает NewIsolatedStage.SetEditTarget(NewIsolatedStage.GetRootLayer())
1265     Вызывает NewIsolatedStage.SetInterpolationType(InterpolationType)
1267     Записывает в StageToListenTo значение NewIsolatedStage
1277 Объявляет — auto RecordIsolatedLayer = [this]() { if (Transactor) { const static UsdUtils::FObjectChangesByPath Empty; Transactor->Update(Empty, Empty); } };
1286 Вызывает RecordIsolatedLayer()
1288 Записывает в IsolatedStage значение NewIsolatedStage
1290 Вызывает RecordIsolatedLayer()
1292 Вызывает UsdListener.Register(StageToListenTo)
1294 Если (bLoadUsdStage)
1296   Вызывает LoadUsdStage()
1301 Вызывает OnStageChanged.Broadcast()
```

<a id="sym-407127"></a>

## AUsdStageActor::IsolateLayer::__anon83b9e2fa0702

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1278 · function

```
AUsdStageActor::IsolateLayer::__anon83b9e2fa0702()
```

Лямбда AST · строки 1278–1284

```
1277 Захват лямбды — [this]
1279 Если (Transactor)
1281   Объявляет — const static UsdUtils::FObjectChangesByPath Empty;
1282   Вызывает Transactor->Update(Empty, Empty)
```

<a id="sym-407128"></a>

## AUsdStageActor::OnUsdObjectsChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1304 · function

```
void AUsdStageActor::OnUsdObjectsChanged(const UsdUtils::FObjectChangesByPath & InfoChanges,const UsdUtils::FObjectChangesByPath & ResyncChanges)
```

AST · строки 1304–1379

```
1306 Ветка препроцессора — #if USE_USD_SDK
1307   Если (!IsListeningToUsdNotices() || !UsdInfoCache)
1309     Завершает вызов без значения
1312   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::OnUsdObjectsChanged)
1320   Если (StageState == EUsdStageState::Opened)
1322     Объявляет — TMap<UE::FSdfPath, bool> PrimsToUpdateOrResync;
1323     Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& Change : InfoChanges)
1325       Объявляет — const bool bIsResync = false;
1326       Вызывает PrimsToUpdateOrResync.Add({UE::FSdfPath(*Change.Key).StripAllVariantSelections(), bIsResync})
1329     Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& Change : ResyncChanges)
1331       Объявляет — const bool bIsResync = true;
1332       Вызывает PrimsToUpdateOrResync.Add({UE::FSdfPath(*Change.Key).StripAllVariantSelections(), bIsResync})
1335     Перебор — for (const TPair<UE::FSdfPath, bool>& PrimAndResync : PrimsToUpdateOrResync)
1337       Вызывает OnPrimChanged.Broadcast(PrimAndResync.Key.GetString(), PrimAndResync.Value)
1339     Завершает вызов без значения
1341   Иначе
1341     Если (StageState == EUsdStageState::Closed)
1344       Вызывает ensure(false)
1345       Завершает вызов без значения
1348   Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& InfoChange : InfoChanges)
1350     Вызывает AccumulatedInfoChanges.FindOrAdd(InfoChange.Key).Append(InfoChange.Value)
1352   Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& ResyncChange : ResyncChanges)
1354     Вызывает AccumulatedResyncChanges.FindOrAdd(ResyncChange.Key).Append(ResyncChange.Value)
1366   Если (Transactor)
1368     Вызывает Transactor->Update(InfoChanges, ResyncChanges)
1374   Если (GHandleNoticesImmediately || !GUndo)
1376     Вызывает HandleAccumulatedNotices()
```

<a id="sym-407129"></a>

## AUsdStageActor::HandleAccumulatedNotices

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1381 · function

```
void AUsdStageActor::HandleAccumulatedNotices()
```

AST · строки 1381–1977

```
1383 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::HandleAccumulatedNotices)
1385 Ветка препроцессора — #if USE_USD_SDK
1387   Если (AccumulatedInfoChanges.Num() == 0 && AccumulatedResyncChanges.Num() == 0 && !bLayerReloaded)
1389     Завершает вызов без значения
1392   Объявляет — const UE::FUsdStage& Stage = GetOrOpenUsdStage();
1393   Если (!Stage)
1395     Завершает вызов без значения
1403   Объявляет — const UE::FUsdStage& BaseStage = GetBaseUsdStage();
1404   Объявляет — const UE::FSdfLayer& StageRoot = BaseStage.GetRootLayer();
1405   Если (!StageRoot)
1407     Завершает вызов без значения
1410   Если (!FUsdStageActorImpl::DoesPathPointToLayer(RootLayer.FilePath, StageRoot))
1412     Завершает вызов без значения
1416   Если (!AssetCache)
1418     Вызывает SetupAssetCacheIfNeeded()
1420   Если (!ensure(AssetCache))
1423     Вызывает CloseUsdStage()
1424     Завершает вызов без значения
1426   Объявляет — UUsdAssetCache3::FUsdScopedReferencer ScopedReferencer{AssetCache, this};
1430   Объявляет — const bool bAlwaysMarkDirty = true;
1431   Вызывает Modify(bAlwaysMarkDirty)
1435   Объявляет — FScopedBlockMonitoringChangesForTransaction BlockMonitoring{LevelSequenceHelper};
1437   Объявляет — bool bHasResync = AccumulatedResyncChanges.Num() > 0;
1442   Объявляет — bool bNeedsAnimationReload = bLayerReloaded;
1445   Объявляет — TMap<UE::FSdfPath, bool> SortedPrimsChangedList;
1447   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FillSortedPrimsChangedList)
1449   Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& InfoChange : AccumulatedInfoChanges)
1451     Объявляет — UE::FSdfPath ObjectPath{*InfoChange.Key};
1453     Объявляет — UE::FSdfPath PrimPath = ObjectPath.GetAbsoluteRootOrPrimPath().StripAllVariantSelections();
1455     Объявляет — FString PropertyName;
1456     Если (ObjectPath.IsPropertyPath())
1458       Записывает в PropertyName значение ObjectPath.GetName()
1463     Объявляет — bool bIsResync = false;
1464     Объявляет — static const TSet<FString> PrimResyncProperties = { *UsdToUnreal::ConvertToken(UnrealIdentifiers::UnrealControlRigPath), *UsdToUnreal::ConvertToken(UnrealIdentifiers::UnrealUseFKControlRig), *UsdToUnreal::ConvertToken(UnrealIdentifiers::UnrealControlRigReduceKeys), *UsdToUnreal::ConvertToken(UnrealIdentifiers::UnrealControlRigReductionTolerance), // For now we need to do this as we need to refresh the material slot info on the info cache if these // update... this is of course way too aggressive, although it's unlikely people will be manually editing these. // TODO: More nuanced info cache updates UnrealIdentifiers::PrimvarsDisplayColor, UnrealIdentifiers::PrimvarsDisplayOpacity, UnrealIdentifiers::DoubleSided, // When we change these UsdGeomModelAPI attributes we may need to create a new component type // for the prim (as it may now need/stop needing an alternate draw mode component) UnrealIdentifiers::ModelDrawMode, UnrealIdentifiers::ModelApplyDrawMode, // Collapsing changes need to resync to build the new collapsed/uncollapsed meshes *UsdToUnreal::ConvertToken(UnrealIdentifiers::UnrealCollapsingAttr), // Physics collision attribute change needs to rebuild the collision shape *UsdToUnreal::ConvertToken(pxr::UsdPhysicsTokens->physicsCollisionEnabled), *UsdToUnreal::ConvertToken(pxr::UsdPhysicsTokens->physicsApproximation), // We put all of the audio info directly on the section, so if any of these change then we need to re-add the prim // to the sequencer, and potentially generate a new audio asset *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->filePath), *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->auralMode), *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->playbackMode), *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->startTime), *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->endTime), *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->mediaOffset), *UsdToUnreal::ConvertToken(pxr::UsdMediaTokens->gain) };
1494     Если (PrimPath.IsAbsoluteRootOrPrimPath() && PrimResyncProperties.Contains(PropertyName))
1496       Записывает в bIsResync значение true
1497       Записывает в bHasResync значение true
1498       Записывает в bNeedsAnimationReload значение true
1502     Перебор — for (const UsdUtils::FSdfChangeListEntry& ObjectChange : InfoChange.Value)
1507       Если (ObjectChange.Flags.bDidChangeRelationshipTargets)
1509         Записывает в bIsResync значение true
1510         Записывает в bHasResync значение true
1520         Объявляет — UE::FUsdPrim ChangedPrim = Stage.GetPrimAtPath(PrimPath);
1521         Если (ChangedPrim && ChangedPrim.IsA(TEXT("GeomSubset")))
1523           Записывает в PrimPath значение PrimPath.GetParentPath()
1526         Переходит к следующей итерации — continue;
1530       Если (PrimPath.IsAbsoluteRootPath())
1532         Перебор — for (const UsdUtils::FAttributeChange& FieldChange : ObjectChange.FieldChanges)
1534           Объявляет — static const TSet<FString> StageResyncProperties = {TEXT("metersPerUnit"), TEXT("upAxis")};
1535           Если (StageResyncProperties.Contains(FieldChange.Field))
1537             Записывает в bIsResync значение true
1538             Записывает в bHasResync значение true
1539             Выходит из ближайшего цикла или switch — break;
1545         Если (ObjectChange.SubLayerChanges.Num() > 0)
1547           Записывает в bNeedsAnimationReload значение true
1555     Вызывает SortedPrimsChangedList.Add(PrimPath, bIsResync)
1559   Перебор — for (const TPair<FString, TArray<UsdUtils::FSdfChangeListEntry>>& ResyncChange : AccumulatedResyncChanges)
1561     Объявляет — UE::FSdfPath PrimPath = UE::FSdfPath(*ResyncChange.Key).GetAbsoluteRootOrPrimPath().StripAllVariantSelections();
1563     Объявляет — const bool bIsResync = true;
1564     Вызывает SortedPrimsChangedList.Add(PrimPath, bIsResync)
1572   Объявляет — TOptional<TGuardValue<ITransaction*>> SuppressTransaction;
1573   Если (this->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
1575     Вызывает SuppressTransaction.Emplace(GUndo, nullptr)
1578   Объявляет — FScopedSlowTask RefreshStageTask(4, LOCTEXT("ProcessingUSDStageUpdates", "Processing USD Stage updates"));
1579   Вызывает RefreshStageTask.MakeDialogDelayed(0.25f)
1581   Объявляет — FScopedUsdMessageLog ScopedMessageLog;
1583   Если (BBoxCache.IsValid() && bHasResync)
1585     Вызывает BBoxCache->Clear()
1588   Операция — enum class EPrimUpdateType : uint8 { MaterialBind, // "Weaker" than an info change: We just need to make sure we update material overrides for this prim's component
		Info,			 // An attribute/metadata value changed. We may need to regenerate assets, but at most update components for that one prim
		Resync,			 // Drastic change. We need to regenerate all assets and components for the prim's entire subtree }
1595   Объявляет — TFunction<void(TMap<UE::FSdfPath, EPrimUpdateType>&)> SortAndCleanPrimsToUpdate = [](TMap<UE::FSdfPath, EPrimUpdateType>& InOutMap) { TRACE_CPUPROFILER_EVENT_SCOPE(SortAndCleanPrimsToUpdate); // Force traversal of parent before child (not needed for cleaning up, but very much needed later for reloading assets/components) InOutMap.KeySort( [](const UE::FSdfPath& A, const UE::FSdfPath& B) -> bool { return A < B; } ); // Strip child paths for resyncs as processing a parent means we already process the children anyway. // This is not the same for info changes: We may have an info change for a parent and child component // in the same change block, and we really want to call UpdateComponents for both then TMap<UE::FSdfPath, EPrimUpdateType> CleanedPairs; CleanedPairs.Reserve(InOutMap.Num()); TSet<UE::FSdfPath> ResyncedPaths; ResyncedPaths.Reserve(InOutMap.Num()); for (const TPair<UE::FSdfPath, EPrimUpdateType>& Pair : InOutMap) { const UE::FSdfPath& ThisPrim = Pair.Key; bool bIsResync = Pair.Value == EPrimUpdateType::Resync; bool bRemoveThisPath = false; // Note: UE::FSdfPath::GetPrefixes() does not return the pseudoroot path "/"! for (const UE::FSdfPath& Prefix : ThisPrim.GetPrefixes()) { if (ResyncedPaths.Contains(Prefix)) { bRemoveThisPath = true; break; } } if (bRemoveThisPath) { continue; } CleanedPairs.Add(Pair); if (bIsResync) { ResyncedPaths.Add(ThisPrim); // Resyncing the root prim automatically means we have to resync the entire stage: There is no // point checking for anything else. Since we sort the keys this should always come first, if // present, so we can just break here. // // Note that this is how we reload stages, so it should happen relatively often if (ThisPrim == UE::FSdfPath::AbsoluteRootPath()) { break; } } } Swap(CleanedPairs, InOutMap); };
1656   Объявляет — TFunction<void(const UE::FSdfPath&, EPrimUpdateType, TMap<UE::FSdfPath, EPrimUpdateType>&, TMap<UE::FSdfPath, EPrimUpdateType>&)> RecursiveCollectPrimsToUpdate;
1658   Записывает в RecursiveCollectPrimsToUpdate значение [this, &RecursiveCollectPrimsToUpdate, &Stage]( const UE::FSdfPath& PrimPath, EPrimUpdateType UpdateType, TMap<UE::FSdfPath, EPrimUpdateType>& OutPrimsToUpdate, TMap<UE::FSdfPath, EPrimUpdateType>& InOutVisitedPaths ) { TRACE_CPUPROFILER_EVENT_SCOPE(RecursiveCollectPrimsToUpdate); // Allow revisiting a prim if we're resyncing: This is a cheap way of making sure we mark the
		// resynced prims as resynced, or else we may recurse into them while traversing another prim and preemptively
		// mark them as visited, and because we always recurse with resync=false we'd assume those aren't resyncs.
		// By that same reason this shouldn't be that expensive, as we'll only ever potentially revisit the prims
		// that are the actual roots of the resyncs
		EPrimUpdateType* LastVisitedUpdateType = InOutVisitedPaths.Find(PrimPath);
		if (LastVisitedUpdateType && (uint8)*LastVisitedUpdateType >= (uint8)UpdateType)
		{
			return;
		}
		InOutVisitedPaths.Add(PrimPath, UpdateType);

		// In some cases USD sends us notices about prims that don't exist anymore: If you rename X to Y, // both X and Y will be on the notice change list, even though X doesn't exist on the stage anymore.
		// It's easy to just ignore those here by doing this, but we could also pay attention to the flags // on the notice and try to guess if a rename took place, if needed if (UsdInfoCache->GetInner().ContainsInfoAboutPrim(PrimPath)) { // We always want the unwound path here. We'll take care to only ever register main prims that are
			// themselves uncollapsed or collapsed roots, but there's nothing stopping the user from manually // modifying directly a collapsed prim that is not an aux prim of it's collapsed root (e.g. some
			// parent prim of a point instancer prototype). If we retrieved a main prim for a prim like that,
			// we'd only get that prim itself, and assume we need to spawn assets/components for it (which we // really don't if it's collapsed) UE::FSdfPath UnwoundPath = UsdInfoCache->GetInner().UnwindToNonCollapsedPath(PrimPath, ECollapsingType::Assets); EPrimUpdateType& UnwoundUpdateType = OutPrimsToUpdate.FindOrAdd(UnwoundPath); UnwoundUpdateType = (EPrimUpdateType)FMath::Max((uint8)UnwoundUpdateType, (uint8)UpdateType); } // We don't need to recurse via material bind links: Nothing else is affected by a mesh component refreshing
		// its material overrides in response to an original material prim update
		if (UpdateType == EPrimUpdateType::MaterialBind)
		{
			return;
		}

		// Imagine we have a stage like this:
		// 		/parent/child1
		// 		/other
		// And "child1" is marked as an aux prim for "other". What happens if we resync "parent"? Since a resync means
		// the subtree is arbitrarily rebuilt, it means we probably want to update "other" too, which is what this does.
		// Note that parent and child could be fully independent, uncollapsed prims, without main/aux links between them.
		// We have to do this on both the stage and old info cache because the change may also have meant that aux/main links
		// have been modified (i.e. "other" could depend on "child" only now, or only on the old state of the stage, but
		// we'll still have those assets on the UE level either way, so we need to refresh them) if (UpdateType == EPrimUpdateType::Resync) { const TArray<UE::FSdfPath>& NewChildren = UsdInfoCache->GetInner().GetChildren(PrimPath); for (const UE::FSdfPath& Child : NewChildren) { RecursiveCollectPrimsToUpdate(Child, EPrimUpdateType::Info, OutPrimsToUpdate, InOutVisitedPaths); } } TSet<UE::FSdfPath> NewMainPrims = UsdInfoCache->GetInner().GetMainPrims(PrimPath); TSet<UE::FSdfPath> NewMaterialUsers = UsdInfoCache->GetInner().GetMaterialUsers(PrimPath); OutPrimsToUpdate.Reserve(OutPrimsToUpdate.Num() + NewMainPrims.Num() + NewMaterialUsers.Num()); for (const UE::FSdfPath& NewPrimPath : NewMainPrims) { // If our original USD notice resyncs PrimPath, its subtree will need to be rebuilt, yes, // but external prims that depend on prim path (its "main prims") won't need to be *recursively* resynced.
			// Their hierarchies are fine, they just need to be updated to the fact that PrimPath changed. That is
			// at most a component update, or regenerating the asset for that particular main prim, but it's entire // hierarchy doesn't need to be rebuilt RecursiveCollectPrimsToUpdate(NewPrimPath, EPrimUpdateType::Info, OutPrimsToUpdate, InOutVisitedPaths); } for (const UE::FSdfPath& NewPrimPath : NewMaterialUsers) { RecursiveCollectPrimsToUpdate(NewPrimPath, EPrimUpdateType::MaterialBind, OutPrimsToUpdate, InOutVisitedPaths); } }
1742   Объявляет — TMap<UE::FSdfPath, EPrimUpdateType> PrimsToUpdate;
1744   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CollectOldPathsToUpdate)
1746   Вызывает PrimsToUpdate.Reserve(SortedPrimsChangedList.Num())
1749   Объявляет — TMap<UE::FSdfPath, EPrimUpdateType> VisitedPaths;
1750   Перебор — for (const TPair<UE::FSdfPath, bool>& PrimChangedInfo : SortedPrimsChangedList)
1752     Объявляет — const UE::FSdfPath PrimPath = PrimChangedInfo.Key;
1753     Объявляет — const bool bIsResync = PrimChangedInfo.Value;
1758     Вызывает RecursiveCollectPrimsToUpdate(PrimPath, bIsResync ? EPrimUpdateType::Resync : EPrimUpdateType::Info, PrimsToUpdate, VisitedPaths)
1761   Вызывает SortAndCleanPrimsToUpdate(PrimsToUpdate)
1765   Если (UsdInfoCache && bHasResync)
1768     Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext(this, TEXT("/"));
1770     Объявляет — TArray<UE::FSdfPath> ResyncPaths;
1771     Вызывает ResyncPaths.Reserve(SortedPrimsChangedList.Num())
1772     Перебор — for (const TPair<UE::FSdfPath, bool>& Pair : SortedPrimsChangedList)
1774       Если (Pair.Value)
1776         Вызывает ResyncPaths.Add(Pair.Key)
1780     Записывает в ResyncedPrimsForThisTransaction значение ResyncPaths
1781     Вызывает UsdInfoCache->GetInner().RebuildCacheForSubtrees(ResyncPaths, TranslationContext.Get())
1792     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CollectNewPathsToUpdate)
1794     Объявляет — TMap<UE::FSdfPath, EPrimUpdateType> VisitedPaths;
1795     Перебор — for (const TPair<UE::FSdfPath, bool>& PrimChangedInfo : SortedPrimsChangedList)
1797       Объявляет — const UE::FSdfPath PrimPath = PrimChangedInfo.Key;
1798       Объявляет — const bool bIsResync = PrimChangedInfo.Value;
1799       Вызывает RecursiveCollectPrimsToUpdate(PrimPath, bIsResync ? EPrimUpdateType::Resync : EPrimUpdateType::Info, PrimsToUpdate, VisitedPaths)
1801     Вызывает SortAndCleanPrimsToUpdate(PrimsToUpdate)
1805   Если (bHasResync)
1807     Вызывает FUsdStageActorImpl::DeselectActorsAndComponents(this)
1810   Объявляет — bool bHasLoadedOrAbandonedAssets = false;
1812   Вызывает RefreshStageTask.EnterProgressFrame()
1813   Объявляет — FScopedSlowTask CleanUpAssetsTask(PrimsToUpdate.Num(), LOCTEXT("CleaningUpAssets", "Cleaning up old assets"));
1815   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CleaningUpAssets)
1817   Перебор — for (const TPair<UE::FSdfPath, EPrimUpdateType>& PrimChangedInfo : PrimsToUpdate)
1819     Вызывает CleanUpAssetsTask.EnterProgressFrame()
1821     Объявляет — const UE::FSdfPath& PrimPath = PrimChangedInfo.Key;
1822     Объявляет — const bool bIsResync = PrimChangedInfo.Value == EPrimUpdateType::Resync;
1824     Объявляет — const bool bForEntireSubtree = bIsResync;
1825     Обновляет bHasLoadedOrAbandonedAssets операцией |= с UnloadAssets(PrimPath, bForEntireSubtree)
1829   Вызывает RefreshStageTask.EnterProgressFrame()
1830   Объявляет — FScopedSlowTask CleanUpComponentsTask(PrimsToUpdate.Num(), LOCTEXT("CleaningUpComponents", "Cleaning up actors and components"));
1832   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CleaningUpComponents)
1834   Перебор — for (const TPair<UE::FSdfPath, EPrimUpdateType>& PrimChangedInfo : PrimsToUpdate)
1836     Вызывает CleanUpComponentsTask.EnterProgressFrame()
1838     Объявляет — const UE::FSdfPath PrimPath = PrimChangedInfo.Key;
1839     Объявляет — const bool bIsResync = PrimChangedInfo.Value == EPrimUpdateType::Resync;
1841     Если (bIsResync && PrimPath.IsAbsoluteRootOrPrimPath())
1843       Если (UUsdPrimTwin* UsdPrimTwin = GetRootPrimTwin()->Find(PrimPath.GetString()))
1845         Вызывает UsdPrimTwin->Clear()
1853   Объявляет — bool bSequenceWasOpened = false;
1854   Если (bNeedsAnimationReload)
1856     Записывает в bSequenceWasOpened значение RegenerateLevelSequence()
1863   Если (UsdInfoCache)
1865     Вызывает UsdInfoCache->GetInner().ResetTranslatedPrototypes()
1868   Вызывает RefreshStageTask.EnterProgressFrame()
1869   Объявляет — FScopedSlowTask RegenerateAssetsTask(PrimsToUpdate.Num(), LOCTEXT("RegeneratingAssets", "Regenerating assets"));
1871   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RegeneratingAssets)
1873   Перебор — for (const TPair<UE::FSdfPath, EPrimUpdateType>& PrimChangedInfo : PrimsToUpdate)
1875     Вызывает RegenerateAssetsTask.EnterProgressFrame()
1877     Объявляет — const UE::FSdfPath& PrimPath = PrimChangedInfo.Key;
1878     Объявляет — const bool bIsResync = PrimChangedInfo.Value == EPrimUpdateType::Resync;
1880     Объявляет — UE::FUsdPrim PrimToUpdate = Stage.GetPrimAtPath(PrimPath);
1884     Если (!UsdInfoCache->GetInner().ContainsInfoAboutPrim(PrimPath))
1886       Вызывает ensure(!PrimToUpdate)
1887       Переходит к следующей итерации — continue;
1889     Вызывает ensure(PrimToUpdate)
1891     Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext( this, PrimPath.GetString() );
1896     Объявляет — bool bThisPrimLoadedAssets = false;
1897     Если (bIsResync)
1899       Обновляет bThisPrimLoadedAssets операцией |= с LoadAssets(*TranslationContext, PrimToUpdate)
1901     Иначе
1903       Обновляет bThisPrimLoadedAssets операцией |= с LoadAsset(*TranslationContext, PrimToUpdate)
1905     Обновляет bHasLoadedOrAbandonedAssets операцией |= с bThisPrimLoadedAssets
1909   Вызывает RefreshStageTask.EnterProgressFrame()
1910   Объявляет — FScopedSlowTask RegenerateComponentsTask(PrimsToUpdate.Num(), LOCTEXT("RegeneratingComponents", "Regenerating components"));
1912   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RegeneratingComponents)
1914   Перебор — for (const TPair<UE::FSdfPath, EPrimUpdateType>& PrimChangedInfo : PrimsToUpdate)
1916     Вызывает RegenerateComponentsTask.EnterProgressFrame()
1918     Объявляет — const UE::FSdfPath PrimPath = PrimChangedInfo.Key;
1919     Объявляет — const bool bIsResync = PrimChangedInfo.Value == EPrimUpdateType::Resync;
1921     Если (!UsdInfoCache->GetInner().ContainsInfoAboutPrim(PrimPath))
1923       Переходит к следующей итерации — continue;
1926     Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext( this, PrimPath.GetString() );
1931     Вызывает UpdatePrim(PrimPath, bIsResync, *TranslationContext)
1932     Вызывает TranslationContext->CompleteTasks()
1939   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnPrimChangedBroadcast)
1941   Перебор — for (const TPair<UE::FSdfPath, EPrimUpdateType>& PrimChangedInfo : PrimsToUpdate)
1943     Объявляет — const bool bIsResync = PrimChangedInfo.Value == EPrimUpdateType::Resync;
1944     Вызывает OnPrimChanged.Broadcast(PrimChangedInfo.Key.GetString(), bIsResync)
1948   Если (bHasResync)
1950     Вызывает FUsdStageActorImpl::RepairExternalSequencerBindings()
1953   Если (bSequenceWasOpened)
1955     Вызывает OpenLevelSequence()
1958   Ветка препроцессора — #if WITH_EDITOR
1959     Если (GIsEditor && GEditor && !IsGarbageCollecting())
1961       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastingEditorEvents)
1963       Если (bHasResync)
1965         Вызывает GEditor->BroadcastLevelActorListChanged()
1968       Вызывает GEditor->RedrawLevelEditingViewports()
1974 Вызывает AccumulatedInfoChanges.Reset()
1975 Вызывает AccumulatedResyncChanges.Reset()
1976 Записывает в bLayerReloaded значение false
```

<a id="sym-407130"></a>

## AUsdStageActor::HandleAccumulatedNotices::__anon83b9e2fa0802

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1596 · function

```
AUsdStageActor::HandleAccumulatedNotices::__anon83b9e2fa0802(TMap<UE::FSdfPath, EPrimUpdateType>& InOutMap)
```

Лямбда AST · строки 1596–1653

```
1595 Захват лямбды — []
1597 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortAndCleanPrimsToUpdate)
1600 Вызывает InOutMap.KeySort( [](const UE::FSdfPath& A, const UE::FSdfPath& B) -> bool { return A < B; } )
1610 Объявляет — TMap<UE::FSdfPath, EPrimUpdateType> CleanedPairs;
1611 Вызывает CleanedPairs.Reserve(InOutMap.Num())
1612 Объявляет — TSet<UE::FSdfPath> ResyncedPaths;
1613 Вызывает ResyncedPaths.Reserve(InOutMap.Num())
1614 Перебор — for (const TPair<UE::FSdfPath, EPrimUpdateType>& Pair : InOutMap)
1616   Объявляет — const UE::FSdfPath& ThisPrim = Pair.Key;
1617   Объявляет — bool bIsResync = Pair.Value == EPrimUpdateType::Resync;
1619   Объявляет — bool bRemoveThisPath = false;
1622   Перебор — for (const UE::FSdfPath& Prefix : ThisPrim.GetPrefixes())
1624     Если (ResyncedPaths.Contains(Prefix))
1626       Записывает в bRemoveThisPath значение true
1627       Выходит из ближайшего цикла или switch — break;
1630   Если (bRemoveThisPath)
1632     Переходит к следующей итерации — continue;
1635   Вызывает CleanedPairs.Add(Pair)
1637   Если (bIsResync)
1639     Вызывает ResyncedPaths.Add(ThisPrim)
1646     Если (ThisPrim == UE::FSdfPath::AbsoluteRootPath())
1648       Выходит из ближайшего цикла или switch — break;
1652 Вызывает Swap(CleanedPairs, InOutMap)
```

<a id="sym-407131"></a>

## AUsdStageActor::HandleAccumulatedNotices::__anon83b9e2fa0802::__anon83b9e2fa0902

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1602 · function

```
bool AUsdStageActor::HandleAccumulatedNotices::__anon83b9e2fa0802::__anon83b9e2fa0902(const UE::FSdfPath& A, const UE::FSdfPath& B)
```

Лямбда AST · строки 1602–1604

```
1601 Захват лямбды — []
1603 Возвращает A < B
```

<a id="sym-407132"></a>

## AUsdStageActor::HandleAccumulatedNotices::__anon83b9e2fa0a02

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1664 · function

```
AUsdStageActor::HandleAccumulatedNotices::__anon83b9e2fa0a02( const UE::FSdfPath& PrimPath, EPrimUpdateType UpdateType, TMap<UE::FSdfPath, EPrimUpdateType>& OutPrimsToUpdate, TMap<UE::FSdfPath, EPrimUpdateType>& InOutVisitedPaths )
```

Лямбда AST · строки 1664–1739

```
1658 Захват лямбды — [this, &RecursiveCollectPrimsToUpdate, &Stage]
1665 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RecursiveCollectPrimsToUpdate)
1672 Объявляет — EPrimUpdateType* LastVisitedUpdateType = InOutVisitedPaths.Find(PrimPath);
1673 Если (LastVisitedUpdateType && (uint8)*LastVisitedUpdateType >= (uint8)UpdateType)
1675   Завершает вызов без значения
1677 Вызывает InOutVisitedPaths.Add(PrimPath, UpdateType)
1683 Если (UsdInfoCache->GetInner().ContainsInfoAboutPrim(PrimPath))
1691   Объявляет — UE::FSdfPath UnwoundPath = UsdInfoCache->GetInner().UnwindToNonCollapsedPath(PrimPath, ECollapsingType::Assets);
1692   Объявляет — EPrimUpdateType& UnwoundUpdateType = OutPrimsToUpdate.FindOrAdd(UnwoundPath);
1693   Записывает в UnwoundUpdateType значение (EPrimUpdateType)FMath::Max((uint8)UnwoundUpdateType, (uint8)UpdateType)
1698 Если (UpdateType == EPrimUpdateType::MaterialBind)
1700   Завершает вызов без значения
1712 Если (UpdateType == EPrimUpdateType::Resync)
1714   Объявляет — const TArray<UE::FSdfPath>& NewChildren = UsdInfoCache->GetInner().GetChildren(PrimPath);
1715   Перебор — for (const UE::FSdfPath& Child : NewChildren)
1717     Вызывает RecursiveCollectPrimsToUpdate(Child, EPrimUpdateType::Info, OutPrimsToUpdate, InOutVisitedPaths)
1721 Объявляет — TSet<UE::FSdfPath> NewMainPrims = UsdInfoCache->GetInner().GetMainPrims(PrimPath);
1722 Объявляет — TSet<UE::FSdfPath> NewMaterialUsers = UsdInfoCache->GetInner().GetMaterialUsers(PrimPath);
1724 Вызывает OutPrimsToUpdate.Reserve(OutPrimsToUpdate.Num() + NewMainPrims.Num() + NewMaterialUsers.Num())
1726 Перебор — for (const UE::FSdfPath& NewPrimPath : NewMainPrims)
1733   Вызывает RecursiveCollectPrimsToUpdate(NewPrimPath, EPrimUpdateType::Info, OutPrimsToUpdate, InOutVisitedPaths)
1735 Перебор — for (const UE::FSdfPath& NewPrimPath : NewMaterialUsers)
1737   Вызывает RecursiveCollectPrimsToUpdate(NewPrimPath, EPrimUpdateType::MaterialBind, OutPrimsToUpdate, InOutVisitedPaths)
```

<a id="sym-407133"></a>

## AUsdStageActor::Reset

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 1979 · function

```
void AUsdStageActor::Reset()
```

AST · строки 1979–1998

```
1981 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::Reset)
1984 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Modify)
1985 Вызывает Modify()
1989 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Reset)
1990 Вызывает Super::Reset()
1993 Объявляет — bool bUnloadIfNeeded = true;
1994 Вызывает CloseUsdStage(bUnloadIfNeeded)
1996 Записывает в Time значение 0.f
1997 Вызывает RootLayer.FilePath.Empty()
```

<a id="sym-407134"></a>

## AUsdStageActor::StopListeningToUsdNotices

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2000 · function

```
void AUsdStageActor::StopListeningToUsdNotices()
```

Передаёт управление IsBlockedFromUsdNotices.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2000–2003

```
2002 Вызывает IsBlockedFromUsdNotices.Increment()
```

<a id="sym-407135"></a>

## AUsdStageActor::ResumeListeningToUsdNotices

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2005 · function

```
void AUsdStageActor::ResumeListeningToUsdNotices()
```

Передаёт управление IsBlockedFromUsdNotices.Decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2005–2008

```
2007 Вызывает IsBlockedFromUsdNotices.Decrement()
```

<a id="sym-407136"></a>

## AUsdStageActor::IsListeningToUsdNotices

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2010 · function

```
bool AUsdStageActor::IsListeningToUsdNotices() const
```

AST · строки 2010–2013

```
2012 Возвращает IsBlockedFromUsdNotices.GetValue() == 0
```

<a id="sym-407137"></a>

## AUsdStageActor::StopMonitoringLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2015 · function

```
void AUsdStageActor::StopMonitoringLevelSequence()
```

Передаёт управление LevelSequenceHelper.StopMonitoringChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2015–2018

```
2017 Вызывает LevelSequenceHelper.StopMonitoringChanges()
```

<a id="sym-407138"></a>

## AUsdStageActor::ResumeMonitoringLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2020 · function

```
void AUsdStageActor::ResumeMonitoringLevelSequence()
```

Передаёт управление LevelSequenceHelper.StartMonitoringChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2020–2023

```
2022 Вызывает LevelSequenceHelper.StartMonitoringChanges()
```

<a id="sym-407139"></a>

## AUsdStageActor::BlockMonitoringLevelSequenceForThisTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2025 · function

```
void AUsdStageActor::BlockMonitoringLevelSequenceForThisTransaction()
```

Передаёт управление LevelSequenceHelper.BlockMonitoringChangesForThisTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2025–2028

```
2027 Вызывает LevelSequenceHelper.BlockMonitoringChangesForThisTransaction()
```

<a id="sym-407140"></a>

## AUsdStageActor::GetOrCreatePrimTwin

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2030 · function

```
UUsdPrimTwin * AUsdStageActor::GetOrCreatePrimTwin(const UE::FSdfPath & UsdPrimPath)
```

AST · строки 2030–2059

```
2032 Объявляет — const FString PrimPath = UsdPrimPath.GetString();
2033 Объявляет — const FString ParentPrimPath = UsdPrimPath.GetParentPath().GetString();
2035 Объявляет — UUsdPrimTwin* RootTwin = GetRootPrimTwin();
2036 Объявляет — UUsdPrimTwin* UsdPrimTwin = RootTwin->Find(PrimPath);
2037 Объявляет — UUsdPrimTwin* ParentUsdPrimTwin = RootTwin->Find(ParentPrimPath);
2039 Объявляет — const UE::FUsdPrim Prim = GetOrOpenUsdStage().GetPrimAtPath(UsdPrimPath);
2041 Если (!Prim)
2043   Возвращает nullptr
2046 Если (!ParentUsdPrimTwin)
2048   Записывает в ParentUsdPrimTwin значение RootUsdTwin
2051 Если (!UsdPrimTwin)
2053   Записывает в UsdPrimTwin значение &ParentUsdPrimTwin->AddChild(*PrimPath)
2055   Вызывает UsdPrimTwin->OnDestroyed.AddUObject(this, &AUsdStageActor::OnUsdPrimTwinDestroyed)
2058 Возвращает UsdPrimTwin
```

<a id="sym-407141"></a>

## AUsdStageActor::ExpandPrim

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2061 · function

```
UUsdPrimTwin * AUsdStageActor::ExpandPrim(const UE::FUsdPrim & Prim,bool bResync,FUsdSchemaTranslationContext & TranslationContext,TOptional<bool> bParentHasAnimatedVisibility)
```

AST · строки 2061–2338

```
2068 Объявляет — UUsdPrimTwin* UsdPrimTwin = nullptr;
2069 Ветка препроцессора — #if USE_USD_SDK
2076   Если (!Prim || !Prim.IsActive() || !Prim.IsDefined())
2078     Возвращает nullptr
2081   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::ExpandPrim)
2083   Записывает в UsdPrimTwin значение GetOrCreatePrimTwin(Prim.GetPrimPath())
2085   Если (!UsdPrimTwin)
2087     Возвращает nullptr
2090   Объявляет — bool bExpandChildren = true;
2092   Если (TranslationContext.bIsJustRepopulatingLevelSequence)
2096     Записывает в bExpandChildren значение UsdPrimTwin->GetChildren().Num() > 0
2098   Иначе
2098     Если (!TranslationContext.bIsJustRepopulatingLevelSequence)
2100       Если (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get() .CreateTranslatorForSchema(TranslationContext.AsShared(), UE::FUsdTyped(Prim)))
2103         Если (bResync && !UsdPrimTwin->SceneComponent.IsValid())
2105           Записывает в UsdPrimTwin->SceneComponent значение SchemaTranslator->CreateComponents()
2107         Иначе
2109           Объявляет — USceneComponent* TwinSceneComponent = UsdPrimTwin->SceneComponent.Get();
2111           Вызывает ObjectsToWatch.Remove(TwinSceneComponent)
2112           Если (Prim.IsA(TEXT("Camera")))
2114             Если (ACineCameraActor* CameraActor = Cast<ACineCameraActor>(SceneComponent->GetOwner()))
2116               Вызывает ObjectsToWatch.Remove(CameraActor->GetCineCameraComponent())
2119           Иначе
2119             Если (Prim.IsA(TEXT("PointInstancer")))
2121               Перебор — for (const TObjectPtr<USceneComponent>& Child : TwinSceneComponent->GetAttachChildren())
2123                 Объявляет — UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(Child.Get());
2124                 Вызывает ObjectsToWatch.Remove(ISMComponent)
2127           Вызывает SchemaTranslator->UpdateComponents(TwinSceneComponent)
2130         Записывает в bExpandChildren значение bResync && !SchemaTranslator->CollapsesChildren(ECollapsingType::Components)
2139   Если (!bParentHasAnimatedVisibility.IsSet())
2141     Объявляет — bool bHasVisibilityAnimationParent = false;
2142     Объявляет — UE::FUsdPrim ParentPrim = Prim.GetParent();
2143     Цикл с условием — while (ParentPrim && !ParentPrim.IsPseudoRoot())
2145       Если (UsdUtils::HasAnimatedVisibility(ParentPrim))
2147         Записывает в bHasVisibilityAnimationParent значение true
2148         Выходит из ближайшего цикла или switch — break;
2151       Записывает в ParentPrim значение ParentPrim.GetParent()
2154     Записывает в bParentHasAnimatedVisibility значение bHasVisibilityAnimationParent
2157   Если (bExpandChildren)
2169     Записывает в bParentHasAnimatedVisibility значение bParentHasAnimatedVisibility.GetValue() || UsdUtils::HasAnimatedVisibility(Prim)
2171     Объявляет — USceneComponent* ContextParentComponent = TranslationContext.ParentComponent;
2173     Если (UsdPrimTwin->SceneComponent.IsValid())
2175       Записывает в ContextParentComponent значение UsdPrimTwin->SceneComponent.Get()
2178     Объявляет — TGuardValue<USceneComponent*> ParentComponentGuard(TranslationContext.ParentComponent, ContextParentComponent);
2180     Объявляет — const bool bTraverseInstanceProxies = true;
2181     Объявляет — const TArray<UE::FUsdPrim> PrimChildren = Prim.GetFilteredChildren(bTraverseInstanceProxies);
2183     Перебор — for (const UE::FUsdPrim& ChildPrim : PrimChildren)
2185       Вызывает ExpandPrim(ChildPrim, bResync, TranslationContext, bParentHasAnimatedVisibility)
2189   Объявляет — USceneComponent* TwinSceneComponent = UsdPrimTwin->SceneComponent.Get();
2190   Если (TwinSceneComponent && !TranslationContext.bIsJustRepopulatingLevelSequence)
2192     Ветка препроцессора — #if WITH_EDITOR
2193       Если (TwinSceneComponent->IsA<UGeometryCacheComponent>() || TwinSceneComponent->IsA<USkyLightComponent>())
2195         Вызывает TwinSceneComponent->PostEditChange()
2199     Если (!TwinSceneComponent->IsRegistered())
2201       Вызывает TwinSceneComponent->RegisterComponent()
2204     Вызывает ObjectsToWatch.Add(TwinSceneComponent, UsdPrimTwin->PrimPath)
2207     Если (Prim.IsA(TEXT("Camera")))
2209       Если (ACineCameraActor* CameraActor = Cast<ACineCameraActor>(TwinSceneComponent->GetOwner()))
2211         Вызывает ObjectsToWatch.Add(CameraActor->GetCineCameraComponent(), UsdPrimTwin->PrimPath)
2214     Иначе
2214       Если (Prim.IsA(TEXT("PointInstancer")))
2217         Объявляет — UsdUtils::FCaseSensitiveStringSet PrototypePaths = FUsdStageActorImpl::GetPointInstancerPrototypes(Prim);
2219         Объявляет — const TArray<TObjectPtr<USceneComponent>>& ChildComponents = TwinSceneComponent->GetAttachChildren();
2220         Перебор — for (const TObjectPtr<USceneComponent>& Child : ChildComponents)
2222           Объявляет — UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(Child.Get());
2223           Если (!ISMComponent)
2225             Переходит к следующей итерации — continue;
2228           Объявляет — UStaticMesh* ISMMesh = ISMComponent->GetStaticMesh();
2229           Если (!ISMMesh)
2231             Переходит к следующей итерации — continue;
2234           Объявляет — UUsdAssetUserData* UserData = UsdUnreal::ObjectUtils::GetAssetUserData(ISMMesh);
2235           Если (!UserData)
2237             Переходит к следующей итерации — continue;
2240           Перебор — for (const FString& Path : UserData->PrimPaths)
2242             Если (PrototypePaths.Contains(Path))
2244               Вызывает ObjectsToWatch.Add(ISMComponent, Path)
2252   Объявляет — bool bIsAnimated = bParentHasAnimatedVisibility.GetValue();
2255   Если (!bIsAnimated)
2257     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(TwinSceneComponent))
2259       Если (SkeletalMeshComponent->AnimationData.AnimToPlay)
2261         Записывает в bIsAnimated значение true
2272   Записывает в bIsAnimated значение bIsAnimated || Prim.IsA(TEXT("SpatialAudio")) || UsdUtils::IsAnimated(Prim)
2274   Объявляет — TOptional<bool> bHasAnimatedBounds;
2275   Если (EUsdDrawMode DrawMode = UsdUtils::GetAppliedDrawMode(Prim); DrawMode != EUsdDrawMode::Default)
2277     Объявляет — const bool bUseExtentsHint = true;
2278     Объявляет — const bool bIgnoreVisibility = false;
2279     Записывает в bHasAnimatedBounds значение UsdUtils::HasAnimatedBounds(Prim, static_cast<EUsdPurpose>(PurposesToLoad), bUseExtentsHint, bIgnoreVisibility)
2281     Объявляет — const bool bDefault = false;
2282     Если (bHasAnimatedBounds.Get(bDefault))
2284       Записывает в bIsAnimated значение true
2288       Если (USceneComponent* PrimTwinsComponent = UsdPrimTwin->SceneComponent.Get())
2290         Вызывает PrimTwinsComponent->SetMobility(EComponentMobility::Movable)
2295   Объявляет — const FString HashedPrimPath = UsdUtils::AddHashToPrimPath(UsdPrimTwin->PrimPath);
2297   Если (bIsAnimated)
2299     Объявляет — const bool bForceVisibilityTracks = bParentHasAnimatedVisibility.GetValue();
2300     Вызывает LevelSequenceHelper.AddPrim(*UsdPrimTwin, bForceVisibilityTracks, bHasAnimatedBounds)
2301     Вызывает PrimsToAnimate.Add(HashedPrimPath)
2303   Иначе
2305     Вызывает PrimsToAnimate.Remove(HashedPrimPath)
2306     Вызывает LevelSequenceHelper.RemovePrim(*UsdPrimTwin)
2311   Если (Prim.IsA(TEXT("Skeleton")))
2313     Объявляет — UE::FUsdPrim PrimWithSchema;
2314     Если (UsdUtils::PrimHasSchema(Prim, UnrealIdentifiers::ControlRigAPI))
2316       Записывает в PrimWithSchema значение Prim
2319     Если (PrimWithSchema)
2321       Вызывает LevelSequenceHelper.UpdateControlRigTracks(*UsdPrimTwin)
2327       Вызывает PrimsToAnimate.Add(HashedPrimPath)
2328       Вызывает LevelSequenceHelper.AddPrim(*UsdPrimTwin)
2332       Вызывает UsdPrimTwin->SceneComponent->SetMobility(EComponentMobility::Movable)
2337 Возвращает UsdPrimTwin
```

<a id="sym-407142"></a>

## AUsdStageActor::UpdatePrim

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2340 · function

```
void AUsdStageActor::UpdatePrim(const UE::FSdfPath & InUsdPrimPath,bool bResync,FUsdSchemaTranslationContext & TranslationContext)
```

AST · строки 2340–2360

```
2342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::UpdatePrim)
2344 Объявляет — FScopedSlowTask SlowTask(1.f, LOCTEXT("UpdatingUSDPrim", "Updating USD Prim"));
2345 Вызывает SlowTask.MakeDialogDelayed(0.25f)
2346 Вызывает SlowTask.EnterProgressFrame()
2348 Объявляет — UE::FSdfPath UsdPrimPath = InUsdPrimPath;
2350 Если (!UsdPrimPath.IsAbsoluteRootOrPrimPath())
2352   Записывает в UsdPrimPath значение UsdPrimPath.GetAbsoluteRootOrPrimPath()
2355 Если (UsdPrimPath.IsAbsoluteRootOrPrimPath())
2357   Объявляет — UE::FUsdPrim PrimToExpand = GetOrOpenUsdStage().GetPrimAtPath(UsdPrimPath);
2358   Вызывает ExpandPrim(PrimToExpand, bResync, TranslationContext)
```

<a id="sym-407143"></a>

## AUsdStageActor::GetUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2362 · function

```
const UE::FUsdStage & AUsdStageActor::GetUsdStage() const
```

Выбирает возвращаемое выражение по условию IsolatedStage. При истинном условии вычисляется IsolatedStage, при ложном — UsdStage.

Границы Ctags · строки 2362–2365

```
2364 Возвращает IsolatedStage ? IsolatedStage : UsdStage
```

<a id="sym-407144"></a>

## AUsdStageActor::GetBaseUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2367 · function

```
const UE::FUsdStage & AUsdStageActor::GetBaseUsdStage() const
```

Границы Ctags · строки 2367–2370

```
2369 Возвращает UsdStage
```

<a id="sym-407145"></a>

## AUsdStageActor::GetIsolatedUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2372 · function

```
const UE::FUsdStage & AUsdStageActor::GetIsolatedUsdStage() const
```

Границы Ctags · строки 2372–2375

```
2374 Возвращает IsolatedStage
```

<a id="sym-407146"></a>

## AUsdStageActor::SetUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2377 · function

```
void AUsdStageActor::SetUsdStage(const UE::FUsdStage & NewStage)
```

AST · строки 2377–2425

```
2379 Если (UsdStage == NewStage)
2381   Завершает вызов без значения
2384 Объявляет — const bool bMarkDirty = false;
2385 Вызывает Modify(bMarkDirty)
2388 Если (!UsdStage)
2390   Вызывает OnPreStageChanged.Broadcast()
2393 Вызывает UnloadUsdStage()
2394 Вызывает CloseUsdStage()
2396 Объявляет — FString RelativeFilePath = NewStage.GetRootLayer().GetIdentifier();
2397 Ветка препроцессора — #if USE_USD_SDK
2398   Если (!RelativeFilePath.IsEmpty() && !FPaths::IsRelative(RelativeFilePath) && !RelativeFilePath.StartsWith(UnrealIdentifiers::IdentifierPrefix))
2400     Записывает в RelativeFilePath значение UsdUtils::MakePathRelativeToProjectDir(RelativeFilePath)
2403 Записывает в RootLayer.FilePath значение RelativeFilePath
2405 Записывает в UsdStage значение NewStage
2406 Записывает в IsolatedStage значение UE::FUsdStage{}
2408 Если (UsdStage)
2410   Вызывает UsdStage.SetEditTarget(UsdStage.GetRootLayer())
2412   Вызывает UsdStage.SetInterpolationType(InterpolationType)
2414   Вызывает UsdListener.Register(UsdStage)
2416   Ветка препроцессора — #if USE_USD_SDK
2418     Объявляет — const bool bCreateIfNeeded = false;
2419     Вызывает UsdUtils::GetUEPersistentStateSublayer(UsdStage, bCreateIfNeeded)
2423 Вызывает LoadUsdStage()
2424 Вызывает OnStageChanged.Broadcast()
```

<a id="sym-407147"></a>

## AUsdStageActor::GetOrOpenUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2427 · function

```
UE::FUsdStage & AUsdStageActor::GetOrOpenUsdStage()
```

Границы Ctags · строки 2427–2432

```
2429 Вызывает OpenUsdStage()
2431 Возвращает IsolatedStage ? IsolatedStage : UsdStage
```

<a id="sym-407148"></a>

## AUsdStageActor::SetRootLayer

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2434 · function

```
void AUsdStageActor::SetRootLayer(const FString & RootFilePath)
```

AST · строки 2434–2472

```
2436 Объявляет — FString RelativeFilePath = RootFilePath;
2437 Ветка препроцессора — #if USE_USD_SDK
2438   Если (!RelativeFilePath.IsEmpty() && !FPaths::IsRelative(RelativeFilePath) && !RelativeFilePath.StartsWith(UnrealIdentifiers::IdentifierPrefix))
2440     Записывает в RelativeFilePath значение UsdUtils::MakePathRelativeToProjectDir(RootFilePath)
2445 Если (UsdStage)
2447   Объявляет — const UE::FSdfLayer& StageRootLayer = UsdStage.GetRootLayer();
2448   Если (StageRootLayer)
2450     Если (FUsdStageActorImpl::DoesPathPointToLayer(RelativeFilePath, StageRootLayer))
2452       Завершает вызов без значения
2457 Объявляет — const bool bMarkDirty = false;
2458 Вызывает Modify(bMarkDirty)
2460 Вызывает UnloadUsdStage()
2461 Вызывает CloseUsdStage()
2462 Записывает в RootLayer.FilePath значение RelativeFilePath
2466 Объявляет — const bool bOpenIfNeeded = true;
2467 Вызывает LoadUsdStage(bOpenIfNeeded)
2471 Вызывает UsdUnreal::Analytics::CollectSchemaAnalytics(UsdStage, TEXT("Open"))
```

<a id="sym-407149"></a>

## AUsdStageActor::SetStageState

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2474 · function

```
void AUsdStageActor::SetStageState(EUsdStageState NewState)
```

AST · строки 2474–2502

```
2476 Если (NewState == StageState)
2478   Завершает вызов без значения
2481 Объявляет — const bool bMarkDirty = false;
2482 Вызывает Modify(bMarkDirty)
2484 Записывает в StageState значение NewState
2485 Если (StageState == EUsdStageState::Closed)
2487   Вызывает UnloadUsdStage()
2488   Вызывает CloseUsdStage()
2490 Иначе
2490   Если (StageState == EUsdStageState::Opened)
2492     Вызывает UnloadUsdStage()
2493     Вызывает OpenUsdStage()
2495   Иначе
2495     Если (StageState == EUsdStageState::OpenedAndLoaded)
2499       Объявляет — const bool bOpenIfNeeded = true;
2500       Вызывает LoadUsdStage(bOpenIfNeeded)
```

<a id="sym-407150"></a>

## AUsdStageActor::SetAssetCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2505 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AUsdStageActor::SetAssetCache(UUsdAssetCache2 * NewCache)
```

AST · строки 2505–2507

```
2506 Пустое тело функции.
```

<a id="sym-407151"></a>

## AUsdStageActor::SetUsdAssetCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2510 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AUsdStageActor::SetUsdAssetCache(UUsdAssetCache3 * NewCache)
```

AST · строки 2510–2527

```
2512 Если (NewCache == AssetCache)
2514   Завершает вызов без значения
2517 Объявляет — const bool bMarkDirty = false;
2518 Вызывает Modify(bMarkDirty)
2520 Если (AssetCache)
2522   Вызывает AssetCache->RemoveAllReferencerAssets(this)
2523   Вызывает AssetCache->RequestDelayedAssetAutoCleanup()
2526 Записывает в AssetCache значение NewCache
```

<a id="sym-407152"></a>

## AUsdStageActor::SetInitialLoadSet

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2529 · function

```
void AUsdStageActor::SetInitialLoadSet(EUsdInitialLoadSet NewLoadSet)
```

AST · строки 2529–2541

```
2531 Если (NewLoadSet == InitialLoadSet)
2533   Завершает вызов без значения
2536 Объявляет — const bool bMarkDirty = false;
2537 Вызывает Modify(bMarkDirty)
2539 Записывает в InitialLoadSet значение NewLoadSet
2540 Вызывает LoadUsdStage()
```

<a id="sym-407153"></a>

## AUsdStageActor::SetInterpolationType

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2543 · function

```
void AUsdStageActor::SetInterpolationType(EUsdInterpolationType NewType)
```

AST · строки 2543–2555

```
2545 Если (NewType == InterpolationType)
2547   Завершает вызов без значения
2550 Объявляет — const bool bMarkDirty = false;
2551 Вызывает Modify(bMarkDirty)
2553 Записывает в InterpolationType значение NewType
2554 Вызывает LoadUsdStage()
```

<a id="sym-407154"></a>

## AUsdStageActor::SetGeometryCacheImport

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2557 · function

```
void AUsdStageActor::SetGeometryCacheImport(EGeometryCacheImport ImportOption)
```

AST · строки 2557–2569

```
2559 Если (ImportOption == GeometryCacheImport)
2561   Завершает вызов без значения
2564 Объявляет — const bool bMarkDirty = false;
2565 Вызывает Modify(bMarkDirty)
2567 Записывает в GeometryCacheImport значение ImportOption
2568 Вызывает LoadUsdStage()
```

<a id="sym-407155"></a>

## AUsdStageActor::SetUsePrimKindsForCollapsing

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2571 · function

```
void AUsdStageActor::SetUsePrimKindsForCollapsing(bool bUse)
```

AST · строки 2571–2583

```
2573 Если (bUse == bUsePrimKindsForCollapsing)
2575   Завершает вызов без значения
2578 Объявляет — const bool bMarkDirty = false;
2579 Вызывает Modify(bMarkDirty)
2581 Записывает в bUsePrimKindsForCollapsing значение bUse
2582 Вызывает LoadUsdStage()
```

<a id="sym-407156"></a>

## AUsdStageActor::SetKindsToCollapse

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2585 · function

```
void AUsdStageActor::SetKindsToCollapse(int32 NewKindsToCollapse)
```

AST · строки 2585–2612

```
2587 Объявляет — const EUsdDefaultKind NewEnum = (EUsdDefaultKind)NewKindsToCollapse;
2588 Объявляет — EUsdDefaultKind Result = NewEnum;
2591 Если (EnumHasAnyFlags(NewEnum, EUsdDefaultKind::Model))
2593   Обновляет Result операцией |= с (EUsdDefaultKind::Component | EUsdDefaultKind::Group | EUsdDefaultKind::Assembly)
2597 Если (EnumHasAnyFlags(NewEnum, EUsdDefaultKind::Group))
2599   Обновляет Result операцией |= с (EUsdDefaultKind::Assembly)
2602 Если ((int32)Result == KindsToCollapse)
2604   Завершает вызов без значения
2607 Объявляет — const bool bMarkDirty = false;
2608 Вызывает Modify(bMarkDirty)
2610 Записывает в KindsToCollapse значение (int32)Result
2611 Вызывает LoadUsdStage()
```

<a id="sym-407157"></a>

## AUsdStageActor::SetMergeIdenticalMaterialSlots

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2614 · function

```
void AUsdStageActor::SetMergeIdenticalMaterialSlots(bool bMerge)
```

AST · строки 2614–2626

```
2616 Если (bMerge == bMergeIdenticalMaterialSlots)
2618   Завершает вызов без значения
2621 Объявляет — const bool bMarkDirty = false;
2622 Вызывает Modify(bMarkDirty)
2624 Записывает в bMergeIdenticalMaterialSlots значение bMerge
2625 Вызывает LoadUsdStage()
```

<a id="sym-407158"></a>

## AUsdStageActor::SetShareAssetsForIdenticalPrims

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2628 · function

```
void AUsdStageActor::SetShareAssetsForIdenticalPrims(bool bShare)
```

AST · строки 2628–2640

```
2630 Если (bShare == bShareAssetsForIdenticalPrims)
2632   Завершает вызов без значения
2635 Объявляет — const bool bMarkDirty = false;
2636 Вызывает Modify(bMarkDirty)
2638 Записывает в bShareAssetsForIdenticalPrims значение bShare
2639 Вызывает LoadUsdStage()
```

<a id="sym-407159"></a>

## AUsdStageActor::SetReuseIdenticalAssets

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2643 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AUsdStageActor::SetReuseIdenticalAssets(bool bReuse)
```

AST · строки 2643–2645

```
2644 Пустое тело функции.
```

<a id="sym-407160"></a>

## AUsdStageActor::SetCollapseTopLevelPointInstancers

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2648 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AUsdStageActor::SetCollapseTopLevelPointInstancers(bool bCollapse)
```

AST · строки 2648–2650

```
2649 Пустое тело функции.
```

<a id="sym-407161"></a>

## AUsdStageActor::SetPurposesToLoad

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2652 · function

```
void AUsdStageActor::SetPurposesToLoad(int32 NewPurposesToLoad)
```

AST · строки 2652–2668

```
2654 Если (NewPurposesToLoad == PurposesToLoad)
2656   Завершает вызов без значения
2659 Объявляет — const bool bMarkDirty = false;
2660 Вызывает Modify(bMarkDirty)
2662 Записывает в PurposesToLoad значение NewPurposesToLoad
2663 Если (BBoxCache.IsValid())
2665   Вызывает BBoxCache->SetIncludedPurposes(static_cast<EUsdPurpose>(PurposesToLoad))
2667 Вызывает LoadUsdStage()
```

<a id="sym-407162"></a>

## AUsdStageActor::SetNaniteTriangleThreshold

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2670 · function

```
void AUsdStageActor::SetNaniteTriangleThreshold(int32 NewNaniteTriangleThreshold)
```

AST · строки 2670–2682

```
2672 Если (NewNaniteTriangleThreshold == NaniteTriangleThreshold)
2674   Завершает вызов без значения
2677 Объявляет — const bool bMarkDirty = false;
2678 Вызывает Modify(bMarkDirty)
2680 Записывает в NaniteTriangleThreshold значение NewNaniteTriangleThreshold
2681 Вызывает LoadUsdStage()
```

<a id="sym-407163"></a>

## AUsdStageActor::SetRenderContext

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2684 · function

```
void AUsdStageActor::SetRenderContext(const FName & NewRenderContext)
```

AST · строки 2684–2696

```
2686 Если (NewRenderContext == RenderContext)
2688   Завершает вызов без значения
2691 Объявляет — const bool bMarkDirty = false;
2692 Вызывает Modify(bMarkDirty)
2694 Записывает в RenderContext значение NewRenderContext
2695 Вызывает LoadUsdStage()
```

<a id="sym-407164"></a>

## AUsdStageActor::SetMaterialPurpose

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2698 · function

```
void AUsdStageActor::SetMaterialPurpose(const FName & NewMaterialPurpose)
```

AST · строки 2698–2710

```
2700 Если (NewMaterialPurpose == MaterialPurpose)
2702   Завершает вызов без значения
2705 Объявляет — const bool bMarkDirty = false;
2706 Вызывает Modify(bMarkDirty)
2708 Записывает в MaterialPurpose значение NewMaterialPurpose
2709 Вызывает LoadUsdStage()
```

<a id="sym-407165"></a>

## AUsdStageActor::SetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2712 · function

```
void AUsdStageActor::SetRootMotionHandling(EUsdRootMotionHandling NewHandlingStrategy)
```

AST · строки 2712–2724

```
2714 Если (NewHandlingStrategy == RootMotionHandling)
2716   Завершает вызов без значения
2719 Объявляет — const bool bMarkDirty = false;
2720 Вызывает Modify(bMarkDirty)
2722 Записывает в RootMotionHandling значение NewHandlingStrategy
2723 Вызывает LoadUsdStage()
```

<a id="sym-407166"></a>

## AUsdStageActor::SetFallbackCollisionType

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2726 · function

```
void AUsdStageActor::SetFallbackCollisionType(EUsdCollisionType NewCollisionType)
```

AST · строки 2726–2738

```
2728 Если (NewCollisionType == FallbackCollisionType)
2730   Завершает вызов без значения
2733 Объявляет — const bool bMarkDirty = false;
2734 Вызывает Modify(bMarkDirty)
2736 Записывает в FallbackCollisionType значение NewCollisionType
2737 Вызывает LoadUsdStage()
```

<a id="sym-407167"></a>

## AUsdStageActor::SetSubdivisionLevel

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2740 · function

```
void AUsdStageActor::SetSubdivisionLevel(int32 NewSubdivisionLevel)
```

AST · строки 2740–2752

```
2742 Если (NewSubdivisionLevel == SubdivisionLevel)
2744   Завершает вызов без значения
2747 Объявляет — const bool bMarkDirty = false;
2748 Вызывает Modify(bMarkDirty)
2750 Записывает в SubdivisionLevel значение NewSubdivisionLevel
2751 Вызывает LoadUsdStage()
```

<a id="sym-407168"></a>

## AUsdStageActor::SetCollectMetadata

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2754 · function

```
void AUsdStageActor::SetCollectMetadata(bool bNewCollectValue)
```

AST · строки 2754–2766

```
2756 Если (bNewCollectValue == MetadataOptions.bCollectMetadata)
2758   Завершает вызов без значения
2761 Объявляет — const bool bMarkDirty = false;
2762 Вызывает Modify(bMarkDirty)
2764 Записывает в MetadataOptions.bCollectMetadata значение bNewCollectValue
2765 Вызывает LoadUsdStage()
```

<a id="sym-407169"></a>

## AUsdStageActor::SetCollectFromEntireSubtrees

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2768 · function

```
void AUsdStageActor::SetCollectFromEntireSubtrees(bool bNewCollectValue)
```

AST · строки 2768–2780

```
2770 Если (bNewCollectValue == MetadataOptions.bCollectFromEntireSubtrees)
2772   Завершает вызов без значения
2775 Объявляет — const bool bMarkDirty = false;
2776 Вызывает Modify(bMarkDirty)
2778 Записывает в MetadataOptions.bCollectFromEntireSubtrees значение bNewCollectValue
2779 Вызывает LoadUsdStage()
```

<a id="sym-407170"></a>

## AUsdStageActor::SetCollectOnComponents

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2782 · function

```
void AUsdStageActor::SetCollectOnComponents(bool bNewCollectValue)
```

AST · строки 2782–2794

```
2784 Если (bNewCollectValue == MetadataOptions.bCollectOnComponents)
2786   Завершает вызов без значения
2789 Объявляет — const bool bMarkDirty = false;
2790 Вызывает Modify(bMarkDirty)
2792 Записывает в MetadataOptions.bCollectOnComponents значение bNewCollectValue
2793 Вызывает LoadUsdStage()
```

<a id="sym-407171"></a>

## AUsdStageActor::SetBlockedPrefixFilters

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2796 · function

```
void AUsdStageActor::SetBlockedPrefixFilters(const TArray<FString> & NewFilters)
```

AST · строки 2796–2808

```
2798 Если (NewFilters == MetadataOptions.BlockedPrefixFilters)
2800   Завершает вызов без значения
2803 Объявляет — const bool bMarkDirty = false;
2804 Вызывает Modify(bMarkDirty)
2806 Записывает в MetadataOptions.BlockedPrefixFilters значение NewFilters
2807 Вызывает LoadUsdStage()
```

<a id="sym-407172"></a>

## AUsdStageActor::SetInvertFilters

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2810 · function

```
void AUsdStageActor::SetInvertFilters(bool bNewInvertValue)
```

AST · строки 2810–2822

```
2812 Если (bNewInvertValue == MetadataOptions.bInvertFilters)
2814   Завершает вызов без значения
2817 Объявляет — const bool bMarkDirty = false;
2818 Вызывает Modify(bMarkDirty)
2820 Записывает в MetadataOptions.bInvertFilters значение bNewInvertValue
2821 Вызывает LoadUsdStage()
```

<a id="sym-407173"></a>

## AUsdStageActor::GetTime

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2824 · function

```
float AUsdStageActor::GetTime() const
```

AST · строки 2824–2827

```
2826 Возвращает Time
```

<a id="sym-407174"></a>

## AUsdStageActor::SetTime

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2829 · function

```
void AUsdStageActor::SetTime(float InTime)
```

AST · строки 2829–2846

```
2831 Если (InTime == Time)
2833   Завершает вызов без значения
2836 Объявляет — const bool bMarkDirty = false;
2837 Вызывает Modify(bMarkDirty)
2839 Записывает в Time значение InTime
2840 Если (BBoxCache.IsValid())
2842   Вызывает BBoxCache->SetTime(Time)
2845 Вызывает Refresh()
```

<a id="sym-407175"></a>

## AUsdStageActor::GetLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2848 · function

```
ULevelSequence * AUsdStageActor::GetLevelSequence() const
```

AST · строки 2848–2851

```
2850 Возвращает LevelSequence
```

<a id="sym-407176"></a>

## AUsdStageActor::GetGeneratedComponent

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2853 · function

```
USceneComponent * AUsdStageActor::GetGeneratedComponent(const FString & PrimPath) const
```

AST · строки 2853–2880

```
2855 Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
2856 Если (!CurrentStage || StageState != EUsdStageState::OpenedAndLoaded)
2858   Возвращает nullptr
2862 Объявляет — UE::FSdfPath UsdPath{*PrimPath};
2863 Если (!CurrentStage.GetPrimAtPath(UsdPath))
2865   Возвращает nullptr
2868 Объявляет — FString UncollapsedPath = PrimPath;
2869 Если (UsdInfoCache)
2871   Записывает в UncollapsedPath значение UsdInfoCache->GetInner().UnwindToNonCollapsedPath(UsdPath, ECollapsingType::Components).GetString()
2874 Если (UUsdPrimTwin* UsdPrimTwin = GetRootPrimTwin()->Find(UncollapsedPath))
2876   Возвращает UsdPrimTwin->GetSceneComponent()
2879 Возвращает nullptr
```

<a id="sym-407177"></a>

## AUsdStageActor::GetGeneratedAssets

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2882 · function

```
TArray<UObject * > AUsdStageActor::GetGeneratedAssets(const FString & PrimPath) const
```

AST · строки 2882–2917

```
2884 Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
2885 Если (!CurrentStage || StageState != EUsdStageState::OpenedAndLoaded)
2887   Возвращает {}
2891 Объявляет — UE::FSdfPath UsdPath{*PrimPath};
2892 Если (!CurrentStage.GetPrimAtPath(UsdPath))
2894   Возвращает {}
2897 Если (!PrimLinkCache || !UsdInfoCache)
2899   Возвращает {}
2903 Объявляет — TArray<TWeakObjectPtr<UObject>> AssetsPtrs = PrimLinkCache->GetInner().GetAllAssetsForPrim(UsdPath);
2904 Если (AssetsPtrs.Num() == 0 && UsdInfoCache->GetInner().IsPathCollapsed(UsdPath, ECollapsingType::Assets))
2906   Записывает в UsdPath значение UsdInfoCache->GetInner().UnwindToNonCollapsedPath(UsdPath, ECollapsingType::Assets)
2907   Записывает в AssetsPtrs значение PrimLinkCache->GetInner().GetAllAssetsForPrim(UsdPath)
2910 Объявляет — TArray<UObject*> Assets;
2911 Вызывает Assets.Reserve(AssetsPtrs.Num())
2912 Перебор — for (const TWeakObjectPtr<UObject>& Asset : AssetsPtrs)
2914   Вызывает Assets.Add(Asset.Get())
2916 Возвращает Assets
```

<a id="sym-407178"></a>

## AUsdStageActor::GetSourcePrimPath

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2919 · function

```
FString AUsdStageActor::GetSourcePrimPath(const UObject * Object) const
```

AST · строки 2919–2951

```
2921 Объявляет — UUsdPrimTwin* RootUsdPrimTwin = GetRootPrimTwin();
2923 Объявляет — const USceneComponent* Component = Cast<const USceneComponent>(Object);
2924 Если (!Component)
2928   Если (const AActor* Actor = Cast<AActor>(Object))
2930     Записывает в Component значение Actor->GetRootComponent()
2934 Если (Component && RootUsdTwin)
2936   Если (UUsdPrimTwin* UsdPrimTwin = RootUsdPrimTwin->Find(Component))
2938     Возвращает UsdPrimTwin->PrimPath
2941 Иначе
2941   Если (PrimLinkCache)
2943     Объявляет — const TArray<UE::FSdfPath> FoundPaths = PrimLinkCache->GetInner().GetPrimsForAsset(Object);
2944     Если (FoundPaths.Num() > 0)
2946       Возвращает FoundPaths[0].GetString()
2950 Возвращает FString()
```

<a id="sym-407179"></a>

## AUsdStageActor::OpenUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 2953 · function

```
void AUsdStageActor::OpenUsdStage()
```

AST · строки 2953–3025

```
2956 Если (UsdStage || RootLayer.FilePath.IsEmpty() || StageState == EUsdStageState::Closed)
2958   Завершает вызов без значения
2961 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::OpenUsdStage)
2963 Объявляет — TOptional<TGuardValue<ITransaction*>> SuppressTransaction;
2964 Если (GDiscardUndoBufferOnStageOpenClose)
2966   Вызывает SuppressTransaction.Emplace(GUndo, nullptr)
2967   Вызывает RequestDelayedTransactorReset()
2970 Объявляет — FScopedUsdMessageLog ScopedLog;
2972 Объявляет — FString AbsPath;
2973 Если (!RootLayer.FilePath.StartsWith(UnrealIdentifiers::IdentifierPrefix) && FPaths::IsRelative(RootLayer.FilePath))
2977   Объявляет — FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
2978   Записывает в AbsPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(ProjectDir, RootLayer.FilePath))
2980 Иначе
2982   Записывает в AbsPath значение RootLayer.FilePath
2985 Если (UsdStage && (FPaths::IsSamePath(UsdStage.GetRootLayer().GetRealPath(), AbsPath)))
2987   Завершает вызов без значения
2990 Вызывает OnPreStageChanged.Broadcast()
2992 Записывает в UsdStage значение UnrealUSDWrapper::OpenStage(*AbsPath, InitialLoadSet)
2993 Записывает в IsolatedStage значение UE::FUsdStage{}
2995 Если (UsdStage)
2997   Если (!UsdStage.IsEditTargetValid())
2999     Вызывает UsdStage.SetEditTarget(UsdStage.GetRootLayer())
3002   Вызывает UsdStage.SetInterpolationType(InterpolationType)
3004   Вызывает UsdListener.Register(UsdStage)
3006   Ветка препроцессора — #if USE_USD_SDK
3008     Объявляет — const bool bCreateIfNeeded = false;
3009     Вызывает UsdUtils::GetUEPersistentStateSublayer(UsdStage, bCreateIfNeeded)
3012 Иначе
3017   Вызывает USD_LOG_USERERROR(FText::Format( LOCTEXT("FailedToOpenStage", "Failed to open USD stage '{0}'"), FText::FromString(*RootLayer.FilePath) ))
3021   Записывает в RootLayer значение FFilePath{}
3024 Вызывает OnStageChanged.Broadcast()
```

<a id="sym-407180"></a>

## AUsdStageActor::CloseUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3027 · function

```
void AUsdStageActor::CloseUsdStage(bool bUnloadIfNeeded)
```

AST · строки 3027–3056

```
3029 Объявляет — TOptional<TGuardValue<ITransaction*>> SuppressTransaction;
3030 Если (GDiscardUndoBufferOnStageOpenClose)
3032   Вызывает SuppressTransaction.Emplace(GUndo, nullptr)
3033   Вызывает RequestDelayedTransactorReset()
3036 Объявляет — const bool bStageWasOpened = static_cast<bool>(UsdStage);
3037 Если (bStageWasOpened)
3039   Вызывает OnPreStageChanged.Broadcast()
3041   Если (bUnloadIfNeeded)
3043     Вызывает UnloadUsdStage()
3047 Вызывает FUsdStageActorImpl::DiscardStage(UsdStage, this)
3048 Записывает в UsdStage значение UE::FUsdStage()
3049 Записывает в IsolatedStage значение UE::FUsdStage()
3050 Вызывает LevelSequenceHelper.Init(UE::FUsdStage())
3052 Если (bStageWasOpened)
3054   Вызывает OnStageChanged.Broadcast()
```

<a id="sym-407181"></a>

## AUsdStageActor::OnBeginPIE

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3059 · function

```
void AUsdStageActor::OnBeginPIE(bool bIsSimulating)
```

AST · строки 3059–3066

```
3062 Объявляет — const bool bTransient = false;
3063 Вызывает UpdateSpawnedObjectsTransientFlag(bTransient)
3065 Записывает в bIsTransitioningIntoPIE значение true
```

<a id="sym-407182"></a>

## AUsdStageActor::OnPostPIEStarted

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3068 · function

```
void AUsdStageActor::OnPostPIEStarted(bool bIsSimulating)
```

AST · строки 3068–3081

```
3071 Объявляет — const bool bTransient = true;
3072 Вызывает UpdateSpawnedObjectsTransientFlag(bTransient)
3074 Записывает в bIsTransitioningIntoPIE значение false
3080 Вызывает AnimatePrims()
```

<a id="sym-407183"></a>

## AUsdStageActor::OnObjectsReplaced

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3083 · function

```
void AUsdStageActor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ObjectReplacementMap)
```

AST · строки 3083–3161

```
3085 Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass());
3086 Если (!BPClass)
3088   Завершает вызов без значения
3091 Объявляет — UBlueprint* BP = Cast<UBlueprint>(BPClass->ClassGeneratedBy);
3092 Если (!BP)
3094   Завершает вызов без значения
3099 Если (AUsdStageActor* NewActor = Cast<AUsdStageActor>(ObjectReplacementMap.FindRef(this)))
3101   Если (FRecompilationTracker::IsBeingCompiled(BP))
3105     Записывает в NewActor->UsdStage значение UsdStage
3106     Записывает в NewActor->IsolatedStage значение IsolatedStage
3108     Записывает в NewActor->LevelSequenceHelper значение MoveTemp(LevelSequenceHelper)
3109     Записывает в NewActor->LevelSequence значение LevelSequence
3110     Записывает в NewActor->BlendShapesByPath значение MoveTemp(BlendShapesByPath)
3112     Вызывает NewActor->UsdListener.Register(NewActor->UsdStage)
3115     Записывает в NewActor->OnActorDestroyed значение OnActorDestroyed
3116     Записывает в NewActor->OnActorLoaded значение OnActorLoaded
3117     Записывает в NewActor->OnStageChanged значение OnStageChanged
3118     Записывает в NewActor->OnPreStageChanged значение OnPreStageChanged
3119     Записывает в NewActor->OnPrimChanged значение OnPrimChanged
3121     Записывает в NewActor->AssetCache значение AssetCache
3135     Записывает в NewActor->RootUsdTwin значение DuplicateObject(RootUsdTwin, NewActor, NewActor->RootUsdTwin.GetFName())
3136     Записывает в NewActor->UsdInfoCache значение DuplicateObject(UsdInfoCache, NewActor, NewActor->UsdInfoCache.GetFName())
3137     Записывает в NewActor->PrimLinkCache значение DuplicateObject(PrimLinkCache, NewActor, NewActor->PrimLinkCache.GetFName())
3141     Записывает в NewActor->BBoxCache значение BBoxCache
3142     Записывает в BBoxCache значение nullptr
3144     Записывает в NewActor->ResyncedPrimsForThisTransaction значение ResyncedPrimsForThisTransaction
3148     Записывает в NewActor->bIsTransitioningIntoPIE значение bIsTransitioningIntoPIE
3149     Записывает в NewActor->bIsModifyingAProperty значение bIsModifyingAProperty
3150     Записывает в NewActor->bIsUndoRedoing значение bIsUndoRedoing
3152     Вызывает NewActor->IsBlockedFromUsdNotices.Set(IsBlockedFromUsdNotices.GetValue())
3153     Записывает в NewActor->OldRootLayer значение OldRootLayer
3157     Объявляет — const bool bUnloadIfNeeded = false;
3158     Вызывает CloseUsdStage(bUnloadIfNeeded)
```

<a id="sym-407184"></a>

## AUsdStageActor::OnLevelActorDeleted

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3163 · function

```
void AUsdStageActor::OnLevelActorDeleted(AActor * DeletedActor)
```

AST · строки 3163–3173

```
3167 Если (RootLayer.FilePath == OldRootLayer.FilePath && FUsdStageActorImpl::ObjectNeedsMultiUserTag(DeletedActor, this))
3170   Объявляет — TSet<UObject*> VisitedObjects;
3171   Вызывает FUsdStageActorImpl::AllowListComponentHierarchy(DeletedActor->GetRootComponent(), VisitedObjects)
```

<a id="sym-407185"></a>

## AUsdStageActor::LoadUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3177 · function

```
void AUsdStageActor::LoadUsdStage(bool bOpenIfNeeded)
```

AST · строки 3177–3331

```
3179 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::LoadUsdStage)
3183 Если (!RootLayer.FilePath.IsEmpty())
3185   Вызывает SetupAssetCacheIfNeeded()
3186   Если (!ensure(AssetCache))
3188     Вызывает RootLayer.FilePath.Empty()
3189     Завершает вызов без значения
3196 Если (AssetCache)
3198   Вызывает AssetCache->RescanAssetDirectory()
3201 Объявляет — TOptional<TGuardValue<ITransaction*>> SuppressTransaction;
3202 Если (GDiscardUndoBufferOnStageOpenClose)
3204   Вызывает SuppressTransaction.Emplace(GUndo, nullptr)
3205   Вызывает RequestDelayedTransactorReset()
3208 Если (!UsdStage && bOpenIfNeeded)
3210   Вызывает OpenUsdStage()
3211   Если (!UsdStage)
3213     Завершает вызов без значения
3217 Если (StageState != EUsdStageState::OpenedAndLoaded)
3219   Завершает вызов без значения
3222 Объявляет — double StartTime = FPlatformTime::Cycles64();
3224 Объявляет — FScopedSlowTask SlowTask(1.f, LOCTEXT("LoadingUDStage", "Loading USD Stage"));
3225 Вызывает SlowTask.MakeDialogDelayed(0.25f)
3230 Вызывает BlockMonitoringLevelSequenceForThisTransaction()
3232 Вызывает ObjectsToWatch.Reset()
3234 Вызывает FUsdStageActorImpl::DeselectActorsAndComponents(this)
3236 Объявляет — UUsdPrimTwin* RootTwin = GetRootPrimTwin();
3237 Вызывает RootTwin->Clear()
3238 Записывает в RootTwin->PrimPath значение TEXT("/")
3240 Объявляет — FScopedUsdMessageLog ScopedMessageLog;
3242 Объявляет — UUsdAssetCache3::FUsdScopedReferencer ScopedReferencer{AssetCache, this};
3243 Вызывает AssetCache->MarkAssetsAsStale()
3245 Объявляет — UE::FUsdStage StageToLoad = GetUsdStage();
3247 Если (UsdInfoCache)
3249   Вызывает UsdInfoCache->GetInner().ResetTranslatedPrototypes()
3252 Объявляет — const bool bSequenceWasOpened = RegenerateLevelSequence();
3254 Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext(this, RootTwin->PrimPath);
3256 Вызывает SlowTask.EnterProgressFrame(0.1f)
3257 Вызывает PrimLinkCache->Modify()
3258 Вызывает PrimLinkCache->GetInner().RemoveAllAssetPrimLinks()
3259 Вызывает UsdInfoCache->Modify()
3260 Вызывает UsdInfoCache->GetInner().RebuildCacheForSubtrees({UE::FSdfPath::AbsoluteRootPath()}, TranslationContext.Get())
3262 Вызывает SlowTask.EnterProgressFrame(0.7f)
3263 Объявляет — const bool bLoadedOrAbandonedAssets = LoadAssets(*TranslationContext, StageToLoad.GetPseudoRoot());
3265 Вызывает SlowTask.EnterProgressFrame(0.2f)
3266 Вызывает UpdatePrim(StageToLoad.GetPseudoRoot().GetPrimPath(), true, *TranslationContext)
3268 Вызывает TranslationContext->CompleteTasks()
3271 Если (StageToLoad.GetRootLayer() && IsActorInitialized())
3273   Вызывает SetTime(StageToLoad.GetRootLayer().GetStartTimeCode())
3281   Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass()))
3283     Объявляет — UWorld* World = GetWorld();
3284     Если (World && World->WorldType == EWorldType::EditorPreview)
3288       Если (AUsdStageActor* CDO = Cast<AUsdStageActor>(GetClass()->GetDefaultObject()))
3290         Вызывает CDO->SetTime(GetTime())
3296 Вызывает FUsdStageActorImpl::RepairExternalSequencerBindings()
3298 Ветка препроцессора — #if WITH_EDITOR
3299   Если (GIsEditor && GEditor && !IsGarbageCollecting())
3301     Вызывает GEditor->BroadcastLevelActorListChanged()
3302     Вызывает GEditor->RedrawLevelEditingViewports()
3306 Вызывает OnStageLoaded.Broadcast()
3308 Если (bSequenceWasOpened)
3310   Вызывает OpenLevelSequence()
3314 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
3316 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
3317 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
3319 Вызывает USD_LOG_INFO(TEXT("%s %s in [%d min %.3f s]"), TEXT("Stage loaded"), *FPaths::GetBaseFilename(RootLayer.FilePath), ElapsedMin, ElapsedSeconds)
3321 Ветка препроцессора — #if USE_USD_SDK
3322   Объявляет — TSet<FSoftObjectPath> ActiveAssetPaths = AssetCache->GetActiveAssets();
3323   Вызывает FUsdStageActorImpl::SendAnalytics( this, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(StageToLoad), FPaths::GetExtension(RootLayer.FilePath), ActiveAssetPaths )
```

<a id="sym-407186"></a>

## AUsdStageActor::UnloadUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3333 · function

```
void AUsdStageActor::UnloadUsdStage()
```

AST · строки 3333–3439

```
3335 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::UnloadUsdStage)
3338 Если (IsEngineExitRequested())
3340   Завершает вызов без значения
3343 Объявляет — const bool bMarkDirty = false;
3344 Вызывает Modify(bMarkDirty)
3346 Объявляет — TOptional<TGuardValue<ITransaction*>> SuppressTransaction;
3347 Если (GDiscardUndoBufferOnStageOpenClose)
3349   Вызывает SuppressTransaction.Emplace(GUndo, nullptr)
3350   Вызывает RequestDelayedTransactorReset()
3353 Вызывает FUsdStageActorImpl::DeselectActorsAndComponents(this)
3357 Вызывает BlockMonitoringLevelSequenceForThisTransaction()
3359 Если (LevelSequence)
3361   Ветка препроцессора — #if WITH_EDITOR
3363     Если (GEditor && !IsEngineExitRequested())
3374       Объявляет — TWeakObjectPtr<ULevelSequence> LevelSequencePtr = LevelSequence;
3375       Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [LevelSequencePtr](float DelayTime) { if (ULevelSequence* ValidSequence = LevelSequencePtr.Get()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(ValidSequence); } return false; } ))
3388   Записывает в LevelSequence значение nullptr
3390 Вызывает LevelSequenceHelper.Clear()
3395 Вызывает ObjectsToWatch.Reset()
3396 Вызывает BlendShapesByPath.Reset()
3397 Вызывает MaterialToPrimvarToUVIndex.Reset()
3399 Если (RootUsdTwin)
3401   Вызывает RootUsdTwin->Clear()
3402   Записывает в RootUsdTwin->PrimPath значение TEXT("/")
3405 Ветка препроцессора — #if WITH_EDITOR
3408   Если (GIsEditor && GEditor && !IsGarbageCollecting())
3410     Вызывает GEditor->BroadcastLevelActorListChanged()
3411     Вызывает GEditor->RedrawLevelEditingViewports()
3415 Если (AssetCache)
3417   Вызывает AssetCache->RemoveAllReferencerAssets(this)
3418   Вызывает AssetCache->RequestDelayedAssetAutoCleanup()
3421 Если (PrimLinkCache)
3423   Вызывает PrimLinkCache->Modify()
3424   Вызывает PrimLinkCache->GetInner().Clear()
3427 Если (UsdInfoCache)
3429   Вызывает UsdInfoCache->Modify()
3430   Вызывает UsdInfoCache->GetInner().Clear()
3433 Если (BBoxCache)
3435   Вызывает BBoxCache->Clear()
3438 Вызывает OnStageUnloaded.Broadcast()
```

<a id="sym-407187"></a>

## AUsdStageActor::UnloadUsdStage::__anon83b9e2fa0b02

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3377 · function

```
AUsdStageActor::UnloadUsdStage::__anon83b9e2fa0b02(float DelayTime)
```

Лямбда AST · строки 3377–3383

```
3376 Захват лямбды — [LevelSequencePtr]
3378 Если (ULevelSequence* ValidSequence = LevelSequencePtr.Get())
3380   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(ValidSequence)
3382 Возвращает false
```

<a id="sym-407188"></a>

## AUsdStageActor::SetupAssetCacheIfNeeded

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3441 · function

```
void AUsdStageActor::SetupAssetCacheIfNeeded()
```

AST · строки 3441–3462

```
3443 Если (!AssetCache)
3445   Объявляет — FNotificationInfo Toast(LOCTEXT("MustHaveCache3", "Must have an Asset Cache"));
3446   Записывает в Toast.SubText значение LOCTEXT( "MustHaveCache3_Subtext", "The Stage Actor must always have an Asset Cache while a stage is loaded, so a new cache will be created." )
3450   Записывает в Toast.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
3451   Записывает в Toast.bUseLargeFont значение false
3452   Записывает в Toast.bFireAndForget значение true
3453   Записывает в Toast.FadeOutDuration значение 1.0f
3454   Записывает в Toast.ExpireDuration значение 8.0f
3455   Записывает в Toast.bUseThrobber значение false
3456   Записывает в Toast.bUseSuccessFailIcons значение false
3457   Вызывает FSlateNotificationManager::Get().AddNotification(Toast)
3459   Объявляет — TGuardValue<ITransaction*> SuppressTransaction{GUndo, nullptr};
3460   Записывает в AssetCache значение IUsdClassesModule::GetAssetCacheForProject()
```

<a id="sym-407189"></a>

## AUsdStageActor::SetupBBoxCacheIfNeeded

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3464 · function

```
void AUsdStageActor::SetupBBoxCacheIfNeeded()
```

AST · строки 3464–3474

```
3466 Если (BBoxCache.IsValid())
3468   Завершает вызов без значения
3471 Объявляет — const bool bUseExtentsHint = true;
3472 Объявляет — const bool bIgnoreVisibility = false;
3473 Записывает в BBoxCache значение MakeShared<UE::FUsdGeomBBoxCache>(Time, static_cast<EUsdPurpose>(PurposesToLoad), bUseExtentsHint, bIgnoreVisibility)
```

<a id="sym-407190"></a>

## AUsdStageActor::RebuildInfoCacheFromStoredChanges

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3476 · function

```
void AUsdStageActor::RebuildInfoCacheFromStoredChanges()
```

AST · строки 3476–3485

```
3478 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::RebuildInfoCacheFromStoredChanges)
3480 Если (UsdInfoCache)
3482   Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext(this, TEXT("/"));
3483   Вызывает UsdInfoCache->GetInner().RebuildCacheForSubtrees(ResyncedPrimsForThisTransaction, TranslationContext.Get())
```

<a id="sym-407191"></a>

## AUsdStageActor::GetRootPrimTwin

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3487 · function

```
UUsdPrimTwin * AUsdStageActor::GetRootPrimTwin()
```

AST · строки 3487–3490

```
3489 Возвращает RootUsdTwin
```

<a id="sym-407192"></a>

## AUsdStageActor::GetRootPrimTwin

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3492 · function

```
UUsdPrimTwin * AUsdStageActor::GetRootPrimTwin() const
```

AST · строки 3492–3495

```
3494 Возвращает RootUsdTwin
```

<a id="sym-407193"></a>

## AUsdStageActor::Refresh

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3497 · function

```
void AUsdStageActor::Refresh() const
```

Передаёт управление OnTimeChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3497–3500

```
3499 Вызывает OnTimeChanged.Broadcast()
```

<a id="sym-407194"></a>

## AUsdStageActor::RegenerateLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3502 · function

```
bool AUsdStageActor::RegenerateLevelSequence()
```

AST · строки 3502–3558

```
3504 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::RegenerateLevelSequence)
3508 Если (IsTemplate())
3510   Возвращает false
3521 Объявляет — static bool bIsReentrant = false;
3522 Если (bIsReentrant)
3524   Возвращает false
3526 Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
3528 Объявляет — const UE::FUsdStage& CurrentStage = GetOrOpenUsdStage();
3529 Если (!CurrentStage)
3531   Возвращает false
3536 Объявляет — FScopedBlockMonitoringChangesForTransaction BlockMonitoring{LevelSequenceHelper};
3540 Объявляет — bool bSequencerWasOpened = false;
3541 Ветка препроцессора — #if WITH_EDITOR
3542   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
3543   Записывает в bSequencerWasOpened значение AssetEditorSubsystem && AssetEditorSubsystem->FindEditorsForAssetAndSubObjects(LevelSequence).Num() > 0
3544   Если (LevelSequence && AssetEditorSubsystem)
3546     Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(LevelSequence)
3551 Объявляет — const bool bMarkDirty = false;
3552 Вызывает Modify(bMarkDirty)
3554 Записывает в LevelSequence значение LevelSequenceHelper.Init(CurrentStage)
3555 Вызывает LevelSequenceHelper.BindToUsdStageActor(this)
3557 Возвращает bSequencerWasOpened
```

<a id="sym-407195"></a>

## AUsdStageActor::RepopulateLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3560 · function

```
void AUsdStageActor::RepopulateLevelSequence()
```

AST · строки 3560–3576

```
3562 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::RepopulateLevelSequence)
3564 Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext( this, UE::FSdfPath::AbsoluteRootPath().GetString() );
3568 Записывает в TranslationContext->bIsJustRepopulatingLevelSequence значение true
3572 Объявляет — FScopedBlockMonitoringChangesForTransaction BlockMonitoring{LevelSequenceHelper};
3574 Объявляет — const bool bIsResync = false;
3575 Вызывает UpdatePrim(UE::FSdfPath::AbsoluteRootPath(), bIsResync, *TranslationContext)
```

<a id="sym-407196"></a>

## AUsdStageActor::OpenLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3578 · function

```
void AUsdStageActor::OpenLevelSequence()
```

AST · строки 3578–3592

```
3580 Ветка препроцессора — #if WITH_EDITOR
3581   Если (!LevelSequence)
3583     Завершает вызов без значения
3586   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
3587   Если (AssetEditorSubsystem)
3589     Вызывает AssetEditorSubsystem->OpenEditorForAsset(LevelSequence)
```

<a id="sym-407197"></a>

## AUsdStageActor::GetBBoxCache

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3594 · function

```
TSharedPtr<UE::FUsdGeomBBoxCache> AUsdStageActor::GetBBoxCache()
```

AST · строки 3594–3597

```
3596 Возвращает BBoxCache
```

<a id="sym-407198"></a>

## AUsdStageActor::GetMaterialToPrimvarToUVIndex

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3599 · function

```
TMap<FString,TMap<FString,int32>> AUsdStageActor::GetMaterialToPrimvarToUVIndex()
```

AST · строки 3599–3602

```
3601 Возвращает MaterialToPrimvarToUVIndex
```

<a id="sym-407199"></a>

## AUsdStageActor::GetBlendShapeMap

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3604 · function

```
const UsdUtils::FBlendShapeMap & AUsdStageActor::GetBlendShapeMap()
```

Границы Ctags · строки 3604–3607

```
3606 Возвращает BlendShapesByPath
```

<a id="sym-407200"></a>

## AUsdStageActor::GetUsdListener

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3609 · function

```
FUsdListener & AUsdStageActor::GetUsdListener()
```

Границы Ctags · строки 3609–3612

```
3611 Возвращает UsdListener
```

<a id="sym-407201"></a>

## AUsdStageActor::GetUsdListener

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3614 · function

```
const FUsdListener & AUsdStageActor::GetUsdListener() const
```

Границы Ctags · строки 3614–3617

```
3616 Возвращает UsdListener
```

<a id="sym-407202"></a>

## AUsdStageActor::PostEditChangeProperty

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3620 · function

```
void AUsdStageActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3620–3630

```
3628 Объявляет — TGuardValue<bool> ModifyingPropertyGuard{bIsModifyingAProperty, true};
3629 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-407203"></a>

## AUsdStageActor::PostTransacted

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3632 · function

```
void AUsdStageActor::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 3632–3749

```
3634 Объявляет — const TArray<FName>& ChangedProperties = TransactionEvent.GetChangedProperties();
3638 Если (TransactionEvent.HasPendingKillChange())
3641   Если (!IsValidChecked(this))
3643     Вызывает CloseUsdStage()
3646   Иначе
3648     Вызывает OpenUsdStage()
3654 Объявляет — ULevel* CurrentLevel = GetLevel();
3655 Если (CurrentLevel && !CurrentLevel->IsPersistentLevel())
3659   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(AActor, bHiddenEdLevel)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(AActor, bHiddenEdLayer)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(AActor, bHiddenEd)))
3663     Если (IsHiddenEd())
3665       Вызывает CloseUsdStage()
3667     Иначе
3669       Вызывает OpenUsdStage()
3674 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
3678   Записывает в bIsUndoRedoing значение false
3683   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(AUsdStageActor, RootLayer)))
3688     Объявляет — const bool bUnloadIfNeeded = false;
3689     Вызывает CloseUsdStage(bUnloadIfNeeded)
3690     Вызывает OpenUsdStage()
3694     Если (StageState != EUsdStageState::Closed && UsdInfoCache)
3696       Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext(this, TEXT("/"));
3697       Вызывает UsdInfoCache->GetInner().RebuildCacheForSubtrees({UE::FSdfPath::AbsoluteRootPath()}, TranslationContext.Get())
3700     Объявляет — const bool bSequenceWasOpened = RegenerateLevelSequence();
3701     Вызывает RepopulateLevelSequence()
3702     Если (bSequenceWasOpened)
3704       Вызывает OpenLevelSequence()
3707   Иначе
3707     Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(AUsdStageActor, StageState)))
3714       Если (StageState == EUsdStageState::Closed)
3716         Вызывает CloseUsdStage()
3718       Иначе
3718         Если (StageState == EUsdStageState::Opened)
3720           Вызывает OpenUsdStage()
3722         Иначе
3722           Если (StageState == EUsdStageState::OpenedAndLoaded)
3724             Вызывает OpenUsdStage()
3727     Иначе
3727       Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(AUsdStageActor, Time)))
3729         Вызывает Refresh()
3733         Объявляет — const bool bRecurive = true;
3734         Вызывает GetRootPrimTwin()->Iterate( [](UUsdPrimTwin& PrimTwin) { if (USkinnedMeshComponent* Component = Cast<USkinnedMeshComponent>(PrimTwin.GetSceneComponent())) { FRenderStateRecreator RecreateRenderState{Component}; } }, bRecurive )
3748 Вызывает Super::PostTransacted(TransactionEvent)
```

<a id="sym-407204"></a>

## AUsdStageActor::PostTransacted::__anon83b9e2fa0c02

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3736 · function

```
AUsdStageActor::PostTransacted::__anon83b9e2fa0c02(UUsdPrimTwin& PrimTwin)
```

Лямбда AST · строки 3736–3741

```
3735 Захват лямбды — []
3737 Если (USkinnedMeshComponent* Component = Cast<USkinnedMeshComponent>(PrimTwin.GetSceneComponent()))
3739   Объявляет — FRenderStateRecreator RecreateRenderState{Component};
```

<a id="sym-407205"></a>

## AUsdStageActor::PreEditChange

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3751 · function

```
void AUsdStageActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 3751–3773

```
3757 Объявляет — TOptional<TGuardValue<bool>> ModifyingPropertyGuard;
3758 Если (!IsActorBeingDestroyed())
3760   Если ((GEditor && GEditor->bIsSimulatingInEditor && GetWorld() != nullptr) || ReregisterComponentsWhenModified())
3765     Если (PropertyThatWillChange)
3767       Вызывает ModifyingPropertyGuard.Emplace(bIsModifyingAProperty, true)
3772 Вызывает Super::PreEditChange(PropertyThatWillChange)
```

<a id="sym-407206"></a>

## AUsdStageActor::PreEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3775 · function

```
void AUsdStageActor::PreEditUndo()
```

AST · строки 3775–3780

```
3777 Записывает в bIsUndoRedoing значение true
3779 Вызывает Super::PreEditUndo()
```

<a id="sym-407207"></a>

## AUsdStageActor::HandleTransactionStateChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3782 · function

```
void AUsdStageActor::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

AST · строки 3782–3914

```
3788 Если (!GHandleNoticesImmediately && GIsEditor)
3790   Если (InTransactionState == ETransactionStateEventType::PreTransactionFinalized)
3792     Вызывает HandleAccumulatedNotices()
3794   Иначе
3794     Если (InTransactionState == ETransactionStateEventType::TransactionFinalized)
3796       Вызывает ensureAlways(AccumulatedInfoChanges.Num() == 0 && AccumulatedResyncChanges.Num() == 0 && !bLayerReloaded)
3797       Вызывает AccumulatedInfoChanges.Reset()
3798       Вызывает AccumulatedResyncChanges.Reset()
3799       Записывает в bLayerReloaded значение false
3807 Если (GIsEditor && LevelSequence && (InTransactionState == ETransactionStateEventType::UndoRedoStarted || InTransactionState == ETransactionStateEventType::UndoRedoFinalized))
3810   Если (UTransactor* Trans = GEditor->Trans)
3812     Объявляет — static TMap<AUsdStageActor*, TArray<TWeakPtr<ISequencer>>> ActorsToSequencers;
3814     Объявляет — int32 CurrentTransactionIndex = Trans->FindTransactionIndex(InTransactionContext.TransactionId);
3815     Если (const FTransaction* Transaction = Trans->GetTransaction(CurrentTransactionIndex))
3817       Объявляет — TArray<UObject*> TransactionObjects;
3818       Вызывает Transaction->GetTransactionObjects(TransactionObjects)
3823       Объявляет — bool bTransactionContainsLevelSequence = false;
3824       Объявляет — bool bTransactionContainsThis = false;
3825       Перебор — for (UObject* TransactionObject : TransactionObjects)
3827         Если (TransactionObject == this)
3829           Записывает в bTransactionContainsThis значение true
3831         Иначе
3831           Если (Cast<ULevelSequence>(TransactionObject))
3833             Записывает в bTransactionContainsLevelSequence значение true
3837       Если (bTransactionContainsLevelSequence && bTransactionContainsThis)
3839         Если (InTransactionState == ETransactionStateEventType::UndoRedoStarted)
3841           Если (IUsdStageModule* UsdStageModule = FModuleManager::Get().GetModulePtr<IUsdStageModule>(TEXT("UsdStage")))
3843             Объявляет — TArray<TWeakPtr<ISequencer>> SequencersToReset;
3844             Перебор — for (const TWeakPtr<ISequencer>& ExistingSequencer : UsdStageModule->GetExistingSequencers())
3846               Если (TSharedPtr<ISequencer> PinnedSequencer = ExistingSequencer.Pin())
3848                 Если (PinnedSequencer->GetRootMovieSceneSequence() == LevelSequence)
3850                   Вызывает SequencersToReset.Add(PinnedSequencer)
3870                   Объявляет — static TStrongObjectPtr<ULevelSequence> DummySequencePtr = nullptr;
3871                   Объявляет — ULevelSequence* DummySequence = DummySequencePtr.Get();
3872                   Если (!DummySequence)
3874                     Записывает в DummySequence значение NewObject<ULevelSequence>()
3875                     Вызывает DummySequence->Initialize()
3877                     Вызывает DummySequencePtr.Reset(DummySequence)
3879                   Вызывает PinnedSequencer->ResetToNewRootSequence(*DummySequence)
3883             Вызывает ActorsToSequencers.Add(this, SequencersToReset)
3887         Если (InTransactionState == ETransactionStateEventType::UndoRedoFinalized)
3889           Если (TArray<TWeakPtr<ISequencer>>* FoundSequencers = ActorsToSequencers.Find(this))
3891             Перебор — for (TWeakPtr<ISequencer>& Sequencer : *FoundSequencers)
3893               Если (TSharedPtr<ISequencer> PinnedSequencer = Sequencer.Pin())
3895                 Если (LevelSequence && PinnedSequencer->GetRootMovieSceneSequence() != LevelSequence)
3897                   Вызывает PinnedSequencer->ResetToNewRootSequence(*LevelSequence)
3901             Вызывает ActorsToSequencers.Remove(this)
3909 Если (InTransactionState == ETransactionStateEventType::TransactionFinalized || InTransactionState == ETransactionStateEventType::UndoRedoFinalized || InTransactionState == ETransactionStateEventType::TransactionCanceled)
3912   Записывает в OldRootLayer значение RootLayer
```

<a id="sym-407208"></a>

## AUsdStageActor::PostDuplicate

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3917 · function

```
void AUsdStageActor::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 3917–3943

```
3919 Вызывает Super::PostDuplicate(bDuplicateForPIE)
3921 Если (bDuplicateForPIE)
3923   Вызывает OpenUsdStage()
3928   Объявляет — const bool bSequenceWasOpened = RegenerateLevelSequence();
3929   Вызывает RepopulateLevelSequence()
3930   Если (bSequenceWasOpened)
3932     Вызывает OpenLevelSequence()
3935 Иначе
3941   Вызывает LoadUsdStage()
```

<a id="sym-407209"></a>

## AUsdStageActor::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3945 · function

```
void AUsdStageActor::Serialize(FArchive & Ar)
```

AST · строки 3945–3971

```
3947 Вызывает Super::Serialize(Ar)
3949 Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
3952   Операция — Ar << LevelSequence
3953   Операция — Ar << RootUsdTwin
3954   Операция — Ar << PrimsToAnimate
3955   Операция — Ar << ObjectsToWatch
3956   Операция — Ar << BlendShapesByPath
3957   Операция — Ar << MaterialToPrimvarToUVIndex
3958   Операция — Ar << bIsTransitioningIntoPIE
3959   Операция — Ar << UsdInfoCache
3960   Операция — Ar << PrimLinkCache
3963 Если ((Ar.GetPortFlags() & PPF_DuplicateForPIE) || Ar.IsTransacting())
3965   Вызывает LevelSequenceHelper.Serialize(Ar)
3969   Операция — Ar << ResyncedPrimsForThisTransaction
```

<a id="sym-407210"></a>

## AUsdStageActor::Destroyed

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3973 · function

```
void AUsdStageActor::Destroyed()
```

AST · строки 3973–3990

```
3981 Объявляет — TArray<AActor*> ChildActors;
3982 Вызывает GetAttachedActors(ChildActors)
3984 Перебор — for (AActor* Child : ChildActors)
3986   Вызывает Child->Modify()
3989 Вызывает Super::Destroyed()
```

<a id="sym-407211"></a>

## AUsdStageActor::PostActorCreated

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3992 · function

```
void AUsdStageActor::PostActorCreated()
```

Передаёт управление Super::PostActorCreated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3992–3995

```
3994 Вызывает Super::PostActorCreated()
```

<a id="sym-407212"></a>

## AUsdStageActor::PostRename

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 3997 · function

```
void AUsdStageActor::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 3997–4005

```
3999 Вызывает Super::PostRename(OldOuter, OldName)
4004 Вызывает LevelSequenceHelper.OnStageActorRenamed()
```

<a id="sym-407213"></a>

## AUsdStageActor::BeginDestroy

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4007 · function

```
void AUsdStageActor::BeginDestroy()
```

AST · строки 4007–4039

```
4009 Ветка препроцессора — #if WITH_EDITOR
4010   Если (!IsEngineExitRequested() && HasAuthorityOverStage())
4012     Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
4013     Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
4014     Вызывает FUsdDelegates::OnPostUsdImport.RemoveAll(this)
4015     Вызывает FUsdDelegates::OnPreUsdImport.RemoveAll(this)
4016     Если (UTransBuffer* TransBuffer = GUnrealEd ? Cast<UTransBuffer>(GUnrealEd->Trans) : nullptr)
4018       Вызывает TransBuffer->OnTransactionStateChanged().RemoveAll(this)
4019       Вызывает TransBuffer->OnRedo().Remove(OnRedoHandle)
4022     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
4023     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
4028   Вызывает OnActorDestroyed.Broadcast()
4029   Вызывает CloseUsdStage()
4032   Если (RootUsdTwin && !RootUsdTwin->HasAnyFlags(RF_BeginDestroyed))
4034     Вызывает RootUsdTwin->Clear()
4038 Вызывает Super::BeginDestroy()
```

<a id="sym-407214"></a>

## AUsdStageActor::PostInitProperties

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4041 · function

```
void AUsdStageActor::PostInitProperties()
```

AST · строки 4041–4064

```
4043 Вызывает Super::PostInitProperties()
4045 Ветка препроцессора — #if WITH_EDITOR
4047   Если (!IsTemplate())
4049     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
4050     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &AUsdStageActor::OnObjectPropertyChanged)
4053     Если (GIsEditor && GEditor)
4055       Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass()))
4057         Вызывает FRecompilationTracker::SetupEvents()
4058         Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
4059         Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &AUsdStageActor::OnObjectsReplaced)
```

<a id="sym-407215"></a>

## AUsdStageActor::PostRegisterAllComponents

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4066 · function

```
void AUsdStageActor::PostRegisterAllComponents()
```

AST · строки 4066–4138

```
4068 Вызывает Super::PostRegisterAllComponents()
4072 Объявляет — const bool bStageIsLoaded = GetBaseUsdStage() && ((RootUsdTwin && RootUsdTwin->GetSceneComponent() != nullptr) || (AssetCache && AssetCache->GetNumAssets() > 0));
4079 Объявляет — UWorld* World = GetWorld();
4080 Если (bIsTransitioningIntoPIE && bStageIsLoaded && (!World || World->WorldType == EWorldType::PIE))
4082   Завершает вызов без значения
4087 Если (!World || World->WorldType == EWorldType::Inactive)
4089   Завершает вызов без значения
4092 Ветка препроцессора — #if WITH_EDITOR
4095   Если (bIsEditorPreviewActor || bHiddenEdLevel)
4097     Завершает вызов без значения
4100   Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass()))
4105     Если (FRecompilationTracker::IsBeingCompiled(Cast<UBlueprint>(BPClass->ClassGeneratedBy)))
4107       Завершает вызов без значения
4112     Если (World && World->WorldType == EWorldType::EditorPreview && bStageIsLoaded)
4114       Завершает вызов без значения
4122 Объявляет — ULevel* Level = GetLevel();
4123 Объявляет — const bool bIsLevelHidden = !Level || (!Level->bIsVisible && !Level->bIsAssociatingLevel);
4124 Если (bIsLevelHidden)
4126   Завершает вызов без значения
4129 Если (IsTemplate() || bIsModifyingAProperty || bIsUndoRedoing)
4131   Завершает вызов без значения
4135 Вызывает OnActorLoaded.Broadcast(this)
4137 Вызывает LoadUsdStage()
```

<a id="sym-407216"></a>

## AUsdStageActor::UnregisterAllComponents

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4140 · function

```
void AUsdStageActor::UnregisterAllComponents(bool bForReregister)
```

AST · строки 4140–4190

```
4142 Вызывает Super::UnregisterAllComponents(bForReregister)
4144 Если (bForReregister || bIsModifyingAProperty || bIsUndoRedoing)
4146   Завершает вызов без значения
4149 Ветка препроцессора — #if WITH_EDITOR
4150   Если (bIsEditorPreviewActor)
4152     Завершает вызов без значения
4157   Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass()))
4159     Если (FRecompilationTracker::IsBeingCompiled(Cast<UBlueprint>(BPClass->ClassGeneratedBy)))
4161       Завершает вызов без значения
4166 Объявляет — const bool bStageIsLoaded = GetBaseUsdStage() && ((RootUsdTwin && RootUsdTwin->GetSceneComponent() != nullptr) || (AssetCache && AssetCache->GetNumAssets() > 0));
4169 Объявляет — UWorld* World = GetWorld();
4170 Если (bIsTransitioningIntoPIE && bStageIsLoaded && (!World || World->WorldType == EWorldType::PIE))
4172   Завершает вызов без значения
4178 Если (World && World->WorldType == EWorldType::Inactive)
4180   Завершает вызов без значения
4183 Если (IsTemplate() || IsEngineExitRequested())
4185   Завершает вызов без значения
4188 Вызывает UnloadUsdStage()
4189 Вызывает CloseUsdStage()
```

<a id="sym-407217"></a>

## AUsdStageActor::PostUnregisterAllComponents

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4192 · function

```
void AUsdStageActor::PostUnregisterAllComponents()
```

Передаёт управление Super::PostUnregisterAllComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4192–4195

```
4194 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-407218"></a>

## AUsdStageActor::OnPreUsdImport

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4197 · function

```
void AUsdStageActor::OnPreUsdImport(FString FilePath)
```

AST · строки 4197–4213

```
4199 Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
4200 Если (!CurrentStage || !HasAuthorityOverStage())
4202   Завершает вызов без значения
4207 Объявляет — FString RootPath = CurrentStage.GetRootLayer().GetRealPath();
4208 Вызывает FPaths::NormalizeFilename(RootPath)
4209 Если (RootPath == FilePath)
4211   Вызывает StopListeningToUsdNotices()
```

<a id="sym-407219"></a>

## AUsdStageActor::OnPostUsdImport

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4215 · function

```
void AUsdStageActor::OnPostUsdImport(FString FilePath)
```

AST · строки 4215–4230

```
4217 Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
4218 Если (!CurrentStage || !HasAuthorityOverStage())
4220   Завершает вызов без значения
4224 Объявляет — FString RootPath = CurrentStage.GetRootLayer().GetRealPath();
4225 Вызывает FPaths::NormalizeFilename(RootPath)
4226 Если (RootPath == FilePath)
4228   Вызывает ResumeListeningToUsdNotices()
```

<a id="sym-407220"></a>

## AUsdStageActor::UpdateSpawnedObjectsTransientFlag

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4232 · function

```
void AUsdStageActor::UpdateSpawnedObjectsTransientFlag(bool bTransient)
```

AST · строки 4232–4257

```
4234 Если (!RootUsdTwin)
4236   Завершает вызов без значения
4239 Объявляет — EObjectFlags Flag = bTransient ? EObjectFlags::RF_Transient : EObjectFlags::RF_NoFlags;
4240 Объявляет — TFunction<void(UUsdPrimTwin&)> UpdateTransient = [=](UUsdPrimTwin& PrimTwin) { if (USceneComponent* Component = PrimTwin.SceneComponent.Get()) { Component->ClearFlags(EObjectFlags::RF_Transient); Component->SetFlags(Flag); if (AActor* ComponentOwner = Component->GetOwner()) { ComponentOwner->ClearFlags(EObjectFlags::RF_Transient); ComponentOwner->SetFlags(Flag); } } };
4255 Объявляет — const bool bRecursive = true;
4256 Вызывает GetRootPrimTwin()->Iterate(UpdateTransient, bRecursive)
```

<a id="sym-407221"></a>

## AUsdStageActor::UpdateSpawnedObjectsTransientFlag::__anon83b9e2fa0d02

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4241 · function

```
AUsdStageActor::UpdateSpawnedObjectsTransientFlag::__anon83b9e2fa0d02(UUsdPrimTwin& PrimTwin)
```

Лямбда AST · строки 4241–4253

```
4240 Захват лямбды — [=]
4242 Если (USceneComponent* Component = PrimTwin.SceneComponent.Get())
4244   Вызывает Component->ClearFlags(EObjectFlags::RF_Transient)
4245   Вызывает Component->SetFlags(Flag)
4247   Если (AActor* ComponentOwner = Component->GetOwner())
4249     Вызывает ComponentOwner->ClearFlags(EObjectFlags::RF_Transient)
4250     Вызывает ComponentOwner->SetFlags(Flag)
```

<a id="sym-407222"></a>

## AUsdStageActor::RequestDelayedTransactorReset

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4259 · function

```
void AUsdStageActor::RequestDelayedTransactorReset()
```

AST · строки 4259–4290

```
4261 Ветка препроцессора — #if WITH_EDITOR
4262   Записывает в bIsPendingTransactorReset значение true
4266   Объявляет — TWeakObjectPtr<AUsdStageActor> WeakThis{this};
4267   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [WeakThis]() { if (AUsdStageActor* Actor = WeakThis.Get()) { if (Actor->bIsPendingTransactorReset && GEditor) { Actor->bIsPendingTransactorReset = false; if (UTransactor* EditorTransactor = GEditor->Trans) { const FText Reason = LOCTEXT( "DiscardTransactionReason", "Resetting because USD.DiscardUndoBufferOnStageOpenClose is enabled" ); EditorTransactor->Reset(Reason); } } } } )
```

<a id="sym-407223"></a>

## AUsdStageActor::RequestDelayedTransactorReset::__anon83b9e2fa0e02

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4270 · function

```
AUsdStageActor::RequestDelayedTransactorReset::__anon83b9e2fa0e02()
```

Лямбда AST · строки 4270–4287

```
4269 Захват лямбды — [WeakThis]
4271 Если (AUsdStageActor* Actor = WeakThis.Get())
4273   Если (Actor->bIsPendingTransactorReset && GEditor)
4275     Записывает в Actor->bIsPendingTransactorReset значение false
4277     Если (UTransactor* EditorTransactor = GEditor->Trans)
4279       Объявляет — const FText Reason = LOCTEXT( "DiscardTransactionReason", "Resetting because USD.DiscardUndoBufferOnStageOpenClose is enabled" );
4283       Вызывает EditorTransactor->Reset(Reason)
```

<a id="sym-407224"></a>

## AUsdStageActor::OnUsdPrimTwinDestroyed

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4292 · function

```
void AUsdStageActor::OnUsdPrimTwinDestroyed(const UUsdPrimTwin & UsdPrimTwin)
```

AST · строки 4292–4297

```
4294 Вызывает PrimsToAnimate.Remove(UsdUtils::AddHashToPrimPath(UsdPrimTwin.PrimPath))
4295 Вызывает ObjectsToWatch.Remove(UsdPrimTwin.SceneComponent.Get())
4296 Вызывает LevelSequenceHelper.RemovePrim(UsdPrimTwin)
```

<a id="sym-407225"></a>

## AUsdStageActor::OnObjectPropertyChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4299 · function

```
void AUsdStageActor::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4299–4618

```
4301 Если (ObjectBeingModified == this)
4303   Вызывает HandlePropertyChangedEvent(PropertyChangedEvent)
4304   Завершает вызов без значения
4308 Если (!HasAuthorityOverStage())
4310   Завершает вызов без значения
4317 Если (RootLayer.FilePath == OldRootLayer.FilePath && FUsdStageActorImpl::ObjectNeedsMultiUserTag(ObjectBeingModified, this))
4319   Объявляет — TSet<UObject*> VisitedObjects;
4320   Вызывает FUsdStageActorImpl::AllowListComponentHierarchy(GetRootComponent(), VisitedObjects)
4325 Если (UUsdAssetUserData* UserData = Cast<UUsdAssetUserData>(ObjectBeingModified))
4327   Если (AssetCache->IsAssetTrackedByCache(ObjectBeingModified->GetOuter()->GetPathName()))
4329     Объявляет — FScopedBlockNoticeListening BlockNoticeListening(this);
4330     Вызывает FUsdStageActorImpl::WriteOutAssetMetadataChange(this, UserData, PropertyChangedEvent)
4331     Завершает вызов без значения
4337 Объявляет — bool bIsActorEvent = false;
4338 Объявляет — UActorComponent* ComponentBeingModified = Cast<UActorComponent>(ObjectBeingModified);
4339 Если (!ComponentBeingModified || !ObjectsToWatch.Contains(ComponentBeingModified))
4341   Если (AActor* ActorBeingModified = Cast<AActor>(ObjectBeingModified))
4343     Записывает в bIsActorEvent значение true
4345     Если (!ObjectsToWatch.Contains(ActorBeingModified->GetRootComponent()))
4347       Завершает вызов без значения
4349     Иначе
4351       Записывает в ComponentBeingModified значение ActorBeingModified->GetRootComponent()
4354   Иначе
4356     Завершает вызов без значения
4362 Объявляет — ULiveLinkComponentController* Controller = Cast<ULiveLinkComponentController>(ComponentBeingModified);
4363 Если (Controller)
4365   Если (UActorComponent* ControlledComponent = Controller->GetControlledComponent(ULiveLinkTransformRole::StaticClass()))
4367     Записывает в ComponentBeingModified значение ControlledComponent
4371 Объявляет — const static TSet<FName> TransformProperties = { USceneComponent::GetRelativeLocationPropertyName(), USceneComponent::GetRelativeRotationPropertyName(), USceneComponent::GetRelativeScale3DPropertyName() };
4376 Объявляет — const bool bIsTransformChange = TransformProperties.Contains(PropertyChangedEvent.GetPropertyName());
4384 Если (bIsActorEvent && !bIsTransformChange)
4386   Завершает вызов без значения
4394 Ветка препроцессора — #if WITH_EDITOR
4396   Объявляет — UObject* Context = ComponentBeingModified->GetOwner();
4397   Объявляет — AActor* OwnerActor = ComponentBeingModified->GetOwner();
4398   Объявляет — UObject* ActorContext = OwnerActor->GetWorld();
4400   Объявляет — const bool bIsRootComponent = ComponentBeingModified->GetOwner()->GetRootComponent() == ComponentBeingModified;
4402   Объявляет — IUsdStageModule& UsdStageModule = FModuleManager::Get().LoadModuleChecked<IUsdStageModule>(TEXT("UsdStage"));
4403   Перебор — for (const TWeakPtr<ISequencer>& ExistingSequencer : UsdStageModule.GetExistingSequencers())
4405     Если (TSharedPtr<ISequencer> PinnedSequencer = ExistingSequencer.Pin())
4407       Если (UMovieSceneSequence* RootSequence = PinnedSequencer->GetRootMovieSceneSequence())
4409         Объявляет — TSet<UMovieSceneSequence*> AllSequences;
4410         Вызывает FUsdStageActorImpl::GetDescendantMovieSceneSequences(RootSequence, AllSequences)
4412         Перебор — for (UMovieSceneSequence* Sequence : AllSequences)
4414           Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
4415           Если (!MovieScene)
4417             Переходит к следующей итерации — continue;
4420           Объявляет — TArray<FGuid> BindingsToCheck;
4421           Вызывает BindingsToCheck.Add(Sequence->FindBindingFromObject(ComponentBeingModified, PinnedSequencer->GetSharedPlaybackState()))
4422           Если (bIsRootComponent)
4427             Вызывает BindingsToCheck.Add(Sequence->FindBindingFromObject(OwnerActor, PinnedSequencer->GetSharedPlaybackState()))
4430           Перебор — for (const FGuid& BindingGuid : BindingsToCheck)
4432             Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingGuid);
4433             Если (!Binding)
4435               Переходит к следующей итерации — continue;
4438             Перебор — for (const UMovieSceneTrack* Track : Binding->GetTracks())
4441               Если (Track->IsEvalDisabled())
4443                 Переходит к следующей итерации — continue;
4446               Если (bIsTransformChange && Track->IsA<UMovieScene3DTransformTrack>())
4448                 Завершает вызов без значения
4451               Если (const UMovieScenePropertyTrack* PropertyTrack = Cast<const UMovieScenePropertyTrack>(Track))
4453                 Если (PropertyTrack->GetPropertyName() == PropertyChangedEvent.GetPropertyName())
4455                   Завершает вызов без значения
4470 Если (bIsTransformChange && ComponentBeingModified->IsA<UCineCameraComponent>())
4472   Вызывает FUsdStageActorImpl::ShowTransformOnCameraComponentWarning(ComponentBeingModified)
4473   Завершает вызов без значения
4476 Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
4478 Объявляет — FString PrimPath = ObjectsToWatch[ComponentBeingModified];
4481 Объявляет — USceneComponent* PrimSceneComponent = Cast<USceneComponent>(ComponentBeingModified);
4482 Объявляет — UUsdPrimTwin* UsdPrimTwin = GetRootPrimTwin()->Find(PrimPath);
4483 Если (UsdPrimTwin)
4485   Записывает в PrimSceneComponent значение UsdPrimTwin->SceneComponent.Get()
4489 Если (PrimSceneComponent && CurrentStage)
4494   Объявляет — FScopedBlockNoticeListening BlockNotices(this);
4496   Объявляет — UE::FUsdPrim UsdPrim = CurrentStage.GetPrimAtPath(UE::FSdfPath(*PrimPath));
4502   Если (UsdPrimTwin && PropertyChangedEvent.GetPropertyName() == UnrealIdentifiers::HiddenInGamePropertyName)
4504     Вызывает PrimSceneComponent->Modify()
4506     Если (PrimSceneComponent->bHiddenInGame)
4508       Вызывает FUsdStageActorImpl::MakeInvisible(*UsdPrimTwin)
4510     Иначе
4512       Вызывает FUsdStageActorImpl::MakeVisible(*UsdPrimTwin, CurrentStage)
4516   Ветка препроцессора — #if USE_USD_SDK
4519     Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(PrimSceneComponent))
4521       Вызывает UnrealToUsd::ConvertMeshComponent(CurrentStage, MeshComponent, UsdPrim)
4524     Если (UsdPrim.IsInstanceProxy())
4526       Если (PropertyChangedEvent.GetPropertyName() != GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials))
4528         Вызывает UsdUtils::NotifyIfInstanceProxy(UsdPrim)
4531     Иначе
4533       Вызывает UnrealToUsd::ConvertLiveLinkProperties(Controller ? Cast<UActorComponent>(Controller) : PrimSceneComponent, UsdPrim)
4535       Вызывает UnrealToUsd::ConvertSceneComponent(CurrentStage, PrimSceneComponent, UsdPrim)
4543       Объявляет — const bool bDefaultValues = true;
4544       Объявляет — const bool bTimeSampleValues = false;
4545       Вызывает UsdUtils::AuthorIdentityTransformGprimAttributes(UsdPrim, bDefaultValues, bTimeSampleValues)
4547       Если (UUsdDrawModeComponent* DrawModeComponent = Cast<UUsdDrawModeComponent>(PrimSceneComponent))
4549         Объявляет — const static TSet<FName> BoundsProperties = { GET_MEMBER_NAME_CHECKED(UUsdDrawModeComponent, BoundsMin), GET_MEMBER_NAME_CHECKED(UUsdDrawModeComponent, BoundsMax), };
4555         Объявляет — const bool bWriteExtents = BoundsProperties.Contains(PropertyChangedEvent.GetMemberPropertyName());
4556         Объявляет — const double UsdTimeCode = UsdUtils::GetDefaultTimeCode();
4557         Вызывает UnrealToUsd::ConvertDrawModeComponent(*DrawModeComponent, UsdPrim, bWriteExtents, UsdTimeCode)
4559       Иначе
4559         Если (UsdPrim && UsdPrim.IsA(TEXT("Camera")))
4563           Если (UCineCameraComponent* RecreatedCameraComponent = Cast<UCineCameraComponent>(PrimSceneComponent))
4565             Вызывает UnrealToUsd::ConvertCameraComponent(*RecreatedCameraComponent, UsdPrim)
4573           Иначе
4573             Если (ACineCameraActor* CameraActor = Cast<ACineCameraActor>(PrimSceneComponent->GetOwner()))
4575               Если (UCineCameraComponent* CameraComponent = CameraActor->GetCineCameraComponent())
4577                 Вызывает UnrealToUsd::ConvertCameraComponent(*CameraComponent, UsdPrim)
4581         Иначе
4581           Если (ALight* LightActor = Cast<ALight>(PrimSceneComponent->GetOwner()))
4583             Если (ULightComponent* LightComponent = LightActor->GetLightComponent())
4585               Вызывает UnrealToUsd::ConvertLightComponent(*LightComponent, UsdPrim, UsdUtils::GetDefaultTimeCode())
4587               Если (UDirectionalLightComponent* DirectionalLight = Cast<UDirectionalLightComponent>(LightComponent))
4589                 Вызывает UnrealToUsd::ConvertDirectionalLightComponent(*DirectionalLight, UsdPrim, UsdUtils::GetDefaultTimeCode())
4591               Иначе
4591                 Если (URectLightComponent* RectLight = Cast<URectLightComponent>(LightComponent))
4593                   Вызывает UnrealToUsd::ConvertRectLightComponent(*RectLight, UsdPrim, UsdUtils::GetDefaultTimeCode())
4595                 Иначе
4595                   Если (UPointLightComponent* PointLight = Cast<UPointLightComponent>(LightComponent))
4597                     Вызывает UnrealToUsd::ConvertPointLightComponent(*PointLight, UsdPrim, UsdUtils::GetDefaultTimeCode())
4599                     Если (USpotLightComponent* SpotLight = Cast<USpotLightComponent>(LightComponent))
4601                       Вызывает UnrealToUsd::ConvertSpotLightComponent(*SpotLight, UsdPrim, UsdUtils::GetDefaultTimeCode())
4607           Иначе
4607             Если (USkyLightComponent* SkyLightComponent = Cast<USkyLightComponent>(PrimSceneComponent))
4609               Вызывает UnrealToUsd::ConvertLightComponent(*SkyLightComponent, UsdPrim, UsdUtils::GetDefaultTimeCode())
4610               Вызывает UnrealToUsd::ConvertSkyLightComponent(*SkyLightComponent, UsdPrim, UsdUtils::GetDefaultTimeCode())
4616   Вызывает this->OnPrimChanged.Broadcast(PrimPath, false)
```

<a id="sym-407226"></a>

## AUsdStageActor::HandlePropertyChangedEvent

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4620 · function

```
void AUsdStageActor::HandlePropertyChangedEvent(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4620–4804

```
4655 Объявляет — const bool bAlwaysMarkAsDirty = false;
4656 Вызывает Modify(bAlwaysMarkAsDirty)
4660 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
4661 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
4663 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, RootLayer))
4667   Объявляет — const FString CorrectRootLayer = RootLayer.FilePath;
4668   Записывает в RootLayer.FilePath значение RootLayer.FilePath + TEXT("dummy")
4669   Вызывает SetRootLayer(CorrectRootLayer)
4671 Иначе
4671   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, StageState))
4673     Объявляет — const EUsdStageState CorrectState = StageState;
4674     Записывает в StageState значение (EUsdStageState) !((uint8)StageState)
4675     Вызывает SetStageState(CorrectState)
4677   Иначе
4677     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, Time))
4679       Объявляет — const float CorrectTime = Time;
4680       Записывает в Time значение Time + 1.0f
4681       Вызывает SetTime(CorrectTime)
4683     Иначе
4683       Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, InitialLoadSet))
4685         Объявляет — const EUsdInitialLoadSet CorrectLoadSet = InitialLoadSet;
4686         Записывает в InitialLoadSet значение (EUsdInitialLoadSet) !((uint8)InitialLoadSet)
4687         Вызывает SetInitialLoadSet(CorrectLoadSet)
4689       Иначе
4689         Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, InterpolationType))
4691           Объявляет — const EUsdInterpolationType CorrectInterpolationType = InterpolationType;
4692           Записывает в InterpolationType значение (EUsdInterpolationType) !((uint8)InterpolationType)
4693           Вызывает SetInterpolationType(CorrectInterpolationType)
4695         Иначе
4695           Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, GeometryCacheImport))
4697             Объявляет — const EGeometryCacheImport CorrectImportOption = GeometryCacheImport;
4698             Записывает в GeometryCacheImport значение (EGeometryCacheImport) !((uint8)GeometryCacheImport)
4699             Вызывает SetGeometryCacheImport(CorrectImportOption)
4701           Иначе
4701             Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, bUsePrimKindsForCollapsing))
4703               Объявляет — const bool bCorrectUsePrimKindsForCollapsing = bUsePrimKindsForCollapsing;
4704               Записывает в bUsePrimKindsForCollapsing значение !bUsePrimKindsForCollapsing
4705               Вызывает SetUsePrimKindsForCollapsing(bCorrectUsePrimKindsForCollapsing)
4707             Иначе
4707               Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, KindsToCollapse))
4709                 Объявляет — const int32 CorrectKindsToCollapse = KindsToCollapse;
4710                 Обновляет KindsToCollapse операцией += с 1
4711                 Вызывает SetKindsToCollapse(CorrectKindsToCollapse)
4713               Иначе
4713                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, bMergeIdenticalMaterialSlots))
4715                   Объявляет — const bool bCorrectMergeMaterialSlots = bMergeIdenticalMaterialSlots;
4716                   Записывает в bMergeIdenticalMaterialSlots значение !bMergeIdenticalMaterialSlots
4717                   Вызывает SetMergeIdenticalMaterialSlots(bCorrectMergeMaterialSlots)
4719                 Иначе
4719                   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, bShareAssetsForIdenticalPrims))
4721                     Объявляет — const bool bCorrectShare = bShareAssetsForIdenticalPrims;
4722                     Записывает в bShareAssetsForIdenticalPrims значение !bShareAssetsForIdenticalPrims
4723                     Вызывает SetShareAssetsForIdenticalPrims(bCorrectShare)
4725                   Иначе
4725                     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, PurposesToLoad))
4727                       Объявляет — const int32 CorrectPurposesToLoad = PurposesToLoad;
4728                       Обновляет PurposesToLoad операцией += с 1
4729                       Вызывает SetPurposesToLoad(CorrectPurposesToLoad)
4731                     Иначе
4731                       Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, NaniteTriangleThreshold))
4733                         Объявляет — const int32 CorrectNaniteThreshold = NaniteTriangleThreshold;
4734                         Обновляет NaniteTriangleThreshold операцией += с 1
4735                         Вызывает SetNaniteTriangleThreshold(CorrectNaniteThreshold)
4737                       Иначе
4737                         Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, RenderContext))
4739                           Объявляет — const FName CorrectRenderContext = RenderContext;
4740                           Записывает в RenderContext значение *(RenderContext.ToString() + TEXT("dummy"))
4741                           Вызывает SetRenderContext(CorrectRenderContext)
4743                         Иначе
4743                           Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, MaterialPurpose))
4745                             Объявляет — const FName CorrectMaterialPurpose = MaterialPurpose;
4746                             Записывает в MaterialPurpose значение *(MaterialPurpose.ToString() + TEXT("dummy"))
4747                             Вызывает SetMaterialPurpose(CorrectMaterialPurpose)
4749                           Иначе
4749                             Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, RootMotionHandling))
4751                               Объявляет — const EUsdRootMotionHandling CorrectHandling = RootMotionHandling;
4752                               Записывает в RootMotionHandling значение (EUsdRootMotionHandling) !((uint8)RootMotionHandling)
4753                               Вызывает SetRootMotionHandling(CorrectHandling)
4755                             Иначе
4755                               Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, FallbackCollisionType))
4757                                 Объявляет — const EUsdCollisionType CorrectCollisionType = FallbackCollisionType;
4758                                 Записывает в FallbackCollisionType значение (EUsdCollisionType) !((uint8)FallbackCollisionType)
4759                                 Вызывает SetFallbackCollisionType(CorrectCollisionType)
4761                               Иначе
4761                                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, SubdivisionLevel))
4763                                   Объявляет — int32 CorrectSubdivisionLevel = SubdivisionLevel;
4764                                   Записывает в SubdivisionLevel значение !SubdivisionLevel
4765                                   Вызывает SetSubdivisionLevel(CorrectSubdivisionLevel)
4767                                 Иначе
4767                                   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, bCollectMetadata))
4769                                     Объявляет — bool bCorrectCollectValue = MetadataOptions.bCollectMetadata;
4770                                     Записывает в MetadataOptions.bCollectMetadata значение !bCorrectCollectValue
4771                                     Вызывает SetCollectMetadata(bCorrectCollectValue)
4773                                   Иначе
4773                                     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, bCollectFromEntireSubtrees))
4775                                       Объявляет — bool bCorrectCollectValue = MetadataOptions.bCollectFromEntireSubtrees;
4776                                       Записывает в MetadataOptions.bCollectFromEntireSubtrees значение !bCorrectCollectValue
4777                                       Вызывает SetCollectFromEntireSubtrees(bCorrectCollectValue)
4779                                     Иначе
4779                                       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, bCollectOnComponents))
4781                                         Объявляет — bool bCorrectCollectValue = MetadataOptions.bCollectOnComponents;
4782                                         Записывает в MetadataOptions.bCollectOnComponents значение !bCorrectCollectValue
4783                                         Вызывает SetCollectOnComponents(bCorrectCollectValue)
4785                                       Иначе
4785                                         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, BlockedPrefixFilters))
4787                                           Объявляет — TArray<FString> CorrectFilters = MetadataOptions.BlockedPrefixFilters;
4788                                           Вызывает MetadataOptions.BlockedPrefixFilters.Add(TEXT("dummy"))
4789                                           Вызывает SetBlockedPrefixFilters(CorrectFilters)
4791                                         Иначе
4791                                           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, bInvertFilters))
4793                                             Объявляет — bool bCorrectInvertValue = MetadataOptions.bInvertFilters;
4794                                             Записывает в MetadataOptions.bInvertFilters значение !bCorrectInvertValue
4795                                             Вызывает SetInvertFilters(bCorrectInvertValue)
4797                                           Иначе
4797                                             Если (PropertyName == GET_MEMBER_NAME_CHECKED(AUsdStageActor, AssetCache))
4799                                               Объявляет — UUsdAssetCache3* CorrectCache = AssetCache.Get();
4800                                               Записывает в AssetCache значение AssetCache ? nullptr : NewObject<UUsdAssetCache3>()
4802                                               Вызывает SetUsdAssetCache(CorrectCache)
```

<a id="sym-407227"></a>

## AUsdStageActor::HasAuthorityOverStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4806 · function

```
bool AUsdStageActor::HasAuthorityOverStage() const
```

AST · строки 4806–4817

```
4808 Ветка препроцессора — #if WITH_EDITOR
4809   Если (GIsEditor)
4812     Возвращает !IsTemplate() && (!GetWorld() || !GetWorld()->IsGameWorld())
4816 Возвращает !IsTemplate()
```

<a id="sym-407228"></a>

## AUsdStageActor::OnSkelAnimationBaked

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4819 · function

```
void AUsdStageActor::OnSkelAnimationBaked(const FString & SkeletonPrimPath)
```

AST · строки 4819–4877

```
4821 Ветка препроцессора — #if USE_USD_SDK
4822   Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
4823   Если (!CurrentStage || !GRegenerateSkeletalAssetsOnControlRigBake)
4825     Завершает вызов без значения
4828   Объявляет — UE::FUsdPrim SkeletonPrim = CurrentStage.GetPrimAtPath(UE::FSdfPath{*SkeletonPrimPath});
4829   Если (!SkeletonPrim || !SkeletonPrim.IsA(TEXT("Skeleton")))
4831     Завершает вызов без значения
4834   Объявляет — UUsdPrimTwin* RootTwin = GetRootPrimTwin();
4835   Если (!RootTwin)
4837     Завершает вызов без значения
4840   Объявляет — UUsdPrimTwin* Twin = RootTwin->Find(SkeletonPrimPath);
4841   Если (!Twin)
4843     Завершает вызов без значения
4846   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Twin->GetSceneComponent());
4847   Если (!SkeletalMeshComponent)
4849     Завершает вызов без значения
4852   Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext(this, SkeletonPrimPath);
4854   Записывает в TranslationContext->bSequencerIsAnimating значение true
4856   Если (UsdInfoCache)
4858     Вызывает UsdInfoCache->GetInner().ResetTranslatedPrototypes()
4861   Если (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get() .CreateTranslatorForSchema(TranslationContext, UE::FUsdTyped(SkeletonPrim)))
4864     Если (TSharedPtr<FUsdSkelSkeletonTranslator> SkelRootTranslator = StaticCastSharedPtr<FUsdSkelSkeletonTranslator>(SchemaTranslator))
4869       Вызывает SkelRootTranslator->CreateAssets()
4870       Вызывает TranslationContext->CompleteTasks()
4873       Вызывает SkelRootTranslator->UpdateComponents(SkeletalMeshComponent)
```

<a id="sym-407229"></a>

## AUsdStageActor::UnloadAssets

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4879 · function

```
bool AUsdStageActor::UnloadAssets(const UE::FSdfPath & StartPrimPath,bool bForEntireSubtree)
```

AST · строки 4879–4944

```
4887 Если (!AssetCache || !PrimLinkCache)
4889   Возвращает false
4892 Вызывает AssetCache->Modify()
4893 Вызывает PrimLinkCache->Modify()
4895 Объявляет — bool bAssetsDiscarded = false;
4897 Объявляет — TSet<UE::FSdfPath> PrimPathsToRemove;
4898 Если (bForEntireSubtree)
4900   Перебор — for (const TPair<UE::FSdfPath, TArray<TWeakObjectPtr<UObject>>>& PrimPathToAssetIt : PrimLinkCache->GetInner().GetAllAssetPrimLinks())
4902     Объявляет — const UE::FSdfPath& LinkPrimPath = PrimPathToAssetIt.Key;
4903     Если (LinkPrimPath.HasPrefix(StartPrimPath) || LinkPrimPath == StartPrimPath)
4905       Вызывает PrimPathsToRemove.Add(LinkPrimPath)
4909 Иначе
4911   Вызывает PrimPathsToRemove.Add(StartPrimPath)
4914 Перебор — for (const UE::FSdfPath& PrimPathToRemove : PrimPathsToRemove)
4916   Объявляет — TArray<TWeakObjectPtr<UObject>> OldAssets = PrimLinkCache->GetInner().RemoveAllAssetPrimLinks(PrimPathToRemove);
4917   Перебор — for (const TWeakObjectPtr<UObject>& OldAsset : OldAssets)
4921     Объявляет — bool bAssetStillReferenced = false;
4922     Перебор — for (const UE::FSdfPath& LinkedPrim : PrimLinkCache->GetInner().GetPrimsForAsset(OldAsset.Get()))
4924       Если (!PrimPathsToRemove.Contains(LinkedPrim))
4926         Записывает в bAssetStillReferenced значение true
4927         Выходит из ближайшего цикла или switch — break;
4930     Если (bAssetStillReferenced)
4932       Переходит к следующей итерации — continue;
4939     Обновляет bAssetsDiscarded операцией |= с AssetCache->RemoveAssetReferencer(OldAsset.Get(), this)
4943 Возвращает bAssetsDiscarded
```

<a id="sym-407230"></a>

## AUsdStageActor::LoadAsset

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4946 · function

```
bool AUsdStageActor::LoadAsset(FUsdSchemaTranslationContext & TranslationContext,const UE::FUsdPrim & Prim)
```

AST · строки 4946–4977

```
4948 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::LoadAsset)
4950 Если (!AssetCache)
4952   Возвращает false
4955 Объявляет — int32 StartNumAssets = AssetCache->GetNumAssets();
4957 Вызывает AssetCache->Modify()
4958 Вызывает PrimLinkCache->Modify()
4962 Объявляет — TGuardValue<ITransaction*> SuppressTransaction{GUndo, nullptr};
4964 Если (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get().CreateTranslatorForSchema( // TranslationContext.AsShared(), UE::FUsdTyped(Prim) ))
4969   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::CreateAssetsForPrim)
4970   Вызывает SchemaTranslator->CreateAssets()
4973 Вызывает TranslationContext.CompleteTasks()
4976 Возвращает AssetCache->GetNumAssets() != StartNumAssets
```

<a id="sym-407231"></a>

## AUsdStageActor::LoadAssets

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4979 · function

```
bool AUsdStageActor::LoadAssets(FUsdSchemaTranslationContext & TranslationContext,const UE::FUsdPrim & StartPrim)
```

AST · строки 4979–5053

```
4981 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::LoadAssets)
4983 Если (!AssetCache)
4985   Возвращает false
4988 Объявляет — int32 StartNumAssets = AssetCache->GetNumAssets();
4990 Объявляет — auto CreateAssetsForPrims = [&TranslationContext](const TArray<UE::FUsdPrim>& AllPrimAssets, FSlowTask& Progress) { TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::CreateAssetsForPrims); for (const UE::FUsdPrim& UsdPrim : AllPrimAssets) { Progress.EnterProgressFrame(1.f); if (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get().CreateTranslatorForSchema( TranslationContext.AsShared(), UE::FUsdTyped(UsdPrim) )) { TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::CreateAssetsForPrim); SchemaTranslator->CreateAssets(); } } TranslationContext.CompleteTasks(); // Finish the assets tasks before moving on };
5011 Объявляет — auto PruneChildren = [&TranslationContext](const UE::FUsdPrim& UsdPrim) -> bool { if (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get() .CreateTranslatorForSchema(TranslationContext.AsShared(), UE::FUsdTyped(UsdPrim))) { return SchemaTranslator->CollapsesChildren(ECollapsingType::Assets); } return false; };
5022 Вызывает AssetCache->Modify()
5023 Вызывает PrimLinkCache->Modify()
5035 Объявляет — TGuardValue<ITransaction*> SuppressTransaction{GUndo, nullptr};
5038 Объявляет — TArray<UE::FUsdPrim> AllPrimAssets = UsdUtils::GetAllPrimsOfType(StartPrim, TEXT("UsdShadeMaterial"));
5040 Объявляет — FScopedSlowTask MaterialsProgress(AllPrimAssets.Num(), LOCTEXT("CreateMaterials", "Creating materials"));
5041 Вызывает CreateAssetsForPrims(AllPrimAssets, MaterialsProgress)
5045 Записывает в AllPrimAssets значение UsdUtils::GetAllPrimsOfType(StartPrim, TEXT("UsdSchemaBase"), PruneChildren, {TEXT("UsdShadeMaterial")})
5047 Объявляет — FScopedSlowTask AssetsProgress(AllPrimAssets.Num(), LOCTEXT("CreateAssets", "Creating assets"));
5048 Вызывает CreateAssetsForPrims(AllPrimAssets, AssetsProgress)
5052 Возвращает AssetCache->GetNumAssets() != StartNumAssets
```

<a id="sym-407232"></a>

## AUsdStageActor::LoadAssets::__anon83b9e2fa0f02

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 4991 · function

```
AUsdStageActor::LoadAssets::__anon83b9e2fa0f02(const TArray<UE::FUsdPrim>& AllPrimAssets, FSlowTask& Progress)
```

Лямбда AST · строки 4991–5009

```
4990 Захват лямбды — [&TranslationContext]
4992 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::CreateAssetsForPrims)
4994 Перебор — for (const UE::FUsdPrim& UsdPrim : AllPrimAssets)
4996   Вызывает Progress.EnterProgressFrame(1.f)
4998   Если (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get().CreateTranslatorForSchema( TranslationContext.AsShared(), UE::FUsdTyped(UsdPrim) ))
5003     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::CreateAssetsForPrim)
5004     Вызывает SchemaTranslator->CreateAssets()
5008 Вызывает TranslationContext.CompleteTasks()
```

<a id="sym-407233"></a>

## AUsdStageActor::LoadAssets::__anon83b9e2fa1002

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 5012 · function

```
bool AUsdStageActor::LoadAssets::__anon83b9e2fa1002(const UE::FUsdPrim& UsdPrim)
```

Лямбда AST · строки 5012–5020

```
5011 Захват лямбды — [&TranslationContext]
5013 Если (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get() .CreateTranslatorForSchema(TranslationContext.AsShared(), UE::FUsdTyped(UsdPrim)))
5016   Возвращает SchemaTranslator->CollapsesChildren(ECollapsingType::Assets)
5019 Возвращает false
```

<a id="sym-407234"></a>

## AUsdStageActor::AnimatePrims

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 5055 · function

```
void AUsdStageActor::AnimatePrims()
```

AST · строки 5055–5111

```
5057 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AUsdStageActor::AnimatePrims)
5060 Объявляет — const UE::FUsdStage& CurrentStage = static_cast<const AUsdStageActor*>(this)->GetUsdStage();
5061 Если (!CurrentStage)
5063   Завершает вызов без значения
5066 Если (UsdInfoCache)
5068   Вызывает UsdInfoCache->GetInner().ResetTranslatedPrototypes()
5071 Объявляет — TSharedRef<FUsdSchemaTranslationContext> TranslationContext = FUsdStageActorImpl::CreateUsdSchemaTranslationContext( this, GetRootPrimTwin()->PrimPath );
5078 Записывает в TranslationContext->bAllowRecomputingMaterialOverrides значение false
5081 Ветка препроцессора — #if WITH_EDITOR
5082   Если (GEditor)
5084     Объявляет — const bool bFocusIfOpen = false;
5085     Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LevelSequence, bFocusIfOpen);
5086     Если (ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor))
5088       Записывает в TranslationContext->bSequencerIsAnimating значение true
5093 Перебор — for (const FString& PrimPathWithHash : PrimsToAnimate)
5095   Объявляет — const FString PrimPathWithoutHash = UsdUtils::RemoveHashFromPrimPath(PrimPathWithHash);
5096   Объявляет — UE::FSdfPath PrimPath{*PrimPathWithoutHash};
5098   Если (TSharedPtr<FUsdSchemaTranslator> SchemaTranslator = FUsdSchemaTranslatorRegistry::Get().CreateTranslatorForSchema( TranslationContext, UE::FUsdTyped(CurrentStage.GetPrimAtPath(PrimPath)) ))
5103     Если (UUsdPrimTwin* UsdPrimTwin = GetRootPrimTwin()->Find(PrimPathWithoutHash))
5105       Вызывает SchemaTranslator->UpdateComponents(UsdPrimTwin->SceneComponent.Get())
5110 Вызывает TranslationContext->CompleteTasks()
```

<a id="sym-407235"></a>

## FScopedBlockNoticeListening::FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 5113 · function

```
FScopedBlockNoticeListening::FScopedBlockNoticeListening(AUsdStageActor * InStageActor)
```

AST · строки 5113–5120

```
5115 Записывает в StageActor значение InStageActor
5116 Если (InStageActor)
5118   Вызывает StageActor->StopListeningToUsdNotices()
```

<a id="sym-407236"></a>

## FScopedBlockNoticeListening::~FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActor.cpp, строка 5122 · function

```
FScopedBlockNoticeListening::~FScopedBlockNoticeListening()
```

AST · строки 5122–5128

```
5124 Если (AUsdStageActor* StageActorPtr = StageActor.Get())
5126   Вызывает StageActorPtr->ResumeListeningToUsdNotices()
```

<a id="sym-407237"></a>

## FUsdStageActorCustomization::FUsdStageActorCustomization

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 25 · function

```
FUsdStageActorCustomization::FUsdStageActorCustomization()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-407238"></a>

## FUsdStageActorCustomization::MakeInstance

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 29 · function

```
TSharedRef<IDetailCustomization> FUsdStageActorCustomization::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FUsdStageActorCustomization>()
```

<a id="sym-407239"></a>

## FUsdStageActorCustomization::CustomizeDetails

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 34 · function

```
void FUsdStageActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayoutBuilder)
```

AST · строки 34–271

```
36 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailLayoutBuilder.GetSelectedObjects();
37 Если (SelectedObjects.Num() != 1)
39   Завершает вызов без значения
42 Объявляет — TWeakObjectPtr<UObject> SelectedObject = SelectedObjects[0];
43 Если (!SelectedObject.IsValid())
45   Завершает вызов без значения
48 Записывает в CurrentActor значение Cast<AUsdStageActor>(SelectedObject.Get())
49 Если (!CurrentActor)
51   Завершает вызов без значения
54 Вызывает CurrentActor->OnStageChanged.AddSP(this, &FUsdStageActorCustomization::ForceRefreshDetails)
56 Вызывает RenderContextComboBoxItems.Reset()
57 Объявляет — TSharedPtr<FString> InitiallySelectedContext;
58 Перебор — for (const FName& Context : UsdUnreal::MaterialUtils::GetRegisteredRenderContexts())
60   Объявляет — TSharedPtr<FString> ContextStr;
61   Если (Context == UnrealIdentifiers::UniversalRenderContext)
63     Записывает в ContextStr значение MakeShared<FString>(UnrealIdentifiers::UniversalRenderContextDisplayString)
65   Иначе
67     Записывает в ContextStr значение MakeShared<FString>(Context.ToString())
70   Если (Context == CurrentActor->RenderContext)
72     Записывает в InitiallySelectedContext значение ContextStr
75   Вызывает RenderContextComboBoxItems.Add(ContextStr)
78 Объявляет — IDetailCategoryBuilder& CatBuilder = DetailLayoutBuilder.EditCategory(TEXT("USD"));
81 Объявляет — TWeakObjectPtr<AUsdStageActor> WeakActor = CurrentActor;
82 Операция — CatBuilder.AddCustomRow(FText()) .WholeRowContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("OpenInStageEditorText", "Open in USD Stage Editor")) .OnClicked_Lambda([WeakActor]() { if(AUsdStageActor* StageActor = WeakActor.Get()) { AUsdStageActor::OnOpenStageEditorClicked.Broadcast(StageActor); } return FReply::Handled(); }) ] ]
102 Если (TSharedPtr<IPropertyHandle> RenderContextProperty = DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AUsdStageActor, RenderContext)))
104   Вызывает DetailLayoutBuilder.HideProperty(RenderContextProperty)
106   Операция — CatBuilder.AddCustomRow(FText::FromString(TEXT("RenderContextCustomization"))) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Render context"))) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(RenderContextProperty->GetToolTipText()) ] .ValueContent() [ SAssignNew(RenderContextComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&RenderContextComboBoxItems) .InitiallySelectedItem(InitiallySelectedContext) .OnSelectionChanged(this, &FUsdStageActorCustomization::OnComboBoxSelectionChanged) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock) .Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))); }) .Content() [ SNew(STextBlock) .Text(this, &FUsdStageActorCustomization::GetComboBoxSelectedOptionText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
135 Если (TSharedPtr<IPropertyHandle> MaterialPurposeProperty = DetailLayoutBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AUsdStageActor, MaterialPurpose)))
137   Вызывает DetailLayoutBuilder.HideProperty(MaterialPurposeProperty)
139   Операция — CatBuilder.AddCustomRow(FText::FromString(TEXT("MaterialPurposeCustomization"))) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Material purpose"))) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(MaterialPurposeProperty->GetToolTipText()) ] .ValueContent() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(SComboBox< TSharedPtr<FString> >) .OptionsSource(&MaterialPurposeComboBoxItems) .OnComboBoxOpening_Lambda([this]() { MaterialPurposeComboBoxItems = { MakeShared<FString>(UnrealIdentifiers::MaterialAllPurpose), MakeShared<FString>(UnrealIdentifiers::MaterialPreviewPurpose), MakeShared<FString>(UnrealIdentifiers::MaterialFullPurpose) }; // Add additional purposes from project settings if (const UUsdProjectSettings* ProjectSettings = GetDefault<UUsdProjectSettings>()) { MaterialPurposeComboBoxItems.Reserve(MaterialPurposeComboBoxItems.Num() + ProjectSettings->AdditionalMaterialPurposes.Num()); TSet<FString> ExistingEntries = { UnrealIdentifiers::MaterialAllPurpose, UnrealIdentifiers::MaterialPreviewPurpose, UnrealIdentifiers::MaterialFullPurpose }; for (const FName& AdditionalPurpose : ProjectSettings->AdditionalMaterialPurposes) { FString AdditionalPurposeStr = AdditionalPurpose.ToString(); if (!ExistingEntries.Contains(AdditionalPurposeStr)) { ExistingEntries.Add(AdditionalPurposeStr); MaterialPurposeComboBoxItems.AddUnique(MakeShared<FString>(AdditionalPurposeStr)); } } } }) .OnGenerateWidget_Lambda([&](TSharedPtr<FString> Option) { TSharedPtr<SWidget> Widget = SNullWidget::NullWidget; if (Option) { Widget = SNew(STextBlock) .Text(FText::FromString((*Option) == UnrealIdentifiers::MaterialAllPurpose ? UnrealIdentifiers::MaterialAllPurposeText : *Option )) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); } return Widget.ToSharedRef(); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> ChosenOption, ESelectInfo::Type SelectInfo) { if (ChosenOption && CurrentActor) { CurrentActor->SetMaterialPurpose(**ChosenOption); } }) [ SNew(SEditableTextBox) .Text_Lambda([this]() -> FText { if (CurrentActor) { return FText::FromString(CurrentActor->MaterialPurpose == *UnrealIdentifiers::MaterialAllPurpose ? UnrealIdentifiers::MaterialAllPurposeText : CurrentActor->MaterialPurpose.ToString() ); } return FText::GetEmpty(); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType) { if (CommitType != ETextCommit::OnEnter) { return; } FString NewPurposeString = NewText.ToString(); FName NewPurpose = *NewPurposeString; bool bIsNew = true; for (const TSharedPtr<FString>& Purpose : MaterialPurposeComboBoxItems) { if (Purpose && *Purpose == NewPurposeString) { bIsNew = false; break; } } if (bIsNew) { if (UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>()) { ProjectSettings->AdditionalMaterialPurposes.AddUnique(NewPurpose); ProjectSettings->SaveConfig(); } } if (CurrentActor) { CurrentActor->SetMaterialPurpose(NewPurpose); } }) ] ] ]
263 Если (TSharedPtr<IPropertyHandle> TimeProperty = DetailLayoutBuilder.GetProperty(TEXT("Time")))
265   Вызывает CatBuilder.AddProperty(TimeProperty)
267 Если (TSharedPtr<IPropertyHandle> LevelSequenceProperty = DetailLayoutBuilder.GetProperty(TEXT("LevelSequence")))
269   Вызывает CatBuilder.AddProperty(LevelSequenceProperty)
```

<a id="sym-407240"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30102

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 91 · function

```
FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30102()
```

Лямбда AST · строки 91–98

```
90 Захват лямбды — [WeakActor]
92 Если (AUsdStageActor* StageActor = WeakActor.Get())
94   Вызывает AUsdStageActor::OnOpenStageEditorClicked.Broadcast(StageActor)
97 Возвращает FReply::Handled()
```

<a id="sym-407241"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30202

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 121 · function

```
FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30202(TSharedPtr<FString> Item)
```

Лямбда AST · строки 121–125

```
120 Захват лямбды — []
122 Возвращает SNew(STextBlock) .Text(Item.IsValid() ? FText::FromString(*Item) : FText::GetEmpty()) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-407242"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30302

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 155 · function

```
FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30302()
```

Лямбда AST · строки 155–184

```
154 Захват лямбды — [this]
156 Записывает в MaterialPurposeComboBoxItems значение { MakeShared<FString>(UnrealIdentifiers::MaterialAllPurpose), MakeShared<FString>(UnrealIdentifiers::MaterialPreviewPurpose), MakeShared<FString>(UnrealIdentifiers::MaterialFullPurpose) }
163 Если (const UUsdProjectSettings* ProjectSettings = GetDefault<UUsdProjectSettings>())
165   Вызывает MaterialPurposeComboBoxItems.Reserve(MaterialPurposeComboBoxItems.Num() + ProjectSettings->AdditionalMaterialPurposes.Num())
167   Объявляет — TSet<FString> ExistingEntries = { UnrealIdentifiers::MaterialAllPurpose, UnrealIdentifiers::MaterialPreviewPurpose, UnrealIdentifiers::MaterialFullPurpose };
173   Перебор — for (const FName& AdditionalPurpose : ProjectSettings->AdditionalMaterialPurposes)
175     Объявляет — FString AdditionalPurposeStr = AdditionalPurpose.ToString();
177     Если (!ExistingEntries.Contains(AdditionalPurposeStr))
179       Вызывает ExistingEntries.Add(AdditionalPurposeStr)
180       Вызывает MaterialPurposeComboBoxItems.AddUnique(MakeShared<FString>(AdditionalPurposeStr))
```

<a id="sym-407243"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30402

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 186 · function

```
FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30402(TSharedPtr<FString> Option)
```

Лямбда AST · строки 186–199

```
185 Захват лямбды — [&]
187 Объявляет — TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
188 Если (Option)
190   Записывает в Widget значение SNew(STextBlock) .Text(FText::FromString((*Option) == UnrealIdentifiers::MaterialAllPurpose ? UnrealIdentifiers::MaterialAllPurposeText : *Option )) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
198 Возвращает Widget.ToSharedRef()
```

<a id="sym-407244"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30502

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 201 · function

```
FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30502(TSharedPtr<FString> ChosenOption, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 201–206

```
200 Захват лямбды — [this]
202 Если (ChosenOption && CurrentActor)
204   Вызывает CurrentActor->SetMaterialPurpose(**ChosenOption)
```

<a id="sym-407245"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30602

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 210 · function

```
FText FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30602()
```

Лямбда AST · строки 210–220

```
209 Захват лямбды — [this]
211 Если (CurrentActor)
213   Возвращает FText::FromString(CurrentActor->MaterialPurpose == *UnrealIdentifiers::MaterialAllPurpose ? UnrealIdentifiers::MaterialAllPurposeText : CurrentActor->MaterialPurpose.ToString() )
219 Возвращает FText::GetEmpty()
```

<a id="sym-407246"></a>

## FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30702

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 223 · function

```
FUsdStageActorCustomization::CustomizeDetails::__anon06b474b30702(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 223–255

```
222 Захват лямбды — [this]
224 Если (CommitType != ETextCommit::OnEnter)
226   Завершает вызов без значения
229 Объявляет — FString NewPurposeString = NewText.ToString();
230 Объявляет — FName NewPurpose = *NewPurposeString;
232 Объявляет — bool bIsNew = true;
233 Перебор — for (const TSharedPtr<FString>& Purpose : MaterialPurposeComboBoxItems)
235   Если (Purpose && *Purpose == NewPurposeString)
237     Записывает в bIsNew значение false
238     Выходит из ближайшего цикла или switch — break;
242 Если (bIsNew)
244   Если (UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>())
246     Вызывает ProjectSettings->AdditionalMaterialPurposes.AddUnique(NewPurpose)
247     Вызывает ProjectSettings->SaveConfig()
251 Если (CurrentActor)
253   Вызывает CurrentActor->SetMaterialPurpose(NewPurpose)
```

<a id="sym-407247"></a>

## FUsdStageActorCustomization::CustomizeDetails

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 273 · function

```
void FUsdStageActorCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 273–277

```
275 Записывает в DetailBuilderWeakPtr значение DetailBuilder
276 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-407248"></a>

## FUsdStageActorCustomization::OnComboBoxSelectionChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 279 · function

```
void FUsdStageActorCustomization::OnComboBoxSelectionChanged(TSharedPtr<FString> NewContext,ESelectInfo::Type SelectType)
```

AST · строки 279–296

```
281 Если (CurrentActor == nullptr || !NewContext.IsValid())
283   Завершает вызов без значения
286 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RenderContextChangedTransaction", "Changed the UsdStageActor {0}'s RenderContext to '{1}'"), FText::FromString(CurrentActor->GetActorLabel()), FText::FromString(NewContext.IsValid() ? *NewContext : TEXT("None")) ));
292 Объявляет — FName NewContextName = (*NewContext) == UnrealIdentifiers::UniversalRenderContextDisplayString ? UnrealIdentifiers::UniversalRenderContext : FName(**NewContext);
295 Вызывает CurrentActor->SetRenderContext(NewContextName)
```

<a id="sym-407249"></a>

## FUsdStageActorCustomization::GetComboBoxSelectedOptionText

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 298 · function

```
FText FUsdStageActorCustomization::GetComboBoxSelectedOptionText() const
```

AST · строки 298–307

```
300 Объявляет — TSharedPtr<FString> SelectedItem = RenderContextComboBox->GetSelectedItem();
301 Если (SelectedItem.IsValid())
303   Возвращает FText::FromString(*SelectedItem)
306 Возвращает FText::GetEmpty()
```

<a id="sym-407250"></a>

## FUsdStageActorCustomization::ForceRefreshDetails

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.cpp, строка 309 · function

```
void FUsdStageActorCustomization::ForceRefreshDetails()
```

AST · строки 309–317

```
312 Объявляет — IDetailLayoutBuilder* DetailLayoutBuilder = DetailBuilderWeakPtr.Pin().Get();
313 Если (DetailLayoutBuilder)
315   Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-407251"></a>

## FUsdStageActorCustomization::FUsdStageActorCustomization

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 16 · prototype

```
FUsdStageActorCustomization::FUsdStageActorCustomization()
```

[Разбор связанной реализации](symbols-0408.md#sym-407237)

<a id="sym-407252"></a>

## FUsdStageActorCustomization::MakeInstance

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FUsdStageActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0408.md#sym-407238)

<a id="sym-407253"></a>

## FUsdStageActorCustomization::CustomizeDetails

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 20 · prototype

```
void FUsdStageActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0408.md#sym-407239)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-407254"></a>

## FUsdStageActorCustomization::CustomizeDetails

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 21 · prototype

```
void FUsdStageActorCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407247)

<a id="sym-407255"></a>

## FUsdStageActorCustomization::OnComboBoxSelectionChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 25 · prototype

```
void FUsdStageActorCustomization::OnComboBoxSelectionChanged(TSharedPtr<FString> NewContext,ESelectInfo::Type SelectType)
```

[Разбор связанной реализации](symbols-0408.md#sym-407248)

<a id="sym-407256"></a>

## FUsdStageActorCustomization::GetComboBoxSelectedOptionText

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 26 · prototype

```
FText FUsdStageActorCustomization::GetComboBoxSelectedOptionText() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407249)

<a id="sym-407257"></a>

## FUsdStageActorCustomization::ForceRefreshDetails

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageActorCustomization.h, строка 27 · prototype

```
void FUsdStageActorCustomization::ForceRefreshDetails()
```

[Разбор связанной реализации](symbols-0408.md#sym-407250)

<a id="sym-407258"></a>

## FUsdStageModule::StartupModule

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 27 · function

```
void FUsdStageModule::StartupModule()
```

AST · строки 27–70

```
29 Объявляет — using namespace UE::UniversalObjectLocator;
31 Объявляет — IUniversalObjectLocatorModule& UolModule = FModuleManager::Get().LoadModuleChecked<IUniversalObjectLocatorModule>("UniversalObjectLocator");
32 Объявляет — FFragmentTypeParameters Parameters{"usdprim", NSLOCTEXT("USDStageModule", "UsdPrimLocatorFragment", "UsdPrim")};
33 Записывает в Parameters.PrimaryEditorType значение "UsdPrim"
34 Записывает в FUsdPrimLocatorFragment::FragmentType значение UolModule.RegisterFragmentType<FUsdPrimLocatorFragment>(Parameters)
36 Ветка препроцессора — #if WITH_EDITOR
37   Объявляет — IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<IUniversalObjectLocatorEditorModule>( "UniversalObjectLocatorEditor" );
40   Вызывает UolEditorModule.RegisterLocatorEditor("UsdPrim", MakeShared<FUsdPrimLocatorEditor>())
42   Вызывает LLM_SCOPE_BYTAG(Usd)
44   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
45   Вызывает PropertyModule.RegisterCustomClassLayout( TEXT("UsdStageActor"), FOnGetDetailCustomizationInstance::CreateStatic(&FUsdStageActorCustomization::MakeInstance) )
50   Вызывает Sequencers.Reset()
51   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
52   Записывает в OnSequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated(FOnSequencerCreated::FDelegate::CreateLambda( [this](TSharedRef<ISequencer> NewSequencer) { // Cleanup stale pointers for (int32 Index = Sequencers.Num() - 1; Index >= 0; --Index) { if (!Sequencers[Index].IsValid()) { const int32 Count = 1; Sequencers.RemoveAt(Index, Count, EAllowShrinking::No); } } // Assuming the new one is valid given it's a TSharedRef Sequencers.Add(NewSequencer.ToWeakPtr()); } ))
```

<a id="sym-407259"></a>

## FUsdStageModule::StartupModule::__anona0d183470102

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 54 · function

```
FUsdStageModule::StartupModule::__anona0d183470102(TSharedRef<ISequencer> NewSequencer)
```

Лямбда AST · строки 54–67

```
53 Захват лямбды — [this]
56 Цикл — for (int32 Index = Sequencers.Num() - 1; Index >= 0; --Index)
58   Если (!Sequencers[Index].IsValid())
60     Объявляет — const int32 Count = 1;
61     Вызывает Sequencers.RemoveAt(Index, Count, EAllowShrinking::No)
66 Вызывает Sequencers.Add(NewSequencer.ToWeakPtr())
```

<a id="sym-407260"></a>

## FUsdStageModule::ShutdownModule

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 72 · function

```
void FUsdStageModule::ShutdownModule()
```

AST · строки 72–98

```
74 Объявляет — using namespace UE::UniversalObjectLocator;
76 Если (IUniversalObjectLocatorModule* UolModule = FModuleManager::Get().GetModulePtr<IUniversalObjectLocatorModule>("UniversalObjectLocator"))
78   Вызывает UolModule->UnregisterFragmentType(FUsdPrimLocatorFragment::FragmentType)
81 Ветка препроцессора — #if WITH_EDITOR
82   Если (IUniversalObjectLocatorEditorModule* UolEditorModule = FModuleManager::Get().GetModulePtr<IUniversalObjectLocatorEditorModule>( "UniversalObjectLocatorEditor" ))
86     Вызывает UolEditorModule->UnregisterLocatorEditor("UsdPrim")
89   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
90   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("UsdStageActor"))
92   Если (ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
94     Вызывает SequencerModule->UnregisterOnSequencerCreated(OnSequencerCreatedHandle)
95     Вызывает Sequencers.Reset()
```

<a id="sym-407261"></a>

## FUsdStageModule::GetExistingSequencers

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 102 · function

```
const TArray<TWeakPtr<ISequencer>> & FUsdStageModule::GetExistingSequencers() const
```

Границы Ctags · строки 102–105

```
104 Возвращает Sequencers
```

<a id="sym-407262"></a>

## FUsdStageModule::GetUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 108 · function

```
AUsdStageActor & FUsdStageModule::GetUsdStageActor(UWorld * World)
```

Границы Ctags · строки 108–118

```
110 Если (AUsdStageActor* UsdStageActor = FindUsdStageActor(World))
112   Возвращает *UsdStageActor
114 Иначе
116   Возвращает *(World->SpawnActor<AUsdStageActor>())
```

<a id="sym-407263"></a>

## FUsdStageModule::FindUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 120 · function

```
AUsdStageActor * FUsdStageModule::FindUsdStageActor(UWorld * World)
```

AST · строки 120–131

```
122 Цикл — for (FActorIterator ActorIterator(World); ActorIterator; ++ActorIterator)
124   Если (AUsdStageActor* UsdStageActor = Cast<AUsdStageActor>(*ActorIterator))
126     Возвращает UsdStageActor
130 Возвращает nullptr
```

<a id="sym-407264"></a>

## IMPLEMENT_MODULE_USD

Plugins/Importers/USDImporter/Source/USDStage/Private/USDStageModule.cpp, строка 140 · prototype

```
IMPLEMENT_MODULE_USD(FUsdStageModule,USDStage)
```

[Одноимённые определения макроса](macros.md#macro-657)

<a id="sym-407265"></a>

## operator <<

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FTransactorAttributeChange & Change)
```

Границы Ctags · строки 91–100

```
93 Операция — Ar << Change.Field
94 Операция — Ar << Change.AttributeTypeName
95 Операция — Ar << Change.OldValue
96 Операция — Ar << Change.NewValue
97 Операция — Ar << Change.TimeSamples
98 Операция — Ar << Change.TimeValues
99 Возвращает Ar
```

<a id="sym-407266"></a>

## operator <<

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 102 · function

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FPrimChangeFlags & Flags)
```

Границы Ctags · строки 102–121

```
104 Объявляет — TArray<uint8> Bytes;
105 Если (Ar.IsLoading())
107   Операция — Ar << Bytes
109   Вызывает check(Bytes.Num() == sizeof(Flags))
110   Вызывает FMemory::Memcpy(reinterpret_cast<uint8*>(&Flags), Bytes.GetData(), sizeof(Flags))
112 Иначе
112   Если (Ar.IsSaving())
114     Вызывает Bytes.SetNumZeroed(sizeof(Flags))
115     Вызывает FMemory::Memcpy(Bytes.GetData(), reinterpret_cast<uint8*>(&Flags), sizeof(Flags))
117     Операция — Ar << Bytes
120 Возвращает Ar
```

<a id="sym-407267"></a>

## operator <<

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 123 · function

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FTransactorObjectChange & Change)
```

Границы Ctags · строки 123–131

```
125 Операция — Ar << Change.FieldChanges
126 Операция — Ar << Change.Flags
127 Операция — Ar << Change.PrimTypeName
128 Операция — Ar << Change.PrimAppliedSchemas
129 Операция — Ar << Change.OldPath
130 Возвращает Ar
```

<a id="sym-407268"></a>

## operator <<

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 133 · function

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FTransactorRecordedEdit & Edit)
```

Границы Ctags · строки 133–139

```
135 Операция — Ar << Edit.ObjectType
136 Операция — Ar << Edit.ObjectPath
137 Операция — Ar << Edit.ObjectChanges
138 Возвращает Ar
```

<a id="sym-407269"></a>

## operator <<

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 141 · function

```
FArchive & operator <<(FArchive & Ar,UsdUtils::FTransactorRecordedEdits & Edits)
```

Границы Ctags · строки 141–147

```
143 Операция — Ar << Edits.EditTargetIdentifier
144 Операция — Ar << Edits.IsolatedLayerIdentifier
145 Операция — Ar << Edits.Edits
146 Возвращает Ar
```

<a id="sym-407270"></a>

## UsdUtils::ConvertFieldValueMap

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 155 · function

```
bool UsdUtils::ConvertFieldValueMap(const FObjectChangesByPath & InChanges,const UE::FUsdStage & InStage,FTransactorRecordedEdits & InOutEdits)
```

AST · строки 155–301

```
157 Вызывает InOutEdits.Edits.Reserve(InChanges.Num() + InOutEdits.Edits.Num())
159 Перебор — for (const TPair<FString, TArray<FSdfChangeListEntry>>& ChangesByPrimPath : InChanges)
161   Объявляет — const FString& ObjectPath = ChangesByPrimPath.Key;
162   Объявляет — const TArray<FSdfChangeListEntry>& Changes = ChangesByPrimPath.Value;
164   Объявляет — UE::FSdfPath UEObjectPath{*ObjectPath};
166   Объявляет — UE::FSdfPath PrimPath = UEObjectPath.GetAbsoluteRootOrPrimPath();
167   Объявляет — UE::FUsdPrim Prim = InStage.GetPrimAtPath(PrimPath);
169   Объявляет — FString PropertyName = UEObjectPath.IsPropertyPath() ? UEObjectPath.GetName() : FString{};
171   Объявляет — FTransactorRecordedEdit& Edit = InOutEdits.Edits.Emplace_GetRef();
172   Записывает в Edit.ObjectPath значение ObjectPath
173   Записывает в Edit.ObjectType значение UEObjectPath.IsAbsoluteRootOrPrimPath() ? EObjectType::Prim : (Prim && Prim.HasRelationship(*PropertyName)) ? EObjectType::Relationship : EObjectType::Attribute
177   Перебор — for (const FSdfChangeListEntry& Change : Changes)
179     Объявляет — FTransactorObjectChange& ConvertedChange = Edit.ObjectChanges.Emplace_GetRef();
180     Записывает в ConvertedChange.Flags значение Change.Flags
181     Записывает в ConvertedChange.OldPath значение Change.OldPath
184     Если (Prim && (ConvertedChange.Flags.bDidAddInertPrim || // ConvertedChange.Flags.bDidAddNonInertPrim || // ConvertedChange.Flags.bDidRemoveInertPrim || // ConvertedChange.Flags.bDidRemoveNonInertPrim))
190       Записывает в ConvertedChange.PrimTypeName значение Prim.GetTypeName().ToString()
192       Объявляет — TArray<FName> AppliedSchemaNames = Prim.GetAppliedSchemas();
193       Вызывает ConvertedChange.PrimAppliedSchemas.Reset(AppliedSchemaNames.Num())
194       Перебор — for (const FName SchemaName : AppliedSchemaNames)
196         Вызывает ConvertedChange.PrimAppliedSchemas.Add(SchemaName.ToString())
199       Вызывает USD_LOG_INFO( TEXT("Recorded the %s of prim '%s' with TypeName '%s' and PrimAppliedSchemas [%s]"), (ConvertedChange.Flags.bDidAddInertPrim || ConvertedChange.Flags.bDidAddNonInertPrim) ? TEXT("addition") : TEXT("removal"), *ObjectPath, *ConvertedChange.PrimTypeName, *FString::Join(ConvertedChange.PrimAppliedSchemas, TEXT(", ")) )
208     Если (Prim && ConvertedChange.Flags.bDidRename)
210       Вызывает USD_LOG_INFO( TEXT("Recorded the rename of prim '%s' into '%s'"), *ConvertedChange.OldPath, *ObjectPath )
218     Если (!Prim)
221       Если (!ConvertedChange.Flags.bDidRemoveInertPrim && !ConvertedChange.Flags.bDidRemoveNonInertPrim)
223         Вызывает USD_LOG_WARNING(TEXT("Failed to find prim at path '%s' when serializing object changes in transactor"), *ObjectPath)
225       Переходит к следующей итерации — continue;
228     Перебор — for (const FFieldChange& FieldChange : Change.FieldChanges)
230       Объявляет — FTransactorAttributeChange& ConvertedAttributeChange = ConvertedChange.FieldChanges.Emplace_GetRef();
231       Записывает в ConvertedAttributeChange.Field значение FieldChange.Field
233       Объявляет — FConvertedVtValue ConvertedOldValue;
234       Если (UsdToUnreal::ConvertValue(FieldChange.OldValue, ConvertedOldValue))
236         Записывает в ConvertedAttributeChange.OldValue значение ConvertedOldValue
239       Объявляет — FConvertedVtValue ConvertedNewValue;
240       Если (UsdToUnreal::ConvertValue(FieldChange.NewValue, ConvertedNewValue))
242         Записывает в ConvertedAttributeChange.NewValue значение ConvertedNewValue
247       Если (!FieldChange.OldValue.IsEmpty() && (ConvertedChange.Flags.bDidRemoveProperty || // ConvertedChange.Flags.bDidRemovePropertyWithOnlyRequiredFields))
251         Записывает в ConvertedAttributeChange.AttributeTypeName значение UsdUtils::GetImpliedTypeName(FieldChange.OldValue)
252         Вызывает USD_LOG_INFO( TEXT( "Recording the removal of properties is not fully supported: Using underlying type '%s' for record of attribute '%s' of prim '%s', as we don't have access to the attribute's role" ), *ConvertedAttributeChange.AttributeTypeName, *PropertyName, *ObjectPath )
263       Если (Edit.ObjectType == EObjectType::Attribute && !Prim.IsPseudoRoot() && !PropertyName.IsEmpty() && !ConvertedChange.Flags.bDidRemoveProperty && !ConvertedChange.Flags.bDidRemovePropertyWithOnlyRequiredFields)
266         Если (UE::FUsdAttribute Attribute = Prim.GetAttribute(*PropertyName))
268           Записывает в ConvertedAttributeChange.AttributeTypeName значение Attribute.GetTypeName().ToString()
272           Если (ConvertedChange.Flags.bDidChangeAttributeTimeSamples)
274             Вызывает Attribute.GetTimeSamples(ConvertedAttributeChange.TimeSamples)
275             Вызывает ConvertedAttributeChange.TimeValues.SetNum(ConvertedAttributeChange.TimeSamples.Num())
277             Цикл — for (int32 Index = 0; Index < ConvertedAttributeChange.TimeSamples.Num(); Index++)
279               Объявляет — UE::FVtValue UsdValue;
280               Если (Attribute.Get(UsdValue, ConvertedAttributeChange.TimeSamples[Index]))
282                 Вызывает UsdToUnreal::ConvertValue(UsdValue, ConvertedAttributeChange.TimeValues[Index])
287         Иначе
289           Вызывает USD_LOG_WARNING( TEXT("Failed to find attribute '%s' for prim at path '%s' when serializing object changes in transactor"), *PropertyName, *PrimPath.GetString() )
300 Возвращает true
```

<a id="sym-407271"></a>

## UsdUtils::ApplyPrimChange

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 303 · function

```
bool UsdUtils::ApplyPrimChange(const UE::FSdfPath & PrimPath,const FTransactorObjectChange & PrimChange,UE::FUsdStage & Stage,EApplicationDirection Direction)
```

AST · строки 303–378

```
310 Объявляет — const bool bAdd = PrimChange.Flags.bDidAddInertPrim || PrimChange.Flags.bDidAddNonInertPrim;
311 Объявляет — const bool bRemove = PrimChange.Flags.bDidRemoveInertPrim || PrimChange.Flags.bDidRemoveNonInertPrim;
312 Объявляет — const bool bRename = PrimChange.Flags.bDidRename;
314 Если ((bAdd && Direction == EApplicationDirection::Forward) || (bRemove && Direction == EApplicationDirection::Reverse))
316   Вызывает USD_LOG_INFO(TEXT("Creating prim '%s' with typename '%s'"), *PrimPath.GetString(), *PrimChange.PrimTypeName)
318   Объявляет — UE::FUsdPrim Prim = Stage.DefinePrim(PrimPath, *PrimChange.PrimTypeName);
319   Если (!Prim)
321     Возвращает false
324   Возвращает true
326 Иначе
326   Если ((bAdd && Direction == EApplicationDirection::Reverse) || (bRemove && Direction == EApplicationDirection::Forward))
328     Вызывает USD_LOG_INFO(TEXT("Removing prim '%s' with typename '%s'"), *PrimPath.GetString(), *PrimChange.PrimTypeName)
330     Вызывает UsdUtils::RemoveAllLocalPrimSpecs(Stage.GetPrimAtPath(PrimPath), Stage.GetEditTarget())
331     Возвращает true
333   Иначе
333     Если (bRename)
335       Объявляет — FString NewName;
336       Объявляет — FString CurrentPath;
338       Если (Direction == EApplicationDirection::Forward)
341         Записывает в CurrentPath значение PrimChange.OldPath
342         Записывает в NewName значение PrimPath.GetElementString()
344       Иначе
346         Записывает в CurrentPath значение PrimPath.GetString()
347         Записывает в NewName значение UE::FSdfPath(*PrimChange.OldPath).GetElementString()
353       Объявляет — UE::FSdfPath UsdCurrentPath = UE::FSdfPath(*CurrentPath).StripAllVariantSelections();
355       Если (UE::FUsdPrim Prim = Stage.GetPrimAtPath(UsdCurrentPath))
357         Вызывает USD_LOG_INFO(TEXT("Renaming prim '%s' to '%s'"), *Prim.GetPrimPath().GetString(), *NewName)
359         Объявляет — const bool bDidRename = UsdUtils::RenamePrim(Prim, *NewName);
360         Если (bDidRename)
362           Возвращает true
365       Иначе
365         Если (UE::FUsdPrim TargetPrim = Stage.GetPrimAtPath(UsdCurrentPath.ReplaceName(*NewName)))
371           Возвращает true
374       Вызывает USD_LOG_WARNING(TEXT("Failed to rename prim at path '%s' to name '%s'"), *CurrentPath, *NewName)
377 Возвращает false
```

<a id="sym-407272"></a>

## UsdUtils::ApplyAttributeTimeSamples

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 380 · function

```
bool UsdUtils::ApplyAttributeTimeSamples(const FTransactorAttributeChange & AttributeChange,const UE::FSdfPath & ObjectPath,UE::FUsdPrim & Prim)
```

AST · строки 380–443

```
382 Если (!Prim || AttributeChange.TimeSamples.Num() == 0 || AttributeChange.TimeSamples.Num() != AttributeChange.TimeValues.Num())
384   Возвращает false
387 Объявляет — FString PropertyName = ObjectPath.GetName();
391 Объявляет — UE::FUsdAttribute Attribute = Prim.GetAttribute(*PropertyName);
392 Если (!Attribute)
394   Записывает в Attribute значение Prim.CreateAttribute(*PropertyName, *AttributeChange.AttributeTypeName)
396 Если (!Attribute)
398   Возвращает false
403 Вызывает Attribute.ClearMetadata(TEXT("timeSamples"))
405 Вызывает USD_LOG_INFO( TEXT("Applying '%d' timeSamples for attribute '%s' of prim '%s'"), AttributeChange.TimeSamples.Num(), *PropertyName, *Prim.GetPrimPath().GetString() )
412 Объявляет — bool bSuccess = true;
413 Цикл — for (int32 Index = 0; Index < AttributeChange.TimeSamples.Num(); Index++)
415   Объявляет — UE::FVtValue Value;
416   Если (UnrealToUsd::ConvertValue(AttributeChange.TimeValues[Index], Value))
418     Если (!Attribute.Set(Value, AttributeChange.TimeSamples[Index]))
420       Вызывает USD_LOG_WARNING( TEXT("Failed to apply value '%s' at timesample '%f' for attribute '%s' of prim '%s'"), *UsdUtils::Stringify(Value), AttributeChange.TimeSamples[Index], *PropertyName, *Prim.GetPrimPath().GetString() )
427       Записывает в bSuccess значение false
430   Иначе
432     Вызывает USD_LOG_WARNING( TEXT("Failed to convert value for timesample '%f' for attribute '%s' of prim '%s'"), AttributeChange.TimeSamples[Index], *PropertyName, *Prim.GetPrimPath().GetString() )
438     Записывает в bSuccess значение false
442 Возвращает bSuccess
```

<a id="sym-407273"></a>

## UsdUtils::ApplyAttributeChange

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 445 · function

```
bool UsdUtils::ApplyAttributeChange(const UE::FUsdPrim & Prim,const UE::FSdfPath & ObjectPath,const EObjectType ObjectType,const FString & Field,const FString & AttributeTypeName,bool bRemoveProperty,const FConvertedVtValue & Value,TOptional<double> Time={} )
```

AST · строки 445–650

```
456 Если (!Prim)
458   Возвращает false
461 Объявляет — bool bCreated = false;
463 Объявляет — FString PropertyName = ObjectPath.IsPropertyPath() ? ObjectPath.GetName() : FString{};
464 Объявляет — UE::FUsdAttribute Attribute;
465 Объявляет — UE::FUsdRelationship Relationship;
467 Если (bRemoveProperty)
469   Если (ObjectType == EObjectType::Relationship)
471     Записывает в PropertyName значение ObjectPath.GetName()
472     Записывает в Relationship значение Prim.GetRelationship(*PropertyName)
473     Если (!Relationship)
475       Возвращает true
478   Иначе
478     Если (ObjectType == EObjectType::Attribute)
480       Записывает в PropertyName значение ObjectPath.GetName()
481       Записывает в Attribute значение Prim.GetAttribute(*PropertyName)
482       Если (!Attribute)
484         Возвращает true
488 Иначе
490   Если (ObjectType == EObjectType::Relationship)
492     Объявляет — bool bHadRelationship = Prim.HasRelationship(*PropertyName);
493     Записывает в Relationship значение Prim.CreateRelationship(*PropertyName)
494     Если (!Relationship)
496       Вызывает USD_LOG_WARNING(TEXT("Failed to create relationship '%s' with for prim '%s'"), *PropertyName, *Prim.GetPrimPath().GetString())
498       Возвращает false
501     Записывает в bCreated значение !bHadRelationship
503   Иначе
503     Если (ObjectType == EObjectType::Attribute)
505       Объявляет — bool bHadAttr = Prim.HasAttribute(*PropertyName);
506       Записывает в Attribute значение Prim.CreateAttribute(*PropertyName, *AttributeTypeName)
507       Если (!Attribute)
510         Если (AttributeTypeName.IsEmpty())
512           Вызывает USD_LOG_WARNING( TEXT("Failed to create attribute '%s' with typename '%s' for prim '%s'"), *PropertyName, *AttributeTypeName, *Prim.GetPrimPath().GetString() )
520         Возвращает false
523       Записывает в bCreated значение !bHadAttr
527 Объявляет — UE::FVtValue WrapperValue;
528 Если (!UnrealToUsd::ConvertValue(Value, WrapperValue))
530   Вызывает USD_LOG_WARNING( TEXT("Failed to convert VtValue back to USD when applying it to object '%s' field '%s'"), *ObjectPath.GetString(), *Field )
535   Возвращает false
538 Вызывает USD_LOG_INFO( TEXT("%s object '%s' (typename '%s'), field '%s' with value '%s' at time '%s'"), bCreated ? TEXT("Creating") : WrapperValue.IsEmpty() ? bRemoveProperty ? TEXT("Removing") : TEXT("Clearing") : TEXT("Setting"), *ObjectPath.GetString(), *AttributeTypeName, *Field, WrapperValue.IsEmpty() ? TEXT("<empty>") : *UsdUtils::Stringify(WrapperValue), Time.IsSet() ? *LexToString(Time.GetValue()) : TEXT("<unset>") )
552 Если (bRemoveProperty && !PropertyName.IsEmpty())
554   Вызывает Prim.RemoveProperty(*PropertyName)
555   Возвращает true
558 Если (Field == TEXT("default"))
560   Если (WrapperValue.IsEmpty())
562     Если (Time.IsSet() && Attribute)
564       Вызывает Attribute.ClearAtTime(Time.GetValue())
566     Иначе
566       Если (Attribute)
568         Вызывает Attribute.Clear()
571   Иначе
571     Если (Attribute)
573       Вызывает Attribute.Set(WrapperValue, Time)
577 Иначе
577   Если (ObjectType == EObjectType::Relationship && Field == TEXT("targetPaths"))
579     Если (WrapperValue.IsEmpty())
581       Если (Attribute)
583         Вызывает Attribute.Clear()
585       Иначе
585         Если (Relationship)
587           Объявляет — bool bRemoveSpec = false;
588           Вызывает Relationship.ClearTargets(bRemoveSpec)
591     Иначе
595       Если (Value.SourceType == EUsdBasicDataTypes::String && Value.bIsArrayValued)
597         Объявляет — TArray<UE::FSdfPath> Targets;
598         Перебор — for (const FConvertedVtValueEntry& Entry : Value.Entries)
601           Если (Entry.Num() == 1)
603             Объявляет — const FConvertedVtValueComponent& Component = Entry[0];
604             Если (const FString* HeldString = Component.TryGet<FString>())
606               Вызывает Targets.Add(UE::FSdfPath{**HeldString})
611         Вызывает Relationship.SetTargets(Targets)
615   Иначе
617     Если (WrapperValue.IsEmpty())
619       Если (Attribute)
621         Вызывает Attribute.ClearMetadata(*Field)
623       Иначе
623         Если (Relationship)
625           Вызывает Relationship.ClearMetadata(*Field)
627         Иначе
629           Вызывает Prim.ClearMetadata(*Field)
632     Иначе
634       Если (Attribute)
636         Вызывает Attribute.SetMetadata(*Field, WrapperValue)
638       Иначе
638         Если (Relationship)
640           Вызывает Relationship.SetMetadata(*Field, WrapperValue)
642         Иначе
644           Вызывает Prim.SetMetadata(*Field, WrapperValue)
649 Возвращает true
```

<a id="sym-407274"></a>

## UsdUtils::ApplyStageMetadataChange

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 652 · function

```
bool UsdUtils::ApplyStageMetadataChange(const FString & FieldName,const FConvertedVtValue & Value,UE::FUsdStage & Stage)
```

AST · строки 652–683

```
654 Если (!Stage || FieldName.IsEmpty())
656   Возвращает false
659 Объявляет — UE::FVtValue WrapperValue;
660 Если (!UnrealToUsd::ConvertValue(Value, WrapperValue))
662   Вызывает USD_LOG_WARNING(TEXT("Failed to convert VtValue back to USD when applying it to stage metadata field '%s'"), *FieldName)
663   Возвращает false
666 Вызывает USD_LOG_INFO(TEXT("Setting stage metadata '%s', with value '%s'"), *FieldName, *UsdUtils::Stringify(WrapperValue))
668 Объявляет — UE::FSdfLayer OldEditTarget = Stage.GetEditTarget();
669 Вызывает Stage.SetEditTarget(Stage.GetRootLayer())
671 Если (WrapperValue.IsEmpty())
673   Вызывает Stage.ClearMetadata(*FieldName)
675 Иначе
677   Вызывает Stage.SetMetadata(*FieldName, WrapperValue)
680 Вызывает Stage.SetEditTarget(OldEditTarget)
682 Возвращает true
```

<a id="sym-407275"></a>

## UsdUtils::ApplyFieldMapToStage

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 686 · function

```
UsdUtils::FCaseSensitiveStringSet UsdUtils::ApplyFieldMapToStage(const FTransactorEditStorage & EditStorage,EApplicationDirection Direction,AUsdStageActor * StageActor)
```

AST с фрагментами · строки 686–830

```
688 Объявляет — UE::FUsdStage& Stage = StageActor->GetOrOpenUsdStage();
689 Если (!Stage)
691   Возвращает {}
694 Объявляет — UsdUtils::FCaseSensitiveStringSet PrimsChanged;
696 Объявляет — int32 Start = 0;
697 Объявляет — int32 End = 0;
698 Объявляет — int32 Incr = 0;
699 Если (Direction == EApplicationDirection::Forward)
701   Записывает в Start значение 0
702   Записывает в End значение EditStorage.Num()
703   Записывает в Incr значение 1
705 Иначе
707   Записывает в Start значение EditStorage.Num() - 1
708   Записывает в End значение -1
709   Записывает в Incr значение -1
712 Объявляет — UE::FSdfLayer OldEditTarget = Stage.GetEditTarget();
713 Объявляет — FString LastEditTargetIdentifier;
715 Цикл — for (int32 EditIndex = Start; EditIndex != End; EditIndex += Incr)
717   Объявляет — const FTransactorRecordedEdits& Edits = EditStorage[EditIndex];
720   Объявляет — const FString CurrentIsolatedLayer = StageActor->GetIsolatedRootLayer();
721   Если (CurrentIsolatedLayer != Edits.IsolatedLayerIdentifier)
723     Объявляет — UE::FSdfLayer LayerToIsolate = Edits.IsolatedLayerIdentifier.IsEmpty() ? UE::FSdfLayer{} : UE::FSdfLayer::FindOrOpen(*Edits.IsolatedLayerIdentifier);
728     Объявляет — const bool bLoadUsdStage = false;
729     Вызывает StageActor->IsolateLayer(LayerToIsolate, bLoadUsdStage)
732   Если (Edits.EditTargetIdentifier != LastEditTargetIdentifier)
734     Ветка препроцессора — #if USE_USD_SDK
735       Объявляет — UE::FSdfLayer EditTarget = UsdUtils::FindLayerForIdentifier(*Edits.EditTargetIdentifier, Stage);
736       Если (!EditTarget)
738         Вызывает USD_LOG_WARNING( TEXT("Ignoring application of recorded USD stage changes as the edit target with identifier '%s' cannot be found or opened"), *Edits.EditTargetIdentifier )
745       Вызывает Stage.SetEditTarget(EditTarget)
746       Записывает в LastEditTargetIdentifier значение Edits.EditTargetIdentifier
750   Перебор — for (const FTransactorRecordedEdit& Edit : Edits.Edits)
752     Если (Edit.ObjectChanges.Num() == 0)
754       Переходит к следующей итерации — continue;
757     Вызывает PrimsChanged.Add(Edit.ObjectPath)
759     Если (Edit.ObjectPath == TEXT("/"))
761       Перебор — for (const FTransactorObjectChange& PrimChange : Edit.ObjectChanges)
763         Перебор — for (const FTransactorAttributeChange& AttributeChange : PrimChange.FieldChanges)
765           Вызывает ApplyStageMetadataChange( AttributeChange.Field, Direction == EApplicationDirection::Forward ? AttributeChange.NewValue : AttributeChange.OldValue, Stage )
773     Иначе
775       Перебор — for (const FTransactorObjectChange& PrimChange : Edit.ObjectChanges)
777         Объявляет — UE::FSdfPath UEObjectPath = UE::FSdfPath{*Edit.ObjectPath};
778         Объявляет — UE::FSdfPath PrimPath = UEObjectPath.GetAbsoluteRootOrPrimPath();
779         Если (ApplyPrimChange(PrimPath, PrimChange, Stage, Direction))
782           Переходит к следующей итерации — continue;
785         Объявляет — UE::FUsdPrim Prim = Stage.GetPrimAtPath(PrimPath);
786         Если (!Prim)
788           Переходит к следующей итерации — continue;
792         Объявляет — bool bShouldRemove = Direction == EApplicationDirection::Forward ? PrimChange.Flags.bDidRemoveProperty || PrimChange.Flags.bDidRemovePropertyWithOnlyRequiredFields : PrimChange.Flags.bDidAddProperty || PrimChange.Flags.bDidAddPropertyWithOnlyRequiredFields;
798         Объявляет — UE::FSdfChangeBlock ChangeBlock;
800         Если (PrimChange.Flags.bDidChangeAttributeTimeSamples)
802           Перебор — for (const FTransactorAttributeChange& AttributeChange : PrimChange.FieldChanges)
804             Вызывает ApplyAttributeTimeSamples(AttributeChange, UEObjectPath, Prim)
807         Иначе
809           Перебор — for (const FTransactorAttributeChange& FieldChange : PrimChange.FieldChanges)
811             Вызывает ApplyAttributeChange( Prim, UEObjectPath, Edit.ObjectType, FieldChange.Field, FieldChange.AttributeTypeName, bShouldRemove, Direction == EApplicationDirection::Forward ? FieldChange.NewValue : FieldChange.OldValue )
827 Вызывает Stage.SetEditTarget(OldEditTarget)
829 Возвращает PrimsChanged
```

<a id="sym-407276"></a>

## UsdUtils::FUsdTransactorImpl::FUsdTransactorImpl

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 840 · prototype

```
UsdUtils::FUsdTransactorImpl::FUsdTransactorImpl()
```

[Разбор связанной реализации](symbols-0408.md#sym-407288)

<a id="sym-407277"></a>

## UsdUtils::FUsdTransactorImpl::~FUsdTransactorImpl

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 841 · prototype

```
UsdUtils::FUsdTransactorImpl::~FUsdTransactorImpl()
```

[Разбор связанной реализации](symbols-0408.md#sym-407289)

<a id="sym-407278"></a>

## UsdUtils::FUsdTransactorImpl::Update

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 843 · prototype

```
void UsdUtils::FUsdTransactorImpl::Update(FTransactorRecordedEdits && NewEdits)
```

[Разбор связанной реализации](symbols-0408.md#sym-407290)

<a id="sym-407279"></a>

## UsdUtils::FUsdTransactorImpl::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 844 · prototype

```
void UsdUtils::FUsdTransactorImpl::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0408.md#sym-407291)

<a id="sym-407280"></a>

## UsdUtils::FUsdTransactorImpl::PreEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 845 · prototype

```
void UsdUtils::FUsdTransactorImpl::PreEditUndo(AUsdStageActor * StageActor)
```

[Разбор связанной реализации](symbols-0408.md#sym-407292)

<a id="sym-407281"></a>

## UsdUtils::FUsdTransactorImpl::PostEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 846 · prototype

```
void UsdUtils::FUsdTransactorImpl::PostEditUndo(AUsdStageActor * StageActor)
```

[Разбор связанной реализации](symbols-0408.md#sym-407293)

<a id="sym-407282"></a>

## UsdUtils::FUsdTransactorImpl::IsTransactionUndoing

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 851 · prototype

```
bool UsdUtils::FUsdTransactorImpl::IsTransactionUndoing()
```

[Разбор связанной реализации](symbols-0408.md#sym-407294)

Комментарий исходника

```
Returns whether the transaction buffer is currently in the middle of an Undo operation.
WARNING: This approach is only accurate if we're checking from within PreEditUndo/PostEditUndo/PostTransacted/Serialize (which we always do
in this file)
```

<a id="sym-407283"></a>

## UsdUtils::FUsdTransactorImpl::IsTransactionRedoing

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 857 · prototype

```
bool UsdUtils::FUsdTransactorImpl::IsTransactionRedoing()
```

[Разбор связанной реализации](symbols-0408.md#sym-407295)

Комментарий исходника

```
Returns whether the transaction buffer is currently in the middle of a Redo operation. Returns false when we're applying
a ConcertSync transaction, even though concert sync sort of works by applying transactions via Redo
WARNING: This approach is only accurate if we're checking from within PreEditUndo/PostEditUndo/PostTransacted/Serialize (which we always do
in this file)
```

<a id="sym-407284"></a>

## UsdUtils::FUsdTransactorImpl::IsApplyingConcertSyncTransaction

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 860 · function

```
bool UsdUtils::FUsdTransactorImpl::IsApplyingConcertSyncTransaction()
```

AST · строки 860–863

```
862 Возвращает bApplyingConcertSync
```

<a id="sym-407285"></a>

## UsdUtils::FUsdTransactorImpl::HandleTransactionStateChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 867 · prototype

```
void UsdUtils::FUsdTransactorImpl::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

[Разбор связанной реализации](symbols-0408.md#sym-407296)

Комментарий исходника

```
This is called after *any* undo/redo transaction is finalized, so our LastFinalizedUndoCount is kept updated
```

<a id="sym-407286"></a>

## UsdUtils::FUsdTransactorImpl::HandleBeforeOnRedoUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 871 · prototype

```
void UsdUtils::FUsdTransactorImpl::HandleBeforeOnRedoUndo(const FTransactionContext & TransactionContext)
```

[Разбор связанной реализации](symbols-0408.md#sym-407297)

Комментарий исходника

```
We use this to detect when a ConcertSync transaction is starting, as it has a particular title
```

<a id="sym-407287"></a>

## UsdUtils::FUsdTransactorImpl::HandleOnRedo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 874 · prototype

```
void UsdUtils::FUsdTransactorImpl::HandleOnRedo(const FTransactionContext & TransactionContext,bool bSucceeded)
```

[Разбор связанной реализации](symbols-0408.md#sym-407298)

Комментарий исходника

```
We use this to detect when a ConcertSync transaction has ended, as it has a particular title
```

<a id="sym-407288"></a>

## UsdUtils::FUsdTransactorImpl::FUsdTransactorImpl

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 901 · function

```
UsdUtils::FUsdTransactorImpl::FUsdTransactorImpl()
```

AST · строки 901–914

```
903 Ветка препроцессора — #if WITH_EDITOR
904   Если (GEditor)
906     Если (UTransBuffer* Transactor = Cast<UTransBuffer>(GEditor->Trans))
908       Вызывает Transactor->OnTransactionStateChanged().AddRaw(this, &FUsdTransactorImpl::HandleTransactionStateChanged)
909       Вызывает Transactor->OnBeforeRedoUndo().AddRaw(this, &FUsdTransactorImpl::HandleBeforeOnRedoUndo)
910       Вызывает Transactor->OnRedo().AddRaw(this, &FUsdTransactorImpl::HandleOnRedo)
```

<a id="sym-407289"></a>

## UsdUtils::FUsdTransactorImpl::~FUsdTransactorImpl

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 916 · function

```
UsdUtils::FUsdTransactorImpl::~FUsdTransactorImpl()
```

AST · строки 916–929

```
918 Ветка препроцессора — #if WITH_EDITOR
919   Если (GEditor)
921     Если (UTransBuffer* Transactor = Cast<UTransBuffer>(GEditor->Trans))
923       Вызывает Transactor->OnTransactionStateChanged().RemoveAll(this)
924       Вызывает Transactor->OnBeforeRedoUndo().RemoveAll(this)
925       Вызывает Transactor->OnRedo().RemoveAll(this)
```

<a id="sym-407290"></a>

## UsdUtils::FUsdTransactorImpl::Update

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 931 · function

```
void UsdUtils::FUsdTransactorImpl::Update(FTransactorRecordedEdits && NewEdits)
```

AST · строки 931–947

```
933 Если (!GUndo)
935   Завершает вызов без значения
939 Объявляет — FTransactionContext Context = GUndo->GetContext();
940 Если (Context.TransactionId != LastTransactionId)
942   Записывает в LastTransactionId значение Context.TransactionId
943   Вызывает Values.Reset()
946 Вызывает Values.Add(NewEdits)
```

<a id="sym-407291"></a>

## UsdUtils::FUsdTransactorImpl::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 949 · function

```
void UsdUtils::FUsdTransactorImpl::Serialize(FArchive & Ar)
```

AST · строки 949–965

```
951 Операция — Ar << Values
956 Если (Ar.IsTransacting() && Ar.IsLoading() && IsTransactionUndoing() && ReceivedValuesBeforeUndo.IsSet())
958   Объявляет — TOptional<FTransactorEditStorage> Dummy = {};
959   Операция — Ar << Dummy
961 Иначе
963   Операция — Ar << ReceivedValuesBeforeUndo
```

<a id="sym-407292"></a>

## UsdUtils::FUsdTransactorImpl::PreEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 967 · function

```
void UsdUtils::FUsdTransactorImpl::PreEditUndo(AUsdStageActor * StageActor)
```

AST · строки 967–1013

```
969 Если (!StageActor)
971   Завершает вызов без значения
974 Если (IsTransactionUndoing())
979   Объявляет — FScopedBlockNotices BlockNotices(StageActor->GetUsdListener());
981   Объявляет — UsdUtils::FCaseSensitiveStringSet PrimsChanged = UsdUtils::ApplyFieldMapToStage( // Values, UsdUtils::EApplicationDirection::Reverse, StageActor );
988   Вызывает StageActor->RebuildInfoCacheFromStoredChanges()
990   Если (PrimsChanged.Num() > 0)
992     Перебор — for (const FString& Prim : PrimsChanged)
994       Вызывает StageActor->OnPrimChanged.Broadcast(Prim, false)
999   Записывает в ReceivedValuesBeforeUndo значение Values
1001 Иначе
1003   Вызывает ReceivedValuesBeforeUndo.Reset()
1006   Если (IsApplyingConcertSyncTransaction())
1010     Записывает в StoredValues значение Values
```

<a id="sym-407293"></a>

## UsdUtils::FUsdTransactorImpl::PostEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1015 · function

```
void UsdUtils::FUsdTransactorImpl::PostEditUndo(AUsdStageActor * StageActor)
```

AST · строки 1015–1073

```
1017 Объявляет — const bool bIsRedoing = IsTransactionRedoing();
1018 Объявляет — const bool bIsApplyingConcertSync = IsApplyingConcertSyncTransaction();
1020 Если (StageActor && (bIsRedoing || bIsApplyingConcertSync))
1026   Объявляет — TOptional<FScopedBlockNotices> BlockNotices;
1027   Если (bIsRedoing)
1029     Вызывает BlockNotices.Emplace(StageActor->GetUsdListener())
1032   Объявляет — UE::FUsdStage& Stage = StageActor->GetOrOpenUsdStage();
1034   Объявляет — UsdUtils::FCaseSensitiveStringSet PrimsChanged;
1035   Если (bIsApplyingConcertSync && ReceivedValuesBeforeUndo.IsSet())
1039     Записывает в PrimsChanged значение UsdUtils::ApplyFieldMapToStage( ReceivedValuesBeforeUndo.GetValue(), UsdUtils::EApplicationDirection::Reverse, StageActor )
1045   Иначе
1048     Записывает в PrimsChanged значение UsdUtils::ApplyFieldMapToStage(Values, UsdUtils::EApplicationDirection::Forward, StageActor)
1051     Вызывает StageActor->RebuildInfoCacheFromStoredChanges()
1056   Вызывает ReceivedValuesBeforeUndo.Reset()
1058   Если (PrimsChanged.Num() > 0)
1060     Перебор — for (const FString& Prim : PrimsChanged)
1062       Вызывает StageActor->OnPrimChanged.Broadcast(Prim, false)
1067 Если (bIsApplyingConcertSync)
1071   Записывает в Values значение StoredValues
```

<a id="sym-407294"></a>

## UsdUtils::FUsdTransactorImpl::IsTransactionUndoing

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1075 · function

```
bool UsdUtils::FUsdTransactorImpl::IsTransactionUndoing()
```

AST · строки 1075–1089

```
1077 Ветка препроцессора — #if WITH_EDITOR
1078   Если (UTransBuffer* Transactor = Cast<UTransBuffer>(GEditor->Trans))
1081     Если (GIsTransacting && Transactor->UndoCount > LastFinalizedUndoCount)
1083       Возвращает true
1088 Возвращает false
```

<a id="sym-407295"></a>

## UsdUtils::FUsdTransactorImpl::IsTransactionRedoing

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1091 · function

```
bool UsdUtils::FUsdTransactorImpl::IsTransactionRedoing()
```

AST · строки 1091–1105

```
1093 Ветка препроцессора — #if WITH_EDITOR
1094   Если (UTransBuffer* Transactor = Cast<UTransBuffer>(GEditor->Trans))
1097     Если (GIsTransacting && Transactor->UndoCount < LastFinalizedUndoCount)
1099       Возвращает true
1104 Возвращает false
```

<a id="sym-407296"></a>

## UsdUtils::FUsdTransactorImpl::HandleTransactionStateChanged

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1107 · function

```
void UsdUtils::FUsdTransactorImpl::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

AST · строки 1107–1125

```
1112 Ветка препроцессора — #if WITH_EDITOR
1113   Если (InTransactionState == ETransactionStateEventType::UndoRedoFinalized || InTransactionState == ETransactionStateEventType::TransactionFinalized)
1116     Если (UTransBuffer* Transactor = Cast<UTransBuffer>(GEditor->Trans))
1121       Записывает в LastFinalizedUndoCount значение Transactor->UndoCount
```

<a id="sym-407297"></a>

## UsdUtils::FUsdTransactorImpl::HandleBeforeOnRedoUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1130 · function

```
void UsdUtils::FUsdTransactorImpl::HandleBeforeOnRedoUndo(const FTransactionContext & TransactionContext)
```

AST · строки 1130–1136

```
1132 Если (TransactionContext.Title.EqualTo(ConcertSyncTransactionTitle))
1134   Записывает в bApplyingConcertSync значение true
```

<a id="sym-407298"></a>

## UsdUtils::FUsdTransactorImpl::HandleOnRedo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1138 · function

```
void UsdUtils::FUsdTransactorImpl::HandleOnRedo(const FTransactionContext & TransactionContext,bool bSucceeded)
```

AST · строки 1138–1144

```
1140 Если (bApplyingConcertSync && TransactionContext.Title.EqualTo(ConcertSyncTransactionTitle))
1142   Записывает в bApplyingConcertSync значение false
```

<a id="sym-407299"></a>

## UUsdTransactor::UUsdTransactor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1148 · function

```
UUsdTransactor::UUsdTransactor(FVTableHelper & Helper)
```

AST · строки 1148–1151

```
1149 Инициализирует — : Super(Helper)
1150 Пустое тело функции.
```

<a id="sym-407300"></a>

## UUsdTransactor::UUsdTransactor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1152 · function

```
UUsdTransactor::UUsdTransactor()
```

AST · строки 1152–1157

```
1154 Ветка препроцессора — #if USE_USD_SDK
1155   Записывает в Impl значение MakeUnique<UsdUtils::FUsdTransactorImpl>()
```

<a id="sym-407301"></a>

## UUsdTransactor::~UUsdTransactor

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1158 · prototype

```
UUsdTransactor::~UUsdTransactor()
```

Явное объявление · строки 1158–1158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-407302"></a>

## UUsdTransactor::Initialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1160 · function

```
void UUsdTransactor::Initialize(AUsdStageActor * InStageActor)
```

Выполняет присваивание StageActor из InStageActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1160–1163

```
1162 Записывает в StageActor значение InStageActor
```

<a id="sym-407303"></a>

## UUsdTransactor::Update

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1165 · function

```
void UUsdTransactor::Update(const UsdUtils::FObjectChangesByPath & NewInfoChanges,const UsdUtils::FObjectChangesByPath & NewResyncChanges)
```

AST · строки 1165–1202

```
1167 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUsdTransactor::Update)
1171 Если (Impl.IsValid() && (Impl->IsTransactionUndoing() || Impl->IsTransactionRedoing() || Impl->IsApplyingConcertSyncTransaction()))
1173   Завершает вызов без значения
1178 Объявляет — AUsdStageActor* StageActorPtr = StageActor.Get();
1179 Если (!StageActorPtr || StageActorPtr->IsActorBeingDestroyed())
1181   Завершает вызов без значения
1184 Вызывает Modify()
1186 Объявляет — const UE::FUsdStage& Stage = StageActorPtr->GetOrOpenUsdStage();
1187 Если (!Stage)
1189   Завершает вызов без значения
1192 Объявляет — const UE::FSdfLayer& EditTarget = Stage.GetEditTarget();
1194 Объявляет — UsdUtils::FTransactorRecordedEdits NewEdits;
1195 Записывает в NewEdits.EditTargetIdentifier значение EditTarget.GetIdentifier()
1196 Записывает в NewEdits.IsolatedLayerIdentifier значение StageActorPtr->GetIsolatedRootLayer()
1198 Вызывает UsdUtils::ConvertFieldValueMap(NewInfoChanges, Stage, NewEdits)
1199 Вызывает UsdUtils::ConvertFieldValueMap(NewResyncChanges, Stage, NewEdits)
1201 Вызывает Impl->Update(MoveTemp(NewEdits))
```

<a id="sym-407304"></a>

## UUsdTransactor::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1204 · function

```
void UUsdTransactor::Serialize(FArchive & Ar)
```

AST · строки 1204–1212

```
1206 Вызывает Super::Serialize(Ar)
1208 Если (Impl.IsValid())
1210   Вызывает Impl->Serialize(Ar)
```

<a id="sym-407305"></a>

## UUsdTransactor::PreEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1216 · function

```
void UUsdTransactor::PreEditUndo()
```

AST · строки 1216–1224

```
1218 Если (Impl.IsValid())
1220   Вызывает Impl->PreEditUndo(StageActor.Get())
1223 Вызывает Super::PreEditUndo()
```

<a id="sym-407306"></a>

## UUsdTransactor::PostEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Private/USDTransactor.cpp, строка 1226 · function

```
void UUsdTransactor::PostEditUndo()
```

AST · строки 1226–1234

```
1228 Если (Impl.IsValid())
1230   Вызывает Impl->PostEditUndo(StageActor.Get())
1233 Вызывает Super::PostEditUndo()
```

<a id="sym-407307"></a>

## UUsdDynamicBindingResolverLibrary::ResolveWithStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDDynamicBindingResolverLibrary.h, строка 36 · prototype

```
UE_API FMovieSceneDynamicBindingResolveResult UUsdDynamicBindingResolverLibrary::ResolveWithStageActor(UObject * WorldContextObject,const FMovieSceneDynamicBindingResolveParams & Params,const FString & StageActorIDNameFilter,const FString & RootLayerFilter,const FString & PrimPath)
```

[Разбор связанной реализации](symbols-0407.md#sym-406834)

Комментарий исходника

```
Resolves a Sequencer Dynamic Binding described on Params, returning the actor or component that the Sequencer
should bind to
@param WorldContextObject - Some UObject that lives in the UWorld that we're talking about
@param Params - The binding to resolve
@param StageActorIDNameFilter - The "ID Name"/FName of a AUsdStageActor to restrict our search for actor and components to. Can be
empty.
@param RootLayerFilter - The root layer file path to restrict our search for actor and components to. This should match what is shown
on the Stage Actor's RootLayer property. Can be empty.
@param PrimPath - The path to the prim that generates the actor or component that this binding should resolve to
(e.g. '/cube')
@return The result struct containing the resolved UObject
```

<a id="sym-407308"></a>

## UUsdInfoCache::UUsdInfoCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDInfoCacheObject.h, строка 29 · prototype

```
UE_API UUsdInfoCache::UUsdInfoCache()
```

[Разбор связанной реализации](symbols-0407.md#sym-406835)

<a id="sym-407309"></a>

## UUsdInfoCache::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDInfoCacheObject.h, строка 32 · prototype

```
UE_API void UUsdInfoCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0407.md#sym-406836)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-407310"></a>

## UUsdInfoCache::GetInner

Plugins/Importers/USDImporter/Source/USDStage/Public/USDInfoCacheObject.h, строка 35 · prototype

```
UE_API FUsdInfoCache & UUsdInfoCache::GetInner()
```

[Разбор связанной реализации](symbols-0407.md#sym-406837)

<a id="sym-407311"></a>

## UUsdInfoCache::GetInner

Plugins/Importers/USDImporter/Source/USDStage/Public/USDInfoCacheObject.h, строка 36 · prototype

```
UE_API const FUsdInfoCache & UUsdInfoCache::GetInner() const
```

[Разбор связанной реализации](symbols-0407.md#sym-406838)

<a id="sym-407312"></a>

## FUsdLevelSequenceHelper::FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 32 · prototype

```
UE_API FUsdLevelSequenceHelper::FUsdLevelSequenceHelper()
```

[Разбор связанной реализации](symbols-0408.md#sym-407027)

<a id="sym-407313"></a>

## FUsdLevelSequenceHelper::~FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 33 · prototype

```
UE_API FUsdLevelSequenceHelper::~FUsdLevelSequenceHelper()
```

[Разбор связанной реализации](symbols-0408.md#sym-407028)

<a id="sym-407314"></a>

## FUsdLevelSequenceHelper::FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 36 · prototype

```
UE_API FUsdLevelSequenceHelper::FUsdLevelSequenceHelper(const FUsdLevelSequenceHelper & Other)
```

[Разбор связанной реализации](symbols-0408.md#sym-407029)

Комментарий исходника

```
Copy semantics are there for convenience only. Copied FUsdLevelSequenceHelper are empty and require a call to Init().
```

<a id="sym-407315"></a>

## FUsdLevelSequenceHelper::operator =

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 37 · prototype

```
UE_API FUsdLevelSequenceHelper & FUsdLevelSequenceHelper::operator =(const FUsdLevelSequenceHelper & Other)
```

[Разбор связанной реализации](symbols-0408.md#sym-407030)

<a id="sym-407316"></a>

## FUsdLevelSequenceHelper::FUsdLevelSequenceHelper

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 39 · prototype

```
UE_API FUsdLevelSequenceHelper::FUsdLevelSequenceHelper(FUsdLevelSequenceHelper && Other)
```

[Разбор связанной реализации](symbols-0408.md#sym-407031)

<a id="sym-407317"></a>

## FUsdLevelSequenceHelper::operator =

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 40 · prototype

```
UE_API FUsdLevelSequenceHelper & FUsdLevelSequenceHelper::operator =(FUsdLevelSequenceHelper && Other)
```

[Разбор связанной реализации](symbols-0408.md#sym-407032)

<a id="sym-407318"></a>

## FUsdLevelSequenceHelper::Init

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 44 · prototype

```
UE_API ULevelSequence * FUsdLevelSequenceHelper::Init(const UE::FUsdStage & UsdStage)
```

[Разбор связанной реализации](symbols-0408.md#sym-407033)

Комментарий исходника

```
Creates the main level sequence and subsequences from the usd stage layers
```

<a id="sym-407319"></a>

## FUsdLevelSequenceHelper::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 47 · prototype

```
UE_API bool FUsdLevelSequenceHelper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0408.md#sym-407034)

Комментарий исходника

```
Allows serialization for transaction support
```

<a id="sym-407320"></a>

## FUsdLevelSequenceHelper::SetPrimLinkCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 49 · prototype

```
UE_API void FUsdLevelSequenceHelper::SetPrimLinkCache(UUsdPrimLinkCache * PrimLinkCache)
```

[Разбор связанной реализации](symbols-0408.md#sym-407036)

<a id="sym-407321"></a>

## FUsdLevelSequenceHelper::SetBBoxCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 53 · prototype

```
UE_API void FUsdLevelSequenceHelper::SetBBoxCache(TSharedPtr<UE::FUsdGeomBBoxCache> InBBoxCache)
```

[Разбор связанной реализации](symbols-0408.md#sym-407037)

Комментарий исходника

```
Sets the BBoxCache to use when importing bound animations for prims. Needed for importing, where we don't have a stage actor to take the
BBoxCache from
```

<a id="sym-407322"></a>

## FUsdLevelSequenceHelper::HasData

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 56 · prototype

```
UE_API bool FUsdLevelSequenceHelper::HasData() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407038)

Комментарий исходника

```
Returns true if we have at least one possessable or a reference to a subsequence
```

<a id="sym-407323"></a>

## FUsdLevelSequenceHelper::OnStageActorRenamed

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 59 · prototype

```
UE_API void FUsdLevelSequenceHelper::OnStageActorRenamed()
```

[Разбор связанной реализации](symbols-0408.md#sym-407035)

Комментарий исходника

```
Call this whenever the stage actor is renamed, to replace the possessable binding with a new one
```

<a id="sym-407324"></a>

## FUsdLevelSequenceHelper::Clear

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 62 · prototype

```
UE_API void FUsdLevelSequenceHelper::Clear()
```

[Разбор связанной реализации](symbols-0408.md#sym-407039)

Комментарий исходника

```
Resets the helper, abandoning all managed LevelSequences
```

<a id="sym-407325"></a>

## FUsdLevelSequenceHelper::BindToUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 65 · prototype

```
UE_API void FUsdLevelSequenceHelper::BindToUsdStageActor(AUsdStageActor * StageActor)
```

[Разбор связанной реализации](symbols-0408.md#sym-407040)

Комментарий исходника

```
Creates the time track for the StageActor. This will also set the root handling mode to the provided actor's, if any
```

<a id="sym-407326"></a>

## FUsdLevelSequenceHelper::UnbindFromUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 66 · prototype

```
UE_API void FUsdLevelSequenceHelper::UnbindFromUsdStageActor()
```

[Разбор связанной реализации](symbols-0408.md#sym-407041)

<a id="sym-407327"></a>

## FUsdLevelSequenceHelper::GetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 73 · prototype

```
UE_API EUsdRootMotionHandling FUsdLevelSequenceHelper::GetRootMotionHandling() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407042)

Комментарий исходника

```
Gets the current root motion handling mode.
We use this to prevent animation that has already been baked into AnimSequences as root joint motion from also
being parsed as LevelSequence tracks.
```

<a id="sym-407328"></a>

## FUsdLevelSequenceHelper::SetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 78 · prototype

```
UE_API void FUsdLevelSequenceHelper::SetRootMotionHandling(EUsdRootMotionHandling NewValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407043)

Комментарий исходника

```
Sets the current root motion handling mode.
```

<a id="sym-407329"></a>

## FUsdLevelSequenceHelper::AddPrim

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 89 · prototype

```
UE_API void FUsdLevelSequenceHelper::AddPrim(UUsdPrimTwin & PrimTwin,bool bForceVisibilityTracks=false,TOptional<bool> HasAnimatedBounds={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407044)

Комментарий исходника

```
Adds the necessary tracks for a given prim to the level sequence.
If bForceVisibilityTracks is true, will add visibility tracks even if this prim
doesn't actually have timeSamples on its visibility attribute (use this when
a parent does have animated visibility, and we need to "bake" that out to a dedicated
visibility track so that the standalone LevelSequence asset behaves as expected).
We'll check the prim for animated bounds and add bounds tracks, unless bHasAnimatedBounds
already provides whether the prim has animated bounds or not.
```

<a id="sym-407330"></a>

## FUsdLevelSequenceHelper::RemovePrim

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 92 · prototype

```
UE_API void FUsdLevelSequenceHelper::RemovePrim(const UUsdPrimTwin & PrimTwin)
```

[Разбор связанной реализации](symbols-0408.md#sym-407045)

Комментарий исходника

```
Removes any track associated with this prim
```

<a id="sym-407331"></a>

## FUsdLevelSequenceHelper::UpdateControlRigTracks

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 94 · prototype

```
UE_API void FUsdLevelSequenceHelper::UpdateControlRigTracks(UUsdPrimTwin & PrimTwin)
```

[Разбор связанной реализации](symbols-0408.md#sym-407046)

<a id="sym-407332"></a>

## FUsdLevelSequenceHelper::StartMonitoringChanges

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 97 · prototype

```
UE_API void FUsdLevelSequenceHelper::StartMonitoringChanges()
```

[Разбор связанной реализации](symbols-0408.md#sym-407047)

Комментарий исходника

```
Blocks updating the level sequences & tracks from object changes.
```

<a id="sym-407333"></a>

## FUsdLevelSequenceHelper::StopMonitoringChanges

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 98 · prototype

```
UE_API void FUsdLevelSequenceHelper::StopMonitoringChanges()
```

[Разбор связанной реализации](symbols-0408.md#sym-407048)

<a id="sym-407334"></a>

## FUsdLevelSequenceHelper::BlockMonitoringChangesForThisTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 99 · prototype

```
UE_API void FUsdLevelSequenceHelper::BlockMonitoringChangesForThisTransaction()
```

[Разбор связанной реализации](symbols-0408.md#sym-407049)

<a id="sym-407335"></a>

## FUsdLevelSequenceHelper::GetMainLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 101 · prototype

```
UE_API ULevelSequence * FUsdLevelSequenceHelper::GetMainLevelSequence() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407050)

<a id="sym-407336"></a>

## FUsdLevelSequenceHelper::GetSubSequences

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 102 · prototype

```
UE_API TArray<ULevelSequence * > FUsdLevelSequenceHelper::GetSubSequences() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407051)

<a id="sym-407337"></a>

## FUsdLevelSequenceHelper::DECLARE_EVENT_OneParam

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 104 · prototype

```
FUsdLevelSequenceHelper::DECLARE_EVENT_OneParam(FUsdLevelSequenceHelper,FOnSkelAnimationBaked,const FString &)
```

Явное объявление · строки 104–104

```
Объявляет событие. Аргументы объявления — (FUsdLevelSequenceHelper,FOnSkelAnimationBaked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-407338"></a>

## FUsdLevelSequenceHelper::GetOnSkelAnimationBaked

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 105 · prototype

```
UE_API FOnSkelAnimationBaked & FUsdLevelSequenceHelper::GetOnSkelAnimationBaked()
```

[Разбор связанной реализации](symbols-0408.md#sym-407052)

<a id="sym-407339"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 115 · prototype

```
UE_API FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction(FUsdLevelSequenceHelper & InHelper)
```

[Разбор связанной реализации](symbols-0408.md#sym-407053)

<a id="sym-407340"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 116 · prototype

```
UE_API FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction(FUsdLevelSequenceHelperImpl & InHelperImpl)
```

[Разбор связанной реализации](symbols-0408.md#sym-407054)

<a id="sym-407341"></a>

## FScopedBlockMonitoringChangesForTransaction::~FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 117 · prototype

```
UE_API FScopedBlockMonitoringChangesForTransaction::~FScopedBlockMonitoringChangesForTransaction()
```

[Разбор связанной реализации](symbols-0408.md#sym-407055)

<a id="sym-407342"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 119 · prototype

```
FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction()
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-407343"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 120 · prototype

```
FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction(const FScopedBlockMonitoringChangesForTransaction &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-407344"></a>

## FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 121 · prototype

```
FScopedBlockMonitoringChangesForTransaction::FScopedBlockMonitoringChangesForTransaction(FScopedBlockMonitoringChangesForTransaction &&)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-407345"></a>

## FScopedBlockMonitoringChangesForTransaction::operator =

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 122 · prototype

```
FScopedBlockMonitoringChangesForTransaction & FScopedBlockMonitoringChangesForTransaction::operator =(const FScopedBlockMonitoringChangesForTransaction &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-407346"></a>

## FScopedBlockMonitoringChangesForTransaction::operator =

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLevelSequenceHelper.h, строка 123 · prototype

```
FScopedBlockMonitoringChangesForTransaction & FScopedBlockMonitoringChangesForTransaction::operator =(FScopedBlockMonitoringChangesForTransaction &&)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-407347"></a>

## GetTypeHash

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 28 · function

```
uint32 GetTypeHash(const FUsdPrimLocatorFragment & A)
```

AST · строки 28–31

```
30 Возвращает GetTypeHash(A.PrimPath) ^ GetTypeHash(A.bPreferComponent)
```

<a id="sym-407348"></a>

## operator ==

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 33 · function

```
bool operator ==(const FUsdPrimLocatorFragment & A,const FUsdPrimLocatorFragment & B)
```

AST · строки 33–36

```
35 Возвращает A.bPreferComponent == B.bPreferComponent && A.PrimPath == B.PrimPath
```

<a id="sym-407349"></a>

## FUsdPrimLocatorFragment::Resolve

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 38 · prototype

```
UE::UniversalObjectLocator::FResolveResult FUsdPrimLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407080)

<a id="sym-407350"></a>

## FUsdPrimLocatorFragment::Initialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 39 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FUsdPrimLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0408.md#sym-407083)

<a id="sym-407351"></a>

## FUsdPrimLocatorFragment::ToString

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 41 · prototype

```
void FUsdPrimLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407081)

<a id="sym-407352"></a>

## FUsdPrimLocatorFragment::TryParseString

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 42 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FUsdPrimLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-0408.md#sym-407082)

<a id="sym-407353"></a>

## FUsdPrimLocatorFragment::ComputePriority

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 44 · prototype

```
uint32 FUsdPrimLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-0408.md#sym-407084)

<a id="sym-407354"></a>

## FUsdPrimLocatorFragment::GetAttachParentStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 46 · prototype

```
const AUsdStageActor * FUsdPrimLocatorFragment::GetAttachParentStageActor(const UObject * Object)
```

[Разбор связанной реализации](symbols-0408.md#sym-407085)

<a id="sym-407355"></a>

## FUsdPrimLocatorFragment::GetAttachParentStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDLocatorFragments.h, строка 47 · prototype

```
AUsdStageActor * FUsdPrimLocatorFragment::GetAttachParentStageActor(UObject * Object)
```

[Разбор связанной реализации](symbols-0408.md#sym-407086)

<a id="sym-407356"></a>

## UUsdPrimLinkCache::UUsdPrimLinkCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimLinkCacheObject.h, строка 29 · prototype

```
UE_API UUsdPrimLinkCache::UUsdPrimLinkCache()
```

[Разбор связанной реализации](symbols-0408.md#sym-407087)

<a id="sym-407357"></a>

## UUsdPrimLinkCache::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimLinkCacheObject.h, строка 32 · prototype

```
UE_API void UUsdPrimLinkCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0408.md#sym-407088)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-407358"></a>

## UUsdPrimLinkCache::GetInner

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimLinkCacheObject.h, строка 35 · prototype

```
UE_API FUsdPrimLinkCache & UUsdPrimLinkCache::GetInner()
```

[Разбор связанной реализации](symbols-0408.md#sym-407089)

<a id="sym-407359"></a>

## UUsdPrimLinkCache::GetInner

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimLinkCacheObject.h, строка 36 · prototype

```
UE_API const FUsdPrimLinkCache & UUsdPrimLinkCache::GetInner() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407090)

<a id="sym-407360"></a>

## UUsdPrimTwin::AddChild

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 19 · prototype

```
UUsdPrimTwin & UUsdPrimTwin::AddChild(const FString & InPrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407091)

<a id="sym-407361"></a>

## UUsdPrimTwin::RemoveChild

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 20 · prototype

```
void UUsdPrimTwin::RemoveChild(const TCHAR * InPrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407092)

<a id="sym-407362"></a>

## UUsdPrimTwin::GetChildren

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 21 · function

```
const TMap<FString,TObjectPtr<UUsdPrimTwin>> & UUsdPrimTwin::GetChildren() const
```

Границы Ctags · строки 21–24

```
23 Возвращает Children
```

<a id="sym-407363"></a>

## UUsdPrimTwin::GetParent

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 26 · function

```
UUsdPrimTwin * UUsdPrimTwin::GetParent() const
```

Возвращает результат Parent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Parent.Get()
```

<a id="sym-407364"></a>

## UUsdPrimTwin::Clear

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 31 · prototype

```
void UUsdPrimTwin::Clear()
```

[Разбор связанной реализации](symbols-0408.md#sym-407093)

<a id="sym-407365"></a>

## UUsdPrimTwin::Iterate

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 33 · function

```
void UUsdPrimTwin::Iterate(TFunction<void (UUsdPrimTwin &)> Func,bool bRecursive)
```

AST · строки 33–49

```
35 Цикл — for (TMap<FString, TObjectPtr<UUsdPrimTwin>>::TIterator It = Children.CreateIterator(); It; ++It)
39   Если (UUsdPrimTwin* Child = It->Value)
41     Вызывает Func(*Child)
43     Если (bRecursive)
45       Вызывает Child->Iterate(Func, bRecursive)
```

<a id="sym-407366"></a>

## UUsdPrimTwin::Find

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 51 · prototype

```
UUsdPrimTwin * UUsdPrimTwin::Find(const FString & InPrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407094)

<a id="sym-407367"></a>

## UUsdPrimTwin::Find

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 52 · prototype

```
UUsdPrimTwin * UUsdPrimTwin::Find(const USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407095)

<a id="sym-407368"></a>

## UUsdPrimTwin::GetSceneComponent

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 54 · prototype

```
USceneComponent * UUsdPrimTwin::GetSceneComponent() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407096)

<a id="sym-407369"></a>

## UUsdPrimTwin::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 57 · prototype

```
void UUsdPrimTwin::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0408.md#sym-407097)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-407370"></a>

## UUsdPrimTwin::DECLARE_EVENT_OneParam

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 60 · prototype

```
UUsdPrimTwin::DECLARE_EVENT_OneParam(UUsdPrimTwin,FOnUsdPrimTwinDestroyed,const UUsdPrimTwin &)
```

Явное объявление · строки 60–60

```
Объявляет событие. Аргументы объявления — (UUsdPrimTwin,FOnUsdPrimTwinDestroyed,const UUsdPrimTwin &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-407371"></a>

## UUsdPrimTwin::GetChildrenPropertyName

Plugins/Importers/USDImporter/Source/USDStage/Public/USDPrimTwin.h, строка 64 · function

```
const FName UUsdPrimTwin::GetChildrenPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UUsdPrimTwin, Children. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает GET_MEMBER_NAME_CHECKED(UUsdPrimTwin, Children)
```

<a id="sym-407372"></a>

## AUsdStageActor::DECLARE_EVENT_OneParam

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 177 · prototype

```
AUsdStageActor::DECLARE_EVENT_OneParam(AUsdStageActor,FOnActorLoaded,AUsdStageActor *)
```

Явное объявление · строки 177–177

```
Объявляет событие. Аргументы объявления — (AUsdStageActor,FOnActorLoaded,AUsdStageActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-407373"></a>

## AUsdStageActor::DECLARE_EVENT

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 180 · prototype

```
AUsdStageActor::DECLARE_EVENT(AUsdStageActor,FOnStageActorEvent)
```

Явное объявление · строки 180–180

```
Объявляет событие. Аргументы объявления — (AUsdStageActor,FOnStageActorEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-407374"></a>

## AUsdStageActor::DECLARE_EVENT_TwoParams

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 187 · prototype

```
AUsdStageActor::DECLARE_EVENT_TwoParams(AUsdStageActor,FOnPrimChanged,const FString &,bool)
```

Явное объявление · строки 187–187

```
Объявляет событие. Аргументы объявления — (AUsdStageActor,FOnPrimChanged,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-407375"></a>

## AUsdStageActor::DECLARE_MULTICAST_DELEGATE

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 190 · prototype

```
AUsdStageActor::DECLARE_MULTICAST_DELEGATE(FOnUsdStageTimeChanged)
```

Явное объявление · строки 190–190

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUsdStageTimeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-407376"></a>

## AUsdStageActor::DECLARE_EVENT_OneParam

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 193 · prototype

```
AUsdStageActor::DECLARE_EVENT_OneParam(AUsdStageActor,FOnOpenStageEditorClicked,AUsdStageActor *)
```

Явное объявление · строки 193–193

```
Объявляет событие. Аргументы объявления — (AUsdStageActor,FOnOpenStageEditorClicked,AUsdStageActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-407377"></a>

## AUsdStageActor::SetRootLayer

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 198 · prototype

```
void AUsdStageActor::SetRootLayer(const FString & RootFilePath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407148)

<a id="sym-407378"></a>

## AUsdStageActor::SetStageState

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 201 · prototype

```
void AUsdStageActor::SetStageState(EUsdStageState NewStageState)
```

[Разбор связанной реализации](symbols-0408.md#sym-407149)

<a id="sym-407379"></a>

## AUsdStageActor::SetAssetCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 206 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AUsdStageActor::SetAssetCache(UUsdAssetCache2 * NewCache)
```

[Разбор связанной реализации](symbols-0408.md#sym-407150)

<a id="sym-407380"></a>

## AUsdStageActor::SetUsdAssetCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 210 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AUsdStageActor::SetUsdAssetCache(UUsdAssetCache3 * NewCache)
```

[Разбор связанной реализации](symbols-0408.md#sym-407151)

<a id="sym-407381"></a>

## AUsdStageActor::SetInitialLoadSet

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 213 · prototype

```
void AUsdStageActor::SetInitialLoadSet(EUsdInitialLoadSet NewLoadSet)
```

[Разбор связанной реализации](symbols-0408.md#sym-407152)

<a id="sym-407382"></a>

## AUsdStageActor::SetInterpolationType

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 216 · prototype

```
void AUsdStageActor::SetInterpolationType(EUsdInterpolationType NewType)
```

[Разбор связанной реализации](symbols-0408.md#sym-407153)

<a id="sym-407383"></a>

## AUsdStageActor::SetGeometryCacheImport

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 219 · prototype

```
void AUsdStageActor::SetGeometryCacheImport(EGeometryCacheImport ImportOption)
```

[Разбор связанной реализации](symbols-0408.md#sym-407154)

<a id="sym-407384"></a>

## AUsdStageActor::SetUsePrimKindsForCollapsing

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 222 · prototype

```
void AUsdStageActor::SetUsePrimKindsForCollapsing(bool bUse)
```

[Разбор связанной реализации](symbols-0408.md#sym-407155)

<a id="sym-407385"></a>

## AUsdStageActor::SetKindsToCollapse

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 225 · prototype

```
void AUsdStageActor::SetKindsToCollapse(int32 NewKindsToCollapse)
```

[Разбор связанной реализации](symbols-0408.md#sym-407156)

<a id="sym-407386"></a>

## AUsdStageActor::SetMergeIdenticalMaterialSlots

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 228 · prototype

```
void AUsdStageActor::SetMergeIdenticalMaterialSlots(bool bMerge)
```

[Разбор связанной реализации](symbols-0408.md#sym-407157)

<a id="sym-407387"></a>

## AUsdStageActor::SetShareAssetsForIdenticalPrims

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 231 · prototype

```
void AUsdStageActor::SetShareAssetsForIdenticalPrims(bool bShare)
```

[Разбор связанной реализации](symbols-0408.md#sym-407158)

<a id="sym-407388"></a>

## AUsdStageActor::SetReuseIdenticalAssets

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 235 · prototype

```
void AUsdStageActor::SetReuseIdenticalAssets(bool bReuse)
```

[Разбор связанной реализации](symbols-0408.md#sym-407159)

<a id="sym-407389"></a>

## AUsdStageActor::SetCollapseTopLevelPointInstancers

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 239 · prototype

```
void AUsdStageActor::SetCollapseTopLevelPointInstancers(bool bCollapse)
```

[Разбор связанной реализации](symbols-0408.md#sym-407160)

<a id="sym-407390"></a>

## AUsdStageActor::SetPurposesToLoad

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 242 · prototype

```
void AUsdStageActor::SetPurposesToLoad(int32 NewPurposesToLoad)
```

[Разбор связанной реализации](symbols-0408.md#sym-407161)

<a id="sym-407391"></a>

## AUsdStageActor::SetNaniteTriangleThreshold

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 245 · prototype

```
void AUsdStageActor::SetNaniteTriangleThreshold(int32 NewNaniteTriangleThreshold)
```

[Разбор связанной реализации](symbols-0408.md#sym-407162)

<a id="sym-407392"></a>

## AUsdStageActor::SetRenderContext

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 248 · prototype

```
void AUsdStageActor::SetRenderContext(const FName & NewRenderContext)
```

[Разбор связанной реализации](symbols-0408.md#sym-407163)

<a id="sym-407393"></a>

## AUsdStageActor::SetMaterialPurpose

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 251 · prototype

```
void AUsdStageActor::SetMaterialPurpose(const FName & NewMaterialPurpose)
```

[Разбор связанной реализации](symbols-0408.md#sym-407164)

<a id="sym-407394"></a>

## AUsdStageActor::SetRootMotionHandling

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 254 · prototype

```
void AUsdStageActor::SetRootMotionHandling(EUsdRootMotionHandling NewHandlingStrategy)
```

[Разбор связанной реализации](symbols-0408.md#sym-407165)

<a id="sym-407395"></a>

## AUsdStageActor::SetFallbackCollisionType

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 257 · prototype

```
void AUsdStageActor::SetFallbackCollisionType(EUsdCollisionType NewCollisionType)
```

[Разбор связанной реализации](symbols-0408.md#sym-407166)

<a id="sym-407396"></a>

## AUsdStageActor::SetSubdivisionLevel

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 260 · prototype

```
void AUsdStageActor::SetSubdivisionLevel(int32 NewLevel)
```

[Разбор связанной реализации](symbols-0408.md#sym-407167)

<a id="sym-407397"></a>

## AUsdStageActor::SetCollectMetadata

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 263 · prototype

```
void AUsdStageActor::SetCollectMetadata(bool bNewCollectValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407168)

<a id="sym-407398"></a>

## AUsdStageActor::SetCollectFromEntireSubtrees

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 266 · prototype

```
void AUsdStageActor::SetCollectFromEntireSubtrees(bool bNewCollectValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407169)

<a id="sym-407399"></a>

## AUsdStageActor::SetCollectOnComponents

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 269 · prototype

```
void AUsdStageActor::SetCollectOnComponents(bool bNewCollectValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407170)

<a id="sym-407400"></a>

## AUsdStageActor::SetBlockedPrefixFilters

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 272 · prototype

```
void AUsdStageActor::SetBlockedPrefixFilters(const TArray<FString> & NewFilters)
```

[Разбор связанной реализации](symbols-0408.md#sym-407171)

<a id="sym-407401"></a>

## AUsdStageActor::SetInvertFilters

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 275 · prototype

```
void AUsdStageActor::SetInvertFilters(bool bNewInvertValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407172)

<a id="sym-407402"></a>

## AUsdStageActor::GetTime

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 278 · prototype

```
float AUsdStageActor::GetTime() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407173)

<a id="sym-407403"></a>

## AUsdStageActor::SetTime

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 281 · prototype

```
void AUsdStageActor::SetTime(float InTime)
```

[Разбор связанной реализации](symbols-0408.md#sym-407174)

<a id="sym-407404"></a>

## AUsdStageActor::GetLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 284 · prototype

```
ULevelSequence * AUsdStageActor::GetLevelSequence() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407175)

<a id="sym-407405"></a>

## AUsdStageActor::GetGeneratedComponent

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 295 · prototype

```
USceneComponent * AUsdStageActor::GetGeneratedComponent(const FString & PrimPath) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407176)

Комментарий исходника

```
Gets the transient component that was generated for a prim with a given prim path.
Warning: The lifetime of the component is managed by the AUsdStageActor, and it may be force-destroyed at any time (e.g. when closing the
stage)
@param PrimPath - Full path to the source prim, e.g. "/root_prim/my_prim"
@return The corresponding spawned component. It may correspond to a parent prim, if the prim at PrimPath was collapsed. Nullptr if path is
invalid.
```

<a id="sym-407406"></a>

## AUsdStageActor::GetGeneratedAssets

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 304 · prototype

```
TArray<UObject * > AUsdStageActor::GetGeneratedAssets(const FString & PrimPath) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407177)

Комментарий исходника

```
Gets the transient assets that were generated for a prim with a given prim path. Likely one asset (e.g. UStaticMesh), but can be multiple
(USkeletalMesh, USkeleton, etc.)
@param PrimPath - Full path to the source prim, e.g. "/root_prim/my_mesh"
@return The corresponding generated assets. May be empty if path is invalid or if that prim led to no generated assets.
```

<a id="sym-407407"></a>

## AUsdStageActor::GetSourcePrimPath

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 313 · prototype

```
FString AUsdStageActor::GetSourcePrimPath(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407178)

Комментарий исходника

```
Gets the path to the prim that was parsed to generate the given `Object`.
@param Object - UObject to query with. Can be one of the transient components generated when a stage was opened, or something like a
UStaticMesh.
@return The path to the source prim, e.g. "/root_prim/some_prim". May be empty in case we couldn't find the source prim.
```

<a id="sym-407408"></a>

## AUsdStageActor::NewStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 317 · prototype

```
void AUsdStageActor::NewStage()
```

[Разбор связанной реализации](symbols-0408.md#sym-407123)

Комментарий исходника

```
Creates a brand new, memory-only USD stage and opens it
```

<a id="sym-407409"></a>

## AUsdStageActor::SetIsolatedRootLayer

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 325 · prototype

```
void AUsdStageActor::SetIsolatedRootLayer(const FString & IsolatedStageRootLayer)
```

[Разбор связанной реализации](symbols-0408.md#sym-407124)

Комментарий исходника

```
If IsolatedStageRootLayer is the identifier of one of the sublayers of the currently opened stage, this will
enter isolated mode by creating a new stage with IsolatedStageRootLayer as its root, and displaying that.
Provide an empty string to leave isolated mode.
```

<a id="sym-407410"></a>

## AUsdStageActor::GetIsolatedRootLayer

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 332 · prototype

```
FString AUsdStageActor::GetIsolatedRootLayer() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407125)

Комментарий исходника

```
Returns the root layer identifier of the currently isolated stage if we're in isolated mode, and the empty
string otherwise.
```

<a id="sym-407411"></a>

## AUsdStageActor::GetOrOpenUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 337 · prototype

```
UE::FUsdStage & AUsdStageActor::GetOrOpenUsdStage()
```

[Разбор связанной реализации](symbols-0408.md#sym-407147)

Комментарий исходника

```
Opens the stage with RootLayer if its not loaded already, and returns the either the isolated stage (if any) or
the base stage
```

<a id="sym-407412"></a>

## AUsdStageActor::GetUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 340 · prototype

```
const UE::FUsdStage & AUsdStageActor::GetUsdStage() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407143)

Комментарий исходника

```
Returns either the isolated stage (if any) or the base stage
```

<a id="sym-407413"></a>

## AUsdStageActor::GetBaseUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 343 · prototype

```
const UE::FUsdStage & AUsdStageActor::GetBaseUsdStage() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407144)

Комментарий исходника

```
Always returns the base stage, regardless of whether we have an isolated stage or not
```

<a id="sym-407414"></a>

## AUsdStageActor::GetIsolatedUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 346 · prototype

```
const UE::FUsdStage & AUsdStageActor::GetIsolatedUsdStage() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407145)

Комментарий исходника

```
Always returns the isolated stage, being an invalid stage in case we're not isolating anything
```

<a id="sym-407415"></a>

## AUsdStageActor::SetUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 348 · prototype

```
void AUsdStageActor::SetUsdStage(const UE::FUsdStage & NewStage)
```

[Разбор связанной реализации](symbols-0408.md#sym-407146)

<a id="sym-407416"></a>

## AUsdStageActor::IsolateLayer

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 354 · prototype

```
void AUsdStageActor::IsolateLayer(const UE::FSdfLayer & Layer,bool bLoadUsdStage=true)
```

[Разбор связанной реализации](symbols-0408.md#sym-407126)

Комментарий исходника

```
Enters isolated mode by creating a new USD Stage using the provided layer as its root.
@param bLoadUsdStage - Whether to load assets, actors and components from the isolated stage
```

<a id="sym-407417"></a>

## AUsdStageActor::RegenerateLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 358 · prototype

```
bool AUsdStageActor::RegenerateLevelSequence()
```

[Разбор связанной реализации](symbols-0408.md#sym-407194)

Комментарий исходника

```
Creates new ULevelSequence assets for the root layer and sublayers.
If we already had a previous LevelSequence opened, we will close its Sequencer and return true
```

<a id="sym-407418"></a>

## AUsdStageActor::RepopulateLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 366 · prototype

```
void AUsdStageActor::RepopulateLevelSequence()
```

[Разбор связанной реализации](symbols-0408.md#sym-407195)

Комментарий исходника

```
Fills in the current LevelSequences with animations for the prims of the opened stage.

Can be called even if our current LevelSequence has already been populated: It will simply refresh the
current LevelSequence, adding/removing tracks and bindings as needed.
```

<a id="sym-407419"></a>

## AUsdStageActor::OpenLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 368 · prototype

```
void AUsdStageActor::OpenLevelSequence()
```

[Разбор связанной реализации](symbols-0408.md#sym-407196)

<a id="sym-407420"></a>

## AUsdStageActor::GetBBoxCache

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 370 · prototype

```
TSharedPtr<UE::FUsdGeomBBoxCache> AUsdStageActor::GetBBoxCache()
```

[Разбор связанной реализации](symbols-0408.md#sym-407197)

<a id="sym-407421"></a>

## AUsdStageActor::GetMaterialToPrimvarToUVIndex

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 371 · prototype

```
TMap<FString,TMap<FString,int32>> AUsdStageActor::GetMaterialToPrimvarToUVIndex()
```

[Разбор связанной реализации](symbols-0408.md#sym-407198)

<a id="sym-407422"></a>

## AUsdStageActor::GetBlendShapeMap

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 372 · prototype

```
const UsdUtils::FBlendShapeMap & AUsdStageActor::GetBlendShapeMap()
```

[Разбор связанной реализации](symbols-0408.md#sym-407199)

<a id="sym-407423"></a>

## AUsdStageActor::GetUsdListener

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 373 · prototype

```
FUsdListener & AUsdStageActor::GetUsdListener()
```

[Разбор связанной реализации](symbols-0408.md#sym-407200)

<a id="sym-407424"></a>

## AUsdStageActor::GetUsdListener

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 374 · prototype

```
const FUsdListener & AUsdStageActor::GetUsdListener() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407201)

<a id="sym-407425"></a>

## AUsdStageActor::StopListeningToUsdNotices

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 377 · prototype

```
void AUsdStageActor::StopListeningToUsdNotices()
```

[Разбор связанной реализации](symbols-0408.md#sym-407134)

Комментарий исходника

```
Control whether we respond to USD notices or not. Mostly used to prevent us from responding to them when we're writing data to the stage
```

<a id="sym-407426"></a>

## AUsdStageActor::ResumeListeningToUsdNotices

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 378 · prototype

```
void AUsdStageActor::ResumeListeningToUsdNotices()
```

[Разбор связанной реализации](symbols-0408.md#sym-407135)

<a id="sym-407427"></a>

## AUsdStageActor::IsListeningToUsdNotices

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 379 · prototype

```
bool AUsdStageActor::IsListeningToUsdNotices() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407136)

<a id="sym-407428"></a>

## AUsdStageActor::StopMonitoringLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 382 · prototype

```
void AUsdStageActor::StopMonitoringLevelSequence()
```

[Разбор связанной реализации](symbols-0408.md#sym-407137)

Комментарий исходника

```
Prevents writing back data to the USD stage whenever our LevelSequences are modified
```

<a id="sym-407429"></a>

## AUsdStageActor::ResumeMonitoringLevelSequence

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 383 · prototype

```
void AUsdStageActor::ResumeMonitoringLevelSequence()
```

[Разбор связанной реализации](symbols-0408.md#sym-407138)

<a id="sym-407430"></a>

## AUsdStageActor::BlockMonitoringLevelSequenceForThisTransaction

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 384 · prototype

```
void AUsdStageActor::BlockMonitoringLevelSequenceForThisTransaction()
```

[Разбор связанной реализации](symbols-0408.md#sym-407139)

<a id="sym-407431"></a>

## AUsdStageActor::PostDuplicate

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 387 · prototype

```
void AUsdStageActor::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0408.md#sym-407208)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-407432"></a>

## AUsdStageActor::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 388 · prototype

```
void AUsdStageActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0408.md#sym-407209)

<a id="sym-407433"></a>

## AUsdStageActor::Destroyed

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 389 · prototype

```
void AUsdStageActor::Destroyed()
```

[Разбор связанной реализации](symbols-0408.md#sym-407210)

<a id="sym-407434"></a>

## AUsdStageActor::PostActorCreated

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 390 · prototype

```
void AUsdStageActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-0408.md#sym-407211)

<a id="sym-407435"></a>

## AUsdStageActor::PostRename

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 391 · prototype

```
void AUsdStageActor::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0408.md#sym-407212)

<a id="sym-407436"></a>

## AUsdStageActor::BeginDestroy

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 392 · prototype

```
void AUsdStageActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0408.md#sym-407213)

<a id="sym-407437"></a>

## AUsdStageActor::PostInitProperties

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 393 · prototype

```
void AUsdStageActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0408.md#sym-407214)

<a id="sym-407438"></a>

## AUsdStageActor::PostEditChangeProperty

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 395 · prototype

```
void AUsdStageActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407202)

<a id="sym-407439"></a>

## AUsdStageActor::PostTransacted

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 396 · prototype

```
void AUsdStageActor::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407203)

<a id="sym-407440"></a>

## AUsdStageActor::PreEditChange

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 397 · prototype

```
void AUsdStageActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0408.md#sym-407205)

<a id="sym-407441"></a>

## AUsdStageActor::PreEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 398 · prototype

```
void AUsdStageActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-0408.md#sym-407206)

<a id="sym-407442"></a>

## AUsdStageActor::Reset

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 403 · prototype

```
void AUsdStageActor::Reset()
```

[Разбор связанной реализации](symbols-0408.md#sym-407133)

Комментарий исходника

```
Begin AActor interface
```

<a id="sym-407443"></a>

## AUsdStageActor::PostRegisterAllComponents

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 404 · prototype

```
void AUsdStageActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0408.md#sym-407215)

<a id="sym-407444"></a>

## AUsdStageActor::UnregisterAllComponents

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 405 · prototype

```
void AUsdStageActor::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-0408.md#sym-407216)

<a id="sym-407445"></a>

## AUsdStageActor::PostUnregisterAllComponents

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 406 · prototype

```
void AUsdStageActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0408.md#sym-407217)

<a id="sym-407446"></a>

## AUsdStageActor::AUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 409 · prototype

```
AUsdStageActor::AUsdStageActor()
```

[Разбор связанной реализации](symbols-0408.md#sym-407120)

<a id="sym-407447"></a>

## AUsdStageActor::UnloadAssets

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 412 · prototype

```
bool AUsdStageActor::UnloadAssets(const UE::FSdfPath & PrimPath,bool bForEntireSubtree)
```

[Разбор связанной реализации](symbols-0408.md#sym-407229)

<a id="sym-407448"></a>

## AUsdStageActor::LoadAsset

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 415 · prototype

```
bool AUsdStageActor::LoadAsset(FUsdSchemaTranslationContext & TranslationContext,const UE::FUsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0408.md#sym-407230)

Комментарий исходника

```
Loads the asset for a single prim
```

<a id="sym-407449"></a>

## AUsdStageActor::LoadAssets

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 418 · prototype

```
bool AUsdStageActor::LoadAssets(FUsdSchemaTranslationContext & TranslationContext,const UE::FUsdPrim & StartPrim)
```

[Разбор связанной реализации](symbols-0408.md#sym-407231)

Комментарий исходника

```
Loads the assets for all prims from StartPrim and its children
```

<a id="sym-407450"></a>

## AUsdStageActor::Refresh

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 420 · prototype

```
void AUsdStageActor::Refresh() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407193)

<a id="sym-407451"></a>

## AUsdStageActor::AnimatePrims

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 421 · prototype

```
void AUsdStageActor::AnimatePrims()
```

[Разбор связанной реализации](symbols-0408.md#sym-407234)

<a id="sym-407452"></a>

## AUsdStageActor::GetRootPrimTwin

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 423 · prototype

```
UUsdPrimTwin * AUsdStageActor::GetRootPrimTwin()
```

[Разбор связанной реализации](symbols-0408.md#sym-407191)

<a id="sym-407453"></a>

## AUsdStageActor::GetRootPrimTwin

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 424 · prototype

```
UUsdPrimTwin * AUsdStageActor::GetRootPrimTwin() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407192)

<a id="sym-407454"></a>

## AUsdStageActor::GetOrCreatePrimTwin

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 425 · prototype

```
UUsdPrimTwin * AUsdStageActor::GetOrCreatePrimTwin(const UE::FSdfPath & UsdPrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407140)

<a id="sym-407455"></a>

## AUsdStageActor::ExpandPrim

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 427 · prototype

```
UUsdPrimTwin * AUsdStageActor::ExpandPrim(const UE::FUsdPrim & Prim,bool bResync,FUsdSchemaTranslationContext & TranslationContext,TOptional<bool> bParentHasAnimatedVisibility={} )
```

[Разбор связанной реализации](symbols-0408.md#sym-407141)

<a id="sym-407456"></a>

## AUsdStageActor::UpdatePrim

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 433 · prototype

```
void AUsdStageActor::UpdatePrim(const UE::FSdfPath & UsdPrimPath,bool bResync,FUsdSchemaTranslationContext & TranslationContext)
```

[Разбор связанной реализации](symbols-0408.md#sym-407142)

<a id="sym-407457"></a>

## AUsdStageActor::OpenUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 435 · prototype

```
void AUsdStageActor::OpenUsdStage()
```

[Разбор связанной реализации](symbols-0408.md#sym-407179)

<a id="sym-407458"></a>

## AUsdStageActor::CloseUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 436 · prototype

```
void AUsdStageActor::CloseUsdStage(bool bUnloadIfNeeded=true)
```

[Разбор связанной реализации](symbols-0408.md#sym-407180)

<a id="sym-407459"></a>

## AUsdStageActor::LoadUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 438 · prototype

```
void AUsdStageActor::LoadUsdStage(bool bOpenIfNeeded=true)
```

[Разбор связанной реализации](symbols-0408.md#sym-407185)

<a id="sym-407460"></a>

## AUsdStageActor::UnloadUsdStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 439 · prototype

```
void AUsdStageActor::UnloadUsdStage()
```

[Разбор связанной реализации](symbols-0408.md#sym-407186)

<a id="sym-407461"></a>

## AUsdStageActor::SetupAssetCacheIfNeeded

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 441 · prototype

```
void AUsdStageActor::SetupAssetCacheIfNeeded()
```

[Разбор связанной реализации](symbols-0408.md#sym-407188)

<a id="sym-407462"></a>

## AUsdStageActor::SetupBBoxCacheIfNeeded

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 442 · prototype

```
void AUsdStageActor::SetupBBoxCacheIfNeeded()
```

[Разбор связанной реализации](symbols-0408.md#sym-407189)

<a id="sym-407463"></a>

## AUsdStageActor::RebuildInfoCacheFromStoredChanges

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 444 · prototype

```
void AUsdStageActor::RebuildInfoCacheFromStoredChanges()
```

[Разбор связанной реализации](symbols-0408.md#sym-407190)

<a id="sym-407464"></a>

## AUsdStageActor::HasAuthorityOverStage

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 446 · prototype

```
bool AUsdStageActor::HasAuthorityOverStage() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407227)

<a id="sym-407465"></a>

## AUsdStageActor::UpdateSpawnedObjectsTransientFlag

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 448 · prototype

```
void AUsdStageActor::UpdateSpawnedObjectsTransientFlag(bool bTransient)
```

[Разбор связанной реализации](symbols-0408.md#sym-407220)

<a id="sym-407466"></a>

## AUsdStageActor::RequestDelayedTransactorReset

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 450 · prototype

```
void AUsdStageActor::RequestDelayedTransactorReset()
```

[Разбор связанной реализации](symbols-0408.md#sym-407222)

<a id="sym-407467"></a>

## AUsdStageActor::OnBeginPIE

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 453 · prototype

```
void AUsdStageActor::OnBeginPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0408.md#sym-407181)

<a id="sym-407468"></a>

## AUsdStageActor::OnPostPIEStarted

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 454 · prototype

```
void AUsdStageActor::OnPostPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0408.md#sym-407182)

<a id="sym-407469"></a>

## AUsdStageActor::OnObjectsReplaced

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 455 · prototype

```
void AUsdStageActor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ObjectReplacementMap)
```

[Разбор связанной реализации](symbols-0408.md#sym-407183)

<a id="sym-407470"></a>

## AUsdStageActor::OnLevelActorDeleted

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 456 · prototype

```
void AUsdStageActor::OnLevelActorDeleted(AActor * DeletedActor)
```

[Разбор связанной реализации](symbols-0408.md#sym-407184)

<a id="sym-407471"></a>

## AUsdStageActor::HandleTransactionStateChanged

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 457 · prototype

```
void AUsdStageActor::HandleTransactionStateChanged(const FTransactionContext & InTransactionContext,const ETransactionStateEventType InTransactionState)
```

[Разбор связанной реализации](symbols-0408.md#sym-407207)

<a id="sym-407472"></a>

## AUsdStageActor::OnPreUsdImport

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 460 · prototype

```
void AUsdStageActor::OnPreUsdImport(FString FilePath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407218)

<a id="sym-407473"></a>

## AUsdStageActor::OnPostUsdImport

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 461 · prototype

```
void AUsdStageActor::OnPostUsdImport(FString FilePath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407219)

<a id="sym-407474"></a>

## AUsdStageActor::OnUsdObjectsChanged

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 462 · prototype

```
void AUsdStageActor::OnUsdObjectsChanged(const UsdUtils::FObjectChangesByPath & InfoChanges,const UsdUtils::FObjectChangesByPath & ResyncChanges)
```

[Разбор связанной реализации](symbols-0408.md#sym-407128)

<a id="sym-407475"></a>

## AUsdStageActor::HandleAccumulatedNotices

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 463 · prototype

```
void AUsdStageActor::HandleAccumulatedNotices()
```

[Разбор связанной реализации](symbols-0408.md#sym-407129)

<a id="sym-407476"></a>

## AUsdStageActor::OnUsdPrimTwinDestroyed

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 464 · prototype

```
void AUsdStageActor::OnUsdPrimTwinDestroyed(const UUsdPrimTwin & UsdPrimTwin)
```

[Разбор связанной реализации](symbols-0408.md#sym-407224)

<a id="sym-407477"></a>

## AUsdStageActor::OnObjectPropertyChanged

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 465 · prototype

```
void AUsdStageActor::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407225)

<a id="sym-407478"></a>

## AUsdStageActor::HandlePropertyChangedEvent

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 466 · prototype

```
void AUsdStageActor::HandlePropertyChangedEvent(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407226)

<a id="sym-407479"></a>

## AUsdStageActor::OnSkelAnimationBaked

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 467 · prototype

```
void AUsdStageActor::OnSkelAnimationBaked(const FString & SkeletonPrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407228)

<a id="sym-407480"></a>

## FScopedBlockNoticeListening::FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 573 · prototype

```
UE_API FScopedBlockNoticeListening::FScopedBlockNoticeListening(AUsdStageActor * InStageActor)
```

[Разбор связанной реализации](symbols-0408.md#sym-407235)

<a id="sym-407481"></a>

## FScopedBlockNoticeListening::~FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 574 · prototype

```
UE_API FScopedBlockNoticeListening::~FScopedBlockNoticeListening()
```

[Разбор связанной реализации](symbols-0408.md#sym-407236)

<a id="sym-407482"></a>

## FScopedBlockNoticeListening::FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 576 · prototype

```
FScopedBlockNoticeListening::FScopedBlockNoticeListening()
```

Явное объявление · строки 576–576

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-407483"></a>

## FScopedBlockNoticeListening::FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 577 · prototype

```
FScopedBlockNoticeListening::FScopedBlockNoticeListening(const FScopedBlockNoticeListening &)
```

Явное объявление · строки 577–577

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-407484"></a>

## FScopedBlockNoticeListening::FScopedBlockNoticeListening

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 578 · prototype

```
FScopedBlockNoticeListening::FScopedBlockNoticeListening(FScopedBlockNoticeListening &&)
```

Явное объявление · строки 578–578

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-407485"></a>

## FScopedBlockNoticeListening::operator =

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 579 · prototype

```
FScopedBlockNoticeListening & FScopedBlockNoticeListening::operator =(const FScopedBlockNoticeListening &)
```

Явное объявление · строки 579–579

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-407486"></a>

## FScopedBlockNoticeListening::operator =

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageActor.h, строка 580 · prototype

```
FScopedBlockNoticeListening & FScopedBlockNoticeListening::operator =(FScopedBlockNoticeListening &&)
```

Явное объявление · строки 580–580

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-407487"></a>

## IUsdStageModule::GetUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageModule.h, строка 16 · prototype

```
AUsdStageActor & IUsdStageModule::GetUsdStageActor(UWorld * World)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-407488"></a>

## IUsdStageModule::FindUsdStageActor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageModule.h, строка 17 · prototype

```
AUsdStageActor * IUsdStageModule::FindUsdStageActor(UWorld * World)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-407489"></a>

## IUsdStageModule::GetExistingSequencers

Plugins/Importers/USDImporter/Source/USDStage/Public/USDStageModule.h, строка 20 · prototype

```
const TArray<TWeakPtr<ISequencer>> & IUsdStageModule::GetExistingSequencers() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-407490"></a>

## UUsdTransactor::UUsdTransactor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 48 · prototype

```
UE_API UUsdTransactor::UUsdTransactor()
```

[Разбор связанной реализации](symbols-0408.md#sym-407300)

Комментарий исходника

```
Boilerplate for Pimpl usage with UObject
```

<a id="sym-407491"></a>

## UUsdTransactor::UUsdTransactor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 49 · prototype

```
UE_API UUsdTransactor::UUsdTransactor(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0408.md#sym-407299)

<a id="sym-407492"></a>

## UUsdTransactor::~UUsdTransactor

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 50 · prototype

```
UE_API UUsdTransactor::~UUsdTransactor()
```

[Разбор связанной реализации](symbols-0408.md#sym-407301)

<a id="sym-407493"></a>

## UUsdTransactor::Initialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 52 · prototype

```
UE_API void UUsdTransactor::Initialize(AUsdStageActor * InStageActor)
```

[Разбор связанной реализации](symbols-0408.md#sym-407302)

<a id="sym-407494"></a>

## UUsdTransactor::Update

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 53 · prototype

```
UE_API void UUsdTransactor::Update(const UsdUtils::FObjectChangesByPath & NewInfoChanges,const UsdUtils::FObjectChangesByPath & NewResyncChanges)
```

[Разбор связанной реализации](symbols-0408.md#sym-407303)

<a id="sym-407495"></a>

## UUsdTransactor::Serialize

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 56 · prototype

```
UE_API void UUsdTransactor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0408.md#sym-407304)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-407496"></a>

## UUsdTransactor::PreEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 58 · prototype

```
UE_API void UUsdTransactor::PreEditUndo()
```

[Разбор связанной реализации](symbols-0408.md#sym-407305)

<a id="sym-407497"></a>

## UUsdTransactor::PostEditUndo

Plugins/Importers/USDImporter/Source/USDStage/Public/USDTransactor.h, строка 59 · prototype

```
UE_API void UUsdTransactor::PostEditUndo()
```

[Разбор связанной реализации](symbols-0408.md#sym-407306)

<a id="sym-407498"></a>

## UE::USDLayersTreeViewImpl::Private::ExportLayerToPath

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 37 · function

```
void UE::USDLayersTreeViewImpl::Private::ExportLayerToPath(const UE::FSdfLayer & LayerToExport,const FString & TargetPath)
```

AST · строки 37–69

```
39 Если (!LayerToExport)
41   Завершает вызов без значения
45 Объявляет — UE::FSdfLayer OutputLayer = UE::FSdfLayer::CreateNew(*TargetPath);
46 Если (!OutputLayer)
48   Вызывает USD_LOG_WARNING(TEXT("Failed to export USD layer to path '%s'"), *TargetPath)
49   Завершает вызов без значения
52 Вызывает OutputLayer.TransferContent(LayerToExport)
55 Вызывает UsdUtils::ConvertAssetRelativePathsToAbsolute(OutputLayer, LayerToExport)
58 Объявляет — FString LayerPath = LayerToExport.GetRealPath();
59 Вызывает FPaths::NormalizeFilename(LayerPath)
60 Объявляет — const TSet<FString> AssetDependencies = OutputLayer.GetCompositionAssetDependencies();
61 Перебор — for (const FString& Ref : AssetDependencies)
63   Объявляет — FString AbsRef = FPaths::ConvertRelativePathToFull(FPaths::GetPath(LayerPath), Ref);
64   Вызывает OutputLayer.UpdateCompositionAssetDependency(*Ref, *AbsRef)
67 Объявляет — bool bForce = true;
68 Вызывает OutputLayer.Save(bForce)
```

<a id="sym-407499"></a>

## UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 71 · function

```
void UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning(FUsdLayerViewModelRef LayerItem)
```

AST · строки 71–176

```
73 Если (!LayerItem->IsValid() || !LayerItem->CanMuteLayer())
75   Завершает вызов без значения
79 Если (!LayerItem->IsLayerDirty())
81   Вызывает LayerItem->ToggleMuteLayer()
82   Завершает вызов без значения
86 Объявляет — const UUsdProjectSettings* Settings = GetDefault<UUsdProjectSettings>();
87 Если (!LayerItem->IsLayerMuted() && Settings && Settings->bShowConfirmationWhenMutingDirtyLayers)
89   Объявляет — static TWeakPtr<SNotificationItem> Notification;
91   Объявляет — FNotificationInfo Toast(LOCTEXT("ConfirmMutingLayer", "Muting dirty layer"));
92   Записывает в Toast.SubText значение FText::Format( LOCTEXT( "ConfirmMutingLayer_Subtext", "Layer '{0}' has unsaved changes that will be lost if muted.\n\nDo you wish to proceed with muting the layer?" ), LayerItem->GetDisplayName() )
99   Записывает в Toast.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
100   Записывает в Toast.bUseLargeFont значение false
101   Записывает в Toast.bFireAndForget значение false
102   Записывает в Toast.FadeOutDuration значение 0.0f
103   Записывает в Toast.ExpireDuration значение 0.0f
104   Записывает в Toast.bUseThrobber значение false
105   Записывает в Toast.bUseSuccessFailIcons значение false
107   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmMutingOkAll", "Always proceed"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( [LayerItem]() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>(); Settings->bShowConfirmationWhenMutingDirtyLayers = false; Settings->SaveConfig(); LayerItem->ToggleMuteLayer(); } } ) )
128   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmMutingOk", "Proceed"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( [LayerItem]() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); LayerItem->ToggleMuteLayer(); } } ) )
145   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmMutingCancel", "Cancel"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( []() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Fail); PinnedNotification->ExpireAndFadeout(); } } ) )
161   Если (!Notification.IsValid())
163     Записывает в Notification значение FSlateNotificationManager::Get().AddNotification(Toast)
166   Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
168     Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Pending)
171 Иначе
174   Вызывает LayerItem->ToggleMuteLayer()
```

<a id="sym-407500"></a>

## UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning::__anon23ed0d820102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 112 · function

```
UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning::__anon23ed0d820102()
```

Лямбда AST · строки 112–124

```
111 Захват лямбды — [LayerItem]
113 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
115   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
116   Вызывает PinnedNotification->ExpireAndFadeout()
118   Объявляет — UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>();
119   Записывает в Settings->bShowConfirmationWhenMutingDirtyLayers значение false
120   Вызывает Settings->SaveConfig()
122   Вызывает LayerItem->ToggleMuteLayer()
```

<a id="sym-407501"></a>

## UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning::__anon23ed0d820202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 133 · function

```
UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning::__anon23ed0d820202()
```

Лямбда AST · строки 133–141

```
132 Захват лямбды — [LayerItem]
134 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
136   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
137   Вызывает PinnedNotification->ExpireAndFadeout()
139   Вызывает LayerItem->ToggleMuteLayer()
```

<a id="sym-407502"></a>

## UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning::__anon23ed0d820302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 150 · function

```
UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning::__anon23ed0d820302()
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — []
151 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
153   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Fail)
154   Вызывает PinnedNotification->ExpireAndFadeout()
```

<a id="sym-407503"></a>

## UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 178 · function

```
void UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning(FUsdLayerViewModelRef LayerItem)
```

AST · строки 178–283

```
180 Если (!LayerItem->IsValid() || !LayerItem->CanReload())
182   Завершает вызов без значения
186 Если (!LayerItem->IsLayerDirty())
188   Вызывает LayerItem->Reload()
189   Завершает вызов без значения
193 Объявляет — const UUsdProjectSettings* Settings = GetDefault<UUsdProjectSettings>();
194 Если (!LayerItem->IsLayerMuted() && Settings && Settings->bShowConfirmationWhenReloadingDirtyLayers)
196   Объявляет — static TWeakPtr<SNotificationItem> Notification;
198   Объявляет — FNotificationInfo Toast(LOCTEXT("ConfirmReloadingDirtyLayer", "Reloading dirty layer"));
199   Записывает в Toast.SubText значение FText::Format( LOCTEXT( "ConfirmReloadingDirtyLayer_Subtext", "Layer '{0}' has unsaved changes that will be lost if reloaded.\n\nDo you wish to proceed with reloading the layer?" ), LayerItem->GetDisplayName() )
206   Записывает в Toast.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
207   Записывает в Toast.bUseLargeFont значение false
208   Записывает в Toast.bFireAndForget значение false
209   Записывает в Toast.FadeOutDuration значение 0.0f
210   Записывает в Toast.ExpireDuration значение 0.0f
211   Записывает в Toast.bUseThrobber значение false
212   Записывает в Toast.bUseSuccessFailIcons значение false
214   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmMutingOkAll", "Always proceed"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( [LayerItem]() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>(); Settings->bShowConfirmationWhenReloadingDirtyLayers = false; Settings->SaveConfig(); LayerItem->Reload(); } } ) )
235   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmMutingOk", "Proceed"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( [LayerItem]() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); LayerItem->Reload(); } } ) )
252   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmMutingCancel", "Cancel"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( []() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Fail); PinnedNotification->ExpireAndFadeout(); } } ) )
268   Если (!Notification.IsValid())
270     Записывает в Notification значение FSlateNotificationManager::Get().AddNotification(Toast)
273   Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
275     Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Pending)
278 Иначе
281   Вызывает LayerItem->Reload()
```

<a id="sym-407504"></a>

## UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning::__anon23ed0d820402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 219 · function

```
UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning::__anon23ed0d820402()
```

Лямбда AST · строки 219–231

```
218 Захват лямбды — [LayerItem]
220 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
222   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
223   Вызывает PinnedNotification->ExpireAndFadeout()
225   Объявляет — UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>();
226   Записывает в Settings->bShowConfirmationWhenReloadingDirtyLayers значение false
227   Вызывает Settings->SaveConfig()
229   Вызывает LayerItem->Reload()
```

<a id="sym-407505"></a>

## UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning::__anon23ed0d820502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 240 · function

```
UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning::__anon23ed0d820502()
```

Лямбда AST · строки 240–248

```
239 Захват лямбды — [LayerItem]
241 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
243   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
244   Вызывает PinnedNotification->ExpireAndFadeout()
246   Вызывает LayerItem->Reload()
```

<a id="sym-407506"></a>

## UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning::__anon23ed0d820602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 257 · function

```
UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning::__anon23ed0d820602()
```

Лямбда AST · строки 257–263

```
256 Захват лямбды — []
258 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
260   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Fail)
261   Вызывает PinnedNotification->ExpireAndFadeout()
```

<a id="sym-407507"></a>

## FUsdLayerNameColumn::GetForegroundColor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 291 · function

```
FSlateColor FUsdLayerNameColumn::GetForegroundColor(const FUsdLayerViewModelRef TreeItem) const
```

AST · строки 291–294

```
293 Возвращает TreeItem->IsInIsolatedStage() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-407508"></a>

## FUsdLayerNameColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 296 · function

```
TSharedRef<SWidget> FUsdLayerNameColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 296–319

```
298 Объявляет — FUsdLayerViewModelRef TreeItem = StaticCastSharedRef<FUsdLayerViewModel>(InTreeItem.ToSharedRef());
299 Объявляет — TWeakPtr<FUsdLayerViewModel> TreeItemWeak = TreeItem;
302 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TreeItem, &FUsdLayerViewModel::GetDisplayName) .ColorAndOpacity(this, &FUsdLayerNameColumn::GetForegroundColor, TreeItem) .ToolTipText_Lambda([TreeItemWeak] { if (TSharedPtr<FUsdLayerViewModel> PinnedTreeItem = TreeItemWeak.Pin()) { return FText::FromString(PinnedTreeItem->LayerIdentifier); } return FText::GetEmpty(); }) ]
```

<a id="sym-407509"></a>

## FUsdLayerNameColumn::GenerateWidget::__anon23ed0d820702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 309 · function

```
FUsdLayerNameColumn::GenerateWidget::__anon23ed0d820702
```

Лямбда AST · строки 309–316

```
308 Захват лямбды — [TreeItemWeak]
310 Если (TSharedPtr<FUsdLayerViewModel> PinnedTreeItem = TreeItemWeak.Pin())
312   Возвращает FText::FromString(PinnedTreeItem->LayerIdentifier)
315 Возвращает FText::GetEmpty()
```

<a id="sym-407510"></a>

## FUsdLayerMutedColumn::OnClicked

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 327 · function

```
FReply FUsdLayerMutedColumn::OnClicked(const FUsdLayerViewModelRef TreeItem)
```

AST · строки 327–332

```
329 Вызывает UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning(TreeItem)
331 Возвращает FReply::Handled()
```

<a id="sym-407511"></a>

## FUsdLayerMutedColumn::GetBrush

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 334 · function

```
const FSlateBrush * FUsdLayerMutedColumn::GetBrush(const FUsdLayerViewModelRef TreeItem,const TSharedPtr<SButton> Button) const
```

AST · строки 334–350

```
336 Объявляет — const bool bIsButtonHovered = Button.IsValid() && Button->IsHovered();
338 Если (!TreeItem->CanMuteLayer())
340   Возвращает nullptr
342 Иначе
342   Если (TreeItem->IsLayerMuted())
344     Возвращает bIsButtonHovered ? FAppStyle::GetBrush("Level.NotVisibleHighlightIcon16x") : FAppStyle::GetBrush("Level.NotVisibleIcon16x")
346   Иначе
348     Возвращает bIsButtonHovered ? FAppStyle::GetBrush("Level.VisibleHighlightIcon16x") : FAppStyle::GetBrush("Level.VisibleIcon16x")
```

<a id="sym-407512"></a>

## FUsdLayerMutedColumn::GetForegroundColor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 352 · function

```
FSlateColor FUsdLayerMutedColumn::GetForegroundColor(const FUsdLayerViewModelRef TreeItem,const TSharedPtr<ITableRow> TableRow,const TSharedPtr<SButton> Button) const
```

AST · строки 352–374

```
354 Если (!TableRow.IsValid() || !Button.IsValid())
356   Возвращает FSlateColor::UseForeground()
359 Объявляет — const bool bIsRowHovered = TableRow->AsWidget()->IsHovered();
360 Объявляет — const bool bIsButtonHovered = Button->IsHovered();
361 Объявляет — const bool bIsRowSelected = TableRow->IsItemSelected();
362 Объявляет — const bool bIsLayerMuted = TreeItem->IsLayerMuted();
364 Если (!bIsLayerMuted && !bIsRowHovered && !bIsRowSelected)
366   Возвращает FLinearColor::Transparent
368 Иначе
368   Если (bIsButtonHovered && !bIsRowSelected)
370     Возвращает FAppStyle::GetSlateColor(TEXT("Colors.ForegroundHover"))
373 Возвращает FSlateColor::UseForeground()
```

<a id="sym-407513"></a>

## FUsdLayerMutedColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 376 · function

```
TSharedRef<SWidget> FUsdLayerMutedColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 376–427

```
378 Если (!InTreeItem)
380   Возвращает SNullWidget::NullWidget
383 Объявляет — FUsdLayerViewModelRef TreeItem = StaticCastSharedRef<FUsdLayerViewModel>(InTreeItem.ToSharedRef());
384 Объявляет — FUsdLayerViewModelWeak TreeItemWeak = TreeItem;
385 Объявляет — const float ItemSize = FUsdStageEditorStyle::Get()->GetFloat("UsdStageEditor.ListItemHeight");
388 Если (!TreeItem->CanMuteLayer())
390   Возвращает SNew(SBox) .HeightOverride(ItemSize) .WidthOverride(ItemSize) .Visibility(EVisibility::Visible) .ToolTip(SNew(SToolTip).Text(LOCTEXT("CantMuteLayerTooltip", "Cannot mute root layers or edit targets")))
397 Объявляет — TSharedPtr<SButton> Button = SNew(SButton) .ContentPadding(0) .IsEnabled_Lambda([TreeItemWeak]()->bool { if (TSharedPtr<FUsdLayerViewModel> PinnedTreeItem = TreeItemWeak.Pin()) { return PinnedTreeItem->IsInIsolatedStage(); } return false; }) .ButtonStyle(FUsdStageEditorStyle::Get(), TEXT("NoBorder")) .OnClicked(this, &FUsdLayerMutedColumn::OnClicked, TreeItem) .ToolTip(SNew(SToolTip).Text(LOCTEXT("MuteLayerTooltip", "Mute or unmute this layer"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center);
413 Объявляет — TSharedPtr<SImage> Image = SNew(SImage) .Image(this, &FUsdLayerMutedColumn::GetBrush, TreeItem, Button) .ColorAndOpacity(this, &FUsdLayerMutedColumn::GetForegroundColor, TreeItem, TableRow, Button);
417 Вызывает Button->SetContent(Image.ToSharedRef())
419 Возвращает SNew(SBox) .HeightOverride(ItemSize) .WidthOverride(ItemSize) .Visibility(EVisibility::Visible) [ Button.ToSharedRef() ]
```

<a id="sym-407514"></a>

## FUsdLayerMutedColumn::GenerateWidget::__anon23ed0d820802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 400 · function

```
bool FUsdLayerMutedColumn::GenerateWidget::__anon23ed0d820802()
```

Лямбда AST · строки 400–406

```
399 Захват лямбды — [TreeItemWeak]
401 Если (TSharedPtr<FUsdLayerViewModel> PinnedTreeItem = TreeItemWeak.Pin())
403   Возвращает PinnedTreeItem->IsInIsolatedStage()
405 Возвращает false
```

<a id="sym-407515"></a>

## FUsdLayerEditColumn::OnClicked

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 435 · function

```
FReply FUsdLayerEditColumn::OnClicked(const FUsdLayerViewModelRef TreeItem)
```

AST · строки 435–438

```
437 Возвращает TreeItem->EditLayer() ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-407516"></a>

## FUsdLayerEditColumn::GetForegroundColor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 440 · function

```
FSlateColor FUsdLayerEditColumn::GetForegroundColor(const FUsdLayerViewModelRef TreeItem,const TSharedPtr<ITableRow> TableRow,const TSharedPtr<SButton> Button) const
```

AST · строки 440–465

```
442 Если (!TableRow.IsValid() || !Button.IsValid())
444   Возвращает FSlateColor::UseForeground()
447 Объявляет — const bool bIsButtonHovered = Button->IsHovered();
448 Объявляет — const bool bIsLayerEditTarget = TreeItem->IsEditTarget();
450 Если (bIsLayerEditTarget)
452   Возвращает FSlateColor::UseForeground()
454 Иначе
456   Если (!bIsButtonHovered)
458     Возвращает FLinearColor::Transparent
460   Иначе
462     Возвращает FAppStyle::GetSlateColor(TEXT("Colors.ForegroundHover"))
```

<a id="sym-407517"></a>

## FUsdLayerEditColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 467 · function

```
TSharedRef<SWidget> FUsdLayerEditColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 467–506

```
469 Объявляет — const FUsdLayerViewModelRef TreeItem = StaticCastSharedRef<FUsdLayerViewModel>(InTreeItem.ToSharedRef());
470 Объявляет — FUsdLayerViewModelWeak TreeItemWeak = TreeItem;
472 Объявляет — float ItemSize = FUsdStageEditorStyle::Get()->GetFloat("UsdStageEditor.ListItemHeight");
475 Объявляет — TSharedPtr<SButton> Button = SNew(SButton) .ContentPadding(0) .IsEnabled_Lambda([TreeItemWeak]()->bool { if (TSharedPtr<FUsdLayerViewModel> PinnedTreeItem = TreeItemWeak.Pin()) { return PinnedTreeItem->IsInIsolatedStage(); } return false; }) .ButtonStyle(FUsdStageEditorStyle::Get(), TEXT("NoBorder")) .OnClicked(this, &FUsdLayerEditColumn::OnClicked, TreeItem) .ToolTip(SNew(SToolTip).Text(LOCTEXT("EditLayerButtonToolTip", "Edit layer"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center);
491 Объявляет — TSharedPtr<SImage> Image = SNew(SImage) .Image(FUsdStageEditorStyle::Get()->GetBrush("UsdStageEditor.CheckBoxImage")) .ColorAndOpacity(this, &FUsdLayerEditColumn::GetForegroundColor, TreeItem, TableRow, Button);
495 Вызывает Button->SetContent(Image.ToSharedRef())
497 Возвращает SNew(SBox) .HeightOverride(ItemSize) .WidthOverride(ItemSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Button.ToSharedRef() ]
```

<a id="sym-407518"></a>

## FUsdLayerEditColumn::GenerateWidget::__anon23ed0d820902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 478 · function

```
bool FUsdLayerEditColumn::GenerateWidget::__anon23ed0d820902()
```

Лямбда AST · строки 478–484

```
477 Захват лямбды — [TreeItemWeak]
479 Если (TSharedPtr<FUsdLayerViewModel> PinnedTreeItem = TreeItemWeak.Pin())
481   Возвращает PinnedTreeItem->IsInIsolatedStage()
483 Возвращает false
```

<a id="sym-407519"></a>

## SUsdLayersTreeView::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 509 · function

```
void SUsdLayersTreeView::Construct(const FArguments & InArgs)
```

AST · строки 509–528

```
511 Вызывает SUsdTreeView::Construct(SUsdTreeView::FArguments())
513 Записывает в LayerIsolatedDelegate значение InArgs._OnLayerIsolated
515 Записывает в OnContextMenuOpening значение FOnContextMenuOpening::CreateSP(this, &SUsdLayersTreeView::ConstructLayerContextMenu)
517 Записывает в OnExpansionChanged значение FOnExpansionChanged::CreateLambda( [this](const FUsdLayerViewModelRef& LayerViewModel, bool bIsExpanded) { if (!LayerViewModel->IsValid()) { return; } TreeItemExpansionStates.Add(LayerViewModel->LayerIdentifier, bIsExpanded); } )
```

<a id="sym-407520"></a>

## SUsdLayersTreeView::Construct::__anon23ed0d820a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 519 · function

```
SUsdLayersTreeView::Construct::__anon23ed0d820a02(const FUsdLayerViewModelRef& LayerViewModel, bool bIsExpanded)
```

Лямбда AST · строки 519–526

```
518 Захват лямбды — [this]
520 Если (!LayerViewModel->IsValid())
522   Завершает вызов без значения
525 Вызывает TreeItemExpansionStates.Add(LayerViewModel->LayerIdentifier, bIsExpanded)
```

<a id="sym-407521"></a>

## SUsdLayersTreeView::Refresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 530 · function

```
void SUsdLayersTreeView::Refresh(const UE::FUsdStageWeak & NewStage,const UE::FUsdStageWeak & InIsolatedStage,bool bResync)
```

AST · строки 530–565

```
532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SUsdLayersTreeView::Refresh)
534 Если (bResync)
536   Объявляет — bool bShouldResetExpansionStates = false;
537   Если (RootItems.Num() > 0)
539     Объявляет — const FUsdLayerViewModelRef& FirstRootItem = RootItems[0];
540     Объявляет — const UE::FUsdStageWeak& OldStage = FirstRootItem->UsdStage;
541     Записывает в bShouldResetExpansionStates значение NewStage != OldStage
544   Если (bShouldResetExpansionStates)
546     Вызывает TreeItemExpansionStates.Reset()
549   Записывает в UsdStage значение NewStage
550   Записывает в IsolatedStage значение InIsolatedStage
552   Вызывает BuildUsdLayersEntries()
554   Вызывает RestoreExpansionStates()
556 Иначе
558   Перебор — for (FUsdLayerViewModelRef TreeItem : RootItems)
560     Вызывает TreeItem->RefreshData()
564 Вызывает RequestTreeRefresh()
```

<a id="sym-407522"></a>

## SUsdLayersTreeView::OnRowDragDetected

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 567 · function

```
FReply SUsdLayersTreeView::OnRowDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 567–602

```
569 Объявляет — TArray<FUsdLayerViewModelRef> Items = GetSelectedItems();
571 Объявляет — TSet<TSharedRef<IUsdTreeViewItem>> DraggedItems;
572 Вызывает DraggedItems.Reserve(Items.Num())
574 Перебор — for (const FUsdLayerViewModelRef& Item : Items)
577   Если (Item->ParentItem == nullptr)
579     Возвращает FReply::Unhandled()
582   Вызывает DraggedItems.Add(Item)
585 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush(TEXT("Layer.Icon16x"));
586 Объявляет — FText DefaultHoverText = DraggedItems.Num() == 1 ? FText::Format( LOCTEXT("DefaultTextSingle", "USD layer '{0}'"), FText::FromString(StaticCastSharedRef<FUsdLayerViewModel>(*DraggedItems.CreateConstIterator())->LayerIdentifier ) ) : FText::Format(LOCTEXT("DefaultTextMultiple", "{0} USD layers"), DraggedItems.Num());
594 Объявляет — TSharedRef<FUsdDragDropOp> Op = MakeShared<FUsdDragDropOp>();
595 Записывает в Op->OpType значение EUsdDragDropOpType::Layers
596 Записывает в Op->DraggedItems значение DraggedItems
597 Вызывает Op->SetToolTip(DefaultHoverText, Icon)
598 Вызывает Op->SetupDefaults()
599 Вызывает Op->Construct()
601 Возвращает FReply::Handled().BeginDragDrop(Op)
```

<a id="sym-407523"></a>

## SUsdLayersTreeView::OnRowDragLeave

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 604 · function

```
void SUsdLayersTreeView::OnRowDragLeave(const FDragDropEvent & Event)
```

AST · строки 604–610

```
606 Если (TSharedPtr<FUsdDragDropOp> Op = Event.GetOperationAs<FUsdDragDropOp>())
608   Вызывает Op->ResetToDefaultToolTip()
```

<a id="sym-407524"></a>

## UE::USDLayersTreeViewImpl::Private::CanAddAsSubLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 615 · function

```
UsdUtils::ECanInsertSublayerResult UE::USDLayersTreeViewImpl::Private::CanAddAsSubLayers(const UE::FSdfLayer & Parent,const TSet<TSharedRef<IUsdTreeViewItem>> & SubLayerItems)
```

AST · строки 615–630

```
617 Перебор — for (const TSharedRef<IUsdTreeViewItem>& Item : SubLayerItems)
619   Объявляет — const FUsdLayerViewModelRef& SubLayerItem = StaticCastSharedRef<FUsdLayerViewModel>(Item);
621   Объявляет — UsdUtils::ECanInsertSublayerResult Result = UsdUtils::CanInsertSubLayer(Parent, *SubLayerItem->LayerIdentifier);
623   Если (Result != UsdUtils::ECanInsertSublayerResult::Success)
625     Возвращает Result
629 Возвращает UsdUtils::ECanInsertSublayerResult::Success
```

<a id="sym-407525"></a>

## UE::USDLayersTreeViewImpl::Private::IsNoOp

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 633 · function

```
bool UE::USDLayersTreeViewImpl::Private::IsNoOp(const TArray<FUsdLayerViewModelRef> & ExistingItems,const TSet<TSharedRef<IUsdTreeViewItem>> & DraggedItems,int32 TargetItemIndex,EItemDropZone DropZone)
```

AST · строки 633–768

```
640 Выбор ветви — switch (DropZone)
642   Ветка EItemDropZone::AboveItem
644     Вызывает ensure(TargetItemIndex != INDEX_NONE)
651     Если (DraggedItems.Num() > TargetItemIndex)
653       Возвращает false
658     Объявляет — TSet<FUsdLayerViewModelRef> UniqueItemsBeforeTarget;
659     Цикл — for (int32 Index = TargetItemIndex - 1; Index >= 0; --Index)
661       Объявляет — const FUsdLayerViewModelRef& OtherItem = ExistingItems[Index];
663       Если (DraggedItems.Contains(OtherItem))
665         Вызывает UniqueItemsBeforeTarget.Add(OtherItem)
667       Иначе
670         Выходит из ближайшего цикла или switch — break;
677     Если (UniqueItemsBeforeTarget.Num() < DraggedItems.Num())
679       Возвращает false
681     Выходит из ближайшего цикла или switch — break;
683   Ветка EItemDropZone::BelowItem
685     Вызывает ensure(TargetItemIndex != INDEX_NONE)
692     Если (DraggedItems.Num() > ExistingItems.Num() - TargetItemIndex - 1)
694       Возвращает false
699     Объявляет — TSet<FUsdLayerViewModelRef> UniqueItemsAfterTarget;
700     Цикл — for (int32 Index = TargetItemIndex + 1; Index < ExistingItems.Num(); ++Index)
702       Объявляет — const FUsdLayerViewModelRef& OtherItem = ExistingItems[Index];
704       Если (DraggedItems.Contains(OtherItem))
706         Вызывает UniqueItemsAfterTarget.Add(OtherItem)
708       Иначе
711         Выходит из ближайшего цикла или switch — break;
718     Если (UniqueItemsAfterTarget.Num() < DraggedItems.Num())
720       Возвращает false
722     Выходит из ближайшего цикла или switch — break;
724   Ветка EItemDropZone::OntoItem
729     Если (DraggedItems.Num() > ExistingItems.Num())
731       Возвращает false
735     Объявляет — TSet<FUsdLayerViewModelRef> UniqueExistingItemsTail;
736     Цикл — for (int32 Index = ExistingItems.Num() - 1; Index >= 0; --Index)
738       Объявляет — const FUsdLayerViewModelRef& OtherItem = ExistingItems[Index];
740       Если (DraggedItems.Contains(OtherItem))
742         Вызывает UniqueExistingItemsTail.Add(OtherItem)
744       Иначе
747         Выходит из ближайшего цикла или switch — break;
754     Если (UniqueExistingItemsTail.Num() < DraggedItems.Num())
756       Возвращает false
759     Выходит из ближайшего цикла или switch — break;
761   Ветка default
763     Возвращает false
767 Возвращает true
```

<a id="sym-407526"></a>

## SUsdLayersTreeView::OnRowCanAcceptDrop

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 771 · function

```
TOptional<EItemDropZone> SUsdLayersTreeView::OnRowCanAcceptDrop(const FDragDropEvent & Event,EItemDropZone Zone,FUsdLayerViewModelRef Item)
```

AST · строки 771–955

```
773 Объявляет — using namespace UE::USDLayersTreeViewImpl::Private;
775 Объявляет — TOptional<EItemDropZone> Result;
776 Если (TSharedPtr<FUsdDragDropOp> Op = Event.GetOperationAs<FUsdDragDropOp>())
778   Объявляет — FText NewHoverText;
779   Объявляет — const FSlateBrush* NewHoverIcon = nullptr;
780   Объявляет — const int32 NumItems = Op->DraggedItems.Num();
781   Объявляет — bool bResetToDefaultAndBlockOp = false;
783   Если (Op->OpType == EUsdDragDropOpType::Layers && NumItems > 0)
786     Перебор — for (const TSharedRef<IUsdTreeViewItem>& DraggedItem : Op->DraggedItems)
788       Если (StaticCastSharedRef<FUsdLayerViewModel>(DraggedItem) == Item)
790         Записывает в bResetToDefaultAndBlockOp значение true
791         Выходит из ближайшего цикла или switch — break;
795     Если (!bResetToDefaultAndBlockOp)
800       Если (Item->ParentItem == nullptr)
802         Записывает в Zone значение EItemDropZone::OntoItem
805       Объявляет — FUsdLayerViewModel* ParentItem = nullptr;
806       Объявляет — FText MessageEnd;
807       Выбор ветви — switch (Zone)
809         Ветка EItemDropZone::AboveItem
811           Записывает в ParentItem значение Item->ParentItem
812           Записывает в MessageEnd значение FText::Format( LOCTEXT("DropAboveMessageEnd", ", before '{0}'"), FText::FromString(FPaths::GetCleanFilename(Item->LayerIdentifier)) )
816           Выходит из ближайшего цикла или switch — break;
818         Ветка EItemDropZone::BelowItem
820           Записывает в ParentItem значение Item->ParentItem
821           Записывает в MessageEnd значение FText::Format( LOCTEXT("DropBelowMessageEnd", ", after '{0}'"), FText::FromString(FPaths::GetCleanFilename(Item->LayerIdentifier)) )
825           Выходит из ближайшего цикла или switch — break;
827         Ветка default
828         Ветка EItemDropZone::OntoItem
830           Записывает в ParentItem значение &Item.Get()
831           Записывает в MessageEnd значение FText::GetEmpty()
832           Выходит из ближайшего цикла или switch — break;
836       Объявляет — const UsdUtils::ECanInsertSublayerResult CanAddResult = CanAddAsSubLayers(ParentItem->GetLayer(), Op->DraggedItems);
840       Объявляет — int32 ItemIndexInParent = INDEX_NONE;
841       Если (CanAddResult == UsdUtils::ECanInsertSublayerResult::Success && Zone != EItemDropZone::OntoItem)
843         Цикл — for (int32 Index = 0; Index < ParentItem->Children.Num(); ++Index)
845           Объявляет — const FUsdLayerViewModelRef& SiblingItem = ParentItem->Children[Index];
846           Если (SiblingItem == Item)
848             Записывает в ItemIndexInParent значение Index
849             Выходит из ближайшего цикла или switch — break;
859       Объявляет — bool bHasDuplicateLayer = false;
860       Если (CanAddResult == UsdUtils::ECanInsertSublayerResult::Success)
862         Объявляет — TSet<FString> DraggedItemIdentifiers;
863         Вызывает DraggedItemIdentifiers.Reserve(Op->DraggedItems.Num())
864         Перебор — for (const TSharedRef<IUsdTreeViewItem>& DraggedItem : Op->DraggedItems)
866           Объявляет — const FUsdLayerViewModelRef& DraggedLayerItem = StaticCastSharedRef<FUsdLayerViewModel>(DraggedItem);
868           Вызывает DraggedItemIdentifiers.Add(DraggedLayerItem->LayerIdentifier)
871         Перебор — for (const FUsdLayerViewModelRef& SiblingItem : ParentItem->Children)
873           Если (!Op->DraggedItems.Contains(StaticCastSharedRef<IUsdTreeViewItem>(SiblingItem)) && DraggedItemIdentifiers.Contains(SiblingItem->LayerIdentifier))
876             Записывает в bHasDuplicateLayer значение true
877             Выходит из ближайшего цикла или switch — break;
882       Объявляет — const FText ErrorMessage = bHasDuplicateLayer ? LOCTEXT("CanDropDuplicate_Text", "Cannot add duplicate SubLayer!") : UsdUtils::ToText(CanAddResult);
885       Объявляет — const bool bIsNoOp = !bHasDuplicateLayer && CanAddResult == UsdUtils::ECanInsertSublayerResult::Success && IsNoOp(ParentItem->Children, Op->DraggedItems, ItemIndexInParent, Zone);
889       Если (bIsNoOp)
891         Записывает в bResetToDefaultAndBlockOp значение true
894       Иначе
894         Если (bHasDuplicateLayer || CanAddResult != UsdUtils::ECanInsertSublayerResult::Success)
896           Записывает в NewHoverText значение FText::Format( LOCTEXT( "CanDropError_Text", "Cannot add dragged {0}|plural(one=layer,other=layers) as {0}|plural(one=sublayer,other=sublayers) of '{1}': {2}" ), NumItems, FText::FromString(FPaths::GetCleanFilename(ParentItem->LayerIdentifier)), ErrorMessage )
907         Иначе
907           Если (NumItems == 1)
909             Объявляет — FString FirstDraggedLayer = FPaths::GetCleanFilename( StaticCastSharedRef<FUsdLayerViewModel>(*Op->DraggedItems.CreateConstIterator())->LayerIdentifier );
913             Записывает в NewHoverText значение FText::Format( LOCTEXT("CanDropSingle_Text", "Add layer '{0}' as a sublayer of '{1}'{2}"), FText::FromString(FirstDraggedLayer), FText::FromString(FPaths::GetCleanFilename(ParentItem->LayerIdentifier)), MessageEnd )
920             Записывает в Result значение {Zone}
923           Иначе
925             Записывает в NewHoverText значение FText::Format( LOCTEXT("CanDropMultiple_Text", "Add {0} layers as sublayers of '{1}'{2}"), NumItems, FText::FromString(FPaths::GetCleanFilename(ParentItem->LayerIdentifier)), MessageEnd )
932             Записывает в Result значение {Zone}
936   Иначе
938     Записывает в NewHoverText значение LOCTEXT("CanDropUnsupported_Text", "Can only drag and drop layers for now")
941   Если (bResetToDefaultAndBlockOp)
943     Вызывает Op->ResetToDefaultToolTip()
944     Вызывает Result.Reset()
946   Иначе
948     Записывает в NewHoverIcon значение FAppStyle::GetBrush(Result.IsSet() ? TEXT("Graph.ConnectorFeedback.Ok") : TEXT("Graph.ConnectorFeedback.Error"))
950     Вызывает Op->SetToolTip(NewHoverText, NewHoverIcon)
954 Возвращает Result
```

<a id="sym-407527"></a>

## SUsdLayersTreeView::OnRowAcceptDrop

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 957 · function

```
FReply SUsdLayersTreeView::OnRowAcceptDrop(const FDragDropEvent & Event,EItemDropZone Zone,FUsdLayerViewModelRef Item)
```

AST · строки 957–1073

```
961 Объявляет — FScopedTransaction Transaction(LOCTEXT("OnAcceptDropTransaction", "Drop dragged USD layers"));
963 Если (TSharedPtr<FUsdDragDropOp> Op = Event.GetOperationAs<FUsdDragDropOp>())
966   Объявляет — const int32 NumItems = Op->DraggedItems.Num();
967   Если (Op->OpType == EUsdDragDropOpType::Layers && NumItems > 0)
969     Объявляет — UE::FSdfChangeBlock ChangeBlock;
972     Объявляет — TArray<UE::FSdfLayer> LayerPins;
973     Вызывает LayerPins.Reserve(Op->DraggedItems.Num())
977     Перебор — for (const TSharedRef<IUsdTreeViewItem>& DraggedItem : Op->DraggedItems)
979       Объявляет — const FUsdLayerViewModelRef& LayerItem = StaticCastSharedRef<FUsdLayerViewModel>(DraggedItem);
980       Объявляет — UE::FSdfLayer LayerPin = LayerItem->GetLayer();
981       Вызывает LayerPins.Add(LayerPin)
985       Объявляет — FUsdLayerViewModel* OldParent = LayerItem->ParentItem;
986       Если (ensure(OldParent))
988         Если (UE::FSdfLayer OldParentLayer = OldParent->GetLayer())
990           Объявляет — int32 OldIndex = OldParent->Children.IndexOfByKey(LayerItem->AsShared());
991           Вызывает ensure(OldIndex != INDEX_NONE)
993           Вызывает OldParentLayer.RemoveSubLayerPath(OldIndex)
999           Вызывает OldParent->Children.RemoveAt(OldIndex)
1004     Объявляет — UE::FSdfLayer ParentLayer;
1005     Объявляет — int32 TargetSubLayerIndex = INDEX_NONE;
1006     Выбор ветви — switch (Zone)
1008       Ветка EItemDropZone::AboveItem
1012         Объявляет — FUsdLayerViewModel* ParentItem = Item->ParentItem;
1013         Если (ensure(ParentItem))
1015           Записывает в ParentLayer значение ParentItem->GetLayer()
1016           Записывает в TargetSubLayerIndex значение ParentItem->Children.IndexOfByKey(Item)
1017           Вызывает ensure(TargetSubLayerIndex != INDEX_NONE)
1019         Выходит из ближайшего цикла или switch — break;
1021       Ветка EItemDropZone::BelowItem
1025         Объявляет — FUsdLayerViewModel* ParentItem = Item->ParentItem;
1026         Если (ensure(ParentItem))
1028           Записывает в ParentLayer значение ParentItem->GetLayer()
1029           Записывает в TargetSubLayerIndex значение ParentItem->Children.IndexOfByKey(Item)
1030           Вызывает ensure(TargetSubLayerIndex != INDEX_NONE)
1032         Выходит из ближайшего цикла или switch — break;
1034       Ветка default
1035       Ветка EItemDropZone::OntoItem
1039         Записывает в ParentLayer значение Item->GetLayer()
1040         Выходит из ближайшего цикла или switch — break;
1044     Перебор — for (const TSharedRef<IUsdTreeViewItem>& DraggedItem : Op->DraggedItems)
1046       Объявляет — const FUsdLayerViewModelRef& LayerItem = StaticCastSharedRef<FUsdLayerViewModel>(DraggedItem);
1047       Объявляет — UE::FSdfLayer LayerPin = LayerItem->GetLayer();
1049       Объявляет — const bool bInserted = UsdUtils::InsertSubLayer( ParentLayer, *LayerPin.GetIdentifier(), Zone == EItemDropZone::OntoItem ? -1 // Always at the end : Zone == EItemDropZone::AboveItem ? TargetSubLayerIndex++ : ++TargetSubLayerIndex );
1057       Если (!bInserted)
1059         Вызывает USD_LOG_WARNING( TEXT("Failed to insert layer '%s' as a sublayer of '%s' at index '%d'"), *LayerPin.GetIdentifier(), *ParentLayer.GetIdentifier(), TargetSubLayerIndex )
1068     Возвращает FReply::Handled()
1072 Возвращает FReply::Unhandled()
```

<a id="sym-407528"></a>

## SUsdLayersTreeView::GetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1075 · function

```
TArray<UE::FSdfLayer> SUsdLayersTreeView::GetSelectedLayers() const
```

AST · строки 1075–1087

```
1077 Объявляет — TArray<UE::FSdfLayer> SelectedLayers;
1078 Объявляет — TArray<FUsdLayerViewModelRef> SelectedViewModels = GetSelectedItems();
1079 Вызывает SelectedLayers.Reserve(SelectedViewModels.Num())
1081 Перебор — for (const FUsdLayerViewModelRef& SelectedItem : SelectedViewModels)
1083   Вызывает SelectedLayers.AddUnique(SelectedItem->GetLayer())
1086 Возвращает SelectedLayers
```

<a id="sym-407529"></a>

## SUsdLayersTreeView::SetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1089 · function

```
void SUsdLayersTreeView::SetSelectedLayers(const TArray<UE::FSdfLayer> & NewSelection)
```

AST · строки 1089–1120

```
1091 Объявляет — TSet<FString> IdentifiersToSelect;
1092 Вызывает IdentifiersToSelect.Reserve(NewSelection.Num())
1093 Перебор — for (const UE::FSdfLayer& SelectedLayer : NewSelection)
1095   Вызывает IdentifiersToSelect.Add(SelectedLayer.GetIdentifier())
1098 Объявляет — TArray<FUsdLayerViewModelRef> ItemsToSelect;
1099 Вызывает ItemsToSelect.Reserve(NewSelection.Num())
1101 Объявляет — TFunction<void(const TArray<FUsdLayerViewModelRef>&)> Traverse;
1102 Записывает в Traverse значение [this, &IdentifiersToSelect, &ItemsToSelect, &Traverse](const TArray<FUsdLayerViewModelRef>& Items) { for (const FUsdLayerViewModelRef& Item : Items) { if (IdentifiersToSelect.Contains(Item->LayerIdentifier)) { ItemsToSelect.Add(Item); } Traverse(Item->Children); } }
1114 Вызывает Traverse(RootItems)
1116 Вызывает Private_ClearSelection()
1118 Объявляет — const bool bSelected = true;
1119 Вызывает SetItemSelection(ItemsToSelect, bSelected)
```

<a id="sym-407530"></a>

## SUsdLayersTreeView::SetSelectedLayers::__anon23ed0d820b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1103 · function

```
SUsdLayersTreeView::SetSelectedLayers::__anon23ed0d820b02(const TArray<FUsdLayerViewModelRef>& Items)
```

Лямбда AST · строки 1103–1113

```
1102 Захват лямбды — [this, &IdentifiersToSelect, &ItemsToSelect, &Traverse]
1104 Перебор — for (const FUsdLayerViewModelRef& Item : Items)
1106   Если (IdentifiersToSelect.Contains(Item->LayerIdentifier))
1108     Вызывает ItemsToSelect.Add(Item)
1111   Вызывает Traverse(Item->Children)
```

<a id="sym-407531"></a>

## SUsdLayersTreeView::OnGenerateRow

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1122 · function

```
TSharedRef<ITableRow> SUsdLayersTreeView::OnGenerateRow(FUsdLayerViewModelRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1122–1131

```
1125 Возвращает SNew(SUsdTreeRow< FUsdLayerViewModelRef >, InDisplayNode, OwnerTable, SharedData) .OnDragDetected(this, &SUsdLayersTreeView::OnRowDragDetected) .OnDragLeave(this, &SUsdLayersTreeView::OnRowDragLeave) .OnCanAcceptDrop(this, &SUsdLayersTreeView::OnRowCanAcceptDrop) .OnAcceptDrop(this, &SUsdLayersTreeView::OnRowAcceptDrop)
```

<a id="sym-407532"></a>

## SUsdLayersTreeView::OnGetChildren

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1133 · function

```
void SUsdLayersTreeView::OnGetChildren(FUsdLayerViewModelRef InParent,TArray<FUsdLayerViewModelRef> & OutChildren) const
```

AST · строки 1133–1139

```
1135 Перебор — for (const FUsdLayerViewModelRef& Child : InParent->GetChildren())
1137   Вызывает OutChildren.Add(Child)
```

<a id="sym-407533"></a>

## SUsdLayersTreeView::BuildUsdLayersEntries

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1141 · function

```
void SUsdLayersTreeView::BuildUsdLayersEntries()
```

AST · строки 1141–1150

```
1143 Вызывает RootItems.Empty()
1145 Если (UsdStage)
1147   Вызывает RootItems.Add(MakeSharedUnreal<FUsdLayerViewModel>(nullptr, UsdStage, IsolatedStage, UsdStage.GetRootLayer().GetIdentifier()))
1148   Вызывает RootItems.Add(MakeSharedUnreal<FUsdLayerViewModel>(nullptr, UsdStage, IsolatedStage, UsdStage.GetSessionLayer().GetIdentifier()))
```

<a id="sym-407534"></a>

## SUsdLayersTreeView::SetupColumns

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1152 · function

```
void SUsdLayersTreeView::SetupColumns()
```

AST · строки 1152–1170

```
1154 Вызывает HeaderRowWidget->ClearColumns()
1156 Объявляет — SHeaderRow::FColumn::FArguments LayerMutedColumnArguments;
1157 Вызывает LayerMutedColumnArguments.FixedWidth(24.f)
1158 Вызывает LayerMutedColumnArguments.HAlignHeader(HAlign_Center)
1159 Вызывает LayerMutedColumnArguments.HAlignCell(HAlign_Center)
1160 Объявляет — TSharedRef<FUsdLayerMutedColumn> LayerMutedColumn = MakeShared<FUsdLayerMutedColumn>();
1161 Вызывает AddColumn(TEXT("Mute"), FText(), LayerMutedColumn, LayerMutedColumnArguments)
1163 Объявляет — TSharedRef<FUsdLayerNameColumn> LayerNameColumn = MakeShared<FUsdLayerNameColumn>();
1164 Записывает в LayerNameColumn->bIsMainColumn значение true
1166 Вызывает AddColumn(TEXT("Layers"), LOCTEXT("Layers", "Layers"), LayerNameColumn)
1168 Объявляет — TSharedRef<FUsdLayerEditColumn> LayerEditColumn = MakeShared<FUsdLayerEditColumn>();
1169 Вызывает AddColumn(TEXT("Edit"), LOCTEXT("Edit", "Edit"), LayerEditColumn)
```

<a id="sym-407535"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1172 · function

```
TSharedPtr<SWidget> SUsdLayersTreeView::ConstructLayerContextMenu()
```

AST · строки 1172–1391

```
1174 Объявляет — TSharedRef<SWidget> MenuWidget = SNullWidget::NullWidget;
1176 Объявляет — FMenuBuilder LayerOptions(true, nullptr);
1177 Вызывает LayerOptions.BeginSection("Layer", LOCTEXT("Layer", "Layer"))
1179 Вызывает LayerOptions.AddMenuEntry( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { if (IsolatedStage) { TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems(); if (MySelectedItems.Num() == 1) { const UE::FSdfLayerWeak& Layer = MySelectedItems[0]->GetLayer(); if (Layer == IsolatedStage.GetRootLayer()) { return LOCTEXT("StopIsolatingStage_Text", "Stop isolating"); } } } return LOCTEXT("IsolateStage_Text", "Isolate"); } )), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { if (IsolatedStage) { TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems(); if (MySelectedItems.Num() == 1) { const UE::FSdfLayerWeak& Layer = MySelectedItems[0]->GetLayer(); if (Layer == IsolatedStage.GetRootLayer()) { return LOCTEXT( "StopIsolatingStage_ToolTip", "Stops isolating this layer and go back to showing the full composed stage" ); } } } return LOCTEXT("IsolateStage_ToolTip", "Isolate a stage with this layer as its root layer"); } )), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnIsolateSelectedLayer), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanIsolateSelectedLayer) ), NAME_None, EUserInterfaceActionType::Button )
1230 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("EditLayer", "Edit"), LOCTEXT("EditLayer_ToolTip", "Sets the layer as the edit target"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnEditSelectedLayer), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanEditSelectedLayer) ), NAME_None, EUserInterfaceActionType::Button )
1242 Вызывает LayerOptions.AddMenuEntry( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { bool bAnyIsMuted = false; TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems(); for (const FUsdLayerViewModelRef& SelectedItem : MySelectedItems) { if (SelectedItem->IsLayerMuted()) { bAnyIsMuted = true; break; } } return bAnyIsMuted ? LOCTEXT("UnmuteLayerRightClick_Text", "Unmute") : LOCTEXT("MuteLayerRightClick_Text", "Mute"); } )), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { const bool bCanMute = CanMuteSelectedLayer(); bool bAnyIsMuted = false; if (bCanMute) { TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems(); for (const FUsdLayerViewModelRef& SelectedItem : MySelectedItems) { if (SelectedItem->IsLayerMuted()) { bAnyIsMuted = true; break; } } } return bCanMute ? (bAnyIsMuted ? LOCTEXT("UnmuteLayerRightClick_ToolTip", "Unmute the selected muted layers") : LOCTEXT("MuteLayerRightClick_ToolTip", "Mute all selected layers")) : LOCTEXT("CantMuteLayerRightClick_ToolTip", "Cannot mute root layers or edit targets"); } )), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnMuteSelectedLayer), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanMuteSelectedLayer) ), NAME_None, EUserInterfaceActionType::Button )
1293 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("ClearLayer", "Clear"), LOCTEXT("ClearLayer_ToolTip", "Clears this layer of all data"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnClearSelectedLayers), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanClearSelectedLayers) ), NAME_None, EUserInterfaceActionType::Button )
1305 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("ReloadLayer", "Reload"), LOCTEXT("ReloadLayer_ToolTip", "Reloads just this layer from disk"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnReloadSelectedLayers), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanReloadSelectedLayers) ), NAME_None, EUserInterfaceActionType::Button )
1317 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("SaveLayer", "Save"), LOCTEXT("SaveLayer_ToolTip", "Saves the layer modifications to disk"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnSaveSelectedLayers), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanSaveSelectedLayers) ), NAME_None, EUserInterfaceActionType::Button )
1329 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("ExportLayer", "Export"), LOCTEXT("Export_ToolTip", "Export the selected layers, having the exported layers reference the original stage's layers"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { ExportSelectedLayers(); } ), FCanExecuteAction() ), NAME_None, EUserInterfaceActionType::Button )
1346 Вызывает LayerOptions.EndSection()
1348 Вызывает LayerOptions.BeginSection("SubLayers", LOCTEXT("SubLayers", "SubLayers"))
1350 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("AddExistingSubLayer", "Add Existing"), LOCTEXT("AddExistingSubLayer_ToolTip", "Adds a sublayer from an existing file to this layer"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnAddSubLayer), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanInsertSubLayer) ), NAME_None, EUserInterfaceActionType::Button )
1362 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("AddNewSubLayer", "Add New"), LOCTEXT("AddNewSubLayer_ToolTip", "Adds a sublayer using a new file to this layer"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnNewSubLayer), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanInsertSubLayer) ), NAME_None, EUserInterfaceActionType::Button )
1374 Вызывает LayerOptions.AddMenuEntry( LOCTEXT("RemoveSubLayer", "Remove"), LOCTEXT("RemoveSubLayer_ToolTip", "Removes the sublayer from its owner"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdLayersTreeView::OnRemoveSelectedLayers), FCanExecuteAction::CreateSP(this, &SUsdLayersTreeView::CanRemoveSelectedLayers) ), NAME_None, EUserInterfaceActionType::Button )
1386 Вызывает LayerOptions.EndSection()
1388 Записывает в MenuWidget значение LayerOptions.MakeWidget()
1390 Возвращает MenuWidget
```

<a id="sym-407536"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1182 · function

```
SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820c02()
```

Лямбда AST · строки 1182–1197

```
1181 Захват лямбды — [this]
1183 Если (IsolatedStage)
1185   Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1186   Если (MySelectedItems.Num() == 1)
1188     Объявляет — const UE::FSdfLayerWeak& Layer = MySelectedItems[0]->GetLayer();
1189     Если (Layer == IsolatedStage.GetRootLayer())
1191       Возвращает LOCTEXT("StopIsolatingStage_Text", "Stop isolating")
1196 Возвращает LOCTEXT("IsolateStage_Text", "Isolate")
```

<a id="sym-407537"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1201 · function

```
SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820d02()
```

Лямбда AST · строки 1201–1219

```
1200 Захват лямбды — [this]
1202 Если (IsolatedStage)
1204   Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1205   Если (MySelectedItems.Num() == 1)
1207     Объявляет — const UE::FSdfLayerWeak& Layer = MySelectedItems[0]->GetLayer();
1208     Если (Layer == IsolatedStage.GetRootLayer())
1210       Возвращает LOCTEXT( "StopIsolatingStage_ToolTip", "Stops isolating this layer and go back to showing the full composed stage" )
1218 Возвращает LOCTEXT("IsolateStage_ToolTip", "Isolate a stage with this layer as its root layer")
```

<a id="sym-407538"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1245 · function

```
SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820e02()
```

Лямбда AST · строки 1245–1258

```
1244 Захват лямбды — [this]
1246 Объявляет — bool bAnyIsMuted = false;
1247 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1248 Перебор — for (const FUsdLayerViewModelRef& SelectedItem : MySelectedItems)
1250   Если (SelectedItem->IsLayerMuted())
1252     Записывает в bAnyIsMuted значение true
1253     Выходит из ближайшего цикла или switch — break;
1257 Возвращает bAnyIsMuted ? LOCTEXT("UnmuteLayerRightClick_Text", "Unmute") : LOCTEXT("MuteLayerRightClick_Text", "Mute")
```

<a id="sym-407539"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1262 · function

```
SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d820f02()
```

Лямбда AST · строки 1262–1282

```
1261 Захват лямбды — [this]
1263 Объявляет — const bool bCanMute = CanMuteSelectedLayer();
1265 Объявляет — bool bAnyIsMuted = false;
1266 Если (bCanMute)
1268   Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1269   Перебор — for (const FUsdLayerViewModelRef& SelectedItem : MySelectedItems)
1271     Если (SelectedItem->IsLayerMuted())
1273       Записывает в bAnyIsMuted значение true
1274       Выходит из ближайшего цикла или switch — break;
1279 Возвращает bCanMute ? (bAnyIsMuted ? LOCTEXT("UnmuteLayerRightClick_ToolTip", "Unmute the selected muted layers") : LOCTEXT("MuteLayerRightClick_ToolTip", "Mute all selected layers")) : LOCTEXT("CantMuteLayerRightClick_ToolTip", "Cannot mute root layers or edit targets")
```

<a id="sym-407540"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d821002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1336 · function

```
SUsdLayersTreeView::ConstructLayerContextMenu::__anon23ed0d821002()
```

Лямбда AST · строки 1336–1338

```
1335 Захват лямбды — [this]
1337 Вызывает ExportSelectedLayers()
```

<a id="sym-407541"></a>

## SUsdLayersTreeView::CanIsolateSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1393 · function

```
bool SUsdLayersTreeView::CanIsolateSelectedLayer() const
```

AST · строки 1393–1407

```
1395 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1397 Если (MySelectedItems.Num() != 1)
1399   Возвращает false
1402 Объявляет — FUsdLayerViewModelRef SelectedItem = MySelectedItems[0];
1403 Объявляет — const UE::FSdfLayerWeak& Layer = SelectedItem->GetLayer();
1404 Объявляет — const bool bLayerIsStageRoot = Layer == UsdStage.GetRootLayer();
1406 Возвращает SelectedItem->IsValid() && !bLayerIsStageRoot
```

<a id="sym-407542"></a>

## SUsdLayersTreeView::OnIsolateSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1409 · function

```
void SUsdLayersTreeView::OnIsolateSelectedLayer()
```

AST · строки 1409–1440

```
1411 Если (!LayerIsolatedDelegate.IsBound())
1413   Завершает вызов без значения
1416 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1418 Если (MySelectedItems.Num() != 1)
1420   Завершает вызов без значения
1423 Объявляет — FScopedTransaction Transaction(LOCTEXT("IsolateTransaction", "Changed layer isolation"));
1425 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1427   Объявляет — UE::FSdfLayer Layer = SelectedItem->GetLayer();
1429   Если (IsolatedStage && IsolatedStage.GetRootLayer() == Layer)
1432     Вызывает LayerIsolatedDelegate.Execute(UE::FSdfLayer{})
1434   Иначе
1437     Вызывает LayerIsolatedDelegate.Execute(Layer)
```

<a id="sym-407543"></a>

## SUsdLayersTreeView::CanEditSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1442 · function

```
bool SUsdLayersTreeView::CanEditSelectedLayer() const
```

AST · строки 1442–1458

```
1444 Объявляет — bool bHasEditableLayer = false;
1446 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1448 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1450   Если (SelectedItem->CanEditLayer())
1452     Записывает в bHasEditableLayer значение true
1453     Выходит из ближайшего цикла или switch — break;
1457 Возвращает bHasEditableLayer
```

<a id="sym-407544"></a>

## SUsdLayersTreeView::OnEditSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1460 · function

```
void SUsdLayersTreeView::OnEditSelectedLayer()
```

AST · строки 1460–1471

```
1462 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1464 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1466   Если (SelectedItem->EditLayer())
1468     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-407545"></a>

## SUsdLayersTreeView::CanMuteSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1473 · function

```
bool SUsdLayersTreeView::CanMuteSelectedLayer() const
```

AST · строки 1473–1491

```
1475 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1477 Если (MySelectedItems.Num() < 1)
1479   Возвращает false
1482 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1484   Если (!SelectedItem->CanMuteLayer())
1486     Возвращает false
1490 Возвращает true
```

<a id="sym-407546"></a>

## SUsdLayersTreeView::OnMuteSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1493 · function

```
void SUsdLayersTreeView::OnMuteSelectedLayer()
```

AST · строки 1493–1520

```
1495 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1496 Если (MySelectedItems.Num() < 1)
1498   Завершает вызов без значения
1501 Объявляет — bool bAnyIsMuted = false;
1502 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1504   Если (SelectedItem->IsLayerMuted())
1506     Записывает в bAnyIsMuted значение true
1507     Выходит из ближайшего цикла или switch — break;
1511 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1513   Если ((bAnyIsMuted && SelectedItem->IsLayerMuted()) || !bAnyIsMuted)
1515     Вызывает UE::USDLayersTreeViewImpl::Private::ToggleMuteOrShowWarning(SelectedItem)
1519 Завершает вызов без значения
```

<a id="sym-407547"></a>

## SUsdLayersTreeView::OnClearSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1522 · function

```
void SUsdLayersTreeView::OnClearSelectedLayers()
```

AST · строки 1522–1650

```
1524 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1528 Объявляет — TArray<UE::FSdfLayerWeak> SelectedLayers;
1529 Вызывает SelectedLayers.Reserve(MySelectedItems.Num())
1531 Объявляет — FString LayerNames;
1532 Объявляет — const FString Separator = TEXT(", ");
1533 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1535   Если (UE::FSdfLayer Layer = SelectedItem->GetLayer())
1537     Вызывает SelectedLayers.Add(Layer)
1538     Обновляет LayerNames операцией += с Layer.GetDisplayName() + Separator
1541 Вызывает LayerNames.RemoveFromEnd(Separator)
1543 Объявляет — TFunction<void()> ClearSelectedLayersInner = [SelectedLayers]() { // This doesn't work very well USD-wise yet, and I don't know how we can possibly undo/redo // clearing a layer like this. We do need a transaction though, as this may trigger the creation // or deletion of UObjects FScopedTransaction Transaction(LOCTEXT("ClearTransaction", "Clear selected layers")); for (UE::FSdfLayerWeak Layer : SelectedLayers) { if (Layer) { Layer.Clear(); } } };
1559 Объявляет — const UUsdProjectSettings* Settings = GetDefault<UUsdProjectSettings>();
1560 Если (Settings && Settings->bShowConfirmationWhenClearingLayers)
1562   Объявляет — static TWeakPtr<SNotificationItem> Notification;
1564   Объявляет — FNotificationInfo Toast(LOCTEXT("ConfirmClearingLayer", "Clearing cannot be undone"));
1565   Записывает в Toast.SubText значение FText::Format( LOCTEXT( "ConfirmClearingLayer_Subtext", "Clearing USD layers cannot be undone.\n\nDo you wish to proceed clearing {0}|plural(one=layer,other=layers) '{1}' ?" ), SelectedLayers.Num(), FText::FromString(LayerNames) )
1573   Записывает в Toast.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
1574   Записывает в Toast.bUseLargeFont значение false
1575   Записывает в Toast.bFireAndForget значение false
1576   Записывает в Toast.FadeOutDuration значение 0.0f
1577   Записывает в Toast.ExpireDuration значение 0.0f
1578   Записывает в Toast.bUseThrobber значение false
1579   Записывает в Toast.bUseSuccessFailIcons значение false
1581   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmClearingLayerOkAll", "Always proceed"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( [ClearSelectedLayersInner]() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>(); Settings->bShowConfirmationWhenClearingLayers = false; Settings->SaveConfig(); ClearSelectedLayersInner(); } } ) )
1602   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmClearingLayerOk", "Proceed"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( [ClearSelectedLayersInner]() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Success); PinnedNotification->ExpireAndFadeout(); ClearSelectedLayersInner(); } } ) )
1619   Вызывает Toast.ButtonDetails.Emplace( LOCTEXT("ConfirmClearingLayerCancel", "Cancel"), FText::GetEmpty(), FSimpleDelegate::CreateLambda( []() { if (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin()) { PinnedNotification->SetCompletionState(SNotificationItem::CS_Fail); PinnedNotification->ExpireAndFadeout(); } } ) )
1635   Если (!Notification.IsValid())
1637     Записывает в Notification значение FSlateNotificationManager::Get().AddNotification(Toast)
1640   Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
1642     Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Pending)
1645 Иначе
1648   Вызывает ClearSelectedLayersInner()
```

<a id="sym-407548"></a>

## SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1544 · function

```
SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821102()
```

Лямбда AST · строки 1544–1557

```
1543 Захват лямбды — [SelectedLayers]
1548 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearTransaction", "Clear selected layers"));
1550 Перебор — for (UE::FSdfLayerWeak Layer : SelectedLayers)
1552   Если (Layer)
1554     Вызывает Layer.Clear()
```

<a id="sym-407549"></a>

## SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1586 · function

```
SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821202()
```

Лямбда AST · строки 1586–1598

```
1585 Захват лямбды — [ClearSelectedLayersInner]
1587 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
1589   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
1590   Вызывает PinnedNotification->ExpireAndFadeout()
1592   Объявляет — UUsdProjectSettings* Settings = GetMutableDefault<UUsdProjectSettings>();
1593   Записывает в Settings->bShowConfirmationWhenClearingLayers значение false
1594   Вызывает Settings->SaveConfig()
1596   Вызывает ClearSelectedLayersInner()
```

<a id="sym-407550"></a>

## SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1607 · function

```
SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821302()
```

Лямбда AST · строки 1607–1615

```
1606 Захват лямбды — [ClearSelectedLayersInner]
1608 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
1610   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Success)
1611   Вызывает PinnedNotification->ExpireAndFadeout()
1613   Вызывает ClearSelectedLayersInner()
```

<a id="sym-407551"></a>

## SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1624 · function

```
SUsdLayersTreeView::OnClearSelectedLayers::__anon23ed0d821402()
```

Лямбда AST · строки 1624–1630

```
1623 Захват лямбды — []
1625 Если (TSharedPtr<SNotificationItem> PinnedNotification = Notification.Pin())
1627   Вызывает PinnedNotification->SetCompletionState(SNotificationItem::CS_Fail)
1628   Вызывает PinnedNotification->ExpireAndFadeout()
```

<a id="sym-407552"></a>

## SUsdLayersTreeView::CanClearSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1652 · function

```
bool SUsdLayersTreeView::CanClearSelectedLayers() const
```

AST · строки 1652–1665

```
1654 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1656 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1658   Если (!SelectedItem->GetLayer().IsEmpty())
1660     Возвращает true
1664 Возвращает false
```

<a id="sym-407553"></a>

## SUsdLayersTreeView::OnReloadSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1667 · function

```
void SUsdLayersTreeView::OnReloadSelectedLayers()
```

AST · строки 1667–1676

```
1669 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReloadLayersTransaction", "Reload selected layers"));
1671 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1672 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1674   Вызывает UE::USDLayersTreeViewImpl::Private::ReloadOrShowWarning(SelectedItem)
```

<a id="sym-407554"></a>

## SUsdLayersTreeView::CanReloadSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1678 · function

```
bool SUsdLayersTreeView::CanReloadSelectedLayers() const
```

AST · строки 1678–1690

```
1680 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1681 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1683   Если (!SelectedItem->CanReload())
1685     Возвращает false
1689 Возвращает true
```

<a id="sym-407555"></a>

## SUsdLayersTreeView::OnSaveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1692 · function

```
void SUsdLayersTreeView::OnSaveSelectedLayers()
```

AST · строки 1692–1704

```
1694 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1696 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1698   Если (SelectedItem->IsLayerDirty())
1700     Объявляет — const bool bForce = true;
1701     Вызывает SelectedItem->GetLayer().Save(bForce)
```

<a id="sym-407556"></a>

## SUsdLayersTreeView::CanSaveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1706 · function

```
bool SUsdLayersTreeView::CanSaveSelectedLayers() const
```

AST · строки 1706–1719

```
1708 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1710 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1712   Если (SelectedItem->IsLayerDirty())
1714     Возвращает true
1718 Возвращает false
```

<a id="sym-407557"></a>

## SUsdLayersTreeView::ExportSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1721 · function

```
void SUsdLayersTreeView::ExportSelectedLayers(const FString & OutputLayerOrDirectory) const
```

AST · строки 1721–1827

```
1723 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1725 Объявляет — TArray<UE::FSdfLayer> LayersToExport;
1726 Вызывает LayersToExport.Reserve(MySelectedItems.Num())
1728 Перебор — for (FUsdLayerViewModelRef SelectedItem : MySelectedItems)
1730   Объявляет — UE::FSdfLayer SelectedLayer = SelectedItem->GetLayer();
1731   Если (!SelectedLayer)
1733     Переходит к следующей итерации — continue;
1736   Вызывает LayersToExport.Add(SelectedLayer)
1739 Объявляет — double StartTime = FPlatformTime::Cycles64();
1740 Объявляет — FString Extension;
1741 Объявляет — FString OutputLayerOrDirectoryCopy = OutputLayerOrDirectory;
1744 Если (LayersToExport.Num() == 1)
1746   Если (OutputLayerOrDirectoryCopy.IsEmpty())
1748     Объявляет — TOptional<FString> UsdFilePath = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Save);
1749     Если (!UsdFilePath.IsSet())
1751       Завершает вызов без значения
1754     Записывает в OutputLayerOrDirectoryCopy значение UsdFilePath.GetValue()
1757   Записывает в StartTime значение FPlatformTime::Cycles64()
1758   Записывает в Extension значение FPaths::GetExtension(OutputLayerOrDirectoryCopy)
1760   Вызывает UE::USDLayersTreeViewImpl::Private::ExportLayerToPath(LayersToExport[0], OutputLayerOrDirectoryCopy)
1763 Иначе
1763   Если (LayersToExport.Num() > 1)
1765     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1766     Если (!DesktopPlatform)
1768       Завершает вызов без значения
1771     Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1772     Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
1776     Если (OutputLayerOrDirectoryCopy.IsEmpty())
1778       Если (!DesktopPlatform->OpenDirectoryDialog( ParentWindowHandle, LOCTEXT("ChooseFolder", "Choose output folder").ToString(), TEXT(""), OutputLayerOrDirectoryCopy ))
1785         Завершает вызов без значения
1787       Записывает в OutputLayerOrDirectoryCopy значение FPaths::ConvertRelativePathToFull(OutputLayerOrDirectoryCopy)
1790     Записывает в StartTime значение FPlatformTime::Cycles64()
1791     Записывает в Extension значение FPaths::GetExtension(LayersToExport[0].GetDisplayName())
1793     Перебор — for (const UE::FSdfLayer& LayerToExport : LayersToExport)
1795       Объявляет — FString TargetFileName = FPaths::GetCleanFilename(LayerToExport.GetRealPath());
1796       Объявляет — FString FullPath = FPaths::Combine(OutputLayerOrDirectoryCopy, TargetFileName);
1797       Объявляет — FString FinalFullPath = FullPath;
1799       Объявляет — uint32 Suffix = 0;
1800       Цикл с условием — while (FPaths::FileExists(FinalFullPath))
1802         Записывает в FinalFullPath значение FString::Printf(TEXT("%s_%u"), *FullPath, Suffix++)
1805       Вызывает UE::USDLayersTreeViewImpl::Private::ExportLayerToPath(LayerToExport, FinalFullPath)
1810 Если (FEngineAnalytics::IsAvailable())
1812   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
1814   Вызывает EventAttributes.Emplace(TEXT("NumLayersExported"), LayersToExport.Num())
1816   Объявляет — bool bAutomated = false;
1817   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
1818   Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), TEXT("ExportSelectedLayers"), bAutomated, ElapsedSeconds, LayersToExport.Num() > 0 ? UsdUtils::GetSdfLayerNumFrames(LayersToExport[0]) : 0, Extension )
```

<a id="sym-407558"></a>

## SUsdLayersTreeView::CanInsertSubLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1829 · function

```
bool SUsdLayersTreeView::CanInsertSubLayer() const
```

AST · строки 1829–1832

```
1831 Возвращает GetSelectedItems().Num() > 0
```

<a id="sym-407559"></a>

## SUsdLayersTreeView::OnAddSubLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1834 · function

```
void SUsdLayersTreeView::OnAddSubLayer()
```

AST · строки 1834–1853

```
1836 Объявляет — TOptional<FString> SubLayerFile = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Composition);
1838 Если (!SubLayerFile)
1840   Завершает вызов без значения
1843 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddExistingSublayerTransaction", "Add existing sublayer"));
1845 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1846 Если (MySelectedItems.Num() > 0)
1848   Объявляет — FUsdLayerViewModelRef SelectedItem = MySelectedItems[0];
1849   Вызывает SelectedItem->AddSubLayer(*SubLayerFile.GetValue())
1852 Вызывает RequestTreeRefresh()
```

<a id="sym-407560"></a>

## SUsdLayersTreeView::OnNewSubLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1855 · function

```
void SUsdLayersTreeView::OnNewSubLayer()
```

AST · строки 1855–1874

```
1857 Объявляет — TOptional<FString> SubLayerFile = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Save);
1859 Если (!SubLayerFile)
1861   Завершает вызов без значения
1864 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNewSublayerTransaction", "Add new sublayer"));
1866 Объявляет — TArray<FUsdLayerViewModelRef> MySelectedItems = GetSelectedItems();
1867 Если (MySelectedItems.Num() > 0)
1869   Объявляет — FUsdLayerViewModelRef SelectedItem = MySelectedItems[0];
1870   Вызывает SelectedItem->NewSubLayer(*SubLayerFile.GetValue())
1873 Вызывает RequestTreeRefresh()
```

<a id="sym-407561"></a>

## SUsdLayersTreeView::CanRemoveLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1876 · function

```
bool SUsdLayersTreeView::CanRemoveLayer(FUsdLayerViewModelRef LayerItem) const
```

AST · строки 1876–1880

```
1879 Возвращает (LayerItem->IsValid() && LayerItem->ParentItem && LayerItem->ParentItem->IsValid())
```

<a id="sym-407562"></a>

## SUsdLayersTreeView::CanRemoveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1882 · function

```
bool SUsdLayersTreeView::CanRemoveSelectedLayers() const
```

AST · строки 1882–1899

```
1884 Объявляет — bool bHasRemovableLayer = false;
1886 Объявляет — TArray<FUsdLayerViewModelRef> SelectedLayers = GetSelectedItems();
1888 Перебор — for (FUsdLayerViewModelRef SelectedLayer : SelectedLayers)
1891   Если (CanRemoveLayer(SelectedLayer))
1893     Записывает в bHasRemovableLayer значение true
1894     Выходит из ближайшего цикла или switch — break;
1898 Возвращает bHasRemovableLayer
```

<a id="sym-407563"></a>

## SUsdLayersTreeView::OnRemoveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1901 · function

```
void SUsdLayersTreeView::OnRemoveSelectedLayers()
```

AST · строки 1901–1936

```
1903 Объявляет — bool bLayerRemoved = false;
1905 Объявляет — TArray<FUsdLayerViewModelRef> SelectedLayers = GetSelectedItems();
1907 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSublayerTransaction", "Remove sublayers"));
1909 Перебор — for (FUsdLayerViewModelRef SelectedLayer : SelectedLayers)
1911   Если (!CanRemoveLayer(SelectedLayer))
1913     Переходит к следующей итерации — continue;
1916   Объявляет — int32 SubLayerIndex = 0;
1917   Перебор — for (FUsdLayerViewModelRef Child : SelectedLayer->ParentItem->Children)
1919     Если (Child->LayerIdentifier == SelectedLayer->LayerIdentifier)
1921       Если (SelectedLayer->ParentItem)
1923         Записывает в bLayerRemoved значение SelectedLayer->ParentItem->RemoveSubLayer(SubLayerIndex)
1925       Выходит из ближайшего цикла или switch — break;
1928     Операция — ++SubLayerIndex
1932 Если (bLayerRemoved)
1934   Вызывает RequestTreeRefresh()
```

<a id="sym-407564"></a>

## SUsdLayersTreeView::RestoreExpansionStates

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1938 · function

```
void SUsdLayersTreeView::RestoreExpansionStates()
```

AST · строки 1938–1966

```
1940 Объявляет — TFunction<void(const FUsdLayerViewModelRef&)> SetExpansionRecursive = [&](const FUsdLayerViewModelRef& Item) { if (Item->IsValid()) { if (bool* bFoundExpansionState = TreeItemExpansionStates.Find(Item->LayerIdentifier)) { SetItemExpansion(Item, *bFoundExpansionState); } // Default to showing everything expanded else { const bool bShouldExpand = true; SetItemExpansion(Item, bShouldExpand); } } for (const FUsdLayerViewModelRef& Child : Item->Children) { SetExpansionRecursive(Child); } };
1962 Перебор — for (const FUsdLayerViewModelRef& RootItem : RootItems)
1964   Вызывает SetExpansionRecursive(RootItem)
```

<a id="sym-407565"></a>

## SUsdLayersTreeView::RestoreExpansionStates::__anon23ed0d821502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.cpp, строка 1941 · function

```
SUsdLayersTreeView::RestoreExpansionStates::__anon23ed0d821502(const FUsdLayerViewModelRef& Item)
```

Лямбда AST · строки 1941–1960

```
1940 Захват лямбды — [&]
1942 Если (Item->IsValid())
1944   Если (bool* bFoundExpansionState = TreeItemExpansionStates.Find(Item->LayerIdentifier))
1946     Вызывает SetItemExpansion(Item, *bFoundExpansionState)
1949   Иначе
1951     Объявляет — const bool bShouldExpand = true;
1952     Вызывает SetItemExpansion(Item, bShouldExpand)
1956 Перебор — for (const FUsdLayerViewModelRef& Child : Item->Children)
1958   Вызывает SetExpansionRecursive(Child)
```

<a id="sym-407566"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLayerIsolated,const UE::FSdfLayer &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLayerIsolated,const UE::FSdfLayer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-407567"></a>

## SUsdLayersTreeView::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 22 · function

```
SUsdLayersTreeView::SLATE_BEGIN_ARGS(SUsdLayersTreeView)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-407568"></a>

## SUsdLayersTreeView::SLATE_EVENT

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 25 · prototype

```
SUsdLayersTreeView::SLATE_EVENT(FOnLayerIsolated,OnLayerIsolated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-407569"></a>

## SUsdLayersTreeView::Refresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 29 · prototype

```
void SUsdLayersTreeView::Refresh(const UE::FUsdStageWeak & NewStage,const UE::FUsdStageWeak & IsolatedStage={},bool bResync=false)
```

[Разбор связанной реализации](symbols-0408.md#sym-407521)

<a id="sym-407570"></a>

## SUsdLayersTreeView::OnRowDragDetected

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 32 · prototype

```
FReply SUsdLayersTreeView::OnRowDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407522)

Комментарий исходника

```
Drag and drop interface for our rows
```

<a id="sym-407571"></a>

## SUsdLayersTreeView::OnRowDragLeave

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 33 · prototype

```
void SUsdLayersTreeView::OnRowDragLeave(const FDragDropEvent & Event)
```

[Разбор связанной реализации](symbols-0408.md#sym-407523)

<a id="sym-407572"></a>

## SUsdLayersTreeView::OnRowCanAcceptDrop

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 34 · prototype

```
TOptional<EItemDropZone> SUsdLayersTreeView::OnRowCanAcceptDrop(const FDragDropEvent & Event,EItemDropZone Zone,FUsdLayerViewModelRef Item)
```

[Разбор связанной реализации](symbols-0408.md#sym-407526)

<a id="sym-407573"></a>

## SUsdLayersTreeView::OnRowAcceptDrop

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 35 · prototype

```
FReply SUsdLayersTreeView::OnRowAcceptDrop(const FDragDropEvent & Event,EItemDropZone Zone,FUsdLayerViewModelRef Item)
```

[Разбор связанной реализации](symbols-0408.md#sym-407527)

<a id="sym-407574"></a>

## SUsdLayersTreeView::GetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 38 · prototype

```
TArray<UE::FSdfLayer> SUsdLayersTreeView::GetSelectedLayers() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407528)

<a id="sym-407575"></a>

## SUsdLayersTreeView::SetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 39 · prototype

```
void SUsdLayersTreeView::SetSelectedLayers(const TArray<UE::FSdfLayer> & NewSelection)
```

[Разбор связанной реализации](symbols-0408.md#sym-407529)

<a id="sym-407576"></a>

## SUsdLayersTreeView::ExportSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 41 · prototype

```
void SUsdLayersTreeView::ExportSelectedLayers(const FString & OutputDirectory={}) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407557)

<a id="sym-407577"></a>

## SUsdLayersTreeView::GetStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 43 · function

```
const UE::FUsdStageWeak & SUsdLayersTreeView::GetStage() const
```

Границы Ctags · строки 43–46

```
45 Возвращает UsdStage
```

<a id="sym-407578"></a>

## SUsdLayersTreeView::OnGenerateRow

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 49 · prototype

```
TSharedRef<ITableRow> SUsdLayersTreeView::OnGenerateRow(FUsdLayerViewModelRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0408.md#sym-407531)

<a id="sym-407579"></a>

## SUsdLayersTreeView::OnGetChildren

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 50 · prototype

```
void SUsdLayersTreeView::OnGetChildren(FUsdLayerViewModelRef InParent,TArray<FUsdLayerViewModelRef> & OutChildren) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407532)

<a id="sym-407580"></a>

## SUsdLayersTreeView::SetupColumns

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 52 · prototype

```
void SUsdLayersTreeView::SetupColumns()
```

[Разбор связанной реализации](symbols-0408.md#sym-407534)

<a id="sym-407581"></a>

## SUsdLayersTreeView::BuildUsdLayersEntries

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 54 · prototype

```
void SUsdLayersTreeView::BuildUsdLayersEntries()
```

[Разбор связанной реализации](symbols-0408.md#sym-407533)

<a id="sym-407582"></a>

## SUsdLayersTreeView::ConstructLayerContextMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 56 · prototype

```
TSharedPtr<SWidget> SUsdLayersTreeView::ConstructLayerContextMenu()
```

[Разбор связанной реализации](symbols-0408.md#sym-407535)

<a id="sym-407583"></a>

## SUsdLayersTreeView::CanIsolateSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 58 · prototype

```
bool SUsdLayersTreeView::CanIsolateSelectedLayer() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407541)

<a id="sym-407584"></a>

## SUsdLayersTreeView::OnIsolateSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 59 · prototype

```
void SUsdLayersTreeView::OnIsolateSelectedLayer()
```

[Разбор связанной реализации](symbols-0408.md#sym-407542)

<a id="sym-407585"></a>

## SUsdLayersTreeView::CanEditSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 61 · prototype

```
bool SUsdLayersTreeView::CanEditSelectedLayer() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407543)

<a id="sym-407586"></a>

## SUsdLayersTreeView::OnEditSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 62 · prototype

```
void SUsdLayersTreeView::OnEditSelectedLayer()
```

[Разбор связанной реализации](symbols-0408.md#sym-407544)

<a id="sym-407587"></a>

## SUsdLayersTreeView::CanMuteSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 64 · prototype

```
bool SUsdLayersTreeView::CanMuteSelectedLayer() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407545)

<a id="sym-407588"></a>

## SUsdLayersTreeView::OnMuteSelectedLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 65 · prototype

```
void SUsdLayersTreeView::OnMuteSelectedLayer()
```

[Разбор связанной реализации](symbols-0408.md#sym-407546)

<a id="sym-407589"></a>

## SUsdLayersTreeView::OnClearSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 67 · prototype

```
void SUsdLayersTreeView::OnClearSelectedLayers()
```

[Разбор связанной реализации](symbols-0408.md#sym-407547)

<a id="sym-407590"></a>

## SUsdLayersTreeView::CanClearSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 68 · prototype

```
bool SUsdLayersTreeView::CanClearSelectedLayers() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407552)

<a id="sym-407591"></a>

## SUsdLayersTreeView::OnReloadSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 70 · prototype

```
void SUsdLayersTreeView::OnReloadSelectedLayers()
```

[Разбор связанной реализации](symbols-0408.md#sym-407553)

<a id="sym-407592"></a>

## SUsdLayersTreeView::CanReloadSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 71 · prototype

```
bool SUsdLayersTreeView::CanReloadSelectedLayers() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407554)

<a id="sym-407593"></a>

## SUsdLayersTreeView::OnSaveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 73 · prototype

```
void SUsdLayersTreeView::OnSaveSelectedLayers()
```

[Разбор связанной реализации](symbols-0408.md#sym-407555)

<a id="sym-407594"></a>

## SUsdLayersTreeView::CanSaveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 74 · prototype

```
bool SUsdLayersTreeView::CanSaveSelectedLayers() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407556)

<a id="sym-407595"></a>

## SUsdLayersTreeView::CanInsertSubLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 76 · prototype

```
bool SUsdLayersTreeView::CanInsertSubLayer() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407558)

<a id="sym-407596"></a>

## SUsdLayersTreeView::OnAddSubLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 77 · prototype

```
void SUsdLayersTreeView::OnAddSubLayer()
```

[Разбор связанной реализации](symbols-0408.md#sym-407559)

<a id="sym-407597"></a>

## SUsdLayersTreeView::OnNewSubLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 78 · prototype

```
void SUsdLayersTreeView::OnNewSubLayer()
```

[Разбор связанной реализации](symbols-0408.md#sym-407560)

<a id="sym-407598"></a>

## SUsdLayersTreeView::CanRemoveLayer

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 80 · prototype

```
bool SUsdLayersTreeView::CanRemoveLayer(FUsdLayerViewModelRef LayerItem) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407561)

<a id="sym-407599"></a>

## SUsdLayersTreeView::CanRemoveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 81 · prototype

```
bool SUsdLayersTreeView::CanRemoveSelectedLayers() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407562)

<a id="sym-407600"></a>

## SUsdLayersTreeView::OnRemoveSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 82 · prototype

```
void SUsdLayersTreeView::OnRemoveSelectedLayers()
```

[Разбор связанной реализации](symbols-0408.md#sym-407563)

<a id="sym-407601"></a>

## SUsdLayersTreeView::RestoreExpansionStates

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDLayersTreeView.h, строка 84 · prototype

```
void SUsdLayersTreeView::RestoreExpansionStates()
```

[Разбор связанной реализации](symbols-0408.md#sym-407564)

<a id="sym-407602"></a>

## SUsdPrimInfo::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.cpp, строка 18 · function

```
void SUsdPrimInfo::Construct(const FArguments & InArgs)
```

AST · строки 18–99

```
21 Объявляет — auto MakeListViewGetter = [](auto ListViewSharedPtrPtr) -> TAttribute<float> { return TAttribute<float>::Create(TAttribute<float>::FGetter::CreateLambda( [ListViewSharedPtrPtr]() { if (ListViewSharedPtrPtr && (*ListViewSharedPtrPtr) && (*ListViewSharedPtrPtr)->GetItems().Num() > 0) { return 0.5f; } return 0.0f; } )); };
37 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(PropertiesList, SUsdObjectFieldList) .NameColumnText(LOCTEXT("NameColumnText", "Name")) .OnSelectionChanged_Lambda([this](const TSharedPtr<FUsdObjectFieldViewModel>& NewSelection, ESelectInfo::Type SelectionType) { // Display property metadata if we have exactly one selected TArray<FString> SelectedFields = PropertiesList->GetSelectedFieldNames(); if (PropertiesList && SelectedFields.Num() == 1 && NewSelection && (NewSelection->Type == EObjectFieldType::Attribute || NewSelection->Type == EObjectFieldType::Relationship) ) { PropertyMetadataPanel->SetObjectPath( PropertiesList->GetUsdStage(), *(FString{PropertiesList->GetObjectPath()} + "." + SelectedFields[0]) ); PropertyMetadataPanel->SetVisibility(EVisibility::Visible); } else { PropertyMetadataPanel->SetObjectPath({}, TEXT("")); PropertyMetadataPanel->SetVisibility(EVisibility::Collapsed); } }) ] +SVerticalBox::Slot() .FillHeight(MakeListViewGetter(&PropertyMetadataPanel)) [ SAssignNew(PropertyMetadataPanel, SUsdObjectFieldList) .NameColumnText_Lambda([this]() -> FText { FString PropertyName = FPaths::GetExtension(PropertyMetadataPanel->GetObjectPath()); return FText::FromString(FString::Printf(TEXT("%s metadata"), *PropertyName)); }) .Visibility(EVisibility::Collapsed) ] +SVerticalBox::Slot() .FillHeight(MakeListViewGetter(&IntegrationsPanel)) [ SAssignNew(IntegrationsPanel, SUsdIntegrationsPanel) ] +SVerticalBox::Slot() .FillHeight(MakeListViewGetter(&VariantsList)) [ SAssignNew(VariantsList, SVariantsList) ] +SVerticalBox::Slot() .FillHeight(MakeListViewGetter(&ReferencesList)) [ SAssignNew(ReferencesList, SUsdReferencesList) ] ]
```

<a id="sym-407603"></a>

## SUsdPrimInfo::Construct::__anonccc739ab0102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.cpp, строка 22 · function

```
TAttribute<float> SUsdPrimInfo::Construct::__anonccc739ab0102(auto ListViewSharedPtrPtr)
```

Лямбда AST · строки 22–34

```
21 Захват лямбды — []
23 Возвращает TAttribute<float>::Create(TAttribute<float>::FGetter::CreateLambda( [ListViewSharedPtrPtr]() { if (ListViewSharedPtrPtr && (*ListViewSharedPtrPtr) && (*ListViewSharedPtrPtr)->GetItems().Num() > 0) { return 0.5f; } return 0.0f; } ))
```

<a id="sym-407604"></a>

## SUsdPrimInfo::Construct::__anonccc739ab0102::__anonccc739ab0202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.cpp, строка 25 · function

```
SUsdPrimInfo::Construct::__anonccc739ab0102::__anonccc739ab0202()
```

Лямбда AST · строки 25–32

```
24 Захват лямбды — [ListViewSharedPtrPtr]
26 Если (ListViewSharedPtrPtr && (*ListViewSharedPtrPtr) && (*ListViewSharedPtrPtr)->GetItems().Num() > 0)
28   Возвращает 0.5f
31 Возвращает 0.0f
```

<a id="sym-407605"></a>

## SUsdPrimInfo::Construct::__anonccc739ab0302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.cpp, строка 47 · function

```
SUsdPrimInfo::Construct::__anonccc739ab0302(const TSharedPtr<FUsdObjectFieldViewModel>& NewSelection, ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 47–65

```
46 Захват лямбды — [this]
49 Объявляет — TArray<FString> SelectedFields = PropertiesList->GetSelectedFieldNames();
50 Если (PropertiesList && SelectedFields.Num() == 1 && NewSelection && (NewSelection->Type == EObjectFieldType::Attribute || NewSelection->Type == EObjectFieldType::Relationship) )
54   Вызывает PropertyMetadataPanel->SetObjectPath( PropertiesList->GetUsdStage(), *(FString{PropertiesList->GetObjectPath()} + "." + SelectedFields[0]) )
58   Вызывает PropertyMetadataPanel->SetVisibility(EVisibility::Visible)
60 Иначе
62   Вызывает PropertyMetadataPanel->SetObjectPath({}, TEXT(""))
63   Вызывает PropertyMetadataPanel->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-407606"></a>

## SUsdPrimInfo::Construct::__anonccc739ab0402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.cpp, строка 73 · function

```
FText SUsdPrimInfo::Construct::__anonccc739ab0402()
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Объявляет — FString PropertyName = FPaths::GetExtension(PropertyMetadataPanel->GetObjectPath());
75 Возвращает FText::FromString(FString::Printf(TEXT("%s metadata"), *PropertyName))
```

<a id="sym-407607"></a>

## SUsdPrimInfo::SetPrimPath

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.cpp, строка 101 · function

```
void SUsdPrimInfo::SetPrimPath(const UE::FUsdStageWeak & UsdStage,const TCHAR * PrimPath)
```

AST · строки 101–148

```
103 Если (PropertiesList)
105   Объявляет — TArray<FString> OldSelectedProperties = PropertiesList->GetSelectedFieldNames();
106   Объявляет — TArray<FString> OldSelectedPropertyMetadata = PropertyMetadataPanel->GetSelectedFieldNames();
110   Вызывает PropertiesList->SetObjectPath(UsdStage, PrimPath)
115   Вызывает PropertiesList->SetSelectedFieldNames(OldSelectedProperties)
116   Объявляет — TArray<FString> NewSelectedProperties = PropertiesList->GetSelectedFieldNames();
122   Если (OldSelectedProperties.Num() != NewSelectedProperties.Num() || NewSelectedProperties.Num() != 1)
124     Вызывает PropertyMetadataPanel->SetObjectPath({}, TEXT(""))
125     Вызывает PropertyMetadataPanel->SetVisibility(EVisibility::Collapsed)
127   Иначе
130     Вызывает PropertyMetadataPanel->SetSelectedFieldNames(OldSelectedPropertyMetadata)
134 Если (IntegrationsPanel)
136   Вызывает IntegrationsPanel->SetPrimPath(UsdStage, PrimPath)
139 Если (VariantsList)
141   Вызывает VariantsList->SetPrimPath(UsdStage, PrimPath)
144 Если (ReferencesList)
146   Вызывает ReferencesList->SetPrimPath(UsdStage, PrimPath)
```

<a id="sym-407608"></a>

## SUsdPrimInfo::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.h, строка 15 · function

```
SUsdPrimInfo::SLATE_BEGIN_ARGS(SUsdPrimInfo)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-407609"></a>

## SUsdPrimInfo::SLATE_END_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.h, строка 18 · prototype

```
SUsdPrimInfo::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-407610"></a>

## SUsdPrimInfo::SetPrimPath

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDPrimInfo.h, строка 21 · prototype

```
void SUsdPrimInfo::SetPrimPath(const UE::FUsdStageWeak & UsdStage,const TCHAR * PrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407607)

<a id="sym-407611"></a>

## SUsdSaveDialog::ShowDialog

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 27 · function

```
TArray<FUsdSaveDialogRowData> SUsdSaveDialog::ShowDialog(const TArray<FUsdSaveDialogRowData> & InRows,const FText & WindowTitle,const FText & DescriptionText,bool * OutShouldSave,bool * OutShouldPromptAgain)
```

AST · строки 27–76

```
36 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D{900, 500}) .SizingRule(ESizingRule::UserSized);
41 Объявляет — TSharedPtr<SUsdSaveDialog> SaveDialogWidget;
42 Вызывает Window->SetContent( SAssignNew(SaveDialogWidget, SUsdSaveDialog) .Rows(InRows) .WidgetWindow(Window) .DescriptionText(DescriptionText) )
49 Вызывает Window->SetWidgetToFocusOnActivate(SaveDialogWidget)
51 Вызывает GEditor->EditorAddModalWindow(Window)
53 Объявляет — TArray<FUsdSaveDialogRowData> Result;
55 Если (SaveDialogWidget->ShouldSave())
57   Объявляет — const TArray<TSharedPtr<FUsdSaveDialogRowData>>& SharedRows = SaveDialogWidget->Rows;
58   Вызывает Result.Reserve(SharedRows.Num())
59   Перебор — for (const TSharedPtr<FUsdSaveDialogRowData>& SharedRow : SharedRows)
61     Вызывает Result.Add(*SharedRow)
65 Если (OutShouldSave)
67   Записывает в *OutShouldSave значение SaveDialogWidget->ShouldSave()
70 Если (OutShouldPromptAgain)
72   Записывает в *OutShouldPromptAgain значение SaveDialogWidget->ShouldPromptAgain()
75 Возвращает Result
```

<a id="sym-407612"></a>

## SUsdSaveDialog::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 78 · function

```
void SUsdSaveDialog::Construct(const FArguments & InArgs)
```

AST · строки 78–226

```
81 Объявляет — TArray<TSharedPtr<FUsdSaveDialogRowData>> SharedRows;
82 Вызывает SharedRows.Reserve(InArgs._Rows.Num())
83 Перебор — for (const FUsdSaveDialogRowData& RawRow : InArgs._Rows)
85   Вызывает SharedRows.Add(MakeShared<FUsdSaveDialogRowData>(RawRow))
88 Записывает в Rows значение SharedRows
89 Записывает в Window значение InArgs._WidgetWindow
91 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow);
93 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(UE::UsdSaveDialog::Private::CheckboxColumn) [ SNew(SBox) .Padding(FMargin(6,3,6,3)) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { ECheckBoxState Result = ECheckBoxState::Checked; for (TSharedPtr<FUsdSaveDialogRowData>& Row : Rows) { if (!Row->bSaveLayer) { // Follow logic within SPackagesDialog::GetToggleSelectedState: // If any of them is unchecked, treat them all as unchecked so that the first // click on the toggle all checkbox checks them Result = ECheckBoxState::Unchecked; } } return Result; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { for (TSharedPtr<FUsdSaveDialogRowData>& Row : Rows) { Row->bSaveLayer = NewState == ECheckBoxState::Checked; } }) ] ] .FixedWidth(38.0f) )
129 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(UE::UsdSaveDialog::Private::IdentifierColumn) .DefaultLabel(LOCTEXT("IdentifierColumnLabel", "Identifier")) .FillWidth(4.0f) )
134 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(UE::UsdSaveDialog::Private::UsedByStagesColumn) .DefaultLabel(LOCTEXT("UsedByStagesColumnLabel", "Used by stages")) .FillWidth(1.0f) )
139 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(UE::UsdSaveDialog::Private::UsedByActorsColumn) .DefaultLabel(LOCTEXT("UsedByActorsColumnLabel", "Used by actors")) .FillWidth(1.0f) )
144 Объявляет — const bool bAccept = true;
145 Объявляет — const bool bCancel = false;
147 Объявляет — TSharedPtr< SHorizontalBox > ButtonsBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0) [ SNew(SCheckBox) .IsChecked(false) // If we're showing the prompt we know we have this unchecked
			.OnCheckStateChanged_Lambda([this](ECheckBoxState NewState)
			{
				bPromptAgain = (NewState == ECheckBoxState::Unchecked);
			})
			[
				SNew(STextBlock)
				.Text(LOCTEXT("DontPromptAgainText", "Don't prompt again"))
				.AutoWrapText(true)
			]
		]
		+SHorizontalBox::Slot()
		.AutoWidth()
		.Padding(5, 0)
		[
			SNew(SButton)
			.ButtonStyle(&FAppStyle::Get(), "PrimaryButton")
			.TextStyle(&FAppStyle::Get(), "PrimaryButtonText")
			.Text(LOCTEXT("SaveSelectedText", "Save selected"))
			.ToolTipText(LOCTEXT("SaveSelectedToolTip", "Saves the selected layers to disk"))
			.HAlign(HAlign_Right)
			.VAlign(VAlign_Center)
			.OnClicked(this, &SUsdSaveDialog::Close, bAccept)
		]
		+SHorizontalBox::Slot()
		.AutoWidth()
		.Padding(5, 0)
		[
			SNew(SButton)
			.ButtonStyle(&FAppStyle::Get(), "Button")
			.TextStyle(&FAppStyle::Get(), "ButtonText")
			.Text(LOCTEXT("SaveNoneText", "Don't save layers"))
			.ToolTipText(LOCTEXT("SaveNoneToolTip", "Proceed with the Unreal save, but don't save any USD layer")) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .OnClicked(this, &SUsdSaveDialog::Close, bCancel) ];
191 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f,0.0f,0.0f,8.0f) [ SNew(STextBlock) .Text(InArgs._DescriptionText) .AutoWrapText(true) ] +SVerticalBox::Slot() .FillHeight(0.8) [ SNew(SListView< TSharedPtr<FUsdSaveDialogRowData> >) .ListItemsSource(&Rows) .OnGenerateRow(this, &SUsdSaveDialog::OnGenerateListRow) .HeaderRow(HeaderRowWidget) .SelectionMode(ESelectionMode::None) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ ButtonsBox.ToSharedRef() ] ] ]
```

<a id="sym-407613"></a>

## SUsdSaveDialog::Construct::__anon924bdfc60102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 102 · function

```
ECheckBoxState SUsdSaveDialog::Construct::__anon924bdfc60102()
```

Лямбда AST · строки 102–117

```
101 Захват лямбды — [this]
103 Объявляет — ECheckBoxState Result = ECheckBoxState::Checked;
105 Перебор — for (TSharedPtr<FUsdSaveDialogRowData>& Row : Rows)
107   Если (!Row->bSaveLayer)
112     Записывает в Result значение ECheckBoxState::Unchecked
116 Возвращает Result
```

<a id="sym-407614"></a>

## SUsdSaveDialog::Construct::__anon924bdfc60202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 119 · function

```
SUsdSaveDialog::Construct::__anon924bdfc60202(ECheckBoxState NewState)
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [this]
120 Перебор — for (TSharedPtr<FUsdSaveDialogRowData>& Row : Rows)
122   Записывает в Row->bSaveLayer значение NewState == ECheckBoxState::Checked
```

<a id="sym-407615"></a>

## SUsdSaveDialog::Construct::__anon924bdfc60302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 155 · function

```
SUsdSaveDialog::Construct::__anon924bdfc60302(ECheckBoxState NewState)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [this]
156 Записывает в bPromptAgain значение (NewState == ECheckBoxState::Unchecked)
```

<a id="sym-407616"></a>

## SUsdSaveDialog::SupportsKeyboardFocus

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 228 · function

```
bool SUsdSaveDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–231

```
230 Возвращает true
```

<a id="sym-407617"></a>

## SUsdSaveDialog::OnKeyDown

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 233 · function

```
FReply SUsdSaveDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 233–245

```
235 Если (InKeyEvent.GetKey() == EKeys::Escape)
238   Записывает в bPromptAgain значение true
240   Объявляет — const bool bShouldProceed = false;
241   Возвращает Close(bShouldProceed)
244 Возвращает FReply::Unhandled()
```

<a id="sym-407618"></a>

## SUsdSaveDialogRow::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 250 · function

```
SUsdSaveDialogRow::SLATE_BEGIN_ARGS(SUsdSaveDialogRow)
```

AST · строки 250–252

```
251 Пустое тело функции.
```

<a id="sym-407619"></a>

## SUsdSaveDialogRow::SLATE_ARGUMENT

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 253 · function

```
SUsdSaveDialogRow::SLATE_ARGUMENT(TSharedPtr<FUsdSaveDialogRowData>,Item)
```

Границы Ctags · строки 253–261

```
258 Записывает в Item значение InArgs._Item
260 Вызывает SMultiColumnTableRow<TSharedPtr<FUsdSaveDialogRowData>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-407620"></a>

## SUsdSaveDialogRow::GenerateWidgetForColumn

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 263 · function

```
TSharedRef<SWidget> SUsdSaveDialogRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 263–359

```
265 Объявляет — TSharedRef<SWidget> ItemContentWidget = SNullWidget::NullWidget;
268 Если (ColumnName == UE::UsdSaveDialog::Private::CheckboxColumn)
270   Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(10, 3, 6, 3)) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { if (Item) { return Item->bSaveLayer ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (Item) { Item->bSaveLayer = NewState == ECheckBoxState::Checked; } }) ]
295 Иначе
295   Если (ColumnName == UE::UsdSaveDialog::Private::IdentifierColumn)
297     Если (Item && Item->Layer)
299       Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3, 3, 3, 3) [ SNew(STextBlock) .Text(FText::FromString(Item->Layer.GetIdentifier())) ]
308   Иначе
308     Если (ColumnName == UE::UsdSaveDialog::Private::UsedByStagesColumn)
310       Если (Item)
312         Объявляет — FString Text;
313         Перебор — for (const UE::FUsdStageWeak& Stage : Item->ConsumerStages)
315           Если (Stage)
317             Обновляет Text операцией += с Stage.GetRootLayer().GetDisplayName() + TEXT(", ")
320         Вызывает Text.RemoveFromEnd(TEXT(", "))
322         Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3, 3, 3, 3) [ SNew(STextBlock) .Text(FText::FromString(Text)) ]
331     Иначе
331       Если (ColumnName == UE::UsdSaveDialog::Private::UsedByActorsColumn)
333         Если (Item)
335           Объявляет — FString Text;
336           Объявляет — FString Delimiter = TEXT(", ");
338           Перебор — for (const AUsdStageActor* Actor : Item->ConsumerActors)
340             Если (Actor)
342               Обновляет Text операцией += с Actor->GetActorLabel() + Delimiter
345           Вызывает Text.RemoveFromEnd(Delimiter)
347           Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3, 3, 3, 3) [ SNew(STextBlock) .Text(FText::FromString(Text)) ]
358 Возвращает ItemContentWidget
```

<a id="sym-407621"></a>

## SUsdSaveDialogRow::GenerateWidgetForColumn::__anon924bdfc60402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 276 · function

```
ECheckBoxState SUsdSaveDialogRow::GenerateWidgetForColumn::__anon924bdfc60402()
```

Лямбда AST · строки 276–285

```
275 Захват лямбды — [this]
277 Если (Item)
279   Возвращает Item->bSaveLayer ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
284 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-407622"></a>

## SUsdSaveDialogRow::GenerateWidgetForColumn::__anon924bdfc60502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 287 · function

```
SUsdSaveDialogRow::GenerateWidgetForColumn::__anon924bdfc60502(ECheckBoxState NewState)
```

Лямбда AST · строки 287–292

```
286 Захват лямбды — [this]
288 Если (Item)
290   Записывает в Item->bSaveLayer значение NewState == ECheckBoxState::Checked
```

<a id="sym-407623"></a>

## SUsdSaveDialog::OnGenerateListRow

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 365 · function

```
TSharedRef<ITableRow> SUsdSaveDialog::OnGenerateListRow(TSharedPtr<FUsdSaveDialogRowData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 365–368

```
367 Возвращает SNew(SUsdSaveDialogRow, OwnerTable).Item(Item)
```

<a id="sym-407624"></a>

## SUsdSaveDialog::Close

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.cpp, строка 370 · function

```
FReply SUsdSaveDialog::Close(bool bInProceed)
```

AST · строки 370–380

```
372 Записывает в bProceed значение bInProceed
374 Если (Window.IsValid())
376   Вызывает Window.Pin()->RequestDestroyWindow()
379 Возвращает FReply::Handled()
```

<a id="sym-407625"></a>

## SUsdSaveDialog::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 28 · function

```
SUsdSaveDialog::SLATE_BEGIN_ARGS(SUsdSaveDialog)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-407626"></a>

## SUsdSaveDialog::SLATE_ARGUMENT

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 31 · prototype

```
SUsdSaveDialog::SLATE_ARGUMENT(TArray<FUsdSaveDialogRowData>,Rows)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-407627"></a>

## SUsdSaveDialog::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 45 · prototype

```
void SUsdSaveDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0408.md#sym-407612)

<a id="sym-407628"></a>

## SUsdSaveDialog::ShouldSave

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 46 · function

```
bool SUsdSaveDialog::ShouldSave() const
```

AST · строки 46–49

```
48 Возвращает bProceed
```

<a id="sym-407629"></a>

## SUsdSaveDialog::ShouldPromptAgain

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 50 · function

```
bool SUsdSaveDialog::ShouldPromptAgain() const
```

AST · строки 50–53

```
52 Возвращает bPromptAgain
```

<a id="sym-407630"></a>

## SUsdSaveDialog::SupportsKeyboardFocus

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 56 · prototype

```
bool SUsdSaveDialog::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407616)

<a id="sym-407631"></a>

## SUsdSaveDialog::OnKeyDown

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 57 · prototype

```
FReply SUsdSaveDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407617)

<a id="sym-407632"></a>

## SUsdSaveDialog::OnGenerateListRow

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 59 · prototype

```
TSharedRef<ITableRow> SUsdSaveDialog::OnGenerateListRow(TSharedPtr<FUsdSaveDialogRowData> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0408.md#sym-407623)

<a id="sym-407633"></a>

## SUsdSaveDialog::Close

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDSaveDialog.h, строка 61 · prototype

```
FReply SUsdSaveDialog::Close(bool bProceed)
```

[Разбор связанной реализации](symbols-0408.md#sym-407624)

<a id="sym-407634"></a>

## SUSDStageImpl::AppendAllExternalReferences

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 67 · function

```
void SUSDStageImpl::AppendAllExternalReferences(TArray<UE::FSdfLayer> & AllLayers)
```

AST · строки 67–102

```
70 Ветка препроцессора — #if PLATFORM_LINUX
71   Объявляет — UsdUtils::FCaseSensitiveStringSet LoadedLayers;
72   Ветка препроцессора — #else
73     Объявляет — TSet<FString> LoadedLayers;
76 Вызывает LoadedLayers.Reserve(AllLayers.Num())
77 Перебор — for (const UE::FSdfLayer& Layer : AllLayers)
79   Объявляет — FString LayerPath = Layer.GetRealPath();
80   Вызывает FPaths::NormalizeFilename(LayerPath)
81   Вызывает LoadedLayers.Add(LayerPath)
84 Цикл — for (int32 Index = 0; Index < AllLayers.Num(); ++Index)
86   Объявляет — UE::FSdfLayer& Layer = AllLayers[Index];
88   Объявляет — TArray<UE::FSdfLayer> NewLayers;
89   Перебор — for (const FString& AssetDependency : Layer.GetCompositionAssetDependencies())
91     Объявляет — FString AbsoluteReference = Layer.ComputeAbsolutePath(AssetDependency);
92     Вызывает FPaths::NormalizeFilename(AbsoluteReference)
94     Если (!LoadedLayers.Contains(AbsoluteReference))
96       Вызывает NewLayers.Add(UE::FSdfLayer::FindOrOpen(*AbsoluteReference))
97       Вызывает LoadedLayers.Add(AbsoluteReference)
100   Вызывает AllLayers.Append(NewLayers)
```

<a id="sym-407635"></a>

## SUSDStageImpl::SelectGeneratedComponentsAndActors

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 104 · function

```
void SUSDStageImpl::SelectGeneratedComponentsAndActors(AUsdStageActor * StageActor,const TArray<FString> & PrimPaths)
```

AST · строки 104–167

```
106 Если (!StageActor)
108   Завершает вызов без значения
111 Объявляет — TSet<USceneComponent*> ComponentsToSelect;
112 Перебор — for (const FString& PrimPath : PrimPaths)
114   Если (USceneComponent* GeneratedComponent = StageActor->GetGeneratedComponent(PrimPath))
116     Вызывает ComponentsToSelect.Add(GeneratedComponent)
120 Объявляет — TSet<AActor*> ActorsToSelect;
121 Цикл — for (TSet<USceneComponent*>::TIterator It(ComponentsToSelect); It; ++It)
123   Если (AActor* Owner = (*It)->GetOwner())
126     Вызывает ActorsToSelect.Add(Owner)
132     Если (*It == Owner->GetRootComponent())
134       Вызывает It.RemoveCurrent()
140 Если (ActorsToSelect.Num() == 0 && ComponentsToSelect.Num() == 0)
142   Завершает вызов без значения
147 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
149   Вызывает SelectedActors->DeselectAll(AActor::StaticClass())
151 Если (USelection* SelectedComponents = GEditor->GetSelectedComponents())
153   Вызывает SelectedComponents->DeselectAll(UActorComponent::StaticClass())
156 Объявляет — const bool bSelected = true;
157 Объявляет — const bool bNotifySelectionChanged = true;
158 Перебор — for (AActor* Actor : ActorsToSelect)
160   Вызывает GEditor->SelectActor(Actor, bSelected, bNotifySelectionChanged)
163 Перебор — for (USceneComponent* Component : ComponentsToSelect)
165   Вызывает GEditor->SelectComponent(Component, bSelected, bNotifySelectionChanged)
```

<a id="sym-407636"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::FStageNameOutlinerColumn

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 172 · function

```
SUSDStageImpl::FStageNameOutlinerColumn::FStageNameOutlinerColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 172–175

```
173 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
174 Пустое тело функции.
```

<a id="sym-407637"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::~FStageNameOutlinerColumn

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 177 · function

```
SUSDStageImpl::FStageNameOutlinerColumn::~FStageNameOutlinerColumn()
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-407638"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::GetID

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 180 · function

```
FName SUSDStageImpl::FStageNameOutlinerColumn::GetID()
```

AST · строки 180–184

```
182 Объявляет — static FName ID("Stage");
183 Возвращает ID
```

<a id="sym-407639"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::GetStageForItem

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 185 · function

```
FString SUSDStageImpl::FStageNameOutlinerColumn::GetStageForItem(const ISceneOutlinerTreeItem * Item)
```

AST · строки 185–202

```
187 Если (Item)
189   Если (const FActorTreeItem* ActorTreeItem = Item->CastTo<FActorTreeItem>())
191     Если (const AUsdStageActor* StageActor = Cast<const AUsdStageActor>(ActorTreeItem->Actor.Get()))
193       Если (const UE::FUsdStage& Stage = StageActor->GetUsdStage())
195         Возвращает Stage.GetRootLayer().GetDisplayName()
201 Возвращает {}
```

<a id="sym-407640"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::GetColumnID

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 205 · function

```
FName SUSDStageImpl::FStageNameOutlinerColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает GetID()
```

<a id="sym-407641"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::ConstructHeaderRowColumn

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 209 · function

```
SHeaderRow::FColumn::FArguments SUSDStageImpl::FStageNameOutlinerColumn::ConstructHeaderRowColumn()
```

AST · строки 209–212

```
211 Возвращает SHeaderRow::Column(FName(TEXT("Stage")))
```

<a id="sym-407642"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::ConstructRowWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 213 · function

```
const TSharedRef<SWidget> SUSDStageImpl::FStageNameOutlinerColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 213–217

```
216 Возвращает SNew(STextBlock).Text(FText::FromString(GetStageForItem(&TreeItem.Get())))
```

<a id="sym-407643"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::SupportsSorting

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 218 · function

```
bool SUSDStageImpl::FStageNameOutlinerColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–221

```
220 Возвращает true
```

<a id="sym-407644"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::SortItems

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 222 · function

```
void SUSDStageImpl::FStageNameOutlinerColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 222–247

```
224 Если (SortMode == EColumnSortMode::Ascending)
226   Вызывает OutItems.Sort( [](const FSceneOutlinerTreeItemPtr& First, const FSceneOutlinerTreeItemPtr& Second) { const ISceneOutlinerTreeItem* FirstPtr = First.Get(); const ISceneOutlinerTreeItem* SecondPtr = Second.Get(); return GetStageForItem(FirstPtr) < GetStageForItem(SecondPtr); } )
236 Если (SortMode == EColumnSortMode::Descending)
238   Вызывает OutItems.Sort( [](const FSceneOutlinerTreeItemPtr& First, const FSceneOutlinerTreeItemPtr& Second) { const ISceneOutlinerTreeItem* FirstPtr = First.Get(); const ISceneOutlinerTreeItem* SecondPtr = Second.Get(); return GetStageForItem(FirstPtr) > GetStageForItem(SecondPtr); } )
```

<a id="sym-407645"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::SortItems::__anon6a72d31b0102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 228 · function

```
SUSDStageImpl::FStageNameOutlinerColumn::SortItems::__anon6a72d31b0102(const FSceneOutlinerTreeItemPtr& First, const FSceneOutlinerTreeItemPtr& Second)
```

Лямбда AST · строки 228–232

```
227 Захват лямбды — []
229 Объявляет — const ISceneOutlinerTreeItem* FirstPtr = First.Get();
230 Объявляет — const ISceneOutlinerTreeItem* SecondPtr = Second.Get();
231 Возвращает GetStageForItem(FirstPtr) < GetStageForItem(SecondPtr)
```

<a id="sym-407646"></a>

## SUSDStageImpl::FStageNameOutlinerColumn::SortItems::__anon6a72d31b0202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 240 · function

```
SUSDStageImpl::FStageNameOutlinerColumn::SortItems::__anon6a72d31b0202(const FSceneOutlinerTreeItemPtr& First, const FSceneOutlinerTreeItemPtr& Second)
```

Лямбда AST · строки 240–244

```
239 Захват лямбды — []
241 Объявляет — const ISceneOutlinerTreeItem* FirstPtr = First.Get();
242 Объявляет — const ISceneOutlinerTreeItem* SecondPtr = Second.Get();
243 Возвращает GetStageForItem(FirstPtr) > GetStageForItem(SecondPtr)
```

<a id="sym-407647"></a>

## SUsdStage::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 255 · function

```
void SUsdStage::Construct(const FArguments & InArgs)
```

AST · строки 255–390

```
257 Объявляет — const bool bFlashButton = true;
258 Записывает в OnActorLoadedHandle значение AUsdStageActor::OnActorLoaded.AddSP(SharedThis(this), &SUsdStage::AttachToStageActor, bFlashButton)
260 Записывает в OnViewportSelectionChangedHandle значение USelection::SelectionChangedEvent.AddSP(SharedThis(this), &SUsdStage::OnViewportSelectionChanged)
262 Записывает в PostPIEStartedHandle значение FEditorDelegates::PostPIEStarted.AddSP(SharedThis(this), &SUsdStage::OnPostPIEStarted)
263 Записывает в EndPIEHandle значение FEditorDelegates::EndPIE.AddSP(SharedThis(this), &SUsdStage::OnEndPIE)
265 Объявляет — IUsdStageModule& UsdStageModule = FModuleManager::Get().LoadModuleChecked<IUsdStageModule>("UsdStage");
266 Записывает в ViewModel.UsdStageActor значение UsdStageModule.FindUsdStageActor(IUsdClassesModule::GetCurrentWorld())
268 Записывает в bUpdatingViewportSelection значение false
269 Записывает в bUpdatingPrimSelection значение false
271 Объявляет — UE::FUsdStage UsdStage;
273 Записывает в OnEditorCloseHandle значение GEditor->OnEditorClose().AddLambda( [this]() { bEditorIsShuttingDown = true; } )
280 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
281 Если (StageActor)
283   Записывает в UsdStage значение static_cast<const AUsdStageActor*>(StageActor)->GetUsdStage()
287 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) [ SNew(SVerticalBox) // Menu + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ MakeMainMenu() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f, 0.0f, 10.0f, 0.0f)) [ MakeIsolateWarningButton() ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ MakeActorPickerMenu() ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(SUSDStageConstants::SectionPadding) [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.7f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) // Stage tree +SSplitter::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) [ SAssignNew(UsdStageTreeView, SUsdStageTreeView) .OnPrimSelectionChanged(this, &SUsdStage::OnPrimSelectionChanged) ] ] // Prim details +SSplitter::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(UsdPrimInfoWidget, SUsdPrimInfo) ] ] ] // Layers tree +SSplitter::Slot() .Value(0.3f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("ToolPanel.GroupBorder"))) [ SAssignNew(UsdLayersTreeView, SUsdLayersTreeView) .OnLayerIsolated(this, &SUsdStage::OnLayerIsolated) ] ] ] ] ]
380 Вызывает SetupStageActorDelegates()
383 Вызывает FSlateApplication::Get().OnPreTick().AddSP(this, &SUsdStage::OnSlateTick)
386 Если (UsdStage)
388   Вызывает RequestFullRefresh()
```

<a id="sym-407648"></a>

## SUsdStage::Construct::__anon6a72d31b0302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 275 · function

```
SUsdStage::Construct::__anon6a72d31b0302()
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [this]
276 Записывает в bEditorIsShuttingDown значение true
```

<a id="sym-407649"></a>

## SUsdStage::GetAttachedStageActor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 392 · function

```
AUsdStageActor * SUsdStage::GetAttachedStageActor() const
```

Возвращает результат ViewModel.UsdStageActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает ViewModel.UsdStageActor.Get()
```

<a id="sym-407650"></a>

## SUsdStage::GetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 397 · function

```
TArray<UE::FSdfLayer> SUsdStage::GetSelectedLayers() const
```

AST · строки 397–405

```
399 Если (UsdLayersTreeView)
401   Возвращает UsdLayersTreeView->GetSelectedLayers()
404 Возвращает {}
```

<a id="sym-407651"></a>

## SUsdStage::SetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 407 · function

```
void SUsdStage::SetSelectedLayers(const TArray<UE::FSdfLayer> & NewSelection) const
```

AST · строки 407–413

```
409 Если (UsdLayersTreeView)
411   Вызывает UsdLayersTreeView->SetSelectedLayers(NewSelection)
```

<a id="sym-407652"></a>

## SUsdStage::GetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 415 · function

```
TArray<UE::FUsdPrim> SUsdStage::GetSelectedPrims() const
```

AST · строки 415–423

```
417 Если (UsdStageTreeView)
419   Возвращает UsdStageTreeView->GetSelectedPrims()
422 Возвращает {}
```

<a id="sym-407653"></a>

## SUsdStage::SetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 425 · function

```
void SUsdStage::SetSelectedPrims(const TArray<UE::FUsdPrim> & NewSelection) const
```

AST · строки 425–431

```
427 Если (UsdStageTreeView)
429   Вызывает UsdStageTreeView->SetSelectedPrims(NewSelection)
```

<a id="sym-407654"></a>

## SUsdStage::GetSelectedPropertyNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 433 · function

```
TArray<FString> SUsdStage::GetSelectedPropertyNames() const
```

AST · строки 433–441

```
435 Если (UsdPrimInfoWidget && UsdPrimInfoWidget->PropertiesList)
437   Возвращает UsdPrimInfoWidget->PropertiesList->GetSelectedFieldNames()
440 Возвращает {}
```

<a id="sym-407655"></a>

## SUsdStage::SetSelectedPropertyNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 443 · function

```
void SUsdStage::SetSelectedPropertyNames(const TArray<FString> & NewSelection)
```

AST · строки 443–449

```
445 Если (UsdPrimInfoWidget && UsdPrimInfoWidget->PropertiesList)
447   Вызывает UsdPrimInfoWidget->PropertiesList->SetSelectedFieldNames(NewSelection)
```

<a id="sym-407656"></a>

## SUsdStage::GetSelectedPropertyMetadataNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 451 · function

```
TArray<FString> SUsdStage::GetSelectedPropertyMetadataNames() const
```

AST · строки 451–459

```
453 Если (UsdPrimInfoWidget && UsdPrimInfoWidget->PropertyMetadataPanel)
455   Возвращает UsdPrimInfoWidget->PropertyMetadataPanel->GetSelectedFieldNames()
458 Возвращает {}
```

<a id="sym-407657"></a>

## SUsdStage::SetSelectedPropertyMetadataNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 461 · function

```
void SUsdStage::SetSelectedPropertyMetadataNames(const TArray<FString> & NewSelection)
```

AST · строки 461–467

```
463 Если (UsdPrimInfoWidget && UsdPrimInfoWidget->PropertyMetadataPanel)
465   Вызывает UsdPrimInfoWidget->PropertyMetadataPanel->SetSelectedFieldNames(NewSelection)
```

<a id="sym-407658"></a>

## SUsdStage::AttachToStageActor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 469 · function

```
void SUsdStage::AttachToStageActor(AUsdStageActor * InUsdStageActor,bool bFlashButton)
```

AST · строки 469–503

```
471 Если (ViewModel.UsdStageActor == InUsdStageActor)
473   Завершает вызов без значения
476 Если (bFlashButton)
478   Объявляет — const float StartTimeSeconds = 0.0f;
479   Объявляет — const float FlashDuration = 0.5f;
480   Объявляет — const ECurveEaseFunction EaseFunction = ECurveEaseFunction::Linear;
481   Записывает в FlashActorPickerCurve значение FCurveSequence{StartTimeSeconds, FlashDuration, EaseFunction}
482   Вызывает FlashActorPickerCurve.Play(this->AsShared())
485 Вызывает ClearStageActorDelegates()
486 Записывает в ViewModel.UsdStageActor значение InUsdStageActor
487 Вызывает SetupStageActorDelegates()
489 Если (InUsdStageActor)
491   Объявляет — UE::FUsdStage UsdStage = static_cast<const AUsdStageActor*>(InUsdStageActor)->GetUsdStage();
493   Если (this->UsdPrimInfoWidget && InUsdStageActor)
496     Вызывает this->UsdPrimInfoWidget->SetPrimPath(UsdStage, TEXT("/"))
502 Вызывает RequestFullRefresh()
```

<a id="sym-407659"></a>

## SUsdStage::SetupStageActorDelegates

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 505 · function

```
void SUsdStage::SetupStageActorDelegates()
```

AST · строки 505–570

```
507 Вызывает ClearStageActorDelegates()
509 Если (ViewModel.UsdStageActor.IsValid())
511   Записывает в OnPrimChangedHandle значение ViewModel.UsdStageActor->OnPrimChanged.AddLambda( [this](const FString& PrimPath, bool bResync) { if (UsdStageTreeView) { FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock}; UsdStageTreeView->PrimsToRefresh.Emplace(PrimPath, bResync); } } )
524   Записывает в OnStageChangedHandle значение ViewModel.UsdStageActor->OnStageChanged.AddLambda( [this]() { if (UsdStageTreeView) { { FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock}; UsdStageTreeView->PrimsToRefresh.Reset(); } RequestFullRefresh(); } } )
539   Записывает в OnActorDestroyedHandle значение ViewModel.UsdStageActor->OnActorDestroyed.AddLambda( [this]() { // Refresh widgets on game thread, but close the stage right away. In some contexts this is important, for example when // running a Python script: If our USD Stage Editor is open and our script deletes an actor, it will trigger OnActorDestroyed. // If we had this CloseStage() call inside the ticker, it would only take place when the script has finished running // (and control flow returned to the game thread) which can lead to some weird results (and break automated tests). // We could get around this on the Python script's side by just yielding, but there may be other scenarios ClearStageActorDelegates(); ViewModel.CloseStage(); RequestFullRefresh(); } )
553   Записывает в OnStageEditTargetChangedHandle значение ViewModel.UsdStageActor->GetUsdListener().GetOnStageEditTargetChanged().AddSP( this, &SUsdStage::RequestLayersTreeViewRefresh )
558   Записывает в OnSdfLayersChangedHandle значение ViewModel.UsdStageActor->GetUsdListener().GetOnSdfLayersChanged().AddLambda( [this](const UsdUtils::FLayerToSdfChangeList& LayersToChangeList) { RequestLayersTreeViewRefresh(); } )
565   Записывает в OnSdfLayerDirtinessChangedHandle значение ViewModel.UsdStageActor->GetUsdListener().GetOnSdfLayerDirtinessChanged().AddSP( this, &SUsdStage::RequestLayersTreeViewRefresh )
```

<a id="sym-407660"></a>

## SUsdStage::SetupStageActorDelegates::__anon6a72d31b0402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 513 · function

```
SUsdStage::SetupStageActorDelegates::__anon6a72d31b0402(const FString& PrimPath, bool bResync)
```

Лямбда AST · строки 513–520

```
512 Захват лямбды — [this]
514 Если (UsdStageTreeView)
516   Объявляет — FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock};
518   Вызывает UsdStageTreeView->PrimsToRefresh.Emplace(PrimPath, bResync)
```

<a id="sym-407661"></a>

## SUsdStage::SetupStageActorDelegates::__anon6a72d31b0502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 526 · function

```
SUsdStage::SetupStageActorDelegates::__anon6a72d31b0502()
```

Лямбда AST · строки 526–536

```
525 Захват лямбды — [this]
527 Если (UsdStageTreeView)
530   Объявляет — FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock};
531   Вызывает UsdStageTreeView->PrimsToRefresh.Reset()
534   Вызывает RequestFullRefresh()
```

<a id="sym-407662"></a>

## SUsdStage::SetupStageActorDelegates::__anon6a72d31b0602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 541 · function

```
SUsdStage::SetupStageActorDelegates::__anon6a72d31b0602()
```

Лямбда AST · строки 541–550

```
540 Захват лямбды — [this]
547 Вызывает ClearStageActorDelegates()
548 Вызывает ViewModel.CloseStage()
549 Вызывает RequestFullRefresh()
```

<a id="sym-407663"></a>

## SUsdStage::SetupStageActorDelegates::__anon6a72d31b0702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 560 · function

```
SUsdStage::SetupStageActorDelegates::__anon6a72d31b0702(const UsdUtils::FLayerToSdfChangeList& LayersToChangeList)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [this]
561 Вызывает RequestLayersTreeViewRefresh()
```

<a id="sym-407664"></a>

## SUsdStage::ClearStageActorDelegates

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 572 · function

```
void SUsdStage::ClearStageActorDelegates()
```

AST · строки 572–585

```
574 Объявляет — const bool bEvenIfPendingKill = true;
575 Если (AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get(bEvenIfPendingKill))
577   Вызывает StageActor->OnStageChanged.Remove(OnStageChangedHandle)
578   Вызывает StageActor->OnPrimChanged.Remove(OnPrimChangedHandle)
579   Вызывает StageActor->OnActorDestroyed.Remove(OnActorDestroyedHandle)
581   Вызывает StageActor->GetUsdListener().GetOnStageEditTargetChanged().Remove(OnStageEditTargetChangedHandle)
582   Вызывает StageActor->GetUsdListener().GetOnSdfLayersChanged().Remove(OnSdfLayersChangedHandle)
583   Вызывает StageActor->GetUsdListener().GetOnSdfLayerDirtinessChanged().Remove(OnSdfLayerDirtinessChangedHandle)
```

<a id="sym-407665"></a>

## SUsdStage::~SUsdStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 587 · function

```
SUsdStage::~SUsdStage()
```

AST · строки 587–603

```
589 Вызывает FSlateApplication::Get().OnPreTick().RemoveAll(this)
591 Вызывает FEditorDelegates::PostPIEStarted.Remove(PostPIEStartedHandle)
592 Вызывает FEditorDelegates::EndPIE.Remove(EndPIEHandle)
594 Вызывает GEditor->OnEditorClose().Remove(OnEditorCloseHandle)
596 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnStageActorPropertyChangedHandle)
597 Вызывает AUsdStageActor::OnActorLoaded.Remove(OnActorLoadedHandle)
598 Вызывает USelection::SelectionChangedEvent.Remove(OnViewportSelectionChangedHandle)
600 Вызывает ClearStageActorDelegates()
602 Вызывает ActorPickerMenu.Reset()
```

<a id="sym-407666"></a>

## SUsdStage::MakeMainMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 605 · function

```
TSharedRef<SWidget> SUsdStage::MakeMainMenu()
```

AST · строки 605–636

```
607 Объявляет — FMenuBarBuilder MenuBuilder(nullptr);
610 Вызывает MenuBuilder.AddPullDownMenu( LOCTEXT("FileMenu", "File"), LOCTEXT("FileMenu_ToolTip", "Opens the file menu"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillFileMenu) )
617 Вызывает MenuBuilder.AddPullDownMenu( LOCTEXT("ActionsMenu", "Actions"), LOCTEXT("ActionsMenu_ToolTip", "Opens the actions menu"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillActionsMenu) )
624 Вызывает MenuBuilder.AddPullDownMenu( LOCTEXT("OptionsMenu", "Options"), LOCTEXT("OptionsMenu_ToolTip", "Opens the options menu"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillOptionsMenu) )
632 Объявляет — TSharedRef<SWidget> MenuBarWidget = MenuBuilder.MakeWidget();
633 Вызывает MenuBarWidget->SetVisibility(EVisibility::Visible)
635 Возвращает MenuBarWidget
```

<a id="sym-407667"></a>

## SUsdStage::MakeActorPickerMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 638 · function

```
TSharedRef<SWidget> SUsdStage::MakeActorPickerMenu()
```

AST · строки 638–688

```
641 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SUsdStage::MakeActorPickerMenuContent) .MenuPlacement(EMenuPlacement::MenuPlacement_BelowRightAnchor) .ToolTipText(LOCTEXT("ActorPicker_ToolTip", "Switch the active stage actor")) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { if (AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { return FText::FromString(StageActor->GetActorLabel()); } return FText::FromString("None"); }) ] ] // Overlay for flashing for attention + SOverlay::Slot() [ SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FUsdStageEditorStyle::Get()->GetBrush("UsdStageEditor.ActorPickerFlashBrush")) .BorderBackgroundColor_Lambda([this]() -> FSlateColor { FLinearColor Color = FLinearColor::White; if (FlashActorPickerCurve.IsPlaying()) { Color.A = 0.6f * (1.0f - FlashActorPickerCurve.GetLerp()); } else { Color.A = 0.0f; } return FSlateColor(Color); }) ]
```

<a id="sym-407668"></a>

## SUsdStage::MakeActorPickerMenu::__anon6a72d31b0802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 654 · function

```
SUsdStage::MakeActorPickerMenu::__anon6a72d31b0802()
```

Лямбда AST · строки 654–661

```
653 Захват лямбды — [this]
655 Если (AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
657   Возвращает FText::FromString(StageActor->GetActorLabel())
660 Возвращает FText::FromString("None")
```

<a id="sym-407669"></a>

## SUsdStage::MakeActorPickerMenu::__anon6a72d31b0902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 672 · function

```
FSlateColor SUsdStage::MakeActorPickerMenu::__anon6a72d31b0902()
```

Лямбда AST · строки 672–685

```
671 Захват лямбды — [this]
673 Объявляет — FLinearColor Color = FLinearColor::White;
675 Если (FlashActorPickerCurve.IsPlaying())
677   Записывает в Color.A значение 0.6f * (1.0f - FlashActorPickerCurve.GetLerp())
679 Иначе
681   Записывает в Color.A значение 0.0f
684 Возвращает FSlateColor(Color)
```

<a id="sym-407670"></a>

## SUsdStage::MakeActorPickerMenuContent

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 690 · function

```
TSharedRef<SWidget> SUsdStage::MakeActorPickerMenuContent()
```

AST · строки 690–765

```
692 Если (!ActorPickerMenu.IsValid())
694   Объявляет — const int32 NamePriority = 0;
695   Объявляет — const int32 StagePriority = 1;
696   Объявляет — const bool bCanBeHidden = true;
697   Объявляет — const float FillSize = 1.0f;
699   Объявляет — FSceneOutlinerColumnInfo ActorColumnInfo{ESceneOutlinerColumnVisibility::Visible, NamePriority};
700   Записывает в ActorColumnInfo.ColumnLabel значение LOCTEXT("ActorColumnText", "Actor")
701   Записывает в ActorColumnInfo.FillSize значение FillSize
703   Объявляет — FSceneOutlinerColumnInfo StageColumnInfo{ ESceneOutlinerColumnVisibility::Visible, StagePriority, FCreateSceneOutlinerColumn::CreateLambda( [](ISceneOutliner& InSceneOutliner) { return MakeShareable(new SUSDStageImpl::FStageNameOutlinerColumn(InSceneOutliner)); } ), bCanBeHidden, FillSize };
716   Объявляет — FSceneOutlinerInitializationOptions InitOptions;
717   Записывает в InitOptions.bShowHeaderRow значение true
718   Записывает в InitOptions.bShowSearchBox значение true
719   Записывает в InitOptions.bShowCreateNewFolder значение false
720   Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
721   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), ActorColumnInfo)
722   Вызывает InitOptions.ColumnMap.Add(SUSDStageImpl::FStageNameOutlinerColumn::GetID(), StageColumnInfo)
723   Вызывает InitOptions.Filters->AddFilterPredicate<FActorTreeItem>(FActorTreeItem::FFilterPredicate::CreateLambda( [](const AActor* Actor) { return Actor && Actor->IsA<AUsdStageActor>(); } ))
730   Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
731   Записывает в ActorPickerMenu значение SceneOutlinerModule.CreateActorPicker( InitOptions, FOnActorPicked::CreateLambda( [this](AActor* Actor) { if (Actor && Actor->IsA<AUsdStageActor>()) { // Don't need to flash here as it was an intentional act to attach to a new actor const bool bFlashButton = false; AttachToStageActor(Cast<AUsdStageActor>(Actor), bFlashButton); FSlateApplication::Get().DismissAllMenus(); } } ) )
749 Если (ActorPickerMenu.IsValid())
751   Вызывает ActorPickerMenu->FullRefresh()
754   Возвращает SNew(SBox) .Padding(FMargin(1)) // Add a small margin or else we'll get dark gray on dark gray which can look a bit confusing .MinDesiredWidth(600.0f) // Force a min width or else the tree view item text will run up right to the very edge pixel of the menu .HAlign(HAlign_Fill) [ ActorPickerMenu.ToSharedRef() ]
764 Возвращает SNullWidget::NullWidget
```

<a id="sym-407671"></a>

## SUsdStage::MakeActorPickerMenuContent::__anon6a72d31b0a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 708 · function

```
SUsdStage::MakeActorPickerMenuContent::__anon6a72d31b0a02()
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — []
709 Возвращает MakeShareable(new SUSDStageImpl::FStageNameOutlinerColumn(InSceneOutliner))
```

<a id="sym-407672"></a>

## SUsdStage::MakeActorPickerMenuContent::__anon6a72d31b0b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 725 · function

```
SUsdStage::MakeActorPickerMenuContent::__anon6a72d31b0b02(const AActor* Actor)
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — []
726 Возвращает Actor && Actor->IsA<AUsdStageActor>()
```

<a id="sym-407673"></a>

## SUsdStage::MakeActorPickerMenuContent::__anon6a72d31b0c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 735 · function

```
SUsdStage::MakeActorPickerMenuContent::__anon6a72d31b0c02(AActor* Actor)
```

Лямбда AST · строки 735–744

```
734 Захват лямбды — [this]
736 Если (Actor && Actor->IsA<AUsdStageActor>())
739   Объявляет — const bool bFlashButton = false;
740   Вызывает AttachToStageActor(Cast<AUsdStageActor>(Actor), bFlashButton)
742   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-407674"></a>

## SUsdStage::MakeIsolateWarningButton

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 767 · function

```
TSharedRef<SWidget> SUsdStage::MakeIsolateWarningButton()
```

AST · строки 767–811

```
770 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.WarningButton")) .ButtonColorAndOpacity(FLinearColor{1.0f, 0.4f, 0.0f, 1.0f}) .OnClicked_Lambda([this]() -> FReply { // Isolating nothing is how we un-isolate OnLayerIsolated(UE::FSdfLayerWeak{}); return FReply::Handled(); }) .Visibility_Lambda([this]() -> EVisibility { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (StageActor->GetIsolatedUsdStage()) { return EVisibility::Visible; } } return EVisibility::Hidden; }) .ToolTipText_Lambda([this]() -> FText { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (const UE::FUsdStage& CurrentStage = StageActor->GetUsdStage()) { return FText::Format( LOCTEXT("IsolateWarningButtonToolTip", "The USD Stage editor and the Unreal level are displaying an isolated stage with '{0}' as its root layer.\nPress this button to revert to displaying the entire composed stage."), FText::FromString(CurrentStage.GetRootLayer().GetDisplayName()) ); } } return FText::GetEmpty(); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("IsolateWarningButtonText", "Isolated Mode")) ]
```

<a id="sym-407675"></a>

## SUsdStage::MakeIsolateWarningButton::__anon6a72d31b0d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 774 · function

```
FReply SUsdStage::MakeIsolateWarningButton::__anon6a72d31b0d02()
```

Лямбда AST · строки 774–778

```
773 Захват лямбды — [this]
776 Вызывает OnLayerIsolated(UE::FSdfLayerWeak{})
777 Возвращает FReply::Handled()
```

<a id="sym-407676"></a>

## SUsdStage::MakeIsolateWarningButton::__anon6a72d31b0e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 780 · function

```
EVisibility SUsdStage::MakeIsolateWarningButton::__anon6a72d31b0e02()
```

Лямбда AST · строки 780–789

```
779 Захват лямбды — [this]
781 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
783   Если (StageActor->GetIsolatedUsdStage())
785     Возвращает EVisibility::Visible
788 Возвращает EVisibility::Hidden
```

<a id="sym-407677"></a>

## SUsdStage::MakeIsolateWarningButton::__anon6a72d31b0f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 791 · function

```
FText SUsdStage::MakeIsolateWarningButton::__anon6a72d31b0f02()
```

Лямбда AST · строки 791–804

```
790 Захват лямбды — [this]
792 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
794   Если (const UE::FUsdStage& CurrentStage = StageActor->GetUsdStage())
796     Возвращает FText::Format( LOCTEXT("IsolateWarningButtonToolTip", "The USD Stage editor and the Unreal level are displaying an isolated stage with '{0}' as its root layer.\nPress this button to revert to displaying the entire composed stage."), FText::FromString(CurrentStage.GetRootLayer().GetDisplayName()) )
803 Возвращает FText::GetEmpty()
```

<a id="sym-407678"></a>

## SUsdStage::FillFileMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 813 · function

```
void SUsdStage::FillFileMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 813–962

```
815 Вызывает MenuBuilder.BeginSection("File", LOCTEXT("File", "File"))
817 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("New", "New"), LOCTEXT("New_ToolTip", "Creates a new layer and opens the stage with it at its root"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SUsdStage::FileNew), FCanExecuteAction()), NAME_None, EUserInterfaceActionType::Button )
826 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Open", "Open..."), LOCTEXT("Open_ToolTip", "Pick an existing USD file"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { FileOpen(); } ), FCanExecuteAction() ), NAME_None, EUserInterfaceActionType::Button )
843 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Save", "Save"), LOCTEXT("Save_ToolTip", "Saves the stage"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { FileSave(); } ), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
873 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("Export", "Export"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillExportSubMenu))
875 Вызывает MenuBuilder.EndSection()
877 Вызывает MenuBuilder.BeginSection("Reload", LOCTEXT("Reload", "Reload"))
879 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ReloadEntry", "Reload stage"), LOCTEXT("ReloadEntry_ToolTip", "Reloads the stage and animations from disk, keeping aspects of the session intact"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::FileReload), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { if (!Stage.GetRootLayer().IsAnonymous()) { return true; } } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
907 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetState", "Reset state"), LOCTEXT("ResetState_ToolTip", "Resets the session layer and other options like edit target and muted layers"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::FileReset), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
932 Вызывает MenuBuilder.EndSection()
934 Вызывает MenuBuilder.BeginSection("Close", LOCTEXT("Close", "Close"))
936 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Close", "Close"), LOCTEXT("Close_ToolTip", "Clears the stage actor's root layer, unloading and closing the stage"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::FileClose), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (!StageActor->RootLayer.FilePath.IsEmpty()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
961 Вызывает MenuBuilder.EndSection()
```

<a id="sym-407679"></a>

## SUsdStage::FillFileMenu::__anon6a72d31b1002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 833 · function

```
SUsdStage::FillFileMenu::__anon6a72d31b1002()
```

Лямбда AST · строки 833–835

```
832 Захват лямбды — [this]
834 Вызывает FileOpen()
```

<a id="sym-407680"></a>

## SUsdStage::FillFileMenu::__anon6a72d31b1102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 850 · function

```
SUsdStage::FillFileMenu::__anon6a72d31b1102()
```

Лямбда AST · строки 850–852

```
849 Захват лямбды — [this]
851 Вызывает FileSave()
```

<a id="sym-407681"></a>

## SUsdStage::FillFileMenu::__anon6a72d31b1202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 856 · function

```
SUsdStage::FillFileMenu::__anon6a72d31b1202()
```

Лямбда AST · строки 856–866

```
855 Захват лямбды — [this]
857 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
859   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
861     Возвращает true
865 Возвращает false
```

<a id="sym-407682"></a>

## SUsdStage::FillFileMenu::__anon6a72d31b1302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 887 · function

```
SUsdStage::FillFileMenu::__anon6a72d31b1302()
```

Лямбда AST · строки 887–900

```
886 Захват лямбды — [this]
888 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
890   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
892     Если (!Stage.GetRootLayer().IsAnonymous())
894       Возвращает true
899 Возвращает false
```

<a id="sym-407683"></a>

## SUsdStage::FillFileMenu::__anon6a72d31b1402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 915 · function

```
SUsdStage::FillFileMenu::__anon6a72d31b1402()
```

Лямбда AST · строки 915–925

```
914 Захват лямбды — [this]
916 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
918   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
920     Возвращает true
924 Возвращает false
```

<a id="sym-407684"></a>

## SUsdStage::FillFileMenu::__anon6a72d31b1502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 944 · function

```
SUsdStage::FillFileMenu::__anon6a72d31b1502()
```

Лямбда AST · строки 944–954

```
943 Захват лямбды — [this]
945 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
947   Если (!StageActor->RootLayer.FilePath.IsEmpty())
949     Возвращает true
953 Возвращает false
```

<a id="sym-407685"></a>

## SUsdStage::FillActionsMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 964 · function

```
void SUsdStage::FillActionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 964–1062

```
966 Вызывает MenuBuilder.BeginSection("Actions", LOCTEXT("Actions", "Actions"))
968 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Import", "Import..."), LOCTEXT("Import_ToolTip", "Imports the stage as Unreal assets"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::ActionsImportWithDialog), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
993 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Regenerate", "Regenerate USD level sequence"), LOCTEXT("Regenerate_ToolTip", "Regenerates the transient LevelSequences based on the opened stage"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::ActionsRegenerate), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
1018 Вызывает MenuBuilder.EndSection()
1020 Вызывает MenuBuilder.BeginSection("Stage Actor", LOCTEXT("Stage Actor", "Stage Actor"))
1022 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SelectStageActor", "Select stage actor"), LOCTEXT("SelectStageActor_ToolTip", "Selects the currently attached USD Stage Actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::ActionsSelectStageActor), FCanExecuteAction::CreateLambda( [this]() { return ViewModel.UsdStageActor.Get() != nullptr; } ) ), NAME_None, EUserInterfaceActionType::Button )
1039 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenLevelSequence", "Open level sequence"), LOCTEXT("OpenLevelSequence_ToolTip", "Opens the generated LevelSequence asset for this stage"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStage::ActionsOpenLevelSequence), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { return static_cast<bool>(StageActor->GetUsdStage()) && (StageActor->GetLevelSequence() != nullptr); } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
1061 Вызывает MenuBuilder.EndSection()
```

<a id="sym-407686"></a>

## SUsdStage::FillActionsMenu::__anon6a72d31b1602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 976 · function

```
SUsdStage::FillActionsMenu::__anon6a72d31b1602()
```

Лямбда AST · строки 976–986

```
975 Захват лямбды — [this]
977 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
979   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
981     Возвращает true
985 Возвращает false
```

<a id="sym-407687"></a>

## SUsdStage::FillActionsMenu::__anon6a72d31b1702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1001 · function

```
SUsdStage::FillActionsMenu::__anon6a72d31b1702()
```

Лямбда AST · строки 1001–1011

```
1000 Захват лямбды — [this]
1002 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
1004   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
1006     Возвращает true
1010 Возвращает false
```

<a id="sym-407688"></a>

## SUsdStage::FillActionsMenu::__anon6a72d31b1802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1030 · function

```
SUsdStage::FillActionsMenu::__anon6a72d31b1802()
```

Лямбда AST · строки 1030–1032

```
1029 Захват лямбды — [this]
1031 Возвращает ViewModel.UsdStageActor.Get() != nullptr
```

<a id="sym-407689"></a>

## SUsdStage::FillActionsMenu::__anon6a72d31b1902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1047 · function

```
SUsdStage::FillActionsMenu::__anon6a72d31b1902()
```

Лямбда AST · строки 1047–1054

```
1046 Захват лямбды — [this]
1048 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
1050   Возвращает static_cast<bool>(StageActor->GetUsdStage()) && (StageActor->GetLevelSequence() != nullptr)
1053 Возвращает false
```

<a id="sym-407690"></a>

## SUsdStage::FillOptionsMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1064 · function

```
void SUsdStage::FillOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1064–1173

```
1066 Вызывает MenuBuilder.BeginSection(TEXT("StageOptions"), LOCTEXT("StageOptions", "Stage options"))
1068 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("State", "Stage state"), LOCTEXT("State_ToolTip", "Whether we should open the USD Stage or spawn assets, actors and components"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillStageStateSubMenu) )
1074 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Payloads", "Payloads"), LOCTEXT("Payloads_ToolTip", "What to do with payloads when initially opening the stage"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillPayloadsSubMenu) )
1080 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PurposesToLoad", "Purposes to load"), LOCTEXT("PurposesToLoad_ToolTip", "Only load prims with these specific purposes from the USD stage"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillPurposesToLoadSubMenu) )
1086 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RenderContext", "Render context"), LOCTEXT("RenderContext_ToolTip", "Choose which render context to use when parsing materials"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillRenderContextSubMenu) )
1092 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MaterialPurpose", "Material purpose"), LOCTEXT("MaterialPurpose_ToolTip", "Material purpose to use when parsing material bindings in addition to the \"allPurpose\" fallback"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillMaterialPurposeSubMenu) )
1098 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RootMotionHandling", "Root motion handling"), LOCTEXT("RootMotionHandling_ToolTip", "Choose how to handle root motion for generated AnimSequences and LevelSequences"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillRootMotionSubMenu) )
1104 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FallbackCollisionType", "Fallback collision type"), LOCTEXT( "FallbackCollisionType_ToolTip", "What type of collision to use for static meshes generated from Prims that don't have physics schemas applied" ), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillFallbackCollisionTypeMenu) )
1113 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SubdivLevel", "Subdivision level"), LOCTEXT("SubdivLevel_ToolTip", "Subdivision level to use for all subdivision meshes on the opened stage. 0 means 'don't subdivide'"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillSubdivisionLevelSubMenu) )
1119 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Metadata", "Metadata"), LOCTEXT("Metadata_ToolTip", "How to collect and handle metadata from USD prims"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillMetadataSubMenu) )
1125 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Collapsing", "Collapsing"), LOCTEXT( "Collapsing_ToolTip", "Whether to try to combine individual assets and components of the same type on a Kind-per-Kind basis, like multiple Mesh prims into " "a single Static Mesh" ), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillCollapsingSubMenu) )
1135 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AssetReuse", "Asset sharing"), LOCTEXT("AssetReuse_ToolTip", "How to behave when generating assets from identical prims"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillShareAssetsSubMenu) )
1141 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("InterpolationType", "Interpolation type"), LOCTEXT("InterpolationType_ToolTip", "Whether to interpolate between time samples linearly or with 'held' (i.e. constant) interpolation"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillInterpolationTypeSubMenu) )
1147 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("GeometryCacheImport", "Geometry Cache Import"), LOCTEXT("GeometryCacheImport_ToolTip", "When to convert geometry caches to persistent assets (in stage workflow)"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillGeometryCacheImportSubMenu) )
1153 Вызывает MenuBuilder.EndSection()
1155 Вызывает MenuBuilder.BeginSection(TEXT("EditorOptions"), LOCTEXT("EditorOptions", "Editor options"))
1157 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SelectionText", "Selection"), LOCTEXT("SelectionText_ToolTip", "How the selection of prims, actors and components should behave"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillSelectionSubMenu) )
1163 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("NaniteSettings", "Nanite"), LOCTEXT("NaniteSettings_ToolTip", "Configure how to use Nanite for generated assets"), FNewMenuDelegate::CreateSP(this, &SUsdStage::FillNaniteThresholdSubMenu), false, FSlateIcon(), false )
1172 Вызывает MenuBuilder.EndSection()
```

<a id="sym-407691"></a>

## SUsdStage::FillExportSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1175 · function

```
void SUsdStage::FillExportSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1175–1268

```
1177 Объявляет — const FString FilePath;
1179 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExportAll", "All layers..."), LOCTEXT("ExportAll_ToolTip", "Exports copies of all file-based layers in the stage's layer stack to a new folder"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { FileExportAllLayers(); } ), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
1209 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExportFlattened", "Flattened stage..."), LOCTEXT("ExportFlattened_ToolTip", "Flattens the current stage to a single USD layer and exports it as a new USD file"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { FileExportFlattenedStage(); } ), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
1239 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExportStack", "Flattened layer stack..."), LOCTEXT("ExportStack_ToolTip", "Flattens the current stage's local layer stack to a single layer, preserving most composition arcs"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { FileExportFlattenedLayerStack(); } ), FCanExecuteAction::CreateLambda( [this]() { if (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get()) { if (UE::FUsdStage Stage = StageActor->GetUsdStage()) { return true; } } return false; } ) ), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-407692"></a>

## SUsdStage::FillExportSubMenu::__anon6a72d31b1a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1186 · function

```
SUsdStage::FillExportSubMenu::__anon6a72d31b1a02()
```

Лямбда AST · строки 1186–1188

```
1185 Захват лямбды — [this]
1187 Вызывает FileExportAllLayers()
```

<a id="sym-407693"></a>

## SUsdStage::FillExportSubMenu::__anon6a72d31b1b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1192 · function

```
SUsdStage::FillExportSubMenu::__anon6a72d31b1b02()
```

Лямбда AST · строки 1192–1202

```
1191 Захват лямбды — [this]
1193 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
1195   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
1197     Возвращает true
1201 Возвращает false
```

<a id="sym-407694"></a>

## SUsdStage::FillExportSubMenu::__anon6a72d31b1c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1216 · function

```
SUsdStage::FillExportSubMenu::__anon6a72d31b1c02()
```

Лямбда AST · строки 1216–1218

```
1215 Захват лямбды — [this]
1217 Вызывает FileExportFlattenedStage()
```

<a id="sym-407695"></a>

## SUsdStage::FillExportSubMenu::__anon6a72d31b1d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1222 · function

```
SUsdStage::FillExportSubMenu::__anon6a72d31b1d02()
```

Лямбда AST · строки 1222–1232

```
1221 Захват лямбды — [this]
1223 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
1225   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
1227     Возвращает true
1231 Возвращает false
```

<a id="sym-407696"></a>

## SUsdStage::FillExportSubMenu::__anon6a72d31b1e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1246 · function

```
SUsdStage::FillExportSubMenu::__anon6a72d31b1e02()
```

Лямбда AST · строки 1246–1248

```
1245 Захват лямбды — [this]
1247 Вызывает FileExportFlattenedLayerStack()
```

<a id="sym-407697"></a>

## SUsdStage::FillExportSubMenu::__anon6a72d31b1f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1252 · function

```
SUsdStage::FillExportSubMenu::__anon6a72d31b1f02()
```

Лямбда AST · строки 1252–1262

```
1251 Захват лямбды — [this]
1253 Если (const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
1255   Если (UE::FUsdStage Stage = StageActor->GetUsdStage())
1257     Возвращает true
1261 Возвращает false
```

<a id="sym-407698"></a>

## SUsdStage::FillStageStateSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1270 · function

```
void SUsdStage::FillStageStateSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1270–1334

```
1272 Объявляет — TFunction<void(EUsdStageState, const FText&, const FText&)> AddStageStateEntry = [this, &MenuBuilder](EUsdStageState NewState, const FText& EntryText, const FText& EntryToolTipText) { MenuBuilder.AddMenuEntry( EntryText, EntryToolTipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, NewState, EntryText]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("ChangedStageStateTransaction", "Set USD stage actor '{0}' actor to stage state '{1}'"), FText::FromString(StageActor->GetActorLabel()), EntryText )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetStageState(NewState); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, NewState]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->StageState == NewState; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
1319 Вызывает AddStageStateEntry( EUsdStageState::Closed, LOCTEXT("Closed", "Closed"), LOCTEXT("Closed_ToolTip", "Don't open or load the USD Stage pointed to by RootLayer") )
1324 Вызывает AddStageStateEntry( EUsdStageState::Opened, LOCTEXT("Opened", "Opened"), LOCTEXT("Opened_ToolTip", "Open the USD Stage pointed to by RootLayer, but don't spawn assets, actors or components") )
1329 Вызывает AddStageStateEntry( EUsdStageState::OpenedAndLoaded, LOCTEXT("OpenedAndLoaded", "Opened and loaded"), LOCTEXT("OpenedAndLoaded_ToolTip", "Open the USD Stage pointed to by RootLayer and spawn assets, actors or components") )
```

<a id="sym-407699"></a>

## SUsdStage::FillStageStateSubMenu::__anon6a72d31b2002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1274 · function

```
SUsdStage::FillStageStateSubMenu::__anon6a72d31b2002(EUsdStageState NewState, const FText& EntryText, const FText& EntryToolTipText)
```

Лямбда AST · строки 1274–1317

```
1273 Захват лямбды — [this, &MenuBuilder]
1275 Вызывает MenuBuilder.AddMenuEntry( EntryText, EntryToolTipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, NewState, EntryText]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("ChangedStageStateTransaction", "Set USD stage actor '{0}' actor to stage state '{1}'"), FText::FromString(StageActor->GetActorLabel()), EntryText )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetStageState(NewState); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, NewState]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->StageState == NewState; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407700"></a>

## SUsdStage::FillStageStateSubMenu::__anon6a72d31b2002::__anon6a72d31b2102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1282 · function

```
SUsdStage::FillStageStateSubMenu::__anon6a72d31b2002::__anon6a72d31b2102()
```

Лямбда AST · строки 1282–1300

```
1281 Захват лямбды — [this, NewState, EntryText]
1283 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1285   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ChangedStageStateTransaction", "Set USD stage actor '{0}' actor to stage state '{1}'"), FText::FromString(StageActor->GetActorLabel()), EntryText ));
1292   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1294   Вызывает StageActor->SetStageState(NewState)
1295   Если (StageActor->IsTemplate())
1297     Вызывает StageActor->SaveConfig()
```

<a id="sym-407701"></a>

## SUsdStage::FillStageStateSubMenu::__anon6a72d31b2002::__anon6a72d31b2202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1305 · function

```
SUsdStage::FillStageStateSubMenu::__anon6a72d31b2002::__anon6a72d31b2202()
```

Лямбда AST · строки 1305–1311

```
1304 Захват лямбды — [this, NewState]
1306 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1308   Возвращает StageActor->StageState == NewState
1310 Возвращает false
```

<a id="sym-407702"></a>

## SUsdStage::FillPayloadsSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1336 · function

```
void SUsdStage::FillPayloadsSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1336–1429

```
1338 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LoadAll", "Load all"), LOCTEXT("LoadAll_ToolTip", "Loads all payloads, and make new payloads start out loaded"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetLoadAllTransaction", "Set USD stage actor '{0}' actor to load all payloads"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); ViewModel.SetLoadAllRule(); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { if (!StageActor->GetUsdStage() || ViewModel.HasDefaultLoadRule()) { return StageActor->InitialLoadSet == EUsdInitialLoadSet::LoadAll; } } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
1384 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LoadNone", "Load none"), LOCTEXT("LoadNone_ToolTip", "Unload all payloads, and make new payloads start out unloaded"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetLoadNoneTransaction", "Set USD stage actor '{0}' actor to load no payloads"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); ViewModel.SetLoadNoneRule(); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { if (!StageActor->GetUsdStage() || ViewModel.HasDefaultLoadRule()) { return StageActor->InitialLoadSet == EUsdInitialLoadSet::LoadNone; } } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407703"></a>

## SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1345 · function

```
SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2302()
```

Лямбда AST · строки 1345–1363

```
1344 Захват лямбды — [this]
1346 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1348   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetLoadAllTransaction", "Set USD stage actor '{0}' actor to load all payloads"), FText::FromString(StageActor->GetActorLabel()) ));
1354   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1356   Вызывает ViewModel.SetLoadAllRule()
1358   Если (StageActor->IsTemplate())
1360     Вызывает StageActor->SaveConfig()
```

<a id="sym-407704"></a>

## SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1368 · function

```
SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2402()
```

Лямбда AST · строки 1368–1377

```
1367 Захват лямбды — [this]
1369 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1371   Если (!StageActor->GetUsdStage() || ViewModel.HasDefaultLoadRule())
1373     Возвращает StageActor->InitialLoadSet == EUsdInitialLoadSet::LoadAll
1376 Возвращает false
```

<a id="sym-407705"></a>

## SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1391 · function

```
SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2502()
```

Лямбда AST · строки 1391–1409

```
1390 Захват лямбды — [this]
1392 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1394   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetLoadNoneTransaction", "Set USD stage actor '{0}' actor to load no payloads"), FText::FromString(StageActor->GetActorLabel()) ));
1400   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1402   Вызывает ViewModel.SetLoadNoneRule()
1404   Если (StageActor->IsTemplate())
1406     Вызывает StageActor->SaveConfig()
```

<a id="sym-407706"></a>

## SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1414 · function

```
SUsdStage::FillPayloadsSubMenu::__anon6a72d31b2602()
```

Лямбда AST · строки 1414–1423

```
1413 Захват лямбды — [this]
1415 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1417   Если (!StageActor->GetUsdStage() || ViewModel.HasDefaultLoadRule())
1419     Возвращает StageActor->InitialLoadSet == EUsdInitialLoadSet::LoadNone
1422 Возвращает false
```

<a id="sym-407707"></a>

## SUsdStage::FillPurposesToLoadSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1431 · function

```
void SUsdStage::FillPurposesToLoadSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1431–1481

```
1433 Объявляет — auto AddPurposeEntry = [&](const EUsdPurpose& Purpose, const FText& Text) { MenuBuilder.AddMenuEntry( Text, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Purpose]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("PurposesToLoadTransaction", "Change purposes to load for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetPurposesToLoad((int32)((EUsdPurpose)StageActor->PurposesToLoad ^ Purpose)); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, Purpose]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return EnumHasAllFlags((EUsdPurpose)StageActor->PurposesToLoad, Purpose); } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
1478 Вызывает AddPurposeEntry(EUsdPurpose::Proxy, LOCTEXT("ProxyPurpose", "Proxy"))
1479 Вызывает AddPurposeEntry(EUsdPurpose::Render, LOCTEXT("RenderPurpose", "Render"))
1480 Вызывает AddPurposeEntry(EUsdPurpose::Guide, LOCTEXT("GuidePurpose", "Guide"))
```

<a id="sym-407708"></a>

## SUsdStage::FillPurposesToLoadSubMenu::__anon6a72d31b2702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1434 · function

```
SUsdStage::FillPurposesToLoadSubMenu::__anon6a72d31b2702(const EUsdPurpose& Purpose, const FText& Text)
```

Лямбда AST · строки 1434–1476

```
1433 Захват лямбды — [&]
1435 Вызывает MenuBuilder.AddMenuEntry( Text, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Purpose]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("PurposesToLoadTransaction", "Change purposes to load for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetPurposesToLoad((int32)((EUsdPurpose)StageActor->PurposesToLoad ^ Purpose)); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, Purpose]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return EnumHasAllFlags((EUsdPurpose)StageActor->PurposesToLoad, Purpose); } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-407709"></a>

## SUsdStage::FillPurposesToLoadSubMenu::__anon6a72d31b2702::__anon6a72d31b2802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1442 · function

```
SUsdStage::FillPurposesToLoadSubMenu::__anon6a72d31b2702::__anon6a72d31b2802()
```

Лямбда AST · строки 1442–1459

```
1441 Захват лямбды — [this, Purpose]
1443 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1445   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("PurposesToLoadTransaction", "Change purposes to load for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
1451   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1453   Вызывает StageActor->SetPurposesToLoad((int32)((EUsdPurpose)StageActor->PurposesToLoad ^ Purpose))
1454   Если (StageActor->IsTemplate())
1456     Вызывает StageActor->SaveConfig()
```

<a id="sym-407710"></a>

## SUsdStage::FillPurposesToLoadSubMenu::__anon6a72d31b2702::__anon6a72d31b2902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1464 · function

```
SUsdStage::FillPurposesToLoadSubMenu::__anon6a72d31b2702::__anon6a72d31b2902()
```

Лямбда AST · строки 1464–1470

```
1463 Захват лямбды — [this, Purpose]
1465 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1467   Возвращает EnumHasAllFlags((EUsdPurpose)StageActor->PurposesToLoad, Purpose)
1469 Возвращает false
```

<a id="sym-407711"></a>

## SUsdStage::FillRenderContextSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1483 · function

```
void SUsdStage::FillRenderContextSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1483–1540

```
1485 Объявляет — auto AddRenderContextEntry = [&](const FName& RenderContextName) { FText RenderContextText = FText::FromName(RenderContextName); if (RenderContextName == UnrealIdentifiers::UniversalRenderContext) { RenderContextText = FText::FromString(UnrealIdentifiers::UniversalRenderContextDisplayString); } MenuBuilder.AddMenuEntry( RenderContextText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, RenderContextName]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("RenderContextToLoadTransaction", "Change render context to load for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetRenderContext(RenderContextName); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, RenderContextName]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->RenderContext == RenderContextName; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
1536 Перебор — for (const FName& RenderContext : UsdUnreal::MaterialUtils::GetRegisteredRenderContexts())
1538   Вызывает AddRenderContextEntry(RenderContext)
```

<a id="sym-407712"></a>

## SUsdStage::FillRenderContextSubMenu::__anon6a72d31b2a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1486 · function

```
SUsdStage::FillRenderContextSubMenu::__anon6a72d31b2a02(const FName& RenderContextName)
```

Лямбда AST · строки 1486–1534

```
1485 Захват лямбды — [&]
1487 Объявляет — FText RenderContextText = FText::FromName(RenderContextName);
1488 Если (RenderContextName == UnrealIdentifiers::UniversalRenderContext)
1490   Записывает в RenderContextText значение FText::FromString(UnrealIdentifiers::UniversalRenderContextDisplayString)
1493 Вызывает MenuBuilder.AddMenuEntry( RenderContextText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, RenderContextName]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("RenderContextToLoadTransaction", "Change render context to load for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetRenderContext(RenderContextName); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, RenderContextName]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->RenderContext == RenderContextName; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407713"></a>

## SUsdStage::FillRenderContextSubMenu::__anon6a72d31b2a02::__anon6a72d31b2b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1500 · function

```
SUsdStage::FillRenderContextSubMenu::__anon6a72d31b2a02::__anon6a72d31b2b02()
```

Лямбда AST · строки 1500–1517

```
1499 Захват лямбды — [this, RenderContextName]
1501 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1503   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RenderContextToLoadTransaction", "Change render context to load for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
1509   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1511   Вызывает StageActor->SetRenderContext(RenderContextName)
1512   Если (StageActor->IsTemplate())
1514     Вызывает StageActor->SaveConfig()
```

<a id="sym-407714"></a>

## SUsdStage::FillRenderContextSubMenu::__anon6a72d31b2a02::__anon6a72d31b2c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1522 · function

```
SUsdStage::FillRenderContextSubMenu::__anon6a72d31b2a02::__anon6a72d31b2c02()
```

Лямбда AST · строки 1522–1528

```
1521 Захват лямбды — [this, RenderContextName]
1523 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1525   Возвращает StageActor->RenderContext == RenderContextName
1527 Возвращает false
```

<a id="sym-407715"></a>

## SUsdStage::FillMaterialPurposeSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1542 · function

```
void SUsdStage::FillMaterialPurposeSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1542–1686

```
1544 Записывает в MaterialPurposes значение { MakeShared<FString>(UnrealIdentifiers::MaterialAllPurpose), MakeShared<FString>(UnrealIdentifiers::MaterialPreviewPurpose), MakeShared<FString>(UnrealIdentifiers::MaterialFullPurpose) }
1551 Если (const UUsdProjectSettings* ProjectSettings = GetDefault<UUsdProjectSettings>())
1553   Вызывает MaterialPurposes.Reserve(MaterialPurposes.Num() + ProjectSettings->AdditionalMaterialPurposes.Num())
1555   Объявляет — TSet<FString> ExistingEntries = { UnrealIdentifiers::MaterialAllPurpose, UnrealIdentifiers::MaterialPreviewPurpose, UnrealIdentifiers::MaterialFullPurpose };
1561   Перебор — for (const FName& AdditionalPurpose : ProjectSettings->AdditionalMaterialPurposes)
1563     Объявляет — FString AdditionalPurposeStr = AdditionalPurpose.ToString();
1565     Если (!ExistingEntries.Contains(AdditionalPurposeStr))
1567       Вызывает ExistingEntries.Add(AdditionalPurposeStr)
1568       Вызывает MaterialPurposes.AddUnique(MakeShared<FString>(AdditionalPurposeStr))
1574 Объявляет — TSharedRef<SBox> Box = SNew(SBox) .Padding(FMargin(8.0f, 0.0f)) .VAlign(VAlign_Center) [ // We have to use TSharedPtr<FString> here as the combobox actually contains a list view. // Also, a regular SComboBox<FName> doesn't even call our OnGenerateWidget function in case the item is NAME_None,
		// and we do need that case for allPurpose.
		SNew(SComboBox<TSharedPtr<FString>>)
		.OptionsSource(&MaterialPurposes)
		.OnGenerateWidget_Lambda([&](TSharedPtr<FString> Option)
		{
			TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
			if (Option)
			{
				Widget = SNew(STextBlock)
					.Text(FText::FromString((*Option) == UnrealIdentifiers::MaterialAllPurpose
						? UnrealIdentifiers::MaterialAllPurposeText
						: *Option
					))
					.Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"));
			}

			return Widget.ToSharedRef();
		})
		.OnSelectionChanged_Lambda([this](TSharedPtr<FString> ChosenOption, ESelectInfo::Type SelectInfo)
		{
			if (ChosenOption)
			{
				if (AUsdStageActor* StageActor = GetStageActorOrCDO())
				{
					FScopedTransaction Transaction(FText::Format(
						LOCTEXT("ChangeMaterialPurpose", "Change selected material purpose for USD stage actor '{0}' to '{1}'"),
						FText::FromString(StageActor->GetActorLabel()),
						FText::FromString(ChosenOption.IsValid() ? *ChosenOption : TEXT(""))
					));

					// c.f. comment in SUsdStage::FillCollapsingSubMenu
					TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);

					StageActor->SetMaterialPurpose(**ChosenOption);
					if (StageActor->IsTemplate())
					{
						StageActor->SaveConfig();
					}
				}
			}
		})
		[
			SNew(SEditableTextBox)
			.Text_Lambda([this]() -> FText
			{
				if (AUsdStageActor* StageActor = GetStageActorOrCDO())
				{
					return FText::FromString(StageActor->MaterialPurpose == *UnrealIdentifiers::MaterialAllPurpose
						? UnrealIdentifiers::MaterialAllPurposeText
						: StageActor->MaterialPurpose.ToString()
					);
				}

				return FText::GetEmpty();
			})
			.Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
			.OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType)
			{
				if (CommitType != ETextCommit::OnEnter)
				{
					return;
				}

				FString NewPurposeString = NewText.ToString();
				FName NewPurpose = *NewPurposeString;

				bool bIsNew = true;
				for (const TSharedPtr<FString>& Purpose : MaterialPurposes)
				{
					if (Purpose && *Purpose == NewPurposeString)
					{
						bIsNew = false;
						break;
					}
				}

				if (bIsNew)
				{
					if (UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>())
					{
						ProjectSettings->AdditionalMaterialPurposes.AddUnique(NewPurpose);
						ProjectSettings->SaveConfig();
					}
				}

				if (AUsdStageActor* StageActor = GetStageActorOrCDO())
				{
					FScopedTransaction Transaction(FText::Format(
						LOCTEXT("TypeMaterialPurpose", "Change selected material purpose for USD stage actor '{0}' to '{1}'"), FText::FromString(StageActor->GetActorLabel()), NewText )); StageActor->SetMaterialPurpose(NewPurpose); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } }) ] ];
1684 Объявляет — const bool bNoIndent = true;
1685 Вызывает MenuBuilder.AddWidget(Box, FText::GetEmpty(), bNoIndent)
```

<a id="sym-407716"></a>

## SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b2d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1584 · function

```
SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b2d02(TSharedPtr<FString> Option)
```

Лямбда AST · строки 1584–1597

```
1583 Захват лямбды — [&]
1585 Объявляет — TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
1586 Если (Option)
1588   Записывает в Widget значение SNew(STextBlock) .Text(FText::FromString((*Option) == UnrealIdentifiers::MaterialAllPurpose ? UnrealIdentifiers::MaterialAllPurposeText : *Option )) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
1596 Возвращает Widget.ToSharedRef()
```

<a id="sym-407717"></a>

## SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b2e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1599 · function

```
SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b2e02(TSharedPtr<FString> ChosenOption, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 1599–1620

```
1598 Захват лямбды — [this]
1600 Если (ChosenOption)
1602   Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1604     Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ChangeMaterialPurpose", "Change selected material purpose for USD stage actor '{0}' to '{1}'"), FText::FromString(StageActor->GetActorLabel()), FText::FromString(ChosenOption.IsValid() ? *ChosenOption : TEXT("")) ));
1611     Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1613     Вызывает StageActor->SetMaterialPurpose(**ChosenOption)
1614     Если (StageActor->IsTemplate())
1616       Вызывает StageActor->SaveConfig()
```

<a id="sym-407718"></a>

## SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b2f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1624 · function

```
FText SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b2f02()
```

Лямбда AST · строки 1624–1634

```
1623 Захват лямбды — [this]
1625 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1627   Возвращает FText::FromString(StageActor->MaterialPurpose == *UnrealIdentifiers::MaterialAllPurpose ? UnrealIdentifiers::MaterialAllPurposeText : StageActor->MaterialPurpose.ToString() )
1633 Возвращает FText::GetEmpty()
```

<a id="sym-407719"></a>

## SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b3002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1637 · function

```
SUsdStage::FillMaterialPurposeSubMenu::__anon6a72d31b3002(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 1637–1679

```
1636 Захват лямбды — [this]
1638 Если (CommitType != ETextCommit::OnEnter)
1640   Завершает вызов без значения
1643 Объявляет — FString NewPurposeString = NewText.ToString();
1644 Объявляет — FName NewPurpose = *NewPurposeString;
1646 Объявляет — bool bIsNew = true;
1647 Перебор — for (const TSharedPtr<FString>& Purpose : MaterialPurposes)
1649   Если (Purpose && *Purpose == NewPurposeString)
1651     Записывает в bIsNew значение false
1652     Выходит из ближайшего цикла или switch — break;
1656 Если (bIsNew)
1658   Если (UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>())
1660     Вызывает ProjectSettings->AdditionalMaterialPurposes.AddUnique(NewPurpose)
1661     Вызывает ProjectSettings->SaveConfig()
1665 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1667   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("TypeMaterialPurpose", "Change selected material purpose for USD stage actor '{0}' to '{1}'"), FText::FromString(StageActor->GetActorLabel()), NewText ));
1673   Вызывает StageActor->SetMaterialPurpose(NewPurpose)
1674   Если (StageActor->IsTemplate())
1676     Вызывает StageActor->SaveConfig()
```

<a id="sym-407720"></a>

## SUsdStage::FillRootMotionSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1688 · function

```
void SUsdStage::FillRootMotionSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1688–1741

```
1690 Объявляет — auto AddRootMotionEntry = [&](const EUsdRootMotionHandling& HandlingStrategy, const FText& Text) { UEnum* Enum = StaticEnum<EUsdRootMotionHandling>(); FText ToolTip = Enum->GetToolTipTextByIndex(Enum->GetIndexByValue(static_cast<uint8>(HandlingStrategy))); MenuBuilder.AddMenuEntry( Text, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, HandlingStrategy]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("RootMotionHandlingTransaction", "Change root motion handling strategy for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetRootMotionHandling(HandlingStrategy); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, HandlingStrategy]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->RootMotionHandling == HandlingStrategy; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
1738 Вызывает AddRootMotionEntry(EUsdRootMotionHandling::NoAdditionalRootMotion, LOCTEXT("NoAdditionalRootMotionText", "No additional root motion"))
1739 Вызывает AddRootMotionEntry(EUsdRootMotionHandling::UseMotionFromSkelRoot, LOCTEXT("UseMotionFromSkelRootText", "Use motion from SkelRoot"))
1740 Вызывает AddRootMotionEntry(EUsdRootMotionHandling::UseMotionFromSkeleton, LOCTEXT("UseMotionFromSkeletonText", "Use motion from Skeleton"))
```

<a id="sym-407721"></a>

## SUsdStage::FillRootMotionSubMenu::__anon6a72d31b3102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1691 · function

```
SUsdStage::FillRootMotionSubMenu::__anon6a72d31b3102(const EUsdRootMotionHandling& HandlingStrategy, const FText& Text)
```

Лямбда AST · строки 1691–1736

```
1690 Захват лямбды — [&]
1692 Объявляет — UEnum* Enum = StaticEnum<EUsdRootMotionHandling>();
1693 Объявляет — FText ToolTip = Enum->GetToolTipTextByIndex(Enum->GetIndexByValue(static_cast<uint8>(HandlingStrategy)));
1695 Вызывает MenuBuilder.AddMenuEntry( Text, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, HandlingStrategy]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("RootMotionHandlingTransaction", "Change root motion handling strategy for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetRootMotionHandling(HandlingStrategy); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, HandlingStrategy]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->RootMotionHandling == HandlingStrategy; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407722"></a>

## SUsdStage::FillRootMotionSubMenu::__anon6a72d31b3102::__anon6a72d31b3202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1702 · function

```
SUsdStage::FillRootMotionSubMenu::__anon6a72d31b3102::__anon6a72d31b3202()
```

Лямбда AST · строки 1702–1719

```
1701 Захват лямбды — [this, HandlingStrategy]
1703 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1705   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("RootMotionHandlingTransaction", "Change root motion handling strategy for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
1711   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1713   Вызывает StageActor->SetRootMotionHandling(HandlingStrategy)
1714   Если (StageActor->IsTemplate())
1716     Вызывает StageActor->SaveConfig()
```

<a id="sym-407723"></a>

## SUsdStage::FillRootMotionSubMenu::__anon6a72d31b3102::__anon6a72d31b3302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1724 · function

```
SUsdStage::FillRootMotionSubMenu::__anon6a72d31b3102::__anon6a72d31b3302()
```

Лямбда AST · строки 1724–1730

```
1723 Захват лямбды — [this, HandlingStrategy]
1725 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1727   Возвращает StageActor->RootMotionHandling == HandlingStrategy
1729 Возвращает false
```

<a id="sym-407724"></a>

## SUsdStage::FillFallbackCollisionTypeMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1743 · function

```
void SUsdStage::FillFallbackCollisionTypeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1743–1800

```
1745 Объявляет — auto AddFallbackCollisionTypeEntry = [&](const EUsdCollisionType& NewFallbackType, const FText& Text) { UEnum* Enum = StaticEnum<EUsdCollisionType>(); FText ToolTip = Enum->GetToolTipTextByIndex(Enum->GetIndexByValue(static_cast<uint8>(NewFallbackType))); MenuBuilder.AddMenuEntry( Text, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, NewFallbackType]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("FallbackCollisionTypeTransaction", "Change fallback collision type for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetFallbackCollisionType(NewFallbackType); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, NewFallbackType]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->FallbackCollisionType == NewFallbackType; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
1793 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::None, LOCTEXT("CollisionNone", "None"))
1794 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::ConvexDecomposition, LOCTEXT("CollisionConvexDecomposition", "Convex decomposition"))
1795 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::ConvexHull, LOCTEXT("CollisionConvexHull", "Convex hull"))
1796 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::Sphere, LOCTEXT("CollisionSphere", "Sphere"))
1797 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::Cube, LOCTEXT("CollisionCube", "Cube"))
1798 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::MeshSimplification, LOCTEXT("CollisionMeshSimplification", "Mesh simplification"))
1799 Вызывает AddFallbackCollisionTypeEntry(EUsdCollisionType::Capsule, LOCTEXT("CollisionCapsule", "Capsule"))
```

<a id="sym-407725"></a>

## SUsdStage::FillFallbackCollisionTypeMenu::__anon6a72d31b3402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1746 · function

```
SUsdStage::FillFallbackCollisionTypeMenu::__anon6a72d31b3402(const EUsdCollisionType& NewFallbackType, const FText& Text)
```

Лямбда AST · строки 1746–1791

```
1745 Захват лямбды — [&]
1747 Объявляет — UEnum* Enum = StaticEnum<EUsdCollisionType>();
1748 Объявляет — FText ToolTip = Enum->GetToolTipTextByIndex(Enum->GetIndexByValue(static_cast<uint8>(NewFallbackType)));
1750 Вызывает MenuBuilder.AddMenuEntry( Text, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, NewFallbackType]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("FallbackCollisionTypeTransaction", "Change fallback collision type for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetFallbackCollisionType(NewFallbackType); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this, NewFallbackType]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->FallbackCollisionType == NewFallbackType; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407726"></a>

## SUsdStage::FillFallbackCollisionTypeMenu::__anon6a72d31b3402::__anon6a72d31b3502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1757 · function

```
SUsdStage::FillFallbackCollisionTypeMenu::__anon6a72d31b3402::__anon6a72d31b3502()
```

Лямбда AST · строки 1757–1774

```
1756 Захват лямбды — [this, NewFallbackType]
1758 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1760   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("FallbackCollisionTypeTransaction", "Change fallback collision type for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
1766   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1768   Вызывает StageActor->SetFallbackCollisionType(NewFallbackType)
1769   Если (StageActor->IsTemplate())
1771     Вызывает StageActor->SaveConfig()
```

<a id="sym-407727"></a>

## SUsdStage::FillFallbackCollisionTypeMenu::__anon6a72d31b3402::__anon6a72d31b3602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1779 · function

```
SUsdStage::FillFallbackCollisionTypeMenu::__anon6a72d31b3402::__anon6a72d31b3602()
```

Лямбда AST · строки 1779–1785

```
1778 Захват лямбды — [this, NewFallbackType]
1780 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1782   Возвращает StageActor->FallbackCollisionType == NewFallbackType
1784 Возвращает false
```

<a id="sym-407728"></a>

## SUsdStage::FillSubdivisionLevelSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1802 · function

```
void SUsdStage::FillSubdivisionLevelSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1802–1828

```
1804 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1806   Записывает в CurrentSubdivisionLevel значение StageActor->SubdivisionLevel
1809 Объявляет — static IConsoleVariable* MaxSubdivCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("USD.Subdiv.MaxSubdivLevel"));
1810 Объявляет — const int32 MaxSubdivLevel = MaxSubdivCvar ? MaxSubdivCvar->GetInt() : 0;
1813 Объявляет — TSharedRef<SSpinBox<int32>> Slider = SNew(SSpinBox<int32>) .MinValue(0) .MaxValue(MaxSubdivLevel) .ToolTipText(LOCTEXT( "SubdivLevelSliderTooltip", "Subdivision level to use for all subdivision meshes on the opened stage. 0 means 'don't subdivide'. The maximum level of subdivision allowed can be configured via the 'USD.Subdiv.MaxSubdivLevel' cvar." )) .Value(this, &SUsdStage::GetSubdivisionLevelValue) .OnValueChanged(this, &SUsdStage::OnSubdivisionLevelValueChanged) .SupportDynamicSliderMaxValue(true) .OnValueCommitted(this, &SUsdStage::OnSubdivisionLevelValueCommitted);
1826 Объявляет — const bool bNoIndent = true;
1827 Вызывает MenuBuilder.AddWidget(Slider, FText::FromString(TEXT("Subdivision level: ")), bNoIndent)
```

<a id="sym-407729"></a>

## SUsdStage::FillMetadataSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1830 · function

```
void SUsdStage::FillMetadataSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1830–1906

```
1832 Объявляет — AUsdStageActor* StageActor = GetStageActorOrCDO();
1833 Если (!StageActor)
1835   Завершает вызов без значения
1838 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1840 Объявляет — FDetailsViewArgs DetailsViewArgs;
1841 Записывает в DetailsViewArgs.bAllowSearch значение false
1842 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
1843 Записывает в DetailsViewArgs.ColumnWidth значение 0.5
1844 Объявляет — TSharedRef<IDetailsView> DetailView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
1846 Вызывает DetailView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda( [](const FPropertyAndParent& PropertyAndParent) -> bool { static const FName MetadataOptionsName = GET_MEMBER_NAME_CHECKED(AUsdStageActor, MetadataOptions); const FName PropertyName = PropertyAndParent.Property.GetFName(); if (PropertyName == MetadataOptionsName) { return true; } for (const FProperty* ParentProp : PropertyAndParent.ParentProperties) { const FName ParentPropertyName = ParentProp->GetFName(); if (ParentPropertyName == MetadataOptionsName) { return true; } } return false; } ))
1869 Вызывает DetailView->SetIsCustomRowVisibleDelegate(FIsCustomRowVisible::CreateLambda( [](FName RowName, FName ParentName) -> bool { static const FName FilterPropertyName = GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, BlockedPrefixFilters); return RowName == FilterPropertyName; } ))
1876 Вызывает DetailView->SetObject(StageActor)
1878 Вызывает DetailView->OnFinishedChangingProperties().AddLambda( [this](const FPropertyChangedEvent& PropertyChangedEvent) { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } )
1894 Объявляет — TSharedRef<SBox> Box = SNew(SBox) .Padding(FMargin(0.0f, 0.0f)) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .WidthOverride(500) [ DetailView ];
1904 Объявляет — const bool bNoIndent = true;
1905 Вызывает MenuBuilder.AddWidget(Box, FText::GetEmpty(), bNoIndent)
```

<a id="sym-407730"></a>

## SUsdStage::FillMetadataSubMenu::__anon6a72d31b3702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1848 · function

```
bool SUsdStage::FillMetadataSubMenu::__anon6a72d31b3702(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 1848–1867

```
1847 Захват лямбды — []
1849 Объявляет — static const FName MetadataOptionsName = GET_MEMBER_NAME_CHECKED(AUsdStageActor, MetadataOptions);
1851 Объявляет — const FName PropertyName = PropertyAndParent.Property.GetFName();
1852 Если (PropertyName == MetadataOptionsName)
1854   Возвращает true
1857 Перебор — for (const FProperty* ParentProp : PropertyAndParent.ParentProperties)
1859   Объявляет — const FName ParentPropertyName = ParentProp->GetFName();
1860   Если (ParentPropertyName == MetadataOptionsName)
1862     Возвращает true
1866 Возвращает false
```

<a id="sym-407731"></a>

## SUsdStage::FillMetadataSubMenu::__anon6a72d31b3802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1871 · function

```
bool SUsdStage::FillMetadataSubMenu::__anon6a72d31b3802(FName RowName, FName ParentName)
```

Лямбда AST · строки 1871–1874

```
1870 Захват лямбды — []
1872 Объявляет — static const FName FilterPropertyName = GET_MEMBER_NAME_CHECKED(FUsdMetadataImportOptions, BlockedPrefixFilters);
1873 Возвращает RowName == FilterPropertyName
```

<a id="sym-407732"></a>

## SUsdStage::FillMetadataSubMenu::__anon6a72d31b3902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1880 · function

```
SUsdStage::FillMetadataSubMenu::__anon6a72d31b3902(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 1880–1888

```
1879 Захват лямбды — [this]
1881 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1883   Если (StageActor->IsTemplate())
1885     Вызывает StageActor->SaveConfig()
```

<a id="sym-407733"></a>

## SUsdStage::FillCollapsingSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1908 · function

```
void SUsdStage::FillCollapsingSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1908–2121

```
1910 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MergeIdenticalMaterialSlots", "Merge identical material slots"), LOCTEXT( "MergeIdenticalMaterialSlots_ToolTip", "If enabled, when multiple mesh prims are collapsed into a single static mesh, identical material slots are merged into one " "slot.\nOtherwise, material slots are simply appended to the list." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("MergeIdenticalMaterialSlotsTransaction", "Toggle bMergeIdenticalMaterialSlots on USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment within AddKindToCollapseEntry just below TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetMergeIdenticalMaterialSlots(!StageActor->bMergeIdenticalMaterialSlots); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->bMergeIdenticalMaterialSlots; } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1956 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UsePrimKindsForCollapsing", "Use prim kinds for collapsing"), LOCTEXT( "UsePrimKindsForCollapsing_ToolTip", "Use KindsToCollapse to determine when to collapse prim subtrees or not (defaults to enabled).\nDisable this if you want to prevent collapsing, or to control it manually by right-clicking on individual prims." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("UsePrimKindsForCollapsingTransaction", "Toggle bUsePrimKindsForCollapsing on USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment within AddKindToCollapseEntry just below TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetUsePrimKindsForCollapsing(!StageActor->bUsePrimKindsForCollapsing); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->bUsePrimKindsForCollapsing; } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
2001 Объявляет — auto AddKindToCollapseEntry = [&](const EUsdDefaultKind Kind, const FText& Text, FCanExecuteAction CanExecuteAction) { MenuBuilder.AddMenuEntry( Text, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Text, Kind]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT( "ToggleCollapsingTransaction", "Toggle asset and component collapsing for kind '{0}' on USD stage actor '{1}'" ), Text, FText::FromString(StageActor->GetActorLabel()) )); // When we change our kinds to collapse, we'll end up loading the stage again and refreshing our selection.
							// We'll take care to try to re-select the same prims within SUsdStage::Refresh after the refresh is complete, // but if selection sync is on we'll also later on try updating our prim selection to match our component selection.
							// Not only is this "selection spam" is very visible on the USD Stage Editor, if our originally selected component
							// was just collapsed away, we'd end up updating our prim selection to point to the parent prim instead // (the collapsing root), which is not ideal. TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetKindsToCollapse((int32)((EUsdDefaultKind)StageActor->KindsToCollapse ^ Kind)); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), CanExecuteAction, FIsActionChecked::CreateLambda( [this, Kind]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return EnumHasAllFlags((EUsdDefaultKind)StageActor->KindsToCollapse, Kind); } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
2055 Вызывает MenuBuilder.BeginSection("Kinds to collapse", LOCTEXT("KindsToCollapse", "Kinds to collapse"))
2057 Вызывает AddKindToCollapseEntry(EUsdDefaultKind::Model, LOCTEXT("ModelKind", "Model"), FCanExecuteAction{})
2059 Вызывает AddKindToCollapseEntry( EUsdDefaultKind::Component, LOCTEXT("ModelComponent", "   Component"), FCanExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { // If we're collapsing all "model" kinds, the all "component"s should be collapsed anyway if (!EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Model)) { return true; } } return false; } ) )
2079 Вызывает AddKindToCollapseEntry( EUsdDefaultKind::Group, LOCTEXT("ModelGroup", "   Group"), FCanExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { if (!EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Model)) { return true; } } return false; } ) )
2098 Вызывает AddKindToCollapseEntry( EUsdDefaultKind::Assembly, LOCTEXT("ModelAssembly", "      Assembly"), FCanExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { if (!EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Model) && !EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Group)) { return true; } } return false; } ) )
2118 Вызывает AddKindToCollapseEntry(EUsdDefaultKind::Subcomponent, LOCTEXT("ModelSubcomponent", "Subcomponent"), FCanExecuteAction{})
2120 Вызывает MenuBuilder.EndSection()
```

<a id="sym-407734"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1921 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3a02()
```

Лямбда AST · строки 1921–1938

```
1920 Захват лямбды — [this]
1922 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1924   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("MergeIdenticalMaterialSlotsTransaction", "Toggle bMergeIdenticalMaterialSlots on USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
1930   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1932   Вызывает StageActor->SetMergeIdenticalMaterialSlots(!StageActor->bMergeIdenticalMaterialSlots)
1933   Если (StageActor->IsTemplate())
1935     Вызывает StageActor->SaveConfig()
```

<a id="sym-407735"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1943 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3b02()
```

Лямбда AST · строки 1943–1949

```
1942 Захват лямбды — [this]
1944 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1946   Возвращает StageActor->bMergeIdenticalMaterialSlots
1948 Возвращает false
```

<a id="sym-407736"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1966 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3c02()
```

Лямбда AST · строки 1966–1983

```
1965 Захват лямбды — [this]
1967 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1969   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("UsePrimKindsForCollapsingTransaction", "Toggle bUsePrimKindsForCollapsing on USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
1975   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
1977   Вызывает StageActor->SetUsePrimKindsForCollapsing(!StageActor->bUsePrimKindsForCollapsing)
1978   Если (StageActor->IsTemplate())
1980     Вызывает StageActor->SaveConfig()
```

<a id="sym-407737"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 1988 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3d02()
```

Лямбда AST · строки 1988–1994

```
1987 Захват лямбды — [this]
1989 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
1991   Возвращает StageActor->bUsePrimKindsForCollapsing
1993 Возвращает false
```

<a id="sym-407738"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2002 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3e02(const EUsdDefaultKind Kind, const FText& Text, FCanExecuteAction CanExecuteAction)
```

Лямбда AST · строки 2002–2053

```
2001 Захват лямбды — [&]
2003 Вызывает MenuBuilder.AddMenuEntry( Text, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, Text, Kind]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT( "ToggleCollapsingTransaction", "Toggle asset and component collapsing for kind '{0}' on USD stage actor '{1}'" ), Text, FText::FromString(StageActor->GetActorLabel()) )); // When we change our kinds to collapse, we'll end up loading the stage again and refreshing our selection.
							// We'll take care to try to re-select the same prims within SUsdStage::Refresh after the refresh is complete, // but if selection sync is on we'll also later on try updating our prim selection to match our component selection.
							// Not only is this "selection spam" is very visible on the USD Stage Editor, if our originally selected component
							// was just collapsed away, we'd end up updating our prim selection to point to the parent prim instead // (the collapsing root), which is not ideal. TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetKindsToCollapse((int32)((EUsdDefaultKind)StageActor->KindsToCollapse ^ Kind)); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), CanExecuteAction, FIsActionChecked::CreateLambda( [this, Kind]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return EnumHasAllFlags((EUsdDefaultKind)StageActor->KindsToCollapse, Kind); } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-407739"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3e02::__anon6a72d31b3f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2010 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3e02::__anon6a72d31b3f02()
```

Лямбда AST · строки 2010–2036

```
2009 Захват лямбды — [this, Text, Kind]
2011 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2013   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT( "ToggleCollapsingTransaction", "Toggle asset and component collapsing for kind '{0}' on USD stage actor '{1}'" ), Text, FText::FromString(StageActor->GetActorLabel()) ));
2028   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2030   Вызывает StageActor->SetKindsToCollapse((int32)((EUsdDefaultKind)StageActor->KindsToCollapse ^ Kind))
2031   Если (StageActor->IsTemplate())
2033     Вызывает StageActor->SaveConfig()
```

<a id="sym-407740"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3e02::__anon6a72d31b4002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2041 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b3e02::__anon6a72d31b4002()
```

Лямбда AST · строки 2041–2047

```
2040 Захват лямбды — [this, Kind]
2042 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2044   Возвращает EnumHasAllFlags((EUsdDefaultKind)StageActor->KindsToCollapse, Kind)
2046 Возвращает false
```

<a id="sym-407741"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b4102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2064 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b4102()
```

Лямбда AST · строки 2064–2075

```
2063 Захват лямбды — [this]
2065 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2068   Если (!EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Model))
2070     Возвращает true
2074 Возвращает false
```

<a id="sym-407742"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b4202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2084 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b4202()
```

Лямбда AST · строки 2084–2094

```
2083 Захват лямбды — [this]
2085 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2087   Если (!EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Model))
2089     Возвращает true
2093 Возвращает false
```

<a id="sym-407743"></a>

## SUsdStage::FillCollapsingSubMenu::__anon6a72d31b4302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2103 · function

```
SUsdStage::FillCollapsingSubMenu::__anon6a72d31b4302()
```

Лямбда AST · строки 2103–2114

```
2102 Захват лямбды — [this]
2104 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2106   Если (!EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Model) && !EnumHasAnyFlags((EUsdDefaultKind)StageActor->KindsToCollapse, EUsdDefaultKind::Group))
2109     Возвращает true
2113 Возвращает false
```

<a id="sym-407744"></a>

## SUsdStage::FillShareAssetsSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2123 · function

```
void SUsdStage::FillShareAssetsSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2123–2171

```
2125 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShareAssetsForIdenticalPrims_Text", "Share Assets for Identical Prims"), LOCTEXT( "bShareAssetsForIdenticalPrims_ToolTip", "If true, whenever two prims would have generated identical UAssets (like identical StaticMeshes or materials) then only one instance of " "that asset is generated, and the asset is shared by the components generated for both prims. If false, we will generate a dedicated " "asset for each prim." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("ShareAssetsForIdenticalPrims_Transaction", "Toggle bShareAssetsForIdenticalPrims on USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment within AddKindToCollapseEntry just below TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetShareAssetsForIdenticalPrims(!StageActor->bShareAssetsForIdenticalPrims); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->bShareAssetsForIdenticalPrims; } return false; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-407745"></a>

## SUsdStage::FillShareAssetsSubMenu::__anon6a72d31b4402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2137 · function

```
SUsdStage::FillShareAssetsSubMenu::__anon6a72d31b4402()
```

Лямбда AST · строки 2137–2154

```
2136 Захват лямбды — [this]
2138 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2140   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("ShareAssetsForIdenticalPrims_Transaction", "Toggle bShareAssetsForIdenticalPrims on USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
2146   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2148   Вызывает StageActor->SetShareAssetsForIdenticalPrims(!StageActor->bShareAssetsForIdenticalPrims)
2149   Если (StageActor->IsTemplate())
2151     Вызывает StageActor->SaveConfig()
```

<a id="sym-407746"></a>

## SUsdStage::FillShareAssetsSubMenu::__anon6a72d31b4502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2159 · function

```
SUsdStage::FillShareAssetsSubMenu::__anon6a72d31b4502()
```

Лямбда AST · строки 2159–2165

```
2158 Захват лямбды — [this]
2160 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2162   Возвращает StageActor->bShareAssetsForIdenticalPrims
2164 Возвращает false
```

<a id="sym-407747"></a>

## SUsdStage::FillInterpolationTypeSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2173 · function

```
void SUsdStage::FillInterpolationTypeSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2173–2262

```
2175 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LinearType", "Linear"), LOCTEXT("LinearType_ToolTip", "Attribute values are linearly interpolated between authored values"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetLinearInterpolationType", "Set USD stage actor '{0}' to linear interpolation"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetInterpolationType(EUsdInterpolationType::Linear); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->InterpolationType == EUsdInterpolationType::Linear; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
2217 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HeldType", "Held"), LOCTEXT( "HeldType_ToolTip", "Attribute values are held constant between authored values. An attribute's value will be equal to the nearest preceding authored value. " "If there is no preceding authored value, the value will be equal to the nearest subsequent value." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetHeldInterpolationType", "Set USD stage actor '{0}' to held interpolation"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetInterpolationType(EUsdInterpolationType::Held); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->InterpolationType == EUsdInterpolationType::Held; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407748"></a>

## SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2182 · function

```
SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4602()
```

Лямбда AST · строки 2182–2199

```
2181 Захват лямбды — [this]
2183 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2185   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetLinearInterpolationType", "Set USD stage actor '{0}' to linear interpolation"), FText::FromString(StageActor->GetActorLabel()) ));
2191   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2193   Вызывает StageActor->SetInterpolationType(EUsdInterpolationType::Linear)
2194   Если (StageActor->IsTemplate())
2196     Вызывает StageActor->SaveConfig()
```

<a id="sym-407749"></a>

## SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2204 · function

```
SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4702()
```

Лямбда AST · строки 2204–2210

```
2203 Захват лямбды — [this]
2205 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2207   Возвращает StageActor->InterpolationType == EUsdInterpolationType::Linear
2209 Возвращает false
```

<a id="sym-407750"></a>

## SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2228 · function

```
SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4802()
```

Лямбда AST · строки 2228–2245

```
2227 Захват лямбды — [this]
2229 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2231   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetHeldInterpolationType", "Set USD stage actor '{0}' to held interpolation"), FText::FromString(StageActor->GetActorLabel()) ));
2237   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2239   Вызывает StageActor->SetInterpolationType(EUsdInterpolationType::Held)
2240   Если (StageActor->IsTemplate())
2242     Вызывает StageActor->SaveConfig()
```

<a id="sym-407751"></a>

## SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2250 · function

```
SUsdStage::FillInterpolationTypeSubMenu::__anon6a72d31b4902()
```

Лямбда AST · строки 2250–2256

```
2249 Захват лямбды — [this]
2251 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2253   Возвращает StageActor->InterpolationType == EUsdInterpolationType::Held
2255 Возвращает false
```

<a id="sym-407752"></a>

## SUsdStage::FillGeometryCacheImportSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2264 · function

```
void SUsdStage::FillGeometryCacheImportSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2264–2395

```
2266 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportNever", "Never"), LOCTEXT("ImportNever_ToolTip", "Geometry Caches are not imported as persistent assets and are always streamed from the stage instead."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetGeometryCacheImportNever", "Set USD stage actor '{0}' to not import geometry caches"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetGeometryCacheImport(EGeometryCacheImport::Never); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->GeometryCacheImport == EGeometryCacheImport::Never; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
2308 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportOnLoad", "On Load"), LOCTEXT("ImportOnLoad_ToolTip", "Geometry Caches are imported as persistents assets on stage load and played back from them."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetGeometryCacheImportOnLoad", "Set USD stage actor '{0}' to import geometry caches on stage load"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetGeometryCacheImport(EGeometryCacheImport::OnLoad); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->GeometryCacheImport == EGeometryCacheImport::OnLoad; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
2350 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportOnSave", "On Save"), LOCTEXT( "ImportOnSave_ToolTip", "Geometry Caches are streamed from the stage until they are saved at which time they will be imported as persistent assets " "and played back from them instead." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { FScopedTransaction Transaction(FText::Format( LOCTEXT("SetGeometryCacheImportOnSave", "Set USD stage actor '{0}' to import geometry caches on save"), FText::FromString(StageActor->GetActorLabel()) )); // c.f. comment in SUsdStage::FillCollapsingSubMenu TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true); StageActor->SetGeometryCacheImport(EGeometryCacheImport::OnSave); if (StageActor->IsTemplate()) { StageActor->SaveConfig(); } } } ), FCanExecuteAction{}, FIsActionChecked::CreateLambda( [this]() { if (AUsdStageActor* StageActor = GetStageActorOrCDO()) { return StageActor->GeometryCacheImport == EGeometryCacheImport::OnSave; } return false; } ) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407753"></a>

## SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2273 · function

```
SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4a02()
```

Лямбда AST · строки 2273–2290

```
2272 Захват лямбды — [this]
2274 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2276   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetGeometryCacheImportNever", "Set USD stage actor '{0}' to not import geometry caches"), FText::FromString(StageActor->GetActorLabel()) ));
2282   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2284   Вызывает StageActor->SetGeometryCacheImport(EGeometryCacheImport::Never)
2285   Если (StageActor->IsTemplate())
2287     Вызывает StageActor->SaveConfig()
```

<a id="sym-407754"></a>

## SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2295 · function

```
SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4b02()
```

Лямбда AST · строки 2295–2301

```
2294 Захват лямбды — [this]
2296 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2298   Возвращает StageActor->GeometryCacheImport == EGeometryCacheImport::Never
2300 Возвращает false
```

<a id="sym-407755"></a>

## SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2315 · function

```
SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4c02()
```

Лямбда AST · строки 2315–2332

```
2314 Захват лямбды — [this]
2316 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2318   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetGeometryCacheImportOnLoad", "Set USD stage actor '{0}' to import geometry caches on stage load"), FText::FromString(StageActor->GetActorLabel()) ));
2324   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2326   Вызывает StageActor->SetGeometryCacheImport(EGeometryCacheImport::OnLoad)
2327   Если (StageActor->IsTemplate())
2329     Вызывает StageActor->SaveConfig()
```

<a id="sym-407756"></a>

## SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2337 · function

```
SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4d02()
```

Лямбда AST · строки 2337–2343

```
2336 Захват лямбды — [this]
2338 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2340   Возвращает StageActor->GeometryCacheImport == EGeometryCacheImport::OnLoad
2342 Возвращает false
```

<a id="sym-407757"></a>

## SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2361 · function

```
SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4e02()
```

Лямбда AST · строки 2361–2378

```
2360 Захват лямбды — [this]
2362 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2364   Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SetGeometryCacheImportOnSave", "Set USD stage actor '{0}' to import geometry caches on save"), FText::FromString(StageActor->GetActorLabel()) ));
2370   Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
2372   Вызывает StageActor->SetGeometryCacheImport(EGeometryCacheImport::OnSave)
2373   Если (StageActor->IsTemplate())
2375     Вызывает StageActor->SaveConfig()
```

<a id="sym-407758"></a>

## SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2383 · function

```
SUsdStage::FillGeometryCacheImportSubMenu::__anon6a72d31b4f02()
```

Лямбда AST · строки 2383–2389

```
2382 Захват лямбды — [this]
2384 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2386   Возвращает StageActor->GeometryCacheImport == EGeometryCacheImport::OnSave
2388 Возвращает false
```

<a id="sym-407759"></a>

## SUsdStage::FillSelectionSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2397 · function

```
void SUsdStage::FillSelectionSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2397–2456

```
2399 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SynchronizeText", "Synchronize with Editor"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { if (UUsdStageEditorSettings* Settings = GetMutableDefault<UUsdStageEditorSettings>()) { Settings->bSelectionSynced = !Settings->bSelectionSynced; Settings->SaveConfig(); } // Immediately sync the selection, but only if the results are obvious (i.e. either our prim selection or viewport selection are // empty) if (GEditor) { int32 NumPrimsSelected = UsdStageTreeView->GetNumItemsSelected(); int32 NumViewportSelected = FMath::Max(GEditor->GetSelectedComponentCount(), GEditor->GetSelectedActorCount()); if (NumPrimsSelected == 0) { USelection* Selection = GEditor->GetSelectedComponentCount() > 0 ? GEditor->GetSelectedComponents() : GEditor->GetSelectedActors(); OnViewportSelectionChanged(Selection); } else if (NumViewportSelected == 0) { TGuardValue<bool> SelectionLoopGuard(bUpdatingViewportSelection, true); SUSDStageImpl::SelectGeneratedComponentsAndActors( ViewModel.UsdStageActor.Get(), UsdStageTreeView->GetSelectedPrimPaths() ); } } } ), FCanExecuteAction::CreateLambda( []() { return true; } ), FIsActionChecked::CreateLambda( []() { const UUsdStageEditorSettings* Settings = GetDefault<UUsdStageEditorSettings>(); return Settings && Settings->bSelectionSynced; } ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-407760"></a>

## SUsdStage::FillSelectionSubMenu::__anon6a72d31b5002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2406 · function

```
SUsdStage::FillSelectionSubMenu::__anon6a72d31b5002()
```

Лямбда AST · строки 2406–2437

```
2405 Захват лямбды — [this]
2407 Если (UUsdStageEditorSettings* Settings = GetMutableDefault<UUsdStageEditorSettings>())
2409   Записывает в Settings->bSelectionSynced значение !Settings->bSelectionSynced
2410   Вызывает Settings->SaveConfig()
2415 Если (GEditor)
2417   Объявляет — int32 NumPrimsSelected = UsdStageTreeView->GetNumItemsSelected();
2418   Объявляет — int32 NumViewportSelected = FMath::Max(GEditor->GetSelectedComponentCount(), GEditor->GetSelectedActorCount());
2420   Если (NumPrimsSelected == 0)
2422     Объявляет — USelection* Selection = GEditor->GetSelectedComponentCount() > 0 ? GEditor->GetSelectedComponents() : GEditor->GetSelectedActors();
2425     Вызывает OnViewportSelectionChanged(Selection)
2427   Иначе
2427     Если (NumViewportSelected == 0)
2429       Объявляет — TGuardValue<bool> SelectionLoopGuard(bUpdatingViewportSelection, true);
2431       Вызывает SUSDStageImpl::SelectGeneratedComponentsAndActors( ViewModel.UsdStageActor.Get(), UsdStageTreeView->GetSelectedPrimPaths() )
```

<a id="sym-407761"></a>

## SUsdStage::FillSelectionSubMenu::__anon6a72d31b5102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2441 · function

```
SUsdStage::FillSelectionSubMenu::__anon6a72d31b5102()
```

Лямбда AST · строки 2441–2443

```
2440 Захват лямбды — []
2442 Возвращает true
```

<a id="sym-407762"></a>

## SUsdStage::FillSelectionSubMenu::__anon6a72d31b5202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2447 · function

```
SUsdStage::FillSelectionSubMenu::__anon6a72d31b5202()
```

Лямбда AST · строки 2447–2450

```
2446 Захват лямбды — []
2448 Объявляет — const UUsdStageEditorSettings* Settings = GetDefault<UUsdStageEditorSettings>();
2449 Возвращает Settings && Settings->bSelectionSynced
```

<a id="sym-407763"></a>

## SUsdStage::FillNaniteThresholdSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2458 · function

```
void SUsdStage::FillNaniteThresholdSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2458–2477

```
2460 Если (AUsdStageActor* StageActor = GetStageActorOrCDO())
2462   Записывает в CurrentNaniteThreshold значение StageActor->NaniteTriangleThreshold
2466 Объявляет — TSharedRef<SSpinBox<int32>> Slider = SNew(SSpinBox<int32>) .MinValue(0) .ToolTipText(LOCTEXT("TriangleThresholdTooltip", "Try enabling Nanite for static meshes that are generated with at least this many triangles")) .Value(this, &SUsdStage::GetNaniteTriangleThresholdValue) .OnValueChanged(this, &SUsdStage::OnNaniteTriangleThresholdValueChanged) .SupportDynamicSliderMaxValue(true) .OnValueCommitted(this, &SUsdStage::OnNaniteTriangleThresholdValueCommitted);
2475 Объявляет — const bool bNoIndent = true;
2476 Вызывает MenuBuilder.AddWidget(Slider, FText::FromString(TEXT("Triangle threshold: ")), bNoIndent)
```

<a id="sym-407764"></a>

## SUsdStage::FileNew

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2479 · function

```
void SUsdStage::FileNew()
```

Передаёт управление ViewModel.NewStage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2479–2482

```
2481 Вызывает ViewModel.NewStage()
```

<a id="sym-407765"></a>

## SUsdStage::FileOpen

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2484 · function

```
void SUsdStage::FileOpen(const FString & FilePath)
```

AST · строки 2484–2499

```
2486 Объявляет — FString FilePathCopy = FilePath;
2487 Если (FilePathCopy.IsEmpty())
2489   Объявляет — TOptional<FString> UsdFilePath = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Open);
2490   Если (!UsdFilePath.IsSet())
2492     Завершает вызов без значения
2495   Записывает в FilePathCopy значение UsdFilePath.GetValue()
2498 Вызывает OpenStage(*FilePathCopy)
```

<a id="sym-407766"></a>

## SUsdStage::FileSave

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2501 · function

```
void SUsdStage::FileSave(const FString & FilePath)
```

AST · строки 2501–2539

```
2503 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2504 Если (!StageActor)
2506   Завершает вызов без значения
2509 Объявляет — UE::FUsdStage UsdStage = static_cast<const AUsdStageActor*>(StageActor)->GetUsdStage();
2510 Если (!UsdStage)
2512   Завершает вызов без значения
2515 Если (UE::FSdfLayer RootLayer = UsdStage.GetRootLayer())
2517   Объявляет — FString RealPath = RootLayer.GetRealPath();
2518   Если (FPaths::FileExists(RealPath))
2520     Вызывает ViewModel.SaveStage()
2522   Иначе
2524     Объявляет — FString FilePathCopy = FilePath;
2525     Если (FilePathCopy.IsEmpty())
2527       Объявляет — TOptional<FString> UsdFilePath = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Save);
2528       Если (!UsdFilePath.IsSet())
2530         Завершает вызов без значения
2533       Записывает в FilePathCopy значение UsdFilePath.GetValue()
2536     Вызывает ViewModel.SaveStageAs(*FilePathCopy)
```

<a id="sym-407767"></a>

## SUsdStage::FileExportAllLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2541 · function

```
void SUsdStage::FileExportAllLayers(const FString & OutputDirectory)
```

AST · строки 2541–2688

```
2543 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2544 Если (!StageActor)
2546   Завершает вызов без значения
2549 Объявляет — UE::FUsdStage UsdStage = StageActor->GetUsdStage();
2550 Если (!UsdStage)
2552   Завершает вызов без значения
2555 Объявляет — const bool bIncludeClipLayers = false;
2556 Объявляет — TArray<UE::FSdfLayer> LayerStack = UsdStage.GetUsedLayers(bIncludeClipLayers);
2557 Если (LayerStack.Num() < 1)
2559   Завершает вызов без значения
2562 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2563 Если (!DesktopPlatform)
2565   Завершает вызов без значения
2568 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
2569 Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
2573 Объявляет — FString OutputDirectoryCopy = OutputDirectory;
2574 Если (OutputDirectoryCopy.IsEmpty())
2576   Если (!DesktopPlatform ->OpenDirectoryDialog(ParentWindowHandle, LOCTEXT("ChooseFolder", "Choose output folder").ToString(), TEXT(""), OutputDirectoryCopy))
2579     Завершает вызов без значения
2582   Записывает в OutputDirectoryCopy значение FPaths::ConvertRelativePathToFull(OutputDirectoryCopy)
2585 Объявляет — double StartTime = FPlatformTime::Cycles64();
2590 Вызывает SUSDStageImpl::AppendAllExternalReferences(LayerStack)
2593 Цикл — for (int32 Index = LayerStack.Num() - 1; Index >= 0; --Index)
2595   Объявляет — UE::FSdfLayer& Layer = LayerStack[Index];
2596   Если (Layer.IsAnonymous() && UsdStage.GetRootLayer() != Layer)
2598     Объявляет — const int32 Count = 1;
2599     Вызывает LayerStack.RemoveAt(Index, Count, EAllowShrinking::No)
2603 Ветка препроцессора — #if PLATFORM_LINUX
2604   Объявляет — TMap<FString, FString, FDefaultSetAllocator, UsdUtils::FCaseSensitiveStringMapFuncs<FString>> OldPathToSavedPath;
2605   Ветка препроцессора — #else
2606     Объявляет — TMap<FString, FString> OldPathToSavedPath;
2610 Объявляет — TSet<FString> SavedPaths;
2611 Перебор — for (const UE::FSdfLayer& Layer : LayerStack)
2613   Объявляет — FString LayerPath = Layer.GetRealPath();
2614   Вызывает FPaths::NormalizeFilename(LayerPath)
2616   Объявляет — FString TargetPath = FPaths::Combine(OutputDirectoryCopy, Layer.GetDisplayName());
2617   Вызывает FPaths::NormalizeFilename(TargetPath)
2620   Если (SavedPaths.Contains(TargetPath))
2622     Объявляет — FString TargetPathNoExt = FPaths::SetExtension(TargetPath, TEXT(""));
2623     Объявляет — FString Ext = FPaths::GetExtension(TargetPath);
2624     Объявляет — int32 Suffix = 0;
2626     Тело цикла — do
2628       Записывает в TargetPath значение FString::Printf(TEXT("%s_%d.%s"), *TargetPathNoExt, Suffix++, *Ext)
2626     Условие продолжения — (SavedPaths.Contains(TargetPath))
2632   Вызывает OldPathToSavedPath.Add(LayerPath, TargetPath)
2633   Вызывает SavedPaths.Add(TargetPath)
2637 Перебор — for (UE::FSdfLayer& Layer : LayerStack)
2639   Объявляет — FString LayerPath = Layer.GetRealPath();
2640   Вызывает FPaths::NormalizeFilename(LayerPath)
2642   Если (FString* TargetLayerPath = OldPathToSavedPath.Find(LayerPath))
2645     Объявляет — UE::FSdfLayer OutputLayer = UE::FSdfLayer::CreateNew(**TargetLayerPath);
2646     Вызывает OutputLayer.TransferContent(Layer)
2649     Вызывает UsdUtils::ConvertAssetRelativePathsToAbsolute(OutputLayer, Layer)
2653     Перебор — for (const FString& AssetDependency : OutputLayer.GetCompositionAssetDependencies())
2655       Объявляет — FString AbsRef = FPaths::ConvertRelativePathToFull(FPaths::GetPath(LayerPath), AssetDependency);
2656       Вызывает FPaths::NormalizeFilename(AbsRef)
2658       Если (FString* SavedReference = OldPathToSavedPath.Find(AbsRef))
2660         Вызывает OutputLayer.UpdateCompositionAssetDependency(*AssetDependency, **SavedReference)
2664     Объявляет — bool bForce = true;
2665     Вызывает OutputLayer.Save(bForce)
2670 Если (FEngineAnalytics::IsAvailable())
2672   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
2674   Вызывает EventAttributes.Emplace(TEXT("NumLayersExported"), LayerStack.Num())
2676   Объявляет — bool bAutomated = false;
2677   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
2678   Объявляет — FString Extension = FPaths::GetExtension(UsdStage.GetRootLayer().GetDisplayName());
2679   Вызывает IUsdClassesModule::SendAnalytics( MoveTemp(EventAttributes), TEXT("ExportStageLayers"), bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(UsdStage), Extension )
```

<a id="sym-407768"></a>

## SUsdStage::FileExportFlattenedStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2690 · function

```
void SUsdStage::FileExportFlattenedStage(const FString & OutputLayer)
```

AST · строки 2690–2742

```
2692 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2693 Если (!StageActor)
2695   Завершает вызов без значения
2698 Объявляет — UE::FUsdStage UsdStage = StageActor->GetUsdStage();
2699 Если (!UsdStage)
2701   Завершает вызов без значения
2704 Объявляет — FString OutputLayerCopy = OutputLayer;
2705 Если (OutputLayerCopy.IsEmpty())
2707   Объявляет — TOptional<FString> UsdFilePath = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Save);
2708   Если (!UsdFilePath.IsSet())
2710     Завершает вызов без значения
2713   Записывает в OutputLayerCopy значение UsdFilePath.GetValue()
2716 Объявляет — double StartTime = FPlatformTime::Cycles64();
2718 Объявляет — const bool bResult = UsdStage.Export(*OutputLayerCopy);
2719 Если (!bResult)
2721   Вызывает USD_LOG_USERERROR(FText::Format( LOCTEXT("FailedToExportFlattened", "Failed to export flattened USD Stage to path '{0}'!"), FText::FromString(OutputLayerCopy) ))
2728 Если (FEngineAnalytics::IsAvailable())
2730   Объявляет — bool bAutomated = false;
2731   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
2732   Объявляет — FString Extension = FPaths::GetExtension(OutputLayerCopy);
2733   Вызывает IUsdClassesModule::SendAnalytics( {}, TEXT("ExportStageFlattened"), bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(UsdStage), Extension )
```

<a id="sym-407769"></a>

## SUsdStage::FileExportFlattenedLayerStack

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2744 · function

```
void SUsdStage::FileExportFlattenedLayerStack(const FString & OutputLayer)
```

AST · строки 2744–2804

```
2746 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2747 Если (!StageActor)
2749   Завершает вызов без значения
2752 Объявляет — UE::FUsdStage UsdStage = StageActor->GetUsdStage();
2753 Если (!UsdStage)
2755   Завершает вызов без значения
2758 Объявляет — FString OutputLayerCopy = OutputLayer;
2759 Если (OutputLayerCopy.IsEmpty())
2761   Объявляет — TOptional<FString> UsdFilePath = UsdUtils::BrowseUsdFile(UsdUtils::EBrowseFileMode::Save);
2762   Если (!UsdFilePath.IsSet())
2764     Завершает вызов без значения
2767   Записывает в OutputLayerCopy значение UsdFilePath.GetValue()
2770 Объявляет — double StartTime = FPlatformTime::Cycles64();
2772 Объявляет — FScopedUsdMessageLog ScopedLog;
2774 Объявляет — UE::FSdfLayer FlattenedLayer = UsdUtils::FlattenLayerStack(UsdStage);
2775 Если (FUsdLogManager::HasAccumulatedErrors())
2777   Завершает вызов без значения
2780 Объявляет — const bool bResult = FlattenedLayer.Export(*OutputLayerCopy);
2781 Если (!bResult)
2783   Вызывает USD_LOG_USERERROR(FText::Format( LOCTEXT("FailedToExportFlattenedLayerStack", "Failed to export flattened layer stack to path '{0}'!"), FText::FromString(OutputLayerCopy) ))
2790 Если (FEngineAnalytics::IsAvailable())
2792   Объявляет — bool bAutomated = false;
2793   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
2794   Объявляет — FString Extension = FPaths::GetExtension(OutputLayerCopy);
2795   Вызывает IUsdClassesModule::SendAnalytics( {}, TEXT("ExportStageFlattenedLayerStack"), bAutomated, ElapsedSeconds, UsdUtils::GetUsdStageNumFrames(UsdStage), Extension )
```

<a id="sym-407770"></a>

## SUsdStage::FileReload

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2806 · function

```
void SUsdStage::FileReload()
```

AST · строки 2806–2833

```
2808 Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2809 Если (!StageActor)
2811   Завершает вызов без значения
2814 Объявляет — static IConsoleVariable* Cvar = IConsoleManager::Get().FindConsoleVariable(TEXT("USD.DiscardUndoBufferOnStageOpenClose"));
2815 Объявляет — const bool bDiscardUndoBufferOnStageOpenClose = Cvar && Cvar->GetBool();
2817 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReloadTransaction", "Reload USD stage"));
2819 Объявляет — TOptional<TGuardValue<ITransaction*>> SuppressTransaction;
2820 Если (bDiscardUndoBufferOnStageOpenClose)
2822   Вызывает SuppressTransaction.Emplace(GUndo, nullptr)
2823   Вызывает StageActor->RequestDelayedTransactorReset()
2826 Вызывает ViewModel.ReloadStage()
2828 Если (UsdLayersTreeView)
2830   Объявляет — const bool bResync = true;
2831   Вызывает UsdLayersTreeView->Refresh(StageActor->GetBaseUsdStage(), StageActor->GetIsolatedUsdStage(), bResync)
```

<a id="sym-407771"></a>

## SUsdStage::FileReset

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2835 · function

```
void SUsdStage::FileReset()
```

AST · строки 2835–2846

```
2837 Вызывает ViewModel.ResetStage()
2839 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2841 Если (UsdLayersTreeView && StageActor)
2843   Объявляет — const bool bResync = true;
2844   Вызывает UsdLayersTreeView->Refresh(StageActor->GetBaseUsdStage(), StageActor->GetIsolatedUsdStage(), bResync)
```

<a id="sym-407772"></a>

## SUsdStage::FileClose

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2848 · function

```
void SUsdStage::FileClose()
```

AST · строки 2848–2856

```
2850 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SUsdStage::FileClose)
2852 Объявляет — FScopedTransaction Transaction{LOCTEXT("CloseTransaction", "Close USD stage")};
2854 Вызывает ViewModel.CloseStage()
2855 Вызывает RequestFullRefresh()
```

<a id="sym-407773"></a>

## SUsdStage::OnLayerIsolated

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2858 · function

```
void SUsdStage::OnLayerIsolated(const UE::FSdfLayer & IsolatedLayer)
```

AST · строки 2858–2868

```
2860 Объявляет — FScopedTransaction Transaction(LOCTEXT("StopIsolatingButtonTransaction", "Changed layer isolation"));
2862 Если (AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
2864   Вызывает StageActor->IsolateLayer(IsolatedLayer)
2866   Вызывает RequestFullRefresh()
```

<a id="sym-407774"></a>

## SUsdStage::ActionsImportWithDialog

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2870 · function

```
void SUsdStage::ActionsImportWithDialog()
```

Передаёт управление ViewModel.ImportStage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2870–2873

```
2872 Вызывает ViewModel.ImportStage()
```

<a id="sym-407775"></a>

## SUsdStage::ActionsImport

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2875 · function

```
void SUsdStage::ActionsImport(const FString & OutputContentFolder,UUsdStageImportOptions * Options)
```

Передаёт управление ViewModel.ImportStage с аргументами *OutputContentFolder, Options. Сам вызов записан как отдельная инструкция.

AST · строки 2875–2878

```
2877 Вызывает ViewModel.ImportStage(*OutputContentFolder, Options)
```

<a id="sym-407776"></a>

## SUsdStage::ActionsRegenerate

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2880 · function

```
void SUsdStage::ActionsRegenerate()
```

AST · строки 2880–2888

```
2882 Объявляет — FScopedTransaction Transaction(LOCTEXT("RegenerateTransaction", "Regenerate USD level sequence"));
2884 Если (AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get())
2886   Вызывает StageActor->RepopulateLevelSequence()
```

<a id="sym-407777"></a>

## SUsdStage::ActionsSelectStageActor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2890 · function

```
void SUsdStage::ActionsSelectStageActor()
```

AST · строки 2890–2912

```
2892 Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2893 Если (!StageActor)
2895   Завершает вызов без значения
2900 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
2902   Вызывает SelectedActors->DeselectAll(AActor::StaticClass())
2904 Если (USelection* SelectedComponents = GEditor->GetSelectedComponents())
2906   Вызывает SelectedComponents->DeselectAll(UActorComponent::StaticClass())
2909 Объявляет — const bool bSelected = true;
2910 Объявляет — const bool bNotifySelectionChanged = true;
2911 Вызывает GEditor->SelectActor(StageActor, bSelected, bNotifySelectionChanged)
```

<a id="sym-407778"></a>

## SUsdStage::ActionsOpenLevelSequence

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2914 · function

```
void SUsdStage::ActionsOpenLevelSequence()
```

AST · строки 2914–2930

```
2916 Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2917 Если (!StageActor)
2919   Завершает вызов без значения
2922 Объявляет — ULevelSequence* LevelSequence = StageActor->GetLevelSequence();
2923 Если (!LevelSequence)
2925   Завершает вызов без значения
2928 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
2929 Вызывает AssetEditorSubsystem->OpenEditorForAsset(LevelSequence)
```

<a id="sym-407779"></a>

## SUsdStage::ExportSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2932 · function

```
void SUsdStage::ExportSelectedLayers(const FString & OutputLayerOrDirectory)
```

AST · строки 2932–2938

```
2934 Если (UsdLayersTreeView)
2936   Вызывает UsdLayersTreeView->ExportSelectedLayers(OutputLayerOrDirectory)
```

<a id="sym-407780"></a>

## SUsdStage::OnPrimSelectionChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2940 · function

```
void SUsdStage::OnPrimSelectionChanged(const TArray<FString> & PrimPaths)
```

AST · строки 2940–2979

```
2942 Если (bUpdatingPrimSelection)
2944   Завершает вызов без значения
2947 Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
2948 Если (!StageActor)
2950   Завершает вызов без значения
2953 Объявляет — UE::FUsdStage UsdStage = static_cast<const AUsdStageActor*>(StageActor)->GetUsdStage();
2954 Записывает в SelectedPrimPath значение PrimPaths.Num() == 1 ? PrimPaths[0] : TEXT("")
2956 Если (UsdPrimInfoWidget)
2958   Вызывает UsdPrimInfoWidget->SetPrimPath(UsdStage, *SelectedPrimPath)
2970 Объявляет — const bool bIsRootSelection = PrimPaths.Num() == 1 && PrimPaths[0] == TEXT("/");
2972 Объявляет — const UUsdStageEditorSettings* Settings = GetDefault<UUsdStageEditorSettings>();
2973 Если (Settings && Settings->bSelectionSynced && GEditor && !bIsRootSelection)
2975   Объявляет — TGuardValue<bool> SelectionLoopGuard(bUpdatingViewportSelection, true);
2977   Вызывает SUSDStageImpl::SelectGeneratedComponentsAndActors(StageActor, PrimPaths)
```

<a id="sym-407781"></a>

## SUsdStage::OpenStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2981 · function

```
void SUsdStage::OpenStage(const TCHAR * FilePath)
```

AST · строки 2981–2994

```
2985 Объявляет — FScopedTransaction Transaction{FText::Format(LOCTEXT("OpenStageTransaction", "Open USD stage '{0}'"), FText::FromString(FilePath))};
2987 Если (!ViewModel.UsdStageActor.IsValid())
2989   Объявляет — IUsdStageModule& UsdStageModule = FModuleManager::Get().LoadModuleChecked<IUsdStageModule>("UsdStage");
2990   Вызывает AttachToStageActor(&UsdStageModule.GetUsdStageActor(GWorld))
2993 Вызывает ViewModel.OpenStage(FilePath)
```

<a id="sym-407782"></a>

## SUsdStage::RequestLayersTreeViewRefresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 2996 · function

```
void SUsdStage::RequestLayersTreeViewRefresh()
```

AST · строки 2996–3005

```
2998 Если (UsdLayersTreeView)
3000   Объявляет — FWriteScopeLock LayersTreeViewLock{UsdLayersTreeView->RefreshStateLock};
3002   Записывает в UsdLayersTreeView->bUpdateState значение (SUsdLayersTreeView::ELayersTreeViewState )FMath::Max((uint8)SUsdLayersTreeView::ELayersTreeViewState::RefreshNeeded, (uint8)UsdLayersTreeView->bUpdateState)
```

<a id="sym-407783"></a>

## SUsdStage::RequestFullRefresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3007 · function

```
void SUsdStage::RequestFullRefresh()
```

AST · строки 3007–3027

```
3009 Если (UsdLayersTreeView)
3011   Объявляет — FWriteScopeLock LayersTreeViewLock{UsdLayersTreeView->RefreshStateLock};
3013   Записывает в UsdLayersTreeView->bUpdateState значение SUsdLayersTreeView::ELayersTreeViewState::ResyncNeeded
3016 Если (UsdStageTreeView)
3018   Объявляет — FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock};
3020   Записывает в UsdStageTreeView->bNeedsFullUpdate значение true
3022   Если (UsdStageTreeView->PrimPathToSelect.IsEmpty())
3024     Записывает в UsdStageTreeView->PrimPathToSelect значение SelectedPrimPath
```

<a id="sym-407784"></a>

## SUsdStage::OnSlateTick

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3029 · function

```
void SUsdStage::OnSlateTick(float Time)
```

AST · строки 3029–3157

```
3031 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SUsdStage::OnSlateTick)
3033 Если (bEditorIsShuttingDown)
3035   Завершает вызов без значения
3038 Объявляет — SUsdLayersTreeView::ELayersTreeViewState LayersTreeViewState = SUsdLayersTreeView::ELayersTreeViewState::NoRefreshNeeded;
3039 Объявляет — bool bStageTreeViewNeedsFullUpdate = false;
3040 Объявляет — FString PrimPathToSelect;
3041 Объявляет — TArray<TPair<FString, bool>> PrimsToRefresh;
3043 Если (UsdLayersTreeView)
3045   Объявляет — FWriteScopeLock LayersTreeViewLock{UsdLayersTreeView->RefreshStateLock};
3046   Вызывает Swap(LayersTreeViewState, UsdLayersTreeView->bUpdateState)
3049 Если (UsdStageTreeView)
3051   Объявляет — FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock};
3052   Вызывает Swap(bStageTreeViewNeedsFullUpdate, UsdStageTreeView->bNeedsFullUpdate)
3053   Вызывает Swap(PrimPathToSelect, UsdStageTreeView->PrimPathToSelect)
3054   Вызывает Swap(PrimsToRefresh, UsdStageTreeView->PrimsToRefresh)
3057 Если (LayersTreeViewState != SUsdLayersTreeView::ELayersTreeViewState::NoRefreshNeeded)
3060   Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
3062   Объявляет — UE::FUsdStageWeak IsolatedStage = StageActor ? StageActor->GetIsolatedUsdStage() : UE::FUsdStage{};
3063   Объявляет — UE::FUsdStageWeak BaseStage = StageActor ? StageActor->GetBaseUsdStage() : UE::FUsdStage{};
3066   Объявляет — const bool bResync = LayersTreeViewState == SUsdLayersTreeView::ELayersTreeViewState::ResyncNeeded;
3067   Вызывает UsdLayersTreeView->Refresh(BaseStage, IsolatedStage, bResync)
3070 Если (bStageTreeViewNeedsFullUpdate || !PrimPathToSelect.IsEmpty() || PrimsToRefresh.Num() > 0)
3073   Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
3076   Если (!bStageTreeViewNeedsFullUpdate)
3078     Объявляет — UsdUtils::FCaseSensitiveStringSet RefreshedPrims;
3079     Объявляет — UsdUtils::FCaseSensitiveStringSet ResyncedPrims;
3083     Перебор — for (const TPair<FString, bool>& PrimAndResync : PrimsToRefresh)
3085       Объявляет — const FString& PrimPath = PrimAndResync.Key;
3086       Объявляет — const bool bResync = PrimAndResync.Value;
3089       Если (ResyncedPrims.Contains(PrimPath))
3091         Переходит к следующей итерации — continue;
3093       Если (!bResync && RefreshedPrims.Contains(PrimPath))
3095         Переходит к следующей итерации — continue;
3097       Если (bResync)
3099         Вызывает ResyncedPrims.Add(PrimPath)
3101       Иначе
3103         Вызывает RefreshedPrims.Add(PrimPath)
3106       Вызывает UsdStageTreeView->RefreshPrim(PrimPath, bResync)
3109       Объявляет — FWriteScopeLock StageTreeViewLock{UsdStageTreeView->RefreshStateLock};
3110       Обновляет bStageTreeViewNeedsFullUpdate операцией |= с UsdStageTreeView->bNeedsFullUpdate
3111       Записывает в UsdStageTreeView->bNeedsFullUpdate значение false
3116       Если (PrimPathToSelect.IsEmpty())
3118         Объявляет — const bool bViewingTheUpdatedPrim = SelectedPrimPath.Equals(PrimPath, ESearchCase::IgnoreCase);
3119         Объявляет — const bool bViewingStageProperties = SelectedPrimPath.IsEmpty() || SelectedPrimPath == TEXT("/");
3120         Объявляет — const bool bStageUpdated = PrimPath == TEXT("/");
3122         Если (UsdPrimInfoWidget && StageActor && (bViewingTheUpdatedPrim || (bViewingStageProperties && bStageUpdated)))
3124           Записывает в PrimPathToSelect значение PrimPath
3130   Если (bStageTreeViewNeedsFullUpdate)
3132     Вызывает UsdStageTreeView->Refresh(GetCurrentStage())
3135   Если (bStageTreeViewNeedsFullUpdate || !PrimPathToSelect.IsEmpty())
3139     Вызывает UsdStageTreeView->SetSelectedPrimPaths({PrimPathToSelect.IsEmpty() ? SelectedPrimPath : PrimPathToSelect})
3142     Записывает в PrimPathToSelect значение SelectedPrimPath
3146   Если (bStageTreeViewNeedsFullUpdate || PrimsToRefresh.Num() > 0)
3148     Вызывает UsdStageTreeView->RequestTreeRefresh()
3152 Если (UsdPrimInfoWidget && (bStageTreeViewNeedsFullUpdate || !PrimPathToSelect.IsEmpty()))
3154   Вызывает UsdPrimInfoWidget->SetPrimPath(GetCurrentStage(), *PrimPathToSelect)
3155   Вызывает PrimPathToSelect.Empty()
```

<a id="sym-407785"></a>

## SUsdStage::OnViewportSelectionChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3159 · function

```
void SUsdStage::OnViewportSelectionChanged(UObject * NewSelection)
```

AST · строки 3159–3258

```
3162 Если (!UsdStageTreeView)
3164   Завершает вызов без значения
3167 Объявляет — const UUsdStageEditorSettings* Settings = GetDefault<UUsdStageEditorSettings>();
3168 Если (!Settings || !Settings->bSelectionSynced || bUpdatingViewportSelection)
3170   Завершает вызов без значения
3173 Объявляет — AUsdStageActor* AttachedStageActor = ViewModel.UsdStageActor.Get();
3174 Объявляет — USelection* Selection = Cast<USelection>(NewSelection);
3175 Если (!Selection || !AttachedStageActor)
3177   Завершает вызов без значения
3180 Объявляет — TGuardValue<bool> SelectionLoopGuard(bUpdatingPrimSelection, true);
3182 Объявляет — TArray<USceneComponent*> AllSelectedComponents;
3184 Объявляет — TArray<AActor*> SelectedActors;
3185 Вызывает Selection->GetSelectedObjects<AActor>(SelectedActors)
3187 Перебор — for (AActor* SelectedActor : SelectedActors)
3190   Если (SelectedActor && SelectedActor->GetRootComponent())
3192     Вызывает AllSelectedComponents.Add(SelectedActor->GetRootComponent())
3198 Объявляет — TArray<USceneComponent*> SelectedComponents;
3199 Вызывает Selection->GetSelectedObjects<USceneComponent>(SelectedComponents)
3201 Вызывает AllSelectedComponents.Append(SelectedComponents)
3203 Если (AllSelectedComponents.Num() == 0)
3205   Завершает вызов без значения
3209 Объявляет — AUsdStageActor* OwnerActor = nullptr;
3210 Если (AllSelectedComponents.Num() > 0)
3212   Объявляет — USceneComponent* AttachParent = AllSelectedComponents[AllSelectedComponents.Num() - 1]->GetAttachParent();
3213   Цикл с условием — while (AttachParent)
3215     Объявляет — USceneComponent* NewAttachParent = AttachParent->GetAttachParent();
3216     Если (!NewAttachParent)
3218       Выходит из ближайшего цикла или switch — break;
3220     Записывает в AttachParent значение NewAttachParent
3223   Если (AttachParent)
3225     Записывает в OwnerActor значение Cast<AUsdStageActor>(AttachParent->GetOwner())
3228 Если (!OwnerActor)
3231   Завершает вызов без значения
3234 Объявляет — TArray<FString> PrimPaths;
3235 Перебор — for (USceneComponent* Component : AllSelectedComponents)
3237   Объявляет — FString FoundPrimPath = OwnerActor->GetSourcePrimPath(Component);
3238   Если (!FoundPrimPath.IsEmpty())
3240     Вызывает PrimPaths.Add(FoundPrimPath)
3244 Если (OwnerActor && OwnerActor != AttachedStageActor)
3246   Вызывает AttachToStageActor(OwnerActor)
3249 Если (PrimPaths.Num() > 0)
3251   Вызывает UsdStageTreeView->SetSelectedPrimPaths(PrimPaths)
3253   Если (UsdPrimInfoWidget)
3255     Вызывает UsdPrimInfoWidget->SetPrimPath(GetCurrentStage(), *PrimPaths[PrimPaths.Num() - 1])
```

<a id="sym-407786"></a>

## SUsdStage::OnPostPIEStarted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3260 · function

```
void SUsdStage::OnPostPIEStarted(bool bIsSimulating)
```

AST · строки 3260–3275

```
3262 Объявляет — AUsdStageActor* CurrentStageActor = ViewModel.UsdStageActor.Get();
3263 Если (!CurrentStageActor)
3265   Завершает вызов без значения
3268 Объявляет — AUsdStageActor* PIEStageActor = Cast<AUsdStageActor>(EditorUtilities::GetSimWorldCounterpartActor(CurrentStageActor));
3269 Если (!PIEStageActor)
3271   Завершает вызов без значения
3274 Вызывает AttachToStageActor(PIEStageActor)
```

<a id="sym-407787"></a>

## SUsdStage::OnEndPIE

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3277 · function

```
void SUsdStage::OnEndPIE(bool bIsSimulating)
```

AST · строки 3277–3292

```
3279 Объявляет — AUsdStageActor* CurrentStageActor = ViewModel.UsdStageActor.Get();
3280 Если (!CurrentStageActor)
3282   Завершает вызов без значения
3285 Объявляет — AUsdStageActor* EditorStageActor = Cast<AUsdStageActor>(EditorUtilities::GetEditorWorldCounterpartActor(CurrentStageActor));
3286 Если (!EditorStageActor)
3288   Завершает вызов без значения
3291 Вызывает AttachToStageActor(EditorStageActor)
```

<a id="sym-407788"></a>

## SUsdStage::GetNaniteTriangleThresholdValue

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3294 · function

```
int32 SUsdStage::GetNaniteTriangleThresholdValue() const
```

AST · строки 3294–3297

```
3296 Возвращает CurrentNaniteThreshold
```

<a id="sym-407789"></a>

## SUsdStage::OnNaniteTriangleThresholdValueChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3299 · function

```
void SUsdStage::OnNaniteTriangleThresholdValueChanged(int32 InValue)
```

Выполняет присваивание CurrentNaniteThreshold из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3299–3302

```
3301 Записывает в CurrentNaniteThreshold значение InValue
```

<a id="sym-407790"></a>

## SUsdStage::OnNaniteTriangleThresholdValueCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3304 · function

```
void SUsdStage::OnNaniteTriangleThresholdValueCommitted(int32 InValue,ETextCommit::Type InCommitType)
```

AST · строки 3304–3325

```
3306 Объявляет — AUsdStageActor* StageActor = GetStageActorOrCDO();
3307 Если (!StageActor)
3309   Завершает вызов без значения
3312 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("NaniteTriangleThresholdCommittedTransaction", "Change Nanite triangle threshold for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
3318 Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
3320 Вызывает StageActor->SetNaniteTriangleThreshold(InValue)
3321 Записывает в CurrentNaniteThreshold значение InValue
3323 Вызывает StageActor->SaveConfig()
```

<a id="sym-407791"></a>

## SUsdStage::GetSubdivisionLevelValue

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3327 · function

```
int32 SUsdStage::GetSubdivisionLevelValue() const
```

AST · строки 3327–3330

```
3329 Возвращает CurrentSubdivisionLevel
```

<a id="sym-407792"></a>

## SUsdStage::OnSubdivisionLevelValueChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3332 · function

```
void SUsdStage::OnSubdivisionLevelValueChanged(int32 InValue)
```

Выполняет присваивание CurrentSubdivisionLevel из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3332–3335

```
3334 Записывает в CurrentSubdivisionLevel значение InValue
```

<a id="sym-407793"></a>

## SUsdStage::OnSubdivisionLevelValueCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3337 · function

```
void SUsdStage::OnSubdivisionLevelValueCommitted(int32 InValue,ETextCommit::Type InCommitType)
```

AST · строки 3337–3360

```
3339 Объявляет — AUsdStageActor* StageActor = GetStageActorOrCDO();
3340 Если (!StageActor)
3342   Завершает вызов без значения
3345 Объявляет — FScopedTransaction Transaction(FText::Format( LOCTEXT("SubdivisionLevelCommittedTransaction", "Change Subdivision level for USD stage actor '{0}'"), FText::FromString(StageActor->GetActorLabel()) ));
3351 Объявляет — TGuardValue<bool> MaintainSelectionGuard(bUpdatingViewportSelection, true);
3353 Вызывает StageActor->SetSubdivisionLevel(InValue)
3354 Записывает в CurrentSubdivisionLevel значение InValue
3356 Если (StageActor->IsTemplate())
3358   Вызывает StageActor->SaveConfig()
```

<a id="sym-407794"></a>

## SUsdStage::GetCurrentStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3362 · function

```
UE::FUsdStageWeak SUsdStage::GetCurrentStage() const
```

AST · строки 3362–3371

```
3364 Объявляет — const AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
3365 Если (StageActor)
3367   Возвращает StageActor->GetUsdStage()
3370 Возвращает UE::FUsdStageWeak{}
```

<a id="sym-407795"></a>

## SUsdStage::GetStageActorOrCDO

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.cpp, строка 3373 · function

```
AUsdStageActor * SUsdStage::GetStageActorOrCDO() const
```

AST · строки 3373–3382

```
3375 Объявляет — AUsdStageActor* StageActor = ViewModel.UsdStageActor.Get();
3376 Если (!StageActor)
3378   Записывает в StageActor значение GetMutableDefault<AUsdStageActor>()
3380 Вызывает ensure(StageActor)
3381 Возвращает StageActor
```

<a id="sym-407796"></a>

## SUsdStage::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 32 · function

```
SUsdStage::SLATE_BEGIN_ARGS(SUsdStage)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-407797"></a>

## SUsdStage::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 38 · prototype

```
void SUsdStage::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0408.md#sym-407647)

<a id="sym-407798"></a>

## SUsdStage::~SUsdStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 40 · prototype

```
SUsdStage::~SUsdStage()
```

[Разбор связанной реализации](symbols-0408.md#sym-407665)

<a id="sym-407799"></a>

## SUsdStage::AttachToStageActor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 45 · prototype

```
void SUsdStage::AttachToStageActor(AUsdStageActor * InUsdStageActor,bool bFlashButton=true)
```

[Разбор связанной реализации](symbols-0408.md#sym-407658)

Комментарий исходника

```
Attaches to a new stage actor.
When bFlashButton is true we will also blink the button on the UI to draw attention to the fact
that the actor changed
```

<a id="sym-407800"></a>

## SUsdStage::GetAttachedStageActor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 47 · prototype

```
AUsdStageActor * SUsdStage::GetAttachedStageActor() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407649)

<a id="sym-407801"></a>

## SUsdStage::GetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 49 · prototype

```
TArray<UE::FSdfLayer> SUsdStage::GetSelectedLayers() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407650)

<a id="sym-407802"></a>

## SUsdStage::SetSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 50 · prototype

```
void SUsdStage::SetSelectedLayers(const TArray<UE::FSdfLayer> & NewSelection) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407651)

<a id="sym-407803"></a>

## SUsdStage::GetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 52 · prototype

```
TArray<UE::FUsdPrim> SUsdStage::GetSelectedPrims() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407652)

<a id="sym-407804"></a>

## SUsdStage::SetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 53 · prototype

```
void SUsdStage::SetSelectedPrims(const TArray<UE::FUsdPrim> & NewSelection) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407653)

<a id="sym-407805"></a>

## SUsdStage::GetSelectedPropertyNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 55 · prototype

```
TArray<FString> SUsdStage::GetSelectedPropertyNames() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407654)

<a id="sym-407806"></a>

## SUsdStage::SetSelectedPropertyNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 56 · prototype

```
void SUsdStage::SetSelectedPropertyNames(const TArray<FString> & NewSelection)
```

[Разбор связанной реализации](symbols-0408.md#sym-407655)

<a id="sym-407807"></a>

## SUsdStage::GetSelectedPropertyMetadataNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 58 · prototype

```
TArray<FString> SUsdStage::GetSelectedPropertyMetadataNames() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407656)

<a id="sym-407808"></a>

## SUsdStage::SetSelectedPropertyMetadataNames

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 59 · prototype

```
void SUsdStage::SetSelectedPropertyMetadataNames(const TArray<FString> & NewSelection)
```

[Разбор связанной реализации](symbols-0408.md#sym-407657)

<a id="sym-407809"></a>

## SUsdStage::FileNew

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 64 · prototype

```
void SUsdStage::FileNew()
```

[Разбор связанной реализации](symbols-0408.md#sym-407764)

Комментарий исходника

```
Main menu actions.
For all of these, providing an empty path will cause us to pop open a dialog to let the user pick the path
instead.
```

<a id="sym-407810"></a>

## SUsdStage::FileOpen

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 65 · prototype

```
void SUsdStage::FileOpen(const FString & FilePath={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407765)

<a id="sym-407811"></a>

## SUsdStage::FileSave

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 66 · prototype

```
void SUsdStage::FileSave(const FString & OutputFileIfUnsaved={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407766)

<a id="sym-407812"></a>

## SUsdStage::FileExportAllLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 67 · prototype

```
void SUsdStage::FileExportAllLayers(const FString & OutputDirectory={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407767)

<a id="sym-407813"></a>

## SUsdStage::FileExportFlattenedStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 68 · prototype

```
void SUsdStage::FileExportFlattenedStage(const FString & OutputLayer={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407768)

<a id="sym-407814"></a>

## SUsdStage::FileExportFlattenedLayerStack

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 69 · prototype

```
void SUsdStage::FileExportFlattenedLayerStack(const FString & OutputLayer={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407769)

<a id="sym-407815"></a>

## SUsdStage::FileReload

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 70 · prototype

```
void SUsdStage::FileReload()
```

[Разбор связанной реализации](symbols-0408.md#sym-407770)

<a id="sym-407816"></a>

## SUsdStage::FileReset

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 71 · prototype

```
void SUsdStage::FileReset()
```

[Разбор связанной реализации](symbols-0408.md#sym-407771)

<a id="sym-407817"></a>

## SUsdStage::FileClose

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 72 · prototype

```
void SUsdStage::FileClose()
```

[Разбор связанной реализации](symbols-0408.md#sym-407772)

<a id="sym-407818"></a>

## SUsdStage::ActionsImportWithDialog

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 73 · prototype

```
void SUsdStage::ActionsImportWithDialog()
```

[Разбор связанной реализации](symbols-0408.md#sym-407774)

<a id="sym-407819"></a>

## SUsdStage::ActionsImport

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 74 · prototype

```
void SUsdStage::ActionsImport(const FString & OutputContentFolder,UUsdStageImportOptions * Options)
```

[Разбор связанной реализации](symbols-0408.md#sym-407775)

<a id="sym-407820"></a>

## SUsdStage::ActionsRegenerate

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 75 · prototype

```
void SUsdStage::ActionsRegenerate()
```

[Разбор связанной реализации](symbols-0408.md#sym-407776)

<a id="sym-407821"></a>

## SUsdStage::ActionsSelectStageActor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 76 · prototype

```
void SUsdStage::ActionsSelectStageActor()
```

[Разбор связанной реализации](symbols-0408.md#sym-407777)

<a id="sym-407822"></a>

## SUsdStage::ActionsOpenLevelSequence

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 77 · prototype

```
void SUsdStage::ActionsOpenLevelSequence()
```

[Разбор связанной реализации](symbols-0408.md#sym-407778)

<a id="sym-407823"></a>

## SUsdStage::ExportSelectedLayers

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 78 · prototype

```
void SUsdStage::ExportSelectedLayers(const FString & OutputLayerOrDirectory={})
```

[Разбор связанной реализации](symbols-0408.md#sym-407779)

<a id="sym-407824"></a>

## SUsdStage::SetupStageActorDelegates

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 81 · prototype

```
void SUsdStage::SetupStageActorDelegates()
```

[Разбор связанной реализации](symbols-0408.md#sym-407659)

<a id="sym-407825"></a>

## SUsdStage::ClearStageActorDelegates

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 82 · prototype

```
void SUsdStage::ClearStageActorDelegates()
```

[Разбор связанной реализации](symbols-0408.md#sym-407664)

<a id="sym-407826"></a>

## SUsdStage::MakeMainMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 84 · prototype

```
TSharedRef<SWidget> SUsdStage::MakeMainMenu()
```

[Разбор связанной реализации](symbols-0408.md#sym-407666)

<a id="sym-407827"></a>

## SUsdStage::MakeActorPickerMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 85 · prototype

```
TSharedRef<SWidget> SUsdStage::MakeActorPickerMenu()
```

[Разбор связанной реализации](symbols-0408.md#sym-407667)

<a id="sym-407828"></a>

## SUsdStage::MakeActorPickerMenuContent

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 86 · prototype

```
TSharedRef<SWidget> SUsdStage::MakeActorPickerMenuContent()
```

[Разбор связанной реализации](symbols-0408.md#sym-407670)

<a id="sym-407829"></a>

## SUsdStage::MakeIsolateWarningButton

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 87 · prototype

```
TSharedRef<SWidget> SUsdStage::MakeIsolateWarningButton()
```

[Разбор связанной реализации](symbols-0408.md#sym-407674)

<a id="sym-407830"></a>

## SUsdStage::FillFileMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 88 · prototype

```
void SUsdStage::FillFileMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407678)

<a id="sym-407831"></a>

## SUsdStage::FillActionsMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 89 · prototype

```
void SUsdStage::FillActionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407685)

<a id="sym-407832"></a>

## SUsdStage::FillOptionsMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 90 · prototype

```
void SUsdStage::FillOptionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407690)

<a id="sym-407833"></a>

## SUsdStage::FillExportSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 91 · prototype

```
void SUsdStage::FillExportSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407691)

<a id="sym-407834"></a>

## SUsdStage::FillStageStateSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 92 · prototype

```
void SUsdStage::FillStageStateSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407698)

<a id="sym-407835"></a>

## SUsdStage::FillPayloadsSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 93 · prototype

```
void SUsdStage::FillPayloadsSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407702)

<a id="sym-407836"></a>

## SUsdStage::FillPurposesToLoadSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 94 · prototype

```
void SUsdStage::FillPurposesToLoadSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407707)

<a id="sym-407837"></a>

## SUsdStage::FillRenderContextSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 95 · prototype

```
void SUsdStage::FillRenderContextSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407711)

<a id="sym-407838"></a>

## SUsdStage::FillMaterialPurposeSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 96 · prototype

```
void SUsdStage::FillMaterialPurposeSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407715)

<a id="sym-407839"></a>

## SUsdStage::FillRootMotionSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 97 · prototype

```
void SUsdStage::FillRootMotionSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407720)

<a id="sym-407840"></a>

## SUsdStage::FillFallbackCollisionTypeMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 98 · prototype

```
void SUsdStage::FillFallbackCollisionTypeMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407724)

<a id="sym-407841"></a>

## SUsdStage::FillSubdivisionLevelSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 99 · prototype

```
void SUsdStage::FillSubdivisionLevelSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407728)

<a id="sym-407842"></a>

## SUsdStage::FillMetadataSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 100 · prototype

```
void SUsdStage::FillMetadataSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407729)

<a id="sym-407843"></a>

## SUsdStage::FillCollapsingSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 101 · prototype

```
void SUsdStage::FillCollapsingSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407733)

<a id="sym-407844"></a>

## SUsdStage::FillShareAssetsSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 102 · prototype

```
void SUsdStage::FillShareAssetsSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407744)

<a id="sym-407845"></a>

## SUsdStage::FillInterpolationTypeSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 103 · prototype

```
void SUsdStage::FillInterpolationTypeSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407747)

<a id="sym-407846"></a>

## SUsdStage::FillSelectionSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 104 · prototype

```
void SUsdStage::FillSelectionSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407759)

<a id="sym-407847"></a>

## SUsdStage::FillNaniteThresholdSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 105 · prototype

```
void SUsdStage::FillNaniteThresholdSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407763)

<a id="sym-407848"></a>

## SUsdStage::FillGeometryCacheImportSubMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 106 · prototype

```
void SUsdStage::FillGeometryCacheImportSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407752)

<a id="sym-407849"></a>

## SUsdStage::OnLayerIsolated

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 108 · prototype

```
void SUsdStage::OnLayerIsolated(const UE::FSdfLayer & IsolatedLayer)
```

[Разбор связанной реализации](symbols-0408.md#sym-407773)

<a id="sym-407850"></a>

## SUsdStage::OnPrimSelectionChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 110 · prototype

```
void SUsdStage::OnPrimSelectionChanged(const TArray<FString> & PrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407780)

<a id="sym-407851"></a>

## SUsdStage::OpenStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 112 · prototype

```
void SUsdStage::OpenStage(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407781)

<a id="sym-407852"></a>

## SUsdStage::RequestLayersTreeViewRefresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 114 · prototype

```
void SUsdStage::RequestLayersTreeViewRefresh()
```

[Разбор связанной реализации](symbols-0408.md#sym-407782)

<a id="sym-407853"></a>

## SUsdStage::RequestFullRefresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 115 · prototype

```
void SUsdStage::RequestFullRefresh()
```

[Разбор связанной реализации](symbols-0408.md#sym-407783)

<a id="sym-407854"></a>

## SUsdStage::OnSlateTick

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 116 · prototype

```
void SUsdStage::OnSlateTick(float Time)
```

[Разбор связанной реализации](symbols-0408.md#sym-407784)

<a id="sym-407855"></a>

## SUsdStage::OnViewportSelectionChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 118 · prototype

```
void SUsdStage::OnViewportSelectionChanged(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-0408.md#sym-407785)

<a id="sym-407856"></a>

## SUsdStage::OnPostPIEStarted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 120 · prototype

```
void SUsdStage::OnPostPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0408.md#sym-407786)

<a id="sym-407857"></a>

## SUsdStage::OnEndPIE

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 121 · prototype

```
void SUsdStage::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0408.md#sym-407787)

<a id="sym-407858"></a>

## SUsdStage::GetNaniteTriangleThresholdValue

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 123 · prototype

```
int32 SUsdStage::GetNaniteTriangleThresholdValue() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407788)

<a id="sym-407859"></a>

## SUsdStage::OnNaniteTriangleThresholdValueChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 124 · prototype

```
void SUsdStage::OnNaniteTriangleThresholdValueChanged(int32 InValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407789)

<a id="sym-407860"></a>

## SUsdStage::OnNaniteTriangleThresholdValueCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 125 · prototype

```
void SUsdStage::OnNaniteTriangleThresholdValueCommitted(int32 InValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0408.md#sym-407790)

<a id="sym-407861"></a>

## SUsdStage::GetSubdivisionLevelValue

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 127 · prototype

```
int32 SUsdStage::GetSubdivisionLevelValue() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407791)

<a id="sym-407862"></a>

## SUsdStage::OnSubdivisionLevelValueChanged

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 128 · prototype

```
void SUsdStage::OnSubdivisionLevelValueChanged(int32 InValue)
```

[Разбор связанной реализации](symbols-0408.md#sym-407792)

<a id="sym-407863"></a>

## SUsdStage::OnSubdivisionLevelValueCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 129 · prototype

```
void SUsdStage::OnSubdivisionLevelValueCommitted(int32 InValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0408.md#sym-407793)

<a id="sym-407864"></a>

## SUsdStage::GetCurrentStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 131 · prototype

```
UE::FUsdStageWeak SUsdStage::GetCurrentStage() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407794)

<a id="sym-407865"></a>

## SUsdStage::GetStageActorOrCDO

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStage.h, строка 133 · prototype

```
AUsdStageActor * SUsdStage::GetStageActorOrCDO() const
```

[Разбор связанной реализации](symbols-0408.md#sym-407795)

<a id="sym-407866"></a>

## FUsdStageEditorStyle::InContent

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.cpp, строка 14 · function

```
FString FUsdStageEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 14–18

```
16 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("USDImporter"))->GetContentDir();
17 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-407867"></a>

## FUsdStageEditorStyle::Get

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.cpp, строка 21 · function

```
TSharedPtr<class ISlateStyle> FUsdStageEditorStyle::Get()
```

AST · строки 21–24

```
23 Возвращает StyleSet
```

<a id="sym-407868"></a>

## FUsdStageEditorStyle::GetStyleSetName

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.cpp, строка 26 · function

```
FName FUsdStageEditorStyle::GetStyleSetName()
```

AST · строки 26–30

```
28 Объявляет — static FName StyleName(TEXT("UsdStageEditor"));
29 Возвращает StyleName
```

<a id="sym-407869"></a>

## FUsdStageEditorStyle::Initialize

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.cpp, строка 34 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FUsdStageEditorStyle::Initialize()
```

AST · строки 34–86

```
37 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
38 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
39 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
40 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
41 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
44 Если (StyleSet.IsValid())
46   Завершает вызов без значения
49 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
50 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
51 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
55 Вызывает StyleSet->Set("UsdStageEditor.ListItemHeight", 20.0f)
58 Вызывает StyleSet->Set("UsdStageEditor.PrimCompositionArcColor", FLinearColor(FColor::Orange))
61 Вызывает StyleSet->Set("UsdStageEditor.HighlightPrimCompositionArcColor", FLinearColor(0.2f, 0.08f, 0.0f, 1.0f))
67 Вызывает StyleSet->Set("UsdStageEditor.CheckBoxImage", new IMAGE_BRUSH("Common/Check", Icon14x14, FLinearColor::White))
69 Вызывает StyleSet->Set("UsdStageEditor.ActorPickerFlashBrush", new FSlateRoundedBoxBrush(FLinearColor::White, 4.0f))
75 Объявляет — const FButtonStyle Style = FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetDisabled(FSlateNoResource()) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 2, 2, 2));
82 Вызывает StyleSet->Set("NoBorder", Style)
85 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-407870"></a>

## FUsdStageEditorStyle::Shutdown

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.cpp, строка 93 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FUsdStageEditorStyle::Shutdown()
```

AST · строки 93–101

```
95 Если (StyleSet.IsValid())
97   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
98   Вызывает ensure(StyleSet.IsUnique())
99   Вызывает StyleSet.Reset()
```

<a id="sym-407871"></a>

## FUsdStageEditorStyle::Initialize

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.h, строка 12 · prototype

```
void FUsdStageEditorStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 416](symbols-0409.md#sym-408056)

<a id="sym-407872"></a>

## FUsdStageEditorStyle::Shutdown

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.h, строка 13 · prototype

```
void FUsdStageEditorStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 569](symbols-0409.md#sym-408064)

<a id="sym-407873"></a>

## FUsdStageEditorStyle::Get

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.h, строка 15 · prototype

```
TSharedPtr<class ISlateStyle> FUsdStageEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0408.md#sym-407867)

<a id="sym-407874"></a>

## FUsdStageEditorStyle::GetStyleSetName

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.h, строка 17 · prototype

```
FName FUsdStageEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0408.md#sym-407868)

<a id="sym-407875"></a>

## FUsdStageEditorStyle::InContent

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageEditorStyle.h, строка 20 · prototype

```
FString FUsdStageEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0408.md#sym-407866)

<a id="sym-407876"></a>

## FUsdStageNameColumn::DECLARE_DELEGATE_TwoParams

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 67 · prototype

```
FUsdStageNameColumn::DECLARE_DELEGATE_TwoParams(FOnPrimNameCommitted,const FUsdPrimViewModelRef &,const FText &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPrimNameCommitted,const FUsdPrimViewModelRef &,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-407877"></a>

## FUsdStageNameColumn::DECLARE_DELEGATE_ThreeParams

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 70 · prototype

```
FUsdStageNameColumn::DECLARE_DELEGATE_ThreeParams(FOnPrimNameUpdated,const FUsdPrimViewModelRef &,const FText &,FText &)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPrimNameUpdated,const FUsdPrimViewModelRef &,const FText &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-407878"></a>

## FUsdStageNameColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 75 · function

```
TSharedRef<SWidget> FUsdStageNameColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 75–104

```
77 Если (!InTreeItem)
79   Возвращает SNullWidget::NullWidget
82 Объявляет — TSharedPtr<FUsdPrimViewModel> TreeItem = StaticCastSharedPtr<FUsdPrimViewModel>(InTreeItem);
85 Объявляет — TSharedRef<SInlineEditableTextBlock> Item = SNew(SInlineEditableTextBlock) .Text(TreeItem->RowData, &FUsdPrimModel::GetName) .ColorAndOpacity(this, &FUsdStageNameColumn::GetTextColor, TreeItem) .OnTextCommitted(this, &FUsdStageNameColumn::OnTextCommitted, TreeItem) .OnVerifyTextChanged(this, &FUsdStageNameColumn::OnTextUpdated, TreeItem) .IsReadOnly_Lambda([TreeItem]() { return !TreeItem->bIsRenamingExistingPrim && (!TreeItem || TreeItem->UsdPrim); });
96 Вызывает TreeItem->RenameRequestEvent.BindSP(&Item.Get(), &SInlineEditableTextBlock::EnterEditingMode)
98 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ Item ]
```

<a id="sym-407879"></a>

## FUsdStageNameColumn::GenerateWidget::__anon6254e9860102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 92 · function

```
FUsdStageNameColumn::GenerateWidget::__anon6254e9860102()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [TreeItem]
93 Возвращает !TreeItem->bIsRenamingExistingPrim && (!TreeItem || TreeItem->UsdPrim)
```

<a id="sym-407880"></a>

## FUsdStageNameColumn::OnTextCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 107 · function

```
void FUsdStageNameColumn::OnTextCommitted(const FText & InPrimName,ETextCommit::Type InCommitInfo,TSharedPtr<FUsdPrimViewModel> TreeItem)
```

AST · строки 107–115

```
109 Если (!TreeItem)
111   Завершает вызов без значения
114 Вызывает OnPrimNameCommitted.ExecuteIfBound(TreeItem.ToSharedRef(), InPrimName)
```

<a id="sym-407881"></a>

## FUsdStageNameColumn::OnTextUpdated

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 117 · function

```
bool FUsdStageNameColumn::OnTextUpdated(const FText & InPrimName,FText & ErrorMessage,TSharedPtr<FUsdPrimViewModel> TreeItem)
```

AST · строки 117–127

```
119 Если (!TreeItem)
121   Возвращает false
124 Вызывает OnPrimNameUpdated.ExecuteIfBound(TreeItem.ToSharedRef(), InPrimName, ErrorMessage)
126 Возвращает ErrorMessage.IsEmpty()
```

<a id="sym-407882"></a>

## FUsdStageNameColumn::GetTextColor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 129 · function

```
FSlateColor FUsdStageNameColumn::GetTextColor(TSharedPtr<FUsdPrimViewModel> TreeItem) const
```

AST · строки 129–151

```
131 Объявляет — FSlateColor TextColor = FSlateColor::UseForeground();
132 Если (!TreeItem)
134   Возвращает TextColor
137 Если (TreeItem->RowData->HasCompositionArcs())
139   Объявляет — const TSharedPtr<SUsdStageTreeView> OwnerTreePtr = OwnerTree.Pin();
140   Если (OwnerTreePtr && OwnerTreePtr->IsItemSelected(TreeItem.ToSharedRef()))
142     Записывает в TextColor значение FUsdStageEditorStyle::Get()->GetColor("UsdStageEditor.HighlightPrimCompositionArcColor")
144   Иначе
146     Записывает в TextColor значение FUsdStageEditorStyle::Get()->GetColor("UsdStageEditor.PrimCompositionArcColor")
150 Возвращает TextColor
```

<a id="sym-407883"></a>

## FUsdStagePayloadColumn::IsChecked

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 159 · function

```
ECheckBoxState FUsdStagePayloadColumn::IsChecked(const FUsdPrimViewModelPtr InTreeItem) const
```

AST · строки 159–169

```
161 Объявляет — ECheckBoxState CheckedState = ECheckBoxState::Unchecked;
163 Если (InTreeItem && InTreeItem->RowData->HasPayload())
165   Записывает в CheckedState значение InTreeItem->RowData->IsLoaded() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
168 Возвращает CheckedState
```

<a id="sym-407884"></a>

## FUsdStagePayloadColumn::OnCheckedPayload

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 171 · function

```
void FUsdStagePayloadColumn::OnCheckedPayload(ECheckBoxState NewCheckedState,const FUsdPrimViewModelPtr TreeItem)
```

AST · строки 171–189

```
173 Если (!TreeItem)
175   Завершает вызов без значения
178 Выбор ветви — switch (NewCheckedState)
180   Ветка ECheckBoxState::Checked
181     Вызывает TreeItem->UsdPrim.Load()
182     Выходит из ближайшего цикла или switch — break;
183   Ветка ECheckBoxState::Unchecked
184     Вызывает TreeItem->UsdPrim.Unload()
185     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-407885"></a>

## FUsdStagePayloadColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 191 · function

```
TSharedRef<SWidget> FUsdStagePayloadColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 191–212

```
193 Объявляет — const TWeakPtr<FUsdPrimViewModel> TreeItem = StaticCastSharedPtr<FUsdPrimViewModel>(InTreeItem);
196 Объявляет — TSharedRef<SWidget> Item = SNew(SCheckBox) .Visibility_Lambda([TreeItem]() -> EVisibility { if (const TSharedPtr<FUsdPrimViewModel> PinnedItem = TreeItem.Pin()) { return PinnedItem->RowData->HasPayload() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) .ToolTipText(LOCTEXT("TogglePayloadToolTip", "Toggle payload")) .IsChecked(this, &FUsdStagePayloadColumn::IsChecked, StaticCastSharedPtr<FUsdPrimViewModel>(InTreeItem)) .OnCheckStateChanged(this, &FUsdStagePayloadColumn::OnCheckedPayload, StaticCastSharedPtr<FUsdPrimViewModel>(InTreeItem));
211 Возвращает Item
```

<a id="sym-407886"></a>

## FUsdStagePayloadColumn::GenerateWidget::__anon6254e9860202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 198 · function

```
EVisibility FUsdStagePayloadColumn::GenerateWidget::__anon6254e9860202()
```

Лямбда AST · строки 198–205

```
197 Захват лямбды — [TreeItem]
199 Если (const TSharedPtr<FUsdPrimViewModel> PinnedItem = TreeItem.Pin())
201   Возвращает PinnedItem->RowData->HasPayload() ? EVisibility::Visible : EVisibility::Collapsed
204 Возвращает EVisibility::Collapsed
```

<a id="sym-407887"></a>

## FUsdStageVisibilityColumn::OnToggleVisibility

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 220 · function

```
FReply FUsdStageVisibilityColumn::OnToggleVisibility(const FUsdPrimViewModelPtr TreeItem)
```

AST · строки 220–229

```
222 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("VisibilityTransaction", "Toggle visibility of prim '{0}'"), FText::FromName(TreeItem->UsdPrim.GetName())) );
226 Вызывает TreeItem->ToggleVisibility()
228 Возвращает FReply::Handled()
```

<a id="sym-407888"></a>

## FUsdStageVisibilityColumn::GetBrush

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 231 · function

```
const FSlateBrush * FUsdStageVisibilityColumn::GetBrush(const FUsdPrimViewModelPtr TreeItem,const TSharedPtr<SButton> Button) const
```

AST · строки 231–243

```
233 Объявляет — const bool bIsButtonHovered = Button.IsValid() && Button->IsHovered();
235 Если (TreeItem->RowData->IsVisible())
237   Возвращает bIsButtonHovered ? FAppStyle::GetBrush("Level.VisibleHighlightIcon16x") : FAppStyle::GetBrush("Level.VisibleIcon16x")
239 Иначе
241   Возвращает bIsButtonHovered ? FAppStyle::GetBrush("Level.NotVisibleHighlightIcon16x") : FAppStyle::GetBrush("Level.NotVisibleIcon16x")
```

<a id="sym-407889"></a>

## FUsdStageVisibilityColumn::GetForegroundColor

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 245 · function

```
FSlateColor FUsdStageVisibilityColumn::GetForegroundColor(const FUsdPrimViewModelPtr TreeItem,const TSharedPtr<ITableRow> TableRow,const TSharedPtr<SButton> Button) const
```

AST · строки 245–267

```
247 Если (!TreeItem.IsValid() || !TableRow.IsValid() || !Button.IsValid())
249   Возвращает FSlateColor::UseForeground()
252 Объявляет — const bool bIsRowHovered = TableRow->AsWidget()->IsHovered();
253 Объявляет — const bool bIsButtonHovered = Button->IsHovered();
254 Объявляет — const bool bIsRowSelected = TableRow->IsItemSelected();
255 Объявляет — const bool bIsPrimVisible = TreeItem->RowData->IsVisible();
257 Если (bIsPrimVisible && !bIsRowHovered && !bIsRowSelected)
259   Возвращает FLinearColor::Transparent
261 Иначе
261   Если (bIsButtonHovered && !bIsRowSelected)
263     Возвращает FAppStyle::GetSlateColor(TEXT("Colors.ForegroundHover"))
266 Возвращает FSlateColor::UseForeground()
```

<a id="sym-407890"></a>

## FUsdStageVisibilityColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 269 · function

```
TSharedRef<SWidget> FUsdStageVisibilityColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 269–311

```
271 Если (!InTreeItem)
273   Возвращает SNullWidget::NullWidget
276 Объявляет — const TSharedPtr<FUsdPrimViewModel> TreeItem = StaticCastSharedPtr<FUsdPrimViewModel>(InTreeItem);
277 Объявляет — const float ItemSize = FUsdStageEditorStyle::Get()->GetFloat("UsdStageEditor.ListItemHeight");
280 Если (!TreeItem->HasVisibilityAttribute())
282   Возвращает SNew(SBox) .HeightOverride(ItemSize) .WidthOverride(ItemSize) .Visibility(EVisibility::Visible) .ToolTip(SNew(SToolTip).Text(LOCTEXT("NoGeomImageable", "Only prims with the GeomImageable schema (or derived) have the visibility attribute!")))
289 Объявляет — TSharedPtr<SButton> Button = SNew(SButton) .ContentPadding(0) .ButtonStyle(FUsdStageEditorStyle::Get(), TEXT("NoBorder")) .OnClicked(this, &FUsdStageVisibilityColumn::OnToggleVisibility, TreeItem) .ToolTip(SNew(SToolTip).Text(LOCTEXT("GeomImageable", "Toggle the visibility of this prim"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center);
297 Объявляет — TSharedPtr<SImage> Image = SNew(SImage) .Image(this, &FUsdStageVisibilityColumn::GetBrush, TreeItem, Button) .ColorAndOpacity(this, &FUsdStageVisibilityColumn::GetForegroundColor, TreeItem, TableRow, Button);
301 Вызывает Button->SetContent(Image.ToSharedRef())
303 Возвращает SNew(SBox) .HeightOverride(ItemSize) .WidthOverride(ItemSize) .Visibility(EVisibility::Visible) [ Button.ToSharedRef() ]
```

<a id="sym-407891"></a>

## FUsdStagePrimTypeColumn::GenerateWidget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 317 · function

```
TSharedRef<SWidget> FUsdStagePrimTypeColumn::GenerateWidget(const TSharedPtr<IUsdTreeViewItem> InTreeItem,const TSharedPtr<ITableRow> TableRow)
```

AST · строки 317–329

```
319 Объявляет — TSharedPtr<FUsdPrimViewModel> TreeItem = StaticCastSharedPtr<FUsdPrimViewModel>(InTreeItem);
322 Возвращает SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TreeItem->RowData, &FUsdPrimModel::GetType) ]
```

<a id="sym-407892"></a>

## SUsdStageTreeView::Construct

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 332 · function

```
void SUsdStageTreeView::Construct(const FArguments & InArgs)
```

AST · строки 332–438

```
334 Вызывает SUsdTreeView::Construct(SUsdTreeView::FArguments())
336 Записывает в OnContextMenuOpening значение FOnContextMenuOpening::CreateSP(this, &SUsdStageTreeView::ConstructPrimContextMenu)
338 Записывает в OnSelectionChanged значение FOnSelectionChanged::CreateLambda( [this](FUsdPrimViewModelPtr UsdStageTreeItem, ESelectInfo::Type SelectionType) { FString SelectedPrimPath; if (UsdStageTreeItem) { SelectedPrimPath = UsdToUnreal::ConvertPath(UsdStageTreeItem->UsdPrim.GetPrimPath()); } TArray<FString> SelectedPrimPaths = GetSelectedPrimPaths(); this->OnPrimSelectionChanged.ExecuteIfBound(SelectedPrimPaths); } )
353 Записывает в OnExpansionChanged значение FOnExpansionChanged::CreateLambda( [this](const FUsdPrimViewModelPtr& UsdPrimViewModel, bool bIsExpanded) { if (!UsdPrimViewModel) { return; } const UE::FUsdPrim& Prim = UsdPrimViewModel->UsdPrim; if (!Prim) { return; } UsdPrimViewModel->SetIsExpanded(bIsExpanded); // We have a special handling for the root because we'll want to manually expand it by // default at first but also remember if the user collapsed it or not. For all // other prims we truly just leave the nodes at default collapsed unless we have // recorded that the node should be expanded if (Prim.IsPseudoRoot()) { RootWasExpanded = bIsExpanded; } else { const FString& PrimPath = Prim.GetPrimPath().GetString(); if (bIsExpanded) { ExpandedPrimPaths.Add(PrimPath); } else { ExpandedPrimPaths.Remove(PrimPath); } } } )
392 Записывает в OnPrimSelectionChanged значение InArgs._OnPrimSelectionChanged
394 Записывает в PostUndoRedoHandle значение FEditorDelegates::PostUndoRedo.AddLambda( [this]() { // This is in charge of restoring our expansion states after we undo/redo a prim rename RequestExpansionStateRestore(); } )
402 Записывает в UICommandList значение MakeShared<FUICommandList>()
403 Вызывает UICommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnCutPrim), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack) )
408 Вызывает UICommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnCopyPrim), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnStage) )
413 Вызывает UICommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnPastePrim), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::CanPastePrim) )
418 Вызывает UICommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnDuplicatePrim, EUsdDuplicateType::AllLocalLayerSpecs), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnStage) )
423 Вызывает UICommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnDeletePrim), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack) )
428 Вызывает UICommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnRenamePrim), FCanExecuteAction::CreateLambda( [this]() { return SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack() && GetSelectedItems().Num() == 1; } ) )
```

<a id="sym-407893"></a>

## SUsdStageTreeView::Construct::__anon6254e9860302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 340 · function

```
SUsdStageTreeView::Construct::__anon6254e9860302(FUsdPrimViewModelPtr UsdStageTreeItem, ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 340–350

```
339 Захват лямбды — [this]
341 Объявляет — FString SelectedPrimPath;
343 Если (UsdStageTreeItem)
345   Записывает в SelectedPrimPath значение UsdToUnreal::ConvertPath(UsdStageTreeItem->UsdPrim.GetPrimPath())
348 Объявляет — TArray<FString> SelectedPrimPaths = GetSelectedPrimPaths();
349 Вызывает this->OnPrimSelectionChanged.ExecuteIfBound(SelectedPrimPaths)
```

<a id="sym-407894"></a>

## SUsdStageTreeView::Construct::__anon6254e9860402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 355 · function

```
SUsdStageTreeView::Construct::__anon6254e9860402(const FUsdPrimViewModelPtr& UsdPrimViewModel, bool bIsExpanded)
```

Лямбда AST · строки 355–389

```
354 Захват лямбды — [this]
356 Если (!UsdPrimViewModel)
358   Завершает вызов без значения
361 Объявляет — const UE::FUsdPrim& Prim = UsdPrimViewModel->UsdPrim;
362 Если (!Prim)
364   Завершает вызов без значения
367 Вызывает UsdPrimViewModel->SetIsExpanded(bIsExpanded)
373 Если (Prim.IsPseudoRoot())
375   Записывает в RootWasExpanded значение bIsExpanded
377 Иначе
379   Объявляет — const FString& PrimPath = Prim.GetPrimPath().GetString();
380   Если (bIsExpanded)
382     Вызывает ExpandedPrimPaths.Add(PrimPath)
384   Иначе
386     Вызывает ExpandedPrimPaths.Remove(PrimPath)
```

<a id="sym-407895"></a>

## SUsdStageTreeView::Construct::__anon6254e9860502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 396 · function

```
SUsdStageTreeView::Construct::__anon6254e9860502()
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [this]
398 Вызывает RequestExpansionStateRestore()
```

<a id="sym-407896"></a>

## SUsdStageTreeView::Construct::__anon6254e9860602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 433 · function

```
SUsdStageTreeView::Construct::__anon6254e9860602()
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [this]
434 Возвращает SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack() && GetSelectedItems().Num() == 1
```

<a id="sym-407897"></a>

## SUsdStageTreeView::~SUsdStageTreeView

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 440 · function

```
SUsdStageTreeView::~SUsdStageTreeView()
```

Передаёт управление FEditorDelegates::PostUndoRedo.Remove с аргументами PostUndoRedoHandle. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает FEditorDelegates::PostUndoRedo.Remove(PostUndoRedoHandle)
```

<a id="sym-407898"></a>

## SUsdStageTreeView::OnGenerateRow

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 445 · function

```
TSharedRef<ITableRow> SUsdStageTreeView::OnGenerateRow(FUsdPrimViewModelRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SUsdTreeRow<FUsdPrimViewModelRef>, InDisplayNode, OwnerTable, SharedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает SNew(SUsdTreeRow<FUsdPrimViewModelRef>, InDisplayNode, OwnerTable, SharedData)
```

<a id="sym-407899"></a>

## SUsdStageTreeView::OnGetChildren

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 450 · function

```
void SUsdStageTreeView::OnGetChildren(FUsdPrimViewModelRef InParent,TArray<FUsdPrimViewModelRef> & OutChildren) const
```

AST · строки 450–456

```
452 Перебор — for (const FUsdPrimViewModelRef& Child : InParent->UpdateChildren())
454   Вызывает OutChildren.Add(Child)
```

<a id="sym-407900"></a>

## SUsdStageTreeView::Refresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 458 · function

```
void SUsdStageTreeView::Refresh(const UE::FUsdStageWeak & NewStage)
```

AST · строки 458–483

```
460 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SUsdStageTreeView::Refresh)
462 Объявляет — UE::FUsdStageWeak OldStage = RootItems.Num() > 0 ? RootItems[0]->UsdStage : UE::FUsdStageWeak();
464 Вызывает RootItems.Empty()
466 Записывает в UsdStage значение NewStage
468 Если (OldStage != NewStage)
470   Вызывает RootWasExpanded.Reset()
471   Вызывает ExpandedPrimPaths.Reset()
474 Если (NewStage)
476   Если (UE::FUsdPrim RootPrim = NewStage.GetPseudoRoot())
478     Вызывает RootItems.Add(MakeShared<FUsdPrimViewModel>(nullptr, UsdStage, RootPrim))
481   Вызывает RequestExpansionStateRestore()
```

<a id="sym-407901"></a>

## SUsdStageTreeView::RefreshPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 485 · function

```
void SUsdStageTreeView::RefreshPrim(const FString & PrimPath,bool bResync)
```

AST · строки 485–522

```
487 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SUsdStageTreeView::RefreshPrim)
489 Объявляет — FScopedUnrealAllocs UnrealAllocs;
491 Объявляет — FUsdPrimViewModelPtr FoundItem = GetItemFromPrimPath(PrimPath);
493 Если (FoundItem.IsValid())
495   Вызывает FoundItem->RefreshData(true)
498   Если (!FoundItem->UsdPrim)
500     Если (FoundItem->ParentItem)
502       Вызывает FoundItem->ParentItem->RefreshData(true)
504     Иначе
506       Вызывает RootItems.Remove(FoundItem.ToSharedRef())
511 Иначе
513   Объявляет — FWriteScopeLock StageTreeViewLock{RefreshStateLock};
514   Записывает в bNeedsFullUpdate значение true
517 Если (bResync)
519   Объявляет — FWriteScopeLock StageTreeViewLock{RefreshStateLock};
520   Записывает в bNeedsFullUpdate значение true
```

<a id="sym-407902"></a>

## SUsdStageTreeView::GetItemFromPrimPath

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 524 · function

```
FUsdPrimViewModelPtr SUsdStageTreeView::GetItemFromPrimPath(const FString & PrimPath)
```

AST · строки 524–593

```
526 Объявляет — FScopedUnrealAllocs UnrealAllocs;
528 Объявляет — UE::FSdfPath UsdPrimPath(*PrimPath);
529 Если (!UsdStage.GetPrimAtPath(UsdPrimPath))
531   Возвращает nullptr
534 Объявляет — TFunction<FUsdPrimViewModelPtr(const UE::FSdfPath&, const FUsdPrimViewModelRef&)> FindTreeItemFromPrimPath;
535 Записывает в FindTreeItemFromPrimPath значение [&FindTreeItemFromPrimPath, this](const UE::FSdfPath& UsdPrimPath, const FUsdPrimViewModelRef& ItemRef) -> FUsdPrimViewModelPtr { UE::FSdfPath ItemPath = ItemRef->UsdPrim.GetPrimPath(); if (ItemPath == UsdPrimPath) { return ItemRef; } else if (UsdPrimPath.HasPrefix(ItemPath)) { // If we're past the check at the top of this function we know we have a prim for this path.
			// If we do, then we *must* be able to generate a FUsdPrimViewModelPtr for it (if we dig deep enough),
			// so let's expand ItemRef's parent on-demand, so that we generate our children that we can step into if (!ItemRef->ShouldGenerateChildren() && ItemRef->ParentItem) { SetItemExpansion(StaticCastSharedRef<FUsdPrimViewModel>(ItemRef->ParentItem->AsShared()), true); } for (FUsdPrimViewModelRef ChildItem : ItemRef->Children) { if (FUsdPrimViewModelPtr ChildValue = FindTreeItemFromPrimPath(UsdPrimPath, ChildItem)) { return ChildValue; } } } return {}; }
566 Объявляет — FUsdPrimViewModelPtr FoundItem = nullptr;
567 Перебор — for (FUsdPrimViewModelRef RootItem : this->RootItems)
569   Объявляет — UE::FSdfPath PrimPathToSearch = UsdPrimPath;
571   Записывает в FoundItem значение FindTreeItemFromPrimPath(PrimPathToSearch, RootItem)
574   Цикл с условием — while (!FoundItem.IsValid())
576     Объявляет — UE::FSdfPath ParentPrimPath = PrimPathToSearch.GetParentPath();
577     Если (ParentPrimPath == PrimPathToSearch)
579       Выходит из ближайшего цикла или switch — break;
581     Записывает в PrimPathToSearch значение MoveTemp(ParentPrimPath)
583     Записывает в FoundItem значение FindTreeItemFromPrimPath(PrimPathToSearch, RootItem)
586   Если (FoundItem.IsValid())
588     Выходит из ближайшего цикла или switch — break;
592 Возвращает FoundItem
```

<a id="sym-407903"></a>

## SUsdStageTreeView::GetItemFromPrimPath::__anon6254e9860702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 537 · function

```
FUsdPrimViewModelPtr SUsdStageTreeView::GetItemFromPrimPath::__anon6254e9860702(const UE::FSdfPath& UsdPrimPath, const FUsdPrimViewModelRef& ItemRef)
```

Лямбда AST · строки 537–563

```
535 Захват лямбды — [&FindTreeItemFromPrimPath, this]
538 Объявляет — UE::FSdfPath ItemPath = ItemRef->UsdPrim.GetPrimPath();
539 Если (ItemPath == UsdPrimPath)
541   Возвращает ItemRef
543 Иначе
543   Если (UsdPrimPath.HasPrefix(ItemPath))
548     Если (!ItemRef->ShouldGenerateChildren() && ItemRef->ParentItem)
550       Вызывает SetItemExpansion(StaticCastSharedRef<FUsdPrimViewModel>(ItemRef->ParentItem->AsShared()), true)
553     Перебор — for (FUsdPrimViewModelRef ChildItem : ItemRef->Children)
555       Если (FUsdPrimViewModelPtr ChildValue = FindTreeItemFromPrimPath(UsdPrimPath, ChildItem))
557         Возвращает ChildValue
562 Возвращает {}
```

<a id="sym-407904"></a>

## SUsdStageTreeView::SelectItemsInternal

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 595 · function

```
void SUsdStageTreeView::SelectItemsInternal(const TArray<FUsdPrimViewModelRef> & ItemsToSelect)
```

AST · строки 595–616

```
597 Если (ItemsToSelect.Num() > 0)
602   Вызывает Private_ClearSelection()
604   Объявляет — const bool bSelected = true;
605   Вызывает SetItemSelection(ItemsToSelect, bSelected)
606   Вызывает ScrollItemIntoView(ItemsToSelect.Last())
608 Иначе
610   Вызывает ClearSelection()
614   Вызывает OnPrimSelectionChanged.ExecuteIfBound({})
```

<a id="sym-407905"></a>

## SUsdStageTreeView::SetSelectedPrimPaths

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 618 · function

```
void SUsdStageTreeView::SetSelectedPrimPaths(const TArray<FString> & PrimPaths)
```

AST · строки 618–634

```
620 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetSelectedPrimPaths)
622 Объявляет — TArray<FUsdPrimViewModelRef> ItemsToSelect;
623 Вызывает ItemsToSelect.Reserve(PrimPaths.Num())
625 Перебор — for (const FString& PrimPath : PrimPaths)
627   Если (FUsdPrimViewModelPtr FoundItem = GetItemFromPrimPath(PrimPath))
629     Вызывает ItemsToSelect.Add(FoundItem.ToSharedRef())
633 Вызывает SelectItemsInternal(ItemsToSelect)
```

<a id="sym-407906"></a>

## SUsdStageTreeView::SetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 636 · function

```
void SUsdStageTreeView::SetSelectedPrims(const TArray<UE::FUsdPrim> & Prims)
```

AST · строки 636–646

```
638 Объявляет — TArray<FString> PrimPaths;
639 Вызывает PrimPaths.Reserve(Prims.Num())
640 Перебор — for (const UE::FUsdPrim& Prim : Prims)
642   Вызывает PrimPaths.Add(Prim.GetPrimPath().GetString())
645 Вызывает SetSelectedPrimPaths(PrimPaths)
```

<a id="sym-407907"></a>

## SUsdStageTreeView::GetSelectedPrimPaths

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 648 · function

```
TArray<FString> SUsdStageTreeView::GetSelectedPrimPaths()
```

AST · строки 648–659

```
650 Объявляет — TArray<FString> SelectedPrimPaths;
651 Вызывает SelectedPrimPaths.Reserve(GetNumItemsSelected())
653 Перебор — for (FUsdPrimViewModelRef SelectedItem : GetSelectedItems())
655   Вызывает SelectedPrimPaths.Add(SelectedItem->UsdPrim.GetPrimPath().GetString())
658 Возвращает SelectedPrimPaths
```

<a id="sym-407908"></a>

## SUsdStageTreeView::GetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 661 · function

```
TArray<UE::FUsdPrim> SUsdStageTreeView::GetSelectedPrims()
```

AST · строки 661–672

```
663 Объявляет — TArray<UE::FUsdPrim> SelectedPrims;
664 Вызывает SelectedPrims.Reserve(GetNumItemsSelected())
666 Перебор — for (FUsdPrimViewModelRef SelectedItem : GetSelectedItems())
668   Вызывает SelectedPrims.Add(SelectedItem->UsdPrim)
671 Возвращает SelectedPrims
```

<a id="sym-407909"></a>

## SUsdStageTreeView::SetupColumns

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 674 · function

```
void SUsdStageTreeView::SetupColumns()
```

AST · строки 674–703

```
676 Вызывает HeaderRowWidget->ClearColumns()
678 Объявляет — SHeaderRow::FColumn::FArguments VisibilityColumnArguments;
679 Вызывает VisibilityColumnArguments.FixedWidth(24.f)
681 Вызывает AddColumn(TEXT("Visibility"), FText(), MakeShared<FUsdStageVisibilityColumn>(), VisibilityColumnArguments)
684 Объявляет — TSharedRef<FUsdStageNameColumn> PrimNameColumn = MakeShared<FUsdStageNameColumn>();
685 Записывает в PrimNameColumn->OwnerTree значение SharedThis(this)
686 Записывает в PrimNameColumn->bIsMainColumn значение true
687 Вызывает PrimNameColumn->OnPrimNameCommitted.BindRaw(this, &SUsdStageTreeView::OnPrimNameCommitted)
688 Вызывает PrimNameColumn->OnPrimNameUpdated.BindRaw(this, &SUsdStageTreeView::OnPrimNameUpdated)
690 Объявляет — SHeaderRow::FColumn::FArguments PrimNameColumnArguments;
691 Вызывает PrimNameColumnArguments.FillWidth(70.f)
693 Вызывает AddColumn(TEXT("Prim"), LOCTEXT("Prim", "Prim"), PrimNameColumn, PrimNameColumnArguments)
696 Объявляет — SHeaderRow::FColumn::FArguments TypeColumnArguments;
697 Вызывает TypeColumnArguments.FillWidth(15.f)
698 Вызывает AddColumn(TEXT("Type"), LOCTEXT("Type", "Type"), MakeShared<FUsdStagePrimTypeColumn>(), TypeColumnArguments)
700 Объявляет — SHeaderRow::FColumn::FArguments PayloadColumnArguments;
701 Вызывает PayloadColumnArguments.FillWidth(15.f).HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center)
702 Вызывает AddColumn(TEXT("Payload"), LOCTEXT("Payload", "Payload"), MakeShared<FUsdStagePayloadColumn>(), PayloadColumnArguments)
```

<a id="sym-407910"></a>

## SUsdStageTreeView::ConstructPrimContextMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 705 · function

```
TSharedPtr<SWidget> SUsdStageTreeView::ConstructPrimContextMenu()
```

AST · строки 705–940

```
707 Объявляет — TSharedRef<SWidget> MenuWidget = SNullWidget::NullWidget;
709 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
710 Объявляет — FMenuBuilder PrimOptions(bInShouldCloseWindowAfterMenuSelection, UICommandList);
711 Вызывает PrimOptions.BeginSection("Edit", LOCTEXT("EditText", "Edit"))
713 Вызывает PrimOptions.AddMenuEntry( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return GetSelectedItems().Num() == 0 ? LOCTEXT("AddTopLevelPrim", "Add Prim") : LOCTEXT("AddPrim", "Add Child"); } )), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return GetSelectedItems().Num() == 0 ? LOCTEXT("AddTopPrim_ToolTip", "Adds a new top-level prim") : LOCTEXT("AddPrim_ToolTip", "Adds a new prim as a child of this one"); } )), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.PlaceActors"), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnAddChildPrim), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::CanAddChildPrim) ), NAME_None, EUserInterfaceActionType::Button )
736 Вызывает PrimOptions.AddMenuEntry( FGenericCommands::Get().Cut, NAME_None, LOCTEXT("Cut_Text", "Cut"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("Cut_ToolTip", "Cuts the selected prim's specs from the stage's local layer stack") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack; } )) )
750 Вызывает PrimOptions.AddMenuEntry( FGenericCommands::Get().Copy, NAME_None, LOCTEXT("Copy_Text", "Copy"), LOCTEXT("Copy_ToolTip", "Copies the selected prims") )
757 Вызывает PrimOptions.AddMenuEntry( FGenericCommands::Get().Paste, NAME_None, LOCTEXT("Paste_Text", "Paste"), LOCTEXT("Paste_ToolTip", "Pastes a flattened representation of the cut/copied prims as children of this prim, on the current edit target") )
764 Объявляет — const bool bInOpenSubMenuOnClick = false;
765 Вызывает PrimOptions.AddSubMenu( LOCTEXT("Duplicate_Text", "Duplicate..."), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SUsdStageTreeView::FillDuplicateSubmenu), bInOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate") )
773 Вызывает PrimOptions.AddMenuEntry( FGenericCommands::Get().Delete, NAME_None, LOCTEXT("Delete_Text", "Delete"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("Delete_ToolTip", "Deletes the selected prim's specs from the local layer stack") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack; } )) )
787 Вызывает PrimOptions.AddMenuEntry( FGenericCommands::Get().Rename, NAME_None, LOCTEXT("Rename_Text", "Rename"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("Rename_ToolTip", "Renames the selected prim's specs on the local layer stack") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack; } )) )
801 Вызывает PrimOptions.AddSubMenu( LOCTEXT("Collapsing_Text", "Collapsing..."), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SUsdStageTreeView::FillCollapsingSubmenu), bInOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Merge") )
809 Вызывает PrimOptions.EndSection()
811 Вызывает PrimOptions.BeginSection("Payloads", LOCTEXT("Payloads", "Payloads"))
813 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("TogglePayloads", "Toggle All Payloads"), LOCTEXT("TogglePayloads_ToolTip", "Toggles all payloads for this prim and its children"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnToggleAllPayloads, EPayloadsTrigger::Toggle), FCanExecuteAction()), NAME_None, EUserInterfaceActionType::Button )
822 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("LoadPayloads", "Load All Payloads"), LOCTEXT("LoadPayloads_ToolTip", "Loads all payloads for this prim and its children"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnToggleAllPayloads, EPayloadsTrigger::Load), FCanExecuteAction()), NAME_None, EUserInterfaceActionType::Button )
831 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("UnloadPayloads", "Unload All Payloads"), LOCTEXT("UnloadPayloads_ToolTip", "Unloads all payloads for this prim and its children"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnToggleAllPayloads, EPayloadsTrigger::Unload), FCanExecuteAction()), NAME_None, EUserInterfaceActionType::Button )
840 Вызывает PrimOptions.EndSection()
842 Вызывает PrimOptions.BeginSection("Composition", LOCTEXT("Composition", "Composition"))
844 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("AddReference", "Add Reference"), LOCTEXT("AddReference_ToolTip", "Adds a reference for this prim"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnAddReference), FCanExecuteAction::CreateLambda( [this]() { return GetSelectedItems().Num() == 1 && GetSelectedItems()[0]->UsdPrim && !GetSelectedItems()[0]->UsdPrim.IsPseudoRoot(); } ) ), NAME_None, EUserInterfaceActionType::Button )
861 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("ClearReferences", "Clear References"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimHaveReferenceSpecOnLocalLayerStack() ? LOCTEXT("ClearReferences_ToolTip", "Clears the references for this prim") : LOCTEXT("ClearReferencesNoSpec_ToolTip", "The prim doesn't have any reference spec on the current edit target"); } )), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnClearReferences), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimHaveReferenceSpecOnLocalLayerStack) ), NAME_None, EUserInterfaceActionType::Button )
880 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("AddPayload", "Add Payload"), LOCTEXT("AddPayload_ToolTip", "Adds a payload for this prim"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnAddPayload), FCanExecuteAction::CreateLambda( [this]() { return GetSelectedItems().Num() == 1 && GetSelectedItems()[0]->UsdPrim && !GetSelectedItems()[0]->UsdPrim.IsPseudoRoot(); } ) ), NAME_None, EUserInterfaceActionType::Button )
897 Вызывает PrimOptions.AddMenuEntry( LOCTEXT("ClearPayloads", "Clear Payloads"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimHavePayloadSpecOnLocalLayerStack() ? LOCTEXT("ClearPayloads_ToolTip", "Clears the payloads for this prim") : LOCTEXT("ClearPayloadsNoSpec_ToolTip", "The prim doesn't have any payload spec on the current edit target"); } )), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnClearPayloads), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimHavePayloadSpecOnLocalLayerStack) ), NAME_None, EUserInterfaceActionType::Button )
916 Вызывает PrimOptions.EndSection()
918 Вызывает PrimOptions.BeginSection("Schemas", LOCTEXT("Schemas", "Schemas"))
920 Объявляет — const bool bInOpenSubMenuOnClick = false;
921 Вызывает PrimOptions.AddSubMenu( LOCTEXT("AddSchemaText", "Add schema..."), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SUsdStageTreeView::FillAddSchemaSubmenu), bInOpenSubMenuOnClick )
928 Вызывает PrimOptions.AddSubMenu( LOCTEXT("RemoveSchemaText", "Remove schema..."), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SUsdStageTreeView::FillRemoveSchemaSubmenu), bInOpenSubMenuOnClick )
935 Вызывает PrimOptions.EndSection()
937 Записывает в MenuWidget значение PrimOptions.MakeWidget()
939 Возвращает MenuWidget
```

<a id="sym-407911"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 716 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860802()
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — [this]
717 Возвращает GetSelectedItems().Num() == 0 ? LOCTEXT("AddTopLevelPrim", "Add Prim") : LOCTEXT("AddPrim", "Add Child")
```

<a id="sym-407912"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 722 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860902()
```

Лямбда AST · строки 722–725

```
721 Захват лямбды — [this]
723 Возвращает GetSelectedItems().Num() == 0 ? LOCTEXT("AddTopPrim_ToolTip", "Adds a new top-level prim") : LOCTEXT("AddPrim_ToolTip", "Adds a new prim as a child of this one")
```

<a id="sym-407913"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 742 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860a02()
```

Лямбда AST · строки 742–746

```
741 Захват лямбды — [this]
743 Возвращает DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("Cut_ToolTip", "Cuts the selected prim's specs from the stage's local layer stack") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack
```

<a id="sym-407914"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 779 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860b02()
```

Лямбда AST · строки 779–783

```
778 Захват лямбды — [this]
780 Возвращает DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("Delete_ToolTip", "Deletes the selected prim's specs from the local layer stack") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack
```

<a id="sym-407915"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 793 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860c02()
```

Лямбда AST · строки 793–797

```
792 Захват лямбды — [this]
794 Возвращает DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("Rename_ToolTip", "Renames the selected prim's specs on the local layer stack") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack
```

<a id="sym-407916"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 852 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860d02()
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — [this]
853 Возвращает GetSelectedItems().Num() == 1 && GetSelectedItems()[0]->UsdPrim && !GetSelectedItems()[0]->UsdPrim.IsPseudoRoot()
```

<a id="sym-407917"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860e02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 865 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860e02()
```

Лямбда AST · строки 865–869

```
864 Захват лямбды — [this]
866 Возвращает DoesPrimHaveReferenceSpecOnLocalLayerStack() ? LOCTEXT("ClearReferences_ToolTip", "Clears the references for this prim") : LOCTEXT("ClearReferencesNoSpec_ToolTip", "The prim doesn't have any reference spec on the current edit target")
```

<a id="sym-407918"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860f02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 888 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9860f02()
```

Лямбда AST · строки 888–890

```
887 Захват лямбды — [this]
889 Возвращает GetSelectedItems().Num() == 1 && GetSelectedItems()[0]->UsdPrim && !GetSelectedItems()[0]->UsdPrim.IsPseudoRoot()
```

<a id="sym-407919"></a>

## SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9861002

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 901 · function

```
SUsdStageTreeView::ConstructPrimContextMenu::__anon6254e9861002()
```

Лямбда AST · строки 901–905

```
900 Захват лямбды — [this]
902 Возвращает DoesPrimHavePayloadSpecOnLocalLayerStack() ? LOCTEXT("ClearPayloads_ToolTip", "Clears the payloads for this prim") : LOCTEXT("ClearPayloadsNoSpec_ToolTip", "The prim doesn't have any payload spec on the current edit target")
```

<a id="sym-407920"></a>

## SUsdStageTreeView::OnAddChildPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 942 · function

```
void SUsdStageTreeView::OnAddChildPrim()
```

AST · строки 942–969

```
944 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
947 Если (MySelectedItems.Num() > 0)
949   Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
951     Объявляет — FUsdPrimViewModelRef TreeItem = MakeShared<FUsdPrimViewModel>(&SelectedItem.Get(), SelectedItem->UsdStage);
952     Вызывает SelectedItem->Children.Add(TreeItem)
954     Записывает в PendingRenameItem значение TreeItem
955     Вызывает ScrollItemIntoView(TreeItem)
959 Иначе
961   Объявляет — FUsdPrimViewModelRef TreeItem = MakeShared<FUsdPrimViewModel>(nullptr, UsdStage);
962   Вызывает RootItems.Add(TreeItem)
964   Записывает в PendingRenameItem значение TreeItem
965   Вызывает ScrollItemIntoView(TreeItem)
968 Вызывает RequestTreeRefresh()
```

<a id="sym-407921"></a>

## SUsdStageTreeView::OnCutPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 971 · function

```
void SUsdStageTreeView::OnCutPrim()
```

AST · строки 971–998

```
973 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
974 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
976   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
978     Завершает вызов без значения
982 Объявляет — FScopedTransaction Transaction(LOCTEXT("CutPrimTransaction", "Cut prims"));
984 Объявляет — UE::FSdfChangeBlock Block;
986 Объявляет — TArray<UE::FUsdPrim> Prims;
987 Вызывает Prims.Reserve(MySelectedItems.Num())
989 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
991   Если (SelectedItem->UsdPrim)
993     Вызывает Prims.Add(SelectedItem->UsdPrim)
997 Вызывает UsdUtils::CutPrims(Prims)
```

<a id="sym-407922"></a>

## SUsdStageTreeView::OnCopyPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1000 · function

```
void SUsdStageTreeView::OnCopyPrim()
```

AST · строки 1000–1016

```
1002 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1004 Объявляет — TArray<UE::FUsdPrim> Prims;
1005 Вызывает Prims.Reserve(MySelectedItems.Num())
1007 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1009   Если (SelectedItem->UsdPrim)
1011     Вызывает Prims.Add(SelectedItem->UsdPrim)
1015 Вызывает UsdUtils::CopyPrims(Prims)
```

<a id="sym-407923"></a>

## SUsdStageTreeView::OnPastePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1018 · function

```
void SUsdStageTreeView::OnPastePrim()
```

AST · строки 1018–1060

```
1020 Если (!UsdStage)
1022   Завершает вызов без значения
1025 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1026 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1028   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1030     Завершает вызов без значения
1034 Объявляет — FScopedTransaction Transaction(LOCTEXT("PastePrimTransaction", "Paste prims"));
1036 Объявляет — UE::FSdfChangeBlock Block;
1038 Объявляет — UE::FUsdPrim ParentPrim;
1041 Если (MySelectedItems.IsEmpty())
1043   Записывает в ParentPrim значение UsdStage.GetPseudoRoot()
1045 Иначе
1045   Если (MySelectedItems.Num() > 0)
1048     Записывает в ParentPrim значение MySelectedItems[0]->UsdPrim.GetParent()
1051 Если (!ParentPrim)
1053   Завершает вызов без значения
1057 Вызывает ExpandedPrimPaths.Add(ParentPrim.GetPrimPath().GetString())
1059 Вызывает UsdUtils::PastePrims(ParentPrim)
```

<a id="sym-407924"></a>

## SUsdStageTreeView::OnDuplicatePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1062 · function

```
void SUsdStageTreeView::OnDuplicatePrim(EUsdDuplicateType DuplicateType)
```

AST · строки 1062–1092

```
1064 Если (!UsdStage)
1066   Завершает вызов без значения
1069 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1070 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1072   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1074     Завершает вызов без значения
1078 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicatePrimTransaction", "Duplicate prims"));
1080 Объявляет — TArray<UE::FUsdPrim> Prims;
1081 Вызывает Prims.Reserve(MySelectedItems.Num())
1083 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1085   Если (SelectedItem->UsdPrim)
1087     Вызывает Prims.Add(SelectedItem->UsdPrim)
1091 Вызывает UsdUtils::DuplicatePrims(Prims, DuplicateType, UsdStage.GetEditTarget())
```

<a id="sym-407925"></a>

## SUsdStageTreeView::OnDeletePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1094 · function

```
void SUsdStageTreeView::OnDeletePrim()
```

AST · строки 1094–1113

```
1096 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1097 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1099   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1101     Завершает вызов без значения
1105 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeletePrimTransaction", "Delete prims"));
1107 Объявляет — UE::FSdfChangeBlock Block;
1109 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1111   Вызывает UsdUtils::RemoveAllLocalPrimSpecs(SelectedItem->UsdPrim)
```

<a id="sym-407926"></a>

## SUsdStageTreeView::OnRenamePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1115 · function

```
void SUsdStageTreeView::OnRenamePrim()
```

AST · строки 1115–1127

```
1117 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1119 Если (MySelectedItems.Num() > 0)
1121   Объявляет — FUsdPrimViewModelRef TreeItem = MySelectedItems[0];
1123   Записывает в TreeItem->bIsRenamingExistingPrim значение true
1124   Записывает в PendingRenameItem значение TreeItem
1125   Вызывает RequestScrollIntoView(TreeItem)
```

<a id="sym-407927"></a>

## SUsdStageTreeView::OnSetCollapsingPreference

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1129 · function

```
void SUsdStageTreeView::OnSetCollapsingPreference(UsdUtils::ECollapsingPreference Preference)
```

AST · строки 1129–1151

```
1131 Если (!UsdStage)
1133   Завершает вызов без значения
1136 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1137 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1139   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1141     Завершает вызов без значения
1145 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCollapsingPreferenceTransaction", "Set collapsing preference"));
1147 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1149   Вызывает UsdUtils::SetCollapsingPreference(SelectedItem->UsdPrim, Preference)
```

<a id="sym-407928"></a>

## SUsdStageTreeView::OnAddReference

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1153 · function

```
void SUsdStageTreeView::OnAddReference()
```

AST · строки 1153–1214

```
1155 Если (!UsdStage || !UsdStage.IsEditTargetValid())
1157   Завершает вызов без значения
1160 Объявляет — TStrongObjectPtr<UUsdReferenceOptions> Options = TStrongObjectPtr<UUsdReferenceOptions>{NewObject<UUsdReferenceOptions>()};
1161 Объявляет — UUsdReferenceOptions* OptionsPtr = Options.Get();
1162 Если (!OptionsPtr)
1164   Завершает вызов без значения
1167 Объявляет — bool bContinue = SUsdOptionsWindow::ShowOptions(*OptionsPtr, LOCTEXT("AddReferenceTitle", "Add reference"), LOCTEXT("AddReferenceAccept", "OK"));
1168 Если (!bContinue)
1170   Завершает вызов без значения
1173 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1174 Если (MySelectedItems.Num() != 1)
1176   Завершает вызов без значения
1178 Объявляет — UE::FUsdPrim Referencer = MySelectedItems[0]->UsdPrim;
1179 Если (UsdUtils::NotifyIfInstanceProxy(Referencer))
1181   Завершает вызов без значения
1186 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("AddReferenceTransaction", "Add reference from prim '{0}'"), FText::FromString(Referencer.GetPrimPath().GetString())) );
1191 Объявляет — FString ReferencedLayerPath = OptionsPtr->TargetFile.FilePath;
1192 Если (OptionsPtr->bInternalReference)
1194   Записывает в ReferencedLayerPath значение TEXT("")
1195   Записывает в OptionsPtr->bUseDefaultPrim значение false
1197 Иначе
1197   Если (FPaths::IsRelative(ReferencedLayerPath))
1199     Объявляет — FString AbsoluteLayerFromBinary = FPaths::ConvertRelativePathToFull(ReferencedLayerPath);
1200     Если (!FPaths::IsRelative(AbsoluteLayerFromBinary) && FPaths::FileExists(AbsoluteLayerFromBinary))
1202       Записывает в ReferencedLayerPath значение AbsoluteLayerFromBinary
1206 Вызывает UsdUtils::AddReference( Referencer, *ReferencedLayerPath, TOptional<EReferencerTypeHandling>{}, // Explicit unset optional to check project settings OptionsPtr->bUseDefaultPrim ? UE::FSdfPath{} : UE::FSdfPath{*OptionsPtr->TargetPrimPath}, OptionsPtr->TimeCodeOffset, OptionsPtr->TimeCodeScale )
```

<a id="sym-407929"></a>

## SUsdStageTreeView::OnClearReferences

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1216 · function

```
void SUsdStageTreeView::OnClearReferences()
```

AST · строки 1216–1233

```
1218 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1219 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1221   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1223     Завершает вызов без значения
1227 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearReferenceTransaction", "Clear references to USD layers"));
1229 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1231   Вызывает SelectedItem->ClearReferences()
```

<a id="sym-407930"></a>

## SUsdStageTreeView::OnAddPayload

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1235 · function

```
void SUsdStageTreeView::OnAddPayload()
```

AST · строки 1235–1296

```
1237 Если (!UsdStage || !UsdStage.IsEditTargetValid())
1239   Завершает вызов без значения
1242 Объявляет — TStrongObjectPtr<UUsdReferenceOptions> Options = TStrongObjectPtr<UUsdReferenceOptions>{NewObject<UUsdReferenceOptions>()};
1243 Объявляет — UUsdReferenceOptions* OptionsPtr = Options.Get();
1244 Если (!OptionsPtr)
1246   Завершает вызов без значения
1249 Объявляет — bool bContinue = SUsdOptionsWindow::ShowOptions(*OptionsPtr, LOCTEXT("AddPayloadTitle", "Add payload"), LOCTEXT("AddPayloadAccept", "OK"));
1250 Если (!bContinue)
1252   Завершает вызов без значения
1255 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1256 Если (MySelectedItems.Num() != 1)
1258   Завершает вызов без значения
1260 Объявляет — UE::FUsdPrim Referencer = MySelectedItems[0]->UsdPrim;
1261 Если (UsdUtils::NotifyIfInstanceProxy(Referencer))
1263   Завершает вызов без значения
1268 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("AddPayloadTransaction", "Add payload from prim '{0}'"), FText::FromString(Referencer.GetPrimPath().GetString())) );
1273 Объявляет — FString ReferencedLayerPath = OptionsPtr->TargetFile.FilePath;
1274 Если (OptionsPtr->bInternalReference)
1276   Записывает в ReferencedLayerPath значение TEXT("")
1277   Записывает в OptionsPtr->bUseDefaultPrim значение false
1279 Иначе
1279   Если (FPaths::IsRelative(ReferencedLayerPath))
1281     Объявляет — FString AbsoluteLayerFromBinary = FPaths::ConvertRelativePathToFull(ReferencedLayerPath);
1282     Если (!FPaths::IsRelative(AbsoluteLayerFromBinary) && FPaths::FileExists(AbsoluteLayerFromBinary))
1284       Записывает в ReferencedLayerPath значение AbsoluteLayerFromBinary
1288 Вызывает UsdUtils::AddPayload( Referencer, *ReferencedLayerPath, TOptional<EReferencerTypeHandling>{}, // Explicit unset optional to check project settings OptionsPtr->bUseDefaultPrim ? UE::FSdfPath{} : UE::FSdfPath{*OptionsPtr->TargetPrimPath}, OptionsPtr->TimeCodeOffset, OptionsPtr->TimeCodeScale )
```

<a id="sym-407931"></a>

## SUsdStageTreeView::OnClearPayloads

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1298 · function

```
void SUsdStageTreeView::OnClearPayloads()
```

AST · строки 1298–1315

```
1300 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1301 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1303   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1305     Завершает вызов без значения
1309 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearPayloadTransaction", "Clear payloads to USD layers"));
1311 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1313   Вызывает SelectedItem->ClearPayloads()
```

<a id="sym-407932"></a>

## SUsdStageTreeView::OnApplySchema

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1317 · function

```
void SUsdStageTreeView::OnApplySchema(FName SchemaName)
```

AST · строки 1317–1338

```
1319 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1320 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1322   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1324     Завершает вызов без значения
1328 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("ApplySchemaTransaction", "Apply the '{0}' schema onto selected prims"), FText::FromName(SchemaName)) );
1332 Объявляет — UE::FSdfChangeBlock Block;
1334 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1336   Вызывает SelectedItem->ApplySchema(SchemaName)
```

<a id="sym-407933"></a>

## SUsdStageTreeView::OnRemoveSchema

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1340 · function

```
void SUsdStageTreeView::OnRemoveSchema(FName SchemaName)
```

AST · строки 1340–1361

```
1342 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1343 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1345   Если (UsdUtils::NotifyIfInstanceProxy(SelectedItem->UsdPrim))
1347     Завершает вызов без значения
1351 Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("RemoveSchemaTransaction", "Remove the '{0}' schema from selected prims"), FText::FromName(SchemaName)) );
1355 Объявляет — UE::FSdfChangeBlock Block;
1357 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1359   Вызывает SelectedItem->RemoveSchema(SchemaName)
```

<a id="sym-407934"></a>

## SUsdStageTreeView::CanApplySchema

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1363 · function

```
bool SUsdStageTreeView::CanApplySchema(FName SchemaName)
```

AST · строки 1363–1381

```
1365 Если (!UsdStage || !UsdStage.IsEditTargetValid())
1367   Возвращает false
1370 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1372 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1374   Если (SelectedItem->CanApplySchema(SchemaName))
1376     Возвращает true
1380 Возвращает false
```

<a id="sym-407935"></a>

## SUsdStageTreeView::CanRemoveSchema

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1383 · function

```
bool SUsdStageTreeView::CanRemoveSchema(FName SchemaName)
```

AST · строки 1383–1401

```
1385 Если (!UsdStage || !UsdStage.IsEditTargetValid())
1387   Возвращает false
1390 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1392 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1394   Если (SelectedItem->CanRemoveSchema(SchemaName))
1396     Возвращает true
1400 Возвращает false
```

<a id="sym-407936"></a>

## SUsdStageTreeView::CanAddChildPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1403 · function

```
bool SUsdStageTreeView::CanAddChildPrim() const
```

AST · строки 1403–1434

```
1405 Если (!UsdStage)
1407   Возвращает false
1410 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1413 Если (MySelectedItems.IsEmpty())
1415   Возвращает true
1417 Иначе
1421   Если (MySelectedItems.Num() > 1)
1423     Возвращает false
1427   Если (!MySelectedItems[0]->UsdPrim.IsValid())
1429     Возвращает false
1433 Возвращает true
```

<a id="sym-407937"></a>

## SUsdStageTreeView::CanPastePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1436 · function

```
bool SUsdStageTreeView::CanPastePrim() const
```

AST · строки 1436–1454

```
1438 Если (!UsdStage)
1440   Возвращает false
1443 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1444 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1446   Если (!SelectedItem->UsdPrim || SelectedItem->UsdPrim.IsPseudoRoot())
1449     Возвращает false
1453 Возвращает UsdUtils::CanPastePrims()
```

<a id="sym-407938"></a>

## SUsdStageTreeView::DoesPrimExistOnStage

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1456 · function

```
bool SUsdStageTreeView::DoesPrimExistOnStage() const
```

AST · строки 1456–1474

```
1458 Если (!UsdStage || !UsdStage.IsEditTargetValid())
1460   Возвращает false
1463 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1465 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1467   Если (!SelectedItem->UsdPrim.IsPseudoRoot() && SelectedItem->UsdPrim.IsValid())
1469     Возвращает true
1473 Возвращает false
```

<a id="sym-407939"></a>

## SUsdStageTreeView::DoesPrimExistOnEditTarget

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1476 · function

```
bool SUsdStageTreeView::DoesPrimExistOnEditTarget() const
```

AST · строки 1476–1500

```
1478 Если (!UsdStage || !UsdStage.IsEditTargetValid())
1480   Возвращает false
1483 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1485 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1487   Если (!SelectedItem->UsdPrim || SelectedItem->UsdPrim.IsPseudoRoot())
1489     Возвращает false
1492   Объявляет — UE::FSdfPath SpecPath = UsdUtils::GetPrimSpecPathForLayer(SelectedItem->UsdPrim, UsdStage.GetEditTarget());
1493   Если (!SpecPath.IsAbsoluteRootPath() && !SpecPath.IsEmpty())
1495     Возвращает true
1499 Возвращает false
```

<a id="sym-407940"></a>

## SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1502 · function

```
bool SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack() const
```

AST · строки 1502–1518

```
1504 Перебор — for (FUsdPrimViewModelRef SelectedItem : GetSelectedItems())
1506   Если (!SelectedItem->UsdPrim || SelectedItem->UsdPrim.IsPseudoRoot())
1508     Возвращает false
1511   Если (SelectedItem->HasSpecsOnLocalLayer())
1513     Возвращает true
1517 Возвращает false
```

<a id="sym-407941"></a>

## SUsdStageTreeView::DoesPrimHaveReferenceSpecOnLocalLayerStack

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1520 · function

```
bool SUsdStageTreeView::DoesPrimHaveReferenceSpecOnLocalLayerStack() const
```

AST · строки 1520–1536

```
1522 Перебор — for (FUsdPrimViewModelRef SelectedItem : GetSelectedItems())
1524   Если (!SelectedItem->UsdPrim || SelectedItem->UsdPrim.IsPseudoRoot())
1526     Возвращает false
1529   Если (SelectedItem->HasReferencesOnLocalLayer())
1531     Возвращает true
1535 Возвращает false
```

<a id="sym-407942"></a>

## SUsdStageTreeView::DoesPrimHavePayloadSpecOnLocalLayerStack

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1538 · function

```
bool SUsdStageTreeView::DoesPrimHavePayloadSpecOnLocalLayerStack() const
```

AST · строки 1538–1554

```
1540 Перебор — for (FUsdPrimViewModelRef SelectedItem : GetSelectedItems())
1542   Если (!SelectedItem->UsdPrim || SelectedItem->UsdPrim.IsPseudoRoot())
1544     Возвращает false
1547   Если (SelectedItem->HasPayloadsOnLocalLayer())
1549     Возвращает true
1553 Возвращает false
```

<a id="sym-407943"></a>

## SUsdStageTreeView::DoSelectedPrimsHaveCollapsingPreference

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1556 · function

```
bool SUsdStageTreeView::DoSelectedPrimsHaveCollapsingPreference(UsdUtils::ECollapsingPreference TargetPreference) const
```

AST · строки 1556–1580

```
1558 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1560 Если (MySelectedItems.Num() == 0)
1562   Возвращает false
1565 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1567   Если (!SelectedItem->UsdPrim || SelectedItem->UsdPrim.IsPseudoRoot())
1569     Возвращает false
1572   Объявляет — UsdUtils::ECollapsingPreference PrimPreference = UsdUtils::GetCollapsingPreference(SelectedItem->UsdPrim);
1573   Если (PrimPreference != TargetPreference)
1575     Возвращает false
1579 Возвращает true
```

<a id="sym-407944"></a>

## SUsdStageTreeView::Tick

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1582 · function

```
void SUsdStageTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1582–1639

```
1589 Если (bNeedExpansionStateRefresh)
1591   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SUsdStageTreeView::RestoreExpansionStates)
1594   Если (RootItems.Num() > 0)
1596     Объявляет — const UE::FUsdPrim& RootPrim = RootItems[0]->UsdPrim;
1597     Если (RootPrim.IsPseudoRoot())
1599       Объявляет — const bool bShouldExpand = true;
1601       Объявляет — const bool bDefaultValue = true;
1602       Если (RootWasExpanded.Get(bDefaultValue))
1604         Вызывает SetItemExpansion(RootItems[0], bShouldExpand)
1606       Иначе
1608         Вызывает SetItemExpansion(RootItems[0], !bShouldExpand)
1613   Объявляет — TFunction<void(const FUsdPrimViewModelRef&)> SetExpansionRecursive = [&](const FUsdPrimViewModelRef& Item) { if (const UE::FUsdPrim& Prim = Item->UsdPrim) { if (ExpandedPrimPaths.Contains(Prim.GetPrimPath().GetString())) { const bool bShouldExpand = true; SetItemExpansion(Item, bShouldExpand); } } for (const FUsdPrimViewModelRef& Child : Item->Children) { SetExpansionRecursive(Child); } };
1630   Перебор — for (const FUsdPrimViewModelRef& RootItem : RootItems)
1632     Вызывает SetExpansionRecursive(RootItem)
1635   Записывает в bNeedExpansionStateRefresh значение false
1638 Вызывает SUsdTreeView<FUsdPrimViewModelRef>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-407945"></a>

## SUsdStageTreeView::Tick::__anon6254e9861102

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1614 · function

```
SUsdStageTreeView::Tick::__anon6254e9861102(const FUsdPrimViewModelRef& Item)
```

Лямбда AST · строки 1614–1628

```
1613 Захват лямбды — [&]
1615 Если (const UE::FUsdPrim& Prim = Item->UsdPrim)
1617   Если (ExpandedPrimPaths.Contains(Prim.GetPrimPath().GetString()))
1619     Объявляет — const bool bShouldExpand = true;
1620     Вызывает SetItemExpansion(Item, bShouldExpand)
1624 Перебор — for (const FUsdPrimViewModelRef& Child : Item->Children)
1626   Вызывает SetExpansionRecursive(Child)
```

<a id="sym-407946"></a>

## SUsdStageTreeView::RequestExpansionStateRestore

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1641 · function

```
void SUsdStageTreeView::RequestExpansionStateRestore()
```

Выполняет присваивание bNeedExpansionStateRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1641–1644

```
1643 Записывает в bNeedExpansionStateRefresh значение true
```

<a id="sym-407947"></a>

## SUsdStageTreeView::OnToggleAllPayloads

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1646 · function

```
void SUsdStageTreeView::OnToggleAllPayloads(EPayloadsTrigger PayloadsTrigger)
```

AST · строки 1646–1713

```
1648 Если (!UsdStage)
1650   Завершает вызов без значения
1653 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1658 Объявляет — TSet<UE::FSdfPath> PrimsToLoad;
1659 Объявляет — TSet<UE::FSdfPath> PrimsToUnload;
1661 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1663   Если (SelectedItem->UsdPrim)
1665     Объявляет — TFunction<void(FUsdPrimViewModelRef)> RecursiveTogglePayloads;
1666     Записывает в RecursiveTogglePayloads значение [&RecursiveTogglePayloads, PayloadsTrigger, &PrimsToLoad, &PrimsToUnload](FUsdPrimViewModelRef InSelectedItem ) -> void { UE::FUsdPrim& UsdPrim = InSelectedItem->UsdPrim; if (UsdPrim.HasAuthoredPayloads()) { bool bPrimIsLoaded = UsdPrim.IsLoaded(); if (PayloadsTrigger == EPayloadsTrigger::Toggle) { if (bPrimIsLoaded) { PrimsToUnload.Add(UsdPrim.GetPrimPath()); } else { PrimsToLoad.Add(UsdPrim.GetPrimPath()); } } else if (PayloadsTrigger == EPayloadsTrigger::Load && !bPrimIsLoaded) { PrimsToLoad.Add(UsdPrim.GetPrimPath()); } else if (PayloadsTrigger == EPayloadsTrigger::Unload && bPrimIsLoaded) { PrimsToUnload.Add(UsdPrim.GetPrimPath()); } } else { for (FUsdPrimViewModelRef Child : InSelectedItem->UpdateChildren()) { RecursiveTogglePayloads(Child); } } }
1704     Вызывает RecursiveTogglePayloads(SelectedItem)
1708 Если (PrimsToLoad.Num() + PrimsToUnload.Num() > 0)
1710   Объявляет — UE::FSdfChangeBlock GroupNotices;
1711   Вызывает UsdStage.LoadAndUnload(PrimsToLoad, PrimsToUnload)
```

<a id="sym-407948"></a>

## SUsdStageTreeView::OnToggleAllPayloads::__anon6254e9861202

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1668 · function

```
void SUsdStageTreeView::OnToggleAllPayloads::__anon6254e9861202(FUsdPrimViewModelRef InSelectedItem )
```

Лямбда AST · строки 1668–1702

```
1666 Захват лямбды — [&RecursiveTogglePayloads, PayloadsTrigger, &PrimsToLoad, &PrimsToUnload]
1669 Объявляет — UE::FUsdPrim& UsdPrim = InSelectedItem->UsdPrim;
1671 Если (UsdPrim.HasAuthoredPayloads())
1673   Объявляет — bool bPrimIsLoaded = UsdPrim.IsLoaded();
1675   Если (PayloadsTrigger == EPayloadsTrigger::Toggle)
1677     Если (bPrimIsLoaded)
1679       Вызывает PrimsToUnload.Add(UsdPrim.GetPrimPath())
1681     Иначе
1683       Вызывает PrimsToLoad.Add(UsdPrim.GetPrimPath())
1686   Иначе
1686     Если (PayloadsTrigger == EPayloadsTrigger::Load && !bPrimIsLoaded)
1688       Вызывает PrimsToLoad.Add(UsdPrim.GetPrimPath())
1690     Иначе
1690       Если (PayloadsTrigger == EPayloadsTrigger::Unload && bPrimIsLoaded)
1692         Вызывает PrimsToUnload.Add(UsdPrim.GetPrimPath())
1695 Иначе
1697   Перебор — for (FUsdPrimViewModelRef Child : InSelectedItem->UpdateChildren())
1699     Вызывает RecursiveTogglePayloads(Child)
```

<a id="sym-407949"></a>

## SUsdStageTreeView::FillDuplicateSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1715 · function

```
void SUsdStageTreeView::FillDuplicateSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1715–1766

```
1717 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateFlattened_Text", "Flatten composed prim"), LOCTEXT("DuplicateFlattened_ToolTip", "Generate a flattened duplicate of the composed prim onto the current edit target"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnDuplicatePrim, EUsdDuplicateType::FlattenComposedPrim), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnStage) ), NAME_None, EUserInterfaceActionType::Button )
1729 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateSingle_Text", "Single layer specs"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimExistOnEditTarget() ? LOCTEXT("DuplicateSingleValid_ToolTip", "Duplicate the prim's specs on the current edit target only") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack; } )), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnDuplicatePrim, EUsdDuplicateType::SingleLayerSpecs), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnEditTarget) ), NAME_None, EUserInterfaceActionType::Button )
1748 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateAllLocal_Text", "All local layer specs"), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda( [this]() { return DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("DuplicateAllLocalValid_ToolTip", "Duplicate each of the prim's specs across the entire stage") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack; } )), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnDuplicatePrim, EUsdDuplicateType::AllLocalLayerSpecs), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimHaveSpecOnLocalLayerStack) ), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-407950"></a>

## SUsdStageTreeView::FillDuplicateSubmenu::__anon6254e9861302

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1733 · function

```
SUsdStageTreeView::FillDuplicateSubmenu::__anon6254e9861302()
```

Лямбда AST · строки 1733–1737

```
1732 Захват лямбды — [this]
1734 Возвращает DoesPrimExistOnEditTarget() ? LOCTEXT("DuplicateSingleValid_ToolTip", "Duplicate the prim's specs on the current edit target only") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack
```

<a id="sym-407951"></a>

## SUsdStageTreeView::FillDuplicateSubmenu::__anon6254e9861402

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1752 · function

```
SUsdStageTreeView::FillDuplicateSubmenu::__anon6254e9861402()
```

Лямбда AST · строки 1752–1756

```
1751 Захват лямбды — [this]
1753 Возвращает DoesPrimHaveSpecOnLocalLayerStack() ? LOCTEXT("DuplicateAllLocalValid_ToolTip", "Duplicate each of the prim's specs across the entire stage") : UE::USDStageTreeView::Private::NoSpecOnLocalLayerStack
```

<a id="sym-407952"></a>

## SUsdStageTreeView::FillCollapsingSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1768 · function

```
void SUsdStageTreeView::FillCollapsingSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1768–1811

```
1770 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AllowCollapse", "Allow collapsing"), LOCTEXT("AllowCollapse_ToolTip", "Allow this prim to be collapsed and to try collapsing its subtree, regardless of its kind"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnSetCollapsingPreference, UsdUtils::ECollapsingPreference::Allow), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnStage), FIsActionChecked::CreateSP(this, &SUsdStageTreeView::DoSelectedPrimsHaveCollapsingPreference, UsdUtils::ECollapsingPreference::Allow) ), NAME_None, EUserInterfaceActionType::RadioButton )
1783 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseOnKind", "Default"), LOCTEXT( "CollapseOnKind_ToolTip", "When 'Use prim kinds for collapsing' is enabled, prims are collapsed according to their kind (default). When disabled, prims won't be collapsed by default." ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnSetCollapsingPreference, UsdUtils::ECollapsingPreference::Default), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnStage), FIsActionChecked::CreateSP(this, &SUsdStageTreeView::DoSelectedPrimsHaveCollapsingPreference, UsdUtils::ECollapsingPreference::Default) ), NAME_None, EUserInterfaceActionType::RadioButton )
1799 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NeverCollapse", "Never collapse"), LOCTEXT("NeverCollapse_ToolTip", "Never collapse this prim, regardless of its kind"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnSetCollapsingPreference, UsdUtils::ECollapsingPreference::Never), FCanExecuteAction::CreateSP(this, &SUsdStageTreeView::DoesPrimExistOnStage), FIsActionChecked::CreateSP(this, &SUsdStageTreeView::DoSelectedPrimsHaveCollapsingPreference, UsdUtils::ECollapsingPreference::Never) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-407953"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1813 · function

```
void SUsdStageTreeView::FillAddSchemaSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1813–1982

```
1815 Объявляет — const UUsdProjectSettings* ProjectSettings = GetDefault<UUsdProjectSettings>();
1816 Если (!ProjectSettings)
1818   Завершает вызов без значения
1821 Объявляет — static TArray<TSharedPtr<FString>> DefaultSchemas = { MakeShared<FString>(UsdToUnreal::ConvertToken(UnrealIdentifiers::ControlRigAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(UnrealIdentifiers::GroomAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(UnrealIdentifiers::GroomBindingAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(UnrealIdentifiers::LiveLinkAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(pxr::UsdShadeTokens->MaterialBindingAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(pxr::UsdPhysicsTokens->PhysicsCollisionAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(pxr::UsdPhysicsTokens->PhysicsMeshCollisionAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(UnrealIdentifiers::SparseVolumeTextureAPI)), MakeShared<FString>(UsdToUnreal::ConvertToken(pxr::UsdSkelTokens->SkelBindingAPI)), };
1833 Объявляет — static TArray<TSharedPtr<FString>> AllowedKnownSchemas;
1834 Вызывает AllowedKnownSchemas.Reset(DefaultSchemas.Num() + ProjectSettings->AdditionalCustomSchemaNames.Num())
1836 Объявляет — static TSet<FString> SeenSchemas;
1837 Вызывает SeenSchemas.Reset()
1838 Вызывает SeenSchemas.Reserve(AllowedKnownSchemas.Num())
1841 Перебор — for (const TSharedPtr<FString>& KnownSchema : DefaultSchemas)
1843   Вызывает SeenSchemas.Add(*KnownSchema)
1846   Если (CanApplySchema(**KnownSchema))
1848     Вызывает AllowedKnownSchemas.Add(KnownSchema)
1853 Перебор — for (const FString& CustomSchema : ProjectSettings->AdditionalCustomSchemaNames)
1855   Если (SeenSchemas.Contains(CustomSchema))
1857     Переходит к следующей итерации — continue;
1859   Вызывает SeenSchemas.Add(*CustomSchema)
1862   Если (CanApplySchema(*CustomSchema))
1864     Вызывает AllowedKnownSchemas.Add(MakeShared<FString>(CustomSchema))
1869 Вызывает AllowedKnownSchemas.Sort( [](const TSharedPtr<FString>& LHS, const TSharedPtr<FString>& RHS) { return *LHS < *RHS; } )
1876 Объявляет — static TSharedPtr<FString> CurrentKnownSchema = nullptr;
1877 Если (AllowedKnownSchemas.Num() > 0)
1879   Если (!CurrentKnownSchema || !CanApplySchema(**CurrentKnownSchema))
1881     Записывает в CurrentKnownSchema значение AllowedKnownSchemas[0]
1884 Иначе
1886   Записывает в CurrentKnownSchema значение nullptr
1889 Объявляет — static FText ManuallyInputText;
1891 Объявляет — static TFunction<FText()> GetCurrentSchemaNameText = []() -> FText { return !ManuallyInputText.IsEmpty() ? ManuallyInputText : CurrentKnownSchema ? FText::FromString(*CurrentKnownSchema) : FText::GetEmpty(); };
1897 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(8.0f, 0.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&AllowedKnownSchemas) .OnGenerateWidget_Lambda([&](TSharedPtr<FString> Option) { TSharedPtr<SWidget> Widget = SNullWidget::NullWidget; if (Option) { Widget = SNew(STextBlock) .Text(FText::FromString(*Option)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); } return Widget.ToSharedRef(); }) .OnSelectionChanged_Lambda([](TSharedPtr<FString> ChosenOption, ESelectInfo::Type SelectInfo) { CurrentKnownSchema = ChosenOption; ManuallyInputText = FText::GetEmpty(); }) [ SNew(SEditableTextBox) .Text_Lambda([]() -> FText { return GetCurrentSchemaNameText(); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .OnTextChanged_Lambda([](const FText& NewText) { ManuallyInputText = NewText; }) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(8.0f, 0.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("AddSchemaButtonText", "Add")) .ToolTipText(LOCTEXT("AddSchemaButtonToolTip", "Adds the currently selected schema to the prim")) .IsEnabled_Lambda([this]()->bool { FName SelectedSchema = *GetCurrentSchemaNameText().ToString(); return CanApplySchema(SelectedSchema); }) .OnClicked_Lambda([this]() -> FReply { FText SelectedSchemaText = GetCurrentSchemaNameText(); FString SelectedSchemaString = SelectedSchemaText.ToString(); FName SelectedSchemaName = *SelectedSchemaString; if (CanApplySchema(SelectedSchemaName)) { OnApplySchema(SelectedSchemaName); } if (!SeenSchemas.Contains(SelectedSchemaString)) { UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>(); if (ProjectSettings) { ProjectSettings->AdditionalCustomSchemaNames.AddUnique(SelectedSchemaText.ToString()); ProjectSettings->SaveConfig(); } } return FReply::Handled(); }) .ButtonStyle(&FAppStyle::Get(), "PrimaryButton") ];
1980 Объявляет — const bool bNoIndent = true;
1981 Вызывает MenuBuilder.AddWidget(Box, FText::GetEmpty(), bNoIndent)
```

<a id="sym-407954"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861502

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1871 · function

```
SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861502(const TSharedPtr<FString>& LHS, const TSharedPtr<FString>& RHS)
```

Лямбда AST · строки 1871–1873

```
1870 Захват лямбды — []
1872 Возвращает *LHS < *RHS
```

<a id="sym-407955"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861602

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1892 · function

```
FText SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861602()
```

Лямбда AST · строки 1892–1894

```
1891 Захват лямбды — []
1893 Возвращает !ManuallyInputText.IsEmpty() ? ManuallyInputText : CurrentKnownSchema ? FText::FromString(*CurrentKnownSchema) : FText::GetEmpty()
```

<a id="sym-407956"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861702

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1909 · function

```
SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861702(TSharedPtr<FString> Option)
```

Лямбда AST · строки 1909–1919

```
1908 Захват лямбды — [&]
1910 Объявляет — TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
1911 Если (Option)
1913   Записывает в Widget значение SNew(STextBlock) .Text(FText::FromString(*Option)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
1918 Возвращает Widget.ToSharedRef()
```

<a id="sym-407957"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861802

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1921 · function

```
SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861802(TSharedPtr<FString> ChosenOption, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 1921–1924

```
1920 Захват лямбды — []
1922 Записывает в CurrentKnownSchema значение ChosenOption
1923 Записывает в ManuallyInputText значение FText::GetEmpty()
```

<a id="sym-407958"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861902

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1928 · function

```
FText SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861902()
```

Лямбда AST · строки 1928–1930

```
1927 Захват лямбды — []
1929 Возвращает GetCurrentSchemaNameText()
```

<a id="sym-407959"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861a02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1933 · function

```
SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861a02(const FText& NewText)
```

Лямбда AST · строки 1933–1935

```
1932 Захват лямбды — []
1934 Записывает в ManuallyInputText значение NewText
```

<a id="sym-407960"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861b02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1949 · function

```
bool SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861b02()
```

Лямбда AST · строки 1949–1952

```
1948 Захват лямбды — [this]
1950 Объявляет — FName SelectedSchema = *GetCurrentSchemaNameText().ToString();
1951 Возвращает CanApplySchema(SelectedSchema)
```

<a id="sym-407961"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861c02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1954 · function

```
FReply SUsdStageTreeView::FillAddSchemaSubmenu::__anon6254e9861c02()
```

Лямбда AST · строки 1954–1975

```
1953 Захват лямбды — [this]
1955 Объявляет — FText SelectedSchemaText = GetCurrentSchemaNameText();
1956 Объявляет — FString SelectedSchemaString = SelectedSchemaText.ToString();
1957 Объявляет — FName SelectedSchemaName = *SelectedSchemaString;
1959 Если (CanApplySchema(SelectedSchemaName))
1961   Вызывает OnApplySchema(SelectedSchemaName)
1964 Если (!SeenSchemas.Contains(SelectedSchemaString))
1966   Объявляет — UUsdProjectSettings* ProjectSettings = GetMutableDefault<UUsdProjectSettings>();
1967   Если (ProjectSettings)
1969     Вызывает ProjectSettings->AdditionalCustomSchemaNames.AddUnique(SelectedSchemaText.ToString())
1970     Вызывает ProjectSettings->SaveConfig()
1974 Возвращает FReply::Handled()
```

<a id="sym-407962"></a>

## SUsdStageTreeView::FillRemoveSchemaSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 1984 · function

```
void SUsdStageTreeView::FillRemoveSchemaSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1984–2016

```
1986 Объявляет — TSet<FString> RemovableSchemas;
1987 Объявляет — TArray<FUsdPrimViewModelRef> MySelectedItems = GetSelectedItems();
1988 Перебор — for (FUsdPrimViewModelRef SelectedItem : MySelectedItems)
1990   Объявляет — TArray<FName> Schemas = SelectedItem->UsdPrim.GetAppliedSchemas();
1991   Перебор — for (const FName& Schema : Schemas)
1993     Вызывает RemovableSchemas.Add(Schema.ToString())
1997 Объявляет — TArray<FString> SortedRemovableSchemas = RemovableSchemas.Array();
1998 Вызывает SortedRemovableSchemas.Sort()
2000 Перебор — for (const FString& Schema : SortedRemovableSchemas)
2002   Если (!SUsdStageTreeView::CanRemoveSchema(*Schema))
2004     Переходит к следующей итерации — continue;
2007   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Schema), FText::Format(LOCTEXT("RemoveSchemaToolTip", "Remove schema '{0}'"), FText::FromString(Schema)), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SUsdStageTreeView::OnRemoveSchema, FName(*Schema))), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-407963"></a>

## SUsdStageTreeView::OnKeyDown

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 2018 · function

```
FReply SUsdStageTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2018–2026

```
2020 Если (UICommandList->ProcessCommandBindings(InKeyEvent))
2022   Возвращает FReply::Handled()
2025 Возвращает SUsdTreeView::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-407964"></a>

## SUsdStageTreeView::ScrollItemIntoView

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 2028 · function

```
void SUsdStageTreeView::ScrollItemIntoView(FUsdPrimViewModelRef TreeItem)
```

AST · строки 2028–2038

```
2030 Объявляет — FUsdPrimViewModel* Parent = TreeItem->ParentItem;
2031 Цикл с условием — while (Parent)
2033   Вызывает SetItemExpansion(StaticCastSharedRef<FUsdPrimViewModel>(Parent->AsShared()), true)
2034   Записывает в Parent значение Parent->ParentItem
2037 Вызывает RequestScrollIntoView(TreeItem)
```

<a id="sym-407965"></a>

## SUsdStageTreeView::OnTreeItemScrolledIntoView

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 2040 · function

```
void SUsdStageTreeView::OnTreeItemScrolledIntoView(FUsdPrimViewModelRef TreeItem,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 2040–2047

```
2042 Если (TreeItem == PendingRenameItem.Pin())
2044   Записывает в PendingRenameItem значение nullptr
2045   Вызывает TreeItem->RenameRequestEvent.ExecuteIfBound()
```

<a id="sym-407966"></a>

## SUsdStageTreeView::OnPrimNameCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 2049 · function

```
void SUsdStageTreeView::OnPrimNameCommitted(const FUsdPrimViewModelRef & ViewModel,const FText & InPrimName)
```

AST · строки 2049–2152

```
2052 Объявляет — const bool bRenamingExistingPrim = ViewModel->bIsRenamingExistingPrim;
2053 Записывает в ViewModel->bIsRenamingExistingPrim значение false
2056 Объявляет — TFunction<void()> CancelInput = [&ViewModel, this]() { if (!ViewModel->UsdPrim) { if (FUsdPrimViewModel* Parent = ViewModel->ParentItem) { ViewModel->ParentItem->Children.Remove(ViewModel); } else { RootItems.Remove(ViewModel); } RequestTreeRefresh(); } };
2073 Если (InPrimName.IsEmptyOrWhitespace())
2075   Вызывает CancelInput()
2076   Завершает вызов без значения
2079 Если (bRenamingExistingPrim)
2081   Если (UsdUtils::NotifyIfInstanceProxy(ViewModel->UsdPrim))
2083     Вызывает CancelInput()
2084     Завершает вызов без значения
2087   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenamePrimTransaction", "Rename a prim"));
2090   Объявляет — FString OldPath = ViewModel->UsdPrim.GetPrimPath().GetString();
2093   Объявляет — FString NewNameStr = InPrimName.ToString();
2102   Объявляет — FString NewPath = FString::Printf(TEXT("%s/%s"), *FPaths::GetPath(OldPath), *NewNameStr);
2103   Объявляет — UsdUtils::FCaseSensitiveStringSet EntriesToAdd;
2104   Цикл — for (UsdUtils::FCaseSensitiveStringSet::TIterator It{ExpandedPrimPaths}; It; ++It)
2107     Объявляет — TStringView SomePrimPath = *It;
2108     Если (SomePrimPath.StartsWith(OldPath))
2111       Вызывает SomePrimPath.RemovePrefix(OldPath.Len())
2114       Вызывает EntriesToAdd.Add(NewPath + FString{SomePrimPath})
2117   Вызывает ExpandedPrimPaths.Append(EntriesToAdd)
2120   Вызывает UsdUtils::RenamePrim(ViewModel->UsdPrim, *NewNameStr)
2122 Иначе
2124   Если (FUsdPrimViewModel* ParentModel = ViewModel->ParentItem)
2126     Если (UsdUtils::NotifyIfInstanceProxy(ParentModel->UsdPrim))
2128       Вызывает CancelInput()
2129       Завершает вызов без значения
2133   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPrimTransaction", "Add a new prim"));
2135   Вызывает ViewModel->DefinePrim(*InPrimName.ToString())
2137   Объявляет — const bool bResync = true;
2140   Если (ViewModel->ParentItem)
2142     Вызывает ViewModel->ParentItem->Children.Remove(ViewModel)
2144     Вызывает RefreshPrim(ViewModel->ParentItem->UsdPrim.GetPrimPath().GetString(), bResync)
2147   Иначе
2149     Вызывает RefreshPrim(ViewModel->UsdPrim.GetPrimPath().GetString(), bResync)
```

<a id="sym-407967"></a>

## SUsdStageTreeView::OnPrimNameCommitted::__anon6254e9861d02

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 2057 · function

```
SUsdStageTreeView::OnPrimNameCommitted::__anon6254e9861d02()
```

Лямбда AST · строки 2057–2071

```
2056 Захват лямбды — [&ViewModel, this]
2058 Если (!ViewModel->UsdPrim)
2060   Если (FUsdPrimViewModel* Parent = ViewModel->ParentItem)
2062     Вызывает ViewModel->ParentItem->Children.Remove(ViewModel)
2064   Иначе
2066     Вызывает RootItems.Remove(ViewModel)
2069   Вызывает RequestTreeRefresh()
```

<a id="sym-407968"></a>

## SUsdStageTreeView::OnPrimNameUpdated

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.cpp, строка 2154 · function

```
void SUsdStageTreeView::OnPrimNameUpdated(const FUsdPrimViewModelRef & TreeItem,const FText & InPrimName,FText & ErrorMessage)
```

AST · строки 2154–2188

```
2156 Объявляет — FString NameStr = InPrimName.ToString();
2157 Вызывает IUsdPrim::IsValidPrimName(NameStr, ErrorMessage)
2158 Если (!ErrorMessage.IsEmpty())
2160   Завершает вызов без значения
2164 Объявляет — const UE::FUsdStageWeak& Stage = TreeItem->UsdStage;
2165 Если (!Stage)
2167   Завершает вызов без значения
2170 Объявляет — UE::FSdfPath ParentPrimPath;
2171 Если (TreeItem->ParentItem)
2173   Записывает в ParentPrimPath значение TreeItem->ParentItem->UsdPrim.GetPrimPath()
2175 Иначе
2177   Записывает в ParentPrimPath значение UE::FSdfPath::AbsoluteRootPath()
2180 Объявляет — UE::FSdfPath NewPrimPath = ParentPrimPath.AppendChild(*NameStr);
2181 Объявляет — const UE::FUsdPrim& Prim = Stage.GetPrimAtPath(NewPrimPath);
2182 Если (Prim && Prim != TreeItem->UsdPrim)
2184   Записывает в ErrorMessage значение LOCTEXT("DuplicatePrimName", "A Prim with this name already exists!")
2185   Завершает вызов без значения
```

<a id="sym-407969"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPrimSelectionChanged,const TArray<FString> &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPrimSelectionChanged,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-407970"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAddPrim,FString)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddPrim,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-407971"></a>

## SUsdStageTreeView::SLATE_BEGIN_ARGS

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 31 · function

```
SUsdStageTreeView::SLATE_BEGIN_ARGS(SUsdStageTreeView)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-407972"></a>

## SUsdStageTreeView::SLATE_EVENT

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 34 · prototype

```
SUsdStageTreeView::SLATE_EVENT(FOnPrimSelectionChanged,OnPrimSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-407973"></a>

## SUsdStageTreeView::Refresh

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 40 · prototype

```
void SUsdStageTreeView::Refresh(const UE::FUsdStageWeak & NewStage)
```

[Разбор связанной реализации](symbols-0408.md#sym-407900)

<a id="sym-407974"></a>

## SUsdStageTreeView::RefreshPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 41 · prototype

```
void SUsdStageTreeView::RefreshPrim(const FString & PrimPath,bool bResync)
```

[Разбор связанной реализации](symbols-0408.md#sym-407901)

<a id="sym-407975"></a>

## SUsdStageTreeView::GetItemFromPrimPath

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 43 · prototype

```
FUsdPrimViewModelPtr SUsdStageTreeView::GetItemFromPrimPath(const FString & PrimPath)
```

[Разбор связанной реализации](symbols-0408.md#sym-407902)

<a id="sym-407976"></a>

## SUsdStageTreeView::SetSelectedPrimPaths

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 45 · prototype

```
void SUsdStageTreeView::SetSelectedPrimPaths(const TArray<FString> & PrimPaths)
```

[Разбор связанной реализации](symbols-0408.md#sym-407905)

<a id="sym-407977"></a>

## SUsdStageTreeView::SetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 46 · prototype

```
void SUsdStageTreeView::SetSelectedPrims(const TArray<UE::FUsdPrim> & Prims)
```

[Разбор связанной реализации](symbols-0408.md#sym-407906)

<a id="sym-407978"></a>

## SUsdStageTreeView::GetSelectedPrimPaths

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 47 · prototype

```
TArray<FString> SUsdStageTreeView::GetSelectedPrimPaths()
```

[Разбор связанной реализации](symbols-0408.md#sym-407907)

<a id="sym-407979"></a>

## SUsdStageTreeView::GetSelectedPrims

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 48 · prototype

```
TArray<UE::FUsdPrim> SUsdStageTreeView::GetSelectedPrims()
```

[Разбор связанной реализации](symbols-0408.md#sym-407908)

<a id="sym-407980"></a>

## SUsdStageTreeView::OnGenerateRow

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 51 · prototype

```
TSharedRef<ITableRow> SUsdStageTreeView::OnGenerateRow(FUsdPrimViewModelRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0408.md#sym-407898)

<a id="sym-407981"></a>

## SUsdStageTreeView::OnGetChildren

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 52 · prototype

```
void SUsdStageTreeView::OnGetChildren(FUsdPrimViewModelRef InParent,TArray<FUsdPrimViewModelRef> & OutChildren) const
```

[Разбор связанной реализации](symbols-0408.md#sym-407899)

<a id="sym-407982"></a>

## SUsdStageTreeView::SupportsKeyboardFocus

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 55 · function

```
bool SUsdStageTreeView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-407983"></a>

## SUsdStageTreeView::OnKeyDown

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 59 · prototype

```
FReply SUsdStageTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0408.md#sym-407963)

<a id="sym-407984"></a>

## SUsdStageTreeView::ScrollItemIntoView

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 61 · prototype

```
void SUsdStageTreeView::ScrollItemIntoView(FUsdPrimViewModelRef TreeItem)
```

[Разбор связанной реализации](symbols-0408.md#sym-407964)

<a id="sym-407985"></a>

## SUsdStageTreeView::OnTreeItemScrolledIntoView

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 62 · prototype

```
void SUsdStageTreeView::OnTreeItemScrolledIntoView(FUsdPrimViewModelRef TreeItem,const TSharedPtr<ITableRow> & Widget)
```

[Разбор связанной реализации](symbols-0408.md#sym-407965)

<a id="sym-407986"></a>

## SUsdStageTreeView::OnPrimNameCommitted

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 64 · prototype

```
void SUsdStageTreeView::OnPrimNameCommitted(const FUsdPrimViewModelRef & TreeItem,const FText & InPrimName)
```

[Разбор связанной реализации](symbols-0408.md#sym-407966)

<a id="sym-407987"></a>

## SUsdStageTreeView::OnPrimNameUpdated

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 65 · prototype

```
void SUsdStageTreeView::OnPrimNameUpdated(const FUsdPrimViewModelRef & TreeItem,const FText & InPrimName,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0408.md#sym-407968)

<a id="sym-407988"></a>

## SUsdStageTreeView::SetupColumns

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 67 · prototype

```
void SUsdStageTreeView::SetupColumns()
```

[Разбор связанной реализации](symbols-0408.md#sym-407909)

<a id="sym-407989"></a>

## SUsdStageTreeView::ConstructPrimContextMenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 68 · prototype

```
TSharedPtr<SWidget> SUsdStageTreeView::ConstructPrimContextMenu()
```

[Разбор связанной реализации](symbols-0408.md#sym-407910)

<a id="sym-407990"></a>

## SUsdStageTreeView::OnToggleAllPayloads

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 70 · prototype

```
void SUsdStageTreeView::OnToggleAllPayloads(EPayloadsTrigger PayloadsTrigger)
```

[Разбор связанной реализации](symbols-0408.md#sym-407947)

<a id="sym-407991"></a>

## SUsdStageTreeView::FillDuplicateSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 72 · prototype

```
void SUsdStageTreeView::FillDuplicateSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407949)

<a id="sym-407992"></a>

## SUsdStageTreeView::FillCollapsingSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 73 · prototype

```
void SUsdStageTreeView::FillCollapsingSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407952)

<a id="sym-407993"></a>

## SUsdStageTreeView::FillAddSchemaSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 74 · prototype

```
void SUsdStageTreeView::FillAddSchemaSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407953)

<a id="sym-407994"></a>

## SUsdStageTreeView::FillRemoveSchemaSubmenu

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 75 · prototype

```
void SUsdStageTreeView::FillRemoveSchemaSubmenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0408.md#sym-407962)

<a id="sym-407995"></a>

## SUsdStageTreeView::OnAddChildPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 77 · prototype

```
void SUsdStageTreeView::OnAddChildPrim()
```

[Разбор связанной реализации](symbols-0408.md#sym-407920)

<a id="sym-407996"></a>

## SUsdStageTreeView::OnCutPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 78 · prototype

```
void SUsdStageTreeView::OnCutPrim()
```

[Разбор связанной реализации](symbols-0408.md#sym-407921)

<a id="sym-407997"></a>

## SUsdStageTreeView::OnCopyPrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 79 · prototype

```
void SUsdStageTreeView::OnCopyPrim()
```

[Разбор связанной реализации](symbols-0408.md#sym-407922)

<a id="sym-407998"></a>

## SUsdStageTreeView::OnPastePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 80 · prototype

```
void SUsdStageTreeView::OnPastePrim()
```

[Разбор связанной реализации](symbols-0408.md#sym-407923)

<a id="sym-407999"></a>

## SUsdStageTreeView::OnDuplicatePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 81 · prototype

```
void SUsdStageTreeView::OnDuplicatePrim(EUsdDuplicateType DuplicateType)
```

[Разбор связанной реализации](symbols-0408.md#sym-407924)

<a id="sym-408000"></a>

## SUsdStageTreeView::OnDeletePrim

Plugins/Importers/USDImporter/Source/USDStageEditor/Private/SUSDStageTreeView.h, строка 82 · prototype

```
void SUsdStageTreeView::OnDeletePrim()
```

[Разбор связанной реализации](symbols-0408.md#sym-407925)

