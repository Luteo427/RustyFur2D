# Записи 1180001–1181000

[По модулям](README.md) · [Предыдущий том](symbols-1180.md) · [Следующий том](symbols-1182.md)

<a id="sym-1180001"></a>

## Audio::FMixerDevice::ClearMasterSubmixEffects

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2185 · function

```
void Audio::FMixerDevice::ClearMasterSubmixEffects()
```

Передаёт управление ClearMainSubmixEffects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2185–2188

```
2187 Вызывает ClearMainSubmixEffects()
```

<a id="sym-1180002"></a>

## Audio::FMixerDevice::ClearMainSubmixEffects

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2190 · function

```
void Audio::FMixerDevice::ClearMainSubmixEffects()
```

AST · строки 2190–2196

```
2192 Вызывает AudioRenderThreadCommand([this]() { RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]->ClearSoundEffectSubmixes(); })
```

<a id="sym-1180003"></a>

## Audio::FMixerDevice::ClearMainSubmixEffects::__anonf81f1fe01d02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2193 · function

```
Audio::FMixerDevice::ClearMainSubmixEffects::__anonf81f1fe01d02()
```

Лямбда AST · строки 2193–2195

```
2192 Захват лямбды — [this]
2194 Вызывает RequiredSubmixInstances[(int32)ERequiredSubmixes::Main]->ClearSoundEffectSubmixes()
```

<a id="sym-1180004"></a>

## Audio::FMixerDevice::AddSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2198 · function

```
int32 Audio::FMixerDevice::AddSubmixEffect(USoundSubmix * InSoundSubmix,FSoundEffectSubmixPtr SoundEffect)
```

AST · строки 2198–2217

```
2200 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2201 Если (MixerSubmixPtr.IsValid())
2203   Объявляет — int32 NumEffects = MixerSubmixPtr->GetNumEffects();
2205   Вызывает AudioRenderThreadCommand([this, MixerSubmixPtr, SoundEffect]() { MixerSubmixPtr->AddSoundEffectSubmix(SoundEffect); })
2210   Возвращает ++NumEffects
2212 Иначе
2214   Вызывает UE_LOGF(LogAudio, Warning, "Submix instance %ls not found.", *InSoundSubmix->GetName())
2216 Возвращает 0
```

<a id="sym-1180005"></a>

## Audio::FMixerDevice::AddSubmixEffect::__anonf81f1fe01e02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2206 · function

```
Audio::FMixerDevice::AddSubmixEffect::__anonf81f1fe01e02()
```

Лямбда AST · строки 2206–2208

```
2205 Захват лямбды — [this, MixerSubmixPtr, SoundEffect]
2207 Вызывает MixerSubmixPtr->AddSoundEffectSubmix(SoundEffect)
```

<a id="sym-1180006"></a>

## Audio::FMixerDevice::RemoveSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2219 · function

```
void Audio::FMixerDevice::RemoveSubmixEffect(USoundSubmix * InSoundSubmix,uint32 SubmixEffectId)
```

AST · строки 2219–2229

```
2221 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2222 Если (MixerSubmixPtr.IsValid())
2224   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, SubmixEffectId]() { MixerSubmixPtr->RemoveSoundEffectSubmix(SubmixEffectId); })
```

<a id="sym-1180007"></a>

## Audio::FMixerDevice::RemoveSubmixEffect::__anonf81f1fe01f02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2225 · function

```
Audio::FMixerDevice::RemoveSubmixEffect::__anonf81f1fe01f02()
```

Лямбда AST · строки 2225–2227

```
2224 Захват лямбды — [MixerSubmixPtr, SubmixEffectId]
2226 Вызывает MixerSubmixPtr->RemoveSoundEffectSubmix(SubmixEffectId)
```

<a id="sym-1180008"></a>

## Audio::FMixerDevice::RemoveSubmixEffectAtIndex

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2231 · function

```
void Audio::FMixerDevice::RemoveSubmixEffectAtIndex(USoundSubmix * InSoundSubmix,int32 SubmixChainIndex)
```

AST · строки 2231–2241

```
2233 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2234 Если (MixerSubmixPtr.IsValid())
2236   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, SubmixChainIndex]() { MixerSubmixPtr->RemoveSoundEffectSubmixAtIndex(SubmixChainIndex); })
```

<a id="sym-1180009"></a>

## Audio::FMixerDevice::RemoveSubmixEffectAtIndex::__anonf81f1fe02002

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2237 · function

```
Audio::FMixerDevice::RemoveSubmixEffectAtIndex::__anonf81f1fe02002()
```

Лямбда AST · строки 2237–2239

```
2236 Захват лямбды — [MixerSubmixPtr, SubmixChainIndex]
2238 Вызывает MixerSubmixPtr->RemoveSoundEffectSubmixAtIndex(SubmixChainIndex)
```

<a id="sym-1180010"></a>

## Audio::FMixerDevice::ReplaceSoundEffectSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2243 · function

```
void Audio::FMixerDevice::ReplaceSoundEffectSubmix(USoundSubmix * InSoundSubmix,int32 InSubmixChainIndex,FSoundEffectSubmixPtr SoundEffect)
```

AST · строки 2243–2253

```
2245 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2246 Если (MixerSubmixPtr.IsValid())
2248   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InSubmixChainIndex, SoundEffect]() { MixerSubmixPtr->ReplaceSoundEffectSubmix(InSubmixChainIndex, SoundEffect); })
```

<a id="sym-1180011"></a>

## Audio::FMixerDevice::ReplaceSoundEffectSubmix::__anonf81f1fe02102

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2249 · function

```
Audio::FMixerDevice::ReplaceSoundEffectSubmix::__anonf81f1fe02102()
```

Лямбда AST · строки 2249–2251

```
2248 Захват лямбды — [MixerSubmixPtr, InSubmixChainIndex, SoundEffect]
2250 Вызывает MixerSubmixPtr->ReplaceSoundEffectSubmix(InSubmixChainIndex, SoundEffect)
```

<a id="sym-1180012"></a>

## Audio::FMixerDevice::ClearSubmixEffects

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2255 · function

```
void Audio::FMixerDevice::ClearSubmixEffects(USoundSubmix * InSoundSubmix)
```

AST · строки 2255–2265

```
2257 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2258 Если (MixerSubmixPtr.IsValid())
2260   Вызывает AudioRenderThreadCommand([MixerSubmixPtr]() { MixerSubmixPtr->ClearSoundEffectSubmixes(); })
```

<a id="sym-1180013"></a>

## Audio::FMixerDevice::ClearSubmixEffects::__anonf81f1fe02202

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2261 · function

```
Audio::FMixerDevice::ClearSubmixEffects::__anonf81f1fe02202()
```

Лямбда AST · строки 2261–2263

```
2260 Захват лямбды — [MixerSubmixPtr]
2262 Вызывает MixerSubmixPtr->ClearSoundEffectSubmixes()
```

<a id="sym-1180014"></a>

## Audio::FMixerDevice::SetSubmixEffectChainOverride

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2267 · function

```
void Audio::FMixerDevice::SetSubmixEffectChainOverride(USoundSubmix * InSoundSubmix,const TArray<FSoundEffectSubmixPtr> & InSubmixEffectPresetChain,float InFadeTimeSec)
```

AST · строки 2267–2277

```
2269 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2270 Если (MixerSubmixPtr.IsValid())
2272   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InSubmixEffectPresetChain, InFadeTimeSec]() { MixerSubmixPtr->SetSubmixEffectChainOverride(InSubmixEffectPresetChain, InFadeTimeSec); })
```

<a id="sym-1180015"></a>

## Audio::FMixerDevice::SetSubmixEffectChainOverride::__anonf81f1fe02302

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2273 · function

```
Audio::FMixerDevice::SetSubmixEffectChainOverride::__anonf81f1fe02302()
```

Лямбда AST · строки 2273–2275

```
2272 Захват лямбды — [MixerSubmixPtr, InSubmixEffectPresetChain, InFadeTimeSec]
2274 Вызывает MixerSubmixPtr->SetSubmixEffectChainOverride(InSubmixEffectPresetChain, InFadeTimeSec)
```

<a id="sym-1180016"></a>

## Audio::FMixerDevice::ClearSubmixEffectChainOverride

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2279 · function

```
void Audio::FMixerDevice::ClearSubmixEffectChainOverride(USoundSubmix * InSoundSubmix,float InFadeTimeSec)
```

AST · строки 2279–2289

```
2281 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2282 Если (MixerSubmixPtr.IsValid())
2284   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InFadeTimeSec]() { MixerSubmixPtr->ClearSubmixEffectChainOverride(InFadeTimeSec); })
```

<a id="sym-1180017"></a>

## Audio::FMixerDevice::ClearSubmixEffectChainOverride::__anonf81f1fe02402

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2285 · function

```
Audio::FMixerDevice::ClearSubmixEffectChainOverride::__anonf81f1fe02402()
```

Лямбда AST · строки 2285–2287

```
2284 Захват лямбды — [MixerSubmixPtr, InFadeTimeSec]
2286 Вызывает MixerSubmixPtr->ClearSubmixEffectChainOverride(InFadeTimeSec)
```

<a id="sym-1180018"></a>

## Audio::FMixerDevice::UpdateSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2291 · function

```
void Audio::FMixerDevice::UpdateSourceEffectChain(const uint32 SourceEffectChainId,const TArray<FSourceEffectChainEntry> & SourceEffectChain,const bool bPlayEffectChainTails)
```

AST · строки 2291–2319

```
2293 Объявляет — TArray<FSourceEffectChainEntry>* ExistingOverride = SourceEffectChainOverrides.Find(SourceEffectChainId);
2294 Если (ExistingOverride)
2296   Записывает в *ExistingOverride значение SourceEffectChain
2298 Иначе
2300   Вызывает SourceEffectChainOverrides.Add(SourceEffectChainId, SourceEffectChain)
2303 Вызывает FAudioThread::RunCommandOnAudioThread([MixerDeviceID = DeviceID, SourceEffectChainId, SourceEffectChain, bPlayEffectChainTails]() { if (FAudioDeviceManager* Manager = FAudioDeviceManager::Get()) { if (FAudioDevice* Device = Manager->GetAudioDeviceRaw(MixerDeviceID)) { FMixerDevice* MixerDevice = static_cast<FMixerDevice*>(Device); if (MixerDevice && MixerDevice->SourceManager) { MixerDevice->SourceManager->UpdateSourceEffectChain(SourceEffectChainId, SourceEffectChain, bPlayEffectChainTails); } } } })
```

<a id="sym-1180019"></a>

## Audio::FMixerDevice::UpdateSourceEffectChain::__anonf81f1fe02502

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2304 · function

```
Audio::FMixerDevice::UpdateSourceEffectChain::__anonf81f1fe02502()
```

Лямбда AST · строки 2304–2316

```
2303 Захват лямбды — [MixerDeviceID = DeviceID, SourceEffectChainId, SourceEffectChain, bPlayEffectChainTails]
2305 Если (FAudioDeviceManager* Manager = FAudioDeviceManager::Get())
2307   Если (FAudioDevice* Device = Manager->GetAudioDeviceRaw(MixerDeviceID))
2309     Объявляет — FMixerDevice* MixerDevice = static_cast<FMixerDevice*>(Device);
2310     Если (MixerDevice && MixerDevice->SourceManager)
2312       Вызывает MixerDevice->SourceManager->UpdateSourceEffectChain(SourceEffectChainId, SourceEffectChain, bPlayEffectChainTails)
```

<a id="sym-1180020"></a>

## Audio::FMixerDevice::UpdateSubmixProperties

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2321 · function

```
void Audio::FMixerDevice::UpdateSubmixProperties(USoundSubmixBase * InSoundSubmix)
```

AST · строки 2321–2346

```
2323 Вызывает check(InSoundSubmix)
2326 Объявляет — USoundSubmix* CastedSubmix = Cast<USoundSubmix>(InSoundSubmix);
2328 Если (!CastedSubmix)
2330   Завершает вызов без значения
2333 Ветка препроцессора — #if WITH_EDITOR
2334   Вызывает check(IsInAudioThread())
2336   Объявляет — FMixerSubmixPtr MixerSubmix = GetSubmixInstance(InSoundSubmix).Pin();
2337   Если (MixerSubmix.IsValid())
2339     Объявляет — const float NewVolume = CastedSubmix->OutputVolumeModulation.Value;
2340     Вызывает AudioRenderThreadCommand([MixerSubmix, NewVolume]() { MixerSubmix->SetOutputVolume(NewVolume); })
```

<a id="sym-1180021"></a>

## Audio::FMixerDevice::UpdateSubmixProperties::__anonf81f1fe02602

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2341 · function

```
Audio::FMixerDevice::UpdateSubmixProperties::__anonf81f1fe02602()
```

Лямбда AST · строки 2341–2343

```
2340 Захват лямбды — [MixerSubmix, NewVolume]
2342 Вызывает MixerSubmix->SetOutputVolume(NewVolume)
```

<a id="sym-1180022"></a>

## Audio::FMixerDevice::SetSubmixWetDryLevel

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2348 · function

```
void Audio::FMixerDevice::SetSubmixWetDryLevel(USoundSubmix * InSoundSubmix,float InOutputVolume,float InWetLevel,float InDryLevel)
```

AST · строки 2348–2370

```
2350 Если (!IsInAudioThread())
2352   Объявляет — FMixerDevice* MixerDevice = this;
2353   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, InOutputVolume, InWetLevel, InDryLevel]() { MixerDevice->SetSubmixWetDryLevel(InSoundSubmix, InOutputVolume, InWetLevel, InDryLevel); })
2357   Завершает вызов без значения
2360 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2361 Если (MixerSubmixPtr.IsValid())
2363   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InOutputVolume, InWetLevel, InDryLevel]() { MixerSubmixPtr->SetOutputVolume(InOutputVolume); MixerSubmixPtr->SetWetLevel(InWetLevel); MixerSubmixPtr->SetDryLevel(InDryLevel); })
```

<a id="sym-1180023"></a>

## Audio::FMixerDevice::SetSubmixWetDryLevel::__anonf81f1fe02702

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2354 · function

```
Audio::FMixerDevice::SetSubmixWetDryLevel::__anonf81f1fe02702()
```

Лямбда AST · строки 2354–2356

```
2353 Захват лямбды — [MixerDevice, InSoundSubmix, InOutputVolume, InWetLevel, InDryLevel]
2355 Вызывает MixerDevice->SetSubmixWetDryLevel(InSoundSubmix, InOutputVolume, InWetLevel, InDryLevel)
```

<a id="sym-1180024"></a>

## Audio::FMixerDevice::SetSubmixWetDryLevel::__anonf81f1fe02802

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2364 · function

```
Audio::FMixerDevice::SetSubmixWetDryLevel::__anonf81f1fe02802()
```

Лямбда AST · строки 2364–2368

```
2363 Захват лямбды — [MixerSubmixPtr, InOutputVolume, InWetLevel, InDryLevel]
2365 Вызывает MixerSubmixPtr->SetOutputVolume(InOutputVolume)
2366 Вызывает MixerSubmixPtr->SetWetLevel(InWetLevel)
2367 Вызывает MixerSubmixPtr->SetDryLevel(InDryLevel)
```

<a id="sym-1180025"></a>

## Audio::FMixerDevice::SetSubmixOutputVolume

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2372 · function

```
void Audio::FMixerDevice::SetSubmixOutputVolume(USoundSubmix * InSoundSubmix,float InOutputVolume)
```

AST · строки 2372–2392

```
2374 Если (!IsInAudioThread())
2376   Объявляет — FMixerDevice* MixerDevice = this;
2377   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, InOutputVolume]() { MixerDevice->SetSubmixOutputVolume(InSoundSubmix, InOutputVolume); })
2381   Завершает вызов без значения
2384 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2385 Если (MixerSubmixPtr.IsValid())
2387   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InOutputVolume]() { MixerSubmixPtr->SetOutputVolume(InOutputVolume); })
```

<a id="sym-1180026"></a>

## Audio::FMixerDevice::SetSubmixOutputVolume::__anonf81f1fe02902

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2378 · function

```
Audio::FMixerDevice::SetSubmixOutputVolume::__anonf81f1fe02902()
```

Лямбда AST · строки 2378–2380

```
2377 Захват лямбды — [MixerDevice, InSoundSubmix, InOutputVolume]
2379 Вызывает MixerDevice->SetSubmixOutputVolume(InSoundSubmix, InOutputVolume)
```

<a id="sym-1180027"></a>

## Audio::FMixerDevice::SetSubmixOutputVolume::__anonf81f1fe02a02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2388 · function

```
Audio::FMixerDevice::SetSubmixOutputVolume::__anonf81f1fe02a02()
```

Лямбда AST · строки 2388–2390

```
2387 Захват лямбды — [MixerSubmixPtr, InOutputVolume]
2389 Вызывает MixerSubmixPtr->SetOutputVolume(InOutputVolume)
```

<a id="sym-1180028"></a>

## Audio::FMixerDevice::SetSubmixWetLevel

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2394 · function

```
void Audio::FMixerDevice::SetSubmixWetLevel(USoundSubmix * InSoundSubmix,float InWetLevel)
```

AST · строки 2394–2414

```
2396 Если (!IsInAudioThread())
2398   Объявляет — FMixerDevice* MixerDevice = this;
2399   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, InWetLevel]() { MixerDevice->SetSubmixWetLevel(InSoundSubmix, InWetLevel); })
2403   Завершает вызов без значения
2406 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2407 Если (MixerSubmixPtr.IsValid())
2409   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InWetLevel]() { MixerSubmixPtr->SetWetLevel(InWetLevel); })
```

<a id="sym-1180029"></a>

## Audio::FMixerDevice::SetSubmixWetLevel::__anonf81f1fe02b02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2400 · function

```
Audio::FMixerDevice::SetSubmixWetLevel::__anonf81f1fe02b02()
```

Лямбда AST · строки 2400–2402

```
2399 Захват лямбды — [MixerDevice, InSoundSubmix, InWetLevel]
2401 Вызывает MixerDevice->SetSubmixWetLevel(InSoundSubmix, InWetLevel)
```

<a id="sym-1180030"></a>

## Audio::FMixerDevice::SetSubmixWetLevel::__anonf81f1fe02c02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2410 · function

```
Audio::FMixerDevice::SetSubmixWetLevel::__anonf81f1fe02c02()
```

Лямбда AST · строки 2410–2412

```
2409 Захват лямбды — [MixerSubmixPtr, InWetLevel]
2411 Вызывает MixerSubmixPtr->SetWetLevel(InWetLevel)
```

<a id="sym-1180031"></a>

## Audio::FMixerDevice::SetSubmixDryLevel

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2416 · function

```
void Audio::FMixerDevice::SetSubmixDryLevel(USoundSubmix * InSoundSubmix,float InDryLevel)
```

AST · строки 2416–2436

```
2418 Если (!IsInAudioThread())
2420   Объявляет — FMixerDevice* MixerDevice = this;
2421   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, InDryLevel]() { MixerDevice->SetSubmixDryLevel(InSoundSubmix, InDryLevel); })
2425   Завершает вызов без значения
2428 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2429 Если (MixerSubmixPtr.IsValid())
2431   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InDryLevel]() { MixerSubmixPtr->SetDryLevel(InDryLevel); })
```

<a id="sym-1180032"></a>

## Audio::FMixerDevice::SetSubmixDryLevel::__anonf81f1fe02d02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2422 · function

```
Audio::FMixerDevice::SetSubmixDryLevel::__anonf81f1fe02d02()
```

Лямбда AST · строки 2422–2424

```
2421 Захват лямбды — [MixerDevice, InSoundSubmix, InDryLevel]
2423 Вызывает MixerDevice->SetSubmixDryLevel(InSoundSubmix, InDryLevel)
```

<a id="sym-1180033"></a>

## Audio::FMixerDevice::SetSubmixDryLevel::__anonf81f1fe02e02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2432 · function

```
Audio::FMixerDevice::SetSubmixDryLevel::__anonf81f1fe02e02()
```

Лямбда AST · строки 2432–2434

```
2431 Захват лямбды — [MixerSubmixPtr, InDryLevel]
2433 Вызывает MixerSubmixPtr->SetDryLevel(InDryLevel)
```

<a id="sym-1180034"></a>

## Audio::FMixerDevice::SetSubmixAutoDisable

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2438 · function

```
void Audio::FMixerDevice::SetSubmixAutoDisable(USoundSubmix * InSoundSubmix,bool bInAutoDisable)
```

AST · строки 2438–2458

```
2440 Если (!IsInAudioThread())
2442   Объявляет — FMixerDevice* MixerDevice = this;
2443   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, bInAutoDisable]() { MixerDevice->SetSubmixAutoDisable(InSoundSubmix, bInAutoDisable); })
2447   Завершает вызов без значения
2450 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2451 Если (MixerSubmixPtr.IsValid())
2453   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, bInAutoDisable]() { MixerSubmixPtr->SetAutoDisable(bInAutoDisable); })
```

<a id="sym-1180035"></a>

## Audio::FMixerDevice::SetSubmixAutoDisable::__anonf81f1fe02f02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2444 · function

```
Audio::FMixerDevice::SetSubmixAutoDisable::__anonf81f1fe02f02()
```

Лямбда AST · строки 2444–2446

```
2443 Захват лямбды — [MixerDevice, InSoundSubmix, bInAutoDisable]
2445 Вызывает MixerDevice->SetSubmixAutoDisable(InSoundSubmix, bInAutoDisable)
```

<a id="sym-1180036"></a>

## Audio::FMixerDevice::SetSubmixAutoDisable::__anonf81f1fe03002

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2454 · function

```
Audio::FMixerDevice::SetSubmixAutoDisable::__anonf81f1fe03002()
```

Лямбда AST · строки 2454–2456

```
2453 Захват лямбды — [MixerSubmixPtr, bInAutoDisable]
2455 Вызывает MixerSubmixPtr->SetAutoDisable(bInAutoDisable)
```

<a id="sym-1180037"></a>

## Audio::FMixerDevice::SetSubmixAutoDisableTime

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2460 · function

```
void Audio::FMixerDevice::SetSubmixAutoDisableTime(USoundSubmix * InSoundSubmix,float InDisableTime)
```

AST · строки 2460–2480

```
2462 Если (!IsInAudioThread())
2464   Объявляет — FMixerDevice* MixerDevice = this;
2465   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, InDisableTime]() { MixerDevice->SetSubmixAutoDisableTime(InSoundSubmix, InDisableTime); })
2469   Завершает вызов без значения
2472 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2473 Если (MixerSubmixPtr.IsValid())
2475   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InDisableTime]() { MixerSubmixPtr->SetAutoDisableTime(InDisableTime); })
```

<a id="sym-1180038"></a>

## Audio::FMixerDevice::SetSubmixAutoDisableTime::__anonf81f1fe03102

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2466 · function

```
Audio::FMixerDevice::SetSubmixAutoDisableTime::__anonf81f1fe03102()
```

Лямбда AST · строки 2466–2468

```
2465 Захват лямбды — [MixerDevice, InSoundSubmix, InDisableTime]
2467 Вызывает MixerDevice->SetSubmixAutoDisableTime(InSoundSubmix, InDisableTime)
```

<a id="sym-1180039"></a>

## Audio::FMixerDevice::SetSubmixAutoDisableTime::__anonf81f1fe03202

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2476 · function

```
Audio::FMixerDevice::SetSubmixAutoDisableTime::__anonf81f1fe03202()
```

Лямбда AST · строки 2476–2478

```
2475 Захват лямбды — [MixerSubmixPtr, InDisableTime]
2477 Вызывает MixerSubmixPtr->SetAutoDisableTime(InDisableTime)
```

<a id="sym-1180040"></a>

## Audio::FMixerDevice::UpdateSubmixModulationSettings

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2482 · function

```
void Audio::FMixerDevice::UpdateSubmixModulationSettings(USoundSubmix * InSoundSubmix,const TSet<TObjectPtr<USoundModulatorBase>> & InOutputModulation,const TSet<TObjectPtr<USoundModulatorBase>> & InWetLevelModulation,const TSet<TObjectPtr<USoundModulatorBase>> & InDryLevelModulation)
```

AST · строки 2482–2515

```
2484 Объявляет — TWeakObjectPtr<USoundSubmix> SubmixWeakPtr = InSoundSubmix;
2486 Если (!IsInAudioThread())
2488   Вызывает FAudioThread::RunCommandOnAudioThread([ThisDeviceID = DeviceID, SubmixWeakPtr, OutMod = InOutputModulation, WetMod = InWetLevelModulation, DryMod = InDryLevelModulation]() { if (USoundSubmix* Submix = SubmixWeakPtr.Get()) { if (FAudioDevice* Device = FAudioDeviceManager::Get()->GetAudioDeviceRaw(ThisDeviceID)) { FMixerDevice* ThisMixerDevice = static_cast<FMixerDevice*>(Device); ThisMixerDevice->UpdateSubmixModulationSettings(Submix, OutMod, WetMod, DryMod); } } })
2499   Завершает вызов без значения
2502 Если (IsModulationPluginEnabled() && ModulationInterface.IsValid())
2504   Объявляет — FMixerSubmixWeakPtr MixerSubmixWeakPtr = GetSubmixInstance(InSoundSubmix);
2506   Если (SubmixWeakPtr.IsValid())
2508     Объявляет — FMixerSubmixPtr MixerSubmixPtr = MixerSubmixWeakPtr.Pin();
2509     Если (MixerSubmixPtr.IsValid())
2511       Вызывает MixerSubmixPtr->UpdateModulationSettings(InOutputModulation, InWetLevelModulation, InDryLevelModulation)
```

<a id="sym-1180041"></a>

## Audio::FMixerDevice::UpdateSubmixModulationSettings::__anonf81f1fe03302

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2489 · function

```
Audio::FMixerDevice::UpdateSubmixModulationSettings::__anonf81f1fe03302()
```

Лямбда AST · строки 2489–2498

```
2488 Захват лямбды — [ThisDeviceID = DeviceID, SubmixWeakPtr, OutMod = InOutputModulation, WetMod = InWetLevelModulation, DryMod = InDryLevelModulation]
2490 Если (USoundSubmix* Submix = SubmixWeakPtr.Get())
2492   Если (FAudioDevice* Device = FAudioDeviceManager::Get()->GetAudioDeviceRaw(ThisDeviceID))
2494     Объявляет — FMixerDevice* ThisMixerDevice = static_cast<FMixerDevice*>(Device);
2495     Вызывает ThisMixerDevice->UpdateSubmixModulationSettings(Submix, OutMod, WetMod, DryMod)
```

<a id="sym-1180042"></a>

## Audio::FMixerDevice::SetSubmixModulationBaseLevels

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2517 · function

```
void Audio::FMixerDevice::SetSubmixModulationBaseLevels(USoundSubmix * InSoundSubmix,float InVolumeModBase,float InWetModBase,float InDryModBase)
```

AST · строки 2517–2544

```
2519 Если (!IsInAudioThread())
2521   Объявляет — TWeakObjectPtr<USoundSubmix> SubmixWeakPtr = InSoundSubmix;
2522   Вызывает FAudioThread::RunCommandOnAudioThread([ThisDeviceID = DeviceID, SubmixWeakPtr, InVolumeModBase, InWetModBase, InDryModBase]() { if (USoundSubmix* Submix = SubmixWeakPtr.Get()) { if (FAudioDevice* Device = FAudioDeviceManager::Get()->GetAudioDeviceRaw(ThisDeviceID)) { FMixerDevice* ThisMixerDevice = static_cast<FMixerDevice*>(Device); ThisMixerDevice->SetSubmixModulationBaseLevels(Submix, InVolumeModBase, InWetModBase, InDryModBase); } } })
2533   Завершает вызов без значения
2536 Объявляет — FMixerSubmixPtr MixerSubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2537 Если (MixerSubmixPtr.IsValid())
2539   Вызывает AudioRenderThreadCommand([MixerSubmixPtr, InVolumeModBase, InWetModBase, InDryModBase]() { MixerSubmixPtr->SetModulationBaseLevels(InVolumeModBase, InWetModBase, InDryModBase); })
```

<a id="sym-1180043"></a>

## Audio::FMixerDevice::SetSubmixModulationBaseLevels::__anonf81f1fe03402

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2523 · function

```
Audio::FMixerDevice::SetSubmixModulationBaseLevels::__anonf81f1fe03402()
```

Лямбда AST · строки 2523–2532

```
2522 Захват лямбды — [ThisDeviceID = DeviceID, SubmixWeakPtr, InVolumeModBase, InWetModBase, InDryModBase]
2524 Если (USoundSubmix* Submix = SubmixWeakPtr.Get())
2526   Если (FAudioDevice* Device = FAudioDeviceManager::Get()->GetAudioDeviceRaw(ThisDeviceID))
2528     Объявляет — FMixerDevice* ThisMixerDevice = static_cast<FMixerDevice*>(Device);
2529     Вызывает ThisMixerDevice->SetSubmixModulationBaseLevels(Submix, InVolumeModBase, InWetModBase, InDryModBase)
```

<a id="sym-1180044"></a>

## Audio::FMixerDevice::SetSubmixModulationBaseLevels::__anonf81f1fe03502

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2540 · function

```
Audio::FMixerDevice::SetSubmixModulationBaseLevels::__anonf81f1fe03502()
```

Лямбда AST · строки 2540–2542

```
2539 Захват лямбды — [MixerSubmixPtr, InVolumeModBase, InWetModBase, InDryModBase]
2541 Вызывает MixerSubmixPtr->SetModulationBaseLevels(InVolumeModBase, InWetModBase, InDryModBase)
```

<a id="sym-1180045"></a>

## Audio::FMixerDevice::GetCurrentSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2546 · function

```
bool Audio::FMixerDevice::GetCurrentSourceEffectChain(const uint32 SourceEffectChainId,TArray<FSourceEffectChainEntry> & OutCurrentSourceEffectChainEntries)
```

AST · строки 2546–2555

```
2548 Объявляет — TArray<FSourceEffectChainEntry>* ExistingOverride = SourceEffectChainOverrides.Find(SourceEffectChainId);
2549 Если (ExistingOverride)
2551   Записывает в OutCurrentSourceEffectChainEntries значение *ExistingOverride
2552   Возвращает true
2554 Возвращает false
```

<a id="sym-1180046"></a>

## Audio::FMixerDevice::AudioRenderThreadCommand

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2557 · function

```
void Audio::FMixerDevice::AudioRenderThreadCommand(TFunction<void ()> Command)
```

AST · строки 2557–2560

```
2559 Вызывает CommandQueue.Enqueue(MoveTemp(Command))
```

<a id="sym-1180047"></a>

## Audio::FMixerDevice::GameThreadMPSCCommand

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2562 · function

```
void Audio::FMixerDevice::GameThreadMPSCCommand(TFunction<void ()> InCommand)
```

AST · строки 2562–2565

```
2564 Вызывает GameThreadCommandQueue.Enqueue(MoveTemp(InCommand))
```

<a id="sym-1180048"></a>

## Audio::FMixerDevice::PumpCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2567 · function

```
void Audio::FMixerDevice::PumpCommandQueue()
```

AST · строки 2567–2575

```
2570 Объявляет — TFunction<void()> Command;
2571 Цикл с условием — while (CommandQueue.Dequeue(Command))
2573   Вызывает Command()
```

<a id="sym-1180049"></a>

## Audio::FMixerDevice::PumpGameThreadCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2577 · function

```
void Audio::FMixerDevice::PumpGameThreadCommandQueue()
```

AST · строки 2577–2587

```
2579 Объявляет — TOptional Opt { GameThreadCommandQueue.Dequeue() };
2580 Цикл с условием — while (Opt.IsSet())
2582   Объявляет — TFunction<void()> Command = MoveTemp(Opt.GetValue());
2583   Вызывает Command()
2585   Записывает в Opt значение GameThreadCommandQueue.Dequeue()
```

<a id="sym-1180050"></a>

## Audio::FMixerDevice::FlushAudioRenderingCommands

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2589 · function

```
void Audio::FMixerDevice::FlushAudioRenderingCommands(bool bPumpSynchronously,bool bRenderThreadStopped)
```

AST · строки 2589–2610

```
2591 Если (IsInitialized() && (FPlatformProcess::SupportsMultithreading() && !AudioMixerPlatform->IsNonRealtime()))
2593   Вызывает SourceManager->FlushCommandQueue(bPumpSynchronously, bRenderThreadStopped)
2595 Иначе
2595   Если (AudioMixerPlatform->IsNonRealtime())
2597     Вызывает SourceManager->FlushCommandQueue(true)
2599   Иначе
2602     Вызывает PumpCommandQueue()
2605     Вызывает SourceManager->PumpCommandQueue()
2606     Вызывает SourceManager->PumpCommandQueue()
2608     Вызывает SourceManager->UpdatePendingReleaseData(true)
```

<a id="sym-1180051"></a>

## Audio::FMixerDevice::IsRequiredSubmixType

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2612 · function

```
bool Audio::FMixerDevice::IsRequiredSubmixType(const USoundSubmixBase * InSubmix) const
```

AST · строки 2612–2622

```
2614 Цикл — for (int32 i = 0; i < (int32)EMasterSubmixType::Count; ++i)
2616   Если (InSubmix == RequiredSubmixes[i])
2618     Возвращает true
2621 Возвращает false
```

<a id="sym-1180052"></a>

## Audio::FMixerDevice::GetRequiredSubmixInstance

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2624 · function

```
FMixerSubmixPtr Audio::FMixerDevice::GetRequiredSubmixInstance(uint32 InObjectId) const
```

AST · строки 2624–2635

```
2626 Вызывает check(RequiredSubmixes.Num() == (int32)ERequiredSubmixes::Count)
2627 Цикл — for (int32 i = 0; i < (int32)ERequiredSubmixes::Count; ++i)
2629   Если (RequiredSubmixes[i] && InObjectId == RequiredSubmixes[i]->GetUniqueID())
2631     Возвращает RequiredSubmixInstances[i]
2634 Возвращает nullptr
```

<a id="sym-1180053"></a>

## Audio::FMixerDevice::GetRequiredSubmixInstance

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2637 · function

```
FMixerSubmixPtr Audio::FMixerDevice::GetRequiredSubmixInstance(const USoundSubmixBase * InSubmix) const
```

AST · строки 2637–2648

```
2639 Вызывает check(RequiredSubmixes.Num() == (int32)ERequiredSubmixes::Count)
2640 Цикл — for (int32 i = 0; i < (int32)ERequiredSubmixes::Count; ++i)
2642   Если (InSubmix == RequiredSubmixes[i])
2644     Возвращает RequiredSubmixInstances[i]
2647 Возвращает nullptr
```

<a id="sym-1180054"></a>

## Audio::FMixerDevice::RegisterSoundSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2650 · function

```
void Audio::FMixerDevice::RegisterSoundSubmix(USoundSubmixBase * InSoundSubmix,bool bInit)
```

AST · строки 2650–2730

```
2652 Если (InSoundSubmix && bSubmixRegistrationDisabled)
2654   Вызывает UE_LOGF(LogAudioMixer, Warning, "Attempted register Submix %ls before the submix graph was initialized.", *InSoundSubmix->GetFullName())
2655   Завершает вызов без значения
2658 Если (!InSoundSubmix)
2660   Завершает вызов без значения
2663 Если (!IsInAudioThread())
2665   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RegisterSoundSubmix"), STAT_AudioRegisterSoundSubmix, STATGROUP_AudioThreadCommands)
2667   Объявляет — FMixerDevice* MixerDevice = this;
2668   Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, InSoundSubmix, bInit]() { CSV_SCOPED_TIMING_STAT(Audio, RegisterSubmix); MixerDevice->RegisterSoundSubmix(InSoundSubmix, bInit); }, GET_STATID(STAT_AudioRegisterSoundSubmix))
2673   Завершает вызов без значения
2676 Вызывает UE_LOGF(LogAudioMixer, Display, "Registering submix %ls.", *InSoundSubmix->GetFullName())
2678 Объявляет — const bool bIsMainSubmix = IsRequiredSubmixType(InSoundSubmix);
2680 Если (!bIsMainSubmix)
2683   Если (const USoundSubmixWithParentBase* SubmixWithParent = Cast<const USoundSubmixWithParentBase>(InSoundSubmix))
2685     Если (TObjectPtr<USoundSubmixBase> Parent = SubmixWithParent->GetParent(DeviceID))
2687       Объявляет — FMixerSubmixPtr ParentSubmix = GetSubmixInstance(Parent).Pin();
2688       Если (!ParentSubmix.IsValid())
2690         Вызывает RegisterSoundSubmix(Parent, bInit)
2695   Вызывает LoadSoundSubmix(*InSoundSubmix)
2697 Иначе
2699   Вызывает UE_LOGF(LogAudioMixer, Display, "Submix %ls was already registered as one of the master submixes.", *InSoundSubmix->GetFullName())
2702 Объявляет — FMixerSubmixPtr SubmixPtr = GetSubmixInstance(InSoundSubmix).Pin();
2704 Если (bInit)
2706   Вызывает InitSoundfieldAndEndpointDataForSubmix(*InSoundSubmix, SubmixPtr, true)
2709 Если (!bIsMainSubmix)
2711   Вызывает RebuildSubmixLinks(*InSoundSubmix, SubmixPtr)
2715 Если (PendingSubmixBufferListeners.Contains(InSoundSubmix->GetPathName()))
2717   Вызывает UE_LOGF(LogAudioMixer, Display, "Submix %ls had pending Submix Buffer Listeners, registering them now...", *InSoundSubmix->GetName())
2719   Объявляет — TMap<FString, TSharedRef<ISubmixBufferListener, ESPMode::ThreadSafe>>& PendingListeners = PendingSubmixBufferListeners[InSoundSubmix->GetPathName()];
2721   Если (USoundSubmix* Submix = Cast<USoundSubmix>(InSoundSubmix))
2723     Перебор — for (TPair<FString, TSharedRef<ISubmixBufferListener, ESPMode::ThreadSafe>>& Listener : PendingListeners)
2725       Вызывает RegisterSubmixBufferListener(Listener.Value, *Submix)
2727     Вызывает PendingSubmixBufferListeners.Remove(InSoundSubmix->GetPathName())
```

<a id="sym-1180055"></a>

## Audio::FMixerDevice::RegisterSoundSubmix::__anonf81f1fe03602

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2669 · function

```
Audio::FMixerDevice::RegisterSoundSubmix::__anonf81f1fe03602()
```

Лямбда AST · строки 2669–2672

```
2668 Захват лямбды — [MixerDevice, InSoundSubmix, bInit]
2670 Вызывает CSV_SCOPED_TIMING_STAT(Audio, RegisterSubmix)
2671 Вызывает MixerDevice->RegisterSoundSubmix(InSoundSubmix, bInit)
```

<a id="sym-1180056"></a>

## Audio::FMixerDevice::LoadSoundSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2732 · function

```
void Audio::FMixerDevice::LoadSoundSubmix(USoundSubmixBase & InSoundSubmix)
```

AST · строки 2732–2750

```
2735 Объявляет — FMixerSubmixPtr MixerSubmix = GetSubmixInstance(&InSoundSubmix).Pin();
2736 Если (!MixerSubmix.IsValid())
2738   Если (GRemoveSubmixesFromRoot)
2740     Вызывает InSoundSubmix.IncrementLoadRefCount()
2742   Иначе
2744     Вызывает InSoundSubmix.AddToRoot()
2747   Записывает в MixerSubmix значение MakeShared<FMixerSubmix, ESPMode::ThreadSafe>(this)
2748   Вызывает Submixes.Add(InSoundSubmix.GetUniqueID(), MixerSubmix)
```

<a id="sym-1180057"></a>

## Audio::FMixerDevice::InitSoundfieldAndEndpointDataForSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2752 · function

```
void Audio::FMixerDevice::InitSoundfieldAndEndpointDataForSubmix(const USoundSubmixBase & InSoundSubmix,FMixerSubmixPtr MixerSubmix,bool bAllowReInit)
```

AST · строки 2752–2788

```
2755 Объявляет — FScopeLock ScopeLock(&EndpointSubmixesMutationLock);
2758 Если (const USoundfieldSubmix* SoundfieldSubmix = Cast<const USoundfieldSubmix>(&InSoundSubmix))
2760   Вызывает MixerSubmix->SetSoundfieldFactory(SoundfieldSubmix->GetSoundfieldFactoryForSubmix())
2762 Иначе
2762   Если (const USoundfieldEndpointSubmix* SoundfieldEndpointSubmix = Cast<const USoundfieldEndpointSubmix>(&InSoundSubmix))
2764     Вызывает MixerSubmix->SetSoundfieldFactory(SoundfieldEndpointSubmix->GetSoundfieldEndpointForSubmix())
2767 Если (DefaultEndpointSubmixes.Contains(MixerSubmix))
2769   Вызывает DefaultEndpointSubmixes.RemoveSwap(MixerSubmix)
2772 Если (ExternalEndpointSubmixes.Contains(MixerSubmix))
2774   Вызывает ExternalEndpointSubmixes.RemoveSwap(MixerSubmix)
2777 Вызывает MixerSubmix->Init(&InSoundSubmix, bAllowReInit)
2779 Если (IsEndpointSubmix(&InSoundSubmix) && MixerSubmix->IsDefaultEndpointSubmix())
2781   Вызывает DefaultEndpointSubmixes.Add(MixerSubmix)
2783 Иначе
2783   Если (MixerSubmix->IsExternalEndpointSubmix())
2785     Вызывает ExternalEndpointSubmixes.Add(MixerSubmix)
```

<a id="sym-1180058"></a>

## Audio::FMixerDevice::UnregisterSoundSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2790 · function

```
void Audio::FMixerDevice::UnregisterSoundSubmix(const USoundSubmixBase * InSoundSubmix,const bool bReparentChildren)
```

AST · строки 2790–2814

```
2792 Если (!InSoundSubmix || bSubmixRegistrationDisabled || IsRequiredSubmixType(InSoundSubmix))
2794   Завершает вызов без значения
2797 Если (!IsInAudioThread())
2799   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.UnregisterSoundSubmix"), STAT_AudioUnregisterSoundSubmix, STATGROUP_AudioThreadCommands)
2801   Объявляет — const TWeakObjectPtr<const USoundSubmixBase> SubmixToUnload = InSoundSubmix;
2802   Вызывает FAudioThread::RunCommandOnAudioThread([this, SubmixToUnload, bReparentChildren]() { CSV_SCOPED_TIMING_STAT(Audio, UnregisterSubmix); if (SubmixToUnload.IsValid()) { UnloadSoundSubmix(*SubmixToUnload.Get(), bReparentChildren); } }, GET_STATID(STAT_AudioUnregisterSoundSubmix))
2810   Завершает вызов без значения
2813 Вызывает UnloadSoundSubmix(*InSoundSubmix, bReparentChildren)
```

<a id="sym-1180059"></a>

## Audio::FMixerDevice::UnregisterSoundSubmix::__anonf81f1fe03702

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2803 · function

```
Audio::FMixerDevice::UnregisterSoundSubmix::__anonf81f1fe03702()
```

Лямбда AST · строки 2803–2809

```
2802 Захват лямбды — [this, SubmixToUnload, bReparentChildren]
2804 Вызывает CSV_SCOPED_TIMING_STAT(Audio, UnregisterSubmix)
2805 Если (SubmixToUnload.IsValid())
2807   Вызывает UnloadSoundSubmix(*SubmixToUnload.Get(), bReparentChildren)
```

<a id="sym-1180060"></a>

## Audio::FMixerDevice::UnloadSoundSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2816 · function

```
void Audio::FMixerDevice::UnloadSoundSubmix(const USoundSubmixBase & InSoundSubmix,const bool bReparentChildren)
```

AST · строки 2816–2882

```
2818 Вызывает check(IsInAudioThread())
2820 Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
2823 Объявляет — FMixerSubmixPtr ParentSubmixInstance;
2824 Если (const USoundSubmixWithParentBase* InSoundSubmixWithParent = Cast<const USoundSubmixWithParentBase>(&InSoundSubmix))
2826   Записывает в ParentSubmixInstance значение InSoundSubmixWithParent->GetParent(DeviceID) ? GetSubmixInstance(InSoundSubmixWithParent->GetParent(DeviceID)).Pin() : MainSubmix.Pin()
2831 Если (ParentSubmixInstance.IsValid())
2833   Вызывает ParentSubmixInstance->RemoveChildSubmix(GetSubmixInstance(&InSoundSubmix))
2836 Если (bReparentChildren)
2838   Перебор — for (USoundSubmixBase* ChildSubmix : InSoundSubmix.ChildSubmixes)
2840     Объявляет — FMixerSubmixPtr ChildSubmixPtr = GetSubmixInstance(ChildSubmix).Pin();
2841     Если (ChildSubmixPtr.IsValid())
2843       Вызывает ChildSubmixPtr->SetParentSubmix(ParentSubmixInstance.IsValid() ? ParentSubmixInstance : MainSubmix)
2850 Объявляет — FMixerSubmixWeakPtr MixerSubmixWeakPtr = GetSubmixInstance(&InSoundSubmix);
2851 Объявляет — FMixerSubmixPtr MixerSubmix = MixerSubmixWeakPtr.Pin();
2853 Если (MixerSubmix && MixerSubmix->IsDefaultEndpointSubmix())
2855   Объявляет — FScopeLock ScopeLock(&EndpointSubmixesMutationLock);
2856   Вызывает DefaultEndpointSubmixes.Remove(MixerSubmix)
2858 Иначе
2858   Если (MixerSubmix && MixerSubmix->IsExternalEndpointSubmix())
2860     Объявляет — FScopeLock ScopeLock(&EndpointSubmixesMutationLock);
2861     Вызывает ExternalEndpointSubmixes.Remove(MixerSubmix)
2864 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2865   Если (MixerSubmix.IsValid())
2867     Вызывает FAudioThread::RunCommandOnGameThread([this, SubmixID = MixerSubmix->GetId(), SubmixName = MixerSubmix->GetName()]() { SubmixesWithAutoEnvelopeFollowers.Remove(SubmixID); SubmixesWithCVarEnvelopeFollowers.Remove(SubmixName); })
2875 Объявляет — const int32 RemoveCount = Submixes.Remove(InSoundSubmix.GetUniqueID());
2877 Если (GRemoveSubmixesFromRoot && RemoveCount > 0)
2879   Объявляет — USoundSubmixBase& MutableSubmix = const_cast<USoundSubmixBase&>(InSoundSubmix);
2880   Вызывает MutableSubmix.DecrementLoadRefCount()
```

<a id="sym-1180061"></a>

## Audio::FMixerDevice::UnloadSoundSubmix::__anonf81f1fe03802

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2868 · function

```
Audio::FMixerDevice::UnloadSoundSubmix::__anonf81f1fe03802()
```

Лямбда AST · строки 2868–2871

```
2867 Захват лямбды — [this, SubmixID = MixerSubmix->GetId(), SubmixName = MixerSubmix->GetName()]
2869 Вызывает SubmixesWithAutoEnvelopeFollowers.Remove(SubmixID)
2870 Вызывает SubmixesWithCVarEnvelopeFollowers.Remove(SubmixName)
```

<a id="sym-1180062"></a>

## Audio::FMixerDevice::FindSubmixInstanceByObjectId

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2884 · function

```
FMixerSubmixPtr Audio::FMixerDevice::FindSubmixInstanceByObjectId(uint32 InObjectId)
```

AST · строки 2884–2910

```
2886 Цикл — for (int32 i = 0; i < RequiredSubmixes.Num(); i++)
2888   Если (const USoundSubmix* MainSubmix = RequiredSubmixes[i])
2890     Если (MainSubmix->GetUniqueID() == InObjectId)
2892       Возвращает GetRequiredSubmixInstance(MainSubmix)
2895   Иначе
2897     Объявляет — const ERequiredSubmixes SubmixType = static_cast<ERequiredSubmixes>(i);
2898     Вызывает ensureAlwaysMsgf(ERequiredSubmixes::Main != SubmixType, TEXT("Top-level main submix has to be registered before anything else, and is required for the lifetime of the application.") )
2902     Если (!DisableSubmixEffectEQCvar && ERequiredSubmixes::EQ == SubmixType)
2904       Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to query EQ Submix when it was expected to be loaded.")
2909 Возвращает Submixes.FindRef(InObjectId)
```

<a id="sym-1180063"></a>

## Audio::FMixerDevice::GetSubmixInstance

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2912 · function

```
FMixerSubmixWeakPtr Audio::FMixerDevice::GetSubmixInstance(const USoundSubmixBase * SoundSubmix) const
```

AST · строки 2912–2928

```
2914 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
2916 Объявляет — FMixerSubmixPtr MixerSubmix = GetRequiredSubmixInstance(SoundSubmix);
2917 Если (MixerSubmix.IsValid())
2919   Возвращает MixerSubmix
2922 Если (SoundSubmix)
2924   Возвращает Submixes.FindRef(SoundSubmix->GetUniqueID())
2927 Возвращает nullptr
```

<a id="sym-1180064"></a>

## Audio::FMixerDevice::GetFactoryForSubmixInstance

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2930 · function

```
ISoundfieldFactory * Audio::FMixerDevice::GetFactoryForSubmixInstance(USoundSubmix * SoundSubmix)
```

AST · строки 2930–2934

```
2932 Объявляет — FMixerSubmixWeakPtr WeakSubmixPtr = GetSubmixInstance(SoundSubmix);
2933 Возвращает GetFactoryForSubmixInstance(WeakSubmixPtr)
```

<a id="sym-1180065"></a>

## Audio::FMixerDevice::GetFactoryForSubmixInstance

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2936 · function

```
ISoundfieldFactory * Audio::FMixerDevice::GetFactoryForSubmixInstance(FMixerSubmixWeakPtr & SoundSubmixPtr)
```

AST · строки 2936–2947

```
2938 Объявляет — FMixerSubmixPtr SubmixPtr = SoundSubmixPtr.Pin();
2939 Если (SubmixPtr.IsValid())
2941   Возвращает SubmixPtr->GetSoundfieldFactory()
2943 Иначе
2945   Возвращает nullptr
```

<a id="sym-1180066"></a>

## Audio::FMixerDevice::GetMixerSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2949 · function

```
FMixerSourceVoice * Audio::FMixerDevice::GetMixerSourceVoice()
```

AST · строки 2949–2961

```
2951 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
2953 Объявляет — FMixerSourceVoice* Voice = nullptr;
2954 Если (!SourceVoices.Dequeue(Voice))
2956   Записывает в Voice значение new FMixerSourceVoice()
2959 Вызывает Voice->Reset(this)
2960 Возвращает Voice
```

<a id="sym-1180067"></a>

## Audio::FMixerDevice::ReleaseMixerSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2963 · function

```
void Audio::FMixerDevice::ReleaseMixerSourceVoice(FMixerSourceVoice * InSourceVoice)
```

Передаёт управление SourceVoices.Enqueue с аргументами InSourceVoice. Сам вызов записан как отдельная инструкция.

AST · строки 2963–2966

```
2965 Вызывает SourceVoices.Enqueue(InSourceVoice)
```

<a id="sym-1180068"></a>

## Audio::FMixerDevice::GetNumSources

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2968 · function

```
int32 Audio::FMixerDevice::GetNumSources() const
```

Возвращает результат Sources.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2968–2971

```
2970 Возвращает Sources.Num()
```

<a id="sym-1180069"></a>

## Audio::FMixerDevice::GetAudioLinkFactory

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2973 · function

```
IAudioLinkFactory * Audio::FMixerDevice::GetAudioLinkFactory() const
```

AST · строки 2973–2976

```
2975 Возвращает AudioLinkFactory
```

<a id="sym-1180070"></a>

## Audio::FMixerDevice::GetNumActiveSources

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2978 · function

```
int32 Audio::FMixerDevice::GetNumActiveSources() const
```

Возвращает результат SourceManager->GetNumActiveSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2978–2981

```
2980 Возвращает SourceManager->GetNumActiveSources()
```

<a id="sym-1180071"></a>

## Audio::FMixerDevice::Get3DChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 2983 · function

```
void Audio::FMixerDevice::Get3DChannelMap(const int32 InSubmixNumChannels,const FWaveInstance * InWaveInstance,float EmitterAzimith,float InNonSpatializedAmount,const TMap<EAudioMixerChannel::Type,float> * InOmniMap,float InDefaultOmniValue,Audio::FAlignedFloatBuffer & OutChannelMap)
```

AST · строки 2983–3167

```
2986 Если (InWaveInstance->bCenterChannelOnly)
2988   Объявляет — int32 NumOutputChannels = InSubmixNumChannels;
2989   Объявляет — const TArray<EAudioMixerChannel::Type>& ChannelArray = GetChannelArray();
2992   Если (NumOutputChannels == 2)
2995     Объявляет — static const float Pan = 1.0f / FMath::Sqrt(2.0f);
2996     Вызывает OutChannelMap.Add(Pan)
2997     Вызывает OutChannelMap.Add(Pan)
2999   Иначе
3001     Перебор — for (EAudioMixerChannel::Type Channel : ChannelArray)
3003       Объявляет — float Pan = (Channel == EAudioMixerChannel::FrontCenter) ? 1.0f : 0.0f;
3004       Вызывает OutChannelMap.Add(Pan)
3008   Завершает вызов без значения
3011 Объявляет — float Azimuth = EmitterAzimith;
3013 Объявляет — const FChannelPositionInfo* PrevChannelInfo = nullptr;
3014 Объявляет — const FChannelPositionInfo* NextChannelInfo = nullptr;
3016 Цикл — for (int32 i = 0; i < DeviceChannelAzimuthPositions.Num(); ++i)
3018   Объявляет — const FChannelPositionInfo& ChannelPositionInfo = DeviceChannelAzimuthPositions[i];
3020   Если (Azimuth <= ChannelPositionInfo.Azimuth)
3022     Записывает в NextChannelInfo значение &DeviceChannelAzimuthPositions[i]
3024     Объявляет — int32 PrevIndex = i - 1;
3025     Если (PrevIndex < 0)
3027       Записывает в PrevIndex значение DeviceChannelAzimuthPositions.Num() - 1
3030     Записывает в PrevChannelInfo значение &DeviceChannelAzimuthPositions[PrevIndex]
3031     Выходит из ближайшего цикла или switch — break;
3036 Если (PrevChannelInfo == nullptr)
3038   Записывает в PrevChannelInfo значение &DeviceChannelAzimuthPositions[DeviceChannelAzimuthPositions.Num() - 1]
3039   Записывает в NextChannelInfo значение &DeviceChannelAzimuthPositions[0]
3040   Вызывает AUDIO_MIXER_CHECK(PrevChannelInfo != NextChannelInfo)
3043 Объявляет — float NextChannelAzimuth = NextChannelInfo->Azimuth;
3044 Объявляет — float PrevChannelAzimuth = PrevChannelInfo->Azimuth;
3046 Если (NextChannelAzimuth < PrevChannelAzimuth)
3048   Обновляет NextChannelAzimuth операцией += с 360.0f
3051 Если (Azimuth < PrevChannelAzimuth)
3053   Обновляет Azimuth операцией += с 360.0f
3056 Вызывает AUDIO_MIXER_CHECK(NextChannelAzimuth > PrevChannelAzimuth)
3057 Вызывает AUDIO_MIXER_CHECK(Azimuth > PrevChannelAzimuth)
3058 Объявляет — float Fraction = (Azimuth - PrevChannelAzimuth) / (NextChannelAzimuth - PrevChannelAzimuth);
3059 Вызывает AUDIO_MIXER_CHECK(Fraction >= 0.0f && Fraction <= 1.0f)
3062 Объявляет — float PrevChannelPan;
3063 Объявляет — float NextChannelPan;
3065 Если (PanningMethod == EPanningMethod::EqualPower)
3067   Вызывает FMath::SinCos(&NextChannelPan, &PrevChannelPan, Fraction * 0.5f * PI)
3070   Записывает в NextChannelPan значение FMath::Clamp(NextChannelPan, 0.0f, 1.0f)
3071   Записывает в PrevChannelPan значение FMath::Clamp(PrevChannelPan, 0.0f, 1.0f)
3073 Иначе
3075   Записывает в NextChannelPan значение Fraction
3076   Записывает в PrevChannelPan значение 1.0f - Fraction
3079 Объявляет — float OmniAmount = InNonSpatializedAmount;
3083 Объявляет — int32 NumSpatialChannels = DeviceChannelAzimuthPositions.Num();
3084 Если (DeviceChannelAzimuthPositions.Num() > 4)
3086   Операция — NumSpatialChannels--
3089 Объявляет — const TArray<EAudioMixerChannel::Type>& ChannelArray = GetChannelArray();
3091 Если (OmniAmount > 0.0f)
3093   Перебор — for (EAudioMixerChannel::Type Channel : ChannelArray)
3095     Объявляет — float OmniPanFactor = InDefaultOmniValue;
3097     Если (InOmniMap)
3099       Объявляет — const float* MappedOmniPanFactor = InOmniMap->Find(Channel);
3100       Если (MappedOmniPanFactor)
3102         Записывает в OmniPanFactor значение *MappedOmniPanFactor
3104       Иначе
3106         Записывает в OmniPanFactor значение 0.0f
3110     Объявляет — float EffectivePan = 0.0f;
3113     Если (Channel == EAudioMixerChannel::LowFrequency)
3115       Записывает в EffectivePan значение InWaveInstance->LFEBleed
3117     Иначе
3117       Если (Channel == PrevChannelInfo->Channel)
3119         Записывает в EffectivePan значение FMath::Lerp(PrevChannelPan, OmniPanFactor, OmniAmount)
3121       Иначе
3121         Если (Channel == NextChannelInfo->Channel)
3123           Записывает в EffectivePan значение FMath::Lerp(NextChannelPan, OmniPanFactor, OmniAmount)
3125         Иначе
3125           Если (Channel == EAudioMixerChannel::FrontCenter)
3127             Записывает в EffectivePan значение FMath::Lerp(0.0f, OmniPanFactor, OmniAmount)
3128             Записывает в EffectivePan значение FMath::Max(InWaveInstance->VoiceCenterChannelVolume, EffectivePan)
3130           Иначе
3132             Записывает в EffectivePan значение FMath::Lerp(0.0f, OmniPanFactor, OmniAmount)
3135     Вызывает AUDIO_MIXER_CHECK(EffectivePan >= 0.0f && EffectivePan <= 1.0f)
3136     Вызывает OutChannelMap.Add(EffectivePan)
3139 Иначе
3141   Перебор — for (EAudioMixerChannel::Type Channel : ChannelArray)
3143     Объявляет — float EffectivePan = 0.0f;
3146     Если (Channel == EAudioMixerChannel::LowFrequency)
3148       Записывает в EffectivePan значение InWaveInstance->LFEBleed
3150     Иначе
3150       Если (Channel == PrevChannelInfo->Channel)
3152         Записывает в EffectivePan значение PrevChannelPan
3154       Иначе
3154         Если (Channel == NextChannelInfo->Channel)
3156           Записывает в EffectivePan значение NextChannelPan
3158         Иначе
3158           Если (Channel == EAudioMixerChannel::FrontCenter)
3160             Записывает в EffectivePan значение FMath::Max(InWaveInstance->VoiceCenterChannelVolume, EffectivePan)
3163     Вызывает AUDIO_MIXER_CHECK(EffectivePan >= 0.0f && EffectivePan <= 1.0f)
3164     Вызывает OutChannelMap.Add(EffectivePan)
```

<a id="sym-1180072"></a>

## Audio::FMixerDevice::GetListenerTransforms

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3169 · function

```
const TArray<FTransform> * Audio::FMixerDevice::GetListenerTransforms()
```

Возвращает результат SourceManager->GetListenerTransforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3169–3172

```
3171 Возвращает SourceManager->GetListenerTransforms()
```

<a id="sym-1180073"></a>

## Audio::FMixerDevice::StartRecording

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3174 · function

```
void Audio::FMixerDevice::StartRecording(USoundSubmix * InSubmix,float ExpectedRecordingDuration)
```

AST · строки 3174–3202

```
3176 Если (!IsInAudioThread())
3178   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.PauseRecording"), STAT_StartRecording, STATGROUP_AudioThreadCommands)
3180   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix, ExpectedRecordingDuration]() { CSV_SCOPED_TIMING_STAT(Audio, StartRecording); StartRecording(InSubmix, ExpectedRecordingDuration); }, GET_STATID(STAT_StartRecording))
3185   Завершает вызов без значения
3189 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3190 Если (FoundSubmix.IsValid())
3192   Вызывает FoundSubmix->OnStartRecordingOutput(ExpectedRecordingDuration)
3194 Иначе
3196   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3197   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3198   Вызывает check(MainSubmixPtr.IsValid())
3200   Вызывает MainSubmixPtr->OnStartRecordingOutput(ExpectedRecordingDuration)
```

<a id="sym-1180074"></a>

## Audio::FMixerDevice::StartRecording::__anonf81f1fe03902

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3181 · function

```
Audio::FMixerDevice::StartRecording::__anonf81f1fe03902()
```

Лямбда AST · строки 3181–3184

```
3180 Захват лямбды — [this, InSubmix, ExpectedRecordingDuration]
3182 Вызывает CSV_SCOPED_TIMING_STAT(Audio, StartRecording)
3183 Вызывает StartRecording(InSubmix, ExpectedRecordingDuration)
```

<a id="sym-1180075"></a>

## Audio::FMixerDevice::StopRecording

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3204 · function

```
Audio::FAlignedFloatBuffer & Audio::FMixerDevice::StopRecording(USoundSubmix * InSubmix,float & OutNumChannels,float & OutSampleRate)
```

Границы Ctags · строки 3204–3219

```
3207 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3208 Если (FoundSubmix.IsValid())
3210   Возвращает FoundSubmix->OnStopRecordingOutput(OutNumChannels, OutSampleRate)
3212 Иначе
3214   Объявляет — FMixerSubmixPtr MainSubmixPtr = GetMasterSubmix().Pin();
3215   Вызывает check(MainSubmixPtr.IsValid())
3217   Возвращает MainSubmixPtr->OnStopRecordingOutput(OutNumChannels, OutSampleRate)
```

<a id="sym-1180076"></a>

## Audio::FMixerDevice::PauseRecording

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3221 · function

```
void Audio::FMixerDevice::PauseRecording(USoundSubmix * InSubmix)
```

AST · строки 3221–3249

```
3223 Если (!IsInAudioThread())
3225   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.PauseRecording"), STAT_PauseRecording, STATGROUP_AudioThreadCommands)
3227   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix]() { CSV_SCOPED_TIMING_STAT(Audio, PauseRecording); PauseRecording(InSubmix); }, GET_STATID(STAT_PauseRecording))
3232   Завершает вызов без значения
3236 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3237 Если (FoundSubmix.IsValid())
3239   Вызывает FoundSubmix->PauseRecordingOutput()
3241 Иначе
3243   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3244   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3245   Вызывает check(MainSubmixPtr.IsValid())
3247   Вызывает MainSubmixPtr->PauseRecordingOutput()
```

<a id="sym-1180077"></a>

## Audio::FMixerDevice::PauseRecording::__anonf81f1fe03a02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3228 · function

```
Audio::FMixerDevice::PauseRecording::__anonf81f1fe03a02()
```

Лямбда AST · строки 3228–3231

```
3227 Захват лямбды — [this, InSubmix]
3229 Вызывает CSV_SCOPED_TIMING_STAT(Audio, PauseRecording)
3230 Вызывает PauseRecording(InSubmix)
```

<a id="sym-1180078"></a>

## Audio::FMixerDevice::ResumeRecording

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3251 · function

```
void Audio::FMixerDevice::ResumeRecording(USoundSubmix * InSubmix)
```

AST · строки 3251–3279

```
3253 Если (!IsInAudioThread())
3255   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ResumeRecording"), STAT_ResumeRecording, STATGROUP_AudioThreadCommands)
3257   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix]() { CSV_SCOPED_TIMING_STAT(Audio, ResumeRecording); ResumeRecording(InSubmix); }, GET_STATID(STAT_ResumeRecording))
3262   Завершает вызов без значения
3266 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3267 Если (FoundSubmix.IsValid())
3269   Вызывает FoundSubmix->ResumeRecordingOutput()
3271 Иначе
3273   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3274   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3275   Вызывает check(MainSubmixPtr.IsValid())
3277   Вызывает MainSubmixPtr->ResumeRecordingOutput()
```

<a id="sym-1180079"></a>

## Audio::FMixerDevice::ResumeRecording::__anonf81f1fe03b02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3258 · function

```
Audio::FMixerDevice::ResumeRecording::__anonf81f1fe03b02()
```

Лямбда AST · строки 3258–3261

```
3257 Захват лямбды — [this, InSubmix]
3259 Вызывает CSV_SCOPED_TIMING_STAT(Audio, ResumeRecording)
3260 Вызывает ResumeRecording(InSubmix)
```

<a id="sym-1180080"></a>

## Audio::FMixerDevice::StartEnvelopeFollowing

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3281 · function

```
void Audio::FMixerDevice::StartEnvelopeFollowing(USoundSubmix * InSubmix)
```

AST · строки 3281–3311

```
3283 Если (!IsInAudioThread())
3285   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StartEnvelopeFollowing"), STAT_StartEnvelopeFollowing, STATGROUP_AudioThreadCommands)
3287   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix]() { CSV_SCOPED_TIMING_STAT(Audio, StartEnvelopeFollowing); StartEnvelopeFollowing(InSubmix); }, GET_STATID(STAT_StartEnvelopeFollowing))
3292   Завершает вызов без значения
3296 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3297 Если (FoundSubmix.IsValid())
3299   Вызывает FoundSubmix->StartEnvelopeFollowing(InSubmix->EnvelopeFollowerAttackTime, InSubmix->EnvelopeFollowerReleaseTime)
3301 Иначе
3303   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3304   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3305   Вызывает check(MainSubmixPtr.IsValid())
3307   Вызывает MainSubmixPtr->StartEnvelopeFollowing(InSubmix->EnvelopeFollowerAttackTime, InSubmix->EnvelopeFollowerReleaseTime)
3310 Вызывает DelegateBoundSubmixes.AddUnique(InSubmix)
```

<a id="sym-1180081"></a>

## Audio::FMixerDevice::StartEnvelopeFollowing::__anonf81f1fe03c02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3288 · function

```
Audio::FMixerDevice::StartEnvelopeFollowing::__anonf81f1fe03c02()
```

Лямбда AST · строки 3288–3291

```
3287 Захват лямбды — [this, InSubmix]
3289 Вызывает CSV_SCOPED_TIMING_STAT(Audio, StartEnvelopeFollowing)
3290 Вызывает StartEnvelopeFollowing(InSubmix)
```

<a id="sym-1180082"></a>

## Audio::FMixerDevice::StopEnvelopeFollowing

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3313 · function

```
void Audio::FMixerDevice::StopEnvelopeFollowing(USoundSubmix * InSubmix)
```

AST · строки 3313–3343

```
3315 Если (!IsInAudioThread())
3317   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StopEnvelopeFollowing"), STAT_StopEnvelopeFollowing, STATGROUP_AudioThreadCommands)
3319   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix]() { CSV_SCOPED_TIMING_STAT(Audio, StopEnvelopeFollowing); StopEnvelopeFollowing(InSubmix); }, GET_STATID(STAT_StopEnvelopeFollowing))
3324   Завершает вызов без значения
3328 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3329 Если (FoundSubmix.IsValid())
3331   Вызывает FoundSubmix->StopEnvelopeFollowing()
3333 Иначе
3335   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3336   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3337   Вызывает check(MainSubmixPtr.IsValid())
3339   Вызывает MainSubmixPtr->StopEnvelopeFollowing()
3342 Вызывает DelegateBoundSubmixes.RemoveSingleSwap(InSubmix)
```

<a id="sym-1180083"></a>

## Audio::FMixerDevice::StopEnvelopeFollowing::__anonf81f1fe03d02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3320 · function

```
Audio::FMixerDevice::StopEnvelopeFollowing::__anonf81f1fe03d02()
```

Лямбда AST · строки 3320–3323

```
3319 Захват лямбды — [this, InSubmix]
3321 Вызывает CSV_SCOPED_TIMING_STAT(Audio, StopEnvelopeFollowing)
3322 Вызывает StopEnvelopeFollowing(InSubmix)
```

<a id="sym-1180084"></a>

## Audio::FMixerDevice::AddEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3345 · function

```
void Audio::FMixerDevice::AddEnvelopeFollowerDelegate(USoundSubmix * InSubmix,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

AST · строки 3345–3373

```
3347 Если (!IsInAudioThread())
3349   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AddEnvelopeFollowerDelegate"), STAT_AddEnvelopeFollowerDelegate, STATGROUP_AudioThreadCommands)
3351   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix, OnSubmixEnvelopeBP]() { CSV_SCOPED_TIMING_STAT(Audio, AddEnvelopeFollowerDelegate); AddEnvelopeFollowerDelegate(InSubmix, OnSubmixEnvelopeBP); }, GET_STATID(STAT_AddEnvelopeFollowerDelegate))
3356   Завершает вызов без значения
3360 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3361 Если (FoundSubmix.IsValid())
3363   Вызывает FoundSubmix->AddEnvelopeFollowerDelegate(OnSubmixEnvelopeBP)
3365 Иначе
3367   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3368   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3369   Вызывает check(MainSubmixPtr.IsValid())
3371   Вызывает MainSubmixPtr->AddEnvelopeFollowerDelegate(OnSubmixEnvelopeBP)
```

<a id="sym-1180085"></a>

## Audio::FMixerDevice::AddEnvelopeFollowerDelegate::__anonf81f1fe03e02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3352 · function

```
Audio::FMixerDevice::AddEnvelopeFollowerDelegate::__anonf81f1fe03e02()
```

Лямбда AST · строки 3352–3355

```
3351 Захват лямбды — [this, InSubmix, OnSubmixEnvelopeBP]
3353 Вызывает CSV_SCOPED_TIMING_STAT(Audio, AddEnvelopeFollowerDelegate)
3354 Вызывает AddEnvelopeFollowerDelegate(InSubmix, OnSubmixEnvelopeBP)
```

<a id="sym-1180086"></a>

## Audio::FMixerDevice::RemoveEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3375 · function

```
void Audio::FMixerDevice::RemoveEnvelopeFollowerDelegate(USoundSubmix * InSubmix,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

AST · строки 3375–3403

```
3377 Если (!IsInAudioThread())
3379   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RemoveEnvelopeFollowerDelegate"), STAT_RemoveEnvelopeFollowerDelegate, STATGROUP_AudioThreadCommands)
3381   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix, OnSubmixEnvelopeBP]() { CSV_SCOPED_TIMING_STAT(Audio, RemoveEnvelopeFollowerDelegate); RemoveEnvelopeFollowerDelegate(InSubmix, OnSubmixEnvelopeBP); }, GET_STATID(STAT_RemoveEnvelopeFollowerDelegate))
3386   Завершает вызов без значения
3390 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3391 Если (FoundSubmix.IsValid())
3393   Вызывает FoundSubmix->RemoveEnvelopeFollowerDelegate(OnSubmixEnvelopeBP)
3395 Иначе
3397   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3398   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3399   Вызывает check(MainSubmixPtr.IsValid())
3401   Вызывает MainSubmixPtr->RemoveEnvelopeFollowerDelegate(OnSubmixEnvelopeBP)
```

<a id="sym-1180087"></a>

## Audio::FMixerDevice::RemoveEnvelopeFollowerDelegate::__anonf81f1fe03f02

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3382 · function

```
Audio::FMixerDevice::RemoveEnvelopeFollowerDelegate::__anonf81f1fe03f02()
```

Лямбда AST · строки 3382–3385

```
3381 Захват лямбды — [this, InSubmix, OnSubmixEnvelopeBP]
3383 Вызывает CSV_SCOPED_TIMING_STAT(Audio, RemoveEnvelopeFollowerDelegate)
3384 Вызывает RemoveEnvelopeFollowerDelegate(InSubmix, OnSubmixEnvelopeBP)
```

<a id="sym-1180088"></a>

## Audio::FMixerDevice::StartSpectrumAnalysis

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3405 · function

```
void Audio::FMixerDevice::StartSpectrumAnalysis(USoundSubmix * InSubmix,const FSoundSpectrumAnalyzerSettings & InSettings)
```

AST · строки 3405–3434

```
3407 Если (!IsInAudioThread())
3409   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StartSpectrumAnalysis"), STAT_StartSpectrumAnalysis, STATGROUP_AudioThreadCommands)
3411   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix, InSettings]() { CSV_SCOPED_TIMING_STAT(Audio, StartSpectrumAnalysis); StartSpectrumAnalysis(InSubmix, InSettings); }, GET_STATID(STAT_StartSpectrumAnalysis))
3416   Завершает вызов без значения
3419 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3420 Если (FoundSubmix.IsValid())
3422   Вызывает FoundSubmix->StartSpectrumAnalysis(InSettings)
3424 Иначе
3426   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3427   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3428   Вызывает check(MainSubmixPtr.IsValid())
3430   Вызывает MainSubmixPtr->StartSpectrumAnalysis(InSettings)
3433 Вызывает DelegateBoundSubmixes.AddUnique(InSubmix)
```

<a id="sym-1180089"></a>

## Audio::FMixerDevice::StartSpectrumAnalysis::__anonf81f1fe04002

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3412 · function

```
Audio::FMixerDevice::StartSpectrumAnalysis::__anonf81f1fe04002()
```

Лямбда AST · строки 3412–3415

```
3411 Захват лямбды — [this, InSubmix, InSettings]
3413 Вызывает CSV_SCOPED_TIMING_STAT(Audio, StartSpectrumAnalysis)
3414 Вызывает StartSpectrumAnalysis(InSubmix, InSettings)
```

<a id="sym-1180090"></a>

## Audio::FMixerDevice::StopSpectrumAnalysis

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3436 · function

```
void Audio::FMixerDevice::StopSpectrumAnalysis(USoundSubmix * InSubmix)
```

AST · строки 3436–3466

```
3438 Если (!IsInAudioThread())
3440   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StopSpectrumAnalysis"), STAT_StopSpectrumAnalysis, STATGROUP_AudioThreadCommands)
3442   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix]() { CSV_SCOPED_TIMING_STAT(Audio, StopSpectrumAnalysis); StopSpectrumAnalysis(InSubmix); }, GET_STATID(STAT_StopSpectrumAnalysis))
3447   Завершает вызов без значения
3450 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3451 Если (FoundSubmix.IsValid())
3453   Вызывает FoundSubmix->StopSpectrumAnalysis()
3455 Иначе
3457   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3458   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3459   Вызывает check(MainSubmixPtr.IsValid())
3461   Вызывает MainSubmixPtr->StopSpectrumAnalysis()
3464 Вызывает DelegateBoundSubmixes.RemoveSingleSwap(InSubmix)
```

<a id="sym-1180091"></a>

## Audio::FMixerDevice::StopSpectrumAnalysis::__anonf81f1fe04102

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3443 · function

```
Audio::FMixerDevice::StopSpectrumAnalysis::__anonf81f1fe04102()
```

Лямбда AST · строки 3443–3446

```
3442 Захват лямбды — [this, InSubmix]
3444 Вызывает CSV_SCOPED_TIMING_STAT(Audio, StopSpectrumAnalysis)
3445 Вызывает StopSpectrumAnalysis(InSubmix)
```

<a id="sym-1180092"></a>

## Audio::FMixerDevice::GetMagnitudesForFrequencies

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3468 · function

```
void Audio::FMixerDevice::GetMagnitudesForFrequencies(USoundSubmix * InSubmix,const TArray<float> & InFrequencies,TArray<float> & OutMagnitudes)
```

AST · строки 3468–3483

```
3470 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3471 Если (FoundSubmix.IsValid())
3473   Вызывает FoundSubmix->GetMagnitudeForFrequencies(InFrequencies, OutMagnitudes)
3475 Иначе
3477   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3478   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3479   Вызывает check(MainSubmixPtr.IsValid())
3481   Вызывает MainSubmixPtr->GetMagnitudeForFrequencies(InFrequencies, OutMagnitudes)
```

<a id="sym-1180093"></a>

## Audio::FMixerDevice::GetPhasesForFrequencies

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3485 · function

```
void Audio::FMixerDevice::GetPhasesForFrequencies(USoundSubmix * InSubmix,const TArray<float> & InFrequencies,TArray<float> & OutPhases)
```

AST · строки 3485–3500

```
3487 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3488 Если (FoundSubmix.IsValid())
3490   Вызывает FoundSubmix->GetPhaseForFrequencies(InFrequencies, OutPhases)
3492 Иначе
3494   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3495   Объявляет — FMixerSubmixPtr MainSubmixPtr = MainSubmix.Pin();
3496   Вызывает check(MainSubmixPtr.IsValid())
3498   Вызывает MainSubmixPtr->GetPhaseForFrequencies(InFrequencies, OutPhases)
```

<a id="sym-1180094"></a>

## Audio::FMixerDevice::AddSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3502 · function

```
void Audio::FMixerDevice::AddSpectralAnalysisDelegate(USoundSubmix * InSubmix,const FSoundSpectrumAnalyzerDelegateSettings & InDelegateSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

AST · строки 3502–3531

```
3505 Если (!IsInAudioThread())
3507   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AddSpectralAnalysisDelegate"), STAT_AddSpectralAnalysisDelegate, STATGROUP_AudioThreadCommands)
3509   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix, InDelegateSettings, OnSubmixSpectralAnalysisBP]() { CSV_SCOPED_TIMING_STAT(Audio, AddSpectralAnalysisDelegate); AddSpectralAnalysisDelegate(InSubmix, InDelegateSettings, OnSubmixSpectralAnalysisBP); }, GET_STATID(STAT_AddSpectralAnalysisDelegate))
3514   Завершает вызов без значения
3518 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3520 Если (!FoundSubmix.IsValid())
3523   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3524   Записывает в FoundSubmix значение MainSubmix.Pin()
3527 Если (ensure(FoundSubmix.IsValid()))
3529   Вызывает FoundSubmix->AddSpectralAnalysisDelegate(InDelegateSettings, OnSubmixSpectralAnalysisBP)
```

<a id="sym-1180095"></a>

## Audio::FMixerDevice::AddSpectralAnalysisDelegate::__anonf81f1fe04202

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3510 · function

```
Audio::FMixerDevice::AddSpectralAnalysisDelegate::__anonf81f1fe04202()
```

Лямбда AST · строки 3510–3513

```
3509 Захват лямбды — [this, InSubmix, InDelegateSettings, OnSubmixSpectralAnalysisBP]
3511 Вызывает CSV_SCOPED_TIMING_STAT(Audio, AddSpectralAnalysisDelegate)
3512 Вызывает AddSpectralAnalysisDelegate(InSubmix, InDelegateSettings, OnSubmixSpectralAnalysisBP)
```

<a id="sym-1180096"></a>

## Audio::FMixerDevice::RemoveSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3533 · function

```
void Audio::FMixerDevice::RemoveSpectralAnalysisDelegate(USoundSubmix * InSubmix,const FOnSubmixSpectralAnalysisBP & InDelegate)
```

AST · строки 3533–3561

```
3535 Если (!IsInAudioThread())
3537   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RemoveSpectralAnalysisDelegate"), STAT_RemoveSpectralAnalysisDelegate, STATGROUP_AudioThreadCommands)
3539   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSubmix, InDelegate]() { CSV_SCOPED_TIMING_STAT(Audio, RemoveSpectralAnalysisDelegate); RemoveSpectralAnalysisDelegate(InSubmix, InDelegate); }, GET_STATID(STAT_RemoveSpectralAnalysisDelegate))
3544   Завершает вызов без значения
3548 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(InSubmix).Pin();
3550 Если (!FoundSubmix.IsValid())
3553   Объявляет — FMixerSubmixWeakPtr MainSubmix = GetMasterSubmix();
3554   Записывает в FoundSubmix значение MainSubmix.Pin()
3557 Если (ensure(FoundSubmix.IsValid()))
3559   Вызывает FoundSubmix->RemoveSpectralAnalysisDelegate(InDelegate)
```

<a id="sym-1180097"></a>

## Audio::FMixerDevice::RemoveSpectralAnalysisDelegate::__anonf81f1fe04302

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3540 · function

```
Audio::FMixerDevice::RemoveSpectralAnalysisDelegate::__anonf81f1fe04302()
```

Лямбда AST · строки 3540–3543

```
3539 Захват лямбды — [this, InSubmix, InDelegate]
3541 Вызывает CSV_SCOPED_TIMING_STAT(Audio, RemoveSpectralAnalysisDelegate)
3542 Вызывает RemoveSpectralAnalysisDelegate(InSubmix, InDelegate)
```

<a id="sym-1180098"></a>

## Audio::FMixerDevice::GetMainSubmixObject

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3563 · function

```
USoundSubmix & Audio::FMixerDevice::GetMainSubmixObject() const
```

Границы Ctags · строки 3563–3569

```
3565 Объявляет — const int32 SubmixIndex = static_cast<int32>(ERequiredSubmixes::Main);
3566 Объявляет — USoundSubmix* MainSubmix = RequiredSubmixes[SubmixIndex];
3567 Вызывает check(MainSubmix)
3568 Возвращает *MainSubmix
```

<a id="sym-1180099"></a>

## Audio::FMixerDevice::RegisterSubmixBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3571 · function

```
void Audio::FMixerDevice::RegisterSubmixBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> InSubmixBufferListener,USoundSubmix & InSubmix)
```

AST · строки 3571–3619

```
3573 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RegisterSubmixBufferListener"), STAT_RegisterSubmixBufferListener, STATGROUP_AudioThreadCommands)
3575 Объявляет — const TWeakObjectPtr<USoundSubmix> SubmixPtr(&InSubmix);
3577 Объявляет — auto RegisterLambda = [this, InSubmixBufferListener, SubmixPtr]() { CSV_SCOPED_TIMING_STAT(Audio, RegisterSubmixBufferListener); FMixerSubmixPtr FoundSubmix = GetSubmixInstance(SubmixPtr.Get()).Pin(); const FString& ListenerName = InSubmixBufferListener->GetListenerName(); // Submix is not currently registered if (!FoundSubmix.IsValid() && SubmixPtr.IsValid()) { const FString SubmixName = SubmixPtr->GetPathName(); if (SubmixBufferListenerForceRegistrationCVar) { RegisterSoundSubmix(SubmixPtr.Get(), true /* bInit */); FoundSubmix = GetSubmixInstance(SubmixPtr.Get()).Pin(); UE_LOGF(LogAudioMixer, Warning, "Submix '%ls' force-enabled by Submix Buffer Listener '%ls' due to CVar 'au.SubmixBufferListenerForceRegistration'." "Please disable the CVar and manually ensure the submix is registered before registering the submix buffer listener.", *SubmixPtr->GetName(), *ListenerName); } else { UE_LOGF(LogAudioMixer, Display, "Submix '%ls' not currently loaded, Submix buffer listener '%ls' added to pending list.", *SubmixName, *ListenerName); if (!PendingSubmixBufferListeners.Contains(SubmixName)) { PendingSubmixBufferListeners.Add(SubmixName, TMap<FString, TSharedRef<ISubmixBufferListener, ESPMode::ThreadSafe>>()); } TMap<FString, TSharedRef<ISubmixBufferListener, ESPMode::ThreadSafe>>& PendingMap = PendingSubmixBufferListeners[SubmixName]; PendingMap.Add(ListenerName, InSubmixBufferListener); } } if (FoundSubmix.IsValid()) { FoundSubmix->RegisterBufferListener(InSubmixBufferListener); UE_LOGF(LogAudioMixer, Display, "Submix buffer listener '%ls' registered with submix '%ls'", *ListenerName, *FoundSubmix->SubmixName); } };
3617 Вызывает UE_LOGF(LogAudioMixer, Display, "Sending SubmixBufferListener '%ls' register command...", *InSubmixBufferListener->GetListenerName())
3618 Вызывает FAudioThread::RunCommandOnAudioThread(MoveTemp(RegisterLambda))
```

<a id="sym-1180100"></a>

## Audio::FMixerDevice::RegisterSubmixBufferListener::__anonf81f1fe04402

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3578 · function

```
Audio::FMixerDevice::RegisterSubmixBufferListener::__anonf81f1fe04402()
```

Лямбда AST · строки 3578–3615

```
3577 Захват лямбды — [this, InSubmixBufferListener, SubmixPtr]
3579 Вызывает CSV_SCOPED_TIMING_STAT(Audio, RegisterSubmixBufferListener)
3581 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(SubmixPtr.Get()).Pin();
3582 Объявляет — const FString& ListenerName = InSubmixBufferListener->GetListenerName();
3585 Если (!FoundSubmix.IsValid() && SubmixPtr.IsValid())
3587   Объявляет — const FString SubmixName = SubmixPtr->GetPathName();
3589   Если (SubmixBufferListenerForceRegistrationCVar)
3591     Вызывает RegisterSoundSubmix(SubmixPtr.Get(), true /* bInit */)
3592     Записывает в FoundSubmix значение GetSubmixInstance(SubmixPtr.Get()).Pin()
3594     Вызывает UE_LOGF(LogAudioMixer, Warning, "Submix '%ls' force-enabled by Submix Buffer Listener '%ls' due to CVar 'au.SubmixBufferListenerForceRegistration'." "Please disable the CVar and manually ensure the submix is registered before registering the submix buffer listener.", *SubmixPtr->GetName(), *ListenerName)
3597   Иначе
3599     Вызывает UE_LOGF(LogAudioMixer, Display, "Submix '%ls' not currently loaded, Submix buffer listener '%ls' added to pending list.", *SubmixName, *ListenerName)
3600     Если (!PendingSubmixBufferListeners.Contains(SubmixName))
3602       Вызывает PendingSubmixBufferListeners.Add(SubmixName, TMap<FString, TSharedRef<ISubmixBufferListener, ESPMode::ThreadSafe>>())
3605     Объявляет — TMap<FString, TSharedRef<ISubmixBufferListener, ESPMode::ThreadSafe>>& PendingMap = PendingSubmixBufferListeners[SubmixName];
3606     Вызывает PendingMap.Add(ListenerName, InSubmixBufferListener)
3610 Если (FoundSubmix.IsValid())
3612   Вызывает FoundSubmix->RegisterBufferListener(InSubmixBufferListener)
3613   Вызывает UE_LOGF(LogAudioMixer, Display, "Submix buffer listener '%ls' registered with submix '%ls'", *ListenerName, *FoundSubmix->SubmixName)
```

<a id="sym-1180101"></a>

## Audio::FMixerDevice::UnregisterSubmixBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3621 · function

```
void Audio::FMixerDevice::UnregisterSubmixBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> InSubmixBufferListener,USoundSubmix & InSubmix)
```

AST · строки 3621–3655

```
3623 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.UnregisterSubmixBufferListener"), STAT_UnregisterSubmixBufferListener, STATGROUP_AudioThreadCommands)
3625 Объявляет — const TWeakObjectPtr<USoundSubmix> SubmixPtr(&InSubmix);
3627 Объявляет — FString ListenerName = InSubmixBufferListener->GetListenerName();
3629 Объявляет — auto UnregisterLambda = [this, SubmixPtr, InSubmixBufferListener, ListenerName]() { CSV_SCOPED_TIMING_STAT(Audio, UnregisterSubmixBufferListener); if (SubmixPtr.IsValid()) { if (PendingSubmixBufferListeners.Contains(SubmixPtr->GetPathName())) { PendingSubmixBufferListeners[SubmixPtr->GetPathName()].Remove(InSubmixBufferListener->GetListenerName()); } } FMixerSubmixPtr FoundSubmix = GetSubmixInstance(SubmixPtr.Get()).Pin(); if (FoundSubmix.IsValid()) { UE_LOGF(LogAudioMixer, Display, "Unregistering submix buffer listener '%ls' from submix '%ls'", *ListenerName, *FoundSubmix->SubmixName); UPTRINT ListenerPtr = reinterpret_cast<UPTRINT>(&InSubmixBufferListener.Get()); FoundSubmix->UnregisterBufferListenerInternal(ListenerPtr); } else { UE_LOGF(LogAudioMixer, Display, "Submix buffer listener '%ls' not unregistered. Submix not loaded.", *ListenerName); } };
3654 Вызывает FAudioThread::RunCommandOnAudioThread(MoveTemp(UnregisterLambda))
```

<a id="sym-1180102"></a>

## Audio::FMixerDevice::UnregisterSubmixBufferListener::__anonf81f1fe04502

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3630 · function

```
Audio::FMixerDevice::UnregisterSubmixBufferListener::__anonf81f1fe04502()
```

Лямбда AST · строки 3630–3652

```
3629 Захват лямбды — [this, SubmixPtr, InSubmixBufferListener, ListenerName]
3631 Вызывает CSV_SCOPED_TIMING_STAT(Audio, UnregisterSubmixBufferListener)
3633 Если (SubmixPtr.IsValid())
3635   Если (PendingSubmixBufferListeners.Contains(SubmixPtr->GetPathName()))
3637     Вызывает PendingSubmixBufferListeners[SubmixPtr->GetPathName()].Remove(InSubmixBufferListener->GetListenerName())
3641 Объявляет — FMixerSubmixPtr FoundSubmix = GetSubmixInstance(SubmixPtr.Get()).Pin();
3642 Если (FoundSubmix.IsValid())
3644   Вызывает UE_LOGF(LogAudioMixer, Display, "Unregistering submix buffer listener '%ls' from submix '%ls'", *ListenerName, *FoundSubmix->SubmixName)
3645   Объявляет — UPTRINT ListenerPtr = reinterpret_cast<UPTRINT>(&InSubmixBufferListener.Get());
3646   Вызывает FoundSubmix->UnregisterBufferListenerInternal(ListenerPtr)
3648 Иначе
3650   Вызывает UE_LOGF(LogAudioMixer, Display, "Submix buffer listener '%ls' not unregistered. Submix not loaded.", *ListenerName)
```

<a id="sym-1180103"></a>

## Audio::FMixerDevice::FlushExtended

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3657 · function

```
void Audio::FMixerDevice::FlushExtended(UWorld * WorldToFlush,bool bClearActivatedReverb)
```

Передаёт управление QuantizedEventClockManager.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3657–3660

```
3659 Вызывает QuantizedEventClockManager.Flush()
```

<a id="sym-1180104"></a>

## Audio::FMixerDevice::MakePatch

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3662 · function

```
FPatchOutputStrongPtr Audio::FMixerDevice::MakePatch(int32 InFrames,int32 InChannels,float InGain) const
```

AST · строки 3662–3671

```
3669 Объявляет — int32 MaxSizeFrames = FMath::Max(InFrames, SourceManager->GetNumOutputFrames()), MinSizeFrames = FMath::Min(InFrames, SourceManager->GetNumOutputFrames());
3670 Возвращает MakeShared<Audio::FPatchOutput, ESPMode::ThreadSafe>(AudioMixerPatchBufferBlocks * InFrames * FMath::DivideAndRoundUp(MaxSizeFrames, MinSizeFrames) * InChannels, InGain)
```

<a id="sym-1180105"></a>

## Audio::FMixerDevice::AddPatchForSubmix

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3673 · function

```
FPatchOutputStrongPtr Audio::FMixerDevice::AddPatchForSubmix(uint32 InObjectId,float InPatchGain)
```

AST · строки 3673–3687

```
3675 Если (!ensure(IsAudioRenderingThread()))
3677   Возвращает nullptr
3680 Объявляет — FMixerSubmixPtr SubmixPtr = FindSubmixInstanceByObjectId(InObjectId);
3681 Если (SubmixPtr.IsValid())
3683   Возвращает SubmixPtr->AddPatch(InPatchGain)
3686 Возвращает nullptr
```

<a id="sym-1180106"></a>

## Audio::FMixerDevice::GetDeviceSampleRate

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3689 · function

```
int32 Audio::FMixerDevice::GetDeviceSampleRate() const
```

AST · строки 3689–3692

```
3691 Возвращает SampleRate
```

<a id="sym-1180107"></a>

## Audio::FMixerDevice::GetDeviceOutputChannels

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3694 · function

```
int32 Audio::FMixerDevice::GetDeviceOutputChannels() const
```

AST · строки 3694–3697

```
3696 Возвращает PlatformInfo.NumChannels
```

<a id="sym-1180108"></a>

## Audio::FMixerDevice::GetSourceManager

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3699 · function

```
FMixerSourceManager * Audio::FMixerDevice::GetSourceManager()
```

Возвращает результат SourceManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3699–3702

```
3701 Возвращает SourceManager.Get()
```

<a id="sym-1180109"></a>

## Audio::FMixerDevice::GetSourceManager

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3704 · function

```
const FMixerSourceManager * Audio::FMixerDevice::GetSourceManager() const
```

Возвращает результат SourceManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3704–3707

```
3706 Возвращает SourceManager.Get()
```

<a id="sym-1180110"></a>

## Audio::FMixerDevice::IsMainAudioDevice

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3709 · function

```
bool Audio::FMixerDevice::IsMainAudioDevice() const
```

AST · строки 3709–3713

```
3711 Объявляет — bool bIsMain = (this == FAudioDeviceManager::Get()->GetMainAudioDeviceRaw());
3712 Возвращает bIsMain
```

<a id="sym-1180111"></a>

## Audio::FMixerDevice::WhiteNoiseTest

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3715 · function

```
void Audio::FMixerDevice::WhiteNoiseTest(FAlignedFloatBuffer & Output)
```

AST · строки 3715–3730

```
3717 Объявляет — const int32 NumFrames = OpenStreamParams.NumFrames;
3718 Объявляет — const int32 NumChannels = PlatformInfo.NumChannels;
3720 Объявляет — static FWhiteNoise WhiteNoise;
3722 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
3724   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
3726     Объявляет — int32 Index = FrameIndex * NumChannels + ChannelIndex;
3727     Обновляет Output[Index] операцией += с WhiteNoise.Generate(DebugGeneratorAmpCVar, 0.f)
```

<a id="sym-1180112"></a>

## Audio::FMixerDevice::SineOscTest

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3732 · function

```
void Audio::FMixerDevice::SineOscTest(FAlignedFloatBuffer & Output)
```

AST · строки 3732–3769

```
3734 Объявляет — const int32 NumFrames = OpenStreamParams.NumFrames;
3735 Объявляет — const int32 NumChannels = PlatformInfo.NumChannels;
3737 Вызывает check(NumChannels > 0)
3740 Объявляет — const int32 ChannelIndex = FMath::Clamp(DebugGeneratorChannelCVar, 0, NumChannels - 1);
3742 Объявляет — static FSineOsc SineOscLeft(PlatformInfo.SampleRate, DebugGeneratorFreqCVar, DebugGeneratorAmpCVar);
3743 Объявляет — static FSineOsc SineOscRight(PlatformInfo.SampleRate, DebugGeneratorFreqCVar / 2.0f, DebugGeneratorAmpCVar);
3745 Вызывает SineOscLeft.SetFrequency(DebugGeneratorFreqCVar)
3746 Вызывает SineOscLeft.SetScale(DebugGeneratorAmpCVar)
3748 Если (!DebugGeneratorEnableCVar)
3750   Вызывает SineOscRight.SetFrequency(DebugGeneratorFreqCVar / 2.0f)
3751   Вызывает SineOscRight.SetScale(DebugGeneratorAmpCVar)
3754 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
3756   Объявляет — int32 Index = FrameIndex * NumChannels;
3758   Обновляет Output[Index + ChannelIndex] операцией += с SineOscLeft.ProcessAudio()
3761   Если (!DebugGeneratorEnableCVar)
3763     Если (NumChannels > 1 && DebugGeneratorChannelCVar == 0)
3765       Обновляет Output[Index + 1] операцией += с SineOscRight.ProcessAudio()
```

<a id="sym-1180113"></a>

## Audio::FMixerDevice::CreateSynchronizedAudioTaskQueue

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3771 · function

```
void Audio::FMixerDevice::CreateSynchronizedAudioTaskQueue(AudioTaskQueueId QueueId)
```

AST · строки 3771–3774

```
3772 Пустое тело функции.
```

<a id="sym-1180114"></a>

## Audio::FMixerDevice::DestroySynchronizedAudioTaskQueue

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3776 · function

```
void Audio::FMixerDevice::DestroySynchronizedAudioTaskQueue(AudioTaskQueueId QueueId,bool RunCurrentQueue)
```

AST · строки 3776–3779

```
3777 Пустое тело функции.
```

<a id="sym-1180115"></a>

## Audio::FMixerDevice::KickQueuedTasks

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3781 · function

```
int Audio::FMixerDevice::KickQueuedTasks(AudioTaskQueueId QueueId)
```

AST · строки 3781–3785

```
3784 Возвращает 0
```

<a id="sym-1180116"></a>

## Audio::FMixerDevice::CreateGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3787 · function

```
TUniquePtr<IAudioMixerGeneratorSource> Audio::FMixerDevice::CreateGeneratorSource(ISoundGeneratorRef InGenerator)
```

AST · строки 3787–3790

```
3789 Возвращает MakeUnique<FAudioMixerGeneratorSource>(*this, InGenerator)
```

<a id="sym-1180117"></a>

## Audio::FAudioClockTimingData::GetInterpolatedAudioClock

Source/Runtime/AudioMixer/Private/AudioMixerDevice.cpp, строка 3792 · function

```
double Audio::FAudioClockTimingData::GetInterpolatedAudioClock(const double InAudioClock,const double InAudioClockDelta) const
```

AST · строки 3792–3807

```
3794 Если (UpdateTime > 0.0)
3796   Объявляет — const double TargetClock = InAudioClock + InAudioClockDelta;
3797   Объявляет — const double CurrentDeltaSeconds = FPlatformTime::Seconds() - UpdateTime;
3798   Объявляет — const double Alpha = FMath::Clamp(CurrentDeltaSeconds / InAudioClockDelta, 0.0f, 1.0f);
3800   Объявляет — const double InterpolatedClock = FMath::Lerp(InAudioClock, TargetClock, Alpha);
3802   Возвращает InterpolatedClock
3806 Возвращает InAudioClock
```

<a id="sym-1180118"></a>

## Audio::FAudioMixerEffectsManager::FAudioMixerEffectsManager

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.cpp, строка 9 · function

```
Audio::FAudioMixerEffectsManager::FAudioMixerEffectsManager(FAudioDevice * InDevice)
```

AST · строки 9–12

```
10 Инициализирует — : FAudioEffectsManager(InDevice)
11 Пустое тело функции.
```

<a id="sym-1180119"></a>

## Audio::FAudioMixerEffectsManager::~FAudioMixerEffectsManager

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.cpp, строка 14 · function

```
Audio::FAudioMixerEffectsManager::~FAudioMixerEffectsManager()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-1180120"></a>

## Audio::FAudioMixerEffectsManager::SetReverbEffectParameters

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.cpp, строка 17 · function

```
void Audio::FAudioMixerEffectsManager::SetReverbEffectParameters(const FAudioEffectParameters & InEffectParameters)
```

AST · строки 17–53

```
19 Объявляет — FMixerDevice* MixerDevice = (FMixerDevice*)AudioDevice;
21 Объявляет — FMixerSubmixWeakPtr MasterReverbSubmix = MixerDevice->GetMasterReverbSubmix();
22 Объявляет — FMixerSubmixPtr MasterReverbSubmixPtr = MasterReverbSubmix.Pin();
24 Если (MasterReverbSubmixPtr.IsValid())
26   Объявляет — bool bReportFailure = false;
28   Объявляет — FSoundEffectSubmixPtr SoundEffectSubmix = MasterReverbSubmixPtr->GetSubmixEffect(0);
29   Если (SoundEffectSubmix.IsValid())
31     Вызывает InEffectParameters.PrintSettings()
33     Если (!SoundEffectSubmix->SupportsDefaultReverb() || !SoundEffectSubmix->SetParameters(InEffectParameters))
35       Записывает в bReportFailure значение true
37     Иначе
39       Вызывает InvalidReverbEffect.Reset()
42   Иначе
44     Записывает в bReportFailure значение true
47   Если (bReportFailure && InvalidReverbEffect != SoundEffectSubmix)
49     Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to update reverb parameters on Default Reverb Submix. Ensure first submix effect is supported type")
50     Записывает в InvalidReverbEffect значение SoundEffectSubmix
```

<a id="sym-1180121"></a>

## Audio::FAudioMixerEffectsManager::SetEQEffectParameters

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.cpp, строка 55 · function

```
void Audio::FAudioMixerEffectsManager::SetEQEffectParameters(const FAudioEffectParameters & InEffectParameters)
```

AST · строки 55–90

```
57 Объявляет — FMixerDevice* MixerDevice = (FMixerDevice*)AudioDevice;
59 Объявляет — FMixerSubmixWeakPtr MasterEQSubmix = MixerDevice->GetMasterEQSubmix();
60 Объявляет — FMixerSubmixPtr MasterEQSubmixPtr = MasterEQSubmix.Pin();
62 Если (MasterEQSubmixPtr.IsValid())
64   Объявляет — bool bReportFailure = false;
65   Объявляет — FSoundEffectSubmixPtr SoundEffectSubmix = MasterEQSubmixPtr->GetSubmixEffect(0);
66   Если (SoundEffectSubmix.IsValid())
68     Вызывает InEffectParameters.PrintSettings()
70     Если (!SoundEffectSubmix->SupportsDefaultEQ() || !SoundEffectSubmix->SetParameters(InEffectParameters))
72       Записывает в bReportFailure значение true
74     Иначе
76       Вызывает InvalidEQEffect.Reset()
79   Иначе
81     Записывает в bReportFailure значение true
84   Если (bReportFailure && InvalidEQEffect != SoundEffectSubmix)
86     Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to update EQ parameters on legacy Default EQ Submix. Ensure first submix effect is supported type")
87     Записывает в InvalidEQEffect значение SoundEffectSubmix
```

<a id="sym-1180122"></a>

## Audio::FAudioMixerEffectsManager::SetRadioEffectParameters

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.cpp, строка 92 · function

```
void Audio::FAudioMixerEffectsManager::SetRadioEffectParameters(const FAudioEffectParameters & InEffectParameters)
```

AST · строки 92–95

```
93 Пустое тело функции.
```

<a id="sym-1180123"></a>

## Audio::FAudioMixerEffectsManager::FAudioMixerEffectsManager

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.h, строка 20 · prototype

```
Audio::FAudioMixerEffectsManager::FAudioMixerEffectsManager(FAudioDevice * InDevice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180118)

<a id="sym-1180124"></a>

## Audio::FAudioMixerEffectsManager::SetReverbEffectParameters

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.h, строка 24 · prototype

```
void Audio::FAudioMixerEffectsManager::SetReverbEffectParameters(const FAudioEffectParameters & InEffectParameters)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180120)

Комментарий исходника

```
~ Begin FAudioEffectsManager
```

<a id="sym-1180125"></a>

## Audio::FAudioMixerEffectsManager::SetEQEffectParameters

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.h, строка 25 · prototype

```
void Audio::FAudioMixerEffectsManager::SetEQEffectParameters(const FAudioEffectParameters & InEffectParameters)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180121)

<a id="sym-1180126"></a>

## Audio::FAudioMixerEffectsManager::SetRadioEffectParameters

Source/Runtime/AudioMixer/Private/AudioMixerEffectsManager.h, строка 26 · prototype

```
void Audio::FAudioMixerEffectsManager::SetRadioEffectParameters(const FAudioEffectParameters & InEffectParameters)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180122)

<a id="sym-1180127"></a>

## Audio::FAudioMixerGeneratorSource::FAudioMixerGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.cpp, строка 10 · function

```
Audio::FAudioMixerGeneratorSource::FAudioMixerGeneratorSource(FMixerDevice & InMixerDevice,ISoundGeneratorRef InGenerator)
```

AST · строки 10–14

```
11 Инициализирует — : MixerDevice(InMixerDevice)
13 Записывает в SourceId значение MixerDevice.GetSourceManager()->AllocateGeneratorSource(InGenerator)
```

<a id="sym-1180128"></a>

## Audio::FAudioMixerGeneratorSource::~FAudioMixerGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.cpp, строка 16 · function

```
Audio::FAudioMixerGeneratorSource::~FAudioMixerGeneratorSource()
```

AST · строки 16–22

```
18 Если (SourceId != INDEX_NONE)
20   Вызывает MixerDevice.GetSourceManager()->FreeGeneratorSource(SourceId)
```

<a id="sym-1180129"></a>

## Audio::FAudioMixerGeneratorSource::Play

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.cpp, строка 24 · function

```
void Audio::FAudioMixerGeneratorSource::Play()
```

AST · строки 24–30

```
26 Если (SourceId != INDEX_NONE)
28   Вызывает MixerDevice.GetSourceManager()->PlayGeneratorSource(SourceId)
```

<a id="sym-1180130"></a>

## Audio::FAudioMixerGeneratorSource::Stop

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.cpp, строка 32 · function

```
void Audio::FAudioMixerGeneratorSource::Stop()
```

AST · строки 32–38

```
34 Если (SourceId != INDEX_NONE)
36   Вызывает MixerDevice.GetSourceManager()->StopGeneratorSource(SourceId)
```

<a id="sym-1180131"></a>

## Audio::FAudioMixerGeneratorSource::IsDone

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.cpp, строка 40 · function

```
bool Audio::FAudioMixerGeneratorSource::IsDone()
```

AST · строки 40–48

```
42 Если (SourceId != INDEX_NONE)
44   Возвращает MixerDevice.GetSourceManager()->IsGeneratorSourceDone(SourceId)
47 Возвращает true
```

<a id="sym-1180132"></a>

## Audio::FAudioMixerGeneratorSource::UE_NONCOPYABLE

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.h, строка 14 · prototype

```
Audio::FAudioMixerGeneratorSource::UE_NONCOPYABLE(FAudioMixerGeneratorSource)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1180133"></a>

## Audio::FAudioMixerGeneratorSource::FAudioMixerGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.h, строка 17 · prototype

```
Audio::FAudioMixerGeneratorSource::FAudioMixerGeneratorSource(FMixerDevice & InMixerDevice,ISoundGeneratorRef InGenerator)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180127)

<a id="sym-1180134"></a>

## Audio::FAudioMixerGeneratorSource::Play

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.h, строка 20 · prototype

```
void Audio::FAudioMixerGeneratorSource::Play()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180129)

<a id="sym-1180135"></a>

## Audio::FAudioMixerGeneratorSource::Stop

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.h, строка 21 · prototype

```
void Audio::FAudioMixerGeneratorSource::Stop()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180130)

<a id="sym-1180136"></a>

## Audio::FAudioMixerGeneratorSource::IsDone

Source/Runtime/AudioMixer/Private/AudioMixerGeneratorSource.h, строка 23 · prototype

```
bool Audio::FAudioMixerGeneratorSource::IsDone()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180131)

<a id="sym-1180137"></a>

## FAudioMixerModule::StartupModule

Source/Runtime/AudioMixer/Private/AudioMixerModule.cpp, строка 10 · function

```
void FAudioMixerModule::StartupModule()
```

AST · строки 10–14

```
12 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
13 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("SignalProcessing"))
```

<a id="sym-1180138"></a>

## IMPLEMENT_MODULE

Source/Runtime/AudioMixer/Private/AudioMixerModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModule,AudioMixer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1180139"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 28 · prototype

```
UE_TRACE_EVENT_BEGIN(Audio,SoundWaveStart)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1180140"></a>

## __anon8a2458c10102

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 92 · function

```
__anon8a2458c10102(const TArray<FString>& Args)
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — []
93 Если (Args.Num() > 0)
95   Объявляет — const int32 SourceFadeMin = FMath::Max(FCString::Atoi(*Args[0]), 4);
96   Записывает в AudioMixerSourceFadeMinCVar значение AlignArbitrary(SourceFadeMin, 4)
```

<a id="sym-1180141"></a>

## Audio::MixerSourcePrivate::SubmixSendStageToMixerSourceSubmixSendStage

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 116 · function

```
EMixerSourceSubmixSendStage Audio::MixerSourcePrivate::SubmixSendStageToMixerSourceSubmixSendStage(ESubmixSendStage InSendStage)
```

AST · строки 116–127

```
118 Выбор ветви — switch(InSendStage)
120   Ветка ESubmixSendStage::PreDistanceAttenuation
121     Возвращает EMixerSourceSubmixSendStage::PreDistanceAttenuation
123   Ветка ESubmixSendStage::PostDistanceAttenuation
124   Ветка default
125     Возвращает EMixerSourceSubmixSendStage::PostDistanceAttenuation
```

<a id="sym-1180142"></a>

## Audio::MixerSourcePrivate::GetSourceBusID

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 129 · function

```
int32 Audio::MixerSourcePrivate::GetSourceBusID(const TObjectPtr<USoundWave> WaveData)
```

AST · строки 129–138

```
131 Если (WaveData && WaveData->bIsSourceBus)
133   Объявляет — const TObjectPtr<USoundSourceBus> SoundSourceBus = CastChecked<USoundSourceBus>(WaveData);
134   Возвращает SoundSourceBus->AudioBus ? SoundSourceBus->AudioBus->GetUniqueID() : WaveData->GetUniqueID()
137 Возвращает INDEX_NONE
```

<a id="sym-1180143"></a>

## Audio::ModulationUtils::InitRoutedVolumeModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 143 · function

```
FSoundModulationDestinationSettings Audio::ModulationUtils::InitRoutedVolumeModulation(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationSettings с аргументами EModulationDestination::Volume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает InWaveInstance.GetEffectiveModulationSettings(EModulationDestination::Volume)
```

<a id="sym-1180144"></a>

## Audio::ModulationUtils::GetRoutedVolume

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 148 · function

```
float Audio::ModulationUtils::GetRoutedVolume(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationValue с аргументами EModulationDestination::Volume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает InWaveInstance.GetEffectiveModulationValue(EModulationDestination::Volume)
```

<a id="sym-1180145"></a>

## Audio::ModulationUtils::InitRoutedPitchModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 153 · function

```
FSoundModulationDestinationSettings Audio::ModulationUtils::InitRoutedPitchModulation(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationSettings с аргументами EModulationDestination::Pitch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает InWaveInstance.GetEffectiveModulationSettings(EModulationDestination::Pitch)
```

<a id="sym-1180146"></a>

## Audio::ModulationUtils::GetRoutedPitch

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 158 · function

```
float Audio::ModulationUtils::GetRoutedPitch(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationValue с аргументами EModulationDestination::Pitch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает InWaveInstance.GetEffectiveModulationValue(EModulationDestination::Pitch)
```

<a id="sym-1180147"></a>

## Audio::ModulationUtils::InitRoutedHighpassModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 163 · function

```
FSoundModulationDestinationSettings Audio::ModulationUtils::InitRoutedHighpassModulation(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationSettings с аргументами EModulationDestination::Highpass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает InWaveInstance.GetEffectiveModulationSettings(EModulationDestination::Highpass)
```

<a id="sym-1180148"></a>

## Audio::ModulationUtils::GetRoutedHighpass

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 168 · function

```
float Audio::ModulationUtils::GetRoutedHighpass(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationValue с аргументами EModulationDestination::Highpass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает InWaveInstance.GetEffectiveModulationValue(EModulationDestination::Highpass)
```

<a id="sym-1180149"></a>

## Audio::ModulationUtils::InitRoutedLowpassModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 173 · function

```
FSoundModulationDestinationSettings Audio::ModulationUtils::InitRoutedLowpassModulation(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationSettings с аргументами EModulationDestination::Lowpass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает InWaveInstance.GetEffectiveModulationSettings(EModulationDestination::Lowpass)
```

<a id="sym-1180150"></a>

## Audio::ModulationUtils::GetRoutedLowpass

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 178 · function

```
float Audio::ModulationUtils::GetRoutedLowpass(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound & InActiveSound)
```

Возвращает результат InWaveInstance.GetEffectiveModulationValue с аргументами EModulationDestination::Lowpass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает InWaveInstance.GetEffectiveModulationValue(EModulationDestination::Lowpass)
```

<a id="sym-1180151"></a>

## Audio::ModulationUtils::InitRoutedModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 183 · function

```
FSoundModulationDefaultSettings Audio::ModulationUtils::InitRoutedModulation(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound * InActiveSound)
```

AST · строки 183–195

```
185 Объявляет — FSoundModulationDefaultSettings Settings;
186 Если (InActiveSound)
188   Записывает в Settings.VolumeModulationDestination значение InitRoutedVolumeModulation(InWaveInstance, InWaveData, *InActiveSound)
189   Записывает в Settings.PitchModulationDestination значение InitRoutedPitchModulation(InWaveInstance, InWaveData, *InActiveSound)
190   Записывает в Settings.HighpassModulationDestination значение InitRoutedHighpassModulation(InWaveInstance, InWaveData, *InActiveSound)
191   Записывает в Settings.LowpassModulationDestination значение InitRoutedLowpassModulation(InWaveInstance, InWaveData, *InActiveSound)
194 Возвращает Settings
```

<a id="sym-1180152"></a>

## Audio::ModulationUtils::UpdateRoutedModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 197 · function

```
FSoundModulationDefaultRoutingSettings Audio::ModulationUtils::UpdateRoutedModulation(const FWaveInstance & InWaveInstance,const USoundWave & InWaveData,const FActiveSound * InActiveSound)
```

AST · строки 197–210

```
199 Объявляет — FSoundModulationDefaultRoutingSettings NewRouting;
201 Если (InActiveSound)
203   Записывает в NewRouting.VolumeModulationDestination значение InitRoutedVolumeModulation(InWaveInstance, InWaveData, *InActiveSound)
204   Записывает в NewRouting.PitchModulationDestination значение InitRoutedPitchModulation(InWaveInstance, InWaveData, *InActiveSound)
205   Записывает в NewRouting.HighpassModulationDestination значение InitRoutedHighpassModulation(InWaveInstance, InWaveData, *InActiveSound)
206   Записывает в NewRouting.LowpassModulationDestination значение InitRoutedLowpassModulation(InWaveInstance, InWaveData, *InActiveSound)
209 Возвращает NewRouting
```

<a id="sym-1180153"></a>

## Audio::FMixerSource::FMixerSource

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 214 · function

```
Audio::FMixerSource::FMixerSource(FAudioDevice * InAudioDevice)
```

AST · строки 214–239

```
215 Инициализирует — : FSoundSource(InAudioDevice) , MixerDevice(static_cast<FMixerDevice*>(InAudioDevice)) , MixerBuffer(nullptr) , MixerSourceVoice(nullptr) , bBypassingSubmixModulation(false) , bPreviousBusEnablement(false) , bPreviousBaseSubmixEnablement(false) , PreviousAzimuth(-1.0f) , PreviousPlaybackPercent(0.0f) , InitializationState(EMixerSourceInitializationState::NotInitialized) , bPlayedCachedBuffer(false) , bPlaying(false) , bLoopCallback(false) , bIsDone(false) , bIsEffectTailsDone(false) , bIsPlayingEffectTails(false) , bEditorWarnedChangedSpatialization(false) , bIs3D(false) , bDebugMode(false) , bIsVorbis(false) , bIsStoppingVoicesEnabled(InAudioDevice->IsStoppingVoicesEnabled()) , bSendingAudioToBuses(false) , bPrevAllowedSpatializationSetting(false)
238 Пустое тело функции.
```

<a id="sym-1180154"></a>

## Audio::FMixerSource::~FMixerSource

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 241 · function

```
Audio::FMixerSource::~FMixerSource()
```

Передаёт управление FreeResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает FreeResources()
```

<a id="sym-1180155"></a>

## Audio::FMixerSource::Is3D

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 246 · function

```
bool Audio::FMixerSource::Is3D(const FSoundBuffer * SoundBuffer) const
```

AST · строки 246–275

```
249 Если (!WaveInstance->GetUseSpatialization())
251   Возвращает false
255 Если (UseObjectBasedSpatialization())
257   Возвращает false
262 Если (AudioLink.IsValid())
264   Возвращает true
268 Если (SoundBuffer->NumChannels > 2)
270   Возвращает false
274 Возвращает true
```

<a id="sym-1180156"></a>

## Audio::FMixerSource::Init

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 277 · function

```
bool Audio::FMixerSource::Init(FWaveInstance * InWaveInstance)
```

AST с фрагментами · строки 277–686

```
279 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(AudioMixerSource::Init)
280 Вызывает AUDIO_MIXER_CHECK(MixerBuffer)
281 Вызывает AUDIO_MIXER_CHECK(MixerBuffer->IsRealTimeSourceReady())
284 Вызывает AUDIO_MIXER_CHECK(WaveInstance && WaveInstance == InWaveInstance)
285 Вызывает AUDIO_MIXER_CHECK(WaveInstance->WaveData)
286 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
288 Вызывает FSoundSource::InitCommon()
290 Записывает в NumChannels значение WaveInstance->WaveData->NumChannels
291 Если (!ensure(InWaveInstance))
293   Возвращает false
296 Объявляет — USoundWave* WaveData = WaveInstance->WaveData;
297 Вызывает check(WaveData)
299 Если (WaveData->NumChannels == 0)
301   Вызывает UE_LOGF(LogAudioMixer, Warning, "Soundwave %ls has invalid compressed data.", *(WaveData->GetName()))
302   Вызывает FreeResources()
303   Возвращает false
307 Объявляет — int32 NumFrames = INDEX_NONE;
308 Если (WaveData->DecompressionType != DTYPE_Procedural)
310   Вызывает check(!WaveData->RawPCMData || WaveData->RawPCMDataSize)
311   Объявляет — const int32 NumBytes = WaveData->RawPCMDataSize;
312   Если (NumChannels > 0)
314     Записывает в NumFrames значение NumBytes / (WaveData->NumChannels * sizeof(int16))
319 Вызывает PreviousSubmixResolved.Reset()
320 Записывает в bPreviousBusEnablement значение false
321 Записывает в bPreviousBaseSubmixEnablement значение false
322 Записывает в PreviousAzimuth значение -1.f
323 Записывает в PreviousPlaybackPercent значение 0.f
324 Вызывает PreviousSubmixSends.Reset()
327 Записывает в bIsVorbis значение WaveData->bDecompressedFromOgg
329 Записывает в bIsStoppingVoicesEnabled значение AudioDevice->IsStoppingVoicesEnabled()
331 Записывает в bIsStopping значение false
332 Записывает в bIsEffectTailsDone значение true
333 Записывает в bIsDone значение false
335 Записывает в bBypassingSubmixModulation значение false
337 Объявляет — FSoundBuffer* SoundBuffer = static_cast<FSoundBuffer*>(MixerBuffer);
338 Если (SoundBuffer->NumChannels > 0)
340   Вызывает CSV_SCOPED_TIMING_STAT(Audio, InitSources)
341   Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioSourceInitTime)
343   Вызывает AUDIO_MIXER_CHECK(MixerDevice)
344   Записывает в MixerSourceVoice значение MixerDevice->GetMixerSourceVoice()
345   Если (!MixerSourceVoice)
347     Вызывает FreeResources()
348     Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to get a mixer source voice for sound %ls.", *InWaveInstance->GetName())
349     Возвращает false
353   Объявляет — FMixerSourceVoiceInitParams InitParams;
354   Записывает в InitParams.SourceListener значение this
355   Записывает в InitParams.NumInputChannels значение WaveData->NumChannels
356   Записывает в InitParams.NumInputFrames значение NumFrames
357   Записывает в InitParams.SourceVoice значение MixerSourceVoice
358   Записывает в InitParams.bUseHRTFSpatialization значение UseObjectBasedSpatialization()
361   Записывает в InitParams.bIsExternalSend значение MixerDevice->GetCurrentSpatializationPluginInterfaceInfo().bSpatializationIsExternalSend
362   Записывает в InitParams.bIsSoundfield значение WaveInstance->bIsAmbisonics && (WaveData->NumChannels == 4)
364   Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
365   Записывает в InitParams.ModulationSettings значение ModulationUtils::InitRoutedModulation(*WaveInstance, *WaveData, ActiveSound)
368   Если (WaveInstance->QuantizedRequestData)
370     Записывает в InitParams.QuantizedRequestData значение *WaveInstance->QuantizedRequestData
373   Если (WaveInstance->bIsAmbisonics && (WaveData->NumChannels != 4))
375     Вызывает UE_LOGF(LogAudioMixer, Warning, "Sound wave %ls was flagged as being ambisonics but had a channel count of %d. Currently the audio engine only supports FOA sources that have four channels.", *InWaveInstance->GetName(), WaveData->NumChannels)
377   Если (ActiveSound)
379     Записывает в InitParams.AudioComponentUserID значение WaveInstance->ActiveSound->GetAudioComponentUserID()
380     Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
381       Если (InitParams.AudioComponentUserID.IsNone())
383         Записывает в InitParams.AudioComponentUserID значение ActiveSound->GetSound()->GetFName()
387     Записывает в InitParams.AudioComponentID значение WaveInstance->ActiveSound->GetAudioComponentID()
390   Записывает в InitParams.EnvelopeFollowerAttackTime значение WaveInstance->EnvelopeFollowerAttackTime
391   Записывает в InitParams.EnvelopeFollowerReleaseTime значение WaveInstance->EnvelopeFollowerReleaseTime
393   Записывает в InitParams.SourceEffectChainId значение 0
395   Записывает в InitParams.SourceBufferListener значение WaveInstance->SourceBufferListener
396   Записывает в InitParams.bShouldSourceBufferListenerZeroBuffer значение WaveInstance->bShouldSourceBufferListenerZeroBuffer
398   Если (WaveInstance->bShouldUseAudioLink || bForceAudioLinkOnAllSourcesCVAr)
400     Если (IAudioLinkFactory* LinkFactory = MixerDevice->GetAudioLinkFactory())
402       Объявляет — IAudioLinkFactory::FAudioLinkSourcePushedCreateArgs CreateArgs;
403       Если (WaveInstance->AudioLinkSettingsOverride)
405         Записывает в CreateArgs.Settings значение WaveInstance->AudioLinkSettingsOverride->GetProxy()
407       Иначе
409         Записывает в CreateArgs.Settings значение GetDefault<UAudioLinkSettingsAbstract>(LinkFactory->GetSettingsClass())->GetProxy()
412       Записывает в CreateArgs.OwnerName значение *WaveInstance->GetName()
413       Записывает в CreateArgs.NumChannels значение SoundBuffer->NumChannels
414       Записывает в CreateArgs.NumFramesPerBuffer значение MixerDevice->GetBufferLength()
415       Записывает в CreateArgs.SampleRate значение MixerDevice->GetSampleRate()
416       Записывает в CreateArgs.TotalNumFramesInSource значение NumTotalFrames
417       Записывает в AudioLink значение LinkFactory->CreateSourcePushedAudioLink(CreateArgs)
418       Записывает в InitParams.AudioLink значение AudioLink
423   Записывает в InitParams.bIsVorbis значение bIsVorbis
429   Записывает в InitParams.SourceEffectChainMaxSupportedChannels значение WaveInstance->SourceEffectChain ? WaveInstance->SourceEffectChain->GetSupportedChannelCount() : USoundEffectSourcePreset::DefaultSupportedChannels
433   Если (InitParams.NumInputChannels <= InitParams.SourceEffectChainMaxSupportedChannels)
435     Если (WaveInstance->SourceEffectChain)
437       Записывает в InitParams.SourceEffectChainId значение WaveInstance->SourceEffectChain->GetUniqueID()
439       Цикл — for (int32 i = 0; i < WaveInstance->SourceEffectChain->Chain.Num(); ++i)
441         Вызывает InitParams.SourceEffectChain.Add(WaveInstance->SourceEffectChain->Chain[i])
442         Записывает в InitParams.bPlayEffectChainTails значение WaveInstance->SourceEffectChain->bPlayEffectChainTails
447     Если (InitParams.bPlayEffectChainTails)
449       Записывает в bIsEffectTailsDone значение false
453     Если (WaveData->bIsSourceBus)
456       Объявляет — USoundSourceBus* SoundSourceBus = CastChecked<USoundSourceBus>(WaveData);
459       Если (SoundSourceBus->AudioBus)
461         Записывает в InitParams.AudioBusId значение SoundSourceBus->AudioBus->GetUniqueID()
462         Записывает в InitParams.AudioBusChannels значение (int32)SoundSourceBus->AudioBus->GetNumChannels()
463         Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
464           Записывает в InitParams.AudioBusName значение SoundSourceBus->AudioBus->GetPathName()
467       Иначе
469         Записывает в InitParams.AudioBusId значение WaveData->GetUniqueID()
470         Записывает в InitParams.AudioBusChannels значение WaveData->NumChannels
471         Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
472           Записывает в InitParams.AudioBusName значение WaveData->GetPathName()
476       Если (!WaveData->IsLooping())
478         Записывает в InitParams.SourceBusDuration значение WaveData->GetDuration()
485   Записывает в InitParams.bEnableBusSends значение WaveInstance->bEnableBusSends
486   Записывает в InitParams.bEnableBaseSubmix значение WaveInstance->bEnableBaseSubmix && !bForceAudioLinkOnAllSourcesCVAr
487   Записывает в InitParams.bEnableSubmixSends значение WaveInstance->bEnableSubmixSends
488   Записывает в InitParams.bHasAttenuationSubmixSends значение WaveInstance->AttenuationSubmixSends.Num() > 0
489   Записывает в InitParams.PlayOrder значение WaveInstance->GetPlayOrder()
490   Записывает в InitParams.ActiveSoundPlayOrder значение WaveInstance->ActiveSound != nullptr ? WaveInstance->ActiveSound->GetPlayOrder() : INDEX_NONE
491   Записывает в bPreviousBusEnablement значение WaveInstance->bEnableBusSends
492   Вызывает DynamicBusSendInfos.Reset()
494   Вызывает SetupBusData(InitParams.AudioBusSends, InitParams.bEnableBusSends)
500   Если (!(InitParams.bUseHRTFSpatialization && InitParams.bIsExternalSend))
502     Объявляет — FMixerSubmixWeakPtr SubmixPtr;
504     Если (WaveInstance->SoundSubmix)
506       Записывает в SubmixPtr значение MixerDevice->GetSubmixInstance(WaveInstance->SoundSubmix)
508     Иначе
511       Записывает в SubmixPtr значение MixerDevice->GetBaseDefaultSubmix()
514     Объявляет — FMixerSourceSubmixSend SubmixSend;
515     Записывает в SubmixSend.Submix значение SubmixPtr
516     Записывает в SubmixSend.SubmixSendStage значение EMixerSourceSubmixSendStage::PostDistanceAttenuation
517     Записывает в SubmixSend.SendLevel значение InitParams.bEnableBaseSubmix
518     Записывает в SubmixSend.bIsMainSend значение true
519     Записывает в SubmixSend.SoundfieldFactory значение MixerDevice->GetFactoryForSubmixInstance(SubmixSend.Submix)
520     Вызывает InitParams.SubmixSends.Add(SubmixSend)
521     Записывает в bPreviousBaseSubmixEnablement значение InitParams.bEnableBaseSubmix
523   Иначе
528     Объявляет — FMixerSubmixWeakPtr SubmixWeakPtr = MixerDevice->GetSubmixInstance(WaveInstance->SoundSubmix);
530     Если (FMixerSubmixPtr SubmixPtr = SubmixWeakPtr.Pin())
532       Если ((SubmixPtr->IsSoundfieldSubmix() || SubmixPtr->IsSoundfieldEndpointSubmix()))
534         Вызывает UE_LOGF(LogAudioMixer, Warning, "Ignoring soundfield Base Submix destination being set on SoundWave (%ls) because spatialization method is set to Binaural." , *InWaveInstance->GetName())
538       Записывает в bBypassingSubmixModulation значение true
543   Перебор — for (FSoundSubmixSendInfo& SendInfo : WaveInstance->SoundSubmixSends)
545     Если (SendInfo.SoundSubmix != nullptr)
547       Объявляет — FMixerSourceSubmixSend SubmixSend;
548       Записывает в SubmixSend.Submix значение MixerDevice->GetSubmixInstance(SendInfo.SoundSubmix)
550       Записывает в SubmixSend.SubmixSendStage значение EMixerSourceSubmixSendStage::PostDistanceAttenuation
551       Если (SendInfo.SendStage == ESubmixSendStage::PreDistanceAttenuation)
553         Записывает в SubmixSend.SubmixSendStage значение EMixerSourceSubmixSendStage::PreDistanceAttenuation
555       Если (!WaveInstance->bEnableSubmixSends)
557         Записывает в SubmixSend.SendLevel значение 0.0f
559       Иначе
561         Записывает в SubmixSend.SendLevel значение SendInfo.SendLevel
564       Записывает в SubmixSend.bIsMainSend значение false
565       Записывает в SubmixSend.SoundfieldFactory значение MixerDevice->GetFactoryForSubmixInstance(SubmixSend.Submix)
566       Записывает в SubmixSend.Filter значение FSendFilterSettings(SendInfo.bEnableLPFCutoff != 0, SendInfo.bEnableHPFCutoff != 0, SendInfo.LPFCutoff, SendInfo.HPFCutoff)
568       Вызывает InitParams.SubmixSends.Add(SubmixSend)
573   Перебор — for (FMixerSourceSubmixSend& Send : InitParams.SubmixSends)
575     Объявляет — FMixerSubmixPtr SubmixPtr = Send.Submix.Pin();
576     Если (SubmixPtr.IsValid())
578       Объявляет — FRWScopeLock Lock(ChannelMapLock, SLT_Write);
579       Вызывает ChannelMap.Reset()
584   Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
585     Записывает в InitParams.DebugName значение WaveInstance->GetName()
587     Объявляет — bool bIsDebug = false;
588     Объявляет — FString WaveInstanceName = WaveInstance->GetName();
589     Объявляет — FString TestName = GEngine->GetAudioDeviceManager()->GetDebugger().GetAudioMixerDebugSoundName();
590     Если (!TestName.IsEmpty() && WaveInstanceName.Contains(TestName))
592       Записывает в bDebugMode значение true
593       Записывает в InitParams.bIsDebugMode значение bDebugMode
597   Вызывает UE_CLOGF(Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::Init Name=%ls,BufferType=%d,CachedRealtimeFirstBuffer=0x%p",*WaveInstance->GetName(), (int32)MixerBuffer->GetType(),WaveData->CachedRealtimeFirstBuffer)
602   Записывает в bIs3D значение Is3D(SoundBuffer)
605   Записывает в InitParams.bIs3D значение bIs3D
608   Записывает в InitParams.SpatializationPluginSettings значение UseSpatializationPlugin() ? WaveInstance->SpatializationPluginSettings : nullptr
611   Записывает в InitParams.OcclusionPluginSettings значение UseOcclusionPlugin() ? WaveInstance->OcclusionPluginSettings : nullptr
614   Записывает в InitParams.ReverbPluginSettings значение UseReverbPlugin() ? WaveInstance->ReverbPluginSettings : nullptr
617   Записывает в InitParams.SourceDataOverridePluginSettings значение UseSourceDataOverridePlugin() ? WaveInstance->SourceDataOverridePluginSettings : nullptr
620   Вызывает MixerBuffer->InitSampleRate(WaveData->GetSampleRateForCurrentPlatform())
621   Вызывает MixerBuffer->InitNumFrames(WaveData->GetNumFrames())
624   Объявляет — EBufferType::Type BufferType = MixerBuffer->GetType();
625   Если (BufferType == EBufferType::PCM || BufferType == EBufferType::PCMPreview)
627     Объявляет — FRawPCMDataBuffer RawPCMDataBuffer;
628     Вызывает MixerBuffer->GetPCMData(&RawPCMDataBuffer.Data, &RawPCMDataBuffer.DataSize)
629     Вызывает MixerSourceBuffer->SetPCMData(RawPCMDataBuffer)
631   Ветка препроцессора — #if PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS > 0
632     Объявляет — else if (BufferType == EBufferType::PCMRealTime || BufferType == EBufferType::Streaming)
634     Если (WaveData->CachedRealtimeFirstBuffer)
636       Объявляет — const uint32 NumPrecacheSamples = (uint32)(WaveData->NumPrecacheFrames * WaveData->NumChannels);
637       Объявляет — const uint32 BufferSize = NumPrecacheSamples * sizeof(int16) * PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS;
639       Объявляет — TArray<uint8> PrecacheBufferCopy;
640       Вызывает PrecacheBufferCopy.AddUninitialized(BufferSize)
642       Вызывает FMemory::Memcpy(PrecacheBufferCopy.GetData(), WaveData->CachedRealtimeFirstBuffer, BufferSize)
644       Вызывает MixerSourceBuffer->SetCachedRealtimeFirstBuffers(MoveTemp(PrecacheBufferCopy))
650   Объявляет — ICompressedAudioInfo* Decoder = MixerBuffer->GetDecompressionState(true);
651   Вызывает MixerSourceBuffer->SetDecoder(Decoder)
654   Записывает в InitParams.MixerSourceBuffer значение MixerSourceBuffer
655   Записывает в MixerSourceBuffer значение nullptr
657   Вызывает UE_LOGF(LogAudioMixer, Verbose, "Initializing mixer source voice: %ls", *InWaveInstance->GetName())
658   Если (MixerSourceVoice->Init(InitParams))
661     Если (AudioDevice->SourceDataOverridePluginInterface)
663       Объявляет — uint32 SourceId = MixerSourceVoice->GetSourceId();
664       Вызывает AudioDevice->SourceDataOverridePluginInterface->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.SourceDataOverridePluginSettings)
667     Записывает в InitializationState значение EMixerSourceInitializationState::Initialized
669     Вызывает Update()
671     Возвращает true
673   Иначе
675     Записывает в InitializationState значение EMixerSourceInitializationState::NotInitialized
676     Вызывает UE_LOGF(LogAudioMixer, Warning, "Failed to initialize mixer source voice '%ls'.", *InWaveInstance->GetName())
679 Иначе
681   Вызывает UE_LOGF(LogAudioMixer, Warning, "Num channels was 0 for sound buffer '%ls'.", *InWaveInstance->GetName())
684 Вызывает FreeResources()
685 Возвращает false
```

<a id="sym-1180157"></a>

## Audio::FMixerSource::SetupBusData

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 688 · function

```
void Audio::FMixerSource::SetupBusData(TArray<FInitAudioBusSend> * OutAudioBusSends,bool bEnableBusSends)
```

AST · строки 688–809

```
690 Цикл — for (int32 BusSendType = 0; BusSendType < (int32)EBusSendType::Count; ++BusSendType)
693   Перебор — for (FSoundSourceBusSendInfo& SendInfo : WaveInstance->BusSends[BusSendType])
696     Объявляет — auto SetupBusSend = [this](TArray<FInitAudioBusSend>* AudioBusSends, const FSoundSourceBusSendInfo& InSendInfo, int32 InBusSendType, uint32 InBusId, bool bEnableBusSends, int32 InBusChannels, const FString& InBusName) { FInitAudioBusSend BusSend; BusSend.AudioBusId = InBusId; BusSend.BusChannels = InBusChannels; #if ENABLE_AUDIO_DEBUG BusSend.AudioBusName = InBusName; #endif // ENABLE_AUDIO_DEBUG if(bEnableBusSends) { BusSend.SendLevel = InSendInfo.SendLevel; } else { BusSend.SendLevel = 0; } BusSend.Filter = FSendFilterSettings(InSendInfo.bEnableLPFCutoff != 0, InSendInfo.bEnableHPFCutoff != 0, InSendInfo.LPFCutoff, InSendInfo.HPFCutoff); if (AudioBusSends) { AudioBusSends[InBusSendType].Add(BusSend); } FDynamicBusSendInfo NewDynamicBusSendInfo; NewDynamicBusSendInfo.SendLevel = InSendInfo.SendLevel; NewDynamicBusSendInfo.BusId = BusSend.AudioBusId; #if ENABLE_AUDIO_DEBUG NewDynamicBusSendInfo.BusName = BusSend.AudioBusName; #endif // ENABLE_AUDIO_DEBUG NewDynamicBusSendInfo.BusSendLevelControlMethod = InSendInfo.SourceBusSendLevelControlMethod; NewDynamicBusSendInfo.BusSendType = (EBusSendType)InBusSendType; NewDynamicBusSendInfo.MinSendLevel = InSendInfo.MinSendLevel; NewDynamicBusSendInfo.MaxSendLevel = InSendInfo.MaxSendLevel; NewDynamicBusSendInfo.MinSendDistance = InSendInfo.MinSendDistance; NewDynamicBusSendInfo.MaxSendDistance = InSendInfo.MaxSendDistance; NewDynamicBusSendInfo.CustomSendLevelCurve = InSendInfo.CustomSendLevelCurve; NewDynamicBusSendInfo.Filter = FSendFilterSettings(InSendInfo.bEnableLPFCutoff != 0, InSendInfo.bEnableHPFCutoff != 0, InSendInfo.LPFCutoff, InSendInfo.HPFCutoff); // Copy the bus SourceBusSendInfo structs to a local copy so we can update it in the update tick bool bIsNew = true; for (FDynamicBusSendInfo& BusSendInfo : DynamicBusSendInfos) { if (BusSendInfo.BusId == NewDynamicBusSendInfo.BusId) { // Detect filter param changes before overwriting so the dirty-check can dispatch them. const bool bFilteringChanged = BusSendInfo.Filter.HasChanged(NewDynamicBusSendInfo.Filter); BusSendInfo = NewDynamicBusSendInfo; BusSendInfo.bFilterStateChanged |= bFilteringChanged; BusSendInfo.bIsInit = false; bIsNew = false; break; } } if (bIsNew) { DynamicBusSendInfos.Add(NewDynamicBusSendInfo); } // Flag that we're sending audio to buses so we can check for updates to send levels bSendingAudioToBuses = true; };
764     Если (SendInfo.SoundSourceBus)
766       Объявляет — uint32 BusId;
767       Объявляет — int32 BusChannels;
768       Объявляет — FString BusName;
771       Если (SendInfo.SoundSourceBus->AudioBus)
773         Записывает в BusId значение SendInfo.SoundSourceBus->AudioBus->GetUniqueID()
774         Записывает в BusChannels значение (int32)SendInfo.SoundSourceBus->AudioBus->GetNumChannels()
775         Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
776           Записывает в BusName значение SendInfo.SoundSourceBus->AudioBus.GetPathName()
779       Иначе
782         Записывает в BusId значение SendInfo.SoundSourceBus->GetUniqueID()
783         Записывает в BusChannels значение SendInfo.SoundSourceBus->NumChannels
784         Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
785           Записывает в BusName значение SendInfo.SoundSourceBus->GetPathName()
790       Вызывает SetupBusSend(OutAudioBusSends, SendInfo, BusSendType, BusId, bEnableBusSends, BusChannels, BusName)
793     Если (SendInfo.AudioBus)
796       Объявляет — uint32 BusId = SendInfo.AudioBus->GetUniqueID();
797       Объявляет — int32 BusChannels = (int32)SendInfo.AudioBus->AudioBusChannels + 1;
798       Объявляет — FString BusName;
800       Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
801         Записывает в BusName значение SendInfo.AudioBus->GetPathName()
805       Вызывает SetupBusSend(OutAudioBusSends, SendInfo, BusSendType, BusId, bEnableBusSends, BusChannels, BusName)
```

<a id="sym-1180158"></a>

## Audio::FMixerSource::SetupBusData::__anon8a2458c10202

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 697 · function

```
Audio::FMixerSource::SetupBusData::__anon8a2458c10202(TArray<FInitAudioBusSend>* AudioBusSends, const FSoundSourceBusSendInfo& InSendInfo, int32 InBusSendType, uint32 InBusId, bool bEnableBusSends, int32 InBusChannels, const FString& InBusName)
```

Лямбда AST · строки 697–761

```
696 Захват лямбды — [this]
698 Объявляет — FInitAudioBusSend BusSend;
699 Записывает в BusSend.AudioBusId значение InBusId
700 Записывает в BusSend.BusChannels значение InBusChannels
701 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
702   Записывает в BusSend.AudioBusName значение InBusName
705 Если (bEnableBusSends)
707   Записывает в BusSend.SendLevel значение InSendInfo.SendLevel
709 Иначе
711   Записывает в BusSend.SendLevel значение 0
714 Записывает в BusSend.Filter значение FSendFilterSettings(InSendInfo.bEnableLPFCutoff != 0, InSendInfo.bEnableHPFCutoff != 0, InSendInfo.LPFCutoff, InSendInfo.HPFCutoff)
717 Если (AudioBusSends)
719   Вызывает AudioBusSends[InBusSendType].Add(BusSend)
722 Объявляет — FDynamicBusSendInfo NewDynamicBusSendInfo;
723 Записывает в NewDynamicBusSendInfo.SendLevel значение InSendInfo.SendLevel
724 Записывает в NewDynamicBusSendInfo.BusId значение BusSend.AudioBusId
725 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
726   Записывает в NewDynamicBusSendInfo.BusName значение BusSend.AudioBusName
728 Записывает в NewDynamicBusSendInfo.BusSendLevelControlMethod значение InSendInfo.SourceBusSendLevelControlMethod
729 Записывает в NewDynamicBusSendInfo.BusSendType значение (EBusSendType)InBusSendType
730 Записывает в NewDynamicBusSendInfo.MinSendLevel значение InSendInfo.MinSendLevel
731 Записывает в NewDynamicBusSendInfo.MaxSendLevel значение InSendInfo.MaxSendLevel
732 Записывает в NewDynamicBusSendInfo.MinSendDistance значение InSendInfo.MinSendDistance
733 Записывает в NewDynamicBusSendInfo.MaxSendDistance значение InSendInfo.MaxSendDistance
734 Записывает в NewDynamicBusSendInfo.CustomSendLevelCurve значение InSendInfo.CustomSendLevelCurve
735 Записывает в NewDynamicBusSendInfo.Filter значение FSendFilterSettings(InSendInfo.bEnableLPFCutoff != 0, InSendInfo.bEnableHPFCutoff != 0, InSendInfo.LPFCutoff, InSendInfo.HPFCutoff)
739 Объявляет — bool bIsNew = true;
740 Перебор — for (FDynamicBusSendInfo& BusSendInfo : DynamicBusSendInfos)
742   Если (BusSendInfo.BusId == NewDynamicBusSendInfo.BusId)
745     Объявляет — const bool bFilteringChanged = BusSendInfo.Filter.HasChanged(NewDynamicBusSendInfo.Filter);
746     Записывает в BusSendInfo значение NewDynamicBusSendInfo
747     Обновляет BusSendInfo.bFilterStateChanged операцией |= с bFilteringChanged
748     Записывает в BusSendInfo.bIsInit значение false
749     Записывает в bIsNew значение false
750     Выходит из ближайшего цикла или switch — break;
754 Если (bIsNew)
756   Вызывает DynamicBusSendInfos.Add(NewDynamicBusSendInfo)
760 Записывает в bSendingAudioToBuses значение true
```

<a id="sym-1180159"></a>

## Audio::FMixerSource::Update

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 811 · function

```
void Audio::FMixerSource::Update()
```

AST · строки 811–884

```
813 Вызывает CSV_SCOPED_TIMING_STAT(Audio, UpdateSources)
814 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioUpdateSources)
816 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
818 Если (!WaveInstance || !MixerSourceVoice || Paused || InitializationState == EMixerSourceInitializationState::NotInitialized)
820   Завершает вызов без значения
823 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FMixerSource::Update)
826 Если (!WaveInstance->WaveData)
828   Вызывает StopNow()
829   Завершает вызов без значения
832 Операция — ++TickCount
834 Вызывает UE_CLOGF(Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::Update, Name=%ls, StartTime=%.2f bProcedural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, MixerSourceBufferValid=%ls, TickCount=%d", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer,ToCStr(LexToString(MixerSourceBuffer.IsValid())), TickCount)
840 Если (AudioDevice->SourceDataOverridePluginInterface && WaveInstance->bEnableSourceDataOverride)
842   Объявляет — uint32 SourceId = MixerSourceVoice->GetSourceId();
843   Объявляет — int32 ListenerIndex = WaveInstance->ActiveSound->GetClosestListenerIndex();
845   Объявляет — FTransform ListenerTransform;
846   Вызывает AudioDevice->GetListenerTransform(ListenerIndex, ListenerTransform)
848   Вызывает AudioDevice->SourceDataOverridePluginInterface->GetSourceDataOverrides(SourceId, ListenerTransform, WaveInstance)
852 Если (bIs3D && AudioLink.IsValid())
854   Объявляет — IAudioLinkSourcePushed::FOnUpdateWorldStateParams Params;
855   Записывает в Params.WorldTransform значение WaveInstance->ActiveSound->Transform
856   Вызывает AudioLink->OnUpdateWorldState(Params)
859 Вызывает UpdateModulation()
861 Вызывает UpdatePitch()
863 Вызывает UpdateVolume()
865 Вызывает UpdateSpatialization()
867 Вызывает UpdateEffects()
869 Вызывает UpdateSourceBusSends()
871 Вызывает UpdateChannelMaps()
873 Вызывает UpdateRelativeRenderCost()
875 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
876   Вызывает UpdateCPUCoreUtilization()
878   Вызывает Audio::FAudioDebugger::DrawDebugInfo(*this)
881 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
882   Вызывает UpdateIsAlivePingTraceMessage()
```

<a id="sym-1180160"></a>

## Audio::FMixerSource::PrepareForInitialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 886 · function

```
bool Audio::FMixerSource::PrepareForInitialization(FWaveInstance * InWaveInstance)
```

AST · строки 886–1009

```
888 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
890 Если (!ensure(InWaveInstance))
892   Возвращает false
896 Если (InWaveInstance->OutputTarget == EAudioOutputTarget::Controller)
898   Возвращает false
901 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(AudioMixerSource::PrepareForInitialization)
904 Записывает в InitializationState значение EMixerSourceInitializationState::Initializing
907 Записывает в bEditorWarnedChangedSpatialization значение false
909 Объявляет — const bool bIsSeeking = InWaveInstance->StartTime > 0.0f;
911 Вызывает check(InWaveInstance)
912 Вызывает check(AudioDevice)
914 Вызывает check(!MixerBuffer)
915 Записывает в MixerBuffer значение FMixerBuffer::Init(AudioDevice, InWaveInstance->WaveData, bIsSeeking /* bForceRealtime */)
917 Если (!MixerBuffer)
919   Вызывает FreeResources()
920   Возвращает false
925 Вызывает check(InWaveInstance->WaveData)
926 Объявляет — USoundWave& SoundWave = *InWaveInstance->WaveData;
928 Записывает в WaveInstance значение InWaveInstance
930 Записывает в LPFFrequency значение MAX_FILTER_FREQUENCY
932 Записывает в HPFFrequency значение 0.0f
934 Записывает в bIsDone значение false
937 Если (SoundWave.Duration > 0.0f)
939   Если (!SoundWave.bIsSourceBus)
941     Записывает в NumTotalFrames значение SoundWave.Duration * SoundWave.GetSampleRateForCurrentPlatform()
942     Вызывает check(NumTotalFrames > 0)
944   Иначе
944     Если (!SoundWave.IsLooping())
946       Записывает в NumTotalFrames значение SoundWave.Duration * AudioDevice->GetSampleRate()
947       Вызывает check(NumTotalFrames > 0)
950   Записывает в StartFrame значение FMath::Clamp<int32>((InWaveInstance->StartTime / SoundWave.Duration) * NumTotalFrames, 0, NumTotalFrames)
953 Вызывает check(!MixerSourceBuffer.IsValid())
956 Объявляет — uint64 InstanceID = 0;
957 Объявляет — uint32 PlayOrder = 0;
958 Объявляет — bool bActiveSoundIsPreviewSound = false;
959 Объявляет — TArray<FAudioParameter> DefaultParameters;
960 Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
961 Если (ActiveSound)
963   Записывает в InstanceID значение ActiveSound->GetAudioComponentID()
964   Записывает в PlayOrder значение ActiveSound->GetPlayOrder()
965   Записывает в bActiveSoundIsPreviewSound значение ActiveSound->bIsPreviewSound
966   Если (Audio::IParameterTransmitter* Transmitter = ActiveSound->GetTransmitter())
970     Вызывает Transmitter->CopyParameters(DefaultParameters)
971     Вызывает SoundWave.InitParameters(DefaultParameters)
975 Объявляет — FMixerSourceBufferInitArgs BufferInitArgs;
976 Записывает в BufferInitArgs.AudioDeviceID значение AudioDevice->DeviceID
977 Записывает в BufferInitArgs.AudioComponentID значение InstanceID
978 Записывает в BufferInitArgs.InstanceID значение GetTransmitterID(InstanceID, WaveInstance->WaveInstanceHash, PlayOrder)
979 Записывает в BufferInitArgs.SampleRate значение AudioDevice->GetSampleRate()
980 Записывает в BufferInitArgs.AudioMixerNumOutputFrames значение MixerDevice->GetNumOutputFrames()
981 Записывает в BufferInitArgs.Buffer значение MixerBuffer
982 Записывает в BufferInitArgs.SoundWave значение &SoundWave
983 Записывает в BufferInitArgs.LoopingMode значение InWaveInstance->LoopingMode
984 Записывает в BufferInitArgs.bIsSeeking значение bIsSeeking
985 Записывает в BufferInitArgs.bIsPreviewSound значение bActiveSoundIsPreviewSound
986 Записывает в BufferInitArgs.StartTime значение InWaveInstance->StartTime
988 Записывает в MixerSourceBuffer значение FMixerSourceBuffer::Create(BufferInitArgs, MoveTemp(DefaultParameters))
990 Если (!MixerSourceBuffer.IsValid())
992   Вызывает FreeResources()
995   Записывает в WaveInstance->LoopingMode значение LOOP_Never
997   Если (ensure(ActiveSound))
999     Записывает в ActiveSound->bShouldRemainActiveIfDropped значение false
1003 Вызывает UE_CLOGF(Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::PrepareForInitialization, Name=%ls, StartTime=%.2f bProcedural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, MixerSourceBufferValid=%ls", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer,ToCStr(LexToString(MixerSourceBuffer.IsValid())))
1008 Возвращает MixerSourceBuffer.IsValid()
```

<a id="sym-1180161"></a>

## Audio::FMixerSource::IsPreparedToInit

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1011 · function

```
bool Audio::FMixerSource::IsPreparedToInit()
```

AST · строки 1011–1077

```
1013 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1014 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(AudioMixerSource::IsPreparedToInit)
1016 Если (MixerBuffer && MixerBuffer->IsRealTimeSourceReady())
1018   Вызывает check(MixerSourceBuffer.IsValid())
1021   Если (MixerSourceBuffer->IsAsyncTaskInProgress())
1023     Объявляет — const bool bAsyncTaskDone = MixerSourceBuffer->IsAsyncTaskDone();
1024     Вызывает UE_CLOGF(Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::IsPreparedToInit (not ready), Name=%ls, StartTime=%.2f bProcedural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, IsAyncTaskDone=%ls, (IsAsyncTaskInProgress)", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer,ToCStr(LexToString(bAsyncTaskDone)))
1029     Возвращает bAsyncTaskDone
1031   Иначе
1031     Если (WaveInstance)
1033       Если (WaveInstance->WaveData->bIsSourceBus)
1036         Возвращает true
1038       Иначе
1041         Объявляет — const EBufferType::Type BufferType = MixerBuffer->GetType();
1042         Если ((BufferType == EBufferType::PCMRealTime || BufferType == EBufferType::Streaming) && WaveInstance->WaveData && !WaveInstance->WaveData->bProcedural)
1045           Если (WaveInstance->StartTime > 0.0f || WaveInstance->WaveData->bIsSourceBus || !WaveInstance->WaveData->CachedRealtimeFirstBuffer)
1048             Если (WaveInstance->IsSeekable())
1050               Вызывает MixerBuffer->Seek(WaveInstance->StartTime)
1053             Вызывает check(MixerSourceBuffer.IsValid())
1055             Вызывает UE_CLOGF(Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::IsPreparedToInit (not ready), Name=%ls, StartTime=%.2f bProcecural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, (Kicking Off Initial Async Decode)", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer)
1059             Объявляет — ICompressedAudioInfo* Decoder = MixerBuffer->GetDecompressionState(false);
1060             Вызывает MixerSourceBuffer->ReadMoreRealtimeData(Decoder, 0, EBufferReadMode::Asynchronous)
1063             Возвращает false
1069   Возвращает true
1071 Вызывает UE_CLOGF(Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::IsPreparedToInit (not ready), Name=%ls, StartTime=%.2f bProcedural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, MixerBuffer=0x%p, IsRealTimeSourceReady=%ls (realtime source not ready, or no mixer buffer)", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer, MixerBuffer, ToCStr(LexToString(MixerBuffer->IsRealTimeSourceReady())))
1076 Возвращает false
```

<a id="sym-1180162"></a>

## Audio::FMixerSource::IsInitialized

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1079 · function

```
bool Audio::FMixerSource::IsInitialized() const
```

Результат определяет оператор == для левого операнда InitializationState и правого операнда EMixerSourceInitializationState::Initialized.

AST · строки 1079–1082

```
1081 Возвращает InitializationState == EMixerSourceInitializationState::Initialized
```

<a id="sym-1180163"></a>

## Audio::FMixerSource::Play

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1084 · function

```
void Audio::FMixerSource::Play()
```

AST · строки 1084–1132

```
1086 Если (!WaveInstance)
1088   Завершает вызов без значения
1092 Если (Paused && (bIsStopping || bIsDone))
1094   Вызывает StopNow()
1095   Завершает вызов без значения
1098 Если (bIsStopping)
1100   Вызывает UE_LOGF(LogAudioMixer, Warning, "Restarting a source which was stopping. Stopping now.")
1101   Завершает вызов без значения
1104 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(AudioMixerSource::Play)
1106 Вызывает UE_CLOGF(WaveInstance && Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSource::Play, Name=%ls, StartTime=%.2f bProcedural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, MixerSourceBufferValid=%ls, TickCount=%d, InitState=%ls", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer,ToCStr(LexToString(MixerSourceBuffer.IsValid())), TickCount, ToCStr(LexToString(InitializationState)))
1113 Если (MixerSourceVoice && InitializationState == EMixerSourceInitializationState::Initialized)
1115   Вызывает UE_CLOGF(WaveInstance && Audio::MatchesLogFilter(*WaveInstance->GetName()), LogAudioTiming, Verbose, "FMixerSourceVoice::Play, Name=%ls, StartTime=%.2f bProcedural=%d, bIsSourceBus=%d, CachedRealTimeFirstBuffer=0x%p, MixerSourceBufferValid=%ls, TickCount=%d, InitState=%ls", *WaveInstance->GetName(), WaveInstance->StartTime, WaveInstance->WaveData->bProcedural, WaveInstance->WaveData->bIsSourceBus, WaveInstance->WaveData->CachedRealtimeFirstBuffer,ToCStr(LexToString(MixerSourceBuffer.IsValid())), TickCount, ToCStr(LexToString(InitializationState)))
1120   Вызывает MixerSourceVoice->Play()
1123 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1124   Вызывает SendSoundWaveStartTraceMessage()
1127 Записывает в bIsStopping значение false
1128 Записывает в Paused значение false
1129 Записывает в Playing значение true
1130 Записывает в bLoopCallback значение false
1131 Записывает в bIsDone значение false
```

<a id="sym-1180164"></a>

## Audio::FMixerSource::Stop

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1134 · function

```
void Audio::FMixerSource::Stop()
```

AST · строки 1134–1191

```
1136 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1138 Если (InitializationState == EMixerSourceInitializationState::NotInitialized)
1140   Завершает вызов без значения
1143 Если (!MixerSourceVoice)
1145   Вызывает StopNow()
1146   Завершает вызов без значения
1149 Объявляет — USoundWave* SoundWave = WaveInstance ? WaveInstance->WaveData.Get() : nullptr;
1152 Если (!SoundWave)
1154   Вызывает StopNow()
1155   Завершает вызов без значения
1159 Если (SoundWave->bProcedural && !SoundWave->bRequiresStopFade)
1161   Вызывает StopNow()
1162   Завершает вызов без значения
1165 Если (bIsDone)
1167   Вызывает StopNow()
1168   Завершает вызов без значения
1171 Если (Playing && !bIsStoppingVoicesEnabled)
1173   Вызывает StopNow()
1174   Завершает вызов без значения
1183 Если (!bIsStopping)
1185   Вызывает WaveInstance->SetStopping(true)
1187   Вызывает MixerSourceVoice->StopFade(AudioMixerSourceFadeMinCVar)
1188   Записывает в bIsStopping значение true
1189   Записывает в Paused значение false
```

<a id="sym-1180165"></a>

## Audio::FMixerSource::StopNow

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1193 · function

```
void Audio::FMixerSource::StopNow()
```

AST · строки 1193–1221

```
1195 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1199 Записывает в InitializationState значение EMixerSourceInitializationState::NotInitialized
1201 Записывает в bIsStopping значение false
1203 Если (WaveInstance)
1205   Если (MixerSourceVoice && Playing)
1207     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1208       Вызывает SendSoundWaveStopTraceMessage()
1211     Вызывает MixerSourceVoice->Stop()
1214   Записывает в Paused значение false
1215   Записывает в Playing значение false
1217   Вызывает FreeResources()
1220 Вызывает FSoundSource::Stop()
```

<a id="sym-1180166"></a>

## Audio::FMixerSource::Pause

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1223 · function

```
void Audio::FMixerSource::Pause()
```

AST · строки 1223–1241

```
1225 Если (!WaveInstance)
1227   Завершает вызов без значения
1230 Если (bIsStopping)
1232   Завершает вызов без значения
1235 Если (MixerSourceVoice)
1237   Вызывает MixerSourceVoice->Pause()
1240 Записывает в Paused значение true
```

<a id="sym-1180167"></a>

## Audio::FMixerSource::IsFinished

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1243 · function

```
bool Audio::FMixerSource::IsFinished()
```

AST · строки 1243–1278

```
1246 Если (Paused)
1248   Возвращает false
1251 Если (InitializationState == EMixerSourceInitializationState::NotInitialized)
1253   Возвращает true
1256 Если (InitializationState == EMixerSourceInitializationState::Initializing)
1258   Возвращает false
1261 Если (WaveInstance && MixerSourceVoice)
1263   Если (bIsDone && bIsEffectTailsDone)
1265     Вызывает WaveInstance->NotifyFinished()
1266     Записывает в bIsStopping значение false
1267     Возвращает true
1269   Иначе
1269     Если (bLoopCallback && WaveInstance->LoopingMode == LOOP_WithNotification)
1271       Вызывает WaveInstance->NotifyFinished()
1272       Записывает в bLoopCallback значение false
1275   Возвращает false
1277 Возвращает true
```

<a id="sym-1180168"></a>

## Audio::FMixerSource::GetPlaybackPercent

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1280 · function

```
float Audio::FMixerSource::GetPlaybackPercent() const
```

AST · строки 1280–1304

```
1282 Если (InitializationState != EMixerSourceInitializationState::Initialized)
1284   Возвращает PreviousPlaybackPercent
1287 Если (MixerSourceVoice && NumTotalFrames > 0)
1289   Объявляет — int64 NumFrames = StartFrame + MixerSourceVoice->GetNumFramesPlayed();
1290   Вызывает AUDIO_MIXER_CHECK(NumTotalFrames > 0)
1291   Записывает в PreviousPlaybackPercent значение (float)NumFrames / NumTotalFrames
1292   Если (WaveInstance->LoopingMode == LOOP_Never)
1294     Записывает в PreviousPlaybackPercent значение FMath::Min(PreviousPlaybackPercent, 1.0f)
1296   Возвращает PreviousPlaybackPercent
1298 Иначе
1302   Возвращает 1.0f
```

<a id="sym-1180169"></a>

## Audio::FMixerSource::GetNumFramesPlayed

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1306 · function

```
int64 Audio::FMixerSource::GetNumFramesPlayed() const
```

AST · строки 1306–1314

```
1308 Если (InitializationState == EMixerSourceInitializationState::Initialized && MixerSourceVoice != nullptr)
1310   Возвращает MixerSourceVoice->GetNumFramesPlayed()
1313 Возвращает 0
```

<a id="sym-1180170"></a>

## Audio::FMixerSource::GetEnvelopeValue

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1316 · function

```
float Audio::FMixerSource::GetEnvelopeValue() const
```

AST · строки 1316–1323

```
1318 Если (MixerSourceVoice)
1320   Возвращает MixerSourceVoice->GetEnvelopeValue()
1322 Возвращает 0.0f
```

<a id="sym-1180171"></a>

## Audio::FMixerSource::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1325 · function

```
float Audio::FMixerSource::GetRelativeRenderCost() const
```

AST · строки 1325–1332

```
1327 Если (MixerSourceVoice)
1329   Возвращает MixerSourceVoice->GetRelativeRenderCost()
1331 Возвращает 1.0f
```

<a id="sym-1180172"></a>

## Audio::FMixerSource::OnBeginGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1334 · function

```
void Audio::FMixerSource::OnBeginGenerate()
```

AST · строки 1334–1336

```
1335 Пустое тело функции.
```

<a id="sym-1180173"></a>

## Audio::FMixerSource::OnDone

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1338 · function

```
void Audio::FMixerSource::OnDone()
```

Выполняет присваивание bIsDone из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1338–1341

```
1340 Записывает в bIsDone значение true
```

<a id="sym-1180174"></a>

## Audio::FMixerSource::OnEffectTailsDone

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1343 · function

```
void Audio::FMixerSource::OnEffectTailsDone()
```

Выполняет присваивание bIsEffectTailsDone из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1343–1346

```
1345 Записывает в bIsEffectTailsDone значение true
```

<a id="sym-1180175"></a>

## Audio::FMixerSource::FreeResources

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1348 · function

```
void Audio::FMixerSource::FreeResources()
```

AST · строки 1348–1403

```
1350 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
1352 Если (MixerBuffer)
1354   Вызывает MixerBuffer->EnsureHeaderParseTaskFinished()
1357 Вызывает check(!bIsStopping)
1358 Вызывает check(!Playing)
1360 Если (AudioLink.IsValid())
1362   Вызывает AudioLink.Reset()
1366 Если (MixerSourceVoice)
1369   Если (AudioDevice->SourceDataOverridePluginInterface)
1371     Объявляет — uint32 SourceId = MixerSourceVoice->GetSourceId();
1372     Вызывает AudioDevice->SourceDataOverridePluginInterface->OnReleaseSource(SourceId)
1376   Записывает в bIsReleasing значение true
1379   Вызывает MixerSourceVoice->Release()
1380   Записывает в MixerSourceVoice значение nullptr
1383 Вызывает MixerSourceBuffer.Reset()
1384 Записывает в bLoopCallback значение false
1385 Записывает в NumTotalFrames значение 0
1387 Если (MixerBuffer)
1389   Объявляет — EBufferType::Type BufferType = MixerBuffer->GetType();
1390   Если (BufferType == EBufferType::PCMRealTime || BufferType == EBufferType::Streaming)
1392     Операция — delete MixerBuffer
1395   Записывает в MixerBuffer значение nullptr
1399 Объявляет — FRWScopeLock Lock(ChannelMapLock, SLT_Write);
1400 Вызывает ChannelMap.Reset()
1402 Записывает в InitializationState значение EMixerSourceInitializationState::NotInitialized
```

<a id="sym-1180176"></a>

## Audio::FMixerSource::UpdatePitch

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1405 · function

```
void Audio::FMixerSource::UpdatePitch()
```

AST · строки 1405–1440

```
1407 Вызывает AUDIO_MIXER_CHECK(MixerBuffer)
1409 Вызывает check(WaveInstance)
1411 Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
1412 Вызывает check(ActiveSound)
1414 Записывает в Pitch значение WaveInstance->GetPitch()
1417 Если (!WaveInstance->bIsUISound)
1419   Обновляет Pitch операцией *= с AudioDevice->GetGlobalPitchScale().GetValue()
1422 Записывает в Pitch значение AudioDevice->ClampPitch(Pitch)
1425 Если (MixerBuffer)
1427   Объявляет — const float MixerBufferSampleRate = MixerBuffer->GetSampleRate();
1428   Объявляет — const float AudioDeviceSampleRate = AudioDevice->GetSampleRate();
1429   Обновляет Pitch операцией *= с MixerBufferSampleRate / AudioDeviceSampleRate
1431   Вызывает MixerSourceVoice->SetPitch(Pitch)
1434 Объявляет — USoundWave* WaveData = WaveInstance->WaveData;
1435 Вызывает check(WaveData)
1436 Объявляет — const float ModPitchBase = ModulationUtils::GetRoutedPitch(*WaveInstance, *WaveData, *ActiveSound);
1437 Вызывает MixerSourceVoice->SetModPitch(ModPitchBase)
1439 Записывает в WaveInstance->PlaybackPercent значение GetPlaybackPercent()
```

<a id="sym-1180177"></a>

## Audio::FMixerSource::GetInheritedSubmixVolumeModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1442 · function

```
float Audio::FMixerSource::GetInheritedSubmixVolumeModulation() const
```

AST · строки 1442–1504

```
1444 Если (!MixerDevice)
1446   Возвращает 1.0f
1449 Объявляет — FAudioDevice::FAudioSpatializationInterfaceInfo SpatializationInfo = MixerDevice->GetCurrentSpatializationPluginInterfaceInfo();
1452 Если (!SpatializationInfo.bSpatializationIsExternalSend)
1454   Возвращает 1.0f
1461 Объявляет — TArray<uint32> ReturnSubmixAncestors;
1462 Если (SpatializationInfo.bReturnsToSubmixGraph)
1464   Если (MixerDevice && MixerDevice->ReverbPluginInterface)
1466     Объявляет — USoundSubmix* ReturnSubmix = MixerDevice->ReverbPluginInterface->GetSubmix();
1467     Если (ReturnSubmix)
1469       Объявляет — FMixerSubmixWeakPtr CurrReturnSubmixWeakPtr = MixerDevice->GetSubmixInstance(ReturnSubmix);
1470       Объявляет — FMixerSubmixPtr CurrReturnSubmixPtr = CurrReturnSubmixWeakPtr.Pin();
1471       Цикл с условием — while (CurrReturnSubmixPtr && CurrReturnSubmixPtr->IsOwnerValid())
1473         Вызывает ReturnSubmixAncestors.Add(CurrReturnSubmixPtr->GetId())
1475         Записывает в CurrReturnSubmixWeakPtr значение CurrReturnSubmixPtr->GetParent()
1476         Записывает в CurrReturnSubmixPtr значение CurrReturnSubmixWeakPtr.Pin()
1482 Объявляет — float SubmixModVolume = 1.0f;
1484 Объявляет — FMixerSubmixWeakPtr CurrSubmixWeakPtr = MixerDevice->GetSubmixInstance(WaveInstance->SoundSubmix);
1485 Объявляет — FMixerSubmixPtr CurrSubmixPtr = CurrSubmixWeakPtr.Pin();
1487 Цикл с условием — while (CurrSubmixPtr && CurrSubmixPtr->IsOwnerValid())
1491   Если (SpatializationInfo.bReturnsToSubmixGraph && ReturnSubmixAncestors.Contains(CurrSubmixPtr->GetId()))
1493     Выходит из ближайшего цикла или switch — break;
1496   Обновляет SubmixModVolume операцией *= с CurrSubmixPtr->GetOutputVolumeModulationValueThreadSafe()
1497   Обновляет SubmixModVolume операцией *= с CurrSubmixPtr->GetWetVolumeModulationValueThreadSafe()
1499   Записывает в CurrSubmixWeakPtr значение CurrSubmixPtr->GetParent()
1500   Записывает в CurrSubmixPtr значение CurrSubmixWeakPtr.Pin()
1503 Возвращает SubmixModVolume
```

<a id="sym-1180178"></a>

## Audio::FMixerSource::UpdateVolume

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1506 · function

```
void Audio::FMixerSource::UpdateVolume()
```

AST · строки 1506–1540

```
1509 Вызывает MixerSourceVoice->SetDistanceAttenuation(WaveInstance->GetDistanceAndOcclusionAttenuation())
1511 Объявляет — float CurrentVolume = 0.0f;
1512 Если (!AudioDevice->IsAudioDeviceMuted())
1515   Записывает в CurrentVolume значение WaveInstance->ActiveSound->bIsPreviewSound ? 1.0f : AudioDevice->GetPrimaryVolume()
1516   Обновляет CurrentVolume операцией *= с AudioDevice->GetPlatformAudioHeadroom()
1519   Обновляет CurrentVolume операцией *= с WaveInstance->GetVolume()
1520   Обновляет CurrentVolume операцией *= с WaveInstance->GetDynamicVolume()
1523   Если (bBypassingSubmixModulation)
1525     Обновляет CurrentVolume операцией *= с GetInheritedSubmixVolumeModulation()
1529   Записывает в CurrentVolume значение FMath::Clamp<float>(GetDebugVolume(CurrentVolume), 0.0f, MAX_VOLUME)
1531   Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
1532   Вызывает check(ActiveSound)
1534   Объявляет — USoundWave* WaveData = WaveInstance->WaveData;
1535   Вызывает check(WaveData)
1536   Объявляет — const float ModVolumeBase = ModulationUtils::GetRoutedVolume(*WaveInstance, *WaveData, *ActiveSound);
1537   Вызывает MixerSourceVoice->SetModVolume(ModVolumeBase)
1539 Вызывает MixerSourceVoice->SetVolume(CurrentVolume)
```

<a id="sym-1180179"></a>

## Audio::FMixerSource::UpdateSpatialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1542 · function

```
void Audio::FMixerSource::UpdateSpatialization()
```

AST · строки 1542–1552

```
1544 Объявляет — FQuat LastEmitterWorldRotation = SpatializationParams.EmitterWorldRotation;
1545 Записывает в SpatializationParams значение GetSpatializationParams()
1546 Записывает в SpatializationParams.LastEmitterWorldRotation значение LastEmitterWorldRotation
1548 Если (WaveInstance->GetUseSpatialization() || WaveInstance->bIsAmbisonics)
1550   Вызывает MixerSourceVoice->SetSpatializationParams(SpatializationParams)
```

<a id="sym-1180180"></a>

## Audio::FMixerSource::UpdateSubmixSendLevels

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1554 · function

```
void Audio::FMixerSource::UpdateSubmixSendLevels(const FSoundSubmixSendInfoBase & InSendInfo,const EMixerSourceSubmixSendStage InSendStage,TSet<FMixerSubmixWeakPtr> & OutTouchedSubmixes)
```

AST · строки 1554–1599

```
1556 Если (InSendInfo.SoundSubmix != nullptr)
1558   Объявляет — const FMixerSubmixWeakPtr SubmixInstance = MixerDevice->GetSubmixInstance(InSendInfo.SoundSubmix);
1559   Объявляет — float SendLevel = 1.0f;
1562   Вызывает OutTouchedSubmixes.Add(SubmixInstance)
1565   Если (InSendInfo.SendLevelControlMethod == ESendLevelControlMethod::Manual)
1567     Если (InSendInfo.DisableManualSendClamp)
1569       Записывает в SendLevel значение InSendInfo.SendLevel
1571     Иначе
1573       Записывает в SendLevel значение FMath::Clamp(InSendInfo.SendLevel, 0.0f, 1.0f)
1576   Иначе
1579     Объявляет — const FVector2D SendRadialRange = { InSendInfo.MinSendDistance, InSendInfo.MaxSendDistance};
1580     Объявляет — const FVector2D SendLevelRange = { InSendInfo.MinSendLevel, InSendInfo.MaxSendLevel };
1581     Объявляет — const float Denom = FMath::Max(SendRadialRange.Y - SendRadialRange.X, 1.0f);
1582     Объявляет — const float Alpha = FMath::Clamp((WaveInstance->ListenerToSoundDistance - SendRadialRange.X) / Denom, 0.0f, 1.0f);
1584     Если (InSendInfo.SendLevelControlMethod == ESendLevelControlMethod::Linear)
1586       Записывает в SendLevel значение FMath::Clamp(FMath::Lerp(SendLevelRange.X, SendLevelRange.Y, Alpha), 0.0f, 1.0f)
1588     Иначе
1590       Записывает в SendLevel значение FMath::Clamp(InSendInfo.CustomSendLevelCurve.GetRichCurveConst()->Eval(Alpha), 0.0f, 1.0f)
1595   Вызывает MixerSourceVoice->SetSubmixSendInfo(SubmixInstance, SendLevel, InSendStage, FSendFilterSettings(InSendInfo.bEnableLPFCutoff != 0, InSendInfo.bEnableHPFCutoff != 0, InSendInfo.LPFCutoff, InSendInfo.HPFCutoff))
```

<a id="sym-1180181"></a>

## Audio::FMixerSource::UpdateEffects

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1601 · function

```
void Audio::FMixerSource::UpdateEffects()
```

AST · строки 1601–1717

```
1604 Вызывает SetFilterFrequency()
1606 Вызывает MixerSourceVoice->SetLPFFrequency(LPFFrequency)
1607 Вызывает MixerSourceVoice->SetHPFFrequency(HPFFrequency)
1609 Вызывает check(WaveInstance)
1610 Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
1611 Вызывает check(ActiveSound)
1613 Объявляет — USoundWave* WaveData = WaveInstance->WaveData;
1614 Вызывает check(WaveData)
1616 Объявляет — float ModHighpassBase = ModulationUtils::GetRoutedHighpass(*WaveInstance, *WaveData, *ActiveSound);
1617 Вызывает MixerSourceVoice->SetModHPFFrequency(ModHighpassBase)
1619 Объявляет — float ModLowpassBase = ModulationUtils::GetRoutedLowpass(*WaveInstance, *WaveData, *ActiveSound);
1620 Вызывает MixerSourceVoice->SetModLPFFrequency(ModLowpassBase)
1623 Если (WaveInstance->bReverb)
1626   Если (UseReverbPlugin() && AudioDevice->ReverbPluginInterface)
1628     Вызывает check(MixerDevice)
1629     Объявляет — FMixerSubmixPtr ReverbPluginSubmixPtr = MixerDevice->GetSubmixInstance(AudioDevice->ReverbPluginInterface->GetSubmix()).Pin();
1630     Если (ReverbPluginSubmixPtr.IsValid())
1632       Вызывает MixerSourceVoice->SetSubmixSendInfo(ReverbPluginSubmixPtr, WaveInstance->ReverbSendLevel)
1637   Вызывает MixerSourceVoice->SetSubmixSendInfo(MixerDevice->GetMasterReverbSubmix(), WaveInstance->ReverbSendLevel)
1641 Объявляет — bool bSubmixHasChanged = false;
1642 Объявляет — TObjectKey<USoundSubmixBase> SubmixKey(WaveInstance->SoundSubmix);
1643 Если (SubmixKey != PrevousSubmix )
1645   Записывает в bSubmixHasChanged значение true
1649 Если ((!WaveInstance->SoundSubmix && PreviousSubmixResolved.IsValid()) || (WaveInstance->SoundSubmix && !PreviousSubmixResolved.IsValid()) )
1652   Записывает в bSubmixHasChanged значение true
1657 Если (WaveInstance->bEnableBaseSubmix != bPreviousBaseSubmixEnablement || bSubmixHasChanged)
1660   Объявляет — FMixerSubmixWeakPtr SubmixPtr;
1661   Если (WaveInstance->SoundSubmix)
1663     Записывает в SubmixPtr значение MixerDevice->GetSubmixInstance(WaveInstance->SoundSubmix)
1665   Иначе
1665     Если (!WaveInstance->bIsDynamic)
1667       Записывает в SubmixPtr значение MixerDevice->GetBaseDefaultSubmix()
1670   Вызывает MixerSourceVoice->SetSubmixSendInfo(SubmixPtr, WaveInstance->bEnableBaseSubmix)
1671   Записывает в bPreviousBaseSubmixEnablement значение WaveInstance->bEnableBaseSubmix
1672   Записывает в PreviousSubmixResolved значение SubmixPtr
1673   Записывает в PrevousSubmix значение SubmixKey
1679 Объявляет — TSet<FMixerSubmixWeakPtr> TouchedSubmixes;
1680 Вызывает TouchedSubmixes.Reserve(1 + WaveInstance->AttenuationSubmixSends.Num() + WaveInstance->SoundSubmixSends.Num())
1681 Вызывает TouchedSubmixes.Add(PreviousSubmixResolved)
1686 Перебор — for (const FAttenuationSubmixSendSettings& SendSettings : WaveInstance->AttenuationSubmixSends)
1688   Вызывает UpdateSubmixSendLevels(SendSettings, EMixerSourceSubmixSendStage::PostDistanceAttenuation, TouchedSubmixes)
1694 Если (WaveInstance->bEnableSubmixSends)
1696   Перебор — for (FSoundSubmixSendInfo& SendInfo : WaveInstance->SoundSubmixSends)
1698     Вызывает UpdateSubmixSendLevels(SendInfo, MixerSourcePrivate::SubmixSendStageToMixerSourceSubmixSendStage(SendInfo.SendStage), TouchedSubmixes)
1703 Объявляет — const TSet<FMixerSubmixWeakPtr> ToClear = PreviousSubmixSends.Difference(TouchedSubmixes);
1704 Записывает в PreviousSubmixSends значение TouchedSubmixes
1707 Перебор — for (FMixerSubmixWeakPtr i : ToClear)
1709   Вызывает MixerSourceVoice->ClearSubmixSendInfo(i)
1711 Вызывает MixerSourceVoice->SetEnablement(WaveInstance->bEnableBusSends, WaveInstance->bEnableBaseSubmix, WaveInstance->bEnableSubmixSends)
1712 Ветка препроцессора — #if WITH_EDITOR
1715   Вызывает MixerSourceVoice->SetSourceBufferListener(WaveInstance->SourceBufferListener, WaveInstance->bShouldSourceBufferListenerZeroBuffer)
```

<a id="sym-1180182"></a>

## Audio::FMixerSource::UpdateModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1719 · function

```
void Audio::FMixerSource::UpdateModulation()
```

AST · строки 1719–1744

```
1721 Вызывает check(WaveInstance)
1723 Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
1724 Вызывает check(ActiveSound)
1726 Если (ActiveSound->bModulationRoutingUpdated)
1728   Если (WaveInstance->WaveData)
1730     Объявляет — FSoundModulationDefaultRoutingSettings UpdatedRouting = ModulationUtils::UpdateRoutedModulation(*WaveInstance, *(WaveInstance->WaveData), ActiveSound);
1731     Вызывает MixerSourceVoice->SetModulationRouting(UpdatedRouting)
1733   Иначе
1735     Вызывает MixerSourceVoice->SetModulationRouting(ActiveSound->ModulationRouting)
1739 Записывает в ActiveSound->bModulationRoutingUpdated значение false
1742 Объявляет — const float SourceModVolume = MixerSourceVoice->GetVolumeModulationValue();
1743 Записывает в ActiveSound->MaxSourceModulationValue значение FMath::Max(SourceModVolume, ActiveSound->MaxSourceModulationValue)
```

<a id="sym-1180183"></a>

## Audio::FMixerSource::UpdateSourceBusSends

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1746 · function

```
void Audio::FMixerSource::UpdateSourceBusSends()
```

AST · строки 1746–1881

```
1752 Вызывает SetupBusData()
1754 Объявляет — FActiveSound* ActiveSound = WaveInstance->ActiveSound;
1755 Вызывает check(ActiveSound)
1758 Объявляет — bool bHasNewBusSends = ActiveSound->HasNewBusSends();
1760 Если (!bSendingAudioToBuses && !bHasNewBusSends && !DynamicBusSendInfos.Num())
1762   Завершает вызов без значения
1765 Если (bHasNewBusSends)
1767   Объявляет — TArray<TTuple<EBusSendType, FSoundSourceBusSendInfo>> NewBusSends = ActiveSound->GetNewBusSends();
1768   Перебор — for (TTuple<EBusSendType, FSoundSourceBusSendInfo>& NewSend : NewBusSends)
1770     Если (NewSend.Value.SoundSourceBus)
1772       Объявляет — FString BusName;
1774       Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1775         Записывает в BusName значение NewSend.Value.SoundSourceBus->GetPathName()
1780       Объявляет — const uint32 BusId = NewSend.Value.SoundSourceBus->AudioBus ? NewSend.Value.SoundSourceBus->AudioBus->GetUniqueID() : NewSend.Value.SoundSourceBus->GetUniqueID();
1783       Вызывает MixerSourceVoice->SetAudioBusSendInfo(NewSend.Key, BusId, NewSend.Value.SendLevel, BusName, FSendFilterSettings(NewSend.Value.bEnableLPFCutoff != 0, NewSend.Value.bEnableHPFCutoff != 0, NewSend.Value.LPFCutoff, NewSend.Value.HPFCutoff))
1786       Записывает в bSendingAudioToBuses значение true
1788       Перебор — for (FDynamicBusSendInfo& DynamicInfo : DynamicBusSendInfos)
1790         Если (DynamicInfo.BusId == BusId)
1792           Записывает в DynamicInfo.SendLevel значение NewSend.Value.SendLevel
1793           Записывает в DynamicInfo.Filter значение FSendFilterSettings(NewSend.Value.bEnableLPFCutoff != 0, NewSend.Value.bEnableHPFCutoff != 0, NewSend.Value.LPFCutoff, NewSend.Value.HPFCutoff)
1795           Записывает в DynamicInfo.bFilterStateChanged значение false
1800     Если (NewSend.Value.AudioBus)
1802       Объявляет — FString BusName;
1804       Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1805         Записывает в BusName значение NewSend.Value.AudioBus->GetPathName()
1808       Объявляет — const uint32 AudioBusId = NewSend.Value.AudioBus->GetUniqueID();
1809       Вызывает MixerSourceVoice->SetAudioBusSendInfo(NewSend.Key, AudioBusId, NewSend.Value.SendLevel, BusName, FSendFilterSettings(NewSend.Value.bEnableLPFCutoff != 0, NewSend.Value.bEnableHPFCutoff != 0, NewSend.Value.LPFCutoff, NewSend.Value.HPFCutoff))
1812       Записывает в bSendingAudioToBuses значение true
1814       Перебор — for (FDynamicBusSendInfo& DynamicInfo : DynamicBusSendInfos)
1816         Если (DynamicInfo.BusId == AudioBusId)
1818           Записывает в DynamicInfo.SendLevel значение NewSend.Value.SendLevel
1819           Записывает в DynamicInfo.Filter значение FSendFilterSettings(NewSend.Value.bEnableLPFCutoff != 0, NewSend.Value.bEnableHPFCutoff != 0, NewSend.Value.LPFCutoff, NewSend.Value.HPFCutoff)
1821           Записывает в DynamicInfo.bFilterStateChanged значение false
1827   Вызывает ActiveSound->ResetNewBusSends()
1831 Перебор — for (FDynamicBusSendInfo& DynamicBusSendInfo : DynamicBusSendInfos)
1833   Объявляет — float SendLevel = 0.0f;
1835   Если (DynamicBusSendInfo.BusSendLevelControlMethod == ESourceBusSendLevelControlMethod::Manual)
1837     Записывает в SendLevel значение FMath::Clamp(DynamicBusSendInfo.SendLevel, 0.0f, 1.0f)
1839   Иначе
1842     Объявляет — const FVector2D SendRadialRange = { DynamicBusSendInfo.MinSendDistance, DynamicBusSendInfo.MaxSendDistance };
1843     Объявляет — const FVector2D SendLevelRange = { DynamicBusSendInfo.MinSendLevel, DynamicBusSendInfo.MaxSendLevel };
1844     Объявляет — const float Denom = FMath::Max(SendRadialRange.Y - SendRadialRange.X, 1.0f);
1845     Объявляет — const float Alpha = FMath::Clamp((WaveInstance->ListenerToSoundDistance - SendRadialRange.X) / Denom, 0.0f, 1.0f);
1847     Если (DynamicBusSendInfo.BusSendLevelControlMethod == ESourceBusSendLevelControlMethod::Linear)
1849       Записывает в SendLevel значение FMath::Clamp(FMath::Lerp(SendLevelRange.X, SendLevelRange.Y, Alpha), 0.0f, 1.0f)
1851     Иначе
1853       Записывает в SendLevel значение FMath::Clamp(DynamicBusSendInfo.CustomSendLevelCurve.GetRichCurveConst()->Eval(Alpha), 0.0f, 1.0f)
1858   Объявляет — const bool bSendLevelChanged = !FMath::IsNearlyEqual(SendLevel, DynamicBusSendInfo.SendLevel);
1859   Объявляет — const bool bBusEnablementChanged = bPreviousBusEnablement != WaveInstance->bEnableBusSends;
1860   Объявляет — const bool bFilterStateChanged = DynamicBusSendInfo.bFilterStateChanged;
1862   Если (bSendLevelChanged || bBusEnablementChanged || bFilterStateChanged)
1864     Записывает в DynamicBusSendInfo.SendLevel значение SendLevel
1865     Записывает в DynamicBusSendInfo.bIsInit значение false
1866     Записывает в DynamicBusSendInfo.bFilterStateChanged значение false
1868     Объявляет — FString BusName;
1870     Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1871       Записывает в BusName значение DynamicBusSendInfo.BusName
1874     Вызывает MixerSourceVoice->SetAudioBusSendInfo(DynamicBusSendInfo.BusSendType, DynamicBusSendInfo.BusId, SendLevel, BusName, DynamicBusSendInfo.Filter)
1877     Записывает в bPreviousBusEnablement значение WaveInstance->bEnableBusSends
```

<a id="sym-1180184"></a>

## Audio::FMixerSource::UpdateChannelMaps

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1883 · function

```
void Audio::FMixerSource::UpdateChannelMaps()
```

AST · строки 1883–1903

```
1885 Вызывает SetLFEBleed()
1887 Объявляет — int32 NumOutputDeviceChannels = MixerDevice->GetNumDeviceChannels();
1888 Объявляет — const FAudioPlatformDeviceInfo& DeviceInfo = MixerDevice->GetPlatformDeviceInfo();
1891 Объявляет — bool bShouldSetMap = false;
1893 Объявляет — FRWScopeLock Lock(ChannelMapLock, SLT_Write);
1894 Записывает в bShouldSetMap значение ComputeChannelMap(GetNumChannels(), ChannelMap)
1896 Если (bShouldSetMap)
1898   Объявляет — FRWScopeLock Lock(ChannelMapLock, SLT_ReadOnly);
1899   Вызывает MixerSourceVoice->SetChannelMap(NumChannels, ChannelMap, bIs3D, WaveInstance->bCenterChannelOnly)
1902 Записывает в bPrevAllowedSpatializationSetting значение IsSpatializationCVarEnabled()
```

<a id="sym-1180185"></a>

## Audio::FMixerSource::UpdateRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1905 · function

```
void Audio::FMixerSource::UpdateRelativeRenderCost()
```

AST · строки 1905–1946

```
1907 Если (MixerSourceVoice)
1909   Объявляет — const float RelativeRenderCost = MixerSourceVoice->GetRelativeRenderCost();
1910   Вызывает check(WaveInstance)
1911   Вызывает WaveInstance->SetRelativeRenderCost(RelativeRenderCost)
1912   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1913     Если (DebugInfo.IsValid())
1915       Объявляет — FScopeLock DebugInfoLock(&DebugInfo->CS);
1916       Записывает в DebugInfo->RelativeRenderCost значение RelativeRenderCost
1919       Объявляет — static constexpr float RelativeRenderCostLogTolerance = 0.1f;
1920       Если (RelativeRenderCostLogThresholdCVar >= 0 && RelativeRenderCost > RelativeRenderCostLogThresholdCVar && RelativeRenderCost - DebugInfo->MaxLoggedRelativeRenderCost > RelativeRenderCostLogTolerance)
1924         Вызывает UE_LOGF(LogAudioMixer, Verbose, "New peak Relative Render Cost: %f (exceeds log threshold %f) for wave %ls.", RelativeRenderCost, RelativeRenderCostLogThresholdCVar, *WaveInstance->GetName())
1928         Записывает в DebugInfo->MaxLoggedRelativeRenderCost значение RelativeRenderCost
1933   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1934     Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
1935     Если (bChannelEnabled && WaveInstance->ActiveSound != nullptr)
1937       Операция — UE_TRACE_LOG(Audio, SoundRelativeRenderCost, AudioMixerChannel) << SoundRelativeRenderCost.DeviceId(MixerDevice->DeviceID) << SoundRelativeRenderCost.Timestamp(FPlatformTime::Cycles64()) << SoundRelativeRenderCost.PlayOrder(WaveInstance->GetPlayOrder()) << SoundRelativeRenderCost.ActiveSoundPlayOrder(WaveInstance->ActiveSound->GetPlayOrder()) << SoundRelativeRenderCost.RelativeRenderCost(RelativeRenderCost)
```

<a id="sym-1180186"></a>

## Audio::FMixerSource::UpdateCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1949 · function

```
void Audio::FMixerSource::UpdateCPUCoreUtilization()
```

AST · строки 1949–1959

```
1951 Если (MixerSourceVoice)
1953   Если (DebugInfo.IsValid())
1955     Объявляет — FScopeLock DebugInfoLock(&DebugInfo->CS);
1956     Записывает в DebugInfo->CPUCoreUtilization значение MixerSourceVoice->GetCPUCoreUtilization()
```

<a id="sym-1180187"></a>

## Audio::FMixerSource::SendSoundWaveStartTraceMessage

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1963 · function

```
void Audio::FMixerSource::SendSoundWaveStartTraceMessage() const
```

AST · строки 1963–1990

```
1965 Объявляет — using namespace MixerSourcePrivate;
1967 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
1968 Если (bChannelEnabled && WaveInstance && WaveInstance->WaveData && WaveInstance->ActiveSound && WaveInstance->SoundClass)
1970   Объявляет — const TObjectPtr<UObject> SoundWaveObjectPtr = FSoftObjectPath(WaveInstance->WaveData->GetPathName()).ResolveObject();
1971   Если (SoundWaveObjectPtr)
1973     Объявляет — const FString SoundWaveBaseAssetName = Audio::Trace::Util::GetSoundBaseAssetName(SoundWaveObjectPtr->GetClass());
1974     Объявляет — const FString OwnerActorLabel = Audio::Trace::Util::GetOwnerActorLabel(*WaveInstance->ActiveSound);
1975     Объявляет — const int32 SourceBusID = GetSourceBusID(WaveInstance->WaveData);
1977     Операция — UE_TRACE_LOG(Audio, SoundWaveStart, AudioChannel) << SoundWaveStart.DeviceId(AudioDevice->DeviceID) << SoundWaveStart.Timestamp(FPlatformTime::Cycles64()) << SoundWaveStart.PlayOrder(WaveInstance->GetPlayOrder()) << SoundWaveStart.ActiveSoundPlayOrder(WaveInstance->ActiveSound->GetPlayOrder()) << SoundWaveStart.AssetPath(*SoundWaveObjectPtr->GetPathName()) << SoundWaveStart.SoundClassName(*SoundWaveBaseAssetName) << SoundWaveStart.ActorLabel(*OwnerActorLabel) << SoundWaveStart.ActorIconName(*Audio::Trace::Util::GetOwnerActorIconName(*WaveInstance->ActiveSound).ToString()) << SoundWaveStart.SourceBusID(SourceBusID) << SoundWaveStart.AudioComponentName(*Audio::Trace::Util::GetAudioComponentName(*WaveInstance->ActiveSound))
```

<a id="sym-1180188"></a>

## Audio::FMixerSource::SendSoundWaveStopTraceMessage

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 1992 · function

```
void Audio::FMixerSource::SendSoundWaveStopTraceMessage() const
```

AST · строки 1992–2003

```
1994 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
1995 Если (bChannelEnabled && MixerDevice && WaveInstance && WaveInstance->ActiveSound)
1997   Операция — UE_TRACE_LOG(Audio, SoundWaveStop, AudioChannel) << SoundWaveStop.DeviceId(MixerDevice->DeviceID) << SoundWaveStop.Timestamp(FPlatformTime::Cycles64()) << SoundWaveStop.PlayOrder(WaveInstance->GetPlayOrder()) << SoundWaveStop.ActiveSoundPlayOrder(WaveInstance->ActiveSound->GetPlayOrder())
```

<a id="sym-1180189"></a>

## Audio::FMixerSource::UpdateIsAlivePingTraceMessage

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2005 · function

```
void Audio::FMixerSource::UpdateIsAlivePingTraceMessage() const
```

AST · строки 2005–2038

```
2007 Объявляет — using namespace MixerSourcePrivate;
2009 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
2011 Если (bChannelEnabled && WaveInstance && WaveInstance->IsPlaying() && WaveInstance->WaveData && WaveInstance->ActiveSound && WaveInstance->SoundClass)
2015   Если (FMath::Floor(WaveInstance->ActiveSound->PlaybackTimeUnscaled + AudioDevice->GetDeviceDeltaTime()) - FMath::Floor(WaveInstance->ActiveSound->PlaybackTimeUnscaled) > 0.0f)
2017     Объявляет — const TObjectPtr<UObject> SoundWaveObjectPtr = FSoftObjectPath(WaveInstance->WaveData->GetPathName()).ResolveObject();
2018     Если (SoundWaveObjectPtr)
2020       Объявляет — const FString SoundWaveBaseAssetName = Audio::Trace::Util::GetSoundBaseAssetName(SoundWaveObjectPtr->GetClass());
2021       Объявляет — const FString OwnerActorLabel = Audio::Trace::Util::GetOwnerActorLabel(*WaveInstance->ActiveSound);
2022       Объявляет — const int32 SourceBusID = GetSourceBusID(WaveInstance->WaveData);
2024       Операция — UE_TRACE_LOG(Audio, SoundWaveIsAlivePing, AudioChannel) << SoundWaveIsAlivePing.DeviceId(AudioDevice->DeviceID) << SoundWaveIsAlivePing.Timestamp(FPlatformTime::Cycles64()) << SoundWaveIsAlivePing.PlayOrder(WaveInstance->GetPlayOrder()) << SoundWaveIsAlivePing.ActiveSoundPlayOrder(WaveInstance->ActiveSound->GetPlayOrder()) << SoundWaveIsAlivePing.AssetPath(*SoundWaveObjectPtr->GetPathName()) << SoundWaveIsAlivePing.SoundClassName(*SoundWaveBaseAssetName) << SoundWaveIsAlivePing.ActorLabel(*OwnerActorLabel) << SoundWaveIsAlivePing.ActorIconName(*Audio::Trace::Util::GetOwnerActorIconName(*WaveInstance->ActiveSound).ToString()) << SoundWaveIsAlivePing.SourceBusID(SourceBusID) << SoundWaveIsAlivePing.AudioComponentName(*Audio::Trace::Util::GetAudioComponentName(*WaveInstance->ActiveSound))
```

<a id="sym-1180190"></a>

## Audio::FMixerSource::ComputeMonoChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2041 · function

```
bool Audio::FMixerSource::ComputeMonoChannelMap(Audio::FAlignedFloatBuffer & OutChannelMap)
```

AST · строки 2041–2170

```
2043 Если (IsUsingObjectBasedSpatialization())
2045   Если (WaveInstance->SpatializationMethod != ESoundSpatializationAlgorithm::SPATIALIZATION_HRTF && !bEditorWarnedChangedSpatialization)
2047     Записывает в bEditorWarnedChangedSpatialization значение true
2048     Вызывает UE_LOGF(LogAudioMixer, Warning, "Changing the spatialization method on a playing sound is not supported (WaveInstance: %ls)", *WaveInstance->WaveData->GetFullName())
2052   Возвращает ComputeStereoChannelMap(OutChannelMap)
2054 Иначе
2054   Если (WaveInstance->GetUseSpatialization() && (!FMath::IsNearlyEqual(WaveInstance->AbsoluteAzimuth, PreviousAzimuth, 0.01f) || MixerSourceVoice->NeedsSpeakerMap()))
2057     Записывает в PreviousAzimuth значение WaveInstance->AbsoluteAzimuth
2058     Вызывает OutChannelMap.Reset()
2059     Объявляет — int32 NumOutputChannels = MixerDevice->GetNumDeviceChannels();
2061     Если (WaveInstance->NonSpatializedRadiusMode == ENonSpatializedRadiusSpeakerMapMode::OmniDirectional)
2063       Объявляет — float DefaultOmniAmount = 1.0f / NumOutputChannels;
2064       Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, WaveInstance->AbsoluteAzimuth, SpatializationParams.NonSpatializedAmount, nullptr, DefaultOmniAmount, OutChannelMap)
2066     Иначе
2066       Если (WaveInstance->NonSpatializedRadiusMode == ENonSpatializedRadiusSpeakerMapMode::Direct2D)
2070         Объявляет — auto CreateOmniMap = [this]() -> TMap<EAudioMixerChannel::Type, float> { EMonoChannelUpmixMethod MonoUpmixMethod = MixerDevice->GetMonoChannelUpmixMethod(); TMap<EAudioMixerChannel::Type, float> OmniMap; if (MonoUpmixMethod == EMonoChannelUpmixMethod::FullVolume) { OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixFullVolume); OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixFullVolume); } else if (MonoUpmixMethod == EMonoChannelUpmixMethod::EqualPower) { OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixEqualPower); OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixEqualPower); } else { check(MonoUpmixMethod == EMonoChannelUpmixMethod::Linear); OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixLinear); OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixLinear); } return OmniMap; };
2094         Объявляет — static const TMap<EAudioMixerChannel::Type, float> OmniMap = CreateOmniMap();
2095         Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, WaveInstance->AbsoluteAzimuth, SpatializationParams.NonSpatializedAmount, &OmniMap, 0.0f, OutChannelMap)
2097       Иначе
2097         Если (WaveInstance->NonSpatializedRadiusMode == ENonSpatializedRadiusSpeakerMapMode::Surround2D)
2101           Объявляет — auto CreateOmniMap = [this, &NumOutputChannels]() -> TMap<EAudioMixerChannel::Type, float> { EMonoChannelUpmixMethod MonoUpmixMethod = MixerDevice->GetMonoChannelUpmixMethod(); TMap<EAudioMixerChannel::Type, float> OmniMap; if (MonoUpmixMethod == EMonoChannelUpmixMethod::FullVolume) { OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixFullVolume); OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixFullVolume); if (NumOutputChannels == 8) { OmniMap.Add(EAudioMixerChannel::BackLeft, Audio::MonoUpmixFullVolume); OmniMap.Add(EAudioMixerChannel::BackRight, Audio::MonoUpmixFullVolume); } else if (NumOutputChannels == 6) { OmniMap.Add(EAudioMixerChannel::SideLeft, Audio::MonoUpmixFullVolume); OmniMap.Add(EAudioMixerChannel::SideRight, Audio::MonoUpmixFullVolume); } } else if (MonoUpmixMethod == EMonoChannelUpmixMethod::EqualPower) { OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixEqualPower); OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixEqualPower); if (NumOutputChannels == 8) { OmniMap.Add(EAudioMixerChannel::BackLeft, Audio::MonoUpmixEqualPower); OmniMap.Add(EAudioMixerChannel::BackRight, Audio::MonoUpmixEqualPower); } else { OmniMap.Add(EAudioMixerChannel::SideLeft, Audio::MonoUpmixEqualPower); OmniMap.Add(EAudioMixerChannel::SideRight, Audio::MonoUpmixEqualPower); } } else { check(MonoUpmixMethod == EMonoChannelUpmixMethod::Linear); OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixLinear); OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixLinear); if (NumOutputChannels == 8) { OmniMap.Add(EAudioMixerChannel::BackLeft, Audio::MonoUpmixLinear); OmniMap.Add(EAudioMixerChannel::BackRight, Audio::MonoUpmixLinear); } else if (NumOutputChannels == 6) { OmniMap.Add(EAudioMixerChannel::SideLeft, Audio::MonoUpmixLinear); OmniMap.Add(EAudioMixerChannel::SideRight, Audio::MonoUpmixLinear); } } return OmniMap; };
2156           Объявляет — static const TMap<EAudioMixerChannel::Type, float> OmniMap = CreateOmniMap();
2157           Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, WaveInstance->AbsoluteAzimuth, SpatializationParams.NonSpatializedAmount, &OmniMap, 0.0f, OutChannelMap)
2159     Возвращает true
2161   Иначе
2161     Если (!OutChannelMap.Num() || (IsSpatializationCVarEnabled() != bPrevAllowedSpatializationSetting))
2164       Вызывает MixerDevice->Get2DChannelMap(bIsVorbis, 1, WaveInstance->bCenterChannelOnly, OutChannelMap)
2165       Возвращает true
2169 Возвращает false
```

<a id="sym-1180191"></a>

## Audio::FMixerSource::ComputeMonoChannelMap::__anon8a2458c10302

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2071 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeMonoChannelMap::__anon8a2458c10302()
```

Лямбда AST · строки 2071–2092

```
2070 Захват лямбды — [this]
2072 Объявляет — EMonoChannelUpmixMethod MonoUpmixMethod = MixerDevice->GetMonoChannelUpmixMethod();
2073 Объявляет — TMap<EAudioMixerChannel::Type, float> OmniMap;
2075 Если (MonoUpmixMethod == EMonoChannelUpmixMethod::FullVolume)
2077   Вызывает OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixFullVolume)
2078   Вызывает OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixFullVolume)
2080 Иначе
2080   Если (MonoUpmixMethod == EMonoChannelUpmixMethod::EqualPower)
2082     Вызывает OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixEqualPower)
2083     Вызывает OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixEqualPower)
2085   Иначе
2087     Вызывает check(MonoUpmixMethod == EMonoChannelUpmixMethod::Linear)
2088     Вызывает OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixLinear)
2089     Вызывает OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixLinear)
2091 Возвращает OmniMap
```

<a id="sym-1180192"></a>

## Audio::FMixerSource::ComputeMonoChannelMap::__anon8a2458c10402

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2102 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeMonoChannelMap::__anon8a2458c10402()
```

Лямбда AST · строки 2102–2154

```
2101 Захват лямбды — [this, &NumOutputChannels]
2103 Объявляет — EMonoChannelUpmixMethod MonoUpmixMethod = MixerDevice->GetMonoChannelUpmixMethod();
2105 Объявляет — TMap<EAudioMixerChannel::Type, float> OmniMap;
2107 Если (MonoUpmixMethod == EMonoChannelUpmixMethod::FullVolume)
2109   Вызывает OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixFullVolume)
2110   Вызывает OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixFullVolume)
2111   Если (NumOutputChannels == 8)
2113     Вызывает OmniMap.Add(EAudioMixerChannel::BackLeft, Audio::MonoUpmixFullVolume)
2114     Вызывает OmniMap.Add(EAudioMixerChannel::BackRight, Audio::MonoUpmixFullVolume)
2116   Иначе
2116     Если (NumOutputChannels == 6)
2118       Вызывает OmniMap.Add(EAudioMixerChannel::SideLeft, Audio::MonoUpmixFullVolume)
2119       Вызывает OmniMap.Add(EAudioMixerChannel::SideRight, Audio::MonoUpmixFullVolume)
2122 Иначе
2122   Если (MonoUpmixMethod == EMonoChannelUpmixMethod::EqualPower)
2124     Вызывает OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixEqualPower)
2125     Вызывает OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixEqualPower)
2126     Если (NumOutputChannels == 8)
2128       Вызывает OmniMap.Add(EAudioMixerChannel::BackLeft, Audio::MonoUpmixEqualPower)
2129       Вызывает OmniMap.Add(EAudioMixerChannel::BackRight, Audio::MonoUpmixEqualPower)
2131     Иначе
2133       Вызывает OmniMap.Add(EAudioMixerChannel::SideLeft, Audio::MonoUpmixEqualPower)
2134       Вызывает OmniMap.Add(EAudioMixerChannel::SideRight, Audio::MonoUpmixEqualPower)
2137   Иначе
2139     Вызывает check(MonoUpmixMethod == EMonoChannelUpmixMethod::Linear)
2140     Вызывает OmniMap.Add(EAudioMixerChannel::FrontLeft, Audio::MonoUpmixLinear)
2141     Вызывает OmniMap.Add(EAudioMixerChannel::FrontRight, Audio::MonoUpmixLinear)
2142     Если (NumOutputChannels == 8)
2144       Вызывает OmniMap.Add(EAudioMixerChannel::BackLeft, Audio::MonoUpmixLinear)
2145       Вызывает OmniMap.Add(EAudioMixerChannel::BackRight, Audio::MonoUpmixLinear)
2147     Иначе
2147       Если (NumOutputChannels == 6)
2149         Вызывает OmniMap.Add(EAudioMixerChannel::SideLeft, Audio::MonoUpmixLinear)
2150         Вызывает OmniMap.Add(EAudioMixerChannel::SideRight, Audio::MonoUpmixLinear)
2153 Возвращает OmniMap
```

<a id="sym-1180193"></a>

## Audio::FMixerSource::ComputeStereoChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2172 · function

```
bool Audio::FMixerSource::ComputeStereoChannelMap(Audio::FAlignedFloatBuffer & OutChannelMap)
```

AST · строки 2172–2318

```
2175 Если (WaveInstance->GetUseSpatialization() && (!FMath::IsNearlyEqual(WaveInstance->AbsoluteAzimuth, PreviousAzimuth, 0.01f) || MixerSourceVoice->NeedsSpeakerMap()))
2178   Если (GetNumChannels() == 2)
2180     Вызывает UpdateStereoEmitterPositions()
2184   Если (!IsUsingObjectBasedSpatialization())
2186     Объявляет — float AzimuthOffset = 0.0f;
2188     Объявляет — float LeftAzimuth = 90.0f;
2189     Объявляет — float RightAzimuth = 270.0f;
2191     Объявляет — const float DistanceToUse = UseListenerOverrideForSpreadCVar ? WaveInstance->ListenerToSoundDistance : WaveInstance->ListenerToSoundDistanceForPanning;
2193     Если (DistanceToUse > KINDA_SMALL_NUMBER)
2195       Записывает в AzimuthOffset значение FMath::Atan(0.5f * WaveInstance->StereoSpread / DistanceToUse)
2196       Записывает в AzimuthOffset значение FMath::RadiansToDegrees(AzimuthOffset)
2198       Записывает в LeftAzimuth значение WaveInstance->AbsoluteAzimuth - AzimuthOffset
2199       Если (LeftAzimuth < 0.0f)
2201         Обновляет LeftAzimuth операцией += с 360.0f
2204       Записывает в RightAzimuth значение WaveInstance->AbsoluteAzimuth + AzimuthOffset
2205       Если (RightAzimuth > 360.0f)
2207         Обновляет RightAzimuth операцией -= с 360.0f
2212     Вызывает OutChannelMap.Reset()
2214     Объявляет — int32 NumOutputChannels = MixerDevice->GetNumDeviceChannels();
2216     Если (WaveInstance->NonSpatializedRadiusMode == ENonSpatializedRadiusSpeakerMapMode::OmniDirectional)
2218       Объявляет — float DefaultOmniAmount = 1.0f / NumOutputChannels;
2219       Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, LeftAzimuth, SpatializationParams.NonSpatializedAmount, nullptr, DefaultOmniAmount, OutChannelMap)
2220       Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, RightAzimuth, SpatializationParams.NonSpatializedAmount, nullptr, DefaultOmniAmount, OutChannelMap)
2222     Иначе
2222       Если (WaveInstance->NonSpatializedRadiusMode == ENonSpatializedRadiusSpeakerMapMode::Direct2D)
2225         Объявляет — auto CreateLeftOmniMap = []() -> TMap<EAudioMixerChannel::Type, float> { TMap<EAudioMixerChannel::Type, float> LeftOmniMap; LeftOmniMap.Add(EAudioMixerChannel::FrontLeft, 1.0f); return LeftOmniMap; };
2232         Объявляет — auto CreateRightOmniMap = []() -> TMap<EAudioMixerChannel::Type, float> { TMap<EAudioMixerChannel::Type, float> RightOmniMap; RightOmniMap.Add(EAudioMixerChannel::FrontRight, 1.0f); return RightOmniMap; };
2239         Объявляет — static const TMap<EAudioMixerChannel::Type, float> LeftOmniMap = CreateLeftOmniMap();
2240         Объявляет — static const TMap<EAudioMixerChannel::Type, float> RightOmniMap = CreateRightOmniMap();
2242         Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, LeftAzimuth, SpatializationParams.NonSpatializedAmount, &LeftOmniMap, 0.0f, OutChannelMap)
2243         Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, RightAzimuth, SpatializationParams.NonSpatializedAmount, &RightOmniMap, 0.0f, OutChannelMap)
2245       Иначе
2249         Если (NumOutputChannels == 2 || NumOutputChannels == 6)
2252           Объявляет — auto CreateLeftOmniMap = []() -> TMap<EAudioMixerChannel::Type, float> { TMap<EAudioMixerChannel::Type, float> LeftOmniMap; LeftOmniMap.Add(EAudioMixerChannel::FrontLeft, 1.0f); LeftOmniMap.Add(EAudioMixerChannel::SideLeft, 1.0f); return LeftOmniMap; };
2261           Объявляет — auto CreateRightOmniMap = []() -> TMap<EAudioMixerChannel::Type, float> { TMap<EAudioMixerChannel::Type, float> RightOmniMap; RightOmniMap.Add(EAudioMixerChannel::FrontRight, 1.0f); RightOmniMap.Add(EAudioMixerChannel::SideRight, 1.0f); return RightOmniMap; };
2270           Объявляет — static const TMap<EAudioMixerChannel::Type, float> LeftOmniMap = CreateLeftOmniMap();
2271           Объявляет — static const TMap<EAudioMixerChannel::Type, float> RightOmniMap = CreateRightOmniMap();
2273           Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, LeftAzimuth, SpatializationParams.NonSpatializedAmount, &LeftOmniMap, 0.0f, OutChannelMap)
2274           Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, RightAzimuth, SpatializationParams.NonSpatializedAmount, &RightOmniMap, 0.0f, OutChannelMap)
2278         Иначе
2278           Если (NumOutputChannels == 8)
2281             Объявляет — auto CreateLeftOmniMap = []() -> TMap<EAudioMixerChannel::Type, float> { TMap<EAudioMixerChannel::Type, float> LeftOmniMap; LeftOmniMap.Add(EAudioMixerChannel::FrontLeft, 1.0f); LeftOmniMap.Add(EAudioMixerChannel::BackLeft, 1.0f); return LeftOmniMap; };
2290             Объявляет — auto CreateRightOmniMap = []() -> TMap<EAudioMixerChannel::Type, float> { TMap<EAudioMixerChannel::Type, float> RightOmniMap; RightOmniMap.Add(EAudioMixerChannel::FrontRight, 1.0f); RightOmniMap.Add(EAudioMixerChannel::BackRight, 1.0f); return RightOmniMap; };
2299             Объявляет — static const TMap<EAudioMixerChannel::Type, float> LeftOmniMap = CreateLeftOmniMap();
2300             Объявляет — static const TMap<EAudioMixerChannel::Type, float> RightOmniMap = CreateRightOmniMap();
2302             Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, LeftAzimuth, SpatializationParams.NonSpatializedAmount, &LeftOmniMap, 0.0f, OutChannelMap)
2303             Вызывает MixerDevice->Get3DChannelMap(NumOutputChannels, WaveInstance, RightAzimuth, SpatializationParams.NonSpatializedAmount, &RightOmniMap, 0.0f, OutChannelMap)
2307     Возвращает true
2311 Если (!OutChannelMap.Num() || (IsSpatializationCVarEnabled() != bPrevAllowedSpatializationSetting))
2313   Вызывает MixerDevice->Get2DChannelMap(bIsVorbis, 2, WaveInstance->bCenterChannelOnly, OutChannelMap)
2314   Возвращает true
2317 Возвращает false
```

<a id="sym-1180194"></a>

## Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10502

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2226 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10502()
```

Лямбда AST · строки 2226–2230

```
2225 Захват лямбды — []
2227 Объявляет — TMap<EAudioMixerChannel::Type, float> LeftOmniMap;
2228 Вызывает LeftOmniMap.Add(EAudioMixerChannel::FrontLeft, 1.0f)
2229 Возвращает LeftOmniMap
```

<a id="sym-1180195"></a>

## Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10602

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2233 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10602()
```

Лямбда AST · строки 2233–2237

```
2232 Захват лямбды — []
2234 Объявляет — TMap<EAudioMixerChannel::Type, float> RightOmniMap;
2235 Вызывает RightOmniMap.Add(EAudioMixerChannel::FrontRight, 1.0f)
2236 Возвращает RightOmniMap
```

<a id="sym-1180196"></a>

## Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10702

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2253 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10702()
```

Лямбда AST · строки 2253–2259

```
2252 Захват лямбды — []
2254 Объявляет — TMap<EAudioMixerChannel::Type, float> LeftOmniMap;
2255 Вызывает LeftOmniMap.Add(EAudioMixerChannel::FrontLeft, 1.0f)
2256 Вызывает LeftOmniMap.Add(EAudioMixerChannel::SideLeft, 1.0f)
2258 Возвращает LeftOmniMap
```

<a id="sym-1180197"></a>

## Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10802

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2262 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10802()
```

Лямбда AST · строки 2262–2268

```
2261 Захват лямбды — []
2263 Объявляет — TMap<EAudioMixerChannel::Type, float> RightOmniMap;
2264 Вызывает RightOmniMap.Add(EAudioMixerChannel::FrontRight, 1.0f)
2265 Вызывает RightOmniMap.Add(EAudioMixerChannel::SideRight, 1.0f)
2267 Возвращает RightOmniMap
```

<a id="sym-1180198"></a>

## Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10902

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2282 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10902()
```

Лямбда AST · строки 2282–2288

```
2281 Захват лямбды — []
2283 Объявляет — TMap<EAudioMixerChannel::Type, float> LeftOmniMap;
2284 Вызывает LeftOmniMap.Add(EAudioMixerChannel::FrontLeft, 1.0f)
2285 Вызывает LeftOmniMap.Add(EAudioMixerChannel::BackLeft, 1.0f)
2287 Возвращает LeftOmniMap
```

<a id="sym-1180199"></a>

## Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10a02

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2291 · function

```
TMap<EAudioMixerChannel::Type,float> Audio::FMixerSource::ComputeStereoChannelMap::__anon8a2458c10a02()
```

Лямбда AST · строки 2291–2297

```
2290 Захват лямбды — []
2292 Объявляет — TMap<EAudioMixerChannel::Type, float> RightOmniMap;
2293 Вызывает RightOmniMap.Add(EAudioMixerChannel::FrontRight, 1.0f)
2294 Вызывает RightOmniMap.Add(EAudioMixerChannel::BackRight, 1.0f)
2296 Возвращает RightOmniMap
```

<a id="sym-1180200"></a>

## Audio::FMixerSource::ComputeChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2320 · function

```
bool Audio::FMixerSource::ComputeChannelMap(const int32 NumSourceChannels,Audio::FAlignedFloatBuffer & OutChannelMap)
```

AST · строки 2320–2336

```
2322 Если (NumSourceChannels == 1)
2324   Возвращает ComputeMonoChannelMap(OutChannelMap)
2326 Иначе
2326   Если (NumSourceChannels == 2)
2328     Возвращает ComputeStereoChannelMap(OutChannelMap)
2330   Иначе
2330     Если (!OutChannelMap.Num())
2332       Вызывает MixerDevice->Get2DChannelMap(bIsVorbis, NumSourceChannels, WaveInstance->bCenterChannelOnly, OutChannelMap)
2333       Возвращает true
2335 Возвращает false
```

<a id="sym-1180201"></a>

## Audio::FMixerSource::UseObjectBasedSpatialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2338 · function

```
bool Audio::FMixerSource::UseObjectBasedSpatialization() const
```

AST · строки 2338–2343

```
2340 Возвращает (GetNumChannels() <= MixerDevice->GetCurrentSpatializationPluginInterfaceInfo().MaxChannelsSupportedBySpatializationPlugin && AudioDevice->IsSpatializationPluginEnabled() && WaveInstance->SpatializationMethod == ESoundSpatializationAlgorithm::SPATIALIZATION_HRTF)
```

<a id="sym-1180202"></a>

## Audio::FMixerSource::IsUsingObjectBasedSpatialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2345 · function

```
bool Audio::FMixerSource::IsUsingObjectBasedSpatialization() const
```

AST · строки 2345–2359

```
2347 Объявляет — bool bIsUsingObjectBaseSpatialization = UseObjectBasedSpatialization();
2349 Если (MixerSourceVoice)
2355   Объявляет — bool bDefaultIfNoSourceId = true;
2356   Обновляет bIsUsingObjectBaseSpatialization операцией &= с MixerSourceVoice->IsUsingHRTFSpatializer(bDefaultIfNoSourceId)
2358 Возвращает bIsUsingObjectBaseSpatialization
```

<a id="sym-1180203"></a>

## Audio::FMixerSource::UseSpatializationPlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2361 · function

```
bool Audio::FMixerSource::UseSpatializationPlugin() const
```

AST · строки 2361–2366

```
2363 Возвращает (GetNumChannels() <= MixerDevice->GetCurrentSpatializationPluginInterfaceInfo().MaxChannelsSupportedBySpatializationPlugin) && AudioDevice->IsSpatializationPluginEnabled() && WaveInstance->SpatializationPluginSettings != nullptr
```

<a id="sym-1180204"></a>

## Audio::FMixerSource::UseOcclusionPlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2368 · function

```
bool Audio::FMixerSource::UseOcclusionPlugin() const
```

AST · строки 2368–2373

```
2370 Возвращает (GetNumChannels() == 1 || GetNumChannels() == 2) && AudioDevice->IsOcclusionPluginEnabled() && WaveInstance->OcclusionPluginSettings != nullptr
```

<a id="sym-1180205"></a>

## Audio::FMixerSource::UseReverbPlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2375 · function

```
bool Audio::FMixerSource::UseReverbPlugin() const
```

AST · строки 2375–2380

```
2377 Возвращает (GetNumChannels() == 1 || GetNumChannels() == 2) && AudioDevice->IsReverbPluginEnabled() && WaveInstance->ReverbPluginSettings != nullptr
```

<a id="sym-1180206"></a>

## Audio::FMixerSource::UseSourceDataOverridePlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.cpp, строка 2382 · function

```
bool Audio::FMixerSource::UseSourceDataOverridePlugin() const
```

AST · строки 2382–2387

```
2384 Возвращает (GetNumChannels() == 1 || GetNumChannels() == 2) && AudioDevice->IsSourceDataOverridePluginEnabled() && WaveInstance->SourceDataOverridePluginSettings != nullptr
```

<a id="sym-1180207"></a>

## Audio::FMixerSource::FMixerSource

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 35 · prototype

```
Audio::FMixerSource::FMixerSource(FAudioDevice * InAudioDevice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180153)

Комментарий исходника

```
Constructor.
```

<a id="sym-1180208"></a>

## Audio::FMixerSource::~FMixerSource

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 38 · prototype

```
Audio::FMixerSource::~FMixerSource()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180154)

Комментарий исходника

```
Destructor.
```

<a id="sym-1180209"></a>

## Audio::FMixerSource::Init

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 41 · prototype

```
bool Audio::FMixerSource::Init(FWaveInstance * InWaveInstance)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180156)

Комментарий исходника

```
~ Begin FSoundSource Interface
```

<a id="sym-1180210"></a>

## Audio::FMixerSource::Update

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 42 · prototype

```
void Audio::FMixerSource::Update()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180159)

<a id="sym-1180211"></a>

## Audio::FMixerSource::PrepareForInitialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 43 · prototype

```
bool Audio::FMixerSource::PrepareForInitialization(FWaveInstance * InWaveInstance)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180160)

<a id="sym-1180212"></a>

## Audio::FMixerSource::IsPreparedToInit

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 44 · prototype

```
bool Audio::FMixerSource::IsPreparedToInit()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180161)

<a id="sym-1180213"></a>

## Audio::FMixerSource::IsInitialized

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 45 · prototype

```
bool Audio::FMixerSource::IsInitialized() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180162)

<a id="sym-1180214"></a>

## Audio::FMixerSource::Play

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 46 · prototype

```
void Audio::FMixerSource::Play()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180163)

<a id="sym-1180215"></a>

## Audio::FMixerSource::Stop

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 47 · prototype

```
void Audio::FMixerSource::Stop()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180164)

<a id="sym-1180216"></a>

## Audio::FMixerSource::StopNow

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 48 · prototype

```
void Audio::FMixerSource::StopNow()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180165)

<a id="sym-1180217"></a>

## Audio::FMixerSource::IsStopping

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 49 · function

```
bool Audio::FMixerSource::IsStopping()
```

AST · строки 49–49

```
49 Возвращает bIsStopping
```

<a id="sym-1180218"></a>

## Audio::FMixerSource::Pause

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 50 · prototype

```
void Audio::FMixerSource::Pause()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180166)

<a id="sym-1180219"></a>

## Audio::FMixerSource::IsFinished

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 51 · prototype

```
bool Audio::FMixerSource::IsFinished()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180167)

<a id="sym-1180220"></a>

## Audio::FMixerSource::GetPlaybackPercent

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 52 · prototype

```
float Audio::FMixerSource::GetPlaybackPercent() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180168)

<a id="sym-1180221"></a>

## Audio::FMixerSource::GetNumFramesPlayed

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 53 · prototype

```
int64 Audio::FMixerSource::GetNumFramesPlayed() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180169)

<a id="sym-1180222"></a>

## Audio::FMixerSource::GetEnvelopeValue

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 54 · prototype

```
float Audio::FMixerSource::GetEnvelopeValue() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180170)

<a id="sym-1180223"></a>

## Audio::FMixerSource::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 55 · prototype

```
float Audio::FMixerSource::GetRelativeRenderCost() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180171)

<a id="sym-1180224"></a>

## Audio::FMixerSource::OnBeginGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 59 · prototype

```
void Audio::FMixerSource::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180172)

Комментарий исходника

```
~ Begin ISourceListener
```

<a id="sym-1180225"></a>

## Audio::FMixerSource::OnDone

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 60 · prototype

```
void Audio::FMixerSource::OnDone()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180173)

<a id="sym-1180226"></a>

## Audio::FMixerSource::OnEffectTailsDone

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 61 · prototype

```
void Audio::FMixerSource::OnEffectTailsDone()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180174)

<a id="sym-1180227"></a>

## Audio::FMixerSource::OnLoopEnd

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 62 · function

```
void Audio::FMixerSource::OnLoopEnd()
```

Выполняет присваивание bLoopCallback из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в bLoopCallback значение true
```

<a id="sym-1180228"></a>

## Audio::FMixerSource::SetupBusData

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 68 · prototype

```
void Audio::FMixerSource::SetupBusData(TArray<FInitAudioBusSend> * OutAudioBusSends=nullptr,bool bEnableBusSends=true)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180157)

Комментарий исходника

```
Initializes the bus sends.
```

<a id="sym-1180229"></a>

## Audio::FMixerSource::FreeResources

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 71 · prototype

```
void Audio::FMixerSource::FreeResources()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180175)

Комментарий исходника

```
Frees any resources for this sound source.
```

<a id="sym-1180230"></a>

## Audio::FMixerSource::UpdatePitch

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 74 · prototype

```
void Audio::FMixerSource::UpdatePitch()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180176)

Комментарий исходника

```
Updates the pitch parameter set from the game thread.
```

<a id="sym-1180231"></a>

## Audio::FMixerSource::UpdateVolume

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 77 · prototype

```
void Audio::FMixerSource::UpdateVolume()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180178)

Комментарий исходника

```
Updates the volume parameter set from the game thread.
```

<a id="sym-1180232"></a>

## Audio::FMixerSource::UpdateSpatialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 80 · prototype

```
void Audio::FMixerSource::UpdateSpatialization()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180179)

Комментарий исходника

```
Gets updated spatialization information for the voice.
```

<a id="sym-1180233"></a>

## Audio::FMixerSource::UpdateEffects

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 83 · prototype

```
void Audio::FMixerSource::UpdateEffects()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180181)

Комментарий исходника

```
Updates and source effect on this voice.
```

<a id="sym-1180234"></a>

## Audio::FMixerSource::UpdateModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 86 · prototype

```
void Audio::FMixerSource::UpdateModulation()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180182)

Комментарий исходника

```
Updates the Modulation Routing settings on this voice.
```

<a id="sym-1180235"></a>

## Audio::FMixerSource::UpdateSourceBusSends

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 89 · prototype

```
void Audio::FMixerSource::UpdateSourceBusSends()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180183)

Комментарий исходника

```
Updates source bus send levels based on game data.
```

<a id="sym-1180236"></a>

## Audio::FMixerSource::UpdateChannelMaps

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 92 · prototype

```
void Audio::FMixerSource::UpdateChannelMaps()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180184)

Комментарий исходника

```
Updates the channel map of the sound if its a 3d sound.
```

<a id="sym-1180237"></a>

## Audio::FMixerSource::UpdateRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 95 · prototype

```
void Audio::FMixerSource::UpdateRelativeRenderCost()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180185)

Комментарий исходника

```
Updates the relative render cost estimate of the playing sound source.
```

<a id="sym-1180238"></a>

## Audio::FMixerSource::UpdateCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 98 · prototype

```
void Audio::FMixerSource::UpdateCPUCoreUtilization()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180186)

<a id="sym-1180239"></a>

## Audio::FMixerSource::SendSoundWaveStartTraceMessage

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 102 · prototype

```
void Audio::FMixerSource::SendSoundWaveStartTraceMessage() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180187)

<a id="sym-1180240"></a>

## Audio::FMixerSource::SendSoundWaveStopTraceMessage

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 103 · prototype

```
void Audio::FMixerSource::SendSoundWaveStopTraceMessage() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180188)

<a id="sym-1180241"></a>

## Audio::FMixerSource::UpdateIsAlivePingTraceMessage

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 104 · prototype

```
void Audio::FMixerSource::UpdateIsAlivePingTraceMessage() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180189)

<a id="sym-1180242"></a>

## Audio::FMixerSource::ComputeMonoChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 108 · prototype

```
bool Audio::FMixerSource::ComputeMonoChannelMap(Audio::FAlignedFloatBuffer & OutChannelMap)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180190)

Комментарий исходника

```
Computes the mono-channel map.
```

<a id="sym-1180243"></a>

## Audio::FMixerSource::ComputeStereoChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 111 · prototype

```
bool Audio::FMixerSource::ComputeStereoChannelMap(Audio::FAlignedFloatBuffer & OutChannelMap)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180193)

Комментарий исходника

```
Computes the stereo-channel map.
```

<a id="sym-1180244"></a>

## Audio::FMixerSource::ComputeChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 114 · prototype

```
bool Audio::FMixerSource::ComputeChannelMap(const int32 NumSourceChannels,Audio::FAlignedFloatBuffer & OutChannelMap)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180200)

Комментарий исходника

```
Compute the channel map based on the number of output and source channels.
```

<a id="sym-1180245"></a>

## Audio::FMixerSource::UseObjectBasedSpatialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 117 · prototype

```
bool Audio::FMixerSource::UseObjectBasedSpatialization() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180201)

Комментарий исходника

```
Whether or not we should create the source voice with the HRTF spatializer.
```

<a id="sym-1180246"></a>

## Audio::FMixerSource::IsUsingObjectBasedSpatialization

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 120 · prototype

```
bool Audio::FMixerSource::IsUsingObjectBasedSpatialization() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180202)

Комментарий исходника

```
Whether or not existing or new sources will use the HRTF spatializer.
```

<a id="sym-1180247"></a>

## Audio::FMixerSource::UseSpatializationPlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 123 · prototype

```
bool Audio::FMixerSource::UseSpatializationPlugin() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180203)

Комментарий исходника

```
Whether or not to use the spatialization plugin.
```

<a id="sym-1180248"></a>

## Audio::FMixerSource::UseOcclusionPlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 126 · prototype

```
bool Audio::FMixerSource::UseOcclusionPlugin() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180204)

Комментарий исходника

```
Whether or not to use the occlusion plugin.
```

<a id="sym-1180249"></a>

## Audio::FMixerSource::UseReverbPlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 129 · prototype

```
bool Audio::FMixerSource::UseReverbPlugin() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180205)

Комментарий исходника

```
Whether or not to use the reverb plugin.
```

<a id="sym-1180250"></a>

## Audio::FMixerSource::UseSourceDataOverridePlugin

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 132 · prototype

```
bool Audio::FMixerSource::UseSourceDataOverridePlugin() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180206)

Комментарий исходника

```
Whether or not to use the source data override plugin
```

<a id="sym-1180251"></a>

## Audio::FMixerSource::GetInheritedSubmixVolumeModulation

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 135 · prototype

```
float Audio::FMixerSource::GetInheritedSubmixVolumeModulation() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180177)

Комментарий исходника

```
Gets an accumulated volume value based on the Modulation Destination data of the WaveInstance's submix and all of the submix's ancestors
```

<a id="sym-1180252"></a>

## Audio::FMixerSource::UpdateSubmixSendLevels

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 138 · prototype

```
void Audio::FMixerSource::UpdateSubmixSendLevels(const FSoundSubmixSendInfoBase & InSendInfo,EMixerSourceSubmixSendStage InSendStage,TSet<FMixerSubmixWeakPtr> & OutTouchedSubmixes)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180180)

<a id="sym-1180253"></a>

## Audio::FMixerSource::Is3D

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 140 · prototype

```
bool Audio::FMixerSource::Is3D(const FSoundBuffer * SoundBuffer) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180155)

<a id="sym-1180254"></a>

## LexToString

Source/Runtime/AudioMixer/Private/AudioMixerSource.h, строка 219 · function

```
const TCHAR * LexToString(const Audio::EMixerSourceInitializationState State)
```

AST · строки 219–229

```
221 Выбор ветви — switch(State)
223   Ветка Audio::EMixerSourceInitializationState::Initialized
223     Возвращает TEXT("Initialized")
224   Ветка Audio::EMixerSourceInitializationState::NotInitialized
224     Возвращает TEXT("NotInitialized")
225   Ветка Audio::EMixerSourceInitializationState::Initializing
225     Возвращает TEXT("Initializing")
226   Ветка default
226     Выходит из ближайшего цикла или switch — break;
228 Возвращает TEXT("Unknown")
```

<a id="sym-1180255"></a>

## Audio::FRawPCMDataBuffer::GetNextBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 32 · function

```
bool Audio::FRawPCMDataBuffer::GetNextBuffer(TArrayView<float> OutSourceBufferPtr,const uint32 NumSampleToGet)
```

AST · строки 32–72

```
35 Объявляет — float* OutBufferPtr = OutSourceBufferPtr.GetData();
36 Объявляет — int16* DataPtr = (int16*)Data;
38 Если (LoopCount == Audio::LOOP_FOREVER)
40   Объявляет — bool bIsFinishedOrLooped = false;
41   Цикл — for (uint32 Sample = 0; Sample < NumSampleToGet; ++Sample)
43     Записывает в OutBufferPtr[Sample] значение DataPtr[CurrentSample++] / 32768.0f
46     Если (CurrentSample >= NumSamples)
48       Записывает в CurrentSample значение 0
49       Записывает в bIsFinishedOrLooped значение true
52   Возвращает bIsFinishedOrLooped
54 Иначе
54   Если (CurrentSample < NumSamples)
56     Объявляет — uint32 Sample = 0;
57     Цикл с условием — while (Sample < NumSampleToGet && CurrentSample < NumSamples)
59       Записывает в OutBufferPtr[Sample++] значение (float)DataPtr[CurrentSample++] / 32768.0f
63     Вызывает FMemory::Memzero(&OutBufferPtr[Sample], (NumSampleToGet - Sample) * sizeof(float))
65   Иначе
67     Вызывает FMemory::Memzero(OutBufferPtr, NumSampleToGet * sizeof(float))
71 Возвращает CurrentSample >= NumSamples
```

<a id="sym-1180256"></a>

## Audio::FMixerSourceBuffer::Create

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 74 · function

```
TSharedPtr<FMixerSourceBuffer,ESPMode::ThreadSafe> Audio::FMixerSourceBuffer::Create(FMixerSourceBufferInitArgs & InArgs,TArray<FAudioParameter> && InDefaultParams)
```

AST · строки 74–90

```
76 Вызывает LLM_SCOPE(ELLMTag::AudioMixer)
78 Вызывает check(InArgs.SoundWave && InArgs.Buffer)
81 Если (InArgs.SoundWave->HasError())
83   Вызывает UE_LOGF(LogAudioMixer, VeryVerbose, "FMixerSourceBuffer::Create failed as '%ls' is flagged as containing errors", *InArgs.SoundWave->GetName())
84   Возвращает {}
87 Объявляет — TSharedPtr<FMixerSourceBuffer, ESPMode::ThreadSafe> NewSourceBuffer = MakeShareable(new FMixerSourceBuffer(InArgs, MoveTemp(InDefaultParams)));
89 Возвращает NewSourceBuffer
```

<a id="sym-1180257"></a>

## Audio::FMixerSourceBuffer::FMixerSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 92 · function

```
Audio::FMixerSourceBuffer::FMixerSourceBuffer(FMixerSourceBufferInitArgs & InArgs,TArray<FAudioParameter> && InDefaultParams)
```

AST · строки 92–149

```
93 Инициализирует — : NumBuffersQueued(0) , CurrentBuffer(0) , SoundWave(InArgs.SoundWave) , AsyncRealtimeAudioTask(nullptr) , DecompressionState(nullptr) , LoopingMode(InArgs.LoopingMode) , NumChannels(InArgs.Buffer->NumChannels) , BufferType(InArgs.Buffer->GetType()) , NumPrecacheFrames(InArgs.SoundWave->NumPrecacheFrames) , AuioDeviceID(InArgs.AudioDeviceID) , InstanceID(InArgs.InstanceID) , WaveName(InArgs.SoundWave->GetFName()) #if ENABLE_AUDIO_DEBUG , SampleRate(InArgs.SampleRate) #endif // ENABLE_AUDIO_DEBUG , bInitialized(false) , bBufferFinished(false) , bPlayedCachedBuffer(false) , bIsSeeking(InArgs.bIsSeeking) , bLoopCallback(false) , bProcedural(InArgs.SoundWave->bProcedural) , bIsBus(InArgs.SoundWave->bIsSourceBus) , bForceSyncDecode(InArgs.bForceSyncDecode) , bHasError(false)
119 Вызывает InArgs.SoundWave->AddPlayingSource(this)
122 Если (bProcedural)
124   Объявляет — FSoundGeneratorInitParams InitParams;
125   Записывает в InitParams.AudioDeviceID значение InArgs.AudioDeviceID
126   Записывает в InitParams.AudioComponentId значение InArgs.AudioComponentID
127   Записывает в InitParams.SampleRate значение InArgs.SampleRate
128   Записывает в InitParams.AudioMixerNumOutputFrames значение InArgs.AudioMixerNumOutputFrames
129   Записывает в InitParams.NumChannels значение NumChannels
130   Записывает в InitParams.NumFramesPerCallback значение MONO_PCM_BUFFER_SAMPLES
131   Записывает в InitParams.InstanceID значение InArgs.InstanceID
132   Записывает в InitParams.bIsPreviewSound значение InArgs.bIsPreviewSound
133   Записывает в InitParams.StartTime значение InArgs.StartTime
135   Записывает в SoundGenerator значение InArgs.SoundWave->CreateSoundGenerator(InitParams, MoveTemp(InDefaultParams))
138   Записывает в LoopingMode значение LOOP_Never
142 Объявляет — const int32 NumBuffers = bProcedural ? 1 : Audio::MAX_BUFFERS_QUEUED;
144 Вызывает SourceVoiceBuffers.Reserve(NumBuffers)
145 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumBuffers; ++BufferIndex)
147   Вызывает SourceVoiceBuffers.Add(MakeShared<FAlignedFloatBuffer, ESPMode::ThreadSafe>())
```

<a id="sym-1180258"></a>

## Audio::FMixerSourceBuffer::~FMixerSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 151 · function

```
Audio::FMixerSourceBuffer::~FMixerSourceBuffer()
```

AST · строки 151–168

```
155 Объявляет — FScopeLock Lock(&SoundWaveCritSec);
159 Вызывает OnEndGenerate()
162 Вызывает DeleteDecoder()
164 Если (SoundWave)
166   Вызывает SoundWave->RemovePlayingSource(this)
```

<a id="sym-1180259"></a>

## Audio::FMixerSourceBuffer::SetDecoder

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 170 · function

```
void Audio::FMixerSourceBuffer::SetDecoder(ICompressedAudioInfo * InCompressedAudioInfo)
```

AST · строки 170–176

```
172 Если (DecompressionState == nullptr)
174   Записывает в DecompressionState значение InCompressedAudioInfo
```

<a id="sym-1180260"></a>

## Audio::FMixerSourceBuffer::SetPCMData

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 178 · function

```
void Audio::FMixerSourceBuffer::SetPCMData(const FRawPCMDataBuffer & InPCMDataBuffer)
```

AST · строки 178–182

```
180 Вызывает check(BufferType == EBufferType::PCM || BufferType == EBufferType::PCMPreview)
181 Записывает в RawPCMDataBuffer значение InPCMDataBuffer
```

<a id="sym-1180261"></a>

## Audio::FMixerSourceBuffer::SetCachedRealtimeFirstBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 184 · function

```
void Audio::FMixerSourceBuffer::SetCachedRealtimeFirstBuffers(TArray<uint8> && InPrecachedBuffers)
```

AST · строки 184–187

```
186 Записывает в CachedRealtimeFirstBuffer значение MoveTemp(InPrecachedBuffers)
```

<a id="sym-1180262"></a>

## Audio::FMixerSourceBuffer::Init

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 189 · function

```
bool Audio::FMixerSourceBuffer::Init()
```

AST · строки 189–216

```
194 Записывает в bInitialized значение true
196 Выбор ветви — switch (BufferType)
198   Ветка EBufferType::PCM
199   Ветка EBufferType::PCMPreview
200     Вызывает SubmitInitialPCMBuffers()
201     Выходит из ближайшего цикла или switch — break;
203   Ветка EBufferType::PCMRealTime
204   Ветка EBufferType::Streaming
205     Если (!bProcedural)
207       Вызывает SubmitInitialRealtimeBuffers()
209     Выходит из ближайшего цикла или switch — break;
211   Ветка EBufferType::Invalid
212     Выходит из ближайшего цикла или switch — break;
215 Возвращает true
```

<a id="sym-1180263"></a>

## Audio::FMixerSourceBuffer::OnBufferEnd

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 218 · function

```
void Audio::FMixerSourceBuffer::OnBufferEnd()
```

AST · строки 218–244

```
220 Если (bProcedural)
222   Завершает вызов без значения
225 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
228 Объявляет — const bool bBufferCompleted = (NumBuffersQueued == 0 && bBufferFinished);
231 Объявляет — const bool bProceduralStateBad = (bProcedural && !SoundWave);
236 Объявляет — const bool bDecompressionStateBad = (!bProcedural && DecompressionState == nullptr);
238 Если (!Lock.IsLocked() || bBufferCompleted || bProceduralStateBad || bDecompressionStateBad || bHasError)
240   Завершает вызов без значения
243 Вызывает ProcessRealTimeSource()
```

<a id="sym-1180264"></a>

## Audio::FMixerSourceBuffer::GetNumBuffersQueued

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 246 · function

```
int32 Audio::FMixerSourceBuffer::GetNumBuffersQueued() const
```

AST · строки 246–255

```
248 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
249 Если (Lock.IsLocked())
251   Возвращает NumBuffersQueued
254 Возвращает 0
```

<a id="sym-1180265"></a>

## Audio::FMixerSourceBuffer::GetNextBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 257 · function

```
TSharedPtr<FAlignedFloatBuffer,ESPMode::ThreadSafe> Audio::FMixerSourceBuffer::GetNextBuffer()
```

AST · строки 257–295

```
259 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
260 Если (!Lock.IsLocked())
262   Возвращает nullptr
265 Если (bProcedural)
268   Объявляет — FProceduralAudioTaskData NewTaskData;
271   Вызывает check(SoundGenerator.IsValid() || (SoundWave && SoundWave->bProcedural))
273   Объявляет — const int32 MaxSamples = SoundGenerator.IsValid() ? SoundGenerator->GetDesiredNumSamplesToRenderPerCallback() : MONO_PCM_BUFFER_SAMPLES * NumChannels;
274   Вызывает check(CurrentBuffer == 0)
275   Вызывает SourceVoiceBuffers[0]->SetNumUninitialized(MaxSamples, EAllowShrinking::No)
277   Записывает в NewTaskData.SoundGenerator значение SoundGenerator
278   Записывает в NewTaskData.AudioData значение SourceVoiceBuffers[0]->GetData()
279   Записывает в NewTaskData.NumSamples значение MaxSamples
281   Объявляет — FProceduralAudioTaskResults Results;
282   Вызывает DoProceduralRendering(NewTaskData, Results)
283   Вызывает FinishProceduralRendering(Results)
284   Записывает в bBufferFinished значение Results.bIsFinished
286   Возвращает SourceVoiceBuffers[0]
289 Объявляет — TSharedPtr<FAlignedFloatBuffer, ESPMode::ThreadSafe> NewBufferPtr;
290 Если (BufferQueue.Dequeue(NewBufferPtr))
292   Операция — --NumBuffersQueued
294 Возвращает NewBufferPtr
```

<a id="sym-1180266"></a>

## Audio::FMixerSourceBuffer::DoProceduralRendering

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 297 · function

```
void Audio::FMixerSourceBuffer::DoProceduralRendering(const FProceduralAudioTaskData & ProceduralTaskData,FProceduralAudioTaskResults & ProceduralResult)
```

AST · строки 297–346

```
299 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
300   Объявляет — FScopeDecodeTimer Timer(&ProceduralResult.CPUDuration);
302 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAsyncDecodeWorker_Procedural)
303 Если (ProceduralTaskData.SoundGenerator.IsValid())
306   Записывает в ProceduralResult.NumSamplesWritten значение ProceduralTaskData.SoundGenerator->GetNextBuffer(ProceduralTaskData.AudioData, ProceduralTaskData.NumSamples)
307   Записывает в ProceduralResult.bIsFinished значение ProceduralTaskData.SoundGenerator->IsFinished()
308   Записывает в ProceduralResult.RelativeRenderCost значение ProceduralTaskData.SoundGenerator->GetRelativeRenderCost()
310 Иначе
313   Если (!SoundWave || !SoundWave->IsGeneratingAudio())
316     Вызывает FMemory::Memzero(ProceduralTaskData.AudioData, ProceduralTaskData.NumSamples * sizeof(float))
317     Записывает в ProceduralResult.NumSamplesWritten значение ProceduralTaskData.NumSamples
318     Завершает вызов без значения
322   Объявляет — const EAudioMixerStreamDataFormat::Type FormatType = SoundWave->GetGeneratedPCMDataFormat();
323   Если (FormatType != EAudioMixerStreamDataFormat::Float)
325     Вызывает check(FormatType == EAudioMixerStreamDataFormat::Int16)
327     Объявляет — int32 ByteSize = NumChannels * ProceduralTaskData.NumSamples * sizeof(int16);
329     Объявляет — TArray<uint8> DecodeBuffer;
330     Вызывает DecodeBuffer.AddUninitialized(ByteSize)
332     Объявляет — const int32 NumBytesWritten = SoundWave->GeneratePCMData(DecodeBuffer.GetData(), ProceduralTaskData.NumSamples);
334     Вызывает check(NumBytesWritten <= ByteSize)
336     Записывает в ProceduralResult.NumSamplesWritten значение NumBytesWritten / sizeof(int16)
337     Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)DecodeBuffer.GetData(), ProceduralResult.NumSamplesWritten) , MakeArrayView(ProceduralTaskData.AudioData, ProceduralResult.NumSamplesWritten))
340   Иначе
342     Объявляет — const int32 NumBytesWritten = SoundWave->GeneratePCMData((uint8*)ProceduralTaskData.AudioData, ProceduralTaskData.NumSamples);
343     Записывает в ProceduralResult.NumSamplesWritten значение NumBytesWritten / sizeof(float)
```

<a id="sym-1180267"></a>

## Audio::FMixerSourceBuffer::FinishProceduralRendering

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 348 · function

```
void Audio::FMixerSourceBuffer::FinishProceduralRendering(const FProceduralAudioTaskResults & TaskResult)
```

AST · строки 348–367

```
351 Вызывает check(!bProcedural || CurrentBuffer == 0)
353 Вызывает SourceVoiceBuffers[CurrentBuffer]->SetNum(TaskResult.NumSamplesWritten, EAllowShrinking::No)
355 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
356   Объявляет — double AudioDuration = static_cast<double>(TaskResult.NumSamplesWritten) / static_cast<double>(FMath::Max(1, NumChannels * SampleRate));
357   Вызывает UpdateCPUCoreUtilization(TaskResult.CPUDuration, AudioDuration)
361 Вызывает SetRelativeRenderCost(TaskResult.RelativeRenderCost)
363 Если (bProcedural)
365   Вызывает ConnectToBuses()
```

<a id="sym-1180268"></a>

## Audio::FMixerSourceBuffer::SubmitInitialPCMBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 369 · function

```
void Audio::FMixerSourceBuffer::SubmitInitialPCMBuffers()
```

AST · строки 369–397

```
371 Записывает в CurrentBuffer значение 0
373 Записывает в RawPCMDataBuffer.NumSamples значение RawPCMDataBuffer.DataSize / sizeof(int16)
374 Записывает в RawPCMDataBuffer.CurrentSample значение 0
377 Если (!RawPCMDataBuffer.Data || !RawPCMDataBuffer.DataSize)
379   Завершает вызов без значения
382 Записывает в RawPCMDataBuffer.LoopCount значение (LoopingMode != LOOP_Never) ? Audio::LOOP_FOREVER : 0
385 Объявляет — const uint32 NumSamplesPerBuffer = MONO_PCM_BUFFER_SAMPLES * NumChannels;
386 Объявляет — int16* RawPCMBufferDataPtr = (int16*)RawPCMDataBuffer.Data;
389 Вызывает SourceVoiceBuffers[0]->Reset(NumSamplesPerBuffer)
390 Вызывает SourceVoiceBuffers[0]->AddZeroed(NumSamplesPerBuffer)
392 Вызывает RawPCMDataBuffer.GetNextBuffer(*SourceVoiceBuffers[0], NumSamplesPerBuffer)
394 Вызывает SubmitBuffer(SourceVoiceBuffers[0])
396 Записывает в CurrentBuffer значение 1
```

<a id="sym-1180269"></a>

## Audio::FMixerSourceBuffer::SubmitInitialRealtimeBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 399 · function

```
void Audio::FMixerSourceBuffer::SubmitInitialRealtimeBuffers()
```

AST · строки 399–458

```
401 Операция — static_assert(PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS <= 2 && PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS >= 0, "Unsupported number of precache buffers.");
402 Вызывает check(!bProcedural)
404 Записывает в CurrentBuffer значение 0
406 Записывает в bPlayedCachedBuffer значение false
407 Если (!bIsSeeking && CachedRealtimeFirstBuffer.Num() > 0)
409   Записывает в bPlayedCachedBuffer значение true
411   Объявляет — const uint32 NumSamples = NumPrecacheFrames * NumChannels;
412   Объявляет — const uint32 BufferSize = NumSamples * sizeof(int16);
415   Ветка препроцессора — #if (PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS == 2)
418     Цикл — for (int32 i = 0; i < 2; ++i)
420       Вызывает SourceVoiceBuffers[i]->Reset()
421       Вызывает SourceVoiceBuffers[i]->AddZeroed(NumSamples)
424     Объявляет — int16* CachedBufferPtr0 = (int16*)CachedRealtimeFirstBuffer.GetData();
425     Объявляет — int16* CachedBufferPtr1 = (int16*)(CachedRealtimeFirstBuffer.GetData() + BufferSize);
426     Объявляет — float* AudioData0 = SourceVoiceBuffers[0]->GetData();
427     Объявляет — float* AudioData1 = SourceVoiceBuffers[1]->GetData();
429     Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(CachedBufferPtr0, NumSamples), MakeArrayView(AudioData0, NumSamples))
430     Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(CachedBufferPtr1, NumSamples), MakeArrayView(AudioData1, NumSamples))
433     Вызывает SubmitBuffer(SourceVoiceBuffers[0])
434     Вызывает SubmitBuffer(SourceVoiceBuffers[1])
436     Записывает в CurrentBuffer значение 2
438     Ветка препроцессора — #elif (PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS == 1)
440       Вызывает SourceVoiceBuffers[0]->AudioData.Reset()
441       Вызывает SourceVoiceBuffers[0]->AudioData.AddZeroed(NumSamples)
443       Объявляет — int16* CachedBufferPtr0 = (int16*)CachedRealtimeFirstBuffer.GetData();
444       Объявляет — float* AudioData0 = SourceVoiceBuffers[0]->AudioData.GetData();
445       Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(CachedBufferPtr0, NumSamples), MakeArrayView(AudioData0, NumSamples))
448       Вызывает SubmitBuffer(SourceVoiceBuffers[0])
450       Записывает в CurrentBuffer значение 1
454 Иначе
454   Если (!bIsBus)
456     Вызывает ProcessRealTimeSource()
```

<a id="sym-1180270"></a>

## Audio::FMixerSourceBuffer::ReadMoreRealtimeData

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 460 · function

```
bool Audio::FMixerSourceBuffer::ReadMoreRealtimeData(ICompressedAudioInfo * InDecoder,const int32 BufferIndex,EBufferReadMode BufferReadMode)
```

AST · строки 460–511

```
462 Вызывает check(!bProcedural)
463 Объявляет — const int32 MaxSamples = MONO_PCM_BUFFER_SAMPLES * NumChannels;
465 Вызывает SourceVoiceBuffers[BufferIndex]->Reset()
466 Вызывает SourceVoiceBuffers[BufferIndex]->AddUninitialized(MaxSamples)
468 Если (BufferType != EBufferType::PCMRealTime && BufferType != EBufferType::Streaming)
470   Вызывает check(RawPCMDataBuffer.Data != nullptr)
473   Возвращает RawPCMDataBuffer.GetNextBuffer(*SourceVoiceBuffers[BufferIndex], MaxSamples)
477 Если (InDecoder && InDecoder->HasError())
479   Вызывает FMemory::Memzero(SourceVoiceBuffers[BufferIndex]->GetData(), MaxSamples * sizeof(float))
481   Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
482   Если (Lock.IsLocked() && SoundWave)
484     Вызывает SoundWave->SetError(TEXT("ICompressedAudioInfo::HasError() flagged on the Decoder"))
487   Записывает в bHasError значение true
488   Записывает в bBufferFinished значение true
489   Возвращает false
492 Вызывает check(InDecoder != nullptr)
494 Объявляет — FDecodeAudioTaskData NewTaskData;
495 Записывает в NewTaskData.AudioData значение SourceVoiceBuffers[BufferIndex]->GetData()
496 Записывает в NewTaskData.DecompressionState значение InDecoder
497 Записывает в NewTaskData.BufferType значение BufferType
498 Записывает в NewTaskData.NumChannels значение NumChannels
499 Записывает в NewTaskData.bLoopingMode значение LoopingMode != LOOP_Never
500 Записывает в NewTaskData.bSkipFirstBuffer значение (BufferReadMode == EBufferReadMode::AsynchronousSkipFirstFrame)
501 Записывает в NewTaskData.NumFramesToDecode значение MONO_PCM_BUFFER_SAMPLES
502 Записывает в NewTaskData.NumPrecacheFrames значение NumPrecacheFrames
503 Записывает в NewTaskData.bForceSyncDecode значение bForceSyncDecode
505 Записывает в AsyncTaskStartTimeInCycles значение FPlatformTime::Cycles64()
506 Объявляет — FScopeLock Lock(&DecodeTaskCritSec);
507 Вызывает check(!AsyncRealtimeAudioTask)
508 Записывает в AsyncRealtimeAudioTask значение CreateAudioTask(AuioDeviceID, NewTaskData)
510 Возвращает false
```

<a id="sym-1180271"></a>

## Audio::FMixerSourceBuffer::SubmitRealTimeSourceData

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 513 · function

```
void Audio::FMixerSourceBuffer::SubmitRealTimeSourceData(const bool bInIsFinishedOrLooped)
```

AST · строки 513–541

```
516 Если (bInIsFinishedOrLooped)
518   Выбор ветви — switch (LoopingMode)
520     Ветка LOOP_Never
522       Записывает в bBufferFinished значение true
523       Выходит из ближайшего цикла или switch — break;
525     Ветка LOOP_WithNotification
528       Записывает в bLoopCallback значение true
529       Выходит из ближайшего цикла или switch — break;
531     Ветка LOOP_Forever
533       Выходит из ближайшего цикла или switch — break;
537 Если (SourceVoiceBuffers[CurrentBuffer]->Num() > 0)
539   Вызывает SubmitBuffer(SourceVoiceBuffers[CurrentBuffer])
```

<a id="sym-1180272"></a>

## Audio::FMixerSourceBuffer::ProcessRealTimeSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 543 · function

```
void Audio::FMixerSourceBuffer::ProcessRealTimeSource()
```

AST · строки 543–610

```
545 Объявляет — FScopeLock Lock(&DecodeTaskCritSec);
548 Если (AsyncRealtimeAudioTask)
550   Вызывает AsyncRealtimeAudioTask->EnsureCompletion()
552   Объявляет — bool bIsFinishedOrLooped = false;
554   Вызывает check(AsyncRealtimeAudioTask->GetType() == EAudioTaskType::Decode)
556   Объявляет — FDecodeAudioTaskResults TaskResult;
557   Вызывает AsyncRealtimeAudioTask->GetResult(TaskResult)
558   Записывает в bIsFinishedOrLooped значение TaskResult.bIsFinishedOrLooped
560   Вызывает SourceVoiceBuffers[CurrentBuffer]->SetNum(TaskResult.NumSamplesWritten, EAllowShrinking::No)
561   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
562     Объявляет — double AudioDuration = static_cast<double>(TaskResult.NumSamplesWritten) / static_cast<double>(FMath::Max(1, NumChannels * SampleRate));
563     Вызывает UpdateCPUCoreUtilization(TaskResult.CPUDuration, AudioDuration)
567   Операция — delete AsyncRealtimeAudioTask
568   Записывает в AsyncRealtimeAudioTask значение nullptr
569   Записывает в AsyncTaskStartTimeInCycles значение 0
571   Вызывает SubmitRealTimeSourceData(bIsFinishedOrLooped)
574 Вызывает ConnectToBuses()
577 Если (!AsyncRealtimeAudioTask && !bProcedural)
580   Если (++CurrentBuffer > 2)
582     Записывает в CurrentBuffer значение 0
585   Объявляет — EBufferReadMode DataReadMode;
586   Если (bPlayedCachedBuffer)
588     Записывает в bPlayedCachedBuffer значение false
589     Записывает в DataReadMode значение EBufferReadMode::AsynchronousSkipFirstFrame
591   Иначе
593     Записывает в DataReadMode значение EBufferReadMode::Asynchronous
596   Объявляет — const bool bIsFinishedOrLooped = ReadMoreRealtimeData(DecompressionState, CurrentBuffer, DataReadMode);
599   Если (AsyncRealtimeAudioTask == nullptr && !bHasError)
601     Вызывает SubmitRealTimeSourceData(bIsFinishedOrLooped)
605 Если (bProcedural)
607   Вызывает check(CurrentBuffer == 0)
608   Вызывает SubmitBuffer(SourceVoiceBuffers[CurrentBuffer])
```

<a id="sym-1180273"></a>

## Audio::FMixerSourceBuffer::ConnectToBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 612 · function

```
void Audio::FMixerSourceBuffer::ConnectToBuses()
```

AST · строки 612–623

```
614 Если (FAudioDeviceManager* ADM = FAudioDeviceManager::Get())
616   Если (FAudioDevice* AudioDevice = ADM->GetAudioDeviceRaw(AuioDeviceID))
618     Объявляет — UAudioBusSubsystem* AudioBusSubsystem = AudioDevice->GetSubsystem<UAudioBusSubsystem>();
619     Вызывает check(AudioBusSubsystem)
620     Вызывает AudioBusSubsystem->ConnectPatches(InstanceID)
```

<a id="sym-1180274"></a>

## Audio::FMixerSourceBuffer::SubmitBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 625 · function

```
void Audio::FMixerSourceBuffer::SubmitBuffer(TSharedPtr<FAlignedFloatBuffer,ESPMode::ThreadSafe> InSourceVoiceBuffer)
```

AST · строки 625–629

```
627 Операция — NumBuffersQueued++
628 Вызывает BufferQueue.Enqueue(InSourceVoiceBuffer)
```

<a id="sym-1180275"></a>

## Audio::FMixerSourceBuffer::IsEndOfAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 631 · function

```
bool Audio::FMixerSourceBuffer::IsEndOfAudio() const
```

AST · строки 631–634

```
633 Возвращает bProcedural ? bBufferFinished : GetNumBuffersQueued() == 0
```

<a id="sym-1180276"></a>

## Audio::FMixerSourceBuffer::DeleteDecoder

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 636 · function

```
void Audio::FMixerSourceBuffer::DeleteDecoder()
```

AST · строки 636–644

```
639 Если (DecompressionState)
641   Операция — delete DecompressionState
642   Записывает в DecompressionState значение nullptr
```

<a id="sym-1180277"></a>

## Audio::FMixerSourceBuffer::OnBeginDestroy

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 646 · function

```
bool Audio::FMixerSourceBuffer::OnBeginDestroy(USoundWave *)
```

AST · строки 646–660

```
648 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
651 Если (Lock.IsLocked() && SoundWave)
653   Вызывает EnsureAsyncTaskFinishes()
654   Вызывает DeleteDecoder()
655   Вызывает ClearWave()
656   Возвращает true
659 Возвращает false
```

<a id="sym-1180278"></a>

## Audio::FMixerSourceBuffer::OnIsReadyForFinishDestroy

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 662 · function

```
bool Audio::FMixerSourceBuffer::OnIsReadyForFinishDestroy(USoundWave *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 662–665

```
664 Возвращает false
```

<a id="sym-1180279"></a>

## Audio::FMixerSourceBuffer::OnFinishDestroy

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 667 · function

```
void Audio::FMixerSourceBuffer::OnFinishDestroy(USoundWave *)
```

AST · строки 667–678

```
669 Вызывает EnsureAsyncTaskFinishes()
670 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
673 Если (Lock.IsLocked() && SoundWave)
675   Вызывает DeleteDecoder()
676   Вызывает ClearWave()
```

<a id="sym-1180280"></a>

## Audio::FMixerSourceBuffer::IsAsyncTaskInProgress

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 680 · function

```
bool Audio::FMixerSourceBuffer::IsAsyncTaskInProgress() const
```

AST · строки 680–684

```
682 Объявляет — FScopeLock Lock(&DecodeTaskCritSec);
683 Возвращает AsyncRealtimeAudioTask != nullptr
```

<a id="sym-1180281"></a>

## Audio::FMixerSourceBuffer::IsAsyncTaskDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 686 · function

```
bool Audio::FMixerSourceBuffer::IsAsyncTaskDone() const
```

AST · строки 686–694

```
688 Объявляет — FScopeLock Lock(&DecodeTaskCritSec);
689 Если (AsyncRealtimeAudioTask)
691   Возвращает AsyncRealtimeAudioTask->IsDone()
693 Возвращает true
```

<a id="sym-1180282"></a>

## Audio::FMixerSourceBuffer::GetInstanceID

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 696 · function

```
uint64 Audio::FMixerSourceBuffer::GetInstanceID() const
```

AST · строки 696–699

```
698 Возвращает InstanceID
```

<a id="sym-1180283"></a>

## Audio::FMixerSourceBuffer::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 701 · function

```
float Audio::FMixerSourceBuffer::GetRelativeRenderCost() const
```

Возвращает результат RelativeRenderCost.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает RelativeRenderCost.load(std::memory_order_relaxed)
```

<a id="sym-1180284"></a>

## Audio::FMixerSourceBuffer::SetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 706 · function

```
void Audio::FMixerSourceBuffer::SetRelativeRenderCost(float InRelativeRenderCost)
```

Передаёт управление RelativeRenderCost.store с аргументами InRelativeRenderCost, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 706–709

```
708 Вызывает RelativeRenderCost.store(InRelativeRenderCost, std::memory_order_relaxed)
```

<a id="sym-1180285"></a>

## Audio::FMixerSourceBuffer::GetCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 712 · function

```
double Audio::FMixerSourceBuffer::GetCPUCoreUtilization() const
```

Возвращает результат CPUCoreUtilization.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает CPUCoreUtilization.load(std::memory_order_relaxed)
```

<a id="sym-1180286"></a>

## Audio::FMixerSourceBuffer::UpdateCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 717 · function

```
void Audio::FMixerSourceBuffer::UpdateCPUCoreUtilization(double InCPUTime,double InAudioTime)
```

AST · строки 717–738

```
719 Объявляет — constexpr double AnalysisTime = 1.0;
721 Если (InAudioTime > 0.0)
723   Объявляет — double NewUtilization = InCPUTime / InAudioTime;
726   Объявляет — const double DigitalCutoff = 1.0 / FMath::Max(1., AnalysisTime / InAudioTime);
727   Объявляет — const double SmoothingBeta = FMath::Clamp(FMath::Exp(-UE_PI * DigitalCutoff), 0.0, 1.0 - UE_DOUBLE_SMALL_NUMBER);
729   Объявляет — double PriorUtilization = CPUCoreUtilization.load(std::memory_order_relaxed);
732   Если (PriorUtilization > 0.0)
734     Записывает в NewUtilization значение (1.0 - SmoothingBeta) * NewUtilization + SmoothingBeta * PriorUtilization
736   Вызывает CPUCoreUtilization.store(NewUtilization, std::memory_order_relaxed)
```

<a id="sym-1180287"></a>

## Audio::FMixerSourceBuffer::GetDiagnosticState

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 741 · function

```
void Audio::FMixerSourceBuffer::GetDiagnosticState(FDiagnosticState & OutState)
```

AST · строки 741–750

```
744 Записывает в OutState.bInFlight значение AsyncRealtimeAudioTask != nullptr
745 Записывает в OutState.WaveName значение WaveName
746 Записывает в OutState.bProcedural значение bProcedural
747 Записывает в OutState.RunTimeInSecs значение OutState.bInFlight ? FPlatformTime::ToSeconds(FPlatformTime::Cycles64() - this->AsyncTaskStartTimeInCycles) : 0.f
```

<a id="sym-1180288"></a>

## Audio::FMixerSourceBuffer::EnsureAsyncTaskFinishes

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 752 · function

```
void Audio::FMixerSourceBuffer::EnsureAsyncTaskFinishes()
```

AST · строки 752–762

```
754 Объявляет — FScopeLock Lock(&DecodeTaskCritSec);
755 Если (AsyncRealtimeAudioTask)
757   Вызывает AsyncRealtimeAudioTask->CancelTask()
759   Операция — delete AsyncRealtimeAudioTask
760   Записывает в AsyncRealtimeAudioTask значение nullptr
```

<a id="sym-1180289"></a>

## Audio::FMixerSourceBuffer::OnBeginGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 764 · function

```
void Audio::FMixerSourceBuffer::OnBeginGenerate()
```

AST · строки 764–784

```
766 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
767 Если (!Lock.IsLocked())
769   Завершает вызов без значения
772 Если (SoundGenerator.IsValid())
774   Вызывает SoundGenerator->OnBeginGenerate()
776 Иначе
778   Если (SoundWave && bProcedural)
780     Вызывает check(SoundWave && SoundWave->bProcedural)
781     Вызывает SoundWave->OnBeginGenerate()
```

<a id="sym-1180290"></a>

## Audio::FMixerSourceBuffer::OnEndGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.cpp, строка 786 · function

```
void Audio::FMixerSourceBuffer::OnEndGenerate()
```

AST · строки 786–824

```
789 Вызывает EnsureAsyncTaskFinishes()
791 Объявляет — FScopeTryLock Lock(&SoundWaveCritSec);
792 Если (!Lock.IsLocked())
794   Завершает вызов без значения
797 Если (SoundGenerator.IsValid())
799   Вызывает SoundGenerator->OnEndGenerate()
800   Если (SoundWave)
802     Вызывает SoundWave->OnEndGenerate(SoundGenerator)
805   Если (FAudioDeviceManager* ADM = FAudioDeviceManager::Get())
807     Если (FAudioDevice* AudioDevice = ADM->GetAudioDeviceRaw(AuioDeviceID))
809       Объявляет — UAudioBusSubsystem* AudioBusSubsystem = AudioDevice->GetSubsystem<UAudioBusSubsystem>();
810       Вызывает check(AudioBusSubsystem)
811       Вызывает AudioBusSubsystem->RemoveSound(InstanceID)
815 Иначе
818   Если (SoundWave && bInitialized && bProcedural)
820     Вызывает check(SoundWave && SoundWave->bProcedural)
821     Вызывает SoundWave->OnEndGenerate()
```

<a id="sym-1180291"></a>

## Audio::FRawPCMDataBuffer::GetNextBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 27 · prototype

```
bool Audio::FRawPCMDataBuffer::GetNextBuffer(TArrayView<float> OutSourceBufferPtr,const uint32 NumSampleToGet)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180255)

<a id="sym-1180292"></a>

## Audio::FRawPCMDataBuffer::FRawPCMDataBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 29 · function

```
Audio::FRawPCMDataBuffer::FRawPCMDataBuffer()
```

AST · строки 29–35

```
30 Инициализирует — : Data(nullptr) , DataSize(0) , LoopCount(0) , CurrentSample(0) , NumSamples(0)
35 Пустое тело функции.
```

<a id="sym-1180293"></a>

## Audio::FMixerSourceBuffer::Create

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 70 · prototype

```
FMixerSourceBufferPtr Audio::FMixerSourceBuffer::Create(FMixerSourceBufferInitArgs & InArgs,TArray<FAudioParameter> && InDefaultParams=TArray<FAudioParameter> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1180294"></a>

## Audio::FMixerSourceBuffer::~FMixerSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 72 · prototype

```
Audio::FMixerSourceBuffer::~FMixerSourceBuffer()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180258)

<a id="sym-1180295"></a>

## Audio::FMixerSourceBuffer::Init

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 74 · prototype

```
bool Audio::FMixerSourceBuffer::Init()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180262)

<a id="sym-1180296"></a>

## Audio::FMixerSourceBuffer::SetDecoder

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 77 · prototype

```
void Audio::FMixerSourceBuffer::SetDecoder(ICompressedAudioInfo * InCompressedAudioInfo)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180259)

Комментарий исходника

```
Sets the decoder to use for realtime async decoding
```

<a id="sym-1180297"></a>

## Audio::FMixerSourceBuffer::SetPCMData

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 80 · prototype

```
void Audio::FMixerSourceBuffer::SetPCMData(const FRawPCMDataBuffer & InPCMDataBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180260)

Комментарий исходника

```
Sets the raw PCM data buffer to use for the source buffer
```

<a id="sym-1180298"></a>

## Audio::FMixerSourceBuffer::SetCachedRealtimeFirstBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 83 · prototype

```
void Audio::FMixerSourceBuffer::SetCachedRealtimeFirstBuffers(TArray<uint8> && InPrecachedBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180261)

Комментарий исходника

```
Sets the precached buffers
```

<a id="sym-1180299"></a>

## Audio::FMixerSourceBuffer::OnBufferEnd

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 86 · prototype

```
void Audio::FMixerSourceBuffer::OnBufferEnd()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180263)

Комментарий исходника

```
Called by source manager when needing more buffers
```

<a id="sym-1180300"></a>

## Audio::FMixerSourceBuffer::GetNumBuffersQueued

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 89 · prototype

```
int32 Audio::FMixerSourceBuffer::GetNumBuffersQueued() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180264)

Комментарий исходника

```
Return the number of buffers enqueued on the mixer source buffer
```

<a id="sym-1180301"></a>

## Audio::FMixerSourceBuffer::GetNextBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 92 · prototype

```
TSharedPtr<FAlignedFloatBuffer,ESPMode::ThreadSafe> Audio::FMixerSourceBuffer::GetNextBuffer()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180265)

Комментарий исходника

```
Returns the next enqueued buffer, returns nullptr if no buffers enqueued
```

<a id="sym-1180302"></a>

## Audio::FMixerSourceBuffer::DidBufferLoop

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 95 · function

```
bool Audio::FMixerSourceBuffer::DidBufferLoop() const
```

AST · строки 95–95

```
95 Возвращает bLoopCallback
```

<a id="sym-1180303"></a>

## Audio::FMixerSourceBuffer::DidBufferFinish

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 98 · function

```
bool Audio::FMixerSourceBuffer::DidBufferFinish() const
```

AST · строки 98–98

```
98 Возвращает bBufferFinished
```

<a id="sym-1180304"></a>

## Audio::FMixerSourceBuffer::IsEndOfAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 101 · prototype

```
bool Audio::FMixerSourceBuffer::IsEndOfAudio() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180275)

Комментарий исходника

```
Returns true if the last buffer has been read
```

<a id="sym-1180305"></a>

## Audio::FMixerSourceBuffer::ReadMoreRealtimeData

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 104 · prototype

```
bool Audio::FMixerSourceBuffer::ReadMoreRealtimeData(ICompressedAudioInfo * InDecoder,int32 BufferIndex,EBufferReadMode BufferReadMode)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180270)

Комментарий исходника

```
Called to start an async task to read more data
```

<a id="sym-1180306"></a>

## Audio::FMixerSourceBuffer::IsAsyncTaskInProgress

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 107 · prototype

```
bool Audio::FMixerSourceBuffer::IsAsyncTaskInProgress() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180280)

Комментарий исходника

```
Returns true if async task is in progress
```

<a id="sym-1180307"></a>

## Audio::FMixerSourceBuffer::IsAsyncTaskDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 110 · prototype

```
bool Audio::FMixerSourceBuffer::IsAsyncTaskDone() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180281)

Комментарий исходника

```
Returns true if the async task is done
```

<a id="sym-1180308"></a>

## Audio::FMixerSourceBuffer::GetInstanceID

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 113 · prototype

```
uint64 Audio::FMixerSourceBuffer::GetInstanceID() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180282)

Комментарий исходника

```
Get the unique instance ID (transmitter ID) for the source
```

<a id="sym-1180309"></a>

## Audio::FMixerSourceBuffer::GetDiagnosticState

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 123 · prototype

```
void Audio::FMixerSourceBuffer::GetDiagnosticState(FDiagnosticState & OutState)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180287)

<a id="sym-1180310"></a>

## Audio::FMixerSourceBuffer::EnsureAsyncTaskFinishes

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 126 · prototype

```
void Audio::FMixerSourceBuffer::EnsureAsyncTaskFinishes()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180288)

Комментарий исходника

```
Ensures the async task finishes
```

<a id="sym-1180311"></a>

## Audio::FMixerSourceBuffer::OnBeginGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 129 · prototype

```
void Audio::FMixerSourceBuffer::OnBeginGenerate()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180289)

Комментарий исходника

```
Begin and end generation on the audio render thread (audio mixer only)
```

<a id="sym-1180312"></a>

## Audio::FMixerSourceBuffer::OnEndGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 130 · prototype

```
void Audio::FMixerSourceBuffer::OnEndGenerate()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180290)

<a id="sym-1180313"></a>

## Audio::FMixerSourceBuffer::ClearWave

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 131 · function

```
void Audio::FMixerSourceBuffer::ClearWave()
```

Выполняет присваивание SoundWave из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в SoundWave значение nullptr
```

<a id="sym-1180314"></a>

## Audio::FMixerSourceBuffer::GetCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 134 · prototype

```
double Audio::FMixerSourceBuffer::GetCPUCoreUtilization() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180285)

<a id="sym-1180315"></a>

## Audio::FMixerSourceBuffer::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 138 · prototype

```
float Audio::FMixerSourceBuffer::GetRelativeRenderCost() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180283)

Комментарий исходника

```
Returns the runtime render cost
```

<a id="sym-1180316"></a>

## Audio::FMixerSourceBuffer::DoProceduralRendering

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 141 · prototype

```
void Audio::FMixerSourceBuffer::DoProceduralRendering(const FProceduralAudioTaskData & ProceduralTaskData,FProceduralAudioTaskResults & ProceduralResult)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180266)

Комментарий исходника

```
Note: can be called either directly on the rendering thread or from a background decode task.
```

<a id="sym-1180317"></a>

## Audio::FMixerSourceBuffer::FinishProceduralRendering

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 142 · prototype

```
void Audio::FMixerSourceBuffer::FinishProceduralRendering(const FProceduralAudioTaskResults & TaskResult)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180267)

<a id="sym-1180318"></a>

## Audio::FMixerSourceBuffer::FMixerSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 145 · prototype

```
Audio::FMixerSourceBuffer::FMixerSourceBuffer(FMixerSourceBufferInitArgs & InArgs,TArray<FAudioParameter> && InDefaultParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180257)

<a id="sym-1180319"></a>

## Audio::FMixerSourceBuffer::SubmitInitialPCMBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 147 · prototype

```
void Audio::FMixerSourceBuffer::SubmitInitialPCMBuffers()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180268)

<a id="sym-1180320"></a>

## Audio::FMixerSourceBuffer::SubmitInitialRealtimeBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 148 · prototype

```
void Audio::FMixerSourceBuffer::SubmitInitialRealtimeBuffers()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180269)

<a id="sym-1180321"></a>

## Audio::FMixerSourceBuffer::SubmitRealTimeSourceData

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 149 · prototype

```
void Audio::FMixerSourceBuffer::SubmitRealTimeSourceData(const bool bFinishedOrLooped)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180271)

<a id="sym-1180322"></a>

## Audio::FMixerSourceBuffer::ProcessRealTimeSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 150 · prototype

```
void Audio::FMixerSourceBuffer::ProcessRealTimeSource()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180272)

<a id="sym-1180323"></a>

## Audio::FMixerSourceBuffer::SubmitBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 151 · prototype

```
void Audio::FMixerSourceBuffer::SubmitBuffer(TSharedPtr<FAlignedFloatBuffer,ESPMode::ThreadSafe> InSourceVoiceBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180274)

<a id="sym-1180324"></a>

## Audio::FMixerSourceBuffer::DeleteDecoder

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 152 · prototype

```
void Audio::FMixerSourceBuffer::DeleteDecoder()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180276)

<a id="sym-1180325"></a>

## Audio::FMixerSourceBuffer::ConnectToBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 153 · prototype

```
void Audio::FMixerSourceBuffer::ConnectToBuses()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180273)

<a id="sym-1180326"></a>

## Audio::FMixerSourceBuffer::UpdateCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 179 · prototype

```
void Audio::FMixerSourceBuffer::UpdateCPUCoreUtilization(double InCPUTime,double InAudioTime)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180286)

<a id="sym-1180327"></a>

## Audio::FMixerSourceBuffer::SetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 183 · prototype

```
void Audio::FMixerSourceBuffer::SetRelativeRenderCost(float InRelativeRenderCost)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180284)

<a id="sym-1180328"></a>

## Audio::FMixerSourceBuffer::OnBeginDestroy

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 198 · prototype

```
bool Audio::FMixerSourceBuffer::OnBeginDestroy(class USoundWave * Wave)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180277)

<a id="sym-1180329"></a>

## Audio::FMixerSourceBuffer::OnIsReadyForFinishDestroy

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 199 · prototype

```
bool Audio::FMixerSourceBuffer::OnIsReadyForFinishDestroy(class USoundWave * Wave) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180278)

<a id="sym-1180330"></a>

## Audio::FMixerSourceBuffer::OnFinishDestroy

Source/Runtime/AudioMixer/Private/AudioMixerSourceBuffer.h, строка 200 · prototype

```
void Audio::FMixerSourceBuffer::OnFinishDestroy(class USoundWave * Wave)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180279)

<a id="sym-1180331"></a>

## Audio::FAsyncDecodeWorker::FAsyncDecodeWorker

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 27 · function

```
Audio::FAsyncDecodeWorker::FAsyncDecodeWorker(const FHeaderParseAudioTaskData & InTaskData)
```

AST · строки 27–32

```
28 Инициализирует — : HeaderParseAudioData(InTaskData) , TaskType(EAudioTaskType::Header) , bIsDone(false)
31 Пустое тело функции.
```

<a id="sym-1180332"></a>

## Audio::FAsyncDecodeWorker::FAsyncDecodeWorker

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 34 · function

```
Audio::FAsyncDecodeWorker::FAsyncDecodeWorker(const FDecodeAudioTaskData & InTaskData)
```

AST · строки 34–39

```
35 Инициализирует — : DecodeTaskData(InTaskData) , TaskType(EAudioTaskType::Decode) , bIsDone(false)
38 Пустое тело функции.
```

<a id="sym-1180333"></a>

## Audio::FAsyncDecodeWorker::~FAsyncDecodeWorker

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 41 · function

```
Audio::FAsyncDecodeWorker::~FAsyncDecodeWorker()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1180334"></a>

## Audio::FAsyncDecodeWorker::DoWork

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 45 · function

```
void Audio::FAsyncDecodeWorker::DoWork()
```

AST · строки 45–117

```
47 Объявляет — FScopedFTZFloatMode FTZ;
49 Выбор ветви — switch (TaskType)
51   Ветка EAudioTaskType::Header
53     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAsyncDecodeWorker_Header)
54     Вызывает HeaderParseAudioData.MixerBuffer->ReadCompressedInfo(HeaderParseAudioData.SoundWave)
56     Выходит из ближайшего цикла или switch — break;
58   Ветка EAudioTaskType::Decode
60     Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
61       Объявляет — FScopeDecodeTimer Timer(&DecodeResult.CPUDuration);
63     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAsyncDecodeWorker_Decode)
64     Объявляет — int32 NumChannels = DecodeTaskData.NumChannels;
65     Объявляет — int32 ByteSize = NumChannels * DecodeTaskData.NumFramesToDecode * sizeof(int16);
68     Объявляет — TArray<uint8> DecodeBuffer;
69     Вызывает DecodeBuffer.AddZeroed(ByteSize)
71     Ветка препроцессора — #if PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS
73       Если (DecodeTaskData.bSkipFirstBuffer)
75         Объявляет — const int32 kPCMBufferSize = NumChannels * DecodeTaskData.NumPrecacheFrames * sizeof(int16);
76         Объявляет — int32 NumBytesStreamed = kPCMBufferSize;
77         Если (DecodeTaskData.BufferType == EBufferType::Streaming)
79           Цикл — for (int32 NumberOfBuffersToSkip = 0; NumberOfBuffersToSkip < PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS; NumberOfBuffersToSkip++)
81             Вызывает DecodeTaskData.DecompressionState->StreamCompressedData(DecodeBuffer.GetData(), DecodeTaskData.bLoopingMode, kPCMBufferSize, NumBytesStreamed)
84         Иначе
86           Цикл — for (int32 NumberOfBuffersToSkip = 0; NumberOfBuffersToSkip < PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS; NumberOfBuffersToSkip++)
88             Вызывает DecodeTaskData.DecompressionState->ReadCompressedData(DecodeBuffer.GetData(), DecodeTaskData.bLoopingMode, kPCMBufferSize)
94     Объявляет — const int32 kPCMBufferSize = NumChannels * DecodeTaskData.NumFramesToDecode * sizeof(int16);
95     Объявляет — int32 NumBytesStreamed = kPCMBufferSize;
96     Если (DecodeTaskData.BufferType == EBufferType::Streaming)
98       Записывает в DecodeResult.bIsFinishedOrLooped значение DecodeTaskData.DecompressionState->StreamCompressedData(DecodeBuffer.GetData(), DecodeTaskData.bLoopingMode, kPCMBufferSize, NumBytesStreamed)
100     Иначе
102       Записывает в DecodeResult.bIsFinishedOrLooped значение DecodeTaskData.DecompressionState->ReadCompressedData(DecodeBuffer.GetData(), DecodeTaskData.bLoopingMode, kPCMBufferSize)
105     Объявляет — const int32 NumSamplesStreamed = NumBytesStreamed / sizeof(int16);
107     Записывает в DecodeResult.NumSamplesWritten значение NumSamplesStreamed
110     Вызывает Audio::ArrayPcm16ToFloat( MakeArrayView((int16*)DecodeBuffer.GetData(), NumSamplesStreamed) , MakeArrayView(DecodeTaskData.AudioData, NumSamplesStreamed))
114     Выходит из ближайшего цикла или switch — break;
116 Записывает в bIsDone значение true
```

<a id="sym-1180335"></a>

## Audio::FAsyncDecodeWorker::GetStatId

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 119 · function

```
TStatId Audio::FAsyncDecodeWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncDecodeWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncDecodeWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1180336"></a>

## Audio::FDecodeHandleBase::FDecodeHandleBase

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 134 · function

```
Audio::FDecodeHandleBase::FDecodeHandleBase()
```

AST · строки 134–136

```
135 Инициализирует — : Task(nullptr)
136 Пустое тело функции.
```

<a id="sym-1180337"></a>

## Audio::FDecodeHandleBase::~FDecodeHandleBase

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 138 · function

```
Audio::FDecodeHandleBase::~FDecodeHandleBase()
```

AST · строки 138–145

```
140 Если (Task)
142   Вызывает Task->EnsureCompletion(/*bIsLatencySensitive =*/ true)
143   Операция — delete Task
```

<a id="sym-1180338"></a>

## Audio::FDecodeHandleBase::IsDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 147 · function

```
bool Audio::FDecodeHandleBase::IsDone() const
```

AST · строки 147–154

```
149 Если (Task)
151   Возвращает Task->IsDone()
153 Возвращает true
```

<a id="sym-1180339"></a>

## Audio::FDecodeHandleBase::EnsureCompletion

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 156 · function

```
void Audio::FDecodeHandleBase::EnsureCompletion()
```

AST · строки 156–162

```
158 Если (Task)
160   Вызывает Task->EnsureCompletion(/*bIsLatencySensitive =*/ true)
```

<a id="sym-1180340"></a>

## Audio::FDecodeHandleBase::CancelTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 164 · function

```
void Audio::FDecodeHandleBase::CancelTask()
```

AST · строки 164–174

```
166 Если (Task)
169   Если (!Task->Cancel())
171     Вызывает Task->EnsureCompletion(/*bIsLatencySensitive =*/ true)
```

<a id="sym-1180341"></a>

## Audio::FHeaderDecodeHandle::FHeaderDecodeHandle

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 184 · function

```
Audio::FHeaderDecodeHandle::FHeaderDecodeHandle(const FHeaderParseAudioTaskData & InJobData)
```

AST · строки 184–194

```
186 Записывает в Task значение new FAsyncTask<FAsyncDecodeWorker>(InJobData)
187 Если (ForceSyncAudioDecodesCvar)
189   Вызывает Task->StartSynchronousTask()
190   Завершает вызов без значения
193 Вызывает Task->StartBackgroundTask()
```

<a id="sym-1180342"></a>

## Audio::FHeaderDecodeHandle::GetType

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 196 · function

```
EAudioTaskType Audio::FHeaderDecodeHandle::GetType() const
```

AST · строки 196–199

```
198 Возвращает EAudioTaskType::Header
```

<a id="sym-1180343"></a>

## Audio::FDecodeHandle::FDecodeHandle

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 205 · function

```
Audio::FDecodeHandle::FDecodeHandle(const FDecodeAudioTaskData & InJobData)
```

AST · строки 205–216

```
207 Записывает в Task значение new FAsyncTask<FAsyncDecodeWorker>(InJobData)
208 Если (ForceSyncAudioDecodesCvar || InJobData.bForceSyncDecode)
210   Вызывает Task->StartSynchronousTask()
211   Завершает вызов без значения
214 Объявляет — const bool bUseBackground = ShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask();
215 Вызывает Task->StartBackgroundTask(bUseBackground ? GBackgroundPriorityThreadPool : GThreadPool)
```

<a id="sym-1180344"></a>

## Audio::FDecodeHandle::GetType

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 218 · function

```
EAudioTaskType Audio::FDecodeHandle::GetType() const
```

AST · строки 218–221

```
220 Возвращает EAudioTaskType::Decode
```

<a id="sym-1180345"></a>

## Audio::FDecodeHandle::GetResult

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 223 · function

```
void Audio::FDecodeHandle::GetResult(FDecodeAudioTaskResults & OutResult)
```

AST · строки 223–228

```
225 Вызывает Task->EnsureCompletion()
226 Объявляет — const FAsyncDecodeWorker& DecodeWorker = Task->GetTask();
227 Записывает в OutResult значение DecodeWorker.DecodeResult
```

<a id="sym-1180346"></a>

## Audio::CreateAudioTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 231 · function

```
IAudioTask * Audio::CreateAudioTask(Audio::FDeviceId InDeviceId,const FHeaderParseAudioTaskData & InJobData)
```

AST · строки 231–234

```
233 Возвращает new FHeaderDecodeHandle(InJobData)
```

<a id="sym-1180347"></a>

## Audio::CreateAudioTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.cpp, строка 236 · function

```
IAudioTask * Audio::CreateAudioTask(Audio::FDeviceId InDeviceId,const FDecodeAudioTaskData & InJobData)
```

AST · строки 236–239

```
238 Возвращает new FDecodeHandle(InJobData)
```

<a id="sym-1180348"></a>

## Audio::FDecodeAudioTaskData::FDecodeAudioTaskData

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 47 · function

```
Audio::FDecodeAudioTaskData::FDecodeAudioTaskData()
```

AST · строки 47–57

```
48 Инициализирует — : AudioData(nullptr) , DecompressionState(nullptr) , BufferType(Audio::EBufferType::Invalid) , NumChannels(0) , NumPrecacheFrames(0) , NumFramesToDecode(0) , bLoopingMode(false) , bSkipFirstBuffer(false) , bForceSyncDecode(false)
57 Пустое тело функции.
```

<a id="sym-1180349"></a>

## Audio::FHeaderParseAudioTaskData::FHeaderParseAudioTaskData

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 69 · function

```
Audio::FHeaderParseAudioTaskData::FHeaderParseAudioTaskData()
```

AST · строки 69–72

```
70 Инициализирует — : MixerBuffer(nullptr) , SoundWave(nullptr)
72 Пустое тело функции.
```

<a id="sym-1180350"></a>

## Audio::FDecodeAudioTaskResults::FDecodeAudioTaskResults

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 87 · function

```
Audio::FDecodeAudioTaskResults::FDecodeAudioTaskResults()
```

AST · строки 87–89

```
88 Инициализирует — : bIsFinishedOrLooped(false)
89 Пустое тело функции.
```

<a id="sym-1180351"></a>

## Audio::IAudioTask::~IAudioTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 109 · prototype

```
Audio::IAudioTask::~IAudioTask()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1180352"></a>

## Audio::IAudioTask::IsDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 112 · prototype

```
bool Audio::IAudioTask::IsDone() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180353"></a>

## Audio::IAudioTask::GetType

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 115 · prototype

```
EAudioTaskType Audio::IAudioTask::GetType() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180354"></a>

## Audio::IAudioTask::EnsureCompletion

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 118 · prototype

```
void Audio::IAudioTask::EnsureCompletion()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180355"></a>

## Audio::IAudioTask::CancelTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 121 · prototype

```
void Audio::IAudioTask::CancelTask()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180356"></a>

## Audio::IAudioTask::GetResult

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 124 · function

```
void Audio::IAudioTask::GetResult(FDecodeAudioTaskResults & OutResult)
```

Границы Ctags · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1180357"></a>

## Audio::CreateAudioTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 128 · prototype

```
IAudioTask * Audio::CreateAudioTask(Audio::FDeviceId InDeviceId,const FHeaderParseAudioTaskData & InJobData)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180346)

Комментарий исходника

```
Creates a task to decode a decoded file header
```

<a id="sym-1180358"></a>

## Audio::CreateAudioTask

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 131 · prototype

```
IAudioTask * Audio::CreateAudioTask(Audio::FDeviceId InDeviceId,const FDecodeAudioTaskData & InJobData)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180347)

Комментарий исходника

```
Creates a task to decode a chunk of audio
```

<a id="sym-1180359"></a>

## Audio::FScopeDecodeTimer::FScopeDecodeTimer

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 136 · function

```
Audio::FScopeDecodeTimer::FScopeDecodeTimer(double * OutResultSeconds)
```

AST · строки 136–140

```
137 Инициализирует — : Result(OutResultSeconds)
139 Записывает в StartCycle значение FPlatformTime::Cycles64()
```

<a id="sym-1180360"></a>

## Audio::FScopeDecodeTimer::~FScopeDecodeTimer

Source/Runtime/AudioMixer/Private/AudioMixerSourceDecode.h, строка 141 · function

```
Audio::FScopeDecodeTimer::~FScopeDecodeTimer()
```

AST · строки 141–148

```
143 Объявляет — uint64 EndCycle = FPlatformTime::Cycles64();
144 Если (Result)
146   Записывает в *Result значение static_cast<double>(EndCycle - StartCycle) * FPlatformTime::GetSecondsPerCycle64()
```

<a id="sym-1180361"></a>

## __anon42349b1c0102

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 183 · function

```
__anon42349b1c0102(const TArray<FString>& Args)
```

Лямбда AST · строки 183–193

```
182 Захват лямбды — []
184 Если (Args.Num() < 1)
186   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to set max modulation pitch range: Range not provided")
187   Завершает вызов без значения
190 Объявляет — const float Range = FCString::Atof(*Args[0]);
191 Записывает в MaxModulationPitchRangeFreqCVar значение Audio::GetFrequencyMultiplier(Range * 0.5f)
192 Записывает в MinModulationPitchRangeFreqCVar значение Audio::GetFrequencyMultiplier(Range * -0.5f)
```

<a id="sym-1180362"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 223 · prototype

```
DEFINE_STAT(STAT_AudioMixerHRTF)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Define profiling for source manager.
```

<a id="sym-1180363"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 224 · prototype

```
DEFINE_STAT(STAT_AudioMixerSourceBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180364"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 225 · prototype

```
DEFINE_STAT(STAT_AudioMixerSourceEffectBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180365"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 226 · prototype

```
DEFINE_STAT(STAT_AudioMixerSourceManagerUpdate)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180366"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 227 · prototype

```
DEFINE_STAT(STAT_AudioMixerSourceOutputBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180367"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 231 · function

```
UE_TRACE_EVENT_BEGIN(Audio,SoundVolume)
```

Границы Ctags с фрагментами · строки 231–361

```
356 Выбор ветви — switch(InPhase)
358   Вызывает FOREACH_ENUM_ESOURCEMANAGERRENDERTHREADPHASE(CASE_ENUM_TO_TEXT)
360 Возвращает TEXT("Unknown")
```

<a id="sym-1180368"></a>

## Audio::GetCommandBufferInitialCapacity

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 365 · function

```
int32 Audio::GetCommandBufferInitialCapacity()
```

Возвращает результат FMath::Clamp с аргументами CommandBufferInitialCapacityCvar, 0, 10000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает FMath::Clamp(CommandBufferInitialCapacityCvar, 0, 10000)
```

<a id="sym-1180369"></a>

## Audio::TraceAudioBusStartMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 371 · function

```
void Audio::TraceAudioBusStartMessage(const uint32 InDeviceId,const uint32 InObjectId,const FString & InAudioBusName,const int32 InNumChannels)
```

AST · строки 371–383

```
373 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
374 Если (bChannelEnabled)
376   Операция — UE_TRACE_LOG(Audio, AudioBusStart, AudioChannel) << AudioBusStart.DeviceId(InDeviceId) << AudioBusStart.AudioBusId(InObjectId) << AudioBusStart.Timestamp(FPlatformTime::Cycles64()) << AudioBusStart.Name(InAudioBusName.IsEmpty() ? *FString::Printf(TEXT("%d"), InObjectId) : *InAudioBusName) << AudioBusStart.NumChannels(InNumChannels)
```

<a id="sym-1180370"></a>

## Audio::TraceAudioBusIsAlivePingMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 385 · function

```
void Audio::TraceAudioBusIsAlivePingMessage(const uint32 InDeviceId,const uint32 InObjectId,const FString & InAudioBusName,const int32 InNumChannels)
```

AST · строки 385–397

```
387 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
388 Если (bChannelEnabled)
390   Операция — UE_TRACE_LOG(Audio, AudioBusIsAlivePing, AudioChannel) << AudioBusIsAlivePing.DeviceId(InDeviceId) << AudioBusIsAlivePing.AudioBusId(InObjectId) << AudioBusIsAlivePing.Timestamp(FPlatformTime::Cycles64()) << AudioBusIsAlivePing.Name(InAudioBusName.IsEmpty() ? *FString::Printf(TEXT("%d"), InObjectId) : *InAudioBusName) << AudioBusIsAlivePing.NumChannels(InNumChannels)
```

<a id="sym-1180371"></a>

## Audio::TraceAudioBusStopMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 399 · function

```
void Audio::TraceAudioBusStopMessage(const uint32 InDeviceId,const uint32 InObjectId)
```

AST · строки 399–409

```
401 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
402 Если (bChannelEnabled)
404   Операция — UE_TRACE_LOG(Audio, AudioBusStop, AudioChannel) << AudioBusStop.DeviceId(InDeviceId) << AudioBusStop.AudioBusId(InObjectId) << AudioBusStop.Timestamp(FPlatformTime::Cycles64())
```

<a id="sym-1180372"></a>

## Audio::TraceBusPatchWriterConnectedMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 411 · function

```
void Audio::TraceBusPatchWriterConnectedMessage(const uint32 InDeviceId,const uint32 InPlayOrder,const uint32 InBusObjectId)
```

AST · строки 411–426

```
413 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
414 Если (!bChannelEnabled)
416   Завершает вызов без значения
419 Объявляет — constexpr float SendLevel = 1.0f;
420 Операция — UE_TRACE_LOG(Audio, BusPatchWriterConnected, AudioChannel) << BusPatchWriterConnected.DeviceId(InDeviceId) << BusPatchWriterConnected.Timestamp(FPlatformTime::Cycles64()) << BusPatchWriterConnected.SenderID(InPlayOrder) << BusPatchWriterConnected.ReceiverIDs(&InBusObjectId, 1) << BusPatchWriterConnected.SendLevels(&SendLevel, 1)
```

<a id="sym-1180373"></a>

## Audio::TraceBusPatchReaderConnectedMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 428 · function

```
void Audio::TraceBusPatchReaderConnectedMessage(const uint32 InDeviceId,const uint32 InBusObjectId,const uint32 InPlayOrder)
```

AST · строки 428–443

```
430 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
431 Если (!bChannelEnabled)
433   Завершает вызов без значения
436 Объявляет — constexpr float SendLevel = 1.0f;
437 Операция — UE_TRACE_LOG(Audio, BusPatchReaderConnected, AudioChannel) << BusPatchReaderConnected.DeviceId(InDeviceId) << BusPatchReaderConnected.Timestamp(FPlatformTime::Cycles64()) << BusPatchReaderConnected.SenderID(InBusObjectId) << BusPatchReaderConnected.ReceiverIDs(&InPlayOrder, 1) << BusPatchReaderConnected.SendLevels(&SendLevel, 1)
```

<a id="sym-1180374"></a>

## Audio::FMixerSourceManager::FMixerSourceManager

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 450 · function

```
Audio::FMixerSourceManager::FMixerSourceManager(FMixerDevice * InMixerDevice)
```

AST · строки 450–472

```
451 Инициализирует — : MixerDevice(InMixerDevice) , NumActiveSources(0) , NumTotalSources(0) , NumLegacySources(0) , NumGeneratorSources(0) , NumOutputFrames(0) , NumOutputSamples(0) , bInitialized(false) , bUsingSpatializationPlugin(false) , bUsingSourceDataOverridePlugin(false)
463 Объявляет — const bool bIsManualReset = true;
464 Записывает в CommandsProcessedEvent значение FPlatformProcess::GetSynchEventFromPool(bIsManualReset)
465 Вызывает check(CommandsProcessedEvent != nullptr)
468 Вызывает CommandsProcessedEvent->Trigger()
471 Вызывает CommandBuffers[0].SourceCommandQueue.Reserve(GetCommandBufferInitialCapacity())
```

<a id="sym-1180375"></a>

## Audio::FMixerSourceManager::~FMixerSourceManager

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 474 · function

```
Audio::FMixerSourceManager::~FMixerSourceManager()
```

AST · строки 474–483

```
476 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
477   Вызывает FTraceAuxiliary::OnTraceStarted.RemoveAll(this)
478   Вызывает FTraceAuxiliary::OnTraceStopped.RemoveAll(this)
479   Вызывает UnregisterAudioBusEnvelopeFollowerCVars()
482 Вызывает FPlatformProcess::ReturnSynchEventToPool(CommandsProcessedEvent)
```

<a id="sym-1180376"></a>

## Audio::FMixerSourceManager::OnTraceStarted

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 486 · function

```
void Audio::FMixerSourceManager::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

AST · строки 486–495

```
488 Перебор — for (const auto& [AudioBusKey, AudioBus] : AudioBuses)
490   Если (AudioBus.IsValid())
492     Вызывает TraceAudioBusStartMessage(MixerDevice->DeviceID, AudioBusKey.ObjectId, AudioBus->BusName, AudioBus->GetNumChannels())
```

<a id="sym-1180377"></a>

## Audio::FMixerSourceManager::OnTraceStopped

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 497 · function

```
void Audio::FMixerSourceManager::OnTraceStopped(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

AST · строки 497–524

```
499 Вызывает FAudioThread::RunCommandOnAudioThread([this]() { AudioMixerThreadCommand([this]() { const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel); for (auto& [AudioBusKey, AudioBus] : AudioBuses) { if (AudioBus.IsValid() && AudioBus->bIsEnvelopeFollowing && AudioBusesWithAutoEnvelopeFollowers.Contains(AudioBusKey.ObjectId)) { const bool bStopped = AudioBus->StopEnvelopeFollower(); if (bChannelEnabled && bStopped) { UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(AudioBusKey.ObjectId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(false); } } } AudioBusesWithAutoEnvelopeFollowers.Reset(); }, AUDIO_MIXER_THREAD_COMMAND_STRING("OnTraceStopped()")); })
```

<a id="sym-1180378"></a>

## Audio::FMixerSourceManager::OnTraceStopped::__anon42349b1c0202

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 500 · function

```
Audio::FMixerSourceManager::OnTraceStopped::__anon42349b1c0202()
```

Лямбда AST · строки 500–523

```
499 Захват лямбды — [this]
501 Вызывает AudioMixerThreadCommand([this]() { const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel); for (auto& [AudioBusKey, AudioBus] : AudioBuses) { if (AudioBus.IsValid() && AudioBus->bIsEnvelopeFollowing && AudioBusesWithAutoEnvelopeFollowers.Contains(AudioBusKey.ObjectId)) { const bool bStopped = AudioBus->StopEnvelopeFollower(); if (bChannelEnabled && bStopped) { UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(AudioBusKey.ObjectId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(false); } } } AudioBusesWithAutoEnvelopeFollowers.Reset(); }, AUDIO_MIXER_THREAD_COMMAND_STRING("OnTraceStopped()"))
```

<a id="sym-1180379"></a>

## Audio::FMixerSourceManager::OnTraceStopped::__anon42349b1c0202::__anon42349b1c0302

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 502 · function

```
Audio::FMixerSourceManager::OnTraceStopped::__anon42349b1c0202::__anon42349b1c0302()
```

Лямбда AST · строки 502–522

```
501 Захват лямбды — [this]
503 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
505 Перебор — for (auto& [AudioBusKey, AudioBus] : AudioBuses)
507   Если (AudioBus.IsValid() && AudioBus->bIsEnvelopeFollowing && AudioBusesWithAutoEnvelopeFollowers.Contains(AudioBusKey.ObjectId))
509     Объявляет — const bool bStopped = AudioBus->StopEnvelopeFollower();
510     Если (bChannelEnabled && bStopped)
512       Операция — UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(AudioBusKey.ObjectId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(false)
521 Вызывает AudioBusesWithAutoEnvelopeFollowers.Reset()
```

<a id="sym-1180380"></a>

## Audio::FMixerSourceManager::RegisterAudioBusEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 526 · function

```
void Audio::FMixerSourceManager::RegisterAudioBusEnvelopeFollowerCVars()
```

AST · строки 526–553

```
529 Записывает в StartAudioBusEnvelopeFollowerCVar значение IConsoleManager::Get().RegisterConsoleVariable( *FString::Printf(TEXT("au.StartAudioBusEnvelopeFollower_AD%d"), MixerDevice->DeviceID), FString(), TEXT("Starts an audio bus envelope follower (args= audio bus id)\n"), ECVF_Default )
536 Если (StartAudioBusEnvelopeFollowerCVar)
538   Вызывает StartAudioBusEnvelopeFollowerCVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged))
542 Записывает в StopAudioBusEnvelopeFollowerCVar значение IConsoleManager::Get().RegisterConsoleVariable( *FString::Printf(TEXT("au.StopAudioBusEnvelopeFollower_AD%d"), MixerDevice->DeviceID), FString(), TEXT("Stops an audio bus envelope follower (args= audio bus id)\n"), ECVF_Default )
549 Если (StopAudioBusEnvelopeFollowerCVar)
551   Вызывает StopAudioBusEnvelopeFollowerCVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateRaw(this, &FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged))
```

<a id="sym-1180381"></a>

## Audio::FMixerSourceManager::UnregisterAudioBusEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 555 · function

```
void Audio::FMixerSourceManager::UnregisterAudioBusEnvelopeFollowerCVars()
```

AST · строки 555–559

```
557 Вызывает IConsoleManager::Get().UnregisterConsoleObject(StartAudioBusEnvelopeFollowerCVar)
558 Вызывает IConsoleManager::Get().UnregisterConsoleObject(StopAudioBusEnvelopeFollowerCVar)
```

<a id="sym-1180382"></a>

## Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 561 · function

```
void Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged(IConsoleVariable * InStartAudioBusEnvelopeFollowerCVar)
```

AST · строки 561–578

```
563 Вызывает ensure(IsInGameThread())
565 Если (InStartAudioBusEnvelopeFollowerCVar)
567   Объявляет — uint32 AudioBusId = INDEX_NONE;
568   Вызывает LexFromString(AudioBusId, *InStartAudioBusEnvelopeFollowerCVar->GetString())
570   Вызывает FAudioThread::RunCommandOnAudioThread([this, AudioBusId]() { AudioMixerThreadCommand([this, AudioBusId]() { StartAudioBusEnvelopeFollowerFromCVar(AudioBusId); }, AUDIO_MIXER_THREAD_COMMAND_STRING("OnStartAudioBusEnvelopeFollowerCVarChanged")); })
```

<a id="sym-1180383"></a>

## Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0402

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 571 · function

```
Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0402()
```

Лямбда AST · строки 571–576

```
570 Захват лямбды — [this, AudioBusId]
572 Вызывает AudioMixerThreadCommand([this, AudioBusId]() { StartAudioBusEnvelopeFollowerFromCVar(AudioBusId); }, AUDIO_MIXER_THREAD_COMMAND_STRING("OnStartAudioBusEnvelopeFollowerCVarChanged"))
```

<a id="sym-1180384"></a>

## Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0402::__anon42349b1c0502

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 573 · function

```
Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0402::__anon42349b1c0502()
```

Лямбда AST · строки 573–575

```
572 Захват лямбды — [this, AudioBusId]
574 Вызывает StartAudioBusEnvelopeFollowerFromCVar(AudioBusId)
```

<a id="sym-1180385"></a>

## Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 580 · function

```
void Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged(IConsoleVariable * InStopAudioBusEnvelopeFollowerCVar)
```

AST · строки 580–597

```
582 Вызывает ensure(IsInGameThread())
584 Если (InStopAudioBusEnvelopeFollowerCVar)
586   Объявляет — uint32 AudioBusId = INDEX_NONE;
587   Вызывает LexFromString(AudioBusId, *InStopAudioBusEnvelopeFollowerCVar->GetString())
589   Вызывает FAudioThread::RunCommandOnAudioThread([this, AudioBusId]() { AudioMixerThreadCommand([this, AudioBusId]() { StopAudioBusEnvelopeFollowerFromCVar(AudioBusId); }, AUDIO_MIXER_THREAD_COMMAND_STRING("OnStopAudioBusEnvelopeFollowerCVarChanged")); })
```

<a id="sym-1180386"></a>

## Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0602

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 590 · function

```
Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0602()
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [this, AudioBusId]
591 Вызывает AudioMixerThreadCommand([this, AudioBusId]() { StopAudioBusEnvelopeFollowerFromCVar(AudioBusId); }, AUDIO_MIXER_THREAD_COMMAND_STRING("OnStopAudioBusEnvelopeFollowerCVarChanged"))
```

<a id="sym-1180387"></a>

## Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0602::__anon42349b1c0702

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 592 · function

```
Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged::__anon42349b1c0602::__anon42349b1c0702()
```

Лямбда AST · строки 592–594

```
591 Захват лямбды — [this, AudioBusId]
593 Вызывает StopAudioBusEnvelopeFollowerFromCVar(AudioBusId)
```

<a id="sym-1180388"></a>

## Audio::FMixerSourceManager::StartAudioBusEnvelopeFollowerFromCVar

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 599 · function

```
void Audio::FMixerSourceManager::StartAudioBusEnvelopeFollowerFromCVar(const uint32 InAudioBusId)
```

AST · строки 599–626

```
601 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
603 Объявляет — constexpr float AttackTime = 10.0f;
604 Объявляет — constexpr float ReleaseTime = 500.0f;
606 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
608 Перебор — for (auto& [AudioBusKey, AudioBus] : AudioBuses)
610   Если (AudioBusKey.ObjectId == InAudioBusId && AudioBus.IsValid())
612     Объявляет — const bool bStarted = AudioBus->StartEnvelopeFollower(AttackTime, ReleaseTime, MixerDevice->GetSampleRate());
614     Если (bChannelEnabled && bStarted)
616       Операция — UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(AudioBusKey.ObjectId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(true)
623     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1180389"></a>

## Audio::FMixerSourceManager::StopAudioBusEnvelopeFollowerFromCVar

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 628 · function

```
void Audio::FMixerSourceManager::StopAudioBusEnvelopeFollowerFromCVar(const uint32 InAudioBusId)
```

AST · строки 628–652

```
630 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
632 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
634 Перебор — for (auto& [AudioBusKey, AudioBus] : AudioBuses)
636   Если (AudioBusKey.ObjectId == InAudioBusId && AudioBus.IsValid())
638     Объявляет — const bool bStopped = AudioBus->StopEnvelopeFollower();
640     Если (bChannelEnabled && bStopped)
642       Операция — UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(AudioBusKey.ObjectId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(false)
649     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1180390"></a>

## Audio::FMixerSourceManager::AutomaticallyStartAudioBusEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 654 · function

```
void Audio::FMixerSourceManager::AutomaticallyStartAudioBusEnvelopeFollower(const FAudioBusKey & InAudioBusKey,const TSharedPtr<FMixerAudioBus> & InAudioBus)
```

AST · строки 654–673

```
656 Если (!AudioBusesWithAutoEnvelopeFollowers.Contains(InAudioBusKey.ObjectId))
658   Объявляет — constexpr float AttackTime = 10.0f;
659   Объявляет — constexpr float ReleaseTime = 500.0f;
661   Вызывает AudioBusesWithAutoEnvelopeFollowers.Add(InAudioBusKey.ObjectId)
663   Объявляет — const bool bStarted = InAudioBus->StartEnvelopeFollower(AttackTime, ReleaseTime, MixerDevice->GetSampleRate());
664   Если (bStarted)
666     Операция — UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(InAudioBusKey.ObjectId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(true)
```

<a id="sym-1180391"></a>

## Audio::FMixerSourceManager::StopAutoAudioBusEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 675 · function

```
void Audio::FMixerSourceManager::StopAutoAudioBusEnvelopeFollower(const uint32 InAudioBusId,FMixerAudioBus & InAudioBus)
```

AST · строки 675–690

```
677 Если (AudioBusesWithAutoEnvelopeFollowers.Remove(InAudioBusId) && InAudioBus.bIsEnvelopeFollowing)
679   Объявляет — const bool bStopped = InAudioBus.StopEnvelopeFollower();
680   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
681   Если (bStopped && bChannelEnabled)
683     Операция — UE_TRACE_LOG(Audio, AudioBusEnvelopeFollowerEnabled, AudioMixerChannel) << AudioBusEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeFollowerEnabled.AudioBusId(InAudioBusId) << AudioBusEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(false)
```

<a id="sym-1180392"></a>

## Audio::FMixerSourceManager::TraceSourceToSubmixSendMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 692 · function

```
void Audio::FMixerSourceManager::TraceSourceToSubmixSendMessage(const FSourceInfo & SourceInfo) const
```

AST · строки 692–726

```
694 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
696 Если (!bChannelEnabled || SourceInfo.SubmixSends.IsEmpty())
698   Завершает вызов без значения
701 Объявляет — TArray<uint32, TInlineAllocator<32>> SendReceiverIDs;
702 Объявляет — TArray<float, TInlineAllocator<32>> SendLevels;
704 Вызывает SendReceiverIDs.Reserve(SourceInfo.SubmixSends.Num())
705 Вызывает SendLevels.Reserve(SourceInfo.SubmixSends.Num())
707 Перебор — for (const Audio::FMixerSourceSubmixSend& SubmixSend : SourceInfo.SubmixSends)
709   Объявляет — const FMixerSubmixPtr SubmixPtr = SubmixSend.Submix.Pin();
710   Если (SubmixPtr.IsValid())
712     Вызывает SendReceiverIDs.Add(GetTypeHash(SubmixPtr->GetPathName()))
713     Вызывает SendLevels.Add(SubmixSend.SendLevel)
717 Если (!SendReceiverIDs.IsEmpty() && ensure(SendReceiverIDs.Num() == SendLevels.Num()))
719   Операция — UE_TRACE_LOG(Audio, SoundToSubmixSend, AudioMixerChannel) << SoundToSubmixSend.DeviceId(MixerDevice->DeviceID) << SoundToSubmixSend.Timestamp(FPlatformTime::Cycles64()) << SoundToSubmixSend.SenderID(SourceInfo.PlayOrder) << SoundToSubmixSend.ReceiverIDs(SendReceiverIDs.GetData(), SendReceiverIDs.Num()) << SoundToSubmixSend.SendLevels(SendLevels.GetData(), SendLevels.Num())
```

<a id="sym-1180393"></a>

## Audio::FMixerSourceManager::TraceSourceToBusSendMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 728 · function

```
void Audio::FMixerSourceManager::TraceSourceToBusSendMessage(const uint32 SourceId,const FSourceInfo & SourceInfo) const
```

AST · строки 728–769

```
730 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
731 Если (!bChannelEnabled)
733   Завершает вызов без значения
736 Объявляет — TArray<uint32, TInlineAllocator<32>> BusReceiverIDs;
737 Объявляет — TArray<float, TInlineAllocator<32>> BusSendLevels;
739 Цикл — for (int32 AudioBusSendType = 0; AudioBusSendType < (int32)EBusSendType::Count; ++AudioBusSendType)
741   Перебор — for (uint32 AudioBusId : SourceInfo.AudioBusSends[AudioBusSendType])
743     Объявляет — const TSharedPtr<FMixerAudioBus>* AudioBusPtr = AudioBuses.Find(AudioBusId);
744     Если (AudioBusPtr && AudioBusPtr->IsValid())
746       Объявляет — FAudioBusSend* SourceToBusSendInfo = (*AudioBusPtr)->AudioBusSends[AudioBusSendType].FindByPredicate([SourceId](const FAudioBusSend& BusSendInfo) { return BusSendInfo.SourceId == SourceId; });
751       Если (SourceToBusSendInfo)
753         Вызывает BusReceiverIDs.Add(AudioBusId)
754         Вызывает BusSendLevels.Add(SourceToBusSendInfo->SendLevel)
760 Если (!BusReceiverIDs.IsEmpty() && ensure(BusReceiverIDs.Num() == BusSendLevels.Num()))
762   Операция — UE_TRACE_LOG(Audio, SoundToBusSend, AudioMixerChannel) << SoundToBusSend.DeviceId(MixerDevice->DeviceID) << SoundToBusSend.Timestamp(FPlatformTime::Cycles64()) << SoundToBusSend.SenderID(SourceInfo.PlayOrder) << SoundToBusSend.ReceiverIDs(BusReceiverIDs.GetData(), BusReceiverIDs.Num()) << SoundToBusSend.SendLevels(BusSendLevels.GetData(), BusSendLevels.Num())
```

<a id="sym-1180394"></a>

## Audio::FMixerSourceManager::TraceSourceToBusSendMessage::__anon42349b1c0802

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 747 · function

```
Audio::FMixerSourceManager::TraceSourceToBusSendMessage::__anon42349b1c0802(const FAudioBusSend& BusSendInfo)
```

Лямбда AST · строки 747–749

```
746 Захват лямбды — [SourceId]
748 Возвращает BusSendInfo.SourceId == SourceId
```

<a id="sym-1180395"></a>

## Audio::FMixerSourceManager::ResolvePlayOrder

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 771 · function

```
uint32 Audio::FMixerSourceManager::ResolvePlayOrder(const FPendingAudioBusConnection & Connection) const
```

AST · строки 771–784

```
773 Объявляет — uint32 PlayOrder = Connection.WaveInstancePlayOrder;
774 Если (PlayOrder == INDEX_NONE)
776   Объявляет — const uint32* FoundPlayOrder = InstanceIdToPlayOrderMap.Find(Connection.InstanceID);
777   Если (FoundPlayOrder)
779     Записывает в PlayOrder значение *FoundPlayOrder
783 Возвращает PlayOrder
```

<a id="sym-1180396"></a>

## Audio::FMixerSourceManager::Init

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 787 · function

```
void Audio::FMixerSourceManager::Init(const FSourceManagerInitParams & InitParams)
```

AST · строки 787–994

```
789 Вызывает AUDIO_MIXER_CHECK(InitParams.NumSources > 0)
791 Если (bInitialized || !MixerDevice)
793   Завершает вызов без значения
796 Вызывает AUDIO_MIXER_CHECK(MixerDevice->GetSampleRate() > 0)
798 Записывает в NumLegacySources значение InitParams.NumSources
799 Записывает в NumGeneratorSources значение InitParams.NumGeneratorSources
800 Записывает в NumTotalSources значение NumLegacySources + NumGeneratorSources
802 Записывает в NumOutputFrames значение MixerDevice->PlatformSettings.CallbackBufferFrameSize
803 Записывает в NumOutputSamples значение NumOutputFrames * MixerDevice->GetNumDeviceChannels()
805 Вызывает GeneratorSourceState.AddDefaulted(NumGeneratorSources)
807 Вызывает MixerSources.Init(nullptr, NumLegacySources)
810 Вызывает SourceSubmixOutputBuffers.Reset(NumTotalSources)
811 Цикл — for (int32 Index = 0; Index < NumTotalSources; Index++)
813   Вызывает SourceSubmixOutputBuffers.Emplace(MixerDevice, 2, MixerDevice->GetNumDeviceChannels(), NumOutputFrames)
816 Вызывает SourceInfos.AddDefaulted(NumTotalSources)
818 Цикл — for (int32 i = 0; i < NumTotalSources; ++i)
820   Объявляет — FSourceInfo& SourceInfo = SourceInfos[i];
822   Записывает в SourceInfo.SourceManager значение this
823   Записывает в SourceInfo.MixerSourceBuffer значение nullptr
825   Записывает в SourceInfo.VolumeSourceStart значение -1.0f
826   Записывает в SourceInfo.VolumeSourceDestination значение -1.0f
827   Записывает в SourceInfo.VolumeFadeSlope значение 0.0f
828   Записывает в SourceInfo.VolumeFadeStart значение 0.0f
829   Записывает в SourceInfo.VolumeFadeFramePosition значение 0
830   Записывает в SourceInfo.VolumeFadeNumFrames значение 0
832   Записывает в SourceInfo.DistanceAttenuationSourceStart значение -1.0f
833   Записывает в SourceInfo.DistanceAttenuationSourceDestination значение -1.0f
835   Записывает в SourceInfo.LowPassFreq значение MAX_FILTER_FREQUENCY
836   Записывает в SourceInfo.HighPassFreq значение MIN_FILTER_FREQUENCY
838   Записывает в SourceInfo.SourceListener значение nullptr
839   Записывает в SourceInfo.CurrentPCMBuffer значение nullptr
840   Записывает в SourceInfo.CurrentFrameIndex значение 0
841   Записывает в SourceInfo.NumFramesPlayed значение 0
842   Вызывает SourceInfo.SubmixSends.Reset()
843   Записывает в SourceInfo.AudioBusId значение INDEX_NONE
844   Записывает в SourceInfo.SourceBusDurationFrames значение INDEX_NONE
846   Вызывает SourceInfo.AudioBusSends[(int32)EBusSendType::PreEffect].Reset()
847   Вызывает SourceInfo.AudioBusSends[(int32)EBusSendType::PostEffect].Reset()
848   Вызывает SourceInfo.AudioBusSends[(int32)EBusSendType::PostAttenuation].Reset()
850   Записывает в SourceInfo.SourceEffectChainId значение INDEX_NONE
852   Объявляет — Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
853   Записывает в EnvelopeFollowerInitParams.SampleRate значение MixerDevice->SampleRate
854   Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение 10.f
855   Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение 100.f
856   Записывает в EnvelopeFollowerInitParams.Mode значение EPeakMode::Peak
857   Записывает в SourceInfo.SourceEnvelopeFollower значение Audio::FInlineEnvelopeFollower(EnvelopeFollowerInitParams)
859   Записывает в SourceInfo.SourceEnvelopeValue значение 0.0f
860   Записывает в SourceInfo.bEffectTailsDone значение false
862   Вызывает SourceInfo.ResetModulators(MixerDevice->DeviceID)
864   Записывает в SourceInfo.bIs3D значение false
865   Записывает в SourceInfo.bIsCenterChannelOnly значение false
866   Записывает в SourceInfo.bIsActive значение false
867   Записывает в SourceInfo.bIsPlaying значение false
868   Записывает в SourceInfo.bIsPaused значение false
869   Записывает в SourceInfo.bIsPausedForQuantization значение false
870   Записывает в SourceInfo.bDelayLineSet значение false
871   Записывает в SourceInfo.bIsStopping значение false
872   Записывает в SourceInfo.bIsDone значение false
873   Записывает в SourceInfo.bIsLastBuffer значение false
874   Записывает в SourceInfo.bIsBusy значение false
875   Записывает в SourceInfo.bUseHRTFSpatializer значение false
876   Записывает в SourceInfo.bUseOcclusionPlugin значение false
877   Записывает в SourceInfo.bUseReverbPlugin значение false
878   Записывает в SourceInfo.bHasStarted значение false
879   Записывает в SourceInfo.bEnableBusSends значение false
880   Записывает в SourceInfo.bEnableBaseSubmix значение false
881   Записывает в SourceInfo.bEnableSubmixSends значение false
882   Записывает в SourceInfo.bHasAttenuationSubmixSends значение false
883   Записывает в SourceInfo.bIsVorbis значение false
884   Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение false
885   Записывает в SourceInfo.bModFiltersUpdated значение false
886   Записывает в SourceInfo.bResampling значение false
888   Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
889     Записывает в SourceInfo.bIsDebugMode значение false
892   Записывает в SourceInfo.NumInputChannels значение 0
893   Записывает в SourceInfo.NumPostEffectChannels значение 0
894   Записывает в SourceInfo.NumInputFrames значение 0
897 Вызывает GameThreadInfo.bIsBusy.AddDefaulted(NumLegacySources)
898 Вызывает GameThreadInfo.bNeedsSpeakerMap.AddDefaulted(NumLegacySources)
899 Вызывает GameThreadInfo.bIsDebugMode.AddDefaulted(NumLegacySources)
900 Вызывает GameThreadInfo.bIsUsingHRTFSpatializer.AddDefaulted(NumLegacySources)
901 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
902   Вызывает GameThreadInfo.CPUCoreUtilization.AddZeroed(NumLegacySources)
905 Вызывает GameThreadInfo.RelativeRenderCost.Reset(NumLegacySources)
906 Вызывает GameThreadInfo.FreeSourceIndices.Reset(NumLegacySources)
907 Вызывает GameThreadInfo.ModulationVolume.Reset(NumLegacySources)
908 Цикл — for (int32 i = NumLegacySources - 1; i >= 0; --i)
910   Вызывает GameThreadInfo.RelativeRenderCost.Add(1.0f)
911   Вызывает GameThreadInfo.FreeSourceIndices.Add(i)
912   Вызывает GameThreadInfo.ModulationVolume.Add(1.0f)
916 Цикл — for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId)
918   Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
920   Вызывает SourceInfo.SourceBuffer.Reset(NumOutputFrames * 8)
921   Вызывает SourceInfo.PreDistanceAttenuationBuffer.Reset(NumOutputFrames * 8)
922   Вызывает SourceInfo.SourceEffectScratchBuffer.Reset(NumOutputFrames * 8)
923   Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.Reset(NumOutputFrames * 2)
927 Записывает в bUsingSpatializationPlugin значение false
928 Записывает в SpatialInterfaceInfo значение MixerDevice->GetCurrentSpatializationPluginInterfaceInfo()
929 Объявляет — const auto& SpatializationPlugin = SpatialInterfaceInfo.SpatializationPlugin;
930 Если (SpatialInterfaceInfo.SpatializationPlugin.IsValid())
932   Записывает в bUsingSpatializationPlugin значение true
935 Записывает в SourceDataOverridePlugin значение MixerDevice->SourceDataOverridePluginInterface
936 Если (SourceDataOverridePlugin.IsValid())
938   Записывает в bUsingSourceDataOverridePlugin значение true
942 Объявляет — static FAutoConsoleCommand SpamNopsCmd( TEXT("au.AudioThreadCommand.SpamCommandQueue"), TEXT(""), FConsoleCommandDelegate::CreateLambda([this]() { struct FSpamPayload { uint8 JunkBytes[1024]; } Payload; for (int32 i = 0; i < 65536; ++i) { AudioMixerThreadCommand([Payload] {}, AUDIO_MIXER_THREAD_COMMAND_STRING("SpamNopsCmd() -- Console command")); } }) );
960 Объявляет — static FAutoConsoleCommand SpamEndlessCmd( TEXT("au.AudioThreadCommand.ChokeCommandQueue"), TEXT(""), FConsoleCommandDelegate::CreateLambda([this]() { AudioMixerThreadCommand([] {while(true){}}, AUDIO_MIXER_THREAD_COMMAND_STRING("ChokeCommandQueue() -- Console command")); }) );
970 Объявляет — static FAutoConsoleCommand SpamEndlessCmdMPSC( TEXT("au.AudioThreadCommand.ChokeMPSCCommandQueue"), TEXT(""), FConsoleCommandDelegate::CreateLambda([this]() { AudioMixerThreadMPSCCommand([] {while (true) {}}, AUDIO_MIXER_THREAD_COMMAND_STRING("ChokeMPSCCommandQueue() -- Console command")); }) );
980 Объявляет — static FAutoConsoleCommand StallDiagnostics( TEXT("au.AudioSourceManager.HangDiagnostics"), TEXT(""), FConsoleCommandDelegate::CreateLambda([this]() { DoStallDiagnostics(); }) );
986 Записывает в bInitialized значение true
987 Записывает в bPumpQueue значение false
989 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
990   Вызывает RegisterAudioBusEnvelopeFollowerCVars()
991   Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &FMixerSourceManager::OnTraceStarted)
992   Вызывает FTraceAuxiliary::OnTraceStopped.AddRaw(this, &FMixerSourceManager::OnTraceStopped)
```

<a id="sym-1180397"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0902

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 946 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0902()
```

Лямбда AST · строки 946–955

```
945 Захват лямбды — [this]
947 Объявляет — struct FSpamPayload { uint8 JunkBytes[1024]; } Payload;
951 Цикл — for (int32 i = 0; i < 65536; ++i)
953   Вызывает AudioMixerThreadCommand([Payload] {}, AUDIO_MIXER_THREAD_COMMAND_STRING("SpamNopsCmd() -- Console command"))
```

<a id="sym-1180398"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0902::__anon42349b1c0a02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 953 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0902::__anon42349b1c0a02
```

Лямбда AST · строки 953–953

```
953 Захват лямбды — [Payload]
953 Пустое тело функции.
```

<a id="sym-1180399"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0b02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 964 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0b02()
```

Лямбда AST · строки 964–966

```
963 Захват лямбды — [this]
965 Вызывает AudioMixerThreadCommand([] {while(true){}}, AUDIO_MIXER_THREAD_COMMAND_STRING("ChokeCommandQueue() -- Console command"))
```

<a id="sym-1180400"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0b02::__anon42349b1c0c02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 965 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0b02::__anon42349b1c0c02
```

Лямбда AST · строки 965–965

```
965 Захват лямбды — []
965 Цикл с условием — while(true)
```

<a id="sym-1180401"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0d02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 974 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0d02()
```

Лямбда AST · строки 974–976

```
973 Захват лямбды — [this]
975 Вызывает AudioMixerThreadMPSCCommand([] {while (true) {}}, AUDIO_MIXER_THREAD_COMMAND_STRING("ChokeMPSCCommandQueue() -- Console command"))
```

<a id="sym-1180402"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0d02::__anon42349b1c0e02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 975 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0d02::__anon42349b1c0e02
```

Лямбда AST · строки 975–975

```
975 Захват лямбды — []
975 Цикл с условием — while (true)
```

<a id="sym-1180403"></a>

## Audio::FMixerSourceManager::Init::__anon42349b1c0f02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 983 · function

```
Audio::FMixerSourceManager::Init::__anon42349b1c0f02()
```

Лямбда AST · строки 983–983

```
983 Захват лямбды — [this]
983 Вызывает DoStallDiagnostics()
```

<a id="sym-1180404"></a>

## Audio::FMixerSourceManager::Update

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 996 · function

```
void Audio::FMixerSourceManager::Update(bool bTimedOut)
```

AST · строки 996–1072

```
998 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1000 Ветка препроцессора — #if VALIDATE_SOURCE_MIXER_STATE
1001   Цикл — for (int32 i = 0; i < NumLegacySources; ++i)
1003     Если (!GameThreadInfo.bIsBusy[i])
1006       Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.FreeSourceIndices.Contains(i) == true)
1011 Если (FPlatformProcess::SupportsMultithreading())
1014   Если (CommandsProcessedEvent->Wait(0))
1016     Объявляет — int32 CurrentGameIndex = !RenderThreadCommandBufferIndex.GetValue();
1020     Объявляет — const int32 NextIndex = (CurrentGameIndex + 1) & 1;
1022     Объявляет — FCommands& NextCommandBuffer = CommandBuffers[NextIndex];
1025     Если (FlushCommandBufferOnTimeoutCvar && NextCommandBuffer.SourceCommandQueue.Num() != 0)
1027       Вызывает UE_LOGF(LogAudioMixer, Warning, "Audio render callback stopped. Flushing %d commands.", NextCommandBuffer.SourceCommandQueue.Num())
1030       Цикл — for (int32 Id = 0; Id < NextCommandBuffer.SourceCommandQueue.Num(); ++Id)
1032         Объявляет — FAudioMixerThreadCommand AudioCommand = NextCommandBuffer.SourceCommandQueue[Id];
1034         Вызывает AudioCommand()
1035         Вызывает NumCommands.Decrement()
1036         Вызывает TRACE_COUNTER_DECREMENT(AudioMixerSourceManager_TotalQdCmds)
1039       Вызывает NextCommandBuffer.SourceCommandQueue.Reset()
1043     Объявляет — FScopeLock ScopeLock(&CommandBufferIndexCriticalSection);
1044     Вызывает RenderThreadCommandBufferIndex.Set(CurrentGameIndex)
1046     Вызывает CommandsProcessedEvent->Reset()
1049 Иначе
1051   Объявляет — int32 CurrentRenderIndex = RenderThreadCommandBufferIndex.GetValue();
1052   Объявляет — int32 CurrentGameIndex = !RenderThreadCommandBufferIndex.GetValue();
1053   Вызывает check(CurrentGameIndex == 0 || CurrentGameIndex == 1)
1054   Вызывает check(CurrentRenderIndex == 0 || CurrentRenderIndex == 1)
1057   Если (CurrentRenderIndex == CurrentGameIndex)
1061     Объявляет — const int32 NextIndex = !CurrentGameIndex;
1064     Если (CommandBuffers[NextIndex].SourceCommandQueue.Num() != 0)
1066       Вызывает UE_LOGF(LogAudioMixer, Warning, "Source command queue not empty: %d", CommandBuffers[NextIndex].SourceCommandQueue.Num())
1068     Записывает в bPumpQueue значение true
```

<a id="sym-1180405"></a>

## Audio::FMixerSourceManager::ReleaseSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1074 · function

```
void Audio::FMixerSourceManager::ReleaseSource(const int32 SourceId)
```

AST · строки 1074–1294

```
1076 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1078 Вызывает AUDIO_MIXER_CHECK(SourceId < NumTotalSources)
1079 Вызывает AUDIO_MIXER_CHECK(bInitialized)
1081 Если (SourceId < NumLegacySources && MixerSources[SourceId] == nullptr)
1083   Вызывает UE_LOGF(LogAudioMixer, Warning, "Ignoring double release of SourceId: %i", SourceId)
1084   Завершает вызов без значения
1087 Вызывает AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is releasing"))
1089 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
1091 Если (UseRenderScheduler())
1093   Вызывает check(SourceId >= NumLegacySources || SourceInfo.MixerSourceBuffer.IsValid())
1094   Вызывает GetRenderScheduler().RemoveStep(FAudioRenderStepId::FromWaveInstancePlayOrder(SourceInfo.PlayOrder))
1097 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
1098   Если (SourceInfo.bIsDebugMode)
1100     Вызывает DebugSoloSources.Remove(SourceId)
1104 Если (SourceInfo.AudioBusId != INDEX_NONE)
1107   Объявляет — TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(SourceInfo.AudioBusId);
1108   Если (AudioBusPtr.IsValid())
1111     Если (AudioBusPtr->RemoveInstanceId(SourceId, SourceInfo.PlayOrder))
1113       Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1114         Вызывает TraceAudioBusStopMessage(MixerDevice->DeviceID, SourceInfo.AudioBusId)
1115         Вызывает StopAutoAudioBusEnvelopeFollower(SourceInfo.AudioBusId, *AudioBusPtr)
1119       Вызывает ensure(AudioBusPtr->IsAutomatic())
1120       Вызывает AudioBuses.Remove(SourceInfo.AudioBusId)
1126 Цикл — for (int32 AudioBusSendType = 0; AudioBusSendType < (int32)EBusSendType::Count; ++AudioBusSendType)
1128   Перебор — for (uint32 AudioBusId : SourceInfo.AudioBusSends[AudioBusSendType])
1131     Объявляет — TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(AudioBusId);
1132     Если (AudioBusPtr.IsValid())
1134       Если (AudioBusPtr->RemoveSend((EBusSendType)AudioBusSendType, SourceId))
1136         Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1137           Вызывает TraceAudioBusStopMessage(MixerDevice->DeviceID, AudioBusId)
1138           Вызывает StopAutoAudioBusEnvelopeFollower(AudioBusId, *AudioBusPtr)
1141         Вызывает ensure(AudioBusPtr->IsAutomatic())
1142         Вызывает AudioBuses.Remove(AudioBusId)
1147   Вызывает SourceInfo.AudioBusSends[AudioBusSendType].Reset()
1150 Записывает в SourceInfo.AudioBusId значение INDEX_NONE
1151 Записывает в SourceInfo.SourceBusDurationFrames значение INDEX_NONE
1154 Если (SourceInfo.MixerSourceBuffer.IsValid())
1156   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1157     Вызывает InstanceIdToPlayOrderMap.Remove(SourceInfo.MixerSourceBuffer->GetInstanceID())
1158     Вызывает ActiveBusPatchWriters.Remove(SourceInfo.PlayOrder)
1159     Вызывает ActiveBusPatchReaders.Remove(SourceInfo.PlayOrder)
1162   Если (UseRenderScheduler())
1164     Вызывает RemoveBusPatchDependencies(SourceInfo.MixerSourceBuffer->GetInstanceID())
1166   Вызывает PendingSourceBuffers.Add(SourceInfo.MixerSourceBuffer)
1167   Записывает в SourceInfo.MixerSourceBuffer значение nullptr
1170 Записывает в SourceInfo.SourceListener значение nullptr
1173 Перебор — for (FMixerSourceSubmixSend& SubmixSendItem : SourceInfo.SubmixSends)
1175   Объявляет — FMixerSubmixPtr SubmixPtr = SubmixSendItem.Submix.Pin();
1176   Если (SubmixPtr.IsValid())
1178     Вызывает SubmixPtr->RemoveSourceById(SourceId)
1181 Вызывает SourceInfo.SubmixSends.Reset()
1184 Если (SourceInfo.bUseHRTFSpatializer)
1186   Вызывает AUDIO_MIXER_CHECK(bUsingSpatializationPlugin)
1187   Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
1188   Вызывает SpatialInterfaceInfo.SpatializationPlugin->OnReleaseSource(SourceId)
1191 Если (SourceInfo.bUseOcclusionPlugin)
1193   Вызывает MixerDevice->OcclusionInterface->OnReleaseSource(SourceId)
1196 Если (SourceInfo.bUseReverbPlugin)
1198   Вызывает MixerDevice->ReverbPluginInterface->OnReleaseSource(SourceId)
1201 Если (SourceInfo.AudioLink)
1203   Вызывает SourceInfo.AudioLink->OnSourceReleased(SourceId)
1204   Вызывает SourceInfo.AudioLink.Reset()
1208 Записывает в SourceInfo.SourceEffectChainId значение INDEX_NONE
1209 Вызывает ResetSourceEffectChain(SourceId)
1211 Вызывает SourceInfo.SourceEnvelopeFollower.Reset()
1212 Записывает в SourceInfo.bEffectTailsDone значение true
1215 Если (SourceId < NumLegacySources)
1217   Вызывает MixerDevice->ReleaseMixerSourceVoice(MixerSources[SourceId])
1218   Записывает в MixerSources[SourceId] значение nullptr
1222 Вызывает SourceInfo.PitchSourceParam.Init()
1223 Записывает в SourceInfo.VolumeSourceStart значение -1.0f
1224 Записывает в SourceInfo.VolumeSourceDestination значение -1.0f
1225 Записывает в SourceInfo.VolumeFadeSlope значение 0.0f
1226 Записывает в SourceInfo.VolumeFadeStart значение 0.0f
1227 Записывает в SourceInfo.VolumeFadeFramePosition значение 0
1228 Записывает в SourceInfo.VolumeFadeNumFrames значение 0
1230 Записывает в SourceInfo.DistanceAttenuationSourceStart значение -1.0f
1231 Записывает в SourceInfo.DistanceAttenuationSourceDestination значение -1.0f
1233 Записывает в SourceInfo.LowPassFreq значение MAX_FILTER_FREQUENCY
1234 Записывает в SourceInfo.HighPassFreq значение MIN_FILTER_FREQUENCY
1236 Если (SourceInfo.SourceBufferListener)
1238   Вызывает SourceInfo.SourceBufferListener->OnSourceReleased(SourceId)
1239   Вызывает SourceInfo.SourceBufferListener.Reset()
1242 Вызывает SourceInfo.ResetModulators(MixerDevice->DeviceID)
1244 Вызывает SourceInfo.LowPassFilter.Reset()
1245 Вызывает SourceInfo.HighPassFilter.Reset()
1246 Записывает в SourceInfo.CurrentPCMBuffer значение nullptr
1247 Вызывает SourceInfo.SourceBuffer.Reset()
1248 Вызывает SourceInfo.PreDistanceAttenuationBuffer.Reset()
1249 Вызывает SourceInfo.PostDistanceAttenuationBuffer.Empty()
1250 Вызывает SourceInfo.SourceEffectScratchBuffer.Reset()
1251 Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.Reset()
1252 Записывает в SourceInfo.CurrentFrameIndex значение 0
1253 Записывает в SourceInfo.NumFramesPlayed значение 0
1254 Записывает в SourceInfo.bIs3D значение false
1255 Записывает в SourceInfo.bIsCenterChannelOnly значение false
1256 Записывает в SourceInfo.bIsActive значение false
1257 Записывает в SourceInfo.bIsPlaying значение false
1258 Записывает в SourceInfo.bIsDone значение true
1259 Записывает в SourceInfo.bIsLastBuffer значение false
1260 Записывает в SourceInfo.bIsPaused значение false
1261 Записывает в SourceInfo.bIsPausedForQuantization значение false
1262 Записывает в SourceInfo.bDelayLineSet значение false
1263 Записывает в SourceInfo.bIsStopping значение false
1264 Записывает в SourceInfo.bIsBusy значение false
1265 Записывает в SourceInfo.bUseHRTFSpatializer значение false
1266 Записывает в SourceInfo.bIsExternalSend значение false
1267 Записывает в SourceInfo.bUseOcclusionPlugin значение false
1268 Записывает в SourceInfo.bUseReverbPlugin значение false
1269 Записывает в SourceInfo.bHasStarted значение false
1270 Записывает в SourceInfo.bEnableBusSends значение false
1271 Записывает в SourceInfo.bEnableBaseSubmix значение false
1272 Записывает в SourceInfo.bEnableSubmixSends значение false
1273 Записывает в SourceInfo.bHasAttenuationSubmixSends значение false
1274 Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение false
1275 Записывает в SourceInfo.bModFiltersUpdated значение false
1277 Записывает в SourceInfo.AudioComponentID значение 0
1278 Записывает в SourceInfo.PlayOrder значение INDEX_NONE
1280 Вызывает SourceInfo.QuantizedCommandHandle.Reset()
1282 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
1283   Записывает в SourceInfo.bIsDebugMode значение false
1284   Записывает в SourceInfo.DebugName значение FString()
1287 Записывает в SourceInfo.NumInputChannels значение 0
1288 Записывает в SourceInfo.NumPostEffectChannels значение 0
1290 Если (SourceId < NumLegacySources)
1292   Записывает в GameThreadInfo.bNeedsSpeakerMap[SourceId] значение false
```

<a id="sym-1180406"></a>

## Audio::FMixerSourceManager::BuildSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1296 · function

```
void Audio::FMixerSourceManager::BuildSourceEffectChain(const int32 SourceId,FSoundEffectSourceInitData & InitData,const TArray<FSourceEffectChainEntry> & InSourceEffectChain,TArray<TSoundEffectSourcePtr> & OutSourceEffects)
```

AST · строки 1296–1317

```
1299 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
1300 Перебор — for (const FSourceEffectChainEntry& ChainEntry : InSourceEffectChain)
1303   Если (!ChainEntry.Preset)
1305     Переходит к следующей итерации — continue;
1309   Объявляет — const uint32 PresetUniqueId = ChainEntry.Preset->GetUniqueID();
1310   Записывает в InitData.ParentPresetUniqueId значение PresetUniqueId
1312   Объявляет — TSoundEffectSourcePtr NewEffect = USoundEffectPreset::CreateInstance<FSoundEffectSourceInitData, FSoundEffectSource>(InitData, *ChainEntry.Preset);
1313   Вызывает NewEffect->SetEnabled(!ChainEntry.bBypass)
1315   Вызывает OutSourceEffects.Add(NewEffect)
```

<a id="sym-1180407"></a>

## Audio::FMixerSourceManager::ResetSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1319 · function

```
void Audio::FMixerSourceManager::ResetSourceEffectChain(const int32 SourceId)
```

AST · строки 1319–1345

```
1321 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
1323 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
1328 Если (!SourceInfo.SourceEffects.IsEmpty())
1330   Вызывает AsyncTask(ENamedThreads::GameThread, [GTSourceEffects = MoveTemp(SourceInfo.SourceEffects)]() mutable { FAudioThread::RunCommandOnAudioThread([ATSourceEffects = MoveTemp(GTSourceEffects)]() mutable { for (const TSoundEffectSourcePtr& EffectPtr : ATSourceEffects) { USoundEffectPreset::UnregisterInstance(EffectPtr); } }); })
1341   Вызывает SourceInfo.SourceEffects.Reset()
1343 Вызывает SourceInfo.SourceEffectPresets.Reset()
```

<a id="sym-1180408"></a>

## Audio::FMixerSourceManager::ResetSourceEffectChain::__anon42349b1c1002

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1331 · function

```
Audio::FMixerSourceManager::ResetSourceEffectChain::__anon42349b1c1002()
```

Лямбда AST · строки 1331–1339

```
1330 Захват лямбды — [GTSourceEffects = MoveTemp(SourceInfo.SourceEffects)]
1332 Вызывает FAudioThread::RunCommandOnAudioThread([ATSourceEffects = MoveTemp(GTSourceEffects)]() mutable { for (const TSoundEffectSourcePtr& EffectPtr : ATSourceEffects) { USoundEffectPreset::UnregisterInstance(EffectPtr); } })
```

<a id="sym-1180409"></a>

## Audio::FMixerSourceManager::ResetSourceEffectChain::__anon42349b1c1002::__anon42349b1c1102

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1333 · function

```
Audio::FMixerSourceManager::ResetSourceEffectChain::__anon42349b1c1002::__anon42349b1c1102()
```

Лямбда AST · строки 1333–1338

```
1332 Захват лямбды — [ATSourceEffects = MoveTemp(GTSourceEffects)]
1334 Перебор — for (const TSoundEffectSourcePtr& EffectPtr : ATSourceEffects)
1336   Вызывает USoundEffectPreset::UnregisterInstance(EffectPtr)
```

<a id="sym-1180410"></a>

## Audio::FMixerSourceManager::GetFreeSourceId

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1347 · function

```
bool Audio::FMixerSourceManager::GetFreeSourceId(int32 & OutSourceId)
```

AST · строки 1347–1367

```
1349 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1351 Если (GameThreadInfo.FreeSourceIndices.Num())
1353   Записывает в OutSourceId значение GameThreadInfo.FreeSourceIndices.Pop()
1355   Вызывает AUDIO_MIXER_CHECK(OutSourceId < NumLegacySources)
1356   Вызывает AUDIO_MIXER_CHECK(!GameThreadInfo.bIsBusy[OutSourceId])
1358   Вызывает AUDIO_MIXER_CHECK(!GameThreadInfo.bIsDebugMode[OutSourceId])
1359   Вызывает AUDIO_MIXER_CHECK(NumActiveSources < NumLegacySources)
1360   Операция — ++NumActiveSources
1362   Записывает в GameThreadInfo.bIsBusy[OutSourceId] значение true
1363   Возвращает true
1365 Вызывает AUDIO_MIXER_CHECK(false)
1366 Возвращает false
```

<a id="sym-1180411"></a>

## Audio::FMixerSourceManager::GetNumActiveSources

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1369 · function

```
int32 Audio::FMixerSourceManager::GetNumActiveSources() const
```

AST · строки 1369–1372

```
1371 Возвращает NumActiveSources
```

<a id="sym-1180412"></a>

## Audio::FMixerSourceManager::GetNumActiveAudioBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1374 · function

```
int32 Audio::FMixerSourceManager::GetNumActiveAudioBuses() const
```

Возвращает результат AudioBuses.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1374–1377

```
1376 Возвращает AudioBuses.Num()
```

<a id="sym-1180413"></a>

## Audio::FMixerSourceManager::InitSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1379 · function

```
void Audio::FMixerSourceManager::InitSource(const int32 SourceId,const FMixerSourceVoiceInitParams & InitParams)
```

AST · строки 1379–1740

```
1381 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
1382 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
1383 Вызывает AUDIO_MIXER_CHECK(!GameThreadInfo.bIsDebugMode[SourceId])
1384 Вызывает AUDIO_MIXER_CHECK(InitParams.SourceListener != nullptr)
1385 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1387 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
1388   Записывает в GameThreadInfo.bIsDebugMode[SourceId] значение InitParams.bIsDebugMode
1392 Записывает в GameThreadInfo.bNeedsSpeakerMap[SourceId] значение true
1394 Записывает в GameThreadInfo.bIsUsingHRTFSpatializer[SourceId] значение InitParams.bUseHRTFSpatialization
1397 Объявляет — FSoundEffectSourceInitData InitData;
1398 Записывает в InitData.SampleRate значение MixerDevice->SampleRate
1399 Записывает в InitData.NumSourceChannels значение InitParams.NumInputChannels
1400 Записывает в InitData.AudioClock значение MixerDevice->GetAudioTime()
1401 Записывает в InitData.AudioDeviceId значение MixerDevice->DeviceID
1403 Объявляет — TArray<TSoundEffectSourcePtr> SourceEffectChain;
1404 Вызывает BuildSourceEffectChain(SourceId, InitData, InitParams.SourceEffectChain, SourceEffectChain)
1406 Объявляет — FModulationDestination VolumeMod;
1407 Вызывает VolumeMod.Init(MixerDevice->DeviceID, FName("Volume"), false /* bInIsBuffered */, true /* bInValueLinear */)
1408 Вызывает VolumeMod.SetModulators(InitParams.ModulationSettings.VolumeModulationDestination.Modulators)
1410 Объявляет — FModulationDestination PitchMod;
1411 Вызывает PitchMod.Init(MixerDevice->DeviceID, FName("Pitch"), false /* bInIsBuffered */)
1412 Вызывает PitchMod.SetModulators(InitParams.ModulationSettings.PitchModulationDestination.Modulators)
1414 Объявляет — FModulationDestination HighpassMod;
1415 Вызывает HighpassMod.Init(MixerDevice->DeviceID, FName("HPFCutoffFrequency"), false /* bInIsBuffered */)
1416 Вызывает HighpassMod.SetModulators(InitParams.ModulationSettings.HighpassModulationDestination.Modulators)
1418 Объявляет — FModulationDestination LowpassMod;
1419 Вызывает LowpassMod.Init(MixerDevice->DeviceID, FName("LPFCutoffFrequency"), false /* bInIsBuffered */)
1420 Вызывает LowpassMod.SetModulators(InitParams.ModulationSettings.LowpassModulationDestination.Modulators)
1422 Вызывает AudioMixerThreadCommand([ this, SourceId, InitParams, VolumeModulation = MoveTemp(VolumeMod), HighpassModulation = MoveTemp(HighpassMod), LowpassModulation = MoveTemp(LowpassMod), PitchModulation = MoveTemp(PitchMod), SourceEffectChain ]() mutable { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); AUDIO_MIXER_CHECK(InitParams.SourceVoice != nullptr); FSourceInfo& SourceInfo = SourceInfos[SourceId]; // Initialize the mixer source buffer decoder with the given mixer buffer SourceInfo.MixerSourceBuffer = InitParams.MixerSourceBuffer; AUDIO_MIXER_CHECK(SourceInfo.MixerSourceBuffer.IsValid()); SourceInfo.MixerSourceBuffer->Init(); SourceInfo.MixerSourceBuffer->OnBeginGenerate(); SourceInfo.bIs3D = InitParams.bIs3D; SourceInfo.bIsPlaying = false; SourceInfo.bIsPaused = false; SourceInfo.bIsPausedForQuantization = false; SourceInfo.bDelayLineSet = false; SourceInfo.bIsStopping = false; SourceInfo.bIsActive = true; SourceInfo.bIsBusy = true; SourceInfo.bIsDone = false; SourceInfo.bIsLastBuffer = false; SourceInfo.bUseHRTFSpatializer = InitParams.bUseHRTFSpatialization; SourceInfo.bIsExternalSend = InitParams.bIsExternalSend; SourceInfo.bIsVorbis = InitParams.bIsVorbis; SourceInfo.PlayOrder = InitParams.PlayOrder; SourceInfo.ActiveSoundPlayOrder = InitParams.ActiveSoundPlayOrder; SourceInfo.AudioComponentID = InitParams.AudioComponentID; SourceInfo.bIsSoundfield = InitParams.bIsSoundfield; SourceInfo.bResampling = false; #if UE_AUDIO_PROFILERTRACE_ENABLED if (SourceInfo.MixerSourceBuffer.IsValid()) { InstanceIdToPlayOrderMap.Add(SourceInfo.MixerSourceBuffer->GetInstanceID(), SourceInfo.PlayOrder); } #endif // UE_AUDIO_PROFILERTRACE_ENABLED // Call initialization from the render thread so anything wanting to do any initialization here can do so (e.g. procedural sound waves) SourceInfo.SourceListener = InitParams.SourceListener; SourceInfo.SourceListener->OnBeginGenerate(); SourceInfo.NumInputChannels = InitParams.NumInputChannels; SourceInfo.NumInputFrames = InitParams.NumInputFrames; SourceInfo.Resampler.Reset(SourceInfo.NumInputChannels); // init and zero-out buffers const int32 BufferSize = NumOutputFrames * InitParams.NumInputChannels; SourceInfo.PreEffectBuffer.Reset(); SourceInfo.PreEffectBuffer.AddZeroed(BufferSize); SourceInfo.PreDistanceAttenuationBuffer.Reset(); SourceInfo.PreDistanceAttenuationBuffer.AddZeroed(BufferSize); SourceInfo.PostDistanceAttenuationBuffer.Reset(); SourceInfo.PostDistanceAttenuationBuffer.AddZeroed(BufferSize); // Initialize the number of per-source LPF filters based on input channels SourceInfo.LowPassFilter.Init(MixerDevice->SampleRate, InitParams.NumInputChannels); SourceInfo.HighPassFilter.Init(MixerDevice->SampleRate, InitParams.NumInputChannels); Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams; EnvelopeFollowerInitParams.SampleRate = MixerDevice->SampleRate / NumOutputFrames; EnvelopeFollowerInitParams.AttackTimeMsec = (float)InitParams.EnvelopeFollowerAttackTime; EnvelopeFollowerInitParams.ReleaseTimeMsec = (float)InitParams.EnvelopeFollowerReleaseTime; EnvelopeFollowerInitParams.Mode = EPeakMode::Peak; SourceInfo.SourceEnvelopeFollower = Audio::FInlineEnvelopeFollower(EnvelopeFollowerInitParams); SourceInfo.VolumeModulation = MoveTemp(VolumeModulation); SourceInfo.PitchModulation = MoveTemp(PitchModulation); SourceInfo.LowpassModulation = MoveTemp(LowpassModulation); SourceInfo.HighpassModulation = MoveTemp(HighpassModulation); // Pass required info to clock manager const FQuartzQuantizedRequestData& QuantData = InitParams.QuantizedRequestData; if (QuantData.QuantizedCommandPtr) { if (false == MixerDevice->QuantizedEventClockManager.DoesClockExist(QuantData.ClockName)) { UE_LOGF(LogAudioMixer, Warning, "Quantization Clock: '%ls' Does not exist.", *QuantData.ClockName.ToString()); QuantData.QuantizedCommandPtr->Cancel(); } else { FQuartzQuantizedCommandInitInfo QuantCommandInitInfo(QuantData, MixerDevice->GetSampleRate(), SourceId); SourceInfo.QuantizedCommandHandle = MixerDevice->QuantizedEventClockManager.AddCommandToClock(QuantCommandInitInfo); } } // Create the spatialization plugin source effect if (InitParams.bUseHRTFSpatialization) { AUDIO_MIXER_CHECK(bUsingSpatializationPlugin); LLM_SCOPE(ELLMTag::AudioMixerPlugins); // re-cache the spatialization plugin in case it changed bUsingSpatializationPlugin = false; SpatialInterfaceInfo = MixerDevice->GetCurrentSpatializationPluginInterfaceInfo(); const auto& SpatializationPlugin = SpatialInterfaceInfo.SpatializationPlugin; if (SpatialInterfaceInfo.SpatializationPlugin.IsValid()) { bUsingSpatializationPlugin = true; } SpatialInterfaceInfo.SpatializationPlugin->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.NumInputChannels, InitParams.SpatializationPluginSettings); } // Create the occlusion plugin source effect if (InitParams.OcclusionPluginSettings != nullptr) { MixerDevice->OcclusionInterface->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.NumInputChannels, InitParams.OcclusionPluginSettings); SourceInfo.bUseOcclusionPlugin = true; } // Create the reverb plugin source effect if (InitParams.ReverbPluginSettings != nullptr) { MixerDevice->ReverbPluginInterface->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.NumInputChannels, InitParams.ReverbPluginSettings); SourceInfo.bUseReverbPlugin = true; } if (InitParams.AudioLink.IsValid()) { SourceInfo.AudioLink = InitParams.AudioLink; } // Optional Source Buffer listener. SourceInfo.SourceBufferListener = InitParams.SourceBufferListener; SourceInfo.bShouldSourceBufferListenerZeroBuffer = InitParams.bShouldSourceBufferListenerZeroBuffer; // Default all sounds to not consider effect chain tails when playing SourceInfo.bEffectTailsDone = true; // Which forms of routing to enable SourceInfo.bEnableBusSends = InitParams.bEnableBusSends; SourceInfo.bEnableBaseSubmix = InitParams.bEnableBaseSubmix; SourceInfo.bEnableSubmixSends = InitParams.bEnableSubmixSends; SourceInfo.bHasAttenuationSubmixSends = InitParams.bHasAttenuationSubmixSends; // Copy the source effect chain if the channel count is less than or equal to the number of channels supported by the effect chain if (InitParams.NumInputChannels <= InitParams.SourceEffectChainMaxSupportedChannels) { // If we're told to care about effect chain tails, then we're not allowed // to stop playing until the effect chain tails are finished SourceInfo.bEffectTailsDone = !InitParams.bPlayEffectChainTails; SourceInfo.SourceEffectChainId = InitParams.SourceEffectChainId; // Add the effect chain instances SourceInfo.SourceEffects = MoveTemp(SourceEffectChain); // Add a slot entry for the preset so it can change while running. This will get sent to the running effect instance if the preset changes. SourceInfo.SourceEffectPresets.Add(nullptr); // If this is going to be a source bus, add this source id to the list of active bus ids if (InitParams.AudioBusId != INDEX_NONE) { // Setting this BusId will flag this source as a bus. It doesn't try to generate 
					// audio in the normal way but instead will render in a second stage, after normal source rendering.
					SourceInfo.AudioBusId = InitParams.AudioBusId;

					// Source bus duration allows us to stop a bus after a given time
					if (InitParams.SourceBusDuration != 0.0f)
					{
						SourceInfo.SourceBusDurationFrames = InitParams.SourceBusDuration * MixerDevice->GetSampleRate();
					}

					// If the bus is not registered, make a new entry. This will default to an automatic audio bus until explicitly made manual later.
					bool bAlreadyExisted = false;
					TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(SourceInfo.AudioBusId, InitParams.AudioBusChannels, true, &bAlreadyExisted);
					AudioBusPtr->AddInstanceId(SourceId, SourceInfo.PlayOrder, InitParams.NumInputChannels);

#if UE_AUDIO_PROFILERTRACE_ENABLED
					if (!bAlreadyExisted)
					{
						AudioBusPtr->BusName = InitParams.AudioBusName;
						TraceAudioBusStartMessage(MixerDevice->DeviceID, InitParams.AudioBusId, InitParams.AudioBusName, InitParams.AudioBusChannels);
					}
#endif // UE_AUDIO_PROFILERTRACE_ENABLED
				}

			}

			// Iterate through source's bus sends and add this source to the bus send list // Note: buses can also send their audio to other buses. for (int32 BusSendType = 0; BusSendType < (int32)EBusSendType::Count; ++BusSendType) { for (const FInitAudioBusSend& AudioBusSend : InitParams.AudioBusSends[BusSendType]) { // New struct to map which source (SourceId) is sending to the bus FAudioBusSend NewAudioBusSend; NewAudioBusSend.SourceId = SourceId; NewAudioBusSend.WaveInstancePlayOrder = SourceInfo.PlayOrder; NewAudioBusSend.SendLevel = AudioBusSend.SendLevel; // Get existing BusId and add the send, or create new bus registration. A newly created bus won't output audio, but
					// we register the send anyway in the event that this bus does play, we'll know to send this // source's audio to it.
					bool bAlreadyExisted = false;
					TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(AudioBusSend.AudioBusId, AudioBusSend.BusChannels, true, &bAlreadyExisted);

					if (AudioBusSend.Filter.IsFiltering())
					{
						NewAudioBusSend.Filter = AudioBusSend.Filter;
						const int32 NumSourceChannels = FMath::Max(SourceInfo.NumInputChannels, 1);
						NewAudioBusSend.Lpf.Init(MixerDevice->SampleRate, NumSourceChannels);
						NewAudioBusSend.Hpf.Init(MixerDevice->SampleRate, NumSourceChannels);
					}

					AudioBusPtr->AddSend((EBusSendType)BusSendType, NewAudioBusSend);
#if UE_AUDIO_PROFILERTRACE_ENABLED
					if (!bAlreadyExisted)
					{
						AudioBusPtr->BusName = AudioBusSend.AudioBusName;
						TraceAudioBusStartMessage(MixerDevice->DeviceID, AudioBusSend.AudioBusId, AudioBusSend.AudioBusName, AudioBusSend.BusChannels);
					}
#endif // UE_AUDIO_PROFILERTRACE_ENABLED
					
					// Store on this source, which buses its sending its audio to
					SourceInfo.AudioBusSends[BusSendType].Add(AudioBusSend.AudioBusId);
				}
			}

			AUDIO_MIXER_CHECK(MixerSources[SourceId] == nullptr);
			MixerSources[SourceId] = InitParams.SourceVoice;

			// Loop through the source's sends and add this source to those submixes with the send info AUDIO_MIXER_CHECK(SourceInfo.SubmixSends.Num() == 0); // Initialize a new downmix data: check(SourceId < SourceInfos.Num()); const int32 SourceInputChannels = (SourceInfo.bUseHRTFSpatializer && !SourceInfo.bIsExternalSend) ? 2 : SourceInfo.NumInputChannels; // Collect the soundfield encoding keys we need to initialize with our output buffers TArray<FMixerSubmixPtr> SoundfieldSubmixSends; for (int32 i = 0; i < InitParams.SubmixSends.Num(); ++i) { const FMixerSourceSubmixSend& MixerSubmixSend = InitParams.SubmixSends[i]; FMixerSubmixPtr SubmixPtr = MixerSubmixSend.Submix.Pin(); if (SubmixPtr.IsValid()) { FMixerSourceSubmixSend& AddedSend = SourceInfo.SubmixSends.Add_GetRef(MixerSubmixSend); AddedSend.SubmixId = SubmixPtr->GetId(); if (AddedSend.Filter.IsFiltering()) { // Use device output channel count: the filtered buffer is the source device-format output // buffer, not the destination submix output channel count. const int32 NumDeviceChannels = FMath::Max(MixerDevice->GetNumDeviceChannels(), 1); AddedSend.Lpf.Init(MixerDevice->SampleRate, NumDeviceChannels); AddedSend.Hpf.Init(MixerDevice->SampleRate, NumDeviceChannels); // Snap coefficients to the initial cutoffs immediately. bIsFirstFrequencyChange (reset by // Init) forces CurrInterpLength=0 in StartFrequencyInterpolation, so coefficients land on // the target without interpolation rather than ramping from the default. if (AddedSend.Filter.bEnableLPF) { AddedSend.Lpf.StartFrequencyInterpolation(AddedSend.Filter.LpfCutoff, 1); } if (AddedSend.Filter.bEnableHPF) { AddedSend.Hpf.StartFrequencyInterpolation(AddedSend.Filter.HpfCutoff, 1); } } if (MixerSubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation) { SourceInfo.bHasPreDistanceAttenuationSend = true; } SubmixPtr->AddOrSetSourceById(SourceId, MixerSubmixSend.SendLevel, MixerSubmixSend.SubmixSendStage); if (SubmixPtr->IsSoundfieldSubmix()) { SoundfieldSubmixSends.Add(SubmixPtr); } } } // Initialize the submix output source for this source id FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId]; FMixerSourceSubmixOutputBufferSettings SourceSubmixOutputResetSettings; SourceSubmixOutputResetSettings.NumOutputChannels = MixerDevice->GetDeviceOutputChannels(); SourceSubmixOutputResetSettings.NumSourceChannels = SourceInputChannels; SourceSubmixOutputResetSettings.SoundfieldSubmixSends = SoundfieldSubmixSends; SourceSubmixOutputResetSettings.bIs3D = SourceInfo.bIs3D; SourceSubmixOutputResetSettings.bIsSoundfield = SourceInfo.bIsSoundfield; SourceSubmixOutputBuffer.Reset(SourceSubmixOutputResetSettings); #if AUDIO_MIXER_ENABLE_DEBUG_MODE AUDIO_MIXER_CHECK(!SourceInfo.bIsDebugMode); SourceInfo.bIsDebugMode = InitParams.bIsDebugMode; SourceInfo.DebugName = InitParams.DebugName; #endif if (UseRenderScheduler()) { GetRenderScheduler().AddStep(FAudioRenderStepId::FromWaveInstancePlayOrder(SourceInfo.PlayOrder), &SourceInfo); } AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is initializing")); })
```

<a id="sym-1180414"></a>

## Audio::FMixerSourceManager::InitSource::__anon42349b1c1202

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1432 · function

```
Audio::FMixerSourceManager::InitSource::__anon42349b1c1202()
```

Лямбда AST · строки 1432–1739

```
1422 Захват лямбды — [ this, SourceId, InitParams, VolumeModulation = MoveTemp(VolumeMod), HighpassModulation = MoveTemp(HighpassMod), LowpassModulation = MoveTemp(LowpassMod), PitchModulation = MoveTemp(PitchMod), SourceEffectChain ]
1433 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1434 Вызывает AUDIO_MIXER_CHECK(InitParams.SourceVoice != nullptr)
1436 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
1439 Записывает в SourceInfo.MixerSourceBuffer значение InitParams.MixerSourceBuffer
1440 Вызывает AUDIO_MIXER_CHECK(SourceInfo.MixerSourceBuffer.IsValid())
1441 Вызывает SourceInfo.MixerSourceBuffer->Init()
1442 Вызывает SourceInfo.MixerSourceBuffer->OnBeginGenerate()
1444 Записывает в SourceInfo.bIs3D значение InitParams.bIs3D
1445 Записывает в SourceInfo.bIsPlaying значение false
1446 Записывает в SourceInfo.bIsPaused значение false
1447 Записывает в SourceInfo.bIsPausedForQuantization значение false
1448 Записывает в SourceInfo.bDelayLineSet значение false
1449 Записывает в SourceInfo.bIsStopping значение false
1450 Записывает в SourceInfo.bIsActive значение true
1451 Записывает в SourceInfo.bIsBusy значение true
1452 Записывает в SourceInfo.bIsDone значение false
1453 Записывает в SourceInfo.bIsLastBuffer значение false
1454 Записывает в SourceInfo.bUseHRTFSpatializer значение InitParams.bUseHRTFSpatialization
1455 Записывает в SourceInfo.bIsExternalSend значение InitParams.bIsExternalSend
1456 Записывает в SourceInfo.bIsVorbis значение InitParams.bIsVorbis
1457 Записывает в SourceInfo.PlayOrder значение InitParams.PlayOrder
1458 Записывает в SourceInfo.ActiveSoundPlayOrder значение InitParams.ActiveSoundPlayOrder
1459 Записывает в SourceInfo.AudioComponentID значение InitParams.AudioComponentID
1460 Записывает в SourceInfo.bIsSoundfield значение InitParams.bIsSoundfield
1461 Записывает в SourceInfo.bResampling значение false
1463 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1464   Если (SourceInfo.MixerSourceBuffer.IsValid())
1466     Вызывает InstanceIdToPlayOrderMap.Add(SourceInfo.MixerSourceBuffer->GetInstanceID(), SourceInfo.PlayOrder)
1471 Записывает в SourceInfo.SourceListener значение InitParams.SourceListener
1472 Вызывает SourceInfo.SourceListener->OnBeginGenerate()
1474 Записывает в SourceInfo.NumInputChannels значение InitParams.NumInputChannels
1475 Записывает в SourceInfo.NumInputFrames значение InitParams.NumInputFrames
1477 Вызывает SourceInfo.Resampler.Reset(SourceInfo.NumInputChannels)
1480 Объявляет — const int32 BufferSize = NumOutputFrames * InitParams.NumInputChannels;
1481 Вызывает SourceInfo.PreEffectBuffer.Reset()
1482 Вызывает SourceInfo.PreEffectBuffer.AddZeroed(BufferSize)
1484 Вызывает SourceInfo.PreDistanceAttenuationBuffer.Reset()
1485 Вызывает SourceInfo.PreDistanceAttenuationBuffer.AddZeroed(BufferSize)
1487 Вызывает SourceInfo.PostDistanceAttenuationBuffer.Reset()
1488 Вызывает SourceInfo.PostDistanceAttenuationBuffer.AddZeroed(BufferSize)
1491 Вызывает SourceInfo.LowPassFilter.Init(MixerDevice->SampleRate, InitParams.NumInputChannels)
1492 Вызывает SourceInfo.HighPassFilter.Init(MixerDevice->SampleRate, InitParams.NumInputChannels)
1494 Объявляет — Audio::FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
1495 Записывает в EnvelopeFollowerInitParams.SampleRate значение MixerDevice->SampleRate / NumOutputFrames
1496 Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение (float)InitParams.EnvelopeFollowerAttackTime
1497 Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение (float)InitParams.EnvelopeFollowerReleaseTime
1498 Записывает в EnvelopeFollowerInitParams.Mode значение EPeakMode::Peak
1499 Записывает в SourceInfo.SourceEnvelopeFollower значение Audio::FInlineEnvelopeFollower(EnvelopeFollowerInitParams)
1501 Записывает в SourceInfo.VolumeModulation значение MoveTemp(VolumeModulation)
1502 Записывает в SourceInfo.PitchModulation значение MoveTemp(PitchModulation)
1503 Записывает в SourceInfo.LowpassModulation значение MoveTemp(LowpassModulation)
1504 Записывает в SourceInfo.HighpassModulation значение MoveTemp(HighpassModulation)
1507 Объявляет — const FQuartzQuantizedRequestData& QuantData = InitParams.QuantizedRequestData;
1508 Если (QuantData.QuantizedCommandPtr)
1510   Если (false == MixerDevice->QuantizedEventClockManager.DoesClockExist(QuantData.ClockName))
1512     Вызывает UE_LOGF(LogAudioMixer, Warning, "Quantization Clock: '%ls' Does not exist.", *QuantData.ClockName.ToString())
1513     Вызывает QuantData.QuantizedCommandPtr->Cancel()
1515   Иначе
1517     Объявляет — FQuartzQuantizedCommandInitInfo QuantCommandInitInfo(QuantData, MixerDevice->GetSampleRate(), SourceId);
1518     Записывает в SourceInfo.QuantizedCommandHandle значение MixerDevice->QuantizedEventClockManager.AddCommandToClock(QuantCommandInitInfo)
1524 Если (InitParams.bUseHRTFSpatialization)
1526   Вызывает AUDIO_MIXER_CHECK(bUsingSpatializationPlugin)
1527   Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
1530   Записывает в bUsingSpatializationPlugin значение false
1531   Записывает в SpatialInterfaceInfo значение MixerDevice->GetCurrentSpatializationPluginInterfaceInfo()
1532   Объявляет — const auto& SpatializationPlugin = SpatialInterfaceInfo.SpatializationPlugin;
1533   Если (SpatialInterfaceInfo.SpatializationPlugin.IsValid())
1535     Записывает в bUsingSpatializationPlugin значение true
1538   Вызывает SpatialInterfaceInfo.SpatializationPlugin->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.NumInputChannels, InitParams.SpatializationPluginSettings)
1542 Если (InitParams.OcclusionPluginSettings != nullptr)
1544   Вызывает MixerDevice->OcclusionInterface->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.NumInputChannels, InitParams.OcclusionPluginSettings)
1545   Записывает в SourceInfo.bUseOcclusionPlugin значение true
1549 Если (InitParams.ReverbPluginSettings != nullptr)
1551   Вызывает MixerDevice->ReverbPluginInterface->OnInitSource(SourceId, InitParams.AudioComponentUserID, InitParams.NumInputChannels, InitParams.ReverbPluginSettings)
1552   Записывает в SourceInfo.bUseReverbPlugin значение true
1555 Если (InitParams.AudioLink.IsValid())
1557   Записывает в SourceInfo.AudioLink значение InitParams.AudioLink
1561 Записывает в SourceInfo.SourceBufferListener значение InitParams.SourceBufferListener
1562 Записывает в SourceInfo.bShouldSourceBufferListenerZeroBuffer значение InitParams.bShouldSourceBufferListenerZeroBuffer
1565 Записывает в SourceInfo.bEffectTailsDone значение true
1568 Записывает в SourceInfo.bEnableBusSends значение InitParams.bEnableBusSends
1569 Записывает в SourceInfo.bEnableBaseSubmix значение InitParams.bEnableBaseSubmix
1570 Записывает в SourceInfo.bEnableSubmixSends значение InitParams.bEnableSubmixSends
1571 Записывает в SourceInfo.bHasAttenuationSubmixSends значение InitParams.bHasAttenuationSubmixSends
1574 Если (InitParams.NumInputChannels <= InitParams.SourceEffectChainMaxSupportedChannels)
1578   Записывает в SourceInfo.bEffectTailsDone значение !InitParams.bPlayEffectChainTails
1579   Записывает в SourceInfo.SourceEffectChainId значение InitParams.SourceEffectChainId
1582   Записывает в SourceInfo.SourceEffects значение MoveTemp(SourceEffectChain)
1585   Вызывает SourceInfo.SourceEffectPresets.Add(nullptr)
1587   Если (InitParams.AudioBusId != INDEX_NONE)
1591     Записывает в SourceInfo.AudioBusId значение InitParams.AudioBusId
1594     Если (InitParams.SourceBusDuration != 0.0f)
1596       Записывает в SourceInfo.SourceBusDurationFrames значение InitParams.SourceBusDuration * MixerDevice->GetSampleRate()
1600     Объявляет — bool bAlreadyExisted = false;
1601     Объявляет — TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(SourceInfo.AudioBusId, InitParams.AudioBusChannels, true, &bAlreadyExisted);
1602     Вызывает AudioBusPtr->AddInstanceId(SourceId, SourceInfo.PlayOrder, InitParams.NumInputChannels)
1604     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1605       Если (!bAlreadyExisted)
1607         Записывает в AudioBusPtr->BusName значение InitParams.AudioBusName
1608         Вызывает TraceAudioBusStartMessage(MixerDevice->DeviceID, InitParams.AudioBusId, InitParams.AudioBusName, InitParams.AudioBusChannels)
1617 Цикл — for (int32 BusSendType = 0; BusSendType < (int32)EBusSendType::Count; ++BusSendType)
1619   Перебор — for (const FInitAudioBusSend& AudioBusSend : InitParams.AudioBusSends[BusSendType])
1622     Объявляет — FAudioBusSend NewAudioBusSend;
1623     Записывает в NewAudioBusSend.SourceId значение SourceId
1624     Записывает в NewAudioBusSend.WaveInstancePlayOrder значение SourceInfo.PlayOrder
1625     Записывает в NewAudioBusSend.SendLevel значение AudioBusSend.SendLevel
1630     Объявляет — bool bAlreadyExisted = false;
1631     Объявляет — TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(AudioBusSend.AudioBusId, AudioBusSend.BusChannels, true, &bAlreadyExisted);
1633     Если (AudioBusSend.Filter.IsFiltering())
1635       Записывает в NewAudioBusSend.Filter значение AudioBusSend.Filter
1636       Объявляет — const int32 NumSourceChannels = FMath::Max(SourceInfo.NumInputChannels, 1);
1637       Вызывает NewAudioBusSend.Lpf.Init(MixerDevice->SampleRate, NumSourceChannels)
1638       Вызывает NewAudioBusSend.Hpf.Init(MixerDevice->SampleRate, NumSourceChannels)
1641     Вызывает AudioBusPtr->AddSend((EBusSendType)BusSendType, NewAudioBusSend)
1642     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1643       Если (!bAlreadyExisted)
1645         Записывает в AudioBusPtr->BusName значение AudioBusSend.AudioBusName
1646         Вызывает TraceAudioBusStartMessage(MixerDevice->DeviceID, AudioBusSend.AudioBusId, AudioBusSend.AudioBusName, AudioBusSend.BusChannels)
1651     Вызывает SourceInfo.AudioBusSends[BusSendType].Add(AudioBusSend.AudioBusId)
1655 Вызывает AUDIO_MIXER_CHECK(MixerSources[SourceId] == nullptr)
1656 Записывает в MixerSources[SourceId] значение InitParams.SourceVoice
1660 Вызывает AUDIO_MIXER_CHECK(SourceInfo.SubmixSends.Num() == 0)
1663 Вызывает check(SourceId < SourceInfos.Num())
1664 Объявляет — const int32 SourceInputChannels = (SourceInfo.bUseHRTFSpatializer && !SourceInfo.bIsExternalSend) ? 2 : SourceInfo.NumInputChannels;
1667 Объявляет — TArray<FMixerSubmixPtr> SoundfieldSubmixSends;
1669 Цикл — for (int32 i = 0; i < InitParams.SubmixSends.Num(); ++i)
1671   Объявляет — const FMixerSourceSubmixSend& MixerSubmixSend = InitParams.SubmixSends[i];
1673   Объявляет — FMixerSubmixPtr SubmixPtr = MixerSubmixSend.Submix.Pin();
1674   Если (SubmixPtr.IsValid())
1676     Объявляет — FMixerSourceSubmixSend& AddedSend = SourceInfo.SubmixSends.Add_GetRef(MixerSubmixSend);
1677     Записывает в AddedSend.SubmixId значение SubmixPtr->GetId()
1679     Если (AddedSend.Filter.IsFiltering())
1683       Объявляет — const int32 NumDeviceChannels = FMath::Max(MixerDevice->GetNumDeviceChannels(), 1);
1684       Вызывает AddedSend.Lpf.Init(MixerDevice->SampleRate, NumDeviceChannels)
1685       Вызывает AddedSend.Hpf.Init(MixerDevice->SampleRate, NumDeviceChannels)
1690       Если (AddedSend.Filter.bEnableLPF)
1692         Вызывает AddedSend.Lpf.StartFrequencyInterpolation(AddedSend.Filter.LpfCutoff, 1)
1695       Если (AddedSend.Filter.bEnableHPF)
1697         Вызывает AddedSend.Hpf.StartFrequencyInterpolation(AddedSend.Filter.HpfCutoff, 1)
1701     Если (MixerSubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation)
1703       Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение true
1706     Вызывает SubmixPtr->AddOrSetSourceById(SourceId, MixerSubmixSend.SendLevel, MixerSubmixSend.SubmixSendStage)
1708     Если (SubmixPtr->IsSoundfieldSubmix())
1710       Вызывает SoundfieldSubmixSends.Add(SubmixPtr)
1716 Объявляет — FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
1718 Объявляет — FMixerSourceSubmixOutputBufferSettings SourceSubmixOutputResetSettings;
1719 Записывает в SourceSubmixOutputResetSettings.NumOutputChannels значение MixerDevice->GetDeviceOutputChannels()
1720 Записывает в SourceSubmixOutputResetSettings.NumSourceChannels значение SourceInputChannels
1721 Записывает в SourceSubmixOutputResetSettings.SoundfieldSubmixSends значение SoundfieldSubmixSends
1722 Записывает в SourceSubmixOutputResetSettings.bIs3D значение SourceInfo.bIs3D
1723 Записывает в SourceSubmixOutputResetSettings.bIsSoundfield значение SourceInfo.bIsSoundfield
1725 Вызывает SourceSubmixOutputBuffer.Reset(SourceSubmixOutputResetSettings)
1727 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
1728   Вызывает AUDIO_MIXER_CHECK(!SourceInfo.bIsDebugMode)
1729   Записывает в SourceInfo.bIsDebugMode значение InitParams.bIsDebugMode
1730   Записывает в SourceInfo.DebugName значение InitParams.DebugName
1733 Если (UseRenderScheduler())
1735   Вызывает GetRenderScheduler().AddStep(FAudioRenderStepId::FromWaveInstancePlayOrder(SourceInfo.PlayOrder), &SourceInfo)
1738 Вызывает AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is initializing"))
```

<a id="sym-1180415"></a>

## Audio::FMixerSourceManager::ReleaseSourceId

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1742 · function

```
void Audio::FMixerSourceManager::ReleaseSourceId(const int32 SourceId)
```

AST · строки 1742–1771

```
1744 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
1745 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1747 Вызывает AUDIO_MIXER_CHECK(NumActiveSources > 0)
1748 Операция — --NumActiveSources
1750 Записывает в GameThreadInfo.bIsBusy[SourceId] значение false
1752 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
1753   Записывает в GameThreadInfo.bIsDebugMode[SourceId] значение false
1756 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1757   Записывает в GameThreadInfo.CPUCoreUtilization[SourceId] значение 0.0f
1760 Записывает в GameThreadInfo.RelativeRenderCost[SourceId] значение 1.0f
1761 Вызывает GameThreadInfo.FreeSourceIndices.Push(SourceId)
1763 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.FreeSourceIndices.Contains(SourceId))
1765 Вызывает AudioMixerThreadCommand([this, SourceId]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); ReleaseSource(SourceId); })
```

<a id="sym-1180416"></a>

## Audio::FMixerSourceManager::ReleaseSourceId::__anon42349b1c1302

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1766 · function

```
Audio::FMixerSourceManager::ReleaseSourceId::__anon42349b1c1302()
```

Лямбда AST · строки 1766–1770

```
1765 Захват лямбды — [this, SourceId]
1767 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1769 Вызывает ReleaseSource(SourceId)
```

<a id="sym-1180417"></a>

## Audio::FMixerSourceManager::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1773 · function

```
void Audio::FMixerSourceManager::StartAudioBus(FAudioBusKey InAudioBusKey,int32 InNumChannels,bool bInIsAutomatic)
```

AST · строки 1773–1776

```
1775 Вызывает StartAudioBus(InAudioBusKey, FString(), InNumChannels, bInIsAutomatic)
```

<a id="sym-1180418"></a>

## Audio::FMixerSourceManager::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1778 · function

```
void Audio::FMixerSourceManager::StartAudioBus(FAudioBusKey InAudioBusKey,const FString & InAudioBusName,int32 InNumChannels,bool bInIsAutomatic)
```

AST · строки 1778–1810

```
1780 Если (AudioBusKeys_AudioThread.Contains(InAudioBusKey))
1782   Завершает вызов без значения
1785 Вызывает AudioBusKeys_AudioThread.Add(InAudioBusKey)
1787 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1788   Вызывает TraceAudioBusStartMessage(MixerDevice->DeviceID, InAudioBusKey.ObjectId, InAudioBusName, InNumChannels)
1791 Вызывает AudioMixerThreadCommand([this, InAudioBusKey, InNumChannels, bInIsAutomatic, InAudioBusName]() { // If this audio bus id already exists, set it to not be automatic and return it bool bAlreadyExisted = false; TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(InAudioBusKey, InNumChannels, bInIsAutomatic, &bAlreadyExisted); if (bAlreadyExisted) { // If this audio bus already existed, make sure the num channels lines up ensure(AudioBusPtr->GetNumChannels() == InNumChannels); AudioBusPtr->SetAutomatic(bInIsAutomatic); } #if UE_AUDIO_PROFILERTRACE_ENABLED if (AudioBusPtr->BusName.IsEmpty()) { AudioBusPtr->BusName = InAudioBusName; } #endif // UE_AUDIO_PROFILERTRACE_ENABLED }, AUDIO_MIXER_THREAD_COMMAND_STRING("StartAudioBus()"))
```

<a id="sym-1180419"></a>

## Audio::FMixerSourceManager::StartAudioBus::__anon42349b1c1402

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1792 · function

```
Audio::FMixerSourceManager::StartAudioBus::__anon42349b1c1402()
```

Лямбда AST · строки 1792–1809

```
1791 Захват лямбды — [this, InAudioBusKey, InNumChannels, bInIsAutomatic, InAudioBusName]
1794 Объявляет — bool bAlreadyExisted = false;
1795 Объявляет — TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(InAudioBusKey, InNumChannels, bInIsAutomatic, &bAlreadyExisted);
1796 Если (bAlreadyExisted)
1799   Вызывает ensure(AudioBusPtr->GetNumChannels() == InNumChannels)
1800   Вызывает AudioBusPtr->SetAutomatic(bInIsAutomatic)
1803 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1804   Если (AudioBusPtr->BusName.IsEmpty())
1806     Записывает в AudioBusPtr->BusName значение InAudioBusName
```

<a id="sym-1180420"></a>

## Audio::FMixerSourceManager::StopAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1812 · function

```
void Audio::FMixerSourceManager::StopAudioBus(FAudioBusKey InAudioBusKey)
```

AST · строки 1812–1851

```
1814 Если (!AudioBusKeys_AudioThread.Contains(InAudioBusKey))
1816   Завершает вызов без значения
1819 Вызывает AudioBusKeys_AudioThread.Remove(InAudioBusKey)
1821 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1822   Вызывает TraceAudioBusStopMessage(MixerDevice->DeviceID, InAudioBusKey.ObjectId)
1825 Вызывает AudioMixerThreadCommand([this, InAudioBusKey]() { TSharedPtr<FMixerAudioBus>* AudioBusPtr = AudioBuses.Find(InAudioBusKey); if (AudioBusPtr) { if (!(*AudioBusPtr)->IsAutomatic()) { #if UE_AUDIO_PROFILERTRACE_ENABLED StopAutoAudioBusEnvelopeFollower(InAudioBusKey.ObjectId, **AudioBusPtr); #endif // UE_AUDIO_PROFILERTRACE_ENABLED // Immediately stop all sources which were source buses for (FSourceInfo& SourceInfo : SourceInfos) { if (SourceInfo.AudioBusId == InAudioBusKey.ObjectId) { SourceInfo.bIsPlaying = false; SourceInfo.bIsPaused = false; SourceInfo.bIsActive = false; SourceInfo.bIsStopping = false; } } AudioBuses.Remove(InAudioBusKey); } } }, AUDIO_MIXER_THREAD_COMMAND_STRING("StopAudioBus()"))
```

<a id="sym-1180421"></a>

## Audio::FMixerSourceManager::StopAudioBus::__anon42349b1c1502

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1826 · function

```
Audio::FMixerSourceManager::StopAudioBus::__anon42349b1c1502()
```

Лямбда AST · строки 1826–1850

```
1825 Захват лямбды — [this, InAudioBusKey]
1827 Объявляет — TSharedPtr<FMixerAudioBus>* AudioBusPtr = AudioBuses.Find(InAudioBusKey);
1828 Если (AudioBusPtr)
1830   Если (!(*AudioBusPtr)->IsAutomatic())
1832     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1833       Вызывает StopAutoAudioBusEnvelopeFollower(InAudioBusKey.ObjectId, **AudioBusPtr)
1837     Перебор — for (FSourceInfo& SourceInfo : SourceInfos)
1839       Если (SourceInfo.AudioBusId == InAudioBusKey.ObjectId)
1841         Записывает в SourceInfo.bIsPlaying значение false
1842         Записывает в SourceInfo.bIsPaused значение false
1843         Записывает в SourceInfo.bIsActive значение false
1844         Записывает в SourceInfo.bIsStopping значение false
1847     Вызывает AudioBuses.Remove(InAudioBusKey)
```

<a id="sym-1180422"></a>

## Audio::FMixerSourceManager::IsAudioBusActive

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1853 · function

```
bool Audio::FMixerSourceManager::IsAudioBusActive(FAudioBusKey InAudioBusKey) const
```

AST · строки 1853–1857

```
1855 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1856 Возвращает AudioBusKeys_AudioThread.Contains(InAudioBusKey)
```

<a id="sym-1180423"></a>

## Audio::FMixerSourceManager::GetAudioBusNumChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1859 · function

```
int32 Audio::FMixerSourceManager::GetAudioBusNumChannels(FAudioBusKey InAudioBusKey) const
```

AST · строки 1859–1869

```
1861 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1862 Объявляет — TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(InAudioBusKey);
1863 Если (AudioBusPtr.IsValid())
1865   Возвращает AudioBusPtr->GetNumChannels()
1868 Возвращает 0
```

<a id="sym-1180424"></a>

## Audio::FMixerSourceManager::AddPatchOutputForAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1871 · function

```
void Audio::FMixerSourceManager::AddPatchOutputForAudioBus(FAudioBusKey InAudioBusKey,const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

AST · строки 1871–1890

```
1873 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1874 Если (MixerDevice->IsAudioRenderingThread())
1876   Объявляет — TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(InAudioBusKey);
1877   Если (AudioBusPtr.IsValid())
1879     Вызывает AudioBusPtr->AddNewPatchOutput(InPatchOutputStrongPtr)
1882 Иначе
1885   Вызывает AudioMixerThreadMPSCCommand([this, InAudioBusKey, InPatchOutputStrongPtr]() { AddPatchOutputForAudioBus(InAudioBusKey, InPatchOutputStrongPtr); }, AUDIO_MIXER_THREAD_COMMAND_STRING("AddPatchOutputForAudioBus()"))
```

<a id="sym-1180425"></a>

## Audio::FMixerSourceManager::AddPatchOutputForAudioBus::__anon42349b1c1602

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1886 · function

```
Audio::FMixerSourceManager::AddPatchOutputForAudioBus::__anon42349b1c1602()
```

Лямбда AST · строки 1886–1888

```
1885 Захват лямбды — [this, InAudioBusKey, InPatchOutputStrongPtr]
1887 Вызывает AddPatchOutputForAudioBus(InAudioBusKey, InPatchOutputStrongPtr)
```

<a id="sym-1180426"></a>

## Audio::FMixerSourceManager::AddPatchOutputForAudioBus_AudioThread

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1892 · function

```
void Audio::FMixerSourceManager::AddPatchOutputForAudioBus_AudioThread(FAudioBusKey InAudioBusKey,const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

AST · строки 1892–1898

```
1894 Вызывает AudioMixerThreadCommand([this, InAudioBusKey, NewPatchPtr = InPatchOutputStrongPtr]() mutable { AddPatchOutputForAudioBus(InAudioBusKey, NewPatchPtr); }, AUDIO_MIXER_THREAD_COMMAND_STRING("AddPatchOutputForAudioBus_AudioThread()"))
```

<a id="sym-1180427"></a>

## Audio::FMixerSourceManager::AddPatchOutputForAudioBus_AudioThread::__anon42349b1c1702

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1895 · function

```
Audio::FMixerSourceManager::AddPatchOutputForAudioBus_AudioThread::__anon42349b1c1702()
```

Лямбда AST · строки 1895–1897

```
1894 Захват лямбды — [this, InAudioBusKey, NewPatchPtr = InPatchOutputStrongPtr]
1896 Вызывает AddPatchOutputForAudioBus(InAudioBusKey, NewPatchPtr)
```

<a id="sym-1180428"></a>

## Audio::FMixerSourceManager::AddPatchInputForAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1900 · function

```
void Audio::FMixerSourceManager::AddPatchInputForAudioBus(FAudioBusKey InAudioBusKey,const FPatchInput & InPatchInput)
```

AST · строки 1900–1919

```
1902 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1903 Если (MixerDevice->IsAudioRenderingThread())
1905   Объявляет — TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(InAudioBusKey);
1906   Если (AudioBusPtr.IsValid())
1908     Вызывает AudioBusPtr->AddNewPatchInput(InPatchInput)
1911 Иначе
1914   Вызывает AudioMixerThreadMPSCCommand([this, InAudioBusKey, InPatchInput]() { AddPatchInputForAudioBus(InAudioBusKey, InPatchInput); }, AUDIO_MIXER_THREAD_COMMAND_STRING("AddPatchInputForAudioBus()"))
```

<a id="sym-1180429"></a>

## Audio::FMixerSourceManager::AddPatchInputForAudioBus::__anon42349b1c1802

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1915 · function

```
Audio::FMixerSourceManager::AddPatchInputForAudioBus::__anon42349b1c1802()
```

Лямбда AST · строки 1915–1917

```
1914 Захват лямбды — [this, InAudioBusKey, InPatchInput]
1916 Вызывает AddPatchInputForAudioBus(InAudioBusKey, InPatchInput)
```

<a id="sym-1180430"></a>

## Audio::FMixerSourceManager::AddPatchInputForAudioBus_AudioThread

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1921 · function

```
void Audio::FMixerSourceManager::AddPatchInputForAudioBus_AudioThread(FAudioBusKey InAudioBusKey,const FPatchInput & InPatchInput)
```

AST · строки 1921–1927

```
1923 Вызывает AudioMixerThreadCommand([this, InAudioBusKey, InPatchInput]() { AddPatchInputForAudioBus(InAudioBusKey, InPatchInput); }, AUDIO_MIXER_THREAD_COMMAND_STRING("AddPatchInputForAudioBus_AudioThread()"))
```

<a id="sym-1180431"></a>

## Audio::FMixerSourceManager::AddPatchInputForAudioBus_AudioThread::__anon42349b1c1902

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1924 · function

```
Audio::FMixerSourceManager::AddPatchInputForAudioBus_AudioThread::__anon42349b1c1902()
```

Лямбда AST · строки 1924–1926

```
1923 Захват лямбды — [this, InAudioBusKey, InPatchInput]
1925 Вызывает AddPatchInputForAudioBus(InAudioBusKey, InPatchInput)
```

<a id="sym-1180432"></a>

## Audio::FMixerSourceManager::Play

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1929 · function

```
void Audio::FMixerSourceManager::Play(const int32 SourceId)
```

AST · строки 1929–1950

```
1931 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
1932 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
1933 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1935 Вызывает AudioMixerThreadCommand([this, SourceId]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.bIsPlaying = true; SourceInfo.bIsPaused = false; SourceInfo.bIsActive = true; UE_CLOGF(Audio::MatchesLogFilter(*SourceInfo.GetDebugName()), LogAudioTiming, Verbose, "FMixerSourceManager::Play (render thread), Wave=%ls, SourceId=%d", *SourceInfo.GetDebugName(), SourceId); AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is playing")); }, AUDIO_MIXER_THREAD_COMMAND_STRING("Play()"))
```

<a id="sym-1180433"></a>

## Audio::FMixerSourceManager::Play::__anon42349b1c1a02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1936 · function

```
Audio::FMixerSourceManager::Play::__anon42349b1c1a02()
```

Лямбда AST · строки 1936–1949

```
1935 Захват лямбды — [this, SourceId]
1937 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1939 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
1941 Записывает в SourceInfo.bIsPlaying значение true
1942 Записывает в SourceInfo.bIsPaused значение false
1943 Записывает в SourceInfo.bIsActive значение true
1945 Вызывает UE_CLOGF(Audio::MatchesLogFilter(*SourceInfo.GetDebugName()), LogAudioTiming, Verbose, "FMixerSourceManager::Play (render thread), Wave=%ls, SourceId=%d", *SourceInfo.GetDebugName(), SourceId)
1948 Вызывает AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is playing"))
```

<a id="sym-1180434"></a>

## Audio::FMixerSourceManager::CancelQuantizedSound

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1952 · function

```
void Audio::FMixerSourceManager::CancelQuantizedSound(const int32 SourceId)
```

AST · строки 1952–1970

```
1954 Если (!MixerDevice)
1956   Завершает вызов без значения
1962 Если (MixerDevice->IsAudioRenderingThread())
1964   Вызывает StopInternal(SourceId)
1967   Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
1968   Вызывает SetSourceDone(SourceId)
```

<a id="sym-1180435"></a>

## Audio::FMixerSourceManager::Stop

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1972 · function

```
void Audio::FMixerSourceManager::Stop(const int32 SourceId)
```

AST · строки 1972–1990

```
1974 Если (!MixerDevice)
1976   Завершает вызов без значения
1979 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
1983 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
1984 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
1986 Вызывает AudioMixerThreadCommand([this, SourceId]() { StopInternal(SourceId); }, AUDIO_MIXER_THREAD_COMMAND_STRING("Stop()"))
```

<a id="sym-1180436"></a>

## Audio::FMixerSourceManager::Stop::__anon42349b1c1b02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1987 · function

```
Audio::FMixerSourceManager::Stop::__anon42349b1c1b02()
```

Лямбда AST · строки 1987–1989

```
1986 Захват лямбды — [this, SourceId]
1988 Вызывает StopInternal(SourceId)
```

<a id="sym-1180437"></a>

## Audio::FMixerSourceManager::StopInternal

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 1992 · function

```
void Audio::FMixerSourceManager::StopInternal(const int32 SourceId)
```

AST · строки 1992–2011

```
1994 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1996 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
1998 Записывает в SourceInfo.bIsPlaying значение false
1999 Записывает в SourceInfo.bIsPaused значение false
2000 Записывает в SourceInfo.bIsActive значение false
2001 Записывает в SourceInfo.bIsStopping значение false
2003 Если (SourceInfo.bIsPausedForQuantization)
2005   Вызывает UE_LOGF(LogAudioMixer, Display, "StopInternal() cancelling command [%ls]", *SourceInfo.QuantizedCommandHandle.CommandPtr->GetCommandName().ToString())
2006   Вызывает SourceInfo.QuantizedCommandHandle.Cancel()
2007   Записывает в SourceInfo.bIsPausedForQuantization значение false
2010 Вызывает AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is immediately stopping"))
```

<a id="sym-1180438"></a>

## Audio::FMixerSourceManager::StopFade

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2013 · function

```
void Audio::FMixerSourceManager::StopFade(const int32 SourceId,const int32 NumFrames)
```

AST · строки 2013–2057

```
2015 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2016 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2017 Вызывает AUDIO_MIXER_CHECK(NumFrames > 0)
2018 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2020 Вызывает AudioMixerThreadCommand([this, SourceId, NumFrames]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.bIsPaused = false; SourceInfo.bIsStopping = true; if (SourceInfo.bIsPausedForQuantization) { // no need to fade, we haven't actually started playing
				StopInternal(SourceId);
				return;
			}
			
			// Only allow multiple of 4 fade frames and positive
			int32 NumFadeFrames = AlignArbitrary(NumFrames, 4);
			if (NumFadeFrames <= 0)
			{
				// Stop immediately if we've been given no fade frames SourceInfo.bIsPlaying = false; SourceInfo.bIsPaused = false; SourceInfo.bIsActive = false; SourceInfo.bIsStopping = false; } else { // compute the fade slope SourceInfo.VolumeFadeStart = SourceInfo.VolumeSourceStart; SourceInfo.VolumeFadeNumFrames = NumFadeFrames; SourceInfo.VolumeFadeSlope = -SourceInfo.VolumeSourceStart / SourceInfo.VolumeFadeNumFrames; SourceInfo.VolumeFadeFramePosition = 0; } AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is stopping with fade")); }, AUDIO_MIXER_THREAD_COMMAND_STRING("StopFade()"))
```

<a id="sym-1180439"></a>

## Audio::FMixerSourceManager::StopFade::__anon42349b1c1c02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2021 · function

```
Audio::FMixerSourceManager::StopFade::__anon42349b1c1c02()
```

Лямбда AST · строки 2021–2056

```
2020 Захват лямбды — [this, SourceId, NumFrames]
2022 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2024 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2026 Записывает в SourceInfo.bIsPaused значение false
2027 Записывает в SourceInfo.bIsStopping значение true
2029 Если (SourceInfo.bIsPausedForQuantization)
2032   Вызывает StopInternal(SourceId)
2033   Завершает вызов без значения
2037 Объявляет — int32 NumFadeFrames = AlignArbitrary(NumFrames, 4);
2038 Если (NumFadeFrames <= 0)
2041   Записывает в SourceInfo.bIsPlaying значение false
2042   Записывает в SourceInfo.bIsPaused значение false
2043   Записывает в SourceInfo.bIsActive значение false
2044   Записывает в SourceInfo.bIsStopping значение false
2046 Иначе
2049   Записывает в SourceInfo.VolumeFadeStart значение SourceInfo.VolumeSourceStart
2050   Записывает в SourceInfo.VolumeFadeNumFrames значение NumFadeFrames
2051   Записывает в SourceInfo.VolumeFadeSlope значение -SourceInfo.VolumeSourceStart / SourceInfo.VolumeFadeNumFrames
2052   Записывает в SourceInfo.VolumeFadeFramePosition значение 0
2055 Вызывает AUDIO_MIXER_DEBUG_LOG(SourceId, TEXT("Is stopping with fade"))
```

<a id="sym-1180440"></a>

## Audio::FMixerSourceManager::Pause

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2059 · function

```
void Audio::FMixerSourceManager::Pause(const int32 SourceId)
```

AST · строки 2059–2074

```
2061 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2062 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2063 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2065 Вызывает AudioMixerThreadCommand([this, SourceId]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.bIsPaused = true; SourceInfo.bIsActive = false; }, AUDIO_MIXER_THREAD_COMMAND_STRING("Pause()"))
```

<a id="sym-1180441"></a>

## Audio::FMixerSourceManager::Pause::__anon42349b1c1d02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2066 · function

```
Audio::FMixerSourceManager::Pause::__anon42349b1c1d02()
```

Лямбда AST · строки 2066–2073

```
2065 Захват лямбды — [this, SourceId]
2067 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2069 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2071 Записывает в SourceInfo.bIsPaused значение true
2072 Записывает в SourceInfo.bIsActive значение false
```

<a id="sym-1180442"></a>

## Audio::FMixerSourceManager::SetPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2076 · function

```
void Audio::FMixerSourceManager::SetPitch(const int32 SourceId,const float Pitch)
```

AST · строки 2076–2088

```
2078 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2079 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2081 Вызывает AudioMixerThreadCommand([this, SourceId, Pitch]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); check(NumOutputFrames > 0); SourceInfos[SourceId].PitchSourceParam.SetValue(Pitch, NumOutputFrames); }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetPitch()"))
```

<a id="sym-1180443"></a>

## Audio::FMixerSourceManager::SetPitch::__anon42349b1c1e02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2082 · function

```
Audio::FMixerSourceManager::SetPitch::__anon42349b1c1e02()
```

Лямбда AST · строки 2082–2087

```
2081 Захват лямбды — [this, SourceId, Pitch]
2083 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2084 Вызывает check(NumOutputFrames > 0)
2086 Вызывает SourceInfos[SourceId].PitchSourceParam.SetValue(Pitch, NumOutputFrames)
```

<a id="sym-1180444"></a>

## Audio::FMixerSourceManager::SetVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2090 · function

```
void Audio::FMixerSourceManager::SetVolume(const int32 SourceId,const float Volume)
```

AST · строки 2090–2115

```
2092 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2093 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2094 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2096 Вызывает AudioMixerThreadCommand([this, SourceId, Volume]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); check(NumOutputFrames > 0); FSourceInfo& SourceInfo = SourceInfos[SourceId]; // Only set the volume if we're not stopping. Stopping sources are setting their volume to 0.0.
			if (!SourceInfo.bIsStopping)
			{
				// If we've not yet set a volume, we need to immediately set the start and destination to be the same value (to avoid an initial fade in) if (SourceInfos[SourceId].VolumeSourceDestination < 0.0f) { SourceInfos[SourceId].VolumeSourceStart = Volume; } SourceInfos[SourceId].VolumeSourceDestination = Volume; } }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetVolume()"))
```

<a id="sym-1180445"></a>

## Audio::FMixerSourceManager::SetVolume::__anon42349b1c1f02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2097 · function

```
Audio::FMixerSourceManager::SetVolume::__anon42349b1c1f02()
```

Лямбда AST · строки 2097–2114

```
2096 Захват лямбды — [this, SourceId, Volume]
2098 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2099 Вызывает check(NumOutputFrames > 0)
2101 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2104 Если (!SourceInfo.bIsStopping)
2107   Если (SourceInfos[SourceId].VolumeSourceDestination < 0.0f)
2109     Записывает в SourceInfos[SourceId].VolumeSourceStart значение Volume
2112   Записывает в SourceInfos[SourceId].VolumeSourceDestination значение Volume
```

<a id="sym-1180446"></a>

## Audio::FMixerSourceManager::SetDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2117 · function

```
void Audio::FMixerSourceManager::SetDistanceAttenuation(const int32 SourceId,const float DistanceAttenuation)
```

AST · строки 2117–2136

```
2119 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2120 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2121 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2123 Вызывает AudioMixerThreadCommand([this, SourceId, DistanceAttenuation]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); check(NumOutputFrames > 0); // If we've not yet set a distance attenuation, we need to immediately set the start and destination to be the same value (to avoid an initial fade in) if (SourceInfos[SourceId].DistanceAttenuationSourceDestination < 0.0f) { SourceInfos[SourceId].DistanceAttenuationSourceStart = DistanceAttenuation; } SourceInfos[SourceId].DistanceAttenuationSourceDestination = DistanceAttenuation; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetDistanceAttenuation()"))
```

<a id="sym-1180447"></a>

## Audio::FMixerSourceManager::SetDistanceAttenuation::__anon42349b1c2002

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2124 · function

```
Audio::FMixerSourceManager::SetDistanceAttenuation::__anon42349b1c2002()
```

Лямбда AST · строки 2124–2135

```
2123 Захват лямбды — [this, SourceId, DistanceAttenuation]
2125 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2126 Вызывает check(NumOutputFrames > 0)
2129 Если (SourceInfos[SourceId].DistanceAttenuationSourceDestination < 0.0f)
2131   Записывает в SourceInfos[SourceId].DistanceAttenuationSourceStart значение DistanceAttenuation
2134 Записывает в SourceInfos[SourceId].DistanceAttenuationSourceDestination значение DistanceAttenuation
```

<a id="sym-1180448"></a>

## Audio::FMixerSourceManager::SetSpatializationParams

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2138 · function

```
void Audio::FMixerSourceManager::SetSpatializationParams(const int32 SourceId,const FSpatializationParams & InParams)
```

AST · строки 2138–2150

```
2140 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2141 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2142 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2144 Вызывает AudioMixerThreadCommand([this, SourceId, InParams]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); SourceInfos[SourceId].SpatParams = InParams; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetSpatializationParams()"))
```

<a id="sym-1180449"></a>

## Audio::FMixerSourceManager::SetSpatializationParams::__anon42349b1c2102

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2145 · function

```
Audio::FMixerSourceManager::SetSpatializationParams::__anon42349b1c2102()
```

Лямбда AST · строки 2145–2149

```
2144 Захват лямбды — [this, SourceId, InParams]
2146 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2148 Записывает в SourceInfos[SourceId].SpatParams значение InParams
```

<a id="sym-1180450"></a>

## Audio::FMixerSourceManager::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2152 · function

```
void Audio::FMixerSourceManager::SetChannelMap(const int32 SourceId,const uint32 NumInputChannels,const Audio::FAlignedFloatBuffer & ChannelMap,const bool bInIs3D,const bool bInIsCenterChannelOnly)
```

AST · строки 2152–2181

```
2154 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2155 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2156 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2158 Вызывает AudioMixerThreadCommand([this, SourceId, NumInputChannels, ChannelMap, bInIs3D, bInIsCenterChannelOnly]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); check(NumOutputFrames > 0); FSourceInfo& SourceInfo = SourceInfos[SourceId]; FMixerSourceSubmixOutputBuffer& SourceSubmixOutput = SourceSubmixOutputBuffers[SourceId]; if (SourceSubmixOutput.GetNumSourceChannels() != NumInputChannels && !SourceInfo.bUseHRTFSpatializer) { // This means that this source has been reinitialized as a different source while this command was in flight, // In which case it is of no use to us. Exit. return; } // Set whether or not this is a 3d channel map and if its center channel only. Used for reseting channel maps on device change. SourceInfo.bIs3D = bInIs3D; SourceInfo.bIsCenterChannelOnly = bInIsCenterChannelOnly; bool bNeedsSpeakerMap = SourceSubmixOutput.SetChannelMap(ChannelMap, bInIsCenterChannelOnly); GameThreadInfo.bNeedsSpeakerMap[SourceId] = bNeedsSpeakerMap; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetChannelMap()"))
```

<a id="sym-1180451"></a>

## Audio::FMixerSourceManager::SetChannelMap::__anon42349b1c2202

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2159 · function

```
Audio::FMixerSourceManager::SetChannelMap::__anon42349b1c2202()
```

Лямбда AST · строки 2159–2180

```
2158 Захват лямбды — [this, SourceId, NumInputChannels, ChannelMap, bInIs3D, bInIsCenterChannelOnly]
2160 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2162 Вызывает check(NumOutputFrames > 0)
2164 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2165 Объявляет — FMixerSourceSubmixOutputBuffer& SourceSubmixOutput = SourceSubmixOutputBuffers[SourceId];
2167 Если (SourceSubmixOutput.GetNumSourceChannels() != NumInputChannels && !SourceInfo.bUseHRTFSpatializer)
2171   Завершает вызов без значения
2175 Записывает в SourceInfo.bIs3D значение bInIs3D
2176 Записывает в SourceInfo.bIsCenterChannelOnly значение bInIsCenterChannelOnly
2178 Объявляет — bool bNeedsSpeakerMap = SourceSubmixOutput.SetChannelMap(ChannelMap, bInIsCenterChannelOnly);
2179 Записывает в GameThreadInfo.bNeedsSpeakerMap[SourceId] значение bNeedsSpeakerMap
```

<a id="sym-1180452"></a>

## Audio::FMixerSourceManager::SetLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2183 · function

```
void Audio::FMixerSourceManager::SetLPFFrequency(const int32 SourceId,const float InLPFFrequency)
```

AST · строки 2183–2201

```
2185 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2186 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2187 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2189 Вызывает AudioMixerThreadCommand([this, SourceId, InLPFFrequency]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; // LowPassFreq is cached off as the version set by this setter as well as that internal to the LPF. // There is a second cutoff frequency cached in SourceInfo.LowpassModulation updated per buffer callback. // On callback, the client version may be overridden with the modulation LPF value depending on which is more aggressive. SourceInfo.LowPassFreq = InLPFFrequency; SourceInfo.LowPassFilter.StartFrequencyInterpolation(InLPFFrequency, NumOutputFrames); }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetLPFFrequency()"))
```

<a id="sym-1180453"></a>

## Audio::FMixerSourceManager::SetLPFFrequency::__anon42349b1c2302

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2190 · function

```
Audio::FMixerSourceManager::SetLPFFrequency::__anon42349b1c2302()
```

Лямбда AST · строки 2190–2200

```
2189 Захват лямбды — [this, SourceId, InLPFFrequency]
2191 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2193 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2198 Записывает в SourceInfo.LowPassFreq значение InLPFFrequency
2199 Вызывает SourceInfo.LowPassFilter.StartFrequencyInterpolation(InLPFFrequency, NumOutputFrames)
```

<a id="sym-1180454"></a>

## Audio::FMixerSourceManager::SetHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2203 · function

```
void Audio::FMixerSourceManager::SetHPFFrequency(const int32 SourceId,const float InHPFFrequency)
```

AST · строки 2203–2220

```
2205 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2206 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2207 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2209 Вызывает AudioMixerThreadCommand([this, SourceId, InHPFFrequency]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; // HighPassFreq is cached off as the version set by this setter as well as that internal to the HPF. // There is a second cutoff frequency cached in SourceInfo.HighpassModulation updated per buffer callback. // On callback, the client version may be overridden with the modulation HPF value depending on which is more aggressive. SourceInfo.HighPassFreq = InHPFFrequency; SourceInfo.HighPassFilter.StartFrequencyInterpolation(InHPFFrequency, NumOutputFrames); }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetHPFFrequency()"))
```

<a id="sym-1180455"></a>

## Audio::FMixerSourceManager::SetHPFFrequency::__anon42349b1c2402

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2210 · function

```
Audio::FMixerSourceManager::SetHPFFrequency::__anon42349b1c2402()
```

Лямбда AST · строки 2210–2219

```
2209 Захват лямбды — [this, SourceId, InHPFFrequency]
2211 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2212 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2217 Записывает в SourceInfo.HighPassFreq значение InHPFFrequency
2218 Вызывает SourceInfo.HighPassFilter.StartFrequencyInterpolation(InHPFFrequency, NumOutputFrames)
```

<a id="sym-1180456"></a>

## Audio::FMixerSourceManager::SetModLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2222 · function

```
void Audio::FMixerSourceManager::SetModLPFFrequency(const int32 SourceId,const float InLPFFrequency)
```

AST · строки 2222–2236

```
2224 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2225 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2226 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2228 Вызывает AudioMixerThreadCommand([this, SourceId, InLPFFrequency]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.LowpassModulationBase = InLPFFrequency; SourceInfo.bModFiltersUpdated = true; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetModLPFFrequency()"))
```

<a id="sym-1180457"></a>

## Audio::FMixerSourceManager::SetModLPFFrequency::__anon42349b1c2502

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2229 · function

```
Audio::FMixerSourceManager::SetModLPFFrequency::__anon42349b1c2502()
```

Лямбда AST · строки 2229–2235

```
2228 Захват лямбды — [this, SourceId, InLPFFrequency]
2230 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2232 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2233 Записывает в SourceInfo.LowpassModulationBase значение InLPFFrequency
2234 Записывает в SourceInfo.bModFiltersUpdated значение true
```

<a id="sym-1180458"></a>

## Audio::FMixerSourceManager::SetModHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2238 · function

```
void Audio::FMixerSourceManager::SetModHPFFrequency(const int32 SourceId,const float InHPFFrequency)
```

AST · строки 2238–2252

```
2240 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2241 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2242 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2244 Вызывает AudioMixerThreadCommand([this, SourceId, InHPFFrequency]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.HighpassModulationBase = InHPFFrequency; SourceInfo.bModFiltersUpdated = true; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetModHPFFrequency()"))
```

<a id="sym-1180459"></a>

## Audio::FMixerSourceManager::SetModHPFFrequency::__anon42349b1c2602

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2245 · function

```
Audio::FMixerSourceManager::SetModHPFFrequency::__anon42349b1c2602()
```

Лямбда AST · строки 2245–2251

```
2244 Захват лямбды — [this, SourceId, InHPFFrequency]
2246 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2248 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2249 Записывает в SourceInfo.HighpassModulationBase значение InHPFFrequency
2250 Записывает в SourceInfo.bModFiltersUpdated значение true
```

<a id="sym-1180460"></a>

## Audio::FMixerSourceManager::SetModulationRouting

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2254 · function

```
void Audio::FMixerSourceManager::SetModulationRouting(const int32 SourceId,FSoundModulationDefaultSettings & ModulationSettings)
```

AST · строки 2254–2292

```
2256 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2258 Объявляет — FModulationDestination VolumeMod;
2259 Вызывает VolumeMod.Init(MixerDevice->DeviceID, FName("Volume"), false /* bInIsBuffered */, true /* bInValueLinear */)
2260 Вызывает VolumeMod.SetModulators(ModulationSettings.VolumeModulationDestination.Modulators)
2262 Объявляет — FModulationDestination PitchMod;
2263 Вызывает PitchMod.Init(MixerDevice->DeviceID, FName("Pitch"), false /* bInIsBuffered */)
2264 Вызывает PitchMod.SetModulators(ModulationSettings.PitchModulationDestination.Modulators)
2266 Объявляет — FModulationDestination HighpassMod;
2267 Вызывает HighpassMod.Init(MixerDevice->DeviceID, FName("HPFCutoffFrequency"), false /* bInIsBuffered */)
2268 Вызывает HighpassMod.SetModulators(ModulationSettings.HighpassModulationDestination.Modulators)
2270 Объявляет — FModulationDestination LowpassMod;
2271 Вызывает LowpassMod.Init(MixerDevice->DeviceID, FName("LPFCutoffFrequency"), false /* bInIsBuffered */)
2272 Вызывает LowpassMod.SetModulators(ModulationSettings.LowpassModulationDestination.Modulators)
2275 Вызывает AudioMixerThreadCommand([ this, SourceId, VolumeModulation = MoveTemp(VolumeMod), HighpassModulation = MoveTemp(HighpassMod), LowpassModulation = MoveTemp(LowpassMod), PitchModulation = MoveTemp(PitchMod) ]() mutable { FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.VolumeModulation = MoveTemp(VolumeModulation); SourceInfo.PitchModulation = MoveTemp(PitchModulation); SourceInfo.LowpassModulation = MoveTemp(LowpassModulation); SourceInfo.HighpassModulation = MoveTemp(HighpassModulation); }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetModulationRouting()") )
```

<a id="sym-1180461"></a>

## Audio::FMixerSourceManager::SetModulationRouting::__anon42349b1c2702

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2283 · function

```
Audio::FMixerSourceManager::SetModulationRouting::__anon42349b1c2702()
```

Лямбда AST · строки 2283–2290

```
2275 Захват лямбды — [ this, SourceId, VolumeModulation = MoveTemp(VolumeMod), HighpassModulation = MoveTemp(HighpassMod), LowpassModulation = MoveTemp(LowpassMod), PitchModulation = MoveTemp(PitchMod) ]
2284 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2286 Записывает в SourceInfo.VolumeModulation значение MoveTemp(VolumeModulation)
2287 Записывает в SourceInfo.PitchModulation значение MoveTemp(PitchModulation)
2288 Записывает в SourceInfo.LowpassModulation значение MoveTemp(LowpassModulation)
2289 Записывает в SourceInfo.HighpassModulation значение MoveTemp(HighpassModulation)
```

<a id="sym-1180462"></a>

## Audio::FMixerSourceManager::SetSourceBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2294 · function

```
void Audio::FMixerSourceManager::SetSourceBufferListener(const int32 SourceId,FSharedISourceBufferListenerPtr & InSourceBufferListener,bool InShouldSourceBufferListenerZeroBuffer)
```

AST · строки 2294–2308

```
2296 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2297 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2298 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2300 Вызывает AudioMixerThreadCommand([this, SourceId, InSourceBufferListener, InShouldSourceBufferListenerZeroBuffer]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.SourceBufferListener = InSourceBufferListener; SourceInfo.bShouldSourceBufferListenerZeroBuffer = InShouldSourceBufferListenerZeroBuffer; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetSourceBufferListener()"))
```

<a id="sym-1180463"></a>

## Audio::FMixerSourceManager::SetSourceBufferListener::__anon42349b1c2802

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2301 · function

```
Audio::FMixerSourceManager::SetSourceBufferListener::__anon42349b1c2802()
```

Лямбда AST · строки 2301–2307

```
2300 Захват лямбды — [this, SourceId, InSourceBufferListener, InShouldSourceBufferListenerZeroBuffer]
2302 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2304 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2305 Записывает в SourceInfo.SourceBufferListener значение InSourceBufferListener
2306 Записывает в SourceInfo.bShouldSourceBufferListenerZeroBuffer значение InShouldSourceBufferListenerZeroBuffer
```

<a id="sym-1180464"></a>

## Audio::FMixerSourceManager::SetModVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2310 · function

```
void Audio::FMixerSourceManager::SetModVolume(const int32 SourceId,const float InModVolume)
```

AST · строки 2310–2323

```
2312 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2313 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2314 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2316 Вызывает AudioMixerThreadCommand([this, SourceId, InModVolume]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.VolumeModulationBase = InModVolume; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetModVolume()"))
```

<a id="sym-1180465"></a>

## Audio::FMixerSourceManager::SetModVolume::__anon42349b1c2902

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2317 · function

```
Audio::FMixerSourceManager::SetModVolume::__anon42349b1c2902()
```

Лямбда AST · строки 2317–2322

```
2316 Захват лямбды — [this, SourceId, InModVolume]
2318 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2320 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2321 Записывает в SourceInfo.VolumeModulationBase значение InModVolume
```

<a id="sym-1180466"></a>

## Audio::FMixerSourceManager::SetModPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2325 · function

```
void Audio::FMixerSourceManager::SetModPitch(const int32 SourceId,const float InModPitch)
```

AST · строки 2325–2338

```
2327 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2328 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2329 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2331 Вызывает AudioMixerThreadCommand([this, SourceId, InModPitch]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.PitchModulationBase = InModPitch; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetModPitch()"))
```

<a id="sym-1180467"></a>

## Audio::FMixerSourceManager::SetModPitch::__anon42349b1c2a02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2332 · function

```
Audio::FMixerSourceManager::SetModPitch::__anon42349b1c2a02()
```

Лямбда AST · строки 2332–2337

```
2331 Захват лямбды — [this, SourceId, InModPitch]
2333 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2335 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2336 Записывает в SourceInfo.PitchModulationBase значение InModPitch
```

<a id="sym-1180468"></a>

## Audio::FMixerSourceManager::SetSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2340 · function

```
void Audio::FMixerSourceManager::SetSubmixSendInfo(const int32 SourceId,const FMixerSourceSubmixSend & InSubmixSend)
```

AST · строки 2340–2443

```
2342 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2343 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2344 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2346 Вызывает AudioMixerThreadCommand([this, SourceId, InSubmixSend]() { FSourceInfo& SourceInfo = SourceInfos[SourceId]; FMixerSubmixPtr InSubmixPtr = InSubmixSend.Submix.Pin(); if (InSubmixPtr.IsValid()) { // Determine whether submix send is new and whether any sends have // a pre-distance-attenuation send. bool bIsNew = true; SourceInfo.bHasPreDistanceAttenuationSend = InSubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation; for (FMixerSourceSubmixSend& SubmixSend : SourceInfo.SubmixSends) { FMixerSubmixPtr SubmixPtr = SubmixSend.Submix.Pin(); if (SubmixPtr.IsValid()) { if (SubmixPtr->GetId() == InSubmixPtr->GetId()) { // Update existing submix send if it already exists SubmixSend.SendLevel = InSubmixSend.SendLevel; SubmixSend.SubmixSendStage = InSubmixSend.SubmixSendStage; const bool bWasFilteringEnabled = SubmixSend.Filter.IsFiltering(); SubmixSend.Filter.bEnableLPF = InSubmixSend.Filter.bEnableLPF; SubmixSend.Filter.bEnableHPF = InSubmixSend.Filter.bEnableHPF; if (SubmixSend.Filter.IsFiltering()) { if (!bWasFilteringEnabled) { const int32 NumDeviceChannels = FMath::Max(MixerDevice->GetNumDeviceChannels(), 1); SubmixSend.Lpf.Init(MixerDevice->SampleRate, NumDeviceChannels); SubmixSend.Hpf.Init(MixerDevice->SampleRate, NumDeviceChannels); } if (SubmixSend.Filter.bEnableLPF) { SubmixSend.Filter.LpfCutoff = InSubmixSend.Filter.LpfCutoff; SubmixSend.Lpf.StartFrequencyInterpolation(SubmixSend.Filter.LpfCutoff, 1); } if (SubmixSend.Filter.bEnableHPF) { SubmixSend.Filter.HpfCutoff = InSubmixSend.Filter.HpfCutoff; SubmixSend.Hpf.StartFrequencyInterpolation(SubmixSend.Filter.HpfCutoff, 1); } } bIsNew = false; if (SourceInfo.bHasPreDistanceAttenuationSend) { break; } } if (SubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation) { SourceInfo.bHasPreDistanceAttenuationSend = true; } } } if (bIsNew) { FMixerSourceSubmixSend NewSend = InSubmixSend; NewSend.SubmixId = InSubmixPtr->GetId(); if (NewSend.Filter.IsFiltering()) { const int32 NumDeviceChannels = FMath::Max(MixerDevice->GetNumDeviceChannels(), 1); NewSend.Lpf.Init(MixerDevice->SampleRate, NumDeviceChannels); NewSend.Hpf.Init(MixerDevice->SampleRate, NumDeviceChannels); // Snap coefficients to the initial cutoffs immediately. bIsFirstFrequencyChange (reset by // Init) forces CurrInterpLength=0 in StartFrequencyInterpolation, so coefficients land on // the target without interpolation rather than ramping from the default. if (NewSend.Filter.bEnableLPF) { NewSend.Lpf.StartFrequencyInterpolation(NewSend.Filter.LpfCutoff, 1); } if (NewSend.Filter.bEnableHPF) { NewSend.Hpf.StartFrequencyInterpolation(NewSend.Filter.HpfCutoff, 1); } } SourceInfo.SubmixSends.Add(MoveTemp(NewSend)); } // If we don't have a pre-distance attenuation send, lets zero out the buffer so the output buffer stops doing math with it. if (!SourceInfo.bHasPreDistanceAttenuationSend) { SourceSubmixOutputBuffers[SourceId].SetPreAttenuationSourceBuffer(nullptr); } InSubmixPtr->AddOrSetSourceById(SourceId, InSubmixSend.SendLevel, InSubmixSend.SubmixSendStage); } }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetSubmixSendInfo()"))
```

<a id="sym-1180469"></a>

## Audio::FMixerSourceManager::SetSubmixSendInfo::__anon42349b1c2b02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2347 · function

```
Audio::FMixerSourceManager::SetSubmixSendInfo::__anon42349b1c2b02()
```

Лямбда AST · строки 2347–2442

```
2346 Захват лямбды — [this, SourceId, InSubmixSend]
2348 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2350 Объявляет — FMixerSubmixPtr InSubmixPtr = InSubmixSend.Submix.Pin();
2351 Если (InSubmixPtr.IsValid())
2355   Объявляет — bool bIsNew = true;
2356   Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение InSubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation
2358   Перебор — for (FMixerSourceSubmixSend& SubmixSend : SourceInfo.SubmixSends)
2360     Объявляет — FMixerSubmixPtr SubmixPtr = SubmixSend.Submix.Pin();
2362     Если (SubmixPtr.IsValid())
2364       Если (SubmixPtr->GetId() == InSubmixPtr->GetId())
2367         Записывает в SubmixSend.SendLevel значение InSubmixSend.SendLevel
2368         Записывает в SubmixSend.SubmixSendStage значение InSubmixSend.SubmixSendStage
2369         Объявляет — const bool bWasFilteringEnabled = SubmixSend.Filter.IsFiltering();
2370         Записывает в SubmixSend.Filter.bEnableLPF значение InSubmixSend.Filter.bEnableLPF
2371         Записывает в SubmixSend.Filter.bEnableHPF значение InSubmixSend.Filter.bEnableHPF
2372         Если (SubmixSend.Filter.IsFiltering())
2374           Если (!bWasFilteringEnabled)
2376             Объявляет — const int32 NumDeviceChannels = FMath::Max(MixerDevice->GetNumDeviceChannels(), 1);
2377             Вызывает SubmixSend.Lpf.Init(MixerDevice->SampleRate, NumDeviceChannels)
2378             Вызывает SubmixSend.Hpf.Init(MixerDevice->SampleRate, NumDeviceChannels)
2381           Если (SubmixSend.Filter.bEnableLPF)
2383             Записывает в SubmixSend.Filter.LpfCutoff значение InSubmixSend.Filter.LpfCutoff
2384             Вызывает SubmixSend.Lpf.StartFrequencyInterpolation(SubmixSend.Filter.LpfCutoff, 1)
2387           Если (SubmixSend.Filter.bEnableHPF)
2389             Записывает в SubmixSend.Filter.HpfCutoff значение InSubmixSend.Filter.HpfCutoff
2390             Вызывает SubmixSend.Hpf.StartFrequencyInterpolation(SubmixSend.Filter.HpfCutoff, 1)
2394         Записывает в bIsNew значение false
2395         Если (SourceInfo.bHasPreDistanceAttenuationSend)
2397           Выходит из ближайшего цикла или switch — break;
2401       Если (SubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation)
2403         Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение true
2408   Если (bIsNew)
2410     Объявляет — FMixerSourceSubmixSend NewSend = InSubmixSend;
2411     Записывает в NewSend.SubmixId значение InSubmixPtr->GetId()
2412     Если (NewSend.Filter.IsFiltering())
2414       Объявляет — const int32 NumDeviceChannels = FMath::Max(MixerDevice->GetNumDeviceChannels(), 1);
2415       Вызывает NewSend.Lpf.Init(MixerDevice->SampleRate, NumDeviceChannels)
2416       Вызывает NewSend.Hpf.Init(MixerDevice->SampleRate, NumDeviceChannels)
2420       Если (NewSend.Filter.bEnableLPF)
2422         Вызывает NewSend.Lpf.StartFrequencyInterpolation(NewSend.Filter.LpfCutoff, 1)
2425       Если (NewSend.Filter.bEnableHPF)
2427         Вызывает NewSend.Hpf.StartFrequencyInterpolation(NewSend.Filter.HpfCutoff, 1)
2431     Вызывает SourceInfo.SubmixSends.Add(MoveTemp(NewSend))
2435   Если (!SourceInfo.bHasPreDistanceAttenuationSend)
2437     Вызывает SourceSubmixOutputBuffers[SourceId].SetPreAttenuationSourceBuffer(nullptr)
2440   Вызывает InSubmixPtr->AddOrSetSourceById(SourceId, InSubmixSend.SendLevel, InSubmixSend.SubmixSendStage)
```

<a id="sym-1180470"></a>

## Audio::FMixerSourceManager::ClearSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2445 · function

```
void Audio::FMixerSourceManager::ClearSubmixSendInfo(const int32 SourceId,const FMixerSourceSubmixSend & InSubmixSend)
```

AST · строки 2445–2491

```
2447 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2448 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2449 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2451 Вызывает AudioMixerThreadCommand([this, SourceId, InSubmixSend]() { FSourceInfo& SourceInfo = SourceInfos[SourceId]; FMixerSubmixPtr InSubmixPtr = InSubmixSend.Submix.Pin(); if (InSubmixPtr.IsValid()) { for (int32 i = SourceInfo.SubmixSends.Num() - 1; i >= 0; --i) { if (SourceInfo.SubmixSends[i].Submix == InSubmixSend.Submix) { SourceInfo.SubmixSends.RemoveAtSwap(i, EAllowShrinking::No); } } // Update the has predist attenuation send state SourceInfo.bHasPreDistanceAttenuationSend = false; for (FMixerSourceSubmixSend& SubmixSend : SourceInfo.SubmixSends) { FMixerSubmixPtr SubmixPtr = SubmixSend.Submix.Pin(); if (SubmixPtr.IsValid()) { if (SubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation) { SourceInfo.bHasPreDistanceAttenuationSend = true; break; } } } // If we don't have a pre-distance attenuation send, lets zero out the buffer so the output buffer stops doing math with it. if (!SourceInfo.bHasPreDistanceAttenuationSend) { SourceSubmixOutputBuffers[SourceId].SetPreAttenuationSourceBuffer(nullptr); } // Now remove the source voice from the submix send list InSubmixPtr->RemoveSourceById(SourceId); } }, AUDIO_MIXER_THREAD_COMMAND_STRING("ClearSubmixSendInfo()"))
```

<a id="sym-1180471"></a>

## Audio::FMixerSourceManager::ClearSubmixSendInfo::__anon42349b1c2c02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2452 · function

```
Audio::FMixerSourceManager::ClearSubmixSendInfo::__anon42349b1c2c02()
```

Лямбда AST · строки 2452–2490

```
2451 Захват лямбды — [this, SourceId, InSubmixSend]
2453 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2455 Объявляет — FMixerSubmixPtr InSubmixPtr = InSubmixSend.Submix.Pin();
2456 Если (InSubmixPtr.IsValid())
2458   Цикл — for (int32 i = SourceInfo.SubmixSends.Num() - 1; i >= 0; --i)
2460     Если (SourceInfo.SubmixSends[i].Submix == InSubmixSend.Submix)
2462       Вызывает SourceInfo.SubmixSends.RemoveAtSwap(i, EAllowShrinking::No)
2467   Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение false
2468   Перебор — for (FMixerSourceSubmixSend& SubmixSend : SourceInfo.SubmixSends)
2470     Объявляет — FMixerSubmixPtr SubmixPtr = SubmixSend.Submix.Pin();
2471     Если (SubmixPtr.IsValid())
2473       Если (SubmixSend.SubmixSendStage == EMixerSourceSubmixSendStage::PreDistanceAttenuation)
2475         Записывает в SourceInfo.bHasPreDistanceAttenuationSend значение true
2476         Выходит из ближайшего цикла или switch — break;
2482   Если (!SourceInfo.bHasPreDistanceAttenuationSend)
2484     Вызывает SourceSubmixOutputBuffers[SourceId].SetPreAttenuationSourceBuffer(nullptr)
2488   Вызывает InSubmixPtr->RemoveSourceById(SourceId)
```

<a id="sym-1180472"></a>

## Audio::FMixerSourceManager::SetBusSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2493 · function

```
void Audio::FMixerSourceManager::SetBusSendInfo(const int32 SourceId,EBusSendType InAudioBusSendType,uint32 AudioBusId,float BusSendLevel,const FString & InBusName,const FSendFilterSettings & InFilter)
```

AST · строки 2493–2550

```
2495 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2496 Вызывает AUDIO_MIXER_CHECK(GameThreadInfo.bIsBusy[SourceId])
2497 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2499 Вызывает AudioMixerThreadCommand([this, SourceId, InAudioBusSendType, AudioBusId, BusSendLevel, InBusName, InFilter]() { FSourceInfo& SourceInfo = SourceInfos[SourceId]; // Create mapping of source id to bus send level FAudioBusSend BusSend; BusSend.SourceId = SourceId; BusSend.WaveInstancePlayOrder = SourceInfo.PlayOrder; BusSend.SendLevel = BusSendLevel; // Retrieve the bus we want to send audio to. A newly created bus won't output audio, but
			// we register the send anyway in the event that this bus does play, we'll know to send this // source's audio to it.
			bool bAlreadyExisted = false;
			TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(AudioBusId, SourceInfo.NumInputChannels, true, &bAlreadyExisted);

			BusSend.Filter = InFilter;
			if (InFilter.IsFiltering())
			{
				const int32 NumSourceChannels = FMath::Max(SourceInfo.NumInputChannels, 1);
				BusSend.Lpf.Init(MixerDevice->SampleRate, NumSourceChannels);
				BusSend.Hpf.Init(MixerDevice->SampleRate, NumSourceChannels);
			}

			AudioBusPtr->AddSend(InAudioBusSendType, BusSend);

#if UE_AUDIO_PROFILERTRACE_ENABLED
			if (!bAlreadyExisted)
			{
				AudioBusPtr->BusName = InBusName;
				TraceAudioBusStartMessage(MixerDevice->DeviceID, AudioBusId, InBusName, SourceInfo.NumInputChannels);
			}
#endif // UE_AUDIO_PROFILERTRACE_ENABLED

			// Check to see if we need to create new bus data. If we are not playing a bus with this id, then we
			// need to create a slot for it such that when a bus does play, it'll start rendering audio from this source bool bExisted = false; for (uint32 BusId : SourceInfo.AudioBusSends[(int32)InAudioBusSendType]) { if (BusId == AudioBusId) { bExisted = true; break; } } if (!bExisted) { SourceInfo.AudioBusSends[(int32)InAudioBusSendType].Add(AudioBusId); } }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetBusSendInfo()"))
```

<a id="sym-1180473"></a>

## Audio::FMixerSourceManager::SetBusSendInfo::__anon42349b1c2d02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2500 · function

```
Audio::FMixerSourceManager::SetBusSendInfo::__anon42349b1c2d02()
```

Лямбда AST · строки 2500–2549

```
2499 Захват лямбды — [this, SourceId, InAudioBusSendType, AudioBusId, BusSendLevel, InBusName, InFilter]
2501 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2504 Объявляет — FAudioBusSend BusSend;
2505 Записывает в BusSend.SourceId значение SourceId
2506 Записывает в BusSend.WaveInstancePlayOrder значение SourceInfo.PlayOrder
2507 Записывает в BusSend.SendLevel значение BusSendLevel
2512 Объявляет — bool bAlreadyExisted = false;
2513 Объявляет — TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(AudioBusId, SourceInfo.NumInputChannels, true, &bAlreadyExisted);
2515 Записывает в BusSend.Filter значение InFilter
2516 Если (InFilter.IsFiltering())
2518   Объявляет — const int32 NumSourceChannels = FMath::Max(SourceInfo.NumInputChannels, 1);
2519   Вызывает BusSend.Lpf.Init(MixerDevice->SampleRate, NumSourceChannels)
2520   Вызывает BusSend.Hpf.Init(MixerDevice->SampleRate, NumSourceChannels)
2523 Вызывает AudioBusPtr->AddSend(InAudioBusSendType, BusSend)
2525 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2526   Если (!bAlreadyExisted)
2528     Записывает в AudioBusPtr->BusName значение InBusName
2529     Вызывает TraceAudioBusStartMessage(MixerDevice->DeviceID, AudioBusId, InBusName, SourceInfo.NumInputChannels)
2535 Объявляет — bool bExisted = false;
2536 Перебор — for (uint32 BusId : SourceInfo.AudioBusSends[(int32)InAudioBusSendType])
2538   Если (BusId == AudioBusId)
2540     Записывает в bExisted значение true
2541     Выходит из ближайшего цикла или switch — break;
2545 Если (!bExisted)
2547   Вызывает SourceInfo.AudioBusSends[(int32)InAudioBusSendType].Add(AudioBusId)
```

<a id="sym-1180474"></a>

## Audio::FMixerSourceManager::SetListenerTransforms

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2552 · function

```
void Audio::FMixerSourceManager::SetListenerTransforms(const TArray<FTransform> & InListenerTransforms)
```

AST · строки 2552–2558

```
2554 Вызывает AudioMixerThreadCommand([this, InListenerTransforms]() { ListenerTransforms = InListenerTransforms; }, AUDIO_MIXER_THREAD_COMMAND_STRING("SetListenerTransforms()"))
```

<a id="sym-1180475"></a>

## Audio::FMixerSourceManager::SetListenerTransforms::__anon42349b1c2e02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2555 · function

```
Audio::FMixerSourceManager::SetListenerTransforms::__anon42349b1c2e02()
```

Лямбда AST · строки 2555–2557

```
2554 Захват лямбды — [this, InListenerTransforms]
2556 Записывает в ListenerTransforms значение InListenerTransforms
```

<a id="sym-1180476"></a>

## Audio::FMixerSourceManager::GetListenerTransforms

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2560 · function

```
const TArray<FTransform> * Audio::FMixerSourceManager::GetListenerTransforms() const
```

AST · строки 2560–2564

```
2562 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
2563 Возвращает &ListenerTransforms
```

<a id="sym-1180477"></a>

## Audio::FMixerSourceManager::GetNumFramesPlayed

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2566 · function

```
int64 Audio::FMixerSourceManager::GetNumFramesPlayed(const int32 SourceId) const
```

AST · строки 2566–2570

```
2568 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2569 Возвращает SourceInfos[SourceId].NumFramesPlayed
```

<a id="sym-1180478"></a>

## Audio::FMixerSourceManager::GetEnvelopeValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2572 · function

```
float Audio::FMixerSourceManager::GetEnvelopeValue(const int32 SourceId) const
```

AST · строки 2572–2576

```
2574 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2575 Возвращает SourceInfos[SourceId].SourceEnvelopeValue
```

<a id="sym-1180479"></a>

## Audio::FMixerSourceManager::GetVolumeModulationValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2578 · function

```
float Audio::FMixerSourceManager::GetVolumeModulationValue(const int32 SourceId) const
```

AST · строки 2578–2583

```
2580 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2581 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2582 Возвращает GameThreadInfo.ModulationVolume[SourceId]
```

<a id="sym-1180480"></a>

## Audio::FMixerSourceManager::GetCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2586 · function

```
double Audio::FMixerSourceManager::GetCPUCoreUtilization(const int32 SourceId) const
```

AST · строки 2586–2591

```
2588 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2589 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2590 Возвращает GameThreadInfo.CPUCoreUtilization[SourceId]
```

<a id="sym-1180481"></a>

## Audio::FMixerSourceManager::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2594 · function

```
float Audio::FMixerSourceManager::GetRelativeRenderCost(const int32 SourceId) const
```

AST · строки 2594–2598

```
2596 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2597 Возвращает GameThreadInfo.RelativeRenderCost[SourceId]
```

<a id="sym-1180482"></a>

## Audio::FMixerSourceManager::IsUsingHRTFSpatializer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2600 · function

```
bool Audio::FMixerSourceManager::IsUsingHRTFSpatializer(const int32 SourceId) const
```

AST · строки 2600–2605

```
2602 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2603 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2604 Возвращает GameThreadInfo.bIsUsingHRTFSpatializer[SourceId]
```

<a id="sym-1180483"></a>

## Audio::FMixerSourceManager::NeedsSpeakerMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2607 · function

```
bool Audio::FMixerSourceManager::NeedsSpeakerMap(const int32 SourceId) const
```

AST · строки 2607–2612

```
2609 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
2610 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
2611 Возвращает GameThreadInfo.bNeedsSpeakerMap[SourceId]
```

<a id="sym-1180484"></a>

## Audio::FMixerSourceManager::ComputeSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2614 · function

```
void Audio::FMixerSourceManager::ComputeSourceBuffer(const bool bGenerateBuses,const int32 SourceId)
```

AST · строки 2614–2878

```
2616 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SourceBuffers)
2617 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSourceBuffers)
2619 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
2621 Если (!SourceInfo.bIsBusy || !SourceInfo.bIsPlaying || SourceInfo.bIsPaused || SourceInfo.bIsPausedForQuantization)
2623   Завершает вызов без значения
2626 Объявляет — const bool bIsSourceBus = SourceInfo.AudioBusId != INDEX_NONE;
2627 Если ((bGenerateBuses && !bIsSourceBus) || (!bGenerateBuses && bIsSourceBus))
2629   Завершает вызов без значения
2633 Объявляет — const int32 NumSamples = NumOutputFrames * SourceInfo.NumInputChannels;
2635 Вызывает UE_CLOGF(Audio::MatchesLogFilter(*SourceInfo.GetDebugName()), LogAudioTiming, Verbose, "ComputeSourceBuffer Name=%ls, NumOutputFrames=%d, FramesPlayed=%lld, CurrentFrameIndex=%d ", *SourceInfo.GetDebugName(), NumOutputFrames, SourceInfo.NumFramesPlayed, SourceInfo.CurrentFrameIndex)
2640 Вызывает SourceInfo.PreDistanceAttenuationBuffer.Reset()
2641 Вызывает SourceInfo.PreDistanceAttenuationBuffer.AddZeroed(NumSamples)
2643 Вызывает SourceInfo.SourceEffectScratchBuffer.Reset()
2644 Вызывает SourceInfo.SourceEffectScratchBuffer.AddZeroed(NumSamples)
2646 Вызывает SourceInfo.SourceBuffer.Reset()
2647 Вызывает SourceInfo.SourceBuffer.AddZeroed(NumSamples)
2651 Если (SourceInfo.bIsDone)
2653   Завершает вызов без значения
2656 Объявляет — float* PreDistanceAttenBufferPtr = SourceInfo.PreDistanceAttenuationBuffer.GetData();
2660 Если (bIsSourceBus)
2663   Объявляет — const TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(SourceInfo.AudioBusId);
2664   Если (AudioBusPtr.IsValid())
2666     Объявляет — int32 NumFramesPlayed = NumOutputFrames;
2667     Если (SourceInfo.SourceBusDurationFrames != INDEX_NONE)
2670       Если ((SourceInfo.NumFramesPlayed + NumOutputFrames) >= SourceInfo.SourceBusDurationFrames)
2672         Записывает в NumFramesPlayed значение SourceInfo.SourceBusDurationFrames - SourceInfo.NumFramesPlayed
2673         Записывает в SourceInfo.bIsLastBuffer значение true
2677     Обновляет SourceInfo.NumFramesPlayed операцией += с NumFramesPlayed
2680     Объявляет — int32 NumAudioBusChannels = AudioBusPtr->GetNumChannels();
2681     Если (NumAudioBusChannels != SourceInfo.NumInputChannels)
2683       Объявляет — Audio::FAlignedFloatBuffer ChannelMap;
2684       Вызывает MixerDevice->Get2DChannelMap(SourceInfo.bIsVorbis, AudioBusPtr->GetNumChannels(), SourceInfo.NumInputChannels, SourceInfo.bIsCenterChannelOnly, ChannelMap)
2685       Вызывает AudioBusPtr->CopyCurrentBuffer(ChannelMap, SourceInfo.NumInputChannels, SourceInfo.PreDistanceAttenuationBuffer, NumFramesPlayed)
2687     Иначе
2689       Вызывает AudioBusPtr->CopyCurrentBuffer(SourceInfo.NumInputChannels, SourceInfo.PreDistanceAttenuationBuffer, NumFramesPlayed)
2693 Иначе
2701   Объявляет — const bool bModActive = MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid();
2702   Если (bModActive)
2704     Вызывает SourceInfo.PitchModulation.ProcessControl(SourceInfo.PitchModulationBase)
2707   Объявляет — const float TargetPitch = SourceInfo.PitchSourceParam.GetTarget();
2709   Объявляет — const float ModPitch = bModActive ? Audio::GetFrequencyMultiplier(SourceInfo.PitchModulation.GetValue()) : 1.0f;
2712   Объявляет — const float FinalPitch = FMath::Clamp(TargetPitch * ModPitch, MinModulationPitchRangeFreqCVar, MaxModulationPitchRangeFreqCVar);
2713   Вызывает SourceInfo.PitchSourceParam.SetValue(FinalPitch, NumOutputFrames)
2715   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2716     Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
2717     Если (bChannelEnabled)
2719       Операция — UE_TRACE_LOG(Audio, SoundPitch, AudioMixerChannel) << SoundPitch.DeviceId(MixerDevice->DeviceID) << SoundPitch.Timestamp(FPlatformTime::Cycles64()) << SoundPitch.PlayOrder(SourceInfo.PlayOrder) << SoundPitch.ActiveSoundPlayOrder(SourceInfo.ActiveSoundPlayOrder) << SoundPitch.Pitch(FinalPitch)
2728   Объявляет — const bool bIsGeneratorSource = SourceId >= NumLegacySources;
2729   Если (bIsGeneratorSource)
2731     Записывает в SourceInfo.bHasStarted значение true
2733     Объявляет — const int32 GeneratorSourceIndex = SourceId - NumLegacySources;
2734     Объявляет — const ISoundGeneratorPtr& SourceGenerator = GeneratorSourceState[GeneratorSourceIndex].Generator;
2735     Вызывает check(SourceGenerator.IsValid())
2737     Объявляет — TArrayView<float> WriteBuffer(PreDistanceAttenBufferPtr, NumSamples);
2738     Цикл с условием — while (WriteBuffer.Num() > 0)
2740       Объявляет — const int32 SamplesGenerated = SourceGenerator->OnGenerateAudio(WriteBuffer.GetData(), WriteBuffer.Num());
2741       Записывает в WriteBuffer значение WriteBuffer.RightChop(SamplesGenerated)
2742       Если (SourceGenerator->IsFinished())
2744         Записывает в SourceInfo.bIsLastBuffer значение true
2745         Выходит из ближайшего цикла или switch — break;
2747       Иначе
2747         Если (!ensureMsgf(SamplesGenerated > 0, TEXT("Source generator returned no samples but is not finished!")))
2749           Выходит из ближайшего цикла или switch — break;
2753     Объявляет — const int32 TotalSamplesGenerated = NumSamples - WriteBuffer.Num();
2754     Обновляет SourceInfo.CurrentFrameIndex операцией += с TotalSamplesGenerated / SourceInfo.NumInputChannels
2755     Обновляет SourceInfo.NumFramesPlayed операцией += с TotalSamplesGenerated / SourceInfo.NumInputChannels
2757   Иначе
2759     Объявляет — const bool bIsFirstRun = !SourceInfo.bHasStarted;
2760     Записывает в SourceInfo.bHasStarted значение true
2763     Если (ensure(SourceInfo.MixerSourceBuffer.IsValid() && SourceInfo.NumInputChannels > 0))
2765       Объявляет — int32 FramesToWrite = NumOutputFrames;
2768       Если (SourceInfo.SubCallbackDelayLengthInFrames > 0 && !SourceInfo.bDelayLineSet)
2770         Если (ensure(SourceInfo.SubCallbackDelayLengthInFrames <= FramesToWrite))
2772           Обновляет FramesToWrite операцией -= с SourceInfo.SubCallbackDelayLengthInFrames
2774         Записывает в SourceInfo.bDelayLineSet значение true
2777       Цикл с условием — while (FramesToWrite > 0)
2779         Объявляет — int32 CurrentChunkFrames = SourceInfo.GetCurrentAudioChunkNumFrames();
2780         Если (SourceInfo.CurrentFrameIndex >= CurrentChunkFrames)
2785           Если (SourceInfo.CurrentPCMBuffer.IsValid())
2787             Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
2790               Записывает в GameThreadInfo.CPUCoreUtilization[SourceId] значение SourceInfo.MixerSourceBuffer->GetCPUCoreUtilization()
2792             Записывает в GameThreadInfo.RelativeRenderCost[SourceId] значение SourceInfo.MixerSourceBuffer->GetRelativeRenderCost()
2794             Вызывает SourceInfo.MixerSourceBuffer->OnBufferEnd()
2798           Если (SourceInfo.MixerSourceBuffer->IsEndOfAudio())
2800             Записывает в SourceInfo.bIsLastBuffer значение true
2801             Выходит из ближайшего цикла или switch — break;
2804           Записывает в SourceInfo.CurrentPCMBuffer значение SourceInfo.MixerSourceBuffer->GetNextBuffer()
2805           Записывает в SourceInfo.CurrentFrameIndex значение 0
2806           Записывает в CurrentChunkFrames значение SourceInfo.GetCurrentAudioChunkNumFrames()
2808           Если (!ensure(SourceInfo.CurrentPCMBuffer.IsValid()))
2810             Выходит из ближайшего цикла или switch — break;
2813           Если (CurrentChunkFrames == 0)
2817             Переходит к следующей итерации — continue;
2821         Если (FinalPitch != 1 && !SourceInfo.bResampling)
2823           Записывает в SourceInfo.bResampling значение true
2824           Если (bIsFirstRun)
2827             Вызывает SourceInfo.Resampler.SetFrameRatio(FinalPitch, 0)
2832         Вызывает check(SourceInfo.CurrentPCMBuffer.IsValid())
2833         Объявляет — const int32 DestinationOffset = NumSamples - FramesToWrite * SourceInfo.NumInputChannels;
2834         Объявляет — float* CopyDestination = SourceInfo.PreDistanceAttenuationBuffer.GetData() + DestinationOffset;
2835         Объявляет — const float* CopySource = SourceInfo.CurrentPCMBuffer->GetData() + SourceInfo.CurrentFrameIndex * SourceInfo.NumInputChannels;
2837         Если (SourceInfo.bResampling)
2840           Объявляет — int32 NumFramesConsumed = 0;
2841           Объявляет — int32 NumFramesProduced = 0;
2842           Вызывает SourceInfo.Resampler.SetFrameRatio(FinalPitch, NumOutputFrames)
2843           Вызывает SourceInfo.Resampler.ProcessInterleaved( TConstArrayView<float>{ CopySource, SourceInfo.NumInputChannels* (CurrentChunkFrames - SourceInfo.CurrentFrameIndex) }, TArrayView<float>{ CopyDestination, SourceInfo.NumInputChannels* FramesToWrite }, NumFramesConsumed, NumFramesProduced)
2849           Вызывает check(NumFramesConsumed > 0 || NumFramesProduced > 0)
2850           Обновляет SourceInfo.CurrentFrameIndex операцией += с NumFramesConsumed
2851           Обновляет SourceInfo.NumFramesPlayed операцией += с NumFramesConsumed
2852           Обновляет FramesToWrite операцией -= с NumFramesProduced
2854         Иначе
2857           Объявляет — const int32 FramesToCopy = FMath::Min(FramesToWrite, CurrentChunkFrames - SourceInfo.CurrentFrameIndex);
2858           Объявляет — const int32 SamplesToCopy = FramesToCopy * SourceInfo.NumInputChannels;
2859           Вызывает FMemory::Memcpy(CopyDestination, CopySource, SamplesToCopy * sizeof(float))
2862           Обновляет SourceInfo.CurrentFrameIndex операцией += с FramesToCopy
2863           Обновляет SourceInfo.NumFramesPlayed операцией += с FramesToCopy
2864           Обновляет FramesToWrite операцией -= с FramesToCopy
2871   Вызывает SourceInfo.PitchSourceParam.Reset()
2876   Вызывает SourceInfo.PitchSourceParam.SetValue(TargetPitch, NumOutputFrames)
```

<a id="sym-1180485"></a>

## Audio::FMixerSourceManager::ConnectBusPatches

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2880 · function

```
void Audio::FMixerSourceManager::ConnectBusPatches()
```

AST · строки 2880–2957

```
2882 Цикл с условием — while (TOptional<FPendingAudioBusConnection> PendingAudioBusConnection = PendingAudioBusConnections.Dequeue())
2884   Объявляет — FAudioBusKey& AudioBusKey = PendingAudioBusConnection->AudioBusKey;
2885   Объявляет — int32 NumChannels = PendingAudioBusConnection->NumChannels;
2886   Объявляет — bool bIsAutomatic = PendingAudioBusConnection->bIsAutomatic;
2888   Объявляет — bool bAlreadyExisted = false;
2889   Объявляет — TSharedRef<FMixerAudioBus> AudioBusPtr = FindOrAddAudioBus(AudioBusKey, NumChannels, bIsAutomatic, &bAlreadyExisted);
2890   Если (bAlreadyExisted)
2892     Если (!ensure(AudioBusPtr->GetNumChannels() == NumChannels))
2896       Вызывает UE_LOGF(LogAudioMixer, Error, "Audio bus patch channel count mismatch for bus id %u: bus has %d channels, patch has %d. Refusing connection to avoid distorted audio.", AudioBusKey.ObjectId, AudioBusPtr->GetNumChannels(), NumChannels)
2898       Переходит к следующей итерации — continue;
2900     Вызывает AudioBusPtr->SetAutomatic(bIsAutomatic)
2903   Выбор ветви — switch (PendingAudioBusConnection->PatchVariant.GetIndex())
2905     Ветка FPendingAudioBusConnection::FPatchVariant::IndexOfType<FPatchInput>()
2906       Если (UseRenderScheduler())
2908         Объявляет — const uint32 PlayOrder = PendingAudioBusConnection->WaveInstancePlayOrder;
2909         Если (PlayOrder != INDEX_NONE)
2911           Объявляет — FAudioRenderStepId FirstStep = FAudioRenderStepId::FromWaveInstancePlayOrder(PlayOrder);
2912           Объявляет — FAudioRenderStepId SecondStep = FAudioRenderStepId::FromAudioBusKey(AudioBusKey);
2913           Вызывает AddBusPatchDependency(PlayOrder, FirstStep, SecondStep)
2916       Вызывает AudioBusPtr->AddNewPatchInput(PendingAudioBusConnection->PatchVariant.Get<FPatchInput>())
2918     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2920       Объявляет — const uint32 PlayOrder = ResolvePlayOrder(*PendingAudioBusConnection);
2921       Если (PlayOrder != INDEX_NONE)
2923         Вызывает TraceBusPatchWriterConnectedMessage(MixerDevice->DeviceID, PlayOrder, AudioBusKey.ObjectId)
2924         Вызывает ActiveBusPatchWriters.AddUnique(PlayOrder, AudioBusKey.ObjectId)
2929     Выходит из ближайшего цикла или switch — break;
2930     Ветка FPendingAudioBusConnection::FPatchVariant::IndexOfType<FPatchOutputStrongPtr>()
2931       Если (UseRenderScheduler())
2933         Объявляет — const uint32 PlayOrder = PendingAudioBusConnection->WaveInstancePlayOrder;
2934         Если (PlayOrder != INDEX_NONE)
2936           Объявляет — FAudioRenderStepId FirstStep = FAudioRenderStepId::FromAudioBusKey(AudioBusKey);
2937           Объявляет — FAudioRenderStepId SecondStep = FAudioRenderStepId::FromWaveInstancePlayOrder(PlayOrder);
2938           Вызывает AddBusPatchDependency(PlayOrder, FirstStep, SecondStep)
2941       Вызывает AudioBusPtr->AddNewPatchOutput(PendingAudioBusConnection->PatchVariant.Get<FPatchOutputStrongPtr>())
2943     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2945       Объявляет — const uint32 PlayOrder = ResolvePlayOrder(*PendingAudioBusConnection);
2946       Если (PlayOrder != INDEX_NONE)
2948         Вызывает TraceBusPatchReaderConnectedMessage(MixerDevice->DeviceID, AudioBusKey.ObjectId, PlayOrder)
2949         Вызывает ActiveBusPatchReaders.AddUnique(PlayOrder, AudioBusKey.ObjectId)
2954     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1180486"></a>

## Audio::FMixerSourceManager::ComputeBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2959 · function

```
void Audio::FMixerSourceManager::ComputeBuses()
```

AST · строки 2959–2975

```
2961 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::ComputeBusses
2963 Вызывает ConnectBusPatches()
2966 Перебор — for (auto& [AudioBusKey, AudioBus] : AudioBuses)
2968   Если (!AudioBus.IsValid())
2970     Переходит к следующей итерации — continue;
2973   Вызывает AudioBus->MixBuffer()
```

<a id="sym-1180487"></a>

## Audio::FMixerSourceManager::UpdateBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 2977 · function

```
void Audio::FMixerSourceManager::UpdateBuses()
```

AST · строки 2977–3065

```
2979 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::UpdateBusses
2981 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2982   Объявляет — const bool bAudioChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
2983   Объявляет — const bool bAudioMixerChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
2987 Перебор — for (auto& [AudioBusKey, AudioBus] : AudioBuses)
2989   Если (!AudioBus.IsValid())
2991     Переходит к следующей итерации — continue;
2994   Если (!UseRenderScheduler())
2996     Вызывает AudioBus->Update()
2999   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
3000     Если (bAudioChannelEnabled)
3002       Объявляет — const float* AudioBuffer = AudioBus->GetCurrentBusBuffer();
3003       Объявляет — const int32 NumSamples = AudioBus->NumChannels * AudioBus->NumFrames;
3005       Объявляет — const bool bIsAudioBufferSilent = IsAudioBufferSilent(AudioBuffer, NumSamples);
3007       Операция — UE_TRACE_LOG(Audio, AudioBusHasActivity, AudioChannel) << AudioBusHasActivity.DeviceId(MixerDevice->DeviceID) << AudioBusHasActivity.AudioBusId(AudioBusKey.ObjectId) << AudioBusHasActivity.Timestamp(FPlatformTime::Cycles64()) << AudioBusHasActivity.HasActivity(!bIsAudioBufferSilent)
3013       Если (BusIsAlivePingTimeSec >= BusIsAlivePingWaitTimeSec)
3015         Вызывает TraceAudioBusIsAlivePingMessage(MixerDevice->DeviceID, AudioBusKey.ObjectId, AudioBus->BusName, AudioBus->NumChannels)
3019     Если (bAudioMixerChannelEnabled)
3021       Если (BusIsAlivePingTimeSec >= BusIsAlivePingWaitTimeSec)
3023         Вызывает AutomaticallyStartAudioBusEnvelopeFollower(AudioBusKey, AudioBus)
3026       Если (AudioBus->bIsEnvelopeFollowing)
3028         Операция — UE_TRACE_LOG(Audio, AudioBusEnvelopeValues, AudioMixerChannel) << AudioBusEnvelopeValues.DeviceId(MixerDevice->DeviceID) << AudioBusEnvelopeValues.AudioBusId(AudioBusKey.ObjectId) << AudioBusEnvelopeValues.Timestamp(FPlatformTime::Cycles64()) << AudioBusEnvelopeValues.EnvelopeValues(AudioBus->EnvelopeValues, AudioBus->GetNumChannels())
3035     Иначе
3035       Если (AudioBus->bIsEnvelopeFollowing)
3037         Вызывает StopAutoAudioBusEnvelopeFollower(AudioBusKey.ObjectId, *AudioBus)
3042 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
3043   Если (bAudioChannelEnabled)
3045     Если (BusIsAlivePingTimeSec >= BusIsAlivePingWaitTimeSec)
3047       Перебор — for (const auto& [PlayOrder, BusObjectId] : ActiveBusPatchWriters)
3049         Вызывает TraceBusPatchWriterConnectedMessage(MixerDevice->DeviceID, PlayOrder, BusObjectId)
3052       Перебор — for (const auto& [PlayOrder, BusObjectId] : ActiveBusPatchReaders)
3054         Вызывает TraceBusPatchReaderConnectedMessage(MixerDevice->DeviceID, BusObjectId, PlayOrder)
3057       Записывает в BusIsAlivePingTimeSec значение 0.0
3059     Иначе
3061       Обновляет BusIsAlivePingTimeSec операцией += с MixerDevice->GetAudioClockDelta()
```

<a id="sym-1180488"></a>

## Audio::FMixerSourceManager::AddBusPatchDependency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3067 · function

```
void Audio::FMixerSourceManager::AddBusPatchDependency(const uint32 WaveInstancePlayOrder,const FAudioRenderStepId FirstStep,const FAudioRenderStepId SecondStep)
```

AST · строки 3067–3075

```
3069 Вызывает check(UseRenderScheduler())
3070 Если (FirstStep.IsValid() && SecondStep.IsValid())
3072   Вызывает GetRenderScheduler().AddDependency(FirstStep, SecondStep)
3073   Вызывает BusPatchDependencies.Add(WaveInstancePlayOrder, { FirstStep, SecondStep })
```

<a id="sym-1180489"></a>

## Audio::FMixerSourceManager::RemoveBusPatchDependencies

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3077 · function

```
void Audio::FMixerSourceManager::RemoveBusPatchDependencies(const uint32 WaveInstancePlayOrder)
```

AST · строки 3077–3091

```
3079 Вызывает check(UseRenderScheduler())
3080 Объявляет — TArray<TPair<FAudioRenderStepId, FAudioRenderStepId>> Dependencies;
3081 Вызывает BusPatchDependencies.MultiFind(WaveInstancePlayOrder, Dependencies, false)
3082 Если (!Dependencies.IsEmpty())
3084   Объявляет — FAudioRenderScheduler& Scheduler = GetRenderScheduler();
3085   Перебор — for (TPair<FAudioRenderStepId, FAudioRenderStepId>& Dependency : Dependencies)
3087     Вызывает Scheduler.RemoveDependency(Dependency.Get<0>(), Dependency.Get<1>())
3089   Вызывает BusPatchDependencies.Remove(WaveInstancePlayOrder)
```

<a id="sym-1180490"></a>

## Audio::FMixerSourceManager::GetFloatCompareTolerance

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3093 · function

```
float Audio::FMixerSourceManager::GetFloatCompareTolerance() const
```

AST · строки 3093–3097

```
3095 Объявляет — const float Percent = GetCommandQueueFillPercentage();
3096 Возвращает FMath::IsNearlyEqual(Percent, 1.0f) ? FloatCompareMaxScaleCVar : FloatCompareMinScaleCVar
```

<a id="sym-1180491"></a>

## Audio::FMixerSourceManager::GetCommandQueueFillPercentage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3099 · function

```
float Audio::FMixerSourceManager::GetCommandQueueFillPercentage() const
```

AST · строки 3099–3106

```
3101 Если (NumCmdsConsideredFullCVar == 0)
3103   Возвращает 0.f
3105 Возвращает static_cast<float>(FMath::Min(NumCommands.GetValue(), NumCmdsConsideredFullCVar) / NumCmdsConsideredFullCVar)
```

<a id="sym-1180492"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::FAudioMixerThreadCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3109 · function

```
Audio::FMixerSourceManager::FAudioMixerThreadCommand::FAudioMixerThreadCommand(TFunction<void ()> && InFunction,const char * InDebugString,bool bInDeferExecution)
```

Границы Ctags · строки 3109–3116

```
3115 Пустое тело функции.
```

<a id="sym-1180493"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::operator ()

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3118 · function

```
void Audio::FMixerSourceManager::FAudioMixerThreadCommand::operator ()() const
```

Границы Ctags · строки 3118–3129

```
3120 Ветка препроцессора — #if WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG
3121   Записывает в StartExecuteTimeInCycles значение FPlatformTime::Cycles64()
3124 Вызывает Function()
3126 Ветка препроцессора — #if WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG
3127   Записывает в StartExecuteTimeInCycles значение 0
```

<a id="sym-1180494"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetSafeDebugString

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3131 · function

```
FString Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetSafeDebugString() const
```

Границы Ctags · строки 3131–3138

```
3133 Ветка препроцессора — #if WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG
3134   Возвращает FString(DebugString ? ANSI_TO_TCHAR(DebugString): TEXT(""))
3135   Ветка препроцессора — #else //WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG
3136     Возвращает {}
```

<a id="sym-1180495"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetExecuteTimeInSeconds

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3140 · function

```
float Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetExecuteTimeInSeconds() const
```

Границы Ctags · строки 3140–3147

```
3142 Ветка препроцессора — #if WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG
3143   Возвращает FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartExecuteTimeInCycles)
3144   Ветка препроцессора — #else //WITH_AUDIO_MIXER_THREAD_COMMAND_DEBUG
3145     Возвращает 0.f
```

<a id="sym-1180496"></a>

## Audio::FMixerSourceManager::ApplyDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3149 · function

```
void Audio::FMixerSourceManager::ApplyDistanceAttenuation(FSourceInfo & SourceInfo,int32 NumSamples)
```

AST · строки 3149–3159

```
3151 Если (DisableDistanceAttenuationCvar)
3153   Завершает вызов без значения
3156 Объявляет — TArrayView<float> PostDistanceAttenBufferView(SourceInfo.SourceBuffer.GetData(), SourceInfo.SourceBuffer.Num());
3157 Вызывает Audio::ArrayFade(PostDistanceAttenBufferView, SourceInfo.DistanceAttenuationSourceStart, SourceInfo.DistanceAttenuationSourceDestination)
3158 Записывает в SourceInfo.DistanceAttenuationSourceStart значение SourceInfo.DistanceAttenuationSourceDestination
```

<a id="sym-1180497"></a>

## Audio::FMixerSourceManager::ComputePluginAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3161 · function

```
void Audio::FMixerSourceManager::ComputePluginAudio(FSourceInfo & SourceInfo,FMixerSourceSubmixOutputBuffer & InSourceSubmixOutputBuffer,int32 SourceId,int32 NumSamples)
```

AST · строки 3161–3351

```
3163 Если (BypassAudioPluginsCvar)
3166   Записывает в SourceInfo.NumPostEffectChannels значение SourceInfo.NumInputChannels
3169   Вызывает InSourceSubmixOutputBuffer.SetPostAttenuationSourceBuffer(&SourceInfo.SourceBuffer)
3171   Если (SourceInfo.bHasPreDistanceAttenuationSend)
3173     Вызывает InSourceSubmixOutputBuffer.SetPreAttenuationSourceBuffer(&SourceInfo.PreDistanceAttenuationBuffer)
3175   Завершает вызов без значения
3178 Если (SourceInfo.AudioLink.IsValid())
3180   Объявляет — IAudioLinkSourcePushed::FOnNewBufferParams Params;
3181   Записывает в Params.SourceId значение SourceId
3182   Записывает в Params.Buffer значение SourceInfo.PreDistanceAttenuationBuffer
3183   Вызывает SourceInfo.AudioLink->OnNewBuffer(Params)
3184   Вызывает FMemory::Memzero(SourceInfo.PreDistanceAttenuationBuffer.GetData(), SourceInfo.PreDistanceAttenuationBuffer.Num() * sizeof(float))
3185   Вызывает FMemory::Memzero(SourceInfo.SourceBuffer.GetData(), SourceInfo.SourceBuffer.Num() * sizeof(float))
3189 Если (SourceInfo.SourceBufferListener.IsValid())
3192   Объявляет — ISourceBufferListener::FOnNewBufferParams Params;
3193   Записывает в Params.SourceId значение SourceId
3194   Записывает в Params.AudioData значение SourceInfo.PreDistanceAttenuationBuffer.GetData()
3195   Записывает в Params.NumSamples значение SourceInfo.PreDistanceAttenuationBuffer.Num()
3196   Записывает в Params.NumChannels значение SourceInfo.NumInputChannels
3197   Записывает в Params.SampleRate значение MixerDevice->GetSampleRate()
3200   Вызывает SourceInfo.SourceBufferListener->OnNewBuffer(Params)
3203   Если (SourceInfo.bShouldSourceBufferListenerZeroBuffer)
3205     Вызывает FMemory::Memzero(SourceInfo.PreDistanceAttenuationBuffer.GetData(), SourceInfo.PreDistanceAttenuationBuffer.Num() * sizeof(float))
3206     Вызывает FMemory::Memzero(SourceInfo.SourceBuffer.GetData(), SourceInfo.SourceBuffer.Num() * sizeof(float))
3210 Объявляет — float* PostDistanceAttenBufferPtr = SourceInfo.SourceBuffer.GetData();
3212 Объявляет — bool bShouldMixInReverb = false;
3213 Если (SourceInfo.bUseReverbPlugin)
3215   Объявляет — const FSpatializationParams* SourceSpatParams = &SourceInfo.SpatParams;
3218   Объявляет — FAudioPluginSourceInputData AudioPluginInputData;
3219   Записывает в AudioPluginInputData.SourceId значение SourceId
3220   Записывает в AudioPluginInputData.AudioBuffer значение &SourceInfo.SourceBuffer
3221   Записывает в AudioPluginInputData.SpatializationParams значение SourceSpatParams
3222   Записывает в AudioPluginInputData.NumChannels значение SourceInfo.NumInputChannels
3223   Записывает в AudioPluginInputData.AudioComponentId значение SourceInfo.AudioComponentID
3224   Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.Reset()
3225   Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.AddZeroed(AudioPluginInputData.AudioBuffer->Num())
3227   Вызывает MixerDevice->ReverbPluginInterface->ProcessSourceAudio(AudioPluginInputData, SourceInfo.AudioPluginOutputData)
3230   Вызывает AUDIO_MIXER_CHECK(SourceInfo.AudioPluginOutputData.AudioBuffer.Num() == NumSamples)
3233   Если (!MixerDevice->bReverbIsExternalSend)
3236     Вызывает InSourceSubmixOutputBuffer.CopyReverbPluginOutputData(SourceInfo.AudioPluginOutputData.AudioBuffer)
3237     Записывает в bShouldMixInReverb значение true
3241 Объявляет — TArrayView<const float> ReverbPluginOutputBufferView(InSourceSubmixOutputBuffer.GetReverbPluginOutputData(), NumSamples);
3242 Объявляет — TArrayView<const float> AudioPluginOutputDataView(SourceInfo.AudioPluginOutputData.AudioBuffer.GetData(), NumSamples);
3243 Объявляет — TArrayView<float> PostDistanceAttenBufferView(PostDistanceAttenBufferPtr, NumSamples);
3245 Если (SourceInfo.bUseOcclusionPlugin)
3247   Объявляет — const FSpatializationParams* SourceSpatParams = &SourceInfo.SpatParams;
3250   Объявляет — FAudioPluginSourceInputData AudioPluginInputData;
3251   Записывает в AudioPluginInputData.SourceId значение SourceId
3252   Записывает в AudioPluginInputData.AudioBuffer значение &SourceInfo.SourceBuffer
3253   Записывает в AudioPluginInputData.SpatializationParams значение SourceSpatParams
3254   Записывает в AudioPluginInputData.NumChannels значение SourceInfo.NumInputChannels
3255   Записывает в AudioPluginInputData.AudioComponentId значение SourceInfo.AudioComponentID
3257   Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.Reset()
3258   Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.AddZeroed(AudioPluginInputData.AudioBuffer->Num())
3260   Вызывает MixerDevice->OcclusionInterface->ProcessAudio(AudioPluginInputData, SourceInfo.AudioPluginOutputData)
3263   Вызывает AUDIO_MIXER_CHECK(SourceInfo.AudioPluginOutputData.AudioBuffer.Num() == NumSamples)
3266   Если (bShouldMixInReverb)
3268     Вызывает Audio::ArraySum(ReverbPluginOutputBufferView, AudioPluginOutputDataView, PostDistanceAttenBufferView)
3270   Иначе
3272     Вызывает FMemory::Memcpy(PostDistanceAttenBufferPtr, SourceInfo.AudioPluginOutputData.AudioBuffer.GetData(), sizeof(float) * NumSamples)
3275 Иначе
3275   Если (bShouldMixInReverb)
3277     Вызывает Audio::ArrayMixIn(ReverbPluginOutputBufferView, PostDistanceAttenBufferView)
3281 Если (SourceInfo.bUseHRTFSpatializer)
3283   Вызывает CSV_SCOPED_TIMING_STAT(Audio, HRTF)
3284   Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerHRTF)
3286   Вызывает AUDIO_MIXER_CHECK(SpatialInterfaceInfo.SpatializationPlugin.IsValid())
3287   Вызывает AUDIO_MIXER_CHECK(SourceInfo.NumInputChannels <= SpatialInterfaceInfo.MaxChannelsSupportedBySpatializationPlugin)
3289   Объявляет — FAudioPluginSourceInputData AudioPluginInputData;
3290   Записывает в AudioPluginInputData.AudioBuffer значение &SourceInfo.SourceBuffer
3291   Записывает в AudioPluginInputData.NumChannels значение SourceInfo.NumInputChannels
3292   Записывает в AudioPluginInputData.SourceId значение SourceId
3293   Записывает в AudioPluginInputData.SpatializationParams значение &SourceInfo.SpatParams
3294   Записывает в AudioPluginInputData.AudioComponentId значение SourceInfo.AudioComponentID
3296   Если (!SpatialInterfaceInfo.bSpatializationIsExternalSend)
3298     Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.Reset()
3299     Вызывает SourceInfo.AudioPluginOutputData.AudioBuffer.AddZeroed(2 * NumOutputFrames)
3303   Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
3304   Вызывает SpatialInterfaceInfo.SpatializationPlugin->ProcessAudio(AudioPluginInputData, SourceInfo.AudioPluginOutputData)
3312   Если (SpatialInterfaceInfo.bSpatializationIsExternalSend)
3315     Записывает в SourceInfo.NumPostEffectChannels значение SourceInfo.NumInputChannels
3318     Вызывает InSourceSubmixOutputBuffer.SetPostAttenuationSourceBuffer(&SourceInfo.SourceBuffer)
3320     Если (SourceInfo.bHasPreDistanceAttenuationSend)
3322       Вызывает InSourceSubmixOutputBuffer.SetPreAttenuationSourceBuffer(&SourceInfo.PreDistanceAttenuationBuffer)
3325   Иначе
3328     Записывает в SourceInfo.NumPostEffectChannels значение 2
3331     Вызывает InSourceSubmixOutputBuffer.SetPostAttenuationSourceBuffer(&SourceInfo.AudioPluginOutputData.AudioBuffer)
3333     Если (SourceInfo.bHasPreDistanceAttenuationSend)
3335       Вызывает InSourceSubmixOutputBuffer.SetPreAttenuationSourceBuffer(&SourceInfo.PreDistanceAttenuationBuffer)
3339 Иначе
3342   Записывает в SourceInfo.NumPostEffectChannels значение SourceInfo.NumInputChannels
3344   Вызывает InSourceSubmixOutputBuffer.SetPostAttenuationSourceBuffer(&SourceInfo.SourceBuffer)
3346   Если (SourceInfo.bHasPreDistanceAttenuationSend)
3348     Вызывает InSourceSubmixOutputBuffer.SetPreAttenuationSourceBuffer(&SourceInfo.PreDistanceAttenuationBuffer)
```

<a id="sym-1180498"></a>

## Audio::FMixerSourceManager::ComputePostSourceEffectBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3353 · function

```
void Audio::FMixerSourceManager::ComputePostSourceEffectBuffer(const bool bGenerateBuses,const int32 SourceId)
```

AST · строки 3353–3672

```
3355 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SourceEffectsBuffers)
3356 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSourceEffectBuffers)
3358 Объявляет — const bool bIsDebugModeEnabled = DebugSoloSources.Num() > 0;
3360 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3362 Если (!SourceInfo.bIsBusy || !SourceInfo.bIsPlaying || SourceInfo.bIsPaused || SourceInfo.bIsPausedForQuantization || (SourceInfo.bIsDone && SourceInfo.bEffectTailsDone))
3364   Завершает вызов без значения
3367 Объявляет — const bool bIsSourceBus = SourceInfo.AudioBusId != INDEX_NONE;
3368 Если ((bGenerateBuses && !bIsSourceBus) || (!bGenerateBuses && bIsSourceBus))
3370   Завершает вызов без значения
3375 Если (SourceInfo.AudioBusSends[(int32)EBusSendType::PreEffect].Num() > 0)
3377   Вызывает SourceInfo.PreEffectBuffer.Reset()
3378   Вызывает SourceInfo.PreEffectBuffer.AddZeroed(SourceInfo.PreDistanceAttenuationBuffer.Num())
3380   Вызывает FMemory::Memcpy(SourceInfo.PreEffectBuffer.GetData(), SourceInfo.PreDistanceAttenuationBuffer.GetData(), sizeof(float) * SourceInfo.PreDistanceAttenuationBuffer.Num())
3383 Объявляет — float* PreDistanceAttenBufferPtr = SourceInfo.PreDistanceAttenuationBuffer.GetData();
3384 Объявляет — const int32 NumSamples = SourceInfo.PreDistanceAttenuationBuffer.Num();
3386 Объявляет — TArrayView<float> PreDistanceAttenBufferView(PreDistanceAttenBufferPtr, NumSamples);
3390 Объявляет — float VolumeStart = 1.0f;
3391 Объявляет — float VolumeDestination = 1.0f;
3392 Если (SourceInfo.bIsStopping)
3394   Объявляет — int32 NumFadeFrames = FMath::Min(SourceInfo.VolumeFadeNumFrames - SourceInfo.VolumeFadeFramePosition, NumOutputFrames);
3396   Обновляет SourceInfo.VolumeFadeFramePosition операцией += с NumFadeFrames
3397   Записывает в SourceInfo.VolumeSourceDestination значение SourceInfo.VolumeFadeSlope * (float)SourceInfo.VolumeFadeFramePosition + SourceInfo.VolumeFadeStart
3399   Если (FMath::IsNearlyZero(SourceInfo.VolumeSourceDestination, KINDA_SMALL_NUMBER))
3401     Записывает в SourceInfo.VolumeSourceDestination значение 0.0f
3404   Объявляет — const int32 NumFadeSamples = NumFadeFrames * SourceInfo.NumInputChannels;
3406   Записывает в VolumeStart значение SourceInfo.VolumeSourceStart
3407   Записывает в VolumeDestination значение SourceInfo.VolumeSourceDestination
3408   Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
3410     Объявляет — const bool bHasProcessed = SourceInfo.VolumeModulation.GetHasProcessed();
3411     Объявляет — const float ModVolumeStart = SourceInfo.VolumeModulation.GetValue();
3412     Вызывает SourceInfo.VolumeModulation.ProcessControl(SourceInfo.VolumeModulationBase)
3413     Объявляет — const float ModVolumeEnd = SourceInfo.VolumeModulation.GetValue();
3414     Если (bHasProcessed)
3416       Обновляет VolumeStart операцией *= с ModVolumeStart
3418     Иначе
3420       Обновляет VolumeStart операцией *= с ModVolumeEnd
3422     Обновляет VolumeDestination операцией *= с ModVolumeEnd
3423     Если (SourceId < NumLegacySources)
3425       Записывает в GameThreadInfo.ModulationVolume[SourceId] значение ModVolumeEnd
3429   Объявляет — TArrayView<float> PreDistanceAttenBufferFadeSamplesView(PreDistanceAttenBufferPtr, NumFadeSamples);
3430   Вызывает Audio::ArrayFade(PreDistanceAttenBufferFadeSamplesView, VolumeStart, VolumeDestination)
3433   Если (NumFadeFrames < NumOutputFrames)
3435     Объявляет — int32 SamplesLeft = NumSamples - NumFadeSamples;
3438     Если (SamplesLeft > 0 && NumFadeSamples >= 0 && NumFadeSamples < NumSamples)
3440       Вызывает FMemory::Memzero(&PreDistanceAttenBufferPtr[NumFadeSamples], sizeof(float) * SamplesLeft)
3444 Иначе
3446   Записывает в VolumeStart значение SourceInfo.VolumeSourceStart
3447   Записывает в VolumeDestination значение SourceInfo.VolumeSourceDestination
3448   Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
3450     Объявляет — const bool bHasProcessed = SourceInfo.VolumeModulation.GetHasProcessed();
3451     Объявляет — const float ModVolumeStart = SourceInfo.VolumeModulation.GetValue();
3452     Вызывает SourceInfo.VolumeModulation.ProcessControl(SourceInfo.VolumeModulationBase)
3453     Объявляет — const float ModVolumeEnd = SourceInfo.VolumeModulation.GetValue();
3454     Если (bHasProcessed)
3456       Обновляет VolumeStart операцией *= с ModVolumeStart
3458     Иначе
3460       Обновляет VolumeStart операцией *= с ModVolumeEnd
3462     Обновляет VolumeDestination операцией *= с ModVolumeEnd
3463     Если (SourceId < NumLegacySources)
3465       Записывает в GameThreadInfo.ModulationVolume[SourceId] значение ModVolumeEnd
3469   Вызывает Audio::ArrayFade(PreDistanceAttenBufferView, VolumeStart, VolumeDestination)
3472 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
3473   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
3474   Если (bChannelEnabled)
3476     Операция — UE_TRACE_LOG(Audio, SoundVolume, AudioMixerChannel) << SoundVolume.DeviceId(MixerDevice->DeviceID) << SoundVolume.Timestamp(FPlatformTime::Cycles64()) << SoundVolume.PlayOrder(SourceInfo.PlayOrder) << SoundVolume.ActiveSoundPlayOrder(SourceInfo.ActiveSoundPlayOrder) << SoundVolume.Volume(VolumeDestination)
3483     Операция — UE_TRACE_LOG(Audio, SoundDistanceAttenuation, AudioMixerChannel) << SoundDistanceAttenuation.DeviceId(MixerDevice->DeviceID) << SoundDistanceAttenuation.Timestamp(FPlatformTime::Cycles64()) << SoundDistanceAttenuation.PlayOrder(SourceInfo.PlayOrder) << SoundDistanceAttenuation.ActiveSoundPlayOrder(SourceInfo.ActiveSoundPlayOrder) << SoundDistanceAttenuation.DistanceAttenuation(SourceInfo.DistanceAttenuationSourceDestination)
3490     Вызывает TraceSourceToSubmixSendMessage(SourceInfo)
3491     Вызывает TraceSourceToBusSendMessage(SourceId, SourceInfo)
3496 Записывает в SourceInfo.VolumeSourceStart значение SourceInfo.VolumeSourceDestination
3499 Если (!DisableSourceEffectsCvar && SourceInfo.SourceEffects.Num() > 0)
3502   Записывает в SourceInfo.SourceEffectInputData.CurrentVolume значение SourceInfo.VolumeSourceDestination
3504   Объявляет — const float Pitch = Audio::GetFrequencyMultiplier(SourceInfo.PitchModulation.GetValue());
3505   Записывает в SourceInfo.SourceEffectInputData.CurrentPitch значение SourceInfo.PitchSourceParam.GetValue() * Pitch
3506   Записывает в SourceInfo.SourceEffectInputData.AudioClock значение MixerDevice->GetAudioClock()
3507   Если (SourceInfo.NumInputFrames > 0)
3509     Записывает в SourceInfo.SourceEffectInputData.CurrentPlayFraction значение (float)SourceInfo.NumFramesPlayed / SourceInfo.NumInputFrames
3511   Записывает в SourceInfo.SourceEffectInputData.SpatParams значение SourceInfo.SpatParams
3514   Объявляет — float* OutputSourceEffectBufferPtr = SourceInfo.SourceEffectScratchBuffer.GetData();
3516   Записывает в SourceInfo.SourceEffectInputData.InputSourceEffectBufferPtr значение SourceInfo.PreDistanceAttenuationBuffer.GetData()
3517   Записывает в SourceInfo.SourceEffectInputData.NumSamples значение NumSamples
3520   Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
3522   Перебор — for (TSoundEffectSourcePtr& SoundEffectSource : SourceInfo.SourceEffects)
3524     Объявляет — bool bPresetUpdated = false;
3525     Если (SoundEffectSource->IsActive())
3527       Записывает в bPresetUpdated значение SoundEffectSource->Update()
3530     Если (SoundEffectSource->IsActive())
3532       Вызывает SoundEffectSource->ProcessAudio(SourceInfo.SourceEffectInputData, OutputSourceEffectBufferPtr)
3535       Вызывает FMemory::Memcpy(SourceInfo.SourceEffectInputData.InputSourceEffectBufferPtr, OutputSourceEffectBufferPtr, sizeof(float) * NumSamples)
3541 Объявляет — const bool bWasEffectTailsDone = SourceInfo.bEffectTailsDone;
3543 Если (!DisableEnvelopeFollowingCvar)
3546   Объявляет — float AverageSampleValue = Audio::ArrayGetAverageAbsValue(PreDistanceAttenBufferView);
3547   Записывает в SourceInfo.SourceEnvelopeValue значение SourceInfo.SourceEnvelopeFollower.ProcessSample(AverageSampleValue)
3548   Записывает в SourceInfo.SourceEnvelopeValue значение FMath::Clamp(SourceInfo.SourceEnvelopeValue, 0.f, 1.f)
3550   Записывает в SourceInfo.bEffectTailsDone значение SourceInfo.bEffectTailsDone || SourceInfo.SourceEnvelopeValue < ENVELOPE_TAIL_THRESHOLD
3552 Иначе
3554   Записывает в SourceInfo.bEffectTailsDone значение true
3557 Если (SourceInfo.SourceListener && !bWasEffectTailsDone && SourceInfo.bEffectTailsDone)
3559   Вызывает SourceInfo.SourceListener->OnEffectTailsDone()
3562 Объявляет — const bool bModActive = MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid();
3563 Объявляет — bool bUpdateModFilters = bModActive && (SourceInfo.bModFiltersUpdated || SourceInfo.LowpassModulation.IsActive() || SourceInfo.HighpassModulation.IsActive());
3565 Если (SourceInfo.IsRenderingToSubmixes() || bUpdateModFilters)
3568   Объявляет — const int32 NumOutputSamplesThisSource = NumOutputFrames * SourceInfo.NumInputChannels;
3570   Если (!SourceInfo.IsRenderingToSubmixes())
3572     Вызывает SourceInfo.LowpassModulation.ProcessControl(SourceInfo.LowpassModulationBase)
3573     Вызывает SourceInfo.LowPassFilter.StartFrequencyInterpolation(SourceInfo.LowpassModulation.GetValue(), NumOutputFrames)
3575     Вызывает SourceInfo.HighpassModulation.ProcessControl(SourceInfo.HighpassModulationBase)
3576     Вызывает SourceInfo.HighPassFilter.StartFrequencyInterpolation(SourceInfo.HighpassModulation.GetValue(), NumOutputFrames)
3578   Иначе
3578     Если (bUpdateModFilters)
3580       Объявляет — const float LowpassFreq = FMath::Min(SourceInfo.LowpassModulationBase, SourceInfo.LowPassFreq);
3581       Вызывает SourceInfo.LowpassModulation.ProcessControl(LowpassFreq)
3582       Вызывает SourceInfo.LowPassFilter.StartFrequencyInterpolation(SourceInfo.LowpassModulation.GetValue(), NumOutputFrames)
3584       Объявляет — const float HighpassFreq = FMath::Max(SourceInfo.HighpassModulationBase, SourceInfo.HighPassFreq);
3585       Вызывает SourceInfo.HighpassModulation.ProcessControl(HighpassFreq)
3586       Вызывает SourceInfo.HighPassFilter.StartFrequencyInterpolation(SourceInfo.HighpassModulation.GetValue(), NumOutputFrames)
3589   Объявляет — const bool bBypassLPF = DisableFilteringCvar || (SourceInfo.LowPassFilter.GetCutoffFrequency() >= (MAX_FILTER_FREQUENCY - KINDA_SMALL_NUMBER));
3590   Объявляет — const bool bBypassHPF = DisableFilteringCvar || DisableHPFilteringCvar || (SourceInfo.HighPassFilter.GetCutoffFrequency() <= (MIN_FILTER_FREQUENCY + KINDA_SMALL_NUMBER));
3592   Объявляет — float* SourceBuffer = SourceInfo.SourceBuffer.GetData();
3593   Объявляет — float* HpfInputBuffer = PreDistanceAttenBufferPtr;
3595   Если (!bBypassLPF)
3598     Записывает в HpfInputBuffer значение SourceBuffer
3601     Вызывает SourceInfo.LowPassFilter.ProcessAudioBuffer(PreDistanceAttenBufferPtr, SourceBuffer, NumOutputSamplesThisSource)
3604   Если (!bBypassHPF)
3607     Вызывает SourceInfo.HighPassFilter.ProcessAudioBuffer(HpfInputBuffer, SourceBuffer, NumOutputSamplesThisSource)
3610   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
3611     Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
3612     Если (bChannelEnabled)
3614       Объявляет — float LPFFrequency = MAX_FILTER_FREQUENCY;
3615       Если (!bBypassLPF)
3617         Записывает в LPFFrequency значение SourceInfo.LowpassModulation.GetValue()
3620       Объявляет — float HPFFrequency = MIN_FILTER_FREQUENCY;
3621       Если (!bBypassHPF)
3623         Записывает в HPFFrequency значение SourceInfo.HighpassModulation.GetValue()
3626       Операция — UE_TRACE_LOG(Audio, SoundSourceFilters, AudioMixerChannel) << SoundSourceFilters.DeviceId(MixerDevice->DeviceID) << SoundSourceFilters.Timestamp(FPlatformTime::Cycles64()) << SoundSourceFilters.PlayOrder(SourceInfo.PlayOrder) << SoundSourceFilters.ActiveSoundPlayOrder(SourceInfo.ActiveSoundPlayOrder) << SoundSourceFilters.HPFFrequency(HPFFrequency) << SoundSourceFilters.LPFFrequency(LPFFrequency)
3633       Операция — UE_TRACE_LOG(Audio, SoundSourceEnvelope, AudioMixerChannel) << SoundSourceEnvelope.DeviceId(MixerDevice->DeviceID) << SoundSourceEnvelope.Timestamp(FPlatformTime::Cycles64()) << SoundSourceEnvelope.PlayOrder(SourceInfo.PlayOrder) << SoundSourceEnvelope.ActiveSoundPlayOrder(SourceInfo.ActiveSoundPlayOrder) << SoundSourceEnvelope.Envelope(SourceInfo.SourceEnvelopeValue)
3643   Вызывает SourceInfo.LowPassFilter.StopFrequencyInterpolation()
3644   Вызывает SourceInfo.HighPassFilter.StopFrequencyInterpolation()
3646   Если (bBypassLPF && bBypassHPF)
3648     Вызывает FMemory::Memcpy(SourceBuffer, PreDistanceAttenBufferPtr, NumSamples * sizeof(float))
3652 Если (SourceInfo.IsRenderingToSubmixes() || SpatialInterfaceInfo.bSpatializationIsExternalSend || SourceInfo.AudioLink.IsValid())
3655   Вызывает ApplyDistanceAttenuation(SourceInfo, NumSamples)
3657   Объявляет — FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
3660   Записывает в SourceInfo.PostDistanceAttenuationBuffer значение SourceInfo.SourceBuffer
3663   Вызывает ComputePluginAudio(SourceInfo, SourceSubmixOutputBuffer, SourceId, NumSamples)
3667 Если (SourceInfo.bIsLastBuffer && SourceInfo.bEffectTailsDone)
3670   Записывает в SourceInfo.CurrentPCMBuffer значение nullptr
```

<a id="sym-1180499"></a>

## Audio::FMixerSourceManager::ComputeOutputBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3674 · function

```
void Audio::FMixerSourceManager::ComputeOutputBuffers(const bool bGenerateBuses,const int32 SourceId)
```

AST · строки 3674–3699

```
3676 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SourceOutputBuffers)
3677 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSourceOutputBuffers)
3679 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3684 Если (!SourceInfo.bIsBusy || !SourceInfo.bIsPlaying || (SourceInfo.bIsDone && SourceInfo.bEffectTailsDone))
3686   Завершает вызов без значения
3691 Объявляет — const bool bIsSourceBus = SourceInfo.AudioBusId != INDEX_NONE;
3692 Если ((bGenerateBuses && !bIsSourceBus) || (!bGenerateBuses && bIsSourceBus) || !SourceInfo.IsRenderingToSubmixes())
3694   Завершает вызов без значения
3697 Объявляет — FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
3698 Вызывает SourceSubmixOutputBuffer.ComputeOutput(SourceInfo.SpatParams)
```

<a id="sym-1180500"></a>

## Audio::FMixerSourceManager::GenerateSourceAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3701 · function

```
void Audio::FMixerSourceManager::GenerateSourceAudio(const bool bGenerateBuses,const int32 SourceIdStart,const int32 SourceIdEnd)
```

AST · строки 3701–3721

```
3705 Цикл — for (int32 SourceId = SourceIdStart; SourceId < SourceIdEnd; ++SourceId)
3707   Вызывает ComputeSourceBuffer(bGenerateBuses, SourceId)
3711 Цикл — for (int32 SourceId = SourceIdStart; SourceId < SourceIdEnd; ++SourceId)
3713   Вызывает ComputePostSourceEffectBuffer(bGenerateBuses, SourceId)
3717 Цикл — for (int32 SourceId = SourceIdStart; SourceId < SourceIdEnd; ++SourceId)
3719   Вызывает ComputeOutputBuffers(bGenerateBuses, SourceId)
```

<a id="sym-1180501"></a>

## Audio::FMixerSourceManager::GenerateSourceAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3723 · function

```
void Audio::FMixerSourceManager::GenerateSourceAudio(const bool bGenerateBuses)
```

AST · строки 3723–3763

```
3725 Записывает в RenderThreadPhase значение bGenerateBuses ? ESourceManagerRenderThreadPhase::GenerateSrcAudio_WithBusses : ESourceManagerRenderThreadPhase::GenerateSrcAudio_WithoutBusses
3730 Если (bGenerateBuses && !AudioBuses.Num())
3732   Завершает вызов без значения
3735 Если (!DisableParallelSourceProcessingCvar)
3737   Объявляет — auto RenderAll = [this, bGenerateBuses]() { for (int SourceId = 0; SourceId < NumTotalSources; ++SourceId) { // Skip launching a task if there's nothing to do for this source const FSourceInfo& SourceInfo = SourceInfos[SourceId]; const bool bIsSourceBus = SourceInfo.AudioBusId != INDEX_NONE; if (!SourceInfo.bIsPlaying || !SourceInfo.bIsBusy || bGenerateBuses != bIsSourceBus) continue; // Add a nested task to render this source auto RenderOne = [this, SourceId]() { RenderSource(SourceId); }; UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("Render Audio Source"), MoveTemp(RenderOne), LowLevelTasks::ETaskPriority::High)); } };
3757   Вызывает UE::Tasks::Launch(TEXT("Render All Audio Sources"), MoveTemp(RenderAll), LowLevelTasks::ETaskPriority::High).Wait()
3759 Иначе
3761   Вызывает GenerateSourceAudio(bGenerateBuses, 0, NumTotalSources)
```

<a id="sym-1180502"></a>

## Audio::FMixerSourceManager::GenerateSourceAudio::__anon42349b1c2f02

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3738 · function

```
Audio::FMixerSourceManager::GenerateSourceAudio::__anon42349b1c2f02()
```

Лямбда AST · строки 3738–3754

```
3737 Захват лямбды — [this, bGenerateBuses]
3739 Цикл — for (int SourceId = 0; SourceId < NumTotalSources; ++SourceId)
3742   Объявляет — const FSourceInfo& SourceInfo = SourceInfos[SourceId];
3743   Объявляет — const bool bIsSourceBus = SourceInfo.AudioBusId != INDEX_NONE;
3744   Если (!SourceInfo.bIsPlaying || !SourceInfo.bIsBusy || bGenerateBuses != bIsSourceBus)
3745     Переходит к следующей итерации — continue;
3748   Объявляет — auto RenderOne = [this, SourceId]() { RenderSource(SourceId); };
3752   Вызывает UE::Tasks::AddNested(UE::Tasks::Launch(TEXT("Render Audio Source"), MoveTemp(RenderOne), LowLevelTasks::ETaskPriority::High))
```

<a id="sym-1180503"></a>

## Audio::FMixerSourceManager::GenerateSourceAudio::__anon42349b1c2f02::__anon42349b1c3002

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3749 · function

```
Audio::FMixerSourceManager::GenerateSourceAudio::__anon42349b1c2f02::__anon42349b1c3002()
```

Лямбда AST · строки 3749–3751

```
3748 Захват лямбды — [this, SourceId]
3750 Вызывает RenderSource(SourceId)
```

<a id="sym-1180504"></a>

## Audio::FMixerSourceManager::MixOutputBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3765 · function

```
void Audio::FMixerSourceManager::MixOutputBuffers(const int32 SourceId,int32 InNumOutputChannels,const float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage,uint32 InSubmixId,FAlignedFloatBuffer & ScratchBuffer,FAlignedFloatBuffer & OutWetBuffer)
```

AST · строки 3765–3798

```
3767 Если (InSendLevel > 0.0f)
3769   Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3772   Если (!SourceInfo.bIsPaused && !SourceInfo.bIsPausedForQuantization && !SourceInfo.bIsDone && SourceInfo.bIsPlaying)
3774     Объявляет — FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
3778     Объявляет — FMixerSourceSubmixSend* MatchingSend = nullptr;
3779     Перебор — for (FMixerSourceSubmixSend& Send : SourceInfo.SubmixSends)
3781       Если (Send.SubmixId == InSubmixId)
3783         Записывает в MatchingSend значение &Send
3784         Выходит из ближайшего цикла или switch — break;
3788     Если (MatchingSend && MatchingSend->Filter.IsFiltering())
3790       Вызывает SourceSubmixOutputBuffer.MixOutput(InSendLevel, InSubmixSendStage, MatchingSend->Filter, MatchingSend->Lpf, MatchingSend->Hpf, ScratchBuffer, OutWetBuffer)
3792     Иначе
3794       Вызывает SourceSubmixOutputBuffer.MixOutput(InSendLevel, InSubmixSendStage, OutWetBuffer)
```

<a id="sym-1180505"></a>

## Audio::FMixerSourceManager::RenderSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3800 · function

```
void Audio::FMixerSourceManager::RenderSource(const int32 SourceId)
```

AST · строки 3800–3806

```
3802 Объявляет — const bool bIsBus = SourceInfos[SourceId].AudioBusId != INDEX_NONE;
3803 Вызывает ComputeSourceBuffer(bIsBus, SourceId)
3804 Вызывает ComputePostSourceEffectBuffer(bIsBus, SourceId)
3805 Вызывает ComputeOutputBuffers(bIsBus, SourceId)
```

<a id="sym-1180506"></a>

## Audio::FMixerSourceManager::Get2DChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3808 · function

```
void Audio::FMixerSourceManager::Get2DChannelMap(const int32 SourceId,int32 InNumOutputChannels,Audio::FAlignedFloatBuffer & OutChannelMap)
```

AST · строки 3808–3815

```
3813 Объявляет — const FSourceInfo& SourceInfo = SourceInfos[SourceId];
3814 Вызывает MixerDevice->Get2DChannelMap(SourceInfo.bIsVorbis, SourceInfo.NumInputChannels, InNumOutputChannels, SourceInfo.bIsCenterChannelOnly, OutChannelMap)
```

<a id="sym-1180507"></a>

## Audio::FMixerSourceManager::GetEncodedOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3817 · function

```
const ISoundfieldAudioPacket * Audio::FMixerSourceManager::GetEncodedOutput(const int32 SourceId,const FSoundfieldEncodingKey & InKey) const
```

AST · строки 3817–3831

```
3819 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
3821 Объявляет — const FSourceInfo& SourceInfo = SourceInfos[SourceId];
3824 Если (!SourceInfo.bIsPaused && !SourceInfo.bIsPausedForQuantization && !SourceInfo.bIsDone && SourceInfo.bIsPlaying)
3826   Объявляет — const FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
3827   Возвращает SourceSubmixOutputBuffer.GetSoundfieldPacket(InKey)
3830 Возвращает nullptr
```

<a id="sym-1180508"></a>

## Audio::FMixerSourceManager::GetListenerRotation

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3833 · function

```
const FQuat Audio::FMixerSourceManager::GetListenerRotation(const int32 SourceId) const
```

AST · строки 3833–3837

```
3835 Объявляет — const FMixerSourceSubmixOutputBuffer& SubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
3836 Возвращает SubmixOutputBuffer.GetListenerRotation()
```

<a id="sym-1180509"></a>

## Audio::FMixerSourceManager::UpdateDeviceChannelCount

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3839 · function

```
void Audio::FMixerSourceManager::UpdateDeviceChannelCount(const int32 InNumOutputChannels)
```

AST · строки 3839–3882

```
3841 Вызывает AudioMixerThreadCommand([this, InNumOutputChannels]() { NumOutputSamples = NumOutputFrames * MixerDevice->GetNumDeviceChannels(); // Update all source's to appropriate channel maps
			for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId)
			{
				FSourceInfo& SourceInfo = SourceInfos[SourceId];

				// Don't need to do anything if it's not active or not paused. 
				if (!SourceInfo.bIsActive && !SourceInfo.bIsPaused)
				{
					continue;
				}

				FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
				SourceSubmixOutputBuffer.SetNumOutputChannels(InNumOutputChannels);

				SourceInfo.ScratchChannelMap.Reset();
				const int32 NumSourceChannels = SourceInfo.bUseHRTFSpatializer ? 2 : SourceInfo.NumInputChannels;

				// If this is a 3d source, then just zero out the channel map, it'll cause a temporary blip // but it should reset in the next tick if (SourceInfo.bIs3D) { if (SourceId < NumLegacySources) { GameThreadInfo.bNeedsSpeakerMap[SourceId] = true; } SourceInfo.ScratchChannelMap.AddZeroed(NumSourceChannels * InNumOutputChannels); } // If it's a 2D sound, then just get a new channel map appropriate for the new device channel count else { SourceInfo.ScratchChannelMap.Reset(); MixerDevice->Get2DChannelMap(SourceInfo.bIsVorbis, NumSourceChannels, InNumOutputChannels, SourceInfo.bIsCenterChannelOnly, SourceInfo.ScratchChannelMap); } SourceSubmixOutputBuffer.SetChannelMap(SourceInfo.ScratchChannelMap, SourceInfo.bIsCenterChannelOnly); } }, AUDIO_MIXER_THREAD_COMMAND_STRING("UpdateDeviceChannelCount()"))
```

<a id="sym-1180510"></a>

## Audio::FMixerSourceManager::UpdateDeviceChannelCount::__anon42349b1c3102

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3842 · function

```
Audio::FMixerSourceManager::UpdateDeviceChannelCount::__anon42349b1c3102()
```

Лямбда AST · строки 3842–3881

```
3841 Захват лямбды — [this, InNumOutputChannels]
3843 Записывает в NumOutputSamples значение NumOutputFrames * MixerDevice->GetNumDeviceChannels()
3846 Цикл — for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId)
3848   Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3851   Если (!SourceInfo.bIsActive && !SourceInfo.bIsPaused)
3853     Переходит к следующей итерации — continue;
3856   Объявляет — FMixerSourceSubmixOutputBuffer& SourceSubmixOutputBuffer = SourceSubmixOutputBuffers[SourceId];
3857   Вызывает SourceSubmixOutputBuffer.SetNumOutputChannels(InNumOutputChannels)
3859   Вызывает SourceInfo.ScratchChannelMap.Reset()
3860   Объявляет — const int32 NumSourceChannels = SourceInfo.bUseHRTFSpatializer ? 2 : SourceInfo.NumInputChannels;
3864   Если (SourceInfo.bIs3D)
3866     Если (SourceId < NumLegacySources)
3868       Записывает в GameThreadInfo.bNeedsSpeakerMap[SourceId] значение true
3870     Вызывает SourceInfo.ScratchChannelMap.AddZeroed(NumSourceChannels * InNumOutputChannels)
3873   Иначе
3875     Вызывает SourceInfo.ScratchChannelMap.Reset()
3876     Вызывает MixerDevice->Get2DChannelMap(SourceInfo.bIsVorbis, NumSourceChannels, InNumOutputChannels, SourceInfo.bIsCenterChannelOnly, SourceInfo.ScratchChannelMap)
3879   Вызывает SourceSubmixOutputBuffer.SetChannelMap(SourceInfo.ScratchChannelMap, SourceInfo.bIsCenterChannelOnly)
```

<a id="sym-1180511"></a>

## Audio::FMixerSourceManager::UpdateSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3884 · function

```
void Audio::FMixerSourceManager::UpdateSourceEffectChain(const uint32 InSourceEffectChainId,const TArray<FSourceEffectChainEntry> & InSourceEffectChain,const bool bPlayEffectChainTails)
```

AST · строки 3884–3947

```
3886 Вызывает AudioMixerThreadCommand([this, InSourceEffectChainId, InSourceEffectChain, bPlayEffectChainTails]() { FSoundEffectSourceInitData InitData; InitData.AudioClock = MixerDevice->GetAudioClock(); InitData.SampleRate = MixerDevice->SampleRate; InitData.AudioDeviceId = MixerDevice->DeviceID; for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId) { FSourceInfo& SourceInfo = SourceInfos[SourceId]; if (SourceInfo.SourceEffectChainId == InSourceEffectChainId) { SourceInfo.bEffectTailsDone = !bPlayEffectChainTails; // Check to see if the chain didn't actually change
					FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
					{
						TArray<TSoundEffectSourcePtr>& ThisSourceEffectChain = SourceInfo.SourceEffects;
						bool bReset = false;
						if (InSourceEffectChain.Num() == ThisSourceEffectChain.Num())
						{
							for (int32 SourceEffectId = 0; SourceEffectId < ThisSourceEffectChain.Num(); ++SourceEffectId)
							{
								const FSourceEffectChainEntry& ChainEntry = InSourceEffectChain[SourceEffectId];

								TSoundEffectSourcePtr SourceEffectInstance = ThisSourceEffectChain[SourceEffectId];
								if (!SourceEffectInstance->IsPreset(ChainEntry.Preset))
								{
									// As soon as one of the effects change or is not the same, then we need to rebuild the effect graph
									bReset = true;
									break;
								}

								// Otherwise just update if it's just to bypass SourceEffectInstance->SetEnabled(!ChainEntry.bBypass); } } else { bReset = true; } if (bReset) { InitData.NumSourceChannels = SourceInfo.NumInputChannels; // First reset the source effect chain ResetSourceEffectChain(SourceId); // Rebuild it TArray<TSoundEffectSourcePtr> SourceEffects; BuildSourceEffectChain(SourceId, InitData, InSourceEffectChain, SourceEffects); SourceInfo.SourceEffects = SourceEffects; SourceInfo.SourceEffectPresets.Add(nullptr); } } } } }, AUDIO_MIXER_THREAD_COMMAND_STRING("UpdateSourceEffectChain()"), /*bDeferExecution*/true)
```

<a id="sym-1180512"></a>

## Audio::FMixerSourceManager::UpdateSourceEffectChain::__anon42349b1c3202

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3887 · function

```
Audio::FMixerSourceManager::UpdateSourceEffectChain::__anon42349b1c3202()
```

Лямбда AST · строки 3887–3946

```
3886 Захват лямбды — [this, InSourceEffectChainId, InSourceEffectChain, bPlayEffectChainTails]
3888 Объявляет — FSoundEffectSourceInitData InitData;
3889 Записывает в InitData.AudioClock значение MixerDevice->GetAudioClock()
3890 Записывает в InitData.SampleRate значение MixerDevice->SampleRate
3891 Записывает в InitData.AudioDeviceId значение MixerDevice->DeviceID
3893 Цикл — for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId)
3895   Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3897   Если (SourceInfo.SourceEffectChainId == InSourceEffectChainId)
3899     Записывает в SourceInfo.bEffectTailsDone значение !bPlayEffectChainTails
3902     Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
3904     Объявляет — TArray<TSoundEffectSourcePtr>& ThisSourceEffectChain = SourceInfo.SourceEffects;
3905     Объявляет — bool bReset = false;
3906     Если (InSourceEffectChain.Num() == ThisSourceEffectChain.Num())
3908       Цикл — for (int32 SourceEffectId = 0; SourceEffectId < ThisSourceEffectChain.Num(); ++SourceEffectId)
3910         Объявляет — const FSourceEffectChainEntry& ChainEntry = InSourceEffectChain[SourceEffectId];
3912         Объявляет — TSoundEffectSourcePtr SourceEffectInstance = ThisSourceEffectChain[SourceEffectId];
3913         Если (!SourceEffectInstance->IsPreset(ChainEntry.Preset))
3916           Записывает в bReset значение true
3917           Выходит из ближайшего цикла или switch — break;
3921         Вызывает SourceEffectInstance->SetEnabled(!ChainEntry.bBypass)
3924     Иначе
3926       Записывает в bReset значение true
3929     Если (bReset)
3931       Записывает в InitData.NumSourceChannels значение SourceInfo.NumInputChannels
3934       Вызывает ResetSourceEffectChain(SourceId)
3937       Объявляет — TArray<TSoundEffectSourcePtr> SourceEffects;
3938       Вызывает BuildSourceEffectChain(SourceId, InitData, InSourceEffectChain, SourceEffects)
3940       Записывает в SourceInfo.SourceEffects значение SourceEffects
3941       Вызывает SourceInfo.SourceEffectPresets.Add(nullptr)
```

<a id="sym-1180513"></a>

## Audio::FMixerSourceManager::PauseSoundForQuantizationCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3949 · function

```
void Audio::FMixerSourceManager::PauseSoundForQuantizationCommand(const int32 SourceId)
```

AST · строки 3949–3958

```
3951 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
3952 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
3954 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3956 Записывает в SourceInfo.bIsPausedForQuantization значение true
3957 Записывает в SourceInfo.bIsActive значение false
```

<a id="sym-1180514"></a>

## Audio::FMixerSourceManager::SetSubBufferDelayForSound

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3960 · function

```
void Audio::FMixerSourceManager::SetSubBufferDelayForSound(const int32 SourceId,const int32 FramesToDelay)
```

AST · строки 3960–3968

```
3962 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
3963 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
3965 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3967 Записывает в SourceInfo.SubCallbackDelayLengthInFrames значение FramesToDelay
```

<a id="sym-1180515"></a>

## Audio::FMixerSourceManager::UnPauseSoundForQuantizationCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3970 · function

```
void Audio::FMixerSourceManager::UnPauseSoundForQuantizationCommand(const int32 SourceId)
```

AST · строки 3970–3981

```
3972 Вызывает AUDIO_MIXER_CHECK(SourceId < NumLegacySources)
3973 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
3975 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
3977 Записывает в SourceInfo.bIsPausedForQuantization значение false
3978 Записывает в SourceInfo.bIsActive значение !SourceInfo.bIsPaused
3980 Вызывает SourceInfo.QuantizedCommandHandle.Reset()
```

<a id="sym-1180516"></a>

## Audio::FMixerSourceManager::GetPreDistanceAttenuationBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3983 · function

```
const float * Audio::FMixerSourceManager::GetPreDistanceAttenuationBuffer(const int32 SourceId) const
```

AST · строки 3983–3993

```
3985 Объявляет — const FSourceInfo& SourceInfo = SourceInfos[SourceId];
3987 Если (SourceInfo.bIsPaused || SourceInfo.bIsPausedForQuantization)
3989   Возвращает nullptr
3992 Возвращает SourceInfo.PreDistanceAttenuationBuffer.GetData()
```

<a id="sym-1180517"></a>

## Audio::FMixerSourceManager::GetPostDistanceAttenuationBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 3995 · function

```
const float * Audio::FMixerSourceManager::GetPostDistanceAttenuationBuffer(const int32 SourceId) const
```

AST · строки 3995–4005

```
3997 Объявляет — const FSourceInfo& SourceInfo = SourceInfos[SourceId];
3999 Если (SourceInfo.bIsPaused || SourceInfo.bIsPausedForQuantization)
4001   Возвращает nullptr
4004 Возвращает SourceInfo.PostDistanceAttenuationBuffer.GetData()
```

<a id="sym-1180518"></a>

## Audio::FMixerSourceManager::GetPreEffectBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4007 · function

```
const float * Audio::FMixerSourceManager::GetPreEffectBuffer(const int32 SourceId) const
```

AST · строки 4007–4017

```
4009 Объявляет — const FSourceInfo& SourceInfo = SourceInfos[SourceId];
4011 Если (SourceInfo.bIsPaused || SourceInfo.bIsPausedForQuantization)
4013   Возвращает nullptr
4016 Возвращает SourceInfo.PreEffectBuffer.GetData()
```

<a id="sym-1180519"></a>

## Audio::FMixerSourceManager::GetPreviousSourceBusBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4019 · function

```
const float * Audio::FMixerSourceManager::GetPreviousSourceBusBuffer(const int32 SourceId) const
```

AST · строки 4019–4026

```
4021 Если (SourceId < SourceInfos.Num())
4023   Возвращает GetPreviousAudioBusBuffer(SourceInfos[SourceId].AudioBusId)
4025 Возвращает nullptr
```

<a id="sym-1180520"></a>

## Audio::FMixerSourceManager::GetPreviousAudioBusBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4028 · function

```
const float * Audio::FMixerSourceManager::GetPreviousAudioBusBuffer(const int32 AudioBusId) const
```

AST · строки 4028–4037

```
4031 Объявляет — const TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(AudioBusId);
4032 Если (AudioBusPtr.IsValid())
4034   Возвращает AudioBusPtr->GetPreviousBusBuffer()
4036 Возвращает nullptr
```

<a id="sym-1180521"></a>

## Audio::FMixerSourceManager::GetNumChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4039 · function

```
int32 Audio::FMixerSourceManager::GetNumChannels(const int32 SourceId) const
```

AST · строки 4039–4042

```
4041 Возвращает SourceInfos[SourceId].NumInputChannels
```

<a id="sym-1180522"></a>

## Audio::FMixerSourceManager::IsSourceBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4044 · function

```
bool Audio::FMixerSourceManager::IsSourceBus(const int32 SourceId) const
```

AST · строки 4044–4047

```
4046 Возвращает SourceInfos[SourceId].AudioBusId != INDEX_NONE
```

<a id="sym-1180523"></a>

## Audio::FMixerSourceManager::ComputeNextBlockOfSamples

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4049 · function

```
void Audio::FMixerSourceManager::ComputeNextBlockOfSamples()
```

AST · строки 4049–4119

```
4051 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
4053 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SourceManagerUpdate)
4054 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSourceManagerUpdate)
4055 Вызывает CSV_CUSTOM_STAT(Audio, NumActiveSources, NumActiveSources, ECsvCustomStatOp::Set)
4057 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::Begin
4059 Если (FPlatformProcess::SupportsMultithreading())
4062   Вызывает PumpCommandQueue()
4064 Иначе
4064   Если (bPumpQueue)
4066     Записывает в bPumpQueue значение false
4067     Вызывает PumpCommandQueue()
4071 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::ProcessModulators
4072 Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
4074   Вызывает MixerDevice->ModulationInterface->ProcessModulators(MixerDevice->GetAudioClockDelta())
4078 Вызывает UpdatePendingReleaseData()
4080 Если (UseRenderScheduler())
4082   Вызывает ConnectBusPatches()
4084   Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::RunScheduledRenderSteps
4085   Вызывает GetRenderScheduler().RenderBlock(DisableParallelSourceProcessingCvar != 0)
4087 Иначе
4090   Вызывает GenerateSourceAudio(false)
4093   Вызывает ComputeBuses()
4096   Вызывает GenerateSourceAudio(true)
4100 Вызывает UpdateBuses()
4103 Если (bUsingSpatializationPlugin)
4105   Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::SpatialInterface_OnAllSourcesProcessed
4106   Вызывает AUDIO_MIXER_CHECK(SpatialInterfaceInfo.SpatializationPlugin.IsValid())
4107   Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
4108   Вызывает SpatialInterfaceInfo.SpatializationPlugin->OnAllSourcesProcessed()
4112 Если (bUsingSourceDataOverridePlugin)
4114   Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::SourceDataOverride_OnAllSourcesProcessed
4115   Вызывает AUDIO_MIXER_CHECK(SourceDataOverridePlugin.IsValid())
4116   Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
4117   Вызывает SourceDataOverridePlugin->OnAllSourcesProcessed()
```

<a id="sym-1180524"></a>

## Audio::FMixerSourceManager::UpdateSourceState

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4121 · function

```
void Audio::FMixerSourceManager::UpdateSourceState()
```

AST · строки 4121–4145

```
4123 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::UpdateGameThreadCopies
4124 Цикл — for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId)
4126   Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
4129   Если (SourceInfo.bIsLastBuffer)
4132     Если (SourceInfo.SubCallbackDelayLengthInFrames > 0)
4134       Записывает в SourceInfo.SubCallbackDelayLengthInFrames значение 0
4135       Переходит к следующей итерации — continue;
4138     Если (!SourceInfo.bIsDone)
4140       Вызывает SetSourceDone(SourceId)
4144 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::Finished
```

<a id="sym-1180525"></a>

## Audio::FMixerSourceManager::ClearStoppingSounds

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4147 · function

```
void Audio::FMixerSourceManager::ClearStoppingSounds()
```

AST · строки 4147–4159

```
4149 Цикл — for (int32 SourceId = 0; SourceId < NumTotalSources; ++SourceId)
4151   Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
4153   Если (!SourceInfo.bIsDone && SourceInfo.bIsStopping && SourceInfo.VolumeSourceDestination == 0.0f)
4155     Записывает в SourceInfo.bIsStopping значение false
4156     Вызывает SetSourceDone(SourceId)
```

<a id="sym-1180526"></a>

## Audio::FMixerSourceManager::SetSourceDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4161 · function

```
void Audio::FMixerSourceManager::SetSourceDone(const int32 SourceId)
```

AST · строки 4161–4188

```
4163 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
4165 Записывает в SourceInfo.bIsDone значение true
4168 Если (SourceInfo.SourceListener)
4170   Вызывает SourceInfo.SourceListener->OnDone()
4173 Если (SourceInfo.AudioLink)
4175   Вызывает SourceInfo.AudioLink->OnSourceDone(SourceId)
4178 Если (SourceId >= NumLegacySources)
4180   Объявляет — FGeneratorSourceState& State = GeneratorSourceState[SourceId - NumLegacySources];
4181   Если (State.Generator.IsValid())
4183     Вызывает State.Generator->OnEndGenerate()
4184     Вызывает State.Generator.Reset()
4186   Записывает в State.bSourceBusy значение false
```

<a id="sym-1180527"></a>

## Audio::FMixerSourceManager::AudioMixerThreadMPSCCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4190 · function

```
void Audio::FMixerSourceManager::AudioMixerThreadMPSCCommand(TFunction<void ()> && InCommand,const char * InDebugString)
```

AST · строки 4190–4193

```
4192 Вызывает MpscCommandQueue.Enqueue( FAudioMixerMpscCommand{ MoveTemp(InCommand), InDebugString, false })
```

<a id="sym-1180528"></a>

## Audio::FMixerSourceManager::AudioMixerThreadCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4195 · function

```
void Audio::FMixerSourceManager::AudioMixerThreadCommand(TFunction<void ()> && InFunction,const char * InDebugString,bool bInDeferExecution)
```

AST с фрагментами · строки 4195–4274

```
4197 Объявляет — FAudioMixerThreadCommand AudioCommand(MoveTemp(InFunction), InDebugString, bInDeferExecution);
4201 Объявляет — SIZE_T OldMax = 0;
4202 Объявляет — SIZE_T NewMax = 0;
4203 Объявляет — SIZE_T NewNum = 0;
4204 Объявляет — SIZE_T CurrentBufferSizeInBytes = 0;
4205 Объявляет — int32 AudioThreadCommandIndex = -1;
4208 Объявляет — FScopeLock ScopeLock(&CommandBufferIndexCriticalSection);
4209 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
4212 Записывает в AudioThreadCommandIndex значение !RenderThreadCommandBufferIndex.GetValue()
4213 Объявляет — FCommands& Commands = CommandBuffers[AudioThreadCommandIndex];
4215 Записывает в OldMax значение Commands.SourceCommandQueue.Max()
4218 Вызывает Commands.SourceCommandQueue.Add(AudioCommand)
4219 Вызывает NumCommands.Increment()
4220 Вызывает TRACE_COUNTER_INCREMENT(AudioMixerSourceManager_TotalQdCmds)
4221 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4222   Если (LogCmdQueueWhenNumberReachedCVar > 0 && LogCmdQueueWhenNumberReachedCVar == Commands.SourceCommandQueue.Num())
4224     Объявляет — TMap<const char*, int32> CmdsCounts;
4225     Перебор — for (const FAudioMixerThreadCommand& i : Commands.SourceCommandQueue)
4227       Операция — CmdsCounts.FindOrAdd(i.DebugString)++
4229     Перебор — for (auto i : CmdsCounts)
4231       Вызывает UE_LOGF(LogAudioMixer, Display, "Commands %ls:%d", StringCast<TCHAR>(i.Key).Get(), i.Value)
4236 Записывает в NewNum значение Commands.SourceCommandQueue.Num()
4237 Записывает в NewMax значение Commands.SourceCommandQueue.Max()
4238 Записывает в CurrentBufferSizeInBytes значение Commands.SourceCommandQueue.GetAllocatedSize()
4242 Если (OldMax != NewMax)
4245   Объявляет — static SIZE_T WarnSize = 1024 * 1024;
4246   Если (CurrentBufferSizeInBytes > WarnSize )
4248     Объявляет — float TimeSinceLastComplete = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastPumpCompleteTimeInCycles);
4250     Вызывает UE_LOG(LogAudioMixer, Error, TEXT("Command Queue %d has grown to %" SIZE_T_FMT "kb, containing %" SIZE_T_FMT " cmds, last complete pump was %2.5f seconds ago."), AudioThreadCommandIndex, CurrentBufferSizeInBytes >> 10, NewNum, TimeSinceLastComplete)
4252     Обновляет WarnSize операцией *= с 2
4254     Вызывает DoStallDiagnostics()
4259   Объявляет — const SIZE_T MaxBufferSizeInBytes = ((SIZE_T)CommandBufferMaxSizeInMbCvar) << 20;
4260   Если (CurrentBufferSizeInBytes >= MaxBufferSizeInBytes)
4262     Объявляет — int32 NumTimesOvergrown = CommandBuffers[AudioThreadCommandIndex].NumTimesOvergrown.Increment();
4263     Вызывает UE_LOG(LogAudioMixer, Error, TEXT("%d: Command buffer %d allocated size has grown to %" SIZE_T_FMT "mb! Likely cause the AudioRenderer has hung"), NumTimesOvergrown, AudioThreadCommandIndex, CurrentBufferSizeInBytes >> 20)
4266     Записывает в bShouldResetHardwareCallback значение true
4271 Вызывает CSV_CUSTOM_STAT(Audio, AudioMixerThreadCommands, static_cast<int32>(NewNum), ECsvCustomStatOp::Set)
4272 Вызывает TRACE_INT_VALUE(TEXT("AudioMixerThreadCommands::NumCommands"), NewNum)
4273 Вызывает TRACE_INT_VALUE(TEXT("AudioMixerThreadCommands::CurrentBufferSizeInKb"), CurrentBufferSizeInBytes >> 10)
```

<a id="sym-1180529"></a>

## Audio::FMixerSourceManager::PumpCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4277 · function

```
void Audio::FMixerSourceManager::PumpCommandQueue()
```

AST с фрагментами · строки 4277–4360

```
4279 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AudioMixerThreadCommands::PumpCommandQueue)
4280 Записывает в AudioRenderThreadId значение FPlatformTLS::GetCurrentThreadId()
4283 Если (FPlatformProcess::SupportsMultithreading())
4285   Если (CommandsProcessedEvent->Wait(0))
4287     Завершает вызов без значения
4292 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::PumpMpscCmds
4293 Объявляет — TOptional Opt{ MpscCommandQueue.Dequeue() };
4294 Цикл с условием — while (Opt.IsSet())
4298   Объявляет — FWriteScopeLock Lock(CurrentlyExecutingCmdLock);
4299   Записывает в CurrentlyExecuteingCmd значение MoveTemp(Opt.GetValue())
4304   Объявляет — FReadScopeLock Lock(CurrentlyExecutingCmdLock);
4305   Вызывает CurrentlyExecuteingCmd()
4308   Записывает в Opt значение MpscCommandQueue.Dequeue()
4311 Объявляет — int32 CurrentRenderThreadIndex = RenderThreadCommandBufferIndex.GetValue();
4312 Объявляет — FCommands& Commands = CommandBuffers[CurrentRenderThreadIndex];
4314 Объявляет — const int32 NumCommandsToExecute = Commands.SourceCommandQueue.Num();
4315 Вызывает TRACE_INT_VALUE(TEXT("AudioMixerThreadCommands::NumCommandsToExecute"), NumCommandsToExecute)
4318 Объявляет — TArray<FAudioMixerThreadCommand> DelayedCommands;
4319 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::PumpCmds
4320 Цикл — for (int32 Id = 0; Id < NumCommandsToExecute; ++Id)
4324   Объявляет — FWriteScopeLock Lock(CurrentlyExecutingCmdLock);
4325   Записывает в CurrentlyExecuteingCmd значение MoveTemp(Commands.SourceCommandQueue[Id])
4330   Объявляет — FReadScopeLock Lock(CurrentlyExecutingCmdLock);
4331   Если (CurrentlyExecuteingCmd.bDeferExecution)
4333     Записывает в CurrentlyExecuteingCmd.bDeferExecution значение false
4334     Вызывает DelayedCommands.Add(CurrentlyExecuteingCmd)
4336   Иначе
4338     Вызывает CurrentlyExecuteingCmd()
4342   Вызывает NumCommands.Decrement()
4343   Вызывает TRACE_COUNTER_DECREMENT(AudioMixerSourceManager_TotalQdCmds)
4346 Записывает в LastPumpCompleteTimeInCycles значение FPlatformTime::Cycles64()
4348 Записывает в Commands.SourceCommandQueue значение MoveTemp(DelayedCommands)
4349 Вызывает Commands.SourceCommandQueue.Reserve(GetCommandBufferInitialCapacity())
4351 Если (FPlatformProcess::SupportsMultithreading())
4353   Вызывает check(CommandsProcessedEvent != nullptr)
4354   Вызывает CommandsProcessedEvent->Trigger()
4356 Иначе
4358   Вызывает RenderThreadCommandBufferIndex.Set(!CurrentRenderThreadIndex)
```

<a id="sym-1180530"></a>

## Audio::FMixerSourceManager::FlushCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4362 · function

```
void Audio::FMixerSourceManager::FlushCommandQueue(bool bPumpInCommand,bool bSkipWaitForRenderThread)
```

AST · строки 4362–4418

```
4364 Вызывает check(CommandsProcessedEvent != nullptr)
4367 Если (NumCommands.GetValue() == 0)
4369   Вызывает UE_LOGF(LogAudioMixer, Verbose, "No commands were queued while flushing the source manager.")
4370   Завершает вызов без значения
4373 Объявляет — bool bTimedOut = false;
4375 Если (bSkipWaitForRenderThread)
4380   Вызывает CommandsProcessedEvent->Trigger()
4381   Записывает в bTimedOut значение true
4384 Иначе
4384   Если (!CommandsProcessedEvent->Wait(CommandBufferFlushWaitTimeMsCvar))
4386     Вызывает CommandsProcessedEvent->Trigger()
4387     Записывает в bTimedOut значение true
4388     Вызывает UE_LOGF(LogAudioMixer, Warning, "Timed out waiting to flush the source manager command queue (1).")
4390   Иначе
4392     Вызывает UE_LOGF(LogAudioMixer, Verbose, "Flush succeeded in the source manager command queue (1).")
4396 Вызывает Update(bTimedOut)
4398 Если (bPumpInCommand)
4400   Вызывает PumpCommandQueue()
4403 Если (bSkipWaitForRenderThread)
4406   Вызывает CommandsProcessedEvent->Trigger()
4409 Иначе
4409   Если (!CommandsProcessedEvent->Wait(1000))
4411     Вызывает CommandsProcessedEvent->Trigger()
4412     Вызывает UE_LOGF(LogAudioMixer, Warning, "Timed out waiting to flush the source manager command queue (2).")
4414   Иначе
4416     Вызывает UE_LOGF(LogAudioMixer, Verbose, "Flush succeeded the source manager command queue (2).")
```

<a id="sym-1180531"></a>

## Audio::FMixerSourceManager::UpdatePendingReleaseData

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4420 · function

```
void Audio::FMixerSourceManager::UpdatePendingReleaseData(bool bForceWait)
```

AST · строки 4420–4444

```
4422 Записывает в RenderThreadPhase значение ESourceManagerRenderThreadPhase::UpdatePendingReleaseData
4425 Цикл — for (int32 i = PendingSourceBuffers.Num() - 1; i >= 0; --i)
4427   Объявляет — FMixerSourceBuffer* MixerSourceBuffer = PendingSourceBuffers[i].Get();
4429   Объявляет — bool bDeleteSourceBuffer = true;
4430   Если (bForceWait)
4432     Вызывает MixerSourceBuffer->EnsureAsyncTaskFinishes()
4434   Иначе
4434     Если (!MixerSourceBuffer->IsAsyncTaskDone())
4436       Записывает в bDeleteSourceBuffer значение false
4439   Если (bDeleteSourceBuffer)
4441     Вызывает PendingSourceBuffers.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1180532"></a>

## Audio::FMixerSourceManager::FSourceInfo::IsRenderingToSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4446 · function

```
bool Audio::FMixerSourceManager::FSourceInfo::IsRenderingToSubmixes() const
```

Границы Ctags · строки 4446–4449

```
4448 Возвращает bEnableBaseSubmix || bEnableSubmixSends || bHasAttenuationSubmixSends
```

<a id="sym-1180533"></a>

## Audio::FMixerSourceManager::DoStallDiagnostics

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4451 · function

```
void Audio::FMixerSourceManager::DoStallDiagnostics()
```

AST · строки 4451–4459

```
4453 Вызывает LogRenderThreadStall()
4454 Вызывает LogInflightAsyncTasks()
4455 Если (bDumpCallstackOnStallDiagnostics)
4457   Вызывает LogCallstacks()
```

<a id="sym-1180534"></a>

## Audio::FMixerSourceManager::LogRenderThreadStall

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4461 · function

```
void Audio::FMixerSourceManager::LogRenderThreadStall()
```

AST · строки 4461–4475

```
4464 Если (RenderThreadPhase == ESourceManagerRenderThreadPhase::PumpMpscCmds || RenderThreadPhase == ESourceManagerRenderThreadPhase::PumpCmds)
4467   Объявляет — FReadScopeLock Lock(CurrentlyExecutingCmdLock);
4468   Вызывает UE_LOGF(LogAudioMixer, Warning, "Stall in Cmd Queue: Cmd='%ls', Executing For: %2.5f secs, AudioRenderThread='%ls'", *CurrentlyExecuteingCmd.GetSafeDebugString(), CurrentlyExecuteingCmd.GetExecuteTimeInSeconds(), ToCStr(LexToString(RenderThreadPhase)))
4471 Иначе
4473   Вызывает UE_LOGF(LogAudioMixer, Warning, "Stall in AudioRenderThread Phase: '%ls'", ToCStr(LexToString(RenderThreadPhase)))
```

<a id="sym-1180535"></a>

## Audio::FMixerSourceManager::LogInflightAsyncTasks

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4477 · function

```
void Audio::FMixerSourceManager::LogInflightAsyncTasks()
```

AST · строки 4477–4513

```
4482 Операция — using FSrcBuffer = TSharedPtr<FMixerSourceBuffer, ESPMode::ThreadSafe>;
4483 Объявляет — TArray<FMixerSourceBuffer::FDiagnosticState> InflightTasks;
4484 Перебор — for (FSourceInfo& i : SourceInfos)
4486   Если (i.MixerSourceBuffer.IsValid())
4488     Объявляет — FMixerSourceBuffer::FDiagnosticState State;
4489     Вызывает i.MixerSourceBuffer->GetDiagnosticState(State)
4490     Если (State.bInFlight)
4492       Вызывает InflightTasks.Add(State)
4496 Перебор — for (FSrcBuffer& i : PendingSourceBuffers)
4498   Объявляет — FMixerSourceBuffer::FDiagnosticState State;
4499   Если (i.IsValid())
4501     Вызывает i->GetDiagnosticState(State)
4502     Если (State.bInFlight)
4504       Вызывает InflightTasks.Add(State)
4508 Перебор — for (FMixerSourceBuffer::FDiagnosticState& i : InflightTasks)
4510   Вызывает UE_LOGF(LogAudioMixer, Warning, "Inflight Task: %ls, %2.2f secs, Procedural=%d", *i.WaveName.ToString(), i.RunTimeInSecs, (int32)i.bProcedural)
```

<a id="sym-1180536"></a>

## Audio::FMixerSourceManager::LogCallstacks

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4515 · function

```
void Audio::FMixerSourceManager::LogCallstacks()
```

Передаёт управление LogCallstack с аргументами AudioRenderThreadId. Сам вызов записан как отдельная инструкция.

AST · строки 4515–4518

```
4517 Вызывает LogCallstack(AudioRenderThreadId)
```

<a id="sym-1180537"></a>

## Audio::FMixerSourceManager::FindOrAddAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4520 · function

```
TSharedRef<FMixerAudioBus> Audio::FMixerSourceManager::FindOrAddAudioBus(const FAudioBusKey BusKey,const int32 InNumChannels,const bool bIsAutomatic,bool * bOutAlreadyExisted)
```

AST · строки 4520–4534

```
4522 Объявляет — TSharedPtr<FMixerAudioBus> AudioBusPtr = AudioBuses.FindRef(BusKey);
4523 Если (bOutAlreadyExisted != nullptr)
4525   Записывает в *bOutAlreadyExisted значение AudioBusPtr.IsValid()
4527 Если (!AudioBusPtr.IsValid())
4529   Записывает в AudioBusPtr значение MakeShared<FMixerAudioBus>(this, bIsAutomatic, InNumChannels, BusKey)
4530   Вызывает AudioBuses.Add(BusKey, AudioBusPtr)
4533 Возвращает AudioBusPtr.ToSharedRef()
```

<a id="sym-1180538"></a>

## Audio::FMixerSourceManager::LogCallstack

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4536 · function

```
void Audio::FMixerSourceManager::LogCallstack(uint32 InThreadId)
```

AST · строки 4536–4545

```
4538 Если (InThreadId != INVALID_AUDIO_RENDER_THREAD_ID)
4540   Объявляет — const SIZE_T StackTraceSize = 65536;
4541   Объявляет — ANSICHAR StackTrace[StackTraceSize] = { 0 };
4542   Вызывает FPlatformStackWalk::ThreadStackWalkAndDump(StackTrace, StackTraceSize, 0, InThreadId)
4543   Вызывает UE_LOGF(LogAudioMixer, Warning, "***** ThreadStackWalkAndDump for ThreadId(%lu) ******\n%ls", InThreadId, ANSI_TO_TCHAR(StackTrace))
```

<a id="sym-1180539"></a>

## Audio::FMixerSourceManager::AllocateGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4547 · function

```
int32 Audio::FMixerSourceManager::AllocateGeneratorSource(ISoundGeneratorRef InGenerator)
```

AST · строки 4547–4601

```
4549 Объявляет — auto IsFree = [this](const FGeneratorSourceState& State) { return !State.bAllocated && !State.bSourceBusy; };
4553 Объявляет — const int32 GeneratorSourceIndex = GeneratorSourceState.IndexOfByPredicate(IsFree);
4554 Если (GeneratorSourceIndex != INDEX_NONE)
4556   Записывает в GeneratorSourceState[GeneratorSourceIndex].bAllocated значение true
4557   Записывает в GeneratorSourceState[GeneratorSourceIndex].bSourceBusy значение true
4558   Объявляет — const int32 SourceId = GeneratorSourceIndex + NumLegacySources;
4559   Вызывает check(SourceId >= NumLegacySources && SourceId < NumTotalSources)
4560   Вызывает AudioMixerThreadMPSCCommand([this, SourceId, InGenerator] { static int32 PlayOrder = 1 << 31; FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.bIsBusy = true; SourceInfo.NumInputChannels = InGenerator->GetNumChannels(); SourceInfo.PlayOrder = PlayOrder++; check(SourceInfo.NumInputChannels > 0); GeneratorSourceState[SourceId - NumLegacySources].Generator = InGenerator; InGenerator->OnBeginGenerate(); // Initialize the submix output source for this source id FMixerSourceSubmixOutputBufferSettings SourceSubmixOutputResetSettings = {}; SourceSubmixOutputResetSettings.NumOutputChannels = MixerDevice->GetDeviceOutputChannels(); SourceSubmixOutputResetSettings.NumSourceChannels = SourceInfo.NumInputChannels; SourceSubmixOutputBuffers[SourceId].Reset(SourceSubmixOutputResetSettings); MixerDevice->Get2DChannelMap(SourceInfo.bIsVorbis, SourceSubmixOutputResetSettings.NumSourceChannels, SourceSubmixOutputResetSettings.NumOutputChannels, SourceInfo.bIsCenterChannelOnly, SourceInfo.ScratchChannelMap); SourceSubmixOutputBuffers[SourceId].SetChannelMap(SourceInfo.ScratchChannelMap, SourceInfo.bIsCenterChannelOnly); FMixerSubmixPtr SubmixPtr = MixerDevice->GetMasterSubmix().Pin(); if (SubmixPtr.IsValid()) { SubmixPtr->AddOrSetSourceById(SourceId, 1.0f, EMixerSourceSubmixSendStage::PostDistanceAttenuation); } if (UseRenderScheduler()) { GetRenderScheduler().AddStep(FAudioRenderStepId::FromWaveInstancePlayOrder(SourceInfo.PlayOrder), &SourceInfo); } } )
4595   Возвращает SourceId
4597 Иначе
4599   Возвращает INDEX_NONE
```

<a id="sym-1180540"></a>

## Audio::FMixerSourceManager::AllocateGeneratorSource::__anon42349b1c3302

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4550 · function

```
Audio::FMixerSourceManager::AllocateGeneratorSource::__anon42349b1c3302(const FGeneratorSourceState& State)
```

Лямбда AST · строки 4550–4552

```
4549 Захват лямбды — [this]
4551 Возвращает !State.bAllocated && !State.bSourceBusy
```

<a id="sym-1180541"></a>

## Audio::FMixerSourceManager::AllocateGeneratorSource::__anon42349b1c3402

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4561 · function

```
Audio::FMixerSourceManager::AllocateGeneratorSource::__anon42349b1c3402
```

Лямбда AST · строки 4561–4592

```
4560 Захват лямбды — [this, SourceId, InGenerator]
4562 Объявляет — static int32 PlayOrder = 1 << 31;
4564 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
4565 Записывает в SourceInfo.bIsBusy значение true
4566 Записывает в SourceInfo.NumInputChannels значение InGenerator->GetNumChannels()
4567 Записывает в SourceInfo.PlayOrder значение PlayOrder++
4569 Вызывает check(SourceInfo.NumInputChannels > 0)
4570 Записывает в GeneratorSourceState[SourceId - NumLegacySources].Generator значение InGenerator
4571 Вызывает InGenerator->OnBeginGenerate()
4574 Объявляет — FMixerSourceSubmixOutputBufferSettings SourceSubmixOutputResetSettings = {};
4575 Записывает в SourceSubmixOutputResetSettings.NumOutputChannels значение MixerDevice->GetDeviceOutputChannels()
4576 Записывает в SourceSubmixOutputResetSettings.NumSourceChannels значение SourceInfo.NumInputChannels
4577 Вызывает SourceSubmixOutputBuffers[SourceId].Reset(SourceSubmixOutputResetSettings)
4579 Вызывает MixerDevice->Get2DChannelMap(SourceInfo.bIsVorbis, SourceSubmixOutputResetSettings.NumSourceChannels, SourceSubmixOutputResetSettings.NumOutputChannels, SourceInfo.bIsCenterChannelOnly, SourceInfo.ScratchChannelMap)
4580 Вызывает SourceSubmixOutputBuffers[SourceId].SetChannelMap(SourceInfo.ScratchChannelMap, SourceInfo.bIsCenterChannelOnly)
4582 Объявляет — FMixerSubmixPtr SubmixPtr = MixerDevice->GetMasterSubmix().Pin();
4583 Если (SubmixPtr.IsValid())
4585   Вызывает SubmixPtr->AddOrSetSourceById(SourceId, 1.0f, EMixerSourceSubmixSendStage::PostDistanceAttenuation)
4588 Если (UseRenderScheduler())
4590   Вызывает GetRenderScheduler().AddStep(FAudioRenderStepId::FromWaveInstancePlayOrder(SourceInfo.PlayOrder), &SourceInfo)
```

<a id="sym-1180542"></a>

## Audio::FMixerSourceManager::FreeGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4603 · function

```
void Audio::FMixerSourceManager::FreeGeneratorSource(const int32 SourceId)
```

AST · строки 4603–4625

```
4605 Объявляет — const int32 GeneratorSourceIndex = SourceId - NumLegacySources;
4606 Вызывает check(SourceId >= NumLegacySources && SourceId < NumTotalSources && GeneratorSourceState[GeneratorSourceIndex].bAllocated)
4607 Записывает в GeneratorSourceState[GeneratorSourceIndex].bAllocated значение false
4608 Вызывает AudioMixerThreadMPSCCommand([this, SourceId, GeneratorSourceIndex] { FMixerSubmixPtr SubmixPtr = MixerDevice->GetMasterSubmix().Pin(); if (SubmixPtr.IsValid()) { SubmixPtr->RemoveSourceById(SourceId); } ISoundGeneratorPtr& Generator = GeneratorSourceState[GeneratorSourceIndex].Generator; if (GeneratorSourceState[GeneratorSourceIndex].bSourceBusy && ensure(Generator.IsValid())) { Generator->OnEndGenerate(); Generator.Reset(); } ReleaseSource(SourceId); GeneratorSourceState[GeneratorSourceIndex].bSourceBusy = false; } )
```

<a id="sym-1180543"></a>

## Audio::FMixerSourceManager::FreeGeneratorSource::__anon42349b1c3502

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4609 · function

```
Audio::FMixerSourceManager::FreeGeneratorSource::__anon42349b1c3502
```

Лямбда AST · строки 4609–4623

```
4608 Захват лямбды — [this, SourceId, GeneratorSourceIndex]
4610 Объявляет — FMixerSubmixPtr SubmixPtr = MixerDevice->GetMasterSubmix().Pin();
4611 Если (SubmixPtr.IsValid())
4613   Вызывает SubmixPtr->RemoveSourceById(SourceId)
4615 Объявляет — ISoundGeneratorPtr& Generator = GeneratorSourceState[GeneratorSourceIndex].Generator;
4616 Если (GeneratorSourceState[GeneratorSourceIndex].bSourceBusy && ensure(Generator.IsValid()))
4618   Вызывает Generator->OnEndGenerate()
4619   Вызывает Generator.Reset()
4621 Вызывает ReleaseSource(SourceId)
4622 Записывает в GeneratorSourceState[GeneratorSourceIndex].bSourceBusy значение false
```

<a id="sym-1180544"></a>

## Audio::FMixerSourceManager::PlayGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4627 · function

```
void Audio::FMixerSourceManager::PlayGeneratorSource(const int32 SourceId)
```

AST · строки 4627–4648

```
4629 Вызывает check(SourceId >= NumLegacySources && SourceId < NumTotalSources && GeneratorSourceState[SourceId - NumLegacySources].bAllocated)
4630 Объявляет — auto Execute = [this, SourceId]() { FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.bIsDone = false; SourceInfo.bIsPlaying = true; SourceInfo.bIsPaused = false; SourceInfo.bIsActive = true; SourceInfo.bEnableBaseSubmix = true; };
4640 Если (MixerDevice->IsAudioRenderingThread())
4642   Вызывает Execute()
4644 Иначе
4646   Вызывает AudioMixerThreadMPSCCommand(MoveTemp(Execute))
```

<a id="sym-1180545"></a>

## Audio::FMixerSourceManager::PlayGeneratorSource::__anon42349b1c3602

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4631 · function

```
Audio::FMixerSourceManager::PlayGeneratorSource::__anon42349b1c3602()
```

Лямбда AST · строки 4631–4638

```
4630 Захват лямбды — [this, SourceId]
4632 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
4633 Записывает в SourceInfo.bIsDone значение false
4634 Записывает в SourceInfo.bIsPlaying значение true
4635 Записывает в SourceInfo.bIsPaused значение false
4636 Записывает в SourceInfo.bIsActive значение true
4637 Записывает в SourceInfo.bEnableBaseSubmix значение true
```

<a id="sym-1180546"></a>

## Audio::FMixerSourceManager::StopGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4650 · function

```
void Audio::FMixerSourceManager::StopGeneratorSource(const int32 SourceId)
```

AST · строки 4650–4674

```
4652 Вызывает check(SourceId >= NumLegacySources && SourceId < NumTotalSources && GeneratorSourceState[SourceId - NumLegacySources].bAllocated)
4653 Объявляет — auto Execute = [this, SourceId]() { FSourceInfo& SourceInfo = SourceInfos[SourceId]; SourceInfo.bIsPlaying = false; SourceInfo.bIsPaused = false; SourceInfo.bIsActive = false; SourceInfo.bIsStopping = false; if (!SourceInfo.bIsDone) { SetSourceDone(SourceId); } };
4666 Если (MixerDevice->IsAudioRenderingThread())
4668   Вызывает Execute()
4670 Иначе
4672   Вызывает AudioMixerThreadMPSCCommand(MoveTemp(Execute))
```

<a id="sym-1180547"></a>

## Audio::FMixerSourceManager::StopGeneratorSource::__anon42349b1c3702

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4654 · function

```
Audio::FMixerSourceManager::StopGeneratorSource::__anon42349b1c3702()
```

Лямбда AST · строки 4654–4664

```
4653 Захват лямбды — [this, SourceId]
4655 Объявляет — FSourceInfo& SourceInfo = SourceInfos[SourceId];
4656 Записывает в SourceInfo.bIsPlaying значение false
4657 Записывает в SourceInfo.bIsPaused значение false
4658 Записывает в SourceInfo.bIsActive значение false
4659 Записывает в SourceInfo.bIsStopping значение false
4660 Если (!SourceInfo.bIsDone)
4662   Вызывает SetSourceDone(SourceId)
```

<a id="sym-1180548"></a>

## Audio::FMixerSourceManager::IsGeneratorSourceDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4676 · function

```
bool Audio::FMixerSourceManager::IsGeneratorSourceDone(const int32 SourceId)
```

AST · строки 4676–4680

```
4678 Вызывает check(SourceId >= NumLegacySources && SourceId < NumTotalSources && GeneratorSourceState[SourceId - NumLegacySources].bAllocated)
4679 Возвращает !GeneratorSourceState[SourceId - NumLegacySources].bSourceBusy
```

<a id="sym-1180549"></a>

## Audio::FMixerSourceManager::FSourceInfo::DoRenderStep

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4682 · function

```
void Audio::FMixerSourceManager::FSourceInfo::DoRenderStep()
```

Границы Ctags · строки 4682–4686

```
4684 Объявляет — const int32 SourceId = this - SourceManager->SourceInfos.GetData();
4685 Вызывает SourceManager->RenderSource(SourceId)
```

<a id="sym-1180550"></a>

## Audio::FMixerSourceManager::FSourceInfo::GetRenderStepName

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.cpp, строка 4688 · function

```
const TCHAR * Audio::FMixerSourceManager::FSourceInfo::GetRenderStepName()
```

Границы Ctags · строки 4688–4695

```
4690 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
4691   Возвращает *DebugName
4692   Ветка препроцессора — #else
4693     Возвращает TEXT("Render mixer source")
```

<a id="sym-1180551"></a>

## Audio::ISourceListener::~ISourceListener

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 86 · prototype

```
Audio::ISourceListener::~ISourceListener()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1180552"></a>

## Audio::ISourceListener::OnBeginGenerate

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 89 · prototype

```
void Audio::ISourceListener::OnBeginGenerate()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180553"></a>

## Audio::ISourceListener::OnLoopEnd

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 92 · prototype

```
void Audio::ISourceListener::OnLoopEnd()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180554"></a>

## Audio::ISourceListener::OnDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 95 · prototype

```
void Audio::ISourceListener::OnDone()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180555"></a>

## Audio::ISourceListener::OnEffectTailsDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 98 · prototype

```
void Audio::ISourceListener::OnEffectTailsDone()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1180556"></a>

## Audio::FMixerSourceManager::FMixerSourceManager

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 207 · prototype

```
Audio::FMixerSourceManager::FMixerSourceManager(FMixerDevice * InMixerDevice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180374)

<a id="sym-1180557"></a>

## Audio::FMixerSourceManager::~FMixerSourceManager

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 208 · prototype

```
Audio::FMixerSourceManager::~FMixerSourceManager()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180375)

<a id="sym-1180558"></a>

## Audio::FMixerSourceManager::Init

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 210 · prototype

```
void Audio::FMixerSourceManager::Init(const FSourceManagerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180396)

<a id="sym-1180559"></a>

## Audio::FMixerSourceManager::Update

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 211 · prototype

```
void Audio::FMixerSourceManager::Update(bool bTimedOut=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180404)

<a id="sym-1180560"></a>

## Audio::FMixerSourceManager::GetFreeSourceId

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 213 · prototype

```
bool Audio::FMixerSourceManager::GetFreeSourceId(int32 & OutSourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180410)

<a id="sym-1180561"></a>

## Audio::FMixerSourceManager::GetNumActiveSources

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 214 · prototype

```
int32 Audio::FMixerSourceManager::GetNumActiveSources() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180411)

<a id="sym-1180562"></a>

## Audio::FMixerSourceManager::GetNumActiveAudioBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 215 · prototype

```
int32 Audio::FMixerSourceManager::GetNumActiveAudioBuses() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180412)

<a id="sym-1180563"></a>

## Audio::FMixerSourceManager::ReleaseSourceId

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 217 · prototype

```
void Audio::FMixerSourceManager::ReleaseSourceId(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180415)

<a id="sym-1180564"></a>

## Audio::FMixerSourceManager::InitSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 218 · prototype

```
void Audio::FMixerSourceManager::InitSource(const int32 SourceId,const FMixerSourceVoiceInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180413)

<a id="sym-1180565"></a>

## Audio::FMixerSourceManager::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 222 · prototype

```
void Audio::FMixerSourceManager::StartAudioBus(FAudioBusKey InAudioBusKey,int32 InNumChannels,bool bInIsAutomatic)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180417)

Комментарий исходника

```
Creates and starts an audio bus manually.
```

<a id="sym-1180566"></a>

## Audio::FMixerSourceManager::StartAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 224 · prototype

```
void Audio::FMixerSourceManager::StartAudioBus(FAudioBusKey InAudioBusKey,const FString & InAudioBusName,int32 InNumChannels,bool bInIsAutomatic)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180418)

<a id="sym-1180567"></a>

## Audio::FMixerSourceManager::StopAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 227 · prototype

```
void Audio::FMixerSourceManager::StopAudioBus(FAudioBusKey InAudioBusKey)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180420)

Комментарий исходника

```
Stops an audio bus manually
```

<a id="sym-1180568"></a>

## Audio::FMixerSourceManager::IsAudioBusActive

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 230 · prototype

```
bool Audio::FMixerSourceManager::IsAudioBusActive(FAudioBusKey InAudioBusKey) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180422)

Комментарий исходника

```
Queries if an audio bus is active. Must be called from the audio thread.
```

<a id="sym-1180569"></a>

## Audio::FMixerSourceManager::GetAudioBusNumChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 234 · prototype

```
int32 Audio::FMixerSourceManager::GetAudioBusNumChannels(FAudioBusKey InAudioBusKey) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180423)

Комментарий исходника

```
Returns the number of channels currently set for the audio bus associated with
the provided BusId.  Returns 0 if the audio bus is inactive.
```

<a id="sym-1180570"></a>

## Audio::FMixerSourceManager::AddPatchOutputForAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 237 · prototype

```
void Audio::FMixerSourceManager::AddPatchOutputForAudioBus(FAudioBusKey InAudioBusKey,const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180424)

Комментарий исходника

```
Adds a patch output for an audio bus from the Audio Render Thread
```

<a id="sym-1180571"></a>

## Audio::FMixerSourceManager::AddPatchOutputForAudioBus_AudioThread

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 240 · prototype

```
void Audio::FMixerSourceManager::AddPatchOutputForAudioBus_AudioThread(FAudioBusKey InAudioBusKey,const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180426)

Комментарий исходника

```
Adds a patch output for an audio bus from the Audio Thread
```

<a id="sym-1180572"></a>

## Audio::FMixerSourceManager::AddPatchInputForAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 243 · prototype

```
void Audio::FMixerSourceManager::AddPatchInputForAudioBus(FAudioBusKey InAudioBusKey,const FPatchInput & InPatchInput)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180428)

Комментарий исходника

```
Adds a patch input for an audio bus
```

<a id="sym-1180573"></a>

## Audio::FMixerSourceManager::AddPatchInputForAudioBus_AudioThread

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 246 · prototype

```
void Audio::FMixerSourceManager::AddPatchInputForAudioBus_AudioThread(FAudioBusKey InAudioBusKey,const FPatchInput & InPatchInput)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180430)

Комментарий исходника

```
Adds a patch input for an audio bus from the Audio Thread
```

<a id="sym-1180574"></a>

## Audio::FMixerSourceManager::Play

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 248 · prototype

```
void Audio::FMixerSourceManager::Play(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180432)

<a id="sym-1180575"></a>

## Audio::FMixerSourceManager::Stop

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 249 · prototype

```
void Audio::FMixerSourceManager::Stop(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180435)

<a id="sym-1180576"></a>

## Audio::FMixerSourceManager::CancelQuantizedSound

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 250 · prototype

```
void Audio::FMixerSourceManager::CancelQuantizedSound(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180434)

<a id="sym-1180577"></a>

## Audio::FMixerSourceManager::StopInternal

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 251 · prototype

```
void Audio::FMixerSourceManager::StopInternal(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180437)

<a id="sym-1180578"></a>

## Audio::FMixerSourceManager::StopFade

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 252 · prototype

```
void Audio::FMixerSourceManager::StopFade(const int32 SourceId,const int32 NumFrames)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180438)

<a id="sym-1180579"></a>

## Audio::FMixerSourceManager::Pause

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 253 · prototype

```
void Audio::FMixerSourceManager::Pause(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180440)

<a id="sym-1180580"></a>

## Audio::FMixerSourceManager::SetPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 254 · prototype

```
void Audio::FMixerSourceManager::SetPitch(const int32 SourceId,const float Pitch)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180442)

<a id="sym-1180581"></a>

## Audio::FMixerSourceManager::SetVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 255 · prototype

```
void Audio::FMixerSourceManager::SetVolume(const int32 SourceId,const float Volume)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180444)

<a id="sym-1180582"></a>

## Audio::FMixerSourceManager::SetDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 256 · prototype

```
void Audio::FMixerSourceManager::SetDistanceAttenuation(const int32 SourceId,const float DistanceAttenuation)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180446)

<a id="sym-1180583"></a>

## Audio::FMixerSourceManager::SetSpatializationParams

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 257 · prototype

```
void Audio::FMixerSourceManager::SetSpatializationParams(const int32 SourceId,const FSpatializationParams & InParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180448)

<a id="sym-1180584"></a>

## Audio::FMixerSourceManager::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 258 · prototype

```
void Audio::FMixerSourceManager::SetChannelMap(const int32 SourceId,const uint32 NumInputChannels,const Audio::FAlignedFloatBuffer & InChannelMap,const bool bInIs3D,const bool bInIsCenterChannelOnly)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180450)

<a id="sym-1180585"></a>

## Audio::FMixerSourceManager::SetLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 259 · prototype

```
void Audio::FMixerSourceManager::SetLPFFrequency(const int32 SourceId,const float Frequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180452)

<a id="sym-1180586"></a>

## Audio::FMixerSourceManager::SetHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 260 · prototype

```
void Audio::FMixerSourceManager::SetHPFFrequency(const int32 SourceId,const float Frequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180454)

<a id="sym-1180587"></a>

## Audio::FMixerSourceManager::SetModPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 263 · prototype

```
void Audio::FMixerSourceManager::SetModPitch(const int32 SourceId,const float InModPitch)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180466)

Комментарий исходника

```
Sets base (i.e. carrier) frequency of modulatable parameters
```

<a id="sym-1180588"></a>

## Audio::FMixerSourceManager::SetModVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 264 · prototype

```
void Audio::FMixerSourceManager::SetModVolume(const int32 SourceId,const float InModVolume)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180464)

<a id="sym-1180589"></a>

## Audio::FMixerSourceManager::SetModLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 265 · prototype

```
void Audio::FMixerSourceManager::SetModLPFFrequency(const int32 SourceId,const float InModFrequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180456)

<a id="sym-1180590"></a>

## Audio::FMixerSourceManager::SetModHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 266 · prototype

```
void Audio::FMixerSourceManager::SetModHPFFrequency(const int32 SourceId,const float InModFrequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180458)

<a id="sym-1180591"></a>

## Audio::FMixerSourceManager::SetModulationRouting

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 268 · prototype

```
void Audio::FMixerSourceManager::SetModulationRouting(const int32 SourceId,FSoundModulationDefaultSettings & ModulationSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180460)

<a id="sym-1180592"></a>

## Audio::FMixerSourceManager::SetSourceBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 270 · prototype

```
void Audio::FMixerSourceManager::SetSourceBufferListener(const int32 SourceId,FSharedISourceBufferListenerPtr & InSourceBufferListener,bool InShouldSourceBufferListenerZeroBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180462)

<a id="sym-1180593"></a>

## Audio::FMixerSourceManager::SetListenerTransforms

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 272 · prototype

```
void Audio::FMixerSourceManager::SetListenerTransforms(const TArray<FTransform> & ListenerTransforms)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180474)

<a id="sym-1180594"></a>

## Audio::FMixerSourceManager::GetListenerTransforms

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 273 · prototype

```
const TArray<FTransform> * Audio::FMixerSourceManager::GetListenerTransforms() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180476)

<a id="sym-1180595"></a>

## Audio::FMixerSourceManager::GetNumFramesPlayed

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 275 · prototype

```
int64 Audio::FMixerSourceManager::GetNumFramesPlayed(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180477)

<a id="sym-1180596"></a>

## Audio::FMixerSourceManager::GetEnvelopeValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 276 · prototype

```
float Audio::FMixerSourceManager::GetEnvelopeValue(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180478)

<a id="sym-1180597"></a>

## Audio::FMixerSourceManager::GetVolumeModulationValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 278 · prototype

```
float Audio::FMixerSourceManager::GetVolumeModulationValue(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180479)

<a id="sym-1180598"></a>

## Audio::FMixerSourceManager::GetCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 281 · prototype

```
double Audio::FMixerSourceManager::GetCPUCoreUtilization(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180480)

<a id="sym-1180599"></a>

## Audio::FMixerSourceManager::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 283 · prototype

```
float Audio::FMixerSourceManager::GetRelativeRenderCost(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180481)

<a id="sym-1180600"></a>

## Audio::FMixerSourceManager::IsUsingHRTFSpatializer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 284 · prototype

```
bool Audio::FMixerSourceManager::IsUsingHRTFSpatializer(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180482)

<a id="sym-1180601"></a>

## Audio::FMixerSourceManager::NeedsSpeakerMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 285 · prototype

```
bool Audio::FMixerSourceManager::NeedsSpeakerMap(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180483)

<a id="sym-1180602"></a>

## Audio::FMixerSourceManager::ComputeNextBlockOfSamples

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 286 · prototype

```
void Audio::FMixerSourceManager::ComputeNextBlockOfSamples()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180523)

<a id="sym-1180603"></a>

## Audio::FMixerSourceManager::UpdateSourceState

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 287 · prototype

```
void Audio::FMixerSourceManager::UpdateSourceState()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180524)

<a id="sym-1180604"></a>

## Audio::FMixerSourceManager::ClearStoppingSounds

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 288 · prototype

```
void Audio::FMixerSourceManager::ClearStoppingSounds()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180525)

<a id="sym-1180605"></a>

## Audio::FMixerSourceManager::MixOutputBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 289 · prototype

```
void Audio::FMixerSourceManager::MixOutputBuffers(const int32 SourceId,int32 InNumOutputChannels,const float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage,uint32 InSubmixId,FAlignedFloatBuffer & ScratchBuffer,FAlignedFloatBuffer & OutWetBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180504)

<a id="sym-1180606"></a>

## Audio::FMixerSourceManager::RenderSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 290 · prototype

```
void Audio::FMixerSourceManager::RenderSource(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180505)

<a id="sym-1180607"></a>

## Audio::FMixerSourceManager::Get2DChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 294 · prototype

```
void Audio::FMixerSourceManager::Get2DChannelMap(const int32 SourceId,int32 InNumOutputChannels,Audio::FAlignedFloatBuffer & OutChannelMap)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180506)

Комментарий исходника

```
Retrieves a channel map for the given source ID for the given output channels
can be used even when a source is 3D if the source is doing any kind of bus sending or otherwise needs a channel map
```

<a id="sym-1180608"></a>

## Audio::FMixerSourceManager::GetEncodedOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 300 · prototype

```
const ISoundfieldAudioPacket * Audio::FMixerSourceManager::GetEncodedOutput(const int32 SourceId,const FSoundfieldEncodingKey & InKey) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180507)

Комментарий исходника

```
Called by a soundfield submix to get encoded audio.
If this source wasn't encoded (possibly because it is paused or finished playing),
this returns nullptr.
Returned nonnull pointers are only guaranteed to be valid on the audio mixer render thread.
```

<a id="sym-1180609"></a>

## Audio::FMixerSourceManager::GetListenerRotation

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 302 · prototype

```
const FQuat Audio::FMixerSourceManager::GetListenerRotation(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180508)

<a id="sym-1180610"></a>

## Audio::FMixerSourceManager::SetSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 304 · prototype

```
void Audio::FMixerSourceManager::SetSubmixSendInfo(const int32 SourceId,const FMixerSourceSubmixSend & SubmixSend)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180468)

<a id="sym-1180611"></a>

## Audio::FMixerSourceManager::ClearSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 305 · prototype

```
void Audio::FMixerSourceManager::ClearSubmixSendInfo(const int32 SourceId,const FMixerSourceSubmixSend & SubmixSend)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180470)

<a id="sym-1180612"></a>

## Audio::FMixerSourceManager::SetBusSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 307 · prototype

```
void Audio::FMixerSourceManager::SetBusSendInfo(const int32 SourceId,EBusSendType InAudioBusSendType,uint32 AudiobusId,float BusSendLevel,const FString & InBusName,const FSendFilterSettings & InFilter=FSendFilterSettings{})
```

[Разбор связанной реализации](symbols-1181.md#sym-1180472)

<a id="sym-1180613"></a>

## Audio::FMixerSourceManager::UpdateDeviceChannelCount

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 309 · prototype

```
void Audio::FMixerSourceManager::UpdateDeviceChannelCount(const int32 InNumOutputChannels)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180509)

<a id="sym-1180614"></a>

## Audio::FMixerSourceManager::UpdateSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 311 · prototype

```
void Audio::FMixerSourceManager::UpdateSourceEffectChain(const uint32 SourceEffectChainId,const TArray<FSourceEffectChainEntry> & SourceEffectChain,const bool bPlayEffectChainTails)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180511)

<a id="sym-1180615"></a>

## Audio::FMixerSourceManager::PauseSoundForQuantizationCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 315 · prototype

```
void Audio::FMixerSourceManager::PauseSoundForQuantizationCommand(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180513)

Комментарий исходника

```
Quantized event methods
```

<a id="sym-1180616"></a>

## Audio::FMixerSourceManager::SetSubBufferDelayForSound

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 316 · prototype

```
void Audio::FMixerSourceManager::SetSubBufferDelayForSound(const int32 SourceId,const int32 FramesToDelay)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180514)

<a id="sym-1180617"></a>

## Audio::FMixerSourceManager::UnPauseSoundForQuantizationCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 317 · prototype

```
void Audio::FMixerSourceManager::UnPauseSoundForQuantizationCommand(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180515)

<a id="sym-1180618"></a>

## Audio::FMixerSourceManager::GetPreDistanceAttenuationBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 320 · prototype

```
const float * Audio::FMixerSourceManager::GetPreDistanceAttenuationBuffer(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180516)

Комментарий исходника

```
Buffer getters
```

<a id="sym-1180619"></a>

## Audio::FMixerSourceManager::GetPostDistanceAttenuationBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 321 · prototype

```
const float * Audio::FMixerSourceManager::GetPostDistanceAttenuationBuffer(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180517)

<a id="sym-1180620"></a>

## Audio::FMixerSourceManager::GetPreEffectBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 322 · prototype

```
const float * Audio::FMixerSourceManager::GetPreEffectBuffer(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180518)

<a id="sym-1180621"></a>

## Audio::FMixerSourceManager::GetPreviousSourceBusBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 323 · prototype

```
const float * Audio::FMixerSourceManager::GetPreviousSourceBusBuffer(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180519)

<a id="sym-1180622"></a>

## Audio::FMixerSourceManager::GetPreviousAudioBusBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 324 · prototype

```
const float * Audio::FMixerSourceManager::GetPreviousAudioBusBuffer(const int32 AudioBusId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180520)

<a id="sym-1180623"></a>

## Audio::FMixerSourceManager::GetNumChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 325 · prototype

```
int32 Audio::FMixerSourceManager::GetNumChannels(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180521)

<a id="sym-1180624"></a>

## Audio::FMixerSourceManager::GetNumOutputFrames

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 326 · function

```
int32 Audio::FMixerSourceManager::GetNumOutputFrames() const
```

AST · строки 326–326

```
326 Возвращает NumOutputFrames
```

<a id="sym-1180625"></a>

## Audio::FMixerSourceManager::IsSourceBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 327 · prototype

```
bool Audio::FMixerSourceManager::IsSourceBus(const int32 SourceId) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180522)

<a id="sym-1180626"></a>

## Audio::FMixerSourceManager::PumpCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 328 · prototype

```
void Audio::FMixerSourceManager::PumpCommandQueue()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180529)

<a id="sym-1180627"></a>

## Audio::FMixerSourceManager::UpdatePendingReleaseData

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 329 · prototype

```
void Audio::FMixerSourceManager::UpdatePendingReleaseData(bool bForceWait=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180531)

<a id="sym-1180628"></a>

## Audio::FMixerSourceManager::FlushCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 330 · prototype

```
void Audio::FMixerSourceManager::FlushCommandQueue(bool bPumpCommandQueue=false,bool bSkipWaitForRenderThread=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180530)

<a id="sym-1180629"></a>

## Audio::FMixerSourceManager::AudioMixerThreadMPSCCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 333 · prototype

```
void Audio::FMixerSourceManager::AudioMixerThreadMPSCCommand(TFunction<void ()> && InCommand,const char * InDebugString=nullptr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180527)

Комментарий исходника

```
Pushes a TFUnction command into an MPSC queue from an arbitrary thread to the audio render thread
```

<a id="sym-1180630"></a>

## Audio::FMixerSourceManager::AddPendingAudioBusConnection

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 335 · function

```
void Audio::FMixerSourceManager::AddPendingAudioBusConnection(FAudioBusKey AudioBusKey,int32 NumChannels,bool bIsAutomatic,FPatchInput PatchInput,uint32 WaveInstancePlayOrder=INDEX_NONE,const uint64 InstanceID=0u)
```

AST с фрагментами · строки 335–347

```
337 Вызывает PendingAudioBusConnections.Enqueue(FPendingAudioBusConnection{ FPendingAudioBusConnection::FPatchVariant(TInPlaceType<FPatchInput>() , MoveTemp(PatchInput)) , MoveTemp(AudioBusKey) , NumChannels , bIsAutomatic , WaveInstancePlayOrder #if UE_AUDIO_PROFILERTRACE_ENABLED , InstanceID #endif // UE_AUDIO_PROFILERTRACE_ENABLED })
```

<a id="sym-1180631"></a>

## Audio::FMixerSourceManager::AddPendingAudioBusConnection

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 349 · function

```
void Audio::FMixerSourceManager::AddPendingAudioBusConnection(FAudioBusKey AudioBusKey,int32 NumChannels,bool bIsAutomatic,FPatchOutputStrongPtr PatchOutputStrongPtr,uint32 WaveInstancePlayOrder=INDEX_NONE,const uint64 InstanceID=0u)
```

AST с фрагментами · строки 349–361

```
351 Вызывает PendingAudioBusConnections.Enqueue(FPendingAudioBusConnection{ FPendingAudioBusConnection::FPatchVariant(TInPlaceType<FPatchOutputStrongPtr>() , MoveTemp(PatchOutputStrongPtr)) , MoveTemp(AudioBusKey) , NumChannels , bIsAutomatic , WaveInstancePlayOrder #if UE_AUDIO_PROFILERTRACE_ENABLED , InstanceID #endif // UE_AUDIO_PROFILERTRACE_ENABLED })
```

<a id="sym-1180632"></a>

## Audio::FMixerSourceManager::UseRenderScheduler

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 363 · function

```
bool Audio::FMixerSourceManager::UseRenderScheduler() const
```

Возвращает результат MixerDevice->UseRenderScheduler без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает MixerDevice->UseRenderScheduler()
```

<a id="sym-1180633"></a>

## Audio::FMixerSourceManager::GetRenderScheduler

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 368 · function

```
FAudioRenderScheduler & Audio::FMixerSourceManager::GetRenderScheduler() const
```

Возвращает результат MixerDevice->GetRenderScheduler без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 368–371

```
370 Возвращает MixerDevice->GetRenderScheduler()
```

<a id="sym-1180634"></a>

## Audio::FMixerSourceManager::CheckAndResetHardwareCallbackStallFlag

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 373 · function

```
const bool Audio::FMixerSourceManager::CheckAndResetHardwareCallbackStallFlag()
```

AST · строки 373–378

```
375 Объявляет — bool bShouldResetTemp = bShouldResetHardwareCallback;
376 Записывает в bShouldResetHardwareCallback значение false
377 Возвращает bShouldResetTemp
```

<a id="sym-1180635"></a>

## Audio::FMixerSourceManager::AllocateGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 380 · prototype

```
int32 Audio::FMixerSourceManager::AllocateGeneratorSource(ISoundGeneratorRef InGenerator)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180539)

<a id="sym-1180636"></a>

## Audio::FMixerSourceManager::IsGeneratorSourceDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 381 · prototype

```
bool Audio::FMixerSourceManager::IsGeneratorSourceDone(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180548)

<a id="sym-1180637"></a>

## Audio::FMixerSourceManager::FreeGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 382 · prototype

```
void Audio::FMixerSourceManager::FreeGeneratorSource(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180542)

<a id="sym-1180638"></a>

## Audio::FMixerSourceManager::PlayGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 383 · prototype

```
void Audio::FMixerSourceManager::PlayGeneratorSource(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180544)

<a id="sym-1180639"></a>

## Audio::FMixerSourceManager::StopGeneratorSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 384 · prototype

```
void Audio::FMixerSourceManager::StopGeneratorSource(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180546)

<a id="sym-1180640"></a>

## Audio::FMixerSourceManager::ReleaseSource

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 389 · prototype

```
void Audio::FMixerSourceManager::ReleaseSource(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180405)

<a id="sym-1180641"></a>

## Audio::FMixerSourceManager::BuildSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 390 · prototype

```
void Audio::FMixerSourceManager::BuildSourceEffectChain(const int32 SourceId,FSoundEffectSourceInitData & InitData,const TArray<FSourceEffectChainEntry> & SourceEffectChain,TArray<TSoundEffectSourcePtr> & OutSourceEffects)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180406)

<a id="sym-1180642"></a>

## Audio::FMixerSourceManager::ResetSourceEffectChain

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 391 · prototype

```
void Audio::FMixerSourceManager::ResetSourceEffectChain(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180407)

<a id="sym-1180643"></a>

## Audio::FMixerSourceManager::SetSourceDone

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 392 · prototype

```
void Audio::FMixerSourceManager::SetSourceDone(const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180526)

<a id="sym-1180644"></a>

## Audio::FMixerSourceManager::GenerateSourceAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 394 · prototype

```
void Audio::FMixerSourceManager::GenerateSourceAudio(const bool bGenerateBuses)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180501)

<a id="sym-1180645"></a>

## Audio::FMixerSourceManager::GenerateSourceAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 395 · prototype

```
void Audio::FMixerSourceManager::GenerateSourceAudio(const bool bGenerateBuses,const int32 SourceIdStart,const int32 SourceIdEnd)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180500)

<a id="sym-1180646"></a>

## Audio::FMixerSourceManager::ComputeSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 397 · prototype

```
void Audio::FMixerSourceManager::ComputeSourceBuffer(const bool bGenerateBuses,const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180484)

<a id="sym-1180647"></a>

## Audio::FMixerSourceManager::ComputePostSourceEffectBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 398 · prototype

```
void Audio::FMixerSourceManager::ComputePostSourceEffectBuffer(const bool bGenerateBuses,const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180498)

<a id="sym-1180648"></a>

## Audio::FMixerSourceManager::ComputeOutputBuffers

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 399 · prototype

```
void Audio::FMixerSourceManager::ComputeOutputBuffers(const bool bGenerateBuses,const int32 SourceId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180499)

<a id="sym-1180649"></a>

## Audio::FMixerSourceManager::ConnectBusPatches

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 401 · prototype

```
void Audio::FMixerSourceManager::ConnectBusPatches()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180485)

<a id="sym-1180650"></a>

## Audio::FMixerSourceManager::ComputeBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 402 · prototype

```
void Audio::FMixerSourceManager::ComputeBuses()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180486)

<a id="sym-1180651"></a>

## Audio::FMixerSourceManager::UpdateBuses

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 403 · prototype

```
void Audio::FMixerSourceManager::UpdateBuses()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180487)

<a id="sym-1180652"></a>

## Audio::FMixerSourceManager::AddBusPatchDependency

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 404 · prototype

```
void Audio::FMixerSourceManager::AddBusPatchDependency(const uint32 WaveInstancePlayOrder,const FAudioRenderStepId FirstStep,const FAudioRenderStepId SecondStep)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180488)

<a id="sym-1180653"></a>

## Audio::FMixerSourceManager::RemoveBusPatchDependencies

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 405 · prototype

```
void Audio::FMixerSourceManager::RemoveBusPatchDependencies(const uint32 WaveInstancePlayOrder)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180489)

<a id="sym-1180654"></a>

## Audio::FMixerSourceManager::GetFloatCompareTolerance

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 407 · prototype

```
float Audio::FMixerSourceManager::GetFloatCompareTolerance() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180490)

<a id="sym-1180655"></a>

## Audio::FMixerSourceManager::GetCommandQueueFillPercentage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 408 · prototype

```
float Audio::FMixerSourceManager::GetCommandQueueFillPercentage() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180491)

<a id="sym-1180656"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::FAudioMixerThreadCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 413 · prototype

```
Audio::FMixerSourceManager::FAudioMixerThreadCommand::FAudioMixerThreadCommand()
```

Явное объявление · строки 413–413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1180657"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::FAudioMixerThreadCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 414 · prototype

```
Audio::FMixerSourceManager::FAudioMixerThreadCommand::FAudioMixerThreadCommand(TFunction<void ()> && InFunction,const char * InDebugString,bool bInDeferExecution=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180492)

<a id="sym-1180658"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::operator ()

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 417 · prototype

```
void Audio::FMixerSourceManager::FAudioMixerThreadCommand::operator ()() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180493)

Комментарий исходника

```
function-call operator
```

<a id="sym-1180659"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetSafeDebugString

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 432 · prototype

```
FString Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetSafeDebugString() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180494)

<a id="sym-1180660"></a>

## Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetExecuteTimeInSeconds

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 433 · prototype

```
float Audio::FMixerSourceManager::FAudioMixerThreadCommand::GetExecuteTimeInSeconds() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180495)

<a id="sym-1180661"></a>

## Audio::FMixerSourceManager::AudioMixerThreadCommand

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 436 · prototype

```
void Audio::FMixerSourceManager::AudioMixerThreadCommand(TFunction<void ()> && InFunction,const char * InDebugString=nullptr,bool bInDeferExecution=false)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180528)

<a id="sym-1180662"></a>

## Audio::FMixerSourceManager::FSourceInfo::FSourceInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 475 · function

```
Audio::FMixerSourceManager::FSourceInfo::FSourceInfo()
```

AST · строки 475–475

```
475 Инициализирует — : Resampler(1 /* NumChannels */)
475 Пустое тело функции.
```

<a id="sym-1180663"></a>

## Audio::FMixerSourceManager::FSourceInfo::~FSourceInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 476 · prototype

```
Audio::FMixerSourceManager::FSourceInfo::~FSourceInfo()
```

Явное объявление · строки 476–476

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1180664"></a>

## Audio::FMixerSourceManager::FSourceInfo::ResetModulators

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 610 · function

```
void Audio::FMixerSourceManager::FSourceInfo::ResetModulators(const Audio::FDeviceId InDeviceId)
```

AST · строки 610–621

```
612 Вызывает VolumeModulation.Init(InDeviceId, FName("Volume"), false /* bInIsBuffered */, true /* bInValueLinear */)
613 Вызывает PitchModulation.Init(InDeviceId, FName("Pitch"))
614 Вызывает HighpassModulation.Init(InDeviceId, FName("HPFCutoffFrequency"))
615 Вызывает LowpassModulation.Init(InDeviceId, FName("LPFCutoffFrequency"))
617 Записывает в VolumeModulationBase значение 0.0f
618 Записывает в PitchModulationBase значение 0.0f
619 Записывает в HighpassModulationBase значение MIN_FILTER_FREQUENCY
620 Записывает в LowpassModulationBase значение MAX_FILTER_FREQUENCY
```

<a id="sym-1180665"></a>

## Audio::FMixerSourceManager::FSourceInfo::IsRenderingToSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 624 · prototype

```
bool Audio::FMixerSourceManager::FSourceInfo::IsRenderingToSubmixes() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180532)

Комментарий исходника

```
Helper function for determining if OutputToBusOnly is enabled
```

<a id="sym-1180666"></a>

## Audio::FMixerSourceManager::FSourceInfo::GetDebugName

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 630 · function

```
FString Audio::FMixerSourceManager::FSourceInfo::GetDebugName() const
```

AST · строки 630–638

```
632 Ветка препроцессора — #if AUDIO_MIXER_ENABLE_DEBUG_MODE
633   Возвращает DebugName
634   Ветка препроцессора — #else
635     Возвращает {}
```

<a id="sym-1180667"></a>

## Audio::FMixerSourceManager::FSourceInfo::GetCurrentAudioChunkNumFrames

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 641 · function

```
int32 Audio::FMixerSourceManager::FSourceInfo::GetCurrentAudioChunkNumFrames() const
```

AST · строки 641–652

```
643 Если (CurrentPCMBuffer)
645   Вызывает check(NumInputChannels != 0)
646   Возвращает CurrentPCMBuffer->Num() / NumInputChannels
648 Иначе
650   Возвращает 0
```

<a id="sym-1180668"></a>

## Audio::FMixerSourceManager::FSourceInfo::DoRenderStep

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 654 · prototype

```
void Audio::FMixerSourceManager::FSourceInfo::DoRenderStep()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180549)

<a id="sym-1180669"></a>

## Audio::FMixerSourceManager::FSourceInfo::GetRenderStepName

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 655 · prototype

```
const TCHAR * Audio::FMixerSourceManager::FSourceInfo::GetRenderStepName()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180550)

<a id="sym-1180670"></a>

## Audio::FMixerSourceManager::ApplyDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 658 · prototype

```
void Audio::FMixerSourceManager::ApplyDistanceAttenuation(FSourceInfo & InSourceInfo,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180496)

<a id="sym-1180671"></a>

## Audio::FMixerSourceManager::ComputePluginAudio

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 659 · prototype

```
void Audio::FMixerSourceManager::ComputePluginAudio(FSourceInfo & InSourceInfo,FMixerSourceSubmixOutputBuffer & InSourceSubmixOutputBuffer,int32 SourceId,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180497)

<a id="sym-1180672"></a>

## Audio::FMixerSourceManager::DoStallDiagnostics

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 662 · prototype

```
void Audio::FMixerSourceManager::DoStallDiagnostics()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180533)

Комментарий исходника

```
Hang/crash diagnostics.
```

<a id="sym-1180673"></a>

## Audio::FMixerSourceManager::LogRenderThreadStall

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 664 · prototype

```
void Audio::FMixerSourceManager::LogRenderThreadStall()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180534)

<a id="sym-1180674"></a>

## Audio::FMixerSourceManager::LogInflightAsyncTasks

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 665 · prototype

```
void Audio::FMixerSourceManager::LogInflightAsyncTasks()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180535)

<a id="sym-1180675"></a>

## Audio::FMixerSourceManager::LogCallstacks

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 666 · prototype

```
void Audio::FMixerSourceManager::LogCallstacks()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180536)

<a id="sym-1180676"></a>

## Audio::FMixerSourceManager::LogCallstack

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 667 · prototype

```
void Audio::FMixerSourceManager::LogCallstack(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180538)

<a id="sym-1180677"></a>

## Audio::FMixerSourceManager::FindOrAddAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 669 · prototype

```
TSharedRef<FMixerAudioBus> Audio::FMixerSourceManager::FindOrAddAudioBus(const FAudioBusKey BusKey,const int32 InNumChannels,const bool bIsAutomatic,bool * bOutAlreadyExisted=nullptr)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180537)

<a id="sym-1180678"></a>

## Audio::FMixerSourceManager::OnTraceStarted

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 672 · prototype

```
void Audio::FMixerSourceManager::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180376)

<a id="sym-1180679"></a>

## Audio::FMixerSourceManager::OnTraceStopped

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 673 · prototype

```
void Audio::FMixerSourceManager::OnTraceStopped(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180377)

<a id="sym-1180680"></a>

## Audio::FMixerSourceManager::RegisterAudioBusEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 675 · prototype

```
void Audio::FMixerSourceManager::RegisterAudioBusEnvelopeFollowerCVars()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180380)

<a id="sym-1180681"></a>

## Audio::FMixerSourceManager::UnregisterAudioBusEnvelopeFollowerCVars

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 676 · prototype

```
void Audio::FMixerSourceManager::UnregisterAudioBusEnvelopeFollowerCVars()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180381)

<a id="sym-1180682"></a>

## Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 678 · prototype

```
void Audio::FMixerSourceManager::OnStartAudioBusEnvelopeFollowerCVarChanged(IConsoleVariable * InStartAudioBusEnvelopeFollowerCVar)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180382)

<a id="sym-1180683"></a>

## Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 679 · prototype

```
void Audio::FMixerSourceManager::OnStopAudioBusEnvelopeFollowerCVarChanged(IConsoleVariable * InStopAudioBusEnvelopeFollowerCVar)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180385)

<a id="sym-1180684"></a>

## Audio::FMixerSourceManager::StartAudioBusEnvelopeFollowerFromCVar

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 681 · prototype

```
void Audio::FMixerSourceManager::StartAudioBusEnvelopeFollowerFromCVar(const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180388)

<a id="sym-1180685"></a>

## Audio::FMixerSourceManager::StopAudioBusEnvelopeFollowerFromCVar

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 682 · prototype

```
void Audio::FMixerSourceManager::StopAudioBusEnvelopeFollowerFromCVar(const uint32 InAudioBusId)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180389)

<a id="sym-1180686"></a>

## Audio::FMixerSourceManager::AutomaticallyStartAudioBusEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 684 · prototype

```
void Audio::FMixerSourceManager::AutomaticallyStartAudioBusEnvelopeFollower(const FAudioBusKey & InAudioBusKey,const TSharedPtr<FMixerAudioBus> & InAudioBus)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180390)

<a id="sym-1180687"></a>

## Audio::FMixerSourceManager::StopAutoAudioBusEnvelopeFollower

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 685 · prototype

```
void Audio::FMixerSourceManager::StopAutoAudioBusEnvelopeFollower(const uint32 InAudioBusId,FMixerAudioBus & InAudioBus)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180391)

<a id="sym-1180688"></a>

## Audio::FMixerSourceManager::TraceSourceToSubmixSendMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 687 · prototype

```
void Audio::FMixerSourceManager::TraceSourceToSubmixSendMessage(const FSourceInfo & SourceInfo) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180392)

<a id="sym-1180689"></a>

## Audio::FMixerSourceManager::TraceSourceToBusSendMessage

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 688 · prototype

```
void Audio::FMixerSourceManager::TraceSourceToBusSendMessage(const uint32 SourceId,const FSourceInfo & SourceInfo) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180393)

<a id="sym-1180690"></a>

## Audio::FMixerSourceManager::ResolvePlayOrder

Source/Runtime/AudioMixer/Private/AudioMixerSourceManager.h, строка 690 · prototype

```
uint32 Audio::FMixerSourceManager::ResolvePlayOrder(const FPendingAudioBusConnection & Connection) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180395)

<a id="sym-1180691"></a>

## Audio::ConvertCartesianToSpherical

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 13 · function

```
void Audio::ConvertCartesianToSpherical(const FVector & InVector,float & OutAzimuth,float & OutElevation,float & OutRadius)
```

AST · строки 13–26

```
16 Объявляет — const float InX = -InVector.Z;
17 Объявляет — const float InY = InVector.X;
18 Объявляет — const float InZ = -InVector.Y;
21 Записывает в OutElevation значение FMath::Atan2(InY, InX)
24 Записывает в OutAzimuth значение FMath::Atan2(FMath::Sqrt(InX * InX + InY * InY), InZ)
25 Записывает в OutRadius значение InVector.Size()
```

<a id="sym-1180692"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FMixerSourceSubmixOutputBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 28 · function

```
Audio::FMixerSourceSubmixOutputBuffer::FMixerSourceSubmixOutputBuffer(FMixerDevice * InMixerDevice,uint32 InNumSourceChannels,uint32 InNumOutputChannels,uint32 InNumFrames)
```

AST · строки 28–45

```
29 Инициализирует — : PreAttenuationSourceBuffer(nullptr) , PostAttenuationSourceBuffer(nullptr) , SourceChannelMap(InNumSourceChannels, InNumOutputChannels) , NumSourceChannels(InNumSourceChannels) , NumFrames(InNumFrames) , NumOutputChannels(InNumOutputChannels) , MixerDevice(InMixerDevice) , bIsInitialDownmix(true) , bIs3D(false) , bIsVorbis(false)
40 Вызывает PreAttenuationOutputBuffer.Reset()
41 Вызывает PreAttenuationOutputBuffer.AddUninitialized(InNumFrames * InNumOutputChannels)
43 Вызывает PostAttenuationOutputBuffer.Reset()
44 Вызывает PostAttenuationOutputBuffer.AddUninitialized(InNumFrames * InNumOutputChannels)
```

<a id="sym-1180693"></a>

## Audio::FMixerSourceSubmixOutputBuffer::~FMixerSourceSubmixOutputBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 47 · function

```
Audio::FMixerSourceSubmixOutputBuffer::~FMixerSourceSubmixOutputBuffer()
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-1180694"></a>

## Audio::FMixerSourceSubmixOutputBuffer::Reset

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 52 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::Reset(const FMixerSourceSubmixOutputBufferSettings & InInitSettings)
```

AST · строки 52–127

```
55 Записывает в bIs3D значение InInitSettings.bIs3D
56 Записывает в bIsVorbis значение InInitSettings.bIsVorbis
59 Записывает в NumOutputChannels значение InInitSettings.NumOutputChannels
60 Записывает в NumSourceChannels значение InInitSettings.NumSourceChannels
63 Вызывает SourceChannelMap.Reset(NumSourceChannels, NumOutputChannels)
66 Вызывает PreAttenuationOutputBuffer.Reset()
67 Вызывает PreAttenuationOutputBuffer.AddUninitialized(NumFrames * NumOutputChannels)
69 Вызывает PostAttenuationOutputBuffer.Reset()
70 Вызывает PostAttenuationOutputBuffer.AddUninitialized(NumFrames * NumOutputChannels)
73 Записывает в PostAttenuationSourceBuffer значение nullptr
74 Записывает в PreAttenuationSourceBuffer значение nullptr
77 Вызывает EncodedSoundfieldDownmixes.Reset()
78 Вызывает SoundfieldDecoder.Reset()
79 Записывает в bIsInitialDownmix значение true
82 Если (InInitSettings.bIsSoundfield)
84   Записывает в SoundfieldDecoder значение CreateDefaultSourceAmbisonicsDecoder(MixerDevice)
88 Перебор — for (const FMixerSubmixPtr& SoundfieldSubmixPtr : InInitSettings.SoundfieldSubmixSends)
91   Объявляет — FSoundfieldEncodingKey EncodingKey = SoundfieldSubmixPtr->GetKeyForSubmixEncoding();
94   Объявляет — FSoundfieldData& SoundfieldData = EncodedSoundfieldDownmixes.FindOrAdd(EncodingKey);
97   Объявляет — ISoundfieldFactory* Factory = SoundfieldSubmixPtr->GetSoundfieldFactory();
98   Вызывает check(Factory)
100   Объявляет — FAudioPluginInitializationParams PluginInitParams = SoundfieldSubmixPtr->GetInitializationParamsForSoundfieldStream();
101   Записывает в PluginInitParams.NumOutputChannels значение NumSourceChannels
103   Записывает в SoundfieldData.EncoderSettings значение SoundfieldSubmixPtr->GetSoundfieldSettings().Duplicate()
106   Если (InInitSettings.bIsSoundfield)
108     Если (Factory->GetSoundfieldFormatName() == GetUnrealAmbisonicsFormatName())
110       Записывает в SoundfieldData.bIsUnrealAmbisonicsSubmix значение true
112     Иначе
112       Если (Factory->CanTranscodeFromSoundfieldFormat(GetUnrealAmbisonicsFormatName(), GetAmbisonicsSourceDefaultSettings()))
114         Записывает в SoundfieldData.SoundfieldTranscoder значение Factory->CreateTranscoderStream(GetUnrealAmbisonicsFormatName(), GetAmbisonicsSourceDefaultSettings(), Factory->GetSoundfieldFormatName(), *SoundfieldData.EncoderSettings, PluginInitParams)
117   Иначе
119     Вызывает check(SoundfieldData.EncoderSettings.IsValid())
121     Записывает в SoundfieldData.SoundfieldEncoder значение Factory->CreateEncoderStream(PluginInitParams, *SoundfieldData.EncoderSettings)
125   Записывает в SoundfieldData.EncodedPacket значение Factory->CreateEmptyPacket()
```

<a id="sym-1180695"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetNumOutputChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 129 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::SetNumOutputChannels(uint32 InNumOutputChannels)
```

AST · строки 129–140

```
131 Записывает в NumOutputChannels значение InNumOutputChannels
133 Вызывает SourceChannelMap.Reset(NumSourceChannels, NumOutputChannels)
135 Вызывает PreAttenuationOutputBuffer.Reset()
136 Вызывает PreAttenuationOutputBuffer.AddUninitialized(NumFrames * NumOutputChannels)
138 Вызывает PostAttenuationOutputBuffer.Reset()
139 Вызывает PostAttenuationOutputBuffer.AddUninitialized(NumFrames * NumOutputChannels)
```

<a id="sym-1180696"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 142 · function

```
bool Audio::FMixerSourceSubmixOutputBuffer::SetChannelMap(const FAlignedFloatBuffer & InChannelMap,bool bInIsCenterChannelOnly)
```

AST · строки 142–172

```
144 Объявляет — bool bNeedsNewChannelMap = false;
147 Объявляет — const uint32 ChannelMapSize = SourceChannelMap.CopySize / sizeof(float);
149 Если (InChannelMap.Num() != ChannelMapSize)
151   Объявляет — FAlignedFloatBuffer NewChannelMap;
153   Если (bIs3D)
155     Вызывает NewChannelMap.AddZeroed(ChannelMapSize)
156     Записывает в bNeedsNewChannelMap значение true
158   Иначе
160     Объявляет — const uint32 ChannelMapOutputChannels = ChannelMapSize / NumSourceChannels;
161     Вызывает FMixerDevice::Get2DChannelMap(bIsVorbis, NumSourceChannels, ChannelMapOutputChannels, bInIsCenterChannelOnly, NewChannelMap)
164   Вызывает SourceChannelMap.SetChannelMap(NewChannelMap.GetData())
166 Иначе
168   Вызывает SourceChannelMap.SetChannelMap(InChannelMap.GetData())
171 Возвращает bNeedsNewChannelMap
```

<a id="sym-1180697"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetPreAttenuationSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 174 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::SetPreAttenuationSourceBuffer(FAlignedFloatBuffer * InPreAttenuationSourceBuffer)
```

Выполняет присваивание PreAttenuationSourceBuffer из InPreAttenuationSourceBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в PreAttenuationSourceBuffer значение InPreAttenuationSourceBuffer
```

<a id="sym-1180698"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetPostAttenuationSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 179 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::SetPostAttenuationSourceBuffer(FAlignedFloatBuffer * InPostAttenuationSourceBuffer)
```

Выполняет присваивание PostAttenuationSourceBuffer из InPostAttenuationSourceBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в PostAttenuationSourceBuffer значение InPostAttenuationSourceBuffer
```

<a id="sym-1180699"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 184 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput(const FSpatializationParams & InSpatParams)
```

AST · строки 184–211

```
187 Если (!PostAttenuationSourceBuffer && !PreAttenuationSourceBuffer)
189   Завершает вызов без значения
193 Записывает в SoundfieldPositionalData.Rotation значение InSpatParams.ListenerOrientation
194 Записывает в SoundSourceRotation значение InSpatParams.EmitterWorldRotation
196 Если (bIs3D && !bIsInitialDownmix)
198   Вызывает ComputeOutput3D()
200 Иначе
202   Вызывает ComputeOutput2D()
203   Записывает в bIsInitialDownmix значение false
207 Если (EncodedSoundfieldDownmixes.Num())
209   Вызывает EncodeToSoundfieldFormats(InSpatParams)
```

<a id="sym-1180700"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 213 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D(FAlignedFloatBuffer & InSourceBuffer,FAlignedFloatBuffer & OutSourceBuffer)
```

AST · строки 213–281

```
215 Если (SoundfieldDecoder.IsValid())
217   Объявляет — FAmbisonicsSoundfieldBuffer SoundfieldBuffer;
218   Записывает в SoundfieldBuffer.AudioBuffer значение MoveTemp(InSourceBuffer)
219   Записывает в SoundfieldBuffer.NumChannels значение NumSourceChannels
220   Записывает в SoundfieldBuffer.PreviousRotation значение SoundfieldBuffer.Rotation
221   Записывает в SoundfieldBuffer.Rotation значение SoundSourceRotation
223   Записывает в SoundfieldPositionalData.NumChannels значение NumOutputChannels
224   Записывает в SoundfieldPositionalData.ChannelPositions значение MixerDevice->GetDefaultPositionMap(NumOutputChannels)
226   Объявляет — FSoundfieldDecoderInputData SoundfieldDecoderInputData = { SoundfieldBuffer, SoundfieldPositionalData, static_cast<int32>(InSourceBuffer.Num() / NumSourceChannels), MixerDevice->GetSampleRate() };
234   Объявляет — FSoundfieldDecoderOutputData SoundFieldDecoderOutputData = { OutSourceBuffer };
236   Вызывает SoundfieldDecoder->Decode(SoundfieldDecoderInputData, SoundFieldDecoderOutputData)
238   Записывает в InSourceBuffer значение MoveTemp(SoundfieldBuffer.AudioBuffer)
240 Иначе
240   Если (NumSourceChannels == 1)
242     Выбор ветви — switch (NumOutputChannels)
244       Ветка 8
245         Вызывает MixMonoTo8ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
246         Выходит из ближайшего цикла или switch — break;
247       Ветка 6
248         Вызывает MixMonoTo6ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
249         Выходит из ближайшего цикла или switch — break;
250       Ветка 4
251         Вызывает MixMonoTo4ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
252         Выходит из ближайшего цикла или switch — break;
253       Ветка 2
254         Вызывает MixMonoTo2ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
255         Выходит из ближайшего цикла или switch — break;
259   Иначе
259     Если (NumSourceChannels == 2)
261       Выбор ветви — switch (NumOutputChannels)
263         Ветка 8
264           Вызывает Mix2ChannelsTo8ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
265           Выходит из ближайшего цикла или switch — break;
266         Ветка 6
267           Вызывает Mix2ChannelsTo6ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
268           Выходит из ближайшего цикла или switch — break;
269         Ветка 4
270           Вызывает Mix2ChannelsTo4ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
271           Выходит из ближайшего цикла или switch — break;
272         Ветка 2
273           Вызывает Mix2ChannelsTo2ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
274           Выходит из ближайшего цикла или switch — break;
277     Иначе
279       Вызывает DownmixBuffer(NumSourceChannels, NumOutputChannels, InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelStartGains, SourceChannelMap.ChannelDestinationGains)
```

<a id="sym-1180701"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 283 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D()
```

AST · строки 283–299

```
287 Если (PreAttenuationSourceBuffer)
289   Вызывает ComputeOutput3D(*PreAttenuationSourceBuffer, PreAttenuationOutputBuffer)
292 Если (PostAttenuationSourceBuffer)
294   Вызывает ComputeOutput3D(*PostAttenuationSourceBuffer, PostAttenuationOutputBuffer)
298 Вызывает SourceChannelMap.CopyDestinationToStart()
```

<a id="sym-1180702"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 301 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D(FAlignedFloatBuffer & InSourceBuffer,FAlignedFloatBuffer & OutSourceBuffer)
```

AST · строки 301–370

```
304 Если (SoundfieldDecoder.IsValid())
306   Объявляет — FAmbisonicsSoundfieldBuffer SoundfieldBuffer;
307   Записывает в SoundfieldBuffer.AudioBuffer значение MoveTemp(InSourceBuffer)
308   Записывает в SoundfieldBuffer.NumChannels значение NumSourceChannels
309   Записывает в SoundfieldBuffer.PreviousRotation значение SoundfieldBuffer.Rotation
310   Записывает в SoundfieldBuffer.Rotation значение SoundSourceRotation
312   Записывает в SoundfieldPositionalData.NumChannels значение NumOutputChannels
313   Записывает в SoundfieldPositionalData.ChannelPositions значение MixerDevice->GetDefaultPositionMap(NumOutputChannels)
315   Объявляет — FSoundfieldDecoderInputData SoundfieldDecoderInputData = { SoundfieldBuffer, SoundfieldPositionalData, static_cast<int32>(InSourceBuffer.Num() / NumSourceChannels), MixerDevice->GetSampleRate() };
323   Объявляет — FSoundfieldDecoderOutputData SoundfieldDecoderOutputData = { OutSourceBuffer };
325   Вызывает SoundfieldDecoder->Decode(SoundfieldDecoderInputData, SoundfieldDecoderOutputData)
328   Записывает в InSourceBuffer значение MoveTemp(SoundfieldBuffer.AudioBuffer)
330 Иначе
330   Если (NumSourceChannels == 1)
332     Выбор ветви — switch (NumOutputChannels)
334       Ветка 8
335         Вызывает Audio::MixMonoTo8ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
336         Выходит из ближайшего цикла или switch — break;
337       Ветка 6
338         Вызывает Audio::MixMonoTo6ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
339         Выходит из ближайшего цикла или switch — break;
340       Ветка 4
341         Вызывает Audio::MixMonoTo4ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
342         Выходит из ближайшего цикла или switch — break;
343       Ветка 2
344         Вызывает Audio::MixMonoTo2ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
345         Выходит из ближайшего цикла или switch — break;
348   Иначе
348     Если (NumSourceChannels == 2)
350       Выбор ветви — switch (NumOutputChannels)
352         Ветка 8
353           Вызывает Audio::Mix2ChannelsTo8ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
354           Выходит из ближайшего цикла или switch — break;
355         Ветка 6
356           Вызывает Audio::Mix2ChannelsTo6ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
357           Выходит из ближайшего цикла или switch — break;
358         Ветка 4
359           Вызывает Audio::Mix2ChannelsTo4ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
360           Выходит из ближайшего цикла или switch — break;
361         Ветка 2
362           Вызывает Audio::Mix2ChannelsTo2ChannelsFast(InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
363           Выходит из ближайшего цикла или switch — break;
366     Иначе
368       Вызывает Audio::DownmixBuffer(NumSourceChannels, NumOutputChannels, InSourceBuffer, OutSourceBuffer, SourceChannelMap.ChannelDestinationGains)
```

<a id="sym-1180703"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 372 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D()
```

AST · строки 372–383

```
374 Если (PreAttenuationSourceBuffer)
376   Вызывает ComputeOutput2D(*PreAttenuationSourceBuffer, PreAttenuationOutputBuffer)
379 Если (PostAttenuationSourceBuffer)
381   Вызывает ComputeOutput2D(*PostAttenuationSourceBuffer, PostAttenuationOutputBuffer)
```

<a id="sym-1180704"></a>

## Audio::FMixerSourceSubmixOutputBuffer::EncodeToSoundfieldFormats

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 385 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::EncodeToSoundfieldFormats(const FSpatializationParams & InSpatParams)
```

AST · строки 385–448

```
387 Вызывает check(MixerDevice)
389 Записывает в SoundfieldPositionalData.NumChannels значение NumSourceChannels
392 Записывает в SoundfieldPositionalData.Rotation значение InSpatParams.EmitterWorldRotation
394 Вызывает InputChannelPositions.Reset()
396 Если (bIs3D)
398   Если (NumSourceChannels == 1)
400     Объявляет — FChannelPositionInfo ChannelPosition;
401     Записывает в ChannelPosition.Channel значение EAudioMixerChannel::FrontCenter
402     Вызывает ConvertCartesianToSpherical(InSpatParams.EmitterPosition, ChannelPosition.Azimuth, ChannelPosition.Elevation, ChannelPosition.Radius)
404     Записывает в ChannelPosition.Radius значение InSpatParams.Distance
405     Вызывает InputChannelPositions.Add(ChannelPosition)
407     Записывает в SoundfieldPositionalData.ChannelPositions значение &InputChannelPositions
409   Иначе
409     Если (NumSourceChannels == 2)
411       Объявляет — FChannelPositionInfo LeftChannelPosition;
412       Записывает в LeftChannelPosition.Channel значение EAudioMixerChannel::FrontLeft
413       Вызывает ConvertCartesianToSpherical(InSpatParams.LeftChannelPosition, LeftChannelPosition.Azimuth, LeftChannelPosition.Elevation, LeftChannelPosition.Radius)
415       Вызывает InputChannelPositions.Add(LeftChannelPosition)
417       Объявляет — FChannelPositionInfo RightChannelPosition;
418       Записывает в LeftChannelPosition.Channel значение EAudioMixerChannel::FrontRight
419       Вызывает ConvertCartesianToSpherical(InSpatParams.RightChannelPosition, RightChannelPosition.Azimuth, RightChannelPosition.Elevation, RightChannelPosition.Radius)
421       Вызывает InputChannelPositions.Add(RightChannelPosition)
423       Записывает в SoundfieldPositionalData.ChannelPositions значение &InputChannelPositions
428 Если (!InputChannelPositions.Num())
430   Записывает в SoundfieldPositionalData.ChannelPositions значение MixerDevice->GetDefaultPositionMap(NumSourceChannels)
434 Перебор — for (auto& Soundfield : EncodedSoundfieldDownmixes)
436   Объявляет — FSoundfieldData& SoundfieldData = Soundfield.Value;
438   Если (PreAttenuationSourceBuffer)
440     Вызывает EncodeSoundfield(SoundfieldData , *PreAttenuationSourceBuffer)
443   Если (PostAttenuationSourceBuffer)
445     Вызывает EncodeSoundfield(SoundfieldData, *PostAttenuationSourceBuffer)
```

<a id="sym-1180705"></a>

## Audio::FMixerSourceSubmixOutputBuffer::EncodeSoundfield

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 450 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::EncodeSoundfield(FSoundfieldData & InSoundfieldData,Audio::FAlignedFloatBuffer & InSourceBuffer)
```

AST · строки 450–491

```
452 Вызывает check(InSoundfieldData.EncoderSettings.IsValid())
453 Вызывает check(InSoundfieldData.EncodedPacket.IsValid())
455 Вызывает InSoundfieldData.EncodedPacket->Reset()
458 Если (InSoundfieldData.SoundfieldTranscoder)
460   Объявляет — FAmbisonicsSoundfieldBuffer SoundfieldBuffer;
461   Записывает в SoundfieldBuffer.AudioBuffer значение MoveTemp(InSourceBuffer)
462   Записывает в SoundfieldBuffer.NumChannels значение NumSourceChannels
463   Записывает в SoundfieldBuffer.PreviousRotation значение SoundfieldBuffer.Rotation
464   Записывает в SoundfieldBuffer.Rotation значение SoundSourceRotation
466   Вызывает InSoundfieldData.SoundfieldTranscoder->Transcode(SoundfieldBuffer, GetAmbisonicsSourceDefaultSettings(), *InSoundfieldData.EncodedPacket, *InSoundfieldData.EncoderSettings)
467   Записывает в InSourceBuffer значение MoveTemp(SoundfieldBuffer.AudioBuffer)
469 Иначе
469   Если (InSoundfieldData.SoundfieldEncoder)
471     Объявляет — FSoundfieldEncoderInputData SoundfieldEncoderInputData = { InSourceBuffer, static_cast<int32>(NumSourceChannels), *InSoundfieldData.EncoderSettings, SoundfieldPositionalData };
479     Вызывает InSoundfieldData.SoundfieldEncoder->Encode(SoundfieldEncoderInputData, *InSoundfieldData.EncodedPacket)
481   Иначе
481     Если (InSoundfieldData.bIsUnrealAmbisonicsSubmix)
483       Объявляет — FAmbisonicsSoundfieldBuffer& OutputPacket = DowncastSoundfieldRef<FAmbisonicsSoundfieldBuffer>(*InSoundfieldData.EncodedPacket);
486       Записывает в OutputPacket.AudioBuffer значение InSourceBuffer
487       Записывает в OutputPacket.NumChannels значение NumSourceChannels
488       Записывает в OutputPacket.PreviousRotation значение OutputPacket.Rotation
489       Записывает в OutputPacket.Rotation значение SoundSourceRotation
```

<a id="sym-1180706"></a>

## Audio::FMixerSourceSubmixOutputBuffer::MixOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 493 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::MixOutput(float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage,FAlignedFloatBuffer & OutMixedBuffer) const
```

AST · строки 493–503

```
495 Если (InSubmixSendStage == EMixerSourceSubmixSendStage::PostDistanceAttenuation)
497   Вызывает Audio::ArrayMixIn(PostAttenuationOutputBuffer, OutMixedBuffer, InSendLevel)
499 Иначе
501   Вызывает Audio::ArrayMixIn(PreAttenuationOutputBuffer, OutMixedBuffer, InSendLevel)
```

<a id="sym-1180707"></a>

## Audio::FMixerSourceSubmixOutputBuffer::MixOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 505 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::MixOutput(float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage,const FSendFilterSettings & InFilter,FInterpolatedLPF & InLpf,FInterpolatedHPF & InHpf,FAlignedFloatBuffer & ScratchBuffer,FAlignedFloatBuffer & OutMixedBuffer)
```

AST · строки 505–510

```
507 Объявляет — const FAlignedFloatBuffer& SrcBuffer = (InSubmixSendStage == EMixerSourceSubmixSendStage::PostDistanceAttenuation) ? PostAttenuationOutputBuffer : PreAttenuationOutputBuffer;
509 Вызывает Audio::ArrayFilterAndMixIn(SrcBuffer, OutMixedBuffer, InSendLevel, NumOutputChannels, InFilter.bEnableLPF, InFilter.LpfCutoff, InFilter.bEnableHPF, InFilter.HpfCutoff, InLpf, InHpf, ScratchBuffer)
```

<a id="sym-1180708"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetListenerRotation

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 512 · function

```
FQuat Audio::FMixerSourceSubmixOutputBuffer::GetListenerRotation() const
```

AST · строки 512–515

```
514 Возвращает SoundfieldPositionalData.Rotation
```

<a id="sym-1180709"></a>

## Audio::FMixerSourceSubmixOutputBuffer::CopyReverbPluginOutputData

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 517 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::CopyReverbPluginOutputData(FAlignedFloatBuffer & InAudioBuffer)
```

AST · строки 517–521

```
519 Вызывает ReverbPluginOutputBuffer.Reset()
520 Вызывает ReverbPluginOutputBuffer.Append(InAudioBuffer)
```

<a id="sym-1180710"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetReverbPluginOutputData

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 523 · function

```
const float * Audio::FMixerSourceSubmixOutputBuffer::GetReverbPluginOutputData() const
```

Возвращает результат ReverbPluginOutputBuffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает ReverbPluginOutputBuffer.GetData()
```

<a id="sym-1180711"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetSoundfieldPacket

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 528 · function

```
const ISoundfieldAudioPacket * Audio::FMixerSourceSubmixOutputBuffer::GetSoundfieldPacket(const FSoundfieldEncodingKey & InKey) const
```

AST · строки 528–537

```
530 Если (EncodedSoundfieldDownmixes.Contains(InKey))
532   Объявляет — const FSoundfieldData& SoundfieldData = EncodedSoundfieldDownmixes[InKey];
533   Возвращает SoundfieldData.EncodedPacket.Get()
536 Возвращает nullptr
```

<a id="sym-1180712"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetSoundFieldPacket

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.cpp, строка 539 · function

```
ISoundfieldAudioPacket * Audio::FMixerSourceSubmixOutputBuffer::GetSoundFieldPacket(const FSoundfieldEncodingKey & InKey)
```

AST · строки 539–543

```
541 Объявляет — FSoundfieldData& SoundfieldData = EncodedSoundfieldDownmixes.FindOrAdd(InKey);
542 Возвращает SoundfieldData.EncodedPacket.Get()
```

<a id="sym-1180713"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FMixerSourceSubmixOutputBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 36 · prototype

```
Audio::FMixerSourceSubmixOutputBuffer::FMixerSourceSubmixOutputBuffer(FMixerDevice * InMixerDevice,uint32 InNumSourceChannels,uint32 InNumOutputChannels,uint32 InNumFrames)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180692)

<a id="sym-1180714"></a>

## Audio::FMixerSourceSubmixOutputBuffer::~FMixerSourceSubmixOutputBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 38 · prototype

```
Audio::FMixerSourceSubmixOutputBuffer::~FMixerSourceSubmixOutputBuffer()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180693)

<a id="sym-1180715"></a>

## Audio::FMixerSourceSubmixOutputBuffer::Reset

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 41 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::Reset(const FMixerSourceSubmixOutputBufferSettings & InResetSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180694)

Комментарий исходника

```
Resets the source submix output to prepare for new source data
```

<a id="sym-1180716"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetNumOutputChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 44 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::SetNumOutputChannels(uint32 InNumOutputChannels)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180695)

Комментарий исходника

```
Sets the number of output channels
```

<a id="sym-1180717"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetNumSourceChannels

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 47 · function

```
uint32 Audio::FMixerSourceSubmixOutputBuffer::GetNumSourceChannels() const
```

AST · строки 47–47

```
47 Возвращает NumSourceChannels
```

<a id="sym-1180718"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 50 · prototype

```
bool Audio::FMixerSourceSubmixOutputBuffer::SetChannelMap(const FAlignedFloatBuffer & InChannelMap,bool bInIsCenterChannelOnly)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180696)

Комментарий исходника

```
Sets the channel map
```

<a id="sym-1180719"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetPreAttenuationSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 53 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::SetPreAttenuationSourceBuffer(FAlignedFloatBuffer * InPreAttenuationBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180697)

Комментарий исходника

```
Sets the pre and post attenuation source buffers. This is the source buffer data derived from source manager source processing.
```

<a id="sym-1180720"></a>

## Audio::FMixerSourceSubmixOutputBuffer::SetPostAttenuationSourceBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 54 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::SetPostAttenuationSourceBuffer(FAlignedFloatBuffer * InPostAttenuationBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180698)

<a id="sym-1180721"></a>

## Audio::FMixerSourceSubmixOutputBuffer::CopyReverbPluginOutputData

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 55 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::CopyReverbPluginOutputData(FAlignedFloatBuffer & InAudioBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180709)

<a id="sym-1180722"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetReverbPluginOutputData

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 56 · prototype

```
const float * Audio::FMixerSourceSubmixOutputBuffer::GetReverbPluginOutputData() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180710)

<a id="sym-1180723"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetSoundfieldPacket

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 59 · prototype

```
const ISoundfieldAudioPacket * Audio::FMixerSourceSubmixOutputBuffer::GetSoundfieldPacket(const FSoundfieldEncodingKey & InKey) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180711)

Комментарий исходника

```
Retrieves the current sound field packet for the given key
```

<a id="sym-1180724"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetSoundFieldPacket

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 60 · prototype

```
ISoundfieldAudioPacket * Audio::FMixerSourceSubmixOutputBuffer::GetSoundFieldPacket(const FSoundfieldEncodingKey & InKey)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180712)

<a id="sym-1180725"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 63 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput(const FSpatializationParams & InSpatParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180699)

Комментарий исходника

```
Computes the output buffer given the spat params. This buffer can then be mixed to submixes
```

<a id="sym-1180726"></a>

## Audio::FMixerSourceSubmixOutputBuffer::MixOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 66 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::MixOutput(float SendLevel,EMixerSourceSubmixSendStage InSubmixSendStage,FAlignedFloatBuffer & OutMixedBuffer) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180706)

Комментарий исходника

```
Called by submixes to mix this output buffer to their buffer
```

<a id="sym-1180727"></a>

## Audio::FMixerSourceSubmixOutputBuffer::MixOutput

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 67 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::MixOutput(float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage,const FSendFilterSettings & InFilter,FInterpolatedLPF & InLpf,FInterpolatedHPF & InHpf,FAlignedFloatBuffer & ScratchBuffer,FAlignedFloatBuffer & OutMixedBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180707)

<a id="sym-1180728"></a>

## Audio::FMixerSourceSubmixOutputBuffer::GetListenerRotation

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 71 · prototype

```
FQuat Audio::FMixerSourceSubmixOutputBuffer::GetListenerRotation() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180708)

Комментарий исходника

```
Return the listener rotation
TODO: consolidate the code that is using this to be private to this class.
```

<a id="sym-1180729"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::FSourceChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 86 · function

```
Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::FSourceChannelMap(int32 InNumInChannels,int32 InNumOutChannels)
```

AST · строки 86–92

```
87 Инициализирует — : CopySize(InNumInChannels* InNumOutChannels * sizeof(float))
89 Вызывает checkSlow(InNumInChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
90 Вызывает checkSlow(InNumOutChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
91 Вызывает FMemory::Memzero(ChannelStartGains, CopySize)
```

<a id="sym-1180730"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::Reset

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 94 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::Reset(int32 InNumInChannels,int32 InNumOutChannels)
```

AST · строки 94–103

```
96 Вызывает checkSlow(InNumInChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
97 Вызывает checkSlow(InNumOutChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
99 Записывает в CopySize значение InNumInChannels * InNumOutChannels * sizeof(float)
100 Вызывает FMemory::Memzero(ChannelStartGains, CopySize)
101 Вызывает FMemory::Memzero(ChannelDestinationGains, CopySize)
102 Записывает в bIsInit значение false
```

<a id="sym-1180731"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::CopyDestinationToStart

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 105 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::CopyDestinationToStart()
```

Передаёт управление FMemory::Memcpy с аргументами ChannelStartGains, ChannelDestinationGains, CopySize. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает FMemory::Memcpy(ChannelStartGains, ChannelDestinationGains, CopySize)
```

<a id="sym-1180732"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 110 · function

```
void Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::SetChannelMap(const float * RESTRICT InChannelGains)
```

AST · строки 110–118

```
112 Вызывает FMemory::Memcpy(ChannelDestinationGains, InChannelGains, CopySize)
113 Если (!bIsInit)
115   Вызывает FMemory::Memcpy(ChannelStartGains, InChannelGains, CopySize)
116   Записывает в bIsInit значение true
```

<a id="sym-1180733"></a>

## Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::FSourceChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 121 · function

```
Audio::FMixerSourceSubmixOutputBuffer::FSourceChannelMap::FSourceChannelMap()
```

AST · строки 121–125

```
122 Инициализирует — : CopySize(0) , bIsInit(false)
124 Пустое тело функции.
```

<a id="sym-1180734"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 148 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D(FAlignedFloatBuffer & InSource,FAlignedFloatBuffer & InOutput)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180700)

<a id="sym-1180735"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 149 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput3D()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180701)

<a id="sym-1180736"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 150 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D(FAlignedFloatBuffer & InSource,FAlignedFloatBuffer & InOutput)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180702)

<a id="sym-1180737"></a>

## Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 151 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::ComputeOutput2D()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180703)

<a id="sym-1180738"></a>

## Audio::FMixerSourceSubmixOutputBuffer::EncodeSoundfield

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 153 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::EncodeSoundfield(FSoundfieldData & InSoundfieldData,Audio::FAlignedFloatBuffer & InSourceBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180705)

<a id="sym-1180739"></a>

## Audio::FMixerSourceSubmixOutputBuffer::EncodeToSoundfieldFormats

Source/Runtime/AudioMixer/Private/AudioMixerSourceOutputBuffer.h, строка 154 · prototype

```
void Audio::FMixerSourceSubmixOutputBuffer::EncodeToSoundfieldFormats(const FSpatializationParams & InSpatParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180704)

<a id="sym-1180740"></a>

## Audio::FMixerSourceVoice::FMixerSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 15 · function

```
Audio::FMixerSourceVoice::FMixerSourceVoice()
```

Передаёт управление Reset с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Reset(nullptr)
```

<a id="sym-1180741"></a>

## Audio::FMixerSourceVoice::~FMixerSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 20 · function

```
Audio::FMixerSourceVoice::~FMixerSourceVoice()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1180742"></a>

## Audio::FMixerSourceVoice::Reset

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 24 · function

```
void Audio::FMixerSourceVoice::Reset(FMixerDevice * InMixerDevice)
```

AST · строки 24–60

```
26 Если (InMixerDevice)
28   Записывает в MixerDevice значение InMixerDevice
29   Записывает в SourceManager значение MixerDevice->GetSourceManager()
31 Иначе
33   Записывает в MixerDevice значение nullptr
34   Записывает в SourceManager значение nullptr
37 Записывает в Pitch значение -1.0f
38 Записывает в Volume значение -1.0f
39 Записывает в DistanceAttenuation значение -1.0f
40 Записывает в Distance значение -1.0f
41 Записывает в LPFFrequency значение -1.0f
42 Записывает в HPFFrequency значение -1.0f
43 Записывает в SourceId значение INDEX_NONE
44 Записывает в bIsPlaying значение false
45 Записывает в bIsPaused значение false
46 Записывает в bIsActive значение false
47 Записывает в bIsBus значение false
48 Записывает в bEnableBusSends значение false
49 Записывает в bEnableBaseSubmix значение false
50 Записывает в bEnableSubmixSends значение false
51 Записывает в bHasAttenuationSubmixSends значение false
52 Записывает в bStopFadedOut значение false
54 Записывает в PitchModBase значение TNumericLimits<float>::Max()
55 Записывает в VolumeModBase значение TNumericLimits<float>::Max()
56 Записывает в LPFFrequencyModBase значение TNumericLimits<float>::Max()
57 Записывает в HPFFrequencyModBase значение TNumericLimits<float>::Max()
59 Вызывает SubmixSends.Reset()
```

<a id="sym-1180743"></a>

## Audio::FMixerSourceVoice::Init

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 62 · function

```
bool Audio::FMixerSourceVoice::Init(const FMixerSourceVoiceInitParams & InitParams)
```

AST · строки 62–93

```
64 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
66 Если (SourceManager->GetFreeSourceId(SourceId))
68   Вызывает AUDIO_MIXER_CHECK(InitParams.SourceListener != nullptr)
69   Вызывает AUDIO_MIXER_CHECK(InitParams.NumInputChannels > 0)
71   Записывает в bEnableBusSends значение InitParams.bEnableBusSends
72   Записывает в bEnableBaseSubmix значение InitParams.bEnableBaseSubmix
73   Записывает в bEnableSubmixSends значение InitParams.bEnableSubmixSends
74   Записывает в bHasAttenuationSubmixSends значение InitParams.bHasAttenuationSubmixSends
76   Записывает в bIsBus значение InitParams.AudioBusId != INDEX_NONE
78   Цикл — for (int32 i = 0; i < InitParams.SubmixSends.Num(); ++i)
80     Объявляет — FMixerSubmixPtr SubmixPtr = InitParams.SubmixSends[i].Submix.Pin();
81     Если (SubmixPtr.IsValid())
83       Вызывает SubmixSends.Add(SubmixPtr->GetId(), InitParams.SubmixSends[i])
87   Записывает в bStopFadedOut значение false
88   Вызывает SourceManager->InitSource(SourceId, InitParams)
89   Возвращает true
92 Возвращает false
```

<a id="sym-1180744"></a>

## Audio::FMixerSourceVoice::Release

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 95 · function

```
void Audio::FMixerSourceVoice::Release()
```

AST · строки 95–100

```
97 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
99 Вызывает SourceManager->ReleaseSourceId(SourceId)
```

<a id="sym-1180745"></a>

## Audio::FMixerSourceVoice::SetPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 102 · function

```
void Audio::FMixerSourceVoice::SetPitch(const float InPitch)
```

AST · строки 102–110

```
104 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
105 Если (!FMath::IsNearlyEqual(Pitch, InPitch, SourceManager->GetFloatCompareTolerance()))
107   Записывает в Pitch значение InPitch
108   Вызывает SourceManager->SetPitch(SourceId, InPitch)
```

<a id="sym-1180746"></a>

## Audio::FMixerSourceVoice::SetVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 112 · function

```
void Audio::FMixerSourceVoice::SetVolume(const float InVolume)
```

AST · строки 112–120

```
114 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
115 Если (!FMath::IsNearlyEqual(Volume, InVolume, SourceManager->GetFloatCompareTolerance()))
117   Записывает в Volume значение InVolume
118   Вызывает SourceManager->SetVolume(SourceId, InVolume)
```

<a id="sym-1180747"></a>

## Audio::FMixerSourceVoice::SetDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 122 · function

```
void Audio::FMixerSourceVoice::SetDistanceAttenuation(const float InDistanceAttenuation)
```

AST · строки 122–131

```
124 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
126 Если (!FMath::IsNearlyEqual(DistanceAttenuation, InDistanceAttenuation, SourceManager->GetFloatCompareTolerance()))
128   Записывает в DistanceAttenuation значение InDistanceAttenuation
129   Вызывает SourceManager->SetDistanceAttenuation(SourceId, InDistanceAttenuation)
```

<a id="sym-1180748"></a>

## Audio::FMixerSourceVoice::SetLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 133 · function

```
void Audio::FMixerSourceVoice::SetLPFFrequency(const float InLPFFrequency)
```

AST · строки 133–142

```
135 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
137 Если (!FMath::IsNearlyEqual(LPFFrequency, InLPFFrequency, SourceManager->GetFloatCompareTolerance()))
139   Записывает в LPFFrequency значение InLPFFrequency
140   Вызывает SourceManager->SetLPFFrequency(SourceId, LPFFrequency)
```

<a id="sym-1180749"></a>

## Audio::FMixerSourceVoice::SetHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 144 · function

```
void Audio::FMixerSourceVoice::SetHPFFrequency(const float InHPFFrequency)
```

AST · строки 144–153

```
146 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
148 Если (!FMath::IsNearlyEqual(HPFFrequency, InHPFFrequency, SourceManager->GetFloatCompareTolerance()))
150   Записывает в HPFFrequency значение InHPFFrequency
151   Вызывает SourceManager->SetHPFFrequency(SourceId, HPFFrequency)
```

<a id="sym-1180750"></a>

## Audio::FMixerSourceVoice::SetModVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 155 · function

```
void Audio::FMixerSourceVoice::SetModVolume(const float InVolumeModBase)
```

AST · строки 155–164

```
157 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
159 Если (!FMath::IsNearlyEqual(VolumeModBase, InVolumeModBase, SourceManager->GetFloatCompareTolerance()))
161   Записывает в VolumeModBase значение InVolumeModBase
162   Вызывает SourceManager->SetModVolume(SourceId, VolumeModBase)
```

<a id="sym-1180751"></a>

## Audio::FMixerSourceVoice::SetModPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 166 · function

```
void Audio::FMixerSourceVoice::SetModPitch(const float InPitchModBase)
```

AST · строки 166–175

```
168 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
170 Если (!FMath::IsNearlyEqual(PitchModBase, InPitchModBase, SourceManager->GetFloatCompareTolerance()))
172   Записывает в PitchModBase значение InPitchModBase
173   Вызывает SourceManager->SetModPitch(SourceId, InPitchModBase)
```

<a id="sym-1180752"></a>

## Audio::FMixerSourceVoice::SetModHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 177 · function

```
void Audio::FMixerSourceVoice::SetModHPFFrequency(const float InHPFFrequencyModBase)
```

AST · строки 177–186

```
179 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
181 Если (!FMath::IsNearlyEqual(HPFFrequencyModBase, InHPFFrequencyModBase, SourceManager->GetFloatCompareTolerance()))
183   Записывает в HPFFrequencyModBase значение InHPFFrequencyModBase
184   Вызывает SourceManager->SetModHPFFrequency(SourceId, InHPFFrequencyModBase)
```

<a id="sym-1180753"></a>

## Audio::FMixerSourceVoice::SetModLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 188 · function

```
void Audio::FMixerSourceVoice::SetModLPFFrequency(const float InLPFFrequencyModBase)
```

AST · строки 188–197

```
190 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
192 Если (!FMath::IsNearlyEqual(LPFFrequencyModBase, InLPFFrequencyModBase, SourceManager->GetFloatCompareTolerance()))
194   Записывает в LPFFrequencyModBase значение InLPFFrequencyModBase
195   Вызывает SourceManager->SetModLPFFrequency(SourceId, InLPFFrequencyModBase)
```

<a id="sym-1180754"></a>

## Audio::FMixerSourceVoice::SetModulationRouting

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 199 · function

```
void Audio::FMixerSourceVoice::SetModulationRouting(FSoundModulationDefaultRoutingSettings & RoutingSettings)
```

AST · строки 199–204

```
201 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
203 Вызывает SourceManager->SetModulationRouting(SourceId, RoutingSettings)
```

<a id="sym-1180755"></a>

## Audio::FMixerSourceVoice::SetSourceBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 206 · function

```
void Audio::FMixerSourceVoice::SetSourceBufferListener(FSharedISourceBufferListenerPtr & InSourceBufferListener,bool InShouldSourceBufferListenerZeroBuffer)
```

AST · строки 206–211

```
208 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
210 Вызывает SourceManager->SetSourceBufferListener(SourceId, InSourceBufferListener, InShouldSourceBufferListenerZeroBuffer)
```

<a id="sym-1180756"></a>

## Audio::FMixerSourceVoice::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 213 · function

```
void Audio::FMixerSourceVoice::SetChannelMap(const uint32 NumInputChannels,const Audio::FAlignedFloatBuffer & InChannelMap,const bool bInIs3D,const bool bInIsCenterChannelOnly)
```

AST · строки 213–218

```
215 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
217 Вызывает SourceManager->SetChannelMap(SourceId, NumInputChannels, InChannelMap, bInIs3D, bInIsCenterChannelOnly)
```

<a id="sym-1180757"></a>

## Audio::FMixerSourceVoice::SetSpatializationParams

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 220 · function

```
void Audio::FMixerSourceVoice::SetSpatializationParams(const FSpatializationParams & InParams)
```

AST · строки 220–225

```
222 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
224 Вызывает SourceManager->SetSpatializationParams(SourceId, InParams)
```

<a id="sym-1180758"></a>

## Audio::FMixerSourceVoice::Play

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 227 · function

```
void Audio::FMixerSourceVoice::Play()
```

AST · строки 227–236

```
229 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
231 Записывает в bIsPlaying значение true
232 Записывает в bIsPaused значение false
233 Записывает в bIsActive значение true
235 Вызывает SourceManager->Play(SourceId)
```

<a id="sym-1180759"></a>

## Audio::FMixerSourceVoice::Stop

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 238 · function

```
void Audio::FMixerSourceVoice::Stop()
```

AST · строки 238–248

```
240 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
242 Записывает в bIsPlaying значение false
243 Записывает в bIsPaused значение false
244 Записывает в bIsActive значение false
246 Записывает в bStopFadedOut значение true
247 Вызывает SourceManager->Stop(SourceId)
```

<a id="sym-1180760"></a>

## Audio::FMixerSourceVoice::StopFade

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 250 · function

```
void Audio::FMixerSourceVoice::StopFade(int32 NumFrames)
```

AST · строки 250–256

```
252 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
254 Записывает в bIsPaused значение false
255 Вызывает SourceManager->StopFade(SourceId, NumFrames)
```

<a id="sym-1180761"></a>

## Audio::FMixerSourceVoice::GetSourceId

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 258 · function

```
int32 Audio::FMixerSourceVoice::GetSourceId() const
```

AST · строки 258–261

```
260 Возвращает SourceId
```

<a id="sym-1180762"></a>

## Audio::FMixerSourceVoice::GetDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 263 · function

```
float Audio::FMixerSourceVoice::GetDistanceAttenuation() const
```

AST · строки 263–266

```
265 Возвращает DistanceAttenuation
```

<a id="sym-1180763"></a>

## Audio::FMixerSourceVoice::GetDistance

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 268 · function

```
float Audio::FMixerSourceVoice::GetDistance() const
```

AST · строки 268–271

```
270 Возвращает Distance
```

<a id="sym-1180764"></a>

## Audio::FMixerSourceVoice::Pause

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 273 · function

```
void Audio::FMixerSourceVoice::Pause()
```

AST · строки 273–280

```
275 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
277 Записывает в bIsPaused значение true
278 Записывает в bIsActive значение false
279 Вызывает SourceManager->Pause(SourceId)
```

<a id="sym-1180765"></a>

## Audio::FMixerSourceVoice::IsPlaying

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 282 · function

```
bool Audio::FMixerSourceVoice::IsPlaying() const
```

AST · строки 282–287

```
284 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
286 Возвращает bIsPlaying
```

<a id="sym-1180766"></a>

## Audio::FMixerSourceVoice::IsPaused

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 289 · function

```
bool Audio::FMixerSourceVoice::IsPaused() const
```

AST · строки 289–294

```
291 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
293 Возвращает bIsPaused
```

<a id="sym-1180767"></a>

## Audio::FMixerSourceVoice::IsActive

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 296 · function

```
bool Audio::FMixerSourceVoice::IsActive() const
```

AST · строки 296–301

```
298 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
300 Возвращает bIsActive
```

<a id="sym-1180768"></a>

## Audio::FMixerSourceVoice::NeedsSpeakerMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 303 · function

```
bool Audio::FMixerSourceVoice::NeedsSpeakerMap() const
```

AST · строки 303–308

```
305 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
307 Возвращает SourceManager->NeedsSpeakerMap(SourceId)
```

<a id="sym-1180769"></a>

## Audio::FMixerSourceVoice::IsUsingHRTFSpatializer

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 310 · function

```
bool Audio::FMixerSourceVoice::IsUsingHRTFSpatializer(bool bDefaultValue) const
```

AST · строки 310–320

```
312 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
314 Если (SourceId != INDEX_NONE)
316   Возвращает SourceManager->IsUsingHRTFSpatializer(SourceId)
319 Возвращает bDefaultValue
```

<a id="sym-1180770"></a>

## Audio::FMixerSourceVoice::GetNumFramesPlayed

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 322 · function

```
int64 Audio::FMixerSourceVoice::GetNumFramesPlayed() const
```

AST · строки 322–327

```
324 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
326 Возвращает SourceManager->GetNumFramesPlayed(SourceId)
```

<a id="sym-1180771"></a>

## Audio::FMixerSourceVoice::GetEnvelopeValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 329 · function

```
float Audio::FMixerSourceVoice::GetEnvelopeValue() const
```

AST · строки 329–334

```
331 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
333 Возвращает SourceManager->GetEnvelopeValue(SourceId)
```

<a id="sym-1180772"></a>

## Audio::FMixerSourceVoice::GetVolumeModulationValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 336 · function

```
float Audio::FMixerSourceVoice::GetVolumeModulationValue() const
```

AST · строки 336–341

```
338 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
340 Возвращает SourceManager->GetVolumeModulationValue(SourceId)
```

<a id="sym-1180773"></a>

## Audio::FMixerSourceVoice::GetCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 344 · function

```
double Audio::FMixerSourceVoice::GetCPUCoreUtilization() const
```

AST · строки 344–349

```
346 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
348 Возвращает SourceManager->GetCPUCoreUtilization(SourceId)
```

<a id="sym-1180774"></a>

## Audio::FMixerSourceVoice::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 352 · function

```
float Audio::FMixerSourceVoice::GetRelativeRenderCost() const
```

AST · строки 352–357

```
354 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
356 Возвращает SourceManager->GetRelativeRenderCost(SourceId)
```

<a id="sym-1180775"></a>

## Audio::FMixerSourceVoice::SetSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 359 · function

```
void Audio::FMixerSourceVoice::SetSubmixSendInfo(FMixerSubmixWeakPtr Submix,const float SendLevel,const EMixerSourceSubmixSendStage SendStage,const FSendFilterSettings & InFilter)
```

AST · строки 359–390

```
361 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
363 Объявляет — FMixerSubmixPtr SubmixPtr = Submix.Pin();
364 Если (SubmixPtr.IsValid())
366   Объявляет — FMixerSourceSubmixSend* SubmixSend = SubmixSends.Find(SubmixPtr->GetId());
368   Если (!SubmixSend)
370     Объявляет — FMixerSourceSubmixSend NewSubmixSend;
371     Записывает в NewSubmixSend.Submix значение Submix
372     Записывает в NewSubmixSend.SendLevel значение SendLevel
373     Записывает в NewSubmixSend.bIsMainSend значение false
374     Записывает в NewSubmixSend.SubmixSendStage значение SendStage
375     Записывает в NewSubmixSend.Filter значение InFilter
377     Вызывает SubmixSends.Add(SubmixPtr->GetId(), NewSubmixSend)
378     Вызывает SourceManager->SetSubmixSendInfo(SourceId, NewSubmixSend)
380   Иначе
380     Если (!FMath::IsNearlyEqual(SubmixSend->SendLevel, SendLevel, SourceManager->GetFloatCompareTolerance()) || SubmixSend->SubmixSendStage != SendStage || SubmixSend->Filter.HasChanged(InFilter))
384       Записывает в SubmixSend->SendLevel значение SendLevel
385       Записывает в SubmixSend->SubmixSendStage значение SendStage
386       Записывает в SubmixSend->Filter значение InFilter
387       Вызывает SourceManager->SetSubmixSendInfo(SourceId, *SubmixSend)
```

<a id="sym-1180776"></a>

## Audio::FMixerSourceVoice::ClearSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 392 · function

```
void Audio::FMixerSourceVoice::ClearSubmixSendInfo(FMixerSubmixWeakPtr Submix)
```

AST · строки 392–406

```
394 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
396 Объявляет — FMixerSubmixPtr SubmixPtr = Submix.Pin();
397 Если (SubmixPtr.IsValid())
399   Объявляет — FMixerSourceSubmixSend* SubmixSend = SubmixSends.Find(SubmixPtr->GetId());
400   Если (SubmixSend)
402     Вызывает SourceManager->ClearSubmixSendInfo(SourceId, *SubmixSend)
403     Вызывает SubmixSends.Remove(SubmixPtr->GetId())
```

<a id="sym-1180777"></a>

## Audio::FMixerSourceVoice::SetOutputToBusOnly

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 408 · function

```
void Audio::FMixerSourceVoice::SetOutputToBusOnly(bool bInOutputToBusOnly)
```

AST · строки 408–417

```
410 Если (bInOutputToBusOnly)
412   Записывает в bEnableBusSends значение true
415 Записывает в bEnableBaseSubmix значение !bInOutputToBusOnly
416 Записывает в bEnableSubmixSends значение !bInOutputToBusOnly
```

<a id="sym-1180778"></a>

## Audio::FMixerSourceVoice::SetEnablement

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 419 · function

```
void Audio::FMixerSourceVoice::SetEnablement(bool bInEnableBusSendRouting,bool bInEnableMainSubmixOutput,bool bInEnableSubmixSendRouting)
```

AST · строки 419–424

```
421 Записывает в bEnableBusSends значение bInEnableBusSendRouting
422 Записывает в bEnableBaseSubmix значение bInEnableMainSubmixOutput
423 Записывает в bEnableSubmixSends значение bInEnableSubmixSendRouting
```

<a id="sym-1180779"></a>

## Audio::FMixerSourceVoice::SetAudioBusSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 427 · function

```
void Audio::FMixerSourceVoice::SetAudioBusSendInfo(EBusSendType InBusSendType,uint32 AudioBusId,float BusSendLevel,const FString & InBusName,const FSendFilterSettings & InFilter)
```

AST · строки 427–437

```
429 Вызывает AUDIO_MIXER_CHECK_GAME_THREAD(MixerDevice)
431 Если (!bEnableBusSends)
433   Записывает в BusSendLevel значение 0.0f
436 Вызывает SourceManager->SetBusSendInfo(SourceId, InBusSendType, AudioBusId, BusSendLevel, InBusName, InFilter)
```

<a id="sym-1180780"></a>

## Audio::FMixerSourceVoice::IsRenderingToSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.cpp, строка 439 · function

```
bool Audio::FMixerSourceVoice::IsRenderingToSubmixes() const
```

AST · строки 439–442

```
441 Возвращает bEnableBaseSubmix || bEnableSubmixSends || bHasAttenuationSubmixSends
```

<a id="sym-1180781"></a>

## Audio::FMixerSourceVoice::FMixerSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 22 · prototype

```
Audio::FMixerSourceVoice::FMixerSourceVoice()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180740)

<a id="sym-1180782"></a>

## Audio::FMixerSourceVoice::~FMixerSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 23 · prototype

```
Audio::FMixerSourceVoice::~FMixerSourceVoice()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180741)

<a id="sym-1180783"></a>

## Audio::FMixerSourceVoice::Reset

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 26 · prototype

```
void Audio::FMixerSourceVoice::Reset(FMixerDevice * InMixerDevice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180742)

Комментарий исходника

```
Resets the source voice state
```

<a id="sym-1180784"></a>

## Audio::FMixerSourceVoice::Init

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 29 · prototype

```
bool Audio::FMixerSourceVoice::Init(const FMixerSourceVoiceInitParams & InFormat)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180743)

Комментарий исходника

```
Initializes the mixer source voice
```

<a id="sym-1180785"></a>

## Audio::FMixerSourceVoice::Release

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 32 · prototype

```
void Audio::FMixerSourceVoice::Release()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180744)

Комментарий исходника

```
Releases the source voice back to the source buffer pool
```

<a id="sym-1180786"></a>

## Audio::FMixerSourceVoice::SetPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 35 · prototype

```
void Audio::FMixerSourceVoice::SetPitch(const float InPitch)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180745)

Комментарий исходника

```
Sets the source voice pitch value.
```

<a id="sym-1180787"></a>

## Audio::FMixerSourceVoice::SetVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 38 · prototype

```
void Audio::FMixerSourceVoice::SetVolume(const float InVolume)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180746)

Комментарий исходника

```
Sets the source voice volume value.
```

<a id="sym-1180788"></a>

## Audio::FMixerSourceVoice::SetDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 41 · prototype

```
void Audio::FMixerSourceVoice::SetDistanceAttenuation(const float InDistanceAttenuation)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180747)

Комментарий исходника

```
Sets the source voice distance attenuation.
```

<a id="sym-1180789"></a>

## Audio::FMixerSourceVoice::SetLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 44 · prototype

```
void Audio::FMixerSourceVoice::SetLPFFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180748)

Комментарий исходника

```
Sets the source voice's LPF filter frequency.
```

<a id="sym-1180790"></a>

## Audio::FMixerSourceVoice::SetHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 47 · prototype

```
void Audio::FMixerSourceVoice::SetHPFFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180749)

Комментарий исходника

```
Sets the source voice's HPF filter frequency.
```

<a id="sym-1180791"></a>

## Audio::FMixerSourceVoice::SetModPitch

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 50 · prototype

```
void Audio::FMixerSourceVoice::SetModPitch(const float InPitch)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180751)

Комментарий исходника

```
Sets the source voice modulation base pitch value.
```

<a id="sym-1180792"></a>

## Audio::FMixerSourceVoice::SetModVolume

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 53 · prototype

```
void Audio::FMixerSourceVoice::SetModVolume(const float InVolume)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180750)

Комментарий исходника

```
Sets the source voice's volume modulation base frequency.
```

<a id="sym-1180793"></a>

## Audio::FMixerSourceVoice::SetModLPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 56 · prototype

```
void Audio::FMixerSourceVoice::SetModLPFFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180753)

Комментарий исходника

```
Sets the source voice's LPF filter modulation base frequency.
```

<a id="sym-1180794"></a>

## Audio::FMixerSourceVoice::SetModHPFFrequency

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 59 · prototype

```
void Audio::FMixerSourceVoice::SetModHPFFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180752)

Комментарий исходника

```
Sets the source voice's HPF filter modulation base frequency.
```

<a id="sym-1180795"></a>

## Audio::FMixerSourceVoice::SetModulationRouting

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 61 · prototype

```
void Audio::FMixerSourceVoice::SetModulationRouting(FSoundModulationDefaultRoutingSettings & RoutingSettings)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180754)

<a id="sym-1180796"></a>

## Audio::FMixerSourceVoice::SetSourceBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 64 · prototype

```
void Audio::FMixerSourceVoice::SetSourceBufferListener(FSharedISourceBufferListenerPtr & InSourceBufferListener,bool InShouldSourceBufferListenerZeroBuffer)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180755)

Комментарий исходника

```
Set the source voice's SourceBufferListener and associated boolean.
```

<a id="sym-1180797"></a>

## Audio::FMixerSourceVoice::SetChannelMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 67 · prototype

```
void Audio::FMixerSourceVoice::SetChannelMap(const uint32 NumInputChannels,const Audio::FAlignedFloatBuffer & InChannelMap,const bool bInIs3D,const bool bInIsCenterChannelOnly)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180756)

Комментарий исходника

```
Sets the source voice's channel map (2d or 3d).
```

<a id="sym-1180798"></a>

## Audio::FMixerSourceVoice::SetSpatializationParams

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 70 · prototype

```
void Audio::FMixerSourceVoice::SetSpatializationParams(const FSpatializationParams & InParams)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180757)

Комментарий исходника

```
Sets params used by HRTF spatializer
```

<a id="sym-1180799"></a>

## Audio::FMixerSourceVoice::Play

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 73 · prototype

```
void Audio::FMixerSourceVoice::Play()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180758)

Комментарий исходника

```
Starts the source voice generating audio output into it's submix.
```

<a id="sym-1180800"></a>

## Audio::FMixerSourceVoice::Pause

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 76 · prototype

```
void Audio::FMixerSourceVoice::Pause()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180764)

Комментарий исходника

```
Pauses the source voice (i.e. stops generating output but keeps its state as "active and playing". Can be restarted.)
```

<a id="sym-1180801"></a>

## Audio::FMixerSourceVoice::Stop

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 79 · prototype

```
void Audio::FMixerSourceVoice::Stop()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180759)

Комментарий исходника

```
Immediately stops the source voice (no longer playing or active, can't be restarted.)
```

<a id="sym-1180802"></a>

## Audio::FMixerSourceVoice::StopFade

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 82 · prototype

```
void Audio::FMixerSourceVoice::StopFade(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180760)

Комментарий исходника

```
Does a faded stop (to avoid discontinuity)
```

<a id="sym-1180803"></a>

## Audio::FMixerSourceVoice::GetSourceId

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 85 · prototype

```
int32 Audio::FMixerSourceVoice::GetSourceId() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180761)

Комментарий исходника

```
Returns the source's Id
```

<a id="sym-1180804"></a>

## Audio::FMixerSourceVoice::GetDistanceAttenuation

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 88 · prototype

```
float Audio::FMixerSourceVoice::GetDistanceAttenuation() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180762)

Комментарий исходника

```
Returns the source's distance attenuation
```

<a id="sym-1180805"></a>

## Audio::FMixerSourceVoice::GetDistance

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 91 · prototype

```
float Audio::FMixerSourceVoice::GetDistance() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180763)

Комментарий исходника

```
Returns the source's distance from the closest listener
```

<a id="sym-1180806"></a>

## Audio::FMixerSourceVoice::IsPlaying

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 94 · prototype

```
bool Audio::FMixerSourceVoice::IsPlaying() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180765)

Комментарий исходника

```
Queries if the voice is playing
```

<a id="sym-1180807"></a>

## Audio::FMixerSourceVoice::IsPaused

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 97 · prototype

```
bool Audio::FMixerSourceVoice::IsPaused() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180766)

Комментарий исходника

```
Queries if the voice is paused
```

<a id="sym-1180808"></a>

## Audio::FMixerSourceVoice::IsActive

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 100 · prototype

```
bool Audio::FMixerSourceVoice::IsActive() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180767)

Комментарий исходника

```
Queries if the source voice is active.
```

<a id="sym-1180809"></a>

## Audio::FMixerSourceVoice::IsStopFadedOut

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 103 · function

```
bool Audio::FMixerSourceVoice::IsStopFadedOut() const
```

AST · строки 103–103

```
103 Возвращает bStopFadedOut
```

<a id="sym-1180810"></a>

## Audio::FMixerSourceVoice::NeedsSpeakerMap

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 106 · prototype

```
bool Audio::FMixerSourceVoice::NeedsSpeakerMap() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180768)

Комментарий исходника

```
Whether or not the device changed and needs another speaker map sent
```

<a id="sym-1180811"></a>

## Audio::FMixerSourceVoice::IsUsingHRTFSpatializer

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 111 · prototype

```
bool Audio::FMixerSourceVoice::IsUsingHRTFSpatializer(bool bDefaultValue) const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180769)

Комментарий исходника

```
Whether or not the voice is currently using HRTF spatialization.

@param bDefaultValue - This value will be returned if voice does not have a valid source id.
```

<a id="sym-1180812"></a>

## Audio::FMixerSourceVoice::GetNumFramesPlayed

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 114 · prototype

```
int64 Audio::FMixerSourceVoice::GetNumFramesPlayed() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180770)

Комментарий исходника

```
Retrieves the total number of samples played.
```

<a id="sym-1180813"></a>

## Audio::FMixerSourceVoice::GetEnvelopeValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 117 · prototype

```
float Audio::FMixerSourceVoice::GetEnvelopeValue() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180771)

Комментарий исходника

```
Retrieves the envelope value of the source.
```

<a id="sym-1180814"></a>

## Audio::FMixerSourceVoice::GetVolumeModulationValue

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 120 · prototype

```
float Audio::FMixerSourceVoice::GetVolumeModulationValue() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180772)

Комментарий исходника

```
Retrieves final mixed Modulation value of the source.
```

<a id="sym-1180815"></a>

## Audio::FMixerSourceVoice::GetCPUCoreUtilization

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 123 · prototype

```
double Audio::FMixerSourceVoice::GetCPUCoreUtilization() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180773)

<a id="sym-1180816"></a>

## Audio::FMixerSourceVoice::GetRelativeRenderCost

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 129 · prototype

```
float Audio::FMixerSourceVoice::GetRelativeRenderCost() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180774)

Комментарий исходника

```
Retrieves the current "render cost" of the mixer source voice. Used for debug display and for limiting voice count.
1.0 is equivalent to a single decoding sound source.
Useful as a metric more human-centric than CPU utilization.
```

<a id="sym-1180817"></a>

## Audio::FMixerSourceVoice::SetSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 132 · prototype

```
void Audio::FMixerSourceVoice::SetSubmixSendInfo(FMixerSubmixWeakPtr Submix,const float SendLevel,const EMixerSourceSubmixSendStage SendStage=EMixerSourceSubmixSendStage::PostDistanceAttenuation,const FSendFilterSettings & InFilter=FSendFilterSettings{})
```

[Разбор связанной реализации](symbols-1181.md#sym-1180775)

Комментарий исходника

```
Sets the send level and optional filter for a single submix send
```

<a id="sym-1180818"></a>

## Audio::FMixerSourceVoice::ClearSubmixSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 135 · prototype

```
void Audio::FMixerSourceVoice::ClearSubmixSendInfo(FMixerSubmixWeakPtr Submix)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180776)

Комментарий исходника

```
Clears the submix send to the given submix
```

<a id="sym-1180819"></a>

## Audio::FMixerSourceVoice::SetOutputToBusOnly

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 138 · prototype

```
void Audio::FMixerSourceVoice::SetOutputToBusOnly(bool bInOutputToBusOnly)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180777)

Комментарий исходника

```
Sets whether or not we are enabling sending audio to submixes (we could be sending audio to source buses though).
```

<a id="sym-1180820"></a>

## Audio::FMixerSourceVoice::SetEnablement

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 141 · prototype

```
void Audio::FMixerSourceVoice::SetEnablement(bool bInEnableBusSendRouting,bool bInEnableMainSubmixOutput,bool bInEnableSubmixSendRouting)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180778)

Комментарий исходника

```
Updates internal settings on which output types are enabled
```

<a id="sym-1180821"></a>

## Audio::FMixerSourceVoice::SetAudioBusSendInfo

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 144 · prototype

```
void Audio::FMixerSourceVoice::SetAudioBusSendInfo(EBusSendType InBusSendType,uint32 AudioBusId,float BusSendLevel,const FString & InBusName,const FSendFilterSettings & InFilter=FSendFilterSettings{})
```

[Разбор связанной реализации](symbols-1181.md#sym-1180779)

Комментарий исходника

```
Set the source bus send levels
```

<a id="sym-1180822"></a>

## Audio::FMixerSourceVoice::IsRenderingToSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerSourceVoice.h, строка 175 · prototype

```
bool Audio::FMixerSourceVoice::IsRenderingToSubmixes() const
```

[Разбор связанной реализации](symbols-1181.md#sym-1180780)

<a id="sym-1180823"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 73 · prototype

```
DEFINE_STAT(STAT_AudioMixerEndpointSubmixes)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Define profiling categories for submixes.
```

<a id="sym-1180824"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 74 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixes)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180825"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 75 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixChildren)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180826"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 76 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixSource)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180827"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 77 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixEffectProcessing)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180828"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 78 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixBufferListeners)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180829"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 79 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixSoundfieldChildren)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180830"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 80 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixSoundfieldSources)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180831"></a>

## DEFINE_STAT

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 81 · prototype

```
DEFINE_STAT(STAT_AudioMixerSubmixSoundfieldProcessors)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1180832"></a>

## Audio::MixerSubmixIntrinsics::GetSpectrumAnalyzerFFTSize

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 128 · function

```
FSpectrumAnalyzerSettings::EFFTSize Audio::MixerSubmixIntrinsics::GetSpectrumAnalyzerFFTSize(EFFTSize InFFTSize)
```

AST · строки 128–156

```
130 Выбор ветви — switch (InFFTSize)
132   Ветка EFFTSize::DefaultSize
133     Возвращает FSpectrumAnalyzerSettings::EFFTSize::Default
135   Ветка EFFTSize::Min
136     Возвращает FSpectrumAnalyzerSettings::EFFTSize::Min_64
138   Ветка EFFTSize::Small
139     Возвращает FSpectrumAnalyzerSettings::EFFTSize::Small_256
141   Ветка EFFTSize::Medium
142     Возвращает FSpectrumAnalyzerSettings::EFFTSize::Medium_512
144   Ветка EFFTSize::Large
145     Возвращает FSpectrumAnalyzerSettings::EFFTSize::Large_1024
147   Ветка EFFTSize::VeryLarge
148     Возвращает FSpectrumAnalyzerSettings::EFFTSize::VeryLarge_2048
150   Ветка EFFTSize::Max
151     Возвращает FSpectrumAnalyzerSettings::EFFTSize::TestLarge_4096
153   Ветка default
154     Возвращает FSpectrumAnalyzerSettings::EFFTSize::Default
```

<a id="sym-1180833"></a>

## Audio::MixerSubmixIntrinsics::GetWindowType

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 158 · function

```
EWindowType Audio::MixerSubmixIntrinsics::GetWindowType(EFFTWindowType InWindowType)
```

AST · строки 158–177

```
160 Выбор ветви — switch (InWindowType)
162   Ветка EFFTWindowType::None
163     Возвращает EWindowType::None
165   Ветка EFFTWindowType::Hamming
166     Возвращает EWindowType::Hamming
168   Ветка EFFTWindowType::Hann
169     Возвращает EWindowType::Hann
171   Ветка EFFTWindowType::Blackman
172     Возвращает EWindowType::Blackman
174   Ветка default
175     Возвращает EWindowType::None
```

<a id="sym-1180834"></a>

## Audio::MixerSubmixIntrinsics::GetExtractorMetric

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 179 · function

```
FSpectrumBandExtractorSettings::EMetric Audio::MixerSubmixIntrinsics::GetExtractorMetric(EAudioSpectrumType InSpectrumType)
```

AST · строки 179–195

```
181 Операция — using EMetric = FSpectrumBandExtractorSettings::EMetric;
183 Выбор ветви — switch (InSpectrumType)
185   Ветка EAudioSpectrumType::MagnitudeSpectrum
186     Возвращает EMetric::Magnitude
188   Ветка EAudioSpectrumType::PowerSpectrum
189     Возвращает EMetric::Power
191   Ветка EAudioSpectrumType::Decibel
192   Ветка default
193     Возвращает EMetric::Decibel
```

<a id="sym-1180835"></a>

## Audio::MixerSubmixIntrinsics::GetExtractorBandType

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 197 · function

```
ISpectrumBandExtractor::EBandType Audio::MixerSubmixIntrinsics::GetExtractorBandType(EFFTPeakInterpolationMethod InMethod)
```

AST · строки 197–216

```
199 Операция — using EBandType = ISpectrumBandExtractor::EBandType;
201 Выбор ветви — switch (InMethod)
203   Ветка EFFTPeakInterpolationMethod::NearestNeighbor
204     Возвращает EBandType::NearestNeighbor
206   Ветка EFFTPeakInterpolationMethod::Linear
207     Возвращает EBandType::Lerp
209   Ветка EFFTPeakInterpolationMethod::Quadratic
210     Возвращает EBandType::Quadratic
212   Ветка EFFTPeakInterpolationMethod::ConstantQ
213   Ветка default
214     Возвращает EBandType::ConstantQ
```

<a id="sym-1180836"></a>

## Audio::FMixerSubmixPrivate::IsAudioBufferSilent

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 221 · function

```
bool Audio::FMixerSubmixPrivate::IsAudioBufferSilent(const FAlignedFloatBuffer & InAudioBuffer)
```

AST · строки 221–258

```
224 Объявляет — bool bIsSilent = true;
226 Объявляет — int32 Index = 0;
228 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
229   Объявляет — const int32 SimdNum = InAudioBuffer.Num() & 0xFFFFFFF0;
230   Цикл — for (; Index < SimdNum; Index += 16)
232     Объявляет — const VectorRegister4x4Float Samples = VectorLoad16(&InAudioBuffer[Index]);
234     Если (VectorAnyGreaterThan(VectorAbs(Samples.val[0]), GlobalVectorConstants::SmallNumber) || VectorAnyGreaterThan(VectorAbs(Samples.val[1]), GlobalVectorConstants::SmallNumber) || VectorAnyGreaterThan(VectorAbs(Samples.val[2]), GlobalVectorConstants::SmallNumber) || VectorAnyGreaterThan(VectorAbs(Samples.val[3]), GlobalVectorConstants::SmallNumber))
239       Записывает в bIsSilent значение false
240       Записывает в Index значение INT_MAX
241       Выходит из ближайшего цикла или switch — break;
247 Цикл — for (; Index < InAudioBuffer.Num(); ++Index)
250   Если (FMath::Abs(InAudioBuffer[Index]) > SMALL_NUMBER)
252     Записывает в bIsSilent значение false
253     Выходит из ближайшего цикла или switch — break;
257 Возвращает bIsSilent
```

<a id="sym-1180837"></a>

## Audio::FMixerSubmix::FMixerSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 264 · function

```
Audio::FMixerSubmix::FMixerSubmix(FMixerDevice * InMixerDevice)
```

AST · строки 264–287

```
265 Инициализирует — : Id(GSubmixMixerIDs++) , ParentSubmix(nullptr) , MixerDevice(InMixerDevice) , NumChannels(0) , NumSamples(0) , CurrentOutputVolume(1.0f) , TargetOutputVolume(1.0f) , CurrentWetLevel(1.0f) , TargetWetLevel(1.0f) , CurrentDryLevel(0.0f) , TargetDryLevel(0.0f) , EnvelopeNumChannels(0) , NumSubmixEffects(0) , bIsRecording(false) , bIsBackgroundMuted(false) , bAutoDisable(true) , bIsSilent(false) , bIsCurrentlyDisabled(false) , AutoDisableTime(0.1) , SilenceTimeStartSeconds(-1.0) , bIsSpectrumAnalyzing(false)
286 Пустое тело функции.
```

<a id="sym-1180838"></a>

## Audio::FMixerSubmix::~FMixerSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 289 · function

```
Audio::FMixerSubmix::~FMixerSubmix()
```

AST · строки 289–314

```
291 Вызывает ClearSoundEffectSubmixes()
293 Если (RecoverRecordingOnShutdownCVar && OwningSubmixObject.IsValid() && bIsRecording)
295   Объявляет — FString InterruptedFileName = "InterruptedRecording.wav";
296   Вызывает UE_LOGF(LogAudioMixer, Warning, "Recording of Submix %ls was interrupted. Saving interrupted recording as %ls.", *(OwningSubmixObject->GetName()), *InterruptedFileName)
297   Если (const USoundSubmix* SoundSubmix = Cast<const USoundSubmix>(OwningSubmixObject))
299     Объявляет — USoundSubmix* MutableSubmix = const_cast<USoundSubmix*>(SoundSubmix);
300     Вызывает MutableSubmix->StopRecordingOutput(MixerDevice, EAudioRecordingExportType::WavFile, InterruptedFileName, FString())
304 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
305   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
306   Если (bChannelEnabled)
308     Операция — UE_TRACE_LOG(Audio, SubmixUnloaded, AudioChannel) << SubmixUnloaded.DeviceId(MixerDevice->DeviceID) << SubmixUnloaded.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixUnloaded.Timestamp(FPlatformTime::Cycles64())
```

<a id="sym-1180839"></a>

## Audio::FMixerSubmix::Init

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 316 · function

```
void Audio::FMixerSubmix::Init(const USoundSubmixBase * InSoundSubmix,bool bAllowReInit)
```

AST · строки 316–365

```
318 Вызывает check(IsInAudioThread())
319 Если (InSoundSubmix != nullptr)
321   Записывает в SubmixName значение InSoundSubmix->GetName()
323   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
324     Записывает в SubmixPathName значение InSoundSubmix->GetPathName()
328   Если (!OwningSubmixObject.IsValid())
330     Записывает в OwningSubmixObject значение InSoundSubmix
331     Вызывает InitInternal()
334   Иначе
334     Если (bAllowReInit)
336       Вызывает check(OwningSubmixObject == InSoundSubmix)
337       Вызывает SubmixCommand([this]() { InitInternal(); })
342     Иначе
342       Если (const USoundfieldSubmix* SoundfieldSubmix = Cast<const USoundfieldSubmix>(OwningSubmixObject))
344         Объявляет — ISoundfieldFactory* SoundfieldFactory = SoundfieldSubmix->GetSoundfieldFactoryForSubmix();
345         Объявляет — const USoundfieldEncodingSettingsBase* EncodingSettings = SoundfieldSubmix->GetSoundfieldEncodingSettings();
347         Объявляет — TArray<USoundfieldEffectBase*> Effects = SoundfieldSubmix->GetSoundfieldProcessors();
348         Вызывает SetupSoundfieldStreams(EncodingSettings, Effects, SoundfieldFactory)
352 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
353   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
354   Если (bChannelEnabled)
356     Операция — UE_TRACE_LOG(Audio, SubmixLoaded, AudioChannel) << SubmixLoaded.DeviceId(MixerDevice->DeviceID) << SubmixLoaded.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixLoaded.Timestamp(FPlatformTime::Cycles64()) << SubmixLoaded.Name(*OwningSubmixObject->GetPathName()) << SubmixLoaded.NumChannels(NumChannels) << SubmixLoaded.IsMainSubmix(InSoundSubmix == &MixerDevice->GetMainSubmixObject())
```

<a id="sym-1180840"></a>

## Audio::FMixerSubmix::Init::__anon4a9fc7a80102

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 338 · function

```
Audio::FMixerSubmix::Init::__anon4a9fc7a80102()
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [this]
339 Вызывает InitInternal()
```

<a id="sym-1180841"></a>

## Audio::FMixerSubmix::InitInternal

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 367 · function

```
void Audio::FMixerSubmix::InitInternal()
```

AST · строки 367–541

```
370 Вызывает ClearSoundEffectSubmixes()
373 Записывает в bAutoDisable значение OwningSubmixObject->bAutoDisable
374 Записывает в AutoDisableTime значение (double)OwningSubmixObject->AutoDisableTime
375 Записывает в bIsSilent значение false
376 Записывает в bIsCurrentlyDisabled значение false
377 Записывает в SilenceTimeStartSeconds значение -1.0
379 Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
381   Вызывает VolumeMod.Init(MixerDevice->DeviceID, FName("Volume"), false /* bInIsBuffered */, true /* bInValueLinear */)
382   Вызывает WetLevelMod.Init(MixerDevice->DeviceID, FName("Volume"), false /* bInIsBuffered */, true /* bInValueLinear */)
383   Вызывает DryLevelMod.Init(MixerDevice->DeviceID, FName("Volume"), false /* bInIsBuffered */, true /* bInValueLinear */)
386 Если (const USoundSubmix* SoundSubmix = Cast<const USoundSubmix>(OwningSubmixObject))
388   Записывает в VolumeModBaseDb значение FMath::Clamp(SoundSubmix->OutputVolumeModulation.Value, MIN_VOLUME_DECIBELS, 0.0f)
389   Записывает в WetModBaseDb значение FMath::Clamp(SoundSubmix->WetLevelModulation.Value, MIN_VOLUME_DECIBELS, 0.0f)
390   Записывает в DryModBaseDb значение FMath::Clamp(SoundSubmix->DryLevelModulation.Value, MIN_VOLUME_DECIBELS, 0.0f)
392   Записывает в TargetOutputVolume значение Audio::ConvertToLinear(VolumeModBaseDb)
393   Записывает в TargetWetLevel значение Audio::ConvertToLinear(WetModBaseDb)
394   Записывает в TargetDryLevel значение Audio::ConvertToLinear(DryModBaseDb)
396   Записывает в CurrentOutputVolume значение TargetOutputVolume
397   Записывает в CurrentDryLevel значение TargetDryLevel
398   Записывает в CurrentWetLevel значение TargetWetLevel
400   Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
402     Объявляет — TSet<TObjectPtr<USoundModulatorBase>> VolumeModulator = SoundSubmix->OutputVolumeModulation.Modulators;
403     Объявляет — TSet<TObjectPtr<USoundModulatorBase>> WetLevelModulator = SoundSubmix->WetLevelModulation.Modulators;
404     Объявляет — TSet<TObjectPtr<USoundModulatorBase>> DryLevelModulator = SoundSubmix->DryLevelModulation.Modulators;
407     Вызывает SubmixCommand([this, VolMod = MoveTemp(VolumeModulator), WetMod = MoveTemp(WetLevelModulator), DryMod = MoveTemp(DryLevelModulator)]() mutable { UpdateModulationSettings(VolMod, WetMod, DryMod); })
414   Если (SoundSubmix->bSendToAudioLink)
417     Если (IAudioLinkFactory* LinkFactory = MixerDevice->GetAudioLinkFactory())
419       Вызывает check(LinkFactory->GetSettingsClass())
420       Вызывает check(LinkFactory->GetSettingsClass()->GetDefaultObject())
422       Объявляет — const UAudioLinkSettingsAbstract* Settings = !SoundSubmix->AudioLinkSettings ? GetDefault<UAudioLinkSettingsAbstract>(LinkFactory->GetSettingsClass()) : SoundSubmix->AudioLinkSettings.Get();
425       Записывает в AudioLinkInstance значение LinkFactory->CreateSubmixAudioLink({ SoundSubmix, MixerDevice, Settings })
429   Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
431   Записывает в NumSubmixEffects значение 0
432   Вызывает EffectChains.Reset()
434   Если (SoundSubmix->SubmixEffectChain.Num() > 0)
436     Объявляет — FSubmixEffectFadeInfo NewEffectFadeInfo;
437     Записывает в NewEffectFadeInfo.FadeVolume значение FDynamicParameter(1.0f)
438     Записывает в NewEffectFadeInfo.bIsCurrentChain значение true
439     Записывает в NewEffectFadeInfo.bIsBaseEffect значение true
441     Перебор — for (USoundEffectSubmixPreset* EffectPreset : SoundSubmix->SubmixEffectChain)
443       Если (EffectPreset)
445         Операция — ++NumSubmixEffects
447         Объявляет — FSoundEffectSubmixInitData InitData;
448         Записывает в InitData.DeviceID значение MixerDevice->DeviceID
449         Записывает в InitData.SampleRate значение MixerDevice->GetSampleRate()
450         Записывает в InitData.PresetSettings значение nullptr
451         Записывает в InitData.ParentPresetUniqueId значение EffectPreset->GetUniqueID()
454         Объявляет — TSoundEffectSubmixPtr SubmixEffect = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *EffectPreset);
455         Вызывает SubmixEffect->SetEnabled(true)
458         Вызывает NewEffectFadeInfo.EffectChain.Add(SubmixEffect)
462     Вызывает EffectChains.Add(NewEffectFadeInfo)
466   Записывает в NumChannels значение MixerDevice->GetNumDeviceChannels()
467   Объявляет — const int32 NumOutputFrames = MixerDevice->GetNumOutputFrames();
468   Записывает в NumSamples значение NumChannels * NumOutputFrames
470 Иначе
470   Если (const USoundfieldSubmix* SoundfieldSubmix = Cast<const USoundfieldSubmix>(OwningSubmixObject))
472     Объявляет — ISoundfieldFactory* SoundfieldFactory = SoundfieldSubmix->GetSoundfieldFactoryForSubmix();
473     Объявляет — const USoundfieldEncodingSettingsBase* EncodingSettings = SoundfieldSubmix->GetSoundfieldEncodingSettings();
475     Объявляет — TArray<USoundfieldEffectBase*> Effects = SoundfieldSubmix->GetSoundfieldProcessors();
476     Вызывает SetupSoundfieldStreams(EncodingSettings, Effects, SoundfieldFactory)
478   Иначе
478     Если (const UEndpointSubmix* EndpointSubmix = Cast<const UEndpointSubmix>(OwningSubmixObject))
480       Записывает в NumChannels значение MixerDevice->GetNumDeviceChannels()
481       Объявляет — const int32 NumOutputFrames = MixerDevice->GetNumOutputFrames();
482       Записывает в NumSamples значение NumChannels * NumOutputFrames
484       Объявляет — IAudioEndpointFactory* EndpointFactory = EndpointSubmix->GetAudioEndpointForSubmix();
485       Объявляет — const UAudioEndpointSettingsBase* EndpointSettings = EndpointSubmix->GetEndpointSettings();
487       Вызывает SetupEndpoint(EndpointFactory, EndpointSettings)
489     Иначе
489       Если (const USoundfieldEndpointSubmix* SoundfieldEndpointSubmix = Cast<const USoundfieldEndpointSubmix>(OwningSubmixObject))
491         Объявляет — ISoundfieldEndpointFactory* SoundfieldFactory = SoundfieldEndpointSubmix->GetSoundfieldEndpointForSubmix();
492         Объявляет — const USoundfieldEncodingSettingsBase* EncodingSettings = SoundfieldEndpointSubmix->GetEncodingSettings();
494         Если (!SoundfieldFactory)
496           Вызывает UE_LOGF(LogAudio, Display, "Wasn't able to set up soundfield format for submix %ls. Sending to default output.", *OwningSubmixObject->GetName())
497           Завершает вызов без значения
500         Если (!EncodingSettings)
502           Записывает в EncodingSettings значение SoundfieldFactory->GetDefaultEncodingSettings()
504           Если (!ensureMsgf(EncodingSettings, TEXT("Soundfield Endpoint %s did not return default encoding settings! Is ISoundfieldEndpointFactory::GetDefaultEncodingSettings() implemented?"), *SoundfieldFactory->GetEndpointTypeName().ToString()))
506             Завершает вызов без значения
510         Объявляет — TArray<USoundfieldEffectBase*> Effects = SoundfieldEndpointSubmix->GetSoundfieldProcessors();
512         Вызывает SetupSoundfieldStreams(EncodingSettings, Effects, SoundfieldFactory)
514         Если (IsSoundfieldSubmix())
516           Объявляет — const USoundfieldEndpointSettingsBase* EndpointSettings = SoundfieldEndpointSubmix->GetEndpointSettings();
518           Если (!EndpointSettings)
520             Записывает в EndpointSettings значение SoundfieldFactory->GetDefaultEndpointSettings()
522             Если (!ensureMsgf(EndpointSettings, TEXT("Soundfield Endpoint %s did not return default endpoint settings! Is ISoundfieldEndpointFactory::GetDefaultEndpointSettings() implemented?"), *SoundfieldFactory->GetEndpointTypeName().ToString()))
524               Завершает вызов без значения
528           Вызывает SetupEndpoint(SoundfieldFactory, EndpointSettings)
530         Иначе
532           Вызывает UE_LOGF(LogAudio, Display, "Wasn't able to set up soundfield format for submix %ls. Sending to default output.", *OwningSubmixObject->GetName())
533           Вызывает SoundfieldStreams.Reset()
536       Иначе
539         Вызывает checkNoEntry()
```

<a id="sym-1180842"></a>

## Audio::FMixerSubmix::InitInternal::__anon4a9fc7a80202

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 408 · function

```
Audio::FMixerSubmix::InitInternal::__anon4a9fc7a80202()
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [this, VolMod = MoveTemp(VolumeModulator), WetMod = MoveTemp(WetLevelModulator), DryMod = MoveTemp(DryLevelModulator)]
409 Вызывает UpdateModulationSettings(VolMod, WetMod, DryMod)
```

<a id="sym-1180843"></a>

## Audio::FMixerSubmix::DownmixBuffer

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 543 · function

```
void Audio::FMixerSubmix::DownmixBuffer(const int32 InChannels,const FAlignedFloatBuffer & InBuffer,const int32 OutChannels,FAlignedFloatBuffer & OutNewBuffer)
```

AST · строки 543–548

```
545 Объявляет — Audio::FAlignedFloatBuffer MixdownGainsMap;
546 Вызывает Audio::FMixerDevice::Get2DChannelMap(false, InChannels, OutChannels, false, MixdownGainsMap)
547 Вызывает Audio::DownmixBuffer(InChannels, OutChannels, InBuffer, OutNewBuffer, MixdownGainsMap.GetData())
```

<a id="sym-1180844"></a>

## Audio::FMixerSubmix::SetParentSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 550 · function

```
void Audio::FMixerSubmix::SetParentSubmix(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> SubmixWeakPtr)
```

AST · строки 550–579

```
552 Если (ParentSubmix == SubmixWeakPtr)
554   Завершает вызов без значения
557 Объявляет — TSharedPtr<Audio::FMixerSubmix, ESPMode::ThreadSafe> ParentPtr = ParentSubmix.Pin();
558 Если (ParentPtr.IsValid())
560   Объявляет — const uint32 InChildId = GetId();
561   Вызывает ParentPtr->SubmixCommand([this, InChildId, SubmixWeakPtr]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); ChildSubmixes.Remove(InChildId); })
569 Вызывает SubmixCommand([this, SubmixWeakPtr]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); ParentSubmix = SubmixWeakPtr; if (IsSoundfieldSubmix()) { SetupSoundfieldStreamForParent(); } })
```

<a id="sym-1180845"></a>

## Audio::FMixerSubmix::SetParentSubmix::__anon4a9fc7a80302

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 562 · function

```
Audio::FMixerSubmix::SetParentSubmix::__anon4a9fc7a80302()
```

Лямбда AST · строки 562–566

```
561 Захват лямбды — [this, InChildId, SubmixWeakPtr]
563 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
565 Вызывает ChildSubmixes.Remove(InChildId)
```

<a id="sym-1180846"></a>

## Audio::FMixerSubmix::SetParentSubmix::__anon4a9fc7a80402

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 570 · function

```
Audio::FMixerSubmix::SetParentSubmix::__anon4a9fc7a80402()
```

Лямбда AST · строки 570–578

```
569 Захват лямбды — [this, SubmixWeakPtr]
571 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
573 Записывает в ParentSubmix значение SubmixWeakPtr
574 Если (IsSoundfieldSubmix())
576   Вызывает SetupSoundfieldStreamForParent()
```

<a id="sym-1180847"></a>

## Audio::FMixerSubmix::AddChildSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 581 · function

```
void Audio::FMixerSubmix::AddChildSubmix(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> SubmixWeakPtr)
```

AST · строки 581–598

```
583 Вызывает SubmixCommand([this, SubmixWeakPtr]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); TSharedPtr<Audio::FMixerSubmix, ESPMode::ThreadSafe> SubmixSharedPtr = SubmixWeakPtr.Pin(); if (SubmixSharedPtr.IsValid()) { FChildSubmixInfo& ChildSubmixInfo = ChildSubmixes.Emplace(SubmixSharedPtr->GetId(), SubmixWeakPtr); if (IsSoundfieldSubmix()) { SetupSoundfieldEncodingForChild(ChildSubmixInfo); } } })
```

<a id="sym-1180848"></a>

## Audio::FMixerSubmix::AddChildSubmix::__anon4a9fc7a80502

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 584 · function

```
Audio::FMixerSubmix::AddChildSubmix::__anon4a9fc7a80502()
```

Лямбда AST · строки 584–597

```
583 Захват лямбды — [this, SubmixWeakPtr]
585 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
587 Объявляет — TSharedPtr<Audio::FMixerSubmix, ESPMode::ThreadSafe> SubmixSharedPtr = SubmixWeakPtr.Pin();
588 Если (SubmixSharedPtr.IsValid())
590   Объявляет — FChildSubmixInfo& ChildSubmixInfo = ChildSubmixes.Emplace(SubmixSharedPtr->GetId(), SubmixWeakPtr);
592   Если (IsSoundfieldSubmix())
594     Вызывает SetupSoundfieldEncodingForChild(ChildSubmixInfo)
```

<a id="sym-1180849"></a>

## Audio::FMixerSubmix::RemoveChildSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 600 · function

```
void Audio::FMixerSubmix::RemoveChildSubmix(TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> SubmixWeakPtr)
```

AST · строки 600–615

```
602 Объявляет — TSharedPtr<FMixerSubmix, ESPMode::ThreadSafe> SubmixStrongPtr = SubmixWeakPtr.Pin();
603 Если (!SubmixStrongPtr.IsValid())
605   Завершает вызов без значения
608 Объявляет — const uint32 OldIdToRemove = SubmixStrongPtr->GetId();
609 Вызывает SubmixCommand([this, OldIdToRemove]() { AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice); ChildSubmixes.Remove(OldIdToRemove); })
```

<a id="sym-1180850"></a>

## Audio::FMixerSubmix::RemoveChildSubmix::__anon4a9fc7a80602

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 610 · function

```
Audio::FMixerSubmix::RemoveChildSubmix::__anon4a9fc7a80602()
```

Лямбда AST · строки 610–614

```
609 Захват лямбды — [this, OldIdToRemove]
611 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
613 Вызывает ChildSubmixes.Remove(OldIdToRemove)
```

<a id="sym-1180851"></a>

## Audio::FMixerSubmix::RegisterAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 617 · function

```
void Audio::FMixerSubmix::RegisterAudioBus(const Audio::FAudioBusKey & InAudioBusKey,Audio::FPatchInput && InPatchInput)
```

AST · строки 617–631

```
619 Вызывает check(IsInAudioThread())
621 Вызывает SubmixCommand([this, InAudioBusKey, InPatchInput = MoveTemp(InPatchInput)]() { if (!AudioBuses.Contains(InAudioBusKey)) { AudioBuses.Emplace(InAudioBusKey, InPatchInput); } // If we are sending to any audio buses, set up this buffer for potential downmixing AudioBusSendBuffer.SetNumUninitialized(NumSamples * static_cast<int32>(EAudioBusChannels::MaxChannelCount)); })
```

<a id="sym-1180852"></a>

## Audio::FMixerSubmix::RegisterAudioBus::__anon4a9fc7a80702

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 622 · function

```
Audio::FMixerSubmix::RegisterAudioBus::__anon4a9fc7a80702()
```

Лямбда AST · строки 622–630

```
621 Захват лямбды — [this, InAudioBusKey, InPatchInput = MoveTemp(InPatchInput)]
623 Если (!AudioBuses.Contains(InAudioBusKey))
625   Вызывает AudioBuses.Emplace(InAudioBusKey, InPatchInput)
629 Вызывает AudioBusSendBuffer.SetNumUninitialized(NumSamples * static_cast<int32>(EAudioBusChannels::MaxChannelCount))
```

<a id="sym-1180853"></a>

## Audio::FMixerSubmix::UnregisterAudioBus

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 633 · function

```
void Audio::FMixerSubmix::UnregisterAudioBus(const Audio::FAudioBusKey & InAudioBusKey)
```

AST · строки 633–644

```
635 Вызывает check(IsInAudioThread())
637 Вызывает SubmixCommand([this, InAudioBusKey]() { if (AudioBuses.Contains(InAudioBusKey)) { AudioBuses.Remove(InAudioBusKey); } })
```

<a id="sym-1180854"></a>

## Audio::FMixerSubmix::UnregisterAudioBus::__anon4a9fc7a80802

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 638 · function

```
Audio::FMixerSubmix::UnregisterAudioBus::__anon4a9fc7a80802()
```

Лямбда AST · строки 638–643

```
637 Захват лямбды — [this, InAudioBusKey]
639 Если (AudioBuses.Contains(InAudioBusKey))
641   Вызывает AudioBuses.Remove(InAudioBusKey)
```

<a id="sym-1180855"></a>

## Audio::FMixerSubmix::GetSubmixChannels

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 646 · function

```
int32 Audio::FMixerSubmix::GetSubmixChannels() const
```

AST · строки 646–649

```
648 Возвращает NumChannels
```

<a id="sym-1180856"></a>

## Audio::FMixerSubmix::GetParentSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 651 · function

```
TWeakPtr<FMixerSubmix,ESPMode::ThreadSafe> Audio::FMixerSubmix::GetParentSubmix()
```

AST · строки 651–654

```
653 Возвращает ParentSubmix
```

<a id="sym-1180857"></a>

## Audio::FMixerSubmix::GetNumSourceVoices

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 656 · function

```
int32 Audio::FMixerSubmix::GetNumSourceVoices() const
```

Возвращает результат MixerSourceIds.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает MixerSourceIds.Num()
```

<a id="sym-1180858"></a>

## Audio::FMixerSubmix::GetNumEffects

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 661 · function

```
int32 Audio::FMixerSubmix::GetNumEffects() const
```

AST · строки 661–664

```
663 Возвращает NumSubmixEffects
```

<a id="sym-1180859"></a>

## Audio::FMixerSubmix::GetSizeOfSubmixChain

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 666 · function

```
int32 Audio::FMixerSubmix::GetSizeOfSubmixChain() const
```

AST · строки 666–677

```
669 Перебор — for (const FSubmixEffectFadeInfo& Info : EffectChains)
671   Если (Info.bIsCurrentChain)
673     Возвращает Info.EffectChain.Num()
676 Возвращает 0
```

<a id="sym-1180860"></a>

## Audio::FMixerSubmix::AddOrSetSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 679 · function

```
void Audio::FMixerSubmix::AddOrSetSourceVoice(FMixerSourceVoice * InSourceVoice,const float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage)
```

AST · строки 679–682

```
681 Вызывает AddOrSetSourceById(InSourceVoice->GetSourceId(), InSendLevel, InSubmixSendStage)
```

<a id="sym-1180861"></a>

## Audio::FMixerSubmix::AddOrSetSourceById

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 684 · function

```
void Audio::FMixerSubmix::AddOrSetSourceById(const int32 InSourceId,const float InSendLevel,EMixerSourceSubmixSendStage InSubmixSendStage)
```

AST · строки 684–693

```
686 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
688 Объявляет — FSubmixVoiceData NewVoiceData;
689 Записывает в NewVoiceData.SendLevel значение InSendLevel
690 Записывает в NewVoiceData.SubmixSendStage значение InSubmixSendStage
692 Вызывает MixerSourceIds.Add(InSourceId, NewVoiceData)
```

<a id="sym-1180862"></a>

## Audio::FMixerSubmix::AddPatch

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 695 · function

```
FPatchOutputStrongPtr Audio::FMixerSubmix::AddPatch(float InGain)
```

AST · строки 695–704

```
697 Если (IsSoundfieldSubmix())
699   Вызывает UE_LOGF(LogAudioMixer, Warning, "Patch listening to SoundfieldSubmixes is not supported.")
700   Возвращает nullptr
703 Возвращает PatchSplitter.AddNewPatch(NumSamples, InGain)
```

<a id="sym-1180863"></a>

## Audio::FMixerSubmix::RemoveSourceVoice

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 706 · function

```
void Audio::FMixerSubmix::RemoveSourceVoice(FMixerSourceVoice * InSourceVoice)
```

AST · строки 706–709

```
708 Вызывает RemoveSourceById(InSourceVoice->GetSourceId())
```

<a id="sym-1180864"></a>

## Audio::FMixerSubmix::RemoveSourceById

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 711 · function

```
void Audio::FMixerSubmix::RemoveSourceById(const int32 InSourceId)
```

AST · строки 711–725

```
713 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
716 Объявляет — uint32 SourceEncoderID = INDEX_NONE;
717 Объявляет — const FSubmixVoiceData* MixerSourceVoiceData = MixerSourceIds.Find(InSourceId);
720 Если (MixerSourceVoiceData)
722   Объявляет — int32 NumRemoved = MixerSourceIds.Remove(InSourceId);
723   Вызывает AUDIO_MIXER_CHECK(NumRemoved == 1)
```

<a id="sym-1180865"></a>

## Audio::FMixerSubmix::AddSoundEffectSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 727 · function

```
void Audio::FMixerSubmix::AddSoundEffectSubmix(FSoundEffectSubmixPtr InSoundEffectSubmix)
```

AST · строки 727–766

```
729 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
730 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
732 Объявляет — uint32 SubmixPresetId = InSoundEffectSubmix->GetParentPresetId();
735 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
737   Перебор — for (FSoundEffectSubmixPtr& Effect : FadeInfo.EffectChain)
739     Если (Effect.IsValid() && Effect->GetParentPresetId() == SubmixPresetId)
742       Завершает вызов без значения
747 Операция — ++NumSubmixEffects
748 Если (EffectChains.Num() > 0)
750   Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
752     Если (FadeInfo.bIsCurrentChain)
754       Вызывает FadeInfo.EffectChain.Add(InSoundEffectSubmix)
755       Завершает вызов без значения
759 Иначе
761   Объявляет — FSubmixEffectFadeInfo& NewSubmixEffectChain = EffectChains.Add_GetRef(FSubmixEffectFadeInfo());
762   Записывает в NewSubmixEffectChain.bIsCurrentChain значение true
763   Записывает в NewSubmixEffectChain.FadeVolume значение FDynamicParameter(1.0f)
764   Вызывает NewSubmixEffectChain.EffectChain.Add(InSoundEffectSubmix)
```

<a id="sym-1180866"></a>

## Audio::FMixerSubmix::RemoveSoundEffectSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 768 · function

```
void Audio::FMixerSubmix::RemoveSoundEffectSubmix(uint32 SubmixPresetId)
```

AST · строки 768–788

```
770 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
771 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
773 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
775   Перебор — for (FSoundEffectSubmixPtr& EffectInstance : FadeInfo.EffectChain)
777     Если (EffectInstance.IsValid())
779       Если (EffectInstance->GetParentPresetId() == SubmixPresetId)
781         Вызывает EffectInstance.Reset()
782         Операция — --NumSubmixEffects
783         Завершает вызов без значения
```

<a id="sym-1180867"></a>

## Audio::FMixerSubmix::RemoveSoundEffectSubmixAtIndex

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 790 · function

```
void Audio::FMixerSubmix::RemoveSoundEffectSubmixAtIndex(int32 InIndex)
```

AST · строки 790–810

```
792 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
794 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
796   Если (FadeInfo.bIsCurrentChain)
798     Если (InIndex >= 0 && InIndex < FadeInfo.EffectChain.Num())
800       Объявляет — FSoundEffectSubmixPtr& EffectInstance = FadeInfo.EffectChain[InIndex];
801       Если (EffectInstance.IsValid())
803         Вызывает EffectInstance.Reset()
804         Операция — --NumSubmixEffects
807     Завершает вызов без значения
```

<a id="sym-1180868"></a>

## Audio::FMixerSubmix::ClearSoundEffectSubmixes

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 812 · function

```
void Audio::FMixerSubmix::ClearSoundEffectSubmixes()
```

AST · строки 812–850

```
814 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
816 Объявляет — TArray<TSoundEffectSubmixPtr> SubmixEffectsToReset;
818 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
820   Перебор — for (FSoundEffectSubmixPtr& EffectInstance : FadeInfo.EffectChain)
822     Если (EffectInstance.IsValid())
824       Вызывает SubmixEffectsToReset.Add(EffectInstance)
828   Вызывает FadeInfo.EffectChain.Reset()
834 Если (!SubmixEffectsToReset.IsEmpty())
836   Вызывает AsyncTask(ENamedThreads::GameThread, [GTSubmixEffects = MoveTemp(SubmixEffectsToReset)]() mutable { FAudioThread::RunCommandOnAudioThread([ATSubmixEffects = MoveTemp(GTSubmixEffects)]() mutable { for (const TSoundEffectSubmixPtr& SubmixPtr : ATSubmixEffects) { USoundEffectPreset::UnregisterInstance(SubmixPtr); } }); })
848 Записывает в NumSubmixEffects значение 0
849 Вызывает EffectChains.Reset()
```

<a id="sym-1180869"></a>

## Audio::FMixerSubmix::ClearSoundEffectSubmixes::__anon4a9fc7a80902

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 837 · function

```
Audio::FMixerSubmix::ClearSoundEffectSubmixes::__anon4a9fc7a80902()
```

Лямбда AST · строки 837–845

```
836 Захват лямбды — [GTSubmixEffects = MoveTemp(SubmixEffectsToReset)]
838 Вызывает FAudioThread::RunCommandOnAudioThread([ATSubmixEffects = MoveTemp(GTSubmixEffects)]() mutable { for (const TSoundEffectSubmixPtr& SubmixPtr : ATSubmixEffects) { USoundEffectPreset::UnregisterInstance(SubmixPtr); } })
```

<a id="sym-1180870"></a>

## Audio::FMixerSubmix::ClearSoundEffectSubmixes::__anon4a9fc7a80902::__anon4a9fc7a80a02

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 839 · function

```
Audio::FMixerSubmix::ClearSoundEffectSubmixes::__anon4a9fc7a80902::__anon4a9fc7a80a02()
```

Лямбда AST · строки 839–844

```
838 Захват лямбды — [ATSubmixEffects = MoveTemp(GTSubmixEffects)]
840 Перебор — for (const TSoundEffectSubmixPtr& SubmixPtr : ATSubmixEffects)
842   Вызывает USoundEffectPreset::UnregisterInstance(SubmixPtr)
```

<a id="sym-1180871"></a>

## Audio::FMixerSubmix::SetSubmixEffectChainOverride

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 852 · function

```
void Audio::FMixerSubmix::SetSubmixEffectChainOverride(const TArray<FSoundEffectSubmixPtr> & InSubmixEffectPresetChain,float InFadeTimeSec)
```

AST · строки 852–868

```
854 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
857 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
859   Записывает в FadeInfo.bIsCurrentChain значение false
860   Вызывает FadeInfo.FadeVolume.Set(0.0f, InFadeTimeSec)
863 Объявляет — FSubmixEffectFadeInfo& NewSubmixEffectChain = EffectChains.Add_GetRef(FSubmixEffectFadeInfo());
864 Записывает в NewSubmixEffectChain.bIsCurrentChain значение true
865 Записывает в NewSubmixEffectChain.FadeVolume значение FDynamicParameter(0.0f)
866 Вызывает NewSubmixEffectChain.FadeVolume.Set(1.0f, InFadeTimeSec)
867 Записывает в NewSubmixEffectChain.EffectChain значение InSubmixEffectPresetChain
```

<a id="sym-1180872"></a>

## Audio::FMixerSubmix::ClearSubmixEffectChainOverride

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 870 · function

```
void Audio::FMixerSubmix::ClearSubmixEffectChainOverride(float InFadeTimeSec)
```

AST · строки 870–888

```
872 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
875 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
877   Если (FadeInfo.bIsBaseEffect)
879     Записывает в FadeInfo.bIsCurrentChain значение true
880     Вызывает FadeInfo.FadeVolume.Set(1.0f, InFadeTimeSec)
882   Иначе
884     Записывает в FadeInfo.bIsCurrentChain значение false
885     Вызывает FadeInfo.FadeVolume.Set(0.0f, InFadeTimeSec)
```

<a id="sym-1180873"></a>

## Audio::FMixerSubmix::ReplaceSoundEffectSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 890 · function

```
void Audio::FMixerSubmix::ReplaceSoundEffectSubmix(int32 InIndex,FSoundEffectSubmixPtr InEffectInstance)
```

AST · строки 890–905

```
892 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
894 Перебор — for (FSubmixEffectFadeInfo& FadeInfo : EffectChains)
896   Если (FadeInfo.bIsCurrentChain)
898     Если (FadeInfo.EffectChain.IsValidIndex(InIndex))
900       Записывает в FadeInfo.EffectChain[InIndex] значение InEffectInstance
902     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1180874"></a>

## Audio::FMixerSubmix::SetBackgroundMuted

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 907 · function

```
void Audio::FMixerSubmix::SetBackgroundMuted(bool bInMuted)
```

AST · строки 907–913

```
909 Вызывает SubmixCommand([this, bInMuted]() { bIsBackgroundMuted = bInMuted; })
```

<a id="sym-1180875"></a>

## Audio::FMixerSubmix::SetBackgroundMuted::__anon4a9fc7a80b02

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 910 · function

```
Audio::FMixerSubmix::SetBackgroundMuted::__anon4a9fc7a80b02()
```

Лямбда AST · строки 910–912

```
909 Захват лямбды — [this, bInMuted]
911 Записывает в bIsBackgroundMuted значение bInMuted
```

<a id="sym-1180876"></a>

## Audio::FMixerSubmix::MixBufferDownToMono

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 915 · function

```
void Audio::FMixerSubmix::MixBufferDownToMono(const FAlignedFloatBuffer & InBuffer,int32 NumInputChannels,FAlignedFloatBuffer & OutBuffer)
```

AST · строки 915–936

```
917 Вызывает check(NumInputChannels > 0)
919 Объявляет — int32 NumFrames = InBuffer.Num() / NumInputChannels;
920 Вызывает OutBuffer.Reset()
921 Вызывает OutBuffer.AddZeroed(NumFrames)
923 Объявляет — const float* InData = InBuffer.GetData();
924 Объявляет — float* OutData = OutBuffer.GetData();
926 Объявляет — const float GainFactor = 1.0f / FMath::Sqrt((float) NumInputChannels);
928 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
930   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumInputChannels; ChannelIndex++)
932     Объявляет — const int32 InputIndex = FrameIndex * NumInputChannels + ChannelIndex;
933     Обновляет OutData[FrameIndex] операцией += с InData[InputIndex] * GainFactor
```

<a id="sym-1180877"></a>

## Audio::FMixerSubmix::SetupSoundfieldEncodersForChildren

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 938 · function

```
void Audio::FMixerSubmix::SetupSoundfieldEncodersForChildren()
```

AST · строки 938–949

```
940 Вызывает check(SoundfieldStreams.Factory)
941 Вызывает check(SoundfieldStreams.Settings.IsValid())
944 Перебор — for (auto& Iter : ChildSubmixes)
946   Объявляет — FChildSubmixInfo& ChildSubmix = Iter.Value;
947   Вызывает SetupSoundfieldEncodingForChild(ChildSubmix)
```

<a id="sym-1180878"></a>

## Audio::FMixerSubmix::SetupSoundfieldEncodingForChild

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 951 · function

```
void Audio::FMixerSubmix::SetupSoundfieldEncodingForChild(FChildSubmixInfo & InChild)
```

AST · строки 951–984

```
953 Объявляет — TSharedPtr<Audio::FMixerSubmix, ESPMode::ThreadSafe> SubmixPtr = InChild.SubmixPtr.Pin();
955 Если (SubmixPtr.IsValid())
957   Вызывает check(SoundfieldStreams.Factory && SoundfieldStreams.Settings.IsValid())
960   Если (!SubmixPtr->IsSoundfieldSubmix() && SoundfieldStreams.Factory->ShouldEncodeAllStreamsIndependently(*SoundfieldStreams.Settings))
962     Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
963     Записывает в InChild.Encoder значение SoundfieldStreams.Factory->CreateEncoderStream(InitParams, *SoundfieldStreams.Settings)
965   Иначе
965     Если (SubmixPtr->IsSoundfieldSubmix())
968       Записывает в InChild.Transcoder значение GetTranscoderForChildSubmix(SubmixPtr)
972   Объявляет — const bool bNeedsDownmixedChildEncoder = !SoundfieldStreams.DownmixedChildrenEncoder.IsValid();
973   Объявляет — const bool bUsingUniqueEncoderForEachChildSubmix = !SoundfieldStreams.Factory->ShouldEncodeAllStreamsIndependently(*SoundfieldStreams.Settings);
975   Если (bNeedsDownmixedChildEncoder && bUsingUniqueEncoderForEachChildSubmix)
977     Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
978     Записывает в SoundfieldStreams.DownmixedChildrenEncoder значение SoundfieldStreams.Factory->CreateEncoderStream(InitParams, *SoundfieldStreams.Settings)
```

<a id="sym-1180879"></a>

## Audio::FMixerSubmix::SetupSoundfieldStreamForParent

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 986 · function

```
void Audio::FMixerSubmix::SetupSoundfieldStreamForParent()
```

AST · строки 986–998

```
988 Объявляет — TSharedPtr<FMixerSubmix, ESPMode::ThreadSafe> ParentSubmixSharedPtr = ParentSubmix.Pin();
990 Если (ParentSubmixSharedPtr.IsValid() && !ParentSubmixSharedPtr->IsSoundfieldSubmix())
993   Вызывает SetUpSoundfieldPositionalData(ParentSubmixSharedPtr)
995   Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
996   Записывает в SoundfieldStreams.ParentDecoder значение SoundfieldStreams.Factory->CreateDecoderStream(InitParams, *SoundfieldStreams.Settings)
```

<a id="sym-1180880"></a>

## Audio::FMixerSubmix::SetUpSoundfieldPositionalData

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1000 · function

```
void Audio::FMixerSubmix::SetUpSoundfieldPositionalData(const TSharedPtr<Audio::FMixerSubmix,ESPMode::ThreadSafe> & InParentSubmix)
```

AST · строки 1000–1011

```
1003 Вызывает check(InParentSubmix.IsValid())
1005 Объявляет — const int32 NumParentChannels = InParentSubmix->GetSubmixChannels();
1006 Записывает в SoundfieldStreams.CachedPositionalData.NumChannels значение NumParentChannels
1007 Записывает в SoundfieldStreams.CachedPositionalData.ChannelPositions значение MixerDevice->GetDefaultPositionMap(NumParentChannels)
1010 Записывает в SoundfieldStreams.CachedPositionalData.Rotation значение FQuat::Identity
```

<a id="sym-1180881"></a>

## Audio::FMixerSubmix::MixInSource

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1013 · function

```
void Audio::FMixerSubmix::MixInSource(const ISoundfieldAudioPacket & InAudio,const ISoundfieldEncodingSettingsProxy & InSettings,ISoundfieldAudioPacket & PacketToSumTo)
```

AST · строки 1013–1025

```
1015 Вызывает check(SoundfieldStreams.Mixer.IsValid())
1017 Объявляет — FSoundfieldMixerInputData InputData = { InAudio, // InputPacket InSettings, // EncodingSettings 1.0f // SendLevel };
1024 Вызывает SoundfieldStreams.Mixer->MixTogether(InputData, PacketToSumTo)
```

<a id="sym-1180882"></a>

## Audio::FMixerSubmix::UpdateListenerRotation

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1027 · function

```
void Audio::FMixerSubmix::UpdateListenerRotation(const FQuat & InRotation)
```

Выполняет присваивание SoundfieldStreams.CachedPositionalData.Rotation из InRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1027–1030

```
1029 Записывает в SoundfieldStreams.CachedPositionalData.Rotation значение InRotation
```

<a id="sym-1180883"></a>

## Audio::FMixerSubmix::MixInChildSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1032 · function

```
void Audio::FMixerSubmix::MixInChildSubmix(FChildSubmixInfo & Child,ISoundfieldAudioPacket & PacketToSumTo)
```

AST · строки 1032–1099

```
1034 Вызывает check(IsSoundfieldSubmix())
1037 Вызывает check(!(Child.Encoder.IsValid() && Child.Transcoder.IsValid()))
1039 Объявляет — TSharedPtr<FMixerSubmix, ESPMode::ThreadSafe> ChildSubmixSharedPtr = Child.SubmixPtr.Pin();
1040 Если (ChildSubmixSharedPtr.IsValid())
1042   Если (!ChildSubmixSharedPtr->IsSoundfieldSubmix())
1045     Вызывает ScratchBuffer.Reset(ChildSubmixSharedPtr->NumSamples)
1046     Вызывает ScratchBuffer.AddZeroed(ChildSubmixSharedPtr->NumSamples)
1051     Если (Child.Encoder.IsValid())
1053       Вызывает ChildSubmixSharedPtr->ProcessAudio(ScratchBuffer)
1056       Объявляет — FSoundfieldEncoderInputData InputData = { ScratchBuffer, /* AudioBuffer */ ChildSubmixSharedPtr->NumChannels, /* NumChannels */ *SoundfieldStreams.Settings, /** InputSettings */ SoundfieldStreams.CachedPositionalData /** PosititonalData */ };
1063       Вызывает Child.Encoder->EncodeAndMixIn(InputData, PacketToSumTo)
1065     Иначе
1068       Вызывает ChildSubmixSharedPtr->ProcessAudio(ScratchBuffer)
1071   Иначе
1071     Если (Child.Transcoder.IsValid())
1074       Если (!Child.IncomingPacketToTranscode.IsValid())
1076         Записывает в Child.IncomingPacketToTranscode значение ChildSubmixSharedPtr->SoundfieldStreams.Factory->CreateEmptyPacket()
1078       Иначе
1080         Вызывает Child.IncomingPacketToTranscode->Reset()
1083       Вызывает check(Child.IncomingPacketToTranscode.IsValid())
1085       Вызывает ChildSubmixSharedPtr->ProcessAudio(*Child.IncomingPacketToTranscode)
1087       Вызывает Child.Transcoder->TranscodeAndMixIn(*Child.IncomingPacketToTranscode, ChildSubmixSharedPtr->GetSoundfieldSettings(), PacketToSumTo, *SoundfieldStreams.Settings)
1089     Иначе
1092       Вызывает ChildSubmixSharedPtr->ProcessAudio(PacketToSumTo)
1097   Вызывает UpdateListenerRotation(ChildSubmixSharedPtr->SoundfieldStreams.CachedPositionalData.Rotation)
```

<a id="sym-1180884"></a>

## Audio::FMixerSubmix::IsSoundfieldSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1101 · function

```
bool Audio::FMixerSubmix::IsSoundfieldSubmix() const
```

Результат определяет оператор != для левого операнда SoundfieldStreams.Factory и правого операнда nullptr.

AST · строки 1101–1104

```
1103 Возвращает SoundfieldStreams.Factory != nullptr
```

<a id="sym-1180885"></a>

## Audio::FMixerSubmix::IsDefaultEndpointSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1106 · function

```
bool Audio::FMixerSubmix::IsDefaultEndpointSubmix() const
```

AST · строки 1106–1109

```
1108 Возвращает !ParentSubmix.IsValid() && !(EndpointData.SoundfieldEndpoint.IsValid() || EndpointData.NonSoundfieldEndpoint.IsValid())
```

<a id="sym-1180886"></a>

## Audio::FMixerSubmix::IsExternalEndpointSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1111 · function

```
bool Audio::FMixerSubmix::IsExternalEndpointSubmix() const
```

AST · строки 1111–1114

```
1113 Возвращает !ParentSubmix.IsValid() && (EndpointData.SoundfieldEndpoint.IsValid() || EndpointData.NonSoundfieldEndpoint.IsValid())
```

<a id="sym-1180887"></a>

## Audio::FMixerSubmix::IsSoundfieldEndpointSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1116 · function

```
bool Audio::FMixerSubmix::IsSoundfieldEndpointSubmix() const
```

AST · строки 1116–1119

```
1118 Возвращает !ParentSubmix.IsValid() && IsSoundfieldSubmix()
```

<a id="sym-1180888"></a>

## Audio::FMixerSubmix::IsDummyEndpointSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1121 · function

```
bool Audio::FMixerSubmix::IsDummyEndpointSubmix() const
```

AST · строки 1121–1131

```
1123 Если (EndpointData.NonSoundfieldEndpoint.IsValid())
1125   Возвращает !EndpointData.NonSoundfieldEndpoint->IsImplemented()
1127 Иначе
1129   Возвращает false
```

<a id="sym-1180889"></a>

## Audio::FMixerSubmix::GetSoundfieldFormat

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1133 · function

```
FName Audio::FMixerSubmix::GetSoundfieldFormat() const
```

AST · строки 1133–1143

```
1135 Если (IsSoundfieldSubmix())
1137   Возвращает SoundfieldStreams.Factory->GetSoundfieldFormatName()
1139 Иначе
1141   Возвращает ISoundfieldFactory::GetFormatNameForNoEncoding()
```

<a id="sym-1180890"></a>

## Audio::FMixerSubmix::GetSoundfieldSettings

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1145 · function

```
ISoundfieldEncodingSettingsProxy & Audio::FMixerSubmix::GetSoundfieldSettings()
```

Границы Ctags · строки 1145–1151

```
1147 Вызывает check(IsSoundfieldSubmix())
1148 Вызывает check(SoundfieldStreams.Settings.IsValid())
1150 Возвращает *SoundfieldStreams.Settings
```

<a id="sym-1180891"></a>

## Audio::FMixerSubmix::GetInitializationParamsForSoundfieldStream

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1153 · function

```
FAudioPluginInitializationParams Audio::FMixerSubmix::GetInitializationParamsForSoundfieldStream()
```

AST · строки 1153–1165

```
1155 Объявляет — FAudioPluginInitializationParams InitializationParams;
1156 Записывает в InitializationParams.AudioDevicePtr значение MixerDevice
1157 Записывает в InitializationParams.BufferLength значение MixerDevice ? MixerDevice->GetNumOutputFrames() : 0
1158 Записывает в InitializationParams.NumOutputChannels значение MixerDevice ? MixerDevice->GetNumDeviceChannels() : 0
1159 Записывает в InitializationParams.SampleRate значение MixerDevice ? MixerDevice->SampleRate : 0.0f
1162 Записывает в InitializationParams.NumSources значение 1
1164 Возвращает InitializationParams
```

<a id="sym-1180892"></a>

## Audio::FMixerSubmix::GetDefaultPositionalDataForAudioDevice

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1167 · function

```
FSoundfieldSpeakerPositionalData Audio::FMixerSubmix::GetDefaultPositionalDataForAudioDevice()
```

AST · строки 1167–1177

```
1169 Объявляет — FSoundfieldSpeakerPositionalData PositionalData;
1170 Записывает в PositionalData.NumChannels значение MixerDevice->GetNumDeviceChannels()
1171 Записывает в PositionalData.ChannelPositions значение MixerDevice->GetDefaultPositionMap(PositionalData.NumChannels)
1174 Записывает в PositionalData.Rotation значение FQuat::Identity
1176 Возвращает PositionalData
```

<a id="sym-1180893"></a>

## Audio::FMixerSubmix::GetTranscoderForChildSubmix

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1179 · function

```
TUniquePtr<ISoundfieldTranscodeStream> Audio::FMixerSubmix::GetTranscoderForChildSubmix(const TSharedPtr<Audio::FMixerSubmix,ESPMode::ThreadSafe> & InChildSubmix)
```

AST · строки 1179–1216

```
1181 Вызывает check(InChildSubmix.IsValid())
1182 Вызывает check(IsSoundfieldSubmix() && InChildSubmix->IsSoundfieldSubmix())
1183 Вызывает check(SoundfieldStreams.Settings.IsValid() && InChildSubmix->SoundfieldStreams.Settings.IsValid())
1185 Если (GetSoundfieldFormat() != InChildSubmix->GetSoundfieldFormat())
1187   Объявляет — ISoundfieldFactory* ChildFactory = InChildSubmix->GetSoundfieldFactory();
1189   Если (SoundfieldStreams.Factory->CanTranscodeFromSoundfieldFormat(InChildSubmix->GetSoundfieldFormat(), *InChildSubmix->SoundfieldStreams.Settings))
1191     Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
1192     Возвращает SoundfieldStreams.Factory->CreateTranscoderStream(InChildSubmix->GetSoundfieldFormat(), InChildSubmix->GetSoundfieldSettings(), SoundfieldStreams.Factory->GetSoundfieldFormatName(), GetSoundfieldSettings(), InitParams)
1194   Иначе
1194     Если (ChildFactory->CanTranscodeToSoundfieldFormat(GetSoundfieldFormat(), GetSoundfieldSettings()))
1196       Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
1197       Возвращает ChildFactory->CreateTranscoderStream(InChildSubmix->GetSoundfieldFormat(), InChildSubmix->GetSoundfieldSettings(), SoundfieldStreams.Factory->GetSoundfieldFormatName(), GetSoundfieldSettings(), InitParams)
1199     Иначе
1201       Возвращает nullptr
1204 Иначе
1206   Если (SoundfieldStreams.Factory->IsTranscodeRequiredBetweenSettings(*InChildSubmix->SoundfieldStreams.Settings, *SoundfieldStreams.Settings))
1208     Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
1209     Возвращает SoundfieldStreams.Factory->CreateTranscoderStream(InChildSubmix->GetSoundfieldFormat(), InChildSubmix->GetSoundfieldSettings(), SoundfieldStreams.Factory->GetSoundfieldFormatName(), GetSoundfieldSettings(), InitParams)
1211   Иначе
1213     Возвращает nullptr
```

<a id="sym-1180894"></a>

## Audio::FMixerSubmix::PumpCommandQueue

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1218 · function

```
void Audio::FMixerSubmix::PumpCommandQueue()
```

AST · строки 1218–1225

```
1220 Объявляет — TFunction<void()> Command;
1221 Цикл с условием — while (CommandQueue.Dequeue(Command))
1223   Вызывает Command()
```

<a id="sym-1180895"></a>

## Audio::FMixerSubmix::SubmixCommand

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1227 · function

```
void Audio::FMixerSubmix::SubmixCommand(TFunction<void ()> Command)
```

AST · строки 1227–1230

```
1229 Вызывает CommandQueue.Enqueue(MoveTemp(Command))
```

<a id="sym-1180896"></a>

## Audio::FMixerSubmix::IsOwnerValid

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1232 · function

```
bool Audio::FMixerSubmix::IsOwnerValid() const
```

Возвращает результат OwningSubmixObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1235

```
1234 Возвращает OwningSubmixObject.IsValid()
```

<a id="sym-1180897"></a>

## Audio::FMixerSubmix::IsValid

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1237 · function

```
bool Audio::FMixerSubmix::IsValid() const
```

Возвращает результат OwningSubmixObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1240

```
1239 Возвращает OwningSubmixObject.IsValid()
```

<a id="sym-1180898"></a>

## Audio::FMixerSubmix::IsRenderingAudio

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1242 · function

```
bool Audio::FMixerSubmix::IsRenderingAudio() const
```

AST · строки 1242–1291

```
1245 Если (!bAutoDisable)
1247   Возвращает true
1252 Объявляет — FScopeLock Lock(&BufferListenerCriticalSection);
1253 Перебор — for (const TWeakPtr<ISubmixBufferListener>& BufferListenerWeakPtr : BufferListenerPtrs)
1255   Если (TSharedPtr<ISubmixBufferListener> BufferListener = BufferListenerWeakPtr.Pin())
1257     Если (BufferListener->IsRenderingAudio())
1259       Возвращает true
1266 Если (MixerSourceIds.Num() == 0 && SilenceTimeStartSeconds >= 0.0)
1269   Объявляет — double AudioClock = MixerDevice->GetAudioClock();
1270   Объявляет — double TimeSinceSilent = AudioClock - SilenceTimeStartSeconds;
1273   Если (TimeSinceSilent > AutoDisableTime)
1275     Перебор — for (auto& ChildSubmixEntry : ChildSubmixes)
1277       Объявляет — TSharedPtr<Audio::FMixerSubmix, ESPMode::ThreadSafe> ChildSubmix = ChildSubmixEntry.Value.SubmixPtr.Pin();
1280       Если (ChildSubmix && ChildSubmix->IsRenderingAudio())
1282         Возвращает true
1287     Возвращает false
1290 Возвращает true
```

<a id="sym-1180899"></a>

## Audio::FMixerSubmix::SetAutoDisable

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1293 · function

```
void Audio::FMixerSubmix::SetAutoDisable(bool bInAutoDisable)
```

Выполняет присваивание bAutoDisable из bInAutoDisable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1293–1296

```
1295 Записывает в bAutoDisable значение bInAutoDisable
```

<a id="sym-1180900"></a>

## Audio::FMixerSubmix::SetAutoDisableTime

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1298 · function

```
void Audio::FMixerSubmix::SetAutoDisableTime(float InAutoDisableTime)
```

Выполняет присваивание AutoDisableTime из InAutoDisableTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1298–1301

```
1300 Записывает в AutoDisableTime значение InAutoDisableTime
```

<a id="sym-1180901"></a>

## Audio::FMixerSubmix::UpdateDebugVolume

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1303 · function

```
void Audio::FMixerSubmix::UpdateDebugVolume()
```

AST · строки 1303–1331

```
1305 Вызывает check(IsInAudioThread())
1307 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1308   Объявляет — FAudioDeviceManager* const DeviceManager = FAudioDeviceManager::Get();
1309   Если (DeviceManager)
1311     Объявляет — const Audio::FAudioDebugger& Debugger = DeviceManager->GetDebugger();
1313     Если (!Debugger.IsSubmixMuteOrSoloActive())
1315       Вызывает DebugVolume.store(1.0f, std::memory_order_relaxed)
1316       Завершает вызов без значения
1319     Объявляет — bool bIsSoloed = false;
1320     Объявляет — bool bIsMuted = false;
1321     Объявляет — FString Reason;
1323     Вызывает Debugger.QuerySoloMuteSubmix(SubmixName, bIsSoloed, bIsMuted, Reason)
1325     Вызывает DebugVolume.store(bIsMuted ? 0.0f : 1.0f, std::memory_order_relaxed)
1326     Завершает вызов без значения
1330 Вызывает DebugVolume.store(1.0f, std::memory_order_relaxed)
```

<a id="sym-1180902"></a>

## Audio::FMixerSubmix::ProcessAudio

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1333 · function

```
void Audio::FMixerSubmix::ProcessAudio(FAlignedFloatBuffer & OutAudioBuffer)
```

AST · строки 1333–1831

```
1335 Вызывает AUDIO_MIXER_CHECK_AUDIO_PLAT_THREAD(MixerDevice)
1338 Если (NumChannels != MixerDevice->GetNumDeviceChannels())
1341   Записывает в NumChannels значение MixerDevice->GetNumDeviceChannels()
1343   Если (IsSoundfieldSubmix())
1346     Вызывает SetupSoundfieldStreamForParent()
1351 Если (!ensure(NumChannels != 0 && NumChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS))
1353   Завершает вызов без значения
1358 Если (IsSoundfieldSubmix())
1360   Объявляет — FScopeLock ScopeLock(&SoundfieldStreams.StreamsLock);
1363   Если (!SoundfieldStreams.MixedDownAudio.IsValid())
1365     Записывает в SoundfieldStreams.MixedDownAudio значение SoundfieldStreams.Factory->CreateEmptyPacket()
1367   Иначе
1369     Вызывает SoundfieldStreams.MixedDownAudio->Reset()
1372   Вызывает check(SoundfieldStreams.MixedDownAudio.IsValid())
1374   Вызывает ProcessAudio(*SoundfieldStreams.MixedDownAudio)
1376   Если (!SoundfieldStreams.ParentDecoder.IsValid())
1378     Завершает вызов без значения
1382   Объявляет — FSoundfieldDecoderInputData DecoderInput = { *SoundfieldStreams.MixedDownAudio, /* SoundfieldBuffer */ SoundfieldStreams.CachedPositionalData, /* PositionalData */ MixerDevice ? MixerDevice->GetNumOutputFrames() : 0, /* NumFrames */ MixerDevice ? MixerDevice->GetSampleRate() : 0.0f /* SampleRate */ };
1390   Объявляет — FSoundfieldDecoderOutputData DecoderOutput = { OutAudioBuffer };
1392   Вызывает SoundfieldStreams.ParentDecoder->DecodeAndMixIn(DecoderInput, DecoderOutput)
1393   Завершает вызов без значения
1395 Иначе
1398   Вызывает PumpCommandQueue()
1401 Объявляет — const int32 NumOutputFrames = OutAudioBuffer.Num() / NumChannels;
1402 Записывает в NumSamples значение NumChannels * NumOutputFrames
1404 Вызывает InputBuffer.Reset(NumSamples)
1405 Вызывает InputBuffer.AddZeroed(NumSamples)
1407 Объявляет — float* BufferPtr = InputBuffer.GetData();
1410 Если (bAutoDisable && !IsRenderingAudio() && !bNeverDisableSubmixes)
1412   Если (!bIsCurrentlyDisabled)
1414     Записывает в bIsCurrentlyDisabled значение true
1416     Если (MixerSubmixCVars::bRemoveModulatorsOnDisabledSubmixes)
1418       Вызывает VolumeMod.ClearModulators()
1419       Вызывает WetLevelMod.ClearModulators()
1420       Вызывает DryLevelMod.ClearModulators()
1423     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1424       Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
1425       Если (bChannelEnabled && OwningSubmixObject.IsValid())
1427         Объявляет — TArray<float> SilentEnvelopeValues;
1428         Вызывает SilentEnvelopeValues.Init(0.0f, NumChannels)
1430         Операция — UE_TRACE_LOG(Audio, SubmixEnvelopeValues, AudioMixerChannel) << SubmixEnvelopeValues.DeviceId(MixerDevice->DeviceID) << SubmixEnvelopeValues.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixEnvelopeValues.Timestamp(FPlatformTime::Cycles64()) << SubmixEnvelopeValues.EnvelopeValues(SilentEnvelopeValues.GetData(), NumChannels)
1438     Вызывает UE_CLOGF(LogSubmixEnablementCVar == 1, LogAudioMixer, Verbose, "Submix Disabled. Num Sources: %d, Time Silent: %.2f, Disablement Threshold: %.2f, Submix Name: %ls", MixerSourceIds.Num(), (float)(MixerDevice->GetAudioClock() - SilenceTimeStartSeconds), AutoDisableTime, *SubmixName)
1447   Вызывает SendAudioToSubmixBufferListeners(InputBuffer)
1448   Вызывает SendAudioToRegisteredAudioBuses(InputBuffer)
1449   Завершает вызов без значения
1452 Если (bIsCurrentlyDisabled)
1454   Если (MixerSubmixCVars::bRemoveModulatorsOnDisabledSubmixes)
1456     Если (const USoundSubmix* SoundSubmix = Cast<const USoundSubmix>(OwningSubmixObject))
1458       Объявляет — const TSet<TObjectPtr<USoundModulatorBase>>& VolumeModulator = SoundSubmix->OutputVolumeModulation.Modulators;
1459       Объявляет — const TSet<TObjectPtr<USoundModulatorBase>>& WetLevelModulator = SoundSubmix->WetLevelModulation.Modulators;
1460       Объявляет — const TSet<TObjectPtr<USoundModulatorBase>>& DryLevelModulator = SoundSubmix->DryLevelModulation.Modulators;
1461       Вызывает UpdateModulationSettings(VolumeModulator, WetLevelModulator, DryLevelModulator)
1465   Записывает в bIsCurrentlyDisabled значение false
1466   Вызывает UE_CLOGF(LogSubmixEnablementCVar == 1, LogAudioMixer, Verbose, "Submix Re-Enabled: %ls", *SubmixName)
1471 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixChildren)
1472 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixChildren, (ChildSubmixes.Num() > 0))
1475 Объявляет — TArray<uint32> ToRemove;
1476 Перебор — for (auto& ChildSubmixEntry : ChildSubmixes)
1478   Объявляет — TSharedPtr<Audio::FMixerSubmix, ESPMode::ThreadSafe> ChildSubmix = ChildSubmixEntry.Value.SubmixPtr.Pin();
1482   Если (ChildSubmix.IsValid() && ChildSubmix->IsOwnerValid())
1484     Вызывает ChildSubmix->ProcessAudio(InputBuffer)
1487     Вызывает AUDIO_CHECK_BUFFER_NAMED_MSG(InputBuffer, TEXT("Submix Chidren"), TEXT("Submix: %s"), *ChildSubmix->GetName())
1489   Иначе
1491     Вызывает ToRemove.Add(ChildSubmixEntry.Key)
1495 Перебор — for (uint32 Key : ToRemove)
1497   Вызывает ChildSubmixes.Remove(Key)
1502 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixSource)
1503 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixSource, (MixerSourceIds.Num() > 0))
1508 Вызывает FilterScratchBuffer.SetNumUninitialized(InputBuffer.Num())
1511 Перебор — for (const auto& MixerSourceVoiceIter : MixerSourceIds)
1513   Объявляет — const int32 SourceId = MixerSourceVoiceIter.Key;
1514   Объявляет — const float SendLevel = MixerSourceVoiceIter.Value.SendLevel;
1515   Объявляет — const EMixerSourceSubmixSendStage SubmixSendStage = MixerSourceVoiceIter.Value.SubmixSendStage;
1517   Вызывает MixerDevice->GetSourceManager()->MixOutputBuffers(SourceId, NumChannels, SendLevel, SubmixSendStage, GetId(), FilterScratchBuffer, InputBuffer)
1520   Вызывает AUDIO_CHECK_BUFFER_NAMED_MSG(InputBuffer, TEXT("Submix SourceMix"), TEXT("Submix: %s"), *GetName())
1524 Вызывает DryChannelBuffer.Reset()
1527 Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
1529   Вызывает DryLevelMod.ProcessControl(DryModBaseDb)
1530   Записывает в TargetDryLevel значение DryLevelMod.GetValue()
1532 Иначе
1534   Записывает в TargetDryLevel значение Audio::ConvertToLinear(DryModBaseDb)
1537 Обновляет TargetDryLevel операцией *= с DryLevelModifier
1540 Если (!FMath::IsNearlyEqual(TargetDryLevel, CurrentDryLevel) || !FMath::IsNearlyZero(CurrentDryLevel))
1542   Вызывает DryChannelBuffer.Append(InputBuffer)
1546 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
1548 Если (!BypassAllSubmixEffectsCVar && EffectChains.Num() > 0)
1550   Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixEffectProcessing)
1551   Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixEffectProcessing)
1553   Объявляет — float SampleRate = MixerDevice->GetSampleRate();
1554   Вызывает check(SampleRate > 0.0f)
1555   Объявляет — float DeltaTimeSec = NumOutputFrames / SampleRate;
1558   Объявляет — FSoundEffectSubmixInputData InputData;
1559   Записывает в InputData.AudioClock значение MixerDevice->GetAudioTime()
1562   Записывает в InputData.NumFrames значение NumSamples / NumChannels
1563   Записывает в InputData.NumChannels значение NumChannels
1564   Записывает в InputData.NumDeviceChannels значение MixerDevice->GetNumDeviceChannels()
1565   Записывает в InputData.ListenerTransforms значение MixerDevice->GetListenerTransforms()
1566   Записывает в InputData.AudioClock значение MixerDevice->GetAudioClock()
1568   Объявляет — bool bProcessedAnEffect = false;
1569   Объявляет — float TotalStartFadeVolume = 0.0f;
1570   Объявляет — float TotalEndFadeVolume = 0.0f;
1573   Вызывает SubmixChainMixBuffer.Reset(NumSamples)
1574   Вызывает SubmixChainMixBuffer.SetNumZeroed(NumSamples)
1576   Цикл — for (int32 EffectChainIndex = EffectChains.Num() - 1; EffectChainIndex >= 0; --EffectChainIndex)
1578     Объявляет — FSubmixEffectFadeInfo& FadeInfo = EffectChains[EffectChainIndex];
1580     Если (!FadeInfo.EffectChain.Num())
1582       Переходит к следующей итерации — continue;
1586     Если (!FadeInfo.bIsCurrentChain && FadeInfo.FadeVolume.IsDone())
1589       Если (!FadeInfo.bIsBaseEffect)
1591         Вызывает EffectChains.RemoveAtSwap(EffectChainIndex, EAllowShrinking::Yes)
1593       Переходит к следующей итерации — continue;
1597     Вызывает EffectChainOutputBuffer.Reset()
1598     Вызывает EffectChainOutputBuffer.AddZeroed(NumSamples)
1600     Объявляет — const bool bResult = GenerateEffectChainAudio(InputData, InputBuffer, FadeInfo.EffectChain, EffectChainOutputBuffer);
1601     Обновляет bProcessedAnEffect операцией |= с bResult
1602     Объявляет — const FAlignedFloatBuffer* OutBuffer = bResult ? &EffectChainOutputBuffer : &InputBuffer;
1605     Объявляет — float StartFadeVolume = FadeInfo.FadeVolume.GetValue();
1606     Вызывает FadeInfo.FadeVolume.Update(DeltaTimeSec)
1607     Объявляет — float EndFadeVolume = FadeInfo.FadeVolume.GetValue();
1609     Обновляет TotalStartFadeVolume операцией += с StartFadeVolume
1610     Обновляет TotalEndFadeVolume операцией += с EndFadeVolume
1613     Вызывает ArrayMixIn(*OutBuffer, SubmixChainMixBuffer, StartFadeVolume, EndFadeVolume)
1617   Если (bProcessedAnEffect)
1622     Объявляет — const float StartDryGain = FMath::Clamp(1.0f - TotalStartFadeVolume, 0.0f, 1.0f);
1623     Объявляет — const float EndDryGain = FMath::Clamp(1.0f - TotalEndFadeVolume, 0.0f, 1.0f);
1624     Если (StartDryGain > 0.0f || EndDryGain > 0.0f)
1626       Вызывает ArrayMixIn(InputBuffer, SubmixChainMixBuffer, StartDryGain, EndDryGain)
1629     Вызывает FMemory::Memcpy((void*)BufferPtr, (void*)SubmixChainMixBuffer.GetData(), sizeof(float)* NumSamples)
1633   Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
1635     Вызывает WetLevelMod.ProcessControl(WetModBaseDb)
1636     Записывает в TargetWetLevel значение WetLevelMod.GetValue()
1637     Записывает в CachedWetLevelModValue значение TargetWetLevel
1639   Иначе
1641     Записывает в TargetWetLevel значение Audio::ConvertToLinear(WetModBaseDb)
1642     Записывает в CachedWetLevelModValue значение TargetWetLevel
1645   Обновляет TargetWetLevel операцией *= с WetLevelModifier
1648   Если (!FMath::IsNearlyEqual(TargetWetLevel, CurrentWetLevel) || !FMath::IsNearlyEqual(CurrentWetLevel, 1.0f))
1650     Если (FMath::IsNearlyEqual(TargetWetLevel, CurrentWetLevel))
1652       Вызывает ArrayMultiplyByConstantInPlace(InputBuffer, TargetWetLevel)
1654     Иначе
1656       Вызывает ArrayFade(InputBuffer, CurrentWetLevel, TargetWetLevel)
1657       Записывает в CurrentWetLevel значение TargetWetLevel
1664 Если (DryChannelBuffer.Num() > 0)
1667   Если (FMath::IsNearlyEqual(TargetDryLevel, CurrentDryLevel))
1669     Вызывает ArrayMultiplyByConstantInPlace(DryChannelBuffer, TargetDryLevel)
1671   Иначе
1674     Вызывает ArrayFade(DryChannelBuffer, CurrentDryLevel, TargetDryLevel)
1675     Записывает в CurrentDryLevel значение TargetDryLevel
1677   Вызывает ArrayMixIn(DryChannelBuffer, InputBuffer)
1681 Если (bIsBackgroundMuted)
1683   Вызывает FMemory::Memzero((void*)BufferPtr, sizeof(float) * NumSamples)
1688 Объявляет — FScopeLock ScopedLock(&RecordingCriticalSection);
1689 Если (bIsRecording)
1692   Вызывает RecordingData.Append((float*)BufferPtr, NumSamples)
1699 Объявляет — FScopeTryLock TryLock(&SpectrumAnalyzerCriticalSection);
1701 Если (TryLock.IsLocked() && SpectrumAnalyzer.IsValid())
1703   Вызывает MixBufferDownToMono(InputBuffer, NumChannels, MonoMixBuffer)
1704   Вызывает SpectrumAnalyzer->PushAudio(MonoMixBuffer.GetData(), MonoMixBuffer.Num())
1705   Вызывает SpectrumAnalyzer->PerformAsyncAnalysisIfPossible(true)
1710 Если (bIsEnvelopeFollowing)
1712   Объявляет — const int32 BufferSamples = InputBuffer.Num();
1713   Объявляет — const float* AudioBufferPtr = InputBuffer.GetData();
1716   Объявляет — FScopeLock EnvelopeScopeLock(&EnvelopeCriticalSection);
1717   Вызывает FMemory::Memset(EnvelopeValues, sizeof(float) * AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
1719   Если (NumChannels > 0)
1721     Объявляет — const int32 NumFrames = BufferSamples / NumChannels;
1722     Если (EnvelopeFollower.GetNumChannels() != NumChannels)
1724       Вызывает EnvelopeFollower.SetNumChannels(NumChannels)
1727     Вызывает EnvelopeFollower.ProcessAudio(AudioBufferPtr, NumFrames)
1728     Объявляет — const TArray<float>& EnvValues = EnvelopeFollower.GetEnvelopeValues();
1730     Вызывает check(EnvValues.Num() == NumChannels)
1732     Вызывает FMemory::Memcpy(EnvelopeValues, EnvValues.GetData(), sizeof(float) * NumChannels)
1733     Вызывает Audio::ArrayClampInPlace(MakeArrayView(EnvelopeValues, NumChannels), 0.f, 1.f)
1736   Записывает в EnvelopeNumChannels значение NumChannels
1740 Если (MixerDevice->IsModulationPluginEnabled() && MixerDevice->ModulationInterface.IsValid())
1742   Вызывает VolumeMod.ProcessControl(VolumeModBaseDb)
1743   Записывает в TargetOutputVolume значение VolumeMod.GetValue()
1744   Записывает в CachedVolumeModValue значение TargetOutputVolume
1746 Иначе
1748   Записывает в TargetOutputVolume значение Audio::ConvertToLinear(VolumeModBaseDb)
1749   Записывает в CachedVolumeModValue значение TargetOutputVolume
1752 Обновляет TargetOutputVolume операцией *= с VolumeModifier
1753 Обновляет TargetOutputVolume операцией *= с GetDebugVolume()
1756 Если (!FMath::IsNearlyEqual(TargetOutputVolume, CurrentOutputVolume) || !FMath::IsNearlyEqual(CurrentOutputVolume, 1.0f))
1759   Если (FMath::IsNearlyEqual(TargetOutputVolume, CurrentOutputVolume))
1761     Вызывает Audio::ArrayMultiplyByConstantInPlace(InputBuffer, TargetOutputVolume)
1763   Иначе
1766     Вызывает Audio::ArrayFade(InputBuffer, CurrentOutputVolume, TargetOutputVolume)
1767     Записывает в CurrentOutputVolume значение TargetOutputVolume
1771 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1773   Если (bIsEnvelopeFollowing)
1775     Вызывает TraceSubmixEnvelopeValues(NumChannels, TargetOutputVolume)
1779 Вызывает SendAudioToSubmixBufferListeners(InputBuffer)
1780 Вызывает SendAudioToRegisteredAudioBuses(InputBuffer)
1783 Вызывает Audio::ArrayMixIn(InputBuffer, OutAudioBuffer)
1786 Объявляет — bool bIsNowSilent = false;
1788 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1789   Объявляет — const bool bShouldTraceHasActivityMsg = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel) && OwningSubmixObject.IsValid();
1792 Если (bAutoDisable && !bNeverDisableSubmixes)
1794   Записывает в bIsNowSilent значение FMixerSubmixPrivate::IsAudioBufferSilent(OutAudioBuffer)
1796   Если (bIsNowSilent)
1799     Если (!bIsSilent)
1801       Записывает в bIsSilent значение true
1802       Записывает в SilenceTimeStartSeconds значение MixerDevice->GetAudioClock()
1805   Иначе
1807     Записывает в bIsSilent значение false
1808     Записывает в SilenceTimeStartSeconds значение -1.0
1811 Иначе
1813   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1814     Если (bShouldTraceHasActivityMsg)
1816       Записывает в bIsNowSilent значение FMixerSubmixPrivate::IsAudioBufferSilent(OutAudioBuffer)
1821 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
1822   Если (bShouldTraceHasActivityMsg)
1824     Операция — UE_TRACE_LOG(Audio, SubmixHasActivity, AudioChannel) << SubmixHasActivity.DeviceId(MixerDevice->DeviceID) << SubmixHasActivity.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixHasActivity.Timestamp(FPlatformTime::Cycles64()) << SubmixHasActivity.HasActivity(!bIsNowSilent)
```

<a id="sym-1180903"></a>

## Audio::FMixerSubmix::SendAudioToSubmixBufferListeners

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1833 · function

```
void Audio::FMixerSubmix::SendAudioToSubmixBufferListeners(FAlignedFloatBuffer & OutAudioBuffer)
```

AST · строки 1833–1856

```
1836 Если (const USoundSubmix* SoundSubmix = Cast<const USoundSubmix>(OwningSubmixObject))
1838   Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixBufferListeners)
1839   Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixBufferListeners)
1841   Объявляет — double AudioClock = MixerDevice->GetAudioTime();
1842   Объявляет — float SampleRate = MixerDevice->GetSampleRate();
1844   Объявляет — FScopeLock Lock(&BufferListenerCriticalSection);
1845   Перебор — for (TWeakPtr<ISubmixBufferListener, ESPMode::ThreadSafe>& BufferListenerWeakPtr : BufferListenerPtrs)
1847     Если (TSharedPtr<ISubmixBufferListener> BufferListener = BufferListenerWeakPtr.Pin())
1849       Вызывает BufferListener->OnNewSubmixBuffer(SoundSubmix, OutAudioBuffer.GetData(), OutAudioBuffer.Num(), NumChannels, SampleRate, AudioClock)
1853   Вызывает PatchSplitter.PushAudio(OutAudioBuffer.GetData(), OutAudioBuffer.Num())
1854   Вызывает PruneSubmixBufferListeners()
```

<a id="sym-1180904"></a>

## Audio::FMixerSubmix::SendAudioToRegisteredAudioBuses

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1858 · function

```
void Audio::FMixerSubmix::SendAudioToRegisteredAudioBuses(FAlignedFloatBuffer & OutAudioBuffer)
```

AST · строки 1858–1879

```
1860 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMixerSubmix::SendAudioToRegisteredAudioBuses)
1862 Если (FMixerSourceManager* AudioMixerSourceManager = MixerDevice->GetSourceManager())
1864   Объявляет — int32 NumFrames = OutAudioBuffer.Num() / NumChannels;
1866   Перебор — for (auto& [AudioBusKey, PatchInput] : AudioBuses)
1869     Объявляет — int32 BusChannelCount = AudioMixerSourceManager->GetAudioBusNumChannels(AudioBusKey);
1872     Если (BusChannelCount > 0)
1874       Вызывает DownmixBuffer(NumChannels, OutAudioBuffer, BusChannelCount, AudioBusSendBuffer)
1875       Вызывает PatchInput.PushAudio(AudioBusSendBuffer.GetData(), NumFrames * BusChannelCount)
```

<a id="sym-1180905"></a>

## Audio::FMixerSubmix::UnregisterBufferListenerInternal

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1881 · function

```
void Audio::FMixerSubmix::UnregisterBufferListenerInternal(UPTRINT ListenerBufferPtr)
```

AST · строки 1881–1890

```
1883 Объявляет — FScopeLock Lock(&BufferListenerCriticalSection);
1884 Вызывает BufferListenerPtrs.RemoveAll( [=](const TWeakPtr<ISubmixBufferListener>& Listener) { Listener.GetWeakPtrTypeHash(); return reinterpret_cast<UPTRINT>(Listener.Pin().Get()) == ListenerBufferPtr; })
```

<a id="sym-1180906"></a>

## Audio::FMixerSubmix::UnregisterBufferListenerInternal::__anon4a9fc7a80c02

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1886 · function

```
Audio::FMixerSubmix::UnregisterBufferListenerInternal::__anon4a9fc7a80c02(const TWeakPtr<ISubmixBufferListener>& Listener)
```

Лямбда AST · строки 1886–1889

```
1885 Захват лямбды — [=]
1887 Вызывает Listener.GetWeakPtrTypeHash()
1888 Возвращает reinterpret_cast<UPTRINT>(Listener.Pin().Get()) == ListenerBufferPtr
```

<a id="sym-1180907"></a>

## Audio::FMixerSubmix::PruneSubmixBufferListeners

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1892 · function

```
void Audio::FMixerSubmix::PruneSubmixBufferListeners()
```

AST · строки 1892–1900

```
1894 Объявляет — FScopeLock Lock(&BufferListenerCriticalSection);
1895 Вызывает BufferListenerPtrs.RemoveAll( [](const TWeakPtr<ISubmixBufferListener>& Listener) { return !Listener.IsValid(); })
```

<a id="sym-1180908"></a>

## Audio::FMixerSubmix::PruneSubmixBufferListeners::__anon4a9fc7a80d02

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1897 · function

```
Audio::FMixerSubmix::PruneSubmixBufferListeners::__anon4a9fc7a80d02(const TWeakPtr<ISubmixBufferListener>& Listener)
```

Лямбда AST · строки 1897–1899

```
1896 Захват лямбды — []
1898 Возвращает !Listener.IsValid()
```

<a id="sym-1180909"></a>

## Audio::FMixerSubmix::GenerateEffectChainAudio

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1902 · function

```
bool Audio::FMixerSubmix::GenerateEffectChainAudio(FSoundEffectSubmixInputData & InputData,const FAlignedFloatBuffer & InAudioBuffer,TArray<FSoundEffectSubmixPtr> & InEffectChain,FAlignedFloatBuffer & OutBuffer)
```

AST · строки 1902–1961

```
1904 Вызывает checkf(InAudioBuffer.Num() == OutBuffer.Num(), TEXT("Processing effect chain audio must not alter the number of samples in a buffer. Buffer size mismatch InAudioBuffer[%d] != OutBuffer[%d]"), InAudioBuffer.Num(), OutBuffer.Num())
1907 Записывает в ScratchBuffer значение InAudioBuffer
1909 Объявляет — FSoundEffectSubmixOutputData OutputData;
1910 Записывает в OutputData.AudioBuffer значение &OutBuffer
1911 Записывает в OutputData.NumChannels значение NumChannels
1913 Объявляет — const int32 NumOutputFrames = OutBuffer.Num() / NumChannels;
1914 Объявляет — bool bProcessedAnEffect = false;
1916 Перебор — for (FSoundEffectSubmixPtr& SubmixEffect : InEffectChain)
1919   Если (!SubmixEffect.IsValid())
1921     Переходит к следующей итерации — continue;
1925   Объявляет — const uint32 ChannelCountOverride = SubmixEffect->GetDesiredInputChannelCountOverride();
1926   Если (ChannelCountOverride != INDEX_NONE && ChannelCountOverride != NumChannels)
1929     Вызывает DownmixedBuffer.SetNumUninitialized(NumOutputFrames * ChannelCountOverride)
1930     Вызывает DownmixBuffer(NumChannels, ScratchBuffer, ChannelCountOverride, DownmixedBuffer)
1932     Записывает в InputData.NumChannels значение ChannelCountOverride
1933     Записывает в InputData.AudioBuffer значение &DownmixedBuffer
1935   Иначе
1938     Записывает в InputData.NumChannels значение NumChannels
1939     Записывает в InputData.AudioBuffer значение &ScratchBuffer
1942   Если (SubmixEffect->ProcessAudio(InputData, OutputData))
1944     Вызывает AUDIO_CHECK_BUFFER_NAMED_MSG(*OutputData.AudioBuffer,TEXT("Submix Effects"), TEXT("FxPreset=%s, Submix=%s"), *GetNameSafe(SubmixEffect->GetPreset()), *GetName())
1948     Объявляет — const float DryLevel = SubmixEffect->GetDryLevel();
1949     Если (DryLevel > 0.0f)
1951       Вызывает ArrayMixIn(ScratchBuffer, *OutputData.AudioBuffer, DryLevel)
1954     Вызывает FMemory::Memcpy((void*)ScratchBuffer.GetData(), (void*)OutputData.AudioBuffer->GetData(), sizeof(float) * NumSamples)
1956     Записывает в bProcessedAnEffect значение true
1960 Возвращает bProcessedAnEffect
```

<a id="sym-1180910"></a>

## Audio::FMixerSubmix::ProcessAudio

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 1963 · function

```
void Audio::FMixerSubmix::ProcessAudio(ISoundfieldAudioPacket & OutputAudio)
```

AST · строки 1963–2050

```
1965 Вызывает check(IsSoundfieldSubmix())
1966 Вызывает PumpCommandQueue()
1968 Объявляет — FMixerSourceManager* SourceManager = MixerDevice->GetSourceManager();
1972 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixSoundfieldChildren)
1973 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixSoundfieldChildren)
1977 Если (SoundfieldStreams.DownmixedChildrenEncoder.IsValid())
1979   Вызывает ScratchBuffer.Reset()
1980   Вызывает ScratchBuffer.AddZeroed(MixerDevice->GetNumOutputFrames() * MixerDevice->GetNumDeviceChannels())
1984 Перебор — for (auto& ChildSubmixEntry : ChildSubmixes)
1986   Вызывает MixInChildSubmix(ChildSubmixEntry.Value, OutputAudio)
1991 Если (ChildSubmixes.Num() && SoundfieldStreams.DownmixedChildrenEncoder.IsValid())
1993   Объявляет — FSoundfieldSpeakerPositionalData PositionalData = GetDefaultPositionalDataForAudioDevice();
1995   Объявляет — FSoundfieldEncoderInputData InputData = { ScratchBuffer, /* AudioBuffer */ MixerDevice->GetNumDeviceChannels(), /* NumChannels */ *SoundfieldStreams.Settings, /** InputSettings */ PositionalData /** PosititonalData */ };
2002   Вызывает SoundfieldStreams.DownmixedChildrenEncoder->EncodeAndMixIn(InputData, OutputAudio)
2008 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixSoundfieldSources)
2009 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixSoundfieldSources, (MixerSourceIds.Num() > 0))
2011 Вызывает check(SoundfieldStreams.Mixer.IsValid())
2014 Перебор — for (const auto& MixerSourceVoiceIter : MixerSourceIds)
2016   Объявляет — const int32 SourceId = MixerSourceVoiceIter.Key;
2017   Объявляет — const float SendLevel = MixerSourceVoiceIter.Value.SendLevel;
2020   Объявляет — const ISoundfieldAudioPacket* Packet = SourceManager->GetEncodedOutput(SourceId, GetKeyForSubmixEncoding());
2021   Вызывает UpdateListenerRotation(SourceManager->GetListenerRotation(SourceId))
2023   Если (Packet)
2025     Объявляет — FSoundfieldMixerInputData InputData = { *Packet, *SoundfieldStreams.Settings, SendLevel };
2032     Вызывает SoundfieldStreams.Mixer->MixTogether(InputData, OutputAudio)
2039 Вызывает CSV_SCOPED_TIMING_STAT(Audio, SubmixSoundfieldProcessors)
2040 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AudioMixerSubmixSoundfieldProcessors, (SoundfieldStreams.EffectProcessors.Num() > 0))
2042 Перебор — for (auto& EffectData : SoundfieldStreams.EffectProcessors)
2044   Вызывает check(EffectData.Processor.IsValid())
2045   Вызывает check(EffectData.Settings.IsValid())
2047   Вызывает EffectData.Processor->ProcessAudio(OutputAudio, *SoundfieldStreams.Settings, *EffectData.Settings)
```

<a id="sym-1180911"></a>

## Audio::FMixerSubmix::ProcessAudioAndSendToEndpoint

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2052 · function

```
void Audio::FMixerSubmix::ProcessAudioAndSendToEndpoint()
```

AST · строки 2052–2160

```
2054 Вызывает check(MixerDevice)
2057 Если (IsDummyEndpointSubmix())
2059   Вызывает EndpointData.AudioBuffer.Reset()
2060   Вызывает EndpointData.AudioBuffer.AddZeroed(MixerDevice->GetNumOutputFrames() * MixerDevice->GetNumDeviceChannels())
2061   Завершает вызов без значения
2064 Если (IsSoundfieldSubmix())
2066   Если (!EndpointData.AudioPacket.IsValid())
2068     Записывает в EndpointData.AudioPacket значение SoundfieldStreams.Factory->CreateEmptyPacket()
2070   Иначе
2072     Вызывает EndpointData.AudioPacket->Reset()
2076   Вызывает check(EndpointData.AudioPacket)
2077   Вызывает ProcessAudio(*EndpointData.AudioPacket)
2079   Если (EndpointData.SoundfieldEndpoint->GetRemainderInPacketBuffer() > 0)
2081     Вызывает EndpointData.SoundfieldEndpoint->PushAudio(MoveTemp(EndpointData.AudioPacket))
2083   Иначе
2085     Вызывает ensureMsgf(false, TEXT("Buffer overrun in Soundfield endpoint! %s may need to override ISoundfieldEndpoint::EndpointRequiresCallback() to return true."), *SoundfieldStreams.Factory->GetSoundfieldFormatName().ToString())
2088   Вызывает EndpointData.SoundfieldEndpoint->ProcessAudioIfNecessary()
2090 Иначе
2093   Вызывает EndpointData.AudioBuffer.Reset()
2094   Вызывает EndpointData.AudioBuffer.AddZeroed(MixerDevice->GetNumOutputFrames() * MixerDevice->GetNumDeviceChannels())
2095   Вызывает ProcessAudio(EndpointData.AudioBuffer)
2097   Если (!EndpointData.Input.IsOutputStillActive())
2100     Объявляет — const float DurationPerCallback = MixerDevice->GetNumOutputFrames() / MixerDevice->GetSampleRate();
2102     Записывает в EndpointData.Input значение EndpointData.NonSoundfieldEndpoint->PatchNewInput(DurationPerCallback, EndpointData.SampleRate, EndpointData.NumChannels)
2104     Если (!FMath::IsNearlyEqual(EndpointData.SampleRate, MixerDevice->GetSampleRate()))
2107       Объявляет — float SampleRateRatio = EndpointData.SampleRate / MixerDevice->GetSampleRate();
2109       Вызывает EndpointData.Resampler.Init(EResamplingMethod::Linear, SampleRateRatio, NumChannels)
2110       Записывает в EndpointData.bShouldResample значение true
2113       Вызывает EndpointData.ResampledAudioBuffer.Reset()
2114       Вызывает EndpointData.ResampledAudioBuffer.AddUninitialized(EndpointData.AudioBuffer.Num() * SampleRateRatio + 16)
2119   Объявляет — int32 NumResampledFrames = EndpointData.AudioBuffer.Num() / NumChannels;
2120   Если (EndpointData.bShouldResample)
2122     Вызывает EndpointData.Resampler.ProcessAudio(EndpointData.AudioBuffer.GetData(), EndpointData.AudioBuffer.Num(), false, EndpointData.ResampledAudioBuffer.GetData(), EndpointData.ResampledAudioBuffer.Num(), NumResampledFrames)
2124   Иначе
2126     Записывает в EndpointData.ResampledAudioBuffer значение MoveTemp(EndpointData.AudioBuffer)
2130   Объявляет — const bool bShouldDownmix = EndpointData.NumChannels != NumChannels;
2131   Если (bShouldDownmix)
2133     Вызывает EndpointData.DownmixedResampledAudioBuffer.Reset()
2134     Вызывает EndpointData.DownmixedResampledAudioBuffer.AddUninitialized(NumResampledFrames * EndpointData.NumChannels)
2136     Вызывает EndpointData.DownmixChannelMap.Reset()
2137     Вызывает FMixerDevice::Get2DChannelMap(false, NumChannels, EndpointData.NumChannels, false, EndpointData.DownmixChannelMap)
2138     Вызывает DownmixBuffer(NumChannels, EndpointData.ResampledAudioBuffer, EndpointData.NumChannels, EndpointData.DownmixedResampledAudioBuffer)
2140   Иначе
2142     Записывает в EndpointData.DownmixedResampledAudioBuffer значение MoveTemp(EndpointData.ResampledAudioBuffer)
2145   Вызывает EndpointData.Input.PushAudio(EndpointData.DownmixedResampledAudioBuffer.GetData(), EndpointData.DownmixedResampledAudioBuffer.Num())
2146   Вызывает EndpointData.NonSoundfieldEndpoint->ProcessAudioIfNeccessary()
2150   Если (!bShouldDownmix)
2152     Записывает в EndpointData.ResampledAudioBuffer значение MoveTemp(EndpointData.DownmixedResampledAudioBuffer)
2155   Если (!EndpointData.bShouldResample)
2157     Записывает в EndpointData.AudioBuffer значение MoveTemp(EndpointData.ResampledAudioBuffer)
```

<a id="sym-1180912"></a>

## Audio::FMixerSubmix::GetSampleRate

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2162 · function

```
int32 Audio::FMixerSubmix::GetSampleRate() const
```

Возвращает результат MixerDevice->GetDeviceSampleRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2162–2165

```
2164 Возвращает MixerDevice->GetDeviceSampleRate()
```

<a id="sym-1180913"></a>

## Audio::FMixerSubmix::GetNumOutputChannels

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2167 · function

```
int32 Audio::FMixerSubmix::GetNumOutputChannels() const
```

Возвращает результат MixerDevice->GetNumDeviceChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2167–2170

```
2169 Возвращает MixerDevice->GetNumDeviceChannels()
```

<a id="sym-1180914"></a>

## Audio::FMixerSubmix::GetNumChainEffects

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2172 · function

```
int32 Audio::FMixerSubmix::GetNumChainEffects()
```

AST · строки 2172–2183

```
2174 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
2175 Перебор — for (const FSubmixEffectFadeInfo& FadeInfo : EffectChains)
2177   Если (FadeInfo.bIsCurrentChain)
2179     Возвращает FadeInfo.EffectChain.Num()
2182 Возвращает 0
```

<a id="sym-1180915"></a>

## Audio::FMixerSubmix::GetSubmixEffect

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2185 · function

```
FSoundEffectSubmixPtr Audio::FMixerSubmix::GetSubmixEffect(const int32 InIndex)
```

AST · строки 2185–2199

```
2187 Объявляет — FScopeLock ScopeLock(&EffectChainMutationCriticalSection);
2188 Перебор — for (const FSubmixEffectFadeInfo& FadeInfo : EffectChains)
2190   Если (FadeInfo.bIsCurrentChain)
2192     Если (InIndex < FadeInfo.EffectChain.Num())
2194       Возвращает FadeInfo.EffectChain[InIndex]
2198 Возвращает nullptr
```

<a id="sym-1180916"></a>

## Audio::FMixerSubmix::SetSoundfieldFactory

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2201 · function

```
void Audio::FMixerSubmix::SetSoundfieldFactory(ISoundfieldFactory * InSoundfieldFactory)
```

Выполняет присваивание SoundfieldStreams.Factory из InSoundfieldFactory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2201–2204

```
2203 Записывает в SoundfieldStreams.Factory значение InSoundfieldFactory
```

<a id="sym-1180917"></a>

## Audio::FMixerSubmix::SetupSoundfieldStreams

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2206 · function

```
void Audio::FMixerSubmix::SetupSoundfieldStreams(const USoundfieldEncodingSettingsBase * InAmbisonicsSettings,TArray<USoundfieldEffectBase * > & Processors,ISoundfieldFactory * InSoundfieldFactory)
```

AST · строки 2206–2261

```
2208 Объявляет — FScopeLock ScopeLock(&SoundfieldStreams.StreamsLock);
2212 Вызывает check(SoundfieldStreams.Factory == InSoundfieldFactory)
2214 Если (!InSoundfieldFactory)
2216   Завершает вызов без значения
2219 Вызывает check(InAmbisonicsSettings != nullptr)
2221 Вызывает check(InSoundfieldFactory == SoundfieldStreams.Factory)
2224 Вызывает SoundfieldStreams.Reset()
2225 Записывает в SoundfieldStreams.Factory значение InSoundfieldFactory
2229 Записывает в NumChannels значение 0
2230 Записывает в NumSamples значение 0
2232 Записывает в SoundfieldStreams.Settings значение InAmbisonicsSettings->GetProxy()
2235 Если (!ensureAlwaysMsgf(SoundfieldStreams.Settings.IsValid(), TEXT("Soundfield Format %s failed to create a settings proxy for settings asset %s."), *InSoundfieldFactory->GetSoundfieldFormatName().ToString(), *InAmbisonicsSettings->GetName()))
2238   Вызывает TeardownSoundfieldStreams()
2239   Завершает вызов без значения
2242 Записывает в SoundfieldStreams.Mixer значение InSoundfieldFactory->CreateMixerStream(*SoundfieldStreams.Settings)
2244 Если (!ensureAlwaysMsgf(SoundfieldStreams.Mixer.IsValid(), TEXT("Soundfield Format %s failed to create a settings proxy for settings asset %s."), *InSoundfieldFactory->GetSoundfieldFormatName().ToString(), *InAmbisonicsSettings->GetName()))
2246   Вызывает TeardownSoundfieldStreams()
2247   Завершает вызов без значения
2251 Перебор — for (USoundfieldEffectBase* Processor : Processors)
2253   Если (Processor != nullptr)
2255     Вызывает SoundfieldStreams.EffectProcessors.Emplace(SoundfieldStreams.Factory, *SoundfieldStreams.Settings, Processor)
2259 Вызывает SetupSoundfieldEncodersForChildren()
2260 Вызывает SetupSoundfieldStreamForParent()
```

<a id="sym-1180918"></a>

## Audio::FMixerSubmix::TeardownSoundfieldStreams

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2263 · function

```
void Audio::FMixerSubmix::TeardownSoundfieldStreams()
```

AST · строки 2263–2272

```
2265 Вызывает SoundfieldStreams.Reset()
2267 Перебор — for (auto& ChildSubmix : ChildSubmixes)
2269   Вызывает ChildSubmix.Value.Encoder.Reset()
2270   Вызывает ChildSubmix.Value.Transcoder.Reset()
```

<a id="sym-1180919"></a>

## Audio::FMixerSubmix::SetupEndpoint

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2274 · function

```
void Audio::FMixerSubmix::SetupEndpoint(IAudioEndpointFactory * InFactory,const UAudioEndpointSettingsBase * InSettings)
```

AST · строки 2274–2310

```
2276 Вызывает checkf(!IsSoundfieldSubmix(), TEXT("Soundfield Endpoint Submixes called with non-soundfield arguments."))
2277 Вызывает check(!ParentSubmix.IsValid())
2278 Вызывает EndpointData.Reset()
2280 Если (!InFactory)
2282   Завершает вызов без значения
2285 Объявляет — TUniquePtr<IAudioEndpointSettingsProxy> SettingsProxy;
2286 Если (InSettings)
2288   Записывает в SettingsProxy значение InSettings->GetProxy()
2290 Иначе
2292   Записывает в InSettings значение InFactory->GetDefaultSettings()
2293   Вызывает ensureMsgf(InSettings, TEXT("The audio endpoint factory %s failed to generate default settings!"), *InFactory->GetEndpointTypeName().ToString())
2295   Если (InSettings)
2297     Записывает в SettingsProxy значение InSettings->GetProxy()
2301 Если (SettingsProxy)
2303   Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
2304   Записывает в EndpointData.NonSoundfieldEndpoint значение InFactory->CreateNewEndpointInstance(InitParams, *SettingsProxy)
2306 Иначе
2308   Вызывает ensureMsgf(false, TEXT("Settings object %s failed to create a proxy object. Likely an error in the implementation of %s::GetProxy()."), *InSettings->GetName(), *InSettings->GetClass()->GetName())
```

<a id="sym-1180920"></a>

## Audio::FMixerSubmix::SetupEndpoint

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2312 · function

```
void Audio::FMixerSubmix::SetupEndpoint(ISoundfieldEndpointFactory * InFactory,const USoundfieldEndpointSettingsBase * InSettings)
```

AST · строки 2312–2350

```
2314 Вызывает checkf(IsSoundfieldSubmix(), TEXT("Non-Soundfield Endpoint Submixes called with soundfield arguments."))
2315 Вызывает check(SoundfieldStreams.Factory == InFactory)
2316 Вызывает check(!ParentSubmix.IsValid())
2318 Вызывает EndpointData.Reset()
2320 Если (!InFactory)
2322   Завершает вызов без значения
2325 Объявляет — TUniquePtr<ISoundfieldEndpointSettingsProxy> SettingsProxy;
2326 Если (InSettings)
2328   Записывает в SettingsProxy значение InSettings->GetProxy()
2330 Иначе
2332   Записывает в InSettings значение InFactory->GetDefaultEndpointSettings()
2333   Вызывает ensureMsgf(InSettings, TEXT("The audio endpoint factory %s failed to generate default settings!"), *InFactory->GetEndpointTypeName().ToString())
2335   Если (InSettings)
2337     Записывает в SettingsProxy значение InSettings->GetProxy()
2341 Если (SettingsProxy)
2343   Объявляет — FAudioPluginInitializationParams InitParams = GetInitializationParamsForSoundfieldStream();
2344   Записывает в EndpointData.SoundfieldEndpoint значение InFactory->CreateNewEndpointInstance(InitParams, *SettingsProxy)
2346 Иначе
2348   Вызывает ensureMsgf(false, TEXT("Settings object %s failed to create a proxy object. Likely an error in the implementation of %s::GetProxy()."), *InSettings->GetName(), *InSettings->GetClass()->GetName())
```

<a id="sym-1180921"></a>

## Audio::FMixerSubmix::UpdateEndpointSettings

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2352 · function

```
void Audio::FMixerSubmix::UpdateEndpointSettings(TUniquePtr<IAudioEndpointSettingsProxy> && InSettings)
```

AST · строки 2352–2359

```
2354 Вызывает checkf(!IsSoundfieldSubmix(), TEXT("UpdateEndpointSettings for a soundfield submix was called with an IAudioEndpointSettingsProxy rather than an ISoundfieldEndpointSettingsProxy."))
2355 Если (ensureMsgf(EndpointData.NonSoundfieldEndpoint.IsValid(), TEXT("UpdateEndpointSettings called on an object that is not an endpoint submix.")))
2357   Вызывает EndpointData.NonSoundfieldEndpoint->SetNewSettings(MoveTemp(InSettings))
```

<a id="sym-1180922"></a>

## Audio::FMixerSubmix::UpdateEndpointSettings

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2361 · function

```
void Audio::FMixerSubmix::UpdateEndpointSettings(TUniquePtr<ISoundfieldEndpointSettingsProxy> && InSettings)
```

AST · строки 2361–2368

```
2363 Вызывает checkf(IsSoundfieldSubmix(), TEXT("UpdateEndpointSettings for a non-soundfield submix was called with an ISoundfieldEndpointSettingsProxy rather than an IAudioEndpointSettingsProxy."))
2364 Если (ensureMsgf(EndpointData.SoundfieldEndpoint.IsValid(), TEXT("UpdateEndpointSettings called on an object that is not an endpoint submix.")))
2366   Вызывает EndpointData.SoundfieldEndpoint->SetNewSettings(MoveTemp(InSettings))
```

<a id="sym-1180923"></a>

## Audio::FMixerSubmix::OnStartRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2370 · function

```
void Audio::FMixerSubmix::OnStartRecordingOutput(float ExpectedDuration)
```

AST · строки 2370–2375

```
2372 Вызывает RecordingData.Reset()
2373 Вызывает RecordingData.Reserve(ExpectedDuration * GetSampleRate())
2374 Записывает в bIsRecording значение true
```

<a id="sym-1180924"></a>

## Audio::FMixerSubmix::OnStopRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2377 · function

```
FAlignedFloatBuffer & Audio::FMixerSubmix::OnStopRecordingOutput(float & OutNumChannels,float & OutSampleRate)
```

Границы Ctags · строки 2377–2384

```
2379 Объявляет — FScopeLock ScopedLock(&RecordingCriticalSection);
2380 Записывает в bIsRecording значение false
2381 Записывает в OutNumChannels значение NumChannels
2382 Записывает в OutSampleRate значение GetSampleRate()
2383 Возвращает RecordingData
```

<a id="sym-1180925"></a>

## Audio::FMixerSubmix::PauseRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2386 · function

```
void Audio::FMixerSubmix::PauseRecordingOutput()
```

AST · строки 2386–2395

```
2388 Если (!RecordingData.Num())
2390   Вызывает UE_LOGF(LogAudioMixer, Warning, "Cannot pause recording output as no recording is in progress.")
2391   Завершает вызов без значения
2394 Записывает в bIsRecording значение false
```

<a id="sym-1180926"></a>

## Audio::FMixerSubmix::ResumeRecordingOutput

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2397 · function

```
void Audio::FMixerSubmix::ResumeRecordingOutput()
```

AST · строки 2397–2405

```
2399 Если (!RecordingData.Num())
2401   Вызывает UE_LOGF(LogAudioMixer, Warning, "Cannot resume recording output as no recording is in progress.")
2402   Завершает вызов без значения
2404 Записывает в bIsRecording значение true
```

<a id="sym-1180927"></a>

## Audio::FMixerSubmix::RegisterBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2407 · function

```
void Audio::FMixerSubmix::RegisterBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> BufferListener)
```

AST · строки 2407–2411

```
2409 Объявляет — FScopeLock Lock(&BufferListenerCriticalSection);
2410 Вызывает BufferListenerPtrs.AddUnique(BufferListener)
```

<a id="sym-1180928"></a>

## Audio::FMixerSubmix::UnregisterBufferListener

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2413 · function

```
void Audio::FMixerSubmix::UnregisterBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe> BufferListener)
```

AST · строки 2413–2417

```
2415 Объявляет — FScopeLock Lock(&BufferListenerCriticalSection);
2416 Вызывает BufferListenerPtrs.Remove(BufferListener)
```

<a id="sym-1180929"></a>

## Audio::FMixerSubmix::StartEnvelopeFollowing

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2419 · function

```
void Audio::FMixerSubmix::StartEnvelopeFollowing(int32 AttackTime,int32 ReleaseTime)
```

AST · строки 2419–2452

```
2421 Вызывает EnvelopeFollowerRequestsRefCount.Increment()
2423 Если (!bIsEnvelopeFollowing)
2425   Объявляет — FEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
2426   Записывает в EnvelopeFollowerInitParams.SampleRate значение GetSampleRate()
2427   Записывает в EnvelopeFollowerInitParams.NumChannels значение NumChannels
2428   Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение static_cast<float>(AttackTime)
2429   Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение static_cast<float>(ReleaseTime)
2430   Вызывает EnvelopeFollower.Init(EnvelopeFollowerInitParams)
2433   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++ChannelIndex)
2435     Записывает в EnvelopeValues[ChannelIndex] значение 0.0f
2438   Записывает в bIsEnvelopeFollowing значение true
2440   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2441     Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
2442     Если (bChannelEnabled && OwningSubmixObject.IsValid())
2444       Операция — UE_TRACE_LOG(Audio, SubmixEnvelopeFollowerEnabled, AudioMixerChannel) << SubmixEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << SubmixEnvelopeFollowerEnabled.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << SubmixEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(true)
```

<a id="sym-1180930"></a>

## Audio::FMixerSubmix::StopEnvelopeFollowing

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2454 · function

```
void Audio::FMixerSubmix::StopEnvelopeFollowing()
```

AST · строки 2454–2479

```
2456 Если (!bIsEnvelopeFollowing)
2458   Завершает вызов без значения
2461 Вызывает EnvelopeFollowerRequestsRefCount.Decrement()
2462 Если (EnvelopeFollowerRequestsRefCount.GetValue() <= 0)
2464   Вызывает EnvelopeFollowerRequestsRefCount.Reset()
2465   Записывает в bIsEnvelopeFollowing значение false
2467   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
2468     Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel);
2469     Если (bChannelEnabled && OwningSubmixObject.IsValid())
2471       Операция — UE_TRACE_LOG(Audio, SubmixEnvelopeFollowerEnabled, AudioMixerChannel) << SubmixEnvelopeFollowerEnabled.DeviceId(MixerDevice->DeviceID) << SubmixEnvelopeFollowerEnabled.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixEnvelopeFollowerEnabled.Timestamp(FPlatformTime::Cycles64()) << SubmixEnvelopeFollowerEnabled.EnvelopeFollowerEnabled(false)
```

<a id="sym-1180931"></a>

## Audio::FMixerSubmix::AddEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2481 · function

```
void Audio::FMixerSubmix::AddEnvelopeFollowerDelegate(const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

Передаёт управление OnSubmixEnvelope.AddUnique с аргументами OnSubmixEnvelopeBP. Сам вызов записан как отдельная инструкция.

AST · строки 2481–2484

```
2483 Вызывает OnSubmixEnvelope.AddUnique(OnSubmixEnvelopeBP)
```

<a id="sym-1180932"></a>

## Audio::FMixerSubmix::RemoveEnvelopeFollowerDelegate

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2486 · function

```
void Audio::FMixerSubmix::RemoveEnvelopeFollowerDelegate(const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

Передаёт управление OnSubmixEnvelope.Remove с аргументами OnSubmixEnvelopeBP. Сам вызов записан как отдельная инструкция.

AST · строки 2486–2489

```
2488 Вызывает OnSubmixEnvelope.Remove(OnSubmixEnvelopeBP)
```

<a id="sym-1180933"></a>

## Audio::FMixerSubmix::AddSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2491 · function

```
void Audio::FMixerSubmix::AddSpectralAnalysisDelegate(const FSoundSpectrumAnalyzerDelegateSettings & InDelegateSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

AST · строки 2491–2507

```
2493 Объявляет — FSpectrumAnalysisDelegateInfo NewDelegateInfo;
2495 Записывает в NewDelegateInfo.LastUpdateTime значение -1.0f
2496 Записывает в NewDelegateInfo.DelegateSettings значение InDelegateSettings
2497 Записывает в NewDelegateInfo.DelegateSettings.UpdateRate значение FMath::Clamp(NewDelegateInfo.DelegateSettings.UpdateRate, 1.0f, 30.0f)
2498 Записывает в NewDelegateInfo.UpdateDelta значение 1.0f / NewDelegateInfo.DelegateSettings.UpdateRate
2500 Вызывает NewDelegateInfo.OnSubmixSpectralAnalysis.AddUnique(OnSubmixSpectralAnalysisBP)
2503 Объявляет — FScopeLock SpectrumAnalyzerLock(&SpectrumAnalyzerCriticalSection);
2505 Вызывает SpectralAnalysisDelegates.Add(MoveTemp(NewDelegateInfo))
```

<a id="sym-1180934"></a>

## Audio::FMixerSubmix::RemoveSpectralAnalysisDelegate

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2509 · function

```
void Audio::FMixerSubmix::RemoveSpectralAnalysisDelegate(const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

AST · строки 2509–2524

```
2511 Объявляет — FScopeLock SpectrumAnalyzerLock(&SpectrumAnalyzerCriticalSection);
2513 Перебор — for (FSpectrumAnalysisDelegateInfo& Info : SpectralAnalysisDelegates)
2515   Если (Info.OnSubmixSpectralAnalysis.Contains(OnSubmixSpectralAnalysisBP))
2517     Вызывает Info.OnSubmixSpectralAnalysis.Remove(OnSubmixSpectralAnalysisBP)
2521 Вызывает SpectralAnalysisDelegates.RemoveAllSwap([](FSpectrumAnalysisDelegateInfo& Info) { return !Info.OnSubmixSpectralAnalysis.IsBound(); })
```

<a id="sym-1180935"></a>

## Audio::FMixerSubmix::RemoveSpectralAnalysisDelegate::__anon4a9fc7a80e02

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2521 · function

```
Audio::FMixerSubmix::RemoveSpectralAnalysisDelegate::__anon4a9fc7a80e02(FSpectrumAnalysisDelegateInfo& Info)
```

Лямбда AST · строки 2521–2523

```
2521 Захват лямбды — []
2522 Возвращает !Info.OnSubmixSpectralAnalysis.IsBound()
```

<a id="sym-1180936"></a>

## Audio::FMixerSubmix::StartSpectrumAnalysis

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2526 · function

```
void Audio::FMixerSubmix::StartSpectrumAnalysis(const FSoundSpectrumAnalyzerSettings & InSettings)
```

AST · строки 2526–2589

```
2528 Вызывает ensure(IsInAudioThread())
2530 Объявляет — using namespace MixerSubmixIntrinsics;
2531 Операция — using EMetric = FSpectrumBandExtractorSettings::EMetric;
2532 Операция — using EBandType = ISpectrumBandExtractor::EBandType;
2534 Записывает в bIsSpectrumAnalyzing значение true
2536 Записывает в SpectrumAnalyzerSettings значение InSettings
2538 Объявляет — FSpectrumAnalyzerSettings AudioSpectrumAnalyzerSettings;
2540 Записывает в AudioSpectrumAnalyzerSettings.FFTSize значение GetSpectrumAnalyzerFFTSize(SpectrumAnalyzerSettings.FFTSize)
2541 Записывает в AudioSpectrumAnalyzerSettings.WindowType значение GetWindowType(SpectrumAnalyzerSettings.WindowType)
2542 Записывает в AudioSpectrumAnalyzerSettings.HopSize значение SpectrumAnalyzerSettings.HopSize
2544 Объявляет — EMetric Metric = GetExtractorMetric(SpectrumAnalyzerSettings.SpectrumType);
2545 Объявляет — EBandType BandType = GetExtractorBandType(SpectrumAnalyzerSettings.InterpolationMethod);
2548 Объявляет — FScopeLock SpectrumAnalyzerLock(&SpectrumAnalyzerCriticalSection);
2549 Записывает в SpectrumAnalyzer значение MakeShared<FAsyncSpectrumAnalyzer, ESPMode::ThreadSafe>(AudioSpectrumAnalyzerSettings, MixerDevice->GetSampleRate())
2552 Перебор — for (FSpectrumAnalysisDelegateInfo& DelegateInfo : SpectralAnalysisDelegates)
2554   Объявляет — FSpectrumBandExtractorSettings ExtractorSettings;
2556   Записывает в ExtractorSettings.Metric значение Metric
2557   Записывает в ExtractorSettings.DecibelNoiseFloor значение DelegateInfo.DelegateSettings.DecibelNoiseFloor
2558   Записывает в ExtractorSettings.bDoNormalize значение DelegateInfo.DelegateSettings.bDoNormalize
2559   Записывает в ExtractorSettings.bDoAutoRange значение DelegateInfo.DelegateSettings.bDoAutoRange
2560   Записывает в ExtractorSettings.AutoRangeReleaseTimeInSeconds значение DelegateInfo.DelegateSettings.AutoRangeReleaseTime
2561   Записывает в ExtractorSettings.AutoRangeAttackTimeInSeconds значение DelegateInfo.DelegateSettings.AutoRangeAttackTime
2563   Записывает в DelegateInfo.SpectrumBandExtractor значение ISpectrumBandExtractor::CreateSpectrumBandExtractor(ExtractorSettings)
2565   Если (DelegateInfo.SpectrumBandExtractor.IsValid())
2567     Перебор — for (const FSoundSubmixSpectralAnalysisBandSettings& BandSettings : DelegateInfo.DelegateSettings.BandSettings)
2569       Объявляет — ISpectrumBandExtractor::FBandSettings NewExtractorBandSettings;
2570       Записывает в NewExtractorBandSettings.Type значение BandType
2571       Записывает в NewExtractorBandSettings.CenterFrequency значение BandSettings.BandFrequency
2572       Записывает в NewExtractorBandSettings.QFactor значение BandSettings.QFactor
2574       Вызывает DelegateInfo.SpectrumBandExtractor->AddBand(NewExtractorBandSettings)
2576       Объявляет — FSpectralAnalysisBandInfo NewBand;
2578       Объявляет — FInlineEnvelopeFollowerInitParams EnvelopeFollowerInitParams;
2579       Записывает в EnvelopeFollowerInitParams.SampleRate значение DelegateInfo.DelegateSettings.UpdateRate
2580       Записывает в EnvelopeFollowerInitParams.AttackTimeMsec значение static_cast<float>(BandSettings.AttackTimeMsec)
2581       Записывает в EnvelopeFollowerInitParams.ReleaseTimeMsec значение static_cast<float>(BandSettings.ReleaseTimeMsec)
2582       Вызывает NewBand.EnvelopeFollower.Init(EnvelopeFollowerInitParams)
2584       Вызывает DelegateInfo.SpectralBands.Add(NewBand)
```

<a id="sym-1180937"></a>

## Audio::FMixerSubmix::StopSpectrumAnalysis

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2591 · function

```
void Audio::FMixerSubmix::StopSpectrumAnalysis()
```

AST · строки 2591–2598

```
2593 Вызывает ensure(IsInAudioThread())
2595 Объявляет — FScopeLock SpectrumAnalyzerLock(&SpectrumAnalyzerCriticalSection);
2596 Записывает в bIsSpectrumAnalyzing значение false
2597 Вызывает SpectrumAnalyzer.Reset()
```

<a id="sym-1180938"></a>

## Audio::FMixerSubmix::GetMagnitudeForFrequencies

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2600 · function

```
void Audio::FMixerSubmix::GetMagnitudeForFrequencies(const TArray<float> & InFrequencies,TArray<float> & OutMagnitudes)
```

AST · строки 2600–2643

```
2602 Объявляет — FScopeLock SpectrumAnalyzerLock(&SpectrumAnalyzerCriticalSection);
2604 Если (SpectrumAnalyzer.IsValid())
2606   Операция — using EMethod = FSpectrumAnalyzer::EPeakInterpolationMethod;
2608   Объявляет — EMethod Method;
2610   Выбор ветви — switch (SpectrumAnalyzerSettings.InterpolationMethod)
2612     Ветка EFFTPeakInterpolationMethod::NearestNeighbor
2613       Записывает в Method значение EMethod::NearestNeighbor
2614       Выходит из ближайшего цикла или switch — break;
2616     Ветка EFFTPeakInterpolationMethod::Linear
2617       Записывает в Method значение EMethod::Linear
2618       Выходит из ближайшего цикла или switch — break;
2620     Ветка EFFTPeakInterpolationMethod::Quadratic
2621       Записывает в Method значение EMethod::Quadratic
2622       Выходит из ближайшего цикла или switch — break;
2624     Ветка default
2625       Записывает в Method значение EMethod::Linear
2626       Выходит из ближайшего цикла или switch — break;
2629   Вызывает OutMagnitudes.Reset()
2630   Вызывает OutMagnitudes.AddUninitialized(InFrequencies.Num())
2632   Вызывает SpectrumAnalyzer->LockOutputBuffer()
2633   Цикл — for (int32 Index = 0; Index < InFrequencies.Num(); Index++)
2635     Записывает в OutMagnitudes[Index] значение SpectrumAnalyzer->GetMagnitudeForFrequency(InFrequencies[Index], Method)
2637   Вызывает SpectrumAnalyzer->UnlockOutputBuffer()
2639 Иначе
2641   Вызывает UE_LOGF(LogAudioMixer, Warning, "Call StartSpectrumAnalysis before calling GetMagnitudeForFrequencies.")
```

<a id="sym-1180939"></a>

## Audio::FMixerSubmix::GetPhaseForFrequencies

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2645 · function

```
void Audio::FMixerSubmix::GetPhaseForFrequencies(const TArray<float> & InFrequencies,TArray<float> & OutPhases)
```

AST · строки 2645–2688

```
2647 Объявляет — FScopeLock SpectrumAnalyzerLock(&SpectrumAnalyzerCriticalSection);
2649 Если (SpectrumAnalyzer.IsValid())
2651   Операция — using EMethod = FSpectrumAnalyzer::EPeakInterpolationMethod;
2653   Объявляет — EMethod Method;
2655   Выбор ветви — switch (SpectrumAnalyzerSettings.InterpolationMethod)
2657     Ветка EFFTPeakInterpolationMethod::NearestNeighbor
2658       Записывает в Method значение EMethod::NearestNeighbor
2659       Выходит из ближайшего цикла или switch — break;
2661     Ветка EFFTPeakInterpolationMethod::Linear
2662       Записывает в Method значение EMethod::Linear
2663       Выходит из ближайшего цикла или switch — break;
2665     Ветка EFFTPeakInterpolationMethod::Quadratic
2666       Записывает в Method значение EMethod::Quadratic
2667       Выходит из ближайшего цикла или switch — break;
2669     Ветка default
2670       Записывает в Method значение EMethod::Linear
2671       Выходит из ближайшего цикла или switch — break;
2674   Вызывает OutPhases.Reset()
2675   Вызывает OutPhases.AddUninitialized(InFrequencies.Num())
2677   Вызывает SpectrumAnalyzer->LockOutputBuffer()
2678   Цикл — for (int32 Index = 0; Index < InFrequencies.Num(); Index++)
2680     Записывает в OutPhases[Index] значение SpectrumAnalyzer->GetPhaseForFrequency(InFrequencies[Index], Method)
2682   Вызывает SpectrumAnalyzer->UnlockOutputBuffer()
2684 Иначе
2686   Вызывает UE_LOGF(LogAudioMixer, Warning, "Call StartSpectrumAnalysis before calling GetPhaseForFrequencies.")
```

<a id="sym-1180940"></a>

## Audio::FMixerSubmix::SetOutputVolume

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2690 · function

```
void Audio::FMixerSubmix::SetOutputVolume(float InOutputVolume)
```

AST · строки 2690–2693

```
2692 Записывает в VolumeModifier значение FMath::Clamp(InOutputVolume, 0.0f, 1.0f)
```

<a id="sym-1180941"></a>

## Audio::FMixerSubmix::SetDryLevel

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2695 · function

```
void Audio::FMixerSubmix::SetDryLevel(float InDryLevel)
```

AST · строки 2695–2698

```
2697 Записывает в DryLevelModifier значение FMath::Clamp(InDryLevel, 0.0f, 1.0f)
```

<a id="sym-1180942"></a>

## Audio::FMixerSubmix::SetWetLevel

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2700 · function

```
void Audio::FMixerSubmix::SetWetLevel(float InWetLevel)
```

AST · строки 2700–2703

```
2702 Записывает в WetLevelModifier значение FMath::Clamp(InWetLevel, 0.0f, 1.0f)
```

<a id="sym-1180943"></a>

## Audio::FMixerSubmix::UpdateModulationSettings

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2705 · function

```
void Audio::FMixerSubmix::UpdateModulationSettings(const TSet<TObjectPtr<USoundModulatorBase>> & InOutputModulators,const TSet<TObjectPtr<USoundModulatorBase>> & InWetLevelModulators,const TSet<TObjectPtr<USoundModulatorBase>> & InDryLevelModulators)
```

AST · строки 2705–2710

```
2707 Вызывает VolumeMod.SetModulators(InOutputModulators)
2708 Вызывает WetLevelMod.SetModulators(InWetLevelModulators)
2709 Вызывает DryLevelMod.SetModulators(InDryLevelModulators)
```

<a id="sym-1180944"></a>

## Audio::FMixerSubmix::SetModulationBaseLevels

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2712 · function

```
void Audio::FMixerSubmix::SetModulationBaseLevels(float InVolumeModBaseDb,float InWetModBaseDb,float InDryModBaseDb)
```

AST · строки 2712–2717

```
2714 Записывает в VolumeModBaseDb значение InVolumeModBaseDb
2715 Записывает в WetModBaseDb значение InWetModBaseDb
2716 Записывает в DryModBaseDb значение InDryModBaseDb
```

<a id="sym-1180945"></a>

## Audio::FMixerSubmix::GetOutputVolumeModulationValueThreadSafe

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2719 · function

```
float Audio::FMixerSubmix::GetOutputVolumeModulationValueThreadSafe() const
```

AST · строки 2719–2722

```
2721 Возвращает CachedVolumeModValue
```

<a id="sym-1180946"></a>

## Audio::FMixerSubmix::GetWetVolumeModulationValueThreadSafe

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2724 · function

```
float Audio::FMixerSubmix::GetWetVolumeModulationValueThreadSafe() const
```

AST · строки 2724–2727

```
2726 Возвращает CachedWetLevelModValue
```

<a id="sym-1180947"></a>

## Audio::FMixerSubmix::BroadcastDelegates

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2729 · function

```
void Audio::FMixerSubmix::BroadcastDelegates()
```

AST · строки 2729–2817

```
2731 Если (bIsEnvelopeFollowing)
2734   Объявляет — TArray<float> EnvelopeData;
2738   Объявляет — FScopeLock EnvelopeScopeLock(&EnvelopeCriticalSection);
2740   Если (EnvelopeNumChannels > 0)
2742     Вызывает EnvelopeData.AddUninitialized(EnvelopeNumChannels)
2743     Вызывает FMemory::Memcpy(EnvelopeData.GetData(), EnvelopeValues, sizeof(float)*EnvelopeNumChannels)
2748   Если (OnSubmixEnvelope.IsBound())
2750     Вызывает OnSubmixEnvelope.Broadcast(EnvelopeData)
2756 Если (bIsSpectrumAnalyzing)
2758   Объявляет — FScopeLock SpectrumLock(&SpectrumAnalyzerCriticalSection);
2760   Если (SpectralAnalysisDelegates.Num() > 0)
2762     Если (ensureMsgf(SpectrumAnalyzer.IsValid(), TEXT("Analyzing spectrum with invalid spectrum analyzer")))
2764       Объявляет — TArray<TPair<FSpectrumAnalysisDelegateInfo*, TArray<float>>> ResultsPerDelegate;
2769       Объявляет — Audio::FAsyncSpectrumAnalyzerScopeLock AnalyzerLock(SpectrumAnalyzer.Get());
2771       Перебор — for (FSpectrumAnalysisDelegateInfo& DelegateInfo : SpectralAnalysisDelegates)
2773         Объявляет — TArray<float> SpectralResults;
2774         Вызывает SpectralResults.Reset()
2775         Объявляет — const float CurrentTime = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64());
2778         Если (DelegateInfo.LastUpdateTime > 0.0f && ((CurrentTime - DelegateInfo.LastUpdateTime) < DelegateInfo.UpdateDelta))
2780           Переходит к следующей итерации — continue;
2783         Записывает в DelegateInfo.LastUpdateTime значение CurrentTime
2785         Если (ensure(DelegateInfo.SpectrumBandExtractor.IsValid()))
2787           Объявляет — ISpectrumBandExtractor* Extractor = DelegateInfo.SpectrumBandExtractor.Get();
2789           Вызывает SpectrumAnalyzer->GetBands(*Extractor, SpectralResults)
2791         Вызывает ResultsPerDelegate.Emplace(&DelegateInfo, MoveTemp(SpectralResults))
2795       Перебор — for (TPair<FSpectrumAnalysisDelegateInfo*, TArray<float>> Results : ResultsPerDelegate)
2797         Объявляет — FSpectrumAnalysisDelegateInfo* DelegateInfo = Results.Key;
2799         Цикл — for (int32 ResultIndex = 0; ResultIndex < Results.Value.Num(); ++ResultIndex)
2801           Если (ensure(ResultIndex < DelegateInfo->SpectralBands.Num()))
2803             Объявляет — FSpectralAnalysisBandInfo& BandInfo = DelegateInfo->SpectralBands[ResultIndex];
2805             Записывает в Results.Value[ResultIndex] значение BandInfo.EnvelopeFollower.ProcessSample(Results.Value[ResultIndex])
2809         Если (DelegateInfo->OnSubmixSpectralAnalysis.IsBound())
2811           Вызывает DelegateInfo->OnSubmixSpectralAnalysis.Broadcast(MoveTemp(Results.Value))
```

<a id="sym-1180948"></a>

## Audio::FMixerSubmix::GetKeyForSubmixEncoding

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2819 · function

```
FSoundfieldEncodingKey Audio::FMixerSubmix::GetKeyForSubmixEncoding()
```

AST · строки 2819–2823

```
2821 Вызывает check(IsSoundfieldSubmix() && SoundfieldStreams.Settings.IsValid())
2822 Возвращает FSoundfieldEncodingKey(SoundfieldStreams.Factory, *SoundfieldStreams.Settings)
```

<a id="sym-1180949"></a>

## Audio::FMixerSubmix::GetSoundfieldFactory

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2825 · function

```
ISoundfieldFactory * Audio::FMixerSubmix::GetSoundfieldFactory()
```

AST · строки 2825–2828

```
2827 Возвращает SoundfieldStreams.Factory
```

<a id="sym-1180950"></a>

## Audio::FMixerSubmix::TraceSubmixEnvelopeValues

Source/Runtime/AudioMixer/Private/AudioMixerSubmix.cpp, строка 2831 · function

```
void Audio::FMixerSubmix::TraceSubmixEnvelopeValues(int32 InNumChannels,float InOutputVolume)
```

AST · строки 2831–2851

```
2833 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioMixerChannel) || !OwningSubmixObject.IsValid() || InNumChannels <= 0)
2835   Завершает вызов без значения
2838 Вызывает check(InNumChannels <= AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
2840 Объявляет — float ScaledEnvelopeValues[AUDIO_MIXER_MAX_OUTPUT_CHANNELS];
2841 Вызывает FMemory::Memcpy(ScaledEnvelopeValues, EnvelopeValues, sizeof(float) * InNumChannels)
2843 Вызывает Audio::ArrayMultiplyByConstantInPlace(MakeArrayView(ScaledEnvelopeValues, InNumChannels), InOutputVolume)
2844 Вызывает Audio::ArrayClampInPlace(MakeArrayView(ScaledEnvelopeValues, InNumChannels), 0.0f, 1.0f)
2846 Операция — UE_TRACE_LOG(Audio, SubmixEnvelopeValues, AudioMixerChannel) << SubmixEnvelopeValues.DeviceId(MixerDevice->DeviceID) << SubmixEnvelopeValues.SubmixId(GetTypeHash(OwningSubmixObject->GetPathName())) << SubmixEnvelopeValues.Timestamp(FPlatformTime::Cycles64()) << SubmixEnvelopeValues.EnvelopeValues(ScaledEnvelopeValues, InNumChannels)
```

<a id="sym-1180951"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioRenderScheduler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1180952"></a>

## Audio::FAudioRenderStepId::FromWaveInstancePlayOrder

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 18 · function

```
FAudioRenderStepId Audio::FAudioRenderStepId::FromWaveInstancePlayOrder(const uint32 PlayOrder)
```

AST · строки 18–21

```
20 Возвращает PlayOrder | (uint64(1) << 63)
```

<a id="sym-1180953"></a>

## Audio::FAudioRenderStepId::FromAudioBusKey

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 23 · function

```
FAudioRenderStepId Audio::FAudioRenderStepId::FromAudioBusKey(const FAudioBusKey BusKey)
```

AST · строки 23–27

```
26 Возвращает (uint64(uint32(BusKey.InstanceId + 1)) << 32) | BusKey.ObjectId
```

<a id="sym-1180954"></a>

## Audio::FAudioRenderScheduler::FAudioRenderScheduler

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 29 · function

```
Audio::FAudioRenderScheduler::FAudioRenderScheduler(FMixerDevice * InMixerDevice)
```

AST · строки 29–36

```
29 Инициализирует — : MixerDevice(InMixerDevice)
32 Ветка препроцессора — #if !WITH_DEV_AUTOMATION_TESTS
34   Вызывает check(MixerDevice != nullptr)
```

<a id="sym-1180955"></a>

## Audio::FAudioRenderScheduler::GetInternalIndex

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 38 · function

```
FAudioRenderScheduler::FInternalIndex Audio::FAudioRenderScheduler::GetInternalIndex(const FAudioRenderStepId Id)
```

AST · строки 38–66

```
40 Объявляет — FInternalIndex* IndexInMap = IndexMap.Find(Id);
41 Если (IndexInMap)
43   Возвращает *IndexInMap
46 Объявляет — FInternalIndex Index;
47 Если (FirstFreeIndex != INDEX_NONE)
50   Записывает в Index значение FirstFreeIndex
51   Записывает в FirstFreeIndex значение Steps[Index].NextFreeIndex
53 Иначе
56   Вызывает check(Steps.Num() < TNumericLimits<FInternalIndex>::Max())
57   Вызывает Steps.AddDefaulted(1)
58   Записывает в Index значение Steps.Num() - 1
61 Записывает в Steps[Index].StepId значение Id
62 Вызывает IndexMap.Add(Id, Index)
63 Вызывает ActiveSteps.Add(Index)
65 Возвращает Index
```

<a id="sym-1180956"></a>

## Audio::FAudioRenderScheduler::RemoveReference

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 68 · function

```
void Audio::FAudioRenderScheduler::RemoveReference(FAudioRenderScheduler::FInternalIndex Index)
```

AST · строки 68–80

```
70 Объявляет — FStepEntry& Entry = Steps[Index];
71 Вызывает check(Entry.ReferenceCount >= 1 && Entry.StepId.IsValid())
72 Если (--Entry.ReferenceCount == 0)
74   Вызывает IndexMap.Remove(Entry.StepId)
75   Вызывает ActiveSteps.Remove(Index)
76   Записывает в Entry значение FStepEntry{}
77   Записывает в Entry.NextFreeIndex значение FirstFreeIndex
78   Записывает в FirstFreeIndex значение Index
```

<a id="sym-1180957"></a>

## Audio::FAudioRenderScheduler::AddStep

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 82 · function

```
void Audio::FAudioRenderScheduler::AddStep(const FAudioRenderStepId Id,IAudioMixerRenderStep * Step)
```

AST · строки 82–107

```
84 Вызывает AUDIO_RENDER_SCHEDULER_CHECK_THREAD()
86 Вызывает check(Id.IsValid() && Step != nullptr)
87 Объявляет — FInternalIndex Index = GetInternalIndex(Id);
88 Объявляет — FStepEntry& Entry = Steps[Index];
89 Если (Entry.StepInterface == nullptr)
91   Вызывает UE_LOGFMT(LogAudioRenderScheduler, Verbose, "Adding render step '{Name}' with id {Id}", ("Name", Step->GetRenderStepName()), ("Id", Id.GetRawValue()))
94   Записывает в Entry.StepInterface значение Step
95   Операция — Entry.ReferenceCount++
96   Записывает в bDirty значение true
98 Иначе
100   Вызывает UE_LOGFMT(LogAudioRenderScheduler, Error, "Tried to add duplicate render step '{Name}' with id {Id}", ("Name", Step->GetRenderStepName()), ("Id", Id.GetRawValue()))
103   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
104     Вызывает DumpOnError()
```

<a id="sym-1180958"></a>

## Audio::FAudioRenderScheduler::RemoveStep

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 109 · function

```
void Audio::FAudioRenderScheduler::RemoveStep(const FAudioRenderStepId Id)
```

AST · строки 109–133

```
111 Вызывает AUDIO_RENDER_SCHEDULER_CHECK_THREAD()
113 Вызывает check(Id.IsValid())
114 Объявляет — FInternalIndex Index = GetInternalIndex(Id);
115 Объявляет — FStepEntry& Entry = Steps[Index];
116 Если (Entry.StepInterface != nullptr)
118   Вызывает UE_LOGFMT(LogAudioRenderScheduler, Verbose, "Removing render step '{Name}' with id {Id}", ("Name", Entry.StepInterface->GetRenderStepName()), ("Id", Id.GetRawValue()))
121   Записывает в Entry.StepInterface значение nullptr
122   Вызывает RemoveReference(Index)
123   Записывает в bDirty значение true
125 Иначе
127   Вызывает UE_LOGFMT(LogAudioRenderScheduler, Error, "Tried to remove unknown render step with id {Id}", ("Id", Id.GetRawValue()))
129   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
130     Вызывает DumpOnError()
```

<a id="sym-1180959"></a>

## Audio::FAudioRenderScheduler::AddDependency

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 135 · function

```
void Audio::FAudioRenderScheduler::AddDependency(const FAudioRenderStepId FirstStep,const FAudioRenderStepId SecondStep)
```

AST · строки 135–154

```
137 Вызывает AUDIO_RENDER_SCHEDULER_CHECK_THREAD()
139 Вызывает check(FirstStep.IsValid() && SecondStep.IsValid())
140 Если (FirstStep == SecondStep)
143   Завершает вызов без значения
146 Объявляет — const FInternalIndex FirstIndex = GetInternalIndex(FirstStep);
147 Объявляет — const FInternalIndex SecondIndex = GetInternalIndex(SecondStep);
149 Вызывает Steps[SecondIndex].Prerequisites.Add(FirstIndex)
150 Операция — Steps[SecondIndex].ReferenceCount++
151 Операция — Steps[FirstIndex].ReferenceCount++
153 Записывает в bDirty значение true
```

<a id="sym-1180960"></a>

## Audio::FAudioRenderScheduler::RemoveDependency

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 156 · function

```
void Audio::FAudioRenderScheduler::RemoveDependency(const FAudioRenderStepId FirstStep,const FAudioRenderStepId SecondStep)
```

AST · строки 156–185

```
158 Вызывает AUDIO_RENDER_SCHEDULER_CHECK_THREAD()
160 Вызывает check(FirstStep.IsValid() && SecondStep.IsValid())
161 Если (FirstStep == SecondStep)
163   Завершает вызов без значения
166 Объявляет — const FInternalIndex FirstIndex = GetInternalIndex(FirstStep);
167 Объявляет — const FInternalIndex SecondIndex = GetInternalIndex(SecondStep);
169 Если (Steps[SecondIndex].Prerequisites.RemoveSingleSwap(FirstIndex))
171   Вызывает RemoveReference(FirstIndex)
172   Вызывает RemoveReference(SecondIndex)
174 Иначе
176   Вызывает UE_LOGFMT(LogAudioRenderScheduler, Error, "Unknown dependency removed from audio render scheduler: {Id1} -> {Id2}", ("Id1", FirstStep.GetRawValue()), ("Id2", SecondStep.GetRawValue()))
179   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
180     Вызывает DumpOnError()
184 Записывает в bDirty значение true
```

<a id="sym-1180961"></a>

## Audio::FAudioRenderScheduler::RenderBlock

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 187 · function

```
void Audio::FAudioRenderScheduler::RenderBlock(const bool bSingleThreaded)
```

AST · строки 187–213

```
189 Вызывает AUDIO_RENDER_SCHEDULER_CHECK_THREAD()
190 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FAudioRenderScheduler::RenderBlock)
192 Если (bSingleThreaded)
194   Вызывает ScheduleAll(true)
196 Иначе
198   Объявляет — UE::Tasks::FTask Task = UE::Tasks::Launch( TEXT("Scheduled audio render steps"), [this]() { ScheduleAll(false); }, LowLevelTasks::ETaskPriority::High);
203   Вызывает Task.Wait()
206 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
207   Если (bShouldDumpSteps)
209     Вызывает DumpStepsInternal()
210     Записывает в bShouldDumpSteps значение false
```

<a id="sym-1180962"></a>

## Audio::FAudioRenderScheduler::RenderBlock::__anon77ab444a0102

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 200 · function

```
Audio::FAudioRenderScheduler::RenderBlock::__anon77ab444a0102()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [this]
200 Вызывает ScheduleAll(false)
```

<a id="sym-1180963"></a>

## Audio::FAudioRenderScheduler::ScheduleAll

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 215 · function

```
void Audio::FAudioRenderScheduler::ScheduleAll(const bool bSingleThreaded)
```

AST · строки 215–349

```
217 Вызывает AUDIO_MIXER_TRACE_CPUPROFILER_EVENT_SCOPE(FAudioRenderScheduler::ScheduleAll)
219 Объявляет — TArray<FInternalIndex> OrderedSteps;
220 Вызывает OrderedSteps.Reserve(ActiveSteps.Num())
221 Объявляет — TArray<UE::Tasks::FTask> PrerequisiteHandles;
224 Объявляет — int FirstPendingStepIndex = 0;
227 Вызывает CheckBrokenLinks()
229 Цикл с условием — while (OrderedSteps.Num() < ActiveSteps.Num())
231   Объявляет — bool bStuck = true;
234   Цикл — for (int ActiveStepIndex = FirstPendingStepIndex; ActiveStepIndex < ActiveSteps.Num(); ++ActiveStepIndex)
236     Объявляет — FStepEntry& Entry = Steps[ActiveSteps[ActiveStepIndex]];
237     Если (Entry.bLaunched)
239       Если (ActiveStepIndex == FirstPendingStepIndex)
241         Операция — ++FirstPendingStepIndex
243       Переходит к следующей итерации — continue;
246     Объявляет — bool bCanLaunch = true;
247     Если (bDirty)
249       Перебор — for (FInternalIndex PrerequisiteIndex : Entry.Prerequisites)
251         Если (!Steps[PrerequisiteIndex].bLaunched)
253           Записывает в bCanLaunch значение false
254           Выходит из ближайшего цикла или switch — break;
259     Если (bCanLaunch)
261       Если (bSingleThreaded)
263         Если (Entry.StepInterface != nullptr)
265           Вызывает Entry.StepInterface->DoRenderStep()
268       Иначе
271         Вызывает PrerequisiteHandles.Reset()
272         Перебор — for (FInternalIndex PrerequisiteIndex : Entry.Prerequisites)
274           Вызывает check(Steps[PrerequisiteIndex].TaskHandle.IsValid())
275           Вызывает PrerequisiteHandles.Add(Steps[PrerequisiteIndex].TaskHandle)
278         Если (Entry.bCheckBrokenLinks)
282           Перебор — for (const TPair<FInternalIndex, FInternalIndex>& BrokenLink : BrokenLinks)
284             Если (BrokenLink.Get<0>() == ActiveSteps[ActiveStepIndex] && Steps[BrokenLink.Get<1>()].bLaunched)
286               Вызывает PrerequisiteHandles.Add(Steps[BrokenLink.Get<1>()].TaskHandle)
288             Если (BrokenLink.Get<1>() == ActiveSteps[ActiveStepIndex] && Steps[BrokenLink.Get<0>()].bLaunched)
290               Вызывает PrerequisiteHandles.Add(Steps[BrokenLink.Get<0>()].TaskHandle)
295         Объявляет — auto TaskLambda = [&Entry]() { if (Entry.StepInterface != nullptr) { Entry.StepInterface->DoRenderStep(); } };
304         Записывает в Entry.TaskHandle значение UE::Tasks::Launch( Entry.StepInterface ? Entry.StepInterface->GetRenderStepName() : TEXT("Empty audio render step"), MoveTemp(TaskLambda), PrerequisiteHandles, LowLevelTasks::ETaskPriority::High)
309         Вызывает UE::Tasks::AddNested(Entry.TaskHandle)
312       Вызывает OrderedSteps.Add(ActiveSteps[ActiveStepIndex])
313       Если (ActiveStepIndex == FirstPendingStepIndex)
315         Операция — ++FirstPendingStepIndex
317       Записывает в Entry.bLaunched значение true
318       Записывает в bStuck значение false
322   Если (bStuck)
325     Вызывает BreakCycle(FirstPendingStepIndex)
330 Перебор — for (TPair<FInternalIndex, FInternalIndex> Link : BrokenLinks)
332   Вызывает Steps[Link.Get<1>()].Prerequisites.Add(Link.Get<0>())
336 Цикл — for (int i = 0; i < Steps.Num(); ++i)
338   Объявляет — FStepEntry& Entry = Steps[i];
339   Записывает в Entry.TaskHandle значение {}
340   Записывает в Entry.bLaunched значение false
341   Записывает в Entry.bCheckBrokenLinks значение false
345 Записывает в ActiveSteps значение MoveTemp(OrderedSteps)
348 Записывает в bDirty значение false
```

<a id="sym-1180964"></a>

## Audio::FAudioRenderScheduler::ScheduleAll::__anon77ab444a0202

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 296 · function

```
Audio::FAudioRenderScheduler::ScheduleAll::__anon77ab444a0202()
```

Лямбда AST · строки 296–301

```
295 Захват лямбды — [&Entry]
297 Если (Entry.StepInterface != nullptr)
299   Вызывает Entry.StepInterface->DoRenderStep()
```

<a id="sym-1180965"></a>

## Audio::FAudioRenderScheduler::BreakCycle

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 351 · function

```
void Audio::FAudioRenderScheduler::BreakCycle(const int FirstPendingStepIndex)
```

AST · строки 351–393

```
353 Объявляет — FInternalIndex CurrentStep = ActiveSteps[FirstPendingStepIndex];
354 Объявляет — TArray<FInternalIndex> VisitedIndices;
355 Вызывает VisitedIndices.Add(CurrentStep)
357 Цикл с условием — while (true)
359   Объявляет — FStepEntry& Entry = Steps[CurrentStep];
360   Вызывает check(!Entry.bLaunched)
361   Объявляет — FInternalIndex PrerequisiteStep = INDEX_NONE;
364   Перебор — for (FInternalIndex PrerequisiteIndex : Entry.Prerequisites)
366     Если (!Steps[PrerequisiteIndex].bLaunched)
368       Записывает в PrerequisiteStep значение PrerequisiteIndex
369       Выходит из ближайшего цикла или switch — break;
374   Вызывает check(PrerequisiteStep != INDEX_NONE)
376   Если (VisitedIndices.Contains(PrerequisiteStep))
379     Вызывает UE_LOGFMT(LogAudioRenderScheduler, Display, "Breaking cycle between step {Id1} and step {Id2}", ("Id1", Steps[CurrentStep].StepId.GetRawValue()), ("Id2", Steps[PrerequisiteStep].StepId.GetRawValue()))
382     Вызывает BreakLink(PrerequisiteStep, CurrentStep)
383     Вызывает BrokenLinks.Add(TPair<FInternalIndex, FInternalIndex>{PrerequisiteStep, CurrentStep})
384     Завершает вызов без значения
387   Записывает в CurrentStep значение PrerequisiteStep
388   Вызывает VisitedIndices.Add(CurrentStep)
392 Вызывает checkNoEntry()
```

<a id="sym-1180966"></a>

## Audio::FAudioRenderScheduler::CheckBrokenLinks

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 395 · function

```
void Audio::FAudioRenderScheduler::CheckBrokenLinks()
```

AST · строки 395–412

```
397 Цикл — for (int LinkIndex = 0; LinkIndex < BrokenLinks.Num(); )
399   Объявляет — const TPair<FInternalIndex, FInternalIndex>& Link = BrokenLinks[LinkIndex];
400   Если (!bDirty || (Steps[Link.Get<1>()].Prerequisites.Contains(Link.Get<0>()) && FindIndirectLink(Link.Get<1>(), Link.Get<0>())))
403     Вызывает BreakLink(Link.Get<0>(), Link.Get<1>())
404     Операция — ++LinkIndex
406   Иначе
409     Вызывает BrokenLinks.RemoveAt(LinkIndex)
```

<a id="sym-1180967"></a>

## Audio::FAudioRenderScheduler::BreakLink

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 414 · function

```
void Audio::FAudioRenderScheduler::BreakLink(FInternalIndex FirstStep,FInternalIndex SecondStep)
```

AST · строки 414–419

```
416 Вызывает Steps[SecondStep].Prerequisites.RemoveSingleSwap(FirstStep)
417 Записывает в Steps[FirstStep].bCheckBrokenLinks значение true
418 Записывает в Steps[SecondStep].bCheckBrokenLinks значение true
```

<a id="sym-1180968"></a>

## Audio::FAudioRenderScheduler::FindIndirectLink

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 421 · function

```
bool Audio::FAudioRenderScheduler::FindIndirectLink(FInternalIndex FirstStep,FInternalIndex SecondStep)
```

AST · строки 421–425

```
423 Объявляет — TArray<FInternalIndex> StepsToSkip;
424 Возвращает FindIndirectLinkSkipping(FirstStep, SecondStep, StepsToSkip)
```

<a id="sym-1180969"></a>

## Audio::FAudioRenderScheduler::FindIndirectLinkSkipping

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 427 · function

```
bool Audio::FAudioRenderScheduler::FindIndirectLinkSkipping(FInternalIndex FirstStep,FInternalIndex SecondStep,TArray<FInternalIndex> & StepsToSkip)
```

AST · строки 427–449

```
429 Вызывает StepsToSkip.Add(SecondStep)
430 Перебор — for (FInternalIndex Prereq : Steps[SecondStep].Prerequisites)
432   Если (Prereq == FirstStep)
434     Возвращает true
437   Если (StepsToSkip.Contains(Prereq))
439     Переходит к следующей итерации — continue;
442   Если (FindIndirectLinkSkipping(FirstStep, Prereq, StepsToSkip))
444     Возвращает true
448 Возвращает false
```

<a id="sym-1180970"></a>

## Audio::FAudioRenderScheduler::DumpSteps

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 452 · function

```
void Audio::FAudioRenderScheduler::DumpSteps()
```

Выполняет присваивание bShouldDumpSteps из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–455

```
454 Записывает в bShouldDumpSteps значение true
```

<a id="sym-1180971"></a>

## Audio::FAudioRenderScheduler::DumpStepsInternal

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 457 · function

```
void Audio::FAudioRenderScheduler::DumpStepsInternal()
```

AST · строки 457–474

```
459 Перебор — for (const FStepEntry& Step : Steps)
461   Если (Step.ReferenceCount == 0)
463     Переходит к следующей итерации — continue;
466   Вызывает UE_LOGFMT(LogAudioRenderScheduler, Display, "Index: {Index} Id: {Id} Name: '{Name}' Prerequisites: {Prerequisites}", ("Index", int(&Step - &Steps[0])), ("Id", Step.StepId.GetRawValue()), ("Name", Step.StepInterface ? Step.StepInterface->GetRenderStepName() : TEXT("(Empty)")), ("Prerequisites", Step.Prerequisites))
473 Вызывает UE_LOGFMT(LogAudioRenderScheduler, Display, "Step ordering: {Steps}", ("Steps", ActiveSteps))
```

<a id="sym-1180972"></a>

## Audio::FAudioRenderScheduler::DumpOnError

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.cpp, строка 476 · function

```
void Audio::FAudioRenderScheduler::DumpOnError()
```

AST · строки 476–484

```
479 Если (!bDidDumpOnError)
481   Записывает в bDidDumpOnError значение true
482   Записывает в bShouldDumpSteps значение true
```

<a id="sym-1180973"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioRenderScheduler,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1180974"></a>

## Audio::FAudioRenderStepId::FAudioRenderStepId

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 22 · function

```
Audio::FAudioRenderStepId::FAudioRenderStepId()
```

AST · строки 22–25

```
22 Инициализирует — : Value(INDEX_NONE)
24 Пустое тело функции.
```

<a id="sym-1180975"></a>

## Audio::FAudioRenderStepId::FromWaveInstancePlayOrder

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 27 · prototype

```
FAudioRenderStepId Audio::FAudioRenderStepId::FromWaveInstancePlayOrder(const uint32 PlayOrder)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180952)

<a id="sym-1180976"></a>

## Audio::FAudioRenderStepId::FromAudioBusKey

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 28 · prototype

```
FAudioRenderStepId Audio::FAudioRenderStepId::FromAudioBusKey(const FAudioBusKey BusKey)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180953)

<a id="sym-1180977"></a>

## Audio::FAudioRenderStepId::GetRawValue

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 30 · function

```
uint64 Audio::FAudioRenderStepId::GetRawValue() const
```

AST · строки 30–33

```
32 Возвращает Value
```

<a id="sym-1180978"></a>

## Audio::GetTypeHash

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 35 · function

```
uint32 Audio::GetTypeHash(FAudioRenderStepId Id)
```

Возвращает результат GetTypeHash с аргументами Id.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetTypeHash(Id.Value)
```

<a id="sym-1180979"></a>

## Audio::operator ==

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 40 · function

```
bool Audio::operator ==(const FAudioRenderStepId InLHS,const FAudioRenderStepId InRHS)
```

Результат определяет оператор == для левого операнда InLHS.Value и правого операнда InRHS.Value.

AST · строки 40–43

```
42 Возвращает InLHS.Value == InRHS.Value
```

<a id="sym-1180980"></a>

## Audio::operator !=

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 45 · function

```
bool Audio::operator !=(const FAudioRenderStepId InLHS,const FAudioRenderStepId InRHS)
```

Результат определяет оператор != для левого операнда InLHS.Value и правого операнда InRHS.Value.

AST · строки 45–48

```
47 Возвращает InLHS.Value != InRHS.Value
```

<a id="sym-1180981"></a>

## Audio::FAudioRenderStepId::IsValid

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 50 · function

```
bool Audio::FAudioRenderStepId::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INDEX_NONE.

AST · строки 50–53

```
52 Возвращает Value != INDEX_NONE
```

<a id="sym-1180982"></a>

## Audio::FAudioRenderStepId::FAudioRenderStepId

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 56 · function

```
Audio::FAudioRenderStepId::FAudioRenderStepId(uint64 InValue)
```

AST · строки 56–59

```
56 Инициализирует — : Value(InValue)
58 Пустое тело функции.
```

<a id="sym-1180983"></a>

## Audio::FAudioRenderScheduler::UE_NONCOPYABLE

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 77 · prototype

```
Audio::FAudioRenderScheduler::UE_NONCOPYABLE(FAudioRenderScheduler)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1180984"></a>

## Audio::FAudioRenderScheduler::FAudioRenderScheduler

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 79 · prototype

```
Audio::FAudioRenderScheduler::FAudioRenderScheduler(FMixerDevice * InMixerDevice)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180954)

<a id="sym-1180985"></a>

## Audio::FAudioRenderScheduler::AddStep

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 82 · prototype

```
void Audio::FAudioRenderScheduler::AddStep(const FAudioRenderStepId Id,IAudioMixerRenderStep * Step)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180957)

Комментарий исходника

```
Add/remove a render step.
```

<a id="sym-1180986"></a>

## Audio::FAudioRenderScheduler::RemoveStep

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 83 · prototype

```
void Audio::FAudioRenderScheduler::RemoveStep(const FAudioRenderStepId Id)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180958)

<a id="sym-1180987"></a>

## Audio::FAudioRenderScheduler::AddDependency

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 88 · prototype

```
void Audio::FAudioRenderScheduler::AddDependency(const FAudioRenderStepId FirstStep,const FAudioRenderStepId SecondStep)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180959)

Комментарий исходника

```
Declare that one step is dependent on another. It's possible to add a dependency without
having previously called AddStep; in this case the dependency will still be respected with
an empty placeholder step.
```

<a id="sym-1180988"></a>

## Audio::FAudioRenderScheduler::RemoveDependency

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 91 · prototype

```
void Audio::FAudioRenderScheduler::RemoveDependency(const FAudioRenderStepId FirstStep,const FAudioRenderStepId SecondStep)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180960)

Комментарий исходника

```
All dependencies declared with AddDependency() must be removed by a corresponding call to RemoveDependency().
```

<a id="sym-1180989"></a>

## Audio::FAudioRenderScheduler::RenderBlock

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 94 · prototype

```
void Audio::FAudioRenderScheduler::RenderBlock(const bool bSingleThreaded)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180961)

Комментарий исходника

```
Execute all steps and block until they're done.
```

<a id="sym-1180990"></a>

## Audio::FAudioRenderScheduler::DumpSteps

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 98 · prototype

```
void Audio::FAudioRenderScheduler::DumpSteps()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180970)

Комментарий исходника

```
Dump the state of the scheduler after next run
```

<a id="sym-1180991"></a>

## Audio::FAudioRenderScheduler::ScheduleAll

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 105 · prototype

```
void Audio::FAudioRenderScheduler::ScheduleAll(const bool bSingleThreaded)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180963)

<a id="sym-1180992"></a>

## Audio::FAudioRenderScheduler::GetInternalIndex

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 107 · prototype

```
FInternalIndex Audio::FAudioRenderScheduler::GetInternalIndex(const FAudioRenderStepId Id)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180955)

<a id="sym-1180993"></a>

## Audio::FAudioRenderScheduler::RemoveReference

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 108 · prototype

```
void Audio::FAudioRenderScheduler::RemoveReference(FAudioRenderScheduler::FInternalIndex Index)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180956)

<a id="sym-1180994"></a>

## Audio::FAudioRenderScheduler::BreakCycle

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 110 · prototype

```
void Audio::FAudioRenderScheduler::BreakCycle(const int FirstPendingStepIndex)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180965)

<a id="sym-1180995"></a>

## Audio::FAudioRenderScheduler::CheckBrokenLinks

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 111 · prototype

```
void Audio::FAudioRenderScheduler::CheckBrokenLinks()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180966)

<a id="sym-1180996"></a>

## Audio::FAudioRenderScheduler::BreakLink

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 112 · prototype

```
void Audio::FAudioRenderScheduler::BreakLink(FInternalIndex FirstStep,FInternalIndex SecondStep)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180967)

<a id="sym-1180997"></a>

## Audio::FAudioRenderScheduler::FindIndirectLink

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 115 · prototype

```
bool Audio::FAudioRenderScheduler::FindIndirectLink(const FInternalIndex FirstStep,const FInternalIndex SecondStep)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180968)

Комментарий исходника

```
Helpers to verify that a link is still part of a cycle
```

<a id="sym-1180998"></a>

## Audio::FAudioRenderScheduler::FindIndirectLinkSkipping

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 116 · prototype

```
bool Audio::FAudioRenderScheduler::FindIndirectLinkSkipping(const FInternalIndex FirstStep,const FInternalIndex SecondStep,TArray<FInternalIndex> & StepsToSkip)
```

[Разбор связанной реализации](symbols-1181.md#sym-1180969)

<a id="sym-1180999"></a>

## Audio::FAudioRenderScheduler::DumpStepsInternal

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 119 · prototype

```
void Audio::FAudioRenderScheduler::DumpStepsInternal()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180971)

<a id="sym-1181000"></a>

## Audio::FAudioRenderScheduler::DumpOnError

Source/Runtime/AudioMixer/Private/AudioRenderScheduler.h, строка 120 · prototype

```
void Audio::FAudioRenderScheduler::DumpOnError()
```

[Разбор связанной реализации](symbols-1181.md#sym-1180972)

